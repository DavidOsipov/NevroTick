"""Fixed benign Linux retirement controls; no Windows/product qualification.

Only explicit --qualify --json PATH executes processes. Original namespace-init
pidfd POLLIN, not monitor exit, pipe EOF or --sync-fd, is the retirement barrier.
Requires ordinary Linux UID, Python 3.12+, normal SIGCHLD and one owning thread.
"""
from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
import os
from pathlib import Path
import select
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import threading
import time
from typing import BinaryIO, Callable, Literal, Protocol

Case = Literal["healthy", "forced-timeout", "identity-refusal", "withheld-ack", "phase-failure"]
StderrStatus = Literal["unavailable", "open", "eof", "truncated", "read-error"]
StderrCloseStatus = Literal["unavailable", "closed", "close-error"]
MonitorSnapshotStatus = Literal["unavailable", "running", "exited", "poll-error"]
CASES: tuple[Case, ...] = ("healthy", "forced-timeout", "identity-refusal", "withheld-ack")
ARM_BYTES: bytes = b"NEVROTICK_NAMESPACE_CONTROL_ARM_V1\n"
READY_BYTES: bytes = b"DETACHED_READY_V1\n"
RELEASE_BYTES: bytes = b"PARENT_RELEASE_V1\n"
DONE_BYTES: bytes = b"DETACHED_DONE_V1\n"
CONTINUE_BYTES: bytes = b"ACTUAL_CONTINUATION_V1\n"
# v0.9.0 bubblewrap.c ns_infos (108-118), namespace_ids_write (2446-2468),
# and info-fd writer (2757-2763). User is explicitly omitted upstream; mount is
# named "mnt". This closed set admits no unknown <prefix>-namespace keys.
# https://github.com/containers/bubblewrap/blob/v0.9.0/bubblewrap.c
NAMESPACE_FIELDS: frozenset[str] = frozenset({
    "cgroup-namespace", "ipc-namespace", "mnt-namespace", "net-namespace",
    "pid-namespace", "uts-namespace",
})
STDERR_LIMIT: int = 2048
GUEST_CONTROL: str = "/tmp/nevrotick-control"
INFO_LIMIT: int = 4096
STATUS_LIMIT: int = 16384
BATCH_SECONDS: float = 120.0
CLEANUP_RESERVE: float = 30.0
CASE_SECONDS: float = 12.0

# Complete fixed benign program. Before ANY payload spawn or marker, require
# exact raw ARM and EOF: abandoned --block-fd EOF alone cannot arm a payload.
ARM_GATE: str = r'''
import os, sys
expected: bytes = b"NEVROTICK_NAMESPACE_CONTROL_ARM_V1\n"
raw: bytes = b""
while len(raw) <= len(expected):
    part: bytes = os.read(0, len(expected) + 1 - len(raw))
    if not part:
        break
    raw += part
if raw != expected or os.read(0, 1) != b"":
    raise SystemExit(73)
'''
DRIVER: str = ARM_GATE + r'''
import pathlib, subprocess, time
case: str = sys.argv[1]
if case not in ("healthy", "forced-timeout", "withheld-ack", "phase-failure"):
    raise SystemExit(74)
child: str = r"""
import os
for fd in (0, 1, 2):
    try:
        os.close(fd)
    except OSError:
        pass
import pathlib, sys, time
root: pathlib.Path = pathlib.Path('/tmp/nevrotick-control')
fd: int = os.open(root / 'ready', os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
os.write(fd, b'DETACHED_READY_V1\n')
os.close(fd)
deadline: float = time.monotonic() + 110.0
while time.monotonic() < deadline:
    if sys.argv[1] != 'forced-timeout' and (root / 'release').exists():
        release_fd: int = os.open(root / 'release', os.O_RDONLY | os.O_NOFOLLOW)
        try:
            release: bytes = os.read(release_fd, 19)
            if release != b'PARENT_RELEASE_V1\n':
                raise SystemExit(75)
        finally:
            os.close(release_fd)
        done_fd: int = os.open(root / 'done', os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        done: bytes = b'DETACHED_DONE_V1\n'
        try:
            if os.write(done_fd, done) != len(done):
                raise SystemExit(78)
        finally:
            os.close(done_fd)
        raise SystemExit(0)
    time.sleep(0.01)
raise SystemExit(76)
"""
process: subprocess.Popen[bytes] = subprocess.Popen(
    [sys.executable, '-I', '-S', '-c', child, case],
    stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
    stderr=subprocess.DEVNULL, close_fds=True, start_new_session=True,
)
# Keep the INITIAL app alive while its detached child waits for release. With
# --die-with-parent, exiting the app/monitor early can kill namespace init; a
# live-after-monitor oracle would therefore test the wrong lifecycle.
try:
    result: int = process.wait(timeout=110.0)
except subprocess.TimeoutExpired:
    raise SystemExit(77)
raise SystemExit(23 if case == 'phase-failure' and result == 0 else result)
'''


class Refusal(Exception):
    """Only fixed redacted error codes cross this boundary."""


class _Digest(Protocol):
    def update(self, raw: bytes) -> None: ...
    def hexdigest(self) -> str: ...


@dataclass(frozen=True)
class ProcStatus:
    pid: int
    parent: int
    namespace_pids: tuple[int, ...]
    state: str


@dataclass
class OwnedCase:
    """One owner for real handles; no numeric PID is ever signalled."""
    root: Path
    monitor: subprocess.Popen[bytes] | None = None
    monitor_fd: int = -1
    init_fd: int = -1
    proc_fd: int = -1
    info_read: int = -1
    info_write: int = -1
    block_read: int = -1
    block_write: int = -1
    arm_read: int = -1
    arm_write: int = -1
    trusted_init: bool = False
    cleanup_ack: bool = False
    monitor_reaped: bool = False
    consumer_ack: bool = False
    continuation: bool = False
    # ready marker plus BOTH pinned owners live, before release or timeout kill.
    detached_observed: bool = False
    # Child-created DONE read only after monitor exit 0 and physical init ACK.
    release_done_observed: bool = False
    # Deadline reached with live monitor and no release/DONE, before pinned kill.
    timeout_observed: bool = False
    identity_refusal_observed: bool = False
    consumer_refusal_observed: bool = False
    first_failure: str | None = None
    monitor_snapshot_taken: bool = False
    monitor_snapshot_status: MonitorSnapshotStatus = "unavailable"
    monitor_returncode_before_cleanup: int | None = None
    monitor_stderr_prefix: bytes = b""
    monitor_stderr_status: StderrStatus = "unavailable"
    monitor_stderr_close_status: StderrCloseStatus = "unavailable"
    # Preserve the phase outcome before cleanup can kill or reap its monitor.
    phase_returncode: int | None = None
    phase_output_bytes: int = 0
    phase_output_prefix: bytes = b""
    phase_output: bytes = b""
    phase_output_eof: bool = False
    evidence_required: bool = False
    evidence_ack: bool = False


@dataclass(frozen=True)
class CaseResult:
    case: Case
    status: str
    failure: str | None
    cleanup_ack: bool
    consumer_ack: bool
    monitor_reaped: bool
    detached_observed: bool
    release_done_observed: bool
    timeout_observed: bool
    identity_refusal_observed: bool
    consumer_refusal_observed: bool
    continuation: bool
    directory_removed: bool
    retained_directory: str | None
    monitor_snapshot_status: MonitorSnapshotStatus
    monitor_returncode_before_cleanup: int | None
    monitor_stderr_prefix_hex: str
    monitor_stderr_status: StderrStatus
    monitor_stderr_close_status: StderrCloseStatus


def _unique_object(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise Refusal("duplicate-json-key")
        result[key] = value
    return result


def _nonfinite(_value: str) -> object:
    raise Refusal("nonfinite-json")


def parse_info(raw: bytes) -> int:
    """Admit v0.9.0's closed info schema, retaining original-init PID only."""
    if not raw or len(raw) > INFO_LIMIT:
        raise Refusal("info-size")
    try:
        value: object = json.loads(raw.decode("ascii"), object_pairs_hook=_unique_object,
                                   parse_constant=_nonfinite)
    except (UnicodeError, ValueError, RecursionError) as error:
        raise Refusal("info-json") from error
    if (not isinstance(value, dict) or "child-pid" not in value
            or not set(value).issubset(NAMESPACE_FIELDS | {"child-pid"})):
        raise Refusal("info-fields")
    for name in NAMESPACE_FIELDS.intersection(value):
        namespace: object = value[name]
        if type(namespace) is not int or not 1 <= namespace <= 2**64 - 1:
            raise Refusal("info-namespace")
    pid: object = value["child-pid"]
    if type(pid) is not int or not 1 < pid <= 2**31 - 1:
        raise Refusal("info-pid")
    return pid


def _decimal(raw: str) -> int:
    if not raw.isascii() or not raw.isdecimal() or len(raw) > 10:
        raise Refusal("proc-integer")
    value: int = int(raw)
    if not 0 <= value <= 2**31 - 1:
        raise Refusal("proc-integer")
    return value


def parse_status(raw: bytes) -> ProcStatus:
    if not raw or len(raw) > STATUS_LIMIT:
        raise Refusal("proc-size")
    try:
        lines: list[str] = raw.decode("ascii").splitlines()
    except UnicodeError as error:
        raise Refusal("proc-encoding") from error
    fields: dict[str, str] = {}
    for line in lines:
        key: str
        separator: str
        value: str
        key, separator, value = line.partition(":")
        if not separator or key in fields:
            raise Refusal("proc-fields")
        fields[key] = value.strip()
    if not {"Pid", "PPid", "NSpid", "State"}.issubset(fields):
        raise Refusal("proc-missing")
    namespace_fields: list[str] = fields["NSpid"].split()
    state_fields: list[str] = fields["State"].split()
    if not 1 <= len(namespace_fields) <= 32 or not state_fields:
        raise Refusal("proc-shape")
    state_value: str = state_fields[0]
    if state_value not in {"R", "S", "D", "T", "t", "Z", "X", "I", "P"}:
        raise Refusal("proc-state")
    return ProcStatus(_decimal(fields["Pid"]), _decimal(fields["PPid"]),
                      tuple(_decimal(item) for item in namespace_fields), state_value)


def identity_matches(status: ProcStatus, original_pid: int, monitor_pid: int,
                     parent_depth: int, original_namespace: int, parent_namespace: int) -> bool:
    """Fixed --unshare-pid/default-init topology; no --pidns accepted."""
    return (status.pid == original_pid and status.parent == monitor_pid
            and status.state not in {"Z", "X"}
            and len(status.namespace_pids) == parent_depth + 1
            and status.namespace_pids[0] == original_pid
            and status.namespace_pids[-1] == 1
            and all(pid > 0 for pid in status.namespace_pids)
            and original_namespace != parent_namespace)


def _bounded_read(fd: int, limit: int) -> bytes:
    raw: bytes = b""
    while len(raw) <= limit:
        part: bytes = os.read(fd, min(4096, limit + 1 - len(raw)))
        if not part:
            break
        raw += part
    if len(raw) > limit:
        raise Refusal("read-limit")
    return raw


def _read_at(directory_fd: int, name: str, limit: int) -> bytes:
    fd: int = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC, dir_fd=directory_fd)
    try:
        return _bounded_read(fd, limit)
    finally:
        os.close(fd)


def _pidfd_ready(fd: int, timeout: float = 0.0) -> bool:
    if fd < 0:
        raise Refusal("missing-pidfd")
    poller: select.poll = select.poll()
    poller.register(fd, select.POLLIN)
    events: list[tuple[int, int]] = poller.poll(max(0, int(timeout * 1000)))
    for _number, flags in events:
        if flags & (select.POLLERR | select.POLLNVAL):
            raise Refusal("pidfd-poll")
        if flags & select.POLLIN:
            return True
    return False


def _await_retirement(fd: int, deadline: float) -> bool:
    while True:
        remaining: float = max(0.0, deadline - time.monotonic())
        if _pidfd_ready(fd, min(0.1, remaining)):
            return True
        if remaining <= 0:
            return False


def _close(owner: OwnedCase, name: str) -> None:
    fd: int = getattr(owner, name)
    if fd >= 0:
        setattr(owner, name, -1)
        os.close(fd)


def _first(owner: OwnedCase, code: str) -> None:
    if owner.first_failure is None:
        owner.first_failure = code


def _kill_pinned(fd: int) -> None:
    if fd >= 0 and not _pidfd_ready(fd):
        try:
            signal.pidfd_send_signal(fd, signal.SIGKILL)
        except ProcessLookupError:
            pass


def _write_marker(path: Path, raw: bytes) -> None:
    fd: int = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL |
                      os.O_NOFOLLOW | os.O_CLOEXEC, 0o600)
    try:
        if os.write(fd, raw) != len(raw):
            raise Refusal("marker-write")
    finally:
        os.close(fd)


def _marker_equals(path: Path, expected: bytes) -> bool:
    try:
        fd: int = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
    except FileNotFoundError:
        return False
    try:
        return _bounded_read(fd, len(expected)) == expected
    finally:
        os.close(fd)


def _read_info(owner: OwnedCase, deadline: float) -> bytes:
    raw: bytes = b""
    poller: select.poll = select.poll()
    poller.register(owner.info_read, select.POLLIN | select.POLLHUP)
    while time.monotonic() < deadline:
        events: list[tuple[int, int]] = poller.poll(50)
        if not events:
            continue
        part: bytes = os.read(owner.info_read, INFO_LIMIT + 1 - len(raw))
        if not part:
            return raw
        raw += part
        if len(raw) > INFO_LIMIT:
            raise Refusal("info-size")
    raise Refusal("info-deadline")


def _fixed_argv(bwrap: Path, python: Path, owner: OwnedCase, case: Case) -> list[str]:
    return [str(bwrap), "--unshare-user", "--unshare-pid", "--unshare-net",
            "--unshare-ipc", "--unshare-uts", "--die-with-parent", "--new-session",
            "--cap-drop", "ALL", "--ro-bind", "/", "/", "--proc", "/proc",
            "--dev", "/dev", "--tmpfs", "/tmp", "--bind", str(owner.root), GUEST_CONTROL,
            "--chdir", GUEST_CONTROL, "--clearenv", "--setenv", "PATH", "/usr/bin:/bin",
            "--info-fd", str(owner.info_write), "--block-fd", str(owner.block_read),
            "--", str(python), "-I", "-S", "-c", DRIVER, case]


def _bind_original_init(owner: OwnedCase, deadline: float, parent: ProcStatus,
                        parent_namespace: int) -> tuple[ProcStatus, int]:
    if owner.monitor is None:
        raise Refusal("missing-monitor")
    original_pid: int = parse_info(_read_info(owner, deadline))
    # Pin the proc directory across pidfd_open and the fresh status read. Never
    # reopen the numeric path afterward: that would reintroduce PID reuse.
    owner.proc_fd = os.open(f"/proc/{original_pid}", os.O_PATH | os.O_DIRECTORY | os.O_CLOEXEC)
    owner.init_fd = os.pidfd_open(original_pid, 0)
    fresh: ProcStatus = parse_status(_read_at(owner.proc_fd, "status", STATUS_LIMIT))
    namespace: int = os.stat("ns/pid", dir_fd=owner.proc_fd).st_ino
    if not identity_matches(fresh, original_pid, owner.monitor.pid,
                            len(parent.namespace_pids), namespace, parent_namespace):
        raise Refusal("init-identity")
    if _pidfd_ready(owner.init_fd) or _pidfd_ready(owner.monitor_fd):
        raise Refusal("init-early-exit")
    owner.trusted_init = True
    return fresh, namespace


def launch_operation(owner: OwnedCase, argv: Callable[[OwnedCase], list[str]],
                     parent: ProcStatus, parent_namespace: int, deadline: float,
                     *, environment: dict[str, str],
                     stdout: int | BinaryIO = subprocess.DEVNULL,
                     stderr: int | BinaryIO = subprocess.PIPE) -> tuple[ProcStatus, int]:
    """Shared launch/pin/bind owner; caller must retire even a partial launch.

    argv is trusted source, never a CLI payload. Both the fixed benign controls
    and closed Windows phases use this exact operation. No poll/wait is allowed
    between Popen and pinning the direct, unreaped monitor.
    """
    if (sys.platform != "linux" or sys.version_info < (3, 12)
            or os.getuid() == 0 or os.getuid() != os.geteuid()
            or os.getgid() != os.getegid() or threading.active_count() != 1
            or signal.getsignal(signal.SIGCHLD) != signal.SIG_DFL):
        raise Refusal("unsupported-execution-owner")
    owner.info_read, owner.info_write = os.pipe2(os.O_CLOEXEC)
    owner.block_read, owner.block_write = os.pipe2(os.O_CLOEXEC)
    owner.arm_read, owner.arm_write = os.pipe2(os.O_CLOEXEC)
    owner.monitor = subprocess.Popen(
        argv(owner), stdin=owner.arm_read, stdout=stdout, stderr=stderr,
        pass_fds=(owner.info_write, owner.block_read), close_fds=True,
        env=environment)
    owner.monitor_fd = os.pidfd_open(owner.monitor.pid, 0)
    for name in ("info_write", "block_read", "arm_read"):
        _close(owner, name)
    return _bind_original_init(owner, deadline, parent, parent_namespace)


def arm_operation(owner: OwnedCase) -> None:
    """Only a freshly bound live original init may receive block release + ARM."""
    if (not owner.trusted_init or _pidfd_ready(owner.init_fd)
            or _pidfd_ready(owner.monitor_fd)):
        raise Refusal("arm-refused")
    if os.write(owner.block_write, b"\n") != 1:
        raise Refusal("block-write")
    _close(owner, "block_write")
    if os.write(owner.arm_write, ARM_BYTES) != len(ARM_BYTES):
        raise Refusal("arm-write")
    _close(owner, "arm_write")


def require_retired(owner: OwnedCase) -> None:
    """Recheck physical init ACK and actual monitor reap at every cleanup effect."""
    if not (owner.trusted_init and owner.cleanup_ack and owner.monitor_reaped
            and _pidfd_ready(owner.init_fd)):
        raise Refusal("retirement-consumer-refused")


def consume_operation(owner: OwnedCase, consumer: Callable[[], None]) -> None:
    """Actual output consumption, after retirement, grants the next phase only."""
    require_retired(owner)
    consumer()
    owner.consumer_ack = True


def require_transition(owner: OwnedCase) -> None:
    require_retired(owner)
    if not owner.consumer_ack:
        raise Refusal("continuation-refused")
    require_evidence(owner)


def require_evidence(owner: OwnedCase) -> None:
    """Windows consumers owe an independent retained-byte acknowledgement."""
    require_retired(owner)
    if owner.evidence_required and not owner.evidence_ack:
        raise Refusal("retained-evidence-refused")


def finish_operation(owner: OwnedCase, work_deadline: float, cleanup_deadline: float) -> int:
    """Preserve original phase status; timeout retires through the same owner."""
    try:
        if owner.monitor is None:
            raise Refusal("missing-monitor")
        while time.monotonic() < work_deadline:
            # stdout is either DEVNULL (controls) or one merged, continuously
            # drained nonblocking pipe (Windows phases). Descendant-held EOF is
            # never awaited and never substitutes for original-init POLLIN.
            _drain_phase_output(owner, work_deadline)
            result: int | None = owner.monitor.poll()
            if result is not None:
                owner.monitor_reaped = True
                owner.phase_returncode = result
                break
            _pidfd_ready(owner.monitor_fd, 0.01)
        else:
            owner.phase_returncode = 124
        _drain_phase_output(owner, work_deadline)
    except Refusal as error:
        if str(error) not in {"phase-output-limit", "phase-output-deadline"}:
            raise
        _first(owner, str(error))
        # Preserve an already observed nonzero phase result.
        if owner.phase_returncode in (None, 0):
            owner.phase_returncode = 124 if str(error) == "phase-output-deadline" else 125
    finally:
        _snapshot_monitor_exit(owner)
        if (owner.monitor_snapshot_status == "exited"
                and owner.monitor_returncode_before_cleanup not in (None, 0)):
            owner.phase_returncode = owner.monitor_returncode_before_cleanup
        _cleanup(owner, cleanup_deadline)
    require_retired(owner)
    # Physical init ACK and monitor reap close every legitimate writer. Drain
    # the final buffered tail now, before any semantic/capture consumer or close.
    try:
        _drain_phase_output(owner, cleanup_deadline)
        if owner.monitor is not None and owner.monitor.stdout is not None and not owner.phase_output_eof:
            raise Refusal("phase-output-eof-unavailable")
    except Refusal as error:
        _first(owner, str(error))
        if owner.phase_returncode in (None, 0):
            owner.phase_returncode = 125
    if owner.phase_returncode is None:
        raise Refusal("phase-status-unavailable")
    return owner.phase_returncode


def _drain_phase_output(owner: OwnedCase, deadline: float | None = None) -> None:
    if owner.monitor is None or owner.monitor.stdout is None:
        return
    if owner.phase_output_eof:
        return
    if owner.phase_output_bytes > 2097152:
        raise Refusal("phase-output-limit")
    descriptor: int = owner.monitor.stdout.fileno()
    os.set_blocking(descriptor, False)
    while True:
        if deadline is not None and time.monotonic() >= deadline:
            raise Refusal("phase-output-deadline")
        try:
            part: bytes = os.read(descriptor, min(65536, 2097153 - owner.phase_output_bytes))
        except BlockingIOError:
            return
        if deadline is not None and time.monotonic() >= deadline:
            raise Refusal("phase-output-deadline")
        if not part:
            owner.phase_output_eof = True
            return
        owner.phase_output_bytes += len(part)
        owner.phase_output_prefix = (owner.phase_output_prefix + part)[:STDERR_LIMIT]
        owner.phase_output = (owner.phase_output + part)[:2097152]
        if owner.phase_output_bytes > 2097152:
            raise Refusal("phase-output-limit")


def close_operation(owner: OwnedCase) -> None:
    """Unknown retirement retains the live gates and pinned custody for its owner."""
    _collect_stderr(owner)
    _close_stderr(owner)
    require_retired(owner)
    if owner.monitor is not None and owner.monitor.stdout is not None:
        owner.monitor.stdout.close()
    for name in ("arm_write", "block_write", "info_read", "info_write", "arm_read",
                 "block_read", "proc_fd", "init_fd", "monitor_fd"):
        _close(owner, name)


def _snapshot_monitor_exit(owner: OwnedCase) -> None:
    """Freeze the original direct child's exit observation before the first kill."""
    if owner.monitor_snapshot_taken:
        return
    owner.monitor_snapshot_taken = True
    if owner.monitor is None or owner.monitor_fd < 0:
        return
    try:
        owner.monitor_returncode_before_cleanup = owner.monitor.poll()
        owner.monitor_snapshot_status = (
            "running" if owner.monitor_returncode_before_cleanup is None else "exited")
    except (OSError, ValueError, subprocess.SubprocessError):
        owner.monitor_snapshot_status = "poll-error"


def _collect_stderr(owner: OwnedCase) -> None:
    """Read at most 2048 prefix bytes plus one overflow probe, without waiting.

    'open' means no EOF observed, including EAGAIN; it is explicitly incomplete.
    These bytes/statuses never grant retirement, continuation or a case pass.
    """
    if (owner.monitor is None or owner.monitor.stderr is None
            or owner.monitor_stderr_status in {"eof", "truncated", "read-error"}):
        return
    try:
        fd: int = owner.monitor.stderr.fileno()
        os.set_blocking(fd, False)
        owner.monitor_stderr_status = "open"
        while len(owner.monitor_stderr_prefix) <= STDERR_LIMIT:
            part: bytes = os.read(fd, STDERR_LIMIT + 1 - len(owner.monitor_stderr_prefix))
            if not part:
                owner.monitor_stderr_status = "eof"
                return
            raw: bytes = owner.monitor_stderr_prefix + part
            owner.monitor_stderr_prefix = raw[:STDERR_LIMIT]
            if len(raw) > STDERR_LIMIT:
                owner.monitor_stderr_status = "truncated"
                return
    except BlockingIOError:
        return
    except (OSError, ValueError):
        owner.monitor_stderr_status = "read-error"


def _close_stderr(owner: OwnedCase) -> None:
    """Always release the owned Popen pipe, independently of diagnostics/ACK."""
    if owner.monitor is None or owner.monitor.stderr is None:
        return
    try:
        owner.monitor.stderr.close()
        owner.monitor_stderr_close_status = "closed"
    except (OSError, ValueError):
        owner.monitor_stderr_close_status = "close-error"


def _reap_monitor(owner: OwnedCase, deadline: float) -> None:
    if owner.monitor is None:
        raise Refusal("missing-monitor")
    if owner.monitor_fd < 0:
        raise Refusal("missing-monitor-pidfd")
    try:
        owner.monitor.wait(timeout=max(0.0, deadline - time.monotonic()))
    except subprocess.TimeoutExpired as error:
        raise Refusal("monitor-deadline") from error
    owner.monitor_reaped = True


def _cleanup(owner: OwnedCase, deadline: float) -> None:
    """Unknown init: close ARM FIRST, kill only pinned monitor, retain tree."""
    _snapshot_monitor_exit(owner)
    _collect_stderr(owner)
    if not owner.trusted_init:
        _close(owner, "arm_write")
        _kill_pinned(owner.monitor_fd)
        _close(owner, "block_write")
        if owner.monitor is not None:
            _reap_monitor(owner, deadline)
        return
    if not owner.cleanup_ack:
        _kill_pinned(owner.init_fd)
        _kill_pinned(owner.monitor_fd)
        owner.cleanup_ack = _await_retirement(owner.init_fd, deadline)
    if not owner.cleanup_ack:
        _first(owner, "retirement-unknown")
        return
    _reap_monitor(owner, deadline)
    # Deliberate identity refusal keeps gates owned until physical init ACK.
    _close(owner, "arm_write")
    _close(owner, "block_write")


def _publish_continuation(owner: OwnedCase) -> None:
    # Recheck the physical handle AT the effect. Flags alone cannot publish.
    try:
        require_transition(owner)
    except Refusal as error:
        raise Refusal("continuation-refused")
    _write_marker(owner.root / "continuation", CONTINUE_BYTES)
    owner.continuation = _marker_equals(owner.root / "continuation", CONTINUE_BYTES)
    if not owner.continuation:
        raise Refusal("continuation-readback")


def _remove_completed(owner: OwnedCase) -> bool:
    try:
        require_retired(owner)
    except Refusal:
        return False
    # No recursive deletion. Unexpected files preserve the directory and fail.
    for name in ("ready", "release", "done", "continuation"):
        try:
            (owner.root / name).unlink()
        except FileNotFoundError:
            pass
    owner.root.rmdir()
    return True


def _observe_ready(owner: OwnedCase, deadline: float) -> None:
    """File barrier, not elapsed sleep: require ready and both owners live."""
    while time.monotonic() < deadline:
        if _pidfd_ready(owner.monitor_fd) or _pidfd_ready(owner.init_fd):
            raise Refusal("owner-exited-before-release")
        if _marker_equals(owner.root / "ready", READY_BYTES):
            # Bookend the file observation with fresh physical handle checks.
            if _pidfd_ready(owner.monitor_fd) or _pidfd_ready(owner.init_fd):
                raise Refusal("owner-exited-at-ready")
            owner.detached_observed = True
            return
        _pidfd_ready(owner.init_fd, 0.01)
    raise Refusal("ready-deadline")


def _run_case(case: Case, bwrap: Path, python: Path, parent: ProcStatus,
              parent_namespace: int, work_deadline: float, cleanup_deadline: float) -> CaseResult:
    owner: OwnedCase = OwnedCase(Path(tempfile.mkdtemp(prefix="nevrotick-retirement-")))
    case_deadline: float = min(work_deadline, time.monotonic() + CASE_SECONDS)
    removed: bool = False
    try:
        bound_status: ProcStatus
        bound_namespace: int
        bound_status, bound_namespace = launch_operation(
            owner, lambda item: _fixed_argv(bwrap, python, item, case), parent,
            parent_namespace, min(case_deadline, time.monotonic() + 3.0),
            environment={"PATH": "/usr/bin:/bin", "LANG": "C"})
        if case == "identity-refusal":
            # Decision mismatch injected ONLY AFTER binding the genuine init.
            if identity_matches(bound_status, bound_status.pid, owner.monitor.pid + 1,
                                len(parent.namespace_pids), bound_namespace, parent_namespace):
                raise Refusal("identity-refusal-bypassed")
            owner.identity_refusal_observed = True
            owner.consumer_ack = False
            _cleanup(owner, cleanup_deadline)
            if any((owner.root / name).exists() for name in ("ready", "release", "done")):
                raise Refusal("unarmed-payload-effect")
        else:
            arm_operation(owner)
            _observe_ready(owner, case_deadline)
            if case == "forced-timeout":
                if _await_retirement(owner.init_fd, case_deadline):
                    raise Refusal("timeout-control-ended-early")
                if _pidfd_ready(owner.monitor_fd):
                    raise Refusal("timeout-monitor-ended-early")
                if any((owner.root / name).exists() for name in ("release", "done")):
                    raise Refusal("timeout-unrequested-release")
                owner.timeout_observed = True
                if finish_operation(owner, case_deadline, cleanup_deadline) != 124:
                    raise Refusal("timeout-status")
            else:
                _write_marker(owner.root / "release", RELEASE_BYTES)
                expected_status: int = 23 if case == "phase-failure" else 0
                if finish_operation(owner, case_deadline, cleanup_deadline) != expected_status:
                    raise Refusal("monitor-exit")
                owner.release_done_observed = _marker_equals(owner.root / "done", DONE_BYTES)
                if not owner.release_done_observed:
                    raise Refusal("release-done-missing")
            if case not in {"withheld-ack", "phase-failure"}:
                def consume_control() -> None:
                    if case == "forced-timeout":
                        if not owner.timeout_observed:
                            raise Refusal("timeout-consumer")
                    elif not _marker_equals(owner.root / "done", DONE_BYTES):
                        raise Refusal("release-consumer")
                consume_operation(owner, consume_control)
                _publish_continuation(owner)
        if case in {"identity-refusal", "withheld-ack", "phase-failure"}:
            if (owner.root / "continuation").exists():
                raise Refusal("forbidden-continuation")
            try:
                _publish_continuation(owner)
            except Refusal as error:
                if str(error) != "continuation-refused":
                    raise
                owner.consumer_refusal_observed = True
            else:
                raise Refusal("consumer-refusal-bypassed")
            if (owner.root / "continuation").exists():
                raise Refusal("forbidden-continuation")
    except Refusal as error:
        _first(owner, str(error))
    except (OSError, ValueError, subprocess.SubprocessError):
        _first(owner, "mechanism-operation")
    finally:
        try:
            try:
                _cleanup(owner, cleanup_deadline)
            except (OSError, Refusal, subprocess.SubprocessError):
                _first(owner, "cleanup-operation")
        finally:
            # Cover launch/pin/binding failure and cleanup interruption alike.
            # No EOF wait or diagnostics error can consume cleanup custody.
            try:
                _collect_stderr(owner)
            finally:
                _close_stderr(owner)
        try:
            removed = _remove_completed(owner)
        except OSError:
            _first(owner, "directory-retained")
        for name in ("arm_write", "block_write", "info_read", "info_write", "arm_read",
                     "block_read", "proc_fd", "init_fd", "monitor_fd"):
            # Keep a verified-but-unacknowledged init's gates owned until process
            # exit. ARM has never been sent for identity refusal, so eventual EOF
            # still refuses. No new case is admitted after this incomplete row.
            if (name in {"arm_write", "block_write"} and owner.trusted_init
                    and not owner.cleanup_ack):
                continue
            try:
                _close(owner, name)
            except OSError:
                _first(owner, "fd-close")
    expected_continuation: bool = case in {"healthy", "forced-timeout"}
    passed: bool = (owner.first_failure is None and owner.trusted_init and owner.cleanup_ack
                    and owner.monitor_reaped and removed
                    and owner.continuation == expected_continuation
                    and (case == "identity-refusal" or owner.detached_observed)
                    and (case not in {"healthy", "withheld-ack", "phase-failure"} or owner.release_done_observed)
                    and (case != "phase-failure" or owner.phase_returncode == 23)
                    and (case != "forced-timeout" or owner.timeout_observed)
                    and (case != "identity-refusal" or owner.identity_refusal_observed)
                    and (expected_continuation or owner.consumer_refusal_observed))
    return CaseResult(case, "PASS" if passed else "INCOMPLETE", owner.first_failure,
                      owner.cleanup_ack, owner.consumer_ack, owner.monitor_reaped,
                      owner.detached_observed, owner.release_done_observed,
                      owner.timeout_observed, owner.identity_refusal_observed,
                      owner.consumer_refusal_observed, owner.continuation, removed,
                      None if removed else str(owner.root),
                      owner.monitor_snapshot_status, owner.monitor_returncode_before_cleanup,
                      owner.monitor_stderr_prefix.hex(), owner.monitor_stderr_status,
                      owner.monitor_stderr_close_status)


def _file_hash(path: Path, maximum: int) -> str:
    fd: int = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
    try:
        info: os.stat_result = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_size > maximum:
            raise Refusal("identity-file")
        if info.st_mode & (stat.S_ISUID | stat.S_ISGID):
            raise Refusal("privileged-tool")
        digest: _Digest = hashlib.sha256()
        consumed: int = 0
        while consumed <= maximum:
            chunk: bytes = os.read(fd, min(65536, maximum + 1 - consumed))
            if not chunk:
                return digest.hexdigest()
            consumed += len(chunk)
            if consumed > maximum:
                raise Refusal("identity-file-growth")
            digest.update(chunk)
        raise Refusal("identity-file-growth")
    finally:
        os.close(fd)


def qualify() -> dict[str, object]:
    start: float = time.monotonic()
    cleanup_deadline: float = start + BATCH_SECONDS
    work_deadline: float = cleanup_deadline - CLEANUP_RESERVE
    report: dict[str, object] = {
        "schema_version": 1, "scope": "linux-namespace-retirement-mechanism-only",
        "status": "incomplete", "cases": [], "first_failure": None,
        "batch_seconds": BATCH_SECONDS, "cleanup_reserve_seconds": CLEANUP_RESERVE}
    results: list[dict[str, object]] = []
    try:
        if (sys.platform != "linux" or sys.version_info < (3, 12)
                or os.getuid() == 0 or os.getuid() != os.geteuid()
                or os.getgid() != os.getegid() or threading.active_count() != 1
                or signal.getsignal(signal.SIGCHLD) != signal.SIG_DFL):
            raise Refusal("unsupported-execution-owner")
        if not hasattr(os, "pidfd_open") or not hasattr(signal, "pidfd_send_signal"):
            raise Refusal("pidfd-unavailable")
        selected: str | None = shutil.which("bwrap")
        if selected is None:
            raise Refusal("bwrap-unavailable")
        bwrap: Path = Path(selected).resolve(strict=True)
        python: Path = Path(sys.executable).resolve(strict=True)
        source: Path = Path(__file__).resolve(strict=True)
        proc_fd: int = os.open("/proc/self", os.O_PATH | os.O_DIRECTORY | os.O_CLOEXEC)
        try:
            parent: ProcStatus = parse_status(_read_at(proc_fd, "status", STATUS_LIMIT))
            parent_namespace: int = os.stat("ns/pid", dir_fd=proc_fd).st_ino
        finally:
            os.close(proc_fd)
        report["identity"] = {
            "source_sha256": _file_hash(source, 262144),
            "tests_sha256": _file_hash(source.with_name("test_namespace_retirement.py"), 262144),
            "python": str(python), "python_version": sys.version[:256],
            "python_sha256": _file_hash(python, 67108864),
            "bwrap": str(bwrap), "bwrap_sha256": _file_hash(bwrap, 67108864),
            "kernel": os.uname().release[:256], "uid": os.getuid(), "gid": os.getgid(),
            "parent_pid_namespace": parent_namespace}
        for case in CASES:
            if time.monotonic() >= work_deadline:
                raise Refusal("batch-work-deadline")
            result: CaseResult = _run_case(case, bwrap, python, parent, parent_namespace,
                                          work_deadline, cleanup_deadline)
            results.append(dict(vars(result)))
            if result.status != "PASS":
                report["first_failure"] = result.failure or "case-incomplete"
                break
        if len(results) == len(CASES) and all(row["status"] == "PASS" for row in results):
            report["status"] = "qualified"
    except Refusal as error:
        report["first_failure"] = str(error)
    except (OSError, ValueError):
        report["first_failure"] = "qualification-operation"
    report["cases"] = results
    report["elapsed_seconds"] = round(time.monotonic() - start, 3)
    if time.monotonic() > cleanup_deadline:
        report["status"] = "incomplete"
        if report["first_failure"] is None:
            report["first_failure"] = "batch-total-deadline"
    return report


def main(argv: list[str] | None = None) -> int:
    parser: argparse.ArgumentParser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--qualify", action="store_true", required=True)
    parser.add_argument("--json", type=Path, required=True)
    args: argparse.Namespace = parser.parse_args(argv)
    report: dict[str, object] = qualify()
    raw: bytes = (json.dumps(report, sort_keys=True, allow_nan=False) + "\n").encode("utf-8")
    if len(raw) > 65536:
        print("namespace-retirement: report-limit", file=sys.stderr)
        return 2
    try:
        _write_marker(args.json, raw)
    except (OSError, Refusal):
        print("namespace-retirement: report-write-refused", file=sys.stderr)
        return 2
    return 0 if report["status"] == "qualified" else 1


if __name__ == "__main__":
    raise SystemExit(main())
