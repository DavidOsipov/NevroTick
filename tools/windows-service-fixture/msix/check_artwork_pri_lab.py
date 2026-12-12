# SPDX-License-Identifier: GPL-2.0-only
"""Check both MakePRI outputs and optionally publish the complete pack inputs."""

import argparse
from io import TextIOWrapper
import json
import os
from pathlib import Path
import sys
from typing import TextIO
from uuid import UUID

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_artwork_package import PRI_SIGNATURE
from check_artwork_pri import describe_readback
from check_package import is_sha256, require_directory_roster
from prepare_artwork_payload import OMITTED_ARTWORK, handoff_snapshot, inspect_pri_omission, stage
from prepare_artwork_pri import INPUT_SET_SHA256, MAKEPRI_SHA256

COMMANDS: tuple[str, ...] = ("complete-new", "complete-dump", "omitted-new", "omitted-dump")
ARTIFACT_LIMITS: dict[str, int] = {
    "complete.pri": 64 * 1024,
    "complete.xml": 64 * 1024,
    "complete.index.xml": 4 * 1024**2,
    "omitted.pri": 64 * 1024,
    "omitted.xml": 64 * 1024,
    "omitted.index.xml": 4 * 1024**2,
    **{f"{command}.{stream}": 96_000 for command in COMMANDS for stream in ("stdout", "stderr")},
}
GUEST_REPORT: str = "guest.json"
MAKEPRI_FILE_VERSION: str = "10.0.28000.2705 (WinBuild.160101.0800)"


def check_guest_report(report: object, *, run_id: str, script_pin: str) -> dict:
    """Admit the exact guest schema and successful terminal assertions for this run."""
    stage.require(type(report) is dict and report.keys() == {
        "schema_version", "scope", "run_id", "status", "failure", "cleanup_failure",
        "script_sha256", "input_set_sha256", "guest", "offline_before", "offline_after",
        "scratch_created", "scratch_removed", "tool", "commands", "pairs", "artifacts",
    }, "Unexpected ArtworkLab PRI guest record.")
    stage.require(
        type(report["schema_version"]) is int and report["schema_version"] == 1
        and report["scope"] == "artwork-pri-lab" and report["status"] == "passed"
        and report["failure"] is None and report["cleanup_failure"] is None
        and report["run_id"] == run_id and report["script_sha256"] == script_pin
        and report["input_set_sha256"] == INPUT_SET_SHA256,
        "ArtworkLab PRI guest record is incomplete or identifies different inputs.",
    )
    stage.require(
        all(report[key] is True for key in ("offline_before", "offline_after", "scratch_created", "scratch_removed")),
        "ArtworkLab PRI guest lacks offline or scratch observations.",
    )
    guest: object = report["guest"]
    tool: object = report["tool"]
    stage.require(
        type(guest) is dict and type(guest.get("build")) is int
        and guest == {"build": 26100, "architecture": "AMD64", "account": "WDAGUtilityAccount"},
        "ArtworkLab PRI guest observation differs.",
    )
    stage.require(
        type(tool) is dict and tool.keys() == {"sha256", "signature_type", "timestamped", "file_version", "signer_subject"}
        and tool["sha256"] == MAKEPRI_SHA256 and tool["signature_type"] == "Authenticode"
        and tool["timestamped"] is True and tool["file_version"] == MAKEPRI_FILE_VERSION,
        "ArtworkLab PRI private tool observation differs.",
    )
    subject: object = tool["signer_subject"]
    stage.require(
        type(subject) is str and 0 < len(subject) <= 512 and subject.isascii() and subject.isprintable()
        and "O=Microsoft Corporation" in subject.split(", "),
        "ArtworkLab PRI private signer observation differs.",
    )
    return report


def read_artifacts(directory: int, rows: object) -> dict[str, bytes]:
    """Read the bounded exact output roster, retaining empty captured streams."""
    stage.require(type(rows) is dict and rows.keys() == ARTIFACT_LIMITS.keys(),
                  "ArtworkLab PRI artifact roster differs.")
    artifacts: dict[str, bytes] = {}
    name: str
    limit: int
    for name, limit in ARTIFACT_LIMITS.items():
        row: object = rows[name]
        stage.require(
            type(row) is dict and row.keys() == {"bytes", "sha256"}
            and type(row["bytes"]) is int and 0 <= row["bytes"] <= limit
            and is_sha256(row["sha256"]) and (row["bytes"] > 0 or name.endswith((".stdout", ".stderr"))),
            "Invalid ArtworkLab PRI artifact record.",
        )
        data: bytes = stage._read_regular(directory, name, limit)
        stage.require(len(data) == row["bytes"] and stage.digest(data) == row["sha256"],
                      "ArtworkLab PRI artifact differs from its guest record.")
        artifacts[name] = data
    return artifacts


def check_commands_and_pairs(report: dict, artifacts: dict[str, bytes]) -> None:
    """Require four completed child observations and their exact ordered output pairs."""
    commands: object = report["commands"]
    stage.require(type(commands) is list and len(commands) == len(COMMANDS),
                  "ArtworkLab PRI child observations are incomplete.")
    label: str
    child: object
    for label, child in zip(COMMANDS, commands, strict=True):
        stage.require(
            type(child) is dict and child.keys() == {
                "label", "started", "pid", "reaped", "killed", "exit_code",
                "stdout_bytes", "stderr_bytes", "failure",
            }
            and child["label"] == label and child["started"] is True and child["reaped"] is True
            and child["killed"] is False and child["failure"] is None
            and type(child["pid"]) is int and child["pid"] > 0
            and type(child["exit_code"]) is int and child["exit_code"] == 0
            and type(child["stdout_bytes"]) is int and child["stdout_bytes"] == len(artifacts[label + ".stdout"])
            and type(child["stderr_bytes"]) is int and child["stderr_bytes"] == len(artifacts[label + ".stderr"]),
            "ArtworkLab PRI child status or capture differs.",
        )
    pairs: object = report["pairs"]
    stage.require(type(pairs) is dict and pairs.keys() == {"complete", "omitted"},
                  "ArtworkLab PRI pair observations are incomplete.")
    prefix: str
    count: int
    for prefix, count in (("complete", 51), ("omitted", 50)):
        pair: object = pairs[prefix]
        pri_pin: str = stage.digest(artifacts[prefix + ".pri"])
        stage.require(
            type(pair) is dict and type(pair.get("source_count")) is int
            and pair == {"source_count": count, "pri_before_sha256": pri_pin, "pri_after_sha256": pri_pin,
                         "dump_sha256": stage.digest(artifacts[prefix + ".xml"])},
            "ArtworkLab PRI and Detailed dump association differs.",
        )


def receipt_line(receipt: dict[str, object]) -> str:
    """Use the same sorted JSON and final newline for stdout and the pinned file."""
    return json.dumps(receipt, sort_keys=True) + "\n"


def readback(
        handoff: Path, handoff_pin: str, output: Path, *, run_id: str, report_pin: str, script_pin: str,
        publish_to: Path | None = None,
) -> dict[str, object]:
    """Bind host-selected report identity and raw leaves, then check both resource maps.

    The host owner separately observes the actual dispatch result and approved guest.
    Only a successful complete and omission comparison can publish a fresh
    directory. Use the held bytes even if the original export later disappears.
    A post-rename failure preserves the tree and reports publication uncertainty.
    """
    identity: UUID = UUID(run_id)
    stage.require(identity.int != 0 and str(identity) == run_id, "Invalid ArtworkLab PRI run identifier.")
    if publish_to is not None:
        stage._outside_source(handoff, publish_to)
        stage._outside_source(output, publish_to)
    artwork: dict[str, bytes]
    artwork, _, _, _ = handoff_snapshot(handoff, handoff_pin)
    descriptor: int
    with stage.held_directory(output) as (descriptor, _):
        before: tuple[int, ...] = stage.file_version(os.fstat(descriptor))
        require_directory_roster(descriptor, {GUEST_REPORT, *ARTIFACT_LIMITS}, "ArtworkLab PRI output roster differs.")
        raw: bytes = stage._read_regular(descriptor, GUEST_REPORT, 16 * 1024)
        stage.require(stage.digest(raw) == report_pin, "ArtworkLab PRI guest record hash differs.")
        report: dict = check_guest_report(stage._json(raw), run_id=run_id, script_pin=script_pin)
        artifacts: dict[str, bytes] = read_artifacts(descriptor, report["artifacts"])
        check_commands_and_pairs(report, artifacts)
        stage.require(stage.file_version(os.fstat(descriptor)) == before, "ArtworkLab PRI output directory changed.")
    receipt: dict[str, object] = describe_readback(artwork, artifacts["complete.pri"], artifacts["complete.xml"])
    omitted: bytes = artifacts["omitted.pri"]
    stage.require(omitted.startswith(PRI_SIGNATURE) and omitted != artifacts["complete.pri"],
                  "ArtworkLab omitted PRI is invalid or repeats the complete output.")
    surviving: dict[str, dict[str, str]] = inspect_pri_omission(artifacts["omitted.xml"], artwork)
    complete: object = receipt["rows"]
    stage.require(type(complete) is dict and surviving == {
        name: row["qualifiers"] for name, row in complete.items() if name != OMITTED_ARTWORK
    }, "ArtworkLab PRI omission changed a retained variant.")
    if publish_to is not None:
        stage.stage_payload(publish_to, {
            "complete.pri": artifacts["complete.pri"],
            "complete.xml": artifacts["complete.xml"],
            "readback.json": receipt_line(receipt).encode("utf-8"),
        }, sdk_source=None)
    return receipt


def optional_console_line(stream: TextIO | None, message: str, *notes: str) -> None:
    """Report status without letting a failed diagnostic alter the publication verdict."""
    if stream is None:
        return
    try:
        if isinstance(stream, TextIOWrapper) and (stream is sys.__stdout__ or stream is sys.__stderr__):
            # Avoid a buffered retry at interpreter shutdown on a broken pipe.
            line: str = "\n".join((message, *notes)) + "\n"
            os.write(stream.fileno(), line.encode(stream.encoding, stream.errors))
        else:
            print(message, *notes, sep="\n", file=stream, flush=True)
    except (AttributeError, OSError, ValueError):
        pass


def main() -> int:
    """Print the complete payload-staging receipt only after all held checks pass."""
    parser: argparse.ArgumentParser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--handoff", type=Path, required=True)
    parser.add_argument("--handoff-receipt-sha256", required=True)
    parser.add_argument("--guest-output", type=Path, required=True)
    parser.add_argument("--run-id", required=True)
    parser.add_argument("--guest-report-sha256", required=True)
    parser.add_argument("--guest-script-sha256", required=True)
    parser.add_argument("--output", type=Path, help="publish the complete pair and receipt in a new private directory")
    args: argparse.Namespace = parser.parse_args()
    if not all(is_sha256(pin) for pin in
               (args.handoff_receipt_sha256, args.guest_report_sha256, args.guest_script_sha256)):
        parser.error("independent evidence pins must be lowercase SHA-256 digests")
    # The caller pins this stream independently of the optional published copy.
    stream: TextIO | None = getattr(sys, "stdout", None)
    if stream is None or getattr(stream, "closed", False):
        optional_console_line(sys.stderr, "ArtworkLab PRI receipt stream unavailable.")
        return 1
    try:
        receipt: dict[str, object] = readback(
            args.handoff.absolute(), args.handoff_receipt_sha256, args.guest_output.absolute(),
            run_id=args.run_id, report_pin=args.guest_report_sha256, script_pin=args.guest_script_sha256,
            publish_to=args.output.absolute() if args.output is not None else None,
        )
    except stage.PublicationUncertainError as error:
        optional_console_line(sys.stderr, "ArtworkLab PRI publication unconfirmed after rename.", *getattr(error, "__notes__", ()))
        return 3
    except (OSError, ValueError, KeyError, TypeError, RuntimeError) as error:
        optional_console_line(sys.stderr, "ArtworkLab PRI lab readback refused: " + str(error), *getattr(error, "__notes__", ()))
        return 1
    try:
        line: str = receipt_line(receipt)
        if sys.stdout is not stream:
            raise OSError("PRI receipt stream changed")
        if isinstance(stream, TextIOWrapper) and stream is sys.__stdout__:
            # A buffered tail on a blocked pipe gets retried at shutdown and
            # can replace the publication verdict with CPython exit 120.
            raw: bytes = line.encode("utf-8")
            if os.write(stream.fileno(), raw) != len(raw):
                raise OSError("Incomplete PRI receipt write")
        else:
            if stream.write(line) != len(line):
                raise OSError("Incomplete PRI receipt write")
            stream.flush()
    except (AttributeError, OSError, ValueError):
        optional_console_line(sys.stderr, "ArtworkLab PRI receipt delivery unconfirmed.")
        return 3 if args.output is not None else 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
