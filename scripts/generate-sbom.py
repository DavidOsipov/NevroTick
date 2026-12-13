#!/usr/bin/env python3
"""Generate a frozen, offline Rust dependency inventory in external storage.

This creates crate-level CycloneDX files and an input receipt. It does not scan
native/package payloads, authorize publication or claim a complete product SBOM.
"""

from __future__ import annotations

import argparse
from collections import Counter
import ctypes
import hashlib
import importlib.util
from importlib.machinery import ModuleSpec
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from types import ModuleType
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("sbom_environment", ROOT / "scripts/check-environment.py")
ENV = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ENV)
VENDOR_SPEC: ModuleSpec | None = importlib.util.spec_from_file_location(
    "sbom_product_admission", ROOT / "scripts/verify.py")
if VENDOR_SPEC is None:
    raise RuntimeError("Cannot load the reviewed product vendor admission owner.")
VENDOR: ModuleType = importlib.util.module_from_spec(VENDOR_SPEC)
VENDOR_SPEC.loader.exec_module(VENDOR)
POLICY = {"schema_version": 1, "generator": "cargo-cyclonedx", "format": "json",
          "spec_version": "1.5", "describe": "crate", "target": "x86_64-pc-windows-msvc",
          "all_transitive_dependencies": True, "include_build_dependencies": True,
          "strict_license_parsing": True, "offline": True, "maximum_snapshot_bytes": 268435456}
MAX_REPORT_BYTES = 16 * 1024 * 1024
MAX_TOTAL_REPORT_BYTES = 64 * 1024 * 1024
MAX_REPORTS = 128
MAX_REPORT_DEPTH = 64
MAX_REPORT_NODES = 262_144
MAX_REPORT_NUMBER_LENGTH = 128
MAX_TREE_BYTES = 1024 * 1024
MAX_TREE_ROWS = 16_384
MAX_TREE_DEPTH = 64
PINNED_GENERATOR_VERSION = "0.5.9"
REGISTRY_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
# The Rust Style Guide recognizes slash as the conventional Cargo spelling of
# OR (https://doc.rust-lang.org/style-guide/cargo.html). These exact source
# declarations remain raw named licenses in CycloneDX, not SPDX expressions.
LEGACY_LICENSES: dict[str, tuple[str, str, str, str]] = {
    "registry+https://github.com/rust-lang/crates.io-index#cexpr@0.6.0":
        ("cexpr", "0.6.0", "Apache-2.0/MIT", "Apache-2.0 OR MIT"),
    "registry+https://github.com/rust-lang/crates.io-index#filetime@0.2.29":
        ("filetime", "0.2.29", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
    "registry+https://github.com/rust-lang/crates.io-index#minimal-lexical@0.2.1":
        ("minimal-lexical", "0.2.1", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
    "registry+https://github.com/rust-lang/crates.io-index#quick-error@2.0.1":
        ("quick-error", "2.0.1", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
    "registry+https://github.com/rust-lang/crates.io-index#rustc-hash@1.1.0":
        ("rustc-hash", "1.1.0", "Apache-2.0/MIT", "Apache-2.0 OR MIT"),
    "registry+https://github.com/rust-lang/crates.io-index#scoped-tls-hkt@0.1.5":
        ("scoped-tls-hkt", "0.1.5", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
    "registry+https://github.com/rust-lang/crates.io-index#unicode-vo@0.1.0":
        ("unicode-vo", "0.1.0", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
    "registry+https://github.com/rust-lang/crates.io-index#version_check@0.9.5":
        ("version_check", "0.9.5", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
}
# The simultaneously reached second rustc-hash version has a normal SPDX
# expression. Keep its output distinct from the older warned named license.
COMPANION_LICENSES: dict[str, tuple[str, str, str]] = {
    "registry+https://github.com/rust-lang/crates.io-index#rustc-hash@2.1.3":
        ("rustc-hash", "2.1.3", "Apache-2.0 OR MIT"),
}
WARNING_LINE = re.compile(r"(?i)^(?:warning(?:\[|:)|\[[^\]\n]*\bWARN\b|WARN\b)")
LEGACY_WARNING_LINE = re.compile(
    r"\[[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(?:\.[0-9]{1,9})?Z "
    r"WARN  cargo_cyclonedx::generator\] Package ([A-Za-z0-9_-]+) has an invalid license "
    r"expression \(([^()\n]+)\), using as named license: Invalid SPDX expression: "
    r"invalid character\(s\)")


def admit_legacy_license_warnings(output: str, packages: dict[str, dict[str, Any]],
                                  reached: set[str]) -> dict[str, dict[str, str]]:
    """Bind only pinned producer warnings to reviewed reachable registry metadata."""
    if any(type(packages.get(package_id)) is not dict for package_id in reached):
        raise ENV.Incomplete("SBOM reached package lacks Cargo metadata.")
    expected: set[str] = set(LEGACY_LICENSES) & reached
    for package_id in expected:
        package: dict[str, Any] | None = packages.get(package_id)
        name: str
        version: str
        raw: str
        name, version, raw, _conventional = LEGACY_LICENSES[package_id]
        if (type(package) is not dict or package.get("id") != package_id
                or package.get("source") != REGISTRY_SOURCE
                or (package.get("name"), package.get("version"), package.get("license"))
                != (name, version, raw)):
            raise ENV.Incomplete("Reviewed legacy license differs from Cargo metadata.")
    for package_id in set(COMPANION_LICENSES) & reached:
        package = packages.get(package_id)
        name, version, raw = COMPANION_LICENSES[package_id]
        if (type(package) is not dict or package.get("id") != package_id
                or package.get("source") != REGISTRY_SOURCE
                or (package.get("name"), package.get("version"), package.get("license"))
                != (name, version, raw)):
            raise ENV.Incomplete("Reviewed companion license differs from Cargo metadata.")
    observed: dict[str, dict[str, str]] = {}
    for line in output.splitlines():
        if WARNING_LINE.match(line) is None:
            continue
        match: re.Match[str] | None = LEGACY_WARNING_LINE.fullmatch(line)
        if match is None:
            raise ENV.Incomplete("SBOM producer emitted an unadmitted warning.")
        name: str
        raw: str
        name, raw = match.groups()
        matches: list[str] = [package_id for package_id in reached
                              if packages[package_id].get("name") == name
                              and packages[package_id].get("license") == raw]
        if len(matches) != 1 or matches[0] not in expected or matches[0] in observed:
            raise ENV.Incomplete("SBOM legacy license warning has an ambiguous or unreviewed package.")
        package_id: str = matches[0]
        _, version, _, conventional = LEGACY_LICENSES[package_id]
        observed[package_id] = {"package_id": package_id, "name": name, "version": version,
                                "raw_cargo_license": raw, "conventional_or_reading": conventional,
                                "cyclonedx_representation": "named license; not an SPDX expression",
                                "producer_warning": line}
    if set(observed) != expected:
        raise ENV.Incomplete("SBOM producer omitted a reviewed legacy license warning.")
    return observed


def validate_report_legacy_licenses(bom: dict[str, Any], reached: set[str],
                                    warnings: dict[str, dict[str, str]]) -> set[str]:
    """Require exact named bytes for every warned package reached by this report."""
    product: dict[str, Any] = bom["metadata"]["component"]
    top: object = bom.get("components", [])
    if type(top) is not list:
        raise ENV.Incomplete("SBOM component inventory must be a list.")
    pending: list[tuple[object, int]] = [(product, 0), *((component, 0) for component in top)]
    seen: set[str] = set()
    seen_companions: set[str] = set()
    visited: int = 0
    while pending:
        component: object
        depth: int
        component, depth = pending.pop()
        visited += 1
        if type(component) is not dict or visited > MAX_REPORT_NODES or depth > MAX_REPORT_DEPTH:
            raise ENV.Incomplete("SBOM nested license scan exceeds its component bound.")
        children: object = component.get("components", [])
        if type(children) is not list or len(children) > MAX_REPORT_NODES - visited - len(pending):
            raise ENV.Incomplete("SBOM nested license scan exceeds its component bound.")
        pending.extend((child, depth + 1) for child in children)
        package_id: object = component.get("bom-ref")
        licenses: object = component.get("licenses", [])
        if type(licenses) is not list or any(type(entry) is not dict for entry in licenses):
            raise ENV.Incomplete("SBOM component has an invalid license list.")
        if type(package_id) is str and package_id in warnings:
            raw: str = warnings[package_id]["raw_cargo_license"]
            if package_id not in reached or licenses != [{"license": {"name": raw}}]:
                raise ENV.Incomplete("SBOM named legacy license differs from reviewed source.")
            if package_id in seen:
                raise ENV.Incomplete("SBOM repeats a reviewed legacy license component.")
            seen.add(package_id)
        elif type(package_id) is str and package_id in COMPANION_LICENSES:
            name: str
            version: str
            raw: str
            name, version, raw = COMPANION_LICENSES[package_id]
            if (package_id not in reached or component.get("name") != name
                    or component.get("version") != version or licenses != [{"expression": raw}]
                    or package_id in seen_companions):
                raise ENV.Incomplete("SBOM companion SPDX license differs from Cargo metadata.")
            seen_companions.add(package_id)
        else:
            for entry in licenses:
                named: object = entry.get("license")
                if type(named) is dict and type(named.get("name")) is str and "/" in named["name"]:
                    raise ENV.Incomplete("SBOM contains an unreviewed slash-form named license.")
    if seen != (set(warnings) & reached):
        raise ENV.Incomplete("SBOM omitted a reached reviewed legacy license component.")
    if seen_companions != (set(COMPANION_LICENSES) & reached):
        raise ENV.Incomplete("SBOM omitted a reached companion SPDX license component.")
    return seen


def require_warned_licenses_reported(warnings: dict[str, dict[str, str]], seen: set[str]) -> None:
    if seen != set(warnings):
        raise ENV.Incomplete("SBOM warning has no matching emitted report component.")


def read_report(path: Path, remaining: int) -> bytes:
    if path.is_symlink() or not path.is_file() or remaining <= 0:
        raise ENV.Incomplete("SBOM report must be a regular file within its byte budget.")
    limit = min(MAX_REPORT_BYTES, remaining)
    with path.open("rb") as source:
        data = source.read(limit + 1)
    if len(data) > limit:
        raise ENV.Incomplete("SBOM report exceeds its byte budget.")
    return data


def bound_report_structure(text: str) -> None:
    """Bound depth and token starts before allocating decoded JSON containers."""
    depth: int = 0
    nodes: int = 0
    quoted: bool = False
    escaped: bool = False
    scalar: bool = False
    for character in text:
        if quoted:
            if escaped:
                escaped = False
            elif character == "\\":
                escaped = True
            elif character == '"':
                quoted = False
            continue
        if character == '"':
            quoted = True
            nodes += 1
        elif character in "[{":
            depth += 1
            nodes += 1
        elif character in "]}":
            depth -= 1
        elif character not in " \t\r\n,:":
            if not scalar:
                nodes += 1
            scalar = True
            if nodes > MAX_REPORT_NODES:
                raise ENV.Incomplete("SBOM report exceeds its JSON node bound.")
            continue
        scalar = False
        if not 0 <= depth <= MAX_REPORT_DEPTH:
            raise ENV.Incomplete("SBOM report exceeds its JSON nesting bound or is unbalanced.")
        if nodes > MAX_REPORT_NODES:
            raise ENV.Incomplete("SBOM report exceeds its JSON node bound.")
    if depth or quoted:
        raise ENV.Incomplete("SBOM report is not a complete JSON document.")


def decode_report(data: bytes) -> dict[str, Any]:
    """Admit one bounded UTF-8 JSON object and its consumed CycloneDX fields."""
    if not 0 < len(data) <= MAX_REPORT_BYTES:
        raise ENV.Incomplete("SBOM report is empty or exceeds its byte budget.")

    def unique_fields(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
        result: dict[str, Any] = {}
        for key, value in pairs:
            if key in result:
                raise ENV.Incomplete("SBOM report contains a duplicate JSON field.")
            result[key] = value
        return result

    def reject_nonfinite(_token: str) -> None:
        raise ENV.Incomplete("SBOM report contains a nonfinite JSON number.")

    def number(token: str, *, floating: bool) -> int | float:
        if len(token) > MAX_REPORT_NUMBER_LENGTH:
            raise ENV.Incomplete("SBOM report exceeds its JSON number length bound.")
        if not floating:
            return int(token)
        converted: float = float(token)
        if not math.isfinite(converted):
            reject_nonfinite(token)
        return converted

    try:
        text: str = data.decode("utf-8")
        bound_report_structure(text)
        decoded: Any = json.loads(text, object_pairs_hook=unique_fields,
                                  parse_constant=reject_nonfinite,
                                  parse_int=lambda token: number(token, floating=False),
                                  parse_float=lambda token: number(token, floating=True))
    except (ValueError, RecursionError) as error:
        raise ENV.Incomplete("SBOM report is not one complete strict UTF-8 JSON document.") from error
    validate_bom(decoded)
    return decoded


def validate_bom(bom: object) -> None:
    """Check the consumed structure/closure; this is not full schema validation."""
    if (type(bom) is not dict or bom.get("bomFormat") != "CycloneDX" or bom.get("specVersion") != "1.5"
            or type(bom.get("version")) is not int or bom["version"] < 1):
        raise ENV.Incomplete("Expected a versioned CycloneDX 1.5 JSON document.")
    metadata: object = bom.get("metadata")
    if type(metadata) is not dict or type(metadata.get("component")) is not dict:
        raise ENV.Incomplete("SBOM lacks an identified root crate.")
    product: dict[str, Any] = metadata["component"]
    components: object = bom.get("components", [])
    if type(components) is not list:
        raise ENV.Incomplete("SBOM components must be an array.")

    def nonempty_string(value: object) -> bool:
        return type(value) is str and bool(value)

    references: set[str] = set()
    for component in [product, *components]:
        if type(component) is not dict or not all(nonempty_string(component.get(field))
                                                  for field in ("bom-ref", "name", "version")):
            raise ENV.Incomplete("SBOM component identity must contain nonempty strings.")
        reference: str = component["bom-ref"]
        if reference in references:
            raise ENV.Incomplete("SBOM component reference is duplicated.")
        references.add(reference)
        children: object = component.get("components", [])
        if type(children) is not list or any(type(child) is not dict for child in children):
            raise ENV.Incomplete("SBOM nested components must be an array of objects.")
        for child in children:
            if "bom-ref" in child:
                child_ref: object = child["bom-ref"]
                if not nonempty_string(child_ref) or child_ref in references:
                    raise ENV.Incomplete("SBOM nested component reference is invalid or duplicated.")
                references.add(child["bom-ref"])
    dependencies: object = bom.get("dependencies")
    if type(dependencies) is not list or not dependencies:
        raise ENV.Incomplete("SBOM dependency graph is empty.")
    for edge in dependencies:
        if (type(edge) is not dict or not nonempty_string(edge.get("ref"))
                or type(edge.get("dependsOn", [])) is not list
                or any(not nonempty_string(ref) for ref in edge.get("dependsOn", []))):
            raise ENV.Incomplete("SBOM dependency entry has an invalid reference or edge list.")
        if edge["ref"] not in references or any(ref not in references for ref in edge.get("dependsOn", [])):
            raise ENV.Incomplete("SBOM dependency graph contains a dangling reference.")
    if product["bom-ref"] not in {edge["ref"] for edge in dependencies}:
        raise ENV.Incomplete("SBOM dependency graph omits its root crate.")


def cargo_package_graph(graph: dict[str, Any]) -> tuple[dict[str, tuple[str, str]], dict[str, Counter[str]]]:
    """Read the target-filtered Cargo resolve used by the pinned --all producer.

    cargo-cyclonedx 0.5.9 walks each workspace root across node.deps whose
    dep_kinds include normal or build, and emits one row per reached package.
    Package IDs stay opaque; each selected NodeDep contributes one edge occurrence.
    """
    if type(graph) is not dict:
        raise ENV.Incomplete("Cargo graph must be a metadata object.")
    package_rows: object = graph.get("packages")
    resolve: object = graph.get("resolve")
    if (type(package_rows) is not list or type(resolve) is not dict
            or type(resolve.get("nodes")) is not list):
        raise ENV.Incomplete("Cargo graph lacks packages or resolved nodes.")
    packages: dict[str, tuple[str, str]] = {}
    for package in package_rows:
        if type(package) is not dict:
            raise ENV.Incomplete("Cargo graph has an invalid package identity.")
        package_id: object = package.get("id")
        name: object = package.get("name")
        version: object = package.get("version")
        if (type(package_id) is not str or not package_id or package_id in packages
                or type(name) is not str or not name or type(version) is not str or not version):
            raise ENV.Incomplete("Cargo graph has a missing or duplicate package identity.")
        packages[package_id] = (name, version)
    nodes: dict[str, Counter[str]] = {}
    for node in resolve["nodes"]:
        if type(node) is not dict or type(node.get("deps")) is not list:
            raise ENV.Incomplete("Cargo graph has an invalid resolved node.")
        node_id: object = node.get("id")
        if type(node_id) is not str or node_id not in packages or node_id in nodes:
            raise ENV.Incomplete("Cargo graph has a missing or duplicate resolved node identity.")
        edges: Counter[str] = Counter()
        for dependency in node["deps"]:
            if type(dependency) is not dict or type(dependency.get("dep_kinds")) is not list:
                raise ENV.Incomplete("Cargo graph has an invalid dependency kind list.")
            target_id: object = dependency.get("pkg")
            kinds: list[Any] = dependency["dep_kinds"]
            if type(target_id) is not str or target_id not in packages or not kinds:
                raise ENV.Incomplete("Cargo graph has an invalid dependency package ID.")
            for kind in kinds:
                if (type(kind) is not dict or kind.get("kind") not in (None, "build", "dev")
                        or "kind" not in kind):
                    raise ENV.Incomplete("Cargo graph has an invalid dependency kind.")
            if any(kind["kind"] in (None, "build") for kind in kinds):
                edges[target_id] += 1
        nodes[node_id] = edges
    return packages, nodes


def reachable_member_graph(packages: dict[str, tuple[str, str]], nodes: dict[str, Counter[str]],
                           member: str) -> tuple[dict[str, tuple[str, str]], dict[str, Counter[str]]]:
    """Follow normal/build edges from one root; dev-only packages stay absent."""
    pending: list[str] = [member]
    reached: set[str] = set()
    while pending:
        current: str = pending.pop()
        if current in reached:
            continue
        if current not in packages or current not in nodes:
            raise ENV.Incomplete("Cargo graph omits a reachable package or resolved node.")
        reached.add(current)
        pending.extend(set(nodes[current]) - reached)
    return ({package_id: packages[package_id] for package_id in reached},
            {package_id: nodes[package_id] for package_id in reached})


def validate_report_graph(bom: dict[str, Any], packages: dict[str, tuple[str, str]],
                          edges: dict[str, Counter[str]]) -> None:
    """Compare the pinned producer's package components and direct rows exactly.

    This is producer-shape admission, not full CycloneDX schema validation.
    CycloneDX 1.5 marks dependsOn as uniqueItems, while this pinned producer
    can retain repeated IDs from distinct Cargo NodeDeps. The schema question
    remains separate from exact producer-output admission.
    """
    product: dict[str, Any] = bom["metadata"]["component"]
    components: list[dict[str, Any]] = [product, *bom.get("components", [])]
    component_refs: set[str] = {component["bom-ref"] for component in components}
    if len(components) != len(packages) or component_refs != set(packages):
        raise ENV.Incomplete("SBOM package components disagree with the Cargo graph.")
    for component in components:
        component_id: str = component["bom-ref"]
        if (component["name"], component["version"]) != packages[component_id]:
            raise ENV.Incomplete("SBOM package identity disagrees with the Cargo graph.")
    observed: dict[str, Counter[str]] = {}
    for row in bom["dependencies"]:
        row_id: str = row["ref"]
        if row_id not in edges or row_id in observed:
            raise ENV.Incomplete("SBOM dependency rows disagree with the Cargo graph.")
        observed[row_id] = Counter(row.get("dependsOn", []))
    if observed != edges:
        raise ENV.Incomplete("SBOM direct dependency edges disagree with the Cargo graph.")


def validate_report_targets(bom: dict[str, Any], package: dict[str, Any]) -> None:
    """Bind the pinned producer's ordered root targets to Cargo metadata.

    cargo-cyclonedx 0.5.9 emits one nested component for each non-test,
    non-example, non-bench, non-build-script binary or library target. This
    checks only that consumed producer shape, not the full CycloneDX schema.
    """
    targets: object = package.get("targets")
    if type(targets) is not list:
        raise ENV.Incomplete("Cargo metadata lacks the workspace member's targets.")
    root: dict[str, Any] = bom["metadata"]["component"]
    expected: list[tuple[str, str, str, str]] = []
    has_binary: bool = False
    for target in targets:
        if type(target) is not dict:
            raise ENV.Incomplete("Cargo metadata has an invalid target.")
        name: object = target.get("name")
        kinds: object = target.get("kind")
        if (type(name) is not str or not name or type(kinds) is not list or not kinds
                or any(type(kind) is not str or not kind for kind in kinds)):
            raise ENV.Incomplete("Cargo metadata has an invalid target identity or kind.")
        has_binary |= "bin" in kinds
        if any(kind in ("bench", "example", "test", "custom-build") for kind in kinds):
            continue
        classification: str
        if "bin" in kinds:
            classification = "application"
        elif "proc-macro" in kinds or any("lib" in kind for kind in kinds):
            classification = "library"
        else:
            raise ENV.Incomplete("Cargo metadata has an unsupported emitted target kind.")
        expected.append((root["bom-ref"] + f" bin-target-{len(expected)}", name,
                         package["version"], classification))
    observed: object = root.get("components")
    if (root.get("type") != ("application" if has_binary else "library")
            or type(observed) is not list
            or [(child.get("bom-ref"), child.get("name"), child.get("version"), child.get("type"))
                for child in observed] != expected
            or any(child.get("components", []) != [] for child in observed)):
        raise ENV.Incomplete("SBOM nested targets disagree with Cargo metadata.")
    if any(component.get("components", []) != [] for component in bom.get("components", [])):
        raise ENV.Incomplete("SBOM dependency package has unexpected nested targets.")


def parse_active_tree(output: str, member: str,
                      packages: dict[str, dict[str, Any]]) -> tuple[set[str], dict[str, set[str]]]:
    """Read one bounded depth-prefixed Cargo tree as selected package/edge IDs.

    A child is attached to the nearest preceding row one level above it.
    Repeated full expansions union their direct edges; `(*)` retains its parent
    edge but requires an earlier full expansion of that package.
    """
    if (type(output) is not str or not output or "\ufffd" in output
            or len(output.encode("utf-8")) > MAX_TREE_BYTES):
        raise ENV.Incomplete("Cargo tree exceeds its text budget or is not strict UTF-8.")
    lines: list[str] = output.splitlines()
    if not lines or len(lines) > MAX_TREE_ROWS:
        raise ENV.Incomplete("Cargo tree exceeds its row budget.")
    identities: dict[tuple[str, str], list[str]] = {}
    for package_id, package in packages.items():
        if (type(package) is not dict or package.get("id") != package_id
                or type(package.get("name")) is not str or type(package.get("version")) is not str):
            raise ENV.Incomplete("Cargo tree lacks a complete metadata identity.")
        key: tuple[str, str] = (package["name"], package["version"])
        identities.setdefault(key, []).append(package_id)
    if member not in packages:
        raise ENV.Incomplete("Cargo tree root is not a workspace member.")

    stack: list[str] = []
    selected: set[str] = set()
    expanded: set[str] = set()
    edges: dict[str, set[str]] = {}
    previous_dedup: bool = False
    for line in lines:
        prefix: str
        separator: str
        remainder: str
        prefix, separator, remainder = line.partition(" v")
        if not separator:
            raise ENV.Incomplete("Cargo tree has an unrecognized package row.")
        version: str
        space: str
        tail: str
        version, space, tail = remainder.partition(" ")
        if re.fullmatch(r"[0-9][A-Za-z0-9.+_-]*", version) is None:
            raise ENV.Incomplete("Cargo tree has an invalid package version.")
        suffix: str = " " + tail if space else ""
        details: list[str] = re.findall(r" \(([^()]*)\)", suffix)
        if "".join(" (" + detail + ")" for detail in details) != suffix:
            raise ENV.Incomplete("Cargo tree has an unrecognized package descriptor.")
        repeated: bool = bool(details and details[-1] == "*")
        descriptors: list[str] = details[:-1] if repeated else details
        if (len(descriptors) != len(set(descriptors)) or "*" in descriptors
                or sum(detail == "proc-macro" for detail in descriptors) > 1
                or sum(detail.startswith("/work/fixture") for detail in descriptors) > 1
                or any(detail != "proc-macro" and not detail.startswith("/work/fixture")
                       for detail in descriptors)):
            raise ENV.Incomplete("Cargo tree has an unreviewed package descriptor.")
        possible: list[tuple[int, str]] = []
        for boundary in range(1, min(3, len(prefix))):
            depth_text: str = prefix[:boundary]
            name: str = prefix[boundary:]
            if (not depth_text.isascii() or not depth_text.isdecimal()
                    or depth_text != str(int(depth_text))
                    or re.fullmatch(r"[A-Za-z0-9_-]+", name) is None):
                continue
            depth: int = int(depth_text)
            if depth > MAX_TREE_DEPTH or depth > len(stack):
                continue
            matches: list[str] = identities.get((name, version), [])
            if len(matches) > 1:
                raise ENV.Incomplete("Cargo tree package name/version maps to multiple Cargo IDs.")
            if not matches:
                continue
            package_id: str = matches[0]
            if ((not stack and (depth != 0 or package_id != member))
                    or (stack and (depth == 0 or package_id == member))):
                continue
            package: dict[str, Any] = packages[package_id]
            targets: object = package.get("targets")
            manifest: object = package.get("manifest_path")
            if (type(targets) is not list or type(manifest) is not str
                    or any(type(target) is not dict or type(target.get("kind")) is not list
                           for target in targets)):
                raise ENV.Incomplete("Cargo tree package metadata lacks its target or manifest.")
            macro: bool = any("proc-macro" in target["kind"] for target in targets)
            if ("proc-macro" in descriptors) != macro:
                continue
            paths: list[str] = [detail for detail in descriptors if detail != "proc-macro"]
            expected_path: str = manifest.removesuffix("/Cargo.toml")
            if (package.get("source") is None and paths != [expected_path]
                    or package.get("source") is not None and paths):
                continue
            possible.append((depth, package_id))
        if len(possible) != 1:
            raise ENV.Incomplete("Cargo tree package row is unknown or ambiguous.")
        selected_row: tuple[int, str] = possible[0]
        depth: int = selected_row[0]
        package_id: str = selected_row[1]
        if previous_dedup and depth > len(stack) - 1:
            raise ENV.Incomplete("Cargo tree expands a deduplicated package row.")
        if repeated and package_id not in expanded:
            raise ENV.Incomplete("Cargo tree deduplicates a package before its full expansion.")
        if depth:
            edges[stack[depth - 1]].add(package_id)
        stack = stack[:depth]
        stack.append(package_id)
        selected.add(package_id)
        edges.setdefault(package_id, set())
        if not repeated:
            expanded.add(package_id)
        previous_dedup = repeated
    if member not in selected or set(edges) != selected:
        raise ENV.Incomplete("Cargo tree omits its selected root or direct rows.")
    return selected, edges


def selected_component_scopes(normal: set[str], normal_edges: dict[str, set[str]],
                              selected: set[str], edges: dict[str, set[str]],
                              packages: dict[str, dict[str, Any]], root: str) -> dict[str, str]:
    """Classify selected packages from the runtime-only tree.

    Cargo omits build and proc-macro branches before package IDs are merged.
    This prevents a shared package's host-only edges from joining its runtime
    occurrence. A package with an ordinary runtime path remains required.
    """
    if (root not in normal or set(normal_edges) != normal or not normal.issubset(selected)
            or set(edges) != selected):
        raise ENV.Incomplete("Normal Cargo tree differs from the selected package graph.")
    for package_id, children in normal_edges.items():
        if not children.issubset(normal) or not children.issubset(edges[package_id]):
            raise ENV.Incomplete("Normal Cargo edge is absent from the selected package graph.")

    def proc_macro(package_id: str) -> bool:
        package: object = packages.get(package_id)
        if type(package) is not dict or type(package.get("targets")) is not list:
            raise ENV.Incomplete("Selected Cargo package lacks target metadata for scope.")
        targets: list[Any] = package["targets"]
        if not targets or any(type(target) is not dict or type(target.get("kind")) is not list
               or not target["kind"] or any(type(kind) is not str for kind in target["kind"])
               for target in targets):
            raise ENV.Incomplete("Selected Cargo package has invalid target metadata for scope.")
        return any("proc-macro" in target["kind"] for target in targets)

    if any(package_id != root and proc_macro(package_id) for package_id in normal):
        raise ENV.Incomplete("Runtime Cargo tree contains a proc-macro dependency.")
    required: set[str] = {root}
    pending: list[str] = [] if proc_macro(root) else [root]
    while pending:
        parent: str = pending.pop()
        for child in normal_edges[parent]:
            if child not in required:
                required.add(child)
                pending.append(child)
    return {package_id: "required" if package_id in required else "excluded"
            for package_id in selected}


def project_active_report(bom: dict[str, Any], selected: set[str],
                          edges: dict[str, set[str]], scopes: dict[str, str]) -> bytes:
    """Derive selected nodes/edges and recompute their selected runtime scope.

    The original producer report must first pass exact metadata-graph and
    nested-target checks. Unknown reference-bearing sections cannot survive.
    """
    if (set(bom) != {"bomFormat", "specVersion", "version", "metadata", "components", "dependencies"}
            or set(bom["metadata"]) != {"timestamp", "tools", "component", "properties"}
            or set(edges) != selected or not selected or set(scopes) != selected
            or any(scope not in ("required", "excluded") for scope in scopes.values())):
        raise ENV.Incomplete("SBOM projection has an unreviewed field or selected graph shape.")
    if (bom["metadata"]["tools"] != [{"vendor": "CycloneDX", "name": POLICY["generator"],
                                        "version": PINNED_GENERATOR_VERSION}]
            or bom["metadata"]["properties"] != [
                {"name": "cdx:rustc:sbom:target:triple", "value": POLICY["target"]}
            ]):
        raise ENV.Incomplete("SBOM projection has an unreviewed producer or target property.")
    product: dict[str, Any] = bom["metadata"]["component"]
    root: str = product["bom-ref"]
    if root not in selected:
        raise ENV.Incomplete("SBOM projection omits its workspace root.")
    allowed_component_fields: set[str] = {
        "type", "bom-ref", "author", "name", "version", "description", "scope",
        "licenses", "purl", "externalReferences", "hashes", "components",
    }
    for component in [product, *bom["components"], *product.get("components", [])]:
        if set(component) - allowed_component_fields:
            raise ENV.Incomplete("SBOM projection has an unreviewed component field.")
    # Recompute scope for the selected target/features. The producer's raw
    # scope can describe a wider resolver graph; omission means "required" in
    # CycloneDX 1.5 and would mislabel selected build-only dependencies.
    selected_components: list[dict[str, Any]] = [
        {**component, "scope": scopes[component["bom-ref"]]}
        for component in bom["components"] if component["bom-ref"] in selected
    ]
    if {component["bom-ref"] for component in [product, *selected_components]} != selected:
        raise ENV.Incomplete("SBOM projection components differ from the selected Cargo tree.")
    selected_rows: list[dict[str, Any]] = []
    for row in bom["dependencies"]:
        if set(row) - {"ref", "dependsOn"}:
            raise ENV.Incomplete("SBOM projection has an unreviewed dependency field.")
        row_id: str = row["ref"]
        if row_id not in selected:
            continue
        expected: set[str] = edges[row_id]
        if not expected.issubset(selected):
            raise ENV.Incomplete("Cargo tree selected an edge outside its package set.")
        children: list[str] = [child for child in row.get("dependsOn", []) if child in expected]
        if len(children) != len(set(children)) or set(children) != expected:
            raise ENV.Incomplete("SBOM projection cannot retain every unique selected Cargo edge.")
        selected_rows.append({"ref": row_id, "dependsOn": children})
    if (len(selected_rows) != len(selected)
            or {row["ref"] for row in selected_rows} != selected):
        raise ENV.Incomplete("SBOM projection dependency rows differ from the selected Cargo tree.")
    projected: dict[str, Any] = dict(bom)
    projected["components"] = selected_components
    projected["dependencies"] = selected_rows
    data: bytes = (json.dumps(projected, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
                   + "\n").encode("utf-8")
    if len(data) > MAX_REPORT_BYTES:
        raise ENV.Incomplete("SBOM projected report exceeds its byte budget.")
    decoded: dict[str, Any] = decode_report(data)
    decoded_ids: set[str] = {component["bom-ref"] for component in
                             [decoded["metadata"]["component"], *decoded["components"]]}
    decoded_edges: dict[str, set[str]] = {
        row["ref"]: set(row.get("dependsOn", [])) for row in decoded["dependencies"]
    }
    decoded_scopes: dict[str, str] = {component["bom-ref"]: component["scope"]
                                      for component in decoded["components"]}
    if (decoded_ids != selected or decoded_edges != edges
            or decoded_scopes != {package_id: scopes[package_id] for package_id in selected - {root}}):
        raise ENV.Incomplete("SBOM projected report differs from its selected Cargo tree.")
    return data


def source_snapshot(root: Path) -> dict[str, bytes]:
    result = ENV.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"], cwd=root)
    paths = ENV.require_ok(result).split("\0")
    snapshot = {}
    total = 0
    for name in paths:
        if not name:
            continue
        path = root / name
        if path.is_symlink() or not path.resolve().is_relative_to(root):
            raise ENV.Incomplete("SBOM input snapshot cannot follow source symlinks.")
        with path.open("rb") as source:
            data = source.read(POLICY["maximum_snapshot_bytes"] - total + 1)
        total += len(data)
        if total > POLICY["maximum_snapshot_bytes"]:
            raise ENV.Incomplete("SBOM input snapshot exceeds its declared byte budget.")
        snapshot[name] = data
    if not {"Cargo.toml", "Cargo.lock"}.issubset(snapshot):
        raise ENV.Incomplete("SBOM generation requires the real Cargo.toml and Cargo.lock.")
    return snapshot


def admit_private_vendor(root: Path, directory: Path, inputs: dict[str, bytes]) -> tuple[dict[str, str], dict[str, object]]:
    """Bind an explicit private Cargo vendor tree to the reviewed lock and source snapshot."""
    if (not directory.is_absolute() or directory.is_symlink() or not directory.is_dir()
            or directory.resolve(strict=True) != directory
            or directory.is_relative_to(root.resolve())):
        raise ENV.Incomplete("SBOM vendor must be an absolute canonical external directory.")
    policy_name: str = "policy/ui-m0-dependencies.json"
    lock_name: str = "Cargo.lock"
    if policy_name not in inputs or lock_name not in inputs:
        raise ENV.Incomplete("SBOM vendor requires the reviewed policy and lockfile snapshot.")
    try:
        policy_path: Path = root / policy_name
        if policy_path.read_bytes() != inputs[policy_name]:
            raise ENV.Incomplete("SBOM dependency policy changed after source capture.")
        policy: dict[str, object] = VENDOR.read_dependency_policy(policy_path)
        records: list[dict[str, object]] = VENDOR.validated_dependency_records(policy, include_metadata=True)
        if hashlib.sha256(inputs[lock_name]).hexdigest() != policy["lockfile_sha256"]:
            raise ENV.Incomplete("SBOM lockfile differs from the reviewed dependency policy.")
        lock_packages: list[dict[str, object]] = tomllib.loads(inputs[lock_name].decode("utf-8"))["package"]
        expected: set[tuple[str, str, str]] = {
            (package["name"], package["version"], package["checksum"])
            for package in lock_packages if "source" in package
        }
        actual: set[tuple[str, str, str]] = {
            (package["name"], package["version"], package["checksum"])
            for package in records
        }
        if (expected != actual or len(actual) != len(records)
                or len([package for package in lock_packages if "source" in package]) != len(expected)):
            raise ENV.Incomplete("SBOM vendor policy differs from the locked registry graph.")
        cooldown: dict[str, object] = VENDOR.require_root_cooldown_admission(root, policy)
        configuration: object = cooldown.get("configuration")
        if (type(configuration) is not dict or configuration.get("cwd") != str(root.resolve())
                or type(configuration.get("config_sha256")) is not str
                or re.fullmatch(r"[0-9a-f]{64}", configuration["config_sha256"]) is None
                or type(cooldown.get("decision_sha256")) is not str
                or re.fullmatch(r"[0-9a-f]{64}", cooldown["decision_sha256"]) is None):
            raise ENV.Incomplete("SBOM cooldown/configuration receipt has an invalid identity.")
        identities: dict[str, str] = VENDOR.admit_vendor(directory, policy)
    except (VENDOR.ENV.Incomplete, OSError, ValueError, KeyError, TypeError, UnicodeError) as error:
        raise ENV.Incomplete("SBOM vendor admission failed: " + str(error)) from error
    digest: str = hashlib.sha256(json.dumps(identities, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    return identities, {"role": "explicit-private-vendor",
                        "policy_sha256": hashlib.sha256(inputs[policy_name]).hexdigest(),
                        "lockfile_sha256": hashlib.sha256(inputs[lock_name]).hexdigest(),
                        "cargo_config_sha256": configuration["config_sha256"],
                        "cooldown_decision_sha256": cooldown["decision_sha256"],
                        "files": len(identities), "files_sha256": digest}


def recheck_private_vendor(directory: Path, identities: dict[str, str], inputs: dict[str, bytes],
                           root: Path) -> None:
    """Refuse a changed vendor or policy before publishing the admitted report bytes."""
    current: dict[str, str]
    current, _ = admit_private_vendor(root, directory, inputs)
    if current != identities:
        raise ENV.Incomplete("SBOM vendor bytes changed during generation.")


def publish_new_directory(staged: Path, output: Path) -> None:
    """Atomically publish a complete sibling directory without replacing output."""
    if staged.parent != output.parent:
        raise ENV.Incomplete("SBOM staging and output must share a parent directory.")
    try:
        rename: Any = ctypes.CDLL(None, use_errno=True).renameat2  # Opaque C function, typed below.
    except AttributeError as error:
        raise ENV.Incomplete("Atomic no-replace SBOM publication is unavailable.") from error
    rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    rename.restype = ctypes.c_int
    parent: int = os.open(output.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
    try:
        if rename(parent, os.fsencode(staged.name), parent, os.fsencode(output.name), 1) != 0:
            code: int = ctypes.get_errno()
            raise OSError(code, os.strerror(code), str(output))
    finally:
        try:
            os.close(parent)
        except OSError:
            # A close error cannot undo a successful rename. Do not report the
            # complete output as incomplete or retry closing an uncertain fd.
            pass


def generate(root: Path, output: Path, features: list[str], no_default: bool,
             vendor_dir: Path | None = None) -> None:
    if not (root / "Cargo.toml").is_file() or not (root / "Cargo.lock").is_file():
        raise ENV.Incomplete("No application Cargo.toml/Cargo.lock exists; product SBOM generation is pending.")
    if output.exists() or output.is_relative_to(root):
        raise ENV.Incomplete("Use a new output directory outside the checkout.")
    if any(not re.fullmatch(r"[A-Za-z0-9_./-]+", feature) for feature in features):
        raise ENV.Incomplete("Invalid explicit Cargo feature selection.")
    inputs: dict[str, bytes] = source_snapshot(root)
    config: dict[str, Any] = tomllib.loads(inputs["policy/sbom.toml"].decode("utf-8", errors="strict"))
    if config != POLICY:
        raise ENV.Incomplete("SBOM configuration differs from the admitted policy.")
    metadata = ENV.inspect(root)
    tool_manifest: dict[str, Any] = json.loads(inputs["policy/tool-manifest.json"].decode(
        "utf-8", errors="strict"))
    entries: list[dict[str, Any]] = tool_manifest["release_tools"]
    entry: dict[str, Any] = next(item for item in entries if item["name"] == POLICY["generator"])
    if entry.get("version") != PINNED_GENERATOR_VERSION:
        raise ENV.Incomplete("SBOM producer version differs from the reviewed projection profile.")
    tool = Path(shutil.which(entry["name"]) or "/missing-cargo-cyclonedx").resolve()
    ENV.require_admitted_binary(tool, entry["binary_sha256"], entry["name"])
    for name in ("policy/sbom.toml", "policy/tool-manifest.json"):
        if (root / name).read_bytes() != inputs[name]:
            raise ENV.Incomplete("SBOM policy or tool manifest changed after source capture.")
    vendor_identity: dict[str, str] | None = None
    vendor_receipt: dict[str, object] | None = None
    if vendor_dir is not None:
        vendor_identity, vendor_receipt = admit_private_vendor(root, vendor_dir, inputs)
    revision = ENV.run(["git", "show", "-s", "--format=%H %ct", "HEAD"], cwd=root)
    if revision["failure"] is not None:
        raise ENV.Incomplete("Git revision observation failed during SBOM generation.")
    identity = ENV.require_ok(revision).split() if revision["exit_code"] == 0 else []
    commit, epoch = identity if len(identity) == 2 else (None, "0")
    # No generator output is written beside user manifests. Cargo metadata and
    # the generator see the same private snapshot, immutable lock, cache and row.
    with tempfile.TemporaryDirectory(prefix="nevrotick-sbom-") as temporary:
        work = Path(temporary)
        fixture = work / "fixture"
        for name, data in inputs.items():
            path = fixture / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        (work / "cargo-home").mkdir()
        vendor_config: Path | None = None
        vendor_config_bytes: bytes | None = None
        if vendor_dir is not None:
            vendor_config = work / "cargo-home/config.toml"
            vendor_config_bytes = (
                b'[source.crates-io]\nreplace-with = "reviewed"\n'
                b'[source.reviewed]\ndirectory = "/vendor"\n')
            vendor_config.write_bytes(vendor_config_bytes)
        toolchain = Path(metadata["tools"]["rustc"]["path"]).parent.parent
        cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).resolve()
        flags = (["--no-default-features"] if no_default else [])
        if features:
            flags += ["--features", ",".join(features)]

        def execute(command: list[str], *, legacy_license_warnings: bool = False) -> str:
            args = ENV.sandbox_command(toolchain, work, command)
            mounts = ["--dir", "/tools", "--ro-bind", str(tool), "/tools/cargo-cyclonedx",
                      "--ro-bind", str(fixture / "Cargo.lock"), "/work/fixture/Cargo.lock",
                      "--setenv", "CARGO_NET_OFFLINE", "true", "--setenv", "SOURCE_DATE_EPOCH", epoch]
            if vendor_dir is None:
                for name in ("registry", "git"):
                    if (cargo_home / name).is_dir():
                        mounts += ["--ro-bind", str(cargo_home / name), "/work/cargo-home/" + name]
            else:
                if vendor_config is None:
                    raise ENV.Incomplete("SBOM private Cargo config was not retained.")
                mounts += ["--ro-bind", str(vendor_dir), "/vendor",
                           "--ro-bind", str(vendor_config), "/work/cargo-home/config.toml"]
            args[args.index("--"):args.index("--")] = mounts
            result = ENV.run(args, cwd=root, timeout=120)
            text = ENV.require_ok(result)
            if not legacy_license_warnings and any(WARNING_LINE.match(line) for line in text.splitlines()):
                raise ENV.Incomplete("SBOM analysis reported a warning; inventory is incomplete.")
            return text

        graph: dict[str, Any] = json.loads(execute(["cargo", "metadata", "--frozen", "--format-version", "1",
                                                   "--filter-platform", POLICY["target"], *flags]))
        cargo_packages: dict[str, tuple[str, str]]
        cargo_nodes: dict[str, Counter[str]]
        cargo_packages, cargo_nodes = cargo_package_graph(graph)
        members: object = graph.get("workspace_members")
        if (type(members) is not list or not members or any(type(member) is not str for member in members)
                or len(set(members)) != len(members) or any(member not in cargo_packages for member in members)):
            raise ENV.Incomplete("Cargo metadata has no complete unique workspace inventory.")
        expected_members: dict[str, tuple[str, str]] = {
            member: cargo_packages[member] for member in members
        }
        package_rows: dict[str, dict[str, Any]] = {
            package["id"]: package for package in graph["packages"]
        }
        reachable_ids: set[str] = set()
        for member in members:
            member_packages: dict[str, tuple[str, str]]
            member_packages, _ = reachable_member_graph(cargo_packages, cargo_nodes, member)
            reachable_ids.update(member_packages)
        generator_output: str = execute(
            ["/tools/cargo-cyclonedx", "cyclonedx", "--manifest-path", "/work/fixture/Cargo.toml",
             "--format", POLICY["format"], "--spec-version", POLICY["spec_version"],
             "--describe", POLICY["describe"], "--all", "--license-strict",
             "--target", POLICY["target"], "--target-in-filename", *flags],
            legacy_license_warnings=vendor_dir is not None)
        legacy_warnings: dict[str, dict[str, str]] = (
            admit_legacy_license_warnings(generator_output, package_rows, reachable_ids)
            if vendor_dir is not None else {})
        if any((fixture / name).read_bytes() != data for name, data in inputs.items()):
            raise ENV.Incomplete("SBOM generator changed its source/lockfile snapshot.")
        if vendor_config is not None and vendor_config.read_bytes() != vendor_config_bytes:
            raise ENV.Incomplete("SBOM generator changed its private Cargo source configuration.")
        generated: dict[str, bytes] = {}
        producer_raw: dict[str, bytes] = {}
        tree_observations: dict[str, bytes] = {}
        seen_members: set[str] = set()
        seen_legacy_warnings: set[str] = set()
        selected_legacy_warnings: set[str] = set()
        selected_packages: set[str] = set()
        report_bytes: int = 0
        selected_report_bytes: int = 0
        for path in fixture.rglob("*.json"):
            if path.relative_to(fixture).as_posix() in inputs:
                continue
            if len(generated) >= MAX_REPORTS:
                raise ENV.Incomplete("SBOM report count exceeds its budget.")
            data = read_report(path, MAX_TOTAL_REPORT_BYTES - report_bytes)
            report_bytes += len(data)
            bom: dict[str, Any] = decode_report(data)
            product = bom["metadata"]["component"]
            member = product["bom-ref"]
            if (member not in expected_members or member in seen_members
                    or (product["name"], product["version"]) != expected_members[member]):
                raise ENV.Incomplete("SBOM root is duplicated or differs from its workspace member.")
            seen_members.add(member)
            member_packages: dict[str, tuple[str, str]]
            member_edges: dict[str, Counter[str]]
            member_packages, member_edges = reachable_member_graph(cargo_packages, cargo_nodes, member)
            validate_report_graph(bom, member_packages, member_edges)
            validate_report_targets(bom, package_rows[member])
            seen_legacy_warnings.update(validate_report_legacy_licenses(
                bom, set(member_packages), legacy_warnings))
            tree: str = execute(["cargo", "tree", "--frozen", "--target", POLICY["target"],
                                 "--edges", "normal,build", "--prefix", "depth", "--format", "{p}",
                                 "--package", product["name"] + "@" + product["version"], *flags])
            active_ids: set[str]
            active_edges: dict[str, set[str]]
            active_ids, active_edges = parse_active_tree(tree, member, package_rows)
            normal_tree: str = execute(["cargo", "tree", "--frozen", "--target", POLICY["target"],
                                        "--edges", "normal,no-proc-macro", "--prefix", "depth", "--format", "{p}",
                                        "--package", product["name"] + "@" + product["version"], *flags])
            normal_ids: set[str]
            normal_edges: dict[str, set[str]]
            normal_ids, normal_edges = parse_active_tree(normal_tree, member, package_rows)
            scopes: dict[str, str] = selected_component_scopes(
                normal_ids, normal_edges, active_ids, active_edges, package_rows, member)
            selected: bytes = project_active_report(bom, active_ids, active_edges, scopes)
            selected_report_bytes += len(selected)
            if selected_report_bytes > MAX_TOTAL_REPORT_BYTES:
                raise ENV.Incomplete("SBOM selected reports exceed their aggregate byte budget.")
            selected_legacy_warnings.update(validate_report_legacy_licenses(
                decode_report(selected), active_ids, legacy_warnings))
            selected_packages.update(active_ids)
            name: str = path.relative_to(fixture).as_posix()
            generated[name] = selected
            producer_raw[name + ".raw"] = data
            tree_observations[name + ".tree"] = tree.encode("utf-8")
            tree_observations[name + ".normal.tree"] = normal_tree.encode("utf-8")
        if seen_members != set(expected_members):
            raise ENV.Incomplete("Generator omitted an intended workspace member inventory.")
        require_warned_licenses_reported(legacy_warnings, seen_legacy_warnings)
        if selected_legacy_warnings != (set(legacy_warnings) & selected_packages):
            raise ENV.Incomplete("Selected SBOM legacy license evidence is incomplete.")
        if source_snapshot(root) != inputs:
            raise ENV.Incomplete("Source changed during SBOM generation; inventory is stale.")
        receipt: dict[str, Any] = {"scope": ("Rust dependency inventory only. Reconcile native and generated files "
                             "and resources with the built, signed and directly distributed MSIX "
                             "and the installed payload."),
                   "source_commit": commit, "source_date_epoch": int(epoch),
                   "generator": entry, "target": POLICY["target"], "features": features,
                   "default_features": not no_default,
                   "inputs_sha256": {name: hashlib.sha256(data).hexdigest() for name, data in inputs.items()},
                   "sbom_sha256": {name: hashlib.sha256(data).hexdigest() for name, data in generated.items()},
                   "producer_raw_sha256": {"diagnostics/producer/" + name: hashlib.sha256(data).hexdigest()
                                           for name, data in producer_raw.items()},
                   "cargo_tree_sha256": {"diagnostics/tree/" + name: hashlib.sha256(data).hexdigest()
                                         for name, data in tree_observations.items()},
                   "projection": ("selected Cargo tree packages and unique direct edges; "
                                  "dependency scope from runtime reachability in the normal tree excluding proc macros"),
                   "legacy_license_exceptions": [{**legacy_warnings[package_id],
                                                  "selected_component": package_id in selected_packages}
                                                 for package_id in sorted(legacy_warnings)]}
        if vendor_receipt is not None:
            receipt["vendor"] = vendor_receipt
    # Finish the private generator workspace before making output visible.
    staged: Path = Path(tempfile.mkdtemp(prefix=".nevrotick-sbom-staging-", dir=output.parent))
    try:
        for name, data in generated.items():
            staged_path: Path = staged / name
            staged_path.parent.mkdir(parents=True, exist_ok=True)
            staged_path.write_bytes(data)
        for role, reports in (("producer", producer_raw), ("tree", tree_observations)):
            for name, data in reports.items():
                diagnostic_path: Path = staged / "diagnostics" / role / name
                diagnostic_path.parent.mkdir(parents=True, exist_ok=True)
                diagnostic_path.write_bytes(data)
        (staged / "sbom-inputs.json").write_text(json.dumps(receipt, indent=2) + "\n")
        if source_snapshot(root) != inputs:
            raise ENV.Incomplete("Source changed during SBOM staging; inventory is stale.")
        if vendor_dir is not None:
            if vendor_identity is None:
                raise ENV.Incomplete("SBOM vendor admission was not retained.")
            recheck_private_vendor(vendor_dir, vendor_identity, inputs, root)
        publish_new_directory(staged, output)
    except BaseException:
        shutil.rmtree(staged)
        raise


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--features", action="append", default=[], help="one actual build feature; repeat as needed")
    parser.add_argument("--no-default-features", action="store_true")
    parser.add_argument("--vendor-dir", type=Path, help="absolute canonical reviewed private vendor directory")
    args = parser.parse_args(argv)
    try:
        generate(ROOT, args.output_dir.resolve(), args.features, args.no_default_features,
                 args.vendor_dir)
    except (ENV.Incomplete, OSError, ValueError, KeyError, StopIteration, subprocess.SubprocessError) as error:
        print(f"INCOMPLETE: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
