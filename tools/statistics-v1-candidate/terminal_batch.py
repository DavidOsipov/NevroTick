"""Q-S02/Q-S04/Q-S05/Q-S09 in-memory fixture for two ordinary NTP RTT cohorts.

The fixture admits a single producer, successful sent attempts, peer timeouts
and known cancellation positions, and six retained attempts. Each round stays
within one attempt-start cohort. Its finite profile exercises writes, one final
window seal and checked reads of the committed populations.
"""

from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass, field
from fractions import Fraction
from hashlib import sha256
import sqlite3
from struct import pack
from threading import Thread, current_thread
from typing import Literal

from connection import _open_candidate
from recent_row import (
    RecentObservation,
    read_recent_in_transaction,
    write_recent_in_transaction,
)
from registry import (
    FINAL_WINDOW_NS, I64_MAX, SCHEMA_MARKER,
    Absence, ClockKind, EventKind, EventReason, MedianPair, Metric, Outcome, RecentValue,
    Reconstruction, RecordCoverage, Stage, ValueState, WindowState,
)


_MAX_ATTEMPTS = 6
_MAX_ASSESSMENTS = 2
_MAX_INPUTS = _MAX_ATTEMPTS + _MAX_ASSESSMENTS
_MAX_BATCH = 2
_RECEIPTS = 2
_COHORT_END_NS = 100
_MAX_COHORTS = 2
_FIXTURE_CLOSE_NS = FINAL_WINDOW_NS + 10
_COMPATIBILITY_REVISION = 1
_EVALUATOR_REVISION = 1
_SEGMENT = b"s" * 16
_WINDOW = b"w" * 16
EventKey = tuple[int, bytes, int]


def _identity(value: object) -> bytes:
    if type(value) is not bytes or len(value) != 16:
        raise ValueError("terminal-identity")
    return value


def _integer(value: object, minimum: int, maximum: int) -> int:
    if type(value) is not int or not minimum <= value <= maximum:
        raise ValueError("terminal-integer")
    return value


def _cohort_index(started_ns: int) -> int:
    """The fixture's two disjoint attempt-start cohorts, never completion order."""
    return started_ns // _COHORT_END_NS


@dataclass(frozen=True, slots=True)
class TerminalAttempt:
    """Original known logical terminal outcomes; no native-completion claim."""

    observation_id: bytes
    attempt_id: bytes
    started_ns: int
    completed_ns: int
    outcome: Outcome
    rtt_ns: int | None

    def __post_init__(self) -> None:
        _identity(self.observation_id)
        _identity(self.attempt_id)
        _integer(self.started_ns, 0, _MAX_COHORTS * _COHORT_END_NS - 1)
        _integer(self.completed_ns, self.started_ns, FINAL_WINDOW_NS - 1)
        if type(self.outcome) is not Outcome:
            raise ValueError("terminal-outcome")
        if self.outcome is Outcome.SUCCESS:
            _integer(self.rtt_ns, 0, self.completed_ns - self.started_ns)
        elif (self.outcome not in (
            Outcome.PEER_TIMEOUT, Outcome.BEFORE_SEND_CANCELLED, Outcome.AFTER_SEND_CANCELLED
        ) or self.rtt_ns is not None):
            raise ValueError("terminal-outcome")

    def value(self) -> RecentValue:
        absence = Absence.NOT_PRODUCED if self.outcome is not Outcome.SUCCESS else None
        return RecentValue(Metric.RTT_NS, self.rtt_ns, absence)


@dataclass(frozen=True, slots=True)
class TerminalBatch:
    """The fixture producer's terminal round, with its assigned input interval."""

    history_id: bytes
    producer_id: bytes
    round_id: bytes
    first_input_seq: int
    attempts: tuple[TerminalAttempt, ...]

    def __post_init__(self) -> None:
        _identity(self.history_id)
        _identity(self.producer_id)
        _identity(self.round_id)
        if type(self.attempts) is not tuple or not 1 <= len(self.attempts) <= _MAX_BATCH:
            raise ValueError("terminal-batch-size")
        _integer(self.first_input_seq, 1, I64_MAX - len(self.attempts) + 1)
        if any(type(attempt) is not TerminalAttempt for attempt in self.attempts):
            raise ValueError("terminal-attempt-type")
        for attempt in self.attempts:
            attempt.__post_init__()
        if len({_cohort_index(attempt.started_ns) for attempt in self.attempts}) != 1:
            raise ValueError("terminal-round-cohort")
        for identities in (
            {_identity(attempt.attempt_id) for attempt in self.attempts},
            {_identity(attempt.observation_id) for attempt in self.attempts},
        ):
            if len(identities) != len(self.attempts):
                raise ValueError("terminal-duplicate-original")


@dataclass(frozen=True, slots=True)
class LateAssessment:
    """One fixture-only insufficient-evidence fact about an issued round."""

    history_id: bytes
    producer_id: bytes
    assessment_id: bytes
    round_id: bytes
    input_seq: int
    event_ns: int
    basis_first_seq: int
    basis_last_seq: int

    def __post_init__(self) -> None:
        for identity in (self.history_id, self.producer_id, self.assessment_id, self.round_id):
            _identity(identity)
        _integer(self.input_seq, 1, _MAX_INPUTS)
        _integer(self.event_ns, 0, FINAL_WINDOW_NS - 1)
        _integer(self.basis_first_seq, 1, _MAX_INPUTS)
        _integer(self.basis_last_seq, self.basis_first_seq, _MAX_INPUTS)


@dataclass(frozen=True, slots=True)
class Acceptance:
    """Exact retained reconciliation record returned after SQLite COMMIT."""

    history_id: bytes
    producer_id: bytes
    batch_id: bytes
    first_input_seq: int
    last_input_seq: int
    content_digest: bytes
    commit_seq: int


@dataclass(frozen=True, slots=True)
class WindowSeal:
    """The fixture window's cutoff and exact median endpoints after COMMIT."""

    cutoff_input_seq: int
    commit_seq: int
    median: MedianPair | None


@dataclass(frozen=True, slots=True)
class _State:
    commit: int
    tip: Acceptance | None
    sealed: bool

    @property
    def input_commit(self) -> int:
        return 0 if self.tip is None else self.tip.commit_seq

    @property
    def through(self) -> int:
        return 0 if self.tip is None else self.tip.last_input_seq


@dataclass(frozen=True, slots=True)
class _CommitFrontier:
    """Owner-known input and publication commits within this live fixture."""

    input_commit: int
    commit: int


@dataclass(frozen=True, slots=True)
class RttMoments:
    """RTT extrema and moments centered on the exact minimum in nanoseconds."""

    minimum_ns: int
    maximum_ns: int
    mean_delta_ns: float
    m2_ns2: float


@dataclass(frozen=True, slots=True)
class RttWindowView:
    """One committed RTT population, with its original bounds and coverage."""

    history_id: bytes
    producer_id: bytes
    window_epoch_id: bytes
    clock_segment_id: bytes
    clock_kind: ClockKind
    schema_version: tuple[int, int]
    compatibility_revision: int
    evaluator_revision: int
    state: Literal[WindowState.OPEN, WindowState.SEALED]
    start_ns: int
    end_ns: int
    coverage: RecordCoverage
    through_input_seq: int
    input_commit_seq: int
    commit_seq: int
    population_count: int
    valid_count: int
    selection_assessed: int
    moments: RttMoments | None
    median: MedianPair | None


@dataclass(frozen=True, slots=True)
class LastKnownUsableRtt:
    """One original usable RTT in the checked comparison domain, with unknown age."""

    observation: RecentObservation
    age_ns: None = field(init=False, default=None)


@dataclass(frozen=True, slots=True)
class LatestHealth:
    """One advisory original cohort in this fixture's exact comparison domain."""

    history_id: bytes
    producer_id: bytes
    coverage_context_id: int
    bucket_id: int
    clock_segment_id: bytes
    clock_kind: ClockKind
    window_index: int
    window_width_ns: int
    cohort_start_ns: int
    cohort_end_ns: int
    first_input_seq: int
    last_input_seq: int
    first_observation_ns: int | None
    last_observation_ns: int | None
    last_usable_ns: int | None
    last_completion_ns: int
    population_count: int
    valid_count: int
    value_state: ValueState
    moments: RttMoments | None
    coverage: RecordCoverage
    selection_assessed: int
    created_commit_seq: int
    last_commit_seq: int
    age_ns: None = None
    last_known_usable_rtt: LastKnownUsableRtt | None = None


@dataclass(frozen=True, slots=True)
class RecentExplanation:
    """One checked summary event; its age has no qualified time mapping."""

    history_id: bytes
    producer_id: bytes
    event_seq: int
    context_id: int
    bucket_id: int
    kind: EventKind
    reason: EventReason
    event_ns: int
    clock_segment_id: bytes
    clock_kind: ClockKind
    recorded_commit_seq: int
    evaluated_commit_seq: int
    basis_first_seq: int
    basis_last_seq: int
    known_basis_count: int
    reconstruction: Reconstruction
    age_ns: None = None

    def key(self) -> EventKey:
        return self.recorded_commit_seq, self.producer_id, self.event_seq


@dataclass(frozen=True, slots=True)
class _EventCursor:
    """Seek with one owner-issued key proof in a fixed committed query scope."""

    history_id: bytes
    context_id: int
    clock_segment_id: bytes
    commit_seq: int
    key: EventKey
    _proof: object = field(repr=False)


@dataclass(frozen=True, slots=True)
class RecentExplanationPage:
    events: tuple[RecentExplanation, ...]
    next_cursor: _EventCursor | None


@dataclass(frozen=True, slots=True)
class _Population:
    """Checked RTT population for a short cohort or the complete final window."""

    first_commit: int
    last_input_seq: int
    amount: int
    sent: int
    present: int
    first_observed_ns: int
    last_observed_ns: int
    last_usable_ns: int | None
    completed_ns: int
    moments: RttMoments | None
    stages: tuple[tuple[int, int, int], ...]

    @property
    def missing(self) -> int:
        return self.amount - self.present

    @property
    def value_state(self) -> ValueState:
        return ValueState.NO_VALID_VALUES if self.moments is None else ValueState.AVAILABLE

    def metric_fields(self) -> tuple[int | None, int | None, int | None, float | None, float | None]:
        moments: RttMoments | None = self.moments
        if moments is None:
            return None, None, None, None, None
        return (moments.minimum_ns, moments.maximum_ns, moments.minimum_ns,
                moments.mean_delta_ns, moments.m2_ns2)


@dataclass(frozen=True, slots=True)
class _CohortProjection:
    index: int
    first_input_seq: int
    last_input_seq: int
    last_commit_seq: int
    selection_assessed: int
    population: _Population

    @property
    def bucket_id(self) -> int:
        return self.index + 1


class CommitUncertain(RuntimeError):
    """No further operation is admitted on the owner after a COMMIT error."""


def _snapshot(batch: TerminalBatch) -> TerminalBatch:
    if type(batch) is not TerminalBatch:
        raise ValueError("terminal-batch-type")
    batch.__post_init__()
    # A frozen Python dataclass can still be modified through object.__setattr__.
    attempts = tuple(
        TerminalAttempt(
            attempt.observation_id, attempt.attempt_id, attempt.started_ns,
            attempt.completed_ns, attempt.outcome, attempt.rtt_ns,
        )
        for attempt in batch.attempts
    )
    return TerminalBatch(
        batch.history_id, batch.producer_id, batch.round_id, batch.first_input_seq, attempts
    )


def _snapshot_assessment(assessment: LateAssessment) -> LateAssessment:
    if type(assessment) is not LateAssessment:
        raise ValueError("terminal-assessment-type")
    assessment.__post_init__()
    return LateAssessment(
        assessment.history_id, assessment.producer_id, assessment.assessment_id,
        assessment.round_id, assessment.input_seq, assessment.event_ns,
        assessment.basis_first_seq, assessment.basis_last_seq,
    )


def _batch_identity(batch: TerminalBatch) -> tuple[bytes, bytes]:
    last = batch.first_input_seq + len(batch.attempts) - 1
    batch_id = pack(">QQ", batch.first_input_seq, last)
    digest = sha256(
        b"NevroTick V1 fixture terminal NTP RTT\x00"
        + pack(">II", *SCHEMA_MARKER)
        + batch.history_id + batch.producer_id + batch.round_id + batch_id
    )
    for attempt in batch.attempts:
        digest.update(attempt.observation_id + attempt.attempt_id)
        digest.update(pack(">QQB", attempt.started_ns, attempt.completed_ns, int(attempt.outcome)))
        if attempt.rtt_ns is not None:
            digest.update(pack(">q", attempt.rtt_ns))
    return batch_id, digest.digest()


def _assessment_identity(assessment: LateAssessment) -> tuple[bytes, bytes]:
    batch_id: bytes = pack(">QQ", assessment.input_seq, assessment.input_seq)
    digest: bytes = sha256(
        b"NevroTick V1 fixture insufficient-evidence assessment\x00"
        + pack(">II", *SCHEMA_MARKER)
        + assessment.history_id + assessment.producer_id + assessment.assessment_id
        + assessment.round_id + batch_id
        + pack(">QQQ", assessment.event_ns, assessment.basis_first_seq,
               assessment.basis_last_seq)
        + pack(">BB", int(EventKind.ASSESSMENT_SUMMARY),
               int(EventReason.INSUFFICIENT_EVIDENCE))
    ).digest()
    return batch_id, digest


def _fact_identity(fact: TerminalBatch | LateAssessment) -> tuple[bytes, bytes]:
    if type(fact) is TerminalBatch:
        return _batch_identity(fact)
    return _assessment_identity(fact)


def _stage_path(outcome: Outcome) -> tuple[tuple[Stage, Outcome], ...]:
    """Give each known logical terminal its exact reached-stage truth."""
    prefix: tuple[tuple[Stage, Outcome], ...] = (
        (Stage.SCHEDULED, Outcome.SUCCESS), (Stage.ADMITTED, Outcome.SUCCESS)
    )
    if outcome is Outcome.SUCCESS:
        suffix: tuple[tuple[Stage, Outcome], ...] = (
            (Stage.SENT, Outcome.SUCCESS), (Stage.RECEIVED, Outcome.SUCCESS),
            (Stage.PARSED, Outcome.SUCCESS), (Stage.PROTOCOL_CHECKED, Outcome.SUCCESS),
            (Stage.ESTIMATOR_CHECKED, Outcome.NOT_RUN),
        )
    elif outcome is Outcome.PEER_TIMEOUT:
        suffix = (
            (Stage.SENT, Outcome.SUCCESS), (Stage.RECEIVED, Outcome.PEER_TIMEOUT),
            (Stage.PARSED, Outcome.NOT_REACHED), (Stage.PROTOCOL_CHECKED, Outcome.NOT_REACHED),
            (Stage.ESTIMATOR_CHECKED, Outcome.NOT_REACHED),
        )
    elif outcome is Outcome.BEFORE_SEND_CANCELLED:
        suffix = (
            (Stage.SENT, Outcome.BEFORE_SEND_CANCELLED), (Stage.RECEIVED, Outcome.NOT_REACHED),
            (Stage.PARSED, Outcome.NOT_REACHED), (Stage.PROTOCOL_CHECKED, Outcome.NOT_REACHED),
            (Stage.ESTIMATOR_CHECKED, Outcome.NOT_REACHED),
        )
    elif outcome is Outcome.AFTER_SEND_CANCELLED:
        suffix = (
            (Stage.SENT, Outcome.SUCCESS), (Stage.RECEIVED, Outcome.AFTER_SEND_CANCELLED),
            (Stage.PARSED, Outcome.NOT_REACHED), (Stage.PROTOCOL_CHECKED, Outcome.NOT_REACHED),
            (Stage.ESTIMATOR_CHECKED, Outcome.NOT_REACHED),
        )
    else:
        raise ValueError("terminal-outcome")
    return prefix + suffix


def _project(
    rows: tuple[RecentObservation, ...], originals: tuple[TerminalBatch, ...],
) -> _Population:
    """Derive stage and RTT populations from the same original bounded inputs."""
    amount: int = len(rows)
    if not 1 <= amount <= _MAX_ATTEMPTS:
        raise ValueError("terminal-retained-population")
    attempts: tuple[TerminalAttempt, ...] = tuple(
        attempt for batch in originals for attempt in batch.attempts
    )
    if len(attempts) != amount:
        raise ValueError("terminal-retained-originals")
    values: list[int] = []
    usable_observations: list[int] = []
    sent: int = 0
    stage_counts: dict[tuple[Stage, Outcome], int] = {}
    positions: tuple[int, ...] = tuple(
        seq for batch in originals for seq in range(
            batch.first_input_seq, batch.first_input_seq + len(batch.attempts)
        )
    )
    for row, attempt, input_seq in zip(rows, attempts, positions, strict=True):
        if (row.input_seq, row.observation_id, row.attempt_id, row.observed_ns, row.value) != (
            input_seq, attempt.observation_id, attempt.attempt_id,
            attempt.completed_ns, attempt.value(),
        ):
            raise ValueError("terminal-retained-originals")
        value: int | None = row.value.value_ns
        if value is not None:
            values.append(value)
            usable_observations.append(row.observed_ns)
        elif row.value.absence is not Absence.NOT_PRODUCED:
            raise ValueError("terminal-fixture-absence")
        if attempt.outcome is not Outcome.BEFORE_SEND_CANCELLED:
            sent += 1
        for stage, outcome in _stage_path(attempt.outcome):
            key: tuple[Stage, Outcome] = (stage, outcome)
            stage_counts[key] = stage_counts.get(key, 0) + 1

    present: int = len(values)
    if present != sum(attempt.outcome is Outcome.SUCCESS for attempt in attempts):
        raise ValueError("terminal-retained-originals")
    moments: RttMoments | None = None
    if values:
        minimum: int = min(values)
        deltas: tuple[int, ...] = tuple(value - minimum for value in values)
        total: int = sum(deltas)
        squares: int = sum(delta * delta for delta in deltas)
        # At most six nonnegative i64 values enter this projection. The exact
        # centered moments stay below the SQLite REAL limits before rounding.
        mean_delta: Fraction = Fraction(total, present)
        m2: Fraction = Fraction(present * squares - total * total, present)
        moments = RttMoments(minimum, max(values), float(mean_delta), float(m2))

    stages: tuple[tuple[int, int, int], ...] = tuple(
        (int(stage), int(outcome), count)
        for (stage, outcome), count in sorted(stage_counts.items())
    )
    return _Population(
        rows[0].recorded_commit_seq, rows[-1].input_seq, amount, sent, present,
        min(row.observed_ns for row in rows), max(row.observed_ns for row in rows),
        max(usable_observations, default=None),
        max(row.observed_ns for row in rows),
        moments,
        stages,
    )


def _median(rows: tuple[RecentObservation, ...]) -> MedianPair | None:
    """Select the exact central endpoints of the bounded valid RTT population."""
    values: list[int] = sorted(value for row in rows if (value := row.value.value_ns) is not None)
    count: int = len(values)
    return MedianPair(values[(count - 1) // 2], values[count // 2]) if count else None


class TerminalProducer:
    """Assign adjacent fixture intervals on the thread that owns the writer."""

    def __init__(self, history_id: bytes, producer_id: bytes) -> None:
        self._history = _identity(history_id)
        self._producer = _identity(producer_id)
        self._rounds: dict[bytes, TerminalBatch] = {}
        self._assessments: dict[bytes, LateAssessment] = {}
        self._inputs: list[TerminalBatch | LateAssessment] = []
        self._attempt_count = 0
        self._next_input_seq = 1
        self._owner: Thread = current_thread()

    def _require_owner(self) -> None:
        if current_thread() is not self._owner:
            raise ValueError("terminal-issuer-thread")

    def complete(self, round_id: bytes, attempts: tuple[TerminalAttempt, ...]) -> TerminalBatch:
        self._require_owner()
        identity = _identity(round_id)
        prior = self._rounds.get(identity)
        first = self._next_input_seq if prior is None else prior.first_input_seq
        batch = _snapshot(TerminalBatch(self._history, self._producer, identity, first, attempts))
        if prior is not None:
            if batch != prior:
                raise ValueError("terminal-conflicting-round")
            return batch
        next_input_seq = first + len(batch.attempts)
        if self._attempt_count + len(batch.attempts) > _MAX_ATTEMPTS:
            raise ValueError("terminal-attempt-capacity")
        originals = tuple(attempt for prior in self._rounds.values() for attempt in prior.attempts)
        if any(new.attempt_id == old.attempt_id or new.observation_id == old.observation_id
               for new in batch.attempts for old in originals):
            raise ValueError("terminal-duplicate-original")
        self._rounds[identity] = batch
        self._inputs.append(batch)
        self._attempt_count += len(batch.attempts)
        self._next_input_seq = next_input_seq
        return _snapshot(batch)

    def assess(self, assessment_id: bytes, round_id: bytes, event_ns: int) -> LateAssessment:
        """Deduplicate a supplied stable assessment ID before sequencing."""
        self._require_owner()
        identity: bytes = _identity(assessment_id)
        original: TerminalBatch | None = self._rounds.get(_identity(round_id))
        if original is None:
            raise ValueError("terminal-assessment-original")
        event: int = _integer(event_ns, 0, I64_MAX)
        if event >= FINAL_WINDOW_NS:
            raise ValueError("terminal-assessment-expired")
        if event <= max(attempt.completed_ns for attempt in original.attempts):
            raise ValueError("terminal-assessment-not-late")
        prior: LateAssessment | None = self._assessments.get(identity)
        if prior is not None:
            if (prior.round_id, prior.event_ns) != (round_id, event):
                raise ValueError("terminal-conflicting-assessment")
            return _snapshot_assessment(prior)
        if len(self._assessments) >= _MAX_ASSESSMENTS or self._next_input_seq > _MAX_INPUTS:
            raise ValueError("terminal-assessment-capacity")
        assessed: LateAssessment = LateAssessment(
            self._history, self._producer, identity, round_id, self._next_input_seq,
            event, original.first_input_seq,
            original.first_input_seq + len(original.attempts) - 1,
        )
        self._assessments[identity] = assessed
        self._inputs.append(assessed)
        self._next_input_seq += 1
        return _snapshot_assessment(assessed)

    def _check_handoff(self, batch: TerminalBatch) -> None:
        if self._rounds.get(batch.round_id) != batch:
            raise ValueError("terminal-issuer-meaning")

    def _issued_prefix(self, count: int) -> tuple[TerminalBatch, ...]:
        """Return original rounds within a prefix of input handoffs."""
        if not 0 <= count <= len(self._inputs):
            raise ValueError("terminal-retained-originals")
        return tuple(fact for fact in self._inputs[:count] if type(fact) is TerminalBatch)

    def _issued_fact(self, commit: int) -> TerminalBatch | LateAssessment:
        if not 1 <= commit <= len(self._inputs):
            raise ValueError("terminal-issuer-meaning")
        return self._inputs[commit - 1]

    def _issued_assessments(self, count: int) -> tuple[LateAssessment, ...]:
        if not 0 <= count <= len(self._inputs):
            raise ValueError("terminal-assessment-prefix")
        return tuple(fact for fact in self._inputs[:count] if type(fact) is LateAssessment)

    def _commit_for_round(self, round_id: bytes) -> int:
        for commit, fact in enumerate(self._inputs, start=1):
            if type(fact) is TerminalBatch and fact.round_id == round_id:
                return commit
        raise ValueError("terminal-assessment-original")

    def _last_seq_for_commit(self, commit: int) -> int:
        fact: TerminalBatch | LateAssessment = self._issued_fact(commit)
        return (fact.first_input_seq + len(fact.attempts) - 1
                if type(fact) is TerminalBatch else fact.input_seq)

    def _check_assessment(self, assessment: LateAssessment) -> None:
        if self._assessments.get(assessment.assessment_id) != assessment:
            raise ValueError("terminal-issuer-assessment")
        original: TerminalBatch | None = self._rounds.get(assessment.round_id)
        if (original is None or (assessment.basis_first_seq, assessment.basis_last_seq) !=
                (original.first_input_seq,
                 original.first_input_seq + len(original.attempts) - 1)):
            raise ValueError("terminal-assessment-basis")


class TerminalBatchFixture:
    """Own one serialized connection and commit one bounded delta per submission."""

    def __init__(self, producer: TerminalProducer) -> None:
        if type(producer) is not TerminalProducer:
            raise ValueError("terminal-issuer-type")
        producer._require_owner()
        self._issuer = producer
        self._history = producer._history
        self._producer = producer._producer
        self._cursor_frontier: int = -1
        self._issued_proofs: dict[EventKey, object] = {}
        self._db = _open_candidate()
        self._available = True
        self._committed: _CommitFrontier = _CommitFrontier(0, 0)
        try:
            with self._transaction():
                self._seed()
        except BaseException:
            self.close()
            raise

    def close(self) -> None:
        self._issuer._require_owner()
        self._available = False
        self._db.close()

    def _execute(self, sql: str, values: tuple[object, ...] = ()) -> None:
        self._db.execute(sql, values).close()

    @contextmanager
    def _transaction(self) -> Iterator[None]:
        self._issuer._require_owner()
        if not self._available:
            raise ValueError("terminal-owner-unavailable")
        if self._db.in_transaction:
            raise ValueError("terminal-transaction-active")
        committing = False
        try:
            self._execute("BEGIN")
            yield
            committing = True
            self._execute("COMMIT")
            if self._db.in_transaction:
                raise RuntimeError("terminal-commit-incomplete")
        except BaseException as failure:
            if committing:
                self._available = False
            try:
                if self._db.in_transaction:
                    self._execute("ROLLBACK")
            except BaseException:
                self._available = False
                failure.add_note("terminal-rollback-failed")
            if self._db.in_transaction:
                self._available = False
                failure.add_note("terminal-transaction-still-active")
            if committing:
                raise CommitUncertain("terminal-commit-uncertain") from failure
            raise

    def _seed(self) -> None:
        history = self._history
        self._execute("INSERT INTO q_meta VALUES (1, ?, ?, ?, 0, NULL, NULL, 0)",
                      (history, *SCHEMA_MARKER))
        self._execute("INSERT INTO producer_frontier VALUES (?, 1, ?, 1, 0, NULL, NULL, 0)",
                      (history, self._producer))
        self._execute(
            """INSERT INTO source_snapshot (
                history_id, source_id, definition_namespace, logical_source, endpoint_id,
                definition_digest, protocol, service_host, service_port, label,
                profile_digest, provenance_kind
            ) VALUES (?, 1, 'fixture', 'fixture', 'fixture', zeroblob(32), 1,
                      'fixture.invalid', 123, 'Fixture', zeroblob(32), 2)""", (history,)
        )
        for scope in (1, 2):
            self._execute(
                """INSERT INTO aggregate_context (
                    history_id, context_id, source_id, scope, compatibility_revision,
                    evaluator_revision, network_id, path_kind, address_family, peer_presence,
                    policy_digest, protocol_profile_digest, clock_segment_id, clock_kind
                ) VALUES (?, ?, 1, ?, ?, ?, zeroblob(16), 1, 0, 0, zeroblob(32),
                          zeroblob(32), ?, 1)""",
                (history, scope, scope, _COMPATIBILITY_REVISION, _EVALUATOR_REVISION, _SEGMENT),
            )
        self._execute(
            """INSERT INTO aggregation_window (
                history_id, window_epoch_id, window_index, metric_id, metric_context_id,
                start_ns, end_ns, clock_segment_id, clock_kind, state, coverage_state,
                population_count, valid_count
            ) VALUES (?, ?, 0, 1, 2, 0, ?, ?, 1, 1, 3, 0, 0)""",
            (history, _WINDOW, FINAL_WINDOW_NS, _SEGMENT)
        )

    def _state(self, expected: _CommitFrontier) -> _State:
        """Admit the owner's frontier, sole window, and absence of unissued loss."""
        rows: list[tuple[object, ...]] = self._db.execute(
            """SELECT m.schema_major, m.schema_minor, m.last_commit_seq, m.retained_from_commit,
                      m.coverage_state, f.producer_id, f.state, f.committed_through_seq,
                      f.last_batch_id, f.last_batch_digest, f.last_commit_seq,
                      w.state, w.cutoff_input_seq, w.sealed_commit_seq,
                      w.window_epoch_id, w.window_index, w.metric_id, w.metric_context_id
               FROM q_meta m JOIN producer_frontier f ON f.history_id = m.history_id
               JOIN aggregation_window w ON w.history_id = m.history_id
               WHERE m.singleton = 1 AND f.singleton = 1 AND m.history_id = ? LIMIT 2""",
            (self._history,),
        ).fetchall()
        if not rows:
            raise ValueError("terminal-current-producer")
        row: tuple[object, ...] = rows[0]
        if row[:2] != SCHEMA_MARKER or row[5:7] != (self._producer, 1):
            raise ValueError("terminal-current-producer")
        if len(rows) != 1 or row[14:] != (_WINDOW, 0, int(Metric.RTT_NS), 2):
            raise ValueError("terminal-window-roster")
        commit: int = _integer(row[2], 0, _MAX_INPUTS + 1)
        retained_from, coverage = row[3:5]
        through: int = _integer(row[7], 0, _MAX_INPUTS)
        batch_id, digest = row[8:10]
        input_commit: int = _integer(row[10], 0, _MAX_INPUTS)
        if (input_commit, commit) != (expected.input_commit, expected.commit):
            raise ValueError("terminal-owner-frontier")
        if self._db.execute(
            "SELECT 1 FROM coverage_gap WHERE history_id = ? LIMIT 1", (self._history,)
        ).fetchone() is not None:
            raise ValueError("terminal-unissued-coverage-gap")
        tip: Acceptance | None = None
        if input_commit == 0:
            if (retained_from, coverage, through, batch_id, digest) != (None, 0, 0, None, None):
                raise ValueError("terminal-empty-frontier")
        else:
            tip = self._receipt(_identity(batch_id))
            if (retained_from, coverage) != (1, 1) or input_commit > through:
                raise ValueError("terminal-frontier-metadata")
            if tip is None or (tip.last_input_seq, tip.content_digest, tip.commit_seq) != (
                through, digest, input_commit
            ):
                raise ValueError("terminal-frontier-receipt")
            fact: TerminalBatch | LateAssessment = self._issuer._issued_fact(input_commit)
            if (tip.batch_id, tip.content_digest) != _fact_identity(fact):
                raise ValueError("terminal-receipt-original")
        self._check_assessments(input_commit)
        self._check_receipt_window(input_commit)
        window: tuple[object, ...] = row[11:14]
        if window == (int(WindowState.OPEN), None, None) and commit == input_commit:
            return _State(commit, tip, False)
        if (tip is not None and commit == input_commit + 1
                and window == (int(WindowState.SEALED), through, commit)):
            return _State(commit, tip, True)
        raise ValueError("terminal-window-frontier")

    def _receipt(self, batch_id: bytes) -> Acceptance | None:
        row = self._db.execute(
            """SELECT batch_id, first_input_seq, last_input_seq, content_digest, commit_seq
               FROM batch_receipt WHERE history_id = ? AND producer_id = ? AND batch_id = ?""",
            (self._history, self._producer, batch_id),
        ).fetchone()
        if row is None:
            return None
        first = _integer(row[1], 1, _MAX_INPUTS)
        last = _integer(row[2], first, min(first + _MAX_BATCH - 1, _MAX_INPUTS))
        if (row[0] != pack(">QQ", first, last)
                or type(row[3]) is not bytes or len(row[3]) != 32):
            raise ValueError("terminal-receipt-meaning")
        return Acceptance(self._history, self._producer, row[0], first, last, row[3],
                          _integer(row[4], 1, _MAX_INPUTS))

    def _check_assessments(self, input_commit: int) -> None:
        """Bind retained events to live issuer facts and available receipts."""
        expected: list[tuple[object, ...]] = []
        for assessment in self._issuer._issued_assessments(input_commit):
            self._issuer._check_assessment(assessment)
            original: TerminalBatch = self._issuer._rounds[assessment.round_id]
            recorded_commit: int = self._issuer._inputs.index(assessment) + 1
            original_commit: int = self._issuer._commit_for_round(assessment.round_id)
            if original_commit >= recorded_commit:
                raise ValueError("terminal-assessment-original")
            batch_id: bytes
            digest: bytes
            batch_id, digest = _assessment_identity(assessment)
            receipt: Acceptance | None = self._receipt(batch_id)
            if (receipt is not None and (receipt.content_digest != digest
                    or (receipt.first_input_seq, receipt.last_input_seq, receipt.commit_seq) !=
                    (assessment.input_seq, assessment.input_seq, recorded_commit))):
                raise ValueError("terminal-assessment-receipt")
            expected.append((
                self._history, self._producer, assessment.input_seq, 1,
                _cohort_index(original.attempts[0].started_ns) + 1,
                int(EventKind.ASSESSMENT_SUMMARY), int(EventReason.INSUFFICIENT_EVIDENCE),
                assessment.event_ns, _SEGMENT, int(ClockKind.MONOTONIC),
                recorded_commit, original_commit,
                assessment.basis_first_seq, assessment.basis_last_seq,
                None, None, None, None, None, len(original.attempts),
                int(Reconstruction.SUMMARY_ONLY),
            ))
        stored: list[tuple[object, ...]] = self._db.execute(
            """SELECT history_id, producer_id, event_seq, context_id, bucket_id, event_kind,
                      reason, event_ns, clock_segment_id, clock_kind, recorded_commit_seq,
                      evaluated_commit_seq, basis_first_seq, basis_last_seq, rule_digest,
                      reference_id, effect_id, old_state, new_state, known_basis_count,
                      reconstruction_state FROM diagnostic_event WHERE history_id = ?
               ORDER BY event_seq LIMIT ?""",
            (self._history, _MAX_ASSESSMENTS + 1),
        ).fetchall()
        if stored != expected:
            raise ValueError("terminal-assessment-readback")

    def _check_receipt_window(self, input_commit: int) -> None:
        """Check the complete two-receipt rolling roster, including pruned absence."""
        expected: list[tuple[object, ...]] = []
        first_commit: int = max(1, input_commit - _RECEIPTS + 1)
        for fact_commit in range(first_commit, input_commit + 1):
            fact: TerminalBatch | LateAssessment = self._issuer._issued_fact(fact_commit)
            batch_id: bytes
            digest: bytes
            batch_id, digest = _fact_identity(fact)
            first_seq: int = (fact.first_input_seq if type(fact) is TerminalBatch
                              else fact.input_seq)
            last_seq: int = self._issuer._last_seq_for_commit(fact_commit)
            expected.append((self._history, self._producer, batch_id,
                             first_seq, last_seq, digest, fact_commit))
        stored: list[tuple[object, ...]] = self._db.execute(
            """SELECT history_id, producer_id, batch_id, first_input_seq,
                      last_input_seq, content_digest, commit_seq
               FROM batch_receipt WHERE history_id = ? ORDER BY commit_seq LIMIT ?""",
            (self._history, _RECEIPTS + 1),
        ).fetchall()
        if stored != expected:
            raise ValueError("terminal-receipt-window")

    def _prune_receipts(self, commit: int) -> None:
        """Retain at most two receipts total, regardless of input kind."""
        self._execute(
            "DELETE FROM batch_receipt WHERE history_id = ? AND commit_seq <= ?",
            (self._history, commit - _RECEIPTS),
        )

    def _recent(self, first: int, last: int, commit: int) -> tuple[RecentObservation, ...]:
        keys = self._db.execute(
            """SELECT observation_id FROM recent_observation
               WHERE history_id = ? AND producer_id = ? AND metric_id = 1
                 AND input_seq BETWEEN ? AND ? ORDER BY input_seq LIMIT ?""",
            (self._history, self._producer, first, last, _MAX_ATTEMPTS + 1),
        ).fetchall()
        if len(keys) != last - first + 1:
            raise ValueError("terminal-retained-population")
        return tuple(
            read_recent_in_transaction(db=self._db, history_id=self._history,
                                       producer_id=self._producer, observation_id=key[0],
                                       metric=Metric.RTT_NS, commit_ceiling=commit)
            for key in keys
        )

    def _observations(self, batch: TerminalBatch, commit: int) -> tuple[RecentObservation, ...]:
        return tuple(
            RecentObservation(
                self._history, self._producer, attempt.observation_id, attempt.attempt_id,
                _cohort_index(attempt.started_ns) + 1, _WINDOW, 0, 2,
                attempt.completed_ns, _SEGMENT, ClockKind.MONOTONIC,
                attempt.value(), input_seq, commit,
            )
            for input_seq, attempt in enumerate(batch.attempts, start=batch.first_input_seq)
        )

    def _issued_observations(self, commit: int) -> tuple[RecentObservation, ...]:
        """Project the original observations for an admitted input commit."""
        return tuple(
            row
            for original_commit, fact in enumerate(self._issuer._inputs[:commit], start=1)
            if type(fact) is TerminalBatch
            for row in self._observations(fact, original_commit)
        )

    def _cohorts(
        self, rows: tuple[RecentObservation, ...], input_commit: int,
    ) -> tuple[_CohortProjection, ...]:
        """Partition the bounded original window by issued attempt-start cohort."""
        facts: tuple[TerminalBatch | LateAssessment, ...] = self._issuer._inputs[:input_commit]
        results: list[_CohortProjection] = []
        covered: int = 0
        for index in range(_MAX_COHORTS):
            originals: tuple[TerminalBatch, ...] = tuple(
                fact for fact in facts if type(fact) is TerminalBatch
                and _cohort_index(fact.attempts[0].started_ns) == index
            )
            if not originals:
                continue
            selected: tuple[RecentObservation, ...] = tuple(
                row for row in rows if row.bucket_id == index + 1
            )
            projection: _Population = _project(selected, originals)
            assigned: tuple[tuple[int, TerminalBatch | LateAssessment], ...] = tuple(
                (commit, fact) for commit, fact in enumerate(facts, start=1)
                if (type(fact) is TerminalBatch
                    and _cohort_index(fact.attempts[0].started_ns) == index)
                or (type(fact) is LateAssessment and _cohort_index(
                    self._issuer._rounds[fact.round_id].attempts[0].started_ns
                ) == index)
            )
            assessments: tuple[LateAssessment, ...] = tuple(
                fact for _, fact in assigned if type(fact) is LateAssessment
            )
            last_seq: int = max(
                (fact.first_input_seq + len(fact.attempts) - 1
                 if type(fact) is TerminalBatch else fact.input_seq)
                for _, fact in assigned
            )
            results.append(_CohortProjection(
                index, originals[0].first_input_seq, last_seq,
                assigned[-1][0], len(assessments), projection,
            ))
            covered += len(selected)
        if covered != len(rows):
            raise ValueError("terminal-retained-population")
        return tuple(results)

    def _retained_population(self, through: int, commit: int) -> tuple[RecentObservation, ...]:
        """Admit the complete fixed-window population against the issued prefix."""
        keys = self._db.execute(
            """SELECT observation_id, producer_id FROM recent_observation WHERE history_id = ?
               AND window_epoch_id = ? AND window_index = 0 AND metric_id = 1
               AND metric_context_id = 2 LIMIT ?""",
            (self._history, _WINDOW, _MAX_ATTEMPTS + 1),
        ).fetchall()
        if (len(keys) != len(self._issued_observations(commit))
                or any(producer != self._producer for _, producer in keys)):
            raise ValueError("terminal-retained-population")
        rows = (
            read_recent_in_transaction(self._db, self._history, self._producer,
                                       observation, Metric.RTT_NS, commit)
            for observation, _ in keys
        )
        stored: tuple[RecentObservation, ...] = tuple(sorted(rows, key=lambda row: row.input_seq))
        if stored != self._issued_observations(commit):
            raise ValueError("terminal-retained-originals")
        return stored

    def _check_empty_population(self) -> None:
        """Refuse unacknowledged population rows before the first append."""
        tables: tuple[str, ...] = (
            "batch_receipt", "quality_bucket", "bucket_coverage", "metric_summary",
            "metric_absence_count", "stage_outcome_count", "recent_observation",
            "diagnostic_event",
        )
        for table in tables:
            if self._db.execute(
                f"SELECT 1 FROM {table} WHERE history_id = ? LIMIT 1", (self._history,)
            ).fetchone() is not None:
                raise ValueError("terminal-empty-population")

    def submit(
        self, untrusted_batch: TerminalBatch | LateAssessment, *, elapsed_ns: int | None = None,
    ) -> Acceptance:
        """Apply one issued input, or return its exact retained receipt."""
        if type(untrusted_batch) is LateAssessment:
            if elapsed_ns is None:
                raise ValueError("terminal-assessment-clock-required")
            return self._submit_assessment(
                _snapshot_assessment(untrusted_batch), _integer(elapsed_ns, 0, I64_MAX)
            )
        if elapsed_ns is not None:
            raise ValueError("terminal-terminal-clock")
        batch = _snapshot(untrusted_batch)
        batch_id, digest = _batch_identity(batch)
        with self._transaction():
            state: _State = self._state(self._committed)
            self._check_context()
            commit: int = state.input_commit
            through: int = state.through
            if (batch.history_id, batch.producer_id) != (self._history, self._producer):
                raise ValueError("terminal-current-producer")
            first = batch.first_input_seq
            last = first + len(batch.attempts) - 1
            receipt = self._receipt(batch_id)
            if receipt is not None:
                if receipt.content_digest != digest:
                    raise ValueError("terminal-conflicting-batch")
                if receipt.last_input_seq > through or receipt.commit_seq > commit:
                    raise ValueError("terminal-receipt-frontier")
                self._issuer._check_handoff(batch)
                expected = self._observations(batch, receipt.commit_seq)
                if self._recent(first, last, commit) != expected:
                    raise ValueError("terminal-reconciled-population")
                retained = self._retained_population(through, commit)
                projection = _project(retained, self._issuer._issued_prefix(commit))
                self._check_population(projection, commit)
                seal = WindowSeal(through, state.commit, _median(retained)) if state.sealed else None
                self._check_window(projection, seal)
                return receipt
            if first <= through:
                raise ValueError("terminal-reconciliation-unavailable")
            if state.sealed:
                raise ValueError("terminal-window-sealed")
            if first != through + 1:
                raise ValueError("terminal-sequence-gap")
            if last > _MAX_INPUTS:
                raise ValueError("terminal-attempt-capacity")

            next_commit = state.commit + 1
            previous = self._retained_population(through, commit)
            if through:
                previous_projection: _Population = _project(
                    previous, self._issuer._issued_prefix(commit)
                )
                self._check_population(previous_projection, commit)
                self._check_window(previous_projection, None)
            else:
                self._check_window(None, None)
                self._check_empty_population()
            rows = self._observations(batch, next_commit)
            population = previous + rows
            for identities in (
                {row.observation_id for row in population}, {row.attempt_id for row in population}
            ):
                if len(identities) != len(population):
                    raise ValueError("terminal-duplicate-original")
            self._issuer._check_handoff(batch)
            projection = _project(population, self._issuer._issued_prefix(next_commit))
            self._write_population(projection, next_commit)
            for row in rows:
                write_recent_in_transaction(self._db, row, self._history, next_commit)
            self._execute("INSERT INTO batch_receipt VALUES (?, ?, ?, ?, ?, ?, ?)",
                          (self._history, self._producer, batch_id, first, last, digest, next_commit))
            self._execute(
                """UPDATE producer_frontier SET committed_through_seq = ?, last_batch_id = ?,
                   last_batch_digest = ?, last_commit_seq = ? WHERE history_id = ? AND singleton = 1""",
                (last, batch_id, digest, next_commit, self._history)
            )
            self._execute(
                """UPDATE q_meta SET last_commit_seq = ?, retained_from_commit = 1,
                   coverage_state = 1 WHERE history_id = ? AND singleton = 1""",
                (next_commit, self._history)
            )
            self._prune_receipts(next_commit)
            accepted = Acceptance(self._history, self._producer, batch_id, first, last, digest, next_commit)
            pending: _CommitFrontier = _CommitFrontier(next_commit, next_commit)
            if (self._state(pending) != _State(next_commit, accepted, False)
                    or self._retained_population(last, next_commit) != population):
                raise ValueError("terminal-commit-readback")
            self._check_population(projection, next_commit)
            self._check_window(projection, None)
        self._committed = pending
        return accepted

    def _submit_assessment(self, assessment: LateAssessment, elapsed_ns: int) -> Acceptance:
        """Commit one later fact without creating a round, attempt, or RTT row."""
        batch_id: bytes
        digest: bytes
        batch_id, digest = _assessment_identity(assessment)
        with self._transaction():
            state: _State = self._state(self._committed)
            self._check_context()
            commit: int = state.input_commit
            through: int = state.through
            if (assessment.history_id, assessment.producer_id) != (self._history, self._producer):
                raise ValueError("terminal-current-producer")
            receipt: Acceptance | None = self._receipt(batch_id)
            if receipt is not None:
                if receipt.content_digest != digest:
                    raise ValueError("terminal-conflicting-assessment")
                if receipt.last_input_seq > through or receipt.commit_seq > commit:
                    raise ValueError("terminal-receipt-frontier")
                self._issuer._check_assessment(assessment)
                if self._issuer._issued_fact(receipt.commit_seq) != assessment:
                    raise ValueError("terminal-issuer-assessment")
                retained: tuple[RecentObservation, ...] = self._retained_population(through, commit)
                projection: _Population = _project(retained, self._issuer._issued_prefix(commit))
                self._check_population(projection, commit)
                seal: WindowSeal | None = (
                    WindowSeal(through, state.commit, _median(retained)) if state.sealed else None
                )
                self._check_window(projection, seal)
                return receipt
            if assessment.input_seq <= through:
                raise ValueError("terminal-reconciliation-unavailable")
            if state.sealed:
                raise ValueError("terminal-window-sealed")
            if not assessment.event_ns <= elapsed_ns < FINAL_WINDOW_NS:
                raise ValueError("terminal-assessment-expired")
            if assessment.input_seq != through + 1:
                raise ValueError("terminal-sequence-gap")
            self._issuer._check_assessment(assessment)
            if self._issuer._issued_fact(commit + 1) != assessment:
                raise ValueError("terminal-issuer-assessment")
            original_commit: int = self._issuer._commit_for_round(assessment.round_id)
            if original_commit > commit:
                raise ValueError("terminal-assessment-original")
            retained = self._retained_population(through, commit)
            projection = _project(retained, self._issuer._issued_prefix(commit))
            self._check_population(projection, commit)
            self._check_window(projection, None)

            next_commit: int = state.commit + 1
            original: TerminalBatch = self._issuer._rounds[assessment.round_id]
            self._execute(
                """INSERT INTO diagnostic_event VALUES (
                     ?, ?, ?, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?,
                     NULL, NULL, NULL, NULL, NULL, ?, ?)""",
                (self._history, self._producer, assessment.input_seq,
                 _cohort_index(original.attempts[0].started_ns) + 1,
                 int(EventKind.ASSESSMENT_SUMMARY), int(EventReason.INSUFFICIENT_EVIDENCE),
                 assessment.event_ns, _SEGMENT, int(ClockKind.MONOTONIC),
                 next_commit, original_commit, assessment.basis_first_seq,
                 assessment.basis_last_seq, len(original.attempts),
                 int(Reconstruction.SUMMARY_ONLY)),
            )
            self._execute(
                """UPDATE bucket_coverage SET selection_assessed = selection_assessed + 1
                   WHERE history_id = ? AND bucket_id = ?""",
                (self._history, _cohort_index(original.attempts[0].started_ns) + 1),
            )
            self._execute(
                """UPDATE quality_bucket SET last_input_seq = ?, last_commit_seq = ?
                   WHERE history_id = ? AND bucket_id = ? AND state = 1""",
                (assessment.input_seq, next_commit, self._history,
                 _cohort_index(original.attempts[0].started_ns) + 1),
            )
            self._execute("INSERT INTO batch_receipt VALUES (?, ?, ?, ?, ?, ?, ?)",
                          (self._history, self._producer, batch_id, assessment.input_seq,
                           assessment.input_seq, digest, next_commit))
            self._execute(
                """UPDATE producer_frontier SET committed_through_seq = ?, last_batch_id = ?,
                   last_batch_digest = ?, last_commit_seq = ?
                   WHERE history_id = ? AND singleton = 1""",
                (assessment.input_seq, batch_id, digest, next_commit, self._history),
            )
            self._execute(
                """UPDATE q_meta SET last_commit_seq = ?, retained_from_commit = 1,
                   coverage_state = 1 WHERE history_id = ? AND singleton = 1""",
                (next_commit, self._history),
            )
            self._prune_receipts(next_commit)
            accepted: Acceptance = Acceptance(
                self._history, self._producer, batch_id, assessment.input_seq,
                assessment.input_seq, digest, next_commit,
            )
            pending: _CommitFrontier = _CommitFrontier(next_commit, next_commit)
            if (self._state(pending) != _State(next_commit, accepted, False)
                    or self._retained_population(assessment.input_seq, next_commit) != retained):
                raise ValueError("terminal-assessment-frontier-readback")
            self._check_population(projection, next_commit)
            self._check_window(projection, None)
        self._committed = pending
        return accepted

    def seal_window(self, elapsed_ns: int) -> WindowSeal:
        """Close the fixed fixture window at the supplied elapsed cutoff or replay it."""
        if _integer(elapsed_ns, 0, I64_MAX) < _FIXTURE_CLOSE_NS:
            raise ValueError("terminal-window-before-cutoff")
        with self._transaction():
            state: _State = self._state(self._committed)
            if state.tip is None:
                raise ValueError("terminal-window-no-input")
            self._check_context()
            retained: tuple[RecentObservation, ...] = self._retained_population(
                state.through, state.input_commit
            )
            projection: _Population = _project(
                retained, self._issuer._issued_prefix(state.input_commit)
            )
            self._check_population(projection, state.input_commit)
            median: MedianPair | None = _median(retained)
            if state.sealed:
                seal = WindowSeal(state.through, state.commit, median)
                self._check_window(projection, seal)
                return seal
            if self._issuer._next_input_seq != state.through + 1:
                raise ValueError("terminal-window-pending-input")
            self._check_window(projection, None)

            seal = WindowSeal(state.through, state.commit + 1, median)
            lower: int | None = None if median is None else median.lower_ns
            upper: int | None = None if median is None else median.upper_ns
            self._execute(
                """UPDATE aggregation_window SET state = 3, cutoff_input_seq = ?, sealed_commit_seq = ?,
                          median_lower_ns = ?, median_upper_ns = ?, min_ns = ?, max_ns = ?, anchor_ns = ?,
                          mean_delta_ns = ?, m2_ns2 = ?
                   WHERE history_id = ? AND window_epoch_id = ? AND window_index = 0
                      AND metric_id = 1 AND metric_context_id = 2 AND state = 1""",
                (seal.cutoff_input_seq, seal.commit_seq, lower, upper, *projection.metric_fields(),
                 self._history, _WINDOW),
            )
            self._execute("UPDATE q_meta SET last_commit_seq = ? WHERE history_id = ? AND singleton = 1",
                          (seal.commit_seq, self._history))
            pending: _CommitFrontier = _CommitFrontier(state.input_commit, seal.commit_seq)
            if (self._state(pending) != _State(seal.commit_seq, state.tip, True)
                    or self._retained_population(state.through, state.input_commit) != retained):
                raise ValueError("terminal-seal-frontier-readback")
            self._check_population(projection, state.input_commit)
            self._check_window(projection, seal)
        self._committed = pending
        return seal

    def _write_population(self, projection: _Population, commit: int) -> None:
        """Write the changed short cohort and the separate 48h window counts."""
        history = self._history
        fact: TerminalBatch | LateAssessment = self._issuer._issued_fact(commit)
        if type(fact) is not TerminalBatch:
            raise ValueError("terminal-issuer-meaning")
        index: int = _cohort_index(fact.attempts[0].started_ns)
        matching: tuple[_CohortProjection, ...] = tuple(
            cohort for cohort in self._cohorts(self._issued_observations(commit), commit)
            if cohort.index == index
        )
        if len(matching) != 1:
            raise ValueError("terminal-retained-population")
        cohort: _CohortProjection = matching[0]
        part: _Population = cohort.population
        amount: int = part.amount
        present: int = part.present
        self._execute(
            """INSERT INTO quality_bucket (
                  history_id, bucket_id, producer_id, coverage_context_id, window_index,
                  window_width_ns, cohort_start_ns, cohort_end_ns, first_input_seq, last_input_seq,
                  first_observation_ns, last_observation_ns, last_usable_ns,
                  last_completion_ns, clock_segment_id,
                  clock_kind, state, coverage_state, created_commit_seq, last_commit_seq, calendar_state
               ) VALUES (?, ?, ?, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, 1, 1, ?, ?, 0)
               ON CONFLICT (history_id, bucket_id) DO UPDATE SET
                  last_input_seq = excluded.last_input_seq, first_observation_ns = excluded.first_observation_ns,
                  last_observation_ns = excluded.last_observation_ns,
                  last_usable_ns = excluded.last_usable_ns,
                  last_completion_ns = excluded.last_completion_ns, last_commit_seq = excluded.last_commit_seq""",
            (history, cohort.bucket_id, self._producer, index, _COHORT_END_NS,
             index * _COHORT_END_NS, (index + 1) * _COHORT_END_NS,
             cohort.first_input_seq, cohort.last_input_seq,
             part.first_observed_ns, part.last_observed_ns, part.last_usable_ns,
             part.completed_ns, _SEGMENT, part.first_commit, cohort.last_commit_seq)
        )
        self._execute(
            """INSERT INTO bucket_coverage VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 0, 0, 0, 0, 0, 0, 0, 1)
               ON CONFLICT (history_id, bucket_id) DO UPDATE SET
                  scheduled = excluded.scheduled, admitted = excluded.admitted, sent = excluded.sent,
                  delivered_attempts = excluded.delivered_attempts, received = excluded.received,
                  parse_valid = excluded.parse_valid, protocol_valid = excluded.protocol_valid""",
            (history, cohort.bucket_id, amount, amount, part.sent, amount, present, present, present)
        )
        self._execute(
            """INSERT INTO metric_summary VALUES (?, ?, 1, 2, ?, ?, ?, ?, ?, ?, ?, 1, ?)
               ON CONFLICT (history_id, bucket_id, metric_id, metric_context_id) DO UPDATE SET
                  population_count = excluded.population_count, valid_count = excluded.valid_count,
                  min_ns = excluded.min_ns, max_ns = excluded.max_ns, anchor_ns = excluded.anchor_ns,
                  mean_delta_ns = excluded.mean_delta_ns, m2_ns2 = excluded.m2_ns2,
                  value_state = excluded.value_state""",
            (history, cohort.bucket_id, amount, present, *part.metric_fields(),
             int(part.value_state))
        )
        if part.missing:
            self._execute(
                """INSERT INTO metric_absence_count VALUES (?, ?, 1, 2, 2, ?)
                   ON CONFLICT (history_id, bucket_id, metric_id, metric_context_id, reason)
                   DO UPDATE SET count = excluded.count""",
                (history, cohort.bucket_id, part.missing)
            )
        for stage, outcome, count in part.stages:
            self._execute(
                """INSERT INTO stage_outcome_count VALUES (?, ?, ?, ?, ?)
                   ON CONFLICT (history_id, bucket_id, stage, outcome)
                   DO UPDATE SET count = excluded.count""",
                (history, cohort.bucket_id, stage, outcome, count)
            )
        self._execute(
            """UPDATE aggregation_window SET population_count = ?, valid_count = ?
               WHERE history_id = ? AND window_epoch_id = ? AND window_index = 0
                  AND metric_id = 1 AND metric_context_id = 2 AND state = 1""",
            (projection.amount, projection.present, history, _WINDOW)
        )

    def _check_population(self, projection: _Population, commit: int) -> None:
        """Admit every issued short-cohort family, including an older revised one."""
        history: bytes = self._history
        cohorts: tuple[_CohortProjection, ...] = self._cohorts(
            self._issued_observations(commit), commit
        )
        roster: list[tuple[object]] = self._db.execute(
            "SELECT bucket_id FROM quality_bucket WHERE history_id = ? ORDER BY bucket_id LIMIT ?",
            (history, _MAX_COHORTS + 1),
        ).fetchall()
        metric_roster: list[tuple[object, object, object]] = self._db.execute(
            """SELECT bucket_id, metric_id, metric_context_id FROM metric_summary
               WHERE history_id = ? ORDER BY bucket_id, metric_id, metric_context_id LIMIT ?""",
            (history, _MAX_COHORTS + 1),
        ).fetchall()
        if (roster != [(cohort.bucket_id,) for cohort in cohorts]
                or metric_roster != [(cohort.bucket_id, 1, 2) for cohort in cohorts]
                or sum(cohort.population.amount for cohort in cohorts) != projection.amount
                or sum(cohort.population.present for cohort in cohorts) != projection.present):
            raise ValueError("terminal-preliminary-readback")
        for cohort in cohorts:
            part: _Population = cohort.population
            amount: int = part.amount
            present: int = part.present
            effect = self._db.execute(
                """SELECT b.producer_id, b.coverage_context_id, b.window_index, b.window_width_ns,
                          b.cohort_start_ns, b.cohort_end_ns,
                          b.first_input_seq, b.last_input_seq, b.first_observation_ns,
                          b.last_observation_ns, b.last_usable_ns, b.last_completion_ns,
                          b.clock_segment_id, b.clock_kind, b.state, b.coverage_state,
                          b.created_commit_seq, b.last_commit_seq, b.calendar_state,
                          c.scheduled, c.admitted, c.sent, c.delivered_attempts, c.received,
                          c.parse_valid, c.protocol_valid, c.estimator_eligible, c.auth_applicable,
                          c.auth_checked, c.auth_passed, c.selection_assessed, c.selection_selected,
                          c.known_missing_attempts, c.missing_count_state,
                          m.population_count, m.valid_count, m.min_ns, m.max_ns, m.anchor_ns,
                          m.mean_delta_ns, m.m2_ns2, m.representation_revision, m.value_state
                   FROM quality_bucket b
                   JOIN bucket_coverage c USING (history_id, bucket_id)
                   JOIN metric_summary m USING (history_id, bucket_id)
                   WHERE b.history_id = ? AND b.bucket_id = ? AND m.metric_id = 1
                      AND m.metric_context_id = 2""",
                (history, cohort.bucket_id),
            ).fetchone()
            expected = (
                self._producer, 1, cohort.index, _COHORT_END_NS,
                cohort.index * _COHORT_END_NS, (cohort.index + 1) * _COHORT_END_NS,
                cohort.first_input_seq, cohort.last_input_seq,
                part.first_observed_ns, part.last_observed_ns, part.last_usable_ns,
                part.completed_ns, _SEGMENT, 1, 1, 1,
                part.first_commit, cohort.last_commit_seq, 0,
                amount, amount, part.sent, amount, present, present, present,
                0, 0, 0, 0, cohort.selection_assessed, 0, 0, 1,
                amount, present, *part.metric_fields(), 1, int(part.value_state),
            )
            absence_rows = self._db.execute(
                """SELECT reason, count FROM metric_absence_count
                   WHERE history_id = ? AND bucket_id = ? AND metric_id = 1
                     AND metric_context_id = 2 LIMIT 2""",
                (history, cohort.bucket_id),
            ).fetchall()
            stage_rows = self._db.execute(
                """SELECT stage, outcome, count FROM stage_outcome_count
                   WHERE history_id = ? AND bucket_id = ? LIMIT ?""",
                (history, cohort.bucket_id, len(part.stages) + 1),
            ).fetchall()
            if (effect != expected
                    or absence_rows != ([(2, part.missing)] if part.missing else [])
                    or len(stage_rows) != len(part.stages)
                    or set(stage_rows) != set(part.stages)):
                raise ValueError("terminal-preliminary-readback")

    def _check_window(self, projection: _Population | None, seal: WindowSeal | None) -> None:
        """Check the exact window separately from the original cohort projection."""
        effect = self._db.execute(
            """SELECT start_ns, end_ns, clock_segment_id, clock_kind, coverage_state,
                      population_count, valid_count, state, cutoff_input_seq, sealed_commit_seq,
                      median_lower_ns, median_upper_ns, min_ns, max_ns, anchor_ns, mean_delta_ns, m2_ns2
               FROM aggregation_window WHERE history_id = ? AND window_epoch_id = ?
                  AND window_index = 0 AND metric_id = 1 AND metric_context_id = 2""",
            (self._history, _WINDOW),
        ).fetchone()
        amount: int = 0 if projection is None else projection.amount
        present: int = 0 if projection is None else projection.present
        baseline = (0, FINAL_WINDOW_NS, _SEGMENT, int(ClockKind.MONOTONIC), 3,
                    amount, present)
        if seal is None:
            expected = (*baseline, int(WindowState.OPEN), *(None,) * 9)
        else:
            if projection is None:
                raise ValueError("terminal-window-no-input")
            lower: int | None = None if seal.median is None else seal.median.lower_ns
            upper: int | None = None if seal.median is None else seal.median.upper_ns
            expected = (*baseline, int(WindowState.SEALED), seal.cutoff_input_seq, seal.commit_seq,
                        lower, upper, *projection.metric_fields())
        if effect != expected:
            raise ValueError("terminal-window-readback")

    def _check_context(self) -> None:
        """Admit the sole issued fixture source and both issued contexts."""
        sources: list[tuple[object, ...]] = self._db.execute(
            """SELECT source_id, definition_namespace, logical_source, endpoint_id, definition_digest,
                      catalogue_digest, protocol, service_host, service_port, label, operator_id,
                      dependence_id, region, profile_digest, provenance_kind
               FROM source_snapshot WHERE history_id = ? ORDER BY source_id LIMIT 2""",
            (self._history,),
        ).fetchall()
        if sources != [(1, "fixture", "fixture", "fixture", bytes(32), None, 1, "fixture.invalid",
                        123, "Fixture", None, None, None, bytes(32), 2)]:
            raise ValueError("terminal-source-meaning")
        contexts: list[tuple[object, ...]] = self._db.execute(
            """SELECT context_id, scope, source_id, compatibility_revision, evaluator_revision,
                      network_id, path_kind, address_family, remote_address, remote_port,
                      peer_presence, policy_digest, protocol_profile_digest, clock_segment_id,
                      clock_kind, scale_id, leap_dataset_digest, leap_rule_revision,
                      reference_profile_digest, reference_population_digest, source_in_reference,
                      applied_effect_generation FROM aggregate_context WHERE history_id = ?
                      ORDER BY context_id LIMIT 3""", (self._history,),
        ).fetchall()
        expected: list[tuple[object, ...]] = [
            (scope, scope, 1, _COMPATIBILITY_REVISION, _EVALUATOR_REVISION,
             bytes(16), 1, 0, None, None, 0, bytes(32), bytes(32),
             _SEGMENT, int(ClockKind.MONOTONIC), None, None, None, None, None, None, None)
            for scope in (1, 2)
        ]
        if contexts != expected:
            raise ValueError("terminal-context-meaning")

    def read_latest_health(
        self, history_id: bytes, producer_id: bytes, coverage_context_id: int,
        clock_segment_id: bytes, window_width_ns: int,
    ) -> LatestHealth | None:
        """Select the newest original attempt cohort within one fixed fixture domain.

        This is advisory history. Its monotonic instants have no qualified
        present-time age, authentication or clock-effect authority.
        The last known usable RTT is a separate retained observation ordered
        by original observation time. Input sequence only breaks equal-time ties.
        """
        history: bytes = _identity(history_id)
        producer: bytes = _identity(producer_id)
        context: int = _integer(coverage_context_id, 1, 2)
        segment: bytes = _identity(clock_segment_id)
        width: int = _integer(window_width_ns, 1, I64_MAX)
        with self._transaction():
            state: _State = self._state(self._committed)
            self._check_context()
            if (history, producer, context, segment) != (
                self._history, self._producer, 1, _SEGMENT
            ):
                raise ValueError("terminal-health-domain")
            if state.tip is None:
                self._check_empty_population()
                self._check_window(None, None)
                return None
            retained: tuple[RecentObservation, ...] = self._retained_population(
                state.through, state.input_commit
            )
            window: _Population = _project(
                retained, self._issuer._issued_prefix(state.input_commit)
            )
            self._check_population(window, state.input_commit)
            seal: WindowSeal | None = (
                WindowSeal(state.through, state.commit, _median(retained))
                if state.sealed else None
            )
            self._check_window(window, seal)
            selected: tuple[object] | None = self._db.execute(
                """SELECT bucket_id FROM quality_bucket
                   WHERE history_id = ? AND producer_id = ? AND coverage_context_id = ?
                     AND clock_segment_id = ? AND clock_kind = ? AND window_width_ns = ?
                   ORDER BY window_index DESC LIMIT 1""",
                (history, producer, context, segment, int(ClockKind.MONOTONIC), width),
            ).fetchone()
            if selected is None:
                return None
            cohorts: tuple[_CohortProjection, ...] = self._cohorts(
                retained, state.input_commit
            )
            cohort: _CohortProjection = cohorts[-1]
            if selected != (cohort.bucket_id,) or width != _COHORT_END_NS:
                raise ValueError("terminal-health-family")
            part: _Population = cohort.population
            latest_usable: RecentObservation | None = max(
                (row for row in retained if row.value.value_ns is not None),
                key=lambda row: (row.observed_ns, row.input_seq),
                default=None,
            )
            return LatestHealth(
                history, producer, context, cohort.bucket_id, segment,
                ClockKind.MONOTONIC, cohort.index, _COHORT_END_NS,
                cohort.index * _COHORT_END_NS, (cohort.index + 1) * _COHORT_END_NS,
                cohort.first_input_seq, cohort.last_input_seq,
                part.first_observed_ns, part.last_observed_ns, part.last_usable_ns,
                part.completed_ns, part.amount, part.present, part.value_state,
                part.moments, RecordCoverage.COMPLETE, cohort.selection_assessed,
                part.first_commit, cohort.last_commit_seq,
                last_known_usable_rtt=(
                    LastKnownUsableRtt(latest_usable) if latest_usable is not None else None
                ),
            )

    def read_rtt_window(self) -> RttWindowView:
        """Return the bounded open prefix or its sealed 48h window replacement."""
        with self._transaction():
            state: _State = self._state(self._committed)
            if state.tip is None:
                raise ValueError("terminal-window-no-input")
            self._check_context()
            retained: tuple[RecentObservation, ...] = self._retained_population(
                state.through, state.input_commit
            )
            projection: _Population = _project(
                retained, self._issuer._issued_prefix(state.input_commit)
            )
            self._check_population(projection, state.input_commit)
            cohorts: tuple[_CohortProjection, ...] = self._cohorts(
                retained, state.input_commit
            )
            seal: WindowSeal | None = (
                WindowSeal(state.through, state.commit, _median(retained)) if state.sealed else None
            )
            self._check_window(projection, seal)
            result: RttWindowView = RttWindowView(
                history_id=self._history,
                producer_id=self._producer,
                window_epoch_id=_WINDOW,
                clock_segment_id=_SEGMENT,
                clock_kind=ClockKind.MONOTONIC,
                schema_version=SCHEMA_MARKER,
                compatibility_revision=_COMPATIBILITY_REVISION,
                evaluator_revision=_EVALUATOR_REVISION,
                state=WindowState.OPEN if seal is None else WindowState.SEALED,
                start_ns=0,
                end_ns=(cohorts[-1].index + 1) * _COHORT_END_NS
                if seal is None else FINAL_WINDOW_NS,
                coverage=(RecordCoverage.COMPLETE if len(cohorts) == 1
                          and cohorts[0].index == 0 and seal is None
                          else RecordCoverage.UNKNOWN),
                through_input_seq=state.through,
                input_commit_seq=state.input_commit,
                commit_seq=state.commit,
                population_count=projection.amount,
                valid_count=projection.present,
                selection_assessed=len(self._issuer._issued_assessments(state.input_commit)),
                moments=projection.moments,
                median=None if seal is None else seal.median,
            )
        return result

    def read_assessments(self) -> tuple[LateAssessment, ...]:
        """Read checked assessment facts while the live issuer mapping is retained."""
        with self._transaction():
            state: _State = self._state(self._committed)
            self._check_context()
            if state.tip is None:
                self._check_empty_population()
                self._check_window(None, None)
                return ()
            retained: tuple[RecentObservation, ...] = self._retained_population(
                state.through, state.input_commit
            )
            projection: _Population = _project(
                retained, self._issuer._issued_prefix(state.input_commit)
            )
            self._check_population(projection, state.input_commit)
            seal: WindowSeal | None = (
                WindowSeal(state.through, state.commit, _median(retained)) if state.sealed else None
            )
            self._check_window(projection, seal)
            return tuple(
                _snapshot_assessment(assessment)
                for assessment in self._issuer._issued_assessments(state.input_commit)
            )

    def _event_anchor(
        self, raw: object, history: bytes, context: int, segment: bytes,
        commit: int, available: dict[EventKey, RecentExplanation],
    ) -> EventKey:
        """Refuse a forged, foreign or stale cursor before reading a page."""
        if type(raw) is not _EventCursor:
            raise ValueError("terminal-event-cursor")
        try:
            cursor_history: bytes = raw.history_id
            cursor_context: int = raw.context_id
            cursor_segment: bytes = raw.clock_segment_id
            cursor_commit: int = raw.commit_seq
            cursor_key: EventKey = raw.key
            cursor_proof: object = raw._proof
        except AttributeError:
            raise ValueError("terminal-event-cursor") from None
        if (type(cursor_history) is not bytes or type(cursor_context) is not int
                or type(cursor_segment) is not bytes or type(cursor_commit) is not int
                or cursor_history != history or cursor_context != context
                or cursor_segment != segment or cursor_commit != commit
                or type(cursor_key) is not tuple or len(cursor_key) != 3):
            raise ValueError("terminal-event-cursor")
        try:
            key: EventKey = (
                _integer(cursor_key[0], 1, _MAX_INPUTS),
                _identity(cursor_key[1]),
                _integer(cursor_key[2], 1, _MAX_INPUTS),
            )
        except ValueError:
            raise ValueError("terminal-event-cursor") from None
        proof: object | None = self._issued_proofs.get(key)
        if key not in available or proof is None or proof is not cursor_proof:
            raise ValueError("terminal-event-cursor")
        return key

    def read_recent_explanations(
        self, history_id: bytes, context_id: int, clock_segment_id: bytes,
        *, limit: int, after: object = None,
    ) -> RecentExplanationPage:
        """Page checked summary facts by recording order, not event or evaluation time.

        The finite live-issuer fixture has no qualified present-time mapping;
        every published event's age remains unknown. A cursor is valid only
        while the exact committed frontier and query scope stay unchanged.
        """
        history: bytes = _identity(history_id)
        context: int = _integer(context_id, 1, 2)
        segment: bytes = _identity(clock_segment_id)
        if type(limit) is not int or not 1 <= limit <= _MAX_ASSESSMENTS:
            raise ValueError("terminal-event-limit")
        with self._transaction():
            state: _State = self._state(self._committed)
            self._check_context()
            if (history, context, segment) != (self._history, 1, _SEGMENT):
                raise ValueError("terminal-event-domain")
            if state.tip is None:
                self._check_empty_population()
                self._check_window(None, None)
            else:
                retained: tuple[RecentObservation, ...] = self._retained_population(
                    state.through, state.input_commit
                )
                projection: _Population = _project(
                    retained, self._issuer._issued_prefix(state.input_commit)
                )
                self._check_population(projection, state.input_commit)
                seal: WindowSeal | None = (
                    WindowSeal(state.through, state.commit, _median(retained))
                    if state.sealed else None
                )
                self._check_window(projection, seal)

            if state.commit != self._cursor_frontier:
                self._issued_proofs.clear()
                self._cursor_frontier = state.commit

            available: dict[EventKey, RecentExplanation] = {}
            for assessment in self._issuer._issued_assessments(state.input_commit):
                recorded: int = self._issuer._inputs.index(assessment) + 1
                original_commit: int = self._issuer._commit_for_round(assessment.round_id)
                original: TerminalBatch = self._issuer._rounds[assessment.round_id]
                event: RecentExplanation = RecentExplanation(
                    self._history, self._producer, assessment.input_seq, 1,
                    _cohort_index(original.attempts[0].started_ns) + 1,
                    EventKind.ASSESSMENT_SUMMARY, EventReason.INSUFFICIENT_EVIDENCE,
                    assessment.event_ns, _SEGMENT, ClockKind.MONOTONIC,
                    recorded, original_commit, assessment.basis_first_seq,
                    assessment.basis_last_seq, len(original.attempts),
                    Reconstruction.SUMMARY_ONLY,
                )
                available[event.key()] = event

            query: str = ("SELECT recorded_commit_seq, producer_id, event_seq "
                          "FROM diagnostic_event WHERE history_id = ? AND context_id = ?")
            values: tuple[object, ...] = (history, context)
            if after is not None:
                anchor: EventKey = self._event_anchor(
                    after, history, context, segment, state.commit, available
                )
                query += (" AND (recorded_commit_seq < ? OR "
                          "(recorded_commit_seq = ? AND (producer_id > ? OR "
                          "(producer_id = ? AND event_seq > ?))))")
                values += (anchor[0], anchor[0], anchor[1], anchor[1], anchor[2])
            rows: list[tuple[object, ...]] = self._db.execute(
                query + " ORDER BY recorded_commit_seq DESC, producer_id, event_seq LIMIT ?",
                values + (limit + 1,),
            ).fetchall()
            if any(row not in available for row in rows):
                raise ValueError("terminal-event-page")
            events: tuple[RecentExplanation, ...] = tuple(available[row] for row in rows[:limit])
            cursor: _EventCursor | None = None
            if len(rows) > limit:
                key: EventKey = events[-1].key()
                proof: object | None = self._issued_proofs.get(key)
                if proof is None:
                    proof = object()
                    self._issued_proofs[key] = proof
                cursor = _EventCursor(history, context, segment, state.commit, key, proof)
            return RecentExplanationPage(events, cursor)

    def read_recent(self, observation_id: bytes) -> RecentObservation:
        """Read an original persisted observation through the same admission boundary."""
        observation = _identity(observation_id)
        with self._transaction():
            state: _State = self._state(self._committed)
            actual = read_recent_in_transaction(
                self._db, self._history, self._producer, observation, Metric.RTT_NS, state.input_commit
            )
            if actual.input_seq > state.through:
                raise ValueError("terminal-observation-frontier")
            self._check_context()
            if actual not in self._issued_observations(state.input_commit):
                raise ValueError("terminal-observation-original")
            return actual
