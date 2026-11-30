# SPDX-License-Identifier: GPL-2.0-only
"""Read a pinned ArtworkLab PRI and its Detailed dump against the held artwork export."""

import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_artwork_package import PRI_SIGNATURE
from check_package import is_sha256
from prepare_artwork_payload import GROUPS, IDENTITY, handoff_snapshot, inspect_pri_dump, read_pri_pair, stage


def readback(
        handoff: Path, handoff_pin: str, pri_dir: Path, *, pri_pin: str, dump_pin: str,
) -> dict[str, object]:
    """Return the staging receipt shape after both read-only custody checks and the exact map check.

    The caller supplies the paired output pins from the native evidence owner.
    The receipt records file and dump observations. It makes no assertion about execution.
    """
    artwork: dict[str, bytes]
    artwork, _, _, _ = handoff_snapshot(handoff, handoff_pin)
    descriptor: int
    anchor: Path
    with stage.held_directory(pri_dir) as (descriptor, anchor):
        pri: bytes
        dump: bytes
        pri, dump = read_pri_pair(anchor, descriptor, pri_pin=pri_pin, dump_pin=dump_pin)
    return describe_readback(artwork, pri, dump)


def describe_readback(artwork: dict[str, bytes], pri: bytes, dump: bytes) -> dict[str, object]:
    """Project the complete staging receipt from already bounded and pinned raw bytes."""
    stage.require(pri.startswith(PRI_SIGNATURE), "ArtworkLab PRI signature differs.")
    observed: dict[str, dict[str, str]] = inspect_pri_dump(dump, artwork)
    rows: dict[str, dict[str, object]] = {
        path: {"bytes": len(data), "sha256": stage.digest(data), "qualifiers": observed[path]}
        for path, data in artwork.items()
    }
    return {
        "status": "passed",
        "map": IDENTITY,
        "candidate_count": len(rows),
        "groups": GROUPS.copy(),
        "rows": rows,
        "pri_sha256": stage.digest(pri),
        "dump_sha256": stage.digest(dump),
    }


def main() -> int:
    """Print the accepted readback receipt or return a bounded refusal with no stdout."""
    parser: argparse.ArgumentParser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--handoff", type=Path, required=True)
    parser.add_argument("--handoff-receipt-sha256", required=True)
    parser.add_argument("--pri-dir", type=Path, required=True)
    parser.add_argument("--pri-sha256", required=True)
    parser.add_argument("--dump-sha256", required=True)
    args: argparse.Namespace = parser.parse_args()
    if not all(is_sha256(pin) for pin in (args.handoff_receipt_sha256, args.pri_sha256, args.dump_sha256)):
        parser.error("the independently retained input pins must be lowercase SHA-256 digests")
    try:
        receipt: dict[str, object] = readback(
            args.handoff.absolute(), args.handoff_receipt_sha256, args.pri_dir.absolute(),
            pri_pin=args.pri_sha256, dump_pin=args.dump_sha256,
        )
    except (OSError, ValueError, KeyError, TypeError, RuntimeError) as error:
        print("ArtworkLab PRI readback refused: " + str(error), file=sys.stderr)
        return 1
    print(json.dumps(receipt, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
