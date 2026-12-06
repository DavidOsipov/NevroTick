# SPDX-License-Identifier: GPL-2.0-only
"""Source-only controls for the fixed B1 Sandbox share plan."""

from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

SANDBOX: Path = Path(__file__).resolve().parents[2] / "windows-sandbox"
sys.path.insert(0, str(SANDBOX))

import artwork_pri_controller as path_owner  # noqa: E402
import prestart_helper_build as helper  # noqa: E402
import prestart_helper_mapping as mapping  # noqa: E402

RUN_ID = "a29f7769-2a4c-40cd-9ee9-6679d47b85da"
SOURCE = Path(__file__).parent


class PrestartHelperMappingTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.mount = Path(self.temporary.name) / "mnt"
        self.input = self.mount / "c" / "b1" / "input"
        self.output = self.mount / "d" / "b1" / "output"
        self.source = self.input / "source"
        self.source.mkdir(parents=True)
        self.output.mkdir(parents=True)
        for name, _ in helper.SOURCE_PINS:
            shutil.copyfile(SOURCE / name, self.source / name)
        self.mountinfo = (
            f"1 0 0:1 / {self.mount}/c rw - 9p drvfs rw,aname=drvfs;path=C:\\;uid=1000\n"
            f"2 0 0:2 / {self.mount}/d rw - 9p drvfs rw,aname=drvfs;path=D:\\;uid=1000\n"
        )

    def test_fixed_source_names_are_independent_of_the_helper_roster(self) -> None:
        self.assertEqual(tuple(name for name, _ in helper.SOURCE_PINS), (
            "prestart_actor_token.cs", "prestart_observer_child.cs",
            "prestart_archive_facts.cs", "prestart_scm_window.cs",
        ))

    def plan(self, input_root: Path | None = None, output_root: Path | None = None,
             *, mountinfo: str | None = None) -> mapping.MappingPlan:
        def checked(path: Path) -> str:
            return path_owner.windows_path(
                path, mounts=self.mount,
                mountinfo=self.mountinfo if mountinfo is None else mountinfo,
            )
        with patch.object(mapping, "windows_path", side_effect=checked):
            return mapping.share_plan(RUN_ID, input_root or self.input, output_root or self.output)

    def test_exact_sources_and_empty_output_yield_only_two_fixed_shares(self) -> None:
        self.assertEqual(self.plan(), (
            ("share", "--id", RUN_ID, "--host-path", r"C:\b1\input",
             "--sandbox-path", r"C:\SandboxInput"),
            ("share", "--id", RUN_ID, "--host-path", r"D:\b1\output",
             "--sandbox-path", r"C:\SandboxOutput", "--allow-write"),
        ))

    def test_noncanonical_and_zero_run_ids_refuse(self) -> None:
        for run_id in ("", "not-a-uuid", RUN_ID.upper(), "{" + RUN_ID + "}",
                       "00000000-0000-0000-0000-000000000000", 7):
            with self.subTest(run_id=run_id), self.assertRaisesRegex(mapping.MappingRefused,
                                                                      "run-id"):
                mapping.share_plan(run_id, self.input, self.output)  # type: ignore[arg-type]

    def test_changed_missing_and_linked_source_refuse(self) -> None:
        name = helper.SOURCE_PINS[0][0]
        leaf = self.source / name
        original = leaf.read_bytes()
        leaf.write_bytes(original + b"\n// changed\n")
        with self.assertRaises(mapping.MappingRefused):
            self.plan()
        leaf.unlink()
        with self.assertRaises(mapping.MappingRefused):
            self.plan()
        leaf.symlink_to(SOURCE / name)
        with self.assertRaises(mapping.MappingRefused):
            self.plan()

    def test_extra_input_member_or_occupied_output_refuses(self) -> None:
        foreign = self.input / "guest-command.ps1"
        foreign.write_bytes(b"foreign")
        with self.assertRaisesRegex(mapping.MappingRefused, "share-roster"):
            self.plan()
        foreign.unlink()
        foreign = self.source / "fifth.cs"
        foreign.write_bytes(b"foreign")
        with self.assertRaisesRegex(mapping.MappingRefused, "share-roster"):
            self.plan()
        foreign.unlink()
        (self.output / "receipt.json").write_bytes(b"old run")
        with self.assertRaisesRegex(mapping.MappingRefused, "share-roster"):
            self.plan()

    def test_alias_unsafe_and_non_drvfs_paths_refuse(self) -> None:
        with self.assertRaisesRegex(mapping.MappingRefused, "share-overlap"):
            self.plan(output_root=self.input)
        self.output.rmdir()
        self.output.symlink_to(self.input, target_is_directory=True)
        with self.assertRaises(mapping.MappingRefused) as linked:
            self.plan()
        self.assertIsInstance(linked.exception.__cause__, path_owner.Refusal)
        self.output.unlink()
        self.output.mkdir()
        unsafe = self.mount / "d" / "%USERPROFILE%" / "output"
        unsafe.mkdir(parents=True)
        with self.assertRaises(mapping.MappingRefused) as ambiguous:
            self.plan(output_root=unsafe)
        self.assertIsInstance(ambiguous.exception.__cause__, path_owner.Refusal)
        no_d_mount = self.mountinfo.splitlines(keepends=True)[0]
        with self.assertRaises(mapping.MappingRefused) as unmounted:
            self.plan(mountinfo=no_d_mount)
        self.assertIsInstance(unmounted.exception.__cause__, path_owner.Refusal)
        nested_mount = self.mountinfo + (
            f"3 1 0:3 / {self.source} rw - tmpfs tmpfs rw\n"
        )
        with self.assertRaises(mapping.MappingRefused) as covered:
            self.plan(mountinfo=nested_mount)
        self.assertIsInstance(covered.exception.__cause__, path_owner.Refusal)
        with self.assertRaisesRegex(mapping.MappingRefused, "share-path"):
            self.plan(input_root=Path("relative"))

    def test_cyclic_path_refuses_with_the_mapping_error(self) -> None:
        loop = self.mount / "d" / "loop"
        loop.symlink_to(loop, target_is_directory=True)
        with self.assertRaisesRegex(mapping.MappingRefused, "share-path-resolution"):
            self.plan(output_root=loop)
        leaf = self.source / helper.SOURCE_PINS[0][0]
        leaf.unlink()
        leaf.symlink_to(leaf)
        with self.assertRaisesRegex(mapping.MappingRefused, "share-path-resolution"):
            self.plan()


if __name__ == "__main__":
    unittest.main()
