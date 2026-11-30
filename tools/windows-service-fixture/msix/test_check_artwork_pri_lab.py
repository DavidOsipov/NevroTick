# SPDX-License-Identifier: GPL-2.0-only
"""Exercise the lab receiver through its CLI and held output directory."""

from contextlib import redirect_stderr, redirect_stdout
from hashlib import sha256
import io
import json
from pathlib import Path
import sys
from unittest.mock import patch
from xml.etree import ElementTree as ET

import check_artwork_pri_lab as lab
import prepare_artwork_payload as producer
from test_prepare_artwork_payload import ArtworkPayloadInputs

RUN_ID: str = "9d5959d9-0860-4c31-938e-1ac88431c23a"
SCRIPT_PIN: str = "8" * 64
OMITTED: str = r"Assets\Square44x44Logo.targetsize-16_altform-unplated.png"


class ArtworkPriLabReadbackTests(ArtworkPayloadInputs):
    def setUp(self) -> None:
        super().setUp()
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

    def invoke(self, *, run_id: str = RUN_ID) -> tuple[int, str, str]:
        name: str
        data: bytes
        for name, data in self.files.items():
            (self.guest_output / name).write_bytes(data)
        self.report["artifacts"] = {
            name: {"bytes": len(data), "sha256": sha256(data).hexdigest()} for name, data in self.files.items()
        }
        raw: bytes = json.dumps(self.report).encode("utf-8")
        (self.guest_output / "guest.json").write_bytes(raw)
        args: list[str] = [
            "check_artwork_pri_lab", "--run-id", run_id, "--guest-script-sha256", SCRIPT_PIN,
            "--handoff", str(self.handoff), "--handoff-receipt-sha256", self.handoff_pin,
            "--guest-output", str(self.guest_output), "--guest-report-sha256", sha256(raw).hexdigest(),
        ]
        stdout: io.StringIO = io.StringIO()
        stderr: io.StringIO = io.StringIO()
        with (
            patch.object(sys, "argv", args),
            patch.object(producer.verify, "inspect_msix_handoff", return_value=self.handoff_report),
            redirect_stdout(stdout),
            redirect_stderr(stderr),
        ):
            status: int = lab.main()
        return status, stdout.getvalue(), stderr.getvalue()

    def assert_refusal(self, message: str, *, run_id: str = RUN_ID) -> None:
        status: int
        output: str
        error: str
        status, output, error = self.invoke(run_id=run_id)
        self.assertEqual((status, output), (1, ""), error)
        self.assertIn(message, error)

    def test_completed_exact_omission_yields_the_existing_complete_receipt(self) -> None:
        status: int
        output: str
        error: str
        status, output, error = self.invoke()
        self.assertEqual((status, error), (0, ""))
        self.assertEqual(json.loads(output), self.pri_report)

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
