#!/usr/bin/env python3
"""Focused offline Engine checks on a verified snapshot. No full portable-row credit."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import time
from xml.etree import ElementTree as ET

ROOT = Path("/workspace/NevroTick")
BASE = Path(__file__).resolve().parent
TOOLCHAIN = Path(os.environ["NEVROTICK_TOOLCHAIN"])
NEXTEST = BASE.parent / "cargo/bin/cargo-nextest"
VENDOR = Path(os.environ["NEVROTICK_VENDOR"])
PACKAGE = "nevrotick-engine"
ROW = "product-tests:" + PACKAGE
CASES = (
    'source_policy::tests::rate_doubles_each_own_record_and_does_not_copy_an_effective_interval',
    'source_policy::tests::direct_refusal_changes_a_and_e_without_transitive_alias_propagation',
    'source_policy::tests::modeled_would_block_keeps_both_real_kernel_reservation_debits',
    'source_policy::tests::targeted_reenable_is_atomic_for_stale_foreign_duplicate_and_partial_selections',
    'source_policy::tests::old_pending_cannot_become_current_after_refusal_and_targeted_reenable',
    'source_policy::tests::configuration::source_configuration_first_install_and_equal_replace_retire_old_prepared_plans',
    'source_policy::tests::configuration::source_configuration_replacement_preserves_kod_records_floors_and_targets',
    'source_policy::tests::arithmetic_exhaustion_is_sticky_and_does_not_refund_or_charge_a_healthy_record',
    'series::address_round::tests::cadence::confirmed_update_lost_ack_readback_does_not_reopen_claim',
    'series::address_round::tests::cadence::no_commit_retains_unspent_and_spent_a',
    'series::address_round::tests::cadence::inner_cutoff_and_source_refusal_keep_first_outcome',
    'series::address_round::tests::cadence::in_flight_activation_fences_due_b_until_a_retires',
)
EXPECTED = {(PACKAGE, name) for name in CASES}
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import verify
from verify_engine_semantics import CARGO_CONFIG, DISK_RESERVE


def digest(obj):
    return hashlib.sha256(json.dumps(obj, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def discovery(output):
    """Check the exact filtered library selection before allowing test execution."""
    def unique(pairs):
        fields = dict(pairs)
        require(len(fields) == len(pairs), "Duplicate discovery field")
        return fields

    line, = (line for line in output.splitlines() if line.startswith("{"))
    listing = json.loads(line, object_pairs_hook=unique)
    matched = set()
    count = 0
    for owner, suite in listing["rust-suites"].items():
        cases = suite["testcases"]
        require(verify.test_suite_belongs_to(owner, PACKAGE) and suite["binary-id"] == owner
                and suite["package-name"] == PACKAGE, "Unexpected binary")
        require(suite["status"] == "listed" or (suite["status"] == "skipped" and not cases),
                "Incomplete listing")
        for name, case in cases.items():
            count += 1
            status = case["filter-match"]["status"]
            if status == "matches" and case["ignored"] is False:
                matched.add((owner, name))
            else:
                require(status == "mismatch", "Unexpected filtering outcome")
    require(count == listing["test-count"] and matched == EXPECTED, "Unexpected discovered test set")
    return count


def observe(xml):
    """Only filtered neighbors may be skipped. Check every test and suite total."""
    root = ET.fromstring(xml)
    require(root.tag == "testsuites" and root.get("name") == "nevrotick", "Unexpected JUnit root")
    owners, seen, passed = set(), set(), set()
    for suite in root:
        owner = suite.get("name", "")
        require(suite.tag == "testsuite" and owner not in owners and verify.test_suite_belongs_to(owner, PACKAGE),
                "Unexpected JUnit suite")
        owners.add(owner)
        for test in suite:
            identity = (owner, test.get("name"))
            require(test.tag == "testcase" and test.get("classname") == owner
                    and identity[1] and identity not in seen, "Invalid or duplicate test identity")
            seen.add(identity)
            if identity in EXPECTED:
                require(not len(test), f"Selected test did not pass cleanly: {identity}")
                passed.add(identity)
            else:
                require([child.tag for child in test] == ["skipped"], "Unplanned test outside selection")
    for node in (root, *root):
        for field, n in (("tests", len(node.findall(".//testcase"))),
                         ("skipped", len(node.findall(".//skipped"))), ("errors", 0), ("failures", 0)):
            require(node.get(field) == str(n), f"Contradictory JUnit {field} total")
    require(passed == EXPECTED, "Missing selected test")
    return len(seen) - len(passed)


def main():
    if sys.argv[1:] == ["--list"]:
        print(*CASES, sep="\n")
        return
    require(len(sys.argv) == 1, "Usage: python3 -I -B engine-tests.py [--list]")
    deadline = time.monotonic() + 480

    def guard():
        if time.monotonic() >= deadline:
            return "ENGINE_SMOKE_DEADLINE"
        if shutil.disk_usage(BASE).free < DISK_RESERVE:
            return "ENGINE_SMOKE_DISK_RESERVE"
        return None

    def check_budget():
        if reason := guard():
            raise RuntimeError(reason)

    check_budget()
    toolchain, nextest, vendor = (p.resolve(strict=True) for p in (TOOLCHAIN, NEXTEST, VENDOR))
    helper = verify.sha256(Path(__file__))
    context = verify.ENV.require_cargo_context(ROOT)
    policy, files = verify.admit_product(ROOT)
    tools = verify.admit_tools(ROOT, toolchain, nextest, "portable")
    dependencies = verify.admit_vendor(vendor, policy)
    command = dict(verify.commands("portable", schema_version=policy["schema_version"]))[ROW]
    command = [*command, "-E", " | ".join(f"test(={name})" for name in CASES)]
    print(json.dumps(dict(source_sha256=digest(files), tools=tools, vendor_sha256=digest(dependencies),
                          helper_sha256=helper, command=command)), flush=True)
    check_budget()
    with tempfile.TemporaryDirectory(dir=BASE, prefix="smoke-") as directory:
        work = Path(directory) / "work"
        source = Path(directory) / "source"
        (work / "fixture").mkdir(parents=True)
        (work / "cargo-home").mkdir()
        (work / "cargo-home/config.toml").write_bytes(CARGO_CONFIG)
        for name in files:
            check_budget()
            target = source / name
            target.parent.mkdir(exist_ok=True, parents=True)
            shutil.copyfile(ROOT / name, target)
        require(verify.inventory(source) == files, "Product snapshot changed")
        config = source / ".config/nextest.toml"
        config.write_text(verify.product_nextest(config.read_text()))
        effective = {**files, ".config/nextest.toml": verify.sha256(config)}

        def run(label, argv):
            check_budget()
            require(verify.inventory(source) == effective, "Staged inputs changed")
            invocation = verify.sandbox(toolchain, work, source, vendor, argv, nextest,
                                        lane="portable", label=label)
            limits = verify.command_resources("portable", label, argv)
            result = verify.ENV.run(invocation, cwd=ROOT, timeout=limits["wall_seconds"],
                                    environment={"PATH": "/usr/bin:/bin", "NEVROTICK_SYNTHETIC_CREDENTIAL": "control"},
                                    max_output=4 * 1024**2, resource_guard=guard, wall_deadline=deadline)
            print(json.dumps(dict(stage=label, exit_code=result["exit_code"], failure=result["failure"])), flush=True)
            check_budget()
            require(verify.inventory(source) == effective, "Staged inputs changed during execution")
            return verify.ENV.require_ok(result)

        verify.boundary_control(run)
        require(not os.path.lexists(work / "target"), "Unexpected prior build output")
        listed = discovery(run("discovery:" + PACKAGE, verify.nextest_discovery_command(command)))
        verify.clear_test_report(ROW, work)
        run(ROW, command)
        path = work / "target/nextest/default/junit.xml"
        require(path.is_file() and path.resolve(strict=True) == path and path.stat().st_nlink == 1
                and path.stat().st_size <= 4 * 1024**2, "Invalid JUnit report")
        xml = path.read_bytes()
        skipped = observe(xml)
    require(verify.ENV.require_cargo_context(ROOT) == context and verify.sha256(Path(__file__)) == helper
            and verify.admit_product(ROOT) == (policy, files)
            and verify.admit_tools(ROOT, toolchain, nextest, "portable") == tools
            and verify.admit_vendor(vendor, policy) == dependencies, "Input identity changed")
    check_budget()
    print(json.dumps(dict(status="passed", scope="Engine source-policy and cadence continuation", listed=listed, selected=len(CASES),
                          passed=CASES, filtered_in_junit=skipped, junit_sha256=hashlib.sha256(xml).hexdigest())))


if __name__ == "__main__":
    main()
