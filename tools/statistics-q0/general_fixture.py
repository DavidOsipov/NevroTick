"""Bounded immutable original synthetic facts → checked general RTT family.

Facts carry original synthetic identities and complete transport contexts. Those
labels are checked for consistency/uniqueness, never treated as authenticated
provenance. No persisted-summary merge, subtraction or re-anchor API exists.
Python privacy is conventional; this is not an unforgeable production capability.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Final

import general_moments as numeric
import typed_fixture as boundary


_POPULATION_LIMIT: Final[int] = 200


@dataclass(frozen=True)
class _Fact:
    identity: bytes
    context: boundary._Context
    rtt_ns: int | None
    absence: int | None


def _fact(identity: object, context: boundary._Context, rtt_ns: object,
          absence: object) -> _Fact:
    """Check one original value/absence fact; no observation time is assigned."""
    identifier: bytes = boundary._blob(identity, 16)
    boundary._context_row(context)
    if context.scope != 2:
        raise ValueError("general-fact-scope")
    value: int | None = None if rtt_ns is None else boundary._integer(rtt_ns)
    reason: int | None = None if absence is None else boundary._integer(absence, 1)
    if ((value is None) == (reason is None)
            or (reason is not None and reason not in range(1, 8))):
        raise ValueError("general-fact-presence-or-reason")
    return _Fact(identifier, context, value, reason)


def _population(bucket: object, coverage: boundary._Context,
                transport: boundary._Context, facts: tuple[_Fact, ...]
                ) -> tuple[tuple[object, ...], tuple[tuple[int, int], ...]]:
    """Prepare one immutable original population through actual typed admission.

    At most 200 facts are inspected and 184 valid RTTs retained. Any duplicate,
    incompatible context or unsupported numeric domain refuses before SQL.
    Empty and all-absent populations remain explicit, never invented zero data.
    """
    boundary._compatible(coverage, transport)
    identifier: int = boundary._integer(bucket, 1)
    if type(facts) is not tuple or len(facts) > _POPULATION_LIMIT:
        raise ValueError("general-fact-bound")
    seen: set[bytes] = set()
    values: list[int] = []
    missing: dict[int, int] = {}
    raw: _Fact
    for raw in facts:
        if type(raw) is not _Fact:
            raise ValueError("general-fact-type")
        checked: _Fact = _fact(raw.identity, raw.context, raw.rtt_ns, raw.absence)
        if checked.context != transport or checked.identity in seen:
            raise ValueError("general-duplicate-or-context")
        seen.add(checked.identity)
        if checked.rtt_ns is not None:
            values.append(checked.rtt_ns)
            if len(values) > numeric._VALID_LIMIT:
                raise ValueError("general-value-bound")
        else:
            reason: int = boundary._integer(checked.absence, 1)
            missing[reason] = missing.get(reason, 0) + 1
    fields: tuple[object, ...] = (None, None, None, None, None)
    state: int = 0
    if values:
        fields = numeric._moments(tuple(values))
        state = 1
    row: tuple[object, ...] = (
        coverage.history, identifier, 1, transport.identifier, len(facts), len(values),
    ) + fields + (2, state)
    absences: tuple[tuple[int, int], ...] = tuple(sorted(missing.items()))
    request: tuple[str, tuple[object, ...]] = boundary._metric_request(
        row, coverage, transport, identifier, absences, boundary._GENERAL_PROFILE)
    return request[1], absences
