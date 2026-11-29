"""Independent evidence-admission controls; execute no compiler or Windows process."""
from __future__ import annotations

import copy
import importlib.util
from pathlib import Path
import json
import os
import struct
import tempfile
import unittest
import hashlib
from types import ModuleType, SimpleNamespace
from typing import Callable
from unittest.mock import MagicMock, patch

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("allocation_observation_test", ROOT / "scripts/verify-time-domain-windows-allocation.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
PE_SPEC: importlib.machinery.ModuleSpec | None = importlib.util.spec_from_file_location(
    "allocation_independent_pe_fixtures", Path(__file__).with_name("test_windows_pe.py"))
if PE_SPEC is None or PE_SPEC.loader is None:
    raise RuntimeError("Independent PE/PDB fixture module is unavailable.")
PE_FIXTURES: ModuleType = importlib.util.module_from_spec(PE_SPEC)
PE_SPEC.loader.exec_module(PE_FIXTURES)


def observer_files(directory: Path, *, name: str = "observer.exe", flags: int = 0x4160) -> Path:
    """Encode complete inert PE/PDB bytes independently of the production reader."""
    image: Path = directory / name
    data: bytearray = PE_FIXTURES._image(3, pdb_path=image.with_suffix(".pdb").name)
    struct.pack_into("<H", data, 0x98 + 70, flags)
    image.write_bytes(data)
    image.with_suffix(".pdb").write_bytes(PE_FIXTURES._pdb())
    return image


def observer_build_receipt(directory: Path) -> tuple[Path, Path]:
    """Freeze a synthetic build record for actual native receiving controls."""
    image: Path = observer_files(directory, name="NevroTick-" + "0" * 32 + ".exe")
    pair: MODULE.ObserverPair = MODULE.observer_pair(image)
    inputs: dict[str, str] = {"Cargo.lock": "a" * 64}
    built: dict[str, object] = {
        "schema_version": MODULE.EVIDENCE_SCHEMA, "status": "passed", "lane": "build",
        "purpose": "test_only_time_domain_allocator_requests",
        "observer_role": MODULE.observer_role_record("release"),
        "managed_roles": MODULE.managed_role_record(),
        "product_source_sha256": inputs, "candidate_sha256": MODULE.canonical_digest(inputs),
        "extra_inputs_sha256": {name: MODULE.PRODUCT.sha256(ROOT / name) for name in MODULE.EXTRA_INPUTS},
        "profile": "release", "direct_profile_flags": MODULE.profile_flags("release"),
        "direct_target_flags": MODULE.ENV.MSVC_FLAGS,
        "lanes": [{"lane": name, "failure": None, "exit_code": 0} for name in (
            "boundary-control", "compiler-version", "observer-format", "library-build",
            "sealed-dependency-boundary", "observer-clippy", "observer-link")],
        "artifact": MODULE.observer_pair_record(image, pair),
    }
    receipt: Path = directory / "build.json"
    receipt.write_text(json.dumps(built))
    return receipt, image


def snapshot(alloc=0, dealloc=0, live=100, peak=None, zeroed=0, realloc=0):
    """Synthetic independent integer counters, never actual product observations."""
    return {"alloc_requests": alloc, "zeroed_requests": zeroed, "realloc_requests": realloc,
            "requested_bytes": (alloc + zeroed + realloc) * 4096,
            "successful_requests": alloc + zeroed + realloc,
            "successful_requested_bytes": (alloc + zeroed + realloc) * 4096,
            "failed_requests": 0, "deallocations": dealloc, "live_payload_bytes": live,
            "peak_live_payload_bytes": max(live, live if peak is None else peak), "counter_error": False}


def metric(before, after):
    """Derive fixture deltas using independent raw arithmetic."""
    result = {name: after[name] - before[name] for name in MODULE.COUNTERS}
    return dict(result, live_baseline_bytes=before["live_payload_bytes"],
                retained_delta_bytes=after["live_payload_bytes"] - before["live_payload_bytes"],
                peak_above_baseline_bytes=after["peak_live_payload_bytes"] - before["live_payload_bytes"],
                before=copy.deepcopy(before), after=copy.deepcopy(after))


def box_control(base, product_calls):
    """Produce a known held/released positive-allocation control."""
    held = snapshot(base + 1, base, live=4196)
    dropped = snapshot(base + 1, base + 1, peak=4196)
    before = snapshot(base, base)
    return {"discriminates": True, "contents_match": True, "expected_payload_bytes": 4096,
            "product_calls": product_calls, "product_mismatches": 0,
            "held": metric(before, held), "after_product_while_held": metric(before, held),
            "after_explicit_drop": metric(before, dropped)}


def fixture():
    """A complete healthy evidence-shaped neighbor with independent literal counts."""
    before = snapshot(1, 1)
    zeroed = snapshot(1, 1, live=228, zeroed=1)
    grown = snapshot(1, 1, live=740, zeroed=1, realloc=1)
    shrunk = snapshot(1, 1, live=164, peak=740, zeroed=1, realloc=2)
    dropped = snapshot(1, 2, peak=740, zeroed=1, realloc=2)
    vector = {"discriminates": True, "contents_match": True,
              "zeroed": metric(before, zeroed), "grown": metric(before, grown),
              "shrunk": metric(before, shrunk), "after_explicit_drop": metric(before, dropped)}
    samples = []
    for case in MODULE.CASES:
        samples.append({"case": case, "phase": "cold", "calls": 1, "product_mismatches": 0,
                        "metrics": metric(snapshot(20, 20), snapshot(21, 21, peak=132))})
    for case in MODULE.CASES:
        for calls in (1, 32, 256, 4096):
            samples.append({"case": case, "phase": "warm_batch", "calls": calls, "product_mismatches": 0,
                            "metrics": metric(snapshot(30, 30), snapshot(30 + calls, 30 + calls, peak=132))})
    claims = {"candidate_sha256": "1" * 64, "observer_source_sha256": "2" * 64,
              "build_receipt_sha256": "3" * 64, "profile": "release"}
    value = {"schema_version": 1, "purpose": "test_only_time_domain_allocator_requests", "status": "observed",
             "runner_claims_unverified": claims,
             "build_observations": {"target": "x86_64-pc-windows-msvc", "debug_assertions": False,
                                    "external_build_identity_required": True},
             "workload": {"cases": 5, "cold_calls_per_case": 1, "warmups_per_case": 64,
                          "batches": [1, 32, 256, 4096], "held_box_product_calls": 32,
                          "total_product_calls": 22282, "warmup_mismatches": 0,
                          "cold_definition": "first_observation_per_case_in_shared_process_before_any_product_warmup"},
             "calibrations": {"before_product_box": box_control(0, 0),
                              "held_box_product_after_cold": box_control(22, 32),
                              "after_product_box": box_control(5000, 0), "safe_vec": vector},
             "samples": samples, "final_counters_before_output": snapshot(5001, 5001, peak=4196),
             "limits": ["artifact_specific_observed_global_requests", "allocation_elision_and_merging_permitted",
                        "black_box_best_effort", "logical_payload_peak_at_completed_callbacks",
                        "excludes_os_heap_overhead_caches_rss_and_native_realloc_transient_peak",
                        "excludes_allocations_outside_this_wrapper",
                        "no_universal_zero_allocation_or_absence_of_leaks_claim",
                        "no_appverifier_pageheap_or_release_qualification"]}
    return value, claims


def native_supervision_fixture(image_hash: str, supervisor_hash: str, request_hash: str,
                               adapter_hash: str, observer_output: dict[str, object]) -> dict[str, object]:
    """Independent completed-result shape for the Python native receiver."""
    token: dict[str, object] = {"user_sid": "S-1-5-21-10-20-30-1001", "elevated": False,
                                "administrator": False, "elevation_type": 3}
    return {"schema_version": 1, "status": "completed", "registry_writes": False,
            "image_settings_before": [], "image_settings_after": [], "image_sha256_before": image_hash,
            "image_sha256_after": image_hash, "supervisor_sha256": supervisor_hash,
            "request_sha256": request_hash, "os": {"is_64_bit": True},
            "runtime_inputs_unchanged": True, "adapter_sha256": adapter_hash,
            "runtime_files_sha256": {"csc.exe": "5" * 64},
            "execution": {"pid": 123, "exit_code": 0, "failure": None, "gate_sent": True,
                          "cleanup_complete": True, "output_overflow": False,
                          "active_processes_before_cleanup": 0,
                          "active_processes_before_handle_release": 1,
                          "process_handle_released": True, "streams_released": True,
                          "active_processes_after_cleanup": 0, "cleanup_failure": None,
                          "stdin_encoding": "utf-8", "stdin_preamble_hex": "EF-BB-BF",
                          "stderr": "", "stdout": json.dumps(observer_output),
                          "parent_token": token, "child_token": copy.deepcopy(token)}}


def emitted_fixture(root):
    """Tiny locked control graph with both host proc macros and a Windows owner."""
    source, vendor = root / "source", root / "vendor"
    source.mkdir(); vendor.mkdir()
    (source / "crates/time-domain").mkdir(parents=True)
    (source / "crates/time-domain/Cargo.toml").write_text('[package]\nname="time-domain"\nversion="0.0.0"\n')
    dependencies = {"time-domain": ["garde"], "garde": ["garde_derive", "rustversion"],
                    "garde_derive": [], "rustversion": []}
    versions = {"time-domain": "0.0.0", "garde": "0.23.0", "garde_derive": "0.23.0", "rustversion": "1.0.23"}
    policy = {"packages": []}; records = []
    lock = 'version=4\n'
    for name, version in versions.items():
        lock += f'[[package]]\nname="{name}"\nversion="{version}"\ndependencies={json.dumps(dependencies[name])}\n'
        macro = name in ("garde_derive", "rustversion")
        if name != "time-domain":
            lock += 'source="registry+https://github.com/rust-lang/crates.io-index"\n'
            policy["packages"].append({"name": name, "version": version, "build_script": False})
            package = vendor / f"{name}-{version}"; package.mkdir()
            (package / "Cargo.toml").write_text(f'[package]\nname="{name}"\nversion="{version}"\n[lib]\nproc-macro={str(macro).lower()}\n')
        crate = name.replace('-', '_')
        folder = '/work/target/release/deps' if macro else '/work/target/x86_64-pc-windows-msvc/release/deps'
        filename = folder + '/lib' + crate + '-' + '1' * 16
        filenames = [filename + '.so'] if macro else [filename + '.rlib', filename + '.rmeta']
        if name == "time-domain": filenames[0] = '/work/target/x86_64-pc-windows-msvc/release/libtime_domain.rlib'
        records.append({"reason": "compiler-artifact",
                        "package_id": f"registry+https://github.com/rust-lang/crates.io-index#{name}@{version}" if name != "time-domain" else "path+file:///work/fixture/crates/time-domain#0.0.0",
                        "manifest_path": f"/vendor/{name}-{version}/Cargo.toml" if name != "time-domain" else "/work/fixture/crates/time-domain/Cargo.toml",
                        "target": {"name": crate, "kind": ["proc-macro" if macro else "lib"],
                                   "crate_types": ["proc-macro" if macro else "lib"],
                                   "src_path": f"/vendor/{name}-{version}/src/lib.rs" if name != "time-domain" else "/work/fixture/crates/time-domain/src/lib.rs"},
                        "profile": {"opt_level": "0" if macro else "3", "debug_assertions": False, "overflow_checks": True, "test": False},
                        "features": [], "filenames": filenames})
    (source / 'Cargo.lock').write_text(lock)
    return source, vendor, policy, records


class AllocationAdmissionTests(unittest.TestCase):
    def test_library_build_keeps_frozen_target_profile_and_original_twelve_jobs(self):
        for profile, cargo_profile in (("debug", "dev"), ("release", "release"), ("verify-release", "verify-release")):
            with self.subTest(profile=profile):
                self.assertEqual(MODULE.library_build_command(profile), ["cargo", "--config",
                    'target.x86_64-pc-windows-msvc.linker="/work/linker"', "build", "--package", "time-domain",
                    "--lib", "--frozen", "--jobs", "12", "--target", "x86_64-pc-windows-msvc",
                    "--profile", cargo_profile, "--message-format=json"])
        with self.assertRaises(MODULE.Incomplete):
            MODULE.library_build_command("ambient")

    def test_direct_rustc_explicitly_preserves_release_checks_and_debug_state(self):
        for profile, assertions in (("release", "no"), ("verify-release", "yes")):
            with self.subTest(profile=profile):
                self.assertEqual(MODULE.profile_flags(profile), [
                    "-C", "opt-level=3", "-C", "debug-assertions=" + assertions,
                    "-C", "overflow-checks=yes", "-C", "panic=unwind",
                    "-C", "debuginfo=1", "-C", "strip=none",
                    "-C", "lto=thin", "-C", "codegen-units=1",
                ])
        with self.assertRaises(MODULE.Incomplete):
            MODULE.profile_flags("unchecked")

    def test_direct_rustc_debug_profile_keeps_existing_codegen_settings(self):
        self.assertEqual(MODULE.profile_flags("debug"), [
            "-C", "opt-level=0", "-C", "debug-assertions=yes",
            "-C", "overflow-checks=yes", "-C", "panic=unwind",
            "-C", "debuginfo=2", "-C", "strip=none",
        ])

    def test_artifact_owner_profile_target_and_unique_library_are_mandatory(self):
        item = {"reason": "compiler-artifact", "manifest_path": "/work/fixture/crates/time-domain/Cargo.toml",
                "target": {"name": "time_domain", "kind": ["lib"], "crate_types": ["lib"]},
                "profile": {"opt_level": "3", "debug_assertions": False, "overflow_checks": True, "test": False},
                "filenames": ["/work/target/x86_64-pc-windows-msvc/release/libtime_domain.rlib"]}
        self.assertEqual(MODULE.artifact_path(json.dumps(item), "release"), item["filenames"][0])
        for change in ("profile", "owner", "duplicate", "target"):
            bad = copy.deepcopy(item)
            if change == "profile": bad["profile"]["overflow_checks"] = False
            if change == "owner": bad["manifest_path"] = "/work/fixture/crates/ntp-wire/Cargo.toml"
            if change == "target": bad["filenames"] = ["/work/target/debug/libtime_domain.rlib"]
            data = json.dumps(bad) + ("\n" + json.dumps(bad) if change == "duplicate" else "")
            with self.subTest(change=change), self.assertRaises(MODULE.Incomplete):
                MODULE.artifact_path(data, "release")

    def test_metrics_must_reconcile_not_merely_assert_zero_retention(self):
        good = metric(snapshot(1, 1), snapshot(4, 4, peak=228))
        self.assertEqual(MODULE.interval(good)["retained_delta_bytes"], 0)
        for change in ("retention", "counter_error", "decrease", "boolean", "missing"):
            bad = copy.deepcopy(good)
            if change == "retention": bad["after"]["live_payload_bytes"] += 1
            if change == "counter_error": bad["after"]["counter_error"] = True
            if change == "decrease": bad["after"]["deallocations"] = 0
            if change == "boolean": bad["alloc_requests"] = True
            if change == "missing": del bad["after"]["failed_requests"]
            with self.subTest(change=change), self.assertRaises(MODULE.Incomplete):
                MODULE.interval(bad)

    def test_complete_calibrated_observation_has_all_twenty_five_samples(self):
        value, claims = fixture()
        result = MODULE.validate_observation(value, claims)
        self.assertEqual(result["samples"], 25)
        self.assertEqual(result["product_calls"], 22282)
        self.assertEqual(result["warmup_retained_delta_bytes"], 0)

    def test_warmup_leak_cannot_hide_between_otherwise_stable_samples(self):
        value, claims = fixture()
        # Every measured batch remains locally stable; only its baseline moved.
        for sample in value["samples"][5:]:
            for endpoint in ("before", "after"):
                sample["metrics"][endpoint]["live_payload_bytes"] += 8
                sample["metrics"][endpoint]["peak_live_payload_bytes"] += 8
            sample["metrics"]["live_baseline_bytes"] += 8
        with self.assertRaisesRegex(MODULE.Incomplete, "warmup"):
            MODULE.validate_observation(value, claims)

    def test_missing_forged_or_nondiscriminating_evidence_does_not_pass(self):
        for change in ("empty", "wrong_calls", "identity", "calibration", "observed_retention", "product", "assertions"):
            value, claims = fixture()
            if change == "empty": value["samples"] = []
            if change == "wrong_calls": value["samples"][6]["calls"] = 31
            if change == "identity": value["runner_claims_unverified"]["candidate_sha256"] = "4" * 64; claims = dict(claims, candidate_sha256="1" * 64)
            if change == "calibration": value["calibrations"]["before_product_box"]["held"] = metric(snapshot(), snapshot())
            if change == "observed_retention": value["status"] = "observed_retained_delta"
            if change == "product": value["samples"][0]["product_mismatches"] = 1
            if change == "assertions": value["build_observations"]["debug_assertions"] = True
            with self.subTest(change=change), self.assertRaises(MODULE.Incomplete):
                MODULE.validate_observation(value, claims)

    def test_duplicate_json_and_network_or_redirected_windows_paths_are_rejected(self):
        with self.assertRaises(MODULE.Incomplete): MODULE.decode(b'{"status":"passed","status":"failed"}')
        with self.assertRaises(MODULE.Incomplete): MODULE.decode(b'{"value":NaN}')
        bounded: object = MODULE.decode(b"[" * 32 + b"0" + b"]" * 32)
        for _ in range(32):
            self.assertIs(type(bounded), list)
            bounded = bounded[0]
        self.assertEqual(bounded, 0)
        with self.assertRaisesRegex(MODULE.Incomplete, "structural depth"):
            MODULE.decode(b"[" * 33 + b"0" + b"]" * 33)
        self.assertEqual(MODULE.windows_path(Path('/mnt/c/Users/a/AppData/Local/NevroTick/test')),
                         'C:\\Users\\a\\AppData\\Local\\NevroTick\\test')
        for path in ('//server/share/file', '/tmp/owned.exe', '/mnt/c/Users/a:alternate/file'):
            with self.subTest(path=path), self.assertRaises(MODULE.Incomplete): MODULE.windows_path(Path(path))

    def test_actual_child_token_gate_cleanup_and_bounded_output_are_all_required(self):
        output, _ = fixture()
        token = {"user_sid": "S-1-5-21-10-20-30-1001", "elevated": False, "administrator": False, "elevation_type": 3}
        good = {"schema_version": 1, "status": "completed", "registry_writes": False,
                "image_settings_before": [], "image_settings_after": [], "image_sha256_before": "1" * 64,
                "image_sha256_after": "1" * 64, "supervisor_sha256": "2" * 64, "request_sha256": "3" * 64,
                "os": {"is_64_bit": True}, "runtime_inputs_unchanged": True, "adapter_sha256": "4" * 64,
                "runtime_files_sha256": {"csc.exe": "5" * 64},
                "execution": {"pid": 123, "exit_code": 0, "failure": None, "gate_sent": True,
                              "cleanup_complete": True, "output_overflow": False, "active_processes_before_cleanup": 0,
                              "active_processes_before_handle_release": 1, "process_handle_released": True,
                              "streams_released": True,
                              "active_processes_after_cleanup": 0, "cleanup_failure": None,
                              "stdin_encoding": "utf-8", "stdin_preamble_hex": "EF-BB-BF",
                              "stderr": "", "stdout": json.dumps(output), "parent_token": token, "child_token": copy.deepcopy(token)}}
        self.assertEqual(MODULE.validate_native_result(good, "1" * 64, "2" * 64, "3" * 64), output)
        for change in ("gate_sent", "cleanup_complete", "output_overflow", "token", "sid", "image", "settings", "exit", "zero_bool"):
            bad = copy.deepcopy(good)
            if change in ("gate_sent", "cleanup_complete"): bad["execution"][change] = False
            if change == "output_overflow": bad["execution"][change] = True
            if change == "token": bad["execution"]["child_token"]["elevated"] = True
            if change == "sid": bad["execution"]["child_token"]["user_sid"] += "-1"
            if change == "image": bad["image_sha256_after"] = "6" * 64
            if change == "settings": bad["image_settings_before"] = [{"key_present": True}]
            if change == "exit": bad["execution"]["exit_code"] = 1
            if change == "zero_bool": bad["execution"]["exit_code"] = False
            with self.subTest(change=change), self.assertRaises(MODULE.Incomplete):
                MODULE.validate_native_result(bad, "1" * 64, "2" * 64, "3" * 64)
        # Releasing our process handle may change the native job count from one
        # to zero. Only the actual pre-termination zero authorizes a pass.
        for initial in (0, 1):
            healthy = copy.deepcopy(good)
            healthy["execution"]["active_processes_before_handle_release"] = initial
            self.assertEqual(MODULE.validate_native_result(healthy, "1" * 64, "2" * 64, "3" * 64), output)
        for key, replacement in (
                ("active_processes_before_handle_release", None),
                ("active_processes_before_handle_release", True),
                ("active_processes_before_handle_release", -1),
                ("process_handle_released", False),
                ("streams_released", False),
                ("streams_released", None),
                ("streams_released", 1),
                ("active_processes_before_cleanup", 1),
                ("active_processes_before_cleanup", False),
                ("active_processes_after_cleanup", 1),
                ("active_processes_after_cleanup", False),
                ("cleanup_failure", "original failure must survive cleanup"),
                ("stdin_encoding", "utf-16"),
                ("stdin_preamble_hex", ""),
                ("stdin_preamble_hex", "EF-BB-BF-00")):
            bad = copy.deepcopy(good)
            bad["execution"][key] = replacement
            with self.subTest(key=key, replacement=replacement), self.assertRaises(MODULE.Incomplete):
                MODULE.validate_native_result(bad, "1" * 64, "2" * 64, "3" * 64)
        missing = copy.deepcopy(good)
        del missing["execution"]["streams_released"]
        with self.assertRaises(MODULE.Incomplete):
            MODULE.validate_native_result(missing, "1" * 64, "2" * 64, "3" * 64)

    def test_hostile_json_booleans_do_not_substitute_for_executed_counts(self):
        for change in ("schema", "warmup_mismatches", "calls", "calibration_calls"):
            value, claims = fixture()
            if change == "schema": value["schema_version"] = True
            if change == "warmup_mismatches": value["workload"]["warmup_mismatches"] = False
            if change == "calls": value["samples"][0]["calls"] = True
            if change == "calibration_calls": value["calibrations"]["before_product_box"]["product_calls"] = False
            with self.subTest(change=change), self.assertRaises(MODULE.Incomplete): MODULE.validate_observation(value, claims)

    def test_sealed_dependency_mount_follows_writable_parent_for_each_direct_compiler(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            work = root / "work"; work.mkdir()
            sealed = work / "observer-deps"; sealed.mkdir()
            for compiler in ("clippy-driver", "rustc"):
                original = MODULE.PRODUCT.sandbox(root / "toolchain", work, root / "source", root / "vendor",
                                                   [compiler, "--emit=metadata"], None)
                invocation = MODULE.protect_dependencies(original, sealed)
                separator = invocation.index("--")
                header = invocation[:separator]
                parent = header.index(str(work))
                child = header.index(str(sealed))
                self.assertGreater(child, parent)
                self.assertEqual(header[child - 1:child + 2], ["--ro-bind", str(sealed), "/work/observer-deps"])
                self.assertEqual(header.count("/work/observer-deps"), 1)
                self.assertEqual(invocation[separator:], original[original.index("--"):])
                self.assertNotIn(str(sealed), original)

    def test_pe_flags_require_only_adopted_protections_and_report_terminal_server_awareness(self):
        with tempfile.TemporaryDirectory() as temporary:
            image: Path
            flags: int
            for flags in (0x4160, 0xC160):
                image = observer_files(Path(temporary), flags=flags)
                result: MODULE.ObserverPair = MODULE.observer_pair(image)
                self.assertEqual(result.pe["dll_characteristics"], flags)
                self.assertEqual(result.pe["terminal_server_aware_observed"], bool(flags & 0x8000))
            data: bytearray = bytearray(image.read_bytes())
            missing: int
            for missing in (0x4000, 0x100, 0x40, 0x20):
                struct.pack_into("<H", data, 0x98 + 70, 0x4160 & ~missing)
                image.write_bytes(data)
                with self.subTest(missing=missing), self.assertRaises(MODULE.Incomplete):
                    MODULE.observer_pair(image)

    def test_header_only_observer_cannot_establish_complete_artifact_admission(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            image: Path = Path(temporary) / "observer.exe"
            data: bytearray = bytearray(160)
            data[:2] = b"MZ"
            struct.pack_into("<I", data, 60, 64)
            data[64:68] = b"PE\0\0"
            struct.pack_into("<H", data, 68, 0x8664)
            struct.pack_into("<H", data, 88, 0x20b)
            struct.pack_into("<H", data, 158, 0x4160)
            image.write_bytes(data)
            with self.assertRaises(MODULE.Incomplete):
                MODULE.observer_pair(image)

    def test_observer_refuses_incomplete_static_declarations_before_retaining_either_file(self) -> None:
        change: str
        for change in ("relocations", "cfg", "cet", "loader", "subsystem", "writable_code"):
            with self.subTest(change=change), tempfile.TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                image: Path = observer_files(root)
                data: bytearray = bytearray(image.read_bytes())
                if change == "relocations": struct.pack_into("<II", data, 0x98 + 112 + 5 * 8, 0, 0)
                if change == "cfg": struct.pack_into("<I", data, 0x240 + 144, 0)
                if change == "cet": struct.pack_into("<I", data, 0x340, 0)
                if change == "loader": struct.pack_into("<H", data, 0x240 + 78, 0x800)
                if change == "subsystem": struct.pack_into("<H", data, 0x98 + 68, 2)
                if change == "writable_code": struct.pack_into("<I", data, 0x188 + 36, 0xE0000020)
                image.write_bytes(data)
                output: Path = root / "retained"
                output.mkdir()
                sentinel: Path = output / "existing.txt"
                sentinel.write_bytes(b"preserve")
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.retain_observer_pair(image, output)
                self.assertEqual(sorted(p.name for p in output.iterdir()), ["existing.txt"])
                self.assertEqual(sentinel.read_bytes(), b"preserve")

    def test_observer_requires_matching_symbols_and_retains_the_admitted_snapshots(self) -> None:
        change: str
        for change in ("missing", "guid", "age", "basename"):
            with self.subTest(change=change), tempfile.TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                image: Path = observer_files(root)
                symbols: Path = image.with_suffix(".pdb")
                if change == "missing": symbols.unlink()
                if change == "guid": symbols.write_bytes(PE_FIXTURES._pdb(guid=b"x" * 16))
                if change == "age": symbols.write_bytes(PE_FIXTURES._pdb(age=2))
                if change == "basename": symbols.rename(root / "other.pdb")
                output: Path = root / "retained"
                output.mkdir()
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.retain_observer_pair(image, output)
                self.assertEqual(list(output.iterdir()), [])
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            image: Path = observer_files(root)
            expected_image: bytes = image.read_bytes()
            expected_symbols: bytes = image.with_suffix(".pdb").read_bytes()
            output: Path = root / "retained"
            output.mkdir()
            record: dict[str, object] = MODULE.retain_observer_pair(image, output)
            self.assertEqual((output / "observer.exe").read_bytes(), expected_image)
            self.assertEqual((output / "observer.pdb").read_bytes(), expected_symbols)
            self.assertEqual(record["sha256"], hashlib.sha256(expected_image).hexdigest())
            self.assertEqual(record["symbols"]["sha256"], hashlib.sha256(expected_symbols).hexdigest())
            self.assertEqual(record["symbols"]["identity"]["guid"], "12345678-9abc-def0-1234-56789abcdef0")
            self.assertEqual(record["symbols"]["identity"]["age"], 1)
            self.assertEqual(record["pe"]["dependent_load_flags"], 0xA00)
            self.assertEqual(record["pe"]["extended_dll_characteristics"], 3)

    def test_retention_uses_sealed_bytes_after_original_paths_change(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            image: Path = observer_files(root)
            sealed: MODULE.ObserverPair = MODULE.observer_pair(image)
            output: Path = root / "retained"
            output.mkdir()
            def replace_after_admission(path: Path) -> MODULE.ObserverPair:
                self.assertEqual(path, image)
                image.write_bytes(b"changed executable")
                image.with_suffix(".pdb").write_bytes(b"changed symbols")
                return sealed
            with patch.object(MODULE, "observer_pair", side_effect=replace_after_admission):
                record: dict[str, object] = MODULE.retain_observer_pair(image, output)
            self.assertEqual((output / image.name).read_bytes(), sealed.image[0])
            self.assertEqual((output / image.with_suffix(".pdb").name).read_bytes(), sealed.symbols[0])
            self.assertEqual(record["sha256"], sealed.image[1])
            self.assertEqual(record["symbols"]["sha256"], sealed.symbols[1])

    def test_native_refuses_old_or_changed_pair_before_windows_staging_or_dispatch(self) -> None:
        change: str
        for change in ("old_schema", "schema_float", "missing_role", "foreign_role", "missing_managed_role", "foreign_adapter_source", "missing_record", "missing_symbols", "symbol_path", "symbol_digest",
                       "symbol_identity", "pe_record", "pdb_bytes", "thin_image", "path_loop"):
            with self.subTest(change=change), tempfile.TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                receipt: Path
                image: Path
                receipt, image = observer_build_receipt(root)
                built: dict[str, object] = json.loads(receipt.read_text())
                if change == "old_schema": built["schema_version"] = 3
                if change == "schema_float": built["schema_version"] = 3.0
                if change == "missing_role": del built["observer_role"]
                if change == "foreign_role": built["observer_role"]["receiver"] = "foreign"
                if change == "missing_managed_role": del built["managed_roles"]
                if change == "foreign_adapter_source": built["managed_roles"]["roles"][1]["source_sha256"] = "f" * 64
                if change == "missing_record": del built["artifact"]
                if change == "missing_symbols": del built["artifact"]["symbols"]
                if change == "symbol_path": built["artifact"]["symbols"]["path"] = str(root / "other.pdb")
                if change == "symbol_digest": built["artifact"]["symbols"]["sha256"] = "b" * 64
                if change == "symbol_identity": built["artifact"]["symbols"]["identity"]["age"] = True
                if change == "pe_record": built["artifact"]["pe"]["dependent_load_flags"] = 0x800
                if change == "pdb_bytes": image.with_suffix(".pdb").write_bytes(PE_FIXTURES._pdb(age=2))
                if change == "thin_image": image.write_bytes(image.read_bytes()[:160])
                if change == "path_loop":
                    loop: Path = root / "loop"
                    loop.symlink_to(loop)
                    built["artifact"]["path"] = str(loop / image.name)
                receipt.write_text(json.dumps(built))
                native: Path = root / "windows"
                args: SimpleNamespace = SimpleNamespace(build_receipt=receipt, native_dir=native)
                dispatch: MagicMock
                with (patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, {"Cargo.lock": "a" * 64})),
                      patch.object(MODULE, "windows_path", return_value="X:\\owned"),
                      patch.object(MODULE.ENV, "run") as dispatch,
                      self.assertRaises(MODULE.Incomplete)):
                    MODULE.native(args, {})
                self.assertFalse(native.exists())
                dispatch.assert_not_called()

    def test_managed_producer_mismatch_refuses_before_native_effects(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            receipt: Path
            image: Path
            receipt, image = observer_build_receipt(root)
            changed_supervisor: str = MODULE.NATIVE_SUPERVISOR.replace(
                "Add-Type -Path $adapterPath", "Add-Type -Path $otherPath", 1)
            args: SimpleNamespace = SimpleNamespace(build_receipt=receipt, native_dir=root / "windows")
            dispatch: MagicMock
            with (patch.object(MODULE, "NATIVE_SUPERVISOR", changed_supervisor),
                  patch.object(MODULE.PRODUCT, "admit_product") as product,
                  patch.object(MODULE.ENV, "run") as dispatch,
                  self.assertRaisesRegex(MODULE.Incomplete, "checked literal producer source")):
                MODULE.native(args, {})
            self.assertFalse(args.native_dir.exists())
            product.assert_not_called()
            dispatch.assert_not_called()

    def test_build_refuses_changed_role_before_product_or_tool_admission(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            for name in ("policy/verification-manifest.toml", MODULE.OBSERVER, MODULE.RUNNER):
                destination: Path = root / name
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes((ROOT / name).read_bytes())
            manifest: Path = root / "policy/verification-manifest.toml"
            original: str = manifest.read_text()
            self.assertIn('activation_owner = "ordinary-user-supervisor"', original)
            manifest.write_text(original.replace('activation_owner = "ordinary-user-supervisor"',
                                                 'activation_owner = "elevated"', 1))
            args: SimpleNamespace = SimpleNamespace(
                vendor_dir=root, toolchain_dir=root, xwin_config=root, xwin_inventory=root,
                profile="release")
            product: MagicMock
            with (patch.object(MODULE, "ROOT", root),
                  patch.object(MODULE.PRODUCT, "admit_product") as product,
                  self.assertRaises(MODULE.Incomplete)):
                MODULE.build(args, {})
            product.assert_not_called()

    def test_generated_pair_name_requires_literal_exe_and_pdb_suffixes(self) -> None:
        role: dict[str, object] = MODULE.observer_role_record("release")
        stem: str = "NevroTick-" + "a" * 32
        MODULE.require_observer_artifact_name(stem + ".exe", role)
        MODULE.require_observer_artifact_name(stem + ".pdb", role, symbols=True)
        for name, symbols in ((stem + "Xexe", False), (stem + "Xpdb", True),
                              ("NevroTick-" + "g" * 32 + ".exe", False)):
            with self.subTest(name=name), self.assertRaises(MODULE.Incomplete):
                MODULE.require_observer_artifact_name(name, role, symbols=symbols)

    def test_native_refuses_changed_observer_or_runner_before_staging(self) -> None:
        for changed_name in (MODULE.OBSERVER, MODULE.RUNNER):
            with self.subTest(changed_name=changed_name), tempfile.TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                receipt: Path
                image: Path
                receipt, image = observer_build_receipt(root)
                source: Path = root / "source"
                for name in (*MODULE.EXTRA_INPUTS, "policy/verification-manifest.toml"):
                    destination: Path = source / name
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    destination.write_bytes((ROOT / name).read_bytes())
                changed: Path = source / changed_name
                changed.write_bytes(changed.read_bytes() + b"\n# changed source after build\n")
                native: Path = root / "windows"
                args: SimpleNamespace = SimpleNamespace(build_receipt=receipt, native_dir=native)
                dispatch: MagicMock
                with (patch.object(MODULE, "ROOT", source),
                      patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, {"Cargo.lock": "a" * 64})),
                      patch.object(MODULE.ENV, "run") as dispatch,
                      self.assertRaisesRegex(MODULE.Incomplete, "matching guarded observer build receipt")):
                    MODULE.native(args, {})
                self.assertFalse(native.exists())
                dispatch.assert_not_called()

    def test_build_receipt_snapshot_rejects_swap_during_read(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            receipt: Path
            image: Path
            receipt, image = observer_build_receipt(root)
            replacement: Path = root / "replacement.json"
            replacement.write_bytes(receipt.read_bytes() + b" ")
            original_read: Callable[[int, int], bytes] = MODULE.os.read
            swapped: bool = False

            def swap(descriptor: int, amount: int) -> bytes:
                nonlocal swapped
                payload: bytes = original_read(descriptor, amount)
                if not swapped:
                    replacement.replace(receipt)
                    swapped = True
                return payload

            with (patch.object(MODULE.os, "read", side_effect=swap),
                  self.assertRaisesRegex(MODULE.Incomplete, "changed during its bounded snapshot")):
                MODULE.build_receipt_snapshot(receipt)
            self.assertTrue(swapped)

    def test_native_refuses_swapped_oversized_and_redirected_receipts_before_staging(self) -> None:
        for change in ("after_snapshot", "oversized", "leaf_symlink", "parent_symlink",
                       "bad_top_level", "bad_lanes"):
            with self.subTest(change=change), tempfile.TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                receipt: Path
                image: Path
                receipt, image = observer_build_receipt(root)
                replacement: Path = root / "replacement.json"
                if change == "oversized":
                    receipt.write_bytes(b"x" * (MODULE.MAX_JSON + 1))
                elif change == "leaf_symlink":
                    receipt.unlink()
                    receipt.symlink_to(replacement)
                elif change == "parent_symlink":
                    link: Path = root / "redirected"
                    link.symlink_to(root, target_is_directory=True)
                    receipt = link / receipt.name
                elif change == "bad_lanes":
                    built: dict[str, object] = json.loads(receipt.read_text())
                    built["lanes"] = ["not a lane"] * 7
                    receipt.write_text(json.dumps(built))
                elif change == "bad_top_level":
                    receipt.write_text("[]")
                native: Path = root / "windows"
                args: SimpleNamespace = SimpleNamespace(build_receipt=receipt, native_dir=native)
                original_snapshot: Callable[[Path], MODULE.ReceiptSnapshot] = MODULE.build_receipt_snapshot
                captured: bool = False

                def swap_after_snapshot(path: Path) -> MODULE.ReceiptSnapshot:
                    nonlocal captured
                    result: MODULE.ReceiptSnapshot = original_snapshot(path)
                    if change == "after_snapshot" and not captured:
                        replacement.write_bytes(path.read_bytes() + b" ")
                        replacement.replace(path)
                        captured = True
                    return result

                dispatch: MagicMock
                with (patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, {"Cargo.lock": "a" * 64})),
                      patch.object(MODULE, "build_receipt_snapshot", side_effect=swap_after_snapshot),
                      patch.object(MODULE.ENV, "run") as dispatch,
                      self.assertRaises(MODULE.Incomplete)):
                    MODULE.native(args, {})
                self.assertFalse(native.exists())
                dispatch.assert_not_called()
                if change == "after_snapshot":
                    self.assertTrue(captured)

    def test_changed_pair_reader_invalidates_receipt_before_native_effects(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            receipt: Path
            image: Path
            receipt, image = observer_build_receipt(root)
            snapshot: Path = root / "source"
            name: str
            for name in sorted(set(MODULE.EXTRA_INPUTS) | {"scripts/windows_pe.py", "policy/verification-manifest.toml"}):
                destination: Path = snapshot / name
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes((ROOT / name).read_bytes())
            reader: Path = snapshot / "scripts/windows_pe.py"
            reader.write_bytes(reader.read_bytes() + b"\n# changed validation-owner bytes\n")
            native: Path = root / "windows"
            args: SimpleNamespace = SimpleNamespace(build_receipt=receipt, native_dir=native)
            original_hash: Callable[[Path], str] = MODULE.PRODUCT.sha256
            def digest(path: Path) -> str:
                return "f" * 64 if str(path).endswith("/powershell.exe") else original_hash(path)
            dispatch: MagicMock
            with (patch.object(MODULE, "ROOT", snapshot),
                  patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, {"Cargo.lock": "a" * 64})),
                  patch.object(MODULE, "windows_path", return_value="X:\\owned"),
                  patch.object(MODULE.PRODUCT, "sha256", side_effect=digest),
                  patch.object(MODULE.ENV, "run") as dispatch,
                  self.assertRaisesRegex(MODULE.Incomplete, "matching guarded observer build receipt")):
                MODULE.native(args, {})
            self.assertFalse(native.exists())
            dispatch.assert_not_called()

    def test_native_stages_only_the_admitted_image_under_its_new_name(self) -> None:
        self.assert_native_staging(False)

    def test_native_staging_uses_sealed_pair_after_original_paths_change(self) -> None:
        self.assert_native_staging(True)

    def test_native_binds_emitted_adapter_bytes_before_accepting_observation(self) -> None:
        adapter_bytes: bytes = b"MZ" + b"inert managed adapter custody control" * 4
        expected_hash: str = hashlib.sha256(adapter_bytes).hexdigest()
        case: str
        for case in ("healthy", "wrong_digest", "missing", "leaf_symlink", "parent_symlink",
                     "oversized", "replaced_after_readback"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                receipt: Path
                image: Path
                receipt, image = observer_build_receipt(root)
                native: Path = root / "windows"
                args: SimpleNamespace = SimpleNamespace(build_receipt=receipt, native_dir=native)
                original_hash: Callable[[Path], str] = MODULE.PRODUCT.sha256

                def digest(path: Path) -> str:
                    return "f" * 64 if str(path).endswith("/powershell.exe") else original_hash(path)

                def dispatch(command: list[str], **kwargs: object) -> dict[str, object]:
                    staged_image: Path = next(native.glob("*.exe"))
                    request: Path = native / "native-request.json"
                    supervisor: Path = native / "native-supervisor.ps1"
                    observer_output: dict[str, object]
                    observer_output, _ = fixture()
                    observer_output["runner_claims_unverified"] = json.loads(request.read_text())["claims"]
                    reported_hash: str = (hashlib.sha256(b"different bytes").hexdigest()
                                          if case == "wrong_digest" else expected_hash)
                    supervision: dict[str, object] = native_supervision_fixture(
                        original_hash(staged_image), original_hash(supervisor), original_hash(request),
                        reported_hash, observer_output)
                    (native / "native-supervision.json").write_text(json.dumps(supervision))
                    adapter: Path = native / "native-supervisor-adapter.dll"
                    if case == "leaf_symlink":
                        external: Path = root / "external.dll"
                        external.write_bytes(adapter_bytes)
                        adapter.symlink_to(external)
                    elif case == "oversized":
                        with adapter.open("wb") as stream:
                            stream.truncate(MODULE.PE.MAX_PE_BYTES + 1)
                    elif case != "missing":
                        adapter.write_bytes(adapter_bytes)
                    if case == "parent_symlink":
                        moved: Path = root / "moved-native"
                        native.rename(moved)
                        native.symlink_to(moved, target_is_directory=True)
                    return {"command": command, "exit_code": 0, "output": "", "failure": None}

                actual_validate: Callable[[dict[str, object], dict[str, str]], dict[str, object]] = (
                    MODULE.validate_observation)

                def validate_then_swap(value: dict[str, object], claims: dict[str, str]) -> dict[str, object]:
                    assessment: dict[str, object] = actual_validate(value, claims)
                    if case == "replaced_after_readback":
                        replacement: Path = root / "replacement.dll"
                        replacement.write_bytes(adapter_bytes)
                        replacement.replace(native / "native-supervisor-adapter.dll")
                    return assessment

                report: dict[str, object] = {}
                with (patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, {"Cargo.lock": "a" * 64})),
                      patch.object(MODULE, "windows_path", return_value="X:\\owned"),
                      patch.object(MODULE.PRODUCT, "sha256", side_effect=digest),
                      patch.object(MODULE.ENV, "run", side_effect=dispatch),
                      patch.object(MODULE, "validate_observation", side_effect=validate_then_swap)):
                    if case == "healthy":
                        MODULE.native(args, report)
                        self.assertEqual(report["status"], "passed")
                        self.assertEqual(report["adapter_artifact_sha256"], expected_hash)
                    else:
                        expected_error: str = ("supervision|Supervision" if case == "parent_symlink"
                                               else "adapter|Adapter")
                        with self.assertRaisesRegex(MODULE.Incomplete, expected_error):
                            MODULE.native(args, report)
                        self.assertNotEqual(report.get("status"), "passed")
                if case == "parent_symlink":
                    self.assertIn("native_supervision_snapshot_error", report)
                    self.assertIn("native_command", report)
                else:
                    self.assertIn("native_supervision", report)
                    self.assertEqual(report["native_supervision"]["execution"]["cleanup_complete"], True)

    def test_emitted_adapter_snapshot_checks_exact_limit_and_named_identity(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            directory: Path = Path(temporary) / "native"
            directory.mkdir()
            identity: tuple[int, int, int] = MODULE._directory_identity(
                directory.stat(follow_symlinks=False))
            adapter: Path = directory / MODULE.ADAPTER_FILE
            adapter.write_bytes(b"12345678")
            exact: MODULE.ReceiptSnapshot = MODULE.bounded_regular_snapshot(
                adapter, minimum=1, maximum=8, subject="Generated adapter DLL",
                expected_parent_identity=identity)
            self.assertEqual(exact.payload, b"12345678")
            adapter.write_bytes(b"123456789")
            with self.assertRaisesRegex(MODULE.Incomplete, "bounded regular file"):
                MODULE.bounded_regular_snapshot(adapter, minimum=1, maximum=8,
                                                subject="Generated adapter DLL",
                                                expected_parent_identity=identity)
            adapter.write_bytes(b"original")
            replacement: Path = directory / "replacement.dll"
            replacement.write_bytes(b"original")
            original_read: Callable[[int, int], bytes] = MODULE.os.read
            swapped: bool = False

            def replace_after_read(descriptor: int, amount: int) -> bytes:
                nonlocal swapped
                payload: bytes = original_read(descriptor, amount)
                if not swapped:
                    replacement.replace(adapter)
                    swapped = True
                return payload

            with (patch.object(MODULE.os, "read", side_effect=replace_after_read),
                  self.assertRaisesRegex(MODULE.Incomplete, "changed during its bounded snapshot")):
                MODULE.emitted_adapter_snapshot(directory, identity)
            self.assertTrue(swapped)
            moved: Path = Path(temporary) / "moved-native"
            directory.rename(moved)
            directory.symlink_to(moved, target_is_directory=True)
            with self.assertRaisesRegex(MODULE.Incomplete, "adapter|Adapter"):
                MODULE.emitted_adapter_snapshot(directory, identity)

    def test_native_supervision_is_bounded_before_parse_and_keeps_failures(self) -> None:
        adapter_bytes: bytes = b"MZ" + b"inert managed adapter custody control" * 4
        adapter_hash: str = hashlib.sha256(adapter_bytes).hexdigest()
        case: str
        for case in ("healthy", "exact_cap", "over_cap", "missing", "leaf_symlink",
                     "parent_symlink", "swapped_during_read", "replaced_after_parse",
                     "failed_command_partial", "failed_command_missing", "deep_json",
                     "failed_command_deep_json", "parser_recursion",
                     "failed_command_parser_recursion"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                receipt: Path
                image: Path
                receipt, image = observer_build_receipt(root)
                native: Path = root / "windows"
                args: SimpleNamespace = SimpleNamespace(build_receipt=receipt, native_dir=native)
                original_hash: Callable[[Path], str] = MODULE.PRODUCT.sha256
                original_read: Callable[[int, int], bytes] = MODULE.os.read
                captured: list[bytes] = []
                swapped: bool = False

                def digest(path: Path) -> str:
                    return "f" * 64 if str(path).endswith("/powershell.exe") else original_hash(path)

                def dispatch(command: list[str], **kwargs: object) -> dict[str, object]:
                    staged_image: Path = next(native.glob("*.exe"))
                    request: Path = native / "native-request.json"
                    supervisor: Path = native / "native-supervisor.ps1"
                    observer_output: dict[str, object]
                    observer_output, _ = fixture()
                    observer_output["runner_claims_unverified"] = json.loads(request.read_text())["claims"]
                    supervision: dict[str, object] = native_supervision_fixture(
                        original_hash(staged_image), original_hash(supervisor), original_hash(request),
                        adapter_hash, observer_output)
                    if case == "failed_command_partial":
                        supervision["status"] = "failed"
                        supervision["execution"]["cleanup_failure"] = "owned cleanup failed"
                    payload: bytes = json.dumps(supervision).encode("utf-8")
                    self.assertLess(len(payload), MODULE.MAX_JSON)
                    if case in ("exact_cap", "over_cap"):
                        size: int = MODULE.MAX_JSON + (1 if case == "over_cap" else 0)
                        payload += b" " * (size - len(payload))
                    if case in ("deep_json", "failed_command_deep_json"):
                        payload = b"[" * 1200 + b"0" + b"]" * 1200
                    if case in ("parser_recursion", "failed_command_parser_recursion"):
                        payload = b"[" * 10000 + b"0" + b"]" * 10000
                    captured.append(payload)
                    report_path: Path = native / "native-supervision.json"
                    if case == "leaf_symlink":
                        external: Path = root / "foreign-report.json"
                        external.write_bytes(payload)
                        report_path.symlink_to(external)
                    elif case not in ("missing", "failed_command_missing"):
                        report_path.write_bytes(payload)
                    (native / "native-supervisor-adapter.dll").write_bytes(adapter_bytes)
                    if case == "parent_symlink":
                        moved: Path = root / "moved-native-report"
                        native.rename(moved)
                        native.symlink_to(moved, target_is_directory=True)
                    if case == "swapped_during_read":
                        (root / "replacement-report.json").write_bytes(payload)
                    command_failed: bool = case in ("failed_command_partial", "failed_command_missing",
                                                    "failed_command_deep_json", "failed_command_parser_recursion")
                    return {"command": command, "exit_code": 1 if command_failed else 0,
                            "output": "PowerShell failed" if command_failed else "",
                            "failure": None}

                def guarded_read(descriptor: int, amount: int) -> bytes:
                    nonlocal swapped
                    path: str = os.readlink(f"/proc/self/fd/{descriptor}")
                    is_report: bool = path.endswith("/native-supervision.json")
                    if case == "over_cap" and is_report:
                        raise AssertionError("Oversized report was read before size admission.")
                    payload: bytes = original_read(descriptor, amount)
                    if case == "swapped_during_read" and is_report and not swapped:
                        (root / "replacement-report.json").replace(native / "native-supervision.json")
                        swapped = True
                    return payload

                actual_validate: Callable[[dict[str, object], dict[str, str]], dict[str, object]] = (
                    MODULE.validate_observation)

                def validate_then_replace(value: dict[str, object], claims: dict[str, str]) -> dict[str, object]:
                    assessment: dict[str, object] = actual_validate(value, claims)
                    if case == "replaced_after_parse":
                        replacement: Path = root / "replacement-after-parse.json"
                        replacement.write_bytes(captured[0])
                        replacement.replace(native / "native-supervision.json")
                    return assessment

                report: dict[str, object] = {}
                with (patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, {"Cargo.lock": "a" * 64})),
                      patch.object(MODULE, "windows_path", return_value="X:\\owned"),
                      patch.object(MODULE.PRODUCT, "sha256", side_effect=digest),
                      patch.object(MODULE.ENV, "run", side_effect=dispatch),
                      patch.object(MODULE.os, "read", side_effect=guarded_read),
                      patch.object(MODULE, "validate_observation", side_effect=validate_then_replace)):
                    if case in ("healthy", "exact_cap"):
                        MODULE.native(args, report)
                        self.assertEqual(report["status"], "passed")
                        self.assertEqual(report["native_supervision_sha256"],
                                         hashlib.sha256(captured[0]).hexdigest())
                        self.assertEqual(report["native_supervision_bytes"], len(captured[0]))
                    elif case in ("failed_command_partial", "failed_command_missing",
                                  "failed_command_deep_json", "failed_command_parser_recursion"):
                        with self.assertRaisesRegex(MODULE.Incomplete, "Command failed"):
                            MODULE.native(args, report)
                        if case == "failed_command_partial":
                            self.assertEqual(report["native_supervision"]["execution"]["cleanup_failure"],
                                             "owned cleanup failed")
                    else:
                        pattern: str = "Native JSON" if case in ("deep_json", "parser_recursion") else "supervision|Supervision"
                        with self.assertRaisesRegex(MODULE.Incomplete, pattern):
                            MODULE.native(args, report)
                        self.assertNotEqual(report.get("status"), "passed")
                self.assertIn("native_command", report)
                if case in ("over_cap", "missing", "leaf_symlink", "parent_symlink", "failed_command_missing",
                            "swapped_during_read", "deep_json", "failed_command_deep_json",
                            "parser_recursion", "failed_command_parser_recursion"):
                    self.assertIn("native_supervision_snapshot_error", report)
                if case in ("deep_json", "failed_command_deep_json"):
                    self.assertIn("structural depth", report["native_supervision_snapshot_error"])
                    self.assertNotIn("native_supervision", report)
                if case in ("parser_recursion", "failed_command_parser_recursion"):
                    self.assertIn("decoder nesting limit", report["native_supervision_snapshot_error"])
                    self.assertNotIn("native_supervision", report)
                json.dumps(report)
                if case == "swapped_during_read":
                    self.assertTrue(swapped)

    def assert_native_staging(self, replace_original: bool) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            receipt: Path
            image: Path
            receipt, image = observer_build_receipt(root)
            expected: bytes = image.read_bytes()
            native: Path = root / "windows"
            args: SimpleNamespace = SimpleNamespace(build_receipt=receipt, native_dir=native)
            original_hash: Callable[[Path], str] = MODULE.PRODUCT.sha256
            original_admission: Callable[[object], tuple[Path, MODULE.ObserverPair]] = MODULE.admit_retained_observer_pair
            def admit(record: object) -> tuple[Path, MODULE.ObserverPair]:
                original: Path
                pair: MODULE.ObserverPair
                original, pair = original_admission(record)
                if replace_original:
                    original.write_bytes(b"replaced original after admission")
                    original.with_suffix(".pdb").write_bytes(b"replaced symbols after admission")
                return original, pair
            def digest(path: Path) -> str:
                return "f" * 64 if str(path).endswith("/powershell.exe") else original_hash(path)
            def dispatch(command: list[str], **kwargs: object) -> dict[str, object]:
                staged: list[Path] = list(native.glob("*.exe"))
                self.assertEqual(len(staged), 1)
                self.assertNotEqual(staged[0].name, image.name)
                self.assertEqual(staged[0].read_bytes(), expected)
                self.assertEqual(list(native.glob("*.pdb")), [])
                self.assertEqual(image.read_bytes(), b"replaced original after admission" if replace_original else expected)
                self.assertEqual(command[0], "/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe")
                raise MODULE.Incomplete("observed guarded native dispatch; no Windows execution")
            dispatched: MagicMock
            with (patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, {"Cargo.lock": "a" * 64})),
                  patch.object(MODULE, "windows_path", return_value="X:\\owned"),
                  patch.object(MODULE, "admit_retained_observer_pair", side_effect=admit),
                  patch.object(MODULE.PRODUCT, "sha256", side_effect=digest),
                  patch.object(MODULE.ENV, "run", side_effect=dispatch) as dispatched,
                  self.assertRaisesRegex(MODULE.Incomplete, "observed guarded native dispatch")):
                MODULE.native(args, {})
            self.assertEqual(dispatched.call_count, 1)

    def test_actual_dependency_boundary_is_required_before_compiler_reliance(self):
        calls = []
        directory = Path('/owned/work/observer-deps')
        def run(label, command, **kwargs):
            calls.append((label, command, kwargs))
            return "ALLOCATION_DEPENDENCIES_READ_ONLY:3\n"
        MODULE.dependency_boundary(run, directory)
        self.assertEqual(calls, [("sealed-dependency-boundary", ["python3", "-c", MODULE.DEPENDENCY_BOUNDARY],
                                 {"readonly_dependencies": directory})])
        # Exit-zero text without the reached control marker is not evidence.
        with self.assertRaises(MODULE.Incomplete):
            MODULE.dependency_boundary(lambda *args, **kwargs: "", directory)
        self.assertIn("errno.EROFS", MODULE.DEPENDENCY_BOUNDARY)
        self.assertIn("library.chmod", MODULE.DEPENDENCY_BOUNDARY)

    def test_actual_host_macros_and_target_libraries_are_all_attributed_and_copied(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary); source, vendor, policy, records = emitted_fixture(root)
            artifacts = MODULE.emitted_dependency_artifacts('\n'.join(map(json.dumps, records)), 'release', source, vendor, policy)
            macro_paths = [record['filenames'][0] for record in records if record['target']['kind'] == ['proc-macro']]
            self.assertEqual(len(artifacts), 6)
            self.assertTrue(all(path in artifacts for path in macro_paths))
            self.assertEqual({artifacts[path]['kind'] for path in macro_paths}, {'proc-macro'})
            work = root / 'work'; work.mkdir()
            for path in artifacts:
                original = work / path.removeprefix('/work/')
                original.parent.mkdir(parents=True, exist_ok=True); original.write_bytes(b'independent synthetic artifact ' + path.encode())
            destination = work / 'observer-deps'
            copied = MODULE.copy_dependency_artifacts(artifacts, work, destination)
            self.assertEqual(set(copied), {Path(path).name for path in artifacts})
            for path in artifacts:
                original, independent = work / path.removeprefix('/work/'), destination / Path(path).name
                self.assertEqual(original.read_bytes(), independent.read_bytes())
                self.assertNotEqual(original.stat().st_ino, independent.stat().st_ino)
                self.assertEqual(independent.stat().st_nlink, 1)
                self.assertEqual(independent.stat().st_mode & 0o777, 0o400)

    def test_missing_or_forged_host_artifact_attribution_is_not_accepted(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary); source, vendor, policy, good = emitted_fixture(root)
            for change in ('missing_macro', 'wrong_root', 'wrong_kind', 'wrong_package', 'manifest', 'extra_file', 'duplicate'):
                records = copy.deepcopy(good)
                if change == 'missing_macro': records = [r for r in records if r['target']['name'] != 'garde_derive']
                if change == 'wrong_root': records[2]['filenames'][0] = '/work/target/x86_64-pc-windows-msvc/release/deps/libgarde_derive-' + '1' * 16 + '.so'
                if change == 'wrong_kind': records[2]['target']['kind'] = ['lib']; records[2]['target']['crate_types'] = ['lib']
                if change == 'wrong_package': records[2]['package_id'] = 'registry+https://github.com/rust-lang/crates.io-index#garde_derive@9.9.9'
                if change == 'manifest': records[2]['manifest_path'] = '/unreviewed/garde_derive/Cargo.toml'
                if change == 'extra_file': records[2]['filenames'].append('/etc/credentials.so')
                if change == 'duplicate': records.append(copy.deepcopy(records[2]))
                with self.subTest(change=change), self.assertRaises(MODULE.Incomplete):
                    MODULE.emitted_dependency_artifacts('\n'.join(map(json.dumps, records)), 'release', source, vendor, policy)

    def test_new_layout_attribution_keeps_host_target_and_build_script_owners(self):
        with tempfile.TemporaryDirectory() as temporary:
            source, vendor, policy, records = emitted_fixture(Path(temporary))
            for row in records:
                package = "time-domain" if row["manifest_path"].startswith("/work/") else row["manifest_path"].split("/")[2].rsplit("-", 1)[0]
                row["filenames"] = [value.replace("/deps/", "/build/" + package + "/" + "a" * 16 + "/out/") for value in row["filenames"]]
            script = copy.deepcopy(records[-1])
            script["target"] = {"name": "build-script-build", "kind": ["custom-build"], "crate_types": ["bin"],
                                "src_path": "/vendor/rustversion-1.0.23/build.rs"}
            script["filenames"] = ["/work/target/release/build/rustversion/" + "b" * 16 + "/out/build_script_build"]
            policy["packages"][-1]["build_script"] = True
            records.append(script)
            self.assertEqual(len(MODULE.emitted_dependency_artifacts("\n".join(map(json.dumps, records)), "release", source, vendor, policy)), 6)
            for change in ("target_root", "wrong_package_unit", "script_escape"):
                bad = copy.deepcopy(records)
                if change == "target_root": bad[2]["filenames"][0] = bad[2]["filenames"][0].replace("/target/release/", "/target/x86_64-pc-windows-msvc/release/")
                if change == "wrong_package_unit": bad[2]["filenames"][0] = bad[2]["filenames"][0].replace("/garde_derive/", "/garde/")
                if change == "script_escape": bad[-1]["filenames"][0] = bad[-1]["filenames"][0].replace("/out/", "/../out/")
                with self.subTest(change=change), self.assertRaises(MODULE.Incomplete):
                    MODULE.emitted_dependency_artifacts("\n".join(map(json.dumps, bad)), "release", source, vendor, policy)

    def test_reached_lock_references_resolve_exact_versions_and_sources(self):
        registry = "registry+https://github.com/rust-lang/crates.io-index"
        for reference, extra in (("garde 0.23.0", '[[package]]\nname="garde"\nversion="9.0.0"\nsource="' + registry + '"\n'),
                                 ("garde 0.23.0 (" + registry + ")", '[[package]]\nname="garde"\nversion="0.23.0"\nsource="registry+https://unselected.example/index"\n')):
            with self.subTest(reference=reference), tempfile.TemporaryDirectory() as temporary:
                source, vendor, policy, records = emitted_fixture(Path(temporary))
                lock = source / "Cargo.lock"
                text = lock.read_text().replace('dependencies=["garde"]', 'dependencies=' + json.dumps([reference]), 1)
                lock.write_text(text + extra + '[[package]]\nname="unreached"\nversion="1.0.0"\n'
                                '[[package]]\nname="unreached"\nversion="2.0.0"\n')
                self.assertEqual(len(MODULE.emitted_dependency_artifacts("\n".join(map(json.dumps, records)), "release", source, vendor, policy)), 6)

    def test_missing_ambiguous_or_unadmitted_reached_lock_references_fail(self):
        registry = "registry+https://github.com/rust-lang/crates.io-index"
        for fault in ("ambiguous_version", "ambiguous_source", "missing", "wrong_source", "malformed", "duplicate_identity"):
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as temporary:
                source, vendor, policy, records = emitted_fixture(Path(temporary))
                lock = source / "Cargo.lock"; text = lock.read_text()
                if fault == "ambiguous_version": text += '[[package]]\nname="garde"\nversion="9.0.0"\nsource="' + registry + '"\n'
                if fault == "ambiguous_source": text += '[[package]]\nname="garde"\nversion="0.23.0"\nsource="registry+https://unselected.example/index"\n'
                if fault == "missing": text = text.replace('dependencies=["garde"]', 'dependencies=["garde 99.0.0"]', 1)
                if fault == "wrong_source": text = text.replace('dependencies=["garde"]', 'dependencies=["garde 0.23.0 (registry+https://unselected.example/index)"]', 1)
                if fault == "malformed": text = text.replace('dependencies=["garde"]', 'dependencies=["garde)"]', 1)
                if fault == "duplicate_identity": text += '[[package]]\nname="garde"\nversion="0.23.0"\nsource="' + registry + '"\n'
                lock.write_text(text)
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.emitted_dependency_artifacts("\n".join(map(json.dumps, records)), "release", source, vendor, policy)


if __name__ == "__main__":
    unittest.main()
