#!/usr/bin/env python3
"""Check real Rust source roles and paired syntax controls using the pinned Rust bundle."""
from __future__ import annotations

from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib
from typing import NamedTuple, NotRequired, TypedDict
from zipfile import ZipFile

# The workflow enters the freshly verified bundle directory before starting Python.
CODEQL = "./codeql/codeql"
PACK = Path(__file__).resolve().parent
ROOT = PACK.parents[1]
MARKER = re.compile(r"\{\{([^{}\n]+?)=>([^{}\n]+?)\}\}")
DURATION = """use std::time::Duration;
fn units(d: Duration) -> Result<(), std::num::TryFromIntError> {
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
    Ok(())
}
"""
UNITS = {(3, "millis", "secs"), (4, "nanos", "micros"), (6, "micros", "nanos")}
GETTERS = {
    ("faulty/crates/nevrotick-ui/src/model.rs", "label", "host"),
    ("faulty/crates/nevrotick-ui/src/model.rs", "host", "label"),
    ("faulty/crates/windows-platform-native/src/clock_coordinates.rs", "qpc_before", "qpc_after"),
    ("faulty/crates/windows-platform-native/src/clock_coordinates.rs", "qpc_after", "qpc_before"),
}
Site = tuple[str, str]


class Fixture(TypedDict):
    """Source template and its named sites, with optional edits to the healthy rendering."""

    source: str
    sites: list[str]
    regression: NotRequired[list[list[str]]]


class Faults(NamedTuple):
    """Keep a crossed value distinguishable from an unsupported expression."""

    crossed: str
    regression: str


REGRESSIONS = {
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
    index = 2 if variant == "faulty" else 1
    rendered, count = MARKER.subn(lambda match: match[index], spec["source"])
    if not count or count != len(spec["sites"]) or "{{" in rendered or "}}" in rendered:
        raise ValueError(f"Missing fixture changes in {key}")
    if variant == "regression":
        edits = spec.get("regression")
        if not edits:
            raise ValueError(f"Missing regression substitutions in {key}")
        for before, after in edits:
            if not before or rendered.count(before) != 1 or before == after:
                raise ValueError(f"Invalid regression substitution in {key}")
            rendered = rendered.replace(before, after)
    return rendered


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
        for variant in ("healthy", "faulty", "regression"):
            directory = source / variant / member / "src"
            modules = []
            for key, spec in fixtures.items():
                if "crates/" + key.split("/")[0] != member:
                    continue
                if variant == "regression" and "crates/" + key not in REGRESSIONS:
                    continue
                if not re.fullmatch(r"[a-z0-9-]+/src/[a-z_]+\.rs", key):
                    raise ValueError(f"Invalid fixture path {key}")
                relative = "crates/" + key
                if not (source / relative).is_file():
                    raise ValueError(f"Missing source {relative}")
                directory.mkdir(parents=True, exist_ok=True)
                dest = directory / Path(key).name
                dest.write_text(render_control(key, spec, variant))
                if dest.name != "lib.rs":
                    modules.append(f"mod {dest.stem};\n")
                if variant == "healthy":
                    for rule in spec["sites"]:
                        if (rule, relative) in captured or not re.fullmatch(r"[A-Za-z0-9_-]+", rule):
                            raise ValueError(f"Invalid or duplicate rule {rule}")
                        captured.add((rule, relative))
            if not directory.exists():
                continue
            root = directory / "lib.rs"
            with root.open("a") as stream:
                stream.writelines(modules)
            add(name, root)
    if not all((rule, path) in captured for path, rules in REGRESSIONS.items() for rule in rules):
        raise ValueError("Missing regression control site")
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


def read_rows(database: Path) -> list[Row]:
    """Verify one complete BQRS table per query before interpreting any rows."""
    outputs = database / "results/nevrotick/rust-correctness/queries"
    expected = {p.stem for p in (PACK / "queries").glob("*.ql")}
    if not expected or {p.stem for p in outputs.glob("*.bqrs")} != expected:
        raise ValueError("Missing or unexpected query results")
    rows: list[Row] = []
    for name in sorted(expected):
        result = outputs / (name + ".bqrs")
        info = json.loads(subprocess.check_output(
            [CODEQL, "bqrs", "info", "--format=json", result], timeout=30))
        table, = info["result-sets"]
        count = table["rows"]
        if table["name"] != "#select" or type(count) is not int or not 0 <= count <= 4096:
            raise ValueError(f"Unexpected table or size for {name}")
        if result.stat().st_size > 4 * 1024 * 1024:
            raise ValueError(f"Oversized results for {name}")
        data = json.loads(subprocess.check_output(
            [CODEQL, "bqrs", "decode", "--format=json", result], timeout=30))
        values = data["#select"]["tuples"]
        if len(values) != count:
            raise ValueError(f"Incomplete decode for {name}")
        for fields in values:
            if (not isinstance(fields, list) or len(fields) != 6 or
                    any(type(fields[i]) is not int or fields[i] < 1 for i in (2, 3)) or
                    any(not isinstance(fields[i], str) or not 0 < len(fields[i]) <= 512
                        for i in (0, 1, 4, 5))):
                raise ValueError(f"Malformed evidence from {name}")
            rows.append(Row(*fields))
        print(f"{name} = {count} rows")
    return rows


def verify(sites: set[Site], rows: list[Row]) -> None:
    """Reject changed roles, missed mutations, disappearing sites and duplicate matches."""
    expected = Counter((rule, prefix + path) for rule, path in sites
                       for prefix in ("", "healthy/", "faulty/"))
    expected.update((rule, "regression/" + path) for rule, path in sites if path in REGRESSIONS)
    seen: Counter[Site] = Counter()
    units: Counter[tuple[int, str, str]] = Counter()
    getters: Counter[tuple[str, str, str]] = Counter()
    contracts: dict[Site, str] = {}
    problems = []
    for row in rows:
        if row.rule == "duration-unit" and row.path == "units.rs":
            units[row.line, row.expected, row.actual] += 1
            continue
        if row.rule == "getter-field" and row.path.startswith("faulty/"):
            getters[row.path, row.expected, row.actual] += 1
            continue
        if row.rule not in ("duration-unit", "getter-field"):
            seen[row.rule, row.path] += 1
            variant, _, remainder = row.path.partition("/")
            relative = remainder if variant in ("healthy", "faulty", "regression") else row.path
            reference = contracts.setdefault((row.rule, relative), row.expected)
            if reference != row.expected:
                problems.append(f"Changed expectation across variants for {row.rule} in {relative}")
            faults = REGRESSIONS.get(relative, {}).get(row.rule)
            if faults and variant in ("faulty", "regression"):
                wanted = faults.crossed if variant == "faulty" else faults.regression
                if row.actual != wanted or row.actual == row.expected:
                    problems.append(f"{row.path} {row.rule} must differ from {row.expected!r} "
                                    f"with {wanted!r}, observed {row.actual!r}")
                continue
            if (row.expected != row.actual) == (variant == "faulty"):
                continue
        message = f"{row.rule} expected {row.expected!r}, observed {row.actual!r}"
        problems.append(f"{row.path}:{row.line}:{row.column} {message}")
        if os.environ.get("GITHUB_ACTIONS") == "true" and re.fullmatch(r"crates/[a-z0-9_./-]+", row.path):
            safe = message.replace("%", "%25").replace("\n", " ").replace("\r", " ")
            print(f"::error file={row.path},line={row.line},col={row.column}::{safe}")
    if not expected or seen != expected:
        problems.append(f"Selection changed. Missing {expected - seen!r}. Extra {seen - expected!r}.")
    if getters != Counter(GETTERS):
        problems.append(f"Getter controls changed. Observed {getters!r}")
    if units != Counter(UNITS):
        problems.append(f"Duration controls changed. Observed {units!r}")
    if problems:
        for issue in problems[:100]:
            print("FAIL " + ascii(issue), file=sys.stderr)
        raise ValueError(f"{len(problems)} mismatches or incomplete controls")
    regressions = sum(rule in REGRESSIONS.get(path, {}) for rule, path in sites)
    summary = (f"PASS {len(sites)} source sites, {len(sites)} healthy and {len(sites)} faulty controls, "
               f"plus {regressions} targeted regression cases. "
               "The two general checks found only the three duration and four getter controls.")
    print(summary)


def run(work: Path) -> None:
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
    subprocess.run([CODEQL, "database", "create", database, "--language=rust", "--build-mode=none",
                    f"--source-root={source}", *limits], env=env, timeout=600, check=True)
    check_inputs(source, database)
    subprocess.run([CODEQL, "database", "run-queries", *limits, database, PACK / "queries"],
                   env=env, timeout=900, check=True)
    verify(sites, read_rows(database))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="nevrotick-correctness-") as scratch:
        run(Path(scratch))
