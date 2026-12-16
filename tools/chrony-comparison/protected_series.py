# SPDX-License-Identifier: GPL-2.0-only
"""Private C91 and C94 comparisons for disposable, isolated Linux test builds.

The driver owns file custody, successful process results and their digest pins.
This module performs no I/O. Never log records, exact targets or derived dates.
Only the guarded C91 worker and its two published limit cases are inputs.
"""

from dataclasses import dataclass
from fractions import Fraction
from hashlib import sha256
import math
import struct


def require(valid: bool, reason: str) -> None:
    """Reject a failed precondition without including its operands."""
    if not valid:
        raise ValueError(reason)


def instrument(worker: str) -> str:
    """Add one observer in the private copy. Refuse missing or repeated sites."""
    prefix: str
    marker: str
    body: str
    prefix, marker, body = worker.partition("mod history_worker {")
    require(bool(marker) and marker not in body, "worker module")
    require("protected_series" not in worker, "already instrumented")
    edits: tuple[tuple[str, str], ...] = (
        ("    type Trace = ();", "    type Trace = super::protected_series::Row;"),
        ("rows[index] = Some((row, ()));",
         """rows[index] = Some((
                                    row,
                                    super::protected_series::capture(
                                        receipts, index, &value, &timing, self.readings[index],
                                        closing, ages[index],
                                    )?,
                                ));"""),
        ('                "changed contributor cutoff"\n            );\n        }',
         """                "changed contributor cutoff"
            );
        }
        if (case, action) == (Case::AgeLimit, Closing::Equal)
            || (case, action) == (Case::Healthy, Closing::ReceiveLimit)
        {
            super::protected_series::export(
                rows, at, remaining, cutoff, mapping_end, case == Case::AgeLimit,
            )?;
        }"""),
    )
    old: str
    new: str
    for old, new in edits:
        require(body.count(old) == 1, "worker site")
        body = body.replace(old, new)
    return prefix + marker + body + """
/// Isolated C91 measurement observation.
#[path = "protected_series.rs"]
mod protected_series;
"""


def instrument_delayed_middle(worker: str) -> str:
    """Delay read readiness for the middle packet in a disposable comparison.

    Keep the write ready and the original send, receive, cutoff and quality
    observations. Scheduling can still erase the intended weight contrast.
    Refuse missing, duplicate or previously instrumented sites.
    """
    observed: str = instrument(worker)
    prefix: str
    marker: str
    body: str
    prefix, marker, body = observed.partition("mod history_worker {")
    site: str = "                        let mut script: Script = Script::new(ScriptSend::Full, reads);"
    require(body.count(site) == 1, "middle readiness site")
    delay: str = """
                        if matches!(self.case, Case::Healthy | Case::AgeLimit) {
                            use crate::nts_ke_experiment::datagram::tests::ScriptReady;
                            let due: Instant = Instant::now()
                                .checked_add(Duration::from_millis(4))
                                .ok_or(Failure::Deadline)?;
                            script.ready.push_back(ScriptReady::Ready);
                            script.ready.push_back(ScriptReady::After(due));
                        }"""
    return prefix + marker + body.replace(site, site + delay)


def instrument_advertised_middle(worker: str) -> str:
    """Choose the signed middle quality reply only for the delayed ReceiveLimit trial.

    Retain the original acceptance-limited series. Refuse changed selection
    sites so the preparation, readiness delay and exporter cannot diverge.
    """
    observed: str = instrument_delayed_middle(worker)
    edits: tuple[tuple[str, str], ...] = (
        ("let case: Case = if action == Closing::AcceptanceLate {",
         """let case: Case = if action == Closing::ReceiveLimit {
                Case::Advertised
            } else if action == Closing::AcceptanceLate {"""),
        ("if matches!(self.case, Case::Healthy | Case::AgeLimit) {",
         "if matches!(self.case, Case::Healthy | Case::AgeLimit | Case::Advertised) {"),
        ("|| (case, action) == (Case::Healthy, Closing::ReceiveLimit)",
         "|| (case, action) == (Case::Advertised, Closing::ReceiveLimit)"),
    )
    old: str
    new: str
    for old, new in edits:
        require(observed.count(old) == 1, "advertised selection")
        observed = observed.replace(old, new)
    return observed


def advertised_replay(replay: str) -> str:
    """Bind the disposable Core reader to this trial independently of the exported fields."""
    marker: str = "const ADVERTISED_RECEIVE: bool = false;"
    require(replay.count(marker) == 1, "advertised replay")
    return replay.replace(marker, "const ADVERTISED_RECEIVE: bool = true;")


@dataclass(frozen=True, slots=True, repr=False)
class Point:
    """One privately checked row in half nanoseconds and exact phase units."""

    midpoint: int
    phase: int
    peer: float


def quality(wall_ns: int, *, advertised: bool = False) -> bytes:
    """Reconstruct each rounded component from the wall span and literal reply claims."""
    require(type(advertised) is bool, "case")
    elapsed: Fraction = Fraction(wall_ns, 10**9)
    server: Fraction = Fraction(0x1111111111111111, 1 << 32)
    local: float = float(elapsed)
    raw: float = float(elapsed - server)
    precision: float = 513 / 524288 if advertised else 1025 / 1024
    delay: float = max(abs(raw), precision)
    dispersion: float = max(precision, 1 / 256) + abs(local) / 64
    distance: float = delay / 2 + dispersion
    root_delay: float = delay + (0xCAFE4321 / 65536 if advertised else 0)
    root_dispersion: float = dispersion + (0xA0B09080 / 65536 if advertised else 0)
    return struct.pack("<9d", local, raw, precision, delay, dispersion, distance,
                       root_delay, root_dispersion, root_delay / 2 + root_dispersion)


def observations(data: bytes, *, acceptance: bool, advertised: bool = False) -> tuple[list[Point], int]:
    """Check the complete series and redundant clock relations before fitting."""
    require(type(data) is bytes and len(data) == 672, "extent")
    require(type(acceptance) is bool and type(advertised) is bool and not (advertised and acceptance), "case")
    published: int
    deadline: int
    mapping_end: int
    through: list[int]
    published, deadline, mapping_end, *through = struct.unpack_from("<6Q", data, 624)
    # Both comparison runs bind the same job and mapping end before submission.
    require(deadline == mapping_end and published < deadline <= 2 * 10**9, "end")
    rows: list[Point] = []
    previous: int = 0
    readings: list[int] = []
    terminal: int | None = None
    ordinal: int
    for ordinal in range(1, 4):
        record: bytes = data[(ordinal - 1) * 208:ordinal * 208]
        key: int
        owner: int
        send: int
        lead: int
        mid: int
        tail: int
        accepted: int
        commit: int
        own: int
        common: int
        acquisition: int
        individual: int
        elapsed: int
        age: int
        (key, owner, send, lead, mid, tail, accepted, commit, own, common,
         acquisition, individual, elapsed, age) = struct.unpack_from("<14Q", record)
        require((key, owner) == (ordinal, 1), "identity")
        require(previous <= send < lead <= tail <= accepted <= commit <= own <= common, "order")
        require(mid == send + lead, "midpoint")
        require(accepted - tail == acquisition and own - tail == individual
                and common - accepted == elapsed and common - tail == age, "age")
        receive_end: int = tail + (2 if acceptance else 1) * 10**9
        accept_end: int = accepted + 10**9
        last: int = min(receive_end, accept_end, deadline - 1, mapping_end - 1)
        require(through[ordinal - 1] == last, "cutoff")
        if ordinal == 1:
            require(published == last and (
                accept_end < receive_end if acceptance else receive_end < accept_end
            ), "publication")
        else:
            require(published < last, "publication")
        require(terminal is None or common == terminal, "terminal")
        previous, terminal = commit, common
        readings.append(own)
        phase: int = int.from_bytes(record[112:128], "little", signed=True)
        wall: int = int.from_bytes(record[128:136], "little", signed=True)
        stamps: tuple[int, int] = ((0x445566778899AABB, 0x5566778899AABBCC) if ordinal == 2
                                  else (0x2233445566778899, 0x33445566778899AA))
        # The worker separately compares both original wall readings. Here the
        # phase and signed difference must encode two integral era-zero readings.
        total: int
        remainder: int
        total, remainder = divmod(sum(stamps) * 10**9 - phase, 1 << 32)
        require(remainder == 0 and (total - wall) % 2 == 0
                and abs(wall) <= total < (2 << 32) * 10**9 - abs(wall), "phase")
        require(record[136:] == quality(wall, advertised=advertised and ordinal == 2), "quality")
        rows.append(Point(mid, phase, struct.unpack_from("<d", record, 176)[0]))
    require(previous <= readings[0] and readings[0] + 3 == readings[1]
            and readings[2] == terminal, "processing")
    if acceptance:
        require(readings[1] < readings[2] == published, "processing")
    else:
        require(readings[1] == readings[2] < published, "processing")
    require(rows[2].phase // 10**9 <= -(1 << 64), "anchor range")
    return rows, published


def bounds(value: Fraction, *, root: bool = False) -> bytes:
    """Bracket an exact target by adjacent doubles, proving both inequalities."""
    candidate: float = math.sqrt(float(value)) if root else float(value)
    power: int = 2 if root else 1
    rounded: Fraction = Fraction(candidate) ** power
    lower: float = math.nextafter(candidate, -math.inf) if rounded > value else candidate
    upper: float = math.nextafter(candidate, math.inf) if rounded < value else candidate
    require(Fraction(lower) ** power <= value <= Fraction(upper) ** power, "bracket")
    return struct.pack("<dd", lower, upper)


def divisors(rows: list[Point], precision: float) -> list[Fraction]:
    """Use the three-row median and the specified binary64 distance operations."""
    low: float
    middle: float
    low, middle, _ = sorted(row.peer for row in rows)
    spread: float = max(precision, min(low, (middle - low) / 0.7))
    threshold: float = low + precision
    result: list[Fraction] = []
    row: Point
    for row in rows:
        scale: float = 1.0 + max(0.0, row.peer - threshold) / spread
        result.append(Fraction(scale * scale))
    return result


def targets(rows: list[Point], closing: int, precision: float) -> bytes:
    """Use a vector perpendicular to both columns, independent of Core's fit passes."""
    first: Point
    second: Point
    anchor: Point
    first, second, anchor = rows
    u: Fraction = Fraction(anchor.midpoint - first.midpoint, 2 * 10**9)
    v: Fraction = Fraction(anchor.midpoint - second.midpoint, 2 * 10**9)
    p: Fraction = Fraction(first.phase - anchor.phase, (1 << 33) * 10**9)
    q: Fraction = Fraction(second.phase - anchor.phase, (1 << 33) * 10**9)
    h: Fraction = v * p - u * q
    require(u > v > 0 and h < 0, "pulse")
    d1: Fraction
    d2: Fraction
    d3: Fraction
    d1, d2, d3 = divisors(rows, precision)
    norm: Fraction = d1 * v**2 + d2 * u**2 + d3 * (u - v)**2
    # With x=(-u,-v,0), residuals are h/norm times (d1 v,-d2 u,d3 (u-v)).
    a: Fraction = -d3 * (u - v) * h / norm
    b: Fraction = (a - p + d1 * v * h / norm) / u
    sse: Fraction = h**2 / norm
    weight: Fraction = 1 / d1 + 1 / d2 + 1 / d3
    x: Fraction = -u / d1 - v / d2
    xx: Fraction = u**2 / d1 + v**2 / d2
    det: Fraction = weight * xx - x**2
    t: Fraction = Fraction(2 * closing - anchor.midpoint, 2 * 10**9)
    require(det > 0 and t > 0 and sse > 0, "geometry")
    return b"".join((
        bounds(a), bounds(b), bounds(sse), bounds(sse * weight / det, root=True),
        bounds(sse * xx / det, root=True), bounds(a + b * t),
        bounds(sse * (xx - 2 * x * t + weight * t**2) / det, root=True),
    ))


def _pinned(data: bytes, digest: str, *, acceptance: bool, advertised: bool = False) -> tuple[list[Point], int]:
    """Refuse a changed record or a crossed case before computing any target."""
    require(type(data) is bytes and len(data) == 672, "extent")
    require(type(digest) is str and sha256(data).hexdigest() == digest, "digest")
    return observations(data, acceptance=acceptance, advertised=advertised)


CURRENT: float = 1 / 2048


def expected(data: bytes, digest: str, *, acceptance: bool, advertised: bool = False) -> bytes:
    """Produce the two original 112-byte tables only for the pinned observation."""
    rows: list[Point]
    closing: int
    rows, closing = _pinned(data, digest, acceptance=acceptance, advertised=advertised)
    adjacent: float = math.nextafter(CURRENT, math.inf)
    return targets(rows, closing, CURRENT) + targets(rows, closing, adjacent)


def reweighted(data: bytes, digest: str, *, acceptance: bool, advertised: bool = False) -> bytes:
    """Produce seven new brackets only if retained and incoming weights change.

    This fixed test precision has no calibration or runtime significance.
    A record without the required contrast leaves the experiment incomplete.
    """
    rows: list[Point]
    closing: int
    rows, closing = _pinned(data, digest, acceptance=acceptance, advertised=advertised)
    trial: float = 2.0**-24
    old: list[Fraction] = divisors(rows, CURRENT)
    fresh: list[Fraction] = divisors(rows, trial)
    require(old[:2] != fresh[:2] and old[2] != fresh[2], "weight contrast")
    return targets(rows, closing, trial)


def check_delayed_middle(data: bytes, digest: str, *, acceptance: bool, advertised: bool = False) -> None:
    """Require observed separation in the delayed trial, regardless of timer intent.

    Check the monotonic spans and the independently validated peer distances.
    The ordinary reweighting and numerical checks still apply separately.
    """
    rows: list[Point]
    rows, _ = _pinned(data, digest, acceptance=acceptance, advertised=advertised)
    spans: list[int] = []
    index: int
    for index in range(3):
        send: int
        lead: int
        send, lead = struct.unpack_from("<QQ", data, index * 208 + 16)
        spans.append(lead - send)
    require(spans[1] >= max(spans[0], spans[2]) + 1_000_000, "middle flight")
    require(rows[1].peer < min(rows[0].peer, rows[2].peer), "middle distance")
