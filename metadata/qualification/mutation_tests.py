"""Controls for frozen metadata inputs and reviewed startup failures."""

from __future__ import annotations

from copy import deepcopy
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
from itertools import product
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest


QUALIFICATION = Path(__file__).resolve().parent
# Unittest discovery adds this directory to sys.path. Load the isolated driver
# with standard-library typing rather than the sibling typing qualification tool.
discovery_path = sys.path
try:
    sys.path = [entry for entry in discovery_path if Path(entry).resolve() != QUALIFICATION]
    from typing import Any
    from unittest.mock import patch

    spec = spec_from_file_location("metadata_mutation_qualification", QUALIFICATION / "mutation.py")
    assert spec is not None and spec.loader is not None
    mutation = module_from_spec(spec)
    spec.loader.exec_module(mutation)

    spec = spec_from_file_location("metadata_coverage_policy", QUALIFICATION / "coverage.py")
    assert spec is not None and spec.loader is not None
    coverage_policy = module_from_spec(spec)
    spec.loader.exec_module(coverage_policy)

    spec = spec_from_file_location("metadata_coverage_reconcile", QUALIFICATION / "coverage_reconcile.py")
    assert spec is not None and spec.loader is not None
    coverage_reconcile = module_from_spec(spec)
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


class MutationCampaignAccountingTests(unittest.TestCase):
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
        rows: list[dict[str, Any]] = [{"id": str(index), "file": name}
                                      for index, name in enumerate(files)]
        detected: list[dict[str, Any]] = [row | {"outcome": "killed-assertion"} for row in rows]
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
                summary: dict[str, Any] = mutation.campaign_scores(
                    rows + [extra], detected + [extra | {"outcome": outcome}], files, 95)
                self.assertIs(summary["gate_satisfied"], gate)
                self.assertEqual(summary["per_file"][files[0]]["adjusted_percent"], adjusted)

    def test_only_known_resolved_outcomes_can_close_complete_inventory(self) -> None:
        files: list[str] = sorted(mutation.CRITICAL_FILES)
        rows: list[dict[str, Any]] = [{"id": str(index), "file": name}
                                      for index, name in enumerate(files)]
        detected: list[dict[str, Any]] = [row | {"outcome": "killed-assertion"} for row in rows]
        extra: dict[str, str] = {"id": "extra", "file": files[0]}
        for status, gate in (
            ("unviable-runner", False), ("killed-future-status", False), ("unviable-driver-exception", False),
            ("setup-review-required", False), ("timed-out", False), ("incomplete-runner-report", False),
            ("unviable-syntax", True), ("unviable-no-change", True),
        ):
            with self.subTest(status=status):
                summary: dict[str, Any] = mutation.campaign_scores(
                    rows + [extra], detected + [extra | {"outcome": status}], files, 95)
                self.assertIs(summary["gate_satisfied"], gate)
        reviewed: dict[str, Any] = mutation.campaign_scores(
            rows + [extra], detected + [extra | {"outcome": "survived", "reviewed_outcome": "equivalent-reviewed"}],
            files, 95)
        self.assertIs(reviewed["gate_satisfied"], True)
        self.assertEqual(reviewed["per_file"][files[0]]["excluded_equivalent"], 1)
        mismatched: dict[str, Any] = mutation.campaign_scores(
            rows + [extra], detected + [extra | {"outcome": "unviable-runner", "reviewed_outcome": "equivalent-reviewed"}],
            files, 95)
        self.assertIs(mismatched["gate_satisfied"], False)
        self.assertIs(mutation.campaign_scores(rows, detected[:-1] + [detected[0]], files, 95)
                      ["gate_satisfied"], False)

    def test_unresolved_fixture_outcomes_block_gate_at_exact_minimum(self) -> None:
        files: list[str] = sorted(mutation.CRITICAL_FILES)
        target: str = files[0]
        rows: list[dict[str, Any]] = [
            {"id": f"{name}-{index}", "file": name}
            for name in files for index in range(19 if name == target else 1)
        ]
        detected: list[dict[str, Any]] = [row | {"outcome": "killed-assertion"} for row in rows]
        extra: dict[str, str] = {"id": "extra", "file": target}
        anchor: list[dict[str, str]] = [{"test": "test_lifecycle.PublicationFaultTests.test_anchor",
                                       "traceback": "AssertionError: fixture anchor"}]
        cases: tuple[tuple[str, dict[str, Any], str, bool, float], ...] = (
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
            ("actual later kill", {"outcome": "killed-assertion", "fixture_anchor_failures": anchor},
             "killed-assertion", True, 100.0),
            ("healthy legacy fields", {"outcome": "survived", "fixture_only_unresolved": False,
                                       "fixture_anchor_failures": []}, "survived", True, 95.0),
        )
        for label, result, classification, gate, adjusted in cases:
            with self.subTest(label=label):
                summary: dict[str, Any] = mutation.campaign_scores(
                    rows + [extra], detected + [extra | result], files, 95)
                field: dict[str, Any] = summary["per_file"][target]
                self.assertTrue(summary["complete_inventory_executed"])
                self.assertEqual(field["adjusted_percent"], adjusted)
                self.assertEqual(field["viable"], 20)
                self.assertEqual(field["excluded_equivalent"], 0)
                self.assertEqual(field["unresolved"], 0 if gate else 1)
                self.assertIn(classification, field["reviewed_outcomes"])
                self.assertIs(summary["gate_satisfied"], gate)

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
        kills: list[dict[str, Any]] = [row | {"outcome": "killed-assertion"} for row in rows[:-1]]
        for label, names, expected, executed, anchor_count in cases:
            with self.subTest(label=label):
                output: Path = directory / label
                output.mkdir()
                outcome: str
                runs: list[dict[str, Any]]
                failures: list[dict[str, str]]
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
                score: dict[str, Any] = mutation.campaign_scores(rows, kills + [rows[-1] | {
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
                "failures": [{"test": test, "traceback": f"AssertionError: {role}"}],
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

    def test_unresolved_fixture_survivor_cannot_be_reviewed_as_equivalent(self) -> None:
        source: bytes = b"reviewed fixture source\n"
        base: dict[str, Any] = {
            "id": "startup-mutant", "file": ENTRYPOINT,
            "mutant_sha256": sha256(b"fixture mutant").hexdigest(), "outcome": "survived",
        }
        anchors: list[dict[str, str]] = [{"test": "test_lifecycle.PublicationFaultTests.test_anchor",
                                         "traceback": "AssertionError: fixture anchor"}]
        for change in ({"fixture_only_unresolved": True}, {"fixture_anchor_failures": anchors}):
            for side in ("observed", "prior", "ordinary"):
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
                    if side == "ordinary":
                        accepted: list[dict[str, Any]] = mutation.apply_reviews(
                            [observed], {ENTRYPOINT: source}, [self.review_path])
                        self.assertEqual(len(accepted), 1)
                        self.assertEqual(observed["reviewed_outcome"], "equivalent-reviewed")
                    else:
                        with self.assertRaisesRegex(ValueError, "Unresolved fixture-anchor outcome"):
                            mutation.apply_reviews([observed], {ENTRYPOINT: source}, [self.review_path])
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
            {"run": 2},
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
