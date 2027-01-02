"""Private service-edge controls. No user bus, compiler, live grant or product."""
import os
from pathlib import Path
import subprocess
from unittest.mock import patch

if __package__:
    from . import test_engine_checkpoint as fixtures
else:
    import test_engine_checkpoint as fixtures

owner = fixtures.module("supervise-engine-checkpoint")
gate = owner.admission()
TOKEN = "d" * 16
INVOCATION = "c" * 32
GROUP = f"/user.slice/test/nv-ke-{TOKEN}.service"
GRANT = f"NV1 2 0 870 {fixtures.PIN}"


class SupervisionTests(fixtures.PrivateCase):
    def setUp(self):
        super().setUp()
        self.packet = self.root / "live-supervisor"
        self.root = self.root / "live"
        self.root.mkdir(mode=0o700)
        self.budget = self.root / "budget"
        self.record(self.budget, GRANT + "\n")
        self.enterContext(patch.object(owner, "live_path", return_value=self.root))
        self.enterContext(patch.object(gate, "_live", return_value=self.root))
        self.enterContext(patch.object(owner, "environment", return_value={"PATH": "/usr/bin:/bin"}))

    def test_missing_cli_charges_startup_even_after_helper_restoration(self):
        fresh = fixtures.module("supervise-engine-checkpoint")
        with patch.object(fresh, "live_path", return_value=self.root), patch.object(subprocess, "run") as start:
            with patch.object(fresh, "CLI", self.root / "missing.py"):
                with self.assertRaises(FileNotFoundError) as caught:
                    fresh.supervise("run")
                self.assertEqual(Path(caught.exception.filename), fresh.CLI)
            self.assertTrue(self.packet.is_dir())
            for _ in range(2):
                with self.assertRaises(FileExistsError):
                    fresh.supervise("run")
            start.assert_not_called()

    def test_failed_start_is_charged_before_launch_and_cannot_retry(self):
        with patch.object(subprocess, "run", side_effect=OSError) as start:
            with self.assertRaises(OSError):
                owner.supervise("run")
            for _ in range(2):
                with self.assertRaises(FileExistsError):
                    owner.supervise("run")
            start.assert_called_once()
        self.assertTrue((self.packet / "reservation").read_text().endswith(" " + GRANT + "\n"))
        self.assertEqual(list(self.root.iterdir()), [self.budget])

    def test_wrong_grants_cannot_launch(self):
        with patch.object(subprocess, "run") as start:
            for fields in ("2 0 870 -", "2 1 870", "2 0 869", "2 0 871", "1 0 870", "3 0 870"):
                self.record(self.budget, f"NV1 {fields}\n" if fields.endswith("-")
                            else f"NV1 {fields} {fixtures.PIN}\n")
                with self.assertRaises(gate.Refused):
                    owner.supervise("run")
            start.assert_not_called()
        self.assertFalse(self.packet.exists())

    def test_zero_client_exit_without_retirement_is_incomplete(self):
        def lost(*args, **kwargs):
            self.record(self.packet / "unit.invocation", INVOCATION + "\n")
            self.record(self.packet / "entered", INVOCATION + "\n")
            self.record(self.packet / "unit.cgroup", GROUP + "\n")
        with patch.object(owner.secrets, "token_hex", return_value=TOKEN), patch.object(subprocess, "run", lost):
            with self.assertRaises(FileNotFoundError) as caught:
                owner.supervise("run")
        self.assertEqual(Path(caught.exception.filename), self.packet / "unit.retired")
        self.assertFalse((self.packet / "result").exists())

    def simulate_retirement(self, seconds: float, edge: str) -> None:
        """Exercise the supervisor and real ledger, controlling only the OS edges and elapsed time."""
        self.calls = []
        clock = self.enterContext(patch.object(owner, "time"))
        clock.monotonic.return_value = 1000.0
        self.enterContext(patch.object(owner.secrets, "token_hex", return_value=TOKEN))
        self.enterContext(patch.object(owner.runpy, "run_path", return_value={
            "verify": lambda *args: fixtures.BudgetTests.verify(self, *args),
        }))
        ledger = owner.check_ledger
        record = owner.record

        def advance(stage: str) -> None:
            if edge == stage:
                clock.monotonic.return_value = 1000.0 + seconds

        def reconcile(grant: str, count: int) -> None:
            ledger(grant, count)
            advance("setup" if count == 0 else "ledger")

        def publish(packet: Path, name: str, value: str) -> None:
            record(packet, name, value)
            if name == "result":
                advance("publication")

        def retired(*args, **kwargs) -> None:
            for phase in ("preflight", "run"):
                self.assertEqual(gate.checkpoint(self.root, phase), 0)
            for name in ("unit.invocation", "entered", "confirmed-run"):
                self.record(self.packet / name, INVOCATION + "\n")
            self.record(self.packet / "unit.cgroup", GROUP + "\n")
            self.record(self.packet / "unit.retired",
                        f"/sys/fs/cgroup{GROUP} absent; invocation {INVOCATION}\n")
            advance("owner")

        self.enterContext(patch.object(owner, "check_ledger", reconcile))
        self.enterContext(patch.object(owner, "record", publish))
        self.launch = self.enterContext(patch.object(subprocess, "run", side_effect=retired))
        owner.supervise("run")

    def test_timely_retirement_includes_both_actual_charges(self):
        self.simulate_retirement(969.999, "owner")
        self.assertEqual(self.calls, ["preflight", "run"])
        self.assertEqual((self.packet / "result").read_text(), f"run retired {INVOCATION}\n")
        argv = self.launch.call_args.args[0]
        self.assertEqual(argv[:4], ["/usr/bin/timeout", "--foreground", "--kill-after=35s", "930.000000s"])
        self.assertEqual(self.launch.call_args.kwargs["timeout"], 970)

    def test_startup_spends_the_same_time_as_the_owner(self):
        self.simulate_retirement(17, "setup")
        self.assertEqual(self.launch.call_args.args[0][3], "913.000000s")
        self.assertEqual(self.launch.call_args.kwargs["timeout"], 953)

    def late(self, seconds: float, edge: str) -> None:
        """No late completion marker and no restart, even with a complete worker ledger."""
        with self.assertRaises(gate.Refused):
            self.simulate_retirement(seconds, edge)
        self.assertTrue((self.packet / "reservation").is_file())
        self.assertFalse((self.packet / "result").exists())
        self.assertEqual(self.calls, [] if edge == "setup" else ["preflight", "run"])
        with self.assertRaises(FileExistsError):
            owner.supervise("run")
        self.assertEqual(self.launch.call_count, 0 if edge == "setup" else 1)

    def test_owner_cannot_complete_after_total_deadline(self):
        self.late(971, "owner")

    def test_setup_cannot_start_owner_after_total_deadline(self):
        self.late(970, "setup")

    def test_setup_must_leave_service_and_retirement_time(self):
        self.late(40.001, "setup")

    def test_ledger_readback_cannot_complete_at_total_deadline(self):
        self.late(970, "ledger")

    def test_late_publication_is_not_completion(self):
        self.late(970, "publication")

    def service(self):
        """Substitute only the OS observation and inner workloads, keeping the real ledger."""
        owner.reserve("run", TOKEN)
        self.record(self.packet / "unit.ready", f"{INVOCATION} {GROUP} {os.getpid()} 890\n")
        self.enterContext(patch.dict(os.environ, {"INVOCATION_ID": INVOCATION}))
        read_text = Path.read_text
        def read(path, *args, **kwargs):
            return "0::" + GROUP + "\n" if path == Path("/proc/self/cgroup") else read_text(path, *args, **kwargs)
        self.enterContext(patch.object(Path, "read_text", read))
        self.calls = []
        self.enterContext(patch.object(owner.runpy, "run_path", return_value={
            "_supervised": lambda: None,
            "verify": lambda *args: fixtures.BudgetTests.verify(self, *args),
        }))

    def test_exact_pair_requires_reconciled_outputs_at_each_step(self):
        self.service()

        def dispatch(argv, **kwargs):
            expected = ("preflight", "run")[len(self.calls)]
            self.assertEqual(argv, ["/usr/bin/python3.12", "-IB", str(owner.CLI), expected])
            self.assertTrue(kwargs["check"])
            self.assertEqual(gate.checkpoint(self.root, expected), 0)

        def confirm_after_preflight(_delay):
            self.assertEqual(self.calls, ["preflight"])
            self.assertEqual((self.packet / "request-run").read_text(), INVOCATION + "\n")
            self.record(self.packet / "run.ready", f"{INVOCATION} {GROUP} {os.getpid()} 890\n")

        with patch.object(subprocess, "run", dispatch), patch.object(owner.time, "sleep", confirm_after_preflight):
            owner.enter(self.packet, "run", TOKEN)
        self.assertEqual(self.calls, ["preflight", "run"])
        owner.check_ledger(GRANT, 2)
        self.record(self.root / "attempt-02/test.json", "[]\n")
        with self.assertRaisesRegex(gate.Refused, "changed evidence"):
            owner.check_ledger(GRANT, 2)

    def test_supervisor_loss_after_real_preflight_receipt_blocks_run(self):
        self.service()

        def lose_owner(argv, **kwargs):
            self.assertEqual(argv[-1], "preflight")
            self.assertEqual(gate.checkpoint(self.root, "preflight"), 0)
            self.record(self.packet / "unit.guard-failure", "stop_result=125\n")

        with patch.object(subprocess, "run", side_effect=lose_owner) as launch:
            with self.assertRaises(gate.Refused):
                owner.enter(self.packet, "run", TOKEN)
            launch.assert_called_once()
        owner.check_ledger(GRANT, 1)
        self.assertTrue((self.packet / "request-run").exists())
        self.assertFalse((self.packet / "confirmed-run").exists())
        self.assertFalse((self.root / "reserved-02").exists())

    def test_readable_failure_does_not_advance_to_run(self):
        self.service()

        def failed(*args, **kwargs):
            owner.runpy.run_path.return_value["verify"] = lambda *args: "e" * 64
            self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
            self.assertEqual(gate.checkpoint(self.root, "status"), 0)

        with patch.object(subprocess, "run", side_effect=failed) as launch:
            with self.assertRaises(gate.Refused):
                owner.enter(self.packet, "run", TOKEN)
            launch.assert_called_once()
        self.assertFalse((self.root / "reserved-02").exists())
        self.assertFalse((self.packet / "result").exists())

    def test_other_service_cannot_consume_confirmation(self):
        self.service()
        os.environ["INVOCATION_ID"] = "e" * 32
        with patch.object(subprocess, "run") as launch:
            with self.assertRaises(gate.Refused):
                owner.enter(self.packet, "run", TOKEN)
            launch.assert_not_called()
        self.assertFalse((self.packet / "entered").exists())

    def test_release_requires_current_owner_and_effective_limits(self):
        """Observe the actual shell's readiness and stop decisions with an inert OS edge."""
        control = r'''
set -eu
source "$1"
packet=$PWD; owned_record=$PWD/unit; budget=890
owned_invocation=first; owned_main=456; owned_group=/original
owned_group_exists(){ return 0; }
owned_show(){ printf '%s\n' LoadState=loaded ActiveState=active SubState=running \
  "InvocationID=$observed_id" "ControlGroup=$group" "MainPID=$pid"; }
owned_stop(){ touch stopped; }
printf '%s\n' 'RuntimeMaxUSec=14min 50s' InvocationID=first >unit.budget
echo checked >expected-effective
echo checked >unit.effective
observed_id=first; group=/original; pid=456
owned_confirm; test -s unit.ready; rm unit.ready
owned_stop_if_current last; test -f stopped; rm stopped
for change in invocation pid group; do
 observed_id=first; group=/original; pid=456
 case "$change" in
 invocation) observed_id=other ;; pid) pid=457 ;; group) group=/next ;;
 esac
 if owned_confirm || owned_stop_if_current last; then exit 2; fi
 test -s unit.effective-owner; test ! -e unit.ready; test ! -e stopped
done
group=/original
echo wrong >unit.effective
if owned_confirm; then exit 3; fi
echo checked >unit.effective
printf '%s\n' 'RuntimeMaxUSec=14min 49s' InvocationID=first >unit.budget
if owned_confirm; then exit 4; fi
test ! -e unit.ready
'''
        result = subprocess.run(["/usr/bin/bash", "--noprofile", "--norc", "-c", control, "test", str(owner.OWNER)],
                                cwd=self.root, timeout=5, capture_output=True)
        self.assertEqual(result.returncode, 0, (result.stdout, result.stderr))
