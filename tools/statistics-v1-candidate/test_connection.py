"""Focused Q-P03 connection and schema controls on host SQLite."""

from contextlib import closing
from io import BytesIO
from pathlib import Path
import sqlite3
import sys
import unittest
from unittest.mock import patch


HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import connection as Q  # noqa: E402 - fixed sibling source under -I
import recent_row as ROW  # noqa: E402 - fixed sibling source under -I
import registry as REG  # noqa: E402 - fixed sibling source under -I
import test_recent_row as FIXTURE  # noqa: E402 - independent SQL seeds only


class CandidateConnectionControls(unittest.TestCase):
    def candidate(self) -> sqlite3.Connection:
        db = Q._open_candidate()
        self.addCleanup(db.close)
        return db

    def weakened_ddl(self) -> bytes:
        ddl = (HERE / "schema.sql").read_bytes()
        weakened = ddl.replace(b"CHECK (last_commit_seq >= 0)", b"", 1)
        self.assertNotEqual(weakened, ddl)
        return weakened

    def test_strict_connection_supports_typed_meaning_and_enforces_foreign_keys(self) -> None:
        db = self.candidate()
        # Reuse only the independently supplied seed SQL, including distinct
        # coverage and metric contexts. The connection is the strict factory's.
        with patch.object(FIXTURE, "candidate_db", return_value=db):
            self.assertIs(FIXTURE.admitted_db(), db)
        self.assertEqual(
            db.execute("SELECT scope FROM aggregate_context ORDER BY context_id").fetchall(),
            [(2,), (1,)],
        )
        with self.assertRaises(sqlite3.IntegrityError) as error:
            FIXTURE.insert_direct(db, bucket_id=99)
        self.assertEqual(error.exception.sqlite_errorcode, sqlite3.SQLITE_CONSTRAINT_FOREIGNKEY)
        self.assertEqual(db.execute("SELECT count(*) FROM recent_observation").fetchone(), (0,))

        owner = ROW.RecentRowFixture(db, FIXTURE.HISTORY)
        for metric, value in ((REG.Metric.RTT_NS, (1 << 53) + 1),
                              (REG.Metric.WINDOWS_OFFSET_NS, -7)):
            with self.subTest(metric=metric):
                expected = FIXTURE.observation(REG.RecentValue(metric, value, None))
                self.assertEqual(owner.write_and_read_one(expected), expected)
                self.assertEqual(owner.read_one(FIXTURE.PRODUCER, FIXTURE.OBSERVATION, metric), expected)
        self.assertEqual(db.execute(
            "SELECT metric_id, typeof(value_ns), value_ns FROM recent_observation ORDER BY metric_id"
        ).fetchall(), [(1, "integer", 9007199254740993), (4, "integer", -7)])
        self.assertFalse(db.in_transaction)

    def test_marker_does_not_admit_weakened_definition(self) -> None:
        expected = Q._catalog(self.candidate())
        with closing(sqlite3.connect(":memory:", autocommit=True)) as db:
            Q._initialize(db, self.weakened_ddl().decode("utf-8"))
            db.execute("INSERT INTO q_meta VALUES (1, ?, 0, 1, -1, NULL, NULL, 1)",
                       (FIXTURE.HISTORY,)).close()
            self.assertEqual(db.execute("SELECT schema_major, schema_minor FROM q_meta").fetchone(),
                             (0, 1))
            with self.assertRaisesRegex(ValueError, "candidate-schema-mismatch"):
                Q._verify_catalog(db, expected)
        Q._verify_catalog(self.candidate(), expected)

    def test_replaced_ddl_source_is_refused_before_connecting(self) -> None:
        weakened = self.weakened_ddl()
        with (
            patch.object(Q, "_DDL") as location,
            patch.object(
                sqlite3, "connect", side_effect=AssertionError("unverified DDL reached SQLite"),
            ) as connect,
        ):
            location.open.return_value.__enter__.return_value = BytesIO(weakened)
            with self.assertRaisesRegex(ValueError, "candidate-ddl-digest-mismatch"):
                Q._open_candidate()
            connect.assert_not_called()
        self.assertEqual(self.candidate().execute("SELECT count(*) FROM q_meta").fetchone(), (0,))

    def test_unexpected_or_missing_objects_are_refused(self) -> None:
        expected = Q._catalog(self.candidate())
        for statement in (
            "CREATE VIEW extra AS SELECT history_id FROM q_meta",
            "CREATE TRIGGER extra AFTER INSERT ON q_meta BEGIN SELECT 1; END",
            "CREATE INDEX extra ON q_meta(schema_major)",
            "DROP INDEX recent_by_window",
        ):
            with self.subTest(statement=statement):
                db = self.candidate()
                db.execute(statement).close()
                with self.assertRaisesRegex(ValueError, "candidate-schema-mismatch"):
                    Q._verify_catalog(db, expected)

    def test_settings_and_secondary_schemas_must_stay_admitted(self) -> None:
        for statement, reason in (
            ("PRAGMA foreign_keys = OFF", "candidate-setting-unavailable"),
            ("PRAGMA trusted_schema = ON", "candidate-setting-unavailable"),
            ("PRAGMA ignore_check_constraints = ON", "candidate-setting-unavailable"),
            ("PRAGMA defer_foreign_keys = ON", "candidate-setting-unavailable"),
            ("CREATE TEMP TABLE extra(x INTEGER)", "candidate-database-scope"),
        ):
            with self.subTest(statement=statement):
                db = self.candidate()
                Q._verify_connection(db)
                db.execute(statement).close()
                with self.assertRaisesRegex(ValueError, reason):
                    Q._verify_connection(db)
        db = self.candidate()
        with self.assertRaises(sqlite3.OperationalError):
            db.execute("ATTACH DATABASE ':memory:' AS extra")
        db.setlimit(sqlite3.SQLITE_LIMIT_ATTACHED, 1)
        db.execute("ATTACH DATABASE ':memory:' AS extra").close()
        with self.assertRaisesRegex(ValueError, "candidate-database-scope"):
            Q._verify_connection(db)

    def test_extension_entry_points_views_and_triggers_are_disabled(self) -> None:
        db = self.candidate()
        self.assertFalse(db.getconfig(sqlite3.SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION))
        self.assertFalse(db.getconfig(sqlite3.SQLITE_DBCONFIG_ENABLE_VIEW))
        self.assertFalse(db.getconfig(sqlite3.SQLITE_DBCONFIG_ENABLE_TRIGGER))
        self.assertTrue(db.getconfig(sqlite3.SQLITE_DBCONFIG_DEFENSIVE))
        # NULL supplies no path to load, including if the SQL setting regresses.
        with self.assertRaisesRegex(sqlite3.OperationalError, "not authorized"):
            db.execute("SELECT load_extension(NULL)")

    def test_catalog_overflow_stops_admission(self) -> None:
        db = self.candidate()
        expected = Q._catalog(db)
        for index in range(25):
            db.execute(f"CREATE TABLE extra_{index}(x INTEGER)").close()
        self.assertEqual(db.execute("SELECT count(*) FROM main.sqlite_schema").fetchone(), (65,))
        with self.assertRaisesRegex(ValueError, "candidate-catalog-bound"):
            Q._verify_catalog(db, expected)

    def test_oversize_ddl_is_refused_at_the_read_bound(self) -> None:
        data = BytesIO(b" " * (32 * 1024 + 2))
        with patch.object(Q, "_DDL") as location:
            location.open.return_value.__enter__.return_value = data
            with self.assertRaisesRegex(ValueError, "candidate-ddl-bound"):
                Q._open_candidate()
            self.assertEqual(data.tell(), 32 * 1024 + 1)

    def test_factory_closes_connection_after_refused_catalog(self) -> None:
        rejected = []

        def refuse(db: sqlite3.Connection, _expected: object) -> None:
            rejected.append(db)
            raise ValueError("candidate-schema-mismatch")

        with patch.object(Q, "_verify_catalog", side_effect=refuse):
            with self.assertRaisesRegex(ValueError, "candidate-schema-mismatch"):
                Q._open_candidate()
        self.assertEqual(len(rejected), 1)
        with self.assertRaisesRegex(sqlite3.ProgrammingError, "closed database"):
            rejected[0].execute("SELECT 1")


if __name__ == "__main__":
    unittest.main()
