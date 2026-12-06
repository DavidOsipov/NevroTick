"""Focused host structural controls for the unqualified V1 source candidate."""

import importlib.util
import pathlib
import sqlite3
import sys
import unittest


HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("q_v1_candidate_registry", HERE / "registry.py")
assert SPEC is not None and SPEC.loader is not None
REGISTRY = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = REGISTRY
SPEC.loader.exec_module(REGISTRY)

HISTORY = b"h" * 16
PRODUCER = b"p" * 16
SEGMENT = b"s" * 16
EPOCH = b"e" * 16
DIGEST = b"d" * 32


def candidate_db() -> sqlite3.Connection:
    db = sqlite3.connect(":memory:")
    db.execute("PRAGMA foreign_keys = ON")
    if db.execute("PRAGMA foreign_keys").fetchone() != (1,):
        raise AssertionError("foreign-key enforcement unavailable")
    db.executescript((HERE / "schema.sql").read_text(encoding="utf-8"))
    return db


def seed_meaning(db: sqlite3.Connection) -> None:
    db.execute("INSERT INTO q_meta VALUES (1, ?, 0, 1, 0, NULL, NULL, 1)", (HISTORY,))
    db.execute(
        """INSERT INTO source_snapshot
        (history_id, source_id, definition_namespace, logical_source, endpoint_id,
         definition_digest, protocol, service_host, service_port, label,
         profile_digest, provenance_kind)
        VALUES (?, 1, 'fixture', 'source', 'endpoint', ?, 2, 'example.invalid',
                123, 'source', ?, 2)""",
        (HISTORY, DIGEST, DIGEST),
    )
    db.execute(
        """INSERT INTO aggregate_context
        (history_id, context_id, source_id, scope, compatibility_revision,
         evaluator_revision, network_id, path_kind, address_family, peer_presence,
         policy_digest, protocol_profile_digest, clock_segment_id, clock_kind)
        VALUES (?, 1, 1, 2, 1, 1, ?, 0, 0, 0, ?, ?, ?, 1)""",
        (HISTORY, b"n" * 16, DIGEST, DIGEST, SEGMENT),
    )
    db.execute(
        """INSERT INTO quality_bucket
        (history_id, bucket_id, producer_id, coverage_context_id, window_index,
         window_width_ns, cohort_start_ns, cohort_end_ns, first_input_seq,
         last_input_seq, clock_segment_id, clock_kind, state, coverage_state,
         created_commit_seq, last_commit_seq, calendar_state)
        VALUES (?, 1, ?, 1, 0, 100, 0, 100, 1, 1, ?, 1, 1, 1, 1, 1, 0)""",
        (HISTORY, PRODUCER, SEGMENT),
    )


class CandidateSchemaTests(unittest.TestCase):
    def test_all_candidate_families_are_strict_and_registry_columns_exist(self) -> None:
        with candidate_db() as db:
            expected = {
                "q_meta", "producer_frontier", "batch_receipt", "source_snapshot",
                "aggregate_context", "quality_bucket", "bucket_coverage",
                "metric_summary", "stage_outcome_count", "metric_absence_count",
                "diagnostic_event", "coverage_gap", "recent_observation",
                "aggregation_window",
            }
            tables = {
                row[1]: row[5]
                for row in db.execute("PRAGMA table_list")
                if row[2] == "table" and not row[1].startswith("sqlite_")
            }
            self.assertEqual(tables, {name: 1 for name in expected})
            for (table, column), _descriptor in REGISTRY.CODE_FIELDS.items():
                columns = {row[1] for row in db.execute(f"PRAGMA table_xinfo({table})")}
                self.assertIn(column, columns, (table, column))

    def test_recent_exact_value_and_absence_shape_have_valid_neighbor(self) -> None:
        with candidate_db() as db:
            seed_meaning(db)
            db.execute(
                """INSERT INTO aggregation_window
                (history_id, window_epoch_id, window_index, metric_id,
                 metric_context_id, start_ns, end_ns, clock_segment_id,
                 clock_kind, state, coverage_state, population_count, valid_count)
                VALUES (?, ?, 0, 1, 1, 0, ?, ?, 1, 1, 1, 0, 0)""",
                (HISTORY, EPOCH, REGISTRY.FINAL_WINDOW_NS, SEGMENT),
            )
            high = (1 << 53) + 1
            db.execute(
                """INSERT INTO recent_observation
                (history_id, producer_id, observation_id, attempt_id, bucket_id,
                 window_epoch_id, window_index, metric_id, metric_context_id,
                 observed_ns, clock_segment_id, clock_kind, value_ns,
                 input_seq, recorded_commit_seq)
                VALUES (?, ?, ?, ?, 1, ?, 0, 1, 1, 10, ?, 1, ?, 1, 1)""",
                (HISTORY, PRODUCER, b"o" * 16, b"a" * 16, EPOCH, SEGMENT, high),
            )
            self.assertEqual(
                db.execute("SELECT value_ns FROM recent_observation").fetchone(),
                (high,),
            )
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute(
                    """INSERT INTO recent_observation
                    (history_id, producer_id, observation_id, attempt_id, bucket_id,
                     window_epoch_id, window_index, metric_id, metric_context_id,
                     observed_ns, clock_segment_id, clock_kind, value_ns,
                     absence_reason, input_seq, recorded_commit_seq)
                    VALUES (?, ?, ?, ?, 1, ?, 0, 1, 1, 11, ?, 1, 0, 1, 2, 2)""",
                    (HISTORY, PRODUCER, b"q" * 16, b"a" * 16, EPOCH, SEGMENT),
                )
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute(
                    """INSERT INTO recent_observation
                    (history_id, producer_id, observation_id, attempt_id, bucket_id,
                     window_epoch_id, window_index, metric_id, metric_context_id,
                     observed_ns, clock_segment_id, clock_kind, absence_reason,
                     input_seq, recorded_commit_seq)
                    VALUES (?, ?, ?, ?, 1, ?, 0, 1, 1, 11, ?, 1, 99, 2, 2)""",
                    (HISTORY, PRODUCER, b"q" * 16, b"a" * 16, EPOCH, SEGMENT),
                )
            self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (1,))

    def test_final_median_keeps_two_exact_endpoints_and_rejects_reversal(self) -> None:
        with candidate_db() as db:
            seed_meaning(db)
            start = REGISTRY.FINAL_WINDOW_NS
            end = start + REGISTRY.FINAL_WINDOW_NS
            high = (1 << 63) - 1
            insert = """INSERT INTO aggregation_window
                (history_id, window_epoch_id, window_index, metric_id,
                 metric_context_id, start_ns, end_ns, clock_segment_id,
                 clock_kind, state, cutoff_input_seq, sealed_commit_seq,
                 coverage_state, population_count, valid_count, median_lower_ns,
                 median_upper_ns, min_ns, max_ns, anchor_ns, mean_delta_ns, m2_ns2)
                VALUES (?, ?, 1, 1, 1, ?, ?, ?, 1, 3, 2, 2,
                        1, 2, 2, ?, ?, ?, ?, ?, 0.5, 0.5)"""
            db.execute(insert, (HISTORY, EPOCH, start, end, SEGMENT,
                                high - 1, high, high - 1, high, high - 1))
            self.assertEqual(
                db.execute("SELECT median_lower_ns, median_upper_ns FROM aggregation_window").fetchone(),
                (high - 1, high),
            )
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute(insert, (HISTORY, b"x" * 16, start, end, SEGMENT,
                                    high, high - 1, high - 1, high, high - 1))
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute(insert, (HISTORY, b"x" * 16, start, end, SEGMENT,
                                    None, high, high - 1, high, high - 1))
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute(insert, (HISTORY, b"x" * 16, start, end, SEGMENT,
                                    high - 1, None, high - 1, high, high - 1))
            absent = """INSERT INTO aggregation_window
                (history_id, window_epoch_id, window_index, metric_id,
                 metric_context_id, start_ns, end_ns, clock_segment_id,
                 clock_kind, state, cutoff_input_seq, sealed_commit_seq,
                 coverage_state, population_count, valid_count)
                VALUES (?, ?, 1, 1, 1, ?, ?, ?, 1, 3, 2, 2, 2, 3, ?)"""
            db.execute(absent, (HISTORY, b"z" * 16, start, end, SEGMENT, 0))
            self.assertEqual(
                db.execute("SELECT population_count, valid_count, median_lower_ns "
                           "FROM aggregation_window WHERE window_epoch_id = ?", (b"z" * 16,)).fetchone(),
                (3, 0, None),
            )
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute(absent, (HISTORY, b"y" * 16, start, end, SEGMENT, 4))

    def test_event_optional_fields_same_commit_and_orphan_refusal(self) -> None:
        with candidate_db() as db:
            seed_meaning(db)
            planned = {
                "basis_first_seq", "basis_last_seq", "rule_digest", "reference_id",
                "effect_id", "old_state", "new_state", "known_basis_count",
            }
            columns = {row[1] for row in db.execute("PRAGMA table_xinfo(diagnostic_event)")}
            self.assertTrue(planned <= columns)
            self.assertEqual(REGISTRY.EVENT_RESERVED_NULL_FIELDS, {"old_state", "new_state"})
            insert = """INSERT INTO diagnostic_event
                (history_id, producer_id, event_seq, context_id, event_kind,
                 reason, event_ns, clock_segment_id, clock_kind,
                 recorded_commit_seq, evaluated_commit_seq, basis_first_seq,
                 basis_last_seq, rule_digest, reference_id, effect_id,
                 old_state, new_state, known_basis_count, reconstruction_state)
                VALUES (?, ?, ?, ?, 2, 1, 10, ?, 1, 1, 1, ?, ?, ?, ?, ?, ?, ?, ?, 1)"""
            common = (1, 2, DIGEST, b"r" * 16, b"e" * 16, None, None, 2)
            db.execute(insert, (HISTORY, PRODUCER, 1, 1, SEGMENT, *common))
            self.assertEqual(
                db.execute("SELECT recorded_commit_seq, evaluated_commit_seq, basis_first_seq, "
                           "basis_last_seq FROM diagnostic_event").fetchone(),
                (1, 1, 1, 2),
            )
            invalid = [
                (2, 1, (1, 2, DIGEST, b"r" * 16, b"e" * 16, 1, None, 2)),
                (2, 1, (1, 2, DIGEST, b"r" * 16, b"e" * 16, None, 1, 2)),
                (2, 1, (1, None, DIGEST, b"r" * 16, b"e" * 16, None, None, 2)),
                (2, 1, (1, 2, b"bad", b"r" * 16, b"e" * 16, None, None, 2)),
                (2, 1, (1, 2, DIGEST, b"bad", b"e" * 16, None, None, 2)),
                (2, 1, (1, 2, DIGEST, b"r" * 16, b"bad", None, None, 2)),
                (2, 99, common),
            ]
            for event_seq, context_id, optional in invalid:
                with self.subTest(context_id=context_id, optional=optional):
                    with self.assertRaises(sqlite3.IntegrityError):
                        db.execute(insert, (HISTORY, PRODUCER, event_seq,
                                            context_id, SEGMENT, *optional))
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute("UPDATE diagnostic_event SET evaluated_commit_seq = 2")
            self.assertEqual(db.execute("SELECT count(*) FROM diagnostic_event").fetchone(), (1,))

    def test_calendar_known_peer_and_recent_window_fk_have_valid_neighbors(self) -> None:
        with candidate_db() as db:
            seed_meaning(db)
            qualified = """UPDATE quality_bucket SET calendar_state = 1,
                calendar_profile_digest = ?, first_utc_lower_s = 10,
                first_utc_lower_ns = 0, first_utc_upper_s = 10,
                first_utc_upper_ns = 1, last_utc_lower_s = 20,
                last_utc_lower_ns = 0, last_utc_upper_s = 20,
                last_utc_upper_ns = 1 WHERE history_id = ? AND bucket_id = 1"""
            db.execute(qualified, (DIGEST, HISTORY))
            for update in [
                "first_utc_upper_ns = NULL",
                "last_utc_lower_ns = NULL",
                "first_utc_lower_s = 11",
                "last_utc_lower_s = 21",
            ]:
                with self.subTest(update=update), self.assertRaises(sqlite3.IntegrityError):
                    db.execute(f"UPDATE quality_bucket SET {update} WHERE bucket_id = 1")
            self.assertEqual(
                db.execute("SELECT calendar_state, first_utc_upper_ns FROM quality_bucket").fetchone(),
                (1, 1),
            )
            peer = """INSERT INTO aggregate_context
                (history_id, context_id, source_id, scope, compatibility_revision,
                 evaluator_revision, network_id, path_kind, address_family,
                 remote_address, remote_port, peer_presence, policy_digest,
                 protocol_profile_digest)
                VALUES (?, 2, 1, 2, 1, 1, ?, 1, 4, ?, ?, 1, ?, ?)"""
            peer_values = (HISTORY, b"n" * 16, b"\x7f\x00\x00\x01", DIGEST, DIGEST)
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute(peer, (*peer_values[:3], None, *peer_values[3:]))
            db.execute(peer, (*peer_values[:3], 123, *peer_values[3:]))
            self.assertEqual(db.execute("SELECT remote_port FROM aggregate_context WHERE context_id = 2").fetchone(), (123,))
            recent = """INSERT INTO recent_observation
                (history_id, producer_id, observation_id, attempt_id, bucket_id,
                 window_epoch_id, window_index, metric_id, metric_context_id,
                 observed_ns, clock_segment_id, clock_kind, value_ns,
                 input_seq, recorded_commit_seq)
                VALUES (?, ?, ?, ?, ?, ?, 0, 1, 1, 10, ?, 1, 0, 1, 1)"""
            values = (HISTORY, PRODUCER, b"o" * 16, b"a" * 16, 1, EPOCH, SEGMENT)
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute(recent, values)  # Well-shaped child, missing window.
            db.execute(
                """INSERT INTO aggregation_window
                (history_id, window_epoch_id, window_index, metric_id,
                 metric_context_id, start_ns, end_ns, clock_segment_id,
                 clock_kind, state, coverage_state, population_count, valid_count)
                VALUES (?, ?, 0, 1, 1, 0, ?, ?, 1, 1, 1, 0, 0)""",
                (HISTORY, EPOCH, REGISTRY.FINAL_WINDOW_NS, SEGMENT),
            )
            with self.assertRaisesRegex(sqlite3.IntegrityError, "FOREIGN KEY"):
                db.execute(recent, (HISTORY, PRODUCER, b"q" * 16, b"a" * 16,
                                    999, EPOCH, SEGMENT))
            db.execute(recent, values)
            self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (1,))

    def test_typed_codes_values_and_accounting_inventory_are_fail_closed(self) -> None:
        self.assertEqual(REGISTRY.Coverage.UNAVAILABLE.value, 3)
        self.assertEqual(REGISTRY.checked_code("q_meta", "coverage_state", 3), REGISTRY.Coverage.UNAVAILABLE)
        with candidate_db() as db:
            db.execute("INSERT INTO q_meta VALUES (1, ?, 0, 1, 0, NULL, NULL, 3)", (HISTORY,))
            self.assertEqual(db.execute("SELECT coverage_state FROM q_meta").fetchone(), (3,))
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute("UPDATE q_meta SET coverage_state = 4")
        self.assertEqual(REGISTRY.checked_code("recent_observation", "metric_id", 1), REGISTRY.Metric.RTT_NS)
        self.assertIsNone(REGISTRY.checked_code("recent_observation", "absence_reason", None))
        for field, value in [
            (("recent_observation", "metric_id"), True),
            (("recent_observation", "metric_id"), 99),
            (("recent_observation", "metric_id"), REGISTRY.Outcome.SUCCESS),
            (("recent_observation", "absence_reason"), 99),
            (("missing", "metric_id"), 1),
        ]:
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                REGISTRY.checked_code(*field, value)
        self.assertEqual(
            REGISTRY.RecentValue(REGISTRY.Metric.RTT_NS, (1 << 53) + 1, None).value_ns,
            (1 << 53) + 1,
        )
        for value in [True, 1.0, -1, 1 << 63]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                REGISTRY.RecentValue(REGISTRY.Metric.RTT_NS, value, None)
        with self.assertRaises(ValueError):
            REGISTRY.RecentValue(REGISTRY.Metric.RTT_NS, 0, REGISTRY.Absence.NOT_PRODUCED)
        self.assertEqual(REGISTRY.MedianPair(-1, 0).upper_ns, 0)
        with self.assertRaises(ValueError):
            REGISTRY.MedianPair(1, 0)
        self.assertEqual(
            REGISTRY.POPULATION_ROLE["aggregation_window"], "disjoint_final"
        )
        self.assertIn("retired_or_reader_held", REGISTRY.Q_FAMILY_CLASSES)
        self.assertIn("numeric_B_Q_and_component_allowances", REGISTRY.UNSELECTED_PROFILES)


if __name__ == "__main__":
    unittest.main()
