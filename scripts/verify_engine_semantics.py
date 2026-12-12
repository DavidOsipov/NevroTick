"""Exercise five fixed Engine substitutions in disposable portable builds.

The unmodified selection must pass first. Each subsequent run must fail only
at the designated consumer with its intended assertion. No generated mutant
or coverage credit. Keep stdout and the exit status together for diagnosis.

GPL-2.0-only, David Osipov with AI assistance, 12 December 2026.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import sys
import tempfile
import time
from typing import NamedTuple
import xml.etree.ElementTree as ET

import verify


ROOT = Path(__file__).resolve().parents[1]
PROFILE = "engine-ke-association"
PACKAGE = "nevrotick-engine"
ROW = "product-tests:" + PACKAGE
DIRECTORY = "crates/nevrotick-engine/src/nts_ke_experiment/"
PREFIX = "nts_ke_experiment::"
WALL_SECONDS = 120


class Challenge(NamedTuple):
    """One unique source change, its actual observer and the diagnostic it must produce."""
    source: str
    before: str
    after: str
    observer: str
    assertion_site: str
    assertion: str


CHALLENGES = {
    "timestamp": Challenge(
        "datagram.rs", "send_before.software().monotonic_after(),", "send_before.software().monotonic(),",
        "datagram::tests::managed_send_return_and_first_read_require_ordered_observations",
        "datagram/tests.rs:5984:5", "assertion `left == right` failed: return start "),
    "generation": Challenge(
        "power_target.rs", "state.epoch = self.epoch.checked_add(1);", "state.epoch = Some(self.epoch);",
        "power_target::tests::retirement_fences_old_preparation_and_stop_scope",
        "power_target.rs:444:9",
        "assertion failed: matches!(duplicate.activate_scope(second.clone()), Err(Failure::Control))"),
    "identity": Challenge(
        "association/ledger.rs", "guard.control.commit(now)?;\n                submission.identity",
        "guard.control.commit(now)?;\n                Arc::clone(&control.first_receipt_identity)",
        "datagram::tests::recovery_tests::worker_tests::whole_job_protected_history_retains_nonzero_and_zero_timestamps",
        "recovery/worker_tests.rs:7308:5", "KE-HIST-01-socket-identity"),
    "owner": Challenge(
        "recovery.rs", "!std::ptr::eq(committed_control, self.receiver.control)",
        "committed_control.origin != self.receiver.control.origin",
        "recovery::receiving_tests::consuming_history_rejects_foreign_receiver_context_and_population",
        "recovery/receiving_tests.rs:139:17", "assertion failed: matches!(result, Err(Failure::Control))"),
    "lifecycle": Challenge(
        "power_target.rs", "PowerEvent::Suspending => true,", "PowerEvent::Suspending => state.binding.is_none(),",
        "power_target::tests::observed_suspend_refuses_preparation_until_automatic_resume",
        "power_target.rs:413:9", "assertion failed: matches!(target.prepare(), Err(Failure::Control))"),
}
NEIGHBOR = PREFIX + "recovery::receiving_tests::consuming_history_preserves_committed_facts_after_late_cancel_and_stop"
SELECTED = {PREFIX + fault.observer for fault in CHALLENGES.values()} | {NEIGHBOR}


def substitute(raw: bytes, fault: Challenge) -> bytes:
    """Return a single changed copy. Ambiguous, obsolete or inert sites require review."""
    before = fault.before.encode()
    if raw.count(before) != 1 or fault.before == fault.after:
        raise ValueError("The semantic substitution site needs review.")
    return raw.replace(before, fault.after.encode())


def matches_failure(name: str, message: str, fault: Challenge) -> bool:
    """Match a pinned Rust assertion, including the exact disputed time interval and read counts."""
    header, _, body = message.partition("\n")
    diagnostic = re.fullmatch(r"thread '" + re.escape(name) + r"' \([0-9]+\) panicked at "
                              r"([^:]+):([0-9]+):([0-9]+):", header)
    if not diagnostic:
        return False
    # The pinned compiler retains the worker's relative module path in its panic.
    path = diagnostic[1].replace("/datagram/../recovery/", "/recovery/")
    if f"{path}:{diagnostic[2]}:{diagnostic[3]}" != DIRECTORY + fault.assertion_site:
        return False
    body = body.removesuffix("\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace")
    if fault.source != "datagram.rs":
        return body == fault.assertion
    # The absolute Instant varies. The independent fixture sets start to +9 ns
    # and the end to +12 ns. A wrong start previously admitted one early read.
    instant = r"Instant \{ tv_sec: ([0-9]{1,20}), tv_nsec: ([0-9]{1,9}) \}"
    pair = re.fullmatch(re.escape(fault.assertion) + instant + r", tail Fixed\(" + instant
                        + r"\)\n  left: 1\n right: 0", body)
    if not pair:
        return False
    start_sec, start_ns, end_sec, end_ns = map(int, pair.groups())
    return (end_sec - start_sec) * 1_000_000_000 + end_ns - start_ns == 3


def observe(xml: bytes, exit_code: int, fault: Challenge | None) -> None:
    """Require the fixed selection and its exact pass/failure attribution in fresh Nextest XML."""
    expected = {} if fault is None else {PREFIX + fault.observer: fault}
    if exit_code != (100 if fault else 0):
        raise ValueError("Expected successful Nextest execution or its test-failure exit.")
    report = ET.fromstring(xml)
    seen: set[tuple[str, str]] = set()
    executed: set[str] = set()
    if report.tag != "testsuites" or report.findall(".//error"):
        raise ValueError("Missing or erroneous Nextest report.")
    owners: set[str] = set()
    for suite in report:
        owner = suite.get("name", "")
        if suite.tag != "testsuite" or owner in owners or not verify.test_suite_belongs_to(owner, PACKAGE):
            raise ValueError("Unexpected test binary.")
        owners.add(owner)
        for key_name, count in (("tests", len(suite)), ("skipped", len(suite.findall("testcase/skipped"))),
                                ("errors", 0), ("failures", len(suite.findall("testcase/failure")))):
            if suite.get(key_name) != str(count):
                raise ValueError("Contradictory suite totals.")
        for case in suite:
            name = case.get("name", "")
            key = (owner, name)
            if case.tag != "testcase" or not name or key in seen or case.get("classname") != owner:
                raise ValueError("Invalid or repeated qualified case.")
            seen.add(key)
            status = [node.tag for node in case if node.tag not in {"system-out", "system-err"}]
            if status == ["skipped"]:
                continue
            if owner != PACKAGE or name not in SELECTED:
                raise ValueError("Unplanned semantic test.")
            executed.add(name)
            if name in expected:
                target = expected[name]
                message = case.findtext("failure") or ""
                if status != ["failure"] or not matches_failure(name, message, target):
                    raise ValueError("The designated assertion did not detect the substitution.")
            elif status:
                raise ValueError("A healthy neighbor failed.")
    totals = {"tests": len(seen), "failures": len(expected), "errors": 0, "skipped": len(seen) - len(executed)}
    if executed != SELECTED or any(report.get(k) != str(n) for k, n in totals.items()):
        raise ValueError("Incomplete semantic test selection or contradictory totals.")


def run_case(toolchain: Path, nextest: Path, vendor: Path, files: dict[str, str],
             command: list[str], fault: Challenge | None, deadline: float, receipt: Path) -> dict:
    """Run one fresh isolated build, bound its output, and remove the entire copy on return."""
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="nevrotick-ke-semantic-") as base:
        source, work = Path(base) / "source", Path(base) / "work"
        (work / "cargo-home").mkdir(parents=True)
        (work / "fixture").mkdir()
        (work / "cargo-home/config.toml").write_text(
            '[source.crates-io]\nreplace-with = "reviewed"\n[source.reviewed]\ndirectory = "/vendor"\n')
        for name in files:
            path = source / name
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, path)
        if verify.inventory(source) != files:
            raise ValueError("Product snapshot changed.")
        effective = files.copy()
        config = ".config/nextest.toml"
        (source / config).write_text(verify.product_nextest((source / config).read_text()))
        effective[config] = verify.sha256(source / config)
        if fault:
            name = DIRECTORY + fault.source
            if name not in files:
                raise ValueError("Unadmitted semantic source.")
            path = source / name
            path.write_bytes(substitute(path.read_bytes(), fault))
            effective[name] = verify.sha256(path)

        def guard() -> str | None:
            """Stop a live invocation on exhausted time or disk reserve."""
            if time.monotonic() >= deadline or shutil.disk_usage(work).free < 5 * 1024 ** 3:
                return "Semantic check resource limit reached."
            return None

        def run(label: str, argv: list[str]) -> str:
            """Launch only the sandbox probe or the fixed Nextest row within the remaining allowance."""
            invocation = verify.sandbox(toolchain, work, source, vendor, argv, nextest,
                                        lane="portable", label=label, profile=PROFILE)
            if verify.inventory(source) != effective or guard():
                raise ValueError("Changed semantic inputs or exhausted budget.")
            limits = verify.command_resources("portable", label, argv, profile=PROFILE)
            remaining = min(limits["wall_seconds"], deadline - time.monotonic())
            if remaining <= 0:
                raise ValueError("No semantic execution time remains.")
            result = verify.ENV.run(invocation, cwd=ROOT, timeout=remaining,
                                    environment={"PATH": "/usr/bin:/bin", "NEVROTICK_SYNTHETIC_CREDENTIAL": "control"},
                                    max_output=4 * 1024 ** 2, resource_guard=guard)
            if guard() or result["failure"] or verify.inventory(source) != effective:
                raise ValueError("Semantic execution interrupted or inputs changed.")
            if label != ROW:
                return verify.ENV.require_ok(result)
            report = work / "target/nextest/default/junit.xml"
            if (not report.is_file() or report.resolve(strict=True) != report or report.stat().st_nlink != 1
                    or report.stat().st_size > 4 * 1024 ** 2):
                raise ValueError("Missing or invalid semantic report.")
            xml = report.read_bytes()
            with receipt.open("xb") as stream:
                stream.write(xml)
            observe(xml, result["exit_code"], fault)
            print(json.dumps({"exit": result["exit_code"], "executed": sorted(SELECTED),
                              "observed_failure": PREFIX + fault.observer if fault else None,
                              "assertion": fault.assertion if fault else None}), flush=True)
            return hashlib.sha256(xml).hexdigest()

        verify.boundary_control(run)
        if os.path.lexists(work / "target"):
            raise ValueError("Semantic build output must be fresh.")
        return {"report_sha256": run(ROW, command), "source": {
            name: digest for name, digest in effective.items() if digest != files[name]}}


def main() -> int:
    """Check the admitted baseline and all variants. Only a complete bookended sequence returns zero."""
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("toolchain-dir", "nextest", "vendor-dir"):
        parser.add_argument("--" + option, type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    output = args.output_dir
    if (not output.is_absolute() or output.parent.resolve(strict=True) != output.parent
            or output.is_relative_to(ROOT) or output.is_relative_to("/mnt")):
        parser.error("Select fresh private Linux output outside the checkout.")
    output.mkdir(mode=0o700)
    toolchain, nextest, vendor = (path.resolve(strict=True) for path in
                                  (args.toolchain_dir, args.nextest, args.vendor_dir))
    deadline = time.monotonic() + 480
    policy, files = verify.admit_product(ROOT)
    verify.SLINT.profile_rows(policy, PROFILE)
    context = verify.ENV.require_cargo_context(ROOT)
    tools = verify.admit_tools(ROOT, toolchain, nextest, "portable")
    dependencies = verify.admit_vendor(vendor, policy)
    runner = verify.sha256(Path(__file__))
    commands = dict(verify.commands("portable", schema_version=policy["schema_version"], profile=PROFILE))
    expression = " | ".join("test(=" + name + ")" for name in sorted(SELECTED))
    command = commands[ROW] + ["-E", expression]
    candidate = hashlib.sha256(json.dumps(files, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    print(json.dumps({"candidate": candidate, "runner": runner, "command": command}), flush=True)
    for label, fault in [("baseline", None), *CHALLENGES.items()]:
        print("Starting", label, flush=True)
        limit = min(deadline, time.monotonic() + WALL_SECONDS)
        result = run_case(toolchain, nextest, vendor, files, command, fault, limit, output / (label + ".xml"))
        if time.monotonic() >= limit:
            raise ValueError("Semantic build or cleanup exceeded its deadline.")
        print(json.dumps({label: result}), flush=True)
    if (verify.ENV.require_cargo_context(ROOT) != context or verify.admit_product(ROOT) != (policy, files) or verify.sha256(Path(__file__)) != runner
            or verify.admit_tools(ROOT, toolchain, nextest, "portable") != tools
            or verify.admit_vendor(vendor, policy) != dependencies or time.monotonic() >= deadline):
        raise ValueError("Semantic run inputs changed or the total budget expired.")
    print("Baseline and five semantic controls passed. No mutation score awarded.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
