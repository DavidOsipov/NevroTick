"""Controls for frozen metadata inputs and reviewed startup failures."""

from __future__ import annotations

from copy import deepcopy
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
from itertools import product
import json
from pathlib import Path
import sys
import tempfile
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
        expected_names = (
            set(self.manifest["source_modules"])
            | set(self.manifest["input_files"])
            | set(SIGNING_SUPPORT)
            | {path.relative_to(self.repository).as_posix()
               for path in (self.repository / "metadata/tests").glob("*.py")}
            | {"docs/supporting-reviews/windows-service-metadata-catalogue.md"}
        )
        self.expected = {name: (self.repository / name).read_bytes() for name in expected_names}
        self.expected_hashes = {name: sha256(raw).hexdigest() for name, raw in self.expected.items()}
        mutation.copy_source(self.root, self.expected)
        self.root.chmod(0o700)
        self.manifest_path = self.root / "metadata/qualification/manifest.json"
        self.manifest_path.parent.mkdir()
        self.manifest_path.write_text(json.dumps(self.manifest))
        self.measurement = self.directory / "coverage"
        self.binding_path = self.measurement / "binding.json"
        self.contexts_path = self.directory / "contexts.json"
        self.contexts_path.write_text(json.dumps({SIGNING_METHODS[0]: {ENTRYPOINT: [1]}}))

    def capture_binding(self) -> dict[str, Any]:
        # The real collector writes its binding before invoking the wheel tool.
        with patch.object(coverage_policy, "ROOT", self.root), patch.object(sys, "argv", [
            "coverage.py", "--python", sys.executable, "--wheel", str(self.directory / "unused.whl"),
            "--output", str(self.measurement),
        ]), patch.object(coverage_policy.subprocess, "check_output", side_effect=ToolBoundaryReached):
            with self.assertRaises(ToolBoundaryReached):
                coverage_policy.main()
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

    def test_coverage_reconcile_requires_each_support_identity(self) -> None:
        original = self.capture_binding()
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
                    self.binding_path.write_text(json.dumps(binding))
                    with patch.object(sys, "argv", [
                        "coverage_reconcile.py", "--measurement", str(self.measurement),
                        "--snapshot-manifest", str(snapshot), "--output", str(self.directory / f"read-{index}-{fault}"),
                        "--expected-tests", "296",
                    ]):
                        reason = "binding-test-support-inventory-mismatch" if fault == "missing" else "identity-file-changed:" + name
                        with self.assertRaisesRegex(ValueError, reason):
                            coverage_reconcile.main()
        self.binding_path.write_text(json.dumps(original))
        with patch.object(sys, "argv", [
            "coverage_reconcile.py", "--measurement", str(self.measurement),
            "--snapshot-manifest", str(snapshot), "--output", str(self.directory / "restored-read"),
            "--expected-tests", "296",
        ]):
            with self.assertRaises(FileNotFoundError) as reached_tool:
                coverage_reconcile.main()
            self.assertEqual(Path(reached_tool.exception.filename), self.measurement / "tool-identity.json")
