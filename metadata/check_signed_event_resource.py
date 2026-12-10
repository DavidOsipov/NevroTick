"""Compare the event-resource DLL before and after the selected signing step."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import struct
import sys
from typing import Literal, TypedDict

# The isolated CLI omits the script's directory from the import path.
if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from metadata.event_resource_pe import read_resource_dll
from metadata.pipeline.contract import MetadataError
from metadata.pipeline.generate import _open_directory, _parent_unchanged, _read_regular

_MAX_IMAGE_BYTES: int = 1024 * 1024
# Offsets in the exact PE32+ layout already admitted by read_resource_dll.
_CHECKSUM: int = 208
_CERTIFICATE_DIRECTORY: int = 288
_DIRECTORY_END: int = 296
_CERTIFICATE_HEADER: struct.Struct = struct.Struct("<IHH")


class ImageIdentity(TypedDict):
    bytes: int
    sha256: str


class SigningLayout(TypedDict):
    status: Literal["event-resource-signing-layout-checked"]
    signature_verification: Literal["not-run"]
    unsigned: ImageIdentity
    candidate: ImageIdentity
    certificate_offset: int
    certificate_bytes: int


def compare_event_resource(
    unsigned: bytes, candidate: bytes, *, unsigned_sha256: str, candidate_sha256: str,
) -> SigningLayout:
    """Check exact pinned bytes for one appended modern Authenticode entry.

    The caller selects the original admitted resource image and the returned
    candidate independently. This checks layout without loading the image or
    interpreting the certificate payload, checksum, signer or trust.
    """
    for data, pin, role in ((unsigned, unsigned_sha256, "unsigned"), (candidate, candidate_sha256, "candidate")):
        if type(data) is not bytes or not 0 < len(data) <= _MAX_IMAGE_BYTES:
            raise MetadataError(f"{role} image must be bounded immutable bytes")
        if type(pin) is not str or hashlib.sha256(data).hexdigest() != pin:
            raise MetadataError(f"{role} image SHA-256 differs")

    read_resource_dll(unsigned)
    original_size: int = len(unsigned)
    if len(candidate) <= original_size + _CERTIFICATE_HEADER.size:
        raise MetadataError("candidate lacks an appended certificate table")
    offset: int
    size: int
    offset, size = struct.unpack_from("<II", candidate, _CERTIFICATE_DIRECTORY)
    if offset != original_size or size != len(candidate) - original_size or size % 8:
        raise MetadataError("certificate table must be the aligned trailing extent")
    if (
        candidate[:_CHECKSUM] != unsigned[:_CHECKSUM]
        or candidate[_CHECKSUM + 4 : _CERTIFICATE_DIRECTORY] != unsigned[_CHECKSUM + 4 : _CERTIFICATE_DIRECTORY]
        or candidate[_DIRECTORY_END:offset] != unsigned[_DIRECTORY_END:]
    ):
        raise MetadataError("candidate changes bytes outside the signing fields")

    length: int
    revision: int
    certificate_type: int
    length, revision, certificate_type = _CERTIFICATE_HEADER.unpack_from(candidate, offset)
    if (length, revision, certificate_type) != (size, 0x0200, 0x0002):
        raise MetadataError("certificate table must contain one complete current Authenticode entry")

    return {
        "status": "event-resource-signing-layout-checked",
        "signature_verification": "not-run",
        "unsigned": {"bytes": original_size, "sha256": unsigned_sha256},
        "candidate": {"bytes": len(candidate), "sha256": candidate_sha256},
        "certificate_offset": offset,
        "certificate_bytes": size,
    }


def _read_image(path: Path) -> bytes:
    directory: int = _open_directory(path.parent)
    try:
        data: bytes = _read_regular(directory, path.name, _MAX_IMAGE_BYTES)
        _parent_unchanged(path.parent, directory)
        return data
    finally:
        os.close(directory)


def main() -> int:
    cli: argparse.ArgumentParser = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--unsigned", type=Path, required=True)
    cli.add_argument("--unsigned-sha256", required=True, help="independently admitted build digest")
    cli.add_argument("--candidate", type=Path, required=True)
    cli.add_argument("--candidate-sha256", required=True, help="independently retained signing output digest")
    args: argparse.Namespace = cli.parse_args()
    try:
        report: SigningLayout = compare_event_resource(
            _read_image(args.unsigned), _read_image(args.candidate),
            unsigned_sha256=args.unsigned_sha256, candidate_sha256=args.candidate_sha256,
        )
    except OSError as error:
        cli.exit(1, f"Event resource layout refused: unreadable input ({type(error).__name__})\n")
    except MetadataError as error:
        cli.exit(1, f"Event resource layout refused: {error}\n")
    print(json.dumps(report, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
