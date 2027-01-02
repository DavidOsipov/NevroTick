"""Offline controls for the local KE checkpoint. Never execute Git, Cargo or a product test."""
from __future__ import annotations

import contextlib
import fcntl
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

if __package__:
    from .test_prepare_product import admission_archive, sha
else:
    from test_prepare_product import admission_archive, sha


ROOT = Path(__file__).resolve().parents[2]
PIN = "b" * 64


def module(name):
    """Load the checked-in CLI without changing its main branch or invoking the worker."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "scripts" / f"{name}.py")
    target = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(target)
    return target


gate = module("verify-engine-checkpoint")
worker = module("engine_checkpoint")


class PrivateCase(unittest.TestCase):
    """A private throwaway directory per test. No access to a live allowance."""

    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name).resolve()

    def record(self, path, content):
        path.write_text(content)
        path.chmod(0o600)


class BudgetTests(PrivateCase):
    def setUp(self):
        super().setUp()
        self.budget = self.root / "budget"
        self.grant = f"NV1 2 0 870 {PIN}\n"
        self.record(self.budget, self.grant)
        self.calls = []
        self.enterContext(patch.object(gate, "_live", return_value=self.root))
        self.load = self.enterContext(patch.object(gate.runpy, "run_path", return_value={"verify": self.verify}))
        self.enterContext(contextlib.redirect_stdout(io.StringIO()))
        self.enterContext(contextlib.redirect_stderr(io.StringIO()))

    def verify(self, slot, action, expected, deadline, current, capture):
        self.assertTrue(current())
        reservation = self.root / slot.name.replace("attempt-", "reserved-")
        self.assertEqual(reservation.read_text(), f"{action} {self.budget.read_text()}")
        for label in ("candidate", "launch", "boundary-control", "limits", "reader-list"):
            capture(slot / f"{label}.json")({})
        if action == "run":
            for label in ("format", "clippy", "list", "test", *(f"reader-{n}" for n in range(1, 8))):
                capture(slot / f"{label}.json")({})
        self.calls.append(action)
        return PIN

    def test_success_once_and_no_terminal_replay(self):
        with self.assertRaises(gate.Refused):
            gate.checkpoint(self.root, "run")
        for step in ("preflight", "status", "run"):
            self.assertEqual(gate.checkpoint(self.root, step), 0)
        for step in ("run", "preflight"):
            with self.assertRaises(gate.Refused):
                gate.checkpoint(self.root, step)
        self.assertEqual(self.calls, ["preflight", "run"])
        self.assertEqual(self.load.call_count, 2)
        self.assertEqual(gate._balance(self.root, self.grant.strip())[0], (0, 0, 0, "complete"))
        self.record(self.root / "attempt-02/test.json", "[]\n")
        with self.assertRaisesRegex(gate.Refused, "changed evidence"):
            gate.checkpoint(self.root, "status")

    def test_incomplete_or_substituted_preflight_cannot_fund_a_run(self):
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 0)
        slot = self.root / "attempt-01"
        for label in ("candidate", "launch", "boundary-control", "limits", "reader-list"):
            with self.subTest(label=label):
                artifact = slot / f"{label}.json"
                self.record(artifact, "[]\n")
                with self.assertRaisesRegex(gate.Refused, "changed evidence"):
                    gate.checkpoint(self.root, "run")
                artifact.unlink()
                with self.assertRaises(FileNotFoundError):
                    gate.checkpoint(self.root, "run")
                self.record(artifact, "{}\n")
        self.assertEqual(self.calls, ["preflight"])
        self.assertEqual(gate.checkpoint(self.root, "run"), 0)

    def test_reader_results_required_and_sealed_independently_of_listing(self):
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 0)
        self.assertFalse((self.root / "attempt-01/reader-1.json").exists())
        self.assertEqual(gate.checkpoint(self.root, "run"), 0)
        for n in range(1, 8):
            with self.subTest(group=n):
                path = self.root / f"attempt-02/reader-{n}.json"
                self.record(path, "[]\n")
                with self.assertRaisesRegex(gate.Refused, "changed evidence"):
                    gate.checkpoint(self.root, "status")
                path.unlink()
                with self.assertRaises(FileNotFoundError):
                    gate.checkpoint(self.root, "status")
                self.record(path, "{}\n")
        self.assertEqual(gate.checkpoint(self.root, "status"), 0)
        self.assertEqual(self.calls, ["preflight", "run"])

    def test_deleting_an_attempt_does_not_restore_spending_authority(self):
        self.load.side_effect = ImportError
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        shutil.rmtree(self.root / "attempt-01")
        with self.assertRaisesRegex(gate.Refused, "missing reservation or attempt"):
            gate.checkpoint(self.root, "preflight")
        self.load.assert_called_once()

    def test_setup_failure_debited_before_helper_import(self):
        def broken_import(_):
            self.assertTrue((self.root / "reserved-01").is_file())
            raise SyntaxError
        self.load.side_effect = broken_import
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        with self.assertRaisesRegex(gate.Refused, "exhausted"):
            gate.checkpoint(self.root, "preflight")
        self.record(self.budget, self.grant.replace("2 0", "2 1"))
        with self.assertRaisesRegex(gate.Refused, "original budget changed"):
            gate.checkpoint(self.root, "preflight")
        self.load.assert_called_once()

    def test_one_funded_repair_requires_fresh_preflight(self):
        self.record(self.budget, f"NV1 4 1 1740 {PIN}\n")
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 0)
        self.load.side_effect = OSError
        self.assertEqual(gate.checkpoint(self.root, "run"), 1)
        self.load.side_effect = None
        with self.assertRaises(gate.Refused):
            gate.checkpoint(self.root, "run")
        for step in ("preflight", "run"):
            self.assertEqual(gate.checkpoint(self.root, step), 0)
        self.assertEqual(self.calls, ["preflight", "preflight", "run"])

    def test_failure_logs_required_on_status_and_before_a_funded_retry(self):
        self.record(self.budget, f"NV1 2 1 240 {PIN}\n")

        def interrupted(*args):
            self.verify(*args)
            raise OSError("private raw value")

        self.load.return_value = {"verify": interrupted}
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        self.assertEqual(gate.checkpoint(self.root, "status"), 0)
        slot = self.root / "attempt-01"
        self.load.return_value = {"verify": self.verify}
        for name in ("limits.json", "failure"):
            file = slot / name
            original = file.read_text()
            self.assertNotIn("private raw value", original)
            for replacement in (None, "changed\n"):
                if replacement is None:
                    file.unlink()
                else:
                    self.record(file, replacement)
                for action in ("status", "preflight"):
                    with self.assertRaises((OSError, gate.Refused)):
                        gate.checkpoint(self.root, action)
                self.assertFalse((self.root / "reserved-02").exists())
                self.record(file, original)
        for extra in ("extra.json", "test.json"):
            self.record(slot / extra, "{}\n")
            with self.assertRaises(gate.Refused):
                gate.checkpoint(self.root, "preflight")
            (slot / extra).unlink()
        result = (slot / "result").read_text()
        self.record(slot / "result", "failed\n")
        with self.assertRaises(gate.Refused):
            gate.checkpoint(self.root, "preflight")
        self.record(slot / "result", result)
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 0)
        self.assertEqual(self.calls, ["preflight", "preflight"])

    def test_lost_output_before_sealing_cannot_become_a_funded_failure(self):
        self.record(self.budget, f"NV1 2 1 240 {PIN}\n")

        def lose(*args):
            value = self.verify(*args)
            (args[0] / "reader-list.json").unlink()
            return value

        self.load.return_value = {"verify": lose}
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        self.assertFalse((self.root / "attempt-01/result").exists())
        with self.assertRaisesRegex(gate.Refused, "reconciliation"):
            gate.checkpoint(self.root, "preflight")
        self.load.assert_called_once()

    def test_reaped_command_without_its_original_write_stays_unresolved(self):
        self.record(self.budget, f"NV1 2 1 240 {PIN}\n")
        row = {"command": ["inert"], "exit_code": 17, "output": "", "failure": None}
        write = gate._write

        def lost(path, value, descriptor):
            if path.name == "limits.json":
                raise OSError("lost command record")
            write(path, value, descriptor)

        def command(slot, action, expected, deadline, current, capture):
            with worker.workspace(slot) as scratch:
                worker._execute(slot, "limits", ["inert"], scratch, 1, deadline, capture)

        self.load.return_value = {"verify": command}
        with patch.object(worker, "SCRATCH", self.root), patch.object(gate, "_write", lost), patch.object(
                worker.P.ENV, "run", return_value=row) as child:
            self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        child.assert_called_once()
        slot = self.root / "attempt-01"
        self.assertEqual([p.name for p in slot.iterdir()], ["failure"])
        self.assertIn("OSError", (slot / "failure").read_text())
        with self.assertRaisesRegex(gate.Refused, "reconciliation"):
            gate.checkpoint(self.root, "preflight")
        self.assertFalse((self.root / "reserved-02").exists())

    def test_removed_running_marker_does_not_erase_a_command_obligation(self):
        self.record(self.budget, f"NV1 2 1 240 {PIN}\n")
        slot = self.root / "attempt-01"

        def disappear(*args, **kwargs):
            (slot / "running").unlink()
            return {"command": ["inert"], "exit_code": 17, "output": "", "failure": None}

        def command(directory, action, expected, deadline, current, capture):
            with worker.workspace(directory) as scratch:
                worker._execute(directory, "limits", ["inert"], scratch, 1, deadline, capture)

        self.load.return_value = {"verify": command}
        with patch.object(worker, "SCRATCH", self.root), patch.object(worker.P.ENV, "run", disappear):
            self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        self.assertIn("FileNotFoundError", (slot / "failure").read_text())
        self.assertFalse((slot / "result").exists())
        with self.assertRaisesRegex(gate.Refused, "reconciliation"):
            gate.checkpoint(self.root, "preflight")
        self.load.assert_called_once()

    def test_lost_marker_cannot_retire_a_command_with_a_structured_failure(self):
        self.record(self.budget, f"NV1 2 1 240 {PIN}\n")
        slot = self.root / "attempt-01"
        row = {"command": ["inert"], "exit_code": 0, "output": "",
               "failure": "descendant processes outlived command"}

        def disappear(*args, **kwargs):
            (slot / "running").unlink()
            return row

        def command(directory, action, expected, deadline, current, capture):
            with worker.workspace(directory) as scratch:
                worker._execute(directory, "limits", ["inert"], scratch, 1, deadline, capture)

        self.load.return_value = {"verify": command, "UnconfirmedRetirement": worker.UnconfirmedRetirement}
        storage = Path(self.enterContext(tempfile.TemporaryDirectory()))
        with patch.object(worker, "SCRATCH", storage), patch.object(worker.P.ENV, "run", disappear):
            self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        self.assertFalse((slot / "running").exists())
        self.assertEqual(json.loads((slot / "limits.json").read_bytes()), row)
        self.assertEqual(len(list(storage.glob("nevrotick-ke.*"))), 1)
        self.assertTrue((slot / "active").is_file())
        self.assertFalse((slot / "result").exists())
        with self.assertRaisesRegex(gate.Refused, "resources"):
            gate.checkpoint(self.root, "preflight")
        self.assertFalse((self.root / "reserved-02").exists())
        self.load.assert_called_once()

    def test_diagnostic_must_match_before_first_seal(self):
        self.record(self.budget, f"NV1 2 1 240 {PIN}\n")
        self.load.side_effect = ImportError
        write = gate._write

        def replace(path, value, descriptor):
            write(path, value, descriptor)
            if path.name == "failure":
                self.record(path, "\n")

        with patch.object(gate, "_write", replace), self.assertRaisesRegex(gate.Refused, "changed output"):
            gate.checkpoint(self.root, "preflight")
        self.assertFalse((self.root / "attempt-01/result").exists())
        with self.assertRaisesRegex(gate.Refused, "reconciliation"):
            gate.checkpoint(self.root, "preflight")
        self.load.assert_called_once()

    def test_partial_failure_binds_names_even_for_identical_bytes(self):
        self.record(self.budget, f"NV1 2 1 240 {PIN}\n")

        def early(slot, action, expected, deadline, current, capture):
            capture(slot / "candidate.json")({})
            raise RuntimeError

        self.load.return_value = {"verify": early}
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        slot = self.root / "attempt-01"
        (slot / "candidate.json").rename(slot / "launch.json")
        with self.assertRaisesRegex(gate.Refused, "changed evidence"):
            gate.checkpoint(self.root, "preflight")
        self.load.assert_called_once()
        self.assertFalse((self.root / "reserved-02").exists())

    def test_limits_fail_independently_at_one_below(self):
        for units, repairs, seconds in ((0, 1, 120), (1, 0, 120), (1, 1, 119)):
            with self.subTest(units=units, repairs=repairs, seconds=seconds), self.assertRaises(gate.Refused):
                gate._debit(gate.Balance(units, repairs, seconds, "failed"), "preflight", PIN)
        self.assertEqual(gate._debit(gate.Balance(1, 1, 120, "failed"), "preflight", PIN)[:3], (0, 0, 0))

    def test_incomplete_retirement_blocks_even_with_repair_capacity(self):
        self.record(self.budget, f"NV1 2 1 240 {PIN}\n")

        def lost_retirement(slot, *_):
            with worker.workspace(slot) as scratch:
                worker._execute(slot, "limits", ["inert"], scratch, 1, 1.0)

        self.load.return_value = {"verify": lost_retirement}
        scratch = Path(self.enterContext(tempfile.TemporaryDirectory()))
        with patch.object(worker, "SCRATCH", scratch), patch.object(
                worker.P.ENV, "run", side_effect=worker.P.ENV.Incomplete("child reap failed")):
            self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        slot = self.root / "attempt-01"
        self.assertEqual(len(list(scratch.glob("nevrotick-ke.*"))), 1)
        self.assertFalse((slot / "result").exists())
        self.assertEqual((slot / "running").read_text(), "limits\n")
        for marker in ("active", "running"):
            with self.assertRaisesRegex(gate.Refused, "resources"):
                gate.checkpoint(self.root, "preflight")
            (slot / marker).unlink()
        with self.assertRaisesRegex(gate.Refused, "reconciliation"):
            gate.checkpoint(self.root, "preflight")
        self.load.assert_called_once()

    def test_worker_result_must_match_the_approved_candidate(self):
        self.load.return_value = {"verify": lambda *_: "c" * 64}
        self.assertEqual(gate.checkpoint(self.root, "preflight"), 1)
        with self.assertRaises(gate.Refused):
            gate.checkpoint(self.root, "run")
        self.load.assert_called_once()

    def test_no_parallel_owner_or_external_run(self):
        fd = os.open(self.root, os.O_RDONLY | os.O_DIRECTORY)
        self.addCleanup(os.close, fd)
        fcntl.flock(fd, fcntl.LOCK_EX)
        with self.assertRaises(BlockingIOError):
            gate.checkpoint(self.root, "preflight")
        with self.assertRaises(gate.Refused):
            gate.checkpoint(self.root / "other", "run")
        self.load.assert_not_called()
        self.assertEqual(list(self.root.iterdir()), [self.budget])

    def test_record_refusal_before_worker(self):
        for value in ("NV1 02 1 240 -\n", "NV1 2 1 240 -", "NV1 1 0 120 -\nextra\n", "z" * 513 + "\n"):
            self.record(self.budget, value)
            with self.assertRaises(gate.Refused):
                gate.checkpoint(self.root, "preflight")
        self.record(self.budget, self.grant)
        self.budget.chmod(0o644)
        with self.assertRaises(gate.Refused):
            gate.checkpoint(self.root, "preflight")
        self.load.assert_not_called()

    def test_cli_restart_preserves_a_failed_setup_without_running_any_product(self):
        self.record(self.budget, "NV1 1 0 120 -\n")
        for step, code, message in (("preflight", 1, "incomplete:"), ("preflight", 2, "exhausted"),
                                    ("run", 2, "cannot select"), ("status", 0, "attempts=1")):
            cmd = ["/usr/bin/python3.12", "-IB", gate.__file__, step, "--offline-dir", self.root]
            result = subprocess.run(cmd, capture_output=True, text=True, timeout=12)
            self.assertEqual(result.returncode, code, result)
            self.assertIn(message, result.stderr + result.stdout)
        self.assertRegex((self.root / "attempt-01/result").read_text(), r"^failed [0-9a-f]{64}\n\Z")
        self.assertTrue((self.root / "attempt-01/failure").read_text().startswith("incomplete: "))


class RestorationTests(PrivateCase):
    def test_reaped_failure_retires_but_supervisor_uncertainty_holds_scratch(self):
        with patch.object(worker, "SCRATCH", self.root), patch.object(worker.P.ENV, "run") as launch:
            for label, code, failure in (("ordinary", 17, None), ("unknown", 0, "child reap failed")):
                row = {"command": ["inert"], "exit_code": code, "output": "", "failure": failure}
                launch.return_value = row
                with self.assertRaises(worker.Q.Incomplete), worker.workspace(self.root) as scratch:
                    worker._execute(self.root, label, ["inert"], scratch, 1, 1.0)
                self.assertEqual(json.loads((self.root / f"{label}.json").read_bytes()), row)
                for path in (scratch, self.root / "running", self.root / "active"):
                    self.assertEqual(path.exists(), failure is not None)

    def test_owner_lock_contention_and_replacement(self):
        cache = self.root / "service"
        owner = self.root / worker.COMPILER_OWNER
        snapshot = owner / "original/vendor.tar.zst"
        cache.mkdir()
        owner.mkdir()
        compiler, writer = owner / "current-compiler-serial.lock", cache / "writer.lock"
        for lock in (compiler, writer):
            lock.touch(0o600)
        with patch.object(worker.Q, "CACHE", cache):
            for lock in (compiler, writer):
                with lock.open("r") as other:
                    fcntl.flock(other, fcntl.LOCK_EX)
                    with self.assertRaises(BlockingIOError), worker.locks(snapshot):
                        self.fail("contended lock admitted")
            with self.assertRaises(worker.Q.Incomplete), worker.locks(self.root / "resume-stale/a/vendor.tar.zst"):
                self.fail("alternate compiler owner")
            with worker.locks(snapshot) as confirm:
                confirm()
            with self.assertRaises(worker.Q.Incomplete), worker.locks(snapshot) as confirm:
                compiler.unlink()
                compiler.touch(0o600)
                confirm()
                self.fail("detached lock admitted")

    def test_scratch_retires_on_body_failure_and_preserves_an_unowned_replacement(self):
        with patch.object(worker, "SCRATCH", self.root):
            with self.assertRaises(TimeoutError), worker.workspace(self.root) as scratch:
                (scratch / "payload").touch()
                raise TimeoutError
            self.assertEqual(list(self.root.iterdir()), [])
            with self.assertRaises(worker.Q.Incomplete), worker.workspace(self.root) as scratch:
                scratch.rename(self.root / "moved")
                scratch.mkdir()
                (scratch / "unowned").touch()
            self.assertTrue((scratch / "unowned").is_file())
            self.assertTrue((self.root / "active").exists())

    def test_input_inventory_rejects_duplicate_keys_aliases_and_missing_paths(self):
        paths = [self.root / str(i) for i in range(9)]
        for file in paths:
            file.touch()
        inventory = self.root / "inputs.json"
        values = {"snapshot": str(paths[0]), "crates": list(map(str, paths[1:]))}
        inventory.write_text(json.dumps(values))
        self.assertEqual(worker.inputs(inventory), (paths[0], paths[1:]))
        inventory.write_text('{"snapshot":"wrong",' + json.dumps(values)[1:])
        with self.assertRaises(worker.C.Incomplete):
            worker.inputs(inventory)
        for path in (str(paths[1]), str(self.root / "absent"), "relative", str(self.root) + "//0"):
            inventory.write_text(json.dumps({**values, "snapshot": path}))
            with self.assertRaises(worker.Q.Incomplete):
                worker.inputs(inventory)
        inventory.write_text(json.dumps(values))
        paths[0].unlink()
        paths[0].symlink_to(paths[1])
        with self.assertRaises(worker.Q.Incomplete):
            worker.inputs(inventory)

    def test_stream_cap_and_tar_escape_are_refused_before_output(self):
        stream = worker._Expansion(io.BytesIO(b"abcd"))
        stream.remaining = 3
        self.assertEqual(stream.read(3), b"abc")
        with self.assertRaises(worker.Q.Incomplete):
            stream.read(1)
        bad = io.BytesIO()
        with tarfile.open(fileobj=bad, mode="w:") as archive:
            archive.addfile(tarfile.TarInfo("current-vendor/../unowned"))
        bad.seek(0)
        with self.assertRaises(worker.Q.Incomplete):
            worker._base(worker._Expansion(bad), self.root, {".."})
        self.assertEqual(list(self.root.iterdir()), [])

    def test_real_zstd_and_gzip_then_independent_vendor_readback(self):
        package, compressed, files = admission_archive("one", "2.0.1")
        sums = {"package": sha(compressed), "files": {name: sha(body) for name, body in files.items()}}
        files[".cargo-checksum.json"] = json.dumps(sums, sort_keys=True).encode()
        expected = {f"one-2.0.1/{name}": sha(body) for name, body in files.items()}
        snapshot, crate = self.root / "vendor.tar.zst", self.root / "approved.crate"
        blob = subprocess.run(["/usr/bin/zstd", "-qc"], input=bytes(10240), capture_output=True,
                              check=True, timeout=5).stdout
        snapshot.write_bytes(blob)
        crate.write_bytes(compressed)
        with patch.multiple(worker, SNAPSHOT=sha(blob), VENDOR=worker.Q.canonical(expected),
                            ZSTD=sha(Path("/usr/bin/zstd").read_bytes())):
            def restore(name):
                return worker.restore(self.root / name, snapshot, [crate], {"packages": [package]})

            self.assertEqual(restore("ok"), worker.Q.canonical(expected))
            self.assertEqual((self.root / "ok/one-2.0.1/src/lib.rs").read_bytes(), files["src/lib.rs"])
            with patch.object(worker, "VENDOR", "0" * 64), self.assertRaisesRegex(worker.Q.Incomplete, "readback"):
                restore("wrong-map")
            crate.write_bytes(compressed[:-1])
            with self.assertRaisesRegex(worker.Q.Incomplete, "crate"):
                restore("wrong-crate")
            snapshot.write_bytes(blob[:-1])
            with self.assertRaisesRegex(worker.Q.Incomplete, "identity"):
                restore("wrong-base")
            self.assertFalse((self.root / "wrong-base").exists())


class ReaderTests(unittest.TestCase):
    """Observe the real unittest callbacks using inert cases with known outcomes."""

    def test_copy_includes_dependencies_loaded_after_discovery(self):
        """Recheck inputs needed only in case bodies without launching a product or compiler."""
        _, files = worker._source()
        for path in ("scripts/service_diagnostics_analysis.py", "scripts/core-adaptive-contracts.py",
                     "scripts/tests/fixtures/engine-facade-fault-v19.rs.txt", "tasks/s1.1-exchange-vectors.json",
                     "tools/state-guidance/harness/Cargo.toml", "tools/crypto-cng-lifecycle/Cargo.lock",
                     "metadata/pipeline/__main__.py", "policy/time-domain-fuzz.lock"):
            with self.subTest(path=path):
                self.assertEqual(files[path], hashlib.sha256((ROOT / path).read_bytes()).hexdigest())

    def test_readers_cannot_inherit_build_overrides_or_write_the_cargo_home(self):
        """Inspect the effective Bubblewrap options for both command families without dispatch."""
        paths = tuple(Path("/") / name for name in ("compiler", "scratch", "source", "vendor"))
        commands = worker._commands()
        for label in ("reader-list", "reader-6", "reader-7", "test"):
            with self.subTest(label=label):
                args = worker._wrap(*paths, commands[label])
                options = args[:args.index("--")]
                env = {}
                for index, word in enumerate(options):
                    if word == "--setenv":
                        env[options[index + 1]] = options[index + 2]
                    elif word == "--unsetenv":
                        env.pop(options[index + 1], None)
                mount = options[options.index("/scratch") - 1]
                if label == "test":
                    self.assertEqual(mount, "--bind")
                    self.assertEqual(env["CARGO_HOME"], "/work/cargo-home")
                    self.assertEqual(env["CARGO_PROFILE_TEST_DEBUG"], "0")
                    self.assertEqual(env["RUST_TEST_THREADS"], "1")
                else:
                    self.assertEqual(mount, "--ro-bind")
                    self.assertEqual(env["HOME"], "/tmp")
                    self.assertFalse(any(key.startswith("CARGO_") for key in env))
                    self.assertEqual(worker.P.ENV.overridden_names(env), [])

    def test_child_separates_noisy_fixture_messages_from_passes(self):
        """Exercise discovery and execution through the child with one controlled suite."""
        calls = []

        class Noisy(unittest.TestCase):
            def runTest(self):
                calls.append(self.id())
                print("PASSED: windows-pe-controls")
                print("simulated publication failure", file=sys.stderr)

        case = Noisy()
        key = "unit-test_verifye"
        body = json.dumps({key: [case.id()]}, separators=(",", ":"))
        output, errors = io.StringIO(), io.StringIO()
        with (
            patch.object(worker, "GROUPS", {key: "fixture"}),
            patch.object(worker, "READERS", sha(body.encode())),
            patch.object(sys, "path", sys.path.copy()),
            patch.object(unittest.TestLoader, "loadTestsFromName", side_effect=lambda _: unittest.TestSuite([case])),
            contextlib.redirect_stdout(output),
            contextlib.redirect_stderr(errors),
        ):
            worker.reader_child([])
            self.assertEqual(calls, [])
            self.assertEqual(output.getvalue(), body + "\n")
            with self.assertRaises(SystemExit):
                worker.reader_child(["--reader", "unknown"])
            worker.reader_child(["--reader", key])
        self.assertEqual(calls, [case.id()])
        self.assertEqual(output.getvalue(), f"{body}\npassed {body}\n")
        self.assertEqual(errors.getvalue(), "")

    def test_only_completed_successes_count_even_when_unittest_returns_success(self):
        class Sample(unittest.TestCase):
            def good(self):
                """A multiline description
                should not influence the observed identity.
                """
                self.assertTrue(True)

            @unittest.skip("fixture")
            def skipped(self):
                self.fail()

            @unittest.expectedFailure
            def expected(self):
                self.fail()

            def failed(self):
                self.fail()

            def broken(self):
                raise RuntimeError("fixture")

        for method in ("good", "skipped", "expected", "failed", "broken"):
            with self.subTest(method=method):
                case = Sample(method)
                result = worker.ReaderResult()
                unittest.TestSuite([case]).run(result)
                if method == "good":
                    self.assertEqual(result.completed([case.id()]), [case.id()])
                    for wrong in ([], ["other"], [case.id(), case.id()]):
                        with self.assertRaises(ValueError):
                            result.completed(wrong)
                    result.events.pop()
                with self.assertRaisesRegex(ValueError, "incomplete reader"):
                    result.completed([case.id()])

    def test_discovery_is_inert_and_each_group_must_match_the_pinned_owner(self):
        groups = list(worker.GROUPS)
        roster = {key: [f"suite.{n}.case{i}" for i in range(89 if n == 0 else 88)]
                  for n, key in enumerate(groups)}
        listing = json.dumps(roster, sort_keys=True, separators=(",", ":")) + "\n"
        reports = {f"reader-{n}": "passed " + json.dumps({key: roster[key]}, separators=(",", ":")) + "\n"
                   for n, key in enumerate(groups, 1)}
        commands = worker._commands()
        for n, key in enumerate(groups, 1):
            self.assertEqual(commands[f"reader-{n}"], commands["reader-list"] + ["--reader", key])
        called = []

        def execute(label):
            called.append(label)
            return reports[label]

        with patch.object(worker, "READERS", sha(listing[:-1].encode())):
            worker.check_readers(listing, None)
            with self.assertRaisesRegex(worker.Q.Incomplete, "selection"):
                worker.check_readers(listing.replace("case8", "case9"), execute)
            self.assertEqual(called, [])
            worker.check_readers(listing, execute)
            self.assertEqual(called, list(reports))
            good = reports["reader-2"]
            for other in (listing, "", reports["reader-3"], good + good,
                          good.replace("case1", "case0", 1), good.replace("passed", "skipped")):
                reports["reader-2"] = other
                called.clear()
                with self.assertRaisesRegex(worker.Q.Incomplete, "reader execution"):
                    worker.check_readers(listing, execute)
                self.assertEqual(called, ["reader-1", "reader-2"])


class SelectionTests(unittest.TestCase):
    listing = ("    Finished test\n     Running unittests src/lib.rs (/work/target/debug/lib)\n"
               "a::one: test\nb::two: test\n2 tests, 0 benchmarks\n"
               "     Running tests/empty.rs (/work/target/debug/empty)\n0 tests, 0 benchmarks\n")
    execution = ("    Finished test\n     Running unittests src/lib.rs (/work/target/debug/lib)\n"
                 "running 2 tests\ntest b::two ... ok\ntest a::one ... ok\n"
                 "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
                 "     Running tests/empty.rs (/work/target/debug/empty)\nrunning 0 tests\n"
                 "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n")

    def test_every_target_and_each_case_must_complete(self):
        expected = {"src/lib.rs": ["a::one", "b::two"], "tests/empty.rs": []}
        for source, listing in ((self.listing, True), (self.execution, False)):
            self.assertEqual(worker.gnu_cases(source, listing), expected)
            for wrong in (source.replace("a::one", "b::two"), source.replace("tests/empty.rs", "src/lib.rs"),
                          source.replace("Finished", "warning:"), source.rstrip()[:-8], "    Finished test\n"):
                with self.assertRaises(worker.Q.Incomplete):
                    worker.gnu_cases(wrong, listing)
        for before, after in (("0 ignored", "1 ignored"), ("... ok", "... FAILED"), ("running 2", "running 1")):
            with self.assertRaises(worker.Q.Incomplete):
                worker.gnu_cases(self.execution.replace(before, after), False)

    def test_equal_counts_alone_or_lost_empty_target_do_not_match(self):
        cases = {f"tests/{i}.rs": [] for i in range(7)}
        cases["tests/roughtime_verification.rs"] = []
        cases["src/lib.rs"] = [f"case{i}" for i in range(936)]
        cases["src/bin/nevrotick-observe.rs"] = ["adjustment_observation_tests::unconfirmed_send_has_its_own_diagnostic"]
        with patch.object(worker, "GNU", worker.Q.canonical(cases)):
            worker.require_roster(cases)
            cases["src/lib.rs"][0] = "substitution"
            with self.assertRaises(worker.Q.Incomplete):
                worker.require_roster(cases)
            cases["src/lib.rs"][0] = "case0"
            del cases["tests/roughtime_verification.rs"]
            with self.assertRaises(worker.Q.Incomplete):
                worker.require_roster(cases)


class PermissionTests(PrivateCase):
    """Feed the hook's real argv and stdin protocol in a temporary, inert checkout."""

    location = "https://example.invalid/fixture.git"
    change = "refs/heads/local " + "1" * 40 + " refs/heads/main " + "2" * 40 + "\n"

    def setUp(self):
        super().setUp()
        self.permit = self.root / ".git/nevrotick-push-once"
        self.permit.parent.mkdir()
        self.expected = f"NV1 origin {hashlib.sha256(self.location.encode()).hexdigest()}\n{self.change}"

    def invoke(self, change=change, remote="origin", url=location):
        result = subprocess.run([ROOT / "tools/git-guards/pre-push", remote, url], cwd=self.root, input=change,
                                text=True, capture_output=True, timeout=5)
        self.assertNotIn(url, result.stderr)
        self.assertIn(result.returncode, (0, 1), result)
        return result.returncode

    def test_one_exact_permission_and_no_replay(self):
        self.assertEqual(self.invoke(), 1)
        self.record(self.permit, self.expected)
        for change in ("", self.change * 2, self.change.replace("main", "other"), self.change.replace("1", "3"),
                       self.change.replace("2", "4"), self.change.replace("local", "other"), "x" * 4096):
            self.assertEqual(self.invoke(change), 1)
        self.assertEqual(self.invoke(remote="other"), 1)
        self.assertEqual(self.invoke(url=self.location + "x"), 1)
        self.assertEqual(self.permit.read_text(), self.expected)
        self.assertEqual(self.invoke(), 0)
        self.assertFalse(self.permit.exists())
        self.assertEqual(self.invoke(), 1)

    def test_even_matching_malformed_or_aliased_permits_fail(self):
        for change in (self.change.replace("1", "0"), self.change * 2, self.change.replace("heads", "tags")):
            self.record(self.permit, self.expected.replace(self.change, change))
            self.assertEqual(self.invoke(change), 1)
        self.record(self.permit, self.expected)
        with self.permit.open() as stream:
            fcntl.flock(stream, fcntl.LOCK_EX)
            self.assertEqual(self.invoke(), 1)
        self.permit.chmod(0o644)
        self.assertEqual(self.invoke(), 1)
        self.permit.chmod(0o600)
        target = self.root / "other"
        self.permit.rename(target)
        self.permit.symlink_to(target)
        self.assertEqual(self.invoke(), 1)
        self.assertEqual(target.read_text(), self.expected)
