# SPDX-License-Identifier: GPL-2.0-only
"""Source-only share plan for one owned B1 pre-start helper Sandbox run.

The input share contains only ``source/`` and its four pinned C# leaves. The
separate output share starts empty. This module neither invokes ``wsb`` nor
proves that a requested mapping became effective. The run owner must retain
the directories and recheck their identity and contents at the share effect.
"""

from __future__ import annotations

import os
from pathlib import Path
import stat
import sys
from uuid import UUID

_MSIX: Path = Path(__file__).resolve().parents[1] / "windows-service-fixture" / "msix"
sys.path.insert(0, str(_MSIX))

import prestart_helper_build as helper  # noqa: E402
from artwork_pri_controller import Refusal as PathRefused, windows_path  # noqa: E402


class MappingRefused(ValueError):
    """The fixed run, share paths, or input bytes cannot be admitted."""


ShareArgs = tuple[str, ...]
MappingPlan = tuple[ShareArgs, ShareArgs]


def _checked_windows_path(path: Path) -> str:
    """Translate cyclic path-resolution refusal at this fixed mapping boundary."""
    try:
        return windows_path(path)
    except RuntimeError as error:
        # pathlib raises RuntimeError for a symbolic-link loop on Python 3.12.
        raise MappingRefused("share-path-resolution") from error


def _roster(directory: Path, names: frozenset[str]) -> None:
    """Require an exact small directory roster without following linked roots."""
    try:
        if not stat.S_ISDIR(directory.lstat().st_mode):
            raise MappingRefused("share-directory-kind")
        seen: set[str] = set()
        with os.scandir(directory) as entries:
            for entry in entries:
                if entry.name not in names or entry.name in seen:
                    raise MappingRefused("share-roster")
                seen.add(entry.name)
        if seen != names:
            raise MappingRefused("share-roster")
    except OSError as error:
        raise MappingRefused("share-directory-unavailable") from error


def share_plan(run_id: str, input_root: Path, output_root: Path) -> MappingPlan:
    """Return only fixed input/read-only and output/writable ``wsb`` arguments.

    The canonical nonzero UUID is the run owner's requested Sandbox ID. Its
    ownership and observed live identity must be established independently.
    Guest paths and commands are fixed here and cannot be caller selected.
    """
    if type(run_id) is not str or len(run_id) != 36:
        raise MappingRefused("run-id")
    try:
        identity: UUID = UUID(run_id)
    except ValueError as error:
        raise MappingRefused("run-id") from error
    if identity.int == 0 or str(identity) != run_id:
        raise MappingRefused("run-id")
    if not isinstance(input_root, Path) or not isinstance(output_root, Path) or (
        not input_root.is_absolute() or not output_root.is_absolute()
    ):
        raise MappingRefused("share-path")
    try:
        input_windows: str = _checked_windows_path(input_root)
        output_windows: str = _checked_windows_path(output_root)
        input_parts: tuple[str, ...] = tuple(part.casefold() for part in input_windows.split("\\"))
        output_parts: tuple[str, ...] = tuple(part.casefold() for part in output_windows.split("\\"))
        if input_parts == output_parts or input_parts == output_parts[:len(input_parts)] or (
            output_parts == input_parts[:len(output_parts)]
        ) or input_root.samefile(output_root):
            raise MappingRefused("share-overlap")
        _roster(input_root, frozenset({"source"}))
        source: Path = input_root / "source"
        _roster(source, frozenset(name for name, _ in helper.SOURCE_PINS))
        source_windows: str = input_windows + r"\source"
        if _checked_windows_path(source) != source_windows or any(
            _checked_windows_path(source / name) != source_windows + "\\" + name
            for name, _ in helper.SOURCE_PINS
        ):
            raise MappingRefused("share-source-path")
        helper.admit_sources(source)
        _roster(output_root, frozenset())
        _roster(input_root, frozenset({"source"}))
        _roster(source, frozenset(name for name, _ in helper.SOURCE_PINS))
        if (_checked_windows_path(input_root) != input_windows
                or _checked_windows_path(output_root) != output_windows):
            raise MappingRefused("share-path-changed")
    except (OSError, PathRefused, helper.Incomplete) as error:
        raise MappingRefused("share-admission") from error
    return (
        ("share", "--id", run_id, "--host-path", input_windows,
         "--sandbox-path", r"C:\SandboxInput"),
        ("share", "--id", run_id, "--host-path", output_windows,
         "--sandbox-path", r"C:\SandboxOutput", "--allow-write"),
    )
