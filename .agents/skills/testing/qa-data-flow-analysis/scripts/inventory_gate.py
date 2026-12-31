"""Dispatch one dependent QA step only after a complete scalar inventory matches."""

from collections.abc import Callable
import hashlib
import json
from pathlib import Path
import stat
from typing import TypeVar

T = TypeVar("T")
KINDS = {"i": ("Integer", int), "s": ("String", str)}


def _unique(pairs: list) -> dict:
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("Duplicate JSON key in inventory evidence")
    return result


def _read(path: Path) -> dict:
    return json.loads(path.read_bytes(), object_pairs_hook=_unique)


def _rows(rows: list, types: list) -> set:
    if not isinstance(rows, list) or not rows:
        raise ValueError("Empty or invalid inventory")
    identities = set()
    for row in rows:
        if not isinstance(row, list) or [type(x) for x in row] != types:
            raise ValueError("Inventory row does not match column types")
        identities.add(tuple(row))
    if len(identities) != len(rows):
        raise ValueError("Duplicate inventory identity")
    return identities


def _compare(expected: dict, info: dict, decoded: dict) -> None:
    (table,) = info["result-sets"]
    if table["name"] != "#select" or set(decoded) != {"#select"}:
        raise ValueError("Expected a single inventory table")
    data = decoded["#select"]
    columns = table["columns"]
    names = [c["name"] for c in columns]
    if (not names or not all(type(n) is str and n for n in names)
            or len(set(names)) != len(names) or names != expected["columns"]):
        raise ValueError("Unexpected inventory columns")
    schema = [{"name": c["name"], "kind": KINDS[c["kind"]][0]} for c in columns]
    if data["columns"] != schema or "next" in data or "next" in table:
        raise ValueError("Inconsistent or paged inventory decode")
    types = [KINDS[c["kind"]][1] for c in columns]
    wanted = _rows(expected["tuples"], types)
    count = table["rows"]
    if type(count) is not int or count != len(wanted) or count != len(data["tuples"]):
        raise ValueError(f"Expected {len(wanted)} rows, metadata {count}, decoded {len(data['tuples'])}")
    actual = _rows(data["tuples"], types)
    if actual != wanted:
        raise ValueError(f"Inventory mismatch: {len(wanted - actual)} missing, "
                         f"{len(actual - wanted)} unexpected")


def _verify_bqrs(path: Path, expected: str | None) -> None:
    """Check the producer's receipt while the caller exclusively owns the attempt."""
    if not expected:
        raise ValueError("Missing query output digest")
    info = path.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or info.st_size == 0:
        raise ValueError("Expected a nonempty private query.bqrs")
    with path.open("rb") as stream:
        actual = hashlib.file_digest(stream, "sha256").hexdigest()
    if actual != expected:
        raise ValueError("Inventory BQRS differs from the query receipt")


def run_after_inventory(attempt: Path, expectations: Path, *,
                        current_inputs: Callable[[], dict],
                        custody_pending: Callable[[], bool],
                        launch: Callable[[], T]) -> T:
    """Read a completed attempt in owned scratch. The caller owns commands and logs."""
    if custody_pending() is not False:
        raise ValueError("Previous command retirement unconfirmed")
    bqrs_sha256: str | None = None
    for name in ("query", "info", "decode", "run"):
        summary = name == "run"
        result = _read(attempt / ("run-result.json" if summary else f"{name}.result.json"))
        # The aggregate receipt can carry only retirement and elapsed time.
        code = result.get("exit_code", 0) if summary else result["exit_code"]
        if (type(code) is not int or code != 0 or result["custody_pending"] is not False
                or any(result.get(key) is not None for key in
                       ("failure", "exception", "command_failure", "retirement_failure"))):
            raise ValueError(f"Incomplete inventory step: {name}")
        if name == "query":
            bqrs_sha256 = result.get("bqrs_sha256")
    frozen = _read(attempt / "inputs.json")
    raw = expectations.read_bytes()
    if (not all(type(frozen[k]) is str and frozen[k] for k in ("source", "database", "queries"))
            or frozen["expectations.json"] != hashlib.sha256(raw).hexdigest()):
        raise ValueError("Missing input binding or changed expectations")
    expected = json.loads(raw, object_pairs_hook=_unique)["inventory"]
    _compare(expected, _read(attempt / "info.json"), _read(attempt / "decode.json"))
    if current_inputs() != frozen or custody_pending() is not False:
        raise ValueError("Inventory inputs changed or command retirement unconfirmed")
    _verify_bqrs(attempt / "query.bqrs", bqrs_sha256)
    return launch()
