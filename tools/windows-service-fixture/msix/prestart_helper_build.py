# SPDX-License-Identifier: GPL-2.0-only
"""Fixed source, command, and output contract for a candidate pre-start helper.

This WSL-side module never launches a compiler. The Windows build owner must admit the
actual Framework64 compiler, reference assemblies, process/job lifetime, and
fresh private work directory with no outside writers before executing
``compiler_args()``. A produced
DLL receives source attribution only after the owner observes that exact
command and a WSL output reader accepts an independently supplied output pin.
"""

from __future__ import annotations

from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import stat


SOURCE_PINS: tuple[tuple[str, str], ...] = (
    (
        "prestart_actor_token.cs",
        "b36ac697c3959c957361feff7779860abd3c7d7b67c85f30fc496145e33da4b1",
    ),
    ("prestart_observer_child.cs", "f53b93efd6bedab83d755552d4b58ca041de57ba77ec52663d81d786ad3f9581"),
    ("prestart_archive_facts.cs", "59d22b378eca578e10f5c62a407c44571212d1b95fe41c23ab0bdfa52d4e5411"),
    ("prestart_scm_window.cs", "7e1ea7a721f45796ef6f176115029f16c7bdf9f99fb1e097aef9f4e96427629b"),
)
OUTPUT_NAME = "prestart_deployment_helpers.dll"
FRAMEWORK64: str = r"C:\Windows\Microsoft.NET\Framework64\v4.0.30319"
FRAMEWORK_REFERENCES: tuple[str, ...] = (
    "mscorlib.dll", "System.dll", "System.Core.dll", "System.Security.dll",
)
MAX_SOURCE_BYTES = 128 * 1024
MAX_OUTPUT_BYTES = 2 * 1024 * 1024
MAX_RECEIPT_BYTES = 8192
MAX_STREAM_BYTES = 64 * 1024
_SHA256 = re.compile(r"[0-9a-f]{64}\Z")
_RUN_ID = re.compile(r"[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\Z")


class Incomplete(Exception):
    """The exact candidate input, command, or output could not be admitted."""


@dataclass(frozen=True, slots=True)
class FilePin:
    size: int
    sha256: str


def _require(condition: bool, reason: str) -> None:
    if not condition:
        raise Incomplete(reason)


def _regular_bytes(path: Path, maximum: int) -> bytes:
    """Read one bounded non-symlink regular file with held identity bookends."""
    try:
        before: os.stat_result = path.lstat()
        _require(stat.S_ISREG(before.st_mode) and 0 < before.st_size <= maximum,
                 f"helper file type or size refused: {path.name}")
        flags: int = os.O_RDONLY | os.O_NONBLOCK | os.O_CLOEXEC | os.O_NOFOLLOW
        descriptor: int = os.open(path, flags)
        try:
            stream = os.fdopen(descriptor, "rb")
        except BaseException as primary:
            try:
                os.close(descriptor)
            except OSError:
                primary.add_note("helper file descriptor close failed")
            raise
        with stream:
            held: os.stat_result = os.fstat(stream.fileno())
            _require(stat.S_ISREG(held.st_mode) and
                     (held.st_dev, held.st_ino, held.st_size) ==
                     (before.st_dev, before.st_ino, before.st_size),
                     f"helper file identity changed: {path.name}")
            body: bytes = stream.read(maximum + 1)
            _require(len(body) == before.st_size and not stream.read(1),
                     f"helper file extent changed: {path.name}")
            after: os.stat_result = os.fstat(stream.fileno())
        current: os.stat_result = path.lstat()
        def identity(item: os.stat_result) -> tuple[int, int, int, int, int]:
            return (item.st_dev, item.st_ino, item.st_size,
                    item.st_mtime_ns, item.st_ctime_ns)
        _require(identity(before) == identity(held) == identity(after) == identity(current),
                 f"helper file identity changed: {path.name}")
        return body
    except (OSError, ValueError) as error:
        raise Incomplete(f"helper file unavailable: {path.name}") from error


def _directory(path: Path, label: str) -> None:
    _require(isinstance(path, Path) and path.is_absolute(), f"{label} must be an absolute path")
    try:
        before: os.stat_result = path.lstat()
        _require(stat.S_ISDIR(before.st_mode) and path.resolve(strict=True) == path,
                 f"{label} must be a direct directory")
    except (OSError, ValueError, RuntimeError) as error:
        raise Incomplete(f"{label} unavailable") from error


def admit_sources(source_directory: Path) -> tuple[FilePin, ...]:
    """Bind the four exact C# inputs in the order used by the compile plan."""
    _directory(source_directory, "helper source directory")
    pins: list[FilePin] = []
    for name, expected in SOURCE_PINS:
        body = _regular_bytes(source_directory / name, MAX_SOURCE_BYTES)
        actual: str = sha256(body).hexdigest()
        _require(actual == expected, f"helper source changed: {name}")
        pins.append(FilePin(len(body), actual))
    return tuple(pins)


def compiler_args() -> tuple[str, ...]:
    """Return the closed Framework64 csc argument vector, excluding its path.

    The owner must bind the executable and each explicit reference independently.
    The private work directory contains protected `source/` and fresh empty
    `output/`; the owner must recheck staged sources at the compiler effect.
    /nostdlib+ disables the implicit mscorlib reference. No response file,
    ambient csc.rsp, generated PDB or XML output is selected.
    """
    return ("/nologo", "/noconfig", "/target:library", "/platform:x64",
            "/warnaserror+", "/debug-", "/nostdlib+",
            "/out:output/" + OUTPUT_NAME,
            *("/reference:" + FRAMEWORK64 + "\\" + name for name in FRAMEWORK_REFERENCES),
            *("source/" + name for name, _ in SOURCE_PINS))


def admit_command(observed_args: tuple[str, ...]) -> None:
    """Refuse missing, reordered, extra, or substituted compiler arguments."""
    _require(type(observed_args) is tuple and all(type(arg) is str for arg in observed_args)
             and observed_args == compiler_args(), "helper compiler command differs")


def _admit_pin(expected: FilePin) -> None:
    """Require an independent, exact-sized output pin before reading output."""
    _require(type(expected) is FilePin and type(expected.size) is int
             and 0 < expected.size <= MAX_OUTPUT_BYTES and type(expected.sha256) is str
             and _SHA256.fullmatch(expected.sha256) is not None,
             "helper output pin invalid")


def _inventory(directory: Path, expected: frozenset[str]) -> None:
    """Require an exact bounded leaf roster at a fixed output directory."""
    try:
        names: set[str] = set()
        with os.scandir(directory) as entries:
            for entry in entries:
                names.add(entry.name)
                if len(names) > len(expected):
                    raise Incomplete("helper output inventory differs")
    except OSError as error:
        raise Incomplete("helper output inventory unavailable") from error
    _require(names == expected, "helper output inventory differs")


def _directory_bookend(directory: Path) -> tuple[int, int, int, int]:
    """Capture one direct directory identity, translating share loss."""
    try:
        item = directory.lstat()
    except OSError as error:
        raise Incomplete("helper owner output directory unavailable") from error
    _require(stat.S_ISDIR(item.st_mode), "helper owner output directory changed")
    return (item.st_dev, item.st_ino, item.st_mtime_ns, item.st_ctime_ns)


@contextmanager
def _held_owner_directory(directory: Path) -> Iterator[int]:
    """Hold the checked output inode through the owner receipt and DLL read."""
    before: tuple[int, int, int, int] = _directory_bookend(directory)
    flags: int = os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC | os.O_NOFOLLOW
    try:
        descriptor: int = os.open(directory, flags)
    except OSError as error:
        raise Incomplete("helper owner output directory unavailable") from error
    try:
        try:
            held: os.stat_result = os.fstat(descriptor)
        except OSError as error:
            raise Incomplete("helper owner output directory unavailable") from error
        _require(stat.S_ISDIR(held.st_mode)
                 and (held.st_dev, held.st_ino, held.st_mtime_ns, held.st_ctime_ns) == before,
                 "helper owner output directory changed")
        _directory(directory, "helper owner output directory")
        yield descriptor
        try:
            after: os.stat_result = os.fstat(descriptor)
        except OSError as error:
            raise Incomplete("helper owner output directory unavailable") from error
        _directory(directory, "helper owner output directory")
        _require(stat.S_ISDIR(after.st_mode)
                 and (after.st_dev, after.st_ino, after.st_mtime_ns, after.st_ctime_ns) == before
                 and _directory_bookend(directory) == before,
                 "helper owner output directory changed")
    except BaseException as primary:
        try:
            os.close(descriptor)
        except OSError:
            primary.add_note("helper owner output directory close failed")
        raise
    else:
        try:
            os.close(descriptor)
        except OSError as error:
            raise Incomplete("helper owner output directory close failed") from error


def _owner_inventory(descriptor: int, expected: frozenset[str]) -> None:
    """Check the exact bounded roster relative to the held output inode."""
    try:
        names: set[str] = set()
        with os.scandir(descriptor) as entries:
            for entry in entries:
                names.add(entry.name)
                if len(names) > len(expected):
                    raise Incomplete("helper output inventory differs")
    except OSError as error:
        raise Incomplete("helper output inventory unavailable") from error
    _require(names == expected, "helper output inventory differs")


def _owner_regular_bytes(descriptor: int, name: str, maximum: int) -> bytes:
    """Read a fixed leaf relative to one held output directory descriptor."""
    try:
        before: os.stat_result = os.stat(name, dir_fd=descriptor, follow_symlinks=False)
        _require(stat.S_ISREG(before.st_mode) and 0 < before.st_size <= maximum,
                 f"helper file type or size refused: {name}")
        flags: int = os.O_RDONLY | os.O_NONBLOCK | os.O_CLOEXEC | os.O_NOFOLLOW
        file_descriptor: int = os.open(name, flags, dir_fd=descriptor)
        try:
            stream = os.fdopen(file_descriptor, "rb")
        except BaseException as primary:
            try:
                os.close(file_descriptor)
            except OSError:
                primary.add_note("helper file descriptor close failed")
            raise
        with stream:
            held: os.stat_result = os.fstat(stream.fileno())
            _require(stat.S_ISREG(held.st_mode)
                     and (held.st_dev, held.st_ino, held.st_size)
                     == (before.st_dev, before.st_ino, before.st_size),
                     f"helper file identity changed: {name}")
            body: bytes = stream.read(maximum + 1)
            _require(len(body) == before.st_size and not stream.read(1),
                     f"helper file extent changed: {name}")
            after: os.stat_result = os.fstat(stream.fileno())
        current: os.stat_result = os.stat(name, dir_fd=descriptor, follow_symlinks=False)
        def identity(item: os.stat_result) -> tuple[int, int, int, int, int, int]:
            return (item.st_mode, item.st_dev, item.st_ino, item.st_size,
                    item.st_mtime_ns, item.st_ctime_ns)
        _require(identity(before) == identity(held) == identity(after) == identity(current),
                 f"helper file identity changed: {name}")
        return body
    except (OSError, ValueError) as error:
        raise Incomplete(f"helper file unavailable: {name}") from error


def admit_output(output_directory: Path, expected: FilePin) -> bytes:
    """Read a DLL-only transfer against a separately accepted byte pin.

    This verifies identity and extent, not CLR types, source provenance, tool
    identity, signing, actual load, or installed native policy.
    """
    _directory(output_directory, "helper output directory")
    _admit_pin(expected)
    _inventory(output_directory, frozenset({OUTPUT_NAME}))
    body = _regular_bytes(output_directory / OUTPUT_NAME, MAX_OUTPUT_BYTES)
    _require(len(body) == expected.size and sha256(body).hexdigest() == expected.sha256,
             "helper output differs from independent pin")
    return body


def _unique_pairs(pairs: list[tuple[str, object]]) -> dict[str, object]:
    """Reject duplicate receipt fields before a later value can replace one."""
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate receipt field")
        result[key] = value
    return result


def _reject_constant(value: str) -> object:
    """Reject non-JSON floating constants in a native receipt."""
    raise ValueError(f"invalid JSON constant: {value}")


def admit_owner_output(output_directory: Path, expected: FilePin, expected_run: str, *,
                       expected_compiler_sha256: str,
                       expected_reference_sha256: tuple[str, str, str, str]) -> bytes:
    """Check the observed output against independently supplied input and DLL pins.

    Supply the reference hashes in FRAMEWORK_REFERENCES order from the
    independently admitted compiler inputs. Effective Sandbox mapping,
    actor/job custody and the compiler effect require separate native evidence.
    """
    _directory(output_directory, "helper owner output directory")
    _admit_pin(expected)
    _require(type(expected_run) is str and _RUN_ID.fullmatch(expected_run) is not None
             and expected_run.replace("-", "") != "0" * 32,
             "helper owner run invalid")
    _require(type(expected_compiler_sha256) is str
             and _SHA256.fullmatch(expected_compiler_sha256) is not None,
             "helper expected compiler digest invalid")
    _require(type(expected_reference_sha256) is tuple
             and len(expected_reference_sha256) == len(FRAMEWORK_REFERENCES)
             and all(type(value) is str and _SHA256.fullmatch(value) is not None
                     for value in expected_reference_sha256),
             "helper expected reference digests invalid")
    with _held_owner_directory(output_directory) as descriptor:
        roster = frozenset({OUTPUT_NAME, "receipt.json"})
        _owner_inventory(descriptor, roster)
        receipt_bytes = _owner_regular_bytes(descriptor, "receipt.json", MAX_RECEIPT_BYTES)
        body = _owner_regular_bytes(descriptor, OUTPUT_NAME, MAX_OUTPUT_BYTES)
        _admit_owner_receipt(receipt_bytes, body, expected, expected_run,
                             expected_compiler_sha256, expected_reference_sha256)
        _owner_inventory(descriptor, roster)
        return body


def _admit_owner_receipt(receipt_bytes: bytes, body: bytes, expected: FilePin,
                         expected_run: str, expected_compiler_sha256: str,
                         expected_reference_sha256: tuple[str, str, str, str]) -> None:
    """Admit the bounded native receipt against independent input and DLL pins."""
    try:
        receipt = json.loads(receipt_bytes, object_pairs_hook=_unique_pairs,
                             parse_constant=_reject_constant)
    except (UnicodeError, ValueError, RecursionError) as error:
        raise Incomplete("helper owner receipt invalid") from error
    fields = frozenset({
        "schema", "status", "run", "compiler_sha256", "reference_sha256",
        "source_sha256", "command", "original_pid", "total_processes",
        "job_active_processes", "job_limit_terminations", "exit_code",
        "stdout_bytes", "stdout_sha256", "stderr_bytes", "stderr_sha256",
        "dll_bytes", "dll_sha256", "native_execution", "independent_output_pin",
        "terminal_handles_closed",
    })
    _require(type(receipt) is dict and frozenset(receipt) == fields,
             "helper owner receipt shape differs")
    _require(type(receipt["schema"]) is int and receipt["schema"] == 1
             and receipt["status"] == "OutputObservedOnly"
             and type(receipt["run"]) is str and receipt["run"] == expected_run
             and receipt["command"] == "fixed-prestart-helper-v1"
             and receipt["native_execution"] is True
             and receipt["independent_output_pin"] is False
             and receipt["terminal_handles_closed"] is True,
             "helper owner receipt meaning differs")
    for key in ("compiler_sha256", "stdout_sha256", "stderr_sha256", "dll_sha256"):
        _require(type(receipt[key]) is str and _SHA256.fullmatch(receipt[key]) is not None,
                 "helper owner receipt digest invalid")
    _require(receipt["compiler_sha256"] == expected_compiler_sha256,
             "helper owner compiler digest differs")
    for key, required, refusal in (
        ("reference_sha256", expected_reference_sha256, "helper owner reference digests differ"),
        ("source_sha256", tuple(pin for _, pin in SOURCE_PINS), "helper owner source digests differ"),
    ):
        values: object = receipt[key]
        if (type(values) is not list or len(values) != len(required)
                or any(type(value) is not str or _SHA256.fullmatch(value) is None for value in values)):
            raise Incomplete("helper owner receipt input digests invalid")
        _require(tuple(values) == required, refusal)
    for key, minimum, maximum in (
        ("original_pid", 1, 0xffff_ffff),
        ("total_processes", 1, 0xffff_ffff),
        ("job_active_processes", 0, 0),
        ("job_limit_terminations", 0, 0),
        ("exit_code", 0, 0),
        ("stdout_bytes", 0, MAX_STREAM_BYTES),
        ("stderr_bytes", 0, MAX_STREAM_BYTES),
        ("dll_bytes", 1, MAX_OUTPUT_BYTES),
    ):
        _require(type(receipt[key]) is int and minimum <= receipt[key] <= maximum,
                 "helper owner receipt count invalid")
    digest = sha256(body).hexdigest()
    _require(len(body) == expected.size and digest == expected.sha256,
             "helper output differs from independent pin")
    _require(receipt["dll_bytes"] == len(body) and receipt["dll_sha256"] == digest,
             "helper owner observed DLL differs")
