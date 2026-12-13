# SPDX-License-Identifier: GPL-2.0-only
"""Check the portable MakePRI input stager with controlled handoff bytes."""

from contextlib import redirect_stderr, redirect_stdout
from hashlib import sha256
import io
import json
from pathlib import Path
import struct
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from check_artwork_package import ART
import prepare_artwork_pri as producer
from test_prepare_payload import check_stager_exits


class ArtworkPriInputs(unittest.TestCase):
    def setUp(self) -> None:
        self.root: Path = Path(self.enterContext(TemporaryDirectory()))
        self.handoff: Path = self.root / "handoff"
        self.recipe: Path = self.root / "recipe"
        self.sdk: Path = self.root / "sdk"
        for directory in (self.handoff, self.recipe, self.sdk):
            directory.mkdir(mode=0o700)
        self.output: Path = self.root / "input"
        self.script: Path = self.root / "artwork-pri-lab.ps1"
        self.script.write_bytes(b"# controlled script bytes\n")
        self.script_pin: str = sha256(self.script.read_bytes()).hexdigest()
        self.handoff_pin: str = "a" * 64
        self.artwork: dict[str, bytes] = {name: name.encode("ascii") for name in sorted(ART)}
        config: bytes = b"<resources />\n"
        raw: bytearray = bytearray(96)
        raw[:2] = b"MZ"
        struct.pack_into("<I", raw, 60, 64)
        raw[64:68] = b"PE\0\0"
        struct.pack_into("<H", raw, 68, 0x8664)
        struct.pack_into("<H", raw, 88, 0x20B)
        tool: bytes = bytes(raw)
        self.inventory_members: dict[str, bytes] = {
            **{f"project/{name}": content for name, content in self.artwork.items()},
            "priconfig.xml": config, "tools/makepri.exe": tool,
        }
        rows: dict[str, dict[str, object]] = {
            name: {"bytes": len(content), "sha256": sha256(content).hexdigest()}
            for name, content in self.inventory_members.items()
        }
        rows["tools/makepri.exe"]["archive_member"] = "bin/10.0.28000.0/x64/makepri.exe"
        self.inventory: bytes = (json.dumps({"files": rows}, indent=2) + "\n").encode()
        self.inventory_pin: str = sha256(self.inventory).hexdigest()
        (self.recipe / "input-set.json").write_bytes(self.inventory)
        (self.recipe / "priconfig.xml").write_bytes(config)
        (self.sdk / "makepri.exe").write_bytes(tool)
        (self.sdk / "mrmsupport.dll").write_bytes(b"outside the selected roster")
        self.enterContext(patch.multiple(
            producer, INPUT_SET_SHA256=self.inventory_pin,
            CONFIG_SHA256=rows["priconfig.xml"]["sha256"],
            MAKEPRI_SHA256=rows["tools/makepri.exe"]["sha256"],
        ))
        self.argv: list[str] = [
            "prepare_artwork_pri.py", "--handoff", str(self.handoff),
            "--handoff-receipt-sha256", self.handoff_pin, "--recipe", str(self.recipe),
            "--sdk-source", str(self.sdk), "--guest-script", str(self.script),
            "--guest-script-sha256", self.script_pin, "--output", str(self.output),
        ]

    def run_stager(self) -> tuple[int, str, str]:
        stdout: io.StringIO = io.StringIO()
        stderr: io.StringIO = io.StringIO()
        observed: tuple[dict[str, bytes], bytes, str, None] = (self.artwork, b"", "b" * 64, None)
        with patch.object(producer, "handoff_snapshot", return_value=observed) as handoff, \
             patch.object(sys, "argv", self.argv), redirect_stdout(stdout), redirect_stderr(stderr):
            exit_code: int = producer.main()
        if exit_code == 0:
            handoff.assert_called_once_with(self.handoff, self.handoff_pin)
        return exit_code, stdout.getvalue(), stderr.getvalue()

    def test_stager_exit_survives_interpreter_shutdown(self) -> None:
        """Check the MakePRI input CLI without executing any staged input."""
        check_stager_exits(self, self.argv[:-2], {
            **self.inventory_members, "input-set.json": self.inventory,
            "artwork-pri-lab.ps1": self.script.read_bytes(),
        }, ("status", "artwork-pri-inputs-staged"))

    def test_publishes_exact_recovered_inputs_and_fixed_script(self) -> None:
        exit_code, stdout, stderr = self.run_stager()
        self.assertEqual((exit_code, stderr), (0, ""))
        self.assertEqual(json.loads(stdout), {
            "status": "artwork-pri-inputs-staged", "inventory_member_count": 53,
            "handoff_receipt_sha256": self.handoff_pin, "input_set_sha256": self.inventory_pin,
            "guest_script_sha256": self.script_pin,
        })
        self.assertEqual({
            path.relative_to(self.output).as_posix(): path.read_bytes()
            for path in self.output.rglob("*") if path.is_file()
        }, {**self.inventory_members, "input-set.json": self.inventory,
            "artwork-pri-lab.ps1": self.script.read_bytes()})

    def test_omitted_artwork_leaves_no_output(self) -> None:
        self.artwork.pop("Assets/Square44x44Logo.targetsize-16_altform-unplated.png")
        exit_code, stdout, stderr = self.run_stager()
        self.assertEqual((exit_code, stdout), (1, ""))
        self.assertIn("requires all 51 artwork leaves", stderr)
        self.assertFalse(self.output.exists())

    def test_altered_artwork_refuses_the_recovered_inventory(self) -> None:
        self.artwork["Assets/PackageLogo.png"] = b"changed art"
        exit_code, stdout, stderr = self.run_stager()
        self.assertEqual((exit_code, stdout), (1, ""))
        self.assertIn("differ from the recovered inventory", stderr)
        self.assertFalse(self.output.exists())

    def test_altered_guest_script_or_tool_leaves_no_output(self) -> None:
        for path in (self.script, self.sdk / "makepri.exe"):
            with self.subTest(path=path.name):
                original: bytes = path.read_bytes()
                path.write_bytes(original + b"altered")
                exit_code, stdout, stderr = self.run_stager()
                path.write_bytes(original)
                self.assertEqual((exit_code, stdout), (1, ""))
                self.assertIn("Fixture input hash or size differs", stderr)
                self.assertFalse(self.output.exists())

    def test_does_not_replace_occupied_destination_and_cleans_scratch(self) -> None:
        self.output.mkdir(mode=0o700)
        marker: Path = self.output / "existing"
        marker.write_bytes(b"owned")
        observed: set[str] = {path.name for path in self.root.iterdir()}
        exit_code, stdout, stderr = self.run_stager()
        self.assertEqual((exit_code, stdout), (1, ""))
        self.assertIn("File exists", stderr)
        self.assertEqual(set(self.output.iterdir()), {marker})
        self.assertEqual(marker.read_bytes(), b"owned")
        self.assertEqual({path.name for path in self.root.iterdir()}, observed)


if __name__ == "__main__":
    unittest.main()
