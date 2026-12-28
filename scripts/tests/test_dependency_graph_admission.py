"""Independent changed-graph age/custody controls; no registry or package code."""
from __future__ import annotations

import copy
from collections.abc import Callable
from datetime import datetime, timedelta, timezone
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import tomllib
from types import ModuleType, SimpleNamespace
from typing import Any
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("graph_cooldown_control", ROOT / "scripts/dependency_cooldown.py")
AGE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(AGE)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def _historical_fixture_serde_json_replay(test: unittest.TestCase) -> tuple[dict[str, Any], bytes, bytes]:
    """Restore the exact nested predecessor from the pinned historical successor."""
    fixtures: Path = ROOT / "scripts/tests/fixtures"
    raw: bytes = (fixtures / "service-fixture-serde-json-replay.json").read_bytes()
    emitted_lock: bytes = (fixtures / "service-fixture-serde-json-replay.lock").read_bytes()
    test.assertEqual(sha(raw), "c59a94b2ff062058993577380ae5c72ef9a7e9f2183f27734fe72292456b0c0e")
    test.assertEqual(sha(emitted_lock), "b7f6676826bcf0e0460012b0b218faf9644e8926a1a69502bbd1621266ff4181")
    record: dict[str, Any] = json.loads(raw)
    test.assertEqual(record["exception"], json.loads(
        (ROOT / "policy/dependency-age-service-fixture-serde-json-exception.json").read_bytes()))
    test.assertEqual(record["candidate_lockfile_sha256"], sha(emitted_lock))
    test.assertEqual(record["candidate_graph_sha256"], AGE.canonical(AGE.lock_document(emitted_lock)))

    # Revert the two approved leaf fields and verify the exact predecessor.
    selected_leaf: bytes = (
        b'name = "serde_json"\nversion = "1.0.157"\n'
        b'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
        b'checksum = "debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc"'
    )
    predecessor_leaf: bytes = (
        b'name = "serde_json"\nversion = "1.0.154"\n'
        b'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
        b'checksum = "e7e9cc8b1b85264074fbcc02a88680c4096b1e47df8f739dceb03bf482f04bd6"'
    )
    test.assertEqual(emitted_lock.count(selected_leaf), 1)
    predecessor: bytes = emitted_lock.replace(selected_leaf, predecessor_leaf, 1)
    test.assertEqual(sha(predecessor), "df0208f2f64fa7c8fb47ed25982fabd144da6a7f08092f75914bdcbf9f323bcb")
    return record, emitted_lock, predecessor


def _field_offset_history(test: unittest.TestCase) -> tuple[dict[str, Any], list[dict[str, str]]]:
    """Replay C394 using its original manifest map, registry delta and spent decision."""
    path: Path = ROOT / "scripts/tests/fixtures/dependency-age-field-offset-resolution-history.json"
    raw: bytes = AGE.read_input(path, AGE.MAX_RECORD_BYTES)
    test.assertEqual(sha(raw), "d919625d4967598056c363502d54556004f4e6750bdb2700bf0ede0a4d94a040")
    history: dict[str, object] = AGE._strict_json(raw)
    baseline: set[tuple[str, str, str, str]] = set(AGE._records(AGE.policy_records(original_policy())))
    added: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_added"]))
    removed: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_removed"]))
    test.assertTrue(removed <= baseline)
    test.assertFalse(added & baseline)
    registry: list[dict[str, str]] = AGE._ordered((baseline - removed) | added)
    parsed: object = history["resolution"]
    if type(parsed) is not dict:
        raise ValueError("Historical field-offset resolution must be an object")
    record: dict[str, Any] = parsed
    test.assertEqual(AGE.canonical(record), "641008105bc1cd15149cff209b7d7eecbf04880bbf60d3199e2b605daf71377f")
    AGE.validate_resolution(record, registry)
    return record, registry


def policy() -> dict[str, Any]:
    return json.loads((ROOT / "policy/ui-m0-dependencies.json").read_text())


def unchanged_workspace() -> dict[str, Any]:
    """Model a no-delta successor to isolate actual-file checks from the spent exception."""
    value: dict[str, Any] = policy()
    admission: dict[str, Any] = value["cooldown_admission"]
    predecessor: str = AGE.canonical(admission)
    prior: dict[str, Any] = AGE.accepted_checkpoint(predecessor)
    admission.update(baseline_lockfile_sha256=prior["lockfile_sha256"],
                     baseline_registry_sha256=prior["registry_sha256"])
    admission["resolution"].update(
        operation="workspace", command=["/toolchain/bin/cargo", "update", "--workspace"],
        package=None, version=None, proposed_lockfile_sha256=None,
        baseline_admission_sha256=predecessor, retained_exception_decisions=prior["exception_decisions"].copy(),
        baseline_lockfile_sha256=prior["lockfile_sha256"], baseline_registry_sha256=prior["registry_sha256"],
        added=[], removed=[], publication=[], exception=None,
    )
    AGE.validate_root_admission(ROOT, value)
    return value


def original_policy():
    """Read the inert registry inventory from the original OD-19 admission."""
    fixture = json.loads((ROOT / "scripts/tests/fixtures/dependency-age-original-registry.json").read_text())
    return {"packages": fixture["registry_entries"], "metadata_only_packages": [],
            "lockfile_sha256": fixture["lockfile_sha256"], "manifests_sha256": fixture["manifests_sha256"],
            "cooldown_admission": AGE.baseline_admission()}


def changed_policy():
    """Replace one registry identity beside every real unchanged transitive."""
    value = original_policy()
    original = next(p for p in value["packages"] if p["name"] == "ryu")
    old = {key: original[key] for key in ("name", "version", "checksum")}
    old["source"] = AGE.REGISTRY
    original["version"], original["checksum"] = "99.0.0", "1" * 64
    new = dict(old, version="99.0.0", checksum="1" * 64)
    records = AGE.policy_records(value)
    value["lockfile_sha256"] = "2" * 64
    record = {"scope": "product", "baseline_lockfile_sha256": AGE.BASELINE_LOCK,
        "baseline_admission_sha256": AGE.canonical(AGE.baseline_admission()), "retained_exception_decisions": [],
        "acquisition_filesystem": {"bytes": 536870912, "inodes": 16384, "device": 1},
        "baseline_registry_sha256": AGE.BASELINE_REGISTRY, "candidate_lockfile_sha256": "2" * 64,
        "candidate_graph_sha256": "3" * 64, "candidate_registry_sha256": AGE.canonical(records),
        "operation": "precise", "package": "ryu", "version": "99.0.0",
        "started_utc": "2026-11-13T12:00:00Z", "finished_utc": "2026-11-13T12:00:03Z",
        "cutoff_utc": "2026-10-30T12:00:00Z", "cargo_sha256": "4" * 64,
        "configuration_sha256": "5" * 64, "manifests_sha256": value["manifests_sha256"].copy(),
        "command": ["/toolchain/bin/cargo", "update", "--package", "ryu", "--precise", "99.0.0"],
        "exit_code": 0, "failure": None, "added": [new], "removed": [old],
        "publication": [{"package": new, "published_utc": "2026-10-29T12:00:00Z",
            "source_url": "https://index.crates.io/3/r/ryu", "index_record_sha256": "6" * 64,
            "index_record": {"name": "ryu", "vers": "99.0.0", "cksum": "1" * 64,
                             "pubtime": "2026-10-29T12:00:00Z", "yanked": False, "deps": []}}],
        "exception": None, "metadata_inventory_sha256": "7" * 64, "result_sha256": "8" * 64,
        "generated_lockfile_sha256": "2" * 64, "proposed_lockfile_sha256": None}
    record["publication"][0]["index_record_sha256"] = AGE.canonical(record["publication"][0]["index_record"])
    value["cooldown_admission"] = dict(AGE.baseline_admission(), status="resolved", resolution=record)
    return value


class GraphAgeControls(unittest.TestCase):
    def test_original_accepted_baseline_remains_a_separate_age_decision(self):
        value = original_policy()
        self.assertEqual(len(value["packages"]), 585)
        self.assertEqual(value["lockfile_sha256"], AGE.BASELINE_LOCK)
        self.assertEqual(AGE.canonical(AGE.policy_records(value)), AGE.BASELINE_REGISTRY)
        AGE.validate_policy_admission(value)
        self.assertEqual(value["cooldown_admission"], AGE.baseline_admission())

    def test_current_resolution_binds_exact_lock_and_accepted_predecessor(self):
        value = policy()
        AGE.validate_root_admission(ROOT, value)
        lock = (ROOT / "Cargo.lock").read_bytes()
        self.assertNotEqual(sha(lock), AGE.BASELINE_LOCK)
        registry = AGE.registry_records(lock)
        self.assertEqual(AGE.policy_records(value), registry)
        record = value["cooldown_admission"]["resolution"]
        self.assertEqual(value["cooldown_admission"]["status"], "resolved")
        prior = AGE.accepted_checkpoint(record["baseline_admission_sha256"])
        self.assertEqual(prior["lockfile_sha256"], record["baseline_lockfile_sha256"])
        self.assertEqual(prior["registry_sha256"], record["baseline_registry_sha256"])
        self.assertEqual(record["candidate_lockfile_sha256"], sha(lock))
        self.assertEqual(record["candidate_registry_sha256"], AGE.canonical(registry))
        self.assertEqual(record["candidate_graph_sha256"], AGE.canonical(AGE.lock_document(lock)))
        self.assertCountEqual([entry["package"] for entry in record["publication"]], record["added"])
        packages = tomllib.loads(lock.decode())["package"]
        self.assertEqual([p for p in packages if p["name"] == "windows-platform-native"],
                         [{"name": "windows-platform-native", "version": "0.0.0"}])
        self.assertIn("windows-platform-native", next(p for p in packages if p["name"] == "nevrotick-engine")["dependencies"])
        forged = copy.deepcopy(value)
        forged["cooldown_admission"] = AGE.baseline_admission()
        with self.assertRaises(AGE.Incomplete):
            AGE.validate_policy_admission(forged)

    def test_current_root_is_registered_as_next_resolution_baseline(self) -> None:
        value: dict[str, object] = policy()
        AGE.validate_root_admission(ROOT, value)
        lock: bytes = (ROOT / "Cargo.lock").read_bytes()
        admission_digest: str = AGE.canonical(value["cooldown_admission"])
        self.assertEqual(AGE.accepted_checkpoint(admission_digest), {
            "lockfile_sha256": sha(lock),
            "registry_sha256": AGE.canonical(AGE.registry_records(lock)),
            "exception_decisions": ["OD-04-CURVE25519-DALEK-20261202",
                                    "OD-04-FIELD-OFFSET-20261228",
                                    "OD-04-PIN-PROJECT-LITE-20261202", "OD-04-SERDE-JSON-20261207",
                                    "OD-04-URL-20261124"],
        })

    def test_field_offset_resolution_retains_exactly_one_completed_child(self) -> None:
        """Recomputed local hashes cannot turn a different run into this approved update."""
        original: dict[str, Any]
        records: list[dict[str, str]]
        original, records = _field_offset_history(self)
        decision: Path = ROOT / "policy/dependency-age-field-offset-exception.json"
        self.assertEqual(original["exception"], json.loads(decision.read_bytes()))
        self.assertEqual(original["command"], [
            "/toolchain/bin/cargo", "update", "--package", "field-offset@0.3.6", "--precise", "0.3.8",
        ])
        self.assertEqual(original["retained_exception_decisions"], [
            "OD-04-CURVE25519-DALEK-20261202", "OD-04-PIN-PROJECT-LITE-20261202",
            "OD-04-SERDE-JSON-20261207", "OD-04-URL-20261124",
        ])
        fault: str
        reason: str
        for fault, reason in (
            ("earlier-checkpoint", "exact root baseline"), ("rewire", "reproduced lock bytes and graph"),
            ("manifest", "exact root baseline"), ("missing-proposal", "exact root baseline"),
            ("yanked", "reviewed unyanked"), ("substituted", "reviewed unyanked"),
            ("second-result", "completed field-offset resolution"),
        ):
            record: dict[str, Any] = copy.deepcopy(original)
            if fault == "earlier-checkpoint":
                record["baseline_admission_sha256"] = "705b3b1b1365ad950ca499f6272f3e786cfc3e55c2cb698d3fbfc4993651a540"
            elif fault == "rewire":
                record["candidate_graph_sha256"] = "f" * 64
            elif fault == "manifest":
                record["manifests_sha256"]["Cargo.toml"] = "e" * 64
            elif fault == "missing-proposal":
                record["proposed_lockfile_sha256"] = None
            elif fault in ("yanked", "substituted"):
                item: dict[str, Any] = record["publication"][0]
                if fault == "yanked":
                    item["index_record"]["yanked"] = True
                else:
                    item["index_record"]["rust_version"] = "1.88"
                item["index_record_sha256"] = AGE.canonical(item["index_record"])
            else:
                record["result_sha256"] = "d" * 64
            with self.subTest(fault=fault), self.assertRaisesRegex(AGE.Incomplete, reason):
                AGE.validate_resolution(record, records)
        AGE.validate_resolution(original, records)

    def test_historical_url_resolution_requires_its_exact_cooldown_exception(self) -> None:
        fixture: Path = ROOT / "scripts/tests/fixtures/dependency-age-url-resolution-history.json"
        raw: bytes = fixture.read_bytes()
        self.assertEqual(sha(raw), "3ed985bb8aff634f591c4e753805edf55617610f10a3e1cf24f67a0f4df18680")
        history: dict = json.loads(raw)
        original: set[tuple[str, str, str, str]] = set(AGE._records(AGE.policy_records(original_policy())))
        added: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_added"]))
        removed: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_removed"]))
        self.assertTrue(removed <= original)
        self.assertFalse(added & original)
        registry: list[dict[str, str]] = AGE._ordered((original - removed) | added)
        record: dict = history["resolution"]
        self.assertEqual(record["exception"]["decision_id"], "OD-04-URL-20261124")
        self.assertCountEqual([(item["name"], item["version"]) for item in record["added"]],
                              [("url", "2.5.9"), ("form_urlencoded", "1.2.3")])
        AGE.validate_resolution(record, registry)
        record["exception"] = None
        with self.assertRaisesRegex(AGE.Incomplete, "insufficient publication age"):
            AGE.validate_resolution(record, registry)

    def test_historical_roughtime_resolution_inherits_url_history_without_an_exception(self) -> None:
        fixture: Path = ROOT / "scripts/tests/fixtures/dependency-age-roughtime-resolution-history.json"
        raw: bytes = fixture.read_bytes()
        self.assertEqual(sha(raw), "9d4173d6063d7c39e97a1063cd29ba6dc5ba0ff9c26543ceda0432f73fcacfd5")
        history: dict = json.loads(raw)
        original: set[tuple[str, str, str, str]] = set(AGE._records(AGE.policy_records(original_policy())))
        added: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_added"]))
        removed: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_removed"]))
        self.assertTrue(removed <= original)
        self.assertFalse(added & original)
        registry: list[dict[str, str]] = AGE._ordered((original - removed) | added)
        record: dict = history["resolution"]
        AGE.validate_resolution(record, registry)
        self.assertEqual(record["operation"], "workspace")
        self.assertIsNone(record["exception"])
        self.assertEqual(record["retained_exception_decisions"], ["OD-04-URL-20261124"])
        self.assertCountEqual([(item["name"], item["version"]) for item in record["added"]], [
            ("curve25519-dalek", "5.0.0"), ("curve25519-dalek-derive", "0.1.1"),
            ("ed25519", "3.0.0"), ("ed25519-dalek", "3.0.0"), ("fiat-crypto", "0.3.0"),
            ("sha2", "0.11.1"), ("signature", "3.0.0"),
        ])
        record["retained_exception_decisions"] = []
        with self.assertRaisesRegex(AGE.Incomplete, "approved baseline or prior exception scope"):
            AGE.validate_resolution(record, registry)

    def test_historical_pin_project_lite_resolution_binds_emitted_receipt_and_url_history(self) -> None:
        fixture: Path = ROOT / "scripts/tests/fixtures/dependency-age-pin-project-lite-resolution-history.json"
        raw: bytes = fixture.read_bytes()
        self.assertEqual(sha(raw), "de4821fc488968e2ea8404f5f68067218b240b8506085f07df986b2b1c46055f")
        history: dict = json.loads(raw)
        original: set[tuple[str, str, str, str]] = set(AGE._records(AGE.policy_records(original_policy())))
        added: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_added"]))
        removed: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_removed"]))
        self.assertTrue(removed <= original)
        self.assertFalse(added & original)
        registry: list[dict[str, str]] = AGE._ordered((original - removed) | added)
        record: dict = history["resolution"]
        AGE.validate_resolution(record, registry)
        # Actual guarded receipt from run 46938773091, job 143667353454.
        self.assertEqual(AGE.canonical(record), "41a5d0159b1a5003606c2faf7c1ff9ce67fc71cfa78b256910a748aa8313d681")
        self.assertEqual(record["baseline_admission_sha256"],
                         "c06cf3e63aabd26793e8fba2ea5067e89432aff24aed6ecd1bc6c6878ae94398")
        self.assertEqual(record["operation"], "precise")
        self.assertEqual(record["package"], "pin-project-lite@0.2.17")
        self.assertEqual(record["version"], "0.2.19")
        self.assertEqual(record["command"], ["/toolchain/bin/cargo", "update", "--package",
                                           "pin-project-lite@0.2.17", "--precise", "0.2.19"])
        self.assertEqual(record["retained_exception_decisions"], ["OD-04-URL-20261124"])
        self.assertEqual(record["exception"],
                         json.loads((ROOT / "policy/dependency-age-pin-project-lite-exception.json").read_text()))
        self.assertEqual(record["added"], [{
            "name": "pin-project-lite", "version": "0.2.19", "source": AGE.REGISTRY,
            "checksum": "f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe",
        }])
        self.assertEqual(record["removed"], [{
            "name": "pin-project-lite", "version": "0.2.17", "source": AGE.REGISTRY,
            "checksum": "a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd",
        }])
        self.assertEqual(record["publication"][0]["published_utc"], "2026-12-02T16:29:14Z")
        self.assertEqual(record["publication"][0]["source_url"], "https://index.crates.io/pi/n-/pin-project-lite")
        forged: dict = copy.deepcopy(record)
        forged["exception"] = None
        with self.assertRaisesRegex(AGE.Incomplete, "insufficient publication age"):
            AGE.validate_resolution(forged, registry)
        record["retained_exception_decisions"] = []
        with self.assertRaisesRegex(AGE.Incomplete, "approved baseline or prior exception scope"):
            AGE.validate_resolution(record, registry)

    def test_historical_curve25519_resolution_binds_emitted_receipt_and_prior_exceptions(self) -> None:
        fixture: Path = ROOT / "scripts/tests/fixtures/dependency-age-curve25519-resolution-history.json"
        raw: bytes = fixture.read_bytes()
        self.assertEqual(sha(raw), "235a112c923ea347472f599f757c9ae9b3f4d96f2689d488cfd3a24beddd9fc3")
        history: dict[str, object] = json.loads(raw)
        original: set[tuple[str, str, str, str]] = set(AGE._records(AGE.policy_records(original_policy())))
        added: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_added"]))
        removed: set[tuple[str, str, str, str]] = set(AGE._records(history["original_registry_removed"]))
        self.assertTrue(removed <= original)
        self.assertFalse(added & original)
        registry: list[dict[str, str]] = AGE._ordered((original - removed) | added)
        record: dict[str, object] = history["resolution"]
        AGE.validate_resolution(record, registry)
        # Actual guarded receipt from run 46951019236, job 143711971210.
        self.assertEqual(AGE.canonical(record), "f145615d4a915a6262f410977e7294eff05bfbcd5c7c30fa18c65b1d98c74595")
        self.assertEqual(record["baseline_admission_sha256"],
                         "489b10ac82d59171936df9cb5c012a305e330682a32ed779936343bc529c177c")
        self.assertEqual(record["baseline_lockfile_sha256"],
                         "bbce1b21a685af3d2f436ebb48efd51529ea03026ee3986ee9258dab89c6844b")
        self.assertEqual(record["candidate_lockfile_sha256"],
                         "62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085")
        self.assertEqual(record["operation"], "precise")
        self.assertEqual(record["package"], "curve25519-dalek@5.0.0")
        self.assertEqual(record["version"], "5.1.0")
        self.assertEqual(record["command"], ["/toolchain/bin/cargo", "update", "--package",
                                           "curve25519-dalek@5.0.0", "--precise", "5.1.0"])
        self.assertEqual(record["retained_exception_decisions"],
                         ["OD-04-PIN-PROJECT-LITE-20261202", "OD-04-URL-20261124"])
        self.assertEqual(record["exception"],
                         json.loads((ROOT / "policy/dependency-age-curve25519-dalek-exception.json").read_text()))
        self.assertEqual(record["added"], [{
            "name": "curve25519-dalek", "version": "5.1.0", "source": AGE.REGISTRY,
            "checksum": "94c1aa5a9b7626ed65ac0cf5ea9d4f1547af89017fbac20bd4de40022fff516f",
        }])
        self.assertEqual(record["removed"], [{
            "name": "curve25519-dalek", "version": "5.0.0", "source": AGE.REGISTRY,
            "checksum": "b5eed333089e2e1c1ac8c6c0398e5e2497b4c9926ca6d0365ed1e099afa5bc23",
        }])
        self.assertEqual(record["publication"][0]["published_utc"], "2026-11-29T06:38:12Z")
        self.assertEqual(record["publication"][0]["source_url"], "https://index.crates.io/cu/rv/curve25519-dalek")
        self.assertEqual(record["publication"][0]["index_record_sha256"],
                         "2df3ecf0c8e20619fd00d30b4b368d1dec364b8db8635e9ef51245d349bb08c5")
        self.assertEqual(record["metadata_inventory_sha256"],
                         "083543cb853f7cbd6f8d09d5af3f703e3393e3f915d13808e52388fc4d133706")
        self.assertEqual(record["result_sha256"],
                         "3f0800a3332bad7c01d80a322c60956af1d0efd69d6c953aabef16b88b1c274f")
        forged: dict[str, object] = copy.deepcopy(record)
        forged["exception"] = None
        with self.assertRaisesRegex(AGE.Incomplete, "insufficient publication age"):
            AGE.validate_resolution(forged, registry)
        retained: list[str]
        for retained in ([], ["OD-04-URL-20261124"], ["OD-04-PIN-PROJECT-LITE-20261202"]):
            forged = copy.deepcopy(record)
            forged["retained_exception_decisions"] = retained
            with self.subTest(retained=retained), self.assertRaisesRegex(
                    AGE.Incomplete, "approved baseline or prior exception scope"):
                AGE.validate_resolution(forged, registry)

    def test_relabelled_new_version_or_lock_is_not_grandfathered(self):
        for field in ("version", "checksum", "lock"):
            value = original_policy()
            if field == "lock":
                value["lockfile_sha256"] = "a" * 64
            else:
                value["packages"][0][field] = "99.0.0" if field == "version" else "a" * 64
            with self.subTest(field=field), self.assertRaises(AGE.Incomplete):
                AGE.validate_policy_admission(value)

    def test_complete_old_enough_resolved_delta_has_a_healthy_neighbor(self):
        AGE.validate_policy_admission(changed_policy())

    def test_ordinary_product_delta_requires_explicitly_unyanked_index_record(self) -> None:
        """A valid timestamp, checksum and recomputed index digest cannot replace this decision."""
        value: dict[str, Any] = changed_policy()
        AGE.validate_policy_admission(value)
        item: dict[str, Any] = value["cooldown_admission"]["resolution"]["publication"][0]
        raw: dict[str, object] = item["index_record"]
        self.assertIs(raw.pop("yanked"), False)
        marker: object
        for marker in ("missing", True, None, 0, "false"):
            if marker != "missing":
                raw["yanked"] = marker
            item["index_record_sha256"] = AGE.canonical(raw)
            with self.subTest(marker=marker), self.assertRaisesRegex(AGE.Incomplete, "explicitly unyanked"):
                AGE.validate_policy_admission(value)
        raw["yanked"] = False
        item["index_record_sha256"] = AGE.canonical(raw)
        AGE.validate_policy_admission(value)

    def test_young_unknown_or_wrong_time_source_version_is_rejected(self):
        for change in ("young", "unknown", "wrong-source", "wrong-package", "duplicate", "missing"):
            value = changed_policy()
            record = value["cooldown_admission"]["resolution"]
            item = record["publication"][0]
            if change == "young": item["published_utc"] = "2026-10-31T12:00:00Z"
            if change == "unknown": item["published_utc"] = None
            if change in ("young", "unknown"):
                item["index_record"]["pubtime"] = item["published_utc"]
                item["index_record_sha256"] = AGE.canonical(item["index_record"])
            if change == "wrong-source": item["source_url"] = "https://unreviewed.invalid/ryu"
            if change == "wrong-package": item["package"] = dict(item["package"], version="98.0.0")
            if change == "duplicate": record["publication"].append(copy.deepcopy(item))
            if change == "missing": record["publication"] = []
            with self.subTest(change=change), self.assertRaises(AGE.Incomplete):
                AGE.validate_policy_admission(value)

    def test_omitted_added_removed_or_transitive_identity_fails_reconstruction(self):
        for change in ("added", "removed", "transitive"):
            value = changed_policy()
            record = value["cooldown_admission"]["resolution"]
            if change in ("added", "removed"): record[change] = []
            else:
                record["removed"] += [dict(name="forged-transitive", version="1.0.0", source=AGE.REGISTRY, checksum="a" * 64)]
                record["removed"].sort(key=lambda p: tuple(p[k] for k in ("name", "version", "source", "checksum")))
            with self.subTest(change=change), self.assertRaises(AGE.Incomplete):
                AGE.validate_policy_admission(value)

    def test_missing_resolution_failed_child_or_wrong_cutoff_is_not_evidence(self):
        for change in ("absent", "failure", "cutoff", "interval", "override", "different-generated-lock", "wrong-manifest"):
            value = changed_policy()
            record = value["cooldown_admission"]["resolution"]
            if change == "absent": value["cooldown_admission"]["resolution"] = None
            if change == "failure": record["exit_code"] = 101
            if change == "cutoff": record["cutoff_utc"] = "2026-10-31T12:00:00Z"
            if change == "interval": record["finished_utc"] = "2026-11-13T12:06:00Z"
            if change == "override": record["command"] += ["--config", 'resolver.incompatible-publish-age="allow"']
            if change == "different-generated-lock": record["generated_lockfile_sha256"] = "f" * 64
            if change == "wrong-manifest": record["manifests_sha256"]["Cargo.toml"] = "f" * 64
            with self.subTest(change=change), self.assertRaises(AGE.Incomplete):
                AGE.validate_policy_admission(value)

    def test_full_lock_graph_hash_preserves_edge_only_import_differences(self):
        first = b'version=4\n[[package]]\nname="local"\nversion="0.0.0"\ndependencies=["first"]\n'
        second = first.replace(b'"first"', b'"second"')
        self.assertEqual(AGE.registry_records(first), AGE.registry_records(second))
        self.assertNotEqual(AGE.canonical(AGE.lock_document(first)), AGE.canonical(AGE.lock_document(second)))
        AGE.require_reproduced_lock(first, first)
        with self.assertRaisesRegex(AGE.Incomplete, "graph/edges"):
            AGE.require_reproduced_lock(first, second)

    def test_root_context_accepts_only_the_bound_fixture_successor(self) -> None:
        """Require the current nested manifest and lock together."""
        value: dict[str, Any] = policy()
        self.assertEqual(value["cooldown_admission"]["resolution"]["manifests_sha256"][AGE.SERVICE_FIXTURE_MANIFEST],
                         AGE.SERVICE_FIXTURE_CURRENT_MANIFEST)
        self.assertNotIn(AGE.SERVICE_FIXTURE_MANIFEST, value["manifests_sha256"])
        AGE.validate_root_admission(ROOT, value)
        original_read: Callable[[Path, int], bytes] = AGE.read_input
        substituted: str
        for substituted in (AGE.SERVICE_FIXTURE_MANIFEST, AGE.SERVICE_FIXTURE_LOCK):
            def read_changed(path: Path, maximum: int, name: str = substituted) -> bytes:
                original: bytes = original_read(path, maximum)
                return original + b"\n# different fixture bytes\n" if path == ROOT / name else original

            with self.subTest(path=substituted), patch.object(AGE, "read_input", side_effect=read_changed):
                with self.assertRaisesRegex(AGE.Incomplete, "Actual complete resolution manifest context differs"):
                    AGE.validate_root_admission(ROOT, value)

    def test_core_settlement_retains_predecessor_and_binds_the_exact_local_lock_delta(self) -> None:
        """The current fixture checkpoint advances two local edges and no registry identities."""
        old: AGE.ServiceFixtureCheckpoint = AGE.service_fixture_checkpoint(
            None, baseline_admission_sha256="73ae412f19deb9a28cc54dcabf2000e00c86c1b6cf18acf101484f50a9f45c9c",
        )
        self.assertEqual(old.lockfile_sha256, "40fec329d088eca7443fd6b261c64c63e5978b2dd1a3ab106057dbe88ee7478b")
        current: AGE.ServiceFixtureCheckpoint = AGE.service_fixture_checkpoint(None)
        manifest: bytes = (ROOT / AGE.SERVICE_FIXTURE_MANIFEST).read_bytes()
        lock: bytes = (ROOT / AGE.SERVICE_FIXTURE_LOCK).read_bytes()
        self.assertEqual(sha(manifest), AGE.SERVICE_FIXTURE_CURRENT_MANIFEST)
        self.assertEqual(sha(lock), current.lockfile_sha256)
        self.assertEqual(current.registry_sha256, old.registry_sha256)
        self.assertEqual(current.retained_decisions, old.retained_decisions)
        self.assertEqual(AGE.canonical(AGE.registry_records(lock)), old.registry_sha256)

        # Independently reconstruct the previous exact lock solely for a readback/refusal control.
        blocks: list[bytes] = lock.split(b"[[package]]")
        fixture: int = next(i for i, row in enumerate(blocks) if b'\nname = "nevrotick-windows-service-fixture"\n' in row)
        edges: bytes = b' "time-core",\n "time-domain",\n'
        self.assertEqual(blocks[fixture].count(edges), 1)
        blocks[fixture] = blocks[fixture].replace(edges, b"", 1)
        core: int = next(i for i, row in enumerate(blocks) if b'\nname = "time-core"\nversion = "0.0.0"\n' in row)
        self.assertEqual(blocks[core], b'\nname = "time-core"\nversion = "0.0.0"\ndependencies = [\n "garde",\n "time-domain",\n]\n\n')
        del blocks[core]
        previous: bytes = b"[[package]]".join(blocks)
        self.assertEqual(sha(previous), old.lockfile_sha256)
        self.assertEqual(AGE.registry_records(previous), AGE.registry_records(lock))
        original_read: Callable[[Path, int], bytes] = AGE.read_input

        def read_predecessor_lock(path: Path, maximum: int) -> bytes:
            return previous if path == ROOT / AGE.SERVICE_FIXTURE_LOCK else original_read(path, maximum)

        AGE.validate_root_admission(ROOT, policy())
        with patch.object(AGE, "read_input", side_effect=read_predecessor_lock):
            with self.assertRaisesRegex(AGE.Incomplete, "complete resolution manifest context differs from the fixture lock"):
                AGE.validate_root_admission(ROOT, policy())

    def test_fixture_serde_exception_is_separate_and_requires_the_exact_proposal(self) -> None:
        receipt_path: Path = ROOT / "policy/dependency-age-service-fixture-serde-json-exception.json"
        receipt: dict[str, object] = json.loads(receipt_path.read_bytes())
        AGE.validate_exception(receipt, scope="service-fixture")
        scope: str
        for scope in ("product", "standalone"):
            with self.subTest(scope=scope), self.assertRaisesRegex(AGE.Incomplete, "another resolution scope"):
                AGE.validate_exception(receipt, scope=scope)
        prior: AGE.ServiceFixtureCheckpoint = AGE.service_fixture_checkpoint(receipt)
        self.assertEqual(prior.prior_resolution_sha256,
                         "f0db356a1c3a660f48d765581d945f90e688631dc5a2215b7b7947fe1357f8dd")
        self.assertEqual(prior.retained_decisions, ("OD-04-PIN-PROJECT-LITE-FIXTURE-20261202",))
        pins: tuple[str, str, str] = (
            "df0208f2f64fa7c8fb47ed25982fabd144da6a7f08092f75914bdcbf9f323bcb",
            "b7f6676826bcf0e0460012b0b218faf9644e8926a1a69502bbd1621266ff4181",
            "f95e500b3943daf6cd38fb52956e17611384068e2119db9b68dc16d039425b02",
        )
        AGE.require_serde_json_proposal(*pins, scope="service-fixture")
        index: int
        for index in range(len(pins)):
            changed: list[str] = list(pins)
            changed[index] = "0" * 64
            with self.subTest(changed_pin=index), self.assertRaisesRegex(AGE.Incomplete, "approved nested baseline"):
                AGE.require_serde_json_proposal(*changed, scope="service-fixture")

    def test_historical_fixture_serde_json_replay_binds_the_exact_graph(self) -> None:
        record: dict[str, Any]
        emitted_lock: bytes
        predecessor: bytes
        record, emitted_lock, predecessor = _historical_fixture_serde_json_replay(self)
        selected: list[dict[str, str]] = AGE.registry_records(emitted_lock)
        predecessor_registry: str = AGE.canonical(AGE.registry_records(predecessor))
        AGE.validate_resolution(record, selected, scope="service-fixture",
                                baseline_lock=sha(predecessor), baseline_registry=predecessor_registry)
        with self.assertRaisesRegex(AGE.Incomplete, "substitutes its retained baseline"):
            AGE.validate_resolution(record, selected, scope="service-fixture",
                                    baseline_lock=sha(predecessor + b"\n"), baseline_registry=predecessor_registry)

    def test_actual_manifest_change_cannot_publish_unchanged_baseline(self) -> None:
        value: dict[str, Any] = unchanged_workspace()
        value["manifests_sha256"]["Cargo.toml"] = "f" * 64
        value["cooldown_admission"]["resolution"]["manifests_sha256"]["Cargo.toml"] = "f" * 64
        AGE.validate_policy_admission(value)
        with self.assertRaisesRegex(AGE.Incomplete, "manifest"):
            AGE.validate_root_admission(ROOT, value)

    def test_actual_full_lock_rewiring_invalidates_record_even_with_same_registry_versions(self) -> None:
        value: dict[str, Any] = unchanged_workspace()
        record: dict[str, Any] = value["cooldown_admission"]["resolution"]
        original: bytes = (ROOT / "Cargo.lock").read_bytes()
        changed: bytes = original.replace(b' "garde",', b' "ryu",', 1)
        self.assertNotEqual(original, changed)
        self.assertEqual(AGE.registry_records(original), AGE.registry_records(changed))
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            name: str
            for name in (*record["manifests_sha256"], ".cargo/config.toml", "policy/tool-manifest.json"):
                destination: Path = root / name
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes((ROOT / name).read_bytes())
            (root / "Cargo.lock").write_bytes(changed)
            value["lockfile_sha256"] = record["candidate_lockfile_sha256"] = record["generated_lockfile_sha256"] = sha(changed)
            AGE.validate_policy_admission(value)
            with self.assertRaisesRegex(AGE.Incomplete, "full lock graph"):
                AGE.validate_root_admission(root, value)

    def test_missing_or_forged_retained_raw_publication_record_is_not_accepted(self):
        for change in ("absent", "timestamp", "checksum", "row-hash"):
            value = changed_policy()
            item = value["cooldown_admission"]["resolution"]["publication"][0]
            if change == "absent": item.pop("index_record")
            if change == "timestamp": item["index_record"]["pubtime"] = "2026-01-01T00:00:00Z"
            if change == "checksum": item["index_record"]["cksum"] = "f" * 64
            if change == "row-hash": item["index_record_sha256"] = "f" * 64
            with self.subTest(change=change), self.assertRaises(AGE.Incomplete):
                AGE.validate_policy_admission(value)

    def test_unsupported_fractional_publication_time_is_not_rounded_into_eligibility(self):
        value = changed_policy()
        item = value["cooldown_admission"]["resolution"]["publication"][0]
        item["published_utc"] = item["index_record"]["pubtime"] = "2026-10-30T12:00:00.0001Z"
        item["index_record_sha256"] = AGE.canonical(item["index_record"])
        with self.assertRaises(AGE.Incomplete): AGE.validate_policy_admission(value)

    def test_forbidden_nonregistry_or_duplicate_lock_identity(self):
        for suffix in ('source="git+https://example.invalid/repo"\nchecksum="'+'a'*64+'"\n', ''):
            text = 'version=4\n[[package]]\nname="one"\nversion="1.0.0"\n'+suffix
            if not suffix: text += '[[package]]\nname="one"\nversion="1.0.0"\n'
            with self.subTest(suffix=suffix), self.assertRaises(AGE.Incomplete): AGE.lock_document(text.encode())


class ChildBoundaryControls(unittest.TestCase):
    def test_field_offset_decision_is_limited_to_the_approved_root_child(self) -> None:
        """Keep the exact proposal separate from inherited and standalone decisions."""
        decision: dict[str, object] = json.loads(
            (ROOT / "policy/dependency-age-field-offset-exception.json").read_bytes())
        self.assertEqual(AGE.canonical(decision), "0ae0ae6628d6f53226e978015e792ac3b4b3e12deb11d887a4d8811004dedb75")
        self.assertEqual(decision["requested_package"], "field-offset@0.3.6")
        self.assertEqual(decision["requested_version"], "0.3.8")
        self.assertEqual(decision["decision_sha256"], "272a03ec72ba2c3a0013025629d13d8c4e70513b6c48a38e9e537345d1b85b69")
        self.assertEqual(decision["features"], [])
        self.assertEqual(decision["targets"], ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"])
        override: str = "CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE"
        self.assertNotIn(override, AGE.resolution_environment("/toolchain", "/home", "/tmp"))
        self.assertEqual(AGE.validate_exception(decision, scope="product"), decision)
        with self.assertRaisesRegex(AGE.Incomplete, "another resolution scope"):
            AGE.validate_exception(decision, scope="standalone")
        with self.assertRaisesRegex(AGE.Incomplete, "already consumed"):
            AGE.resolution_environment("/toolchain", "/home", "/tmp", decision)
        scope: str
        for scope in ("standalone", "service-fixture", "cng-lifecycle", "nts-ke-peer"):
            with self.subTest(scope=scope), self.assertRaises(AGE.Incomplete):
                AGE.resolution_environment("/toolchain", "/home", "/tmp", decision, scope=scope)
        with self.assertRaisesRegex(AGE.Incomplete, "individually admitted OD-04"):
            AGE.validate_exception(dict(decision, features=["default"]), scope="product")
        self.assertNotIn(override, AGE.resolution_environment("/toolchain", "/home", "/tmp"))

    def test_field_offset_proposal_binds_the_specific_predecessor_and_all_inputs(self) -> None:
        """A different approved predecessor has the same lock and registry, but different manifests."""
        approved: str = "0389083f5dce0d0bc418cec229329d6d6de2c1625895e28f57f807e3907df589"
        other: str = "705b3b1b1365ad950ca499f6272f3e786cfc3e55c2cb698d3fbfc4993651a540"
        self.assertEqual(AGE.accepted_checkpoint(approved), AGE.accepted_checkpoint(other))
        pins: tuple[str, ...] = (
            approved,
            "b367cabc9d27677ec58c4bdb39c1113a19cce4b7feabfd6c0463b830924aff9c",
            "272a03ec72ba2c3a0013025629d13d8c4e70513b6c48a38e9e537345d1b85b69",
            "a908205ed17d4ebaadcde9e4d56f0d29e54e36b841139b2ec656a908e3d64cb4",
            "0f56f93b35b5d85a490afe3d62f53511f5697465b0d18564ffee805b761232a5",
            "84d55d77232a921da96bcf2e1f78532ef5c5221803aae4448d9e220d48ebd808",
        )
        AGE.require_field_offset_proposal(*pins)
        index: int
        for index in range(len(pins)):
            changed: list[str] = list(pins)
            changed[index] = other if index == 0 else "0" * 64
            with self.subTest(index=index), self.assertRaisesRegex(AGE.Incomplete, "exact root baseline"):
                AGE.require_field_offset_proposal(*changed)
        with self.assertRaisesRegex(AGE.Incomplete, "exact root baseline"):
            AGE.require_field_offset_proposal(*pins[:2], None, *pins[3:])
        AGE.require_field_offset_proposal(*pins)

    def test_oversized_inputs_fail_before_body_read_or_json_decode(self):
        custody = AGE._input_custody()
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "oversized"
            for maximum in (AGE.MAX_LOCK_BYTES, AGE.MAX_MANIFEST_BYTES, AGE.MAX_CONFIGURATION_BYTES, AGE.MAX_TOOL_BYTES):
                with path.open("wb") as stream: stream.truncate(maximum + 1)
                with self.subTest(maximum=maximum), patch.object(custody.os, "read", side_effect=AssertionError("Body read preceded size admission")):
                    with self.assertRaises(AGE.Incomplete): AGE.read_input(path, maximum)
                    with self.assertRaises(AGE.Incomplete): AGE.digest_input(path, maximum)
        with patch.object(AGE.json, "loads", side_effect=AssertionError("Decoded oversized raw JSON")):
            with self.assertRaises(AGE.Incomplete): AGE._strict_json(b"x" * (AGE.MAX_RECORD_BYTES + 1))

    def test_bounded_input_rejects_redirected_ancestor_beside_healthy_regular_file(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            real = root / "real"
            real.mkdir()
            (real / "data").write_bytes(b"bounded")
            (root / "alias").symlink_to(real, target_is_directory=True)
            self.assertEqual(AGE.read_input(real / "data", 7), b"bounded")
            with self.assertRaises(AGE.Incomplete): AGE.read_input(root / "alias/data", 7)

    def test_fixed_precise_workspace_initial_commands_reject_arbitrary_overrides(self):
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "precise", "ryu", "1.0.23"),
            ["/toolchain/bin/cargo", "update", "--package", "ryu", "--precise", "1.0.23"])
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "workspace"), ["/toolchain/bin/cargo", "update", "--workspace"])
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "initial"), ["/toolchain/bin/cargo", "generate-lockfile"])
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "precise", "syn@2.0.119", "2.0.120"),
            ["/toolchain/bin/cargo", "update", "--package", "syn@2.0.119", "--precise", "2.0.120"])
        for args in (("--config",), ("workspace", "extra", "1.0.0"), ("precise", "ryu", "1 --config=allow")):
            with self.subTest(args=args), self.assertRaises(AGE.Incomplete): AGE.resolution_command("/toolchain/bin/cargo", *args)

    def test_caller_cannot_claim_urgent_authority_and_normal_env_never_inherits_allow(self):
        with patch.dict(os.environ, {"CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE": "allow", "SECRET_TOKEN": "must-not-copy"}):
            ordinary = AGE.resolution_environment("/toolchain", "/work/cargo-home", "/work/tmp")
        self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", ordinary)
        self.assertNotIn("SECRET_TOKEN", ordinary)
        with self.assertRaises(AGE.Incomplete):
            AGE.resolution_environment("/toolchain", "/work/cargo-home", "/work/tmp", {"approved_by": "David"})

    def test_pin_project_lite_owner_receipt_is_individually_admitted(self) -> None:
        receipt: dict = json.loads((ROOT / "policy/dependency-age-pin-project-lite-exception.json").read_text())
        expected: dict = {
            "decision_id": "OD-04-PIN-PROJECT-LITE-20261202",
            "decision_ref": "docs/nevrotick-owner-decisions.md#pin-project-lite-dependency-cooldown-exception--2-december-2026",
            "decision_sha256": "c73457276d77ed5ed19373e7fa8f78da30b9f5b2cb74b50798c6e10e55659126",
            "requested_package": "pin-project-lite@0.2.17",
            "requested_version": "0.2.19",
            "reason": "Resolve upstream yanks blocking strict graph admission with the individually approved one-crate soundness-fix update.",
            "primary_fix_evidence": [
                "https://crates.io/api/v1/crates/pin-project-lite/0.2.19",
                "https://github.com/taiki-e/pin-project-lite/releases/tag/v0.2.19",
                "https://raw.githubusercontent.com/taiki-e/pin-project-lite/84b4841c36fc562b54b8c4be8f31d741cf20dc83/CHANGELOG.md",
            ],
            "targets": ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"],
            "features": [],
            "delta_sha256": "f184e810f00d2bda6ada428e5fb2953de6873483537703d15a3a7f5ca77096a1",
        }
        self.assertEqual(AGE.canonical(receipt), "cbc892db5464afaaeb24342d6b415810c740ef204591b71d7793f7b3a7ce734c")
        self.assertEqual(AGE.validate_exception(receipt), expected)

    def test_pin_project_lite_exception_rejects_changed_identity_delta_or_evidence(self) -> None:
        receipt: dict = json.loads((ROOT / "policy/dependency-age-pin-project-lite-exception.json").read_text())
        AGE.validate_exception(receipt)
        substitutions: dict[str, object] = {
            "requested_package": "ryu@1.0.23",
            "requested_version": "0.2.20",
            "delta_sha256": "0" * 64,
            "primary_fix_evidence": ["https://unreviewed.invalid/replacement"],
            "decision_sha256": "0" * 64,
        }
        for field, replacement in substitutions.items():
            forged: dict = dict(receipt, **{field: replacement})
            with self.subTest(field=field), self.assertRaisesRegex(AGE.Incomplete, "No individually admitted OD-04"):
                AGE.validate_exception(forged)
            with self.subTest(field=field, consumer="child"), self.assertRaisesRegex(AGE.Incomplete, "No individually admitted OD-04"):
                AGE.resolution_environment("/toolchain", "/work/cargo-home", "/work/tmp", forged)

    def test_pin_project_lite_exception_allow_is_confined_to_its_fresh_child(self) -> None:
        receipt: dict = json.loads((ROOT / "policy/dependency-age-pin-project-lite-exception.json").read_text())
        with patch.dict(os.environ, {"CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE": "allow", "SECRET_TOKEN": "must-not-copy"}):
            before: dict[str, str] = dict(os.environ)
            child: dict[str, str] = AGE.resolution_environment("/toolchain", "/work/cargo-home", "/work/tmp", receipt)
            self.assertEqual(child["CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE"], "allow")
            ordinary: dict[str, str] = AGE.resolution_environment("/toolchain", "/work/next", "/work/next-tmp")
            self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", ordinary)
            self.assertNotIn("SECRET_TOKEN", child)
            self.assertNotIn("SECRET_TOKEN", ordinary)
            self.assertEqual(dict(os.environ), before)
        configuration: dict = tomllib.loads((ROOT / ".cargo/config.toml").read_text())
        self.assertEqual(configuration["registry"]["global-min-publish-age"], "14 days")
        self.assertEqual(configuration["resolver"]["incompatible-publish-age"], "deny")

    def test_pin_project_lite_exception_cannot_approve_unrelated_actual_delta(self) -> None:
        value: dict = changed_policy()
        AGE.validate_policy_admission(value)
        record: dict = value["cooldown_admission"]["resolution"]
        self.assertEqual([(item["name"], item["version"]) for item in record["added"]], [("ryu", "99.0.0")])
        record["exception"] = json.loads((ROOT / "policy/dependency-age-pin-project-lite-exception.json").read_text())
        record["package"] = "pin-project-lite@0.2.17"
        record["version"] = "0.2.19"
        record["command"] = ["/toolchain/bin/cargo", "update", "--package", "pin-project-lite@0.2.17", "--precise", "0.2.19"]
        with self.assertRaisesRegex(AGE.Incomplete, "Urgent approval does not bind the complete actual resolution delta"):
            AGE.validate_policy_admission(value)

    def test_curve25519_owner_receipt_is_individually_admitted(self) -> None:
        receipt: dict = json.loads((ROOT / "policy/dependency-age-curve25519-dalek-exception.json").read_text())
        expected: dict = {
            "decision_id": "OD-04-CURVE25519-DALEK-20261202",
            "decision_ref": "docs/nevrotick-owner-decisions.md#curve25519-dependency-cooldown-exception--2-december-2026",
            "decision_sha256": "61df6cfa816a44593eec2805bf267c95359e094e5164f463ec850efdabb59c53",
            "requested_package": "curve25519-dalek@5.0.0",
            "requested_version": "5.1.0",
            "reason": "Resolve the current Roughtime advisory gate through the separately approved fixed upstream release; no current NevroTick AVX512 exposure is claimed.",
            "primary_fix_evidence": [
                "https://rustsec.org/advisories/RUSTSEC-2026-0620.html",
                "https://crates.io/api/v1/crates/curve25519-dalek/5.1.0",
                "https://github.com/dalek-cryptography/curve25519-dalek/blob/d0d2dd7863decd4db8e05d7c575c16cdca94b83b/curve25519-dalek/CHANGELOG.md",
            ],
            "targets": ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"],
            "features": [],
            "delta_sha256": "cd97fa12f65240bb1a005a074e0dcdf731ce6c54371fe5b3b3d88f9d78a912e2",
        }
        self.assertEqual(AGE.canonical(receipt), "f801568f1f44a1f33c8697e2673aa1ea5df85dd7813c2b46fd2c6f2edbf58eb3")
        self.assertEqual(AGE.validate_exception(receipt), expected)

    def test_curve25519_exception_rejects_changed_receipt_fields(self) -> None:
        receipt: dict = json.loads((ROOT / "policy/dependency-age-curve25519-dalek-exception.json").read_text())
        AGE.validate_exception(receipt)
        substitutions: dict[str, object] = {
            "decision_id": "OD-04-PIN-PROJECT-LITE-20261202",
            "decision_ref": "docs/nevrotick-owner-decisions.md#unapproved",
            "decision_sha256": "0" * 64,
            "requested_package": "curve25519-dalek@5.1.0",
            "requested_version": "5.1.1",
            "reason": "An unapproved replacement rationale.",
            "primary_fix_evidence": ["https://unreviewed.invalid/replacement"],
            "targets": ["x86_64-unknown-linux-gnu"],
            "features": ["alloc"],
            "delta_sha256": "0" * 64,
        }
        field: str
        replacement: object
        for field, replacement in substitutions.items():
            forged: dict = dict(receipt, **{field: replacement})
            with self.subTest(field=field), self.assertRaisesRegex(AGE.Incomplete, "No individually admitted OD-04"):
                AGE.validate_exception(forged)
            with self.subTest(field=field, consumer="child"), self.assertRaisesRegex(AGE.Incomplete, "No individually admitted OD-04"):
                AGE.resolution_environment("/toolchain", "/work/cargo-home", "/work/tmp", forged)

    def test_curve25519_exception_allow_is_confined_to_its_fresh_child(self) -> None:
        receipt: dict = json.loads((ROOT / "policy/dependency-age-curve25519-dalek-exception.json").read_text())
        with patch.dict(os.environ, {"CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE": "allow", "SECRET_TOKEN": "must-not-copy"}):
            before: dict[str, str] = dict(os.environ)
            child: dict[str, str] = AGE.resolution_environment("/toolchain", "/work/cargo-home", "/work/tmp", receipt)
            self.assertEqual(child["CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE"], "allow")
            ordinary: dict[str, str] = AGE.resolution_environment("/toolchain", "/work/next", "/work/next-tmp")
            self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", ordinary)
            self.assertNotIn("SECRET_TOKEN", child)
            self.assertNotIn("SECRET_TOKEN", ordinary)
            self.assertEqual(dict(os.environ), before)
        configuration: dict = tomllib.loads((ROOT / ".cargo/config.toml").read_text())
        self.assertEqual(configuration["registry"]["global-min-publish-age"], "14 days")
        self.assertEqual(configuration["resolver"]["incompatible-publish-age"], "deny")

    def test_curve25519_exception_cannot_approve_unrelated_actual_delta(self) -> None:
        value: dict = changed_policy()
        AGE.validate_policy_admission(value)
        record: dict = value["cooldown_admission"]["resolution"]
        self.assertEqual([(item["name"], item["version"]) for item in record["added"]], [("ryu", "99.0.0")])
        record["exception"] = json.loads((ROOT / "policy/dependency-age-curve25519-dalek-exception.json").read_text())
        record["package"] = "curve25519-dalek@5.0.0"
        record["version"] = "5.1.0"
        record["command"] = ["/toolchain/bin/cargo", "update", "--package", "curve25519-dalek@5.0.0", "--precise", "5.1.0"]
        with self.assertRaisesRegex(AGE.Incomplete, "Urgent approval does not bind the complete actual resolution delta"):
            AGE.validate_policy_admission(value)

    def test_serde_json_exception_admits_only_the_product_child(self) -> None:
        receipt: dict = json.loads((ROOT / "policy/dependency-age-serde-json-exception.json").read_text())
        self.assertEqual(AGE.canonical(receipt), "c630b524c9b60392bec02da8e4657390143cab2bfaac07f51120f50ed90074f0")
        self.assertEqual(receipt["decision_id"], "OD-04-SERDE-JSON-20261207")
        self.assertEqual(receipt["decision_sha256"], "062c0cb609afa3fcf87fb06587c7bbe8c67a6529ba751b959aaf5ca9fd8f152c")
        self.assertEqual(receipt["requested_package"], "serde_json@1.0.154")
        self.assertEqual(receipt["requested_version"], "1.0.157")
        child = AGE.resolution_environment("/toolchain", "/work/home", "/work/tmp", receipt, scope="product")
        self.assertEqual(child["CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE"], "allow")
        for scope in ("standalone", "service-fixture"):
            with self.subTest(scope=scope), self.assertRaisesRegex(AGE.Incomplete, "another resolution scope"):
                AGE.resolution_environment("/toolchain", "/work/home", "/work/tmp", receipt, scope=scope)
        with self.assertRaisesRegex(AGE.Incomplete, "No individually admitted OD-04"):
            AGE.validate_exception(dict(receipt, delta_sha256="0" * 64), scope="product")
        ordinary = AGE.resolution_environment("/toolchain", "/work/ordinary", "/work/tmp")
        self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", ordinary)

    def test_serde_json_exception_binds_complete_proposal_and_ordinary_age(self) -> None:
        # Replay the accepted predecessor inventory and an inert candidate record.
        history_path = ROOT / "scripts/tests/fixtures/dependency-age-curve25519-resolution-history.json"
        history = json.loads(history_path.read_text())
        original = set(AGE._records(AGE.policy_records(original_policy())))
        original.difference_update(AGE._records(history["original_registry_removed"]))
        original.update(AGE._records(history["original_registry_added"]))
        removed = {
            "name": "serde_json", "version": "1.0.154", "source": AGE.REGISTRY,
            "checksum": "e7e9cc8b1b85264074fbcc02a88680c4096b1e47df8f739dceb03bf482f04bd6",
        }
        added = dict(removed, version="1.0.157",
                     checksum="debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc")
        original.remove(AGE._identity(removed))
        original.add(AGE._identity(added))
        registry = AGE._ordered(original)
        receipt = json.loads((ROOT / "policy/dependency-age-serde-json-exception.json").read_text())
        record = changed_policy()["cooldown_admission"]["resolution"]
        proposal = "2c4acdd4a6a956aa9e8ae6452b2ca4cf61afda0cf32ad3ee92c0cab553f4cdb7"
        manifest = "crates/nevrotick-ui/Cargo.toml"
        index_record = {
            "name": "serde_json", "vers": "1.0.157", "cksum": added["checksum"], "pubtime": "2026-12-07T03:08:15Z",
            "yanked": False,
        }
        record.update({
            "baseline_admission_sha256": "f56f1966d7428409d11ca691e91e5b4ac15ccd3ed45656b00f132f9be3a16857",
            "baseline_lockfile_sha256": "62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085",
            "baseline_registry_sha256": "dd7b718f15f4c573a99c22c77778e3f064c5a10e1e422210f48170e473c8d060",
            "retained_exception_decisions": [
                "OD-04-CURVE25519-DALEK-20261202", "OD-04-PIN-PROJECT-LITE-20261202", "OD-04-URL-20261124",
            ],
            "candidate_lockfile_sha256": proposal,
            "generated_lockfile_sha256": proposal,
            "proposed_lockfile_sha256": proposal,
            "candidate_registry_sha256": "3f4e119f0c073c2023f190a4ab779a08acbf438592269bce454b0d565cba9a9d",
            "manifests_sha256": {manifest: "7c2fa1f87b28f13546e819125077906600c7aec19d0c44ce130674a0fa679c2b"},
            "started_utc": "2026-12-07T12:00:00Z", "finished_utc": "2026-12-07T12:00:03Z",
            "cutoff_utc": "2026-11-23T12:00:00Z",
            "package": "serde_json@1.0.154", "version": "1.0.157",
            "command": ["/toolchain/bin/cargo", "update", "--package", "serde_json@1.0.154", "--precise", "1.0.157"],
            "added": [added], "removed": [removed], "exception": receipt,
            "publication": [{
                "package": added, "published_utc": "2026-12-07T03:08:15Z",
                "source_url": "https://index.crates.io/se/rd/serde_json",
                "index_record_sha256": AGE.canonical(index_record), "index_record": index_record,
            }],
        })
        AGE.validate_resolution(record, registry)
        for change in (
            {"proposed_lockfile_sha256": None},
            {"proposed_lockfile_sha256": "9" * 64},
            {"manifests_sha256": {manifest: "9" * 64}},
        ):
            with self.subTest(change=change), self.assertRaisesRegex(AGE.Incomplete, "requires the approved root baseline"):
                AGE.validate_resolution(dict(record, **change), registry)
        changed_lock = dict(record, candidate_lockfile_sha256="9" * 64, generated_lockfile_sha256="9" * 64)
        with self.assertRaisesRegex(AGE.Incomplete, "requires exact generated lock bytes"):
            AGE.validate_resolution(changed_lock, registry)
        with self.assertRaisesRegex(AGE.Incomplete, "insufficient publication age"):
            AGE.validate_resolution(dict(record, exception=None), registry)

    def test_one_concrete_exception_binds_entire_resulting_transitive_delta(self):
        value = changed_policy()
        record = value["cooldown_admission"]["resolution"]
        record["publication"][0]["published_utc"] = "2026-10-31T12:00:00Z"
        record["publication"][0]["index_record"]["pubtime"] = "2026-10-31T12:00:00Z"
        record["publication"][0]["index_record_sha256"] = AGE.canonical(record["publication"][0]["index_record"])
        exception = {"decision_id": "FIXTURE-OD04-ONE", "decision_ref": "fixture://explicit-only",
            "decision_sha256": "d" * 64, "requested_package": "ryu", "requested_version": "99.0.0",
            "reason": "Inert accepted decision control", "primary_fix_evidence": "https://fixture.invalid/fix",
            "targets": ["x86_64-unknown-linux-gnu"], "features": [],
            "delta_sha256": AGE.canonical({"added": record["added"], "removed": record["removed"]})}
        record["exception"] = exception
        original_approvals = dict(AGE.APPROVED_EXCEPTIONS)
        with patch.dict(AGE.APPROVED_EXCEPTIONS, {exception["decision_id"]: AGE.canonical(exception)}):
            AGE.validate_policy_admission(value)
            child = AGE.resolution_environment("/toolchain", "/work/cargo-home", "/work/tmp", exception)
            self.assertEqual(child["CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE"], "allow")
            self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", AGE.resolution_environment("/toolchain", "/work/next", "/work/tmp"))
            forged = copy.deepcopy(value)
            forged_added = forged["cooldown_admission"]["resolution"]["added"]
            forged_added[0] = dict(forged_added[0], checksum="e" * 64)
            with self.assertRaisesRegex(AGE.Incomplete, "invents a baseline/transitive delta"):
                AGE.validate_policy_admission(forged)
        wrong_delta = dict(exception, delta_sha256="0" * 64)
        self.assertNotEqual(wrong_delta["delta_sha256"], exception["delta_sha256"])
        record["exception"] = wrong_delta
        with patch.dict(AGE.APPROVED_EXCEPTIONS, {wrong_delta["decision_id"]: AGE.canonical(wrong_delta)}):
            with self.assertRaisesRegex(AGE.Incomplete, "Urgent approval does not bind the complete actual resolution delta"):
                AGE.validate_policy_admission(value)
        self.assertEqual(AGE.APPROVED_EXCEPTIONS, original_approvals)

    def test_second_update_uses_current_accepted_checkpoint_without_rechecking_old_exception(self):
        first = changed_policy()
        first_age = first["cooldown_admission"]
        first_record = first_age["resolution"]
        item = first_record["publication"][0]
        item["published_utc"] = item["index_record"]["pubtime"] = "2026-10-31T12:00:00Z"
        item["index_record_sha256"] = AGE.canonical(item["index_record"])
        exception = {"decision_id": "OD04-RETAINED-YOUNG-RYU", "decision_ref": "fixture://accepted-prior",
            "decision_sha256": "d" * 64, "requested_package": "ryu", "requested_version": "99.0.0",
            "reason": "Inert prior accepted young version", "primary_fix_evidence": "https://fixture.invalid/fix",
            "targets": ["x86_64-unknown-linux-gnu"], "features": [],
            "delta_sha256": AGE.canonical({"added": first_record["added"], "removed": first_record["removed"]})}
        first_record["exception"] = exception
        with patch.dict(AGE.APPROVED_EXCEPTIONS, {exception["decision_id"]: AGE.canonical(exception)}):
            AGE.validate_policy_admission(first)
        first_id = AGE.canonical(first_age)
        second = copy.deepcopy(first)
        package = next(item for item in second["packages"] if item["name"] == "itoa")
        old = {key: package[key] for key in ("name", "version", "checksum")}
        old["source"] = AGE.REGISTRY
        package["version"], package["checksum"] = "99.0.0", "b" * 64
        new = dict(old, version="99.0.0", checksum="b" * 64)
        record = second["cooldown_admission"]["resolution"]
        second["lockfile_sha256"] = "9" * 64
        record.update(baseline_admission_sha256=first_id, baseline_lockfile_sha256=first["lockfile_sha256"],
            baseline_registry_sha256=AGE.canonical(AGE.policy_records(first)), candidate_lockfile_sha256="9" * 64,
            generated_lockfile_sha256="9" * 64, candidate_registry_sha256=AGE.canonical(AGE.policy_records(second)),
            package="itoa", command=AGE.resolution_command("/toolchain/bin/cargo", "precise", "itoa", "99.0.0"),
            added=[new], removed=[old], retained_exception_decisions=["OD04-RETAINED-YOUNG-RYU"], exception=None)
        raw = {"name": "itoa", "vers": "99.0.0", "cksum": "b" * 64, "pubtime": "2026-10-29T12:00:00Z", "yanked": False}
        record["publication"] = [{"package": new, "published_utc": raw["pubtime"], "source_url": "https://index.crates.io/it/oa/itoa",
                                  "index_record": raw, "index_record_sha256": AGE.canonical(raw)}]
        second["cooldown_admission"].update(baseline_lockfile_sha256=record["baseline_lockfile_sha256"],
            baseline_registry_sha256=record["baseline_registry_sha256"])
        with self.assertRaisesRegex(AGE.Incomplete, "checkpoint"):
            AGE.validate_policy_admission(second)
        checkpoint = {"lockfile_sha256": first["lockfile_sha256"], "registry_sha256": AGE.canonical(AGE.policy_records(first)),
                      "exception_decisions": ["OD04-RETAINED-YOUNG-RYU"]}
        accepted = copy.deepcopy(AGE.APPROVED_BASELINES)
        with patch.dict(AGE.APPROVED_BASELINES, {first_id: checkpoint}):
            AGE.validate_policy_admission(second)
            record["retained_exception_decisions"] = []
            with self.assertRaisesRegex(AGE.Incomplete, "prior exception"):
                AGE.validate_policy_admission(second)
        self.assertEqual(AGE.APPROVED_BASELINES, accepted)

    def test_symlinked_output_ancestor_refuses_before_any_publication(self):
        snapshot = AGE._load("output_ancestor_control", ROOT / "scripts/advisory_snapshot.py")
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            (base / "alias").symlink_to(ROOT, target_is_directory=True)
            output = base / "alias" / ("must-not-publish-" + base.name)
            self.assertFalse(output.exists())
            with self.assertRaises((AGE.Incomplete, ValueError)):
                AGE._output_parent(output, snapshot)
            self.assertFalse(output.exists())

    def test_private_output_parent_identity_and_payloads_are_checked(self):
        snapshot = AGE._load("output_publication_control", ROOT / "scripts/advisory_snapshot.py")
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            output = base / "new"
            before = AGE._output_parent(output, snapshot)
            AGE._publish(output, {"Cargo.lock": b'inert', "cooldown-resolution.json": b'{}', "resolver-result.json": b'{}'}, snapshot, before)
            self.assertEqual((output / "cooldown-resolution.json").read_bytes(), b'{}')
            self.assertEqual((output / "cooldown-resolution.json").stat().st_mode & 0o777, 0o600)
            with self.assertRaises(AGE.Incomplete): AGE._output_parent(output, snapshot)

    def test_direct_publisher_cannot_escape_or_expand_its_bounded_inventory(self):
        snapshot = AGE._load("output_inventory_control", ROOT / "scripts/advisory_snapshot.py")
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / "new"
            before = AGE._output_parent(output, snapshot)
            for payloads in ({"../escaped": b'bad'}, {"Cargo.lock": b'incomplete'},
                             {"Cargo.lock": b'inert', "cooldown-resolution.json": b'x'*(AGE.MAX_RECORD_BYTES+1), "resolver-result.json": b'{}'}):
                with self.assertRaises(AGE.Incomplete): AGE._publish(output, payloads, snapshot, before)
                self.assertFalse(output.exists())
            self.assertFalse((output.parent / "escaped").exists())


class ResolutionProducerControls(unittest.TestCase):
    """Exercise real owned source/export plumbing with only Cargo/quota seams."""

    def exercise(self, fault: str | None = None, *, service_fixture: bool = False,
                 fixture_successor: bool = False) -> None:
        snapshot = AGE._load("producer_snapshot_control", ROOT / "scripts/advisory_snapshot.py")
        environment_owner: ModuleType = AGE._load("producer_environment_control", ROOT / "scripts/check-environment.py")
        original_load = AGE._load
        # Bind each fault to its receiving owner and required acquisition stage.
        # Setup failures (including a missing toolchain) must escape as errors.
        rejections: dict[str, tuple[type[Exception], str, int]] = {
            "young": (AGE.Incomplete, "New registry version has unverified or insufficient publication age", 1),
            "import-edge": (AGE.Incomplete, "Imported lock does not reproduce the complete accepted-baseline graph/edges", 1),
            "source-drift": (AGE.Incomplete, "Resolution input baseline/source changed during acquisition", 1),
            "context-drift": (environment_owner.Incomplete, "Unreviewed ancestor/home/legacy Cargo configuration", 1),
            "tool": (AGE.Incomplete, "Resolution executable digest differs from the admitted compiler cohort", 0),
            "config": (environment_owner.Incomplete, "Cargo configuration differs from the admitted CPU budget, 14-day cooldown and Windows flags", 0),
            "age-env": (environment_owner.Incomplete, "Unreviewed build overrides are set (names only): CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE", 0),
            "home-config": (environment_owner.Incomplete, "Unreviewed ancestor/home/legacy Cargo configuration", 0),
            "baseline-lock": (AGE.Incomplete, "Service fixture requires its exact retained nested baseline lock/manifest", 0),
            "nested-lock": (AGE.Incomplete, "Service fixture requires its exact retained nested baseline lock/manifest", 0),
            "scope-neighbor": (AGE.Incomplete, "Cooldown exception belongs to another resolution scope", 0),
            "root-receipt": (AGE.Incomplete, "Cooldown exception belongs to another resolution scope", 0),
            "root-lock": (AGE.Incomplete, "Resolution changed inputs outside its owned lockfile", 1),
            "missing-exception": (AGE.Incomplete, "Service fixture requires its exact retained nested baseline lock/manifest", 0),
            "fixture-successor-young": (AGE.Incomplete, "New registry version has unverified or insufficient publication age", 1),
            "fixture-successor-baseline-drift": (
                AGE.Incomplete, "Resolution producer/tool/accepted-policy inputs changed during acquisition", 1,
            ),
        }
        if fault is not None:
            self.assertIn(fault, rejections, "Every injected fault needs an explicit rejection oracle")
        tool = json.loads((ROOT / "policy/tool-manifest.json").read_text())["rust"]
        rustup_home: Path = Path(os.environ.get("RUSTUP_HOME", str(Path.home() / ".rustup")))
        toolchain: Path = rustup_home / "toolchains" / (tool["channel"] + "-" + tool["host"])
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            candidate, quota, output = base / "candidate", base / "quota", base / "result"
            candidate.mkdir(mode=0o700)
            quota.mkdir(mode=0o700)
            (candidate / ".cargo").mkdir()
            (candidate / "src").mkdir()
            config = (ROOT / ".cargo/config.toml").read_bytes()
            (candidate / ".cargo/config.toml").write_bytes(config)
            (candidate / "Cargo.toml").write_text('[package]\nname="local"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nselected-leaf="1"\n')
            (candidate / "src/lib.rs").write_text("pub fn inert() {}\n")
            lock: bytes = (
                'version=4\n[[package]]\nname="local"\nversion="0.0.0"\ndependencies=["selected-leaf"]\n'
                '[[package]]\nname="selected-leaf"\nversion="1.0.0"\nsource="' + AGE.REGISTRY
                + '"\nchecksum="' + 'c' * 64 + '"\n'
            ).encode()
            fixture_baseline: bytes = b""
            root_lock: bytes = b""
            baseline_path: Path = base / "baseline.lock"
            if service_fixture:
                manifest_names: set[str] = set(policy()["cooldown_admission"]["resolution"]["manifests_sha256"])
                manifest_names.add(AGE.SERVICE_FIXTURE_MANIFEST)
                manifest_name: str
                for manifest_name in sorted(manifest_names):
                    destination: Path = candidate / manifest_name
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    destination.write_bytes((ROOT / manifest_name).read_bytes())
                if not fixture_successor:
                    # Restore the historical trailing blank line in the resolver input.
                    historical_manifest: bytes = (
                        ROOT / "scripts/tests/fixtures/service-fixture-ppl-baseline.toml"
                    ).read_bytes() + b"\n"
                    self.assertEqual(sha(historical_manifest),
                                     "0f11dd49ef3049dc14438d7915938bb5888e4718cd3fc5e8b2c5e727b1c692d7")
                    (candidate / AGE.SERVICE_FIXTURE_MANIFEST).write_bytes(historical_manifest)
                fixture_baseline = (ROOT / "scripts/tests/fixtures/service-fixture-ppl-baseline.lock").read_bytes()
                self.assertEqual(sha(fixture_baseline), "7946166bf913eabec7b2534d82253a919154c895af9e01e32d8b78a2f70d92fd")
                baseline_path.write_bytes(fixture_baseline + (b"#wrong baseline\n" if fault == "baseline-lock" else b""))
                (candidate / AGE.SERVICE_FIXTURE_LOCK).write_bytes(
                    fixture_baseline + (b"#wrong nested lock\n" if fault == "nested-lock" else b""))
                root_lock = (ROOT / "Cargo.lock").read_bytes()
                (candidate / "Cargo.lock").write_bytes(root_lock)
                old_block: bytes = (b'name = "pin-project-lite"\nversion = "0.2.17"\n'
                    b'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
                    b'checksum = "a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd"')
                new_block: bytes = old_block.replace(b'0.2.17', b'0.2.19').replace(
                    b'a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd',
                    b'f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe')
                self.assertEqual(fixture_baseline.count(old_block), 1)
                lock = fixture_baseline.replace(old_block, new_block, 1)
                self.assertEqual(sha(lock), "df0208f2f64fa7c8fb47ed25982fabd144da6a7f08092f75914bdcbf9f323bcb")
                if fixture_successor:
                    fixture_baseline = (ROOT / AGE.SERVICE_FIXTURE_LOCK).read_bytes()
                    self.assertEqual(sha(fixture_baseline), AGE.SERVICE_FIXTURE_CURRENT_LOCK)
                    baseline_path.write_bytes(fixture_baseline)
                    (candidate / AGE.SERVICE_FIXTURE_LOCK).write_bytes(fixture_baseline)
                    fixture_manifest: Path = candidate / AGE.SERVICE_FIXTURE_MANIFEST
                    fixture_manifest.write_bytes(fixture_manifest.read_bytes().replace(
                        b'serde_json = { version = "=1.0.157"', b'serde_json = { version = "=1.0.158"', 1,
                    ))
                    old_serde: bytes = (
                        b'name = "serde_json"\nversion = "1.0.157"\n'
                        b'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
                        b'checksum = "debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc"'
                    )
                    new_serde: bytes = old_serde.replace(b'1.0.157', b'1.0.158').replace(
                        b'debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc', b'a' * 64,
                    )
                    self.assertEqual(fixture_baseline.count(old_serde), 1)
                    lock = fixture_baseline.replace(old_serde, new_serde, 1)
            proposal = base / "proposal.lock"
            if fault == "import-edge": proposal.write_bytes(lock.replace(b'dependencies=["selected-leaf"]', b'dependencies=["other"]'))
            if fault == "config": (candidate / ".cargo/config.toml").write_bytes(config.replace(b'14 days', b'0 days'))
            if fault == "tool":
                toolchain = base / "unadmitted-toolchain"
                (toolchain / "bin").mkdir(parents=True)
                (toolchain / "bin/cargo").write_text("unadmitted bytes")
            parent_environment: dict[str, str] = {"HOME": str(base)}
            if fault == "age-env": parent_environment["CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE"] = "0 days"
            if fault == "home-config":
                home = base / "inherited-home"
                (home / ".cargo").mkdir(parents=True)
                (home / ".cargo/config.toml").write_text('[registry]\nglobal-min-publish-age="0 days"\n')
                parent_environment["HOME"] = str(home)
            args = SimpleNamespace(candidate_root=candidate, baseline_lock=None, proposed_lock=proposal if fault == "import-edge" else None,
                quota_root=quota, output_dir=output, toolchain_dir=toolchain, operation="initial", scope="standalone",
                package=None, version=None, exception=None)
            if service_fixture:
                proposal.write_bytes(lock)
                args.baseline_lock = baseline_path
                args.proposed_lock = proposal
                args.operation = "precise"
                args.scope = "standalone" if fault == "scope-neighbor" else "service-fixture"
                args.package = "pin-project-lite@0.2.17"
                args.version = "0.2.19"
                args.exception = ROOT / ("policy/dependency-age-pin-project-lite-exception.json" if fault == "root-receipt"
                    else "policy/dependency-age-service-fixture-pin-project-lite-exception.json")
                if fault == "missing-exception": args.exception = None
                if fixture_successor:
                    args.package = "serde_json@1.0.157"
                    args.version = "1.0.158"
                    args.exception = None
            entered: list[list[str]] = []
            def cargo_metadata(argv: list[str], *, cwd: Path, environment: dict[str, str]) -> dict[str, object]:
                entered.append(argv)
                self.assertEqual(argv[-2:], ["--manifest-path", "/work/project/tools/windows-service-fixture/Cargo.toml"]
                                 if service_fixture else ["/toolchain/bin/cargo", "generate-lockfile"])
                self.assertIn("--unshare-all", argv)
                self.assertIn("--cap-drop", argv)
                self.assertIn("--clearenv", argv)
                work = Path(argv[argv.index("--bind") + 1])
                project = work / "project"
                self.assertEqual((project / "Cargo.toml").read_bytes(), (candidate / "Cargo.toml").read_bytes())
                if service_fixture:
                    self.assertEqual((project / "Cargo.lock").read_bytes(), root_lock)
                    self.assertEqual((project / AGE.SERVICE_FIXTURE_LOCK).read_bytes(), fixture_baseline)
                    context_owner: ModuleType = original_load("fixture_context_control", ROOT / "scripts/check-environment.py")
                    self.assertEqual(context_owner.require_cargo_context(candidate),
                                     {"cwd": str(candidate), "config_sha256": sha(config)})
                if fixture_successor:
                    self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", argv)
                    self.assertEqual(argv[-7:-2], [
                        "update", "--package", "serde_json@1.0.157", "--precise", "1.0.158",
                    ])
                (project / (AGE.SERVICE_FIXTURE_LOCK if service_fixture else "Cargo.lock")).write_bytes(lock)
                if fault == "root-lock":
                    (project / "Cargo.lock").write_bytes(root_lock + b"#forbidden root change\n")
                raw: dict[str, Any] = {
                    "name": "selected-leaf", "vers": "1.0.0", "cksum": "c" * 64, "deps": [],
                    "pubtime": "2020-01-01T00:00:00Z" if fault != "young" else "2099-01-01T00:00:00Z",
                }
                if service_fixture:
                    raw = {"name": "pin-project-lite", "vers": "0.2.19",
                           "cksum": "f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe",
                           "deps": [], "pubtime": "2099-01-01T00:00:00Z"}
                cache: Path = work / (
                    "cargo-home/registry/index/inert/.cache/pi/n-/pin-project-lite" if service_fixture
                    else "cargo-home/registry/index/inert/.cache/se/le/selected-leaf"
                )
                if fixture_successor:
                    raw = {"name": "serde_json", "vers": "1.0.158",
                           "cksum": "a" * 64, "deps": [], "pubtime": "2099-01-01T00:00:00Z"
                           if fault == "fixture-successor-young" else "2020-01-01T00:00:00Z"}
                    cache = work / "cargo-home/registry/index/inert/.cache/se/rd/serde_json"
                cache.parent.mkdir(parents=True)
                cache.write_bytes(b'\x03\x02\0etag:inert\0' + raw['vers'].encode() + b'\0' + json.dumps(raw).encode() + b'\0')
                if fault == "source-drift": (candidate / "src/lib.rs").write_text("changed source")
                if fault == "context-drift":
                    home = base / "changed-cargo-home"
                    home.mkdir()
                    (home / "config.toml").write_text('[registry]\nglobal-min-publish-age="0 days"\n')
                    os.environ["CARGO_HOME"] = str(home)
                return {"command": argv, "exit_code": 0, "failure": None, "output": "Controlled metadata-only resolution"}
            def loader(name: str, path: Path) -> ModuleType:
                if name == "cooldown_snapshot":
                    return snapshot
                if name == "cooldown_environment":
                    return environment_owner
                return original_load(name, path)
            original_read_input: Callable[[Path, int], bytes] = AGE.read_input
            accepted_fixture_reads: int = 0

            def read_input(path: Path, maximum: int) -> bytes:
                nonlocal accepted_fixture_reads
                data: bytes = original_read_input(path, maximum)
                if fault == "fixture-successor-baseline-drift" and path == ROOT / AGE.SERVICE_FIXTURE_LOCK:
                    accepted_fixture_reads += 1
                    if accepted_fixture_reads > 1:
                        return data + b"# changed accepted fixture lock\n"
                return data

            with patch.dict(os.environ, parent_environment, clear=True), patch.object(AGE, "_load", side_effect=loader), \
                    patch.object(AGE, "read_input", side_effect=read_input), \
                    patch.object(snapshot, "quota_root", return_value={"bytes": 536870912, "inodes": 16384, "device": quota.stat().st_dev}), \
                    patch.object(snapshot, "run", side_effect=cargo_metadata):
                if fault is not None:
                    expected_exception: type[Exception]
                    expected_cause: str
                    expected_child_calls: int
                    expected_exception, expected_cause, expected_child_calls = rejections[fault]
                    with self.assertRaises(expected_exception) as rejection:
                        AGE.resolve(args)
                    self.assertIs(type(rejection.exception), expected_exception)
                    self.assertIn(expected_cause, str(rejection.exception))
                    self.assertEqual(len(entered), expected_child_calls,
                                     "Rejection must reach its intended metadata acquisition stage")
                    self.assertFalse(output.exists(), "Refused graph must not publish a lock/age receipt")
                    if fault == "fixture-successor-baseline-drift":
                        self.assertEqual(accepted_fixture_reads, 2)
                else:
                    result: dict[str, Any] = AGE.resolve(args)
                    retained: dict[str, object] = json.loads((output / "cooldown-resolution.json").read_text())
                    self.assertEqual(retained, result)
                    self.assertEqual((output / "Cargo.lock").read_bytes(), lock)
                    self.assertEqual(result["publication"][0]["index_record"]["pubtime"],
                                     "2099-01-01T00:00:00Z" if service_fixture and not fixture_successor
                                     else "2020-01-01T00:00:00Z")
                    self.assertEqual(result["publication"][0]["index_record_sha256"], AGE.canonical(result["publication"][0]["index_record"]))
                    self.assertEqual(result["cargo_sha256"], tool["linux_binary_sha256"]["cargo"])
                    self.assertEqual(result["generated_lockfile_sha256"], result["candidate_lockfile_sha256"])
                    self.assertEqual(result["scope"], "service-fixture" if service_fixture else "standalone")
                    forged: dict[str, Any]
                    if fixture_successor:
                        self.assertEqual((candidate / "Cargo.lock").read_bytes(), root_lock)
                        self.assertEqual((candidate / AGE.SERVICE_FIXTURE_LOCK).read_bytes(), fixture_baseline)
                        self.assertEqual(result["baseline_admission_sha256"],
                                         AGE.SERVICE_FIXTURE_CURRENT_RESOLUTION)
                        self.assertEqual(result["retained_exception_decisions"],
                                         ["OD-04-PIN-PROJECT-LITE-FIXTURE-20261202",
                                          "OD-04-SERDE-JSON-FIXTURE-20261208"])
                        self.assertIsNone(result["exception"])
                        key: str
                        replacement: str | list[str]
                        for key, replacement in (
                            ("baseline_admission_sha256", "0" * 64),
                            ("retained_exception_decisions", []),
                            ("retained_exception_decisions", ["OD-04-SERDE-JSON-20261207"]),
                            ("baseline_registry_sha256", "0" * 64),
                        ):
                            forged = {**result, key: replacement}
                            with self.subTest(key=key), self.assertRaises(AGE.Incomplete):
                                AGE.validate_resolution(
                                    forged, AGE.registry_records(lock), scope="service-fixture",
                                    baseline_lock=sha(fixture_baseline),
                                    baseline_registry=AGE.canonical(AGE.registry_records(fixture_baseline)),
                                )
                    elif service_fixture:
                        self.assertEqual((candidate / "Cargo.lock").read_bytes(), root_lock)
                        self.assertEqual((candidate / AGE.SERVICE_FIXTURE_LOCK).read_bytes(), fixture_baseline)
                        self.assertIsNone(result["baseline_admission_sha256"])
                        self.assertEqual(result["retained_exception_decisions"], [])
                        change: str
                        for change in ("scope", "command", "lock", "manifest", "exception"):
                            forged = copy.deepcopy(result)
                            if change == "scope": forged["scope"] = "product"
                            if change == "command": forged["command"][-1] = "/work/project/Cargo.toml"
                            if change == "lock": forged["baseline_lockfile_sha256"] = sha(root_lock)
                            if change == "manifest": del forged["manifests_sha256"][AGE.SERVICE_FIXTURE_MANIFEST]
                            if change == "exception": forged["exception"] = None
                            with self.subTest(change=change), self.assertRaises(AGE.Incomplete):
                                AGE.validate_resolution(forged, AGE.registry_records(lock), scope="service-fixture",
                                    baseline_lock=AGE.SERVICE_FIXTURE_BASELINE_LOCK,
                                    baseline_registry=AGE.SERVICE_FIXTURE_BASELINE_REGISTRY)
                    self.assertEqual((candidate / ".cargo/config.toml").read_bytes(), config)
                    self.assertEqual((candidate / "src/lib.rs").read_text(), "pub fn inert() {}\n")
                    self.assertEqual(len(entered), 1)
            self.assertEqual(list(quota.iterdir()), [], "Owned resolution scratch must be removed on every exit")

    def test_historical_fixture_serde_json_producer_admits_only_the_exact_manifest(self) -> None:
        historical: dict[str, Any]
        successor: bytes
        predecessor: bytes
        historical, successor, predecessor = _historical_fixture_serde_json_replay(self)
        fixtures: Path = ROOT / "scripts/tests/fixtures/rust-1.100"
        old_tools: bytes = (fixtures / "tool-manifest.json.txt").read_bytes()
        self.assertEqual(sha(old_tools), "ea2e0c8661c988481270f0fcd04b5e618b5630f340b2346ba3c15c24a1544d6f")
        self.assertEqual(historical["cargo_sha256"], json.loads(old_tools)["rust"]["linux_binary_sha256"]["cargo"])
        snapshot: ModuleType = AGE._load("historical_serde_snapshot", ROOT / "scripts/advisory_snapshot.py")
        environment: ModuleType = AGE._load("historical_serde_environment", ROOT / "scripts/check-environment.py")
        original_load: Callable[[str, Path], ModuleType] = AGE._load
        tool: dict[str, Any] = json.loads((ROOT / "policy/tool-manifest.json").read_bytes())["rust"]
        rustup: Path = Path(os.environ.get("RUSTUP_HOME", str(Path.home() / ".rustup")))
        toolchain: Path = rustup / "toolchains" / (tool["channel"] + "-" + tool["host"])
        previous: bytes = (ROOT / AGE.SERVICE_FIXTURE_MANIFEST).read_bytes()
        line: bytes
        for line in (
            b'time-core = { version = "=0.0.0", path = "../../crates/time-core", default-features = false }\n',
            b'time-domain = { version = "=0.0.0", path = "../../crates/time-domain", default-features = false }\n',
        ):
            self.assertEqual(previous.count(line), 1)
            previous = previous.replace(line, b"", 1)
        self.assertEqual(sha(previous), AGE.SERVICE_FIXTURE_ENGINE_MANIFEST)
        approved: bytes = previous.replace(
            b'serde = { version = "=1.0.228"', b'serde = { version = "=1.0.229"', 1,
        )
        accepted: bytes = approved.replace(
            b'serde_json = { version = "=1.0.157"', b'serde_json = { version = "=1.0.154"', 1,
        )
        self.assertEqual(sha(approved), historical["manifests_sha256"][AGE.SERVICE_FIXTURE_MANIFEST])
        self.assertEqual(sha(accepted), "dfefc98e518812300628a660a4ce2428248804460126f979107ba300a04b9873")
        config: bytes = (ROOT / ".cargo/config.toml").read_bytes()
        root_lock: bytes = (ROOT / "Cargo.lock").read_bytes()
        disagreement: bytes = b"\n# Different manifest bytes\n"

        def loader(name: str, path: Path) -> ModuleType:
            if name == "cooldown_snapshot":
                return snapshot
            if name == "cooldown_environment":
                return environment
            return original_load(name, path)

        cases: tuple[tuple[str, str | None, int], ...] = (
            ("approved", None, 1),
            ("proposal-before", "requires the approved nested baseline, proposed lock and manifest", 0),
            ("accepted-before", "Service fixture resolution requires its exact accepted baseline manifest", 0),
            ("child-copy", "Resolution changed inputs outside its owned lockfile", 1),
            ("accepted-during", "Resolution producer/tool/accepted-policy inputs changed during acquisition", 1),
        )
        for case, expected_error, calls in cases:
            with self.subTest(case=case), tempfile.TemporaryDirectory() as temporary:
                base: Path = Path(temporary)
                owner: Path = base / "owner"
                candidate: Path = base / "candidate"
                quota: Path = base / "quota"
                output: Path = base / "result"
                quota.mkdir(mode=0o700)
                candidate.mkdir(mode=0o700)
                owner_files: tuple[str, ...] = (
                    "policy/tool-manifest.json", "scripts/dependency_cooldown.py", "scripts/check-environment.py",
                    "scripts/advisory_snapshot.py", "tools/crypto-aes-siv-witness/fuzz/input_custody.py",
                    "policy/dependency-age-service-fixture-serde-json-exception.json",
                )
                for name in owner_files:
                    destination: Path = owner / name
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    destination.write_bytes((ROOT / name).read_bytes())
                owner_manifest: Path = owner / AGE.SERVICE_FIXTURE_MANIFEST
                owner_manifest.parent.mkdir(parents=True)
                owner_manifest.write_bytes(accepted + disagreement if case == "accepted-before" else accepted)
                baseline: Path = owner / AGE.SERVICE_FIXTURE_LOCK
                baseline.write_bytes(predecessor)
                for name, pin in historical["manifests_sha256"].items():
                    manifest: bytes = (ROOT / name).read_bytes()
                    if name == "Cargo.toml":
                        manifest = (fixtures / "Cargo.toml.txt").read_bytes()
                    elif name == AGE.SERVICE_FIXTURE_MANIFEST:
                        manifest = approved
                    elif name == "crates/nevrotick-engine/Cargo.toml":
                        manifest = (Path(__file__).with_name("fixtures") / "service-fixture-serde-json-engine-manifest.toml").read_bytes()
                    elif name == "crates/nevrotick-ui/Cargo.toml":
                        manifest = manifest.replace(
                            b'serde = { version = "=1.0.228"', b'serde = { version = "=1.0.229"', 1,
                        )
                    self.assertEqual(sha(manifest), pin, name)
                    destination = candidate / name
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    if name == AGE.SERVICE_FIXTURE_MANIFEST and case == "proposal-before":
                        manifest += disagreement
                    destination.write_bytes(manifest)
                (candidate / ".cargo").mkdir()
                (candidate / ".cargo/config.toml").write_bytes(config)
                (candidate / "Cargo.lock").write_bytes(root_lock)
                (candidate / AGE.SERVICE_FIXTURE_LOCK).write_bytes(predecessor)
                proposal: Path = base / "proposal.lock"
                proposal.write_bytes(successor)
                args = SimpleNamespace(candidate_root=candidate, baseline_lock=baseline, proposed_lock=proposal,
                    quota_root=quota, output_dir=output, toolchain_dir=toolchain, operation="precise",
                    scope="service-fixture", package="serde_json@1.0.154", version="1.0.157",
                    exception=owner / "policy/dependency-age-service-fixture-serde-json-exception.json")

                def acquire(argv: list[str], *, cwd: Path, environment: dict[str, str]) -> dict[str, object]:
                    self.assertEqual(cwd, owner)
                    self.assertEqual(environment, {"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8"})
                    self.assertEqual(argv[-len(historical["command"]):], historical["command"])
                    override: int = argv.index("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE")
                    self.assertEqual(argv[override - 1:override + 2],
                                     ["--setenv", "CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", "allow"])
                    work: Path = Path(argv[argv.index("--bind") + 1])
                    project: Path = work / "project"
                    selected_manifest: Path = project / AGE.SERVICE_FIXTURE_MANIFEST
                    self.assertEqual(selected_manifest.read_bytes(), approved)
                    self.assertEqual((project / AGE.SERVICE_FIXTURE_LOCK).read_bytes(), predecessor)
                    self.assertEqual((project / "Cargo.lock").read_bytes(), root_lock)
                    (project / AGE.SERVICE_FIXTURE_LOCK).write_bytes(successor)
                    index: Path = work / "cargo-home/registry/index/inert/.cache/se/rd/serde_json"
                    index.parent.mkdir(parents=True)
                    index_record: dict[str, Any] = historical["publication"][0]["index_record"]
                    index.write_bytes(b"\x03\x02\0etag:inert\0" + index_record["vers"].encode()
                                      + b"\0" + json.dumps(index_record).encode() + b"\0")
                    if case == "child-copy":
                        selected_manifest.write_bytes(approved + disagreement)
                    if case == "accepted-during":
                        owner_manifest.write_bytes(accepted + disagreement)
                    return {"command": argv, "exit_code": 0, "failure": None, "output": "Controlled historical acquisition"}

                with patch.dict(os.environ, {"HOME": str(base)}, clear=True), \
                        patch.object(AGE, "ROOT", owner), patch.object(AGE, "_load", side_effect=loader), \
                        patch.object(snapshot, "quota_root", return_value={"bytes": 536870912, "inodes": 16384,
                                                                          "device": quota.stat().st_dev}), \
                        patch.object(snapshot, "run", side_effect=acquire) as run:
                    if expected_error is not None:
                        with self.assertRaisesRegex(AGE.Incomplete, expected_error):
                            AGE.resolve(args)
                        self.assertFalse(output.exists(), "A manifest disagreement must prevent publication")
                    else:
                        result: dict[str, Any] = AGE.resolve(args)
                        self.assertEqual((output / "Cargo.lock").read_bytes(), successor)
                        self.assertEqual(json.loads((output / "cooldown-resolution.json").read_bytes()), result)
                        raw_result: dict[str, Any] = json.loads((output / "resolver-result.json").read_bytes())
                        self.assertEqual(raw_result["command"], run.call_args.args[0])
                        self.assertEqual(raw_result["exit_code"], 0)
                        # The simulated child runs through today's admitted tool gate. Its recorded
                        # predecessor uses the separately checked original Cargo identity above.
                        self.assertEqual(result["cargo_sha256"], tool["linux_binary_sha256"]["cargo"])
                        self.assertEqual(result["cargo_sha256"], AGE.digest_input(toolchain / "bin/cargo", AGE.MAX_TOOL_BYTES))
                        for field in ("baseline_lockfile_sha256", "baseline_registry_sha256", "baseline_admission_sha256",
                                      "candidate_lockfile_sha256", "candidate_graph_sha256", "candidate_registry_sha256",
                                      "generated_lockfile_sha256", "proposed_lockfile_sha256", "manifests_sha256",
                                      "configuration_sha256", "retained_exception_decisions", "command",
                                      "added", "removed", "publication", "exception"):
                            self.assertEqual(result[field], historical[field], field)
                    self.assertEqual(run.call_count, calls)
                self.assertEqual((candidate / "Cargo.lock").read_bytes(), root_lock)
                self.assertEqual((candidate / AGE.SERVICE_FIXTURE_LOCK).read_bytes(), predecessor)
                self.assertEqual(list(quota.iterdir()), [], "Owned resolution scratch must be removed")

    def test_unrelated_setup_oserror_escapes_the_negative_helper(self) -> None:
        with patch.object(AGE, "resolve", side_effect=OSError("controlled resolver setup failure")):
            with self.assertRaisesRegex(OSError, "controlled resolver setup failure"):
                self.exercise("source-drift")

    def test_service_fixture_selects_nested_adapter_and_preserves_root_context(self) -> None:
        self.exercise(service_fixture=True)

    def test_service_fixture_successor_carries_the_retained_decision_without_override(self) -> None:
        self.exercise(service_fixture=True, fixture_successor=True)

    def test_service_fixture_successor_refuses_young_metadata_after_resolution(self) -> None:
        self.exercise("fixture-successor-young", service_fixture=True, fixture_successor=True)

    def test_service_fixture_successor_refuses_accepted_lock_drift_before_publication(self) -> None:
        self.exercise("fixture-successor-baseline-drift", service_fixture=True, fixture_successor=True)

    def test_service_fixture_refuses_changed_baselines_scopes_and_root_writes(self) -> None:
        fault: str
        for fault in ("baseline-lock", "nested-lock", "scope-neighbor", "root-receipt", "root-lock", "source-drift", "missing-exception"):
            with self.subTest(fault=fault):
                self.exercise(fault, service_fixture=True)

    def test_service_fixture_exception_is_exclusive_and_ordinary_children_keep_deny(self) -> None:
        receipt: dict = json.loads((ROOT / "policy/dependency-age-service-fixture-pin-project-lite-exception.json").read_text())
        self.assertEqual(AGE.canonical(receipt), "e7ecb7d31ac4d714c0c525bd85879b8ad77bcd18679dde3dba29a55df07fffb4")
        AGE.validate_exception(receipt, scope="service-fixture")
        scope: str
        for scope in ("product", "standalone"):
            with self.subTest(scope=scope), self.assertRaisesRegex(AGE.Incomplete, "another resolution scope"):
                AGE.resolution_environment("/toolchain", "/work/home", "/work/tmp", receipt, scope=scope)
        child: dict[str, str] = AGE.resolution_environment("/toolchain", "/work/home", "/work/tmp", receipt, scope="service-fixture")
        self.assertEqual(child["CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE"], "allow")
        ordinary: dict[str, str] = AGE.resolution_environment("/toolchain", "/work/ordinary", "/work/tmp", scope="service-fixture")
        self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", ordinary)
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "precise", "pin-project-lite@0.2.17", "0.2.19"),
                         ["/toolchain/bin/cargo", "update", "--package", "pin-project-lite@0.2.17", "--precise", "0.2.19"])
        with self.assertRaises(AGE.Incomplete):
            AGE.resolution_command("/toolchain/bin/cargo", "precise", "pin-project-lite@0.2.17", "0.2.19", scope="arbitrary-path")

    def test_healthy_producer_exports_exact_lock_raw_rows_and_receipt_without_touching_source(self):
        self.exercise()

    def test_young_metadata_is_refused_before_publication(self):
        self.exercise("young")

    def test_imported_edge_only_change_is_refused_before_publication(self):
        self.exercise("import-edge")

    def test_changed_source_context_is_refused_before_publication(self):
        self.exercise("source-drift")

    def test_wrong_tool_and_weakened_config_fail_before_child_execution(self):
        for fault in ("tool", "config", "age-env", "home-config"):
            with self.subTest(fault=fault): self.exercise(fault)

    def test_changed_parent_cargo_context_refuses_publication(self):
        self.exercise("context-drift")


def cng_local_core_fixture(test: unittest.TestCase) -> bytes:
    """Reconstruct the local Core-edge predecessor from its frozen fixture."""
    old: bytes = (Path(__file__).with_name("fixtures") / "cng-lifecycle-pre-core.lock").read_bytes()
    test.assertEqual(sha(old), AGE.CNG_BASELINE_INPUTS["Cargo.lock"])
    blocks: list[bytes] = old.split(b"[[package]]")
    engine: int = next(i for i, row in enumerate(blocks) if b'\nname = "nevrotick-engine"\nversion = "0.0.0"\n' in row)
    test.assertEqual(blocks[engine].count(b' "time-domain",\n'), 1)
    blocks[engine] = blocks[engine].replace(b' "time-domain",\n', b' "time-core",\n "time-domain",\n')
    domain: int = next(i for i, row in enumerate(blocks) if b'\nname = "time-domain"\nversion = "0.0.0"\n' in row)
    blocks.insert(domain, b'\nname = "time-core"\nversion = "0.0.0"\ndependencies = [\n "garde",\n "time-domain",\n]\n\n')
    result: bytes = b"[[package]]".join(blocks)
    test.assertEqual(AGE.registry_records(result), AGE.registry_records(old))
    test.assertEqual(len(AGE.lock_document(old)["package"]), 122)
    test.assertEqual(len(AGE.lock_document(result)["package"]), 123)
    return result

class CngLifecycleResolutionControls(unittest.TestCase):
    """Exercise the exact nested local-only transition without registry traffic."""

    def proposal(self) -> bytes:
        """Return the exact historical local-only successor."""
        return cng_local_core_fixture(self)

    def test_cng_selector_is_fixed_workspace_only(self) -> None:
        """Keep root and service scopes distinct and refuse other operations before acquisition."""
        self.assertEqual(AGE.resolution_lockfile("cng-lifecycle"), "tools/crypto-cng-lifecycle/Cargo.lock")
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "workspace", scope="cng-lifecycle"),
                         ["/toolchain/bin/cargo", "update", "--workspace", "--manifest-path",
                          "/work/project/tools/crypto-cng-lifecycle/Cargo.toml"])
        self.assertEqual(AGE.resolution_lockfile("product"), "Cargo.lock")
        self.assertEqual(AGE.resolution_lockfile("service-fixture"), "tools/windows-service-fixture/Cargo.lock")
        for operation, package, version in (("precise", "pin-project-lite", "0.2.19"),
                                             ("initial", None, None), ("workspace", "foreign", None)):
            with self.subTest(operation=operation, package=package):
                with self.assertRaisesRegex(AGE.Incomplete, "fixed ordinary workspace operation"):
                    AGE.resolve(SimpleNamespace(scope="cng-lifecycle", operation=operation,
                                                package=package, version=version, exception=None))
        with self.assertRaisesRegex(AGE.Incomplete, "cannot use a registry exception"):
            AGE.resolve(SimpleNamespace(scope="cng-lifecycle", operation="workspace", package=None,
                                        version=None, exception=Path("foreign-exception.json")))

    def test_cng_proposal_rejects_changed_local_or_registry_graph(self) -> None:
        healthy: bytes = self.proposal()
        AGE.require_cng_local_lock(healthy)
        for faulty in (None, healthy + b"\n", healthy.replace(b' "time-core",\n', b'', 1),
                       healthy.replace(b'"pin-project-lite"', b'"pin-project-wrong"', 1)):
            with self.subTest(faulty=faulty is None), self.assertRaisesRegex(AGE.Incomplete, "local-only proposal"):
                AGE.require_cng_local_lock(faulty)

    def test_cng_receipt_binds_real_lock_config_and_zero_registry_delta(self) -> None:
        """Validate a modeled receipt independently of success text or its supplied pins."""
        record: dict[str, Any]
        record, _ = _field_offset_history(self)
        # The CNG resolver's historical context predates the independent fixture Core edge.
        record["manifests_sha256"][AGE.SERVICE_FIXTURE_MANIFEST] = AGE.SERVICE_FIXTURE_ENGINE_MANIFEST
        self.assertEqual(AGE.canonical(record["manifests_sha256"]), AGE.CNG_ROOT_MANIFESTS)
        proposal: bytes = self.proposal()
        config: bytes = (ROOT / ".cargo/config.toml").read_bytes()
        registry: list = AGE.registry_records(proposal)
        record.update(scope="cng-lifecycle", operation="workspace", package=None, version=None,
                      command=AGE.resolution_command("/toolchain/bin/cargo", "workspace", scope="cng-lifecycle"),
                      baseline_admission_sha256=None, retained_exception_decisions=[], exception=None,
                      baseline_lockfile_sha256=AGE.CNG_BASELINE_INPUTS["Cargo.lock"],
                      baseline_registry_sha256=AGE.CNG_BASELINE_REGISTRY, candidate_registry_sha256=AGE.CNG_BASELINE_REGISTRY,
                      candidate_lockfile_sha256=sha(proposal), proposed_lockfile_sha256=sha(proposal),
                      generated_lockfile_sha256=sha(proposal), candidate_graph_sha256=AGE.CNG_PROPOSED_GRAPH,
                      configuration_sha256=sha(config), added=[], removed=[], publication=[])
        AGE.validate_resolution(record, registry, scope="cng-lifecycle", candidate_lock_bytes=proposal,
                                candidate_configuration_bytes=config)
        for field, value in (("candidate_graph_sha256", "0" * 64), ("exception", {"forged": True}),
                             ("baseline_lockfile_sha256", "0" * 64), ("manifests_sha256", {}),
                             ("operation", "precise"), ("added", [registry[0]])):
            with self.subTest(field=field), self.assertRaises(AGE.Incomplete):
                faulty: dict = {**record, field: value}
                AGE.validate_resolution(faulty, registry, scope="cng-lifecycle", candidate_lock_bytes=proposal,
                                        candidate_configuration_bytes=config)
        for lock, configuration in ((None, config), (proposal + b"\n", config), (proposal, config + b"\n")):
            with self.subTest(lock=lock is None), self.assertRaises(AGE.Incomplete):
                AGE.validate_resolution(record, registry, scope="cng-lifecycle", candidate_lock_bytes=lock,
                                        candidate_configuration_bytes=configuration)


class PeerResolutionControls(unittest.TestCase):
    """Exercise the fixed peer selector, actual receipt and custody guards with inert acquisition."""

    WORKSPACE: str = "tools/crypto-cng-lifecycle"
    LOCK: str = WORKSPACE + "/Cargo.lock"
    MANIFEST: str = WORKSPACE + "/Cargo.toml"
    DENY: str = WORKSPACE + "/deny.toml"
    OWNER: str = "scripts/refresh-product-advisories.py"
    COMMAND: list[str] = ["/toolchain/bin/cargo", "update", "--package", "pin-project-lite@0.2.17",
                          "--precise", "0.2.19", "--manifest-path", "/work/project/" + MANIFEST]

    def test_fixed_selector_and_ordinary_child_leave_other_selectors_intact(self) -> None:
        self.assertEqual(AGE.resolution_lockfile("nts-ke-peer"), self.LOCK)
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "precise", "pin-project-lite@0.2.17",
                                                "0.2.19", scope="nts-ke-peer"), self.COMMAND)
        for scope in ("product", "standalone"):
            with self.subTest(scope=scope):
                self.assertEqual(AGE.resolution_lockfile(scope), "Cargo.lock")
                self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "precise", "pin-project-lite@0.2.17",
                                                        "0.2.19", scope=scope), self.COMMAND[:-2])
        self.assertEqual(AGE.resolution_lockfile("cng-lifecycle"), self.LOCK)
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "workspace", scope="cng-lifecycle"),
                         ["/toolchain/bin/cargo", "update", "--workspace", "--manifest-path", "/work/project/" + self.MANIFEST])
        self.assertEqual(AGE.resolution_lockfile("service-fixture"), "tools/windows-service-fixture/Cargo.lock")
        self.assertEqual(AGE.resolution_command("/toolchain/bin/cargo", "precise", "pin-project-lite@0.2.17",
                                                "0.2.19", scope="service-fixture"),
                         self.COMMAND[:-1] + ["/work/project/tools/windows-service-fixture/Cargo.toml"])
        for operation, package, version in (("workspace", None, None), ("initial", None, None),
                                             ("precise", "pin-project-lite", "0.2.19"),
                                             ("precise", "pin-project-lite@0.2.17", "0.2.18"),
                                             ("precise", "tokio@1.54.1", "1.54.2")):
            with self.subTest(operation=operation, package=package, version=version), \
                    self.assertRaisesRegex(AGE.Incomplete, "exact ordinary precise update"):
                AGE.resolution_command("/toolchain/bin/cargo", operation, package, version, scope="nts-ke-peer")
        with self.assertRaisesRegex(AGE.Incomplete, "Unknown dependency resolution scope"):
            AGE.resolution_lockfile(self.WORKSPACE)
        ordinary: dict[str, str] = AGE.resolution_environment("/toolchain", "/work/home", "/work/tmp", scope="nts-ke-peer")
        self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", ordinary)
        for name in ("dependency-age-pin-project-lite-exception.json", "dependency-age-service-fixture-pin-project-lite-exception.json"):
            receipt: dict[str, Any] = json.loads((ROOT / "policy" / name).read_bytes())
            with self.subTest(name=name), self.assertRaisesRegex(AGE.Incomplete, "ordinary policy without an exception"):
                AGE.resolution_environment("/toolchain", "/work/home", "/work/tmp", receipt, scope="nts-ke-peer")

    def _exercise(self, fault: str | None = None) -> None:
        """Use real peer bytes, all repository manifests and sibling locks; replace only acquisition seams."""
        snapshot: ModuleType = AGE._load("peer_resolution_snapshot", ROOT / "scripts/advisory_snapshot.py")
        environment: ModuleType = AGE._load("peer_resolution_environment", ROOT / "scripts/check-environment.py")
        original_load: Callable[[str, Path], ModuleType] = AGE._load
        rejections: dict[str, tuple[type[Exception], str, int]] = {
            "baseline": (AGE.Incomplete, "exact retained nested lock, manifest and advisory policy", 0),
            "peer-lock": (ValueError, "Standalone peer input differs.*Cargo.lock", 0),
            "peer-manifest": (ValueError, "Standalone peer input differs.*Cargo.toml", 0),
            "peer-deny": (ValueError, "Standalone peer input differs.*deny.toml", 0),
            "accepted-before": (ValueError, "Standalone peer input differs.*Cargo.toml", 0),
            "accepted-successor": (ValueError, "Standalone peer input differs.*Cargo.lock", 0),
            "proposal-missing": (AGE.Incomplete, "exact reviewed proposal and full graph", 0),
            "proposal-bytes": (AGE.Incomplete, "exact reviewed proposal and full graph", 0),
            "proposal-edge": (AGE.Incomplete, "exact reviewed proposal and full graph", 0),
            "proposal-local-edge": (AGE.Incomplete, "exact reviewed proposal and full graph", 0),
            "operation": (AGE.Incomplete, "exact ordinary precise update", 0),
            "root-exception": (AGE.Incomplete, "ordinary policy without an exception", 0),
            "fixture-exception": (AGE.Incomplete, "ordinary policy without an exception", 0),
            "null-exception": (AGE.Incomplete, "ordinary policy without an exception", 0),
            "path-escape": (AGE.Incomplete, "Local dependency path escapes the owned candidate", 0),
            "config": (environment.Incomplete, "Cargo configuration differs from the admitted.*14-day cooldown", 0),
            "age-env": (environment.Incomplete, "Unreviewed build overrides are set", 0),
            "generated-bytes": (AGE.Incomplete, "exact reviewed lock bytes", 1),
            "generated-edge": (AGE.Incomplete, "does not reproduce the complete accepted-baseline graph/edges", 1),
            "generated-local-edge": (AGE.Incomplete, "does not reproduce the complete accepted-baseline graph/edges", 1),
            "root-lock": (AGE.Incomplete, "Resolution changed inputs outside its owned lockfile", 1),
            "fixture-lock": (AGE.Incomplete, "Resolution changed inputs outside its owned lockfile", 1),
            "child-manifest": (AGE.Incomplete, "Resolution changed inputs outside its owned lockfile", 1),
            "source-drift": (AGE.Incomplete, "Resolution input baseline/source changed", 1),
            "proposal-drift": (AGE.Incomplete, "Imported proposal changed during reproduction", 1),
            "accepted-lock-drift": (ValueError, "Standalone peer input differs.*Cargo.lock", 1),
            "accepted-manifest-drift": (ValueError, "Standalone peer input differs.*Cargo.toml", 1),
            "accepted-deny-drift": (ValueError, "Standalone peer input differs.*deny.toml", 1),
            "owner-drift": (AGE.Incomplete, "NTS-KE peer input owner changed during acquisition", 1),
            "yanked": (AGE.Incomplete, "explicitly unyanked selected sparse record", 1),
            "missing-yanked": (AGE.Incomplete, "explicitly unyanked selected sparse record", 1),
            "wrong-checksum": (AGE.Incomplete, "Acquired publication metadata differs from the selected checksum/version", 1),
            "young": (AGE.Incomplete, "unverified or insufficient publication age", 1),
            "publication-drift": (AGE.Incomplete, "reproduced lock/source/metadata changed before publication", 1),
        }
        if fault is not None:
            self.assertIn(fault, rejections)
        baseline: bytes = cng_local_core_fixture(self)
        older: bytes = (b'name = "pin-project-lite"\nversion = "0.2.17"\n'
                        b'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
                        b'checksum = "a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd"')
        newer: bytes = older.replace(b'0.2.17', b'0.2.19').replace(
            b'a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd',
            b'f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe')
        self.assertEqual(baseline.count(older), 1)
        proposed: bytes = baseline.replace(older, newer, 1)
        self.assertEqual(sha(baseline), "ae30b8989e6b8bf1746029d63aff5e443cad5bad107f915e4d36fb19150fab5b")
        self.assertEqual(sha(proposed), "c3b5c02e058a38b348502731f6e2bb60b7426e2e6bd9e1c6740adb8c45d5614a")
        self.assertEqual((ROOT / self.LOCK).read_bytes(), proposed)
        wrong_edge: bytes = proposed.replace(b' "pin-project-lite",', b' "pin-project-lite 0.2.19",', 1)
        self.assertNotEqual(wrong_edge, proposed)
        local_edge: bytes = b' "time-core",\n'
        self.assertEqual(proposed.count(local_edge), 1)
        wrong_local_edge: bytes = proposed.replace(local_edge, b'', 1)
        self.assertNotEqual(wrong_local_edge, proposed)
        old_graph: dict[str, Any] = tomllib.loads(baseline.decode())
        new_graph: dict[str, Any] = tomllib.loads(proposed.decode())
        self.assertEqual(len(old_graph["package"]), 123)
        self.assertEqual(len(new_graph["package"]), 123)
        self.assertEqual(sum(old == new for old, new in zip(old_graph["package"], new_graph["package"])), 122)
        self.assertEqual([p["name"] for p in new_graph["package"] if "pin-project-lite" in p.get("dependencies", [])], ["tokio"])
        tool: dict[str, Any] = json.loads((ROOT / "policy/tool-manifest.json").read_bytes())["rust"]
        rustup: Path = Path(os.environ.get("RUSTUP_HOME", str(Path.home() / ".rustup")))
        toolchain: Path = rustup / "toolchains" / (tool["channel"] + "-" + tool["host"])
        config: bytes = (ROOT / ".cargo/config.toml").read_bytes()
        root_lock: bytes = (ROOT / "Cargo.lock").read_bytes()
        source_name: str = "crates/nevrotick-engine/src/lib.rs"
        disagreement: bytes = b"\n# Different bytes\n"

        def loader(name: str, path: Path) -> ModuleType:
            if name == "cooldown_snapshot":
                return snapshot
            if name == "cooldown_environment":
                return environment
            return original_load(name, path)

        with tempfile.TemporaryDirectory() as temporary:
            base: Path = Path(temporary)
            owner: Path = base / "owner"
            candidate: Path = base / "candidate"
            quota: Path = base / "quota"
            output: Path = base / "result"
            candidate.mkdir(mode=0o700)
            quota.mkdir(mode=0o700)
            for name in ("policy/tool-manifest.json", "scripts/dependency_cooldown.py", "scripts/check-environment.py",
                         "scripts/advisory_snapshot.py", "tools/crypto-aes-siv-witness/fuzz/input_custody.py", self.OWNER,
                         self.LOCK, self.MANIFEST, self.DENY):
                destination: Path = owner / name
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes((ROOT / name).read_bytes())
            # Retain the historical acquisition fixture after accepting its successor.
            if fault != "accepted-successor":
                (owner / self.LOCK).write_bytes(baseline)
                owner_source: Path = owner / self.OWNER
                current_owner: bytes = owner_source.read_bytes()
                successor_pin: bytes = sha(proposed).encode()
                self.assertEqual(current_owner.count(successor_pin), 1)
                owner_source.write_bytes(current_owner.replace(successor_pin, sha(baseline).encode(), 1))
            # The actual product receipt owns the complete manifest context.
            manifests: dict[str, str] = policy()["cooldown_admission"]["resolution"]["manifests_sha256"]
            candidate_files: set[str] = set(manifests) | {self.DENY, source_name, ".cargo/config.toml"}
            for name in manifests:
                lock: str = str(Path(name).with_name("Cargo.lock"))
                if (ROOT / lock).is_file():
                    candidate_files.add(lock)
            for name in candidate_files:
                destination = candidate / name
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes((ROOT / name).read_bytes())
            (candidate / self.LOCK).write_bytes(baseline)
            baseline_path: Path = base / "baseline.lock"
            baseline_path.write_bytes(baseline)
            proposal: Path = base / "proposal.lock"
            proposal.write_bytes(proposed)
            args = SimpleNamespace(candidate_root=candidate, baseline_lock=baseline_path, proposed_lock=proposal,
                quota_root=quota, output_dir=output, toolchain_dir=toolchain, operation="precise", scope="nts-ke-peer",
                package="pin-project-lite@0.2.17", version="0.2.19", exception=None)
            before_faults: dict[str, Path] = {"baseline": baseline_path, "peer-lock": candidate / self.LOCK,
                "peer-manifest": candidate / self.MANIFEST, "peer-deny": candidate / self.DENY,
                "accepted-before": owner / self.MANIFEST, "proposal-bytes": proposal}
            if fault in before_faults:
                path: Path = before_faults[fault]
                path.write_bytes(path.read_bytes() + disagreement)
            if fault == "proposal-edge":
                proposal.write_bytes(wrong_edge)
            if fault == "proposal-local-edge":
                proposal.write_bytes(wrong_local_edge)
            if fault == "proposal-missing":
                args.proposed_lock = None
            if fault == "operation":
                args.version = "0.2.18"
            if fault in ("root-exception", "fixture-exception", "null-exception"):
                exception: Path = base / "exception.json"
                exception.write_bytes(b"null" if fault == "null-exception" else (ROOT / "policy" / (
                    "dependency-age-pin-project-lite-exception.json" if fault == "root-exception"
                    else "dependency-age-service-fixture-pin-project-lite-exception.json")).read_bytes())
                args.exception = exception
            if fault == "path-escape":
                (base / "outside").mkdir()
                manifest: Path = candidate / "Cargo.toml"
                manifest.write_bytes(manifest.read_bytes().replace(b'path = "third-party/spin_on"', b'path = "../outside"', 1))
            if fault == "config":
                (candidate / ".cargo/config.toml").write_bytes(config.replace(b"14 days", b"0 days"))
            parent_environment: dict[str, str] = {"HOME": str(base)}
            if fault == "age-env":
                parent_environment["CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE"] = "allow"
            before: dict[str, str] = snapshot.inventory(candidate)
            cache: Path | None = None

            def acquire(argv: list[str], *, cwd: Path, environment: dict[str, str]) -> dict[str, object]:
                nonlocal cache
                self.assertEqual(cwd, owner)
                self.assertEqual(environment, {"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8"})
                self.assertEqual(argv[-len(self.COMMAND):], self.COMMAND)
                self.assertNotIn("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", argv)
                self.assertIn("--clearenv", argv)
                work: Path = Path(argv[argv.index("--bind") + 1])
                project: Path = work / "project"
                self.assertEqual(snapshot.inventory(project), before)
                self.assertEqual((project / self.LOCK).read_bytes(), baseline)
                self.assertEqual((project / "Cargo.lock").read_bytes(), root_lock)
                generated: bytes = proposed
                if fault == "generated-bytes":
                    generated = proposed + disagreement
                elif fault == "generated-edge":
                    generated = wrong_edge
                elif fault == "generated-local-edge":
                    generated = wrong_local_edge
                (project / self.LOCK).write_bytes(generated)
                raw: dict[str, Any] = {"name": "pin-project-lite", "vers": "0.2.19",
                    "cksum": "f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe",
                    "deps": [], "yanked": fault == "yanked", "pubtime": "2099-01-01T00:00:00Z"
                    if fault == "young" else "2026-12-02T16:29:14Z"}
                if fault == "missing-yanked":
                    del raw["yanked"]
                if fault == "wrong-checksum":
                    raw["cksum"] = "0" * 64
                cache = work / "cargo-home/registry/index/inert/.cache/pi/n-/pin-project-lite"
                cache.parent.mkdir(parents=True)
                cache.write_bytes(b"\x03\x02\0etag:inert\0" + raw["vers"].encode() + b"\0" + json.dumps(raw).encode() + b"\0")
                during: dict[str, Path] = {"root-lock": project / "Cargo.lock",
                    "fixture-lock": project / "tools/windows-service-fixture/Cargo.lock", "child-manifest": project / self.MANIFEST,
                    "source-drift": candidate / source_name, "proposal-drift": proposal,
                    "accepted-lock-drift": owner / self.LOCK, "accepted-manifest-drift": owner / self.MANIFEST,
                    "accepted-deny-drift": owner / self.DENY, "owner-drift": owner / self.OWNER}
                if fault in during:
                    path: Path = during[fault]
                    path.write_bytes(path.read_bytes() + disagreement)
                return {"command": argv, "exit_code": 0, "failure": None, "output": "Controlled peer metadata-only resolution"}

            original_publication: Callable[[Path, list[dict[str, str]], ModuleType], list[dict[str, Any]]] = AGE._publication

            def publication(home: Path, added: list[dict[str, str]], selected_snapshot: ModuleType) -> list[dict[str, Any]]:
                rows: list[dict[str, Any]] = original_publication(home, added, selected_snapshot)
                if fault == "publication-drift":
                    assert cache is not None
                    cache.write_bytes(cache.read_bytes() + b"drift")
                return rows

            with patch.dict(os.environ, parent_environment, clear=True), patch.object(AGE, "ROOT", owner), \
                    patch.object(AGE, "_load", side_effect=loader), patch.object(AGE, "_publication", side_effect=publication), \
                    patch.object(snapshot, "quota_root", return_value={"bytes": 536870912, "inodes": 16384, "device": quota.stat().st_dev}), \
                    patch.object(snapshot, "run", side_effect=acquire) as run:
                if fault is not None:
                    expected_type, expected_error, calls = rejections[fault]
                    with self.assertRaisesRegex(expected_type, expected_error) as rejection:
                        AGE.resolve(args)
                    self.assertIs(type(rejection.exception), expected_type)
                    self.assertEqual(run.call_count, calls, "Refusal must reach its intended guard")
                    self.assertFalse(output.exists(), "Refused peer graph must not publish")
                else:
                    record: dict[str, Any] = AGE.resolve(args)
                    self.assertEqual(run.call_count, 1)
                    emitted: bytes = (output / "Cargo.lock").read_bytes()
                    self.assertEqual(emitted, proposed)
                    self.assertEqual(json.loads((output / "cooldown-resolution.json").read_bytes()), record)
                    raw_result: dict[str, Any] = json.loads((output / "resolver-result.json").read_bytes())
                    self.assertEqual(raw_result["command"], run.call_args.args[0])
                    self.assertEqual(record["result_sha256"], AGE.canonical(raw_result))
                    self.assertEqual(record["command"], self.COMMAND)
                    self.assertEqual(record["manifests_sha256"], {name: before[name] for name in manifests})
                    self.assertEqual(record["candidate_graph_sha256"], "d4a0ee4fc41a58bd16ad685b25fda7ca656bcd5731f4dd943afb2afa15511cd0")
                    self.assertEqual(record["baseline_registry_sha256"], "8d8eddaa26bfb2800399527310019571d468744fa97cd610b2541727c48a522f")
                    self.assertEqual(record["candidate_registry_sha256"], "8afa9e11d37d39b6cf52fcc1ca3046c710a7e6825887de5077f44d4b2c479fb4")
                    self.assertEqual([(p["name"], p["version"]) for p in record["added"]], [("pin-project-lite", "0.2.19")])
                    self.assertEqual([(p["name"], p["version"]) for p in record["removed"]], [("pin-project-lite", "0.2.17")])
                    self.assertIs(record["publication"][0]["index_record"]["yanked"], False)
                    self.assertIsNone(record["exception"])
                    self.assertEqual(record["retained_exception_decisions"], [])
                    self._check_receipt(record, emitted, wrong_edge, wrong_local_edge, config)
            if fault != "source-drift":
                self.assertEqual(snapshot.inventory(candidate), before)
            self.assertEqual(list(quota.iterdir()), [], "Owned scratch must be removed")

    def _check_receipt(self, record: dict[str, Any], emitted: bytes, wrong_edge: bytes, wrong_local_edge: bytes, configuration: bytes) -> None:
        """Read back the actual producer result and independently disagree with individual identities."""
        registry: list[dict[str, str]] = AGE.registry_records(emitted)
        self.assertEqual(len(registry), 114)
        AGE.validate_resolution(record, registry, scope="nts-ke-peer", candidate_lock_bytes=emitted,
                                candidate_configuration_bytes=configuration)
        owner_path: Path = AGE.ROOT / self.OWNER
        original_owner: bytes = owner_path.read_bytes()
        original_pin: bytes = record["baseline_lockfile_sha256"].encode()
        self.assertEqual(original_owner.count(original_pin), 1)
        rebound_owner: bytes = original_owner.replace(original_pin, record["candidate_lockfile_sha256"].encode(), 1)
        try:
            owner_path.write_bytes(rebound_owner)
            AGE.validate_resolution(record, registry, scope="nts-ke-peer", candidate_lock_bytes=emitted,
                                    candidate_configuration_bytes=configuration)
        finally:
            owner_path.write_bytes(original_owner)
        bad_fields: dict[str, Any] = {"scope": "standalone", "baseline_lockfile_sha256": "0" * 64,
            "baseline_registry_sha256": "0" * 64, "baseline_admission_sha256": "0" * 64,
            "retained_exception_decisions": ["OD-04-PIN-PROJECT-LITE-20261202"],
            "candidate_lockfile_sha256": "0" * 64, "generated_lockfile_sha256": "0" * 64,
            "proposed_lockfile_sha256": None, "candidate_graph_sha256": AGE.canonical(AGE.lock_document(wrong_edge)),
            "candidate_registry_sha256": "0" * 64, "operation": "workspace", "version": "0.2.18",
            "package": "pin-project-lite", "configuration_sha256": "0" * 64,
            "command": self.COMMAND[:-1] + ["/work/project/Cargo.toml"],
            "manifests_sha256": {**record["manifests_sha256"], self.MANIFEST: "0" * 64},
            "added": [], "removed": [], "exception": {"decision_id": "OD-04-PIN-PROJECT-LITE-20261202"}}
        for field, bad in bad_fields.items():
            with self.subTest(field=field), self.assertRaises(AGE.Incomplete):
                AGE.validate_resolution({**record, field: bad}, registry, scope="nts-ke-peer", candidate_lock_bytes=emitted,
                                        candidate_configuration_bytes=configuration)
        for actual in (None, emitted + b"\n# Different bytes\n", wrong_edge, wrong_local_edge):
            with self.subTest(actual=actual is None), self.assertRaisesRegex(AGE.Incomplete, "exact reviewed proposal and full graph"):
                AGE.validate_resolution(record, registry, scope="nts-ke-peer", candidate_lock_bytes=actual,
                                        candidate_configuration_bytes=configuration)
        weaker: bytes = configuration.replace(b"14 days", b"0 days")
        with self.assertRaisesRegex(AGE.Incomplete, "requires the ordinary Cargo configuration"):
            AGE.validate_resolution({**record, "configuration_sha256": sha(weaker)}, registry, scope="nts-ke-peer",
                                    candidate_lock_bytes=emitted, candidate_configuration_bytes=weaker)
        changed_registry: list[dict[str, str]] = copy.deepcopy(registry)
        changed_registry[0]["checksum"] = "0" * 64
        with self.assertRaisesRegex(AGE.Incomplete, "omits, substitutes or invents a baseline/transitive delta"):
            AGE.validate_resolution(record, changed_registry, scope="nts-ke-peer", candidate_lock_bytes=emitted,
                                    candidate_configuration_bytes=configuration)
        for yanked in (True, None, 0):
            forged: dict[str, Any] = copy.deepcopy(record)
            row: dict[str, Any] = forged["publication"][0]["index_record"]
            row["yanked"] = yanked
            forged["publication"][0]["index_record_sha256"] = AGE.canonical(row)
            with self.subTest(yanked=yanked), self.assertRaisesRegex(AGE.Incomplete, "explicitly unyanked"):
                AGE.validate_resolution(forged, registry, scope="nts-ke-peer", candidate_lock_bytes=emitted,
                                        candidate_configuration_bytes=configuration)
        boundary: dict[str, Any] = copy.deepcopy(record)
        publication: dict[str, Any] = boundary["publication"][0]
        publication["published_utc"] = record["cutoff_utc"]
        publication["index_record"]["pubtime"] = record["cutoff_utc"]
        publication["index_record_sha256"] = AGE.canonical(publication["index_record"])
        AGE.validate_resolution(boundary, registry, scope="nts-ke-peer", candidate_lock_bytes=emitted,
                                candidate_configuration_bytes=configuration)
        cutoff: datetime = datetime.strptime(record["cutoff_utc"], "%Y-%m-%dT%H:%M:%SZ")
        young: str = (cutoff + timedelta(seconds=1)).strftime("%Y-%m-%dT%H:%M:%SZ")
        publication["published_utc"] = young
        publication["index_record"]["pubtime"] = young
        publication["index_record_sha256"] = AGE.canonical(publication["index_record"])
        with self.assertRaisesRegex(AGE.Incomplete, "unverified or insufficient publication age"):
            AGE.validate_resolution(boundary, registry, scope="nts-ke-peer", candidate_lock_bytes=emitted,
                                    candidate_configuration_bytes=configuration)

    def test_peer_producer_and_independent_receipt_readback(self) -> None:
        self._exercise()
    def test_accepted_peer_successor_refuses_historical_reissue(self) -> None:
        owner: ModuleType = AGE._nts_ke_peer_owner()
        accepted: dict[str, str] = owner.peer_inputs(ROOT / self.WORKSPACE)
        self.assertEqual(accepted["Cargo.lock"], AGE.NTS_KE_PEER_PROPOSAL)
        self.assertEqual(accepted["Cargo.lock"], sha((ROOT / self.LOCK).read_bytes()))
        self.assertNotEqual(accepted["Cargo.lock"], AGE.NTS_KE_PEER_BASELINE_INPUTS["Cargo.lock"])
        self._exercise("accepted-successor")


    def test_peer_refuses_wrong_inputs_operations_and_proposals_before_acquisition(self) -> None:
        for fault in ("baseline", "peer-lock", "peer-manifest", "peer-deny", "accepted-before", "proposal-missing",
                      "proposal-bytes", "proposal-edge", "proposal-local-edge", "operation", "root-exception", "fixture-exception", "null-exception",
                      "path-escape", "config", "age-env"):
            with self.subTest(fault=fault):
                self._exercise(fault)

    def test_peer_refuses_child_drift_and_unadmitted_publication_before_export(self) -> None:
        for fault in ("generated-bytes", "generated-edge", "generated-local-edge", "root-lock", "fixture-lock", "child-manifest", "source-drift",
                      "proposal-drift", "accepted-lock-drift", "accepted-manifest-drift", "accepted-deny-drift", "owner-drift",
                      "yanked", "missing-yanked", "wrong-checksum", "young", "publication-drift"):
            with self.subTest(fault=fault):
                self._exercise(fault)


if __name__ == "__main__":
    unittest.main()
