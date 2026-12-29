#!/usr/bin/env python3
"""Check real Rust source roles and paired syntax controls using the pinned Rust bundle."""
from __future__ import annotations

from collections import Counter
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
from typing import BinaryIO, NamedTuple, NotRequired, TypeAlias, TypedDict
from zipfile import ZipFile

# The workflow enters the freshly verified bundle directory before starting Python.
CODEQL = "./codeql/codeql"
PACK = Path(__file__).resolve().parent
ROOT = PACK.parents[1]
CREATE_TIMEOUT: float = 600
# Include cold compilation of the history queries within the 45-minute CI job.
QUERY_TIMEOUT: float = 1200
RETIRE_TIMEOUT: float = 5
MARKER = re.compile(r"\{\{([^{}\n]+?)=>([^{}\n]+?)\}\}")
# Library module paths are identifiers, never filesystem expressions. The
# observe binary has its own explicit module wiring, separate from lib.rs.
FIXTURE_PATH = re.compile(
    r"[a-z0-9-]+/src/(?!bin/)(?:[a-z_]+/)*[a-z_]+\.rs"
    r"|nevrotick-engine/src/bin/(?:nevrotick-observe|nevrotick_observe/adjustment_observation)\.rs"
)
DURATION = """use std::time::Duration;
fn units(d: Duration, other: Duration) -> Result<(), std::num::TryFromIntError> {
    let _ = Duration::from_millis(d.as_secs());
    let _ = std::time::Duration::from_nanos(d.as_micros() as u64);
    let n = d.as_nanos();
    let _ = Duration::from_micros(u64::try_from(n)?);
    let _ = Duration::from_secs(d.as_secs());
    let _ = Duration::from_millis(d.as_secs() * 1_000);
    let _ = Duration::from_secs((d.as_millis() / 1_000) as u64);
    let n = d.as_secs();
    let n = n * 1_000;
    let _ = Duration::from_millis(n);
    let mut count = d.as_secs();
    count *= 1_000;
    let _ = Duration::from_millis(count);
    let elapsed = d.as_nanos();
    let _ = elapsed + other.as_micros();
    let _ = (d.as_millis() as u64) < other.as_secs();
    let _ = other.as_millis().abs_diff(elapsed);
    let _ = d.as_secs().checked_sub(u64::try_from(other.as_micros())?);
    let _ = elapsed - other.as_nanos();
    let _ = elapsed.max(other.as_micros() * 1_000);
    let _ = d.as_millis() == other.as_nanos() / 1_000_000;
    let _ = d.as_secs().min(other.as_secs());
    Ok(())
}
fn operands(a: u64, b: u64, start: std::time::Instant, end: std::time::Instant) {
    let _ = a - a;
    let _ = a.checked_sub(a);
    let _ = a.saturating_sub(a);
    let _ = a.abs_diff(a);
    let _ = a.min(a);
    let _ = a.max(a);
    let _ = start.duration_since(start);
    let _ = start.checked_duration_since(start);
    let _ = start.saturating_duration_since(start);
    let _ = (a - b, a.checked_sub(b), a.saturating_sub(b), a.abs_diff(b), a.min(b), a.max(b));
    let _ = (end.duration_since(start), end.checked_duration_since(start), end.saturating_duration_since(start));
    let _ = (a + a, a * a);
}
fn comparisons(a: i64, b: i64, c: i64, mut m: i64) {
    let _ = a < b && a < b;
    let _ = (a <= b) || (b >= a);
    let _ = a > b && a <= b;
    let _ = a != b && b == a;
    let _ = a < b && b < a;
    let _ = a == b && a > b;
    let _ = a <= b && b < c;
    let _ = a <= b && b <= a;
    let _ = a < b || b < a;
    let _ = a < b && a != b;
    let _ = m < b && m >= b;
    let _ = a.abs() < b && a.abs() < b;
}
"""
COMPARISONS: set[tuple[int, str, str]] = {
    (42, "distinct compatible comparisons", "duplicate (a < b && a < b)"),
    (43, "distinct compatible comparisons", "duplicate (a <= b || a <= b)"),
    (44, "distinct compatible comparisons", "incompatible (a > b && a <= b)"),
    (45, "distinct compatible comparisons", "incompatible (a != b && a == b)"),
    (46, "distinct compatible comparisons", "incompatible (a < b && a > b)"),
    (47, "distinct compatible comparisons", "incompatible (a == b && a > b)"),
}
REPEATED: set[tuple[int, str, str]] = {
    (28, "different operands", "-"), (29, "different operands", "checked_sub"),
    (30, "different operands", "saturating_sub"), (31, "different operands", "abs_diff"),
    (32, "different operands", "min"), (33, "different operands", "max"),
    (34, "different operands", "duration_since"), (35, "different operands", "checked_duration_since"),
    (36, "different operands", "saturating_duration_since"),
}
UNITS: set[tuple[int, str, str]] = {(3, "millis", "secs"), (4, "nanos", "micros"), (6, "micros", "nanos")}
MIXED: set[tuple[int, str, str]] = {
    (17, "nanos", "micros"), (18, "millis", "secs"), (19, "millis", "nanos"), (20, "secs", "micros"),
}
GETTERS: set[tuple[str, str, str]] = {
    ("faulty/crates/nevrotick-ui/src/model.rs", "label", "host"),
    ("faulty/crates/nevrotick-ui/src/model.rs", "host", "label"),
    ("faulty/crates/windows-platform-native/src/clock_coordinates.rs", "qpc_before", "qpc_after"),
    ("faulty/crates/windows-platform-native/src/clock_coordinates.rs", "qpc_after", "qpc_before"),
}
Site: TypeAlias = tuple[str, str]
SemanticPair: TypeAlias = tuple[str, str]
SemanticOracles: TypeAlias = dict[Site, SemanticPair]
ControlRules: TypeAlias = dict[str, str]
ControlOwners: TypeAlias = dict[str, ControlRules]


def semantic_oracles() -> SemanticOracles:
    """Read fixed semantic literals; reject malformed or non-discriminating pairs."""
    result: SemanticOracles = {}
    # TOML table keys are strings; all decoded values stay raw until checked.
    decoded: dict[str, object] = tomllib.loads((PACK / "oracles.toml").read_text())
    path: str
    rules: object
    rule: str
    pair: object
    for path, rules in decoded.items():
        if (not path.startswith("crates/") or not FIXTURE_PATH.fullmatch(path.removeprefix("crates/"))
                or not isinstance(rules, dict)):
            raise ValueError("Invalid semantic oracle owner")
        for rule, pair in rules.items():
            if (not re.fullmatch(r"[A-Za-z0-9_-]+", rule) or not isinstance(pair, list) or len(pair) != 2
                    or any(not isinstance(value, str) or not 0 < len(value) <= 512 for value in pair)
                    or pair[0] == pair[1]):
                raise ValueError("Invalid semantic oracle pair")
            result[rule, path] = (pair[0], pair[1])
    return result


ORACLES: SemanticOracles = semantic_oracles()


class Fixture(TypedDict):
    """Source template and its named sites, with optional edits to the healthy rendering."""

    source: str
    sites: list[str]
    regression: NotRequired[list[list[str]]]
    controls: NotRequired[dict[str, list[list[str]]]]


class Faults(NamedTuple):
    """Keep a crossed value distinguishable from an unsupported expression."""

    crossed: str
    regression: str


REGRESSIONS: dict[str, dict[str, Faults]] = {
    "crates/time-domain/src/exchange.rs": {
        "return-offset": Faults("round_trip_numerator", "unverified numerator expression"),
        "return-round_trip": Faults("offset_numerator", "unverified numerator expression"),
    },
    "crates/ntp-exchange/src/association.rs": {
        "exchange-t2": Faults("receive_timestamp.seconds transmit_timestamp.fraction receive_window",
                              "mutable timestamp.seconds mutable timestamp.fraction receive_window"),
        "exchange-t3": Faults("transmit_timestamp.seconds transmit_timestamp.fraction receive_window",
                              "mutable unfolded timestamp"),
    },
}

# Each control changes only its named semantic seam. Other sites in that file
# must still report the independent healthy literal from ORACLES.
CONTROLS: dict[str, ControlOwners] = {
    "shadow-final": {"crates/time-domain/src/exchange.rs": {
        "return-offset": "unverified numerator expression",
    }},
    "shadow-intermediate": {"crates/time-domain/src/exchange.rs": {
        "ntp-offset_numerator": "unverified operand.checked_add(transmit_delta)",
    }},
    "shadow-final-checked": {"crates/time-domain/src/exchange.rs": {
        "return-offset": "unverified numerator expression",
    }},
    "shadow-intermediate-checked": {"crates/time-domain/src/exchange.rs": {
        "ntp-offset_numerator": "unverified operand.checked_add(transmit_delta)",
    }},
    "timestamp-reassigned": {"crates/time-domain/src/exchange.rs": {
        "ntp-receive_delta": "unverified timestamp.checked_sub(real_t1)",
        "ntp-peer_elapsed": "peer_t3.checked_sub(unverified timestamp)",
    }},
    # Copying T2 must preserve every healthy role, including both uses of T2.
    "timestamp-copy": {"crates/time-domain/src/exchange.rs": {}},
    "capture-swap": {"crates/nevrotick-engine/src/measurement.rs": {
        "elapsed-order": "upper,lower",
    }},
    "capture-shadow": {"crates/nevrotick-engine/src/measurement.rs": {
        "elapsed-order": "unverified bound,upper",
    }},
    "capture-shadow-checked": {"crates/nevrotick-engine/src/measurement.rs": {
        "elapsed-order": "unverified bound,upper",
    }},
    "scale-value": {"crates/nevrotick-engine/src/relative.rs": {
        "phase-scale": "8589934592000000001",
    }},
    "tick-origin": {"crates/nevrotick-engine/src/relative.rs": {
        "reference-order": "anchor.cmp(&anchor)",
        "reference-Less": "Negative,anchor.abs_diff(anchor)",
        "reference-Greater": "Positive,anchor.abs_diff(anchor)",
    }},
    "distance-shadow": {"crates/nevrotick-engine/src/quality.rs": {
        "publish-peer_distance": "root_distance",
    }},
    "distance-terms": {"crates/nevrotick-engine/src/quality.rs": {
        "quality-root_dispersion": "advertised_root_dispersion+adjusted_delay",
        "quality-half_delay": "root_delay/2.0",
    }},
    "tick-sign": {"crates/nevrotick-engine/src/relative.rs": {
        "reference-ticks": "u128::from(whole_ns)*2-u128::from(half)",
    }},
    "midpoint-shadow": {"crates/nevrotick-engine/src/relative.rs": {
        "midpoint-half": "unverified width%2",
    }},
    "interval-swap": {"crates/time-core/src/selection.rs": {
        "intersection-lower": "upper.max(lower)",
        "intersection-upper": "lower.min(upper)",
    }},
    "fit-shadow": {"crates/time-core/src/regression.rs": {
        "fit-shift": "Multiply(unverified,geometry.mean_z)",
        "fit-rate": "Divide(unverified,geometry.span)",
    }},
    "fit-reset": {"crates/time-core/src/regression.rs": {
        "fit-accumulate": "additional accumulator write",
    }},
    "lift-swap": {"crates/time-core/src/conditioned_fit.rs": {
        "lift-phase_correction_seconds": "Phase(rate,phase)",
        "lift-frequency_ratio": "Rate(intercept,phase.checked_sub(time))",
    }},
    "negation": {"crates/nevrotick-ui/src/status_ui.rs": {
        "current-conjunction": "current&&",
    }},
}


class Row(NamedTuple):
    """One point of evidence with a repository or control source location."""

    rule: str
    path: str
    line: int
    column: int
    expected: str
    actual: str


def render_control(key: str, spec: Fixture, variant: str) -> str:
    """Render one control, rejecting missing or ambiguous regression edits."""
    index: int = 2 if variant == "faulty" else 1
    rendered: str
    count: int
    rendered, count = MARKER.subn(lambda match: match[index], spec["source"])
    if not count or count != len(spec["sites"]) or "{{" in rendered or "}}" in rendered:
        raise ValueError(f"Missing fixture changes in {key}")
    if variant not in ("healthy", "faulty"):
        edits: list[list[str]] | None = spec.get("regression") if variant == "regression" else spec.get("controls", {}).get(variant)
        if not edits:
            raise ValueError(f"Missing regression substitutions in {key}")
        before: str
        after: str
        for before, after in edits:
            if not before or rendered.count(before) != 1 or before == after:
                raise ValueError(f"Invalid regression substitution in {key}")
            rendered = rendered.replace(before, after)
    return rendered


def wire_modules(directory: Path) -> None:
    """Connect each fixture to lib.rs, sharing its ancestors with sibling modules."""
    root = directory / "lib.rs"
    edges: set[tuple[Path, str]] = set()
    for module in directory.rglob("*.rs"):
        if module.relative_to(directory).parts[0] == "bin":
            continue
        while module != root:
            parent = module.parent
            owner = root if parent == directory else parent.with_suffix(".rs")
            edges.add((owner, module.stem))
            module = owner
    root.touch(exist_ok=True)
    for owner, name in sorted(edges):
        with owner.open("a") as stream:
            stream.write(f"\nmod {name};\n")


def project(source: Path, sysroot: Path) -> set[Site]:
    """Copy member source bytes and generate disjoint control roots without Cargo builds."""
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    fixtures: dict[str, Fixture] = tomllib.loads((PACK / "fixtures.toml").read_text())
    members = workspace["members"]
    if not members or set(members) != {"crates/" + key.split("/")[0] for key in fixtures}:
        raise ValueError("Update correctness coverage for the actual Cargo workspace.")
    declared = {"crates/" + key for key, spec in fixtures.items() if "regression" in spec}
    if declared != set(REGRESSIONS):
        raise ValueError("Regression fixtures and expected results disagree")
    declared_controls: set[tuple[str, str]] = {(variant, "crates/" + key) for key, spec in fixtures.items()
                                             for variant in spec.get("controls", {})}
    if declared_controls != {(variant, path) for variant, paths in CONTROLS.items() for path in paths}:
        raise ValueError("Semantic controls and expected results disagree")
    captured: set[Site] = set()
    crates: list[dict[str, object]] = []
    files = 0

    def add(name: str, module: Path) -> None:
        """Declare source roots only, including Windows modules independently of the host."""
        cfg = ["windows", "test"]
        if name.startswith("nevrotick_engine"):
            cfg.extend(['feature="ke-association-prototype"', 'feature="roughtime-verification"'])
        crates.append(dict(display_name=name, root_module=module.relative_to(source).as_posix(),
                           edition=workspace["package"]["edition"], deps=[], cfg=cfg,
                           is_workspace_member=True))

    for member in members:
        if re.fullmatch(r"crates/[a-z0-9-]+", member) is None:
            raise ValueError("Unsupported workspace member")
        name = Path(member).name.replace("-", "_")
        src = ROOT / member / "src"
        for path in sorted(src.rglob("*.rs")):
            if path.resolve(strict=True) != path or not path.is_file():
                raise ValueError(f"Unexpected source type {path}")
            dest = source / path.relative_to(ROOT)
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(path.read_bytes())
            files += 1
        base = source / member / "src"
        add(name, base / "lib.rs")
        for binary in [base / "main.rs", *sorted((base / "bin").glob("*.rs"))]:
            if binary.exists():
                add(name + "_" + binary.stem.replace("-", "_"), binary)
        # The retired Win32 preview and the non-Windows test have no Windows module edge.
        # Parse them separately as auxiliary source, without introducing a product caller.
        if name == "nevrotick_ui":
            # Keep the auxiliary root beside lib.rs. A nested crate root would
            # detach the entire slint_host directory from its owning crate.
            auxiliary = base / "codeql_auxiliary.rs"
            with auxiliary.open("x") as module:
                if (base / "native.rs").is_file():
                    module.write("mod native;\n")
                if (base / "slint_host/update_workflow_tests.rs").is_file():
                    module.write('#[path = "slint_host/update_workflow_tests.rs"] mod portable_tests;\n')
            add("aux_ui", auxiliary)
        variant: str
        for variant in ("healthy", "faulty", "regression", *CONTROLS):
            directory: Path = source / variant / member / "src"
            key: str
            spec: Fixture
            for key, spec in fixtures.items():
                if "crates/" + key.split("/")[0] != member:
                    continue
                if variant == "regression" and "crates/" + key not in REGRESSIONS:
                    continue
                if variant in CONTROLS and "crates/" + key not in CONTROLS[variant]:
                    continue
                if not FIXTURE_PATH.fullmatch(key):
                    raise ValueError(f"Invalid fixture path {key}")
                relative: str = "crates/" + key
                if not (source / relative).is_file():
                    raise ValueError(f"Missing source {relative}")
                dest = source / variant / relative
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_text(render_control(key, spec, variant))
                if variant == "healthy":
                    rule: str
                    for rule in spec["sites"]:
                        if (rule, relative) in captured or not re.fullmatch(r"[A-Za-z0-9_-]+", rule):
                            raise ValueError(f"Invalid or duplicate rule {rule}")
                        captured.add((rule, relative))
            if not directory.exists():
                continue
            wire_modules(directory)
            add(name, directory / "lib.rs")
            for binary in sorted((directory / "bin").glob("*.rs")):
                add(name + "_" + binary.stem.replace("-", "_"), binary)
    if not all((rule, path) in captured for path, rules in REGRESSIONS.items() for rule in rules):
        raise ValueError("Missing regression control site")
    if captured != set(ORACLES):
        raise ValueError("Named sites and independent semantic oracles disagree")
    if any(ORACLES[rule, path][1] != faults.crossed
           for path, rules in REGRESSIONS.items() for rule, faults in rules.items()):
        raise ValueError("Original crossed diagnostics and semantic oracles disagree")
    if not all((rule, path) in captured for paths in CONTROLS.values()
               for path, rules in paths.items() for rule in rules):
        raise ValueError("Missing semantic control site")
    (source / "units.rs").write_text(DURATION)
    add("units", source / "units.rs")
    manifest = dict(crates=crates, sysroot=str(sysroot),
                    sysroot_src=str(sysroot / "lib/rustlib/src/rust/library"))
    (source / "rust-project.json").write_text(json.dumps(manifest))
    print(f"Projected {files} source files from {len(members)} members, {len(captured)} named sites.")
    return captured


def check_inputs(source: Path, database: Path) -> None:
    """Require exact bytes in the source archive, separately from semantic selection."""
    with ZipFile(database / "src.zip") as archive:
        files = sorted(source.rglob("*.rs"))
        for path in files:
            entry = archive.getinfo(path.as_posix().lstrip("/"))
            if entry.file_size != path.stat().st_size or archive.read(entry) != path.read_bytes():
                raise ValueError(f"Archived source differs at {path.relative_to(source)}")
        print(f"Verified {len(files)} archived source and control files.")


class RetirementUnconfirmed(RuntimeError):
    """The command's process group may still own scratch resources."""


class CommandCustody:
    """Keep the scratch owner's one in-flight command and original failures."""

    def __init__(self) -> None:
        self.pending: bool = False
        self.command_failure: BaseException | None = None
        self.retirement_failure: BaseException | None = None


def retire(process: subprocess.Popen[bytes]) -> None:
    """Signal only while the unreaped session leader reserves its identity."""
    deadline: float = time.monotonic() + RETIRE_TIMEOUT
    if signal.getsignal(signal.SIGCHLD) != signal.SIG_DFL or process.returncode is not None:
        raise RetirementUnconfirmed("command leader is not exclusively waitable")
    try:
        os.waitid(os.P_PID, process.pid, os.WEXITED | os.WNOWAIT | os.WNOHANG)
    except OSError as error:
        raise RetirementUnconfirmed("command leader custody could not be confirmed") from error
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    except OSError as error:
        raise RetirementUnconfirmed("command group termination failed") from error
    try:
        process.wait(timeout=max(0, deadline - time.monotonic()))
        # After reaping, only probe the group; never signal a potentially reused ID.
        while True:
            try:
                os.killpg(process.pid, 0)
            except ProcessLookupError:
                return
            if time.monotonic() >= deadline:
                raise RetirementUnconfirmed("command group retirement timed out")
            time.sleep(0.02)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise RetirementUnconfirmed("command group retirement could not be confirmed") from error


def run_command(command: list[str | Path], *, custody: CommandCustody, timeout: float,
                env: dict[str, str] | None = None, capture: bool = False) -> bytes:
    """Run one Linux command and confirm retirement before releasing its scratch custody."""
    if custody.pending:
        raise RetirementUnconfirmed("an earlier command still owns scratch")
    if signal.getsignal(signal.SIGCHLD) != signal.SIG_DFL:
        raise RuntimeError("command requires the default waitable-child disposition")
    custody.command_failure = None
    custody.retirement_failure = None
    capture_failure: BaseException | None = None
    output: BinaryIO = tempfile.TemporaryFile()
    try:
        process: subprocess.Popen[bytes] | None = None
        # A launch can be interrupted before it returns an owned process identity.
        # Keep custody until retire() confirms the entire original process group.
        custody.pending = True
        try:
            process = subprocess.Popen(
                command, env=env, stdout=output if capture else None, start_new_session=True)
            deadline: float = time.monotonic() + timeout
            # WNOWAIT reserves the leader PID until the group has been signalled.
            status: os.waitid_result | None
            while True:
                if time.monotonic() >= deadline:
                    raise subprocess.TimeoutExpired(command, timeout)
                status = os.waitid(os.P_PID, process.pid, os.WEXITED | os.WNOWAIT | os.WNOHANG)
                if time.monotonic() >= deadline:
                    raise subprocess.TimeoutExpired(command, timeout)
                if status is not None:
                    break
                time.sleep(0.02)
            returncode: int = status.si_status if status.si_code == os.CLD_EXITED else -status.si_status
            if returncode:
                raise subprocess.CalledProcessError(returncode, command)
        except BaseException as primary:
            custody.command_failure = primary
            if process is None:
                # The launcher did not return custody. No numeric process ID
                # can be safely used to settle a possibly started command.
                raise RetirementUnconfirmed("command launch ownership could not be confirmed") from primary
            raise
        finally:
            if process is not None:
                # The command failure is already recorded. Retire the owned
                # group before doing any exception observation or annotation.
                try:
                    retire(process)
                except BaseException as cleanup_error:
                    custody.retirement_failure = cleanup_error
                    error: RetirementUnconfirmed
                    if isinstance(cleanup_error, RetirementUnconfirmed):
                        error = cleanup_error
                    else:
                        error = RetirementUnconfirmed("command retirement was interrupted")
                    primary: BaseException | None = custody.command_failure
                    if primary is not None:
                        secondary: BaseException = cleanup_error.__cause__ or cleanup_error
                        error.add_note(f"Retirement failure: {type(secondary).__name__}")
                        raise error from primary
                    if error is cleanup_error:
                        raise
                    raise error from cleanup_error
                else:
                    custody.pending = False
        output.seek(0)
        return output.read() if capture else b""
    except BaseException as failure:
        capture_failure = failure
        raise
    finally:
        # The propagating failure was recorded before capture release.
        # A secondary close failure is attached to that original outcome.
        try:
            output.close()
        except BaseException as error:
            if capture_failure is None:
                raise
            capture_failure.add_note(f"Command capture close failed: {type(error).__name__}")


def read_rows(database: Path, custody: CommandCustody) -> list[Row]:
    """Verify one complete BQRS table per query before interpreting any rows."""
    outputs = database / "results/nevrotick/rust-correctness/queries"
    expected = {p.stem for p in (PACK / "queries").glob("*.ql")}
    if not expected or {p.stem for p in outputs.glob("*.bqrs")} != expected:
        raise ValueError("Missing or unexpected query results")
    rows: list[Row] = []
    for name in sorted(expected):
        result = outputs / (name + ".bqrs")
        info = json.loads(run_command(
            [CODEQL, "bqrs", "info", "--format=json", result], custody=custody, timeout=30, capture=True))
        table, = info["result-sets"]
        count = table["rows"]
        if table["name"] != "#select" or type(count) is not int or not 0 <= count <= 4096:
            raise ValueError(f"Unexpected table or size for {name}")
        if result.stat().st_size > 4 * 1024 * 1024:
            raise ValueError(f"Oversized results for {name}")
        data = json.loads(run_command(
            [CODEQL, "bqrs", "decode", "--format=json", result], custody=custody, timeout=30, capture=True))
        values = data["#select"]["tuples"]
        if len(values) != count:
            raise ValueError(f"Incomplete decode for {name}")
        for fields in values:
            if (not isinstance(fields, list) or len(fields) != 6 or
                    any(type(fields[i]) is not int or fields[i] < 1 for i in (2, 3)) or
                    any(not isinstance(fields[i], str) or not 0 < len(fields[i]) <= 512
                        for i in (0, 1, 4, 5))):
                raise ValueError(f"Malformed evidence from {name}")
            if (name == "MemberProjection") != (fields[0] == "member-file"):
                raise ValueError(f"Misclassified file inventory from {name}")
            rows.append(Row(*fields))
        print(f"{name} = {count} rows")
    return rows


def check_member_projection(source: Path, rows: list[Row]) -> list[Row]:
    """Require exactly one inventory row per Engine and Core file, separate from findings."""
    expected: dict[str, set[str]] = {
        label: {path.relative_to(source).as_posix()
                for path in (source / "crates" / member / "src").rglob("*.rs")}
        for label, member in (("Engine", "nevrotick-engine"), ("Core", "time-core"))
    }
    observed: dict[str, tuple[int, int]] = {}
    evidence: list[Row] = []
    for row in rows:
        if row.rule != "member-file":
            evidence.append(row)
            continue
        if row.path in observed:
            raise ValueError(f"Duplicate projected file {row.path}")
        if not all(re.fullmatch(r"0|[1-9][0-9]{0,8}", value) for value in (row.expected, row.actual)):
            raise ValueError(f"Invalid file counts for {row.path}")
        observed[row.path] = (int(row.expected), int(row.actual))
    files = set().union(*expected.values())
    if not all(expected.values()) or observed.keys() != files:
        raise ValueError(f"Engine or Core inventory changed. Missing {sorted(files - observed.keys())}. "
                         f"Extra {sorted(observed.keys() - files)}.")
    for label, paths in expected.items():
        with_bodies = sum(observed[path][0] > 0 for path in paths)
        with_counts = sum(observed[path][1] > 0 for path in paths)
        print(f"{label} projection: {len(paths)} source files, {with_bodies} with function bodies, "
              f"{with_counts} with duration getter spellings. Runtime coverage is unmeasured.")
    return evidence


def verify(sites: set[Site], rows: list[Row],
           oracles: SemanticOracles | None = None) -> None:
    """Reject changed roles, missed mutations, disappearing sites and duplicate matches."""
    expected: Counter[Site] = Counter((rule, prefix + path) for rule, path in sites
                                    for prefix in ("", "healthy/", "faulty/"))
    expected.update((rule, "regression/" + path) for rule, path in sites if path in REGRESSIONS)
    expected.update((rule, variant + "/" + path) for variant, paths in CONTROLS.items()
                    for rule, path in sites if path in paths)
    seen: Counter[Site] = Counter()
    units: Counter[tuple[int, str, str]] = Counter()
    mixed: Counter[tuple[int, str, str]] = Counter()
    repeated: Counter[tuple[int, str, str]] = Counter()
    comparisons: Counter[tuple[int, str, str]] = Counter()
    getters: Counter[tuple[str, str, str]] = Counter()
    truth: SemanticOracles = ORACLES if oracles is None else oracles
    problems: list[str] = [] if sites <= truth.keys() else ["Missing independent semantic oracle"]
    row: Row
    variant: str
    remainder: str
    healthy: str
    faulty: str
    for row in rows:
        if row.rule == "duration-unit" and row.path == "units.rs":
            units[row.line, row.expected, row.actual] += 1
            continue
        if row.rule == "duration-arithmetic" and row.path == "units.rs":
            mixed[row.line, row.expected, row.actual] += 1
            continue
        if row.rule == "repeated-operand" and row.path == "units.rs":
            repeated[row.line, row.expected, row.actual] += 1
            continue
        if row.rule == "compared-pair" and row.path == "units.rs":
            comparisons[row.line, row.expected, row.actual] += 1
            continue
        if row.rule == "getter-field" and row.path.startswith("faulty/"):
            getters[row.path, row.expected, row.actual] += 1
            continue
        message: str
        if row.rule not in ("duration-unit", "duration-arithmetic", "getter-field",
                            "repeated-operand", "compared-pair"):
            seen[row.rule, row.path] += 1
            variant, _, remainder = row.path.partition("/")
            relative: str = remainder if variant in ("healthy", "faulty", "regression", *CONTROLS) else row.path
            semantic: SemanticPair | None = truth.get((row.rule, relative))
            if semantic is None:
                problems.append(f"Unknown semantic site {row.rule} in {relative}")
                continue
            healthy, faulty = semantic
            wanted: str = faulty if variant == "faulty" else healthy
            faults: Faults | None = REGRESSIONS.get(relative, {}).get(row.rule)
            if faults and variant == "regression":
                wanted = faults.regression
            if variant in CONTROLS:
                wanted = CONTROLS[variant].get(relative, {}).get(row.rule, healthy)
            if row.expected == healthy and row.actual == wanted:
                continue
            # The query always declares the healthy role, even on a deliberately faulty input.
            differences: list[str] = []
            if row.expected != healthy:
                differences.append(f"query column expected {healthy!r}, got {row.expected!r}")
            if row.actual != wanted:
                differences.append(f"expected {wanted!r}, observed {row.actual!r}")
            message = f"{row.rule} {'. '.join(differences)}"
        elif row.rule == "repeated-operand":
            message = f"{row.rule} uses the same immutable variable twice with {row.actual!r}"
        elif row.rule == "compared-pair":
            message = f"{row.rule} {row.actual} after ordering both operands consistently"
        elif row.rule == "duration-arithmetic":
            message = f"{row.rule} combines {row.expected!r} and {row.actual!r} without scaling"
        else:
            message = f"{row.rule} expected {row.expected!r}, observed {row.actual!r}"
        problems.append(f"{row.path}:{row.line}:{row.column} {message}")
        if os.environ.get("GITHUB_ACTIONS") == "true" and re.fullmatch(r"crates/[a-z0-9_./-]+", row.path):
            safe: str = message.replace("%", "%25").replace("\n", " ").replace("\r", " ")
            print(f"::error file={row.path},line={row.line},col={row.column}::{safe}")
    if not expected or seen != expected:
        problems.append(f"Selection changed. Missing {expected - seen!r}. Extra {seen - expected!r}.")
    if getters != Counter(GETTERS):
        problems.append(f"Getter controls changed. Observed {getters!r}")
    if units != Counter(UNITS):
        problems.append(f"Duration controls changed. Observed {units!r}")
    if mixed != Counter(MIXED):
        problems.append(f"Mixed duration controls changed. Observed {mixed!r}")
    if repeated != Counter(REPEATED):
        problems.append(f"Repeated operand controls changed. Observed {repeated!r}")
    if comparisons != Counter(COMPARISONS):
        problems.append(f"Comparison controls changed. Observed {comparisons!r}")
    if problems:
        issue: str
        for issue in problems[:100]:
            print("FAIL " + ascii(issue), file=sys.stderr)
        raise ValueError(f"{len(problems)} mismatches or incomplete controls")
    regressions: int = sum(rule in REGRESSIONS.get(path, {}) for rule, path in sites)
    controls: int = sum((rule, path) in sites for paths in CONTROLS.values()
                        for path, rules in paths.items() for rule in rules)
    summary: str = (f"PASS {len(sites)} source sites, {len(sites)} healthy and {len(sites)} faulty controls, "
               f"plus {regressions} targeted regression cases and {controls} semantic controls. "
               f"The general checks found only the {len(UNITS)} duration constructor, "
               f"{len(MIXED)} arithmetic, {len(REPEATED)} repeated operand, {len(COMPARISONS)} comparison "
               f"and {len(GETTERS)} getter controls.")
    print(summary)


def run(work: Path, custody: CommandCustody) -> None:
    """Run a fresh, offline source projection, then evaluate only this pack."""
    if json.loads(subprocess.check_output([CODEQL, "version", "--format=json"], timeout=20))["version"] != "2.27.3":
        raise ValueError("This pack requires the pinned 2.27.3 Rust bundle")
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True, timeout=10).strip())
    if not (sysroot / "lib/rustlib/src/rust/library/core/src/lib.rs").is_file():
        raise ValueError("rust-src is required")
    source = work / "source"
    source.mkdir()
    database = work / "database"
    sites = project(source, sysroot)
    # No Cargo project or proc-macro dependencies. Do not expose rustup to the extractor.
    env = {"PATH": f"{sysroot}/bin:/usr/bin:/bin", "HOME": str(work), "LANG": "C.UTF-8",
           "CARGO_NET_OFFLINE": "true", "RAYON_NUM_THREADS": "2"}
    limits = ["--threads=2", "--ram=5000"]
    run_command([CODEQL, "database", "create", database, "--language=rust", "--build-mode=none",
                 f"--source-root={source}", *limits], custody=custody, env=env, timeout=CREATE_TIMEOUT)
    check_inputs(source, database)
    run_command([CODEQL, "database", "run-queries", *limits, database, PACK / "queries"],
                custody=custody, env=env, timeout=QUERY_TIMEOUT)
    verify(sites, check_member_projection(source, read_rows(database, custody)))


def main() -> None:
    """Keep scratch under explicit custody until command retirement is confirmed."""
    custody: CommandCustody = CommandCustody()
    scratch: Path = Path(tempfile.mkdtemp(prefix="nevrotick-correctness-"))
    primary: BaseException | None = None
    try:
        run(scratch, custody)
        if custody.pending:
            raise RetirementUnconfirmed("command retirement remained unconfirmed")
    except BaseException as error:
        primary = error
        if isinstance(error, RetirementUnconfirmed):
            custody.pending = True
            error.add_note(f"Scratch retained at {scratch}")
            raise
        if custody.pending:
            unresolved: RetirementUnconfirmed
            if isinstance(custody.retirement_failure, RetirementUnconfirmed):
                unresolved = custody.retirement_failure
            else:
                unresolved = RetirementUnconfirmed("command retirement remained unconfirmed")
                if custody.retirement_failure is not None:
                    unresolved.add_note(f"Retirement failure: {type(custody.retirement_failure).__name__}")
            unresolved.add_note(f"Retirement observation interrupted: {type(error).__name__}")
            unresolved.add_note(f"Scratch retained at {scratch}")
            first: BaseException = custody.command_failure if custody.command_failure is not None else error
            raise unresolved from first
        raise
    finally:
        # Exception formatting or later cleanup can itself be interrupted.
        # Only the retained command-custody state can authorize scratch removal.
        if not custody.pending:
            try:
                shutil.rmtree(scratch)
            except OSError:
                if primary is None:
                    raise
                primary.add_note(f"Scratch cleanup failed at {scratch}")


if __name__ == "__main__":
    main()
