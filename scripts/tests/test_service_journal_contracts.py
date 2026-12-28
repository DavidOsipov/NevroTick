"""Journal compiler-harness controls; synthetic results are not rustc evidence."""
from __future__ import annotations

import copy
import hashlib
from importlib.machinery import ModuleSpec
import importlib.util
import json
from pathlib import Path
import tempfile
import time
from types import ModuleType, SimpleNamespace
import unittest
from unittest.mock import patch

ROOT: Path = Path(__file__).resolve().parents[2]


def load_module(name: str, relative: str) -> ModuleType:
    """Load the actual configured owner, without launching a compiler or tool."""
    spec: ModuleSpec | None = importlib.util.spec_from_file_location(name, ROOT / relative)
    if spec is None or spec.loader is None:
        raise RuntimeError("Journal control helper cannot be loaded")
    module: ModuleType = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


COMMON: ModuleType = load_module("journal_control_common", "scripts/portable-analysis.py")
JOURNAL: ModuleType = load_module("journal_control_subject", "scripts/service_journal_contracts.py")
JOURNAL.bind(COMMON, ROOT)

# Independent accepted inventory: code, owned line, guarantee owner, causal call.
EXPECTED: dict[str, tuple[str, int, str, str]] = {
    "journal_correction_literal": ("E0451", 3, "Correction100ns", "Correction100ns { ticks: 0 }"),
    "journal_partial_correction_literal": (
        "E0451", 3, "PartialCorrection100ns", "PartialCorrection100ns { requested, achieved }"),
    "journal_partial_correction_mutation": (
        "E0616", 3, "PartialCorrection100ns", "partial.achieved = achieved;"),
    "journal_operation_id_literal": ("E0451", 3, "OperationId", "OperationId { value: 0 }"),
    "journal_current_guard_literal": ("E0451", 3, "CurrentGuard", "CurrentGuard {"),
    "journal_operation_literal": ("E0451", 3, "ClockOperation", "ClockOperation {"),
    "journal_rate_interval_literal": ("E0451", 3, "RateInterval", "RateInterval {"),
    "journal_rate_interval_mutation": ("E0616", 3, "RateInterval", "interval.baseline_bits = 1;"),
    "journal_rate_delivery_literal": ("E0451", 3, "RateDelivery", "RateDelivery { operation, actual }"),
    "journal_rate_delivery_mutation": ("E0616", 3, "RateDelivery", "report.actual = interval;"),
    "journal_rate_clock_substitution": ("E0308", 3, "MonotonicRateSpan", "active"),
    "journal_attempt_literal": ("E0451", 3, "EffectAttempt", "EffectAttempt { operation }"),
    "journal_owner_clone": ("E0599", 3, "JournalOwner", "owner.clone()"),
    "journal_attempt_clone": ("E0599", 3, "EffectAttempt", "attempt.clone()"),
    "journal_attempt_copy_bound": ("E0277", 3, "EffectAttempt", "needs_copy::<EffectAttempt>()"),
    "journal_attempt_clone_bound": ("E0277", 3, "EffectAttempt", "needs_clone::<EffectAttempt>()"),
    "journal_owner_clone_bound": ("E0277", 3, "JournalOwner", "needs_clone::<JournalOwner<S, B>>()"),
    "journal_reservation_proof_literal": (
        "E0451", 3, "UnattemptedReservation", "UnattemptedReservation { operation }"),
    "journal_outcome_expectation_literal": (
        "E0451", 3, "UnconfirmedOutcome", "UnconfirmedOutcome { operation, outcome }"),
    "journal_reservation_proof_clone": ("E0599", 3, "UnattemptedReservation", "proof.clone()"),
    "journal_outcome_expectation_clone": ("E0599", 3, "UnconfirmedOutcome", "outcome.clone()"),
    "journal_reservation_proof_copy_bound": (
        "E0277", 3, "UnattemptedReservation", "needs_copy::<UnattemptedReservation>()"),
    "journal_outcome_expectation_copy_bound": (
        "E0277", 3, "UnconfirmedOutcome", "needs_copy::<UnconfirmedOutcome>()"),
    "journal_reservation_proof_clone_bound": (
        "E0277", 3, "UnattemptedReservation", "needs_clone::<UnattemptedReservation>()"),
    "journal_outcome_expectation_clone_bound": (
        "E0277", 3, "UnconfirmedOutcome", "needs_clone::<UnconfirmedOutcome>()"),
    "journal_reservation_readback_without_capability": (
        "E0277", 3, "ReservationReadbackStorage", "owner.reconcile_unattempted_reservation()"),
    "journal_outcome_readback_without_capability": (
        "E0277", 3, "OutcomeReadbackStorage", "owner.reconcile_uncertain_outcome()"),
    "journal_execution_wrapper_discard": ("unused_must_use", 5, "Execution", "wrapper();"),
    "journal_effect_result_wrapper_discard": ("unused_must_use", 5, "EffectResult", "wrapper();"),
    "journal_attempt_wrapper_discard": ("unused_must_use", 5, "EffectAttempt", "wrapper(attempt);"),
}
MUST_USE: tuple[str, ...] = (
    "journal_execution_wrapper_discard", "journal_effect_result_wrapper_discard",
    "journal_attempt_wrapper_discard",
)
LIBRARY_BASENAME: str = "libwindows_platform.rlib"
METADATA_BASENAME: str = "libwindows_platform-0123456789abcdef.rmeta"


def span(path: str, line: int, text: str, *, primary: bool = True) -> dict[str, object]:
    """Author a complete raw rustc span with an independently selected source call."""
    return {"file_name": path, "byte_start": 0, "byte_end": len(text),
            "line_start": line, "line_end": line, "column_start": 1,
            "column_end": len(text) + 1, "is_primary": primary,
            "text": [{"text": text, "highlight_start": 1, "highlight_end": len(text) + 1}],
            "label": None, "suggested_replacement": None,
            "suggestion_applicability": None, "expansion": None}


def diagnostic(name: str) -> dict[str, object]:
    """Keep expected code, owner and source line independent of the registry implementation."""
    code: str
    line: int
    owner: str
    call: str
    code, line, owner, call = EXPECTED[name]
    message: str
    if code == "unused_must_use":
        message = f"unused `{owner}` that must be used"
    elif name == "journal_partial_correction_literal":
        message = "fields `requested` and `achieved` of struct `PartialCorrection100ns` are private"
    elif name == "journal_partial_correction_mutation":
        message = "field `achieved` of struct `PartialCorrection100ns` is private"
    elif name == "journal_rate_interval_literal":
        message = "fields `active`, `monotonic`, `aggregate_bits` and `baseline_bits` of struct `RateInterval` are private"
    elif name == "journal_rate_interval_mutation":
        message = "field `baseline_bits` of struct `RateInterval` is private"
    elif name == "journal_rate_delivery_literal":
        message = "fields `operation` and `actual` of struct `RateDelivery` are private"
    elif name == "journal_rate_delivery_mutation":
        message = "field `actual` of struct `RateDelivery` is private"
    elif name == "journal_rate_clock_substitution":
        message = "mismatched types: expected `MonotonicRateSpan`, found `ActiveRateSpan`"
    elif code == "E0451":
        field: str = "ticks" if owner == "Correction100ns" else "value" if owner == "OperationId" else "operation"
        message = (f"fields `operation` and `outcome` of struct `{owner}` are private"
                   if owner == "UnconfirmedOutcome" else f"field `{field}` of struct `{owner}` is private")
    elif code == "E0599":
        message = f"no method named `clone` found for struct `{owner}`"
    else:
        bound: str
        if name.endswith("_copy_bound"):
            bound = f"{owner}: Copy"
        elif name.endswith("_clone_bound"):
            bound = f"{owner}: Clone"
        else:
            bound = f"S: {owner}"
        message = f"the trait bound `{bound}` is not satisfied"
    return {"$message_type": "diagnostic", "message": message,
            "code": {"code": code, "explanation": None}, "level": "error",
            "spans": [span(f"/work/contract-inputs/{name}.rs", line, call)],
            "children": [], "rendered": None}


def raw_result(*records: dict[str, object]) -> dict[str, object]:
    """Retain synthetic raw JSON and failure fields without diagnostic rewriting."""
    return {"exit_code": 1, "failure": None,
            "output": "\n".join(json.dumps(record) for record in records)}


def abort_summary(errors: int = 1) -> dict[str, object]:
    """Construct only a separately counted uncoded abort record."""
    return {"$message_type": "diagnostic", "message":
                f"aborting due to {errors} previous error" + ("s" if errors != 1 else ""),
            "code": None, "level": "error", "spans": [], "children": [], "rendered": None}


class JournalRegistryControls(unittest.TestCase):
    """Pin the restrictions and their concrete legal neighbors."""

    def test_exact_owned_causes_and_primary_lines(self) -> None:
        cases: dict[str, dict[str, object]] = JOURNAL.contract_examples()
        self.assertEqual(set(cases), set(EXPECTED))
        self.assertEqual(len(cases), 30)
        self.assertEqual(len({case["source"] for case in cases.values()}), 30)
        self.assertEqual(sum(case["kind"] == "rust-error" for case in cases.values()), 27)
        self.assertEqual(sum(case["kind"] == "must-use" for case in cases.values()), 3)
        for name, (code, line, owner, call) in EXPECTED.items():
            with self.subTest(name=name):
                case: dict[str, object] = cases[name]
                self.assertEqual(set(case), {"source", "kind", "code", "line", "tokens", "call", "legal_neighbor"})
                self.assertEqual((case["code"], case["line"]), (code, line))
                self.assertEqual(case["kind"], "must-use" if name in MUST_USE else "rust-error")
                self.assertIn(owner, case["tokens"])
                self.assertIn(call, case["source"].splitlines()[line - 1])
                self.assertTrue(case["call"])
                self.assertTrue(case["legal_neighbor"])

    def test_copy_clone_and_wrappers_are_independent_guarantees(self) -> None:
        cases: dict[str, dict[str, object]] = JOURNAL.contract_examples()
        for name in ("journal_owner_clone", "journal_owner_clone_bound"):
            owner_source: str = cases[name]["source"]
            self.assertIn("JournalStorage + Clone", owner_source)
            self.assertIn("CurrentAuthority + Clone", owner_source)
        for name in ("journal_attempt_copy_bound", "journal_reservation_proof_copy_bound",
                     "journal_outcome_expectation_copy_bound"):
            with self.subTest(name=name):
                copy_source: str = cases[name]["source"]
                self.assertIn("<T: Copy>", copy_source)
                self.assertNotIn("Clone", copy_source)
        neighbor: str
        for name, neighbor in (
                ("journal_reservation_proof_clone_bound", "confirm_uncertain_reservation"),
                ("journal_outcome_expectation_clone_bound", "confirm_uncertain_outcome"),
                ("journal_attempt_clone_bound", "attempt_wrapper"),
                ("journal_owner_clone_bound", "move_owner")):
            with self.subTest(name=name):
                clone_source: str = cases[name]["source"]
                self.assertIn("<T: Clone>", clone_source)
                self.assertNotIn("Copy", clone_source)
                self.assertNotIn(".clone()", clone_source)
                self.assertEqual(cases[name]["legal_neighbor"], neighbor)
        self.assertIn("needs_clone::<ClockOperation>()", JOURNAL.legal_contract_source())
        for name in MUST_USE:
            with self.subTest(name=name):
                source: str = cases[name]["source"]
                self.assertIn("#![deny(unused_must_use)]", source)
                self.assertIn(f"-> {EXPECTED[name][2]}", source)
                self.assertNotIn("#[must_use", source)
                self.assertNotIn("Result<", source)
                self.assertNotIn("Option<", source)
                self.assertIn(EXPECTED[name][3], source.splitlines()[4])


class JournalPolicyControls(unittest.TestCase):
    """Refuse role/schema substitution while retaining an explicit unbound preparation."""

    def test_preparation_is_closed_to_journal_and_never_execution_admission(self) -> None:
        policy: dict[str, object] = JOURNAL.policy_template()
        self.assertEqual(policy["schema_version"], 1)
        self.assertEqual(policy["package"], "windows-platform")
        self.assertEqual(policy["subjects"], {"journal": "crates/windows-platform/src/clock_journal.rs"})
        self.assertIsNone(policy["binding"])
        JOURNAL.validate_policy(policy, require_binding=False)
        with self.assertRaises(COMMON.Incomplete):
            JOURNAL.validate_policy(policy)
        for change in (
            {"schema_version": True}, {"schema_version": 1.0}, {"schema_version": 7},
            {"package": "time-domain"}, {"tool_admission_profile": "full"},
            {"subjects": {}}, {"subjects": {"journal": "crates/windows-platform/src/diagnostics.rs"}},
            {"subjects": {"diagnostics": "crates/windows-platform/src/clock_journal.rs"}},
            {"subjects": {"journal": "crates/windows-platform/src/clock_journal.rs", "foreign": "other.rs"}},
            {"foreign": True},
        ):
            with self.subTest(change=change), self.assertRaises(COMMON.Incomplete):
                JOURNAL.validate_policy({**policy, **change}, require_binding=False)

    def test_missing_binding_and_partial_or_invalid_binding_cannot_execute(self) -> None:
        policy: dict[str, object] = JOURNAL.policy_template()
        for binding in ({}, {"candidate_sha256": "a" * 64}, True, [], "bound"):
            with self.subTest(binding=binding), self.assertRaises(COMMON.Incomplete):
                JOURNAL.validate_policy({**policy, "binding": binding})
        absent: dict[str, object] = copy.deepcopy(policy)
        del absent["binding"]
        with self.assertRaises(COMMON.Incomplete):
            JOURNAL.validate_policy(absent, require_binding=False)

    def test_complete_bound_neighbor_and_each_binding_identity_guard(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            session: SyntheticSession = SyntheticSession(Path(temporary))
            JOURNAL.validate_policy(session.policy)
            binding: dict[str, object] = session.policy["binding"]
            inputs: dict[str, str] = binding["inputs_sha256"]
            missing: dict[str, str] = dict(inputs)
            del missing[next(iter(missing))]
            variants: tuple[dict[str, object], ...] = (
                {"source_file_count": True}, {"source_file_count": 0},
                {"candidate_sha256": "not-a-digest"},
                {"inputs_sha256": missing}, {"inputs_sha256": {**inputs, "foreign.rs": "a" * 64}},
                {"inputs_sha256": {**inputs, next(iter(inputs)): "bad"}},
            )
            for variant in variants:
                with self.subTest(variant=variant), self.assertRaises(COMMON.Incomplete):
                    JOURNAL.validate_policy({**session.policy, "binding": {**binding, **variant}})

    def test_exact_limits_case_counts_and_role_cannot_drift(self) -> None:
        policy: dict[str, object] = JOURNAL.policy_template()
        fixed: dict[str, object] = {
            "admission_status": "admitted-service-journal-contracts-only", "lane": "contracts",
            "target": "ordinary-host", "host": "x86_64-unknown-linux-gnu", "profile": "debug",
            "features": [], "jobs": 6, "test_threads": 1, "contracts_wall_seconds": 300,
            "library_seconds": 120, "compiler_seconds": 15, "legal_build_seconds": 30,
            "legal_seconds": 15, "negative_count": 30, "e_code_count": 27, "must_use_count": 3,
            "legal_count": 1, "library_build_count": 1, "campaigns_admitted": False,
            "native_execution": False, "formal_execution": False,
        }
        self.assertEqual({key: policy[key] for key in fixed}, fixed)
        self.assertEqual(set(policy["negative_cases"]), set(EXPECTED))
        for key, value in fixed.items():
            replacement: object = (value + 1 if type(value) is int else
                                   not value if type(value) is bool else
                                   ["foreign"] if type(value) is list else "foreign")
            with self.subTest(key=key), self.assertRaises(COMMON.Incomplete):
                JOURNAL.validate_policy({**policy, key: replacement}, require_binding=False)
        for mode in ("missing", "extra", "wrong-code", "wrong-kind", "wrong-owner"):
            cases: dict[str, dict[str, object]] = copy.deepcopy(policy["negative_cases"])
            if mode == "missing":
                del cases["journal_attempt_copy_bound"]
            elif mode == "extra":
                cases["foreign"] = copy.deepcopy(cases["journal_attempt_literal"])
            elif mode == "wrong-code":
                cases["journal_attempt_copy_bound"]["code"] = "E0599"
            elif mode == "wrong-kind":
                cases["journal_execution_wrapper_discard"]["kind"] = "rust-error"
            else:
                cases["journal_execution_wrapper_discard"]["tokens"] = ["EffectResult", "must be used"]
            with self.subTest(mode=mode), self.assertRaises(COMMON.Incomplete):
                JOURNAL.validate_policy({**policy, "negative_cases": cases}, require_binding=False)


class JournalCauseControls(unittest.TestCase):
    """Exercise the actual strict receivers with independent synthetic diagnostics."""

    def classify(self, name: str, result: object) -> None:
        """Dispatch the real classifier with the registered specimen and owned path."""
        case: dict[str, object] = JOURNAL.contract_examples()[name]
        path: str = f"/work/contract-inputs/{name}.rs"
        if name in MUST_USE:
            COMMON.compiler_must_use_cause(result, case, path)
        else:
            COMMON.compiler_cause(result, case, path)

    def test_each_exact_cause_and_optional_counted_summary_accepts(self) -> None:
        for name in EXPECTED:
            for summarized in (False, True):
                with self.subTest(name=name, summarized=summarized):
                    records: list[dict[str, object]] = [diagnostic(name)]
                    if summarized:
                        records.append(abort_summary())
                    self.classify(name, raw_result(*records))

    def test_must_use_rejects_each_swapped_type_with_the_right_lint_and_call(self) -> None:
        for name in MUST_USE:
            for other in MUST_USE:
                if name != other:
                    wrong: dict[str, object] = diagnostic(name)
                    wrong["message"] = f"unused `{EXPECTED[other][2]}` that must be used"
                    with self.subTest(name=name, other=other), self.assertRaises(COMMON.Incomplete):
                        self.classify(name, raw_result(wrong))

    def test_must_use_wrong_main_type_cannot_borrow_expected_type_from_note_or_label(self) -> None:
        for name in MUST_USE:
            owner: str = EXPECTED[name][2]
            foreign: str = "EffectResult" if owner == "Execution" else "Execution"
            for location in ("child", "label"):
                wrong: dict[str, object] = diagnostic(name)
                wrong["message"] = f"unused `{foreign}` that must be used"
                if location == "child":
                    wrong["children"] = [{"message": f"expected `{owner}` that must be used",
                        "code": None, "level": "note", "spans": [], "children": [], "rendered": None}]
                else:
                    primary: dict[str, object] = span(f"/work/contract-inputs/{name}.rs", 5, EXPECTED[name][3])
                    primary["label"] = f"expected `{owner}` that must be used"
                    wrong["spans"] = [primary]
                with self.subTest(name=name, location=location), self.assertRaises(COMMON.Incomplete):
                    self.classify(name, raw_result(wrong))

    def test_must_use_rejects_wrong_code_level_primary_file_line_and_call(self) -> None:
        for name in MUST_USE:
            path: str = f"/work/contract-inputs/{name}.rs"
            call: str = EXPECTED[name][3]
            variants: list[dict[str, object]] = [
                {"code": {"code": "E0308", "explanation": None}},
                {"code": {"code": "unused_imports", "explanation": None}}, {"level": "warning"},
                {"spans": [span(path, 4, call)]}, {"spans": [span("/work/foreign.rs", 5, call)]},
                {"spans": [span(path, 5, call, primary=False)]},
                {"spans": [span(path, 5, "other_wrapper();")]},
                {"spans": [span(path, 5, call), span("/work/foreign.rs", 5, call)]},
            ]
            for variant in variants:
                with self.subTest(name=name, variant=variant), self.assertRaises(COMMON.Incomplete):
                    self.classify(name, raw_result({**diagnostic(name), **variant}))

    def test_must_use_rejects_extra_errors_and_inconsistent_summaries(self) -> None:
        for name in MUST_USE:
            intended: dict[str, object] = diagnostic(name)
            extra: dict[str, object] = diagnostic("journal_attempt_literal")
            variants: tuple[list[dict[str, object]], ...] = (
                [intended, intended], [intended, extra], [extra, intended],
                [intended, abort_summary(2)], [abort_summary(), intended],
                [intended, abort_summary(), abort_summary()],
            )
            for records in variants:
                with self.subTest(name=name, records=records), self.assertRaises(COMMON.Incomplete):
                    self.classify(name, raw_result(*records))

    def test_must_use_rejects_malformed_results_and_infrastructure(self) -> None:
        name: str = "journal_execution_wrapper_discard"
        healthy: dict[str, object] = raw_result(diagnostic(name))
        variants: tuple[object, ...] = (
            None, [], {"exit_code": 1, "output": healthy["output"]},
            {**healthy, "exit_code": 0}, {**healthy, "exit_code": True}, {**healthy, "exit_code": -9},
            {**healthy, "failure": "timeout"}, {**healthy, "output": ""},
            {**healthy, "output": b"invalid"}, {**healthy, "output": "{"},
            {**healthy, "output": "[]"}, {**healthy, "output": str(healthy["output"]) + "\nnot-json"},
        )
        for result in variants:
            with self.subTest(result=result), self.assertRaises(COMMON.Incomplete):
                self.classify(name, result)
        for message in ("failed to spawn compiler", "internal compiler error", "no space left on device"):
            wrong: dict[str, object] = diagnostic(name)
            wrong["message"] = f"unused `Execution` that must be used; {message}"
            with self.subTest(message=message), self.assertRaises(COMMON.Incomplete):
                self.classify(name, raw_result(wrong))

    def test_must_use_rejects_malformed_schema_and_duplicate_keys(self) -> None:
        name: str = "journal_execution_wrapper_discard"
        variants: tuple[dict[str, object], ...] = (
            {"children": None}, {"spans": "invalid"}, {"rendered": 1}, {"$message_type": "artifact"},
            {"message": True}, {"code": {"code": "unused_must_use", "explanation": []}},
        )
        for variant in variants:
            with self.subTest(variant=variant), self.assertRaises(COMMON.Incomplete):
                self.classify(name, raw_result({**diagnostic(name), **variant}))
        duplicate: str = json.dumps(diagnostic(name)).replace('"level": "error"',
                                                            '"level": "warning", "level": "error"')
        with self.assertRaises(COMMON.Incomplete):
            self.classify(name, {"exit_code": 1, "failure": None, "output": duplicate})

    def test_legacy_e_receiver_stays_strict_and_rejects_lint_specimens(self) -> None:
        for name in MUST_USE:
            case: dict[str, object] = JOURNAL.contract_examples()[name]
            with self.subTest(name=name), self.assertRaises(COMMON.Incomplete):
                COMMON.compiler_cause(raw_result(diagnostic(name)), case,
                                      f"/work/contract-inputs/{name}.rs")
        for name in ("journal_correction_literal", "journal_owner_clone", "journal_attempt_copy_bound",
                     "journal_owner_clone_bound", "journal_attempt_clone_bound"):
            self.classify(name, raw_result(diagnostic(name)))
            for variant in ({"message": "unrelated u8 and u16"},
                            {"code": {"code": "E0432", "explanation": None}},
                            {"spans": [span("/work/foreign.rs", 3, EXPECTED[name][3])]}):
                with self.subTest(name=name, variant=variant), self.assertRaises(COMMON.Incomplete):
                    self.classify(name, raw_result({**diagnostic(name), **variant}))


class SyntheticSession:
    """Model dispatch/custody hooks only; no command in this control is executed."""

    def __init__(self, work: Path, *, mode: str = "healthy") -> None:
        self.root: Path = ROOT
        self.work: Path = work / "work"
        self.work.mkdir(mode=0o700)
        self.stable: Path = work / "stable"
        self.source: Path = self.work / "source"
        self.vendor: Path = work / "vendor"
        self.tools: Path = work / "tools"
        self.config: Path = self.work / "cargo-home/config.toml"
        self.payload_readonly: list[Path] = [self.stable / name for name in ("bin", "etc", "lib", "libexec", "share")]
        self.protected_islands: dict[Path, object] = {}
        for path in [self.source, self.vendor, self.tools, *self.payload_readonly,
                     *(self.work / name for name in ("home", "tmp", "cargo-home", "target"))]:
            path.mkdir(mode=0o700, parents=True, exist_ok=True)
        self.config.write_text('[source.crates-io]\nreplace-with="reviewed"\n[source.reviewed]\ndirectory='
                               + json.dumps(str(self.vendor)) + '\n', encoding="utf-8")
        self.mode: str = mode
        self.events: list[str] = []
        self.finished: bool = False
        inventories: list[dict[str, object]] = [{"name": "stable", "entries": 5, "sha256": "c" * 64}]
        self.report: dict[str, object] = {"lanes": [], "work": str(self.work),
            "analysis_admission": {"profile": "stable-core",
                                   "readonly_roots": [str(path) for path in self.payload_readonly],
                                   "inventories": inventories},
            "analysis_admission_after": {"profile": "stable-core", "inventories": inventories,
                                         "unchanged": True}}
        self.product_identity: dict[str, str] = {"synthetic-fixture": "d" * 64}
        self.candidate_sha256: str = COMMON.canonical_sha256(self.product_identity)
        self.policy: dict[str, object] = JOURNAL.policy_template()
        inputs: dict[str, str] = {}
        cargo_inputs: dict[str, bytes] = {
            "Cargo.lock": b'version=4\n[[package]]\nname="windows-platform"\nversion="0.0.0"\n',
            "crates/windows-platform/Cargo.toml": b'[package]\nname="windows-platform"\nversion="0.0.0"\n',
        }
        for relative in JOURNAL.BOUND_INPUTS:
            destination: Path = self.source / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            content: bytes = cargo_inputs.get(relative, b"synthetic frozen input: " + relative.encode())
            destination.write_bytes(content)
            inputs[relative] = hashlib.sha256(content).hexdigest()
        self.policy["binding"] = {"source_file_count": 1,
                                  "candidate_sha256": self.candidate_sha256,
                                  "inputs_sha256": inputs}
        policy_file: Path = self.source / JOURNAL.POLICY
        policy_file.parent.mkdir(parents=True, exist_ok=True)
        policy_bytes: bytes = json.dumps(self.policy).encode()
        policy_file.write_bytes(policy_bytes)
        self.source_identity: dict[str, str] = {**inputs, JOURNAL.POLICY: hashlib.sha256(policy_bytes).hexdigest()}
        self.report["source_sha256"] = self.source_identity.copy()

    def protect(self, path: Path) -> None:
        """Require a real control directory, without claiming namespace protection."""
        if not path.is_dir():
            raise AssertionError("Synthetic protection requires an existing directory")
        self.protected_islands[path] = {}

    def export_map(self) -> dict[str, dict[str, str]]:
        """Model the read-only export inventory with independently hashed fixture files."""
        prefixes: tuple[str, ...] = ("contract-inputs", "contract-deps", "contracts-legal")
        result: dict[str, dict[str, str]] = {
            "work/" + str(path.relative_to(self.work)): {"sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
            for prefix in prefixes for path in (self.work / prefix).iterdir()
        }
        result.update({"work/source/" + name: {"sha256": digest}
                       for name, digest in self.source_identity.items()})
        return result

    def finish(self) -> None:
        """Expose final custody to the independent clock control."""
        self.finished = True

    def run(self, label: str, command: list[str], timeout: int, **options: object) -> str:
        """Record fixed dispatch and return independent raw results, never run a process."""
        self.events.append(label)
        output: str = ""
        raw: dict[str, object] = {"exit_code": 0, "failure": None, "output": output}
        if label == "journal-contract-library":
            output = json.dumps({"reason": "compiler-artifact",
                "package_id": "path+file:///work/source/crates/windows-platform#0.0.0",
                "manifest_path": "/work/source/crates/windows-platform/Cargo.toml",
                "target": {"name": "windows_platform", "kind": ["lib"], "crate_types": ["lib"],
                           "src_path": "/work/source/crates/windows-platform/src/lib.rs"},
                "profile": {"test": False, "opt_level": "0",
                            "debug_assertions": True, "overflow_checks": True},
                "filenames": ["/work/target/debug/" + LIBRARY_BASENAME,
                              "/work/target/debug/deps/" + METADATA_BASENAME]})
        elif label == "journal-contract-legal-build":
            if self.mode == "legal-build-failure":
                raise COMMON.Incomplete("Synthetic legal compiler setup failure")
            (self.work / "contracts-legal" / "journal_legal").write_bytes(b"synthetic legal executable")
        elif label == "journal-contract-legal-execution":
            output = "JOURNAL_CONTRACT_LEGAL_PASS\n"
            if self.mode == "missing-legal-marker":
                output = ""
            elif self.mode == "duplicate-legal-marker":
                output *= 2
        else:
            name: str = label.removeprefix("journal-contract-")
            if name not in EXPECTED:
                raise AssertionError("Unexpected synthetic contract dispatch")
            if "journal-contract-legal-execution" not in self.events:
                raise AssertionError("A negative ran before the legal executable")
            if command[command.index("--error-format=json") + 1] != f"/work/contract-inputs/{name}.rs":
                raise AssertionError("Negative compiler input was substituted")
            raw = raw_result(diagnostic(name))
            if name == "journal_effect_result_wrapper_discard":
                if self.mode == "later-wrong-type":
                    wrong: dict[str, object] = diagnostic(name)
                    wrong["message"] = "unused `Execution` that must be used"
                    raw = raw_result(wrong)
                elif self.mode == "later-infrastructure":
                    raw["failure"] = "timeout"
            output = raw["output"]
        if label == "journal-contract-library":
            output = "\n " + output + " \n"
        elif label.startswith("journal-contract-journal_"):
            output += "\n"
        raw["output"] = output
        islands: list[Path] = [self.source, self.config]
        for path in [*self.protected_islands, *options.get("sealed", ())]:
            if path not in islands:
                islands.append(path)
        wrapped: list[str] = COMMON.RUNTIME.sandbox_command(self.root, self.work, command,
            readonly=[*self.payload_readonly, self.vendor, self.tools], sealed=islands,
            path_dirs=[self.stable / "bin", self.tools], cwd=self.source,
            environment={"RUSTC": str(self.stable / "bin/rustc"),
                         "RUSTDOC": str(self.stable / "bin/rustdoc"), "RUST_TEST_THREADS": "6"},
            mode="ordinary", cpu_seconds=min(timeout, 600), build_jobs=6)
        if self.mode == "wrong-wrapper":
            wrapped[wrapped.index("--unshare-all")] = "--unshare-user"
        self.report["lanes"].append({"lane": label, "command": wrapped, **raw})
        returned: str = output if options.get("expected_error") or options.get("negative") else output.strip()
        if self.mode == "wrong-return":
            returned += "foreign"
        elif self.mode == "normalized-negative" and label.startswith("journal-contract-journal_"):
            returned = output.strip()
        return returned


class JournalDispatchControls(unittest.TestCase):
    """Observe positive-first order, raw-cause refusal and preserved partial progress."""

    def setUp(self) -> None:
        self.helpers = patch.object(COMMON.RUNTIME, "_helpers", return_value={
            "bwrap": "/usr/bin/bwrap", "prlimit": "/usr/bin/prlimit"})
        self.helpers.start()
        self.addCleanup(self.helpers.stop)

    def run_control(self, temporary: str, mode: str) -> tuple[SyntheticSession, dict[str, object]]:
        """Dispatch the real helper with a finite synthetic captured candidate."""
        work: Path = Path(temporary)
        session: SyntheticSession = SyntheticSession(work, mode=mode)
        dependencies: Path = session.work / "contract-deps"
        dependencies.mkdir()
        (dependencies / LIBRARY_BASENAME).write_bytes(b"synthetic dependency")
        (dependencies / METADATA_BASENAME).write_bytes(b"synthetic metadata")
        report: dict[str, object] = session.report
        with patch.object(COMMON, "copy_cargo_contract_dependencies", side_effect=lambda *_args: (session.protect(dependencies), dependencies)[1]):
            JOURNAL.contracts(session, session.policy, report, time.monotonic() + 300.0)
        return session, report

    def test_positive_executes_first_then_every_real_receiver_inspects_raw_results(self) -> None:
        session: SyntheticSession
        report: dict[str, object]
        with tempfile.TemporaryDirectory() as temporary:
            session, report = self.run_control(temporary, "healthy")
            self.assertEqual(session.events[:3], ["journal-contract-library",
                "journal-contract-legal-build", "journal-contract-legal-execution"])
            self.assertEqual(set(session.events[3:]), {f"journal-contract-{name}" for name in EXPECTED})
            self.assertEqual(len(session.events[3:]), 30)
            summary: dict[str, object] = report["journal_contracts"]
            self.assertEqual((summary["negative_count"], summary["e_code_count"], summary["must_use_count"]), (30, 27, 3))
            self.assertEqual(set(summary["negative"]), set(EXPECTED))
            self.assertTrue(summary["legal_first"])
            self.assertTrue(summary["legal_executed"])
            self.assertEqual((summary["legal_count"], summary["legal_marker_count"]), (1, 1))
            self.assertNotEqual(report.get("contracts_qualification_passed"), True)

    def test_legal_failure_or_missing_duplicate_marker_prevents_every_negative(self) -> None:
        for mode in ("legal-build-failure", "missing-legal-marker", "duplicate-legal-marker"):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as temporary:
                work: Path = Path(temporary)
                session: SyntheticSession = SyntheticSession(work, mode=mode)
                dependencies: Path = session.work / "contract-deps"
                dependencies.mkdir()
                with patch.object(COMMON, "copy_cargo_contract_dependencies", side_effect=lambda *_args: (session.protect(dependencies), dependencies)[1]):
                    with self.assertRaises(COMMON.Incomplete):
                        JOURNAL.contracts(session, session.policy, session.report, time.monotonic() + 300.0)
                self.assertFalse(set(session.events) & {f"journal-contract-{name}" for name in EXPECTED})

    def test_later_wrong_type_or_infrastructure_preserves_raw_failure_after_valid_work(self) -> None:
        for mode in ("later-wrong-type", "later-infrastructure"):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as temporary:
                work: Path = Path(temporary)
                session: SyntheticSession = SyntheticSession(work, mode=mode)
                dependencies: Path = session.work / "contract-deps"
                dependencies.mkdir()
                report: dict[str, object] = session.report
                with patch.object(COMMON, "copy_cargo_contract_dependencies", side_effect=lambda *_args: (session.protect(dependencies), dependencies)[1]):
                    with self.assertRaises(COMMON.Incomplete):
                        JOURNAL.contracts(session, session.policy, report, time.monotonic() + 300.0)
                self.assertIn("journal-contract-journal_correction_literal", session.events)
                self.assertEqual(session.events[-1], "journal-contract-journal_effect_result_wrapper_discard")
                self.assertNotEqual(report.get("contracts_qualification_passed"), True)
                self.assertEqual(session.report["lanes"][-1]["lane"], session.events[-1])


    def test_result_receiver_rejects_missing_substituted_and_incomplete_evidence(self) -> None:
        report: dict[str, object]
        with tempfile.TemporaryDirectory() as temporary:
            session, report = self.run_control(temporary, "healthy")
            JOURNAL.validate_result(report, candidate_sha256=session.candidate_sha256)
            variants: list[dict[str, object]] = []
            wrong: dict[str, object] = copy.deepcopy(report)
            wrong["journal_contracts"]["negative"].pop("journal_attempt_copy_bound")
            variants.append(wrong)
            wrong = copy.deepcopy(report)
            wrong["journal_contracts"]["negative_count"] = True
            variants.append(wrong)
            wrong = copy.deepcopy(report)
            wrong["journal_contracts"]["contract_inputs_sha256"]["journal_legal.rs"] = "0" * 64
            variants.append(wrong)
            wrong = copy.deepcopy(report)
            wrong["lanes"][3]["failure"] = "timeout"
            variants.append(wrong)
            wrong = copy.deepcopy(report)
            wrong["lanes"][1], wrong["lanes"][3] = wrong["lanes"][3], wrong["lanes"][1]
            variants.append(wrong)
            for wrong in variants:
                with self.subTest(count=wrong["journal_contracts"]["negative_count"]), self.assertRaises(COMMON.Incomplete):
                    JOURNAL.validate_result(wrong, candidate_sha256=session.candidate_sha256)

    def test_wrapped_dispatch_rejects_changed_wrapper_or_return_text(self) -> None:
        for mode in ("wrong-wrapper", "wrong-return", "normalized-negative"):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as temporary:
                with self.assertRaises(COMMON.Incomplete):
                    self.run_control(temporary, mode)
        with tempfile.TemporaryDirectory() as temporary:
            session, report = self.run_control(temporary, "healthy")
            self.assertTrue(report["lanes"][0]["output"].startswith("\n "))
            self.assertTrue(report["lanes"][3]["output"].endswith("\n"))
            self.assertEqual(report["lanes"][0]["command"][0], "/usr/bin/bwrap")
            JOURNAL.validate_result(report, candidate_sha256=session.candidate_sha256)

    def test_receiver_checks_entire_wrapper_and_precise_inner_payload(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            session, report = self.run_control(temporary, "healthy")
            variants: list[dict[str, object]] = []
            for token, replacement in (("--unshare-all", "--unshare-user"),
                    ("--as=8589934592", "--as=17179869184"),
                    ("--nproc=128", "--nproc=512"), ("--nofile=256", "--nofile=4096"),
                    ("--cpu=120", "--cpu=121"), ("--clearenv", "--new-session")):
                wrong: dict[str, object] = copy.deepcopy(report)
                command: list[str] = wrong["lanes"][0]["command"]
                command[command.index(token)] = replacement
                variants.append(wrong)
            for token in ("RUST_TEST_THREADS", "RUSTC", "CARGO_BUILD_JOBS", "PATH"):
                wrong = copy.deepcopy(report)
                command = wrong["lanes"][0]["command"]
                command[command.index(token) + 1] += "foreign"
                variants.append(wrong)
            for lane_index, token in ((0, str(session.vendor)), (1, str(session.work / "contract-inputs")),
                                      (2, str(session.work / "contracts-legal")),
                                      (3, "/work/contract-inputs/journal_correction_literal.rs")):
                wrong = copy.deepcopy(report)
                command = wrong["lanes"][lane_index]["command"]
                command[command.index(token)] += "foreign"
                variants.append(wrong)
            wrong = copy.deepcopy(report)
            wrong["lanes"][2]["command"] = ["/work/contracts-legal/journal_legal"]
            variants.append(wrong)
            for wrong in variants:
                with self.subTest(command=wrong["lanes"][0]["command"]), self.assertRaises(COMMON.Incomplete):
                    JOURNAL.validate_result(wrong, candidate_sha256=session.candidate_sha256)
            JOURNAL.validate_result(report, candidate_sha256=session.candidate_sha256)

    def test_receiver_rejects_missing_crossed_and_malformed_context_and_accepts_lower_cap(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            session, report = self.run_control(temporary, "healthy")
            variants: list[dict[str, object]] = []
            for key, value in (("root", str(session.work)), ("work", str(session.source)),
                               ("stable", str(session.vendor)), ("vendor", str(session.stable)),
                               ("foreign", "ignored"), ("child_cpu_seconds", [])):
                wrong: dict[str, object] = copy.deepcopy(report)
                wrong["journal_runtime_context"][key] = value
                variants.append(wrong)
            for value in (True, 0, 121, "120"):
                wrong = copy.deepcopy(report)
                wrong["journal_runtime_context"]["child_cpu_seconds"]["journal-contract-library"] = value
                variants.append(wrong)
            wrong = copy.deepcopy(report)
            del wrong["journal_runtime_context"]
            variants.append(wrong)
            wrong = copy.deepcopy(report)
            del wrong["journal_runtime_context"]["child_cpu_seconds"]["journal-contract-legal-build"]
            variants.append(wrong)
            for wrong in variants:
                with self.subTest(context=wrong.get("journal_runtime_context")), self.assertRaises(COMMON.Incomplete):
                    JOURNAL.validate_result(wrong, candidate_sha256=session.candidate_sha256)
            lower: dict[str, object] = copy.deepcopy(report)
            lower["journal_runtime_context"]["child_cpu_seconds"]["journal-contract-library"] = 1
            command: list[str] = lower["lanes"][0]["command"]
            command[command.index("--cpu=120")] = "--cpu=1"
            JOURNAL.validate_result(lower, candidate_sha256=session.candidate_sha256)
            (session.work / "target").rmdir()
            with self.assertRaises(COMMON.Incomplete):
                JOURNAL.validate_result(report, candidate_sha256=session.candidate_sha256)
            self.assertFalse((session.work / "target").exists())

    def test_result_and_export_reject_each_inconsistent_compiler_fact(self) -> None:
        exporter: ModuleType = load_module("journal_control_consistency_export", "scripts/run-service-analysis.py")
        session: SyntheticSession
        report: dict[str, object]
        with tempfile.TemporaryDirectory() as temporary:
            session, report = self.run_control(temporary, "healthy")
            report["journal_custody_finished"] = True
            report["contracts_qualification_passed"] = True
            source: exporter.JournalSource = exporter.JournalSource(session.candidate_sha256, session.source_identity)
            exported: dict[str, dict[str, str]] = session.export_map()
            wrong_candidate: dict[str, object] = copy.deepcopy(report)
            wrong_candidate["journal_contracts"]["candidate_sha256"] = "a" * 64
            wrong_exit: dict[str, object] = copy.deepcopy(report)
            wrong_exit["journal_contracts"]["negative"]["journal_reservation_proof_clone"]["exit_code"] = 2
            wrong_library: dict[str, object] = copy.deepcopy(report)
            wrong_library["journal_contracts"]["library_artifact"] = "/work/target/debug/libunrelated.rlib"
            foreign_library: dict[str, object] = copy.deepcopy(wrong_library)
            library_output: str = foreign_library["lanes"][0]["output"]
            foreign_library["lanes"][0]["output"] = library_output.replace(
                "/work/target/debug/libwindows_platform.rlib", "/work/target/debug/libunrelated.rlib")
            self.assertNotEqual(foreign_library["lanes"][0]["output"], library_output)
            intermediate: str = "libwindows_platform-0123456789abcdef.rlib"
            intermediate_path: str = "/work/target/debug/deps/" + intermediate
            unsealed_library: dict[str, object] = copy.deepcopy(report)
            unsealed_library["journal_contracts"]["library_artifact"] = intermediate_path
            unsealed_library["lanes"][0]["output"] = library_output.replace(
                "/work/target/debug/libwindows_platform.rlib", intermediate_path)
            missing_cargo: dict[str, object] = copy.deepcopy(report)
            del missing_cargo["lanes"][0]["output"]
            JOURNAL.validate_result(report, candidate_sha256=session.candidate_sha256)
            exporter.validate_journal_export(COMMON, report, exported,
                source=source, archived_source=session.source)
            changed: dict[str, object]
            reason: str
            for changed, reason in (
                    (wrong_candidate, "frozen candidate"), (wrong_exit, "raw compiler exit"),
                    (wrong_library, "raw Cargo artifact"), (missing_cargo, "raw Cargo output"),
                    (foreign_library, "wrong package or host layout"),
                    (unsealed_library, "sealed compiler library")):
                with self.subTest(consumer="result", reason=reason), self.assertRaisesRegex(COMMON.Incomplete, reason):
                    JOURNAL.validate_result(changed, candidate_sha256=session.candidate_sha256)
                with self.subTest(consumer="export", reason=reason), self.assertRaisesRegex(COMMON.Incomplete, reason):
                    exporter.validate_journal_export(COMMON, changed, exported,
                        source=source, archived_source=session.source)
            JOURNAL.validate_result(report, candidate_sha256=session.candidate_sha256)
            exporter.validate_journal_export(COMMON, report, exported,
                source=source, archived_source=session.source)
            sealed: dict[str, str] = unsealed_library["journal_contracts"]["immutable_dependencies_sha256"]
            sealed[intermediate] = sealed["libwindows_platform.rlib"]
            retained: dict[str, dict[str, str]] = {
                **exported, "work/contract-deps/" + intermediate: {"sha256": sealed[intermediate]},
            }
            JOURNAL.validate_result(unsealed_library, candidate_sha256=session.candidate_sha256)
            exporter.validate_journal_export(COMMON, unsealed_library, retained,
                source=source, archived_source=session.source)

    def test_export_requires_final_custody_and_matching_archived_inputs_and_binary(self) -> None:
        exporter: ModuleType = load_module("journal_control_export", "scripts/run-service-analysis.py")
        report: dict[str, object]
        with tempfile.TemporaryDirectory() as temporary:
            session, report = self.run_control(temporary, "healthy")
            source: exporter.JournalSource = exporter.JournalSource(session.candidate_sha256, session.source_identity)
            exported: dict[str, dict[str, str]] = session.export_map()
            with self.assertRaisesRegex(ValueError, "final custody"):
                exporter.validate_journal_export(COMMON, report, exported,
                    source=source, archived_source=session.source)
            report["journal_custody_finished"] = True
            report["contracts_qualification_passed"] = True
            exporter.validate_journal_export(COMMON, report, exported,
                source=source, archived_source=session.source)
            custody: dict[str, object] = report["analysis_admission_after"]
            for changed_custody in (None, {**custody, "inventories": []}):
                with self.subTest(custody=changed_custody), self.assertRaisesRegex(ValueError, "final tool custody"):
                    exporter.validate_journal_export(COMMON, {**report, "analysis_admission_after": changed_custody},
                        exported, source=source, archived_source=session.source)
            for name in ("work/contracts-legal/journal_legal", "work/contract-inputs/journal_legal.rs",
                         "work/contract-deps/libwindows_platform.rlib"):
                changed: dict[str, dict[str, str]] = copy.deepcopy(exported)
                changed[name]["sha256"] = "0" * 64
                with self.subTest(name=name), self.assertRaises(ValueError):
                    exporter.validate_journal_export(COMMON, report, changed,
                        source=source, archived_source=session.source)

    def test_archive_requires_raw_build_fields_and_host_library_profile(self) -> None:
        """Reject missing raw facts and wrong Cargo units at both archive readers."""
        exporter: ModuleType = load_module("journal_control_profile_export", "scripts/run-service-analysis.py")
        with tempfile.TemporaryDirectory() as temporary:
            session, report = self.run_control(temporary, "healthy")
            report["journal_custody_finished"] = True
            report["contracts_qualification_passed"] = True
            source: exporter.JournalSource = exporter.JournalSource(session.candidate_sha256, session.source_identity)
            exported: dict[str, dict[str, str]] = session.export_map()
            JOURNAL.validate_result(report, candidate_sha256=session.candidate_sha256)
            exporter.validate_journal_export(COMMON, report, exported,
                source=source, archived_source=session.source)
            missing_legal_output: dict[str, object] = copy.deepcopy(report)
            del missing_legal_output["lanes"][1]["output"]
            missing_negative_failure: dict[str, object] = copy.deepcopy(report)
            del missing_negative_failure["lanes"][3]["failure"]
            missing_sealed_metadata: dict[str, object] = copy.deepcopy(report)
            del missing_sealed_metadata["journal_contracts"]["immutable_dependencies_sha256"][METADATA_BASENAME]
            faults: list[tuple[str, dict[str, object]]] = [
                ("raw legal compiler output", missing_legal_output),
                ("raw failure field", missing_negative_failure),
                ("sealed dependency inventory", missing_sealed_metadata),
            ]
            reason: str
            variant: dict[str, object]
            artifact: dict[str, object] = json.loads(report["lanes"][0]["output"])
            profile: dict[str, object] = {
                "test": False, "opt_level": "0", "debug_assertions": True, "overflow_checks": True,
            }
            for reason, variant in (
                    ("wrong debug build profile", {"profile": {**profile, "test": True}}),
                    ("wrong debug build profile", {"profile": {**profile, "opt_level": "3"}}),
                    ("artifact inventory is incomplete", {"filenames": ["/work/target/debug/" + LIBRARY_BASENAME]})):
                changed: dict[str, object] = copy.deepcopy(report)
                changed["lanes"][0]["output"] = json.dumps({**artifact, **variant}) + "\n"
                faults.append((reason, changed))
            for reason, changed in faults:
                with self.subTest(consumer="result", reason=reason), self.assertRaisesRegex(COMMON.Incomplete, reason):
                    JOURNAL.validate_result(changed, candidate_sha256=session.candidate_sha256)
                with self.subTest(consumer="export", reason=reason), self.assertRaisesRegex(COMMON.Incomplete, reason):
                    exporter.validate_journal_export(COMMON, changed, exported,
                        source=source, archived_source=session.source)
            JOURNAL.validate_result(report, candidate_sha256=session.candidate_sha256)
            exporter.validate_journal_export(COMMON, report, exported,
                source=source, archived_source=session.source)

    def test_producer_final_custody_overrun_cannot_publish_scoped_success(self) -> None:
        producer: ModuleType = load_module("journal_control_producer", "scripts/verify-service-analysis.py")
        with tempfile.TemporaryDirectory() as temporary:
            session: SyntheticSession = SyntheticSession(Path(temporary))
            session.finished = False
            dependencies: Path = session.work / "contract-deps"
            dependencies.mkdir()
            (dependencies / LIBRARY_BASENAME).write_bytes(b"synthetic dependency")
            (dependencies / METADATA_BASENAME).write_bytes(b"synthetic metadata")
            # Exact synthetic seconds keep this final-custody case independent
            # of rounding when adding 300 seconds to the host's clock origin.
            started: float = 1000.0
            args: SimpleNamespace = SimpleNamespace(lane="contracts", deadline_monotonic=started + 300.0)
            with patch.object(producer, "ROOT", session.source), patch.object(producer, "COMMON", COMMON), \
                    patch.object(producer, "journal_module", return_value=JOURNAL), \
                    patch.object(COMMON.PRODUCT, "admit_product", return_value=({}, session.product_identity)), \
                    patch.object(COMMON, "Session", return_value=session), \
                    patch.object(COMMON, "copy_cargo_contract_dependencies", side_effect=lambda *_args: (session.protect(dependencies), dependencies)[1]), \
                    patch.object(time, "monotonic", side_effect=lambda: started + 301.0 if session.finished else started):
                with self.assertRaisesRegex(producer.Incomplete, "final custody"):
                    producer.execute_journal(args, session.report)
            self.assertTrue(session.finished)
            self.assertIsNot(session.report.get("contracts_qualification_passed"), True)


if __name__ == "__main__":
    unittest.main()
