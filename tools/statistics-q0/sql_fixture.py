"""Owned in-memory Q-S01 SQL fixture, without an application storage interface.

One same-thread connection holds finite bucket seeds. The existing pure boundary
re-admits writes and complete read pages. Python privacy is conventional, not an
unforgeable capability. No production writer, quota or durability is qualified.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
import sqlite3
import threading
from types import TracebackType
from typing import BinaryIO, Final

import typed_fixture as boundary


_MAX_BUCKETS: Final[int] = boundary._QUERY_LIMIT + 1  # Synthetic neighboring page.
_MAX_DDL_BYTES: Final[int] = 16_384
_INSERT_ABSENCE: Final[str] = """INSERT INTO metric_absence_count
(history_id,bucket_id,metric_id,metric_context_id,reason,count)
VALUES (?,?,?,?,?,?)"""
_READ_ABSENCE: Final[str] = """SELECT history_id,bucket_id,metric_id,metric_context_id,reason,count
FROM metric_absence_count
WHERE history_id=? AND bucket_id=? AND metric_id=? AND metric_context_id=?
ORDER BY reason LIMIT 8"""
_READ_META_SEED: Final[str] = """SELECT singleton,history_id,schema_major,schema_minor
FROM q_meta ORDER BY singleton LIMIT 2"""
_READ_SOURCE_SEED: Final[str] = """SELECT history_id,source_id,definition_namespace,
logical_source,endpoint_id,definition_digest,label
FROM source_snapshot ORDER BY history_id,source_id LIMIT 2"""
_READ_CONTEXT_SEEDS: Final[str] = """SELECT history_id,context_id,source_id,scope,
evaluator_revision,network_id,path_kind,address_family,remote_address,remote_port,
peer_presence,protocol_profile_digest,clock_segment_id,metric_frame
FROM aggregate_context ORDER BY history_id,context_id LIMIT 3"""
_READ_BUCKET_SEEDS: Final[str] = """SELECT history_id,bucket_id,producer_id,
coverage_context_id,first_input_seq,last_input_seq,cohort_start_ns,cohort_end_ns,
last_observation_ns,coverage_state,last_commit_seq
FROM quality_bucket ORDER BY history_id,bucket_id LIMIT 18"""


@dataclass(frozen=True)
class _FamilyView:
    """Exact metric key, checked advisory and complete ordered reason breakdown."""

    key: tuple[bytes, int, int, int]
    summary: boundary._Advisory
    absences: tuple[tuple[int, int], ...]


def _absence_values(rows: tuple[tuple[object, ...], ...],
                    key: tuple[bytes, int, int, int]) -> tuple[tuple[int, int], ...]:
    """Bind bounded children; the shared metric rule checks reason/population meaning."""
    if type(rows) is not tuple or len(rows) > 7:
        raise ValueError("fixture-absence-bound")
    result: list[tuple[int, int]] = []
    row: tuple[object, ...]
    for row in rows:
        if type(row) is not tuple or len(row) != 6:
            raise ValueError("fixture-absence-row")
        stored_key: tuple[bytes, int, int, int] = (
            boundary._blob(row[0], 16), boundary._integer(row[1], 1),
            boundary._integer(row[2], 1), boundary._integer(row[3], 1),
        )
        if stored_key != key:
            raise ValueError("fixture-absence-key")
        result.append((boundary._integer(row[4], 1), boundary._integer(row[5], 1)))
    return tuple(result)


class _Fixture:
    """Finite SQL collaborator; its API exposes no connection/path/schema/SQL hook.

    Tests may deliberately inspect and corrupt this private disposable fixture.
    """

    def __init__(self, history: object, source: tuple[object, ...],
                 coverage: tuple[object, ...], transport: tuple[object, ...],
                 buckets: tuple[tuple[object, ...], ...], *,
                 profile: boundary._Profile = boundary._LEGACY_PROFILE) -> None:
        selected: boundary._Profile = boundary._checked_profile(profile)
        if type(buckets) is not tuple or not 1 <= len(buckets) <= _MAX_BUCKETS:
            raise ValueError("fixture-bucket-bound")
        generation: bytes = boundary._blob(history, 16)
        coverage_context: boundary._Context = boundary._context(coverage)
        transport_context: boundary._Context = boundary._context(transport)
        boundary._compatible(coverage_context, transport_context)
        source_request: tuple[str, tuple[object, ...]] = boundary._source_request(source, generation)
        coverage_request: tuple[str, tuple[object, ...]] = boundary._context_request(coverage, source, ())
        transport_request: tuple[str, tuple[object, ...]] = boundary._context_request(
            transport, source, (coverage_context,))
        if coverage_context.history != generation:
            raise ValueError("fixture-seed-generation")
        requests: list[tuple[str, tuple[object, ...]]] = [
            source_request, coverage_request, transport_request,
        ]
        identifiers: set[int] = set()
        bucket_rows: list[tuple[object, ...]] = []
        raw_bucket: tuple[object, ...]
        for raw_bucket in buckets:
            request: tuple[str, tuple[object, ...]] = boundary._bucket_request(raw_bucket, coverage_context, selected)
            identifier: int = boundary._integer(request[1][1], 1)
            if identifier in identifiers:
                raise ValueError("fixture-duplicate-bucket")
            identifiers.add(identifier)
            bucket_rows.append(request[1])
            requests.append(request)
        # Both filenames are code-owned literals. A caller supplies no DDL/path.
        ddl_name: str = "schema_general.sql" if selected == boundary._GENERAL_PROFILE else "schema.sql"
        ddl_path: Path = Path(__file__).with_name(ddl_name)
        stream: BinaryIO
        with ddl_path.open("rb") as stream:
            ddl_raw: bytes = stream.read(_MAX_DDL_BYTES + 1)
        if len(ddl_raw) > _MAX_DDL_BYTES:
            raise ValueError("fixture-ddl-bound")
        ddl: str = ddl_raw.decode("utf-8")
        connection: sqlite3.Connection = sqlite3.connect(":memory:", isolation_level=None)
        failure: BaseException
        try:
            connection.execute("PRAGMA foreign_keys=ON").close()
            cursor: sqlite3.Cursor = connection.execute("PRAGMA foreign_keys")
            try:
                enabled: tuple[object, ...] | None = cursor.fetchone()
            finally:
                cursor.close()
            if enabled != (1,):
                raise ValueError("fixture-foreign-keys")
            connection.executescript(ddl).close()
            connection.execute("BEGIN").close()
            connection.execute("INSERT INTO q_meta VALUES (1,?,?,?)", (generation,) + selected.schema).close()
            seed: tuple[str, tuple[object, ...]]
            for seed in requests:
                connection.execute(*seed).close()
            connection.execute("COMMIT").close()
        except BaseException as failure:
            try:
                if connection.in_transaction:
                    connection.execute("ROLLBACK").close()
            except sqlite3.Error:
                failure.add_note("fixture-seed-rollback-failed")
            try:
                connection.close()
            except sqlite3.Error:
                failure.add_note("fixture-seed-close-failed")
            raise
        self._connection: sqlite3.Connection = connection
        self._owner: threading.Thread = threading.current_thread()
        self._history: bytes = generation
        self._coverage: boundary._Context = coverage_context
        self._transport: boundary._Context = transport_context
        self._buckets: frozenset[int] = frozenset(identifiers)
        self._profile: boundary._Profile = selected
        # Constructor-admitted immutable seeds are compared within every family
        # transaction. Missing JOIN inputs and empty pages cannot hide changes.
        self._seed_reads: tuple[tuple[str, tuple[tuple[object, ...], ...]], ...] = (
            (_READ_META_SEED, ((1, generation) + selected.schema,)),
            (_READ_SOURCE_SEED, (source_request[1],)),
            (_READ_CONTEXT_SEEDS, tuple(sorted((coverage_request[1], transport_request[1])))),
            (_READ_BUCKET_SEEDS, tuple(sorted(bucket_rows))),
        )
        self._active: bool = False
        self._poisoned: bool = False
        self._closed: bool = False

    def _check_seeds(self) -> None:
        """Refuse any frozen profile/seed substitution in the current snapshot."""
        selected: boundary._Profile = boundary._checked_profile(self._profile)
        if self._seed_reads[0][1] != ((1, self._history) + selected.schema,):
            raise ValueError("fixture-profile-substitution")
        statement: str
        expected: tuple[tuple[object, ...], ...]
        for statement, expected in self._seed_reads:
            cursor: sqlite3.Cursor = self._connection.execute(statement)
            try:
                actual: tuple[tuple[object, ...], ...] = tuple(cursor.fetchall())
            finally:
                cursor.close()
            if actual != expected:
                if statement == _READ_CONTEXT_SEEDS:
                    raise ValueError("fixture-redefined-context")
                raise ValueError("fixture-redefined-seed")

    def _entry(self) -> None:
        """Refuse changed owner/state and nested transactions before SQL."""
        if threading.current_thread() is not self._owner:
            raise ValueError("fixture-owner-thread")
        if self._closed:
            raise ValueError("fixture-closed")
        if self._poisoned:
            raise ValueError("fixture-unusable")
        if self._active or self._connection.in_transaction:
            raise ValueError("fixture-nested-transaction")

    def _rollback(self, failure: BaseException, committing: bool) -> None:
        """Retain the first error; uncertain completion forbids later operations."""
        if committing:
            self._poisoned = True
            failure.add_note("fixture-commit-uncertain")
        try:
            if self._connection.in_transaction:
                self._connection.execute("ROLLBACK").close()
            if self._connection.in_transaction:
                self._poisoned = True
                failure.add_note("fixture-rollback-incomplete")
        except sqlite3.Error:
            self._poisoned = True
            failure.add_note("fixture-rollback-failed")

    def write_family(self, bucket: object, raw: tuple[object, ...],
                     absences: tuple[tuple[object, object], ...]) -> None:
        """Insert a fully admitted summary/child family, or roll it back."""
        self._entry()
        identifier: int = boundary._integer(bucket, 1)
        if identifier not in self._buckets:
            raise ValueError("fixture-unseeded-bucket")
        request: tuple[str, tuple[object, ...]] = boundary._metric_request(
            raw, self._coverage, self._transport, identifier, absences, self._profile)
        parent: tuple[object, ...] = request[1]
        item: tuple[object, object]
        children: tuple[tuple[object, ...], ...] = tuple(parent[:4] + item for item in absences)
        self._active = True
        committing: bool = False
        failure: BaseException
        try:
            self._connection.execute("BEGIN").close()
            self._check_seeds()
            self._connection.execute(*request).close()
            child: tuple[object, ...]
            for child in children:
                self._connection.execute(_INSERT_ABSENCE, child).close()
            committing = True
            self._connection.execute("COMMIT").close()
        except BaseException as failure:
            self._rollback(failure, committing)
            raise
        finally:
            self._active = False

    def read_page(self, history: object, context: object, after_bucket: object,
                  limit: object) -> tuple[_FamilyView, ...]:
        """Publish a complete admitted parent/absence page from one transaction."""
        self._entry()
        request: tuple[str, tuple[object, ...]] = boundary._query(history, context, after_bucket, limit)
        if request[1][:2] != (self._history, self._transport.identifier):
            raise ValueError("fixture-query-context")
        previous: int = boundary._integer(after_bucket)
        views: list[_FamilyView] = []
        self._active = True
        committing: bool = False
        failure: BaseException
        try:
            self._connection.execute("BEGIN").close()
            self._check_seeds()
            cursor: sqlite3.Cursor = self._connection.execute(*request)
            try:
                parents: tuple[tuple[object, ...], ...] = tuple(cursor.fetchall())
            finally:
                cursor.close()
            raw: tuple[object, ...]
            for raw in parents:
                if type(raw) is not tuple or len(raw) != 45:
                    raise ValueError("query-row-shape")
                coverage_row: tuple[object, ...] = raw[13:27]
                transport_row: tuple[object, ...] = raw[27:41]
                stored_coverage: boundary._Context = boundary._context(
                    coverage_row[:6] + (coverage_row[6:11],) + coverage_row[11:])
                stored_transport: boundary._Context = boundary._context(
                    transport_row[:6] + (transport_row[6:11],) + transport_row[11:])
                if stored_coverage != self._coverage or stored_transport != self._transport:
                    raise ValueError("fixture-redefined-context")
                key: tuple[bytes, int, int, int] = (
                    boundary._blob(raw[0], 16), boundary._integer(raw[1], 1),
                    boundary._integer(raw[2], 1), boundary._integer(raw[3], 1),
                )
                if key[1] <= previous or key[1] not in self._buckets:
                    raise ValueError("fixture-query-order")
                previous = key[1]
                cursor = self._connection.execute(_READ_ABSENCE, key)
                try:
                    child_rows: tuple[tuple[object, ...], ...] = tuple(cursor.fetchall())
                finally:
                    cursor.close()
                absences: tuple[tuple[int, int], ...] = _absence_values(child_rows, key)
                summary: boundary._Advisory = boundary._read_row(raw, history, context, absences, self._profile)
                views.append(_FamilyView(key, summary, absences))
            committing = True
            self._connection.execute("COMMIT").close()
            return tuple(views)
        except BaseException as failure:
            self._rollback(failure, committing)
            raise
        finally:
            self._active = False

    def close(self) -> None:
        """Close on the original thread after synchronous work completed."""
        if threading.current_thread() is not self._owner:
            raise ValueError("fixture-owner-thread")
        if self._active:
            raise ValueError("fixture-active-close")
        if not self._closed:
            self._connection.close()
            self._closed = True

    def __enter__(self) -> _Fixture:
        self._entry()
        return self

    def __exit__(self, error_type: type[BaseException] | None,
                 error: BaseException | None, traceback: TracebackType | None) -> None:
        try:
            self.close()
        except BaseException:
            if error is None:
                raise
            error.add_note("fixture-close-failed")
