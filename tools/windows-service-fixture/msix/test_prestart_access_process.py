# SPDX-License-Identifier: GPL-2.0-only
"""Use real POSIX pipes to exercise the watchdog-parent consumer and fixed supervisor."""

from contextlib import ExitStack
from dataclasses import replace
from hashlib import sha256
import json
import os
from pathlib import Path
from subprocess import Popen, TimeoutExpired
from tempfile import TemporaryDirectory
import time
from traceback import format_exception
from typing import BinaryIO, Callable
import unittest
from unittest.mock import patch
from uuid import UUID

import prestart_deployment_session as session
from prestart_access_process import (
    AccessWatchdogInputs, PrestartAccessAttempt, _limited_budgets, _remaining, _windows_path,
)
from prestart_deployment_owner import RenderedAccessOwner, render_prestart_access_owner
from prestart_receipts import DeploymentRun, Member, PrestartObservation, PrestartProbe, ReceiptRefused, Run
import test_prestart_deployment_session as fixtures
import test_prestart_receipts as receipts


# Independent inert producer with the parent's fixed argv and transport. A, U and
# EOF are observed in the spawned process; its POSIX exit is independent of the
# native DWORD the fixture puts on its dedicated status pipe.
_PARENT: bytes = b"""#!/usr/bin/python3
from hashlib import sha256
from pathlib import Path
import json, sys
mode, parent, parent_size, parent_pin, actor_sid, watchdog, size, pin, role, nonce, diagnostic, guardian, gs, gh, ps, ph, owner, osz, oh, run, *budgets = sys.argv[1:]
assert mode == '--supervise-access-parent' and parent == sys.argv[0]
assert actor_sid == {'access': 'S-1-5-21-123-456-789-1001', 'standard': 'S-1-5-21-123-456-789-1002'}[role]
parent_bytes = Path(parent).read_bytes()
assert int(parent_size) == len(parent_bytes) and parent_pin == sha256(parent_bytes).hexdigest()
root = Path(diagnostic).parent
case = json.loads((root / 'case.json').read_bytes())
assert Path(watchdog).name == 'prestart_deployment_watchdog.exe'
assert Path(guardian).name == 'prestart_deployment_guardian.ps1'
assert Path(owner).name == 'prestart_deployment_owner.ps1'
owner_bytes = Path(owner).read_bytes()
assert int(osz) == len(owner_bytes) and oh == sha256(owner_bytes).hexdigest()
assert 0 < int(budgets[0]) < int(budgets[1]) <= 4000
assert 0 < int(budgets[2]) < int(budgets[3]) <= 4000
assert int(budgets[3]) - int(budgets[2]) >= 4
command = sys.stdin.buffer.read(2)
assert command == case['command'].encode()
if command:
    response = (root / 'wire.bin').read_bytes()
    if response:
        sys.stdout.buffer.write(response)
sys.stdout.buffer.flush()
diagnostics = (root / 'diagnostics.bin').read_bytes()
Path(diagnostic).write_bytes(diagnostics)
if case['fault'] == 'different-diagnostics':
    diagnostics = diagnostics + b'X'
if case['fault'] == 'foreign-nonce':
    nonce = 'e' * 32 if nonce != 'e' * 32 else 'f' * 32
if case['fault'] == 'foreign-run':
    run = '00000000-0000-0000-0000-000000000001'
if case['fault'] == 'foreign-role':
    role = 'standard' if role == 'access' else 'access'
if case['fault'] == 'foreign-image':
    pin = '0' * 64
line = f"nevrotick-prestart-access-exit-v1 {run} {role} {nonce} {pin} 413 {case['native_exit']} {len(diagnostics)} {sha256(diagnostics).hexdigest()}".encode()
if case['fault'] == 'extra-record':
    line += b'\\n' + line
if case['fault'] != 'missing-record':
    sys.stderr.buffer.write(line + b'\\n')
sys.stderr.buffer.flush()
if case['fault'] == 'hold-status':
    import os, time
    os.close(1)
    end = time.monotonic() + 6
    while not (root / 'release').exists():
        if time.monotonic() >= end:
            raise SystemExit(77)
        time.sleep(0.01)
raise SystemExit(case['parent_exit'])
"""


class NativeAccessProcessTests(unittest.TestCase):
    def setUp(self) -> None:
        self.full: fixtures.FullPrestartSessionTests = fixtures.FullPrestartSessionTests()
        self.full.setUp()
        self.run: DeploymentRun = self.full.fixture.deployment_run()
        self.files: ExitStack = ExitStack()
        self.addCleanup(self.files.close)
        self.root: Path = Path(self.files.enter_context(TemporaryDirectory()))
        self.files.enter_context(patch("prestart_access_process._windows_path", side_effect=str))
        self.work: float = time.monotonic() + 4.0
        self.retire: float = self.work + 1.0

    def prepare(self, name: str, *, probe: PrestartProbe = PrestartProbe.ACCESS,
                command: str = "", response: bytes = b"", diagnostics: bytes = b"",
                native_exit: int = 0, parent_exit: int = 0, fault: str = "",
                diagnostic_access: int = os.O_RDONLY,
                interpreter_pin: Member = Member(2, "2" * 64),
                expected_actor_sid: str | None = None) -> tuple[PrestartAccessAttempt, Path, BinaryIO]:
        shelf: Path = self.root / name
        shelf.mkdir()
        parent: Path = shelf / "prestart_access_parent.exe"
        watchdog: Path = shelf / "prestart_deployment_watchdog.exe"
        guardian: Path = shelf / "prestart_deployment_guardian.ps1"
        parent.write_bytes(_PARENT)
        parent.chmod(0o700)
        watchdog.write_bytes(b"fixed watchdog bytes checked by the launch consumer")
        guardian_bytes: bytes = b"inert guardian"
        guardian.write_bytes(guardian_bytes)
        diag: Path = shelf / "prestart-access-diagnostics.log"
        diag.touch(mode=0o600)
        stream: BinaryIO = self.files.enter_context(os.fdopen(os.open(diag, diagnostic_access), "rb", buffering=0))
        (shelf / "wire.bin").write_bytes(response)
        (shelf / "diagnostics.bin").write_bytes(diagnostics)
        (shelf / "case.json").write_text(json.dumps({
            "command": command, "native_exit": native_exit, "parent_exit": parent_exit, "fault": fault,
        }), encoding="ascii")
        if expected_actor_sid is None:
            expected_actor_sid = "S-1-5-21-123-456-789-1001" if probe is PrestartProbe.ACCESS else "S-1-5-21-123-456-789-1002"
        template: Path = Path(__file__).with_name("prestart_deployment_owner.ps1.in")
        template_bytes: bytes = template.read_bytes()
        pins: dict[str, Member] = {
            "child_module": Member(1, "6" * 64),
            "session_module": Member(1, "7" * 64),
            "deployment_helper": Member(1, "8" * 64),
            "observer": Member(1, self.run.observer_sha256),
        }
        owner: RenderedAccessOwner = render_prestart_access_owner(
            template, Member(len(template_bytes), sha256(template_bytes).hexdigest()),
            self.run, probe, expected_actor_sid, pins, 1800, stage=shelf,
        )
        owner.path.write_bytes(owner.contents)
        inputs: AccessWatchdogInputs = AccessWatchdogInputs(
            parent, Member(len(_PARENT), sha256(_PARENT).hexdigest()),
            watchdog, Member(watchdog.stat().st_size, sha256(watchdog.read_bytes()).hexdigest()),
            guardian, Member(len(guardian_bytes), sha256(guardian_bytes).hexdigest()), interpreter_pin, owner,
        )
        result: PrestartAccessAttempt = PrestartAccessAttempt(
            inputs, diag, stream, (1800, 2300), (2600, 3400))

        def reap_control() -> None:
            process = result._process
            if process is not None:
                for pipe in (process.stdin, process.stdout, process.stderr):
                    if pipe is not None:
                        pipe.close()
                process.wait(timeout=3.0)

        self.files.callback(reap_control)
        return result, diag, stream

    def test_requires_bounded_actor_sid_before_native_access_launch(self) -> None:
        index: int
        sid: str
        for index, sid in enumerate(("", "s-1-5-18", "S-1-5-018", 'S-1-5-18"', "S-1-5" + "-1" * 16)):
            with self.subTest(sid=sid):
                with self.assertRaisesRegex(ReceiptRefused, "invalid pre-start access owner SID"):
                    self.prepare(f"invalid-actor-{index}", expected_actor_sid=sid)

    def test_diagnostic_descriptor_with_write_access_refuses_before_relay_launch(self) -> None:
        access: PrestartAccessAttempt
        diagnostics: Path
        stream: BinaryIO
        access, diagnostics, stream = self.prepare("writable-descriptor", diagnostic_access=os.O_RDWR)
        self.assertTrue(stream.readable())
        self.assertFalse(stream.writable())
        with patch("prestart_access_process.Popen", side_effect=AssertionError("launched native access relay")):
            with self.assertRaisesRegex(ReceiptRefused, "native access requires a read-only diagnostic descriptor"):
                access.start(self.run, self.work, self.retire)
        access.request_retirement(self.retire)
        access.wait_retired(self.retire)
        self.assertIsNone(access._process)
        self.assertFalse(stream.closed)
        self.assertEqual(diagnostics.read_bytes(), b"")

    def test_both_original_access_pipes_through_real_prestart_launch_consumer(self) -> None:
        access, _, _ = self.prepare("access", command="A", response=self.full.access)
        standard, _, _ = self.prepare("standard", probe=PrestartProbe.STANDARD, command="U",
                                      response=self.full.standard)
        captures: session.PrestartCaptures = session.PrestartCaptures()
        with fixtures.ScriptedProcess(self.full.script, self.full.deployment.retired) as old_window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], old_window)
            result: PrestartObservation = session.launch_prestart_session(
                self.run, access, standard, deployment, self.work, self.retire, captures=captures,
            )
            self.full.deployment.assert_requests(old_window, b"SCICOAUF")
            for attempt in (access, standard):
                process: Popen[bytes] | None = attempt._process
                assert process is not None
                self.assertEqual(process.returncode, 0)
        self.assertEqual(result, PrestartObservation(
            self.run.id, "1" * 64, ((528, 528, 528), (528, 16, 16)), receipts.EXPECTED_PRIVILEGES, (3, 1),
        ))
        self.assertEqual(tuple(row.probe for row in captures.records),
                         (PrestartProbe.IDENTITY, PrestartProbe.OBSERVATION, PrestartProbe.ACCESS, PrestartProbe.STANDARD))
        with self.assertRaisesRegex(ReceiptRefused, "already used"):
            access.start(self.run, self.work, self.retire)

    def assert_refuses_before_any_launch(
        self, run: DeploymentRun, access: PrestartAccessAttempt, standard: PrestartAccessAttempt,
        expected: str,
    ) -> None:
        events: list[fixtures.LaunchEvent] = []
        deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", events)
        captures: session.PrestartCaptures = session.PrestartCaptures()
        with patch("prestart_access_process.Popen", side_effect=AssertionError("launched native access relay")) as launch:
            with self.assertRaisesRegex(ReceiptRefused, expected):
                session.launch_prestart_session(
                    run, access, standard, deployment, self.work, self.retire, captures=captures,
                )
            launch.assert_not_called()
        self.assertEqual(events, [])
        self.assertEqual(captures.records, ())

    def test_inherited_ignore_refuses_access_before_any_launch(self) -> None:
        fixtures.check_with_ignored_sigchld(self.check_unwaitable_access)

    def check_unwaitable_access(self) -> None:
        """The failed first start consumes its attempt, without a child or a second launch."""
        access: PrestartAccessAttempt
        standard: PrestartAccessAttempt
        diagnostics: Path
        other: Path
        access, diagnostics, _ = self.prepare("access", command="A", response=self.full.access, parent_exit=17)
        standard, other, _ = self.prepare("standard", probe=PrestartProbe.STANDARD, command="U",
                                         response=self.full.standard)
        reason: str = "^pre-start child wait unavailable$"
        self.assert_refuses_before_any_launch(self.run, access, standard, reason)
        self.assertFalse(standard._spent)
        with patch("prestart_access_process.Popen", side_effect=AssertionError("launched standard relay")) as launch:
            with self.assertRaisesRegex(ReceiptRefused, reason):
                standard.start(self.run, self.work, self.retire)
            launch.assert_not_called()
        standard.request_retirement(self.retire)
        standard.wait_retired(self.retire)
        for attempt, diagnostic in ((access, diagnostics), (standard, other)):
            self.assertFalse(attempt._attempted)
            self.assertIsNone(attempt._process)
            self.assertEqual(diagnostic.read_bytes(), b"")
            with self.assertRaisesRegex(ReceiptRefused, "^native access attempt already used$"):
                attempt.start(self.run, self.work, self.retire)

    def test_preflight_refuses_swapped_valid_access_roles_before_launch(self) -> None:
        access: PrestartAccessAttempt
        standard: PrestartAccessAttempt
        access, _, _ = self.prepare("access")
        standard, _, _ = self.prepare("standard", probe=PrestartProbe.STANDARD)
        self.assert_refuses_before_any_launch(self.run, standard, access, "^wrong native access launch role$")

    def test_preflight_refuses_an_equal_valued_different_run_before_launch(self) -> None:
        access: PrestartAccessAttempt
        standard: PrestartAccessAttempt
        access, _, _ = self.prepare("access")
        standard, _, _ = self.prepare("standard", probe=PrestartProbe.STANDARD)
        other_run: DeploymentRun = replace(self.run)
        self.assertEqual(other_run, self.run)
        self.assertIsNot(other_run, self.run)
        self.assert_refuses_before_any_launch(other_run, access, standard, "^foreign native access launch run$")

    def test_preflight_checks_the_second_staged_entry_before_launching_the_first(self) -> None:
        access: PrestartAccessAttempt
        access_diagnostic: Path
        standard: PrestartAccessAttempt
        diagnostic: Path
        foreign_diagnostic: Path
        access, access_diagnostic, _ = self.prepare("access")
        standard, diagnostic, _ = self.prepare("standard", probe=PrestartProbe.STANDARD)
        _, foreign_diagnostic, _ = self.prepare(
            "foreign-standard", probe=PrestartProbe.STANDARD, expected_actor_sid="S-1-5-21-123-456-789-9002",
        )
        self.assertEqual(access.check_launch(self.run, PrestartProbe.ACCESS), access_diagnostic.parent)
        entry: Path = diagnostic.with_name("prestart_deployment_owner.ps1")
        crossed: bytes = foreign_diagnostic.with_name(entry.name).read_bytes()
        self.assertEqual(entry.stat().st_size, len(crossed))
        self.assertNotEqual(entry.read_bytes(), crossed)
        entry.write_bytes(crossed)
        self.assert_refuses_before_any_launch(self.run, access, standard, "^pre-start access owner entry differs$")

    def test_malformed_standard_interpreter_pin_prevents_both_launches(self) -> None:
        access: PrestartAccessAttempt
        standard: PrestartAccessAttempt
        access, _, _ = self.prepare("access")
        standard, _, _ = self.prepare("standard", probe=PrestartProbe.STANDARD, interpreter_pin=Member(2, "g" * 64))
        self.assert_refuses_before_any_launch(self.run, access, standard, "^invalid pre-start access interpreter pin$")
        self.assertFalse(access._spent)
        self.assertFalse(standard._spent)

    def test_standard_staging_must_be_ready_before_the_provisioning_launch(self) -> None:
        for component, refusal in (
            ("prestart_access_parent.exe", "^pre-start access image differs$"),
            ("prestart_deployment_watchdog.exe", "^pre-start access image differs$"),
            ("prestart_deployment_guardian.ps1", "^pre-start access guardian differs$"),
        ):
            with self.subTest(component=component):
                access, _, _ = self.prepare("access-" + component)
                standard, diagnostic, _ = self.prepare("standard-" + component, probe=PrestartProbe.STANDARD)
                image: Path = diagnostic.with_name(component)
                original: bytes = image.read_bytes()
                image.write_bytes(bytes([original[0] ^ 1]) + original[1:])
                self.assert_refuses_before_any_launch(self.run, access, standard, refusal)

    def test_standard_diagnostics_must_be_ready_before_the_provisioning_launch(self) -> None:
        access, _, _ = self.prepare("access")
        standard, diagnostic, _ = self.prepare(
            "standard", probe=PrestartProbe.STANDARD, diagnostic_access=os.O_RDWR,
        )
        self.assert_refuses_before_any_launch(
            self.run, access, standard, "^native access requires a read-only diagnostic descriptor$",
        )
        self.assertEqual(diagnostic.read_bytes(), b"")

    def test_standard_diagnostic_custody_is_current_at_the_pair_check(self) -> None:
        for fault in ("closed", "replaced", "stale"):
            with self.subTest(fault=fault):
                access, _, _ = self.prepare("access-" + fault)
                standard, diagnostic, held = self.prepare("standard-" + fault, probe=PrestartProbe.STANDARD)
                if fault == "closed":
                    held.close()
                    reason = "^native access diagnostic file unavailable$"
                elif fault == "replaced":
                    diagnostic.unlink()
                    diagnostic.touch()
                    reason = "^foreign private native access diagnostics$"
                else:
                    diagnostic.write_bytes(b"prior result")
                    reason = "^native access requires an empty held diagnostic file$"
                self.assert_refuses_before_any_launch(self.run, access, standard, reason)
                self.assertFalse(access._spent)
                self.assertFalse(standard._spent)

    def test_used_second_attempt_does_not_consume_its_fresh_neighbor(self) -> None:
        access, _, _ = self.prepare("access")
        standard, _, _ = self.prepare("standard", probe=PrestartProbe.STANDARD)
        standard.start(self.run, self.work, self.retire)
        standard.request_retirement(self.retire)
        standard.wait_retired(self.retire)
        self.assert_refuses_before_any_launch(self.run, access, standard, "^native access attempt already used$")
        self.assertFalse(access._spent)

    def test_changed_guardian_after_preflight_retires_only_the_started_actor(self) -> None:
        access, _, _ = self.prepare("access")
        standard, diagnostic, _ = self.prepare("standard", probe=PrestartProbe.STANDARD)
        guardian: Path = diagnostic.with_name("prestart_deployment_guardian.ps1")
        original_start = access.start

        def start_then_change(
            run: DeploymentRun, deadline: float, retirement_deadline: float,
        ) -> session.OwnedDeploymentProcess:
            owner: session.OwnedDeploymentProcess = original_start(run, deadline, retirement_deadline)
            guardian.write_bytes(b"other guardian")
            return owner

        events: list[fixtures.LaunchEvent] = []
        deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", events)
        captures = session.PrestartCaptures()
        with patch.object(access, "start", side_effect=start_then_change):
            with self.assertRaisesRegex(ReceiptRefused, "^pre-start access guardian differs$"):
                session.launch_prestart_session(
                    self.run, access, standard, deployment, self.work, self.retire, captures=captures,
                )
        self.assertEqual(events, [])
        self.assertEqual(captures.records, ())
        process: Popen[bytes] | None = access._process
        assert process is not None
        self.assertEqual(process.returncode, 0)
        self.assertFalse(standard._attempted)
        self.assertIsNone(standard._process)
        self.assertEqual(diagnostic.read_bytes(), b"")

    def test_start_rechecks_the_entry_after_successful_preflight(self) -> None:
        access: PrestartAccessAttempt
        diagnostic: Path
        access, diagnostic, _ = self.prepare("access")
        self.assertEqual(access.check_launch(self.run, PrestartProbe.ACCESS), diagnostic.parent)
        entry: Path = diagnostic.with_name("prestart_deployment_owner.ps1")
        original: bytes = entry.read_bytes()
        changed: bytes = original.replace(b"$ownerRole = 'access'", b"$ownerRole = 'broken'", 1)
        self.assertEqual(len(original), len(changed))
        self.assertNotEqual(original, changed)
        entry.write_bytes(changed)
        with patch("prestart_access_process.Popen", side_effect=AssertionError("launched native access relay")):
            with self.assertRaisesRegex(ReceiptRefused, "^pre-start access owner entry differs$"):
                access.start(self.run, self.work, self.retire)

    def test_settled_native_three_retains_private_bytes_and_remains_refusal(self) -> None:
        line: bytes = b"nevrotick-deployment-owner failure=session cause=none cleanup=actor-close\r\n"
        data: bytes = line + b"nevrotick-prestart-access-capture " + json.dumps({
            "run": str(self.run.id), "role": "access", "expected": self.run.observer_sha256,
            "pid": 414, "before": None, "after": None, "exit": 44, "stdout": "/w==", "stderr": "",
        }).encode("ascii") + b"\n"
        attempt, diag, original = self.prepare("settled", native_exit=3, diagnostics=data)
        owner: session.OwnedDeploymentProcess = attempt.start(self.run, self.work, self.retire)
        with self.assertRaisesRegex(ReceiptRefused, "not settled"):
            attempt.private_diagnostic()
        attempt.request_retirement(self.retire)
        self.assertEqual(owner.stdout.read(1), b"")
        owner.stdout.close()
        with self.assertRaisesRegex(ReceiptRefused, "watchdog refused operation"):
            owner.wait_retired(self.work)
        attempt.wait_retired(self.retire)
        original.seek(1)
        result: session.PrivateAccessDiagnostic | None = attempt.private_diagnostic()
        self.assertEqual(result, session.PrivateAccessDiagnostic(self.run.id, PrestartProbe.ACCESS, 414, 44,
                                                                None, b"\xff", b""))
        self.assertEqual(original.tell(), 1)
        diag.rename(diag.with_name("retired-original"))
        diag.write_bytes(data)
        with self.assertRaisesRegex(ReceiptRefused, "foreign private native access diagnostics"):
            attempt.private_diagnostic()

    def test_rejects_coarse_or_foreign_status_and_changed_private_data(self) -> None:
        cases: tuple[tuple[int, int, str, str], ...] = (
            (0xC0000000, 0, "", "watchdog refused operation"),
            (0x10003, 0, "", "watchdog refused operation"),
            (1, 0, "", "watchdog refused operation"),
            (3, 1, "", "parent refused settlement"),
            (0, 0, "foreign-nonce", "foreign native access settlement"),
            (0, 0, "foreign-role", "foreign native access settlement"),
            (0, 0, "foreign-run", "foreign native access settlement"),
            (0, 0, "foreign-image", "foreign native access settlement"),
            (0, 0, "missing-record", "invalid native access settlement"),
            (0, 0, "extra-record", "oversized native access settlement"),
            (3, 0, "different-diagnostics", "diagnostic extent differs"),
        )
        index: int
        choice: tuple[int, int, str, str]
        for index, choice in enumerate(cases):
            native, parent, fault, expected = choice
            with self.subTest(native=native, parent=parent, fault=fault):
                attempt, _, _ = self.prepare(str(index), native_exit=native, parent_exit=parent, fault=fault)
                owner: session.OwnedDeploymentProcess = attempt.start(self.run, self.work, self.retire)
                attempt.request_retirement(self.retire)
                self.assertEqual(owner.stdout.read(1), b"")
                owner.stdout.close()
                with self.assertRaisesRegex(ReceiptRefused, expected):
                    owner.wait_retired(self.work)
                with self.assertRaisesRegex(ReceiptRefused, "not settled"):
                    attempt.private_diagnostic()

    def test_refused_access_drains_original_output_and_does_not_report_failed_cleanup(self) -> None:
        refused: bytes = self.full.deployment.reply("refused", code="actor-close", cleanup=[])
        access, _, _ = self.prepare("refused", command="A", response=refused + b"pending relay bytes",
                                    native_exit=3)
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with self.assertRaisesRegex(ReceiptRefused, "^native access refused actor-close$"):
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")
        self.assertIsNone(access.private_diagnostic())

    def test_complete_success_frame_with_native_three_cannot_advance_to_standard(self) -> None:
        access, _, _ = self.prepare("false-success", command="A", response=self.full.access, native_exit=3)
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with self.assertRaisesRegex(ReceiptRefused, "^native access watchdog refused operation$"):
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")

    def test_complete_success_bytes_cannot_survive_outer_owner_refusal(self) -> None:
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        access, _, _ = self.prepare("outer-refusal", command="A", response=self.full.access, parent_exit=1)
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        captures: session.PrestartCaptures = session.PrestartCaptures()
        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with self.assertRaisesRegex(ReceiptRefused, "^native access parent refused settlement$"):
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=captures)
            self.full.deployment.assert_requests(window, b"SCICOA")
            process: Popen[bytes] | None = access._process
            assert process is not None
            self.assertEqual(process.returncode, 1)
            self.assertEqual(tuple(row.probe for row in captures.records),
                             (PrestartProbe.IDENTITY, PrestartProbe.OBSERVATION, PrestartProbe.ACCESS))
        with self.assertRaisesRegex(ReceiptRefused, "native access diagnostics not settled"):
            access.private_diagnostic()

    def check_status_interruption(self, step: str, *, cleanup: bool = False, held: bool = False,
                                  output: bool = False, idle_failure: bool = False) -> None:
        """Break one original descriptor. Observe settlement before fixture cleanup."""
        reply: bytes = (self.full.deployment.reply("refused", code="actor-close", cleanup=[])
                        if cleanup else self.full.access)
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        if output:
            reply += b"remainder"
        access, _, _ = self.prepare("interrupted", command="A", response=reply, native_exit=3,
                                    parent_exit=int(cleanup), fault="hold-status" if held else "")
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD, parent_exit=int(idle_failure))
        captures: session.PrestartCaptures = session.PrestartCaptures()
        interrupt: KeyboardInterrupt = KeyboardInterrupt()
        budgets: list[tuple[float, float]] = []
        waits: list[float] = []
        reads: list[int] = []
        closes: list[bool] = []
        original_wait: Callable[[Popen[bytes], float | None], int] = Popen.wait

        def remaining(deadline: float) -> float:
            budget: float = _remaining(deadline)
            budgets.append((deadline, budget))
            return budget

        def wait(process: Popen[bytes], timeout: float | None = None) -> int:
            if process is access._process:
                self.assertTrue(window.retired_exit.is_set())
                other: Popen[bytes] | None = ordinary._process
                assert other is not None and other.stdin is not None
                self.assertTrue(other.stdin.closed)
                self.assertEqual(budgets[-1][1], timeout)
                waits.append(budgets[-1][0])
            return original_wait(process, timeout)

        def read(fd: int, length: int, deadline: float) -> bytes:
            child: Popen[bytes] | None = access._process
            stream: BinaryIO | None = None if child is None else (child.stdout if output else child.stderr)
            if stream is None or stream.closed or fd != stream.fileno():
                return session._read(fd, length, deadline)
            if not reads:
                original: Callable[[], None] = stream.close

                def close() -> None:
                    closes.append(stream.closed)
                    original()
                    if step == "close":
                        raise TimeoutError("private-close-marker")

                faults.enter_context(patch.object(stream, "close", close))
                length = 1
            elif step == "interrupt":
                raise interrupt
            elif step == "read":
                raise OSError("private-read-marker")
            chunk: bytes = session._read(fd, length, deadline)
            reads.append(len(chunk))
            return chunk

        try:
            with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
                deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
                with ExitStack() as faults:
                    faults.enter_context(patch("prestart_access_process._read", read))
                    faults.enter_context(patch("prestart_access_process._remaining", remaining))
                    faults.enter_context(patch.object(Popen, "wait", wait))
                    with self.assertRaises((Exception, KeyboardInterrupt)) as caught:
                        session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                        captures=captures)
                self.full.deployment.assert_requests(window, b"SCICOA")
            process: Popen[bytes] | None = access._process
            unused: Popen[bytes] | None = ordinary._process
            assert process is not None and process.stderr is not None and unused is not None
            # A held first relay consumes the shared retirement allowance.
            # The idle owner got EOF too, but its exit cannot receive credit.
            self.assertEqual(unused.returncode, None if held else int(idle_failure))
            self.assertEqual(waits, [self.retire])
            self.assertEqual(reads[0], 1)
            if step == "close":
                self.assertEqual(reads[-1], 0)
            else:
                self.assertEqual(reads, [1])
            self.assertEqual(tuple(item.probe for item in captures.records),
                             (PrestartProbe.IDENTITY, PrestartProbe.OBSERVATION)
                             + (() if cleanup else (PrestartProbe.ACCESS,)))
            failure: BaseException = caught.exception
            expiry: BaseException
            if held:
                self.assertIsNone(process.returncode)
                self.assertIsNone(os.waitid(os.P_PID, process.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT))
                self.assertFalse(process.stderr.closed)
                self.assertEqual(closes, [])
                self.assertIsInstance(failure, ExceptionGroup)
                assert isinstance(failure, ExceptionGroup)
                outstanding: BaseException
                failure, outstanding = failure.exceptions
                self.assertIsInstance(outstanding, ExceptionGroup)
                assert isinstance(outstanding, ExceptionGroup)
                idle_timeout: BaseException
                expiry, idle_timeout = outstanding.exceptions
                self.assertIsInstance(idle_timeout, TimeoutError)
                self.assertEqual(str(idle_timeout), "deployment pipe deadline")
                self.assertIsInstance(expiry, TimeoutExpired)
                assert isinstance(expiry, TimeoutExpired)
                self.assertEqual(expiry.cmd, "pre-start access relay")
                self.assertNotIn(str(self.root), str(expiry))
                self.assertNotIn(str(self.root), "".join(format_exception(caught.exception)))
            else:
                self.assertEqual(process.returncode, int(cleanup))
                self.assertEqual(closes, [False])
                assert process.stdout is not None
                self.assertTrue(process.stderr.closed and process.stdout.closed)
            if idle_failure:
                idle: BaseException
                assert isinstance(failure, ExceptionGroup)
                failure, idle = failure.exceptions
                self.assertEqual(str(idle), "native access parent refused settlement")
            if cleanup:
                primary: BaseException
                group: BaseException
                relay: BaseException
                self.assertIsInstance(failure, ExceptionGroup)
                assert isinstance(failure, ExceptionGroup)
                primary, group = failure.exceptions
                self.assertEqual(str(primary), "native access refused actor-close")
                self.assertIsInstance(group, ExceptionGroup)
                assert isinstance(group, ExceptionGroup)
                failure, relay = group.exceptions
                self.assertEqual(str(relay), "native access parent refused settlement")
            if step == "interrupt":
                self.assertIs(failure, interrupt)
            else:
                self.assertIsInstance(failure, ReceiptRefused)
                channel: str = "output" if output else "status"
                self.assertEqual(str(failure), f"native access {channel} {step} failed")
                self.assertNotIn(f"private-{step}-marker", "".join(format_exception(caught.exception)))
            with self.assertRaisesRegex(ReceiptRefused, "not settled"):
                access.private_diagnostic()
            if step == "close" and not cleanup:
                with self.assertRaisesRegex(ReceiptRefused, "status close failed"):
                    access.wait_retired(self.retire)
                with self.assertRaisesRegex(ReceiptRefused, "not settled"):
                    access.private_diagnostic()
                self.assertEqual(closes, [False])
        finally:
            if held:
                (self.root / "interrupted/release").touch()

    def test_interrupted_status_read_reaps_after_signalling_all_owners(self) -> None:
        self.check_status_interruption("read")

    def test_interrupted_status_close_cannot_become_a_native_witness(self) -> None:
        self.check_status_interruption("close")

    def test_interrupted_status_preserves_control_interrupt(self) -> None:
        self.check_status_interruption("interrupt")

    def test_interrupted_status_during_cleanup_keeps_both_failures(self) -> None:
        self.check_status_interruption("read", cleanup=True)

    def test_interrupted_status_retains_idle_owner_failure(self) -> None:
        self.check_status_interruption("read", idle_failure=True)

    def test_interrupted_status_owner_drain_keeps_read_and_exit_failures(self) -> None:
        self.check_status_interruption("read", output=True, cleanup=True)

    def test_interrupted_status_owner_drain_keeps_close_and_exit_failures(self) -> None:
        self.check_status_interruption("close", output=True, cleanup=True)

    def test_interrupted_status_with_live_relay_retains_custody(self) -> None:
        self.check_status_interruption("read", held=True)

    def test_interrupted_status_timed_read_can_finish_original_witness(self) -> None:
        """A read deadline preserves the consumed prefix and the original native refusal."""
        attempt: PrestartAccessAttempt
        attempt, _, _ = self.prepare("timed", native_exit=3)
        owner: session.OwnedDeploymentProcess = attempt.start(self.run, self.work, self.retire)
        attempt.request_retirement(self.retire)
        self.assertEqual(owner.stdout.read(1), b"")
        owner.stdout.close()
        prefix: list[bytes] = []

        def read(fd: int, length: int, deadline: float) -> bytes:
            self.assertEqual(deadline, self.work)
            if prefix:
                raise TimeoutError("read cutoff")
            self.assertGreater(length, 1)
            prefix.append(session._read(fd, 1, deadline))
            return prefix[0]

        with patch("prestart_access_process._read", read):
            with self.assertRaisesRegex(TimeoutError, "read cutoff"):
                owner.wait_retired(self.work)
        self.assertEqual(prefix, [b"n"])
        with self.assertRaisesRegex(ReceiptRefused, "not settled"):
            attempt.private_diagnostic()
        attempt.wait_retired(self.retire)
        self.assertIsNone(attempt.private_diagnostic())
        with self.assertRaisesRegex(ReceiptRefused, "watchdog refused operation"):
            owner.wait_retired(self.work)

    def test_oversized_status_refuses_capture_and_reaps_original_relay(self) -> None:
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        access, _, _ = self.prepare("oversized", command="A", response=self.full.access, fault="extra-record")
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with self.assertRaisesRegex(ReceiptRefused, "^oversized native access settlement$"):
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")
        process: Popen[bytes] | None = access._process
        assert process is not None
        # Do not poll or wait here. Observe the exit already collected by the
        # supervisor, before the test custodian can reap the original relay.
        self.assertEqual(process.returncode, 0)

    def test_oversized_status_preserves_refusal_when_original_relay_exceeds_retirement(self) -> None:
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        access, _, _ = self.prepare("late-status", command="A", response=self.full.access, fault="extra-record")
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        original_wait: Callable[[Popen[bytes], float | None], int] = Popen.wait
        budgets: list[tuple[float, float]] = []
        waits: list[float] = []

        def remaining(deadline: float) -> float:
            budget: float = _remaining(deadline)
            budgets.append((deadline, budget))
            return budget

        def wait(process: Popen[bytes], timeout: float | None = None) -> int:
            if process is access._process:
                deadline: float
                budget: float
                deadline, budget = budgets[-1]
                self.assertEqual(budget, timeout)
                waits.append(deadline)
                raise TimeoutExpired(process.args, timeout)
            return original_wait(process, timeout)

        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with (patch.object(Popen, "wait", wait), patch("prestart_access_process._remaining", remaining),
                  self.assertRaises(ExceptionGroup) as refused):
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")
        primary: BaseException
        retirement: BaseException
        primary, retirement = refused.exception.exceptions
        self.assertIsInstance(primary, ReceiptRefused)
        self.assertEqual(str(primary), "oversized native access settlement")
        self.assertIsInstance(retirement, TimeoutExpired)
        self.assertNotIn(str(self.root), str(retirement))
        self.assertNotIn("S-1-5-21-", "".join(format_exception(refused.exception)))
        self.assertEqual(waits, [self.retire])
        process: Popen[bytes] | None = access._process
        assert process is not None and process.stderr is not None
        self.assertIsNone(process.returncode)
        self.assertFalse(process.stderr.closed)

    def test_oversized_status_and_distinct_cleanup_refusal_each_report_once(self) -> None:
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        access, _, _ = self.prepare("oversized", command="A", response=self.full.access, fault="extra-record")
        ordinary, _, _ = self.prepare("refused", probe=PrestartProbe.STANDARD, parent_exit=1)
        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with self.assertRaises(ExceptionGroup) as refused:
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")
        primary: BaseException
        retirement: BaseException
        primary, retirement = refused.exception.exceptions
        self.assertIsInstance(primary, ReceiptRefused)
        self.assertEqual(str(primary), "oversized native access settlement")
        self.assertIsInstance(retirement, ReceiptRefused)
        self.assertEqual(str(retirement), "native access parent refused settlement")
        process: Popen[bytes] | None = access._process
        other: Popen[bytes] | None = ordinary._process
        assert process is not None and other is not None
        self.assertEqual((process.returncode, other.returncode), (0, 1))

    def test_oversized_status_first_seen_during_cleanup_is_reported(self) -> None:
        response: bytes = self.full.deployment.reply("refused", code="actor-close", cleanup=[])
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        access, _, _ = self.prepare("refused", command="A", response=response, fault="extra-record")
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with self.assertRaises(ExceptionGroup) as refused:
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")
        primary: BaseException
        retirement: BaseException
        primary, retirement = refused.exception.exceptions
        self.assertIsInstance(primary, ReceiptRefused)
        self.assertEqual(str(primary), "native access refused actor-close")
        self.assertIsInstance(retirement, ReceiptRefused)
        self.assertEqual(str(retirement), "oversized native access settlement")
        process: Popen[bytes] | None = access._process
        assert process is not None
        self.assertEqual(process.returncode, 0)

    def test_cleanup_status_overflow_survives_an_independent_relay_exit_failure(self) -> None:
        response: bytes = self.full.deployment.reply("refused", code="actor-close", cleanup=[])
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        access, _, _ = self.prepare("refused", command="A", response=response, fault="extra-record", parent_exit=1)
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with self.assertRaises(ExceptionGroup) as refused:
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")
        primary: BaseException
        retirement: BaseException
        primary, retirement = refused.exception.exceptions
        self.assertEqual(str(primary), "native access refused actor-close")
        self.assertIsInstance(retirement, ExceptionGroup)
        assert isinstance(retirement, ExceptionGroup)
        self.assertEqual(tuple(map(str, retirement.exceptions)), (
            "oversized native access settlement", "native access parent refused settlement",
        ))
        process: Popen[bytes] | None = access._process
        assert process is not None
        self.assertEqual(process.returncode, 1)

    def test_exhausted_output_drain_refuses_observation_and_reaps_original_relay(self) -> None:
        response: bytes = bytes(4) + bytes(session.MAX_FRAME + 5)
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        access, _, _ = self.prepare("excess-wire", command="A", response=response)
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with self.assertRaises(ExceptionGroup) as refused:
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")
        self.assertEqual(tuple(map(str, refused.exception.exceptions)), (
            "invalid deployment frame length", "excess native access output during retirement",
        ))
        process: Popen[bytes] | None = access._process
        assert process is not None and process.stdout is not None and process.stderr is not None
        self.assertEqual(process.returncode, 0)
        self.assertTrue(process.stdout.closed and process.stderr.closed)

    def test_exhausted_output_drain_retains_unconfirmed_original_relay(self) -> None:
        response: bytes = bytes(4) + bytes(session.MAX_FRAME + 5)
        access: PrestartAccessAttempt
        ordinary: PrestartAccessAttempt
        access, _, _ = self.prepare("excess-wire", command="A", response=response)
        ordinary, _, _ = self.prepare("unused", probe=PrestartProbe.STANDARD)
        original_wait: Callable[[Popen[bytes], float | None], int] = Popen.wait
        deadlines: list[float] = []
        waits: list[float] = []

        def remaining(deadline: float) -> float:
            deadlines.append(deadline)
            return _remaining(deadline)

        def wait(process: Popen[bytes], timeout: float | None = None) -> int:
            if process is access._process:
                waits.append(deadlines[-1])
                raise TimeoutExpired(process.args, timeout)
            return original_wait(process, timeout)

        with fixtures.ScriptedProcess(self.full.script[:6], self.full.deployment.retired) as window:
            deployment: fixtures.ScriptedOwnerAttempt[Run] = fixtures.ScriptedOwnerAttempt("deployment", [], window)
            with (patch.object(Popen, "wait", wait), patch("prestart_access_process._remaining", remaining),
                  self.assertRaises(ExceptionGroup) as refused):
                session.launch_prestart_session(self.run, access, ordinary, deployment, self.work, self.retire,
                                                captures=session.PrestartCaptures())
            self.full.deployment.assert_requests(window, b"SCICOA")
        primary: BaseException
        retirement: BaseException
        primary, retirement = refused.exception.exceptions
        self.assertEqual(str(primary), "invalid deployment frame length")
        self.assertIsInstance(retirement, ExceptionGroup)
        assert isinstance(retirement, ExceptionGroup)
        drain: BaseException
        reap: BaseException
        drain, reap = retirement.exceptions
        self.assertEqual(str(drain), "excess native access output during retirement")
        self.assertIsInstance(reap, TimeoutExpired)
        self.assertEqual(waits, [self.retire])
        process: Popen[bytes] | None = access._process
        assert process is not None and process.stdout is not None and process.stderr is not None
        self.assertIsNone(process.returncode)
        self.assertFalse(process.stdout.closed or process.stderr.closed)

    def test_rollback_closes_original_pipes_after_late_launch_return(self) -> None:
        attempt, _, _ = self.prepare("late")
        now: float = time.monotonic()
        with patch("prestart_access_process._remaining", side_effect=[1.0, TimeoutError("injected late launch")]):
            with self.assertRaisesRegex(TimeoutError, "late launch"):
                attempt.start(self.run, now + 1.0, now + 3.0)
        with self.assertRaisesRegex(ReceiptRefused, "changed native access retirement cutoff"):
            attempt.request_retirement(now + 4.0)
        attempt.request_retirement(now + 3.0)
        attempt.wait_retired(now + 3.0)

    def test_fixed_drive_translation(self) -> None:
        self.assertEqual(_windows_path(Path("/mnt/c/Owned Space/input.exe")), "C:\\Owned Space\\input.exe")
        bad: str
        for bad in ("/mnt/wsl/temp", "/mnt/c/../x", "/mnt/c/x:stream", "/mnt/c/trailing.", "/tmp/a"):
            with self.subTest(path=bad), self.assertRaisesRegex(ReceiptRefused, "local Windows staging path"):
                _windows_path(Path(bad))

    def test_host_clipping_preserves_positive_cooperative_and_recovery_allowances(self) -> None:
        self.assertEqual(_limited_budgets((8, 20), 0.0, 0.002, 0.006, minimum_grace_ms=4), (2, 6))
        self.assertEqual(_limited_budgets((8, 20), 0.0, 0.002, 0.003), (2, 3))
        with self.assertRaisesRegex(ReceiptRefused, "insufficient pre-start access launch allowance"):
            _limited_budgets((8, 20), 0.0, 0.002, 0.005, minimum_grace_ms=4)


if __name__ == "__main__":
    unittest.main()
