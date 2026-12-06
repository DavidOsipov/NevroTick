#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-only
"""Build one source-bound, unsigned Inert.exe in WSL for static inspection.

This fixed laboratory recipe does not execute, sign, package, or install the PE.
It does not reuse the missing historical build-r4.sh or its earlier image pin.
Invoke with ``python3 -I -B build_inert.py --output ABSOLUTE_PRIVATE_PATH``.
"""
from __future__ import annotations

import sys

if sys.flags.isolated != 1 or sys.flags.optimize != 0 or sys.flags.dont_write_bytecode != 1:
    raise SystemExit("Inert build requires Python -I -B without optimization.")
sys.dont_write_bytecode = True

import argparse
import ctypes
import errno
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import resource
import shutil
import signal
import stat
import subprocess
import tempfile
import time
from types import ModuleType
from typing import BinaryIO, TypedDict


ROOT = Path(__file__).resolve().parents[3]
SELF = ROOT / "tools/windows-service-fixture/msix/build_inert.py"
SOURCE_DIR = ROOT / "tools/windows-service-fixture/msix"
SOURCE_PINS: dict[str, str] = {
    "inert.c": "a971cb8858f4525966d469e24ef9c93d4245e36425ae6bc98fd9b1929fb18e61",
    "inert_v3.c": "e3dc8af8e931437fb825e8e5b1c916a0b7b7ca5ae61e8bdbf66b772f2234050d",
    "inert_admission.h": "91ee558b6f4b8de80a1f339461437a4a0c84b93fa599c07c25f6344e51f93a47",
    "baseline_native_cpuid.h": "a0109bb1a3a3a64e150b41bd88cd4eb19135eb9eb0e8dd323a7afe43acb77384",
}
PE_READER = ROOT / "scripts/windows_pe.py"
PE_READER_PIN = "7101d57ee2a349355d5d24c9f0cbd5c4de26d53ecf8a6e2968bd62793ecc6a59"

CLANG = Path("/usr/lib/llvm-18/bin/clang")
LLVM_ROOT = Path("/usr/lib/llvm-18/lib")
RUST_LLVM = Path.home() / ".rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin"
XWIN_CONFIG = Path.home() / ".local/share/nevrotick/xwin.json"
XWIN_INVENTORY = Path("/mnt/c/Users/perso/AppData/Local/NevroTick/ui-m0/xwin-installed-inventory.json")
XWIN_BINARY = Path.home() / ".cargo/bin/xwin"
CRT_LIBRARY = "crt/lib/x86_64/libcmt.lib"
CRT_TYPE_SERVER_PDB = Path.home() / ".local/share/nevrotick/inert-crt-symbols/libcmt.amd64.pdb"
CRT_TYPE_SERVER_PDB_PIN = "b9a941afdf078e9caeb04fdfc7fafbea16404e9fd2aee349d71515d5a9af9885"
CRT_INPUT_LIMIT = 16 * 1024 * 1024
TOOL_PINS: dict[Path, str] = {
    CLANG: "8ef402d453d1ba4902e4ee0f0f847f6cfa01400c95aa43c24e97818b9c0e3f45",
    LLVM_ROOT / "libclang-cpp.so.18.1": "b9592746f7f8ff1156680fb1fad5faf5486df7a67aca8327cc959463416c6718",
    LLVM_ROOT / "libLLVM.so.1": "5c3a63957e28c15cdf1503892074f032d29b72e36a9824a77dfa87e48a0dafb0",
    RUST_LLVM / "rust-lld": "9fe419ad20d121580a5289b36b4c32a1d4ce13cf6c5d113d71d890a1a43cdeba",
    RUST_LLVM / "llvm-readobj": "867e1f5d2a6d277d4ba5d01ba8205f301d1734ff6e7bb64663e2c8aaa2b35d63",
    RUST_LLVM / "llvm-objdump": "cdaa6148ae4317023a3658dba98f153b8433ca343690d35b17100dde2b985353",
    XWIN_BINARY: "0cb5d482ccf9364d0e8f3349c96ec9d781a15cfd8b0c100f364c796599190415",
    XWIN_CONFIG: "d8a7b7a2d16dee0302b99e18e1f86534cd53cc70c773311e139eb7f3e1a4d047",
    XWIN_INVENTORY: "48114afe26f3995c60e75d93204b95ee09b5245d54c129271df3b2e4ca4c7cf9",
}
LIBRARY_PINS: dict[str, str] = {
    CRT_LIBRARY: "d4cc4c224455825dec1669f9ad6a9872a4f5b37ed1daae1fd0b9044d7650d908",
    "sdk/lib/um/x86_64/kernel32.Lib": "8ba8dab9adec752047d4f136852e8136d01836bff39bbb56a20ac5f2d56415d8",
}
MIN_FREE = 4 * 1024 ** 3
MIN_MEMORY = 1024 ** 3
MAX_OUTPUT = 1024 * 1024
TIMEOUT = 45

# Both object commands are literal. The baseline entry is never compiled for v3.
COMMON_C = (
    str(CLANG), "--no-default-config", "--target=x86_64-pc-windows-msvc", "-std=c17", "-O2",
    "-Wall", "-Wextra", "-Werror", "-Wpedantic", "-ffreestanding", "-fno-lto",
    "-fstack-protector-strong", "-funwind-tables", "-Xclang", "-cfguard", "-g", "-gcodeview",
)


class Incomplete(Exception):
    """A candidate was not completely admitted, built, and read back."""


class CommandRecord(TypedDict):
    stage: str
    argv: list[str]
    exit_code: int
    log_sha256: str
    log_bytes: int


class ArtifactRecord(TypedDict):
    sha256: str
    bytes: int


class InterpreterRecord(TypedDict):
    executable: str
    resolved_executable: str
    executable_sha256: str
    process_argv: list[str]
    script_argv: list[str]
    isolated: int
    optimize: int
    dont_write_bytecode: int


def require(condition: bool, message: str) -> None:
    if not condition:
        raise Incomplete(message)


def digest(path: Path, *, maximum: int, allow_empty: bool = False, copy_to: BinaryIO | None = None) -> str:
    """Hash one ordinary, bounded, nonlinked file, optionally copying the held bytes."""
    first = path.lstat()
    require(stat.S_ISREG(first.st_mode) and (allow_empty or first.st_size > 0)
            and first.st_size <= maximum, f"Invalid file type or size: {path.name}")
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC)
    with os.fdopen(fd, "rb") as stream:
        held = os.fstat(stream.fileno())
        require(stat.S_ISREG(held.st_mode) and (held.st_dev, held.st_ino, held.st_size)
                == (first.st_dev, first.st_ino, first.st_size), f"File identity changed: {path.name}")
        sha = hashlib.sha256()
        remaining = held.st_size
        while remaining:
            block = stream.read(min(remaining, 1024 * 1024))
            require(bool(block), f"File extent changed: {path.name}")
            sha.update(block)
            if copy_to is not None:
                copy_to.write(block)
            remaining -= len(block)
        require(not stream.read(1), f"File extent changed: {path.name}")
        after = os.fstat(stream.fileno())
    current = path.lstat()
    def identity(item: os.stat_result) -> tuple[int, int, int, int, int]:
        return (item.st_dev, item.st_ino, item.st_size, item.st_mtime_ns, item.st_ctime_ns)
    require(identity(first) == identity(held) == identity(after) == identity(current),
            f"File identity changed: {path.name}")
    return sha.hexdigest()


def admit_pins(paths: dict[Path, str], *, maximum: int, subject: str) -> None:
    """Refuse substituted source, tool, or selected library bytes before work."""
    for path, expected in paths.items():
        require(digest(path, maximum=maximum) == expected, f"{subject} changed: {path.name}")


def interpreter_identity() -> InterpreterRecord:
    """Record the actual isolated interpreter command and its current executable bytes."""
    executable = Path(sys.executable).resolve(strict=True)
    with Path("/proc/self/cmdline").open("rb") as stream:
        raw = stream.read(4097)
    require(0 < len(raw) <= 4096 and raw.endswith(b"\0"),
            "Inert interpreter argv is unavailable or oversized.")
    process_argv = [os.fsdecode(part) for part in raw[:-1].split(b"\0")]
    require(bool(process_argv) and all(process_argv), "Inert interpreter argv is incomplete.")
    return {"executable": sys.executable, "resolved_executable": str(executable),
            "executable_sha256": digest(executable, maximum=64 * 1024 * 1024),
            "process_argv": process_argv, "script_argv": list(sys.argv),
            "isolated": sys.flags.isolated, "optimize": sys.flags.optimize,
            "dont_write_bytecode": sys.flags.dont_write_bytecode}


def admitted_inputs() -> tuple[Path, dict[Path, str]]:
    """Check current C, LLVM, acquisition record, and only the explicitly linked libraries."""
    source = {SOURCE_DIR / name: value for name, value in SOURCE_PINS.items()}
    admit_pins(source, maximum=64 * 1024, subject="Inert source")
    admit_pins({PE_READER: PE_READER_PIN}, maximum=128 * 1024, subject="Inert PE reader")
    admit_pins(TOOL_PINS, maximum=256 * 1024 * 1024, subject="Inert tool")
    with XWIN_CONFIG.open("rb") as stream:
        config = json.load(stream)
    with XWIN_INVENTORY.open("rb") as stream:
        inventory = json.load(stream)
    root = Path(config["root"])
    require(root.is_absolute() and root.resolve(strict=True) == root
            and config["library_paths"] == [str(root / suffix) for suffix in
                                            ("crt/lib/x86_64", "sdk/lib/um/x86_64", "sdk/lib/ucrt/x86_64")]
            and config["microsoft_inputs"]["sdk_version"] == "10.0.28000"
            and config["microsoft_inputs"]["crt_version"] == "14.51"
            and inventory["acquisition_receipt_sha256"] == TOOL_PINS[XWIN_CONFIG]
            and type(inventory["files"]) is dict,
            "Selected xwin acquisition or library paths changed.")
    libraries = {root / name: expected for name, expected in LIBRARY_PINS.items()}
    require(all(inventory["files"].get(name) == expected for name, expected in LIBRARY_PINS.items()),
            "Selected Microsoft libraries differ from their acquisition inventory.")
    admit_pins(libraries, maximum=CRT_INPUT_LIMIT, subject="Microsoft library")
    symbols = {CRT_TYPE_SERVER_PDB: CRT_TYPE_SERVER_PDB_PIN}
    admit_pins(symbols, maximum=CRT_INPUT_LIMIT, subject="Inert CRT type-server PDB")
    return root, {**source, PE_READER: PE_READER_PIN, **TOOL_PINS, **libraries, **symbols,
                  SELF: digest(SELF, maximum=64 * 1024)}


def command_plan(root: Path) -> tuple[tuple[str, tuple[str, ...]], ...]:
    """Keep the actual compiler and linker argument vectors closed and ordered."""
    return (
        ("baseline", (*COMMON_C, "-march=x86-64", "-c", "source/inert.c", "-o", "inert.obj")),
        ("v3", (*COMMON_C, "-march=x86-64-v3", "-c", "source/inert_v3.c", "-o", "inert_v3.obj")),
        # LLD resolves the CRT type-server PDB beside the private archive copy.
        ("link", (str(RUST_LLVM / "rust-lld"), "-flavor", "link", "/nologo", "/machine:x64",
                  "/subsystem:console", "/entry:inert_entry", "/out:Inert.exe", "/pdb:Inert.pdb",
                  "/pdbaltpath:Inert.pdb", "/debug:full", "/map:Inert.map", "/guard:cf",
                  "/cetcompat", "/cetcompatstrict",
                  "/dynamicbase", "/nxcompat", "/highentropyva", "/fixed:no",
                  "/largeaddressaware", "/dependentloadflag:0x800",
                  "/opt:ref", "/opt:icf", "/incremental:no", "/wx", "/nodefaultlib",
                  "inert.obj", "inert_v3.obj", "crt/libcmt.lib",
                  str(root / "sdk/lib/um/x86_64/kernel32.Lib"))),
        ("pe-inspect", (str(RUST_LLVM / "llvm-readobj"), "--file-headers", "--coff-load-config",
                        "--coff-debug-directory", "--coff-imports", "Inert.exe")),
        ("baseline-isa", (str(RUST_LLVM / "llvm-objdump"), "--disassemble", "inert.obj")),
        ("v3-isa", (str(RUST_LLVM / "llvm-objdump"), "--disassemble", "inert_v3.obj")),
        ("image-isa", (str(RUST_LLVM / "llvm-objdump"), "--disassemble", "Inert.exe")),
    )


def require_exact_command(root: Path, stage: str, argv: tuple[str, ...]) -> None:
    expected = dict(command_plan(root))
    require(stage in expected and argv == expected[stage], f"Inert {stage} command differs from the fixed recipe.")


def headroom(path: Path) -> None:
    require(shutil.disk_usage(path).free >= MIN_FREE, "Inert build has less than 4 GiB free.")
    with Path("/proc/meminfo").open("rb") as stream:
        found = re.findall(rb"^MemAvailable:[ \t]+([0-9]{1,16}) kB$", stream.read(65537), re.M)
    require(len(found) == 1 and int(found[0]) * 1024 >= MIN_MEMORY, "Inert build memory floor is unavailable.")


def child_limits() -> None:
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    resource.setrlimit(resource.RLIMIT_CPU, (30, 30))
    resource.setrlimit(resource.RLIMIT_FSIZE, (2 * 1024 * 1024, 2 * 1024 * 1024))


def group_exists(pgid: int) -> bool:
    """Observe whether an owned command's new process group still has members."""
    try:
        os.killpg(pgid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    return True


def retire_group(child: subprocess.Popen[bytes]) -> None:
    """Kill the whole owned group and reap its direct child within a finite bound."""
    if group_exists(child.pid):
        try:
            os.killpg(child.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    try:
        child.wait(timeout=10)
    except subprocess.TimeoutExpired as error:
        raise Incomplete("Inert command's direct child was not reaped.") from error
    deadline = time.monotonic() + 2
    while group_exists(child.pid) and time.monotonic() < deadline:
        time.sleep(0.02)
    require(not group_exists(child.pid), "Inert command group remains after bounded retirement.")


def execute(root: Path, stage: str, argv: tuple[str, ...], work: Path) -> CommandRecord:
    """Run only one checked command, with a finite child lifetime and bounded log."""
    require_exact_command(root, stage, argv)
    headroom(work)
    log = work / (stage + ".log")
    environment = {"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TZ": "UTC"}
    with log.open("xb") as output:
        child = subprocess.Popen(argv, cwd=work, env=environment, stdin=subprocess.DEVNULL,
                                 stdout=output, stderr=subprocess.STDOUT,
                                 start_new_session=True, preexec_fn=child_limits)
        try:
            code = child.wait(timeout=TIMEOUT)
        except BaseException as first:
            try:
                retire_group(child)
            except BaseException as cleanup:
                first.add_note(f"Owned Inert command cleanup failed: {cleanup}")
            if isinstance(first, subprocess.TimeoutExpired):
                raise Incomplete(f"Inert {stage} exceeded {TIMEOUT} seconds.") from first
            raise
        if group_exists(child.pid):
            try:
                retire_group(child)
            except Incomplete as cleanup:
                raise Incomplete(f"Inert {stage} exited {code} with descendants; {cleanup}") from cleanup
            raise Incomplete(f"Inert {stage} exited {code} with descendants; owned group retired.")
    size = log.stat().st_size
    require(size <= MAX_OUTPUT, f"Inert {stage} exceeded the bounded output log.")
    if code != 0:
        reason = log.read_text(errors="replace")[-1024:]
        raise Incomplete(f"Inert {stage} failed with exit {code}: {reason}")
    return {"stage": stage, "argv": list(argv), "exit_code": code,
            "log_sha256": hashlib.sha256(log.read_bytes()).hexdigest(), "log_bytes": size}


def load_reader(work: Path) -> ModuleType:
    """Load only the sealed private copy of the pinned PE reader."""
    path = work / "reader/windows_pe.py"
    require(digest(path, maximum=128 * 1024) == PE_READER_PIN,
            "Copied Inert PE reader changed before import.")
    spec = importlib.util.spec_from_file_location("inert_windows_pe", path)
    require(spec is not None and spec.loader is not None, "Windows PE reader is unavailable.")
    reader = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(reader)
    return reader


def require_pdb_path(pe: dict[str, str | int]) -> None:
    """Keep the embedded CodeView reference independent of transient build paths."""
    require(pe.get("codeview_path") == "Inert.pdb", "Inert PE embeds a transient or foreign PDB path.")


def require_observed_pair(artifacts: dict[str, ArtifactRecord], observations: dict[str, object]) -> None:
    """Bind the final published PE/PDB bytes to the earlier static observations."""
    pair = observations.get("pair_sha256")
    require(type(pair) is dict and set(pair) == {"image", "pdb"}
            and pair["image"] == artifacts["Inert.exe"]["sha256"]
            and pair["pdb"] == artifacts["Inert.pdb"]["sha256"],
            "Final Inert PE/PDB bytes differ from static readback.")


def publish_new(parent_fd: int, temporary: str, name: str) -> None:
    """Atomically publish one new WSL output directory without replacing a late occupant."""
    try:
        rename = ctypes.CDLL(None, use_errno=True).renameat2
    except AttributeError as error:
        raise OSError(errno.ENOSYS, "Atomic Inert publication unavailable.") from error
    rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    rename.restype = ctypes.c_int
    if rename(parent_fd, os.fsencode(temporary), parent_fd, os.fsencode(name), 1) != 0:
        code = ctypes.get_errno()
        raise OSError(code, os.strerror(code))


def inspect_artifacts(work: Path) -> dict[str, object]:
    """Read the actual PE/PDB pair and separate-object ISA, without running the image."""
    reader = load_reader(work)
    image, symbols = work / "Inert.exe", work / "Inert.pdb"
    try:
        pe = reader.pe_readback(image, subsystem="console", imports=True,
                                load_profile="system32-only")
        pair, symbol, pdb = reader.read_export_pair(
            image, symbols, subsystem="console", load_profile="system32-only")
        preentry = reader.service_preentry_declarations(pair[0])
    except ValueError as error:
        raise Incomplete(str(error)) from error
    require_pdb_path(pe)
    require(pair[1] == pe["image_sha256"] and pe["dependent_load_flags"] == 0x800
            and preentry["direct_import_modules"] == ["kernel32.dll"]
            and preentry["tls_callback_table_rva"] == 0, "Inert PE entry/import/PDB declarations changed.")
    baseline = (work / "baseline-isa.log").read_text()
    v3 = (work / "v3-isa.log").read_text()
    image_isa = (work / "image-isa.log").read_text()
    link_map = (work / "Inert.map").read_text()
    require("<inert_entry>:" in baseline and "<inert_v3_payload>:" in v3
            and not re.search(r"\b(?:ymm|vpxor|vpcmpeqd|vpmovmskb)\b", baseline, re.I)
            and all(re.search(r"\b" + name + r"\b", v3, re.I)
                    for name in ("vpxor", "vpcmpeqd", "vpmovmskb", "vzeroupper")),
            "Inert baseline/v3 object ISA observation changed.")
    def mapped_address(symbol: str, source: str) -> int:
        matches = re.findall(r"^\s+[0-9a-f]{4}:[0-9a-f]{8}\s+" + symbol
                             + r"\s+([0-9A-Fa-f]{16})\s+" + source + r"$", link_map, re.M)
        require(len(matches) == 1, f"Inert map does not bind {symbol} to its selected object.")
        return int(matches[0], 16)

    entry_address = mapped_address("inert_entry", r"inert\.obj")
    v3_address = mapped_address("inert_v3_payload", r"inert_v3\.obj")
    require(entry_address == preentry["image_base"] + preentry["entry_rva"]
            and entry_address < v3_address
            and "<.text>:" in image_isa
            and re.search(r"^" + format(v3_address, "x") + r":.*\bvpxor\b", image_isa, re.I | re.M)
            and all(re.search(r"\b" + name + r"\b", image_isa, re.I)
                    for name in ("vpcmpeqd", "vpmovmskb")),
            "Inert linked-image ISA observation changed.")
    return {"pe": pe, "pdb": pdb, "preentry": preentry,
            "isa": {"baseline_object_has_entry": True, "baseline_has_no_avx2_marker": True,
                    "v3_object_has_expected_avx2_markers": True, "linked_image_has_v3_markers": True,
                    "entry_va": entry_address, "v3_va": v3_address},
            "pair_sha256": {"image": pair[1], "pdb": symbol[1]}}


def build(output: Path) -> None:
    """Publish a complete fresh static candidate only after source and tool bookends."""
    require(output.is_absolute() and re.fullmatch(r"[a-z][a-z0-9-]{0,63}", output.name) is not None,
            "Inert output must have a fresh simple absolute name.")
    parent = output.parent
    info = parent.lstat()
    require(stat.S_ISDIR(info.st_mode) and info.st_uid == os.geteuid() and info.st_mode & 0o077 == 0
            and parent.resolve(strict=True) == parent and not parent.is_relative_to(ROOT)
            and not parent.is_relative_to(Path("/mnt")) and not output.exists() and not output.is_symlink(),
            "Inert output parent must be private, outside source/Windows mounts, and fresh.")
    headroom(parent)
    root, admitted = admitted_inputs()
    interpreter = interpreter_identity()
    admitted[Path(interpreter["resolved_executable"])] = interpreter["executable_sha256"]
    temporary = Path(tempfile.mkdtemp(prefix=".inert-build-", dir=parent))
    try:
        source = temporary / "source"
        source.mkdir(mode=0o700)
        reader_dir = temporary / "reader"
        reader_dir.mkdir(mode=0o700)
        shutil.copyfile(PE_READER, reader_dir / "windows_pe.py")
        admit_pins({reader_dir / "windows_pe.py": PE_READER_PIN},
                   maximum=128 * 1024, subject="Copied Inert PE reader")
        for name in SOURCE_PINS:
            shutil.copyfile(SOURCE_DIR / name, source / name)
        admit_pins({source / name: value for name, value in SOURCE_PINS.items()},
                   maximum=64 * 1024, subject="Copied Inert source")
        crt = temporary / "crt"
        crt.mkdir(mode=0o700)
        copied_crt: dict[Path, str] = {}
        for original in (root / CRT_LIBRARY, CRT_TYPE_SERVER_PDB):
            destination = crt / original.name
            expected_pin = admitted[original]
            with destination.open("xb") as copy:
                require(digest(original, maximum=CRT_INPUT_LIMIT, copy_to=copy) == expected_pin,
                        f"Inert CRT input changed during copy: {original.name}")
            copied_crt[destination] = expected_pin
        commands: list[CommandRecord] = []
        for stage, argv in command_plan(root):
            if stage == "link":
                admit_pins(copied_crt, maximum=CRT_INPUT_LIMIT, subject="Copied Inert CRT input")
            commands.append(execute(root, stage, argv, temporary))
        observations = inspect_artifacts(temporary)
        admit_pins(admitted, maximum=256 * 1024 * 1024, subject="Inert source/tool bookend")
        admit_pins({source / name: value for name, value in SOURCE_PINS.items()},
                   maximum=64 * 1024, subject="Copied Inert source bookend")
        admit_pins({reader_dir / "windows_pe.py": PE_READER_PIN},
                   maximum=128 * 1024, subject="Copied Inert PE reader bookend")
        admit_pins(copied_crt, maximum=CRT_INPUT_LIMIT, subject="Copied Inert CRT input bookend")
        for path in copied_crt:
            path.unlink()
        crt.rmdir()
        expected = {"inert.obj", "inert_v3.obj", "Inert.exe", "Inert.pdb", "Inert.map",
                    *(stage + ".log" for stage, _ in command_plan(root))}
        require({item.name for item in temporary.iterdir()} == expected | {"source", "reader"}
                and {item.name for item in reader_dir.iterdir()} == {"windows_pe.py"},
                "Inert tool emitted an unexpected artifact.")
        artifacts: dict[str, ArtifactRecord] = {
            name: {"sha256": digest(temporary / name, maximum=16 * 1024 * 1024,
                                     allow_empty=name.endswith(".log")),
                   "bytes": (temporary / name).stat().st_size} for name in sorted(expected)
        }
        require_observed_pair(artifacts, observations)
        receipt = {"schema_version": 1, "scope": "WSL feasibility cross-build and static PE/PDB/ISA only",
                   "status": "feasibility-static-only", "native_execution": False,
                   "warning_limit": "Linker warnings are fatal with /WX; the pinned CRT type-server PDB is present.",
                   "interpreter": interpreter,
                   "source_sha256": SOURCE_PINS,
                   "input_sha256": {str(path): value for path, value in admitted.items()},
                   "pe_reader_sha256": PE_READER_PIN, "copied_pe_reader_sha256": PE_READER_PIN,
                   "commands": commands, "artifacts": artifacts, "observations": observations,
                   "limits": {"command_wall_seconds": TIMEOUT, "core_bytes": 0,
                              "log_bytes": MAX_OUTPUT, "disk_floor_bytes": MIN_FREE,
                              "memory_floor_bytes": MIN_MEMORY}}
        (temporary / "receipt.json").write_text(json.dumps(receipt, sort_keys=True, indent=2) + "\n")
        flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC
        parent_fd = os.open(parent, flags)
        try:
            held = os.fstat(parent_fd)
            current = parent.lstat()
            require((held.st_dev, held.st_ino) == (info.st_dev, info.st_ino)
                    == (current.st_dev, current.st_ino)
                    and stat.S_ISDIR(held.st_mode) and held.st_uid == os.geteuid()
                    and held.st_mode & 0o077 == 0,
                    "Inert output parent identity changed before publication.")
            publish_new(parent_fd, temporary.name, output.name)
        finally:
            os.close(parent_fd)
    except BaseException:
        shutil.rmtree(temporary)
        raise


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    arguments = parser.parse_args()
    try:
        build(arguments.output)
    except (Incomplete, OSError, ValueError, KeyError, TypeError, json.JSONDecodeError) as error:
        print(f"INCOMPLETE: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
