"""Independent producer, terminal transaction, and V1 receipt controls."""

from concurrent.futures import ThreadPoolExecutor
from dataclasses import replace
from pathlib import Path
import sqlite3
import sys
import unittest
from unittest.mock import patch


HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from registry import (  # noqa: E402 - fixed sibling under -I
    FINAL_WINDOW_NS, Absence, ClockKind, EventKind, EventReason, MedianPair, Metric, Outcome,
    Reconstruction, RecordCoverage, ValueState, WindowState,
)
from terminal_batch import (  # noqa: E402
    CommitUncertain, LastKnownUsableRtt, LatestHealth, RttWindowView, TerminalAttempt, TerminalBatch,
    TerminalBatchFixture, TerminalProducer, _project,
)


HISTORY = b"h" * 16
PRODUCER = b"p" * 16
UNISSUED_WINDOW = b"u" * 16
FIRST = TerminalAttempt(b"o" * 16, b"a" * 16, 79, 86, Outcome.SUCCESS, 7)
SECOND = TerminalAttempt(b"t" * 16, b"b" * 16, 95, 108, Outcome.PEER_TIMEOUT, None)
CLOSE_NS = 172_800_000_000_010


def cancelled_pair() -> tuple[TerminalAttempt, TerminalAttempt]:
    return (
        TerminalAttempt(b"c" * 16, b"C" * 16, 99, 105, Outcome.BEFORE_SEND_CANCELLED, None),
        TerminalAttempt(b"d" * 16, b"D" * 16, 41, 44, Outcome.AFTER_SEND_CANCELLED, None),
    )


class TerminalBatchControls(unittest.TestCase):
    def setUp(self) -> None:
        self.producer = TerminalProducer(HISTORY, PRODUCER)
        self.writer = TerminalBatchFixture(self.producer)
        self.addCleanup(self.writer.close)

    def select(self, sql: str) -> list[tuple[object, ...]]:
        return self.writer._db.execute(sql).fetchall()

    def effects(self) -> tuple[list[tuple[object, ...]], ...]:
        return tuple(self.select("SELECT * FROM " + table) for table in (
            "q_meta", "producer_frontier", "batch_receipt", "quality_bucket", "bucket_coverage",
            "stage_outcome_count", "metric_summary", "metric_absence_count",
            "recent_observation", "diagnostic_event", "coverage_gap", "aggregation_window",
        ))

    def insert_stream_gap(self) -> None:
        """Stage a valid same-producer loss row outside this fixture's issuer."""
        self.writer._db.execute(
            """INSERT INTO coverage_gap VALUES (
                 ?, 1, ?, NULL, 1, 1, NULL, NULL, 1, 1, 2, 1, 1, 1)""",
            (HISTORY, PRODUCER),
        )

    def insert_unissued_window(self, population: int) -> None:
        self.writer._db.execute(
            """INSERT INTO aggregation_window (
                 history_id, window_epoch_id, window_index, metric_id, metric_context_id,
                 start_ns, end_ns, clock_segment_id, clock_kind, state, coverage_state,
                 population_count, valid_count
               ) VALUES (?, ?, 0, 1, 2, 0, ?, ?, 1, 1, 3, ?, ?)""",
            (HISTORY, UNISSUED_WINDOW, FINAL_WINDOW_NS, b"s" * 16, population, population),
        )

    def two_rounds(self) -> tuple[TerminalBatch, TerminalBatch]:
        return (
            self.producer.complete(b"1" * 16, (FIRST,)),
            self.producer.complete(b"2" * 16, (SECOND,)),
        )

    def test_latest_health_keeps_newer_failed_cohort_after_late_older_assessment(self) -> None:
        self.assertIsNone(self.writer.read_latest_health(HISTORY, PRODUCER, 1, b"s" * 16, 100))
        newer_failure = TerminalAttempt(
            b"n" * 16, b"N" * 16, 120, 135, Outcome.PEER_TIMEOUT, None
        )
        older = self.producer.complete(b"1" * 16, (FIRST,))
        newer = self.producer.complete(b"2" * 16, (newer_failure,))
        self.writer.submit(older)
        self.writer.submit(newer)
        before = self.effects()
        selected = self.writer.read_latest_health(HISTORY, PRODUCER, 1, b"s" * 16, 100)
        self.assertIsNotNone(selected)
        self.assertEqual((selected.bucket_id, selected.cohort_start_ns, selected.cohort_end_ns,
                          selected.population_count, selected.valid_count,
                          selected.first_observation_ns, selected.last_observation_ns,
                          selected.last_usable_ns, selected.last_completion_ns,
                          selected.value_state, selected.moments, selected.coverage,
                          selected.last_commit_seq, selected.age_ns),
                         (2, 100, 200, 1, 0, 135, 135, None, 135,
                          ValueState.NO_VALID_VALUES, None, RecordCoverage.COMPLETE, 2, None))
        usable: LastKnownUsableRtt | None = selected.last_known_usable_rtt
        self.assertIsNotNone(usable)
        self.assertEqual((usable.observation.observation_id, usable.observation.bucket_id,
                          usable.observation.observed_ns, usable.observation.value.value_ns,
                          usable.observation.input_seq, usable.observation.recorded_commit_seq,
                          usable.age_ns),
                         (b"o" * 16, 1, 86, 7, 1, 1, None))
        assessment = self.producer.assess(b"e" * 16, older.round_id, 140)
        self.writer.submit(assessment, elapsed_ns=141)
        self.assertEqual(self.writer.read_latest_health(
            HISTORY, PRODUCER, 1, b"s" * 16, 100), selected)
        self.assertEqual(self.select(
            "SELECT bucket_id, window_index, first_input_seq, last_input_seq, "
            "last_usable_ns, last_commit_seq FROM quality_bucket ORDER BY bucket_id"
        ), [(1, 0, 1, 3, 86, 3), (2, 1, 2, 2, None, 2)])
        self.assertEqual(self.select(
            "SELECT bucket_id, selection_assessed FROM bucket_coverage ORDER BY bucket_id"
        ), [(1, 1), (2, 0)])
        self.assertEqual(self.select("SELECT bucket_id FROM diagnostic_event"), [(1,)])
        self.assertEqual(self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1
        ).events[0].bucket_id, 1)
        window = self.writer.read_rtt_window()
        self.assertEqual((window.end_ns, window.coverage, window.population_count,
                          window.valid_count),
                         (200, RecordCoverage.UNKNOWN, 2, 1))
        self.assertNotEqual(self.effects(), before)
        settled = self.effects()
        changes = self.writer._db.total_changes
        self.assertEqual(self.writer.read_latest_health(
            HISTORY, PRODUCER, 1, b"s" * 16, 100), selected)
        self.assertEqual(self.effects(), settled)
        self.assertEqual(self.writer._db.total_changes, changes)
        self.assertEqual(self.select(
            "SELECT bucket_id FROM quality_bucket ORDER BY last_commit_seq DESC"
        )[0], (1,))
        self.assertEqual(self.select(
            "SELECT bucket_id FROM quality_bucket ORDER BY last_usable_ns DESC"
        )[0], (1,))

    def test_last_known_usable_rtt_uses_original_observation_order_and_stable_tie(self) -> None:
        query: tuple[bytes, bytes, int, bytes, int] = (HISTORY, PRODUCER, 1, b"s" * 16, 100)
        older: TerminalAttempt = TerminalAttempt(b"o" * 16, b"O" * 16, 70, 150, Outcome.SUCCESS, 30)
        newer: TerminalAttempt = TerminalAttempt(b"n" * 16, b"N" * 16, 120, 130, Outcome.SUCCESS, 10)
        self.writer.submit(self.producer.complete(b"1" * 16, (older,)))
        self.writer.submit(self.producer.complete(b"2" * 16, (newer,)))
        selected: LatestHealth | None = self.writer.read_latest_health(*query)
        self.assertIsNotNone(selected)
        self.assertEqual((selected.bucket_id, selected.last_usable_ns), (2, 130))
        self.assertEqual(selected.last_known_usable_rtt.observation.observation_id, b"o" * 16)

        tied: TerminalAttempt = TerminalAttempt(b"q" * 16, b"Q" * 16, 150, 150, Outcome.SUCCESS, 0)
        self.writer.submit(self.producer.complete(b"3" * 16, (tied,)))
        selected = self.writer.read_latest_health(*query)
        self.assertIsNotNone(selected)
        usable: LastKnownUsableRtt | None = selected.last_known_usable_rtt
        self.assertIsNotNone(usable)
        self.assertEqual((usable.observation.observation_id, usable.observation.observed_ns,
                          usable.observation.value.value_ns, usable.observation.input_seq),
                         (b"q" * 16, 150, 0, 3))
        self.writer.seal_window(CLOSE_NS)
        self.assertEqual(self.writer.read_latest_health(*query), selected)

    def test_last_known_usable_rtt_refuses_changed_original_even_beside_healthy_rows(self) -> None:
        query: tuple[bytes, bytes, int, bytes, int] = (HISTORY, PRODUCER, 1, b"s" * 16, 100)
        self.writer.submit(self.producer.complete(b"1" * 16, (SECOND,)))
        no_rtt: LatestHealth | None = self.writer.read_latest_health(*query)
        self.assertIsNotNone(no_rtt)
        self.assertIsNone(no_rtt.last_known_usable_rtt)
        self.writer.submit(self.producer.complete(b"2" * 16, (FIRST,)))
        expected: LatestHealth | None = self.writer.read_latest_health(*query)
        self.assertIsNotNone(expected)
        self.assertEqual(expected.last_known_usable_rtt.observation.observation_id, b"o" * 16)
        self.writer._db.execute(
            "UPDATE recent_observation SET value_ns = 4, absence_reason = NULL WHERE observation_id = ?",
            (SECOND.observation_id,),
        )
        damaged: tuple[list[tuple[object, ...]], ...] = self.effects()
        changes: int = self.writer._db.total_changes
        with self.assertRaisesRegex(ValueError, "^terminal-retained-originals$"):
            self.writer.read_latest_health(*query)
        self.assertEqual(self.effects(), damaged)
        self.assertEqual(self.writer._db.total_changes, changes)
        self.assertFalse(self.writer._db.in_transaction)
        self.writer._db.execute(
            "UPDATE recent_observation SET value_ns = NULL, absence_reason = 2 WHERE observation_id = ?",
            (SECOND.observation_id,),
        )
        self.assertEqual(self.writer.read_latest_health(*query), expected)

    def test_original_cohort_order_survives_later_older_round(self) -> None:
        newer = TerminalAttempt(b"n" * 16, b"N" * 16, 120, 135, Outcome.PEER_TIMEOUT, None)
        self.writer.submit(self.producer.complete(b"2" * 16, (newer,)))
        self.writer.submit(self.producer.complete(b"1" * 16, (FIRST,)))
        selected = self.writer.read_latest_health(HISTORY, PRODUCER, 1, b"s" * 16, 100)
        self.assertIsNotNone(selected)
        self.assertEqual((selected.bucket_id, selected.cohort_start_ns,
                          selected.last_commit_seq, selected.valid_count), (2, 100, 1, 0))
        self.assertEqual(self.select(
            "SELECT bucket_id, first_input_seq, last_input_seq, last_commit_seq "
            "FROM quality_bucket ORDER BY bucket_id"
        ), [(1, 2, 2, 2), (2, 1, 1, 1)])
        self.assertEqual(self.writer.read_rtt_window().population_count, 2)

    def test_two_cohort_fixture_requires_one_start_cohort_per_round(self) -> None:
        boundary = TerminalAttempt(b"n" * 16, b"N" * 16, 100, 110,
                                   Outcome.PEER_TIMEOUT, None)
        with self.assertRaisesRegex(ValueError, "^terminal-round-cohort$"):
            self.producer.complete(b"m" * 16, (FIRST, boundary))
        self.assertEqual(self.producer._next_input_seq, 1)
        malformed = TerminalAttempt(b"x" * 16, b"X" * 16, 100, 110,
                                    Outcome.PEER_TIMEOUT, None)
        object.__setattr__(malformed, "started_ns", "bad")
        with self.assertRaisesRegex(ValueError, "^terminal-integer$"):
            self.producer.complete(b"x" * 16, (malformed,))
        self.assertEqual((self.producer._next_input_seq, self.producer._inputs), (1, []))
        self.writer.submit(self.producer.complete(b"2" * 16, (boundary,)))
        selected = self.writer.read_latest_health(HISTORY, PRODUCER, 1, b"s" * 16, 100)
        self.assertIsNotNone(selected)
        self.assertEqual((selected.bucket_id, selected.cohort_start_ns,
                          selected.first_observation_ns, selected.last_usable_ns),
                         (2, 100, 110, None))

    def test_latest_health_reads_healthy_b_and_refuses_changed_selected_family(self) -> None:
        newer_success = TerminalAttempt(b"n" * 16, b"N" * 16, 120, 135, Outcome.SUCCESS, 15)
        self.writer.submit(self.producer.complete(b"1" * 16, (FIRST,)))
        self.writer.submit(self.producer.complete(b"2" * 16, (newer_success,)))
        before = self.effects()
        changes = self.writer._db.total_changes
        selected = self.writer.read_latest_health(HISTORY, PRODUCER, 1, b"s" * 16, 100)
        self.assertIsNotNone(selected)
        self.assertEqual((selected.bucket_id, selected.valid_count, selected.last_usable_ns,
                          selected.value_state, selected.last_commit_seq),
                         (2, 1, 135, ValueState.AVAILABLE, 2))
        self.assertIsNotNone(selected.moments)
        self.assertEqual((selected.moments.minimum_ns, selected.moments.maximum_ns), (15, 15))
        self.assertEqual(self.effects(), before)
        self.assertEqual(self.writer._db.total_changes, changes)
        self.writer._db.execute(
            "UPDATE quality_bucket SET last_completion_ns = 136 WHERE bucket_id = 2"
        )
        damaged = self.effects()
        damaged_changes = self.writer._db.total_changes
        with self.assertRaisesRegex(ValueError, "^terminal-preliminary-readback$"):
            self.writer.read_latest_health(HISTORY, PRODUCER, 1, b"s" * 16, 100)
        self.assertEqual(self.effects(), damaged)
        self.assertEqual(self.writer._db.total_changes, damaged_changes)
        self.writer._db.execute(
            "UPDATE quality_bucket SET last_completion_ns = 135 WHERE bucket_id = 2"
        )
        changes = self.writer._db.total_changes
        self.assertEqual(self.writer.read_latest_health(
            HISTORY, PRODUCER, 1, b"s" * 16, 100), selected)
        for query in (
            (b"x" * 16, PRODUCER, 1, b"s" * 16, 100),
            (HISTORY, b"x" * 16, 1, b"s" * 16, 100),
            (HISTORY, PRODUCER, 2, b"s" * 16, 100),
            (HISTORY, PRODUCER, 1, b"x" * 16, 100),
        ):
            with self.subTest(query=query):
                with self.assertRaisesRegex(ValueError, "^terminal-health-domain$"):
                    self.writer.read_latest_health(*query)
        with self.assertRaisesRegex(ValueError, "^terminal-integer$"):
            self.writer.read_latest_health(HISTORY, PRODUCER, 1, b"s" * 16, 0)
        self.assertIsNone(self.writer.read_latest_health(
            HISTORY, PRODUCER, 1, b"s" * 16, 101))
        self.assertEqual(self.effects(), before)
        self.assertEqual(self.writer._db.total_changes, changes)
        self.assertEqual(self.writer.seal_window(CLOSE_NS).median, MedianPair(7, 15))
        self.assertEqual(self.writer.read_latest_health(
            HISTORY, PRODUCER, 1, b"s" * 16, 100), selected)

    def test_recent_explanations_page_by_recording_not_event_or_evaluation_time(self) -> None:
        self.assertEqual(self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1
        ).events, ())
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        older_record = self.producer.assess(b"e" * 16, first.round_id, 130)
        newer_record = self.producer.assess(b"f" * 16, first.round_id, 120)
        self.writer.submit(older_record, elapsed_ns=131)
        self.writer.submit(newer_record, elapsed_ns=132)
        before = self.effects()
        changes = self.writer._db.total_changes

        first_page = self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1
        )
        self.assertEqual(len(first_page.events), 1)
        newer = first_page.events[0]
        self.assertEqual((newer.event_seq, newer.event_ns, newer.recorded_commit_seq,
                          newer.evaluated_commit_seq, newer.basis_first_seq,
                          newer.basis_last_seq, newer.age_ns),
                         (newer_record.input_seq, 120, 3, 1, 1, 1, None))
        self.assertEqual((newer.context_id, newer.kind, newer.reason, newer.clock_kind,
                          newer.reconstruction, newer.known_basis_count),
                         (1, EventKind.ASSESSMENT_SUMMARY,
                          EventReason.INSUFFICIENT_EVIDENCE, ClockKind.MONOTONIC,
                          Reconstruction.SUMMARY_ONLY, 1))
        self.assertIsNotNone(first_page.next_cursor)
        second_page = self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1, after=first_page.next_cursor
        )
        self.assertEqual(len(second_page.events), 1)
        older = second_page.events[0]
        self.assertEqual((older.event_seq, older.event_ns, older.recorded_commit_seq,
                          older.evaluated_commit_seq, older.age_ns),
                         (older_record.input_seq, 130, 2, 1, None))
        self.assertIsNone(second_page.next_cursor)
        complete_page = self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=2
        )
        self.assertEqual(complete_page.events, (newer, older))
        self.assertIsNone(complete_page.next_cursor)
        self.assertEqual(self.writer.read_assessments(), (older_record, newer_record))
        self.assertEqual(self.effects(), before)
        self.assertEqual(self.writer._db.total_changes, changes)
        self.assertFalse(self.writer._db.in_transaction)

    def test_recent_explanations_refuse_foreign_domain_cursor_and_changed_rows(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        assessment = self.producer.assess(b"e" * 16, first.round_id, 120)
        self.writer.submit(assessment, elapsed_ns=121)
        before = self.effects()
        changes = self.writer._db.total_changes
        for reason, history, context, segment, limit in (
            ("terminal-event-domain", b"x" * 16, 1, b"s" * 16, 1),
            ("terminal-event-domain", HISTORY, 2, b"s" * 16, 1),
            ("terminal-event-domain", HISTORY, 1, b"x" * 16, 1),
            ("terminal-event-limit", HISTORY, 1, b"s" * 16, 0),
            ("terminal-event-limit", HISTORY, 1, b"s" * 16, True),
            ("terminal-event-limit", HISTORY, 1, b"s" * 16, 3),
        ):
            with self.subTest(history=history, context=context, segment=segment, limit=limit):
                with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                    self.writer.read_recent_explanations(history, context, segment, limit=limit)
        with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
            self.writer.read_recent_explanations(HISTORY, 1, b"s" * 16, limit=1,
                                                 after=(2, PRODUCER, 2))
        self.assertEqual(self.effects(), before)
        self.assertEqual(self.writer._db.total_changes, changes)

        for column, changed, original in (
            ("reason", 2, 1),
            ("event_ns", 119, 120),
            ("evaluated_commit_seq", 2, 1),
        ):
            with self.subTest(column=column):
                self.writer._db.execute(
                    f"UPDATE diagnostic_event SET {column} = ?", (changed,)
                ).close()
                tampered = self.effects()
                with self.assertRaisesRegex(ValueError, "^terminal-assessment-readback$"):
                    self.writer.read_recent_explanations(HISTORY, 1, b"s" * 16, limit=1)
                self.assertEqual(self.effects(), tampered)
                self.assertFalse(self.writer._db.in_transaction)
                self.writer._db.execute(
                    f"UPDATE diagnostic_event SET {column} = ?", (original,)
                ).close()
        self.assertEqual(self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1
        ).events[0].event_seq, assessment.input_seq)

        extra: list[object] = list(self.select("SELECT * FROM diagnostic_event")[0])
        extra[2] = 8
        self.writer._db.execute(
            "INSERT INTO diagnostic_event VALUES (" + ",".join("?" for _ in extra) + ")",
            extra,
        ).close()
        with self.assertRaisesRegex(ValueError, "^terminal-assessment-readback$"):
            self.writer.read_recent_explanations(HISTORY, 1, b"s" * 16, limit=1)
        self.writer._db.execute("DELETE FROM diagnostic_event WHERE event_seq = 8").close()
        self.assertEqual(self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1
        ).events[0].event_seq, assessment.input_seq)

    def test_recent_explanation_cursor_is_owner_and_frontier_bound(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        a = self.producer.assess(b"e" * 16, first.round_id, 130)
        b = self.producer.assess(b"f" * 16, first.round_id, 120)
        self.writer.submit(a, elapsed_ns=131)
        self.writer.submit(b, elapsed_ns=132)
        page = self.writer.read_recent_explanations(HISTORY, 1, b"s" * 16, limit=1)
        cursor = page.next_cursor
        self.assertIsNotNone(cursor)
        assert cursor is not None
        repeated = self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1
        ).next_cursor
        self.assertIsNot(repeated, cursor)
        self.assertEqual(repeated, cursor)

        foreign = TerminalBatchFixture(TerminalProducer(HISTORY, PRODUCER))
        self.addCleanup(foreign.close)
        with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
            foreign.read_recent_explanations(HISTORY, 1, b"s" * 16, limit=1, after=cursor)
        with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
            self.writer.read_recent_explanations(
                HISTORY, 1, b"s" * 16, limit=1,
                after=replace(cursor, key=(1, PRODUCER, 1)),
            )
        older_key = self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1, after=cursor
        ).events[0].key()
        with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
            self.writer.read_recent_explanations(
                HISTORY, 1, b"s" * 16, limit=1,
                after=replace(cursor, key=older_key),
            )
        self.assertEqual(self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1, after=replace(cursor)
        ).events[0].key(), older_key)
        with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
            self.writer.read_recent_explanations(
                HISTORY, 1, b"s" * 16, limit=1,
                after=replace(cursor, context_id=True),
            )
        object.__setattr__(cursor, "key", older_key)
        with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
            self.writer.read_recent_explanations(
                HISTORY, 1, b"s" * 16, limit=1, after=cursor
            )
        fresh = self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1
        ).next_cursor
        self.assertIsNotNone(fresh)
        assert fresh is not None
        self.assertIsNot(fresh, cursor)
        self.assertEqual(fresh.key, page.events[0].key())
        self.assertEqual(self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1, after=fresh
        ).events[0].key(), older_key)
        cursor = fresh
        second = self.producer.complete(b"2" * 16, (SECOND,))
        self.writer.submit(second)
        committed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
            self.writer.read_recent_explanations(HISTORY, 1, b"s" * 16, limit=1, after=cursor)
        self.assertEqual(self.effects(), committed)
        fresh_cursor = self.writer.read_recent_explanations(
            HISTORY, 1, b"s" * 16, limit=1
        ).next_cursor
        self.assertIsNotNone(fresh_cursor)
        self.writer.seal_window(CLOSE_NS)
        sealed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
            self.writer.read_recent_explanations(
                HISTORY, 1, b"s" * 16, limit=1, after=fresh_cursor
            )
        self.assertEqual(self.effects(), sealed)
        self.assertFalse(self.writer._db.in_transaction)

    def test_recent_explanation_missing_cursor_slot_refuses_and_fresh_page_works(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        a = self.producer.assess(b"e" * 16, first.round_id, 130)
        b = self.producer.assess(b"f" * 16, first.round_id, 120)
        self.writer.submit(a, elapsed_ns=131)
        self.writer.submit(b, elapsed_ns=132)
        before = self.effects()

        for slot in ("_proof", "key", "history_id"):
            with self.subTest(slot=slot):
                cursor = self.writer.read_recent_explanations(
                    HISTORY, 1, b"s" * 16, limit=1
                ).next_cursor
                assert cursor is not None
                object.__delattr__(cursor, slot)
                with self.assertRaisesRegex(ValueError, "^terminal-event-cursor$"):
                    self.writer.read_recent_explanations(
                        HISTORY, 1, b"s" * 16, limit=1, after=cursor
                    )
                fresh = self.writer.read_recent_explanations(
                    HISTORY, 1, b"s" * 16, limit=1
                ).next_cursor
                self.assertEqual(self.writer.read_recent_explanations(
                    HISTORY, 1, b"s" * 16, limit=1, after=fresh
                ).events[0].event_seq, a.input_seq)
        self.assertEqual(self.effects(), before)
        self.assertFalse(self.writer._db.in_transaction)

    def test_late_assessment_without_next_round_publishes_one_supplemental_input(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        baseline = self.writer.read_recent(FIRST.observation_id)
        assessment = self.producer.assess(b"e" * 16, first.round_id, 120)

        receipt = self.writer.submit(assessment, elapsed_ns=121)

        self.assertEqual((receipt.first_input_seq, receipt.last_input_seq, receipt.commit_seq),
                         (2, 2, 2))
        self.assertEqual(self.select("SELECT committed_through_seq, last_commit_seq FROM producer_frontier"),
                         [(2, 2)])
        self.assertEqual(self.select("SELECT scheduled, selection_assessed, selection_selected FROM bucket_coverage"),
                         [(1, 1, 0)])
        self.assertEqual(self.select("SELECT count(*) FROM recent_observation"), [(1,)])
        self.assertEqual(self.select(
            """SELECT event_seq, event_kind, reason, event_ns, recorded_commit_seq,
                      evaluated_commit_seq, basis_first_seq, basis_last_seq, known_basis_count
               FROM diagnostic_event"""
        ), [(2, 2, 1, 120, 2, 1, 1, 1, 1)])
        self.assertEqual(self.writer.read_recent(FIRST.observation_id), baseline)
        view = self.writer.read_rtt_window()
        self.assertEqual((view.population_count, view.selection_assessed), (1, 1))
        self.assertEqual(self.writer.read_assessments(), (assessment,))

    def test_neighbor_terminal_round_still_commits_normally(self) -> None:
        first, second = self.two_rounds()
        self.writer.submit(first)
        self.assertEqual(self.writer.submit(second).commit_seq, 2)
        self.assertEqual(self.writer.read_rtt_window().population_count, 2)

    def test_two_distinct_late_facts_and_later_round_keep_separate_populations(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        a = self.producer.assess(b"e" * 16, first.round_id, 120)
        b = self.producer.assess(b"f" * 16, first.round_id, 121)
        second = self.producer.complete(b"2" * 16, (SECOND,))
        self.assertEqual((a.input_seq, b.input_seq), (2, 3))
        receipt_a = self.writer.submit(a, elapsed_ns=122)
        receipt_b = self.writer.submit(b, elapsed_ns=123)
        self.assertEqual((receipt_a.commit_seq, receipt_b.commit_seq), (2, 3))
        self.assertEqual(self.writer.submit(second).commit_seq, 4)
        self.assertEqual(self.select(
            "SELECT input_seq, recorded_commit_seq FROM recent_observation ORDER BY input_seq"
        ), [(1, 1), (4, 4)])
        self.assertEqual(self.select(
            "SELECT scheduled, selection_assessed, selection_selected FROM bucket_coverage"
        ), [(2, 2, 0)])
        self.assertEqual(self.select(
            "SELECT last_input_seq, created_commit_seq, last_commit_seq FROM quality_bucket"
        ), [(4, 1, 4)])
        self.assertEqual(self.select(
            "SELECT event_seq, recorded_commit_seq, evaluated_commit_seq FROM diagnostic_event ORDER BY event_seq"
        ), [(2, 2, 1), (3, 3, 1)])
        self.assertEqual(self.writer.read_assessments(), (a, b))
        view = self.writer.read_rtt_window()
        self.assertEqual((view.through_input_seq, view.population_count, view.selection_assessed),
                         (4, 2, 2))
        self.assertEqual(self.select("SELECT commit_seq FROM batch_receipt ORDER BY commit_seq"),
                         [(3,), (4,)])
        sealed = self.writer.seal_window(CLOSE_NS)
        self.assertEqual((sealed.cutoff_input_seq, sealed.commit_seq), (4, 5))
        with self.assertRaisesRegex(ValueError, "^terminal-reconciliation-unavailable$"):
            self.writer.submit(a, elapsed_ns=FINAL_WINDOW_NS)
        with self.assertRaisesRegex(ValueError, "^terminal-reconciliation-unavailable$"):
            self.writer.submit(replace(a, event_ns=122), elapsed_ns=FINAL_WINDOW_NS)
        self.assertEqual(self.writer.submit(b, elapsed_ns=FINAL_WINDOW_NS), receipt_b)
        self.assertEqual(self.writer.submit(second).commit_seq, 4)
        self.assertEqual(self.writer.read_assessments(), (a, b))

    def test_duplicate_and_conflicting_assessment_identity_do_not_gain_credit(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        a = self.producer.assess(b"e" * 16, first.round_id, 120)
        self.assertEqual(self.producer.assess(a.assessment_id, first.round_id, 120), a)
        self.assertEqual(self.producer._next_input_seq, 3)
        with self.assertRaisesRegex(ValueError, "^terminal-conflicting-assessment$"):
            self.producer.assess(a.assessment_id, first.round_id, 121)
        receipt = self.writer.submit(a, elapsed_ns=121)
        original = (self.effects(), self.select("SELECT * FROM diagnostic_event"))
        self.assertEqual(self.writer.submit(a, elapsed_ns=122), receipt)
        for changed in (replace(a, event_ns=121), replace(a, assessment_id=b"z" * 16)):
            with self.subTest(changed=changed):
                with self.assertRaisesRegex(ValueError, "^terminal-conflicting-assessment$"):
                    self.writer.submit(changed, elapsed_ns=122)
        self.assertEqual((self.effects(), self.select("SELECT * FROM diagnostic_event")), original)

    def test_expired_and_sealed_late_facts_leave_the_original_population(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        before = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-assessment-expired$"):
            self.producer.assess(b"e" * 16, first.round_id, FINAL_WINDOW_NS)
        self.assertEqual(self.producer._next_input_seq, 2)
        a = self.producer.assess(b"e" * 16, first.round_id, 120)
        with self.assertRaisesRegex(ValueError, "^terminal-assessment-expired$"):
            self.writer.submit(a, elapsed_ns=FINAL_WINDOW_NS)
        self.assertEqual((self.effects(), self.select("SELECT * FROM diagnostic_event")), (before, []))
        self.writer.submit(a, elapsed_ns=121)
        self.writer.seal_window(CLOSE_NS)
        after = (self.effects(), self.select("SELECT * FROM diagnostic_event"))
        b = self.producer.assess(b"f" * 16, first.round_id, 122)
        with self.assertRaisesRegex(ValueError, "^terminal-window-sealed$"):
            self.writer.submit(b, elapsed_ns=123)
        self.assertEqual((self.effects(), self.select("SELECT * FROM diagnostic_event")), after)

    def test_assessment_insert_and_summary_are_one_rollback_unit(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        a = self.producer.assess(b"e" * 16, first.round_id, 120)
        before = self.effects()
        run = self.writer._execute

        def interrupt(sql: str, values: tuple[object, ...] = ()) -> None:
            if sql.startswith("UPDATE bucket_coverage SET selection_assessed"):
                raise sqlite3.OperationalError("deliberate assessment interruption")
            run(sql, values)

        with patch.object(self.writer, "_execute", side_effect=interrupt):
            with self.assertRaisesRegex(sqlite3.OperationalError,
                                        "^deliberate assessment interruption$"):
                self.writer.submit(a, elapsed_ns=121)
        self.assertEqual(self.effects(), before)
        self.assertEqual(self.select("SELECT * FROM diagnostic_event"), [])
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.writer.submit(a, elapsed_ns=121).commit_seq, 2)

    def test_assessment_readback_refuses_event_and_pinned_receipt_substitution(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        a = self.producer.assess(b"e" * 16, first.round_id, 120)
        receipt = self.writer.submit(a, elapsed_ns=121)
        second = self.producer.complete(b"2" * 16, (SECOND,))
        self.writer.submit(second)
        self.writer._db.execute("UPDATE diagnostic_event SET event_ns = 122")
        with self.assertRaisesRegex(ValueError, "^terminal-assessment-readback$"):
            self.writer.read_assessments()
        self.writer._db.execute("UPDATE diagnostic_event SET event_ns = 120")
        self.writer._db.execute("UPDATE batch_receipt SET content_digest = ? WHERE commit_seq = 2",
                                (b"x" * 32,))
        with self.assertRaisesRegex(ValueError, "^terminal-assessment-receipt$"):
            self.writer.read_rtt_window()
        self.writer._db.execute("UPDATE batch_receipt SET content_digest = ? WHERE commit_seq = 2",
                                (receipt.content_digest,))
        self.assertEqual(self.writer.read_assessments(), (a,))

    def test_assessment_wrong_owner_and_unavailable_store_do_not_publish(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(first)
        a = self.producer.assess(b"e" * 16, first.round_id, 120)
        before = self.effects()
        for changed in (replace(a, history_id=b"x" * 16),
                        replace(a, producer_id=b"x" * 16)):
            with self.subTest(changed=changed):
                with self.assertRaisesRegex(ValueError, "^terminal-current-producer$"):
                    self.writer.submit(changed, elapsed_ns=121)
        self.assertEqual(self.effects(), before)
        self.assertEqual(self.select("SELECT * FROM diagnostic_event"), [])
        self.writer._available = False
        with self.assertRaisesRegex(ValueError, "^terminal-owner-unavailable$"):
            self.writer.submit(a, elapsed_ns=121)
        self.assertEqual(self.select("SELECT last_commit_seq FROM q_meta"), [(1,)])
        self.assertEqual(self.select("SELECT * FROM diagnostic_event"), [])

    def test_assessment_commit_result_uncertainty_poisons_owner(self) -> None:
        for completes in (False, True):
            with self.subTest(completes=completes):
                producer = TerminalProducer(HISTORY, PRODUCER)
                writer = TerminalBatchFixture(producer)
                self.addCleanup(writer.close)
                first = producer.complete(b"1" * 16, (FIRST,))
                writer.submit(first)
                a = producer.assess(b"e" * 16, first.round_id, 120)
                run = writer._execute

                def uncertain(sql: str, values: tuple[object, ...] = ()) -> None:
                    if sql == "COMMIT":
                        if completes:
                            run(sql, values)
                        raise sqlite3.OperationalError("deliberate missing assessment result")
                    run(sql, values)

                with patch.object(writer, "_execute", side_effect=uncertain):
                    with self.assertRaisesRegex(CommitUncertain, "^terminal-commit-uncertain$"):
                        writer.submit(a, elapsed_ns=121)
                self.assertFalse(writer._db.in_transaction)
                self.assertEqual(writer._db.execute(
                    "SELECT last_commit_seq FROM q_meta").fetchone(), (1 + int(completes),))
                self.assertEqual(writer._db.execute(
                    "SELECT count(*) FROM diagnostic_event").fetchone(), (int(completes),))
                self.assertEqual(writer._db.execute(
                    "SELECT count(*) FROM recent_observation").fetchone(), (1,))
                with self.assertRaisesRegex(ValueError, "^terminal-owner-unavailable$"):
                    writer.submit(a, elapsed_ns=121)

    def test_missing_retained_receipt_refuses_both_fact_kinds_but_pruned_neighbor_reads(self) -> None:
        for assessment_second in (True, False):
            with self.subTest(assessment_second=assessment_second):
                producer = TerminalProducer(HISTORY, PRODUCER)
                writer = TerminalBatchFixture(producer)
                self.addCleanup(writer.close)
                first = producer.complete(b"1" * 16, (FIRST,))
                writer.submit(first)
                if assessment_second:
                    a = producer.assess(b"e" * 16, first.round_id, 120)
                    writer.submit(a, elapsed_ns=121)
                second = producer.complete(b"2" * 16, (SECOND,))
                writer.submit(second)
                if not assessment_second:
                    a = producer.assess(b"e" * 16, first.round_id, 120)
                    writer.submit(a, elapsed_ns=121)
                self.assertEqual(writer._db.execute(
                    "SELECT commit_seq FROM batch_receipt ORDER BY commit_seq").fetchall(),
                    [(2,), (3,)])
                self.assertEqual(writer.read_assessments(), (a,))
                retained = writer._db.execute(
                    "SELECT * FROM batch_receipt WHERE commit_seq = 2").fetchone()
                writer._db.execute("DELETE FROM batch_receipt WHERE commit_seq = 2")
                for read in (writer.read_rtt_window, writer.read_assessments,
                             lambda: writer.seal_window(CLOSE_NS)):
                    with self.assertRaisesRegex(ValueError, "^terminal-receipt-window$"):
                        read()
                writer._db.execute("INSERT INTO batch_receipt VALUES (?, ?, ?, ?, ?, ?, ?)",
                                   retained)
                self.assertEqual(writer.read_assessments(), (a,))
                self.assertEqual(writer.seal_window(CLOSE_NS).commit_seq, 4)

    def test_success_then_timeout_publish_exact_family_once_per_round(self) -> None:
        first, second = self.two_rounds()
        tracer: list[str] = []
        self.writer._db.set_trace_callback(tracer.append)
        try:
            receipt1 = self.writer.submit(first)
            self.assertEqual(
                self.select("SELECT scheduled, received FROM bucket_coverage"), [(1, 1)]
            )
            receipt2 = self.writer.submit(second)
        finally:
            self.writer._db.set_trace_callback(None)
        self.assertEqual(
            [statement for statement in tracer if statement in ("BEGIN", "COMMIT", "ROLLBACK")],
            ["BEGIN", "COMMIT", "BEGIN", "COMMIT"],
        )
        self.assertEqual(
            self.select("""SELECT observation_id, attempt_id, observed_ns, value_ns, absence_reason,
                                  input_seq, recorded_commit_seq FROM recent_observation ORDER BY input_seq"""),
            [(b"o" * 16, b"a" * 16, 86, 7, None, 1, 1),
             (b"t" * 16, b"b" * 16, 108, None, 2, 2, 2)],
        )
        self.assertEqual(
            self.select("""SELECT first_input_seq, last_input_seq, cohort_start_ns, cohort_end_ns,
                                  first_observation_ns, last_observation_ns, last_usable_ns,
                                  last_completion_ns, state, created_commit_seq, last_commit_seq
                           FROM quality_bucket"""),
            [(1, 2, 0, 100, 86, 108, 86, 108, 1, 1, 2)],
        )
        self.assertEqual(
            self.select("""SELECT scheduled, admitted, sent, delivered_attempts, received, parse_valid,
                                  protocol_valid, estimator_eligible, auth_applicable, auth_checked,
                                  auth_passed, selection_assessed, selection_selected,
                                  known_missing_attempts, missing_count_state FROM bucket_coverage"""),
            [(2, 2, 2, 2, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1)],
        )
        self.assertEqual(
            self.select("SELECT stage, outcome, count FROM stage_outcome_count ORDER BY stage, outcome"),
            [(1, 4, 2), (2, 4, 2), (3, 4, 2), (4, 4, 1), (4, 5, 1),
             (5, 1, 1), (5, 4, 1), (6, 1, 1), (6, 4, 1), (7, 1, 1), (7, 3, 1)],
        )
        self.assertEqual(
            self.select("""SELECT population_count, valid_count, min_ns, max_ns, anchor_ns,
                                  mean_delta_ns, m2_ns2, value_state FROM metric_summary"""),
            [(2, 1, 7, 7, 7, 0.0, 0.0, 1)],
        )
        self.assertEqual(self.select("SELECT reason, count FROM metric_absence_count"), [(2, 1)])
        self.assertEqual(self.select(
            "SELECT state, population_count, valid_count, median_lower_ns, median_upper_ns FROM aggregation_window"
        ), [(1, 2, 1, None, None)])
        self.assertEqual(
            (receipt1.batch_id, receipt2.batch_id),
            (bytes.fromhex("00000000000000010000000000000001"),
             bytes.fromhex("00000000000000020000000000000002")),
        )
        self.assertEqual((receipt2.history_id, receipt2.producer_id), (HISTORY, PRODUCER))
        self.assertEqual(self.select(
            "SELECT first_input_seq, last_input_seq, commit_seq FROM batch_receipt ORDER BY commit_seq"
        ), [(1, 1, 1), (2, 2, 2)])
        self.assertEqual(self.select(
            "SELECT committed_through_seq, last_batch_id, last_commit_seq FROM producer_frontier"
        ), [(2, receipt2.batch_id, 2)])
        self.assertEqual(self.select(
            "SELECT last_commit_seq, retained_from_commit, coverage_state FROM q_meta"
        ), [(2, 1, 1)])
        present = self.writer.read_recent(FIRST.observation_id)
        timeout = self.writer.read_recent(SECOND.observation_id)
        self.assertEqual((present.value.metric, present.value.value_ns, present.value.absence),
                         (Metric.RTT_NS, 7, None))
        self.assertEqual((timeout.value.value_ns, timeout.value.absence, timeout.observed_ns),
                         (None, Absence.NOT_PRODUCED, 108))

        original = self.effects()
        self.assertEqual(self.writer.submit(self.producer.complete(first.round_id, (FIRST,))), receipt1)
        self.assertEqual(self.writer.submit(second), receipt2)
        self.assertEqual(self.effects(), original)

    def test_first_timeout_remains_a_complete_terminal_batch_without_rtt(self) -> None:
        receipt = self.writer.submit(self.producer.complete(b"1" * 16, (SECOND,)))
        self.assertEqual(receipt.commit_seq, 1)
        self.assertEqual(
            self.select("SELECT population_count, valid_count, anchor_ns, value_state FROM metric_summary"),
            [(1, 0, None, 0)],
        )
        self.assertEqual(self.select("SELECT reason, count FROM metric_absence_count"), [(2, 1)])
        self.assertEqual(self.select("SELECT sent, received, known_missing_attempts FROM bucket_coverage"),
                         [(1, 0, 0)])

    def test_known_cancellation_positions_preserve_literal_stage_truth_and_rtt_absence(self) -> None:
        # Independent stage oracle: both are scheduled/admitted. Only the
        # after-send cancellation reaches the sent denominator. Neither has a
        # received response or RTT, even when completion crosses the cohort end.
        before_send, after_send = cancelled_pair()
        cancelled = self.producer.complete(b"1" * 16, (before_send, after_send))
        first_receipt = self.writer.submit(cancelled)
        preliminary = self.writer.read_rtt_window()
        self.assertEqual((preliminary.population_count, preliminary.valid_count, preliminary.moments),
                         (2, 0, None))
        self.assertEqual(self.select(
            "SELECT scheduled, admitted, sent, delivered_attempts, received, parse_valid, "
            "protocol_valid, known_missing_attempts FROM bucket_coverage"
        ), [(2, 2, 1, 2, 0, 0, 0, 0)])
        self.assertEqual(self.select(
            "SELECT input_seq, observed_ns, value_ns, absence_reason "
            "FROM recent_observation ORDER BY input_seq"
        ), [(1, 105, None, 2), (2, 44, None, 2)])
        self.assertEqual(self.select("SELECT reason, count FROM metric_absence_count"), [(2, 2)])

        healthy = self.producer.complete(b"2" * 16, (FIRST, SECOND))
        second_receipt = self.writer.submit(healthy)
        self.assertEqual((first_receipt.commit_seq, second_receipt.commit_seq), (1, 2))
        self.assertEqual(self.select(
            "SELECT scheduled, admitted, sent, delivered_attempts, received, parse_valid, "
            "protocol_valid, auth_applicable, auth_checked, auth_passed, known_missing_attempts "
            "FROM bucket_coverage"
        ), [(4, 4, 3, 4, 1, 1, 1, 0, 0, 0, 0)])
        self.assertEqual(self.select(
            "SELECT stage, outcome, count FROM stage_outcome_count ORDER BY stage, outcome"
        ), [
            (1, 4, 4), (2, 4, 4), (3, 4, 3), (3, 7, 1),
            (4, 1, 1), (4, 4, 1), (4, 5, 1), (4, 8, 1),
            (5, 1, 3), (5, 4, 1), (6, 1, 3), (6, 4, 1),
            (7, 1, 3), (7, 3, 1),
        ])
        self.assertEqual(self.select(
            "SELECT population_count, valid_count, min_ns, max_ns, value_state "
            "FROM metric_summary"
        ), [(4, 1, 7, 7, 1)])
        self.assertEqual(self.select("SELECT reason, count FROM metric_absence_count"), [(2, 3)])
        for attempt in (before_send, after_send):
            actual = self.writer.read_recent(attempt.observation_id)
            self.assertEqual((actual.observed_ns, actual.value.value_ns, actual.value.absence),
                             (attempt.completed_ns, None, Absence.NOT_PRODUCED))
        self.assertEqual(self.writer.read_recent(FIRST.observation_id).value.value_ns, 7)
        sealed = self.writer.seal_window(CLOSE_NS)
        self.assertEqual(sealed.median, MedianPair(7, 7))
        self.assertEqual((self.writer.read_rtt_window().population_count,
                          self.writer.read_rtt_window().valid_count), (4, 1))

        original = self.effects()
        self.assertEqual(self.writer.submit(cancelled), first_receipt)
        self.assertEqual(self.writer.submit(healthy), second_receipt)
        self.assertEqual(self.effects(), original)
        self.writer._db.execute(
            "UPDATE stage_outcome_count SET count = 2 WHERE stage = 3 AND outcome = 7"
        )
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-preliminary-readback$"):
            self.writer.read_rtt_window()
        with self.assertRaisesRegex(ValueError, "^terminal-preliminary-readback$"):
            self.writer.submit(cancelled)
        self.assertEqual(self.effects(), changed)
        self.writer._db.execute(
            "UPDATE stage_outcome_count SET count = 1 WHERE stage = 3 AND outcome = 7"
        )
        self.assertEqual(self.writer.read_rtt_window().median, MedianPair(7, 7))

    def test_known_cancellation_batch_rolls_back_after_rows_and_can_retry(self) -> None:
        before_send, after_send = cancelled_pair()
        cancelled = self.producer.complete(b"1" * 16, (before_send, after_send))
        original = self.effects()
        reached: list[str] = []

        def refuse_meta(action, table, column, database, owner):
            if action == sqlite3.SQLITE_UPDATE and table == "q_meta" and column == "last_commit_seq":
                reached.append(column)
                return sqlite3.SQLITE_DENY
            return sqlite3.SQLITE_OK

        self.writer._db.set_authorizer(refuse_meta)
        try:
            with self.assertRaises(sqlite3.DatabaseError):
                self.writer.submit(cancelled)
        finally:
            self.writer._db.set_authorizer(None)
        self.assertEqual(reached, ["last_commit_seq"])
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.effects(), original)
        self.assertEqual(self.writer.submit(cancelled).commit_seq, 1)
        self.assertEqual(self.writer.read_rtt_window().valid_count, 0)

    def test_fresh_batch_refuses_changed_prior_stage_before_replacing_counts(self) -> None:
        first = self.producer.complete(b"1" * 16, cancelled_pair())
        self.assertEqual(self.writer.submit(first).commit_seq, 1)
        second = self.producer.complete(b"2" * 16, (FIRST, SECOND))
        self.writer._db.execute(
            "UPDATE stage_outcome_count SET count = 2 WHERE stage = 3 AND outcome = 7"
        )
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-preliminary-readback$"):
            self.writer.read_rtt_window()
        with self.assertRaisesRegex(ValueError, "^terminal-preliminary-readback$"):
            self.writer.submit(second)
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.effects(), changed)
        self.writer._db.execute(
            "UPDATE stage_outcome_count SET count = 1 WHERE stage = 3 AND outcome = 7"
        )
        self.assertEqual(self.writer.submit(second).commit_seq, 2)
        self.assertEqual(self.writer.read_rtt_window().population_count, 4)

    def test_first_batch_refuses_changed_empty_window_before_replacing_counts(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer._db.execute("UPDATE aggregation_window SET population_count = 1")
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-window-readback$"):
            self.writer.submit(first)
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.effects(), changed)
        self.writer._db.execute("UPDATE aggregation_window SET population_count = 0")
        self.assertEqual(self.writer.submit(first).commit_seq, 1)
        self.assertEqual(self.writer.read_rtt_window().population_count, 1)

    def test_first_batch_refuses_orphaned_derived_family_before_replacing_it(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        # Fabricate a same-key cohort before the frontier acknowledges any input.
        with self.writer._transaction():
            projection = _project(self.writer._observations(first, 1), (first,))
            self.writer._write_population(projection, 1)
            self.writer._execute(
                "UPDATE aggregation_window SET population_count = 0, valid_count = 0"
            )
            self.writer._execute(
                "UPDATE stage_outcome_count SET count = 2 WHERE stage = 3 AND outcome = 4"
            )
        self.assertEqual(self.select(
            "SELECT stage, outcome, count FROM stage_outcome_count WHERE stage = 3"
        ), [(3, 4, 2)])
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-empty-population$"):
            self.writer.submit(first)
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.effects(), changed)
        with self.writer._transaction():
            for table in (
                "stage_outcome_count", "metric_absence_count", "metric_summary",
                "bucket_coverage", "quality_bucket",
            ):
                self.writer._execute(f"DELETE FROM {table} WHERE history_id = ?", (HISTORY,))
        self.assertEqual(self.writer.submit(first).commit_seq, 1)
        self.assertEqual(self.writer.read_rtt_window().population_count, 1)

    def test_changed_source_refuses_new_batch_and_window_seal(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.assertEqual(self.writer.submit(first).commit_seq, 1)
        self.writer._db.execute("UPDATE source_snapshot SET service_host = 'altered.invalid'")
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-source-meaning$"):
            self.writer.read_rtt_window()
        with self.assertRaisesRegex(ValueError, "^terminal-source-meaning$"):
            self.writer.seal_window(CLOSE_NS)
        second = self.producer.complete(b"2" * 16, (SECOND,))
        with self.assertRaisesRegex(ValueError, "^terminal-source-meaning$"):
            self.writer.submit(second)
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.effects(), changed)
        self.writer._db.execute("UPDATE source_snapshot SET service_host = 'fixture.invalid'")
        self.assertEqual(self.writer.submit(second).commit_seq, 2)
        self.assertEqual(self.writer.seal_window(CLOSE_NS).cutoff_input_seq, 2)

    def test_empty_assessment_read_checks_context_and_population(self) -> None:
        self.assertEqual(self.writer.read_assessments(), ())
        before = self.effects()
        self.writer._db.execute("UPDATE source_snapshot SET service_host = 'altered.invalid'")
        with self.assertRaisesRegex(ValueError, "^terminal-source-meaning$"):
            self.writer.read_assessments()
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.effects(), before)
        self.writer._db.execute("UPDATE source_snapshot SET service_host = 'fixture.invalid'")

        self.writer._db.execute("UPDATE aggregate_context SET evaluator_revision = 2 WHERE context_id = 2")
        with self.assertRaisesRegex(ValueError, "^terminal-context-meaning$"):
            self.writer.read_assessments()
        self.assertFalse(self.writer._db.in_transaction)
        self.writer._db.execute("UPDATE aggregate_context SET evaluator_revision = 1 WHERE context_id = 2")
        self.assertEqual(self.writer.read_assessments(), ())

        first = self.producer.complete(b"1" * 16, (FIRST,))
        with self.writer._transaction():
            projection = _project(self.writer._observations(first, 1), (first,))
            self.writer._write_population(projection, 1)
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-empty-population$"):
            self.writer.read_assessments()
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.effects(), changed)

    def test_unissued_source_or_context_refuses_reads_and_writes(self) -> None:
        unissued_source: str = """INSERT INTO source_snapshot (
            history_id, source_id, definition_namespace, logical_source, endpoint_id,
            definition_digest, protocol, service_host, service_port, label,
            profile_digest, provenance_kind
        ) VALUES (?, 2, 'fixture', 'extra', 'extra', zeroblob(32), 1,
                  'extra.invalid', 123, 'Extra', zeroblob(32), 2)"""
        unissued_context: str = """INSERT INTO aggregate_context (
            history_id, context_id, source_id, scope, compatibility_revision,
            evaluator_revision, network_id, path_kind, address_family, peer_presence,
            policy_digest, protocol_profile_digest, clock_kind, clock_segment_id
        ) VALUES (?, 3, 1, 1, 1, 1, zeroblob(16), 1, 0, 0,
                  zeroblob(32), zeroblob(32), 1, ?)"""
        command: str
        bindings: tuple[bytes, ...]
        delete: str
        error: str
        for command, bindings, delete, error in (
            (unissued_source, (HISTORY,), "DELETE FROM source_snapshot WHERE source_id = 2",
             "terminal-source-meaning"),
            (unissued_context, (HISTORY, b"s" * 16),
             "DELETE FROM aggregate_context WHERE context_id = 3", "terminal-context-meaning"),
        ):
            operation: str
            for operation in ("read", "append", "seal"):
                with self.subTest(error=error, operation=operation):
                    producer: TerminalProducer = TerminalProducer(HISTORY, PRODUCER)
                    writer: TerminalBatchFixture = TerminalBatchFixture(producer)
                    self.addCleanup(writer.close)
                    first: TerminalBatch = producer.complete(b"1" * 16, (FIRST,))
                    self.assertEqual(writer.submit(first).commit_seq, 1)
                    current: RttWindowView = writer.read_rtt_window()
                    self.assertEqual(current.population_count, 1)
                    second: TerminalBatch | None = (
                        producer.complete(b"2" * 16, (SECOND,)) if operation == "append" else None
                    )
                    writer._db.execute(command, bindings)
                    before: tuple[str, ...] = tuple(writer._db.iterdump())
                    with self.assertRaisesRegex(ValueError, f"^{error}$"):
                        if second is not None:
                            writer.submit(second)
                        elif operation == "seal":
                            writer.seal_window(CLOSE_NS)
                        else:
                            writer.read_rtt_window()
                    self.assertFalse(writer._db.in_transaction)
                    self.assertEqual(tuple(writer._db.iterdump()), before)
                    writer._db.execute(delete)
                    self.assertEqual(writer.read_rtt_window(), current)
                    if second is not None:
                        self.assertEqual(writer.submit(second).commit_seq, 2)
                    elif operation == "seal":
                        self.assertEqual(writer.seal_window(CLOSE_NS).cutoff_input_seq, 1)

    def test_empty_assessment_read_rejects_changed_window(self) -> None:
        self.assertEqual(self.writer.read_assessments(), ())
        first = self.producer.complete(b"1" * 16, (FIRST,))
        for column, invalid, original in (
            ("population_count", 1, 0),
            ("coverage_state", 2, 3),
        ):
            with self.subTest(column=column):
                self.writer._db.execute(
                    f"UPDATE aggregation_window SET {column} = ?", (invalid,)
                )
                changed = self.effects()
                try:
                    with self.assertRaisesRegex(ValueError, "^terminal-window-readback$"):
                        self.writer.read_assessments()
                    self.assertFalse(self.writer._db.in_transaction)
                    self.assertEqual(self.effects(), changed)
                    with self.assertRaisesRegex(ValueError, "^terminal-window-readback$"):
                        self.writer.submit(first)
                    self.assertFalse(self.writer._db.in_transaction)
                    self.assertEqual(self.effects(), changed)
                finally:
                    self.writer._db.execute(
                        f"UPDATE aggregation_window SET {column} = ?", (original,)
                    )
                self.assertEqual(self.writer.read_assessments(), ())
        self.assertEqual(self.writer.submit(first).commit_seq, 1)

    def test_unissued_gap_refuses_empty_read_and_first_append(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        self.assertEqual(self.writer.read_assessments(), ())
        self.insert_stream_gap()
        changed = self.effects()
        for action in (self.writer.read_assessments, lambda: self.writer.submit(first)):
            with self.assertRaisesRegex(ValueError, "^terminal-unissued-coverage-gap$"):
                action()
            self.assertFalse(self.writer._db.in_transaction)
            self.assertEqual(self.effects(), changed)
        self.writer._db.execute("DELETE FROM coverage_gap")
        self.assertEqual(self.writer.read_assessments(), ())
        self.assertEqual(self.writer.submit(first).commit_seq, 1)
        self.assertEqual(self.writer.read_rtt_window().coverage, RecordCoverage.COMPLETE)

    def test_unissued_gap_refuses_populated_reads_replay_appends_and_seal(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        receipt = self.writer.submit(first)
        self.assertEqual(self.writer.read_rtt_window().coverage, RecordCoverage.COMPLETE)
        self.assertEqual(self.writer.read_assessments(), ())
        self.insert_stream_gap()
        assessment = self.producer.assess(b"e" * 16, first.round_id, 120)
        second = self.producer.complete(b"2" * 16, (SECOND,))
        changed = self.effects()
        for action in (
            self.writer.read_rtt_window,
            self.writer.read_assessments,
            lambda: self.writer.read_recent(FIRST.observation_id),
            lambda: self.writer.submit(first),
            lambda: self.writer.submit(assessment, elapsed_ns=121),
            lambda: self.writer.submit(second),
            lambda: self.writer.seal_window(CLOSE_NS),
        ):
            with self.assertRaisesRegex(ValueError, "^terminal-unissued-coverage-gap$"):
                action()
            self.assertFalse(self.writer._db.in_transaction)
            self.assertEqual(self.effects(), changed)
        self.writer._db.execute("DELETE FROM coverage_gap")
        self.assertEqual(self.writer.submit(first), receipt)
        self.assertEqual(self.writer.submit(assessment, elapsed_ns=121).commit_seq, 2)
        self.assertEqual(self.writer.submit(second).commit_seq, 3)
        self.assertEqual(self.writer.read_assessments(), (assessment,))
        self.assertEqual(self.writer.read_rtt_window().population_count, 2)
        self.assertEqual(self.writer.seal_window(CLOSE_NS).cutoff_input_seq, 3)

    def test_unissued_window_refuses_empty_history_before_first_commit(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        query = (HISTORY, PRODUCER, 1, b"s" * 16, 100)
        self.assertIsNone(self.writer.read_latest_health(*query))
        self.insert_unissued_window(0)
        self.assertEqual(self.select("PRAGMA foreign_key_check"), [])
        changed = self.effects()
        total_changes = self.writer._db.total_changes
        for name, action in (
            ("latest health", lambda: self.writer.read_latest_health(*query)),
            ("first append", lambda: self.writer.submit(first)),
        ):
            with self.subTest(action=name):
                with self.assertRaisesRegex(ValueError, "^terminal-window-roster$"):
                    action()
                self.assertFalse(self.writer._db.in_transaction)
                self.assertEqual(self.effects(), changed)
                self.assertEqual(self.writer._db.total_changes, total_changes)
        self.writer._db.execute("DELETE FROM aggregation_window WHERE window_epoch_id = ?",
                                (UNISSUED_WINDOW,))
        self.assertEqual(self.writer.submit(first).commit_seq, 1)
        self.assertEqual(self.writer.read_recent(FIRST.observation_id).value.value_ns, 7)

    def test_unissued_window_cannot_replace_the_sole_issued_key(self) -> None:
        query = (HISTORY, PRODUCER, 1, b"s" * 16, 100)
        for column, original, replacement in (
            ("window_epoch_id", b"w" * 16, UNISSUED_WINDOW),
            ("window_index", 0, 1),
            ("metric_id", 1, 2),
            ("metric_context_id", 2, 1),
        ):
            with self.subTest(column=column):
                statement = f"UPDATE aggregation_window SET {column} = ?"
                self.writer._db.execute(statement, (replacement,))
                self.assertEqual(self.select("PRAGMA foreign_key_check"), [])
                changed = self.effects()
                with self.assertRaisesRegex(ValueError, "^terminal-window-roster$"):
                    self.writer.read_latest_health(*query)
                self.assertFalse(self.writer._db.in_transaction)
                self.assertEqual(self.effects(), changed)
                self.writer._db.execute(statement, (original,))
                self.assertIsNone(self.writer.read_latest_health(*query))

    def test_unissued_window_with_linked_observation_refuses_read_replay_and_seal(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        receipt = self.writer.submit(first)
        query = (HISTORY, PRODUCER, 1, b"s" * 16, 100)
        healthy = self.writer.read_latest_health(*query)
        self.insert_unissued_window(1)
        self.writer._db.execute(
            """INSERT INTO recent_observation VALUES (
                  ?, ?, ?, ?, 1, ?, 0, 1, 2, 99, ?, 1, 999, NULL, 2, 1)""",
            (HISTORY, PRODUCER, b"x" * 16, b"y" * 16, UNISSUED_WINDOW, b"s" * 16),
        )
        self.assertEqual(self.select("PRAGMA foreign_key_check"), [])
        changed = self.effects()
        total_changes = self.writer._db.total_changes
        for name, action in (
            ("latest health", lambda: self.writer.read_latest_health(*query)),
            ("RTT window", self.writer.read_rtt_window),
            ("observation", lambda: self.writer.read_recent(FIRST.observation_id)),
            ("assessments", self.writer.read_assessments),
            ("explanations", lambda: self.writer.read_recent_explanations(
                HISTORY, 1, b"s" * 16, limit=1)),
            ("batch replay", lambda: self.writer.submit(first)),
            ("seal", lambda: self.writer.seal_window(CLOSE_NS)),
        ):
            with self.subTest(action=name):
                with self.assertRaisesRegex(ValueError, "^terminal-window-roster$"):
                    action()
                self.assertFalse(self.writer._db.in_transaction)
                self.assertEqual(self.effects(), changed)
                self.assertEqual(self.writer._db.total_changes, total_changes)
        self.writer._db.execute("DELETE FROM recent_observation WHERE window_epoch_id = ?",
                                (UNISSUED_WINDOW,))
        self.writer._db.execute("DELETE FROM aggregation_window WHERE window_epoch_id = ?",
                                (UNISSUED_WINDOW,))
        self.assertEqual(self.writer.read_latest_health(*query), healthy)
        self.assertEqual(self.writer.submit(first), receipt)
        self.assertEqual(self.writer.seal_window(CLOSE_NS).median, MedianPair(7, 7))

    def test_equal_window_keys_in_separate_histories_keep_their_own_inputs(self) -> None:
        first = self.producer.complete(b"1" * 16, (FIRST,))
        other_producer = TerminalProducer(b"j" * 16, PRODUCER)
        other = TerminalBatchFixture(other_producer)
        self.addCleanup(other.close)
        other_attempt = replace(FIRST, rtt_ns=3)
        other_first = other_producer.complete(first.round_id, (other_attempt,))
        with self.assertRaisesRegex(ValueError, "^terminal-current-producer$"):
            other.submit(first)
        self.writer.submit(first)
        other.submit(other_first)
        self.assertEqual(self.writer.seal_window(CLOSE_NS).median, MedianPair(7, 7))
        self.assertEqual(other.seal_window(CLOSE_NS).median, MedianPair(3, 3))
        self.assertEqual(self.writer.read_rtt_window().window_epoch_id,
                         other.read_rtt_window().window_epoch_id)

    def test_unknown_completion_remains_unadmitted_without_a_time_provenance_contract(self) -> None:
        original = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-outcome$"):
            TerminalAttempt(b"u" * 16, b"U" * 16, 1, 2, Outcome.UNKNOWN_COMPLETION, None)
        for outcome in (Outcome.BEFORE_SEND_CANCELLED, Outcome.AFTER_SEND_CANCELLED):
            with self.subTest(outcome=outcome):
                with self.assertRaisesRegex(ValueError, "^terminal-outcome$"):
                    TerminalAttempt(b"u" * 16, b"U" * 16, 1, 2, outcome, 0)
        self.assertEqual(self.effects(), original)

    def test_multi_attempt_round_has_one_commit_and_oversize_does_not_consume_input(self) -> None:
        third = replace(FIRST, attempt_id=b"c" * 16, observation_id=b"u" * 16)
        with self.assertRaisesRegex(ValueError, "^terminal-batch-size$"):
            self.producer.complete(b"1" * 16, (FIRST, SECOND, third))
        batch = self.producer.complete(b"1" * 16, (FIRST, SECOND))
        acceptance = self.writer.submit(batch)
        self.assertEqual((acceptance.first_input_seq, acceptance.last_input_seq, acceptance.commit_seq),
                         (1, 2, 1))
        self.assertEqual(self.select(
            "SELECT input_seq, recorded_commit_seq FROM recent_observation ORDER BY input_seq"
        ), [(1, 1), (2, 1)])
        self.assertEqual(self.select("SELECT last_commit_seq, committed_through_seq FROM producer_frontier"),
                         [(1, 2)])
        self.assertEqual(self.writer.submit(batch), acceptance)

    def test_multiple_rtts_preserve_exact_extrema_original_times_and_preliminary_moments(self) -> None:
        high: int = 172_799_999_999_990
        later = TerminalAttempt(b"l" * 16, b"L" * 16, 0, high + 2, Outcome.SUCCESS, high - 1)
        earlier = TerminalAttempt(b"e" * 16, b"E" * 16, 0, high - 3, Outcome.SUCCESS, high - 4)
        third = TerminalAttempt(b"t" * 16, b"T" * 16, 0, high + 1, Outcome.SUCCESS, high)
        timed_out = replace(SECOND, observation_id=b"x" * 16, completed_ns=high + 8)
        first = self.producer.complete(b"1" * 16, (later, earlier))
        first_receipt = self.writer.submit(first)
        summary: str = """SELECT population_count, valid_count, min_ns, max_ns, anchor_ns,
                                  mean_delta_ns, m2_ns2, value_state FROM metric_summary"""
        self.assertEqual(self.select(summary), [(2, 2, high - 4, high - 1, high - 4, 1.5, 4.5, 1)])
        second = self.producer.complete(b"2" * 16, (third, timed_out))
        self.assertEqual(self.writer.submit(second).commit_seq, 2)
        # Centered values 0, 3, 4 give mean 7/3 and squared deviations 26/3.
        self.assertEqual(self.select(summary), [(4, 3, high - 4, high, high - 4, 7 / 3, 26 / 3, 1)])
        self.assertEqual(self.select(
            "SELECT first_observation_ns, last_observation_ns, last_usable_ns, "
            "last_completion_ns FROM quality_bucket"
        ), [(high - 3, high + 8, high + 2, high + 8)])
        self.assertEqual(self.select(
            "SELECT input_seq, value_ns, absence_reason FROM recent_observation ORDER BY input_seq"
        ), [(1, high - 1, None), (2, high - 4, None), (3, high, None), (4, None, 2)])
        self.assertEqual(self.select("SELECT reason, count FROM metric_absence_count"), [(2, 1)])
        self.assertEqual(self.select(
            "SELECT state, population_count, valid_count, median_lower_ns, median_upper_ns FROM aggregation_window"
        ), [(1, 4, 3, None, None)])

        original = self.effects()
        self.assertEqual(self.writer.submit(first), first_receipt)
        self.assertEqual(self.effects(), original)
        self.writer._db.execute("UPDATE metric_summary SET m2_ns2 = 1.0")
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-preliminary-readback$"):
            self.writer.submit(first)
        self.assertEqual(self.effects(), changed)

    def test_six_zero_values_are_available_and_a_seventh_attempt_is_refused(self) -> None:
        attempts = tuple(
            TerminalAttempt(bytes((number,)) * 16, bytes((10 + number,)) * 16,
                            0, number, Outcome.SUCCESS, 0)
            for number in range(1, 8)
        )
        for index in range(0, 6, 2):
            batch = self.producer.complete(bytes((20 + index,)) * 16, attempts[index:index + 2])
            self.assertEqual(self.writer.submit(batch).last_input_seq, index + 2)
        self.assertEqual(self.select(
            "SELECT population_count, valid_count, min_ns, max_ns, anchor_ns, mean_delta_ns, m2_ns2, value_state "
            "FROM metric_summary"
        ), [(6, 6, 0, 0, 0, 0.0, 0.0, 1)])
        original = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-attempt-capacity$"):
            self.producer.complete(b"4" * 16, (attempts[-1],))
        self.assertEqual(self.effects(), original)

    def test_wide_rtt_moment_rounds_once_at_real_field_boundary(self) -> None:
        zero = replace(FIRST, started_ns=0, completed_ns=0, rtt_ns=0)
        span: int = (1 << 28) - 2
        wide = TerminalAttempt(b"w" * 16, b"W" * 16, 0, span, Outcome.SUCCESS, span)
        self.writer.submit(self.producer.complete(b"1" * 16, (zero, wide)))
        query: str = "SELECT mean_delta_ns, m2_ns2 FROM metric_summary"
        mean, m2 = self.select(query)[0]
        # span²/2 is halfway between consecutive binary64 numbers four units apart.
        expected: int = (1 << 55) - (1 << 29)
        self.assertEqual((mean, m2), (134_217_727.0, expected))
        self.assertIs(type(m2), float)

        adjacent = TerminalAttempt(b"x" * 16, b"X" * 16, 0, span, Outcome.SUCCESS, span - 10)
        self.writer.submit(self.producer.complete(b"2" * 16, (adjacent,)))
        # Direct squared deviations around the exact new mean sum to the literal M2.
        self.assertEqual(self.select(query), [(178_956_966.0, 48_038_393_519_887_784)])

    def test_changed_prior_timeout_cannot_join_a_new_or_replayed_population(self) -> None:
        first = self.producer.complete(b"1" * 16, (SECOND,))
        another_timeout = replace(SECOND, observation_id=b"u" * 16, attempt_id=b"c" * 16)
        second = self.producer.complete(b"2" * 16, (FIRST, another_timeout))
        first_receipt = self.writer.submit(first)
        self.writer._db.execute(
            "UPDATE recent_observation SET value_ns = 0, absence_reason = NULL WHERE input_seq = 1"
        )
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-retained-originals$"):
            self.writer.submit(second)
        self.assertEqual(self.effects(), changed)
        self.writer._db.execute(
            "UPDATE recent_observation SET value_ns = NULL, absence_reason = 2 WHERE input_seq = 1"
        )
        self.assertEqual(self.writer.submit(first), first_receipt)
        second_receipt = self.writer.submit(second)
        self.assertEqual(self.select("SELECT population_count, valid_count FROM metric_summary"), [(3, 1)])
        self.writer._db.execute(
            "UPDATE recent_observation SET value_ns = 0, absence_reason = NULL WHERE input_seq = 1"
        )
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-retained-originals$"):
            self.writer.submit(second)
        self.assertEqual(self.effects(), changed)
        self.writer._db.execute(
            "UPDATE recent_observation SET value_ns = NULL, absence_reason = 2 WHERE input_seq = 1"
        )
        self.assertEqual(self.writer.submit(second), second_receipt)

    def test_precommit_failure_after_raw_write_rolls_all_families_back_and_can_retry(self) -> None:
        first, second = self.two_rounds()
        self.writer.submit(first)
        original = self.effects()
        reached: list[str] = []

        def authorize(action, table, column, database, owner):
            if action == sqlite3.SQLITE_UPDATE and table == "q_meta" and column == "last_commit_seq":
                reached.append(column)
                return sqlite3.SQLITE_DENY
            return sqlite3.SQLITE_OK

        self.writer._db.set_authorizer(authorize)
        try:
            with self.assertRaises(sqlite3.DatabaseError):
                self.writer.submit(second)
        finally:
            self.writer._db.set_authorizer(None)
        self.assertEqual(reached, ["last_commit_seq"])
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.effects(), original)
        self.assertEqual(self.writer.submit(second).commit_seq, 2)
        self.assertEqual(self.effects()[8][1][-2:], (2, 2))

    def test_seal_while_paused_uses_own_commit_and_preserves_terminal_replay(self) -> None:
        slower = TerminalAttempt(b"s" * 16, b"S" * 16, 10, 50, Outcome.SUCCESS, 12)
        first = self.producer.complete(b"1" * 16, (slower, FIRST))
        first_receipt = self.writer.submit(first)
        before = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-window-before-cutoff$"):
            self.writer.seal_window(CLOSE_NS - 1)
        self.assertEqual(self.effects(), before)

        second = self.producer.complete(b"2" * 16, (SECOND,))
        with self.assertRaisesRegex(ValueError, "^terminal-window-pending-input$"):
            self.writer.seal_window(CLOSE_NS)
        self.assertEqual(self.effects(), before)
        self.writer.submit(second)
        before = self.effects()

        sealed = self.writer.seal_window(CLOSE_NS)
        self.assertEqual((sealed.cutoff_input_seq, sealed.commit_seq, sealed.median), (3, 3, MedianPair(7, 12)))
        self.assertEqual(self.select("SELECT last_commit_seq FROM q_meta"), [(3,)])
        self.assertEqual(self.select(
            """SELECT state, coverage_state, population_count, valid_count, cutoff_input_seq, sealed_commit_seq,
                      median_lower_ns, median_upper_ns, min_ns, max_ns, anchor_ns, mean_delta_ns, m2_ns2
               FROM aggregation_window"""
        ), [(3, 3, 3, 2, 3, 3, 7, 12, 7, 12, 7, 2.5, 12.5)])
        original = self.effects()
        self.assertEqual(original[1:-1], before[1:-1])
        self.assertEqual(self.writer.read_recent(FIRST.observation_id).value.value_ns, 7)

        statements: list[str] = []
        self.writer._db.set_trace_callback(statements.append)
        try:
            self.assertEqual(self.writer.seal_window(CLOSE_NS + 1), sealed)
            self.assertEqual(self.writer.submit(first), first_receipt)
        finally:
            self.writer._db.set_trace_callback(None)
        self.assertFalse(any(sql.startswith(("UPDATE", "INSERT", "DELETE")) for sql in statements))
        late = replace(SECOND, observation_id=b"l" * 16, attempt_id=b"L" * 16)
        with self.assertRaisesRegex(ValueError, "^terminal-window-sealed$"):
            self.writer.submit(self.producer.complete(b"3" * 16, (late,)))
        self.assertEqual(self.effects(), original)

    def test_sealed_odd_median_and_all_absence_preserve_distinct_populations(self) -> None:
        for values, expected in (((11, 1, 2), MedianPair(2, 2)), ((), None)):
            with self.subTest(values=values):
                producer = TerminalProducer(HISTORY, PRODUCER)
                writer = TerminalBatchFixture(producer)
                self.addCleanup(writer.close)
                attempts = tuple(
                    TerminalAttempt(bytes((n,)) * 16, bytes((n + 10,)) * 16, 1, 20, Outcome.SUCCESS, value)
                    for n, value in enumerate(values, start=1)
                ) + (SECOND,)
                for offset in range(0, len(attempts), 2):
                    writer.submit(producer.complete(bytes((offset,)) * 16, attempts[offset:offset + 2]))
                sealed = writer.seal_window(CLOSE_NS)
                self.assertEqual(sealed.median, expected)
                self.assertEqual(writer._db.execute(
                    "SELECT population_count, valid_count, median_lower_ns, median_upper_ns FROM aggregation_window"
                ).fetchone(), (4, 3, 2, 2) if values else (1, 0, None, None))
                selected = writer.read_rtt_window()
                self.assertEqual(selected.median, expected)
                self.assertEqual((selected.population_count, selected.valid_count),
                                 (len(values) + 1, len(values)))
                self.assertEqual(selected.moments is None, not values)

    def test_reader_selects_one_committed_population_before_and_after_seal(self) -> None:
        with self.assertRaisesRegex(ValueError, "^terminal-window-no-input$"):
            self.writer.read_rtt_window()
        longer = replace(FIRST, observation_id=b"l" * 16, attempt_id=b"L" * 16,
                         started_ns=70, rtt_ns=12)
        first = self.producer.complete(b"1" * 16, (FIRST, longer))
        self.writer.submit(first)
        pending = self.producer.complete(b"2" * 16, (SECOND,))
        before = self.effects()
        statements: list[str] = []
        self.writer._db.set_trace_callback(statements.append)
        try:
            preliminary = self.writer.read_rtt_window()
        finally:
            self.writer._db.set_trace_callback(None)
        self.assertEqual((statements[0], statements[-1]), ("BEGIN", "COMMIT"))
        self.assertTrue(all(statement.lstrip().startswith("SELECT") for statement in statements[1:-1]))
        self.assertEqual(preliminary.state, WindowState.OPEN)
        self.assertEqual(
            (preliminary.history_id, preliminary.producer_id, preliminary.window_epoch_id,
             preliminary.clock_segment_id, preliminary.clock_kind, preliminary.schema_version,
             preliminary.compatibility_revision, preliminary.evaluator_revision,
             preliminary.start_ns, preliminary.end_ns, preliminary.coverage,
             preliminary.through_input_seq, preliminary.input_commit_seq, preliminary.commit_seq,
             preliminary.population_count, preliminary.valid_count, preliminary.median),
            (HISTORY, PRODUCER, b"w" * 16, b"s" * 16, ClockKind.MONOTONIC, (0, 1),
             1, 1, 0, 100, RecordCoverage.COMPLETE, 2, 1, 1, 2, 2, None),
        )
        moments = preliminary.moments
        self.assertIsNotNone(moments)
        self.assertEqual(
            (moments.minimum_ns, moments.maximum_ns, moments.mean_delta_ns, moments.m2_ns2),
            (7, 12, 2.5, 12.5),
        )
        self.assertEqual(self.effects(), before)

        self.writer.submit(pending)
        self.writer.seal_window(CLOSE_NS)
        before = self.effects()
        selected = self.writer.read_rtt_window()
        self.assertEqual(
            (selected.state, selected.start_ns, selected.end_ns, selected.coverage,
             selected.through_input_seq, selected.input_commit_seq, selected.commit_seq,
             selected.population_count, selected.valid_count, selected.median),
            (WindowState.SEALED, 0, 172_800_000_000_000, RecordCoverage.UNKNOWN,
             3, 2, 3, 3, 2, MedianPair(7, 12)),
        )
        self.assertEqual(selected.moments, moments)
        self.assertEqual(self.writer.read_recent(FIRST.observation_id).value.value_ns, 7)
        self.assertEqual(self.effects(), before)

    def test_window_read_refuses_well_shaped_context_and_summary_substitutions(self) -> None:
        longer = replace(FIRST, observation_id=b"l" * 16, attempt_id=b"L" * 16,
                         started_ns=70, rtt_ns=12)
        first = self.producer.complete(b"1" * 16, (FIRST, longer))
        self.writer.submit(first)
        healthy = self.writer.read_rtt_window()
        for change, restore, error in (
            ("UPDATE aggregate_context SET evaluator_revision = 2",
             "UPDATE aggregate_context SET evaluator_revision = 1",
             "terminal-context-meaning"),
            ("UPDATE source_snapshot SET endpoint_id = 'different'",
             "UPDATE source_snapshot SET endpoint_id = 'fixture'",
             "terminal-source-meaning"),
            ("UPDATE metric_summary SET min_ns = 6",
             "UPDATE metric_summary SET min_ns = 7",
             "terminal-preliminary-readback"),
            ("UPDATE quality_bucket SET window_width_ns = 101",
             "UPDATE quality_bucket SET window_width_ns = 100",
             "terminal-preliminary-readback"),
        ):
            with self.subTest(change=change):
                self.writer._db.execute(change)
                before = self.effects()
                with self.assertRaisesRegex(ValueError, f"^{error}$"):
                    self.writer.read_rtt_window()
                self.assertEqual(self.effects(), before)
                self.writer._db.execute(restore)
                self.assertEqual(self.writer.read_rtt_window(), healthy)

        pending = self.producer.complete(b"2" * 16, (SECOND,))
        self.writer.submit(pending)
        self.writer.seal_window(CLOSE_NS)
        healthy = self.writer.read_rtt_window()
        self.writer._db.execute("UPDATE aggregation_window SET median_lower_ns = 8")
        before = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-window-readback$"):
            self.writer.read_rtt_window()
        self.assertEqual(self.effects(), before)
        self.writer._db.execute("UPDATE aggregation_window SET median_lower_ns = 7")
        self.assertEqual(self.writer.read_rtt_window(), healthy)

    def test_window_read_binds_tip_and_excludes_unattributable_retained_rows(self) -> None:
        first, _ = self.two_rounds()
        receipt = self.writer.submit(first)
        healthy = self.writer.read_rtt_window()
        self.writer._db.execute("UPDATE producer_frontier SET last_batch_digest = ?", (b"D" * 32,))
        self.writer._db.execute("UPDATE batch_receipt SET content_digest = ?", (b"D" * 32,))
        with self.assertRaisesRegex(ValueError, "^terminal-receipt-original$"):
            self.writer.read_rtt_window()
        self.writer._db.execute("UPDATE producer_frontier SET last_batch_digest = ?", (receipt.content_digest,))
        self.writer._db.execute("UPDATE batch_receipt SET content_digest = ?", (receipt.content_digest,))
        self.assertEqual(self.writer.read_rtt_window(), healthy)

        extra = b"x" * 16
        self.writer._db.execute(
            """INSERT INTO recent_observation
               SELECT history_id, producer_id, ?, ?, bucket_id, window_epoch_id, window_index, metric_id,
                      metric_context_id, observed_ns, clock_segment_id, clock_kind, value_ns,
                      absence_reason, 2, recorded_commit_seq
               FROM recent_observation WHERE observation_id = ?""",
            (extra, b"y" * 16, FIRST.observation_id),
        )
        before = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-retained-population$"):
            self.writer.read_rtt_window()
        self.assertEqual(self.effects(), before)
        self.writer._db.execute("DELETE FROM recent_observation WHERE observation_id = ?", (extra,))
        self.assertEqual(self.writer.read_rtt_window(), healthy)

    def test_window_read_does_not_publish_after_transaction_completion_error(self) -> None:
        first, _ = self.two_rounds()
        self.writer.submit(first)
        self.assertEqual(self.writer.read_rtt_window().population_count, 1)
        before = self.effects()
        execute = self.writer._execute

        def lose_acknowledgement(sql: str, values: tuple[object, ...] = ()) -> None:
            execute(sql, values)
            if sql == "COMMIT":
                raise sqlite3.OperationalError("controlled read completion failure")

        with patch.object(self.writer, "_execute", side_effect=lose_acknowledgement):
            with self.assertRaisesRegex(CommitUncertain, "^terminal-commit-uncertain$"):
                self.writer.read_rtt_window()
        self.assertEqual(self.effects(), before)
        with self.assertRaisesRegex(ValueError, "^terminal-owner-unavailable$"):
            self.writer.read_rtt_window()

    def test_window_read_refuses_coherent_seal_without_owner_completion(self) -> None:
        first, pending = self.two_rounds()
        self.writer.submit(first)
        preliminary = self.writer.read_rtt_window()
        self.assertEqual((preliminary.state, preliminary.commit_seq), (WindowState.OPEN, 1))
        with self.assertRaisesRegex(ValueError, "^terminal-window-pending-input$"):
            self.writer.seal_window(CLOSE_NS)
        self.writer._db.execute(
            """UPDATE aggregation_window SET state = 3, cutoff_input_seq = 1, sealed_commit_seq = 2,
               median_lower_ns = 7, median_upper_ns = 7, min_ns = 7, max_ns = 7, anchor_ns = 7,
               mean_delta_ns = 0, m2_ns2 = 0"""
        )
        self.writer._db.execute("UPDATE q_meta SET last_commit_seq = 2")
        before = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-owner-frontier$"):
            self.writer.read_rtt_window()
        self.assertEqual(self.effects(), before)
        self.writer._db.execute(
            """UPDATE aggregation_window SET state = 1, cutoff_input_seq = NULL, sealed_commit_seq = NULL,
               median_lower_ns = NULL, median_upper_ns = NULL, min_ns = NULL, max_ns = NULL,
               anchor_ns = NULL, mean_delta_ns = NULL, m2_ns2 = NULL"""
        )
        self.writer._db.execute("UPDATE q_meta SET last_commit_seq = 1")
        self.assertEqual(self.writer.read_rtt_window(), preliminary)
        self.writer.submit(pending)
        self.assertEqual(self.writer.seal_window(CLOSE_NS).commit_seq, 3)
        self.assertEqual(self.writer.read_rtt_window().state, WindowState.SEALED)

    def test_window_read_refuses_coherent_reopening_after_owner_seal(self) -> None:
        writer = self.writer
        writer.submit(self.producer.complete(b"1" * 16, (FIRST,)))
        writer.seal_window(CLOSE_NS)
        sealed = writer.read_rtt_window()
        self.assertEqual((sealed.state, sealed.commit_seq), (WindowState.SEALED, 2))
        writer._db.execute(
            """UPDATE aggregation_window SET state = 1, cutoff_input_seq = NULL, sealed_commit_seq = NULL,
               median_lower_ns = NULL, median_upper_ns = NULL, min_ns = NULL, max_ns = NULL,
               anchor_ns = NULL, mean_delta_ns = NULL, m2_ns2 = NULL"""
        )
        writer._db.execute("UPDATE q_meta SET last_commit_seq = 1")
        with self.assertRaisesRegex(ValueError, "^terminal-owner-frontier$"):
            writer.read_rtt_window()
        self.assertEqual(writer._db.execute("SELECT state FROM aggregation_window").fetchone(), (1,))
        writer._db.execute(
            """UPDATE aggregation_window SET state = 3, cutoff_input_seq = 1, sealed_commit_seq = 2,
               median_lower_ns = 7, median_upper_ns = 7, min_ns = 7, max_ns = 7, anchor_ns = 7,
               mean_delta_ns = 0, m2_ns2 = 0"""
        )
        writer._db.execute("UPDATE q_meta SET last_commit_seq = 2")
        self.assertEqual(writer.read_rtt_window(), sealed)

    def test_changed_final_median_refuses_before_commit_and_allows_clean_retry(self) -> None:
        slower = TerminalAttempt(b"s" * 16, b"S" * 16, 10, 50, Outcome.SUCCESS, 12)
        batch = self.producer.complete(b"1" * 16, (slower, FIRST))
        self.writer.submit(batch)
        before = self.effects()
        execute = self.writer._execute
        reached: list[tuple[object, ...]] = []

        def corrupt_final(sql: str, values: tuple[object, ...] = ()) -> None:
            execute(sql, values)
            if sql.startswith("UPDATE q_meta"):
                reached.extend(self.select("SELECT state, median_lower_ns, median_upper_ns FROM aggregation_window"))
                execute("UPDATE aggregation_window SET median_upper_ns = 7")

        with patch.object(self.writer, "_execute", side_effect=corrupt_final):
            with self.assertRaisesRegex(ValueError, "^terminal-window-readback$"):
                self.writer.seal_window(CLOSE_NS)
        self.assertEqual(reached, [(3, 7, 12)])
        self.assertEqual(self.effects(), before)
        sealed = self.writer.seal_window(CLOSE_NS)
        self.assertEqual(sealed.median, MedianPair(7, 12))

        self.writer._db.execute("UPDATE aggregation_window SET median_upper_ns = 7")
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-window-readback$"):
            self.writer.seal_window(CLOSE_NS)
        with self.assertRaisesRegex(ValueError, "^terminal-window-readback$"):
            self.writer.submit(batch)
        self.assertEqual(self.effects(), changed)

    def test_seal_requires_input_and_makes_owner_unavailable_on_commit_uncertainty(self) -> None:
        empty = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-window-no-input$"):
            self.writer.seal_window(CLOSE_NS)
        self.assertEqual(self.effects(), empty)

        batch = self.producer.complete(b"1" * 16, (FIRST,))
        self.writer.submit(batch)
        execute = self.writer._execute

        def lose_commit_result(sql: str, values: tuple[object, ...] = ()) -> None:
            execute(sql, values)
            if sql == "COMMIT":
                raise sqlite3.OperationalError("deliberate missing seal commit result")

        with patch.object(self.writer, "_execute", side_effect=lose_commit_result):
            with self.assertRaisesRegex(CommitUncertain, "^terminal-commit-uncertain$"):
                self.writer.seal_window(CLOSE_NS)
        self.assertFalse(self.writer._db.in_transaction)
        self.assertEqual(self.select("SELECT state, sealed_commit_seq FROM aggregation_window"), [(3, 2)])
        for action in (lambda: self.writer.seal_window(CLOSE_NS), lambda: self.writer.submit(batch)):
            with self.assertRaisesRegex(ValueError, "^terminal-owner-unavailable$"):
                action()

    def test_foreign_thread_cannot_issue_input_or_change_sealing_owner(self) -> None:
        before = self.effects()
        with ThreadPoolExecutor(max_workers=1) as worker:
            for action in (
                lambda: self.producer.complete(b"1" * 16, (FIRST,)),
                lambda: TerminalBatchFixture(self.producer),
                lambda: self.writer.seal_window(CLOSE_NS),
                self.writer.read_rtt_window,
                self.writer.close,
            ):
                with self.assertRaisesRegex(ValueError, "^terminal-issuer-thread$"):
                    worker.submit(action).result(timeout=2)
            self.assertEqual(self.effects(), before)
            batch = self.producer.complete(b"1" * 16, (FIRST,))
            self.writer.submit(batch)
            execute = self.writer._execute
            reached: list[tuple[object, ...]] = []

            def issue_during_seal(sql: str, values: tuple[object, ...] = ()) -> None:
                execute(sql, values)
                if sql.startswith("UPDATE aggregation_window SET state = 3"):
                    reached.extend(self.select("SELECT state FROM aggregation_window"))
                    with self.assertRaisesRegex(ValueError, "^terminal-issuer-thread$"):
                        worker.submit(self.producer.complete, b"2" * 16, (SECOND,)).result(timeout=2)
                    with self.assertRaisesRegex(ValueError, "^terminal-transaction-active$"):
                        self.writer.read_rtt_window()

            with patch.object(self.writer, "_execute", side_effect=issue_during_seal):
                self.assertEqual(self.writer.seal_window(CLOSE_NS).median, MedianPair(7, 7))
            self.assertEqual(reached, [(3,)])

    def test_changed_preliminary_readback_rolls_back(self) -> None:
        first, _ = self.two_rounds()
        original = self.effects()
        run = self.writer._execute

        def change_summary(sql, values=()):
            run(sql, values)
            if sql.startswith("UPDATE q_meta"):
                run("UPDATE metric_summary SET min_ns = 6")

        with patch.object(self.writer, "_execute", side_effect=change_summary):
            with self.assertRaisesRegex(ValueError, "^terminal-preliminary-readback$"):
                self.writer.submit(first)
        self.assertEqual(self.effects(), original)
        self.assertEqual(self.writer.submit(first).commit_seq, 1)

    def test_replay_checks_current_preliminary_without_rewriting_it(self) -> None:
        first, second = self.two_rounds()
        original = self.writer.submit(first)
        self.writer.submit(second)
        self.writer._db.execute("UPDATE metric_summary SET min_ns = 6")
        changed = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-preliminary-readback$"):
            self.writer.submit(first)
        self.assertEqual(self.effects(), changed)
        self.writer._db.execute("UPDATE metric_summary SET min_ns = 7")
        self.assertEqual(self.writer.submit(first), original)

    def test_point_reader_refuses_observation_beyond_the_committed_frontier(self) -> None:
        first, _ = self.two_rounds()
        self.writer.submit(first)
        self.writer._db.execute("UPDATE recent_observation SET input_seq = 2")
        with self.assertRaisesRegex(ValueError, "^terminal-observation-frontier$"):
            self.writer.read_recent(FIRST.observation_id)
        self.writer._db.execute("UPDATE recent_observation SET input_seq = 1")
        self.assertEqual(self.writer.read_recent(FIRST.observation_id).input_seq, 1)

    def test_point_reader_refuses_a_valid_value_different_from_the_original(self) -> None:
        first, second = self.two_rounds()
        self.writer.submit(first)
        self.writer.submit(second)
        healthy = self.writer.read_recent(FIRST.observation_id)
        self.writer._db.execute(
            "UPDATE recent_observation SET value_ns = 6 WHERE observation_id = ?",
            (FIRST.observation_id,),
        )
        before = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-observation-original$"):
            self.writer.read_recent(FIRST.observation_id)
        self.assertEqual(self.effects(), before)
        self.assertEqual(self.writer.read_recent(SECOND.observation_id).value.absence, Absence.NOT_PRODUCED)
        self.writer._db.execute(
            "UPDATE recent_observation SET value_ns = 7 WHERE observation_id = ?",
            (FIRST.observation_id,),
        )
        self.assertEqual(self.writer.read_recent(FIRST.observation_id), healthy)

    def test_lost_reply_and_receipt_pruning_preserve_frontier(self) -> None:
        first, second = self.two_rounds()
        self.writer.submit(first)
        self.writer.submit(second)  # The consumer loses this acknowledgement.
        state = self.effects()
        recovered = self.writer.submit(second)
        self.assertEqual((recovered.first_input_seq, recovered.commit_seq), (2, 2))
        self.assertEqual(self.effects(), state)
        third = replace(SECOND, attempt_id=b"c" * 16, observation_id=b"u" * 16)
        self.writer.submit(self.producer.complete(b"3" * 16, (third,)))
        new_state = self.effects()
        self.assertEqual(self.select("SELECT commit_seq FROM batch_receipt ORDER BY commit_seq"), [(2,), (3,)])
        with self.assertRaisesRegex(ValueError, "^terminal-reconciliation-unavailable$"):
            self.writer.submit(first)
        self.assertEqual(self.writer.submit(second), recovered)
        self.assertEqual(self.effects(), new_state)

    def test_refuses_conflict_gap_and_resequenced_terminal_original(self) -> None:
        first, second = self.two_rounds()
        self.writer.submit(first)
        original = self.effects()
        with self.assertRaisesRegex(ValueError, "^terminal-conflicting-round$"):
            self.producer.complete(first.round_id, (replace(FIRST, started_ns=77),))
        for invalid, reason in (
            (replace(first, attempts=(replace(FIRST, started_ns=77),)), "terminal-conflicting-batch"),
            (replace(second, first_input_seq=3), "terminal-sequence-gap"),
            (replace(second, attempts=(replace(SECOND, attempt_id=FIRST.attempt_id),)),
             "terminal-duplicate-original"),
            (replace(second, round_id=first.round_id), "terminal-issuer-meaning"),
            (replace(second, round_id=b"x" * 16), "terminal-issuer-meaning"),
            (replace(second, producer_id=b"x" * 16), "terminal-current-producer"),
        ):
            with self.subTest(reason=reason):
                with self.assertRaisesRegex(ValueError, f"^{reason}$"):
                    self.writer.submit(invalid)
                self.assertEqual(self.effects(), original)
        self.assertEqual(self.writer.submit(second).commit_seq, 2)

    def test_commit_refusal_poisoning_and_commit_with_missing_result(self) -> None:
        first, _ = self.two_rounds()
        for completes in (False, True):
            with self.subTest(completes=completes):
                writer = TerminalBatchFixture(self.producer)
                self.addCleanup(writer.close)
                run = writer._execute
                reached: list[bool] = []

                def uncertain(sql, values=()):
                    if sql == "COMMIT":
                        if completes:
                            run(sql, values)
                        reached.append(writer._db.in_transaction)
                        raise sqlite3.OperationalError("deliberate missing commit result")
                    run(sql, values)

                with patch.object(writer, "_execute", side_effect=uncertain):
                    with self.assertRaisesRegex(CommitUncertain, "^terminal-commit-uncertain$"):
                        writer.submit(first)
                self.assertEqual(reached, [not completes])
                self.assertFalse(writer._db.in_transaction)
                self.assertEqual(writer._db.execute("SELECT last_commit_seq FROM q_meta").fetchone(),
                                 (int(completes),))
                self.assertEqual(writer._db.execute("SELECT count(*) FROM recent_observation").fetchone(),
                                 (int(completes),))
                with self.assertRaisesRegex(ValueError, "^terminal-owner-unavailable$"):
                    writer.submit(first)


if __name__ == "__main__":
    unittest.main()
