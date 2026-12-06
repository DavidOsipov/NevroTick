# SPDX-License-Identifier: GPL-2.0-only
"""Source-only compiler contract for the separate pre-start watchdog EXE.

This module does not launch a compiler or admit a Windows image. A future native
owner must pin the compiler and reference bytes, protect work/output directories,
observe this exact command, and independently admit the emitted EXE before use.
"""

from __future__ import annotations

from hashlib import sha256
import os
from pathlib import Path
import stat
from typing import BinaryIO


SOURCE_PINS: tuple[tuple[str, str], ...] = (
    (
        "prestart_actor_token.cs",
        "b36ac697c3959c957361feff7779860abd3c7d7b67c85f30fc496145e33da4b1",
    ),
    ("prestart_archive_facts.cs", "59d22b378eca578e10f5c62a407c44571212d1b95fe41c23ab0bdfa52d4e5411"),
    ("prestart_observer_child.cs", "f53b93efd6bedab83d755552d4b58ca041de57ba77ec52663d81d786ad3f9581"),
    ("prestart_scm_window.cs", "7e1ea7a721f45796ef6f176115029f16c7bdf9f99fb1e097aef9f4e96427629b"),
    ("prestart_deployment_job.cs", "5c079094f0a47e6742918f8c738258d2595faf2c1fb014b07af17538b52cb532"),
    ("prestart_deployment_watchdog.cs", "51fb7521965a51f9a47caef99fefc83c1a854f6d41136326143cc7fbf9cfdc95"),
)
OUTPUT_NAME: str = "prestart_deployment_watchdog.exe"
FRAMEWORK64: str = r"C:\Windows\Microsoft.NET\Framework64\v4.0.30319"
FRAMEWORK_REFERENCES: tuple[str, ...] = (
    "mscorlib.dll", "System.dll", "System.Core.dll", "System.Security.dll",
)
MAX_SOURCE_BYTES: int = 128 * 1024


class Incomplete(Exception):
    """The source inputs or proposed compiler command differ from this plan."""


def _source_bytes(path: Path) -> bytes:
    """Read one bounded, unchanged regular source file without following a link."""
    try:
        before: os.stat_result = path.lstat()
        if not stat.S_ISREG(before.st_mode) or not 0 < before.st_size <= MAX_SOURCE_BYTES:
            raise Incomplete(f"watchdog source type or size refused: {path.name}")
        descriptor: int = os.open(path, os.O_RDONLY | os.O_NONBLOCK | os.O_CLOEXEC | os.O_NOFOLLOW)
        try:
            stream: BinaryIO = os.fdopen(descriptor, "rb")
        except BaseException:
            os.close(descriptor)
            raise
        with stream:
            held: os.stat_result = os.fstat(stream.fileno())
            body: bytes = stream.read(MAX_SOURCE_BYTES + 1)
            after: os.stat_result = os.fstat(stream.fileno())
        current: os.stat_result = path.lstat()
    except OSError as error:
        raise Incomplete(f"watchdog source unavailable: {path.name}") from error
    def identity(item: os.stat_result) -> tuple[int, int, int, int, int]:
        return (item.st_dev, item.st_ino, item.st_size, item.st_mtime_ns, item.st_ctime_ns)
    if (not stat.S_ISREG(held.st_mode) or identity(before) != identity(held)
            or identity(held) != identity(after) or identity(after) != identity(current)
            or len(body) != before.st_size):
        raise Incomplete(f"watchdog source changed: {path.name}")
    return body


def admit_sources(source_directory: Path) -> tuple[str, ...]:
    """Check the six ordered current inputs before a future owner stages them."""
    if not isinstance(source_directory, Path) or not source_directory.is_absolute():
        raise Incomplete("watchdog source directory must be absolute")
    try:
        directory: os.stat_result = source_directory.lstat()
        if not stat.S_ISDIR(directory.st_mode) or source_directory.resolve(strict=True) != source_directory:
            raise Incomplete("watchdog source directory must be direct")
    except (OSError, RuntimeError, ValueError) as error:
        raise Incomplete("watchdog source directory unavailable") from error
    for name, expected in SOURCE_PINS:
        if sha256(_source_bytes(source_directory / name)).hexdigest() != expected:
            raise Incomplete(f"watchdog source changed: {name}")
    return tuple(name for name, _ in SOURCE_PINS)


def compiler_args() -> tuple[str, ...]:
    """Return the fixed Framework64 csc arguments, excluding the unpinned EXE path."""
    return (
        "/nologo", "/noconfig", "/target:exe", "/platform:x64",
        "/warnaserror+", "/debug-", "/nostdlib+",
        "/out:output/" + OUTPUT_NAME,
        *("/reference:" + FRAMEWORK64 + "\\" + name for name in FRAMEWORK_REFERENCES),
        *("source/" + name for name, _ in SOURCE_PINS),
    )


def admit_command(observed_args: tuple[str, ...]) -> None:
    """Refuse changed, ambient or crossed arguments before any compiler effect."""
    if (type(observed_args) is not tuple or any(type(value) is not str for value in observed_args)
            or observed_args != compiler_args()):
        raise Incomplete("watchdog compiler command differs")
