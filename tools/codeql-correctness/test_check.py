"""Challenge the result consumer independently of Rust extraction and compilation."""
from collections.abc import Callable
from contextlib import redirect_stderr, redirect_stdout
from datetime import date
import io
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from typing import BinaryIO
from unittest.mock import MagicMock, Mock, patch

import check


class ProcessRetirementTests(unittest.TestCase):
    """Observe the real query subprocess and its scratch-writing descendant."""

    @staticmethod
    def process_is_live(pid: int) -> bool:
        """Observe an owned fixture process without performing its retirement."""
        try:
            return (Path("/proc") / str(pid) / "stat").read_text().rsplit(")", 1)[1].split()[0] != "Z"
        except FileNotFoundError:
            return False

    def test_query_timeout_retires_descendant_before_return(self) -> None:
        self.exercise_query_timeout()

    def exercise_query_timeout(self) -> None:
        """Run the real fixture with fallback observation through every exit."""
        with tempfile.TemporaryDirectory() as folder:
            work: Path = Path(folder)
            executable: Path = work / "codeql-fixture"
            worker: str = ("import os, pathlib, sys, time; "
                           "p=pathlib.Path(sys.argv[1]); p.write_text(str(os.getpid())); "
                           "time.sleep(1.5); p.with_name('late-write').touch()")
            executable.write_text(f"#!{sys.executable}\n"
                                  "import subprocess, sys, time\n"
                                  "if sys.argv[2] == 'run-queries':\n"
                                  f"    subprocess.Popen([sys.executable, '-c', {worker!r}, {str(work / 'worker')!r}])\n"
                                  "    time.sleep(2)\n")
            executable.chmod(0o700)
            core: Path = work / "lib/rustlib/src/rust/library/core/src/lib.rs"
            core.parent.mkdir(parents=True)
            core.touch()
            try:
                with (patch.object(check, "CODEQL", str(executable)),
                      patch.object(check, "QUERY_TIMEOUT", 0.5),
                      patch.object(check, "project", return_value=set()),
                      patch.object(check, "check_inputs"),
                      patch("subprocess.check_output", side_effect=[b'{"version":"2.27.3"}', str(work)])):
                    with self.assertRaises(subprocess.TimeoutExpired):
                        check.run(work, check.CommandCustody())
                pid: int = int((work / 'worker').read_text())
                self.assertFalse(self.process_is_live(pid), 'descendant remains alive when query timeout is returned')
                self.assertFalse((work / 'late-write').exists())
            finally:
                # Retain the fixture before attempting its first PID read, even
                # when the command returns an unexpected failure.
                deadline: float = time.monotonic() + 3
                worker_pid: int | None = None
                while time.monotonic() < deadline:
                    try:
                        observed_pid: int = int((work / "worker").read_text())
                    except (FileNotFoundError, ValueError):
                        pass
                    else:
                        if observed_pid > 0:
                            worker_pid = observed_pid
                    if worker_pid is not None and not self.process_is_live(worker_pid):
                        break
                    time.sleep(0.02)
                if worker_pid is None:
                    self.fail("fixture supplied no valid PID")
                self.assertFalse(self.process_is_live(worker_pid), "fixture did not retire")

    def test_query_fixture_fallback_after_unexpected_exit_or_pid_read(self) -> None:
        real_run: Callable[[Path, check.CommandCustody], None] = check.run
        real_read: Callable[..., str] = Path.read_text
        for unexpected_exit in (True, False):
            with self.subTest(unexpected_exit=unexpected_exit):
                reads: list[Path] = []
                worker_pids: list[int] = []
                liveness_probes: list[int] = []

                def run_fixture(work: Path, custody: check.CommandCustody) -> None:
                    try:
                        real_run(work, custody)
                    except subprocess.TimeoutExpired as error:
                        if unexpected_exit:
                            raise OSError("private unexpected fixture exit") from error
                        raise

                def read_fixture(path: Path, *args: str | None, **kwargs: str | None) -> str:
                    if path.name == "worker":
                        reads.append(path)
                        if not unexpected_exit and len(reads) == 1:
                            raise OSError("private first PID read failed")
                        value: str = real_read(path, *args, **kwargs)
                        if value:
                            worker_pids.append(int(value))
                        return value
                    if path.name == "stat" and path.parent.parent == Path("/proc"):
                        liveness_probes.append(int(path.parent.name))
                    return real_read(path, *args, **kwargs)

                with (patch.object(check, "run", side_effect=run_fixture),
                      patch.object(Path, "read_text", read_fixture),
                      self.assertRaisesRegex(OSError, "private unexpected fixture exit" if unexpected_exit
                                             else "private first PID read failed")):
                    self.exercise_query_timeout()
                self.assertGreaterEqual(len(reads), 1 if unexpected_exit else 2)
                self.assertTrue(worker_pids, "fallback did not read a valid fixture identity")
                self.assertGreater(worker_pids[-1], 0)
                self.assertIn(worker_pids[-1], liveness_probes, "fallback never observed its child")
                self.assertFalse(reads[-1].parent.exists())

    def test_query_fixture_refuses_missing_fallback_identity(self) -> None:
        """An unexpected exit cannot pass fallback with only empty PID reads."""
        real_run: Callable[[Path, check.CommandCustody], None] = check.run
        real_read: Callable[..., str] = Path.read_text
        actual_pids: set[int] = set()
        liveness_probes: list[int] = []

        def run_fixture(work: Path, custody: check.CommandCustody) -> None:
            try:
                real_run(work, custody)
            except subprocess.TimeoutExpired as error:
                raise OSError("private unexpected fixture exit") from error

        def read_fixture(path: Path, *args: str | None, **kwargs: str | None) -> str:
            if path.name == "stat" and path.parent.parent == Path("/proc"):
                liveness_probes.append(int(path.parent.name))
            value: str = real_read(path, *args, **kwargs)
            if path.name == "worker":
                if value:
                    actual_pids.add(int(value))
                return ""
            return value

        with (patch.object(check, "run", side_effect=run_fixture),
              patch.object(Path, "read_text", read_fixture),
              self.assertRaisesRegex(AssertionError, "fixture supplied no valid PID")):
            self.exercise_query_timeout()
        self.assertTrue(actual_pids, "the fault did not replace an actual fixture identity")
        self.assertFalse(liveness_probes, "the fault must remove every usable liveness input")
        for pid in actual_pids:
            self.assertGreater(pid, 0)
            self.assertFalse(self.process_is_live(pid))

    def test_wait_failure_survives_diagnostic_interruption(self) -> None:
        """Watch a real owned leader across the two former observation seams."""
        for edge in ("retirement", "capture", "close", "unconfirmed"):
            with self.subTest(edge=edge), tempfile.TemporaryDirectory() as folder, tempfile.TemporaryFile() as capture:
                scratch: Path = Path(folder) / "scratch"
                scratch.mkdir()
                sentinel: Path = scratch / "owned"
                sentinel.touch()
                processes: list[subprocess.Popen[bytes]] = []
                custodies: list[check.CommandCustody] = []
                wait_failure: OSError = OSError("private command wait failed")
                wait_calls: list[int] = []
                observations: list[str] = []
                real_spawn: Callable[..., subprocess.Popen[bytes]] = subprocess.Popen
                real_waitid: Callable[..., os.waitid_result | None] = os.waitid
                real_exception: Callable[[], BaseException | None] = sys.exception
                real_close: Callable[[], None] = capture.close

                def spawn_owned(command: list[str | Path], *, env: dict[str, str] | None,
                                stdout: BinaryIO | None, start_new_session: bool) -> subprocess.Popen[bytes]:
                    process: subprocess.Popen[bytes] = real_spawn(
                        command, env=env, stdout=stdout, start_new_session=start_new_session)
                    processes.append(process)
                    return process

                def observe_wait(idtype: int, pid: int, options: int) -> os.waitid_result | None:
                    wait_calls.append(pid)
                    if len(wait_calls) == 1:
                        raise wait_failure
                    if edge == "unconfirmed":
                        raise ChildProcessError("private leader identity unavailable")
                    return real_waitid(idtype, pid, options)

                def observe_failure() -> BaseException | None:
                    current: BaseException | None = real_exception()
                    if current is wait_failure and not observations and edge in ("retirement", "capture"):
                        before_retirement: bool = processes[0].returncode is None
                        if before_retirement == (edge == "retirement"):
                            observations.append(edge)
                            raise KeyboardInterrupt("private diagnostic observation interrupted")
                    return current

                def close_capture() -> None:
                    real_close()
                    if edge == "close":
                        observations.append(edge)
                        raise KeyboardInterrupt("private capture close interrupted")

                def run_fixture(work: Path, custody: check.CommandCustody) -> None:
                    self.assertEqual(work, scratch)
                    custodies.append(custody)
                    # The owned child has its own short exit bound if the runner fails to retire it.
                    check.run_command([sys.executable, "-c", "import time; time.sleep(5)"],
                                      custody=custody, timeout=2, capture=True)

                try:
                    with (patch("tempfile.mkdtemp", return_value=str(scratch)),
                          patch.object(check, "run", side_effect=run_fixture),
                          patch.object(check.subprocess, "Popen", side_effect=spawn_owned),
                          patch.object(check.os, "waitid", side_effect=observe_wait),
                          patch.object(check.os, "killpg", wraps=os.killpg) as kill_group,
                          patch.object(check.tempfile, "TemporaryFile", return_value=capture),
                          patch.object(check.sys, "exception", side_effect=observe_failure),
                          patch.object(capture, "close", side_effect=close_capture),
                          self.assertRaises(BaseException) as failure):
                        check.main()
                    self.assertEqual(len(processes), 1)
                    self.assertEqual(len(custodies), 1)
                    process: subprocess.Popen[bytes] = processes[0]
                    custody: check.CommandCustody = custodies[0]
                    self.assertEqual(wait_calls[0], process.pid)
                    self.assertIs(custody.command_failure, wait_failure)
                    self.assertTrue(capture.closed)
                    # The observer does not reap or signal the child before checking retirement.
                    live: bool = self.process_is_live(process.pid)
                    if edge == "unconfirmed":
                        self.assertTrue(live)
                        self.assertTrue(custody.pending)
                        self.assertTrue(sentinel.exists())
                        kill_group.assert_not_called()
                        self.assertIsInstance(failure.exception, check.RetirementUnconfirmed)
                        self.assertIs(failure.exception.__cause__, wait_failure)
                        self.assertIn("Retirement failure: ChildProcessError", failure.exception.__notes__)
                        self.assertIn(f"Scratch retained at {scratch}", failure.exception.__notes__)
                    else:
                        self.assertFalse(live, f"owned child remained live after interrupted {observations!r}")
                        kill_group.assert_any_call(process.pid, signal.SIGKILL)
                        self.assertEqual(process.returncode, -signal.SIGKILL,
                                         "the runner must signal and reap its owned leader")
                        self.assertFalse(custody.pending)
                        self.assertIs(failure.exception, wait_failure, f"lost command failure at {observations!r}")
                        self.assertFalse(scratch.exists())
                        if observations:
                            self.assertIn("KeyboardInterrupt", "\n".join(failure.exception.__notes__))
                    self.assertEqual(wait_calls, [process.pid, process.pid])
                    if edge == "close":
                        self.assertEqual(observations, ["close"])
                finally:
                    for process in processes:
                        if process.returncode is None:
                            process.kill()
                            process.wait(timeout=2)
                        self.assertFalse(self.process_is_live(process.pid), "fixture leader escaped cleanup")

    def test_healthy_and_nonzero_commands(self) -> None:
        custody: check.CommandCustody = check.CommandCustody()
        self.assertEqual(check.run_command([sys.executable, "-c", "print('healthy')"],
                                           custody=custody, timeout=2, capture=True), b"healthy\n")
        self.assertFalse(custody.pending)
        with self.assertRaises(subprocess.CalledProcessError) as failure:
            check.run_command([sys.executable, "-c", "raise SystemExit(17)"], custody=custody, timeout=2)
        self.assertEqual(failure.exception.returncode, 17)
        self.assertFalse(custody.pending)

    def test_ignored_child_disposition_refuses_before_spawn(self) -> None:
        custody: check.CommandCustody = check.CommandCustody()
        with (patch.object(check.signal, "getsignal", return_value=signal.SIG_IGN),
              patch.object(check.subprocess, "Popen") as spawn,
              self.assertRaisesRegex(RuntimeError, "waitable-child")):
            check.run_command(["fixture"], custody=custody, timeout=2)
        spawn.assert_not_called()
        self.assertFalse(custody.pending)

    def test_lost_leader_custody_does_not_signal_group(self) -> None:
        process: Mock = Mock(pid=12345, returncode=None)
        custody: check.CommandCustody = check.CommandCustody()
        with (patch.object(check.subprocess, "Popen", return_value=process),
              patch.object(check.os, "waitid", side_effect=ChildProcessError),
              patch.object(check.os, "killpg") as kill_group,
              self.assertRaises(check.RetirementUnconfirmed) as failure):
            check.run_command(["fixture"], custody=custody, timeout=2)
        kill_group.assert_not_called()
        self.assertIsInstance(failure.exception.__cause__, ChildProcessError)
        self.assertTrue(custody.pending)
        with (patch.object(check.subprocess, "Popen") as spawn,
              self.assertRaises(check.RetirementUnconfirmed)):
            check.run_command(["fixture"], custody=custody, timeout=2)
        spawn.assert_not_called()

    def test_interrupted_retirement_keeps_timeout_and_scratch(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            scratch: Path = Path(folder) / "scratch"
            scratch.mkdir()
            (scratch / "sentinel").touch()
            process: Mock = Mock(pid=12345, returncode=None)

            def run_fixture(work: Path, custody: check.CommandCustody) -> None:
                self.assertEqual(work, scratch)
                check.run_command(["fixture"], custody=custody, timeout=0.5)

            with (patch("tempfile.mkdtemp", return_value=str(scratch)),
                  patch.object(check, "run", side_effect=run_fixture),
                  patch.object(check.subprocess, "Popen", return_value=process),
                  patch.object(check.time, "monotonic", side_effect=[0.0, 1.0]),
                  patch.object(check, "retire", side_effect=KeyboardInterrupt),
                  self.assertRaises(check.RetirementUnconfirmed) as failure):
                check.main()
            self.assertIsInstance(failure.exception.__cause__, subprocess.TimeoutExpired)
            self.assertIn("Retirement failure: KeyboardInterrupt", failure.exception.__notes__)
            self.assertTrue((scratch / "sentinel").exists())

    def test_interruption_after_failed_retirement_preserves_owned_scratch(self) -> None:
        """Interrupt a retirement diagnostic while the original scratch remains owned."""
        observed: list[str] = []

        class InterruptedDiagnostic(check.RetirementUnconfirmed):
            """Interrupt the first annotation, then permit the scratch-owner diagnostic."""

            def add_note(self, note: str) -> None:
                if not observed:
                    observed.append(note)
                    raise KeyboardInterrupt("private single interruption")
                super().add_note(note)

        retirement: check.RetirementUnconfirmed = InterruptedDiagnostic("private modeled retirement refusal")
        capture: BinaryIO
        with tempfile.TemporaryDirectory() as folder, tempfile.TemporaryFile() as capture:
            scratch: Path = Path(folder) / "scratch"
            scratch.mkdir()
            sentinel: Path = scratch / "owned"
            sentinel.touch()
            process: Mock = Mock(pid=12345, returncode=None)

            def run_fixture(work: Path, custody: check.CommandCustody) -> None:
                self.assertEqual(work, scratch)
                check.run_command(["fixture"], custody=custody, timeout=0.5)

            with (patch("tempfile.mkdtemp", return_value=str(scratch)),
                  patch.object(check, "run", side_effect=run_fixture),
                  patch.object(check.subprocess, "Popen", return_value=process),
                  patch.object(check.tempfile, "TemporaryFile", return_value=capture),
                  patch.object(check.time, "monotonic", side_effect=[0.0, 1.0]),
                  patch.object(check, "retire", side_effect=retirement) as retire,
                  self.assertRaises(check.RetirementUnconfirmed) as failure):
                check.main()
            self.assertEqual(observed, ["Retirement failure: InterruptedDiagnostic"])
            retire.assert_called_once_with(process)
            self.assertTrue(sentinel.exists(), "unconfirmed command lost its original scratch")
            self.assertIs(failure.exception, retirement)
            self.assertIn(str(scratch), "\n".join(failure.exception.__notes__))
            self.assertIsInstance(failure.exception.__cause__, subprocess.TimeoutExpired)
            self.assertIn("KeyboardInterrupt", "\n".join(failure.exception.__notes__))
            self.assertTrue(capture.closed, "the runner retained its capture stream after interruption")

    def test_terminal_observation_after_deadline_refuses(self) -> None:
        process: Mock = Mock(pid=12345, returncode=None)
        custody: check.CommandCustody = check.CommandCustody()
        with (patch.object(check.subprocess, "Popen", return_value=process),
              patch.object(check.time, "monotonic", side_effect=[0.0, 0.1, 0.5]),
              patch.object(check.os, "waitid", return_value=Mock(si_status=0)),
              patch.object(check, "retire") as retire,
              self.assertRaises(subprocess.TimeoutExpired)):
            check.run_command(["fixture"], custody=custody, timeout=0.5)
        retire.assert_called_once_with(process)
        self.assertFalse(custody.pending)

    def test_interrupted_launch_retains_scratch_without_signalling(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            scratch: Path = Path(folder) / "scratch"
            scratch.mkdir()
            sentinel: Path = scratch / "owned"
            sentinel.touch()

            def run_fixture(work: Path, custody: check.CommandCustody) -> None:
                self.assertEqual(work, scratch)
                check.run_command(["fixture"], custody=custody, timeout=2)

            with (patch("tempfile.mkdtemp", return_value=str(scratch)),
                  patch.object(check, "run", side_effect=run_fixture),
                  patch.object(check.subprocess, "Popen", side_effect=KeyboardInterrupt),
                  patch.object(check.os, "killpg") as kill_group,
                  self.assertRaises(BaseException) as failure):
                check.main()
            kill_group.assert_not_called()
            self.assertIsInstance(failure.exception, check.RetirementUnconfirmed)
            self.assertIsInstance(failure.exception.__cause__, KeyboardInterrupt)
            self.assertTrue(sentinel.exists())

    def test_capture_close_failure_preserves_unconfirmed_retirement(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            scratch: Path = Path(folder) / "scratch"
            scratch.mkdir()
            sentinel: Path = scratch / "owned"
            sentinel.touch()
            process: Mock = Mock(pid=12345, returncode=None)
            stream: MagicMock = MagicMock()
            stream.__enter__.return_value = stream
            stream.__exit__.side_effect = OSError("capture close fault")
            stream.close.side_effect = OSError("capture close fault")

            def run_fixture(work: Path, custody: check.CommandCustody) -> None:
                self.assertEqual(work, scratch)
                check.run_command(["fixture"], custody=custody, timeout=2)

            with (patch("tempfile.mkdtemp", return_value=str(scratch)),
                  patch.object(check, "run", side_effect=run_fixture),
                  patch.object(check.tempfile, "TemporaryFile", return_value=stream),
                  patch.object(check.subprocess, "Popen", return_value=process),
                  patch.object(check.os, "waitid", side_effect=ChildProcessError),
                  patch.object(check.os, "killpg") as kill_group,
                  self.assertRaises(BaseException) as failure):
                check.main()
            kill_group.assert_not_called()
            self.assertIsInstance(failure.exception, check.RetirementUnconfirmed)
            self.assertIsInstance(failure.exception.__cause__, ChildProcessError)
            self.assertIn("Command capture close failed: OSError", failure.exception.__notes__)
            self.assertTrue(sentinel.exists())

    def test_unconfirmed_retirement_retains_scratch(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            scratch: Path = Path(folder) / "scratch"
            scratch.mkdir()
            (scratch / "sentinel").touch()
            primary: subprocess.TimeoutExpired = subprocess.TimeoutExpired(["fixture"], 0.5)
            secondary: check.RetirementUnconfirmed = check.RetirementUnconfirmed("unconfirmed")
            secondary.__cause__ = primary
            with (patch("tempfile.mkdtemp", return_value=str(scratch)),
                  patch.object(check, "run", side_effect=secondary),
                  self.assertRaises(check.RetirementUnconfirmed) as failure):
                check.main()
            self.assertIs(failure.exception.__cause__, primary)
            self.assertTrue((scratch / "sentinel").exists())
            self.assertIn(str(scratch), failure.exception.__notes__[0])

    def test_main_releases_scratch_after_confirmed_retirement(self) -> None:
        for timed_out in (False, True):
            with self.subTest(timed_out=timed_out), tempfile.TemporaryDirectory() as folder:
                scratch: Path = Path(folder) / "scratch"
                scratch.mkdir()
                (scratch / "sentinel").touch()
                process: Mock = Mock(pid=12345, returncode=None)
                readings: list[float] = [0.0, 1.0] if timed_out else [0.0, 0.1, 0.2]

                def run_fixture(work: Path, custody: check.CommandCustody) -> None:
                    self.assertEqual(work, scratch)
                    check.run_command(["fixture"], custody=custody, timeout=0.5)

                with (patch("tempfile.mkdtemp", return_value=str(scratch)),
                      patch.object(check, "run", side_effect=run_fixture),
                      patch.object(check.subprocess, "Popen", return_value=process),
                      patch.object(check.time, "monotonic", side_effect=readings),
                      patch.object(check.os, "waitid", return_value=Mock(si_status=0, si_code=check.os.CLD_EXITED)),
                      patch.object(check, "retire") as retire):
                    if timed_out:
                        with self.assertRaises(subprocess.TimeoutExpired):
                            check.main()
                    else:
                        check.main()
                retire.assert_called_once_with(process)
                self.assertFalse(scratch.exists())


class EvidenceTests(unittest.TestCase):
    """Missing extraction, false positives and undetected faults must all be visible."""

    def setUp(self) -> None:
        self.sites: set[check.Site] = {("span", "crates/test/src/lib.rs")}
        self.oracles: check.SemanticOracles = {**check.ORACLES, ("span", "crates/test/src/lib.rs"): ("lower", "upper")}
        self.rows: list[check.Row] = [check.Row("span", prefix + "crates/test/src/lib.rs", 3, 4, "lower", value)
                     for prefix, value in [("", "lower"), ("healthy/", "lower"), ("faulty/", "upper")]]
        self.rows.extend(check.Row("duration-unit", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.UNITS)
        self.rows.extend(check.Row("duration-arithmetic", "units.rs", line, 1, lhs, rhs)
                         for line, lhs, rhs in check.MIXED)
        self.rows.extend(check.Row("repeated-operand", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.REPEATED)
        self.rows.extend(check.Row("compared-pair", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.COMPARISONS)

        self.rows.extend(check.Row("getter-field", path, 1, 2, wanted, got)
                         for path, wanted, got in check.GETTERS)

    def verify(self, sites: set[check.Site], rows: list[check.Row]) -> None:
        """Supply independently chosen semantics for the small synthetic collector fixture."""
        check.verify(sites, rows, self.oracles)

    def test_complete(self) -> None:
        with redirect_stdout(io.StringIO()):
            self.verify(self.sites, self.rows)

    def test_unrelated_fault_diagnostic_is_rejected(self) -> None:
        rows: list[check.Row] = [*self.rows[:2], self.rows[2]._replace(actual="unrelated diagnostic"), *self.rows[3:]]
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            self.verify(self.sites, rows)

    def test_synchronized_expectation_weakening_is_rejected(self) -> None:
        row: check.Row
        index: int
        rows: list[check.Row] = [row._replace(expected="weakened", actual="weakened" if index < 2 else "other")
                if index < 3 else row for index, row in enumerate(self.rows)]
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            self.verify(self.sites, rows)

    @patch.dict("os.environ", {"GITHUB_ACTIONS": "false"})
    def test_broken_selector_or_control(self) -> None:
        for bad in [[], self.rows[1:], self.rows + self.rows[:1], self.rows[:-1],
                    [self.rows[0]._replace(actual="upper"), *self.rows[1:]],
                    [self.rows[0], self.rows[1]._replace(actual="upper"), *self.rows[2:]],
                    [*self.rows[:2], self.rows[2]._replace(actual="lower"), *self.rows[3:]],
                    [*self.rows[:2], self.rows[2]._replace(expected="upper", actual="lower"), *self.rows[3:]],
                    [row for row in self.rows if row.rule != "duration-unit"],
                    [*self.rows, self.rows[-1]._replace(path="crates/test/src/lib.rs")]]:
            with self.subTest(rows=bad), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
                self.verify(self.sites, bad)

    @patch.dict("os.environ", {"GITHUB_ACTIONS": "true"})
    def test_annotates_product_mismatch(self) -> None:
        output = io.StringIO()
        rows = [self.rows[0]._replace(actual="upper"), *self.rows[1:]]
        with redirect_stdout(output), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            self.verify(self.sites, rows)
        self.assertIn("::error file=crates/test/src/lib.rs,line=3,col=4::span", output.getvalue())

    @patch.dict("os.environ", {"GITHUB_ACTIONS": "true"})
    def test_query_column_drift_is_distinct_from_a_wrong_observation(self) -> None:
        """A faulty declaration cannot describe the expected value in its own annotation."""
        output: io.StringIO = io.StringIO()
        rows: list[check.Row] = [self.rows[0]._replace(expected="shift%\n"), *self.rows[1:]]
        with redirect_stdout(output), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            self.verify(self.sites, rows)
        self.assertEqual(output.getvalue().splitlines(), [
            "::error file=crates/test/src/lib.rs,line=3,col=4::span query column expected 'lower', got 'shift%25\\n'"
        ])

    def test_member_inventory_requires_exact_files_and_counts(self) -> None:
        """A second file without functions still needs its own row, separate from behavior."""
        with tempfile.TemporaryDirectory() as folder, redirect_stdout(io.StringIO()):
            root = Path(folder)
            src = root / "crates/nevrotick-engine/src"
            (src / "bin").mkdir(parents=True)
            (src / "lib.rs").touch()
            (src / "bin/tool.rs").touch()
            core_src = root / "crates/time-core/src"
            core_src.mkdir(parents=True)
            (core_src / "lib.rs").touch()
            lib = check.Row("member-file", "crates/nevrotick-engine/src/lib.rs", 1, 1, "3", "2")
            binary = check.Row("member-file", "crates/nevrotick-engine/src/bin/tool.rs", 1, 1, "0", "0")
            core = check.Row("member-file", "crates/time-core/src/lib.rs", 1, 1, "4", "0")
            valid = [lib, core, binary]
            self.assertEqual(check.check_member_projection(root, [lib, *self.rows, core, binary]), self.rows)
            for bad in ([lib, core], [lib, binary], [binary, core], [*valid, binary], [*valid, core],
                        [lib, core, binary._replace(actual="-1")], [lib, binary, core._replace(expected="1.0")],
                        [lib, binary, core._replace(path="fake.rs")]):
                with self.subTest(rows=bad), self.assertRaises(ValueError):
                    check.check_member_projection(root, bad)

    def test_empty_core_cannot_pass_with_a_complete_engine(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            lib = "crates/nevrotick-engine/src/lib.rs"
            (root / lib).parent.mkdir(parents=True)
            (root / lib).touch()
            with self.assertRaisesRegex(ValueError, "inventory changed"):
                check.check_member_projection(root, [check.Row("member-file", lib, 1, 1, "1", "0")])

    def test_comparison_controls_are_specific_and_confined_to_examples(self) -> None:
        samples = [r for r in self.rows if r.rule == "compared-pair"]
        self.assertEqual(len(samples), 6)
        duplicate = next(r for r in samples if r.line == 43)
        incompatible = next(r for r in samples if r.line == 44)
        rest = [r for r in self.rows if r != duplicate]
        for bad in (rest, self.rows + [duplicate], rest + [duplicate._replace(actual=incompatible.actual)],
                    self.rows + [duplicate._replace(line=48)],
                    self.rows + [incompatible._replace(path="crates/time-core/src/regression.rs")]):
            with redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
                self.verify(self.sites, bad)

    def test_mixed_duration_units_require_exact_controls_and_no_product_hits(self) -> None:
        mixed = [row for row in self.rows if row.rule == "duration-arithmetic"]
        self.assertEqual(len(mixed), 4)
        hit = mixed[0]._replace(path="crates/nevrotick-engine/src/series.rs")
        for bad in (self.rows + [hit], self.rows + mixed, [r for r in self.rows if r != mixed[0]]):
            with redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
                self.verify(self.sites, bad)

    def test_repeated_operands_require_exact_controls_and_no_product_hits(self) -> None:
        samples = [r for r in self.rows if r.rule == "repeated-operand"]
        self.assertEqual(len(samples), 9)
        original = samples[0]
        rest = [r for r in self.rows if r != original]
        for bad in (rest, self.rows + [original], rest + [original._replace(actual="checked_add")],
                    self.rows + [original._replace(path="crates/nevrotick-engine/src/session.rs")]):
            with redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
                self.verify(self.sites, bad)

    def test_library_paths_do_not_absorb_binary_or_parent_paths(self) -> None:
        for path in ("time-core/src/../lib.rs", "time-core/src//history.rs",
                     "time-core/src/bin/tool.rs", "time-core/src/branch/file.rs.bak"):
            self.assertIsNone(check.FIXTURE_PATH.fullmatch(path))

    def test_inventory_matches_workspace(self) -> None:
        with tempfile.TemporaryDirectory() as folder, redirect_stdout(io.StringIO()):
            root: Path = Path(folder)
            sites: set[check.Site] = check.project(root, root)
            self.assertEqual(len(sites), 315)
            self.assertEqual(len({path.split("/")[1] for _, path in sites}), 8)
            engine = [path for _, path in sites if path.startswith("crates/nevrotick-engine/")]
            self.assertEqual((len(engine), len(set(engine))), (192, 18))
            core_paths = [path for _, path in sites if path.startswith("crates/time-core/")]
            self.assertEqual((len(core_paths), len(set(core_paths))), (74, 10))
            crates = json.loads((root / "rust-project.json").read_text())["crates"]
            binaries = {crate["root_module"] for crate in crates
                        if crate["display_name"] == "nevrotick_engine_nevrotick_observe"}
            binary = "crates/nevrotick-engine/src/bin/nevrotick-observe.rs"
            self.assertEqual(binaries, {binary, "healthy/" + binary, "faulty/" + binary})
            for variant in ("healthy", "faulty"):
                src = root / variant / "crates/nevrotick-engine/src"
                self.assertTrue((src / "bin/nevrotick_observe/adjustment_observation.rs").is_file())
                self.assertNotIn("adjustment_observation", (src / "lib.rs").read_text())
                # Siblings share one declaration per ancestor. Preserve an existing
                # fixture when its file also becomes a module parent.
                self.assertEqual((src / "lib.rs").read_text().count("mod nts_ke_experiment;"), 1)
                worker = src / "nts_ke_experiment/recovery/history_worker"
                self.assertEqual(worker.with_suffix(".rs").read_text().count("mod phase;"), 1)
                self.assertIn("mod cycle;", (worker / "phase.rs").read_text())
                self.assertIn("mod expiry;", (worker / "absence.rs").read_text())
                core = root / variant / "crates/time-core/src/conditioned_fit.rs"
                self.assertIn("mod history;", core.read_text())
                self.assertIn("fn ", core.read_text())
            lifted = root / "lift-swap/crates/time-core/src/conditioned_fit.rs"
            self.assertNotIn("mod history;", lifted.read_text())
            exchange: str = (root / "regression/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("numerator: if offset_numerator >= 0 { offset_numerator } else { 0 }", exchange)
            self.assertIn("let mut delay_copy = round_trip_numerator; delay_copy = 0;", exchange)
            stage: str = (root / "regression/crates/ntp-exchange/src/association.rs").read_text()
            self.assertIn("let mut receive = header.receive_timestamp(); "
                          "receive = header.transmit_timestamp();", stage)
            self.assertIn("peer_t3 = self.saved_real_t1; exchange_arithmetic(", stage)
            final: str = (root / "shadow-final/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("let offset_numerator = 0; let phase = offset_numerator;", final)
            intermediate: str = (root / "shadow-intermediate/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("let receive_delta = 0; let receive_copy = receive_delta;", intermediate)
            final_checked: str = (root / "shadow-final-checked/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("let offset_numerator = offset_numerator.checked_abs().ok_or(())?;", final_checked)
            intermediate_checked: str = (root / "shadow-intermediate-checked/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("let receive_delta = receive_delta.checked_abs().ok_or(())?;", intermediate_checked)
            reassigned: str = (root / "timestamp-reassigned/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("real_t1: T, mut peer_t2: T, peer_t3: T, local_t4: T", reassigned)
            self.assertIn("peer_t2 = peer_t3; let receive_delta = peer_t2.ticks().checked_sub(real_t1.ticks())",
                          reassigned)
            self.assertIn("let peer_elapsed = peer_t3.ticks().checked_sub(peer_t2.ticks())", reassigned)
            copied: str = (root / "timestamp-copy/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("real_t1: T, peer_t2: T, peer_t3: T, local_t4: T", copied)
            self.assertIn("let received: T = peer_t2; let receive_delta = received.ticks().checked_sub(real_t1.ticks())",
                          copied)
            self.assertIn("let peer_elapsed = peer_t3.ticks().checked_sub(received.ticks())", copied)
            swapped: str = (root / "capture-swap/crates/nevrotick-engine/src/measurement.rs").read_text()
            self.assertIn("let lower_copy = upper;", swapped)
            self.assertIn("let upper_copy = lower;", swapped)
            capture_checked: str = (root / "capture-shadow-checked/crates/nevrotick-engine/src/measurement.rs").read_text()
            self.assertIn("let lower = lower.checked_add(Duration::from_nanos(1)).ok_or(())?;", capture_checked)
            relative: str = "crates/nevrotick-engine/src/relative.rs"
            scale: str = (root / "scale-value" / relative).read_text()
            self.assertIn("PHASE_SECONDS_DENOMINATOR: u64 = 8_589_934_592_000_000_001;", scale)
            self.assertIn("let divisor = PHASE_SECONDS_DENOMINATOR;", scale)
            origin: str = (root / "tick-origin" / relative).read_text()
            self.assertIn("let row = reference_ticks(anchor);", origin)
            self.assertEqual(origin.count("match row.cmp(&anchor)"), 2)
            distance: str = (root / "distance-shadow/crates/nevrotick-engine/src/quality.rs").read_text()
            self.assertIn("let peer_distance = root_distance; let published = peer_distance;", distance)
            self.assertIn("peer_distance: published,", distance)
            interval: str = (root / "interval-swap/crates/time-core/src/selection.rs").read_text()
            self.assertIn("Some((upper, lower))", interval)
            fit: str = (root / "fit-shadow/crates/time-core/src/regression.rs").read_text()
            self.assertIn("let scaled_rate = -scaled_rate;", fit)
            self.assertIn("let slope = scaled_rate;", fit)
            reset: str = (root / "fit-reset/crates/time-core/src/regression.rs").read_text()
            self.assertIn("covariance = 0.0; Ok(covariance)", reset)
            lifts: str = (root / "lift-swap/crates/time-core/src/conditioned_fit.rs").read_text()
            self.assertIn("let (rate, intercept) = prepare_coefficients(", lifts)
            self.assertIn("lift_estimate(intercept, LiftRole::Phase, phase_exponent)", lifts)
            negation: str = (root / "negation/crates/nevrotick-ui/src/status_ui.rs").read_text()
            self.assertIn("self.current && matches!", negation)

    def test_unregistered_regression_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as folder, patch.dict(check.REGRESSIONS, {}, clear=True):
            with self.assertRaisesRegex(ValueError, "Regression fixtures"):
                check.project(Path(folder), Path(folder))

    def test_unregistered_semantic_control_is_rejected(self) -> None:
        folder: str
        with tempfile.TemporaryDirectory() as folder, patch.dict(check.CONTROLS, {}, clear=True):
            with self.assertRaisesRegex(ValueError, "Semantic controls"):
                check.project(Path(folder), Path(folder))

    def test_missing_independent_oracle_is_rejected(self) -> None:
        folder: str
        with tempfile.TemporaryDirectory() as folder, patch.dict(check.ORACLES, {}, clear=True):
            with redirect_stdout(io.StringIO()), self.assertRaisesRegex(ValueError, "independent semantic"):
                check.project(Path(folder), Path(folder))

    def test_oracle_reader_rejects_invalid_pairs(self) -> None:
        pair: str
        folder: str
        for pair in ('["same", "same"]', '["only one"]', '["healthy", 3]'):
            with self.subTest(pair=pair), tempfile.TemporaryDirectory() as folder:
                root: Path = Path(folder)
                (root / "oracles.toml").write_text('["crates/test/src/lib.rs"]\nsite = ' + pair)
                with patch.object(check, "PACK", root), self.assertRaisesRegex(ValueError, "oracle pair"):
                    check.semantic_oracles()

    def test_regression_edits_must_apply_once(self) -> None:
        for edits in ([], [["absent", "x"]], [["read", "x"]], [["value", "value"]]):
            spec = check.Fixture(source="{{value=>other}} read read", sites=["site"], regression=edits)
            with self.subTest(edits=edits), self.assertRaisesRegex(ValueError, "regression"):
                check.render_control("example", spec, "regression")

    def test_crossed_and_conditional_controls_are_distinct(self) -> None:
        path: str = "crates/time-domain/src/exchange.rs"
        sites: set[check.Site] = self.sites | {
            ("return-offset", path), ("ntp-receive_delta", path), ("ntp-peer_elapsed", path),
        }
        rows: list[check.Row] = list(self.rows)
        prefix: str
        origin: str
        for prefix, origin in [("", "offset_numerator"), ("healthy/", "offset_numerator"),
                               ("faulty/", "round_trip_numerator"),
                               ("regression/", "unverified numerator expression"),
                               ("shadow-final/", "unverified numerator expression"),
                               ("shadow-intermediate/", "offset_numerator"),
                               ("shadow-final-checked/", "unverified numerator expression"),
                               ("shadow-intermediate-checked/", "offset_numerator"),
                               ("timestamp-reassigned/", "offset_numerator"),
                               ("timestamp-copy/", "offset_numerator")]:
            rows.append(check.Row("return-offset", prefix + path, 3, 4, "offset_numerator", origin))
            receive: str = "peer_t2.checked_sub(real_t1)"
            elapsed: str = "peer_t3.checked_sub(peer_t2)"
            if prefix == "faulty/":
                receive = "peer_t2.checked_sub(local_t4)"
                elapsed = "peer_t3.checked_sub(real_t1)"
            elif prefix == "timestamp-reassigned/":
                receive = "unverified timestamp.checked_sub(real_t1)"
                elapsed = "peer_t3.checked_sub(unverified timestamp)"
            rows.append(check.Row("ntp-receive_delta", prefix + path, 4, 5,
                                  "peer_t2.checked_sub(real_t1)", receive))
            rows.append(check.Row("ntp-peer_elapsed", prefix + path, 5, 6,
                                  "peer_t3.checked_sub(peer_t2)", elapsed))
        with redirect_stdout(io.StringIO()):
            self.verify(sites, rows)
        substitutions: list[tuple[str, str, str]] = [
            ("regression/", "return-offset", "offset_numerator"),
            ("regression/", "return-offset", "round_trip_numerator"),
            ("faulty/", "return-offset", "unverified numerator expression"),
            ("regression/", "ntp-peer_elapsed", "peer_t3.checked_sub(real_t1)"),
            ("timestamp-reassigned/", "ntp-receive_delta", "peer_t2.checked_sub(real_t1)"),
            ("timestamp-reassigned/", "ntp-peer_elapsed", "peer_t3.checked_sub(peer_t2)"),
            ("timestamp-copy/", "ntp-receive_delta", "unverified timestamp.checked_sub(real_t1)"),
            ("timestamp-copy/", "ntp-peer_elapsed", "peer_t3.checked_sub(unverified timestamp)"),
        ]
        bad_rows: list[list[check.Row]] = [rows[:-2], rows + rows[-2:]]
        rule: str
        actual: str
        for prefix, rule, actual in substitutions:
            bad_rows.append([row._replace(actual=actual) if (row.path, row.rule) == (prefix + path, rule)
                             else row for row in rows])
        bad: list[check.Row]
        for bad in bad_rows:
            with self.subTest(rows=bad), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
                self.verify(sites, bad)

    def test_missing_or_changed_source(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "lib.rs"
            file.write_bytes(b"fn original() {}")
            with check.ZipFile(root / "src.zip", "w") as archive:
                archive.write(file)
            with redirect_stdout(io.StringIO()):
                check.check_inputs(root, root)
            file.write_bytes(b"fn modified() {}")
            with self.assertRaises(ValueError):
                check.check_inputs(root, root)
            (root / "absent.rs").touch()
            with self.assertRaises(KeyError):
                check.check_inputs(root, root)

    def test_truncated_result(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            results = root / "results/nevrotick/rust-correctness/queries"
            results.mkdir(parents=True)
            for query in (check.PACK / "queries").glob("*.ql"):
                (results / query.with_suffix(".bqrs").name).touch()
            replies: list[bytes] = [b'{"result-sets":[{"name":"#select","rows":1}]}', b'{"#select":{"tuples":[]}}']
            with patch.object(check, "run_command", side_effect=replies), self.assertRaisesRegex(
                    ValueError, "Incomplete decode"):
                check.read_rows(root, check.CommandCustody())


class SemanticOracleTests(unittest.TestCase):
    """Every named semantic role has fixed healthy, faulty and neighboring meanings."""

    def setUp(self) -> None:
        self.sites: set[check.Site] = set(check.ORACLES)
        self.rows: list[check.Row] = []
        rule: str
        path: str
        healthy: str
        faulty: str
        prefix: str
        actual: str
        variant: str
        paths: check.ControlOwners
        line: int
        wanted: str
        got: str
        for (rule, path), (healthy, faulty) in sorted(check.ORACLES.items()):
            for prefix, actual in [("", healthy), ("healthy/", healthy), ("faulty/", faulty)]:
                self.rows.append(check.Row(rule, prefix + path, 1, 1, healthy, actual))
            if path in check.REGRESSIONS:
                diagnostic: check.Faults | None = check.REGRESSIONS[path].get(rule)
                self.rows.append(check.Row(rule, "regression/" + path, 1, 1, healthy,
                                           diagnostic.regression if diagnostic else healthy))
            for variant, paths in check.CONTROLS.items():
                if path in paths:
                    self.rows.append(check.Row(rule, variant + "/" + path, 1, 1, healthy,
                                               paths[path].get(rule, healthy)))
        self.rows.extend(check.Row("duration-unit", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.UNITS)
        self.rows.extend(check.Row("duration-arithmetic", "units.rs", line, 1, lhs, rhs)
                         for line, lhs, rhs in check.MIXED)
        self.rows.extend(check.Row("repeated-operand", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.REPEATED)
        self.rows.extend(check.Row("compared-pair", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.COMPARISONS)
        self.rows.extend(check.Row("getter-field", path, 1, 1, wanted, got)
                         for path, wanted, got in check.GETTERS)

    def test_all_literal_semantics_and_neighbor_controls(self) -> None:
        self.assertEqual(len(self.sites), 315)
        self.assertTrue(all(healthy != faulty for healthy, faulty in check.ORACLES.values()))
        with redirect_stdout(io.StringIO()):
            check.verify(self.sites, self.rows)

    def test_missing_core_result_is_lost_coverage(self) -> None:
        """A correct fixture pair cannot compensate for a selector missing the product."""
        path: str = "crates/time-core/src/conditioned_fit.rs"
        rows: list[check.Row] = [
            row for row in self.rows if (row.rule, row.path) != ("lift-frequency_ratio", path)
        ]
        errors: io.StringIO = io.StringIO()
        with redirect_stderr(errors), self.assertRaisesRegex(ValueError, "^1 mismatches"):
            check.verify(self.sites, rows)
        self.assertIn(f"Missing Counter({{('lift-frequency_ratio', '{path}'): 1}})", errors.getvalue())

    def test_history_edges_and_grid_use_independent_physical_units(self) -> None:
        worker = "crates/nevrotick-engine/src/nts_ke_experiment/recovery/history_worker/"
        for module, name, origin in (("absence/expiry", "expiry", "through"),
                                     ("delay/continuity", "restart", "end")):
            path = worker + module + ".rs"
            self.assertEqual(check.ORACLES[name + "-tick", path][0], "Duration::from_nanos(1)")
            self.assertEqual(check.ORACLES[name + "-before", path][0], origin + ".checked_sub(tick)")
            self.assertEqual(check.ORACLES[name + "-after", path][0], origin + ".checked_add(tick)")
        grid = worker + "phase/cycle.rs"
        nanos = 10 ** 9
        ticks = nanos // 100
        self.assertIn(f"*{ticks}.0:round_ties_even", check.ORACLES["cycle-ticks", grid][0])
        self.assertIn(f"/{ticks}.0)", check.ORACLES["cycle-offset", grid][0])
        self.assertIn(f"/{1 << 33}.0", check.ORACLES["cycle-anchor", grid][0])
        self.assertIn(f"/{nanos}.0", check.ORACLES["cycle-anchor", grid][0])

    def test_nested_clock_roles_reject_dropped_sites_and_inclusive_boundary_changes(self) -> None:
        path = "crates/time-core/src/conditioned_fit/history.rs"
        target = next(r for r in self.rows if r.path == path and r.rule == "projection-horizon")
        remaining = [r for r in self.rows if r != target]
        wrong = target._replace(actual="ticks>=horizon.nanoseconds()*2")
        for bad in (remaining, remaining + [wrong], self.rows + [target]):
            with redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
                check.verify(self.sites, bad)

    def test_engine_scales_match_exact_nanosecond_units(self) -> None:
        """Each second holds a billion nanoseconds, each split into Q33 or Q32 ticks."""
        path = "crates/nevrotick-engine/src/measurement.rs"
        for role, bits in (("phase", 33), ("round-trip", 32)):
            with self.subTest(role=role):
                self.assertEqual(check.ORACLES[f"nominal-{role}-denominator", path][0],
                                 f"1u64<<{bits}")
                self.assertEqual(check.ORACLES[f"nominal-{role}-seconds", path][0],
                                 f"nominal_seconds(self.numerator,{(1 << bits) * 1_000_000_000})")

    def test_endpoint_and_regression_scales_are_distinct(self) -> None:
        """A second spans 10^9 nanoseconds, 2^32 NTP ticks or 2^33 phase ticks."""
        interval = "crates/nevrotick-engine/src/roughtime/interval.rs"
        normal = "crates/time-core/src/regression/normalization.rs"
        projection = "crates/time-core/src/regression/projection.rs"
        nanos = 10**9
        bits = 32
        expected = {
            ("endpoint-rate", interval): str(nanos),
            ("endpoint-second", interval): f"RATE_DENOMINATOR*{nanos}",
            ("endpoint-whole_ticks", interval): f"(unix_seconds+NTP_UNIX_OFFSET_SECONDS)<<{bits}",
            ("endpoint-fraction", interval): f"(scaled%SCALED_SECOND)<<{bits}",
            ("regression-seconds-relative", normal): f"SecondsDivide(Time,{nanos}.0)",
            ("regression-seconds-elapsed", projection): f"SecondsDivide(Time,{nanos}.0)",
            ("regression-seconds-phase", normal): f"SecondsDivide(Phase,{2 * (1 << bits)}.0)",
        }
        for key, value in expected.items():
            with self.subTest(key=key):
                self.assertEqual(check.ORACLES[key][0], value)

    def test_boundary_and_weight_swaps_fail_on_the_source_alone(self) -> None:
        """Leave both example trees intact and check the product diagnostic for each mistake."""
        for rule, mistake in (("open-overlap", "lower<=upper"), ("cadence-due", "reading<=due"),
                              ("attempt-shortened", "remaining<=self.config.request_timeout"),
                              ("chart-rate_mean", "self.rate.divide_positive(self.phase_weight)"),
                              ("regression-degrees", "sample_count.checked_sub(1)")):
            target, = (r for r in self.rows if r.rule == rule and r.path.startswith("crates/"))
            changed = [r._replace(actual=mistake) if r == target else r for r in self.rows]
            errors = io.StringIO()
            with self.subTest(rule=rule), redirect_stderr(errors), self.assertRaisesRegex(ValueError, "^1 mismatches"):
                check.verify(self.sites, changed)
            self.assertIn(f"{target.path}:1:1 {rule}", errors.getvalue())

    def test_epoch_offsets_and_interval_units_have_independent_anchors(self) -> None:
        """Anchor the declared units in calendar days, decimal SI units and binary ticks."""
        unix = date(1970, 1, 1)
        seconds = 24 * 60 * 60
        nanos = 10**9
        ticks = 1 << 32
        engine = "crates/nevrotick-engine/src/"
        anchors = {
            ("clock_capture.rs", "filetime-epoch"): (unix - date(1601, 1, 1)).days * seconds * (nanos // 100),
            ("clock_capture.rs", "filetime-frequency"): nanos // 100,
            ("measurement.rs", "wall-epoch-seconds"): (unix - date(1900, 1, 1)).days * seconds,
            ("measurement.rs", "wall-nanos-per-second"): nanos,
            ("quality.rs", "interval-NANOS_PER_SECOND"): nanos,
            ("quality.rs", "interval-Q32_SECONDS_DENOMINATOR"): ticks,
            ("quality.rs", "interval-CORRECTED_SECONDS_DENOMINATOR"): ticks * nanos,
        }
        for (file, rule), number in anchors.items():
            with self.subTest(rule=rule):
                self.assertEqual(check.ORACLES[rule, engine + file][0], str(number))

    def test_missing_engine_arithmetic_evidence_fails(self) -> None:
        """Losing a selector must fail even when both fixture rows are intact."""
        for rule in ("nominal-phase-seconds", "midpoint-half", "observe-offset-1", "filetime-magnitude",
                     "quality-root_delay", "chart-read", "series-done_elapsed_ns", "wall-coordinate",
                     "wall-before", "interval-phase", "quality-get-peer_distance", "quality-return-path",
                     "quality-field-root_delay", "quality-publish-intervals", "interval-seconds-server",
                     "rounding-round_up", "window-sum", "window-square"):
            with self.subTest(rule=rule):
                rows = [row for row in self.rows if not (row.rule == rule and row.path.startswith("crates/"))]
                errors = io.StringIO()
                with redirect_stderr(errors), self.assertRaisesRegex(ValueError, "^1 mismatches"):
                    check.verify(self.sites, rows)
                self.assertIn("Selection changed. Missing", errors.getvalue())
                self.assertIn(rule, errors.getvalue())

    def test_missed_t2_reassignment_reports_the_required_variant(self) -> None:
        """Compare the real collector's diagnostic to the independently specified T2 role."""
        path: str = "timestamp-reassigned/crates/time-domain/src/exchange.rs"
        rows: list[check.Row] = [
            row._replace(actual="peer_t2.checked_sub(real_t1)")
            if (row.rule, row.path) == ("ntp-receive_delta", path) else row for row in self.rows
        ]
        errors: io.StringIO = io.StringIO()
        with redirect_stderr(errors), self.assertRaisesRegex(ValueError, "^1 mismatches"):
            check.verify(self.sites, rows)
        self.assertIn("ntp-receive_delta expected 'unverified timestamp.checked_sub(real_t1)', "
                      "observed 'peer_t2.checked_sub(real_t1)'", errors.getvalue())

    def test_every_fault_requires_its_specific_semantic_literal(self) -> None:
        rule: str
        path: str
        row: check.Row
        for rule, path in sorted(self.sites):
            rows: list[check.Row] = [row._replace(actual="unrelated diagnostic")
                    if (row.rule, row.path) == (rule, "faulty/" + path) else row
                    for row in self.rows]
            with self.subTest(rule=rule), redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                with self.assertRaises(ValueError):
                    check.verify(self.sites, rows)

    def test_every_site_rejects_synchronized_expectation_drift(self) -> None:
        rule: str
        path: str
        row: check.Row
        for rule, path in sorted(self.sites):
            rows: list[check.Row] = [row._replace(expected="weakened", actual="other" if row.path.startswith("faulty/")
                                 else "weakened")
                    if row.rule == rule and row.path in (path, "healthy/" + path, "faulty/" + path)
                    else row for row in self.rows]
            with self.subTest(rule=rule), redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                with self.assertRaises(ValueError):
                    check.verify(self.sites, rows)

    def test_targeted_diagnostics_and_unchanged_neighbors_are_exact(self) -> None:
        prefixes: tuple[str, ...] = ("regression/", *(variant + "/" for variant in check.CONTROLS))
        index: int
        row: check.Row
        for index, row in enumerate(self.rows):
            if not row.path.startswith(prefixes):
                continue
            rows: list[check.Row] = [*self.rows[:index], row._replace(actual="unrelated diagnostic"), *self.rows[index + 1:]]
            with self.subTest(path=row.path, rule=row.rule), redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                with self.assertRaises(ValueError):
                    check.verify(self.sites, rows)
