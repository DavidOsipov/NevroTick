"""Finite, same-thread Q-S04 ingestion through schema 1.2.

The synthetic terminal envelopes are preassigned by the fixture producer.
Sequences order handoff and never replace attempt-start or observation time.
The owner retains bounded original identities across one preconfigured producer
handoff in the same SQLite connection and clock context. The fixture models
terminal cohorts in one process. Restart, reset, late updates, scheduler
integration, and durability are outside its scope.
"""

from __future__ import annotations

from contextlib import contextmanager
from dataclasses import dataclass, replace
import hashlib
from itertools import pairwise
from pathlib import Path
import sqlite3
import struct
import threading
from types import TracebackType
from typing import Final, Iterator

import general_fixture as population
import sql_fixture as family
import typed_fixture as boundary


_SCHEMA: Final[tuple[int, int]] = (1, 2)
_MAX_COMMITS: Final[int] = 3
_RECEIPT_LIMIT: Final[int] = 2
_SCHEMA_ROWS: Final[str] = "SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name LIMIT 32"
_META_ROWS: Final[str] = "SELECT * FROM q_meta ORDER BY singleton LIMIT 2"
_FRONTIER_ROWS: Final[str] = "SELECT * FROM producer_frontier ORDER BY singleton LIMIT 2"
_RECEIPT_ROWS: Final[str] = "SELECT * FROM batch_receipt ORDER BY commit_seq LIMIT 3"
_COHORT_ROWS: Final[str] = """SELECT history_id,producer_id,coverage_context_id,
first_input_seq,last_input_seq,last_commit_seq,cohort_start_ns,cohort_end_ns
FROM quality_bucket ORDER BY last_commit_seq LIMIT 4"""
Row = tuple[object, ...]
CohortWindow = tuple[int, int]


@dataclass(frozen=True)
class _Envelope:
    """Unadmitted terminal handoff with original attempt starts and observations."""

    history: bytes
    producer: bytes
    schema: tuple[int, int]
    bucket: int
    coverage_context: int
    transport_context: int
    cohort_start_ns: int
    cohort_end_ns: int
    # Each row is (sequence, fact ID, attempt ID, start, observation, RTT, absence).
    facts: tuple[Row, ...]


@dataclass(frozen=True)
class _Acceptance:
    history: bytes
    producer: bytes
    first: int
    last: int
    batch_id: bytes
    digest: bytes
    commit_seq: int


@dataclass(frozen=True)
class _Batch:
    history: bytes
    producer: bytes
    first: int
    last: int
    batch_id: bytes
    digest: bytes
    facts: frozenset[bytes]
    attempts: frozenset[bytes]
    window: CohortWindow
    bucket: Row  # Commit sequence is supplied only by the transaction owner.
    metric: Row
    absences: tuple[tuple[int, int], ...]


@dataclass(frozen=True)
class _State:
    producer: bytes
    through: int
    commit: int
    receipts: tuple[_Acceptance, ...]
    windows: tuple[CohortWindow, ...]
    fact_count: int


@dataclass(frozen=True)
class _HealthView:
    """One checked cohort with its comparison domain and persistence revision."""

    producer: bytes
    clock_segment: bytes
    window: CohortWindow
    last_commit_seq: int
    family: family._FamilyView


class CommitUncertain(RuntimeError):
    """The fixture owner is unavailable after an uncertain COMMIT."""


def _encoding(value: object) -> bytes:
    """Canonical fixture encoding of bounded checked types, including exact REAL bits."""
    if value is None:
        return b"N"
    if type(value) is int:
        return b"I" + struct.pack(">q", value)
    if type(value) is float:
        return b"F" + struct.pack(">d", value)
    if type(value) is str:
        encoded: bytes = value.encode("utf-8")
        return b"S" + struct.pack(">I", len(encoded)) + encoded
    if type(value) is bytes:
        return b"B" + struct.pack(">I", len(value)) + value
    if type(value) is tuple:
        return b"T" + struct.pack(">I", len(value)) + b"".join(_encoding(item) for item in value)
    raise ValueError("ingestion-canonical-type")


def _batch_id(first: int, last: int) -> bytes:
    return struct.pack(">QQ", first, last)


def _require_disjoint(windows: tuple[CohortWindow, ...]) -> None:
    # Cohort time is independent of the transaction and ingestion order.
    for previous, current in pairwise(sorted(windows)):
        if current[0] < previous[1]:
            raise ValueError("ingestion-overlapping-cohort")


class _Fixture:
    """Own a SQLite connection and its bounded live producer authority."""

    def __init__(self, history: object, producer: object, source: Row,
                 coverage: Row, transport: Row, *, successor: object = None) -> None:
        self._history: bytes = boundary._blob(history, 16)
        self._initial_producer: bytes = boundary._blob(producer, 16)
        self._successor: bytes | None = None if successor is None else boundary._blob(successor, 16)
        if self._successor == self._initial_producer:
            raise ValueError("ingestion-successor-identity")
        self._cutover_commit: int | None = None
        self._coverage: boundary._Context = boundary._context(coverage)
        self._transport: boundary._Context = boundary._context(transport)
        boundary._compatible(self._coverage, self._transport)
        source_seed: tuple[str, Row] = boundary._source_request(source, self._history)
        coverage_seed: tuple[str, Row] = boundary._context_request(coverage, source, ())
        transport_seed: tuple[str, Row] = boundary._context_request(
            transport, source, (self._coverage,))
        self._source: Row = source_seed[1]
        self._contexts: tuple[Row, ...] = tuple(sorted((coverage_seed[1], transport_seed[1])))
        self._owner: threading.Thread = threading.current_thread()
        self._active: bool = False
        self._unusable: bool = False
        self._closed: bool = False
        self._originals: tuple[frozenset[bytes], frozenset[bytes]] = (frozenset(), frozenset())

        with Path(__file__).with_name("schema_ingestion.sql").open("rb") as stream:
            ddl: bytes = stream.read(family._MAX_DDL_BYTES + 1)
        if len(ddl) > family._MAX_DDL_BYTES:
            raise ValueError("ingestion-ddl-bound")
        self._connection: sqlite3.Connection = sqlite3.connect(":memory:", isolation_level=None)
        try:
            self._execute("PRAGMA foreign_keys=ON")
            self._connection.executescript(ddl.decode("utf-8")).close()
            self._schema_rows: tuple[Row, ...] = self._rows(_SCHEMA_ROWS)
            if not self._schema_rows or len(self._schema_rows) >= 32:
                raise ValueError("ingestion-schema-catalog")
            with self._transaction():
                self._execute("INSERT INTO q_meta VALUES (1,?,?,?,0)", (self._history,) + _SCHEMA)
                self._execute("INSERT INTO producer_frontier VALUES (1,?,1,0,NULL,NULL,0)",
                              (self._initial_producer,))
                for statement, values in (source_seed, coverage_seed, transport_seed):
                    self._execute(statement, values)
                self._state(self._cutover_commit)
        except BaseException:
            self._connection.close()
            raise

    def _entry(self) -> None:
        if threading.current_thread() is not self._owner:
            raise ValueError("ingestion-owner-thread")
        if self._closed or self._unusable:
            raise ValueError("ingestion-owner-unavailable")
        if self._active or self._connection.in_transaction:
            raise ValueError("ingestion-nested-transaction")

    def _execute(self, statement: str, parameters: Row = ()) -> None:
        self._connection.execute(statement, parameters).close()

    def _rows(self, statement: str, parameters: Row = ()) -> tuple[Row, ...]:
        cursor: sqlite3.Cursor = self._connection.execute(statement, parameters)
        try:
            return tuple(cursor.fetchall())
        finally:
            cursor.close()

    @contextmanager
    def _transaction(self) -> Iterator[None]:
        self._entry()
        self._active = True
        committing: bool = False
        try:
            self._execute("BEGIN")
            yield
            committing = True
            self._execute("COMMIT")
            if self._connection.in_transaction:
                raise RuntimeError("ingestion-commit-incomplete")
        except BaseException as failure:
            if committing:
                self._unusable = True
            try:
                if self._connection.in_transaction:
                    self._execute("ROLLBACK")
                if self._connection.in_transaction:
                    self._unusable = True
                    failure.add_note("ingestion-rollback-incomplete")
            except sqlite3.Error:
                self._unusable = True
                failure.add_note("ingestion-rollback-failed")
            if committing:
                raise CommitUncertain("ingestion-commit-uncertain") from failure
            raise
        finally:
            self._active = False

    def _state(self, cutover_commit: int | None) -> _State:
        """Check stored lineage against the owner-approved cutover and retained suffix."""
        if (self._rows(_SCHEMA_ROWS) != self._schema_rows
                or self._rows("PRAGMA foreign_keys") != ((1,),)):
            raise ValueError("ingestion-schema-catalog")
        meta: tuple[Row, ...] = self._rows(_META_ROWS)
        if len(meta) != 1 or meta[0][:4] != (1, self._history) + _SCHEMA:
            raise ValueError("ingestion-schema-or-generation")
        if (self._rows(family._READ_SOURCE_SEED) != (self._source,)
                or self._rows(family._READ_CONTEXT_SEEDS) != self._contexts):
            raise ValueError("ingestion-redefined-seed")

        commit: int = boundary._integer(meta[0][4])
        producer: bytes = self._initial_producer
        predecessor_tip: int = commit
        if cutover_commit is not None:
            if self._successor is None or not 1 <= cutover_commit <= commit:
                raise ValueError("ingestion-cutover-state")
            producer = self._successor
            predecessor_tip = cutover_commit
        frontier: tuple[Row, ...] = self._rows(_FRONTIER_ROWS)
        if (commit > _MAX_COMMITS or len(frontier) != 1
                or frontier[0][:3] != (1, producer, 1)):
            raise ValueError("ingestion-frontier")
        through: int = boundary._integer(frontier[0][3])
        rows: tuple[Row, ...] = self._rows(_RECEIPT_ROWS)
        if len(rows) != min(commit, _RECEIPT_LIMIT):
            raise ValueError("ingestion-receipt-count")
        first_commit: int = commit - len(rows) + 1
        receipts: list[_Acceptance] = []
        for index, row in enumerate(rows):
            receipt_producer: bytes = boundary._blob(row[0], 16)
            batch_id: bytes = boundary._blob(row[1], 16)
            first: int = boundary._integer(row[2], 1)
            last: int = boundary._integer(row[3], first)
            digest: bytes = boundary._blob(row[4], 32)
            position: int = boundary._integer(row[5], 1)
            if (batch_id != _batch_id(first, last) or last - first >= boundary._FACT_LIMIT
                    or position != first_commit + index):
                raise ValueError("ingestion-receipt-meaning")
            receipts.append(_Acceptance(self._history, receipt_producer, first, last, batch_id, digest, position))
        expected_tip: Row = (0, None, None, 0)
        if receipts and receipts[-1].producer == producer:
            tip: _Acceptance = receipts[-1]
            expected_tip = (tip.last, tip.batch_id, tip.digest, tip.commit_seq)
        if frontier[0][3:] != expected_tip:
            raise ValueError("ingestion-receipt-frontier")
        windows: tuple[CohortWindow, ...]
        fact_count: int
        windows, fact_count = self._check_cohort_intervals(producer, predecessor_tip, commit, receipts)
        return _State(producer, through, commit, tuple(receipts), windows, fact_count)

    def _check_cohort_intervals(
        self, producer: bytes, predecessor_tip: int, commit: int, receipts: list[_Acceptance],
    ) -> tuple[tuple[CohortWindow, ...], int]:
        rows: tuple[Row, ...] = self._rows(_COHORT_ROWS)
        if len(rows) != commit:
            raise ValueError("ingestion-cohort-count")
        expected_first: int = 1
        fact_count: int = 0
        windows: list[CohortWindow] = []
        for position, row in enumerate(rows, start=1):
            if position == predecessor_tip + 1:
                expected_first = 1
            cohort_producer: bytes = self._initial_producer if position <= predecessor_tip else producer
            last: int = boundary._integer(row[4], expected_first)
            if (row[:4] != (self._history, cohort_producer, self._coverage.identifier, expected_first)
                    or last - expected_first >= boundary._FACT_LIMIT or row[5] != position):
                raise ValueError("ingestion-cohort-interval")
            fact_count += last - expected_first + 1
            expected_first = last + 1
            start: int = boundary._integer(row[6])
            windows.append((start, boundary._integer(row[7], start + 1)))
        for receipt in receipts:
            cohort: Row = rows[receipt.commit_seq - 1]
            if cohort[1] != receipt.producer or cohort[3:5] != (receipt.first, receipt.last):
                raise ValueError("ingestion-cohort-receipt")
        checked: tuple[CohortWindow, ...] = tuple(windows)
        _require_disjoint(checked)
        return checked, fact_count

    def _check_live_custody(self, fact_count: int) -> None:
        # Interruption after SQL COMMIT can prevent live identities from being
        # published. Refuse further use if the two stores no longer agree.
        if any(len(seen) != fact_count for seen in self._originals):
            self._unusable = True
            raise CommitUncertain("ingestion-live-custody-uncertain")

    def _prepare(self, raw: _Envelope) -> _Batch:
        """Derive operation meaning without consulting the persisted frontier."""
        if type(raw) is not _Envelope:
            raise ValueError("ingestion-envelope-type")
        if (type(raw.schema) is not tuple or len(raw.schema) != 2
                or any(type(part) is not int for part in raw.schema) or raw.schema != _SCHEMA):
            raise ValueError("ingestion-unsupported-schema")
        if (boundary._integer(raw.coverage_context, 1) != self._coverage.identifier
                or boundary._integer(raw.transport_context, 1) != self._transport.identifier):
            raise ValueError("ingestion-envelope-context")
        bucket: int = boundary._integer(raw.bucket, 1)
        start: int = boundary._integer(raw.cohort_start_ns)
        end: int = boundary._integer(raw.cohort_end_ns, start + 1)
        if type(raw.facts) is not tuple or not 1 <= len(raw.facts) <= boundary._FACT_LIMIT:
            raise ValueError("ingestion-fact-bound")
        originals: list[population._Fact] = []
        attempts: set[bytes] = set()
        identity_rows: list[Row] = []
        for item in raw.facts:
            if type(item) is not tuple or len(item) != 7:
                raise ValueError("ingestion-fact-shape")
            attempted: int = boundary._integer(item[3], start)
            observed: int = boundary._integer(item[4], attempted)
            attempt: bytes = boundary._blob(item[2], 16)
            if attempted >= end or attempt in attempts:
                raise ValueError("ingestion-cohort-or-duplicate-attempt")
            attempts.add(attempt)
            originals.append(population._fact(item[1], self._transport, item[5], item[6]))
            identity_rows.append((item[0], item[1], attempt, observed))

        first: int = boundary._integer(identity_rows[0][0], 1)
        generation: bytes
        producer: bytes
        batch_id: bytes
        identities: tuple[Row, ...]
        generation, producer, batch_id, identities = boundary._terminal_interval(
            raw.history, raw.producer, first - 1, tuple(identity_rows), frozenset())
        last: int = boundary._integer(identities[-1][0], first)
        metric: Row
        absences: tuple[tuple[int, int], ...]
        metric, absences = population._population(bucket, self._coverage, self._transport, tuple(originals))
        observation: int = max(item[3] for item in identities)
        bucket_row: Row = (generation, bucket, producer, self._coverage.identifier, first, last,
                           start, end, observation, 1)
        # Commit sequence is transaction metadata. The original inputs and all
        # derived operation fields independent of that sequence bind this digest.
        digest: bytes = hashlib.sha256(_encoding((
            "NevroTick Q-S04 fixture", _SCHEMA, 2, 1, generation, producer, first, last, batch_id,
            self._source, self._contexts, raw.facts, bucket_row, metric, absences,
        ))).digest()
        return _Batch(generation, producer, first, last, batch_id, digest,
                      frozenset(fact.identity for fact in originals), frozenset(attempts),
                      (start, end), bucket_row, metric, absences)

    def _read_family(self, bucket: int, commit: int) -> tuple[Row, Row, family._FamilyView] | None:
        """Read one complete family from the already checked transaction snapshot."""
        key: tuple[bytes, int] = (self._history, bucket)
        buckets: tuple[Row, ...] = self._rows(
            "SELECT * FROM quality_bucket WHERE history_id=? AND bucket_id=? LIMIT 2", key)
        metrics: tuple[Row, ...] = self._rows(
            "SELECT * FROM metric_summary WHERE history_id=? AND bucket_id=? LIMIT 2", key)
        if not buckets and not metrics:
            return None
        if len(buckets) != 1 or len(metrics) != 1:
            raise ValueError("ingestion-family-count")
        bucket_row: Row = buckets[0]
        checked: Row = boundary._bucket_request(
            bucket_row + (boundary._GENERAL_PROFILE.schema,), self._coverage, boundary._GENERAL_PROFILE)[1]
        if (checked[:2] != key or checked[10] > commit
                or checked[5] - checked[4] >= boundary._FACT_LIMIT
                or checked[8] is None or checked[8] < checked[6] or checked[9] != 1):
            raise ValueError("ingestion-family-scope")
        metric: Row = metrics[0]
        metric_key: tuple[bytes, int, int, int] = (self._history, bucket, 1, self._transport.identifier)
        absences: tuple[tuple[int, int], ...] = family._absence_values(
            self._rows(family._READ_ABSENCE, metric_key), metric_key)
        # The 1.2 owner verifies its schema above. Only the unchanged
        # representation-2/evaluator-1 semantics go through the 1.1 helper.
        summary: boundary._Advisory = boundary._project(
            metric, self._coverage, self._transport, bucket, absences,
            checked[9], checked[8], boundary._GENERAL_PROFILE.schema, boundary._GENERAL_PROFILE)
        if summary.population != checked[5] - checked[4] + 1:
            raise ValueError("ingestion-family-population")
        return checked, metric, family._FamilyView(metric_key, replace(summary, schema=_SCHEMA), absences)

    def _check_family(self, batch: _Batch, commit: int, snapshot_commit: int) -> None:
        stored: tuple[Row, Row, family._FamilyView] | None = self._read_family(
            boundary._integer(batch.bucket[1], 1), snapshot_commit)
        if (stored is None
                or _encoding((stored[0], stored[1], stored[2].absences))
                != _encoding((batch.bucket + (commit,), batch.metric, batch.absences))):
            raise ValueError("ingestion-family-readback")

    def rotate(self, final: _Envelope, successor: object) -> None:
        """Replace the drained producer after proving its exact terminal tip."""
        self._entry()
        next_producer: bytes = boundary._blob(successor, 16)
        if next_producer != self._successor or self._cutover_commit is not None:
            raise ValueError("ingestion-successor-unavailable")
        batch: _Batch = self._prepare(final)
        with self._transaction():
            state: _State = self._state(self._cutover_commit)
            self._check_live_custody(state.fact_count)
            if (batch.history, batch.producer) != (self._history, state.producer):
                raise ValueError("ingestion-current-owner")
            if not state.receipts:
                raise ValueError("ingestion-rotation-empty")
            if state.commit >= _MAX_COMMITS:
                raise ValueError("ingestion-cohort-capacity")
            tip: _Acceptance = state.receipts[-1]
            if (batch.batch_id, batch.digest) != (tip.batch_id, tip.digest):
                raise ValueError("ingestion-rotation-tip")
            self._check_family(batch, tip.commit_seq, state.commit)
            self._execute("UPDATE producer_frontier SET producer_id=?,committed_through_seq=0,"
                          "last_batch_id=NULL,last_batch_digest=NULL,last_commit_seq=0 WHERE singleton=1",
                          (next_producer,))
            updated: _State = self._state(state.commit)
            if updated != replace(state, producer=next_producer, through=0):
                raise ValueError("ingestion-rotation-readback")
            self._check_family(batch, tip.commit_seq, updated.commit)
        self._cutover_commit = state.commit

    def submit(self, raw: _Envelope) -> _Acceptance:
        """Apply a fresh adjacent interval or reconcile its exact retained receipt."""
        self._entry()
        batch: _Batch = self._prepare(raw)
        with self._transaction():
            state: _State = self._state(self._cutover_commit)
            self._check_live_custody(state.fact_count)
            if (batch.history, batch.producer) != (self._history, state.producer):
                raise ValueError("ingestion-current-owner")
            for receipt in state.receipts:
                if (receipt.producer, receipt.batch_id) == (batch.producer, batch.batch_id):
                    if receipt.digest != batch.digest:
                        raise ValueError("ingestion-conflicting-batch")
                    self._check_family(batch, receipt.commit_seq, state.commit)
                    return receipt
            if batch.first <= state.through:
                raise ValueError("ingestion-reconciliation-unavailable")
            if batch.first != state.through + 1:
                raise ValueError("ingestion-sequence-gap")
            previous_facts: frozenset[bytes]
            previous_attempts: frozenset[bytes]
            previous_facts, previous_attempts = self._originals
            if batch.facts & previous_facts or batch.attempts & previous_attempts:
                raise ValueError("ingestion-previous-original")
            if state.commit >= _MAX_COMMITS:
                raise ValueError("ingestion-cohort-capacity")
            _require_disjoint(state.windows + (batch.window,))

            next_commit: int = state.commit + 1
            originals: tuple[frozenset[bytes], frozenset[bytes]] = (
                previous_facts | batch.facts, previous_attempts | batch.attempts)

            self._execute(*boundary._bucket_request(
                batch.bucket + (next_commit, boundary._GENERAL_PROFILE.schema),
                self._coverage, boundary._GENERAL_PROFILE))
            self._execute(boundary._INSERT_METRIC, batch.metric)
            for absence in batch.absences:
                self._execute(family._INSERT_ABSENCE, batch.metric[:4] + absence)
            self._execute("INSERT INTO batch_receipt VALUES (?,?,?,?,?,?)",
                          (batch.producer, batch.batch_id, batch.first, batch.last, batch.digest, next_commit))
            self._execute("UPDATE producer_frontier SET committed_through_seq=?,last_batch_id=?,"
                          "last_batch_digest=?,last_commit_seq=? WHERE singleton=1",
                          (batch.last, batch.batch_id, batch.digest, next_commit))
            self._execute("UPDATE q_meta SET last_commit_seq=? WHERE singleton=1", (next_commit,))
            self._execute("DELETE FROM batch_receipt WHERE commit_seq<=?", (next_commit - _RECEIPT_LIMIT,))
            updated: _State = self._state(self._cutover_commit)
            accepted: _Acceptance = updated.receipts[-1]
            if (updated.through, updated.commit, accepted) != (batch.last, next_commit, _Acceptance(
                    self._history, state.producer, batch.first, batch.last, batch.batch_id,
                    batch.digest, next_commit)):
                raise ValueError("ingestion-acceptance-readback")
            self._check_family(batch, next_commit, updated.commit)
        self._originals = originals
        return accepted

    def read_family(self, history: object, context: object, bucket: object) -> family._FamilyView | None:
        with self._transaction():
            state: _State = self._state(self._cutover_commit)
            self._check_live_custody(state.fact_count)
            if (boundary._blob(history, 16), boundary._integer(context, 1)) != (
                    self._history, self._transport.identifier):
                raise ValueError("ingestion-query-generation-or-context")
            projection: tuple[Row, Row, family._FamilyView] | None = self._read_family(
                boundary._integer(bucket, 1), state.commit)
        return None if projection is None else projection[2]

    def read_latest_health(
        self, history: object, producer: object, context: object,
        clock_segment: object, window_width_ns: object,
    ) -> _HealthView | None:
        """Read the newest original cohort within one current comparison domain.

        An empty domain has no projection. Invalid, retired or inconsistent
        input refuses. No mapping to a current age or effect authority is made.
        """
        generation: bytes = boundary._blob(history, 16)
        incarnation: bytes = boundary._blob(producer, 16)
        transport: int = boundary._integer(context, 1)
        segment: bytes = boundary._blob(clock_segment, 16)
        width: int = boundary._integer(window_width_ns, 1)
        with self._transaction():
            state: _State = self._state(self._cutover_commit)
            self._check_live_custody(state.fact_count)
            if (generation, incarnation, transport, segment) != (
                    self._history, state.producer, self._transport.identifier, self._transport.segment):
                raise ValueError("ingestion-health-domain")
            # _state bounds the complete table and admits the window endpoints
            # for this snapshot. Their difference is a positive exact i64.
            newest: tuple[Row, ...] = self._rows(
                "SELECT bucket_id FROM quality_bucket "
                "WHERE history_id=? AND producer_id=? AND coverage_context_id=? "
                "AND cohort_end_ns - cohort_start_ns = ? "
                "ORDER BY cohort_start_ns DESC LIMIT 1",
                (generation, incarnation, self._coverage.identifier, width),
            )
            if not newest:
                return None
            bucket: int = boundary._integer(newest[0][0], 1)
            stored: tuple[Row, Row, family._FamilyView] | None = self._read_family(bucket, state.commit)
            if stored is None:
                raise ValueError("ingestion-health-family")
            row: Row = stored[0]
            window: CohortWindow = (boundary._integer(row[6]), boundary._integer(row[7]))
            revision: int = boundary._integer(row[10], 1)
            return _HealthView(incarnation, segment, window, revision, stored[2])

    def read_compatible_windows(
        self, history: object, producer: object, context: object, clock_segment: object,
        window_width_ns: object, start_ns: object, end_ns: object, *, limit: object,
    ) -> tuple[_HealthView, ...]:
        """Read complete cohorts oldest-first within one current elapsed domain.

        A partially intersecting or differently sized cohort refuses the request.
        Missing cohorts leave gaps. Exceeding the row limit refuses the whole read.
        """
        generation: bytes = boundary._blob(history, 16)
        incarnation: bytes = boundary._blob(producer, 16)
        transport: int = boundary._integer(context, 1)
        segment: bytes = boundary._blob(clock_segment, 16)
        width: int = boundary._integer(window_width_ns, 1)
        start: int = boundary._integer(start_ns)
        end: int = boundary._integer(end_ns, start + 1)
        maximum: int = boundary._integer(limit, 1)
        if maximum > _MAX_COMMITS:
            raise ValueError("ingestion-comparison-limit")
        with self._transaction():
            state: _State = self._state(self._cutover_commit)
            self._check_live_custody(state.fact_count)
            if (generation, incarnation, transport, segment) != (
                    self._history, state.producer, self._transport.identifier, self._transport.segment):
                raise ValueError("ingestion-comparison-domain")
            # _state has checked the bounded lineage and disjointness of every cohort.
            selected: tuple[Row, ...] = self._rows(
                "SELECT bucket_id FROM quality_bucket "
                "WHERE history_id=? AND producer_id=? AND coverage_context_id=? "
                "AND cohort_start_ns < ? AND cohort_end_ns > ? "
                "ORDER BY cohort_start_ns LIMIT ?",
                (generation, incarnation, self._coverage.identifier, end, start, maximum + 1),
            )
            if len(selected) > maximum:
                raise ValueError("ingestion-comparison-limit")
            results: list[_HealthView] = []
            for (bucket,) in selected:
                stored: tuple[Row, Row, family._FamilyView] | None = self._read_family(
                    boundary._integer(bucket, 1), state.commit)
                if stored is None:
                    raise ValueError("ingestion-comparison-family")
                row: Row = stored[0]
                window: CohortWindow = (boundary._integer(row[6]), boundary._integer(row[7]))
                if window[0] < start or window[1] > end or window[1] - window[0] != width:
                    raise ValueError("ingestion-comparison-window")
                revision: int = boundary._integer(row[10], 1)
                results.append(_HealthView(incarnation, segment, window, revision, stored[2]))
            return tuple(results)

    def close(self) -> None:
        if threading.current_thread() is not self._owner:
            raise ValueError("ingestion-owner-thread")
        if self._active:
            raise ValueError("ingestion-active-close")
        if not self._closed:
            self._connection.close()
            self._closed = True

    def __enter__(self) -> _Fixture:
        self._entry()
        return self

    def __exit__(self, error_type: type[BaseException] | None,
                 error: BaseException | None, traceback: TracebackType | None) -> None:
        self.close()
