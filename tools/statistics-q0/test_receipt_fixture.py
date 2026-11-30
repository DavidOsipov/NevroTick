"""Independent controls for the bounded Q-S04 synthetic SQL fixture."""

from __future__ import annotations

from dataclasses import replace
import sqlite3
import struct
from typing import Callable
import unittest
from unittest.mock import patch

import receipt_fixture as ingestion
import sql_fixture as family
import typed_fixture as boundary


_HISTORY: bytes = b"h" * 16
_PRODUCER: bytes = b"p" * 16
_SCHEMA: tuple[int, int] = (1, 2)
_EXACT: int = 9_007_199_254_740_993
_SOURCE: tuple[object, ...] = (_HISTORY, 1, "fixture", "source", "endpoint", b"d" * 32, "label")
_COVERAGE: tuple[object, ...] = (
    _HISTORY, 1, 1, 1, 1, b"n" * 16, (1, 4, b"\x7f\x00\x00\x01", 123, 1),
    b"p" * 32, b"c" * 16, b"f" * 32,
)
_TRANSPORT: tuple[object, ...] = (_HISTORY, 2, 1, 2) + _COVERAGE[4:]
Rows = tuple[ingestion.Row, ...]
EffectRows = tuple[Rows, ...]

# Digests were calculated independently from the literal seed and expected
# operation fields, with length-prefixed tuples, exact integers and REAL bits.
_DIGESTS: tuple[bytes, ...] = tuple(bytes.fromhex(value) for value in (
    "bd6820c7973287898344f4939f6ec8926d5deb61fbae7b8bbb80538904782d0d",
    "0972b476bd17e878110daf31d1e8732efe7006806280c1ed394af6927c17ec5e",
    "7c0cfbe0197688b024919fa2409c78000efd1d800867db0770e69cbc56e9e960",
))
_BATCH_IDS: tuple[bytes, ...] = tuple(bytes.fromhex(value) for value in (
    "00000000000000010000000000000004",
    "00000000000000050000000000000008",
    "00000000000000090000000000000009",
))


def _fact(sequence: int, started: int, observed: int,
          value: int | None, absence: int | None) -> tuple[object, ...]:
    return (sequence, bytes((sequence,)) * 16, bytes((sequence + 32,)) * 16,
            started, observed, value, absence)


_C1: ingestion._Envelope = ingestion._Envelope(
    _HISTORY, _PRODUCER, _SCHEMA, 1, 1, 2, 100, 200, (
        _fact(1, 101, 109, _EXACT, None),
        _fact(2, 110, 165, _EXACT + 2, None),
        _fact(3, 140, 205, None, 2),
        _fact(4, 180, 192, _EXACT + 4, None),
    ),
)
_C2: ingestion._Envelope = ingestion._Envelope(
    _HISTORY, _PRODUCER, _SCHEMA, 2, 1, 2, 200, 300, (
        _fact(5, 201, 215, 20, None),
        _fact(6, 211, 225, 28, None),
        _fact(7, 221, 307, None, 3),
        _fact(8, 289, 293, 24, None),
    ),
)
_C3: ingestion._Envelope = ingestion._Envelope(
    _HISTORY, _PRODUCER, _SCHEMA, 3, 1, 2, 300, 400, (
        _fact(9, 310, 319, None, 6),
    ),
)


def _owner() -> ingestion._Fixture:
    return ingestion._Fixture(_HISTORY, _PRODUCER, _SOURCE, _COVERAGE, _TRANSPORT)


def _observe(owner: ingestion._Fixture) -> EffectRows:
    """Inspect all effect tables without invoking the writer or its verifier."""
    commands: tuple[str, ...] = (
        "SELECT * FROM q_meta ORDER BY singleton",
        "SELECT * FROM producer_frontier ORDER BY singleton",
        "SELECT * FROM batch_receipt ORDER BY commit_seq",
        "SELECT * FROM quality_bucket ORDER BY bucket_id",
        "SELECT * FROM metric_summary ORDER BY bucket_id,metric_id,metric_context_id",
        "SELECT * FROM metric_absence_count ORDER BY bucket_id,metric_id,metric_context_id,reason",
    )
    result: list[Rows] = []
    for statement in commands:
        cursor: sqlite3.Cursor = owner._connection.execute(statement)
        try:
            result.append(tuple(cursor.fetchall()))
        finally:
            cursor.close()
    return tuple(result)


class ReceiptFixtureControls(unittest.TestCase):
    def _assert_acceptance(self, acceptance: ingestion._Acceptance, commit: int,
                           first: int, last: int) -> None:
        self.assertIs(type(acceptance), ingestion._Acceptance)
        self.assertEqual((acceptance.history, acceptance.producer, acceptance.first, acceptance.last,
                          acceptance.batch_id, acceptance.digest, acceptance.commit_seq),
                         (_HISTORY, _PRODUCER, first, last,
                          _BATCH_IDS[commit - 1], _DIGESTS[commit - 1], commit))

    def _assert_committed(self, owner: ingestion._Fixture, count: int) -> None:
        meta: Rows
        frontier: Rows
        receipts: Rows
        buckets: Rows
        metrics: Rows
        absences: Rows
        meta, frontier, receipts, buckets, metrics, absences = _observe(owner)
        self.assertEqual(meta, ((1, _HISTORY, 1, 2, count),))
        self.assertEqual(frontier, ((1, _PRODUCER, 1, (4, 8, 9)[count - 1],
                                     _BATCH_IDS[count - 1], _DIGESTS[count - 1], count),))
        self.assertEqual(receipts, (
            (_PRODUCER, _BATCH_IDS[0], 1, 4, _DIGESTS[0], 1),
            (_PRODUCER, _BATCH_IDS[1], 5, 8, _DIGESTS[1], 2),
            (_PRODUCER, _BATCH_IDS[2], 9, 9, _DIGESTS[2], 3),
        )[max(count - 2, 0):count])
        self.assertEqual(buckets, (
            (_HISTORY, 1, _PRODUCER, 1, 1, 4, 100, 200, 205, 1, 1),
            (_HISTORY, 2, _PRODUCER, 1, 5, 8, 200, 300, 307, 1, 2),
            (_HISTORY, 3, _PRODUCER, 1, 9, 9, 300, 400, 319, 1, 3),
        )[:count])
        self.assertEqual(metrics, (
            (_HISTORY, 1, 1, 2, 4, 3, _EXACT, _EXACT + 4, _EXACT, 2.0, 8.0, 2, 1),
            (_HISTORY, 2, 1, 2, 4, 3, 20, 28, 20, 4.0, 32.0, 2, 1),
            (_HISTORY, 3, 1, 2, 1, 0, None, None, None, None, None, 2, 0),
        )[:count])
        self.assertEqual(absences, (
            (_HISTORY, 1, 1, 2, 2, 1),
            (_HISTORY, 2, 1, 2, 3, 1),
            (_HISTORY, 3, 1, 2, 6, 1),
        )[:count])
        self.assertFalse(owner._connection.in_transaction)

    def test_apply_replay_and_prune(self) -> None:
        with _owner() as owner:
            self.assertIsNone(owner.read_family(_HISTORY, 2, 1))
            self._assert_acceptance(owner.submit(_C1), 1, 1, 4)
            self._assert_committed(owner, 1)

            class LostReply(Exception):
                pass

            def consume_round_with_lost_reply() -> None:
                owner.submit(_C2)
                raise LostReply

            with self.assertRaises(LostReply):
                consume_round_with_lost_reply()
            self._assert_committed(owner, 2)
            self._assert_acceptance(owner.submit(_C2), 2, 5, 8)
            self._assert_committed(owner, 2)
            self._assert_acceptance(owner.submit(_C3), 3, 9, 9)
            self._assert_committed(owner, 3)
            self._assert_acceptance(owner.submit(_C2), 2, 5, 8)
            with self.assertRaisesRegex(ValueError, "^ingestion-reconciliation-unavailable$"):
                owner.submit(_C1)
            self._assert_committed(owner, 3)

            excess: ingestion._Envelope = replace(
                _C3, bucket=4, cohort_start_ns=400, cohort_end_ns=500,
                facts=(_fact(10, 410, 419, 25, None),))
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-capacity$"):
                owner.submit(excess)
            self._assert_acceptance(owner.submit(_C3), 3, 9, 9)
            self._assert_committed(owner, 3)

            first: family._FamilyView | None = owner.read_family(_HISTORY, 2, 1)
            self.assertEqual(first.key, (_HISTORY, 1, 1, 2))
            self.assertEqual(first.absences, ((2, 1),))
            self.assertEqual((first.summary.schema, first.summary.representation_revision,
                              first.summary.evaluator, first.summary.population, first.summary.valid,
                              first.summary.original_observation_ns, first.summary.anchor_ns,
                              first.summary.age, first.summary.clock_authority),
                             ((1, 2), 2, 1, 4, 3, 205, _EXACT, "unknown", "unavailable"))
            self.assertEqual(struct.pack(">dd", first.summary.mean_delta_ns, first.summary.m2_ns2),
                             bytes.fromhex("40000000000000004020000000000000"))
            empty: family._FamilyView | None = owner.read_family(_HISTORY, 2, 3)
            self.assertEqual((empty.summary.status, empty.summary.population, empty.summary.valid,
                              empty.summary.anchor_ns, empty.absences),
                             ("no-valid-values", 1, 0, None, ((6, 1),)))

    def test_same_moments_changed_original_meaning_refuses(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            first: ingestion.Row
            second: ingestion.Row
            third: ingestion.Row
            fourth: ingestion.Row
            first, second, third, fourth = _C2.facts
            swapped: tuple[tuple[object, ...], ...] = (
                first[:5] + (28, None), second[:5] + (20, None), third, fourth,
            )
            changed_start: tuple[tuple[object, ...], ...] = (
                first[:3] + (202,) + first[4:], second, third, fourth,
            )
            changed_attempt: tuple[tuple[object, ...], ...] = (
                first[:2] + (b"Z" * 16,) + first[3:], second, third, fourth,
            )
            changed_observation: tuple[tuple[object, ...], ...] = (
                first[:4] + (216,) + first[5:], second, third, fourth,
            )
            for facts in (swapped, changed_start, changed_attempt, changed_observation):
                with self.subTest(facts=facts):
                    with self.assertRaisesRegex(ValueError, "^ingestion-conflicting-batch$"):
                        owner.submit(replace(_C2, facts=facts))
                    self._assert_committed(owner, 2)
            self._assert_acceptance(owner.submit(_C2), 2, 5, 8)
            self._assert_acceptance(owner.submit(_C3), 3, 9, 9)
            self._assert_committed(owner, 3)

    def test_fresh_interval_and_originals_are_checked_after_replay(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            original: ingestion.Row = _C3.facts[0]
            cases: tuple[tuple[str, tuple[object, ...]], ...] = (
                ("ingestion-sequence-gap", (10,) + original[1:]),
                ("ingestion-reconciliation-unavailable", (8,) + original[1:]),
                ("ingestion-previous-original", (9, _C1.facts[0][1]) + original[2:]),
                ("ingestion-previous-original", original[:2] + (_C1.facts[0][2],) + original[3:]),
                ("integer-type-or-range", (True,) + original[1:]),
                ("ingestion-cohort-or-duplicate-attempt", original[:3] + (400, 401) + original[5:]),
                ("general-fact-presence-or-reason", original[:5] + (1, 6)),
            )
            for reason, fact in cases:
                with self.subTest(reason=reason, fact=fact):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.submit(replace(_C3, facts=(fact,)))
                    self._assert_committed(owner, 2)
            for facts in (
                (_C3.facts[0], _C3.facts[0]),
                (_C3.facts[0], _fact(11, 321, 326, 50, None)),
                (original,) * 33,
            ):
                with self.subTest(facts=len(facts)):
                    with self.assertRaises(ValueError):
                        owner.submit(replace(_C3, facts=facts))
                    self._assert_committed(owner, 2)
            self._assert_acceptance(owner.submit(_C3), 3, 9, 9)
            self._assert_committed(owner, 3)

    def test_fresh_overlapping_cohort_refuses_and_earlier_disjoint_cohort_commits(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            overlapping: ingestion._Envelope = replace(
                _C2, cohort_start_ns=150, cohort_end_ns=250,
                facts=(_fact(5, 170, 203, 15, None),))
            before: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-overlapping-cohort$"):
                owner.submit(overlapping)
            self.assertEqual(_observe(owner), before)
            self._assert_committed(owner, 1)

            earlier: ingestion._Envelope = replace(
                _C2, cohort_start_ns=0, cohort_end_ns=100,
                facts=(_fact(5, 80, 85, 42, None),))
            accepted: ingestion._Acceptance = owner.submit(earlier)
            self.assertEqual((accepted.first, accepted.last, accepted.commit_seq), (5, 5, 2))
            self.assertEqual(_observe(owner)[3], (
                (_HISTORY, 1, _PRODUCER, 1, 1, 4, 100, 200, 205, 1, 1),
                (_HISTORY, 2, _PRODUCER, 1, 5, 5, 0, 100, 85, 1, 2),
            ))
            view: family._FamilyView | None = owner.read_family(_HISTORY, 2, 2)
            self.assertIsNotNone(view)
            self.assertEqual((view.summary.population, view.summary.valid,
                              view.summary.original_observation_ns, view.summary.anchor_ns),
                             (1, 1, 85, 42))

    def test_stored_overlapping_cohort_refuses_read_and_replay(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            owner._connection.execute(
                "UPDATE quality_bucket SET cohort_start_ns=150 WHERE bucket_id=2").close()
            changed: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-overlapping-cohort$"):
                owner.read_family(_HISTORY, 2, 1)
            with self.assertRaisesRegex(ValueError, "^ingestion-overlapping-cohort$"):
                owner.submit(_C1)
            self.assertEqual(_observe(owner), changed)
            owner._connection.execute(
                "UPDATE quality_bucket SET cohort_start_ns=200 WHERE bucket_id=2").close()
            self._assert_acceptance(owner.submit(_C2), 2, 5, 8)
            self._assert_committed(owner, 2)

    def test_generation_schema_context_seed_and_empty_reader_guards(self) -> None:
        with _owner() as owner:
            original: EffectRows = _observe(owner)
            for reason, envelope in (
                ("ingestion-current-owner", replace(_C1, history=b"X" * 16)),
                ("ingestion-current-owner", replace(_C1, producer=b"X" * 16)),
                ("ingestion-unsupported-schema", replace(_C1, schema=(1, 1))),
                ("ingestion-envelope-context", replace(_C1, transport_context=1)),
            ):
                with self.subTest(reason=reason):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.submit(envelope)
                    self.assertEqual(_observe(owner), original)
            for history, context in ((b"X" * 16, 2), (_HISTORY, 1)):
                with self.assertRaisesRegex(ValueError, "^ingestion-query-generation-or-context$"):
                    owner.read_family(history, context, 99)
            owner._connection.execute("UPDATE source_snapshot SET label='changed'").close()
            with self.assertRaisesRegex(ValueError, "^ingestion-redefined-seed$"):
                owner.read_family(_HISTORY, 2, 99)
            with self.assertRaisesRegex(ValueError, "^ingestion-redefined-seed$"):
                owner.submit(_C1)
            self.assertEqual(_observe(owner), original)
            owner._connection.execute("UPDATE source_snapshot SET label='label'").close()
            owner._connection.execute("PRAGMA ignore_check_constraints=ON").close()
            owner._connection.execute("UPDATE q_meta SET schema_minor=1").close()
            with self.assertRaisesRegex(ValueError, "^ingestion-schema-or-generation$"):
                owner.read_family(_HISTORY, 2, 99)
            owner._connection.execute("UPDATE q_meta SET schema_minor=2").close()
            owner._connection.execute("PRAGMA ignore_check_constraints=OFF").close()
            owner._connection.execute("CREATE VIEW incidental AS SELECT * FROM q_meta").close()
            with self.assertRaisesRegex(ValueError, "^ingestion-schema-catalog$"):
                owner.submit(_C1)
            owner._connection.execute("DROP VIEW incidental").close()
            self._assert_acceptance(owner.submit(_C1), 1, 1, 4)
            self._assert_committed(owner, 1)

    def test_retained_duplicate_checks_actual_family_and_current_seeds(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            owner._connection.execute(
                "UPDATE aggregate_context SET clock_segment_id=? WHERE context_id=2", (b"X" * 16,)).close()
            with self.assertRaisesRegex(ValueError, "^ingestion-redefined-seed$"):
                owner.submit(_C2)
            owner._connection.execute(
                "UPDATE aggregate_context SET clock_segment_id=? WHERE context_id=2", (b"c" * 16,)).close()
            owner._connection.execute(
                "UPDATE quality_bucket SET last_observation_ns=306 WHERE bucket_id=2").close()
            changed: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-family-readback$"):
                owner.submit(_C2)
            self.assertEqual(_observe(owner), changed)
            owner._connection.execute(
                "UPDATE quality_bucket SET last_observation_ns=307 WHERE bucket_id=2").close()
            self._assert_acceptance(owner.submit(_C2), 2, 5, 8)
            self._assert_committed(owner, 2)

    def test_sql_fault_after_all_writes_rolls_back_and_allows_retry(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            original: EffectRows = _observe(owner)
            family_check: Callable[[ingestion._Batch, int, int], None] = owner._check_family
            observed_staged_state: list[EffectRows] = []

            def fail_after_readback(batch: ingestion._Batch, commit: int, snapshot_commit: int) -> None:
                family_check(batch, commit, snapshot_commit)
                observed_staged_state.append(_observe(owner))
                owner._connection.execute("SELECT * FROM deliberate_missing_fixture_table").close()

            with patch.object(owner, "_check_family", side_effect=fail_after_readback):
                with self.assertRaisesRegex(sqlite3.OperationalError, "deliberate_missing_fixture_table"):
                    owner.submit(_C3)
            self.assertEqual(len(observed_staged_state), 1)
            staged: EffectRows = observed_staged_state[0]
            self.assertEqual(staged[0], ((1, _HISTORY, 1, 2, 3),))
            self.assertEqual(staged[1], ((1, _PRODUCER, 1, 9, _BATCH_IDS[2], _DIGESTS[2], 3),))
            self.assertEqual(tuple(row[-1] for row in staged[2]), (2, 3))
            self.assertEqual(staged[3][-1], (_HISTORY, 3, _PRODUCER, 1, 9, 9, 300, 400, 319, 1, 3))
            self.assertEqual(staged[4][-1], (_HISTORY, 3, 1, 2, 1, 0, None, None, None, None, None, 2, 0))
            self.assertEqual(staged[5][-1], (_HISTORY, 3, 1, 2, 6, 1))
            self.assertEqual(_observe(owner), original)
            self._assert_committed(owner, 2)
            self.assertIsNone(owner.read_family(_HISTORY, 2, 3))
            self._assert_acceptance(owner.submit(_C1), 1, 1, 4)
            self._assert_acceptance(owner.submit(_C3), 3, 9, 9)
            self._assert_committed(owner, 3)

    def test_commit_error_makes_further_operations_unavailable(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            original: EffectRows = _observe(owner)
            denied: list[str] = []

            def authorizer(action: int, operation: str, detail: str | None,
                           database: str | None, source: str | None) -> int:
                if action == sqlite3.SQLITE_TRANSACTION and operation == "COMMIT":
                    denied.append(operation)
                    return sqlite3.SQLITE_DENY
                return sqlite3.SQLITE_OK

            owner._connection.set_authorizer(authorizer)
            try:
                with self.assertRaisesRegex(ingestion.CommitUncertain, "^ingestion-commit-uncertain$") as failure:
                    owner.submit(_C2)
                self.assertIsInstance(failure.exception.__cause__, sqlite3.DatabaseError)
            finally:
                owner._connection.set_authorizer(None)
            self.assertEqual(denied, ["COMMIT"])
            self.assertEqual(_observe(owner), original)
            self.assertFalse(owner._connection.in_transaction)
            for action in (lambda: owner.submit(_C2), lambda: owner.read_family(_HISTORY, 2, 1)):
                with self.assertRaisesRegex(ValueError, "^ingestion-owner-unavailable$"):
                    action()

    def test_reported_commit_error_can_follow_sql_commit(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            execute: Callable[[str, ingestion.Row], None] = owner._execute
            committed: list[bool] = []

            def lose_commit_completion(statement: str, parameters: ingestion.Row = ()) -> None:
                execute(statement, parameters)
                if statement == "COMMIT":
                    committed.append(not owner._connection.in_transaction)
                    raise sqlite3.OperationalError("deliberate missing completion result")

            with patch.object(owner, "_execute", side_effect=lose_commit_completion):
                with self.assertRaisesRegex(ingestion.CommitUncertain, "^ingestion-commit-uncertain$"):
                    owner.submit(_C2)
            self.assertEqual(committed, [True])
            self._assert_committed(owner, 2)
            with self.assertRaisesRegex(ValueError, "^ingestion-owner-unavailable$"):
                owner.submit(_C2)
            self._assert_committed(owner, 2)

    def test_old_fixture_version_registry_refuses_ingestion(self) -> None:
        for schema, representation in (((1, 0), 1), ((1, 1), 2)):
            profile: boundary._Profile = boundary._profile(schema, representation, 1)
            self.assertEqual(boundary._version(schema, profile), schema)
            with self.assertRaisesRegex(ValueError, "^unsupported-schema$"):
                boundary._version(_SCHEMA, profile)
        with self.assertRaisesRegex(ValueError, "^unsupported-profile$"):
            boundary._profile(_SCHEMA, 2, 1)
