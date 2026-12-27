"""Controls for frozen metadata inputs and reviewed startup failures."""

from __future__ import annotations

from collections.abc import Callable
from copy import deepcopy
from hashlib import sha256
from importlib.machinery import ModuleSpec
from importlib.util import module_from_spec, spec_from_file_location
from io import StringIO
from itertools import product
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from types import ModuleType
import unittest


QUALIFICATION = Path(__file__).resolve().parent
# Unittest discovery adds this directory to sys.path. Load the isolated driver
# with standard-library typing rather than the sibling typing qualification tool.
discovery_path = sys.path
try:
    sys.path = [entry for entry in discovery_path if Path(entry).resolve() != QUALIFICATION]
    from typing import Any
    from unittest.mock import patch

    spec: ModuleSpec | None = spec_from_file_location("metadata_mutation_qualification", QUALIFICATION / "mutation.py")
    assert spec is not None and spec.loader is not None
    mutation: ModuleType = module_from_spec(spec)
    spec.loader.exec_module(mutation)

    spec = spec_from_file_location("metadata_runner", QUALIFICATION / "mutation_runner.py")
    assert spec is not None and spec.loader is not None
    mutation_runner: ModuleType = module_from_spec(spec)
    spec.loader.exec_module(mutation_runner)

    spec = spec_from_file_location("metadata_coverage_policy", QUALIFICATION / "coverage.py")
    assert spec is not None and spec.loader is not None
    coverage_policy: ModuleType = module_from_spec(spec)
    spec.loader.exec_module(coverage_policy)

    spec = spec_from_file_location("metadata_coverage_reconcile", QUALIFICATION / "coverage_reconcile.py")
    assert spec is not None and spec.loader is not None
    coverage_reconcile: ModuleType = module_from_spec(spec)
    spec.loader.exec_module(coverage_reconcile)
finally:
    sys.path = discovery_path

ENTRYPOINT = "metadata/pipeline/__main__.py"
CLI_TEST = "test_cli_contracts.CliContractTests.test_script_and_import_entrypoint_roles"
STAGE_TEST = "test_pipeline.MetadataCliTests.test_source_stage_is_the_default"
SCRIPT_ROLE = "isolated metadata script"
IMPORT_ROLE = "metadata package import"
RAW_OUTCOME = "startup-review-required"
STARTUP_KILL = "killed-application-startup"


def fixture_object(value: object) -> dict[str, object]:
    """Locate the mutable object to perturb in a controlled JSON fixture."""
    if type(value) is not dict or not all(type(key) is str for key in value):
        raise AssertionError("Expected a fixture object")
    return value


def fixture_entry(value: object) -> dict[str, object]:
    """A directed fault must change the sole recorded assertion or review."""
    if type(value) is not list or len(value) != 1:
        raise AssertionError("Expected exactly one fixture entry")
    return fixture_object(value[0])


class MutationCampaignAccountingTests(unittest.TestCase):
    def test_retained_baseline_binds_the_exact_admitted_bytes(self) -> None:
        directory: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="metadata-reuse-")))
        tests: Path = directory / "metadata/tests"
        tests.mkdir(parents=True)
        (tests / "test_probe.py").write_text(
            "import unittest\nclass Probe(unittest.TestCase):\n def test_ok(self): self.assertTrue(True)\n")
        execution: dict[str, object] = mutation.execute_tests(
            Path(sys.executable), directory, None, directory / "healthy", 10)
        candidate: dict[str, object] = {
            "sources": {"test_probe.py": sha256((tests / "test_probe.py").read_bytes()).hexdigest()},
            "manifest_sha256": "a" * 64, "runner_sha256": "b" * 64,
            "cosmic_ray": "8.7.0", "python": sys.version,
        }
        original: bytes = json.dumps(candidate).encode()
        healthy: bytes = json.dumps(execution).encode()
        identity: Path = directory / "candidate.json"
        baseline: Path = directory / "baseline.json"
        for label, left, right, refusal in (
            ("original", original, healthy, None),
            ("duplicate candidate", b'{"python": "wrong",' + original[1:], healthy, "Duplicate key"),
            ("duplicate status", original, b'{"timeout": true,' + healthy[1:], "Duplicate key"),
            ("nonfinite", original, b'{"extra": 1e999,' + healthy[1:], "Non-finite"),
            ("wrong shape", original, b'[]', "Expected a qualification record"),
            ("different runner", original.replace(b"b" * 64, b"c" * 64), healthy, "matches runner_sha256"),
            ("restored", original, healthy, None),
        ):
            with self.subTest(label=label):
                identity.write_bytes(left)
                baseline.write_bytes(right)
                if refusal is not None:
                    with self.assertRaisesRegex(ValueError, refusal):
                        mutation.retained_baseline(directory, candidate)
                    continue
                with patch.object(mutation, "read_context_bytes", wraps=mutation.read_context_bytes) as read:
                    result: dict[str, object]
                    receipt: dict[str, str]
                    result, receipt = mutation.retained_baseline(directory, candidate)
                self.assertEqual([call.args for call in read.call_args_list], [(identity,), (baseline,)])
                self.assertEqual(result, execution)
                observation: mutation.accounting.PassingBaseline = mutation.accounting.passing_baseline(result)
                self.assertEqual(observation.tests, ["test_probe.Probe.test_ok"])
                self.assertEqual(set(observation.durations), set(observation.tests))
                self.assertEqual(receipt, {"from": str(directory),
                                           "candidate_sha256": sha256(left).hexdigest(),
                                           "baseline_sha256": sha256(right).hexdigest()})
        with patch.object(mutation, "MAX_CONTEXT_REPORT_BYTES", len(healthy) - 1):
            with self.assertRaisesRegex(ValueError, "byte budget"):
                mutation.retained_baseline(directory, candidate)
        with self.assertRaisesRegex(ValueError, "complete suite did not pass"):
            mutation.accounting.passing_baseline(execution | {"exit": 7})
        report: object = execution["report"]
        if type(report) is not dict:
            self.fail("Runner did not produce a report")
        invalid: dict[str, object]
        for invalid in ({"elapsed": False}, {"test_durations": {}},
                        {"test_durations": {"test_probe.Probe.test_ok": -0.1}}):
            with self.subTest(invalid=invalid), self.assertRaisesRegex(ValueError, "suite timings"):
                mutation.accounting.passing_baseline(execution | {"report": report | invalid})

    def test_actual_report_exit_consistency_controls_complete_gate(self) -> None:
        directory: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="metadata-runner-exit-")))
        source: Path = directory / "source"
        tests: Path = source / "metadata/tests"
        tests.mkdir(parents=True)
        (tests / "test_runner_fixture.py").write_text(
            "import unittest\nclass RunnerFixture(unittest.TestCase):\n"
            " def test_healthy(self): self.assertTrue(True)\n"
            " def test_fault(self): self.assertTrue(False)\n")
        wrapper: Path = directory / "post-report-python"
        wrapper.write_text(
            f"#!{sys.executable}\nimport subprocess,sys\n"
            "code=subprocess.run([sys.executable,*sys.argv[1:]],check=False).returncode\n"
            "raise SystemExit(7 if code==0 else code)\n")
        wrapper.chmod(0o700)
        files: list[str] = sorted(mutation.CRITICAL_FILES)
        rows: list[dict[str, str]] = [{"id": str(index), "file": name}
                                      for index, name in enumerate(files)]
        detected: list[dict[str, str]] = [row | {"outcome": "killed-assertion"} for row in rows]
        extra: dict[str, str] = {"id": "extra", "file": files[0]}
        for label, python, method, exit_code, outcome, gate, adjusted in (
            ("assertion", Path(sys.executable), "test_fault", 1, "killed-assertion", True, 100.0),
            ("survivor", Path(sys.executable), "test_healthy", 0, "survived", False, 50.0),
            ("failed-runner", wrapper, "test_healthy", 7, "incomplete-runner-exit", False, 50.0),
            ("restored", Path(sys.executable), "test_fault", 1, "killed-assertion", True, 100.0),
        ):
            with self.subTest(label=label):
                execution: dict[str, Any] = mutation.execute_tests(
                    python, source, ["test_runner_fixture.RunnerFixture." + method], directory / label, 10)
                self.assertEqual(execution["exit"], exit_code)
                self.assertEqual(mutation.classify(execution), outcome)
                if label == "failed-runner":
                    self.assertIs(execution["report"]["successful"], True)
                summary: mutation.accounting.CampaignScore = mutation.campaign_scores(
                    rows + [extra], detected + [extra | {"outcome": outcome}], files, 95)
                self.assertIs(summary["gate_satisfied"], gate)
                self.assertEqual(summary["per_file"][files[0]]["adjusted_percent"], adjusted)

    def test_only_known_resolved_outcomes_can_close_complete_inventory(self) -> None:
        files: list[str] = sorted(mutation.CRITICAL_FILES)
        rows: list[dict[str, str]] = [{"id": str(index), "file": name}
                                      for index, name in enumerate(files)]
        detected: list[dict[str, str]] = [row | {"outcome": "killed-assertion"} for row in rows]
        extra: dict[str, str] = {"id": "extra", "file": files[0]}
        # With a single other detection, survival falls below the threshold.
        passing: set[str] = {"killed-assertion", "killed-behavior-error", "unviable-syntax", "unviable-no-change"}
        blocked: set[str] = {
            "survived", "killed-application-startup", "equivalent-reviewed", "unviable-driver-exception",
            "timed-out", "timed-out-test-child", "timed-out-import", "incomplete-runner-report",
            "incomplete-runner-exit", "incomplete-expected-failure-or-unexpected-success",
            "incomplete-skipped-tests", "unviable-test-import", "unviable-test-setup",
            "setup-review-required", "startup-review-required", "incomplete-source-cache-custody",
            "incomplete-fixture-anchor", "incomplete-invalid-reviewed-outcome",
            "incomplete-missing-reviewed-disposition", "incomplete-invalid-outcome",
        }
        self.assertEqual({status.value for status in mutation.accounting.Outcome}, passing | blocked)
        for status in sorted(passing | blocked | {"unviable-runner", "killed-future-status"}):
            gate: bool = status in passing
            with self.subTest(status=status):
                summary: mutation.accounting.CampaignScore = mutation.campaign_scores(
                    rows + [extra], detected + [extra | {"outcome": status}], files, 95)
                self.assertIs(summary["gate_satisfied"], gate)
        reviewed: mutation.accounting.CampaignScore = mutation.campaign_scores(
            rows + [extra], detected + [extra | {"outcome": "survived", "reviewed_outcome": "equivalent-reviewed"}],
            files, 95)
        self.assertIs(reviewed["gate_satisfied"], True)
        self.assertEqual(reviewed["per_file"][files[0]]["excluded_equivalent"], 1)
        mismatched: mutation.accounting.CampaignScore = mutation.campaign_scores(
            rows + [extra], detected + [extra | {"outcome": "unviable-runner", "reviewed_outcome": "equivalent-reviewed"}],
            files, 95)
        self.assertIs(mismatched["gate_satisfied"], False)
        self.assertIs(mutation.campaign_scores(rows, detected[:-1] + [detected[0]], files, 95)
                      ["gate_satisfied"], False)

    def test_unresolved_fixture_outcomes_block_gate_at_exact_minimum(self) -> None:
        files: list[str] = sorted(mutation.CRITICAL_FILES)
        target: str = files[0]
        rows: list[dict[str, str]] = [
            {"id": f"{name}-{index}", "file": name}
            for name in files for index in range(19 if name == target else 1)
        ]
        detected: list[dict[str, str]] = [row | {"outcome": "killed-assertion"} for row in rows]
        extra: dict[str, str] = {"id": "extra", "file": target}
        anchor: list[dict[str, str]] = [{"test": "test_lifecycle.PublicationFaultTests.test_anchor",
                                       "traceback": "AssertionError: fixture anchor"}]
        cases: tuple[tuple[str, dict[str, object], str, bool, float], ...] = (
            ("ordinary survivor", {"outcome": "survived"}, "survived", True, 95.0),
            ("timeout", {"outcome": "timed-out"}, "timed-out", False, 95.0),
            ("current unresolved", {"outcome": "incomplete-fixture-anchor"},
             "incomplete-fixture-anchor", False, 95.0),
            ("legacy flagged survivor", {"outcome": "survived", "fixture_only_unresolved": True},
             "incomplete-fixture-anchor", False, 95.0),
            ("legacy anchor then healthy", {"outcome": "survived", "fixture_anchor_failures": anchor},
             "incomplete-fixture-anchor", False, 95.0),
            ("legacy flagged review", {"outcome": "survived", "fixture_only_unresolved": True,
                                      "reviewed_outcome": "equivalent-reviewed"},
             "incomplete-fixture-anchor", False, 95.0),
            ("legacy anchor then review", {"outcome": "survived", "fixture_anchor_failures": anchor,
                                          "reviewed_outcome": "equivalent-reviewed"},
             "incomplete-fixture-anchor", False, 95.0),
            ("malformed legacy marker", {"outcome": "survived", "fixture_only_unresolved": 0},
             "incomplete-fixture-anchor", False, 95.0),
            ("malformed anchor record", {"outcome": "survived", "fixture_anchor_failures": None},
             "incomplete-fixture-anchor", False, 95.0),
            ("syntax before tests", {"outcome": "unviable-syntax", "fixture_anchor_failures": anchor},
             "incomplete-fixture-anchor", False, 95.0),
            ("no change before tests", {"outcome": "unviable-no-change", "fixture_anchor_failures": anchor},
             "incomplete-fixture-anchor", False, 95.0),
            ("actual later kill", {"outcome": "killed-assertion", "fixture_anchor_failures": anchor},
             "killed-assertion", True, 100.0),
            ("healthy legacy fields", {"outcome": "survived", "fixture_only_unresolved": False,
                                       "fixture_anchor_failures": []}, "survived", True, 95.0),
        )
        for label, result, classification, gate, adjusted in cases:
            with self.subTest(label=label):
                summary: mutation.accounting.CampaignScore = mutation.campaign_scores(
                    rows + [extra], detected + [extra | result], files, 95)
                field: mutation.accounting.FileScore = summary["per_file"][target]
                self.assertTrue(summary["complete_inventory_executed"])
                self.assertEqual(field["adjusted_percent"], adjusted)
                self.assertEqual(field["viable"], 20)
                self.assertEqual(field["excluded_equivalent"], 0)
                self.assertEqual(field["unresolved"], 0 if gate else 1)
                self.assertIn(classification, field["reviewed_outcomes"])
                self.assertIs(summary["gate_satisfied"], gate)

    def test_accounting_uses_only_the_drivers_sibling_source(self) -> None:
        spec: ModuleSpec | None = spec_from_file_location("mutation_isolated", QUALIFICATION / "mutation.py")
        assert spec is not None and spec.loader is not None
        driver: ModuleType = module_from_spec(spec)
        original_path: list[str] = list(sys.path)
        with patch.dict(sys.modules, {"nevrotick_mutation_accounting": object(), "mutation_accounting": object()}):
            spec.loader.exec_module(driver)
            self.assertEqual(sys.path, original_path)
            source: Path = QUALIFICATION / "mutation_accounting.py"
            self.assertEqual(Path(driver.accounting.__file__), source)
            self.assertEqual(driver.ACCOUNTING_SHA256, sha256(source.read_bytes()).hexdigest())
            self.assertEqual(driver.classify(startup_record()["startup_cli_positive"]), "killed-assertion")

    def test_verified_execution_requires_real_failure_evidence(self) -> None:
        execution: dict[str, object] = startup_record()["startup_cli_positive"]
        report: dict[str, object] = fixture_object(execution["report"])
        self.assertEqual(mutation.classify(execution), "killed-assertion")
        for change in (
            {"discovered_ids": [STAGE_TEST]}, {"executed_ids": []},
            {"failures": [{"test": STAGE_TEST, "traceback": "AssertionError"}]},
            {"failures": [{"test": CLI_TEST, "traceback": ""}]},
            {"errors": [None]}, {"failures": [True]},
            {"failures": [], "errors": [{"test": STAGE_TEST, "traceback": "ValueError"}]},
        ):
            with self.subTest(change=change):
                self.assertEqual(mutation.classify(execution | {"report": report | change}),
                                 "incomplete-runner-report")
        # unittest attributes a subtest failure to the executed parent test.
        fixture_entry(report["failures"])["test"] = CLI_TEST + " (input=1)"
        self.assertEqual(mutation.classify(execution), "killed-assertion")

    def test_recorded_instance_fixtures_do_not_count_as_test_body_detections(self) -> None:
        class Probe(unittest.TestCase):
            def setUp(self) -> None:
                if phase == "setup":
                    raise OSError("fixture")
                if phase == "cleanup":
                    self.addCleanup(self.release)
                if phase == "builtin":
                    self.addCleanup(int, "invalid")

            def tearDown(self) -> None:
                if phase == "teardown":
                    self.fail("fixture")

            def release(self) -> None:
                raise OSError("cleanup")

            def test_body(self) -> None:
                if phase == "assertion":
                    self.fail("setUp text in an ordinary assertion")
                if phase == "error":
                    raise ValueError("changed behavior")
                if phase in ("subtest", "suberror"):
                    with self.subTest("label", phase=phase):
                        if phase == "suberror":
                            raise ValueError("changed behavior")
                        self.fail("changed behavior")

        for phase, expected in (
            ("setup", "unviable-test-setup"), ("teardown", "unviable-test-setup"),
            ("cleanup", "unviable-test-setup"), ("builtin", "unviable-test-setup"),
            ("assertion", "killed-assertion"), ("error", "killed-behavior-error"),
            ("subtest", "killed-assertion"), ("suberror", "killed-behavior-error"),
        ):
            with self.subTest(phase=phase):
                case: Probe = Probe("test_body")
                result: mutation_runner.RecordingResult = unittest.TextTestRunner(
                    stream=StringIO(), verbosity=2, failfast=True, resultclass=mutation_runner.RecordingResult).run(case)
                self.assertEqual(result.testsRun, 1)
                self.assertEqual(result.executed_ids, [case.id()])
                self.assertEqual(len(result.errors) + len(result.failures), 1)
                execution: dict[str, object] = startup_record(test=case.id())["startup_cli_positive"]
                fixture_object(execution["report"]).update(
                    run=result.testsRun, executed_ids=result.executed_ids, successful=result.wasSuccessful(),
                    failures=[{"test": test.id(), "traceback": trace} for test, trace in result.failures],
                    errors=[{"test": test.id(), "traceback": trace} for test, trace in result.errors],
                )
                self.assertEqual(mutation.classify(execution), expected)

    def test_retry_observes_requested_test_and_original_deadline(self) -> None:
        anchor: str = "test_lifecycle.PublicationFaultTests.test_anchor"
        refusal: dict[str, object] = startup_record(test=anchor)["startup_cli_positive"]
        report: dict[str, object] = fixture_object(refusal["report"])
        report.update(discovered=2, discovered_ids=[anchor, CLI_TEST])
        assertion: dict[str, object] = fixture_entry(report["failures"])
        trace: object = assertion["traceback"]
        if type(trace) is not str:
            self.fail("Missing fixture traceback")
        assertion["traceback"] = trace + "self.assertEqual(text.count(marker), 1)"
        for name, now, expected in (
            (CLI_TEST, 9.0, "killed-assertion"),
            (STAGE_TEST, 9.0, "incomplete-runner-report"),
            (CLI_TEST, 10.0, "timed-out"),
        ):
            with self.subTest(name=name, now=now):
                detection: dict[str, object] = startup_record(test=name)["startup_cli_positive"]
                with patch.object(mutation, "execute_tests", side_effect=[refusal, detection]) as execute, \
                        patch.object(mutation.time, "monotonic", side_effect=[1.0, now]):
                    result: mutation.accounting.Outcome
                    runs: list[dict[str, object]]
                    anchors: list[mutation.accounting.Failure]
                    result, runs, anchors = mutation.execute_variant_tests(
                        Path(sys.executable), Path("."), None, [anchor, CLI_TEST], Path("."), 10.0, 0.0)
                self.assertEqual(result, expected)
                self.assertEqual(json.loads(json.dumps(result)), expected)
                self.assertEqual(runs, [refusal, detection] if now < 10 else [refusal])
                self.assertEqual(anchors, report["failures"])
                self.assertEqual([(call.args[2], call.args[4]) for call in execute.call_args_list],
                                 [(None, 9.0), ([CLI_TEST], 1.0)] if now < 10 else [(None, 9.0)])

    def test_score_boundary_rejects_malformed_evidence_and_empty_scope(self) -> None:
        with self.subTest(case="empty"):
            self.assertFalse(mutation.campaign_scores([], [], [], 95)["gate_satisfied"])
        rows: list[dict[str, str]] = [{"file": ENTRYPOINT, "id": str(i)} for i in range(21)]
        results: list[dict[str, str]] = [row | {"outcome": "killed-assertion"} for row in rows[:-1]]
        summary: mutation.accounting.CampaignScore
        for killed, gate in ((18, False), (19, True), (20, True)):
            with self.subTest(killed=killed):
                summary = mutation.campaign_scores(
                    rows[:killed + 1], results[:killed] + [rows[killed] | {"outcome": "survived"}], [ENTRYPOINT], 95)
                self.assertIs(summary["gate_satisfied"], gate)
        for change in ({}, {"outcome": None}, {"outcome": []},
                       {"outcome": "killed-assertion", "fixture_anchor_failures": [None]},
                       {"outcome": "survived", "reviewed_outcome": []},
                       {"outcome": "killed-application-startup"}, {"outcome": "equivalent-reviewed"}):
            with self.subTest(change=change):
                summary = mutation.campaign_scores(rows, results + [rows[-1] | change], [ENTRYPOINT], 95)
                self.assertFalse(summary["gate_satisfied"])
                self.assertEqual(summary["per_file"][ENTRYPOINT]["unresolved"], 1)
                self.assertEqual(summary["per_file"][ENTRYPOINT]["viable"], 21)

    def test_fixture_anchor_retry_retains_actual_unresolved_or_detected_outcome(self) -> None:
        directory: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="metadata-fixture-anchor-")))
        worker: Path = directory / "source"
        tests: Path = worker / "metadata/tests"
        tests.mkdir(parents=True)
        (tests / "test_lifecycle.py").write_text(
            "import unittest\nclass PublicationFaultTests(unittest.TestCase):\n"
            " def test_anchor(self):\n"
            "  text = ''\n  marker = 'expected'\n"
            "  self.assertEqual(text.count(marker), 1)\n"
            " def test_healthy(self): self.assertTrue(True)\n"
            " def test_real_detection(self): self.assertEqual(1, 2)\n", encoding="utf-8")
        prefix: str = "test_lifecycle.PublicationFaultTests."
        anchor: str = prefix + "test_anchor"
        healthy: str = prefix + "test_healthy"
        detected: str = prefix + "test_real_detection"
        cases: tuple[tuple[str, list[str] | None, str, list[list[str]], int], ...] = (
            ("ordinary", [healthy], "survived", [[healthy]], 0),
            ("anchor-only", [anchor], "incomplete-fixture-anchor", [[anchor]], 1),
            ("anchor-then-healthy", [anchor, healthy], "incomplete-fixture-anchor", [[anchor], [healthy]], 1),
            ("anchor-then-detected", [anchor, detected], "killed-assertion", [[anchor], [detected]], 1),
            ("whole-suite", None, "killed-assertion", [[anchor], [healthy, detected]], 1),
        )
        rows: list[dict[str, str]] = [{"id": str(index), "file": ENTRYPOINT} for index in range(20)]
        kills: list[dict[str, str]] = [row | {"outcome": "killed-assertion"} for row in rows[:-1]]
        for label, names, expected, executed, anchor_count in cases:
            with self.subTest(label=label):
                output: Path = directory / label
                output.mkdir()
                outcome: mutation.accounting.Outcome
                runs: list[dict[str, Any]]
                failures: list[mutation.accounting.Failure]
                outcome, runs, failures = mutation.execute_variant_tests(
                    Path(sys.executable), worker, names, [anchor, healthy, detected],
                    output, 10.0, time.monotonic())
                self.assertEqual(outcome, expected)
                self.assertEqual([run["report"]["executed_ids"] for run in runs], executed)
                self.assertEqual(len(failures), anchor_count)
                if anchor_count:
                    self.assertTrue(mutation.fixture_anchor_failure(runs[0]))
                    self.assertEqual(failures[0]["test"], anchor)
                    self.assertIn("self.assertEqual(text.count(marker), 1)", failures[0]["traceback"])
                if len(runs) == 2:
                    self.assertFalse(mutation.fixture_anchor_failure(runs[1]))
                score: mutation.accounting.CampaignScore = mutation.campaign_scores(rows, kills + [rows[-1] | {
                    "outcome": outcome, "fixture_anchor_failures": failures,
                }], [ENTRYPOINT], 95)
                self.assertIs(score["gate_satisfied"], expected != "incomplete-fixture-anchor")


def startup_record(file: str = ENTRYPOINT, test: str = CLI_TEST,
                   role: str = SCRIPT_ROLE) -> dict[str, Any]:
    """Construct the original failure and a completed supplemental assertion."""
    return {
        "id": "startup-mutant",
        "file": file,
        "mutant_sha256": sha256(b"fixture mutant").hexdigest(),
        "outcome": RAW_OUTCOME,
        "import": {"exit": 1, "timeout": False, "elapsed": 0.1},
        "startup_cli_positive": {
            "timeout": False,
            "exit": 1,
            "report": {
                "discovered": 1,
                "discovered_ids": [test],
                "run": 1,
                "executed_ids": [test],
                "failures": [{"test": test, "traceback": (
                    'Traceback (most recent call last):\n'
                    f'  File "{test.partition(".")[0]}.py", line 36, in {test.rpartition(".")[2]}\n'
                    f"AssertionError: 1 != 0 : {role}\n"
                )}],
                "errors": [],
                "skipped": [],
                "expected_failures": [],
                "unexpected_successes": [],
                "successful": False,
            },
        },
    }


class StartupReviewTests(unittest.TestCase):
    def setUp(self) -> None:
        self.directory = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-startup-review-")))
        self.worker = self.directory / "worker"
        self.prior_path = self.directory / "outcomes" / "startup-mutant" / "outcome.json"
        self.prior_path.parent.mkdir(parents=True)
        self.review_path = self.directory / "review.json"

    def apply_review(self, observed: dict[str, Any], prior: dict[str, Any]) -> list[dict[str, Any]]:
        source = b"reviewed fixture source\n"
        evidence = json.dumps(prior).encode()
        self.prior_path.write_bytes(evidence)
        self.review_path.write_text(json.dumps({
            "independent_review": "fixture reviewer",
            "evidence": str(self.directory),
            "source_sha256": sha256(source).hexdigest(),
            "startup_semantic_kills": [{
                "id": prior["id"],
                "mutant_sha256": prior["mutant_sha256"],
                "outcome_sha256": sha256(evidence).hexdigest(),
                "raw_outcome": RAW_OUTCOME,
                "argument": "The selected startup role failed its actual assertion.",
            }],
        }), encoding="utf-8")
        return mutation.apply_reviews([observed], {observed["file"]: source}, [self.review_path])

    def test_matching_startup_role_and_source_stage_receive_credit(self) -> None:
        for file, test, role in (
            (ENTRYPOINT, CLI_TEST, SCRIPT_ROLE),
            (ENTRYPOINT, CLI_TEST, IMPORT_ROLE),
            ("metadata/pipeline/fields.py", STAGE_TEST, "source stage"),
        ):
            with self.subTest(file=file, role=role):
                prior = startup_record(file, test, role)
                observed = deepcopy(prior)
                probe = observed.pop("startup_cli_positive")
                with patch.object(mutation, "execute_tests", return_value=probe) as execute:
                    mutation.record_startup_probe(observed, Path(sys.executable), self.worker,
                                                  self.directory, 2.0)
                execute.assert_called_once_with(
                    Path(sys.executable), self.worker, [test], self.directory / "startup-cli-positive", 2.0
                )
                self.assertEqual(observed["startup_cli_positive"], probe)
                self.assertEqual(observed["startup_probe_classification"], "killed-assertion")
                accepted = self.apply_review(observed, prior)
                self.assertEqual([(entry["id"], entry["decision"]) for entry in accepted],
                                 [(prior["id"], STARTUP_KILL)])
                self.assertEqual(observed["outcome"], RAW_OUTCOME)
                self.assertEqual(observed["reviewed_outcome"], STARTUP_KILL)
                summary: mutation.accounting.CampaignScore = mutation.campaign_scores(
                    [{"file": file, "id": prior["id"]}], [observed], [file], 95)
                self.assertTrue(summary["gate_satisfied"])
                self.assertEqual(summary["per_file"][file]["outcomes"], {RAW_OUTCOME: 1})
                self.assertEqual(summary["per_file"][file]["reviewed_outcomes"], {STARTUP_KILL: 1})

    def test_embedded_import_diagnostic_needs_the_exact_paired_cli_assertion(self) -> None:
        for role, diagnostic in ((SCRIPT_ROLE, "ModuleNotFoundError: No module named 'metadata'"),
                                 (IMPORT_ROLE, "ImportError: cannot import name 'Metadata'")):
            message: str = (f"{role}: Traceback (most recent call last):\n"
                            f'  File "__main__.py", line 17, in <module>\n{diagnostic}')
            prior: dict[str, object] = startup_record(role=message)
            with self.subTest(role=role, case="paired"):
                observed: dict[str, object] = deepcopy(prior)
                probe: dict[str, object] = fixture_object(observed["startup_cli_positive"])
                self.assertEqual(mutation.classify(probe), RAW_OUTCOME)
                self.assertFalse(mutation.campaign_scores([observed], [observed], [ENTRYPOINT], 95)["gate_satisfied"])
                self.apply_review(observed, prior)
                self.assertEqual(observed["outcome"], RAW_OUTCOME)
                self.assertEqual(observed["reviewed_outcome"], STARTUP_KILL)
            faults: tuple[str, ...] = ("error", "non-assertion", "subtest", "timeout", "other role")
            for side, fault in product(("prior", "replay"), faults):
                with self.subTest(role=role, side=side, fault=fault):
                    retained: dict[str, object]
                    retained, observed = deepcopy(prior), deepcopy(prior)
                    probe = fixture_object((retained if side == "prior" else observed)["startup_cli_positive"])
                    report: dict[str, object] = fixture_object(probe["report"])
                    failure: dict[str, object] = fixture_entry(report["failures"])
                    trace: object = failure["traceback"]
                    if type(trace) is not str:
                        self.fail("Missing startup traceback")
                    if fault in ("error", "non-assertion"):
                        failure["traceback"] = trace.replace("AssertionError:", "ImportError:")
                        if fault == "error":
                            report["errors"], report["failures"] = [failure], []
                            self.assertEqual(mutation.classify(probe), RAW_OUTCOME)
                            self.assertIsNone(mutation.accounting.inspect_execution(probe).failure)
                    elif fault == "subtest":
                        self.assertEqual(failure["test"], CLI_TEST)
                        failure["test"] = CLI_TEST + " (input=1)"
                        self.assertIsNone(mutation.accounting.inspect_execution(probe).failure)
                    elif fault == "timeout":
                        failure["traceback"] = trace + "TimeoutError: child"
                    else:
                        other: str = SCRIPT_ROLE if role == IMPORT_ROLE else IMPORT_ROLE
                        failure["traceback"] = trace.replace(role, other)
                    with self.assertRaises(ValueError):
                        self.apply_review(observed, retained)
                    self.assertNotIn("reviewed_outcome", observed)

    def test_source_stage_requires_the_prior_selected_assertion(self) -> None:
        baseline: dict[str, object] = startup_record("metadata/pipeline/fields.py", STAGE_TEST, "source stage")
        for fault in ("missing", "wrong test", "fixture", "error"):
            with self.subTest(fault=fault):
                prior: dict[str, object]
                observed: dict[str, object]
                prior, observed = deepcopy(baseline), deepcopy(baseline)
                probe: dict[str, object] = fixture_object(prior["startup_cli_positive"])
                report: dict[str, object] = fixture_object(probe["report"])
                if fault == "missing":
                    del prior["startup_cli_positive"]
                elif fault == "wrong test":
                    prior["startup_cli_positive"] = startup_record()["startup_cli_positive"]
                elif fault == "fixture":
                    failure: dict[str, object] = fixture_entry(report["failures"])
                    trace: object = failure["traceback"]
                    if type(trace) is not str:
                        self.fail("Missing source-stage traceback")
                    failure["traceback"] = trace.replace(STAGE_TEST.rpartition(".")[2], "setUp")
                else:
                    report["errors"], report["failures"] = report["failures"], []
                with self.assertRaisesRegex(ValueError, "actual CLI positive assertion"):
                    self.apply_review(observed, prior)
                self.assertNotIn("reviewed_outcome", observed)

    def test_review_claims_require_nonblank_text(self) -> None:
        prior: dict[str, object] = startup_record()
        self.apply_review(deepcopy(prior), prior)
        review: dict[str, object] = fixture_object(json.loads(self.review_path.read_bytes()))
        for key, value in product(("independent_review", "argument"), (True, ["claim"], " \t")):
            with self.subTest(key=key, value=value):
                observed: dict[str, object] = deepcopy(prior)
                changed: dict[str, object] = deepcopy(review)
                target: dict[str, object] = (changed if key == "independent_review"
                                             else fixture_entry(changed["startup_semantic_kills"]))
                target[key] = value
                self.review_path.write_text(json.dumps(changed))
                with self.assertRaises(ValueError):
                    mutation.apply_reviews([observed], {ENTRYPOINT: b"reviewed fixture source\n"}, [self.review_path])
                self.assertNotIn("reviewed_outcome", observed)

    def test_unresolved_fixture_survivor_cannot_be_reviewed_as_equivalent(self) -> None:
        source: bytes = b"reviewed fixture source\n"
        base: dict[str, Any] = {
            "id": "startup-mutant", "file": ENTRYPOINT,
            "mutant_sha256": sha256(b"fixture mutant").hexdigest(), "outcome": "survived",
        }
        anchors: list[dict[str, str]] = [{"test": "test_lifecycle.PublicationFaultTests.test_anchor",
                                         "traceback": "AssertionError: fixture anchor"}]
        for change in ({"fixture_only_unresolved": True}, {"fixture_anchor_failures": anchors}):
            for side in ("observed", "prior", "ordinary", "invalid rationale"):
                with self.subTest(change=change, side=side):
                    observed: dict[str, Any] = base | (change if side == "observed" else {})
                    prior: dict[str, Any] = base | (change if side == "prior" else {})
                    evidence: bytes = json.dumps(prior).encode()
                    self.prior_path.write_bytes(evidence)
                    self.review_path.write_text(json.dumps({
                        "independent_review": "fixture reviewer",
                        "evidence": str(self.directory),
                        "source_sha256": sha256(source).hexdigest(),
                        "equivalent_survivors": [{
                            "id": prior["id"], "mutant_sha256": prior["mutant_sha256"],
                            "outcome_sha256": sha256(evidence).hexdigest(), "raw_outcome": "survived",
                            "argument": "Independent comparison establishes equivalent behavior.",
                            "invalidation": "A changed source requires review.",
                        }],
                    }), encoding="utf-8")
                    if side == "invalid rationale":
                        review: dict[str, object] = fixture_object(json.loads(self.review_path.read_bytes()))
                        for value in (True, {"claim": True}, " \t"):
                            with self.subTest(invalidation=value):
                                fixture_entry(review["equivalent_survivors"])["invalidation"] = value
                                self.review_path.write_text(json.dumps(review))
                                with self.assertRaises(ValueError):
                                    mutation.apply_reviews([observed], {ENTRYPOINT: source}, [self.review_path])
                                self.assertNotIn("reviewed_outcome", observed)
                    elif side == "ordinary":
                        accepted: list[dict[str, Any]] = mutation.apply_reviews(
                            [observed], {ENTRYPOINT: source}, [self.review_path])
                        self.assertEqual(len(accepted), 1)
                        self.assertEqual(observed["reviewed_outcome"], "equivalent-reviewed")
                    else:
                        with self.assertRaisesRegex(ValueError, "Unresolved fixture-anchor outcome"):
                            mutation.apply_reviews([observed], {ENTRYPOINT: source}, [self.review_path])
                        self.assertNotIn("reviewed_outcome", observed)

    def test_only_exact_unambiguous_retained_evidence_can_support_review(self) -> None:
        observed: dict[str, object] = startup_record()
        with self.assertRaisesRegex(ValueError, "Independent outcome identity mismatch"):
            self.apply_review(observed, startup_record(file="metadata/pipeline/fields.py"))
        self.assertNotIn("reviewed_outcome", observed)
        raw: bytes = json.dumps(startup_record()).encode()
        duplicate: bytes = b'{"fixture_only_unresolved":true,"fixture_only_unresolved":false,' + raw[1:]
        self.prior_path.write_bytes(duplicate)
        review: dict[str, object] = fixture_object(json.loads(self.review_path.read_bytes()))
        fixture_entry(review["startup_semantic_kills"])["outcome_sha256"] = sha256(duplicate).hexdigest()
        self.review_path.write_text(json.dumps(review))
        with self.assertRaisesRegex(ValueError, "Duplicate key"):
            mutation.apply_reviews([observed], {ENTRYPOINT: b"reviewed fixture source\n"}, [self.review_path])
        self.assertNotIn("reviewed_outcome", observed)
        with patch.object(mutation, "MAX_CONTEXT_REPORT_BYTES", len(duplicate)):
            self.assertEqual(mutation.read_context_bytes(self.prior_path), duplicate)
            self.prior_path.write_bytes(duplicate + b" ")
            with self.assertRaisesRegex(ValueError, "byte budget"):
                mutation.read_context_bytes(self.prior_path)

    def test_malformed_retained_anchor_blocks_startup_promotion(self) -> None:
        for target in ("reviewed", "replayed"):
            with self.subTest(target=target):
                prior = startup_record()
                observed = deepcopy(prior)
                record = prior if target == "reviewed" else observed
                record["fixture_anchor_failures"] = [{}]
                with self.assertRaisesRegex(ValueError, "Unresolved fixture-anchor outcome"):
                    self.apply_review(observed, prior)
                self.assertNotIn("reviewed_outcome", observed)

    def test_timeout_and_non_assertion_exits_receive_no_credit(self) -> None:
        changes = ({"timeout": True}, {"exit": 0}, {"exit": -9}, {"exit": True})
        for target, change in product(("reviewed", "replayed"), changes):
            with self.subTest(target=target, change=change):
                prior = startup_record()
                observed = deepcopy(prior)
                record = prior if target == "reviewed" else observed
                record["startup_cli_positive"].update(change)
                with self.assertRaisesRegex(ValueError, "needs its actual CLI positive assertion"):
                    self.apply_review(observed, prior)
                self.assertNotIn("reviewed_outcome", observed)

    def test_wrong_test_and_conflicting_probe_results_receive_no_credit(self) -> None:
        failure = {"test": CLI_TEST, "traceback": f"AssertionError: {SCRIPT_ROLE}"}
        changes = (
            {"run": 2}, {"run": True}, {"discovered_ids": [STAGE_TEST]},
            {"successful": True}, {"unexpected_successes": [CLI_TEST]},
            {"executed_ids": [STAGE_TEST]},
            {"failures": [{"test": STAGE_TEST, "traceback": failure["traceback"]}]},
            {"failures": [failure, failure]},
            {"errors": [{"test": CLI_TEST, "traceback": "OSError: unrelated cleanup"}]},
            {"skipped": [{"test": CLI_TEST, "reason": "supplemental assertion did not run"}]},
        )
        for target, change in product(("reviewed", "replayed"), changes):
            with self.subTest(target=target, change=change):
                prior = startup_record()
                observed = deepcopy(prior)
                record = prior if target == "reviewed" else observed
                record["startup_cli_positive"]["report"].update(change)
                with self.assertRaisesRegex(ValueError, "needs its actual CLI positive assertion"):
                    self.apply_review(observed, prior)
                self.assertNotIn("reviewed_outcome", observed)

    def test_different_or_ambiguous_startup_roles_receive_no_credit(self) -> None:
        both_roles = f"{SCRIPT_ROLE} and {IMPORT_ROLE}"
        for reviewed_role, replayed_role in (
            (SCRIPT_ROLE, IMPORT_ROLE),
            (SCRIPT_ROLE, both_roles),
            (both_roles, both_roles),
            ("unspecified startup", "unspecified startup"),
        ):
            with self.subTest(reviewed=reviewed_role, replayed=replayed_role):
                observed = startup_record(role=replayed_role)
                with self.assertRaisesRegex(ValueError, "startup failure roles differ"):
                    self.apply_review(observed, startup_record(role=reviewed_role))
                self.assertNotIn("reviewed_outcome", observed)

    def test_supplemental_execution_error_retains_original_failure(self) -> None:
        prior = startup_record()
        for error in (OSError("worker unavailable"), ValueError("probe report unreadable")):
            with self.subTest(error=type(error).__name__):
                observed = deepcopy(prior)
                del observed["startup_cli_positive"]
                original = deepcopy(observed)
                with patch.object(mutation, "execute_tests", side_effect=error):
                    mutation.record_startup_probe(observed, Path(sys.executable), self.worker,
                                                  self.directory, 2.0)
                self.assertEqual(observed, original | {"startup_probe_failure": repr(error)})
                with self.assertRaisesRegex(ValueError, "needs its actual CLI positive assertion"):
                    self.apply_review(observed, prior)
                self.assertNotIn("reviewed_outcome", observed)


SIGNING_SUPPORT = (
    "metadata/check_signed_event_resource.py",
    "metadata/event_resource_pe.py",
)
SIGNING_METHODS = [
    "test_event_resource_signing.EventResourceSigningTests." + name for name in (
        "test_exact_layout_and_separate_unsigned_reader",
        "test_repinning_a_different_image_cannot_substitute_resource_or_header_bytes",
        "test_table_must_match_the_exact_appended_extent_and_entry",
        "test_direct_consumer_requires_plain_digest_strings",
        "test_actual_cli_uses_both_independent_pins_and_refuses_a_link",
    )
]


class ToolBoundaryReached(Exception):
    """Stop before an unstaged external coverage or mutation tool is called."""


class FrozenInputTests(unittest.TestCase):
    def setUp(self) -> None:
        self.directory = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="metadata-frozen-inputs-")))
        self.repository = QUALIFICATION.parents[1]
        self.manifest = json.loads((QUALIFICATION / "manifest.json").read_text())
        self.root = self.directory / "source"
        expected_names: set[str] = (
            set(self.manifest["source_modules"])
            | set(self.manifest["input_files"])
            | set(SIGNING_SUPPORT)
            | {path.relative_to(self.repository).as_posix()
               for path in (self.repository / "metadata/tests").rglob("*.py")}
            | {"docs/supporting-reviews/windows-service-metadata-catalogue.md"}
        )
        self.expected: dict[str, bytes] = {name: (self.repository / name).read_bytes() for name in expected_names}
        self.expected_hashes: dict[str, str] = {name: sha256(raw).hexdigest() for name, raw in self.expected.items()}
        mutation.copy_source(self.root, self.expected)
        self.root.chmod(0o700)
        self.manifest_path = self.root / "metadata/qualification/manifest.json"
        self.manifest_path.parent.mkdir()
        self.manifest_path.write_text(json.dumps(self.manifest))
        self.measurement = self.directory / "coverage"
        self.input_binding_path = self.measurement / "binding.json"
        self.binding_path = self.measurement / "context-binding.json"
        self.contexts_path = self.directory / "contexts.json"
        self.contexts_path.write_text(json.dumps({SIGNING_METHODS[0]: {ENTRYPOINT: [1]}}))
        self.test_result_path = self.directory / "test-result.json"
        names: list[str] = [SIGNING_METHODS[0], CLI_TEST]
        self.test_result_path.write_text(json.dumps({
            "successful": True, "discovered": len(names), "tests_run": len(names),
            "failures": 0, "errors": 0, "skipped": 0, "expected_failures": 0, "unexpected_successes": 0,
            "test_durations": {name: 0.1 for name in names},
            "discovered_ids": names, "executed_ids": names,
        }))

    def capture_binding(self) -> dict[str, Any]:
        # The real collector writes its binding before invoking the wheel tool.
        with patch.object(coverage_policy, "ROOT", self.root), patch.object(sys, "argv", [
            "coverage.py", "--python", sys.executable, "--wheel", str(self.directory / "unused.whl"),
            "--output", str(self.measurement),
        ]), patch.object(coverage_policy.subprocess, "check_output", side_effect=ToolBoundaryReached):
            with self.assertRaises(ToolBoundaryReached):
                coverage_policy.main()
        original: dict[str, object] = json.loads(self.input_binding_path.read_bytes())
        coverage_policy.write_context_binding(self.binding_path, original,
                                              sha256(self.input_binding_path.read_bytes()).hexdigest(),
                                              self.contexts_path, self.test_result_path)
        return json.loads(self.binding_path.read_text())

    def mutation_entry(self, output: Path, refused: str | None = None) -> None:
        # Only tool prerequisites and the would-be generator are substituted.
        # The actual driver's snapshot, context admission and frozen copy run.
        with patch.object(mutation, "ROOT", self.root), patch.object(sys, "argv", [
            "mutation.py", "--output", str(output), "--contexts", str(self.contexts_path),
            "--context-binding", str(self.binding_path), "--baseline-only",
        ]), patch.object(mutation.importlib.metadata, "version", return_value="8.7.0"), \
                patch.object(mutation, "self_controls"), \
                patch.object(mutation, "enumerate_mutants", side_effect=ToolBoundaryReached) as enumerate_mutants, \
                patch.object(mutation, "execute_tests") as execute_tests:
            if refused is None:
                with self.assertRaises(ToolBoundaryReached):
                    mutation.main()
                enumerate_mutants.assert_called_once_with(output / "frozen", self.manifest["critical_files"])
            else:
                with self.assertRaisesRegex(ValueError, refused):
                    mutation.main()
                enumerate_mutants.assert_not_called()
                self.assertFalse((output / "frozen").exists())
                self.assertFalse((output / "selection-source.json").exists())
            execute_tests.assert_not_called()

    def test_complete_snapshot_runs_all_five_real_signing_methods(self) -> None:
        binding = self.capture_binding()
        self.assertEqual(set(self.manifest["test_support_files"]), set(SIGNING_SUPPORT))
        self.assertEqual(len(binding["source_hashes"]), 8)
        self.assertEqual(len(self.manifest["critical_files"]), 6)
        self.assertEqual(len(self.manifest["security_modules"]), 5)
        self.assertEqual((self.manifest["minimum_executable_line_percent"],
                          self.manifest["minimum_adjusted_mutation_percent"]), (90, 95))
        self.assertEqual({name: binding["candidate_hashes"][name] for name in self.expected}, self.expected_hashes)
        # Genuine coverage bindings contain extra qualification paths.
        self.assertIn("metadata/qualification/manifest.json", binding["candidate_hashes"])
        output = self.directory / "mutation"
        self.mutation_entry(output)
        candidate: dict[str, object] = json.loads((output / "candidate.json").read_bytes())
        for key, name in (("driver_sha256", "mutation.py"), ("runner_sha256", "mutation_runner.py"),
                          ("accounting_sha256", "mutation_accounting.py")):
            self.assertEqual(candidate[key], sha256((QUALIFICATION / name).read_bytes()).hexdigest())
        frozen = output / "frozen"
        self.assertEqual({path.relative_to(frozen).as_posix(): path.read_bytes()
                          for path in frozen.rglob("*") if path.is_file()}, self.expected)
        self.assertEqual(json.loads((output / "selection-source.json").read_text())["snapshot_hashes"],
                         self.expected_hashes)
        result = mutation.execute_tests(Path(sys.executable), frozen, SIGNING_METHODS,
                                        self.directory / "signing-tests", 30)
        self.assertEqual(mutation.classify(result), "survived", result)
        self.assertEqual(result["report"]["discovered_ids"], SIGNING_METHODS)
        self.assertEqual(result["report"]["executed_ids"], SIGNING_METHODS)
        self.assertEqual(result["report"]["run"], 5)

    def test_each_missing_support_role_or_file_refuses_before_enumeration(self) -> None:
        self.capture_binding()
        for index, support in enumerate(SIGNING_SUPPORT):
            with self.subTest(support=support, fault="role"):
                reduced = self.manifest | {"test_support_files": [
                    name for name in SIGNING_SUPPORT if name != support
                ]}
                with self.assertRaisesRegex(ValueError, "manifest-required-scope-mismatch:test_support_files"):
                    coverage_policy.admit_manifest(reduced)
                self.manifest_path.write_text(json.dumps(reduced))
                self.mutation_entry(self.directory / f"omitted-role-{index}", "test_support_files")
                self.manifest_path.write_text(json.dumps(self.manifest))
            with self.subTest(support=support, fault="file"):
                path = self.root / support
                path.unlink()
                self.mutation_entry(self.directory / f"omitted-file-{index}", support)
                path.write_bytes(self.expected[support])
            with self.subTest(support=support, fault="changed-file"):
                path.write_bytes(self.expected[support] + b"\n")
                self.mutation_entry(self.directory / f"changed-file-{index}", support)
                path.write_bytes(self.expected[support])
        self.mutation_entry(self.directory / "restored")

    def test_each_frozen_candidate_hash_is_required(self) -> None:
        original = self.capture_binding()
        for index, name in enumerate(sorted(self.expected)):
            for fault in ("missing", "mismatch"):
                with self.subTest(name=name, fault=fault):
                    binding = deepcopy(original)
                    if fault == "missing":
                        del binding["candidate_hashes"][name]
                    else:
                        binding["candidate_hashes"][name] = "0" * 64
                    self.binding_path.write_text(json.dumps(binding))
                    self.mutation_entry(self.directory / f"{fault}-{index}", name)
        obsolete = deepcopy(original)
        obsolete["candidate_hashes"]["metadata/tests/test_retired.py"] = "1" * 64
        self.binding_path.write_text(json.dumps(obsolete))
        self.mutation_entry(self.directory / "retired-test", "different ordinary test inventory")
        self.binding_path.write_text(json.dumps(original))
        self.mutation_entry(self.directory / "restored")

    def test_candidate_identifies_the_manifest_consumed(self) -> None:
        """Replace the pathname's contents after the bounded read, before the generator."""
        self.capture_binding()
        original: bytes = self.manifest_path.read_bytes()
        replacement: bytes = b"{}"
        output: Path = self.directory / "swapped-manifest"
        read: Callable[[Path], bytes] = mutation.read_context_bytes

        def replace_after_read(path: Path) -> bytes:
            data: bytes = read(path)
            if path == self.manifest_path:
                self.manifest_path.write_bytes(replacement)
            return data

        with patch.object(mutation, "read_context_bytes", side_effect=replace_after_read):
            self.mutation_entry(output)
        self.assertEqual(self.manifest_path.read_bytes(), replacement)
        candidate: dict[str, object] = json.loads((output / "candidate.json").read_bytes())
        self.assertEqual(candidate["manifest_sha256"], sha256(original).hexdigest())

    def test_report_rejection_identifies_the_consumer(self) -> None:
        """The same malformed bytes must identify the failed reader without echoing the input."""
        binding: dict[str, object] = self.capture_binding()
        contexts: bytes = self.contexts_path.read_bytes()
        result: bytes = self.test_result_path.read_bytes()
        cases: tuple[tuple[bytes, str], ...] = (
            (b'{"nested":{"private":1,"private":2}}', "Duplicate key"),
            (b'{"private":NaN}', "Non-finite number"),
            (b'{"private":1e999}', "Non-finite number"),
        )
        raw: bytes
        reason: str
        for raw, reason in cases:
            message: str = f"^{reason} in coverage context report$"
            with self.subTest(reader="qualification", raw=raw), self.assertRaisesRegex(
                    ValueError, f"^{reason} in qualification report$"):
                mutation.qualification_record(raw)
            with self.subTest(reader="binding", raw=raw), self.assertRaisesRegex(ValueError, message):
                mutation.admit_context_binding(raw, self.expected, contexts, result)
            paired: bytes = json.dumps(binding | {"test_result_sha256": sha256(raw).hexdigest()}).encode()
            with self.subTest(reader="paired result", raw=raw), self.assertRaisesRegex(ValueError, message):
                mutation.admit_context_binding(paired, self.expected, contexts, raw)
            with self.subTest(reader="contexts", raw=raw), self.assertRaisesRegex(ValueError, message):
                mutation.load_contexts(self.contexts_path, self.expected, report_bytes=raw)
            with self.subTest(reader="durations", raw=raw), self.assertRaisesRegex(ValueError, message):
                mutation.load_contexts(self.contexts_path, self.expected, test_result_bytes=raw)
        self.assertEqual(mutation.qualification_record(b'{"ratio":1.25}'), {"ratio": 1.25})
        self.assertEqual(mutation.load_contexts(self.contexts_path, self.expected)["durations"],
                         {SIGNING_METHODS[0]: 0.1, CLI_TEST: 0.1})

    def test_context_byte_budget_applies_to_disk_and_supplied_snapshots(self) -> None:
        """An already captured test result must obey the same limit as a file read."""
        result: bytes = self.test_result_path.read_bytes()
        self.assertLess(self.contexts_path.stat().st_size, len(result))
        with patch.object(mutation, "MAX_CONTEXT_REPORT_BYTES", len(result)):
            self.test_result_path.write_bytes(result + b" ")
            with self.assertRaisesRegex(ValueError, "byte budget"):
                mutation.load_contexts(self.contexts_path, self.expected)
            loaded: dict[str, object] = mutation.load_contexts(
                self.contexts_path, self.expected, test_result_bytes=result)
            self.assertEqual(loaded["durations"], {SIGNING_METHODS[0]: 0.1, CLI_TEST: 0.1})
            with self.assertRaisesRegex(ValueError, "byte budget"):
                mutation.load_contexts(self.contexts_path, self.expected, test_result_bytes=result + b" ")

    def test_ambiguous_or_malformed_context_binding_is_rejected(self) -> None:
        original = self.capture_binding()
        cases = (
            (b'[]', "Invalid coverage context binding"),
            (b'{"candidate_hashes": {}, "candidate_hashes": {}}', "Duplicate key"),
            (b'{"candidate_hashes": NaN}', "Non-finite"),
            (b' ' * (1024 * 1024 + 1), "byte budget"),
            (json.dumps(original | {"candidate_hashes": []}).encode(), "Invalid candidate hashes"),
        )
        for index, (raw, refused) in enumerate(cases):
            with self.subTest(refused=refused):
                self.binding_path.write_bytes(raw)
                self.mutation_entry(self.directory / f"raw-{index}", refused)
        self.binding_path.write_text(json.dumps(original))
        self.mutation_entry(self.directory / "restored")

    def test_context_pair_refuses_swapped_known_test_and_incomplete_binding(self) -> None:
        original: dict[str, Any] = self.capture_binding()
        map_bytes: bytes = self.contexts_path.read_bytes()
        result_bytes: bytes = self.test_result_path.read_bytes()
        self.mutation_entry(self.directory / "healthy")
        self.contexts_path.write_text(json.dumps({CLI_TEST: {ENTRYPOINT: [1]}}))
        self.mutation_entry(self.directory / "swapped-context", "context map differs")
        self.contexts_path.write_bytes(map_bytes)
        result: dict[str, Any] = json.loads(result_bytes)
        result["test_durations"][CLI_TEST] = 0.2
        self.test_result_path.write_text(json.dumps(result))
        self.mutation_entry(self.directory / "swapped-result", "test result differs")
        self.test_result_path.write_bytes(result_bytes)
        self.binding_path.write_bytes(self.input_binding_path.read_bytes())
        self.mutation_entry(self.directory / "input-only", "Completed coverage context binding")
        self.binding_path.write_text(json.dumps(original))
        self.mutation_entry(self.directory / "restored")

    def test_nested_test_package_is_frozen_and_discovered_identically(self) -> None:
        package: str = "metadata/tests/nested_cases"
        additions: dict[str, bytes] = {
            package + "/__init__.py": b"",
            package + "/helper.py": b"VALUE = 9\n",
            package + "/test_nested.py": (
                b"import unittest\nfrom .helper import VALUE\n"
                b"class NestedTest(unittest.TestCase):\n"
                b"    def test_package_helper(self): self.assertEqual(VALUE, 9)\n"
            ),
        }
        (self.root / package).mkdir()
        for name, raw in additions.items():
            (self.root / name).write_bytes(raw)
        binding: dict[str, Any] = self.capture_binding()
        self.assertTrue(additions.keys() <= binding["candidate_hashes"].keys())
        self.assertEqual(mutation.qualification_snapshot(self.root, self.manifest), self.expected | additions)
        output: Path = self.directory / "nested"
        self.mutation_entry(output)
        frozen: Path = output / "frozen"
        command: str = (
            "import json,sys,unittest,runpy; from pathlib import Path; "
            "root=Path(sys.argv[1]); sys.path[:0]=[str(root),str(root/'metadata/tests')]; "
            "suite=unittest.defaultTestLoader.discover(str(root/'metadata/tests')); "
            "print(json.dumps(runpy.run_path(sys.argv[2])['test_ids'](suite)))"
        )
        original_ids: list[str]
        copied_ids: list[str]
        original_ids, copied_ids = [
            json.loads(subprocess.check_output([sys.executable, "-I", "-B", "-c", command,
                                                str(root), str(mutation.RUNNER)]))
            for root in (self.root, frozen)]
        nested_id: str = "nested_cases.test_nested.NestedTest.test_package_helper"
        self.assertEqual(original_ids, copied_ids)
        self.assertIn(nested_id, copied_ids)
        observed: dict[str, Any] = mutation.execute_tests(Path(sys.executable), frozen, [nested_id],
                                                          self.directory / "nested-execution", 15)
        self.assertEqual(mutation.classify(observed), "survived", observed)
        self.assertEqual(observed["report"]["executed_ids"], [nested_id])
        del binding["candidate_hashes"][package + "/helper.py"]
        self.binding_path.write_text(json.dumps(binding))
        self.mutation_entry(self.directory / "missing-package-helper", "helper.py")
        input_binding: dict[str, Any] = json.loads(self.input_binding_path.read_bytes())
        del input_binding["candidate_hashes"][package + "/helper.py"]
        self.input_binding_path.write_text(json.dumps(input_binding))
        snapshot_manifest: Path = self.directory / "nested-snapshot.json"
        snapshot_manifest.write_text(json.dumps({
            "root": str(self.root),
            "files": {path.relative_to(self.root).as_posix(): sha256(path.read_bytes()).hexdigest()
                      for path in self.root.rglob("*") if path.is_file()},
        }))
        with patch.object(sys, "argv", [
            "coverage_reconcile.py", "--measurement", str(self.measurement),
            "--snapshot-manifest", str(snapshot_manifest),
            "--output", str(self.directory / "missing-reconciled-helper"),
        ]):
            with self.assertRaisesRegex(ValueError, "binding-test-inventory-mismatch"):
                coverage_reconcile.main()

    def test_coverage_reconcile_requires_each_support_identity(self) -> None:
        self.capture_binding()
        original: dict[str, Any] = json.loads(self.input_binding_path.read_bytes())
        snapshot = self.directory / "snapshot.json"
        snapshot.write_text(json.dumps({
            "root": str(self.root),
            "files": {path.relative_to(self.root).as_posix(): sha256(path.read_bytes()).hexdigest()
                      for path in self.root.rglob("*") if path.is_file()},
        }))
        for index, name in enumerate(SIGNING_SUPPORT):
            for fault in ("missing", "mismatch"):
                with self.subTest(name=name, fault=fault):
                    binding = deepcopy(original)
                    if fault == "missing":
                        del binding["candidate_hashes"][name]
                    else:
                        binding["candidate_hashes"][name] = "0" * 64
                    self.input_binding_path.write_text(json.dumps(binding))
                    with patch.object(sys, "argv", [
                        "coverage_reconcile.py", "--measurement", str(self.measurement),
                        "--snapshot-manifest", str(snapshot), "--output", str(self.directory / f"read-{index}-{fault}"),
                        "--expected-tests", "296",
                    ]):
                        reason = "binding-test-support-inventory-mismatch" if fault == "missing" else "identity-file-changed:" + name
                        with self.assertRaisesRegex(ValueError, reason):
                            coverage_reconcile.main()
        self.input_binding_path.write_text(json.dumps(original))
        with patch.object(sys, "argv", [
            "coverage_reconcile.py", "--measurement", str(self.measurement),
            "--snapshot-manifest", str(snapshot), "--output", str(self.directory / "restored-read"),
            "--expected-tests", "296",
        ]):
            with self.assertRaises(FileNotFoundError) as reached_tool:
                coverage_reconcile.main()
            self.assertEqual(Path(reached_tool.exception.filename), self.measurement / "tool-identity.json")
