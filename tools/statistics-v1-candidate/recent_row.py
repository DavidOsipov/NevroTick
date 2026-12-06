"""One-row Q-S01 typed SQLite fixture; not a product writer or storage ABI.

The fixture caller prepares a same-thread in-memory database from the candidate
DDL and selects one history identity. The adapter checks the row and its direct
parents, reads it back in the same transaction, and returns it after commit.
Complete schema admission, producer authority, cohort accounting, file
protection, durability, retention and the complete-family budget remain open.
"""

from collections.abc import Callable
from dataclasses import dataclass, replace
import sqlite3
from typing import TypeVar

from registry import (
    Absence,
    ClockKind,
    I64_MAX,
    Metric,
    RecentValue,
    SCHEMA_MARKER,
    checked_code,
)


_Result = TypeVar("_Result")

_INSERT = """INSERT INTO recent_observation (
    history_id, producer_id, observation_id, attempt_id, bucket_id,
    window_epoch_id, window_index, metric_id, metric_context_id, observed_ns,
    clock_segment_id, clock_kind, value_ns, absence_reason, input_seq,
    recorded_commit_seq
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"""

_SELECT = """SELECT history_id, producer_id, observation_id, attempt_id,
    bucket_id, window_epoch_id, window_index, metric_id, metric_context_id,
    observed_ns, clock_segment_id, clock_kind, value_ns, absence_reason,
    input_seq, recorded_commit_seq
FROM recent_observation
WHERE history_id = ? AND producer_id = ? AND observation_id = ? AND metric_id = ?"""

_BUCKET = """SELECT producer_id, clock_segment_id, clock_kind
FROM quality_bucket WHERE history_id = ? AND bucket_id = ?"""

_WINDOW = """SELECT clock_segment_id, clock_kind FROM aggregation_window
WHERE history_id = ? AND window_epoch_id = ? AND window_index = ?
  AND metric_id = ? AND metric_context_id = ?"""


def _identity(value: object) -> bytes:
    if type(value) is not bytes or len(value) != 16:
        raise ValueError("expected exact 16-byte identity")
    return value


def _integer(value: object, minimum: int) -> int:
    if type(value) is not int or not minimum <= value <= I64_MAX:
        raise ValueError("expected exact bounded integer")
    return value


@dataclass(frozen=True, slots=True)
class RecentObservation:
    """Checked structural row; its identities grant no current authority."""

    history_id: bytes
    producer_id: bytes
    observation_id: bytes
    attempt_id: bytes
    bucket_id: int
    window_epoch_id: bytes
    window_index: int
    metric_context_id: int
    observed_ns: int
    clock_segment_id: bytes
    clock_kind: ClockKind
    value: RecentValue
    input_seq: int
    recorded_commit_seq: int

    def __post_init__(self) -> None:
        for identity in (
            self.history_id, self.producer_id, self.observation_id,
            self.attempt_id, self.window_epoch_id, self.clock_segment_id,
        ):
            _identity(identity)
        _integer(self.bucket_id, 1)
        _integer(self.window_index, 0)
        _integer(self.metric_context_id, 1)
        _integer(self.observed_ns, 0)
        _integer(self.input_seq, 1)
        _integer(self.recorded_commit_seq, 1)
        if type(self.clock_kind) is not ClockKind or type(self.value) is not RecentValue:
            raise ValueError("invalid observation domain type")

    def sql_values(self) -> tuple[object, ...]:
        """Return the fixed SQL column order from this checked immutable row."""
        return (
            self.history_id, self.producer_id, self.observation_id,
            self.attempt_id, self.bucket_id, self.window_epoch_id,
            self.window_index, int(self.value.metric), self.metric_context_id,
            self.observed_ns, self.clock_segment_id, int(self.clock_kind),
            self.value.value_ns,
            None if self.value.absence is None else int(self.value.absence),
            self.input_seq, self.recorded_commit_seq,
        )


def _decode(raw: tuple[object, ...]) -> RecentObservation:
    if len(raw) != 16:
        raise ValueError("invalid stored observation width")
    (
        history_id, producer_id, observation_id, attempt_id, bucket_id,
        window_epoch_id, window_index, metric_code, metric_context_id,
        observed_ns, clock_segment_id, clock_code, value_ns, absence_code,
        input_seq, recorded_commit_seq,
    ) = raw
    metric = checked_code("recent_observation", "metric_id", metric_code)
    clock_kind = checked_code("recent_observation", "clock_kind", clock_code)
    absence = checked_code("recent_observation", "absence_reason", absence_code)
    if type(metric) is not Metric or type(clock_kind) is not ClockKind:
        raise ValueError("invalid stored observation code")
    if absence is not None and type(absence) is not Absence:
        raise ValueError("invalid stored absence code")
    return RecentObservation(
        history_id=_identity(history_id),
        producer_id=_identity(producer_id),
        observation_id=_identity(observation_id),
        attempt_id=_identity(attempt_id),
        bucket_id=_integer(bucket_id, 1),
        window_epoch_id=_identity(window_epoch_id),
        window_index=_integer(window_index, 0),
        metric_context_id=_integer(metric_context_id, 1),
        observed_ns=_integer(observed_ns, 0),
        clock_segment_id=_identity(clock_segment_id),
        clock_kind=clock_kind,
        value=RecentValue(metric, value_ns, absence),
        input_seq=_integer(input_seq, 1),
        recorded_commit_seq=_integer(recorded_commit_seq, 1),
    )


def _check_parents(db: sqlite3.Connection, row: RecentObservation) -> None:
    """Bind the row to its two named parents in the same SQL snapshot."""
    bucket = db.execute(_BUCKET, (row.history_id, row.bucket_id)).fetchone()
    if bucket != (row.producer_id, row.clock_segment_id, int(row.clock_kind)):
        raise ValueError("observation-bucket-binding")
    window = db.execute(
        _WINDOW,
        (row.history_id, row.window_epoch_id, row.window_index,
         int(row.value.metric), row.metric_context_id),
    ).fetchone()
    if window != (row.clock_segment_id, int(row.clock_kind)):
        raise ValueError("observation-window-binding")


def _snapshot(row: RecentObservation, history_id: bytes) -> RecentObservation:
    """Copy the supplied row into a fresh checked value for one history."""
    if type(row) is not RecentObservation or type(row.value) is not RecentValue:
        raise ValueError("observation-generation-or-type-mismatch")
    # A caller can use object.__setattr__ even on a frozen dataclass. Rebuild
    # the nested value and row before using their fields for SQL.
    value = RecentValue(row.value.metric, row.value.value_ns, row.value.absence)
    checked = replace(row, value=value)
    if checked.history_id != history_id:
        raise ValueError("observation-generation-or-type-mismatch")
    return checked


def read_recent_in_transaction(
    db: sqlite3.Connection, history_id: bytes, producer_id: bytes,
    observation_id: bytes, metric: Metric, commit_ceiling: int,
) -> RecentObservation:
    """Read and check a row within the caller's admitted transaction."""
    if not db.in_transaction:
        raise ValueError("observation-transaction-required")
    history = _identity(history_id)
    producer = _identity(producer_id)
    observation = _identity(observation_id)
    ceiling = _integer(commit_ceiling, 0)
    if type(metric) is not Metric:
        raise ValueError("invalid metric type")
    raw = db.execute(_SELECT, (history, producer, observation, int(metric))).fetchone()
    if type(raw) is not tuple:
        raise ValueError("observation-unavailable")
    result = _decode(raw)
    if (result.history_id, result.producer_id, result.observation_id, result.value.metric) != (
        history, producer, observation, metric
    ) or result.recorded_commit_seq > ceiling:
        raise ValueError("observation-generation-or-commit-mismatch")
    _check_parents(db, result)
    return result


def _write_checked(
    db: sqlite3.Connection, row: RecentObservation, commit_ceiling: int,
) -> RecentObservation:
    """Insert one checked snapshot and verify the pending stored row."""
    if not db.in_transaction:
        raise ValueError("observation-transaction-required")
    if row.recorded_commit_seq > commit_ceiling:
        raise ValueError("observation-commit-unavailable")
    _check_parents(db, row)
    db.execute(_INSERT, row.sql_values())
    stored = read_recent_in_transaction(
        db, row.history_id, row.producer_id, row.observation_id, row.value.metric,
        commit_ceiling,
    )
    if stored != row:
        raise ValueError("observation-readback-mismatch")
    return stored


def write_recent_in_transaction(
    db: sqlite3.Connection, row: RecentObservation, history_id: bytes,
    commit_ceiling: int,
) -> RecentObservation:
    """Insert and check a pending row. The transaction owner controls publication."""
    checked = _snapshot(row, _identity(history_id))
    return _write_checked(db, checked, _integer(commit_ceiling, 0))


class RecentRowFixture:
    """Serialized one-row fixture, with no production connection or path API."""

    def __init__(self, db: sqlite3.Connection, history_id: bytes) -> None:
        self._db = db
        self._history_id = _identity(history_id)
        self._unusable = False

    def _preflight(self) -> None:
        if self._unusable:
            raise ValueError("fixture-unusable")
        if self._db.in_transaction:
            raise ValueError("fixture-transaction-active")
        if self._db.row_factory is not None:
            raise ValueError("fixture-row-factory-unsupported")
        if self._db.execute("PRAGMA database_list").fetchall() != [(0, "main", "")]:
            raise ValueError("fixture-memory-only")
        if self._db.execute("PRAGMA foreign_keys").fetchone() != (1,):
            raise ValueError("fixture-foreign-keys-unavailable")

    def _admit_meta(self) -> int:
        meta = self._db.execute(
            "SELECT history_id, schema_major, schema_minor, last_commit_seq "
            "FROM q_meta WHERE singleton = 1"
        ).fetchone()
        if meta is None or type(meta) is not tuple or len(meta) != 4:
            raise ValueError("fixture-meta-unavailable")
        history_id, major, minor, last_commit_seq = meta
        if (
            history_id != self._history_id
            or type(history_id) is not bytes
            or type(major) is not int
            or type(minor) is not int
            or (major, minor) != SCHEMA_MARKER
        ):
            raise ValueError("fixture-generation-or-version-mismatch")
        return _integer(last_commit_seq, 0)

    def _transaction(self, action: Callable[[int], _Result]) -> _Result:
        self._preflight()
        self._db.execute("BEGIN")
        try:
            last_commit_seq = self._admit_meta()
            result = action(last_commit_seq)
            if self._admit_meta() != last_commit_seq:
                raise ValueError("fixture-meta-changed")
        except BaseException as primary:
            try:
                self._db.execute("ROLLBACK")
            except BaseException:
                self._unusable = True
                primary.add_note("fixture-rollback-failed")
            raise
        try:
            self._db.execute("COMMIT")
        except BaseException as primary:
            self._unusable = True
            try:
                self._db.execute("ROLLBACK")
            except BaseException:
                primary.add_note("fixture-rollback-failed")
            raise
        return result

    def read_one(
        self, producer_id: bytes, observation_id: bytes, metric: Metric,
    ) -> RecentObservation:
        """Read one typed row and check its direct parents in the same transaction."""
        _identity(producer_id)
        _identity(observation_id)
        if type(metric) is not Metric:
            raise ValueError("invalid metric type")
        return self._transaction(
            lambda last_commit_seq: read_recent_in_transaction(
                self._db, self._history_id, producer_id, observation_id, metric,
                last_commit_seq,
            )
        )

    def write_and_read_one(self, row: RecentObservation) -> RecentObservation:
        """Insert and verify exact stored meaning before one commit/publication."""
        checked = _snapshot(row, self._history_id)
        return self._transaction(
            lambda last_commit_seq: _write_checked(self._db, checked, last_commit_seq)
        )
