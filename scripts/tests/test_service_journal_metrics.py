"""Pure archive-role controls; no compiler, analyzer or native custody credit."""
from __future__ import annotations

import hashlib
import importlib.util
from importlib.machinery import ModuleSpec
import json
from pathlib import Path
from types import ModuleType
from types import SimpleNamespace
import unittest
from unittest.mock import patch


ROOT: Path = Path(__file__).resolve().parents[2]
SPEC: ModuleSpec | None = importlib.util.spec_from_file_location(
    "journal_metric_archive_control", ROOT / "scripts/run-service-analysis.py")
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("Service archive control cannot load its actual owner.")
ARCHIVE: ModuleType = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ARCHIVE)
COMMON_SPEC: ModuleSpec | None = importlib.util.spec_from_file_location(
    "journal_metric_common_control", ROOT / "scripts/portable-analysis.py")
if COMMON_SPEC is None or COMMON_SPEC.loader is None:
    raise RuntimeError("Service metric control cannot load its actual custodian.")
COMMON: ModuleType = importlib.util.module_from_spec(COMMON_SPEC)
COMMON_SPEC.loader.exec_module(COMMON)

EXPECTED: tuple[str, ...] = (
    "scripts/run-service-analysis.py", "scripts/verify-service-analysis.py",
    "scripts/portable-analysis.py", "scripts/check-analysis.py",
    "scripts/analysis-runtime.py", "policy/service-analysis.json",
    "policy/service-journal-analysis.json", "crates/windows-platform/src/clock_journal.rs",
    "crates/windows-platform/tests/clock_journal.rs",
    "scripts/tests/test_verify_service_analysis.py", "scripts/tests/test_service_journal_metrics.py",
    "policy/verification-manifest.toml",
)


class JournalMetricArchiveControls(unittest.TestCase):
    """Bind exact consumed source/role bytes and refuse before archive effects."""

    def test_metric_role_binds_its_actual_owner_policy_and_controls(self) -> None:
        reads: list[str] = []
        common: ModuleType = ModuleType("bounded_reader_collaborator")

        def read(path: Path, *, maximum: int) -> bytes:
            self.assertEqual(maximum, 16 * 1024 * 1024)
            relative: str = path.relative_to(ROOT).as_posix()
            self.assertIn(relative, EXPECTED)
            reads.append(relative)
            return b"observed:" + relative.encode()

        common.read_analysis_bytes = read
        actual: dict[str, str] = ARCHIVE.bindings(common, "journal-metrics")
        self.assertEqual(reads, list(EXPECTED))
        self.assertEqual(actual, {name: hashlib.sha256(b"observed:" + name.encode()).hexdigest()
                                  for name in EXPECTED})

    def test_changed_owner_bytes_change_binding_without_rewriting_evidence(self) -> None:
        common: ModuleType = ModuleType("bounded_reader_collaborator")
        source: str = "crates/windows-platform/src/clock_journal.rs"
        original: dict[str, bytes] = {name: name.encode() for name in EXPECTED}
        values: dict[str, bytes] = dict(original)

        def read(path: Path, *, maximum: int) -> bytes:
            self.assertEqual(maximum, 16 * 1024 * 1024)
            return values[path.relative_to(ROOT).as_posix()]

        common.read_analysis_bytes = read
        first: dict[str, str] = ARCHIVE.bindings(common, "journal-metrics")
        values[source] = b"changed-owner"
        second: dict[str, str] = ARCHIVE.bindings(common, "journal-metrics")
        self.assertNotEqual(first[source], second[source])
        self.assertEqual({key: value for key, value in first.items() if key != source},
                         {key: value for key, value in second.items() if key != source})
        self.assertEqual(original[source], source.encode())

    def test_unknown_role_refuses_before_consuming_inputs(self) -> None:
        common: ModuleType = ModuleType("unused_reader_collaborator")
        with self.assertRaisesRegex(ValueError, "Unknown service export role"):
            ARCHIVE.bindings(common, "journal")

    def test_metric_recipe_requires_its_own_finite_remaining_deadline(self) -> None:
        for lane in ("enumerate", "coverage", "mutation", "all"):
            for deadline in (101.0, 1900.0):
                ARCHIVE.validate_role("journal-metrics", lane, deadline, 100.0)
            for deadline in (None, True, 101, 100.0, 99.0, 1900.001, float("nan"), float("inf")):
                with self.subTest(lane=lane, deadline=deadline), self.assertRaises(ValueError):
                    ARCHIVE.validate_role("journal-metrics", lane, deadline, 100.0)
        for lane in ("contracts", "fuzz", "unknown"):
            with self.subTest(lane=lane), self.assertRaises(ValueError):
                ARCHIVE.validate_role("journal-metrics", lane, 200.0, 100.0)
        ARCHIVE.validate_role("journal-contracts", "contracts", 200.0, 100.0)
        with self.assertRaises(ValueError):
            ARCHIVE.validate_role("journal-contracts", "coverage", 200.0, 100.0)
        ARCHIVE.validate_role("current", "coverage", None, 100.0)

    def test_actual_entry_refuses_crossed_metric_lane_before_archive_creation(self) -> None:
        with patch.object(ARCHIVE.os, "open") as open_file, \
                patch.object(ARCHIVE.subprocess, "run") as run:
            with self.assertRaisesRegex(ValueError, "cannot borrow"):
                ARCHIVE.main(["--lane", "contracts", "--role", "journal-metrics", "--label", "fixture",
                              "--vendor-dir", str(ROOT / "not-acquired"), "--deadline-monotonic", "200.0"])
            open_file.assert_not_called()
            run.assert_not_called()

    def test_actual_common_profile_requires_the_separate_exact_journal_perimeter(self) -> None:
        policy: dict = json.loads((ROOT / "policy/service-journal-analysis.json").read_text())
        scope: COMMON.Scope = COMMON.Scope("windows-platform",
            (("journal", "crates/windows-platform/src/clock_journal.rs"),), "policy/service-journal-analysis.json")
        args: SimpleNamespace = SimpleNamespace(lane="coverage", tool_admission_profile="stable-core")
        with self.assertRaisesRegex(COMMON.Incomplete, "not bound"):
            COMMON.admission_profile(args, scope, policy)
        # This structural profile witness is never supplied to Session. The
        # source owner separately verifies complete binding/source/tool custody.
        policy["binding"] = {
            "source_file_count": 1, "candidate_sha256": "a" * 64,
            "inputs_sha256": {name: "b" * 64 for name in EXPECTED},
            "ordinary_tests": ["useful_commit_replays_across_restart_then_a_fresh_operation_succeeds"],
            "doctests": ["crates/windows-platform/src/clock_journal.rs - clock_journal (line 15)"],
        }
        for lane in ("coverage", "mutation", "all"):
            args.lane = lane
            self.assertEqual(COMMON.admission_profile(args, scope, policy), "stable-core")
        args.lane = "coverage"
        for crossed in (
                COMMON.Scope("windows-platform", scope.subjects, "policy/service-analysis.json"),
                COMMON.Scope("nevrotick-windows-service-fixture", scope.subjects, scope.policy),
                COMMON.Scope("windows-platform", (("journal", "crates/windows-platform/src/service.rs"),), scope.policy)):
            with self.subTest(scope=crossed), self.assertRaises(COMMON.Incomplete):
                COMMON.admission_profile(args, crossed, policy)
        for lane in ("contracts", "fuzz", "baseline", "enumerate"):
            args.lane = lane
            with self.subTest(lane=lane), self.assertRaises(COMMON.Incomplete):
                COMMON.admission_profile(args, scope, policy)
        args.lane = "coverage"
        for key, value in (("schema_version", True), ("schema_version", 8.0),
                           ("coverage_minimum_line_percent", 89), ("mutation_minimum_viable_killed_percent", 94),
                           ("test_threads", True), ("mutation_jobs", 1),
                           ("tool_admission_profile", "full")):
            with self.subTest(key=key), self.assertRaises(COMMON.Incomplete):
                COMMON.admission_profile(args, scope, {**policy, key: value})

    def test_existing_compiler_contract_policy_is_not_intercepted_by_metric_subjects(self) -> None:
        # The two roles share a Rust file. The existing compiler registry still
        # owns its private scope and null-freeze refusal, before any dispatch.
        scope: COMMON.Scope = COMMON.Scope("windows-platform",
            (("journal", "crates/windows-platform/src/clock_journal.rs"),),
            "policy/service-journal-contracts.json")
        args: SimpleNamespace = SimpleNamespace(lane="contracts", tool_admission_profile="stable-core")
        helper: ModuleType = COMMON.load_module("journal_existing_registry_control",
                                                ROOT / "scripts/service_journal_contracts.py")
        policy: dict = helper.policy_template()
        with self.assertRaisesRegex(COMMON.Incomplete, "Journal compiler contracts are not bound to a frozen candidate"):
            COMMON.admission_profile(args, scope, policy)


if __name__ == "__main__":
    unittest.main()
