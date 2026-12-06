# SPDX-License-Identifier: GPL-2.0-only
"""Read-only B1 diagnostic image handoff for one Sandbox attempt.

The selected cross-link receipt and its private EXE/PDB pair stay in WSL. A
separate controlled owner stages only the exact EXE in a read-only host share.
This module returns fixed ``wsb share`` arguments and the guest executable's
argument vector. The effect owner admits the guest actor and the effective
mappings before launch. This fixed main-checkout route requires a direct
``.git/index``; linked worktrees need separately reviewed index-path admission.
"""

from __future__ import annotations

from dataclasses import dataclass
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import stat
from typing import cast

import prestart_helper_mapping as mapping
from artwork_pri_controller import Refusal as PathRefused, windows_path


ROOT: Path = Path(__file__).resolve().parents[2]
RECORDS: Path = ROOT / "artifacts/windows-services/recovery-20261107-v1"
IMAGE_NAME = "prestart-compiler-owner.exe"
PDB_NAME = "prestart_compiler_owner.pdb"
GUEST_IMAGE = r"C:\SandboxImage"
_SHA256 = re.compile(r"[0-9a-f]{64}\Z")
_GUID = re.compile(r"[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\Z")
_MAX_RECEIPT = 1024 * 1024
_MAX_INDEX = 4 * 1024 * 1024
_MAX_IMAGE = 8 * 1024 * 1024
_MAX_PDB = 16 * 1024 * 1024


class ImageRefused(ValueError):
    """The selected image, share, or staged-index epoch is unavailable."""


@dataclass(frozen=True, slots=True)
class ImageSelection:
    """Pins selected independently of the receipt's own output claims."""

    receipt_sha256: str
    candidate_sha256: str
    image_sha256: str
    pdb_sha256: str


@dataclass(frozen=True, slots=True)
class _Witness:
    identity: tuple[int, int, int, int, int]
    sha256: str


@dataclass(frozen=True, slots=True)
class ImagePlan:
    """One single-use Sandbox ID, three share requests, and guest launch data.

    The same UUID names the Sandbox instance and the guest's private run root.
    An uncertain or failed attempt cannot be retried under that UUID. The owner
    must establish configured current-source admission, an ordinary guest actor,
    actual mappings, private work and terminal process/output custody before
    launch. ``guest_argv`` contains the fixed executable and its sole argument.
    """

    shares: tuple[tuple[str, ...], tuple[str, ...], tuple[str, ...]]
    guest_argv: tuple[str, str]
    run_id: str
    receipt_path: Path
    input_root: Path
    output_root: Path
    image_root: Path
    selection: ImageSelection
    _witnesses: tuple[_Witness, ...]

    def recheck(self) -> None:
        """Refuse replacement since planning before each share or guest launch.

        This readback cannot itself make the next Windows operation atomic.
        The effect owner must keep the checked objects protected and held.
        """
        current = image_plan(self.run_id, self.input_root, self.output_root,
                             self.image_root, self.receipt_path, self.selection)
        if current != self:
            raise ImageRefused("image-plan-changed")


def _require(condition: bool, reason: str) -> None:
    if not condition:
        raise ImageRefused(reason)


def _digest(value: object, reason: str) -> str:
    _require(type(value) is str and _SHA256.fullmatch(value) is not None, reason)
    return cast(str, value)


def _object(value: object, reason: str) -> dict[str, object]:
    _require(type(value) is dict and all(type(key) is str for key in value), reason)
    return cast(dict[str, object], value)


def _directory(path: Path, reason: str) -> _Witness:
    """Reject linked or replaced directories, including linked ancestors."""
    try:
        _require(isinstance(path, Path) and path.is_absolute(), reason)
        before = path.lstat()
        _require(stat.S_ISDIR(before.st_mode) and path.resolve(strict=True) == path,
                 reason)
        after = path.lstat()
        _require(_identity(before) == _identity(after), reason)
        return _Witness(_identity(before), "")
    except (OSError, RuntimeError, ValueError) as error:
        if isinstance(error, ImageRefused):
            raise
        raise ImageRefused(reason) from error


def _identity(item: os.stat_result) -> tuple[int, int, int, int, int]:
    return (item.st_dev, item.st_ino, item.st_size,
            item.st_mtime_ns, item.st_ctime_ns)


def _held_bytes(path: Path, maximum: int, reason: str) -> tuple[bytes, _Witness]:
    """Hash an exact direct regular file through a no-follow held descriptor."""
    try:
        before = path.lstat()
        _require(stat.S_ISREG(before.st_mode) and 0 < before.st_size <= maximum, reason)
        descriptor = os.open(path, os.O_RDONLY | os.O_NONBLOCK | os.O_CLOEXEC | os.O_NOFOLLOW)
        with os.fdopen(descriptor, "rb") as stream:
            held = os.fstat(stream.fileno())
            _require(stat.S_ISREG(held.st_mode) and _identity(held) == _identity(before),
                     reason)
            body = stream.read(maximum + 1)
            _require(len(body) == before.st_size and len(body) <= maximum
                     and not stream.read(1), reason)
            after = os.fstat(stream.fileno())
        current = path.lstat()
        _require(_identity(before) == _identity(held) == _identity(after)
                 == _identity(current), reason)
        return body, _Witness(_identity(before), sha256(body).hexdigest())
    except (OSError, ValueError) as error:
        if isinstance(error, ImageRefused):
            raise
        raise ImageRefused(reason) from error


def _roster(root: Path, expected: frozenset[str], reason: str) -> None:
    try:
        with os.scandir(root) as entries:
            seen: set[str] = set()
            for entry in entries:
                _require(entry.name in expected and entry.name not in seen, reason)
                seen.add(entry.name)
            _require(seen == expected, reason)
    except OSError as error:
        raise ImageRefused(reason) from error


def _pairs(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def _constant(value: str) -> object:
    raise ValueError("non-JSON constant: " + value)


def _receipt(body: bytes, path: Path, selection: ImageSelection,
             index_sha256: str) -> tuple[str, str, Path, Path]:
    """Bind the only selected export to this main checkout's staged index."""
    try:
        decoded: object = json.loads(body, object_pairs_hook=_pairs,
                                     parse_constant=_constant)
    except (UnicodeError, ValueError, RecursionError) as error:
        raise ImageRefused("image-receipt-json") from error
    record = _object(decoded, "image-receipt-shape")
    _require(record.get("lane") == "prestart-link" and record.get("status") == "passed"
             and record.get("native_execution") is False
             and record.get("bookends_passed") is True
             and record.get("index_bytes_unchanged") is True
             and record.get("selected_link_recipe") ==
             "scripts/cross-link-service-fixture.py:run/prestart-link"
             and record.get("candidate_sha256") == selection.candidate_sha256,
             "image-receipt-qualification")
    commands = record.get("commands")
    _require(type(commands) is list and len(commands) == 2,
             "image-receipt-commands")
    for command in cast(list[object], commands):
        outcome = _object(command, "image-receipt-command")
        _require("exit_code" in outcome and type(outcome["exit_code"]) is int
                 and outcome["exit_code"] == 0 and "failure" in outcome
                 and outcome["failure"] is None, "image-receipt-command")
    expected_index: dict[str, str] = {
        "path": str(ROOT / ".git/index"), "sha256": index_sha256,
    }
    _require(record.get("index_before") == expected_index
             and record.get("index_after") == expected_index,
             "image-receipt-source-epoch")
    artifacts = _object(record.get("artifacts"), "image-receipt-artifacts")
    _require(frozenset(artifacts) == {"prestart-compiler-owner"},
             "image-receipt-artifacts")
    artifact = _object(artifacts["prestart-compiler-owner"],
                       "image-receipt-artifact")
    _require(artifact.get("selected_preentry_owner") ==
             "scripts/cross-link-service-fixture.py:run/prestart-link",
             "image-receipt-owner")
    role = _object(artifact.get("source_role"), "image-receipt-role")
    _require(role.get("role") == "prestart-compiler-owner"
             and role.get("artifact") == IMAGE_NAME
             and role.get("activation_owner") == "ordinary-user-sandbox-controller"
             and role.get("runtime_policy") == "pending-complete-role-qualification",
             "image-receipt-role")
    image_digest = _digest(artifact.get("image_sha256"), "image-receipt-image-pin")
    pdb_digest = _digest(artifact.get("pdb_sha256"), "image-receipt-pdb-pin")
    _require(image_digest == selection.image_sha256
             and pdb_digest == selection.pdb_sha256,
             "image-receipt-selected-pair")
    export = path.parent / (path.stem + "-artifacts")
    expected_image = export / IMAGE_NAME
    expected_pdb = export / PDB_NAME
    _require(artifact.get("image") == expected_image.relative_to(ROOT).as_posix()
             and artifact.get("pdb") == expected_pdb.relative_to(ROOT).as_posix(),
             "image-receipt-export-path")
    raw_pe = _object(artifact.get("raw_pe"), "image-receipt-pe")
    pdb_identity = _object(artifact.get("pdb_identity"), "image-receipt-pdb")
    guid = raw_pe.get("codeview_guid")
    age = raw_pe.get("codeview_age")
    _require(raw_pe.get("image_sha256") == image_digest
             and raw_pe.get("subsystem") == "console"
             and type(raw_pe.get("dependent_load_flags")) is int
             and raw_pe["dependent_load_flags"] == 0xA00
             and raw_pe.get("codeview_path") == PDB_NAME
             and pdb_identity.get("sha256") == pdb_digest
             and type(guid) is str and _GUID.fullmatch(guid) is not None
             and pdb_identity.get("guid") == guid
             and type(age) is int and 0 < age <= 0xFFFFFFFF
             and type(pdb_identity.get("age")) is int
             and pdb_identity["age"] == age,
             "image-receipt-static-pair")
    return image_digest, pdb_digest, expected_image, expected_pdb


def _separate(paths: tuple[str, str, str], roots: tuple[Path, Path, Path]) -> None:
    """Refuse same or nested Windows paths and same native file objects."""
    for index, path in enumerate(paths):
        parts = tuple(component.casefold() for component in path.split("\\"))
        for other_index in range(index + 1, len(paths)):
            other = tuple(component.casefold() for component in paths[other_index].split("\\"))
            if (parts == other or parts == other[:len(parts)]
                    or other == parts[:len(other)]
                    or roots[index].samefile(roots[other_index])):
                raise ImageRefused("image-share-overlap")


def image_plan(run_id: str, input_root: Path, output_root: Path,
               image_root: Path, receipt_path: Path,
               selection: ImageSelection) -> ImagePlan:
    """Admit one exact cross-linked image and return fixed handoff data.

    The owner must separately run configured source-identity admission for the
    exact current candidate and recheck before each share and launch. Effective
    mapped objects, an ordinary guest actor, private work and bounded output
    are launch prerequisites. Terminal child and transfer evidence must follow
    the actual run. A failed or uncertain run consumes the UUID.
    """
    _require(type(selection) is ImageSelection, "image-selection")
    for value in (selection.receipt_sha256, selection.candidate_sha256,
                  selection.image_sha256, selection.pdb_sha256):
        _digest(value, "image-selection")
    try:
        source_shares = mapping.share_plan(run_id, input_root, output_root)
        _require(isinstance(receipt_path, Path) and receipt_path.is_absolute()
                 and receipt_path.parent == RECORDS and receipt_path.name.startswith("cross-")
                 and receipt_path.name.endswith(".json"), "image-receipt-path")
        _require(isinstance(image_root, Path) and image_root.is_absolute(),
                 "image-share-path")
        image_windows: str = windows_path(image_root)
        _separate((source_shares[0][4], source_shares[1][4], image_windows),
                  (input_root, output_root, image_root))
        input_witness = _directory(input_root, "image-input-root")
        root_witness = _directory(ROOT, "image-checkout-root")
        git_witness = _directory(ROOT / ".git", "image-index-root")
        source_root = input_root / "source"
        source_witness = _directory(source_root, "image-source-root")
        source_file_witnesses = tuple(
            _held_bytes(source_root / name, mapping.helper.MAX_SOURCE_BYTES,
                        "image-source-file")[1]
            for name, _ in mapping.helper.SOURCE_PINS
        )
        output_witness = _directory(output_root, "image-output-root")
        image_witness = _directory(image_root, "image-share-root")
        _roster(image_root, frozenset({IMAGE_NAME}), "image-share-roster")
        record_witness = _directory(RECORDS, "image-receipt-root")
        index, index_witness = _held_bytes(ROOT / ".git/index", _MAX_INDEX,
                                           "image-index")
        receipt, receipt_witness = _held_bytes(receipt_path, _MAX_RECEIPT,
                                               "image-receipt")
        _require(receipt_witness.sha256 == selection.receipt_sha256,
                 "image-receipt-pin")
        image_digest, pdb_digest, exported_image, exported_pdb = _receipt(
            receipt, receipt_path, selection, sha256(index).hexdigest())
        export_witness = _directory(exported_image.parent, "image-export-root")
        exported_exe, exported_exe_witness = _held_bytes(
            exported_image, _MAX_IMAGE, "image-export-exe")
        _, exported_pdb_witness = _held_bytes(
            exported_pdb, _MAX_PDB, "image-export-pdb")
        _require(exported_exe_witness.sha256 == image_digest
                 and exported_pdb_witness.sha256 == pdb_digest,
                 "image-export-pair")
        staged_exe, staged_witness = _held_bytes(
            image_root / IMAGE_NAME, _MAX_IMAGE, "image-share-exe")
        _require(staged_witness.sha256 == image_digest and staged_exe == exported_exe,
                 "image-share-exe")
        _roster(image_root, frozenset({IMAGE_NAME}), "image-share-roster")
        _require(_directory(ROOT, "image-checkout-root") == root_witness
                 and _directory(ROOT / ".git", "image-index-root") == git_witness
                 and _directory(input_root, "image-input-root") == input_witness
                 and _directory(output_root, "image-output-root") == output_witness
                 and _directory(image_root, "image-share-root") == image_witness
                 and _directory(source_root, "image-source-root") == source_witness
                 and _directory(exported_image.parent, "image-export-root") == export_witness
                 and _directory(RECORDS, "image-receipt-root") == record_witness,
                 "image-directory-changed")
        _require(mapping.share_plan(run_id, input_root, output_root) == source_shares
                 and tuple(_held_bytes(source_root / name,
                                       mapping.helper.MAX_SOURCE_BYTES,
                                       "image-source-file")[1]
                           for name, _ in mapping.helper.SOURCE_PINS)
                 == source_file_witnesses,
                 "image-source-changed")
        _require(_held_bytes(ROOT / ".git/index", _MAX_INDEX, "image-index")[1]
                 == index_witness
                 and _held_bytes(receipt_path, _MAX_RECEIPT, "image-receipt")[1]
                 == receipt_witness
                 and _held_bytes(exported_image, _MAX_IMAGE, "image-export-exe")[1]
                 == exported_exe_witness
                 and _held_bytes(exported_pdb, _MAX_PDB, "image-export-pdb")[1]
                 == exported_pdb_witness
                 and _held_bytes(image_root / IMAGE_NAME, _MAX_IMAGE, "image-share-exe")[1]
                 == staged_witness,
                 "image-bytes-changed")
        image_share = ("share", "--id", run_id, "--host-path", image_windows,
                       "--sandbox-path", GUEST_IMAGE)
        guest_argv: tuple[str, str] = (GUEST_IMAGE + "\\" + IMAGE_NAME, run_id)
        return ImagePlan((*source_shares, image_share), guest_argv, run_id,
                         receipt_path, input_root, output_root, image_root,
                         selection, (root_witness, git_witness,
                                     input_witness, source_witness,
                                     *source_file_witnesses, output_witness, image_witness,
                                     record_witness, index_witness, receipt_witness,
                                     export_witness, exported_exe_witness,
                                     exported_pdb_witness, staged_witness))
    except (OSError, RuntimeError, PathRefused, mapping.MappingRefused) as error:
        raise ImageRefused("image-handoff-admission") from error
