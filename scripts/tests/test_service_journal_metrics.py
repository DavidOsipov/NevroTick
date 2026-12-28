"""Pure archive-role controls; no compiler, analyzer or native custody credit."""
from __future__ import annotations

from collections.abc import Callable
import copy
import hashlib
import importlib.util
from importlib.machinery import ModuleSpec
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from types import ModuleType
from types import SimpleNamespace
from typing import Protocol, TypedDict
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
    "crates/windows-platform/src/clock_journal/tests/private_cases.rs",
    "scripts/tests/test_verify_service_analysis.py", "scripts/tests/test_service_journal_metrics.py",
    "policy/verification-manifest.toml",
    "tasks/clock-journal-mutation-equivalences.md",
)


class SourcePosition(TypedDict):
    line: int
    column: int


class SourceSpan(TypedDict):
    start: SourcePosition
    end: SourcePosition


class JournalFunction(TypedDict):
    function_name: str
    return_type: str
    span: SourceSpan


class JournalMutant(TypedDict):
    name: str
    package: str
    file: str
    function: JournalFunction
    span: SourceSpan
    replacement: str
    genre: str


class JournalReviewProof(TypedDict):
    path: str
    sha256: str
    section: str
    reviewer: str
    verdict: str


class JournalEquivalence(TypedDict):
    id: str
    candidate_sha256: str
    source_sha256: str
    mutant: JournalMutant
    requirement: str
    rationale: str
    proof: JournalReviewProof


class AnalysisByteReader(Protocol):
    def __call__(self, path: Path, *, maximum: int) -> bytes: ...


JOURNAL_SOURCE: str = "crates/windows-platform/src/clock_journal.rs"
JOURNAL_PROOF: str = "tasks/clock-journal-mutation-equivalences.md"
# Unmodified bytes from d62bc0d68d66e234c25ee6b74ebe46db6526d9d9.
HISTORICAL_REVIEWED_FIXTURES: dict[str, str] = {
    "Cargo.lock": "service-journal-reviewed-root.lock",
    JOURNAL_SOURCE: "service-journal-reviewed-owner.rs.txt",
}
HISTORICAL_REVIEWED_INPUTS: dict[str, str] = {
    "Cargo.toml": "deaf459f11b77d774bb6328598344db92b9e67a343c41964a42ce8fdbf543a62",
    "Cargo.lock": "62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085",
    "rust-toolchain.toml": "6cd2b242c217bc0d383324c0a05a2f3f7dbf7608083afd4950f37a5eba561ca9",
    ".cargo/config.toml": "0f56f93b35b5d85a490afe3d62f53511f5697465b0d18564ffee805b761232a5",
    ".cargo/mutants.toml": "af0e3b1d7774464fb6d3b8566b61472a853ce2e6b0ba26a1c4fbe82f676b5f5b",
    "crates/windows-platform/Cargo.toml": "0c19f455c8e186291414359f815228a2568cd49bd01bc48ed1dcebb33b654066",
    "crates/windows-platform/src/lib.rs": "7eb26e9d5dd4bed232483ff5b443bf6a77ed9ea695136a3a05ec3cf58b9f9b80",
    JOURNAL_SOURCE: "20541e49e53d636c37afb7f75601882b24fbf72b5fc9fe533541a9008e834a94",
    JOURNAL_PROOF: "ac5b9fdd070d76cfd0911375534388d7f32736f719c39f7742958f93401384da",
}


# Independently captured C168 semantic paths and reviewed proof. The later root
# dependency and journal changes do not make these historical bytes current.
C168_REVIEWED_FIXTURES: dict[str, str] = {
    "Cargo.toml": "rust-1.100/Cargo.toml.txt",
    "rust-toolchain.toml": "rust-1.100/rust-toolchain.toml.txt",
    "policy/analysis-tools.json": "rust-1.100/analysis-tools.json.txt",
    "policy/tool-manifest.json": "rust-1.100/tool-manifest.json.txt",
    "Cargo.lock": "service-journal-c168-root.lock",
    JOURNAL_SOURCE: "service-journal-c168-owner.rs.txt",
    "policy/verification-manifest.toml": "service-journal-c168-verification-manifest.toml.txt",
}
REVIEWED_INPUTS: dict[str, str] = {
    **HISTORICAL_REVIEWED_INPUTS,
    "Cargo.lock": "37c46405bd0d2d7dec6c8e563b208972b178706280b04a0e29ab49778bee4db9",
    JOURNAL_SOURCE: "4a0c8d75a81af774e62663b5bb2f91cbb741ec09071b6b4d27ae474c838ca773",
    JOURNAL_PROOF: "13693e6d3dc36d6d48c3f3b3593f6c6e98ea2f2321850c77098dc98093041157",
    "policy/analysis-tools.json": "be49c57c0262415314daeb41ff06b65283a221ab2b68b3f7edf372449f152f53",
    "policy/tool-manifest.json": "ea2e0c8661c988481270f0fcd04b5e618b5630f340b2346ba3c15c24a1544d6f",
    "policy/verification-manifest.toml": "37bdfe958c666ccffe908bbd094b37058e4b2ca628fbb0585603019a0679f369",
    "policy/rust-workspace.toml": "c24281adc9de8b53b9b0d88e0942a53a029375e2d8a422ddb48f7734d095f8df",
}
CURRENT_ID: str = "JOURNAL-E-SCHEMA-ONE-C168"
CURRENT_REVIEWER: str = "c186_catalog_plan"
CURRENT_INVENTORY: dict[str, int | str] = {
    "count": 127, "sha256": "7736ed7795bdec777322a067375e0019cfaaeace14cf2c2661cdc2eabe3d8a37",
}
SCHEMA_DIFF: str = (
    "--- crates/windows-platform/src/clock_journal.rs\n"
    "+++ replace JournalHeader::schema_version -> u32 with 1\n"
    "@@ -463,17 +463,17 @@\n"
    "             .validate()\n"
    "             .map_err(|_: garde::Report| ValidationError)?;\n"
    "         Ok(candidate)\n"
    "     }\n"
    " \n"
    "     /// Read the sole supported schema interpretation.\n"
    "     #[must_use]\n"
    "     pub const fn schema_version(self) -> u32 {\n"
    "-        SCHEMA_VERSION\n"
    "+        1 /* ~ changed by cargo-mutants ~ */\n"
    "     }\n"
    " \n"
    "     /// Read the provisioned installation binding without granting current rights.\n"
    "     #[must_use]\n"
    "     pub const fn installation(self) -> InstallationId {\n"
    "         self.installation\n"
    "     }\n"
    " \n"
)


def replaced(policy: dict[str, object], path: tuple[str | int, ...], value: object) -> dict[str, object]:
    """Change one untrusted input field without erasing the valid fixture types."""
    result: dict[str, object] = copy.deepcopy(policy)
    owner: object = result
    for key in path[:-1]:
        if type(owner) is dict and type(key) is str:
            owner = owner[key]
        elif type(owner) is list and type(key) is int:
            owner = owner[key]
        else:
            raise AssertionError("Invalid receiving-control path.")
    final: str | int = path[-1]
    if type(owner) is dict and type(final) is str:
        owner[final] = value
    elif type(owner) is list and type(final) is int:
        owner[final] = value
    else:
        raise AssertionError("Invalid receiving-control destination.")
    return result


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
        self.assertEqual(COMMON.admission_profile(args, scope, policy), "stable-core")
        null_policy: dict = {**policy, "binding": None}
        with self.assertRaisesRegex(COMMON.Incomplete, "not bound"):
            COMMON.admission_profile(args, scope, null_policy)
        # This structural profile witness is never supplied to Session. The
        # source owner separately verifies complete binding/source/tool custody.
        policy["binding"] = {
            "source_file_count": 1, "candidate_sha256": "a" * 64,
            "inputs_sha256": {name: "b" * 64 for name in EXPECTED},
            "ordinary_tests": ["useful_commit_replays_across_restart_then_a_fresh_operation_succeeds"],
            "doctests": ["crates/windows-platform/src/clock_journal.rs - clock_journal (line 15)"],
        }
        policy["mutation_equivalences"] = []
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


class JournalMetricEquivalenceControls(unittest.TestCase):
    """Exercise the receiver against the exact archived review and changed inputs."""

    def reviewed_root(self) -> Path:
        """Stage the exact reviewed file bytes for the receiver's real reads."""
        root: Path = Path(self.enterContext(TemporaryDirectory())).resolve(strict=True)
        for name, expected in REVIEWED_INPUTS.items():
            fixture: str | None = C168_REVIEWED_FIXTURES.get(name)
            source: Path = ROOT / name if fixture is None else ROOT / "scripts/tests/fixtures" / fixture
            data: bytes = COMMON.read_analysis_bytes(source, maximum=COMMON.ANALYSIS_JSON_MAX_BYTES)
            self.assertEqual(hashlib.sha256(data).hexdigest(), expected, name)
            destination: Path = root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(data)
        return root

    def setUp(self) -> None:
        self.scope: COMMON.Scope = COMMON.Scope("windows-platform", (("journal", JOURNAL_SOURCE),),
                                               "policy/service-journal-analysis.json")
        # A bounded synthetic product collaborator supplies a candidate identity;
        # these controls claim neither complete product custody nor campaign credit.
        self.identity: dict[str, str] = dict(REVIEWED_INPUTS)
        candidate: str = hashlib.sha256(json.dumps(
            self.identity, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
        historical_candidate: str = hashlib.sha256(json.dumps(
            HISTORICAL_REVIEWED_INPUTS, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
        self.historical_entries: list[JournalEquivalence] = [{'id': 'JOURNAL-E-SCHEMA-ONE',
          'candidate_sha256': historical_candidate,
          'source_sha256': '20541e49e53d636c37afb7f75601882b24fbf72b5fc9fe533541a9008e834a94',
          'mutant': {'file': 'crates/windows-platform/src/clock_journal.rs',
                     'function': {'function_name': 'JournalHeader::schema_version',
                                  'return_type': '-> u32',
                                  'span': {'end': {'column': 6, 'line': 455},
                                           'start': {'column': 5, 'line': 451}}},
                     'genre': 'FnValue',
                     'name': 'crates/windows-platform/src/clock_journal.rs:454:9: replace '
                             'JournalHeader::schema_version -> u32 with 1',
                     'package': 'windows-platform',
                     'replacement': '1',
                     'span': {'end': {'column': 23, 'line': 454}, 'start': {'column': 9, 'line': 454}}},
          'requirement': 'S3.3 / CHECK-25',
          'rationale': 'The getter directly returns the immutable u32 constant SCHEMA_VERSION, currently '
                       '1, and reads no header field. Literal 1 returns the same value for every admitted '
                       'call without allocation, failure, state or external effect. This exact-source '
                       'review approves no other schema or replacement and gives zero additional kills.',
          'proof': {'path': 'tasks/clock-journal-mutation-equivalences.md',
                    'sha256': 'ac5b9fdd070d76cfd0911375534388d7f32736f719c39f7742958f93401384da',
                    'section': 'JOURNAL-E-SCHEMA-ONE',
                    'reviewer': 'journal_known_persistence_plan_review',
                    'verdict': 'independently-justified-equivalent'}},
         {'id': 'JOURNAL-E-POSTWRITE-SETTLE',
          'candidate_sha256': historical_candidate,
          'source_sha256': '20541e49e53d636c37afb7f75601882b24fbf72b5fc9fe533541a9008e834a94',
          'mutant': {'file': 'crates/windows-platform/src/clock_journal.rs',
                     'function': {'function_name': 'JournalOwner<S, B>::persist_known_outcome',
                                  'return_type': '-> Result<Execution, OperationError>',
                                  'span': {'end': {'column': 6, 'line': 1186},
                                           'start': {'column': 5, 'line': 1150}}},
                     'genre': 'BinaryOperator',
                     'name': 'crates/windows-platform/src/clock_journal.rs:1180:41: replace || with && in '
                             'JournalOwner<S, B>::persist_known_outcome',
                     'package': 'windows-platform',
                     'replacement': '&&',
                     'span': {'end': {'column': 43, 'line': 1180}, 'start': {'column': 41, 'line': 1180}}},
          'requirement': 'S3.3 / CHECK-25',
          'rationale': 'The exact post-write predicate is reached only after settlement_record_count '
                       'enforced the matching unresolved trailing operation and one reserved slot, and '
                       'append_and_sync returned Ok. Exclusive owner borrowing and the private entries '
                       'representation prevent admitted storage callbacks from changing that entry. Both '
                       'pure operands are false, so OR and AND return the same result with identical '
                       'state, errors and effects. Failed admission, NoWrite, uncertainty and unwind do '
                       'not reach this predicate. This covers no pre-write guard, historical settle '
                       'predicate or other replacement and gives zero additional kills.',
          'proof': {'path': 'tasks/clock-journal-mutation-equivalences.md',
                    'sha256': 'ac5b9fdd070d76cfd0911375534388d7f32736f719c39f7742958f93401384da',
                    'section': 'JOURNAL-E-POSTWRITE-SETTLE',
                    'reviewer': 'journal_known_persistence_plan_review',
                    'verdict': 'independently-justified-equivalent'}}]
        self.historical_settlement: JournalMutant = {
            "name": JOURNAL_SOURCE + ":1081:41: replace || with && in JournalOwner<S, B>::settle",
            "package": "windows-platform", "file": JOURNAL_SOURCE,
            "function": {"function_name": "JournalOwner<S, B>::settle",
                         "return_type": "-> Result<Execution, OperationError>",
                         "span": {"start": {"line": 1046, "column": 5},
                                  "end": {"line": 1087, "column": 6}}},
            "span": {"start": {"line": 1081, "column": 41}, "end": {"line": 1081, "column": 43}},
            "replacement": "&&", "genre": "BinaryOperator",
        }
        schema: JournalMutant = {
            "file": JOURNAL_SOURCE, "package": "windows-platform", "genre": "FnValue", "replacement": "1",
            "name": JOURNAL_SOURCE + ":471:9: replace JournalHeader::schema_version -> u32 with 1",
            "function": {"function_name": "JournalHeader::schema_version", "return_type": "-> u32",
                         "span": {"start": {"line": 468, "column": 5}, "end": {"line": 472, "column": 6}}},
            "span": {"start": {"line": 471, "column": 9}, "end": {"line": 471, "column": 23}},
        }
        self.acknowledgment: JournalMutant = {
            "file": JOURNAL_SOURCE, "package": "windows-platform", "genre": "BinaryOperator", "replacement": "&&",
            "name": JOURNAL_SOURCE + ":1375:41: replace || with && in JournalOwner<S, B>::acknowledge_outcome",
            "function": {"function_name": "JournalOwner<S, B>::acknowledge_outcome",
                         "return_type": "-> Result<(), OperationError>",
                         "span": {"start": {"line": 1362, "column": 5}, "end": {"line": 1381, "column": 6}}},
            "span": {"start": {"line": 1375, "column": 41}, "end": {"line": 1375, "column": 43}},
        }
        self.reserved_count: JournalMutant = {
            "file": JOURNAL_SOURCE, "package": "windows-platform", "genre": "BinaryOperator", "replacement": "&&",
            "name": JOURNAL_SOURCE + ":1321:41: replace || with && in JournalOwner<S, B>::reserved_outcome_record_count",
            "function": {"function_name": "JournalOwner<S, B>::reserved_outcome_record_count",
                         "return_type": "-> Option<u32>",
                         "span": {"start": {"line": 1318, "column": 5}, "end": {"line": 1326, "column": 6}}},
            "span": {"start": {"line": 1321, "column": 41}, "end": {"line": 1321, "column": 43}},
        }
        self.entries: list[JournalEquivalence] = [{
            "id": CURRENT_ID, "candidate_sha256": candidate, "source_sha256": REVIEWED_INPUTS[JOURNAL_SOURCE],
            "mutant": schema, "requirement": "S3.3 / CHECK-25",
            "rationale": "The getter directly returns the immutable u32 constant SCHEMA_VERSION, currently "
                         "1, and reads no header field. Literal 1 returns the same value for every admitted "
                         "call without allocation, failure, state or external effect. This exact-source "
                         "review approves no other schema or replacement and gives zero additional kills.",
            "proof": {"path": JOURNAL_PROOF, "sha256": REVIEWED_INPUTS[JOURNAL_PROOF], "section": CURRENT_ID,
                      "reviewer": CURRENT_REVIEWER, "verdict": "independently-justified-equivalent"},
        }]
        self.policy: dict[str, object] = json.loads((ROOT / "policy/service-journal-analysis.json").read_text())
        self.policy["binding"] = {"source_file_count": len(self.identity), "candidate_sha256": candidate,
                                  "inputs_sha256": dict(REVIEWED_INPUTS)}
        self.policy["mutation_inventories"] = {"journal": dict(CURRENT_INVENTORY)}
        self.policy["mutation_equivalences"] = self.entries

    def test_empty_and_exact_reviewed_records_reach_the_actual_equivalence_receiver(self) -> None:
        root: Path = self.reviewed_root()
        for entries in ([], self.entries):
            policy: dict[str, object] = {**self.policy, "mutation_equivalences": entries}
            with self.subTest(entries=len(entries)):
                self.assertTrue(COMMON.journal_metric_equivalences_valid(policy))
                COMMON.require_journal_metric_role(self.scope, policy, root=root)
                with patch.object(COMMON.PRODUCT, "admit_product", return_value=({}, self.identity)) as product:
                    self.assertEqual(COMMON.admit_mutation_equivalences(root, self.scope, policy), entries)
                    self.assertEqual(product.call_count, 1 if entries else 0)

    def test_actual_current_policy_stays_closed_and_historical_reviews_cannot_reopen(self) -> None:
        wrapper: ModuleType = COMMON.load_module("journal_current_wrapper_control", ROOT / "scripts/verify-service-analysis.py")
        live: dict[str, object] = wrapper.read_policy(ROOT, campaign=False, role="journal-metrics")
        self.assertEqual(live["mutation_inventories"], {})
        self.assertEqual(live["mutation_equivalences"], [])
        with self.assertRaisesRegex(wrapper.Incomplete, "reviewed and bound actual descriptors first"):
            wrapper.read_policy(ROOT, campaign=True, role="journal-metrics")
        binding: object = live["binding"]
        self.assertIsInstance(binding, dict)
        assert type(binding) is dict
        candidate: object = binding["candidate_sha256"]
        assert type(candidate) is str
        entry: JournalEquivalence = {**self.entries[0], "candidate_sha256": candidate}
        prospective: dict[str, object] = {**live, "mutation_inventories": {"journal": dict(CURRENT_INVENTORY)},
                                          "mutation_equivalences": [entry]}
        # Even a prospective policy with the current candidate label cannot
        # re-admit a review whose exact source or dependency bytes have changed.
        with patch.object(wrapper.COMMON, "read_analysis_json", return_value=prospective):
            with self.assertRaisesRegex(wrapper.Incomplete, "closed current-source equivalence"):
                wrapper.read_policy(ROOT, campaign=True, role="journal-metrics")
        with self.assertRaises(COMMON.Incomplete):
            COMMON.admit_mutation_equivalences(ROOT, self.scope, prospective)
        stale: dict[str, object] = {**prospective, "mutation_equivalences": self.historical_entries}
        with patch.object(wrapper.COMMON, "read_analysis_json", return_value=stale):
            with self.assertRaisesRegex(wrapper.Incomplete, "closed current-source equivalence"):
                wrapper.read_policy(ROOT, campaign=True, role="journal-metrics")
        self.assertEqual(wrapper.read_policy(ROOT, campaign=False, role="journal-metrics"), live)

    def test_duplicate_unknown_and_malformed_catalogs_refuse_before_product_admission(self) -> None:
        partial: dict[str, object] = {key: value for key, value in self.entries[0].items() if key != "proof"}
        cases: tuple[object, ...] = (None, {}, (), False, [None], [{}], [partial],
                                    self.entries + self.entries)
        for entries in cases:
            policy: dict[str, object] = {**self.policy, "mutation_equivalences": entries}
            with self.subTest(entries=entries):
                self.assertFalse(COMMON.journal_metric_equivalences_valid(policy))
                with patch.object(COMMON.PRODUCT, "admit_product") as product:
                    with self.assertRaises(COMMON.Incomplete):
                        COMMON.admit_mutation_equivalences(ROOT, self.scope, policy)
                    product.assert_not_called()

    def test_historical_review_is_preserved_and_cannot_be_admitted_as_current(self) -> None:
        name: str
        fixture: str
        for name, fixture in HISTORICAL_REVIEWED_FIXTURES.items():
            raw: bytes = (ROOT / "scripts/tests/fixtures" / fixture).read_bytes()
            self.assertEqual(hashlib.sha256(raw).hexdigest(), HISTORICAL_REVIEWED_INPUTS[name])
        historical: bytes = (ROOT / JOURNAL_PROOF).read_bytes()[:8019]
        self.assertEqual(hashlib.sha256(historical).hexdigest(), HISTORICAL_REVIEWED_INPUTS[JOURNAL_PROOF])
        old_binding: dict[str, object] = {"source_file_count": len(HISTORICAL_REVIEWED_INPUTS),
                                          "candidate_sha256": self.historical_entries[0]["candidate_sha256"],
                                          "inputs_sha256": dict(HISTORICAL_REVIEWED_INPUTS)}
        old_inventory: dict[str, object] = {"journal": {
            "count": 114, "sha256": "51300a007c8b3f5b13c8dd099391d11bc0320faf8af2dbd59fd8bdee71583ac3"}}
        # An entirely historical binding cannot qualify the current catalogue, and
        # copying either old record beside the current one must also refuse.
        entries: list[JournalEquivalence]
        for entries in (self.historical_entries, self.historical_entries[:1], self.historical_entries[1:]):
            old: dict[str, object] = {**self.policy, "binding": old_binding, "mutation_inventories": old_inventory,
                                      "mutation_equivalences": entries}
            self.assertFalse(COMMON.journal_metric_equivalences_valid(old))
            with patch.object(COMMON.PRODUCT, "admit_product") as product:
                with self.assertRaisesRegex(COMMON.Incomplete, "closed current-source equivalence"):
                    COMMON.admit_mutation_equivalences(ROOT, self.scope, old)
                product.assert_not_called()
        record: JournalEquivalence
        for record in self.historical_entries:
            mixed: dict[str, object] = {**self.policy, "mutation_equivalences": [*self.entries, record]}
            self.assertFalse(COMMON.journal_metric_equivalences_valid(mixed))

    def test_zero_and_current_reserved_count_and_acknowledgment_cannot_borrow_schema_review(self) -> None:
        schema: JournalEquivalence = self.entries[0]
        zero: JournalMutant = {**schema["mutant"], "replacement": "0",
                               "name": schema["mutant"]["name"].removesuffix("1") + "0"}
        mutant: JournalMutant
        entries: list[JournalEquivalence]
        for mutant in (zero, self.reserved_count, self.acknowledgment):
            substitute: JournalEquivalence = {**schema, "mutant": mutant}
            for entries in ([substitute], [schema, substitute]):
                policy: dict[str, object] = {**self.policy, "mutation_equivalences": entries}
                with self.subTest(mutant=mutant["name"], count=len(entries)):
                    self.assertFalse(COMMON.journal_metric_equivalences_valid(policy))
                    with patch.object(COMMON.PRODUCT, "admit_product") as product:
                        with self.assertRaisesRegex(COMMON.Incomplete, "closed current-source equivalence"):
                            COMMON.admit_mutation_equivalences(ROOT, self.scope, policy)
                        product.assert_not_called()

    def test_current_schema_descriptor_and_exact_rendered_diff_reach_inventory_receiver(self) -> None:
        # Keep the actual descriptor and diff, and isolate the inventory receiver
        # with a one-descriptor modeled roster. The original complete C168 map is
        # reconciled independently from raw producer output.
        descriptor: JournalMutant = self.entries[0]["mutant"]
        name: str = descriptor["name"]
        actual: dict[str, object] = {name: {**descriptor, "diff": SCHEMA_DIFF}}
        canonical: bytes = json.dumps({name: descriptor}, sort_keys=True, separators=(",", ":")).encode()
        binding: dict[str, int | str] = {"count": 1, "sha256": hashlib.sha256(canonical).hexdigest()}
        policy: dict[str, object] = {**self.policy, "mutation_inventories": {"journal": binding}}
        with patch.object(COMMON, "JOURNAL_EQUIVALENCE_INVENTORY", binding):
            self.assertEqual(COMMON.admit_reviewed_mutation_inventories(self.scope, policy, {"journal": actual}),
                             {"journal": binding})
            changed: str | None
            for changed in (SCHEMA_DIFF.replace("+        1", "+        0"), SCHEMA_DIFF + " ", None):
                with self.subTest(changed=changed is None), self.assertRaisesRegex(COMMON.Incomplete, "exact rendered inventory diff"):
                    COMMON.admit_reviewed_mutation_inventories(self.scope, policy,
                        {"journal": {name: {**descriptor, "diff": changed}}})
            with self.assertRaisesRegex(COMMON.Incomplete, "reviewed count or hash"):
                COMMON.admit_reviewed_mutation_inventories(self.scope, policy,
                    {"journal": {name: {**descriptor, "replacement": "0", "diff": SCHEMA_DIFF}}})

    def test_record_candidate_source_configuration_proof_and_span_neighbors_are_refused(self) -> None:
        changes: tuple[tuple[tuple[str | int, ...], object], ...] = (
            (("mutation_equivalences", 0, "id"), "JOURNAL-E-UNKNOWN"),
            (("mutation_equivalences", 0, "id"), True),
            (("mutation_equivalences", 0, "candidate_sha256"), "a" * 64),
            (("mutation_equivalences", 0, "source_sha256"), "a" * 64),
            (("mutation_equivalences", 0, "rationale"), "Caller invented approval."),
            (("mutation_equivalences", 0, "requirement"), "foreign requirement"),
            (("mutation_equivalences", 0, "skip_function"), True),
            (("mutation_equivalences", 0, "mutant", "replacement"), "0"),
            (("mutation_equivalences", 0, "mutant", "file"), "crates/windows-platform/src/service.rs"),
            (("mutation_equivalences", 0, "mutant", "function", "return_type"), None),
            (("mutation_equivalences", 0, "mutant", "function", "span", "start", "line"), 468.0),
            (("mutation_equivalences", 0, "mutant", "span", "start", "line"), 471.0),
            (("mutation_equivalences", 0, "mutant", "span", "end", "column"), True),
            (("mutation_equivalences", 0, "mutant", "span", "start", "column"), 10),
            (("mutation_equivalences", 0, "proof", "path"), "tasks/foreign.md"),
            (("mutation_equivalences", 0, "proof", "sha256"), "a" * 64),
            (("mutation_equivalences", 0, "proof", "section"), "JOURNAL-E-UNKNOWN"),
            (("mutation_equivalences", 0, "proof", "reviewer"), "self-approved"),
            (("mutation_equivalences", 0, "proof", "verdict"), "accepted"),
            (("binding", "candidate_sha256"), "not-a-candidate"),
            (("binding", "inputs_sha256", JOURNAL_SOURCE), "a" * 64),
            (("binding", "inputs_sha256", JOURNAL_PROOF), "a" * 64),
            (("binding", "inputs_sha256", ".cargo/config.toml"), "a" * 64),
            (("binding", "inputs_sha256", "policy/analysis-tools.json"), "a" * 64),
            (("binding", "inputs_sha256", "policy/tool-manifest.json"), "a" * 64),
            (("binding", "inputs_sha256", "policy/verification-manifest.toml"), "a" * 64),
            (("binding", "inputs_sha256", "policy/rust-workspace.toml"), "a" * 64),
            (("mutation_inventories", "journal", "count"), 127.0),
            (("mutation_inventories", "journal", "count"), True),
        )
        for path, value in changes:
            policy: dict[str, object] = replaced(self.policy, path, value)
            with self.subTest(path=path, value=value):
                self.assertFalse(COMMON.journal_metric_equivalences_valid(policy))
                with patch.object(COMMON.PRODUCT, "admit_product") as product:
                    with self.assertRaises(COMMON.Incomplete):
                        COMMON.admit_mutation_equivalences(ROOT, self.scope, policy)
                    product.assert_not_called()

    def test_renamed_partial_and_crossed_direct_scopes_refuse_before_product_admission(self) -> None:
        scopes: tuple[COMMON.Scope, ...] = (
            COMMON.Scope("foreign-package", self.scope.subjects, self.scope.policy),
            COMMON.Scope("windows-platform", self.scope.subjects, "policy/renamed.json"),
            COMMON.Scope("windows-platform", (("renamed", JOURNAL_SOURCE),), self.scope.policy),
            COMMON.Scope("windows-platform", (), self.scope.policy),
            COMMON.Scope("windows-platform", self.scope.subjects + (("service", "crates/windows-platform/src/service.rs"),),
                         self.scope.policy),
            COMMON.Scope("time-core", (("other", "crates/time-core/src/lib.rs"),), "policy/time-core-analysis.json"),
            COMMON.Scope("windows-platform", self.scope.subjects, "policy/service-journal-contracts.json"),
        )
        for scope in scopes:
            for policy in (self.policy, {**self.policy, "subjects": dict(scope.subjects)}):
                with self.subTest(scope=scope, subjects=policy["subjects"]):
                    self.assertTrue(COMMON._journal_metric_equivalence_role(scope, policy))
                    with patch.object(COMMON.PRODUCT, "admit_product") as product:
                        with self.assertRaises(COMMON.Incomplete):
                            COMMON.admit_mutation_equivalences(ROOT, scope, policy)
                        product.assert_not_called()

    def test_relabeling_other_scope_cannot_hide_reserved_journal_review_markers(self) -> None:
        foreign_source: str = "crates/time-core/src/lib.rs"
        foreign: COMMON.Scope = COMMON.Scope("time-core", (("region", foreign_source),), "policy/time-core-analysis.json")
        descriptor: JournalMutant = {**self.entries[0]["mutant"], "file": foreign_source, "package": "time-core",
                                     "name": "foreign-example"}
        foreign_proof: JournalReviewProof = {"path": "tasks/foreign.md", "sha256": "a" * 64,
                                            "section": "FOREIGN-E-ONE", "reviewer": "foreign-reviewer",
                                            "verdict": "independently-justified-equivalent"}
        unrelated: JournalEquivalence = {**self.entries[0], "id": "FOREIGN-E-ONE", "mutant": descriptor,
                                         "proof": foreign_proof}
        raw: bytes = json.dumps({descriptor["name"]: descriptor}, sort_keys=True, separators=(",", ":")).encode()
        inventory: dict[str, object] = {"region": {descriptor["name"]: descriptor}}
        binding: dict[str, int | str] = {"count": 1, "sha256": hashlib.sha256(raw).hexdigest()}
        policy: dict[str, object] = {"subjects": dict(foreign.subjects), "mutation_inventories": {"region": binding},
                                      "maximum_mutants": 512, "mutation_equivalences": [unrelated]}
        self.assertFalse(COMMON._journal_metric_equivalence_role(foreign, policy))
        self.assertEqual(COMMON.admit_reviewed_mutation_inventories(foreign, policy, inventory), {"region": binding})
        markers: tuple[tuple[tuple[str | int, ...], str], ...] = (
            (("mutation_equivalences", 0, "id"), CURRENT_ID),
            (("mutation_equivalences", 0, "id"), "JOURNAL-E-SCHEMA-ONE"),
            (("mutation_equivalences", 0, "id"), "JOURNAL-E-POSTWRITE-SETTLE"),
            (("mutation_equivalences", 0, "proof", "path"), JOURNAL_PROOF),
            (("mutation_equivalences", 0, "proof", "section"), CURRENT_ID),
            (("mutation_equivalences", 0, "proof", "section"), "JOURNAL-E-POSTWRITE-SETTLE"),
            (("mutation_equivalences", 0, "proof", "reviewer"), CURRENT_REVIEWER),
            (("mutation_equivalences", 0, "proof", "reviewer"), "journal_known_persistence_plan_review"),
            (("mutation_equivalences", 0, "proof", "sha256"), REVIEWED_INPUTS[JOURNAL_PROOF]),
            (("mutation_equivalences", 0, "proof", "sha256"), HISTORICAL_REVIEWED_INPUTS[JOURNAL_PROOF]),
        )
        field: tuple[str | int, ...]
        value: str
        for field, value in markers:
            changed: dict[str, object] = replaced(policy, field, value)
            with self.subTest(field=field, value=value, consumer="inventory"):
                with self.assertRaisesRegex(COMMON.Incomplete, "Journal metrics require their exact scope"):
                    COMMON.admit_reviewed_mutation_inventories(foreign, changed, inventory)
            with self.subTest(field=field, value=value, consumer="equivalence"), \
                    patch.object(COMMON.PRODUCT, "admit_product",
                                 side_effect=AssertionError("Crossed journal marker reached product admission.")) as product:
                with self.assertRaisesRegex(COMMON.Incomplete, "Journal metrics require their exact scope"):
                    COMMON.admit_mutation_equivalences(ROOT, foreign, changed)
                product.assert_not_called()

    def test_exact_empty_compiler_contract_role_remains_separate_and_refuses_new_equivalences(self) -> None:
        scope: COMMON.Scope = COMMON.Scope("windows-platform", self.scope.subjects,
                                          "policy/service-journal-contracts.json")
        helper: ModuleType = COMMON.load_module("journal_equivalence_existing_registry_control",
                                                ROOT / "scripts/service_journal_contracts.py")
        policy: dict[str, object] = helper.policy_template()
        self.assertFalse(COMMON._journal_metric_equivalence_role(scope, policy))
        with patch.object(COMMON.PRODUCT, "admit_product") as product:
            self.assertEqual(COMMON.admit_mutation_equivalences(ROOT, scope, policy), [])
            with self.assertRaisesRegex(COMMON.Incomplete, "compiler contracts admit no mutation equivalences"):
                COMMON.admit_mutation_equivalences(ROOT, scope, {**policy, "mutation_equivalences": self.entries})
            product.assert_not_called()

    def test_changed_live_source_configuration_or_review_bytes_refuse_before_product_admission(self) -> None:
        root: Path = self.reviewed_root()
        reader: AnalysisByteReader = COMMON.read_analysis_bytes
        for changed in (JOURNAL_SOURCE, "Cargo.lock", ".cargo/config.toml", JOURNAL_PROOF,
                        "policy/analysis-tools.json", "policy/tool-manifest.json",
                        "policy/verification-manifest.toml", "policy/rust-workspace.toml"):
            def read(path: Path, *, maximum: int) -> bytes:
                data: bytes = reader(path, maximum=maximum)
                return data + b"\nchanged-review-input\n" if path == root / changed else data

            with self.subTest(changed=changed), patch.object(COMMON, "read_analysis_bytes", side_effect=read), \
                    patch.object(COMMON.PRODUCT, "admit_product") as product:
                with self.assertRaisesRegex(COMMON.Incomplete, "exact reviewed bytes"):
                    COMMON.admit_mutation_equivalences(root, self.scope, self.policy)
                product.assert_not_called()

    def test_current_manifest_cannot_substitute_for_the_c168_inventory(self) -> None:
        """Read both genuine manifests with the same historical candidate collaborator."""
        root: Path = self.reviewed_root()
        name: str = "policy/verification-manifest.toml"
        reviewed: bytes = (root / name).read_bytes()
        current: bytes = (ROOT / name).read_bytes()
        self.assertNotEqual(reviewed, current)
        with patch.object(COMMON.PRODUCT, "admit_product", return_value=({}, self.identity)) as product:
            (root / name).write_bytes(current)
            with self.assertRaisesRegex(COMMON.Incomplete, "exact reviewed bytes"):
                COMMON.admit_mutation_equivalences(root, self.scope, self.policy)
            product.assert_not_called()
            (root / name).write_bytes(reviewed)
            self.assertEqual(COMMON.admit_mutation_equivalences(root, self.scope, self.policy), self.entries)
            product.assert_called_once()

    def test_changed_current_product_cannot_reuse_the_bound_candidate(self) -> None:
        root: Path = self.reviewed_root()
        changed: dict[str, str] = {**self.identity, "changed-product-member": "a" * 64}
        with patch.object(COMMON.PRODUCT, "admit_product", return_value=({}, changed)) as product:
            with self.assertRaisesRegex(COMMON.Incomplete, "complete candidate"):
                COMMON.admit_mutation_equivalences(root, self.scope, self.policy)
            product.assert_called_once_with(root)

    def test_journal_review_uses_one_bounded_observation_per_record_for_hash_text_and_section(self) -> None:
        root: Path = self.reviewed_root()
        reader: AnalysisByteReader = COMMON.read_analysis_bytes
        original_digest: Callable[[Path], str] = COMMON.PRODUCT.sha256
        original_text: Callable[..., str] = Path.read_text
        proof_path: Path = root / JOURNAL_PROOF
        original: bytes = reader(proof_path, maximum=65536)
        cases: tuple[tuple[str, bytes], ...] = (
            ("valid", original), ("changed", original + b"\nchanged-proof\n"),
            ("missing-section", b"# Synthetic reader control without the admitted section.\n"),
            ("duplicate-section", b"## JOURNAL-E-SCHEMA-ONE-C168\n## JOURNAL-E-SCHEMA-ONE-C168\n"),
            ("invalid-utf8", b"\xff"),
        )
        for mode, observed in cases:
            # Missing/duplicate sections and invalid UTF-8 use a self-consistent
            # synthetic pin to isolate text admission after hashing. This admits
            # no changed production review and writes no artifact.
            proof_digest: str = (REVIEWED_INPUTS[JOURNAL_PROOF] if mode == "changed"
                                 else hashlib.sha256(observed).hexdigest())
            identity: dict[str, str] = {**self.identity, JOURNAL_PROOF: proof_digest}
            candidate: str = hashlib.sha256(json.dumps(
                identity, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
            entries: list[JournalEquivalence] = copy.deepcopy(self.entries)
            for entry in entries:
                entry["candidate_sha256"] = candidate
                entry["proof"]["sha256"] = proof_digest
            policy: dict[str, object] = {**self.policy, "mutation_equivalences": entries,
                "binding": {"source_file_count": len(identity), "candidate_sha256": candidate,
                            "inputs_sha256": identity}}
            limits: list[int] = []

            def read(path: Path, *, maximum: int) -> bytes:
                if path == proof_path:
                    limits.append(maximum)
                    # The role's earlier pin check sees the original bytes in
                    # the changed case; the bounded proof branch sees the change.
                    return original if mode == "changed" and maximum != 65536 else observed
                return reader(path, maximum=maximum)

            def digest(path: Path) -> str:
                self.assertNotEqual(path, proof_path, "Journal proof must be hashed from its bounded read.")
                return original_digest(path)

            def read_text(path: Path, encoding: str | None = None, errors: str | None = None) -> str:
                self.assertNotEqual(path, proof_path, "Journal proof must be decoded from its bounded read.")
                return original_text(path, encoding=encoding, errors=errors)

            with self.subTest(mode=mode), \
                    patch.object(COMMON, "JOURNAL_EQUIVALENCE_PROOF_SHA256", proof_digest), \
                    patch.object(COMMON, "read_analysis_bytes", side_effect=read), \
                    patch.object(COMMON.PRODUCT, "admit_product", return_value=({}, identity)), \
                    patch.object(COMMON.PRODUCT, "sha256", side_effect=digest), \
                    patch.object(Path, "read_text", read_text):
                if mode == "valid":
                    self.assertEqual(COMMON.admit_mutation_equivalences(root, self.scope, policy), entries)
                else:
                    with self.assertRaisesRegex(COMMON.Incomplete, "Journal review"):
                        COMMON.admit_mutation_equivalences(root, self.scope, policy)
                self.assertEqual(limits.count(65536), 1)

    @staticmethod
    def synthetic_mutation_report(mutants: tuple[JournalMutant, ...], summaries: tuple[str, ...]) -> dict[str, object]:
        outcomes: list[dict[str, object]] = []
        for index, summary in enumerate(("Success", *summaries)):
            phases: list[dict[str, object]] = []
            for phase in (("Build",) if summary == "Unviable" else ("Build", "Test")):
                failed: bool = summary == "Unviable" or (summary == "CaughtMutant" and phase == "Test")
                argv: list[str] = ["cargo", "test", *(["--no-run"] if phase == "Build" else []),
                                   "--verbose", "--package=windows-platform@0.0.0", "--message-format=json", "--frozen"]
                status: str | dict[str, int] = {"Failure": 101} if failed else "Success"
                if summary == "Timeout" and phase == "Test":
                    status = "Timeout"
                phases.append({"phase": phase, "argv": argv, "duration": 0.01, "process_status": status})
            scenario: str | dict[str, JournalMutant] = "Baseline" if index == 0 else {"Mutant": mutants[index - 1]}
            outcomes.append({"scenario": scenario, "summary": summary, "phase_results": phases})
        return {"cargo_mutants_version": "27.1.0", "total_mutants": len(mutants), "outcomes": outcomes,
                "caught": summaries.count("CaughtMutant"), "missed": summaries.count("MissedMutant"),
                "unviable": summaries.count("Unviable"), "timeout": summaries.count("Timeout"), "success": 0}

    def test_historical_synthetic_counts_preserve_original_two_entry_accounting(self) -> None:
        # Four synthetic outcomes exercise accounting only, not the reviewed
        # complete 114-descriptor inventory or any observed campaign score.
        neighbor: JournalMutant = copy.deepcopy(self.historical_entries[0]["mutant"])
        neighbor.update(name="synthetic-caught-neighbor", replacement="0")
        mutants: tuple[JournalMutant, ...] = (neighbor, self.historical_entries[0]["mutant"],
                                                     self.historical_entries[1]["mutant"], self.historical_settlement)
        expected: dict[str, JournalMutant] = {mutant["name"]: mutant for mutant in mutants}


        report: dict[str, object] = self.synthetic_mutation_report(mutants, ("CaughtMutant", "MissedMutant", "MissedMutant", "CaughtMutant"))
        result: dict[str, object] = COMMON.mutation_counts(self.scope, report, expected, JOURNAL_SOURCE,
                                                         native_exit_code=2, equivalences=self.historical_entries)
        self.assertEqual((result["killed"], result["survived"], result["excluded"]), (2, 2, 2))
        self.assertEqual((result["raw_denominator"], result["adjusted_denominator"], result["native_exit_code"]), (4, 2, 2))
        self.assertEqual(result["raw_viable_killed_percent"], 50)
        self.assertEqual(result["adjusted_viable_killed_percent"], 100)
        self.assertTrue(result["gate_passed"])
        for reviewed_index in (1, 2):
            for summary, killed, unviable in (("CaughtMutant", 3, 0), ("Unviable", 2, 1)):
                with self.subTest(reviewed_index=reviewed_index, summary=summary):
                    summaries: list[str] = ["CaughtMutant", "MissedMutant", "MissedMutant", "CaughtMutant"]
                    summaries[reviewed_index] = summary
                    changed: dict[str, object] = self.synthetic_mutation_report(mutants, tuple(summaries))
                    # One actual miss remains. Native exit 2 and the other
                    # reviewed record admit the same complete outcome report.
                    admitted: dict[str, object] = COMMON.mutation_counts(
                        self.scope, changed, expected, JOURNAL_SOURCE,
                        native_exit_code=2, equivalences=[self.historical_entries[2 - reviewed_index]])
                    self.assertEqual((admitted["killed"], admitted["survived"], admitted["unviable"],
                                      admitted["excluded"], admitted["gate_passed"]), (killed, 1, unviable, 1, True))
                    with self.assertRaisesRegex(
                            COMMON.Incomplete, r"^Equivalence is duplicated, stale, changed or not an actual missed mutant\.$"):
                        COMMON.mutation_counts(self.scope, changed, expected, JOURNAL_SOURCE,
                                               native_exit_code=2, equivalences=self.historical_entries)
            # An unresolved timeout refuses independently of equivalence accounting.
            summaries = ["CaughtMutant", "MissedMutant", "MissedMutant", "CaughtMutant"]
            summaries[reviewed_index] = "Timeout"
            timed_out: dict[str, object] = self.synthetic_mutation_report(mutants, tuple(summaries))
            with self.subTest(reviewed_index=reviewed_index, summary="Timeout"), self.assertRaisesRegex(
                    COMMON.Incomplete, r"^Mutation qualification has unresolved native timeouts\.$"):
                COMMON.mutation_counts(self.scope, timed_out, expected, JOURNAL_SOURCE,
                                       native_exit_code=2, equivalences=self.historical_entries)
        for entries in (self.historical_entries + self.historical_entries, [{**self.historical_entries[0], "mutant": neighbor}]):
            with self.subTest(entries=entries), self.assertRaisesRegex(
                    COMMON.Incomplete, r"^Equivalence is duplicated, stale, changed or not an actual missed mutant\.$"):
                COMMON.mutation_counts(self.scope, report, expected, JOURNAL_SOURCE,
                                       native_exit_code=2, equivalences=entries)
        with self.assertRaisesRegex(COMMON.Incomplete, r"^Mutation native exit disagrees with its complete missed-mutant report\.$"):
            COMMON.mutation_counts(self.scope, report, expected, JOURNAL_SOURCE,
                                   native_exit_code=0, equivalences=self.historical_entries)
        unresolved: dict[str, object] = self.synthetic_mutation_report(mutants, ("CaughtMutant", "MissedMutant", "MissedMutant", "MissedMutant"))
        remaining: dict[str, object] = COMMON.mutation_counts(self.scope, unresolved, expected, JOURNAL_SOURCE,
            native_exit_code=2, equivalences=self.historical_entries, defer_gate=True)
        self.assertEqual((remaining["survived"], remaining["excluded"], remaining["adjusted_denominator"]), (3, 2, 2))
        self.assertEqual(remaining["unresolved_survivors"], [self.historical_settlement["name"]])
        self.assertFalse(remaining["gate_passed"])
        with self.assertRaisesRegex(COMMON.Incomplete, r"^Mutation has unresolved survivors or an adjusted kill score below 95 percent\.$"):
            COMMON.mutation_counts(self.scope, unresolved, expected, JOURNAL_SOURCE,
                                   native_exit_code=2, equivalences=self.historical_entries)

    def test_synthetic_counts_exclude_only_exact_actual_misses_and_preserve_raw_results(self) -> None:
        # Four synthetic outcomes exercise accounting only, not the reviewed
        # complete 127-descriptor inventory or any observed campaign score.
        neighbor: JournalMutant = copy.deepcopy(self.entries[0]["mutant"])
        neighbor.update(name="synthetic-caught-neighbor", replacement="0")
        mutants: tuple[JournalMutant, ...] = (neighbor, self.entries[0]["mutant"],
                                                     self.reserved_count, self.acknowledgment)
        expected: dict[str, JournalMutant] = {mutant["name"]: mutant for mutant in mutants}


        report: dict[str, object] = self.synthetic_mutation_report(mutants, ("CaughtMutant", "MissedMutant", "CaughtMutant", "CaughtMutant"))
        result: dict[str, object] = COMMON.mutation_counts(self.scope, report, expected, JOURNAL_SOURCE,
                                                         native_exit_code=2, equivalences=self.entries)
        self.assertEqual((result["killed"], result["survived"], result["excluded"]), (3, 1, 1))
        self.assertEqual((result["raw_denominator"], result["adjusted_denominator"], result["native_exit_code"]), (4, 3, 2))
        self.assertEqual(result["raw_viable_killed_percent"], 75)
        self.assertEqual(result["adjusted_viable_killed_percent"], 100)
        self.assertTrue(result["gate_passed"])
        for summary, killed, unviable in (("CaughtMutant", 4, 0), ("Unviable", 3, 1)):
            with self.subTest(summary=summary):
                changed: dict[str, object] = self.synthetic_mutation_report(
                    mutants, ("CaughtMutant", summary, "CaughtMutant", "CaughtMutant"))
                # No actual miss remains. Native exit 0 admits the report
                # without an exclusion, so the disputed entry reaches its gate.
                admitted: dict[str, object] = COMMON.mutation_counts(
                    self.scope, changed, expected, JOURNAL_SOURCE, native_exit_code=0)
                self.assertEqual((admitted["killed"], admitted["survived"], admitted["unviable"],
                                  admitted["excluded"], admitted["gate_passed"]), (killed, 0, unviable, 0, True))
                with self.assertRaisesRegex(
                        COMMON.Incomplete, r"^Equivalence is duplicated, stale, changed or not an actual missed mutant\.$"):
                    COMMON.mutation_counts(self.scope, changed, expected, JOURNAL_SOURCE,
                                           native_exit_code=0, equivalences=self.entries)
        timed_out: dict[str, object] = self.synthetic_mutation_report(
            mutants, ("CaughtMutant", "Timeout", "CaughtMutant", "CaughtMutant"))
        with self.assertRaisesRegex(COMMON.Incomplete, r"^Mutation qualification has unresolved native timeouts\.$"):
            COMMON.mutation_counts(self.scope, timed_out, expected, JOURNAL_SOURCE,
                                   native_exit_code=0, equivalences=self.entries)
        for entries in (self.entries + self.entries, [{**self.entries[0], "mutant": neighbor}]):
            with self.subTest(entries=entries), self.assertRaisesRegex(
                    COMMON.Incomplete, r"^Equivalence is duplicated, stale, changed or not an actual missed mutant\.$"):
                COMMON.mutation_counts(self.scope, report, expected, JOURNAL_SOURCE,
                                       native_exit_code=2, equivalences=entries)
        with self.assertRaisesRegex(COMMON.Incomplete, r"^Mutation native exit disagrees with its complete missed-mutant report\.$"):
            COMMON.mutation_counts(self.scope, report, expected, JOURNAL_SOURCE,
                                   native_exit_code=0, equivalences=self.entries)
        unresolved: dict[str, object] = self.synthetic_mutation_report(mutants, ("CaughtMutant", "MissedMutant", "CaughtMutant", "MissedMutant"))
        remaining: dict[str, object] = COMMON.mutation_counts(self.scope, unresolved, expected, JOURNAL_SOURCE,
            native_exit_code=2, equivalences=self.entries, defer_gate=True)
        self.assertEqual((remaining["survived"], remaining["excluded"], remaining["adjusted_denominator"]), (2, 1, 3))
        self.assertEqual(remaining["unresolved_survivors"], [self.acknowledgment["name"]])
        self.assertFalse(remaining["gate_passed"])
        with self.assertRaisesRegex(COMMON.Incomplete, r"^Mutation has unresolved survivors or an adjusted kill score below 95 percent\.$"):
            COMMON.mutation_counts(self.scope, unresolved, expected, JOURNAL_SOURCE,
                                   native_exit_code=2, equivalences=self.entries)


if __name__ == "__main__":
    unittest.main()
