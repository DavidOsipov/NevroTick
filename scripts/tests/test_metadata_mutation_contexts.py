"""Check metadata mutation selection without installing or running the mutator."""

from __future__ import annotations

import ast
import importlib.util
import json
from pathlib import Path
import tempfile
from typing import Any
import unittest


ROOT = Path(__file__).resolve().parents[2]
DRIVER = ROOT / "metadata/qualification/mutation.py"
SPEC = importlib.util.spec_from_file_location("metadata_mutation", DRIVER)
assert SPEC is not None and SPEC.loader is not None
MUTATION = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MUTATION)

FILE = "metadata/pipeline/generate.py"
LATE = "test_sample.SampleTests.test_late"
EARLY = "test_sample.SampleTests.test_early"
SOURCES = {name: b"\n" * 20 for name in MUTATION.CRITICAL_FILES}


class MutationContextsTests(unittest.TestCase):
    def setUp(self) -> None:
        workspace = tempfile.TemporaryDirectory(prefix="metadata-mutation-context-")
        self.addCleanup(workspace.cleanup)
        directory = Path(workspace.name)
        self.path = directory / "contexts.json"
        (directory / "test-result.json").write_text(
            json.dumps({"test_durations": {EARLY: 1.0, LATE: 2.0}}), encoding="utf-8"
        )

    def load(self, raw: object) -> dict:
        self.path.write_text(json.dumps(raw), encoding="utf-8")
        return MUTATION.load_contexts(self.path, SOURCES)

    def select(self, contexts: dict, line: int, functions: list[dict] | None = None) -> tuple:
        mutation = {"file": FILE, "start": [line, 0], "end": [line, 1]}
        return MUTATION.context_selection(mutation, contexts, {FILE: functions or []})

    def test_current_report_selects_exact_line_then_containing_function(self) -> None:
        contexts = self.load({LATE: {FILE: [3]}, "": {FILE: [2, 3]}, EARLY: {FILE: [3, 4]}})
        self.assertEqual(self.select(contexts, 3, [{"start": 2, "end": 4}]),
                         ([EARLY, LATE], "measured-mutated-line"))
        self.assertEqual(
            self.select(contexts, 5, [{"start": 4, "end": 6}]),
            ([EARLY], "measured-containing-function"),
        )

    def test_callable_declarations_require_the_complete_suite(self) -> None:
        sources: dict[str, bytes] = dict(SOURCES)
        sources[FILE] = (
            b"@decorate\ndef sample(\n    value: int = 0,\n    *, enabled: bool = False,\n"
            b") -> int:\n    return value\n\nasync def second(*, value=0):\n"
            b"    return value\n\noutside = 1\n\ndef inline(\n    flag=False) -> bool: return flag\n"
            b"async def single(): return None\n"
        )
        observations: dict[str, dict[str, list[int]]] = {
            EARLY: {FILE: [1, 2, 3, 4, 5, 8, 11, 13, 14, 15]},
            LATE: {FILE: [6, 9, 14, 15]},
            "": {FILE: [1, 2, 5, 8, 13, 14, 15]},
        }
        self.path.write_text(json.dumps(observations), encoding="utf-8")
        contexts: dict = MUTATION.load_contexts(self.path, sources)
        functions: list[dict[str, Any]] = MUTATION.functions(sources[FILE])
        for line in (1, 2, 3, 4, 5, 8, 13, 14, 15):
            with self.subTest(line=line):
                self.assertEqual(self.select(contexts, line, functions),
                                 (None, "complete-suite-function-declaration"))
        for line in (6, 9):
            self.assertEqual(self.select(contexts, line, functions), ([LATE], "measured-mutated-line"))
        self.assertEqual(self.select(contexts, 11, functions),
                         (None, "complete-suite-module-or-class-scope"))
        annotation: dict[str, object] = {
            "file": FILE, "start": [3, 11], "end": [3, 14], "annotation_only": True,
        }
        self.assertEqual(MUTATION.context_selection(annotation, contexts, {FILE: []}),
                         ([MUTATION.ANNOTATION_TEST], "independent-stdlib-authored-type-contract-readback"))

    def test_measured_module_and_class_values_require_the_complete_suite(self) -> None:
        sources: dict[str, bytes] = dict(SOURCES)
        sources[FILE] = (
            b"LIMIT = 1024 * 1024\nclass Limits:\n    COUNT = 8\n"
            b"    def allows(self, value):\n        return value < self.COUNT\n"
            b"\ndef allowed(value):\n    return value <= LIMIT\n"
        )
        observations: dict[str, dict[str, list[int]]] = {
            EARLY: {FILE: [1, 2, 3, 4, 7]},
            LATE: {FILE: [5, 8]},
            "": {FILE: [1, 2, 3, 4, 7]},
        }
        self.path.write_text(json.dumps(observations), encoding="utf-8")
        contexts: dict[str, Any] = MUTATION.load_contexts(self.path, sources)
        functions: list[dict[str, Any]] = MUTATION.functions(sources[FILE])
        for line in (1, 3):
            with self.subTest(line=line):
                self.assertEqual(self.select(contexts, line, functions),
                                 (None, "complete-suite-module-or-class-scope"))
        for line in (5, 8):
            with self.subTest(line=line):
                self.assertEqual(self.select(contexts, line, functions),
                                 ([LATE], "measured-mutated-line"))

    def test_field_registry_dispatches_to_its_actual_consumers(self) -> None:
        fields = "metadata/pipeline/fields.py"
        store = {
            "file": fields, "start": [11, 0], "end": [11, 1], "definition": "retained_store_field",
        }
        self.assertEqual(MUTATION.context_selection(store, {}, {fields: []}), (
            ["test_field_coverage.ExpandedFieldTests.test_store_history_is_not_an_active_source_requirement"],
            "independent-store-history-delivery",
        ))
        duplicate = {"file": fields, "start": [5, 0], "end": [5, 1], "definition": ""}
        tests, _ = MUTATION.context_selection(duplicate, {}, {fields: []})
        self.assertIn("test_field_coverage.ExpandedModelTests.test_registry_rejects_duplicate_keys_at_import", tests)
        self.assertIn(
            "test_field_coverage.ExpandedModelTests.test_complete_field_register_has_reviewed_shape_values_and_catalogue_binding",
            tests,
        )

    def test_ascii_guard_selection_requires_reviewed_operators_and_positions(self) -> None:
        name: str = "metadata/pipeline/text_policy.py"
        source: bytes = (ROOT / name).read_bytes()
        lines: list[str] = source.decode("utf-8").splitlines()
        syntax: int = lines.index("    if codepoint in (0x09, 0x0A, 0x0D):") + 1
        printable: int = lines.index("    if 0x20 <= codepoint <= 0x7E:") + 1
        expected: list[tuple[str, tuple[int, int], tuple[int, int]]] = [
            ("core/AddNot", (syntax, 7), (syntax, 38)),
            ("core/AddNot", (printable, 7), (printable, 32)),
            ("core/ReplaceFalseWithTrue", (syntax + 1, 15), (syntax + 1, 20)),
            ("core/ReplaceFalseWithTrue", (printable + 1, 15), (printable + 1, 20)),
            ("core/NumberReplacer", (syntax, 21), (syntax, 25)),
            ("core/NumberReplacer", (syntax, 27), (syntax, 31)),
            ("core/NumberReplacer", (syntax, 33), (syntax, 37)),
            ("core/NumberReplacer", (printable, 7), (printable, 11)),
            ("core/NumberReplacer", (printable, 28), (printable, 32)),
        ]
        suffix: str
        operator: str
        for suffix in ("Eq", "NotEq", "Lt", "Gt", "GtE", "Is", "IsNot"):
            operator = "core/ReplaceComparisonOperator_LtE_" + suffix
            expected.append((operator, (printable, 12), (printable, 14)))
            if suffix not in ("Is", "IsNot"):
                expected.append((operator, (printable, 25), (printable, 27)))
        self.assertCountEqual(MUTATION.ascii_guard_targets(source), expected)

        sources: dict[str, bytes] = {**SOURCES, name: source}
        contexts: dict[str, Any] = MUTATION.load_contexts(None, sources)
        contexts["files"][name] = {str(line): [LATE] for line in range(syntax, printable + 3)}
        scopes: dict[str, list[dict[str, Any]]] = {name: MUTATION.functions(source)}
        selected: tuple[list[str], str] = ([
            "test_text_policy.TextPolicyTests.test_ascii_guard_partitions_through_both_admission_paths"
        ], "independent-ascii-guard-partitions")
        start: tuple[int, int]
        end: tuple[int, int]
        for operator, start, end in expected:
            row: dict[str, Any] = {"file": name, "definition": "_forbidden", "operator": operator,
                                  "arguments": {}, "start": list(start), "end": list(end)}
            with self.subTest(operator=operator, start=start):
                self.assertEqual(MUTATION.context_selection(row, contexts, scopes), selected)

        original: dict[str, Any] = {"file": name, "definition": "_forbidden",
                                    "operator": "core/ReplaceComparisonOperator_LtE_Eq", "arguments": {},
                                    "start": [printable, 25], "end": [printable, 27]}
        measured: tuple[list[str], str] = ([LATE], "measured-mutated-line")
        overrides: dict[str, Any]
        for overrides in ({"operator": "core/ReplaceComparisonOperator_LtE_Is"},
                          {"operator": "core/ReplaceFalseWithTrue"},
                          {"arguments": {"value": 1}}, {"definition": "require_text"},
                          {"start": [printable, 26]}, {"end": [printable + 1, 20]},
                          {"start": [printable + 2, 7], "end": [printable + 2, 8]}):
            with self.subTest(overrides=overrides):
                self.assertEqual(MUTATION.context_selection({**original, **overrides}, contexts, scopes),
                                 measured)

        changed: bytes = source.replace(b"return index >= 0 and", b"return index > 0 and")
        self.assertNotEqual(changed, source)
        drifted: dict[str, Any] = MUTATION.load_contexts(None, {**sources, name: changed})
        drifted["files"] = contexts["files"]
        self.assertEqual(MUTATION.context_selection(original, drifted, scopes), measured)
        shifted: bytes = b"# unrelated header\n" + source
        shifted_targets: list[tuple[str, tuple[int, int], tuple[int, int]]] = [
            (operator, (start[0] + 1, start[1]), (end[0] + 1, end[1])) for operator, start, end in expected
        ]
        self.assertCountEqual(MUTATION.ascii_guard_targets(shifted), shifted_targets)

    def test_specialized_record_selection_covers_each_declared_record(self) -> None:
        """Every record assigned to the model tests must have a reviewed observer."""
        sources: dict[str, bytes] = {name: (ROOT / name).read_bytes() for name in MUTATION.CRITICAL_FILES}
        contexts: dict[str, Any] = MUTATION.load_contexts(None, sources)
        expected_owners: dict[str, set[str]] = {
            "metadata/pipeline/contract.py": {
                "Product", "Component", "PendingField", "InputDigest", "FieldValue", "EventProvider", "Metadata",
            },
            "metadata/pipeline/fields.py": {"FieldSpec"},
        }
        model_tests: list[str] = ["test_field_coverage.ExpandedModelTests." + method for method in (
            "test_all_record_types_reject_ordinary_assignment_and_deletion",
            "test_all_record_types_have_fixed_attribute_layout",
            "test_complete_field_register_has_reviewed_shape_values_and_catalogue_binding",
        )]
        self.assertEqual(set(contexts["record_spans"]), set(expected_owners))
        for name, expected in expected_owners.items():
            nodes: dict[str, ast.ClassDef] = {
                node.name: node for node in ast.parse(sources[name]).body
                if isinstance(node, ast.ClassDef) and node.name in expected
            }
            self.assertEqual(set(nodes), expected)
            spans: list[list[int]] = contexts["record_spans"][name]
            self.assertCountEqual(spans, [
                [min(decorator.lineno for decorator in node.decorator_list), node.end_lineno]
                for node in nodes.values()
            ])
            for first, _ in spans:
                with self.subTest(owner=name, line=first):
                    row: dict[str, object] = {"file": name, "start": [first, 0], "end": [first, 1], "definition": ""}
                    tests, reason = MUTATION.context_selection(row, contexts, {name: MUTATION.functions(sources[name])})
                    if name.endswith("/fields.py"):
                        self.assertEqual(tests, [*model_tests, MUTATION.REGISTRY_TEST])
                        self.assertEqual(reason, "independent-field-registry-import-and-model")
                    else:
                        self.assertEqual(tests, model_tests)
                        self.assertEqual(reason, "independent-record-immutability-layout-and-complete-registry-cohort")

    def test_preflight_snapshot_is_the_observation_consumed(self) -> None:
        original = json.dumps({EARLY: {FILE: [3]}}).encode()
        self.path.write_text(json.dumps({LATE: {FILE: [3]}}), encoding="utf-8")
        contexts = MUTATION.load_contexts(self.path, SOURCES, report_bytes=original)
        self.assertEqual(self.select(contexts, 3, [{"start": 1, "end": 5}]),
                         ([EARLY], "measured-mutated-line"))

    def test_legacy_file_map_remains_usable(self) -> None:
        for observation in ({"contexts": {"3": [LATE]}}, {"3": [LATE]}):
            with self.subTest(observation=observation):
                contexts = self.load({"files": {FILE: observation}})
                self.assertEqual(self.select(contexts, 3, [{"start": 1, "end": 5}]),
                                 ([LATE], "measured-mutated-line"))

    def test_unmeasured_and_global_only_lines_use_the_complete_suite(self) -> None:
        without_report = MUTATION.load_contexts(None, SOURCES)
        global_only = self.load({"": {FILE: [2]}})
        for contexts, line in ((without_report, 2), (global_only, 2), (global_only, 7)):
            with self.subTest(line=line):
                self.assertEqual(self.select(contexts, line, [{"start": 1, "end": 10}]),
                                 (None, "complete-suite-unmeasured-or-module-level-scope"))

    def test_malformed_supplied_reports_fail_instead_of_using_the_complete_suite(self) -> None:
        malformed = ({}, [], {LATE: []}, {LATE: {}}, {LATE: {"other.py": [3]}}, {LATE: {FILE: []}},
                     {LATE: {FILE: [True]}}, {LATE: {FILE: [0]}}, {LATE: {FILE: [21]}},
                     {LATE: {FILE: ["3"]}}, {"files": {}}, {"files": {FILE: {"no-line": [LATE]}}},
                     {"files": {FILE: {"3": [None]}}})
        for raw in malformed:
            with self.subTest(raw=raw), self.assertRaisesRegex(ValueError, "coverage context"):
                self.load(raw)

    def test_duplicate_context_key_is_rejected(self) -> None:
        self.path.write_text(f'{{"{LATE}": {{"{FILE}": [3]}}, "{LATE}": {{"{FILE}": [4]}}}}',
                             encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "coverage context"):
            MUTATION.load_contexts(self.path, SOURCES)


if __name__ == "__main__":
    unittest.main()
