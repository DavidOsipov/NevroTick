"""Expected source-mode VERSIONINFO facts for the two linked MSVC images."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
import sys


def generation_expectation(root: Path) -> dict[str, int | str]:
    """Predict the source CLI counts and payload inventory without publishing.

    Resolve the frozen authored record, including its aliases, before counting.
    Validation and projection errors abort before any stdout acknowledgement.
    No field text or output directory is passed to the calling build.
    """
    from metadata.pipeline.contract import Metadata, load_metadata
    from metadata.pipeline.fields import retained_store_field
    from metadata.pipeline.generate import build_outputs

    model: Metadata = load_metadata(root)
    payload: dict[str, bytes] = build_outputs(model)
    files: list[dict[str, str | int]] = [
        {"path": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
        for name, data in sorted(payload.items())
    ]
    inventory: bytes = json.dumps(files, sort_keys=True, separators=(",", ":")).encode("ascii")
    unresolved: int = sum(
        field.status == "pending" or (field.status == "derived" and field.value == "")
        for field in model.fields if not retained_store_field(field.key)
    )
    # Only the published file count includes receipt.json. The receipt
    # cannot include its own digest in its payload inventory.
    return {"files_sha256": hashlib.sha256(inventory).hexdigest(), "file_count": len(files) + 1,
            "pending_count": len(model.pending), "field_count": len(model.fields),
            "unresolved_field_count": unresolved}


def expected(root: Path, role: str, *,
             generation_inputs: list[dict[str, str]] | None = None) -> dict:
    """Project readback facts from one checked source snapshot."""
    from metadata.pipeline.contract import load_metadata

    binaries = {"ui": "nevrotick-ui", "observe": "nevrotick-observe"}
    if role not in binaries:
        raise ValueError("Unsupported version resource role.")
    model = load_metadata(root)
    if generation_inputs is not None:
        observed_inputs: list[dict[str, str]] = [
            {"path": row.path, "sha256": row.sha256} for row in model.inputs
        ]
        if observed_inputs != generation_inputs:
            raise ValueError("Metadata inputs differ from the checked generation.")
    component = next(item for item in model.components if item.id == role)
    if component.file_version is None or component.version is None or component.binary_name != binaries[role]:
        raise ValueError("Missing selected component version facts.")
    major, minor, patch, revision = component.file_version
    high = major << 16 | minor
    low = patch << 16 | revision
    strings = {"CompanyName": model.product.publisher, "FileDescription": component.description,
               "FileVersion": component.version, "InternalName": component.binary_name,
               "OriginalFilename": component.binary_name + ".exe", "ProductName": model.product.name,
               "ProductVersion": component.version}
    optional = {f"component.{role}.pe.{key}": key for key in ("LegalCopyright", "LegalTrademarks", "Comments")}
    strings.update({optional[field.key]: field.value for field in model.fields
                    if field.key in optional and field.value and field.status in {"populated", "derived"}})
    return {"fixed": [0xFEEF04BD, 0x10000, high, low, high, low, 0x3F, 2, 0x40004, 1, 0, 0, 0],
            "strings": strings, "translation": [1033, 1200]}


if __name__ == "__main__":
    # Import the fixed read-only source snapshot under isolated Python.
    root = Path(__file__).resolve().parents[1]
    sys.path.insert(0, str(root))
    if sys.argv[1:] == ["generation"]:
        print(json.dumps(generation_expectation(root), sort_keys=True))
    else:
        print(json.dumps(expected(root, sys.argv[1]), ensure_ascii=True))
