"""Independent one-row Q-S01/Q-P03 in-memory admission controls."""

from dataclasses import replace
from pathlib import Path
import sqlite3
import sys
import unittest


HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import recent_row as ROW  # noqa: E402 - fixed sibling source under -I
import registry as REG  # noqa: E402 - fixed sibling source under -I
from test_schema import candidate_db, seed_meaning  # noqa: E402 - shared SQL seed only


HISTORY = b"h" * 16
PRODUCER = b"p" * 16
OBSERVATION = b"o" * 16
ATTEMPT = b"a" * 16
EPOCH = b"e" * 16
SEGMENT = b"s" * 16


def admitted_db() -> sqlite3.Connection:
    db = candidate_db()
    seed_meaning(db)
    # The structural seed shares context 1. Give the cohort its own coverage
    # context and keep context 1 for the metric windows.
    db.execute(
        """INSERT INTO aggregate_context (
            history_id, context_id, source_id, scope, compatibility_revision,
            evaluator_revision, network_id, path_kind, address_family,
            peer_presence, policy_digest, protocol_profile_digest,
            clock_segment_id, clock_kind
        ) SELECT history_id, 2, source_id, 1, compatibility_revision,
                 evaluator_revision, network_id, path_kind, address_family,
                 peer_presence, policy_digest, protocol_profile_digest,
                 clock_segment_id, clock_kind
          FROM aggregate_context WHERE history_id = ? AND context_id = 1""",
        (HISTORY,),
    )
    db.execute(
        "UPDATE quality_bucket SET coverage_context_id = 2 WHERE history_id = ?",
        (HISTORY,),
    )
    db.execute("UPDATE q_meta SET last_commit_seq = 1 WHERE singleton = 1")
    for metric_id in (1, 2, 4):
        db.execute(
            """INSERT INTO aggregation_window (
                history_id, window_epoch_id, window_index, metric_id,
                metric_context_id, start_ns, end_ns, clock_segment_id,
                clock_kind, state, coverage_state, population_count, valid_count
            ) VALUES (?, ?, 0, ?, 1, 0, ?, ?, 1, 1, 1, 0, 0)""",
            (HISTORY, EPOCH, metric_id, REG.FINAL_WINDOW_NS, SEGMENT),
        )
    db.commit()
    return db


def observation(value: REG.RecentValue) -> ROW.RecentObservation:
    return ROW.RecentObservation(
        history_id=HISTORY,
        producer_id=PRODUCER,
        observation_id=OBSERVATION,
        attempt_id=ATTEMPT,
        bucket_id=1,
        window_epoch_id=EPOCH,
        window_index=0,
        metric_context_id=1,
        observed_ns=10,
        clock_segment_id=SEGMENT,
        clock_kind=REG.ClockKind.MONOTONIC,
        value=value,
        input_seq=1,
        recorded_commit_seq=1,
    )


def insert_direct(
    db: sqlite3.Connection, *, bucket_id: int = 1, clock_kind: int = 1,
    metric_id: int = 1, value_ns: int = 7,
) -> None:
    """Bypass the adapter using an independently specified SQL row."""
    db.execute(
        """INSERT INTO recent_observation (
            history_id, producer_id, observation_id, attempt_id, bucket_id,
            window_epoch_id, window_index, metric_id, metric_context_id,
            observed_ns, clock_segment_id, clock_kind, value_ns,
            input_seq, recorded_commit_seq
        ) VALUES (?, ?, ?, ?, ?, ?, 0, ?, 1, 10, ?, ?, ?, 1, 1)""",
        (HISTORY, PRODUCER, OBSERVATION, ATTEMPT, bucket_id,
         EPOCH, metric_id, SEGMENT, clock_kind, value_ns),
    )


class RecentRowControls(unittest.TestCase):
    def fresh_db(self) -> sqlite3.Connection:
        db = admitted_db()
        self.addCleanup(db.close)
        return db

    def test_exact_large_value_is_checked_written_and_read_back(self) -> None:
        db = self.fresh_db()
        owner = ROW.RecentRowFixture(db, HISTORY)
        exact = (1 << 53) + 1
        expected = observation(REG.RecentValue(REG.Metric.RTT_NS, exact, None))

        self.assertEqual(owner.write_and_read_one(expected), expected)
        self.assertFalse(db.in_transaction)
        self.assertEqual(
            db.execute("SELECT typeof(value_ns), value_ns, absence_reason "
                       "FROM recent_observation").fetchone(),
            ("integer", exact, None),
        )
        self.assertEqual(owner.read_one(PRODUCER, OBSERVATION, REG.Metric.RTT_NS), expected)

    def test_explicit_absence_preserves_null_and_reason(self) -> None:
        db = self.fresh_db()
        owner = ROW.RecentRowFixture(db, HISTORY)
        expected = observation(REG.RecentValue(
            REG.Metric.RTT_NS, None, REG.Absence.NOT_PRODUCED
        ))

        self.assertEqual(owner.write_and_read_one(expected), expected)
        self.assertEqual(
            db.execute("SELECT value_ns, absence_reason FROM recent_observation").fetchone(),
            (None, int(REG.Absence.NOT_PRODUCED)),
        )
        self.assertEqual(owner.read_one(PRODUCER, OBSERVATION, REG.Metric.RTT_NS), expected)

    def test_signed_windows_offset_is_exact(self) -> None:
        db = self.fresh_db()
        owner = ROW.RecentRowFixture(db, HISTORY)
        expected = observation(REG.RecentValue(REG.Metric.WINDOWS_OFFSET_NS, -7, None))

        self.assertEqual(owner.write_and_read_one(expected), expected)
        self.assertEqual(
            db.execute("SELECT metric_id, value_ns FROM recent_observation").fetchone(),
            (4, -7),
        )
        self.assertEqual(
            owner.read_one(PRODUCER, OBSERVATION, REG.Metric.WINDOWS_OFFSET_NS),
            expected,
        )

    def test_signed_raw_ntp_delay_preserves_value_through_write_and_read(self) -> None:
        raw_delay_ns: int
        for raw_delay_ns in (-1, 0, 7):
            with self.subTest(raw_delay_ns=raw_delay_ns):
                db: sqlite3.Connection = self.fresh_db()
                owner: ROW.RecentRowFixture = ROW.RecentRowFixture(db, HISTORY)
                value: REG.RecentValue = REG.RecentValue(
                    REG.Metric.NTP_DELAY_NS, raw_delay_ns, None,
                )
                expected: ROW.RecentObservation = observation(value)

                self.assertEqual(owner.write_and_read_one(expected), expected)
                self.assertEqual(
                    db.execute("SELECT metric_id, typeof(value_ns), value_ns "
                               "FROM recent_observation").fetchone(),
                    (int(REG.Metric.NTP_DELAY_NS), "integer", raw_delay_ns),
                )
                self.assertEqual(
                    owner.read_one(PRODUCER, OBSERVATION, REG.Metric.NTP_DELAY_NS),
                    expected,
                )

        stored_db: sqlite3.Connection = self.fresh_db()
        insert_direct(stored_db, metric_id=int(REG.Metric.NTP_DELAY_NS), value_ns=-1)
        stored_db.commit()
        self.assertEqual(
            ROW.RecentRowFixture(stored_db, HISTORY).read_one(
                PRODUCER, OBSERVATION, REG.Metric.NTP_DELAY_NS,
            ),
            observation(REG.RecentValue(REG.Metric.NTP_DELAY_NS, -1, None)),
        )

    def test_bad_types_codes_and_identity_refuse_before_sql(self) -> None:
        db = self.fresh_db()
        owner = ROW.RecentRowFixture(db, HISTORY)
        healthy = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))

        for invalid in (
            lambda: REG.RecentValue(REG.Metric.RTT_NS, True, None),
            lambda: REG.RecentValue(REG.Metric.RTT_NS, 1.25, None),
            lambda: REG.RecentValue(REG.ClockKind.MONOTONIC, 7, None),
            lambda: replace(healthy, bucket_id=True),
            lambda: replace(healthy, observed_ns=1.5),
            lambda: replace(healthy, clock_kind=REG.Metric.RTT_NS),
            lambda: replace(healthy, producer_id=b"short"),
        ):
            with self.subTest(invalid=invalid):
                with self.assertRaises(ValueError):
                    invalid()
        altered_row = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
        object.__setattr__(altered_row, "bucket_id", True)
        with self.assertRaisesRegex(ValueError, "exact bounded integer"):
            owner.write_and_read_one(altered_row)
        altered_value = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
        object.__setattr__(altered_value.value, "value_ns", True)
        with self.assertRaisesRegex(ValueError, "signed i64"):
            owner.write_and_read_one(altered_value)
        for field, invalid in (
            ("metric", REG.ClockKind.MONOTONIC),
            ("value_ns", 1.25),
            ("value_ns", 1 << 63),
        ):
            with self.subTest(field=field, invalid=invalid):
                altered = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
                object.__setattr__(altered.value, field, invalid)
                with self.assertRaises(ValueError):
                    owner.write_and_read_one(altered)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))
        self.assertEqual(owner.write_and_read_one(healthy), healthy)

    def test_wrong_generation_and_disabled_foreign_keys_refuse(self) -> None:
        db = self.fresh_db()
        healthy = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
        foreign_owner = ROW.RecentRowFixture(db, b"x" * 16)
        with self.assertRaisesRegex(ValueError, "generation-or-version"):
            foreign_owner.read_one(PRODUCER, OBSERVATION, REG.Metric.RTT_NS)

        owner = ROW.RecentRowFixture(db, HISTORY)
        with self.assertRaisesRegex(ValueError, "generation-or-type"):
            owner.write_and_read_one(replace(healthy, history_id=b"x" * 16))
        with self.assertRaisesRegex(ValueError, "commit-unavailable"):
            owner.write_and_read_one(replace(healthy, recorded_commit_seq=2))
        db.execute("ATTACH DATABASE ':memory:' AS extra")
        with self.assertRaisesRegex(ValueError, "memory-only"):
            owner.write_and_read_one(healthy)
        db.execute("DETACH DATABASE extra")
        db.execute("PRAGMA foreign_keys = OFF")
        with self.assertRaisesRegex(ValueError, "foreign-keys-unavailable"):
            owner.write_and_read_one(healthy)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))
        db.execute("PRAGMA foreign_keys = ON")
        self.assertEqual(owner.write_and_read_one(healthy), healthy)

    def test_stored_negative_rtt_is_refused_at_read_consumer(self) -> None:
        db = self.fresh_db()
        insert_direct(db, value_ns=-1)
        db.commit()
        self.assertEqual(db.execute("SELECT value_ns FROM recent_observation").fetchone(), (-1,))

        owner = ROW.RecentRowFixture(db, HISTORY)
        with self.assertRaisesRegex(ValueError, "negative value"):
            owner.read_one(PRODUCER, OBSERVATION, REG.Metric.RTT_NS)
        self.assertFalse(db.in_transaction)

    def test_parent_identity_is_checked_at_write_and_stored_read(self) -> None:
        changes = (
            ("UPDATE quality_bucket SET producer_id = ?", (b"x" * 16,), "bucket"),
            ("UPDATE quality_bucket SET clock_segment_id = ?", (b"x" * 16,), "bucket"),
            ("UPDATE quality_bucket SET clock_kind = 2", (), "bucket"),
            ("UPDATE aggregation_window SET clock_segment_id = ? WHERE metric_id = 1",
             (b"x" * 16,), "window"),
            ("UPDATE aggregation_window SET clock_kind = 2 WHERE metric_id = 1",
             (), "window"),
        )
        for statement, parameters, expected_cause in changes:
            with self.subTest(statement=statement):
                db = self.fresh_db()
                owner = ROW.RecentRowFixture(db, HISTORY)
                healthy = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
                self.assertEqual(owner.write_and_read_one(healthy), healthy)
                db.execute(statement, parameters)
                db.commit()
                with self.assertRaisesRegex(ValueError, expected_cause + "-binding"):
                    owner.read_one(PRODUCER, OBSERVATION, REG.Metric.RTT_NS)
                next_row = replace(healthy, observation_id=b"q" * 16, input_seq=2)
                with self.assertRaisesRegex(ValueError, expected_cause + "-binding"):
                    owner.write_and_read_one(next_row)
                self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (1,))

    def test_orphan_inserted_with_foreign_keys_off_refuses_after_reenable(self) -> None:
        db = self.fresh_db()
        db.execute("PRAGMA foreign_keys = OFF")
        insert_direct(db, bucket_id=99)
        db.commit()
        db.execute("PRAGMA foreign_keys = ON")
        owner = ROW.RecentRowFixture(db, HISTORY)
        with self.assertRaisesRegex(ValueError, "bucket-binding"):
            owner.read_one(PRODUCER, OBSERVATION, REG.Metric.RTT_NS)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (1,))

    def test_stored_unknown_enum_bypass_refuses_at_read(self) -> None:
        db = self.fresh_db()
        db.execute("PRAGMA ignore_check_constraints = ON")
        insert_direct(db, clock_kind=99)
        db.commit()
        db.execute("PRAGMA ignore_check_constraints = OFF")
        owner = ROW.RecentRowFixture(db, HISTORY)
        with self.assertRaisesRegex(ValueError, "unknown candidate code"):
            owner.read_one(PRODUCER, OBSERVATION, REG.Metric.RTT_NS)
        self.assertFalse(db.in_transaction)

    def test_changed_stored_meaning_rolls_back_without_publication(self) -> None:
        db = self.fresh_db()
        expected = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
        owner = ROW.RecentRowFixture(db, HISTORY)
        db.execute(
            """CREATE TRIGGER corrupt_recent AFTER INSERT ON recent_observation
            BEGIN
                UPDATE recent_observation SET value_ns = 8
                WHERE history_id = NEW.history_id
                  AND producer_id = NEW.producer_id
                  AND observation_id = NEW.observation_id
                  AND metric_id = NEW.metric_id;
            END"""
        )
        with self.assertRaisesRegex(ValueError, "readback-mismatch"):
            owner.write_and_read_one(expected)
        self.assertFalse(db.in_transaction)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))

        db.execute("DROP TRIGGER corrupt_recent")
        self.assertEqual(owner.write_and_read_one(expected), expected)

    def test_meta_change_in_insert_transaction_rolls_back(self) -> None:
        db = self.fresh_db()
        expected = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
        owner = ROW.RecentRowFixture(db, HISTORY)
        db.execute(
            """CREATE TRIGGER change_meta AFTER INSERT ON recent_observation
            BEGIN
                UPDATE q_meta SET last_commit_seq = 2 WHERE singleton = 1;
            END"""
        )
        with self.assertRaisesRegex(ValueError, "fixture-meta-changed"):
            owner.write_and_read_one(expected)
        self.assertFalse(db.in_transaction)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))
        self.assertEqual(db.execute("SELECT last_commit_seq FROM q_meta").fetchone(), (1,))
        db.execute("DROP TRIGGER change_meta")
        self.assertEqual(owner.write_and_read_one(expected), expected)

    def test_deferred_commit_failure_rolls_back_and_poisons_owner(self) -> None:
        db = self.fresh_db()
        expected = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
        owner = ROW.RecentRowFixture(db, HISTORY)
        db.execute(
            """CREATE TRIGGER deferred_orphan AFTER INSERT ON recent_observation
            BEGIN
                INSERT INTO batch_receipt (
                    history_id, producer_id, batch_id, first_input_seq,
                    last_input_seq, content_digest, commit_seq
                ) VALUES (
                    X'78787878787878787878787878787878', NEW.producer_id,
                    X'62626262626262626262626262626262', 1, 1, zeroblob(32), 2
                );
            END"""
        )
        db.commit()
        db.execute("PRAGMA defer_foreign_keys = ON")
        with self.assertRaises(sqlite3.IntegrityError):
            owner.write_and_read_one(expected)
        self.assertFalse(db.in_transaction)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))
        self.assertEqual(db.execute("SELECT count(*) FROM batch_receipt").fetchone(), (0,))
        with self.assertRaisesRegex(ValueError, "fixture-unusable"):
            owner.read_one(PRODUCER, OBSERVATION, REG.Metric.RTT_NS)

        db.execute("DROP TRIGGER deferred_orphan")
        fresh_owner = ROW.RecentRowFixture(db, HISTORY)
        self.assertEqual(fresh_owner.write_and_read_one(expected), expected)

    def test_active_transaction_refuses_without_joining_it(self) -> None:
        db = self.fresh_db()
        owner = ROW.RecentRowFixture(db, HISTORY)
        expected = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
        db.execute("BEGIN")
        with self.assertRaisesRegex(ValueError, "transaction-active"):
            owner.write_and_read_one(expected)
        self.assertTrue(db.in_transaction)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))
        db.rollback()
        self.assertEqual(owner.write_and_read_one(expected), expected)

    def test_shared_row_helper_leaves_settlement_to_batch_owner(self) -> None:
        db = self.fresh_db()
        expected = observation(REG.RecentValue(REG.Metric.RTT_NS, 7, None))
        with self.assertRaisesRegex(ValueError, "observation-transaction-required"):
            ROW.write_recent_in_transaction(db, expected, HISTORY, 1)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))

        db.execute("BEGIN")
        self.assertEqual(ROW.write_recent_in_transaction(db, expected, HISTORY, 1), expected)
        self.assertTrue(db.in_transaction)
        self.assertEqual(db.execute("SELECT value_ns FROM recent_observation").fetchone(), (7,))
        db.rollback()
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))


if __name__ == "__main__":
    unittest.main()
