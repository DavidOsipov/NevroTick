#!/usr/bin/env python3
"""Run the prepared-history development controls through admitted Session.

Usage (requires the existing compiler/vendor admission and execution clearance):
    python3 -B scripts/verify-prepared-history-development.py \
        --vendor-dir /absolute/admitted/vendor --output-dir /fresh/private/output
Use --help for nonexecuting CLI help. Session owns the new external output and
retains source, commands, diagnostics and development.json, including failures.
This fixed stable-core lane does not admit historical metric policies, mutate
their registry, execute mutants, or provide production/native qualification.

GPL-2.0-only, David Osipov with AI assistance, 12 December 2026.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import sys
import tempfile
import time
from types import ModuleType, SimpleNamespace


ROOT = Path(__file__).resolve().parents[1]
INPUTS = (
    "scripts/verify-prepared-history-development.py",
    "scripts/tests/test_prepared_history_development.py",
)
CONTROLS: dict[str, str | None] = {
    "legal_prepared_adaptive_append": None,
    "adaptive_prepared_private_update": "E0451",
    "adaptive_prepared_exclusive_owner": "E0499",
    "adaptive_prepared_double_commit": "E0382",
    "adaptive_prepared_clone_bound": "E0277",
    "adaptive_prepared_copy_bound": "E0277",
    "adaptive_prepared_forwarded_append": "unused_must_use",
}
CONDITIONED_CONTROLS: dict[str, str | None] = {
    "legal_prepared_conditioned_append": None,
    "conditioned_prepared_forwarded_append": "unused_must_use",
}
CONDITIONED_NOTE = "check every contributing observation before committing or cancelling the append"
WALL_SECONDS = 300


def _conditioned_pair() -> tuple[dict[str, dict[str, object]], dict[str, object]]:
    """Exercise the same unannotated forwarder on a genuine one-row preparation."""
    setup: str = '''#![deny(unused_must_use)]
use std::num::NonZeroU64;
use time_core::{
    ConditionedHistory, DeclaredObservationContext, ExactObservationRow, PreparedConditionedAppend,
};

fn wrapper<'a>(attempt: PreparedConditionedAppend<'a>) -> PreparedConditionedAppend<'a> {
    attempt
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let one: NonZeroU64 = NonZeroU64::MIN;
    let context: DeclaredObservationContext =
        DeclaredObservationContext::new(one, one, one, one, one, one);
    let row: ExactObservationRow = ExactObservationRow::new(context, one, 1, true, 0, 1.0)?;
    let mut history: ConditionedHistory = ConditionedHistory::new(context, 3)?;
    let attempt: PreparedConditionedAppend<'_> = history.prepare_append(row, 0.25)?;
'''
    legal: str = setup + '''    let prepared: PreparedConditionedAppend<'_> = wrapper(attempt);
    assert_eq!(prepared.input_prefix(), 0);
    assert!(matches!(prepared.input_rows(), [only] if only.observation_key() == one));
    prepared.commit();
    assert_eq!(history.sample_count(), 1);
    assert!(history.newest_row().is_some_and(|r: &ExactObservationRow| r.observation_key() == one));
    assert_eq!(history.current_precision_seconds(), Some(0.25));
    assert!(history.report().is_none());
    println!("legal-prepared-conditioned-append");
    Ok(())
}
'''
    lint: dict[str, object] = {
        "source": setup + "    wrapper(attempt);\n    Ok(())\n}\n",
        "code": "unused_must_use", "call": "wrapper(attempt);", "line": setup.count("\n") + 1,
        "tokens": ["unused", "PreparedConditionedAppend", "must be used"], "note": CONDITIONED_NOTE,
    }
    return {"legal_prepared_conditioned_append": {"source": legal, "code": None}}, lint


def _load_verifier() -> dict:
    """Load this candidate's existing registry and admitted execution owners."""
    return runpy.run_path(str(ROOT / "scripts/verify-core-analysis.py"))


def _execution_modules(verifier: dict) -> tuple[ModuleType, ModuleType]:
    """Require the actual dynamically loaded module objects before use."""
    common: object = verifier["COMMON"]
    helper: object = verifier["ADAPTIVE_CONTRACTS"]
    if not isinstance(common, ModuleType) or not isinstance(helper, ModuleType):
        raise ValueError("Prepared-history execution owners must be loaded modules.")
    return common, helper


def _report_output(session, requested: Path, report: dict) -> Path | None:
    """Recover only Session's exact created output after constructor failure.

    Session sets owned_output only after its fresh mkdir succeeds. Before that
    marker, or for a different/noncanonical path, no receipt destination exists.
    This recovery never constructs or finishes a speculative partial Session.
    """
    if session is not None:
        return session.output
    marker: object = report.get("owned_output")
    if type(marker) is not str or marker != str(requested) or not requested.is_absolute():
        return None
    try:
        if requested.resolve(strict=True) == requested and requested.is_dir():
            return requested
    except OSError:
        pass
    return None


def _run_controls(verifier: dict, session, settings: dict, report: dict,
                  deadline: float, *, conditioned: bool) -> None:
    """Dispatch one closed selection under one absolute deadline.

    The existing registry executes the legal caller before any adaptive
    E-code refusals. The separate lint lane retains Session's original failure
    observation and then requires its exact owned unused_must_use cause.
    """
    common: ModuleType
    helper: ModuleType
    common, helper = _execution_modules(verifier)
    examples: dict[str, dict[str, object]]
    lint: dict[str, object]
    markers: dict[str, str]
    legal_scope: str
    lint_name: str
    expected: dict[str, str | None]
    if conditioned:
        examples, lint = _conditioned_pair()
        markers = {"legal_prepared_conditioned_append": "legal-prepared-conditioned-append\n"}
        legal_scope = "one conditioned warmup prepare/inspect/commit consumer without current authority"
        lint_name = "conditioned_prepared_forwarded_append"
        expected = CONDITIONED_CONTROLS
    else:
        examples = helper.prepared_append_examples()
        lint = helper.prepared_append_must_use_example()
        markers = {helper.PREPARED_LEGAL_NAME: helper.PREPARED_SUCCESS + "\n"}
        legal_scope = "one bounded prepare/drop/reissue/commit consumer; no current authority"
        lint_name = "adaptive_prepared_forwarded_append"
        expected = CONTROLS
    selected: dict[str, object] = {name: specimen["code"] for name, specimen in examples.items()}
    selected[lint_name] = lint["code"]
    if selected != expected or list(selected) != list(expected):
        raise common.Incomplete("Prepared-history development requires its exact selected controls.")
    report["selected_controls"] = selected
    verifier["_external_contract_registry"](
        session, settings, report, examples, markers, legal_scope, deadline=deadline,
    )
    inputs: Path = session.work / "prepared-lint-input"
    inputs.mkdir(mode=0o700)
    filename: str = lint_name + ".rs"
    source: object = lint["source"]
    if not isinstance(source, str):
        raise common.Incomplete("Prepared forwarder compiler source must be text.")
    raw_source: bytes = source.encode("utf-8")
    (inputs / filename).write_bytes(raw_source)
    session.protect(inputs)
    source_path: str = "/work/prepared-lint-input/" + filename
    dependencies: Path = session.work / "contract-deps"
    report["prepared_forwarder_specimen"] = {
        "name": lint_name, "source_sha256": hashlib.sha256(raw_source).hexdigest(),
        **{key: value for key, value in lint.items() if key != "source"},
    }
    command: list[str] = [
        str(session.stable / "bin/rustc"), "--edition", "2024",
        "--crate-name", lint_name, "--error-format=json", source_path,
        "--extern", "time_core=/work/contract-deps/libtime_core.rlib",
        "--extern", "time_domain=/work/contract-deps/libtime_domain.rlib",
        "-L", "dependency=/work/contract-deps", "--out-dir", "/work/contracts",
    ]
    session.run("prepared-forwarder-negative-development", command,
                common.remaining_timeout(deadline, 60), sealed=[inputs, dependencies],
                negative="unused_must_use")
    result: dict = report["lanes"][-1]
    common.compiler_must_use_cause(result, lint, source_path)
    if conditioned:
        # The shared reader has validated exactly one coded error at the call.
        # Only its own note can establish the type's handling obligation.
        records = (common.ANALYSIS.decode(line) for line in result["output"].splitlines())
        if not any(child["level"] == "note" and child["message"] == CONDITIONED_NOTE
                   for item in records if item["level"] == "error" and item["code"] is not None
                   for child in item["children"]):
            raise common.Incomplete("Conditioned append lacks its exact must-use note.")
    report["prepared_forwarder_lint_attributed"] = True
    report["completed_controls"] = list(expected)


def _publish_verdict(output: Path, report: dict, started: float, deadline: float) -> None:
    """Stage privately, publish exclusively, and retire a late verdict before recovery.

    The final link and draft cleanup consume the original budget too. A failed
    recovery write must never require reopening or overwriting a passing receipt.
    """
    destination: Path = output / "development.json"
    linked: bool = False
    try:
        with tempfile.TemporaryDirectory(prefix=".verdict-", dir=output) as temporary:
            draft: Path = Path(temporary) / destination.name
            draft.write_text(json.dumps(report, sort_keys=True, indent=2) + "\n")
            if time.monotonic() <= deadline:
                os.link(draft, destination, follow_symlinks=False)
                linked = True
        published: float = time.monotonic()
        if linked and published <= deadline:
            return
    except BaseException:
        if linked:
            destination.unlink()
        raise
    report.update(status="incomplete", elapsed_wall_seconds=published - started, deadline_respected=False)
    if linked:
        destination.unlink()
    with destination.open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(report, sort_keys=True, indent=2) + "\n")


def execute(args: argparse.Namespace) -> int:
    """Own one admitted development session; retain failures and final bookends.

    Session admits and creates a fresh private external output before report
    writes. A constructor failure retains its report only after the exact
    internal owned-output marker establishes its created canonical directory.
    All compiler commands and final re-admission share the original wall budget.
    """
    started: float = time.monotonic()
    deadline: float = started + WALL_SECONDS
    conditioned: bool = getattr(args, "conditioned", False)
    settings: dict[str, object] = {
        "tool_admission_profile": "stable-core", "jobs": 1,
        "contracts_wall_seconds": WALL_SECONDS, "maximum_mutants": 0,
        "mutation_equivalences": [],
        "external_consumer_limits": {
            "legal_executions": 1, "negative_compilations": 0 if conditioned else 5},
    }
    report: dict[str, object] = {
        "status": "incomplete", "qualification_passed": False,
        "historical_metric_policy_admitted": False,
        "scope": ("Core conditioned-history two-control development only" if conditioned else
                  "Core prepared-history seven-control development only"),
        "development_settings": settings, "lanes": [],
    }
    session = None
    try:
        verifier: dict = _load_verifier()
        common: ModuleType
        helper: ModuleType
        common, helper = _execution_modules(verifier)
        subject: tuple[str, str] = (
            ("conditioned_history", verifier["CONDITIONED_FIT_SUBJECTS"]["conditioned_history"])
            if conditioned else ("adaptive_history", "crates/time-core/src/regression/adaptive_history.rs"))
        scope: object = common.Scope("time-core", (subject,), "policy/time-core-analysis.json")
        session_args: SimpleNamespace = SimpleNamespace(
            lane="contracts", tool_admission_profile="stable-core",
            output_dir=args.output_dir, vendor_dir=args.vendor_dir)
        session = common.Session(
            ROOT, session_args, report, scope, settings,
            ("scripts/verify-core-analysis.py", *helper.INPUTS, *INPUTS), wall_deadline=deadline)
        report["product_sha256"] = common.canonical_sha256(session.product_identity)
        report["product_source_count"] = len(session.product_identity)
        _run_controls(verifier, session, settings, report, deadline, conditioned=conditioned)
        report["status"] = "passed"
    except BaseException as error:
        report["error"] = str(error) or type(error).__name__
    finally:
        if session is not None:
            try:
                session.finish()
                report["source_tool_vendor_bookends_passed"] = True
            except BaseException as error:
                report["bookend_error"] = str(error) or type(error).__name__
                report["status"] = "incomplete"
        elapsed: float = time.monotonic() - started
        report["elapsed_wall_seconds"] = elapsed
        report["deadline_respected"] = elapsed <= WALL_SECONDS
        if not report["deadline_respected"]:
            report["status"] = "incomplete"
        output: Path | None = _report_output(session, args.output_dir, report)
        if output is not None:
            try:
                _publish_verdict(output, report, started, deadline)
            except OSError as error:
                report["status"] = "incomplete"
                report["publication_error"] = type(error).__name__
                finished: float = time.monotonic()
                report["elapsed_wall_seconds"] = finished - started
                report["deadline_respected"] = finished <= deadline
        summary: dict[str, object] = {key: report.get(key) for key in
                                     ("status", "error", "bookend_error", "deadline_respected")}
        if "publication_error" in report:
            summary["publication_error"] = report["publication_error"]
        print(json.dumps(summary))
    return 0 if report["status"] == "passed" else 1


def main(argv: list[str] | None = None) -> int:
    """Choose one fixed selection and its owned output and admitted vendor inputs."""
    parser: argparse.ArgumentParser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--vendor-dir", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--conditioned", action="store_true",
                        help="run the conditioned pair instead of the seven adaptive controls")
    return execute(parser.parse_args(argv))


if __name__ == "__main__":
    sys.exit(main())
