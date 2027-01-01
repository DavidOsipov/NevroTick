"""Exercise the live replay on synthetic process results. Never launch Cargo or CodeQL."""

from collections.abc import Callable
from hashlib import sha256
from importlib.machinery import ModuleSpec
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
from types import ModuleType, SimpleNamespace
import unittest
from unittest.mock import patch
from xml.etree import ElementTree as ET

HERE: Path = Path(__file__).resolve().parent
SCRIPTS: Path = (HERE.parents[1] / "scripts").resolve()
sys.path.insert(0, str(SCRIPTS))
try:
    import verify
    import verify_engine_semantics as semantics
finally:
    sys.path.pop(0)

SPEC: ModuleSpec | None = importlib.util.spec_from_file_location("replay", HERE / "replay-behavior.py")
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("Missing live replay driver")
replay: ModuleType = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(replay)
# Read the sealed selection independently of the driver's parsing and filtering.
SEALED: Path = HERE / "engine-64339813/derived/exact-test-identities.json"
GROUPS: dict[str, dict] = json.loads(SEALED.read_bytes())["groups"]
PLAN: tuple[str, dict[str, str], dict[str, dict]] = replay._plan()
FIRST: str = "initial-numerical"
SECOND: str = "initial-lifecycle"
THIRD: str = "continuation-policy-cadence"
PACKAGE: str = "nevrotick-engine"
NEIGHBOR: str = "other::filtered_neighbor"
ID_FAULTS: tuple[str, ...] = ("wrong-id", "no-id", "no-uuid", "two-ids", "invalid-id", "reused-id", "quoted-id")
UNRELATED_RUN_ID: str = "72d3ef1a-86cd-46e5-bcdf-b75115fbc4af"
RUN_IDS: dict[str, str] = {
    FIRST: "27071a51-72ca-4451-9da6-4af3145b8550",
    SECOND: "2b4a1577-1869-4619-ad80-e748627932dd",
    THIRD: "9919fbbb-5769-4f9f-8e48-54e674de8b62",
}
FAILED: bytes = b'<testsuites><failure/></testsuites>\r\n'
PARTIAL: bytes = b"<testsuites"


class ReplayTests(unittest.TestCase):
    """Drive the real CLI, staging, selectors, readers, retention and cleanup with controlled edges."""

    def setUp(self) -> None:
        """Own fresh evidence and record each call independently of the retained artifacts."""
        base: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory()
        self.addCleanup(base.cleanup)
        self.output: Path = Path(base.name) / "new"
        self.issued: dict[str, bytes] = {}
        self.discovered: list[str] = []
        self.results: dict[str, bytes] = {}

    def invoke(self, command: list[str], **options: object) -> dict:
        """Emit exact discovery and report bytes in the sandbox's temporary work directory."""
        result: dict = dict(command=command, output="control", exit_code=0, failure=None)
        if "nextest" not in command:
            return result
        group: str = tuple(GROUPS)[len(self.issued)]
        cases: list[str] = GROUPS[group]["cases"]
        self.assertEqual(command[command.index("-E") + 1], " | ".join(f"test(={n})" for n in cases))
        work: Path = Path(command[command.index("--bind") + 1])
        self.report: Path = work / "target/nextest/default/junit.xml"
        self.staging: Path = work.parent
        fault: str | None = self.fault if group == SECOND else None
        if group == FIRST and self.fault == "failed-first":
            fault = "nonzero"
        if "list" in command:
            self.discovered.append(group)
            listing: dict = {n: {"ignored": False, "filter-match": {"status": "matches"}} for n in cases}
            listing[NEIGHBOR] = {"ignored": False, "filter-match": {"status": "mismatch"}}
            if fault == "wrong-selection":
                listing[cases[-1]], listing[NEIGHBOR] = listing[NEIGHBOR], listing[cases[-1]]
            discovered: dict = {"binary-id": PACKAGE, "package-name": PACKAGE, "status": "listed",
                                "testcases": listing}
            result["output"] = json.dumps({"test-count": len(listing), "rust-suites": {PACKAGE: discovered}})
            if fault in ("failed-discovery", "blocked-discovery"):
                result["exit_code"] = 73
                if fault == "blocked-discovery":
                    (self.output / (group + "-discovery.json")).mkdir()
            return result

        self.assertIn("run", command)
        self.assertFalse(self.report.exists())
        uid: str = RUN_IDS[group]
        if fault == "reused-id":
            uid = RUN_IDS[FIRST]
        if fault == "invalid-id":
            uid = "invalid"
        marker: str = f" Nextest run ID {uid} with nextest profile: default\n"
        if fault == "quoted-id":
            marker = "warning: previous" + marker
        elif fault == "no-id":
            marker = ""
        elif fault == "two-ids":
            marker += f" Nextest run ID {RUN_IDS[FIRST]}\n"
        result["output"] = marker + "output from " + group
        self.results[group] = json.dumps(result, indent=2).encode()
        skipped: int = int(fault != "missing-filtered")
        totals: dict[str, str] = dict(
            tests=str(len(cases) + skipped), failures="0", errors="0", skipped=str(skipped),
        )
        root: ET.Element = ET.Element("testsuites", name="nevrotick", **totals)
        if fault != "no-uuid":
            root.set("uuid", UNRELATED_RUN_ID if fault == "wrong-id" else uid)
        suite: ET.Element = ET.SubElement(root, "testsuite", name=PACKAGE, **totals)
        for case in cases:
            ET.SubElement(suite, "testcase", name=case, classname=PACKAGE)
        if skipped:
            neighbor: str = "other::unlisted" if fault == "wrong-filtered" else NEIGHBOR
            ET.SubElement(ET.SubElement(suite, "testcase", name=neighbor, classname=PACKAGE), "skipped")
        xml: bytes = ET.tostring(root)
        if fault == "stale":
            self.issued[group] = b""
            return result
        if fault in ("nonzero", "collision", "combined-failure"):
            result["exit_code"] = 100
            xml = FAILED
        if fault in ("malformed", "interrupt"):
            xml = PARTIAL
        self.issued[group] = xml
        self.report.parent.mkdir(parents=True, exist_ok=True)
        self.report.write_bytes(xml)
        if fault == "collision":
            (self.output / group / "junit.xml").write_bytes(b"original writer")
        if fault == "interrupt":
            raise TimeoutError("fixture interruption")
        if fault == "postcheck":
            (work.parent / "source/.config/nextest.toml").write_bytes(b"changed")
        first: Path = self.output / FIRST
        if fault in ("deleted", "combined-failure"):
            (first / "junit.xml").unlink()
        if fault == "altered":
            (first / "junit.xml").write_bytes(self.issued[FIRST].replace(b"neighbor", b"mutation"))
        if fault == "replaced-result":
            path: Path = first / "result.json"
            path.write_bytes(path.read_bytes().replace(b"output from", b"output fake"))
        return result

    def run_cli(self, fault: str | None = None) -> None:
        """Substitute a one-file candidate and host controls while using the real dispatch loop."""
        self.fault: str | None = fault
        files: dict[str, str] = {".config/nextest.toml": verify.sha256(verify.ROOT / ".config/nextest.toml")}
        args: list[str] = [
            "replay-behavior.py", "--repo", str(verify.ROOT), "--output", str(self.output),
            "--toolchain", ".", "--vendor", ".", "--nextest", ".",
        ]

        def sandbox(_: Path, work: Path, command: list[str]) -> list[str]:
            """Expose the real work path to the fake runner without launching a sandbox."""
            return ["fixture", "--bind", str(work), "/work", "--", *command]

        free: int = semantics.DISK_RESERVE + 256 * 1024**2 if fault != "disk" else semantics.DISK_RESERVE - 1

        def capacity(path: Path) -> SimpleNamespace:
            """Observe the volume checked by the real supervisor."""
            self.assertEqual(Path(path).stat().st_dev, self.output.stat().st_dev)
            return SimpleNamespace(free=free)

        def tools(*_: object) -> dict:
            """Supply a late failure after cleanup, during final re-admission."""
            if self.issued:
                self.assertFalse(self.staging.exists())
                if fault == "late":
                    (self.output / FIRST / "junit.xml").unlink()
                elif fault == "late-manifest":
                    (self.output / "SHA256SUMS").write_bytes(b"")
            return {}

        def staging(**kwargs: str) -> tempfile.TemporaryDirectory:
            """Restore one lost file at cleanup to distinguish a check performed too late."""
            directory: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(**kwargs)
            cleanup: Callable[[], None] = directory.cleanup

            def retire() -> None:
                """Dispose the real staging directory before returning to re-admission."""
                cleanup()
                if fault == "deleted":
                    (self.output / FIRST / "junit.xml").write_bytes(self.issued[FIRST])

            directory.cleanup = retire
            return directory

        with (patch.object(sys, "argv", args),
              patch.object(replay, "tempfile", SimpleNamespace(TemporaryDirectory=staging)),
              patch.object(replay, "_plan", return_value=(PLAN[0], files, PLAN[2])),
              patch.object(replay.shutil, "disk_usage", capacity),
              patch.multiple(verify, admit_product=lambda _: ({"schema_version": 3}, files),
                             admit_tools=tools, admit_vendor=lambda *_: {},
                             boundary_control=lambda run: run("boundary-control", ["control"])),
              patch.multiple(verify.ENV, run=self.invoke, require_cargo_context=lambda _: {},
                             sandbox_command=sandbox)):
            replay.main()

    def check_manifest(self) -> str:
        """Independently checksum every retained raw file and compare the relative manifest."""
        manifest: bytes = (self.output / "SHA256SUMS").read_bytes()
        files: list[Path] = sorted(path for path in self.output.rglob("*") if path.is_file()
                                   and path.name not in {"SHA256SUMS", "replay-receipt.json"})
        lines: list[str] = sorted(f"{sha256(p.read_bytes()).hexdigest()}  {p.relative_to(self.output)}"
                                  for p in files)
        self.assertEqual(sorted(manifest.decode().splitlines()), lines)
        return sha256(manifest).hexdigest()

    def test_three_distinct_reports(self) -> None:
        """A clean run retains three distinct real selections and identifies its live helper."""
        self.run_cli()
        receipt: dict = json.loads((self.output / "replay-receipt.json").read_bytes())
        self.assertEqual(receipt["status"], "passed")
        self.assertEqual(receipt["raw_manifest_sha256"], self.check_manifest())
        expected: set[str] = {"replay-start.json", "boundary-control.json"}
        for group in GROUPS:
            expected.update({group + "-discovery.json", group + "/result.json", group + "/junit.xml"})
        self.assertEqual({line.split("  ")[1] for line in (self.output / "SHA256SUMS").read_text().splitlines()},
                         expected)
        key: str = str(replay.HELPER.relative_to(replay.ROOT))
        self.assertEqual(receipt["runner_inputs_sha256"][key], sha256(replay.HELPER.read_bytes()).hexdigest())
        self.assertEqual(list(self.issued), [FIRST, SECOND, THIRD])
        self.assertEqual(self.discovered, [FIRST, SECOND, THIRD])
        self.assertEqual(self.staging.parent, self.output)
        self.assertFalse(self.staging.exists())
        self.assertEqual([len(GROUPS[g]["cases"]) for g in self.issued], [8, 10, 12])
        self.assertEqual(len({n for g in self.issued for n in GROUPS[g]["cases"]}), 30)
        for group in self.issued:
            xml: bytes = self.issued[group]
            self.assertEqual(receipt["groups"][group]["listed"], len(GROUPS[group]["cases"]) + 1)
            self.assertEqual(receipt["groups"][group]["filtered_in_junit"], 1)
            self.assertEqual((self.output / group / "junit.xml").read_bytes(), xml)
            result: dict = json.loads((self.output / group / "result.json").read_bytes())
            self.assertEqual(result["exit_code"], 0)
            self.assertEqual(result["output"], f" Nextest run ID {RUN_IDS[group]} with nextest profile: default\n"
                             f"output from {group}")
            self.assertEqual(receipt["groups"][group]["uuid"], RUN_IDS[group])
            self.assertEqual(receipt["groups"][group]["passed"], GROUPS[group]["cases"])
            self.assertEqual(receipt["groups"][group]["junit_sha256"], sha256(xml).hexdigest())

    def rejection(self, fault: str, error: type[Exception], reason: str, xml: bytes | None,
                  code: int | None = 0) -> Exception:
        """Check the original error and both attempts after driver cleanup, before fixture teardown."""
        with self.assertRaisesRegex(error, reason) as caught:
            self.run_cli(fault)
        self.assertEqual(list(self.issued), [FIRST, SECOND])
        self.assertEqual(self.discovered, [FIRST, SECOND])
        self.assertFalse(self.report.exists())
        self.assertFalse((self.output / "replay-receipt.json").exists())
        self.assertEqual((self.output / FIRST / "junit.xml").read_bytes(), self.issued[FIRST])
        retained: Path = self.output / SECOND / "junit.xml"
        if fault in ID_FAULTS or fault in ("postcheck", "missing-filtered", "wrong-filtered"):
            xml = self.issued[SECOND]
        self.assertEqual(retained.read_bytes() if retained.exists() else None, xml)
        result: Path = self.output / SECOND / "result.json"
        if code is None:
            self.assertFalse(result.exists())
        else:
            raw: dict = json.loads(result.read_bytes())
            self.assertEqual(raw["exit_code"], code)
            self.assertTrue(raw["output"].endswith("output from " + SECOND))
            if fault in ID_FAULTS:
                self.assertEqual(result.read_bytes(), self.results[SECOND])
        if fault != "collision":
            self.check_manifest()
        return caught.exception

    def test_execution_identity_before_next_selection(self) -> None:
        """Keep both originals and stop after a contradictory or ambiguous second run."""
        for fault in ID_FAULTS:
            with self.subTest(fault=fault):
                self.output = self.output.with_name(fault)
                self.discovered.clear()
                self.issued.clear()
                self.results.clear()
                self.rejection(fault, ValueError, "JUnit run", None)
                self.assertFalse((self.output / THIRD).exists())

    def test_nonzero(self) -> None:
        """Capture original failed XML and child status before checking the exit."""
        self.rejection("nonzero", verify.ENV.Incomplete, "100", FAILED, 100)

    def test_malformed(self) -> None:
        """Save the incomplete XML before the real reader rejects it."""
        self.rejection("malformed", ET.ParseError, "unclosed token", PARTIAL)

    def test_missing_after_success(self) -> None:
        """A stale first report cannot serve the next command."""
        self.rejection("stale", verify.ENV.Incomplete, "JUnit capture", None)

    def test_secondary_failure(self) -> None:
        """Exclusive capture failure preserves the primary exit and the first writer."""
        error: Exception = self.rejection("collision", verify.ENV.Incomplete, "100", b"original writer", 100)
        self.assertIn("JUnit capture", error.__notes__[0])

    def test_interrupted(self) -> None:
        """Retain partial bytes when the supervisor raises without a command result."""
        self.rejection("interrupt", TimeoutError, "fixture interruption", PARTIAL, None)

    def test_changed_staging(self) -> None:
        """A post-run refusal must leave both raw artifacts available."""
        self.rejection("postcheck", ValueError, "Staged inputs changed", None)

    def test_filtered_cases(self) -> None:
        """An internally consistent XML report still needs every discovered case."""
        self.rejection("missing-filtered", ValueError, "JUnit inventory", None)

    def test_substituted_filtered_case(self) -> None:
        """Preserve the headcount and substitute one filtered identity."""
        self.rejection("wrong-filtered", ValueError, "JUnit inventory", None)

    def test_discovery_precedes_execution(self) -> None:
        """Never launch a test after wrong selection or failed discovery with plausible output."""
        cases: tuple[tuple[str, type[Exception], str], ...] = (
            ("wrong-selection", ValueError, "Unexpected discovered test set"),
            ("failed-discovery", verify.ENV.Incomplete, "73"),
            ("blocked-discovery", verify.ENV.Incomplete, "73"),
        )
        for fault, error, reason in cases:
            with self.subTest(fault=fault):
                self.output = self.output.with_name(fault)
                self.issued.clear()
                self.discovered.clear()
                with self.assertRaisesRegex(error, reason) as caught:
                    self.run_cli(fault)
                self.assertEqual(self.discovered, [FIRST, SECOND])
                self.assertEqual(list(self.issued), [FIRST])
                self.assertFalse((self.output / SECOND).exists())
                self.assertFalse((self.output / "replay-receipt.json").exists())
                if fault == "blocked-discovery":
                    self.assertIn("capture", caught.exception.__notes__[0])
                else:
                    saved: dict = json.loads((self.output / (SECOND + "-discovery.json")).read_bytes())
                    self.assertEqual(saved["exit_code"], 73 if fault == "failed-discovery" else 0)
                    self.check_manifest()

    def test_first_command_failure_stops_followers(self) -> None:
        """Retain the failed initial command without discovering a successor."""
        with self.assertRaisesRegex(verify.ENV.Incomplete, "100"):
            self.run_cli("failed-first")
        self.assertEqual(self.discovered, [FIRST])
        self.assertEqual(list(self.issued), [FIRST])
        self.assertEqual((self.output / FIRST / "junit.xml").read_bytes(), FAILED)
        self.assertFalse((self.output / "replay-receipt.json").exists())
        self.check_manifest()

    def test_previous_evidence_must_survive(self) -> None:
        """Loss or replacement during another group or final admission cannot yield a pass."""
        for fault in ("deleted", "altered", "replaced-result", "late", "late-manifest"):
            with self.subTest(fault=fault):
                self.output = self.output.with_name(fault)
                self.issued.clear()
                self.discovered.clear()
                with self.assertRaisesRegex(ValueError, "Retained evidence"):
                    self.run_cli(fault)
                self.assertIn(SECOND, self.issued)
                self.assertFalse(self.staging.exists())
                self.assertFalse((self.output / "replay-receipt.json").exists())

    def test_primary_survives_retention_failure(self) -> None:
        """Retain both the initiating exit and a fault in an earlier saved report."""
        with self.assertRaisesRegex(verify.ENV.Incomplete, "100") as caught:
            self.run_cli("combined-failure")
        self.assertIn("Retained evidence", caught.exception.__notes__[0])
        self.assertEqual((self.output / SECOND / "junit.xml").read_bytes(), FAILED)
        self.assertFalse((self.output / "replay-receipt.json").exists())

    def test_disk_reserve(self) -> None:
        """Stop before staging or running anything below the historical reserve."""
        with self.assertRaisesRegex(verify.ENV.Incomplete, "EXPORT_REPLAY_DISK_RESERVE"):
            self.run_cli("disk")
        self.assertEqual(self.discovered, [])
        self.assertEqual(list(self.output.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
