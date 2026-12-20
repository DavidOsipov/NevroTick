# SPDX-License-Identifier: GPL-2.0-only
"""Host pipe endpoint for an admitted full-mode Sandbox deployment relay."""

from collections.abc import Callable
from hashlib import sha256
import json
import os
from pathlib import Path
import select
import stat
from threading import Event, Thread
from time import monotonic
from typing import BinaryIO, Literal, Protocol

from check_package import read_regular, unique_object
from prestart_deployment_activation import publish_deployment_activation
from prestart_deployment_owner import RenderedDeploymentOwner
from prestart_deployment_session import MAX_FRAME, _combined_failure, _remaining, _require_deadlines, _retire
from prestart_receipts import ReceiptRefused, Run, require, require_run


ROSTER: bytes = b"SCICOAUFR"
_FRAME_EXTENT: int = MAX_FRAME + 4
_TERMINAL_FIELDS: frozenset[str] = frozenset({
    "run", "commands", "reply_count", "launch_attempted", "transport_ok", "retired",
    "watchdog_pid", "watchdog_exit", "stdout_eof", "stderr_eof", "stdout_sha256", "stderr_sha256",
})


class MappedRelayGuest(Protocol):
    """Retain the original relay and native job independently of the host pipes."""

    def prepare(self, run: Run, deadline: float, retirement_deadline: float) -> None:
        """Start the pinned relay and confirm it is ready to await this run's activation."""
        ...

    def confirm_native(self, deadline: float) -> tuple[int, bytes]:
        """Confirm original relay settlement and return its watchdog PID and diagnostics.

        Observe this before final package cleanup. The cleanup owner may still
        be waiting for the host's observation of the other role processes.
        """
        ...

    def request_retirement(self, deadline: float) -> None:
        """Signal the original attempt without waiting, including partial preparation.

        The activation marker may be absent or already visible. The guest
        owner must handle either case without relying on an admitted host pipe.
        """
        ...

    def wait_retired(self, deadline: float) -> None:
        """Verify original native settlement or retain custody on refusal.

        A refusal of the application or transport may still allow verified
        retirement. Neither expiry nor final package cleanup proves it.
        """
        ...


class MappedDeploymentAttempt:
    """Connect the full rendered entry to one protected Sandbox relay attempt.

    The outer transaction owns admitted actors, installation, quiescence and
    distinct mappings. If launch fails before this attempt starts, that outer
    owner still owns its setup and rollback.
    """

    def __init__(self, records_in: Path, records_out: Path, guest: MappedRelayGuest) -> None:
        self._in: Path = records_in
        self._out: Path = records_out
        self._guest: MappedRelayGuest = guest
        self._retirement: float | None = None
        self._host: MappedDeploymentProcess | None = None
        self._guest_attempted: bool = False

    def start(self, entry: RenderedDeploymentOwner, deadline: float,
              retirement_deadline: float) -> "MappedDeploymentProcess":
        """Start with the original coordinator-rendered entry and absolute cutoffs."""
        require(self._retirement is None, "mapped deployment attempt already used")
        _require_deadlines(deadline, retirement_deadline)
        self._retirement = retirement_deadline
        host: MappedDeploymentProcess = MappedDeploymentProcess(
            entry.run, self._in, self._out, deadline, retirement_deadline, self._guest.confirm_native,
        )
        # Rollback must be able to reach the original worker even if notification raises.
        self._host = host
        host._start_bridge()
        _remaining(deadline)
        self._guest_attempted = True
        require(self._guest.prepare(entry.run, deadline, retirement_deadline) is None,
                "invalid mapped guest readiness")
        publish_deployment_activation(self._in, entry, deadline, retirement_deadline)
        _remaining(deadline)
        return host

    def request_retirement(self, retirement_deadline: float) -> None:
        """Signal the original guest and stop the unadmitted host bridge."""
        if self._retirement is None:
            return
        cutoff = min(retirement_deadline, self._retirement)
        def signal_guest() -> None:
            if self._guest_attempted:
                require(self._guest.request_retirement(cutoff) is None, "invalid mapped guest retirement signal")

        def abandon_host() -> None:
            if self._host is not None:
                self._host._abandon()

        problem = _retire("mapped deployment launch retirement signal failed", (signal_guest, abandon_host))
        if problem is not None:
            raise problem

    def wait_retired(self, retirement_deadline: float) -> None:
        """Observe local and original native retirement even if launch was refused."""
        if self._retirement is None:
            return
        cutoff = min(retirement_deadline, self._retirement)

        def guest_retired() -> None:
            if self._guest_attempted:
                require(self._guest.wait_retired(cutoff) is None, "invalid mapped guest settlement")

        def host_retired() -> None:
            if self._host is not None:
                self._host._join_abandoned(cutoff)

        def check_cutoff() -> None:
            _remaining(cutoff)

        problem = _retire(
            "mapped deployment launch retirement failed", (guest_retired, host_retired, check_cutoff),
        )
        if problem is not None:
            raise problem


class _PipeEnds:
    """Retain one original pipe pair before opening its caller stream.

    The launch owner retains the raw endpoints and the returned stream. A lost
    acquisition or ownership-transfer acknowledgement stays unconfirmed. A
    close attempt can release its endpoint even when it raises; never retry it.
    """

    def __init__(self, name: Literal["request", "reply"], worker_end: Literal[0, 1], mode: str) -> None:
        self._name: Literal["request", "reply"] = name
        self._worker_end: Literal[0, 1] = worker_end
        self._mode: str = mode
        self._pair: tuple[int, int] | None = None
        self._pipe_attempted: bool = False
        self._stream_attempted: bool = False
        self._stream: BinaryIO | None = None
        self._worker_released: bool | None = None
        self._caller_released: bool | None = None

    def acquire(self) -> BinaryIO:
        """Acquire once, retaining each returned identity before further work."""
        require(not self._pipe_attempted, "deployment relay pipe already used")
        self._pipe_attempted = True
        self._pair = os.pipe()
        self._stream_attempted = True
        self._stream = os.fdopen(self._pair[1 - self._worker_end], self._mode, buffering=0)
        return self._stream

    def worker_fd(self) -> int:
        """Provide the original endpoint only to an admitted bridge."""
        require(self._pair is not None and self._worker_released is None, "deployment relay worker pipe custody")
        assert self._pair is not None
        return self._pair[self._worker_end]

    def close_worker(self) -> None:
        """Release the original raw endpoint once, recording any lost acknowledgement."""
        if self._pair is None or self._worker_released is not None:
            return
        self._worker_released = False
        try:
            os.close(self._pair[self._worker_end])
        except (OSError, ValueError):
            raise ReceiptRefused(f"deployment relay {self._name} pipe close failed") from None
        self._worker_released = True

    def close_caller(self) -> None:
        """Release the retained stream or its still-unwrapped original endpoint once."""
        if self._pair is None or self._caller_released is not None:
            return
        if self._stream is None and self._stream_attempted:
            # fdopen may have consumed this descriptor without returning its stream.
            # Closing a possibly reused descriptor cannot establish retirement.
            return
        self._caller_released = False
        try:
            if self._stream is None:
                os.close(self._pair[1 - self._worker_end])
            elif not self._stream.closed:
                self._stream.close()
        except (OSError, ValueError):
            raise ReceiptRefused(f"deployment relay {self._name} stream close failed") from None
        require(self._stream is None or self._stream.closed,
                f"deployment relay {self._name} stream retirement unconfirmed")
        self._caller_released = True

    def confirm_retired(self) -> None:
        """Require actual local retirement even when no worker could be launched."""
        if self._pair is None:
            require(not self._pipe_attempted, f"deployment relay {self._name} pipe acquisition unconfirmed")
            return
        require(self._stream is not None or not self._stream_attempted,
                f"deployment relay {self._name} stream acquisition unconfirmed")
        require(self._caller_released is True and self._worker_released is True,
                f"deployment relay {self._name} pipe retirement unconfirmed")


class MappedDeploymentProcess:
    """Bridge one run over protected input/output mappings with private POSIX pipes.

    The transaction owns the admitted guest and the mappings through retirement.
    Its confirmation callback must independently verify the original native
    relay process and job and return the original watchdog PID and diagnostic
    bytes. A local pipe closing or guest record alone does not permit cleanup.
    """

    def __init__(self, run: Run, records_in: Path, records_out: Path, work: float, retirement: float,
                 confirm_native: Callable[[float], tuple[int, bytes]]) -> None:
        require_run(run)
        _require_deadlines(work, retirement)
        _remaining(work)
        for path in (records_in, records_out):
            require(path.is_absolute() and path.resolve(strict=True) == path and path.is_dir(),
                    "invalid deployment relay mapping")
        require(not records_in.samefile(records_out), "deployment relay mappings alias")
        with os.scandir(records_out) as entries:
            require(next(entries, None) is None, "deployment relay output mapping is occupied")
        self._run: Run = run
        self._in: Path = records_in
        self._out: Path = records_out
        self._work: float = work
        self._retirement: float = retirement
        self._confirm_native: Callable[[float], tuple[int, bytes]] = confirm_native
        self._commands: bytearray = bytearray()
        self._forwarded: bytearray = bytearray()
        self._terminal: dict[str, object] | None = None
        self._error: BaseException | None = None
        self._work_expired: TimeoutError | None = None
        self._abandoned: Event = Event()
        self._ready: Event = Event()
        self._start_attempted: bool = False
        self._admitted: bool = False
        self._thread: Thread | None = None
        self._thread_start_attempted: bool = False
        self._request: _PipeEnds = _PipeEnds("request", 0, "wb")
        self._reply: _PipeEnds = _PipeEnds("reply", 1, "rb")
        self._close_errors: list[BaseException] = []
        self._reported_close_errors: int = 0

    def _start_bridge(self) -> None:
        """Open once under the launch owner's custody. Only an admitted worker may forward."""
        require(not self._start_attempted and not self._abandoned.is_set(), "deployment bridge already used")
        self._start_attempted = True
        _remaining(self._work)
        def drive() -> None:
            if (self._ready.wait(timeout=max(0.0, self._retirement - monotonic()))
                    and self._admitted and not self._abandoned.is_set()):
                try:
                    self._bridge(self._request.worker_fd(), self._reply.worker_fd())
                finally:
                    self._close_worker_pipes()

        try:
            self.stdin: BinaryIO = self._request.acquire()
            self.stdout: BinaryIO = self._reply.acquire()
            self._thread = Thread(target=drive, daemon=True)
            self._thread_start_attempted = True
            self._thread.start()
            _remaining(self._work)
            self._admitted = True
        except BaseException as primary:
            self._admitted = False
            if not self._thread_start_attempted:
                # The original attempt still owns each partially acquired pair and
                # stream. Its rollback observes them even without a thread.
                raise
            # Thread.start can raise after creating a waiter. It never owned the pipes.
            self._close_worker_pipes()
            self._reported_close_errors = len(self._close_errors)
            errors: list[BaseException] = [primary, *self._close_errors]
            try:
                self._close_caller_pipes()
            except BaseException as close:
                errors.append(close)
            try:
                self._ready.set()
            except BaseException as wake:
                raise BaseExceptionGroup(
                    "mapped deployment startup and wake failed", [*errors, wake],
                ) from None
            if len(errors) > 1:
                raise BaseExceptionGroup(
                    "mapped deployment startup and pipe closure failed", errors,
                ) from None
            raise
        # Only the original owner may reclaim untouched worker ends after notification.
        self._ready.set()

    def _close_worker_pipes(self) -> None:
        """Release remaining worker ends in reverse acquisition order."""
        for pipe in (self._reply, self._request):
            try:
                pipe.close_worker()
            except BaseException as problem:
                self._close_errors.append(problem)

    def _close_caller_pipes(self) -> None:
        """Collect all identifiable caller releases independently of worker allocation."""
        failure: BaseException | None = _retire(
            "mapped deployment caller pipe closure failed", (self._request.close_caller, self._reply.close_caller),
        )
        if failure is not None:
            raise failure

    def _committed(self, name: str, extent: int) -> bytes | None:
        try:
            fd: int = os.open(self._out / (name + ".commit"), os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        except FileNotFoundError:
            return None
        with os.fdopen(fd, "rb") as marker:
            info: os.stat_result = os.fstat(marker.fileno())
            require(stat.S_ISREG(info.st_mode) and info.st_size == 0 and marker.read(1) == b"",
                    "invalid deployment relay commit")
        return read_regular(self._out / name, extent, "relay output")

    def _publish(self, command: bytes) -> bool:
        index: int = len(self._commands)
        require(index < len(ROSTER) and not self._commands.endswith(b"R")
                and (command == b"R" or command == ROSTER[index:index + 1]), "invalid deployment relay command")
        cutoff: float = self._retirement if command == b"R" else self._work
        if command == b"R":
            _remaining(cutoff)
        elif monotonic() >= cutoff:
            return False
        leaf: Path = self._in / f"request-{index + 1}.bin"
        with leaf.open("xb") as stream:
            stream.write(command)
            stream.flush()
            os.fsync(stream.fileno())
        if monotonic() >= cutoff:
            # This exclusively created file has no marker. The guest has
            # not accepted the slot, so retirement can still use it.
            leaf.unlink()
            if command == b"R":
                _remaining(cutoff)
            return False
        with leaf.with_suffix(".bin.commit").open("xb"):
            pass
        self._commands.extend(command)
        return True

    def _read_terminal(self) -> dict[str, object] | None:
        raw: bytes | None = self._committed("relay.json", 4096)
        if raw is None:
            return None
        row: object = json.loads(raw.decode("utf-8"), object_pairs_hook=unique_object)
        require(type(row) is dict and row.keys() == _TERMINAL_FIELDS and row["run"] == str(self._run.id)
                and type(row["reply_count"]) is int and 0 <= row["reply_count"] <= len(self._commands),
                "invalid deployment relay terminal record")
        return row

    def _bridge(self, request: int, reply: int) -> None:
        pending = bytearray()
        replies: int = 0
        input_closed: bool = False
        try:
            os.set_blocking(reply, False)
            while not self._abandoned.is_set():
                delay: float = min(0.01, _remaining(self._retirement))
                if not pending and replies < len(self._commands):
                    frame: bytes | None = self._committed(f"reply-{replies + 1}.bin", _FRAME_EXTENT)
                    if frame is not None:
                        require(len(frame) >= 5 and int.from_bytes(frame[:4], "little") == len(frame) - 4,
                                "invalid deployment relay frame extent")
                        pending.extend(frame)
                        self._forwarded.extend(frame)
                        replies += 1
                if self._terminal is None:
                    self._terminal = self._read_terminal()
                if self._terminal is not None:
                    require(replies <= self._terminal["reply_count"], "deployment relay frame count differs")
                    if input_closed and replies == self._terminal["reply_count"] and not pending:
                        return
                readable, writable, _ = select.select([] if input_closed else [request],
                                                      [reply] if pending else [], [], delay)
                if readable:
                    command: bytes = os.read(request, 1)
                    if command:
                        if not self._publish(command):
                            self._work_expired = TimeoutError("deployment relay work expired before commit")
                    else:
                        input_closed = True
                        require(self._commands.endswith(b"R"), "deployment relay input closed before retirement")
                if writable:
                    try:
                        sent: int = os.write(reply, pending)
                    except BlockingIOError:
                        continue
                    del pending[:sent]
        except BaseException as failure:
            self._error = failure

    def _abandon(self) -> None:
        """Stop local forwarding and release caller ends despite a failed notification."""

        def wake_cancelled_worker() -> None:
            # A lost cancellation acknowledgement may precede the flag change.
            # Never wake an uncancelled waiter into the admitted bridge.
            if self._thread_start_attempted and self._abandoned.is_set():
                self._ready.set()

        failure: BaseException | None = _retire(
            "mapped deployment pipe closure failed",
            (self._abandoned.set, wake_cancelled_worker, self._close_caller_pipes),
        )
        if failure is not None:
            raise failure

    def _join_abandoned(self, deadline: float) -> None:
        """Observe any attempted start, even when the caller never admitted the worker."""
        if self._thread_start_attempted:
            require(self._abandoned.is_set(), "mapped deployment pipe retirement was not requested")
            self._join_worker(min(deadline, self._retirement))
        else:
            # No worker could have acquired these ends. Their retirement is
            # independent of the cancellation notification's outcome.
            self._close_worker_pipes()
        failure: BaseException | None = _combined_failure(
            "deployment relay pipe closure failed", self._close_errors[self._reported_close_errors:],
        )
        if failure is not None:
            raise failure
        self._request.confirm_retired()
        self._reply.confirm_retired()

    def _join_worker(self, cutoff: float) -> None:
        """Take back only unclaimed callbacks after the original worker is gone."""
        if self._thread is None or self._thread.ident is None:
            raise ReceiptRefused("deployment relay writer startup unconfirmed")
        self._thread.join(timeout=max(0.0, cutoff - monotonic()))
        require(not self._thread.is_alive(), "deployment relay writer retirement unconfirmed")
        # The readiness wait can expire while the launcher is descheduled.
        # The original endpoints have already been attempted if the worker entered the bridge.
        self._close_worker_pipes()

    def wait_retired(self, deadline: float) -> None:
        """Require the guest result, transcript and both local pipe releases before success."""
        require(self.stdin.closed and self.stdout.closed, "deployment relay pipe custody")
        cutoff: float = min(deadline, self._retirement)
        observed: tuple[int, bytes] | None = None
        errors: list[BaseException] = []
        close_errors: list[BaseException] = []
        try:
            _remaining(cutoff)
            observed = self._confirm_native(cutoff)
        except BaseException as problem:
            errors.append(problem)
        try:
            self._join_worker(cutoff)
        except BaseException as problem:
            errors.append(problem)
        else:
            if self._error is not None:
                errors.append(self._error)
            if not errors:
                try:
                    self._check_terminal(observed, cutoff)
                except BaseException as problem:
                    errors.append(problem)
            close_errors = self._close_errors
        if (errors or close_errors) and self._work_expired is not None:
            errors.append(self._work_expired)
        errors.extend(close_errors)
        failure: BaseException | None = _combined_failure("deployment relay retirement failed", errors)
        if failure is not None:
            raise failure

    def _check_terminal(self, observed: tuple[int, bytes] | None, cutoff: float) -> None:
        """Reconcile the original guest result independently of the local close outcomes."""
        require(type(observed) is tuple and len(observed) == 2, "invalid native relay observation")
        assert observed is not None
        observed_pid, observed_diag = observed
        row: dict[str, object] | None = self._terminal
        require(row is not None, "deployment relay terminal record absent")
        assert row is not None
        wire: bytes | None = self._committed("watchdog.stdout.bin", len(ROSTER) * _FRAME_EXTENT)
        diag: bytes | None = self._committed("watchdog.stderr.bin", 32768)
        require(wire is not None and diag is not None, "deployment relay terminal streams absent")
        assert wire is not None and diag is not None
        require(wire == self._forwarded and self._commands.endswith(b"R")
                and row["commands"] == self._commands.decode("ascii") and row["reply_count"] == len(self._commands)
                and row["stdout_sha256"] == sha256(wire).hexdigest()
                and row["stderr_sha256"] == sha256(diag).hexdigest(), "deployment relay transcript differs")
        require(all(row[key] is True for key in ("launch_attempted", "stdout_eof", "stderr_eof", "transport_ok", "retired"))
                and type(row["watchdog_exit"]) is int and row["watchdog_exit"] == 0,
                "deployment relay native settlement unconfirmed")
        pid: object = row["watchdog_pid"]
        require(type(pid) is int and 0 < pid < 2**32 and type(observed_pid) is int and observed_pid == pid
                and type(observed_diag) is bytes and observed_diag == diag, "deployment relay native observation differs")
        _remaining(cutoff)
