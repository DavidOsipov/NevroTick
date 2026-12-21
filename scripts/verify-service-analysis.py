#!/usr/bin/env python3
"""Measure the exact frozen portable service role through the existing custodian.

GPL-2.0-only. No acquisition, host Cargo fallback, native Windows execution,
formal work or error substitutions. Only the closed schema-8 journal review
can admit exact source-bound mutation equivalences.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path, PurePosixPath
import re
import sys
import time
import tomllib
from importlib.machinery import ModuleSpec
from types import ModuleType

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("service_analysis_shared", ROOT / "scripts/portable-analysis.py")
COMMON = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMMON)
Incomplete = COMMON.Incomplete
CODEC = None
JOURNAL: ModuleType | None = None
POLICY = "policy/service-analysis.json"
WRAPPER = "scripts/verify-service-analysis.py"
CONTROLS = "scripts/tests/test_verify_service_analysis.py"
SOURCE = "crates/windows-platform/src/service.rs"
TEST_SOURCE = "crates/windows-platform/tests/service.rs"
SCM_SOURCE = "crates/windows-platform/src/scm.rs"
SCM_TEST_SOURCE = "crates/windows-platform/tests/scm.rs"
PRIVILEGE_SOURCE = "crates/windows-platform/src/privilege_observation.rs"
PRIVILEGE_TEST_SOURCE = "crates/windows-platform/tests/privilege_observation.rs"
PRIVILEGE_CONTRACT_SOURCE = "crates/windows-platform/tests/privilege_observation_contracts.rs"
SUBJECTS = {"lifecycle": SOURCE, "scm": SCM_SOURCE, "privilege": PRIVILEGE_SOURCE}
LEGACY_ATTRIBUTED_SOURCES = (SOURCE, TEST_SOURCE, SCM_SOURCE, SCM_TEST_SOURCE,
                           PRIVILEGE_SOURCE, PRIVILEGE_TEST_SOURCE, PRIVILEGE_CONTRACT_SOURCE)
DIAGNOSTICS_SOURCE = "crates/windows-platform/src/diagnostics.rs"
DIAGNOSTICS_UNIT_SOURCE = "crates/windows-platform/src/diagnostics_tests.rs"
DIAGNOSTICS_TEST_SOURCE = "crates/windows-platform/tests/diagnostics.rs"
DIAGNOSTICS_SUBJECTS = {"diagnostics": DIAGNOSTICS_SOURCE}
DIAGNOSTICS_ATTRIBUTED_SOURCES = (DIAGNOSTICS_SOURCE, DIAGNOSTICS_UNIT_SOURCE, DIAGNOSTICS_TEST_SOURCE)
DIAGNOSTICS_COMPILER_SOURCES = {
    "windows_platform": (DIAGNOSTICS_SOURCE, DIAGNOSTICS_UNIT_SOURCE),
    "diagnostics": (DIAGNOSTICS_TEST_SOURCE,),
}
JOURNAL_METRIC_POLICY: str = "policy/service-journal-analysis.json"
JOURNAL_METRIC_SOURCE: str = "crates/windows-platform/src/clock_journal.rs"
JOURNAL_METRIC_TEST_SOURCE: str = "crates/windows-platform/tests/clock_journal.rs"
JOURNAL_METRIC_PRIVATE_TEST_SOURCE: str = "crates/windows-platform/src/clock_journal/tests/private_cases.rs"
JOURNAL_METRIC_SUBJECTS: dict[str, str] = {"journal": JOURNAL_METRIC_SOURCE}
JOURNAL_METRIC_ATTRIBUTED_SOURCES: tuple[str, ...] = (
    JOURNAL_METRIC_SOURCE, JOURNAL_METRIC_TEST_SOURCE, JOURNAL_METRIC_PRIVATE_TEST_SOURCE,
)
JOURNAL_METRIC_COMPILER_SOURCES: dict[str, tuple[str, ...]] = {
    "windows_platform": (JOURNAL_METRIC_SOURCE, JOURNAL_METRIC_PRIVATE_TEST_SOURCE),
    "clock_journal": (JOURNAL_METRIC_TEST_SOURCE,),
}
ATTRIBUTED_SOURCES = (*LEGACY_ATTRIBUTED_SOURCES, DIAGNOSTICS_SOURCE,
                      DIAGNOSTICS_UNIT_SOURCE, DIAGNOSTICS_TEST_SOURCE)
LEGACY_COMPILER_TARGETS = {"windows_platform", "service", "scm", "privilege_observation", "privilege_observation_contracts"}
COMPILER_TARGETS = LEGACY_COMPILER_TARGETS | {"diagnostics"}
SCOPE = COMMON.Scope("windows-platform", tuple(SUBJECTS.items()), POLICY)
LEGACY_BOUND_INPUTS = (
    "Cargo.toml", "Cargo.lock", "crates/windows-platform/Cargo.toml",
    "crates/windows-platform/src/lib.rs", *LEGACY_ATTRIBUTED_SOURCES, WRAPPER, CONTROLS,
    "scripts/portable-analysis.py", "scripts/tests/test_portable_analysis.py",
    "scripts/analysis-runtime.py", "scripts/check-analysis.py", "scripts/analysis-controls.py",
    "scripts/prepare-product.py", "scripts/verify.py", "scripts/slint_dependency_profile.py",
    "policy/verification-manifest.toml", "policy/analysis-tools.json", "policy/tool-manifest.json",
    "policy/ui-m0-dependencies.json", ".cargo/config.toml", ".cargo/mutants.toml",
)
BOUND_INPUTS = (*LEGACY_BOUND_INPUTS, DIAGNOSTICS_SOURCE, DIAGNOSTICS_UNIT_SOURCE, DIAGNOSTICS_TEST_SOURCE)
FIXED_POLICY = {
    "schema_version": 5, "package": "windows-platform", "subjects": SUBJECTS,
    "critical_files": list(SUBJECTS.values()), "tool_admission_profile": "stable-core",
    "coverage_minimum_line_percent": 90, "mutation_minimum_viable_killed_percent": 95,
    "coverage_wall_seconds": 300, "enumeration_wall_seconds": 120,
    "mutation_wall_seconds": 1200, "mutation_build_seconds": 90,
    "mutation_test_seconds": 60, "jobs": 6, "test_threads": 1,
    "coverage_test_threads": 1, "mutation_jobs": 4, "mutation_process_limit": 512,
    "mutation_message_format": "json", "maximum_mutants": 512,
    "mutation_equivalences": [],
}
DIAGNOSTICS_FIXED_POLICY = {
    **FIXED_POLICY, "schema_version": 6, "subjects": DIAGNOSTICS_SUBJECTS,
    "critical_files": [DIAGNOSTICS_SOURCE],
}
CODEC_FIXED_POLICY = {**DIAGNOSTICS_FIXED_POLICY, "schema_version": 7}
CODEC_INPUTS = (
    "policy/service-diagnostics-fuzz-manifest.toml", "policy/service-diagnostics-fuzz.lock",
    "policy/service-diagnostics-fuzz-target.rs", "scripts/service_diagnostics_analysis.py",
    "scripts/run-service-analysis.py", "scripts/verify-time-domain-analysis.py", "policy/ntp-wire-analysis.json",
    "policy/dependency-notices/libfuzzer-sys-0.4.13-LLVM-LICENSE.txt",
)
CODEC_BOUND_INPUTS = (*BOUND_INPUTS, *CODEC_INPUTS)
JOURNAL_METRIC_BOUND_INPUTS: tuple[str, ...] = (
    "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rustfmt.toml", "clippy.toml",
    ".cargo/config.toml", ".cargo/mutants.toml", "policy/rust-workspace.toml",
    "crates/windows-platform/Cargo.toml", "crates/windows-platform/src/lib.rs",
    JOURNAL_METRIC_SOURCE, JOURNAL_METRIC_TEST_SOURCE, JOURNAL_METRIC_PRIVATE_TEST_SOURCE, WRAPPER, CONTROLS,
    "scripts/run-service-analysis.py", "scripts/portable-analysis.py", "scripts/tests/test_portable_analysis.py",
    "scripts/analysis-runtime.py", "scripts/check-analysis.py", "scripts/analysis-controls.py",
    "scripts/check-environment.py", "scripts/check-strict.py", "scripts/dependency_cooldown.py",
    "scripts/slint_linux_sdk.py", "scripts/advisory_snapshot.py", "scripts/tests/test_service_journal_metrics.py",
    "scripts/prepare-product.py", "scripts/verify.py", "scripts/slint_dependency_profile.py",
    "policy/verification-manifest.toml", "policy/analysis-tools.json", "policy/tool-manifest.json",
    "policy/ui-m0-dependencies.json", COMMON.JOURNAL_EQUIVALENCE_PROOF,
)
JOURNAL_METRIC_FIXED_POLICY: dict = {
    **FIXED_POLICY, "schema_version": 8, "subjects": JOURNAL_METRIC_SUBJECTS,
    "critical_files": [JOURNAL_METRIC_SOURCE], "mutation_jobserver_tasks": 0,
}
HEX = re.compile(r"[a-f0-9]{64}\Z")
REMAINING_QUALIFICATION = [
    "Independent source/function/guard reconciliation against the complete generated descriptor inventory, including omitted functions.",
    "Independent semantic and Garde-derived validation controls for behavior outside generated descriptors.",
]


def codec_module():
    """Load new executable helper bytes only for the role that binds them."""
    global CODEC
    if CODEC is None:
        spec = importlib.util.spec_from_file_location(
            "service_diagnostics_analysis", ROOT / "scripts/service_diagnostics_analysis.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        if module.INPUTS != CODEC_INPUTS:
            raise Incomplete("Codec helper input closure differs from its bound role.")
        module.bind(COMMON, ROOT)
        CODEC = module
    return CODEC


def journal_module() -> ModuleType:
    """Load the closed journal compiler registry; it owns no process launcher."""
    global JOURNAL
    if JOURNAL is None:
        spec: ModuleSpec | None = importlib.util.spec_from_file_location(
            "service_journal_contracts", ROOT / "scripts/service_journal_contracts.py")
        if spec is None or spec.loader is None:
            raise Incomplete("Journal compiler registry is unavailable.")
        module: ModuleType = importlib.util.module_from_spec(spec)
        sys.modules[spec.name] = module
        spec.loader.exec_module(module)
        module.bind(COMMON, ROOT)
        JOURNAL = module
    return JOURNAL


def execute_journal(args: argparse.Namespace, report: dict) -> None:
    """Keep the registered diagnostic probes within the existing stable custodian.

    A null freeze, changed source or missing stable-core admission refuses before
    compiler dispatch. This role cannot borrow coverage, mutation or fuzz lanes.
    """
    if args.lane != "contracts":
        raise Incomplete("The journal role permits only compiler contracts.")
    deadline: float | None = args.deadline_monotonic
    if type(deadline) is not float or not 0 < deadline - time.monotonic() <= 300:
        raise Incomplete("Journal contracts require the original remaining 300-second deadline.")
    if any(name in {"RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_ENCODED_RUSTDOCFLAGS"}
           or (name.startswith("CARGO_TARGET_") and name.endswith(("_RUSTFLAGS", "_RUSTDOCFLAGS")))
           for name in os.environ):
        raise Incomplete("Journal contracts forbid ambient compiler flags.")
    helper: ModuleType = journal_module()
    policy: dict = helper.validate_policy(COMMON.read_analysis_json(ROOT / helper.POLICY))
    binding: dict = policy["binding"]
    identity: dict[str, str]
    _, identity = COMMON.PRODUCT.admit_product(ROOT)
    if (len(identity) != binding["source_file_count"]
            or COMMON.canonical_sha256(identity) != binding["candidate_sha256"]
            or any(COMMON.PRODUCT.sha256(ROOT / name) != digest
                   for name, digest in binding["inputs_sha256"].items())):
        raise Incomplete("Journal candidate or compiler helpers changed after freezing.")
    scope: COMMON.Scope = COMMON.Scope("windows-platform", tuple(helper.SUBJECTS.items()), helper.POLICY)
    session: COMMON.Session = COMMON.Session(ROOT, args, report, scope, policy, helper.BOUND_INPUTS)
    primary_failure: BaseException | None = None
    try:
        if (session.product_identity != identity
                or COMMON.read_analysis_json(session.source / helper.POLICY) != policy
                or any(COMMON.PRODUCT.sha256(session.source / name) != digest
                       for name, digest in binding["inputs_sha256"].items())):
            raise Incomplete("Captured journal candidate differs from the admitted freeze.")
        helper.contracts(session, policy, report, deadline)
    except BaseException as error:
        primary_failure = error
        raise
    finally:
        try:
            session.finish()
        except BaseException as error:
            if primary_failure is None:
                raise
            report["secondary_failure"] = {
                "stage": "session.finish", "type": type(error).__name__, "error": str(error)}
    if time.monotonic() > deadline:
        raise Incomplete("Journal deadline exhausted during final custody checks.")
    report["journal_custody_finished"] = True
    report["contracts_qualification_passed"] = True


def selected_subjects(policy: dict) -> dict[str, str]:
    """Choose only an exact current or retained historical wrapper role."""
    schema = policy.get("schema_version")
    if type(schema) is not int or schema not in {5, 6, 7, 8}:
        raise Incomplete("Unknown exact service wrapper schema.")
    return JOURNAL_METRIC_SUBJECTS if schema == 8 else SUBJECTS if schema == 5 else DIAGNOSTICS_SUBJECTS


def policy_path(role: str = "current") -> str:
    """Select one closed metric policy without changing historical global state."""
    if type(role) is not str or role not in {"current", "journal-metrics"}:
        raise Incomplete("Unknown exact service metric role.")
    return JOURNAL_METRIC_POLICY if role == "journal-metrics" else POLICY


def bound_inputs(policy: dict) -> tuple[str, ...]:
    """Keep the historical freeze intact and bind all new shared controls."""
    selected_subjects(policy)
    return (JOURNAL_METRIC_BOUND_INPUTS if policy["schema_version"] == 8 else
            LEGACY_BOUND_INPUTS if policy["schema_version"] == 5 else
            CODEC_BOUND_INPUTS if policy["schema_version"] == 7 else BOUND_INPUTS)


def validate_policy(policy: dict, *, require_binding: bool = True, campaign: bool = False,
                    role: str = "current") -> dict:
    """Reject arbitrary subjects, weakened gates, exceptions and incomplete freezes."""
    if type(policy) is not dict:
        raise Incomplete("Service analysis requires an exact policy object.")
    selected_policy: str = policy_path(role)
    subjects = selected_subjects(policy)
    if (policy["schema_version"] == 8) != (selected_policy == JOURNAL_METRIC_POLICY):
        raise Incomplete("Service metric policy differs from its exact selected role.")
    fixed: dict = (JOURNAL_METRIC_FIXED_POLICY if policy["schema_version"] == 8 else
             FIXED_POLICY if policy["schema_version"] == 5 else
             CODEC_FIXED_POLICY if policy["schema_version"] == 7 else DIAGNOSTICS_FIXED_POLICY)
    extra = {"coverage_guided_fuzzing", "external_contracts"} if policy["schema_version"] == 7 else set()
    if policy["schema_version"] == 7:
        codec_module().require_specs(policy)
    if (set(policy) != set(fixed) | {"binding", "mutation_inventories"} | extra
            or any(type(policy.get(k)) is not type(v) or policy[k] != v
                   for k, v in fixed.items()
                   if policy["schema_version"] != 8 or k != "mutation_equivalences")):
        raise Incomplete("Service analysis requires its exact source-only scope, gates and budgets.")
    binding = policy["binding"]
    if binding is None:
        if require_binding:
            raise Incomplete("Service analysis is not bound to a frozen product candidate.")
    elif (type(binding) is not dict
          or set(binding) != {"source_file_count", "candidate_sha256", "inputs_sha256", "ordinary_tests", "doctests"}
          or type(binding["source_file_count"]) is not int or binding["source_file_count"] <= 0
          or type(binding["candidate_sha256"]) is not str or HEX.fullmatch(binding["candidate_sha256"]) is None
          or type(binding["inputs_sha256"]) is not dict or set(binding["inputs_sha256"]) != set(bound_inputs(policy))
          or any(type(value) is not str or HEX.fullmatch(value) is None for value in binding["inputs_sha256"].values())):
        raise Incomplete("Service candidate/source binding is malformed or incomplete.")
    if binding is not None:
        for kind in ("ordinary_tests", "doctests"):
            names = binding[kind]
            if (type(names) is not list or not 0 < len(names) <= 512
                    or any(type(name) is not str or not 0 < len(name) <= 4096 or "\n" in name or "\r" in name for name in names)
                    or sorted(set(names)) != names):
                raise Incomplete("Service test inventory must be sorted, unique and nonempty.")
        if set(binding["ordinary_tests"]) & set(binding["doctests"]):
            raise Incomplete("Service ordinary and doctest identities overlap.")
    inventories = policy["mutation_inventories"]
    if type(inventories) is not dict or (inventories and set(inventories) != set(subjects)):
        raise Incomplete("Service descriptor review must cover every exact selected portable subject.")
    if inventories:
        for record in inventories.values():
            if (type(record) is not dict or set(record) != {"count", "sha256"}
                    or type(record["count"]) is not int or not 0 < record["count"] <= 512
                    or type(record["sha256"]) is not str or HEX.fullmatch(record["sha256"]) is None):
                raise Incomplete("Service reviewed descriptors require per-file nonempty counts and exact hashes.")
        if sum(record["count"] for record in inventories.values()) > 512:
            raise Incomplete("Service reviewed descriptors exceed the combined 512-variant budget.")
    if campaign and (binding is None or not inventories):
        raise Incomplete("Service mutation requires reviewed and bound actual descriptors first.")
    if policy["schema_version"] == 8 and not COMMON.journal_metric_equivalences_valid(policy):
        raise Incomplete("Journal metrics require their closed current-source equivalence catalog or no exclusions.")
    return policy


def read_policy(root: Path, *, campaign: bool, role: str = "current") -> dict:
    """Bind the actual full product and protected helper bytes before any Session."""
    if any(name in {"RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_ENCODED_RUSTDOCFLAGS"}
           or (name.startswith("CARGO_TARGET_") and name.endswith(("_RUSTFLAGS", "_RUSTDOCFLAGS")))
           for name in os.environ):
        raise Incomplete("Service analysis forbids ambient compiler flag overrides.")
    selected_policy: str = policy_path(role)
    policy: dict = validate_policy(COMMON.read_analysis_json(root / selected_policy), campaign=campaign, role=role)
    binding = policy["binding"]
    _, identity = COMMON.PRODUCT.admit_product(root)
    if (len(identity) != binding["source_file_count"]
            or COMMON.canonical_sha256(identity) != binding["candidate_sha256"]
            or any(COMMON.PRODUCT.sha256(root / name) != digest for name, digest in binding["inputs_sha256"].items())):
        raise Incomplete("Service candidate, source or analysis helpers changed after freezing.")
    manifest = tomllib.loads((root / "policy/verification-manifest.toml").read_text())
    for source in selected_subjects(policy).values():
        if (manifest.get("critical_files", []).count(source) != 1
                or sum(module.get("package") == SCOPE.package and source in module.get("files", [])
                       for module in manifest.get("security_modules", [])) != 1):
            raise Incomplete("Service analysis requires every exact selected critical/security owner registration.")
    return policy


def validate_execution(text: str, policy: dict, *, doctests: bool) -> dict:
    """Require every named test and zero skipped, filtered, failed or duplicate cases."""
    expected = policy["binding"]["ordinary_tests"] + (policy["binding"]["doctests"] if doctests else [])
    names = []
    for line in text.splitlines():
        if line.startswith("test ") and not line.startswith("test result:"):
            match = re.fullmatch(r"test ([^\r\n]+?) \.\.\. ok", line)
            if match is None:
                raise Incomplete("Service native completion lacks its named successful test.")
            names.append(match[1])
    summaries = [line for line in text.splitlines() if line.startswith("test result:")]
    matches = [re.fullmatch(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;.*", line)
               for line in summaries]
    if (not summaries or any(match is None for match in matches)
            or sorted(names) != sorted(expected) or len(set(names)) != len(names)
            or sum(int(match[1]) for match in matches if match is not None) != len(names)):
        raise Incomplete("Service execution omits its complete bound test/doctest inventory.")
    return {"tests_executed": len(names), "test_names": sorted(names), "doctests_included": doctests}


def owned_log(directory: Path, value: str) -> bytes:
    """Read only a bounded relative log under the campaign's owned output."""
    relative = COMMON.analysis_output_path(value)
    if relative.is_absolute() or not relative.parts or ".." in relative.parts:
        raise Incomplete("Service mutation log escapes its owned output.")
    return COMMON.read_analysis_bytes(directory / relative, maximum=16 * 1024 * 1024)


def owned_span(value: str, sources: tuple[str, ...]) -> bool:
    """Match an exact role-owned source through the custodian's namespace aliases."""
    if type(value) is not str or ".." in PurePosixPath(value).parts:
        return False
    return value in sources or (value.startswith("/work/")
        and any(value.endswith("/" + selected) for selected in sources))


def selected_span(value: str, policy: dict | None = None) -> bool:
    """Recognize only the selected role's source/test paths in owned output."""
    schema = None if policy is None else policy.get("schema_version")
    sources: tuple[str, ...] = (LEGACY_ATTRIBUTED_SOURCES if schema == 5 else
               JOURNAL_METRIC_ATTRIBUTED_SOURCES if schema == 8 else
               DIAGNOSTICS_ATTRIBUTED_SOURCES if schema in {6, 7} else ATTRIBUTED_SOURCES)
    return owned_span(value, sources)


def validate_phases(outcome: dict) -> None:
    """Keep the shared phase/status contract and require the fixed JSON diagnostic row."""
    COMMON.mutation_phases(SCOPE, outcome)
    if any("--message-format=json" not in phase["argv"] for phase in outcome["phase_results"]):
        raise Incomplete("Service mutation phases must use the fixed JSON diagnostic format.")


def validate_causes(directory: Path, outcomes: dict, policy: dict, *,
                    subject: str = "lifecycle", require_fresh_build: bool = False) -> dict:
    """Separate owned behavioral failures from actual compiler-unviable variants."""
    subjects = selected_subjects(policy)
    if subject not in subjects:
        raise Incomplete("Service mutation causes require one exact portable subject.")
    expected_file = subjects[subject]
    compiler_targets: set[str] = (LEGACY_COMPILER_TARGETS if policy["schema_version"] == 5
                        else set(JOURNAL_METRIC_COMPILER_SOURCES) if policy["schema_version"] == 8
                        else set(DIAGNOSTICS_COMPILER_SOURCES))
    rows = outcomes.get("outcomes")
    if type(rows) is not list or not 1 <= len(rows) <= 513 or any(type(row) is not dict for row in rows):
        raise Incomplete("Service mutation causes lack their bounded outcome records.")
    checked = {}
    for row in rows:
        validate_phases(row)
        summary = row.get("summary")
        if summary not in {"CaughtMutant", "Unviable"} and not (require_fresh_build and summary == "MissedMutant"):
            continue
        scenario = row.get("scenario")
        mutant = scenario.get("Mutant") if type(scenario) is dict else None
        if (type(mutant) is not dict or mutant.get("package") != SCOPE.package or mutant.get("file") != expected_file
                or type(mutant.get("name")) is not str or not 0 < len(mutant["name"]) <= 4096
                or mutant["name"] in checked):
            raise Incomplete("Service failure cause has a duplicate or out-of-scope identity.")
        data = owned_log(directory, row.get("log_path", ""))
        text = data.decode("utf-8")
        if require_fresh_build and summary in {"CaughtMutant", "MissedMutant"}:
            validate_diagnostics_build_artifacts(mutant["name"], row["phase_results"], text,
                                                 journal=policy["schema_version"] == 8)
        if summary == "MissedMutant":
            continue
        if re.search(r"HARNESS_INCOMPLETE|Cannot allocate memory|memory allocation of [^\n]*failed|"
                     r"No space left on device|No such file or directory|Permission denied|"
                     r"failed to (?:run custom build command|execute process)|could not execute process|"
                     r"internal compiler error", text):
            raise Incomplete("Service failure contains an infrastructure or incomplete-harness cause.")
        diagnostics = []
        for line in text.splitlines():
            if line.startswith('{"reason":') and '"compiler-message"' in line:
                try:
                    diagnostic = json.loads(line)
                except (ValueError, RecursionError) as error:
                    raise Incomplete("Service compiler diagnostic is malformed.") from error
                if (type(diagnostic) is not dict or type(diagnostic.get("message")) is not dict
                        or type(diagnostic.get("target")) is not dict
                        or type(diagnostic["message"].get("spans")) is not list
                        or any(type(span) is not dict for span in diagnostic["message"]["spans"])):
                    raise Incomplete("Service compiler diagnostic lacks its typed source record.")
                diagnostics.append(diagnostic)
        errors = [item for item in diagnostics if item.get("message", {}).get("level") == "error"]
        if summary == "Unviable":
            causes = []
            for item in errors:
                message = item["message"]
                primary = [span for span in message["spans"] if span.get("is_primary") is True]
                target = item["target"].get("name")
                compiler_sources: tuple[str, ...] = (JOURNAL_METRIC_COMPILER_SOURCES.get(target, ())
                                    if policy["schema_version"] == 8 else DIAGNOSTICS_COMPILER_SOURCES.get(target, ())
                                    if policy["schema_version"] in {6, 7} else LEGACY_ATTRIBUTED_SOURCES)
                if (item["target"].get("name") not in compiler_targets
                        or any(not owned_span(span.get("file_name"), compiler_sources) for span in primary)):
                    raise Incomplete("Service unviable output includes a foreign compiler error.")
                if primary:
                    causes.append(message)
                elif (message["spans"] or type(message.get("message")) is not str
                      or re.fullmatch(r"aborting due to \d+ previous errors?(?:; \d+ warnings? emitted)?", message["message"]) is None):
                    raise Incomplete("Service unviable output includes an unattributed compiler error.")
            for line in text.splitlines():
                if line.startswith("error:") and re.fullmatch(
                        r"error: could not compile `windows-platform`(?: \([^\n)]+\))? due to \d+ previous errors?(?:; \d+ warnings? emitted)?", line) is None:
                    raise Incomplete("Service unviable output includes an unclassified native error.")
            if not causes:
                raise Incomplete("Service unviable variant lacks its actual selected compiler diagnostic.")
            checked[mutant["name"]] = {"kind": "compiler-unviable", "log_sha256": hashlib.sha256(data).hexdigest(),
                                      "diagnostics": len(causes), "kill_credit": 0}
            continue
        if errors or re.search(r"error\[E\d+\]|could not compile|HARNESS_INCOMPLETE", text):
            raise Incomplete("Service caught variant contains compiler or incomplete-harness failure.")
        failures = []
        for match in re.finditer(r"^---- ([^\r\n]+) stdout ----\n(.*?)(?=^---- |^failures:|\Z)", text, re.MULTILINE | re.DOTALL):
            name, body = match.groups()
            if name not in policy["binding"]["ordinary_tests"] or f"test {name} ... FAILED" not in text:
                continue
            assertion = re.search(r"panicked at ([^\n]+?):(\d+):\d+:\nassertion[^\n]*failed", body)
            if assertion is not None and selected_span(assertion[1], policy):
                failures.append({"test": name, "kind": "assertion", "source": assertion[1], "line": int(assertion[2])})
            # Only retained lifecycle/privilege Result tests emit these errors.
            # Diagnostics tests return unit and require their own assertion source.
            elif policy["schema_version"] == 5 and (re.search(r"^Error: (?:InvalidTransition|ReportingFailed|OutstandingWork|DeadlineElapsed|DeadlineOverflow|TimeReversed|BudgetError|WorkLimit|CheckpointOverflow|FailureOutcomeRequired|Report\(|Bounds|Length|DuplicatePrivilege|DuplicateTargetIds|UnsupportedAttributes|RemovedEntry|EnginePrivilegeError)\b", body, re.MULTILINE)
                  or re.search(
                      r"^Error: (?:Forbidden\(EnginePrivilegeError \{ privilege: (?:SystemTime|Debug|Impersonate), "
                      r"state: (?:PresentDisabled|PresentEnabled) \}\)|MissingRequired\((?:ChangeNotify|SystemTime)\)"
                      r"|UnexpectedPrivilege|BrokerClockEnabled)$", body, re.MULTILINE)):
                failures.append({"test": name, "kind": "typed-positive-path-refusal"})
        if not failures:
            raise Incomplete("Service caught variant lacks an actual selected behavioral test cause.")
        checked[mutant["name"]] = {"kind": "behavioral", "log_sha256": hashlib.sha256(data).hexdigest(), "causes": failures}
    return {"failures": checked, "compiler_or_harness_kill_credit": 0}


def validate_diagnostics_build_artifacts(mutant: str, phases: list[dict], text: str, *, journal: bool = False) -> None:
    """Require all three exact selected subject targets to rebuild for this overlay."""
    lines = text.splitlines()
    build, test = ("*** " + " ".join(phase["argv"]) for phase in phases)
    if lines.count(build) != 1 or lines.count(test) != 1:
        raise Incomplete(f"Diagnostics mutation lacks exact Build and Test log sections: {mutant}")
    build_lines = [line for line in lines[lines.index(build) + 1:lines.index(test)] if line]
    if (not build_lines or build_lines[-1] != "*** result: Success"
            or any(line.startswith("*** ") for line in build_lines[:-1])):
        raise Incomplete(f"Diagnostics mutation lacks the successful Build log section: {mutant}")

    manifest_source = "crates/windows-platform/Cargo.toml"
    roles = {
        ("windows_platform", ("lib",), False): "src/lib.rs",
        ("windows_platform", ("lib",), True): "src/lib.rs",
        ("clock_journal" if journal else "diagnostics", ("test",), True):
            "tests/clock_journal.rs" if journal else "tests/diagnostics.rs",
    }
    observed = {}
    manifests = set()
    for line in build_lines[:-1]:
        if not line.startswith("{"):
            continue
        try:
            artifact = json.loads(line)
        except (ValueError, RecursionError) as error:
            raise Incomplete(f"Diagnostics mutation has malformed Build JSON: {mutant}") from error
        if type(artifact) is not dict or artifact.get("reason") != "compiler-artifact":
            continue
        manifest = artifact.get("manifest_path")
        if not owned_span(manifest, (manifest_source,)) or not manifest.startswith("/work/"):
            continue
        root = manifest.removesuffix("/Cargo.toml")
        if artifact.get("package_id") != f"path+file://{root}#0.0.0":
            continue
        target, profile = artifact.get("target"), artifact.get("profile")
        if type(target) is not dict or type(profile) is not dict:
            raise Incomplete(f"Diagnostics mutation has malformed subject Build artifacts: {mutant}")
        name, kind, test_profile = target.get("name"), target.get("kind"), profile.get("test")
        if type(name) is not str or type(kind) is not list or type(test_profile) is not bool:
            raise Incomplete(f"Diagnostics mutation has malformed subject Build roles: {mutant}")
        for role, source in roles.items():
            if (name, kind, test_profile) != (role[0], list(role[1]), role[2]):
                continue
            if (target.get("src_path") != f"{root}/{source}" or role in observed
                    or type(artifact.get("fresh")) is not bool):
                raise Incomplete(f"Diagnostics mutation lacks complete unique subject Build artifacts: {mutant}")
            observed[role] = artifact["fresh"]
            manifests.add(manifest)
    if set(observed) != set(roles) or len(manifests) != 1:
        raise Incomplete(f"Diagnostics mutation lacks complete unique subject Build artifacts: {mutant}")
    if any(observed.values()):
        raise Incomplete(f"Diagnostics mutation used stale subject Build artifacts: {mutant}")


def validate_baseline(work: Path, policy: dict, *, subject: str = "lifecycle") -> dict:
    """Check complete actual baseline execution and per-variant causes before scoring."""
    if subject not in selected_subjects(policy):
        raise Incomplete("Service baseline requires one exact portable subject.")
    directory = work / "mutation" / subject / "mutants.out"
    outcomes = COMMON.read_analysis_json(directory / "outcomes.json")
    rows = outcomes.get("outcomes")
    if type(rows) is not list or any(type(row) is not dict for row in rows):
        raise Incomplete("Service baseline lacks actual outcome records.")
    baselines = [row for row in rows if row.get("scenario") == "Baseline"]
    if len(baselines) != 1 or baselines[0].get("summary") != "Success":
        raise Incomplete("Service mutation requires one successful actual baseline.")
    validate_phases(baselines[0])
    data = owned_log(directory, baselines[0].get("log_path", ""))
    return {**validate_execution(data.decode("utf-8"), policy, doctests=True),
            "log_sha256": hashlib.sha256(data).hexdigest(),
            "causes": validate_causes(directory, outcomes, policy, subject=subject,
                                      require_fresh_build=policy["schema_version"] in {7, 8})}


def execute(args, report: dict) -> None:
    """Run only the fixed lane through unchanged source/tool/namespace custody."""
    if args.lane not in {"enumerate", "coverage", "mutation", "all", "contracts", "fuzz"}:
        raise Incomplete("Unknown service analysis lane.")
    role: str = getattr(args, "role", "current")
    selected_policy: str = policy_path(role)
    deadline: float | None = getattr(args, "deadline_monotonic", None)
    if role == "journal-metrics":
        if args.lane in {"contracts", "fuzz"}:
            raise Incomplete("Journal metrics permit only enumeration, coverage and mutation lanes.")
        if (type(deadline) is not float or not math.isfinite(deadline)
                or not 0 < deadline - time.monotonic() <= 1800):
            raise Incomplete("Journal metrics require the original remaining 1800-second deadline.")
    policy: dict = read_policy(ROOT, campaign=args.lane in {"mutation", "all"}, role=role)
    if args.lane in {"contracts", "fuzz"}:
        if policy["schema_version"] != 7:
            raise Incomplete("Codec lanes require the exact schema7 diagnostics role.")
        deadline = getattr(args, "deadline_monotonic", None)
        if type(deadline) is not float:
            raise Incomplete("Codec lanes require the caller's remaining parent wall deadline.")
        if deadline - time.monotonic() > 3600:
            raise Incomplete("Codec deadline exceeds the original one-hour QA budget.")
        codec_module().remaining(deadline, 1)
    subjects = selected_subjects(policy)
    scope: COMMON.Scope = COMMON.Scope("windows-platform", tuple(subjects.items()), selected_policy)
    session_args = argparse.Namespace(**vars(args))
    session_args.tool_admission_profile = "full" if args.lane == "fuzz" else "stable-core"
    if args.lane == "enumerate":
        session_args.lane = "mutation"
    session = COMMON.Session(ROOT, session_args, report, scope, policy, bound_inputs(policy))
    report.update(subjects=subjects, candidate_sha256=policy["binding"]["candidate_sha256"],
                  qualification_passed=False, metrics_passed=False, campaign_admission=False,
                  remaining_independent_qualification=list(REMAINING_QUALIFICATION),
                  generation_gap_controls="Function/guard and Garde-derived coverage require separate source/inventory reconciliation.")

    def run(label: str, command: list[str], timeout: int, **options: object) -> str:
        """Retain exact observed execution and real failure causes before scoring."""
        if role == "journal-metrics":
            if deadline is None:
                raise Incomplete("Journal metrics lost the original execution deadline.")
            timeout = COMMON.remaining_timeout(deadline, timeout)
        result = session.run(label, command, timeout, **options)
        if label == "coverage":
            report["coverage_execution"] = validate_execution(result, policy, doctests=False)
        elif label.startswith("mutation-campaign:"):
            subject = label.removeprefix("mutation-campaign:")
            report.setdefault("baseline_execution", {})[subject] = validate_baseline(session.work, policy, subject=subject)
        return result

    primary_failure: BaseException | None = None
    try:
        binding = policy["binding"]
        if (len(session.product_identity) != binding["source_file_count"]
                or COMMON.canonical_sha256(session.product_identity) != binding["candidate_sha256"]
                or any(COMMON.PRODUCT.sha256(session.source / name) != digest for name, digest in binding["inputs_sha256"].items())
                or COMMON.read_analysis_json(session.source / selected_policy) != policy):
            raise Incomplete("Captured service candidate or protected helpers differ from the frozen policy.")
        if args.lane == "contracts":
            codec_module().contracts(session, policy["external_contracts"], report, args.deadline_monotonic)
        elif args.lane == "fuzz":
            codec_module().fuzz(session, policy["coverage_guided_fuzzing"], report, args.deadline_monotonic)
        elif args.lane == "enumerate":
            enumeration_deadline: float = time.monotonic() + policy["enumeration_wall_seconds"]
            if role == "journal-metrics" and deadline is not None:
                enumeration_deadline = min(enumeration_deadline, deadline)
            listing = COMMON.enumerate_mutation_inventories(scope, subjects, policy, session.tools, run, report,
                deadline=enumeration_deadline, maximum_per_file=512, maximum_total=512)
            if set(listing.inventories) != set(subjects):
                raise Incomplete("Service enumeration omitted an exact portable subject.")
            report["listed_inventories"] = listing.inventories
            report["listed_inventory_bindings"] = {
                name: {"count": len(items), "sha256": COMMON.canonical_sha256({
                    key: {field: value for field, value in item.items() if field != "diff"} for key, item in items.items()})}
                for name, items in listing.inventories.items()}
        else:
            report["campaign_admission"] = args.lane in {"mutation", "all"}
            COMMON.run_analysis_lanes(scope, subjects, policy, session.work, session.tools, run, report, args.lane)
    except BaseException as error:
        primary_failure = error
        raise
    finally:
        try:
            session.finish()
        except BaseException as error:
            if primary_failure is None:
                raise
            report["secondary_failure"] = {
                "stage": "session.finish", "type": type(error).__name__, "error": str(error)}
    if role == "journal-metrics" and (deadline is None or time.monotonic() > deadline):
        raise Incomplete("Journal metrics deadline exhausted during final custody checks.")
    if args.lane in {"coverage", "mutation", "all"}:
        report["metrics_passed"] = True


def main(argv=None) -> int:
    """Report incomplete preparation honestly and retain owned execution receipts."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lane", choices=("enumerate", "coverage", "mutation", "all", "contracts", "fuzz"), required=True)
    parser.add_argument("--role", choices=("current", "journal-contracts", "journal-metrics"), default="current")
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--vendor-dir", type=Path)
    parser.add_argument("--deadline-monotonic", type=float)
    args = parser.parse_args(argv)
    args.tool_admission_profile = "stable-core"
    report = {"status": "incomplete", "scope": "portable service analysis " + args.lane,
              "qualification_passed": False, "metrics_passed": False,
              "remaining_independent_qualification": list(REMAINING_QUALIFICATION)}
    try:
        if args.vendor_dir is None:
            args.vendor_dir = Path(json.loads(COMMON.PRODUCT.POINTER.read_text())["vendor_dir"])
        if args.role == "journal-contracts":
            report["scope"] = "portable journal compiler contracts"
            execute_journal(args, report)
        else:
            execute(args, report)
        report["status"] = "passed"
    except (Incomplete, COMMON.PRODUCT.ENV.Incomplete, OSError, ValueError, KeyError, TypeError, StopIteration) as error:
        report["qualification_passed"] = False
        report["metrics_passed"] = False
        report["error"] = str(error)
    if report.get("owned_output") == str(args.output_dir):
        (args.output_dir / "verification.json").write_text(json.dumps(report, indent=2) + "\n")
    print(report["status"].upper() + ": " + report["scope"], flush=True)
    if report.get("error"):
        print(report["error"], file=sys.stderr)
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
