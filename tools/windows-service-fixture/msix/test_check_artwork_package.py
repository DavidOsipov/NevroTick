# SPDX-License-Identifier: GPL-2.0-only
"""Exercise the combined ArtworkLab reader through its portable CLI."""

from collections.abc import Callable
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
from typing import Any
import unittest

from prepare_payload import SDK_SHA256
from test_check_package import block_map, make_zip, with_zip64_end_records
from test_prepare_artwork_payload import (
    ArtworkPayloadInputs, GUARDED_ROLE_SOURCES, GUI_CHECKERS, changed_paired_readbacks,
    changed_ui_version_reports, crossed_generations, ui_metadata_success, ui_version_lanes, ui_version_tools,
    with_observe_version_commands,
)
from test_prepare_payload import write_guarded_role_export
from test_windows_pe import PE, _ui_resource_image, linked_ui_entry_fixture
from test_windows_versioninfo import _DESCRIPTION, _FIXED, _MANIFEST, version_resource


SCRIPT: Path = Path(__file__).with_name("check_artwork_package.py")
MANIFEST: str = "AppxManifest.xml"
BLOCK_MAP: str = "AppxBlockMap.xml"
CONTENT_TYPES: str = "[Content_Types].xml"
PRI: str = "resources.pri"
UI: str = "nevrotick-ui.exe"
ENGINE: str = "nevrotick-lab-s02-engine.exe"
BROKER: str = "nevrotick-lab-s02-broker.exe"
PNG_SIGNATURE: bytes = b"\x89PNG\r\n\x1a\n"
PRI_SIGNATURE: bytes = b"mrm_pri2"
XML: bytes = rb"""<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:uap10="http://schemas.microsoft.com/appx/manifest/uap/windows10/10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 xmlns:trustedlaunch="http://schemas.microsoft.com/appx/manifest/trustedlaunch/windows10"
 xmlns:desktop6="http://schemas.microsoft.com/appx/manifest/desktop/windows10/6"
 IgnorableNamespaces="uap uap10 rescap trustedlaunch desktop6">
  <Identity Name="NevroTick.S06.ArtworkLab" Publisher="CN=NevroTick S06 Laboratory"
    Version="1.0.1.0" ProcessorArchitecture="x64"/>
  <Properties>
    <DisplayName>NevroTick</DisplayName><PublisherDisplayName>David Osipov</PublisherDisplayName>
    <Description>A Windows time synchronization client under development.</Description>
    <Logo>Assets\PackageLogo.png</Logo>
    <uap10:PackageIntegrity><uap10:Content Enforcement="on"/></uap10:PackageIntegrity>
    <trustedlaunch:TrustedLaunch>true</trustedlaunch:TrustedLaunch>
  </Properties>
  <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.26100.0"
    MaxVersionTested="10.0.26100.0"/></Dependencies>
  <Resources><Resource Language="en-US"/></Resources>
  <Applications>
    <Application Id="Observe" Executable="nevrotick-ui.exe"
      uap10:RuntimeBehavior="packagedClassicApp" uap10:TrustLevel="mediumIL">
      <uap:VisualElements DisplayName="NevroTick artwork laboratory" Description="Offline resource assembly fixture"
        BackgroundColor="transparent" Square44x44Logo="Assets\Square44x44Logo.png"
        Square150x150Logo="Assets\Square150x150Logo.png" AppListEntry="none"/>
      <Extensions>
        <desktop6:Extension Category="windows.service" Executable="nevrotick-lab-s02-engine.exe"
          EntryPoint="Windows.FullTrustApplication">
          <desktop6:Service Name="NevroTick-Lab-S02-Engine" StartupType="disabled" StartAccount="localService"/>
        </desktop6:Extension>
        <desktop6:Extension Category="windows.service" Executable="nevrotick-lab-s02-broker.exe"
          EntryPoint="Windows.FullTrustApplication">
          <desktop6:Service Name="NevroTick-Lab-S02-Broker" StartupType="disabled" StartAccount="localService"/>
        </desktop6:Extension>
      </Extensions>
    </Application>
  </Applications>
  <Capabilities><rescap:Capability Name="runFullTrust"/><rescap:Capability Name="packagedServices"/></Capabilities>
</Package>
"""
TYPES: bytes = b"""<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="exe" ContentType="application/x-msdownload"/>
  <Default Extension="png" ContentType="image/png"/>
  <Default Extension="pri" ContentType="application/octet-stream"/>
  <Default Extension="xml" ContentType="application/vnd.ms-appx.manifest+xml"/>
  <Override PartName="/AppxBlockMap.xml" ContentType="application/vnd.ms-appx.blockmap+xml"/>
</Types>
"""


def header(marker: bytes) -> bytes:
    """Stand in for a PE's checked declaration without an executable body."""
    raw: bytearray = bytearray(90)
    raw[:2] = b"MZ"
    struct.pack_into("<I", raw, 60, 64)
    raw[64:68] = b"PE\0\0"
    struct.pack_into("<H", raw, 68, 0x8664)
    struct.pack_into("<H", raw, 88, 0x20B)
    return bytes(raw) + marker


def authored_payload() -> dict[str, bytes]:
    """Independently build the expected carrier's closed lab roster."""
    payload: dict[str, bytes] = {
        MANIFEST: XML, PRI: PRI_SIGNATURE + b"synthetic-resource-index", UI: header(b"ui"),
        ENGINE: header(b"engine"), BROKER: header(b"broker"),
    }
    for stem in ("PackageLogo", "Square150x150Logo", "Square44x44Logo"):
        for qualifier in ("", ".scale-200", ".scale-400"):
            name: str = f"Assets/{stem}{qualifier}.png"
            payload[name] = PNG_SIGNATURE + name.encode("ascii")
    for size in (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256):
        target_stem: str = f"Assets/Square44x44Logo.targetsize-{size}"
        for qualifier in ("", "_altform-lightunplated", "_altform-unplated"):
            name: str = f"{target_stem}{qualifier}.png"
            payload[name] = PNG_SIGNATURE + name.encode("ascii")
    return payload


class CombinedPackageTests(unittest.TestCase):
    def setUp(self) -> None:
        self.root: Path = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data: dict[str, bytes] = authored_payload()
        self.payload: Path = self.root / "payload"
        self.package: Path = self.root / "ArtworkLab.msix"
        self.pins: Path = self.root / "pins.json"

    def run_reader(
        self,
        *,
        archive_payload: dict[str, bytes] | None = None,
        archive_transform: Callable[[bytes], bytes] | None = None,
        comments: dict[str, bytes] | None = None,
        pinned_payload: dict[str, bytes] | None = None,
        manifest_sha: str | None = None,
        script: Path = SCRIPT,
        guarded: tuple[str, ...] = (),
        pack_inputs: tuple[str, ...] = (),
        pri_readback: tuple[str, ...] = (),
    ) -> subprocess.CompletedProcess[bytes]:
        for name, value in self.data.items():
            path: Path = self.payload / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(value)
        archived: dict[str, bytes] = self.data if archive_payload is None else archive_payload
        pinned: dict[str, bytes] = self.data if pinned_payload is None else pinned_payload
        archive: bytes = with_zip64_end_records(make_zip({
            **archived, BLOCK_MAP: block_map(archived, {}), CONTENT_TYPES: TYPES,
        }, {}, comments=comments))
        if archive_transform is not None:
            archive = archive_transform(archive)
        self.package.write_bytes(archive)
        raw_pins: bytes = json.dumps({
            name: sha256(value).hexdigest() for name, value in pinned.items() if name != MANIFEST
        }).encode("utf-8")
        self.pins.write_bytes(raw_pins)
        return subprocess.run([
            sys.executable, "-I", str(script), "--payload", str(self.payload),
            "--package", str(self.package), "--package-sha256", sha256(archive).hexdigest(),
            "--pins", str(self.pins), "--pins-sha256", sha256(raw_pins).hexdigest(),
            "--manifest-sha256", manifest_sha or sha256(pinned[MANIFEST]).hexdigest(),
            *guarded, *pack_inputs, *pri_readback,
        ], capture_output=True, timeout=8, check=False)

    def assert_refusal(self, outcome: subprocess.CompletedProcess[bytes], cause: bytes) -> None:
        self.assertEqual(outcome.returncode, 1, outcome.stderr)
        self.assertEqual(outcome.stdout, b"")
        self.assertIn(cause, outcome.stderr)
        self.assertNotIn(b"Traceback", outcome.stderr)

    def test_exact_unsigned_profile(self) -> None:
        scripts: Path = self.root / "scripts"
        scripts.mkdir()
        for name in (SCRIPT.name, "check_package.py"):
            shutil.copyfile(SCRIPT.with_name(name), scripts / name)
        outcome: subprocess.CompletedProcess[bytes] = self.run_reader(script=scripts / SCRIPT.name)
        self.assertEqual(outcome.returncode, 0, outcome.stderr)
        self.assertEqual({path.name for path in scripts.iterdir()}, {SCRIPT.name, "check_package.py"})
        self.assertEqual(outcome.stderr, b"")
        receipt: dict[str, object] = json.loads(outcome.stdout)
        self.assertEqual(receipt["status"], "unsigned-combined-artworklab-checked")
        self.assertNotIn("startup_inventory", receipt)
        self.assertNotIn("input_set_sha256", receipt)
        self.assertNotIn("pri_readback_sha256", receipt)
        self.assertNotIn("recovery_dependency_target", receipt)
        self.assertEqual((receipt["payload_count"], receipt["artwork_count"]), (56, 51))
        members: dict[str, dict[str, int | str]] = receipt["members"]
        self.assertEqual(set(members), self.data.keys() | {BLOCK_MAP, CONTENT_TYPES})
        catalog: bytes = b""
        for name, value in sorted(self.data.items()):
            observed: str = sha256(value).hexdigest()
            self.assertEqual(members[name], {"bytes": len(value), "sha256": observed})
            catalog += f"{name}\t{len(value)}\t{observed}\n".encode("ascii")
        self.assertEqual(receipt["payload_sha256"], sha256(catalog).hexdigest())

        image_names: tuple[str, str, str] = (UI, ENGINE, BROKER)
        artwork_names: set[str] = set(self.data) - {MANIFEST, PRI, *image_names}
        self.assertEqual(len(artwork_names), 51)
        expected_formats: dict[str, str] = {
            MANIFEST: "xml",
            PRI: "pri",
            **{name: "pe32+" for name in image_names},
            **{name: "png" for name in artwork_names},
        }
        self.assertEqual(receipt["signing_inventory"], {
            "verification": "not-run",
            "package": {"format": "msix", "signature_requirement": "package-signature"},
            "payload": {
                name: {
                    "format": kind,
                    "signature_requirement": (
                        "embedded-authenticode" if name in image_names else "package-signature"
                    ),
                }
                for name, kind in expected_formats.items()
            },
        })

    def complete_pri_args(self) -> tuple[str, ...]:
        fixture: ArtworkPayloadInputs = ArtworkPayloadInputs()
        self.addCleanup(fixture.doCleanups)
        fixture.setUp()
        self.data[PRI] = fixture.pri
        name: str
        row: dict[str, object]
        for name, row in fixture.pri_report["rows"].items():
            packaged_art: bytes = self.data[name]
            row.update(bytes=len(packaged_art), sha256=sha256(packaged_art).hexdigest())
        return ("--pri-readback", str(fixture.pri_dir), "--pri-receipt-sha256", fixture.write_pri_receipt())

    def current_pack_args(self) -> tuple[str, ...]:
        return self.frozen_pack_args({name: sha256(data).hexdigest() for name, data in self.data.items()})

    def test_checks_complete_pri_readback_against_archived_members(self) -> None:
        pri_readback: tuple[str, ...] = self.complete_pri_args()
        outcome: subprocess.CompletedProcess[bytes] = self.run_reader(
            pack_inputs=self.current_pack_args(), pri_readback=pri_readback,
        )
        self.assertEqual(outcome.returncode, 0, outcome.stderr)
        self.assertEqual(outcome.stderr, b"")
        receipt: dict[str, Any] = json.loads(outcome.stdout)
        self.assertEqual(receipt["pri_readback_sha256"], pri_readback[-1])
        self.assertEqual(receipt["members"][PRI]["sha256"], sha256(self.data[PRI]).hexdigest())

    def test_historical_readback_accepts_rebuilt_pri_and_artwork_with_current_pack_pins(self) -> None:
        self.complete_pri_args()
        original: dict[str, bytes] = self.data.copy()
        member: str
        for member in (PRI, "Assets/PackageLogo.png"):
            with self.subTest(member=member):
                self.data = {**original, member: original[member] + b"repinned member"}
                outcome: subprocess.CompletedProcess[bytes] = self.run_reader(pack_inputs=self.current_pack_args())
                self.assertEqual(outcome.returncode, 0, outcome.stderr)
                receipt: dict[str, Any] = json.loads(outcome.stdout)
                self.assertNotIn("pri_readback_sha256", receipt)
                self.assertEqual(receipt["members"][member]["sha256"], sha256(self.data[member]).hexdigest())

    def test_complete_pri_readback_refuses_rebuilt_pri_and_artwork_with_current_pack_pins(self) -> None:
        pri_readback: tuple[str, ...] = self.complete_pri_args()
        original: dict[str, bytes] = self.data.copy()
        member: str
        expected: bytes
        for member, expected in (
            (PRI, b"archived PRI differs from the complete PRI readback"),
            ("Assets/PackageLogo.png", b"Native PRI readback differs from the exact ArtworkLab cohort"),
        ):
            with self.subTest(member=member):
                self.data = {**original, member: original[member] + b"repinned member"}
                self.assert_refusal(
                    self.run_reader(pack_inputs=self.current_pack_args(), pri_readback=pri_readback), expected,
                )

    def test_complete_pri_readback_refuses_stale_detailed_dump(self) -> None:
        pri_readback: tuple[str, ...] = self.complete_pri_args()
        dump: Path = Path(pri_readback[1]) / "complete.xml"
        dump.write_bytes(dump.read_bytes() + b"\n")
        self.assert_refusal(
            self.run_reader(pack_inputs=self.current_pack_args(), pri_readback=pri_readback),
            b"ArtworkLab PRI or detailed dump differs from the pinned readback",
        )

    def test_complete_pri_readback_checks_its_independent_receipt_pin(self) -> None:
        pri_readback: tuple[str, ...] = self.complete_pri_args()
        receipt: Path = Path(pri_readback[1]) / "readback.json"
        receipt.write_bytes(receipt.read_bytes() + b"\n")
        self.assert_refusal(self.run_reader(pri_readback=pri_readback),
                            b"complete PRI readback receipt differs or is invalid")

    def test_complete_pri_readback_checks_same_count_qualifiers_after_repinning(self) -> None:
        pri_readback: tuple[str, ...] = self.complete_pri_args()
        directory: Path = Path(pri_readback[1])
        dump: Path = directory / "complete.xml"
        original: bytes = dump.read_bytes()
        changed: bytes = original.replace(b'value="LIGHTUNPLATED"', b'value="UNPLATED"', 1)
        self.assertNotEqual(changed, original)
        dump.write_bytes(changed)
        receipt: Path = directory / "readback.json"
        report: dict[str, object] = json.loads(receipt.read_bytes())
        report["dump_sha256"] = sha256(changed).hexdigest()
        raw: bytes = json.dumps(report).encode("utf-8")
        receipt.write_bytes(raw)
        self.assert_refusal(
            self.run_reader(pri_readback=(*pri_readback[:-1], sha256(raw).hexdigest())),
            b"ArtworkLab PRI candidate qualifiers differ",
        )

    def test_complete_pri_readback_refuses_invalid_leaf_digest_after_repinning(self) -> None:
        pri_readback: tuple[str, ...] = self.complete_pri_args()
        receipt: Path = Path(pri_readback[1]) / "readback.json"
        original: dict[str, object] = json.loads(receipt.read_bytes())
        invalid: str
        for invalid in ("missing", "wrong type"):
            with self.subTest(invalid=invalid):
                changed: dict[str, object] = original.copy()
                if invalid == "missing":
                    del changed["pri_sha256"]
                else:
                    changed["dump_sha256"] = 42
                raw: bytes = json.dumps(changed).encode("utf-8")
                receipt.write_bytes(raw)
                self.assert_refusal(self.run_reader(pri_readback=(*pri_readback[:-1], sha256(raw).hexdigest())),
                                    b"ArtworkLab PRI readback leaf digests differ")

    def test_partial_complete_pri_selection_refuses(self) -> None:
        pri_readback: tuple[str, ...] = self.complete_pri_args()
        args: tuple[str, ...]
        for args in (pri_readback[:2], pri_readback[2:]):
            with self.subTest(args=args):
                self.assert_refusal(self.run_reader(pri_readback=args),
                                    b"complete PRI readback requires a directory and digest")

    def test_partial_guarded_startup_selection_refuses(self) -> None:
        self.assert_refusal(self.run_reader(guarded=("--guarded-ui-sha256", "0" * 64)),
                            b"guarded startup requires both pinned link receipts")

    def test_recovery_dependency_target_requires_guarded_readback(self) -> None:
        self.assert_refusal(self.run_reader(guarded=("--recovery-dependency-target",)),
                            b"the recovery dependency target requires guarded startup evidence")

    def test_guarded_receipt_must_name_the_archived_ui(self) -> None:
        ui_receipt: Path = self.root / "verification.json"
        map_data: bytes = b"fixture linker map"
        link_map: Path = self.root / "entry.map"
        link_map.write_bytes(map_data)
        report: dict[str, object] = {
            "status": "passed",
            "native_windows_execution": "not performed",
            "artifact": {
                "sha256": sha256(header(b"previous-ui")).hexdigest(),
                "component_role": "ui", "source_state": "fixture",
                "profile": "release", "target": "x86_64-pc-windows-msvc",
            },
            "ui_preentry": {
                "image_sha256": sha256(header(b"previous-ui")).hexdigest(),
                "object_sha256": sha256(b"fixture baseline object").hexdigest(),
                "map_sha256": sha256(map_data).hexdigest(),
            },
        }
        body: bytes = json.dumps(report).encode("utf-8")
        ui_receipt.write_bytes(body)
        self.assert_refusal(self.run_reader(guarded=(
            "--guarded-ui-receipt", str(ui_receipt), "--guarded-ui-sha256", sha256(body).hexdigest(),
            "--guarded-ui-link-map", str(link_map),
            "--guarded-role-receipt", str(self.root / "unused-role.json"), "--guarded-role-sha256", "0" * 64,
            "--guarded-ui-source-sha256", "0" * 64,
        )), b"guarded UI link receipt differs from the archived UI")

    def frozen_pack_args(self, members: dict[str, str], *, sdk: dict[str, str] | None = None) -> tuple[str, ...]:
        """Write the fixed stager inventory shape and pin its original bytes."""
        inventory: Path = self.root / "input-set.json"
        sdk_pins: dict[str, str] = SDK_SHA256 if sdk is None else sdk
        data: bytes = (json.dumps({"sdk": sdk_pins, "payload": members}, sort_keys=True) + "\n").encode("utf-8")
        inventory.write_bytes(data)
        return ("--input-set", str(inventory), "--input-set-sha256", sha256(data).hexdigest())

    def test_frozen_pack_input_inventory_agrees_with_independent_pins(self) -> None:
        frozen_payload: dict[str, str] = {
            name: sha256(value).hexdigest() for name, value in self.data.items()
        }
        args: tuple[str, ...] = self.frozen_pack_args(frozen_payload)
        healthy: subprocess.CompletedProcess[bytes] = self.run_reader(pack_inputs=args)
        self.assertEqual(healthy.returncode, 0, healthy.stderr)
        report: dict[str, object] = json.loads(healthy.stdout)
        self.assertEqual(report["input_set_sha256"], args[-1])
        original_archive: bytes = self.package.read_bytes()
        original_pins: bytes = self.pins.read_bytes()

        sdk: dict[str, str] = {**SDK_SHA256, "opcservices.dll": sha256(b"other SDK selection").hexdigest()}
        self.assert_refusal(self.run_reader(pack_inputs=self.frozen_pack_args(frozen_payload, sdk=sdk)),
                            b"frozen input set SDK digests differ from the admitted packer")
        self.assertEqual(self.package.read_bytes(), original_archive)
        self.assertEqual(self.pins.read_bytes(), original_pins)

        name: str
        for name in (MANIFEST, UI):
            with self.subTest(wrong_frozen_member=name):
                crossed: dict[str, str] = {**frozen_payload, name: sha256(b"other authored bytes").hexdigest()}
                outcome: subprocess.CompletedProcess[bytes] = self.run_reader(
                    pack_inputs=self.frozen_pack_args(crossed),
                )
                self.assert_refusal(outcome, b"frozen pack inputs differ from independent member pins")
                self.assertEqual(self.package.read_bytes(), original_archive)
                self.assertEqual(self.pins.read_bytes(), original_pins)

        self.frozen_pack_args(frozen_payload)
        for incomplete in (args[:2], args[2:]):
            with self.subTest(incomplete=incomplete[0]):
                self.assert_refusal(self.run_reader(pack_inputs=incomplete), b"pack inputs require a path and digest")
        self.assert_refusal(self.run_reader(pack_inputs=(*args[:-1], "0" * 64)),
                            b"frozen input set SHA-256 differs")

    def test_guarded_archive_joins_both_original_service_roles(self) -> None:
        role_receipt: Path = self.root / "cross-artwork-roles.json"
        images: dict[str, bytes]
        role_report: dict[str, object]
        images, _, role_report = write_guarded_role_export(self.root / "cross-artwork-roles-artifacts")
        service_source: str = "tools/windows-service-fixture/msix/service_entry.c"
        service_sources: dict[str, str] = {**GUARDED_ROLE_SOURCES, service_source: "a" * 64}
        ui_sources: dict[str, str] = {**GUARDED_ROLE_SOURCES, "metadata/product.toml": "9" * 64}
        # Derive the independent pin once from the original fixture roster.
        source_pairs: str = ",".join(f'"{name}":"{pin}"' for name, pin in sorted(ui_sources.items()))
        source_pin: str = sha256(("{" + source_pairs + "}").encode("ascii")).hexdigest()
        role_report["source_sha256"] = service_sources
        role_bytes: bytes = json.dumps(role_report).encode("utf-8")
        role_receipt.write_bytes(role_bytes)
        role_pin: str = sha256(role_bytes).hexdigest()
        gui: bytearray = _ui_resource_image(version_resource(), _MANIFEST)
        struct.pack_into("<I", gui, 0x98 + 16, 0x1010)
        self.data.update(images)
        self.data[UI] = bytes(gui)

        gate_pin: str = sha256(b"fixture UI gate").hexdigest()
        mapping: bytes = (
            " Preferred load address is 0000000140000000\n"
            "  Address         Publics by Value              Rva+Base               Lib:Object\n"
            f" 0001:00000010 nevrotick_ui_entry 0000000140001010 nevrotick-ui-entry-{gate_pin}.obj\n"
            " 0001:00000030 mainCRTStartup 0000000140001030 msvcrt:exe_main.obj\n"
            " entry point at         0001:00000010\n"
        ).encode("ascii")
        link_map: Path = self.root / "ui.map"
        link_map.write_bytes(mapping)
        image_pin: str = sha256(gui).hexdigest()
        ui_report: dict[str, object] = {
            "status": "passed", "native_windows_execution": "not performed",
            "dependency_profile": "default",
            "source_sha256": ui_sources, "checker_sha256": GUI_CHECKERS,
            "windows_metadata": ui_metadata_success(),
            "lanes": ui_version_lanes(gate_pin),
            "artifact": {
                "component_role": "ui", "source_state": "fixture", "profile": "release",
                "target": "x86_64-pc-windows-msvc", "sha256": image_pin,
            },
            "ui_preentry": {
                "image_sha256": image_pin, "object_sha256": gate_pin, "map_sha256": sha256(mapping).hexdigest(),
                "entry_rva": 0x1010, "crt_startup_rva": 0x1030, "image_base": 0x140000000,
                "tls_callback_table_rva": 0, "direct_import_modules": [],
            },
            "ui_versioninfo": {
                "tools": ui_version_tools(), "rc_sha256": "5" * 64, "res_sha256": "3" * 64,
                "image_sha256": image_pin,
                "pe_declarations": PE.pe_image_declarations(bytes(gui), Path(UI), subsystem="gui", imports=True),
                "fixed": list(_FIXED), "translation": [1033, 1200],
                "strings": {"FileDescription": _DESCRIPTION, "OriginalFilename": UI},
                "execution_manifest": {
                    "level": "asInvoker", "ui_access": False, "sha256": sha256(_MANIFEST).hexdigest(),
                },
            },
        }
        ui_receipt: Path = self.root / "ui.json"

        def write_receipt(
            report: dict[str, object], service_pin: str = role_pin, ui_source_pin: str = source_pin,
        ) -> tuple[str, ...]:
            body: bytes = json.dumps(report).encode("utf-8")
            ui_receipt.write_bytes(body)
            return (
                "--guarded-ui-receipt", str(ui_receipt), "--guarded-ui-sha256", sha256(body).hexdigest(),
                "--guarded-ui-link-map", str(link_map),
                "--guarded-role-receipt", str(role_receipt), "--guarded-role-sha256", service_pin,
                "--guarded-ui-source-sha256", ui_source_pin,
            )

        guarded: tuple[str, ...] = write_receipt(ui_report)
        pack_inputs: tuple[str, ...] = self.frozen_pack_args({
            name: sha256(data).hexdigest() for name, data in self.data.items()
        })
        healthy: subprocess.CompletedProcess[bytes] = self.run_reader(guarded=guarded, pack_inputs=pack_inputs)
        self.assertEqual(healthy.returncode, 0, healthy.stderr)
        default_receipt: dict = json.loads(healthy.stdout)
        self.assertEqual(default_receipt["input_set_sha256"], pack_inputs[-1])
        self.assertNotIn("recovery_dependency_target", default_receipt)
        self.assertNotIn("calendar_source", default_receipt["startup_inventory"])
        observed: dict[str, dict[str, object]] = default_receipt["startup_inventory"]["members"]
        self.assertEqual(set(observed), {UI, ENGINE, BROKER})
        self.assertEqual(observed[UI]["crt_startup_rva"], 0x1030)
        self.assertEqual(default_receipt["startup_inventory"]["service_link_receipt_sha256"], role_pin)
        for member in (ENGINE, BROKER):
            self.assertEqual(observed[member], {
                "sha256": sha256(images[member]).hexdigest(), "entry_rva": 0x1010,
                "image_base": 0x140000000, "tls_callback_table_rva": 0, "direct_import_modules": [],
            })
        original_package: bytes = self.package.read_bytes()
        original_pins: bytes = self.pins.read_bytes()
        self.assert_guarded_version_evidence(ui_report, write_receipt, healthy.stdout, pack_inputs)

        ke_report: dict[str, object] = {**ui_report, "dependency_profile": "engine-ke-association"}
        ke_healthy: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(ke_report), pack_inputs=pack_inputs,
        )
        self.assertEqual(ke_healthy.returncode, 0, ke_healthy.stderr)
        self.assert_paired_readback_evidence(ui_report, write_receipt, pack_inputs)
        self.assert_paired_readback_evidence(ke_report, write_receipt, pack_inputs)
        omitted: set[str] = {"crates/nevrotick-engine/src/series.rs", "scripts/verify.py"}
        self.assertTrue(omitted <= service_sources.keys())
        joint_omission: bytes = json.dumps({
            **role_report, "source_sha256": {name: pin for name, pin in service_sources.items() if name not in omitted},
        }).encode()
        role_receipt.write_bytes(joint_omission)
        self.assert_refusal(self.run_reader(
            guarded=write_receipt(ke_report, sha256(joint_omission).hexdigest()), pack_inputs=pack_inputs,
        ), b"guarded service link evidence refused")
        self.assertEqual(self.package.read_bytes(), original_package)
        self.assertEqual(self.pins.read_bytes(), original_pins)
        role_receipt.write_bytes(role_bytes)
        restored: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(ke_report), pack_inputs=pack_inputs,
        )
        self.assertEqual((restored.returncode, restored.stdout, restored.stderr), (0, ke_healthy.stdout, b""))

        for field, claim in (("pdb_identity", []), ("selected_preentry_owner", "toolchain")):
            with self.subTest(broker_field=field):
                altered: dict = json.loads(role_bytes)
                altered["artifacts"][BROKER.removesuffix(".exe")][field] = claim
                altered_bytes: bytes = json.dumps(altered).encode("utf-8")
                role_receipt.write_bytes(altered_bytes)
                changed_args = write_receipt(ui_report, sha256(altered_bytes).hexdigest())
                self.assert_refusal(self.run_reader(guarded=changed_args, pack_inputs=pack_inputs),
                                    b"guarded service link evidence refused")
                self.assertEqual(self.package.read_bytes(), original_package)
                self.assertEqual(self.pins.read_bytes(), original_pins)
        role_receipt.write_bytes(role_bytes)
        self.assert_refusal(self.run_reader(guarded=guarded[:-2]),
                            b"the original UI map and the UI source digest")

        map_only: dict[str, object] = deepcopy(ui_report)
        map_versioninfo: object = map_only["ui_versioninfo"]
        if type(map_versioninfo) is not dict:
            self.fail("guarded UI fixture is missing its version information")
        map_versioninfo["static_imports"] = {"direct": [], "delay": []}
        current_map_claim: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(map_only),
        )
        self.assertEqual(current_map_claim.returncode, 0, current_map_claim.stderr)
        map_versioninfo["static_imports"] = {"direct": ["kernel32.dll"], "delay": []}
        self.assert_refusal(self.run_reader(guarded=write_receipt(map_only)),
                            b"guarded UI static imports differ from the archived PE")

        downgraded: bytearray = gui.copy()
        # Keep CET compatibility and clear only the strict marker in the debug payload.
        struct.pack_into("<I", downgraded, 0x340, 1)
        mismatched: dict[str, object] = deepcopy(ui_report)
        changed_image: bytes = bytes(downgraded)
        changed_pin: str = sha256(changed_image).hexdigest()
        mismatched["artifact"]["sha256"] = changed_pin
        mismatched["ui_preentry"]["image_sha256"] = changed_pin
        mismatched["ui_versioninfo"]["image_sha256"] = changed_pin
        mismatched["ui_versioninfo"]["pe_declarations"]["image_sha256"] = changed_pin
        self.data[UI] = changed_image
        self.assert_refusal(self.run_reader(guarded=write_receipt(mismatched)), b"Strict CET compatibility")
        self.data[UI] = bytes(gui)
        mismatched = deepcopy(ui_report)
        mismatched["ui_versioninfo"]["pe_declarations"]["extended_dll_characteristics"] = 3.0
        self.assert_refusal(self.run_reader(guarded=write_receipt(mismatched)),
                            b"guarded UI PE declarations differ from the archived PE")

        self.assert_guarded_archive_checks_original_object(ui_report, link_map, write_receipt)
        self.run_reader(guarded=write_receipt(ui_report))
        original_archive: bytes = self.package.read_bytes()
        crossed: dict[str, object] = {**role_report, "source_sha256": {**service_sources, "Cargo.lock": "0" * 64}}
        crossed_bytes: bytes = json.dumps(crossed).encode("utf-8")
        role_receipt.write_bytes(crossed_bytes)
        with self.subTest(service_source="Cargo.lock"):
            result: subprocess.CompletedProcess[bytes] = self.run_reader(
                guarded=write_receipt(ui_report, sha256(crossed_bytes).hexdigest()),
            )
            self.assertEqual(self.package.read_bytes(), original_archive)
            self.assert_refusal(result, b"guarded service link evidence refused")

        shared: str = "crates/nevrotick-ui/src/native_tray.rs"
        incomplete_service: dict[str, str] = service_sources.copy()
        del incomplete_service[shared]
        incomplete_service_bytes: bytes = json.dumps({**role_report, "source_sha256": incomplete_service}).encode("utf-8")
        role_receipt.write_bytes(incomplete_service_bytes)
        incomplete_service_pin: str = sha256(incomplete_service_bytes).hexdigest()
        self.assert_refusal(self.run_reader(guarded=write_receipt(ui_report, incomplete_service_pin)),
                            b"guarded service link evidence refused")
        incomplete_ui: dict[str, str] = ui_sources.copy()
        del incomplete_ui[shared]
        altered_sources: dict[str, str]
        for altered_sources in (incomplete_ui, {**incomplete_ui, service_source: service_sources[service_source]}):
            with self.subTest(ui_source_count=len(altered_sources)):
                altered_report: dict[str, object] = {**ui_report, "source_sha256": altered_sources}
                result = self.run_reader(guarded=write_receipt(altered_report, incomplete_service_pin))
                self.assertEqual(self.package.read_bytes(), original_archive)
                self.assert_refusal(result, b"guarded UI source map SHA-256 differs")
        role_receipt.write_bytes(role_bytes)

        field: str
        replacement: object
        for field, replacement in (
            ("strings", {"FileDescription": "Altered description", "OriginalFilename": UI}),
            ("fixed", [*_FIXED[:9], True, *_FIXED[10:]]),
            ("translation", [1033.0, 1200]),
            ("execution_manifest", {"level": "asInvoker", "ui_access": 0,
                                    "sha256": sha256(_MANIFEST).hexdigest()}),
            ("execution_manifest", {"level": "asInvoker", "ui_access": False, "sha256": "0" * 64}),
            ("image_sha256", "0" * 64),
        ):
            with self.subTest(resource_field=field, replacement=replacement):
                altered: dict[str, object] = deepcopy(ui_report)
                altered["ui_versioninfo"][field] = replacement
                self.assert_refusal(self.run_reader(guarded=write_receipt(altered)),
                                    b"guarded UI resource facts differ from the archived PE")

        guarded = write_receipt(ui_report)
        service: str
        original: bytes
        for service, original in images.items():
            with self.subTest(service=service):
                self.data[service] = original + b"\0"
                self.assert_refusal(self.run_reader(guarded=guarded),
                                    b"archived service differs from guarded link: " + service.encode("ascii"))
            self.data[service] = original

        self.assert_guarded_calendar(
            ui_report, ui_sources, role_report, service_sources, role_receipt, original_archive, write_receipt,
        )
        self.assert_recovery_dependency_target_profile(write_receipt(ui_report), default_receipt)

    def assert_ui_export_receipt(
        self,
        report: dict[str, object],
        write_receipt: Callable[[dict[str, object]], tuple[str, ...]],
        pack_inputs: tuple[str, ...],
    ) -> None:
        """Re-pin the private receipt while keeping every package member unchanged."""
        claimed: dict[str, object] = deepcopy(report)
        artifact: object = claimed["artifact"]
        if type(artifact) is not dict:
            self.fail("guarded UI fixture is missing its artifact")
        image: str = "original/" + UI
        artifact["path"] = image
        guarded: tuple[str, ...] = write_receipt(claimed)
        admitted: subprocess.CompletedProcess[bytes] = self.run_reader(guarded=guarded, pack_inputs=pack_inputs)
        self.assertEqual(admitted.returncode, 0, admitted.stderr)
        self.assertEqual(admitted.stderr, b"")
        self.assertEqual(json.loads(admitted.stdout)["startup_inventory"]["ui_link_receipt_sha256"], guarded[3])
        package: bytes = self.package.read_bytes()
        pins: bytes = self.pins.read_bytes()
        for path in ("original/" + ENGINE, "original/" + UI + "/", "wrong\0/" + UI, None):
            with self.subTest(image=path):
                artifact["path"] = path
                refused: subprocess.CompletedProcess[bytes] = self.run_reader(
                    guarded=write_receipt(claimed), pack_inputs=pack_inputs,
                )
                self.assertEqual((refused.returncode, refused.stdout, refused.stderr), (
                    1, b"", b"Combined fixture package refused: guarded UI image name differs from the archived executable\n",
                ))
                self.assertEqual(self.package.read_bytes(), package)
                self.assertEqual(self.pins.read_bytes(), pins)
        # The synthetic UI image declares this PDB leaf and GUID, with age one.
        pdb: str = UI.replace("-", "_").removesuffix(".exe") + ".pdb"
        symbol: dict[str, object] = {
            "path": "original/" + pdb,
            "sha256": "b" * 64, "guid": "12345678-9abc-def0-1234-56789abcdef0", "age": 1,
        }
        # Older symbol receipts identify the PE by its digest alone.
        del artifact["path"]
        artifact["symbols"] = symbol
        legacy: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(claimed), pack_inputs=pack_inputs,
        )
        self.assertEqual((legacy.returncode, legacy.stderr), (0, b""))
        artifact["path"] = "relocated\\" + UI
        paired: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(claimed), pack_inputs=pack_inputs,
        )
        self.assertEqual((paired.returncode, paired.stderr), (0, b""))
        for value in (
            {**symbol, "age": 2}, {**symbol, "age": True}, {**symbol, "age": 1.0},
            {**symbol, "guid": "12345678-9abc-def0-1234-56789abcdef1"},
            {**symbol, "path": "original/" + UI.removesuffix(".exe") + ".pdb"},
            {**symbol, "path": "wrong\0/" + pdb},
            {**symbol, "sha256": "b" * 63}, {}, None,
        ):
            with self.subTest(symbols=value):
                artifact["symbols"] = value
                result: subprocess.CompletedProcess[bytes] = self.run_reader(
                    guarded=write_receipt(claimed), pack_inputs=pack_inputs,
                )
                self.assert_refusal(result, b"guarded UI symbol receipt differs from the archived PE")
                self.assertNotIn(b"original/", result.stderr)
                self.assertEqual(self.package.read_bytes(), package)
                self.assertEqual(self.pins.read_bytes(), pins)
        artifact["symbols"] = symbol
        restored: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(claimed), pack_inputs=pack_inputs,
        )
        self.assertEqual((restored.returncode, restored.stdout, restored.stderr), (0, paired.stdout, b""))

    def assert_guarded_version_evidence(
        self,
        report: dict[str, object],
        write_receipt: Callable[[dict[str, object]], tuple[str, ...]],
        original_stdout: bytes,
        pack_inputs: tuple[str, ...] = (),
    ) -> None:
        """Recheck the same archive with repinned UI evidence and restore the admitted report."""
        package: bytes = self.package.read_bytes()
        pins: bytes = self.pins.read_bytes()
        entry: object = report["ui_preentry"]
        if type(entry) is not dict:
            self.fail("guarded UI fixture is missing its entry evidence")
        self.assert_ui_export_receipt(report, write_receipt, pack_inputs)
        for fact, changed in changed_ui_version_reports(report):
            with self.subTest(version=fact, entry_object="object_artifact" in entry):
                result: subprocess.CompletedProcess[bytes] = self.run_reader(
                    guarded=write_receipt(changed), pack_inputs=pack_inputs,
                )
                self.assert_refusal(result, b"guarded UI build input evidence refused")
                self.assertNotIn(b"/fixture/", result.stderr)
                self.assertEqual(self.package.read_bytes(), package)
                self.assertEqual(self.pins.read_bytes(), pins)
        restored: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(report), pack_inputs=pack_inputs,
        )
        self.assertEqual(restored.returncode, 0, restored.stderr)
        self.assertEqual(restored.stdout, original_stdout)

    def assert_paired_readback_evidence(
        self,
        report: dict[str, object],
        write_receipt: Callable[[dict[str, object]], tuple[str, ...]],
        pack_inputs: tuple[str, ...],
    ) -> None:
        """Reach the real archive consumer with consistent and inconsistent paired command claims."""
        paired: dict[str, object] = with_observe_version_commands(report)
        healthy: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(paired), pack_inputs=pack_inputs,
        )
        self.assertEqual((healthy.returncode, healthy.stderr), (0, b""))
        package: bytes = self.package.read_bytes()
        pins: bytes = self.pins.read_bytes()
        fact: str
        altered: dict[str, object]
        for fact, altered in crossed_generations(paired):
            with self.subTest(profile=report["dependency_profile"], generation=fact):
                rejected: subprocess.CompletedProcess[bytes] = self.run_reader(
                    guarded=write_receipt(altered), pack_inputs=pack_inputs,
                )
                self.assert_refusal(rejected, b"guarded UI build input evidence refused")
                self.assertEqual(self.package.read_bytes(), package)
                self.assertEqual(self.pins.read_bytes(), pins)
        for fact, _, altered in changed_paired_readbacks(paired):
            with self.subTest(profile=report["dependency_profile"], fact=fact):
                result: subprocess.CompletedProcess[bytes] = self.run_reader(
                    guarded=write_receipt(altered), pack_inputs=pack_inputs,
                )
                self.assert_refusal(result, b"guarded UI build input evidence refused")
                self.assertNotIn(b"/fixture/", result.stderr)
                self.assertEqual(self.package.read_bytes(), package)
                self.assertEqual(self.pins.read_bytes(), pins)
        restored: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(paired), pack_inputs=pack_inputs,
        )
        self.assertEqual((restored.returncode, restored.stdout, restored.stderr), (0, healthy.stdout, b""))
        write_receipt(report)

    def assert_guarded_calendar(
        self,
        ui_report: dict[str, object],
        ui_sources: dict[str, str],
        role_report: dict[str, object],
        service_sources: dict[str, str],
        role_receipt: Path,
        original_archive: bytes,
        write_receipt: Callable[[dict[str, object], str, str], tuple[str, ...]],
    ) -> None:
        """Challenge the exact calendar lane without changing the packaged images."""
        generated: str = "crates/time-domain/src/leap/generated.rs"
        generator: str = "tools/leap-data/generate.py"
        calendar_pins: dict[str, str] = {
            name: sha256((SCRIPT.parents[3] / name).read_bytes()).hexdigest()
            for name in (
                generated, generator, "tools/leap-data/provenance.json",
                "tools/leap-data/inputs/iana-2026f-leap-seconds.list", "tools/leap-data/LICENSE.iana",
            )
        }
        calendar: dict[str, object] = {"data_revision": 1, "source_sha256": calendar_pins}
        lane: dict[str, object] = {
            "lane": "windows-msix-calendar-source", "exit_code": 0, "failure": None,
            "command": ["python3", "-I", "-B", generator, "--check", "--output", generated],
        }
        current_sources: dict[str, str] = {**ui_sources, **calendar_pins}
        source_pairs: str = ",".join(f'"{name}":"{pin}"' for name, pin in sorted(current_sources.items()))
        source_pin: str = sha256(("{" + source_pairs + "}").encode("ascii")).hexdigest()
        old_role_bytes: bytes = role_receipt.read_bytes()
        role_bytes: bytes = json.dumps({
            **role_report, "source_sha256": {**service_sources, generated: calendar_pins[generated]},
        }).encode("utf-8")
        role_receipt.write_bytes(role_bytes)
        role_pin: str = sha256(role_bytes).hexdigest()
        original_lanes: list[dict[str, object]] = ui_report["lanes"]
        current: dict[str, object] = {
            **ui_report, "source_sha256": current_sources,
            "msix_assembly_inputs": {"calendar_source": calendar}, "lanes": [*original_lanes, lane],
        }
        faults: tuple[tuple[str, dict[str, object], bytes], ...] = (
            ("missing lane", {"lanes": original_lanes}, b"requires one executed calendar source check"),
            ("wrong command", {"lanes": [*original_lanes, {**lane, "command": ["python3"]}]},
             b"did not pass as configured"),
            ("wrong revision", {"msix_assembly_inputs": {"calendar_source": {**calendar, "data_revision": 2}}},
             b"differs from the checked generation"),
            ("missing claim", {"msix_assembly_inputs": {}}, b"differs from the checked generation"),
        )
        name: str
        change: dict[str, object]
        diagnostic: bytes
        for name, change, diagnostic in faults:
            with self.subTest(calendar=name):
                result: subprocess.CompletedProcess[bytes] = self.run_reader(
                    guarded=write_receipt({**current, **change}, role_pin, source_pin),
                )
                self.assertEqual(self.package.read_bytes(), original_archive)
                self.assert_refusal(result, diagnostic)
        restored: subprocess.CompletedProcess[bytes] = self.run_reader(
            guarded=write_receipt(current, role_pin, source_pin),
        )
        self.assertEqual(restored.returncode, 0, restored.stderr)
        self.assertEqual(self.package.read_bytes(), original_archive)
        self.assertEqual(json.loads(restored.stdout)["startup_inventory"].get("calendar_source"), calendar)
        role_receipt.write_bytes(old_role_bytes)

    def assert_guarded_archive_checks_original_object(
        self,
        report: dict[str, object],
        link_map: Path,
        write_receipt: Callable[[dict[str, object]], tuple[str, ...]],
    ) -> None:
        """Verify archived UI against the declared private compiler object."""
        original: bytes = self.data[UI]
        original_map: bytes = link_map.read_bytes()
        linked: bytearray
        object_bytes: bytes
        map_text: str
        linked, object_bytes, map_text = linked_ui_entry_fixture(_ui_resource_image(version_resource(), _MANIFEST))
        image: bytes = bytes(linked)
        image_pin: str = sha256(image).hexdigest()
        object_leaf: str = "nevrotick-ui-entry.obj"
        object_path: Path = link_map.with_name(object_leaf)
        asserted: dict[str, object] = deepcopy(report)
        asserted["artifact"]["sha256"] = image_pin
        asserted["ui_versioninfo"]["image_sha256"] = image_pin
        asserted["ui_versioninfo"]["pe_declarations"] = PE.pe_image_declarations(
            image, Path(UI), subsystem="gui", imports=True,
        )
        asserted["ui_versioninfo"]["static_imports"] = {"direct": ["kernel32.dll"], "delay": []}
        asserted["lanes"] = ui_version_lanes(sha256(object_bytes).hexdigest())
        asserted["ui_preentry"] = {
            **PE.ui_linked_entry_declarations(image, map_text, entry_object=object_bytes),
            "image_sha256": image_pin, "object_sha256": sha256(object_bytes).hexdigest(),
            "map_sha256": sha256(map_text.encode("utf-8")).hexdigest(),
            "map_artifact": "nevrotick-ui-entry.map", "object_artifact": object_leaf,
        }
        try:
            self.data[UI] = image
            link_map.write_text(map_text, encoding="utf-8")
            guarded: tuple[str, ...] = write_receipt(asserted)
            self.assert_refusal(self.run_reader(guarded=guarded),
                                b"archived UI failed guarded PE/map/object readback")
            object_path.write_bytes(object_bytes)
            healthy: subprocess.CompletedProcess[bytes] = self.run_reader(guarded=guarded)
            self.assertEqual(healthy.returncode, 0, healthy.stderr)
            observed: dict[str, object] = json.loads(healthy.stdout)
            self.assertTrue(observed["startup_inventory"]["ui_entry_object_verified"])
            self.assertNotIn(object_leaf, observed["members"])
            self.assert_guarded_version_evidence(asserted, write_receipt, healthy.stdout)

            false_imports: dict[str, list[str]] | None
            for false_imports in (
                {"direct": ["user32.dll"], "delay": []},
                {"direct": ["kernel32.dll"], "delay": ["user32.dll"]},
                None,
            ):
                with self.subTest(static_imports=false_imports):
                    mismatched: dict[str, object] = deepcopy(asserted)
                    versioninfo: object = mismatched["ui_versioninfo"]
                    if type(versioninfo) is not dict:
                        self.fail("guarded UI fixture is missing its version information")
                    if false_imports is None:
                        del versioninfo["static_imports"]
                    else:
                        versioninfo["static_imports"] = false_imports
                    self.assert_refusal(
                        self.run_reader(guarded=write_receipt(mismatched)),
                        b"guarded UI static imports differ from the archived PE",
                    )
            guarded = write_receipt(asserted)
            restored_imports: subprocess.CompletedProcess[bytes] = self.run_reader(guarded=guarded)
            self.assertEqual(restored_imports.returncode, 0, restored_imports.stderr)
            self.assertEqual(restored_imports.stdout, healthy.stdout)

            crossed_map: bytes = map_text.replace(
                "msvcrt:gs_support.obj", "foreign:gs_support.obj").encode("utf-8")
            self.assertNotEqual(crossed_map, map_text.encode("utf-8"))
            crossed: dict[str, object] = deepcopy(asserted)
            crossed["ui_preentry"]["map_sha256"] = sha256(crossed_map).hexdigest()
            link_map.write_bytes(crossed_map)
            self.assert_refusal(self.run_reader(guarded=write_receipt(crossed)),
                                b"archived UI failed guarded PE/map/object readback")
            link_map.write_text(map_text, encoding="utf-8")
            guarded = write_receipt(asserted)
            restored: subprocess.CompletedProcess[bytes] = self.run_reader(guarded=guarded)
            self.assertEqual(restored.returncode, 0, restored.stderr)

            object_path.write_bytes(object_bytes + b"tampered")
            self.assert_refusal(self.run_reader(guarded=guarded),
                                b"archived UI failed guarded PE/map/object readback")
        finally:
            object_path.unlink(missing_ok=True)
            self.data[UI] = original
            link_map.write_bytes(original_map)

    def assert_recovery_dependency_target_profile(self, guarded: tuple[str, ...], default_receipt: dict) -> None:
        profile: tuple[str, ...] = (*guarded, "--recovery-dependency-target")
        self.assert_refusal(self.run_reader(guarded=profile), b"combined manifest namespace bindings differ")

        namespace: bytes = b' xmlns:uap15="http://schemas.microsoft.com/appx/manifest/uap/windows10/15"'
        opt_in: bytes = b"    <uap15:DependencyTarget>true</uap15:DependencyTarget>\n"
        manifest: bytes = XML.replace(
            b' IgnorableNamespaces="uap uap10 rescap trustedlaunch desktop6"',
            namespace + b'\n IgnorableNamespaces="uap uap10 rescap trustedlaunch desktop6 uap15"',
        ).replace(b"  </Properties>\n", opt_in + b"  </Properties>\n")
        self.data[MANIFEST] = manifest
        healthy: subprocess.CompletedProcess[bytes] = self.run_reader(guarded=profile)
        self.assertEqual(healthy.returncode, 0, healthy.stderr)
        self.assertEqual(healthy.stderr, b"")
        receipt: dict = json.loads(healthy.stdout)
        self.assertIs(receipt["recovery_dependency_target"], True)
        self.assertEqual(receipt["startup_inventory"], default_receipt["startup_inventory"])
        self.assertEqual(receipt["signing_inventory"], default_receipt["signing_inventory"])
        self.assertEqual(receipt["members"][MANIFEST], {"bytes": len(manifest), "sha256": sha256(manifest).hexdigest()})
        self.assertEqual(
            {name: member for name, member in receipt["members"].items() if name not in {MANIFEST, BLOCK_MAP}},
            {name: member for name, member in default_receipt["members"].items() if name not in {MANIFEST, BLOCK_MAP}},
        )
        self.assert_refusal(self.run_reader(guarded=guarded), b"combined manifest namespace bindings differ")

        for defect, modified, diagnostic in (
            ("false", manifest.replace(b"DependencyTarget>true", b"DependencyTarget>false"), b"DependencyTarget differs"),
            ("omitted", manifest.replace(opt_in, b""), b"Properties children differ"),
            ("misplaced", manifest.replace(opt_in, b"").replace(
                b"  <Dependencies>", b"  <Dependencies>" + opt_in,
            ), b"Properties children differ"),
            ("wrong element namespace", manifest.replace(opt_in, opt_in.replace(b"uap15:", b"uap10:")),
             b"Properties children differ"),
            ("wrong root binding", manifest.replace(namespace, namespace.replace(b"/15", b"/16")),
             b"combined manifest namespace bindings differ"),
            ("missing ignorable namespace", manifest.replace(b"desktop6 uap15", b"desktop6"),
             b"combined manifest Package attributes differ"),
            ("duplicate", manifest.replace(opt_in, opt_in * 2), b"Properties children differ"),
        ):
            with self.subTest(dependency_target=defect):
                self.assertNotEqual(modified, manifest)
                # Build matching authored, archive and block-map pins for each semantic refusal.
                self.data[MANIFEST] = modified
                self.assert_refusal(self.run_reader(guarded=profile), diagnostic)

    def test_same_count_substituted_archive_member_refuses(self) -> None:
        altered: dict[str, bytes] = self.data.copy()
        altered["Assets/Unexpected.png"] = altered.pop("Assets/Square44x44Logo.targetsize-24.png")
        self.assert_refusal(self.run_reader(archive_payload=altered), b"package inventory differs")

    def test_refuses_central_member_comment_with_original_payload_and_new_archive_pin(self) -> None:
        healthy = self.run_reader()
        self.assertEqual(healthy.returncode, 0, healthy.stderr)
        self.assert_refusal(self.run_reader(comments={UI: b"note"}),
                            b"central ZIP member comment is not admitted")

    def test_unsupported_extract_version_refuses_cleanly(self) -> None:
        def version(package: bytes) -> bytes:
            offset: int = package.index(b"PK\x01\x02") + 6
            return package[:offset] + b"\xff\x00" + package[offset + 2:]

        self.assert_refusal(self.run_reader(archive_transform=version), b"unsupported ZIP extract version")

    def test_local_extract_version_mismatch_refuses(self) -> None:
        def version(package: bytes) -> bytes:
            return package[:4] + bytes([package[4] ^ 1]) + package[5:]

        self.assert_refusal(self.run_reader(archive_transform=version), b"local ZIP extract version differs")

    def test_same_count_substituted_authored_asset_refuses(self) -> None:
        original: dict[str, bytes] = self.data.copy()
        self.data["Assets/Unexpected.png"] = self.data.pop("Assets/Square44x44Logo.targetsize-24.png")
        self.assert_refusal(self.run_reader(archive_payload=original, pinned_payload=original),
                            b"authored asset inventory differs")

    def test_rebuilt_manual_service_refuses_after_all_pins_match(self) -> None:
        self.data[MANIFEST] = XML.replace(b'StartupType="disabled"', b'StartupType="manual"', 1)
        self.assert_refusal(self.run_reader(), b"nevrotick-lab-s02-engine.exe service profile attributes differ")

    def test_manifest_requires_original_independent_pin(self) -> None:
        self.data[MANIFEST] = XML + b"\n"
        self.assert_refusal(self.run_reader(manifest_sha=sha256(XML).hexdigest()),
                            b"member differs from independent source pin: AppxManifest.xml")

    def test_rebuilt_artwork_with_pe_header_refuses_after_all_pins_match(self) -> None:
        self.data["Assets/PackageLogo.png"] = header(b"artwork-header-control")
        self.assert_refusal(self.run_reader(), b"Assets/PackageLogo.png PNG signature differs")

    def test_rebuilt_pri_with_wrong_signature_refuses_after_all_pins_match(self) -> None:
        self.data[PRI] = b"wrongpri" + self.data[PRI][len(PRI_SIGNATURE):]
        self.assert_refusal(self.run_reader(), b"resources.pri PRI signature differs")

    def test_fresh_pins_and_archive_cannot_extend_pri_limit(self) -> None:
        self.data[PRI] = b"x" * (65_536 + 1)
        self.assert_refusal(self.run_reader(), b"resources.pri must be a bounded regular file")

    def test_rebuilt_pri_cannot_substitute_for_original_pin(self) -> None:
        pinned: dict[str, bytes] = self.data.copy()
        self.data[PRI] = PRI_SIGNATURE + b"changed-resource-index"
        self.assert_refusal(self.run_reader(pinned_payload=pinned),
                            b"member differs from independent source pin: resources.pri")


if __name__ == "__main__":
    unittest.main()
