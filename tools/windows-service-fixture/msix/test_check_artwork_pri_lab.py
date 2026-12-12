# SPDX-License-Identifier: GPL-2.0-only
"""Exercise the lab receiver through its CLI and held output directory."""

from contextlib import redirect_stderr, redirect_stdout
from hashlib import sha256
import io
import json
import os
from pathlib import Path
import subprocess
import sys
from unittest.mock import patch
from xml.etree import ElementTree as ET

import check_artwork_pri_lab as lab
import prepare_artwork_payload as producer
import test_artwork_pri_controller as controller
import test_check_artwork_package as archive
from test_prepare_artwork_payload import ArtworkPayloadInputs, FOUNDATION, TRUSTED_LAUNCH, UAP10

RUN_ID: str = controller.RUN_ID
SCRIPT_PIN: str = sha256(controller.SOURCE.with_name("artwork-pri-lab.ps1").read_bytes()).hexdigest()
OMITTED: str = r"Assets\Square44x44Logo.targetsize-16_altform-unplated.png"


class ArtworkPriLabReadbackTests(ArtworkPayloadInputs):
    def setUp(self) -> None:
        super().setUp()
        self.bundle: Path = self.root / "checked"
        self.guest_output: Path = self.root / "guest-output"
        self.guest_output.mkdir(mode=0o700)
        self.expected_dump: bytes = (self.pri_dir / "complete.xml").read_bytes()
        self.files: dict[str, bytes] = {
            "complete.pri": self.pri, "complete.xml": self.expected_dump,
            "omitted.pri": b"mrm_pri2 separate omitted layout marker", "omitted.xml": self.omission_dump(OMITTED),
            "complete.index.xml": b"<IndexerLog/>", "omitted.index.xml": b"<IndexerLog/>",
        }
        labels: tuple[str, ...] = ("complete-new", "complete-dump", "omitted-new", "omitted-dump")
        label: str
        for label in labels:
            self.files[label + ".stdout"] = b"synthetic indexer output\n"
            self.files[label + ".stderr"] = b""
        self.report: dict = {
            "schema_version": 1, "scope": "artwork-pri-lab", "run_id": RUN_ID,
            "status": "passed", "failure": None, "cleanup_failure": None, "script_sha256": SCRIPT_PIN,
            "input_set_sha256": "b3d708377292410937de5d3dd206413885707b4992f7f2de1bd5ffec3d4069e1",
            "guest": {"build": 26100, "architecture": "AMD64", "account": "WDAGUtilityAccount"},
            "offline_before": True, "offline_after": True, "scratch_created": True, "scratch_removed": True,
            "tool": {"sha256": "40e1490d0231915e207d5c091b380ac4396a9a3c1dc110dbc52056e6b9cf9205",
                     "signature_type": "Authenticode", "timestamped": True,
                     "file_version": "10.0.28000.2705 (WinBuild.160101.0800)",
                     "signer_subject": "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"},
            "commands": [
                {"label": label, "started": True, "pid": pid, "reaped": True, "killed": False,
                 "exit_code": 0, "stdout_bytes": 25, "stderr_bytes": 0, "failure": None}
                for pid, label in enumerate(labels, 101)
            ],
            "pairs": {prefix: {
                "source_count": count, "pri_before_sha256": sha256(self.files[prefix + ".pri"]).hexdigest(),
                "pri_after_sha256": sha256(self.files[prefix + ".pri"]).hexdigest(),
                "dump_sha256": sha256(self.files[prefix + ".xml"]).hexdigest(),
            } for prefix, count in (("complete", 51), ("omitted", 50))},
        }

    def omission_dump(self, path: str) -> bytes:
        tree: ET.Element = ET.fromstring(self.expected_dump)
        removed: int = 0
        resource: ET.Element
        for resource in tree.iter("NamedResource"):
            candidate: ET.Element
            for candidate in resource.findall("Candidate"):
                if candidate.findtext("Value") == path:
                    resource.remove(candidate)
                    removed += 1
        self.assertEqual(removed, 1)
        return ET.tostring(tree, encoding="utf-8", xml_declaration=True)

    def guest_files(self) -> dict[str, bytes]:
        """Build the exact guest export independently of the receiving code."""
        self.report["artifacts"] = {
            name: {"bytes": len(data), "sha256": sha256(data).hexdigest()} for name, data in self.files.items()
        }
        return {**self.files, "guest.json": json.dumps(self.report).encode("utf-8")}

    def supply_guest_output(self) -> str:
        """Populate the owned guest directory and return the expected raw report pin."""
        export: dict[str, bytes] = self.guest_files()
        for name, data in export.items():
            (self.guest_output / name).write_bytes(data)
        return sha256(export["guest.json"]).hexdigest()

    def invoke(self, *, run_id: str = RUN_ID, output: Path | None = None) -> tuple[int, str, str]:
        return self.read_export(self.guest_output, self.supply_guest_output(), run_id, output)

    def read_export(
        self, directory: Path, report_pin: str, run_id: str, output: Path | None,
    ) -> tuple[int, str, str]:
        stdout: io.StringIO = io.StringIO()
        with redirect_stdout(stdout):
            status, error = self.run_cli(directory, report_pin, run_id, output)
        return status, stdout.getvalue(), error

    def cli_arguments(self, directory: Path, report_pin: str, run_id: str, output: Path | None) -> list[str]:
        """Select the same pinned inputs for in-process calls and the script entry point."""
        args: list[str] = [
            str(lab.__file__), "--run-id", run_id, "--guest-script-sha256", SCRIPT_PIN,
            "--handoff", str(self.handoff), "--handoff-receipt-sha256", self.handoff_pin,
            "--guest-output", str(directory), "--guest-report-sha256", report_pin,
        ]
        if output is not None:
            args.extend(("--output", str(output)))
        return args

    def run_cli(
        self, directory: Path, report_pin: str, run_id: str, output: Path | None, *, merged: bool = False,
    ) -> tuple[int, str]:
        """Exercise the real CLI with only the external handoff inspection supplied."""
        args: list[str] = self.cli_arguments(directory, report_pin, run_id, output)
        stderr: io.StringIO = io.StringIO()
        with (
            patch.object(sys, "argv", args),
            patch.object(producer.verify, "inspect_msix_handoff", return_value=self.handoff_report),
            redirect_stderr(sys.stdout if merged else stderr),
        ):
            status: int = lab.main()
        return status, stderr.getvalue()

    def assert_refusal(self, message: str, *, run_id: str = RUN_ID) -> None:
        status: int
        output: str
        error: str
        status, output, error = self.invoke(run_id=run_id, output=self.bundle)
        self.assertEqual((status, output), (1, ""), error)
        self.assertIn(message, error)
        self.assertFalse(self.bundle.exists())

    def test_completed_exact_omission_yields_the_existing_complete_receipt(self) -> None:
        status: int
        output: str
        error: str
        status, output, error = self.invoke()
        self.assertEqual((status, error), (0, ""))
        self.assertEqual(json.loads(output), self.pri_report)
        self.assertEqual({p.name: p.read_bytes() for p in self.guest_output.iterdir()}, self.guest_files())
        self.assertFalse(self.bundle.exists())

    def assert_bundle(self) -> bytes:
        raw: bytes = (json.dumps(self.pri_report, sort_keys=True) + "\n").encode("utf-8")
        self.assertEqual({p.name: p.read_bytes() for p in self.bundle.iterdir()}, {
            "complete.pri": self.pri, "complete.xml": self.expected_dump, "readback.json": raw,
        })
        return raw

    def test_publish_only_the_original_complete_pair_and_matching_receipt(self) -> None:
        status, output, error = self.invoke(output=self.bundle)
        self.assertEqual((status, error), (0, ""))
        self.assertEqual(self.assert_bundle(), output.encode("utf-8"))
        self.assertEqual({p.name: p.read_bytes() for p in self.guest_output.iterdir()}, self.guest_files())
        pin: str = sha256(output.encode("utf-8")).hexdigest()
        self.assertEqual(producer.pri_snapshot(self.bundle, pin, self.artwork), self.pri)

    def test_publish_uses_checked_bytes_after_original_files_change(self) -> None:
        inspect = lab.inspect_pri_omission

        def replace_pair(dump: bytes, artwork: dict[str, bytes]) -> dict[str, dict[str, str]]:
            observed = inspect(dump, artwork)
            for leaf in ("complete.pri", "complete.xml"):
                (self.guest_output / leaf).write_bytes(b"changed after collection")
            return observed

        with patch.object(lab, "inspect_pri_omission", side_effect=replace_pair):
            status, output, error = self.invoke(output=self.bundle)
        self.assertEqual((status, error), (0, ""))
        self.assertEqual((self.guest_output / "complete.pri").read_bytes(), b"changed after collection")
        self.assertEqual(self.assert_bundle(), output.encode("utf-8"))

    def test_publication_refuses_source_overlap_and_existing_tree(self) -> None:
        self.bundle.mkdir()
        (self.bundle / "prior").write_bytes(b"preserve")
        for target in (self.guest_output / "new", self.handoff / "new", self.bundle):
            with self.subTest(target=target):
                status, output, error = self.invoke(output=target)
                self.assertEqual((status, output), (1, ""), error)
                self.assertFalse((self.handoff / "new").exists())
                self.assertEqual({p.name: p.read_bytes() for p in self.guest_output.iterdir()}, self.guest_files())
                self.assertEqual({p.name: p.read_bytes() for p in self.bundle.iterdir()}, {"prior": b"preserve"})

    def test_write_failure_removes_private_staging_and_refuses_receipt(self) -> None:
        before: set[Path] = set(self.root.iterdir())
        write = lab.stage._write_payload

        def fail_receipt(directory: int, name: str, data: bytes) -> None:
            if name == "readback.json":
                raise OSError("fixture receipt write failed")
            write(directory, name, data)

        with patch.object(lab.stage, "_write_payload", side_effect=fail_receipt):
            status, output, error = self.invoke(output=self.bundle)
        self.assertEqual((status, output), (1, ""), error)
        self.assertEqual(set(self.root.iterdir()), before)

    def test_parent_flush_after_rename_preserves_bundle_without_success(self) -> None:
        flush = os.fsync

        def fail_after_rename(descriptor: int) -> None:
            if self.bundle.exists() and os.path.samestat(os.fstat(descriptor), self.root.stat()):
                raise OSError("fixture parent flush failed")
            flush(descriptor)

        with patch.object(os, "fsync", side_effect=fail_after_rename):
            status, output, error = self.invoke(output=self.bundle)
        self.assertEqual((status, output), (3, ""), error)
        self.assertIn("unconfirmed", error)
        self.assert_bundle()
        status, output, error = self.invoke(output=self.bundle)
        self.assertEqual((status, output), (1, ""), error)
        self.assert_bundle()

    def test_lost_receipt_stream_after_publication_preserves_the_pair(self) -> None:
        class FailedStream(io.StringIO):
            def write(self, text: str) -> int:
                raise BrokenPipeError("receipt consumer closed")

        stream = FailedStream()
        with redirect_stdout(stream):
            status, error = self.run_cli(self.guest_output, self.supply_guest_output(), RUN_ID, self.bundle)
        self.assertEqual((status, stream.getvalue()), (3, ""), error)
        self.assertIn("unconfirmed", error)
        self.assert_bundle()

    def test_both_streams_fail_after_publication(self) -> None:
        """A merged, broken console cannot mask the uncertain exit code."""
        class Disconnected(io.StringIO):
            def write(self, text: str) -> int:
                raise BrokenPipeError("disconnected")

        stream = Disconnected()
        with redirect_stdout(stream):
            status, _ = self.run_cli(self.guest_output, self.supply_guest_output(), RUN_ID, self.bundle, merged=True)
        self.assertEqual(status, 3)
        self.assert_bundle()

    def test_receipt_flush_failure_preserves_bundle_without_success(self) -> None:
        class FailedFlush(io.StringIO):
            def flush(self) -> None:
                raise ValueError("closed during flush")

        stream = FailedFlush()
        with redirect_stdout(stream):
            status, error = self.run_cli(self.guest_output, self.supply_guest_output(), RUN_ID, self.bundle)
        self.assertEqual(status, 3)
        self.assertIn("unconfirmed", error)
        self.assertEqual(stream.getvalue().encode("utf-8"), self.assert_bundle())

    def test_unavailable_stdout_refuses_before_publication(self) -> None:
        pin: str = self.supply_guest_output()
        closed = io.StringIO()
        closed.close()
        for stream, target in ((None, self.bundle), (closed, self.root / "closed")):
            with self.subTest(stream=stream), redirect_stdout(stream):
                status, error = self.run_cli(self.guest_output, pin, RUN_ID, target)
                self.assertEqual(status, 1)
                self.assertIn("receipt", error)
                self.assertFalse(target.exists())

    def test_stdout_lost_after_rename_preserves_the_complete_bundle(self) -> None:
        pin: str = self.supply_guest_output()
        publish = lab.stage.stage_payload
        for fault in ("missing", "closed"):
            with self.subTest(fault=fault), redirect_stdout(io.StringIO()):
                self.bundle = self.root / fault

                def publish_then_lose_stream(*args, **kwargs):
                    result = publish(*args, **kwargs)
                    if fault == "missing":
                        sys.stdout = None
                    else:
                        sys.stdout.close()
                    return result

                with patch.object(lab.stage, "stage_payload", side_effect=publish_then_lose_stream):
                    status, error = self.run_cli(self.guest_output, pin, RUN_ID, self.bundle)
                self.assertEqual(status, 3)
                self.assertIn("unconfirmed", error)
                self.assert_bundle()

    def test_short_receipt_write_never_confirms_readback(self) -> None:
        class ShortStream(io.StringIO):
            def write(self, text: str) -> int:
                return super().write(text[:-1])

        pin: str = self.supply_guest_output()
        for destination, expected in ((None, 1), (self.bundle, 3)):
            stream = ShortStream()
            with self.subTest(destination=destination), redirect_stdout(stream):
                status, error = self.run_cli(self.guest_output, pin, RUN_ID, destination)
                self.assertEqual(status, expected)
                self.assertIn("unconfirmed", error)
                self.assertEqual(stream.getvalue(), json.dumps(self.pri_report, sort_keys=True))
                if destination is None:
                    self.assertFalse(self.bundle.exists())
                else:
                    self.assert_bundle()

    def test_process_exit_on_full_and_partial_nonblocking_receipt_pipes(self) -> None:
        """Observe actual interpreter shutdown with a pinned receipt larger than a pipe."""
        from fcntl import F_SETPIPE_SZ, fcntl

        pin: str = self.supply_guest_output()

        def run(stdout: int, output: Path | None) -> subprocess.CompletedProcess[bytes]:
            """Supply only the inspected handoff and let the script own its stdout and exit."""
            driver: str = """
import json, runpy, sys
from pathlib import Path
from unittest.mock import patch
sys.argv.pop(0)
sys.path.insert(0, str(Path(sys.argv[0]).parent))
import prepare_artwork_payload as producer
with patch.object(producer.verify, "inspect_msix_handoff", return_value=json.load(sys.stdin)):
    runpy.run_path(sys.argv[0], run_name="__main__")
"""
            return subprocess.run(
                [sys.executable, "-I", "-X", "dev", "-Werror", "-B", "-c", driver,
                 *self.cli_arguments(self.guest_output, pin, RUN_ID, output)],
                input=json.dumps(self.handoff_report).encode("utf-8"), stdout=stdout,
                stderr=subprocess.PIPE, timeout=15, check=False,
            )

        healthy = run(subprocess.PIPE, self.bundle)
        self.assertEqual((healthy.returncode, healthy.stderr), (0, b""))
        receipt: bytes = self.assert_bundle()
        self.assertEqual(healthy.stdout, receipt)
        for case, full, publish in (("full", True, True), ("partial", False, True), ("read-only", False, False)):
            with self.subTest(case=case):
                self.bundle = self.root / case
                read_fd, write_fd = os.pipe()
                with os.fdopen(read_fd, "rb") as reader:
                    with os.fdopen(write_fd, "wb", buffering=0) as writer:
                        capacity: int = fcntl(write_fd, F_SETPIPE_SZ, 4096)
                        self.assertLess(capacity, len(receipt))
                        os.set_blocking(write_fd, False)
                        if full:
                            self.assertEqual(writer.write(b"x" * capacity), capacity)
                        result = run(write_fd, self.bundle if publish else None)
                    observed: bytes = reader.read()
                if publish:
                    self.assertEqual(self.assert_bundle(), receipt)
                else:
                    self.assertFalse(self.bundle.exists())
                if full:
                    self.assertEqual(observed, b"x" * capacity)
                else:
                    self.assertGreater(len(observed), 0)
                    self.assertLess(len(observed), len(receipt))
                    self.assertTrue(receipt.startswith(observed))
                self.assertEqual(result.returncode, 3 if publish else 1, result.stderr)
                self.assertEqual(result.stderr, b"ArtworkLab PRI receipt delivery unconfirmed.\n")

    def collect_and_retire(self) -> tuple[Path, str]:
        """Supply controlled guest bytes through the actual controller and retire the share."""
        receipt: Path = self.root / "host"
        receipt.mkdir(mode=0o700)
        self.guest_output.chmod(0o777)
        expected: dict[str, bytes] = self.guest_files()
        cli = controller.FakeCli(self.guest_output, export=False)

        def dispatch(path: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
            result = cli(path, args, timeout)
            if args[0] == "exec" and "-File " in args[6]:
                for name, data in expected.items():
                    (self.guest_output / name).write_bytes(data)
            return result

        with patch.object(controller.host, "input_fingerprint", return_value="a" * 64):
            report = controller.host.run(
                Path("/unused/wsb.exe"), self.root / "inputs", self.guest_output,
                receipt, RUN_ID, b"fixture configuration", "a" * 64, invoke=dispatch,
            )
        self.assertEqual(report["status"], "native-dispatch-observed", report)
        self.assertTrue(report["stop_confirmed"] and report["final_inventory_empty"])
        self.assertEqual(report["guest_script_sha256"], SCRIPT_PIN)
        pin: str = sha256(expected["guest.json"]).hexdigest()
        self.assertEqual(report["guest_report_sha256"], pin)
        private: Path = receipt / "guest-output"
        self.guest_output.rename(self.root / "retired")
        self.assertEqual({p.name: p.read_bytes() for p in private.iterdir()}, expected)
        return private, pin

    def prepare_combined_handoff(self, data: dict[str, bytes]) -> None:
        """Use archive-compatible art and Properties before any receipt is generated."""
        properties: bytes = (
            '<?xml version="1.0" encoding="utf-8"?>\n'
            f'<Properties xmlns="{FOUNDATION}" xmlns:uap10="{UAP10}" xmlns:trustedlaunch="{TRUSTED_LAUNCH}">\n'
            '<DisplayName>NevroTick</DisplayName><PublisherDisplayName>David Osipov</PublisherDisplayName>\n'
            '<Description>A Windows time synchronization client under development.</Description>\n'
            '<Logo>Assets\\PackageLogo.png</Logo>\n'
            '<uap10:PackageIntegrity><uap10:Content Enforcement="on"/></uap10:PackageIntegrity>\n'
            '<trustedlaunch:TrustedLaunch>true</trustedlaunch:TrustedLaunch>\n</Properties>\n'
        ).encode("utf-8")
        leaves: dict[str, bytes] = {producer.PROPERTIES: properties, archive.UI: data[archive.UI]}
        for name in self.artwork:
            leaves["msix-inputs/" + name] = data[name]
            self.pri_report["rows"][name].update(bytes=len(data[name]), sha256=sha256(data[name]).hexdigest())
        files: dict = self.handoff_report["files"]
        files[archive.UI] = {"disposition": "unadmitted-ui-image"}
        for name, leaf in leaves.items():
            (self.handoff / name).write_bytes(leaf)
            files[name]["sha256"] = sha256(leaf).hexdigest()

    def test_retired_share_to_combined_pack_inputs_and_archive(self) -> None:
        """Carry one receipt through both consumers without recreating the checked pair."""
        package = archive.CombinedPackageTests()
        self.addCleanup(package.doCleanups)
        package.setUp()
        self.prepare_combined_handoff(package.data)
        private, report_pin = self.collect_and_retire()
        status, output, error = self.read_export(private, report_pin, RUN_ID, self.bundle)
        self.assertEqual((status, error), (0, ""))
        self.assertEqual(self.assert_bundle(), output.encode("utf-8"))
        pin: str = sha256(output.encode("utf-8")).hexdigest()
        roles: dict[str, bytes] = {name: package.data[name] for name in (archive.ENGINE, archive.BROKER)}
        args: list[str] = [
            "prepare_artwork_payload", "--handoff", str(self.handoff), "--handoff-receipt-sha256", self.handoff_pin,
            "--pri-dir", str(self.bundle), "--pri-receipt-sha256", pin,
            "--role-link-receipt", str(self.root / "roles" / "link.json"), "--role-link-receipt-sha256", "6" * 64,
            "--output", str(self.output),
        ]
        stdout, stderr = io.StringIO(), io.StringIO()
        with (
            patch.object(sys, "argv", args),
            patch.object(producer.verify, "inspect_msix_handoff", return_value=self.handoff_report),
            patch.object(producer.stage, "role_images", return_value=roles),
            redirect_stdout(stdout), redirect_stderr(stderr),
        ):
            status = producer.main()
        self.assertEqual((status, stderr.getvalue()), (0, ""))
        self.assertEqual(json.loads(stdout.getvalue())["pri_readback_sha256"], pin)
        staged = {str(p.relative_to(self.output)): p.read_bytes() for p in self.output.rglob("*") if p.is_file()}
        self.assertEqual(staged.keys(), package.data.keys())
        self.assertEqual(staged[archive.PRI], self.pri)
        for name in self.artwork:
            self.assertEqual(staged[name], package.data[name])

        package.data = staged
        pair = ("--pri-readback", str(self.bundle), "--pri-receipt-sha256", pin)
        outcome = package.run_reader(pack_inputs=package.current_pack_args(), pri_readback=pair)
        self.assertEqual((outcome.returncode, outcome.stderr), (0, b""))
        self.assertEqual(json.loads(outcome.stdout)["pri_readback_sha256"], pin)
        package.data[archive.PRI] = self.files["omitted.pri"]
        changed = package.run_reader(pack_inputs=package.current_pack_args(), pri_readback=pair)
        package.assert_refusal(changed, b"archived PRI differs from the complete PRI readback")

    def test_crossed_binary_refuses_even_with_matching_artifact_digest(self) -> None:
        self.files["complete.pri"] = self.files["omitted.pri"]
        self.assert_refusal("PRI and Detailed dump association differs")

    def test_wrong_50_candidate_omission_refuses_after_pair_checks(self) -> None:
        self.files["omitted.xml"] = self.omission_dump(r"Assets\Square44x44Logo.targetsize-24_altform-unplated.png")
        self.report["pairs"]["omitted"]["dump_sha256"] = sha256(self.files["omitted.xml"]).hexdigest()
        self.assert_refusal("candidate path differs")

    def test_unreaped_child_and_foreign_run_refuse(self) -> None:
        self.report["commands"][1]["reaped"] = False
        self.assert_refusal("child status or capture differs")
        self.report["commands"][1]["reaped"] = True
        self.assert_refusal("identifies different inputs", run_id="335232e9-e058-4c20-a6e0-8578f46a74aa")
