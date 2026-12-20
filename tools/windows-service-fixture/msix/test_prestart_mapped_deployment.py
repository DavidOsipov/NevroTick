# SPDX-License-Identifier: GPL-2.0-only

from collections.abc import Callable
from dataclasses import replace
from hashlib import sha256
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import threading
from threading import Event, Thread
from time import monotonic, sleep
from traceback import format_exception
import unittest
from typing import BinaryIO, Literal
from unittest.mock import Mock, patch

from prestart_deployment_owner import launch_rendered_prestart_session
from prestart_deployment_session import PrestartCaptures
from prestart_mapped_deployment import MappedDeploymentAttempt, MappedDeploymentProcess
from prestart_receipts import PrestartObservation, PrestartProbe, ReceiptRefused
import test_prestart_deployment_session as fixtures
import test_prestart_receipts as receipts
import prestart_mapped_deployment as mapped


def commit(folder: Path, name: str, data: bytes) -> None:
    with (folder / name).open("xb") as stream:
        stream.write(data)
    with (folder / (name + ".commit")).open("xb"):
        pass


class WorkerPipes:
    """Observe just the mapped host's two real pipes and lose selected close acknowledgements."""

    def __init__(self, lost: tuple[str, ...]) -> None:
        self.lost: tuple[str, ...] = lost
        self.pairs: list[tuple[int, int]] = []
        self.attempts: list[tuple[int, Thread]] = []
        self.released: list[int] = []

    def __getattr__(self, name: str) -> object:
        return getattr(os, name)

    def pipe(self) -> tuple[int, int]:
        pair: tuple[int, int] = os.pipe()
        self.pairs.append(pair)
        return pair

    def close(self, fd: int) -> None:
        self.attempts.append((fd, threading.current_thread()))
        if fd in self.released:
            raise AssertionError("worker retried a released descriptor")
        os.close(fd)
        self.released.append(fd)
        if ("request" in self.lost and fd == self.pairs[0][0]
                or "reply" in self.lost and fd == self.pairs[1][1]):
            raise OSError("private worker close diagnostic")


class MappedDeploymentTests(unittest.TestCase):
    def assert_worker_retired(self, pipes: WorkerPipes, host: MappedDeploymentProcess) -> None:
        (request, _), (_, reply) = pipes.pairs
        self.assertFalse(host._thread.is_alive())
        self.assertTrue(host.stdin.closed and host.stdout.closed)
        self.assertEqual(pipes.attempts, [(reply, host._thread), (request, host._thread)])
        self.assertEqual(pipes.released, [reply, request])

    def exercise(self, *, crossed_retirement: bool, lost: tuple[str, ...] = ()) -> None:
        launch = fixtures.FullPrestartLaunchTests()
        launch.setUp()
        self.addCleanup(launch.doCleanups)
        fixture = launch.full
        work = monotonic() + 3
        retirement = work + 1
        native_observations: list[float] = []
        commands: list[bytes] = []
        failure: list[BaseException] = []
        diagnostic = b"private inert watchdog diagnostic\n"
        result: PrestartObservation | None = None
        refused: BaseException | None = None
        captures: PrestartCaptures = PrestartCaptures()
        pipes: WorkerPipes = WorkerPipes(lost)
        native_settled = Event()
        test = self
        with (
            TemporaryDirectory() as temp,
            fixture.actor(b"A", fixture.access) as access,
            fixture.actor(b"U", fixture.standard) as standard,
        ):
            root = Path(temp)
            inbox, outbox = root / "in", root / "out"
            inbox.mkdir()
            outbox.mkdir()
            run = fixture.bind(access, standard)
            responses = (*fixture.script, (b"R", fixture.deployment.retired))

            def wait_for(path: Path) -> None:
                while not path.exists():
                    if monotonic() >= retirement:
                        raise TimeoutError("inert mapped commit missing")
                    sleep(0.002)

            def peer() -> None:
                try:
                    wait_for(inbox / "deployment-activation.bin.commit")
                    activation = (inbox / "deployment-activation.bin").read_bytes()
                    header, _, entry = activation.partition(b"\n")
                    test.assertEqual(header, (
                        f"nevrotick-prestart-activation-v1 {run.id} {len(entry)} {sha256(entry).hexdigest()}"
                    ).encode("ascii"))
                    test.assertIn(b"[bool]$fullPrestart = $true\n", entry)
                    test.assertIn(f"[guid]$expectedRunId = '{run.id}'\n".encode("ascii"), entry)
                    for index, (command, frame) in enumerate(responses, 1):
                        leaf = inbox / f"request-{index}.bin"
                        wait_for(leaf.with_suffix(".bin.commit"))
                        observed = leaf.read_bytes()
                        commands.append(observed)
                        if command != observed:
                            raise AssertionError((command, observed))
                        commit(outbox, f"reply-{index}.bin", frame)
                    wire = b"".join(frame for _, frame in responses)
                    commit(outbox, "watchdog.stdout.bin", wire)
                    commit(outbox, "watchdog.stderr.bin", diagnostic)
                    commit(outbox, "relay.json", json.dumps({
                        "run": str(run.id), "commands": b"".join(commands).decode("ascii"),
                        "reply_count": len(responses), "launch_attempted": True, "transport_ok": True,
                        "retired": True, "watchdog_pid": 881, "watchdog_exit": 0, "stdout_eof": True,
                        "stderr_eof": True, "stdout_sha256": sha256(wire).hexdigest(),
                        "stderr_sha256": sha256(diagnostic).hexdigest(),
                    }).encode("utf-8"))
                except BaseException as error:
                    failure.append(error)
                finally:
                    native_settled.set()

            remote = Thread(target=peer)

            class Guest:
                def prepare(self, full, deadline, retirement_deadline):
                    test.assertEqual(full, run)
                    test.assertIs(full.provisioning_actor, access)
                    test.assertIs(full.standard_actor, standard)
                    test.assertEqual((deadline, retirement_deadline), (work, retirement))
                    test.assertFalse((inbox / "deployment-activation.bin.commit").exists())
                    remote.start()

                def confirm_native(self, cutoff):
                    native_observations.append(cutoff)
                    test.assertTrue(native_settled.wait(timeout=max(0, cutoff - monotonic())))
                    return (882 if crossed_retirement else 881), diagnostic

                def request_retirement(self, _cutoff):
                    test.fail("successful handoff called startup rollback")

                def wait_retired(self, _cutoff):
                    test.fail("successful handoff used startup settlement")

            provisioning = fixtures.ScriptedOwnerAttempt("provisioning", [], access)
            ordinary = fixtures.ScriptedOwnerAttempt("standard", [], standard)
            deployment = MappedDeploymentAttempt(inbox, outbox, Guest())

            try:
                with patch.object(mapped, "os", pipes), patch.object(threading, "excepthook") as escaped:
                    try:
                        result = launch_rendered_prestart_session(
                            launch.run, provisioning, ordinary, deployment, launch.rendered_inputs(), work, retirement,
                            captures=captures,
                        )
                    except (ReceiptRefused, ExceptionGroup) as error:
                        refused = error
            finally:
                if remote.ident is not None:
                    remote.join(timeout=max(0.0, retirement - monotonic()))
                    self.assertFalse(remote.is_alive())
            self.assertEqual(failure, [])
            self.assertEqual(b"".join(commands), b"SCICOAUFR")
            self.assertEqual(native_observations, [retirement])
            self.assertEqual(access.requests, [b"A", b""])
            self.assertEqual(standard.requests, [b"U", b""])
            self.assertTrue(access.retired_exit.is_set() and standard.retired_exit.is_set())
            self.assert_worker_retired(pipes, deployment._host)
            fixture.assert_captures(
                captures, deployment._host,
                (PrestartProbe.ACCESS, access, replace(fixture.fixture.access, actor=access)),
                (PrestartProbe.STANDARD, standard, replace(fixture.fixture.standard, actor=standard)),
            )
        expected: list[str] = []
        if crossed_retirement:
            expected.append("deployment relay native observation differs")
        if "reply" in lost:
            expected.append("deployment relay reply pipe close failed")
        if "request" in lost:
            expected.append("deployment relay request pipe close failed")
        if expected:
            self.assertIsNone(result, "unconfirmed retirement returned a joined observation")
            self.assertIsNotNone(refused)
            errors: tuple[BaseException, ...] = (
                refused.exceptions if isinstance(refused, ExceptionGroup) else (refused,)
            )
            self.assertTrue(all(isinstance(error, ReceiptRefused) for error in errors))
            self.assertEqual([str(error) for error in errors], expected)
            self.assertNotIn("private worker close diagnostic", "".join(format_exception(refused)))
        else:
            self.assertIsNone(refused)
            self.assertEqual(result, fixtures.PrestartObservation(
                run.id, launch.artifact.archive.sha256, ((528, 528, 528), (528, 16, 16)), receipts.EXPECTED_PRIVILEGES,
                (3, 1),
            ))
        escaped.assert_not_called()

    def test_full_supervisor_joins_both_access_owners_and_mapped_deployment_reply(self) -> None:
        self.exercise(crossed_retirement=False)

    def test_native_watchdog_identity_must_match_even_with_complete_mapped_transcript(self) -> None:
        self.exercise(crossed_retirement=True)

    def test_unconfirmed_request_close_withholds_joined_observation(self) -> None:
        self.exercise(crossed_retirement=False, lost=("request",))

    def test_unconfirmed_reply_close_withholds_joined_observation(self) -> None:
        self.exercise(crossed_retirement=False, lost=("reply",))

    def test_crossed_native_observation_precedes_both_close_failures(self) -> None:
        self.exercise(crossed_retirement=True, lost=("request", "reply"))

    def test_failed_activation_retires_original_guest_and_unadmitted_pipes(self) -> None:
        for mode in ("preparation", "before-commit", "after-commit", "unconfirmed-native", "both"):
            with self.subTest(mode=mode):
                launch = fixtures.FullPrestartLaunchTests()
                launch.setUp()
                self.addCleanup(launch.doCleanups)
                work, retirement = launch.work_deadline, launch.retirement_deadline
                events = []
                committed: bool = mode in ("after-commit", "unconfirmed-native", "both")
                pipes: WorkerPipes = WorkerPipes(("reply",) if mode == "both" else ())
                entered = Event()
                bridge = MappedDeploymentProcess._bridge
                test = self
                with (
                    TemporaryDirectory() as temp,
                    launch.full.actor(b"") as access,
                    launch.full.actor(b"") as standard,
                ):
                    inbox, outbox = Path(temp) / "in", Path(temp) / "out"
                    inbox.mkdir()
                    outbox.mkdir()
                    marker = inbox / "deployment-activation.bin.commit"

                    class Guest:
                        def prepare(self, _run, _work, _retirement):
                            test.assertTrue(entered.wait(timeout=max(0, work - monotonic())))
                            events.append("prepare")
                            if mode == "preparation":
                                raise OSError("controlled activation refusal")

                        def confirm_native(self, _cutoff):
                            test.fail("unadmitted pipe used the positive transcript observer")

                        def request_retirement(self, cutoff):
                            test.assertEqual(cutoff, retirement)
                            test.assertEqual(marker.exists(), committed)
                            events.append("signal")

                        def wait_retired(self, cutoff):
                            test.assertEqual(cutoff, retirement)
                            test.assertEqual(events, ["prepare", "signal"])
                            events.append("observe")
                            if mode in ("unconfirmed-native", "both"):
                                raise TimeoutError("original native settlement unconfirmed")

                    original = mapped.publish_deployment_activation

                    def observe_bridge(host, request, reply):
                        entered.set()
                        bridge(host, request, reply)

                    def refuse(*arguments):
                        if committed:
                            original(*arguments)
                        raise OSError("controlled activation refusal")

                    attempt = MappedDeploymentAttempt(inbox, outbox, Guest())
                    provisioning = fixtures.ScriptedOwnerAttempt("provisioning", [], access)
                    ordinary = fixtures.ScriptedOwnerAttempt("standard", [], standard)
                    with (
                        patch.object(mapped, "publish_deployment_activation", side_effect=refuse),
                        patch.object(mapped, "os", pipes),
                        patch.object(MappedDeploymentProcess, "_bridge", observe_bridge),
                        patch.object(threading, "excepthook") as escaped,
                    ):
                        with self.assertRaises((OSError, BaseExceptionGroup)) as problem:
                            launch_rendered_prestart_session(
                                launch.run, provisioning, ordinary, attempt, launch.rendered_inputs(), work, retirement,
                                captures=PrestartCaptures(),
                            )
                    self.assert_worker_retired(pipes, attempt._host)
                    if mode in ("unconfirmed-native", "both"):
                        primary, retirement_problem = problem.exception.exceptions
                        self.assertIsInstance(primary, OSError)
                        if mode == "both":
                            self.assertIsInstance(retirement_problem, ExceptionGroup)
                            retirement_problem, close = retirement_problem.exceptions
                            self.assertIsInstance(close, ReceiptRefused)
                            self.assertEqual(str(close), "deployment relay reply pipe close failed")
                        self.assertIsInstance(retirement_problem, TimeoutError)
                        self.assertEqual(str(retirement_problem), "original native settlement unconfirmed")
                    else:
                        primary = problem.exception
                    self.assertEqual(str(primary), "controlled activation refusal")
                    self.assertEqual(events, ["prepare", "signal", "observe"])
                    escaped.assert_not_called()
                    self.assertFalse(list(inbox.glob("request-*")))
                    for peer in (access, standard):
                        self.assertEqual(peer.requests, [b""])
                        self.assertTrue(peer.retired_exit.is_set())

    def test_unread_reply_larger_than_pipe_capacity_cannot_hold_the_bridge_past_deadline(self) -> None:
        from fcntl import F_SETPIPE_SZ, fcntl

        fixture = fixtures.FullPrestartSessionTests()
        fixture.setUp()
        with TemporaryDirectory() as temp:
            root = Path(temp)
            inbox, outbox = root / "in", root / "out"
            inbox.mkdir()
            outbox.mkdir()
            work = monotonic() + 1
            retirement = work + 0.5
            owner: MappedDeploymentProcess = MappedDeploymentProcess(
                fixture.bind(object(), object()), inbox, outbox, work, retirement, lambda _cutoff: (881, b""),
            )
            owner._start_bridge()
            try:
                fcntl(owner.stdout.fileno(), F_SETPIPE_SZ, 4096)
                owner.stdin.write(b"S")
                while not (inbox / "request-1.bin.commit").exists():
                    self.assertLess(monotonic(), work, "request was not committed")
                    sleep(0.002)
                commit(outbox, "reply-1.bin", fixtures.frame(b"x" * 24000))
                owner._thread.join(timeout=max(0.0, retirement + 1 - monotonic()))
                self.assertFalse(owner._thread.is_alive())
                self.assertIsInstance(owner._error, TimeoutError)
                self.assertEqual(len(owner._forwarded), 24004)
            finally:
                owner.stdin.close()
                owner.stdout.close()

    def test_expired_publication_leaves_the_same_slot_available_for_retirement(self) -> None:
        self.exercise_expired_publication(())

    def test_expiry_precedes_later_worker_close_failure(self) -> None:
        self.exercise_expired_publication(("reply",))

    def exercise_expired_publication(self, lost: tuple[str, ...]) -> None:
        fixture = fixtures.FullPrestartSessionTests()
        fixture.setUp()
        pipes: WorkerPipes = WorkerPipes(lost)
        with TemporaryDirectory() as temp, patch.object(mapped, "os", pipes):
            root = Path(temp)
            inbox, outbox = root / "in", root / "out"
            inbox.mkdir()
            outbox.mkdir()
            run = fixture.bind(object(), object())
            work = monotonic() + 5
            retirement = work + 2
            leaf = inbox / "request-1.bin"
            samples: list[float] = []
            forced_expiry = False
            wire = fixture.deployment.retired
            diagnostic = b"original terminal diagnostic"
            owner: MappedDeploymentProcess = MappedDeploymentProcess(
                run, inbox, outbox, work, retirement, lambda _cutoff: (881, diagnostic),
            )
            owner._start_bridge()

            def sample_time() -> float:
                nonlocal forced_expiry
                if not forced_expiry and leaf.exists():
                    forced_expiry = True
                    samples.append(work)
                    return work
                return monotonic()

            try:
                with patch.object(mapped, "monotonic", side_effect=sample_time):
                    owner.stdin.write(b"S")
                    while owner._work_expired is None:
                        self.assertLess(monotonic(), work, "work expiry was not observed")
                        sleep(0.002)
                    self.assertFalse(leaf.exists())
                    self.assertFalse(leaf.with_suffix(".bin.commit").exists())
                    owner.stdin.write(b"R")
                    owner.stdin.close()
                    while not leaf.with_suffix(".bin.commit").exists():
                        self.assertLess(monotonic(), work, "retirement slot was not committed")
                        sleep(0.002)
                self.assertEqual(leaf.read_bytes(), b"R")
                commit(outbox, "reply-1.bin", wire)
                commit(outbox, "watchdog.stdout.bin", wire)
                commit(outbox, "watchdog.stderr.bin", diagnostic)
                commit(outbox, "relay.json", json.dumps({
                    "run": str(run.id), "commands": "R", "reply_count": 1, "launch_attempted": True,
                    "transport_ok": True, "retired": True, "watchdog_pid": 881, "watchdog_exit": 0,
                    "stdout_eof": True, "stderr_eof": True, "stdout_sha256": sha256(wire).hexdigest(),
                    "stderr_sha256": sha256(diagnostic).hexdigest(),
                }).encode())
                self.assertEqual(owner.stdout.readall(), wire)
                owner.stdout.close()
                if lost:
                    with self.assertRaises(ExceptionGroup) as refusal:
                        owner.wait_retired(retirement)
                    expiry, close = refusal.exception.exceptions
                    self.assertIs(expiry, owner._work_expired)
                    self.assertIsInstance(close, ReceiptRefused)
                    self.assertEqual(str(close), "deployment relay reply pipe close failed")
                else:
                    owner.wait_retired(retirement)
                self.assert_worker_retired(pipes, owner)
                self.assertIsInstance(owner._work_expired, TimeoutError)
                self.assertEqual(samples, [work])
            finally:
                owner.stdin.close()
                owner.stdout.close()

    def test_notification_interrupted_before_wake_reclaims_both_pipes(self) -> None:
        self.exercise_interrupted_notification("before")

    def test_prethread_interruption_after_first_pipe_acquisition(self) -> None:
        self.exercise_prethread_interruption(1, 0)

    def test_prethread_interruption_after_stdin_acquisition(self) -> None:
        self.exercise_prethread_interruption(1, 1)

    def test_prethread_interruption_after_second_pipe_acquisition(self) -> None:
        self.exercise_prethread_interruption(2, 1)

    def test_prethread_interruption_after_stdout_acquisition(self) -> None:
        self.exercise_prethread_interruption(2, 2)

    def test_prethread_interruption_preserves_lost_close_acknowledgements(self) -> None:
        self.exercise_prethread_interruption(2, 2, lost=True)

    def test_prethread_unreturned_pipe_identity_keeps_retirement_unconfirmed(self) -> None:
        self.exercise_prethread_interruption(1, 0, unreturned="pipe")

    def test_prethread_unreturned_stream_identity_keeps_transfer_unconfirmed(self) -> None:
        self.exercise_prethread_interruption(2, 2, unreturned="stream")

    def exercise_prethread_interruption(self, pair_count: int, stream_count: int, *, lost: bool = False,
                                       unreturned: Literal["pipe", "stream"] | None = None) -> None:
        """Interrupt after a real acquired handle is returned, before its next host operation."""
        launch = fixtures.FullPrestartLaunchTests()
        launch.setUp()
        self.addCleanup(launch.doCleanups)
        pipes = WorkerPipes(("reply",) if lost else ())
        streams: list[tuple[int, BinaryIO, Callable[[], None]]] = []
        stream_attempts: list[int] = []
        interrupted = KeyboardInterrupt("private acquisition interruption")
        faults: list[tuple[int, int]] = []
        observations: list[tuple[float, BaseException | None]] = []
        original_trace = sys.gettrace()
        original_pipe = pipes.pipe

        def track_pipe() -> tuple[int, int]:
            pair = original_pipe()
            if unreturned == "pipe" and len(pipes.pairs) == pair_count:
                faults.append((pair_count, stream_count))
                raise interrupted
            return pair

        def track_stream(fd: int, mode: str, buffering: int = -1) -> BinaryIO:
            stream = os.fdopen(fd, mode, buffering=buffering)
            close = stream.close
            streams.append((fd, stream, close))

            def close_once() -> None:
                stream_attempts.append(fd)
                close()
                if lost and mode == "rb":
                    raise OSError("private caller close diagnostic")

            self.enterContext(patch.object(stream, "close", close_once))
            if unreturned == "stream" and len(streams) == stream_count:
                faults.append((pair_count, stream_count))
                raise interrupted
            return stream

        def trace(frame, event, _arg):
            if (event == "line" and frame.f_globals is mapped.__dict__
                    and (len(pipes.pairs), len(streams)) == (pair_count, stream_count)):
                faults.append((pair_count, stream_count))
                raise interrupted
            return trace

        def causes(problem: BaseException) -> list[BaseException]:
            if isinstance(problem, BaseExceptionGroup):
                return [cause for item in problem.exceptions for cause in causes(item)]
            return [problem]

        guest = Mock(spec=mapped.MappedRelayGuest)
        captures = PrestartCaptures()
        with (
            TemporaryDirectory() as temp,
            launch.full.actor(b"") as access,
            launch.full.actor(b"") as standard,
            patch.object(pipes, "pipe", track_pipe),
            patch.object(pipes, "fdopen", track_stream),
            patch.object(mapped, "os", pipes),
            patch.object(mapped, "Thread", side_effect=AssertionError("thread allocated after interruption")) as worker,
        ):
            inbox, outbox = Path(temp) / "in", Path(temp) / "out"
            inbox.mkdir()
            outbox.mkdir()
            attempt = MappedDeploymentAttempt(inbox, outbox, guest)
            observe = attempt.wait_retired

            def wait_retired(cutoff: float) -> None:
                try:
                    observe(cutoff)
                except BaseException as error:
                    observations.append((cutoff, error))
                    raise
                observations.append((cutoff, None))

            try:
                with patch.object(attempt, "wait_retired", wait_retired):
                    if unreturned is None:
                        sys.settrace(trace)
                    try:
                        with self.assertRaises((KeyboardInterrupt, BaseExceptionGroup)) as problem:
                            launch_rendered_prestart_session(
                                launch.run, fixtures.ScriptedOwnerAttempt("provisioning", launch.events, access),
                                fixtures.ScriptedOwnerAttempt("standard", launch.events, standard),
                                attempt, launch.rendered_inputs(), launch.work_deadline, launch.retirement_deadline,
                                captures=captures,
                            )
                    finally:
                        sys.settrace(original_trace)
                self.assertEqual(faults, [(pair_count, stream_count)])
                launch.assert_rollback("provisioning", "standard")
                launch.assert_unused_retired(access, standard)
                guest.assert_not_called()
                self.assertEqual(guest.mock_calls, [])
                worker.assert_not_called()
                self.assertEqual(captures.records, ())
                self.assertEqual((list(inbox.iterdir()), list(outbox.iterdir())), ([], []))
                self.assertIsNone(attempt._host._thread)
                self.assertEqual(attempt._host._retirement, launch.retirement_deadline)
                self.assertEqual(len(observations), 1)
                self.assertEqual(observations[0][0], launch.retirement_deadline)
                self.assertEqual(len(streams), stream_count)
                retained_streams = streams[:-1] if unreturned == "stream" else streams
                self.assertTrue(all(stream.closed for _, stream, _ in retained_streams))
                self.assertCountEqual(stream_attempts, [fd for fd, _, _ in retained_streams])
                if unreturned == "stream":
                    self.assertFalse(streams[-1][1].closed)
                raw = [fd for pair in pipes.pairs for fd in pair]
                raw = [fd for fd in raw if fd not in [number for number, _, _ in streams]]
                if unreturned == "pipe":
                    raw = []
                self.assertCountEqual([fd for fd, _ in pipes.attempts], raw)
                self.assertCountEqual(pipes.released, raw)
                for pair in pipes.pairs:
                    for fd in pair:
                        if unreturned == "pipe" or unreturned == "stream" and fd == streams[-1][0]:
                            os.fstat(fd)
                        else:
                            with self.assertRaises(OSError):
                                os.fstat(fd)
                errors = causes(problem.exception)
                self.assertIs(errors[0], interrupted)
                if unreturned:
                    self.assertIsInstance(observations[0][1], ReceiptRefused)
                    self.assertIn(f"{unreturned} acquisition unconfirmed", str(observations[0][1]))
                elif lost:
                    self.assertIsNotNone(observations[0][1])
                    self.assertTrue(any("reply pipe close failed" in str(error) for error in errors[1:]))
                    self.assertTrue(any("reply stream close failed" in str(error) for error in errors[1:]))
                    self.assertNotIn("private caller close diagnostic", "".join(format_exception(problem.exception)))
                    self.assertNotIn("private worker close diagnostic", "".join(format_exception(problem.exception)))
                else:
                    self.assertIs(problem.exception, interrupted)
                    self.assertIsNone(observations[0][1])
            finally:
                # Observe the owning call first. Rescue only this test's still-open handles.
                for _, stream, close in streams:
                    if not stream.closed:
                        close()
                for pair in pipes.pairs:
                    for fd in pair:
                        try:
                            os.fstat(fd)
                        except OSError:
                            continue
                        os.close(fd)

    def test_notification_interrupted_after_bridge_entry_settles_the_worker(self) -> None:
        self.exercise_interrupted_notification("running")

    def test_notification_interrupted_after_worker_wait_expired_preserves_release_failure(self) -> None:
        self.exercise_interrupted_notification("expired")

    def test_notification_interrupted_after_failed_thread_start_retires_the_waiter(self) -> None:
        self.exercise_interrupted_notification("start")

    def test_notification_interrupted_without_a_thread_identity_keeps_start_unconfirmed(self) -> None:
        self.exercise_interrupted_notification("unconfirmed")

    def test_notification_interrupted_with_unconfirmed_join_keeps_the_live_worker_pipes(self) -> None:
        self.exercise_interrupted_notification("live")

    def exercise_interrupted_notification(
        self, edge: Literal["before", "running", "expired", "start", "unconfirmed", "live"],
    ) -> None:
        """Interrupt only the first readiness notification of a real rendered launch."""
        launch: fixtures.FullPrestartLaunchTests = fixtures.FullPrestartLaunchTests()
        launch.setUp()
        self.addCleanup(launch.doCleanups)
        pipes: WorkerPipes = WorkerPipes(("reply",) if edge == "expired" else ())
        streams: list[BinaryIO] = []
        threads: list[Thread] = []
        ready: Event = Event()
        signal: Callable[[], None] = ready.set
        wait: Callable[[float | None], bool] = ready.wait
        entered: Event = Event()
        resume: Event = Event()
        bridge: Callable[[MappedDeploymentProcess, int, int], None] = MappedDeploymentProcess._bridge
        interrupted: KeyboardInterrupt = KeyboardInterrupt()
        start_failure: OSError = OSError("original thread start unconfirmed")
        owner_at_signal: list[MappedDeploymentProcess | None] = []
        joins: list[float] = []

        def track_stream(fd: int, mode: str, buffering: int = -1) -> BinaryIO:
            stream: BinaryIO = os.fdopen(fd, mode, buffering=buffering)
            streams.append(stream)
            return stream

        def worker(*, target: Callable[[], None], daemon: bool) -> Thread:
            thread: Thread = Thread(target=target, daemon=daemon)
            threads.append(thread)
            if edge in ("start", "unconfirmed"):
                def lose_start() -> None:
                    if edge == "start":
                        Thread.start(thread)
                    raise start_failure

                self.enterContext(patch.object(thread, "start", lose_start))
            if edge == "live":
                def unconfirmed(timeout: float) -> None:
                    joins.append(timeout)

                self.enterContext(patch.object(thread, "join", unconfirmed))
            return thread

        def observe_bridge(host: MappedDeploymentProcess, request: int, reply: int) -> None:
            entered.set()
            if edge == "live":
                self.assertTrue(resume.wait(timeout=2))
            bridge(host, request, reply)

        def await_signal(timeout: float) -> bool:
            # Model the wait result alone so the access owners still have time to retire.
            return False if edge == "expired" else wait(timeout)

        def interrupt() -> None:
            if owner_at_signal:
                signal()
                return
            owner_at_signal.append(attempt._host)
            if edge in ("running", "live"):
                signal()
                self.assertTrue(entered.wait(timeout=1))
            elif edge == "expired":
                threads[0].join(timeout=1)
                self.assertFalse(threads[0].is_alive())
            raise interrupted

        guest: Mock = Mock(spec=mapped.MappedRelayGuest)
        captures: PrestartCaptures = PrestartCaptures()
        with (
            TemporaryDirectory() as temp,
            launch.full.actor(b"") as access,
            launch.full.actor(b"") as standard,
            patch.object(mapped, "Event", side_effect=(Event(), ready)),
            patch.object(ready, "wait", await_signal),
            patch.object(ready, "set", interrupt),
            patch.object(pipes, "fdopen", track_stream),
            patch.object(mapped, "os", pipes),
            patch.object(mapped, "Thread", worker),
            patch.object(MappedDeploymentProcess, "_bridge", observe_bridge),
            patch.object(threading, "excepthook") as escaped,
        ):
            inbox: Path = Path(temp) / "in"
            outbox: Path = Path(temp) / "out"
            inbox.mkdir()
            outbox.mkdir()
            attempt: MappedDeploymentAttempt = MappedDeploymentAttempt(inbox, outbox, guest)
            remaining: float = launch.retirement_deadline - monotonic()
            try:
                with self.assertRaises((KeyboardInterrupt, BaseExceptionGroup)) as problem:
                    launch_rendered_prestart_session(
                        launch.run, fixtures.ScriptedOwnerAttempt("provisioning", launch.events, access),
                        fixtures.ScriptedOwnerAttempt("standard", launch.events, standard),
                        attempt, launch.rendered_inputs(), launch.work_deadline, launch.retirement_deadline,
                        captures=captures,
                    )
                launch.assert_rollback("provisioning", "standard")
                launch.assert_unused_retired(access, standard)
                self.assertEqual(guest.mock_calls, [])
                self.assertEqual(captures.records, ())
                self.assertEqual((list(inbox.iterdir()), list(outbox.iterdir())), ([], []))
                self.assertEqual(entered.is_set(), edge in ("running", "live"))
                self.assertEqual(len(threads), 1)
                (request, _), (_, reply) = pipes.pairs
                self.assertEqual(pipes.released, [] if edge == "live" else [reply, request])
                self.assertEqual(threads[0].is_alive(), edge == "live")
                self.assertEqual(len(streams), 2)
                self.assertTrue(all(stream.closed for stream in streams))
                self.assertIsNotNone(attempt._host)
                self.assertEqual(owner_at_signal, [attempt._host])
                self.assertIs(attempt._host._thread, threads[0])
                self.assertEqual(attempt._host._retirement, launch.retirement_deadline)
                owner: Thread = threads[0] if edge == "running" else threading.current_thread()
                self.assertEqual(pipes.attempts, [] if edge == "live" else [(reply, owner), (request, owner)])
                escaped.assert_not_called()
                primary: BaseException
                cleanup: BaseException
                if edge == "unconfirmed":
                    self.assertIsNone(threads[0].ident)
                    self.assertIsInstance(problem.exception, BaseExceptionGroup)
                    primary, cleanup = problem.exception.exceptions
                    self.assertIsInstance(primary, BaseExceptionGroup)
                    self.assertEqual(primary.exceptions, (start_failure, interrupted))
                    self.assertIsInstance(cleanup, ReceiptRefused)
                    self.assertEqual(str(cleanup), "deployment relay writer startup unconfirmed")
                elif edge == "start":
                    self.assertIsInstance(problem.exception, BaseExceptionGroup)
                    self.assertEqual(problem.exception.exceptions, (start_failure, interrupted))
                elif edge in ("expired", "live"):
                    self.assertIsInstance(problem.exception, BaseExceptionGroup)
                    primary, cleanup = problem.exception.exceptions
                    self.assertIs(primary, interrupted)
                    self.assertIsInstance(cleanup, ReceiptRefused)
                    if edge == "expired":
                        self.assertEqual(str(cleanup), "deployment relay reply pipe close failed")
                    else:
                        self.assertEqual(str(cleanup), "deployment relay writer retirement unconfirmed")
                        self.assertEqual(len(joins), 1)
                        self.assertLessEqual(launch.retirement_deadline - monotonic(), joins[0])
                        self.assertLessEqual(joins[0], remaining)
                        resume.set()
                        Thread.join(threads[0], timeout=1)
                        self.assert_worker_retired(pipes, attempt._host)
                else:
                    self.assertIs(problem.exception, interrupted)
            finally:
                # A failing candidate can lose the host entirely. Observe it before rescue.
                for stream in streams:
                    stream.close()
                resume.set()
                signal()
                for thread in threads:
                    if thread.ident is not None:
                        Thread.join(thread, timeout=1)
                    self.assertFalse(thread.is_alive())
                if len(pipes.pairs) == 2:
                    attempted: set[int] = {fd for fd, _ in pipes.attempts}
                    for fd in (pipes.pairs[1][1], pipes.pairs[0][0]):
                        if fd not in attempted:
                            os.close(fd)

    def test_interrupted_start_after_thread_creation_never_transfers_descriptors(self) -> None:
        self.exercise_interrupted_start(())

    def test_interrupted_start_preserves_interruption_and_close_failure(self) -> None:
        self.exercise_interrupted_start(("request",))

    def exercise_interrupted_start(self, lost: tuple[str, ...]) -> None:
        fixture = fixtures.FullPrestartSessionTests()
        fixture.setUp()
        threads: list[Thread] = []
        start: Callable[[Thread], None] = Thread.start
        pipes: WorkerPipes = WorkerPipes(lost)
        interrupt: KeyboardInterrupt = KeyboardInterrupt()

        def interrupted(thread: Thread) -> None:
            start(thread)
            threads.append(thread)
            raise interrupt

        with TemporaryDirectory() as temp:
            root = Path(temp)
            inbox, outbox = root / "in", root / "out"
            inbox.mkdir()
            outbox.mkdir()
            work = monotonic() + 1
            with (
                patch.object(Thread, "start", interrupted),
                patch.object(MappedDeploymentProcess, "_bridge") as bridge,
                patch.object(mapped, "os", pipes),
                self.assertRaises((KeyboardInterrupt, BaseExceptionGroup, OSError)) as refusal,
            ):
                host: MappedDeploymentProcess = MappedDeploymentProcess(
                    fixture.bind(object(), object()), inbox, outbox, work, work + 1, lambda _cutoff: (881, b""),
                )
                host._start_bridge()
            self.assertEqual(len(threads), 1)
            threads[0].join(timeout=1)
            self.assertFalse(threads[0].is_alive())
            bridge.assert_not_called()
            (request, _), (_, reply) = pipes.pairs
            parent: Thread = threading.current_thread()
            self.assertEqual(pipes.attempts, [(reply, parent), (request, parent)])
            self.assertEqual(pipes.released, [reply, request])
            if lost:
                self.assertIsInstance(refusal.exception, BaseExceptionGroup)
                primary, cleanup = refusal.exception.exceptions
                self.assertIs(primary, interrupt)
                self.assertIsInstance(cleanup, ReceiptRefused)
                self.assertEqual(str(cleanup), "deployment relay request pipe close failed")
            else:
                self.assertIs(refusal.exception, interrupt)

    def test_expired_start_never_transfers_descriptors_to_a_dead_worker(self) -> None:
        fixture = fixtures.FullPrestartSessionTests()
        fixture.setUp()
        pipes: WorkerPipes = WorkerPipes(())
        start: Callable[[Thread], None] = Thread.start
        returned: list[Thread] = []

        def delayed(thread: Thread) -> None:
            start(thread)
            thread.join(timeout=2)
            self.assertFalse(thread.is_alive())
            returned.append(thread)

        with TemporaryDirectory() as temp:
            inbox: Path = Path(temp) / "in"
            outbox: Path = Path(temp) / "out"
            inbox.mkdir()
            outbox.mkdir()
            host: MappedDeploymentProcess | None = None
            try:
                with (
                    patch.object(mapped, "os", pipes),
                    patch.object(Thread, "start", delayed),
                    patch.object(MappedDeploymentProcess, "_bridge") as bridge,
                    self.assertRaises(TimeoutError),
                ):
                    work: float = monotonic() + 0.25
                    host = MappedDeploymentProcess(fixture.bind(object(), object()), inbox, outbox,
                                                   work, work + 0.1, lambda _cutoff: (881, b""))
                    host._start_bridge()
            finally:
                if host is not None:
                    host._abandon()
                if returned:
                    (request, _), (_, reply) = pipes.pairs
                    # Only reclaim untouched endpoints after the delayed worker exited.
                    fd: int
                    for fd in (reply, request):
                        if not any(seen == fd for seen, _ in pipes.attempts):
                            os.close(fd)
            self.assertEqual(len(returned), 1)
            bridge.assert_not_called()
            parent: Thread = threading.current_thread()
            self.assertEqual(pipes.attempts, [(reply, parent), (request, parent)])
            self.assertEqual(pipes.released, [reply, request])

    def test_rollback_reclaims_unclaimed_pipes_when_ready_signal_is_late(self) -> None:
        """The launcher can stall after checking the work deadline but before signalling."""
        fixture = fixtures.FullPrestartSessionTests()
        fixture.setUp()
        pipes: WorkerPipes = WorkerPipes(("request",))
        ready: Event = Event()
        threads: list[Thread] = []

        def worker(*, target: Callable[[], None], daemon: bool) -> Thread:
            thread: Thread = Thread(target=target, daemon=daemon)
            threads.append(thread)
            return thread

        signal: Callable[[], None] = ready.set

        def late_signal() -> None:
            threads[0].join(timeout=2)
            self.assertFalse(threads[0].is_alive())
            signal()

        with (
            TemporaryDirectory() as temp,
            patch.object(mapped, "os", pipes),
            patch.object(mapped, "Thread", worker),
            patch.object(mapped, "Event", side_effect=(Event(), ready)),
            patch.object(ready, "set", late_signal),
            patch.object(MappedDeploymentProcess, "_bridge") as bridge,
        ):
            inbox: Path = Path(temp) / "in"
            outbox: Path = Path(temp) / "out"
            inbox.mkdir()
            outbox.mkdir()
            work: float = monotonic() + 0.25
            retirement: float = work + 0.1
            host: MappedDeploymentProcess = MappedDeploymentProcess(
                fixture.bind(object(), object()), inbox, outbox, work, retirement, lambda _cutoff: (881, b""),
            )
            host._start_bridge()
            host._abandon()
            with self.assertRaisesRegex(ReceiptRefused, "request pipe close failed"):
                host._join_abandoned(retirement)
            bridge.assert_not_called()
            (request, _), (_, reply) = pipes.pairs
            parent: Thread = threading.current_thread()
            self.assertEqual(pipes.attempts, [(reply, parent), (request, parent)])
            self.assertEqual(pipes.released, [reply, request])

    def test_preserves_native_and_local_retirement_failures(self) -> None:
        self.exercise_retirement_failures(())

    def test_retains_native_and_bridge_errors_before_worker_closes(self) -> None:
        self.exercise_retirement_failures(("reply", "request"))

    def exercise_retirement_failures(self, lost: tuple[str, ...]) -> None:
        fixture = fixtures.FullPrestartSessionTests()
        fixture.setUp()
        pipes: WorkerPipes = WorkerPipes(lost)
        native_problem: OSError = OSError("inert native retirement refusal")

        def confirm(_cutoff: float) -> tuple[int, bytes]:
            raise native_problem

        with (
            TemporaryDirectory() as temp,
            patch.object(mapped, "os", pipes),
            patch.object(threading, "excepthook") as escaped,
        ):
            root = Path(temp)
            inbox, outbox = root / "in", root / "out"
            inbox.mkdir()
            outbox.mkdir()
            work = monotonic() + 2
            owner: MappedDeploymentProcess = MappedDeploymentProcess(
                fixture.bind(object(), object()), inbox, outbox, work, work + 1, confirm,
            )
            owner._start_bridge()
            try:
                owner.stdin.write(b"X")
                owner.stdin.close()
                self.assertEqual(owner.stdout.readall(), b"")
                owner.stdout.close()
                with self.assertRaises(ExceptionGroup) as refused:
                    owner.wait_retired(work + 1)
                observed, bridge, *cleanup = refused.exception.exceptions
                self.assertIs(observed, native_problem)
                self.assertIsInstance(bridge, ReceiptRefused)
                self.assertEqual(str(bridge), "invalid deployment relay command")
                self.assert_worker_retired(pipes, owner)
                expected: list[str] = [
                    "deployment relay reply pipe close failed",
                    "deployment relay request pipe close failed",
                ] if lost else []
                self.assertEqual([str(problem) for problem in cleanup], expected)
                self.assertTrue(all(isinstance(problem, ReceiptRefused) for problem in cleanup))
                escaped.assert_not_called()
            finally:
                owner.stdin.close()
                owner.stdout.close()
