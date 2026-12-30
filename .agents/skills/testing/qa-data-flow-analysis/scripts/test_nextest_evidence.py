"""Synthetic host controls for the focused nextest runner. No Cargo or product tests."""

import json
import shutil
from pathlib import Path
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[4] / "scripts")]
import nextest_evidence as evidence
import verify

ROW = "product-tests:nevrotick-engine"
FAILED = b'<testsuite failures="1"><testcase name="a"><failure/></testcase></testsuite>\r\n'
PASSED = b'<testsuite failures="0"><testcase name="a"/></testsuite>\n'


class RetentionTests(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.attempt = Path(root.name) / "first"
        self.work = Path(root.name) / "work"
        self.report = self.work / "target/nextest/default/junit.xml"
        self.report.parent.mkdir(parents=True)

    def capture(self, invoke):
        return evidence.run_with_junit(verify, ROW, self.work, self.attempt, invoke)

    def child(self, xml, code):
        program = ("import pathlib, sys\n"
                   "if sys.argv[1]: pathlib.Path('target/nextest/default/junit.xml').write_bytes(bytes.fromhex(sys.argv[1]))\n"
                   "print('fixture output')\n"
                   "sys.exit(int(sys.argv[2]))")
        return verify.ENV.run([sys.executable, "-I", "-B", "-c", program, xml.hex(), str(code)],
                              cwd=self.work, timeout=5)

    def test_failed_child_survives_cleanup(self):
        with self.assertRaisesRegex(verify.ENV.Incomplete, "100"):
            self.capture(lambda: self.child(FAILED, 100))
        shutil.rmtree(self.work)
        self.assertEqual((self.attempt / "junit.xml").read_bytes(), FAILED)
        result = json.loads((self.attempt / "result.json").read_bytes())
        self.assertEqual(result["exit_code"], 100)
        self.assertEqual(result["output"].strip(), "fixture output")

    def test_success_returns_original_bytes(self):
        self.assertEqual(self.capture(lambda: self.child(PASSED, 0)), PASSED)
        shutil.rmtree(self.work)
        self.assertEqual((self.attempt / "junit.xml").read_bytes(), PASSED)
        self.assertEqual(json.loads((self.attempt / "result.json").read_bytes())["exit_code"], 0)

    def test_supervisor_failure_with_zero_exit_keeps_both_outputs(self):
        def stopped():
            return {**self.child(PASSED, 0), "failure": "deadline"}

        with self.assertRaisesRegex(verify.ENV.Incomplete, "deadline"):
            self.capture(stopped)
        self.assertEqual((self.attempt / "junit.xml").read_bytes(), PASSED)
        self.assertEqual(json.loads((self.attempt / "result.json").read_bytes())["failure"], "deadline")

    def test_stale_xml_cannot_fill_missing_success(self):
        self.report.write_bytes(PASSED)
        with self.assertRaisesRegex(verify.ENV.Incomplete, "JUnit capture"):
            self.capture(lambda: self.child(b"", 0))
        self.assertFalse((self.attempt / "junit.xml").exists())

    def test_missing_report_preserves_primary_failure(self):
        with self.assertRaisesRegex(verify.ENV.Incomplete, "100") as failure:
            self.capture(lambda: self.child(b"", 100))
        self.assertIn("JUnit capture", failure.exception.__notes__[0])
        self.assertEqual(json.loads((self.attempt / "result.json").read_bytes())["exit_code"], 100)

    def test_interrupted_command_keeps_partial_bytes(self):
        def interrupted():
            self.report.write_bytes(b"<testsuite")
            raise TimeoutError("deadline")

        with self.assertRaisesRegex(TimeoutError, "deadline"):
            self.capture(interrupted)
        self.assertEqual((self.attempt / "junit.xml").read_bytes(), b"<testsuite")

    def test_no_copy_of_oversize_report(self):
        def oversized():
            self.report.write_bytes(b"x" * (evidence.MAX_XML + 1))
            return {"command": ["fixture"], "exit_code": 0, "failure": None, "output": ""}

        with self.assertRaisesRegex(verify.ENV.Incomplete, "exceeds"):
            self.capture(oversized)
        self.assertFalse((self.attempt / "junit.xml").exists())

    def test_xml_write_failure_preserves_command_failure(self):
        def collision():
            (self.attempt / "junit.xml").write_bytes(b"first writer")
            return self.child(FAILED, 100)

        with self.assertRaisesRegex(verify.ENV.Incomplete, "100") as failure:
            self.capture(collision)
        self.assertIn("JUnit capture", failure.exception.__notes__[0])
        self.assertEqual((self.attempt / "junit.xml").read_bytes(), b"first writer")
        self.assertEqual(json.loads((self.attempt / "result.json").read_bytes())["exit_code"], 100)

    def test_reused_attempt_stops_before_launch(self):
        self.attempt.mkdir()
        with self.assertRaises(FileExistsError):
            self.capture(lambda: self.fail("reused a prior attempt"))


if __name__ == "__main__":
    unittest.main()
