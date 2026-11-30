"""Source-prepared controls for the owned in-memory Q-S01 SQL collaborator.

Tests deliberately inspect/corrupt their private disposable database. No public
SQL interface or product protection is implied. Root admits execution separately.
"""

from __future__ import annotations

import sqlite3
import threading
import unittest
from unittest.mock import Mock, call, patch
from typing import Callable

import sql_fixture as adapter


_HISTORY: bytes = b"h" * 16
_SOURCE: tuple[object, ...] = (_HISTORY, 1, "fixture", "source", "endpoint", b"d" * 32, "label")
_PATH: tuple[object, ...] = (1, 4, b"\x7f\x00\x00\x01", 123, 1)
_COVERAGE: tuple[object, ...] = (_HISTORY, 1, 1, 1, 1, b"n" * 16, _PATH, b"p" * 32, b"c" * 16, b"f" * 32)
_TRANSPORT: tuple[object, ...] = (_HISTORY, 2, 1, 2, 1, b"n" * 16, _PATH, b"p" * 32, b"c" * 16, b"f" * 32)
_EXACT: int = 9_007_199_254_740_993


def _bucket(identifier: int) -> tuple[object, ...]:
    return (_HISTORY, identifier, b"p" * 16, 1, identifier, identifier,
            100 * identifier, 100 * identifier + 100, 100 * identifier + 17,
            1, identifier, (1, 0))


def _metric(identifier: int, population: int, valid: int,
            value: int | None, state: int) -> tuple[object, ...]:
    fields: tuple[object, ...] = ((value, value, value, 0.0, 0.0)
                                 if state == 1 else (None, None, None, None, None))
    return (_HISTORY, identifier, 1, 2, population, valid) + fields + (1, state)


class _ConnectionProbe:
    """Forward SQL to the real connection except at the selected fault boundary."""

    def __init__(self, connection: sqlite3.Connection) -> None:
        self._connection: sqlite3.Connection = connection
        self.execute: Mock = Mock(wraps=connection.execute)
        self.close: Mock = Mock(wraps=connection.close)

    @property
    def in_transaction(self) -> bool:
        return self._connection.in_transaction


class SqlFamilyFixtureControls(unittest.TestCase):
    def setUp(self) -> None:
        identifier: int
        self.fixture: adapter._Fixture = adapter._Fixture(
            _HISTORY, _SOURCE, _COVERAGE, _TRANSPORT,
            tuple(_bucket(identifier) for identifier in range(1, 18)))

    def tearDown(self) -> None:
        self.fixture.close()

    def test_populated_empty_unavailable_and_exact_child_roundtrip(self) -> None:
        cases: tuple[tuple[tuple[object, ...], tuple[tuple[object, object], ...]], ...] = (
            (_metric(1, 1, 1, 0, 1), ()),
            (_metric(2, 1, 0, None, 0), ((2, 1),)),
            (_metric(3, 0, 0, None, 0), ()),
            (_metric(4, 4, 1, _EXACT, 1), ((3, 1), (2, 2))),
            (_metric(5, 3, 2, None, 2), ((2, 1),)),
            (_metric(6, _EXACT, 0, None, 0), ((2, _EXACT),)),
        )
        raw: tuple[object, ...]
        absences: tuple[tuple[object, object], ...]
        for raw, absences in cases:
            self.fixture.write_family(raw[1], raw, absences)
        page: tuple[adapter._FamilyView, ...] = self.fixture.read_page(_HISTORY, 2, 0, 16)
        view: adapter._FamilyView
        identifier: int
        self.assertEqual(tuple(view.key for view in page),
                         tuple((_HISTORY, identifier, 1, 2) for identifier in range(1, 7)))
        self.assertEqual(tuple(view.absences for view in page),
                         ((), ((2, 1),), (), ((2, 2), (3, 1)), ((2, 1),), ((2, _EXACT),)))
        self.assertEqual(tuple(view.summary.status for view in page),
                         ("available", "no-valid-values", "no-valid-values", "available", "unavailable", "no-valid-values"))
        self.assertEqual(tuple((view.summary.population, view.summary.valid) for view in page),
                         ((1, 1), (1, 0), (0, 0), (4, 1), (3, 2), (_EXACT, 0)))
        self.assertEqual(page[0].summary.anchor_ns, 0)
        self.assertEqual(page[3].summary.anchor_ns, _EXACT)
        self.assertIs(type(page[3].summary.anchor_ns), int)
        self.assertEqual(page[4].summary.unavailability_reason, "moments-profile-unqualified")
        self.assertTrue(all(view.summary.age == "unknown" for view in page))
        self.assertEqual(self.fixture._connection.execute(
            "SELECT population_count,valid_count,anchor_ns,typeof(anchor_ns) FROM metric_summary WHERE bucket_id=4"
        ).fetchone(), (4, 1, _EXACT, "integer"))
        self.assertEqual(self.fixture._connection.execute(
            "SELECT count,typeof(count) FROM metric_absence_count WHERE bucket_id=6"
        ).fetchone(), (_EXACT, "integer"))

    def test_full_keys_generation_and_context_refusal(self) -> None:
        self.fixture.write_family(1, _metric(1, 1, 0, None, 0), ((2, 1),))
        self.fixture.write_family(2, _metric(2, 1, 0, None, 0), ((3, 1),))
        page: tuple[adapter._FamilyView, ...] = self.fixture.read_page(_HISTORY, 2, 0, 16)
        view: adapter._FamilyView
        self.assertEqual(tuple(view.absences for view in page), (((2, 1),), ((3, 1),)))
        with self.assertRaises(ValueError):
            self.fixture.read_page(b"x" * 16, 2, 0, 16)
        with self.assertRaises(ValueError):
            self.fixture.read_page(_HISTORY, 3, 0, 16)
        with self.assertRaises(ValueError):
            self.fixture.write_family(2, _metric(1, 1, 0, None, 0), ((2, 1),))
        foreign: tuple[object, ...] = (b"x" * 16,) + _metric(3, 1, 0, None, 0)[1:]
        with self.assertRaises(ValueError):
            self.fixture.write_family(3, foreign, ((2, 1),))
        key: tuple[bytes, int, int, int] = (_HISTORY, 1, 1, 2)
        index: int
        replacement: object
        for index, replacement in ((0, b"x" * 16), (1, 2), (2, 2), (3, 3)):
            child: tuple[object, ...] = key + (2, 1)
            changed: tuple[object, ...] = child[:index] + (replacement,) + child[index + 1:]
            with self.assertRaises(ValueError):
                adapter._absence_values((changed,), key)
        self.fixture._connection.execute(
            "UPDATE aggregate_context SET network_id=? WHERE context_id=2", (b"x" * 16,)).close()
        with self.assertRaises(ValueError):
            self.fixture.read_page(_HISTORY, 2, 0, 16)
        self.fixture._connection.execute(
            "UPDATE aggregate_context SET network_id=? WHERE context_id=2", (b"n" * 16,)).close()
        self.assertEqual(self.fixture.read_page(_HISTORY, 2, 0, 16), page)
        # Both substitutions remain mutually compatible under their original IDs.
        self.fixture._connection.execute(
            "UPDATE aggregate_context SET network_id=? WHERE context_id IN (1,2)", (b"x" * 16,)).close()
        with self.assertRaisesRegex(ValueError, "fixture-redefined-context"):
            self.fixture.read_page(_HISTORY, 2, 0, 16)
        self.assertFalse(self.fixture._connection.in_transaction)
        self.fixture._connection.execute(
            "UPDATE aggregate_context SET network_id=? WHERE context_id IN (1,2)", (b"n" * 16,)).close()
        self.assertEqual(self.fixture.read_page(_HISTORY, 2, 0, 16), page)

    def test_missing_extra_and_invalid_children_publish_no_partial_page(self) -> None:
        self.fixture.write_family(1, _metric(1, 1, 0, None, 0), ((2, 1),))
        self.fixture.write_family(2, _metric(2, 1, 0, None, 0), ((3, 1),))
        prior: tuple[adapter._FamilyView, ...] = self.fixture.read_page(_HISTORY, 2, 0, 16)
        published: tuple[adapter._FamilyView, ...] = prior
        self.fixture._connection.execute("DELETE FROM metric_absence_count WHERE bucket_id=2").close()
        with self.assertRaises(ValueError):
            published = self.fixture.read_page(_HISTORY, 2, 0, 16)
        self.assertIs(published, prior)
        self.assertFalse(self.fixture._connection.in_transaction)
        self.fixture._connection.execute(
            "INSERT INTO metric_absence_count VALUES (?,2,1,2,3,2)", (_HISTORY,)).close()
        with self.assertRaises(ValueError):
            self.fixture.read_page(_HISTORY, 2, 0, 16)
        self.fixture._connection.execute("UPDATE metric_absence_count SET count=1 WHERE bucket_id=2").close()
        self.assertEqual(self.fixture.read_page(_HISTORY, 2, 0, 16), prior)
        bad: object
        for bad in (0, -1, True, 1.0, "1", 1 << 63):
            with self.assertRaises(ValueError):
                self.fixture.write_family(3, _metric(3, 1, 0, None, 0), ((2, bad),))
        invalid: tuple[tuple[object, object], ...]
        for invalid in ((), ((99, 1),), ((2, 1), (2, 1))):
            with self.assertRaises(ValueError):
                self.fixture.write_family(3, _metric(3, 1, 0, None, 0), invalid)
        self.assertEqual(self.fixture._connection.execute(
            "SELECT count(*) FROM metric_summary WHERE bucket_id=3").fetchone(), (0,))

    def test_page_child_and_seed_bounds_do_not_truncate(self) -> None:
        reason: int
        reasons: tuple[tuple[object, object], ...] = tuple((reason, 1) for reason in range(1, 8))
        self.fixture.write_family(1, _metric(1, 7, 0, None, 0), reasons)
        identifier: int
        for identifier in range(2, 18):
            self.fixture.write_family(identifier, _metric(identifier, 0, 0, None, 0), ())
        first: tuple[adapter._FamilyView, ...] = self.fixture.read_page(_HISTORY, 2, 0, 16)
        second: tuple[adapter._FamilyView, ...] = self.fixture.read_page(_HISTORY, 2, first[-1].key[1], 16)
        view: adapter._FamilyView
        self.assertEqual(tuple(view.key[1] for view in first), tuple(range(1, 17)))
        self.assertEqual(tuple(view.key[1] for view in second), (17,))
        self.assertEqual(first[0].absences, tuple((reason, 1) for reason in range(1, 8)))
        self.assertEqual(self.fixture.read_page(_HISTORY, 2, 17, 16), ())
        limit: object
        for limit in (0, 17, True, "16"):
            with self.assertRaises(ValueError):
                self.fixture.read_page(_HISTORY, 2, 0, limit)
        with self.assertRaises(ValueError):
            self.fixture.write_family(18, _metric(18, 0, 0, None, 0), ())
        native_connect: Callable[..., sqlite3.Connection] = adapter.sqlite3.connect
        connection_attempts: list[bool] = []

        def forbidden_connect(database: object, *, isolation_level: object) -> sqlite3.Connection:
            connection_attempts.append(True)
            raise AssertionError("oversized-seed-reached-connect")

        adapter.sqlite3.connect = forbidden_connect
        try:
            with self.assertRaises(ValueError):
                adapter._Fixture(_HISTORY, _SOURCE, _COVERAGE, _TRANSPORT,
                                 tuple(_bucket(identifier) for identifier in range(1, 19)))
        finally:
            adapter.sqlite3.connect = native_connect
        self.assertEqual(connection_attempts, [])
        key: tuple[bytes, int, int, int] = (_HISTORY, 1, 1, 2)
        eight: tuple[tuple[object, ...], ...] = tuple(key + (reason, 1) for reason in range(1, 9))
        with self.assertRaises(ValueError):
            adapter._absence_values(eight, key)
        self.assertIn("LIMIT 8", adapter._READ_ABSENCE)

    def test_late_child_sql_failure_rolls_back_parent_and_prior_child(self) -> None:
        self.fixture.write_family(1, _metric(1, 1, 0, None, 0), ((2, 1),))
        prior: tuple[adapter._FamilyView, ...] = self.fixture.read_page(_HISTORY, 2, 0, 16)
        self.fixture._connection.execute("""CREATE TEMP TRIGGER fixture_late_child
BEFORE INSERT ON metric_absence_count WHEN NEW.bucket_id=2 AND NEW.reason=3
BEGIN SELECT CASE WHEN
    (SELECT count(*) FROM metric_summary
     WHERE history_id=NEW.history_id AND bucket_id=NEW.bucket_id
       AND metric_id=NEW.metric_id AND metric_context_id=NEW.metric_context_id)=1
    AND (SELECT count(*) FROM metric_absence_count
         WHERE history_id=NEW.history_id AND bucket_id=NEW.bucket_id
           AND metric_id=NEW.metric_id AND metric_context_id=NEW.metric_context_id
           AND reason=2 AND count=1)=1
    THEN RAISE(ABORT,'fixture-late-child')
    ELSE RAISE(ABORT,'fixture-missing-prior-write') END; END""").close()
        trace: list[str] = []
        self.fixture._connection.set_trace_callback(trace.append)
        try:
            with self.assertRaisesRegex(sqlite3.IntegrityError, "fixture-late-child"):
                self.fixture.write_family(2, _metric(2, 2, 0, None, 0), ((2, 1), (3, 1)))
        finally:
            self.fixture._connection.set_trace_callback(None)
        statement: str
        self.assertIn("ROLLBACK", trace)
        self.assertTrue(any(statement.startswith("INSERT INTO metric_summary") for statement in trace))
        self.assertGreaterEqual(sum(statement.startswith("INSERT INTO metric_absence_count") for statement in trace), 2)
        self.assertFalse(self.fixture._connection.in_transaction)
        self.assertEqual(self.fixture._connection.execute(
            "SELECT count(*) FROM metric_summary WHERE bucket_id=2").fetchone(), (0,))
        self.assertEqual(self.fixture._connection.execute(
            "SELECT count(*) FROM metric_absence_count WHERE bucket_id=2").fetchone(), (0,))
        self.assertEqual(self.fixture.read_page(_HISTORY, 2, 0, 16), prior)
        self.fixture._connection.execute("DROP TRIGGER fixture_late_child").close()
        self.fixture.write_family(2, _metric(2, 2, 0, None, 0), ((2, 1), (3, 1)))
        self.assertEqual(self.fixture.read_page(_HISTORY, 2, 1, 16)[0].absences, ((2, 1), (3, 1)))

    def test_one_read_snapshot_trace_without_observer_state_changes(self) -> None:
        self.fixture.write_family(1, _metric(1, 1, 0, None, 0), ((2, 1),))
        self.fixture.write_family(2, _metric(2, 1, 0, None, 0), ((3, 1),))
        trace: list[tuple[str, bool]] = []

        def observe(statement: str) -> None:
            trace.append((statement, self.fixture._connection.in_transaction))

        self.fixture._connection.set_trace_callback(observe)
        try:
            page: tuple[adapter._FamilyView, ...] = self.fixture.read_page(_HISTORY, 2, 0, 16)
        finally:
            self.fixture._connection.set_trace_callback(None)
        self.assertEqual(len(page), 2)
        self.assertEqual(trace[0][0], "BEGIN")
        self.assertEqual(trace[-1][0], "COMMIT")
        statement: str
        active: bool
        item: tuple[str, bool]
        self.assertEqual(sum(statement == "BEGIN" for statement, active in trace), 1)
        self.assertEqual(sum(statement == "COMMIT" for statement, active in trace), 1)
        self.assertNotIn("ROLLBACK", tuple(statement for statement, active in trace))
        reads: tuple[tuple[str, bool], ...] = tuple(item for item in trace if item[0].startswith("SELECT"))
        # Four finite immutable-seed checks precede the parent + two child
        # reads in the same transaction, including on an empty result page.
        self.assertEqual(len(reads), 7)
        self.assertTrue(all(active for statement, active in reads))
        self.assertFalse(self.fixture._connection.in_transaction)
        self.assertTrue(all(statement == "BEGIN" or statement == "COMMIT" or statement.startswith("SELECT")
                            for statement, active in trace))

    def _assert_unusable(self, probe: _ConnectionProbe) -> None:
        self.assertFalse(self.fixture._active)
        attempted: int = probe.execute.call_count
        with self.assertRaisesRegex(ValueError, "^fixture-unusable$"):
            self.fixture.read_page(_HISTORY, 2, 0, 16)
        with self.assertRaisesRegex(ValueError, "^fixture-unusable$"):
            self.fixture.write_family(3, _metric(3, 0, 0, None, 0), ())
        self.assertEqual(probe.execute.call_count, attempted)

    def _lose_commit_acknowledgement(self, action: Callable[[], None]) -> None:
        connection: sqlite3.Connection = self.fixture._connection
        probe: _ConnectionProbe = _ConnectionProbe(connection)
        primary: sqlite3.OperationalError = sqlite3.OperationalError("fixture-test-commit-ack")

        def execute(statement: str, parameters: tuple[object, ...] = ()) -> sqlite3.Cursor:
            cursor: sqlite3.Cursor = connection.execute(statement, parameters)
            if statement == "COMMIT":
                cursor.close()
                self.assertFalse(connection.in_transaction)
                raise primary
            return cursor

        probe.execute.side_effect = execute
        with patch.object(self.fixture, "_connection", probe):
            with self.assertRaises(sqlite3.OperationalError) as raised:
                action()
            self.assertIs(raised.exception, primary)
            self.assertEqual(primary.__notes__, ["fixture-commit-uncertain"])
            self.assertEqual(probe.execute.call_args_list[-1], call("COMMIT"))
            self.assertNotIn(call("ROLLBACK"), probe.execute.call_args_list)
            self.assertFalse(connection.in_transaction)
            self._assert_unusable(probe)

    def test_read_commit_acknowledgement_loss_withholds_page_and_poisons_owner(self) -> None:
        self.fixture.write_family(1, _metric(1, 1, 0, None, 0), ((2, 1),))
        published: list[tuple[adapter._FamilyView, ...]] = []

        def publish() -> None:
            published.append(self.fixture.read_page(_HISTORY, 2, 0, 16))

        self._lose_commit_acknowledgement(publish)
        self.assertEqual(published, [])

    def test_write_commit_acknowledgement_loss_preserves_committed_rows_and_poisons_owner(self) -> None:
        self._lose_commit_acknowledgement(
            lambda: self.fixture.write_family(1, _metric(1, 2, 0, None, 0), ((2, 1), (3, 1))))
        connection: sqlite3.Connection = self.fixture._connection
        self.assertEqual(connection.execute("SELECT bucket_id FROM metric_summary").fetchall(), [(1,)])
        self.assertEqual(connection.execute(
            "SELECT reason, count FROM metric_absence_count ORDER BY reason").fetchall(), [(2, 1), (3, 1)])

    def _check_failed_rollback(self, expected_note: str, *, raises: bool) -> None:
        connection: sqlite3.Connection = self.fixture._connection
        probe: _ConnectionProbe = _ConnectionProbe(connection)
        primary: sqlite3.IntegrityError = sqlite3.IntegrityError("fixture-test-child")

        def execute(statement: str, parameters: tuple[object, ...] = ()) -> sqlite3.Cursor:
            if statement == adapter._INSERT_ABSENCE:
                self.assertTrue(connection.in_transaction)
                self.assertEqual(connection.execute(
                    "SELECT bucket_id FROM metric_summary").fetchall(), [(1,)])
                raise primary
            if statement == "ROLLBACK":
                if raises:
                    raise sqlite3.OperationalError("fixture-test-rollback")
                return connection.execute("SELECT 1")
            return connection.execute(statement, parameters)

        probe.execute.side_effect = execute
        with patch.object(self.fixture, "_connection", probe):
            with self.assertRaises(sqlite3.IntegrityError) as raised:
                self.fixture.write_family(1, _metric(1, 1, 0, None, 0), ((2, 1),))
            self.assertIs(raised.exception, primary)
            self.assertEqual(primary.__notes__, [expected_note])
            self.assertEqual(probe.execute.call_args_list[-1], call("ROLLBACK"))
            self.assertTrue(connection.in_transaction)
            self._assert_unusable(probe)

    def test_rollback_error_preserves_primary_and_poisons_owner(self) -> None:
        self._check_failed_rollback("fixture-rollback-failed", raises=True)

    def test_incomplete_rollback_preserves_primary_and_poisons_owner(self) -> None:
        self._check_failed_rollback("fixture-rollback-incomplete", raises=False)

    def test_close_error_preserves_context_body_exception_identity(self) -> None:
        probe: _ConnectionProbe = _ConnectionProbe(self.fixture._connection)
        primary: RuntimeError = RuntimeError("fixture-test-body")
        probe.close.side_effect = sqlite3.OperationalError("fixture-test-close")
        with patch.object(self.fixture, "_connection", probe):
            with self.assertRaises(RuntimeError) as raised, self.fixture:
                raise primary
            self.assertIs(raised.exception, primary)
            self.assertEqual(primary.__notes__, ["fixture-close-failed"])
            probe.close.assert_called_once_with()
            self.assertFalse(self.fixture._closed)

    def test_close_error_without_body_error_propagates_and_allows_cleanup(self) -> None:
        connection: sqlite3.Connection = self.fixture._connection
        probe: _ConnectionProbe = _ConnectionProbe(connection)
        failure: sqlite3.OperationalError = sqlite3.OperationalError("fixture-test-close")
        probe.close.side_effect = failure
        with patch.object(self.fixture, "_connection", probe):
            with self.assertRaises(sqlite3.OperationalError) as raised, self.fixture:
                pass
            self.assertIs(raised.exception, failure)
            self.assertFalse(self.fixture._closed)
            probe.close.assert_called_once_with()
            probe.close.side_effect = None
            self.fixture.close()
            self.fixture.close()
            self.assertEqual(probe.close.call_count, 2)
        with self.assertRaises(sqlite3.ProgrammingError):
            connection.execute("SELECT 1")

    def test_nested_owner_and_close_guards_preserve_healthy_use(self) -> None:
        self.fixture._connection.execute("BEGIN").close()
        with self.assertRaisesRegex(ValueError, "fixture-nested-transaction"):
            self.fixture.read_page(_HISTORY, 2, 0, 16)
        with self.assertRaisesRegex(ValueError, "fixture-nested-transaction"):
            self.fixture.write_family(1, _metric(1, 0, 0, None, 0), ())
        self.assertTrue(self.fixture._connection.in_transaction)
        self.fixture._connection.execute("ROLLBACK").close()
        self.fixture._active = True
        try:
            with self.assertRaisesRegex(ValueError, "fixture-nested-transaction"):
                self.fixture.read_page(_HISTORY, 2, 0, 16)
            with self.assertRaisesRegex(ValueError, "fixture-active-close"):
                self.fixture.close()
        finally:
            self.fixture._active = False
        failures: list[BaseException] = []

        def foreign_call() -> None:
            failure: BaseException
            try:
                self.fixture.read_page(_HISTORY, 2, 0, 16)
            except BaseException as failure:
                failures.append(failure)

        worker: threading.Thread = threading.Thread(target=foreign_call)
        worker.start()
        worker.join(timeout=1)
        self.assertFalse(worker.is_alive())
        self.assertEqual(len(failures), 1)
        self.assertIs(type(failures[0]), ValueError)
        self.assertEqual(str(failures[0]), "fixture-owner-thread")
        self.fixture.write_family(1, _metric(1, 0, 0, None, 0), ())
        self.assertEqual(len(self.fixture.read_page(_HISTORY, 2, 0, 16)), 1)
        self.fixture.close()
        self.fixture.close()
        with self.assertRaisesRegex(ValueError, "fixture-closed"):
            self.fixture.read_page(_HISTORY, 2, 0, 16)


if __name__ == "__main__":
    unittest.main()
