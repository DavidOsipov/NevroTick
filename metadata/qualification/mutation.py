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
import os
from pathlib import Path
import queue
import shutil
import signal
import subprocess
import sys
import time
import tokenize
from types import ModuleType
from typing import Any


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
CRITICAL_FILES = {"metadata/pipeline/" + name for name in
                  ("__main__.py", "contract.py", "delivery.py", "fields.py", "generate.py", "text_policy.py")}
SOURCE_MODULES = CRITICAL_FILES | {"metadata/__init__.py", "metadata/pipeline/__init__.py"}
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
INCOMPLETE_FIXTURE_ANCHOR = "incomplete-fixture-anchor"


def digest(raw: bytes) -> str:
    return hashlib.sha256(raw).hexdigest()


def write_json(path: Path, value: Any) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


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
    names = manifest.get(role)
    if (type(names) is not list or len(names) != len(expected)
            or any(type(name) is not str for name in names) or set(names) != expected):
        raise ValueError("Manifest required scope mismatch: " + role)
    return names


def qualification_snapshot(root: Path, manifest: object) -> dict[str, bytes]:
    """Freeze every input required by the ordinary tests and mutation copies."""
    if type(manifest) is not dict:
        raise ValueError("Invalid qualification manifest")
    measured: list[str] = manifest_paths(manifest, "source_modules", SOURCE_MODULES)
    manifest_paths(manifest, "critical_files", CRITICAL_FILES)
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
    return snapshot(root, measured + inputs + support + tests + [CATALOGUE])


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


def process(command: list[str], cwd: Path, timeout: float, log: Path) -> dict[str, Any]:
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
                  directory: Path, timeout: float) -> dict[str, Any]:
    directory.mkdir()
    report = directory / "tests.json"
    command = [str(python), "-I", "-B", str(RUNNER), "--root", str(source), "--report", str(report)]
    if names:
        selection = directory / "selection.json"
        write_json(selection, names)
        command += ["--selection", str(selection)]
    result = process(command, source, timeout, directory / "tests.log")
    result["report"] = json.loads(report.read_text()) if report.exists() else None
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


def unique_coverage_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    """Reject ambiguous JSON keys before a context can replace an observation."""
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("Duplicate key in coverage context report")
    return result


def invalid_coverage_constant(value: str) -> object:
    raise ValueError("Non-finite number in coverage context binding")


def read_context_bytes(path: Path) -> bytes:
    with path.open("rb") as stream:
        data: bytes = stream.read(MAX_CONTEXT_REPORT_BYTES + 1)
    if len(data) > MAX_CONTEXT_REPORT_BYTES:
        raise ValueError("Coverage context report byte budget")
    return data


def admit_context_binding(raw: bytes, sources: dict[str, bytes], contexts: bytes,
                          test_result: bytes) -> tuple[dict[str, str], set[str]]:
    """Admit the frozen inputs and the paired completed measurement bytes."""
    if len(raw) > MAX_CONTEXT_BINDING_BYTES:
        raise ValueError("Coverage context binding byte budget")
    binding: object = json.loads(raw, object_pairs_hook=unique_coverage_object,
                                 parse_constant=invalid_coverage_constant)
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
    result: object = json.loads(test_result, object_pairs_hook=unique_coverage_object,
                                parse_constant=invalid_coverage_constant)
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
        data = path.read_bytes() if report_bytes is None else report_bytes
        report = json.loads(data, object_pairs_hook=unique_coverage_object,
                            parse_constant=invalid_coverage_constant)
        if not isinstance(report, dict):
            raise ValueError("Invalid coverage context report")
        result["files"] = coverage_files(report, sources)
        test_result = path.with_name("test-result.json")
        if test_result_bytes is not None or test_result.exists():
            data = test_result.read_bytes() if test_result_bytes is None else test_result_bytes
            test_report = json.loads(data, object_pairs_hook=unique_coverage_object,
                                     parse_constant=invalid_coverage_constant)
            if not isinstance(test_report, dict):
                raise ValueError("Invalid test result in coverage context report")
            durations = test_report.get("test_durations", {})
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


def classify(result: dict[str, Any]) -> str:
    if result.get("timeout") is True:
        return "timed-out"
    exit_code: object = result.get("exit")
    if result.get("timeout") is not False or type(exit_code) is not int or exit_code not in (0, 1):
        return "incomplete-runner-exit"
    report: object = result.get("report")
    if type(report) is not dict:
        return "unviable-test-setup" if exit_code == 1 else "incomplete-runner-report"
    successful: object = report.get("successful")
    if type(successful) is not bool or successful != (exit_code == 0):
        return "incomplete-runner-exit"
    discovered: object = report.get("discovered")
    run: object = report.get("run")
    if (type(discovered) is not int or type(run) is not int or not 0 <= run <= discovered
            or any(type(report.get(key)) is not list for key in
                   ("failures", "errors", "skipped", "expected_failures", "unexpected_successes"))):
        return "incomplete-runner-report"
    if not run or not discovered:
        if successful:
            return "incomplete-runner-report"
        return "unviable-test-setup"
    if successful:
        discovered_ids: object = report.get("discovered_ids")
        if (run != discovered or type(discovered_ids) is not list or len(discovered_ids) != discovered
                or any(type(name) is not str or not name for name in discovered_ids)
                or len(set(discovered_ids)) != discovered or report.get("executed_ids") != discovered_ids
                or any(report[key] for key in ("failures", "errors", "skipped",
                                               "expected_failures", "unexpected_successes"))):
            return "incomplete-runner-report"
        return "survived"
    if any("_FailedTest" in item["test"] for item in report["errors"]):
        return "unviable-test-import"
    if report["skipped"]:
        return "incomplete-skipped-tests"
    if report.get("expected_failures") or report.get("unexpected_successes"):
        return "incomplete-expected-failure-or-unexpected-success"
    traces = "\n".join(item["traceback"] for item in report["failures"] + report["errors"])
    if "subprocess.TimeoutExpired:" in traces or "TimeoutError:" in traces:
        return "timed-out-test-child"
    if "ModuleNotFoundError:" in traces or "ImportError:" in traces:
        return "startup-review-required"
    if report["failures"]:
        return "killed-assertion"
    if report["errors"]:
        return "killed-behavior-error"
    return "incomplete-runner-report"


def fixture_anchor_failure(result: dict[str, Any]) -> bool:
    """Recognize only the reviewed production-source injection preconditions.

    A mutator changing the exact source text used by a different fault-injection
    fixture is not evidence that the tested product rejected the mutant.
    """
    if classify(result) != "killed-assertion":
        return False
    report = result.get("report")
    if not report or report["errors"] or len(report["failures"]) != 1:
        return False
    failure = report["failures"][0]
    trace = failure["traceback"]
    return ((failure["test"].startswith("test_delivery.ProducerDeliveryCliTests.")
             and "self.assertEqual(text.count(old), 1)" in trace)
            or (failure["test"].startswith(("test_lifecycle.CodeIdentityLifecycleTests.",
                                           "test_lifecycle.PublicationFaultTests."))
                and "self.assertEqual(text.count(marker), 1)" in trace))


def execute_variant_tests(python: Path, worker: Path, names: list[str] | None,
                          healthy_names: list[str], directory: Path, timeout: float,
                          started: float) -> tuple[str, list[dict[str, Any]], list[dict[str, str]]]:
    """Retain fixture refusals and retry other tests within the original mutant budget.

    A skipped anchor test does not establish survival. Only a later genuine
    detection resolves the missing discrimination in that test selection.
    """
    remaining: list[str] | None = names
    executions: list[dict[str, Any]] = []
    fixture_failures: list[dict[str, str]] = []
    while True:
        budget: float = timeout - (time.monotonic() - started)
        if budget <= 0:
            return "timed-out", executions, fixture_failures
        result: dict[str, Any] = execute_tests(python, worker, remaining,
                                                directory / f"execution-{len(executions)}", budget)
        executions.append(result)
        if not fixture_anchor_failure(result):
            outcome: str = classify(result)
            if outcome == "survived" and fixture_failures:
                outcome = INCOMPLETE_FIXTURE_ANCHOR
            return outcome, executions, fixture_failures
        fixture_failures.extend(result["report"]["failures"])
        executed: set[str] = set(result["report"]["executed_ids"])
        remaining = [name for name in (remaining or healthy_names) if name not in executed]
        if not remaining:
            return INCOMPLETE_FIXTURE_ANCHOR, executions, fixture_failures


def fixture_outcome_unresolved(record: dict[str, Any]) -> bool:
    """Recognize unresolved fixture evidence, including retained survivor records."""
    if record.get("fixture_only_unresolved", False) is not False:
        return True
    anchors: object = record.get("fixture_anchor_failures", [])
    if type(anchors) is not list:
        return True
    return (record["outcome"] == INCOMPLETE_FIXTURE_ANCHOR
            or (record["outcome"] == "survived" and bool(anchors)))


def startup_test_name(source: str) -> str:
    """Select the observer of the startup roles owned by the mutated source."""
    return CLI_STARTUP_TEST if source == CLI_ENTRYPOINT else SOURCE_STAGE_TEST


def record_startup_probe(record: dict[str, Any], python: Path, worker: Path,
                         directory: Path, timeout: float) -> None:
    """Keep a supplemental startup observation beside the original failure."""
    try:
        probe: dict[str, Any] = execute_tests(
            python, worker, [startup_test_name(record["file"])],
            directory / "startup-cli-positive", timeout)
    except (OSError, ValueError) as error:
        record["startup_probe_failure"] = repr(error)
    else:
        record["startup_cli_positive"] = probe
        record["startup_probe_classification"] = classify(probe)


def require_startup_failure(record: dict[str, Any], test_name: str) -> str:
    """Require a normally completed, selected startup assertion and retain its trace."""
    execution: dict[str, Any] = record.get("startup_cli_positive", {})
    probe: dict[str, Any] = execution.get("report") or {}
    failures: list[dict[str, str]] = probe.get("failures", [])
    if (record["outcome"] != "startup-review-required"
            or execution.get("timeout") is not False
            or type(execution.get("exit")) is not int or execution["exit"] != 1
            or probe.get("run") != 1 or probe.get("executed_ids") != [test_name]
            or [failure["test"] for failure in failures] != [test_name]
            or probe.get("errors") or probe.get("skipped")):
        raise ValueError("A semantic startup kill needs its actual CLI positive assertion")
    return failures[0]["traceback"]


def apply_reviews(results: list[dict[str, Any]], sources: dict[str, bytes],
                  paths: list[Path]) -> list[dict[str, Any]]:
    """Apply only independently reviewed, exact-source/exact-mutant evidence.

    Review supplies the semantic argument. This reader checks custody and never
    invents an equivalence, changes an observed outcome or gives equivalent
    survivors kill credit.
    """
    by_id = {item["id"]: item for item in results}
    accepted = []
    seen = set()
    for path in paths:
        review = json.loads(path.read_text())
        if not review.get("independent_review"):
            raise ValueError("An independent review identity is required")
        evidence = Path(review["evidence"])
        for category, target in (("startup_semantic_kills", "killed-application-startup"),
                                 ("equivalent_survivors", "equivalent-reviewed")):
            for entry in review.get(category, []):
                identity = entry["id"]
                if identity not in by_id:
                    continue  # A bounded pilot may not select this reviewed ID.
                if identity in seen:
                    raise ValueError("Duplicate reviewed mutant")
                observed = by_id[identity]
                prior_path = evidence / "outcomes" / identity / "outcome.json"
                if digest(prior_path.read_bytes()) != entry["outcome_sha256"]:
                    raise ValueError("Independent outcome evidence changed")
                prior = json.loads(prior_path.read_text())
                if fixture_outcome_unresolved(observed) or fixture_outcome_unresolved(prior):
                    raise ValueError("Unresolved fixture-anchor outcome cannot receive review credit")
                if (review["source_sha256"] != digest(sources[observed["file"]])
                        or entry["mutant_sha256"] != observed["mutant_sha256"]
                        or prior["mutant_sha256"] != observed["mutant_sha256"]
                        or observed["outcome"] != entry["raw_outcome"]
                        or prior["outcome"] != entry["raw_outcome"]
                        or not entry.get("argument")):
                    raise ValueError("Reviewed disposition does not match actual source/mutant/outcome")
                if target == "equivalent-reviewed":
                    if observed["outcome"] != "survived" or not entry.get("invalidation"):
                        raise ValueError("Only a source-bound reviewed survivor can be equivalent")
                else:
                    test_name: str = startup_test_name(observed["file"])
                    current_trace: str = require_startup_failure(observed, test_name)
                    if observed["file"] == CLI_ENTRYPOINT:
                        previous_trace: str = require_startup_failure(prior, test_name)
                        previous_roles: tuple[str, ...] = tuple(
                            role for role in CLI_STARTUP_ROLES if role in previous_trace)
                        current_roles: tuple[str, ...] = tuple(
                            role for role in CLI_STARTUP_ROLES if role in current_trace)
                        if len(previous_roles) != 1 or previous_roles != current_roles:
                            raise ValueError("The reviewed and replayed CLI startup failure roles differ")
                observed["reviewed_outcome"] = target
                accepted.append({"id": identity, "decision": target, "review": str(path),
                                 "review_sha256": digest(path.read_bytes()), "argument": entry["argument"]})
                seen.add(identity)
    return accepted


def self_controls(python: Path, output: Path) -> dict[str, Any]:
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
    cases = {}
    for name, expected in (("test_runner_control.Control.test_healthy", "survived"),
                           ("test_runner_control.Control.test_assertion", "killed-assertion"),
                           ("test_runner_control.Control.test_skipped", "incomplete-skipped-tests"),
                           ("test_runner_control.Control.test_expected", "incomplete-expected-failure-or-unexpected-success"),
                           ("test_runner_control.Control.test_unexpected", "incomplete-expected-failure-or-unexpected-success"),
                           ("test_import_control", "unviable-test-import")):
        result = execute_tests(python, source, [name], directory / name.split(".")[-1], 10)
        observed = classify(result)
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


def campaign_scores(rows: list[dict[str, Any]], results: list[dict[str, Any]],
                    critical_files: list[str], minimum: int) -> dict[str, Any]:
    """Count only known terminal outcomes and require the full, exact inventory."""
    kills: set[str] = {"killed-assertion", "killed-behavior-error", "killed-application-startup"}
    nonviable: set[str] = {"unviable-syntax", "unviable-no-change"}
    resolved: set[str] = kills | nonviable | {"survived", "equivalent-reviewed"}
    planned_ids: dict[str, str] = {row["id"]: row["file"] for row in rows}
    completed_ids: dict[str, str] = {item["id"]: item["file"] for item in results}
    complete: bool = (len(planned_ids) == len(rows) == len(results) == len(completed_ids)
                      and planned_ids == completed_ids and set(planned_ids.values()) <= set(critical_files))
    per_file: dict[str, Any] = {}
    for name in critical_files:
        counts: Counter[str] = Counter(item["outcome"] for item in results if item["file"] == name)
        reviewed_counts: Counter[str] = Counter()
        for item in results:
            if item["file"] != name:
                continue
            raw: str = item["outcome"]
            outcome: str = item.get("reviewed_outcome", raw)
            if fixture_outcome_unresolved(item):
                outcome = INCOMPLETE_FIXTURE_ANCHOR
            elif ("reviewed_outcome" in item and (raw, outcome) not in
                    (("startup-review-required", "killed-application-startup"), ("survived", "equivalent-reviewed"))):
                outcome = "incomplete-invalid-reviewed-outcome"
            elif raw == outcome and raw in {"killed-application-startup", "equivalent-reviewed"}:
                outcome = "incomplete-missing-reviewed-disposition"
            reviewed_counts[outcome] += 1
        killed: int = sum(reviewed_counts[key] for key in kills)
        unresolved: int = sum(value for key, value in reviewed_counts.items() if key not in resolved)
        excluded: int = reviewed_counts["equivalent-reviewed"]
        viable: int = killed + reviewed_counts["survived"] + excluded + unresolved
        adjusted_viable: int = viable - excluded
        per_file[name] = {"generated": sum(row["file"] == name for row in rows),
                          "outcomes": dict(counts), "reviewed_outcomes": dict(reviewed_counts),
                          "viable": viable, "killed": killed, "unresolved": unresolved,
                          "raw_percent": 100 * killed / viable if viable else None,
                          "adjusted_percent": 100 * killed / adjusted_viable if adjusted_viable else None,
                          "excluded_equivalent": excluded}
    minimum = max(95, minimum)
    return {"complete_inventory_executed": complete, "per_file": per_file,
            "minimum_per_file_percent": minimum,
            "gate_satisfied": complete and all(item["unresolved"] == 0
                                               and item["adjusted_percent"] is not None
                                               and item["adjusted_percent"] >= minimum
                                               for item in per_file.values())}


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
    args.output.mkdir()
    self_controls(args.python, args.output)
    if args.controls_only:
        print(json.dumps({"controls": "passed", "output": str(args.output)}))
        return 0
    manifest = json.loads((ROOT / "metadata/qualification/manifest.json").read_bytes(),
                          object_pairs_hook=unique_coverage_object, parse_constant=invalid_coverage_constant)
    sources = qualification_snapshot(ROOT, manifest)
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
            "source_hashes": {name: snapshot_hashes[name] for name in manifest["source_modules"]},
            "snapshot_hashes": snapshot_hashes,
        })
    contexts = load_contexts(args.contexts, sources, report_bytes=report_bytes, test_result_bytes=test_result_bytes)
    write_json(args.output / "candidate.json", {
        "sources": {name: digest(raw) for name, raw in sources.items()},
        "manifest_sha256": digest((ROOT / "metadata/qualification/manifest.json").read_bytes()),
        "driver_sha256": digest(Path(__file__).read_bytes()),
        "coverage_scope_sha256": digest(Path(__file__).with_name("coverage.py").read_bytes()),
        "runner_sha256": digest(RUNNER.read_bytes()),
        "cosmic_ray": TOOL_VERSION, "python": sys.version,
    })
    frozen = args.output / "frozen"
    copy_source(frozen, sources)
    started = time.monotonic()
    rows, operators = enumerate_mutants(frozen, manifest["critical_files"])
    for name in manifest["critical_files"]:
        spans = annotation_spans(sources[name])
        for row in rows:
            if row["file"] == name:
                row["annotation_only"] = any(low <= tuple(row["start"]) and tuple(row["end"]) <= high
                                             for low, high in spans)
    scopes = {name: functions(sources[name]) for name in manifest["critical_files"]}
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
    for name in manifest["critical_files"]:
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
    if args.baseline_from:
        previous = json.loads((args.baseline_from / "candidate.json").read_text())
        current = json.loads((args.output / "candidate.json").read_text())
        for key in ("sources", "manifest_sha256", "runner_sha256", "cosmic_ray", "python"):
            if previous[key] != current[key]:
                raise ValueError("Passing baseline identity no longer matches " + key)
        healthy = json.loads((args.baseline_from / "baseline.json").read_text())
        write_json(args.output / "baseline-reuse.json", {"from": str(args.baseline_from),
                   "candidate_sha256": digest((args.baseline_from / "candidate.json").read_bytes()),
                   "baseline_sha256": digest((args.baseline_from / "baseline.json").read_bytes())})
    else:
        healthy = execute_tests(args.python, frozen, None, args.output / "baseline", args.timeout)
    write_json(args.output / "baseline.json", healthy)
    if classify(healthy) != "survived":
        raise SystemExit("Unmodified complete suite did not pass; no mutants executed")
    healthy_ids = set(healthy["report"]["discovered_ids"])
    if measured_ids is not None and measured_ids != healthy_ids:
        raise ValueError("Coverage measurement and passing baseline discover different tests")
    if args.baseline_only:
        print(json.dumps({"baseline": {key: healthy["report"][key]
                                      for key in ("discovered", "run", "successful", "elapsed")},
                          "output": str(args.output)}))
        return 0
    observed_ids = {test for lines in contexts["files"].values() for tests in lines.values() for test in tests if test}
    if not observed_ids.issubset(healthy_ids):
        raise ValueError("Coverage context tests are outside the passing baseline discovery")
    contexts["durations"] = {**contexts.get("durations", {}), **healthy["report"]["test_durations"]}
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

    def run(row: dict[str, Any]) -> dict[str, Any]:
        from cosmic_ray.mutating import mutate_code
        from cosmic_ray.plugins import get_operator

        worker = workers.get()
        path = worker / row["file"]
        directory = outcomes / row["id"]
        directory.mkdir()
        original = sources[row["file"]].decode("utf-8")
        begun = time.monotonic()
        record = {"id": row["id"], "file": row["file"], "tests": row["tests"],
                  "selection_reason": row["selection_reason"]}
        try:
            if list(worker.rglob("*.pyc")) or list(worker.rglob("__pycache__")):
                raise ValueError("Unexpected Python cache in mutation source snapshot")
            mutated = mutate_code(original, get_operator(row["operator"])(**row["arguments"]), row["occurrence"])
            if mutated is None or mutated == original:
                record["outcome"] = "unviable-no-change"
                return record
            record["mutant_sha256"] = digest(mutated.encode())
            (directory / "mutation.diff").write_text("".join(difflib.unified_diff(
                original.splitlines(keepends=True), mutated.splitlines(keepends=True),
                fromfile="a/" + row["file"], tofile="b/" + row["file"])))
            try:
                compile(mutated, row["file"], "exec")
            except (SyntaxError, ValueError, TypeError) as error:
                record["outcome"] = "unviable-syntax"
                record["reason"] = repr(error)
                return record
            path.write_text(mutated, encoding="utf-8")
            import_code = ("import sys,importlib;sys.path.insert(0," + repr(str(worker))
                           + ");importlib.import_module(" + repr(row["file"][:-3].replace("/", ".")) + ")")
            imported = process([str(args.python), "-I", "-B", "-c", import_code],
                               worker, min(args.timeout, 15), directory / "import.log")
            record["import"] = imported
            if imported["timeout"]:
                record["outcome"] = "timed-out-import"
                return record
            if imported["exit"] != 0:
                # Collection/import failure alone supplies no behavioral kill.
                # Exercise the actual startup role using a known valid source.
                # The causal source/diff/trace needs independent disposition.
                record["outcome"] = "startup-review-required"
                record_startup_probe(record, args.python, worker, directory, args.timeout)
                return record
            test_started: float = time.monotonic()
            outcome: str
            executions: list[dict[str, Any]]
            fixture_failures: list[dict[str, str]]
            outcome, executions, fixture_failures = execute_variant_tests(
                args.python, worker, row["tests"], healthy["report"]["discovered_ids"],
                directory, args.timeout, test_started)
            record["outcome"] = outcome
            record["executions"] = executions
            record["fixture_anchor_failures"] = fixture_failures
            if row["file"] == CLI_ENTRYPOINT and record["outcome"] == "startup-review-required":
                startup_budget: float = args.timeout - (time.monotonic() - test_started)
                if startup_budget > 0:
                    # A successful package import can coexist with a broken
                    # isolated script bootstrap. Preserve the original result.
                    record_startup_probe(record, args.python, worker, directory, startup_budget)
            if record["outcome"].startswith("unviable-test-"):
                record["setup_cli_positive"] = execute_tests(
                    args.python, worker, [SOURCE_STAGE_TEST],
                    directory / "setup-cli-positive", args.timeout)
                record["outcome"] = "setup-review-required"
            return record
        except Exception as error:
            record["outcome"] = "unviable-driver-exception"
            record["reason"] = repr(error)
            return record
        finally:
            path.write_bytes(sources[row["file"]])
            caches = [str(path.relative_to(worker)) for pattern in ("*.pyc", "__pycache__")
                      for path in worker.rglob(pattern)]
            record["unexpected_cache_files"] = caches
            if caches:
                record["outcome"] = "incomplete-source-cache-custody"
            record["elapsed"] = time.monotonic() - begun
            write_json(directory / "outcome.json", record)
            workers.put(worker)

    results = []
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures = [pool.submit(run, row) for row in selected]
        for future in as_completed(futures):
            results.append(future.result())
            if len(results) % 100 == 0:
                print(json.dumps({"completed": len(results), "selected": len(selected),
                                  "outcomes": dict(Counter(item["outcome"] for item in results))}), flush=True)
    reviews = apply_reviews(results, sources, args.reviewed_dispositions)
    write_json(args.output / "reviewed-dispositions.json", reviews)
    summary = {"selected": len(selected), "completed": len(results), "generated": len(rows),
               "elapsed": time.monotonic() - started, "equivalence_dispositions": reviews,
               **campaign_scores(rows, results, manifest["critical_files"],
                                 manifest["minimum_adjusted_mutation_percent"])}
    write_json(args.output / "summary.json", summary)
    print(json.dumps(summary, sort_keys=True))
    return 0 if summary["gate_satisfied"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
