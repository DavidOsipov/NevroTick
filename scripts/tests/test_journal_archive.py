"""Exercise source completeness and the original deadline at the service exporter."""
from __future__ import annotations

from contextlib import contextmanager
import hashlib
import importlib.util
import json
from importlib.machinery import ModuleSpec
from pathlib import Path
from tempfile import TemporaryDirectory
from types import ModuleType, SimpleNamespace
import unittest
from unittest.mock import patch


ROOT: Path = Path(__file__).resolve().parents[2]
SPEC: ModuleSpec | None = importlib.util.spec_from_file_location(
    "journal_archive_revision_controls", ROOT / "scripts/run-service-analysis.py")
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("Service archive control cannot load its actual owner.")
ARCHIVE: ModuleType = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ARCHIVE)
JOURNAL: str = "crates/windows-platform/src/clock_journal.rs"
PAYLOAD: bytes = b"original journal library source"
START: float = 1000.0
DEADLINE: float = 1300.0


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


class JournalArchiveSourceTests(unittest.TestCase):
    def test_archive_cannot_substitute_a_completed_different_invocation(self) -> None:
        output: Path = Path("/producer/analysis-current")
        vendor: Path = Path("/producer/current-vendor")
        work: str = str(output / "work")
        report: dict[str, object] = {"owned_output": str(output), "work": work,
            "journal_runtime_context": {"work": work, "vendor": str(vendor)}}
        ARCHIVE.require_journal_invocation(report, output, vendor)
        old: Path = output.with_name("analysis-old")
        old_work: str = str(old / "work")
        for changed in (
            {"owned_output": str(old), "work": old_work,
             "journal_runtime_context": {"work": old_work, "vendor": str(vendor)}},
            {**report, "journal_runtime_context": {"work": work, "vendor": "/producer/other-vendor"}},
        ):
            with self.assertRaisesRegex(ValueError, "different producer invocation"):
                ARCHIVE.require_journal_invocation(changed, output, vendor)
        ARCHIVE.require_journal_invocation(report, output, vendor)

    def test_frozen_candidate_requires_protected_helpers_and_matching_overlap(self) -> None:
        policy_path: str = "policy/service-journal-contracts.json"
        helper_path: str = "scripts/service_journal_contracts.py"
        product: dict[str, str] = {JOURNAL: digest(PAYLOAD)}
        candidate: str = digest(json.dumps(product, sort_keys=True, separators=(",", ":")).encode())
        helper_inputs: dict[str, str] = {JOURNAL: digest(PAYLOAD), helper_path: digest(b"helper")}
        binding: dict[str, object] = {
            "source_file_count": 1, "candidate_sha256": candidate,
            "inputs_sha256": helper_inputs,
        }
        protected: dict[str, str] = {**helper_inputs, policy_path: digest(b"policy")}
        helper: SimpleNamespace = SimpleNamespace(POLICY=policy_path, policy_binding=lambda _: binding)
        common: SimpleNamespace = SimpleNamespace(
            PRODUCT=SimpleNamespace(admit_product=lambda _: ({}, product)),
            read_analysis_json=lambda _: binding,
            canonical_sha256=lambda value: digest(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()),
        )
        with patch.object(ARCHIVE, "journal_module", return_value=helper):
            frozen: object = ARCHIVE.freeze_journal_source(common, protected)
            self.assertEqual(frozen, ARCHIVE.JournalSource(candidate, protected))
            for path in (JOURNAL, helper_path):
                with self.subTest(path=path), self.assertRaisesRegex(ValueError, "frozen policy"):
                    ARCHIVE.freeze_journal_source(common, {**protected, path: digest(b"changed")})
            self.assertEqual(ARCHIVE.freeze_journal_source(common, protected), frozen)

    def test_export_reconciles_original_report_map_and_actual_source(self) -> None:
        legal: str = "work/contracts-legal/journal_legal"
        legal_hash: str = digest(b"legal")
        expected: dict[str, str] = {JOURNAL: digest(PAYLOAD)}
        exported: dict[str, dict[str, str]] = {
            "work/source/" + JOURNAL: {"sha256": expected[JOURNAL]},
            legal: {"sha256": legal_hash},
        }
        report: dict[str, object] = {
            "journal_custody_finished": True, "contracts_qualification_passed": True,
            "analysis_admission": {"profile": "stable-core", "inventories": ["fixture inventory"]},
            "analysis_admission_after": {"profile": "stable-core", "inventories": ["fixture inventory"],
                                         "unchanged": True},
            "source_sha256": expected, "journal_contracts": {
                "contract_inputs_sha256": {}, "immutable_dependencies_sha256": {},
                "legal_binary_sha256": legal_hash,
            },
        }
        candidate: str = digest(b"synthetic candidate identity")
        with TemporaryDirectory() as temporary, patch.object(ARCHIVE, "journal_module") as helper:
            archive: Path = Path(temporary) / "source"
            original: Path = archive / JOURNAL
            original.parent.mkdir(parents=True)
            original.write_bytes(PAYLOAD)

            def accept(row: dict[str, object], observed: dict[str, dict[str, str]]) -> None:
                ARCHIVE.validate_journal_export(None, row, observed,
                    source=ARCHIVE.JournalSource(candidate, expected), archived_source=archive)

            accept(report, exported)
            helper.return_value.validate_result.assert_called_once_with(
                report, candidate_sha256=candidate, source=archive)
            changed_report: dict[str, object] = {**report, "source_sha256": {JOURNAL: digest(b"changed")}}
            with self.assertRaisesRegex(ValueError, "independent candidate freeze"):
                accept(changed_report, exported)
            for observations in ({legal: exported[legal]},
                                 {**exported, "work/source/" + JOURNAL: {"sha256": digest(b"changed")}},
                                 {**exported, "work/source/extra.rs": {"sha256": digest(b"extra")}}):
                with self.assertRaisesRegex(ValueError, "complete frozen inventory"):
                    accept(report, observations)
            original.write_bytes(b"changed after export")
            with self.assertRaisesRegex(ValueError, "changed after export"):
                accept(report, exported)
            original.unlink()
            with self.assertRaisesRegex(ValueError, "changed after export"):
                accept(report, exported)
            original.write_bytes(PAYLOAD)
            extra: Path = archive / "extra.rs"
            extra.write_bytes(b"added after export")
            with self.assertRaisesRegex(ValueError, "changed after export"):
                accept(report, exported)
            extra.unlink()
            accept(report, exported)

    def test_export_propagates_unreadable_source_directory(self) -> None:
        with TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            origin: Path = root / "producer"
            source: Path = origin / "work/source"
            source.mkdir(parents=True)
            archive: Path = root / "raw"
            scan = ARCHIVE.os.scandir

            def scan_with_unreadable_source(path):
                if Path(path) == source:
                    raise PermissionError("controlled source directory read failure")
                return scan(path)

            with patch.object(ARCHIVE.os, "scandir", side_effect=scan_with_unreadable_source):
                with self.assertRaisesRegex(PermissionError, "source directory read failure"):
                    ARCHIVE.export_tree(origin, archive, root)
            self.assertFalse(archive.exists())


class JournalArchiveDeadlineTests(unittest.TestCase):
    def test_frontend_keeps_original_deadline_through_publication(self) -> None:
        original_export = ARCHIVE.export_tree
        original_write = ARCHIVE.write_new
        original_link = ARCHIVE.os.link
        for stage, boundary, passed in (
                ("validation", 299.0, True), ("validation", 300.0, True),
                ("export", 301.0, False), ("validation", 301.0, False),
                ("draft", 301.0, False), ("link", 301.0, False),
                ("cleanup", 301.0, False), ("validation", 299.0, True)):
            with self.subTest(stage=stage, boundary=boundary), TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                records: Path = root / "records"
                cache: Path = root / "cache"
                output: Path = cache / "analysis-control"
                final: Path = records / "analysis-control/verification.json"
                now: float = START

                def producer(*args, **kwargs):
                    output.mkdir()
                    work: str = str(output / "work")
                    original_write(output / "verification.json", {"status": "passed",
                        "owned_output": str(output), "work": work,
                        "journal_runtime_context": {"work": work, "vendor": str(root)}})
                    return SimpleNamespace(wait=lambda **_: 0)

                def export(*args, **kwargs):
                    nonlocal now
                    result = original_export(*args, **kwargs)
                    if stage == "export":
                        now = START + boundary
                    return result

                def validate(*args, **kwargs) -> None:
                    nonlocal now
                    if stage == "validation":
                        now = START + boundary

                def write(path, value) -> None:
                    nonlocal now
                    original_write(path, value)
                    if (stage == "draft" and path.name == "verification.json"
                            and value["status"] == "passed" and path != output / "verification.json"):
                        now = START + boundary

                def link(source, destination, **kwargs) -> None:
                    nonlocal now
                    original_link(source, destination, **kwargs)
                    if stage == "link" and Path(destination) == final:
                        now = START + boundary

                @contextmanager
                def draft_directory(*args, **kwargs):
                    nonlocal now
                    with TemporaryDirectory(*args, **kwargs) as directory:
                        yield directory
                    if stage == "cleanup" and kwargs.get("prefix") == ".verdict-":
                        now = START + boundary

                with (patch.object(ARCHIVE, "RECORDS", records), patch.object(ARCHIVE, "CACHE", cache),
                      patch.object(ARCHIVE.time, "monotonic", side_effect=lambda: now),
                      patch.object(ARCHIVE, "bindings", return_value={}),
                      patch.object(ARCHIVE, "index_identity", return_value={}),
                      patch.object(ARCHIVE, "freeze_journal_source", return_value=ARCHIVE.JournalSource("candidate", {})),
                      patch.object(ARCHIVE.subprocess, "Popen", side_effect=producer),
                      patch.object(ARCHIVE, "export_tree", side_effect=export),
                      patch.object(ARCHIVE, "validate_journal_export", side_effect=validate),
                      patch.object(ARCHIVE, "write_new", side_effect=write),
                      patch.object(ARCHIVE.tempfile, "TemporaryDirectory", side_effect=draft_directory),
                      patch.object(ARCHIVE.os, "link", side_effect=link)):
                    result: int = ARCHIVE.main(["--role", "journal-contracts", "--lane", "contracts",
                        "--label", "control", "--vendor-dir", str(root), "--deadline-monotonic", str(DEADLINE)])
                receipt: dict[str, object] = json.loads(final.read_bytes())
                self.assertEqual((result, receipt["status"], receipt["deadline_monotonic"]),
                                 (0 if passed else 1, "passed" if passed else "incomplete", DEADLINE))
                self.assertTrue(output.joinpath("verification.json").is_file())
                self.assertFalse(list(final.parent.glob(".verdict-*")))
                if passed:
                    self.assertEqual(receipt["errors"], [])
                else:
                    self.assertTrue(any("deadline exhausted" in error for error in receipt["errors"]))


if __name__ == "__main__":
    unittest.main()
