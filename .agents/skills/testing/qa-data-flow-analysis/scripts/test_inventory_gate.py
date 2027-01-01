"""Exercise the dependent launch boundary with local, synthetic QA receipts."""

import hashlib
import json
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import Mock

dispatch = runpy.run_path(str(Path(__file__).with_name("inventory_gate.py")))["run_after_inventory"]
ROWS = [["function", "scale", 10], ["call", "scale", 15], ["field", "seconds", 16]]
NAMES = ["kind", "role", "line"]


class InventoryGateTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.expected = self.root / "expectations.json"
        self.freeze(ROWS)
        self.status = {"exit_code": 0, "custody_pending": False}
        self.bqrs = self.root / "query.bqrs"
        self.bqrs.write_bytes(b"original query output")
        self.receipt = {**self.status, "bqrs_sha256": hashlib.sha256(self.bqrs.read_bytes()).hexdigest()}
        self.save("query.result.json", self.receipt)
        for name in ("info", "decode"):
            self.save(name + ".result.json", self.status)
        self.save("run-result.json", {"custody_pending": False})
        self.table(ROWS[::-1])
        self.pending = Mock(return_value=False)
        self.launch = Mock(return_value="launched")

    def save(self, name, value):
        (self.root / name).write_text(json.dumps(value), encoding="utf-8")

    def freeze(self, rows):
        self.save("expectations.json", {"inventory": {"columns": NAMES, "tuples": rows}})
        self.inputs = {"source": "fixture", "database": "db1", "queries": "model1",
                       "expectations.json": hashlib.sha256(self.expected.read_bytes()).hexdigest()}
        self.save("inputs.json", self.inputs)

    def table(self, rows, count=None, **options):
        def columns(kinds):
            return [dict(name=n, kind=k) for n, k in zip(NAMES, kinds, strict=True)]
        table = dict(name="#select", columns=columns("ssi"),
                     rows=len(rows) if count is None else count)
        self.save("info.json", {"result-sets": [table]})
        data = dict(columns=columns(["String", "String", "Integer"]), tuples=rows)
        self.save("decode.json", {"#select": {**data, **options}})

    def call(self):
        return dispatch(self.root, self.expected, current_inputs=lambda: self.inputs,
                        custody_pending=self.pending, launch=self.launch)

    def blocked(self):
        with self.assertRaises((OSError, ValueError, KeyError)):
            self.call()
        self.launch.assert_not_called()

    def test_complete_reordered_inventory_launches_once(self):
        self.assertEqual(self.call(), "launched")
        self.launch.assert_called_once_with()

    def test_missing_query_output_blocks_dispatch(self):
        self.bqrs.unlink()
        self.blocked()

    def test_substituted_output_after_decode(self):
        self.bqrs.write_bytes(b"different query bytes")
        self.blocked()

    def test_final_custody_read_cannot_replace_query_output(self):
        def retire():
            if self.pending.call_count == 2:
                self.bqrs.write_bytes(b"original query outpuT")
            return False

        self.pending.side_effect = retire
        self.blocked()

    def test_digest_is_required_on_the_original_query(self):
        for row in (self.status, {**self.status, "bqrs_sha256": "0" * 64}):
            with self.subTest(receipt=row):
                self.save("query.result.json", row)
                self.blocked()

    def test_even_a_bound_empty_file_is_not_inventory_evidence(self):
        self.bqrs.write_bytes(b"")
        self.save("query.result.json", {**self.status, "bqrs_sha256": hashlib.sha256(b"").hexdigest()})
        self.blocked()

    def test_linked_original_cannot_substitute_for_attempt_output(self):
        moved = self.bqrs.rename(self.root / "other.bqrs")
        self.bqrs.symlink_to(moved)
        self.blocked()
        self.bqrs.unlink()
        self.bqrs.hardlink_to(moved)
        self.blocked()

    def test_successful_commands_with_zero_rows(self):
        self.table([])
        self.blocked()

    def test_partial_extra_and_unfinished_page(self):
        for rows, count in [(ROWS[:2], 3), (ROWS[:2], 2), (ROWS, 4),
                            (ROWS + [["field", "hours", 20]], 4)]:
            self.table(rows, count)
            self.blocked()
        self.table(ROWS, next=100)
        self.blocked()

    def test_same_count_with_wrong_target_or_duplicate(self):
        for replacement in [["call", "other", 15], ROWS[0], ["call", "scale", 17]]:
            self.table([ROWS[0], replacement, ROWS[2]])
            self.blocked()

    def test_invalid_oracle_cannot_validate_itself(self):
        for rows in [[], ROWS + [ROWS[0]], [["field", "unit", True]], [["call", "scale"]]]:
            self.freeze(rows)
            self.table(rows)
            self.blocked()

    def test_schema_and_scalar_types_matter(self):
        self.table(ROWS, columns=[])
        self.blocked()
        self.table([ROWS[0], ROWS[1], ["field", "seconds", 16.0]])
        self.blocked()

    def test_failure_or_unretired_command_blocks_even_with_good_rows(self):
        for filename in ["query.result.json", "info.result.json", "decode.result.json",
                         "run-result.json"]:
            good = self.receipt if filename == "query.result.json" else self.status
            for bad in [{"exit_code": 1}, {"exit_code": False}, {"custody_pending": True},
                        {"failure": "deadline"}, {"retirement_failure": "timeout"}]:
                self.save(filename, {**good, **bad})
                self.blocked()
            self.save(filename, good)

    def test_missing_or_ambiguous_evidence(self):
        path = self.root / "query.result.json"
        path.unlink()
        self.blocked()
        # A last-key-wins reader would recover the complete successful receipt.
        ambiguous = '{"exit_code":1,' + json.dumps(self.receipt)[1:]
        path.write_text(ambiguous, encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "Duplicate JSON key"):
            self.call()
        self.launch.assert_not_called()

    def test_inputs_checked_again_on_resume(self):
        for key in ("database", "queries", "source"):
            original = self.inputs[key]
            self.inputs[key] = "changed"
            self.blocked()
            self.inputs[key] = original
        self.expected.write_bytes(self.expected.read_bytes() + b" ")
        self.blocked()

    def test_unconfirmed_retirement_before_and_during_check(self):
        for states in [[True], [None], [False, True]]:
            self.pending.side_effect = states
            self.blocked()

    def test_dependent_failure_propagates_once(self):
        self.launch.side_effect = TimeoutError("child deadline")
        with self.assertRaisesRegex(TimeoutError, "child deadline"):
            self.call()
        self.launch.assert_called_once_with()


if __name__ == "__main__":
    unittest.main()
