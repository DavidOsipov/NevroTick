"""Independent controls for the bounded Q-S04 synthetic SQL fixture."""

from __future__ import annotations

from dataclasses import replace
import sqlite3
import struct
import threading
from typing import Callable
import unittest
from unittest.mock import patch

import receipt_fixture as ingestion
import sql_fixture as family
import typed_fixture as boundary


_HISTORY: bytes = b"h" * 16
_PRODUCER: bytes = b"p" * 16
_SUCCESSOR: bytes = b"s" * 16
_CLOCK_SEGMENT: bytes = b"c" * 16
_SCHEMA: tuple[int, int] = (1, 6)
_EXACT: int = 9_007_199_254_740_993
_SOURCE: tuple[object, ...] = (_HISTORY, 1, "fixture", "source", "endpoint", b"d" * 32, "label")
_COVERAGE: tuple[object, ...] = (
    _HISTORY, 1, 1, 1, 1, b"n" * 16, (1, 4, b"\x7f\x00\x00\x01", 123, 1),
    b"p" * 32, _CLOCK_SEGMENT, b"f" * 32,
)
_TRANSPORT: tuple[object, ...] = (_HISTORY, 2, 1, 2) + _COVERAGE[4:]
Rows = tuple[ingestion.Row, ...]
EffectRows = tuple[Rows, ...]

# Digests were calculated independently from the literal seed and expected
# operation fields, with length-prefixed tuples, exact integers and REAL bits.
_DIGESTS: tuple[bytes, ...] = tuple(bytes.fromhex(value) for value in (
    "167f2e950bb8c35824520f52f116e834e833a78e6cf8d70b9ffac302dfe1f9ae",
    "6b04f6779e2a27a622a9ef040d7700903e99b2433995f3b6cb09b4ff49a41ca0",
    "a91dc66a09a82ebe7cd831c7b6406da0c3a53d8afacd6ca12504db5ecbfaf67e",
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
_S1: ingestion._Envelope = ingestion._Envelope(
    _HISTORY, _SUCCESSOR, _SCHEMA, 11, 1, 2, 300, 400, (
        (1,) + _fact(17, 301, 310, 12, None)[1:],
        (2,) + _fact(18, 311, 330, 18, None)[1:],
        (3,) + _fact(19, 340, 405, None, 4)[1:],
        (4,) + _fact(20, 380, 391, 15, None)[1:],
    ),
)
_S2: ingestion._Envelope = ingestion._Envelope(
    _HISTORY, _SUCCESSOR, _SCHEMA, 12, 1, 2, 400, 500, (
        (5,) + _fact(21, 410, 419, None, 7)[1:],
    ),
)
_PREFIX_GAP: ingestion._CoverageGap = ingestion._CoverageGap((200, 220), "exact", 2, "exact", 5, 6)
_PREFIX_C2: ingestion._Envelope = replace(_C2, cohort_start_ns=220,
                                          facts=_C2.facts[2:], gap=_PREFIX_GAP)
_LOSS_GAP: ingestion._CoverageGap = ingestion._CoverageGap((200, 300), "exact", 4, "exact", 5, 8)
_LOSS_C2: ingestion._LossEnvelope = ingestion._LossEnvelope(
    _HISTORY, _PRODUCER, _SCHEMA, 1, _LOSS_GAP)
_EMPTY_SUCCESSOR: Rows = ((1, _SUCCESSOR, 1, 0, None, None, 0),)


def _owner(*, successor: object = None) -> ingestion._Fixture:
    return ingestion._Fixture(_HISTORY, _PRODUCER, _SOURCE, _COVERAGE, _TRANSPORT, successor=successor)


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
        self.assertEqual(meta, ((1, _HISTORY, 1, 6, count),))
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
                             ((1, 6), 2, 1, 4, 3, 205, _EXACT, "unknown", "unavailable"))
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

    def test_latest_health_uses_original_window_and_preserves_no_valid_values(self) -> None:
        with _owner() as owner:
            self.assertIsNone(owner.read_latest_health(_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100))
            latest: ingestion._Envelope = replace(
                _C1, cohort_start_ns=300, cohort_end_ns=400,
                facts=(_fact(1, 310, 319, None, 6),))
            earlier: ingestion._Envelope = replace(
                _C2, cohort_start_ns=200, cohort_end_ns=300,
                facts=(_fact(2, 270, 435, 44, None),))
            narrower: ingestion._Envelope = replace(
                _C3, cohort_start_ns=400, cohort_end_ns=450,
                facts=(_fact(3, 420, 427, 66, None),))
            owner.submit(latest)
            owner.submit(earlier)
            owner.submit(narrower)
            before: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            view: ingestion._HealthView | None = owner.read_latest_health(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100)
            assert view is not None
            self.assertEqual((view.producer, view.clock_segment, view.window, view.last_commit_seq,
                              view.family.key, view.family.absences),
                             (_PRODUCER, _CLOCK_SEGMENT, (300, 400), 1,
                              (_HISTORY, 1, 1, 2), ((6, 1),)))
            summary: boundary._Advisory = view.family.summary
            self.assertEqual((summary.schema, summary.evaluator, summary.coverage, summary.population,
                              summary.valid, summary.anchor_ns, summary.original_observation_ns,
                              summary.status, summary.age, summary.authentication,
                              summary.eligibility, summary.clock_authority),
                             (_SCHEMA, 1, 1, 1, 0, None, 319, "no-valid-values", "unknown",
                              "unavailable", "unavailable", "unavailable"))
            narrow: ingestion._HealthView | None = owner.read_latest_health(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 50)
            assert narrow is not None
            self.assertEqual((narrow.window, narrow.last_commit_seq, narrow.family.summary.anchor_ns),
                             ((400, 450), 3, 66))
            self.assertIsNone(owner.read_latest_health(_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 101))
            self.assertEqual(_observe(owner), before)
            self.assertEqual(owner._connection.total_changes, changes)
            self.assertFalse(owner._connection.in_transaction)

    def test_latest_health_rejects_invalid_or_foreign_comparison_domain(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            before: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            cases: tuple[tuple[str, tuple[object, object, object, object, object]], ...] = (
                ("ingestion-health-domain", (b"x" * 16, _PRODUCER, 2, _CLOCK_SEGMENT, 100)),
                ("ingestion-health-domain", (_HISTORY, _SUCCESSOR, 2, _CLOCK_SEGMENT, 100)),
                ("ingestion-health-domain", (_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100)),
                ("ingestion-health-domain", (_HISTORY, _PRODUCER, 2, b"x" * 16, 100)),
                ("identity-type-or-length", (_HISTORY, bytearray(_PRODUCER), 2, _CLOCK_SEGMENT, 100)),
                ("integer-type-or-range", (_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 0)),
                ("integer-type-or-range", (_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, True)),
                ("integer-type-or-range", (_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 1 << 63)),
            )
            for reason, query in cases:
                with self.subTest(reason=reason, query=query):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.read_latest_health(*query)
                    self.assertFalse(owner._connection.in_transaction)
            self.assertIsNotNone(
                owner.read_latest_health(_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100))
            self.assertEqual(_observe(owner), before)
            self.assertEqual(owner._connection.total_changes, changes)

    def test_latest_health_uses_current_producer_and_keeps_exact_historical_read(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            owner.submit(_C1)
            owner.rotate(_C1, _SUCCESSOR)
            rotated: EffectRows = _observe(owner)
            self.assertIsNone(
                owner.read_latest_health(_HISTORY, _SUCCESSOR, 2, _CLOCK_SEGMENT, 100))
            with self.assertRaisesRegex(ValueError, "^ingestion-health-domain$"):
                owner.read_latest_health(_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100)
            self.assertEqual(_observe(owner), rotated)
            # This successor window is earlier, so time alone would pick the retired one.
            earlier: ingestion._Envelope = replace(
                _S1, cohort_start_ns=0, cohort_end_ns=100,
                facts=((1,) + _fact(17, 10, 19, 77, None)[1:],))
            owner.submit(earlier)
            before: EffectRows = _observe(owner)
            view: ingestion._HealthView | None = owner.read_latest_health(
                _HISTORY, _SUCCESSOR, 2, _CLOCK_SEGMENT, 100)
            assert view is not None
            self.assertEqual((view.producer, view.window, view.last_commit_seq,
                              view.family.key, view.family.summary.anchor_ns),
                             (_SUCCESSOR, (0, 100), 2, (_HISTORY, 11, 1, 2), 77))
            history: family._FamilyView | None = owner.read_family(_HISTORY, 2, 1)
            assert history is not None
            self.assertEqual((history.key, history.summary.anchor_ns), ((_HISTORY, 1, 1, 2), _EXACT))
            self.assertEqual(_observe(owner), before)

    def test_latest_health_refuses_corrupt_latest_family_without_falling_back(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            before: EffectRows = _observe(owner)
            owner._connection.execute(
                "UPDATE metric_absence_count SET count=2 WHERE bucket_id=2").close()
            changed: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^metric-population$"):
                owner.read_latest_health(_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100)
            self.assertEqual(_observe(owner), changed)
            self.assertFalse(owner._connection.in_transaction)
            owner._connection.execute(
                "UPDATE metric_absence_count SET count=1 WHERE bucket_id=2").close()
            healthy: ingestion._HealthView | None = owner.read_latest_health(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100)
            assert healthy is not None
            self.assertEqual((healthy.window, healthy.last_commit_seq, healthy.family.summary.valid),
                             ((200, 300), 2, 3))
            self.assertEqual(_observe(owner), before)

    def test_compatible_windows_use_elapsed_order_and_preserve_original_families(self) -> None:
        with _owner() as owner:
            latest: ingestion._Envelope = replace(
                _C2, facts=(_fact(1, 210, 219, None, 6),))
            earlier: ingestion._Envelope = replace(
                _C1, facts=(_fact(2, 110, 335, _EXACT, None),))
            after_gap: ingestion._Envelope = replace(
                _C3, cohort_start_ns=400, cohort_end_ns=500,
                facts=(_fact(3, 410, 419, 10, None),))
            owner.submit(latest)
            owner.submit(earlier)
            owner.submit(after_gap)
            before: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            views: tuple[ingestion._HealthView, ...] = owner.read_compatible_windows(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 500, limit=3)
            self.assertEqual(tuple((view.producer, view.clock_segment, view.window,
                                    view.last_commit_seq, view.family.key) for view in views), (
                (_PRODUCER, _CLOCK_SEGMENT, (100, 200), 2, (_HISTORY, 1, 1, 2)),
                (_PRODUCER, _CLOCK_SEGMENT, (200, 300), 1, (_HISTORY, 2, 1, 2)),
                (_PRODUCER, _CLOCK_SEGMENT, (400, 500), 3, (_HISTORY, 3, 1, 2)),
            ))
            older_summary: boundary._Advisory = views[0].family.summary
            self.assertEqual((older_summary.anchor_ns, older_summary.original_observation_ns,
                              older_summary.age, older_summary.eligibility, older_summary.clock_authority),
                             (_EXACT, 335, "unknown", "unavailable", "unavailable"))
            empty_summary: boundary._Advisory = views[1].family.summary
            self.assertEqual((empty_summary.status, empty_summary.original_observation_ns,
                              empty_summary.valid, empty_summary.anchor_ns, views[1].family.absences),
                             ("no-valid-values", 219, 0, None, ((6, 1),)))
            # The endpoints touch both neighbors but intersect neither.
            self.assertEqual(owner.read_compatible_windows(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 300, 400, limit=1), ())
            self.assertEqual(owner.read_compatible_windows(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 300, limit=2), views[:2])
            self.assertEqual(_observe(owner), before)
            self.assertEqual(owner._connection.total_changes, changes)
            self.assertFalse(owner._connection.in_transaction)

    def test_compatible_windows_refuse_partial_mixed_and_over_limit_selection(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            owner.submit(replace(_C3, cohort_end_ns=350))
            before: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            for start, end, limit, reason in (
                (101, 200, 1, "ingestion-comparison-window"),
                (100, 199, 1, "ingestion-comparison-window"),
                (200, 350, 2, "ingestion-comparison-window"),
                (100, 300, 1, "ingestion-comparison-limit"),
            ):
                with self.subTest(start=start, end=end, limit=limit):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.read_compatible_windows(
                            _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, start, end, limit=limit)
                    self.assertFalse(owner._connection.in_transaction)
            narrow: tuple[ingestion._HealthView, ...] = owner.read_compatible_windows(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 50, 300, 350, limit=1)
            self.assertEqual(tuple((view.window, view.last_commit_seq) for view in narrow), (((300, 350), 3),))
            self.assertEqual(_observe(owner), before)
            self.assertEqual(owner._connection.total_changes, changes)

    def test_compatible_windows_require_exact_current_domain_and_finite_request(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            before: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            cases: tuple[tuple[tuple[object, ...], object, str], ...] = (
                ((b"x" * 16, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 200), 1, "ingestion-comparison-domain"),
                ((_HISTORY, _SUCCESSOR, 2, _CLOCK_SEGMENT, 100, 100, 200), 1, "ingestion-comparison-domain"),
                ((_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 100, 200), 1, "ingestion-comparison-domain"),
                ((_HISTORY, _PRODUCER, 2, b"x" * 16, 100, 100, 200), 1, "ingestion-comparison-domain"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 0, 100, 200), 1, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, -1, 200), 1, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, True, 200), 1, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 100), 1, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 99), 1, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 1 << 63), 1, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 200), 0, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 200), True, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 200), 4, "ingestion-comparison-limit"),
            )
            for args, limit, reason in cases:
                with self.subTest(args=args, limit=limit):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.read_compatible_windows(*args, limit=limit)
                    self.assertFalse(owner._connection.in_transaction)
            self.assertEqual(len(owner.read_compatible_windows(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 0, (1 << 63) - 1, limit=3)), 1)
            self.assertEqual(_observe(owner), before)
            self.assertEqual(owner._connection.total_changes, changes)

    def test_compatible_windows_exclude_retired_history_after_rotation(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            owner.submit(_C1)
            owner.rotate(_C1, _SUCCESSOR)
            self.assertEqual(owner.read_compatible_windows(
                _HISTORY, _SUCCESSOR, 2, _CLOCK_SEGMENT, 100, 100, 400, limit=1), ())
            owner.submit(_S1)
            before: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-comparison-domain$"):
                owner.read_compatible_windows(_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 400, limit=2)
            views: tuple[ingestion._HealthView, ...] = owner.read_compatible_windows(
                _HISTORY, _SUCCESSOR, 2, _CLOCK_SEGMENT, 100, 100, 400, limit=1)
            self.assertEqual(tuple((view.producer, view.window, view.last_commit_seq) for view in views),
                             ((_SUCCESSOR, (300, 400), 2),))
            history: family._FamilyView | None = owner.read_family(_HISTORY, 2, 1)
            assert history is not None
            self.assertEqual(history.summary.anchor_ns, _EXACT)
            self.assertEqual(_observe(owner), before)

    def test_compatible_windows_refuse_corrupt_later_family_without_partial_result(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            original: EffectRows = _observe(owner)
            owner._connection.execute("UPDATE metric_absence_count SET count=2 WHERE bucket_id=2").close()
            corrupted: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            with self.assertRaisesRegex(ValueError, "^metric-population$"):
                owner.read_compatible_windows(_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 300, limit=2)
            self.assertEqual(_observe(owner), corrupted)
            self.assertEqual(owner._connection.total_changes, changes)
            self.assertFalse(owner._connection.in_transaction)
            owner._connection.execute("UPDATE metric_absence_count SET count=1 WHERE bucket_id=2").close()
            healthy: tuple[ingestion._HealthView, ...] = owner.read_compatible_windows(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 300, limit=2)
            self.assertEqual(tuple(view.last_commit_seq for view in healthy), (1, 2))
            self.assertEqual(_observe(owner), original)

    def test_generation_schema_context_seed_and_empty_reader_guards(self) -> None:
        with _owner() as owner:
            original: EffectRows = _observe(owner)
            for reason, envelope in (
                ("ingestion-current-owner", replace(_C1, history=b"X" * 16)),
                ("ingestion-current-owner", replace(_C1, producer=b"X" * 16)),
                ("ingestion-unsupported-schema", replace(_C1, schema=(1, 1))),
                ("ingestion-unsupported-schema", replace(_C1, schema=(1, 3))),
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
            owner._connection.execute("UPDATE q_meta SET schema_minor=3").close()
            with self.assertRaisesRegex(ValueError, "^ingestion-schema-or-generation$"):
                owner.read_family(_HISTORY, 2, 99)
            owner._connection.execute("UPDATE q_meta SET schema_minor=6").close()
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
            self.assertEqual(staged[0], ((1, _HISTORY, 1, 6, 3),))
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
        with _owner() as owner:
            before: tuple[EffectRows, Rows] = (_observe(owner), _gap_rows(owner))
            for old in (replace(_C1, schema=(1, 5)), replace(_LOSS_C2, schema=(1, 5))):
                with self.assertRaisesRegex(ValueError, "^ingestion-unsupported-schema$"):
                    owner.submit(old)
            self.assertEqual((_observe(owner), _gap_rows(owner)), before)


def _event_rows(owner: ingestion._Fixture) -> Rows:
    """Observe physical event writes independently of the Q-S05 projection."""
    cursor: sqlite3.Cursor = owner._connection.execute(
        "SELECT * FROM diagnostic_event ORDER BY recorded_commit_seq,producer_id,event_seq"
    )
    try:
        return tuple(cursor.fetchall())
    finally:
        cursor.close()


def _gap_rows(owner: ingestion._Fixture) -> Rows:
    """Read physical gap writes without invoking the Q-S05 projection."""
    cursor: sqlite3.Cursor = owner._connection.execute("SELECT * FROM coverage_gap ORDER BY gap_id")
    try:
        return tuple(cursor.fetchall())
    finally:
        cursor.close()


class CoverageViewControls(unittest.TestCase):
    def test_stored_cohort_overlap_with_loss_refuses_every_reader(self) -> None:
        descriptive: ingestion._Envelope = replace(
            _C1, gap=ingestion._CoverageGap((200, 300), "lower-bound", 2, "coalesced"))
        loss_only: bool
        for loss_only in (False, True):
            with self.subTest(loss_only=loss_only), _owner() as owner:
                owner.submit(_C1 if loss_only else descriptive)
                if loss_only:
                    owner.submit(_LOSS_C2)
                health: ingestion._HealthView | None = owner.read_latest_health(
                    _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100)
                self.assertIsNotNone(health)
                self.assertEqual(health.window, (100, 200))
                compatible: tuple[ingestion._HealthView, ...] = owner.read_compatible_windows(
                    _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 300, limit=1)
                self.assertEqual(tuple(view.window for view in compatible), ((100, 200),))
                coverage: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                    _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 300, limit=2)
                self.assertEqual(tuple((span.window, span.kind) for span in coverage), (
                    ((100, 200), "available"), ((200, 300), "recorded-gap"),
                ))

                # Preserve width, last observation, counts and receipt meaning;
                # only the cross-table cohort/loss admission rule can reject it.
                owner._connection.execute(
                    "UPDATE quality_bucket SET cohort_start_ns=150,cohort_end_ns=250 WHERE bucket_id=1").close()
                altered: tuple[EffectRows, Rows] = (_observe(owner), _gap_rows(owner))
                changes: int = owner._connection.total_changes
                reads: tuple[tuple[str, Callable[[], object]], ...] = (
                    ("health", lambda: owner.read_latest_health(
                        _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100)),
                    ("comparison", lambda: owner.read_compatible_windows(
                        _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 300, limit=1)),
                    ("coverage", lambda: owner.read_coverage(
                        _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 300, limit=2)),
                )
                name: str
                read: Callable[[], object]
                for name, read in reads:
                    with self.subTest(reader=name):
                        with self.assertRaisesRegex(ValueError, "^ingestion-coverage-gap-overlap$"):
                            read()
                        self.assertEqual((_observe(owner), _gap_rows(owner)), altered)
                        self.assertEqual(owner._connection.total_changes, changes)
                        self.assertFalse(owner._connection.in_transaction)
                owner._connection.execute(
                    "UPDATE quality_bucket SET cohort_start_ns=100,cohort_end_ns=200 WHERE bucket_id=1").close()
                self.assertEqual(owner.read_latest_health(
                    _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100), health)
                self.assertEqual(owner.read_compatible_windows(
                    _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 100, 300, limit=1), compatible)
                self.assertEqual(owner.read_coverage(
                    _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 300, limit=2), coverage)

    def test_cohort_and_other_producers_loss_can_overlap_after_rotation(self) -> None:
        predecessor_gap: bool
        for predecessor_gap in (True, False):
            with self.subTest(predecessor_gap=predecessor_gap), _owner(successor=_SUCCESSOR) as owner:
                gap: ingestion._CoverageGap = ingestion._CoverageGap(
                    (200, 300) if predecessor_gap else (100, 200), "unknown", None, "exact")
                predecessor: ingestion._Envelope = replace(_C1, gap=gap if predecessor_gap else None)
                successor: ingestion._Envelope = replace(
                    _S1, cohort_start_ns=200, cohort_end_ns=300,
                    facts=((1,) + _fact(17, 210, 219, 77, None)[1:],),
                    gap=None if predecessor_gap else gap)
                owner.submit(predecessor)
                owner.rotate(predecessor, _SUCCESSOR)
                owner.submit(successor)
                before: tuple[EffectRows, Rows] = (_observe(owner), _gap_rows(owner))
                health: ingestion._HealthView | None = owner.read_latest_health(
                    _HISTORY, _SUCCESSOR, 2, _CLOCK_SEGMENT, 100)
                self.assertIsNotNone(health)
                self.assertEqual((health.producer, health.window, health.family.summary.anchor_ns),
                                 (_SUCCESSOR, (200, 300), 77))
                self.assertEqual(owner.read_compatible_windows(
                    _HISTORY, _SUCCESSOR, 2, _CLOCK_SEGMENT, 100, 200, 300, limit=1), (health,))
                spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                    _HISTORY, _SUCCESSOR, 1, _CLOCK_SEGMENT, 100, 300, limit=2)
                self.assertEqual(tuple((span.window, span.kind) for span in spans), (
                    ((100, 200), "unknown" if predecessor_gap else "recorded-gap"),
                    ((200, 300), "available"),
                ))
                self.assertEqual(owner.read_family(_HISTORY, 2, 1).summary.anchor_ns, _EXACT)
                self.assertEqual((_observe(owner), _gap_rows(owner)), before)

    def test_loss_only_commit_has_no_provider_cohort(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            prior: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-unsupported-schema$"):
                owner.submit(replace(_LOSS_C2, schema=(1, 5)))
            accepted: ingestion._Acceptance = owner.submit(_LOSS_C2)
            after: EffectRows = _observe(owner)
            self.assertEqual((accepted.first, accepted.last, accepted.commit_seq), (5, 8, 2))
            self.assertEqual((after[0], after[1][0][3], after[2][-1][:4]),
                             (((1, _HISTORY, 1, 6, 2),), 8,
                              (_PRODUCER, _BATCH_IDS[1], 5, 8)))
            self.assertEqual((len(after[3]), len(after[4]), len(after[5])),
                             (len(prior[3]), len(prior[4]), len(prior[5])))
            self.assertEqual(owner._state(None).fact_count, 4)
            self.assertEqual(_gap_rows(owner), ((
                2, _HISTORY, _PRODUCER, 1, 5, 8, 200, 300,
                4, "exact", "storage-loss", 2, 2, "exact", 1,
            ),))
            health: ingestion._HealthView | None = owner.read_latest_health(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100)
            self.assertEqual((health.window, health.family.summary.population), ((100, 200), 4))
            spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 400, limit=3)
            self.assertEqual(tuple((span.window, span.kind) for span in spans), (
                ((100, 200), "available"), ((200, 300), "recorded-gap"),
                ((300, 400), "unknown"),
            ))
            self.assertEqual(spans[1].gap, ingestion._RecordedGap(_PRODUCER, 2, _LOSS_GAP, True))
            self.assertEqual(owner.submit(_LOSS_C2), accepted)
            self.assertIsNone(owner.read_family(_HISTORY, 2, 2))
            with self.assertRaisesRegex(ValueError, "^ingestion-conflicting-batch$"):
                owner.submit(replace(_LOSS_C2, gap=replace(_LOSS_GAP, window=(201, 300))))
            owner.submit(_C3)
            newest: ingestion._HealthView | None = owner.read_latest_health(
                _HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100)
            self.assertEqual((newest.window, newest.family.summary.population), ((300, 400), 1))
            self.assertEqual(owner._state(None).fact_count, 5)

    def test_loss_only_first_commit_survives_pruning_and_rejects_corruption(self) -> None:
        first_gap: ingestion._CoverageGap = ingestion._CoverageGap((100, 200), "exact", 4, "exact", 1, 4)
        loss: ingestion._LossEnvelope = replace(_LOSS_C2, gap=first_gap)
        changes: tuple[str, ...] = (
            "UPDATE coverage_gap SET first_seq=2,last_seq=5 WHERE gap_id=1",
            "UPDATE coverage_gap SET is_loss_only=0 WHERE gap_id=1",
            "DELETE FROM coverage_gap WHERE gap_id=1",
        )
        for statement in changes:
            with self.subTest(statement=statement), _owner() as owner:
                accepted: ingestion._Acceptance = owner.submit(loss)
                owner.submit(_C2)
                owner.submit(_C3)
                self.assertEqual(tuple(row[-1] for row in _observe(owner)[2]), (2, 3))
                self.assertEqual((accepted.first, accepted.last, accepted.commit_seq), (1, 4, 1))
                self.assertEqual(owner._state(None).fact_count, 5)
                self.assertIsNone(owner.read_family(_HISTORY, 2, 1))
                self.assertEqual(owner.read_family(_HISTORY, 2, 2).summary.population, 4)
                spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                    _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 400, limit=3)
                self.assertEqual(tuple((span.window, span.kind) for span in spans), (
                    ((100, 200), "recorded-gap"), ((200, 300), "available"),
                    ((300, 400), "available"),
                ))
                with self.assertRaisesRegex(ValueError, "^ingestion-reconciliation-unavailable$"):
                    owner.submit(loss)
                owner._connection.execute(statement).close()
                altered: tuple[EffectRows, Rows] = (_observe(owner), _gap_rows(owner))
                reason: str = ("ingestion-cohort-count" if "is_loss_only=0" in statement
                               or statement.startswith("DELETE") else "ingestion-cohort-interval")
                with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                    owner.read_coverage(_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT,
                                        100, 400, limit=3)
                with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                    owner.read_family(_HISTORY, 2, 2)
                self.assertEqual((_observe(owner), _gap_rows(owner)), altered)

    def test_loss_only_lineage_survives_real_tip_handoff(self) -> None:
        first_gap: ingestion._CoverageGap = ingestion._CoverageGap((100, 200), "exact", 4, "exact", 1, 4)
        loss: ingestion._LossEnvelope = replace(_LOSS_C2, gap=first_gap)
        with _owner(successor=_SUCCESSOR) as owner:
            owner.submit(loss)
            with self.assertRaisesRegex(ValueError, "^ingestion-rotation-tip$"):
                owner.rotate(_C1, _SUCCESSOR)
            tip: ingestion._Acceptance = owner.submit(_C2)
            owner.rotate(_C2, _SUCCESSOR)
            successor: ingestion._Acceptance = owner.submit(_S1)
            self.assertEqual((tip.commit_seq, successor.commit_seq), (2, 3))
            self.assertEqual(tuple(row[-1] for row in _observe(owner)[2]), (2, 3))
            self.assertEqual(owner._state(2).fact_count, 8)
            self.assertEqual(owner.read_family(_HISTORY, 2, 2).summary.population, 4)
            spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _SUCCESSOR, 1, _CLOCK_SEGMENT, 100, 400, limit=2)
            self.assertEqual(tuple((span.window, span.kind) for span in spans), (
                ((100, 300), "unknown"), ((300, 400), "available"),
            ))
            self.assertEqual(owner.submit(_S1), successor)
            with self.assertRaisesRegex(ValueError, "^ingestion-current-owner$"):
                owner.submit(loss)
            owner._connection.execute("DELETE FROM coverage_gap WHERE gap_id=1").close()
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-count$"):
                owner.read_family(_HISTORY, 2, 2)

    def test_pruned_ordinary_cohort_cannot_be_reclassified_as_loss_only(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            owner.submit(_C3)
            self.assertEqual(tuple(row[-1] for row in _observe(owner)[2]), (2, 3))
            owner._connection.execute("DELETE FROM metric_absence_count WHERE bucket_id=1").close()
            owner._connection.execute("DELETE FROM metric_summary WHERE bucket_id=1").close()
            owner._connection.execute("DELETE FROM quality_bucket WHERE bucket_id=1").close()
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-count$"):
                owner.read_family(_HISTORY, 2, 2)

    def test_loss_only_exact_32_bound_and_invalid_shape_preserve_state(self) -> None:
        full: ingestion._LossEnvelope = replace(_LOSS_C2, gap=ingestion._CoverageGap(
            (0, 100), "exact", 32, "exact", 1, 32))
        over: ingestion._LossEnvelope = replace(full, gap=replace(full.gap, count=33, last_seq=33))
        invalid: tuple[tuple[ingestion._LossEnvelope, str], ...] = (
            (over, "ingestion-coverage-gap-sequence"),
            (replace(full, gap=replace(full.gap, first_seq=None, last_seq=None,
                                       count_state="unknown", count=None)), "ingestion-loss-sequence-required"),
            (replace(full, gap=replace(full.gap, first_seq=None)), "ingestion-coverage-gap-shape"),
            (replace(full, gap=replace(full.gap, precision="coalesced")),
             "ingestion-coverage-gap-sequence"),
            (replace(full, coverage_context=2), "ingestion-envelope-context"),
        )
        with _owner() as owner:
            before: tuple[EffectRows, Rows] = (_observe(owner), _gap_rows(owner))
            for candidate, reason in invalid:
                with self.subTest(reason=reason):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.submit(candidate)
                    self.assertEqual((_observe(owner), _gap_rows(owner)), before)
            accepted: ingestion._Acceptance = owner.submit(full)
            self.assertEqual((accepted.first, accepted.last, owner._state(None).fact_count), (1, 32, 0))
            self.assertEqual(owner.submit(full), accepted)
            self.assertEqual(_observe(owner)[3:6], ((), (), ()))

    def test_loss_only_precommit_fault_rolls_back_with_no_family(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            before: tuple[EffectRows, Rows] = (_observe(owner), _gap_rows(owner))
            execute: Callable[[str, ingestion.Row], None] = owner._execute
            staged: list[tuple[EffectRows, Rows]] = []

            def fail_after_staging(statement: str, parameters: ingestion.Row = ()) -> None:
                execute(statement, parameters)
                if statement == "UPDATE q_meta SET last_commit_seq=? WHERE singleton=1":
                    staged.append((_observe(owner), _gap_rows(owner)))
                    raise sqlite3.OperationalError("loss-only staged fault")

            with patch.object(owner, "_execute", side_effect=fail_after_staging):
                with self.assertRaisesRegex(sqlite3.OperationalError, "^loss-only staged fault$"):
                    owner.submit(_LOSS_C2)
            self.assertEqual(len(staged), 1)
            self.assertEqual((staged[0][0][0][0][-1], staged[0][0][1][0][3],
                              staged[0][0][3:6], staged[0][1][0][-1]),
                             (2, 8, before[0][3:6], 1))
            self.assertEqual((_observe(owner), _gap_rows(owner)), before)
            self.assertFalse(owner._connection.in_transaction)
            accepted: ingestion._Acceptance = owner.submit(_LOSS_C2)
            self.assertEqual(owner.submit(_LOSS_C2), accepted)

    def test_loss_only_uncertain_commit_blocks_reuse(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            execute: Callable[[str, ingestion.Row], None] = owner._execute
            completed: list[bool] = []

            def lose_commit_result(statement: str, parameters: ingestion.Row = ()) -> None:
                execute(statement, parameters)
                if statement == "COMMIT":
                    completed.append(not owner._connection.in_transaction)
                    raise sqlite3.OperationalError("loss-only commit result unavailable")

            with patch.object(owner, "_execute", side_effect=lose_commit_result):
                with self.assertRaisesRegex(ingestion.CommitUncertain, "^ingestion-commit-uncertain$"):
                    owner.submit(_LOSS_C2)
            self.assertEqual(completed, [True])
            self.assertEqual((_observe(owner)[0][0][-1], _gap_rows(owner)[0][-1]), (2, 1))
            for action in (lambda: owner.submit(_LOSS_C2),
                           lambda: owner.read_coverage(_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT,
                                                       200, 300, limit=1)):
                with self.assertRaisesRegex(ValueError, "^ingestion-owner-unavailable$"):
                    action()

    def test_known_skipped_prefix_advances_receipt_without_fabricating_provider_facts(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            receipt: ingestion._Acceptance = owner.submit(_PREFIX_C2)
            self.assertEqual((receipt.first, receipt.last, receipt.batch_id, receipt.commit_seq),
                             (5, 8, _BATCH_IDS[1], 2))
            self.assertEqual(_observe(owner)[1][0][3], 8)
            self.assertEqual(_observe(owner)[3][-1][4:6], (7, 8))
            self.assertEqual(_observe(owner)[4][-1][4:6], (2, 1))
            self.assertEqual(_gap_rows(owner), ((
                2, _HISTORY, _PRODUCER, 1, 5, 6, 200, 220,
                2, "exact", "storage-loss", 2, 2, "exact", 0,
            ),))
            self.assertEqual(owner.submit(_PREFIX_C2), receipt)
            owner.submit(_C3)
            self.assertEqual([row[-1] for row in _observe(owner)[2]], [2, 3])
            self.assertEqual(owner.submit(_PREFIX_C2), receipt)
            self.assertEqual(owner.read_family(_HISTORY, 2, 2).summary.population, 2)

    def test_skipped_prefix_rejects_missing_partial_overlapping_and_changed_replay(self) -> None:
        changed_boundary: ingestion._Envelope = replace(
            _C2, cohort_start_ns=210, facts=_C2.facts[1:],
            gap=ingestion._CoverageGap((200, 210), "exact", 1, "exact", 5, 5))
        cases: tuple[tuple[ingestion._Envelope, str], ...] = (
            (replace(_PREFIX_C2, gap=None), "ingestion-sequence-gap"),
            (replace(_PREFIX_C2, gap=replace(_PREFIX_GAP, last_seq=5, count=1)),
             "ingestion-coverage-gap-prefix"),
            (replace(_PREFIX_C2, gap=replace(_PREFIX_GAP, first_seq=4, count=3)),
             "ingestion-reconciliation-unavailable"),
            (replace(_PREFIX_C2, gap=replace(_PREFIX_GAP, first_seq=6, count=1)),
             "ingestion-sequence-gap"),
            (replace(_PREFIX_C2, gap=replace(_PREFIX_GAP, count=3)),
             "ingestion-coverage-gap-sequence"),
            (replace(_PREFIX_C2, gap=replace(_PREFIX_GAP, first_seq=None)),
             "ingestion-coverage-gap-shape"),
            (replace(_PREFIX_C2, gap=replace(_PREFIX_GAP, precision="coalesced")),
             "ingestion-coverage-gap-sequence"),
        )
        with _owner() as owner:
            owner.submit(_C1)
            before: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            invalid: ingestion._Envelope
            reason: str
            for invalid, reason in cases:
                with self.subTest(reason=reason, gap=invalid.gap):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.submit(invalid)
                    self.assertEqual((_observe(owner), _gap_rows(owner)), (before, ()))
            self.assertEqual(owner._connection.total_changes, changes)
            receipt: ingestion._Acceptance = owner.submit(_PREFIX_C2)
            self.assertEqual(changed_boundary.facts[0][0], 6)
            self.assertEqual((receipt.first, receipt.last, receipt.batch_id), (5, 8, _BATCH_IDS[1]))
            effects: EffectRows = _observe(owner)
            stored: Rows = _gap_rows(owner)
            for invalid in (changed_boundary, replace(_PREFIX_C2, gap=replace(_PREFIX_GAP, window=(200, 219)))):
                with self.subTest(invalid=invalid.gap):
                    with self.assertRaisesRegex(ValueError, "^ingestion-conflicting-batch$"):
                        owner.submit(invalid)
                    self.assertEqual((_observe(owner), _gap_rows(owner)), (effects, stored))
            owner.submit(_C3)
            with self.assertRaisesRegex(ValueError, "^ingestion-conflicting-batch$"):
                owner.submit(changed_boundary)
            self.assertEqual(owner.submit(_PREFIX_C2), receipt)

    def test_skipped_prefix_obeys_combined_32_position_cap(self) -> None:
        exact_gap: ingestion._CoverageGap = ingestion._CoverageGap((0, 100), "exact", 31, "exact", 1, 31)
        exact: ingestion._Envelope = replace(_C1, facts=(_fact(32, 101, 109, 12, None),), gap=exact_gap)
        over: ingestion._Envelope = replace(
            exact, facts=(_fact(33, 101, 109, 12, None),),
            gap=replace(exact_gap, last_seq=32, count=32))
        with _owner() as owner:
            original: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-coverage-gap-prefix$"):
                owner.submit(over)
            self.assertEqual((_observe(owner), _gap_rows(owner)), (original, ()))
            receipt: ingestion._Acceptance = owner.submit(exact)
            self.assertEqual((receipt.first, receipt.last), (1, 32))
            self.assertEqual(_observe(owner)[3][0][4:6], (32, 32))
            self.assertEqual(_observe(owner)[4][0][4:6], (1, 1))
            self.assertEqual(owner.submit(exact), receipt)

    def test_skipped_prefix_survives_rotation_pruning_and_stored_boundary_check(self) -> None:
        successor_gap: ingestion._CoverageGap = ingestion._CoverageGap((200, 330), "exact", 2, "exact", 1, 2)
        successor_batch: ingestion._Envelope = replace(
            _S1, cohort_start_ns=330, facts=_S1.facts[2:], gap=successor_gap)
        with _owner(successor=_SUCCESSOR) as owner:
            owner.submit(_C1)
            owner.rotate(_C1, _SUCCESSOR)
            receipt: ingestion._Acceptance = owner.submit(successor_batch)
            self.assertEqual((receipt.producer, receipt.first, receipt.last), (_SUCCESSOR, 1, 4))
            owner.submit(_S2)
            self.assertEqual([row[-1] for row in _observe(owner)[2]], [2, 3])
            self.assertEqual(owner.submit(successor_batch), receipt)
            self.assertEqual(owner.read_family(_HISTORY, 2, 11).summary.population, 2)
            self.assertEqual(_gap_rows(owner)[0][1:6], (_HISTORY, _SUCCESSOR, 1, 1, 2))
            owner._connection.execute(
                "UPDATE coverage_gap SET first_seq=2,last_seq=3 WHERE gap_id=2").close()
            changed: Rows = _gap_rows(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-interval$"):
                owner.read_family(_HISTORY, 2, 11)
            self.assertEqual(_gap_rows(owner), changed)
            owner._connection.execute(
                "UPDATE coverage_gap SET first_seq=1,last_seq=2 WHERE gap_id=2").close()
            self.assertEqual(owner.submit(successor_batch), receipt)
            owner._connection.execute("DELETE FROM coverage_gap WHERE gap_id=2").close()
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-interval$"):
                owner.read_family(_HISTORY, 2, 11)

    def test_pruned_prefix_receipt_retains_checked_family_and_gap(self) -> None:
        first_gap: ingestion._CoverageGap = ingestion._CoverageGap(
            (100, 120), "exact", 2, "exact", 1, 2)
        first_batch: ingestion._Envelope = replace(
            _C1, cohort_start_ns=120, facts=_C1.facts[2:], gap=first_gap)
        changes: tuple[str, ...] = (
            "UPDATE coverage_gap SET first_seq=2,last_seq=3 WHERE gap_id=1",
            "DELETE FROM coverage_gap WHERE gap_id=1",
        )
        for statement in changes:
            with self.subTest(statement=statement), _owner() as owner:
                first: ingestion._Acceptance = owner.submit(first_batch)
                owner.submit(_C2)
                owner.submit(_C3)
                self.assertEqual(tuple(row[-1] for row in _observe(owner)[2]), (2, 3))
                self.assertEqual((first.first, first.last, first.commit_seq), (1, 4, 1))
                self.assertEqual(_gap_rows(owner)[0][4:6], (1, 2))

                retained: family._FamilyView | None = owner.read_family(_HISTORY, 2, 1)
                self.assertIsNotNone(retained)
                self.assertEqual((retained.summary.population, retained.summary.valid,
                                  retained.absences), (2, 1, ((2, 1),)))
                spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                    _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 400, limit=4)
                self.assertEqual(tuple((span.window, span.kind) for span in spans), (
                    ((100, 120), "recorded-gap"),
                    ((120, 200), "available"),
                    ((200, 300), "available"),
                    ((300, 400), "available"),
                ))
                self.assertEqual(spans[0].gap, ingestion._RecordedGap(_PRODUCER, 1, first_gap))
                self.assertEqual(spans[1].cohort, ingestion._CoverageCohort(1, 3, 4, 205, 1))

                owner._connection.execute(statement).close()
                altered: tuple[EffectRows, Rows] = (_observe(owner), _gap_rows(owner))
                with self.assertRaisesRegex(ValueError, "^ingestion-cohort-interval$"):
                    owner.read_family(_HISTORY, 2, 1)
                with self.assertRaisesRegex(ValueError, "^ingestion-cohort-interval$"):
                    owner.read_coverage(_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT,
                                        100, 400, limit=4)
                self.assertEqual((_observe(owner), _gap_rows(owner)), altered)

    def test_pruned_prefix_predecessor_survives_producer_rotation(self) -> None:
        prefix: ingestion._CoverageGap = ingestion._CoverageGap(
            (100, 120), "exact", 2, "exact", 1, 2)
        predecessor: ingestion._Envelope = replace(
            _C1, cohort_start_ns=120, facts=_C1.facts[2:], gap=prefix)
        with _owner(successor=_SUCCESSOR) as owner:
            first: ingestion._Acceptance = owner.submit(predecessor)
            self.assertEqual((first.producer, first.first, first.last, first.commit_seq),
                             (_PRODUCER, 1, 4, 1))
            owner.rotate(predecessor, _SUCCESSOR)
            successor: ingestion._Acceptance = owner.submit(_S1)
            owner.submit(_S2)

            # Rotation does not make the predecessor's missing observations
            # available to the successor, even after its receipt is pruned.
            self.assertEqual(tuple(row[-1] for row in _observe(owner)[2]), (2, 3))
            stored_gaps: Rows = _gap_rows(owner)
            self.assertEqual(len(stored_gaps), 1)
            self.assertEqual(stored_gaps[0][1:6], (_HISTORY, _PRODUCER, 1, 1, 2))
            historical: family._FamilyView | None = owner.read_family(_HISTORY, 2, 1)
            self.assertIsNotNone(historical)
            self.assertEqual((historical.summary.population, historical.summary.valid,
                              historical.absences), (2, 1, ((2, 1),)))
            self.assertEqual((successor.producer, successor.commit_seq), (_SUCCESSOR, 2))
            spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _SUCCESSOR, 1, _CLOCK_SEGMENT, 100, 500, limit=3)
            self.assertEqual(tuple((span.window, span.kind) for span in spans), (
                ((100, 300), "unknown"),
                ((300, 400), "available"),
                ((400, 500), "available"),
            ))

            owner._connection.execute(
                "UPDATE coverage_gap SET first_seq=2,last_seq=3 WHERE gap_id=1").close()
            altered: tuple[EffectRows, Rows] = (_observe(owner), _gap_rows(owner))
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-interval$"):
                owner.read_family(_HISTORY, 2, 1)
            self.assertEqual((_observe(owner), _gap_rows(owner)), altered)

    def test_skipped_prefix_and_real_family_roll_back_together(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            prior: EffectRows = _observe(owner)
            staged: list[tuple[EffectRows, Rows]] = []

            def fail_after_staging(batch: ingestion._Batch, commit: int, snapshot_commit: int) -> None:
                staged.append((_observe(owner), _gap_rows(owner)))
                raise sqlite3.OperationalError("prefix transaction fault")

            with patch.object(owner, "_check_family", side_effect=fail_after_staging):
                with self.assertRaisesRegex(sqlite3.OperationalError, "^prefix transaction fault$"):
                    owner.submit(_PREFIX_C2)
            self.assertEqual(len(staged), 1)
            effects: EffectRows
            gaps: Rows
            effects, gaps = staged[0]
            self.assertEqual((effects[0][0][-1], effects[1][0][3], effects[2][-1][2:4]),
                             (2, 8, (5, 8)))
            self.assertEqual((effects[3][-1][4:6], effects[4][-1][4:6], gaps[0][4:6]),
                             ((7, 8), (2, 1), (5, 6)))
            self.assertEqual((_observe(owner), _gap_rows(owner)), (prior, ()))
            self.assertFalse(owner._connection.in_transaction)
            receipt: ingestion._Acceptance = owner.submit(_PREFIX_C2)
            self.assertEqual(owner.submit(_PREFIX_C2), receipt)

    def test_submitted_gap_appears_only_after_its_own_batch(self) -> None:
        gap: ingestion._CoverageGap = ingestion._CoverageGap((200, 300), "lower-bound", 2, "coalesced")
        batch: ingestion._Envelope = replace(_C1, gap=gap)
        expected: Rows = ((1, _HISTORY, _PRODUCER, 1, None, None, 200, 300,
                           2, "lower-bound", "storage-loss", 1, 1, "coalesced", 0),)
        with _owner() as owner:
            before: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 200, 300, limit=1)
            self.assertEqual(tuple(span.kind for span in before), ("unknown",))
            self.assertEqual(_gap_rows(owner), ())
            first: ingestion._Acceptance = owner.submit(batch)
            after: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 200, 300, limit=1)
            self.assertEqual(after, (ingestion._CoverageSpan(
                (200, 300), "recorded-gap", ingestion._RecordedGap(_PRODUCER, 1, gap)),))
            self.assertEqual(_gap_rows(owner), expected)
            self.assertEqual((first.first, first.last, first.commit_seq), (1, 4, 1))
            self.assertEqual(first.batch_id, _BATCH_IDS[0])
            self.assertNotEqual(first.digest, _DIGESTS[0])
            effects: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            self.assertEqual(owner.submit(batch), first)
            changed: ingestion._CoverageGap | None
            for changed in (None, replace(gap, count=3), replace(gap, window=(220, 300)),
                            replace(gap, count_state="exact"), replace(gap, precision="exact")):
                with self.subTest(changed=changed):
                    with self.assertRaisesRegex(ValueError, "^ingestion-conflicting-batch$"):
                        owner.submit(replace(batch, gap=changed))
            self.assertEqual((_observe(owner), _gap_rows(owner), owner._connection.total_changes),
                             (effects, expected, changes))

    def test_retained_telemetry_explicit_loss_and_unknown_are_distinct(self) -> None:
        gap: ingestion._CoverageGap = ingestion._CoverageGap((200, 300), "lower-bound", 2, "coalesced")
        failed: ingestion._Envelope = replace(_C3, facts=(_fact(5, 310, 431, None, 6),))
        with _owner() as owner:
            owner.submit(_C1)
            receipt: ingestion._Acceptance = owner.submit(replace(failed, gap=gap))
            before: EffectRows = _observe(owner)
            gaps: Rows = _gap_rows(owner)
            changes: int = owner._connection.total_changes
            spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 50, 500, limit=5)
            self.assertEqual(tuple((span.window, span.kind) for span in spans), (
                ((50, 100), "unknown"),
                ((100, 200), "available"),
                ((200, 300), "recorded-gap"),
                ((300, 400), "available"),
                ((400, 500), "unknown"),
            ))
            self.assertEqual(spans[1].cohort, ingestion._CoverageCohort(1, 1, 4, 205, 1))
            self.assertEqual(spans[2].gap, ingestion._RecordedGap(_PRODUCER, 2, gap))
            self.assertEqual(spans[3].cohort, ingestion._CoverageCohort(3, 5, 5, 431, 2))
            self.assertIsNone(spans[4].gap)
            self.assertIsNone(spans[4].cohort)
            self.assertEqual((receipt.first, receipt.last, receipt.commit_seq), (5, 5, 2))
            self.assertEqual(before[4][-1][4:6], (1, 0))
            self.assertEqual(before[5][-1], (_HISTORY, 3, 1, 2, 6, 1))
            self.assertEqual((_observe(owner), _gap_rows(owner), owner._connection.total_changes),
                             (before, gaps, changes))

        with _owner() as owner:
            owner.submit(_C1)
            owner.submit(failed)
            spans = owner.read_coverage(_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 400, limit=3)
            self.assertEqual((spans[1].window, spans[1].kind, spans[1].gap), ((200, 300), "unknown", None))

    def test_refuses_partial_facts_foreign_domains_and_excess_output(self) -> None:
        gap: ingestion._CoverageGap = ingestion._CoverageGap((200, 300), "exact", 2, "exact")
        with _owner() as owner:
            owner.submit(replace(_C1, gap=gap))
            before: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            cases: tuple[tuple[tuple[object, ...], object, str], ...] = (
                ((b"x" * 16, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 400), 3, "ingestion-coverage-domain"),
                ((_HISTORY, _SUCCESSOR, 1, _CLOCK_SEGMENT, 100, 400), 3, "ingestion-coverage-domain"),
                ((_HISTORY, _PRODUCER, 2, _CLOCK_SEGMENT, 100, 400), 3, "ingestion-coverage-domain"),
                ((_HISTORY, _PRODUCER, 1, b"x" * 16, 100, 400), 3, "ingestion-coverage-domain"),
                ((_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 150, 400), 3, "ingestion-coverage-window"),
                ((_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 250), 3, "ingestion-coverage-window"),
                ((_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 400), 2, "ingestion-coverage-limit"),
                ((_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 400), 12, "ingestion-coverage-limit"),
                ((_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 100), 3, "integer-type-or-range"),
                ((_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 1 << 63), 3, "integer-type-or-range"),
            )
            for args, limit, reason in cases:
                with self.subTest(args=args, limit=limit):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.read_coverage(*args, limit=limit)
                    self.assertFalse(owner._connection.in_transaction)
            spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 400, limit=3)
            self.assertEqual(tuple(span.kind for span in spans), ("available", "recorded-gap", "unknown"))
            self.assertEqual(_observe(owner), before)
            self.assertEqual(owner._connection.total_changes, changes)

    def test_validates_gap_count_precision_and_bounds_before_writing(self) -> None:
        gap: ingestion._CoverageGap = ingestion._CoverageGap((450, 500), "unknown", None, "exact")
        cases: tuple[tuple[object, str], ...] = (
            ((gap,), "ingestion-coverage-gap-shape"),
            (replace(gap, count=1), "ingestion-coverage-gap-shape"),
            (replace(gap, count_state="exact"), "ingestion-coverage-gap-shape"),
            (replace(gap, count=True, count_state="exact"), "integer-type-or-range"),
            (replace(gap, precision="approximate"), "ingestion-coverage-gap-shape"),
            (replace(gap, window=(500, 450)), "integer-type-or-range"),
            (replace(gap, window=(450, 1 << 63)), "integer-type-or-range"),
        )
        with _owner() as owner:
            original: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            supplied: object
            reason: str
            for supplied, reason in cases:
                with self.subTest(supplied=supplied):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.submit(replace(_C1, gap=supplied))
            self.assertEqual((_observe(owner), _gap_rows(owner), owner._connection.total_changes),
                             (original, (), changes))
            owner.submit(replace(_C1, gap=gap))
            owner.submit(replace(_C2, gap=replace(gap, window=(500, 550))))
            before: EffectRows = _observe(owner)
            stored: Rows = _gap_rows(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-coverage-gap-capacity$"):
                owner.submit(replace(_C3, gap=replace(gap, window=(550, 600))))
            self.assertEqual((_observe(owner), _gap_rows(owner)), (before, stored))
            owner.submit(_C3)
            self.assertEqual([row[-1] for row in _observe(owner)[2]], [2, 3])
            self.assertEqual(_gap_rows(owner), stored)
            spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 450, 550, limit=2)
            self.assertEqual(tuple((span.kind, span.gap.fact.count) for span in spans),
                             (("recorded-gap", None), ("recorded-gap", None)))

    def test_refuses_overlap_and_never_relabels_a_successors_gap(self) -> None:
        gap: ingestion._CoverageGap = ingestion._CoverageGap((200, 300), "exact", 2, "exact")
        batch: ingestion._Envelope = replace(_C1, gap=gap)
        with _owner(successor=_SUCCESSOR) as owner:
            with self.assertRaisesRegex(ValueError, "^ingestion-coverage-gap-overlap$"):
                owner.submit(replace(batch, gap=replace(gap, window=(150, 200))))
            self.assertEqual(_gap_rows(owner), ())
            owner.submit(batch)
            before: EffectRows = _observe(owner)
            stored: Rows = _gap_rows(owner)
            changes: int = owner._connection.total_changes
            with self.assertRaisesRegex(ValueError, "^ingestion-coverage-gap-overlap$"):
                owner.submit(_C2)
            overlap: ingestion._Envelope = replace(_C3, facts=(_fact(5, 310, 431, None, 6),),
                                                   gap=replace(gap, window=(280, 300)))
            with self.assertRaisesRegex(ValueError, "^ingestion-coverage-gap-overlap$"):
                owner.submit(overlap)
            self.assertEqual((_observe(owner), _gap_rows(owner)), (before, stored))
            self.assertEqual(owner._connection.total_changes, changes)
            with self.assertRaisesRegex(ValueError, "^ingestion-rotation-tip$"):
                owner.rotate(_C1, _SUCCESSOR)
            owner.rotate(batch, _SUCCESSOR)
            successor_gap: ingestion._CoverageGap = replace(gap, window=(400, 450), count=1)
            owner.submit(replace(_S1, gap=successor_gap))
            with self.assertRaisesRegex(ValueError, "^ingestion-coverage-domain$"):
                owner.read_coverage(_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 200, 400, limit=2)
            spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _SUCCESSOR, 1, _CLOCK_SEGMENT, 200, 450, limit=3)
            self.assertEqual(tuple((span.window, span.kind) for span in spans),
                             (((200, 300), "unknown"), ((300, 400), "available"),
                              ((400, 450), "recorded-gap")))
            self.assertEqual(spans[-1].gap, ingestion._RecordedGap(_SUCCESSOR, 2, successor_gap))
            self.assertEqual(_gap_rows(owner), stored + ((
                2, _HISTORY, _SUCCESSOR, 1, None, None, 400, 450, 1, "exact", "storage-loss", 2, 2, "exact", 0,
            ),))

    def test_gap_and_terminal_family_roll_back_together_then_retry_once(self) -> None:
        gap: ingestion._CoverageGap = ingestion._CoverageGap((200, 300), "exact", 1, "exact")
        batch: ingestion._Envelope = replace(_C1, gap=gap)
        expected: Rows = ((1, _HISTORY, _PRODUCER, 1, None, None, 200, 300,
                           1, "exact", "storage-loss", 1, 1, "exact", 0),)
        with _owner() as owner:
            original: EffectRows = _observe(owner)
            staged: list[tuple[EffectRows, Rows]] = []

            def fail_after_gap_write(batch: ingestion._Batch, commit: int, snapshot_commit: int) -> None:
                staged.append((_observe(owner), _gap_rows(owner)))
                raise sqlite3.OperationalError("gap transaction fault")

            with patch.object(owner, "_check_family", side_effect=fail_after_gap_write):
                with self.assertRaisesRegex(sqlite3.OperationalError, "^gap transaction fault$"):
                    owner.submit(batch)
            self.assertEqual(len(staged), 1)
            admitted: EffectRows
            gaps: Rows
            admitted, gaps = staged[0]
            self.assertEqual(gaps, expected)
            self.assertEqual(admitted[0], ((1, _HISTORY, 1, 6, 1),))
            self.assertEqual(admitted[1][0][3], 4)
            self.assertEqual(admitted[2][0][2:4], (1, 4))
            self.assertEqual(admitted[3][0][6:9], (100, 200, 205))
            self.assertEqual(admitted[4][0][4:6], (4, 3))
            self.assertEqual((_observe(owner), _gap_rows(owner)), (original, ()))
            self.assertFalse(owner._connection.in_transaction)
            unknown: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 200, 300, limit=1)
            self.assertEqual(unknown, (ingestion._CoverageSpan((200, 300), "unknown"),))
            receipt: ingestion._Acceptance = owner.submit(batch)
            self.assertEqual(owner.submit(batch), receipt)
            self.assertEqual((_observe(owner), _gap_rows(owner)), (admitted, gaps))

    def test_altered_or_missing_stored_gap_cannot_publish_replacement_coverage(self) -> None:
        gap: ingestion._CoverageGap = ingestion._CoverageGap((200, 300), "exact", 2, "exact")
        batch: ingestion._Envelope = replace(_C1, gap=gap)
        statement: str
        for statement in ("UPDATE coverage_gap SET count=3", "DELETE FROM coverage_gap",
                          "UPDATE coverage_gap SET context_id=2"):
            with self.subTest(statement=statement), _owner() as owner:
                owner.submit(batch)
                prior: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                    _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 200, 300, limit=1)
                self.assertEqual(prior, (ingestion._CoverageSpan(
                    (200, 300), "recorded-gap", ingestion._RecordedGap(_PRODUCER, 1, gap)),))
                owner._connection.execute(statement).close()
                changed: Rows = _gap_rows(owner)
                effects: EffectRows = _observe(owner)
                reason: str = ("ingestion-stored-gap" if statement.endswith("context_id=2")
                               else "ingestion-live-custody-uncertain")
                with self.assertRaisesRegex((ValueError, ingestion.CommitUncertain), f"^{reason}$"):
                    owner.read_coverage(_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 200, 300, limit=1)
                self.assertEqual((_observe(owner), _gap_rows(owner)), (effects, changed))
                self.assertFalse(owner._connection.in_transaction)

    def test_refuses_incomplete_family_without_an_available_projection(self) -> None:
        with _owner() as owner:
            owner.submit(_C1)
            spans: tuple[ingestion._CoverageSpan, ...] = owner.read_coverage(
                _HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 200, limit=1)
            self.assertEqual(spans[0].kind, "available")
            with owner._transaction():
                owner._execute("DELETE FROM metric_absence_count")
                owner._execute("DELETE FROM metric_summary")
            before: EffectRows = _observe(owner)
            changes: int = owner._connection.total_changes
            with self.assertRaisesRegex(ValueError, "^ingestion-family-count$"):
                owner.read_coverage(_HISTORY, _PRODUCER, 1, _CLOCK_SEGMENT, 100, 200, limit=1)
            self.assertEqual(_observe(owner), before)
            self.assertEqual(owner._connection.total_changes, changes)


class RecentEventControls(unittest.TestCase):
    def test_pages_use_recording_order_across_rotation_without_fabricating_age(self) -> None:
        reason: ingestion._AssessmentReason = ingestion._AssessmentReason.INSUFFICIENT_EVIDENCE
        first: ingestion._Envelope = replace(_C1, events=(
            ingestion._AssessmentEvent(9, 550, reason),
            ingestion._AssessmentEvent(2, 600, reason),
        ))
        second: ingestion._Envelope = replace(_C2, events=(ingestion._AssessmentEvent(12, 500, reason),))
        third: ingestion._Envelope = replace(_S1, events=(
            ingestion._AssessmentEvent(2, 300, reason, 1),
            ingestion._AssessmentEvent(4, 450, reason),
        ))
        with _owner(successor=_SUCCESSOR) as owner:
            empty: ingestion._EventPage = owner.read_recent_events(_HISTORY, 2, limit=1)
            self.assertEqual((empty.events, empty.next_cursor), ((), None))
            owner.submit(first)
            before_rotation: ingestion._EventPage = owner.read_recent_events(_HISTORY, 2, limit=1)
            self.assertEqual([event.event_seq for event in before_rotation.events], [2])
            self.assertIsNotNone(before_rotation.next_cursor)

            owner.submit(second)
            owner.rotate(second, _SUCCESSOR)
            owner.submit(third)
            self.assertEqual(
                [(row[1], row[2], row[6], row[9], row[10]) for row in _event_rows(owner)],
                [(_PRODUCER, 2, 600, 1, None), (_PRODUCER, 9, 550, 1, None),
                 (_PRODUCER, 12, 500, 2, None), (_SUCCESSOR, 2, 300, 3, 1),
                 (_SUCCESSOR, 4, 450, 3, None)],
            )
            self.assertEqual([row[-1] for row in _observe(owner)[2]], [2, 3])
            effects: EffectRows = _observe(owner)
            stored_events: Rows = _event_rows(owner)
            change_count: int = owner._connection.total_changes

            old_tail: ingestion._EventPage = owner.read_recent_events(
                _HISTORY, 2, limit=2, after=before_rotation.next_cursor)
            self.assertEqual([(event.producer, event.event_seq) for event in old_tail.events], [(_PRODUCER, 9)])
            self.assertIsNone(old_tail.next_cursor)
            current: ingestion._EventPage = owner.read_recent_events(_HISTORY, 2, limit=1)
            seen: list[tuple[object, ...]] = []
            for _ in range(5):
                self.assertEqual(len(current.events), 1)
                event: ingestion._RecordedEvent = current.events[0]
                self.assertEqual((event.context, event.clock_segment, event.kind, event.clock_kind,
                                  event.reason, event.reconstruction_state, event.age_ns),
                                 (2, _CLOCK_SEGMENT, "assessment-summary", "monotonic",
                                  reason, "summary-only", None))
                seen.append((event.recorded_commit_seq, event.producer, event.event_seq,
                             event.event_ns, event.evaluated_commit_seq))
                if current.next_cursor is None:
                    break
                current = owner.read_recent_events(_HISTORY, 2, limit=1, after=current.next_cursor)
            self.assertEqual(seen, [
                (3, _SUCCESSOR, 2, 300, 1), (3, _SUCCESSOR, 4, 450, None),
                (2, _PRODUCER, 12, 500, None), (1, _PRODUCER, 2, 600, None),
                (1, _PRODUCER, 9, 550, None),
            ])
            self.assertIsNone(current.next_cursor)
            self.assertEqual((_observe(owner), _event_rows(owner), owner._connection.total_changes),
                             (effects, stored_events, change_count))

    def test_pagination_refuses_foreign_or_unretained_cursor_and_invalid_request(self) -> None:
        reason: ingestion._AssessmentReason = ingestion._AssessmentReason.INSUFFICIENT_EVIDENCE
        batch: ingestion._Envelope = replace(_C1, events=(
            ingestion._AssessmentEvent(1, 90, reason), ingestion._AssessmentEvent(2, 91, reason),
        ))
        with _owner() as owner, _owner() as foreign:
            owner.submit(batch)
            foreign.submit(batch)
            page: ingestion._EventPage = owner.read_recent_events(_HISTORY, 2, limit=1)
            cursor: ingestion._EventCursor | None = page.next_cursor
            self.assertIsNotNone(cursor)
            change_count: int = owner._connection.total_changes
            for after in (cursor.key, replace(cursor, history=b"x" * 16), replace(cursor, context=1),
                          replace(cursor, key=(1, _PRODUCER, 3))):
                with self.assertRaisesRegex(ValueError, "^ingestion-event-cursor$"):
                    owner.read_recent_events(_HISTORY, 2, limit=1, after=after)
            with self.assertRaisesRegex(ValueError, "^ingestion-event-cursor$"):
                foreign.read_recent_events(_HISTORY, 2, limit=1, after=cursor)
            for history, context in ((b"x" * 16, 2), (_HISTORY, 1)):
                with self.assertRaisesRegex(ValueError, "^ingestion-query-generation-or-context$"):
                    owner.read_recent_events(history, context, limit=1)
            for limit in (True, 0, 4):
                with self.assertRaises(ValueError):
                    owner.read_recent_events(_HISTORY, 2, limit=limit)
            tail: ingestion._EventPage = owner.read_recent_events(_HISTORY, 2, limit=1, after=cursor)
            self.assertEqual([event.event_seq for event in tail.events], [2])
            self.assertIsNone(tail.next_cursor)
            self.assertEqual(owner._connection.total_changes, change_count)

    def test_submit_binds_events_and_refuses_duplicate_immutable_ids(self) -> None:
        reason: ingestion._AssessmentReason = ingestion._AssessmentReason.INSUFFICIENT_EVIDENCE
        event: ingestion._AssessmentEvent = ingestion._AssessmentEvent(1, 15, reason)
        neighbor: ingestion._AssessmentEvent = ingestion._AssessmentEvent(2, 85, reason)
        first: ingestion._Envelope = replace(_C1, events=(event, neighbor))
        with _owner() as owner:
            original: EffectRows = _observe(owner)
            for error, invalid in (
                ("ingestion-unsupported-schema", replace(first, schema=(1, 2))),
                ("ingestion-event-bound", replace(first, events=(event, neighbor, event))),
                ("ingestion-event-variant", replace(first, events=(replace(event, reason=1),))),
                ("ingestion-event-identity", replace(first, events=(event, event))),
                ("ingestion-event-basis", replace(first, events=(replace(event, evaluated_commit_seq=1),))),
            ):
                with self.assertRaisesRegex(ValueError, f"^{error}$"):
                    owner.submit(invalid)
                self.assertEqual((_observe(owner), _event_rows(owner)), (original, ()))
            initial: ingestion._Acceptance = owner.submit(first)
            stored: Rows = _event_rows(owner)
            effects: EffectRows = _observe(owner)
            self.assertEqual(owner.submit(replace(first, events=(neighbor, event))), initial)
            for error, invalid in (
                ("ingestion-conflicting-batch", replace(first, events=(replace(event, event_ns=16), neighbor))),
                ("ingestion-event-identity", replace(_C2, events=(event,))),
                ("ingestion-event-basis", replace(_C2, events=(
                    replace(neighbor, event_seq=3, evaluated_commit_seq=2),))),
            ):
                with self.assertRaisesRegex(ValueError, f"^{error}$"):
                    owner.submit(invalid)
                self.assertEqual((_observe(owner), _event_rows(owner)), (effects, stored))

    def test_event_write_rolls_back_with_batch_and_retries_exactly_once(self) -> None:
        reason: ingestion._AssessmentReason = ingestion._AssessmentReason.INSUFFICIENT_EVIDENCE
        batch: ingestion._Envelope = replace(_C1, events=(ingestion._AssessmentEvent(1, 22, reason),))
        with _owner() as owner:
            original: EffectRows = _observe(owner)
            inside: list[Rows] = []

            def fail_before_commit(batch: ingestion._Batch, commit: int, snapshot_commit: int) -> None:
                inside.append(_event_rows(owner))
                raise sqlite3.OperationalError("event transaction fault")

            with patch.object(owner, "_check_family", side_effect=fail_before_commit):
                with self.assertRaisesRegex(sqlite3.OperationalError, "^event transaction fault$"):
                    owner.submit(batch)
            self.assertEqual([[(row[2], row[9]) for row in rows] for rows in inside], [[(1, 1)]])
            self.assertEqual((_observe(owner), _event_rows(owner)), (original, ()))
            acceptance: ingestion._Acceptance = owner.submit(batch)
            self.assertEqual(owner.submit(batch), acceptance)
            self.assertEqual([(row[2], row[9]) for row in _event_rows(owner)], [(1, 1)])

    def test_well_shaped_event_mutation_refuses_instead_of_rewriting_history(self) -> None:
        reason: ingestion._AssessmentReason = ingestion._AssessmentReason.INSUFFICIENT_EVIDENCE
        with _owner() as owner:
            owner.submit(replace(_C1, events=(ingestion._AssessmentEvent(1, 22, reason),)))
            prior: ingestion._EventPage = owner.read_recent_events(_HISTORY, 2, limit=1)
            self.assertEqual(prior.events[0].event_ns, 22)
            owner._connection.execute("UPDATE diagnostic_event SET event_ns=23").close()
            changed: Rows = _event_rows(owner)
            with self.assertRaisesRegex(ingestion.CommitUncertain, "^ingestion-live-custody-uncertain$"):
                owner.read_recent_events(_HISTORY, 2, limit=1)
            self.assertEqual((_event_rows(owner), prior.events[0].event_ns), (changed, 22))


class ProducerRotationControls(unittest.TestCase):
    def test_handoff_preserves_history_and_namespaces_repeated_batch_id(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            predecessor: ingestion._Acceptance = owner.submit(_C1)
            before: EffectRows = _observe(owner)
            self.assertEqual(owner.submit(_C1), predecessor)
            self.assertEqual(_observe(owner), before)
            historical: family._FamilyView | None = owner.read_family(_HISTORY, 2, 1)
            self.assertIsNotNone(historical)

            self.assertIsNone(owner.rotate(_C1, _SUCCESSOR))
            self.assertEqual(_observe(owner), before[:1] + (_EMPTY_SUCCESSOR,) + before[2:])
            self.assertEqual(owner.read_family(_HISTORY, 2, 1), historical)
            self.assertFalse(owner._connection.in_transaction)
            with self.assertRaisesRegex(ValueError, "^ingestion-current-owner$"):
                owner.submit(_C1)

            first: ingestion._Acceptance = owner.submit(_S1)
            self.assertEqual((first.history, first.producer, first.first, first.last, first.batch_id,
                              first.commit_seq), (_HISTORY, _SUCCESSOR, 1, 4, _BATCH_IDS[0], 2))
            self.assertNotEqual(first.digest, predecessor.digest)
            new_receipt: ingestion.Row = (_SUCCESSOR, _BATCH_IDS[0], 1, 4, first.digest, 2)
            mixed: EffectRows = _observe(owner)
            self.assertEqual(mixed, (
                ((1, _HISTORY, 1, 6, 2),),
                ((1, _SUCCESSOR, 1, 4, _BATCH_IDS[0], first.digest, 2),),
                before[2] + (new_receipt,),
                before[3] + ((_HISTORY, 11, _SUCCESSOR, 1, 1, 4, 300, 400, 405, 1, 2),),
                before[4] + ((_HISTORY, 11, 1, 2, 4, 3, 12, 18, 12, 3.0, 18.0, 2, 1),),
                before[5] + ((_HISTORY, 11, 1, 2, 4, 1),),
            ))
            self.assertEqual(owner.submit(_S1), first)
            self.assertEqual(_observe(owner), mixed)
            second: ingestion._Acceptance = owner.submit(_S2)
            next_batch_id: bytes = bytes.fromhex("00000000000000050000000000000005")
            self.assertEqual((second.producer, second.first, second.last, second.batch_id, second.commit_seq),
                             (_SUCCESSOR, 5, 5, next_batch_id, 3))
            pruned: EffectRows = _observe(owner)
            self.assertEqual(pruned, (
                ((1, _HISTORY, 1, 6, 3),),
                ((1, _SUCCESSOR, 1, 5, next_batch_id, second.digest, 3),),
                (new_receipt, (_SUCCESSOR, next_batch_id, 5, 5, second.digest, 3)),
                mixed[3] + ((_HISTORY, 12, _SUCCESSOR, 1, 5, 5, 400, 500, 419, 1, 3),),
                mixed[4] + ((_HISTORY, 12, 1, 2, 1, 0, None, None, None, None, None, 2, 0),),
                mixed[5] + ((_HISTORY, 12, 1, 2, 7, 1),),
            ))
            self.assertEqual(owner.submit(_S1), first)
            for older in (_C1, _C2):
                with self.subTest(bucket=older.bucket):
                    with self.assertRaisesRegex(ValueError, "^ingestion-current-owner$"):
                        owner.submit(older)
            self.assertEqual(owner.read_family(_HISTORY, 2, 1), historical)
            useful: family._FamilyView | None = owner.read_family(_HISTORY, 2, 11)
            self.assertIsNotNone(useful)
            self.assertEqual((useful.summary.population, useful.summary.valid, useful.summary.anchor_ns,
                              useful.summary.original_observation_ns, useful.absences),
                             (4, 3, 12, 405, ((4, 1),)))
            self.assertEqual(_observe(owner), pruned)

    def test_handoff_requires_exact_current_terminal_envelope_and_persisted_family(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            empty: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-rotation-empty$"):
                owner.rotate(_C1, _SUCCESSOR)
            with self.assertRaisesRegex(ValueError, "^ingestion-current-owner$"):
                owner.submit(_S1)
            self.assertEqual(_observe(owner), empty)
            owner.submit(_C1)
            tip: ingestion._Acceptance = owner.submit(_C2)
            before: EffectRows = _observe(owner)
            first_fact: ingestion.Row = _C2.facts[0]
            different_original: ingestion._Envelope = replace(
                _C2, facts=(first_fact[:2] + (b"X" * 16,) + first_fact[3:],) + _C2.facts[1:])
            cases: tuple[tuple[str, ingestion._Envelope, bytes], ...] = (
                ("ingestion-successor-unavailable", _C2, b"X" * 16),
                ("ingestion-current-owner", replace(_C2, history=b"X" * 16), _SUCCESSOR),
                ("ingestion-current-owner", replace(_C2, producer=_SUCCESSOR), _SUCCESSOR),
                ("ingestion-current-owner", replace(_C2, producer=b"X" * 16), _SUCCESSOR),
                ("ingestion-rotation-tip", _C1, _SUCCESSOR),
                ("ingestion-rotation-tip", _C3, _SUCCESSOR),
                ("ingestion-rotation-tip", different_original, _SUCCESSOR),
            )
            for reason, proof, proposed in cases:
                with self.subTest(reason=reason, producer=proof.producer, bucket=proof.bucket):
                    with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                        owner.rotate(proof, proposed)
                    self.assertEqual(_observe(owner), before)

            owner._connection.execute(
                "UPDATE quality_bucket SET last_observation_ns=306 WHERE bucket_id=2").close()
            corrupted: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-family-readback$"):
                owner.rotate(_C2, _SUCCESSOR)
            self.assertEqual(_observe(owner), corrupted)
            owner._connection.execute(
                "UPDATE quality_bucket SET last_observation_ns=307 WHERE bucket_id=2").close()
            self.assertEqual(owner.submit(_C2), tip)
            owner.rotate(_C2, _SUCCESSOR)
            after: EffectRows = before[:1] + (_EMPTY_SUCCESSOR,) + before[2:]
            self.assertEqual(_observe(owner), after)
            for retired in (_C1, _C2, _C3):
                with self.subTest(bucket=retired.bucket):
                    with self.assertRaisesRegex(ValueError, "^ingestion-current-owner$"):
                        owner.submit(retired)
            self.assertEqual(_observe(owner), after)
            owner.submit(_S1)
            with self.assertRaisesRegex(ValueError, "^ingestion-current-owner$"):
                owner.submit(_C2)

    def test_handoff_keeps_original_identity_exclusions_and_shared_half_open_windows(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            owner.submit(_C1)
            owner.submit(_C2)
            owner.rotate(_C2, _SUCCESSOR)
            before: EffectRows = _observe(owner)
            first_fact: ingestion.Row = _S1.facts[0]
            for reused in (
                (1, _C1.facts[0][1]) + first_fact[2:],
                first_fact[:2] + (_C1.facts[0][2],) + first_fact[3:],
            ):
                with self.subTest(fact=reused[1], attempt=reused[2]):
                    with self.assertRaisesRegex(ValueError, "^ingestion-previous-original$"):
                        owner.submit(replace(_S1, facts=(reused,) + _S1.facts[1:]))
                    self.assertEqual(_observe(owner), before)
            with self.assertRaisesRegex(ValueError, "^ingestion-overlapping-cohort$"):
                owner.submit(replace(_S1, cohort_start_ns=299))
            self.assertEqual(_observe(owner), before)
            accepted: ingestion._Acceptance = owner.submit(_S1)
            self.assertEqual((accepted.first, accepted.last, accepted.commit_seq), (1, 4, 3))
            self.assertEqual(_observe(owner)[3][-1], (
                _HISTORY, 11, _SUCCESSOR, 1, 1, 4, 300, 400, 405, 1, 3,
            ))

    def test_handoff_requires_distinct_configured_successor_and_remaining_capacity(self) -> None:
        with self.assertRaisesRegex(ValueError, "^ingestion-successor-identity$"):
            _owner(successor=_PRODUCER)
        with self.assertRaisesRegex(ValueError, "^identity-type-or-length$"):
            _owner(successor=bytearray(_SUCCESSOR))
        with _owner() as disabled:
            disabled.submit(_C1)
            before: EffectRows = _observe(disabled)
            with self.assertRaisesRegex(ValueError, "^ingestion-successor-unavailable$"):
                disabled.rotate(_C1, _SUCCESSOR)
            self.assertEqual(_observe(disabled), before)
        with _owner(successor=_SUCCESSOR) as owner:
            for raw in (_C1, _C2, _C3):
                owner.submit(raw)
            full: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-capacity$"):
                owner.rotate(_C3, _SUCCESSOR)
            self.assertEqual(_observe(owner), full)

    def test_handoff_requires_idle_owner_thread_and_is_single_use(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            owner.submit(_C1)
            before: EffectRows = _observe(owner)
            failures: list[Exception] = []

            def rotate_elsewhere() -> None:
                try:
                    owner.rotate(_C1, _SUCCESSOR)
                except Exception as failure:
                    failures.append(failure)

            worker: threading.Thread = threading.Thread(target=rotate_elsewhere)
            worker.start()
            worker.join()
            self.assertEqual([(type(failure), str(failure)) for failure in failures],
                             [(ValueError, "ingestion-owner-thread")])
            owner._connection.execute("BEGIN").close()
            try:
                with self.assertRaisesRegex(ValueError, "^ingestion-nested-transaction$"):
                    owner.rotate(_C1, _SUCCESSOR)
            finally:
                owner._connection.execute("ROLLBACK").close()
            self.assertEqual(_observe(owner), before)
            owner.rotate(_C1, _SUCCESSOR)
            owner.submit(_S1)
            after: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ValueError, "^ingestion-successor-unavailable$"):
                owner.rotate(_S1, _SUCCESSOR)
            self.assertEqual(_observe(owner), after)

    def test_handoff_precommit_fault_rolls_back_and_keeps_old_owner(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            tip: ingestion._Acceptance = owner.submit(_C1)
            before: EffectRows = _observe(owner)
            execute: Callable[[str, ingestion.Row], None] = owner._execute
            staged: list[EffectRows] = []

            def fail_after_write(statement: str, parameters: ingestion.Row = ()) -> None:
                execute(statement, parameters)
                if statement.startswith("UPDATE producer_frontier"):
                    staged.append(_observe(owner))
                    owner._connection.execute("SELECT * FROM deliberate_missing_rotation_table").close()

            with patch.object(owner, "_execute", side_effect=fail_after_write):
                with self.assertRaisesRegex(sqlite3.OperationalError, "deliberate_missing_rotation_table"):
                    owner.rotate(_C1, _SUCCESSOR)
            self.assertEqual(staged, [before[:1] + (_EMPTY_SUCCESSOR,) + before[2:]])
            self.assertFalse(owner._connection.in_transaction)
            self.assertEqual(_observe(owner), before)
            self.assertEqual(owner.submit(_C1), tip)
            owner.rotate(_C1, _SUCCESSOR)
            self.assertEqual(owner.submit(_S1).commit_seq, 2)

    def test_handoff_write_rejects_changed_terminal_state_before_commit(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            tip: ingestion._Acceptance = owner.submit(_C1)
            before: EffectRows = _observe(owner)
            execute: Callable[[str, ingestion.Row], None] = owner._execute
            changed_digest: bytes = b"X" * 32
            rotated: EffectRows = before[:1] + (_EMPTY_SUCCESSOR,) + before[2:]
            changed_receipt: Rows = ((_PRODUCER, _BATCH_IDS[0], 1, 4, changed_digest, 1),)
            changed_metric: Rows = (
                (_HISTORY, 1, 1, 2, 4, 3, _EXACT + 1, _EXACT + 5, _EXACT + 1, 2.0, 8.0, 2, 1),
            )
            cases: tuple[tuple[str, str, ingestion.Row, EffectRows], ...] = (
                ("ingestion-rotation-readback",
                 "UPDATE batch_receipt SET content_digest=? WHERE producer_id=? AND batch_id=?",
                 (changed_digest, _PRODUCER, _BATCH_IDS[0]),
                 rotated[:2] + (changed_receipt,) + rotated[3:]),
                ("ingestion-family-readback",
                 "UPDATE metric_summary SET min_ns=min_ns+1,max_ns=max_ns+1,anchor_ns=anchor_ns+1 "
                 "WHERE bucket_id=?",
                 (1,), rotated[:4] + (changed_metric,) + rotated[5:]),
            )
            for reason, mutation, values, expected in cases:
                with self.subTest(reason=reason):
                    staged: list[EffectRows] = []

                    def change_terminal_state(statement: str, parameters: ingestion.Row = ()) -> None:
                        execute(statement, parameters)
                        if statement.startswith("UPDATE producer_frontier"):
                            owner._connection.execute(mutation, values).close()
                            staged.append(_observe(owner))

                    with patch.object(owner, "_execute", side_effect=change_terminal_state):
                        with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                            owner.rotate(_C1, _SUCCESSOR)
                    self.assertEqual(staged, [expected])
                    self.assertFalse(owner._connection.in_transaction)
                    self.assertEqual(_observe(owner), before)
            self.assertEqual(owner.submit(_C1), tip)
            owner.rotate(_C1, _SUCCESSOR)
            self.assertEqual(_observe(owner), rotated)
            self.assertEqual(owner.submit(_S1).commit_seq, 2)

    def test_handoff_commit_error_blocks_owner_with_or_without_effect(self) -> None:
        for committed in (False, True):
            with self.subTest(committed=committed), _owner(successor=_SUCCESSOR) as owner:
                owner.submit(_C1)
                before: EffectRows = _observe(owner)
                execute: Callable[[str, ingestion.Row], None] = owner._execute

                def lose_commit_completion(statement: str, parameters: ingestion.Row = ()) -> None:
                    if statement != "COMMIT" or committed:
                        execute(statement, parameters)
                    if statement == "COMMIT":
                        raise sqlite3.OperationalError("deliberate missing rotation completion")

                with patch.object(owner, "_execute", side_effect=lose_commit_completion):
                    with self.assertRaisesRegex(ingestion.CommitUncertain, "^ingestion-commit-uncertain$"):
                        owner.rotate(_C1, _SUCCESSOR)
                expected: EffectRows = before[:1] + (_EMPTY_SUCCESSOR,) + before[2:] if committed else before
                self.assertFalse(owner._connection.in_transaction)
                self.assertEqual(_observe(owner), expected)
                for action in (lambda: owner.rotate(_C1, _SUCCESSOR), lambda: owner.submit(_C1),
                               lambda: owner.submit(_S1), lambda: owner.read_family(_HISTORY, 2, 1)):
                    with self.assertRaisesRegex(ValueError, "^ingestion-owner-unavailable$"):
                        action()
                self.assertEqual(_observe(owner), expected)

    def test_stored_cohorts_and_receipts_must_follow_configured_cutover(self) -> None:
        with _owner(successor=_SUCCESSOR) as owner:
            owner.submit(_C1)
            owner.rotate(_C1, _SUCCESSOR)
            exact: ingestion._Acceptance = owner.submit(_S1)
            before: EffectRows = _observe(owner)
            owner._connection.execute("UPDATE quality_bucket SET producer_id=? WHERE bucket_id=1",
                                      (_SUCCESSOR,)).close()
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-interval$"):
                owner.read_family(_HISTORY, 2, 11)
            owner._connection.execute("UPDATE quality_bucket SET producer_id=? WHERE bucket_id=1",
                                      (_PRODUCER,)).close()
            owner._connection.execute("UPDATE quality_bucket SET first_input_seq=2 WHERE bucket_id=11").close()
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-interval$"):
                owner.submit(_S1)
            owner._connection.execute("UPDATE quality_bucket SET first_input_seq=1 WHERE bucket_id=11").close()
            owner._connection.execute("UPDATE batch_receipt SET producer_id=? WHERE commit_seq=1",
                                      (b"X" * 16,)).close()
            with self.assertRaisesRegex(ValueError, "^ingestion-cohort-receipt$"):
                owner.read_family(_HISTORY, 2, 1)
            owner._connection.execute("UPDATE batch_receipt SET producer_id=? WHERE commit_seq=1",
                                      (_PRODUCER,)).close()
            self.assertEqual(owner.submit(_S1), exact)
            self.assertEqual(_observe(owner), before)

            owner.submit(_S2)
            owner._connection.execute("UPDATE quality_bucket SET last_input_seq=5 WHERE bucket_id=1").close()
            changed: EffectRows = _observe(owner)
            with self.assertRaisesRegex(ingestion.CommitUncertain, "^ingestion-live-custody-uncertain$"):
                owner.read_family(_HISTORY, 2, 12)
            with self.assertRaisesRegex(ValueError, "^ingestion-owner-unavailable$"):
                owner.submit(_S2)
            self.assertEqual(_observe(owner), changed)
