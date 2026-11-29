"""Proposed finite controls; source prepared only, execution needs admission.

No import from the old generator/oracle; their published checks remain separate.
SQLite controls use an in-memory disposable fixture, never an application path.
"""

from __future__ import annotations

from pathlib import Path
import sqlite3
import unittest

import typed_fixture as boundary


_HISTORY: bytes = b"h" * 16
_SOURCE: tuple[object, ...] = (_HISTORY, 1, "fixture", "source", "endpoint", b"d" * 32, "x'; DROP TABLE q_meta; --")
_PATH: tuple[object, ...] = (1, 4, b"\x7f\x00\x00\x01", 123, 1)
_COVERAGE: tuple[object, ...] = (_HISTORY, 1, 1, 1, 1, b"n" * 16, _PATH, b"p" * 32, b"c" * 16, b"f" * 32)
_TRANSPORT: tuple[object, ...] = (_HISTORY, 2, 1, 2, 1, b"n" * 16, _PATH, b"p" * 32, b"c" * 16, b"f" * 32)
_EXACT: int = 9_007_199_254_740_993
_ONE: tuple[object, ...] = (_HISTORY, 1, 1, 2, 1, 1, _EXACT, _EXACT, _EXACT, 0.0, 0.0, 1, 1)


class SchemaCandidateControls(unittest.TestCase):
    def setUp(self) -> None:
        self.coverage: boundary._Context = boundary._context(_COVERAGE)
        self.transport: boundary._Context = boundary._context(_TRANSPORT)

    def test_exact_integer_write_read_projection_and_neighbors(self) -> None:
        exact: int
        for exact in (0, _EXACT, (1 << 63) - 1):
            row: tuple[object, ...] = _ONE[:6] + (exact, exact, exact) + _ONE[9:]
            request: tuple[str, tuple[object, ...]] = boundary._metric_request(row, self.coverage, self.transport, 1, ())
            self.assertEqual(request[1][8], exact)
            projected: boundary._Advisory = boundary._project(row, self.coverage, self.transport, 1, (), 1, 17, (1, 0))
            self.assertIs(type(projected.anchor_ns), int)
            self.assertEqual(projected.anchor_ns, exact)
            self.assertEqual(projected.mean_delta_ns, 0.0)
            self.assertEqual(projected.age, "unknown")
        bad: object
        for bad in (True, float(_EXACT), str(_EXACT), -1, 1 << 63):
            malformed: tuple[object, ...] = _ONE[:8] + (bad,) + _ONE[9:]
            with self.assertRaises(ValueError):
                boundary._metric_request(malformed, self.coverage, self.transport, 1, ())
            with self.assertRaises(ValueError):
                boundary._project(malformed, self.coverage, self.transport, 1, (), 1, 17, (1, 0))

    def test_absence_empty_unavailable_and_invalid_population(self) -> None:
        empty: tuple[object, ...] = (_HISTORY, 1, 1, 2, 1, 0, None, None, None, None, None, 1, 0)
        missing: tuple[tuple[object, object], ...] = ((2, 1),)
        self.assertEqual(boundary._project(empty, self.coverage, self.transport, 1, missing, 2, None, (1, 0)).status, "no-valid-values")
        unavailable: tuple[object, ...] = (_HISTORY, 1, 1, 2, 2, 2, None, None, None, None, None, 1, 2)
        projected: boundary._Advisory = boundary._project(unavailable, self.coverage, self.transport, 1, (), 3, None, (1, 0))
        self.assertEqual(projected.valid, 2)
        self.assertEqual(projected.unavailability_reason, "moments-profile-unqualified")
        with self.assertRaises(ValueError):
            boundary._metric_request(empty[:12] + (2,), self.coverage, self.transport, 1, missing)
        invalid: tuple[tuple[object, object], ...]
        for invalid in ((), ((2, 2),), ((2, 1), (2, 1)), ((99, 1),)):
            with self.assertRaises(ValueError):
                boundary._metric_request(empty, self.coverage, self.transport, 1, invalid)
        with self.assertRaises(ValueError):
            boundary._metric_request(empty[:8] + (0,) + empty[9:], self.coverage, self.transport, 1, missing)

    def test_keys_context_constructor_bypass_and_versions(self) -> None:
        index: int
        replacement: object
        for index, replacement in ((0, b"x" * 16), (2, 2), (6, (1, 6, b"v" * 16, 123, 1)), (9, b"x" * 32)):
            changed: tuple[object, ...] = _TRANSPORT[:index] + (replacement,) + _TRANSPORT[index + 1:]
            with self.assertRaises(ValueError):
                boundary._metric_request(_ONE, self.coverage, boundary._context(changed), 1, ())
        forged: boundary._Context = boundary._Context(_HISTORY, 2, True, 2, 1, b"n" * 16, _PATH, b"p" * 32, b"c" * 16, b"f" * 32)
        with self.assertRaises(ValueError):
            boundary._metric_request(_ONE, self.coverage, forged, 1, ())
        version: tuple[object, object]
        for version in ((2, 0), (True, False)):
            with self.assertRaises(ValueError):
                boundary._project(_ONE, self.coverage, self.transport, 1, (), 1, None, version)
        with self.assertRaises(ValueError):
            boundary._context_request(_COVERAGE[:1] + (3,) + _COVERAGE[2:], _SOURCE, (self.coverage,))

    def test_terminal_interval_original_times_duplicate_and_gap(self) -> None:
        facts: tuple[tuple[object, object, object, object], ...] = (
            (41, b"a" * 16, b"t" * 16, 900),
            (42, b"b" * 16, b"t" * 16, 100),
        )
        result: tuple[bytes, bytes, bytes, tuple[tuple[object, ...], ...]] = boundary._terminal_interval(_HISTORY, b"p" * 16, 40, facts, frozenset())
        self.assertEqual(result[2], b"\x00\x00\x00\x00\x00\x00\x00)\x00\x00\x00\x00\x00\x00\x00*")
        self.assertEqual(result[3], facts)  # Ingestion order is not observation chronology.
        with self.assertRaises(ValueError):
            boundary._terminal_interval(_HISTORY, b"p" * 16, 40, facts, frozenset({b"a" * 16}))
        with self.assertRaises(ValueError):
            boundary._terminal_interval(_HISTORY, b"p" * 16, 40, (facts[0], (43,) + facts[1][1:]), frozenset())

    def test_bounded_fixed_query_and_delimiter_data(self) -> None:
        request: tuple[str, tuple[object, ...]] = boundary._source_request(_SOURCE, _HISTORY)
        self.assertNotIn("DROP TABLE", request[0])
        self.assertEqual(request[1][-1], "x'; DROP TABLE q_meta; --")
        self.assertEqual(boundary._query(_HISTORY, 2, 0, 16)[1], (_HISTORY, 2, 0, 16))
        limit: object
        for limit in (0, 17, True, "16"):
            with self.assertRaises(ValueError):
                boundary._query(_HISTORY, 2, 0, limit)

    def test_actual_strict_keys_fk_and_exact_sql_readback(self) -> None:
        connection: sqlite3.Connection = sqlite3.connect(":memory:")
        try:
            connection.execute("PRAGMA foreign_keys=ON")
            self.assertEqual(connection.execute("PRAGMA foreign_keys").fetchone(), (1,))
            ddl: str = Path(__file__).with_name("schema.sql").read_text(encoding="utf-8")
            connection.executescript(ddl)
            connection.execute("INSERT INTO q_meta VALUES (1,?,1,0)", (_HISTORY,))
            connection.execute(*boundary._source_request(_SOURCE, _HISTORY))
            connection.execute(*boundary._context_request(_COVERAGE, _SOURCE, ()))
            connection.execute(*boundary._context_request(_TRANSPORT, _SOURCE, (self.coverage,)))
            bucket: tuple[object, ...] = (_HISTORY, 1, b"p" * 16, 1, 41, 42, 0, 1000, 900, 1, 1, (1, 0))
            connection.execute(*boundary._bucket_request(bucket, self.coverage))
            connection.execute(*boundary._metric_request(_ONE, self.coverage, self.transport, 1, ()))
            row: tuple[object, ...] = connection.execute(*boundary._query(_HISTORY, 2, 0, 1)).fetchone()
            self.assertEqual(boundary._read_row(row, _HISTORY, 2, ()).anchor_ns, 9_007_199_254_740_993)
            # A structurally valid context substitution must fail at actual readback.
            connection.execute("UPDATE aggregate_context SET network_id=? WHERE context_id=2", (b"x" * 16,))
            substituted: tuple[object, ...] = connection.execute(*boundary._query(_HISTORY, 2, 0, 1)).fetchone()
            with self.assertRaises(ValueError):
                boundary._read_row(substituted, _HISTORY, 2, ())
            connection.execute("UPDATE aggregate_context SET network_id=? WHERE context_id=2", (b"n" * 16,))
            with self.assertRaises(sqlite3.IntegrityError):
                connection.execute("DELETE FROM source_snapshot WHERE history_id=? AND source_id=1", (_HISTORY,))
            with self.assertRaises(sqlite3.IntegrityError):
                connection.execute("INSERT INTO metric_absence_count VALUES (?,999,1,2,2,1)", (_HISTORY,))
            with self.assertRaises(sqlite3.IntegrityError):
                connection.execute(*boundary._metric_request(_ONE, self.coverage, self.transport, 1, ()))
            with self.assertRaises(sqlite3.IntegrityError):
                connection.execute("UPDATE metric_summary SET anchor_ns=NULL WHERE bucket_id=1")
            self.assertEqual(connection.execute("SELECT label FROM source_snapshot").fetchone(), ("x'; DROP TABLE q_meta; --",))
        finally:
            connection.close()


if __name__ == "__main__":
    unittest.main()
