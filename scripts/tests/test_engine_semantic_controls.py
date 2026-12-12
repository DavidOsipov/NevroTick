"""Exercise attribution independently of the external Engine compiler runs."""
from pathlib import Path
import sys
import unittest
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
try:
    import verify_engine_semantics as controls
finally:
    sys.path.pop(0)


class SemanticControls(unittest.TestCase):
    """A matching exit, count or arbitrary panic alone cannot establish detection."""

    def test_unique_substitutions_and_required_observers(self):
        self.assertEqual(set(controls.CHALLENGES), {"timestamp", "generation", "identity", "owner", "lifecycle"})
        self.assertEqual(len(controls.SELECTED), 6)
        for fault in controls.CHALLENGES.values():
            with self.subTest(source=fault.source, name=fault.observer):
                file, line, column = fault.assertion_site.split(":")
                observer = (ROOT / controls.DIRECTORY / file).read_text().splitlines()
                self.assertTrue(observer[int(line) - 1][int(column) - 1:].startswith(("assert!(", "assert_eq!(")))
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

    def test_only_the_designated_consumer_assertion_counts(self):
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
        failure.text = (f"thread '{target}' (123) panicked at crates/nevrotick-engine/src/"
                        "nts_ke_experiment/recovery/worker_tests.rs:7308:5:\nKE-HIST-01-socket-identity")
        xml = ET.tostring(root)
        controls.observe(xml, 100, fault)
        for result in (0, 1, 101):
            with self.subTest(exit=result), self.assertRaises(ValueError):
                controls.observe(xml, result, fault)
        for before, after in ((b"KE-HIST-01-socket-identity", b"unrelated panic"),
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

    def test_neighboring_assertion_and_misleading_panic_cannot_receive_credit(self):
        entries = (
            ("lifecycle", "power_target.rs:413:9",
             "assertion failed: matches!(target.prepare(), Err(Failure::Control))"),
            ("generation", "power_target.rs:444:9",
             "assertion failed: matches!(duplicate.activate_scope(second.clone()), Err(Failure::Control))"),
            ("owner", "recovery/receiving_tests.rs:139:17",
             "assertion failed: matches!(result, Err(Failure::Control))"),
            ("timestamp", "datagram/tests.rs:5984:5",
             "assertion `left == right` failed: return start Instant { tv_sec: 4, tv_nsec: 999999999 }, "
             "tail Fixed(Instant { tv_sec: 5, tv_nsec: 2 })\n  left: 1\n right: 0"),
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
            file, line, column = location.split(":")
            wrong = [xml.replace(location.encode(), f"{file}:{int(line) + 2}:{column}".encode()),
                     xml.replace(b"assertion ", b"unrelated panic containing assertion ")]
            if kind == "timestamp":
                wrong.extend((xml.replace(b"tv_nsec: 2", b"tv_nsec: 1"),
                              xml.replace(b"left: 1", b"left: 0")))
            else:
                wrong.append(xml.replace(b"Failure::Control", b"Failure::Deadline"))
            for variant in wrong:
                with self.subTest(fault=kind, variant=variant), self.assertRaises(ValueError):
                    controls.observe(variant, 100, fault)
