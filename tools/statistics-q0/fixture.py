"""Host-only, no-raw Q0 statistics inputs from the existing pilot recipe.

This module does not implement the SQLite writer, admission, retention or quota.
Every row is synthetic advisory data; labels grant no authentication or source
independence. The fixed JSON representation is a test fixture, not a Q schema.
"""

from __future__ import annotations

from datetime import datetime, timedelta, timezone
import json
from typing import Any


SCHEMA: str = "nevrotick-q0-no-raw-fixture-v1"
SOURCES: int = 16
TICKS: int = 200
SLOTS_PER_BATCH: int = 1_600
START_UTC: datetime = datetime(2026, 1, 1, tzinfo=timezone.utc)
LEDGER_SLOTS: tuple[int, ...] = (0, 16, 48, 80, 96, 248)
METRIC_FRAMES: dict[str, str] = {
    "rtt_ns": "synthetic-monotonic-run-0-send-to-receive-v1",
    "offset_ns": "synthetic-reference-0-clock-epoch-0-public-sign-v1",
    "uncertainty_ns": "synthetic-half-rtt-plus-1000-v1",
}


def metric(value_ns: int | None, absent_reason: str) -> dict[str, int | str]:
    """Retain zero as a value and every missing metric as a reasoned absence."""
    if value_ns is None:
        return {"presence": "absent", "reason": absent_reason}
    return {"presence": "value", "ns": value_ns}


def slot_record(slot: int) -> dict[str, Any]:
    """Return one recipe-defined scheduled slot; no external state or effects."""
    if type(slot) is not int or not 0 <= slot < SOURCES * TICKS:
        raise ValueError("slot outside Q0 pilot")
    tick: int
    source: int
    tick, source = divmod(slot, SOURCES)
    remainder: int = tick % 50
    elapsed_s: int = 64 * tick
    instant: datetime = START_UTC + timedelta(seconds=elapsed_s)
    status: str
    stage: str
    if remainder == 0:
        status, stage = "telemetry-gap", "not-observed"
    elif remainder in (1, 2):
        status, stage = "timeout", "sent-no-response"
    elif remainder in (3, 4):
        status, stage = "verification-rejection", "response-received-rejected"
    elif remainder == 5:
        # This synthetic profile chooses before-send cancellation. Real producer
        # stage truth, after-send cancellation and unknown outcomes remain open.
        status, stage = "cancellation", "cancelled-before-send"
    else:
        status, stage = "success", "response-received-accepted"
    delivered: bool = status != "telemetry-gap"
    success: bool = status == "success"
    rtt_present: bool = status in ("verification-rejection", "success")
    rtt_ns: int | None = (1_000_000 + 1_000 * source + 17 * (tick % 101)) if rtt_present else None
    offset_ns: int | None = (1_000 * (source - 8) + 25 * ((tick % 31) - 15)) if success else None
    uncertainty_ns: int | None = (rtt_ns // 2 + 1_000) if success and rtt_ns is not None else None
    missing_reason: str = {
        "telemetry-gap": "telemetry-gap",
        "timeout": "no-response",
        "verification-rejection": "verification-rejected",
        "cancellation": "not-run",
        "success": "present",
    }[status]
    return {
        "slot": slot,
        "tick": tick,
        "source": source,
        "operator_label": source // 4,
        "evaluator_revision": 1,
        "elapsed_s": elapsed_s,
        "synthetic_utc": instant.isoformat().replace("+00:00", "Z"),
        "context_label": (elapsed_s // 86_400) % 2,
        "catalogue_revision": 1 + elapsed_s // 172_800,
        "run": "pilot-0",
        "status": status,
        "stage": stage,
        "outcome_id": f"o:{slot}" if delivered else None,
        "measurement_id": f"m:{slot}" if success else None,
        "rtt_ns": metric(rtt_ns, missing_reason),
        "offset_ns": metric(offset_ns, missing_reason),
        "uncertainty_ns": metric(uncertainty_ns, missing_reason),
    }


def canonical_bytes(value: dict[str, Any]) -> bytes:
    """Serialize this test representation exactly; no alternate JSON spelling."""
    return (json.dumps(value, ensure_ascii=True, sort_keys=True, separators=(",", ":")) + "\n").encode("ascii")


def batch_bytes(batch_index: int) -> bytes:
    """Emit one of two disjoint 1,600-slot payloads without writing to disk."""
    if type(batch_index) is not int or batch_index not in (0, 1):
        raise ValueError("Q0 pilot has exactly two batches")
    first: int = batch_index * SLOTS_PER_BATCH
    last: int = first + SLOTS_PER_BATCH
    rows: list[dict[str, Any]] = [slot_record(slot) for slot in range(first, last)]
    return canonical_bytes({
        "schema": SCHEMA,
        "fixture": "pilot-batch",
        "history_generation": "q0-fixture-generation-1",
        "batch_id": f"q0-batch-{batch_index}",
        "first_slot": first,
        "slot_count": SLOTS_PER_BATCH,
        "metric_frames": METRIC_FRAMES,
        "slots": rows,
    })


def ledger_bytes() -> bytes:
    """Emit the separate six-slot literal-control input, never a contiguous batch."""
    rows: list[dict[str, Any]] = [slot_record(slot) for slot in LEDGER_SLOTS]
    return canonical_bytes({
        "schema": SCHEMA,
        "fixture": "six-slot-ledger",
        "history_generation": "q0-fixture-generation-1",
        "slot_count": len(LEDGER_SLOTS),
        "metric_frames": METRIC_FRAMES,
        "slots": rows,
    })
