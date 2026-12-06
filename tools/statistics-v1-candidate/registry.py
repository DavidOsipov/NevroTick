"""Q-S01/Q-S06 V1 source candidate; no production adapter or storage ABI.

The SQL CHECK clauses guard local shape. This code-owned registry supplies closed
codes and exact signed values for a future private write/read constructor. It
does not authenticate stored rows, validate cross-row populations, open SQLite,
choose a durability profile, or enforce a filesystem quota.
"""

from dataclasses import dataclass
from enum import IntEnum
from types import MappingProxyType


SCHEMA_MARKER = (0, 1)  # Candidate only; distinct from Q0 synthetic versions.
FINAL_WINDOW_NS = 48 * 60 * 60 * 1_000_000_000
I64_MIN = -(1 << 63)
I64_MAX = (1 << 63) - 1


class Coverage(IntEnum):
    EMPTY = 0
    KNOWN_RETAINED = 1
    INCOMPLETE = 2
    UNAVAILABLE = 3


class RecordCoverage(IntEnum):
    COMPLETE = 1
    INCOMPLETE = 2
    UNKNOWN = 3


class ProducerState(IntEnum):
    OPEN = 1
    SEALED = 2


class Protocol(IntEnum):
    NTP = 1
    NTS = 2
    ROUGHTIME = 3


class Provenance(IntEnum):
    CATALOGUE = 1
    LOCAL_DEFINITION = 2


class ContextScope(IntEnum):
    COVERAGE = 1
    TRANSPORT = 2
    PHASE_RESIDUAL = 3
    UNCERTAINTY = 4


class PathKind(IntEnum):
    UNKNOWN = 0
    DIRECT = 1
    PROXY = 2


class AddressFamily(IntEnum):
    UNKNOWN = 0
    IPV4 = 4
    IPV6 = 6


class PeerPresence(IntEnum):
    UNKNOWN = 0
    KNOWN = 1


class ClockKind(IntEnum):
    MONOTONIC = 1
    ACTIVE_AWAKE = 2


class Scale(IntEnum):
    UTC = 1
    SMEARED = 2


class ReferenceMembership(IntEnum):
    OUT = 0
    IN = 1
    UNKNOWN = 2


class BucketState(IntEnum):
    OPEN = 1
    SEALED = 2


class CalendarState(IntEnum):
    UNKNOWN = 0
    QUALIFIED = 1


class CountState(IntEnum):
    EXACT = 1
    LOWER_BOUND = 2
    UNKNOWN = 3


class Metric(IntEnum):
    RTT_NS = 1
    NTP_DELAY_NS = 2
    KE_DURATION_NS = 3
    WINDOWS_OFFSET_NS = 4
    QUALIFIED_RESIDUAL_NS = 5
    DEFINED_UNCERTAINTY_NS = 6


class ValueState(IntEnum):
    NO_VALID_VALUES = 0
    AVAILABLE = 1
    UNAVAILABLE = 2


class Stage(IntEnum):
    SCHEDULED = 1
    ADMITTED = 2
    SENT = 3
    RECEIVED = 4
    PARSED = 5
    PROTOCOL_CHECKED = 6
    ESTIMATOR_CHECKED = 7


class Outcome(IntEnum):
    NOT_REACHED = 1
    NOT_APPLICABLE = 2
    NOT_RUN = 3
    SUCCESS = 4
    PEER_TIMEOUT = 5
    LOCAL_SEND_RECEIVE_REFUSAL = 6
    BEFORE_SEND_CANCELLED = 7
    AFTER_SEND_CANCELLED = 8
    PROTOCOL_AUTH_REJECTED = 9
    UNKNOWN_COMPLETION = 10


class Absence(IntEnum):
    NOT_APPLICABLE = 1
    NOT_PRODUCED = 2
    REJECTED_INPUT = 3
    REFERENCE_CONTINUITY_UNAVAILABLE = 4
    OUTSIDE_SUMMARY_RANGE = 5
    TRANSFORMATION_FAILURE = 6
    INTENTIONALLY_NOT_RETAINED = 7


class EventKind(IntEnum):
    CONTEXT_CHANGE = 1
    ASSESSMENT_SUMMARY = 2
    OPERATIONAL_TRANSITION = 3


class EventReason(IntEnum):
    INSUFFICIENT_EVIDENCE = 1
    CONTEXT_CHANGED = 2
    COVERAGE_LOSS = 3
    UNAVAILABLE = 4


class Reconstruction(IntEnum):
    SUMMARY_ONLY = 1
    EVIDENCE_UNAVAILABLE = 2


class GapReason(IntEnum):
    CAPTURE_LOSS = 1
    STORAGE_LOSS = 2
    RETENTION = 3
    UNKNOWN_TAIL = 4


class GapPrecision(IntEnum):
    EXACT = 1
    COALESCED = 2


class WindowState(IntEnum):
    OPEN = 1
    CLOSING = 2
    SEALED = 3
    RETIRED = 4


# Tuple key names the exact SQL column. An optional code is nullable only where
# this registry says so; unlisted columns are deliberately not checked by this
# narrow helper and need the eventual full private row constructor.
_FIELDS = {
    ("q_meta", "coverage_state"): (Coverage, False),
    ("producer_frontier", "state"): (ProducerState, False),
    ("source_snapshot", "protocol"): (Protocol, False),
    ("source_snapshot", "provenance_kind"): (Provenance, False),
    ("aggregate_context", "scope"): (ContextScope, False),
    ("aggregate_context", "path_kind"): (PathKind, False),
    ("aggregate_context", "address_family"): (AddressFamily, False),
    ("aggregate_context", "peer_presence"): (PeerPresence, False),
    ("aggregate_context", "clock_kind"): (ClockKind, True),
    ("aggregate_context", "scale_id"): (Scale, True),
    ("aggregate_context", "source_in_reference"): (ReferenceMembership, True),
    ("quality_bucket", "clock_kind"): (ClockKind, False),
    ("quality_bucket", "state"): (BucketState, False),
    ("quality_bucket", "coverage_state"): (RecordCoverage, False),
    ("quality_bucket", "calendar_state"): (CalendarState, False),
    ("bucket_coverage", "missing_count_state"): (CountState, False),
    ("metric_summary", "metric_id"): (Metric, False),
    ("metric_summary", "value_state"): (ValueState, False),
    ("stage_outcome_count", "stage"): (Stage, False),
    ("stage_outcome_count", "outcome"): (Outcome, False),
    ("metric_absence_count", "reason"): (Absence, False),
    ("diagnostic_event", "event_kind"): (EventKind, False),
    ("diagnostic_event", "reason"): (EventReason, False),
    ("diagnostic_event", "clock_kind"): (ClockKind, False),
    ("diagnostic_event", "reconstruction_state"): (Reconstruction, False),
    ("coverage_gap", "count_state"): (CountState, False),
    ("coverage_gap", "reason"): (GapReason, False),
    ("coverage_gap", "precision"): (GapPrecision, False),
    ("aggregation_window", "metric_id"): (Metric, False),
    ("aggregation_window", "clock_kind"): (ClockKind, False),
    ("aggregation_window", "state"): (WindowState, False),
    ("aggregation_window", "coverage_state"): (RecordCoverage, False),
    ("recent_observation", "metric_id"): (Metric, False),
    ("recent_observation", "clock_kind"): (ClockKind, False),
    ("recent_observation", "absence_reason"): (Absence, True),
}
CODE_FIELDS = MappingProxyType(_FIELDS)

METRIC_SIGNED: MappingProxyType[Metric, bool] = MappingProxyType({
    Metric.RTT_NS: False,
    # The four-timestamp raw expression can be negative; interpretation is separate.
    Metric.NTP_DELAY_NS: True,
    Metric.KE_DURATION_NS: False,
    Metric.WINDOWS_OFFSET_NS: True,
    Metric.QUALIFIED_RESIDUAL_NS: True,
    Metric.DEFINED_UNCERTAINTY_NS: False,
})

# These are distinct populations. Query/retirement owners must never combine
# recent raw rows with a sealed final row as if both were independent samples.
POPULATION_ROLE = MappingProxyType({
    "recent_observation": "recent_raw",
    "metric_summary": "short_preliminary",
    "aggregation_window": "disjoint_final",
})

# Charge all simultaneous Q-owned objects, including delete-pending/held bytes.
# A category list is not an I/O interceptor or a selected numeric allocation.
Q_FAMILY_CLASSES = frozenset({
    "main_and_indexes", "active_journal_or_wal_and_shm", "temporary",
    "staging", "retired_or_reader_held", "migration_and_recovery",
    "transaction_cleanup_recovery_reserve",
})
UNSELECTED_PROFILES = frozenset({
    "numeric_B_Q_and_component_allowances", "quota_aware_native_growth_owner",
    "journal_and_synchronization", "loss_and_required_durability",
    "supported_cycle_and_retry_workload", "late_cutoff", "short_bucket_width",
    "older_final_summary_horizon", "even_median_presentation",
    "calendar_and_cross_restart_chronology", "row_context_queue_reader_work_caps",
    "diagnostic_event_variant_state_admission",
})

# The DDL reserves these two columns as NULL-only. A future event variant needs
# a separately reviewed code set, presence rule, and typed reader/writer.
EVENT_RESERVED_NULL_FIELDS = frozenset({"old_state", "new_state"})


def checked_code(table: str, column: str, raw: object) -> IntEnum | None:
    """Admit one registered code; unknown field/type/value fails closed."""
    try:
        enum_type, nullable = CODE_FIELDS[(table, column)]
    except KeyError as exc:
        raise ValueError("unknown candidate code field") from exc
    if raw is None and nullable:
        return None
    if type(raw) is enum_type:
        return raw
    if type(raw) is not int:  # Reject bool and unrelated IntEnum types.
        raise ValueError("invalid candidate code type")
    try:
        return enum_type(raw)
    except ValueError as exc:
        raise ValueError("unknown candidate code") from exc


def _signed_i64(value: object) -> int:
    if type(value) is not int or not I64_MIN <= value <= I64_MAX:
        raise ValueError("expected exact signed i64")
    return value


@dataclass(frozen=True)
class RecentValue:
    """One checked exact metric value or explicit absence; no SQL/write effect."""

    metric: Metric
    value_ns: int | None
    absence: Absence | None

    def __post_init__(self) -> None:
        if type(self.metric) is not Metric:
            raise ValueError("invalid metric")
        if (self.value_ns is None) == (self.absence is None):
            raise ValueError("value and absence must be exclusive")
        if self.value_ns is not None:
            _signed_i64(self.value_ns)
            if self.value_ns < 0 and not METRIC_SIGNED[self.metric]:
                raise ValueError("negative value for nonnegative metric")
        elif type(self.absence) is not Absence:
            raise ValueError("invalid absence")


@dataclass(frozen=True)
class MedianPair:
    """Lossless central endpoints; no even-count interpolation rule selected."""

    lower_ns: int
    upper_ns: int

    def __post_init__(self) -> None:
        if _signed_i64(self.lower_ns) > _signed_i64(self.upper_ns):
            raise ValueError("median endpoints out of order")
