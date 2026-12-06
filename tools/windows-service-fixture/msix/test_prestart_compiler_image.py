# SPDX-License-Identifier: GPL-2.0-only
"""Portable controls for the inert B1 diagnostic-image share and launch plan."""

from contextlib import contextmanager
from dataclasses import replace
from hashlib import sha256
import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

SANDBOX = Path(__file__).resolve().parents[2] / "windows-sandbox"
sys.path.insert(0, str(SANDBOX))

import artwork_pri_controller as paths  # noqa: E402
import prestart_compiler_image as image  # noqa: E402
import prestart_helper_build as helper  # noqa: E402
import prestart_helper_mapping as mapping  # noqa: E402


RUN = "a29f7769-2a4c-40cd-9ee9-6679d47b85da"
SOURCE = Path(__file__).parent


class PrestartImageTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        base = Path(self.temporary.name)
        self.mount = base / "mnt"
        self.input = self.mount / "c/b1/input"
        self.output = self.mount / "d/b1/output"
        self.image_root = self.mount / "c/b1/image"
        self.source = self.input / "source"
        for path in (self.source, self.output, self.image_root):
            path.mkdir(parents=True)
        for name, _ in helper.SOURCE_PINS:
            shutil.copyfile(SOURCE / name, self.source / name)
        self.root = base / "checkout"
        self.records = self.root / "artifacts/windows-services/recovery-20261107-v1"
        self.records.mkdir(parents=True)
        (self.root / ".git").mkdir()
        self.index = self.root / ".git/index"
        self.index.write_bytes(b"exact staged index")
        self.receipt = self.records / "cross-b1-prestart-link-image-test.json"
        self.export = self.records / (self.receipt.stem + "-artifacts")
        self.export.mkdir()
        self.exe = b"synthetic PE byte identity, no executable code"
        self.pdb = b"synthetic PDB byte identity"
        (self.export / image.IMAGE_NAME).write_bytes(self.exe)
        (self.export / image.PDB_NAME).write_bytes(self.pdb)
        (self.image_root / image.IMAGE_NAME).write_bytes(self.exe)
        self.candidate = "a" * 64
        self.mountinfo = (
            f"1 0 0:1 / {self.mount}/c rw - 9p drvfs rw,aname=drvfs;path=C:\\;uid=1000\n"
            f"2 0 0:2 / {self.mount}/d rw - 9p drvfs rw,aname=drvfs;path=D:\\;uid=1000\n"
        )
        self.record = {
            "lane": "prestart-link", "status": "passed", "native_execution": False,
            "bookends_passed": True, "index_bytes_unchanged": True,
            "selected_link_recipe": "scripts/cross-link-service-fixture.py:run/prestart-link",
            "candidate_sha256": self.candidate,
            "commands": [{"exit_code": 0, "failure": None},
                         {"exit_code": 0, "failure": None}],
            "index_before": self.index_binding(), "index_after": self.index_binding(),
            "artifacts": {"prestart-compiler-owner": {
                "image": (self.export / image.IMAGE_NAME).relative_to(self.root).as_posix(),
                "image_sha256": sha256(self.exe).hexdigest(),
                "pdb": (self.export / image.PDB_NAME).relative_to(self.root).as_posix(),
                "pdb_sha256": sha256(self.pdb).hexdigest(),
                "selected_preentry_owner": "scripts/cross-link-service-fixture.py:run/prestart-link",
                "source_role": {
                    "role": "prestart-compiler-owner", "artifact": image.IMAGE_NAME,
                    "activation_owner": "ordinary-user-sandbox-controller",
                    "runtime_policy": "pending-complete-role-qualification",
                },
                "raw_pe": {
                    "image_sha256": sha256(self.exe).hexdigest(), "subsystem": "console",
                    "dependent_load_flags": 0xA00, "codeview_path": image.PDB_NAME,
                    "codeview_guid": "0ca16a0b-aa25-8913-4c4c-44205044422e",
                    "codeview_age": 1,
                },
                "pdb_identity": {"sha256": sha256(self.pdb).hexdigest(),
                                 "guid": "0ca16a0b-aa25-8913-4c4c-44205044422e",
                                 "age": 1},
            }},
        }
        self.write_record()

    def index_binding(self) -> dict[str, str]:
        return {"path": str(self.index),
                "sha256": sha256(self.index.read_bytes()).hexdigest()}

    def write_record(self) -> None:
        self.receipt.write_text(json.dumps(self.record, sort_keys=True), encoding="utf-8")
        self.selection = image.ImageSelection(
            sha256(self.receipt.read_bytes()).hexdigest(), self.candidate,
            sha256(self.exe).hexdigest(), sha256(self.pdb).hexdigest())

    @contextmanager
    def context(self):
        def windows_path(path: Path) -> str:
            return paths.windows_path(path, mounts=self.mount, mountinfo=self.mountinfo)
        with patch.object(image, "ROOT", self.root), patch.object(image, "RECORDS", self.records), \
             patch.object(image, "windows_path", side_effect=windows_path), \
             patch.object(mapping, "windows_path", side_effect=windows_path):
            yield

    def plan(self, *, input_root: Path | None = None, output_root: Path | None = None,
             image_root: Path | None = None, receipt: Path | None = None,
             selection: image.ImageSelection | None = None,
             run: str = RUN) -> image.ImagePlan:
        return image.image_plan(run, input_root or self.input, output_root or self.output,
                                image_root or self.image_root, receipt or self.receipt,
                                selection or self.selection)

    def test_healthy_pair_yields_fixed_shares_and_guest_argv_without_host_exec(self) -> None:
        with self.context(), patch.object(subprocess, "Popen") as popen, \
             patch.object(subprocess, "run") as run:
            plan = self.plan()
            self.assertEqual(plan.shares, (
                ("share", "--id", RUN, "--host-path", r"C:\b1\input",
                 "--sandbox-path", r"C:\SandboxInput"),
                ("share", "--id", RUN, "--host-path", r"D:\b1\output",
                 "--sandbox-path", r"C:\SandboxOutput", "--allow-write"),
                ("share", "--id", RUN, "--host-path", r"C:\b1\image",
                 "--sandbox-path", r"C:\SandboxImage"),
            ))
            self.assertEqual(plan.guest_argv,
                             (r"C:\SandboxImage\prestart-compiler-owner.exe", RUN))
            self.assertFalse(hasattr(plan, "exec_args"))
            plan.recheck()
            popen.assert_not_called()
            run.assert_not_called()

    def test_recheck_refuses_crossed_guest_executable_and_run_id(self) -> None:
        with self.context():
            plan = self.plan()
            command, run_id = plan.guest_argv
            for crossed in (
                (r"C:\Windows\System32\cmd.exe", run_id),
                (command, "5cbc6206-a925-4a68-8f50-1c597bc788e3"),
            ):
                with self.subTest(crossed=crossed):
                    with self.assertRaisesRegex(image.ImageRefused, "^image-plan-changed$"):
                        replace(plan, guest_argv=crossed).recheck()
            plan.recheck()

    def test_current_index_and_selected_receipt_must_match_before_share(self) -> None:
        with self.context():
            self.index.write_bytes(b"later staged index")
            with self.assertRaisesRegex(image.ImageRefused, "image-receipt-source-epoch"):
                self.plan()
            self.index.write_bytes(b"exact staged index")
            bad = image.ImageSelection("0" * 64, self.candidate,
                                       self.selection.image_sha256,
                                       self.selection.pdb_sha256)
            with self.assertRaisesRegex(image.ImageRefused, "image-receipt-pin"):
                self.plan(selection=bad)
            self.record["status"] = "incomplete"
            self.write_record()
            with self.assertRaisesRegex(image.ImageRefused, "image-receipt-qualification"):
                self.plan()

    def test_linked_worktree_index_route_is_outside_this_fixed_plan(self) -> None:
        self.index.unlink()
        (self.root / ".git").rmdir()
        (self.root / ".git").write_text("gitdir: /other/worktree\n", encoding="utf-8")
        with self.context(), self.assertRaisesRegex(image.ImageRefused,
                                                     "image-index-root"):
            self.plan()

    def test_selected_candidate_and_export_paths_cannot_be_substituted(self) -> None:
        with self.context():
            bad = image.ImageSelection(self.selection.receipt_sha256, "b" * 64,
                                       self.selection.image_sha256, self.selection.pdb_sha256)
            with self.assertRaisesRegex(image.ImageRefused, "image-receipt-qualification"):
                self.plan(selection=bad)
            artifact = self.record["artifacts"]["prestart-compiler-owner"]
            artifact["image"] = "artifacts/other/prestart-compiler-owner.exe"
            self.write_record()
            with self.assertRaisesRegex(image.ImageRefused, "image-receipt-export-path"):
                self.plan()

    def test_passing_receipt_cannot_contain_a_failed_compiler_command(self) -> None:
        with self.context():
            self.record["commands"][0]["exit_code"] = 101
            self.write_record()
            with self.assertRaisesRegex(image.ImageRefused, "image-receipt-command"):
                self.plan()
            self.record["commands"][0]["exit_code"] = 0
            self.record["commands"][1]["failure"] = "linker refused"
            self.write_record()
            with self.assertRaisesRegex(image.ImageRefused, "image-receipt-command"):
                self.plan()

    def test_changed_crossed_or_missing_export_pair_refuses(self) -> None:
        with self.context():
            exe = self.export / image.IMAGE_NAME
            pdb = self.export / image.PDB_NAME
            exe.write_bytes(self.pdb)
            pdb.write_bytes(self.exe)
            with self.assertRaisesRegex(image.ImageRefused, "image-export-pair"):
                self.plan()
            exe.write_bytes(self.exe)
            pdb.write_bytes(self.pdb)
            pdb.unlink()
            with self.assertRaisesRegex(image.ImageRefused, "image-export-pdb"):
                self.plan()

    def test_image_share_is_one_regular_exe_and_disjoint(self) -> None:
        with self.context():
            extra = self.image_root / image.PDB_NAME
            extra.write_bytes(self.pdb)
            with self.assertRaisesRegex(image.ImageRefused, "image-share-roster"):
                self.plan()
            extra.unlink()
            staged = self.image_root / image.IMAGE_NAME
            staged.unlink()
            staged.symlink_to(self.export / image.IMAGE_NAME)
            with self.assertRaisesRegex(image.ImageRefused, "image-share-exe"):
                self.plan()
            staged.unlink()
            staged.write_bytes(self.exe)
            with self.assertRaisesRegex(image.ImageRefused, "image-share-overlap"):
                self.plan(image_root=self.input)
            with self.assertRaisesRegex(image.ImageRefused, "image-share-overlap"):
                self.plan(image_root=self.output)
            with self.assertRaisesRegex(image.ImageRefused, "image-share-overlap"):
                self.plan(image_root=self.source)

    def test_invalid_uuid_and_ambiguous_host_path_refuse(self) -> None:
        with self.context():
            with self.assertRaises(image.ImageRefused):
                self.plan(run="00000000-0000-0000-0000-000000000000")
            with self.assertRaisesRegex(image.ImageRefused, "image-share-path"):
                self.plan(image_root="C:\\foreign")  # type: ignore[arg-type]
            unsafe = self.mount / "c/%USERPROFILE%/image"
            unsafe.mkdir(parents=True)
            with self.assertRaisesRegex(image.ImageRefused, "image-handoff-admission"):
                self.plan(image_root=unsafe)

    def test_recheck_refuses_index_receipt_and_staged_exe_drift(self) -> None:
        with self.context():
            plan = self.plan()
            self.index.write_bytes(b"different staged index")
            with self.assertRaises(image.ImageRefused):
                plan.recheck()
            self.index.write_bytes(b"exact staged index")
            plan = self.plan()
            self.receipt.write_bytes(self.receipt.read_bytes() + b" ")
            with self.assertRaises(image.ImageRefused):
                plan.recheck()
            self.write_record()
            plan = self.plan()
            staged = self.image_root / image.IMAGE_NAME
            staged.write_bytes(b"X" + self.exe[1:])
            with self.assertRaises(image.ImageRefused):
                plan.recheck()

    def test_late_receipt_change_is_caught_before_plan_returns(self) -> None:
        actual_read = image._held_bytes
        changed = False

        def read_then_change(path: Path, maximum: int, reason: str):
            nonlocal changed
            result = actual_read(path, maximum, reason)
            if path == self.image_root / image.IMAGE_NAME and not changed:
                changed = True
                self.receipt.write_bytes(self.receipt.read_bytes() + b" ")
            return result

        with self.context(), patch.object(image, "_held_bytes", side_effect=read_then_change):
            with self.assertRaisesRegex(image.ImageRefused, "image-bytes-changed"):
                self.plan()
        self.assertTrue(changed)


if __name__ == "__main__":
    unittest.main()
