# SPDX-License-Identifier: GPL-2.0-only
"""Stage the fixed unsigned ArtworkLab payload from independently pinned inputs."""

import argparse
from pathlib import Path
import re
import sys
from typing import Any, NamedTuple, cast
from xml.etree import ElementTree as ET

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prepare_payload as stage
from check_artwork_package import PRI_SIGNATURE
from check_package import is_sha256, parse_xml
from metadata.pipeline.__main__ import _Parser, _write_line
from metadata.pipeline.delivery import _equal
import verify
from windows_pe import MAX_PE_BYTES, pe_image_declarations, read_export_pair, ui_resource_payloads
from windows_versioninfo import UiExecutionManifest, VersionInfo, decode_ui_resource_payloads

IDENTITY: str = "NevroTick.S06.ArtworkLab"
UI_IMAGE: str = "nevrotick-ui.exe"
ARTWORK_PREFIX: str = "msix-inputs/"
PROPERTIES: str = "msix-authoring/authoring/msix-properties.xml"
GROUPS: dict[str, int] = {"PackageLogo.png": 3, "Square150x150Logo.png": 3, "Square44x44Logo.png": 45}
OMITTED_ARTWORK: str = "Assets/Square44x44Logo.targetsize-16_altform-unplated.png"
# Reviewed build of inert.c retained in the unsigned MakeAppx fixture evidence.
INERT_SHA256: str = "466e48e377946eed00c03469c8a0e24d51e1774a391b221b26136cefc26abe98"
# The disabled-service authoring owns the exact extension block.
ROLE_MANIFEST_SHA256: str = "76f52cde2c3fc40b39a2150f3529df0bcab76d99886293fef81e71e33881b41c"
XML_DECLARATION: bytes = b'<?xml version="1.0" encoding="utf-8"?>\n'
TRUSTED_LAUNCH_NS: bytes = b' xmlns:trustedlaunch="http://schemas.microsoft.com/appx/manifest/trustedlaunch/windows10"'
MANIFEST_TOP: bytes = (
    XML_DECLARATION
    + b'<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"'
    b' xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"'
    b' xmlns:uap10="http://schemas.microsoft.com/appx/manifest/uap/windows10/10"'
    b' xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"'
    + TRUSTED_LAUNCH_NS
    + b' IgnorableNamespaces="uap uap10 rescap trustedlaunch">\n'
    + b'  <Identity Name="NevroTick.S06.ArtworkLab" Publisher="CN=NevroTick S06 Laboratory"'
    b' Version="1.0.0.0" ProcessorArchitecture="x64" />\n'
)
MANIFEST_BOTTOM: bytes = br'''  <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.26100.0" MaxVersionTested="10.0.26100.0" /></Dependencies>
  <Resources><Resource Language="en-US" /></Resources>
  <Applications>
    <Application Id="Inert" Executable="Inert.exe" uap10:RuntimeBehavior="packagedClassicApp" uap10:TrustLevel="mediumIL">
      <uap:VisualElements DisplayName="NevroTick artwork laboratory" Description="Offline resource assembly fixture"
        BackgroundColor="transparent" Square44x44Logo="Assets\Square44x44Logo.png"
        Square150x150Logo="Assets\Square150x150Logo.png" AppListEntry="none" />
    </Application>
  </Applications>
  <Capabilities><rescap:Capability Name="runFullTrust" /></Capabilities>
</Package>
'''


class UiBuildInputs(NamedTuple):
    """The verifier's selected dependency profile, frozen source map and claimed RC hashes."""

    profile: str
    source_sha256: dict[str, str]
    rc_sha256: dict[str, str]

    def service_matching_sources(self) -> dict[str, str]:
        """Project the shared product pins without the UI verifier's extra inputs."""
        windows_input_files: set[str] = set(verify.WINDOWS_PE_INPUT_FILES + verify.WINDOWS_UI_INPUT_FILES)
        return {name: digest for name, digest in self.source_sha256.items() if name not in windows_input_files}


def read_build_receipt(anchor: Path, descriptor: int, pin: str) -> dict[str, Any]:
    """Read the same pinned build receipt from the held export directory."""
    receipt: bytes = verify.read_bound_msix_leaf(
        anchor / "verification.json", pin, staging_descriptor=descriptor,
        maximum=verify.MSIX_HANDOFF_RECEIPT_MAX_BYTES,
    )
    return verify.decode_msix_authoring(receipt)


def ui_build_inputs(report: dict[str, Any]) -> UiBuildInputs:
    """Admit the recorded build-input identity before comparing two receipts."""
    profile: object = report.get("dependency_profile")
    source: object = report.get("source_sha256")
    if type(profile) is not str or profile not in ("default", verify.SLINT.EP1_PROFILE):
        raise ValueError("UI build receipt lacks the selected dependency profile.")
    required: set[str] = {
        "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml",
        "policy/ui-m0-dependencies.json", "crates/nevrotick-ui/Cargo.toml",
    }
    if (type(source) is not dict or not required <= source.keys()
            or not all(type(pin) is str and re.fullmatch(r"[0-9a-f]{64}", pin)
                       for pin in source.values())):
        raise ValueError("UI build receipt lacks the frozen source map.")
    # Both admitted Windows profiles use the schema-3 UI and native input checkers.
    # Require their original bytes to agree with this receipt, even after relocation.
    checkers: object = report.get("checker_sha256")
    required_checkers: set[str] = set((*verify.CHECKER_FILES, *verify.UI_TEXT_CHECKER_FILES,
                                       *verify.UI_NATIVE_INPUT_CHECKER_FILES))
    if (type(checkers) is not dict or checkers.keys() != required_checkers
            or any(name not in source or checkers[name] != source[name] for name in required_checkers)):
        raise ValueError("UI build checker inventory differs from the frozen source map.")
    verify.check_version_tool_receipt(report, "ui")
    rc_sha256: dict[str, str] = {"ui": verify.version_source_sha256(report, "ui")}
    if "observe_versioninfo" in report:
        rc_sha256["observe"] = verify.version_source_sha256(report, "observe")
    # The compiler takes both roles from one generated tree. RC hashes
    # alone can stay identical when other metadata inputs change.
    assembly: object = report.get("msix_assembly_inputs", {})
    if type(assembly) is not dict:
        raise ValueError("Windows MSIX assembly inputs must be an object.")
    generation: object = assembly.get("generation_receipt_sha256")
    ui: dict[str, object] = report["ui_versioninfo"]
    observe: dict[str, object] = report.get("observe_versioninfo", {})
    # Historical reports can omit the generation entirely or carry an RC-only sibling.
    if ("generation_receipt_sha256" in assembly or "generation_sha256" in ui or "generation_sha256" in observe):
        if (not is_sha256(generation) or ui.get("generation_sha256") != generation
                or observe.get("generation_sha256", generation) != generation):
            raise ValueError("Windows metadata generation differs.")
    return UiBuildInputs(profile, cast(dict[str, str], source), rc_sha256)


def handoff_snapshot(
    path: Path, pin: str, *, include_ui: bool = False, include_build_inputs: bool = False,
) -> tuple[dict[str, bytes], bytes, str, UiBuildInputs | None]:
    """Recheck the selected art, Properties and optional UI on one held export."""
    descriptor: int
    anchor: Path
    with stage.held_directory(path) as (descriptor, anchor):
        observed: dict[str, Any] = verify.inspect_msix_handoff(stage.ROOT, path, pin)
        stage._parent_unchanged(path, descriptor)
        files: dict[str, dict[str, Any]] = observed["files"]
        artwork: dict[str, str] = {
            name: row["sha256"] for name, row in files.items()
            if row["disposition"] == "unadmitted-artwork"
        }
        required: set[str] = {
            ARTWORK_PREFIX + "Assets/" + name
            for name in verify.MSIX_BASE_ARTWORK.keys() | verify.MSIX_VARIANT_ARTWORK.keys()
        }
        stage.require(
            observed["assembly_ready"] is False and observed["package_identity"] is None
            and artwork.keys() == required
            and files.get(PROPERTIES, {}).get("disposition") == "private-authoring",
            "ArtworkLab handoff selection differs.",
        )
        selected: dict[str, bytes] = {
            name.removeprefix(ARTWORK_PREFIX): verify.read_bound_msix_leaf(
                anchor / name, image_digest, staging_descriptor=descriptor, maximum=256 * 1024,
            )
            for name, image_digest in artwork.items()
        }
        properties: bytes = verify.read_bound_msix_leaf(
            anchor / PROPERTIES, files[PROPERTIES]["sha256"], staging_descriptor=descriptor,
        )
        if include_ui:
            image: dict[str, Any] = files.get(UI_IMAGE, {})
            stage.require(image.get("disposition") == "unadmitted-ui-image",
                          "ArtworkLab requires the checked UI image from this handoff.")
            selected[UI_IMAGE] = verify.read_bound_msix_leaf(
                anchor / UI_IMAGE, image["sha256"], staging_descriptor=descriptor, maximum=MAX_PE_BYTES,
            )
        build: UiBuildInputs | None = (
            ui_build_inputs(read_build_receipt(anchor, descriptor, pin)) if include_build_inputs else None
        )
        return selected, properties, observed["generation_receipt_sha256"], build


def guarded_ui_snapshot(
    path: Path, pin: str, map_path: Path, *, generation: str, matching_ui: bytes,
    matching_build: UiBuildInputs,
) -> tuple[bytes, UiBuildInputs]:
    """Admit held guarded UI bytes and build inputs before returning them for staging."""
    descriptor: int
    anchor: Path
    with stage.held_directory(path) as (descriptor, anchor):
        report: dict[str, Any] = read_build_receipt(anchor, descriptor, pin)
        inspection: object = report.get("msix_assembly_inputs")
        entry: object = report.get("ui_preentry")
        stage.require(
            report.get("status") == "passed" and report.get("native_windows_execution") == "not performed"
            and type(inspection) is dict and inspection.get("generation_receipt_sha256") == generation
            and type(entry) is dict,
            "Guarded UI requires the same authoring generation and its baseline entry receipt.",
        )
        guarded_build: UiBuildInputs = ui_build_inputs(report)
        # The ordinary handoff checked both RC hashes against the original generation.
        # A UI-only receipt need not claim Observe, but any supplied claim must match.
        stage.require(
            guarded_build.rc_sha256.items() <= matching_build.rc_sha256.items(),
            "Guarded UI version sources differ from the selected handoff.",
        )
        entry_sources: set[str] = {verify.UI_ENTRY_SOURCE, verify.UI_ENTRY_CONTROL_SOURCE}
        stage.require(
            guarded_build.profile == matching_build.profile
            and entry_sources <= guarded_build.source_sha256.keys()
            and guarded_build.source_sha256.keys() - matching_build.source_sha256.keys() <= entry_sources
            and all(guarded_build.source_sha256.get(name) == digest
                    for name, digest in matching_build.source_sha256.items()),
            "Guarded UI build inputs differ from the selected handoff.",
        )
        verify.read_msix_calendar_receipt(stage.ROOT, report, inspection)
        artifact: dict[str, Any] = report["artifact"]
        image: str
        symbols: str
        image, symbols = verify._msix_handoff_image(
            artifact, report["ui_versioninfo"], "ui", "fixture", "nevrotick-ui", generation,
        )
        data: bytes
        image_pin: str
        symbol_facts: dict[str, str | int]
        (data, image_pin), _, symbol_facts = read_export_pair(anchor / image, anchor / symbols, subsystem="gui")
        claimed_symbols: dict[str, object] = {key: artifact["symbols"][key] for key in ("sha256", "guid", "age")}
        stage.require(image_pin == artifact["sha256"] == entry.get("image_sha256")
                      and _equal(claimed_symbols, symbol_facts),
                      "Guarded UI image or symbols differ from the pinned export.")
        link_map: bytes = stage.read_bound(map_path, 32 * 1024**2, entry["map_sha256"])
        observed: dict[str, object] = verify.check_bound_ui_entry(
            data, link_map, entry, object_path=anchor / verify.UI_ENTRY_OBJECT_LEAF,
            staging_descriptor=descriptor,
        )
        stage.require(all(type(entry.get(name)) is type(value) and entry[name] == value
                          for name, value in observed.items()),
                      "Guarded UI PE entry differs from the pinned link receipt.")
        versioninfo: dict[str, object] = report["ui_versioninfo"]
        has_object: bool = "object_artifact" in entry
        # Earlier map-only receipts may omit the static module inventory.
        if has_object or "static_imports" in versioninfo:
            stage.require(_equal(versioninfo.get("static_imports"), {
                "direct": observed["direct_import_modules"], "delay": [],
            }), "Guarded UI static imports differ from the pinned receipt.")
        declarations: dict[str, str | int] = pe_image_declarations(
            data, Path(image), subsystem="gui", imports=True,
        )
        stage.require(_equal(versioninfo.get("pe_declarations"), declarations),
                      "Guarded UI PE declarations differ from the pinned receipt.")
        resources: tuple[bytes, bytes] = ui_resource_payloads(data)
        stage.require(resources == ui_resource_payloads(matching_ui),
                      "Guarded UI embedded resources differ from the checked authoring handoff.")
        # Matching PE resources do not establish what the replacement receipt claims.
        version: VersionInfo
        manifest: UiExecutionManifest
        version, manifest = decode_ui_resource_payloads(*resources)
        stage.require(
            _equal(versioninfo.get("fixed"), list(version["fixed"]))
            and _equal(versioninfo.get("strings"), version["strings"])
            and _equal(versioninfo.get("translation"), list(version["translation"]))
            and _equal(versioninfo.get("execution_manifest"), manifest),
            "Guarded UI resource facts differ from the pinned receipt.",
        )
        return data, guarded_build


def inspect_pri_dump(dump: bytes, artwork: dict[str, bytes]) -> dict[str, dict[str, str]]:
    """Return each observed MakePRI candidate only after checking the exact artwork profile."""
    return _inspect_pri_dump(dump, artwork, GROUPS)


def inspect_pri_omission(dump: bytes, artwork: dict[str, bytes]) -> dict[str, dict[str, str]]:
    """Check only the fixed laboratory neighbor with one original candidate absent."""
    expected: dict[str, bytes] = artwork.copy()
    stage.require(OMITTED_ARTWORK in expected, "The complete artwork roster lacks the omission control.")
    del expected[OMITTED_ARTWORK]
    groups: dict[str, int] = {**GROUPS, "Square44x44Logo.png": 44}
    return _inspect_pri_dump(dump, expected, groups)


def _inspect_pri_dump(dump: bytes, artwork: dict[str, bytes],
                      groups: dict[str, int]) -> dict[str, dict[str, str]]:
    """Check the complete observed map against one code-owned profile and its exact paths."""
    root: ET.Element = parse_xml(dump, "ArtworkLab PRI dump")
    maps: list[ET.Element] = root.findall("ResourceMap")
    stage.require(root.tag == "PriInfo" and len(maps) == 1 and maps == list(root.iter("ResourceMap")),
                  "ArtworkLab PRI map inventory differs.")
    mapping: ET.Element = maps[0]
    stage.require(mapping.get("name") == IDENTITY and mapping.get("primary") == "true"
                  and mapping.get("uniqueName") == f"ms-appx://{IDENTITY}/",
                  "ArtworkLab PRI map identity differs.")
    files: list[ET.Element] = mapping.findall("ResourceMapSubtree[@name='Files']")
    stage.require(len(files) == 1, "ArtworkLab PRI Files subtree differs.")
    assets: list[ET.Element] = files[0].findall("ResourceMapSubtree[@name='Assets']")
    stage.require(len(assets) == 1, "ArtworkLab PRI Assets subtree differs.")
    resources: list[ET.Element] = assets[0].findall("NamedResource")
    stage.require(resources == list(root.iter("NamedResource")) and len(resources) == len(groups)
                  and {resource.get("name") for resource in resources} == groups.keys(),
                  "ArtworkLab PRI named resource inventory differs.")
    qualifiers: dict[str, dict[str, str]] = {}
    resource: ET.Element
    for resource in resources:
        name: str = resource.attrib["name"]
        stage.require(resource.get("uri") == f"ms-resource://{IDENTITY}/Files/Assets/{name}",
                      "ArtworkLab PRI named resource URI differs.")
        candidates: list[ET.Element] = resource.findall("Candidate")
        stage.require(len(candidates) == groups[name], "ArtworkLab PRI candidate inventory differs.")
        candidate: ET.Element
        for candidate in candidates:
            values: list[ET.Element] = candidate.findall("Value")
            sets: list[ET.Element] = candidate.findall("QualifierSet")
            stage.require(candidate.get("type") == "Path" and len(values) == 1 and len(sets) <= 1
                          and len(candidate) == len(values) + len(sets)
                          and not values[0].attrib and len(values[0]) == 0,
                          "ArtworkLab PRI candidate shape differs.")
            path: str = (values[0].text or "").replace("\\", "/")
            stage.require(path in artwork and path not in qualifiers, "ArtworkLab PRI candidate path differs.")
            base: str
            suffix: str
            base, _, suffix = path.removeprefix("Assets/").removesuffix(".png").partition(".")
            stage.require(name == base + ".png", "ArtworkLab PRI candidate resource differs.")

            # Qualifiers follow the checked filenames, independent of both observations.
            expected: dict[str, str] = {}
            if suffix:
                part: str
                for part in suffix.split("_"):
                    key: str
                    value: str
                    key, _, value = part.partition("-")
                    expected["alternateform" if key == "altform" else key] = value
            observed: dict[str, str] = {}
            qualifier: ET.Element
            for qualifier in sets[0] if sets else ():
                key = qualifier.get("name", "").lower()
                stage.require(qualifier.tag == "Qualifier" and len(qualifier) == 0
                              and key in expected and key not in observed,
                              "ArtworkLab PRI candidate qualifiers differ.")
                observed[key] = qualifier.get("value", "").lower()
            stage.require(observed == expected, "ArtworkLab PRI candidate qualifiers differ.")
            qualifiers[path] = observed
    stage.require(qualifiers.keys() == artwork.keys()
                  and len(list(root.iter("Candidate"))) == len(qualifiers),
                  "ArtworkLab PRI candidate inventory differs.")
    return qualifiers


def read_pri_pair(anchor: Path, descriptor: int, *, pri_pin: str, dump_pin: str) -> tuple[bytes, bytes]:
    """Read the pinned PRI and Detailed dump from the held directory and check the PRI format marker."""
    try:
        pri: bytes = verify.read_bound_msix_leaf(
            anchor / "complete.pri", pri_pin, staging_descriptor=descriptor, maximum=64 * 1024,
        )
        dump: bytes = verify.read_bound_msix_leaf(
            anchor / "complete.xml", dump_pin, staging_descriptor=descriptor, maximum=64 * 1024,
        )
    except verify.ENV.Incomplete as error:
        raise ValueError("ArtworkLab PRI or detailed dump differs from the pinned readback.") from error
    stage.require(pri.startswith(PRI_SIGNATURE), "ArtworkLab PRI signature differs.")
    return pri, dump


def pri_snapshot(path: Path, pin: str, artwork: dict[str, bytes]) -> bytes:
    """Reconcile the independently pinned native readback with the selected art."""
    descriptor: int
    anchor: Path
    with stage.held_directory(path) as (descriptor, anchor):
        raw: bytes = verify.read_bound_msix_leaf(
            anchor / "readback.json", pin, staging_descriptor=descriptor, maximum=32 * 1024,
        )
        report: dict[str, Any] = verify.decode_msix_authoring(raw)
        rows: object = report.get("rows")
        pri_pin: object = report.get("pri_sha256")
        dump_pin: object = report.get("dump_sha256")
        stage.require(
            report.get("status") == "passed" and report.get("map") == IDENTITY
            and report.get("candidate_count") == len(artwork) == sum(GROUPS.values())
            and report.get("groups") == GROUPS and type(rows) is dict and rows.keys() == artwork.keys()
            and all(type(rows[name]) is dict and rows[name].get("bytes") == len(data)
                    and rows[name].get("sha256") == stage.digest(data) for name, data in artwork.items()),
            "Native PRI readback differs from the exact ArtworkLab cohort.",
        )
        if (not isinstance(pri_pin, str) or not is_sha256(pri_pin)
                or not isinstance(dump_pin, str) or not is_sha256(dump_pin)):
            raise ValueError("ArtworkLab PRI readback leaf digests differ.")
        pri: bytes
        dump: bytes
        pri, dump = read_pri_pair(anchor, descriptor, pri_pin=pri_pin, dump_pin=dump_pin)
        observed: dict[str, dict[str, str]] = inspect_pri_dump(dump, artwork)
        receipt_rows: dict[str, dict[str, object]] = cast(dict[str, dict[str, object]], rows)
        stage.require(all(receipt_rows[path].get("qualifiers") == qualifiers
                          for path, qualifiers in observed.items()),
                      "ArtworkLab PRI candidate qualifiers differ.")
        return pri


def _manifest_properties(properties: bytes) -> bytes:
    """Project checked Properties under the package's own Trusted Launch prefix."""
    stage.require(properties.startswith(XML_DECLARATION), "ArtworkLab Properties XML declaration differs.")
    start: bytes
    separator: bytes
    children: bytes
    start, separator, children = properties[len(XML_DECLARATION):].partition(b"\n")
    stage.require(
        start.startswith(b"<Properties ") and start.endswith(TRUSTED_LAUNCH_NS + b">")
        and properties.endswith(b"</Properties>\n"),
        "ArtworkLab Properties uses a different namespace serialization.",
    )
    # The fixed package root already declares this prefix for IgnorableNamespaces.
    start = start.removesuffix(TRUSTED_LAUNCH_NS + b">") + b">"
    return start + separator + children


def lab_manifest(properties: bytes) -> bytes:
    """Insert the checked Properties fragment under the fixed lab identity."""
    return MANIFEST_TOP + _manifest_properties(properties) + MANIFEST_BOTTOM


def _replace_once(document: bytes, marker: bytes, replacement: bytes) -> bytes:
    """Replace one unique fixed authoring marker or refuse a template change."""
    stage.require(document.count(marker) == 1, "Combined ArtworkLab manifest template differs.")
    return document.replace(marker, replacement)


def combined_manifest(properties: bytes, *, recovery_dependency_target: bool = False) -> bytes:
    """Retain the checked ArtworkLab identity with both exact disabled extensions."""
    roles: bytes = stage.read_bound(stage.HERE / "AppxManifest.xml", 64 * 1024, ROLE_MANIFEST_SHA256)
    start: bytes = b"      <Extensions>\n"
    end: bytes = b"      </Extensions>\n"
    stage.require(roles.count(start) == roles.count(end) == 1, "The disabled service extension block differs.")
    extensions: bytes = start + roles.split(start, 1)[1].split(end, 1)[0] + end
    namespaces: bytes = b' xmlns:desktop6="http://schemas.microsoft.com/appx/manifest/desktop/windows10/6"'
    ignorable: bytes = b"uap uap10 rescap trustedlaunch desktop6"
    properties_body: bytes = _manifest_properties(properties)
    if recovery_dependency_target:
        namespaces += b' xmlns:uap15="http://schemas.microsoft.com/appx/manifest/uap/windows10/15"'
        ignorable += b" uap15"
        properties_body = _replace_once(
            properties_body, b"</Properties>\n",
            b"  <uap15:DependencyTarget>true</uap15:DependencyTarget>\n</Properties>\n",
        )
    top: bytes = _replace_once(
        MANIFEST_TOP, b' IgnorableNamespaces="uap uap10 rescap trustedlaunch"',
        namespaces + b' IgnorableNamespaces="' + ignorable + b'"',
    )
    top = _replace_once(top, b'Version="1.0.0.0"', b'Version="1.0.1.0"')
    bottom: bytes = _replace_once(
        MANIFEST_BOTTOM, b'Id="Inert" Executable="Inert.exe"', b'Id="Observe" Executable="nevrotick-ui.exe"',
    )
    bottom = _replace_once(bottom, b"    </Application>\n", extensions + b"    </Application>\n")
    bottom = _replace_once(bottom, b'<rescap:Capability Name="runFullTrust" />',
                           b'<rescap:Capability Name="runFullTrust" /><rescap:Capability Name="packagedServices" />')
    return top + properties_body + bottom


def main() -> int:
    parser: _Parser = _Parser(prog=Path(__file__).name, description=__doc__)
    parser.add_argument("--handoff", type=Path, required=True)
    parser.add_argument("--handoff-receipt-sha256", required=True)
    parser.add_argument("--pri-dir", type=Path, required=True)
    parser.add_argument("--pri-receipt-sha256", required=True)
    image_choice: argparse._MutuallyExclusiveGroup = parser.add_mutually_exclusive_group(required=True)
    image_choice.add_argument("--inert", type=Path)
    image_choice.add_argument("--role-link-receipt", type=Path, help="stage the checked Slint UI and disabled service pair")
    digest_choice: argparse._MutuallyExclusiveGroup = parser.add_mutually_exclusive_group(required=True)
    digest_choice.add_argument("--inert-sha256")
    digest_choice.add_argument("--role-link-receipt-sha256")
    parser.add_argument("--guarded-ui-export", type=Path, help="separately retained guarded UI link export")
    parser.add_argument("--guarded-ui-receipt-sha256")
    parser.add_argument("--guarded-ui-link-map", type=Path)
    parser.add_argument("--recovery-dependency-target", action="store_true",
                        help="add the main-package dependency opt-in to the guarded combined fixture")
    parser.add_argument("--sdk-source", type=Path,
                        help="stage the six pinned MakeAppx inputs with the guarded payload")
    parser.add_argument("--output", type=Path, required=True)
    args: argparse.Namespace = parser.parse_args()
    handoff: Path = args.handoff.absolute()
    pri_dir: Path = args.pri_dir.absolute()
    inert: Path | None = args.inert
    role_receipt: Path | None = args.role_link_receipt
    role_pin: str | None = args.role_link_receipt_sha256
    output: Path = args.output.absolute()
    combined: bool = role_receipt is not None
    guarded_export: Path | None = args.guarded_ui_export
    guarded_pin: str | None = args.guarded_ui_receipt_sha256
    guarded_map: Path | None = args.guarded_ui_link_map
    if combined != (role_pin is not None):
        parser.reject("the selected image input and its digest must name the same ArtworkLab profile")
    if any(value is not None for value in (guarded_export, guarded_pin, guarded_map)) and (
        not combined or guarded_export is None or guarded_pin is None or guarded_map is None
    ):
        parser.reject("the guarded UI selection requires combined roles, its export, receipt digest and link map")
    recovery_dependency_target: bool = args.recovery_dependency_target
    if recovery_dependency_target and guarded_export is None:
        parser.reject("the recovery dependency target requires guarded UI and service roles")
    sdk_source: Path | None = args.sdk_source
    if sdk_source is not None and guarded_export is None:
        parser.reject("SDK handoff requires guarded UI and service roles")
    try:
        stage._outside_source(handoff, output)
        stage._outside_source(pri_dir, output)
        if sdk_source is not None:
            sdk_source = sdk_source.absolute()
            stage._outside_source(sdk_source, output)
        if role_receipt is not None:
            role_receipt = role_receipt.absolute()
            stage._outside_source(role_receipt.parent, output)
        if inert is not None:
            inert = inert.absolute()
            stage._outside_source(inert, output)
            stage.require(args.inert_sha256 == INERT_SHA256, "ArtworkLab requires the reviewed inert image.")
        selected: dict[str, bytes]
        properties: bytes
        generation: str
        build: UiBuildInputs | None
        selected, properties, generation, build = handoff_snapshot(
            handoff, args.handoff_receipt_sha256, include_ui=combined,
            include_build_inputs=guarded_export is not None,
        )
        ui: bytes | None = selected.pop(UI_IMAGE, None)
        pri: bytes = pri_snapshot(pri_dir, args.pri_receipt_sha256, selected)
        images: dict[str, bytes]
        manifest: bytes
        if role_receipt is not None and role_pin is not None and ui is not None:
            if guarded_export is not None and guarded_pin is not None and guarded_map is not None:
                if build is None:
                    raise ValueError("The guarded UI selection lacks the selected build inputs.")
                guarded_export = guarded_export.absolute()
                guarded_map = guarded_map.absolute()
                stage._outside_source(guarded_export, output)
                stage._outside_source(guarded_map, output)
                guarded_build: UiBuildInputs
                ui, guarded_build = guarded_ui_snapshot(
                    guarded_export, guarded_pin, guarded_map, generation=generation,
                    matching_ui=ui, matching_build=build,
                )
                images = stage.role_images(
                    role_receipt, role_pin, require_baseline_entry=True,
                    matching_sources=guarded_build.service_matching_sources(),
                )
            else:
                images = stage.role_images(role_receipt, role_pin)
            images[UI_IMAGE] = ui
            manifest = combined_manifest(properties, recovery_dependency_target=recovery_dependency_target)
        elif inert is not None:
            images = {"Inert.exe": stage.read_bound(inert, 64 * 1024, INERT_SHA256)}
            manifest = lab_manifest(properties)
        else:
            raise ValueError("The combined ArtworkLab selections are incomplete.")
        payload: dict[str, bytes] = {
            **selected, **images, "AppxManifest.xml": manifest, "resources.pri": pri,
        }
        files: dict[str, str | dict[str, str]] = stage.stage_payload(output, payload, sdk_source)
    except stage.PublicationUncertainError as error:
        messages: tuple[str, ...] = (
            "ArtworkLab payload rename completed. Publication durability, path or cleanup is unconfirmed.",
            *getattr(error, "__notes__", ()),
        )
        _write_line(sys.stderr, "\n".join(messages))
        return 3
    except (OSError, ValueError, KeyError, TypeError, RuntimeError) as error:
        messages: tuple[str, ...] = (f"ArtworkLab staging refused: {error}", *getattr(error, "__notes__", ()))
        _write_line(sys.stderr, "\n".join(messages))
        return 1
    report: dict[str, object] = {
        "status": "unsigned-combined-artwork-lab-inputs-staged" if combined else "unsigned-artwork-lab-inputs-staged",
        "assembly_ready": False,
        "lab_identity": IDENTITY, "handoff_receipt_sha256": args.handoff_receipt_sha256,
        "generation_receipt_sha256": generation, "pri_readback_sha256": args.pri_receipt_sha256,
        "properties_sha256": stage.digest(properties),
        "payload": files if sdk_source is None else files["payload"],
    }
    if combined:
        report["role_link_receipt_sha256"] = role_pin
    if guarded_pin is not None:
        report["guarded_ui_receipt_sha256"] = guarded_pin
    if recovery_dependency_target:
        report["recovery_dependency_target"] = True
    if sdk_source is not None:
        report["sdk"] = files["sdk"]
        report["input_set_sha256"] = files["input_set_sha256"]
    return stage.deliver_staging_report(report)


if __name__ == "__main__":
    raise SystemExit(main())
