"""Challenge workflow tool acquisition and mandatory event test execution."""

import hashlib
import importlib.util
import io
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("workflow_checks", Path(__file__).with_name("check_workflows.py"))
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)


class AcquisitionControls(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="workflow-admission-control-")
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name)
        self.payload = b"fixture payload, never executable"
        self.entry = {"name": "actionlint", "member": "release/actionlint",
                      "url": "https://github.com/example/tool/releases/download/v1/tool.tar.gz",
                      "binary_sha256": hashlib.sha256(self.payload).hexdigest()}

    def archive(self, *, symlink=False, duplicate=False):
        output = io.BytesIO()
        with tarfile.open(fileobj=output, mode="w:gz") as archive:
            info = tarfile.TarInfo(self.entry["member"])
            if symlink:
                info.type = tarfile.SYMTYPE
                info.linkname = "../../outside"
                archive.addfile(info)
            else:
                info.size = len(self.payload)
                archive.addfile(info, io.BytesIO(self.payload))
                if duplicate:
                    archive.addfile(info, io.BytesIO(self.payload))
        data = output.getvalue()
        self.entry["archive_sha256"] = hashlib.sha256(data).hexdigest()
        return data

    def acquire(self, data):
        with patch.object(CHECK.urllib.request, "urlopen", return_value=io.BytesIO(data)):
            return CHECK.acquire(self.entry, self.directory)

    def test_expected_regular_binary_is_the_only_written_payload(self):
        binary = self.acquire(self.archive())
        self.assertEqual(binary.read_bytes(), self.payload)
        self.assertEqual(CHECK.admit(self.entry, self.directory), binary)
        self.assertFalse((self.directory / "release").exists())

    def test_corrupt_archive_is_rejected_before_archive_parsing(self):
        data = self.archive() + b"unexpected mutation"
        with patch.object(CHECK.tarfile, "open") as parser:
            with self.assertRaisesRegex(CHECK.ENV.Incomplete, "archive digest"):
                self.acquire(data)
            parser.assert_not_called()

    def test_symlink_and_duplicate_members_are_rejected(self):
        for options in ({"symlink": True}, {"duplicate": True}):
            with self.subTest(options=options):
                with self.assertRaisesRegex(CHECK.ENV.Incomplete, "regular archive member"):
                    self.acquire(self.archive(**options))
                self.assertFalse((self.directory / "actionlint").exists())

    def test_wrong_member_payload_is_rejected_before_executable_write(self):
        data = self.archive()
        self.entry["binary_sha256"] = "0" * 64
        with self.assertRaisesRegex(CHECK.ENV.Incomplete, "binary digest"):
            self.acquire(data)
        self.assertFalse((self.directory / "actionlint").exists())

    def test_reused_tool_is_admitted_by_content(self):
        self.acquire(self.archive())
        (self.directory / "actionlint").write_bytes(b"replaced executable")
        with self.assertRaisesRegex(CHECK.ENV.Incomplete, "executable digest"):
            CHECK.admit(self.entry, self.directory)


class EventTestControls(unittest.TestCase):
    """Run the hosted command on independent, temporary discovery fixtures."""

    FIRST: str = "test_link_scratch_cleanup_preserves_original_exception"
    SECOND: str = "test_link_scratch_cleanup_controls_publication_and_diagnostics"
    MODULE: str = f"""import unittest
class EventPublicationTests(unittest.TestCase):
    def {FIRST}(self): pass
    def {SECOND}(self): pass
    def test_neighbor(self): pass
"""

    def check(self, source: str, status: int, *observations: str) -> None:
        """Require the intended status and diagnostic from the actual checker in a fresh tree."""
        repository: Path = Path(__file__).resolve().parents[2]
        script: str = ".github/security/check_event_tests.py"
        args: list[str] = ["-I", "-X", "dev", "-Werror", "-B", script]
        workflow: str = (repository / ".github/workflows/security.yml").read_text(encoding="utf-8")
        self.assertIn("        run: python3 " + " ".join(args), workflow.splitlines())
        with tempfile.TemporaryDirectory() as directory:
            root: Path = Path(directory)
            (root / script).parent.mkdir(parents=True)
            (root / script).write_bytes((repository / script).read_bytes())
            (root / "metadata").mkdir()
            (root / "metadata/test_event_resource_build.py").write_text(source, encoding="utf-8")
            result: subprocess.CompletedProcess[str] = subprocess.run(
                [sys.executable, *args], cwd=root, capture_output=True, text=True, timeout=10,
            )
        self.assertEqual(result.returncode, status, result.stderr)
        for observation in observations:
            self.assertIn(observation, result.stderr)

    def test_required_and_new_cases_all_run(self) -> None:
        self.check(self.MODULE, 0, self.FIRST, self.SECOND, "test_neighbor", "Ran 3 tests")

    def test_empty_or_substituted_discovery_fails(self) -> None:
        self.check("", 1, "Missing required event tests", self.FIRST, self.SECOND)
        for name in (self.FIRST, self.SECOND):
            with self.subTest(name=name):
                self.check(self.MODULE.replace(name, "test_substitute"), 1, "Missing required event tests", name)

    def test_exit_zero_before_execution_fails(self) -> None:
        for hook in ("load_tests(loader, tests, pattern)", "setUpModule()"):
            with self.subTest(hook=hook):
                self.check(self.MODULE + f"\ndef {hook}: raise SystemExit(0)\n", 1,
                           "Event tests exited before accounting completed")

    def test_duplicate_discovery_fails(self) -> None:
        self.check(self.MODULE + """
def load_tests(loader, tests, pattern):
    tests.addTests(list(tests))
    return tests
""", 1, "Duplicate event test discovery")

    def test_same_count_execution_substitution_fails_after_unittest_success(self) -> None:
        self.check(self.MODULE + f"""
    def run(self, result):
        if self._testMethodName == "{self.FIRST}":
            self._testMethodName = "test_neighbor"
        return super().run(result)
""", 1, "Ran 3 tests", "OK", "must run and pass exactly once")

    def test_every_discovered_case_must_pass(self) -> None:
        for replacement, observation in (
            ("def test_neighbor(self): self.skipTest('control')", "skipped=1"),
            ("def test_neighbor(self): self.fail('control')", "failures=1"),
            ("def test_neighbor(self): raise OSError('control')", "errors=1"),
            ("@unittest.expectedFailure\n    def test_neighbor(self): self.fail('control')", "expected failures=1"),
            ("@unittest.expectedFailure\n    def test_neighbor(self): pass", "unexpected successes=1"),
        ):
            with self.subTest(outcome=observation):
                source: str = self.MODULE.replace("def test_neighbor(self): pass", replacement)
                self.check(source, 1, observation, "must run and pass exactly once")
        self.check(self.MODULE.replace("pass", "self.skipTest('control')"), 1,
                   "skipped=3", "must run and pass exactly once")


if __name__ == "__main__":
    unittest.main()
