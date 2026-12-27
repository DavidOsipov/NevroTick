#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-only
"""Run the facade timing writer and its real Python reader on a portable fixture."""
from __future__ import annotations

import argparse
from importlib.machinery import ModuleSpec
from importlib.util import module_from_spec, spec_from_file_location
import json
import os
from pathlib import Path
import re
import stat
import sys
from tempfile import TemporaryDirectory
from types import ModuleType

ROOT: Path = Path(__file__).resolve().parents[1]
FACADE: str = "tools/windows-sandbox/engine-facade-consumer.rs"
READER: str = "tools/windows-sandbox/timing_reference_trial.py"
CONTROL: str = "scripts/tests/test_timing_reference_trial.py"
CASES: set[str] = {
    "timing_rows::tests::accepted_joined_pair_writes_all_six_timing_rows",
    "timing_rows::tests::catalogue_interruption_preserves_independent_cleanup",
    "timing_rows::tests::catalogue_reads_require_their_own_unmapped_intervals",
    "timing_rows::tests::filetime_refusals_report_the_original_cause_without_timing_rows",
    "timing_rows::tests::unclassified_pairs_write_no_timing_rows",
}


def read_file(path: Path, limit: int) -> bytes:
    """Read one bounded ordinary file without following a substituted final link."""
    descriptor: int = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(descriptor, "rb") as stream:
        if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
            raise ValueError(f"Expected an ordinary file: {path}")
        data: bytes = stream.read(limit + 1)
        if not 0 < len(data) <= limit:
            raise ValueError(f"Input exceeds the selected byte bound: {path}")
        return data


def load_module(name: str, path: Path) -> ModuleType:
    """Load one exact repository-owned module by path."""
    spec: ModuleSpec | None = spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"Required module is unavailable: {path}")
    module: ModuleType = module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main() -> int:
    """Retain evidence only after actual write, decode and equal-port refusal."""
    parser: argparse.ArgumentParser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--toolchain-dir", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    args: argparse.Namespace = parser.parse_args()
    product: ModuleType = load_module("timing_writer_product", ROOT / "scripts/verify.py")
    env: ModuleType = product.ENV
    inputs: tuple[str, ...] = tuple(dict.fromkeys((
        FACADE, READER, CONTROL, "scripts/verify-timing-writer.py",
        *product.CHECKER_FILES, "policy/tool-manifest.json", "rust-toolchain.toml",
    )))
    report: dict[str, object] = {"status": "incomplete", "scope": "portable timing writer and reader",
                                 "native_windows_execution": False, "commands": []}
    destination: Path | None = None
    try:
        if sys.flags.optimize or env.overridden_names(os.environ):
            raise ValueError("Ambient compiler override or optimized Python.")
        toolchain: Path = args.toolchain_dir.resolve(strict=True)
        requested: Path = args.output_dir
        if (not requested.is_absolute() or requested.parent.resolve(strict=True) != requested.parent
                or requested.is_relative_to(ROOT) or requested.is_relative_to(Path("/mnt"))):
            raise ValueError("Select a fresh canonical external Linux output directory.")
        requested.mkdir(mode=0o700)
        destination = requested
        hashes: dict[str, str] = {name: product.sha256(ROOT / name) for name in inputs}
        fixture: ModuleType = load_module("timing_writer_fixture", ROOT / CONTROL)
        tools: dict[str, str] = product.admit_tools(ROOT, toolchain, None, "windows")
        facade_bytes: bytes = read_file(ROOT / FACADE, 128 * 1024)
        projection: bytes = fixture.portable_writer_source(facade_bytes)
        projection_path: Path = destination / "projection.rs"
        projection_path.write_bytes(projection)
        report.update(source_sha256=hashes, tools_sha256=tools,
                      projection_sha256=product.sha256(projection_path))

        with TemporaryDirectory(dir=destination) as directory:
            work: Path = Path(directory)
            (work / "fixture").mkdir()
            source: Path = work / "source"
            source.mkdir()
            (source / "projection.rs").write_bytes(projection)
            records: list[dict[str, object]] = []
            report["commands"] = records

            def run(label: str, command: list[str]) -> str:
                """Run a fixed compiler or fixture command inside the existing limits."""
                wrapped: list[str] = env.sandbox_command(toolchain, work, command)
                separator: int = wrapped.index("--")
                mount: str = product.PRODUCT_SOURCE_MOUNT
                wrapped[separator:separator] = ["--ro-bind", str(source), mount,
                                                "--ro-bind", str(source), "/work/source"]
                if label == "writer":
                    separator = wrapped.index("--")
                    wrapped[separator:separator] = ["--setenv", "NEVROTICK_TIMING_FIXTURE", "1"]
                result: dict[str, object] = env.run(wrapped, cwd=ROOT, timeout=15, max_output=65_536)
                records.append({"label": label, **result})
                return env.require_ok(result)

            product.boundary_control(run)
            policy: dict[str, object] = json.loads(read_file(ROOT / "policy/tool-manifest.json", 128 * 1024))
            env.require_admitted_compiler(policy["rust"]["channel"], run("compiler", ["rustc", "-vV"]), policy)
            binary: str = "/work/timing-writer"
            run("compile", ["rustc", "--test", "--edition=2024", "--target", product.HOST_TARGET,
                            product.PRODUCT_SOURCE_MOUNT + "/projection.rs", "-o", binary])
            output: str = run("writer", [binary, "--test-threads=1", "--color=never"])
            passed: list[str] = re.findall(r"(?m)^test (\S+) \.\.\. ok$", output)
            if (len(passed) != len(CASES) or set(passed) != CASES
                    or f"{len(CASES)} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;" not in output):
                raise ValueError("Rust execution differs from the exact writer test roster.")
            rows: bytes = read_file(work / "timing-writer-stdout.txt", 4096)
            fixture.check_portable_writer_output(rows)
            (destination / "rust-timing-rows.txt").write_bytes(rows)
            report.update(rows_sha256=product.sha256(destination / "rust-timing-rows.txt"), tests=passed)

        if ({name: product.sha256(ROOT / name) for name in inputs} != hashes
                or product.admit_tools(ROOT, toolchain, None, "windows") != tools):
            raise ValueError("Source or tool identities changed during execution.")
        report["status"] = "passed"
    except (AssertionError, OSError, RuntimeError, ValueError) as error:
        report["error"] = str(error)
        print(str(error), file=sys.stderr)
    finally:
        if destination is not None:
            (destination / "verification.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{str(report['status']).upper()} — portable timing writer and reader")
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
