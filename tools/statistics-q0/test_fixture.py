"""Independent semantic and byte checks for the host-only Q0 inputs."""

from __future__ import annotations

from collections import Counter
from dataclasses import replace
from fractions import Fraction
import hashlib
import json
from pathlib import Path
import sys
import unittest
from typing import Any

HERE: Path = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import fixture
import oracle


METRICS: tuple[str, ...] = ("rtt_ns", "offset_ns", "uncertainty_ns")


def decode(data: bytes) -> dict[str, Any]:
    parsed: Any = json.loads(data)
    if not isinstance(parsed, dict):
        raise AssertionError("fixture envelope must be an object")
    return parsed


def values(rows: list[dict[str, Any]], metric_name: str) -> tuple[int, ...]:
    result: list[int] = []
    for row in rows:
        entry: dict[str, Any] = row[metric_name]
        if entry["presence"] == "value":
            value: Any = entry["ns"]
            if type(value) is not int:
                raise AssertionError("metric value must be an exact integer")
            result.append(value)
        elif entry["presence"] == "absent":
            if set(entry) != {"presence", "reason"} or not entry["reason"]:
                raise AssertionError("missing metric needs a reason, not zero/null")
        else:
            raise AssertionError("unknown metric presence")
    return tuple(result)


def projection(payload: dict[str, Any], source: int, metric_name: str) -> oracle.Population:
    rows: list[dict[str, Any]] = [row for row in payload["slots"] if row["source"] == source]
    return oracle.Population(
        metric=metric_name,
        history_generation=payload["history_generation"],
        source=source,
        run="pilot-0",
        context=0,
        catalogue_revision=1,
        evaluator_revision=1,
        frame=payload["metric_frames"][metric_name],
        covered_slots=frozenset(row["slot"] for row in rows),
        values=values(rows, metric_name),
    )


class Q0FixtureTests(unittest.TestCase):
    def test_literal_six_slot_ledger_and_presence(self) -> None:
        payload: dict[str, Any] = decode(fixture.ledger_bytes())
        rows: list[dict[str, Any]] = payload["slots"]
        self.assertEqual(payload["fixture"], "six-slot-ledger")
        self.assertEqual(payload["slot_count"], 6)
        self.assertEqual(len(rows), 6)
        actual: tuple[tuple[Any, ...], ...] = tuple(
            (row["slot"], row["status"], row["stage"], row["outcome_id"], row["measurement_id"],
             *[row[name].get("ns") for name in METRICS]) for row in rows
        )
        self.assertEqual(actual, oracle.LEDGER)
        self.assertEqual(sum(row["outcome_id"] is not None for row in rows), 5)
        self.assertEqual(sum(row["measurement_id"] is not None for row in rows), 2)
        self.assertEqual(tuple(len(values(rows, name)) for name in METRICS), (3, 2, 2))
        self.assertEqual(rows[-1]["offset_ns"], {"presence": "value", "ns": 0})
        self.assertEqual(rows[0]["rtt_ns"], {"presence": "absent", "reason": "telemetry-gap"})
        self.assertEqual(rows[1]["rtt_ns"], {"presence": "absent", "reason": "no-response"})
        self.assertEqual(rows[2]["offset_ns"], {"presence": "absent", "reason": "verification-rejected"})
        self.assertEqual(rows[3]["rtt_ns"], {"presence": "absent", "reason": "not-run"})

    def test_two_complete_disjoint_batches_and_numeric_oracle(self) -> None:
        all_slots: set[int] = set()
        combined: Counter[str] = Counter()
        for batch_index in (0, 1):
            payload: dict[str, Any] = decode(fixture.batch_bytes(batch_index))
            rows: list[dict[str, Any]] = payload["slots"]
            expected_slots: list[int] = list(range(batch_index * 1_600, (batch_index + 1) * 1_600))
            self.assertEqual(payload["schema"], "nevrotick-q0-no-raw-fixture-v1")
            self.assertEqual(payload["batch_id"], f"q0-batch-{batch_index}")
            self.assertEqual(payload["history_generation"], "q0-fixture-generation-1")
            self.assertEqual(payload["first_slot"], expected_slots[0])
            self.assertEqual(payload["slot_count"], 1_600)
            self.assertEqual([row["slot"] for row in rows], expected_slots)
            self.assertTrue(all_slots.isdisjoint(expected_slots))
            all_slots.update(expected_slots)
            categories: Counter[str] = Counter(row["status"] for row in rows)
            self.assertEqual(categories, oracle.BATCH_COUNTS)
            combined.update(categories)
            self.assertEqual(sum(row["outcome_id"] is not None for row in rows), 1_568)
            self.assertEqual(sum(row["measurement_id"] is not None for row in rows), 1_408)
            for name in METRICS:
                metric_values: tuple[int, ...] = values(rows, name)
                actual: tuple[int, int, int, int, int] = (
                    len(metric_values), sum(metric_values), sum(value * value for value in metric_values),
                    min(metric_values), max(metric_values),
                )
                self.assertEqual(actual, oracle.BATCH_METRICS[batch_index][name])
            for source in (0, 7, 15):
                source_rows: list[dict[str, Any]] = [row for row in rows if row["source"] == source]
                self.assertEqual(len(source_rows), 100)
                self.assertEqual(Counter(row["status"] for row in source_rows),
                                 {"telemetry-gap": 2, "timeout": 4, "verification-rejection": 4,
                                  "cancellation": 2, "success": 88})
                self.assertEqual({row["operator_label"] for row in source_rows}, {source // 4})
            self.assertEqual({row["context_label"] for row in rows}, {0})
            self.assertEqual({row["catalogue_revision"] for row in rows}, {1})
            self.assertEqual({row["run"] for row in rows}, {"pilot-0"})
        self.assertEqual(all_slots, set(range(3_200)))
        self.assertEqual(sum(combined.values()), 3_200)
        self.assertEqual(3_200 - combined["telemetry-gap"], 3_136)
        self.assertEqual(combined["success"], 2_816)

    def test_complete_byte_pins_and_changed_content(self) -> None:
        outputs: dict[str, bytes] = {
            "ledger": fixture.ledger_bytes(),
            "batch-0": fixture.batch_bytes(0),
            "batch-1": fixture.batch_bytes(1),
        }
        for name, data in outputs.items():
            expected_length: int
            expected_digest: str
            expected_length, expected_digest = oracle.BYTE_PINS[name]
            self.assertEqual(len(data), expected_length)
            self.assertEqual(hashlib.sha256(data).hexdigest(), expected_digest)
            self.assertNotEqual(hashlib.sha256(data + b" ").hexdigest(), expected_digest)
            self.assertNotEqual(hashlib.sha256(data[:-1]).hexdigest(), expected_digest)
        self.assertNotEqual(outputs["batch-0"], outputs["batch-1"])

    def test_metric_specific_compatibility_and_negative_neighbors(self) -> None:
        first: dict[str, Any] = decode(fixture.batch_bytes(0))
        second: dict[str, Any] = decode(fixture.batch_bytes(1))
        for name, expected_count in (("rtt_ns", 184), ("offset_ns", 176), ("uncertainty_ns", 176)):
            left: oracle.Population = projection(first, 7, name)
            right: oracle.Population = projection(second, 7, name)
            merged: oracle.Population = oracle.merge_disjoint(left, right)
            self.assertEqual(len(merged.covered_slots), 200)
            self.assertEqual(len(merged.values), expected_count)
            with self.assertRaisesRegex(ValueError, "overlapping"):
                oracle.merge_disjoint(left, left)  # duplicate credit / overlapping rollup
            with self.assertRaisesRegex(ValueError, "incompatible"):
                oracle.merge_disjoint(left, replace(right, history_generation="old-generation"))
            with self.assertRaisesRegex(ValueError, "incompatible"):
                oracle.merge_disjoint(left, replace(right, source=8))
        rtt_left: oracle.Population = projection(first, 7, "rtt_ns")
        rtt_right: oracle.Population = projection(second, 7, "rtt_ns")
        phase_left: oracle.Population = projection(first, 7, "offset_ns")
        phase_right: oracle.Population = projection(second, 7, "offset_ns")
        radius_left: oracle.Population = projection(first, 7, "uncertainty_ns")
        radius_right: oracle.Population = projection(second, 7, "uncertainty_ns")
        self.assertEqual(len(oracle.merge_disjoint(rtt_left, rtt_right).values), 184)
        with self.assertRaisesRegex(ValueError, "incompatible"):
            oracle.merge_disjoint(phase_left, replace(phase_right, frame="after-clock-step"))
        with self.assertRaisesRegex(ValueError, "incompatible"):
            oracle.merge_disjoint(radius_left, replace(radius_right, frame="different-uncertainty-meaning"))

    def test_exact_moment_and_integer_presence_controls(self) -> None:
        self.assertEqual(oracle.exact_moments((-20, 0, 20)),
                         (3, Fraction(0), Fraction(800), Fraction(400)))
        self.assertEqual(oracle.exact_moments(()), (0, None, None, None))
        large: int = 9_007_199_254_740_993
        self.assertEqual(oracle.exact_moments((large,)), (1, Fraction(large), Fraction(0), None))
        encoded: bytes = fixture.canonical_bytes({"value_ns": large, "zero_ns": 0, "absent": None})
        self.assertIn(b"9007199254740993", encoded)
        self.assertEqual(decode(encoded), {"value_ns": large, "zero_ns": 0, "absent": None})
        self.assertNotEqual(encoded, fixture.canonical_bytes({"value_ns": large - 1, "zero_ns": 0, "absent": None}))

    def test_reject_out_of_profile_and_boolean_indices(self) -> None:
        for slot in (-1, 3_200, True, 0.0):
            with self.assertRaises(ValueError):
                fixture.slot_record(slot)
        for batch_index in (-1, 2, True, 0.0):
            with self.assertRaises(ValueError):
                fixture.batch_bytes(batch_index)
        self.assertEqual(fixture.slot_record(3_199)["slot"], 3_199)
        self.assertEqual(decode(fixture.batch_bytes(1))["first_slot"], 1_600)


if __name__ == "__main__":
    unittest.main()
