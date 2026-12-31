#!/usr/bin/env python3
"""Replay the three sealed Engine selections, keeping each new attempt in private output."""

import argparse
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from datetime import datetime, timezone
from functools import partial
from hashlib import sha256
import json
import os
from pathlib import Path
from runpy import run_path
import shutil
import sys
import tempfile
import time
from typing import NamedTuple
from xml.etree import ElementTree as ET

HERE: Path = Path(__file__).resolve().parent
ROOT: Path = HERE.parents[1]
ARCHIVE: Path = HERE / "engine-64339813"
HELPER: Path = ROOT / ".agents/skills/testing/qa-data-flow-analysis/scripts/nextest_evidence.py"
READER: Path = ARCHIVE / "portable/replay-behavior.py"
SELECTION: Path = ARCHIVE / "derived/exact-test-identities.json"
BASELINE: Path = ARCHIVE / "identity/source-inputs.json"
COUNTS: dict[str, int] = {"initial-numerical": 8, "initial-lifecycle": 10, "continuation-policy-cadence": 12}


class _Admission(NamedTuple):
    """Recheck these exact inputs after cleanup before granting a new replay receipt."""
    context: object
    policy: dict
    tools: dict
    vendor_sha256: str
    hashes: dict[str, str]


@contextmanager
def _finish(action: Callable[[], None], label: str) -> Iterator[None]:
    """Always finish once. A secondary capture or cleanup failure cannot hide the original."""
    try:
        yield
    except BaseException as primary:
        try:
            action()
        except Exception as secondary:
            primary.add_note(f"{label} failed ({type(secondary).__name__})")
        raise
    action()


def _read(path: Path, maximum: int) -> bytes:
    """Read only a bounded, unlinked regular report or refuse the evidence."""
    if not path.is_file() or path.resolve() != path or path.stat().st_nlink != 1:
        raise ValueError("Retained evidence missing or linked")
    with path.open("rb") as stream:
        raw: bytes = stream.read(maximum + 1)
    if len(raw) > maximum:
        raise ValueError("Retained evidence grew")
    return raw


class _Evidence:
    """Bind each private artifact to the bytes issued, independently of the later disk copy."""

    def __init__(self, root: Path) -> None:
        """Use only fixed names or the three checked selection names under fresh output."""
        self.root: Path = root
        self.records: dict[str, tuple[int, str]] = {}

    def bind(self, name: str, raw: bytes) -> None:
        """Keep the expected length and hash, never a digest learned from the destination."""
        self.records[name] = len(raw), sha256(raw).hexdigest()

    def save(self, name: str, raw: bytes) -> None:
        """Exclusively create a new setup record or manifest and remember the original bytes."""
        with (self.root / name).open("xb") as stream:
            stream.write(raw)
        self.bind(name, raw)

    def seal(self) -> None:
        """Write the relative manifest and verify every bound file before scratch retirement."""
        lines: str = "".join(f"{self.records[name][1]}  {name}\n" for name in sorted(self.records))
        self.save("SHA256SUMS", lines.encode())
        self.check()

    def check(self) -> str:
        """Verify the saved files against their issued bytes and return the manifest hash."""
        for name in self.records:
            size: int
            digest: str
            size, digest = self.records[name]
            if sha256(_read(self.root / name, size)).hexdigest() != digest:
                raise ValueError(f"Retained evidence changed: {name}")
        return self.records["SHA256SUMS"][1]


def _compare_inventory(listing: str, root: ET.Element, listed: int, selected: int, skipped: int) -> None:
    """After the sealed checks reject duplicates and invalid outcomes, reconcile every identity."""
    record: dict = json.loads(next(line for line in listing.splitlines() if line.startswith("{")))
    suites: dict[str, dict] = record["rust-suites"]
    names: set[tuple[str, str]] = {(owner, name) for owner in suites for name in suites[owner]["testcases"]}
    actual: set[tuple[str, str]] = {
        (suite.attrib["name"], case.attrib["name"]) for suite in root for case in suite
    }
    if type(record["test-count"]) is not int or listed != selected + skipped or names != actual:
        raise ValueError("JUnit inventory differs from discovery")


def _plan() -> tuple[str, dict[str, str], dict[str, dict]]:
    """Use only the sealed observers, product map and three selections, with safe group names."""
    manifest: set[str] = set((ARCHIVE / "SHA256SUMS").read_text().splitlines())

    def sealed(path: Path) -> bytes:
        """Reject input drift before interpreting any archived data."""
        raw: bytes = path.read_bytes()
        if f"{sha256(raw).hexdigest()}  {path.relative_to(ARCHIVE)}" not in manifest:
            raise ValueError("Changed historical replay input")
        return raw

    sealed(READER)
    frozen: dict = json.loads(sealed(BASELINE))
    plan: dict = json.loads(sealed(SELECTION))
    groups: dict[str, dict] = plan["groups"]
    if (plan["candidate"] != frozen["candidate"] or tuple(groups) != tuple(COUNTS)
            or any(len(groups[name]["cases"]) != count for name, count in COUNTS.items())
            or len({case for group in groups.values() for case in group["cases"]}) != 30):
        raise ValueError("Invalid historical test selections")
    return plan["candidate"], frozen["source_sha256"], groups


def main() -> None:
    """Admit one historical checkout and one fresh destination. Any failure stops the replay."""
    parser: argparse.ArgumentParser = argparse.ArgumentParser(description=__doc__)
    for option in ("repo", "toolchain", "nextest", "vendor", "output"):
        parser.add_argument("--" + option, type=Path, required=True)
    args: argparse.Namespace = parser.parse_args()
    repo: Path = args.repo.resolve(strict=True)
    toolchain: Path = args.toolchain.resolve(strict=True)
    nextest: Path = args.nextest.resolve(strict=True)
    vendor: Path = args.vendor.resolve(strict=True)
    output: Path = args.output.resolve()
    if output.is_relative_to(repo) or output.is_relative_to(ROOT):
        raise ValueError("Keep replay evidence outside both checkouts")
    output.mkdir(mode=0o700, parents=True)
    sys.path.insert(0, str(repo / "scripts"))
    try:
        import verify
        import verify_engine_semantics as semantics
    finally:
        sys.path.pop(0)
    if verify.ROOT != repo or semantics.ROOT != repo:
        raise ValueError("Wrong verification checkout")

    started: str = datetime.now(timezone.utc).isoformat()
    deadline: float = time.monotonic() + 900

    def guard(pending: int = 0) -> str | None:
        """Apply the original time and output reserve to every supervised invocation."""
        if time.monotonic() >= deadline:
            return "EXPORT_REPLAY_DEADLINE"
        try:
            free: int = shutil.disk_usage(output).free
        except OSError:
            return "EXPORT_REPLAY_DISK_UNAVAILABLE"
        if free < semantics.DISK_RESERVE + pending:
            return "EXPORT_REPLAY_DISK_RESERVE"
        return None

    def check(pending: int = 0) -> None:
        """Stop before further work or publication on budget exhaustion."""
        reason: str | None = guard(pending)
        if reason:
            raise verify.ENV.Incomplete(reason)

    candidate: str
    expected_files: dict[str, str]
    groups: dict[str, dict]
    candidate, expected_files, groups = _plan()
    # The archived readers share this private selection. Never run the archival main.
    expected: set[tuple[str, str]] = set()
    reader: dict = run_path(str(READER), init_globals={"verify": verify, "EXPECTED": expected})
    package: str = reader["PACKAGE"]
    row: str = reader["ROW"]

    def admit() -> _Admission:
        """Use the same product, tool, vendor and runner inputs through completion."""
        check()
        context: object = verify.ENV.require_cargo_context(repo)
        policy: dict
        files: dict[str, str]
        policy, files = verify.admit_product(repo)
        if files != expected_files:
            raise ValueError("Product bytes differ from the archived candidate")
        tools: dict = verify.admit_tools(repo, toolchain, nextest, "portable")
        vendor_files: dict[str, str] = verify.admit_vendor(vendor, policy)
        hashes: dict[str, str] = {
            str(path.relative_to(ROOT)): verify.sha256(path)
            for path in (Path(__file__).resolve(), HELPER, READER, SELECTION, BASELINE)
        }
        hashes["scripts/verify_engine_semantics.py"] = verify.sha256(Path(semantics.__file__))
        return _Admission(context, policy, tools, reader["digest"](vendor_files), hashes)

    initial: _Admission = admit()
    helper: dict = run_path(str(HELPER))
    observations: dict[str, dict] = {}
    info: dict = dict(execution_kind="NEW_ENGINE_REPLAY", candidate=candidate, started_utc=started,
                      source_sha256=reader["digest"](expected_files), tools=initial.tools,
                      vendor_sha256=initial.vendor_sha256, runner_inputs_sha256=initial.hashes,
                      budget_seconds=900, groups=observations)
    evidence: _Evidence = _Evidence(output)
    start: bytes = json.dumps(info, indent=2).encode()
    check(len(start) + len(semantics.CARGO_CONFIG))
    scratch: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(dir=output, prefix="staging-")
    with _finish(scratch.cleanup, "Scratch cleanup"), _finish(evidence.seal, "Retained evidence"):
        directory: Path = Path(scratch.name)
        if directory.stat().st_dev != output.stat().st_dev:
            raise ValueError("Staging and evidence need the same storage")
        evidence.save("replay-start.json", start)
        work: Path = directory / "work"
        source: Path = directory / "source"
        (work / "fixture").mkdir(parents=True)
        (work / "cargo-home").mkdir()
        (work / "cargo-home/config.toml").write_bytes(semantics.CARGO_CONFIG)
        for name in expected_files:
            check((repo / name).stat().st_size)
            target: Path = source / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(repo / name, target)
        if verify.inventory(source) != expected_files:
            raise ValueError("Source snapshot changed")
        config: Path = source / ".config/nextest.toml"
        config.write_text(verify.product_nextest(config.read_text()))
        effective: dict[str, str] = {**expected_files, ".config/nextest.toml": verify.sha256(config)}

        def check_staged() -> None:
            """Refuse drift before each command and after retaining its output."""
            check()
            if verify.inventory(source) != effective:
                raise ValueError("Staged inputs changed")

        def prepare(label: str, command: list[str]) -> Callable[[], dict]:
            """Bind a single raw command to its sandbox, staged inputs and shared budget."""
            check_staged()
            invocation: list[str] = verify.sandbox(
                toolchain, work, source, vendor, command, nextest, lane="portable", label=label,
            )
            limits: dict = verify.command_resources("portable", label, command)
            return partial(verify.ENV.run, invocation, cwd=repo, timeout=limits["wall_seconds"],
                           environment={"PATH": "/usr/bin:/bin", "NEVROTICK_SYNTHETIC_CREDENTIAL": "control"},
                           max_output=4 * 1024**2, resource_guard=guard, wall_deadline=deadline)

        def setup(label: str, command: list[str], tag: str = "boundary-control") -> str:
            """Keep raw setup and discovery results. These commands never issue test reports."""
            result: dict = prepare(label, command)()
            try:
                evidence.save(tag + ".json", json.dumps(result, indent=2).encode())
            except OSError as capture:
                try:
                    verify.ENV.require_ok(result)
                except verify.ENV.Incomplete as primary:
                    primary.add_note(f"Setup capture failed ({type(capture).__name__})")
                    raise
                raise
            text: str = verify.ENV.require_ok(result)
            check_staged()
            return text

        def execute(group: str, command: list[str]) -> tuple[bytes, str]:
            """Capture once through the helper and bind raw outputs even on a child failure."""
            launch: Callable[[], dict] = prepare(row, command)
            result: dict | None = None
            xml: bytes | None = None
            issued: bool = False

            def invoke() -> dict:
                """Keep the original supervised result separate from the saved copy."""
                nonlocal issued, result
                issued = True
                result = launch()
                return result

            def bind() -> None:
                """On an exception the helper may have retained partial XML without returning it."""
                if result is not None:
                    evidence.bind(group + "/result.json", json.dumps(result, indent=2).encode())
                if xml is not None:
                    evidence.bind(group + "/junit.xml", xml)
                elif issued and (output / group / "junit.xml").is_file():
                    report: Path = work / "target/nextest/default/junit.xml"
                    evidence.bind(group + "/junit.xml", _read(report, helper["MAX_XML"]))

            with _finish(bind, "Attempt capture"):
                xml = helper["run_with_junit"](verify, row, work, output / group, invoke)
            if result is None or xml is None:
                raise ValueError("Incomplete nextest capture")
            return xml, result["output"]

        verify.boundary_control(setup)
        if os.path.lexists(work / "target"):
            raise ValueError("Unexpected prior build output")
        base: list[str] = dict(verify.commands("portable", schema_version=initial.policy["schema_version"]))[row]
        for group in groups:
            record: dict = groups[group]
            cases: list[str] = record["cases"]
            expected.clear()
            expected.update((package, name) for name in cases)
            command: list[str] = [*base, "-E", " | ".join("test(=" + name + ")" for name in cases)]
            discovery: list[str] = verify.nextest_discovery_command(command)
            listing: str = setup("discovery:" + package, discovery, group + "-discovery")
            listed: int = reader["discovery"](listing)
            xml, output_text = execute(group, command)
            check_staged()
            skipped: int = reader["observe"](xml)
            report: ET.Element = ET.fromstring(xml)
            _compare_inventory(listing, report, listed, len(cases), skipped)
            uid: str = helper["junit_run_id"](report.get("uuid"), output_text)
            if any(prior["uuid"] == uid for prior in observations.values()):
                raise ValueError("Reused JUnit run identity")
            observations[group] = dict(
                uuid=uid, command=command, listed=listed, selected=len(cases), passed=cases,
                filtered_in_junit=skipped, junit_sha256=sha256(xml).hexdigest(),
                original_junit_sha256=record["original_junit_sha256"], original_junit_available=False,
            )
    if admit() != initial:
        raise ValueError("Replay input identity changed")
    manifest_hash: str = evidence.check()
    check()
    info.update(status="passed", finished_utc=datetime.now(timezone.utc).isoformat(),
                raw_manifest_sha256=manifest_hash)
    with (output / "replay-receipt.json").open("x", encoding="utf-8") as receipt:
        json.dump(info, receipt, indent=2)


if __name__ == "__main__":
    main()
