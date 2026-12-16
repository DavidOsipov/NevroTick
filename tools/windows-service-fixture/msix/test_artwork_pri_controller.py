# SPDX-License-Identifier: GPL-2.0-only
"""Exercise the offline host controller without starting Windows or Sandbox."""

from collections.abc import Callable
from functools import partial
from hashlib import sha256
from importlib.machinery import ModuleSpec
import importlib.util
from io import StringIO
import json
from math import inf, nextafter
import os
from pathlib import Path
import selectors
import signal
import subprocess
import sys
import tempfile
from time import monotonic, sleep
from typing import BinaryIO, Literal, TextIO
import unittest
from unittest.mock import MagicMock, patch
from contextlib import ExitStack, redirect_stderr, redirect_stdout
from xml.etree import ElementTree as ET

import prepare_payload as stage


SOURCE: Path = Path(__file__).resolve().parents[2] / "windows-sandbox" / "artwork_pri_controller.py"
SPEC: ModuleSpec | None = importlib.util.spec_from_file_location("artwork_pri_controller", SOURCE)
assert SPEC is not None and SPEC.loader is not None
host = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(host)
RUN_ID: str = "a29f7769-2a4c-40cd-9ee9-6679d47b85da"
FOREIGN_ID: str = "b831e5b0-7962-4d4b-9daa-1bc3989aeb6b"


class FakeCli:
    """A finite host-control transcript with no native process."""

    def __init__(self, output: Path, *, busy: bool = False, guest_exit: int = 0,
                 timeout_exec: bool = False, export: bool = True) -> None:
        self.output: Path = output
        self.busy: bool = busy
        self.guest_exit: int = guest_exit
        self.timeout_exec: bool = timeout_exec
        self.export: bool = export
        self.calls: list[tuple[str, ...]] = []
        self.lists: int = 0

    def __call__(self, _cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
        self.calls.append(args)
        if timeout <= 0 or timeout > host.TOTAL_SECONDS:
            raise AssertionError("unbounded native call")
        if args == ("--version",):
            return 0, b"Windows Sandbox 0.8.114.0\n", b""
        if args == ("list", "--raw"):
            self.lists += 1
            visible: bool = self.busy if self.lists == 1 else self.lists == 2
            members: list[dict[str, str]] = [{"Id": RUN_ID}] if visible else []
            return 0, json.dumps({"WindowsSandboxEnvironments": members}).encode(), b""
        if args[0] == "start":
            return 0, json.dumps({"Id": RUN_ID}).encode(), b""
        if args[0] == "connect":
            return 0, b"", b""
        if args[0] == "exec":
            if self.timeout_exec:
                raise subprocess.TimeoutExpired(args, timeout)
            if "-Command" in args[6]:
                (self.output / "preflight.txt").write_bytes(b"MachinePolicy Undefined\nEffective=Restricted;ParseErrors=0")
                return 0, b'{"ExitCode":0}', b""
            if self.export and self.guest_exit == 0:
                for name in host.ARTIFACT_LIMITS:
                    (self.output / name).write_bytes(b"fixture")
                (self.output / "guest.json").write_bytes(json.dumps({"run_id": RUN_ID, "status": "passed"}).encode())
            return 0, json.dumps({"ExitCode": self.guest_exit}).encode(), b""
        if args[0] == "stop":
            return 0, b"", b""
        raise AssertionError("unexpected host control")


class LifecycleCli(FakeCli):
    """Model inventory by attempted start/stop effects rather than list count."""

    def __init__(self, output: Path, *, start_fault: str | None = None,
                 stop_fault: str | None = None,
                 live_ids: tuple[str, ...] = (RUN_ID,),
                 final_ids: tuple[str, ...] = (),
                 final_payload: bytes | None = None) -> None:
        super().__init__(output)
        self.start_fault: str | None = start_fault
        self.stop_fault: str | None = stop_fault
        self.live_ids: tuple[str, ...] = live_ids
        self.final_ids: tuple[str, ...] = final_ids
        self.final_payload: bytes | None = final_payload
        self.start_attempted: bool = False
        self.stop_attempted: bool = False

    def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
        if args == ("list", "--raw"):
            self.calls.append(args)
            if timeout <= 0 or timeout > host.TOTAL_SECONDS:
                raise AssertionError("unbounded inventory call")
            if self.stop_attempted and self.final_payload is not None:
                return 0, self.final_payload, b""
            members: tuple[str, ...] = (
                self.final_ids if self.stop_attempted else
                self.live_ids if self.start_attempted else ()
            )
            return 0, json.dumps({"WindowsSandboxEnvironments": [
                {"Id": member} for member in members
            ]}).encode(), b""
        if args[0] == "start":
            self.start_attempted = True
            if self.start_fault is not None:
                self.calls.append(args)
                if self.start_fault == "timeout":
                    raise subprocess.TimeoutExpired(args, timeout)
                return 1, b"", b"synthetic start failure"
        if args[0] == "stop":
            self.stop_attempted = True
            if self.stop_fault is not None:
                self.calls.append(args)
                if self.stop_fault == "timeout":
                    raise subprocess.TimeoutExpired(args, timeout)
                return 1, b"", b"synthetic stop failure"
        return super().__call__(cli, args, timeout)


class ControllerTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary: tempfile.TemporaryDirectory[str] = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root: Path = Path(self.temporary.name)
        self.output: Path = self.root / "output"
        self.receipt: Path = self.root / "receipt"
        self.export: Path = self.receipt / "guest-output"
        self.output.mkdir()
        self.receipt.mkdir()

    def run_fake(
        self, fake: Callable[[Path, tuple[str, ...], float], tuple[int, bytes, bytes]],
        *, closing_pin: str = "a" * 64, clock: Callable[[], float] = monotonic,
    ) -> host.HostReport:
        """Use the supplied CLI and elapsed clock with a controlled closing input digest."""
        with patch.object(host, "input_fingerprint", return_value=closing_pin):
            return host.run(Path("/unused/wsb.exe"), self.root / "input", self.output,
                            self.receipt, RUN_ID, b"fixed configuration", "a" * 64, invoke=fake, clock=clock)

    def test_template_preserves_offline_profile_and_separate_shares(self) -> None:
        xml: bytes = host.config_xml(r"C:\a&b\input", r"D:\lab\output")
        root: ET.Element = ET.fromstring(xml)
        self.assertEqual(root.findtext("Networking"), "Disable")
        self.assertEqual(root.findtext("ProtectedClient"), "Enable")
        self.assertIsNone(root.find("LogonCommand"))
        folders: ET.Element = root.find("MappedFolders")
        self.assertEqual([node.findtext("HostFolder") for node in folders],
                         [r"C:\a&b\input", r"D:\lab\output"])
        self.assertEqual([node.findtext("ReadOnly") for node in folders], ["true", "false"])
        changed: Path = self.root / "changed.wsb"
        changed.write_bytes(host.TEMPLATE.read_bytes().replace(b"<Networking>Disable", b"<Networking>Enable"))
        with self.assertRaisesRegex(host.Refusal, "template-profile"):
            host.config_xml(r"C:\input", r"C:\output", template=changed)
        changed.write_bytes(host.TEMPLATE.read_bytes().replace(
            b"<Networking>Disable</Networking>",
            b"<Networking>Disable</Networking><Networking>Enable</Networking>"))
        with self.assertRaisesRegex(host.Refusal, "template-shape"):
            host.config_xml(r"C:\input", r"C:\output", template=changed)
        changed.write_bytes(host.TEMPLATE.read_bytes().replace(
            b"<ReadOnly>true</ReadOnly>",
            b"<ReadOnly>true</ReadOnly><ReadOnly>false</ReadOnly>"))
        with self.assertRaisesRegex(host.Refusal, "template-share"):
            host.config_xml(r"C:\input", r"C:\output", template=changed)

    def test_mounted_path_and_link_refusal(self) -> None:
        mount: Path = self.root / "mnt"
        leaf: Path = mount / "c" / "lab" / "input"
        leaf.mkdir(parents=True)
        drvfs: str = f"1 0 0:1 / {mount}/c rw - 9p drvfs rw,aname=drvfs;path=C:\\;uid=1000\n"
        self.assertEqual(host.windows_path(leaf, mounts=mount, mountinfo=drvfs), r"C:\lab\input")
        fake_mount: str = f"1 0 0:1 / {mount}/c rw - ext4 disk rw\n"
        with self.assertRaisesRegex(host.Refusal, "mapped-path-mount"):
            host.windows_path(leaf, mounts=mount, mountinfo=fake_mount)
        (mount / "d").mkdir()
        linked: Path = mount / "d" / "input"
        linked.symlink_to(leaf, target_is_directory=True)
        with self.assertRaisesRegex(host.Refusal, "mapped-path-link"):
            host.windows_path(linked, mounts=mount, mountinfo=drvfs)

    def test_mapped_path_refuses_expansion_and_covering_mount(self) -> None:
        mount: Path = self.root / "mnt"
        leaf: Path = mount / "c" / "lab" / "input"
        leaf.mkdir(parents=True)
        root_mount: str = f"1 0 0:1 / {mount}/c rw - 9p drvfs rw,aname=drvfs;path=C:\\;uid=1000\n"
        self.assertEqual(host.windows_path(leaf, mounts=mount, mountinfo=root_mount), r"C:\lab\input")
        ordinary: Path = mount / "c" / "lab" / "space & amp"
        ordinary.mkdir()
        self.assertEqual(host.windows_path(ordinary, mounts=mount, mountinfo=root_mount),
                         r"C:\lab\space & amp")
        name: str
        for name in ("%TEMP%", "CON", "NUL.txt", "trailing.", "trailing "):
            with self.subTest(name=name):
                ambiguous: Path = mount / "c" / "lab" / name
                ambiguous.mkdir()
                with self.assertRaisesRegex(host.Refusal, "mapped-path-ambiguous"):
                    host.windows_path(ambiguous, mounts=mount, mountinfo=root_mount)
        covering: str = root_mount + f"2 1 0:2 / {leaf.parent} rw - tmpfs tmpfs rw\n"
        with self.assertRaisesRegex(host.Refusal, "mapped-path-mount"):
            host.windows_path(leaf, mounts=mount, mountinfo=covering)
        sibling: str = root_mount + f"2 1 0:2 / {mount}/c/other rw - tmpfs tmpfs rw\n"
        self.assertEqual(host.windows_path(leaf, mounts=mount, mountinfo=sibling), r"C:\lab\input")
        duplicate_root: str = root_mount + root_mount.replace("1 0 0:1", "3 1 0:3")
        with self.assertRaisesRegex(host.Refusal, "mapped-path-mount"):
            host.windows_path(leaf, mounts=mount, mountinfo=duplicate_root)
        spaced: Path = ordinary / "input"
        spaced.mkdir()
        encoded_point: str = str(ordinary).replace(" ", r"\040")
        escaped_covering: str = root_mount + f"4 1 0:4 / {encoded_point} rw - tmpfs tmpfs rw\n"
        with self.assertRaisesRegex(host.Refusal, "mapped-path-mount"):
            host.windows_path(spaced, mounts=mount, mountinfo=escaped_covering)

    def test_mapping_refusal_in_main_precedes_cli_and_writable_output(self) -> None:
        mount: Path = self.root / "mnt"
        source: Path = mount / "c" / "lab" / "input"
        ambiguous: Path = mount / "c" / "lab" / "%TEMP%"
        output: Path = mount / "c" / "output"
        ambiguous_output: Path = mount / "c" / "%USERPROFILE%"
        for directory in (source, ambiguous, output, ambiguous_output):
            directory.mkdir(parents=True)
        root_mount: str = f"1 0 0:1 / {mount}/c rw - 9p drvfs rw,aname=drvfs;path=C:\\;uid=1000\n"
        original: Callable[..., str] = host.windows_path
        case: str
        for case in ("variable-input", "variable-output", "nested-input", "nested-output"):
            with self.subTest(case=case):
                selected_source: Path = ambiguous if case == "variable-input" else source
                selected_output: Path = ambiguous_output if case == "variable-output" else output
                covering_point: Path = source.parent if case == "nested-input" else output
                table: str = root_mount if case.startswith("variable") else (
                    root_mount + f"2 1 0:2 / {covering_point} rw - tmpfs tmpfs rw\n"
                )

                def mapped(path: Path) -> str:
                    return original(path, mounts=mount, mountinfo=table)

                receipt: Path = self.root / "mapping-receipt"
                argv: list[str] = [
                    "artwork_pri_controller.py", "--wsb-cli", "/unused/wsb.exe",
                    "--host-input", str(selected_source), "--host-output", str(selected_output),
                    "--receipt-dir", str(receipt), "--run-id", RUN_ID,
                ]
                native: MagicMock = MagicMock()
                with (patch.object(sys, "argv", argv),
                      patch.object(host, "admitted_alias", return_value=Path("/unused/wsb.exe")),
                      patch.object(host, "windows_path", side_effect=mapped),
                      patch.object(host, "input_fingerprint", side_effect=AssertionError("premature input read")),
                      patch.object(host, "native", native),
                      redirect_stdout(StringIO()), redirect_stderr(StringIO())):
                    self.assertEqual(host.main(), 1)
                native.assert_not_called()
                self.assertFalse(receipt.exists())
                self.assertEqual(list(output.iterdir()), [])
                self.assertEqual(list(ambiguous_output.iterdir()), [])

    def test_receipt_parent_must_be_existing_nonlinked_and_outside_shares(self) -> None:
        input_root: Path = self.root / "input"
        input_root.mkdir()
        safe: Path = self.root / "safe"
        safe.mkdir()
        host.receipt_parent(safe / "run", input_root, self.output)
        with self.assertRaisesRegex(host.Refusal, "receipt-parent"):
            host.receipt_parent(stage.ROOT / "run", input_root, self.output)
        with self.assertRaisesRegex(host.Refusal, "receipt-parent"):
            host.receipt_parent(self.output / "run", input_root, self.output)
        linked: Path = self.root / "linked"
        linked.symlink_to(self.output, target_is_directory=True)
        with self.assertRaisesRegex(host.Refusal, "receipt-parent"):
            host.receipt_parent(linked / "run", input_root, self.output)
        with self.assertRaises(FileNotFoundError):
            host.receipt_parent(self.root / "absent" / "run", input_root, self.output)
        mounted: Path = self.root / "mounted"
        other_drive: Path = mounted / "e"
        other_drive.mkdir(parents=True)
        with self.assertRaisesRegex(host.Refusal, "receipt-parent"):
            host.receipt_parent(other_drive / "run", input_root, self.output,
                                mounted_root=mounted)

    def test_same_named_cli_outside_registered_alias_location_refuses(self) -> None:
        users: Path = self.root / "Users"
        actual: Path = users / "person" / "AppData" / "Local" / "Microsoft" / "WindowsApps" / "wsb.exe"
        actual.parent.mkdir(parents=True)
        actual.write_bytes(b"alias")
        self.assertEqual(host.admitted_alias(actual, users_root=users), actual)
        wrong: Path = users / "person" / "Downloads" / "WindowsApps" / "wsb.exe"
        wrong.parent.mkdir(parents=True)
        wrong.write_bytes(b"lookalike")
        with self.assertRaisesRegex(host.Refusal, "cli-path"):
            host.admitted_alias(wrong, users_root=users)
        linked: Path = users / "other" / "AppData" / "Local" / "Microsoft" / "WindowsApps" / "wsb.exe"
        linked.parent.mkdir(parents=True)
        linked.symlink_to(actual)
        with self.assertRaisesRegex(host.Refusal, "cli-path"):
            host.admitted_alias(linked, users_root=users)

    def test_exact_staged_input_bookends_and_tampering(self) -> None:
        staged: Path = self.root / "staged"
        assets: Path = staged / "project" / "Assets"
        assets.mkdir(parents=True)
        tools: Path = staged / "tools"
        tools.mkdir()
        names: list[str] = ["Square44x44Logo.targetsize-16_altform-unplated.png"]
        names.extend(f"Asset-{index:02d}.png" for index in range(50))
        files: dict[str, bytes] = {"priconfig.xml": b"config", "tools/makepri.exe": b"tool"}
        for name in names:
            files["project/Assets/" + name] = name.encode()
        for name, data in files.items():
            (staged / name).write_bytes(data)
        script: bytes = b"guest source"
        (staged / "artwork-pri-lab.ps1").write_bytes(script)
        rows: dict[str, dict[str, object]] = {
            name: {"bytes": len(data), "sha256": sha256(data).hexdigest()} for name, data in files.items()
        }
        manifest: bytes = json.dumps({"files": rows}, sort_keys=True).encode()
        (staged / "input-set.json").write_bytes(manifest)
        with (patch.object(host, "CONFIG_SHA256", sha256(b"config").hexdigest()),
              patch.object(host, "MAKEPRI_SHA256", sha256(b"tool").hexdigest())):
            pin: str = host.input_fingerprint(staged, manifest_pin=sha256(manifest).hexdigest(),
                                              script_pin=sha256(script).hexdigest())
            self.assertEqual(len(pin), 64)
            (assets / names[0]).write_bytes(b"different")
            with self.assertRaisesRegex(host.Refusal, "input-member-pin"):
                host.input_fingerprint(staged, manifest_pin=sha256(manifest).hexdigest(),
                                       script_pin=sha256(script).hexdigest())
            (assets / names[0]).write_bytes(files["project/Assets/" + names[0]])
            (assets / "extra.png").write_bytes(b"extra")
            with self.assertRaisesRegex(host.Refusal, "directory-roster"):
                host.input_fingerprint(staged, manifest_pin=sha256(manifest).hexdigest(),
                                       script_pin=sha256(script).hexdigest())

    def test_healthy_dispatch_is_bounded_and_retires_before_status(self) -> None:
        fake: FakeCli = FakeCli(self.output)
        report: dict = self.run_fake(fake)
        self.assertEqual(report["status"], "native-dispatch-observed")
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertEqual([args[0] for args in fake.calls],
                         ["--version", "list", "start", "list", "connect", "exec", "exec", "stop", "list"])
        self.assertIn("--run-as", fake.calls[6])
        self.assertIn("ExistingLogin", fake.calls[6])
        self.assertEqual(len(report["calls"]), 9)
        self.assertTrue((self.receipt / "preflight.txt").exists())
        self.assertEqual(report["guest_report_sha256"], sha256((self.output / "guest.json").read_bytes()).hexdigest())

    def test_private_export_preserves_original_bytes_only_after_retirement(self) -> None:
        """The consumer can still read all 15 exact files after disposal of a writable share."""
        expected: dict[str, bytes] = {
            f"{prefix}.{suffix}": f"{prefix}:{suffix}".encode("ascii") + b"\x00\xff"
            for prefix in ("complete", "omitted") for suffix in ("pri", "xml", "index.xml")
        }
        for label in ("complete-new", "complete-dump", "omitted-new", "omitted-dump"):
            expected[label + ".stdout"] = label.encode("ascii")
            expected[label + ".stderr"] = b""
        expected["guest.json"] = json.dumps({"status": "passed", "run_id": RUN_ID}, indent=2).encode() + b"\n"
        self.output.chmod(0o777)
        fake: FakeCli = FakeCli(self.output)
        original_close: Callable[[int], None] = host.close_output

        def invoke(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
            self.assertFalse(self.export.exists())
            result: tuple[int, bytes, bytes] = fake(cli, args, timeout)
            if args[0] == "exec" and "-File" in args[6]:
                for name, data in expected.items():
                    (self.output / name).write_bytes(data)
            return result

        def check_close(descriptor: int) -> None:
            original_close(descriptor)
            self.assertFalse(self.export.exists())
            self.assertEqual([args[0] for args in fake.calls][-2:], ["stop", "list"])
            for path in self.output.iterdir():
                path.unlink()
            self.output.rmdir()

        with patch.object(host, "close_output", side_effect=check_close):
            report: host.HostReport = self.run_fake(invoke)
        self.assertEqual(report["status"], "native-dispatch-observed")
        self.assertEqual(report["guest_report_sha256"], sha256(expected["guest.json"]).hexdigest())
        self.assertTrue(self.export.is_dir())
        self.assertEqual(self.export.stat().st_mode & 0o077, 0)
        self.assertEqual({leaf.name: leaf.read_bytes() for leaf in self.export.iterdir()}, expected)

    def test_late_leaf_change_in_same_directory_withholds_entire_export(self) -> None:
        """A terminal report pin alone cannot confirm the other leaves through cleanup."""
        for when, leaf, replacement in (
            ("stop", "complete.pri", b"changed"),
            ("list", "omitted-dump.stdout", b"changed"),
            ("list", "guest.json", json.dumps({"status": "passed", "run_id": RUN_ID}).encode()),
        ):
            with self.subTest(when=when, leaf=leaf):
                fake: LifecycleCli = LifecycleCli(self.output)

                def invoke(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                    result: tuple[int, bytes, bytes] = fake(cli, args, timeout)
                    if fake.stop_attempted and args[0] == when:
                        (self.output / leaf).write_bytes(replacement)
                    return result

                try:
                    report: host.HostReport = self.run_fake(invoke)
                    self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
                    self.assertEqual(report["status"], "incomplete")
                    self.assertEqual(report["failure"], "guest-output-changed")
                    self.assertFalse(self.export.exists())
                finally:
                    for path in self.output.iterdir():
                        path.unlink()

    def test_preexisting_private_export_is_never_replaced(self) -> None:
        self.export.mkdir()
        marker: Path = self.export / "existing"
        marker.write_bytes(b"prior run")
        report: host.HostReport = self.run_fake(FakeCli(self.output))
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "guest-output-publication-failed")
        self.assertNotIn("guest_output_cleanup_failure", report)
        self.assertEqual(list(self.export.iterdir()), [marker])
        self.assertEqual(marker.read_bytes(), b"prior run")

    def test_failed_write_and_failed_cleanup_are_both_recorded_without_paths(self) -> None:
        """The failed publication has no final name, but a private sibling may remain."""
        with (
            patch.object(stage, "_write_payload", side_effect=OSError("private-write-marker")),
            patch.object(stage, "_remove_staging", side_effect=OSError("private-cleanup-marker")),
        ):
            report: host.HostReport = self.run_main(FakeCli(self.output), 1)
        receipt: Path = self.root / "fresh-receipt"
        self.assertFalse((receipt / "guest-output").exists())
        self.assertEqual(len([p for p in receipt.iterdir() if p.is_dir()]), 1)
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "guest-output-publication-failed")
        self.assertEqual(report.get("guest_output_cleanup_failure"), "guest-output-cleanup-unconfirmed")
        self.assertNotIn("private-write-marker", json.dumps(report))
        self.assertNotIn("private-cleanup-marker", json.dumps(report))

    def test_failed_staging_open_and_removal_warn_before_any_payload_write(self) -> None:
        original_open = os.open

        def fail_staging_open(path, flags, mode=0o777, *, dir_fd=None):
            if isinstance(path, str) and path.startswith(".nevrotick-metadata-") and dir_fd is not None:
                raise OSError("private-open-marker")
            return original_open(path, flags, mode, dir_fd=dir_fd)

        with (
            patch.object(os, "open", fail_staging_open),
            patch.object(os, "supports_dir_fd", os.supports_dir_fd | {fail_staging_open}),
            patch.object(os, "rmdir", side_effect=OSError("private-removal-marker")) as remove,
        ):
            report: host.HostReport = self.run_main(FakeCli(self.output), 1)
        receipt: Path = self.root / "fresh-receipt"
        self.assertFalse((receipt / "guest-output").exists())
        leftover, = [p for p in receipt.iterdir() if p.is_dir()]
        self.assertEqual(list(leftover.iterdir()), [])
        remove.assert_called_once()
        self.assertEqual(remove.call_args.args, (leftover.name,))
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "guest-output-publication-failed")
        self.assertEqual(report.get("guest_output_cleanup_failure"), "guest-output-cleanup-unconfirmed")
        self.assertNotIn("private-open-marker", json.dumps(report))
        self.assertNotIn("private-removal-marker", json.dumps(report))

    def test_close_failure_after_export_keeps_uncertainty_and_cleanup_warning(self) -> None:
        original = os.close

        def close_with_fault(descriptor: int) -> None:
            committed: bool = self.export.exists() and os.path.samestat(os.fstat(descriptor), self.export.stat())
            original(descriptor)
            if committed:
                raise OSError("private-close-marker")

        with patch.object(os, "close", close_with_fault):
            report: host.HostReport = self.run_fake(FakeCli(self.output))
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "guest-output-publication-uncertain")
        self.assertEqual(report.get("guest_output_cleanup_failure"), "guest-output-cleanup-unconfirmed")
        self.assertNotIn("private-close-marker", json.dumps(report))
        self.assertEqual({p.name: p.read_bytes() for p in self.export.iterdir()},
                         {p.name: p.read_bytes() for p in self.output.iterdir()})

    def test_uncertain_export_after_rename_keeps_tree_for_reconciliation(self) -> None:
        """Fail the actual publisher's final parent check after the private tree is visible."""
        with patch.object(stage, "_parent_unchanged", side_effect=[None, OSError("final bookend")]):
            report: host.HostReport = self.run_main(FakeCli(self.output), 3)
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "guest-output-publication-uncertain")
        export: Path = self.root / "fresh-receipt" / "guest-output"
        self.assertEqual({leaf.name: leaf.read_bytes() for leaf in export.iterdir()},
                         {leaf.name: leaf.read_bytes() for leaf in self.output.iterdir()})

    def test_failed_host_record_after_export_requires_reconciliation(self) -> None:
        """A missing host record must not make a published export look safe to retry."""
        fake: FakeCli = FakeCli(self.output)
        original = Path.write_text

        def fail_host(path: Path, text: str, *, encoding: str) -> int:
            if path.name == "host.json":
                raise OSError("failed host record")
            return original(path, text, encoding=encoding)

        error = StringIO()
        with patch.object(Path, "write_text", fail_host), redirect_stderr(error):
            self.invoke_main(fake, 3)
        self.assertIn("unconfirmed", error.getvalue())
        directory: Path = self.root / "fresh-receipt"
        self.assertFalse((directory / "host.json").exists())
        self.assertEqual({p.name: p.read_bytes() for p in (directory / "guest-output").iterdir()},
                         {p.name: p.read_bytes() for p in self.output.iterdir()})

    def assert_optional_summary(self, stream: TextIO | None) -> None:
        """An unavailable console cannot invalidate a complete private host record."""
        with redirect_stdout(stream), redirect_stderr(StringIO()):
            self.invoke_main(FakeCli(self.output), 0)
        receipt: Path = self.root / "fresh-receipt"
        report: dict = json.loads((receipt / "host.json").read_bytes())
        self.assertEqual(report["status"], "native-dispatch-observed")
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertEqual(len(list((receipt / "guest-output").iterdir())), 15)

    def test_short_host_record_requires_reconciliation(self) -> None:
        original = Path.write_text

        def write_short(path: Path, text: str, *, encoding: str) -> int:
            return original(path, text[:-2] if path.name == "host.json" else text, encoding=encoding)

        # Losing the diagnostic stream too cannot hide an uncertain export.
        closed = StringIO()
        closed.close()
        with patch.object(Path, "write_text", write_short), redirect_stderr(closed), redirect_stdout(StringIO()):
            self.invoke_main(FakeCli(self.output), 3)
        receipt: Path = self.root / "fresh-receipt"
        self.assertEqual(len(list((receipt / "guest-output").iterdir())), 15)
        with self.assertRaises(json.JSONDecodeError):
            json.loads((receipt / "host.json").read_bytes())

    def test_controller_summary_can_be_missing(self) -> None:
        self.assert_optional_summary(None)

    def test_controller_summary_can_be_closed(self) -> None:
        stream = StringIO()
        stream.close()
        self.assert_optional_summary(stream)

    def test_broken_summary_pipe_leaves_nothing_for_shutdown_to_flush(self) -> None:
        """A second flush, including close at shutdown, must not change a successful exit."""
        reader, writer = os.pipe()
        os.close(reader)
        with os.fdopen(writer, "w", encoding="utf-8") as stream, patch.object(sys, "__stdout__", stream):
            self.assert_optional_summary(stream)
            stream.flush()

    def test_controller_summary_reaches_original_stream(self) -> None:
        target = self.root / "summary"
        with target.open("w", encoding="utf-8") as stream, patch.object(sys, "__stdout__", stream):
            self.assert_optional_summary(stream)
        expected = {"receipt_dir": str(self.root / "fresh-receipt"), "status": "native-dispatch-observed"}
        self.assertEqual(target.read_text(encoding="utf-8"), json.dumps(expected, sort_keys=True) + "\n")

    def test_controller_summary_flush_failure_keeps_host_record(self) -> None:
        class BrokenStream(StringIO):
            def flush(self) -> None:
                raise BrokenPipeError("summary reader closed")

        self.assert_optional_summary(BrokenStream())

    def test_ambiguous_guest_report_cannot_publish_a_private_copy(self) -> None:
        fake: FakeCli = FakeCli(self.output)

        def invoke(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
            result: tuple[int, bytes, bytes] = fake(cli, args, timeout)
            if args[0] == "exec" and "-File" in args[6]:
                (self.output / "guest.json").write_bytes(
                    b'{"run_id":"' + RUN_ID.encode() + b'","status":"incomplete","status":"passed"}'
                )
            return result

        report: host.HostReport = self.run_fake(invoke)
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "delivery-duplicate-json-key")
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertFalse(self.export.exists())

    def test_retirement_deadline_precedes_publication(self) -> None:
        timeline: list[float] = [0.0]
        original_close: Callable[[int], None] = host.close_output

        def late_close(descriptor: int) -> None:
            original_close(descriptor)
            timeline[0] = 240.0

        with (patch.object(host, "close_output", side_effect=late_close),
              patch.object(host, "input_fingerprint", return_value="a" * 64)):
            report: host.HostReport = host.run(
                Path("/unused/wsb.exe"), self.root / "input", self.output, self.receipt, RUN_ID,
                b"fixed configuration", "a" * 64, invoke=FakeCli(self.output), clock=lambda: timeline[0],
            )
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "whole-run-deadline")
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertFalse(self.export.exists())

    def test_deadline_at_return_of_each_owned_control(self) -> None:
        """A timely result alone can advance the operation, even with time left in its phase."""
        order: list[str] = ["--version", "list", "start", "list", "connect", "exec", "exec", "stop", "list"]
        ordinal: int
        allowance: int
        at: float
        for ordinal, allowance in enumerate((10, 20, 45, 20, 45, 30, 100, 20, 10)):
            cutoff: float = 32.0 + allowance
            for at in (nextafter(cutoff, -inf), cutoff, nextafter(cutoff, inf)):
                with self.subTest(ordinal=ordinal, at=at), tempfile.TemporaryDirectory(dir=self.root) as name:
                    receipt: Path = Path(name) / "receipt"
                    receipt.mkdir()
                    output: Path = Path(name) / "output"
                    output.mkdir()
                    fake: LifecycleCli = LifecycleCli(output)
                    now: float = 32.0

                    def invoke(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                        nonlocal now
                        result: tuple[int, bytes, bytes] = fake(cli, args, timeout)
                        if len(fake.calls) == ordinal + 1:
                            self.assertEqual(timeout, allowance)
                            now = at
                        return result

                    with patch.object(host, "input_fingerprint", return_value="a" * 64):
                        report: host.HostReport = host.run(
                            Path("/unused/wsb.exe"), self.root / "input", output, receipt, RUN_ID,
                            b"fixed configuration", "a" * 64, invoke=invoke, clock=lambda: now,
                        )
                    row: host.CallRecord = report["calls"][ordinal]
                    self.assertEqual(row["exit_code"], 0)
                    raw: bytes = (receipt / f"{ordinal:02d}.stdout.raw").read_bytes()
                    self.assertEqual(row["stdout_sha256"], sha256(raw).hexdigest())
                    timely: bool = at < cutoff
                    self.assertEqual(report["status"], "native-dispatch-observed" if timely else "incomplete")
                    self.assertEqual((receipt / "guest-output").exists(), timely)
                    if timely:
                        self.assertNotIn("deadline_failure", row)
                    else:
                        if ordinal == 7:
                            self.assertEqual(report["stop_failure"], "control-deadline")
                        elif ordinal == 8:
                            self.assertEqual(report["inventory_failure"], "control-deadline")
                        else:
                            self.assertEqual(report["failure"], "control-deadline")
                        self.assertEqual(row["deadline_failure"], "control-deadline")
                    expected: list[str] = order if timely or ordinal >= 7 else order[:ordinal + 1]
                    if not timely and 2 <= ordinal < 7:
                        expected = expected + ["stop", "list"]
                    self.assertEqual([args[0] for args in fake.calls], expected)
                    self.assertEqual(report["stop_confirmed"], timely or (ordinal >= 2 and ordinal != 7))
                    self.assertEqual(report["final_inventory_empty"], timely or 2 <= ordinal < 8)

    def test_deadline_before_start_does_not_claim_the_id(self) -> None:
        """The inventory was timely but its decoding consumed the last instant before Start."""
        now: float = 0.0
        fake: LifecycleCli = LifecycleCli(self.output)
        decode: Callable[[bytes], set[str]] = host.ids

        def delayed_inventory(raw: bytes) -> set[str]:
            nonlocal now
            result: set[str] = decode(raw)
            now = 210.0
            return result

        with patch.object(host, "ids", delayed_inventory):
            report: host.HostReport = self.run_fake(fake, clock=lambda: now)
        self.assertEqual(report["failure"], "whole-run-deadline")
        self.assertEqual(fake.calls, [("--version",), ("list", "--raw")])
        self.assertFalse(report["stop_confirmed"] or report["final_inventory_empty"] or self.export.exists())

    def test_deadline_during_capture_keeps_original_exit_and_owned_cleanup(self) -> None:
        """Delay the actual Start stream receipt beyond the main phase, independently of invocation."""
        now: float = 0.0
        write: Callable[[Path, bytes], int] = Path.write_bytes

        def late_capture(path: Path, data: bytes) -> int:
            nonlocal now
            written: int = write(path, data)
            if path.name == "02.stderr.raw":
                now = 210.0
            return written

        fault: str | None
        for fault in (None, "exit"):
            with self.subTest(fault=fault), patch.object(Path, "write_bytes", late_capture):
                now = 0.0
                fake: LifecycleCli = LifecycleCli(self.output, start_fault=fault)
                report: host.HostReport = self.run_fake(fake, clock=lambda: now)
                self.assertEqual(report["failure"], "control-exit" if fault else "whole-run-deadline")
                self.assertEqual(report["calls"][2]["exit_code"], 1 if fault else 0)
                self.assertEqual(report["calls"][2].get("deadline_failure"), "whole-run-deadline")
                self.assertEqual(fake.calls[3:], [("stop", "--id", RUN_ID, "--raw"), ("list", "--raw")])
                self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
                self.assertFalse(self.export.exists())

    def test_deadline_after_rename_just_before_cutoff(self) -> None:
        self.assert_export_cutoff(nextafter(240.0, -inf), 0)

    def test_deadline_after_rename_at_cutoff(self) -> None:
        self.assert_export_cutoff(240.0, 1)

    def test_deadline_after_rename_over_cutoff(self) -> None:
        self.assert_export_cutoff(nextafter(240.0, inf), 1)

    def test_deadline_after_rename_with_short_host_acknowledgement(self) -> None:
        self.assert_export_cutoff(240.0, 3, short=True)

    def test_deadline_clips_invocation_after_slow_preflight_capture(self) -> None:
        """Raw retention costs phase time, but does not retroactively extend the invocation."""
        now: float = 0.0
        write: Callable[[Path, bytes], int] = Path.write_bytes
        fake: LifecycleCli = LifecycleCli(self.output)

        def slow_capture(path: Path, data: bytes) -> int:
            nonlocal now
            if path.name == "05.stdout.raw":
                now = 209.0
            return write(path, data)

        def invoke(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
            nonlocal now
            result: tuple[int, bytes, bytes] = fake(cli, args, timeout)
            if args[0] == "exec" and "-File" in args[6]:
                self.assertEqual(timeout, 1.0)
                now = 210.0
            return result

        with patch.object(Path, "write_bytes", slow_capture):
            report: host.HostReport = self.run_fake(invoke, clock=lambda: now)
        self.assertEqual(report["failure"], "whole-run-deadline")
        self.assertNotIn("deadline_failure", report["calls"][5])
        self.assertEqual(report["calls"][6]["deadline_failure"], "whole-run-deadline")
        self.assertIsNone(report["guest_report_sha256"])
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertFalse(self.export.exists())

    def test_deadline_during_input_bookend_still_retires_without_export(self) -> None:
        """A late filesystem operation can consume the whole window after a timely guest result."""
        now: float = 0.0
        fake: LifecycleCli = LifecycleCli(self.output)

        def late_input(_path: Path) -> str:
            nonlocal now
            now = 241.0
            return "a" * 64

        with patch.object(host, "input_fingerprint", late_input):
            report: host.HostReport = host.run(
                Path("/unused/wsb.exe"), self.root / "input", self.output, self.receipt, RUN_ID,
                b"fixed configuration", "a" * 64, invoke=fake, clock=lambda: now,
            )
        self.assertEqual(report["failure"], "whole-run-deadline")
        self.assertEqual(report["guest_report_sha256"], sha256((self.output / "guest.json").read_bytes()).hexdigest())
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertFalse(self.export.exists())

    def assert_export_cutoff(self, at: float, status: int, *, short: bool = False) -> None:
        """Drive the actual CLI and compare the visible files and persisted outcome."""
        now: float = 0.0
        receipt: Path = self.root / "fresh-receipt"
        export: Path = receipt / "guest-output"
        original: Callable[[Path, int], None] = stage._parent_unchanged
        write: Callable[..., int] = Path.write_text

        def bookend(parent: Path, descriptor: int) -> None:
            nonlocal now
            original(parent, descriptor)
            if export.exists():
                now = at

        def retain(path: Path, text: str, *, encoding: str) -> int:
            return write(path, text[:1] if short else text, encoding=encoding)

        error: StringIO = StringIO()
        with (patch.object(host, "run", partial(host.run, clock=lambda: now)),
              patch.object(stage, "_parent_unchanged", bookend), patch.object(Path, "write_text", retain),
              redirect_stdout(StringIO()), redirect_stderr(error)):
            self.invoke_main(LifecycleCli(self.output), status)
        self.assertEqual(now, at)
        self.assertEqual({p.name: p.read_bytes() for p in export.iterdir()},
                         {p.name: p.read_bytes() for p in self.output.iterdir()})
        if short:
            self.assertEqual((receipt / "host.json").read_bytes(), b"{")
            self.assertIn("unconfirmed", error.getvalue())
            return
        report: host.HostReport = json.loads((receipt / "host.json").read_bytes())
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertEqual(report["status"], "incomplete" if status else "native-dispatch-observed")
        self.assertEqual(report["failure"], "guest-output-published-late" if status else None)

    def test_busy_inventory_never_starts_or_stops_foreign_guest(self) -> None:
        fake: FakeCli = FakeCli(self.output, busy=True)
        report: dict = self.run_fake(fake)
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "inventory-occupied")
        self.assertEqual([args[0] for args in fake.calls], ["--version", "list"])

    def test_start_failure_or_timeout_after_possible_creation_stops_owned_id(self) -> None:
        fault: str
        for fault in ("exit", "timeout"):
            with self.subTest(fault=fault):
                fake: LifecycleCli = LifecycleCli(self.output, start_fault=fault)
                report: host.HostReport = self.run_fake(fake)
                self.assertEqual(report["status"], "incomplete")
                if fault == "exit":
                    self.assertEqual(report["failure"], "control-exit")
                else:
                    self.assertIn("timed out", str(report["failure"]))
                self.assertEqual([args[0] for args in fake.calls],
                                 ["--version", "list", "start", "stop", "list"])
                self.assertEqual(fake.calls[-2], ("stop", "--id", RUN_ID, "--raw"))
                self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])

    def test_stop_failure_or_timeout_never_publishes_dispatch_success(self) -> None:
        fault: str
        for fault in ("exit", "timeout"):
            with self.subTest(fault=fault):
                # A failed stop may leave the guest live, or report failure after
                # the effect; both outcomes remain incomplete.
                final_ids: tuple[str, ...] = (RUN_ID,) if fault == "exit" else ()
                fake: LifecycleCli = LifecycleCli(self.output, stop_fault=fault, final_ids=final_ids)
                report: host.HostReport = self.run_fake(fake)
                self.assertEqual(report["status"], "incomplete")
                self.assertIsNone(report["failure"])
                self.assertFalse(report["stop_confirmed"])
                self.assertFalse(self.export.exists())
                self.assertEqual(report["final_inventory_empty"], not final_ids)
                self.assertEqual(fake.calls[-2], ("stop", "--id", RUN_ID, "--raw"))
                self.assertIn("control-exit" if fault == "exit" else "timed out",
                              str(report["stop_failure"]))
                self.assertNotIn("control_cleanup_failure", report)
                path: Path
                for path in self.output.iterdir():
                    path.unlink()

    def test_final_inventory_malformed_or_nonempty_refuses_completion(self) -> None:
        variant: str
        for variant in ("malformed", "owned", "foreign", "unwrapped"):
            with self.subTest(variant=variant):
                fake: LifecycleCli = LifecycleCli(
                    self.output,
                    final_payload={"malformed": b"{", "unwrapped": b"[]"}.get(variant),
                    final_ids=(RUN_ID,) if variant == "owned" else
                    (FOREIGN_ID,) if variant == "foreign" else (),
                )
                report: host.HostReport = self.run_fake(fake)
                self.assertEqual(report["status"], "incomplete")
                self.assertIsNone(report["failure"])
                self.assertTrue(report["stop_confirmed"])
                self.assertFalse(report["final_inventory_empty"])
                self.assertFalse(self.export.exists())
                self.assertEqual(fake.calls[-2], ("stop", "--id", RUN_ID, "--raw"))
                if variant in ("malformed", "unwrapped"):
                    self.assertIn("inventory_failure", report)
                self.assertNotIn("control_cleanup_failure", report)
                path: Path
                for path in self.output.iterdir():
                    path.unlink()

    def test_contradictory_final_inventory_cannot_authorize_export(self) -> None:
        """The escaped second key would otherwise hide a still-visible instance."""
        raw: bytes = (
            b'{"WindowsSandboxEnvironments":[{"Id":"' + RUN_ID.encode()
            + br'"}],"WindowsSandboxEnviron\u006dents":[]}'
        )
        fake = LifecycleCli(self.output, final_payload=raw)
        report: host.HostReport = self.run_main(fake, 1)
        receipt: Path = self.root / "fresh-receipt"
        self.assertEqual((receipt / "08.stdout.raw").read_bytes(), raw)
        self.assertEqual(report["status"], "incomplete")
        self.assertTrue(report["stop_confirmed"])
        self.assertFalse(report["final_inventory_empty"])
        self.assertIn("inventory_failure", report)
        self.assertEqual(len(list(self.output.iterdir())), 15)
        self.assertFalse((receipt / "guest-output").exists())

    def assert_duplicate_result_refused(self, operation: str, raw: bytes) -> None:
        fake = LifecycleCli(self.output)

        def dispatch(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
            result = fake(cli, args, timeout)
            if args[0] == operation and (operation == "start" or "-File" in args[6]):
                return 0, raw, b""
            return result

        report: host.HostReport = self.run_fake(dispatch)
        self.assertEqual(report["status"], "incomplete")
        self.assertIn("duplicate", str(report["failure"]))
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertEqual(fake.calls[-2], ("stop", "--id", RUN_ID, "--raw"))
        if operation == "start":
            self.assertNotIn("connect", [call[0] for call in fake.calls])
        self.assertFalse(self.export.exists())

    def test_contradictory_start_ids_cannot_authorize_connection(self) -> None:
        self.assert_duplicate_result_refused(
            "start", b'{"Id":"' + FOREIGN_ID.encode() + b'","Id":"' + RUN_ID.encode() + b'"}',
        )

    def test_contradictory_guest_exit_cannot_authorize_export(self) -> None:
        self.assert_duplicate_result_refused("exec", br'{"ExitCode":1,"Exit\u0043ode":0}')

    def test_foreign_instance_after_start_stops_only_owned_id(self) -> None:
        fake: LifecycleCli = LifecycleCli(
            self.output, live_ids=(RUN_ID, FOREIGN_ID), final_ids=(FOREIGN_ID,),
        )
        report: host.HostReport = self.run_fake(fake)
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "live-id")
        self.assertTrue(report["stop_confirmed"])
        self.assertFalse(report["final_inventory_empty"])
        self.assertEqual([args[0] for args in fake.calls],
                         ["--version", "list", "start", "list", "stop", "list"])
        self.assertEqual([args for args in fake.calls if args[0] == "stop"],
                         [("stop", "--id", RUN_ID, "--raw")])

    def test_post_dispatch_input_bookend_mismatch_retires_owned_id(self) -> None:
        fake: LifecycleCli = LifecycleCli(self.output)
        report: host.HostReport = self.run_fake(fake, closing_pin="b" * 64)
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "input-bookend")
        self.assertFalse(self.export.exists())
        self.assertEqual(report["guest_report_sha256"],
                         sha256((self.output / "guest.json").read_bytes()).hexdigest())
        self.assertEqual([args[0] for args in fake.calls][-4:], ["exec", "exec", "stop", "list"])
        self.assertEqual(fake.calls[-2], ("stop", "--id", RUN_ID, "--raw"))
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])

    def test_guest_failure_and_timeout_still_stop_owned_guest(self) -> None:
        for fake in (FakeCli(self.output, guest_exit=42), FakeCli(self.output, timeout_exec=True)):
            with self.subTest(timeout=fake.timeout_exec):
                report: dict = self.run_fake(fake)
                self.assertEqual(report["status"], "incomplete")
                self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
                self.assertEqual([args[0] for args in fake.calls][-2:], ["stop", "list"])
                for path in self.output.iterdir():
                    path.unlink()

    def test_missing_guest_output_cannot_be_reported_as_success(self) -> None:
        fake: FakeCli = FakeCli(self.output, export=False)
        report: dict = self.run_fake(fake)
        self.assertEqual(report["status"], "incomplete")
        self.assertTrue(report["stop_confirmed"])
        self.assertEqual([args[0] for args in fake.calls][-2:], ["stop", "list"])

    def test_replaced_output_mapping_refuses_after_guest_export(self) -> None:
        moved: Path = self.root / "moved-output"

        class ReplacingCli(FakeCli):
            def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                result: tuple[int, bytes, bytes] = super().__call__(cli, args, timeout)
                if args[0] == "exec" and "-File" in args[6]:
                    self.output.rename(moved)
                    self.output.symlink_to(moved, target_is_directory=True)
                return result

        fake: ReplacingCli = ReplacingCli(self.output)
        report: dict[str, object] = self.run_fake(fake)
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "output-mapping-changed")
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])

    def test_late_output_replacement_preserves_first_failure(self) -> None:
        moved: Path = self.root / "moved-after-stop"

        class LateReplacingCli(FakeCli):
            def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                result: tuple[int, bytes, bytes] = super().__call__(cli, args, timeout)
                if args[0] == "stop":
                    self.output.rename(moved)
                    self.output.symlink_to(moved, target_is_directory=True)
                return result

        guest_exit: int
        for guest_exit in (0, 42):
            with self.subTest(guest_exit=guest_exit):
                fake: LateReplacingCli = LateReplacingCli(self.output, guest_exit=guest_exit)
                report: dict[str, object] = self.run_fake(fake)
                self.assertEqual(report["status"], "incomplete")
                self.assertEqual(report["failure"], None if guest_exit == 0 else "guest-exit")
                self.assertEqual(report["output_mapping_failure"], "output-mapping-changed")
                self.assertFalse(self.export.exists())
                self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
                self.output.unlink()
                moved.rename(self.output)
                path: Path
                for path in self.output.iterdir():
                    path.unlink()

    def test_output_directory_close_failure_cannot_pass(self) -> None:
        actual_close: Callable[[int], None] = host.close_output

        def close_then_fail(descriptor: int) -> None:
            actual_close(descriptor)
            raise OSError("synthetic-output-close-failure")

        fake: FakeCli = FakeCli(self.output)
        with patch.object(host, "close_output", side_effect=close_then_fail):
            report: dict[str, object] = self.run_fake(fake)
        self.assertEqual(report["status"], "incomplete")
        self.assertIsNone(report["failure"])
        self.assertEqual(report["output_close_failure"], "synthetic-output-close-failure")
        self.assertFalse(self.export.exists())
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])

    def assert_completed_version(
        self, exit_code: int, *, fail_close: bool, failure: str | None, fail_capture: bool = False,
    ) -> None:
        """Observe one local child through run, with only subsequent guest calls simulated."""
        fake: FakeCli = FakeCli(self.output)
        stdout: bytes = b"Windows Sandbox 0.8.114.0\r\n"
        stderr: bytes = b"fixture-stderr\x00\xff"
        script: str = (
            "import sys; sys.stdout.buffer.write(b'Windows Sandbox 0.8.114.0\\r\\n'); "
            "sys.stderr.buffer.write(b'fixture-stderr\\x00\\xff'); sys.exit(int(sys.argv[1]))"
        )
        actual_close: Callable[[selectors.BaseSelector], None] = selectors.DefaultSelector.close
        closes: int = 0

        def close_selector(selector: selectors.BaseSelector) -> None:
            """Release the real selector once before simulating a lost acknowledgement."""
            nonlocal closes
            actual_close(selector)
            closes += 1
            if fail_close:
                raise OSError("private-selector-close-detail")

        def invoke(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
            """Pass the completed local version call directly to the host, including failures."""
            if args != ("--version",):
                return fake(cli, args, timeout)
            with patch.object(selectors.DefaultSelector, "close", close_selector):
                return host.native(
                    Path(sys.executable), ("-I", "-B", "-c", script, str(exit_code)), timeout,
                )

        if fail_capture:
            (self.receipt / "00.stdout.raw").mkdir()
        report: host.HostReport = self.run_fake(invoke)
        self.assertEqual(closes, 1)
        self.assertNotIn("private-selector-close-detail", json.dumps(report))
        self.assertEqual(report["failure"], failure)
        if failure is None:
            self.assertEqual(report["status"], "native-dispatch-observed")
            self.assertTrue(self.export.is_dir())
        else:
            self.assertEqual(report["status"], "incomplete")
            self.assertEqual(fake.calls, [])
            self.assertFalse(self.export.exists())
            self.assertEqual(len(report["calls"]), 1)
        expected: dict[str, object] = {
            "args": ["--version"], "exit_code": exit_code,
            "stdout_sha256": sha256(stdout).hexdigest(), "stderr_sha256": sha256(stderr).hexdigest(),
        }
        if fail_close:
            expected["cleanup_failures"] = ["selector-close"]
        if fail_capture:
            expected["capture_failure"] = "control-capture-unconfirmed"
            self.assertTrue((self.receipt / "00.stdout.raw").is_dir())
        else:
            self.assertEqual((self.receipt / "00.stdout.raw").read_bytes(), stdout)
        self.assertEqual(json.loads(json.dumps(report))["calls"][0], expected)
        self.assertIs(type(report["calls"][0]["exit_code"]), int)
        self.assertEqual((self.receipt / "00.stderr.raw").read_bytes(), stderr)
        if fail_close and exit_code != 0:
            self.assertEqual(report.get("control_cleanup_failure"), "control-cleanup-unconfirmed")
        elif not fail_close:
            self.assertNotIn("control_cleanup_failure", report)

    def test_completed_version_success_allows_dispatch(self) -> None:
        self.assert_completed_version(0, fail_close=False, failure=None)

    def test_completed_version_nonzero_stops_dispatch(self) -> None:
        self.assert_completed_version(17, fail_close=False, failure="control-exit")

    def test_completed_version_cleanup_failure_stops_dispatch(self) -> None:
        self.assert_completed_version(0, fail_close=True, failure="control-cleanup-unconfirmed")

    def test_completed_version_nonzero_survives_cleanup_failure(self) -> None:
        self.assert_completed_version(17, fail_close=True, failure="control-exit")

    def test_completed_version_keeps_exit_on_cleanup_and_capture_failures(self) -> None:
        self.assert_completed_version(17, fail_close=True, failure="control-exit", fail_capture=True)

    def test_completed_start_capture_failure_does_not_reuse_ordinal_for_stop(self) -> None:
        (self.receipt / "02.stderr.raw").mkdir()
        # The failed start skips the live inventory. Only Stop identifies the final list.
        fake: LifecycleCli = LifecycleCli(self.output)
        report: host.HostReport = self.run_fake(fake)
        self.assertEqual(report["failure"], "control-capture-unconfirmed")
        self.assertEqual(report["status"], "incomplete")
        self.assertFalse(self.export.exists())
        self.assertEqual([row["args"][0] for row in report["calls"]],
                         ["--version", "list", "start", "stop", "list"])
        self.assertEqual(report["calls"][2]["capture_failure"], "control-capture-unconfirmed")
        self.assertNotIn("capture_failure", report["calls"][3])
        self.assertEqual(json.loads((self.receipt / "02.stdout.raw").read_bytes()), {"Id": RUN_ID})
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])

    def test_native_primary_and_cleanup_failure_both_reach_host_report(self) -> None:
        def failed_control(_cli: Path, _args: tuple[str, ...], _timeout: float) -> tuple[int, bytes, bytes]:
            error: ValueError = host.Refusal("control-output-limit")
            error.add_note("control-cleanup-unconfirmed")
            raise error

        with patch.object(host, "input_fingerprint", return_value="a" * 64):
            report: dict[str, object] = host.run(
                Path("/unused/wsb.exe"), self.root / "input", self.output, self.receipt,
                RUN_ID, b"fixed configuration", "a" * 64, invoke=failed_control,
            )
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "control-output-limit")
        self.assertEqual(report["control_cleanup_failure"], "control-cleanup-unconfirmed")
        self.assertFalse(report["stop_confirmed"])

    def assert_cleanup_ordinal(self, failure: Literal["start", "stop"] | None) -> None:
        """Move a lost selector acknowledgement between otherwise identical failed calls."""
        native: Callable[[Path, tuple[str, ...], float], tuple[int, bytes, bytes]] = host.native
        close: Callable[[selectors.BaseSelector], None] = selectors.DefaultSelector.close
        released: list[str] = []
        child: str = "import os; os.write(1,b'out'); os.write(2,b'err'); raise SystemExit(17)"

        class FailedPair(LifecycleCli):
            def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                """Keep the inventory transitions but collect both local children with native."""
                result: tuple[int, bytes, bytes] = super().__call__(cli, args, timeout)
                if args[0] not in ("start", "stop"):
                    return result

                def release(selector: selectors.BaseSelector) -> None:
                    """Release exactly once before reporting the selected failure."""
                    close(selector)
                    released.append(args[0])
                    if args[0] == failure:
                        raise OSError("private-selector-detail")

                with patch.object(selectors.DefaultSelector, "close", release):
                    return native(Path(sys.executable), ("-I", "-B", "-c", child), timeout)

        fake: FailedPair = FailedPair(self.output)
        report: host.HostReport = self.run_main(fake, 1)
        directory: Path = self.root / "fresh-receipt"
        self.assertEqual(released, ["start", "stop"])
        self.assertEqual([row["args"][0] for row in report["calls"]], ["--version", "list", "start", "stop", "list"])
        self.assertEqual(fake.calls[-2:], [("stop", "--id", RUN_ID, "--raw"), ("list", "--raw")])
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "control-exit")
        self.assertEqual(report["stop_failure"], "control-exit")
        self.assertFalse(report["stop_confirmed"])
        self.assertTrue(report["final_inventory_empty"])
        self.assertFalse((directory / "guest-output").exists())
        self.assertNotIn("private-selector-detail", json.dumps(report))
        if failure is None:
            self.assertNotIn("control_cleanup_failure", report)
        else:
            self.assertEqual(report["control_cleanup_failure"], "control-cleanup-unconfirmed")
        index: int
        row: host.CallRecord
        for index, row in enumerate(report["calls"]):
            if index in (2, 3):
                self.assertEqual(row["exit_code"], 17)
                self.assertEqual(row["stdout_sha256"], sha256(b"out").hexdigest())
                self.assertEqual(row["stderr_sha256"], sha256(b"err").hexdigest())
                self.assertEqual((directory / f"{index:02d}.stdout.raw").read_bytes(), b"out")
                self.assertEqual((directory / f"{index:02d}.stderr.raw").read_bytes(), b"err")
            if row["args"][0] == failure:
                self.assertEqual(row.get("cleanup_failures"), ["selector-close"])
            else:
                self.assertNotIn("cleanup_failures", row)

    def test_cleanup_ordinal_start(self) -> None:
        self.assert_cleanup_ordinal("start")

    def test_cleanup_ordinal_stop(self) -> None:
        self.assert_cleanup_ordinal("stop")

    def test_cleanup_ordinal_clean(self) -> None:
        self.assert_cleanup_ordinal(None)

    def assert_retirement_cleanup_failure(self, operation: Literal["stop", "list"]) -> None:
        """Check the private host record after a control and its cleanup both fail."""
        class FailedRetirement(LifecycleCli):
            def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                result: tuple[int, bytes, bytes] = super().__call__(cli, args, timeout)
                if self.stop_attempted and args[0] == operation:
                    error: ValueError = host.Refusal("control-output-limit")
                    error.add_note("private-cleanup-detail")
                    error.add_note("control-cleanup-unconfirmed")
                    raise error
                return result

        fake: FailedRetirement = FailedRetirement(self.output)
        report: host.HostReport = self.run_main(fake, 1)
        self.assertEqual(report["status"], "incomplete")
        self.assertIsNone(report["failure"])
        self.assertEqual(fake.calls[-2:], [("stop", "--id", RUN_ID, "--raw"), ("list", "--raw")])
        self.assertEqual(report["stop_confirmed"], operation != "stop")
        self.assertEqual(report["final_inventory_empty"], operation != "list")
        if operation == "stop":
            self.assertEqual(report["stop_failure"], "control-output-limit")
            self.assertNotIn("inventory_failure", report)
        else:
            self.assertEqual(report["inventory_failure"], "control-output-limit")
            self.assertNotIn("stop_failure", report)
        self.assertEqual(report["guest_report_sha256"], sha256((self.output / "guest.json").read_bytes()).hexdigest())
        self.assertFalse((self.root / "fresh-receipt" / "guest-output").exists())
        self.assertNotIn("private-cleanup-detail", json.dumps(report))
        self.assertEqual(report.get("control_cleanup_failure"), "control-cleanup-unconfirmed")

    def test_stop_failure_keeps_control_cleanup_warning(self) -> None:
        self.assert_retirement_cleanup_failure("stop")

    def test_final_inventory_failure_keeps_control_cleanup_warning(self) -> None:
        self.assert_retirement_cleanup_failure("list")

    def test_linked_or_oversized_guest_leaf_refuses_before_readback(self) -> None:
        changed: str
        for changed in ("symlink", "oversize", "hardlink"):
            with self.subTest(changed=changed):
                class ChangedLeafCli(FakeCli):
                    def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                        result: tuple[int, bytes, bytes] = super().__call__(cli, args, timeout)
                        if args[0] == "exec" and "-File" in args[6]:
                            leaf: Path = self.output / "complete.pri"
                            leaf.unlink()
                            if changed == "symlink":
                                leaf.symlink_to("omitted.pri")
                            elif changed == "hardlink":
                                leaf.hardlink_to(self.output / "omitted.pri")
                            else:
                                leaf.write_bytes(b"x" * (host.ARTIFACT_LIMITS["complete.pri"] + 1))
                        return result

                fake: ChangedLeafCli = ChangedLeafCli(self.output)
                report: dict[str, object] = self.run_fake(fake)
                self.assertEqual(report["status"], "incomplete")
                self.assertEqual(report["failure"],
                                 "output-member-kind" if changed == "symlink" else "file-kind-or-size")
                self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
                self.assertFalse(self.export.exists())
                path: Path
                for path in self.output.iterdir():
                    path.unlink()

    def test_regular_to_fifo_output_substitution_refuses_without_blocking(self) -> None:
        original: Callable[[int, str, int], bytes] = host.read_output_member
        leaf: Path = self.output / "complete.pri"

        def substitute(descriptor: int, name: str, limit: int) -> bytes:
            if name == "complete.pri":
                leaf.unlink()
                os.mkfifo(leaf)
            return original(descriptor, name, limit)

        fake: FakeCli = FakeCli(self.output)
        started: float = monotonic()
        with patch.object(host, "read_output_member", side_effect=substitute):
            report: dict[str, object] = self.run_fake(fake)
        self.assertLess(monotonic() - started, 1.0)
        self.assertEqual(report["status"], "incomplete")
        self.assertEqual(report["failure"], "file-kind-or-size")
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])

    def test_regular_input_read_fifo_and_same_mtime_append_refusal(self) -> None:
        regular: Path = self.root / "regular"
        regular.write_bytes(b"pinned")
        self.assertEqual(host.read_file(regular, 16), b"pinned")
        changed: Path = self.root / "changed"
        changed.write_bytes(b"original")
        fixed_mtime_ns: int = 1_000_000_000_123_456_789
        os.utime(changed, ns=(fixed_mtime_ns, fixed_mtime_ns))
        original_read: Callable[[int, int], bytes] = os.read
        appended: list[bool] = [False]

        def append_after_initial_read(descriptor: int, count: int) -> bytes:
            data: bytes = original_read(descriptor, count)
            if not appended[0]:
                appended[0] = True
                stream: BinaryIO
                with changed.open("ab") as stream:
                    stream.write(b"later")
                os.utime(changed, ns=(fixed_mtime_ns, fixed_mtime_ns))
            return data

        with patch.object(host.os, "read", side_effect=append_after_initial_read):
            with self.assertRaisesRegex(host.Refusal, "file-changed"):
                host.read_file(changed, 16)
        self.assertTrue(appended[0])
        self.assertEqual(changed.read_bytes(), b"originallater")
        self.assertEqual(changed.stat().st_mtime_ns, fixed_mtime_ns)
        fifo: Path = self.root / "input-fifo"
        os.mkfifo(fifo)
        started: float = monotonic()
        with self.assertRaisesRegex(host.Refusal, "file-kind-or-size"):
            host.read_file(fifo, 16)
        self.assertLess(monotonic() - started, 1.0)

    def test_bookend_overrun_still_attempts_bounded_owned_stop(self) -> None:
        timeline: list[float] = [0.0]

        class OverrunCli(FakeCli):
            def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                result: tuple[int, bytes, bytes] = super().__call__(cli, args, timeout)
                if args[0] == "exec" and "-File" in args[6]:
                    timeline[0] = 241.0
                return result

        fake: OverrunCli = OverrunCli(self.output)
        with patch.object(host, "input_fingerprint", return_value="a" * 64):
            report: dict = host.run(Path("/unused/wsb.exe"), self.root / "input", self.output,
                                    self.receipt, RUN_ID, b"fixed configuration", "a" * 64,
                                    invoke=fake, clock=lambda: timeline[0])
        self.assertEqual(report["failure"], "whole-run-deadline")
        self.assertEqual(report["status"], "incomplete")
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertEqual([args[0] for args in fake.calls][-2:], ["stop", "list"])

    def test_deep_guest_json_stops_owner_and_records_incomplete_host_result(self) -> None:
        deep: bytes = b"[" * 10000 + b"0" + b"]" * 10000

        class DeepGuestCli(FakeCli):
            def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                if args[0] == "exec" and "-File" in args[6]:
                    self.calls.append(args)
                    return 0, deep, b""
                return super().__call__(cli, args, timeout)

        report: host.HostReport = self.run_main(DeepGuestCli(self.output), 1)
        self.assertEqual(report["status"], "incomplete")
        self.assertIn("maximum recursion depth", str(report["failure"]))
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])

    def run_main(self, fake: FakeCli, expected_exit: int) -> host.HostReport:
        """Drive the real CLI with a synthetic control channel and inspect its persisted report."""
        with redirect_stdout(StringIO()):
            self.invoke_main(fake, expected_exit)
        return json.loads((self.root / "fresh-receipt" / "host.json").read_bytes())

    def invoke_main(self, fake: FakeCli, expected_exit: int) -> None:
        """Exercise the host CLI through owned retirement even if the host record cannot be written."""
        argv: list[str] = [
            "artwork_pri_controller.py", "--wsb-cli", "/unused/wsb.exe",
            "--host-input", str(self.root / "input"), "--host-output", str(self.output),
            "--receipt-dir", str(self.root / "fresh-receipt"), "--run-id", RUN_ID,
        ]
        with (patch.object(sys, "argv", argv),
              patch.object(host, "admitted_alias", return_value=Path("/unused/wsb.exe")),
              patch.object(host, "windows_path", side_effect=[r"C:\lab\input", r"D:\lab\output"]),
              patch.object(host, "input_fingerprint", return_value="a" * 64),
              patch.object(host, "config_xml", return_value=b"fixed configuration"),
              patch.object(host, "native", fake)):
            self.assertEqual(host.main(), expected_exit)
        self.assertEqual([args[0] for args in fake.calls][-2:], ["stop", "list"])

    def assert_interrupted_writer(
        self, operation: Literal["start", "stop", "list"], exit_code: int,
    ) -> None:
        """Let the original exit while only its descendant retains the stdout writer."""
        native: Callable[[Path, tuple[str, ...], float], tuple[int, bytes, bytes]] = host.native
        script: str = (
            "import os, subprocess, sys; "
            "os.write(1, sys.argv[1].encode()); os.write(2, b'private-marker\\x00\\xff'); "
            "child = subprocess.Popen([sys.executable, '-I', '-c', 'import time; time.sleep(6)'], "
            "stderr=subprocess.DEVNULL); os._exit(int(sys.argv[2]))"
        )
        prefix: bytes = {
            "start": json.dumps({"Id": RUN_ID}).encode(),
            "stop": b"",
            "list": b'{"WindowsSandboxEnvironments":[]}',
        }[operation]

        class HeldWriter(LifecycleCli):
            def __call__(self, cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                """Run only the selected phase locally, preserving the simulated guest lifecycle."""
                result: tuple[int, bytes, bytes] = super().__call__(cli, args, timeout)
                if args[0] == operation and (operation != "list" or self.stop_attempted):
                    return native(Path(sys.executable), ("-I", "-B", "-c", script, prefix.decode(),
                                                         str(exit_code)), min(timeout, 0.75))
                return result

        fake: HeldWriter = HeldWriter(self.output)
        report: host.HostReport = self.run_main(fake, 1)
        directory: Path = self.root / "fresh-receipt"
        expected: list[str] = ["--version", "list", "start"]
        if operation != "start":
            expected.extend(["list", "connect", "exec", "exec"])
        expected.extend(["stop", "list"])
        self.assertEqual([args[0] for args in fake.calls], expected)
        self.assertEqual([row["args"][0] for row in report["calls"]], expected)
        self.assertEqual(fake.calls[-2], ("stop", "--id", RUN_ID, "--raw"))
        self.assertEqual(report["schema_version"], 1)
        self.assertEqual(report["status"], "incomplete")
        self.assertFalse((directory / "guest-output").exists())
        self.assertEqual(report["stop_confirmed"], operation != "stop")
        self.assertEqual(report["final_inventory_empty"], operation != "list")
        if operation != "start":
            self.assertEqual(report["guest_report_sha256"],
                             sha256((self.output / "guest.json").read_bytes()).hexdigest())
        failure: str | None = {"start": report["failure"], "stop": report.get("stop_failure"),
                               "list": report.get("inventory_failure")}[operation]
        self.assertEqual(failure, "control-timeout")
        self.assertNotIn("private-marker", json.dumps(report))
        index: int = {"start": 2, "stop": 7, "list": 8}[operation]
        row: host.CallRecord = report["calls"][index]
        self.assertEqual(row["args"], list(fake.calls[index]))
        self.assertEqual(row["exit_code"], exit_code)
        self.assertIs(type(row["exit_code"]), int)
        self.assertEqual(row["interruption"], "control-timeout")
        self.assertIs(row["stdout_eof"], False)
        self.assertIs(row["stderr_eof"], True)
        self.assertNotIn("capture_failure", row)
        self.assertEqual((directory / f"{index:02d}.stdout.raw").read_bytes(), prefix)
        self.assertEqual(row["stdout_sha256"], sha256(prefix).hexdigest())
        self.assertEqual((directory / f"{index:02d}.stderr.raw").read_bytes(), b"private-marker\x00\xff")
        self.assertEqual(row["stderr_sha256"], sha256(b"private-marker\x00\xff").hexdigest())
        if operation == "start":
            self.assertEqual((directory / "03.stdout.raw").read_bytes(), b"")
            self.assertEqual((directory / "04.stdout.raw").read_bytes(), b'{"WindowsSandboxEnvironments": []}')

    def test_interrupted_start_keeps_exit_before_owned_retirement(self) -> None:
        self.assert_interrupted_writer("start", 0)

    def test_interrupted_start_keeps_nonzero_original_exit(self) -> None:
        self.assert_interrupted_writer("start", 17)

    def test_interrupted_stop_cannot_confirm_retirement(self) -> None:
        self.assert_interrupted_writer("stop", 0)

    def test_interrupted_inventory_cannot_authorize_publication(self) -> None:
        self.assert_interrupted_writer("list", 0)

    def test_interrupted_stream_limits_keep_only_bounded_prefixes(self) -> None:
        """The extra byte detects overflow but is never included in retained bytes."""
        script: str = (
            "import os,sys,time; n=int(sys.argv[2]); "
            "os.write(int(sys.argv[1]), b'Windows Sandbox 0.8.114.0'.ljust(n, b'x')); "
            "time.sleep(5 if n > 65536 else 0)"
        )
        for stream, fd, size in (("stdout", 1, 65535), ("stdout", 1, 65536),
                                 ("stdout", 1, 65537), ("stderr", 2, 65537)):
            with self.subTest(stream=stream, size=size):
                self.receipt = self.root / f"result-{fd}-{size}"
                self.receipt.mkdir()
                self.output = self.root / f"output-{fd}-{size}"
                self.output.mkdir()
                fake: FakeCli = FakeCli(self.output)

                def invoke(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                    """Only the version command writes a boundary-sized stream."""
                    if args == ("--version",):
                        return host.native(Path(sys.executable), ("-I", "-B", "-c", script, str(fd),
                                                                 str(size)), timeout)
                    return fake(cli, args, timeout)

                report: host.HostReport = self.run_fake(invoke)
                over: bool = size > 65536
                self.assertEqual(report["status"], "incomplete" if over else "native-dispatch-observed")
                self.assertEqual(report["failure"], "control-output-limit" if over else None)
                self.assertEqual((self.receipt / "guest-output").exists(), not over)
                self.assertEqual(len(report["calls"]), 1 if over else 9)
                row: host.CallRecord = report["calls"][0]
                raw: bytes = b"Windows Sandbox 0.8.114.0".ljust(min(size, 65536), b"x")
                self.assertEqual((self.receipt / f"00.{stream}.raw").read_bytes(), raw)
                self.assertEqual(row["stdout_sha256" if fd == 1 else "stderr_sha256"], sha256(raw).hexdigest())
                if over:
                    self.assertEqual(fake.calls, [])
                    self.assertEqual(row["exit_code"], -signal.SIGKILL)
                    self.assertEqual(row["interruption"], "control-output-limit")
                    self.assertEqual(row["overflow_stream"], stream)
                    self.assertIs(row["stdout_eof"], False)
                    self.assertIs(row["stderr_eof"], False)
                else:
                    self.assertEqual(row["exit_code"], 0)
                    self.assertNotIn("interruption", row)

    def test_interrupted_wait_after_both_eofs_is_not_a_completed_call(self) -> None:
        """A child can close both pipes and remain alive past the cutoff."""
        script: str = "import os,time; os.close(1); os.close(2); time.sleep(6)"

        def invoke(_cli: Path, _args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
            return host.native(Path(sys.executable), ("-I", "-B", "-c", script), min(timeout, 0.75))

        report: host.HostReport = self.run_fake(invoke)
        self.assertEqual(report["failure"], "control-timeout")
        self.assertEqual(len(report["calls"]), 1)
        row: host.CallRecord = report["calls"][0]
        self.assertEqual(row["exit_code"], -signal.SIGKILL)
        self.assertIs(row["stdout_eof"], True)
        self.assertIs(row["stderr_eof"], True)
        self.assertFalse(self.export.exists())

    def test_interrupted_selector_with_unknown_wait_and_lost_raw_write(self) -> None:
        """Refuse independent collection, wait and storage failures without inventing an exit."""
        children: list[subprocess.Popen[bytes]] = []
        original_wait: Callable[..., int] = subprocess.Popen.wait
        selected: selectors.BaseSelector = selectors.DefaultSelector()
        select: Callable[..., list[tuple[selectors.SelectorKey, int]]] = selected.select
        observed: bool = False

        def fail_after_output(timeout: float) -> list[tuple[selectors.SelectorKey, int]]:
            nonlocal observed
            if observed:
                raise OSError("private-selector-detail")
            events: list[tuple[selectors.SelectorKey, int]] = select(timeout)
            observed = bool(events)
            return events

        def refuse_wait(process: subprocess.Popen[bytes], timeout: float) -> int:
            children.append(process)
            raise subprocess.TimeoutExpired("private-wait-detail", timeout)

        def invoke(_cli: Path, _args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
            script: str = "import os,time; os.write(1,b'partial'); time.sleep(6)"
            with (patch.object(host.selectors, "DefaultSelector", return_value=selected),
                  patch.object(selected, "select", side_effect=fail_after_output),
                  patch.object(subprocess.Popen, "wait", refuse_wait)):
                return host.native(Path(sys.executable), ("-I", "-B", "-c", script), timeout)

        (self.receipt / "00.stderr.raw").mkdir()
        try:
            report: host.HostReport = self.run_fake(invoke)
            self.assertTrue(observed)
            self.assertEqual(len(children), 1)
            self.assertEqual(report["failure"], "control-collection-failed")
            self.assertEqual(report["control_cleanup_failure"], "control-cleanup-unconfirmed")
            self.assertNotIn("private-", json.dumps(report))
            self.assertEqual(len(report["calls"]), 1)
            row: host.CallRecord = report["calls"][0]
            self.assertIsNone(row["exit_code"])
            self.assertEqual(row["interruption"], "control-collection-failed")
            self.assertEqual(row["capture_failure"], "control-capture-unconfirmed")
            self.assertIs(row["stdout_eof"], False)
            self.assertIs(row["stderr_eof"], False)
            self.assertEqual((self.receipt / "00.stdout.raw").read_bytes(), b"partial")
            self.assertEqual(row["stderr_sha256"], sha256(b"").hexdigest())
            self.assertFalse(self.export.exists())
            self.assertEqual(row.get("cleanup_failures"), ["child-wait"])
        finally:
            for child in children:
                self.assertEqual(original_wait(child, timeout=2), -signal.SIGKILL)

    def test_interrupted_cleanup_records_only_failed_operations_in_order(self) -> None:
        """Lose acknowledgements after the real operations, with a separate primary error."""
        send: Callable[[int, int], None] = os.killpg
        wait: Callable[..., int] = subprocess.Popen.wait
        order: tuple[str, ...] = ("group-signal", "child-wait", "selector-close", "stdout-close", "stderr-close")
        stack: ExitStack
        failed: tuple[str, ...]
        for failed in ((), ("group-signal",), ("stdout-close",), ("stderr-close",), order):
            with self.subTest(failed=failed), ExitStack() as stack:
                self.receipt = self.root / ("case-" + "-".join(failed))
                self.receipt.mkdir()
                selected: selectors.BaseSelector = selectors.DefaultSelector()
                completed: list[str] = []

                def acknowledge(name: str) -> None:
                    """Record actual completion before injecting a redacted failure."""
                    completed.append(name)
                    if name in failed:
                        raise OSError("private-cleanup-" + name)

                def signal_group(pid: int, sig: int) -> None:
                    send(pid, sig)
                    acknowledge("group-signal")

                def wait_for_child(process: subprocess.Popen[bytes], timeout: float) -> int:
                    """Intercept the original pipes after reaping and before closing them."""
                    code: int = wait(process, timeout=timeout)
                    self.assertIsNotNone(process.stdout)
                    self.assertIsNotNone(process.stderr)
                    stack.enter_context(patch.object(process.stdout, "close", partial(
                        release, process.stdout.close, "stdout-close",
                    )))
                    stack.enter_context(patch.object(process.stderr, "close", partial(
                        release, process.stderr.close, "stderr-close",
                    )))
                    acknowledge("child-wait")
                    return code

                def release(close: Callable[[], None], name: str) -> None:
                    close()
                    acknowledge(name)

                def invoke(_cli: Path, _args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
                    """Use the real group signal and wait while keeping the child bounded."""
                    script: str = "import time; time.sleep(6)"
                    with (patch.object(host.selectors, "DefaultSelector", return_value=selected),
                          patch.object(selected, "select", side_effect=OSError("private-interruption")),
                          patch.object(selected, "close", partial(release, selected.close, "selector-close")),
                          patch.object(os, "killpg", signal_group),
                          patch.object(subprocess.Popen, "wait", wait_for_child)):
                        return host.native(Path(sys.executable), ("-I", "-B", "-c", script), timeout)

                report: host.HostReport = self.run_fake(invoke)
                self.assertEqual(completed, list(order))
                self.assertEqual(report["failure"], "control-collection-failed")
                self.assertEqual(report["status"], "incomplete")
                self.assertNotIn("private-", json.dumps(report))
                self.assertEqual(len(report["calls"]), 1)
                row: host.CallRecord = report["calls"][0]
                self.assertEqual(row["exit_code"], None if "child-wait" in failed else -signal.SIGKILL)
                self.assertIs(row["stdout_eof"], False)
                self.assertIs(row["stderr_eof"], False)
                if failed:
                    self.assertEqual(report["control_cleanup_failure"], "control-cleanup-unconfirmed")
                    self.assertEqual(row.get("cleanup_failures"), list(failed))
                else:
                    self.assertNotIn("control_cleanup_failure", report)
                    self.assertNotIn("cleanup_failures", row)

    def test_interrupted_wait_requires_default_child_disposition_before_spawn(self) -> None:
        """Ignore cannot provide a trustworthy exit. Restore before the real neighboring wait."""
        cli: Path = Path(sys.executable)
        args: tuple[str, ...] = ("-I", "-B", "-c", "import sys; sys.exit(17)")
        self.assertEqual(signal.getsignal(signal.SIGCHLD), signal.SIG_DFL)
        signal.signal(signal.SIGCHLD, signal.SIG_IGN)
        try:
            with patch.object(host.subprocess, "Popen") as launch:
                with self.assertRaisesRegex(host.Refusal, "control-child-wait-unavailable"):
                    host.native(cli, args, 3.0)
                launch.assert_not_called()
                self.assertEqual(signal.getsignal(signal.SIGCHLD), signal.SIG_IGN)
        finally:
            signal.signal(signal.SIGCHLD, signal.SIG_DFL)
        self.assertEqual(host.native(cli, args, 3.0), (17, b"", b""))

    def test_host_cli_output_cap_kills_and_reaps_the_child(self) -> None:
        pid_file: Path = self.root / "pid"
        code: str = (
            "import os, pathlib, sys, time; "
            "pathlib.Path(sys.argv[1]).write_text(str(os.getpid())); "
            "sys.stdout.buffer.write(b'x' * 70000); sys.stdout.flush(); time.sleep(5)"
        )
        started: float = monotonic()
        with self.assertRaisesRegex(host.Refusal, "control-output-limit"):
            host.native(Path(sys.executable), ("-c", code, str(pid_file)), 8.0)
        self.assertLess(monotonic() - started, 3.0)
        with self.assertRaises(ProcessLookupError):
            os.kill(int(pid_file.read_text()), 0)

    def test_selector_initialization_failure_reaps_live_local_child(self) -> None:
        pid_file: Path = self.root / "selector-init.pid"
        code: str = (
            "import os, pathlib, sys, time; "
            "pathlib.Path(sys.argv[1]).write_text(str(os.getpid())); time.sleep(10)"
        )

        def fail_after_child_starts() -> None:
            deadline: float = monotonic() + 1.0
            while not pid_file.exists() and monotonic() < deadline:
                sleep(0.01)
            if not pid_file.exists():
                raise AssertionError("the local child never reached its marker")
            os.kill(int(pid_file.read_text()), 0)
            raise OSError("synthetic-selector-init")

        try:
            with patch.object(host.selectors, "DefaultSelector", side_effect=fail_after_child_starts):
                with self.assertRaisesRegex(OSError, "synthetic-selector-init"):
                    host.native(Path(sys.executable), ("-c", code, str(pid_file)), 3.0)
            with self.assertRaises(ProcessLookupError):
                os.kill(int(pid_file.read_text()), 0)
        finally:
            if pid_file.exists():
                try:
                    os.kill(int(pid_file.read_text()), signal.SIGKILL)
                except ProcessLookupError:
                    pass

    def test_selector_close_failure_preserves_primary_and_reaps_local_child(self) -> None:
        pid_file: Path = self.root / "selector-close.pid"
        code: str = (
            "import os, pathlib, sys, time; "
            "pathlib.Path(sys.argv[1]).write_text(str(os.getpid())); "
            "sys.stdout.buffer.write(b'x' * 70000); sys.stdout.flush(); time.sleep(10)"
        )
        selected: selectors.BaseSelector = selectors.DefaultSelector()
        actual_close: Callable[[], None] = selected.close

        def close_then_fail() -> None:
            actual_close()
            raise OSError("synthetic-selector-close")

        caught: BaseException | None = None
        try:
            with patch.object(selected, "close", side_effect=close_then_fail), patch.object(
                host.selectors, "DefaultSelector", return_value=selected,
            ):
                try:
                    host.native(Path(sys.executable), ("-c", code, str(pid_file)), 3.0)
                except host.Refusal as error:
                    caught = error
                else:
                    self.fail("the failed selector close allowed a successful native result")
            self.assertEqual(str(caught), "control-output-limit")
            self.assertIn("control-cleanup-unconfirmed", getattr(caught, "__notes__", ()))
            with self.assertRaises(ProcessLookupError):
                os.kill(int(pid_file.read_text()), 0)
        finally:
            if pid_file.exists():
                try:
                    os.kill(int(pid_file.read_text()), signal.SIGKILL)
                except ProcessLookupError:
                    pass

    def test_native_refuses_wsb_alias_before_spawning(self) -> None:
        opened: MagicMock
        with patch.object(host.subprocess, "Popen") as opened:
            with self.assertRaisesRegex(host.Refusal, "windows-descendant-custody-unavailable"):
                host.native(Path("/mnt/c/Users/person/AppData/Local/Microsoft/WindowsApps/wsb.exe"),
                            ("--version",), 1.0)
            opened.assert_not_called()

    @unittest.skipUnless(Path("/proc/self/stat").exists(), "requires Linux process observation")
    def test_timeout_signals_known_local_descendant_group(self) -> None:
        pid_file: Path = self.root / "descendant.pid"
        parent: str = (
            "import pathlib, subprocess, sys; "
            "child=subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(10)']); "
            "pathlib.Path(sys.argv[1]).write_text(str(child.pid))"
        )
        try:
            with self.assertRaises(subprocess.TimeoutExpired):
                host.native(Path(sys.executable), ("-c", parent, str(pid_file)), 0.5)
            pid: int = int(pid_file.read_text())
            deadline: float = monotonic() + 2.0
            while monotonic() < deadline:
                try:
                    state: str = Path(f"/proc/{pid}/stat").read_text().split()[2]
                except FileNotFoundError:
                    break
                if state == "Z":
                    break
                sleep(0.01)
            else:
                self.fail("the known local descendant remained running after group signal")
        finally:
            if pid_file.exists():
                try:
                    os.kill(int(pid_file.read_text()), signal.SIGKILL)
                except ProcessLookupError:
                    pass


if __name__ == "__main__":
    unittest.main()
