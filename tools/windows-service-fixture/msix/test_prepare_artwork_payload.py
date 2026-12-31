# SPDX-License-Identifier: GPL-2.0-only
"""Check ArtworkLab selection and publication through the staging command."""

from collections.abc import Callable
from contextlib import redirect_stderr, redirect_stdout
from copy import deepcopy
from hashlib import sha256
import io
import json
from pathlib import Path
import struct
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import call, patch
import xml.etree.ElementTree as ET

import check_artwork_pri as pri_reader
import prepare_artwork_payload as producer
from test_prepare_payload import (
    check_stager_exits, observe_input_directory_close, shared_product_fixture, write_guarded_role_export,
)
from windows_pe import pe_image_declarations

sys.path.insert(0, str(producer.stage.ROOT / "scripts/tests"))
from test_windows_pe import _image, _OBSERVE_GUID, _OPTIONAL, _pdb, _UI_GUID, _ui_resource_image, linked_ui_entry_fixture
from test_windows_versioninfo import _FIXED, _MANIFEST, record, version_entry_lane, version_link_lane, version_resource

FOUNDATION: str = "http://schemas.microsoft.com/appx/manifest/foundation/windows10"
TRUSTED_LAUNCH: str = "http://schemas.microsoft.com/appx/manifest/trustedlaunch/windows10"
UAP: str = "http://schemas.microsoft.com/appx/manifest/uap/windows10"
UAP10: str = "http://schemas.microsoft.com/appx/manifest/uap/windows10/10"
DESKTOP6: str = "http://schemas.microsoft.com/appx/manifest/desktop/windows10/6"
RESCAP: str = "http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
PROPERTIES: bytes = (
    '<?xml version="1.0" encoding="utf-8"?>\n'
    f'<Properties xmlns="{FOUNDATION}" xmlns:trustedlaunch="{TRUSTED_LAUNCH}">\n'
    '  <DisplayName>Fixture display name</DisplayName>\n'
    '  <Logo>Assets\\PackageLogo.png</Logo>\n'
    '  <trustedlaunch:TrustedLaunch>true</trustedlaunch:TrustedLaunch>\n'
    '</Properties>\n'
).encode("utf-8")
GUARDED_ROLE_SOURCES: dict[str, str] = shared_product_fixture()
GUI_CHECKERS: dict[str, str] = {
    name: GUARDED_ROLE_SOURCES[name]
    for name in (*producer.verify.CHECKER_FILES, *producer.verify.UI_TEXT_CHECKER_FILES,
                 *producer.verify.UI_NATIVE_INPUT_CHECKER_FILES)
}


def ui_metadata_success() -> dict[str, str]:
    """Describe the original successful generation without any recovery attempt."""
    return {"publication": "acknowledged", "first_check": "passed", "readback": "passed"}


def ui_version_tools() -> dict[str, dict[str, str]]:
    """Use configured digests with inert host labels that readers must never open."""
    return {
        mount: {"path": "/fixture" + mount, "sha256": digest}
        for mount, (_, digest) in producer.verify.WINDOWS_UI_TOOL_PINS.items()
    }


def ui_version_lanes(entry: str | None = None) -> list[dict[str, object]]:
    """Supply the original UI command facts for an ordinary or guarded export."""
    commands: tuple[tuple[str, list[str]], ...] = (
        ("ui-versioninfo-compile", [
            "/tools/llvm/bin/llvm-rc", "/no-preprocess", "/C", "65001", "/FO",
            "/metadata-build/version.res", "--", "/metadata-input/version.rc",
        ]),
        ("ui-versioninfo-readback", [
            "/toolchain/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-readobj",
            "--file-headers", "--coff-resources", "/work/target/x86_64-pc-windows-msvc/release/nevrotick-ui.exe",
        ]),
    )
    metadata: list[dict[str, object]] = [
        {"lane": "ui-metadata-" + action, "command": [
            "python3", "-I", "-B", "metadata/pipeline/__main__.py", action, "--output", "/metadata-output/tree",
        ], "exit_code": 0, "failure": None}
        for action in ("generate", "check")
    ]
    prediction: dict[str, object] = {
        "lane": "windows-metadata-expectation", "exit_code": 0, "failure": None,
        "command": ["python3", "-I", "-B", "scripts/windows_versioninfo_expectation.py", "generation"],
    }
    ui_prediction: dict[str, object] = {
        "lane": "ui-versioninfo-expectation", "exit_code": 0, "failure": None,
        "command": ["python3", "-I", "-B", "scripts/windows_versioninfo_expectation.py", "ui"],
    }
    compile_row: tuple[str, list[str]]
    readback: tuple[str, list[str]]
    compile_row, readback = commands
    output: list[str] = ["--bind", "/fixture/compiled-ui", "/metadata-build"]
    baseline: list[dict[str, object]] = [] if entry is None else [version_entry_lane()]
    return [
        *baseline, prediction, *metadata, ui_prediction,
        {"lane": compile_row[0], "command": compile_row[1], "exit_code": 0, "failure": None,
         "sandbox_command": ["/fixture/runner", *output, "--", *compile_row[1]]},
        version_link_lane("ui", "3" * 64, entry=entry),
        {"lane": readback[0], "command": readback[1], "exit_code": 0, "failure": None,
         "sandbox_command": ["/fixture/runner", "--", *readback[1]]},
    ]


def with_observe_version_commands(report: dict[str, object]) -> dict[str, object]:
    """Extend a UI-only command fixture with the legitimate sibling operation sequence."""
    paired: dict[str, object] = deepcopy(report)
    lanes: object = paired["lanes"]
    old_version: object = paired.get("observe_versioninfo", {})
    if type(lanes) is not list or type(old_version) is not dict:
        raise AssertionError("missing paired command fixture")
    paired["observe_versioninfo"] = {
        "rc_sha256": "6" * 64, **old_version, "tools": ui_version_tools(), "res_sha256": "4" * 64,
    }
    compiler: list[str] = ["/tools/llvm/bin/llvm-rc", "/no-preprocess", "/C", "65001", "/FO",
                           "/metadata-build/version.res", "--", "/metadata-input/version.rc"]
    reader: list[str] = ["/toolchain/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-readobj",
                         "--file-headers", "--coff-resources",
                         "/work/target/x86_64-pc-windows-msvc/release/nevrotick-observe.exe"]
    lanes.extend([
        {"lane": "observe-versioninfo-expectation", "exit_code": 0, "failure": None,
         "command": ["python3", "-I", "-B", "scripts/windows_versioninfo_expectation.py", "observe"]},
        {"lane": "observe-versioninfo-compile", "exit_code": 0, "failure": None, "command": compiler,
         "sandbox_command": ["/fixture/runner", "--bind", "/fixture/compiled-observe", "/metadata-build", "--", *compiler]},
        version_link_lane("observe", "4" * 64, ke=paired["dependency_profile"] == "engine-ke-association"),
        {"lane": "observe-versioninfo-readback", "exit_code": 0, "failure": None, "command": reader,
         "sandbox_command": ["/fixture/runner", "--", *reader]},
    ])
    # Both resource compiles used the ArtworkLab fixture's generation.
    paired["msix_assembly_inputs"] = {"generation_receipt_sha256": "7" * 64}
    for role in ("ui", "observe"):
        version: object = paired[role + "_versioninfo"]
        if type(version) is not dict:
            raise AssertionError("missing version inputs")
        version["generation_sha256"] = "7" * 64
    return paired


def crossed_generations(paired: dict[str, object]) -> tuple[tuple[str, dict[str, object]], ...]:
    """Keep each compiled resource and its checked RC fixed while changing the claimed generation."""
    variants: list[tuple[str, dict[str, object]]] = []
    for role, key in (("ui_versioninfo", "generation_sha256"),
                      ("observe_versioninfo", "generation_sha256"),
                      ("msix_assembly_inputs", "generation_receipt_sha256")):
        record: object = paired[role]
        if type(record) is not dict or record[key] != "7" * 64:
            raise AssertionError("expected one shared metadata generation")
        variants.append((role, {**paired, role: {**record, key: "8" * 64}}))
        variants.append((role + "-null", {**paired, role: {**record, key: None}}))
        if role != "observe_versioninfo":
            omitted = record.copy()
            del omitted[key]
            variants.append((role + "-missing", {**paired, role: omitted}))
    for name, value in (("uppercase", "A" * 64), ("short", "7" * 63), ("boolean", True)):
        malformed: dict = deepcopy(paired)
        malformed["msix_assembly_inputs"]["generation_receipt_sha256"] = value
        malformed["ui_versioninfo"]["generation_sha256"] = value
        malformed["observe_versioninfo"]["generation_sha256"] = value
        variants.append((name, malformed))
    return tuple(variants)


def changed_paired_readbacks(report: dict[str, object]) -> tuple[tuple[str, str, dict[str, object]], ...]:
    """Vary one actual operation at a time while preserving all selected artifact bytes."""
    changes: list[tuple[str, str, dict[str, object]]] = []
    role: str
    for role in ("ui", "observe"):
        changed: dict[str, object] = deepcopy(report)
        lanes: object = changed["lanes"]
        if type(lanes) is not list:
            raise AssertionError("missing readback fixture")
        readback: dict[str, object] = next(row for row in lanes if row["lane"] == f"{role}-versioninfo-readback")
        recorded: object = readback["command"]
        actual: object = readback["sandbox_command"]
        if type(recorded) is not list or type(actual) is not list:
            raise AssertionError("missing readback command vectors")
        command: list[str] = recorded.copy()
        command[0] = "../.." + command[0]
        command[1], command[2] = command[2], command[1]
        dispatch: list[str] = actual[:-len(command)] + command
        lanes.append({**readback, "lane": "additional-readback", "command": command, "sandbox_command": dispatch})
        changes.append(("relative-" + role, "ui", changed))
    variant: str
    for variant in ("mixed-images", "repeated-image", "changed-flags"):
        changed = deepcopy(report)
        lanes = changed["lanes"]
        if type(lanes) is not list:
            raise AssertionError("missing sibling fixture")
        selected: dict[str, object] = next(row for row in lanes if row["lane"] == "ui-versioninfo-readback")
        sibling: dict[str, object] = next(row for row in lanes if row["lane"] == "observe-versioninfo-readback")
        selected_command: object = selected["command"]
        sibling_command: object = sibling["command"]
        actual = sibling["sandbox_command"]
        if type(selected_command) is not list or type(sibling_command) is not list or type(actual) is not list:
            raise AssertionError("missing sibling command vectors")
        dispatch = actual.copy()
        if variant == "mixed-images":
            dispatch.append(selected_command[-1])
        elif variant == "repeated-image":
            dispatch.append(sibling_command[-1])
        else:
            dispatch[-3], dispatch[-2] = dispatch[-2], dispatch[-3]
        sibling["sandbox_command"] = dispatch
        changes.append((variant, "observe", changed))
    return tuple(changes)


def changed_ui_version_reports(report: dict[str, object]) -> tuple[tuple[str, dict[str, object]], ...]:
    """Leave the original intact and change one producer fact per repinned receipt."""
    wrong_tool: dict[str, object] = deepcopy(report)
    version: object = wrong_tool["ui_versioninfo"]
    if type(version) is not dict:
        raise AssertionError("missing version fixture")
    missing: dict[str, object] = deepcopy(version)
    del missing["rc_sha256"]
    tools: dict[str, dict[str, str]] = version["tools"]
    reader: str = "/toolchain/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-readobj"
    tools["/tools/llvm/bin/llvm-rc"]["sha256"] = tools[reader]["sha256"]
    wrong_command: dict[str, object] = deepcopy(report)
    lanes: object = wrong_command["lanes"]
    if type(lanes) is not list:
        raise AssertionError("missing command fixture")
    readback: dict[str, object] = next(row for row in lanes if row["lane"] == "ui-versioninfo-readback")
    # The recorded command and dispatch agree and both name the wrong image.
    other: str = "/work/target/x86_64-pc-windows-msvc/release/nevrotick-observe.exe"
    for name in ("command", "sandbox_command"):
        args: object = readback[name]
        if type(args) is not list:
            raise AssertionError("missing readback fixture")
        args[-1] = other
    wrong_check: dict[str, object] = deepcopy(report)
    metadata_lanes: object = wrong_check["lanes"]
    if type(metadata_lanes) is not list:
        raise AssertionError("missing generated metadata commands")
    check: dict[str, object] = next(row for row in metadata_lanes if row["lane"] == "ui-metadata-check")
    check["exit_code"] = 1
    changes: list[tuple[str, dict[str, object]]] = []
    for label in ("ui-metadata-check", "ui-versioninfo-compile", "ui-versioninfo-readback"):
        duplicate: dict[str, object] = deepcopy(report)
        duplicate_lanes: object = duplicate["lanes"]
        if type(duplicate_lanes) is not list:
            raise AssertionError("missing command fixture")
        repeated: dict[str, object] = next(row for row in duplicate_lanes if row["lane"] == label)
        duplicate_lanes.append({**repeated, "lane": "another-build-step"})
        changes.append(("renamed-" + label.rsplit("-", 1)[1], duplicate))
    labels: tuple[str, ...] = ("ui-versioninfo-compile", "ui-versioninfo-readback", "windows-link")
    if "ui_preentry" in report:
        labels += ("ui-baseline-entry-compile",)
    for label in labels:
        duplicate = deepcopy(report)
        duplicate_lanes = duplicate["lanes"]
        repeated = next(row for row in duplicate_lanes if row["lane"] == label)
        argv: list[str] = repeated["command"].copy()
        if label == "ui-versioninfo-compile":
            argv[argv.index("65001")] = "1252"
        elif label == "ui-versioninfo-readback":
            argv[1], argv[2] = argv[2], argv[1]
        elif label == "windows-link":
            position: int = argv.index("--") if "--" in argv else len(argv)
            argv.insert(position, "--verbose")
        else:
            argv[argv.index("-O2")] = "-O1"
        dispatch: list[str] = repeated["sandbox_command"][:-len(repeated["command"])] + argv
        duplicate_lanes.append({**repeated, "lane": "another-build-step", "command": argv,
                                "sandbox_command": dispatch})
        changes.append(("renamed-varied-" + label, duplicate))
        if label == "windows-link":
            aliased: dict[str, object] = deepcopy(duplicate)
            aliased_lanes: object = aliased["lanes"]
            if type(aliased_lanes) is not list or type(aliased_lanes[-1]) is not dict:
                raise AssertionError("missing additional link fixture")
            extra: dict[str, object] = aliased_lanes[-1]
            aliased_command: object = extra["command"]
            aliased_dispatch: object = extra["sandbox_command"]
            if type(aliased_command) is not list or type(aliased_dispatch) is not list:
                raise AssertionError("missing additional link command")
            alias: str = "/toolchain/./bin/cargo"
            aliased_command[0] = aliased_dispatch[-len(argv)] = alias
            changes.append(("renamed-alias-link", aliased))
    if "ui_preentry" in report:
        substituted: dict[str, object] = deepcopy(report)
        guarded: object = substituted["lanes"]
        if type(guarded) is not list:
            raise AssertionError("missing guarded command fixture")
        link: list[str] = next(row["sandbox_command"] for row in guarded if row["lane"] == "windows-link")
        link[link.index("/fixture/compiled-ui-entry/entry.obj")] = "/fixture/other/compiled-ui-entry/entry.obj"
        changes.append(("entry-source", substituted))
    failed: dict[str, str] = {**ui_metadata_success(), "first_check": "failed"}
    original: object = report["ui_versioninfo"]
    if type(original) is not dict:
        raise AssertionError("missing original version fixture")
    crossed: dict[str, object] = {**report, "ui_versioninfo": {**original, "res_sha256": "4" * 64}}
    return (("tool", wrong_tool), ("command", wrong_command), ("check", wrong_check), ("link", crossed),
            *changes,
            ("metadata", {**report, "windows_metadata": failed}), ("source", {**report, "ui_versioninfo": missing}))


class ArtworkPayloadInputs(unittest.TestCase):
    def setUp(self) -> None:
        self.root: Path = Path(self.enterContext(TemporaryDirectory()))
        self.handoff: Path = self.root / "handoff"
        self.pri_dir: Path = self.root / "pri"
        self.inert: Path = self.root / "inert.exe"
        self.output: Path = self.root / "payload"
        self.handoff.mkdir(mode=0o700)
        self.pri_dir.mkdir(mode=0o700)
        self.inert.write_bytes(b"fixture executable")
        self.inert_pin: str = sha256(self.inert.read_bytes()).hexdigest()
        self.handoff_pin: str = "9" * 64
        self.artwork: dict[str, bytes] = {
            "Assets/" + name: name.encode("ascii")
            for name in producer.verify.MSIX_BASE_ARTWORK.keys() | producer.verify.MSIX_VARIANT_ARTWORK.keys()
        }

        # Supply an already-inspected result. The command still reads real leaves,
        # checks their bytes, compares independently prepared PRI records and publishes.
        properties: Path = self.handoff / producer.PROPERTIES
        properties.parent.mkdir(parents=True)
        properties.write_bytes(PROPERTIES)
        files: dict[str, dict[str, str]] = {
            producer.PROPERTIES: {
                "disposition": "private-authoring", "sha256": sha256(PROPERTIES).hexdigest(),
            },
        }
        for name, data in self.artwork.items():
            relative: str = "msix-inputs/" + name
            path: Path = self.handoff / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            files[relative] = {"disposition": "unadmitted-artwork", "sha256": sha256(data).hexdigest()}

        self.handoff_report: dict = {
            "assembly_ready": False, "package_identity": None,
            "files": files, "generation_receipt_sha256": "7" * 64,
        }
        self.pri: bytes = b"mrm_pri2 complete synthetic PRI layout marker"
        root: ET.Element = ET.Element("PriInfo")
        mapping: ET.Element = ET.SubElement(root, "ResourceMap", {
            "name": "NevroTick.S06.ArtworkLab", "primary": "true",
            "uniqueName": "ms-appx://NevroTick.S06.ArtworkLab/",
        })
        files_tree: ET.Element = ET.SubElement(mapping, "ResourceMapSubtree", {"name": "Files"})
        assets_tree: ET.Element = ET.SubElement(files_tree, "ResourceMapSubtree", {"name": "Assets"})
        resource_nodes: dict[str, ET.Element] = {}
        name: str
        for name in ("PackageLogo.png", "Square150x150Logo.png", "Square44x44Logo.png"):
            resource_nodes[name] = ET.SubElement(assets_tree, "NamedResource", {
                "name": name, "uri": "ms-resource://NevroTick.S06.ArtworkLab/Files/Assets/" + name,
            })
        qualifiers_by_path: dict[str, dict[str, str]] = {}
        for name in sorted(self.artwork):
            parts: list[str] = Path(name).stem.split(".")
            candidate: ET.Element = ET.SubElement(resource_nodes[parts[0] + ".png"], "Candidate", {"type": "Path"})
            qualifiers: dict[str, str] = {}
            if len(parts) == 2:
                qualifier_set: ET.Element = ET.SubElement(candidate, "QualifierSet")
                part: str
                for part in parts[1].split("_"):
                    key: str
                    value: str
                    key, value = part.split("-", 1)
                    key = "AlternateForm" if key == "altform" else key.title()
                    qualifiers[key.lower()] = value
                    ET.SubElement(qualifier_set, "Qualifier", {"name": key, "value": value.upper()})
            ET.SubElement(candidate, "Value").text = name.replace("/", "\\")
            qualifiers_by_path[name] = qualifiers
        dump: bytes = ET.tostring(root, encoding="utf-8", xml_declaration=True)
        (self.pri_dir / "complete.pri").write_bytes(self.pri)
        (self.pri_dir / "complete.xml").write_bytes(dump)
        self.pri_report: dict = {
            "status": "passed", "map": "NevroTick.S06.ArtworkLab", "candidate_count": 51,
            "groups": {"PackageLogo.png": 3, "Square150x150Logo.png": 3, "Square44x44Logo.png": 45},
            "rows": {
                name: {"bytes": len(data), "sha256": sha256(data).hexdigest(), "qualifiers": qualifiers_by_path[name]}
                for name, data in self.artwork.items()
            },
            "pri_sha256": sha256(self.pri).hexdigest(), "dump_sha256": sha256(dump).hexdigest(),
        }
        self.pri_pin: str = self.write_pri_receipt()

    def write_pri_receipt(self) -> str:
        raw: bytes = json.dumps(self.pri_report).encode("utf-8")
        (self.pri_dir / "readback.json").write_bytes(raw)
        return sha256(raw).hexdigest()


class ArtworkPriReadbackTests(ArtworkPayloadInputs):
    def invoke_readback(self, *, pri_pin: str | None = None, dump_pin: str | None = None) -> tuple[int, str, str]:
        stdout: io.StringIO = io.StringIO()
        stderr: io.StringIO = io.StringIO()
        args: list[str] = [
            "check_artwork_pri", "--handoff", str(self.handoff),
            "--handoff-receipt-sha256", self.handoff_pin, "--pri-dir", str(self.pri_dir),
            "--pri-sha256", self.pri_report["pri_sha256"] if pri_pin is None else pri_pin,
            "--dump-sha256", self.pri_report["dump_sha256"] if dump_pin is None else dump_pin,
        ]
        with (
            patch.object(sys, "argv", args),
            patch.object(producer.verify, "inspect_msix_handoff", return_value=self.handoff_report),
            redirect_stdout(stdout),
            redirect_stderr(stderr),
        ):
            code: int = pri_reader.main()
        return code, stdout.getvalue(), stderr.getvalue()

    def assert_readback_refused(self, diagnostic: str, **pins: str) -> None:
        code: int
        stdout: str
        stderr: str
        code, stdout, stderr = self.invoke_readback(**pins)
        self.assertEqual(code, 1, stderr)
        self.assertEqual(stdout, "")
        self.assertIn(diagnostic, stderr)

    def test_readback_receipt_matches_observations_and_is_consumed_by_stager(self) -> None:
        before: dict[str, bytes] = {path.name: path.read_bytes() for path in self.pri_dir.iterdir()}
        code: int
        stdout: str
        stderr: str
        code, stdout, stderr = self.invoke_readback()
        self.assertEqual((code, stderr), (0, ""))
        self.assertEqual(json.loads(stdout), self.pri_report)
        self.assertEqual({path.name: path.read_bytes() for path in self.pri_dir.iterdir()}, before)
        raw: bytes = stdout.encode("utf-8")
        (self.pri_dir / "readback.json").write_bytes(raw)
        self.assertEqual(producer.pri_snapshot(self.pri_dir, sha256(raw).hexdigest(), self.artwork), self.pri)

    def test_readback_rejects_crossed_pins_for_the_held_pair(self) -> None:
        for pins in (
            {"pri_pin": self.pri_report["dump_sha256"]},
            {"dump_pin": self.pri_report["pri_sha256"]},
        ):
            with self.subTest(pins=pins):
                self.assert_readback_refused("PRI or detailed dump differs from the pinned readback", **pins)

    def test_readback_rejects_wrong_path_and_qualifier_with_same_count(self) -> None:
        dump: Path = self.pri_dir / "complete.xml"
        original: bytes = dump.read_bytes()
        for source, result, diagnostic in (
            (b"Assets\\PackageLogo.scale-200.png", b"Assets\\Extra.scale-200.png", "PRI candidate path differs"),
            (b'value="LIGHTUNPLATED"', b'value="UNPLATED"', "PRI candidate qualifiers differ"),
        ):
            with self.subTest(source=source):
                candidate: bytes = original.replace(source, result, 1)
                self.assertNotEqual(candidate, original)
                dump.write_bytes(candidate)
                self.assert_readback_refused(diagnostic, dump_pin=sha256(candidate).hexdigest())

    def test_readback_rejects_missing_variant_with_valid_dump_pin(self) -> None:
        dump: Path = self.pri_dir / "complete.xml"
        root: ET.Element = ET.fromstring(dump.read_bytes())
        resource: ET.Element = root.findall(".//NamedResource[@name='Square44x44Logo.png']")[0]
        missing: ET.Element = next(
            node for node in resource.findall("Candidate")
            if node.findtext("Value") == "Assets\\Square44x44Logo.targetsize-16_altform-unplated.png"
        )
        resource.remove(missing)
        candidate: bytes = ET.tostring(root, encoding="utf-8", xml_declaration=True)
        dump.write_bytes(candidate)
        self.assert_readback_refused("PRI candidate inventory differs", dump_pin=sha256(candidate).hexdigest())

    def test_readback_rejects_wrong_pri_header_under_matching_pin(self) -> None:
        candidate: bytes = b"wrong PRI signature"
        (self.pri_dir / "complete.pri").write_bytes(candidate)
        self.assert_readback_refused("PRI signature differs", pri_pin=sha256(candidate).hexdigest())

    def test_readback_rejects_malformed_or_oversized_detailed_dump(self) -> None:
        dump: Path = self.pri_dir / "complete.xml"
        for candidate, diagnostic in (
            (b"<PriInfo>", "invalid ArtworkLab PRI dump XML"),
            (b"x" * (64 * 1024 + 1), "PRI or detailed dump differs from the pinned readback"),
        ):
            with self.subTest(diagnostic=diagnostic):
                dump.write_bytes(candidate)
                self.assert_readback_refused(diagnostic, dump_pin=sha256(candidate).hexdigest())

    def test_readback_rejects_linked_artwork_and_pri_leaves_with_valid_pins(self) -> None:
        pri: Path = self.pri_dir / "complete.pri"
        duplicate: Path = self.pri_dir / "duplicate.pri"
        duplicate.hardlink_to(pri)
        self.assert_readback_refused("PRI or detailed dump differs from the pinned readback")
        duplicate.unlink()
        art: Path = self.handoff / "msix-inputs" / "Assets" / "PackageLogo.png"
        duplicate = art.with_name("duplicate.png")
        duplicate.hardlink_to(art)
        self.assert_readback_refused("differs from the checked generation")


class ArtworkPayloadTests(ArtworkPayloadInputs):
    def invoke(self, *, inert_pin: str | None = None) -> tuple[int, str, str]:
        out: io.StringIO = io.StringIO()
        err: io.StringIO = io.StringIO()
        arguments: list[str] = [
            "prepare_artwork_payload", "--handoff", str(self.handoff),
            "--handoff-receipt-sha256", self.handoff_pin, "--pri-dir", str(self.pri_dir),
            "--pri-receipt-sha256", self.pri_pin, "--inert", str(self.inert),
            "--inert-sha256", self.inert_pin if inert_pin is None else inert_pin,
            "--output", str(self.output),
        ]
        with (
            patch.object(producer, "INERT_SHA256", self.inert_pin),
            patch.object(producer.verify, "inspect_msix_handoff", return_value=self.handoff_report) as inspect,
            patch.object(sys, "argv", arguments),
            redirect_stdout(out), redirect_stderr(err),
        ):
            status: int = producer.main()
            if inspect.called:
                inspect.assert_called_once_with(producer.stage.ROOT, self.handoff, self.handoff_pin)
        return status, out.getvalue(), err.getvalue()

    def assert_refused(self, diagnostic: str, **kwargs: str) -> None:
        status: int
        stdout: str
        stderr: str
        status, stdout, stderr = self.invoke(**kwargs)
        self.assertEqual(status, 1, stderr)
        self.assertIn(diagnostic, stderr)
        self.assertEqual(stdout, "")
        self.assertFalse(self.output.exists())
        self.assertEqual(set(self.root.iterdir()), {self.handoff, self.pri_dir, self.inert})

    def test_stager_exit_survives_interpreter_shutdown(self) -> None:
        """Check the ArtworkLab CLI with controlled inspection and actual artwork, PRI and staging."""
        (self.root / "fixture-handoff.json").write_bytes(json.dumps(self.handoff_report).encode())
        check_stager_exits(self, [
            "prepare_artwork_payload.py", "--handoff", str(self.handoff),
            "--handoff-receipt-sha256", self.handoff_pin, "--pri-dir", str(self.pri_dir),
            "--pri-receipt-sha256", self.pri_pin, "--inert", str(self.inert),
            "--inert-sha256", self.inert_pin,
        ], {**self.artwork, "Inert.exe": b"fixture executable", "resources.pri": self.pri},
            ("status", "unsigned-artwork-lab-inputs-staged"))

    def test_stages_only_exact_artwork_and_fixed_lab_payload(self) -> None:
        status: int
        stdout: str
        stderr: str
        status, stdout, stderr = self.invoke()
        self.assertEqual((status, stderr), (0, ""))
        report: dict = json.loads(stdout)
        self.assertEqual(report["status"], "unsigned-artwork-lab-inputs-staged")
        self.assertIs(report["assembly_ready"], False)
        self.assertEqual(report["handoff_receipt_sha256"], self.handoff_pin)
        self.assertEqual(report["generation_receipt_sha256"], "7" * 64)
        self.assertEqual(report["pri_readback_sha256"], self.pri_pin)
        self.assertEqual(report["properties_sha256"], sha256(PROPERTIES).hexdigest())
        self.assertNotIn("role_link_receipt_sha256", report)

        actual: dict[str, bytes] = {
            path.relative_to(self.output).as_posix(): path.read_bytes()
            for path in self.output.rglob("*") if path.is_file()
        }
        self.assertEqual(len(actual), 54)
        self.assertEqual(report["payload"], {name: sha256(data).hexdigest() for name, data in actual.items()})
        manifest: ET.Element = ET.fromstring(actual.pop("AppxManifest.xml"))
        self.assertEqual(manifest.find(f"{{{FOUNDATION}}}Identity").attrib, {
            "Name": "NevroTick.S06.ArtworkLab", "Publisher": "CN=NevroTick S06 Laboratory",
            "Version": "1.0.0.0", "ProcessorArchitecture": "x64",
        })
        self.assertEqual(manifest.findtext(f"{{{FOUNDATION}}}Properties/{{{TRUSTED_LAUNCH}}}TrustedLaunch"), "true")
        self.assertEqual(manifest.findtext(f"{{{FOUNDATION}}}Properties/{{{FOUNDATION}}}DisplayName"),
                         "Fixture display name")
        self.assertEqual(actual, {**self.artwork, "Inert.exe": b"fixture executable", "resources.pri": self.pri})

    def test_rejects_changed_selected_artwork_and_properties(self) -> None:
        for relative in ("msix-inputs/Assets/PackageLogo.png", producer.PROPERTIES):
            with self.subTest(relative=relative):
                source: Path = self.handoff / relative
                original: bytes = source.read_bytes()
                source.write_bytes(b"changed after inspection")
                self.assert_refused("differs from the checked generation")
                source.write_bytes(original)

    def test_rejects_missing_or_extra_artwork_and_assembled_handoff(self) -> None:
        required: str = "msix-inputs/Assets/PackageLogo.png"
        roster: dict = self.handoff_report["files"]
        original: dict = roster.pop(required)
        self.assert_refused("handoff selection differs")
        roster[required] = original
        roster["msix-inputs/Assets/extra.png"] = original
        self.assert_refused("handoff selection differs")
        del roster["msix-inputs/Assets/extra.png"]
        self.handoff_report["assembly_ready"] = True
        self.assert_refused("handoff selection differs")

    def test_rejects_changed_pri_receipt_and_crossed_readbacks_with_matching_pins(self) -> None:
        original_map: str = self.pri_report["map"]
        self.pri_report["map"] = "Other.Lab"
        changed_pin: str = self.write_pri_receipt()
        self.assert_refused("differs from the checked generation")
        self.pri_pin = changed_pin
        self.assert_refused("differs from the exact ArtworkLab cohort")
        self.pri_report["map"] = original_map
        self.pri_report["rows"]["Assets/PackageLogo.png"]["sha256"] = "2" * 64
        self.pri_pin = self.write_pri_receipt()
        self.assert_refused("differs from the exact ArtworkLab cohort")

    def test_rejects_unmatched_pri_bytes_and_detailed_dump(self) -> None:
        for name in ("complete.pri", "complete.xml"):
            with self.subTest(name=name):
                path: Path = self.pri_dir / name
                original: bytes = path.read_bytes()
                path.write_bytes(b"different native output")
                self.assert_refused("PRI or detailed dump differs from the pinned readback")
                path.write_bytes(original)

    def test_rejects_wrong_pri_header_under_matching_receipt_and_leaf_pins(self) -> None:
        pri: Path = self.pri_dir / "complete.pri"
        candidate: bytes = self.pri.replace(b"mrm_pri2", b"not_pri2", 1)
        pri.write_bytes(candidate)
        self.pri_report["pri_sha256"] = sha256(candidate).hexdigest()
        self.pri_pin = self.write_pri_receipt()

        status: int
        stdout: str
        stderr: str
        status, stdout, stderr = self.invoke()
        self.assertEqual(status, 1, stderr)
        self.assertEqual(stdout, "")
        self.assertEqual(stderr, "ArtworkLab staging refused: ArtworkLab PRI signature differs.\n")
        self.assertEqual(set(self.root.iterdir()), {self.handoff, self.pri_dir, self.inert})

        pri.write_bytes(self.pri)
        self.pri_report["pri_sha256"] = sha256(self.pri).hexdigest()
        self.pri_pin = self.write_pri_receipt()
        status, stdout, stderr = self.invoke()
        self.assertEqual((status, stderr), (0, ""))
        self.assertEqual((self.output / "resources.pri").read_bytes(), self.pri)

    def assert_refuses_pri_dump_byte_change(self, original: bytes, replacement: bytes, diagnostic: str) -> None:
        path: Path = self.pri_dir / "complete.xml"
        dump: bytes = path.read_bytes()
        changed: bytes = dump.replace(original, replacement, 1)
        self.assertNotEqual(changed, dump)
        path.write_bytes(changed)
        self.pri_report["dump_sha256"] = sha256(changed).hexdigest()
        self.pri_pin = self.write_pri_receipt()
        self.assert_refused(diagnostic)

    def test_rejects_pri_dump_wrong_alternate_form_under_matching_pins(self) -> None:
        self.assert_refuses_pri_dump_byte_change(
            b'value="LIGHTUNPLATED"', b'value="UNPLATED"', "PRI candidate qualifiers differ",
        )

    def test_rejects_pri_dump_wrong_path_under_matching_pins(self) -> None:
        self.assert_refuses_pri_dump_byte_change(
            b"Assets\\PackageLogo.scale-200.png", b"Assets\\Extra.scale-200.png", "PRI candidate path differs",
        )

    def test_rejects_pri_dump_encoding_mismatch_under_matching_pins(self) -> None:
        self.assert_refuses_pri_dump_byte_change(
            b"encoding='utf-8'", b"encoding='utf-16'", "PRI dump must use UTF-8 XML encoding",
        )

    def test_rejects_pri_receipt_qualifiers_conflicting_with_dump(self) -> None:
        self.pri_report["rows"]["Assets/PackageLogo.scale-200.png"]["qualifiers"] = {"scale": "400"}
        self.pri_pin = self.write_pri_receipt()
        self.assert_refused("PRI candidate qualifiers differ")

    def test_rejects_pri_observations_agreeing_on_wrong_scale(self) -> None:
        self.pri_report["rows"]["Assets/PackageLogo.scale-200.png"]["qualifiers"] = {"scale": "400"}
        self.assert_refuses_pri_dump_byte_change(
            b'<Qualifier name="Scale" value="200" /></QualifierSet><Value>Assets\\PackageLogo.scale-200.png',
            b'<Qualifier name="Scale" value="400" /></QualifierSet><Value>Assets\\PackageLogo.scale-200.png',
            "PRI candidate qualifiers differ",
        )

    def test_rejects_substituted_inert_bytes_even_with_their_own_pin(self) -> None:
        other: bytes = b"different executable"
        self.inert.write_bytes(other)
        self.assert_refused("requires the reviewed inert image", inert_pin=sha256(other).hexdigest())
        self.assert_refused("Fixture input hash or size differs")

    def test_preserves_occupied_output(self) -> None:
        self.output.mkdir(mode=0o700)
        marker: Path = self.output / "prior"
        marker.write_bytes(b"unchanged")
        status: int
        stdout: str
        stderr: str
        status, stdout, stderr = self.invoke()
        self.assertEqual((status, stdout), (1, ""))
        self.assertIn("File exists", stderr)
        self.assertEqual(list(self.output.iterdir()), [marker])
        self.assertEqual(marker.read_bytes(), b"unchanged")

    def test_reports_primary_write_and_independent_cleanup_failure(self) -> None:
        status: int
        stdout: str
        stderr: str
        with (
            patch.object(producer.stage, "_write_payload", side_effect=OSError("fixture write failure")),
            patch.object(producer.stage, "_remove_staging", side_effect=OSError("fixture cleanup failure")),
        ):
            status, stdout, stderr = self.invoke()
        self.assertEqual((status, stdout), (1, ""))
        self.assertEqual(stderr.splitlines(), [
            "ArtworkLab staging refused: fixture write failure",
            "Private staging cleanup failed: fixture cleanup failure",
        ])
        self.assertFalse(self.output.exists())
        retained: set[Path] = set(self.root.iterdir()) - {self.handoff, self.pri_dir, self.inert}
        self.assertEqual(len(retained), 1)
        self.assertTrue(next(iter(retained)).is_dir())

    def test_changed_final_slot_and_failed_close_keep_uncertainty_without_success_receipt(self) -> None:
        renamed: Path = self.root / "committed"
        publish: Callable[[int, str, str], None] = producer.stage.publish_new
        close: Callable[[int], None] = producer.stage.os.close
        original_parent: int | None = None

        def publish_then_move(parent: int, temporary: str, name: str) -> None:
            nonlocal original_parent
            original_parent = parent
            publish(parent, temporary, name)
            self.output.rename(renamed)

        def close_then_fail(descriptor: int) -> None:
            close(descriptor)
            if descriptor == original_parent:
                raise OSError("fixture parent close failure")

        status: int
        stdout: str
        stderr: str
        with (
            patch.object(producer.stage, "publish_new", publish_then_move),
            patch.object(producer.stage.os, "close", close_then_fail),
        ):
            status, stdout, stderr = self.invoke()
        self.assertEqual((status, stdout), (3, ""))
        self.assertIn("Publication durability, path or cleanup is unconfirmed", stderr)
        self.assertIn("fixture parent close failure", stderr)
        self.assertFalse(self.output.exists())
        self.assertEqual(sum(path.is_file() for path in renamed.rglob("*")), 54)


class CombinedArtworkPayloadTests(ArtworkPayloadInputs):
    def setUp(self) -> None:
        super().setUp()
        self.role_directory: Path = self.root / "roles"
        self.role_directory.mkdir(mode=0o700)
        self.role_receipt: Path = self.role_directory / "cross-roles.json"
        self.role_receipt.write_bytes(b"two-role link receipt")
        self.role_pin: str = sha256(self.role_receipt.read_bytes()).hexdigest()
        self.role_args: tuple[str, ...] = (
            "--role-link-receipt", str(self.role_receipt), "--role-link-receipt-sha256", self.role_pin,
        )
        self.ui: bytes = b"linked UI fixture"
        self.ui_path: Path = self.handoff / "nevrotick-ui.exe"
        self.ui_path.write_bytes(self.ui)
        self.handoff_report["files"][self.ui_path.name] = {
            "disposition": "unadmitted-ui-image", "sha256": sha256(self.ui).hexdigest(),
        }
        self.properties: bytes = PROPERTIES.replace(
            b"<Properties ", f'<Properties xmlns:uap10="{UAP10}" '.encode("ascii"),
        ).replace(
            b"  <trustedlaunch:TrustedLaunch>",
            b'  <uap10:PackageIntegrity><uap10:Content Enforcement="on" /></uap10:PackageIntegrity>\n'
            b"  <trustedlaunch:TrustedLaunch>",
        )
        (self.handoff / producer.PROPERTIES).write_bytes(self.properties)
        self.handoff_report["files"][producer.PROPERTIES]["sha256"] = sha256(self.properties).hexdigest()

    def invoke(self, arguments: tuple[str, ...], *, parsed: bool = True) -> tuple[int, str, str]:
        out: io.StringIO = io.StringIO()
        err: io.StringIO = io.StringIO()
        argv: list[str] = [
            "prepare_artwork_payload", "--handoff", str(self.handoff),
            "--handoff-receipt-sha256", self.handoff_pin, "--pri-dir", str(self.pri_dir),
            "--pri-receipt-sha256", self.pri_pin, "--output", str(self.output), *arguments,
        ]
        with (
            patch.object(producer.verify, "inspect_msix_handoff", return_value=self.handoff_report) as inspect,
            patch.object(sys, "argv", argv), redirect_stdout(out), redirect_stderr(err),
        ):
            if parsed:
                status: int = producer.main()
                inspect.assert_called_once_with(producer.stage.ROOT, self.handoff, self.handoff_pin)
            else:
                with self.assertRaises(SystemExit) as error:
                    producer.main()
                status = error.exception.code
                inspect.assert_not_called()
        return status, out.getvalue(), err.getvalue()

    def test_stages_the_fixed_ui_and_both_disabled_roles_with_the_checked_resources(self) -> None:
        role_names: dict[str, str] = {
            "nevrotick-lab-s02-engine.exe": "NevroTick-Lab-S02-Engine",
            "nevrotick-lab-s02-broker.exe": "NevroTick-Lab-S02-Broker",
        }
        role_images: dict[str, bytes] = {image: name.encode("ascii") for image, name in role_names.items()}
        with patch.object(producer.stage, "role_images", return_value=role_images) as read_roles:
            status, stdout, stderr = self.invoke(self.role_args)
            read_roles.assert_called_once_with(self.role_receipt, self.role_pin)
        self.assertEqual((status, stderr), (0, ""))
        actual: dict[str, bytes] = {
            path.relative_to(self.output).as_posix(): path.read_bytes()
            for path in self.output.rglob("*") if path.is_file()
        }
        self.assertEqual(json.loads(stdout), {
            "status": "unsigned-combined-artwork-lab-inputs-staged", "assembly_ready": False,
            "lab_identity": "NevroTick.S06.ArtworkLab", "handoff_receipt_sha256": self.handoff_pin,
            "generation_receipt_sha256": "7" * 64, "pri_readback_sha256": self.pri_pin,
            "properties_sha256": sha256(self.properties).hexdigest(), "role_link_receipt_sha256": self.role_pin,
            "payload": {name: sha256(data).hexdigest() for name, data in actual.items()},
        })
        manifest: ET.Element = ET.fromstring(actual.pop("AppxManifest.xml"))
        self.assertEqual(actual, {
            **self.artwork, **role_images, "nevrotick-ui.exe": self.ui, "resources.pri": self.pri,
        })
        ns: dict[str, str] = {"f": FOUNDATION, "uap": UAP, "uap10": UAP10, "d": DESKTOP6, "r": RESCAP}
        self.assertEqual(manifest.find("f:Identity", ns).attrib, {
            "Name": "NevroTick.S06.ArtworkLab", "Publisher": "CN=NevroTick S06 Laboratory",
            "Version": "1.0.1.0", "ProcessorArchitecture": "x64",
        })
        self.assertEqual(manifest.findtext(f"f:Properties/{{{TRUSTED_LAUNCH}}}TrustedLaunch", namespaces=ns), "true")
        self.assertEqual(manifest.find("f:Properties/uap10:PackageIntegrity/uap10:Content", ns).attrib,
                         {"Enforcement": "on"})
        app: ET.Element
        app, = manifest.findall("f:Applications/f:Application", ns)
        self.assertEqual(app.attrib, {
            "Id": "Observe", "Executable": "nevrotick-ui.exe",
            f"{{{UAP10}}}RuntimeBehavior": "packagedClassicApp", f"{{{UAP10}}}TrustLevel": "mediumIL",
        })
        self.assertEqual(app.find("uap:VisualElements", ns).get("AppListEntry"), "none")
        extensions: list[ET.Element] = app.findall("f:Extensions/d:Extension", ns)
        self.assertEqual(extensions, manifest.findall(".//d:Extension", ns))
        self.assertEqual(len(extensions), 2)
        self.assertEqual({row.get("Executable") for row in extensions}, set(role_names))
        for extension in extensions:
            executable: str = extension.attrib["Executable"]
            self.assertEqual(extension.attrib, {
                "Category": "windows.service", "Executable": executable, "EntryPoint": "Windows.FullTrustApplication",
            })
            service: ET.Element
            service, = extension
            self.assertEqual((service.tag, service.attrib), (f"{{{DESKTOP6}}}Service", {
                "Name": role_names[executable], "StartupType": "disabled", "StartAccount": "localService",
            }))
        capabilities: ET.Element = manifest.find("f:Capabilities", ns)
        self.assertCountEqual([(capability.tag, capability.attrib) for capability in capabilities], [
            (f"{{{RESCAP}}}Capability", {"Name": "runFullTrust"}),
            (f"{{{RESCAP}}}Capability", {"Name": "packagedServices"}),
        ])

    def test_rejects_missing_and_crossed_profile_arguments_during_parsing(self) -> None:
        inert_path: tuple[str, ...] = ("--inert", str(self.inert))
        inert_pin: tuple[str, ...] = ("--inert-sha256", self.inert_pin)
        role_path: tuple[str, ...] = self.role_args[:2]
        role_pin: tuple[str, ...] = self.role_args[2:]
        for arguments in ((), inert_pin, inert_path, role_pin, role_path, inert_path + role_pin,
                          role_path + inert_pin, inert_path + inert_pin + self.role_args):
            with self.subTest(arguments=arguments), patch.object(producer.stage, "role_images") as read_roles:
                status, stdout, stderr = self.invoke(arguments, parsed=False)
                self.assertEqual((status, stdout), (2, ""))
                self.assertIn("error:", stderr)
                self.assertFalse(self.output.exists())
                read_roles.assert_not_called()

    def guarded_fixture(self, *, version: bytes | None = None, generation: str | None = None,
                        missing_guard: bool = False, stale_tray: bool = False,
                        with_entry_object: bool = False, profile: str = "default") -> tuple[tuple[str, ...], bytes]:
        """Write inert PE/PDB and baseline entry inputs for the actual guarded reader."""
        export: Path = self.root / "guarded-ui"
        export.mkdir(mode=0o700, exist_ok=True)
        strings: dict[str, str] = {"OriginalFilename": "nevrotick-ui.exe", "ProductName": "NevroTick"}
        expected_version: bytes = version_resource(fields=tuple(
            record(name, (value + "\0").encode("utf-16-le"), 1) for name, value in strings.items()
        ))
        self.ui = bytes(_ui_resource_image(expected_version, _MANIFEST))
        self.ui_path.write_bytes(self.ui)
        self.handoff_report["files"][self.ui_path.name]["sha256"] = sha256(self.ui).hexdigest()
        image: bytearray = _ui_resource_image(expected_version if version is None else version, _MANIFEST)
        entry_fields: dict[str, object]
        if with_entry_object:
            image, entry_object, map_text = linked_ui_entry_fixture(image)
            (export / "nevrotick-ui-entry.obj").write_bytes(entry_object)
            object_hash: str = sha256(entry_object).hexdigest()
            link_map: bytes = map_text.encode("ascii")
            map_path: Path = export / "nevrotick-ui-entry.map"
            entry_fields = {
                "entry_rva": 0x11B0, "crt_startup_rva": 0x1188, "direct_import_modules": ["kernel32.dll"],
                "map_artifact": "nevrotick-ui-entry.map", "object_artifact": "nevrotick-ui-entry.obj",
            }
        else:
            struct.pack_into("<I", image, _OPTIONAL + 16, 0x1010)
            object_hash = "b" * 64
            link_map = (
                " Preferred load address is 0000000140000000\n"
                "  Address         Publics by Value              Rva+Base               Lib:Object\n"
                f" 0001:00000010 nevrotick_ui_entry 0000000140001010 nevrotick-ui-entry-{object_hash}.obj\n"
                " 0001:00000050 mainCRTStartup 0000000140001050 msvcrt:exe_main.obj\n"
                " entry point at         0001:00000010\n"
            ).encode("ascii")
            map_path = self.root / "guarded-ui.map"
            entry_fields = {"entry_rva": 0x1010, "crt_startup_rva": 0x1050, "direct_import_modules": []}
        guarded: bytes = bytes(image)
        symbols: bytes = bytes(_pdb())
        (export / self.ui_path.name).write_bytes(guarded)
        (export / "nevrotick_ui.pdb").write_bytes(symbols)
        map_path.write_bytes(link_map)
        generation = self.handoff_report["generation_receipt_sha256"] if generation is None else generation
        image_hash: str = sha256(guarded).hexdigest()
        ui_only_inputs: dict[str, str] = {
            "scripts/windows_pe.py": "8" * 64,
            "metadata/product.toml": "9" * 64,
        }
        # Older ordinary receipts can omit the control added by the guarded build.
        ordinary_sources: dict[str, str] = {**GUARDED_ROLE_SOURCES, **ui_only_inputs}
        del ordinary_sources["crates/nevrotick-ui/startup/cpu_entry_control.c"]
        ordinary_receipt: bytes = json.dumps({
            "source_sha256": ordinary_sources,
            "dependency_profile": profile, "checker_sha256": GUI_CHECKERS,
            "windows_metadata": ui_metadata_success(),
            "ui_versioninfo": {"tools": ui_version_tools(), "rc_sha256": "5" * 64, "res_sha256": "3" * 64},
            "observe_versioninfo": {"rc_sha256": "6" * 64}, "lanes": ui_version_lanes(),
        }).encode("utf-8")
        (self.handoff / "verification.json").write_bytes(ordinary_receipt)
        self.handoff_pin = sha256(ordinary_receipt).hexdigest()
        guarded_inputs: dict[str, str] = {**GUARDED_ROLE_SOURCES, **ui_only_inputs}
        if stale_tray:
            guarded_inputs["crates/nevrotick-ui/src/native_tray.rs"] = "a" * 64
        receipt: dict[str, object] = {
            "status": "passed", "native_windows_execution": "not performed",
            "source_sha256": guarded_inputs, "dependency_profile": profile, "checker_sha256": GUI_CHECKERS,
            "windows_metadata": ui_metadata_success(),
            "lanes": ui_version_lanes(object_hash),
            "artifact": {
                "path": "original/nevrotick-ui.exe", "sha256": image_hash, "profile": "release",
                "target": "x86_64-pc-windows-msvc", "component_role": "ui", "source_state": "fixture",
                "symbols": {"path": "original/nevrotick_ui.pdb", "sha256": sha256(symbols).hexdigest(),
                            "guid": "12345678-9abc-def0-1234-56789abcdef0", "age": 1},
            },
            "ui_versioninfo": {
                "tools": ui_version_tools(), "rc_sha256": "5" * 64, "res_sha256": "3" * 64,
                "image_sha256": image_hash, "generation_sha256": generation,
                "strings": strings, "fixed": list(_FIXED), "translation": [1033, 1200],
                "execution_manifest": {
                    "level": "asInvoker", "ui_access": False, "sha256": sha256(_MANIFEST).hexdigest(),
                },
            },
            "msix_assembly_inputs": {"generation_receipt_sha256": generation, "assembly_ready": False},
            "ui_preentry": {
                **entry_fields, "image_base": 0x140000000,
                "tls_callback_table_rva": 0, "image_sha256": image_hash,
                "object_sha256": object_hash, "map_sha256": sha256(link_map).hexdigest(),
            },
        }
        versioninfo: object = receipt["ui_versioninfo"]
        if type(versioninfo) is not dict:
            self.fail("missing version fixture")
        versioninfo["pe_declarations"] = pe_image_declarations(
            guarded, Path(self.ui_path.name), subsystem="gui", imports=True,
        )
        if with_entry_object:
            versioninfo["static_imports"] = {"direct": ["kernel32.dll"], "delay": []}
        if missing_guard:
            del receipt["ui_preentry"]
        raw: bytes = json.dumps(receipt).encode("utf-8")
        (export / "verification.json").write_bytes(raw)
        return (
            "--guarded-ui-export", str(export), "--guarded-ui-receipt-sha256", sha256(raw).hexdigest(),
            "--guarded-ui-link-map", str(map_path),
        ), guarded

    def test_guarded_ui_stages_exact_selected_bytes_and_reconciled_receipts(self) -> None:
        options: tuple[str, ...]
        guarded: bytes
        options, guarded = self.guarded_fixture()
        self.assertNotEqual(guarded, self.ui)
        role_images: dict[str, bytes] = {
            "nevrotick-lab-s02-engine.exe": b"engine", "nevrotick-lab-s02-broker.exe": b"broker",
        }
        with patch.object(producer.stage, "role_images", return_value=role_images) as read_roles:
            status, stdout, stderr = self.invoke(self.role_args + options)
            read_roles.assert_called_once_with(
                self.role_receipt, self.role_pin, require_baseline_entry=True, matching_sources=GUARDED_ROLE_SOURCES,
            )
        self.assertEqual((status, stderr), (0, ""))
        report: dict = json.loads(stdout)
        self.assertEqual(report["handoff_receipt_sha256"], self.handoff_pin)
        self.assertEqual(report["guarded_ui_receipt_sha256"], options[3])
        self.assertEqual(report["generation_receipt_sha256"], "7" * 64)
        self.assertIs(report["assembly_ready"], False)
        self.assertEqual(report["payload"][self.ui_path.name], sha256(guarded).hexdigest())
        self.assertEqual((self.output / self.ui_path.name).read_bytes(), guarded)
        self.assertEqual(self.ui_path.read_bytes(), self.ui)
        self.assertEqual(set(report["payload"]), {
            *self.artwork, *role_images, self.ui_path.name, "AppxManifest.xml", "resources.pri",
        })

    def test_guarded_profiles_preserve_input_refusals_and_accept_restored_pairs(self) -> None:
        linked: Path = self.role_directory / (self.role_receipt.stem + "-artifacts")
        images, _, role_report = write_guarded_role_export(linked)
        sources: dict[str, str] = {
            **GUARDED_ROLE_SOURCES, "tools/windows-service-fixture/msix/service_entry.c": "b" * 64,
        }
        omitted: set[str] = {"crates/nevrotick-engine/src/series.rs", "scripts/verify.py"}
        self.assertTrue(omitted <= GUARDED_ROLE_SOURCES.keys())
        properties: Path = self.handoff / producer.PROPERTIES
        original_role: bytes = json.dumps({**role_report, "source_sha256": sources}).encode()
        partial_role: bytes = json.dumps({
            **role_report, "source_sha256": {name: pin for name, pin in sources.items() if name not in omitted},
        }).encode()
        for profile in ("default", "engine-ke-association"):
            self.role_receipt.write_bytes(original_role)
            options, guarded = self.guarded_fixture(with_entry_object=True, profile=profile)
            args: tuple[str, ...] = (*self.role_args[:-1], sha256(original_role).hexdigest(), *options)
            for authoring_fails, close_fails in ((False, False), (True, False), (False, True), (True, True)):
                with self.subTest(profile=profile, authoring_fails=authoring_fails, close_fails=close_fails):
                    self.output = self.root / f"{profile}-{authoring_fails}-{close_fails}"
                    properties.write_bytes(self.properties + b"\n" if authoring_fails else self.properties)
                    before: set[Path] = set(self.root.iterdir())
                    with observe_input_directory_close(self.handoff, fail=close_fails) as attempts:
                        status, stdout, stderr = self.invoke(args)
                    self.assertEqual(len(attempts), 1)
                    if not (authoring_fails or close_fails):
                        self.assertEqual((status, stderr), (0, ""))
                        self.assertEqual((self.output / self.ui_path.name).read_bytes(), guarded)
                        self.assertEqual(json.loads(stdout)["guarded_ui_receipt_sha256"], options[3])
                        continue
                    expected: list[str] = []
                    if authoring_fails:
                        expected.append("ArtworkLab staging refused: Windows MSIX authoring differs from the checked generation.")
                    if close_fails:
                        close_diagnostic = "Payload input directory close failed."
                        expected.append(close_diagnostic if authoring_fails else
                                        f"ArtworkLab staging refused: {close_diagnostic}")
                    self.assertEqual((status, stdout, stderr.splitlines()), (1, "", expected))
                    self.assertEqual(set(self.root.iterdir()), before)
            properties.write_bytes(self.properties)
            with self.subTest(profile=profile, source_omissions=True):
                self.output = self.root / f"{profile}-omitted-sources"
                self.role_receipt.write_bytes(partial_role)
                with patch.object(producer.stage, "read_export_pair") as read_service_pair:
                    status, stdout, stderr = self.invoke((
                        *self.role_args[:-1], sha256(partial_role).hexdigest(), *options,
                    ))
                read_service_pair.assert_not_called()
                self.assertEqual((status, stdout), (1, ""))
                self.assertIn("Service role source pins differ from the selected UI build.", stderr)
                self.assertFalse(self.output.exists())

                # Both receipt families make the same omission. Use ordinary
                # product paths so checker admission cannot mask the roster guard.
                shared: set[str] = {
                    "crates/nevrotick-engine/src/series.rs",
                    "crates/nevrotick-ui/src/native_tray.rs",
                }
                self.assertTrue(shared <= GUARDED_ROLE_SOURCES.keys())
                self.assertTrue(shared.isdisjoint(GUI_CHECKERS))
                ordinary: Path = self.handoff / "verification.json"
                guarded_receipt: Path = Path(options[1]) / "verification.json"
                original_ordinary: bytes = ordinary.read_bytes()
                original_guarded: bytes = guarded_receipt.read_bytes()
                original_handoff_pin: str = self.handoff_pin
                reduced_roles: bytes = json.dumps({
                    **role_report, "source_sha256": {name: pin for name, pin in sources.items() if name not in shared},
                }).encode()
                try:
                    for path in (ordinary, guarded_receipt):
                        report: dict[str, object] = json.loads(path.read_bytes())
                        pins: object = report["source_sha256"]
                        if type(pins) is not dict:
                            self.fail("missing source pins in the paired fixture")
                        for name in shared:
                            del pins[name]
                        path.write_text(json.dumps(report), encoding="utf-8")
                    self.handoff_pin = sha256(ordinary.read_bytes()).hexdigest()
                    self.role_receipt.write_bytes(reduced_roles)
                    with patch.object(producer.stage, "read_export_pair") as read_service_pair:
                        status, stdout, stderr = self.invoke((
                            *self.role_args[:-1], sha256(reduced_roles).hexdigest(),
                            *options[:3], sha256(guarded_receipt.read_bytes()).hexdigest(), *options[4:],
                        ))
                    read_service_pair.assert_not_called()
                    self.assertEqual((status, stdout), (1, ""))
                    self.assertIn("Service role source pins differ from the selected UI build.", stderr)
                    self.assertFalse(self.output.exists())
                finally:
                    ordinary.write_bytes(original_ordinary)
                    guarded_receipt.write_bytes(original_guarded)
                    self.handoff_pin = original_handoff_pin
                    self.role_receipt.write_bytes(original_role)
                status, stdout, stderr = self.invoke(args)
                self.assertEqual((status, stderr), (0, ""))
                self.assertEqual(json.loads(stdout)["role_link_receipt_sha256"], sha256(original_role).hexdigest())
                self.assertEqual((self.output / self.ui_path.name).read_bytes(), guarded)
                for name, image in images.items():
                    self.assertEqual((self.output / name).read_bytes(), image)

    def test_guarded_ui_requires_version_evidence_on_both_receipts_before_publication(self) -> None:
        linked: Path = self.role_directory / (self.role_receipt.stem + "-artifacts")
        role_report: dict[str, object]
        _, _, role_report = write_guarded_role_export(linked)
        role_report["source_sha256"] = {
            **GUARDED_ROLE_SOURCES, "tools/windows-service-fixture/msix/service_entry.c": "b" * 64,
        }
        roles: bytes = json.dumps(role_report).encode("utf-8")
        self.role_receipt.write_bytes(roles)
        role_args: tuple[str, ...] = (*self.role_args[:-1], sha256(roles).hexdigest())
        ordinary: Path = self.handoff / "verification.json"
        options: tuple[str, ...]
        image: bytes
        status: int
        original_stdout: str
        stdout: str
        stderr: str
        for with_object in (False, True):
            options, image = self.guarded_fixture(with_entry_object=with_object)
            guarded: Path = Path(options[1]) / "verification.json"
            self.output = self.root / f"original-{with_object}"
            status, original_stdout, stderr = self.invoke(role_args + options)
            self.assertEqual((status, stderr), (0, ""))
            self.assertEqual((self.output / self.ui_path.name).read_bytes(), image)
            for path in (ordinary, guarded):
                original: bytes = path.read_bytes()
                for fact, changed in changed_ui_version_reports(json.loads(original)):
                    with self.subTest(entry_object=with_object, receipt=path.parent.name, fact=fact):
                        self.output = self.root / f"refused-{with_object}-{path.parent.name}-{fact}"
                        path.write_bytes(json.dumps(changed).encode("utf-8"))
                        self.handoff_pin = sha256(ordinary.read_bytes()).hexdigest()
                        pin: str = sha256(guarded.read_bytes()).hexdigest()
                        selected: tuple[str, ...] = (*options[:3], pin, *options[4:])
                        before: set[Path] = set(self.root.iterdir())
                        status, stdout, stderr = self.invoke(role_args + selected)
                        self.assertEqual(status, 1, stderr)
                        self.assertEqual(stdout, "")
                        cause: str = "command" if fact == "check" or fact.startswith("renamed-") else fact
                        if fact == "entry-source":
                            cause = "link"
                        self.assertIn(f"Windows ui version {cause} evidence differs.", stderr)
                        self.assertNotIn("/fixture/", stderr)
                        self.assertFalse(self.output.exists())
                        self.assertEqual(set(self.root.iterdir()), before)
                path.write_bytes(original)
            self.handoff_pin = sha256(ordinary.read_bytes()).hexdigest()
            self.output = self.root / f"restored-{with_object}"
            status, stdout, stderr = self.invoke(role_args + options)
            self.assertEqual((status, stderr), (0, ""))
            self.assertEqual(stdout, original_stdout)
            self.assertEqual(json.loads(stdout)["guarded_ui_receipt_sha256"], options[3])
            self.assertEqual((self.output / self.ui_path.name).read_bytes(), image)

    def test_guarded_profiles_refuse_relative_and_mixed_readback_claims(self) -> None:
        """A paired build report must remain consistent at the actual staging consumer."""
        linked: Path = self.role_directory / (self.role_receipt.stem + "-artifacts")
        role_report: dict[str, object]
        _, _, role_report = write_guarded_role_export(linked)
        role_report["source_sha256"] = {
            **GUARDED_ROLE_SOURCES, "tools/windows-service-fixture/msix/service_entry.c": "b" * 64,
        }
        roles: bytes = json.dumps(role_report).encode()
        self.role_receipt.write_bytes(roles)
        role_args: tuple[str, ...] = (*self.role_args[:-1], sha256(roles).hexdigest())
        profile: str
        for profile in ("default", "engine-ke-association"):
            options: tuple[str, ...]
            image: bytes
            options, image = self.guarded_fixture(with_entry_object=True, profile=profile)
            receipt: Path = Path(options[1]) / "verification.json"
            paired: dict[str, object] = with_observe_version_commands(json.loads(receipt.read_bytes()))

            def stage_with(report: dict[str, object], name: str) -> tuple[int, str, str]:
                self.output = self.root / f"{profile}-{name}"
                raw: bytes = json.dumps(report).encode()
                receipt.write_bytes(raw)
                return self.invoke((*role_args, *options[:3], sha256(raw).hexdigest(), *options[4:]))

            healthy: tuple[int, str, str] = stage_with(paired, "original-pair")
            self.assertEqual((healthy[0], healthy[2]), (0, ""))
            self.assertEqual((self.output / self.ui_path.name).read_bytes(), image)
            fact: str
            role: str
            altered: dict[str, object]
            for fact, altered in crossed_generations(paired):
                with self.subTest(profile=profile, generation=fact):
                    before_generation: set[Path] = set(self.root.iterdir())
                    outcome: tuple[int, str, str] = stage_with(altered, fact)
                    self.assertEqual(outcome[:2], (1, ""), outcome[2])
                    self.assertIn("generation", outcome[2])
                    self.assertFalse(self.output.exists())
                    self.assertEqual(set(self.root.iterdir()), before_generation)
            for fact, role, altered in changed_paired_readbacks(paired):
                with self.subTest(profile=profile, fact=fact):
                    before: set[Path] = set(self.root.iterdir())
                    status: int
                    stdout: str
                    stderr: str
                    status, stdout, stderr = stage_with(altered, fact)
                    self.assertEqual((status, stdout), (1, ""), stderr)
                    self.assertIn(f"Windows {role} version command evidence differs.", stderr)
                    self.assertNotIn("/fixture/", stderr)
                    self.assertFalse(self.output.exists())
                    self.assertEqual(set(self.root.iterdir()), before)
            self.assertEqual(stage_with(paired, "restored-pair"), healthy)
            self.assertEqual((self.output / self.ui_path.name).read_bytes(), image)

    def test_guarded_ui_requires_the_ordinary_version_sources(self) -> None:
        """Stage each guarded role only with the RC checked by the ordinary handoff."""
        options: tuple[str, ...]
        image: bytes
        options, image = self.guarded_fixture()
        receipt: Path = Path(options[1]) / "verification.json"
        report: dict[str, object] = json.loads(receipt.read_bytes())
        report["observe_versioninfo"] = {"rc_sha256": "6" * 64}
        version: object = report["ui_versioninfo"]
        if type(version) is not dict:
            self.fail("missing version fixture")

        def stage_with(claims: dict[str, object]) -> tuple[int, str, str]:
            """Repin only the guarded receipt and keep the ordinary handoff unchanged."""
            raw: bytes = json.dumps(claims).encode()
            receipt.write_bytes(raw)
            selected: tuple[str, ...] = (*options[:3], sha256(raw).hexdigest(), *options[4:])
            return self.invoke(self.role_args + selected)

        images: dict[str, bytes] = {
            "nevrotick-lab-s02-engine.exe": b"engine", "nevrotick-lab-s02-broker.exe": b"broker",
        }
        with patch.object(producer.stage, "role_images", side_effect=lambda *_a, **_kw: images.copy()) as read_roles:
            self.output = self.root / "original"
            healthy: tuple[int, str, str] = stage_with(report)
            self.assertEqual(healthy[0], 0, healthy[2])
            self.assertEqual((self.output / self.ui_path.name).read_bytes(), image)
            read_roles.reset_mock()
            for role, changed in (("ui", {**version, "rc_sha256": "6" * 64}), ("observe", {"rc_sha256": "5" * 64})):
                with self.subTest(role=role):
                    self.output = self.root / f"refused-{role}"
                    refusal: tuple[int, str, str] = stage_with({**report, role + "_versioninfo": changed})
                    self.assertEqual(refusal[:2], (1, ""), refusal[2])
                    self.assertIn("Guarded UI version sources differ", refusal[2])
                    self.assertFalse(self.output.exists())
                    read_roles.assert_not_called()
            self.output = self.root / "restored"
            self.assertEqual(stage_with(report), healthy)
            self.assertEqual((self.output / self.ui_path.name).read_bytes(), image)

    def test_guarded_ui_requires_its_own_successful_calendar_source_check(self) -> None:
        fixture: tuple[tuple[str, ...], bytes] = self.guarded_fixture()
        options: tuple[str, ...] = fixture[0]
        guarded_path: Path = Path(options[1]) / "verification.json"
        ordinary_path: Path = self.handoff / "verification.json"
        ordinary: dict = json.loads(ordinary_path.read_bytes())
        guarded: dict = json.loads(guarded_path.read_bytes())
        calendar_pins: dict[str, str] = {
            name: sha256((producer.stage.ROOT / name).read_bytes()).hexdigest()
            for name in (*producer.verify.MSIX_CALENDAR_INPUTS, producer.verify.MSIX_CALENDAR_RUST)
        }
        calendar: dict[str, object] = producer.verify.read_msix_calendar_source(producer.stage.ROOT, calendar_pins)
        lane: dict[str, object] = {
            "lane": producer.verify.MSIX_CALENDAR_LANE, "command": list(producer.verify.MSIX_CALENDAR_COMMAND),
            "exit_code": 0, "failure": None,
        }
        ordinary["source_sha256"].update(calendar_pins)
        ordinary["msix_assembly_inputs"] = {"calendar_source": calendar}
        ordinary["lanes"].append(lane)
        self.handoff_report["calendar_source"] = calendar
        ordinary_raw: bytes = json.dumps(ordinary).encode("utf-8")
        ordinary_path.write_bytes(ordinary_raw)
        self.handoff_pin = sha256(ordinary_raw).hexdigest()
        guarded["source_sha256"].update(calendar_pins)
        original_lanes: list[dict[str, object]] = guarded["lanes"]
        assembly: dict = guarded["msix_assembly_inputs"]
        role_images: dict[str, bytes] = {
            "nevrotick-lab-s02-engine.exe": b"engine", "nevrotick-lab-s02-broker.exe": b"broker",
        }

        def selected_options() -> tuple[str, ...]:
            raw: bytes = json.dumps(guarded).encode("utf-8")
            guarded_path.write_bytes(raw)
            return (*options[:3], sha256(raw).hexdigest(), *options[4:])

        refusals: tuple[tuple[object, list[dict[str, object]], str], ...] = (
            (None, [lane], "differs from the checked generation"),
            ({**calendar, "data_revision": True}, [lane], "differs from the checked generation"),
            (calendar, [], "requires one executed calendar source check"),
            (calendar, [lane, lane], "requires one executed calendar source check"),
            (calendar, [{**lane, "exit_code": 1}], "did not pass as configured"),
            (calendar, [{**lane, "command": ["python3"]}], "did not pass as configured"),
        )
        claimed: object
        lanes: list[dict[str, object]]
        diagnostic: str
        for index, (claimed, lanes, diagnostic) in enumerate(refusals):
            self.output = self.root / f"refusal-{index}"
            with (self.subTest(diagnostic=diagnostic),
                  patch.object(producer.stage, "role_images", return_value=role_images) as roles):
                if claimed is None:
                    assembly.pop("calendar_source", None)
                else:
                    assembly["calendar_source"] = claimed
                guarded["lanes"] = [*original_lanes, *lanes]
                result: tuple[int, str, str] = self.invoke(self.role_args + selected_options())
                self.assertEqual(result[:2], (1, ""))
                self.assertIn(diagnostic, result[2])
                roles.assert_not_called()
                self.assertFalse(self.output.exists())

        assembly["calendar_source"] = calendar
        guarded["lanes"] = [*original_lanes, lane]
        self.output = self.root / "restored"
        with patch.object(producer.stage, "role_images", return_value=role_images) as roles:
            accepted: tuple[int, str, str] = self.invoke(self.role_args + selected_options())
            roles.assert_called_once()
        self.assertEqual((accepted[0], accepted[2]), (0, ""))
        self.assertEqual((self.output / self.ui_path.name).read_bytes(), fixture[1])

    def test_guarded_ui_requires_the_original_object_and_keeps_it_outside_payload(self) -> None:
        options, guarded = self.guarded_fixture(with_entry_object=True)
        export: Path = Path(options[1])
        object_path: Path = export / "nevrotick-ui-entry.obj"
        original: bytes = object_path.read_bytes()
        object_path.unlink()
        role_images: dict[str, bytes] = {
            "nevrotick-lab-s02-engine.exe": b"engine", "nevrotick-lab-s02-broker.exe": b"broker",
        }
        with patch.object(producer.stage, "role_images", return_value=role_images) as read_roles:
            status, stdout, stderr = self.invoke(self.role_args + options)
            self.assertEqual((status, stdout), (1, ""), stderr)
            self.assertIn("UI entry object differs from the checked link", stderr)
            self.assertFalse(self.output.exists())
            read_roles.assert_not_called()

            unrelated: Path = self.root / "outside-entry.obj"
            unrelated.write_bytes(original)
            object_path.symlink_to(unrelated)
            status, stdout, stderr = self.invoke(self.role_args + options)
            self.assertEqual((status, stdout), (1, ""), stderr)
            self.assertIn("UI entry object differs from the checked link", stderr)
            self.assertFalse(self.output.exists())
            read_roles.assert_not_called()
            object_path.unlink()

            object_path.write_bytes(original + b"changed")
            status, stdout, stderr = self.invoke(self.role_args + options)
            self.assertEqual((status, stdout), (1, ""), stderr)
            self.assertIn("UI entry object differs from the checked link", stderr)
            self.assertFalse(self.output.exists())
            read_roles.assert_not_called()

            object_path.write_bytes(original)
            status, stdout, stderr = self.invoke(self.role_args + options)
            self.assertEqual((status, stderr), (0, ""))
            read_roles.assert_called_once()
        self.assertEqual((self.output / self.ui_path.name).read_bytes(), guarded)
        self.assertEqual(set(json.loads(stdout)["payload"]), {
            *self.artwork, *role_images, self.ui_path.name, "AppxManifest.xml", "resources.pri",
        })
        self.assertFalse((self.output / object_path.name).exists())

    def test_guarded_ui_refuses_conflicting_pe_claims_before_publishing(self) -> None:
        fixture: tuple[tuple[str, ...], bytes] = self.guarded_fixture(with_entry_object=True)
        options: tuple[str, ...] = fixture[0]
        receipt: Path = Path(options[1]) / "verification.json"
        original: bytes = receipt.read_bytes()
        report: dict[str, object] = json.loads(original)
        versioninfo: object = report["ui_versioninfo"]
        assert isinstance(versioninfo, dict)
        declarations: object = versioninfo["pe_declarations"]
        assert isinstance(declarations, dict)
        self.assertEqual(declarations["direct_import_descriptors"], 1)
        cases: tuple[tuple[str, str, object, str], ...] = (
            ("substituted-import", "static_imports", {"direct": ["version.dll"], "delay": []}, "static imports"),
            ("missing-imports", "static_imports", None, "static imports"),
            ("boolean-count", "pe_declarations", {**declarations, "direct_import_descriptors": True},
             "PE declarations"),
            ("missing-declarations", "pe_declarations", None, "PE declarations"),
            ("changed-product", "strings", {**versioninfo["strings"], "ProductName": "Other"}, "resource facts"),
            ("changed-translation", "translation", [1041, 1200], "resource facts"),
            # The bounded JSON reader refuses floats before PE readback.
            ("float-translation", "translation", [1033.0, 1200], "activation authoring"),
            ("boolean-fixed-word", "fixed", [*_FIXED[:9], True, *_FIXED[10:]], "resource facts"),
            ("integer-ui-access", "execution_manifest",
             {**versioninfo["execution_manifest"], "ui_access": 0}, "resource facts"),
            ("missing-manifest", "execution_manifest", None, "resource facts"),
        )
        label: str
        field: str
        value: object
        diagnostic: str
        for label, field, value, diagnostic in cases:
            self.output = self.root / label
            changed_versioninfo: dict[str, object] = dict(versioninfo)
            if value is None:
                del changed_versioninfo[field]
            else:
                changed_versioninfo[field] = value
            changed: bytes = json.dumps({**report, "ui_versioninfo": changed_versioninfo}).encode("utf-8")
            receipt.write_bytes(changed)
            repinned: tuple[str, ...] = (*options[:3], sha256(changed).hexdigest(), *options[4:])
            with self.subTest(label=label), patch.object(producer.stage, "role_images", return_value={}) as roles:
                result: tuple[int, str, str] = self.invoke(self.role_args + repinned)
                self.assertEqual(result[:2], (1, ""), result[2])
                self.assertIn(diagnostic, result[2])
                roles.assert_not_called()
                self.assertFalse(self.output.exists())

        receipt.write_bytes(original)
        self.output = self.root / "restored-guarded-ui"
        with patch.object(producer.stage, "role_images", return_value={}) as roles:
            restored: tuple[int, str, str] = self.invoke(self.role_args + options)
            self.assertEqual((restored[0], restored[2]), (0, ""))
            roles.assert_called_once()
        self.assertEqual((self.output / self.ui_path.name).read_bytes(), fixture[1])

    def test_guarded_ui_refuses_boolean_pdb_age_before_staging(self) -> None:
        """The original PDB has age 1, which must not agree with JSON true."""
        options, _ = self.guarded_fixture()
        receipt: Path = Path(options[1]) / "verification.json"
        report: dict = json.loads(receipt.read_bytes())
        report["artifact"]["symbols"]["age"] = True
        changed: bytes = json.dumps(report).encode("utf-8")
        receipt.write_bytes(changed)
        repinned: tuple[str, ...] = (*options[:3], sha256(changed).hexdigest(), *options[4:])
        with patch.object(producer.stage, "role_images", return_value={}) as roles:
            status, stdout, stderr = self.invoke(self.role_args + repinned)
            self.assertEqual((status, stdout), (1, ""), stderr)
            self.assertIn("symbols differ", stderr)
            roles.assert_not_called()
        self.assertFalse(self.output.exists())

    def test_map_only_guarded_ui_keeps_the_original_declarations_requirement(self) -> None:
        fixture: tuple[tuple[str, ...], bytes] = self.guarded_fixture()
        options: tuple[str, ...] = fixture[0]
        receipt: Path = Path(options[1]) / "verification.json"
        original: bytes = receipt.read_bytes()
        report: dict[str, object] = json.loads(original)
        versioninfo: object = report["ui_versioninfo"]
        assert isinstance(versioninfo, dict)
        self.assertNotIn("static_imports", versioninfo)
        del versioninfo["pe_declarations"]
        changed: bytes = json.dumps(report).encode("utf-8")
        receipt.write_bytes(changed)
        repinned: tuple[str, ...] = (*options[:3], sha256(changed).hexdigest(), *options[4:])
        with patch.object(producer.stage, "role_images", return_value={}) as roles:
            refused: tuple[int, str, str] = self.invoke(self.role_args + repinned)
            self.assertEqual(refused[:2], (1, ""), refused[2])
            self.assertIn("PE declarations", refused[2])
            roles.assert_not_called()
            self.assertFalse(self.output.exists())

            receipt.write_bytes(original)
            restored: tuple[int, str, str] = self.invoke(self.role_args + options)
            self.assertEqual((restored[0], restored[2]), (0, ""))
            roles.assert_called_once()
        self.assertEqual((self.output / self.ui_path.name).read_bytes(), fixture[1])

    def test_guarded_ui_refuses_changed_entry_code_even_with_a_matching_image_pin(self) -> None:
        options, guarded = self.guarded_fixture(with_entry_object=True)
        export: Path = Path(options[1])
        receipt: Path = export / "verification.json"
        original_receipt: bytes = receipt.read_bytes()
        image: Path = export / self.ui_path.name
        changed: bytearray = bytearray(guarded)
        # The inert fixture's non-relocated ExitProcess status immediate is 50.
        self.assertEqual(changed[0x3BE], 50)
        changed[0x3BE] = 51
        image.write_bytes(changed)
        image_pin: str = sha256(changed).hexdigest()
        report: dict = json.loads(original_receipt)
        report["artifact"]["sha256"] = image_pin
        report["ui_versioninfo"]["image_sha256"] = image_pin
        report["ui_preentry"]["image_sha256"] = image_pin
        raw: bytes = json.dumps(report).encode("utf-8")
        receipt.write_bytes(raw)
        repinned: tuple[str, ...] = (*options[:3], sha256(raw).hexdigest(), *options[4:])
        with patch.object(producer.stage, "role_images") as read_roles:
            status, stdout, stderr = self.invoke(self.role_args + repinned)
            read_roles.assert_not_called()
        self.assertEqual((status, stdout), (1, ""), stderr)
        self.assertIn("Linked UI entry instructions differ from the COFF object", stderr)
        self.assertFalse(self.output.exists())

    def test_guarded_ui_requires_all_three_arguments_and_combined_roles(self) -> None:
        options: tuple[str, ...]
        options, _ = self.guarded_fixture()
        inert: tuple[str, ...] = ("--inert", str(self.inert), "--inert-sha256", self.inert_pin)
        for arguments in (self.role_args + options[:4], self.role_args + options[2:],
                          self.role_args + options[:2] + options[4:], inert + options):
            with self.subTest(arguments=arguments):
                status, stdout, stderr = self.invoke(arguments, parsed=False)
                self.assertEqual((status, stdout), (2, ""))
                self.assertIn("error:", stderr)
                self.assertFalse(self.output.exists())

    def test_recovery_dependency_target_changes_only_the_guarded_manifest(self) -> None:
        options: tuple[str, ...]
        options, _ = self.guarded_fixture()
        linked: Path = self.role_directory / (self.role_receipt.stem + "-artifacts")
        role_report: dict[str, object]
        _, _, role_report = write_guarded_role_export(linked)
        role_report["source_sha256"] = {
            **GUARDED_ROLE_SOURCES, "tools/windows-service-fixture/msix/service_entry.c": "b" * 64,
        }
        role_receipt: bytes = json.dumps(role_report).encode("utf-8")
        self.role_receipt.write_bytes(role_receipt)
        arguments: tuple[str, ...] = (*self.role_args[:-1], sha256(role_receipt).hexdigest(), *options)
        status: int
        stdout: str
        stderr: str
        status, stdout, stderr = self.invoke(arguments)
        self.assertEqual((status, stderr), (0, ""))
        default_report: dict = json.loads(stdout)
        self.assertNotIn("recovery_dependency_target", default_report)
        default_output: Path = self.output
        manifest_name: str = "AppxManifest.xml"
        default_manifest: bytes = (default_output / manifest_name).read_bytes()
        self.assertNotIn(b"uap15", default_manifest)
        self.assertNotIn(b"DependencyTarget", default_manifest)

        self.output = self.root / "recovery-payload"
        status, stdout, stderr = self.invoke((*arguments, "--recovery-dependency-target"))
        self.assertEqual((status, stderr), (0, ""))
        recovery_manifest: bytes = (self.output / manifest_name).read_bytes()
        expected_manifest: bytes = default_manifest.replace(
            b' IgnorableNamespaces="uap uap10 rescap trustedlaunch desktop6"',
            b' xmlns:uap15="http://schemas.microsoft.com/appx/manifest/uap/windows10/15"'
            b' IgnorableNamespaces="uap uap10 rescap trustedlaunch desktop6 uap15"',
        ).replace(
            b"</Properties>\n",
            b"  <uap15:DependencyTarget>true</uap15:DependencyTarget>\n</Properties>\n",
        )
        self.assertEqual(recovery_manifest, expected_manifest)
        self.assertEqual(json.loads(stdout), {
            **default_report, "recovery_dependency_target": True,
            "payload": {**default_report["payload"], manifest_name: sha256(expected_manifest).hexdigest()},
        })
        for name in default_report["payload"].keys() - {manifest_name}:
            self.assertEqual((self.output / name).read_bytes(), (default_output / name).read_bytes(), name)

    def test_recovery_dependency_target_requires_guarded_combined_authoring(self) -> None:
        inert: tuple[str, ...] = ("--inert", str(self.inert), "--inert-sha256", self.inert_pin)
        for arguments in (inert, self.role_args):
            with self.subTest(arguments=arguments):
                status: int
                stdout: str
                stderr: str
                status, stdout, stderr = self.invoke((*arguments, "--recovery-dependency-target"), parsed=False)
                self.assertEqual((status, stdout), (2, ""))
                self.assertIn("the recovery dependency target requires guarded UI and service roles", stderr)
                self.assertFalse(self.output.exists())

    def test_guarded_sdk_handoff_binds_pack_inputs_to_the_atomic_publication(self) -> None:
        options: tuple[str, ...]
        guarded: bytes
        options, guarded = self.guarded_fixture()
        sdk: Path = self.root / "sdk"
        sdk_inputs: dict[str, bytes] = {
            name: f"inert fixture leaf {name}".encode("ascii") for name in (
                "Microsoft.Windows.Build.Appx.AppxPackaging.dll.manifest",
                "Microsoft.Windows.Build.Appx.OpcServices.dll.manifest",
                "appxpackaging.dll",
                "en-US/AppxPackaging.dll.mui",
                "makeappx.exe",
                "opcservices.dll",
            )
        }
        name: str
        data: bytes
        for name, data in sdk_inputs.items():
            leaf: Path = sdk / name
            leaf.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
            leaf.write_bytes(data)
        sdk_pins: dict[str, str] = {name: sha256(data).hexdigest() for name, data in sdk_inputs.items()}
        role_images: dict[str, bytes] = {
            "nevrotick-lab-s02-engine.exe": b"linked engine fixture",
            "nevrotick-lab-s02-broker.exe": b"linked broker fixture",
        }
        args: tuple[str, ...] = self.role_args + options + ("--sdk-source", str(sdk))
        tampered: Path = sdk / "en-US/AppxPackaging.dll.mui"
        original: bytes = tampered.read_bytes()
        with (patch.object(producer.stage, "SDK_SHA256", sdk_pins),
              patch.object(producer.stage, "role_images", return_value=role_images) as read_roles):
            tampered.write_bytes(b"!" + original[1:])
            status, stdout, stderr = self.invoke(args)
            self.assertEqual((status, stdout), (1, ""))
            self.assertIn("Fixture input hash or size differs", stderr)
            self.assertFalse(self.output.exists())
            self.assertEqual(list(self.root.glob(".nevrotick-metadata-*")), [])

            tampered.write_bytes(original)
            status, stdout, stderr = self.invoke(args)
            self.assertEqual((status, stderr), (0, ""))
            report: dict[str, object] = json.loads(stdout)
            inventory: bytes = (self.output / "input-set.json").read_bytes()
            expected_payload: dict[str, bytes] = {
                **self.artwork, **role_images, self.ui_path.name: guarded, "resources.pri": self.pri,
                "AppxManifest.xml": producer.combined_manifest(self.properties),
            }
            expected: dict[str, bytes] = {
                **{f"sdk/{name}": data for name, data in sdk_inputs.items()},
                **{f"payload/{name}": data for name, data in expected_payload.items()},
                "input-set.json": inventory,
            }
            payload_pins: dict[str, str] = {
                name: sha256(data).hexdigest() for name, data in expected_payload.items()
            }
            self.assertEqual(json.loads(inventory), {"sdk": sdk_pins, "payload": payload_pins})
            self.assertEqual(report["sdk"], sdk_pins)
            self.assertEqual(report["payload"], payload_pins)
            self.assertEqual(report["input_set_sha256"], sha256(inventory).hexdigest())
            self.assertIs(report["assembly_ready"], False)
            self.assertEqual(len(expected), 63)

            status, stdout, stderr = self.invoke(args)
            self.assertEqual((status, stdout), (1, ""))
            self.assertIn("File exists", stderr)
            self.assertEqual(read_roles.call_args_list, [
                call(self.role_receipt, self.role_pin, require_baseline_entry=True, matching_sources=GUARDED_ROLE_SOURCES),
            ] * 3)
        actual: dict[str, bytes] = {
            path.relative_to(self.output).as_posix(): path.read_bytes()
            for path in self.output.rglob("*") if path.is_file()
        }
        self.assertEqual(actual, expected)

    def test_sdk_handoff_requires_the_guarded_profile(self) -> None:
        status, stdout, stderr = self.invoke(
            self.role_args + ("--sdk-source", str(self.root / "unused-sdk")), parsed=False,
        )
        self.assertEqual((status, stdout), (2, ""))
        self.assertIn("SDK handoff requires guarded UI and service roles", stderr)
        self.assertFalse(self.output.exists())

    def test_guarded_ui_refuses_crossed_evidence_without_publishing(self) -> None:
        options: tuple[str, ...]
        options, _ = self.guarded_fixture()
        crossed: tuple[str, ...] = (*options[:3], self.handoff_pin, *options[4:])
        status, stdout, stderr = self.invoke(self.role_args + crossed)
        self.assertEqual((status, stdout), (1, ""))
        self.assertIn("differs from the checked generation", stderr)
        self.assertFalse(self.output.exists())

        Path(options[5]).write_bytes(b"crossed link map")
        status, stdout, stderr = self.invoke(self.role_args + options)
        self.assertEqual((status, stdout), (1, ""))
        self.assertIn("Fixture input hash or size differs", stderr)
        self.assertFalse(self.output.exists())

    def test_guarded_ui_refuses_stale_tray_source_with_matching_resources(self) -> None:
        options, _ = self.guarded_fixture(stale_tray=True)
        role_images: dict[str, bytes] = {
            "nevrotick-lab-s02-engine.exe": b"engine", "nevrotick-lab-s02-broker.exe": b"broker",
        }
        with patch.object(producer.stage, "role_images", return_value=role_images):
            status, stdout, stderr = self.invoke(self.role_args + options)
        self.assertEqual((status, stdout), (1, ""), stderr)
        self.assertIn("Guarded UI build inputs differ", stderr)
        self.assertFalse(self.output.exists())

    def test_guarded_cli_rejects_a_repinned_stale_role_export_before_publication(self) -> None:
        options: tuple[str, ...]
        guarded: bytes
        options, guarded = self.guarded_fixture()
        linked: Path = self.role_directory / (self.role_receipt.stem + "-artifacts")
        images: dict[str, bytes]
        report: dict[str, object]
        images, _, report = write_guarded_role_export(linked)
        sources: dict[str, str] = {**GUARDED_ROLE_SOURCES, "tools/windows-service-fixture/msix/service_entry.c": "b" * 64}
        report["source_sha256"] = {**sources, "crates/nevrotick-ui/startup/cpu_entry_control.c": "a" * 64}
        stale: bytes = json.dumps(report).encode("utf-8")
        self.role_receipt.write_bytes(stale)
        status, stdout, stderr = self.invoke((*self.role_args[:-1], sha256(stale).hexdigest()) + options)
        self.assertEqual((status, stdout), (1, ""), stderr)
        self.assertIn("Service role source pins differ from the selected UI build", stderr)
        self.assertFalse(self.output.exists())

        report["source_sha256"] = sources
        healthy: bytes = json.dumps(report).encode("utf-8")
        # Only the service declaration and its outer pin change. The held
        # files and all matching build sources still agree with the UI.
        changed: dict = json.loads(healthy)
        changed["artifacts"]["nevrotick-lab-s02-engine"]["raw_pe"]["guard_function_count"] = 3
        contradictory: bytes = json.dumps(changed).encode("utf-8")
        self.role_receipt.write_bytes(contradictory)
        before = set(self.output.parent.iterdir())
        status, stdout, stderr = self.invoke((*self.role_args[:-1], sha256(contradictory).hexdigest()) + options)
        self.assertEqual((status, stdout), (1, ""), stderr)
        self.assertIn("Guarded link facts differ from the held nevrotick-lab-s02-engine PE", stderr)
        self.assertFalse(self.output.exists())
        self.assertEqual(set(self.output.parent.iterdir()), before)

        self.role_receipt.write_bytes(healthy)
        status, stdout, stderr = self.invoke((*self.role_args[:-1], sha256(healthy).hexdigest()) + options)
        self.assertEqual((status, stderr), (0, ""))
        self.assertEqual(json.loads(stdout)["role_link_receipt_sha256"], sha256(healthy).hexdigest())
        self.assertEqual((self.output / self.ui_path.name).read_bytes(), guarded)
        name: str
        expected: bytes
        for name, expected in images.items():
            self.assertEqual((self.output / name).read_bytes(), expected)

    def test_guarded_ui_binds_checkers_before_pairing(self) -> None:
        """Repin contradictory checker facts without changing held images or shared hashes."""
        options: tuple[str, ...] = self.guarded_fixture()[0]
        guarded: Path = Path(options[1]) / "verification.json"
        for path in (self.handoff / "verification.json", guarded):
            original: bytes = path.read_bytes()
            for change in ("omit", "cross", "extra", "absent"):
                with self.subTest(export=path.parent.name, change=change):
                    report: dict[str, object] = json.loads(original)
                    pins: dict[str, str] = GUI_CHECKERS.copy()
                    if change == "omit":
                        del pins["scripts/verify.py"]
                    elif change == "cross":
                        pins["scripts/verify.py"] = pins["scripts/check-environment.py"]
                    elif change == "extra":
                        pins["Cargo.toml"] = GUARDED_ROLE_SOURCES["Cargo.toml"]
                    report["checker_sha256"] = pins
                    if change == "absent":
                        del report["checker_sha256"]
                    raw: bytes = json.dumps(report).encode()
                    path.write_bytes(raw)
                    pin: str = sha256(raw).hexdigest()
                    selected: tuple[str, ...] = options
                    if path == guarded:
                        selected = (*options[:3], pin, *options[4:])
                    else:
                        self.handoff_pin = pin
                    with patch.object(producer.stage, "role_images", side_effect=ValueError("role read reached")) as roles:
                        status, stdout, stderr = self.invoke(self.role_args + selected)
                    self.assertEqual((status, stdout), (1, ""))
                    self.assertIn("checker", stderr)
                    roles.assert_not_called()
                    self.assertFalse(self.output.exists())
            path.write_bytes(original)
            if path != guarded:
                self.handoff_pin = sha256(original).hexdigest()

    def test_guarded_ui_requires_both_pinned_build_identities(self) -> None:
        for kind in ("missing-source", "shared-entry", "extra-source", "different-profile"):
            with self.subTest(kind=kind):
                options, _ = self.guarded_fixture()
                receipt_path: Path = Path(options[1]) / "verification.json"
                guarded: dict = json.loads(receipt_path.read_bytes())
                if kind == "missing-source":
                    del guarded["source_sha256"]
                elif kind == "shared-entry":
                    guarded["source_sha256"]["crates/nevrotick-ui/startup/cpu_entry.c"] = "1" * 64
                elif kind == "extra-source":
                    guarded["source_sha256"]["crates/nevrotick-ui/src/extra.rs"] = "2" * 64
                else:
                    guarded["dependency_profile"] = "engine-ke-association"
                raw: bytes = json.dumps(guarded).encode("utf-8")
                receipt_path.write_bytes(raw)
                selected: tuple[str, ...] = (*options[:3], sha256(raw).hexdigest(), *options[4:])
                with patch.object(producer.stage, "role_images") as read_roles:
                    status, stdout, stderr = self.invoke(self.role_args + selected)
                    read_roles.assert_not_called()
                self.assertEqual((status, stdout), (1, ""), stderr)
                self.assertIn("frozen source map" if kind == "missing-source" else "build inputs differ", stderr)
                self.assertFalse(self.output.exists())

    def test_guarded_ui_refuses_unbound_entry_and_changed_generation_or_resources(self) -> None:
        for kwargs, reason in (
            ({"missing_guard": True}, "guarded"),
            ({"generation": "6" * 64}, "generation"),
            ({"version": b"different version resource"}, "resource"),
        ):
            with self.subTest(reason=reason):
                options, _ = self.guarded_fixture(**kwargs)
                status, stdout, stderr = self.invoke(self.role_args + options)
                self.assertEqual((status, stdout), (1, ""))
                self.assertIn(reason, stderr.lower())
                self.assertFalse(self.output.exists())

    def test_rejects_unlisted_missing_and_substituted_ui_without_publishing(self) -> None:
        files: dict[str, dict[str, str]] = self.handoff_report["files"]
        ui_row: dict[str, str] = files.pop(self.ui_path.name)
        role_images: dict[str, bytes] = {
            "nevrotick-lab-s02-engine.exe": b"engine", "nevrotick-lab-s02-broker.exe": b"broker",
        }
        with patch.object(producer.stage, "role_images", return_value=role_images):
            status, stdout, stderr = self.invoke(self.role_args)
            self.assertEqual((status, stdout), (1, ""), stderr)
            self.assertFalse(self.output.exists())
            files[self.ui_path.name] = {**ui_row, "disposition": "excluded-observe-image"}
            status, stdout, stderr = self.invoke(self.role_args)
            self.assertEqual((status, stdout), (1, ""), stderr)
            self.assertFalse(self.output.exists())
            files[self.ui_path.name] = ui_row
            self.ui_path.unlink()
            status, stdout, stderr = self.invoke(self.role_args)
            self.assertEqual((status, stdout), (1, ""), stderr)
            self.assertFalse(self.output.exists())
            self.ui_path.write_bytes(b"substituted UI fixture")
            self.output.mkdir(mode=0o700)
            marker: Path = self.output / "prior"
            marker.write_bytes(b"unchanged")
            status, stdout, stderr = self.invoke(self.role_args)
            self.assertEqual((status, stdout), (1, ""), stderr)
            self.assertIn("differs from the checked generation", stderr)
            self.assertEqual(list(self.output.iterdir()), [marker])
            self.assertEqual(marker.read_bytes(), b"unchanged")

    def test_rejects_the_role_reader_failure_without_partial_output(self) -> None:
        with patch.object(producer.stage, "role_images", side_effect=ValueError("fixture role read refused")) as read:
            status, stdout, stderr = self.invoke(self.role_args)
            read.assert_called_once_with(self.role_receipt, self.role_pin)
        self.assertEqual((status, stdout), (1, ""))
        self.assertIn("fixture role read refused", stderr)
        self.assertEqual(set(self.root.iterdir()), {
            self.handoff, self.pri_dir, self.inert, self.role_directory,
        })

    def test_stages_a_relocated_role_export_and_refuses_crossed_inputs(self) -> None:
        linked: Path = self.role_directory / (self.role_receipt.stem + "-artifacts")
        linked.mkdir(mode=0o700)
        logical: Path = producer.stage.RECEIPTS.relative_to(producer.stage.ROOT) / linked.name
        engine: str
        broker: str
        engine, broker = producer.stage.BINS
        images: dict[str, bytes] = {}
        symbols: dict[str, bytes] = {}
        rows: dict[str, dict[str, str]] = {}
        for role, guid in ((engine, _UI_GUID), (broker, _OBSERVE_GUID)):
            image: str = role + ".exe"
            pdb: str = role.replace("-", "_") + ".pdb"
            images[image] = bytes(_image(3, pdb_path=pdb, guid=guid))
            symbols[pdb] = bytes(_pdb(guid=guid))
            (linked / image).write_bytes(images[image])
            (linked / pdb).write_bytes(symbols[pdb])
            rows[role] = {"image": str(logical / image), "pdb": str(logical / pdb),
                          "image_sha256": sha256(images[image]).hexdigest(),
                          "pdb_sha256": sha256(symbols[pdb]).hexdigest()}
        report: dict[str, object] = {"status": "passed", "lane": "link", "bookends_passed": True,
                                     "index_bytes_unchanged": True, "artifacts": rows}
        healthy: bytes = json.dumps(report).encode("utf-8")
        self.role_receipt.write_bytes(healthy)
        arguments: tuple[str, ...] = (*self.role_args[:-1], sha256(healthy).hexdigest())

        status, stdout, stderr = self.invoke(arguments)
        self.assertEqual(status, 0, stderr)
        self.assertEqual(stderr, "")
        produced: dict[str, object] = json.loads(stdout)
        self.assertFalse(produced["assembly_ready"])
        for name, expected in images.items():
            self.assertEqual((self.output / name).read_bytes(), expected)
        self.assertFalse(any((self.output / name).exists() for name in symbols))
        prior: dict[Path, bytes] = {path: path.read_bytes() for path in self.output.rglob("*") if path.is_file()}

        standalone_output: Path = linked / "payload"
        standalone: list[str] = [
            "prepare_payload", "--receipt", str(self.role_receipt), "--receipt-sha256", arguments[-1],
            "--inert", str(self.inert), "--inert-sha256", self.inert_pin,
            "--inert-receipt-sha256", "0" * 64, "--output", str(standalone_output),
        ]
        out: io.StringIO = io.StringIO()
        err: io.StringIO = io.StringIO()
        with (patch.object(sys, "argv", standalone), redirect_stdout(out), redirect_stderr(err),
              self.assertRaises(SystemExit) as failure):
            producer.stage.main()
        self.assertEqual((failure.exception.code, out.getvalue()), (1, ""))
        self.assertIn("output-overlaps-source", err.getvalue())
        self.assertFalse(standalone_output.exists())

        image_path: str = rows[engine]["image"]
        rows[engine]["image"] = rows[broker]["image"]
        crossed: bytes = json.dumps(report).encode("utf-8")
        self.role_receipt.write_bytes(crossed)
        status, stdout, stderr = self.invoke((*arguments[:-1], sha256(crossed).hexdigest()))
        self.assertEqual((status, stdout), (1, ""))
        self.assertIn("maps a role to a different image or symbol file", stderr)
        rows[engine]["image"] = image_path
        self.role_receipt.write_bytes(healthy)

        engine_pdb: str = Path(rows[engine]["pdb"]).name
        broker_pdb: str = Path(rows[broker]["pdb"]).name
        (linked / engine_pdb).write_bytes(symbols[broker_pdb])
        status, stdout, stderr = self.invoke(arguments)
        self.assertEqual((status, stdout), (1, ""))
        self.assertIn("PDB GUID or age differs", stderr)
        self.assertEqual({path: path.read_bytes() for path in self.output.rglob("*") if path.is_file()}, prior)
        (linked / engine_pdb).write_bytes(symbols[engine_pdb])
        self.output = self.root / "restored-payload"
        status, stdout, stderr = self.invoke(arguments)
        self.assertEqual((status, stderr), (0, ""))
        self.assertEqual(produced, json.loads(stdout))


if __name__ == "__main__":
    unittest.main()
