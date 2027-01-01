"""Behavioral controls for product admission and result accounting; no Cargo execution."""
import argparse
from collections.abc import Callable
from contextlib import redirect_stderr, redirect_stdout
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import resource
import selectors
import shutil
import subprocess
import sys
import tempfile
import tomllib
from typing import Any, NotRequired, TypedDict
import unittest
from unittest.mock import MagicMock, patch
import xml.etree.ElementTree as ET

if __package__:
    from . import test_engine_ke_dependency_profile as engine_fixtures
else:
    import test_engine_ke_dependency_profile as engine_fixtures

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("product_verify", ROOT / "scripts/verify.py")
VERIFY = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(VERIFY)
EXPECTED_PACKAGES = {
    "nevrotick-ui": "crates/nevrotick-ui", "ntp-wire": "crates/ntp-wire",
    "time-domain": "crates/time-domain", "ntp-exchange": "crates/ntp-exchange",
    "time-core": "crates/time-core", "nevrotick-engine": "crates/nevrotick-engine",
    "windows-platform": "crates/windows-platform",
}
EXPECTED_MEMBERS = 'members = ["crates/nevrotick-ui", "crates/ntp-wire", "crates/time-domain", "crates/ntp-exchange", "crates/time-core", "crates/nevrotick-engine", "crates/windows-platform"]'
EXCHANGE_LOCK = ('[[package]]\nname="ntp-exchange"\nversion="0.0.0"\n'
                 'dependencies=["ntp-wire","time-core","time-domain"]\n')


CORE_LOCK = ('[[package]]\nname="time-core"\nversion="0.0.0"\n'
             'dependencies=["garde","time-domain"]\n')


ENGINE_LOCK = ('[[package]]\nname="nevrotick-engine"\nversion="0.0.0"\n'
               'dependencies=["garde","getrandom","ntp-wire","time-domain","tokio"]\n')
CORE_HISTORY = "automatic_correction::automatic_retry_preserves_overlapping_bounds_until_expiry_then_accepts_replacement"
CORE_MIDPOINT: str = "conditioned_fit::midpoint_rate_excludes_receipt_time_bias"
CORE_PEER_DISTANCE: str = "conditioned_fit::conditional_peer_distance_uses_current_precision"
CORE_DELAY_DOMAIN: str = "conditioned_fit::conditioned_peer_delay_checks_every_operand"
CORE_DELAY_WINDOW: str = "conditioned_fit::conditioned_peer_delay_checks_six_prior_values"
CORE_SCALE_SUFFIX: str = "conditioned_fit::conditioned_residual_scale_uses_original_suffix"
CORE_SCALE_ZERO_LOSS: str = "conditioned_fit::conditioned_residual_scale_refuses_positive_zero_loss"
CORE_ERROR_GEOMETRY: str = "conditioned_fit::conditioned_standard_errors_use_original_geometry"
CORE_ERROR_REFUSAL: str = "conditioned_fit::conditioned_standard_errors_preserve_scale_on_refusal"
CORE_RUNS_SIGNS: str = "conditioned_fit::conditioned_runs_use_computed_signs"
CORE_RUNS_WINDOW: str = "conditioned_fit::conditioned_runs_keep_parent_window"
CORE_SELECTION_FIRST_PASS: str = "conditioned_fit::conditioned_selection_stops_at_first_pass"
CORE_SELECTION_MINIMUM: str = "conditioned_fit::conditioned_selection_distinguishes_minimum"
CORE_SELECTION_FAILURE: str = "conditioned_fit::conditioned_selection_preserves_failure"
CORE_HISTORY_ROWS: str = "conditioned_fit::conditioned_history_retains_decision_rows"
CORE_HISTORY_WINDOW: str = "conditioned_fit::conditioned_history_truncates_decision_window"
CORE_HISTORY_CROSSED: str = "conditioned_fit::conditioned_history_rejects_crossed_inputs"
CORE_APPEND_REPLACEMENT: str = "conditioned_fit::conditioned_append_replaces_full_population"
CORE_APPEND_FAILURE: str = "conditioned_fit::conditioned_append_preserves_late_failure"
CORE_APPEND_PRUNING: str = "conditioned_fit::conditioned_append_prunes_after_commit"
CORE_APPEND_EVICTION: str = "conditioned_fit::conditioned_append_evicts_auxiliary_before_current"
CORE_APPEND_CROSSED: str = "conditioned_fit::conditioned_append_refuses_crossed_inputs"
CORE_PROJECTION_ANCHOR: str = "conditioned_fit::conditioned_projection_keeps_exact_anchor"
CORE_PROJECTION_RATE: str = "conditioned_fit::conditioned_projection_encloses_hidden_rate"
CORE_PROJECTION_ROUNDING: str = "conditioned_fit::conditioned_projection_orders_rounding"
CORE_PROJECTION_STATE: str = "conditioned_fit::conditioned_projection_guards_committed_state"
CORE_RECEIPTS_PRUNING: str = "conditioned_fit::conditioned_receipts_survive_pruning"
CORE_RECEIPTS_FAILURE: str = "conditioned_fit::conditioned_receipts_preserve_failed_append"
CORE_AGREEMENT_ANCHOR: str = "conditioned_fit::conditioned_agreement_uses_raw_anchor"
CORE_AGREEMENT_POPULATION: str = "conditioned_fit::conditioned_agreement_keeps_population"
CORE_SETTLEMENT: tuple[str, ...] = (
    "conditioned_fit::reference::phase::checks_midpoint_until_its_last_contribution",
    "conditioned_fit::reference::phase::checks_original_successor_chart_and_first_midpoint",
    "conditioned_fit::reference::phase::compares_retained_seed_after_delivery",
    "conditioned_fit::reference::phase::compares_settled_support_before_learning",
    "conditioned_fit::reference::phase::rechecks_settled_prediction_at_close",
    "conditioned_fit::reference::phase::custody_uses_the_first_input_and_the_original_receipt",
)
CORE_FIT_OBSERVERS: tuple[str, ...] = (
    CORE_MIDPOINT, CORE_PEER_DISTANCE, CORE_DELAY_DOMAIN, CORE_DELAY_WINDOW,
    CORE_SCALE_SUFFIX, CORE_SCALE_ZERO_LOSS,
    CORE_ERROR_GEOMETRY, CORE_ERROR_REFUSAL, CORE_RUNS_SIGNS, CORE_RUNS_WINDOW,
    CORE_SELECTION_FIRST_PASS, CORE_SELECTION_MINIMUM, CORE_SELECTION_FAILURE,
    CORE_HISTORY_ROWS, CORE_HISTORY_WINDOW, CORE_HISTORY_CROSSED,
    CORE_APPEND_REPLACEMENT, CORE_APPEND_FAILURE, CORE_APPEND_PRUNING, CORE_APPEND_EVICTION, CORE_APPEND_CROSSED,
    CORE_PROJECTION_ANCHOR, CORE_PROJECTION_RATE, CORE_PROJECTION_ROUNDING, CORE_PROJECTION_STATE,
    CORE_RECEIPTS_PRUNING, CORE_RECEIPTS_FAILURE, CORE_AGREEMENT_ANCHOR, CORE_AGREEMENT_POPULATION,
    *CORE_SETTLEMENT,
)
# Regression discriminator, automatic history and thirty-five fit observers.
CORE_REQUIRED_COUNT: int = 37
CORE_FIT_JUNIT: str = "".join(f'<testcase name="{case}"/>' for case in CORE_FIT_OBSERVERS)
ENGINE_MIDPOINT: str = "relative::tests::oscillator_phase_belongs_to_the_exchange_midpoint"
ENGINE_PEER_DISTANCE: str = "quality::tests::conditional_peer_distance_preserves_exchange"
ENGINE_SERIES_QUALITY: str = "actual_series_quality_retains_signed_intervals_source_and_original_age"
ENGINE_UDP_TIMING: tuple[str, ...] = (
    "processing_guard_tests::unmanaged_send_cutoff_uses_both_clock_readings",
    "source_policy::tests::managed_send_cutoff_uses_both_clock_readings",
    "source_policy::tests::managed_plain_receive_cutoff_charges_once_before_policy_effect",
    "processing_guard_tests::pilot_final_guard_time_cutoff_rejects_selected_reply_once",
    "processing_guard_tests::pilot_completion_encloses_both_terminals_and_socket_drop",
    "series::tests::reply_final_guard_time_cutoff_keeps_its_actual_receiving_checkpoint",
    "source_policy::tests::modeled_final_commit_read_equality_and_original_deadline_preserve_history",
    "source_policy::tests::modeled_contended_send_and_commit_leave_deferred_observations_unread",
    "source_policy::tests::managed_serial_retry_transfers_latest_control_across_two_releases",
)
ENGINE_PILOT_JUNIT: str = (
    '<testsuite name="nevrotick-engine::runtime_boundary">'
    + "".join(f'<testcase name="{case}"/>' for case in engine_fixtures.EngineKeExecutionAccountingControls.PILOT_OBSERVERS)
    + '</testsuite>'
)
ENGINE_REBIND_JUNIT: str = (
    '<testsuite name="nevrotick-engine::series">'
    + "".join(f'<testcase name="{case}"/>' for case in engine_fixtures.EngineKeExecutionAccountingControls.REBIND_CASES)
    + '</testsuite>'
)
# Independent fixture identities: no production helper supplies these expectations.
SELECTED_VERSIONS = {
    "castaway": "0.2.4", "cfg-if": "1.0.5", "compact_str": "0.9.1", "garde": "0.23.0",
    "garde_derive": "0.23.0", "getrandom": "0.4.3", "itoa": "1.0.18", "libc": "0.2.191",
    "mio": "1.2.4", "pin-project-lite": "0.2.17", "proc-macro2": "1.0.107", "quote": "1.0.47",
    "rustversion": "1.0.23", "ryu": "1.0.23", "smallvec": "1.16.4", "socket2": "0.6.5",
    "static_assertions": "1.1.0", "syn": "2.0.119", "tokio": "1.54.1", "tokio-macros": "2.7.1",
    "unicode-ident": "1.0.27", "windows-link": "0.2.1", "windows-sys": "0.61.2",
}
RESOLUTION_VERSIONS = {"r-efi": "6.0.0", "wasi": "0.11.1+wasi-snapshot-preview1"}
FIXTURE_BUILD_SCRIPTS = {"getrandom@0.4.3", "libc@0.2.191", "proc-macro2@1.0.107",
                         "quote@1.0.47", "rustversion@1.0.23"}


def closed_core_metadata_fixture() -> dict[str, object]:
    """Independent current-format Core record; never compiler evidence."""
    return {
        "id": "path+file:///work/fixture/crates/time-core#0.0.0",
        "name": "time-core", "version": "0.0.0", "source": None,
        "license": "GPL-2.0-only", "features": {}, "links": None,
        "manifest_path": "/work/fixture/crates/time-core/Cargo.toml",
        "targets": [
            {"kind": ["lib"], "crate_types": ["lib"], "name": "time_core",
             "src_path": "/work/fixture/crates/time-core/src/lib.rs", "edition": "2024",
             "doc": True, "doctest": True, "test": True},
            {"kind": ["test"], "crate_types": ["bin"], "name": "integration",
             "src_path": "/work/fixture/crates/time-core/tests/integration.rs", "edition": "2024",
             "doc": False, "doctest": False, "test": True},
        ],
    }


def _write_nextest_fixture(path: Path, report: ET.Element | str) -> None:
    """Complete the small test inventories with the pinned runner's passing counters."""
    root = ET.fromstring(report) if isinstance(report, str) else report
    root.set("name", "nevrotick")
    for node in (root, *root):
        node.attrib.update(tests=str(len(list(node.iter("testcase")))), failures="0", skipped="0", errors="0")
    for suite in root:
        for case in suite:
            case.attrib.setdefault("classname", suite.get("name", ""))
    ET.ElementTree(root).write(path)


def _fixture_object(value: object) -> dict[str, object]:
    """Keep references to string-keyed raw fixture objects; reject wrong shapes."""
    if type(value) is not dict or any(type(key) is not str for key in value):
        raise AssertionError("Expected a string-keyed fixture object.")
    return value


def _fixture_array(value: object) -> list[object]:
    """Keep the original mutable raw fixture array or reject its wrong shape."""
    if type(value) is not list:
        raise AssertionError("Expected a fixture array.")
    return value


def _copy_fixture(document: dict[str, object]) -> dict[str, object]:
    """Copy inert JSON fixture data without importing or invoking a receiver."""
    return _fixture_object(json.loads(json.dumps(document)))


def _local_core_record(document: dict[str, object]) -> dict[str, object]:
    """Return the one original local Core record in an admitted-shape fixture."""
    matches: list[dict[str, object]] = []
    for value in _fixture_array(document["packages"]):
        record: dict[str, object] = _fixture_object(value)
        if record.get("name") == "time-core" and record.get("source") is None:
            matches.append(record)
    if len(matches) != 1:
        raise AssertionError("Expected exactly one local Core fixture record.")
    return matches[0]


def _assert_core_target_refusal(test: unittest.TestCase, policy: dict[str, object],
                                document: dict[str, object], target: str) -> None:
    """Require the actual metadata wrapper to reach its exact target guard."""
    with patch.object(VERIFY, "require_core_metadata_targets", wraps=VERIFY.require_core_metadata_targets) as guard:
        with test.assertRaisesRegex(VERIFY.ENV.Incomplete, "Core metadata.*two-target inventory"):
            VERIFY.validate_dependency_metadata(target, json.dumps(document), policy)
        guard.assert_called_once()
        test.assertEqual(guard.call_args.args[0], document)


def _assert_core_target_inventory(test: unittest.TestCase, policy: dict[str, object],
                                  healthy: dict[str, object], target: str) -> None:
    """Challenge both exact target records through an otherwise healthy graph."""
    original: str = json.dumps(healthy)
    with patch.object(VERIFY, "require_core_metadata_targets", wraps=VERIFY.require_core_metadata_targets) as guard:
        result: dict[str, object] = _fixture_object(VERIFY.validate_dependency_metadata(target, original, policy))
        test.assertEqual(result["target"], target)
        guard.assert_called_once()
        test.assertEqual(guard.call_args.args[0], healthy)
    updates: tuple[tuple[str, object], ...] = (
        ("kind", ["bin"]), ("crate_types", ["staticlib"]), ("name", "foreign_target"),
        ("src_path", "/foreign/source.rs"), ("edition", "2021"),
        ("required-features", []), ("required-features", ["hidden"]), ("harness", False),
    )
    for index in (0, 1):
        for field, replacement in updates:
            changed: dict[str, object] = _copy_fixture(healthy)
            row: dict[str, object] = _fixture_object(_fixture_array(_local_core_record(changed)["targets"])[index])
            row[field] = replacement
            with test.subTest(target=target, target_index=index, field=field, value=replacement):
                _assert_core_target_refusal(test, policy, changed, target)
        for flag in ("doc", "doctest", "test"):
            for change in ("missing", "flipped", "integer"):
                changed = _copy_fixture(healthy)
                row = _fixture_object(_fixture_array(_local_core_record(changed)["targets"])[index])
                original_flag: object = row[flag]
                if type(original_flag) is not bool:
                    raise AssertionError("Expected an actual fixture Boolean flag.")
                if change == "missing":
                    row.pop(flag)
                elif change == "flipped":
                    row[flag] = not original_flag
                else:
                    row[flag] = int(original_flag)
                with test.subTest(target=target, target_index=index, flag=flag, change=change):
                    _assert_core_target_refusal(test, policy, changed, target)
    for change in ("missing", "extra", "duplicate"):
        changed = _copy_fixture(healthy)
        rows: list[object] = _fixture_array(_local_core_record(changed)["targets"])
        if change == "missing":
            rows.pop()
        elif change == "extra":
            rows.append(_copy_fixture(_fixture_object(rows[1])))
        else:
            rows[0] = _copy_fixture(_fixture_object(rows[1]))
        with test.subTest(target=target, target_records=change):
            _assert_core_target_refusal(test, policy, changed, target)
    reordered: dict[str, object] = _copy_fixture(healthy)
    _fixture_array(_local_core_record(reordered)["targets"]).reverse()
    VERIFY.validate_dependency_metadata(target, json.dumps(reordered), policy)
    test.assertEqual(json.dumps(healthy), original)


def dependency_fixture():
    """Declare inert registry/role facts; no Cargo or real package source is used."""
    selected, metadata = [], []
    for name, version in SELECTED_VERSIONS.items():
        grant = "BSL-1.0" if name == "ryu" else "MIT AND Unicode-3.0" if name == "unicode-ident" else "MIT"
        selected.append({"name": name, "version": version, "checksum": digest((name+"@"+version).encode()),
                         "license": grant, "selected_license": grant, "build_script": name+"@"+version in FIXTURE_BUILD_SCRIPTS,
                         "files_sha256": "f"*64, "upstream_revision": "a"*40})
    for name, version in RESOLUTION_VERSIONS.items():
        metadata.append({"name": name, "version": version, "checksum": digest((name+"@"+version).encode()),
                         "license": "MIT", "files_sha256": "e"*64, "role": "metadata-only"})
    rows = {}
    for target, excluded in (("x86_64-unknown-linux-gnu", {"windows-link", "windows-sys"}),
                             ("x86_64-pc-windows-msvc", {"libc"})):
        identities = sorted(name+"@"+version for name, version in SELECTED_VERSIONS.items() if name not in excluded)
        rows[target] = {"external_packages": identities, "features": {identity: [] for identity in identities},
                        "allowed_build_scripts": sorted(FIXTURE_BUILD_SCRIPTS & set(identities))}
    return {"schema_version": 2, "scope": "Independent inert verifier control", "lockfile_sha256": "0"*64,
            "manifests_sha256": {name: "c"*64 for name in
                ("Cargo.toml", *(directory+"/Cargo.toml" for directory in EXPECTED_PACKAGES.values()))},
            "packages": selected, "metadata_only_packages": metadata, "rows": rows}


def digest(data):
    return hashlib.sha256(data).hexdigest()


class CompileResourceControls(unittest.TestCase):
    """Fixed command authority plus cheap kernel readback; no Cargo execution."""

    @staticmethod
    def release_command(package, prototype=False):
        binary = "nevrotick-ui" if package == "nevrotick-ui" else "nevrotick-observe"
        command = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
            "--config", 'source.reviewed.directory="/vendor"', "--config",
            'target.x86_64-pc-windows-msvc.linker="/work/linker"', "build", "--release",
            "--package", package, "--frozen", "--jobs",
            "6" if prototype and package == "nevrotick-engine" else "12", "--target",
            "x86_64-pc-windows-msvc", "--bin", binary]
        if prototype and package == "nevrotick-engine":
            command += ["--features", "nevrotick-engine/ke-association-prototype"]
        return command

    def assembled(self, command, **context):
        with patch.object(VERIFY.ENV.shutil, "which", side_effect=lambda name: "/usr/bin/" + name):
            return VERIFY.sandbox(Path("/toolchain"), Path("/work"), Path("/source"), Path("/vendor"),
                                  command, None, **context)

    def test_workspace_compilation_uses_six_jobs_with_original_guards(self) -> None:
        """Limit compiler scheduling without changing selected work or ceilings."""
        cargo: list[str] = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
                            "--config", 'source.reviewed.directory="/vendor"']
        expected: dict[str, dict[str, list[str]]] = {
            "portable": {
                "compiler": [*cargo, "check", "--workspace", "--frozen", "--jobs", "6", "--all-targets"],
                "clippy": [*cargo, "clippy", "--workspace", "--frozen", "--jobs", "6", "--all-targets",
                           "--", "-D", "warnings"],
                "rustdoc": [*cargo, "doc", "--workspace", "--frozen", "--jobs", "6", "--lib", "--no-deps"],
            },
            "windows": {
                "windows-compiler": [*cargo, "check", "--workspace", "--frozen", "--jobs", "6",
                                     "--target", "x86_64-pc-windows-msvc", "--all-targets"],
                "windows-clippy": [*cargo, "clippy", "--workspace", "--frozen", "--jobs", "6",
                                   "--target", "x86_64-pc-windows-msvc", "--all-targets", "--", "-D", "warnings"],
            },
        }
        for schema in (2, 3):
            for lane, selected in expected.items():
                rows: dict[str, list[str]] = dict(VERIFY.commands(lane, schema_version=schema))
                for label, command in selected.items():
                    with self.subTest(schema=schema, lane=lane, label=label):
                        self.assertEqual(rows[label], command)
                        self.assertEqual(VERIFY.command_resources(lane, label, command),
                                         {"name": "bootstrap", "cpu_seconds": 90, "wall_seconds": 300})
                        invocation: list[str] = self.assembled(command, lane=lane, label=label)
                        separator: int = invocation.index("--")
                        self.assertEqual(invocation[separator + 1:], [
                            "/usr/bin/prlimit", "--as=4294967296", "--cpu=90", "--nproc=128",
                            "--nofile=256", "--fsize=268435456", "--", *command,
                        ])
                        for guard in ("--unshare-all", "--die-with-parent", "--cap-drop", "--clearenv"):
                            self.assertIn(guard, invocation)
                        runtime_index: int = invocation.index("RUST_TEST_THREADS")
                        self.assertEqual(invocation[runtime_index - 1:runtime_index + 2],
                                         ["--setenv", "RUST_TEST_THREADS", "12"])
                        self.assertNotIn("RUSTFLAGS", invocation)
                        self.assertNotIn("CARGO_ENCODED_RUSTFLAGS", invocation)

    def test_observe_resource_argument_keeps_the_exact_engine_release_boundary(self):
        for profile in ("default", "engine-ke-association"):
            with self.subTest(profile=profile):
                command = self.release_command("nevrotick-engine", profile != "default")
                command[command.index("build")] = "rustc"
                resource = "/work/metadata/observe-" + "a" * 64 + ".res"
                command.extend(["--", "-C", "link-arg=" + resource])
                invocation = self.assembled(command, lane="windows", label="windows-engine-link", profile=profile)
                self.assertIn("--as=4294967296", invocation)
                self.assertIn("--cpu=300", invocation)
                self.assertEqual(invocation[-len(command):], command)
                for changed in (command[:-1] + ["link-arg=/work/metadata/ui.res"],
                                command + ["-C", "target-cpu=native"], command[:-3]):
                    with self.assertRaises(VERIFY.ENV.Incomplete):
                        self.assembled(changed, lane="windows", label="windows-engine-link", profile=profile)
                with self.assertRaises(VERIFY.ENV.Incomplete):
                    self.assembled(command, lane="windows", label="windows-link", profile=profile)

    def test_only_exact_ui_windows_release_gets_eight_gib_address_space(self):
        for profile in ("default", "engine-ke-association"):
            for label, package, limit in (("windows-link", "nevrotick-ui", "--as=8589934592"),
                                           ("windows-engine-link", "nevrotick-engine", "--as=4294967296")):
                with self.subTest(profile=profile, label=label):
                    command = self.release_command(package, profile != "default")
                    invocation = self.assembled(command, lane="windows", label=label, profile=profile)
                    self.assertIn(limit, invocation)
                    self.assertEqual(sum(arg.startswith("--as=") for arg in invocation), 1)
                    self.assertIn("--cpu=300", invocation)
                    self.assertEqual(VERIFY.command_resources("windows", label, command, profile=profile)["wall_seconds"],
                                     600 if package == "nevrotick-ui" else 300)
        legacy = self.assembled(self.release_command("nevrotick-ui"))
        self.assertIn("--as=4294967296", legacy)
        self.assertNotIn("--as=8589934592", legacy)

    def test_ui_entry_arguments_keep_the_exact_ui_release_boundary(self) -> None:
        build: list[str] = self.release_command("nevrotick-ui")
        command: list[str] = VERIFY.link_ui_entry(build, "a" * 64)
        self.assertIn("build", build)
        self.assertEqual(command[command.index("--") + 1:], [
            "-C", "link-arg=/work/metadata/nevrotick-ui-entry-" + "a" * 64 + ".obj",
            "-C", "link-arg=/entry:nevrotick_ui_entry",
            "-C", "link-arg=/map:/work/metadata/nevrotick-ui-entry.map",
        ])
        self.assertEqual(VERIFY.command_resources("windows", "windows-link", command),
                         VERIFY.command_resources("windows", "windows-link", build))
        for changed in (command[:-3] + ["link-arg=/entry:mainCRTStartup", *command[-2:]],
                        command[:-1] + ["link-arg=/map:/work/other.map"],
                        command + ["-C", "target-cpu=native"],
                        VERIFY.link_ui_entry(self.release_command("nevrotick-engine"), "a" * 64)):
            with self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.command_resources("windows", "windows-link", changed)
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.command_resources("windows", "windows-engine-link", command)

    def test_ui_entry_compiler_output_is_outside_the_link_work_mount(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            work: Path = Path(temporary) / "work"
            work.mkdir()
            compiled: Path = work.parent / "compiled-ui-entry"
            calls: list[tuple[str, tuple[str, ...]]] = []

            def run(label: str, arguments: list[str], *, extra: tuple[str, ...]) -> None:
                calls.append((label, extra))
                if label == "ui-baseline-entry-compile":
                    self.assertEqual(arguments[-1], "/baseline-build/entry.obj")
                    (compiled / "entry.obj").write_bytes(b"inert compiler object")

            entry: Path
            pin: str
            with patch.object(VERIFY, "admit_ui_entry_tools"):
                entry, pin = VERIFY.compile_ui_entry(work, run)
            self.assertEqual((entry, pin), (compiled / "entry.obj", digest(b"inert compiler object")))
            self.assertFalse(entry.is_relative_to(work))
            write: tuple[str, ...] = ("--bind", str(compiled), "/baseline-build", "--remount-ro", "/work")
            read: tuple[str, ...] = ("--ro-bind", str(compiled), "/baseline-build", "--remount-ro", "/work")
            self.assertEqual(calls, [
                ("ui-baseline-entry-controls-compile", write),
                ("ui-baseline-entry-controls", read),
                ("ui-baseline-entry-compile", write),
            ])

    def test_exact_default_and_prototype_release_rows_select_only_300_cpu_seconds(self):
        for profile in ("default", "engine-ke-association"):
            for label, package in (("windows-link", "nevrotick-ui"),
                                   ("windows-engine-link", "nevrotick-engine")):
                with self.subTest(profile=profile, label=label):
                    command = self.release_command(package, profile != "default")
                    expected = {"name": "product-windows-release", "cpu_seconds": 300, "wall_seconds": 300}
                    if package == "nevrotick-ui":
                        expected.update(name="product-windows-ui-release", wall_seconds=600,
                                        address_space_bytes=8589934592)
                    self.assertEqual(VERIFY.command_resources("windows", label, command, profile=profile), expected)
                    invocation = self.assembled(command, lane="windows", label=label, profile=profile)
                    self.assertIn("--cpu=300", invocation)
                    self.assertNotIn("--cpu=90", invocation)
                    address_space = "--as=8589934592" if package == "nevrotick-ui" else "--as=4294967296"
                    for guard in (address_space, "--nproc=128", "--nofile=256", "--fsize=268435456",
                                  "--unshare-all", "--cap-drop", "--clearenv", "--ro-bind"):
                        self.assertIn(guard, invocation)
                    self.assertEqual(invocation[-len(command):], command)

    def test_ordinary_optimized_and_external_consumers_keep_the_bootstrap_ceiling(self):
        for lane in ("portable", "windows", "dependencies"):
            for profile in ("default", "engine-ke-association"):
                for label, command in VERIFY.commands(lane, schema_version=3, profile=profile):
                    if label in {"windows-link", "windows-engine-link"}:
                        continue
                    with self.subTest(lane=lane, profile=profile, label=label):
                        self.assertEqual(VERIFY.command_resources(lane, label, command, profile=profile),
                            {"name": "bootstrap", "cpu_seconds": 90, "wall_seconds": 300})
        # A legacy analysis caller receives no new authority merely because its
        # command has --release. Only the actual product dispatcher selects it.
        invocation = self.assembled(self.release_command("nevrotick-ui"))
        self.assertIn("--cpu=90", invocation)
        self.assertNotIn("--cpu=300", invocation)

    def test_wrong_lane_label_profile_or_command_cannot_request_the_larger_ceiling(self):
        command = self.release_command("nevrotick-ui")
        variants = [("portable", "windows-link", command, "default"),
                    ("windows", "compiler", command, "default"),
                    ("native", "windows-link", command, "default"),
                    ("windows", "windows-link", command, "unlimited"),
                    ("windows", "windows-link", command, 300),
                    ("windows", "windows-link", command, False)]
        for token, value in (("--target", "x86_64-unknown-linux-gnu"), ("--jobs", "6"),
                             ("--package", "ntp-wire"), ("--bin", "unreviewed-image")):
            changed = list(command); changed[changed.index(token) + 1] = value
            variants.append(("windows", "windows-link", changed, "default"))
        variants += [("windows", "windows-link", [x for x in command if x != "--frozen"], "default"),
                     ("windows", "windows-link", [x for x in command if x != "--release"], "default"),
                     ("windows", "windows-link", command + ["--config", 'resolver.incompatible-publish-age="allow"'], "default"),
                     ("windows", "windows-link", command + ["--features", "unreviewed"], "default"),
                     ("windows", "windows-engine-link", self.release_command("nevrotick-engine", True), "default"),
                     ("windows", "windows-engine-link", self.release_command("nevrotick-engine"), "engine-ke-association")]
        with patch.object(VERIFY.ENV, "run") as run:
            for lane, label, changed, profile in variants:
                with self.subTest(lane=lane, label=label, command=changed, profile=profile):
                    with self.assertRaises(VERIFY.ENV.Incomplete):
                        self.assembled(changed, lane=lane, label=label, profile=profile)
            run.assert_not_called()

    def test_release_adaptation_refuses_changed_or_missing_bootstrap_guard(self):
        command = self.release_command("nevrotick-ui")
        frame = ["bwrap", "--", "/usr/bin/prlimit", "--as=4294967296", "--cpu=90", "--nproc=128",
                 "--nofile=256", "--fsize=268435456", "--", *command]
        variants = [frame[:4] + ["--cpu=unlimited"] + frame[5:],
                    [x for x in frame if x != "--cpu=90"],
                    ["unrecognized-no-wrapper"],
                    ["--as=8589934592" if x == "--as=4294967296" else x for x in frame]]
        for invocation in variants:
            with self.subTest(invocation=invocation), patch.object(VERIFY.ENV, "sandbox_command", return_value=invocation):
                with self.assertRaises(VERIFY.ENV.Incomplete):
                    VERIFY.sandbox(Path("/toolchain"), Path("/work"), Path("/source"), Path("/vendor"),
                        command, None, lane="windows", label="windows-link")

    def test_kernel_receives_exact_limits_without_running_cargo_or_package_code(self) -> None:
        before: tuple[int, int] = resource.getrlimit(resource.RLIMIT_CPU)
        before_as: tuple[int, int] = resource.getrlimit(resource.RLIMIT_AS)
        probe: list[str] = ["/usr/bin/python3", "-I", "-c",
            "import json,resource; print(json.dumps({name:resource.getrlimit(getattr(resource,name)) "
            "for name in ('RLIMIT_CPU','RLIMIT_AS','RLIMIT_NPROC','RLIMIT_NOFILE','RLIMIT_FSIZE')}))"]
        folder: str
        with tempfile.TemporaryDirectory(prefix="nevrotick-compile-limits-") as folder:
            root: Path = Path(folder)
            name: str
            for name in ("toolchain", "source", "vendor", "work/fixture", "work/cargo-home"):
                (root / name).mkdir(parents=True)
            cpu: int
            label: str | None
            package: str | None
            address_space: int
            for cpu, label, package, address_space in (
                    (90, None, None, 4294967296),
                    (300, "windows-link", "nevrotick-ui", 8589934592),
                    (300, "windows-engine-link", "nevrotick-engine", 4294967296),
                    (240, self.EP1_BUILD_ROW, "nevrotick-engine", 8589934592)):
                command: list[str] = probe if label is None else self.release_command(package)
                context: dict[str, str] = {} if label is None else {"lane": "windows", "label": label}
                if label == self.EP1_BUILD_ROW:
                    command = list(self.EP1_BUILD)
                    context = {"lane": "portable", "label": label, "profile": self.EP1_PROFILE}
                invocation: list[str] = VERIFY.sandbox(root / "toolchain", root / "work", root / "source", root / "vendor",
                    command, None, **context)
                self.assertEqual(invocation[-len(command):], command)
                # Mechanism-only control: after exact product command admission,
                # replace its program with stdlib Python while retaining every
                # namespace/prlimit argument. This is no product-build evidence.
                invocation[-len(command):] = probe
                result: dict[str, list[str] | int | str | None] = VERIFY.ENV.run(
                    invocation, cwd=ROOT, timeout=5, max_output=8192)
                observed: dict[str, list[int]] = json.loads(VERIFY.ENV.require_ok(result))
                self.assertEqual(observed, {"RLIMIT_CPU": [cpu, cpu], "RLIMIT_AS": [address_space, address_space],
                    "RLIMIT_NPROC": [128, 128], "RLIMIT_NOFILE": [256, 256],
                    "RLIMIT_FSIZE": [268435456, 268435456]})
        self.assertFalse(root.exists())
        self.assertEqual(resource.getrlimit(resource.RLIMIT_CPU), before)
        self.assertEqual(resource.getrlimit(resource.RLIMIT_AS), before_as)


    EP1_BUILD = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
                 "--config", 'source.reviewed.directory="/vendor"', "nextest", "archive", "--package",
                 "nevrotick-engine", "--cargo-profile", "release", "--frozen", "--build-jobs", "6",
                 "--lib", "--tests", "--user-config-file", "none", "--features",
                 "nevrotick-engine/ke-association-prototype", "--archive-file", "/work/gnu-ep1-engine.nextest.tar.zst"]
    EP1_ARCHIVE = "gnu-ep1-engine.nextest.tar.zst"
    EP1_EXTRACT = "gnu-ep1-engine-reuse"
    EP1_DISCOVERY = ["cargo", "nextest", "list", "--archive-file", "/work/gnu-ep1-engine.nextest.tar.zst",
                     "--extract-to", "/work/gnu-ep1-engine-reuse", "--workspace-remap", "/work/fixture",
                     "--user-config-file", "none", "--message-format", "json"]
    EP1_REUSE = ["cargo", "nextest", "run",
                 "--cargo-metadata", "/work/gnu-ep1-engine-reuse/target/nextest/cargo-metadata.json",
                 "--binaries-metadata", "/work/gnu-ep1-engine-reuse/target/nextest/binaries-metadata.json",
                 "--target-dir-remap", "/work/gnu-ep1-engine-reuse/target", "--workspace-remap", "/work/fixture",
                 "--user-config-file", "none", "--no-tests=fail"]
    EP1_BUILD_ROW = "engine-ep1-release-test-build"
    EP1_TEST_ROW = "optimized-tests:nevrotick-engine"
    EP1_PROFILE = "engine-ke-association"
    EP1_NEXT_TEST = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
                     "--config", 'source.reviewed.directory="/vendor"', "nextest", "run", "--package",
                     "nevrotick-engine", "--cargo-profile", "release", "--frozen", "--build-jobs",
                     "6", "--lib", "--tests", "--user-config-file", "none", "--no-tests=fail",
                     "--features", "nevrotick-engine/ke-association-prototype"]

    def test_only_the_exact_portable_ep1_archive_gets_240_cpu_seconds_and_eight_gib_as(self) -> None:
        context: dict[str, str] = {"lane": "portable", "label": self.EP1_BUILD_ROW, "profile": self.EP1_PROFILE}
        expected: list[str] = ["/usr/bin/prlimit", "--as=8589934592", "--cpu=240", "--nproc=128",
                    "--nofile=256", "--fsize=268435456", "--", *self.EP1_BUILD]
        invocation: list[str] = self.assembled(self.EP1_BUILD, **context)
        self.assertEqual(invocation[invocation.index("--") + 1:], expected)
        self.assertEqual(VERIFY.command_resources("portable", self.EP1_BUILD_ROW, self.EP1_BUILD,
                                                  profile=self.EP1_PROFILE), {
            "name": "product-gnu-engine-ep1-release-build", "cpu_seconds": 240,
            "wall_seconds": 300, "address_space_bytes": 8589934592,
        })
        bootstrap: list[str] = self.assembled(self.EP1_REUSE, **{**context, "label": self.EP1_TEST_ROW})
        self.assertIn("--cpu=90", bootstrap)
        self.assertIn("--as=4294967296", bootstrap)
        self.assertNotIn("--as=8589934592", bootstrap)
        self.assertIn("--nproc=128", bootstrap)
        settings: dict[str, str] = {
            bootstrap[index + 1]: bootstrap[index + 2]
            for index, argument in enumerate(bootstrap) if argument == "--setenv"
        }
        self.assertEqual(settings["RUST_TEST_THREADS"], "12")
        changes: tuple[tuple[list[str], dict[str, str]], ...] = (
                   (self.EP1_BUILD, {"lane": "windows"}), (self.EP1_BUILD, {"profile": "default"}),
                   (self.EP1_BUILD, {"label": self.EP1_TEST_ROW}), (self.EP1_NEXT_TEST, {}),
                   (["run" if arg == "archive" else arg for arg in self.EP1_BUILD], {}),
                   (["12" if arg == "6" else arg for arg in self.EP1_BUILD], {}),
                   ([*self.EP1_BUILD[:-1], "/work/foreign.nextest.tar.zst"], {}))
        command: list[str]
        change: dict[str, str]
        for command, change in changes:
            with self.subTest(command=command, change=change), self.assertRaises(VERIFY.ENV.Incomplete):
                self.assembled(command, **{**context, **change})

    def test_ep1_archive_requires_the_complete_original_bootstrap_wrapper(self) -> None:
        frame: list[str] = ["bwrap", "--", "/usr/bin/prlimit", "--as=4294967296", "--cpu=90",
                            "--nproc=128", "--nofile=256", "--fsize=268435456", "--", *self.EP1_BUILD]
        variants: list[list[str]] = [
            ["--as=8589934592" if argument == "--as=4294967296" else argument for argument in frame],
            [argument for argument in frame if argument != "--as=4294967296"],
            [argument for argument in frame if argument != "--nproc=128"],
        ]
        wrapper: list[str]
        for wrapper in variants:
            with (self.subTest(wrapper=wrapper),
                  patch.object(VERIFY.ENV, "sandbox_command", return_value=wrapper),
                  self.assertRaises(VERIFY.ENV.Incomplete)):
                VERIFY.sandbox(Path("/toolchain"), Path("/work"), Path("/source"), Path("/vendor"),
                               self.EP1_BUILD, None, lane="portable", label=self.EP1_BUILD_ROW,
                               profile=self.EP1_PROFILE)

    @staticmethod
    def ep1_required_cases() -> set[tuple[str, str]]:
        """Reuse the independent optimized roster without exposing another TestCase to discovery."""
        return engine_fixtures.EngineKeExecutionAccountingControls.expected_cases(optimized=True)

    def exercise_ep1(self, report, launches, *, compile_elapsed=175, compile_exit=0,
                     changed_runtime=False, produce_archive=True, stale_path=None,
                     discovery_elapsed=2, omit_discovery_case=False,
                     executed_neighbor: str | None = "discovered_neighbor", stdout: io.StringIO | None = None):
        with tempfile.TemporaryDirectory(prefix="nevrotick-engine-release-build-") as folder:
            scratch = Path(folder)
            args = argparse.Namespace(lane="portable", profile=self.EP1_PROFILE, vendor_dir=scratch,
                                      toolchain_dir=scratch, scratch_root=scratch, nextest=None,
                                      deny=None, output_dir=None)
            names = {"deny.toml", ".config/nextest.toml", *VERIFY.CHECKER_FILES,
                     *VERIFY.UI_TEXT_CHECKER_FILES, *VERIFY.UI_NATIVE_INPUT_CHECKER_FILES}
            identity = {name: VERIFY.sha256(ROOT / name) for name in names}
            runtime = dict(VERIFY.commands("portable", schema_version=3, profile=self.EP1_PROFILE))[self.EP1_TEST_ROW]
            self.assertEqual(runtime, self.EP1_NEXT_TEST)
            if changed_runtime:
                runtime = [*runtime, "--retries=1"]
            required: set[tuple[str, str]] = self.ep1_required_cases()
            clock = 10.0

            def owns_work():
                return next(scratch.glob("nevrotick-product-*/work"))

            def boundary_control(_run):
                if stale_path is not None:
                    (owns_work() / stale_path).symlink_to("missing")

            def run(invocation, *, timeout, resource_guard, **_kwargs):
                nonlocal clock
                program = invocation[invocation.index("/usr/bin/prlimit") + 7:]
                launches.append((program, timeout))
                work = owns_work()
                junit = work / "target/nextest/default/junit.xml"
                self.assertIsNone(resource_guard())
                if program == self.EP1_BUILD:
                    self.assertIn("--cpu=240", invocation)
                    self.assertFalse((work / self.EP1_EXTRACT).exists())
                    if produce_archive:
                        (work / self.EP1_ARCHIVE).write_bytes(b"inert simulated archive")
                    junit.parent.mkdir(parents=True)
                    junit.write_text("stale before Nextest")
                    clock += compile_elapsed
                    return {"command": invocation, "exit_code": compile_exit, "failure": None, "output": ""}
                self.assertIn("--cpu=90", invocation)
                self.assertEqual((work / self.EP1_ARCHIVE).read_bytes(), b"inert simulated archive")
                if program == self.EP1_DISCOVERY:
                    self.assertEqual(list((work / self.EP1_EXTRACT).iterdir()), [])
                    self.assertEqual(junit.read_text(), "stale before Nextest")
                    clock += discovery_elapsed
                    selection = required | {("nevrotick-engine", "discovered_neighbor")}
                    if omit_discovery_case:
                        selection = selection - {min(required)}
                    suites = {}
                    for suite, case in sorted(selection):
                        binary = suites.setdefault(suite, {"package-name": "nevrotick-engine", "binary-id": suite,
                                                           "status": "listed", "testcases": {}})
                        binary["testcases"][case] = {"ignored": False, "filter-match": {"status": "matches"}}
                    output = json.dumps({"rust-suites": suites, "test-count": len(selection)})
                    return {"command": invocation, "exit_code": 0, "failure": None, "output": "Cargo status\n" + output}
                self.assertEqual(program, self.EP1_REUSE)
                self.assertFalse(junit.exists())
                junit.parent.mkdir(parents=True, exist_ok=True)
                root = ET.Element("testsuites")
                executed = required if executed_neighbor is None else required | {("nevrotick-engine", executed_neighbor)}
                for suite in sorted({suite for suite, _ in executed}):
                    binary = ET.SubElement(root, "testsuite", name=suite)
                    for name in sorted(name for owner, name in executed if owner == suite):
                        ET.SubElement(binary, "testcase", name=name, classname=suite)
                _write_nextest_fixture(junit, root)
                return {"command": invocation, "exit_code": 0, "failure": None, "output": ""}

            with (patch.object(VERIFY, "admit_product", return_value=({"schema_version": 3}, identity)),
                  patch.object(VERIFY, "admit_vendor", return_value={}),
                  patch.object(VERIFY, "admit_tools", return_value={}),
                  patch.object(VERIFY.SLINT, "profile_rows"),
                  patch.object(VERIFY, "commands", return_value=[(self.EP1_TEST_ROW, runtime)]),
                  patch.object(VERIFY, "native_input_control_commands", return_value=[]),
                  patch.object(VERIFY, "text_contract_commands", return_value=[]),
                  patch.object(VERIFY, "boundary_control", side_effect=boundary_control),
                  patch.object(VERIFY, "summarize_test_counts", return_value={}),
                  patch.object(VERIFY.ENV.shutil, "which", side_effect=lambda name: "/usr/bin/" + name),
                  patch.object(VERIFY.time, "monotonic", side_effect=lambda: clock),
                  patch.object(VERIFY.ENV, "run", side_effect=run),
                  redirect_stdout(stdout if stdout is not None else io.StringIO())):
                VERIFY.execute(ROOT, args, report)

    def test_ep1_shared_wall_and_junit_belong_to_the_existing_test_run(self):
        report, launches = {}, []
        self.exercise_ep1(report, launches)
        self.assertEqual(launches, [(self.EP1_BUILD, 300), (self.EP1_DISCOVERY, 125), (self.EP1_REUSE, 123)])
        build, discovery, tests = report["lanes"]
        self.assertEqual(build["lane"], self.EP1_BUILD_ROW)
        self.assertNotIn("tests", build)
        self.assertNotIn("tests", discovery)
        self.assertEqual(build["wall_timeout_seconds"], 300)
        self.assertEqual(tests["lane"], self.EP1_TEST_ROW)
        self.assertEqual(tests["wall_timeout_seconds"], 123)
        planned: set[tuple[str, str]] = self.ep1_required_cases()
        discovered: set[tuple[str, str]] = planned | {("nevrotick-engine", "discovered_neighbor")}
        self.assertEqual(discovery["lane"], f"test-discovery:{self.EP1_TEST_ROW}")
        for record in (discovery, tests["tests"]):
            self.assertEqual(record["planned_cases"], sorted(planned))
            self.assertEqual(record["discovered_cases"], sorted(discovered))
        self.assertEqual(tests["tests"]["executed"], len(discovered))
        self.assertEqual(tests["tests"]["executed_cases"], sorted(discovered))
        chronology = ("nevrotick-engine", "nts_ke_experiment::datagram::tests::"
                      "managed_send_return_and_first_read_require_ordered_observations")
        self.assertIn(chronology, tests["tests"]["planned_cases"])
        self.assertIn(chronology, tests["tests"]["executed_cases"])
        quality: tuple[str, str] = ("nevrotick-engine::quality", ENGINE_SERIES_QUALITY)
        self.assertIn(quality, discovery["planned_cases"])
        self.assertIn(quality, discovery["discovered_cases"])
        self.assertIn(quality, tests["tests"]["executed_cases"])

    def test_ep1_missing_discovery_or_exhausted_discovery_budget_stops_before_replay(self):
        for options in ({"omit_discovery_case": True}, {"discovery_elapsed": 125}):
            report, launches = {}, []
            with self.subTest(options=options), self.assertRaises(VERIFY.ENV.Incomplete):
                self.exercise_ep1(report, launches, **options)
            self.assertEqual(launches, [(self.EP1_BUILD, 300), (self.EP1_DISCOVERY, 125)])
            self.assertTrue(all("tests" not in row for row in report["lanes"]))
            self.assertIn("mandatory qualified" if "omit_discovery_case" in options else "wall budget",
                          report["lanes"][-1]["failure"])

    def test_ep1_replay_cannot_lose_a_discovered_case_even_with_all_mandatory_cases(self):
        report, launches = {}, []
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differ from their discovery"):
            self.exercise_ep1(report, launches, executed_neighbor=None)
        self.assertEqual(launches[-1], (self.EP1_REUSE, 123))
        self.assertNotIn("tests", report["lanes"][-1])
        self.assertIn("differ from their discovery", report["lanes"][-1]["failure"])

    def test_ep1_replay_refuses_equal_count_substitution_of_a_nonmandatory_case(self):
        report, launches = {}, []
        stdout: io.StringIO = io.StringIO()
        message: str = "Nextest execution identities differ from their discovery inventory."
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differ from their discovery"):
            self.exercise_ep1(report, launches, executed_neighbor="replacement_neighbor", stdout=stdout)
        self.assertEqual(launches[-1], (self.EP1_REUSE, 123))
        replay = report["lanes"][-1]
        self.assertEqual(replay["lane"], self.EP1_TEST_ROW)
        self.assertEqual(replay["exit_code"], 0)
        self.assertEqual(replay["failure"], message)
        self.assertNotIn("tests", replay)
        self.assertNotIn(f"PASSED: {self.EP1_TEST_ROW}", stdout.getvalue())

    def test_ep1_replay_refuses_text_in_place_of_a_discovery_case_set(self):
        report, launches = {}, []
        stdout: io.StringIO = io.StringIO()
        with (patch.object(VERIFY, "validate_test_discovery", return_value="unexpected text"),
              self.assertRaisesRegex(VERIFY.ENV.Incomplete, "did not return a qualified case set")):
            self.exercise_ep1(report, launches, stdout=stdout)
        self.assertEqual(launches, [(self.EP1_BUILD, 300), (self.EP1_DISCOVERY, 125)])
        discovery = report["lanes"][-1]
        self.assertEqual(discovery["lane"], f"test-discovery:{self.EP1_TEST_ROW}")
        self.assertEqual(discovery["failure"], "Nextest discovery did not return a qualified case set.")
        self.assertNotIn("discovered_cases", discovery)
        self.assertNotIn(f"PASSED: test-discovery:{self.EP1_TEST_ROW}", stdout.getvalue())
        self.assertTrue(all("tests" not in row for row in report["lanes"]))

    def test_ep1_failed_or_overdue_compile_is_retained_without_launching_nextest(self):
        for elapsed, exit_code, output in ((175, 101, True), (300, 0, True), (175, 0, False)):
            report, launches = {}, []
            with self.subTest(elapsed=elapsed, exit_code=exit_code, output=output), self.assertRaises(VERIFY.ENV.Incomplete):
                self.exercise_ep1(report, launches, compile_elapsed=elapsed, compile_exit=exit_code,
                                  produce_archive=output)
            self.assertEqual(launches, [(self.EP1_BUILD, 300)])
            [build] = report["lanes"]
            self.assertEqual((build["lane"], build["exit_code"]), (self.EP1_BUILD_ROW, exit_code))
            self.assertNotIn("tests", build)
            if not exit_code:
                self.assertIn("wall budget" if output else "no archive", build["failure"])

    def test_ep1_archive_and_extraction_paths_must_be_fresh(self):
        for path in (self.EP1_ARCHIVE, self.EP1_EXTRACT):
            report, launches = {}, []
            with self.subTest(path=path), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "must be fresh"):
                self.exercise_ep1(report, launches, stale_path=path)
            self.assertEqual(launches, [])

    def test_ep1_changed_runtime_is_rejected_before_any_process(self):
        report, launches = {}, []
        with self.assertRaises(VERIFY.ENV.Incomplete):
            self.exercise_ep1(report, launches, changed_runtime=True)
        self.assertEqual(launches, [])
        self.assertEqual(report["lanes"], [])


    def _exercise_grouped_core_row(self, lane: str, report: dict[str, object], launches: list[list[str]],
                                   stdout: io.StringIO, *, executed_neighbors: tuple[str, ...],
                                   omit_discriminator: bool = False) -> tuple[list[str], list[str]]:
        """Exercise actual dispatch/accounting with inert subprocess observations only."""
        discriminator: str = "regression::release_build_preserves_regression_admission"
        neighbor: str = "regression::discovered_neighbor"
        with tempfile.TemporaryDirectory(prefix="nevrotick-core-discovery-") as folder:
            scratch: Path = Path(folder)
            args: argparse.Namespace = argparse.Namespace(lane="portable", profile="default", vendor_dir=scratch,
                toolchain_dir=scratch, scratch_root=scratch, nextest=None, deny=None, output_dir=None)
            names: set[str] = {"deny.toml", ".config/nextest.toml", *VERIFY.CHECKER_FILES,
                              *VERIFY.UI_TEXT_CHECKER_FILES, *VERIFY.UI_NATIVE_INPUT_CHECKER_FILES}
            identity: dict[str, str] = {name: VERIFY.sha256(ROOT / name) for name in names}
            runtime: list[str] = dict(VERIFY.commands("portable", schema_version=3))[lane]
            discovery: list[str] = list(runtime)
            discovery[discovery.index("nextest") + 1] = "list"
            discovery.remove("--no-tests=fail")
            discovery.extend(["--message-format", "json"])

            def observed_run(invocation: list[str], *, timeout: float, **_options: object) -> dict[str, object]:
                """Supply controlled discovery/JUnit bytes; execute no child program."""
                self.assertGreater(timeout, 0)
                program: list[str] = invocation[invocation.index("/usr/bin/prlimit") + 7:]
                launches.append(program)
                work: Path = next(scratch.glob("nevrotick-product-*/work"))
                junit: Path = work / "target/nextest/default/junit.xml"
                if program == discovery:
                    self.assertEqual(launches, [discovery])
                    cases: dict[str, object] = {
                        name: {"ignored": False, "filter-match": {"status": "matches"}}
                        for name in (neighbor, CORE_HISTORY, *CORE_FIT_OBSERVERS)}
                    if not omit_discriminator:
                        cases[discriminator] = {"ignored": False, "filter-match": {"status": "matches"}}
                    output: str = json.dumps({"test-count": len(cases), "rust-suites": {"time-core::integration": {
                        "package-name": "time-core", "binary-id": "time-core::integration", "status": "listed",
                        "testcases": cases}}})
                else:
                    self.assertEqual(program, runtime)
                    self.assertEqual(launches, [discovery, runtime])
                    self.assertFalse(junit.exists())
                    junit.parent.mkdir(parents=True, exist_ok=True)
                    root: ET.Element = ET.Element("testsuites")
                    suite: ET.Element = ET.SubElement(root, "testsuite", name="time-core::integration")
                    for name in (discriminator, CORE_HISTORY, *CORE_FIT_OBSERVERS, *executed_neighbors):
                        ET.SubElement(suite, "testcase", name=name, classname="time-core::integration")
                    _write_nextest_fixture(junit, root)
                    output = ""
                return {"command": invocation, "exit_code": 0, "failure": None, "output": output}

            with (patch.object(VERIFY, "admit_product", return_value=({"schema_version": 3}, identity)),
                  patch.object(VERIFY, "admit_vendor", return_value={}),
                  patch.object(VERIFY, "admit_tools", return_value={}),
                  patch.object(VERIFY, "commands", return_value=[(lane, runtime)]),
                  patch.object(VERIFY, "native_input_control_commands", return_value=[]),
                  patch.object(VERIFY, "text_contract_commands", return_value=[]),
                  patch.object(VERIFY, "boundary_control"),
                  patch.object(VERIFY, "summarize_test_counts", return_value={}),
                  patch.object(VERIFY.ENV.shutil, "which", side_effect=lambda name: "/usr/bin/" + name),
                  patch.object(VERIFY.ENV, "run", side_effect=observed_run), redirect_stdout(stdout)):
                VERIFY.execute(ROOT, args, report)
            return discovery, runtime

    def test_grouped_core_rows_discover_before_executing_the_same_selection(self) -> None:
        for lane in ("product-tests:time-core", "optimized-tests:time-core"):
            report: dict[str, object] = {}
            launches: list[list[str]] = []
            stdout: io.StringIO = io.StringIO()
            with self.subTest(lane=lane):
                discovery, runtime = self._exercise_grouped_core_row(lane, report, launches, stdout,
                    executed_neighbors=("regression::discovered_neighbor",))
                self.assertEqual(launches, [discovery, runtime])
                rows: list[object] = _fixture_array(report["lanes"])
                self.assertEqual(len(rows), 2)
                discovered: dict[str, object] = _fixture_object(rows[0])
                executed: dict[str, object] = _fixture_object(rows[1])
                counts: dict[str, object] = _fixture_object(executed["tests"])
                self.assertEqual(discovered["lane"], "test-discovery:" + lane)
                self.assertEqual(executed["lane"], lane)
                self.assertEqual(counts["executed"], CORE_REQUIRED_COUNT + 1)
                self.assertCountEqual(_fixture_array(counts["executed_cases"]), _fixture_array(discovered["discovered_cases"]))
                self.assertEqual(counts["discovered_cases"], discovered["discovered_cases"])

    def test_grouped_core_rows_reject_missing_extra_or_substituted_execution_neighbors(self) -> None:
        neighbors: tuple[tuple[str, ...], ...] = (
            (), ("regression::replacement_neighbor",),
            ("regression::discovered_neighbor", "regression::extra_neighbor"),
        )
        for lane in ("product-tests:time-core", "optimized-tests:time-core"):
            for executed_neighbors in neighbors:
                report: dict[str, object] = {}
                launches: list[list[str]] = []
                stdout: io.StringIO = io.StringIO()
                with self.subTest(lane=lane, neighbors=executed_neighbors):
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "execution identities differ from their discovery"):
                        self._exercise_grouped_core_row(lane, report, launches, stdout,
                            executed_neighbors=executed_neighbors)
                    self.assertEqual(len(launches), 2)
                    rows: list[object] = _fixture_array(report["lanes"])
                    executed: dict[str, object] = _fixture_object(rows[-1])
                    self.assertEqual(executed["lane"], lane)
                    self.assertEqual(executed["exit_code"], 0)
                    self.assertEqual(executed["failure"], "Nextest execution identities differ from their discovery inventory.")
                    self.assertNotIn("tests", executed)
                    self.assertNotIn("PASSED: " + lane, stdout.getvalue())

    def test_grouped_core_discovery_refusal_stops_before_the_test_launch(self) -> None:
        for lane in ("product-tests:time-core", "optimized-tests:time-core"):
            report: dict[str, object] = {}
            launches: list[list[str]] = []
            stdout: io.StringIO = io.StringIO()
            with self.subTest(lane=lane), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "discovery lacks mandatory qualified"):
                self._exercise_grouped_core_row(lane, report, launches, stdout,
                    executed_neighbors=("regression::discovered_neighbor",), omit_discriminator=True)
            self.assertEqual(len(launches), 1)
            rows: list[object] = _fixture_array(report["lanes"])
            self.assertEqual(len(rows), 1)
            self.assertEqual(_fixture_object(rows[0])["lane"], "test-discovery:" + lane)
            self.assertNotIn("tests", _fixture_object(rows[0]))


class TextContractControls(unittest.TestCase):
    def test_actual_coverage_result_requires_complete_nonempty_both_direction_success(self):
        healthy = {"status": "passed", "active_ids": 497, "used_ids": 497, "errors": []}
        self.assertEqual(VERIFY.validate_text_coverage_result(json.dumps(healthy)), healthy)
        for changed in ({**healthy, "status": "failed"}, {**healthy, "errors": ["missing"]},
                        {**healthy, "used_ids": 496}, {**healthy, "active_ids": 0, "used_ids": 0},
                        {**healthy, "active_ids": True, "used_ids": True},
                        {**healthy, "active_ids": 497.0}, {}, [], "passed"):
            with self.subTest(changed=changed), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.validate_text_coverage_result(json.dumps(changed))
        for output in ("", "not JSON", " " * 65537):
            with self.subTest(length=len(output)), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.validate_text_coverage_result(output)

    def test_text_contract_rows_use_frozen_source_and_executed_controls(self):
        expected = [
            ("ui-text-controls", ["python3", "-X", "dev", "-Werror", "-B", "-m", "unittest",
                                  "discover", "-s", "scripts/tests", "-p", "test_ui_text_coverage.py", "-v"]),
            ("ui-text-codegen-controls", ["python3", "-X", "dev", "-Werror", "-B", "-m", "unittest",
                                          "discover", "-s", "scripts/tests", "-p", "test_ui_text_codegen.py", "-v"]),
            ("ui-text-native-controls", ["python3", "-X", "dev", "-Werror", "-B", "-m", "unittest",
                                          "discover", "-s", "scripts/tests", "-p", "test_ui_text_native.py", "-v"]),
            ("ui-text-coverage", ["python3", "-X", "dev", "-Werror", "-B",
                                  "scripts/check-ui-text.py", "--root", "/work/fixture"]),
        ]
        for lane in ("portable", "windows", "dependencies"):
            self.assertEqual(VERIFY.text_contract_commands(lane, schema_version=3), expected)
            self.assertEqual(VERIFY.text_contract_commands(lane, schema_version=2), [])
        for schema in (True, 0, 4):
            with self.subTest(schema=schema), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.text_contract_commands("portable", schema_version=schema)
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.text_contract_commands("unselected", schema_version=3)

    def test_native_input_row_is_separate_frozen_and_all_schema3_lanes(self):
        expected = [("ui-native-input-controls", ["python3", "-X", "dev", "-Werror", "-B", "-m", "unittest",
                                                  "discover", "-s", "scripts/tests", "-p", "test_native_input_source.py", "-v"])]
        self.assertEqual(VERIFY.UI_NATIVE_INPUT_CHECKER_FILES,
                         ("scripts/native_input_source.py", "scripts/tests/test_native_input_source.py"))
        for lane in ("portable", "windows", "dependencies"):
            self.assertEqual(VERIFY.native_input_control_commands(lane, schema_version=3), expected)
            self.assertEqual(VERIFY.native_input_control_commands(lane, schema_version=2), [])
            self.assertNotIn("ui-native-input-controls", dict(VERIFY.text_contract_commands(lane, schema_version=3)))
        for schema in (True, 0, 4):
            with self.subTest(schema=schema), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.native_input_control_commands("portable", schema_version=schema)
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.native_input_control_commands("unselected", schema_version=3)

    def test_text_control_result_cannot_pass_with_zero_skipped_or_absent_tests(self):
        self.assertEqual(VERIFY.validate_text_control_result("Ran 29 tests in 0.1s\n\nOK\n"), 29)
        for output in ("", "Ran 0 tests in 0.1s\n\nOK\n", "Ran 29 tests in 0.1s\n\nOK (skipped=1)\n",
                       "Ran 29 tests in 0.1s\n\nOK (expected failures=1)\n", "Ran 29 tests in 0.1s\n\nFAILED\n"):
            with self.subTest(output=output), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.validate_text_control_result(output)


class ProductAdmissionTests(unittest.TestCase):
    def setUp(self):
        # Inert legacy source/feature fixtures supply no registry-age approval.
        # The actual cooldown constructor is tested separately; this spy also
        # proves every product entry reaches that mandatory boundary.
        age = patch.object(VERIFY, "require_root_cooldown_admission", return_value={"fixture": True})
        self.age_admission = age.start()
        self.addCleanup(age.stop)
        policy_age = patch.object(VERIFY.SLINT.COOLDOWN, "validate_policy_admission")
        policy_age.start()
        self.addCleanup(policy_age.stop)
        temporary = tempfile.TemporaryDirectory(prefix="product-admission-control-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in (*VERIFY.SOURCE_FILES, *VERIFY.STRICT.CONFIG_FILES, *VERIFY.CHECKER_FILES,
                     *VERIFY.STRICT.WINDOWS_CNG_ROLE_SOURCES,
                     *VERIFY.STRICT.WINDOWS_SERVICE_LIBTEST_SOURCES,
                     *VERIFY.STRICT.WINDOWS_PRESTART_COMPILER_SOURCES,
                     *VERIFY.STRICT.WINDOWS_MSIX_INERT_SOURCES,
                     *VERIFY.STRICT.WINDOWS_PRESTART_IDENTITY_SOURCES,
                     *VERIFY.STRICT.WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES,
                     *VERIFY.STRICT.WINDOWS_PRESTART_GUARDIAN_SOURCES,
                     *VERIFY.STRICT.WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES,
                     *VERIFY.STRICT.WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES,
                     *VERIFY.STRICT.WINDOWS_ENGINE_HELPER_SOURCES,
                     "tools/windows-sandbox/engine-facade-consumer.rs",
                     *VERIFY.STRICT.WINDOWS_ALLOCATION_ROLE_SOURCES,
                     *VERIFY.STRICT.WINDOWS_EVENT_RESOURCE_ROLE_SOURCES,
                     *VERIFY.UI_TEXT_CHECKER_FILES, *VERIFY.UI_NATIVE_INPUT_CHECKER_FILES):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            if (ROOT / name).is_file():
                shutil.copyfile(ROOT / name, path)
            else:
                path.write_text("")
        (self.root / "policy").mkdir(exist_ok=True)
        for name in ("rust-workspace.toml", "tool-manifest.json"):
            shutil.copyfile(ROOT / "policy" / name, self.root / "policy" / name)
        (self.root / "Cargo.toml").write_text(
            '[workspace]\n' + EXPECTED_MEMBERS + '\n' +
            '[workspace.package]\nlicense="GPL-2.0-only"\n' +
            (ROOT / "policy/rust-workspace.toml").read_text())
        for package, directory in EXPECTED_PACKAGES.items():
            member = self.root / directory
            (member / "src").mkdir(parents=True, exist_ok=True)
            (member / "Cargo.toml").write_text(
                f'[package]\nname="{package}"\nversion="0.0.0"\n' +
                ('license="GPL-3.0-only"\n' if package == "nevrotick-ui" else 'license.workspace=true\n') +
                '[lints]\nworkspace=true\n')
            if package == "time-core":
                path: Path = member / "Cargo.toml"
                path.write_text(path.read_text().replace('[lints]', 'autotests=false\n\n'
                    '[[test]]\nname="integration"\npath="tests/integration.rs"\n\n[lints]'))
                tests: Path = member / "tests"
                tests.mkdir()
                shutil.copyfile(ROOT / "crates/time-core/tests/integration.rs", tests / "integration.rs")
                for module_name in VERIFY.CORE_LAYOUT.MODULE_NAMES:
                    (tests / (module_name + ".rs")).write_text("// Inert layout fixture; never compiled.\n")
            if package == "nevrotick-ui":
                # Role admission checks the declared executable source; this
                # inert fixture is never built or run.
                (member / "src/main.rs").write_text("fn main() {}\n")
                with (member / "Cargo.toml").open("a") as stream:
                    stream.write('[dependencies]\ngarde={version="=0.23.0",default-features=false,features=["derive"]}\n'
                                 '[target.\'cfg(windows)\'.dependencies]\n'
                                 'windows-sys={version="=0.61.2",default-features=false,features=['
                                 '"Win32_Foundation","Win32_Graphics_Gdi","Win32_System_LibraryLoader",'
                                 '"Win32_UI_WindowsAndMessaging","Win32_UI_Controls"]}\n')
            if package in {"time-domain", "time-core", "windows-platform"}:
                with (member / "Cargo.toml").open("a") as stream:
                    stream.write('[dependencies]\ngarde={version="=0.23.0",default-features=false,features=["derive"]}\n')
                    if package == "time-core":
                        stream.write('time-domain={version="=0.0.0",path="../time-domain"}\n')
            if package == "ntp-exchange":
                with (member / "Cargo.toml").open("a") as stream:
                    stream.write('[dependencies]\nntp-wire={version="=0.0.0",path="../ntp-wire"}\n'
                                 'time-domain={version="=0.0.0",path="../time-domain"}\n'
                                 '[dev-dependencies]\ntime-core={version="=0.0.0",path="../time-core"}\n')
            if package == "nevrotick-engine":
                with (member / "Cargo.toml").open("a") as stream:
                    stream.write('[dependencies]\ngarde={version="=0.23.0",default-features=false,features=["derive"]}\n'
                                 'getrandom={version="=0.4.3",default-features=false}\n'
                                 'ntp-wire={version="=0.0.0",path="../ntp-wire"}\n'
                                 'time-domain={version="=0.0.0",path="../time-domain"}\n'
                                 'tokio={version="=1.54.1",default-features=false,features=["rt","net","time","sync","macros"]}\n'
                                 '[[bin]]\nname="nevrotick-observe"\npath="src/bin/nevrotick-observe.rs"\n')
                (member / "src/bin").mkdir()
                (member / "src/bin/nevrotick-observe.rs").write_text("fn main() {}\n")
                (member / "tests").mkdir()
                (member / "tests/runtime_boundary.rs").write_text("// Inert admission fixture; never compiled.\n")
            (member / "src/lib.rs").write_text('//! Test control; never compiled.\n')
        self.policy = dependency_fixture()
        records = self.policy["packages"] + self.policy["metadata_only_packages"]
        lock = ('version = 4\n' + CORE_LOCK + ENGINE_LOCK +
                '[[package]]\nname="nevrotick-ui"\nversion="0.0.0"\n'
                '[[package]]\nname="ntp-wire"\nversion="0.0.0"\n'
                '[[package]]\nname="time-domain"\nversion="0.0.0"\ndependencies=["garde"]\n'
                '[[package]]\nname="windows-platform"\nversion="0.0.0"\ndependencies=["garde"]\n' + EXCHANGE_LOCK)
        for entry in records:
            lock += ('[[package]]\nname="'+entry["name"]+'"\nversion="'+entry["version"]+'"\n'
                     'source="registry+https://github.com/rust-lang/crates.io-index"\nchecksum="'+entry["checksum"]+'"\n')
        (self.root / "Cargo.lock").write_text(lock)
        self.policy["lockfile_sha256"] = VERIFY.sha256(self.root / "Cargo.lock")
        self.policy["manifests_sha256"] = {name: VERIFY.sha256(self.root / name)
            for name in ("Cargo.toml", *(directory+"/Cargo.toml" for directory in EXPECTED_PACKAGES.values()))}
        self.write_policy()

    def write_policy(self):
        (self.root / "policy/ui-m0-dependencies.json").write_text(json.dumps(self.policy))

    def test_gui_test_debug_budget_is_scoped_and_retains_arithmetic_checks(self):
        policy = tomllib.loads((ROOT / "policy/rust-workspace.toml").read_text())["profile"]
        self.assertEqual(policy.get("test"), {"package": {"nevrotick-ui": {"debug": 0}}})
        self.assertTrue(policy["release"]["overflow-checks"])
        self.assertTrue(policy["verify-release"]["debug-assertions"])
        self.assertEqual(policy["release"]["debug"], "limited")
        self.assertNotIn("dev", policy)

    def test_every_product_entry_requires_graph_age_admission_before_execution(self):
        self.age_admission.side_effect = VERIFY.ENV.Incomplete("registry age decision unadmitted")
        with patch.object(VERIFY.ENV, "run") as execute:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "registry age decision unadmitted"):
                VERIFY.admit_product(self.root)
            execute.assert_not_called()
        self.age_admission.assert_called_once_with(self.root, self.policy)

    def test_restored_build_workers_match_original_per_owner_counts(self):
        bounded: set[str] = {"product-tests:nevrotick-ui", "product-tests:time-core", "optimized-tests:time-core",
                             "product-tests:ntp-wire", "product-tests:time-domain", "optimized-tests:time-domain",
                             "compiler", "clippy", "rustdoc", "windows-compiler", "windows-clippy"}
        for schema in (2, 3):
            for lane in ("portable", "windows"):
                for label, command in VERIFY.commands(lane, schema_version=schema):
                    if "--jobs" not in command and "--build-jobs" not in command:
                        continue
                    with self.subTest(schema=schema, lane=lane, row=label):
                        flag = "--build-jobs" if "nextest" in command else "--jobs"
                        expected = "6" if label in bounded else "12"
                        self.assertEqual(command[command.index(flag) + 1], expected)
                        self.assertIn("--frozen", command)

    def test_prior_single_member_graph_no_longer_hides_missing_protocol_member(self):
        path = self.root / "Cargo.toml"
        path.write_text(path.read_text().replace(
            EXPECTED_MEMBERS,
            'members = ["crates/nevrotick-ui"]'))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "reviewed.*workspace members"):
            VERIFY.admit_product(self.root)

    def test_prior_two_member_graph_cannot_hide_the_domain(self):
        path = self.root / "Cargo.toml"
        path.write_text(path.read_text().replace(
            EXPECTED_MEMBERS,
            'members = ["crates/nevrotick-ui", "crates/ntp-wire"]'))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "reviewed.*workspace members"):
            VERIFY.admit_product(self.root)

    def test_reviewed_time_domain_graph_is_accepted(self):
        _, files = VERIFY.admit_product(self.root)
        self.assertIn("crates/time-domain/src/lib.rs", files)
        self.assertIn("crates/ntp-wire/src/lib.rs", files)
        self.assertIn("crates/nevrotick-ui/src/lib.rs", files)

    def test_product_admission_receives_prestart_identity_source_binding(self):
        VERIFY.admit_product(self.root)
        name = "tools/windows-service-fixture/msix/installed_identity.psm1"
        path = self.root / name
        original = path.read_bytes()
        try:
            path.write_bytes(original + b"\n# wrong source after role capture\n")
            with patch.object(VERIFY.ENV, "run") as execute:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete,
                                            "Pre-start identity role differs"):
                    VERIFY.admit_product(self.root)
                execute.assert_not_called()
        finally:
            path.write_bytes(original)
        VERIFY.admit_product(self.root)

    def test_product_admission_receives_deployment_owner_source_binding(self):
        VERIFY.admit_product(self.root)
        for name in (
            "tools/windows-service-fixture/msix/prestart_deployment_owner.ps1.in",
            "tools/windows-service-fixture/msix/prestart_mapped_deployment.py",
            "tools/windows-service-fixture/msix/prestart_deployment_session.psm1",
            "tools/windows-service-fixture/msix/prestart_child.psm1",
            "tools/windows-service-fixture/msix/prestart_helper_build.py",
            "tools/windows-service-fixture/msix/prestart_actor_token.cs",
            "tools/windows-service-fixture/msix/prestart_observer_child.cs",
            "tools/windows-service-fixture/msix/prestart_archive_facts.cs",
            "tools/windows-service-fixture/msix/prestart_scm_window.cs",
        ):
            with self.subTest(name=name):
                path = self.root / name
                original = path.read_bytes()
                try:
                    path.write_bytes(original + b"\n# wrong source after role capture\n")
                    with patch.object(VERIFY.ENV, "run") as execute:
                        # The observer source is also in the earlier installed-identity role.
                        refusal = ("Pre-start identity role differs" if name.endswith("prestart_observer_child.cs")
                                   else "Pre-start deployment owner role differs")
                        with self.assertRaisesRegex(VERIFY.ENV.Incomplete,
                                                    refusal):
                            VERIFY.admit_product(self.root)
                        execute.assert_not_called()
                finally:
                    path.write_bytes(original)
        VERIFY.admit_product(self.root)

        manifest = self.root / "policy/verification-manifest.toml"
        text = manifest.read_text()
        header, selected = text.split("[windows_prestart_deployment_owner_role]", 1)
        for before, after in (
            ('role = "lab-prestart-deployment-owner-entry"', 'role = "lab-prestart-installed-identity"'),
            ('observed_evidence = "source-attribution-only"', 'observed_evidence = "native-qualified"'),
        ):
            with self.subTest(before=before):
                self.assertIn(before, selected)
                manifest.write_text(header + "[windows_prestart_deployment_owner_role]" +
                                    selected.replace(before, after, 1))
                with patch.object(VERIFY.ENV, "run") as execute:
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete,
                                                "Pre-start deployment owner role differs"):
                        VERIFY.admit_product(self.root)
                    execute.assert_not_called()
        manifest.write_text(text)
        VERIFY.admit_product(self.root)

    def test_product_admission_receives_guardian_add_type_source_binding(self):
        VERIFY.admit_product(self.root)
        for name in (
            "tools/windows-service-fixture/msix/prestart_deployment_guardian.ps1",
            "tools/windows-service-fixture/msix/prestart_deployment_job.cs",
        ):
            with self.subTest(name=name):
                path = self.root / name
                original = path.read_bytes()
                try:
                    path.write_bytes(original + b"\n# source changed after role capture\n")
                    with patch.object(VERIFY.ENV, "run") as execute:
                        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Pre-start"):
                            VERIFY.admit_product(self.root)
                        execute.assert_not_called()
                finally:
                    path.write_bytes(original)
        VERIFY.admit_product(self.root)

        manifest = self.root / "policy/verification-manifest.toml"
        original = manifest.read_text()
        head, section = original.split("[windows_prestart_guardian_role]", 1)
        manifest.write_text(head + "[windows_prestart_guardian_role]" + section.replace(
            'observed_evidence = "source-attribution-only"',
            'observed_evidence = "native-qualified"', 1))
        with patch.object(VERIFY.ENV, "run") as execute:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Pre-start guardian role differs"):
                VERIFY.admit_product(self.root)
            execute.assert_not_called()
        manifest.write_text(original)
        VERIFY.admit_product(self.root)

    def test_product_admission_receives_watchdog_relay_source_binding(self):
        VERIFY.admit_product(self.root)
        path = self.root / "tools/windows-service-fixture/msix/prestart_deployment_relay.psm1"
        original = path.read_bytes()
        try:
            path.write_bytes(original.replace(
                b"'prestart_deployment_activation.psm1'", b"'other.psm1'", 1))
            with patch.object(VERIFY.ENV, "run") as execute:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete,
                                            "Pre-start watchdog/relay source route"):
                    VERIFY.admit_product(self.root)
                execute.assert_not_called()
        finally:
            path.write_bytes(original)
        VERIFY.admit_product(self.root)

    def test_product_admission_receives_observer_fixture_source_binding(self) -> None:
        VERIFY.admit_product(self.root)
        path: Path = self.root / "tools/windows-service-fixture/msix/test_prestart_observer.ps1"
        original: bytes = path.read_bytes()
        try:
            path.write_bytes(original.replace(b"/platform:x64", b"/platform:anycpu", 1))
            with patch.object(VERIFY.ENV, "run") as execute:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete,
                                            "Pre-start observer fixture source route"):
                    VERIFY.admit_product(self.root)
                execute.assert_not_called()
        finally:
            path.write_bytes(original)
        VERIFY.admit_product(self.root)

        manifest: Path = self.root / "policy/verification-manifest.toml"
        source: str = manifest.read_text()
        head: str
        section: str
        head, section = source.split("[windows_prestart_observer_fixture_role]", 1)
        manifest.write_text(head + "[windows_prestart_observer_fixture_role]" + section.replace(
            'observed_evidence = "source-attribution-only"',
            'observed_evidence = "native-qualified"', 1))
        with patch.object(VERIFY.ENV, "run") as execute:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete,
                                        "Pre-start observer fixture role differs"):
                VERIFY.admit_product(self.root)
            execute.assert_not_called()
        manifest.write_text(source)
        VERIFY.admit_product(self.root)

    def test_reviewed_seven_member_graph_is_accepted(self):
        with patch.object(VERIFY.ENV, "run") as run:
            _, files = VERIFY.admit_product(self.root)
            run.assert_not_called()
        for directory in EXPECTED_PACKAGES.values():
            self.assertIn(directory + "/src/lib.rs", files)

    def test_engine_selected_role_false_native_evidence_refuses_product_admission(self):
        _, files = VERIFY.admit_product(self.root)
        self.assertIn("policy/verification-manifest.toml", files)
        path: Path = self.root / "policy/verification-manifest.toml"
        source: str = path.read_text()
        marker: str = 'observed_evidence = "source-attribution-only"'
        self.assertGreaterEqual(source.count(marker), 5)
        before, selected = source.split("[windows_engine_selected_roles]", 1)
        self.assertIn(marker, selected)
        path.write_text(before + "[windows_engine_selected_roles]" + selected.replace(
            marker, 'observed_evidence = "native-qualified"', 1))
        with patch.object(VERIFY.ENV, "run") as run:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Engine selected image"):
                VERIFY.admit_product(self.root)
            run.assert_not_called()

    def test_service_libtest_role_refuses_crossed_and_false_native_claims_before_product_work(self):
        _, files = VERIFY.admit_product(self.root)
        self.assertIn("policy/verification-manifest.toml", files)
        path = self.root / "policy/verification-manifest.toml"
        original = path.read_text()
        for before, after in ((
                'role = "lab-service-libtest"', 'role = "lab-engine"'), (
                'required_evidence = "emitted-and-loaded-modules-plus-effective-native-policy-pending"',
                'required_evidence = "passed"')):
            with self.subTest(before=before):
                self.assertEqual(original.count(before), 1)
                path.write_text(original.replace(before, after, 1))
                with patch.object(VERIFY.ENV, "run") as run:
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Service libtest role"):
                        VERIFY.admit_product(self.root)
                    run.assert_not_called()
        path.write_text(original)
        VERIFY.admit_product(self.root)

    def test_product_admission_enforces_actual_cargo_configuration_before_execution(self):
        path = self.root / ".cargo/config.toml"
        healthy = path.read_text()
        self.assertEqual(healthy, (ROOT / ".cargo/config.toml").read_text())
        with patch.object(VERIFY.ENV.subprocess, "Popen") as launch:
            _, files = VERIFY.admit_product(self.root)
            self.assertEqual(files[".cargo/config.toml"], digest(healthy.encode()))
            launch.assert_not_called()
        changes = (
            ("generic CPU", "target-cpu=x86-64-v3", "target-cpu=x86-64"),
            ("missing strict CET", '    "-C", "link-arg=/CETCOMPATSTRICT",\n', ""),
            ("missing DLL search policy", '    "-C", "link-arg=/DEPENDENTLOADFLAG:0xA00",\n', ""),
            ("trailing CFG override", '    "-C", "link-arg=/WX",\n',
             '    "-C", "link-arg=/WX",\n    "-C", "control-flow-guard=no",\n'),
            ("zero cooldown", 'global-min-publish-age = "14 days"', 'global-min-publish-age = "0 days"'),
            ("shorter cooldown", 'global-min-publish-age = "14 days"', 'global-min-publish-age = "13 days"'),
            ("unselected thirty-day cooldown", 'global-min-publish-age = "14 days"', 'global-min-publish-age = "30 days"'),
            ("missing cooldown", '[registry]\nglobal-min-publish-age = "14 days"\n', ""),
            ("age resolver allowance", 'incompatible-publish-age = "deny"', 'incompatible-publish-age = "allow"'),
            ("missing age denial", '[resolver]\nincompatible-publish-age = "deny"\n', ""),
        )
        for name, before, after in changes:
            self.assertEqual(healthy.count(before), 1, "Counterexample must change one configuration input")
            path.write_text(healthy.replace(before, after))
            with self.subTest(case=name), patch.object(VERIFY.ENV.subprocess, "Popen") as launch:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differs from the admitted"):
                    VERIFY.admit_product(self.root)
                launch.assert_not_called()
        path.write_text(healthy)
        path.write_text(healthy + '\n[registries.crates-io]\nmin-publish-age="0 days"\n')
        with patch.object(VERIFY.ENV.subprocess, "Popen") as launch:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differs from the admitted"):
                VERIFY.admit_product(self.root)
            launch.assert_not_called()
        path.write_text(healthy)

    def test_first_party_license_roles_are_exact_even_with_refreshed_pins(self):
        paths = [self.root / "Cargo.toml", *(self.root / directory / "Cargo.toml"
                                            for directory in EXPECTED_PACKAGES.values())]
        for path in paths:
            healthy = path.read_text()
            if path == self.root / "Cargo.toml":
                changes = [('license="GPL-2.0-only"', 'license="GPL-3.0-only"'),
                           ('license="GPL-2.0-only"', 'license="GPL-2.0-or-later"'),
                           ('license="GPL-2.0-only"', 'license-file="LICENSE"'),
                           ('license="GPL-2.0-only"', 'license="GPL-2.0-only"\nlicense-file="LICENSE"')]
            elif path.parent.name == "nevrotick-ui":
                changes = [('license="GPL-3.0-only"', 'license.workspace=true'),
                           ('license="GPL-3.0-only"', 'license="GPL-2.0-only"'),
                           ('license="GPL-3.0-only"', 'license="GPL-3.0-or-later"'),
                           ('license="GPL-3.0-only"', 'license-file="LICENSE"'),
                           ('license="GPL-3.0-only"', 'license="GPL-3.0-only"\nlicense-file="LICENSE"')]
            else:
                changes = [('license.workspace=true', 'license="GPL-3.0-only"'),
                           ('license.workspace=true', 'license="GPL-2.0-only"'),
                           ('license.workspace=true', 'license.workspace=1'),
                           ('license.workspace=true', 'license.workspace=false'),
                           ('license.workspace=true', ''),
                           ('license.workspace=true', 'license.workspace=true\nlicense-file="LICENSE"')]
            for before, after in changes:
                with self.subTest(path=path.relative_to(self.root), declaration=after):
                    path.write_text(healthy.replace(before, after))
                    self.policy["manifests_sha256"][str(path.relative_to(self.root))] = VERIFY.sha256(path)
                    self.write_policy()
                    with patch.object(VERIFY.ENV, "run") as run:
                        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "license"):
                            VERIFY.admit_product(self.root)
                        run.assert_not_called()
            path.write_text(healthy)
            self.policy["manifests_sha256"][str(path.relative_to(self.root))] = VERIFY.sha256(path)
            self.write_policy()
        VERIFY.admit_product(self.root)

    def test_ui_baseline_dependencies_are_exact_even_with_refreshed_pins(self):
        path = self.root / "crates/nevrotick-ui/Cargo.toml"
        healthy = path.read_text()
        variants = [healthy.replace('version="=0.23.0"', 'version="=0.23.1"'),
                    healthy.replace('version="=0.61.2"', 'version="=0.61.1"'),
                    healthy.replace('default-features=false', 'default-features=true'),
                    healthy.replace('default-features=false', 'default-features=0'),
                    healthy.replace('default-features=false,', ''),
                    healthy.replace('features=["derive"]', 'features=["derive","serde"]'),
                    healthy.replace('"Win32_UI_Controls"', '"Win32_Networking_WinSock"'),
                    healthy.replace('garde={', 'validation={package="garde",'),
                    healthy.replace('windows-sys={', 'os={package="windows-sys",'),
                    healthy.replace("cfg(windows)", "cfg(unix)"),
                    healthy.replace('version="0.0.0"', 'version="0.0.1"')]
        variants.extend(healthy + extra for extra in (
            '\n[features]\nunreviewed=[]\n',
            '\n[dev-dependencies]\nextra="=1.0.0"\n',
            '\n[build-dependencies]\nslint-build="=1.18.1"\n',
            '\n[target.\'cfg(unix)\'.dependencies]\nextra="=1.0.0"\n'))
        variants.append(healthy.replace('[dependencies]\n', '[dependencies]\nslint="=1.18.1"\n'))
        for text in variants:
            with self.subTest(text=text):
                path.write_text(text)
                self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI.*reviewed"):
                    VERIFY.admit_product(self.root)
        path.write_text(healthy)
        self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(path)
        self.write_policy()
        VERIFY.admit_product(self.root)

    def slint_fixture(self):
        """Prepare the existing inert schema-3 source/lock fixture without Cargo."""
        ui = self.root / "crates/nevrotick-ui/Cargo.toml"
        ui.write_text(ui.read_text().replace("[dependencies]\n", '[dependencies]\n'
            'serde={version="=1.0.228",default-features=false,features=["std"]}\n'
            'serde_json={version="=1.0.157",default-features=false,features=["std"]}\n').replace("[target.'cfg(windows)'.dependencies]\n", "[target.'cfg(windows)'.dependencies]\n"
            'slint={version="=1.18.1",default-features=false,features=["std","backend-winit","renderer-software","accessibility","compat-1-18","unstable-winit-030"]}\n'
            'windows={version="=0.62.2",default-features=false,features=["ApplicationModel","Data_Xml_Dom","Foundation","UI_Notifications","Win32_System_Com","Win32_System_WinRT"]}\n').replace(
                '"Win32_UI_WindowsAndMessaging","Win32_UI_Controls"]',
                '"Win32_UI_WindowsAndMessaging","Win32_UI_Controls","Win32_UI_Shell"]') +
            '\n[target.\'cfg(not(windows))\'.dependencies]\nslint={version="=1.18.1",default-features=false,features=["std","renderer-software","compat-1-18"]}\n' +
            'i-slint-core={version="=1.18.1",default-features=false,features=["image-decoders","svg"]}\n' +
            '\n[build-dependencies]\nslint-build={version="=1.18.1",default-features=false,features=["compat-1-18"]}\n')
        build = ui.parent / "build.rs"
        build.write_text('// Inert admission control; never compiled.\nfn main() {}\n')
        self.policy["schema_version"] = 3
        self.policy["cooldown_admission"] = VERIFY.SLINT.COOLDOWN.baseline_admission()
        self.policy["first_party_build_scripts"] = {"crates/nevrotick-ui/build.rs": VERIFY.sha256(build)}
        macro_names = {"garde_derive", "rustversion", "tokio-macros"}
        for record in self.policy["packages"]:
            record.update(proc_macro=record["name"] in macro_names, links=None)
        for name in ("slint", "slint-build"):
            record = {"name": name, "version": "1.18.1", "checksum": digest((name + "@1.18.1").encode()),
                      "license": "GPL-3.0-only", "selected_license": "GPL-3.0-only", "build_script": False,
                      "proc_macro": False, "links": None, "files_sha256": "f" * 64, "upstream_revision": None}
            self.policy["packages"].append(record)
            with (self.root / "Cargo.lock").open("a") as stream:
                stream.write('[[package]]\nname="' + name + '"\nversion="1.18.1"\n'
                             'source="registry+https://github.com/rust-lang/crates.io-index"\nchecksum="' + record["checksum"] + '"\n')
        self.policy["packages"].sort(key=lambda record: record["name"] + "@" + record["version"])
        for target, old in list(self.policy["rows"].items()):
            features = {key: {"host" if key.split("@")[0] in macro_names else "target": [values]}
                        for key, values in old["features"].items()}
            runtime = (["accessibility", "backend-winit", "compat-1-18", "renderer-software", "std", "unstable-winit-030"]
                       if target == "x86_64-pc-windows-msvc" else ["compat-1-18", "renderer-software", "std"])
            features.update({"slint@1.18.1": {"target": [runtime]},
                             "slint-build@1.18.1": {"host": [["compat-1-18"]]}})
            local_closures = {"nevrotick-ui": {"nevrotick-ui"}, "ntp-wire": {"ntp-wire"},
                              "time-domain": {"time-domain"}, "time-core": {"time-core", "time-domain"},
                              "ntp-exchange": {"ntp-exchange", "ntp-wire", "time-domain", "time-core"},
                              "nevrotick-engine": {"nevrotick-engine", "ntp-wire", "time-domain"},
                              "windows-platform": {"windows-platform"}}
            self.policy["rows"][target] = {
                "features": features,
                "local_features": {name + "@0.0.0": {"target": [[]]} for name in EXPECTED_PACKAGES},
                "metadata_features": {key: sorted({value for sets in roles.values() for values in sets for value in values})
                                      for key, roles in features.items()},
                "allowed_build_scripts": sorted(old["allowed_build_scripts"] + ["nevrotick-ui@0.0.0"]),
                "allowed_proc_macros": sorted(key for key in features if key.split("@")[0] in macro_names),
                "duplicate_exceptions": [],
                "package_scopes": {name: {"features": {key: roles for key, roles in features.items()
                                                       if name == "nevrotick-ui" or not key.startswith("slint")},
                                           "local_features": {member + "@0.0.0": {"target": [[]]} for member in local}}
                                   for name, local in local_closures.items()},
            }
        self.policy["lockfile_sha256"] = VERIFY.sha256(self.root / "Cargo.lock")
        self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(ui)
        # An unrelated platform package makes Cargo qualify this exact engine
        # edge. The pure engine's selected version remains 0.4.3.
        self.policy["metadata_only_packages"].insert(0, {
            "name": "getrandom", "version": "0.3.4", "checksum": "a" * 64,
            "license": "MIT", "files_sha256": "b" * 64, "role": "metadata-only"})
        lock = self.root / "Cargo.lock"
        unqualified = 'dependencies=["garde","getrandom","ntp-wire","time-domain","tokio"]'
        self.assertIn(unqualified, lock.read_text())
        lock.write_text(lock.read_text().replace(unqualified,
                                               'dependencies=["garde","getrandom 0.4.3","ntp-wire","time-domain","tokio"]') +
                        '\n[[package]]\nname="getrandom"\nversion="0.3.4"\n'
                        'source="registry+https://github.com/rust-lang/crates.io-index"\nchecksum="' + 'a' * 64 + '"\n')
        self.policy["lockfile_sha256"] = VERIFY.sha256(lock)
        self.write_policy()
        return ui, build

    def test_schema3_admits_only_pinned_ui_build_and_exact_slint_profile(self):
        """Reach real product admission with inert source/lock controls, never Cargo."""
        ui, build = self.slint_fixture()
        with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)):
            _, inputs = VERIFY.admit_product(self.root)
            self.assertIn("crates/nevrotick-ui/build.rs", inputs)
            for checker in VERIFY.UI_NATIVE_INPUT_CHECKER_FILES:
                self.assertIn(checker, inputs)
                path = self.root / checker
                original = path.read_bytes()
                path.unlink()
                with self.subTest(missing_checker=checker), patch.object(VERIFY.ENV, "run") as run:
                    with self.assertRaises(VERIFY.ENV.Incomplete):
                        VERIFY.admit_product(self.root)
                    run.assert_not_called()
                path.write_bytes(original)
            VERIFY.admit_product(self.root)
            build.write_text('// Modified after admission.\nfn main() {}\n')
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI build script"):
                VERIFY.admit_product(self.root)
            build.write_text('// Inert admission control; never compiled.\nfn main() {}\n')
            pure_build = self.root / "crates/time-core/build.rs"
            pure_build.write_text('fn main() {}\n')
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unadmitted first-party build"):
                VERIFY.admit_product(self.root)
            pure_build.unlink()
        healthy = ui.read_text()
        for changed in (healthy.replace('features=["compat-1-18"]', 'features=["compat-1-18","renderer-software"]'),
                        healthy.replace('version="=1.18.1"', 'version="=1.18.2"'),
                        healthy.replace('default-features=false', 'default-features=true'),
                        healthy.replace('features=["std","renderer-software","compat-1-18"]',
                                        'features=["std","backend-winit","renderer-software","compat-1-18"]')):
            ui.write_text(changed)
            self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(ui)
            self.write_policy()
            with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)):
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI.*reviewed"):
                    VERIFY.admit_product(self.root)
        # Challenge the receiving Windows Slint declaration alone; unrelated
        # Garde/build/native defaults are deliberately left valid.
        winit_slint = ('slint={version="=1.18.1",default-features=false,features=['
                       '"std","backend-winit","renderer-software","accessibility",'
                       '"compat-1-18","unstable-winit-030"]}')
        self.assertIn(winit_slint, healthy)
        winit_alternatives = (
            winit_slint.replace('default-features=false', 'default-features=true'),
            winit_slint.replace('default-features=false', 'default-features=0'),
            winit_slint.replace('default-features=false,', ''),
            winit_slint.replace(',"unstable-winit-030"', ''),
            winit_slint.replace('"unstable-winit-030"]', '"unstable-winit-030","unstable-winit-030"]'),
            winit_slint.replace('"unstable-winit-030"]', '"unstable-winit-030","system-testing"]'),
            winit_slint[:-1] + ',optional=true}',
            'renamed_' + winit_slint[:-1] + ',package="slint"}',
        )
        changed_winit = [healthy.replace(winit_slint, alternative) for alternative in winit_alternatives]
        changed_winit += [
            healthy.replace(winit_slint + '\n', '').replace('[dependencies]\n', '[dependencies]\n' + winit_slint + '\n', 1),
            healthy.replace('features=["std","renderer-software","compat-1-18"]',
                            'features=["std","renderer-software","compat-1-18","unstable-winit-030"]'),
            healthy + '\n[target.\'cfg(unix)\'.dependencies]\n' + winit_slint + '\n',
        ]
        for changed in changed_winit:
            with self.subTest(winit_manifest=changed), patch.object(VERIFY.ENV, "run") as run:
                self.assertNotEqual(changed, healthy)
                ui.write_text(changed)
                self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(ui)
                self.write_policy()
                with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)):
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI.*reviewed"):
                        VERIFY.admit_product(self.root)
                run.assert_not_called()
        ui.write_text(healthy)
        self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(ui)
        self.write_policy()
        with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)):
            VERIFY.admit_product(self.root)
        # This is an inert strict-manifest control, not observed Cargo resolution.
        native = ('windows={version="=0.62.2",default-features=false,features=['
                  '"ApplicationModel","Data_Xml_Dom","Foundation","UI_Notifications",'
                  '"Win32_System_Com","Win32_System_WinRT"]}')
        self.assertIn(native, healthy)
        native_alternatives = (
            native.replace('version="=0.62.2"', 'version="=0.63.0"'),
            native.replace('default-features=false', 'default-features=true'),
            native.replace('default-features=false', 'default-features=0'),
            native.replace('features=[', 'features=["Networking",'),
            native.replace(',"Win32_System_WinRT"', ''),
            native.replace('features=["ApplicationModel"', 'features=["ApplicationModel","ApplicationModel"'),
            native.replace('features=["ApplicationModel","Data_Xml_Dom","Foundation","UI_Notifications","Win32_System_Com","Win32_System_WinRT"]', 'features=false'),
            native[:-1] + ',optional=true}',
            'renamed_' + native[:-1] + ',package="windows"}',
            '',
        )
        changed_native = [healthy.replace(native, item) for item in native_alternatives]
        changed_native += [
            healthy.replace(',"Win32_UI_Shell"', ''),
            healthy.replace(native + '\n', '').replace('[dependencies]\n', '[dependencies]\n' + native + '\n', 1),
            healthy.replace(native + '\n', '').replace("[target.'cfg(not(windows))'.dependencies]\n",
                "[target.'cfg(not(windows))'.dependencies]\n" + native + '\n'),
            healthy + '\n[target.\'cfg(unix)\'.dependencies]\n' + native + '\n',
        ]
        for changed in changed_native:
            with self.subTest(native_manifest=changed), patch.object(VERIFY.ENV, "run") as run:
                self.assertNotEqual(changed, healthy)
                ui.write_text(changed)
                self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(ui)
                self.write_policy()
                with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)):
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI.*reviewed"):
                        VERIFY.admit_product(self.root)
                run.assert_not_called()
        ui.write_text(healthy)
        self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(ui)
        core = self.root / "crates/time-core/Cargo.toml"
        core_healthy = core.read_text()
        core.write_text(core_healthy + '\n[target.\'cfg(windows)\'.dependencies]\n' + native + '\n')
        self.policy["manifests_sha256"]["crates/time-core/Cargo.toml"] = VERIFY.sha256(core)
        self.write_policy()
        with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)), \
                patch.object(VERIFY.ENV, "run") as run:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "time-core member requires"):
                VERIFY.admit_product(self.root)
            run.assert_not_called()
        core.write_text(core_healthy)
        self.policy["manifests_sha256"]["crates/time-core/Cargo.toml"] = VERIFY.sha256(core)
        self.write_policy()
        for name, version in (("serde", "1.0.228"), ("serde_json", "1.0.157")):
            exact = f'{name}={{version="={version}",default-features=false,features=["std"]}}'
            alternatives = (
                exact.replace('default-features=false', 'default-features=true'),
                exact.replace('default-features=false', 'default-features=0'),
                exact.replace('features=["std"]', 'features=[]'),
                exact.replace('features=["std"]', 'features=["std","derive"]'),
                exact.replace('features=["std"]', 'features=["std","raw_value"]'),
                exact.replace('features=["std"]', 'features=["std","unbounded_depth"]'),
                exact.replace('features=["std"]', 'features=["std","preserve_order"]'),
                exact.replace('features=["std"]', 'features=["std","arbitrary_precision"]'),
                exact.replace(f'version="={version}"', 'version="=1.0.1"'),
                exact[:-1] + ',optional=true}',
                'renamed_' + exact[:-1] + f',package="{name}"}}',
                '',
            )
            for alternative in alternatives:
                with self.subTest(serde_dependency=name, alternative=alternative):
                    changed = healthy.replace(exact, alternative)
                    self.assertNotEqual(changed, healthy)
                    ui.write_text(changed)
                    self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(ui)
                    self.write_policy()
                    with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)):
                        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI.*reviewed"):
                            VERIFY.admit_product(self.root)
        ui.write_text(healthy)
        self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(ui)
        self.write_policy()
        with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)):
            VERIFY.admit_product(self.root)

    def native_fixture(self):
        """Add only the independently specified native member and Windows Engine edge."""
        self.slint_fixture()
        directory = self.root / "crates/windows-platform-native"
        (directory / "src").mkdir(parents=True)
        native = directory / "Cargo.toml"
        native.write_text('[package]\nname="windows-platform-native"\nversion="0.0.0"\nlicense.workspace=true\n[lints]\nworkspace=true\n')
        (directory / "src/lib.rs").write_text('//! Inert native admission fixture; never compiled.\n')
        workspace = self.root / "Cargo.toml"
        self.assertIn(EXPECTED_MEMBERS, workspace.read_text())
        workspace.write_text(workspace.read_text().replace(EXPECTED_MEMBERS,
            EXPECTED_MEMBERS[:-1] + ', "crates/windows-platform-native"]'))
        engine = self.root / "crates/nevrotick-engine/Cargo.toml"
        engine.write_text(engine.read_text() + '\n[target.\'cfg(windows)\'.dependencies]\n'
            'windows-platform-native={version="=0.0.0",path="../windows-platform-native"}\n')
        lock = self.root / "Cargo.lock"
        before = 'dependencies=["garde","getrandom 0.4.3","ntp-wire","time-domain","tokio"]'
        self.assertEqual(lock.read_text().count(before), 1)
        lock.write_text(lock.read_text().replace(before, before[:-1] + ',"windows-platform-native"]') +
            '\n[[package]]\nname="windows-platform-native"\nversion="0.0.0"\n')
        for target, row in self.policy["rows"].items():
            key = "windows-platform-native@0.0.0"
            row["local_features"][key] = {"target": [[]]}
            row["package_scopes"]["windows-platform-native"] = {"features": {}, "local_features": {key: {"target": [[]]}}}
            if target == "x86_64-pc-windows-msvc":
                row["package_scopes"]["nevrotick-engine"]["local_features"][key] = {"target": [[]]}
        self.policy["lockfile_sha256"] = VERIFY.sha256(lock)
        for path in (workspace, engine, native):
            self.policy["manifests_sha256"][str(path.relative_to(self.root))] = VERIFY.sha256(path)
        self.write_policy()
        return native, engine

    def test_native_manifest_and_windows_only_edge_reject_effects_despite_refreshed_pins(self):
        native, engine = self.native_fixture()

        def admit(path, text):
            path.write_text(text)
            self.policy["manifests_sha256"][str(path.relative_to(self.root))] = VERIFY.sha256(path)
            self.write_policy()
            with patch.object(VERIFY.SLINT, "REVIEWED_POLICY_SHA256", VERIFY.SLINT.canonical_policy_sha256(self.policy)):
                return VERIFY.admit_product(self.root)

        healthy_native, healthy_engine = native.read_text(), engine.read_text()
        admit(native, healthy_native)
        for suffix in ('\n[dependencies]\nextra="=1.0.0"\n', '\n[dev-dependencies]\nextra="=1.0.0"\n',
                       '\n[build-dependencies]\nextra="=1.0.0"\n', '\n[features]\nextra=[]\n',
                       '\n[lib]\nproc-macro=true\n', '\n[target.\'cfg(windows)\'.dependencies]\nextra="=1.0.0"\n'):
            with self.subTest(native=suffix), self.assertRaises(VERIFY.ENV.Incomplete):
                admit(native, healthy_native + suffix)
        admit(native, healthy_native)
        build = native.parent / "build.rs"
        build.write_text('fn main() {}\n')
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "first-party build"):
            admit(native, healthy_native)
        build.unlink()
        edge = 'windows-platform-native={version="=0.0.0",path="../windows-platform-native"}'
        variants = [healthy_engine.replace(edge, replacement) for replacement in (
            '', edge.replace('=0.0.0', '=0.0.1'), edge.replace('../windows-platform-native', '../foreign'),
            edge[:-1] + ',optional=true}', edge[:-1] + ',default-features=false}', edge[:-1] + ',features=["extra"]}',
            'renamed_' + edge[:-1] + ',package="windows-platform-native"}')]
        variants += [healthy_engine.replace("cfg(windows)", "cfg(unix)"),
                     healthy_engine.replace(edge + '\n', '').replace('[dependencies]\n', '[dependencies]\n' + edge + '\n')]
        for changed in variants:
            with self.subTest(engine=changed), self.assertRaises(VERIFY.ENV.Incomplete):
                admit(engine, changed)
        admit(engine, healthy_engine)
        workspace = self.root / "Cargo.toml"
        healthy_workspace = workspace.read_text()
        self.assertIn(', "crates/windows-platform-native"', healthy_workspace)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "workspace members"):
            admit(workspace, healthy_workspace.replace(', "crates/windows-platform-native"', ''))
        admit(workspace, healthy_workspace)

    def test_prior_five_members_cannot_hide_engine(self):
        path = self.root / "Cargo.toml"
        path.write_text(path.read_text().replace(', "crates/nevrotick-engine"', ''))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "reviewed.*workspace members"):
            VERIFY.admit_product(self.root)

    def test_platform_admission_rejects_new_authority_and_missing_validation(self):
        """The pure shared owner cannot acquire runtime/FFI edges by manifest drift."""
        path = self.root / "crates/windows-platform/Cargo.toml"
        healthy = path.read_text()
        validation = 'garde={version="=0.23.0",default-features=false,features=["derive"]}\n'
        VERIFY.admit_product(self.root)
        alternatives = (
            healthy.replace(validation, ""),
            healthy.replace("default-features=false", "default-features=true"),
            healthy + 'tokio={version="=1.54.1",default-features=false,features=["rt"]}\n',
            healthy + '[target.\'cfg(windows)\'.dependencies]\nwindows-sys="=0.61.2"\n',
            healthy + '[features]\nservice=[]\n',
        )
        for candidate in alternatives:
            with self.subTest(candidate=candidate):
                path.write_text(candidate)
                self.policy["manifests_sha256"][str(path.relative_to(self.root))] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "windows-platform member"):
                    VERIFY.admit_product(self.root)
        path.write_text(healthy)
        self.policy["manifests_sha256"][str(path.relative_to(self.root))] = VERIFY.sha256(path)
        self.write_policy()
        VERIFY.admit_product(self.root)

    def test_engine_garde_edge_is_exact_and_mandatory_with_healthy_control(self):
        """Independent direct-edge contract; no product or macro code is executed."""
        path = self.root / "crates/nevrotick-engine/Cargo.toml"
        healthy = path.read_text()
        declaration = 'garde={version="=0.23.0",default-features=false,features=["derive"]}\n'
        self.assertIn(declaration, healthy)
        VERIFY.admit_product(self.root)
        for replacement in ("", declaration.replace("=0.23.0", "=0.23.1"),
                            declaration.replace("default-features=false", "default-features=true"),
                            declaration.replace("default-features=false", "default-features=0"),
                            declaration.replace('features=["derive"]', 'features=[]'),
                            declaration.replace('features=["derive"]', 'features=["derive","serde"]'),
                            declaration.replace('garde={', 'validation={package="garde",')):
            with self.subTest(replacement=replacement):
                path.write_text(healthy.replace(declaration, replacement))
                self.policy["manifests_sha256"]["crates/nevrotick-engine/Cargo.toml"] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "engine requires"):
                    VERIFY.admit_product(self.root)
        path.write_text(healthy)
        self.policy["manifests_sha256"]["crates/nevrotick-engine/Cargo.toml"] = VERIFY.sha256(path)
        self.write_policy()
        VERIFY.admit_product(self.root)

    def test_engine_manifest_effects_are_exact_even_with_refreshed_hash(self) -> None:
        path: Path = self.root / "crates/nevrotick-engine/Cargo.toml"
        healthy: str = path.read_text()
        variants: list[tuple[str, str]] = [
            (healthy.replace('version="=1.54.1"', 'version="=1.54.2"'), "engine requires"),
            (healthy.replace('features=["rt","net","time","sync","macros"]',
                             'features=["full"]'), "engine requires"),
            (healthy.replace('default-features=false', 'default-features=true'), "engine requires"),
            (healthy.replace('default-features=false', 'default-features=0'), "engine requires"),
            (healthy.replace('ntp-wire={version="=0.0.0",path="../ntp-wire"}',
                             'ntp-wire={path="../ntp-wire"}'), "engine requires"),
            (healthy.replace('name="nevrotick-observe"', 'name="other"'),
             "Windows release role declared entry or required features differ"),
            (healthy.replace('path="src/bin/nevrotick-observe.rs"', 'path="src/lib.rs"'),
             "Windows release role declared entry or required features differ"),
        ]
        variants.extend((healthy + extra, "engine requires") for extra in (
            '\n[dev-dependencies]\nextra="=1.0.0"\n', '\n[features]\nextra=[]\n',
            '\n[build-dependencies]\nextra="=1.0.0"\n',
            '\n[target.\'cfg(windows)\'.dependencies]\nextra="=1.0.0"\n'))
        variants.append((healthy.replace('[dependencies]\n',
                                         '[dependencies]\ntokio-macros="=2.7.1"\n'), "engine requires"))
        text: str
        diagnostic: str
        for text, diagnostic in variants:
            with self.subTest(text=text):
                self.assertNotEqual(text, healthy)
                path.write_text(text)
                self.policy["manifests_sha256"]["crates/nevrotick-engine/Cargo.toml"] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, diagnostic):
                    VERIFY.admit_product(self.root)
        path.write_text(healthy)
        self.policy["manifests_sha256"]["crates/nevrotick-engine/Cargo.toml"] = VERIFY.sha256(path)
        self.write_policy()
        VERIFY.admit_product(self.root)

    def test_engine_time_domain_edge_has_exact_normal_role_and_locked_identity(self):
        path = self.root / "crates/nevrotick-engine/Cargo.toml"
        healthy = path.read_text()
        edge = 'time-domain={version="=0.0.0",path="../time-domain"}\n'
        self.assertIn(edge, healthy)
        variants = (
            healthy.replace(edge, ""),
            healthy.replace(edge, 'time-domain={path="../time-domain"}\n'),
            healthy.replace(edge, 'time-domain={version="=0.0.1",path="../time-domain"}\n'),
            healthy.replace(edge, 'time-domain={version="=0.0.0",path="../time-core"}\n'),
            healthy.replace(edge, 'domain={package="time-domain",version="=0.0.0",path="../time-domain"}\n'),
            healthy.replace(edge, "") + '\n[dev-dependencies]\n' + edge,
        )
        for text in variants:
            path.write_text(text)
            self.policy["manifests_sha256"]["crates/nevrotick-engine/Cargo.toml"] = VERIFY.sha256(path)
            self.write_policy()
            with self.subTest(manifest=text), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "engine requires"):
                VERIFY.admit_product(self.root)
        path.write_text(healthy)
        self.policy["manifests_sha256"]["crates/nevrotick-engine/Cargo.toml"] = VERIFY.sha256(path)
        lock = self.root / "Cargo.lock"
        raw = lock.read_text()
        lock.write_text(raw.replace(ENGINE_LOCK, ENGINE_LOCK.replace(',"time-domain"', '')))
        self.policy["lockfile_sha256"] = VERIFY.sha256(lock)
        self.write_policy()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
            VERIFY.admit_product(self.root)
        lock.write_text(raw)
        self.policy["lockfile_sha256"] = VERIFY.sha256(lock)
        self.write_policy()
        VERIFY.admit_product(self.root)

    def test_ui_cannot_acquire_engine_runtime_even_with_updated_manifest_admission(self):
        path = self.root / "crates/nevrotick-ui/Cargo.toml"
        healthy = path.read_text()
        for declaration in ('tokio={version="=1.54.1"}',
                            'clock-runtime={package="tokio",version="=1.54.1"}',
                            'nevrotick-engine={version="=0.0.0",path="../nevrotick-engine"}'):
            path.write_text(healthy.replace('[dependencies]\n', '[dependencies]\n' + declaration + '\n'))
            self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(path)
            self.write_policy()
            with self.subTest(declaration=declaration), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "only to the engine"):
                VERIFY.admit_product(self.root)

    def test_ui_cannot_inherit_a_workspace_runtime_alias_after_refreshing_all_pins(self):
        workspace = self.root / "Cargo.toml"
        workspace.write_text(workspace.read_text() + '\n[workspace.dependencies]\n'
                             'clock-runtime={package="tokio",version="=1.54.1",default-features=false,features=["rt","net","time","sync","macros"]}\n')
        member = self.root / "crates/nevrotick-ui/Cargo.toml"
        member.write_text(member.read_text().replace('[dependencies]\n', '[dependencies]\nclock-runtime={workspace=true}\n'))
        lock = self.root / "Cargo.lock"
        lock.write_text(lock.read_text().replace('name="nevrotick-ui"\nversion="0.0.0"',
                                                'name="nevrotick-ui"\nversion="0.0.0"\ndependencies=["tokio"]'))
        self.policy["manifests_sha256"]["Cargo.toml"] = VERIFY.sha256(workspace)
        self.policy["manifests_sha256"]["crates/nevrotick-ui/Cargo.toml"] = VERIFY.sha256(member)
        self.policy["lockfile_sha256"] = VERIFY.sha256(lock)
        self.write_policy()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "only to the engine"):
            VERIFY.admit_product(self.root)

    def test_engine_lock_edges_entrypoint_and_runtime_suite_are_mandatory(self):
        lock = self.root / "Cargo.lock"
        healthy = lock.read_text()
        changed = healthy.replace(ENGINE_LOCK, ENGINE_LOCK.replace('["garde","getrandom","ntp-wire","time-domain","tokio"]', '["tokio"]'))
        self.assertNotEqual(changed, healthy)
        lock.write_text(changed)
        self.policy["lockfile_sha256"] = VERIFY.sha256(lock)
        self.write_policy()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
            VERIFY.admit_product(self.root)
        lock.write_text(healthy)
        self.policy["lockfile_sha256"] = VERIFY.sha256(lock)
        self.write_policy()
        for name in ("src/bin/nevrotick-observe.rs", "tests/runtime_boundary.rs"):
            path = self.root / "crates/nevrotick-engine" / name
            raw = path.read_bytes()
            path.unlink()
            diagnostic: str = (
                "Windows release role source is missing, redirected or unreadable"
                if name == "src/bin/nevrotick-observe.rs" else "entrypoint or runtime-boundary"
            )
            with self.subTest(name=name), self.assertRaisesRegex(VERIFY.ENV.Incomplete, diagnostic):
                VERIFY.admit_product(self.root)
            path.write_bytes(raw)

    def test_metadata_only_cannot_be_promoted_or_changed_with_updated_lock_hash(self):
        original = json.loads(json.dumps(self.policy))
        for change in ("promote", "role", "build", "macro"):
            self.policy = json.loads(json.dumps(original))
            if change == "promote":
                self.policy["packages"].append(self.policy["metadata_only_packages"].pop())
            elif change == "role":
                self.policy["metadata_only_packages"][0]["role"] = "runtime"
            elif change == "build":
                self.policy["metadata_only_packages"][0]["build_script"] = True
            else:
                next(p for p in self.policy["packages"] if p["name"] == "tokio-macros")["version"] = "2.7.2"
            self.write_policy()
            with self.subTest(change=change), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.admit_product(self.root)

    def test_dependency_json_is_bounded_strict_and_has_no_duplicate_fields(self):
        path = self.root / "policy/ui-m0-dependencies.json"
        healthy = path.read_text()
        for payload in ('{"schema_version":2,"schema_version":2}', '{"number":NaN}', '[]', ' ' * (512 * 1024 + 1)):
            path.write_text(payload)
            with self.subTest(prefix=payload[:40]), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.read_dependency_policy(path)
        path.write_text(healthy)
        self.assertEqual(VERIFY.read_dependency_policy(path), self.policy)

    def test_all_pure_role_clippy_configurations_are_frozen_product_inputs(self):
        _, files = VERIFY.admit_product(self.root)
        for package in ("time-domain", "ntp-exchange", "time-core"):
            name = f"crates/{package}/clippy.toml"
            with self.subTest(package=package):
                self.assertIn(name, files)
                self.assertEqual(files[name], digest((self.root / name).read_bytes()))

    def test_alternate_clippy_configuration_is_rejected_before_cargo(self):
        paths = (".clippy.toml", *(f"{directory}/.clippy.toml"
                                  for directory in EXPECTED_PACKAGES.values()))
        for name in paths:
            path = self.root / name
            with self.subTest(configuration=name), patch.object(VERIFY.ENV, "run") as run:
                path.write_text("check-private-items = false\n")
                with self.assertRaises(VERIFY.ENV.Incomplete):
                    VERIFY.admit_product(self.root)
                run.assert_not_called()
            path.unlink()
            VERIFY.admit_product(self.root)

    def test_nested_pure_clippy_configuration_is_rejected_before_cargo(self):
        for package in ("time-domain", "ntp-exchange", "time-core"):
            for filename in ("clippy.toml", ".clippy.toml"):
                path = self.root / f"crates/{package}/src/{filename}"
                with self.subTest(package=package, filename=filename), \
                        patch.object(VERIFY.ENV, "run") as run:
                    path.write_text("check-private-items = false\n")
                    with self.assertRaises(VERIFY.ENV.Incomplete):
                        VERIFY.admit_product(self.root)
                    run.assert_not_called()
                path.unlink()
                VERIFY.admit_product(self.root)

    def test_prior_four_member_graph_cannot_hide_the_kernel(self):
        path = self.root / "Cargo.toml"
        path.write_text(path.read_text().replace(EXPECTED_MEMBERS,
            'members = ["crates/nevrotick-ui", "crates/ntp-wire", "crates/time-domain", "crates/ntp-exchange"]'))
        with patch.object(VERIFY.ENV, "run") as run:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "reviewed.*workspace members"):
                VERIFY.admit_product(self.root)
            run.assert_not_called()

    def test_kernel_manifest_faults_reject_even_with_updated_hash(self):
        path = self.root / "crates/time-core/Cargo.toml"
        healthy = path.read_text()
        changes = [healthy.replace('default-features=false', 'default-features=true'),
                   healthy.replace('features=["derive"]', 'features=["full"]'),
                   healthy + '\n[dev-dependencies]\nextra="=1.0.0"\n',
                   healthy.replace('workspace=true', 'workspace=false')]
        for text in changes:
            path.write_text(text)
            self.policy["manifests_sha256"]["crates/time-core/Cargo.toml"] = VERIFY.sha256(path)
            self.write_policy()
            with self.subTest(text=text), patch.object(VERIFY.ENV, "run") as run:
                with self.assertRaises(VERIFY.ENV.Incomplete): VERIFY.admit_product(self.root)
                run.assert_not_called()

    def test_grouped_core_manifest_refuses_semantic_drift_after_repin(self) -> None:
        path: Path = self.root / "crates/time-core/Cargo.toml"
        healthy: str = path.read_text()
        alternatives: tuple[str, ...] = (
            healthy.replace("autotests=false", "autotests=true"),
            healthy.replace("autotests=false", "autotests=0"),
            healthy.replace("autotests=false", 'autotests="false"'),
            healthy.replace("autotests=false\n", ""),
            healthy.replace("[[test]]", "[test]"),
            healthy.replace('name="integration"', 'name="regression"'),
            healthy.replace('path="tests/integration.rs"', 'path="tests/regression.rs"'),
            healthy.replace('path="tests/integration.rs"', 'path="tests/integration.rs"\nharness=false'),
            healthy + '\n[[test]]\nname="extra"\npath="tests/extra.rs"\n',
        )
        VERIFY.admit_product(self.root)
        for changed in alternatives:
            with self.subTest(manifest=changed):
                self.assertNotEqual(changed, healthy)
                path.write_text(changed)
                self.policy["manifests_sha256"]["crates/time-core/Cargo.toml"] = VERIFY.sha256(path)
                self.write_policy()
                with (patch.object(VERIFY.ENV, "run") as execute,
                      patch.object(VERIFY.CORE_LAYOUT, "require_grouped_layout",
                                   wraps=VERIFY.CORE_LAYOUT.require_grouped_layout) as layout):
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Core test-layout manifest.*unsupported") as failure:
                        VERIFY.admit_product(self.root)
                    self.assertIsInstance(failure.exception.__cause__, VERIFY.CORE_LAYOUT.CoreTestLayoutError)
                    layout.assert_called_once()
                    bindings: dict[str, object] = _fixture_object(layout.call_args.kwargs["identity"])
                    self.assertEqual(bindings["crates/time-core/Cargo.toml"], VERIFY.sha256(path))
                    execute.assert_not_called()
        path.write_text(healthy.replace("[[test]]", "[[tests]]"))
        self.policy["manifests_sha256"]["crates/time-core/Cargo.toml"] = VERIFY.sha256(path)
        self.write_policy()
        with (patch.object(VERIFY.ENV, "run") as execute,
              patch.object(VERIFY.CORE_LAYOUT, "require_grouped_layout") as layout):
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "time-core member requires"):
                VERIFY.admit_product(self.root)
            layout.assert_not_called()
            execute.assert_not_called()
        path.write_text(healthy)
        self.policy["manifests_sha256"]["crates/time-core/Cargo.toml"] = VERIFY.sha256(path)
        self.write_policy()
        VERIFY.admit_product(self.root)

    def test_kernel_local_lock_record_is_required_and_exact(self):
        path = self.root / "Cargo.lock"
        healthy = path.read_text()
        for text in [healthy.replace(CORE_LOCK, ''),
                     healthy.replace(CORE_LOCK, CORE_LOCK.replace('["garde","time-domain"]', '[]'))]:
            path.write_text(text)
            self.policy["lockfile_sha256"] = VERIFY.sha256(path)
            self.write_policy()
            with self.subTest(text=text), patch.object(VERIFY.ENV, "run") as run:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "lock graph"):
                    VERIFY.admit_product(self.root)
                run.assert_not_called()

    def test_prior_three_member_graph_cannot_hide_the_exchange(self):
        path = self.root / "Cargo.toml"
        path.write_text(path.read_text().replace(EXPECTED_MEMBERS,
            'members = ["crates/nevrotick-ui", "crates/ntp-wire", "crates/time-domain"]'))
        lock = self.root / "Cargo.lock"
        lock.write_text(lock.read_text().replace(EXCHANGE_LOCK, ""))
        self.policy["lockfile_sha256"] = VERIFY.sha256(lock)
        self.policy["manifests_sha256"]["Cargo.toml"] = VERIFY.sha256(path)
        del self.policy["manifests_sha256"]["crates/ntp-exchange/Cargo.toml"]
        self.write_policy()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "reviewed.*workspace members"):
            VERIFY.admit_product(self.root)

    def test_missing_manifest_is_incomplete_without_running_a_tool(self):
        (self.root / "Cargo.toml").unlink()
        with patch.object(VERIFY.ENV, "run") as run:
            with self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.admit_product(self.root)
            run.assert_not_called()

    def test_unreviewed_member_cannot_hide_behind_green_ui_tests(self):
        path = self.root / "Cargo.toml"
        path.write_text(path.read_text().replace(
            EXPECTED_MEMBERS, EXPECTED_MEMBERS[:-1] + ', "other"]'))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "reviewed.*workspace members"):
            VERIFY.admit_product(self.root)

    def test_member_must_inherit_policy(self):
        path = self.root / VERIFY.MEMBER / "Cargo.toml"
        path.write_text(path.read_text().replace("workspace=true", "workspace=false"))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "inherited lints"):
            VERIFY.admit_product(self.root)

    def test_modified_lock_is_rejected_before_cargo(self):
        with (self.root / "Cargo.lock").open("a") as stream:
            stream.write("\n# changed candidate\n")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "lockfile differs"):
            VERIFY.admit_product(self.root)

    def test_feature_change_cannot_reuse_an_unchanged_lock_admission(self):
        path = self.root / VERIFY.MEMBER / "Cargo.toml"
        path.write_text(path.read_text() + '\n[features]\nunreviewed = []\n')
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI.*reviewed"):
            VERIFY.admit_product(self.root)

    def test_new_local_package_requires_explicit_admission(self):
        with (self.root / "Cargo.lock").open("a") as stream:
            stream.write('\n[[package]]\nname="unexpected"\nversion="0.1.0"\n')
        self.policy["lockfile_sha256"] = VERIFY.sha256(self.root / "Cargo.lock")
        self.write_policy()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
            VERIFY.admit_product(self.root)

    def test_build_script_and_nested_cargo_config_are_rejected(self):
        member = self.root / VERIFY.MEMBER
        (member / "build.rs").write_text("fn main() {}")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "build script"):
            VERIFY.admit_product(self.root)
        (member / "build.rs").unlink()
        (member / ".cargo").mkdir()
        (member / ".cargo/config.toml").write_text("[build]\n")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "nested manifest or Cargo"):
            VERIFY.admit_product(self.root)

    def test_source_symlink_is_not_followed(self):
        (self.root / VERIFY.MEMBER / "src/alias.rs").symlink_to("lib.rs")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Linked or special"):
            VERIFY.admit_product(self.root)

    def test_protocol_features_and_dependencies_are_not_admitted_even_with_new_hash(self):
        path = self.root / "crates/ntp-wire/Cargo.toml"
        original = path.read_text()
        for extra in ('\n[features]\nunreviewed=[]\n', '\n[dependencies]\nfixture-dependency="=1.0.0"\n',
                      '\n[lib]\nproc-macro=true\n', '\n[target.\'cfg(windows)\'.dependencies]\nother="1"\n'):
            with self.subTest(extra=extra):
                path.write_text(original + extra)
                self.policy["manifests_sha256"]["crates/ntp-wire/Cargo.toml"] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "may not add dependencies"):
                    VERIFY.admit_product(self.root)

    def test_protocol_member_inherits_build_and_source_checks(self):
        protocol = self.root / "crates/ntp-wire"
        for name, content, message in (("build.rs", "fn main() {}", "build script"),
                                       (".cargo/config.toml", "[build]\n", "nested manifest or Cargo")):
            with self.subTest(name=name):
                path = protocol / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content)
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, message):
                    VERIFY.admit_product(self.root)
                path.unlink()
                if name.startswith(".cargo/"):
                    path.parent.rmdir()
        (protocol / "src/alias.rs").symlink_to("lib.rs")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Linked or special"):
            VERIFY.admit_product(self.root)

    def test_protocol_lock_dependencies_are_rejected_even_with_new_lock_hash(self):
        path = self.root / "Cargo.lock"
        path.write_text(path.read_text().replace('name="ntp-wire"\nversion="0.0.0"',
                                                'name="ntp-wire"\nversion="0.0.0"\ndependencies=["fixture-dependency"]'))
        self.policy["lockfile_sha256"] = VERIFY.sha256(path)
        self.write_policy()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
            VERIFY.admit_product(self.root)

    def test_protocol_lint_policy_and_library_presence_are_mandatory(self):
        path = self.root / "crates/ntp-wire/Cargo.toml"
        original = path.read_text()
        path.write_text(original.replace("workspace=true", "workspace=false"))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "inherited lints"):
            VERIFY.admit_product(self.root)
        path.write_text(original)
        (self.root / "crates/ntp-wire/src/lib.rs").unlink()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "required product library"):
            VERIFY.admit_product(self.root)

    def test_domain_dependency_profile_is_exact_even_with_new_manifest_hash(self):
        path = self.root / "crates/time-domain/Cargo.toml"
        original = path.read_text()
        declaration = 'garde={version="=0.23.0",default-features=false,features=["derive"]}'
        variants = [original.replace(declaration, value) for value in (
            'garde="=0.23.0"',
            'garde={version="=0.23.1",default-features=false,features=["derive"]}',
            'garde={version="=0.23.0",features=["derive"]}',
            'garde={version="=0.23.0",default-features=true,features=["derive"]}',
            'garde={version="=0.23.0",default-features=0,features=["derive"]}',
            'garde={version="=0.23.0",default-features=false,features=["full"]}',
            'garde={version="=0.23.0",default-features=false,features=["derive","regex"]}',
            'garde={workspace=true}')]
        variants.extend(original + extra for extra in (
            '\nserde="1"\n', '\nntp-wire={path="../ntp-wire"}\n', '\n[features]\nother=[]\n',
            '\n[dev-dependencies]\nserde="1"\n', '\n[build-dependencies]\nserde="1"\n',
            '\n[target.\'cfg(windows)\'.dependencies]\nserde="1"\n'))
        VERIFY.admit_product(self.root)
        for candidate in variants:
            with self.subTest(candidate=candidate):
                path.write_text(candidate)
                self.policy["manifests_sha256"]["crates/time-domain/Cargo.toml"] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "requires only exact garde"):
                    VERIFY.admit_product(self.root)

    def test_domain_lock_edge_is_exact_even_with_new_lock_hash(self):
        path = self.root / "Cargo.lock"
        original = path.read_text()
        for edge in ('dependencies=[]', 'dependencies=["garde","fixture-dependency"]',
                     'dependencies=["ntp-wire"]'):
            with self.subTest(edge=edge):
                path.write_text(original.replace('dependencies=["garde"]', edge))
                self.policy["lockfile_sha256"] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
                    VERIFY.admit_product(self.root)

    def test_domain_cannot_resolve_a_different_garde_version(self):
        path = self.root / "Cargo.lock"
        path.write_text(path.read_text().replace('name="garde"\nversion="0.23.0"',
                                                'name="garde"\nversion="0.23.1"'))
        self.policy["lockfile_sha256"] = VERIFY.sha256(path)
        next(p for p in self.policy["packages"] if p["name"] == "garde")["version"] = "0.23.1"
        self.write_policy()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
            VERIFY.admit_product(self.root)

    def test_domain_member_inherits_build_source_and_lint_guards(self):
        domain = self.root / "crates/time-domain"
        build = domain / "build.rs"
        build.write_text("fn main() {}")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "build script"):
            VERIFY.admit_product(self.root)
        build.unlink()
        config = domain / ".cargo/config.toml"
        config.parent.mkdir(); config.write_text("[build]\n")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "nested manifest or Cargo"):
            VERIFY.admit_product(self.root)
        config.unlink(); config.parent.rmdir()
        alias = domain / "src/alias.rs"; alias.symlink_to("lib.rs")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Linked or special"):
            VERIFY.admit_product(self.root)
        alias.unlink()
        manifest = domain / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace("workspace=true", "workspace=false"))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "inherited lints"):
            VERIFY.admit_product(self.root)

    def test_exchange_dependency_profile_is_exact_even_with_new_manifest_hash(self):
        path = self.root / "crates/ntp-exchange/Cargo.toml"
        original = path.read_text()
        wire = 'ntp-wire={version="=0.0.0",path="../ntp-wire"}'
        core = 'time-core={version="=0.0.0",path="../time-core"}'
        dev_table = '[dev-dependencies]\n' + core + '\n'
        variants = [original.replace(wire, value) for value in (
            'ntp-wire="=0.0.0"',
            'ntp-wire={version="=0.0.1",path="../ntp-wire"}',
            'ntp-wire={version="=0.0.0",path="../time-domain"}',
            'ntp-wire={version="=0.0.0",path="/outside/ntp-wire"}',
            'ntp-wire={version="=0.0.0",path="../ntp-wire",optional=true}',
            'ntp-wire={version="=0.0.0",path="../ntp-wire",features=["other"]}',
            'ntp-wire={workspace=true}',
            '')]
        variants.extend((original.replace('path="../time-domain"', 'path="../ntp-wire"'),
                         original.replace('name="ntp-exchange"\nversion="0.0.0"',
                                          'name="ntp-exchange"\nversion="0.1.0"'),
                         original.replace(dev_table, ''),
                         original.replace(dev_table, core + '\n'),
                         original.replace('[dev-dependencies]\n', core + '\n[dev-dependencies]\n'),
                         original.replace('[dev-dependencies]', '[build-dependencies]'),
                         original.replace('[dev-dependencies]', "[target.'cfg(windows)'.dev-dependencies]")))
        variants.extend(original.replace(core, value) for value in (
            'time-core="=0.0.0"',
            'time-core={path="../time-core"}',
            'time-core={version="=0.0.1",path="../time-core"}',
            'time-core={version="=0.0.0",path="../time-domain"}',
            'time-core={version="=0.0.0",path="/outside/time-core"}',
            'time-core={version="=0.0.0",path="../time-core",package="time-domain"}',
            'time-core={version="=0.0.0",path="../time-core",optional=true}',
            'time-core={version="=0.0.0",path="../time-core",default-features=false}',
            'time-core={version="=0.0.0",path="../time-core",features=[]}',
            'time-core={workspace=true}',
            ''))
        variants.extend(original + extra for extra in (
            '\ngarde="=0.23.0"\n', '\n[features]\nother=[]\n',
            '\nserde="1"\n', '\n[build-dependencies]\nserde="1"\n',
            '\n[target.\'cfg(windows)\'.dependencies]\nserde="1"\n', '\n[lib]\nproc-macro=true\n'))
        VERIFY.admit_product(self.root)
        for candidate in variants:
            with self.subTest(candidate=candidate):
                path.write_text(candidate)
                self.policy["manifests_sha256"]["crates/ntp-exchange/Cargo.toml"] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "requires only exact local"):
                    VERIFY.admit_product(self.root)

    def test_exchange_lock_edges_are_exact_even_with_new_lock_hash(self):
        path = self.root / "Cargo.lock"
        original = path.read_text()
        for edges in ('', 'dependencies=[]\n', 'dependencies=["ntp-wire"]\n',
                      'dependencies=["time-domain"]\n',
                      'dependencies=["ntp-wire","time-domain"]\n',
                      'dependencies=["ntp-wire","time-core"]\n',
                      'dependencies=["ntp-wire","time-core","time-domain","garde"]\n'):
            with self.subTest(edges=edges):
                path.write_text(original.replace(EXCHANGE_LOCK,
                    '[[package]]\nname="ntp-exchange"\nversion="0.0.0"\n' + edges))
                self.policy["lockfile_sha256"] = VERIFY.sha256(path)
                self.write_policy()
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
                    VERIFY.admit_product(self.root)

    def test_exchange_member_preserves_build_source_lint_and_presence_guards(self):
        member = self.root / "crates/ntp-exchange"
        VERIFY.admit_product(self.root)
        for name, text, message in (("build.rs", "fn main() {}", "build script"),
                                    (".cargo/config.toml", "[build]\n", "nested manifest or Cargo"),
                                    ("nested/Cargo.toml", "[package]\n", "nested manifest or Cargo")):
            with self.subTest(name=name):
                path = member / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, message):
                    VERIFY.admit_product(self.root)
                path.unlink()
                if "/" in name:
                    path.parent.rmdir()
        alias = member / "src/alias.rs"; alias.symlink_to("lib.rs")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Linked or special"):
            VERIFY.admit_product(self.root)
        alias.unlink()
        manifest = member / "Cargo.toml"; original = manifest.read_text()
        manifest.write_text(original.replace("workspace=true", "workspace=false"))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "inherited lints"):
            VERIFY.admit_product(self.root)
        manifest.write_text(original)
        (member / "src/lib.rs").unlink()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "required product library"):
            VERIFY.admit_product(self.root)


class VendorIntegrityTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="product-vendor-control-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.package = self.root / "fixture-1.0.0"
        self.package.mkdir()
        self.payload = self.package / "lib.rs"
        self.payload.write_text("//! Healthy admitted vendor bytes.\n")
        self.files = {"lib.rs": VERIFY.sha256(self.payload)}
        self.archive_hash = "2" * 64
        self.policy = {"packages": [{"name": "fixture", "version": "1.0.0", "checksum": self.archive_hash,
                                    "files_sha256": digest(json.dumps(self.files, sort_keys=True,
                                                                       separators=(",", ":")).encode())}]}
        self.record = self.package / ".cargo-checksum.json"
        self.record.write_text(json.dumps({"package": self.archive_hash, "files": self.files}))

    def test_verified_source_inventory_is_accepted(self):
        self.assertEqual(len(VERIFY.admit_vendor(self.root, self.policy)), 2)

    def test_metadata_only_source_is_required_without_becoming_selected(self):
        metadata = {"name": "wasi", "version": "0.11.1+wasi-snapshot-preview1",
                    "checksum": "3" * 64, "files_sha256": self.policy["packages"][0]["files_sha256"],
                    "role": "metadata-only"}
        self.policy["metadata_only_packages"] = [metadata]
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "missing or unexpected"):
            VERIFY.admit_vendor(self.root, self.policy)
        package = self.root / "wasi-0.11.1+wasi-snapshot-preview1"
        package.mkdir()
        (package / "lib.rs").write_bytes(self.payload.read_bytes())
        (package / ".cargo-checksum.json").write_text(json.dumps({"package": "3" * 64, "files": self.files}))
        self.assertEqual(len(VERIFY.admit_vendor(self.root, self.policy)), 4)
        self.assertEqual(len(self.policy["packages"]), 1)
        self.policy["packages"].append(metadata)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "roles are duplicated"):
            VERIFY.admit_vendor(self.root, self.policy)

    def test_modified_source_is_rejected(self):
        self.payload.write_text("//! Tampered source.\n")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "source bytes"):
            VERIFY.admit_vendor(self.root, self.policy)

    def test_mutating_source_and_its_self_reported_checksum_still_fails(self):
        self.payload.write_text("//! Tampered source.\n")
        self.record.write_text(json.dumps({"package": self.archive_hash,
                                          "files": {"lib.rs": VERIFY.sha256(self.payload)}}))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "reviewed archive extraction"):
            VERIFY.admit_vendor(self.root, self.policy)

    def test_extra_package_and_symlink_are_rejected(self):
        extra = self.root / "unexpected"
        extra.mkdir()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
            VERIFY.admit_vendor(self.root, self.policy)
        extra.rmdir()
        (self.package / "alias").symlink_to("lib.rs")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Linked or special"):
            VERIFY.admit_vendor(self.root, self.policy)


class DependencyPolicyTests(unittest.TestCase):
    def setUp(self):
        self.base = (ROOT / "deny.toml").read_text()
        self.policy = dependency_fixture()

    def test_only_exact_grants_change_and_held_rules_survive(self):
        result = tomllib.loads(VERIFY.product_deny(self.base, self.policy, "x86_64-unknown-linux-gnu"))
        original = tomllib.loads(self.base)
        self.assertEqual(result["bans"]["build"]["allow-build-scripts"],
                         ["getrandom@0.4.3", "libc@0.2.191", "proc-macro2@1.0.107", "quote@1.0.47", "rustversion@1.0.23"])
        self.assertEqual(set(result["licenses"]["allow"]), {"GPL-2.0-only", "MIT", "BSL-1.0", "Unicode-3.0"})
        self.assertEqual(result["licenses"]["exceptions"],
                         [{"crate": "nevrotick-ui@0.0.0", "allow": ["GPL-3.0-only"]}])
        result["licenses"]["allow"] = original["licenses"]["allow"]
        result["licenses"]["exceptions"] = original["licenses"]["exceptions"]
        result["bans"]["build"]["allow-build-scripts"] = original["bans"]["build"]["allow-build-scripts"]
        self.assertEqual(result, original)

    def test_gui_license_exception_is_exact_on_both_targets(self):
        for target in ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"):
            with self.subTest(target=target):
                result = tomllib.loads(VERIFY.product_deny(self.base, self.policy, target))
                self.assertNotIn("GPL-3.0-only", result["licenses"]["allow"])
                self.assertEqual(result["licenses"]["exceptions"],
                                 [{"crate": "nevrotick-ui@0.0.0", "allow": ["GPL-3.0-only"]}])

    def test_gui_exception_does_not_admit_a_broadened_bootstrap(self):
        for replacement in (
            'exceptions = [{crate="nevrotick-ui@0.0.0",allow=["GPL-3.0-only"]}]',
            'exceptions = [{crate="time-core@0.0.0",allow=["GPL-3.0-only"]}]',
            'exceptions = [{crate="nevrotick-ui",allow=["GPL-3.0-only"]}]',
        ):
            with self.subTest(replacement=replacement):
                base = self.base.replace("exceptions = []", replacement)
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpectedly broadened"):
                    VERIFY.product_deny(base, self.policy, "x86_64-unknown-linux-gnu")

    def test_windows_build_allowance_excludes_linux_script_and_keeps_old_three(self):
        result = tomllib.loads(VERIFY.product_deny(self.base, self.policy, "x86_64-pc-windows-msvc"))
        self.assertEqual(result["bans"]["build"]["allow-build-scripts"],
                         ["getrandom@0.4.3", "proc-macro2@1.0.107", "quote@1.0.47", "rustversion@1.0.23"])
        self.policy["rows"]["x86_64-pc-windows-msvc"]["allowed_build_scripts"].insert(1, "libc@0.2.191")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "target package/build-script"):
            VERIFY.product_deny(self.base, self.policy, "x86_64-pc-windows-msvc")

    def test_frozen_metadata_is_compared_before_target_policy_scan(self):
        rows = VERIFY.commands("dependencies")
        self.assertEqual([label for label, _ in rows], [
            "dependency-metadata-x86_64-unknown-linux-gnu", "dependency-x86_64-unknown-linux-gnu",
            "dependency-metadata-x86_64-pc-windows-msvc", "dependency-x86_64-pc-windows-msvc"])
        for label, command in rows:
            self.assertIn("--frozen", command)
            if label.startswith("dependency-metadata-"):
                self.assertIn("--offline", command)
                self.assertIn("metadata", command)

    def test_actual_target_metadata_rejects_feature_source_and_role_drift(self):
        target = "x86_64-unknown-linux-gnu"
        expected = self.policy["rows"][target]["features"]
        packages: list[dict[str, object]] = [{"id": name, "name": name, "version": "0.0.0", "source": None}
                                           for name in EXPECTED_PACKAGES]
        packages += [{"id": identity, "name": identity.split("@")[0], "version": identity.split("@")[1],
                      "source": "registry+https://github.com/rust-lang/crates.io-index"} for identity in expected]
        next(row for row in packages if row["name"] == "time-core").update(closed_core_metadata_fixture())
        healthy: dict[str, object] = {"packages": packages, "resolve": {"nodes": [{"id": p["id"], "features": []} for p in packages]}}
        healthy["workspace_root"] = "/work/fixture"
        healthy["workspace_members"] = [row["id"] for row in packages if row["source"] is None]
        self.assertEqual(VERIFY.validate_dependency_metadata(target, json.dumps(healthy), self.policy)["external_packages"],
                         sorted(expected))
        for variant in ("feature", "source", "extra", "duplicate", "missing", "local"):
            data = json.loads(json.dumps(healthy))
            if variant == "feature":
                next(n for n in data["resolve"]["nodes"] if n["id"] == "tokio@1.54.1")["features"] = ["full"]
            elif variant == "source":
                data["packages"][-1]["source"] = "git+https://example.invalid/unreviewed"
            elif variant == "extra":
                data["packages"].append({"id": "r-efi@6.0.0", "name": "r-efi", "version": "6.0.0", "source": "registry+https://github.com/rust-lang/crates.io-index"})
                data["resolve"]["nodes"].append({"id": "r-efi@6.0.0", "features": []})
            elif variant == "duplicate":
                data["resolve"]["nodes"].append(data["resolve"]["nodes"][-1])
            elif variant == "missing":
                data["packages"].pop()
            else:
                data["packages"][0]["name"] = "unreviewed-owner"
            with self.subTest(variant=variant), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.validate_dependency_metadata(target, json.dumps(data), self.policy)

    def _closed_core_graph(self, target: str) -> dict[str, object]:
        """Build a current synthetic legacy envelope with independently fixed Core fields."""
        row: dict[str, object] = _fixture_object(_fixture_object(self.policy["rows"])[target])
        expected: dict[str, object] = _fixture_object(row["features"])
        packages: list[dict[str, object]] = [
            {"id": name, "name": name, "version": "0.0.0", "source": None} for name in EXPECTED_PACKAGES]
        packages.extend({"id": identity, "name": identity.split("@")[0], "version": identity.split("@")[1],
                         "source": "registry+https://github.com/rust-lang/crates.io-index"} for identity in expected)
        next(item for item in packages if item["name"] == "time-core").update(closed_core_metadata_fixture())
        return {"packages": packages, "workspace_root": "/work/fixture",
                "workspace_members": [item["id"] for item in packages if item["source"] is None],
                "resolve": {"nodes": [{"id": item["id"], "features": []} for item in packages]}}

    def test_legacy_core_metadata_targets_require_the_reached_closed_guard(self) -> None:
        policy: dict[str, object] = _fixture_object(self.policy)
        for target in ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"):
            _assert_core_target_inventory(self, policy, self._closed_core_graph(target), target)

    def test_legacy_core_metadata_cannot_claim_a_coherent_foreign_workspace(self) -> None:
        for target in ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"):
            healthy: dict[str, object] = self._closed_core_graph(target)
            foreign: dict[str, object] = _fixture_object(
                json.loads(json.dumps(healthy).replace("/work/fixture", "/foreign/fixture")))
            with (self.subTest(target=target),
                  patch.object(VERIFY, "require_core_metadata_targets", wraps=VERIFY.require_core_metadata_targets) as guard):
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Core metadata.*foreign package/source provenance"):
                    VERIFY.validate_dependency_metadata(target, json.dumps(foreign), self.policy)
                guard.assert_called_once()
                self.assertEqual(guard.call_args.args[0], foreign)
            VERIFY.validate_dependency_metadata(target, json.dumps(healthy), self.policy)

    def test_core_metadata_guard_closes_raw_package_membership_and_node_identity(self) -> None:
        healthy: dict[str, object] = self._closed_core_graph("x86_64-unknown-linux-gnu")
        changes: tuple[tuple[str, str], ...] = (
            ("missing-core", "exactly one local Core"), ("duplicate-core", "exactly one local Core"),
            ("source", "exactly one local Core"), ("id", "foreign package/source provenance"),
            ("manifest", "foreign package/source provenance"), ("version", "foreign package/source provenance"),
            ("license", "foreign package/source provenance"), ("features", "foreign package/source provenance"),
            ("links", "foreign package/source provenance"), ("missing-source", "foreign package/source provenance"),
            ("missing-links", "foreign package/source provenance"),
            ("missing-member", "unique workspace/node binding"), ("duplicate-member", "unique workspace/node binding"),
            ("missing-node", "feature-free resolved node"), ("duplicate-node", "feature-free resolved node"),
            ("node-feature", "feature-free resolved node"),
        )
        for change, cause in changes:
            changed: dict[str, object] = _copy_fixture(healthy)
            core: dict[str, object] = _local_core_record(changed)
            package_id: object = core["id"]
            nodes: list[object] = _fixture_array(_fixture_object(changed["resolve"])["nodes"])
            if change == "missing-core": _fixture_array(changed["packages"]).remove(core)
            elif change == "duplicate-core": _fixture_array(changed["packages"]).append(_copy_fixture(core))
            elif change == "source": core["source"] = "git+https://example.invalid/core"
            elif change == "id": core["id"] = "path+file:///foreign/core#0.0.0"
            elif change == "manifest": core["manifest_path"] = "/foreign/Cargo.toml"
            elif change == "version": core["version"] = "0.0.1"
            elif change == "license": core["license"] = "GPL-3.0-only"
            elif change == "features": core["features"] = {"hidden": []}
            elif change == "links": core["links"] = "foreign-native"
            elif change == "missing-source": core.pop("source")
            elif change == "missing-links": core.pop("links")
            elif change == "missing-member": _fixture_array(changed["workspace_members"]).remove(package_id)
            elif change == "duplicate-member": _fixture_array(changed["workspace_members"]).append(package_id)
            elif change == "missing-node":
                nodes[:] = [node for node in nodes if _fixture_object(node)["id"] != package_id]
            elif change == "duplicate-node":
                nodes.append(_copy_fixture(next(_fixture_object(node) for node in nodes
                                               if _fixture_object(node)["id"] == package_id)))
            elif change == "node-feature":
                next(_fixture_object(node) for node in nodes
                     if _fixture_object(node)["id"] == package_id)["features"] = ["hidden"]
            else: self.fail("Unhandled independent Core metadata control.")
            with self.subTest(change=change), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Core metadata.*" + cause):
                VERIFY.require_core_metadata_targets(changed)
        homonym: dict[str, object] = _copy_fixture(healthy)
        _fixture_array(homonym["packages"]).append({"name": "time-core", "version": "0.1.9",
            "source": "registry+https://github.com/rust-lang/crates.io-index", "targets": [{"kind": ["lib"]}]})
        VERIFY.require_core_metadata_targets(homonym)
        VERIFY.require_core_metadata_targets(healthy)

    def test_new_build_script_or_version_requires_review(self):
        next(p for p in self.policy["packages"] if p["name"] == "proc-macro2")["version"] = "1.0.108"
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpected packages"):
            VERIFY.product_deny(self.base, self.policy, "x86_64-unknown-linux-gnu")

    def test_new_license_and_broadened_bootstrap_are_rejected(self):
        for grant in ("Apache-2.0", "GPL-3.0-only"):
            self.policy["packages"][0]["selected_license"] = grant
            with self.subTest(grant=grant), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "reviewed policy change"):
                VERIFY.product_deny(self.base, self.policy, "x86_64-unknown-linux-gnu")
        self.policy["packages"][0]["selected_license"] = "MIT"
        for extra in ("MIT", "GPL-3.0-only"):
            base = self.base.replace('allow = ["GPL-2.0-only"]', 'allow = ["GPL-2.0-only", "' + extra + '"]')
            with self.subTest(extra=extra), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unexpectedly broadened"):
                VERIFY.product_deny(base, self.policy, "x86_64-unknown-linux-gnu")


class MsixCalendarSourceControls(unittest.TestCase):
    def setUp(self) -> None:
        scratch: str = self.enterContext(tempfile.TemporaryDirectory())
        self.source: Path = Path(scratch)
        self.pins: dict[str, str] = {}
        selected: set[str] = {*VERIFY.MSIX_CALENDAR_INPUTS, VERIFY.MSIX_CALENDAR_RUST}
        for name in (*VERIFY.WINDOWS_UI_INPUT_FILES, VERIFY.MSIX_CALENDAR_RUST):
            path: Path = self.source / name
            path.parent.mkdir(parents=True, exist_ok=True)
            raw: bytes = (ROOT / name).read_bytes()
            path.write_bytes(raw)
            if name in selected:
                self.pins[name] = digest(raw)

    def generate(self, label: str, command: list[str], *, extra: tuple[str, ...]) -> None:
        """Run the exact generator invocation without entering a cross-build."""
        self.assertEqual(label, "windows-msix-calendar-source")
        self.assertEqual(command, ["python3", "-I", "-B", "tools/leap-data/generate.py", "--check",
                                   "--output", "crates/time-domain/src/leap/generated.rs"])
        self.assertEqual(extra, ("--remount-ro", "/work"))
        result: subprocess.CompletedProcess[str] = subprocess.run(
            [sys.executable, *command[1:]], cwd=self.source, capture_output=True, text=True, timeout=10)
        if result.returncode != 0:
            raise VERIFY.ENV.Incomplete(result.stderr)

    def test_regeneration_checks_the_compiled_module_even_with_a_healthy_tool_copy(self) -> None:
        generated: Path = self.source / "crates/time-domain/src/leap/generated.rs"
        original: bytes = generated.read_bytes()
        tool_copy: Path = self.source / "tools/leap-data/generated-data.rs"
        tool_copy.write_bytes(original)
        expected: dict[str, object] = {"data_revision": 1, "source_sha256": self.pins.copy()}
        self.assertEqual(VERIFY.check_msix_calendar_generation(self.source, self.pins, self.generate), expected)

        changed: bytes = original.replace(b"DATA_REVISION: u64 = 1;", b"DATA_REVISION: u64 = 2;")
        self.assertNotEqual(changed, original)
        generated.write_bytes(changed)
        self.pins[VERIFY.MSIX_CALENDAR_RUST] = digest(changed)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "generated output differs"):
            VERIFY.check_msix_calendar_generation(self.source, self.pins, self.generate)
        self.assertEqual(tool_copy.read_bytes(), original)

        generated.write_bytes(original)
        self.pins[VERIFY.MSIX_CALENDAR_RUST] = digest(original)
        self.assertEqual(VERIFY.check_msix_calendar_generation(self.source, self.pins, self.generate), expected)

    def test_provenance_must_name_the_same_frozen_members(self) -> None:
        path: Path = self.source / "tools/leap-data/provenance.json"
        manifest: dict = json.loads(path.read_bytes())
        manifest["licence"]["path"] = manifest["raw_input"]["path"]
        manifest["licence"]["sha256"] = manifest["raw_input"]["sha256"]
        raw: bytes = json.dumps(manifest).encode("utf-8")
        path.write_bytes(raw)
        self.pins[VERIFY.MSIX_CALENDAR_PROVENANCE] = digest(raw)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "calendar provenance differs"):
            VERIFY.read_msix_calendar_source(self.source, self.pins)

    def test_windows_input_capture_refuses_aliased_and_oversized_calendar_source(self) -> None:
        original: dict[str, str] = VERIFY.windows_ui_source_identity(self.source)
        calendar: Path = self.source / "tools/leap-data/inputs/iana-2026f-leap-seconds.list"
        raw: bytes = calendar.read_bytes()
        calendar.write_bytes(b"x" * (64 * 1024 + 1))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "calendar input is not a bounded regular source"):
            VERIFY.windows_ui_source_identity(self.source)
        calendar.write_bytes(raw)

        relocated: Path = self.source / "relocated"
        calendar.parent.rename(relocated)
        calendar.parent.symlink_to(relocated, target_is_directory=True)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "calendar input is not a bounded regular source"):
            VERIFY.windows_ui_source_identity(self.source)
        calendar.parent.unlink()
        relocated.rename(calendar.parent)
        self.assertEqual(VERIFY.windows_ui_source_identity(self.source), original)


class WindowsMetadataRecoveryTests(unittest.TestCase):
    """Exercise the Windows build caller with real CLI bytes and controlled link tools."""

    def alter_coverage(self, tree: Path, fault: str) -> None:
        """Keep the receipt consistent with a wrong payload, leaving the real CLI report intact."""
        path: Path = tree / "field-coverage.json"
        coverage: dict = json.loads(path.read_bytes())
        pending: dict[str, dict] = {row["key"]: row for row in coverage["pending"]}
        support: dict = pending["project.urls.support"]
        privacy: dict = pending["project.urls.privacy"]
        if fault in ("coverage-source", "coverage-reason"):
            field: str = fault.removeprefix("coverage-")
            self.assertNotEqual(support[field], privacy[field])
            support[field], privacy[field] = privacy[field], support[field]
        elif fault == "coverage-omitted":
            coverage["pending"].remove(support)
        else:
            self.assertEqual(fault, "coverage-native")
            self.assertEqual(coverage["native_readback"], "not-run")
            coverage["native_readback"] = "passed"
        raw: bytes = (json.dumps(coverage, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode()
        path.write_bytes(raw)
        receipt_path: Path = tree / "receipt.json"
        receipt: dict = json.loads(receipt_path.read_bytes())
        entry, = [row for row in receipt["files"] if row["path"] == path.name]
        entry.update({"bytes": len(raw), "sha256": digest(raw)})
        receipt_path.write_bytes((json.dumps(receipt, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode())

    def exercise(self, fault: str) -> None:
        """Observe each handoff after the real product cleanup stack unwinds."""
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root: Path = Path(temporary.name)
        inventory: Path = root / "inventory"
        inventory.touch()
        args: argparse.Namespace = argparse.Namespace(
            lane="windows", scratch_root=root, vendor_dir=root, toolchain_dir=root,
            xwin_inventory=inventory, xwin_config=inventory, output_dir=None)
        names: tuple[str, ...] = (
            "Cargo.toml", "Cargo.lock", "deny.toml", ".config/nextest.toml",
            "crates/nevrotick-ui/Cargo.toml", "crates/nevrotick-engine/Cargo.toml",
            *VERIFY.CHECKER_FILES, *VERIFY.UI_TEXT_CHECKER_FILES, *VERIFY.UI_NATIVE_INPUT_CHECKER_FILES)
        inputs: Path = ROOT
        if fault in ("utf8-source", "utf8-reason", "coverage-source", "coverage-reason"):
            inputs = root / "admitted"
            for name in set((*names, *VERIFY.WINDOWS_PE_INPUT_FILES, *VERIFY.WINDOWS_UI_INPUT_FILES)):
                (inputs / name).parent.mkdir(exist_ok=True, parents=True)
                shutil.copyfile(ROOT / name, inputs / name)
            product: Path = inputs / "metadata/product.toml"
            lines: list[str] = product.read_text(encoding="utf-8").splitlines(keepends=True)
            index, = [i for i, line in enumerate(lines) if line.startswith('"project.urls.support"')]
            field: str = fault.split("-")[1]
            original: str = tomllib.loads(lines[index])["project.urls.support"][field]
            updated: str = "docs/étude.md" if field == "source" else "À vérifier."
            lines[index] = lines[index].replace(f'{field} = "{original}"', f'{field} = "{updated}"')
            self.assertEqual(tomllib.loads(lines[index])["project.urls.support"][field], updated)
            product.write_text("".join(lines), encoding="utf-8")
        authored: dict = tomllib.loads((inputs / "metadata/product.toml").read_text(encoding="utf-8"))
        identity: dict[str, str] = {name: digest((inputs / name).read_bytes()) for name in names}
        healthy: bool = fault in ("healthy", "utf8-source", "utf8-reason")
        links: list[tuple[str, list[str]]] = [
            (label, command) for label, command in VERIFY.commands("windows", schema_version=3)
            if label in ("windows-link", "windows-engine-link")]
        self.assertEqual([label for label, _ in links], ["windows-link", "windows-engine-link"])
        report: dict = {}
        expectation: dict = {}
        generated: dict[str, bytes] = {}
        launches: list[str] = []
        compilers: list[str] = []
        locations: list[Path] = []
        mkdtemp = tempfile.mkdtemp
        real_run = VERIFY.ENV.run

        def private_directory(*args, **kwargs) -> str:
            """Confine this case's retained version directory, including negative controls."""
            if kwargs.get("prefix") == "nevrotick-versioninfo-":
                kwargs["dir"] = root
            return mkdtemp(*args, **kwargs)

        def snapshot(tree: Path) -> dict[str, bytes]:
            return {str(path.relative_to(tree)): path.read_bytes() for path in tree.rglob("*") if path.is_file()}

        def inspect_generation(tree: Path) -> None:
            """Compare the pre-publication expectation to the actual files before any fault."""
            files: dict[str, bytes] = snapshot(tree)
            self.assertEqual(len(files), 14)
            inventory_rows: list[dict] = [
                {"path": name, "bytes": len(data), "sha256": digest(data)}
                for name, data in sorted(files.items()) if name != "receipt.json"]
            self.assertEqual(json.loads(files["receipt.json"])["files"], inventory_rows)
            coverage: dict = json.loads(files["field-coverage.json"])
            support, = [row for row in coverage["pending"] if row["key"] == "project.urls.support"]
            for field in ("source", "reason"):
                self.assertEqual(support[field], authored["fields"]["project.urls.support"][field])
            self.assertEqual(expectation, {
                "pending_count": len(authored["pending"]),
                "field_count": len(authored["fields"]),
                "file_count": len(files),
                "unresolved_field_count": len(coverage["pending"]) + len(coverage["unobserved_derived"]),
                "files_sha256": digest(json.dumps(inventory_rows, sort_keys=True, separators=(",", ":")).encode()),
            })
            if fault.startswith("coverage-"):
                self.alter_coverage(tree, fault)
                files = snapshot(tree)
            generated.update(files)

        pipe_faults: dict[str, tuple[int, str]] = {
            "uncertain-close": (3, "stdout close failed"), "lost-close": (4, "stdout close failed"),
            "zero-read": (0, "stdout read failed"), "uncertain-read": (3, "stdout read failed"),
            "lost-read": (4, "stdout read failed"), "late-close": (0, "wall timeout (10s)"),
            "zero-selector": (0, "stdout selector failed"), "uncertain-selector": (3, "stdout selector failed"),
            "lost-selector": (4, "stdout selector failed"),
        }

        def generate_with_pipe_fault(command: list[str], source: Path, code: int) -> dict[str, object]:
            """Use the real generator, controlling only its success exit and the parent's pipe observation."""
            launch: type[subprocess.Popen[bytes]] = subprocess.Popen
            read: Callable[[int, int], bytes] = os.read
            children: list[subprocess.Popen[bytes]] = []

            def observe_unreaped_exit() -> None:
                """Observe the real exit while leaving the runner responsible for reaping."""
                child: subprocess.Popen[bytes] = children[0]
                cutoff: float = VERIFY.time.monotonic() + 5.0
                while VERIFY.time.monotonic() < cutoff:
                    observed: os.waitid_result | None = os.waitid(
                        os.P_PID, child.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT,
                    )
                    if observed is not None:
                        self.assertEqual((observed.si_code, observed.si_status), (os.CLD_EXITED, code))
                        self.assertIsNone(child.returncode)
                        return
                    VERIFY.time.sleep(0.001)
                self.fail("metadata generator did not terminate before the fault")

            class ReportSelector(selectors.DefaultSelector):
                """Interrupt collection after publication while the child is still unreaped."""

                def select(self, timeout: float | None = None) -> list[tuple[selectors.SelectorKey, int]]:
                    if fault.endswith("-selector"):
                        observe_unreaped_exit()
                        raise OSError("PRIVATE-INVALID-REPORT")
                    return super().select(timeout)

            def read_report(fd: int, size: int) -> bytes:
                """Fail the final read, after the child delivered its entire otherwise valid report."""
                chunk: bytes = read(fd, size)
                if fault.endswith("-read") and children and fd == children[0].stdout.fileno() and not chunk:
                    observe_unreaped_exit()
                    raise OSError("PRIVATE-INVALID-REPORT")
                return chunk

            def start(*args: Any, **options: Any) -> subprocess.Popen[bytes]:
                child: subprocess.Popen[bytes] = launch(*args, **options)
                if child.stdout is None:
                    self.fail("missing metadata pipe")
                children.append(child)
                close: Callable[[], None] = child.stdout.close

                def finish_pipe() -> None:
                    close()
                    if fault == "late-close":
                        clock.monotonic.return_value = VERIFY.time.monotonic() + 11.0
                    elif fault.endswith("-close"):
                        raise OSError("PRIVATE-INVALID-REPORT")

                child.stdout.close = finish_pipe
                return child

            script: str = (
                "import runpy, sys\n"
                "code = int(sys.argv[1])\n"
                "sys.argv = sys.argv[2:]\n"
                "try: runpy.run_path(sys.argv[0], run_name='__main__')\n"
                "except SystemExit as error: raise SystemExit(code if error.code == 0 else error.code)"
            )
            with patch.object(subprocess, "Popen", side_effect=start), patch.object(os, "read", side_effect=read_report), \
                    patch.object(VERIFY.ENV.selectors, "DefaultSelector", ReportSelector), \
                    patch.object(VERIFY.ENV, "time", wraps=VERIFY.time) as clock:
                result: dict[str, object] = real_run([*command[:3], "-c", script, str(code), *command[3:]],
                                                     cwd=source, timeout=10, max_output=1024, stdout_only=True)
            self.assertEqual(len(children), 1)
            self.assertTrue(children[0].stdout.closed)
            self.assertEqual(children[0].returncode, code)
            return result

        def dispatch(invocation: list[str], **options) -> dict:
            """Run the actual metadata entry point, then vary one observed result or effect."""
            label, source = invocation[:2]
            result: dict = {"command": invocation, "exit_code": 0, "failure": None, "output": ""}
            if label == "windows-metadata-expectation" or label.startswith("ui-metadata-"):
                self.assertIs(options["stdout_only"], True)
                self.assertEqual(options["max_output"], 1024)
                command: list[str] = invocation[invocation.index("--") + 1:]
                if label == "windows-metadata-expectation":
                    self.assertEqual((expectation, launches), ({}, []))
                    self.assertEqual(command, ["python3", "-I", "-B", "scripts/windows_versioninfo_expectation.py",
                                               "generation"])
                    self.assertEqual(invocation[2:4], ["--remount-ro", "/work"])
                    result = real_run(command, cwd=Path(source), timeout=10, max_output=1024, stdout_only=True)
                    self.assertEqual((result["exit_code"], result["failure"]), (0, None))
                    self.assertTrue(result["output"].endswith("\n"))
                    expectation.update(json.loads(result["output"]))
                    if fault == "expectation-short":
                        result["output"] = result["output"][:-1]
                    return result
                self.assertTrue(expectation)
                self.assertEqual(command[:4], ["python3", "-I", "-B", "metadata/pipeline/__main__.py"])
                operation: str = command[4]
                self.assertEqual(operation, "generate" if label == "ui-metadata-generate" else "check")
                launches.append(label)
                pos: int = invocation.index("/metadata-output")
                parent: Path = Path(invocation[pos - 1])
                self.assertEqual(invocation[pos - 2], "--bind" if operation == "generate" else "--ro-bind")
                self.assertEqual(command[-2:], ["--output", "/metadata-output/tree"])
                tree: Path = parent / "tree"
                if operation == "generate":
                    locations.append(parent)
                    if fault == "precommit":
                        return {**result, "exit_code": 1}
                else:
                    self.assertEqual(locations, [parent])
                if fault == "reap" and operation == "check":
                    raise subprocess.TimeoutExpired(["PRIVATE-INVALID-REPORT"], 5)
                if operation == "generate" and fault in pipe_faults:
                    result = generate_with_pipe_fault([*command[:-1], str(tree)], Path(source), pipe_faults[fault][0])
                    inspect_generation(tree)
                    return result
                result = real_run([*command[:-1], str(tree)], cwd=Path(source), timeout=10,
                                  max_output=1024, stdout_only=True)
                refused: bool = fault.startswith("coverage-") and operation == "check"
                self.assertEqual((result["exit_code"], result["failure"]), (1 if refused else 0, None))
                if operation == "generate":
                    inspect_generation(tree)
                if fault == "check-timeout" and len(launches) == 2:
                    self.assertEqual(label, "ui-metadata-check")
                    raise subprocess.TimeoutExpired(["PRIVATE-INVALID-REPORT"], 5)
                out: str = result["output"]
                if fault == "crossed-counts" or (fault == operation + "-wrong-count" and len(launches) <= 2):
                    out = out.replace('"file_count": 14', '"file_count": 13')
                if len(launches) == 1:
                    if fault in ("uncertain", "double", "lost", "unexpected", "reap"):
                        return {**result, "exit_code": {"lost": 4, "unexpected": 17}.get(fault, 3),
                                "output": "PRIVATE-INVALID-REPORT"}
                    if fault == "wrong-status":
                        out = out.replace("generated-source", "checked-source")
                    if fault == "wrong-unresolved":
                        wrong: dict = json.loads(out)
                        wrong["unresolved_field_count"] += 1
                        out = json.dumps(wrong, sort_keys=True) + "\n"
                    if fault == "duplicate":
                        out = '{"statu\\u0073": "checked-source", ' + out[1:]
                    if fault == "boolean":
                        out = out.replace('"file_count": 14', '"file_count": true')
                    if fault == "extra":
                        out = out[:-2] + ', "spare": 0}\n'
                if (fault == "check-lost" and len(launches) == 2) or (fault == "double" and operation == "check"):
                    return {**result, "exit_code": 1, "output": "PRIVATE-INVALID-REPORT"}
                if fault == operation + "-short" and len(launches) <= 2:
                    out = out[:-2]
                if fault == "no-newline" and operation == "generate":
                    out = out[:-1]
                return {**result, "output": out}
            if label in ("windows-pe-controls", "ui-versioninfo-controls"):
                result["output"] = "Ran 1 test in 0.001s\n\nOK\n"
            if label.endswith("-versioninfo-expectation"):
                result["output"] = "{}"
                role: str = label.split("-")[0]
                if role == "ui" and fault == "receipt-drift":
                    (locations[0] / "tree/receipt.json").write_bytes(b"changed after check")
                if fault == role + "-drift":
                    (locations[0] / "tree/rc" / (role + ".rc")).write_bytes(b"changed after check")
            if label.endswith("-versioninfo-compile"):
                role = label.split("-")[0]
                compilers.append(role)
                mount: int = invocation.index("/metadata-input/version.rc")
                self.assertEqual(invocation[mount - 2], "--ro-bind")
                self.assertEqual(invocation[-1], "/metadata-input/version.rc")
                mounted: bytes = Path(invocation[mount - 1]).read_bytes()
                self.assertEqual(mounted, generated[f"rc/{role}.rc"])
                binary: str = authored["components"][role]["binary_name"]
                self.assertIn(f'VALUE "OriginalFilename", "{binary}.exe\\0"'.encode(), mounted)
                compiled: Path = Path(invocation[invocation.index("/metadata-build") - 1])
                (compiled / "version.res").write_bytes(b"simulated")
            return result

        def boundary(_tools, _work, source, _vendor, command, *_args, label, **_kwargs) -> list[str]:
            return [label, str(source), "--", *command]

        class ReachedInspection(Exception):
            """Stop after the two observed role effects, before unrelated package checks."""

        def version_readback(_work, _source, role, _expected, _tools, run) -> dict:
            """Record the producer's actual readback dispatch with an inert tool result."""
            if fault == "healthy":
                run(f"{role}-versioninfo-readback", VERIFY._version_read_command(role),
                    extra=("--remount-ro", "/work"))
            return {}

        tool: dict[str, tuple[Path, str]] = {
            mount: (inventory, pin) for mount, (_, pin) in VERIFY.WINDOWS_UI_TOOL_PINS.items()
        }
        with patch.object(VERIFY, "admit_product", return_value=({"schema_version": 3}, identity)), \
                patch.object(VERIFY, "admit_vendor", return_value={}), \
                patch.object(VERIFY, "admit_tools", return_value={}), \
                patch.object(VERIFY, "admit_windows_ui_tools", return_value=tool), \
                patch.object(VERIFY, "prepare_windows_link", return_value=None), \
                patch.object(VERIFY, "windows_tool_mounts", return_value=()), \
                patch.object(VERIFY, "commands", return_value=links), \
                patch.object(VERIFY, "native_input_control_commands", return_value=[]), \
                patch.object(VERIFY, "text_contract_commands", return_value=[]), \
                patch.object(VERIFY, "check_msix_calendar_generation"), patch.object(VERIFY, "boundary_control"), \
                patch.object(VERIFY, "read_windows_versioninfo", side_effect=version_readback), \
                patch.object(VERIFY, "inspect_windows_msix", side_effect=ReachedInspection), \
                patch.object(VERIFY, "sandbox", side_effect=boundary), \
                patch.object(VERIFY.ENV, "run", side_effect=dispatch), \
                patch.object(tempfile, "mkdtemp", side_effect=private_directory), \
                redirect_stdout(io.StringIO()) as stdout, redirect_stderr(io.StringIO()) as stderr:
            with self.assertRaises(ReachedInspection if healthy else VERIFY.ENV.Incomplete) as caught:
                VERIFY.execute(inputs, args, report)
        self.assertEqual(compilers, ["ui", "observe"] if healthy else
                         ["ui"] if fault == "observe-drift" else [])
        diagnostic: str = str(caught.exception) + json.dumps(report) + stdout.getvalue() + stderr.getvalue()
        self.assertNotIn("PRIVATE-INVALID-REPORT", diagnostic)
        self.assertTrue(expectation)
        if fault == "expectation-short":
            self.assertEqual(launches, [])
            self.assertNotIn("recovery_id", report.get("windows_metadata", {}))
            self.assertFalse(list(root.glob("nevrotick-versioninfo-*")))
            return
        self.assertEqual(launches.count("ui-metadata-generate"), 1)
        metadata: dict = report["windows_metadata"]
        if fault == "precommit":
            self.assertEqual(launches, ["ui-metadata-generate"])
            self.assertEqual(metadata["first_check"], "not-run")
            self.assertFalse(locations[0].exists())
        elif healthy or fault.endswith("-drift"):
            self.assertEqual(launches, ["ui-metadata-generate", "ui-metadata-check"])
            self.assertEqual(metadata["publication"], "acknowledged")
            self.assertEqual(metadata["first_check"], "passed")
            self.assertEqual(metadata["readback"], "passed")
            self.assertFalse(locations[0].exists())
            for role in compilers:
                receipt: dict = report[f"{role}_versioninfo"]
                self.assertEqual(receipt["generation_sha256"], digest(generated["receipt.json"]))
                self.assertEqual(receipt["rc_sha256"], digest(generated[f"rc/{role}.rc"]))
                if fault == "healthy":
                    VERIFY.check_version_tool_receipt(report, role)
        else:
            first_failed: bool = fault.startswith("check-")
            expected_lanes: list[str] = ["ui-metadata-generate"]
            if first_failed:
                expected_lanes.append("ui-metadata-check")
            self.assertEqual(launches, [*expected_lanes, "ui-metadata-reconcile"])
            self.assertEqual(metadata["recovery_id"], locations[0].parent.name)
            self.assertEqual(metadata["first_check"], "failed" if first_failed else "not-run")
            checks: list[dict] = [row for row in report["lanes"] if row["lane"] == "ui-metadata-check"]
            self.assertEqual(len(checks), int(first_failed))
            if fault == "check-timeout":
                self.assertIsNone(checks[0]["exit_code"])
                self.assertIsInstance(checks[0]["failure"], str)
                self.assertTrue(checks[0]["failure"].strip())
            if first_failed:
                self.assertEqual(metadata["publication"], "acknowledged")
                self.assertNotIn("PASSED: ui-metadata-check\n", stdout.getvalue())
            else:
                self.assertEqual(metadata["publication"], {
                    "uncertain": "uncertain", "double": "uncertain", "reap": "uncertain",
                    "uncertain-close": "uncertain", "lost-close": "acknowledged-report-lost",
                    "uncertain-read": "uncertain", "lost-read": "acknowledged-report-lost",
                    "uncertain-selector": "uncertain", "lost-selector": "acknowledged-report-lost",
                    "lost": "acknowledged-report-lost"}.get(fault, "unknown"))
                if fault in pipe_faults:
                    generation, = [row for row in report["lanes"] if row["lane"] == "ui-metadata-generate"]
                    self.assertEqual((generation["exit_code"], generation["failure"]), pipe_faults[fault])
                    self.assertNotIn("output", generation)
                self.assertNotIn("PASSED: ui-metadata-generate", stdout.getvalue())
            failed: bool = fault in ("double", "crossed-counts", "reap") or fault.startswith("coverage-")
            self.assertEqual(metadata["readback"], "failed" if failed else "passed")
            self.assertEqual(snapshot(locations[0] / "tree"), generated)
            self.assertEqual(locations[0].parent.stat().st_mode & 0o777, 0o700)
            self.assertNotIn(str(locations[0].parent), diagnostic)

    def test_both_roles_share_one_acknowledged_generation(self) -> None:
        self.exercise("healthy")

    def test_ordinary_protected_json_keeps_its_text_profile(self) -> None:
        spec = importlib.util.spec_from_file_location("coverage_json", ROOT / "scripts/protected_json.py")
        reader = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(reader)
        self.assertEqual(reader.read(b'{"reason":"Pending."}'), {"reason": "Pending."})
        for raw in ('{"reason":"À vérifier."}', '{"source":"docs/étude.md"}', '{"owner":"À vérifier."}',
                    '{"reason":"Pending.","reason":"Pending."}'):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                reader.read(raw.encode())

    def test_review_admitted_utf8_field_reason(self) -> None:
        self.exercise("utf8-reason")

    def test_review_admitted_utf8_field_source(self) -> None:
        self.exercise("utf8-source")

    def test_altered_coverage_with_consistent_receipt_fails_before_first_check(self) -> None:
        for fault in ("coverage-source", "coverage-reason", "coverage-omitted", "coverage-native"):
            with self.subTest(fault=fault):
                self.exercise(fault)

    def test_truncated_expectation_stops_before_publication(self) -> None:
        self.exercise("expectation-short")

    def test_lost_first_check_survives_successful_reconciliation(self) -> None:
        self.exercise("check-timeout")

    def test_review_reconciliation_process_failure_preserves_outcome(self) -> None:
        self.exercise("reap")

    def test_review_secondary_cleanup_and_receipt_failure_preserve_recovery(self) -> None:
        def cleanup_fault(_root, _args, report: dict) -> None:
            report["windows_metadata"] = {"publication": "uncertain", "first_check": "not-run", "readback": "failed",
                                          "recovery_id": "nevrotick-versioninfo-held"}
            raise OSError("PRIVATE-CLEANUP-DETAIL")

        with tempfile.TemporaryDirectory() as directory, patch.object(VERIFY, "execute", cleanup_fault), \
                redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()) as error:
            destination: Path = Path(directory) / "missing" / "private.json"
            self.assertEqual(VERIFY.main(["--lane", "windows", "--vendor-dir", directory,
                                          "--json", str(destination)]), 1)
            diagnostic: str = error.getvalue()
            for text in ("uncertain", "reconciliation failed", "nevrotick-versioninfo-held",
                         "OSError", "External JSON receipt failed"):
                self.assertIn(text, diagnostic)
            self.assertNotIn("PRIVATE-CLEANUP-DETAIL", diagnostic)
            self.assertNotIn(directory, diagnostic)

    def test_build_retains_publication_exit_after_pipe_cleanup_failure(self) -> None:
        """Reconcile the same privately retained tree without compiling or retrying publication."""
        for fault in ("uncertain-close", "lost-close"):
            with self.subTest(fault=fault):
                self.exercise(fault)

    def test_build_reconciles_read_failure_and_late_report_without_compiling(self) -> None:
        """Neither complete JSON nor a passing reconciliation restores eligibility to compile."""
        for fault in ("zero-read", "uncertain-read", "lost-read", "late-close"):
            with self.subTest(fault=fault):
                self.exercise(fault)

    def test_build_retains_confirmed_publication_after_selector_failure(self) -> None:
        """Keep confirmed exit classifications while ruling out compilation after a lost report."""
        for fault in ("zero-selector", "uncertain-selector", "lost-selector"):
            with self.subTest(fault=fault):
                self.exercise(fault)

    def test_publication_or_report_failure_never_reaches_compilation(self) -> None:
        for fault in ("precommit", "uncertain", "lost", "unexpected", "check-lost", "double"):
            with self.subTest(fault=fault):
                self.exercise(fault)

    def test_exit_zero_still_requires_both_exact_metadata_reports(self) -> None:
        for fault in ("generate-short", "check-short", "no-newline", "generate-wrong-count",
                      "check-wrong-count", "crossed-counts", "wrong-status", "wrong-unresolved",
                      "boolean", "extra", "duplicate"):
            with self.subTest(fault=fault):
                self.exercise(fault)

    def test_each_role_uses_its_original_checked_input(self) -> None:
        for role in ("ui", "observe", "receipt"):
            with self.subTest(role=role):
                self.exercise(role + "-drift")


class DirectMsixSourceInspectionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="direct-msix-inspection-control-")
        self.addCleanup(temporary.cleanup)
        self.metadata = Path(temporary.name)
        self.generation = self.metadata / "generation"
        tree = self.generation / "tree"
        (tree / "authoring").mkdir(parents=True)
        self.activation = {
            "role": "ui", "executable": "nevrotick-ui.exe", "application_id": None,
            "runtime_behavior": "packagedClassicApp", "trust_level": "mediumIL",
            "visual_elements": {
                "Square44x44Logo": "Assets/Square44x44Logo.png",
                "Square150x150Logo": "Assets/Square150x150Logo.png",
            },
        }
        authoring = {}
        for name in ("msix-inputs", "service-inputs", "event-inputs"):
            path = f"authoring/{name}.json"
            fields = {"schema_version": 3, "ui_activation": self.activation, "fields": []}
            payload = json.dumps(fields if name == "msix-inputs" else {"source": name}).encode()
            (tree / path).write_bytes(payload)
            authoring[path] = digest(payload)
        receipt = json.dumps({"files": [{"path": path, "sha256": sha}
                                        for path, sha in authoring.items()]}).encode()
        (tree / "receipt.json").write_bytes(receipt)
        self.generation_sha256 = digest(receipt)
        self.report = {
            "schema_version": 1,
            "status": "assembly-inputs-incomplete",
            "distribution_route": "direct-msix",
            "package_identity": None,
            "assembly_ready": False,
            "generation_receipt_sha256": self.generation_sha256,
            "authoring_inputs": authoring,
            "roles": {
                "ui": {"source_state": "fixture", "artifact_status": "not-admitted"},
                "engine": {"source_state": "planned", "artifact_status": "not-admitted"},
                "broker": {"source_state": "planned", "artifact_status": "not-admitted"},
                "helper": {"source_state": "planned", "artifact_status": "not-admitted"},
            },
            "pending": [
                {"path": path, "owner": owner, "required_stage": "release"}
                for path, owner in sorted((
                    ("release.version", "W11-W10/P6"),
                    ("package.identity", "W11-W10/P6"),
                    ("services.identities", "W11-W05"),
                    ("diagnostics.provider", "W11-W08"),
                    ("public.destinations", "W11-W10/P6"),
                    ("release.qualification", "W11-W10/P6"),
                ))
            ],
        }
        self.commands = []

    def inspect(self, output, *, require_base_artwork=False, linked_ui=None):
        if linked_ui is None:
            linked_ui = {
                "generation_sha256": self.generation_sha256,
                "strings": {"OriginalFilename": "nevrotick-ui.exe"},
                "execution_manifest": {"level": "asInvoker", "ui_access": False},
            }

        def run(label, command, *, extra):
            self.commands.append((command, extra))
            return output

        return VERIFY.inspect_windows_msix(self.metadata, self.generation_sha256, run, source=ROOT,
                                          linked_ui=linked_ui, require_base_artwork=require_base_artwork)

    def bind_artwork_rows(self, rows, *, overrides=None, description=""):
        document = json.dumps({
            "schema_version": 3, "fields": rows, "description": description,
            "ui_activation": self.activation if overrides is None else {**self.activation, **overrides},
        }).encode()
        self.bind_authoring_payload(document)

    def bind_authoring_payload(self, document):
        tree = self.generation / "tree"
        path = "authoring/msix-inputs.json"
        (tree / path).write_bytes(document)
        self.report["authoring_inputs"][path] = digest(document)
        receipt = json.dumps({"files": [{"path": name, "sha256": sha}
                                        for name, sha in self.report["authoring_inputs"].items()]}).encode()
        (tree / "receipt.json").write_bytes(receipt)
        self.generation_sha256 = digest(receipt)
        self.report["generation_receipt_sha256"] = self.generation_sha256

    def test_ui_activation_refuses_rehashed_unapproved_declarations(self):
        for overrides in (
            {"role": "observer"},
            {"executable": "subdir/nevrotick-ui.exe"},
            {"trust_level": "appContainer"},
            {"runtime_behavior": "win32App"},
            {"EntryPoint": "Windows.FullTrustApplication"},
        ):
            self.bind_artwork_rows([], overrides=overrides)
            with self.subTest(overrides=overrides), self.assertRaisesRegex(
                    VERIFY.ENV.Incomplete, "checked application profile"):
                self.inspect(json.dumps(self.report))
        self.bind_artwork_rows([])
        self.assertEqual(self.inspect(json.dumps(self.report))["ui_activation"], self.activation)

    def test_ui_activation_preserves_multiline_unicode_authoring_text(self):
        self.bind_artwork_rows([], description="Résumé de l'application.\n\tDeuxième ligne.")
        self.assertEqual(self.inspect(json.dumps(self.report))["ui_activation"], self.activation)

    def test_ui_activation_refuses_duplicate_decoded_keys(self):
        self.bind_artwork_rows([])
        path = self.generation / "tree/authoring/msix-inputs.json"
        valid = path.read_bytes()
        activation = json.dumps(self.activation).encode()
        duplicate = rb'{"trust_lev\u0065l": "mediumIL", ' + activation[1:]
        self.assertEqual(valid.count(activation), 1)
        self.bind_authoring_payload(valid.replace(activation, duplicate))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Invalid Windows MSIX UI activation authoring"):
            self.inspect(json.dumps(self.report))
        self.bind_authoring_payload(valid)
        self.assertEqual(self.inspect(json.dumps(self.report))["ui_activation"], self.activation)

    def test_ui_activation_requires_the_exact_linked_application(self):
        linked = {
            "generation_sha256": self.generation_sha256,
            "strings": {"OriginalFilename": "nevrotick-ui.exe"},
            "execution_manifest": {"level": "asInvoker", "ui_access": False},
        }
        for overrides in (
            {"strings": {"OriginalFilename": "nevrotick-observe.exe"}},
            {"execution_manifest": {"level": "requireAdministrator", "ui_access": False}},
            {"execution_manifest": {"level": "asInvoker", "ui_access": True}},
            {"generation_sha256": "a" * 64},
        ):
            with self.subTest(overrides=overrides), self.assertRaisesRegex(
                    VERIFY.ENV.Incomplete, "linked UI role or generation"):
                self.inspect(json.dumps(self.report), linked_ui={**linked, **overrides})
        self.assertEqual(self.inspect(json.dumps(self.report), linked_ui=linked)["ui_activation"], self.activation)

    def test_selected_artwork_requires_matching_paths_from_the_checked_generation(self):
        rows = [
            {"key": "catalogue.B.6.2.Package/Properties/Logo",
             "value": "Assets/PackageLogo.png", "status": "derived"},
            {"key": "catalogue.B.6.5.uap:VisualElements/@Square44x44Logo",
             "value": "Assets/Square44x44Logo.png", "status": "populated"},
            {"key": "catalogue.B.6.5.uap:VisualElements/@Square150x150Logo",
             "value": "Assets/Square150x150Logo.png", "status": "populated"},
        ]
        self.bind_artwork_rows(rows)
        observed = self.inspect(json.dumps(self.report), require_base_artwork=True)
        self.assertEqual(observed, {**self.report, "ui_activation": self.activation})
        leaf = self.generation / "tree/authoring/msix-inputs.json"
        leaf.write_bytes(b"{}")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differs from the checked generation"):
            self.inspect(json.dumps(self.report), require_base_artwork=True)

        for changed, issue in (
            ([{**rows[0], "value": rows[1]["value"]}, {**rows[1], "value": rows[0]["value"]}, rows[2]],
             "role or package path differs"),
            ([*rows, rows[0]], "role or package path differs"),
            (rows[:-1], "authoring rows are incomplete"),
        ):
            self.bind_artwork_rows(changed)
            with self.subTest(issue=issue), self.assertRaisesRegex(VERIFY.ENV.Incomplete, issue):
                self.inspect(json.dumps(self.report), require_base_artwork=True)

    def test_retains_source_report_from_the_read_only_matching_generation(self):
        self.assertEqual(self.inspect(json.dumps(self.report)), {**self.report, "ui_activation": self.activation})
        self.assertEqual(len(self.commands), 1)
        command, mounts = self.commands[0]
        self.assertEqual(command, ["python3", "-I", "-B", "metadata/pipeline/__main__.py",
                                   "inspect-msix", "--output", "/metadata-output/tree"])
        mount_at = mounts.index("--ro-bind")
        self.assertEqual(tuple(mounts[mount_at:mount_at + 3]),
                         ("--ro-bind", str(self.generation), "/metadata-output"))
        self.assertNotIn("--bind", mounts)

    def test_refuses_wrong_generation_and_invalid_stdout(self):
        wrong_generation = {**self.report, "generation_receipt_sha256": "f" * 64}
        for output in (json.dumps(wrong_generation), "", "not JSON", "[]", "null"):
            with self.subTest(output=output), self.assertRaises(VERIFY.ENV.Incomplete):
                self.inspect(output)

    def test_refuses_forged_release_claims_and_product_roles(self):
        roles = self.report["roles"]
        observer = {"source_state": "experiment", "artifact_status": "not-admitted"}
        admitted_ui = {"source_state": "fixture", "artifact_status": "admitted"}
        cases = (
            {"assembly_ready": True},
            {"assembly_ready": 0},
            {"status": "assembly-inputs-complete"},
            {"distribution_route": "store-msix"},
            {"package_identity": {"name": "Unapproved.Control"}},
            {"roles": {**roles, "ui": admitted_ui}},
            {"roles": {**roles, "engine": observer}},
            {"roles": {"ui": roles["ui"], "observer": observer,
                       "broker": roles["broker"], "helper": roles["helper"]}},
        )
        for changed in cases:
            with self.subTest(changed=changed), self.assertRaises(VERIFY.ENV.Incomplete):
                self.inspect(json.dumps({**self.report, **changed}))

    def test_correct_receipt_hash_does_not_admit_wrong_authoring_or_pending_projection(self):
        authoring = self.report["authoring_inputs"]
        pending = self.report["pending"]
        cases = (
            {"authoring_inputs": {**authoring, "authoring/msix-inputs.json": "f" * 64}},
            {"authoring_inputs": {**authoring, "authoring/service-events.man": "f" * 64}},
            {"pending": pending[:-1]},
            {"pending": [{**pending[0], "owner": "foreign"}, *pending[1:]]},
        )
        for changed in cases:
            with self.subTest(changed=changed), self.assertRaises(VERIFY.ENV.Incomplete):
                self.inspect(json.dumps({**self.report, **changed}))

    def test_export_retains_only_the_bound_private_assembly_inputs(self):
        tree = self.generation / "tree"
        manifest = "authoring/service-events.man"
        (tree / manifest).write_bytes(b"event compiler source")
        (tree / "authoring/private-input.toml").write_bytes(b"do not copy")
        self.report["authoring_inputs"][manifest] = digest((tree / manifest).read_bytes())
        self.bind_artwork_rows([])
        inspected = self.inspect(json.dumps(self.report))
        held = VERIFY.read_msix_authoring_snapshot(tree, inspected)
        expected = {name: (tree / name).read_bytes() for name in (
            "receipt.json", "authoring/msix-inputs.json", "authoring/service-inputs.json",
            "authoring/event-inputs.json", manifest,
        )}
        shutil.rmtree(tree)
        exported = VERIFY.export_msix_authoring(held, self.metadata, inspection=inspected)
        destination = self.metadata / "msix-authoring"
        self.assertEqual(exported["scope"], "private-assembly-source")
        self.assertEqual(exported["export_root"], destination.name)
        self.assertEqual({path.relative_to(destination).as_posix(): path.read_bytes()
                          for path in destination.rglob("*") if path.is_file()}, expected)
        self.assertEqual(exported["files"], {name: {"bytes": len(data), "sha256": digest(data)}
                                             for name, data in expected.items()})
        self.assertEqual(destination.stat().st_mode & 0o777, 0o700)
        self.assertTrue(all((destination / name).stat().st_mode & 0o077 == 0 for name in expected))

    def test_export_snapshot_refuses_changed_or_rebound_checked_inputs(self):
        tree = self.generation / "tree"
        inspected = self.inspect(json.dumps(self.report))
        for name in ("receipt.json", "authoring/event-inputs.json"):
            path = tree / name
            original = path.read_bytes()
            path.write_bytes(b"x" + original[1:])
            with self.subTest(name=name), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "checked generation"):
                VERIFY.read_msix_authoring_snapshot(tree, inspected)
            path.write_bytes(original)
        leaf = tree / "authoring/service-inputs.json"
        alias = self.metadata / "equivalent-bytes.json"
        alias.hardlink_to(leaf)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "checked generation"):
            VERIFY.read_msix_authoring_snapshot(tree, inspected)
        alias.unlink()
        self.assertEqual(set(VERIFY.read_msix_authoring_snapshot(tree, inspected)),
                         {*inspected["authoring_inputs"], "receipt.json"})

    def test_export_refuses_unselected_paths_before_creating_output(self):
        inspected = self.inspect(json.dumps(self.report))
        held = VERIFY.read_msix_authoring_snapshot(self.generation / "tree", inspected)
        for name in ("../outside", "authoring/private-input.json"):
            with self.subTest(name=name), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "export inventory"):
                VERIFY.export_msix_authoring({**held, name: b"outside selection"}, self.metadata,
                                              inspection=inspected)
        self.assertFalse((self.metadata / "msix-authoring").exists())
        self.assertFalse((self.metadata / "outside").exists())

    def test_export_refuses_substitution_and_readback_failure_without_publishing(self):
        inspected = self.inspect(json.dumps(self.report))
        held = VERIFY.read_msix_authoring_snapshot(self.generation / "tree", inspected)
        for name in ("receipt.json", "authoring/event-inputs.json"):
            replacement = {**held, name: b"x" + held[name][1:]}
            with self.subTest(name=name), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "retained.*snapshot"):
                VERIFY.export_msix_authoring(replacement, self.metadata, inspection=inspected)
        readback = VERIFY.read_bound_msix_leaf

        def changed_output(path, sha, **kwargs):
            if path.name == "event-inputs.json":
                path.write_bytes(b"x" + path.read_bytes()[1:])
            return readback(path, sha, **kwargs)

        with patch.object(VERIFY, "read_bound_msix_leaf", side_effect=changed_output):
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "checked generation"):
                VERIFY.export_msix_authoring(held, self.metadata, inspection=inspected)
        self.assertEqual(set(self.metadata.iterdir()), {self.generation})
        VERIFY.export_msix_authoring(held, self.metadata, inspection=inspected)
        destination = self.metadata / "msix-authoring"
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "already exists"):
            VERIFY.export_msix_authoring(held, self.metadata, inspection=inspected)
        self.assertEqual(set(self.metadata.iterdir()), {self.generation, destination})
        self.assertEqual((destination / "receipt.json").read_bytes(), held["receipt.json"])

    def properties_source_generation(self, directory, description):
        source = directory / "checkout"
        for name in ("metadata/product.toml", "Cargo.toml", "crates/nevrotick-ui/Cargo.toml",
                     "crates/nevrotick-engine/Cargo.toml"):
            path = source / name
            path.parent.mkdir(parents=True, exist_ok=True)
            data = (ROOT / name).read_bytes()
            if name == "metadata/product.toml":
                data = data.replace(
                    b'description = "A Windows time synchronization client under development."',
                    ("description = " + json.dumps(description, ensure_ascii=False)).encode(), 1)
            path.write_bytes(data)
        generation = directory / "checked-generation"
        command = [sys.executable, "-I", "-B", str(ROOT / "metadata/pipeline/__main__.py")]
        for operation in ("generate", "check", "inspect-msix"):
            completed = subprocess.run(
                [*command, operation, "--root", str(source), "--output", str(generation)],
                capture_output=True, check=False, timeout=10)
            self.assertEqual(completed.returncode, 0, completed.stderr.decode())
        inspection = json.loads(completed.stdout)
        held = VERIFY.read_msix_authoring_snapshot(generation, inspection)
        return source, inspection, held

    def test_msix_properties_reads_original_namespaces_and_unicode_from_actual_export(self):
        description = 'Horloge « UTC » & <étalonnage> "clair"'
        source, inspection, held = self.properties_source_generation(self.metadata, description)
        exported = VERIFY.export_msix_authoring(
            held, self.metadata, inspection=inspection, properties_source=source)
        fragment_path = "authoring/msix-properties.xml"
        fragment = (self.metadata / "msix-authoring" / fragment_path).read_bytes()
        foundation = "{http://schemas.microsoft.com/appx/manifest/foundation/windows10}"
        integrity = "{http://schemas.microsoft.com/appx/manifest/uap/windows10/10}"
        parsed = ET.fromstring(fragment)
        self.assertEqual(parsed.tag, foundation + "Properties")
        self.assertEqual(parsed.findtext(foundation + "Description"), description)
        self.assertEqual(parsed.findtext(foundation + "Logo"), r"Assets\PackageLogo.png")
        self.assertEqual(parsed.find(f"{integrity}PackageIntegrity/{integrity}Content").attrib,
                         {"Enforcement": "on"})
        trusted_launch = "{http://schemas.microsoft.com/appx/manifest/trustedlaunch/windows10}TrustedLaunch"
        launch = parsed.find(trusted_launch)
        self.assertIsNotNone(launch)
        self.assertEqual((launch.text, launch.attrib, len(launch)), ("true", {}, 0))
        self.assertIn(b"&amp; &lt;", fragment)
        self.assertEqual(exported["files"][fragment_path], {"bytes": len(fragment), "sha256": digest(fragment)})
        self.assertEqual(exported["files"]["receipt.json"]["sha256"], inspection["generation_receipt_sha256"])
        self.assertFalse(inspection["assembly_ready"])
        self.assertIsNone(inspection["package_identity"])

        another = self.metadata / "repeat"
        another.mkdir(mode=0o700)
        self.assertEqual(VERIFY.export_msix_authoring(
            held, another, inspection=inspection, properties_source=source), exported)
        self.assertEqual((another / "msix-authoring" / fragment_path).read_bytes(), fragment)

        # The CPU floor is carried only by the JSON, so the XML still agrees.
        changed_document = json.loads(held[VERIFY.MSIX_AUTHORING_INPUT])
        changed_document["cpu_floor"] = "x86-64-v2"
        changed_inputs = json.dumps(changed_document).encode()
        inventory = json.loads(held["receipt.json"])
        row = next(item for item in inventory["files"] if item["path"] == VERIFY.MSIX_AUTHORING_INPUT)
        row.update(bytes=len(changed_inputs), sha256=digest(changed_inputs))
        changed_receipt = json.dumps(inventory).encode()
        altered = {**held, VERIFY.MSIX_AUTHORING_INPUT: changed_inputs, "receipt.json": changed_receipt}
        selected = {**inspection["authoring_inputs"], VERIFY.MSIX_AUTHORING_INPUT: digest(changed_inputs)}
        updated = {**inspection, "generation_receipt_sha256": digest(changed_receipt), "authoring_inputs": selected}
        with tempfile.TemporaryDirectory(dir=self.metadata) as temporary:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "MSIX authoring differs from the checked product"):
                VERIFY.export_msix_authoring(altered, Path(temporary), inspection=updated, properties_source=source)
            self.assertEqual(list(Path(temporary).iterdir()), [])

        trusted_launch_leaf = b"<trustedlaunch:TrustedLaunch>true</trustedlaunch:TrustedLaunch>"
        for label, changed in {
            "wrong PackageIntegrity namespace": fragment.replace(b"windows10/10", b"windows10/11"),
            "pre-Trusted Launch fragment": fragment.replace(trusted_launch_leaf, b"").replace(
                b' xmlns:trustedlaunch="http://schemas.microsoft.com/appx/manifest/trustedlaunch/windows10"', b""),
            "wrong Trusted Launch namespace": fragment.replace(b"/trustedlaunch/windows10", b"/other/windows10"),
            "disabled Trusted Launch": fragment.replace(b">true</trustedlaunch:", b">false</trustedlaunch:"),
            "invalid Trusted Launch Boolean": fragment.replace(
                b">true</trustedlaunch:", b">not-a-boolean</trustedlaunch:"),
            "duplicate Trusted Launch": fragment.replace(trusted_launch_leaf, trusted_launch_leaf * 2),
            "nested Trusted Launch content": fragment.replace(
                b">true</trustedlaunch:", b">true<uap10:Content /></trustedlaunch:"),
            "extra Trusted Launch attribute": fragment.replace(
                b"<trustedlaunch:TrustedLaunch>", b'<trustedlaunch:TrustedLaunch Enforcement="on">'),
            "lowercase Content": fragment.replace(b"uap10:Content", b"uap10:content"),
            "non-XML whitespace in element-only content": fragment.replace(
                b"</DisplayName>", "</DisplayName>\u00a0".encode("utf-8")),
            "non-XML whitespace after Content": fragment.replace(
                b'Enforcement="on" />', 'Enforcement="on" />\u00a0'.encode("utf-8")),
            "declared encoding differs": fragment.replace(b'encoding="utf-8"', b'encoding="UTF-16"'),
            "other valid description": fragment.replace(b"Horloge", b"Calendrier"),
            "missing Content": fragment.replace(b'<uap10:Content Enforcement="on" />', b""),
            "default integrity": fragment.replace(b'Enforcement="on"', b'Enforcement="default"'),
            "disabled integrity": fragment.replace(b'Enforcement="on"', b'Enforcement="off"'),
            "swapped logo": fragment.replace(b"PackageLogo.png", b"Square44x44Logo.png"),
            "duplicate name": fragment.replace(b"</DisplayName>", b"</DisplayName><DisplayName>NevroTick</DisplayName>"),
            "extra property": fragment.replace(b"</Properties>",
                                                b"<uap10:AllowExternalContent>true</uap10:AllowExternalContent></Properties>"),
        }.items():
            self.assertNotEqual(fragment, changed, label)
            with self.subTest(label=label), tempfile.TemporaryDirectory(dir=self.metadata) as trial:
                output = Path(trial)
                with patch.object(VERIFY, "render_msix_properties", return_value=changed):
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete,
                                                "checked display, package integrity or Trusted Launch contract"):
                        VERIFY.export_msix_authoring(held, output, inspection=inspection, properties_source=source)
                self.assertEqual(list(output.iterdir()), [])

    def test_msix_properties_requires_the_exact_source_and_rejects_generic_text_outside_schema(self):
        for description, allowed in (
            ("é" * 2048, True), ("é" * 2049, False), ("First line\nSecond line", False),
            ("ms-resource:NotYetAdmitted", False),
        ):
            with self.subTest(length=len(description), allowed=allowed), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                source, inspection, held = self.properties_source_generation(output, description)
                if not allowed:
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Description requires bounded literal text"):
                        VERIFY.export_msix_authoring(held, output, inspection=inspection, properties_source=source)
                    self.assertFalse((output / "msix-authoring").exists())
                    continue
                VERIFY.export_msix_authoring(held, output, inspection=inspection, properties_source=source)
                shutil.rmtree(output / "msix-authoring")
                product = source / "metadata/product.toml"
                product.write_bytes(product.read_bytes() + b"\n")
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "checked generation"):
                    VERIFY.export_msix_authoring(held, output, inspection=inspection, properties_source=source)
                self.assertFalse((output / "msix-authoring").exists())

    def test_authoring_export_requires_an_exporting_schema_3_windows_lane(self):
        for lane, schema, output in (("portable", 3, self.metadata), ("windows", 2, self.metadata),
                                     ("windows", 3, None)):
            args = argparse.Namespace(lane=lane, output_dir=output, export_msix_authoring=True)
            with self.subTest(lane=lane, schema=schema, output=output):
                with patch.object(VERIFY, "admit_product", return_value=({"schema_version": schema}, {})):
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "authoring export requires"):
                        VERIFY.execute(ROOT, args, {})


class DirectMsixArtworkTests(unittest.TestCase):
    def setUp(self):
        private = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="msix-artwork-control-")))
        self.assets = private / "Assets"
        self.assets.mkdir()
        self.output = private / "export"
        self.output.mkdir()
        # The pinned-byte boundary does not decode PNGs. These small specimens
        # exercise custody independently of the private production artwork.
        self.images = {"PackageLogo.png": b"one", "Square44x44Logo.png": b"two",
                       "Square150x150Logo.png": b"six"}
        expected = {
            "PackageLogo.png": ("Properties/Logo", 50),
            "Square44x44Logo.png": ("VisualElements/@Square44x44Logo", 44),
            "Square150x150Logo.png": ("VisualElements/@Square150x150Logo", 150),
        }
        self.pins = {name: (field, size, len(self.images[name]), digest(self.images[name]))
                     for name, (field, size) in expected.items()}
        self.enterContext(patch.object(VERIFY, "MSIX_BASE_ARTWORK", self.pins))
        for name, data in self.images.items():
            (self.assets / name).write_bytes(data)

    def test_pinned_qualified_roster_matches_the_selected_manifest_roles(self):
        expected = {}
        for stem, role, first, second in (
            ("PackageLogo", "Properties/Logo", 100, 200),
            ("Square44x44Logo", "VisualElements/@Square44x44Logo", 88, 176),
            ("Square150x150Logo", "VisualElements/@Square150x150Logo", 300, 600),
        ):
            expected[f"{stem}.scale-200.png"] = (role, first)
            expected[f"{stem}.scale-400.png"] = (role, second)
        for size in (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256):
            for theme in ("", "_altform-unplated", "_altform-lightunplated"):
                expected[f"Square44x44Logo.targetsize-{size}{theme}.png"] = (
                    "VisualElements/@Square44x44Logo", size,
                )
        self.assertEqual(
            {name: (role, size) for name, (role, size, _, _) in VERIFY.MSIX_VARIANT_ARTWORK.items()},
            expected,
        )
        self.assertTrue(VERIFY.MSIX_BASE_ARTWORK.keys().isdisjoint(expected))
        for _, _, length, value in VERIFY.MSIX_VARIANT_ARTWORK.values():
            self.assertGreater(length, 0)
            self.assertRegex(value, r"^[0-9a-f]{64}$")

    def test_actual_export_binds_exact_retained_bytes_to_package_roles(self):
        frozen = VERIFY.read_msix_artwork(self.assets)
        # The export uses a held snapshot, never a fresh read after admission.
        (self.assets / "PackageLogo.png").write_bytes(b"bad")
        self.assertEqual(VERIFY.export_msix_artwork(frozen, self.output), {
            "scope": "candidate-base-resources",
            "export_root": "msix-inputs",
            "files": {
                "Assets/PackageLogo.png": {"manifest_field": "Properties/Logo", "width": 50,
                                            "height": 50, "bytes": 3, "sha256": digest(b"one")},
                "Assets/Square44x44Logo.png": {"manifest_field": "VisualElements/@Square44x44Logo",
                                                "width": 44, "height": 44, "bytes": 3, "sha256": digest(b"two")},
                "Assets/Square150x150Logo.png": {"manifest_field": "VisualElements/@Square150x150Logo",
                                                  "width": 150, "height": 150, "bytes": 3, "sha256": digest(b"six")},
            },
        })
        self.assertEqual({p.relative_to(self.output).as_posix(): p.read_bytes()
                          for p in self.output.rglob("*") if p.is_file()},
                         {"msix-inputs/Assets/" + name: data for name, data in self.images.items()})
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.read_msix_artwork(self.assets)

    def test_qualified_artwork_exports_the_same_complete_snapshot(self):
        variants = {
            "PackageLogo.scale-200.png": ("Properties/Logo", 100, b"tile"),
            "Square44x44Logo.targetsize-24_altform-unplated.png": (
                "VisualElements/@Square44x44Logo", 24, b"dark",
            ),
        }
        pins = {name: (role, size, len(data), digest(data))
                for name, (role, size, data) in variants.items()}
        for name, (_, _, data) in variants.items():
            (self.assets / name).write_bytes(data)
        with patch.object(VERIFY, "MSIX_VARIANT_ARTWORK", pins):
            frozen = VERIFY.read_msix_artwork(self.assets)
            expected = {**self.images, **{name: data for name, (_, _, data) in variants.items()}}
            self.assertEqual(frozen, expected)
            (self.assets / "PackageLogo.scale-200.png").write_bytes(b"dark")
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differs from the selected input set"):
                VERIFY.read_msix_artwork(self.assets)
            emitted = VERIFY.export_msix_artwork(frozen, self.output)
        self.assertEqual(emitted["scope"], "candidate-scale-and-target-resources")
        self.assertEqual(set(emitted["files"]), {"Assets/" + name for name in expected})
        for name, (role, size, data) in variants.items():
            relative = "Assets/" + name
            self.assertEqual(emitted["files"][relative], {
                "manifest_field": role, "width": size, "height": size,
                "bytes": len(data), "sha256": digest(data),
            })
            self.assertEqual((self.output / "msix-inputs" / relative).read_bytes(), data)

    def test_partial_qualified_roster_and_substituted_snapshot_are_refused(self):
        first = "Square44x44Logo.targetsize-16.png"
        second = "Square44x44Logo.targetsize-32.png"
        role = "VisualElements/@Square44x44Logo"
        pins = {first: (role, 16, 3, digest(b"one")), second: (role, 32, 3, digest(b"two"))}
        with patch.object(VERIFY, "MSIX_VARIANT_ARTWORK", pins):
            self.assertEqual(VERIFY.read_msix_artwork(self.assets), self.images)
            (self.assets / first).write_bytes(b"one")
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differs from the selected input set"):
                VERIFY.read_msix_artwork(self.assets)
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differs from the selected input set"):
                VERIFY.export_msix_artwork({**self.images, first: b"one"}, self.output)
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Invalid retained Windows MSIX artwork"):
                VERIFY.export_msix_artwork(
                    {**self.images, first: b"two", second: b"one"}, self.output,
                )
        self.assertEqual(list(self.output.iterdir()), [])

    def test_refuses_swapped_same_size_or_extra_input_before_export(self):
        logo = self.assets / "PackageLogo.png"
        logo.write_bytes(b"two")
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.read_msix_artwork(self.assets)
        forged = {**self.images, logo.name: b"two"}
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.export_msix_artwork(forged, self.output)
        self.assertEqual(list(self.output.iterdir()), [])
        logo.write_bytes(b"one")
        extra = self.assets / "packagelogo.png"
        extra.write_bytes(b"one")
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.read_msix_artwork(self.assets)
        extra.unlink()
        logo.unlink()
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.read_msix_artwork(self.assets)

    def test_refuses_linked_leaves_and_linked_input_root(self):
        logo = self.assets / "PackageLogo.png"
        foreign = self.assets.parent / "foreign.png"
        foreign.hardlink_to(logo)
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.read_msix_artwork(self.assets)
        logo.unlink()
        logo.symlink_to(foreign)
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.read_msix_artwork(self.assets)
        logo.unlink()
        logo.write_bytes(b"one")
        alias = self.assets.parent / "alias"
        alias.symlink_to(self.assets, target_is_directory=True)
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.read_msix_artwork(alias)
        self.assertEqual(VERIFY.read_msix_artwork(self.assets), self.images)

    def test_looped_input_path_is_a_scoped_artwork_refusal(self):
        alias = self.assets.parent / "loop"
        alias.symlink_to(alias, target_is_directory=True)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "differs from the selected input set"):
            VERIFY.read_msix_artwork(alias)

    def test_cli_receipt_cannot_replace_an_input_or_exported_image(self):
        def execute(root, args, report):
            report["msix_assembly_inputs"] = {
                "base_artwork": VERIFY.export_msix_artwork(self.images, self.output),
            }

        command = ["--lane", "windows", "--vendor-dir", str(self.assets),
                   "--msix-branding-dir", str(self.assets), "--output-dir", str(self.output)]
        for location in (self.assets, self.output / "msix-inputs/Assets"):
            err = io.StringIO()
            with self.subTest(location=location), redirect_stdout(io.StringIO()), redirect_stderr(err):
                with patch.object(VERIFY, "execute", side_effect=execute) as run:
                    self.assertEqual(VERIFY.main([*command, "--json", str(location / "PackageLogo.png")]), 1)
                self.assertIn("receipt overlaps protected MSIX inputs or artifact output", err.getvalue())
                run.assert_not_called()
                self.assertEqual(list(self.output.iterdir()), [])
                self.assertEqual((self.assets / "PackageLogo.png").read_bytes(), b"one")

    def test_cli_exports_candidate_artwork_and_a_disjoint_receipt(self):
        def execute(root, args, report):
            frozen = VERIFY.read_msix_artwork(args.msix_branding_dir)
            report["msix_assembly_inputs"] = {
                "assembly_ready": False,
                "package_identity": None,
                "base_artwork": VERIFY.export_msix_artwork(frozen, args.output_dir),
            }

        receipt_path = self.output.parent / "receipt.json"
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()) as err:
            with patch.object(VERIFY, "execute", side_effect=execute) as run:
                self.assertEqual(VERIFY.main(["--lane", "windows", "--vendor-dir", str(self.assets),
                                              "--msix-branding-dir", str(self.assets), "--output-dir",
                                              str(self.output), "--json", str(receipt_path)]), 0)
            run.assert_called_once()
        self.assertEqual(err.getvalue(), "")
        assembly = json.loads(receipt_path.read_bytes())["msix_assembly_inputs"]
        self.assertIs(assembly["assembly_ready"], False)
        self.assertIsNone(assembly["package_identity"])
        for name, data in self.images.items():
            path = "Assets/" + name
            self.assertEqual((self.output / "msix-inputs" / path).read_bytes(), data)
            self.assertEqual(assembly["base_artwork"]["files"][path]["sha256"], digest(data))

    def test_windows_output_must_stay_outside_exact_artwork_directory(self):
        args = argparse.Namespace(lane="windows", output_dir=self.assets / "new", msix_branding_dir=self.assets)
        with patch.object(VERIFY, "admit_product", return_value=({"schema_version": 3}, {})):
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "output overlaps the selected MSIX artwork"):
                VERIFY.execute(ROOT, args, {})
        self.assertEqual(VERIFY.read_msix_artwork(self.assets), self.images)

    def test_refuses_selection_outside_an_exporting_schema_3_windows_lane(self):
        cases = (("portable", 3, self.output), ("dependencies", 3, self.output),
                 ("windows", 2, self.output), ("windows", 3, None))
        for lane, schema, output in cases:
            args = argparse.Namespace(lane=lane, output_dir=output, msix_branding_dir=self.assets)
            with self.subTest(lane=lane, schema=schema, output=output):
                with patch.object(VERIFY, "admit_product", return_value=({"schema_version": schema}, {})):
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "requires a Windows cross-build artifact output"):
                        VERIFY.execute(ROOT, args, {})


class _VersionCommandFixture(TypedDict):
    """Fields deliberately altered on a role command in the handoff fixture."""

    lane: str
    command: list[str]
    sandbox_command: NotRequired[list[str]]
    exit_code: int
    failure: NotRequired[str | None]


class ExecutionAccountingTests(unittest.TestCase):
    ENGINE_COMMON_SUITES: str = (
        '<testsuite name="nevrotick-engine">'
        f'<testcase name="{ENGINE_MIDPOINT}"/>'
        f'<testcase name="{ENGINE_PEER_DISTANCE}"/>'
        + "".join(f'<testcase name="{case}"/>' for case in ENGINE_UDP_TIMING)
        + '<testcase name="processing_guard_tests::processing_uses_fresh_deadline_and_current_control"/>'
        '<testcase name="source_policy::tests::managed_series_retains_one_deny_across_final_policy_release"/>'
        '<testcase name="series::tests::managed_serial_reply_preserves_queued_second_datagram"/>'
        '<testcase name="series::tests::post_commit_control_preserves_header_and_measurement_refusal"/>'
        '<testcase name="series::address_round::tests::later_terminal_transfer_refusal_retains_completed_attempt_and_registration"/>'
        '</testsuite>'
        '<testsuite name="nevrotick-engine::quality">'
        f'<testcase name="{ENGINE_SERIES_QUALITY}"/>'
        '</testsuite>'
        + ENGINE_REBIND_JUNIT
        + ENGINE_PILOT_JUNIT
    )

    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="product-results-control-")
        self.addCleanup(temporary.cleanup)
        self.work = Path(temporary.name)
        self.junit = self.work / "target/nextest/default/junit.xml"
        self.junit.parent.mkdir(parents=True)

    def test_grouped_core_discriminator_is_required_in_ordinary_and_optimized_rows(self) -> None:
        expected: tuple[str, str] = (
            "time-core::integration", "regression::release_build_preserves_regression_admission")
        for lane in ("product-tests:time-core", "optimized-tests:time-core"):
            with self.subTest(lane=lane):
                history: tuple[str, str] = ("time-core::integration", CORE_HISTORY)
                observers: list[tuple[str, str]] = [("time-core::integration", name) for name in CORE_FIT_OBSERVERS]
                self.assertTrue({expected, history, *observers} <= VERIFY.planned_test_cases(lane, "default"))
                _write_nextest_fixture(self.junit, '<testsuites><testsuite name="time-core">'
                    '<testcase name="unit_neighbor"/></testsuite><testsuite name="time-core::integration">'
                    '<testcase name="regression::release_build_preserves_regression_admission"/>'
                    f'<testcase name="{CORE_HISTORY}"/>{CORE_FIT_JUNIT}'
                    '<testcase name="regression::integration_neighbor"/></testsuite></testsuites>')
                result: dict[str, object] = _fixture_object(VERIFY.validate_test_result(lane, "", self.work))
                self.assertEqual(result["executed"], CORE_REQUIRED_COUNT + 2)
                self.assertEqual(result["executed_cases"], [("time-core", "unit_neighbor"), expected, history,
                    *observers, ("time-core::integration", "regression::integration_neighbor")])

    def test_grouped_core_rejects_old_foreign_and_misqualified_junit_identities(self) -> None:
        discriminator: str = "regression::release_build_preserves_regression_admission"
        cases: tuple[tuple[str, str, str, str], ...] = (
            ("time-core::regression", "release_build_preserves_regression_admission", "", "empty, skipped or failed"),
            ("time-core::foreign", discriminator, "", "empty, skipped or failed"),
            ("time-core", discriminator, "", "mandatory qualified"),
            ("time-core::integration", "unknown::release_build_preserves_regression_admission", "", "mandatory qualified"),
            ("time-core::integration", "regression::wrong_case", "", "mandatory qualified"),
            ("time-core::integration", discriminator, ' classname="time-core"', "inconsistent JUnit testcase identity"),
        )
        for lane in ("product-tests:time-core", "optimized-tests:time-core"):
            for suite, name, attributes, cause in cases:
                with self.subTest(lane=lane, suite=suite, name=name):
                    # Only the regression discriminator is wrong. Keep its mandatory neighbors valid.
                    root = ET.Element("testsuites")
                    owner = ET.SubElement(root, "testsuite", name=suite)
                    owner.append(ET.fromstring(f'<testcase name="{name}"{attributes}/>'))
                    integration = (owner if suite == "time-core::integration" else
                                   ET.SubElement(root, "testsuite", name="time-core::integration"))
                    for case in (CORE_HISTORY, *CORE_FIT_OBSERVERS):
                        ET.SubElement(integration, "testcase", name=case)
                    _write_nextest_fixture(self.junit, root)
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, cause):
                        VERIFY.validate_test_result(lane, "", self.work)

    def test_grouped_core_discovery_requires_the_selected_nonignored_discriminator(self) -> None:
        suite: str = "time-core::integration"
        name: str = "regression::release_build_preserves_regression_admission"
        count: int = CORE_REQUIRED_COUNT + 1
        count_field: str = f'"test-count": {count}'

        def listing(owner: str, testcase: str, *, ignored: bool = False, status: str = "matches",
                    history: str = CORE_HISTORY) -> str:
            """Emit one actual-format raw discovery record, with no identity conversion."""
            return json.dumps({"test-count": count, "rust-suites": {owner: {
                "package-name": "time-core", "binary-id": owner, "status": "listed", "testcases": {
                    history: {"ignored": False, "filter-match": {"status": "matches"}},
                    **{case: {"ignored": False, "filter-match": {"status": "matches"}} for case in CORE_FIT_OBSERVERS},
                    testcase: {"ignored": ignored, "filter-match": {"status": status}},
                    "regression::healthy_neighbor": {"ignored": False, "filter-match": {"status": "matches"}},
                }}}})

        for lane in ("product-tests:time-core", "optimized-tests:time-core"):
            with self.subTest(lane=lane):
                healthy: str = listing(suite, name)
                self.assertEqual(VERIFY.validate_test_discovery(lane, healthy, "default"),
                    {(suite, case) for case in (name, CORE_HISTORY, *CORE_FIT_OBSERVERS, "regression::healthy_neighbor")})
                # Matching discovery and execution totals cannot replace the state history.
                replacement = "automatic_correction::different_history"
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
                    VERIFY.validate_test_discovery(lane, listing(suite, name, history=replacement), "default")
                _write_nextest_fixture(self.junit, f'<testsuites><testsuite name="{suite}">'
                    f'<testcase name="{name}"/><testcase name="{replacement}"/>{CORE_FIT_JUNIT}'
                    '<testcase name="regression::healthy_neighbor"/></testsuite></testsuites>')
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
                    VERIFY.validate_test_result(lane, "", self.work)
                negatives: tuple[tuple[str, str], ...] = (
                    (listing(suite, name, ignored=True, status="mismatch"), "mandatory qualified"),
                    (listing(suite, name, status="mismatch"), "mandatory qualified"),
                    (listing(suite, "regression::substituted"), "mandatory qualified"),
                    (listing("time-core::regression", name), "foreign test binary"),
                    (listing("time-core::unknown", name), "foreign test binary"),
                    (listing("time-core", name), "mandatory qualified"),
                    (healthy.replace(count_field, '"test-count": 1'), "count differs"),
                    (healthy.replace(count_field, f"{count_field}, {count_field}"), "Invalid nextest discovery"),
                )
                for output, cause in negatives:
                    with self.subTest(cause=cause, output=output), self.assertRaisesRegex(VERIFY.ENV.Incomplete, cause):
                        VERIFY.validate_test_discovery(lane, output, "default")

    def test_core_midpoint_cannot_be_replaced_in_both_rosters(self) -> None:
        replacement: str = "conditioned_fit::three_point_nonunit_exact_facts_and_lifting"
        self._check_core_replacement({CORE_MIDPOINT: replacement})

    def test_core_peer_distance_cannot_be_replaced_in_both_rosters(self) -> None:
        replacement: str = "conditioned_fit::negative_phase_and_rate_preserve_weighted_sse"
        self._check_core_replacement({CORE_PEER_DISTANCE: replacement})

    def test_core_delay_cannot_be_replaced_in_both_rosters(self) -> None:
        """Detect each lost operand or window check, even at unchanged test counts."""
        alternatives: dict[str, str] = {
            CORE_DELAY_DOMAIN: "conditioned_fit::negative_phase_and_rate_preserve_weighted_sse",
            CORE_DELAY_WINDOW: "conditioned_fit::three_point_nonunit_exact_facts_and_lifting",
        }
        name: str
        neighbor: str
        for name, neighbor in alternatives.items():
            with self.subTest(name=name):
                self._check_core_replacement({name: neighbor})
        self._check_core_replacement(alternatives)

    def test_core_residual_scale_cannot_be_replaced_in_both_rosters(self) -> None:
        suffix: str = "conditioned_fit::all_large_divisor_suffixes_keep_original_sse_scale"
        loss: str = "conditioned_fit::late_sse_lifting_underflow_is_atomic"
        for replacements in ({CORE_SCALE_SUFFIX: suffix}, {CORE_SCALE_ZERO_LOSS: loss},
                             {CORE_SCALE_SUFFIX: suffix, CORE_SCALE_ZERO_LOSS: loss}):
            with self.subTest(replacements=replacements):
                self._check_core_replacement(replacements)

    def test_core_standard_errors_cannot_be_replaced_in_both_rosters(self) -> None:
        geometry: str = "conditioned_fit::suffix_preserves_full_population_quality_chart_and_rows"
        refusal: str = "conditioned_fit::frozen_tiny_geometry_underflow_unresolved_and_healthy_neighbors"
        for replacements in ({CORE_ERROR_GEOMETRY: geometry}, {CORE_ERROR_REFUSAL: refusal},
                             {CORE_ERROR_GEOMETRY: geometry, CORE_ERROR_REFUSAL: refusal}):
            with self.subTest(replacements=replacements):
                self._check_core_replacement(replacements)

    def test_core_residual_runs_cannot_be_replaced_in_both_rosters(self) -> None:
        """Require both runs cases even when discovery and execution agree on substitutes."""
        signs: str = "conditioned_fit::rounded_perfect_line_keeps_original_rational_curvature_in_error_bounds"
        window: str = "conditioned_fit::maximum_population_exact_dyadic_line"
        for replacements in ({CORE_RUNS_SIGNS: signs}, {CORE_RUNS_WINDOW: window},
                             {CORE_RUNS_SIGNS: signs, CORE_RUNS_WINDOW: window}):
            with self.subTest(replacements=replacements):
                self._check_core_replacement(replacements)

    def test_core_conditioned_selection_cannot_be_replaced_in_both_rosters(self) -> None:
        """Reject matching discovery and execution substitutions for each selection case and all three."""
        substitutes: dict[str, str] = {
            CORE_SELECTION_FIRST_PASS: "conditioned_fit::conditioned_runs_count_every_zero",
            CORE_SELECTION_MINIMUM: "conditioned_fit::suffix_range_short_results_and_all_getter_boundaries",
            CORE_SELECTION_FAILURE: "conditioned_fit::nondyadic_subnormal_precision_reports_original_geometry_index",
        }
        for case, neighbor in substitutes.items():
            with self.subTest(case=case):
                self._check_core_replacement({case: neighbor})
        with self.subTest(replacements=substitutes):
            self._check_core_replacement(substitutes)

    def test_core_conditioned_history_cannot_be_replaced_in_both_rosters(self) -> None:
        """Reject matching discovery and execution substitutions for each history case and all three."""
        substitutes: dict[str, str] = {
            CORE_HISTORY_ROWS: "conditioned_fit::huge_anchor_constant_phase_keeps_exact_anchor_and_zero_corrections",
            CORE_HISTORY_WINDOW: "conditioned_fit::huge_anchor_adjacent_half_ticks_keep_small_relative_correction",
            CORE_HISTORY_CROSSED: "conditioned_fit::nonconstant_zero_covariance_is_not_point_underflow",
        }
        for case, neighbor in substitutes.items():
            with self.subTest(case=case):
                self._check_core_replacement({case: neighbor})
        with self.subTest(replacements=substitutes):
            self._check_core_replacement(substitutes)

    def test_core_conditioned_append_cannot_be_replaced_in_both_rosters(self) -> None:
        """Reject matching discovery and execution substitutions for each append case and all five."""
        substitutes: dict[str, str] = {
            CORE_APPEND_REPLACEMENT: "conditioned_fit::one_legal_subnormal_precision_has_a_healthy_line",
            CORE_APPEND_FAILURE: "conditioned_fit::conditioned_standard_errors_require_positive_geometry_margin",
            CORE_APPEND_PRUNING: "conditioned_fit::conditioned_residual_scale_encloses_rounded_and_exact_trajectories",
            CORE_APPEND_EVICTION: "conditioned_fit::maximum_population_exact_dyadic_line",
            CORE_APPEND_CROSSED: "conditioned_fit::conditioned_standard_errors_enclose_lost_curvature",
        }
        for case, neighbor in substitutes.items():
            with self.subTest(case=case):
                self._check_core_replacement({case: neighbor})
        with self.subTest(replacements=substitutes):
            self._check_core_replacement(substitutes)

    def test_core_conditioned_projection_cannot_be_replaced_in_both_rosters(self) -> None:
        """Reject matching discovery and execution substitutions for each projection case and all four."""
        substitutes: dict[str, str] = {
            CORE_PROJECTION_ANCHOR: "conditioned_fit::huge_anchor_adjacent_half_ticks_keep_small_relative_correction",
            CORE_PROJECTION_RATE: "conditioned_fit::rounded_perfect_line_keeps_original_rational_curvature_in_error_bounds",
            CORE_PROJECTION_ROUNDING: "conditioned_fit::conditioned_residual_scale_encloses_rounded_and_exact_trajectories",
            CORE_PROJECTION_STATE: "conditioned_fit::conditioned_standard_errors_require_positive_geometry_margin",
        }
        for case, neighbor in substitutes.items():
            with self.subTest(case=case):
                self._check_core_replacement({case: neighbor})
        with self.subTest(replacements=substitutes):
            self._check_core_replacement(substitutes)

    def test_core_conditioned_agreement_cannot_be_replaced_in_both_rosters(self) -> None:
        """Reject matching discovery and execution substitutions for each timing and agreement case and all four."""
        substitutes: dict[str, str] = {
            CORE_RECEIPTS_PRUNING: "conditioned_fit::huge_anchor_adjacent_half_ticks_keep_small_relative_correction",
            CORE_RECEIPTS_FAILURE: "conditioned_fit::rounded_perfect_line_keeps_original_rational_curvature_in_error_bounds",
            CORE_AGREEMENT_ANCHOR: "conditioned_fit::conditioned_residual_scale_encloses_rounded_and_exact_trajectories",
            CORE_AGREEMENT_POPULATION: "conditioned_fit::conditioned_standard_errors_require_positive_geometry_margin",
        }
        for case, neighbor in substitutes.items():
            with self.subTest(case=case):
                self._check_core_replacement({case: neighbor})
        with self.subTest(replacements=substitutes):
            self._check_core_replacement(substitutes)

    def test_core_settlement_cannot_be_replaced_in_both_rosters(self) -> None:
        """Require each settlement case when discovery and execution agree on other phase cases."""
        neighbors: tuple[str, ...] = (
            "conditioned_fit::reference::phase::consumes_once_without_delivery",
            "conditioned_fit::reference::phase::rejects_mismatched_inputs",
            "conditioned_fit::reference::phase::settles_projected_debt",
            "conditioned_fit::reference::phase::predicts_after_known_delivery",
            "conditioned_fit::reference::phase::preserves_failed_prediction",
            "conditioned_fit::reference::phase::limits_prediction_at_receipt",
        )
        substitutes: dict[str, str] = dict(zip(CORE_SETTLEMENT, neighbors, strict=True))
        for case, neighbor in substitutes.items():
            with self.subTest(case=case):
                self._check_core_replacement({case: neighbor})
        with self.subTest(replacements=substitutes):
            self._check_core_replacement(substitutes)

    def _check_core_replacement(self, replacements: dict[str, str]) -> None:
        """Substitute only the selected observers in both inventories, keeping counts fixed."""
        suite: str = "time-core::integration"
        substituted: tuple[str, ...] = tuple(replacements.get(case, case) for case in CORE_FIT_OBSERVERS)
        self.assertEqual(set(CORE_FIT_OBSERVERS) - set(substituted), set(replacements))
        for valid, observers in ((True, CORE_FIT_OBSERVERS), (False, substituted)):
            names: tuple[str, ...] = (
                "regression::release_build_preserves_regression_admission", CORE_HISTORY, *observers)
            self.assertEqual(len(set(names)), CORE_REQUIRED_COUNT)
            listing: str = json.dumps({"test-count": CORE_REQUIRED_COUNT, "rust-suites": {suite: {
                "package-name": "time-core", "binary-id": suite, "status": "listed",
                "testcases": {name: {"ignored": False, "filter-match": {"status": "matches"}} for name in names},
            }}})
            root: ET.Element = ET.Element("testsuites")
            integration: ET.Element = ET.SubElement(root, "testsuite", name=suite)
            for name in names:
                ET.SubElement(integration, "testcase", name=name)
            _write_nextest_fixture(self.junit, root)
            for profile in ("default", "engine-ke-association"):
                for lane in ("product-tests:time-core", "optimized-tests:time-core"):
                    if valid:
                        with self.subTest(profile=profile, lane=lane, control="healthy"):
                            healthy: set[tuple[str, str]] = VERIFY.validate_test_discovery(lane, listing, profile)
                            result: dict[str, object] | None = VERIFY.validate_test_result(lane, "", self.work, profile=profile)
                            self.assertEqual(healthy, {(suite, name) for name in names})
                            if result is None:
                                self.fail("Missing execution account")
                            executed: object = result["executed_cases"]
                            if not isinstance(executed, list):
                                self.fail("Expected execution identities")
                            self.assertCountEqual(healthy, executed)
                        continue
                    with self.subTest(profile=profile, lane=lane, control="discovery"), self.assertRaisesRegex(
                            VERIFY.ENV.Incomplete, "discovery lacks mandatory qualified"):
                        VERIFY.validate_test_discovery(lane, listing, profile)
                    with self.subTest(profile=profile, lane=lane, control="execution"), self.assertRaisesRegex(
                            VERIFY.ENV.Incomplete, "JUnit execution lacks mandatory qualified"):
                        VERIFY.validate_test_result(lane, "", self.work, profile=profile)

    def test_grouped_core_partial_and_duplicate_junit_remains_uncreditable(self) -> None:
        for lane in ("product-tests:time-core", "optimized-tests:time-core"):
            for status in ("skipped", "failure", "error", "duplicate"):
                root: ET.Element = ET.Element("testsuites")
                suite: ET.Element = ET.SubElement(root, "testsuite", name="time-core::integration")
                ET.SubElement(suite, "testcase", name="regression::release_build_preserves_regression_admission")
                name: str = ("regression::release_build_preserves_regression_admission"
                             if status == "duplicate" else "regression::neighbor")
                neighbor: ET.Element = ET.SubElement(suite, "testcase", name=name)
                if status != "duplicate":
                    ET.SubElement(neighbor, status)
                ET.ElementTree(root).write(self.junit)
                cause: str = "Duplicate qualified JUnit testcase identity" if status == "duplicate" else "empty, skipped or failed"
                with self.subTest(lane=lane, status=status), self.assertRaisesRegex(VERIFY.ENV.Incomplete, cause):
                    VERIFY.validate_test_result(lane, "", self.work)

    def test_success_requires_consistent_nextest_totals_and_structure(self) -> None:
        """Challenge both totals independently while keeping the same passing case."""
        lane = "product-tests:ntp-wire"
        good = ('<testsuites name="nevrotick" tests="1" skipped="0" failures="0" errors="0">'
                '<testsuite name="ntp-wire" tests="1" skipped="0" failures="0" errors="0">'
                '<testcase name="neighbor" classname="ntp-wire"/></testsuite></testsuites>')
        self.junit.write_text(good)
        self.assertEqual(VERIFY.validate_test_result(lane, "", self.work)["executed"], 1)
        for level in ("testsuites", "testsuite"):
            for field, value in (("failures", "1"), ("errors", "1"), ("skipped", "1"), ("tests", "2"),
                                 ("tests", "01"), ("tests", None), ("failures", None)):
                root = ET.fromstring(good)
                node = root if level == "testsuites" else root[0]
                if value is None:
                    del node.attrib[field]
                else:
                    node.set(field, value)
                ET.ElementTree(root).write(self.junit)
                with self.subTest(level=level, field=field, value=value), self.assertRaisesRegex(
                        VERIFY.ENV.Incomplete, "JUnit"):
                    VERIFY.validate_test_result(lane, "", self.work)
        for invalid in (good.replace("testsuites", "wrapper"), good.replace(' classname="ntp-wire"', ""),
                        good.replace('/>', '><flakyFailure/></testcase>'),
                        good.replace('</testsuite>', '<error/></testsuite>'),
                        good.replace('</testsuites>', '<failure/></testsuites>')):
            self.junit.write_text(invalid)
            with self.subTest(report=invalid), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "JUnit"):
                VERIFY.validate_test_result(lane, "", self.work)

    def test_passing_nonempty_product_selection_is_counted(self):
        _write_nextest_fixture(self.junit, '<testsuites><testsuite name="nevrotick-ui::preview"><testcase name="valid_neighbor"/></testsuite></testsuites>')
        result = VERIFY.validate_test_result("product-tests:nevrotick-ui", "", self.work)
        self.assertEqual(result, {"package": "nevrotick-ui", "executed": 1, "test_names": ["valid_neighbor"],
                                  "planned_cases": [], "executed_cases": [("nevrotick-ui::preview", "valid_neighbor")]})

    def test_product_result_refuses_missing_names_and_duplicate_qualified_cases(self):
        for cases in ('<testcase/>', '<testcase name=""/>', '<testcase name=" "/>',
                      '<testcase name="same"/><testcase name="same"/>'):
            with self.subTest(cases=cases), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "testcase identity"):
                self.junit.write_text(f'<testsuites><testsuite name="nevrotick-ui::preview">'
                                      f'{cases}</testsuite></testsuites>')
                VERIFY.validate_test_result("product-tests:nevrotick-ui", "", self.work)

    def test_same_name_in_distinct_binaries_is_two_executed_cases(self):
        _write_nextest_fixture(self.junit, '<testsuites><testsuite name="nevrotick-ui"><testcase name="same"/></testsuite>'
                              '<testsuite name="nevrotick-ui::preview"><testcase name="same"/></testsuite></testsuites>')
        result = VERIFY.validate_test_result("product-tests:nevrotick-ui", "", self.work)
        self.assertEqual(result["executed"], 2)
        self.assertEqual(result["executed_cases"], [("nevrotick-ui", "same"), ("nevrotick-ui::preview", "same")])

    def test_optimized_discovery_tracks_qualified_selected_cases(self):
        mandatory = "release_build_preserves_checked_admission"
        suite = "time-domain::coordinate"
        matched = {"ignored": False, "filter-match": {"status": "matches"}}
        ignored = {"ignored": True, "filter-match": {"status": "mismatch", "reason": "ignored"}}

        def binary(name, cases):
            return {"package-name": "time-domain", "binary-id": name, "status": "listed", "testcases": cases}

        def listing(binaries, count=3):
            return "Cargo status\n" + json.dumps({"rust-suites": binaries, "test-count": count}) + "\n"

        lane = "optimized-tests:time-domain"
        healthy = {suite: binary(suite, {mandatory: matched, "ignored": ignored}),
                   "time-domain": binary("time-domain", {mandatory: matched})}
        self.assertEqual(VERIFY.validate_test_discovery(lane, listing(healthy), "default"),
                         {(suite, mandatory), ("time-domain", mandatory)})
        wrong_suite = {**healthy, suite: binary(suite, {"substituted": matched, "ignored": ignored})}
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
            VERIFY.validate_test_discovery(lane, listing(wrong_suite), "default")
        filtered = {**healthy, suite: binary(suite, {mandatory: ignored, "ignored": ignored})}
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
            VERIFY.validate_test_discovery(lane, listing(filtered), "default")
        duplicate = listing(healthy).replace('"test-count": 3', '"test-count": 3, "test-count": 3')
        for invalid in (duplicate, listing(healthy, 2), listing(healthy) * 2):
            with self.subTest(invalid=invalid), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.validate_test_discovery(lane, invalid, "default")

    def test_nextest_discovery_keeps_the_exact_portable_build_selection(self):
        rows = dict(VERIFY.commands("portable", schema_version=3, profile="engine-ke-association",
                                    patched_packages=("spin_on",)))
        for lane in ("product-tests:nevrotick-engine", "optimized-tests:time-domain", "product-tests:spin_on",
                     "product-tests:time-core", "optimized-tests:time-core"):
            run = rows[lane]
            listing = VERIFY.nextest_discovery_command(run)
            self.assertEqual(listing[-2:], ["--message-format", "json"])
            self.assertEqual(["run" if flag == "list" else flag for flag in listing[:-2]],
                             [flag for flag in run if flag != "--no-tests=fail"])

    def test_engine_claims_require_retained_reply_cases_in_the_unit_binary(self):
        processing = 'processing_guard_tests::processing_uses_fresh_deadline_and_current_control'
        contention = 'source_policy::tests::managed_series_retains_one_deny_across_final_policy_release'
        queued = 'series::tests::managed_serial_reply_preserves_queued_second_datagram'
        for suite, case in (("nevrotick-engine::prepare_entered", queued), ("nevrotick-engine", "same_count_neighbor"),
                            ("nevrotick-engine", queued)):
            with self.subTest(suite=suite, case=case):
                report = ET.Element('testsuites')
                unit = ET.SubElement(report, 'testsuite', name='nevrotick-engine')
                for name in (processing, contention, ENGINE_MIDPOINT, ENGINE_PEER_DISTANCE, *ENGINE_UDP_TIMING,
                             "series::tests::post_commit_control_preserves_header_and_measurement_refusal",
                             "series::address_round::tests::later_terminal_transfer_refusal_retains_completed_attempt_and_registration"):
                    ET.SubElement(unit, 'testcase', name=name)
                quality: ET.Element = ET.SubElement(report, 'testsuite', name='nevrotick-engine::quality')
                ET.SubElement(quality, 'testcase', name=ENGINE_SERIES_QUALITY)
                report.append(ET.fromstring(ENGINE_REBIND_JUNIT))
                report.append(ET.fromstring(ENGINE_PILOT_JUNIT))
                selected = unit if suite == 'nevrotick-engine' else ET.SubElement(report, 'testsuite', name=suite)
                ET.SubElement(selected, 'testcase', name=case)
                _write_nextest_fixture(self.junit, report)
                if suite == 'nevrotick-engine' and case == queued:
                    result = VERIFY.validate_test_result("product-tests:nevrotick-engine", "", self.work)
                    self.assertEqual(result["executed"], 27)
                    self.assertIn(("nevrotick-engine::quality", ENGINE_SERIES_QUALITY), result["executed_cases"])
                else:
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
                        VERIFY.validate_test_result("product-tests:nevrotick-engine", "", self.work)

    def test_protocol_test_row_cannot_reuse_only_ui_green(self):
        _write_nextest_fixture(self.junit, '<testsuites><testsuite name="ntp-wire::header"><testcase name="valid_neighbor"/></testsuite></testsuites>')
        result = VERIFY.validate_test_result("product-tests:ntp-wire", "", self.work)
        self.assertEqual(result["executed_cases"], [("ntp-wire::header", "valid_neighbor")])

    def test_optimized_domain_result_requires_actual_discriminating_case(self):
        _write_nextest_fixture(self.junit, '<testsuites><testsuite name="time-domain::coordinate">'
                              '<testcase name="release_build_preserves_checked_admission"/>'
                              '</testsuite></testsuites>')
        result = VERIFY.validate_test_result("optimized-tests:time-domain", "", self.work)
        self.assertEqual(result["planned_cases"], result["executed_cases"])
        self.assertEqual(result["executed_cases"], [("time-domain::coordinate", "release_build_preserves_checked_admission")])
        self.junit.write_text('<testsuites><testsuite name="time-domain::coordinate">'
                              '<testcase name="debug_neighbor"/></testsuite></testsuites>')
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.validate_test_result("optimized-tests:time-domain", "", self.work)

    def test_exchange_ordinary_and_optimized_results_require_their_own_observations(self):
        _write_nextest_fixture(self.junit, '<testsuites><testsuite name="ntp-exchange::association">'
                              '<testcase name="valid_neighbor"/></testsuite></testsuites>')
        result = VERIFY.validate_test_result("product-tests:ntp-exchange", "", self.work)
        self.assertEqual(result["executed_cases"], [("ntp-exchange::association", "valid_neighbor")])
        _write_nextest_fixture(self.junit, '<testsuites><testsuite name="ntp-exchange::association">'
                              '<testcase name="release_build_preserves_exchange_admission"/>'
                              '</testsuite></testsuites>')
        result = VERIFY.validate_test_result("optimized-tests:ntp-exchange", "", self.work)
        self.assertEqual(result["test_names"], ["release_build_preserves_exchange_admission"])
        for package, name in (("ntp-exchange", "valid_neighbor"),
                              ("ntp-exchange", "release_build_preserves_checked_admission"),
                              ("time-domain", "release_build_preserves_exchange_admission")):
            with self.subTest(package=package, name=name):
                self.junit.write_text(f'<testsuites><testsuite name="{package}"><testcase name="{name}"/>'
                                      '</testsuite></testsuites>')
                with self.assertRaises(VERIFY.ENV.Incomplete):
                    VERIFY.validate_test_result("optimized-tests:ntp-exchange", "", self.work)
        self.junit.write_text('<testsuites><testsuite name="time-domain">'
                              '<testcase name="release_build_preserves_exchange_admission"/>'
                              '</testsuite></testsuites>')
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.validate_test_result("optimized-tests:time-domain", "", self.work)

    def test_exchange_empty_skipped_failed_and_stale_reports_remain_incomplete(self):
        for xml in ('<testsuites/>', '<testsuites><testsuite name="ntp-exchange"/></testsuites>',
                    '<testsuites><testsuite name="ntp-exchange"><testcase><skipped/></testcase></testsuite></testsuites>',
                    '<testsuites><testsuite name="ntp-exchange"><testcase><failure/></testcase></testsuite></testsuites>'):
            with self.subTest(xml=xml):
                self.junit.write_text(xml)
                with self.assertRaises(VERIFY.ENV.Incomplete):
                    VERIFY.validate_test_result("product-tests:ntp-exchange", "", self.work)
        self.junit.write_text('<testsuites><testsuite name="ntp-exchange">'
                              '<testcase name="release_build_preserves_exchange_admission"/>'
                              '</testsuite></testsuites>')
        VERIFY.clear_test_report("optimized-tests:ntp-exchange", self.work)
        self.assertFalse(self.junit.exists())
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "JUnit accounting"):
            VERIFY.validate_test_result("optimized-tests:ntp-exchange", "", self.work)

    def test_exchange_doctests_are_separate_nonempty_and_have_no_ignored_cases(self):
        self.assertEqual(VERIFY.validate_test_result("doctests:ntp-exchange",
                         "test result: ok. 2 passed; 0 failed; 0 ignored;", self.work),
                         {"package": "ntp-exchange", "executed": 2})
        for text in ("", "test result: ok. 0 passed; 0 failed; 0 ignored;",
                     "test result: ok. 2 passed; 0 failed; 1 ignored;"):
            with self.subTest(text=text), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.validate_test_result("doctests:ntp-exchange", text, self.work)

    def test_prior_three_package_results_cannot_hide_the_exchange(self):
        records = [{"lane": kind + ":" + package, "tests": {"package": package, "executed": 2}}
                   for package in ("nevrotick-ui", "ntp-wire", "time-domain")
                   for kind in ("product-tests", "doctests")]
        records.append({"lane": "optimized-tests:time-domain", "tests": {
            "package": "time-domain", "executed": 1,
            "test_names": ["release_build_preserves_checked_admission"]}})
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.summarize_test_counts(records)

    def test_kernel_commands_and_release_discriminator_are_required(self):
        rows = dict(VERIFY.commands("portable"))
        for lane in ("product-tests", "doctests", "optimized-tests"):
            command = rows[lane + ":time-core"]
            self.assertEqual(command[command.index("--package") + 1], "time-core")
        command = rows["optimized-tests:time-core"]
        self.assertEqual(command[command.index("--cargo-profile") + 1], "release")
        self.assertIn("--no-tests=fail", command)
        self.junit.write_text('<testsuites><testsuite name="time-core">'
                              '<testcase name="ordinary_neighbor"/></testsuite></testsuites>')
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
            VERIFY.validate_test_result("optimized-tests:time-core", "", self.work)
        _write_nextest_fixture(self.junit, '<testsuites><testsuite name="time-core::integration">'
                              '<testcase name="regression::release_build_preserves_regression_admission"/>'
                              f'<testcase name="{CORE_HISTORY}"/>{CORE_FIT_JUNIT}</testsuite></testsuites>')
        self.assertEqual(VERIFY.validate_test_result("optimized-tests:time-core", "", self.work)["executed"],
                         CORE_REQUIRED_COUNT)

    def test_engine_entrypoint_is_checked_and_built_on_both_targets(self):
        portable = dict(VERIFY.commands("portable"))
        for label in ("compiler", "clippy"):
            self.assertIn("--all-targets", portable[label])
        host = portable["host-engine-build"]
        self.assertEqual(host[host.index("--package") + 1], "nevrotick-engine")
        self.assertEqual(host[host.index("--bin") + 1], "nevrotick-observe")
        self.assertIn("build", host)
        windows = dict(VERIFY.commands("windows"))
        engine = windows["windows-engine-link"]
        self.assertEqual(engine[engine.index("--package") + 1], "nevrotick-engine")
        self.assertEqual(engine[engine.index("--bin") + 1], "nevrotick-observe")
        self.assertIn("--release", engine)
        self.assertIn("x86_64-pc-windows-msvc", engine)
        self.assertNotIn("run", engine)
        self.assertEqual(windows["windows-link"][windows["windows-link"].index("--package") + 1],
                         "nevrotick-ui")

    def test_engine_runtime_boundary_and_existing_release_guard_are_required(self):
        rows = dict(VERIFY.commands("portable"))
        for label in ("product-tests:nevrotick-engine", "optimized-tests:nevrotick-engine"):
            command = rows[label]
            self.assertEqual(command[command.index("--package") + 1], "nevrotick-engine")
            self.assertIn("--lib", command)
            self.assertIn("--tests", command)
            self.assertNotIn("--test", command)
            self.assertIn("--no-tests=fail", command)
        optimized = rows["optimized-tests:nevrotick-engine"]
        self.assertEqual(optimized[optimized.index("--cargo-profile") + 1], "release")
        _write_nextest_fixture(self.junit, '<testsuites>' + self.ENGINE_COMMON_SUITES +
                              '<testsuite name="nevrotick-engine::prepare_entered">'
                              '<testcase name="prepare_rejects_entered_runtime_before_native_startup"/>'
                              '</testsuite></testsuites>')
        self.assertEqual(VERIFY.validate_test_result("optimized-tests:nevrotick-engine", "", self.work)
                         ["executed"], 28)
        _write_nextest_fixture(self.junit, '<testsuites>' + self.ENGINE_COMMON_SUITES +
                              '<testsuite name="nevrotick-engine::runtime_boundary">'
                              '<testcase name="prepare_rejects_entered_runtime_before_native_startup"/>'
                              '</testsuite></testsuites>')
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
            VERIFY.validate_test_result("optimized-tests:nevrotick-engine", "", self.work)

    def test_engine_runtime_only_junit_cannot_hide_missing_processing_unit(self):
        """The three historical integration passes do not execute the library guard."""
        self.junit.write_text('<testsuites><testsuite name="nevrotick-engine::runtime_boundary">'
                              '<testcase name="prepare_outside_runtime_owns_and_releases_standard_sockets"/>'
                              '<testcase name="prepare_rejects_entered_runtime_before_native_startup"/>'
                              '<testcase name="execute_rejects_entered_runtime_without_nested_runtime_creation"/>'
                              '</testsuite></testsuites>')
        for lane in ("product-tests:nevrotick-engine", "optimized-tests:nevrotick-engine"):
            with self.subTest(lane=lane), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
                VERIFY.validate_test_result(lane, "", self.work)

    def test_engine_processing_unit_has_healthy_ordinary_and_optimized_neighbors(self):
        _write_nextest_fixture(self.junit, '<testsuites>' + self.ENGINE_COMMON_SUITES +
                              '<testsuite name="nevrotick-engine::prepare_entered">'
                              '<testcase name="prepare_rejects_entered_runtime_before_native_startup"/>'
                              '<testcase name="future_additional_cli_case"/></testsuite></testsuites>')
        for lane in ("product-tests:nevrotick-engine", "optimized-tests:nevrotick-engine"):
            with self.subTest(lane=lane):
                result = VERIFY.validate_test_result(lane, "", self.work)
                self.assertEqual(result["executed"], 29)
                self.assertIn("future_additional_cli_case", result["test_names"])

    def test_engine_processing_name_does_not_override_failed_or_wrong_owner_junit(self):
        for lane in ("product-tests:nevrotick-engine", "optimized-tests:nevrotick-engine"):
            for outcome in ("skipped", "failure", "error"):
                self.junit.write_text('<testsuites><testsuite name="nevrotick-engine">'
                                      '<testcase name="processing_guard_tests::processing_uses_fresh_deadline_and_current_control">'
                                      f'<{outcome}/></testcase>'
                                      '<testcase name="prepare_rejects_entered_runtime_before_native_startup"/>'
                                      '</testsuite></testsuites>')
                with self.subTest(lane=lane, outcome=outcome), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "empty, skipped or failed"):
                    VERIFY.validate_test_result(lane, "", self.work)
            self.junit.write_text('<testsuites><testsuite name="time-core">'
                                  '<testcase name="processing_guard_tests::processing_uses_fresh_deadline_and_current_control"/>'
                                  '<testcase name="prepare_rejects_entered_runtime_before_native_startup"/>'
                                  '</testsuite></testsuites>')
            with self.subTest(lane=lane, outcome="wrong-owner"), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "empty, skipped or failed"):
                VERIFY.validate_test_result(lane, "", self.work)

    def test_engine_doctests_preserve_nonempty_execution_requirement(self):
        command = dict(VERIFY.commands("portable"))["doctests:nevrotick-engine"]
        self.assertIn("--doc", command)
        self.assertEqual(VERIFY.validate_test_result("doctests:nevrotick-engine",
                         "test result: ok. 2 passed; 0 failed; 0 ignored;", self.work),
                         {"package": "nevrotick-engine", "executed": 2})
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "nonempty"):
            VERIFY.validate_test_result("doctests:nevrotick-engine",
                                        "test result: ok. 0 passed; 0 failed; 0 ignored;", self.work)

    def test_portable_output_retains_current_engine_before_build_directory_disposal(self):
        """Exercise the real producer with a declared simulated build, not Rust evidence."""
        project = self.work / "project"
        project.mkdir()
        names = ("Cargo.lock", "deny.toml", ".config/nextest.toml", *VERIFY.CHECKER_FILES)
        for name in names:
            destination = project / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        identity = {name: VERIFY.sha256(project / name) for name in names}
        for directory in ("vendor", "toolchain", "scratch"):
            (self.work / directory).mkdir()
        output = self.work / "export"
        args = argparse.Namespace(lane="portable", vendor_dir=self.work / "vendor",
                                  toolchain_dir=self.work / "toolchain", scratch_root=self.work / "scratch",
                                  nextest=None, deny=None, output_dir=output)
        payload = b"\x7fELFdeclared-unit-build-fixture-never-executed"
        built = []

        def simulated_build(_toolchain, work, _source, _vendor, command, *_args, **_context):
            self.assertEqual(_context, {"lane": "portable", "label": "host-engine-build", "profile": "default"})
            binary = work / "target/debug/nevrotick-observe"
            binary.parent.mkdir(parents=True)
            binary.write_bytes(payload)
            binary.chmod(0o700)
            built.append(binary)
            return command

        report = {}
        with patch.object(VERIFY, "admit_product", return_value=({"schema_version": 2}, identity)), \
                patch.object(VERIFY, "admit_vendor", return_value={}), \
                patch.object(VERIFY, "admit_tools", return_value={}), \
                patch.object(VERIFY, "commands", return_value=[("host-engine-build", ["simulated-owned-build"])]), \
                patch.object(VERIFY, "boundary_control"), \
                patch.object(VERIFY, "sandbox", side_effect=simulated_build), \
                patch.object(VERIFY.ENV, "run", return_value={"exit_code": 0, "failure": None, "output": ""}), \
                patch.object(VERIFY, "summarize_test_counts", return_value={}):
            VERIFY.execute(project, args, report)
        self.assertEqual(report["lanes"][-1]["resource_profile"],
                         {"name": "bootstrap", "cpu_seconds": 90, "wall_seconds": 300})
        self.assertFalse(built[0].exists())
        self.assertTrue((output / "nevrotick-observe").is_file())
        self.assertEqual((output / "nevrotick-observe").read_bytes(), payload)
        self.assertEqual(report["engine_artifact"]["sha256"], digest(payload))

    def test_exchange_commands_require_release_and_ordinary_execution(self):
        rows = dict(VERIFY.commands("portable"))
        self.assertIn("product-tests:ntp-exchange", rows)
        self.assertIn("doctests:ntp-exchange", rows)
        command = rows["optimized-tests:ntp-exchange"]
        self.assertEqual(command[command.index("--cargo-profile") + 1], "release")
        self.assertEqual(command[command.index("--package") + 1], "ntp-exchange")
        self.assertIn("--no-tests=fail", command)

    def test_prior_two_package_results_cannot_hide_missing_numerical_owner(self):
        records = [{"lane": kind + ":" + package, "tests": {"package": package, "executed": 2}}
                   for package in ("nevrotick-ui", "ntp-wire")
                   for kind in ("product-tests", "doctests")]
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.summarize_test_counts(records)

    def test_domain_commands_require_release_and_ordinary_execution(self):
        rows = dict(VERIFY.commands("portable"))
        self.assertIn("product-tests:time-domain", rows)
        self.assertIn("doctests:time-domain", rows)
        command = rows["optimized-tests:time-domain"]
        self.assertEqual(command[command.index("--cargo-profile") + 1], "release")
        self.assertIn("--no-tests=fail", command)

    def test_protocol_package_commands_are_explicit_and_nonempty(self):
        rows = dict(VERIFY.commands("portable"))
        for package in ("nevrotick-ui", "ntp-wire", "time-domain", "ntp-exchange", "time-core"):
            with self.subTest(package=package):
                self.assertIn("--no-tests=fail", rows["product-tests:" + package])
                command = rows["product-tests:" + package]
                self.assertEqual(command[command.index("--package") + 1], package)
                self.assertIn("--doc", rows["doctests:" + package])

    def test_restored_engine_tests_keep_default_twelve_and_ke_six_jobs(self):
        cargo = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
                 "--config", 'source.reviewed.directory="/vendor"']
        for schema, profile in ((2, "default"), (3, "default"), (3, "engine-ke-association")):
            rows = dict(VERIFY.commands("portable", schema_version=schema, profile=profile))
            for kind in ("product-tests", "optimized-tests"):
                expected = [*cargo, "nextest", "run", "--package", "nevrotick-engine"]
                if kind == "optimized-tests":
                    expected += ["--cargo-profile", "release"]
                expected += ["--frozen", "--build-jobs", "12" if profile == "default" else "6", "--lib", "--tests",
                             "--user-config-file", "none", "--no-tests=fail"]
                if profile != "default":
                    expected += ["--features", "nevrotick-engine/ke-association-prototype"]
                with self.subTest(schema=schema, profile=profile, kind=kind):
                    self.assertEqual(rows[kind + ":nevrotick-engine"], expected)
            docs = [*cargo, "test", "--package", "nevrotick-engine", "--frozen", "--jobs",
                    "12" if profile == "default" else "6", "--doc"]
            if profile != "default":
                docs += ["--features", "nevrotick-engine/ke-association-prototype"]
            self.assertEqual(rows["doctests:nevrotick-engine"], docs)

    def test_restored_primary_ui_tests_use_original_six_build_jobs(self):
        """Restore the user-selected pre-upgrade UI build budget without rerunning LLD."""
        expected = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
                    "--config", 'source.reviewed.directory="/vendor"', "nextest", "run", "--package", "nevrotick-ui", "--frozen",
                    "--build-jobs", "6", "--lib", "--tests", "--user-config-file", "none",
                    "--no-tests=fail"]
        for schema, profile in ((2, "default"), (3, "default"), (3, "engine-ke-association")):
            with self.subTest(schema=schema, profile=profile):
                rows = dict(VERIFY.commands("portable", schema_version=schema, profile=profile))
                self.assertEqual(rows["product-tests:nevrotick-ui"], expected)

    def test_ui_build_budget_preserves_other_packages_and_doctest_commands(self):
        for profile in ("default", "engine-ke-association"):
            rows = dict(VERIFY.commands("portable", schema_version=3, profile=profile))
            for package, jobs in (("ntp-wire", "6"), ("time-domain", "6"),
                                  ("time-core", "6"), ("ntp-exchange", "12"),
                                  ("windows-platform", "12"),
                                  ("nevrotick-engine", "6" if profile != "default" else "12")):
                expected = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
                    "--config", 'source.reviewed.directory="/vendor"', "nextest", "run", "--package", package, "--frozen",
                            "--build-jobs", jobs, "--lib", "--tests", "--user-config-file", "none",
                            "--no-tests=fail"]
                if package == "nevrotick-engine" and profile != "default":
                    expected += ["--features", "nevrotick-engine/ke-association-prototype"]
                with self.subTest(profile=profile, package=package):
                    self.assertEqual(rows["product-tests:" + package], expected)
            self.assertEqual(rows["doctests:nevrotick-ui"],
                             ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
                              "--config", 'source.reviewed.directory="/vendor"', "test", "--package", "nevrotick-ui", "--frozen",
                              "--jobs", "12", "--doc"])

    def test_empty_skipped_failed_and_missing_product_reports_are_incomplete(self):
        for content in ("<testsuites/>",
                        '<testsuites><testsuite name="ntp-wire"><testcase><skipped/></testcase></testsuite></testsuites>',
                        '<testsuites><testsuite name="ntp-wire"><testcase><failure/></testcase></testsuite></testsuites>',
                        '<testsuites><testsuite name="nevrotick-ui"><testcase/></testsuite></testsuites>',
                        '<testsuites><testcase/></testsuites>'):
            with self.subTest(content=content):
                self.junit.write_text(content)
                with self.assertRaises(VERIFY.ENV.Incomplete):
                    VERIFY.validate_test_result("product-tests:ntp-wire", "", self.work)
        self.junit.unlink()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "JUnit accounting"):
                VERIFY.validate_test_result("product-tests:ntp-wire", "", self.work)

    def test_doctests_require_execution_and_no_ignored_selection(self):
        self.assertEqual(VERIFY.validate_test_result("doctests:ntp-wire", "test result: ok. 2 passed; 0 failed; 0 ignored;", self.work),
                         {"package": "ntp-wire", "executed": 2})
        for output in ("test result: ok. 0 passed; 0 failed; 0 ignored;",
                       "test result: ok. 1 passed; 0 failed; 1 ignored;", "compiled successfully"):
            with self.subTest(output=output), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.validate_test_result("doctests:ntp-wire", output, self.work)

    def test_windows_row_links_without_attempting_native_execution(self):
        rows = dict(VERIFY.commands("windows"))
        self.assertIn("build", rows["windows-link"])
        self.assertIn("--release", rows["windows-link"])
        self.assertIn("x86_64-pc-windows-msvc", rows["windows-link"])
        self.assertNotIn("run", rows["windows-link"])
        self.assertIn("--bin", rows["windows-link"])

    def windows_release_fixture(
        self, *, ui_resources: tuple[bytes, bytes] | None = None,
        static_imports: dict[str, dict[str, tuple[str, ...]]] | None = None,
    ) -> tuple[Path, Path, dict[str, bytes]]:
        fixture_path = Path(__file__).with_name("test_windows_pe.py")
        spec = importlib.util.spec_from_file_location("windows_export_fixtures", fixture_path)
        fixtures = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(fixtures)
        release = self.work / "target/x86_64-pc-windows-msvc/release"
        release.mkdir(parents=True)
        output = self.work / "export"
        output.mkdir()
        ui_image: bytearray = (fixtures._image(2, pdb_path=r"C:\build\nevrotick_ui.pdb", guid=fixtures._UI_GUID)
                               if ui_resources is None else fixtures._ui_resource_image(*ui_resources))
        observer_image: bytearray = fixtures._image(
            3, pdb_path="nevrotick_observe.pdb", guid=fixtures._OBSERVE_GUID)
        if static_imports is not None:
            ui_image = fixtures.with_import_modules(ui_image, **static_imports["ui"])
            observer_image = fixtures.with_import_modules(observer_image, **static_imports["observe"])
        artifacts: dict[str, bytes] = {
            "nevrotick-ui.exe": bytes(ui_image),
            "nevrotick_ui.pdb": bytes(fixtures._pdb(guid=fixtures._UI_GUID)),
            "nevrotick-observe.exe": bytes(observer_image),
            "nevrotick_observe.pdb": bytes(fixtures._pdb(guid=fixtures._OBSERVE_GUID)),
        }
        for name, payload in artifacts.items():
            (release / name).write_bytes(payload)
        return release, output, artifacts

    def write_linked_ui_fixture(self, release: Path) -> tuple[Path, Path]:
        """Write a matching linked PE, original COFF object and map into build scratch."""
        from test_windows_pe import linked_ui_entry_fixture

        image: Path = release / "nevrotick-ui.exe"
        linked: bytearray
        original_object: bytes
        link_map: str
        linked, original_object, link_map = linked_ui_entry_fixture(bytearray(image.read_bytes()))
        image.write_bytes(linked)
        map_path: Path = self.work / Path(VERIFY.UI_ENTRY_MAP).relative_to("/work")
        map_path.parent.mkdir()
        map_path.write_text(link_map, encoding="utf-8")
        entry_path: Path = self.work / "entry.obj"
        entry_path.write_bytes(original_object)
        return image, entry_path

    def complete_msix_handoff_fixture(self, *, guarded: bool = False, calendar: bool = False,
                                      ke: bool = False) -> Path:
        """Publish the maintained export with checked metadata and controlled PE and PNG bytes."""
        from test_windows_versioninfo import _MANIFEST, record, version_entry_lane, version_link_lane, version_resource

        # The synthetic resource reflects the reviewed prototype metadata and Cargo version.
        ui_strings: dict[str, str] = {
            "CompanyName": "David Osipov",
            "FileDescription": "Fixture-only NevroTick UI-M0 prototype",
            "FileVersion": "0.0.0",
            "InternalName": "nevrotick-ui",
            "OriginalFilename": "nevrotick-ui.exe",
            "ProductName": "NevroTick",
            "ProductVersion": "0.0.0",
            "Comments": "Fixture-only NevroTick UI-M0 prototype",
        }
        ui_fixed: tuple[int, ...] = (0xFEEF04BD, 0x10000, 0, 0, 0, 0, 0x3F, 2, 0x40004, 1, 0, 0, 0)
        fields: tuple[bytes, ...] = tuple(
            record(name, (value + "\0").encode("utf-16-le"), 1) for name, value in ui_strings.items())
        modules: dict[str, dict[str, tuple[str, ...]]] = {
            "ui": {"direct": ("KERNEL32.dll",), "delay": () if guarded else ("USER32.dll",)},
            "observe": {"direct": ("WS2_32.dll",), "delay": ()},
        }
        _, output, _ = self.windows_release_fixture(
            ui_resources=(version_resource(fixed=ui_fixed, fields=fields), _MANIFEST), static_imports=modules)
        output.rmdir()
        generated: Path = self.work / "generated"
        cli: list[str] = [sys.executable, "-I", "-B", str(ROOT / "metadata/pipeline/__main__.py")]
        for action in ("generate", "check"):
            subprocess.run([*cli, action, "--output", str(generated)], cwd=ROOT,
                           check=True, capture_output=True, timeout=10)
        inspection: dict[str, object] = json.loads(subprocess.run(
            [*cli, "inspect-msix", "--output", str(generated)], cwd=ROOT,
            check=True, capture_output=True, timeout=10).stdout)
        authoring: dict[str, bytes] = VERIFY.read_msix_authoring_snapshot(generated, inspection)
        inspection["ui_activation"] = json.loads(authoring["authoring/msix-inputs.json"])["ui_activation"]
        artwork = {name: name.encode() for name in VERIFY.MSIX_BASE_ARTWORK | VERIFY.MSIX_VARIANT_ARTWORK}

        def controlled_pins(pins):
            return {name: (role, size, len(artwork[name]), digest(artwork[name]))
                    for name, (role, size, _, _) in pins.items()}

        self.enterContext(patch.object(VERIFY, "MSIX_BASE_ARTWORK", controlled_pins(VERIFY.MSIX_BASE_ARTWORK)))
        self.enterContext(patch.object(
            VERIFY, "MSIX_VARIANT_ARTWORK", controlled_pins(VERIFY.MSIX_VARIANT_ARTWORK)))
        release = self.work / "target/x86_64-pc-windows-msvc/release"
        records: dict[str, Any] = {
            "dependency_profile": "engine-ke-association" if ke else "default",
            "windows_metadata": {"publication": "acknowledged", "first_check": "passed", "readback": "passed"},
        }
        pe = VERIFY.windows_pe_reader(ROOT)
        entry_path: Path | None = None
        if guarded:
            _, entry_path = self.write_linked_ui_fixture(release)
        lanes: list[dict[str, object]] = [
            {"lane": "ui-metadata-" + action, "command": [
                "python3", "-I", "-B", "metadata/pipeline/__main__.py", action, "--output", "/metadata-output/tree",
            ], "exit_code": 0, "failure": None}
            for action in ("generate", "check")
        ]
        lanes.insert(0, {"lane": "windows-metadata-expectation", "exit_code": 0, "failure": None,
                         "command": ["python3", "-I", "-B", "scripts/windows_versioninfo_expectation.py", "generation"]})
        if guarded:
            lanes.insert(0, version_entry_lane())
        for role, name in (("ui", "nevrotick-ui.exe"), ("observe", "nevrotick-observe.exe")):
            image: Path = release / name
            records[role + "_versioninfo"] = {
                "tools": {mount: {"path": "/original" + mount, "sha256": pin}
                          for mount, (_, pin) in VERIFY.WINDOWS_UI_TOOL_PINS.items()},
                "rc_sha256": digest((generated / "rc" / f"{role}.rc").read_bytes()),
                "res_sha256": digest((role + ".res").encode("ascii")),
                "image_sha256": digest(image.read_bytes()),
                "generation_sha256": inspection["generation_receipt_sha256"],
                "strings": {"OriginalFilename": name},
                "pe_declarations": pe.pe_readback(
                    image, subsystem="gui" if role == "ui" else "console", imports=True),
                "static_imports": {kind: [name.lower() for name in names]
                                   for kind, names in modules[role].items()},
            }
            lanes.append({"lane": f"{role}-versioninfo-expectation", "exit_code": 0, "failure": None,
                          "command": ["python3", "-I", "-B", "scripts/windows_versioninfo_expectation.py", role]})
            for suffix, command in (
                ("compile", ["/tools/llvm/bin/llvm-rc", "/no-preprocess", "/C", "65001", "/FO",
                             "/metadata-build/version.res", "--", "/metadata-input/version.rc"]),
                ("readback", ["/toolchain/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-readobj",
                              "--file-headers", "--coff-resources",
                              "/work/target/x86_64-pc-windows-msvc/release/" + name]),
            ):
                options: list[str] = []
                if suffix == "compile":
                    options = ["--bind", f"/fixture/compiled-{role}", "/metadata-build"]
                else:
                    entry_pin: str | None = (
                        digest(entry_path.read_bytes()) if entry_path is not None and role == "ui" else None
                    )
                    lanes.append(version_link_lane(role, records[role + "_versioninfo"]["res_sha256"],
                                                   entry=entry_pin, ke=ke))
                lanes.append({"lane": f"{role}-versioninfo-{suffix}", "exit_code": 0, "failure": None,
                              "command": command, "sandbox_command": ["/usr/bin/prlimit", *options, "--", *command]})
        records["ui_versioninfo"]["fixed"] = list(ui_fixed)
        records["ui_versioninfo"]["strings"] = ui_strings
        records["ui_versioninfo"]["translation"] = [1033, 1200]
        records["ui_versioninfo"]["execution_manifest"] = {
            "level": "asInvoker", "ui_access": False, "sha256": digest(_MANIFEST),
        }
        if entry_path is not None:
            records["ui_preentry"] = VERIFY.read_ui_entry(
                self.work, ROOT, digest(entry_path.read_bytes()), records["ui_versioninfo"]["image_sha256"],
                entry_object=entry_path)
        if calendar:
            pins: dict[str, str] = {name: digest((ROOT / name).read_bytes())
                                    for name in (*VERIFY.MSIX_CALENDAR_INPUTS, VERIFY.MSIX_CALENDAR_RUST)}
            inspection["calendar_source"] = {"data_revision": 1, "source_sha256": pins.copy()}
            records["source_sha256"] = pins
            lanes.insert(0, {
                "lane": "windows-msix-calendar-source", "exit_code": 0, "failure": None,
                "command": ["python3", "-I", "-B", "tools/leap-data/generate.py", "--check",
                            "--output", "crates/time-domain/src/leap/generated.rs"],
            })
        records["lanes"] = lanes
        VERIFY.export_windows_build(
            self.work, output, source=ROOT,
            report={"msix_assembly_inputs": inspection, "native_windows_execution": "not performed", **records},
            base_artwork=artwork, authoring=authoring, ui_entry_object=entry_path)
        return output

    def run_msix_handoff(self, output: Path, pin: str) -> tuple[int, str, str]:
        """Exercise the independent receipt pin through the maintained CLI readback mode."""
        stdout: io.StringIO = io.StringIO()
        stderr: io.StringIO = io.StringIO()
        with (patch.object(VERIFY, "execute", side_effect=AssertionError("Handoff reader entered build")),
              redirect_stdout(stdout), redirect_stderr(stderr)):
            result: int = VERIFY.main(["--inspect-msix-handoff", str(output), "--handoff-receipt-sha256", pin])
        return result, stdout.getvalue(), stderr.getvalue()

    def test_msix_handoff_marks_every_observed_leaf_and_leaves_all_production_slots_open(self):
        output = self.complete_msix_handoff_fixture()
        pin = digest((output / "verification.json").read_bytes())
        result, stdout, stderr = self.run_msix_handoff(output, pin)
        self.assertEqual((result, stderr), (0, ""))
        observed = json.loads(stdout)
        self.assertEqual(observed["status"], "handoff-verified")
        self.assertFalse(observed["assembly_ready"])
        self.assertIsNone(observed["calendar_source"])
        self.assertIsNone(observed["package_identity"])
        self.assertIsNone(observed["ui_application_id"])
        self.assertEqual(observed["product_dependency_and_resource_closure"], "not-admitted")
        self.assertEqual({role: row["artifact_status"] for role, row in observed["roles"].items()},
                         dict.fromkeys(("ui", "engine", "broker", "helper"), "not-admitted"))
        expected = {
            "verification.json": "private-receipt",
            "nevrotick-ui.exe": "unadmitted-ui-image",
            "nevrotick-observe.exe": "excluded-observe-image",
            "nevrotick_ui.pdb": "private-symbols",
            "nevrotick_observe.pdb": "private-symbols",
            "msix-authoring/receipt.json": "private-authoring",
        }
        self.assertEqual({name: observed["files"][name]["disposition"] for name in expected}, expected)
        self.assertEqual(sum(row["disposition"] == "unadmitted-artwork" for row in observed["files"].values()), 51)
        self.assertEqual(set(observed["files"]), {file.relative_to(output).as_posix()
                                                 for file in output.rglob("*") if file.is_file()})
        for name, row in observed["files"].items():
            content = (output / name).read_bytes()
            self.assertEqual((row["bytes"], row["sha256"]), (len(content), digest(content)))

    def test_msix_handoff_rechecks_calendar_source_against_the_local_files(self) -> None:
        output: Path = self.complete_msix_handoff_fixture(calendar=True)
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        healthy: dict = json.loads(original)
        report: dict = VERIFY.inspect_msix_handoff(ROOT, output, digest(original))
        self.assertEqual(report["calendar_source"], healthy["msix_assembly_inputs"]["calendar_source"])
        self.assertFalse(report["assembly_ready"])
        self.assertFalse(any(name.endswith((".rs", ".py", ".list")) for name in report["files"]))

        for fault in ("revision", "missing claim", "missing input", "coherent false pin",
                      "missing generation check", "wrong generation target", "failed check", "stripped claim and pins"):
            with self.subTest(fault=fault):
                changed: dict = json.loads(original)
                assembly: dict = changed["msix_assembly_inputs"]
                calendar: dict = assembly["calendar_source"]
                if fault == "revision":
                    calendar["data_revision"] = True
                elif fault == "missing claim":
                    del assembly["calendar_source"]
                elif fault == "missing input":
                    del changed["source_sha256"][VERIFY.MSIX_CALENDAR_GENERATOR]
                elif fault == "coherent false pin":
                    for source_map in (changed["source_sha256"], calendar["source_sha256"]):
                        source_map[VERIFY.MSIX_CALENDAR_RUST] = "0" * 64
                elif fault == "missing generation check":
                    del changed["lanes"][0]
                elif fault == "wrong generation target":
                    changed["lanes"][0]["command"][-1] = "tools/leap-data/generated-data.rs"
                elif fault == "failed check":
                    changed["lanes"][0]["exit_code"] = 1
                else:
                    del assembly["calendar_source"]
                    del changed["source_sha256"]
                raw: bytes = json.dumps(changed).encode("utf-8")
                receipt.write_bytes(raw)
                result, stdout, stderr = self.run_msix_handoff(output, digest(raw))
                self.assertEqual((result, stdout), (1, ""))
                self.assertIn("calendar source", stderr)

        receipt.write_bytes(original)
        self.assertEqual(VERIFY.inspect_msix_handoff(ROOT, output, digest(original)), report)

    def test_windows_ui_build_readback_checks_the_original_object_and_linked_instructions(self) -> None:
        release, _, _ = self.windows_release_fixture()
        image, entry_object = self.write_linked_ui_fixture(release)
        original_image: bytes = image.read_bytes()
        original_object: bytes = entry_object.read_bytes()
        object_pin: str = digest(original_object)
        image_pin: str = digest(original_image)
        healthy: dict[str, object] = VERIFY.read_ui_entry(
            self.work, ROOT, object_pin, image_pin, entry_object=entry_object)
        self.assertEqual((healthy["object_sha256"], healthy["image_sha256"]), (object_pin, image_pin))

        entry_object.write_bytes(original_object + b"changed")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, r"(?i)object.*(?:changed|digest|differs)"):
            VERIFY.read_ui_entry(self.work, ROOT, object_pin, image_pin, entry_object=entry_object)
        entry_object.write_bytes(original_object)

        changed: bytearray = bytearray(original_image)
        # The fixture's non-relocated ExitProcess status immediate is 50.
        self.assertEqual(changed[0x3BE], 50)
        changed[0x3BE] = 51
        image.write_bytes(changed)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, r"(?i)(?:instruction|relocat).*(?:differ|match)"):
            VERIFY.read_ui_entry(self.work, ROOT, object_pin, digest(changed), entry_object=entry_object)
        image.write_bytes(original_image)
        self.assertEqual(VERIFY.read_ui_entry(
            self.work, ROOT, object_pin, image_pin, entry_object=entry_object), healthy)

    def test_msix_handoff_retains_guarded_ui_map_and_object_after_scratch_retires(self) -> None:
        output: Path = self.complete_msix_handoff_fixture(guarded=True)
        source_map: Path = self.work / Path(VERIFY.UI_ENTRY_MAP).relative_to("/work")
        map_bytes: bytes = source_map.read_bytes()
        source_object: Path = self.work / "entry.obj"
        object_bytes: bytes = source_object.read_bytes()
        source_map.unlink()
        source_object.unlink()
        sidecar: Path = output / source_map.name
        self.assertEqual(sidecar.read_bytes(), map_bytes)
        object_sidecar: Path = output / "nevrotick-ui-entry.obj"
        self.assertTrue(object_sidecar.is_file(), "the complete guarded handoff must retain the compiler object")
        self.assertEqual(object_sidecar.read_bytes(), object_bytes)
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        pin: str = digest(original)
        result: int
        stdout: str
        stderr: str
        result, stdout, stderr = self.run_msix_handoff(output, pin)
        self.assertEqual((result, stderr), (0, ""))
        self.assertEqual(json.loads(stdout)["files"][sidecar.name], {
            "disposition": "private-ui-link-map", "bytes": len(map_bytes), "sha256": digest(map_bytes),
        })
        self.assertEqual(json.loads(stdout)["files"][object_sidecar.name], {
            "disposition": "private-ui-entry-object", "bytes": len(object_bytes), "sha256": digest(object_bytes),
        })
        sidecar.write_bytes(map_bytes.replace(b"exe_main.obj", b"bad_main.obj"))
        result, stdout, stderr = self.run_msix_handoff(output, pin)
        self.assertEqual((result, stdout), (1, ""))
        self.assertIn("Windows UI baseline link evidence differs", stderr)
        crossed: bytes = map_bytes.replace(b"00000188 mainCRTStartup 0000000140001188",
                                           b"0000019c mainCRTStartup 000000014000119c")
        self.assertNotEqual(crossed, map_bytes)
        sidecar.write_bytes(crossed)
        report: dict[str, Any] = json.loads(original)
        report["ui_preentry"]["map_sha256"] = digest(crossed)
        receipt.write_text(json.dumps(report), encoding="utf-8")
        result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
        self.assertEqual((result, stdout), (1, ""))
        self.assertIn("Linked UI CRT transfer target differs", stderr)
        sidecar.write_bytes(map_bytes)
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, pin)[0], 0)

    def test_msix_handoff_requires_the_declared_ui_object_and_reads_historical_map_only(self) -> None:
        output: Path = self.complete_msix_handoff_fixture(guarded=True)
        sidecar: Path = output / "nevrotick-ui-entry.obj"
        object_bytes: bytes = sidecar.read_bytes()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        pin: str = digest(original)
        result: int
        stdout: str
        stderr: str

        sidecar.write_bytes(object_bytes + b"changed")
        result, stdout, stderr = self.run_msix_handoff(output, pin)
        self.assertEqual((result, stdout), (1, ""))
        self.assertIn("Windows UI entry object differs from the checked link", stderr)

        sidecar.write_bytes(object_bytes)
        wrong_route: dict[str, Any] = json.loads(original)
        wrong_route["ui_preentry"]["object_artifact"] = "nested/nevrotick-ui-entry.obj"
        receipt.write_text(json.dumps(wrong_route), encoding="utf-8")
        result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
        self.assertEqual((result, stdout), (1, ""))
        self.assertIn("UI entry object or link map artifact differs", stderr)

        sidecar.unlink()
        receipt.write_bytes(original)
        result, stdout, stderr = self.run_msix_handoff(output, pin)
        self.assertEqual((result, stdout), (1, ""))
        self.assertIn("inventory", stderr.lower())

        report: dict[str, Any] = json.loads(original)
        del report["ui_preentry"]["object_artifact"]
        receipt.write_text(json.dumps(report), encoding="utf-8")
        historical: bytes = receipt.read_bytes()
        historical_pin: str = digest(historical)
        result, stdout, stderr = self.run_msix_handoff(output, historical_pin)
        self.assertEqual((result, stderr), (0, ""))
        files: dict[str, Any] = json.loads(stdout)["files"]
        self.assertEqual(files["nevrotick-ui-entry.map"]["disposition"], "private-ui-link-map")
        self.assertNotIn(sidecar.name, files)

        # A complete guarded export must actually supply the map. Removing
        # both declarations and both leaves cannot turn it into an ordinary UI.
        map_path: Path = output / "nevrotick-ui-entry.map"
        map_bytes: bytes = map_path.read_bytes()
        map_path.unlink()
        del report["ui_preentry"]["map_artifact"]
        receipt.write_text(json.dumps(report), encoding="utf-8")
        result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
        self.assertEqual((result, stdout), (1, ""))
        self.assertIn("UI link map artifact differs", stderr)
        map_path.write_bytes(map_bytes)
        receipt.write_bytes(historical)

        sidecar.write_bytes(object_bytes)
        result, stdout, stderr = self.run_msix_handoff(output, historical_pin)
        self.assertEqual((result, stdout), (1, ""))
        self.assertIn("inventory", stderr.lower())
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, pin)[0], 0)

    def test_msix_handoff_refuses_repinning_a_ui_image_with_changed_entry_code(self) -> None:
        output: Path = self.complete_msix_handoff_fixture(guarded=True)
        receipt: Path = output / "verification.json"
        original_receipt: bytes = receipt.read_bytes()
        image: Path = output / "nevrotick-ui.exe"
        original_image: bytes = image.read_bytes()
        result: int
        stdout: str
        stderr: str
        for position, initial, replacement, reason in (
            (0x3BE, 50, 51, "Linked UI entry instructions differ from the COFF object"),
            (0x38B, 0x28, 0x20, "UI CRT startup instructions differ"),
        ):
            with self.subTest(position=position):
                changed: bytearray = bytearray(original_image)
                self.assertEqual(changed[position], initial)
                changed[position] = replacement
                image.write_bytes(changed)
                changed_pin: str = digest(changed)
                report: dict[str, Any] = json.loads(original_receipt)
                report["artifact"]["sha256"] = changed_pin
                report["ui_versioninfo"]["image_sha256"] = changed_pin
                report["ui_versioninfo"]["pe_declarations"]["image_sha256"] = changed_pin
                report["ui_preentry"]["image_sha256"] = changed_pin
                receipt.write_text(json.dumps(report), encoding="utf-8")
                result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
                self.assertEqual((result, stdout), (1, ""))
                self.assertIn(reason, stderr)

        image.write_bytes(original_image)
        receipt.write_bytes(original_receipt)
        self.assertEqual(self.run_msix_handoff(output, digest(original_receipt))[0], 0)

    def test_windows_publication_refuses_missing_or_changed_ui_object_before_handoff(self) -> None:
        release: Path
        output: Path
        release, output, _ = self.windows_release_fixture()
        output.rmdir()
        image: Path
        object_path: Path
        image, object_path = self.write_linked_ui_fixture(release)
        entry: dict[str, object] = VERIFY.read_ui_entry(
            self.work, ROOT, digest(object_path.read_bytes()), digest(image.read_bytes()), entry_object=object_path)
        report: dict[str, Any] = {"msix_assembly_inputs": {}, "ui_preentry": entry}
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "requires the original UI entry object"):
            VERIFY.export_windows_build(self.work, output, source=ROOT, report=report,
                                        base_artwork={}, authoring={})
        object_path.write_bytes(object_path.read_bytes() + b"changed after linking")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI entry object differs from the checked link"):
            VERIFY.export_windows_build(self.work, output, source=ROOT, report=report,
                                        base_artwork={}, authoring={}, ui_entry_object=object_path)
        self.assertFalse(output.exists())
        self.assertEqual(list(self.work.glob(".windows-export-*")), [])

    def test_windows_publication_refuses_a_changed_guarded_ui_map_or_image(self) -> None:
        release: Path
        output: Path
        artifacts: dict[str, bytes]
        release, output, artifacts = self.windows_release_fixture()
        output.rmdir()
        original: bytes = b"checked map bytes\n"
        map_path: Path = self.work / Path(VERIFY.UI_ENTRY_MAP).relative_to("/work")
        map_path.parent.mkdir()
        map_path.write_bytes(original + b"changed")
        entry: dict[str, str] = {"map_sha256": digest(original),
                                 "image_sha256": digest(artifacts["nevrotick-ui.exe"])}
        report: dict[str, object] = {"status": "incomplete", "ui_preentry": entry}
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Windows UI baseline link evidence differs"):
            VERIFY.export_windows_build(self.work, output, source=ROOT, report=report,
                                        base_artwork=None, authoring=None)
        map_path.write_bytes(original)
        entry["image_sha256"] = digest(artifacts["nevrotick-observe.exe"])
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Windows UI baseline link evidence differs"):
            VERIFY.export_windows_build(self.work, output, source=ROOT, report=report,
                                        base_artwork=None, authoring=None)
        self.assertFalse(output.exists())
        self.assertEqual(list(self.work.glob(".windows-export-*")), [])

    def test_msix_handoff_requires_original_metadata_success(self) -> None:
        """A later successful readback cannot repair the original publication or first check."""
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        pin: str = digest(original)
        healthy: tuple[int, str, str] = self.run_msix_handoff(output, pin)
        self.assertEqual(healthy[0], 0, healthy[2])
        changes: tuple[tuple[str, object], ...] = (
            ("publication", "uncertain"), ("publication", "acknowledged-report-lost"),
            ("first_check", "failed"), ("first_check", "not-run"), ("first_check", True),
            ("readback", "failed"), ("recovery_id", "private-marker"),
        )
        for field, value in changes:
            with self.subTest(field=field, value=value):
                report: dict[str, object] = json.loads(original)
                state: object = report["windows_metadata"]
                if type(state) is not dict:
                    self.fail("expected the original Windows metadata outcomes")
                state[field] = value
                raw: bytes = json.dumps(report).encode()
                receipt.write_bytes(raw)
                result: tuple[int, str, str] = self.run_msix_handoff(output, digest(raw))
                self.assertEqual(result[:2], (1, ""))
                self.assertIn("version metadata evidence differs", result[2])
                self.assertNotIn("private-marker", result[2])
        for fault in ("no generation", "no check", "duplicate", "reversed", "after compile",
                      "lost report", "failed", "wrong command", "boolean", "reconciled", "private dispatch"):
            with self.subTest(metadata=fault):
                report = json.loads(original)
                rows: list[dict[str, object]] = report["lanes"]
                generation, check = rows[1:3]
                if fault == "no generation":
                    rows.remove(generation)
                elif fault == "no check":
                    rows.remove(check)
                elif fault == "duplicate":
                    rows.append(check)
                elif fault == "reversed":
                    rows[1:3] = [check, generation]
                elif fault == "after compile":
                    rows.remove(check)
                    rows.append(check)
                elif fault == "lost report":
                    generation["exit_code"] = 4
                elif fault == "failed":
                    check["failure"] = "metadata report refused"
                elif fault == "wrong command":
                    check["command"] = generation["command"]
                elif fault == "boolean":
                    check["exit_code"] = False
                elif fault == "reconciled":
                    rows.append({**check, "lane": "ui-metadata-reconcile"})
                else:
                    check["sandbox_command"] = ["private-marker"]
                raw = json.dumps(report).encode()
                receipt.write_bytes(raw)
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "version command evidence differs"):
                    VERIFY.inspect_msix_handoff(ROOT, output, digest(raw))
        report = json.loads(original)
        del report["windows_metadata"]
        raw = json.dumps(report).encode()
        receipt.write_bytes(raw)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "version metadata evidence differs"):
            VERIFY.inspect_msix_handoff(ROOT, output, digest(raw))
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, pin), healthy)

    def test_msix_handoff_binds_version_sources_to_generation(self) -> None:
        """Repin each changed receipt through the real handoff while keeping the images intact."""
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        source: Path = output / "msix-authoring/receipt.json"
        original: bytes = receipt.read_bytes()
        generated: bytes = source.read_bytes()
        pin: str = digest(original)
        healthy: tuple[int, str, str] = self.run_msix_handoff(output, pin)
        self.assertEqual(healthy[0], 0, healthy[2])
        for role, other in (("ui", "observe"), ("observe", "ui")):
            for fault in ("wrong pin", "crossed", "missing pin", "null pin", "missing row", "renamed",
                          "duplicate", "conflicting duplicate", "changed row", "malformed pair", "bad size"):
                with self.subTest(role=role, fault=fault):
                    report: dict[str, Any] = json.loads(original)
                    version: dict[str, object] = report[role + "_versioninfo"]
                    inventory: dict[str, Any] = json.loads(generated)
                    rows: list[dict[str, object]] = inventory["files"]
                    row: dict[str, object] = next(item for item in rows if item["path"] == f"rc/{role}.rc")
                    self.assertEqual(version["rc_sha256"], row["sha256"])
                    if fault == "wrong pin":
                        version["rc_sha256"] = "0" * 64
                    elif fault == "crossed":
                        version["rc_sha256"] = report[other + "_versioninfo"]["rc_sha256"]
                    elif fault == "missing pin":
                        del version["rc_sha256"]
                    elif fault == "null pin":
                        version["rc_sha256"] = None
                    elif fault == "missing row":
                        rows.remove(row)
                    elif fault == "renamed":
                        row["path"] = f"RC/{role}.rc"
                    elif fault == "duplicate":
                        rows.append(row.copy())
                    elif fault == "conflicting duplicate":
                        rows.insert(0, {**row, "sha256": "1" * 64})
                    elif fault == "changed row":
                        row["sha256"] = "2" * 64
                    elif fault == "malformed pair":
                        row["sha256"] = version["rc_sha256"] = "A" * 64
                    else:
                        row["bytes"] = True
                    if inventory != json.loads(generated):
                        self.repin_msix_generation(source, inventory, report)
                    raw: bytes = json.dumps(report).encode()
                    receipt.write_bytes(raw)
                    result: tuple[int, str, str] = self.run_msix_handoff(output, digest(raw))
                    self.assertEqual(result[:2], (1, ""))
                    self.assertIn("version source evidence differs", result[2])
                source.write_bytes(generated)
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, pin), healthy)

    def test_msix_handoff_requires_current_tools_for_each_role(self) -> None:
        """Keep original PE bytes while independently changing the evidence and the local policy."""
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        pin: str = digest(original)
        healthy: tuple[int, str, str] = self.run_msix_handoff(output, pin)
        self.assertEqual(healthy[0], 0, healthy[2])
        rc: str = "/tools/llvm/bin/llvm-rc"
        self.assertEqual(len(VERIFY.WINDOWS_UI_TOOL_PINS), 5)

        def refused(data: bytes, role: str) -> None:
            """Recompute the receipt pin so a digest mismatch cannot mask the selected failure."""
            receipt.write_bytes(data)
            code: int
            stdout: str
            stderr: str
            code, stdout, stderr = self.run_msix_handoff(output, digest(data))
            self.assertEqual((code, stdout), (1, ""))
            self.assertIn(f"Windows {role} version tool evidence differs.", stderr)

        for role in ("ui", "observe"):
            for mount in VERIFY.WINDOWS_UI_TOOL_PINS:
                with self.subTest(role=role, mount=mount):
                    report: dict[str, Any] = json.loads(original)
                    report[role + "_versioninfo"]["tools"][mount]["sha256"] = "0" * 64
                    refused(json.dumps(report).encode(), role)
        for fault in ("missing", "four tools", "extra", "extra field", "bad path", "matching wrong pins"):
            with self.subTest(fault=fault):
                report = json.loads(original)
                tools: dict[str, dict[str, object]] = report["ui_versioninfo"]["tools"]
                if fault == "missing":
                    del report["ui_versioninfo"]["tools"]
                elif fault == "four tools":
                    del tools[VERIFY.LINKER_LLVM]
                elif fault == "extra":
                    tools["/other/compiler"] = tools[rc]
                elif fault == "extra field":
                    tools[rc]["unexpected"] = True
                elif fault == "bad path":
                    tools[rc]["path"] = True
                else:
                    tools[rc]["sha256"] = report["observe_versioninfo"]["tools"][rc]["sha256"] = "1" * 64
                refused(json.dumps(report).encode(), "ui")
        for label in ("relative/llvm-rc", "/", "/llvm\0-rc", "/" + "x" * 4096):
            with self.subTest(path_length=len(label)):
                report = json.loads(original)
                report["ui_versioninfo"]["tools"][rc]["path"] = label
                refused(json.dumps(report).encode(), "ui")

        # The absolute path is a bounded provenance label. It need not exist here.
        report = json.loads(original)
        report["ui_versioninfo"]["tools"][rc]["path"] = "/" + "x" * 4095
        accepted: bytes = json.dumps(report).encode()
        receipt.write_bytes(accepted)
        code: int
        stderr: str
        code, _, stderr = self.run_msix_handoff(output, digest(accepted))
        self.assertEqual((code, stderr), (0, ""))
        with patch.dict(VERIFY.WINDOWS_UI_TOOL_PINS, {rc: (202112, "1" * 64)}):
            refused(original, "ui")
        self.assertEqual(self.run_msix_handoff(output, pin), healthy)

    def test_msix_handoff_requires_independent_predictions(self) -> None:
        """No later compile or readback can replace an original isolated expectation."""
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        for label in ("windows-metadata-expectation", "ui-versioninfo-expectation", "observe-versioninfo-expectation"):
            for change in ("omit", "repeat", "late", "cross", "failure", "extra dispatch"):
                with self.subTest(label=label, change=change):
                    report: dict[str, Any] = json.loads(original)
                    lanes: list[dict[str, Any]] = report["lanes"]
                    prediction: dict[str, Any] = next(row for row in lanes if row["lane"] == label)
                    if change == "omit":
                        lanes.remove(prediction)
                    elif change == "repeat":
                        lanes.append(prediction)
                    elif change == "late":
                        lanes.remove(prediction)
                        lanes.append(prediction)
                    elif change == "cross":
                        prediction["command"][-1] = "observe" if label.startswith("ui-") else "ui"
                    elif change == "extra dispatch":
                        prediction["sandbox_command"] = ["private-marker"]
                    else:
                        prediction["exit_code"] = 1
                    raw: bytes = json.dumps(report).encode()
                    receipt.write_bytes(raw)
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "version command evidence differs"):
                        VERIFY.inspect_msix_handoff(ROOT, output, digest(raw))
        receipt.write_bytes(original)
        self.assertFalse(VERIFY.inspect_msix_handoff(ROOT, output, digest(original))["assembly_ready"])

    def test_msix_handoff_refuses_protected_commands_repeated_under_other_labels(self) -> None:
        """The two real resource compilations can share argv. Each earlier result has one owner."""
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        labels: tuple[str, ...] = (
            "windows-metadata-expectation", "ui-metadata-generate", "ui-metadata-check",
            "ui-versioninfo-expectation", "observe-versioninfo-expectation",
        )
        original_lanes: list[dict[str, Any]] = json.loads(original)["lanes"]
        compilations = [row for row in original_lanes if row["lane"].endswith("-versioninfo-compile")]
        self.assertEqual([row["lane"] for row in compilations],
                         ["ui-versioninfo-compile", "observe-versioninfo-compile"])
        self.assertEqual(compilations[0]["command"], compilations[1]["command"])
        healthy: tuple[int, str, str] = self.run_msix_handoff(output, digest(original))
        self.assertEqual((healthy[0], healthy[2]), (0, ""))
        for label in labels:
            with self.subTest(duplicated_label=label):
                report: dict[str, Any] = json.loads(original)
                lanes: list[dict[str, Any]] = report["lanes"]
                repeated: dict[str, Any] = next(row for row in lanes if row["lane"] == label)
                lanes.append({**repeated, "lane": "additional-build-step"})
                raw: bytes = json.dumps(report).encode()
                receipt.write_bytes(raw)
                status, stdout, stderr = self.run_msix_handoff(output, digest(raw))
                self.assertEqual((status, stdout), (1, ""))
                self.assertIn("version command evidence differs", stderr)
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, digest(original)), healthy)

    def test_msix_handoff_cli_retains_artwork_refusal_and_close_diagnostic(self) -> None:
        """Exercise the actual artwork reader after the first handoff inventory."""
        output: Path = self.complete_msix_handoff_fixture()
        pin: str = digest((output / "verification.json").read_bytes())
        assets: os.stat_result = (output / "msix-inputs/Assets").stat()
        original_scandir = os.scandir
        original_close = os.close
        for scan_fails, close_fails in ((False, False), (True, False), (False, True), (True, True)):
            with self.subTest(scan_fails=scan_fails, close_fails=close_fails):
                scans: int = 0
                selected: int | None = None
                selected_closes: int = 0

                def scandir(directory):
                    nonlocal scans, selected
                    if type(directory) is int and os.path.samestat(os.fstat(directory), assets):
                        scans += 1
                        if scans == 2:
                            selected = directory
                            if scan_fails:
                                raise OSError(f"private enumeration failure in {output}")
                    return original_scandir(directory)

                def close(descriptor: int) -> None:
                    nonlocal selected, selected_closes
                    if descriptor == selected:
                        selected_closes += 1
                        if not (scan_fails or close_fails):
                            selected = None
                        original_close(descriptor)
                        if close_fails:
                            raise OSError(f"private close failure in {output}")
                    else:
                        original_close(descriptor)

                with (patch.object(VERIFY.os, "scandir", side_effect=scandir),
                      patch.object(VERIFY.os, "close", side_effect=close)):
                    status, stdout, stderr = self.run_msix_handoff(output, pin)
                self.assertEqual(selected_closes, 1)
                if not (scan_fails or close_fails):
                    self.assertEqual((status, stderr), (0, ""))
                    self.assertEqual(json.loads(stdout)["status"], "handoff-verified")
                    continue
                self.assertEqual((status, stdout), (1, ""))
                expected: list[str] = []
                if scan_fails:
                    expected.append("INCOMPLETE: Windows MSIX artwork differs from the selected input set.")
                if close_fails:
                    expected.append("INCOMPLETE: MSIX handoff directory close failed.")
                self.assertEqual(stderr.splitlines(), expected)
                self.assertNotIn(str(output), stderr)

    def test_handoff_close_preserves_primary_and_refuses_lost_release(self) -> None:
        """A failed close after actual release must not mask the inspection result or be retried."""
        output: Path = self.complete_msix_handoff_fixture()
        pin: str = digest((output / "verification.json").read_bytes())
        original_close: Callable[[int], None] = os.close
        for refuse in (False, True):
            with self.subTest(refusal=refuse):
                descriptor: int = os.open(output, os.O_RDONLY | os.O_DIRECTORY)
                primary: RuntimeError = VERIFY.ENV.Incomplete("original inventory refusal")
                def release(selected: int) -> None:
                    """Consume the held descriptor before reporting the late close error."""
                    original_close(selected)
                    raise OSError("private")

                with patch.object(VERIFY.os, "open", return_value=descriptor), \
                     patch.object(VERIFY, "_read_msix_handoff_export", side_effect=primary if refuse else None), \
                     patch.object(VERIFY.os, "close", side_effect=release) as close:
                    with self.assertRaises(VERIFY.ENV.Incomplete) as observed:
                        VERIFY.inspect_msix_handoff(ROOT, output, pin)
                close.assert_called_once_with(descriptor)
                if refuse:
                    self.assertIs(observed.exception, primary)
                    self.assertEqual(primary.__notes__, ["MSIX handoff directory close failed."])
                else:
                    self.assertEqual(str(observed.exception), "MSIX handoff directory close failed.")

    def test_handoff_inventory_retains_nested_refusal_on_release_failure(self) -> None:
        """A nested directory release must preserve the actual missing-file refusal."""
        output: Path = self.complete_msix_handoff_fixture()
        descriptor: int = os.open(output, os.O_DIRECTORY | os.O_RDONLY)
        original_close: Callable[[int], None] = os.close

        def release(child: int) -> None:
            """The descriptor has already been released when close reports an error."""
            original_close(child)
            raise OSError("private")

        try:
            with patch.object(VERIFY.os, "close", side_effect=release) as close:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Unexpected Windows MSIX") as observed:
                    VERIFY._msix_handoff_inventory(descriptor, {"missing"})
            close.assert_called_once()
            self.assertEqual(observed.exception.__notes__, ["MSIX handoff directory close failed."])
        finally:
            original_close(descriptor)

    def test_version_selection_requires_original_compiler_output_and_both_diagnostic_links(self) -> None:
        """Also exercise the single-role consumer on guarded historical receipts."""
        output: Path = self.complete_msix_handoff_fixture(guarded=True)
        report: dict[str, Any] = json.loads((output / "verification.json").read_bytes())
        lanes: dict[str, _VersionCommandFixture] = {row["lane"]: row for row in report["lanes"]}
        for name in ("windows-link", "windows-engine-link"):
            link: _VersionCommandFixture = lanes[name]
            for args in (link["command"], link["sandbox_command"]):
                pos: int = args.index("--", args.index("cargo"))
                args[pos:pos] = ["--message-format=json", "--quiet"]
        for role, other in (("ui", "windows-engine-link"), ("observe", "windows-link")):
            VERIFY.check_version_tool_receipt(report, role)
            original: list[str] = lanes[other]["command"]
            with self.subTest(role=role, fault="truncated sibling"):
                lanes[other]["command"] = ["--message-format=json"]
                with self.assertRaisesRegex(ValueError, "version"):
                    VERIFY.check_version_tool_receipt(report, role)
            lanes[other]["command"] = original
            compiler: list[str] = lanes[role + "-versioninfo-compile"]["sandbox_command"]
            end: int = compiler.index("--")
            for target in ("/metadata-build/version.res", "/./metadata-build/version.res"):
                with self.subTest(role=role, fault="overlaid compiler output", target=target):
                    compiler[end:end] = ["--bind", "/other/output", target]
                    with self.assertRaisesRegex(ValueError, "version"):
                        VERIFY.check_version_tool_receipt(report, role)
                del compiler[end:end + 3]
            link: list[str] = lanes["windows-link" if role == "ui" else "windows-engine-link"]["sandbox_command"]
            with self.subTest(role=role, fault="aliased protected link mount"):
                link[1:1] = ["--bind", "/other/output", "/work//metadata"]
                with self.assertRaisesRegex(ValueError, "version link evidence differs"):
                    VERIFY.check_version_tool_receipt(report, role)
            del link[1:4]
            VERIFY.check_version_tool_receipt(report, role)

    def test_default_handoff_binds_the_entry_compile_and_unique_role_commands(self) -> None:
        self.check_guarded_version_commands(ke=False)

    def test_ke_handoff_binds_the_entry_compile_and_unique_role_commands(self) -> None:
        self.check_guarded_version_commands(ke=True)

    def test_default_handoff_checks_relative_tools_and_sibling_readback(self) -> None:
        self.check_relative_tools_and_sibling_readback(ke=False)

    def test_ke_handoff_checks_relative_tools_and_sibling_readback(self) -> None:
        self.check_relative_tools_and_sibling_readback(ke=True)

    def check_relative_tools_and_sibling_readback(self, *, ke: bool) -> None:
        """Observe the same command from the producer's directory in both receipt vectors."""
        with patch.object(VERIFY.ENV.shutil, "which", side_effect=["/usr/bin/bwrap", "/usr/bin/prlimit"]):
            producer: list[str] = VERIFY.sandbox(Path("/fixture/toolchain"), Path("/fixture/work"),
                                                ROOT, Path("/fixture/vendor"), ["fixture"], None)
        self.assertEqual(producer[producer.index("--chdir") + 1], "/work/fixture")
        self.assertEqual(VERIFY.PRODUCT_SOURCE_MOUNT, "/work/fixture")
        output: Path = self.complete_msix_handoff_fixture(guarded=True, ke=ke)
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        healthy: tuple[int, str, str] = self.run_msix_handoff(output, digest(original))
        self.assertEqual((healthy[0], healthy[2]), (0, ""))
        self.assertIs(json.loads(healthy[1])["assembly_ready"], False)

        def refused(report: dict[str, Any], role: str, diagnostic_role: str) -> None:
            """Exercise the standalone role and the combined handoff independently."""
            expected: str = f"Windows {diagnostic_role} version command evidence differs."
            with self.subTest(consumer="role"):
                with self.assertRaises(ValueError) as refusal:
                    VERIFY.check_version_tool_receipt(report, role)
                self.assertEqual(str(refusal.exception), expected)
            with self.subTest(consumer="handoff"):
                raw: bytes = json.dumps(report).encode()
                receipt.write_bytes(raw)
                status: int
                stdout: str
                stderr: str
                status, stdout, stderr = self.run_msix_handoff(output, digest(raw))
                self.assertEqual((status, stdout), (1, ""), stderr)
                self.assertIn("version command evidence differs.", stderr)
                self.assertNotIn("/fixture/", stderr)

        role: str
        label: str
        vector: str
        for role in ("ui", "observe"):
            labels: tuple[str, ...] = (f"{role}-versioninfo-compile", f"{role}-versioninfo-readback")
            if role == "ui":
                labels += ("ui-baseline-entry-compile",)
            for label in labels:
                for vector in ("both", "command", "dispatch"):
                    with self.subTest(role=role, label=label, vector=vector):
                        report: dict[str, Any] = json.loads(original)
                        row: _VersionCommandFixture = next(item for item in report["lanes"] if item["lane"] == label)
                        command: list[str] = row["command"].copy()
                        if label.endswith("versioninfo-compile"):
                            command[command.index("65001")] = "1252"
                        elif label.endswith("readback"):
                            command[1], command[2] = command[2], command[1]
                        else:
                            command[command.index("-O2")] = "-O1"
                        # Two traversals from /work/fixture return to the sandbox root.
                        command[0] = "../.." + command[0]
                        actual: list[str] = row["sandbox_command"][:-len(row["command"])] + command
                        report["lanes"].append({
                            **row, "lane": "additional-version-operation",
                            "command": ["unrelated"] if vector == "dispatch" else command,
                            "sandbox_command": ["/fixture/runner", "--", "unrelated"] if vector == "command" else actual,
                        })
                        refused(report, role, role)

            other: str = "observe" if role == "ui" else "ui"
            with self.subTest(role=role, sibling=other):
                report = json.loads(original)
                rows: dict[str, _VersionCommandFixture] = {item["lane"]: item for item in report["lanes"]}
                sibling: _VersionCommandFixture = rows[f"{other}-versioninfo-readback"]
                selected: _VersionCommandFixture = rows[f"{role}-versioninfo-readback"]
                sibling["sandbox_command"].append(selected["command"][-1])
                # The unchanged sibling declaration names only its own image.
                refused(report, role, other)
            with self.subTest(role=role, sibling=other, dispatch="one image, different flags"):
                report = json.loads(original)
                sibling = next(item for item in report["lanes"] if item["lane"] == f"{other}-versioninfo-readback")
                command = sibling["command"].copy()
                command[1], command[2] = command[2], command[1]
                sibling["sandbox_command"] = sibling["sandbox_command"][:-len(command)] + command
                refused(report, role, other)

        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, digest(original)), healthy)
        restored: dict[str, Any] = json.loads(original)
        for role in ("ui", "observe"):
            VERIFY.check_version_tool_receipt(restored, role)

    def check_guarded_version_commands(self, *, ke: bool) -> None:
        """Change one recorded fact per new pin, keeping the linked PE, map and object intact."""
        output: Path = self.complete_msix_handoff_fixture(guarded=True, ke=ke)
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        healthy: tuple[int, str, str] = self.run_msix_handoff(output, digest(original))
        self.assertEqual((healthy[0], healthy[2]), (0, ""))
        self.assertFalse(json.loads(healthy[1])["assembly_ready"])

        # Other inspections can use the same admitted tool and image without
        # reading VERSIONINFO a second time.
        inspected: dict[str, Any] = json.loads(original)
        for role in ("ui", "observe"):
            reader: _VersionCommandFixture = next(
                row for row in inspected["lanes"] if row["lane"] == f"{role}-versioninfo-readback")
            command: list[str] = [reader["command"][0], "--coff-imports", reader["command"][-1]]
            inspected["lanes"].append({**reader, "lane": f"{role}-static-import-readback", "command": command,
                                      "sandbox_command": ["/fixture/runner", "--", *command]})
        entry: _VersionCommandFixture = next(
            row for row in inspected["lanes"] if row["lane"] == VERIFY.UI_ENTRY_COMPILE_LANE)
        control: list[str] = [*VERIFY.UI_ENTRY_FLAGS, "--target=" + VERIFY.HOST_TARGET,
                              "/work/fixture/" + VERIFY.UI_ENTRY_CONTROL_SOURCE,
                              "-o", "/baseline-build/entry-controls"]
        inspected["lanes"].append({**entry, "lane": "ui-baseline-entry-controls-compile",
                                  "command": control, "sandbox_command": ["/fixture/runner", "--", *control]})
        for role in ("ui", "observe"):
            VERIFY.check_version_tool_receipt(inspected, role)
        raw: bytes = json.dumps(inspected).encode()
        receipt.write_bytes(raw)
        self.assertEqual(self.run_msix_handoff(output, digest(raw))[0], 0)

        def refused(report: dict[str, Any], role: str, cause: str) -> None:
            """Challenge the single-role reader too, without relying on the other role's rejection."""
            error: str = f"Windows {role} version {cause} evidence differs."
            raw: bytes = json.dumps(report).encode()
            receipt.write_bytes(raw)
            status: int
            stdout: str
            stderr: str
            status, stdout, stderr = self.run_msix_handoff(output, digest(raw))
            self.assertEqual(status, 1, stderr)
            self.assertEqual(stdout, "")
            self.assertIn(f"version {cause} evidence differs", stderr)
            self.assertNotIn("/fixture", stderr)
            with self.assertRaises(ValueError) as rejected:
                VERIFY.check_version_tool_receipt(report, role)
            self.assertEqual(str(rejected.exception), error)

        for role, other in (("ui", "observe"), ("observe", "ui")):
            link_label: str = "windows-link" if role == "ui" else "windows-engine-link"
            for change in ("varied link", "varied link dispatch", "joined binary selector",
                           "absolute cargo", "aliased cargo dispatch"):
                with self.subTest(role=role, change=change):
                    report: dict[str, Any] = json.loads(original)
                    link: _VersionCommandFixture = next(
                        row for row in report["lanes"] if row["lane"] == link_label)
                    command: list[str] = link["command"].copy()
                    position: int = command.index("--") if "--" in command else len(command)
                    command.insert(position, "--verbose")
                    if change == "joined binary selector":
                        binary_arg: int = command.index("--bin")
                        command[binary_arg:binary_arg + 2] = ["--bin=" + command[binary_arg + 1]]
                    elif change == "absolute cargo":
                        command[0] = "/toolchain/bin/cargo"
                    elif change == "aliased cargo dispatch":
                        command[0] = "/toolchain/./bin//cargo"
                    dispatch: list[str] = link["sandbox_command"][:-len(link["command"])] + command
                    report["lanes"].append({
                        **link, "lane": "additional-link-step", "sandbox_command": dispatch,
                        "command": ["other-tool"] if change in ("varied link dispatch", "aliased cargo dispatch")
                        else command,
                    })
                    refused(report, role, "command")
            with self.subTest(role=role, change="duplicate under sibling name"):
                single: dict[str, Any] = json.loads(original)
                single["lanes"] = [row for row in single["lanes"] if row["lane"] not in (
                    f"{other}-versioninfo-expectation", f"{other}-versioninfo-compile",
                    f"{other}-versioninfo-readback", "windows-link" if other == "ui" else "windows-engine-link")]
                VERIFY.check_version_tool_receipt(single, role)
                duplicate: _VersionCommandFixture = next(row for row in single["lanes"]
                                                          if row["lane"] == f"{role}-versioninfo-compile")
                # The runner label is different, but the compiler still writes the same role's output.
                single["lanes"].append({**duplicate, "lane": f"{other}-versioninfo-compile",
                                        "sandbox_command": ["/fixture/other-runner", *duplicate["sandbox_command"][1:]]})
                with self.assertRaisesRegex(ValueError, "version link evidence differs"):
                    VERIFY.check_version_tool_receipt(single, role)
            with self.subTest(role=role, change="sibling dispatch repeats selected readback"):
                pair: dict[str, Any] = json.loads(original)
                roles: dict[str, _VersionCommandFixture] = {item["lane"]: item for item in pair["lanes"]}
                roles[f"{other}-versioninfo-readback"]["sandbox_command"] = roles[
                    f"{role}-versioninfo-readback"]["sandbox_command"]
                with self.assertRaisesRegex(ValueError, "version command evidence differs"):
                    VERIFY.check_version_tool_receipt(pair, role)
            for step in ("compile", "readback"):
                label: str = f"{role}-versioninfo-{step}"
                for change in ("missing", "renamed duplicate", "renamed dispatch", "crossed dispatch",
                               "varied duplicate", "varied dispatch", "varied label", "varied notation"):
                    with self.subTest(label=label, change=change):
                        report: dict[str, Any] = json.loads(original)
                        rows: list[_VersionCommandFixture] = report["lanes"]
                        row: _VersionCommandFixture = next(item for item in rows if item["lane"] == label)
                        if change == "missing":
                            rows.remove(row)
                        elif change == "renamed duplicate":
                            rows.append({**row, "lane": "other-build-step"})
                        elif change == "renamed dispatch":
                            rows.append({**row, "lane": "other-build-step", "command": ["other-tool"]})
                        elif change.startswith("varied"):
                            command: list[str] = row["command"].copy()
                            if step == "compile":
                                command[command.index("65001")] = "1252"
                                if change == "varied label":
                                    command[command.index("/metadata-build/version.res")] = "/metadata-build/./version.res"
                                if change == "varied notation":
                                    output_arg: int = command.index("/FO")
                                    command[output_arg:output_arg + 2] = ["/FO" + command[output_arg + 1]]
                            else:
                                command[1], command[2] = command[2], command[1]
                                if change == "varied label":
                                    command[-1] = "/./" + command[-1].lstrip("/")
                                if change == "varied notation":
                                    command = [command[0], "--all", command[-1].removeprefix("/work/")]
                            dispatch: list[str] = row["sandbox_command"][:-len(row["command"])]
                            if change == "varied dispatch":
                                dispatch.extend(("/usr/bin/prlimit", "--cpu=90", "--"))
                            dispatch.extend(command)
                            rows.append({**row, "lane": "other-build-step", "sandbox_command": dispatch,
                                         "command": ["other-tool"] if change == "varied dispatch" else command})
                        else:
                            row["sandbox_command"] = next(item["sandbox_command"] for item in rows
                                                          if item["lane"] == f"{other}-versioninfo-{step}")
                        refused(report, role, "link" if change == "crossed dispatch" and step == "compile"
                                else "command")

        for change in ("missing", "renamed duplicate", "varied duplicate", "varied dispatch", "varied notation", "late", "bool",
                       "failed", "wrong output", "dispatch",
                       "overlaid", "other build", "other object", "writable", "compiler moved", "traversal"):
            with self.subTest(entry=change):
                report = json.loads(original)
                rows = report["lanes"]
                entry: _VersionCommandFixture = next(row for row in rows if row["lane"] == "ui-baseline-entry-compile")
                compile_args: list[str] = entry["sandbox_command"]
                link_args: list[str] = next(row["sandbox_command"] for row in rows if row["lane"] == "windows-link")
                source: int = link_args.index("/fixture/compiled-ui-entry/entry.obj")
                target: int = compile_args.index("/baseline-build")
                cause: str = "command"
                if change == "missing":
                    rows.remove(entry)
                elif change == "renamed duplicate":
                    rows.append({**entry, "lane": "additional-entry-step"})
                elif change.startswith("varied"):
                    command = entry["command"].copy()
                    command[command.index("-O2")] = "-O1"
                    if change == "varied notation":
                        command[-2:] = ["-o" + command[-1]]
                    dispatch = compile_args[:-len(entry["command"])] + command
                    rows.append({**entry, "lane": "additional-entry-step", "sandbox_command": dispatch,
                                 "command": ["other-tool"] if change == "varied dispatch" else command})
                elif change == "late":
                    rows.remove(entry)
                    rows.append(entry)
                elif change == "bool":
                    entry["exit_code"] = False
                elif change == "failed":
                    entry["failure"] = "timeout"
                elif change == "wrong output":
                    entry["command"][-1] = compile_args[-1] = "/baseline-build/other.obj"
                elif change == "dispatch":
                    compile_args[-1] = "/baseline-build/other.obj"
                else:
                    cause = "link"
                    if change == "overlaid":
                        compile_args[1:1] = ["--bind", "/fixture/other.obj", "/baseline-build/entry.obj"]
                    elif change == "other build":
                        link_args[source] = "/fixture/other/compiled-ui-entry/entry.obj"
                    elif change == "other object":
                        link_args[source] = "/fixture/compiled-ui-entry/entry-controls"
                    elif change == "writable":
                        link_args[source - 1] = "--bind"
                    elif change == "compiler moved":
                        compile_args[target - 1] = "/fixture/other/compiled-ui-entry"
                    else:
                        compile_args[target - 1] = "/fixture/../compiled-ui-entry"
                        link_args[source] = compile_args[target - 1] + "/entry.obj"
                refused(report, "ui", cause)
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, digest(original)), healthy)

    def test_msix_handoff_requires_the_compiled_resource_at_the_release_link(self) -> None:
        """Repin one contradiction at a time with the original PE and readback intact."""
        output: Path = self.complete_msix_handoff_fixture(guarded=True, ke=True)
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        healthy: tuple[int, str, str] = self.run_msix_handoff(output, digest(original))
        self.assertEqual((healthy[0], healthy[2]), (0, ""))
        self.assertFalse(json.loads(healthy[1])["assembly_ready"])
        for role, label in (("ui", "windows-link"), ("observe", "windows-engine-link")):
            for fault in ("missing", "repeat", "renamed", "order", "exit", "bool", "failure", "argv", "dispatch",
                          "digest", "absent", "format", "source", "output", "writable", "duplicate", "selector",
                          "wrong-profile", "prefix"):
                with self.subTest(role=role, fault=fault):
                    report: dict[str, Any] = json.loads(original)
                    lanes: list[_VersionCommandFixture] = report["lanes"]
                    link: _VersionCommandFixture = next(row for row in lanes if row["lane"] == label)
                    compiler: _VersionCommandFixture = next(
                        row for row in lanes if row["lane"] == role + "-versioninfo-compile")
                    dispatch: list[str] = link["sandbox_command"]
                    version: dict[str, object] = report[role + "_versioninfo"]
                    other: str = "observe" if role == "ui" else "ui"
                    if fault == "missing":
                        lanes.remove(link)
                    elif fault == "repeat":
                        lanes.append(link)
                    elif fault == "renamed":
                        lanes.append({**link, "lane": "unrelated"})
                    elif fault == "order":
                        lanes.remove(link)
                        lanes.insert(lanes.index(compiler), link)
                    elif fault == "exit":
                        link["exit_code"] = 1
                    elif fault == "bool":
                        link["exit_code"] = False
                    elif fault == "failure":
                        link["failure"] = "late"
                    elif fault == "argv":
                        link["command"][-1] = "changed"
                    elif fault == "dispatch":
                        dispatch[-1] = "changed"
                    elif fault == "digest":
                        version["res_sha256"] = report[other + "_versioninfo"]["res_sha256"]
                    elif fault == "absent":
                        del version["res_sha256"]
                    elif fault == "format":
                        version["res_sha256"] = False
                    elif fault == "source":
                        dispatch[2] = f"/fixture/compiled-{other}/version.res"
                    elif fault == "output":
                        compiler["sandbox_command"][2] = "/other/compiled-" + role
                    elif fault == "writable":
                        dispatch[1] = "--bind"
                    elif fault == "duplicate":
                        dispatch[1:1] = dispatch[1:4]
                    elif fault == "selector":
                        if role == "ui":
                            dispatch[dispatch.index("NEVROTICK_UI_VERSIONINFO_SHA256") + 1] = "a" * 64
                        else:
                            dispatch[3] = "/work/metadata/observe-" + "a" * 64 + ".res"
                    elif fault == "wrong-profile":
                        report["dependency_profile"] = "unknown" if role == "ui" else "default"
                    else:
                        dispatch[1:1] = ["--setenv", "NEVROTICK_UI_VERSIONINFO_SHA256", "a" * 64]
                    raw: bytes = json.dumps(report).encode()
                    receipt.write_bytes(raw)
                    result: tuple[int, str, str] = self.run_msix_handoff(output, digest(raw))
                    self.assertEqual(result[:2], (1, ""))
                    self.assertIn("version", result[2])
                    self.assertNotIn("/fixture", result[2])
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, digest(original)), healthy)

    def test_msix_handoff_requires_successful_ordered_resource_commands(self) -> None:
        """Require the compiler and readback for each role despite unchanged images and generation."""
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        pin: str = digest(original)
        healthy: tuple[int, str, str] = self.run_msix_handoff(output, pin)
        self.assertEqual(healthy[0], 0, healthy[2])
        for role in ("ui", "observe"):
            for fault in ("absent", "duplicate", "order", "bool", "failed", "failure", "omitted",
                          "codepage", "image", "wrong command", "wrong dispatch", "missing dispatch"):
                with self.subTest(role=role, fault=fault):
                    report: dict[str, Any] = json.loads(original)
                    rows: list[_VersionCommandFixture] = report["lanes"]
                    compiler: _VersionCommandFixture
                    reader: _VersionCommandFixture
                    compiler, reader = [r for r in rows if r["lane"] in (
                        role + "-versioninfo-compile", role + "-versioninfo-readback")]
                    if fault == "absent":
                        rows.remove(reader)
                    elif fault == "duplicate":
                        rows.append(compiler)
                    elif fault == "order":
                        rows.remove(compiler)
                        rows.append(compiler)
                    elif fault == "bool":
                        compiler["exit_code"] = False
                    elif fault == "failed":
                        reader["exit_code"] = 1
                    elif fault == "failure":
                        compiler["failure"] = "timeout"
                    elif fault == "omitted":
                        del reader["failure"]
                    elif fault == "codepage":
                        compiler["command"][3] = compiler["sandbox_command"][-5] = "1252"
                    elif fault == "image":
                        other: str = "observe" if role == "ui" else "ui"
                        image: str = f"/work/target/x86_64-pc-windows-msvc/release/nevrotick-{other}.exe"
                        reader["command"][-1] = reader["sandbox_command"][-1] = image
                    elif fault == "wrong command":
                        compiler["command"][3] = "1252"
                    elif fault == "wrong dispatch":
                        compiler["sandbox_command"][-5] = "1252"
                    else:
                        del reader["sandbox_command"]
                    raw: bytes = json.dumps(report).encode()
                    receipt.write_bytes(raw)
                    code: int
                    stdout: str
                    stderr: str
                    code, stdout, stderr = self.run_msix_handoff(output, digest(raw))
                    self.assertEqual((code, stdout), (1, ""))
                    self.assertIn(f"Windows {role} version command evidence differs.", stderr)
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, pin), healthy)

    def test_msix_handoff_binds_both_static_import_lists_to_the_image(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        for role, replacement in (
            ("ui", {"direct": ["user32.dll"], "delay": ["kernel32.dll"]}),
            ("observe", {"direct": ["kernel32.dll"], "delay": []}),
            ("observe", {"direct": ["ws2_32.dll"]}),
            ("ui", None),
        ):
            with self.subTest(role=role, replacement=replacement):
                changed: dict[str, Any] = json.loads(original)
                changed[role + "_versioninfo"]["static_imports"] = replacement
                receipt.write_text(json.dumps(changed))
                result: int
                stdout: str
                stderr: str
                result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
                self.assertEqual((result, stdout), (1, ""))
                self.assertIn(f"{role} static imports differ from the pinned receipt", stderr)
        receipt.write_bytes(original)
        result, stdout, stderr = self.run_msix_handoff(output, digest(original))
        self.assertEqual((result, stderr), (0, ""))
        self.assertEqual(json.loads(stdout)["static_imports"], {
            "ui": {"direct": ["kernel32.dll"], "delay": ["user32.dll"]},
            "observe": {"direct": ["ws2_32.dll"], "delay": []},
        })

    def test_msix_handoff_reconciles_both_pe_declaration_records(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        original_pin: str = digest(original)
        self.assertEqual(self.run_msix_handoff(output, original_pin)[0], 0)
        image_pins: dict[str, str] = {name: digest((output / name).read_bytes())
                                      for name in ("nevrotick-ui.exe", "nevrotick-observe.exe")}
        for role in ("ui", "observe"):
            baseline: dict[str, Any] = json.loads(original)[role + "_versioninfo"]["pe_declarations"]
            changes: dict[str, int | float | bool] = {
                "guard_flags": 0,
                "extended_dll_characteristics": 0,
                "dependent_load_flags": 0,
                "direct_import_descriptors": baseline["direct_import_descriptors"] + 1,
                "guard_function_count": float(baseline["guard_function_count"]),
                "codeview_age": bool(baseline["codeview_age"]),
            }
            for field, value in changes.items():
                with self.subTest(role=role, field=field):
                    altered: dict[str, Any] = json.loads(original)
                    altered[role + "_versioninfo"]["pe_declarations"][field] = value
                    receipt.write_text(json.dumps(altered), encoding="utf-8")
                    result: int
                    stdout: str
                    stderr: str
                    result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
                    self.assertEqual((result, stdout), (1, ""))
                    self.assertIn(f"{role} PE declarations differ from the pinned receipt", stderr)
        for name, expected in image_pins.items():
            self.assertEqual(digest((output / name).read_bytes()), expected)
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, original_pin)[0], 0)

    def test_msix_handoff_checks_embedded_ui_activation_even_with_matching_image_pins(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        image: Path = output / "nevrotick-ui.exe"
        original_receipt: bytes = receipt.read_bytes()
        original_image: bytes = image.read_bytes()
        good_pin: str = digest(original_receipt)
        self.assertEqual(self.run_msix_handoff(output, good_pin)[0], 0)

        changes: tuple[tuple[bytes, bytes, str], ...] = (
            (b'uiAccess="false"', b'uiAccess="true" ', "wrong UI execution manifest structure or settings"),
            ("nevrotick-ui.exe".encode("utf-16-le"), "nevrotick-xx.exe".encode("utf-16-le"),
             "UI resources differ from the pinned receipt"),
        )
        for expected, replacement, reason in changes:
            with self.subTest(expected=expected):
                self.assertEqual(original_image.count(expected), 1)
                changed_image: bytes = original_image.replace(expected, replacement)
                self.assertEqual(len(changed_image), len(original_image))
                image.write_bytes(changed_image)
                report: dict[str, Any] = json.loads(original_receipt)
                changed_digest: str = digest(changed_image)
                report["artifact"]["sha256"] = changed_digest
                report["ui_versioninfo"]["image_sha256"] = changed_digest
                report["ui_versioninfo"]["pe_declarations"]["image_sha256"] = changed_digest
                receipt.write_text(json.dumps(report))
                result: int
                stdout: str
                stderr: str
                result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
                self.assertEqual((result, stdout), (1, ""))
                self.assertIn(reason, stderr)
        image.write_bytes(original_image)
        receipt.write_bytes(original_receipt)
        self.assertEqual(self.run_msix_handoff(output, good_pin)[0], 0)

    def test_msix_handoff_reconciles_embedded_ui_manifest_with_the_full_claim(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        for field, value in (("sha256", "0" * 64), ("ui_access", 0)):
            with self.subTest(field=field):
                report: dict[str, Any] = json.loads(original)
                report["ui_versioninfo"]["execution_manifest"][field] = value
                receipt.write_text(json.dumps(report))
                result: int
                stdout: str
                stderr: str
                result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
                self.assertEqual((result, stdout), (1, ""))
                self.assertIn("UI resources differ from the pinned receipt", stderr)
        self.assertEqual((output / "nevrotick-ui.exe").read_bytes(),
                         (self.work / "target/x86_64-pc-windows-msvc/release/nevrotick-ui.exe").read_bytes())
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, digest(original))[0], 0)

    def test_msix_handoff_reconciles_embedded_ui_versioninfo_with_the_full_claim(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        image: Path = output / "nevrotick-ui.exe"
        original: bytes = receipt.read_bytes()
        original_image: bytes = image.read_bytes()
        self.assertEqual(self.run_msix_handoff(output, digest(original))[0], 0)
        for field, member, value in (
            ("fixed", 2, 0x10003),
            ("fixed", 9, True),
            ("strings", "FileDescription", "A different component description"),
            ("strings", "CompanyName", "An unobserved publisher"),
            ("translation", 0, 1031),
            ("translation", 1, 1200.0),
        ):
            with self.subTest(field=field, member=member):
                report: dict[str, Any] = json.loads(original)
                report["ui_versioninfo"][field][member] = value
                # Re-pin only the receipt so that the original image reaches the comparison.
                receipt.write_text(json.dumps(report))
                result: int
                stdout: str
                stderr: str
                result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
                self.assertEqual((result, stdout), (1, ""))
                self.assertIn("UI resources differ from the pinned receipt", stderr)
        self.assertEqual(image.read_bytes(), original_image)
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, digest(original))[0], 0)

    def test_msix_handoff_checks_matching_ui_metadata_against_checked_source(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        image: Path = output / "nevrotick-ui.exe"
        original_receipt: bytes = receipt.read_bytes()
        original_image: bytes = image.read_bytes()
        healthy_pin: str = digest(original_receipt)
        self.assertEqual(self.run_msix_handoff(output, healthy_pin)[0], 0)

        report: dict[str, Any] = json.loads(original_receipt)
        original_publisher: bytes = "David Osipov".encode("utf-16-le")
        changed_publisher: bytes = "Other Author".encode("utf-16-le")
        self.assertEqual(original_image.count(original_publisher), 1)
        self.assertEqual(len(original_publisher), len(changed_publisher))
        changed_image: bytes = original_image.replace(original_publisher, changed_publisher)
        image.write_bytes(changed_image)
        changed_pin: str = digest(changed_image)
        report["artifact"]["sha256"] = changed_pin
        report["ui_versioninfo"]["image_sha256"] = changed_pin
        report["ui_versioninfo"]["pe_declarations"]["image_sha256"] = changed_pin
        report["ui_versioninfo"]["strings"]["CompanyName"] = "Other Author"
        receipt.write_text(json.dumps(report), encoding="utf-8")

        result, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
        self.assertEqual((result, stdout), (1, ""), stderr)
        self.assertIn("UI version resource differs from the checked source facts", stderr)

        image.write_bytes(original_image)
        receipt.write_bytes(original_receipt)
        self.assertEqual(self.run_msix_handoff(output, healthy_pin)[0], 0)

    def test_msix_handoff_checks_the_exact_metadata_source_context(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        pin: str = digest((output / "verification.json").read_bytes())
        source: Path = self.work / "source"
        for relative in (
            "Cargo.toml", "crates/nevrotick-ui/Cargo.toml", "crates/nevrotick-engine/Cargo.toml",
            "metadata/product.toml", "scripts/windows_pe.py", "scripts/windows_versioninfo.py",
        ):
            destination: Path = source / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, destination)
        self.assertEqual(VERIFY.inspect_msix_handoff(source, output, pin)["status"], "handoff-verified")

        engine_manifest: Path = source / "crates/nevrotick-engine/Cargo.toml"
        original: bytes = engine_manifest.read_bytes()
        engine_manifest.write_bytes(original + b"\n")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI version source differs from its checked generation"):
            VERIFY.inspect_msix_handoff(source, output, pin)
        engine_manifest.unlink()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI version source differs from its checked generation"):
            VERIFY.inspect_msix_handoff(source, output, pin)
        engine_manifest.write_bytes(original)
        with (patch.object(VERIFY, "ROOT", self.work),
              self.assertRaisesRegex(VERIFY.ENV.Incomplete, "version resource source projection is unavailable")):
            VERIFY.inspect_msix_handoff(source, output, pin)

        self.assertEqual(VERIFY.inspect_msix_handoff(source, output, pin)["status"], "handoff-verified")

    def test_msix_handoff_refuses_wrong_pin_swapped_bytes_private_leaks_and_role_substitution(self):
        output = self.complete_msix_handoff_fixture()
        receipt = output / "verification.json"
        original_receipt = receipt.read_bytes()
        pin = digest(original_receipt)
        rc, stdout, stderr = self.run_msix_handoff(output, "0" * 64)
        self.assertEqual((rc, stdout), (1, ""))
        self.assertIn("INCOMPLETE", stderr)
        def refused():
            rc, stdout, stderr = self.run_msix_handoff(output, pin)
            self.assertEqual((rc, stdout), (1, ""))
            self.assertIn("INCOMPLETE", stderr)
        for target, other in (("nevrotick-ui.exe", "nevrotick-observe.exe"),
                              ("nevrotick_ui.pdb", "nevrotick_observe.pdb"),
                              ("msix-authoring/authoring/msix-inputs.json",
                               "msix-authoring/authoring/service-inputs.json")):
            with self.subTest(target=target):
                leaf = output / target
                original = leaf.read_bytes()
                leaf.write_bytes((output / other).read_bytes())
                refused()
                leaf.write_bytes(original)
        for extra in ("NEVROTICK-UI.EXE", "msix-authoring/private-sentinel",
                      "nevrotick-lab-s02-engine.exe"):
            with self.subTest(extra=extra):
                leaf = output / extra
                leaf.write_bytes(b"inert")
                refused()
                leaf.unlink()
        changed_report = json.loads(original_receipt)
        changed_report["artifact"]["engine"]["component_role"] = "engine"
        receipt.write_text(json.dumps(changed_report))
        rc, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
        self.assertEqual((rc, stdout), (1, ""))
        self.assertIn("role or generation differs", stderr)
        receipt.write_bytes(original_receipt)

        # A complete historical fragment still needs regeneration for this profile,
        # even when a private handoff's pins match the older bytes.
        relative = "authoring/msix-properties.xml"
        fragment = output / "msix-authoring" / relative
        current = fragment.read_bytes()
        earlier = current.replace(b"<trustedlaunch:TrustedLaunch>true</trustedlaunch:TrustedLaunch>", b"").replace(
            b' xmlns:trustedlaunch="http://schemas.microsoft.com/appx/manifest/trustedlaunch/windows10"', b"")
        self.assertNotEqual(earlier, current)
        fragment.write_bytes(earlier)
        old_report = json.loads(original_receipt)
        old_report["msix_assembly_inputs"]["authoring_export"]["files"][relative] = {
            "bytes": len(earlier), "sha256": digest(earlier),
        }
        receipt.write_text(json.dumps(old_report))
        rc, stdout, stderr = self.run_msix_handoff(output, digest(receipt.read_bytes()))
        self.assertEqual((rc, stdout), (1, ""))
        self.assertIn("checked display, package integrity or Trusted Launch contract", stderr)
        fragment.write_bytes(current)
        receipt.write_bytes(original_receipt)
        self.assertEqual(self.run_msix_handoff(output, pin)[0], 0)

    def test_msix_handoff_requires_object_and_exact_integer_receipt_fields(self):
        output = self.complete_msix_handoff_fixture()
        receipt = output / "verification.json"
        original = receipt.read_bytes()
        original_pin = digest(original)
        self.assertEqual(self.run_msix_handoff(output, original_pin)[0], 0)

        def assert_refused(document):
            raw = json.dumps(document).encode()
            receipt.write_bytes(raw)
            result, stdout, stderr = self.run_msix_handoff(output, digest(raw))
            self.assertEqual((result, stdout), (1, ""))
            self.assertIn("INCOMPLETE", stderr)

        report = json.loads(original)
        inspection = report["msix_assembly_inputs"]
        report["msix_assembly_inputs"] = [["status", "assembly-ready"], *inspection.items()]
        with self.subTest(receipt_shape="array of pairs with conflicting status"):
            assert_refused(report)
        for label, parents, field, replacement in (
            ("PDB age boolean", ("artifact", "symbols"), "age", bool),
            ("PDB age float", ("artifact", "symbols"), "age", float),
            ("authoring length float",
             ("msix_assembly_inputs", "authoring_export", "files", "receipt.json"), "bytes", float),
            *(("artwork " + field + " float",
               ("msix_assembly_inputs", "base_artwork", "files", "Assets/PackageLogo.png"), field, float)
              for field in ("width", "height", "bytes")),
        ):
            with self.subTest(field=label):
                report = json.loads(original)
                item = report
                for parent in parents:
                    item = item[parent]
                item[field] = replacement(item[field])
                assert_refused(report)
        receipt.write_bytes(original)
        self.assertEqual(self.run_msix_handoff(output, original_pin)[0], 0)

    def test_msix_handoff_helper_refuses_non_object_nested_rosters(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        receipt: Path = output / "verification.json"
        original: bytes = receipt.read_bytes()
        original_pin: str = digest(original)
        self.assertEqual(VERIFY.inspect_msix_handoff(ROOT, output, original_pin)["status"], "handoff-verified")
        for name, key, message in (
            (None, "authoring_inputs", "authoring input inventory"),
            ("authoring_export", "files", "private authoring inventory differs"),
            ("base_artwork", "files", "artwork differs from its pinned roster"),
        ):
            with self.subTest(name=name):
                report: dict[str, Any] = json.loads(original)
                assembly: dict[str, Any] = report["msix_assembly_inputs"]
                record: dict[str, Any] = assembly if name is None else assembly[name]
                record[key] = list(record[key])
                changed: bytes = json.dumps(report).encode()
                receipt.write_bytes(changed)
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, message):
                    VERIFY.inspect_msix_handoff(ROOT, output, digest(changed))
        receipt.write_bytes(original)
        self.assertEqual(VERIFY.inspect_msix_handoff(ROOT, output, original_pin)["status"], "handoff-verified")

    @staticmethod
    def repin_msix_generation(source: Path, inventory: dict[str, object], report: dict[str, Any]) -> None:
        """Replace only the fixture inventory and update every generation reference before inspection."""
        raw: bytes = json.dumps(inventory).encode()
        source.write_bytes(raw)
        pin: str = digest(raw)
        inspection: dict[str, Any] = report["msix_assembly_inputs"]
        inspection["generation_receipt_sha256"] = pin
        inspection["authoring_export"]["files"]["receipt.json"] = {"bytes": len(raw), "sha256": pin}
        for role in ("ui", "observe"):
            report[role + "_versioninfo"]["generation_sha256"] = pin

    def test_msix_handoff_checks_authoring_against_product_even_with_fresh_pins(self) -> None:
        output = self.complete_msix_handoff_fixture()
        receipt = output / "verification.json"
        generation = output / "msix-authoring/receipt.json"
        name = "authoring/msix-inputs.json"
        authoring = output / "msix-authoring" / name
        original = authoring.read_bytes()
        original_report = receipt.read_bytes()
        original_inventory = generation.read_bytes()
        healthy_pin = digest(original_report)
        self.assertEqual(self.run_msix_handoff(output, healthy_pin)[0], 0)

        # Keep the reviewed product, linked resources and Properties XML unchanged.
        # Each altered JSON file has its own matching inventory and external pin.
        for field, value in (
            ("display_name", "Other Client"), ("publisher_display_name", "Other Publisher"),
            ("description", "Another client"), ("target", "aarch64-pc-windows-msvc"),
            ("cpu_floor", "x86-64-v2"), ("kind", "complete-msix-authoring-inputs"),
        ):
            with self.subTest(field=field):
                document = json.loads(original)
                self.assertNotEqual(document[field], value)
                changed = json.dumps({**document, field: value}).encode()
                authoring.write_bytes(changed)
                inventory = json.loads(original_inventory)
                row = next(item for item in inventory["files"] if item["path"] == name)
                row.update(bytes=len(changed), sha256=digest(changed))
                report = json.loads(original_report)
                inspection = report["msix_assembly_inputs"]
                inspection["authoring_inputs"][name] = digest(changed)
                inspection["authoring_export"]["files"][name] = {
                    "bytes": len(changed), "sha256": digest(changed),
                }
                self.repin_msix_generation(generation, inventory, report)
                raw = json.dumps(report).encode()
                receipt.write_bytes(raw)
                result, stdout, stderr = self.run_msix_handoff(output, digest(raw))
                self.assertEqual((result, stdout), (1, ""), stderr)
                self.assertIn("MSIX authoring differs from the checked product", stderr)

        authoring.write_bytes(original)
        generation.write_bytes(original_inventory)
        receipt.write_bytes(original_report)
        self.assertEqual(self.run_msix_handoff(output, healthy_pin)[0], 0)

    def test_msix_handoff_requires_unique_generation_receipt_authoring_paths(self) -> None:
        output: Path = self.complete_msix_handoff_fixture()
        handoff_receipt: Path = output / "verification.json"
        generation_receipt: Path = output / "msix-authoring/receipt.json"
        original_handoff: bytes = handoff_receipt.read_bytes()
        original_generation: bytes = generation_receipt.read_bytes()
        original_pin: str = digest(original_handoff)
        self.assertEqual(self.run_msix_handoff(output, original_pin)[0], 0)

        for duplicate_hash in (None, digest(b"different synthetic authoring bytes")):
            with self.subTest(conflicting=duplicate_hash is not None):
                generation: dict[str, Any] = json.loads(original_generation)
                selected_file: dict[str, object] = next(
                    row for row in generation["files"] if row["path"] == "authoring/msix-inputs.json")
                duplicate: dict[str, object] = selected_file.copy()
                if duplicate_hash is not None:
                    duplicate["sha256"] = duplicate_hash
                generation["files"].insert(0, duplicate)
                handoff: dict[str, Any] = json.loads(original_handoff)
                self.repin_msix_generation(generation_receipt, generation, handoff)
                handoff_bytes: bytes = json.dumps(handoff).encode()
                handoff_receipt.write_bytes(handoff_bytes)
                result: int
                stdout: str
                stderr: str
                result, stdout, stderr = self.run_msix_handoff(output, digest(handoff_bytes))
                self.assertEqual((result, stdout), (1, ""))
                self.assertIn("Duplicate Windows MSIX generation receipt authoring path", stderr)

        generation_receipt.write_bytes(original_generation)
        handoff_receipt.write_bytes(original_handoff)
        self.assertEqual(self.run_msix_handoff(output, original_pin)[0], 0)

    def run_windows_publication(self, release, output, report):
        """Run the verification coordinator with build effects simulated."""
        project = self.work / "windows-projection"
        project.mkdir(exist_ok=True)
        names: tuple[str, ...] = (
            "Cargo.lock", "deny.toml", ".config/nextest.toml", *VERIFY.CHECKER_FILES,
            *VERIFY.WINDOWS_PE_INPUT_FILES, "policy/verification-manifest.toml",
            "crates/nevrotick-ui/Cargo.toml", "crates/nevrotick-ui/src/main.rs",
            "crates/nevrotick-engine/Cargo.toml",
            "crates/nevrotick-engine/src/bin/nevrotick-observe.rs",
        )
        for name in names:
            destination = project / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        identity = {name: digest((project / name).read_bytes()) for name in names}
        for directory in ("vendor", "toolchain", "scratch"):
            (self.work / directory).mkdir(exist_ok=True)
        inventory = project / "inventory.json"
        inventory.touch()
        args = argparse.Namespace(lane="windows", vendor_dir=self.work / "vendor",
                                  toolchain_dir=self.work / "toolchain", scratch_root=self.work / "scratch",
                                  nextest=None, deny=None, output_dir=output,
                                  xwin_inventory=inventory, xwin_config=inventory)

        def simulated_build(_toolchain, work, _source, _vendor, command, *_args, **_context):
            shutil.copytree(release, work / "target/x86_64-pc-windows-msvc/release")
            return command

        with patch.object(VERIFY, "admit_product", return_value=({"schema_version": 2}, identity)), \
                patch.object(VERIFY, "admit_vendor", return_value={}), \
                patch.object(VERIFY, "admit_tools", return_value={}), \
                patch.object(VERIFY, "prepare_windows_link", return_value=None), \
                patch.object(VERIFY, "commands", return_value=[]), \
                patch.object(VERIFY, "boundary_control"), \
                patch.object(VERIFY, "sandbox", side_effect=simulated_build), \
                patch.object(VERIFY.ENV, "run", return_value={
                    "exit_code": 0, "failure": None, "output": "Ran 1 test in 0.001s\n\nOK\n"}):
            VERIFY.execute(project, args, report)

    def test_windows_publication_late_write_failure_leaves_no_tree_and_retry_succeeds(self):
        release, output, artifacts = self.windows_release_fixture()
        output.rmdir()
        original_open = Path.open

        def fail_receipt(path, mode="r", *args, **kwargs):
            if path.name == "verification.json" and mode in {"w", "xb"}:
                self.assertEqual({name: (path.parent / name).read_bytes() for name in artifacts}, artifacts)
                raise OSError("injected late receipt write failure")
            return original_open(path, mode, *args, **kwargs)

        with patch.object(Path, "open", fail_receipt), self.assertRaisesRegex(OSError, "late receipt"):
            self.run_windows_publication(release, output, {"status": "incomplete"})
        self.assertFalse(output.exists(), "late receipt failure left a partial export at the final path")
        self.assertEqual(list(self.work.glob(".windows-export-*")), [])

        report = {"status": "incomplete"}
        self.run_windows_publication(release, output, report)
        self.assertEqual(json.loads((output / "verification.json").read_bytes()), report)
        self.assertEqual(set(p.name for p in output.iterdir()), {*artifacts, "verification.json"})
        self.assertEqual(report["status"], "passed")
        ui = report["artifact"]
        self.assertEqual(Path(ui["path"]), output / "nevrotick-ui.exe")
        self.assertEqual(Path(ui["engine"]["symbols"]["path"]), output / "nevrotick_observe.pdb")

    def test_windows_publication_never_replaces_racing_empty_directory(self):
        release, output, _ = self.windows_release_fixture()
        output.rmdir()
        original = VERIFY._publish_windows_export
        competing = []

        def race(parent, staging, name):
            output.mkdir()
            competing.append(output.stat().st_ino)
            original(parent, staging, name)

        with patch.object(VERIFY, "_publish_windows_export", race), self.assertRaises(FileExistsError):
            self.run_windows_publication(release, output, {"status": "incomplete"})
        self.assertEqual([output.stat().st_ino], competing)
        self.assertEqual(list(output.iterdir()), [])
        self.assertEqual(list(self.work.glob(".windows-export-*")), [])

    def test_windows_publication_post_rename_flush_failure_preserves_complete_tree(self):
        release, output, artifacts = self.windows_release_fixture()
        output.rmdir()
        original_sync = os.fsync

        def fail_parent(descriptor):
            if os.path.samestat(self.work.stat(), os.fstat(descriptor)):
                self.assertTrue(output.is_dir(), "parent flush ran before the complete tree was published")
                raise OSError("injected post-rename parent flush failure")
            original_sync(descriptor)

        report = {"status": "incomplete"}
        with patch.object(os, "fsync", fail_parent), self.assertRaisesRegex(
                VERIFY.WindowsOutputPublicationUncertain, "Windows export rename completed"):
            self.run_windows_publication(release, output, report)
        self.assertEqual(report["status"], "publication-uncertain")
        self.assertIn("Windows export rename completed.", report["error"])
        self.assertNotIn("artifact", report)
        visible = json.loads((output / "verification.json").read_bytes())
        self.assertEqual(visible["status"], "passed")
        self.assertEqual({name: (output / name).read_bytes() for name in artifacts}, artifacts)
        self.assertEqual(list(self.work.glob(".windows-export-*")), [])
        with self.assertRaises(FileExistsError):
            self.run_windows_publication(release, output, {"status": "incomplete"})

    def test_windows_publication_refuses_a_dangling_output_link(self):
        release, output, _ = self.windows_release_fixture()
        output.rmdir()
        other = self.work / "must-not-appear"
        output.symlink_to(other, target_is_directory=True)
        with self.assertRaises(FileExistsError):
            self.run_windows_publication(release, output, {"status": "incomplete"})
        self.assertEqual(output.readlink(), other)
        self.assertFalse(other.exists())

    def test_windows_publication_cleans_original_parent_after_path_replacement(self):
        release, _, _ = self.windows_release_fixture()
        parent = self.work / "owned-parent"
        # Keep both parents private so umask 0002 still reaches the identity check.
        parent.mkdir(mode=0o700)
        moved = self.work / "moved-parent"
        original = VERIFY.export_windows_artifacts
        replacement = []

        def move_parent(work, staging, **kwargs):
            [name] = [entry.name for entry in parent.iterdir()]
            parent.rename(moved)
            parent.mkdir(mode=0o700)
            foreign = parent / name
            foreign.mkdir()
            replacement.append(foreign)
            return original(work, staging, **kwargs)

        with patch.object(VERIFY, "export_windows_artifacts", move_parent), self.assertRaisesRegex(
                VERIFY.ENV.Incomplete, "parent changed"):
            self.run_windows_publication(release, parent / "export", {"status": "incomplete"})
        self.assertEqual(list(moved.iterdir()), [])
        self.assertEqual(list(parent.iterdir()), replacement)
        self.assertEqual(list(replacement[0].iterdir()), [])

    def test_windows_publication_distinguishes_complete_visible_from_external_success(self):
        release, output, artifacts = self.windows_release_fixture()
        output.rmdir()
        original_sync = os.fsync
        external = self.work / "external.json"
        receipt = json.dumps({"inputs": [{
            "path": "metadata/product.toml",
            "sha256": digest((ROOT / "metadata/product.toml").read_bytes()),
        }]}).encode()
        authoring = {
            "authoring/service-inputs.json": b"{}",
            "authoring/event-inputs.json": b"{}",
            "authoring/msix-inputs.json": json.dumps({
                "kind": "partial-msix-authoring-inputs",
                "target": "x86_64-pc-windows-msvc", "cpu_floor": "x86-64-v3",
                "display_name": "NevroTick",
                "publisher_display_name": "David Osipov",
                "description": "A Windows time synchronization client under development.",
                "fields": [
                    {"key": "catalogue.B.6.2.Package/Properties/Logo",
                     "value": "Assets/PackageLogo.png", "status": "derived"},
                    {"key": "catalogue.B.6.5.uap:VisualElements/@Square44x44Logo",
                     "value": "Assets/Square44x44Logo.png", "status": "populated"},
                    {"key": "catalogue.B.6.5.uap:VisualElements/@Square150x150Logo",
                     "value": "Assets/Square150x150Logo.png", "status": "populated"},
                ],
            }).encode(),
        }
        inspection = {
            "generation_receipt_sha256": digest(receipt),
            "authoring_inputs": {path: digest(data) for path, data in authoring.items()},
            "assembly_ready": False,
        }
        authoring["receipt.json"] = receipt
        images = {name: f"held-{name}".encode() for name in VERIFY.MSIX_BASE_ARTWORK}
        pins = {name: (field, size, len(images[name]), digest(images[name]))
                for name, (field, size, _, _) in VERIFY.MSIX_BASE_ARTWORK.items()}

        def execute_export(root, args, report):
            report["msix_assembly_inputs"] = inspection
            VERIFY.export_windows_build(
                self.work, args.output_dir, source=root, report=report, base_artwork=images, authoring=authoring)

        def fail_parent(descriptor):
            if os.path.samestat(self.work.stat(), os.fstat(descriptor)):
                self.assertTrue(output.is_dir())
                raise OSError("injected post-rename parent flush failure")
            original_sync(descriptor)

        with patch.object(VERIFY, "execute", execute_export), \
                patch.object(VERIFY, "MSIX_BASE_ARTWORK", pins), patch.object(os, "fsync", fail_parent):
            result = VERIFY.main(["--lane", "windows", "--vendor-dir", str(release),
                                  "--output-dir", str(output), "--json", str(external)])
        self.assertEqual(result, 1)
        external_report = json.loads(external.read_bytes())
        self.assertEqual(external_report["status"], "publication-uncertain")
        self.assertNotIn("artifact", external_report)
        self.assertEqual(external_report["msix_assembly_inputs"], inspection)
        visible = json.loads((output / "verification.json").read_bytes())
        self.assertEqual(visible["status"], "passed")
        visible_msix = visible["msix_assembly_inputs"]
        self.assertFalse(visible_msix["assembly_ready"])
        relative = "authoring/msix-properties.xml"
        fragment = (output / "msix-authoring" / relative).read_bytes()
        self.assertEqual(visible_msix["authoring_export"]["files"][relative],
                         {"bytes": len(fragment), "sha256": digest(fragment)})
        self.assertEqual(visible_msix["generation_receipt_sha256"], digest(receipt))
        foundation = "{http://schemas.microsoft.com/appx/manifest/foundation/windows10}"
        uap10 = "{http://schemas.microsoft.com/appx/manifest/uap/windows10/10}"
        properties = ET.fromstring(fragment)
        self.assertEqual(properties.tag, foundation + "Properties")
        self.assertEqual({item.tag: item.text for item in properties if not len(item)}, {
            foundation + "DisplayName": "NevroTick",
            foundation + "PublisherDisplayName": "David Osipov",
            foundation + "Description": "A Windows time synchronization client under development.",
            foundation + "Logo": r"Assets\PackageLogo.png",
            "{http://schemas.microsoft.com/appx/manifest/trustedlaunch/windows10}TrustedLaunch": "true",
        })
        self.assertEqual(properties.find(f"{uap10}PackageIntegrity/{uap10}Content").attrib,
                         {"Enforcement": "on"})
        expected = {**artifacts, **{"msix-authoring/" + name: data for name, data in authoring.items()},
                    "msix-authoring/" + relative: fragment,
                    **{"msix-inputs/Assets/" + name: data for name, data in images.items()}}
        self.assertEqual({p.relative_to(output).as_posix(): p.read_bytes()
                          for p in output.rglob("*") if p.is_file() and p.name != "verification.json"},
                         expected)

    def test_windows_publication_reports_replaced_visible_slot_as_uncertain(self):
        release, output, artifacts = self.windows_release_fixture()
        output.rmdir()
        retained = self.work / "moved-complete-export"
        original_sync = os.fsync

        def displace_export(descriptor):
            if os.path.samestat(self.work.stat(), os.fstat(descriptor)):
                output.rename(retained)
                output.mkdir()
            original_sync(descriptor)

        report = {"status": "incomplete"}
        with patch.object(os, "fsync", displace_export), self.assertRaises(
                VERIFY.WindowsOutputPublicationUncertain):
            self.run_windows_publication(release, output, report)
        self.assertEqual(report["status"], "publication-uncertain")
        self.assertEqual(list(output.iterdir()), [])
        self.assertEqual({name: (retained / name).read_bytes() for name in artifacts}, artifacts)
        self.assertEqual(json.loads((retained / "verification.json").read_bytes())["status"], "passed")

    def test_windows_publication_keeps_uncertainty_if_external_receipt_also_fails(self):
        release, output, artifacts = self.windows_release_fixture()
        output.rmdir()
        external = self.work / "external.json"
        original_sync = os.fsync
        original_open = Path.open

        def execute_export(root, args, report):
            VERIFY.export_windows_build(
                self.work, args.output_dir, source=root, report=report, base_artwork=None, authoring=None)

        def fail_parent(descriptor):
            if os.path.samestat(self.work.stat(), os.fstat(descriptor)):
                self.assertTrue(output.is_dir())
                raise OSError("injected post-rename parent flush failure")
            original_sync(descriptor)

        def fail_external(path, mode="r", *args, **kwargs):
            if path == external and mode == "w":
                raise PermissionError("injected external receipt access failure")
            return original_open(path, mode, *args, **kwargs)

        stdout, stderr = io.StringIO(), io.StringIO()
        with patch.object(VERIFY, "execute", execute_export), patch.object(os, "fsync", fail_parent), \
                patch.object(Path, "open", fail_external), redirect_stdout(stdout), redirect_stderr(stderr):
            result = VERIFY.main(["--lane", "windows", "--vendor-dir", str(release),
                                  "--output-dir", str(output), "--json", str(external)])
        self.assertEqual(result, 1)
        self.assertTrue(stdout.getvalue().startswith("PUBLICATION-UNCERTAIN:"))
        self.assertIn("Windows export rename completed.", stderr.getvalue())
        self.assertIn("External JSON receipt failed (PermissionError).", stderr.getvalue())
        self.assertFalse(external.exists())
        self.assertEqual({name: (output / name).read_bytes() for name in artifacts}, artifacts)
        self.assertEqual(json.loads((output / "verification.json").read_bytes())["status"], "passed")

    def test_windows_publication_keeps_precommit_failure_if_cleanup_also_fails(self):
        release, output, _ = self.windows_release_fixture()
        output.rmdir()
        original_open = Path.open
        original_rmtree = shutil.rmtree

        def fail_receipt(path, mode="r", *args, **kwargs):
            if path.name == "verification.json" and mode == "xb":
                raise OSError("injected primary staged receipt failure")
            return original_open(path, mode, *args, **kwargs)

        def fail_cleanup(path, *args, **kwargs):
            if Path(path).name.startswith(".windows-export-"):
                raise PermissionError("injected staging cleanup failure")
            original_rmtree(path, *args, **kwargs)

        with patch.object(Path, "open", fail_receipt), patch.object(shutil, "rmtree", fail_cleanup):
            with self.assertRaisesRegex(OSError, "primary staged receipt failure") as failure:
                self.run_windows_publication(release, output, {"status": "incomplete"})
        self.assertEqual(failure.exception.__notes__,
                         ["Windows export staging cleanup failed (PermissionError)."])
        self.assertFalse(output.exists())
        leftovers = list(self.work.glob(".windows-export-*"))
        self.assertEqual(len(leftovers), 1)
        self.assertEqual(len(list(leftovers[0].iterdir())), 4)
        original_rmtree(leftovers[0])

    def test_windows_publication_refuses_shared_parent_without_sticky_bit(self):
        release, _, artifacts = self.windows_release_fixture()
        shared = self.work / "shared-parent"
        shared.mkdir()
        shared.chmod(0o775)
        output = shared / "export"
        with patch.object(tempfile, "mkdtemp", wraps=tempfile.mkdtemp) as mkdir:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "trusted parent"):
                self.run_windows_publication(release, output, {"status": "incomplete"})
        self.assertFalse(any(str(call.kwargs.get("prefix", "")).startswith(".windows-export-")
                             for call in mkdir.call_args_list))
        self.assertEqual(list(shared.iterdir()), [])
        shared.chmod(0o1777)
        report = {"status": "incomplete"}
        self.run_windows_publication(release, output, report)
        self.assertEqual(report["status"], "passed")
        self.assertEqual({name: (output / name).read_bytes() for name in artifacts}, artifacts)

    def test_windows_publication_refuses_parent_owned_by_an_untrusted_account(self):
        release, _, _ = self.windows_release_fixture()
        parent = self.work / "untrusted-parent"
        parent.mkdir()
        parent.chmod(0o1777)
        original_fstat = os.fstat

        def untrusted_owner(descriptor):
            actual = original_fstat(descriptor)
            if os.path.samestat(parent.stat(), actual):
                fields = list(actual)
                fields[4] = os.geteuid() + 1
                return os.stat_result(fields)
            return actual

        with patch.object(os, "fstat", untrusted_owner), self.assertRaisesRegex(
                VERIFY.ENV.Incomplete, "trusted parent"):
            self.run_windows_publication(release, parent / "export", {"status": "incomplete"})
        self.assertEqual(list(parent.iterdir()), [])

    def test_windows_publication_preserves_unknown_staging_when_first_stat_fails(self):
        release, output, _ = self.windows_release_fixture()
        output.rmdir()
        original_stat = Path.stat

        def fail_stat(path, *args, **kwargs):
            if path.name.startswith(".windows-export-"):
                raise PermissionError("injected initial staging identity failure")
            return original_stat(path, *args, **kwargs)

        with patch.object(Path, "stat", fail_stat), self.assertRaisesRegex(
                PermissionError, "initial staging identity failure") as failure:
            self.run_windows_publication(release, output, {"status": "incomplete"})
        self.assertIn("Unknown object preserved", "\n".join(getattr(failure.exception, "__notes__", ())))
        self.assertFalse(output.exists())
        [unknown] = self.work.glob(".windows-export-*")
        self.assertTrue(unknown.is_dir())
        self.assertEqual(list(unknown.iterdir()), [])
        unknown.rmdir()

    def test_windows_publication_keeps_recorded_uncertainty_after_descriptor_cleanup_error(self):
        release, output, artifacts = self.windows_release_fixture()
        output.rmdir()
        external = self.work / "external.json"
        original_sync, original_close = os.fsync, os.close
        closed_stage = []

        def execute_export(root, args, report):
            VERIFY.export_windows_build(
                self.work, args.output_dir, source=root, report=report, base_artwork=None, authoring=None)

        def fail_parent(descriptor):
            if os.path.samestat(self.work.stat(), os.fstat(descriptor)):
                self.assertTrue(output.is_dir())
                raise OSError("injected post-rename parent flush failure")
            original_sync(descriptor)

        def fail_staging_close(descriptor):
            was_staged = output.exists() and os.path.samestat(output.stat(), os.fstat(descriptor))
            original_close(descriptor)
            if was_staged:
                closed_stage.append(descriptor)
                raise PermissionError("injected staging close failure after physical close")

        stdout, stderr = io.StringIO(), io.StringIO()
        with patch.object(VERIFY, "execute", execute_export), patch.object(os, "fsync", fail_parent), \
                patch.object(os, "close", fail_staging_close), redirect_stdout(stdout), redirect_stderr(stderr):
            result = VERIFY.main(["--lane", "windows", "--vendor-dir", str(release),
                                  "--output-dir", str(output), "--json", str(external)])
        self.assertEqual(result, 1)
        self.assertEqual(len(closed_stage), 1)
        self.assertTrue(stdout.getvalue().startswith("PUBLICATION-UNCERTAIN:"))
        self.assertIn("Windows export rename completed.", stderr.getvalue())
        self.assertIn("Verification cleanup failed (PermissionError).", stderr.getvalue())
        observed = json.loads(external.read_bytes())
        self.assertEqual(observed["status"], "publication-uncertain")
        self.assertNotIn("artifact", observed)
        self.assertEqual({name: (output / name).read_bytes() for name in artifacts}, artifacts)

    def test_windows_export_uses_its_source_roles_before_payload_reads(self) -> None:
        """An alternate frozen source cannot borrow the coordinator's declarations."""
        release: Path
        output: Path
        artifacts: dict[str, bytes]
        release, output, artifacts = self.windows_release_fixture()
        source: Path = self.work / "role-source"
        relative: str
        for relative in (*VERIFY.WINDOWS_PE_INPUT_FILES,
                         "policy/verification-manifest.toml",
                         "crates/nevrotick-ui/Cargo.toml",
                         "crates/nevrotick-ui/src/main.rs",
                         "crates/nevrotick-engine/Cargo.toml",
                         "crates/nevrotick-engine/src/bin/nevrotick-observe.rs"):
            destination: Path = source / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, destination)
        policy: Path = source / "policy/verification-manifest.toml"
        original: str = policy.read_text()
        marker: str = "[[windows_release_roles.roles]]"
        first: int = original.index(marker)
        second: int = original.index(marker, first + len(marker))
        self.assertEqual(original.count(marker), 2)
        self.assertIn('role = "observer"', original[second:])
        policy.write_text(original[:second])
        reader: MagicMock
        with patch.object(VERIFY, "windows_pe_reader") as reader, self.assertRaisesRegex(
                VERIFY.ENV.Incomplete, "role binding"):
            VERIFY.export_windows_artifacts(self.work, output, source=source)
        reader.assert_not_called()
        self.assertEqual(list(output.iterdir()), [])
        policy.write_text(original)
        report: dict[str, object] = VERIFY.export_windows_artifacts(self.work, output, source=source)
        self.assertEqual(report["component_role"], "ui")
        self.assertEqual({entry.name: entry.read_bytes() for entry in output.iterdir()}, artifacts)

    def test_windows_export_selects_release_and_preserves_matching_symbols(self):
        release, output, artifacts = self.windows_release_fixture()
        debug = release.with_name("debug")
        debug.mkdir()
        (debug / "nevrotick-ui.exe").write_bytes(b"wrong-debug-control")
        report = VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
        self.assertEqual(report["profile"], "release")
        self.assertEqual(report["target"], "x86_64-pc-windows-msvc")
        self.assertEqual((report["component_role"], report["source_state"]), ("ui", "fixture"))
        self.assertEqual({entry.name: entry.read_bytes() for entry in output.iterdir()}, artifacts)
        self.assertEqual(report["sha256"], digest(artifacts["nevrotick-ui.exe"]))
        self.assertEqual(report["symbols"]["sha256"], digest(artifacts["nevrotick_ui.pdb"]))
        self.assertEqual(Path(report["symbols"]["path"]).name, "nevrotick_ui.pdb")
        observer = report["engine"]
        self.assertEqual((observer["component_role"], observer["source_state"]), ("observer", "experiment"))
        self.assertEqual(Path(observer["path"]).name, "nevrotick-observe.exe")
        self.assertEqual(observer["sha256"], digest(artifacts["nevrotick-observe.exe"]))
        self.assertEqual(observer["symbols"]["sha256"], digest(artifacts["nevrotick_observe.pdb"]))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "existing destinations"):
            VERIFY.export_windows_artifacts(self.work, output, source=ROOT)

    def test_windows_export_checks_the_inspected_ui_bytes_before_any_copy(self):
        release, output, artifacts = self.windows_release_fixture()
        ui = release / "nevrotick-ui.exe"
        inspected = digest(artifacts[ui.name])
        # A trailing byte changes the inspected hash while retaining the PE and PDB identity.
        ui.write_bytes(artifacts[ui.name] + b"\0")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "UI bytes changed after version resource inspection"):
            VERIFY.export_windows_artifacts(self.work, output, source=ROOT, ui_sha256=inspected)
        self.assertEqual(list(output.iterdir()), [])

        ui.write_bytes(artifacts[ui.name])
        report = VERIFY.export_windows_artifacts(self.work, output, source=ROOT, ui_sha256=inspected)
        self.assertEqual(report["sha256"], inspected)
        self.assertEqual({entry.name: entry.read_bytes() for entry in output.iterdir()}, artifacts)

    def test_windows_export_refuses_uninspected_observe_replacement_before_copying(self):
        release, output, artifacts = self.windows_release_fixture()
        ui_digest = digest(artifacts["nevrotick-ui.exe"])
        observe = release / "nevrotick-observe.exe"
        observed_bytes = artifacts[observe.name]
        observe.write_bytes(observed_bytes + b"\0")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Observe bytes changed after version resource inspection"):
            VERIFY.export_windows_artifacts(self.work, output, source=ROOT, ui_sha256=ui_digest,
                                            observe_sha256=digest(observed_bytes))
        self.assertEqual(list(output.iterdir()), [])
        observe.write_bytes(observed_bytes)
        report = VERIFY.export_windows_artifacts(self.work, output, source=ROOT, ui_sha256=ui_digest,
                                                 observe_sha256=digest(observed_bytes))
        self.assertEqual(report["engine"]["sha256"], digest(observed_bytes))
        self.assertEqual((output / observe.name).read_bytes(), observed_bytes)

    def test_windows_export_refuses_the_other_symbol_spelling_before_copying(self):
        release, output, _ = self.windows_release_fixture()
        canonical = release / "nevrotick_observe.pdb"
        alternate = release / "nevrotick-observe.pdb"
        canonical.rename(alternate)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "CodeView basename"):
            VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
        self.assertEqual(list(output.iterdir()), [])
        alternate.rename(canonical)
        report = VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
        self.assertEqual(Path(report["engine"]["symbols"]["path"]).name, canonical.name)

    def test_windows_export_refuses_wrong_guid_or_age_before_copying(self):
        release, output, artifacts = self.windows_release_fixture()
        observe = release / "nevrotick_observe.pdb"
        observed_bytes = artifacts[observe.name]
        # Keep the selected name and the MSF/PDB layout. Change only the identity.
        wrong_age = bytearray(observed_bytes)
        wrong_age[5 * 4096 + 8:5 * 4096 + 12] = (2).to_bytes(4, "little")
        for subject, payload in (("other role", artifacts["nevrotick_ui.pdb"]),
                                 ("different age", wrong_age)):
            with self.subTest(subject=subject):
                observe.write_bytes(payload)
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "PDB GUID or age differs"):
                    VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
                self.assertEqual(list(output.iterdir()), [])
        observe.write_bytes(observed_bytes)
        VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
        self.assertEqual({entry.name: entry.read_bytes() for entry in output.iterdir()}, artifacts)

    def test_windows_export_refuses_missing_or_ambiguous_symbols_before_copying(self):
        release, output, artifacts = self.windows_release_fixture()
        (release / "nevrotick_ui.pdb").unlink()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "matching PDB"):
            VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
        self.assertEqual(list(output.iterdir()), [])

        for name in ("nevrotick-ui.pdb", "nevrotick_ui.pdb"):
            (release / name).write_bytes(artifacts["nevrotick_ui.pdb"])
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "matching PDB"):
            VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
        self.assertEqual(list(output.iterdir()), [])

    def test_windows_engine_artifacts_are_admitted_before_any_ui_copy(self):
        release, output, artifacts = self.windows_release_fixture()
        (release / "nevrotick_observe.pdb").unlink()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "matching PDB"):
            VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
        self.assertEqual(list(output.iterdir()), [])
        for name in ("nevrotick_observe.pdb", "nevrotick-observe.pdb"):
            (release / name).write_bytes(artifacts["nevrotick_observe.pdb"])
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "matching PDB"):
            VERIFY.export_windows_artifacts(self.work, output, source=ROOT)
        self.assertEqual(list(output.iterdir()), [])

    def test_portable_row_keeps_doctests_separate_and_empty_tests_fatal(self):
        rows = dict(VERIFY.commands("portable"))
        self.assertIn("--workspace", rows["compiler"])
        for package in EXPECTED_PACKAGES:
            self.assertIn("--no-tests=fail", rows["product-tests:" + package])
            self.assertIn("--lib", rows["product-tests:" + package])
            self.assertIn("--tests", rows["product-tests:" + package])
            self.assertIn("--doc", rows["doctests:" + package])
        self.assertEqual(set(rows), {"format", "compiler", "clippy", "rustdoc", "host-engine-build",
                                    "product-tests:nevrotick-ui", "product-tests:ntp-wire", "product-tests:time-domain",
                                    "product-tests:ntp-exchange", "product-tests:time-core",
                                    "doctests:nevrotick-ui", "doctests:ntp-wire", "doctests:time-domain",
                                    "doctests:ntp-exchange", "doctests:time-core", "optimized-tests:time-domain",
                                    "optimized-tests:ntp-exchange", "optimized-tests:time-core",
                                    "product-tests:nevrotick-engine", "doctests:nevrotick-engine",
                                    "product-tests:windows-platform", "doctests:windows-platform",
                                    "optimized-tests:nevrotick-engine"})

    def test_ui_report_is_removed_before_protocol_test_command(self):
        self.junit.write_text('<testsuites><testsuite name="nevrotick-ui"><testcase/></testsuite></testsuites>')
        VERIFY.clear_test_report("product-tests:ntp-wire", self.work)
        self.assertFalse(self.junit.exists())
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "JUnit accounting"):
            VERIFY.validate_test_result("product-tests:ntp-wire", "", self.work)

    def test_ordinary_report_cannot_stand_in_for_optimized_execution(self):
        self.junit.write_text('<testsuites><testsuite name="time-domain"><testcase name="debug_neighbor"/>'
                              '</testsuite></testsuites>')
        VERIFY.clear_test_report("optimized-tests:time-domain", self.work)
        self.assertFalse(self.junit.exists())
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "JUnit accounting"):
            VERIFY.validate_test_result("optimized-tests:time-domain", "", self.work)

    def test_optimized_discriminator_from_a_different_package_is_rejected(self):
        self.junit.write_text('<testsuites><testsuite name="ntp-wire">'
                              '<testcase name="release_build_preserves_checked_admission"/>'
                              '</testsuite></testsuites>')
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.validate_test_result("optimized-tests:time-domain", "", self.work)
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.validate_test_result("optimized-tests:ntp-wire", "", self.work)

    def test_linked_test_report_is_rejected_without_removing_its_target(self):
        target = self.work / "other-report"
        target.write_text("retained control")
        self.junit.symlink_to(target)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "linked product test report"):
            VERIFY.clear_test_report("product-tests:ntp-wire", self.work)
        self.assertEqual(target.read_text(), "retained control")

    def test_package_and_aggregate_accounting_require_both_test_layers(self):
        records = [{"lane": kind + ":" + package, "tests": {"package": package, "executed": count}}
                   for package, count in (("nevrotick-ui", 3), ("ntp-wire", 2), ("time-domain", 4), ("ntp-exchange", 6), ("time-core", 8), ("nevrotick-engine", 3), ("windows-platform", 5))
                   for kind in ("product-tests", "doctests")]
        records.append({"lane": "optimized-tests:time-domain", "tests": {
            "package": "time-domain", "executed": 5,
            "test_names": ["release_build_preserves_checked_admission"]}})
        records.append({"lane": "optimized-tests:ntp-exchange", "tests": {
            "package": "ntp-exchange", "executed": 7,
            "test_names": ["release_build_preserves_exchange_admission"]}})
        records.append({"lane": "optimized-tests:time-core", "tests": {
            "package": "time-core", "executed": 9,
            "test_names": ["release_build_preserves_regression_admission"]}})
        records.append({"lane": "optimized-tests:nevrotick-engine", "tests": {
            "package": "nevrotick-engine", "executed": 3,
            "test_names": ["prepare_rejects_entered_runtime_before_native_startup"]}})
        self.assertEqual(VERIFY.summarize_test_counts(records),
                         {"by_package": {"nevrotick-ui": {"product-tests": 3, "doctests": 3},
                                         "ntp-wire": {"product-tests": 2, "doctests": 2},
                                         "time-domain": {"product-tests": 4, "doctests": 4, "optimized-tests": 5},
                                         "ntp-exchange": {"product-tests": 6, "doctests": 6, "optimized-tests": 7},
                                         "time-core": {"product-tests": 8, "doctests": 8, "optimized-tests": 9},
                                         "nevrotick-engine": {"product-tests": 3, "doctests": 3, "optimized-tests": 3},
                                         "windows-platform": {"product-tests": 5, "doctests": 5}},
                          "tests_executed": 31, "doctests_executed": 31, "optimized_tests_executed": 24})
        for incomplete in (records[:-1], records[:-2] + records[-1:], records[:2], records + records[:1],
                           [{"lane": "product-tests:ntp-wire", "tests": {"package": "nevrotick-ui", "executed": 99}}]):
            with self.subTest(records=incomplete), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.summarize_test_counts(incomplete)

    def test_current_native_package_requires_nonempty_ordinary_and_doc_evidence(self):
        rows = dict(VERIFY.commands("portable", schema_version=3))
        self.assertIn("--no-tests=fail", rows["product-tests:windows-platform-native"])
        self.assertIn("--doc", rows["doctests:windows-platform-native"])
        members = (*EXPECTED_PACKAGES, "windows-platform-native")
        records = [{"lane": kind + ":" + package, "tests": {"package": package, "executed": 1}}
                   for package in members for kind in ("product-tests", "doctests")]
        records.extend({"lane": "optimized-tests:" + package, "tests": {"package": package, "executed": 1}}
                       for package in ("time-domain", "ntp-exchange", "time-core", "nevrotick-engine"))
        result = VERIFY.summarize_test_counts(records, schema_version=3)
        self.assertEqual(result["by_package"]["windows-platform-native"], {"product-tests": 1, "doctests": 1})
        for kind in ("product-tests", "doctests"):
            missing = [row for row in records if row["lane"] != kind + ":windows-platform-native"]
            with self.subTest(missing=kind), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.summarize_test_counts(missing, schema_version=3)
            zero = [dict(row, tests=dict(row["tests"], executed=0))
                    if row["lane"] == kind + ":windows-platform-native" else row for row in records]
            with self.subTest(zero=kind), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.summarize_test_counts(zero, schema_version=3)

    def test_unreviewed_package_cannot_supply_test_accounting(self):
        for lane in ("product-tests:other", "doctests:other"):
            with self.subTest(lane=lane), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unreviewed package"):
                VERIFY.validate_test_result(lane, "test result: ok. 1 passed; 0 failed; 0 ignored;", self.work)

    def test_nextest_store_is_writable_without_changing_test_policy(self):
        base = (ROOT / ".config/nextest.toml").read_text()
        result = tomllib.loads(VERIFY.product_nextest(base))
        self.assertEqual(result.pop("store"), {"dir": "/work/target/nextest"})
        self.assertEqual(result, tomllib.loads(base))

    def test_unreviewed_nextest_store_override_is_rejected(self):
        base = (ROOT / ".config/nextest.toml").read_text() + '\n[store]\ndir="/other"\n'
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Unexpected nextest store"):
            VERIFY.product_nextest(base)

    def test_unknown_row_is_not_a_successful_empty_selection(self):
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Unknown"):
            VERIFY.commands("not-admitted")

    def test_missing_sandbox_capability_has_no_host_fallback(self):
        with patch.object(VERIFY.ENV.shutil, "which", return_value=None):
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "host execution fallback is forbidden"):
                VERIFY.sandbox(Path("/compiler"), self.work, self.work, self.work, ["cargo", "test"], None)


class HostEngineArtifactTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="host-engine-export-control-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.work = self.root / "work"
        self.output = self.root / "output"
        self.output.mkdir()
        self.binary = self.work / "target/debug/nevrotick-observe"
        self.binary.parent.mkdir(parents=True)
        self.payload = b"\x7fELFindependent-byte-fixture-never-executed"
        self.binary.write_bytes(self.payload)
        self.binary.chmod(0o700)

    def test_current_binary_bytes_identity_and_owner_execution_are_retained(self):
        artifact = VERIFY.export_host_engine_artifact(self.work, self.output)
        copied = self.output / "nevrotick-observe"
        self.assertEqual(copied.read_bytes(), self.payload)
        self.assertEqual(copied.stat().st_mode & 0o777, 0o700)
        self.assertEqual(artifact, {"path": str(copied), "sha256": digest(self.payload),
                                   "profile": "dev", "target": "x86_64-unknown-linux-gnu",
                                   "binary_name": "nevrotick-observe"})

    def test_missing_linked_or_nonexecutable_source_is_rejected_before_copy(self):
        self.binary.unlink()
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "regular nonlinked"):
            VERIFY.export_host_engine_artifact(self.work, self.output)
        other = self.root / "other"
        other.write_bytes(self.payload)
        other.chmod(0o700)
        self.binary.symlink_to(other)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "regular nonlinked"):
            VERIFY.export_host_engine_artifact(self.work, self.output)
        self.binary.unlink()
        self.binary.write_bytes(self.payload)
        self.binary.chmod(0o600)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "owner-executable"):
            VERIFY.export_host_engine_artifact(self.work, self.output)
        self.assertEqual(list(self.output.iterdir()), [])

    def test_existing_destination_is_unchanged(self):
        destination = self.output / "nevrotick-observe"
        destination.write_bytes(b"preserved-independent-artifact")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "existing destination"):
            VERIFY.export_host_engine_artifact(self.work, self.output)
        self.assertEqual(destination.read_bytes(), b"preserved-independent-artifact")

    def test_corrupted_copy_is_rejected_by_actual_byte_hash(self):
        def corrupt_copy(_origin, target):
            target.write(b"different-independent-bytes")

        with patch.object(VERIFY.shutil, "copyfileobj", side_effect=corrupt_copy):
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "copied bytes changed"):
                VERIFY.export_host_engine_artifact(self.work, self.output)
        self.assertEqual(self.binary.read_bytes(), self.payload)


class AdvisoryAdmissionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="product-advisory-control-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.home = self.root / "cargo"
        for name in ("advisory-dbs/record", "registry/index/record"):
            path = self.home / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("synthetic snapshot bytes")
        self.receipt = self.root / "receipt.json"
        self.lock = "1" * 64
        self.record = {"acquired_unix": 100000, "cargo_home": str(self.home), "files": VERIFY.inventory(self.home),
                       "lockfile_sha256": self.lock}
        self.receipt.write_text(json.dumps(self.record))

    def test_current_complete_snapshot_is_admitted(self):
        self.assertEqual(VERIFY.admit_advisories(self.receipt, 100010, self.lock)[0], self.home)

    def test_stale_future_and_missing_receipts_fail(self):
        for now in (99999, 186401):
            with self.subTest(now=now), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "24 hours"):
                VERIFY.admit_advisories(self.receipt, now, self.lock)
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "current acquisition receipt"):
            VERIFY.admit_advisories(None, 100000, self.lock)

    def test_mutated_snapshot_is_rejected(self):
        (self.home / "advisory-dbs/record").write_text("changed")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "snapshot bytes"):
            VERIFY.admit_advisories(self.receipt, 100010, self.lock)

    def test_snapshot_cannot_supply_cargo_execution_configuration(self):
        (self.home / "config.toml").write_text('[build]\nrustc-wrapper="/untrusted"\n')
        self.record["files"] = VERIFY.inventory(self.home)
        self.receipt.write_text(json.dumps(self.record))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "snapshot bytes"):
            VERIFY.admit_advisories(self.receipt, 100010, self.lock)

    def test_old_graph_receipt_cannot_admit_a_different_lockfile(self):
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "different product lockfile"):
            VERIFY.admit_advisories(self.receipt, 100010, "2" * 64)


class _WindowsLinkInputs(unittest.TestCase):
    """Create a private, inert SDK inventory and linker for the two Windows caller profiles."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory[str] = tempfile.TemporaryDirectory(prefix="product-library-control-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.splat = self.root / "splat"
        self.work = self.root / "work"
        self.work.mkdir()
        self.toolchain = self.root / "toolchain"
        self.policy = json.loads((ROOT / "policy/tool-manifest.json").read_text())
        self.linker = self.toolchain / "lib/rustlib" / self.policy["rust"]["host"] / "bin/rust-lld"
        self.linker.parent.mkdir(parents=True)
        self.linker.write_text("synthetic linker; never executed")
        self.policy["cross_toolchain"]["linker"]["binary_sha256"] = VERIFY.sha256(self.linker)
        (self.root / "policy").mkdir()
        (self.root / "policy/tool-manifest.json").write_text(json.dumps(self.policy))
        suffixes: tuple[str, ...] = ("crt/lib/x86_64", "sdk/lib/um/x86_64", "sdk/lib/ucrt/x86_64")
        for suffix, name in zip(suffixes, ("msvcrt.lib", "kernel32.lib", "ucrt.lib")):
            path: Path = self.splat / suffix / name
            path.parent.mkdir(parents=True)
            path.write_text("synthetic library " + name)
        self.extra_library = self.splat / "sdk/lib/um/x86_64/user32.lib"
        self.extra_library.write_text("independently pinned additional library")
        self.config = self.root / "xwin.json"
        self.config.write_text(json.dumps({"root": str(self.splat),
                                          "library_paths": [str(self.splat / p) for p in suffixes],
                                          "microsoft_inputs": self.policy["cross_toolchain"]["microsoft_inputs"]}))
        self.receipt = self.root / "libraries.json"
        self.receipt.write_text(json.dumps({"files": VERIFY.library_inventory(self.splat),
                                          "acquisition_receipt_sha256": VERIFY.sha256(self.config)}))


class WindowsLibraryAdmissionTests(_WindowsLinkInputs):
    def test_complete_library_tree_and_linker_are_admitted(self):
        directory, files = VERIFY.windows_libraries(
            self.root, self.toolchain, self.config, self.work, self.receipt)
        self.assertEqual(directory, self.splat)
        self.assertEqual(len(files), 4)
        self.assertTrue((self.work / "linker").is_file())

    def test_substituted_bundled_linker_fails_before_wrapper_export(self):
        linker = self.toolchain / "lib/rustlib" / self.policy["rust"]["host"] / "bin/rust-lld"
        linker.write_text("substituted linker; never executed")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "rust-lld executable digest"):
            VERIFY.windows_libraries(self.root, self.toolchain, self.config, self.work, self.receipt)
        self.assertFalse((self.work / "linker").exists())

    def test_unpinned_windows_inputs_fail_before_linker_creation(self):
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "complete library inventory"):
            VERIFY.windows_libraries(self.root, self.toolchain, self.config, self.work, None)
        self.assertFalse((self.work / "linker").exists())

    def test_mutation_outside_three_sample_libraries_is_rejected(self):
        self.extra_library.write_text("substituted user32 library")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "library bytes differ"):
            VERIFY.windows_libraries(self.root, self.toolchain, self.config, self.work, self.receipt)
        self.assertFalse((self.work / "linker").exists())

    def test_inventory_cannot_refer_to_another_acquisition_receipt(self):
        record = json.loads(self.receipt.read_text())
        record["acquisition_receipt_sha256"] = "0" * 64
        self.receipt.write_text(json.dumps(record))
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "different acquisition receipt"):
            VERIFY.windows_libraries(self.root, self.toolchain, self.config, self.work, self.receipt)

    def _link_mounts(self, invocation: list[str], command: list[str], linker_bytes: bytes) -> tuple[Path, Path, str]:
        """Read the configured command and its private mounts or fail before any fixture change."""
        self.assertEqual(invocation[-len(command):], command)
        mount: str = "/toolchain/" + self.linker.relative_to(self.toolchain).as_posix()
        self.assertIn('target.x86_64-pc-windows-msvc.linker="/work/linker"', command)
        for destination in (mount, "/work/linker", "/xwin"):
            self.assertEqual(invocation.count(destination), 1)
            self.assertEqual(invocation[invocation.index(destination) - 2], "--ro-bind")
        staged: Path = Path(invocation[invocation.index(mount) - 1])
        wrapper: Path = Path(invocation[invocation.index("/work/linker") - 1])
        self.assertEqual(Path(invocation[invocation.index("/xwin") - 1]), self.splat)
        self.assertFalse(staged.samefile(self.linker))
        self.assertEqual(staged, wrapper.parent / "build-tools" / mount.lstrip("/"))
        self.assertEqual(staged.stat().st_mode & 0o777, 0o500)
        self.assertEqual(wrapper.stat().st_mode & 0o777, 0o700)
        self.assertEqual(staged.read_bytes(), linker_bytes)
        wrapper_bytes: bytes = wrapper.read_bytes()
        self.assertIn(f"os.execv({mount!r}, ".encode(), wrapper_bytes)
        return staged, wrapper, digest(wrapper_bytes)

    def _change_link_input(self, paths: dict[str, Path], selected: str) -> None:
        """Change just one inert input after both reads, keeping its mode and byte count."""
        before: dict[str, bytes] = {name: path.read_bytes() for name, path in paths.items()}
        target: Path = paths[selected]
        data: bytes = before[selected]
        changed: bytes = data[::-1]
        if selected in ("inventory", "acquisition"):
            changed = data.replace(b'": ', b'":\t', 1)
            self.assertEqual(json.loads(changed), json.loads(data))
        self.assertNotEqual(changed, data)
        self.assertEqual(len(changed), len(data))
        if selected == "staged":
            target.chmod(0o700)
        try:
            target.write_bytes(changed)
        finally:
            if selected == "staged":
                target.chmod(0o500)
        self.assertEqual({name: path.read_bytes() for name, path in paths.items()},
                         {**before, selected: changed})

    def test_configured_windows_link_refuses_linker_drift_before_export(self) -> None:
        """Model the two base link commands and observe the shared final checks at export."""
        scratch: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="link-export-")))
        output: Path = scratch / "output"
        args: argparse.Namespace = argparse.Namespace(
            lane="windows", vendor_dir=self.splat, toolchain_dir=self.toolchain, scratch_root=scratch,
            xwin_config=self.config, xwin_inventory=self.receipt, output_dir=output)
        names: set[str] = {"deny.toml", ".config/nextest.toml", *VERIFY.CHECKER_FILES,
                           *VERIFY.WINDOWS_PE_INPUT_FILES}
        identity: dict[str, str] = {}
        for name in names:
            path: Path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("inert input\n")
            identity[name] = digest(path.read_bytes())

        links: list[tuple[str, list[str]]] = [
            (label, command) for label, command in VERIFY.commands("windows", schema_version=2)
            if label in ("windows-link", "windows-engine-link")]
        self.assertEqual([label for label, _ in links], ["windows-link", "windows-engine-link"])
        files: dict[str, Path] = {"original": self.linker, "library": self.extra_library,
                                  "inventory": self.receipt, "acquisition": self.config}
        original: dict[str, bytes] = {key: path.read_bytes() for key, path in files.items()}
        library_error: str = "Microsoft library inputs changed during product verification."
        refusals: dict[str, str] = {
            "original": "rust-lld executable digest differs from the reviewed tool manifest.",
            "wrapper": "Windows linker wrapper digest changed before export.",
            "staged": "Staged Windows tool digest changed before export: rust-lld",
            "library": library_error, "inventory": library_error, "acquisition": library_error,
        }
        for selected in ("healthy", *refusals, "restored"):
            with self.subTest(selected=selected):
                self.assertEqual({key: path.read_bytes() for key, path in files.items()}, original)
                mounted: list[tuple[Path, Path, str]] = []

                def run(invocation: list[str], **_kwargs: object) -> dict[str, object]:
                    """Observe the selected read-only mounts. Never execute the fixture bytes."""
                    result: dict[str, object] = {"command": invocation, "exit_code": 0, "failure": None, "output": ""}
                    if "test_windows_pe.py" in invocation:
                        result["output"] = "Ran 1 test in 0.001s\n\nOK\n"
                        return result
                    command: list[str] = links[len(mounted)][1]
                    mounted.append(self._link_mounts(invocation, command, original["original"]))
                    if len(mounted) == 2 and selected in refusals:
                        staged: Path
                        wrapper: Path
                        staged, wrapper, _ = mounted[-1]
                        self._change_link_input({**files, "staged": staged, "wrapper": wrapper}, selected)
                    return result

                report: dict[str, object] = {"status": "incomplete"}
                with (patch.object(VERIFY, "admit_product",
                                   side_effect=lambda _: ({"schema_version": 2}, identity.copy())),
                      patch.object(VERIFY, "admit_vendor", return_value={}),
                      patch.object(VERIFY, "admit_tools", return_value={}),
                      patch.object(VERIFY, "commands", return_value=links),
                      patch.object(VERIFY, "boundary_control"),
                      patch.object(VERIFY, "require_slint_capture", return_value=False),
                      patch.object(VERIFY.ENV, "run", side_effect=run),
                      patch.object(VERIFY, "export_windows_build") as export,
                      redirect_stdout(io.StringIO())):
                    refusal: str | None = None
                    try:
                        VERIFY.execute(self.root, args, report)
                    except VERIFY.ENV.Incomplete as error:
                        refusal = str(error)
                    finally:
                        if selected in files:
                            files[selected].write_bytes(original[selected])
                    if selected in refusals:
                        self.assertEqual(export.call_count, 0, "exported changed link inputs")
                    else:
                        export.assert_called_once()
                        self.assertEqual(export.call_args.args[1], output)
                        self.assertIs(export.call_args.kwargs["report"], report)
                    self.assertEqual(refusal, refusals.get(selected))
                self.assertEqual(len(mounted), 2)
                self.assertEqual(mounted[0], mounted[1])
                self.assertFalse(any(path.exists() for path in mounted[0][:2]))
                lanes: list[dict[str, object]] = [_fixture_object(row) for row in _fixture_array(report["lanes"])]
                self.assertEqual(lanes[0]["lane"], "windows-pe-controls")
                self.assertEqual(
                    [(row["lane"], row["command"], row["exit_code"], row["failure"]) for row in lanes[1:]],
                    [(label, command, 0, None) for label, command in links])
                self.assertEqual(report["windows_linker"], {"path": str(self.linker),
                                                           "sha256": digest(original["original"]),
                                                           "wrapper_sha256": mounted[0][2]})
                self.assertEqual(report["xwin_config_sha256"], digest(original["acquisition"]))
                self.assertEqual(report["xwin_inventory_sha256"], digest(original["inventory"]))
                self.assertEqual(report["windows_library_sha256"], json.loads(original["inventory"])["files"])
                self.assertFalse(output.exists())


class WindowsUiToolAdmissionTests(_WindowsLinkInputs):
    def setUp(self) -> None:
        """Extend the link inputs with five pinned paths, including two equal LLVM libraries."""
        super().setUp()
        root: Path = self.root
        self.compiler = root / "llvm/bin/llvm-rc"
        rust: Path = self.toolchain / "lib/rustlib/x86_64-unknown-linux-gnu"
        self.files: dict[str, tuple[Path, bytes]] = {
            "/tools/llvm/bin/llvm-rc": (self.compiler, b"reviewed compiler"),
            "/tools/llvm/lib/libLLVM.so.22.1": (root / "llvm/lib/libLLVM.so.22.1", b"compiler library"),
            "/toolchain/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-readobj": (
                rust / "bin/llvm-readobj", b"reviewed reader"),
            "/toolchain/lib/rustlib/x86_64-unknown-linux-gnu/lib/libLLVM.so.23.1-rust-1.101.0-stable": (
                rust / "lib/libLLVM.so.23.1-rust-1.101.0-stable", b"reader library"),
            "/toolchain/lib/libLLVM.so.23.1-rust-1.101.0-stable": (
                self.toolchain / "lib/libLLVM.so.23.1-rust-1.101.0-stable", b"reader library"),
        }
        for tool, payload in self.files.values():
            tool.parent.mkdir(parents=True, exist_ok=True)
            tool.write_bytes(payload)
            tool.chmod(0o700 if tool.parent.name == "bin" else 0o600)

        # Select small inert fixture bytes without replacing the production
        # filesystem checks or digest calculation.
        pins: dict[str, tuple[int, str]] = {
            mount: (len(payload), digest(payload)) for mount, (_, payload) in self.files.items()
        }
        self.enterContext(patch.object(VERIFY, "WINDOWS_UI_TOOL_PINS", pins))

    @staticmethod
    def _version_inputs(directory: Path, *_args: object) -> dict[str, str]:
        """Supply a fixed generation and distinct RC inputs for the modeled tool invocations."""
        tree: Path = directory / "generation/tree"
        (tree / "rc").mkdir(parents=True)
        files: dict[str, bytes] = {"receipt.json": b"{}", "rc/ui.rc": b"ui", "rc/observe.rc": b"observe"}
        for name, data in files.items():
            (tree / name).write_bytes(data)
        return {name: digest(data) for name, data in files.items()}

    def _resource_command(self, invocation: list[str], staged: dict[str, Path]) -> str:
        """Inspect the caller's real mounts and model only command effects with inert PE and LLVM fixtures."""
        if __package__:
            from . import test_windows_pe as pe, test_windows_versioninfo as versions
        else:
            import test_windows_pe as pe
            import test_windows_versioninfo as versions

        options: list[str] = invocation[:invocation.index("--")]
        command: list[str] = invocation[invocation.index("--", len(options) + 1) + 1:]

        def mounted(destination: str, flag: str = "--ro-bind") -> Path:
            """Require the unique selected bind before reading or writing a modeled command input."""
            self.assertEqual(options.count(destination), 1, destination)
            index: int = options.index(destination)
            self.assertEqual(options[index - 2], flag)
            return Path(options[index - 1])

        def tools(*destinations: str) -> None:
            """Check both role calls read the same private tool copies at the requested loader paths."""
            self.assertCountEqual([arg for arg in options if arg in self.files], destinations)
            for destination in destinations:
                path: Path = mounted(destination)
                original: Path
                data: bytes
                original, data = self.files[destination]
                self.assertFalse(path.samefile(original))
                self.assertEqual(path.read_bytes(), data)
                self.assertEqual(path.stat().st_mode & 0o777, 0o500 if "/bin/" in destination else 0o400)
                self.assertEqual(staged.setdefault(destination, path), path)

        if command == list(VERIFY.MSIX_CALENDAR_COMMAND):
            return ""
        if "test_windows_pe.py" in command or "test_windows_versioninfo.py" in command:
            return "Ran 1 test in 0.001s\n\nOK\n"
        if command[0] == "python3":
            self.assertEqual(command[1:-1], ["-I", "-B", "scripts/windows_versioninfo_expectation.py"])
            name: str = {"ui": "nevrotick-ui.exe", "observe": "nevrotick-observe.exe"}[command[-1]]
            return json.dumps({"fixed": versions._FIXED, "strings": {"OriginalFilename": name},
                               "translation": [1033, 1200]})
        if command[0] == VERIFY.RC_COMPILER:
            self.assertEqual(command, list(VERIFY.VERSION_COMPILE_COMMAND))
            tools(VERIFY.RC_COMPILER, VERIFY.RC_LIBRARY)
            rc: bytes = mounted("/metadata-input/version.rc").read_bytes()
            (mounted("/metadata-build", "--bind") / "version.res").write_bytes(rc + b".res")
            return ""
        reader_library: str = "/toolchain/" + VERIFY.READOBJ_LIBRARY
        if command[0] == "cargo":
            tools(VERIFY.LINKER_LLVM, reader_library)
            self.assertEqual(staged[VERIFY.LINKER_LLVM], staged[reader_library])
            private: Path = mounted("/work/linker").parent / "build-tools"
            self.assertEqual(private.stat().st_mode & 0o777, 0o700)
            self.assertTrue(all(path.is_relative_to(private) for path in staged.values()))
            binary: str = command[command.index("--bin") + 1]
            ui: bool = binary == "nevrotick-ui"
            if ui:
                self.assertEqual(options[options.index("NEVROTICK_UI_VERSIONINFO_SHA256") + 1], digest(b"ui.res"))
                self.assertEqual(mounted("/work/metadata/ui.res").read_bytes(), b"ui.res")
            else:
                self.assertEqual(binary, "nevrotick-observe")
                resource: str = f"/work/metadata/observe-{digest(b'observe.res')}.res"
                self.assertEqual(command[-1], "link-arg=" + resource)
                self.assertEqual(mounted(resource).read_bytes(), b"observe.res")
            build: Path = mounted("/work", "--bind") / "target/x86_64-pc-windows-msvc/release"
            build.mkdir(parents=True, exist_ok=True)
            image: bytearray = (pe._image(2, pdb_path="nevrotick_ui.pdb", guid=pe._UI_GUID) if ui else
                                pe._image(3, pdb_path="nevrotick_observe.pdb", guid=pe._OBSERVE_GUID))
            (build / (binary + ".exe")).write_bytes(image)
            return ""
        reader: str = "/toolchain/" + VERIFY.READOBJ
        self.assertEqual(command[0], reader)
        tools(reader, reader_library)
        if command[1] == "--coff-imports":
            return f"File: {command[-1]}\nFormat: COFF-x86-64\nArch: x86_64\nAddressSize: 64bit\n"
        self.assertEqual(command[1:-1], ["--file-headers", "--coff-resources"])
        filename: str = Path(command[-1]).name
        field: bytes = versions.record("OriginalFilename", (filename + "\0").encode("utf-16-le"), 1)
        payload: bytes = versions.version_resource(fields=(field,))
        if filename == "nevrotick-ui.exe":
            return versions.readout(payload, manifest=versions._MANIFEST)
        return versions.readout(payload).replace("nevrotick-ui.exe", filename).replace(
            "IMAGE_SUBSYSTEM_WINDOWS_GUI (0x2)", "IMAGE_SUBSYSTEM_WINDOWS_CUI (0x3)")

    def test_schema3_resource_tools_before_export(self) -> None:
        """Require original identities and private copies through both readbacks and the export decision."""
        scratch: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="resource-export-")))
        output: Path = scratch / "output"
        selected: Path = self.root / "selected-rc"
        selected.symlink_to(self.compiler)
        alternate: Path = self.compiler.with_name("alternate-rc")
        shutil.copy(self.compiler, alternate)
        originals: dict[str, Path] = {mount: path for mount, (path, _) in self.files.items()}
        pins: dict[str, str] = {mount: digest(data) for mount, (_, data) in self.files.items()}
        records: dict[str, dict[str, str]] = {
            mount: {"path": str(path), "sha256": pins[mount]} for mount, path in originals.items()}
        rc: str = VERIFY.RC_COMPILER
        # The other executable passes admission independently, including its sibling library.
        self.assertEqual(VERIFY.admit_windows_ui_tools(self.toolchain, alternate), {
            mount: (path, pins[mount]) for mount, path in {**originals, rc: alternate}.items()})

        args: argparse.Namespace = argparse.Namespace(
            lane="windows", vendor_dir=self.splat, toolchain_dir=self.toolchain, scratch_root=scratch,
            xwin_config=self.config, xwin_inventory=self.receipt, output_dir=output, llvm_rc=selected)
        names: set[str] = {"deny.toml", ".config/nextest.toml", *VERIFY.CHECKER_FILES, *VERIFY.UI_TEXT_CHECKER_FILES,
                           *VERIFY.UI_NATIVE_INPUT_CHECKER_FILES, *VERIFY.WINDOWS_PE_INPUT_FILES,
                           *VERIFY.WINDOWS_UI_INPUT_FILES, VERIFY.MSIX_CALENDAR_RUST}
        identity: dict[str, str] = {}
        for name in names:
            path: Path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, path)
            identity[name] = digest(path.read_bytes())
        links: list[tuple[str, list[str]]] = [
            (label, command) for label, command in VERIFY.commands("windows", schema_version=3)
            if label in ("windows-link", "windows-engine-link")]
        self.assertEqual([label for label, _ in links], ["windows-link", "windows-engine-link"])
        self.enterContext(patch.object(sys, "path", sys.path.copy()))
        self.enterContext(patch.object(VERIFY, "admit_product",
                                       side_effect=lambda _: ({"schema_version": 3}, identity.copy())))
        self.enterContext(patch.object(VERIFY, "admit_vendor", return_value={}))
        self.enterContext(patch.object(VERIFY, "admit_tools", return_value={}))
        self.enterContext(patch.object(VERIFY, "boundary_control"))
        self.enterContext(patch.object(VERIFY, "native_input_control_commands", return_value=[]))
        self.enterContext(patch.object(VERIFY, "text_contract_commands", return_value=[]))
        self.enterContext(patch.object(VERIFY, "commands", return_value=links))
        self.enterContext(patch.object(VERIFY, "metadata_reference", return_value=(None, {})))
        self.enterContext(patch.object(VERIFY, "generate_windows_metadata", side_effect=self._version_inputs))

        cases: list[tuple[str, str, str | None]] = [("healthy", "", None)]
        for mount in originals:
            error: str = f"Unadmitted Windows UI version tool input: {Path(mount).name}"
            cases.extend([("before", mount, error), ("original", mount, error)])
            # One staged file backs the two separately admitted Rust LLVM paths.
            if mount != VERIFY.LINKER_LLVM:
                cases.append(("staged", mount, f"Staged Windows tool digest changed before export: {Path(mount).name}"))
        cases.append(("rebind", rc, "Windows version resource source or tool custody is incomplete."))
        cases.append(("restored", "", None))
        expected_lanes: list[str] = ["windows-msix-calendar-source", "ui-versioninfo-controls", "windows-pe-controls"]
        for role, label in (("ui", "windows-link"), ("observe", "windows-engine-link")):
            expected_lanes.extend([f"{role}-versioninfo-expectation", f"{role}-versioninfo-compile", label,
                                   f"{role}-versioninfo-readback", f"{role}-static-import-readback"])

        for phase, mount, expected_error in cases:
            with self.subTest(phase=phase, mount=mount):
                self.assertEqual(selected.resolve(strict=True), self.compiler)
                self.assertEqual({key: digest(path.read_bytes()) for key, path in originals.items()}, pins)
                report: dict[str, object] = {"status": "incomplete"}
                staged: dict[str, Path] = {}
                retired: list[Path] = []

                def run(invocation: list[str], **_kwargs: object) -> dict[str, object]:
                    """Never execute the inert tools or the modeled child command."""
                    return {"command": invocation, "exit_code": 0, "failure": None,
                            "output": self._resource_command(invocation, staged)}

                def inspect(directory: Path, _generation: str, _run: object, **_kwargs: object) -> dict[str, object]:
                    """Change just one input after both successful role reads, before final admission."""
                    retired.append(directory)
                    self.assertEqual(staged.keys(), originals.keys())
                    self.assertEqual(len(set(staged.values())), 4)
                    expected: dict[Path, bytes] = {
                        path: path.read_bytes() for path in (*originals.values(), *staged.values())}
                    if phase == "rebind":
                        selected.unlink()
                        selected.symlink_to(alternate)
                        self.assertEqual(selected.resolve(strict=True), alternate)
                    elif phase in ("original", "staged"):
                        target: Path = (originals if phase == "original" else staged)[mount]
                        mode: int = target.stat().st_mode & 0o777
                        data: bytes = expected[target][::-1]
                        self.assertNotEqual(data, expected[target])
                        target.chmod(mode | 0o200)
                        try:
                            target.write_bytes(data)
                        finally:
                            target.chmod(mode)
                        expected[target] = data
                    self.assertEqual({path: path.read_bytes() for path in expected}, expected)
                    return {}

                with (patch.object(VERIFY.ENV, "run", side_effect=run) as launch,
                      patch.object(VERIFY, "inspect_windows_msix", side_effect=inspect) as inspection,
                      patch.object(VERIFY, "export_windows_build") as export,
                      redirect_stdout(io.StringIO())):
                    refusal: str | None = None
                    try:
                        if phase == "before":
                            originals[mount].write_bytes(self.files[mount][1][::-1])
                        VERIFY.execute(self.root, args, report)
                    except VERIFY.ENV.Incomplete as error:
                        refusal = str(error)
                    finally:
                        if phase in ("before", "original"):
                            originals[mount].write_bytes(self.files[mount][1])
                        if phase == "rebind":
                            selected.unlink()
                            selected.symlink_to(self.compiler)
                    if expected_error is None:
                        export.assert_called_once()
                        self.assertEqual(export.call_args.args[1], output)
                        self.assertIs(export.call_args.kwargs["report"], report)
                    else:
                        export.assert_not_called()
                        self.assertEqual(report["status"], "incomplete")
                    self.assertEqual(refusal, expected_error)
                    self.assertFalse(any(scratch.iterdir()))
                    if phase == "before":
                        launch.assert_not_called()
                        inspection.assert_not_called()
                        continue
                    inspection.assert_called_once()
                self.assertFalse(any(path.exists() for path in (*retired, *staged.values())))
                lanes: list[dict[str, object]] = [_fixture_object(row) for row in _fixture_array(report["lanes"])]
                for role in ("ui", "observe"):
                    self.assertEqual(_fixture_object(report[role + "_versioninfo"])["tools"], records)
                self.assertEqual([(row["lane"], row["exit_code"], row["failure"]) for row in lanes],
                                 [(lane, 0, None) for lane in expected_lanes])

    def test_admits_exact_compiler_reader_and_libraries(self):
        expected = {mount: (tool, digest(payload)) for mount, (tool, payload) in self.files.items()}
        self.assertEqual(VERIFY.admit_windows_ui_tools(self.toolchain, self.compiler), expected)

    def test_stages_private_copies_for_the_resource_tools_and_llvm_aliases(self):
        admitted = VERIFY.admit_windows_ui_tools(self.toolchain, self.compiler)
        scratch = self.root / "build-tools"
        staged = VERIFY.stage_windows_build_tools(scratch, admitted)
        self.assertEqual(staged.keys(), self.files.keys())
        self.assertEqual(scratch.stat().st_mode & 0o777, 0o700)
        for mount, (original, payload) in self.files.items():
            with self.subTest(mount=mount):
                copied, pin = staged[mount]
                self.assertTrue(copied.is_relative_to(scratch))
                self.assertFalse(copied.samefile(original))
                self.assertEqual(copied.read_bytes(), payload)
                self.assertEqual(pin, digest(payload))
                self.assertEqual(copied.stat().st_mode & 0o777, 0o500 if "/bin/" in mount else 0o400)
        self.assertEqual(staged[VERIFY.LINKER_LLVM], staged[f"/toolchain/{VERIFY.READOBJ_LIBRARY}"])

    def test_staging_refuses_compiler_changed_after_admission(self):
        admitted = VERIFY.admit_windows_ui_tools(self.toolchain, self.compiler)
        original = self.compiler.read_bytes()
        self.compiler.write_bytes(original[::-1])
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, r"snapshot digest.*llvm-rc"):
            VERIFY.stage_windows_build_tools(self.root / "build-tools", admitted)

    def test_refuses_unselected_or_missing_binary_and_library_inputs(self):
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "--llvm-rc"):
            VERIFY.admit_windows_ui_tools(self.toolchain, None)

        for mount, (tool, payload) in self.files.items():
            with self.subTest(mount=mount):
                mode = tool.stat().st_mode & 0o777
                tool.unlink()
                try:
                    with self.assertRaises((FileNotFoundError, VERIFY.ENV.Incomplete)) as refused:
                        VERIFY.admit_windows_ui_tools(self.toolchain, self.compiler)
                    self.assertIn(tool.name, str(refused.exception))
                finally:
                    tool.write_bytes(payload)
                    tool.chmod(mode)

    def test_refuses_same_length_substituted_binary_and_library_inputs(self):
        for mount, (tool, payload) in self.files.items():
            with self.subTest(mount=mount):
                tool.write_bytes(b"x" * len(payload))
                try:
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "Unadmitted Windows UI version tool input") as refused:
                        VERIFY.admit_windows_ui_tools(self.toolchain, self.compiler)
                    self.assertIn(tool.name, str(refused.exception))
                finally:
                    tool.write_bytes(payload)


class SlintCaptureControls(unittest.TestCase):
    """Capture opt-in and binary image custody controls; no renderer executes."""

    def test_capture_uses_one_fixed_dev_ui_debug_override_without_test_mode(self):
        expected = ["cargo", "--config", "profile.dev.package.nevrotick-ui.debug=0", "rustc",
                    "--frozen", "--offline", "--jobs", "6", "--package", "nevrotick-ui",
                    "--example", "capture", "--", "-C", "strip=debuginfo"]
        self.assertEqual(VERIFY.slint_capture_build_command(), expected)
        self.assertNotIn("--profile", expected)
        self.assertNotIn("--test", expected)

    def test_capture_debug_override_never_leaks_into_ordinary_build_rows(self):
        for lane in ("portable", "windows", "dependencies"):
            for schema, patches in ((2, ()), (3, ("spin_on", "accesskit_windows"))):
                rows = VERIFY.commands(lane, schema_version=schema, patched_packages=patches)
                for label, command in rows:
                    with self.subTest(lane=lane, schema=schema, label=label):
                        self.assertFalse(any("profile.dev.package.nevrotick-ui.debug" in arg for arg in command))
                        self.assertNotIn("strip=debuginfo", command)
                        self.assertNotIn("debuginfo=0", command)

    def test_capture_requires_explicit_portable_sdk_and_external_output(self):
        args = argparse.Namespace(lane="portable",linux_sdk_dir=Path("/owned/sdk"),
                                  output_dir=Path("/owned/new-output"),capture_slint=True)
        self.assertTrue(VERIFY.require_slint_capture(args,{"schema_version":3}))
        for name,value in (("lane","windows"),("linux_sdk_dir",None),("output_dir",None),
                           ("capture_slint",1)):
            before = getattr(args,name)
            setattr(args,name,value)
            with self.subTest(field=name),self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.require_slint_capture(args,{"schema_version":3})
            setattr(args,name,before)
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.require_slint_capture(args,{"schema_version":2})
        args.capture_slint = False
        self.assertFalse(VERIFY.require_slint_capture(args,{"schema_version":2}))

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.work = Path(temporary.name)
        self.source = self.work / "slint-captures"
        self.source.mkdir()
        self.output = self.work / "output"
        self.output.mkdir()
        # Independent expected matrix, not supplied by the production helper.
        self.expected = {f"{mode}-{page}-{width}.ppm":width
            for width in (640,1080)
            for mode,pages in (("simple",("status","settings","about")),
                              ("power",("status","sources","statistics","diagnostics","settings","about")))
            for page in pages}
        self.expected.update({"source-invalid-1080.ppm":1080,"interval-invalid-1080.ppm":1080,
                              "interval-invalid-640.ppm":640,"source-add-ntp-1080.ppm":1080,
                              "source-review-1080.ppm":1080,"source-empty-640.ppm":640,
                              "source-empty-1080.ppm":1080})
        self.expected = {name:(width,780) for name,width in self.expected.items()}
        self.expected.update({"recovery-640.ppm":(640,780), "recovery-1080.ppm":(1080,780),
            "recovery-invalid-640.ppm":(640,780), "recovery-leave-640x600.ppm":(640,600),
            "recovery-invalid-640x600.ppm":(640,600),
            "interval-invalid-640x600.ppm":(640,600),
            "notifications-simple-640x600.ppm":(640,600),
            "personal-simple-640x600.ppm":(640,600),
            "quit-warning-top-640x600.ppm":(640,600), "quit-warning-bottom-640x600.ppm":(640,600),
            "quit-warning-long-top-640x600.ppm":(640,600), "quit-warning-long-bottom-640x600.ppm":(640,600),
            "service-simple-640.ppm":(640,780), "service-power-640x600.ppm":(640,600),
            "diagnostic-report-640.ppm":(640,780), "diagnostic-report-1080.ppm":(1080,780),
            "diagnostic-collection-640x600.ppm":(640,600), "diagnostic-correction-640x600.ppm":(640,600),
            "policy-ntp-review-640x600.ppm":(640,600), "policy-ntp-review-1080x780.ppm":(1080,780),
            "policy-observe-review-640x600.ppm":(640,600), "policy-observe-review-1080x780.ppm":(1080,780),
            "sources-query-640x600.ppm":(640,600), "sources-no-match-640x600.ppm":(640,600),
            "source-details-640x600.ppm":(640,600)})
        for name,(width,height) in self.expected.items():
            with (self.source/name).open("wb") as stream:
                stream.write(f"P6\n{width} {height}\n255\n".encode("ascii"))
                stream.truncate(len(f"P6\n{width} {height}\n255\n")+width*height*3)

    def test_exact_selected_frame_set_exports_with_bound_dimensions_and_hashes(self):
        report = VERIFY.export_slint_captures(self.work,self.output)
        self.assertEqual(set(report["files"]),set(self.expected))
        for name,record in report["files"].items():
            self.assertEqual((record["width"],record["height"]),self.expected[name])
            self.assertEqual(record["sha256"],VERIFY.sha256(self.output/"slint-captures"/name))

    def test_extra_truncated_or_linked_frame_rejects_before_export(self):
        extra = self.source/"unexpected.ppm"
        extra.write_bytes(b"Unlisted data")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete,"inventory"):
            VERIFY.export_slint_captures(self.work,self.output)
        extra.unlink()
        target = self.source/"simple-status-640.ppm"
        before = target.read_bytes()
        target.write_bytes(before[:-1])
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete,"truncated"):
            VERIFY.export_slint_captures(self.work,self.output)
        target.unlink()
        target.symlink_to(self.source/"simple-about-640.ppm")
        with self.assertRaisesRegex(VERIFY.ENV.Incomplete,"linked"):
            VERIFY.export_slint_captures(self.work,self.output)
        self.assertFalse((self.output/"slint-captures").exists())


class SlintSdkExecutionControls(unittest.TestCase):
    """SDK lane/custody integration controls; no subprocess or library executes."""

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.project = self.root / "project"
        self.project.mkdir()
        names = ("Cargo.lock", "deny.toml", ".config/nextest.toml", *VERIFY.CHECKER_FILES,
                 *VERIFY.UI_TEXT_CHECKER_FILES, *VERIFY.UI_NATIVE_INPUT_CHECKER_FILES)
        for name in names:
            path = self.project / name
            path.parent.mkdir(parents=True,exist_ok=True)
            if (ROOT / name).is_file():
                shutil.copyfile(ROOT / name,path)
            else:
                path.write_text("Inert mocked text checker; never executed")
        (self.project / VERIFY.SDK.POLICY).parent.mkdir(exist_ok=True)
        (self.project / VERIFY.SDK.POLICY).write_text("Inert mocked SDK policy; never parsed")
        self.identity = {name:VERIFY.sha256(self.project / name) for name in names}
        for name in ("vendor","toolchain","scratch","sdk"):
            (self.root / name).mkdir()
        self.args = argparse.Namespace(lane="portable",vendor_dir=self.root/"vendor",
            toolchain_dir=self.root/"toolchain",scratch_root=self.root/"scratch",
            nextest=None,deny=None,output_dir=None,linux_sdk_dir=self.root/"sdk")

    def invoke(self,policy):
        with patch.object(VERIFY,"admit_product",return_value=(policy,dict(self.identity))), \
                patch.object(VERIFY,"admit_vendor",return_value={}), \
                patch.object(VERIFY,"admit_tools",return_value={}), \
                patch.object(VERIFY,"commands",return_value=[]), \
                patch.object(VERIFY,"text_contract_commands",return_value=[]), \
                patch.object(VERIFY,"native_input_control_commands",return_value=[]), \
                patch.object(VERIFY,"boundary_control"), \
                patch.object(VERIFY,"summarize_test_counts",return_value={}), \
                patch.object(VERIFY.ENV,"run") as subprocess:
            try:
                VERIFY.execute(self.project,self.args,{})
            finally:
                subprocess.assert_not_called()

    def test_sdk_wrong_lane_or_legacy_profile_rejects_before_native_input(self):
        for lane,schema in (("windows",3),("dependencies",3),("portable",2)):
            self.args.lane = lane
            with self.subTest(lane=lane,schema=schema),patch.object(VERIFY.SDK,"admit") as native:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete,"only to portable Slint"):
                    self.invoke({"schema_version":schema})
                native.assert_not_called()

    def test_sdk_drift_rejects_and_omitted_sdk_preserves_default_execution(self):
        with patch.object(VERIFY.SDK,"admit",side_effect=[{"fixture":"before"},{"fixture":"after"}]) as native:
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete,"SDK inputs changed"):
                self.invoke({"schema_version":3})
            self.assertEqual(native.call_count,2)
        self.args.linux_sdk_dir = None
        with patch.object(VERIFY.SDK,"admit") as native:
            self.invoke({"schema_version":2})
            native.assert_not_called()


class NativeInputExecutionControls(unittest.TestCase):
    """Reach actual pre-Cargo dispatch with an explicitly simulated runner."""

    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="native-input-row-control-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.project = self.root / "project"
        self.project.mkdir()
        names = ("Cargo.lock", "deny.toml", ".config/nextest.toml", *VERIFY.CHECKER_FILES,
                 *VERIFY.UI_TEXT_CHECKER_FILES, *VERIFY.UI_NATIVE_INPUT_CHECKER_FILES)
        for name in names:
            path = self.project / name
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, path)
        self.identity = {name: VERIFY.sha256(self.project / name) for name in names}
        for name in ("vendor", "toolchain", "scratch"):
            (self.root / name).mkdir()
        self.args = argparse.Namespace(lane="portable", vendor_dir=self.root / "vendor",
            toolchain_dir=self.root / "toolchain", scratch_root=self.root / "scratch",
            nextest=None, deny=None, output_dir=None)

    def invoke(self, output, report, *, accepted):
        simulated = []
        def runner(command, **_kwargs):
            simulated.append(command)
            return {"exit_code": 0, "failure": None,
                    "output": output if command[0] == "python3" else ""}
        with patch.object(VERIFY, "admit_product", return_value=({"schema_version": 3}, dict(self.identity))), \
                patch.object(VERIFY, "admit_vendor", return_value={}), \
                patch.object(VERIFY, "admit_tools", return_value={}), \
                patch.object(VERIFY, "commands", return_value=[("format", ["SIMULATED-CARGO-NEVER-EXECUTED"])]) as cargo, \
                patch.object(VERIFY, "text_contract_commands", return_value=[]), \
                patch.object(VERIFY, "boundary_control"), \
                patch.object(VERIFY, "summarize_test_counts", return_value={}), \
                patch.object(VERIFY, "sandbox", side_effect=lambda *_args, **_context: _args[4]), \
                patch.object(VERIFY.ENV, "run", side_effect=runner):
            if accepted:
                VERIFY.execute(self.project, self.args, report)
                self.assertEqual(len(simulated), 2)
                self.assertEqual(simulated[-1], ["SIMULATED-CARGO-NEVER-EXECUTED"])
                cargo.assert_called_once()
            else:
                with self.assertRaises(VERIFY.ENV.Incomplete):
                    VERIFY.execute(self.project, self.args, report)
                self.assertEqual(len(simulated), 1)
                cargo.assert_not_called()
        self.assertEqual(simulated[0], VERIFY.native_input_control_commands("portable", schema_version=3)[0][1])

    def test_empty_zero_skipped_or_failed_native_input_controls_stop_before_cargo(self):
        for output in ("", "Ran 0 tests in 0.1s\n\nOK\n",
                       "Ran 1 test in 0.1s\n\nOK (skipped=1)\n",
                       "Ran 1 test in 0.1s\n\nFAILED\n"):
            report = {}
            with self.subTest(output=output):
                self.invoke(output, report, accepted=False)
                self.assertEqual([row["lane"] for row in report["lanes"]], ["ui-native-input-controls"])
                self.assertNotIn("executed_controls", report["lanes"][0])
                self.assertNotEqual(report.get("status"), "passed")

    def test_nonempty_native_input_result_is_recorded_before_simulated_cargo(self):
        report = {}
        self.invoke("Ran 2 tests in 0.1s\n\nOK\n", report, accepted=True)
        self.assertEqual(report["lanes"][0]["executed_controls"], 2)
        self.assertEqual(report["status"], "passed")
        for name in VERIFY.UI_NATIVE_INPUT_CHECKER_FILES:
            self.assertEqual(report["checker_sha256"][name], self.identity[name])


if __name__ == "__main__":
    unittest.main()
