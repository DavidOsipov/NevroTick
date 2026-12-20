"""Exercise attribution independently of the external Engine compiler runs."""
from contextlib import redirect_stdout
import hashlib
import io
import json
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
try:
    import verify_engine_semantics as controls
finally:
    sys.path.pop(0)


def diagnostic(file: str, owner: str, marker: str, delta: int, column: int, *, source: Path = ROOT) -> str:
    """Build a synthetic panic from an independently named observer and reference line."""
    lines: list[str] = (source / controls.DIRECTORY / file).read_text().splitlines()
    owners: list[int] = [index for index, line in enumerate(lines) if line.startswith(owner)]
    if len(owners) != 1:
        raise ValueError("The diagnostic fixture needs a unique owner.")
    start: int = owners[0]
    indent: int = len(owner) - len(owner.lstrip())
    end: int = lines.index(" " * indent + "}", start + 1)
    sites: list[int] = [index for index in range(start + 1, end) if lines[index] == marker]
    if len(sites) != 1 or not start < sites[0] + delta < end:
        raise ValueError("The diagnostic fixture needs a unique reference line in its owner.")
    return f"{file}:{sites[0] + 1 + delta}:{column}"


class SemanticControls(unittest.TestCase):
    """A matching exit, count or arbitrary panic alone cannot establish detection."""

    def test_unique_substitutions_and_required_observers(self) -> None:
        self.assertEqual(set(controls.CHALLENGES), {"timestamp", "generation", "identity", "owner", "lifecycle"})
        self.assertEqual(len(controls.SELECTED), 6)
        # An unrelated assertion may occupy an old diagnostic line after edits.
        # Check the full statement, independently of the runtime panic matcher.
        statements = {
            "timestamp": ('assert_eq!(', '    observed.receive_calls, frames,',
                          '    "return start {start:?}, tail {tail:?}"', ');'),
            "generation": ('assert!(matches!(', '    duplicate.activate_scope(second.clone()),',
                           '    Err(Failure::Control)', '));'),
            "identity": ('assert!(', '    Weak::ptr_eq(&Arc::downgrade(history.identity()), &expected.identity),',
                         '    "KE-HIST-01-socket-identity"', ');'),
            "owner": ('assert!(matches!(result, Err(Failure::Control)));',),
            "lifecycle": ('assert!(matches!(target.prepare(), Err(Failure::Control)));',),
        }
        # Pin each shared assertion to the file-level helper that owns it.
        helpers = {"timestamp": "check_scripted_return", "identity": "assert_retained_history"}
        for challenge, fault in controls.CHALLENGES.items():
            with self.subTest(source=fault.source, name=fault.observer):
                file: str
                line: str
                column: str
                file, line, column = fault.site.location(ROOT).split(":")
                observer = (ROOT / controls.DIRECTORY / file).read_text().splitlines()
                start = int(line) - 1
                indent = " " * (int(column) - 1)
                expected = [indent + part for part in statements[challenge]]
                self.assertEqual(observer[start:start + len(expected)], expected)
                if challenge in helpers:
                    first = observer.index(f"fn {helpers[challenge]}(")
                    self.assertLess(first, start)
                    self.assertLessEqual(start + len(expected), observer.index("}", first))
                if challenge == "timestamp":
                    self.assertEqual(fault.observer,
                                     "datagram::tests::managed_send_return_and_first_read_require_ordered_observations")
                    self.assertEqual(observer[start - 1], indent + "assert_eq!(observed.send_calls, 1);")
                if challenge == "lifecycle":
                    # A second identical preparation check follows a repeated suspend.
                    self.assertEqual(observer[start - 1], indent + "drop(active);")
                raw = (ROOT / controls.DIRECTORY / fault.source).read_bytes()
                changed = controls.substitute(raw, fault)
                self.assertNotEqual(raw, changed)
                self.assertEqual(changed.count(fault.after.encode()), raw.count(fault.after.encode()) + 1)
                for body in (changed, raw + raw):
                    with self.assertRaises(ValueError):
                        controls.substitute(body, fault)
                for kind in ("product-tests", "optimized-tests"):
                    required = controls.verify.planned_test_cases(kind + ":nevrotick-engine", "engine-ke-association")
                    self.assertIn(("nevrotick-engine", "nts_ke_experiment::" + fault.observer), required)

    def test_only_the_designated_consumer_assertion_counts(self) -> None:
        fault = controls.CHALLENGES["identity"]
        target = ("nts_ke_experiment::datagram::tests::recovery_tests::worker_tests::"
                  "whole_job_protected_history_retains_nonzero_and_zero_timestamps")
        root = ET.Element("testsuites", tests="6", skipped="0", failures="0", errors="0")
        suite = ET.SubElement(root, "testsuite", name="nevrotick-engine", **root.attrib)
        cases = {name: ET.SubElement(suite, "testcase", classname="nevrotick-engine", name=name)
                 for name in controls.SELECTED}
        controls.observe(ET.tostring(root), 0, None)
        with self.assertRaises(ValueError):
            controls.observe(ET.tostring(root), 100, fault)
        root.set("failures", "1")
        suite.set("failures", "1")
        failure = ET.SubElement(cases[target], "failure")
        location: str = diagnostic("recovery/worker_tests.rs", "fn assert_retained_history(",
                                   '        "KE-HIST-01-socket-identity"', -2, 5)
        failure.text = (f"thread '{target}' (123) panicked at crates/nevrotick-engine/src/"
                        f"nts_ke_experiment/{location}:\nKE-HIST-01-socket-identity")
        xml = ET.tostring(root)
        controls.observe(xml, 100, fault)
        for result in (0, 1, 101):
            with self.subTest(exit=result), self.assertRaises(ValueError):
                controls.observe(xml, result, fault)
        file: str
        line: str
        column: str
        file, line, column = location.split(":")
        for before, after in ((b"KE-HIST-01-socket-identity", b"unrelated panic"),
                              (location.encode(), f"{file}:{int(line) + 1}:{column}".encode()),
                              (b"worker_tests.rs:", b"other.rs:"), (b"thread '", b"logged '"),
                              (b'tests="6"', b'tests="7"'), (b'failures="1"', b'failures="0"'),
                              (b'classname="nevrotick-engine"', b'classname="other"'),
                              (b"<failure>", b"<skipped/><failure>")):
            with self.subTest(alteration=before), self.assertRaises(ValueError):
                controls.observe(xml.replace(before, after, 1), 100, fault)
        cases[target].remove(failure)
        cases[controls.NEIGHBOR].append(failure)
        with self.assertRaises(ValueError):
            controls.observe(ET.tostring(root), 100, fault)

    def test_neighboring_assertion_and_misleading_panic_cannot_receive_credit(self) -> None:
        timestamp_owner: str = "fn check_scripted_return("
        timestamp_marker: str = "        observed.receive_calls, frames,"
        entries = (
            ("lifecycle", diagnostic("power_target.rs", "    fn observed_suspend_refuses_preparation_until_automatic_resume(",
                                     "        drop(active);", 1, 9),
             "assertion failed: matches!(target.prepare(), Err(Failure::Control))"),
            ("generation", diagnostic("power_target.rs",
                                      "    fn retirement_fences_old_preparation_and_stop_scope(",
                                      "            duplicate.activate_scope(second.clone()),", -1, 9),
             "assertion failed: matches!(duplicate.activate_scope(second.clone()), Err(Failure::Control))"),
            ("owner", diagnostic("recovery/receiving_tests.rs",
                                 "fn consuming_history_rejects_foreign_receiver_context_and_population(",
                                 "                assert!(matches!(result, Err(Failure::Control)));", 0, 17),
             "assertion failed: matches!(result, Err(Failure::Control))"),
            ("timestamp", diagnostic("datagram/tests.rs", timestamp_owner, timestamp_marker, -1, 5),
             "assertion `left == right` failed: return start Instant { tv_sec: 4, tv_nsec: 999999999 }, "
             "tail Instant { tv_sec: 5, tv_nsec: 2 }\n  left: 1\n right: 0"),
        )
        for kind, location, message in entries:
            fault = controls.CHALLENGES[kind]
            target = "nts_ke_experiment::" + fault.observer
            root = ET.Element("testsuites", tests="6", skipped="0", failures="1", errors="0")
            suite = ET.SubElement(root, "testsuite", name="nevrotick-engine", **root.attrib)
            for name in controls.SELECTED:
                case = ET.SubElement(suite, "testcase", classname="nevrotick-engine", name=name)
                if name == target:
                    ET.SubElement(case, "failure").text = (
                        f"thread '{name}' (9) panicked at crates/nevrotick-engine/src/nts_ke_experiment/"
                        f"{location}:\n{message}")
            xml = ET.tostring(root)
            controls.observe(xml, 100, fault)
            file: str
            line: str
            column: str
            file, line, column = location.split(":")
            if kind == "timestamp":
                with tempfile.TemporaryDirectory() as directory:
                    source: Path = Path(directory)
                    path: Path = source / controls.DIRECTORY / file
                    path.parent.mkdir(parents=True)
                    original: str = (ROOT / controls.DIRECTORY / file).read_text()
                    start: int = original.index(timestamp_owner)
                    end: int = original.index("\n}", start) + 2
                    observer: str = original[start:end]
                    duplicate: str = observer.replace(timestamp_owner, "fn unrelated_diagnostic_marker(", 1)
                    path.write_text("// Later assertion.\n" + original + "\n" + duplicate + "\n")
                    moved: str = diagnostic(file, timestamp_owner, timestamp_marker, -1, 5, source=source)
                    self.assertEqual(moved, f"{file}:{int(line) + 1}:{column}")
                    with self.assertRaises(ValueError):
                        controls.observe(xml, 100, fault, source=source)
                    controls.observe(xml.replace(location.encode(), moved.encode()), 100, fault, source=source)
                    # A former hardcoded wrong coordinate can become the real assertion.
                    # Relocate the exact owning function to that line with an unrelated copy.
                    local_line: int = observer.splitlines().index(timestamp_marker)
                    path.write_text("\n" * (6167 - local_line) + observer + "\n" + duplicate + "\n")
                    relocated: str = diagnostic(file, timestamp_owner, timestamp_marker, -1, 5, source=source)
                    self.assertEqual(relocated, f"{file}:6167:5")
                    relocated_xml: bytes = xml.replace(location.encode(), relocated.encode())
                    controls.observe(relocated_xml, 100, fault, source=source)
                    for wrong_location in (f"{file}:6168:5", f"{file}:6167:6"):
                        with self.assertRaises(ValueError):
                            controls.observe(relocated_xml.replace(relocated.encode(), wrong_location.encode()),
                                             100, fault, source=source)
            wrong = [xml.replace(location.encode(), f"{file}:{int(line) + 2}:{column}".encode()),
                     xml.replace(b"assertion ", b"unrelated panic containing assertion ")]
            if kind == "timestamp":
                wrong.extend((xml.replace(location.encode(), f"{file}:{int(line) + 1}:{column}".encode()),
                              xml.replace(location.encode(), f"{file}:{line}:{int(column) + 1}".encode()),
                              xml.replace(f"thread '{target}'".encode(), f"thread '{controls.NEIGHBOR}'".encode()),
                              xml.replace(b"tail Instant", b"tail Fixed(Instant"),
                              xml.replace(b"tv_nsec: 2", b"tv_nsec: 1"),
                              xml.replace(b"left: 1", b"left: 0"),
                              xml.replace(b"right: 0", b"right: 1")))
            else:
                wrong.append(xml.replace(b"Failure::Control", b"Failure::Deadline"))
            for variant in wrong:
                with self.subTest(fault=kind, variant=variant), self.assertRaises(ValueError):
                    controls.observe(variant, 100, fault)

    def test_shifted_build_requires_unique_statement_in_original_owner(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            source: Path = Path(directory)
            for kind, fault in controls.CHALLENGES.items():
                file: str
                line: str
                column: str
                file, line, column = fault.site.location(ROOT).split(":")
                path: Path = source / controls.DIRECTORY / file
                path.parent.mkdir(parents=True, exist_ok=True)
                original: str = (ROOT / controls.DIRECTORY / file).read_text()
                shifted: str = "// Unrelated source insertion.\n" + original
                path.write_text(shifted)
                with self.subTest(kind=kind):
                    self.assertEqual(fault.site.location(source), f"{file}:{int(line) + 1}:{column}")
                anchor: str = "\n".join(filter(None, (fault.site.preceding, *fault.site.statement)))
                for change in (shifted.replace(anchor, "", 1), shifted.replace(anchor, anchor + "\n" + anchor, 1),
                               shifted.replace(fault.site.owner, "fn wrong_owner(", 1), shifted + original):
                    path.write_text(change)
                    with self.subTest(kind=kind), self.assertRaises(ValueError):
                        fault.site.location(source)


class RunnerControls(unittest.TestCase):
    """Stage real copies and consume reports with controlled time, disk and dispatch."""

    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.receipt = self.root / "result.xml"
        self.config = self.root / ".config/nextest.toml"
        self.config.parent.mkdir()
        self.config.write_bytes(b"[profile.default]\n")
        self.fault = controls.CHALLENGES["lifecycle"]
        self.rust = self.root / controls.DIRECTORY / "power_target.rs"
        self.rust.parent.mkdir(parents=True)
        # The actual runner must attribute against this staged build, even
        # though the same observer in the checkout has a different line.
        observer: bytes = (
            b"\n    fn observed_suspend_refuses_preparation_until_automatic_resume() {\n"
            b"        drop(active);\n"
            b"        assert!(matches!(target.prepare(), Err(Failure::Control)));\n"
            b"    }\n")
        self.rust.write_bytes(b"PowerEvent::Suspending => true," + observer)
        self.files = controls.verify.inventory(self.root)
        self.floor = 5 * 1024 ** 3
        self.cargo = b'[source.crates-io]\nreplace-with = "reviewed"\n[source.reviewed]\ndirectory = "/vendor"\n'
        self.store = b'\n[store]\ndir = "/work/target/nextest"\n'
        self.replacement = b"PowerEvent::Suspending => state.binding.is_none()," + observer
        self.free = self.floor + len(self.cargo + self.config.read_bytes() + self.store + self.replacement)
        self.now = 15.0
        self.bases = []
        self.work = None
        self.output = io.StringIO()
        self.xml = None
        self.status = 100
        self.enterContext(patch.object(controls, "ROOT", self.root))
        self.enterContext(patch.object(controls.time, "monotonic", side_effect=lambda: self.now))
        self.disk = self.enterContext(patch.object(controls.shutil, "disk_usage", side_effect=self.disk_usage))
        self.enterContext(patch.object(controls.tempfile, "TemporaryDirectory", side_effect=self.stage))
        self.enterContext(patch.object(controls.verify, "sandbox", side_effect=self.sandbox))
        self.enterContext(patch.object(controls.verify, "boundary_control",
                                       side_effect=lambda run: run("boundary-control", ["probe"])))
        self.dispatch = self.enterContext(patch.object(controls.verify.ENV, "run", side_effect=self.child))
        self.enterContext(redirect_stdout(self.output))

    def stage(self, *, dir, prefix, factory=tempfile.TemporaryDirectory):
        """Track the owned staging path and let the real context manager remove it."""
        self.assertEqual(Path(dir), Path("/tmp"))
        directory = factory(dir=dir, prefix=prefix)
        self.bases.append(Path(directory.name))
        return directory

    def disk_usage(self, path):
        """Spend the exact logical bytes staged so far, independently of the runner's accounting."""
        self.assertEqual(Path(path), Path("/tmp"))
        staged = sum(item.stat().st_size for base in self.bases for item in base.rglob("*") if item.is_file())
        if self.receipt.exists():
            staged += self.receipt.stat().st_size
        return SimpleNamespace(free=self.free - staged)

    def sandbox(self, toolchain, work, source, vendor, argv, nextest, **options):
        self.work = work
        self.assertEqual((work / "cargo-home/config.toml").read_bytes(), self.cargo)
        self.assertEqual((source / ".config/nextest.toml").read_bytes(), self.config.read_bytes() + self.store)
        self.assertEqual((source / self.rust.relative_to(self.root)).read_bytes(), self.replacement)
        return argv

    def child(self, argv, **options):
        """The sandbox probe and product row use different statuses and outputs."""
        if argv == ["probe"]:
            return {"exit_code": 0, "failure": None, "output": "PRODUCT_BOUNDARY_OK"}
        self.assertEqual(argv, ["nextest"])
        if self.xml is not None:
            # The copy budget was exact through launch. Allow the two later report copies.
            self.free += 2 * len(self.xml)
            report = self.work / "target/nextest/default/junit.xml"
            report.parent.mkdir(parents=True)
            report.write_bytes(self.xml)
        return {"exit_code": self.status, "failure": None, "output": "PRIVATE-CANARY"}

    def invoke(self):
        try:
            return controls.run_case(self.root, self.root, self.root, self.files, ["nextest"],
                                     self.fault, 20.0, self.receipt)
        finally:
            self.assertFalse(any(path.exists() for path in self.bases))
            self.assertNotIn("PRIVATE-CANARY", self.output.getvalue())

    def events(self):
        self.assertTrue(self.output.getvalue(), "No child status was emitted.")
        return [json.loads(line) for line in self.output.getvalue().splitlines()]

    def test_exact_baseline_without_substitution_growth(self):
        self.fault = None
        self.replacement = self.rust.read_bytes()
        self.free = self.floor + len(self.cargo + self.config.read_bytes() + self.store + self.replacement)
        self.status = 0
        root = ET.Element("testsuites", tests="6", skipped="0", failures="0", errors="0")
        suite = ET.SubElement(root, "testsuite", name="nevrotick-engine", **root.attrib)
        for name in controls.SELECTED:
            ET.SubElement(suite, "testcase", classname="nevrotick-engine", name=name)
        self.xml = ET.tostring(root)
        result = self.invoke()
        self.assertEqual(set(result["source"]), {".config/nextest.toml"})
        self.assertEqual(self.events()[-1]["executed"], sorted(controls.SELECTED))
        self.assertIsNone(self.events()[-1]["observed_failure"])

    def test_exact_pending_copy_and_growth_allows_attributed_failure(self):
        root = ET.Element("testsuites", tests="6", skipped="0", failures="1", errors="0")
        suite = ET.SubElement(root, "testsuite", name="nevrotick-engine", **root.attrib)
        for name in controls.SELECTED:
            case = ET.SubElement(suite, "testcase", classname="nevrotick-engine", name=name)
            if name.endswith("::observed_suspend_refuses_preparation_until_automatic_resume"):
                ET.SubElement(case, "failure").text = (
                    f"thread '{name}' (12) panicked at crates/nevrotick-engine/src/nts_ke_experiment/"
                    "power_target.rs:4:9:\nassertion failed: matches!(target.prepare(), Err(Failure::Control))")
        self.xml = ET.tostring(root)
        result = self.invoke()
        self.assertEqual(result["report_sha256"], hashlib.sha256(self.xml).hexdigest())
        self.assertEqual(self.receipt.read_bytes(), self.xml)
        self.assertEqual(self.dispatch.call_count, 2)
        for call in self.dispatch.call_args_list:
            self.assertEqual(call.kwargs.get("wall_deadline"), 20.0)
            self.assertEqual(call.kwargs["timeout"], 5.0)
        self.assertEqual(self.events()[:2], [
            {"child": "boundary-control", "exit_code": 0, "failure": None},
            {"child": "product-tests:nevrotick-engine", "exit_code": 100, "failure": None}])
        self.assertEqual(self.events()[-1]["observed_failure"], controls.PREFIX + self.fault.observer)

    def test_one_byte_short_refuses_before_staging(self):
        self.free -= 1
        with self.assertRaisesRegex(ValueError, "SEMANTIC_DISK_RESERVE"):
            self.invoke()
        self.assertEqual(self.bases, [])
        self.dispatch.assert_not_called()

    def test_reserve_loss_during_copy_stops_before_next_file(self):
        observed = []

        def drop(path):
            result = self.disk_usage(path)
            if self.bases:
                source = self.bases[-1] / "source"
                first = source / ".config/nextest.toml"
                if first.exists() and first.read_bytes() == self.config.read_bytes():
                    observed.append((source / self.rust.relative_to(self.root)).exists())
                    result.free -= 1
            return result

        self.disk.side_effect = drop
        with self.assertRaisesRegex(ValueError, "SEMANTIC_DISK_RESERVE"):
            self.invoke()
        self.assertEqual(observed, [False])
        self.dispatch.assert_not_called()

    def test_expired_before_staging(self):
        self.now = 20.0
        with self.assertRaisesRegex(ValueError, "SEMANTIC_DEADLINE"):
            self.invoke()
        self.assertEqual(self.bases, [])
        self.dispatch.assert_not_called()

    def test_input_growth_cannot_overrun_the_copy_plan(self):
        def grow(path):
            if self.bases and not self.rust.read_bytes().endswith(b" "):
                self.rust.write_bytes(self.rust.read_bytes() + b" ")
            return self.disk_usage(path)

        self.disk.side_effect = grow
        with self.assertRaisesRegex(ValueError, "grew during staging"):
            self.invoke()
        self.dispatch.assert_not_called()

    def test_live_resource_stops_reach_command_runner_and_preserve_exit(self):
        env = controls.verify.ENV
        for reason in ("SEMANTIC_DISK_RESERVE", "SEMANTIC_DEADLINE", "SEMANTIC_DISK_UNAVAILABLE"):
            with self.subTest(reason=reason), patch.object(env.subprocess, "Popen") as launch, \
                    patch.object(env.selectors, "DefaultSelector") as selectors, patch.object(env.os, "killpg"):
                selector = selectors.return_value
                selector.get_map.side_effect = [True, False]
                selector.select.return_value = []

                def start(*args, **kwargs):
                    if reason == "SEMANTIC_DISK_RESERVE":
                        self.free = self.floor - 1
                    elif reason == "SEMANTIC_DISK_UNAVAILABLE":
                        self.disk.side_effect = OSError("PRIVATE-CANARY")
                    else:
                        self.now = 20.0
                    process = launch.return_value
                    process.returncode = -9
                    return process

                launch.side_effect = start
                self.disk.side_effect = self.disk_usage
                self.dispatch.side_effect = self.real_run
                self.free, self.now = self.floor + 8192, 15.0
                with self.assertRaisesRegex(ValueError, reason):
                    self.invoke()
                launch.assert_called_once()
                launch.return_value.wait.assert_called_once()
                self.assertEqual(self.events()[-1], {"child": "boundary-control", "exit_code": -9,
                                                     "failure": "resource stop: " + reason})
        self.assertFalse(self.receipt.exists())

    real_run = staticmethod(controls.verify.ENV.run)

    def test_changed_copy_after_execution_retains_status_before_inventory(self):
        def changed(argv, **options):
            result = self.child(argv, **options)
            if argv == ["nextest"]:
                (self.work.parent / "source/added").touch()
            return result

        self.dispatch.side_effect = changed
        self.status = 101
        with self.assertRaisesRegex(ValueError, "inputs changed"):
            self.invoke()
        self.assertEqual(self.events()[-1], {"child": "product-tests:nevrotick-engine",
                                              "exit_code": 101, "failure": None})
        self.assertNotIn("executed", self.output.getvalue())

    def test_missing_and_rejected_report_keep_actual_status_without_credit(self):
        for xml, status, message in ((None, 7, "Missing or invalid semantic report"),
                                     (b"<testsuites/>", 100, "Incomplete semantic test selection")):
            with self.subTest(status=status):
                self.xml, self.status = xml, status
                with self.assertRaisesRegex(ValueError, message):
                    self.invoke()
                self.assertEqual(self.events()[-1], {"child": "product-tests:nevrotick-engine",
                                                     "exit_code": status, "failure": None})
                self.assertNotIn("executed", self.output.getvalue())
        self.assertEqual(self.receipt.read_bytes(), b"<testsuites/>")

    def test_malformed_report_keeps_exit_without_credit(self):
        self.xml = b"<testsuites"
        with self.assertRaises(ET.ParseError):
            self.invoke()
        self.assertEqual(self.events()[-1], {"child": "product-tests:nevrotick-engine",
                                              "exit_code": 100, "failure": None})
        self.assertNotIn("executed", self.output.getvalue())
