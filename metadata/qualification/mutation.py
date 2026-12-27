"""Qualify the complete default Cosmic Ray inventory on isolated metadata copies.

Run with the admitted, hash-pinned Cosmic Ray interpreter. This adapter uses the
vendor's unchanged enumeration and mutation implementations; no operator, source
line, function or generated mutant is filtered. Timeout/import/syntax failures
are reported separately and never become kills. A context map chooses tests
which reached the mutated line (or its containing function); unmatched scope
and callable, module or class declarations fall back to the complete suite
unless an independent selector covers the changed value. Unchanged survivors
are not exclusions.
"""

from __future__ import annotations

import argparse
import ast
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed
import difflib
import hashlib
import importlib.machinery
import importlib.metadata
import importlib.util
import io
import json
import math
import os
from pathlib import Path
import queue
import shutil
import signal
import stat
import subprocess
import sys
import time
import tokenize
from types import ModuleType
from typing import TYPE_CHECKING, Any, Literal, NamedTuple, Never, TypeGuard


ROOT = Path(__file__).resolve().parents[2]
RUNNER = Path(__file__).with_name("mutation_runner.py")
TOOL_VERSION = "8.7.0"
CATALOGUE = "docs/supporting-reviews/windows-service-metadata-catalogue.md"
TABLE_TEST = (
    "test_text_policy.TextPolicyTests."
    "test_embedded_unicode_table_is_structural_and_matches_the_pinned_derivation"
)
ASCII_GUARD_TEST = (
    "test_text_policy.TextPolicyTests."
    "test_ascii_guard_partitions_through_both_admission_paths"
)
INPUT_FILES = {"metadata/product.toml", "Cargo.toml", "crates/nevrotick-ui/Cargo.toml",
               "crates/nevrotick-engine/Cargo.toml"}
TEST_SUPPORT_FILES = {"metadata/check_signed_event_resource.py", "metadata/event_resource_pe.py"}
MAX_CONTEXT_BINDING_BYTES = 1024 * 1024
MAX_CONTEXT_REPORT_BYTES = 128 * 1024 * 1024
MODEL_TESTS = ["test_field_coverage.ExpandedModelTests." + name for name in (
    "test_all_record_types_reject_ordinary_assignment_and_deletion",
    "test_all_record_types_have_fixed_attribute_layout",
    "test_complete_field_register_has_reviewed_shape_values_and_catalogue_binding",
)]
REGISTRY_TEST = "test_field_coverage.ExpandedModelTests.test_registry_rejects_duplicate_keys_at_import"
STORE_HISTORY_TEST = (
    "test_field_coverage.ExpandedFieldTests.test_store_history_is_not_an_active_source_requirement"
)
ANNOTATION_TEST = (
    "test_typing_contracts.AnnotationContractTests."
    "test_owned_annotations_are_resolved_and_public_interfaces_are_present"
)
CLI_ENTRYPOINT = "metadata/pipeline/__main__.py"
CLI_STARTUP_TEST = "test_cli_contracts.CliContractTests.test_script_and_import_entrypoint_roles"
CLI_STARTUP_ROLES = ("isolated metadata script", "metadata package import")
SOURCE_STAGE_TEST = "test_pipeline.MetadataCliTests.test_source_stage_is_the_default"
ACCOUNTING: Path = Path(__file__).resolve().with_name("mutation_accounting.py")


def digest(raw: bytes) -> str:
    return hashlib.sha256(raw).hexdigest()


if ACCOUNTING.is_symlink() or not ACCOUNTING.is_file():
    raise ValueError("Mutation accounting source is unavailable")
ACCOUNTING_SHA256: str = digest(ACCOUNTING.read_bytes())
if TYPE_CHECKING:
    from metadata.qualification import mutation_accounting as accounting
else:
    # -I excludes the script directory. Load only the sibling without adding
    # the adjacent typing.py to the search path or trusting sys.modules.
    spec: importlib.machinery.ModuleSpec | None = importlib.util.spec_from_file_location(
        "nevrotick_mutation_accounting", ACCOUNTING)
    if spec is None or spec.loader is None:
        raise ValueError("Mutation accounting loader is unavailable")
    if spec.cached and Path(spec.cached).exists():
        # -B prevents writes but permits stale timestamp-based bytecode reads.
        raise ValueError("Mutation accounting requires cache-free source")
    accounting: ModuleType = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(accounting)
    if accounting.__file__ != str(ACCOUNTING) or digest(ACCOUNTING.read_bytes()) != ACCOUNTING_SHA256:
        raise ValueError("Mutation accounting source changed during import")


CRITICAL_FILES: set[str] = set(accounting.CRITICAL_FILES)
SOURCE_MODULES: set[str] = CRITICAL_FILES | {"metadata/__init__.py", "metadata/pipeline/__init__.py"}
INCOMPLETE_FIXTURE_ANCHOR: accounting.Outcome = accounting.Outcome.FIXTURE
campaign_scores = accounting.campaign_scores
fixture_outcome_unresolved = accounting.fixture_outcome_unresolved


def write_json(path: Path, value: object) -> bytes:
    """Return the emitted bytes so a binding never reopens a replaceable pathname."""
    data: bytes = (json.dumps(value, indent=2, sort_keys=True) + "\n").encode("utf-8")
    path.write_bytes(data)
    return data


def snapshot(root: Path, names: list[str]) -> dict[str, bytes]:
    """Freeze exact named bytes, refusing links and files outside this checkout."""
    result: dict[str, bytes] = {}
    for name in names:
        path: Path = root / name
        if path.is_symlink() or not path.is_file() or path.resolve().is_relative_to(root) is False:
            raise ValueError("Nonregular or outside source: " + name)
        result[name] = path.read_bytes()
    return result


def manifest_paths(manifest: dict[str, object], role: str, expected: set[str]) -> list[str]:
    """Require the independently specified, duplicate-free path role."""
    names: object = manifest.get(role)
    if (type(names) is not list or len(names) != len(expected)
            or any(type(name) is not str for name in names) or set(names) != expected):
        raise ValueError("Manifest required scope mismatch: " + role)
    return names


class QualificationInputs(NamedTuple):
    """Keep the checked scope and threshold with the files frozen under that manifest."""
    sources: dict[str, bytes]
    measured: list[str]
    critical: list[str]
    minimum: int


def qualification_inputs(root: Path, manifest: object) -> QualificationInputs:
    """Validate the ordinary and mutation scope before freezing the input bytes."""
    if type(manifest) is not dict:
        raise ValueError("Invalid qualification manifest")
    measured: list[str] = manifest_paths(manifest, "source_modules", SOURCE_MODULES)
    critical: list[str] = manifest_paths(manifest, "critical_files", CRITICAL_FILES)
    inputs: list[str] = manifest_paths(manifest, "input_files", INPUT_FILES)
    support: list[str] = manifest_paths(manifest, "test_support_files", TEST_SUPPORT_FILES)
    minimum: object = manifest.get("minimum_adjusted_mutation_percent")
    if type(minimum) is not int or not 95 <= minimum <= 100:
        raise ValueError("The per-critical-file 95 percent minimum cannot be reduced")
    # The collector and frozen copy use the same ordinary-source inventory.
    helper: Path = Path(__file__).with_name("coverage.py")
    spec: importlib.machinery.ModuleSpec | None = importlib.util.spec_from_file_location(
        "nevrotick_metadata_coverage_scope", helper)
    if spec is None or spec.loader is None:
        raise ValueError("Coverage test-scope owner is unavailable")
    policy: ModuleType = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(policy)
    tests: list[str] = sorted(policy.ordinary_test_paths(root))
    sources: dict[str, bytes] = snapshot(root, measured + inputs + support + tests + [CATALOGUE])
    return QualificationInputs(sources, measured, critical, minimum)


def qualification_snapshot(root: Path, manifest: object) -> dict[str, bytes]:
    """Return just the frozen bytes for ordinary discovery and replay."""
    return qualification_inputs(root, manifest).sources


def functions(source: bytes) -> list[dict[str, Any]]:
    """Record every explicit function, including methods and nested helpers."""
    tree = ast.parse(source)
    result = []

    def visit(node: ast.AST, prefix: str = "") -> None:
        for child in ast.iter_child_nodes(node):
            if isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                name = prefix + child.name
                if isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    result.append({"name": name, "start": child.lineno, "end": child.end_lineno})
                visit(child, name + ".")
            else:
                visit(child, prefix)

    visit(tree)
    return result


def enumerate_mutants(source_root: Path, files: list[str]) -> tuple[list[dict[str, Any]], list[str]]:
    """Consume the pinned vendor's default inventory without replacement faults."""
    from cosmic_ray.commands.init import _all_work_items, _operators

    rows = []
    for work in _all_work_items([source_root / name for name in files], {}):
        item = work.mutations[0]
        name = item.module_path.relative_to(source_root).as_posix()
        identity = {
            "file": name,
            "operator": item.operator_name,
            "arguments": item.operator_args,
            "occurrence": item.occurrence,
            "start": list(item.start_pos),
            "end": list(item.end_pos),
            "definition": item.definition_name,
        }
        identity["id"] = digest(json.dumps(identity, sort_keys=True).encode())[:24]
        rows.append(identity)
    return rows, [name for name, _args, _operator in _operators({})]


def regions(source: bytes) -> list[dict[str, Any]]:
    """Expose module data, decorators and generated class behavior separately."""
    result = []
    for node in ast.parse(source).body:
        if isinstance(node, (ast.Assign, ast.AnnAssign, ast.ClassDef, ast.If)):
            label = type(node).__name__
            if isinstance(node, ast.ClassDef):
                label += ":" + node.name
            elif isinstance(node, ast.Assign):
                label += ":" + ",".join(ast.unparse(target) for target in node.targets)
            elif isinstance(node, ast.AnnAssign):
                label += ":" + ast.unparse(node.target)
            start = min([node.lineno] + [item.lineno for item in getattr(node, "decorator_list", [])])
            result.append({"region": label, "start": start, "end": node.end_lineno})
    return result


def annotation_spans(source: bytes) -> list[tuple[tuple[int, int], tuple[int, int]]]:
    """Locate authored annotation metadata for independent readback selection."""
    annotations = []
    for node in ast.walk(ast.parse(source)):
        if isinstance(node, ast.arg) and node.annotation:
            annotations.append(node.annotation)
        elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.returns:
            annotations.append(node.returns)
        elif isinstance(node, ast.AnnAssign):
            annotations.append(node.annotation)
    return [((node.lineno, node.col_offset), (node.end_lineno, node.end_col_offset))
            for node in annotations]


def copy_source(destination: Path, sources: dict[str, bytes]) -> None:
    destination.mkdir()
    for name, raw in sources.items():
        target = destination / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(raw)


def process(command: list[str], cwd: Path, timeout: float, log: Path) -> dict[str, object]:
    """Bound an owned process group, retaining its original output and exit."""
    started = time.monotonic()
    with log.open("wb") as output:
        child = subprocess.Popen(command, cwd=cwd, stdout=output, stderr=subprocess.STDOUT,
                                 start_new_session=True)
        timed_out = False
        try:
            code = child.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            os.killpg(child.pid, signal.SIGKILL)
            code = child.wait()
    return {"exit": code, "timeout": timed_out, "elapsed": time.monotonic() - started}


def execute_tests(python: Path, source: Path, names: list[str] | None,
                  directory: Path, timeout: float) -> dict[str, object]:
    directory.mkdir()
    report: Path = directory / "tests.json"
    command: list[str] = [str(python), "-I", "-B", str(RUNNER), "--root", str(source), "--report", str(report)]
    if names:
        selection: Path = directory / "selection.json"
        write_json(selection, names)
        command += ["--selection", str(selection)]
    result: dict[str, object] = process(command, source, timeout, directory / "tests.log")
    result["report"] = qualification_record(read_context_bytes(report)) if report.exists() else None
    result["command"] = command
    return result


def context_selection(row: dict[str, Any], contexts: dict[str, Any],
                      scopes: dict[str, list[dict[str, Any]]]) -> tuple[list[str] | None, str]:
    """Use measured line reachability, with whole-function/full-suite fallback."""
    name = row["file"]
    if row.get("annotation_only"):
        return [ANNOTATION_TEST], "independent-stdlib-authored-type-contract-readback"
    if any(first <= row["end"][0] and row["start"][0] <= last
           for first, last in contexts.get("declaration_spans", {}).get(name, ())):
        # Definition lines execute on import. A changed signature or default can
        # affect callers that never executed those lines or even the body.
        return None, "complete-suite-function-declaration"
    if name == "metadata/pipeline/fields.py":
        if row.get("definition") == "retained_store_field":
            return [STORE_HISTORY_TEST], "independent-store-history-delivery"
        if not row.get("definition"):
            return [*MODEL_TESTS, REGISTRY_TEST], "independent-field-registry-import-and-model"
    if any(low <= row["start"][0] <= high for low, high in contexts.get("record_spans", {}).get(name, [])):
        return MODEL_TESTS, "independent-record-immutability-layout-and-complete-registry-cohort"
    # The table is executed during import, before unittest test contexts exist.
    # Its independent complete digest/shape test is a direct assertion on every
    # one of its values. This choice is explicit and retained in each work item.
    if name.endswith("/text_policy.py") and contexts.get("unicode_table_span", [0, 0])[0] <= row["start"][0] <= contexts.get("unicode_table_span", [0, 0])[1]:
        return [TABLE_TEST], "independent-complete-unicode-table-integrity"
    if (name == "metadata/pipeline/text_policy.py" and row.get("definition") == "_forbidden"
            and row.get("arguments") == {}
            and (row.get("operator"), tuple(row["start"]), tuple(row["end"]))
            in contexts.get("ascii_guard_targets", ())):
        return [ASCII_GUARD_TEST], "independent-ascii-guard-partitions"
    containing_functions: list[dict[str, Any]] = [
        function for function in scopes[name]
        if function["start"] <= row["start"][0] <= function["end"]
    ]
    if not containing_functions:
        # Import-time observations do not identify every later consumer of a
        # module or class declaration, even when the declaration was measured.
        return None, "complete-suite-module-or-class-scope"
    files = contexts.get("files", {})
    lines = files.get(name, {})
    reached = set()
    for line in range(row["start"][0], row["end"][0] + 1):
        reached.update(lines.get(str(line), []))
    rationale = "measured-mutated-line"
    if not reached:
        for function in containing_functions:
            for line in range(function["start"], function["end"] + 1):
                reached.update(lines.get(str(line), []))
        rationale = "measured-containing-function"
    reached.discard("")
    if not reached:
        return None, "complete-suite-unmeasured-or-module-level-scope"
    durations = contexts.get("durations", {})
    return sorted(reached, key=lambda test: (durations.get(test, 1e6), test)), rationale


def decode_report(data: bytes, role: Literal["qualification", "coverage context"]) -> object:
    """Reject ambiguity before shape checks. Only the caller supplies the diagnostic label."""
    if type(role) is not str or role not in ("qualification", "coverage context"):
        raise ValueError("Invalid report role")
    if type(data) is not bytes or len(data) > MAX_CONTEXT_REPORT_BYTES:
        raise ValueError("Qualification report byte budget")

    def unique_object(pairs: list[tuple[str, object]]) -> dict[str, object]:
        result: dict[str, object] = dict(pairs)
        if len(result) != len(pairs):
            raise ValueError(f"Duplicate key in {role} report")
        return result

    def invalid_number(_token: str) -> Never:
        raise ValueError(f"Non-finite number in {role} report")

    def finite_number(token: str) -> float:
        number: float = float(token)
        if not math.isfinite(number):
            invalid_number(token)
        return number

    return json.loads(data, object_pairs_hook=unique_object, parse_constant=invalid_number,
                      parse_float=finite_number)


def qualification_record(data: bytes) -> dict[str, object]:
    """Decode one unambiguous object. Its consumer checks the specific fields."""
    record: object = decode_report(data, "qualification")
    if type(record) is not dict:
        raise ValueError("Expected a qualification record")
    return record


def read_context_bytes(path: Path) -> bytes:
    """Bound each regular-file read, including a worker path replaced before open."""
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NONBLOCK), "rb") as stream:
        state: os.stat_result = os.fstat(stream.fileno())
        size: int = state.st_size
        if not stat.S_ISREG(state.st_mode) or not 0 <= size <= MAX_CONTEXT_REPORT_BYTES:
            raise ValueError("Qualification report byte budget")
        data: bytes = stream.read(size + 1)
    if len(data) != size:
        raise ValueError("Qualification report length changed during read")
    return data


def worker_stamp(python: Path) -> tuple[int, int, int, int, int]:
    """Detect executable replacement within this run without hashing it for every variant."""
    state: os.stat_result = python.stat()
    if (not stat.S_ISREG(state.st_mode) or not 0 < state.st_size <= MAX_CONTEXT_REPORT_BYTES
            or not os.access(python, os.X_OK)):
        raise ValueError("Worker Python must be a bounded regular executable")
    return state.st_dev, state.st_ino, state.st_size, state.st_mtime_ns, state.st_ctime_ns


def require_baseline_worker(execution: dict[str, object], candidate: dict[str, object]) -> None:
    """Require this candidate's worker invocation in the observed baseline command."""
    command: object = execution.get("command")
    python: object = candidate.get("worker_python")
    if type(python) is not str or not python or type(command) is not list or not command or command[0] != python:
        raise ValueError("Baseline command differs from worker Python")


def retained_baseline(location: Path, current: dict[str, object]) -> tuple[dict[str, object], dict[str, str]]:
    """Bind a prior execution to its original bytes before the shared pass and roster checks."""
    candidate_bytes: bytes = read_context_bytes(location / "candidate.json")
    previous: dict[str, object] = qualification_record(candidate_bytes)
    for key in ("sources", "manifest_sha256", "runner_sha256", "cosmic_ray", "python",
                "worker_python", "worker_python_sha256"):
        # The current values are locally computed strings or a path-to-digest map.
        if key not in current or key not in previous or previous[key] != current[key]:
            raise ValueError("Passing baseline identity no longer matches " + key)
    if previous != current:
        raise ValueError("Passing baseline identity no longer matches the candidate")
    baseline_bytes: bytes = read_context_bytes(location / "baseline.json")
    baseline: dict[str, object] = qualification_record(baseline_bytes)
    hashes: dict[str, str] = {"candidate_sha256": digest(candidate_bytes),
                              "baseline_sha256": digest(baseline_bytes)}
    try:
        binding: dict[str, object] = qualification_record(read_context_bytes(location / "baseline-binding.json"))
    except FileNotFoundError as error:
        raise ValueError("Completed baseline binding is required") from error
    if type(binding.get("schema_version")) is not int or binding != {"schema_version": 1, **hashes}:
        raise ValueError("Completed baseline binding differs from the retained pair")
    require_baseline_worker(baseline, current)
    return baseline, {"from": str(location), **hashes}


def admit_context_binding(raw: bytes, sources: dict[str, bytes], contexts: bytes,
                          test_result: bytes) -> tuple[dict[str, str], set[str]]:
    """Admit the frozen inputs and the paired completed measurement bytes."""
    if len(raw) > MAX_CONTEXT_BINDING_BYTES:
        raise ValueError("Coverage context binding byte budget")
    binding: object = decode_report(raw, "coverage context")
    if type(binding) is not dict:
        raise ValueError("Invalid coverage context binding")
    expected: dict[str, str] = {name: digest(data) for name, data in sources.items()}
    required: set[str] = SOURCE_MODULES | INPUT_FILES | TEST_SUPPORT_FILES | {CATALOGUE}
    if not required <= set(expected):
        raise ValueError("Incomplete frozen qualification inputs")
    if binding.get("source_hashes") != {name: expected[name] for name in SOURCE_MODULES}:
        raise ValueError("Coverage contexts do not match this frozen production source")
    candidates: object = binding.get("candidate_hashes")
    if (type(candidates) is not dict or any(type(value) is not str or len(value) != 64
            or any(character not in "0123456789abcdef" for character in value)
            for value in candidates.values())):
        raise ValueError("Invalid candidate hashes in coverage context binding")
    for name, value in expected.items():
        if candidates.get(name) != value:
            raise ValueError("Coverage contexts do not match this frozen input: " + name)
    expected_tests: set[str] = {name for name in expected if Path(name).is_relative_to(Path("metadata/tests"))
                                and Path(name).suffix == ".py"}
    recorded_tests: set[str] = {name for name in candidates if Path(name).is_relative_to(Path("metadata/tests"))
                                and Path(name).suffix == ".py"}
    if recorded_tests != expected_tests:
        raise ValueError("Coverage context binding has a different ordinary test inventory")
    if type(binding.get("context_binding_schema_version")) is not int or binding["context_binding_schema_version"] != 1:
        raise ValueError("Completed coverage context binding is required")
    input_pin: object = binding.get("input_binding_sha256")
    if (type(input_pin) is not str or len(input_pin) != 64
            or any(character not in "0123456789abcdef" for character in input_pin)):
        raise ValueError("Invalid original coverage input binding identity")
    if binding.get("contexts_sha256") != digest(contexts):
        raise ValueError("Coverage context map differs from its completed measurement binding")
    if binding.get("test_result_sha256") != digest(test_result):
        raise ValueError("Coverage test result differs from its completed measurement binding")
    result: object = decode_report(test_result, "coverage context")
    if type(result) is not dict or result.get("successful") is not True:
        raise ValueError("Incomplete coverage test result")
    count: object = result.get("discovered")
    durations: object = result.get("test_durations")
    if (type(count) is not int or count <= 0 or type(result.get("tests_run")) is not int
            or result["tests_run"] != count or type(durations) is not dict or len(durations) != count
            or any(type(name) is not str or not name for name in durations)
            or any(type(value) not in (int, float) or not 0 <= value < float("inf") for value in durations.values())
            or any(type(result.get(key)) is not int or result[key] != 0 for key in
                   ("failures", "errors", "skipped", "expected_failures", "unexpected_successes"))):
        raise ValueError("Incomplete coverage test identity inventory")
    identities: set[str] = set(durations)
    # Older complete measurements require independently re-admitted evidence.
    # New collector reports also record discovery and execution in exact order.
    if "discovered_ids" in result or "executed_ids" in result:
        discovered: object = result.get("discovered_ids")
        if (type(discovered) is not list or len(discovered) != count
                or any(type(name) is not str for name in discovered)
                or set(discovered) != identities or result.get("executed_ids") != discovered):
            raise ValueError("Coverage discovery and execution identities differ")
    return expected, identities


def coverage_files(report: dict[str, Any], sources: dict[str, bytes]) -> dict[str, dict[str, list[str]]]:
    """Normalize both admitted coverage shapes to source file, line, and test IDs."""
    line_limits = {name: len(source.splitlines()) for name, source in sources.items() if name in SOURCE_MODULES}
    files: dict[str, dict[str, list[str]]] = {}
    if "files" in report:
        # Older raw coverage reports already index observations by file and line.
        file_rows = report["files"]
        if not isinstance(file_rows, dict):
            raise ValueError("Invalid file map in coverage context report")
        for name, row in file_rows.items():
            if name not in line_limits or not isinstance(row, dict):
                raise ValueError("Invalid source file in coverage context report")
            lines = row.get("contexts", row)
            if not isinstance(lines, dict):
                raise ValueError("Invalid line map in coverage context report")
            limit = line_limits[name]
            for line, tests in lines.items():
                if (len(line) > len(str(limit)) or not line.isascii() or not line.isdecimal()
                        or line.startswith("0") or int(line) > limit):
                    raise ValueError("Invalid source line in coverage context report")
                if (not isinstance(tests, list) or not tests or any(type(test) is not str for test in tests)
                        or len(tests) != len(set(tests))):
                    raise ValueError("Invalid test observations in coverage context report")
            files[name] = lines
    else:
        # test-line-contexts.json indexes the same observations by test first.
        for test, observations in report.items():
            if not isinstance(observations, dict) or not observations:
                raise ValueError("Invalid test observation in coverage context report")
            for name, lines in observations.items():
                if name not in line_limits or not isinstance(lines, list) or not lines:
                    raise ValueError("Invalid source observation in coverage context report")
                reached = files.setdefault(name, {})
                for line in lines:
                    if type(line) is not int or not 1 <= line <= line_limits[name]:
                        raise ValueError("Invalid source line in coverage context report")
                    tests = reached.setdefault(str(line), [])
                    if test in tests:
                        raise ValueError("Duplicate line observation in coverage context report")
                    tests.append(test)
    if not any(files.values()):
        raise ValueError("Missing line observations in supplied coverage context report")
    return files


def ascii_guard_targets(source: bytes) -> list[tuple[str, tuple[int, int], tuple[int, int]]]:
    """Identify the reviewed fast-guard faults of the pinned mutation operator set.

    The actual caller supplies ord(character). The reviewed prefix changes only
    membership or interval tests and their False returns. +/-1 literal variants
    and comparison replacements cannot distinguish codepoints above U+0080;
    the focused consumer test observes the entire low domain and forbidden C1
    neighbors. Structural drift or other operators use the measured selection.
    """
    reviewed: ast.Module = ast.parse('''
def _forbidden(codepoint: int) -> bool:
    """Decide a scalar with fixed syntax exceptions and no mutable Unicode DB."""
    if codepoint in (0x09, 0x0A, 0x0D):
        return False
    if 0x20 <= codepoint <= 0x7E:
        return False
    if 0xFDD0 <= codepoint <= 0xFDEF or (codepoint & 0xFFFF) in (0xFFFE, 0xFFFF):
        return True
    index = bisect_right(_STARTS, codepoint) - 1
    return index >= 0 and codepoint <= _FORBIDDEN_RANGES[index][1]
''')
    owners: list[ast.FunctionDef] = [node for node in ast.parse(source).body
                                    if isinstance(node, ast.FunctionDef) and node.name == "_forbidden"]
    if len(owners) != 1 or ast.dump(owners[0]) != ast.dump(reviewed.body[0]):
        return []

    guards: list[ast.stmt] = owners[0].body[1:3]
    targets: list[tuple[str, tuple[int, int], tuple[int, int]]] = []

    def add(operator: str, expression: ast.expr) -> None:
        if expression.end_lineno is None or expression.end_col_offset is None:
            raise ValueError("Missing text-guard mutation position")
        targets.append((operator, (expression.lineno, expression.col_offset),
                        (expression.end_lineno, expression.end_col_offset)))

    guard: ast.stmt
    for guard in guards:
        if not isinstance(guard, ast.If):
            return []
        add("core/AddNot", guard.test)
        expression: ast.AST
        for expression in ast.walk(guard):
            if isinstance(expression, ast.Constant):
                if type(expression.value) is int:
                    add("core/NumberReplacer", expression)
                elif expression.value is False:
                    add("core/ReplaceFalseWithTrue", expression)

    comparisons: list[tokenize.TokenInfo] = [
        token for token in tokenize.tokenize(io.BytesIO(source).readline)
        if token.string == "<=" and token.start[0] == guards[1].lineno
    ]
    if len(comparisons) != 2:
        return []
    comparison: tokenize.TokenInfo
    suffix: str
    for comparison in comparisons:
        for suffix in ("Eq", "NotEq", "Lt", "Gt", "GtE"):
            targets.append(("core/ReplaceComparisonOperator_LtE_" + suffix, comparison.start, comparison.end))
    for suffix in ("Is", "IsNot"):
        targets.append(("core/ReplaceComparisonOperator_LtE_" + suffix, comparisons[0].start, comparisons[0].end))
    return targets


def load_contexts(path: Path | None, sources: dict[str, bytes], *, report_bytes: bytes | None = None,
                  test_result_bytes: bytes | None = None) -> dict[str, Any]:
    """Admit the coverage snapshot and derive the unchanged fallback scope facts."""
    result: dict[str, Any] = {"files": {}, "durations": {}}
    if path is not None:
        data: bytes = read_context_bytes(path) if report_bytes is None else report_bytes
        report: object = decode_report(data, "coverage context")
        if not isinstance(report, dict):
            raise ValueError("Invalid coverage context report")
        result["files"] = coverage_files(report, sources)
        test_result: Path = path.with_name("test-result.json")
        if test_result_bytes is not None or test_result.exists():
            data = read_context_bytes(test_result) if test_result_bytes is None else test_result_bytes
            test_report: object = decode_report(data, "coverage context")
            if not isinstance(test_report, dict):
                raise ValueError("Invalid test result in coverage context report")
            durations: object = test_report.get("test_durations", {})
        else:
            durations = report.get("durations", {}) if "files" in report else {}
        if not isinstance(durations, dict) or any(type(value) not in (int, float) or not 0 <= value < float("inf")
                                                  for value in durations.values()):
            raise ValueError("Invalid test durations in coverage context report")
        result["durations"] = durations
    text_source: bytes = sources["metadata/pipeline/text_policy.py"]
    result["ascii_guard_targets"] = ascii_guard_targets(text_source)
    for node in ast.parse(text_source).body:
        targets = node.targets if isinstance(node, ast.Assign) else [node.target] if isinstance(node, ast.AnnAssign) else []
        if any(isinstance(target, ast.Name) and target.id == "_FORBIDDEN_RANGES" for target in targets):
            result["unicode_table_span"] = [node.lineno, node.end_lineno]
    result["record_spans"] = {}
    for name in ("metadata/pipeline/contract.py", "metadata/pipeline/fields.py"):
        spans = []
        for node in ast.parse(sources[name]).body:
            if isinstance(node, ast.ClassDef) and any(
                isinstance(decorator, ast.Call) and isinstance(decorator.func, ast.Name)
                and decorator.func.id == "dataclass" for decorator in node.decorator_list
            ):
                spans.append([min(decorator.lineno for decorator in node.decorator_list), node.end_lineno])
        result["record_spans"][name] = spans
    declarations: dict[str, list[tuple[int, int]]] = {}
    for name in sorted(CRITICAL_FILES):
        declaration_ranges: list[tuple[int, int]] = []
        source_lines: list[bytes] = sources[name].splitlines()
        for node in ast.walk(ast.parse(sources[name])):
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                start: int = min([node.lineno] + [decorator.lineno for decorator in node.decorator_list])
                first_body: ast.stmt = node.body[0]
                # AST columns are byte offsets. An inline first statement shares
                # the final declaration line even in a multiline signature.
                prefix: bytes = source_lines[first_body.lineno - 1][:first_body.col_offset]
                end: int = first_body.lineno if prefix.strip() else first_body.lineno - 1
                declaration_ranges.append((start, end))
        declarations[name] = declaration_ranges
    result["declaration_spans"] = declarations
    return result


def classify(result: object) -> accounting.Outcome:
    """Project the validated observation for baseline and runner controls."""
    return accounting.inspect_execution(result).outcome


def fixture_anchor_failure(result: object) -> bool:
    """Recognize only a verified source-injection refusal."""
    return classify(result) is accounting.Outcome.FIXTURE


def execute_variant_tests(python: Path, worker: Path, names: list[str] | None,
                          healthy_names: list[str], directory: Path, timeout: float,
                          started: float) -> tuple[accounting.Outcome, list[dict[str, object]], list[accounting.Failure]]:
    """Retain fixture refusals and retry only the verified suffix within the original budget."""
    remaining: list[str] | None = names
    executions: list[dict[str, object]] = []
    anchors: list[accounting.Failure] = []
    while True:
        expected: list[str] = healthy_names if remaining is None else remaining
        if not expected:
            return accounting.Outcome.REPORT, executions, anchors
        budget: float = timeout - (time.monotonic() - started)
        if budget <= 0:
            return accounting.Outcome.TIMEOUT, executions, anchors
        result: dict[str, object] = execute_tests(
            python, worker, remaining, directory / f"execution-{len(executions)}", budget)
        executions.append(result)
        observation: accounting.Observation = accounting.inspect_execution(result, expected)
        if observation.outcome is not accounting.Outcome.FIXTURE:
            if anchors and observation.outcome is accounting.Outcome.SURVIVED:
                return accounting.Outcome.FIXTURE, executions, anchors
            return observation.outcome, executions, anchors
        if observation.failure is None or not 0 < observation.consumed <= len(expected):
            return accounting.Outcome.REPORT, executions, anchors
        anchors.append(observation.failure)
        remaining = expected[observation.consumed:]
        if not remaining:
            return accounting.Outcome.FIXTURE, executions, anchors


def startup_test_name(source: str) -> str:
    """Select the observer of the startup roles owned by the mutated source."""
    return CLI_STARTUP_TEST if source == CLI_ENTRYPOINT else SOURCE_STAGE_TEST


def record_startup_probe(record: dict[str, object], python: Path, worker: Path,
                         directory: Path, timeout: float) -> None:
    """Keep a supplemental startup observation beside the original failure."""
    try:
        source: object = record["file"]
        if type(source) is not str:
            raise ValueError("Invalid startup probe source")
        probe: dict[str, object] = execute_tests(
            python, worker, [startup_test_name(source)],
            directory / "startup-cli-positive", timeout)
    except (OSError, ValueError) as error:
        record["startup_probe_failure"] = repr(error)
    else:
        record["startup_cli_positive"] = probe
        record["startup_probe_classification"] = classify(probe)


def require_startup_failure(record: dict[str, object], test_name: str) -> str:
    """Require a normally completed, selected startup assertion and retain its trace."""
    observation: accounting.Observation = accounting.inspect_execution(
        record.get("startup_cli_positive"), [test_name])
    if (record.get("outcome") != accounting.Outcome.STARTUP
            or "startup_probe_failure" in record or "setup_cli_positive" in record
            or record.get("startup_probe_classification") != observation.outcome
            or observation.outcome not in (accounting.Outcome.ASSERTION, accounting.Outcome.STARTUP)
            or observation.failure is None or observation.failure["test"] != test_name):
        raise ValueError("A semantic startup kill needs its actual CLI positive assertion")
    return observation.failure["traceback"]


def review_text(value: object) -> TypeGuard[str]:
    """Require a nonblank textual review claim before applying a disposition."""
    return type(value) is str and bool(value.strip())


def apply_reviews(results: list[dict[str, object]], sources: dict[str, bytes],
                  paths: list[Path], *, baseline: list[str]) -> list[accounting.ReviewDecision]:
    """Apply only independently reviewed, exact-source/exact-mutant evidence.

    Review supplies the semantic argument. This reader checks custody and never
    invents an equivalence, changes an observed outcome or gives equivalent
    survivors kill credit.
    """
    by_id: dict[object, dict[str, object]] = {item["id"]: item for item in results}
    accepted: list[accounting.ReviewDecision] = []
    seen: set[str] = set()
    for path in paths:
        review_bytes: bytes = read_context_bytes(path)
        review: dict[str, object] = qualification_record(review_bytes)
        if not review_text(review.get("independent_review")):
            raise ValueError("An independent review identity is required")
        location: object = review.get("evidence")
        if type(location) is not str or not location:
            raise ValueError("An independent review evidence directory is required")
        evidence: Path = Path(location)
        for category, target in (("startup_semantic_kills", accounting.Outcome.STARTUP_KILL),
                                 ("equivalent_survivors", accounting.Outcome.EQUIVALENT)):
            entries: object = review.get(category, [])
            if type(entries) is not list:
                raise ValueError("Invalid reviewed dispositions")
            for candidate in entries:
                if type(candidate) is not dict:
                    raise ValueError("Invalid reviewed disposition")
                entry: dict[str, object] = candidate
                identity: object = entry.get("id")
                if type(identity) is not str or not identity:
                    raise ValueError("Invalid reviewed mutant identity")
                if identity not in by_id:
                    continue  # A bounded pilot may not select this reviewed ID.
                if identity in seen:
                    raise ValueError("Duplicate reviewed mutant")
                observed: dict[str, object] = by_id[identity]
                source: object = observed["file"]
                if type(source) is not str:
                    raise ValueError("Invalid reviewed source")
                prior_path: Path = evidence / "outcomes" / identity / "outcome.json"
                prior_bytes: bytes = read_context_bytes(prior_path)
                if digest(prior_bytes) != entry["outcome_sha256"]:
                    raise ValueError("Independent outcome evidence changed")
                prior: dict[str, object] = qualification_record(prior_bytes)
                if prior.get("id") != identity or prior.get("file") != source:
                    raise ValueError("Independent outcome identity mismatch")
                if fixture_outcome_unresolved(observed) or fixture_outcome_unresolved(prior):
                    raise ValueError("Unresolved fixture-anchor outcome cannot receive review credit")
                argument: object = entry.get("argument")
                if (review["source_sha256"] != digest(sources[source])
                        or entry["mutant_sha256"] != observed["mutant_sha256"]
                        or prior["mutant_sha256"] != observed["mutant_sha256"]
                        or observed["outcome"] != entry["raw_outcome"]
                        or prior["outcome"] != entry["raw_outcome"]
                        or not review_text(argument)):
                    raise ValueError("Reviewed disposition does not match actual source/mutant/outcome")
                if target is accounting.Outcome.EQUIVALENT:
                    if (observed["outcome"] != accounting.Outcome.SURVIVED
                            or not all(accounting.matches_runs(row, accounting.Outcome.SURVIVED, baseline)
                                       for row in (prior, observed))
                            or not review_text(entry.get("invalidation"))):
                        raise ValueError("Only a source-bound reviewed survivor can be equivalent")
                else:
                    if not all(accounting.startup_observed(row, baseline) for row in (prior, observed)):
                        raise ValueError("Unresolved fixture-anchor or missing original startup failure")
                    test_name: str = startup_test_name(source)
                    if test_name not in baseline:
                        raise ValueError("The startup observer is absent from the measured baseline")
                    current_trace: str = require_startup_failure(observed, test_name)
                    previous_trace: str = require_startup_failure(prior, test_name)
                    if source == CLI_ENTRYPOINT:
                        previous_roles: tuple[str, ...] = tuple(
                            role for role in CLI_STARTUP_ROLES if role in previous_trace)
                        current_roles: tuple[str, ...] = tuple(
                            role for role in CLI_STARTUP_ROLES if role in current_trace)
                        if len(previous_roles) != 1 or previous_roles != current_roles:
                            raise ValueError("The reviewed and replayed CLI startup failure roles differ")
                observed["reviewed_outcome"] = target
                accepted.append(accounting.ReviewDecision(
                    identity, target, str(path), digest(review_bytes), argument, accounting.result_digest(observed)))
                seen.add(identity)
    return accepted


def self_controls(python: Path, output: Path) -> dict[str, object]:
    """Challenge runner classifications; these are tooling controls, not kills."""
    directory = output / "runner-controls"
    directory.mkdir()
    source = directory / "source"
    copy_source(source, {"metadata/tests/test_runner_control.py": (
        "import unittest\nclass Control(unittest.TestCase):\n"
        " def test_healthy(self): self.assertEqual(2+2,4)\n"
        " def test_assertion(self): self.assertEqual(2+2,5)\n"
        " @unittest.skip('owned-tooling-control')\n"
        " def test_skipped(self): pass\n"
        " @unittest.expectedFailure\n"
        " def test_expected(self): self.fail('owned-tooling-control')\n"
        " @unittest.expectedFailure\n"
        " def test_unexpected(self): pass\n"
    ).encode(), "metadata/tests/test_import_control.py": b"raise ImportError('owned-tooling-control')\n"})
    cases: dict[str, object] = {}
    for name, expected in (("test_runner_control.Control.test_healthy", "survived"),
                           ("test_runner_control.Control.test_assertion", "killed-assertion"),
                           ("test_runner_control.Control.test_skipped", "incomplete-skipped-tests"),
                           ("test_runner_control.Control.test_expected", "incomplete-expected-failure-or-unexpected-success"),
                           ("test_runner_control.Control.test_unexpected", "incomplete-expected-failure-or-unexpected-success"),
                           ("test_import_control", "unviable-test-import")):
        result = execute_tests(python, source, [name], directory / name.split(".")[-1], 10)
        observed: accounting.Outcome = classify(result)
        cases[name] = {"expected": expected, "observed": observed, "result": result}
        if observed != expected:
            raise ValueError("Runner classification control failed")
    timeout = process([str(python), "-I", "-B", "-c", "import time;time.sleep(30)"],
                      source, 0.1, directory / "timeout.log")
    if not timeout["timeout"] or timeout["exit"] == 0:
        raise ValueError("Owned process-group timeout control failed")
    cases["timeout"] = timeout
    write_json(directory / "results.json", cases)
    return cases


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--python", type=Path, default=Path(sys.executable))
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--contexts", type=Path)
    parser.add_argument("--context-binding", type=Path,
                        help="Completed context-binding.json proving frozen inputs and exact measured context/result bytes")
    parser.add_argument("--workers", type=int, default=10)
    parser.add_argument("--timeout", type=float, default=180)
    parser.add_argument("--limit", type=int)
    parser.add_argument("--enumerate-only", action="store_true")
    parser.add_argument("--baseline-only", action="store_true")
    parser.add_argument("--baseline-from", type=Path,
                        help="Reuse a passing full baseline with identical bound source/test/runner bytes")
    parser.add_argument("--controls-only", action="store_true")
    parser.add_argument("--ids", type=Path, help="Explicit replay IDs; inventory remains complete")
    parser.add_argument("--reviewed-dispositions", type=Path, action="append", default=[],
                        help="Independently reviewed exact-mutant startup/equivalence records")
    args = parser.parse_args()
    if importlib.metadata.version("cosmic-ray") != TOOL_VERSION:
        parser.error("The admitted Cosmic Ray version is required")
    if not 1 <= args.workers <= 10 or not 0 < args.timeout <= 600:
        parser.error("Workers must be 1..10 and timeout must be 0..600 seconds")
    if shutil.disk_usage(args.output.parent).free < 1024 ** 3:
        parser.error("At least 1GiB free disk is required")
    selected_python: str | None = shutil.which(str(args.python))
    if selected_python is None:
        parser.error("Worker Python is unavailable")
    # Resolving the final symlink would silently leave a selected virtual environment.
    python: Path = Path(selected_python).absolute()
    admitted_worker: tuple[int, int, int, int, int] = worker_stamp(python)

    def current_python() -> Path:
        if worker_stamp(python) != admitted_worker:
            raise ValueError("Worker Python changed during qualification")
        return python

    args.output.mkdir()
    self_controls(current_python(), args.output)
    if args.controls_only:
        print(json.dumps({"controls": "passed", "output": str(args.output)}))
        return 0
    manifest_bytes: bytes = read_context_bytes(ROOT / "metadata/qualification/manifest.json")
    inputs: QualificationInputs = qualification_inputs(ROOT, qualification_record(manifest_bytes))
    sources: dict[str, bytes] = inputs.sources
    report_bytes: bytes | None = None
    test_result_bytes: bytes | None = None
    measured_ids: set[str] | None = None
    if args.contexts:
        if not args.context_binding:
            parser.error("A source-hash context binding is required with --contexts")
        with args.context_binding.open("rb") as stream:
            binding_bytes = stream.read(MAX_CONTEXT_BINDING_BYTES + 1)
        report_bytes = read_context_bytes(args.contexts)
        test_result_path: Path = args.contexts.with_name("test-result.json")
        if not test_result_path.is_file():
            raise ValueError("Completed coverage test result is required")
        test_result_bytes = read_context_bytes(test_result_path)
        snapshot_hashes: dict[str, str]
        snapshot_hashes, measured_ids = admit_context_binding(binding_bytes, sources, report_bytes, test_result_bytes)
        write_json(args.output / "selection-source.json", {
            "contexts": str(args.contexts), "contexts_sha256": digest(report_bytes),
            "binding": str(args.context_binding), "binding_sha256": digest(binding_bytes),
            "test_result_sha256": digest(test_result_bytes),
            "source_hashes": {name: snapshot_hashes[name] for name in inputs.measured},
            "snapshot_hashes": snapshot_hashes,
        })
    contexts = load_contexts(args.contexts, sources, report_bytes=report_bytes, test_result_bytes=test_result_bytes)
    candidate: dict[str, object] = {
        "sources": {name: digest(raw) for name, raw in sources.items()},
        "manifest_sha256": digest(manifest_bytes),
        "driver_sha256": digest(Path(__file__).read_bytes()),
        "accounting_sha256": ACCOUNTING_SHA256,
        "coverage_scope_sha256": digest(Path(__file__).with_name("coverage.py").read_bytes()),
        "runner_sha256": digest(RUNNER.read_bytes()),
        "cosmic_ray": TOOL_VERSION, "python": sys.version,
        "worker_python": str(python), "worker_python_sha256": digest(read_context_bytes(current_python())),
    }
    candidate_sha256: str = digest(write_json(args.output / "candidate.json", candidate))
    frozen = args.output / "frozen"
    copy_source(frozen, sources)
    started = time.monotonic()
    rows, operators = enumerate_mutants(frozen, inputs.critical)
    for name in inputs.critical:
        spans = annotation_spans(sources[name])
        for row in rows:
            if row["file"] == name:
                row["annotation_only"] = any(low <= tuple(row["start"]) and tuple(row["end"]) <= high
                                             for low, high in spans)
    scopes: dict[str, list[dict[str, Any]]] = {name: functions(sources[name]) for name in inputs.critical}
    reconciliation = []
    for name, functions_for_file in scopes.items():
        for function in functions_for_file:
            ids = [row["id"] for row in rows if row["file"] == name
                   and function["start"] <= row["start"][0] <= function["end"]]
            reconciliation.append({"file": name, **function, "generated_ids": ids,
                                   "alternative_required": not ids})
    write_json(args.output / "inventory.json", rows)
    write_json(args.output / "functions.json", reconciliation)
    data_regions = []
    for name in inputs.critical:
        for region in regions(sources[name]):
            ids = [row["id"] for row in rows if row["file"] == name
                   and region["start"] <= row["start"][0] <= region["end"]]
            data_regions.append({"file": name, **region, "generated_ids": ids,
                                 "alternative_required": not ids})
    write_json(args.output / "regions.json", data_regions)
    from cosmic_ray.plugins import get_operator, operator_names
    dormant = {name: [{"name": item.name, "description": item.description}
                      for item in get_operator(name).arguments()]
               for name in operator_names() if name not in operators}
    write_json(args.output / "generation.json", {"operators": operators,
               "unconfigured_parameterized_operators": dormant,
               "counts": dict(Counter(row["file"] for row in rows)),
               "elapsed": time.monotonic() - started,
               "filters": [], "operator_configuration": {}, "generated": len(rows)})
    if args.enumerate_only:
        print(json.dumps({"generated": len(rows), "output": str(args.output)}))
        return 0
    healthy: dict[str, object]
    reuse: dict[str, str] | None = None
    if args.baseline_from:
        current_python()
        healthy, reuse = retained_baseline(args.baseline_from, candidate)
    else:
        healthy = execute_tests(current_python(), frozen, None, args.output / "baseline", args.timeout)
    baseline_sha256: str = digest(write_json(args.output / "baseline.json", healthy))
    try:
        baseline: accounting.PassingBaseline = accounting.passing_baseline(healthy)
    except ValueError as error:
        raise SystemExit(str(error)) from error
    healthy_ids: set[str] = set(baseline.tests)
    if measured_ids is not None and measured_ids != healthy_ids:
        raise ValueError("Coverage measurement and passing baseline discover different tests")
    current_python()
    if reuse is not None:
        write_json(args.output / "baseline-reuse.json", reuse)
    else:
        require_baseline_worker(healthy, candidate)
    write_json(args.output / "baseline-binding.json", {
        "schema_version": 1, "candidate_sha256": candidate_sha256, "baseline_sha256": baseline_sha256,
    })
    if args.baseline_only:
        print(json.dumps({"baseline": {"discovered": len(baseline.tests), "run": len(baseline.tests),
                                      "successful": True, "elapsed": baseline.elapsed},
                          "output": str(args.output)}))
        return 0
    observed_ids = {test for lines in contexts["files"].values() for tests in lines.values() for test in tests if test}
    if not observed_ids.issubset(healthy_ids):
        raise ValueError("Coverage context tests are outside the passing baseline discovery")
    contexts["durations"] = {**contexts.get("durations", {}), **baseline.durations}
    # Keep the original hash-bound coverage map and the selected tests. A second,
    # inverted copy repeats long test IDs for every reached line and is derived
    # from those same inputs.
    selected_rows = rows
    if args.ids:
        requested = set(json.loads(args.ids.read_text()))
        selected_rows = [row for row in rows if row["id"] in requested]
        if not requested or {row["id"] for row in selected_rows} != requested:
            parser.error("Nonempty replay IDs must all exist in this exact candidate inventory")
    if args.limit:
        selected_rows = selected_rows[:args.limit]
    selected = []
    for row in selected_rows:
        tests, reason = context_selection(row, contexts, scopes)
        if tests and not set(tests).issubset(healthy_ids):
            raise ValueError("Selected tests are outside the passing baseline discovery")
        row["tests"] = tests
        row["selection_reason"] = reason
        selected.append(row)
    write_json(args.output / "selected.json", selected)
    current_python()
    workers: queue.Queue[Path] = queue.Queue()
    for index in range(args.workers):
        worker = args.output / f"worker-{index}"
        copy_source(worker, sources)
        workers.put(worker)
    write_json(args.output / "cache-custody.json", {
        "copied_files": list(sources), "copied_cache_files": [],
        "python_flags": ["-I", "-B"],
        "rule": "Only explicit .py/TOML/catalogue files are copied; each worker is checked before and after every mutation for .pyc and __pycache__.",
    })
    outcomes = args.output / "outcomes"
    outcomes.mkdir()

    def run(row: dict[str, Any]) -> dict[str, object]:
        from cosmic_ray.mutating import mutate_code
        from cosmic_ray.plugins import get_operator

        worker = workers.get()
        path = worker / row["file"]
        directory = outcomes / row["id"]
        directory.mkdir()
        original = sources[row["file"]].decode("utf-8")
        begun = time.monotonic()
        record: dict[str, object] = {"id": row["id"], "file": row["file"], "tests": row["tests"],
                                    "selection_reason": row["selection_reason"]}
        try:
            if list(worker.rglob("*.pyc")) or list(worker.rglob("__pycache__")):
                raise ValueError("Unexpected Python cache in mutation source snapshot")
            mutated = mutate_code(original, get_operator(row["operator"])(**row["arguments"]), row["occurrence"])
            if mutated is None or mutated == original:
                record["outcome"] = accounting.Outcome.UNCHANGED
                return record
            record["mutant_sha256"] = digest(mutated.encode())
            (directory / "mutation.diff").write_text("".join(difflib.unified_diff(
                original.splitlines(keepends=True), mutated.splitlines(keepends=True),
                fromfile="a/" + row["file"], tofile="b/" + row["file"])))
            try:
                compile(mutated, row["file"], "exec")
            except (SyntaxError, ValueError, TypeError) as error:
                record["outcome"] = accounting.Outcome.SYNTAX
                record["reason"] = repr(error)
                return record
            path.write_text(mutated, encoding="utf-8")
            import_code = ("import sys,importlib;sys.path.insert(0," + repr(str(worker))
                           + ");importlib.import_module(" + repr(row["file"][:-3].replace("/", ".")) + ")")
            imported = process([str(current_python()), "-I", "-B", "-c", import_code],
                               worker, min(args.timeout, 15), directory / "import.log")
            record["import"] = imported
            if imported["timeout"]:
                record["outcome"] = accounting.Outcome.IMPORT_TIMEOUT
                return record
            if imported["exit"] != 0:
                # Collection/import failure alone supplies no behavioral kill.
                # Exercise the actual startup role using a known valid source.
                # The causal source/diff/trace needs independent disposition.
                record["outcome"] = accounting.Outcome.STARTUP
                record_startup_probe(record, current_python(), worker, directory, args.timeout)
                return record
            test_started: float = time.monotonic()
            outcome: accounting.Outcome
            executions: list[dict[str, object]]
            fixture_failures: list[accounting.Failure]
            outcome, executions, fixture_failures = execute_variant_tests(
                current_python(), worker, row["tests"], baseline.tests,
                directory, args.timeout, test_started)
            record["outcome"] = outcome
            record["executions"] = executions
            record["fixture_anchor_failures"] = fixture_failures
            if row["file"] == CLI_ENTRYPOINT and outcome is accounting.Outcome.STARTUP:
                startup_budget: float = args.timeout - (time.monotonic() - test_started)
                if startup_budget > 0:
                    # A successful package import can coexist with a broken
                    # isolated script bootstrap. Preserve the original result.
                    record_startup_probe(record, current_python(), worker, directory, startup_budget)
            if outcome in (accounting.Outcome.TEST_SETUP, accounting.Outcome.TEST_IMPORT):
                record["setup_cli_positive"] = execute_tests(
                    current_python(), worker, [SOURCE_STAGE_TEST],
                    directory / "setup-cli-positive", args.timeout)
                record["outcome"] = accounting.Outcome.SETUP
            return record
        except Exception as error:
            record["outcome"] = accounting.Outcome.DRIVER
            record["reason"] = repr(error)
            return record
        finally:
            path.write_bytes(sources[row["file"]])
            caches = [str(path.relative_to(worker)) for pattern in ("*.pyc", "__pycache__")
                      for path in worker.rglob(pattern)]
            record["unexpected_cache_files"] = caches
            if caches:
                record["outcome"] = accounting.Outcome.CACHE
            record["elapsed"] = time.monotonic() - begun
            write_json(directory / "outcome.json", record)
            workers.put(worker)

    results: list[dict[str, object]] = []
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures = [pool.submit(run, row) for row in selected]
        for future in as_completed(futures):
            results.append(future.result())
            if len(results) % 100 == 0:
                print(json.dumps({"completed": len(results), "selected": len(selected),
                                  "outcomes": dict(Counter(item["outcome"] for item in results))}), flush=True)
    current_python()
    decisions: list[accounting.ReviewDecision] = apply_reviews(
        results, sources, args.reviewed_dispositions, baseline=baseline.tests)
    reviews: list[dict[str, object]] = [decision._asdict() for decision in decisions]
    write_json(args.output / "reviewed-dispositions.json", reviews)
    scores: accounting.CampaignScore = campaign_scores(
        rows, results, inputs.critical, inputs.minimum, decisions, baseline=baseline.tests)
    summary: dict[str, object] = {
        "selected": len(selected), "completed": len(results), "generated": len(rows),
        "elapsed": time.monotonic() - started, "equivalence_dispositions": reviews, **scores,
    }
    write_json(args.output / "summary.json", summary)
    print(json.dumps(summary, sort_keys=True))
    return 0 if scores["gate_satisfied"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
