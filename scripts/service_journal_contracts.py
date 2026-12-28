#!/usr/bin/env python3
"""Closed S3.3 compiler contracts; GNU source evidence only (GPL-2.0-only)."""
from __future__ import annotations

import hashlib
import json
import math
from pathlib import Path
import re
import time
from typing import Literal, Protocol, Sequence, TypedDict

POLICY: str = "policy/service-journal-contracts.json"
ROLE: str = "admitted-service-journal-contracts-only"
SCHEMA_VERSION: int = 1
SUBJECTS: dict[str, str] = {"journal": "crates/windows-platform/src/clock_journal.rs"}
LEGAL_NAME: str = "journal_legal"
LEGAL_MARKER: str = "JOURNAL_CONTRACT_LEGAL_PASS"
LIBRARY_MANIFEST: str = "/work/source/crates/windows-platform/Cargo.toml"
LIBRARY_HOST_ARTIFACT: re.Pattern[str] = re.compile(
    r"/work/target/debug/(?:libwindows_platform\.rlib|"
    r"(?:deps/|build/windows-platform/[a-f0-9]{16}/out/)libwindows_platform-[a-f0-9]{16}\.rlib)"
)
RESULT_SCOPE: str = "public journal compiler contracts; portable GNU source evidence only"
INPUTS: tuple[str, ...] = (
    "scripts/service_journal_contracts.py", "scripts/tests/test_service_journal_contracts.py",
    "scripts/tests/test_journal_archive.py",
    "scripts/verify-service-analysis.py", "scripts/tests/test_verify_service_analysis.py",
    "scripts/run-service-analysis.py", "scripts/portable-analysis.py", "scripts/tests/test_portable_analysis.py",
)
BOUND_INPUTS: tuple[str, ...] = (
    "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rustfmt.toml", "clippy.toml",
    ".cargo/config.toml", ".cargo/mutants.toml", "policy/rust-workspace.toml",
    "crates/windows-platform/Cargo.toml", "crates/windows-platform/src/lib.rs",
    "crates/windows-platform/src/clock_journal.rs", "crates/windows-platform/tests/clock_journal.rs", *INPUTS,
    "scripts/analysis-runtime.py", "scripts/check-analysis.py", "scripts/prepare-product.py", "scripts/verify.py",
    "scripts/slint_dependency_profile.py", "policy/verification-manifest.toml", "policy/analysis-tools.json",
    "policy/tool-manifest.json", "policy/ui-m0-dependencies.json",
)
HEX: re.Pattern[str] = re.compile(r"[a-f0-9]{64}\Z")

class Specimen(TypedDict):
    """One independently identified refusal and its legal neighbor."""
    source: str
    kind: Literal["rust-error", "must-use"]
    code: str
    line: int
    tokens: list[str]
    call: str
    legal_neighbor: str

class Binding(TypedDict):
    """Complete product and exact protected input identities."""
    source_file_count: int
    candidate_sha256: str
    inputs_sha256: dict[str, str]

class Cause(TypedDict):
    """Expected raw compiler cause, independent of rendered output."""
    code: str
    line: int
    tokens: list[str]

class LintCause(Cause):
    """Only the exact bare outcome-wrapper call qualifies."""
    call: str

class RawResult(TypedDict):
    """Actual Session child record; diagnostics are never reconstructed."""
    lane: str
    command: list[str]
    output: str
    exit_code: int | None
    failure: str | None

class RuntimeContext(TypedDict):
    """Original session coordinates and observed, never reset, child caps."""
    root: str
    work: str
    stable: str
    vendor: str
    child_cpu_seconds: dict[str, int]

class RuntimeInterface(Protocol):
    """Canonical namespace/resource constructor; executes no child."""
    def sandbox_command(self, root: Path, work: Path, command: list[str], *,
                        readonly: Sequence[Path], sealed: Sequence[Path],
                        path_dirs: Sequence[Path], cwd: Path,
                        environment: dict[str, str], mode: str, cpu_seconds: int,
                        build_jobs: int) -> list[str]: ...

class Report(TypedDict, total=False):
    """Selected fields of the existing producer report."""
    lanes: list[RawResult]
    journal_contracts: dict[str, object]
    contracts_qualification_passed: bool
    journal_runtime_context: RuntimeContext

class SessionInterface(Protocol):
    """Existing COMMON.Session owns execution and sealed islands."""
    root: Path
    stable: Path
    tools: Path
    config: Path
    payload_readonly: Sequence[Path]
    protected_islands: dict[Path, object]
    work: Path
    source: Path
    vendor: Path
    product_identity: dict[str, str]
    report: Report
    def protect(self, path: Path) -> None: ...
    def run(self, label: str, command: list[str], timeout: int, *, sealed: Sequence[Path] = (),
            specimen: Cause | None = None, negative: str | None = None,
            expected_error: str | None = None) -> str: ...

class ProductInterface(Protocol):
    """Existing exact-byte and complete-directory readers."""
    def sha256(self, path: Path) -> str: ...
    def inventory(self, path: Path) -> dict[str, object]: ...

class CommonInterface(Protocol):
    """Narrow existing artifact, attribution and custody capabilities."""
    Incomplete: type[Exception]
    PRODUCT: ProductInterface
    RUNTIME: RuntimeInterface
    def canonical_sha256(self, value: dict[str, str]) -> str: ...
    def read_analysis_json(self, path: Path) -> object: ...
    def library_artifact(self, output: str, package: str, manifest: str) -> str: ...
    def cargo_contract_dependency_paths(self, output: str, libraries: dict[str, str], *,
                                        source: Path, vendor: Path) -> dict[str, str]: ...
    def copy_cargo_contract_dependencies(self, session: SessionInterface, output: str,
                                         libraries: dict[str, str]) -> Path: ...
    def compiler_cause(self, result: RawResult, specimen: Cause, path: str) -> None: ...
    def compiler_must_use_cause(self, result: RawResult, specimen: LintCause, path: str) -> None: ...

COMMON: CommonInterface
ROOT: Path
Incomplete: type[Exception] = ValueError

def bind(common: CommonInterface, root: Path) -> None:
    """Bind the existing owner; helper import launches nothing."""
    global COMMON, ROOT, Incomplete
    COMMON, ROOT, Incomplete = common, root, common.Incomplete

def _object(value: object, label: str) -> dict[str, object]:
    """Reject nonobjects and non-string keys before interpreting fields."""
    if not isinstance(value, dict):
        raise Incomplete(label + " must be an object")
    result: dict[str, object] = {}
    key: object
    field: object
    for key, field in value.items():
        if type(key) is not str:
            raise Incomplete(label + " has a non-string key")
        result[key] = field
    return result

def _exact(actual: object, expected: object) -> bool:
    """Recursive exact types prevent nested bool/integer aliases."""
    if type(actual) is not type(expected):
        return False
    if isinstance(expected, dict):
        left: dict[str, object] = _object(actual, "policy field")
        right: dict[str, object] = _object(expected, "fixed field")
        return set(left) == set(right) and all(_exact(left[key], right[key]) for key in right)
    if isinstance(expected, list):
        if not isinstance(actual, list) or len(actual) != len(expected):
            return False
        return all(_exact(left, right) for left, right in zip(actual, expected, strict=True))
    return actual == expected

def _sha(source: str) -> str:
    """Bind exact immutable UTF-8 source independently of compiler output."""
    return hashlib.sha256(source.encode("utf-8")).hexdigest()

def _probe(imports: str, signature: str, expression: str) -> str:
    """Keep the rejected operation on independently specified physical line3."""
    if any("\n" in item for item in (imports, signature, expression)):
        raise Incomplete("Journal probe components must be single-line")
    return imports + "\n" + signature + " {\n    " + expression + "\n}\nfn main() {}\n"

def contract_examples() -> dict[str, Specimen]:
    """Return the closed set of public claims with exact causes and primary lines."""
    prefix: str = "use windows_platform::clock_journal::"
    definitions: tuple[tuple[str, str, str, str, str, list[str], str], ...] = (
        ("journal_correction_literal", "Correction100ns;", "pub fn probe() -> Correction100ns", "Correction100ns { ticks: 0 }", "E0451", ["Correction100ns", "ticks", "private"], "legal_values"),
        ("journal_partial_correction_literal", "{Correction100ns, PartialCorrection100ns};", "pub fn probe(requested: Correction100ns, achieved: Correction100ns) -> PartialCorrection100ns", "PartialCorrection100ns { requested, achieved }", "E0451", ["PartialCorrection100ns", "requested", "achieved", "private"], "legal_values"),
        ("journal_partial_correction_mutation", "{Correction100ns, PartialCorrection100ns};", "pub fn probe(mut partial: PartialCorrection100ns, achieved: Correction100ns)", "partial.achieved = achieved;", "E0616", ["PartialCorrection100ns", "achieved", "private"], "legal_values"),
        ("journal_operation_id_literal", "OperationId;", "pub fn probe() -> OperationId", "OperationId { value: 0 }", "E0451", ["OperationId", "value", "private"], "legal_values"),
        ("journal_current_guard_literal", "{CurrentGuard, InstallationId};", "pub fn probe(installation: InstallationId) -> CurrentGuard", "CurrentGuard { installation, ownership_epoch: 0, policy_epoch: 1, clock_epoch: 1 }", "E0451", ["CurrentGuard", "private"], "legal_values"),
        ("journal_operation_literal", "{ClockChange, ClockOperation, CurrentGuard, OperationId};", "pub fn probe(id: OperationId, expected_guard: CurrentGuard, change: ClockChange) -> ClockOperation", "ClockOperation { id, expected_guard, change }", "E0451", ["ClockOperation", "private"], "legal_values"),
        ("journal_rate_interval_literal", "{ActiveRateSpan, MonotonicRateSpan, RateInterval};",
         "pub fn probe(active: ActiveRateSpan, monotonic: MonotonicRateSpan) -> RateInterval",
         "RateInterval { active, monotonic, aggregate_bits: 0, baseline_bits: 0 }",
         "E0451", ["RateInterval", "aggregate_bits", "private"], "legal_rate"),
        ("journal_rate_interval_mutation", "RateInterval;", "pub fn probe(mut interval: RateInterval)",
         "interval.baseline_bits = 1;", "E0616", ["RateInterval", "baseline_bits", "private"], "legal_rate"),
        ("journal_rate_delivery_literal", "{ClockOperation, RateDelivery, RateInterval};",
         "pub fn probe(operation: ClockOperation, actual: RateInterval) -> RateDelivery",
         "RateDelivery { operation, actual }", "E0451", ["RateDelivery", "operation", "actual", "private"], "legal_rate"),
        ("journal_rate_delivery_mutation", "{RateDelivery, RateInterval};",
         "pub fn probe(mut report: RateDelivery, interval: RateInterval)",
         "report.actual = interval;", "E0616", ["RateDelivery", "actual", "private"], "legal_rate"),
        ("journal_rate_clock_substitution", "{ActiveRateSpan, MonotonicRateSpan};",
         "pub fn probe(active: ActiveRateSpan) -> MonotonicRateSpan",
         "active", "E0308", ["MonotonicRateSpan", "ActiveRateSpan", "mismatched types"], "legal_rate"),
        ("journal_attempt_literal", "{ClockOperation, EffectAttempt};", "pub fn probe(operation: ClockOperation) -> EffectAttempt", "EffectAttempt { operation }", "E0451", ["EffectAttempt", "operation", "private"], "attempt_wrapper"),
        ("journal_owner_clone", "{CurrentAuthority, JournalOwner, JournalStorage};", "pub fn probe<S: JournalStorage + Clone, B: CurrentAuthority + Clone>(owner: JournalOwner<S, B>) -> JournalOwner<S, B>", "owner.clone()", "E0599", ["JournalOwner", "clone"], "move_owner"),
        ("journal_attempt_clone", "EffectAttempt;", "pub fn probe(attempt: EffectAttempt) -> EffectAttempt", "attempt.clone()", "E0599", ["EffectAttempt", "clone"], "attempt_wrapper"),
        ("journal_reservation_proof_literal", "{ClockOperation, UnattemptedReservation};", "pub fn probe(operation: ClockOperation) -> UnattemptedReservation", "UnattemptedReservation { operation }", "E0451", ["UnattemptedReservation", "operation", "private"], "confirm_uncertain_reservation"),
        ("journal_outcome_expectation_literal", "{ClockOperation, KnownOutcome, UnconfirmedOutcome};", "pub fn probe(operation: ClockOperation, outcome: KnownOutcome) -> UnconfirmedOutcome", "UnconfirmedOutcome { operation, outcome }", "E0451", ["UnconfirmedOutcome", "operation", "outcome", "private"], "confirm_uncertain_outcome"),
        ("journal_reservation_proof_clone", "UnattemptedReservation;", "pub fn probe(proof: UnattemptedReservation) -> UnattemptedReservation", "proof.clone()", "E0599", ["UnattemptedReservation", "clone"], "confirm_uncertain_reservation"),
        ("journal_outcome_expectation_clone", "UnconfirmedOutcome;", "pub fn probe(outcome: UnconfirmedOutcome) -> UnconfirmedOutcome", "outcome.clone()", "E0599", ["UnconfirmedOutcome", "clone"], "confirm_uncertain_outcome"),
        ("journal_reservation_readback_without_capability", "{CurrentAuthority, Execution, JournalOwner, JournalStorage, OperationError};", "pub fn probe<S: JournalStorage, B: CurrentAuthority>(owner: &mut JournalOwner<S, B>) -> Result<Execution, OperationError>", "owner.reconcile_unattempted_reservation()", "E0277", ["ReservationReadbackStorage", "trait bound"], "legal_readbacks"),
        ("journal_outcome_readback_without_capability", "{CurrentAuthority, Execution, JournalOwner, JournalStorage, OperationError};", "pub fn probe<S: JournalStorage, B: CurrentAuthority>(owner: &mut JournalOwner<S, B>) -> Result<Execution, OperationError>", "owner.reconcile_uncertain_outcome()", "E0277", ["OutcomeReadbackStorage", "trait bound"], "legal_readbacks"),
    )
    rows: dict[str, Specimen] = {}
    name: str
    imports: str
    signature: str
    expression: str
    code: str
    tokens: list[str]
    neighbor: str
    for name, imports, signature, expression, code, tokens, neighbor in definitions:
        rows[name] = {"source": _probe(prefix + imports, signature, expression), "kind": "rust-error", "code": code, "line": 3, "tokens": tokens, "call": expression, "legal_neighbor": neighbor}
    owner: str
    bound: str
    for name, owner, bound, neighbor in (
        ("journal_attempt_copy_bound", "EffectAttempt", "Copy", "legal_copy_clone"),
        ("journal_reservation_proof_copy_bound", "UnattemptedReservation", "Copy", "legal_copy_clone"),
        ("journal_outcome_expectation_copy_bound", "UnconfirmedOutcome", "Copy", "legal_copy_clone"),
        ("journal_reservation_proof_clone_bound", "UnattemptedReservation", "Clone", "confirm_uncertain_reservation"),
        ("journal_outcome_expectation_clone_bound", "UnconfirmedOutcome", "Clone", "confirm_uncertain_outcome"),
        ("journal_attempt_clone_bound", "EffectAttempt", "Clone", "attempt_wrapper"),
    ):
        helper: str = f"needs_{bound.lower()}"
        expression = f"{helper}::<{owner}>();"
        rows[name] = {
            "source": prefix + owner + f";\npub fn {helper}<T: {bound}>() {{}}\nfn main() {{ {expression} }}\n",
            "kind": "rust-error", "code": "E0277", "line": 3, "tokens": [owner, bound],
            "call": expression, "legal_neighbor": neighbor,
        }
    owner_call: str = "needs_clone::<JournalOwner<S, B>>();"
    rows["journal_owner_clone_bound"] = {
        "source": _probe(prefix + "{CurrentAuthority, JournalOwner, JournalStorage};",
                         "pub fn probe<S: JournalStorage + Clone, B: CurrentAuthority + Clone>()",
                         owner_call) + "pub fn needs_clone<T: Clone>() {}\n",
        "kind": "rust-error", "code": "E0277", "line": 3, "tokens": ["JournalOwner", "Clone"],
        "call": owner_call, "legal_neighbor": "move_owner",
    }
    for name, owner in (("journal_execution_wrapper_discard", "Execution"), ("journal_effect_result_wrapper_discard", "EffectResult")):
        imports = "{Execution, KnownOutcome};" if owner == "Execution" else "EffectResult;"
        expression = "Execution::Replayed(KnownOutcome::Applied)" if owner == "Execution" else "EffectResult::Applied"
        rows[name] = {"source": "#![deny(unused_must_use)]\n" + prefix + imports + "\npub fn wrapper() -> " + owner + " { " + expression + " }\nfn main() {\n    wrapper();\n}\n", "kind": "must-use", "code": "unused_must_use", "line": 5, "tokens": [owner, "must be used"], "call": "wrapper();", "legal_neighbor": "execution_wrapper" if owner == "Execution" else "effect_result_wrapper"}
    rows["journal_attempt_wrapper_discard"] = {"source": "#![deny(unused_must_use)]\n" + prefix + "EffectAttempt;\npub fn wrapper(attempt: EffectAttempt) -> EffectAttempt { attempt }\npub fn probe(attempt: EffectAttempt) {\n    wrapper(attempt);\n}\nfn main() {}\n", "kind": "must-use", "code": "unused_must_use", "line": 5, "tokens": ["EffectAttempt", "must be used"], "call": "wrapper(attempt);", "legal_neighbor": "attempt_wrapper"}
    return rows

def policy_template() -> dict[str, object]:
    """Fresh exact facts; null binding admits preparation and refuses execution."""
    cases: dict[str, object] = {}
    name: str
    row: Specimen
    registry: dict[str, Specimen] = contract_examples()
    for name, row in registry.items():
        cases[name] = {"kind": row["kind"], "code": row["code"], "line": row["line"], "tokens": list(row["tokens"]), "call": row["call"], "legal_neighbor": row["legal_neighbor"]}
    return {"schema_version": 1, "admission_status": ROLE, "package": "windows-platform", "subjects": dict(SUBJECTS), "critical_files": list(SUBJECTS.values()), "tool_admission_profile": "stable-core", "lane": "contracts", "target": "ordinary-host", "host": "x86_64-unknown-linux-gnu", "profile": "debug", "features": [], "jobs": 6, "test_threads": 1, "contracts_wall_seconds": 300, "library_seconds": 120, "compiler_seconds": 15, "legal_build_seconds": 30, "legal_seconds": 15, **_specimen_counts(registry), "legal_count": 1, "library_build_count": 1, "legal_name": LEGAL_NAME, "legal_marker": LEGAL_MARKER, "negative_cases": cases, "mutation_equivalences": [], "campaigns_admitted": False, "native_execution": False, "formal_execution": False, "binding": None}

def _specimen_counts(registry: dict[str, Specimen]) -> dict[str, int]:
    """Count closed source cases by their independently attributed causes."""
    must_use: int = sum(row["kind"] == "must-use" for row in registry.values())
    return {"negative_count": len(registry), "e_code_count": len(registry) - must_use,
            "must_use_count": must_use}

def _binding(value: object) -> Binding:
    """Reject incomplete product or protected helper identities."""
    raw: dict[str, object] = _object(value, "Journal binding")
    if set(raw) != {"source_file_count", "candidate_sha256", "inputs_sha256"}:
        raise Incomplete("Journal binding fields differ")
    count: object = raw["source_file_count"]
    candidate: object = raw["candidate_sha256"]
    if type(count) is not int or not 0 < count <= 100_000 or type(candidate) is not str or HEX.fullmatch(candidate) is None:
        raise Incomplete("Journal binding count or candidate digest is invalid")
    source: dict[str, object] = _object(raw["inputs_sha256"], "Journal protected inputs")
    if set(source) != set(BOUND_INPUTS):
        raise Incomplete("Journal protected input closure differs")
    pins: dict[str, str] = {}
    name: str
    digest: object
    for name, digest in source.items():
        if type(digest) is not str or HEX.fullmatch(digest) is None:
            raise Incomplete("Journal input digest is invalid")
        pins[name] = digest
    return {"source_file_count": count, "candidate_sha256": candidate, "inputs_sha256": pins}

def validate_policy(value: object, *, require_binding: bool = True) -> dict[str, object]:
    """Refuse aliases/weaker criteria and unbound execution without effects."""
    raw: dict[str, object] = _object(value, "Journal policy")
    expected: dict[str, object] = policy_template()
    if set(raw) != set(expected) or any(not _exact(raw[key], expected[key]) for key in expected if key != "binding"):
        raise Incomplete("Journal compiler contracts require their exact closed policy")
    if raw["binding"] is None:
        if require_binding:
            raise Incomplete("Journal compiler contracts are not bound to a frozen candidate")
    else:
        expected["binding"] = _binding(raw["binding"])
    return expected

def policy_binding(value: object) -> Binding:
    """Admit the closed policy and return its required, checked binding."""
    policy: dict[str, object] = validate_policy(value)
    return _binding(policy["binding"])

def legal_contract_source() -> str:
    """Exercise checked construction, the actual attempt and both readback capabilities."""
    return r'''#![deny(unused_must_use)]
use std::{cell::{Cell, RefCell}, rc::Rc};
use windows_platform::clock_journal::{ActiveRateSpan, ClockChange, MonotonicRateSpan, RateDelivery, RateInterval};
use windows_platform::clock_journal::{AuthorityUnavailable, ClockOperation, Correction100ns,
    CurrentAuthority, CurrentGuard, EffectAttempt, EffectResult, Execution, InstallationId,
    JournalHeader, JournalLimits, JournalOwner, JournalRecord, JournalStorage, KnownOutcome,
    NoEffectReason, OperationError, OperationId, OutcomeReadbackStorage, PartialCorrection100ns,
    ReadFailure, ReservationReadbackStorage, UnattemptedReservation, UnconfirmedOutcome, ValidationError,
    WriteFailure};
#[derive(Clone)]
struct Storage { header: JournalHeader, records: Rc<RefCell<Vec<JournalRecord>>> }
impl JournalStorage for Storage {
    fn read_header(&mut self) -> Result<JournalHeader, ReadFailure> { Ok(self.header) }
    fn read_record(&mut self, index: u32) -> Result<Option<JournalRecord>, ReadFailure> {
        let position: usize = usize::try_from(index).map_err(|_| ReadFailure::Corrupt)?;
        Ok(self.records.borrow().get(position).copied())
    }
    fn append_and_sync(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        self.records.borrow_mut().push(record); Ok(())
    }
}
struct ReadbackStorage { inner: Storage, expected: ClockOperation }
impl JournalStorage for ReadbackStorage {
    fn read_header(&mut self) -> Result<JournalHeader, ReadFailure> { self.inner.read_header() }
    fn read_record(&mut self, index: u32) -> Result<Option<JournalRecord>, ReadFailure> {
        self.inner.read_record(index)
    }
    fn append_and_sync(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        self.inner.append_and_sync(record)?;
        Err(WriteFailure::Uncertain)
    }
}
impl ReservationReadbackStorage for ReadbackStorage {
    fn confirm_uncertain_reservation(&mut self, proof: &UnattemptedReservation) -> Result<(), ReadFailure> {
        assert_eq!(proof.operation(), self.expected);
        assert_eq!(*self.inner.records.borrow(), [JournalRecord::Reserved(self.expected)]);
        Ok(())
    }
}
impl OutcomeReadbackStorage for ReadbackStorage {
    fn confirm_uncertain_outcome(&mut self, expectation: &UnconfirmedOutcome) -> Result<(), ReadFailure> {
        let terminal: JournalRecord = JournalRecord::Outcome {
            operation: self.expected, outcome: KnownOutcome::NoEffect(NoEffectReason::ReservationNotAcknowledged),
        };
        assert_eq!(expectation.record(), terminal);
        assert_eq!(*self.inner.records.borrow(), [JournalRecord::Reserved(self.expected), terminal]);
        Ok(())
    }
}
#[derive(Clone)]
struct Backend { expected: ClockOperation, effects: Rc<Cell<u32>>, movement: Rc<Cell<i128>>, guards: Rc<Cell<u32>> }
fn attempt_wrapper(attempt: EffectAttempt) -> EffectAttempt { attempt }
fn effect_result_wrapper() -> EffectResult { EffectResult::Applied }
fn execution_wrapper() -> Execution { Execution::Replayed(KnownOutcome::Applied) }
impl CurrentAuthority for Backend {
    fn current_guard(&mut self) -> Result<CurrentGuard, AuthorityUnavailable> {
        self.guards.set(self.guards.get() + 1); Ok(self.expected.expected_guard())
    }
    fn apply_once(&mut self, attempt: EffectAttempt) -> EffectResult {
        let received: EffectAttempt = attempt_wrapper(attempt);
        let operation: ClockOperation = received.operation();
        assert_eq!(operation, self.expected); assert_eq!(operation.id().value(), 1);
        assert_eq!(operation.expected_guard().installation().value(), 1);
        assert_eq!(operation.expected_guard().ownership_epoch(), 1);
        assert_eq!(operation.expected_guard().policy_epoch(), 1);
        assert_eq!(operation.expected_guard().clock_epoch(), 1);
        let Ok(correction) = operation.step_correction() else { return EffectResult::NoEffect; };
        assert_eq!(correction.value(), 25);
        self.effects.set(self.effects.get() + 1);
        self.movement.set(self.movement.get() + i128::from(correction.value()));
        let result: EffectResult = effect_result_wrapper(); assert_eq!(result, EffectResult::Applied); result
    }
}
fn move_owner<S: JournalStorage + Clone, B: CurrentAuthority + Clone>(owner: JournalOwner<S, B>) -> JournalOwner<S, B> { owner }
fn needs_copy<T: Copy>() {}
fn needs_clone<T: Clone>() {}
fn legal_copy_clone(operation: ClockOperation, result: EffectResult, execution: Execution) {
    needs_copy::<ClockOperation>(); needs_copy::<EffectResult>(); needs_copy::<Execution>();
    needs_clone::<ClockOperation>();
    let copied_operation: ClockOperation = operation; let cloned_operation: ClockOperation = operation.clone();
    let copied_result: EffectResult = result; let cloned_result: EffectResult = result.clone();
    let copied_execution: Execution = execution; let cloned_execution: Execution = execution.clone();
    assert_eq!(copied_operation, cloned_operation); assert_eq!(copied_result, cloned_result);
    assert_eq!(copied_execution, cloned_execution);
}
fn legal_rate(owner: &JournalOwner<Storage, Backend>, guard: CurrentGuard) -> Result<(), Box<dyn std::error::Error>> {
    let active: ActiveRateSpan = ActiveRateSpan::new(7, 1_007)?;
    let monotonic: MonotonicRateSpan = MonotonicRateSpan::new(19, 2_020)?;
    let terms: RateInterval = RateInterval::new(active, monotonic, 0.5, 0.125)?;
    let request: ClockOperation = ClockOperation::rate(OperationId::new(2)?, guard, terms)?;
    let actual: RateInterval = RateInterval::new(ActiveRateSpan::new(7, 807)?, monotonic, 0.25, 0.125)?;
    let report: RateDelivery = RateDelivery::new(request, actual)?;
    assert_eq!(report.achieved_for(request)?, actual);
    assert_eq!(actual.active().endpoints_ns(), (7, 807));
    assert_eq!(actual.monotonic().endpoints_ns(), (19, 2_020));
    assert_eq!(actual.aggregate().to_bits(), 0.25_f64.to_bits());
    assert_eq!(actual.baseline().to_bits(), 0.125_f64.to_bits());
    assert!(!report.completed());
    assert_eq!(request.change(), ClockChange::Rate(terms));
    assert_eq!(request.step_correction(), Err(ValidationError));
    assert_eq!(owner.replay(request)?, None);
    Ok(())
}
fn legal_values() -> Result<ClockOperation, ValidationError> {
    let id: OperationId = OperationId::new(1)?; let installation: InstallationId = InstallationId::new(1)?;
    let guard: CurrentGuard = CurrentGuard::new(installation, 1, 1, 1)?;
    let correction: Correction100ns = Correction100ns::new(25)?;
    assert_eq!(id.value(), 1); assert_eq!(guard.installation().value(), 1);
    assert_eq!(guard.ownership_epoch(), 1); assert_eq!(guard.policy_epoch(), 1); assert_eq!(guard.clock_epoch(), 1);
    assert_eq!(correction.value(), 25); assert_eq!(correction.magnitude(), 25);
    let achieved: Correction100ns = Correction100ns::new(10)?;
    let partial: PartialCorrection100ns = PartialCorrection100ns::new(correction, achieved)?;
    assert_eq!(partial.achieved_for(correction)?, achieved);
    assert_eq!(KnownOutcome::PartiallyApplied(partial).applied_correction_for(correction)?, Some(achieved));
    let operation: ClockOperation = ClockOperation::new(id, guard, correction)?;
    assert_eq!(operation.id(), id); assert_eq!(operation.expected_guard(), guard); assert_eq!(operation.step_correction()?, correction);
    Ok(operation)
}
fn legal_readbacks(storage: Storage, backend: Backend) -> Result<(), Box<dyn std::error::Error>> {
    let request: ClockOperation = backend.expected;
    let effects: Rc<Cell<u32>> = Rc::clone(&backend.effects);
    let guards: Rc<Cell<u32>> = Rc::clone(&backend.guards);
    let mut owner: JournalOwner<ReadbackStorage, Backend> = JournalOwner::recover(
        ReadbackStorage { inner: storage, expected: request }, backend, InstallationId::new(1)?)?;
    assert_eq!(owner.execute(request), Err(OperationError::ReservationUncertain));
    assert_eq!(owner.reconcile_unattempted_reservation(), Err(OperationError::OutcomeUncertain));
    let settled: Execution = owner.reconcile_uncertain_outcome()?;
    assert_eq!(settled, Execution::Replayed(KnownOutcome::NoEffect(NoEffectReason::ReservationNotAcknowledged)));
    assert_eq!(effects.get(), 0); assert_eq!(guards.get(), 1);
    assert_eq!(owner.status().gross_charge_100ns(), 25); assert_eq!(owner.status().record_count(), 2);
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request: ClockOperation = legal_values()?; let limits: JournalLimits = JournalLimits::new(50, 100, 2)?;
    let header: JournalHeader = JournalHeader::new(InstallationId::new(1)?, limits)?;
    let records: Rc<RefCell<Vec<JournalRecord>>> = Rc::new(RefCell::new(Vec::new()));
    let effects: Rc<Cell<u32>> = Rc::new(Cell::new(0)); let movement: Rc<Cell<i128>> = Rc::new(Cell::new(0));
    let guards: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let storage: Storage = Storage { header, records: Rc::clone(&records) };
    let backend: Backend = Backend { expected: request, effects: Rc::clone(&effects), movement: Rc::clone(&movement), guards: Rc::clone(&guards) };
    let original: JournalOwner<Storage, Backend> = JournalOwner::recover(storage, backend, InstallationId::new(1)?)?;
    let mut owner: JournalOwner<Storage, Backend> = move_owner(original);
    legal_rate(&owner, request.expected_guard())?;
    let execution: Execution = owner.execute(request)?; assert_eq!(execution, Execution::Committed(KnownOutcome::Applied));
    assert_eq!(effects.get(), 1); assert_eq!(movement.get(), 25); assert_eq!(guards.get(), 2);
    assert_eq!(*records.borrow(), vec![JournalRecord::Reserved(request), JournalRecord::Outcome { operation: request, outcome: KnownOutcome::Applied }]);
    assert_eq!(owner.status().gross_charge_100ns(), 25); assert_eq!(owner.status().operation_count(), 1);
    assert_eq!(owner.status().record_count(), 2); assert_eq!(owner.status().fence(), None);
    let result: EffectResult = effect_result_wrapper(); assert_eq!(result, EffectResult::Applied);
    let historical: Execution = execution_wrapper(); assert_eq!(historical, Execution::Replayed(KnownOutcome::Applied));
    legal_copy_clone(request, result, historical);
    let storage: Storage = Storage { header, records: Rc::new(RefCell::new(Vec::new())) };
    let backend: Backend = Backend { expected: request, effects: Rc::new(Cell::new(0)),
        movement: Rc::new(Cell::new(0)), guards: Rc::new(Cell::new(0)) };
    legal_readbacks(storage, backend)?;
    println!("JOURNAL_CONTRACT_LEGAL_PASS"); Ok(())
}
'''

def _seconds(deadline: float, cap: int) -> int:
    """Every child consumes the same finite original monotonic deadline."""
    if type(deadline) is not float or not math.isfinite(deadline) or type(cap) is not int or cap <= 0:
        raise Incomplete("Journal deadline or child limit is invalid")
    remaining: float = deadline - time.monotonic()
    if remaining < 1:
        raise Incomplete("Journal contract deadline exhausted")
    return min(cap, math.floor(remaining))

def _limit(policy: dict[str, object], key: str) -> int:
    """Read validated positive limits without bool coercion."""
    value: object = policy[key]
    if type(value) is not int or value <= 0:
        raise Incomplete("Invalid fixed journal limit")
    return value

def _command(session: SessionInterface, name: str) -> list[str]:
    """Only a closed specimen name selects an input and output."""
    if name != LEGAL_NAME and name not in contract_examples():
        raise Incomplete("Unknown journal specimen")
    destination: str = "/work/contracts-legal" if name == LEGAL_NAME else "/work/contracts"
    return [str(session.stable / "bin/rustc"), "--edition=2024", "--crate-name", name,
            "--error-format=json", "/work/contract-inputs/" + name + ".rs", "--extern",
            "windows_platform=/work/contract-deps/libwindows_platform.rlib", "-L",
            "dependency=/work/contract-deps", "--out-dir", destination]

def _context(value: object, report: object) -> RuntimeContext:
    """Admit original stable-core coordinates; replay never recreates work."""
    raw: dict[str, object] = _object(value, "Journal runtime context")
    if set(raw) != {"root", "work", "stable", "vendor", "child_cpu_seconds"}:
        raise Incomplete("Journal runtime context fields differ")
    paths: dict[str, str] = {}
    for key in ("root", "work", "stable", "vendor"):
        item: object = raw[key]
        if type(item) is not str:
            raise Incomplete("Journal runtime coordinate is not a path")
        path: Path = Path(item)
        try:
            if not path.is_absolute() or path.resolve(strict=True) != path or not path.is_dir():
                raise Incomplete("Journal runtime coordinate is missing or redirected")
        except (OSError, RuntimeError, ValueError) as error:
            raise Incomplete("Journal runtime coordinate is unavailable") from error
        paths[key] = item
    outer: dict[str, object] = _object(report, "Journal report")
    work: Path = Path(paths["work"])
    stable: Path = Path(paths["stable"])
    admission: dict[str, object] = _object(outer.get("analysis_admission"), "Journal analysis admission")
    readonly: list[str] = [str(stable / name) for name in ("bin", "etc", "lib", "libexec", "share")]
    if (paths["root"] != str(ROOT) or outer.get("work") != str(work)
            or admission.get("profile") != "stable-core"
            or not _exact(admission.get("readonly_roots"), readonly)):
        raise Incomplete("Journal runtime context differs from its admitted session")
    # The canonical constructor mkdir's these. Require them before replay so
    # missing original custody cannot be replaced by newly created directories.
    for name in ("home", "tmp", "cargo-home", "target", "source"):
        path = work / name
        if not path.is_dir() or path.resolve(strict=True) != path:
            raise Incomplete("Journal original runtime directory is unavailable")
    config: Path = work / "cargo-home/config.toml"
    expected_config: str = ('[source.crates-io]\nreplace-with="reviewed"\n[source.reviewed]\ndirectory='
                            + json.dumps(paths["vendor"]) + '\n')
    if not config.is_file() or config.resolve(strict=True) != config or config.read_text() != expected_config:
        raise Incomplete("Journal vendor coordinate differs from its sealed configuration")
    caps: dict[str, object] = _object(raw["child_cpu_seconds"], "Journal child CPU caps")
    limits: dict[str, int] = {"journal-contract-library": 120, "journal-contract-legal-build": 30,
                              "journal-contract-legal-execution": 15,
                              **{"journal-contract-" + name: 15 for name in contract_examples()}}
    checked: dict[str, int] = {}
    for label, cap in caps.items():
        if label not in limits or type(cap) is not int or not 1 <= cap <= limits[label]:
            raise Incomplete("Journal child CPU cap is malformed or exceeds its original limit")
        checked[label] = cap
    return {"root": paths["root"], "work": paths["work"], "stable": paths["stable"],
            "vendor": paths["vendor"], "child_cpu_seconds": checked}

def _wrapped(context: RuntimeContext, label: str, command: list[str]) -> list[str]:
    """Reconstruct every canonical wrapper byte, including fixed sealed inputs."""
    work: Path = Path(context["work"])
    stable: Path = Path(context["stable"])
    islands: list[Path] = [work / "source", work / "cargo-home/config.toml"]
    if label != "journal-contract-library":
        islands.extend([work / "contract-deps", work / "contract-inputs"])
    if label not in ("journal-contract-library", "journal-contract-legal-build"):
        islands.append(work / "contracts-legal")
    tools: Path = work.parent / "tools"
    return COMMON.RUNTIME.sandbox_command(Path(context["root"]), work, command,
        readonly=[*(stable / name for name in ("bin", "etc", "lib", "libexec", "share")),
                  Path(context["vendor"]), tools], sealed=islands,
        path_dirs=[stable / "bin", tools], cwd=work / "source",
        environment={"RUSTC": str(stable / "bin/rustc"), "RUSTDOC": str(stable / "bin/rustdoc"),
                     "RUST_TEST_THREADS": "6"}, mode="ordinary",
        cpu_seconds=context["child_cpu_seconds"][label], build_jobs=6)

def _run(session: SessionInterface, deadline: float, label: str, command: list[str], cap: int,
         *, sealed: Sequence[Path] = (), expected_error: str | None = None,
         negative: str | None = None) -> tuple[str, RawResult]:
    """Bind the full actual wrapper and unmodified raw text to the precise call."""
    before: int = len(session.report.get("lanes", []))
    seconds: int = _seconds(deadline, cap)
    context: RuntimeContext = session.report["journal_runtime_context"]
    if label in context["child_cpu_seconds"]:
        raise Incomplete("Journal child budget was already consumed")
    context["child_cpu_seconds"][label] = seconds
    text: str = session.run(label, command, seconds, sealed=sealed,
                            expected_error=expected_error, negative=negative)
    checked: RuntimeContext = _context(context, session.report)
    lanes: list[RawResult] = session.report.get("lanes", [])
    if len(lanes) != before + 1:
        raise Incomplete("Journal command lacks one retained raw result")
    raw: RawResult = lanes[-1]
    output: object = raw.get("output")
    if (raw.get("lane") != label or not _exact(raw.get("command"), _wrapped(checked, label, command))
            or type(output) is not str or type(text) is not str
            or text != (output if expected_error is not None or negative is not None else output.strip())):
        raise Incomplete("Journal raw result differs from the actual call")
    return output, raw

def contracts(session: SessionInterface, selected: dict[str, object], report: Report, deadline: float) -> None:
    """Execute the concrete legal consumer first, then attribute every refusal.

    Caller owns Session.finish and promotes success only after final custody.
    """
    report["contracts_qualification_passed"] = False
    if (session.root != ROOT or session.source != session.work / "source"
            or session.config != session.work / "cargo-home/config.toml"
            or session.tools != session.work.parent / "tools" or session.protected_islands
            or list(session.payload_readonly) != [session.stable / name for name in ("bin", "etc", "lib", "libexec", "share")]):
        raise Incomplete("Journal execution requires its exact original session controls")
    report["journal_runtime_context"] = {"root": str(session.root), "work": str(session.work),
        "stable": str(session.stable), "vendor": str(session.vendor), "child_cpu_seconds": {}}
    policy: dict[str, object] = validate_policy(selected)
    binding: Binding = _binding(policy["binding"])
    if len(session.product_identity) != binding["source_file_count"] or COMMON.canonical_sha256(session.product_identity) != binding["candidate_sha256"]:
        raise Incomplete("Captured journal product differs from its frozen candidate")
    path: str
    digest: str
    for path, digest in binding["inputs_sha256"].items():
        if COMMON.PRODUCT.sha256(session.source / path) != digest:
            raise Incomplete("Captured journal source/helper binding differs")
    if not _exact(validate_policy(COMMON.read_analysis_json(session.source / POLICY)), policy):
        raise Incomplete("Captured journal policy differs")
    _seconds(deadline, 1)
    stop: float = min(deadline, time.monotonic() + _limit(policy, "contracts_wall_seconds"))
    cargo: str = str(session.stable / "bin/cargo")
    output: str
    raw: RawResult
    output, raw = _run(session, stop, "journal-contract-library", [cargo, "build", "--package", "windows-platform", "--frozen", "--jobs", "6", "--lib", "--message-format=json"], _limit(policy, "library_seconds"))
    library: str = COMMON.library_artifact(output, "windows-platform", LIBRARY_MANIFEST)
    dependencies: Path = COMMON.copy_cargo_contract_dependencies(session, output, {"libwindows_platform.rlib": library})
    inputs: Path = session.work / "contract-inputs"
    legal_directory: Path = session.work / "contracts-legal"
    inputs.mkdir(mode=0o700)
    legal_directory.mkdir(mode=0o700)
    (session.work / "contracts").mkdir(mode=0o700)
    registry: dict[str, Specimen] = contract_examples()
    name: str
    row: Specimen
    for name, row in registry.items():
        (inputs / (name + ".rs")).write_text(row["source"], encoding="utf-8")
    (inputs / (LEGAL_NAME + ".rs")).write_text(legal_contract_source(), encoding="utf-8")
    session.protect(inputs)
    output, raw = _run(session, stop, "journal-contract-legal-build", _command(session, LEGAL_NAME), _limit(policy, "legal_build_seconds"), sealed=(inputs, dependencies))
    if raw["failure"] is not None or raw["exit_code"] != 0:
        raise Incomplete("Journal legal compiler control failed")
    session.protect(legal_directory)
    binary: Path = legal_directory / LEGAL_NAME
    output, raw = _run(session, stop, "journal-contract-legal-execution", ["/work/contracts-legal/" + LEGAL_NAME], _limit(policy, "legal_seconds"), sealed=(inputs, dependencies, legal_directory))
    if raw["failure"] is not None or raw["exit_code"] != 0 or output.splitlines() != [LEGAL_MARKER]:
        raise Incomplete("Journal legal control lacks its unique executed marker")
    checked: dict[str, object] = {}
    for name, row in registry.items():
        cause: Cause = {"code": row["code"], "line": row["line"], "tokens": list(row["tokens"])}
        source_path: str = "/work/contract-inputs/" + name + ".rs"
        if row["kind"] == "rust-error":
            output, raw = _run(session, stop, "journal-contract-" + name, _command(session, name), _limit(policy, "compiler_seconds"), sealed=(inputs, dependencies, legal_directory), expected_error=row["code"])
            COMMON.compiler_cause(raw, cause, source_path)
        else:
            output, raw = _run(session, stop, "journal-contract-" + name, _command(session, name), _limit(policy, "compiler_seconds"), sealed=(inputs, dependencies, legal_directory), negative="unused_must_use")
            lint: LintCause = {"code": row["code"], "line": row["line"], "tokens": list(row["tokens"]), "call": row["call"]}
            COMMON.compiler_must_use_cause(raw, lint, source_path)
        checked[name] = {"kind": row["kind"], "code": row["code"], "line": row["line"], "tokens": row["tokens"], "call": row["call"], "legal_neighbor": row["legal_neighbor"], "source_sha256": COMMON.PRODUCT.sha256(inputs / (name + ".rs")), "exit_code": raw["exit_code"], "raw_lane": raw["lane"]}
    report["journal_contracts"] = {"schema_version": 1, "role": ROLE, **_specimen_counts(registry), "negative": checked, "legal_count": 1, "legal_first": True, "legal_executed": True, "legal_name": LEGAL_NAME, "legal_marker": LEGAL_MARKER, "legal_marker_count": 1, "legal_source_sha256": COMMON.PRODUCT.sha256(inputs / (LEGAL_NAME + ".rs")), "legal_binary_sha256": COMMON.PRODUCT.sha256(binary), "library_artifact": library, "immutable_dependencies_sha256": COMMON.PRODUCT.inventory(dependencies), "contract_inputs_sha256": COMMON.PRODUCT.inventory(inputs), "candidate_sha256": binding["candidate_sha256"], "scope": RESULT_SCOPE}
    validate_result(report, candidate_sha256=binding["candidate_sha256"])

def validate_result(report: object, *, candidate_sha256: str, source: Path | None = None) -> None:
    """Match the independently selected candidate, raw lanes and scoped result.

    Frontend additionally owns complete archive hashes and final Session custody.
    Export supplies the verified archived source. The original vendor manifests
    still supply registry compilation-unit identities, as in the live copier.
    """
    outer: dict[str, object] = _object(report, "Journal producer report")
    summary: dict[str, object] = _object(outer.get("journal_contracts"), "Journal contract result")
    registry: dict[str, Specimen] = contract_examples()
    expected: dict[str, object] = {"schema_version": 1, "role": ROLE, **_specimen_counts(registry),
        "legal_count": 1, "legal_first": True,
        "legal_executed": True, "legal_name": LEGAL_NAME, "legal_marker": LEGAL_MARKER,
        "legal_marker_count": 1, "legal_source_sha256": _sha(legal_contract_source()),
        "scope": RESULT_SCOPE}
    fields: set[str] = set(expected) | {"negative", "legal_binary_sha256", "library_artifact",
        "immutable_dependencies_sha256", "contract_inputs_sha256", "candidate_sha256"}
    if set(summary) != fields or any(not _exact(summary[key], value) for key, value in expected.items()):
        raise Incomplete("Journal result omits or changes an exact scoped fact")
    for key in ("legal_binary_sha256", "candidate_sha256"):
        value: object = summary[key]
        if type(value) is not str or HEX.fullmatch(value) is None:
            raise Incomplete("Journal result lacks an exact byte identity")
    if summary["candidate_sha256"] != candidate_sha256:
        raise Incomplete("Journal result differs from its frozen candidate")
    library: object = summary["library_artifact"]
    if type(library) is not str or not library.startswith("/work/target/debug/") or not library.endswith(".rlib") or ".." in Path(library).parts:
        raise Incomplete("Journal result has a foreign library artifact")
    context: RuntimeContext = _context(outer.get("journal_runtime_context"), outer)
    negative: dict[str, object] = _object(summary["negative"], "Journal refused cases")
    if set(negative) != set(registry):
        raise Incomplete("Journal result differs from its exact case IDs")
    for key in ("immutable_dependencies_sha256", "contract_inputs_sha256"):
        inventory: dict[str, object] = _object(summary[key], "Journal immutable inventory")
        if not inventory or any(type(value) is not str or HEX.fullmatch(value) is None
                                for value in inventory.values()):
            raise Incomplete("Journal result has an empty immutable inventory")
    expected_inputs: dict[str, str] = {name + ".rs": _sha(row["source"])
                                       for name, row in registry.items()}
    expected_inputs[LEGAL_NAME + ".rs"] = _sha(legal_contract_source())
    if not _exact(summary["contract_inputs_sha256"], expected_inputs):
        raise Incomplete("Journal specimen input inventory differs from the closed registry")
    dependencies: dict[str, object] = _object(summary["immutable_dependencies_sha256"], "Journal dependencies")
    if "libwindows_platform.rlib" not in dependencies or any(
            re.fullmatch(r"lib[A-Za-z0-9_-]+\.(rlib|rmeta|so)", name) is None for name in dependencies):
        raise Incomplete("Journal dependency inventory has a foreign or missing library")
    lanes_value: object = outer.get("lanes")
    if not isinstance(lanes_value, list):
        raise Incomplete("Journal result lacks raw compiler lanes")
    lanes: list[dict[str, object]] = [_object(item, "Journal raw lane") for item in lanes_value]
    order: list[str] = ["journal-contract-library", "journal-contract-legal-build",
                        "journal-contract-legal-execution", *("journal-contract-" + name for name in registry)]
    if len(lanes) != len(order) or [lane.get("lane") for lane in lanes] != order:
        raise Incomplete("Journal legal control did not precede every exact refusal")
    if any("failure" not in lane for lane in lanes):
        raise Incomplete("Journal compiler result lacks a raw failure field")
    for lane in lanes[:3]:
        if lane.get("failure") is not None or type(lane.get("exit_code")) is not int or lane["exit_code"] != 0:
            raise Incomplete("Journal library or positive control failed")
    if type(lanes[1].get("output")) is not str:
        raise Incomplete("Journal result lacks raw legal compiler output")
    legal_output: object = lanes[2].get("output")
    if type(legal_output) is not str or legal_output.splitlines() != [LEGAL_MARKER]:
        raise Incomplete("Journal raw legal output lacks its exact unique marker")
    if set(context["child_cpu_seconds"]) != set(order):
        raise Incomplete("Journal runtime context omits an exact child budget")
    build: list[str] = [str(Path(context["stable"]) / "bin/cargo"), "build", "--package",
        "windows-platform", "--frozen", "--jobs", "6", "--lib", "--message-format=json"]
    if not _exact(lanes[0].get("command"), _wrapped(context, order[0], build)):
        raise Incomplete("Journal library command is not its exact admitted host build")
    library_output: object = lanes[0].get("output")
    if type(library_output) is not str or not library_output.strip():
        raise Incomplete("Journal result lacks raw Cargo output")
    emitted_library: str = COMMON.library_artifact(library_output, "windows-platform", LIBRARY_MANIFEST)
    if library != emitted_library:
        raise Incomplete("Journal reported library differs from its raw Cargo artifact")
    if LIBRARY_HOST_ARTIFACT.fullmatch(emitted_library) is None:
        raise Incomplete("Journal Cargo library has the wrong package or host layout")
    if dependencies.get(Path(emitted_library).name) != dependencies["libwindows_platform.rlib"]:
        raise Incomplete("Journal Cargo artifact differs from the sealed compiler library")
    compiler_source: Path = Path(context["work"]) / "source" if source is None else source
    cargo_dependencies: dict[str, str] = COMMON.cargo_contract_dependency_paths(
        library_output, {"libwindows_platform.rlib": emitted_library},
        source=compiler_source, vendor=Path(context["vendor"]))
    if dependencies.keys() != cargo_dependencies.keys():
        raise Incomplete("Journal sealed dependency inventory differs from the raw Cargo build")
    compiler: str = str(Path(context["stable"]) / "bin/rustc")
    for index, name in enumerate([LEGAL_NAME, *registry]):
        lane_index: int = 1 if index == 0 else index + 2
        lane: dict[str, object] = lanes[lane_index]
        destination: str = "/work/contracts-legal" if index == 0 else "/work/contracts"
        argv: list[str] = [compiler, "--edition=2024", "--crate-name", name, "--error-format=json",
            "/work/contract-inputs/" + name + ".rs", "--extern",
            "windows_platform=/work/contract-deps/libwindows_platform.rlib", "-L",
            "dependency=/work/contract-deps", "--out-dir", destination]
        if not _exact(lane.get("command"), _wrapped(context, order[lane_index], argv)):
            raise Incomplete("Journal consumer command or compiler identity differs")
        if index == 0:
            continue
        text: object = lane.get("output")
        status: object = lane.get("exit_code")
        if type(text) is not str or type(status) is not int or status <= 0 or lane.get("failure") is not None:
            raise Incomplete("Journal refusal lacks a complete actual raw failure")
        specimen: Specimen = registry[name]
        row: dict[str, object] = _object(negative[name], "Journal refused case")
        facts: dict[str, object] = {"kind": specimen["kind"], "code": specimen["code"],
            "line": specimen["line"], "tokens": specimen["tokens"], "call": specimen["call"],
            "legal_neighbor": specimen["legal_neighbor"], "source_sha256": _sha(specimen["source"]),
            "raw_lane": order[lane_index]}
        if set(row) != set(facts) | {"exit_code"} or any(not _exact(row[key], value) for key, value in facts.items()):
            raise Incomplete("Journal refusal code, owner, source or primary line differs")
        if not _exact(row["exit_code"], status):
            raise Incomplete("Journal refusal summary differs from its raw compiler exit code")
        command_value: object = lane["command"]
        if not isinstance(command_value, list):
            raise Incomplete("Journal raw command is not an argv list")
        actual_command: list[str] = []
        item: object
        for item in command_value:
            if type(item) is not str:
                raise Incomplete("Journal raw command has a non-string argument")
            actual_command.append(item)
        actual: RawResult = {"lane": "journal-contract-" + name, "command": actual_command,
                             "output": text, "exit_code": status, "failure": None}
        cause: Cause = {"code": specimen["code"], "line": specimen["line"], "tokens": list(specimen["tokens"])}
        if specimen["kind"] == "rust-error":
            COMMON.compiler_cause(actual, cause, argv[5])
        else:
            lint: LintCause = {"code": specimen["code"], "line": specimen["line"],
                               "tokens": list(specimen["tokens"]), "call": specimen["call"]}
            COMMON.compiler_must_use_cause(actual, lint, argv[5])
    if not _exact(lanes[2].get("command"), _wrapped(context, order[2], ["/work/contracts-legal/" + LEGAL_NAME])):
        raise Incomplete("Journal legal executable identity differs")
