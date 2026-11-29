"""Independent, literal Q0 fixture expectations and test-only merge oracle.

No import from fixture.py or production code is permitted here. These constants
are frozen semantic facts from task §3 and the draft §10.3 recipe; the byte pins
bind the deterministic fixture spelling. Nothing here qualifies a SQLite adapter.
"""

from __future__ import annotations

from dataclasses import dataclass
from fractions import Fraction


# (length, SHA-256 of complete canonical bytes) for the separately generated inputs.
BYTE_PINS: dict[str, tuple[int, str]] = {
    "ledger": (3002, "23a66da8a5bbfb36296c46f9765dfa43c8cb13e49dc707e58e2bd43e6cf455a1"),
    "batch-0": (692743, "9a207c6b9d26b38cedfe3ebba2a546d9d37e9c58639460b9285533c9e5128fc5"),
    "batch-1": (698470, "67cb03fe93b949b4e09f6b4c0246a09e14a91e07b9c6e4b8404e1c44d343c34b"),
}

# Independent literal six-slot ledger: slot, category, stage, outcome ID,
# measurement ID, RTT, offset, uncertainty. None means an explicit absence tag.
LEDGER: tuple[tuple[int, str, str, str | None, str | None, int | None, int | None, int | None], ...] = (
    (0, "telemetry-gap", "not-observed", None, None, None, None, None),
    (16, "timeout", "sent-no-response", "o:16", None, None, None, None),
    (48, "verification-rejection", "response-received-rejected", "o:48", None, 1_000_051, None, None),
    (80, "cancellation", "cancelled-before-send", "o:80", None, None, None, None),
    (96, "success", "response-received-accepted", "o:96", "m:96", 1_000_102, -8_225, 501_051),
    (248, "success", "response-received-accepted", "o:248", "m:248", 1_008_255, 0, 505_127),
)

# Frozen analytical totals. Each tuple is (count, sum, sum of squares, min, max)
# in integer nanoseconds. A separate source-independent calculation established
# these values before the generator was checked; tests do not call the generator
# to form their expected totals.
BATCH_COUNTS: dict[str, int] = {
    "telemetry-gap": 32,
    "timeout": 64,
    "verification-rejection": 64,
    "cancellation": 32,
    "success": 1_408,
}
BATCH_METRICS: tuple[dict[str, tuple[int, int, int, int, int]], ...] = (
    {
        "rtt_ns": (1_472, 1_484_327_648, 1_496_790_158_793_760, 1_000_051, 1_016_683),
        "offset_ns": (1_408, -723_200, 30_363_700_000, -8_375, 7_375),
        "uncertainty_ns": (1_408, 711_315_968, 359_361_541_750_464, 501_051, 509_341),
    },
    {
        "rtt_ns": (1_472, 1_484_302_624, 1_496_739_692_079_136, 1_000_034, 1_016_666),
        "offset_ns": (1_408, -724_800, 30_356_440_000, -8_375, 7_375),
        "uncertainty_ns": (1_408, 711_304_000, 359_349_449_486_720, 501_042, 509_333),
    },
)


@dataclass(frozen=True)
class Population:
    """One test projection, not an application aggregate or stored row."""

    metric: str
    history_generation: str
    source: int
    run: str
    context: int
    catalogue_revision: int
    evaluator_revision: int
    frame: str
    covered_slots: frozenset[int]
    values: tuple[int, ...]


def merge_disjoint(left: Population, right: Population) -> Population:
    """Give an independent eligibility and exact-value oracle for a future Q reader."""
    left_key: tuple[str, str, int, str, int, int, int, str] = (
        left.metric, left.history_generation, left.source, left.run,
        left.context, left.catalogue_revision, left.evaluator_revision, left.frame,
    )
    right_key: tuple[str, str, int, str, int, int, int, str] = (
        right.metric, right.history_generation, right.source, right.run,
        right.context, right.catalogue_revision, right.evaluator_revision, right.frame,
    )
    if left_key != right_key:
        raise ValueError("incompatible population or metric frame")
    if not left.covered_slots.isdisjoint(right.covered_slots):
        raise ValueError("overlapping covered slots")
    return Population(
        metric=left.metric,
        history_generation=left.history_generation,
        source=left.source,
        run=left.run,
        context=left.context,
        catalogue_revision=left.catalogue_revision,
        evaluator_revision=left.evaluator_revision,
        frame=left.frame,
        covered_slots=left.covered_slots | right.covered_slots,
        values=left.values + right.values,
    )


def exact_moments(values: tuple[int, ...]) -> tuple[int, Fraction | None, Fraction | None, Fraction | None]:
    """Exact rational moments; absent mean/variance never become numeric zero."""
    count: int = len(values)
    if count == 0:
        return (0, None, None, None)
    total: int = sum(values)
    squares: int = sum(value * value for value in values)
    mean: Fraction = Fraction(total, count)
    m2: Fraction = Fraction(squares, 1) - Fraction(total * total, count)
    sample_variance: Fraction | None = m2 / (count - 1) if count >= 2 else None
    return (count, mean, m2, sample_variance)
