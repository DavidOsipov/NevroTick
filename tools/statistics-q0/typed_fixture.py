"""Private, inert Q-S01 fixture boundary; no SQLite import, writer or live authority.

All SQL requests are code-owned text plus bound data. Reads and transformed
outputs re-enter admission. Python privacy is conventional: this is not an
unforgeable capability or a production Rust construction/privacy guarantee.
"""

from __future__ import annotations

from dataclasses import dataclass
from fractions import Fraction
from typing import Final

import general_moments as general


_I64_MAX: Final[int] = (1 << 63) - 1
_QUERY_LIMIT: Final[int] = 16  # Synthetic profile only; not a product default.
_FACT_LIMIT: Final[int] = 32
_ABSENCE_CODES: Final[tuple[tuple[int, str], ...]] = (
    (1, "not-applicable"), (2, "not-produced"), (3, "rejected-input"),
    (4, "reference-continuity-unavailable"), (5, "outside-summary-range"),
    (6, "transformation-failure"), (7, "intentionally-not-retained"),
)
_VALUE_CODES: Final[tuple[tuple[int, str], ...]] = (
    (0, "no-valid-values"), (1, "available"), (2, "unavailable"),
)
_SCOPE_CODES: Final[tuple[tuple[int, str], ...]] = ((1, "coverage"), (2, "transport"))
_COVERAGE_CODES: Final[tuple[tuple[int, str], ...]] = (
    (1, "complete"), (2, "incomplete"), (3, "unknown"),
)
_METRIC_CODES: Final[tuple[tuple[int, str], ...]] = ((1, "rtt-ns"),)


@dataclass(frozen=True)
class _Profile:
    """Closed fixture schema/representation/evaluator selection, not caller DDL."""

    schema: tuple[int, int]
    representation: int
    evaluator: int


_LEGACY_PROFILE: Final[_Profile] = _Profile((1, 0), 1, 1)
_GENERAL_PROFILE: Final[_Profile] = _Profile((1, 1), 2, 1)


def _profile(schema: object, representation: object, evaluator: object) -> _Profile:
    """Refuse unknown, cross-profile and Boolean revision substitutions."""
    part: object
    if (type(schema) is not tuple or len(schema) != 2
            or any(type(part) is not int for part in schema)
            or type(representation) is not int or type(evaluator) is not int):
        raise ValueError("unsupported-profile")
    candidate: _Profile = _Profile(schema, representation, evaluator)
    if candidate == _LEGACY_PROFILE:
        return _LEGACY_PROFILE
    if candidate == _GENERAL_PROFILE:
        return _GENERAL_PROFILE
    raise ValueError("unsupported-profile")


def _checked_profile(value: _Profile) -> _Profile:
    if type(value) is not _Profile:
        raise ValueError("profile-type")
    return _profile(value.schema, value.representation, value.evaluator)


def _integer(value: object, minimum: int = 0) -> int:
    if type(value) is not int or not minimum <= value <= _I64_MAX:
        raise ValueError("integer-type-or-range")
    return value


def _blob(value: object, length: int) -> bytes:
    if type(value) is not bytes or len(value) != length:
        raise ValueError("identity-type-or-length")
    return value


def _version(value: object, profile: _Profile = _LEGACY_PROFILE) -> tuple[int, int]:
    selected: _Profile = _checked_profile(profile)
    if (type(value) is not tuple or len(value) != 2
            or type(value[0]) is not int or type(value[1]) is not int or value != selected.schema):
        raise ValueError("unsupported-schema")
    return selected.schema


def _path(value: object) -> tuple[int, int, bytes | None, int | None, int]:
    if type(value) is not tuple or len(value) != 5:
        raise ValueError("path-shape")
    kind: int = _integer(value[0])
    family: int = _integer(value[1])
    presence: int = _integer(value[4])
    if kind not in (0, 1, 2) or presence not in (0, 1):
        raise ValueError("path-code")
    if presence == 0:
        if family != 0 or value[2] is not None or value[3] is not None:
            raise ValueError("unknown-peer-presence")
        return kind, family, None, None, presence
    if family not in (4, 6):
        raise ValueError("address-family")
    address: bytes = _blob(value[2], 4 if family == 4 else 16)
    port: int = _integer(value[3], 1)
    if port > 65535:
        raise ValueError("port-range")
    return kind, family, address, port, presence


def _text(value: object, maximum: int, empty: bool = False) -> str:
    if type(value) is not str or (not empty and not value):
        raise ValueError("text-type-or-presence")
    if len(value) > maximum:
        raise ValueError("text-size-or-control")
    try:
        encoded: bytes = value.encode("utf-8")
    except UnicodeEncodeError:
        raise ValueError("text-encoding") from None
    if len(encoded) > maximum or any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in value):
        raise ValueError("text-size-or-control")
    return value  # No truncation or new identity normalization policy.


def _source_request(raw: tuple[object, ...], expected_history: object) -> tuple[str, tuple[object, ...]]:
    if type(raw) is not tuple or len(raw) != 7:
        raise ValueError("source-shape")
    row: tuple[object, ...] = (
        _blob(raw[0], 16), _integer(raw[1], 1), _text(raw[2], 128),
        _text(raw[3], 128), _text(raw[4], 128), _blob(raw[5], 32), _text(raw[6], 128, True),
    )
    if row[0] != _blob(expected_history, 16):
        raise ValueError("source-generation")
    return ("INSERT INTO source_snapshot (history_id,source_id,definition_namespace,"
            "logical_source,endpoint_id,definition_digest,label) VALUES (?,?,?,?,?,?,?)", row)


@dataclass(frozen=True)
class _Context:
    history: bytes
    identifier: int
    source: int
    scope: int
    evaluator: int
    network: bytes
    path: tuple[int, int, bytes | None, int | None, int]
    profile: bytes
    segment: bytes
    frame: bytes


def _context(raw: tuple[object, ...]) -> _Context:
    if type(raw) is not tuple or len(raw) != 10:
        raise ValueError("context-shape")
    history: bytes = _blob(raw[0], 16)
    identifier: int = _integer(raw[1], 1)
    source: int = _integer(raw[2], 1)
    scope: int = _integer(raw[3], 1)
    evaluator: int = _integer(raw[4], 1)
    if scope not in (1, 2) or evaluator != 1:
        raise ValueError("unsupported-context-code")
    return _Context(history, identifier, source, scope, evaluator,
                    _blob(raw[5], 16), _path(raw[6]), _blob(raw[7], 32),
                    _blob(raw[8], 16), _blob(raw[9], 32))


def _context_row(value: _Context) -> tuple[object, ...]:
    # Reconstruct through the same rule even after direct dataclass construction.
    if type(value) is not _Context:
        raise ValueError("context-type")
    raw: tuple[object, ...] = (
        value.history, value.identifier, value.source, value.scope, value.evaluator,
        value.network, value.path, value.profile, value.segment, value.frame,
    )
    _context(raw)
    return raw


def _context_request(raw: tuple[object, ...], source: tuple[object, ...],
                     existing: tuple[_Context, ...]) -> tuple[str, tuple[object, ...]]:
    value: _Context = _context(raw)
    source_row: tuple[object, ...] = _source_request(source, value.history)[1]
    if source_row[1] != value.source:
        raise ValueError("context-source")
    if type(existing) is not tuple or len(existing) > _QUERY_LIMIT:
        raise ValueError("context-registry-bound")
    prior: _Context
    for prior in existing:
        prior_row: tuple[object, ...] = _context_row(prior)
        if (prior.history == value.history and prior.identifier == value.identifier
                or prior_row[:1] + prior_row[2:] == raw[:1] + raw[2:]):
            raise ValueError("duplicate-or-redefined-context")
    row: tuple[object, ...] = _context_row(value)
    return ("INSERT INTO aggregate_context (history_id,context_id,source_id,scope,"
            "evaluator_revision,network_id,path_kind,address_family,remote_address,remote_port,"
            "peer_presence,protocol_profile_digest,clock_segment_id,metric_frame) "
            "VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)", row[:6] + value.path + row[7:])


def _bucket_request(raw: tuple[object, ...], context: _Context,
                    profile: _Profile = _LEGACY_PROFILE) -> tuple[str, tuple[object, ...]]:
    _context_row(context)
    if type(raw) is not tuple or len(raw) != 12 or context.scope != 1:
        raise ValueError("bucket-shape-or-scope")
    history: bytes = _blob(raw[0], 16)
    bucket: int = _integer(raw[1], 1)
    producer: bytes = _blob(raw[2], 16)
    coverage: int = _integer(raw[3], 1)
    first: int = _integer(raw[4], 1)
    last: int = _integer(raw[5], 1)
    start: int = _integer(raw[6])
    end: int = _integer(raw[7])
    observation: int | None = None if raw[8] is None else _integer(raw[8])
    state: int = _integer(raw[9], 1)
    commit: int = _integer(raw[10], 1)
    if (history != context.history or coverage != context.identifier or last < first
            or end <= start or state not in (1, 2, 3)):
        raise ValueError("bucket-key-range-or-version")
    _version(raw[11], profile)
    # Version belongs to the admission envelope, not an extra SQL column.
    row: tuple[object, ...] = (history, bucket, producer, coverage, first, last, start,
                              end, observation, state, commit)
    return ("INSERT INTO quality_bucket (history_id,bucket_id,producer_id,coverage_context_id,"
            "first_input_seq,last_input_seq,cohort_start_ns,cohort_end_ns,last_observation_ns,"
            "coverage_state,last_commit_seq) VALUES (?,?,?,?,?,?,?,?,?,?,?)", row)


def _compatible(coverage: _Context, metric: _Context) -> None:
    _context(_context_row(coverage))
    _context(_context_row(metric))
    if coverage.scope != 1 or metric.scope != 2:
        raise ValueError("wrong-scope")
    if (coverage.history, coverage.source, coverage.evaluator, coverage.network,
        coverage.path, coverage.profile, coverage.segment, coverage.frame) != (
        metric.history, metric.source, metric.evaluator, metric.network,
        metric.path, metric.profile, metric.segment, metric.frame):
        raise ValueError("incompatible-subject-or-frame")


def _metric(raw: tuple[object, ...], coverage: _Context, metric: _Context,
            expected_bucket: int, absences: tuple[tuple[object, object], ...],
            profile: _Profile = _LEGACY_PROFILE) -> tuple[object, ...]:
    """Admit one complete summary plus absence children; no partial publication.

    Exact SQL column order is shared by the two separately selected fixture
    schemas. Legacy revision 1 retains zero/one-value semantics; revision 2
    admits the frozen bounded general profile, without upgrading legacy rows.
    """
    _compatible(coverage, metric)
    selected: _Profile = _checked_profile(profile)
    if type(raw) is not tuple or len(raw) != 13:
        raise ValueError("metric-shape")
    history: bytes = _blob(raw[0], 16)
    bucket: int = _integer(raw[1], 1)
    kind: int = _integer(raw[2], 1)
    context: int = _integer(raw[3], 1)
    population: int = _integer(raw[4])
    valid: int = _integer(raw[5])
    revision: int = _integer(raw[11], 1)
    state: int = _integer(raw[12])
    if (history != coverage.history or bucket != _integer(expected_bucket, 1)
            or kind != 1 or context != metric.identifier or revision != selected.representation
            or metric.evaluator != selected.evaluator
            or state not in (0, 1, 2) or valid > population):
        raise ValueError("metric-key-code-or-count")
    if type(absences) is not tuple or len(absences) > 7:
        raise ValueError("absence-bound")
    seen: set[int] = set()
    missing: int = 0
    item: tuple[object, object]
    for item in absences:
        if type(item) is not tuple or len(item) != 2:
            raise ValueError("absence-shape")
        reason: int = _integer(item[0], 1)
        count: int = _integer(item[1], 1)
        if reason not in range(1, 8) or reason in seen:
            raise ValueError("absence-code-or-duplicate")
        seen.add(reason)
        missing = _integer(missing + count)
    if _integer(valid + missing) != population:
        raise ValueError("metric-population")
    fields: tuple[object, ...] = raw[6:11]
    if state == 1:
        minimum: int = _integer(raw[6])
        maximum: int = _integer(raw[7])
        anchor: int = _integer(raw[8])
        if selected == _GENERAL_PROFILE:
            general._admit(valid, minimum, maximum, anchor, raw[9], raw[10])
        elif (valid != 1 or minimum != maximum or minimum != anchor
              or type(raw[9]) is not float or raw[9] != 0.0
              or type(raw[10]) is not float or raw[10] != 0.0):
            raise ValueError("unsupported-moments")
    elif (any(value is not None for value in fields) or (state == 0 and valid != 0)
          or (state == 2 and valid <= 1)):
        raise ValueError("conditional-presence")
    return raw


# Thirteen database columns; schema version is a separately checked envelope.
_INSERT_METRIC: Final[str] = """INSERT INTO metric_summary
(history_id,bucket_id,metric_id,metric_context_id,population_count,valid_count,
min_ns,max_ns,anchor_ns,mean_delta_ns,m2_ns2,representation_revision,value_state)
VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)"""


def _metric_request(raw: tuple[object, ...], coverage: _Context, metric: _Context,
                    bucket: int, absences: tuple[tuple[object, object], ...],
                    profile: _Profile = _LEGACY_PROFILE) -> tuple[str, tuple[object, ...]]:
    admitted: tuple[object, ...] = _metric(raw, coverage, metric, bucket, absences, profile)
    return _INSERT_METRIC, admitted


_READ_METRIC: Final[str] = """SELECT m.history_id,m.bucket_id,m.metric_id,m.metric_context_id,
m.population_count,m.valid_count,m.min_ns,m.max_ns,m.anchor_ns,m.mean_delta_ns,
m.m2_ns2,m.representation_revision,m.value_state,
c.history_id,c.context_id,c.source_id,c.scope,c.evaluator_revision,c.network_id,
c.path_kind,c.address_family,c.remote_address,c.remote_port,c.peer_presence,
c.protocol_profile_digest,c.clock_segment_id,c.metric_frame,
t.history_id,t.context_id,t.source_id,t.scope,t.evaluator_revision,t.network_id,
t.path_kind,t.address_family,t.remote_address,t.remote_port,t.peer_presence,
t.protocol_profile_digest,t.clock_segment_id,t.metric_frame,
b.coverage_state,b.last_observation_ns,q.schema_major,q.schema_minor
FROM metric_summary AS m JOIN quality_bucket AS b
ON b.history_id=m.history_id AND b.bucket_id=m.bucket_id
JOIN aggregate_context AS c ON c.history_id=b.history_id AND c.context_id=b.coverage_context_id
JOIN aggregate_context AS t ON t.history_id=m.history_id AND t.context_id=m.metric_context_id
JOIN source_snapshot AS s ON s.history_id=t.history_id AND s.source_id=t.source_id
JOIN q_meta AS q ON q.history_id=m.history_id
WHERE m.history_id=? AND m.metric_context_id=? AND m.bucket_id>?
ORDER BY m.bucket_id LIMIT ?"""


def _query(history: object, context: object, after_bucket: object, limit: object) -> tuple[str, tuple[object, ...]]:
    count: int = _integer(limit, 1)
    if count > _QUERY_LIMIT:
        raise ValueError("query-bound")
    return _READ_METRIC, (_blob(history, 16), _integer(context, 1), _integer(after_bucket), count)


@dataclass(frozen=True)
class _Advisory:
    history: bytes
    schema: tuple[int, int]
    evaluator: int
    coverage: int
    original_observation_ns: int | None
    population: int
    valid: int
    anchor_ns: int | None
    mean_delta_ns: float | None
    status: str
    unavailability_reason: str | None
    age: str = "unknown"  # No qualified current mapping is supplied here.
    min_ns: int | None = None
    max_ns: int | None = None
    m2_ns2: float | None = None
    representation_revision: int = 1
    mean_codec_abs_error_ns: Fraction | None = None
    m2_codec_abs_error_ns2: Fraction | None = None
    truth: str = "unavailable"
    original_identity_proof: str = "unavailable"
    authentication: str = "unavailable"
    eligibility: str = "unavailable"
    clock_authority: str = "unavailable"


def _project(raw: tuple[object, ...], coverage: _Context, metric: _Context,
             bucket: int, absences: tuple[tuple[object, object], ...],
             coverage_state: object, observation_ns: object, schema_version: object,
             profile: _Profile = _LEGACY_PROFILE) -> _Advisory:
    selected: _Profile = _checked_profile(profile)
    checked: tuple[object, ...] = _metric(raw, coverage, metric, bucket, absences, selected)
    state: int = _integer(coverage_state, 1)
    if state not in (1, 2, 3):
        raise ValueError("coverage-code")
    observation: int | None = None if observation_ns is None else _integer(observation_ns)
    version: tuple[int, int] = _version(schema_version, selected)
    reason: str | None = "moments-profile-unqualified" if checked[12] == 2 else None
    bounded_available: bool = selected == _GENERAL_PROFILE and checked[12] == 1
    return _Advisory(coverage.history, version, metric.evaluator, state, observation,
                     checked[4], checked[5], checked[8], checked[9],
                     ("no-valid-values", "available", "unavailable")[checked[12]], reason,
                     min_ns=checked[6], max_ns=checked[7], m2_ns2=checked[10],
                     representation_revision=selected.representation,
                     mean_codec_abs_error_ns=general._MEAN_ERROR_NS if bounded_available else None,
                     m2_codec_abs_error_ns2=general._M2_ERROR_NS2 if bounded_available else None)


def _read_row(raw: tuple[object, ...], expected_history: object, expected_context: object,
              absences: tuple[tuple[object, object], ...],
              profile: _Profile = _LEGACY_PROFILE) -> _Advisory:
    """Admit actual query fields, including both stored context bindings.

    Absence children must come from the same bounded key-bound read transaction;
    an executable adapter must establish that snapshot/custody before use.
    """
    if type(raw) is not tuple or len(raw) != 45:
        raise ValueError("query-row-shape")
    coverage_row: tuple[object, ...] = raw[13:27]
    metric_row: tuple[object, ...] = raw[27:41]
    coverage: _Context = _context(coverage_row[:6] + (coverage_row[6:11],) + coverage_row[11:])
    metric: _Context = _context(metric_row[:6] + (metric_row[6:11],) + metric_row[11:])
    if metric.history != _blob(expected_history, 16) or metric.identifier != _integer(expected_context, 1):
        raise ValueError("query-generation-or-context")
    return _project(raw[:13], coverage, metric, _integer(raw[1], 1), absences,
                    raw[41], raw[42], raw[43:45], profile)


def _terminal_interval(history: object, producer: object, committed_through: object,
                       facts: tuple[tuple[object, object, object, object], ...],
                       previously_seen: frozenset[bytes]) -> tuple[bytes, bytes, bytes, tuple[tuple[object, ...], ...]]:
    """Validate a supplied synthetic terminal handoff, never assign observation time.

    Facts are (ingestion_seq, distinct_fact_id, attempt_id, original_ns). The
    caller supplies already serialized contiguous intervals and prior identities.
    This is not durable deduplication, registration, a queue or scheduler.
    """
    generation: bytes = _blob(history, 16)
    incarnation: bytes = _blob(producer, 16)
    frontier: int = _integer(committed_through)
    if type(facts) is not tuple or not 1 <= len(facts) <= _FACT_LIMIT:
        raise ValueError("terminal-fact-bound")
    if type(previously_seen) is not frozenset or len(previously_seen) > _FACT_LIMIT:
        raise ValueError("prior-fact-bound")
    seen: set[bytes] = {_blob(value, 16) for value in previously_seen}
    admitted: list[tuple[object, ...]] = []
    item: tuple[object, object, object, object]
    for item in facts:
        if type(item) is not tuple or len(item) != 4:
            raise ValueError("terminal-fact-shape")
        sequence: int = _integer(item[0], 1)
        identity: bytes = _blob(item[1], 16)
        if sequence != _integer(frontier + len(admitted) + 1, 1) or identity in seen:
            raise ValueError("noncontiguous-or-duplicate-fact")
        seen.add(identity)
        admitted.append((sequence, identity, _blob(item[2], 16), _integer(item[3])))
    first: int = admitted[0][0]
    last: int = admitted[-1][0]
    batch: bytes = first.to_bytes(8, "big") + last.to_bytes(8, "big")
    return generation, incarnation, batch, tuple(admitted)
