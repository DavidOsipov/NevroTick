# SPDX-License-Identifier: GPL-2.0-only
"""Stage the fixed ArtworkLab MakePRI inputs for separate offline execution."""

import argparse
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_artwork_package import check_pe
from check_package import is_sha256
from prepare_artwork_payload import handoff_snapshot, stage
from metadata.pipeline.__main__ import _Parser, _write_line


INVENTORY: str = "input-set.json"
CONFIG: str = "priconfig.xml"
TOOL: str = "makepri.exe"
GUEST_SCRIPT: str = "artwork-pri-lab.ps1"
INPUT_SET_SHA256: str = "b3d708377292410937de5d3dd206413885707b4992f7f2de1bd5ffec3d4069e1"
CONFIG_SHA256: str = "a02a4b1cd718edd1a7480f0f1388f7770f137db02b829fa1792369d261350935"
MAKEPRI_SHA256: str = "40e1490d0231915e207d5c091b380ac4396a9a3c1dc110dbc52056e6b9cf9205"
TOOL_ARCHIVE_MEMBER: str = "bin/10.0.28000.0/x64/makepri.exe"


def _publish_inputs(
    output: Path, inventory: bytes, config: bytes, artwork: dict[str, bytes], tool: bytes, script: bytes,
) -> None:
    """Publish one complete tree without replacing any existing destination."""
    output = stage._outside_source(stage.ROOT, output)
    parent: int = stage._open_directory(output.parent, private=True)
    temporary: str | None = None
    staging: int | None = None
    failure: BaseException | None = None
    try:
        temporary, staging = stage._new_staging_directory(parent)
        for name, data in ((INVENTORY, inventory), (CONFIG, config), (GUEST_SCRIPT, script)):
            stage._write_payload(staging, name, data)
        stage.write_group(staging, "project", artwork)
        stage.write_group(staging, "tools", {TOOL: tool})
        os.fsync(staging)
        stage._parent_unchanged(output.parent, parent)
        stage.publish_new(parent, temporary, output.name)
        temporary = None
        try:
            os.fsync(parent)
            stage._parent_unchanged(output.parent, parent)
            published: os.stat_result = os.stat(output.name, dir_fd=parent, follow_symlinks=False)
            if not os.path.samestat(os.fstat(staging), published):
                raise stage.MetadataError("pri-input-final-slot-changed")
        except (OSError, stage.MetadataError) as error:
            raise stage.PublicationUncertainError() from error
    except BaseException as error:
        failure = error
        if temporary is not None and staging is not None:
            try:
                stage._remove_staging(parent, temporary, staging)
            except (OSError, ValueError) as cleanup:
                error.add_note(f"Private MakePRI staging cleanup failed: {cleanup}")
        raise
    finally:
        uncertain: stage.PublicationUncertainError | None = None
        for descriptor in (staging, parent):
            if descriptor is None:
                continue
            try:
                os.close(descriptor)
            except OSError as error:
                if failure is None:
                    uncertain = stage.PublicationUncertainError()
                    failure = uncertain
                failure.add_note(f"MakePRI directory close failed: {error}")
        if uncertain is not None:
            raise uncertain


def prepare(
    handoff: Path, handoff_pin: str, recipe: Path, sdk_source: Path,
    guest_script: Path, script_pin: str, output: Path,
) -> dict[str, object]:
    """Verify the exact 53 recovered members before publishing any input tree."""
    for source in (handoff, recipe, sdk_source, guest_script, stage.ROOT):
        stage._outside_source(source, output)
    stage.require(guest_script.name == GUEST_SCRIPT, "Expected the fixed ArtworkLab guest script name.")
    inventory: bytes = stage.read_bound(recipe / INVENTORY, 16 * 1024, INPUT_SET_SHA256)
    config: bytes = stage.read_bound(recipe / CONFIG, 16 * 1024, CONFIG_SHA256)
    tool: bytes = stage.read_bound(sdk_source / TOOL, 1024**2, MAKEPRI_SHA256)
    script: bytes = stage.read_bound(guest_script, 64 * 1024, script_pin)
    check_pe(TOOL, tool)
    artwork: dict[str, bytes]
    artwork, _, _, _ = handoff_snapshot(handoff, handoff_pin)
    stage.require(len(artwork) == 51, "ArtworkLab MakePRI requires all 51 artwork leaves.")
    files: dict[str, dict[str, object]] = {
        f"project/{name}": {"bytes": len(data), "sha256": stage.digest(data)}
        for name, data in artwork.items()
    }
    files[CONFIG] = {"bytes": len(config), "sha256": CONFIG_SHA256}
    files[f"tools/{TOOL}"] = {
        "archive_member": TOOL_ARCHIVE_MEMBER, "bytes": len(tool), "sha256": MAKEPRI_SHA256,
    }
    stage.require(stage._equal(stage._json(inventory), {"files": files}),
                  "ArtworkLab MakePRI inputs differ from the recovered inventory.")
    _publish_inputs(output, inventory, config, artwork, tool, script)
    return {
        "status": "artwork-pri-inputs-staged",
        "inventory_member_count": len(files),
        "handoff_receipt_sha256": handoff_pin,
        "input_set_sha256": INPUT_SET_SHA256,
        "guest_script_sha256": script_pin,
    }


def main() -> int:
    """Stage independently pinned input bytes and emit the resulting custody receipt."""
    parser: _Parser = _Parser(prog=Path(__file__).name, description=__doc__)
    parser.add_argument("--handoff", type=Path, required=True)
    parser.add_argument("--handoff-receipt-sha256", required=True)
    parser.add_argument("--recipe", type=Path, required=True)
    parser.add_argument("--sdk-source", type=Path, required=True)
    parser.add_argument("--guest-script", type=Path, required=True)
    parser.add_argument("--guest-script-sha256", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args: argparse.Namespace = parser.parse_args()
    if not all(is_sha256(pin) for pin in (args.handoff_receipt_sha256, args.guest_script_sha256)):
        parser.reject("the independently retained input pins must be lowercase SHA-256 digests")
    try:
        report: dict[str, object] = prepare(
            args.handoff.absolute(), args.handoff_receipt_sha256, args.recipe.absolute(),
            args.sdk_source.absolute(), args.guest_script.absolute(), args.guest_script_sha256,
            args.output.absolute(),
        )
    except stage.PublicationUncertainError as error:
        messages: tuple[str, ...] = ("MakePRI input rename completed with unconfirmed durability, path or cleanup.",
                                     *getattr(error, "__notes__", ()))
        _write_line(sys.stderr, "\n".join(messages))
        return 3
    except (OSError, ValueError, KeyError, TypeError, RuntimeError) as error:
        messages = (f"ArtworkLab MakePRI input staging refused: {error}", *getattr(error, "__notes__", ()))
        _write_line(sys.stderr, "\n".join(messages))
        return 1
    return stage.deliver_staging_report(report)


if __name__ == "__main__":
    raise SystemExit(main())
