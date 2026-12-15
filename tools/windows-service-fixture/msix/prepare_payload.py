# SPDX-License-Identifier: GPL-2.0-only
"""Stage the disabled-service fixture and its optional pinned packer inputs."""

import argparse
from collections.abc import Iterator
from contextlib import contextmanager
import ctypes
import errno
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import struct
import sys
import zlib

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
RECEIPTS = ROOT / "artifacts/windows-services/recovery-20261107-v1"
BINS = ("nevrotick-lab-s02-engine", "nevrotick-lab-s02-broker")
INPUT_DIRECTORY_CLOSE_FAILURE: str = "Payload input directory close failed."
EVENT_RESOURCE_FILE: str = "nevrotick-test-events.dll"
EVENT_RESOURCE_MAX: int = 64 * 1024  # Both files in the selected MD-P4 build output.
INERT_SOURCES: tuple[str, ...] = (
    "inert.c", "inert_v3.c", "inert_admission.h", "baseline_native_cpuid.h",
)
INERT_ARTIFACTS: frozenset[str] = frozenset({
    "inert.obj", "inert_v3.obj", "Inert.exe", "Inert.pdb", "Inert.map",
    "baseline.log", "v3.log", "link.log", "pe-inspect.log",
    "baseline-isa.log", "v3-isa.log", "image-isa.log",
})
INERT_COMMANDS: tuple[str, ...] = (
    "baseline", "v3", "link", "pe-inspect", "baseline-isa", "v3-isa", "image-isa",
)
INERT_RECEIPT_SCOPE: str = "WSL feasibility cross-build and static PE/PDB/ISA only"
INERT_WARNING_LIMIT: str = (
    "Linker warnings are fatal with /WX; the pinned CRT type-server PDB is present."
)
# Independent consumer expectations for build_inert.py's selected tool and library roles.
INERT_CLANG: str = "/usr/lib/llvm-18/bin/clang"
INERT_RUST_LLVM: str = "/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin/"
INERT_XWIN_CONFIG: str = "/.local/share/nevrotick/xwin.json"
INERT_XWIN_SPLAT: str = "/mnt/c/Users/perso/AppData/Local/NevroTick/xwin-cache/splat"
INERT_CRT: str = "/crt/lib/x86_64/libcmt.lib"
INERT_KERNEL: str = "/sdk/lib/um/x86_64/kernel32.Lib"
INERT_LIMITS: dict[str, int] = {
    "command_wall_seconds": 45, "core_bytes": 0, "log_bytes": 1024 * 1024,
    "disk_floor_bytes": 4 * 1024**3, "memory_floor_bytes": 1024**3,
}
# The six files from the previously admitted offline MakeAppx fixture run.
SDK_SHA256 = {
    "Microsoft.Windows.Build.Appx.AppxPackaging.dll.manifest":
        "b50d228857d9cd6509854feacdc153a78804be4312bf699298dbf6a5bd846ddd",
    "Microsoft.Windows.Build.Appx.OpcServices.dll.manifest":
        "7babce6a576b434c71b93797ac6968963a9c23feea56d8d45faeeaa8175907ec",
    "appxpackaging.dll": "3437f43e925cdf3af77ffba2e85a97d0413644b35428335f0f8b1f52fcd1ba12",
    "en-US/AppxPackaging.dll.mui": "faf1505fb4a8ca5518808841801c6ff9f9e97de65feb0a77aa2b41c3e34501a0",
    "makeappx.exe": "98ddf5a4fdb38a1d32c2ca7b350a2012ed430d277baa1bf03ac91ef82365f1d3",
    "opcservices.dll": "11e20c4673d403c6aa2ee2f7ea85194c2e430e5d4245fcbaba207a6a80e48f24",
}
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT))
from metadata.pipeline.__main__ import _Parser, _write_line
from metadata.event_resource_events import verify_event_resources
from metadata.event_resource_pe import read_resource_dll
from metadata.pipeline.contract import EventProvider, Metadata, MetadataError
from metadata.pipeline.delivery import _equal, _json
from metadata.pipeline.generate import (
    PublicationUncertainError, _new_staging_directory, _open_directory,
    _outside_source, _parent_unchanged, _read_checked_generation, _read_regular,
    _remove_staging, _write_payload,
)
from windows_pe import (pe_image_declarations, read_export_pair,
                        service_link_preentry_declarations, service_preentry_declarations)


def require(condition, message):
    """Refuse a mismatched fixture input before producing payload files."""
    if not condition:
        raise ValueError(message)


def digest(data):
    """Return a lowercase SHA-256 of the actual bytes."""
    return hashlib.sha256(data).hexdigest()


def file_version(info: os.stat_result) -> tuple[int, int, int, int, int, int]:
    """Bind object identity, mode and content timestamps without access time."""
    return (info.st_dev, info.st_ino, info.st_mode, info.st_size, info.st_mtime_ns, info.st_ctime_ns)


def read_bound(path, ceiling, expected):
    """Read a small regular non-linked file and match its previously admitted hash."""
    require(path.is_file() and path.resolve(strict=True) == path, "Expected a regular owned input.")
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC
    with os.fdopen(os.open(path, flags), "rb") as stream:
        before = os.fstat(stream.fileno())
        require(stat.S_ISREG(before.st_mode) and 0 < before.st_size <= ceiling,
                "Expected a bounded regular input.")
        data = stream.read(ceiling + 1)
        require(file_version(before) == file_version(os.fstat(stream.fileno()))
                == file_version(path.lstat()),
                "Fixture input changed during read.")
    require(0 < len(data) <= ceiling and digest(data) == expected, "Fixture input hash or size differs.")
    return data


@contextmanager
def held_directory(path: Path) -> Iterator[tuple[int, Path]]:
    """Confirm the owned input path and release once, preserving an earlier refusal."""
    descriptor: int = _open_directory(path, private=True)
    primary: BaseException | None = None
    try:
        yield descriptor, Path(f"/proc/self/fd/{descriptor}")
        _parent_unchanged(path, descriptor)
    except BaseException as error:
        primary = error
        raise
    finally:
        try:
            os.close(descriptor)
        except OSError as error:
            # The descriptor may already have been released.
            if primary is None:
                raise ValueError(INPUT_DIRECTORY_CLOSE_FAILURE) from error
            if INPUT_DIRECTORY_CLOSE_FAILURE not in getattr(primary, "__notes__", ()):
                primary.add_note(INPUT_DIRECTORY_CLOSE_FAILURE)


def _checked_role_sidecar(directory: int, name: str, pin: object, maximum: int) -> bytes:
    """Bind the held sidecar bytes to the independently selected link receipt."""
    require(type(pin) is str and re.fullmatch(r"[0-9a-f]{64}", pin) is not None,
            f"The guarded link receipt lacks the {name} digest.")
    data: bytes = _read_regular(directory, name, maximum)
    require(bool(data) and digest(data) == pin, f"Guarded link sidecar differs: {name}.")
    return data


def _check_guarded_role_sources(rows: dict[str, object]) -> None:
    """Require both guarded fixture roles and their selected link owner before staging.

    Use the current lab roster and Cargo targets for attribution only. The
    caller separately checks the selected build's shared source pins.
    """
    import verify

    try:
        bindings = verify.STRICT.windows_lab_service_role_bindings(ROOT)
    except verify.STRICT.ENV.Incomplete as error:
        raise ValueError("Guarded link source role policy unavailable.") from error
    require({binding.artifact for binding in bindings.values()} == {stem + ".exe" for stem in BINS},
            "Guarded link source role inventory differs.")
    fields = {"image", "image_sha256", "pdb", "pdb_sha256", "raw_pe", "pdb_identity",
              "source_role", "selected_preentry_owner"}
    for binding in bindings.values():
        stem: str = binding.artifact.removesuffix(".exe")
        row: object = rows[stem]
        expected: dict[str, object] = dict(binding._asdict())
        expected["required_features"] = list(binding.required_features)
        require(type(row) is dict and row.keys() == fields and _equal(row["source_role"], expected)
                and row["selected_preentry_owner"] == binding.preentry_owner,
                f"Guarded link role or selected entry owner differs for {stem}.")


def _check_role_preentry(directory: int, stem: str, row: dict[str, object], payload: bytes) -> None:
    """Reconcile the held role map and PE with the pinned producer's startup facts."""
    raw_pe: object = row.get("raw_pe")
    guard: object = raw_pe.get("baseline_entry") if type(raw_pe) is dict else None
    require(type(guard) is dict, f"The guarded link receipt lacks {stem} baseline entry facts.")
    map_stem: str = stem.replace("-", "_")
    map_data: bytes = _checked_role_sidecar(directory, map_stem + ".map", guard.get("map_sha256"), 2 * 1024**2)
    require(map_data.partition(b"\n")[0].strip() == map_stem.encode("ascii"),
            f"Guarded link map names a different role: {stem}.")
    try:
        observed: dict[str, object] = service_link_preentry_declarations(payload, map_data.decode("utf-8"))
    except ValueError as error:
        raise ValueError(f"Guarded link PE/map readback refused for {stem}: {error}") from error
    # The map digest above already binds the held bytes. Reconstruct the
    # entire nested declaration from those bytes and the same PE snapshot.
    declarations = pe_image_declarations(payload, Path(stem + ".exe"), subsystem="console")
    require(_equal(raw_pe, {**declarations, "baseline_entry": {**observed, "map_sha256": guard["map_sha256"]}}),
            f"Guarded link facts differ from the held {stem} PE.")


def _read_roles(rows: dict[str, object], directory: int, anchor: Path, logical: Path, *,
                require_baseline_entry: bool) -> dict[str, bytes]:
    """Check the producer's fixed logical paths and read the matching held pairs."""
    if require_baseline_entry:
        _check_guarded_role_sources(rows)
    images: dict[str, bytes] = {}
    for stem in BINS:
        row: object = rows[stem]
        image: Path = anchor / (stem + ".exe")
        symbols: Path = anchor / (stem.replace("-", "_") + ".pdb")
        require(type(row) is dict and row.get("image") == (logical / image.name).as_posix()
                and row.get("pdb") == (logical / symbols.name).as_posix(),
                "The receipt maps a role to a different image or symbol file.")
        payload: bytes
        image_hash: str
        symbol_hash: str
        (payload, image_hash), (_, symbol_hash), symbol_facts = read_export_pair(
            image, symbols, subsystem="console",
        )
        require(image_hash == row["image_sha256"] and symbol_hash == row["pdb_sha256"],
                "A service image or matching symbol file differs from the link receipt.")
        if require_baseline_entry:
            require(_equal(row["pdb_identity"], symbol_facts),
                    f"Guarded link identity differs from the held {stem} PDB.")
            _check_role_preentry(directory, stem, row, payload)
        images[image.name] = payload
    require(len({digest(payload) for payload in images.values()}) == len(BINS),
            "Each service requires a distinct image.")
    return images


def _require_shared_sources(source: object, selected: dict[str, str]) -> None:
    """Require the complete product projection before admitting a UI and service pair.

    Both Windows profiles stage the same schema-3 workspace before selecting features.
    Use the admitted checkout for the path roster only. The receipts own the historical
    digests, and the service may have additional private inputs. Standalone service
    inspection has no UI projection to reconcile.
    """
    import verify

    policy: dict[str, object]
    product: dict[str, str]
    try:
        policy, product = verify.admit_product(ROOT)
    except (verify.ENV.Incomplete, OSError, ValueError) as error:
        raise ValueError("Shared product source inventory unavailable.") from error
    require(policy["schema_version"] == 3 and type(source) is dict and type(selected) is dict
            and selected.keys() == product.keys()
            and all(type(pin) is str and re.fullmatch(r"[0-9a-f]{64}", pin) and source.get(name) == pin
                    for name, pin in selected.items()),
            "Service role source pins differ from the selected UI build.")


def role_images(
    receipt: Path, receipt_hash: str, *, require_baseline_entry: bool = False,
    matching_sources: dict[str, str] | None = None,
) -> dict[str, bytes]:
    """Recheck the fixed link export in place or after a byte-exact relocation."""
    require(receipt.name.startswith("cross-") and receipt.suffix == ".json",
            "Use a configured cross-link receipt.")
    linked: Path = receipt.parent / (receipt.stem + "-artifacts")
    logical: Path = RECEIPTS.relative_to(ROOT) / linked.name
    with held_directory(receipt.parent) as (parent, _):
        raw: bytes = _read_regular(parent, receipt.name, 4 * 1024**2)
        require(digest(raw) == receipt_hash, "Cross-link receipt hash differs.")
        data: object = _json(raw)
        require(type(data) is dict and data.get("status") == "passed" and data.get("lane") == "link"
                and data.get("bookends_passed") is True and data.get("index_bytes_unchanged") is True,
                "Expected a passed, complete two-role link receipt.")
        if matching_sources is not None:
            _require_shared_sources(data.get("source_sha256"), matching_sources)
        rows: object = data["artifacts"]
        require(type(rows) is dict and rows.keys() == set(BINS), "The exact two service roles are required.")
        baseline: object = data.get("baseline_entry")
        with held_directory(linked) as (descriptor, anchor):
            # Compare with the child in the original receipt directory before readback.
            current: os.stat_result = os.stat(linked.name, dir_fd=parent, follow_symlinks=False)
            require(os.path.samestat(current, os.fstat(descriptor)), "The link export directory changed.")
            if require_baseline_entry:
                require(type(baseline) is dict, "Expected a guarded two-role link receipt.")
                _checked_role_sidecar(descriptor, "service-entry.obj", baseline.get("object_sha256"), 64 * 1024)
            return _read_roles(rows, descriptor, anchor, logical, require_baseline_entry=require_baseline_entry)


def _inert_current_sources() -> tuple[dict[str, str], str, str]:
    """Read the current C, recipe and PE reader bytes through held directories."""
    with held_directory(HERE) as (directory, _):
        sources = {name: digest(_read_regular(directory, name, 64 * 1024))
                   for name in INERT_SOURCES}
        recipe = digest(_read_regular(directory, "build_inert.py", 64 * 1024))
    with held_directory(ROOT / "scripts") as (directory, _):
        reader = digest(_read_regular(directory, "windows_pe.py", 128 * 1024))
    return sources, recipe, reader


def _inert_absolute_path(value: object) -> bool:
    """Admit a recorded absolute POSIX path as inert text, without resolving it."""
    return (type(value) is str and value.startswith("/") and value.isprintable()
            and all(part not in {"", ".", ".."} for part in value[1:].split("/")))


def _inert_build_commands(inputs: dict[str, str], expected_sources: dict[str, str],
                          interpreter_path: str, interpreter_pin: str) -> tuple[list[str], ...]:
    """Reconcile the declared build roles and derive the seven fixed argv vectors."""
    home_roots: list[str] = [name.removesuffix(INERT_XWIN_CONFIG) for name in inputs
                             if name.endswith(INERT_XWIN_CONFIG)]
    require(len(home_roots) == 1 and _inert_absolute_path(home_roots[0]),
            "Inert build tool or library roles differ.")
    home: str = home_roots[0]
    xwin_config: str = home + INERT_XWIN_CONFIG
    crt_symbols: str = str(Path(xwin_config).with_name("inert-crt-symbols") / "libcmt.amd64.pdb")
    llvm: str = home + INERT_RUST_LLVM
    linker: str = llvm + "rust-lld"
    readobj: str = llvm + "llvm-readobj"
    objdump: str = llvm + "llvm-objdump"
    # The pinned acquisition config selects this splat. No live SDK files are read.
    crt: str = INERT_XWIN_SPLAT + INERT_CRT
    kernel: str = INERT_XWIN_SPLAT + INERT_KERNEL
    selected: dict[str, str] = {
        INERT_CLANG: "8ef402d453d1ba4902e4ee0f0f847f6cfa01400c95aa43c24e97818b9c0e3f45",
        "/usr/lib/llvm-18/lib/libclang-cpp.so.18.1": "b9592746f7f8ff1156680fb1fad5faf5486df7a67aca8327cc959463416c6718",
        "/usr/lib/llvm-18/lib/libLLVM.so.1": "5c3a63957e28c15cdf1503892074f032d29b72e36a9824a77dfa87e48a0dafb0",
        linker: "9fe419ad20d121580a5289b36b4c32a1d4ce13cf6c5d113d71d890a1a43cdeba",
        readobj: "867e1f5d2a6d277d4ba5d01ba8205f301d1734ff6e7bb64663e2c8aaa2b35d63",
        objdump: "cdaa6148ae4317023a3658dba98f153b8433ca343690d35b17100dde2b985353",
        home + "/.cargo/bin/xwin": "0cb5d482ccf9364d0e8f3349c96ec9d781a15cfd8b0c100f364c796599190415",
        xwin_config: "d8a7b7a2d16dee0302b99e18e1f86534cd53cc70c773311e139eb7f3e1a4d047",
        crt_symbols: "b9a941afdf078e9caeb04fdfc7fafbea16404e9fd2aee349d71515d5a9af9885",
        "/mnt/c/Users/perso/AppData/Local/NevroTick/ui-m0/xwin-installed-inventory.json":
            "48114afe26f3995c60e75d93204b95ee09b5245d54c129271df3b2e4ca4c7cf9",
        crt: "d4cc4c224455825dec1669f9ad6a9872a4f5b37ed1daae1fd0b9044d7650d908",
        kernel: "8ba8dab9adec752047d4f136852e8136d01836bff39bbb56a20ac5f2d56415d8",
    }
    expected: dict[str, str] = {**expected_sources, **selected, interpreter_path: interpreter_pin}
    require(len(expected) == 19 and inputs == expected, "Inert build tool or library roles differ.")

    compiler: list[str] = [INERT_CLANG, "--no-default-config", "--target=x86_64-pc-windows-msvc",
                           "-std=c17", "-O2", "-Wall", "-Wextra", "-Werror", "-Wpedantic",
                           "-ffreestanding", "-fno-lto", "-fstack-protector-strong", "-funwind-tables",
                           "-Xclang", "-cfguard", "-g", "-gcodeview"]
    return (
        [*compiler, "-march=x86-64", "-c", "source/inert.c", "-o", "inert.obj"],
        [*compiler, "-march=x86-64-v3", "-c", "source/inert_v3.c", "-o", "inert_v3.obj"],
        [linker, "-flavor", "link", "/nologo", "/machine:x64", "/subsystem:console", "/entry:inert_entry",
         "/out:Inert.exe", "/pdb:Inert.pdb", "/pdbaltpath:Inert.pdb", "/debug:full", "/map:Inert.map",
         "/guard:cf", "/cetcompat", "/cetcompatstrict", "/dynamicbase", "/nxcompat", "/highentropyva",
         "/fixed:no", "/largeaddressaware", "/dependentloadflag:0x800", "/opt:ref", "/opt:icf",
         "/incremental:no", "/wx", "/nodefaultlib", "inert.obj", "inert_v3.obj", "crt/libcmt.lib", kernel],
        [readobj, "--file-headers", "--coff-load-config", "--coff-debug-directory", "--coff-imports", "Inert.exe"],
        [objdump, "--disassemble", "inert.obj"],
        [objdump, "--disassemble", "inert_v3.obj"],
        [objdump, "--disassemble", "Inert.exe"],
    )


def inert_image(image_path: Path, receipt_hash: str, image_hash: str) -> bytes:
    """Bind one private static Inert build receipt and matching PE/PDB to staging.

    This checks source and artifact identity. The externally selected receipt
    digest is a custody pin, not proof of compiler execution or release trust.
    """
    require(image_path.name == "Inert.exe" and re.fullmatch(r"[0-9a-f]{64}", receipt_hash) is not None
            and re.fullmatch(r"[0-9a-f]{64}", image_hash) is not None,
            "Inert build path or independently supplied digest differs.")
    current_sources, recipe_hash, reader_hash = _inert_current_sources()
    with held_directory(image_path.parent) as (directory, anchor):
        before = file_version(os.fstat(directory))
        raw_receipt = _read_regular(directory, "receipt.json", 64 * 1024)
        require(digest(raw_receipt) == receipt_hash, "Inert build receipt SHA-256 differs.")
        image = _read_regular(directory, "Inert.exe", 64 * 1024)
        symbols = _read_regular(directory, "Inert.pdb", 16 * 1024 * 1024)
        pair, pdb_pair, pdb = read_export_pair(
            anchor / "Inert.exe", anchor / "Inert.pdb",
            subsystem="console", load_profile="system32-only",
        )
        require(pair[0] == image and pdb_pair[0] == symbols,
                "Inert PE/PDB changed between held and structural readback.")
        require(_read_regular(directory, "receipt.json", 64 * 1024) == raw_receipt
                and file_version(os.fstat(directory)) == before,
                "Inert build directory or receipt changed during admission.")
    require(_inert_current_sources() == (current_sources, recipe_hash, reader_hash),
            "Inert source, recipe or PE reader changed during admission.")

    receipt = _json(raw_receipt)
    require(type(receipt) is dict and receipt.keys() == {
        "schema_version", "scope", "status", "native_execution", "warning_limit", "interpreter",
        "source_sha256", "input_sha256", "pe_reader_sha256", "copied_pe_reader_sha256",
        "commands", "artifacts", "observations", "limits",
    } and type(receipt["schema_version"]) is int and receipt["schema_version"] == 1
            and receipt["scope"] == INERT_RECEIPT_SCOPE
            and receipt["status"] == "feasibility-static-only"
            and receipt["native_execution"] is False
            and receipt["warning_limit"] == INERT_WARNING_LIMIT,
            "Inert build receipt is not the selected static-feasibility profile.")
    source_pins = receipt["source_sha256"]
    inputs = receipt["input_sha256"]
    require(type(source_pins) is dict and source_pins == current_sources
            and type(inputs) is dict and len(inputs) == 19
            and all(_inert_absolute_path(name)
                    and type(pin) is str and re.fullmatch(r"[0-9a-f]{64}", pin) is not None
                    for name, pin in inputs.items()),
            "Inert source or build-input inventory differs from current source.")
    recipe_suffix: str = "/tools/windows-service-fixture/msix/build_inert.py"
    recipe_paths: list[str] = [name for name in inputs if name.endswith(recipe_suffix)]
    require(len(recipe_paths) == 1, "Inert build recipe input is missing or ambiguous.")
    source_root: str = recipe_paths[0].removesuffix(recipe_suffix)
    expected_sources: dict[str, str] = {
        recipe_paths[0]: recipe_hash,
        source_root + "/scripts/windows_pe.py": reader_hash,
        **{source_root + "/tools/windows-service-fixture/msix/" + name: pin
           for name, pin in current_sources.items()},
    }
    require(_inert_absolute_path(source_root)
            and all(inputs.get(name) == pin for name, pin in expected_sources.items())
            and receipt["pe_reader_sha256"] == reader_hash
            and receipt["copied_pe_reader_sha256"] == reader_hash,
            "Inert C, recipe or PE-reader source pin differs.")
    interpreter = receipt["interpreter"]
    require(type(interpreter) is dict and interpreter.keys() == {
        "executable", "resolved_executable", "executable_sha256", "process_argv", "script_argv",
        "isolated", "optimize", "dont_write_bytecode",
    } and _inert_absolute_path(interpreter["executable"])
            and _inert_absolute_path(interpreter["resolved_executable"])
            and inputs.get(interpreter["resolved_executable"]) == interpreter["executable_sha256"]
            and type(interpreter["executable_sha256"]) is str
            and type(interpreter["isolated"]) is int and interpreter["isolated"] == 1
            and type(interpreter["optimize"]) is int and interpreter["optimize"] == 0
            and type(interpreter["dont_write_bytecode"]) is int
            and interpreter["dont_write_bytecode"] == 1,
            "Inert recorded interpreter profile differs.")
    script_argv: object = interpreter["script_argv"]
    process_argv: object = interpreter["process_argv"]
    executable: str = interpreter["executable"]
    argv_error: str = "Inert recorded interpreter argv differs."
    require(type(script_argv) is list and len(script_argv) in {2, 3}
            and all(type(arg) is str for arg in script_argv)
            and type(process_argv) is list and all(type(arg) is str for arg in process_argv), argv_error)
    script_length: int = len(script_argv)
    require(script_argv[0].removeprefix("./") in (recipe_paths[0], recipe_suffix[1:], "build_inert.py")
            and ((script_length == 3 and script_argv[1] == "--output" and _inert_absolute_path(script_argv[2]))
                 or (script_length == 2 and script_argv[1].startswith("--output=")
                     and _inert_absolute_path(script_argv[1].removeprefix("--output="))))
            and len(process_argv) in {script_length + 2, script_length + 3}
            and process_argv[0] in (executable, Path(executable).name)
            and process_argv[1:-script_length] in (["-I", "-B"], ["-B", "-I"], ["-IB"], ["-BI"])
            and process_argv[-script_length:] == script_argv, argv_error)
    expected_commands: tuple[list[str], ...] = _inert_build_commands(
        inputs, expected_sources, interpreter["resolved_executable"], interpreter["executable_sha256"],
    )
    commands = receipt["commands"]
    artifacts = receipt["artifacts"]
    require(type(commands) is list and len(commands) == len(INERT_COMMANDS)
            and type(artifacts) is dict and artifacts.keys() == INERT_ARTIFACTS,
            "Inert build command or artifact roster differs.")
    require(_equal(receipt["limits"], INERT_LIMITS), "Inert build limits differ.")
    require(all(type(row) is dict and row.keys() == {"sha256", "bytes"}
                and type(row["sha256"]) is str and re.fullmatch(r"[0-9a-f]{64}", row["sha256"])
                and type(row["bytes"]) is int and 0 <= row["bytes"] <= 16 * 1024 * 1024
                for row in artifacts.values()),
            "Inert build artifact facts are malformed.")
    for stage, expected_argv, command in zip(INERT_COMMANDS, expected_commands, commands, strict=True):
        require(type(command) is dict and command.keys() == {
            "stage", "argv", "exit_code", "log_sha256", "log_bytes",
        } and command["stage"] == stage and type(command["exit_code"]) is int
                and command["exit_code"] == 0 and type(command["argv"]) is list
                and command["argv"] == expected_argv
                and command["log_sha256"] == artifacts[stage + ".log"].get("sha256")
                and type(command["log_bytes"]) is int
                and 0 <= command["log_bytes"] <= 1024 * 1024
                and command["log_bytes"] == artifacts[stage + ".log"].get("bytes"),
                "Inert build command or log attribution differs.")
    require(artifacts["Inert.exe"] == {"sha256": pair[1], "bytes": len(image)}
            and artifacts["Inert.pdb"] == {"sha256": pdb_pair[1], "bytes": len(symbols)}
            and image_hash == pair[1], "Inert PE/PDB differs from the selected build receipt.")
    observations = receipt["observations"]
    pe = pe_image_declarations(image, image_path, subsystem="console", imports=True,
                               load_profile="system32-only")
    preentry = service_preentry_declarations(image)
    isa = observations.get("isa") if type(observations) is dict else None
    require(type(observations) is dict and observations.keys() == {
        "pe", "pdb", "preentry", "isa", "pair_sha256",
    } and _equal(observations["pe"], pe) and _equal(observations["pdb"], pdb)
            and _equal(observations["preentry"], preentry)
            and observations["pair_sha256"] == {"image": pair[1], "pdb": pdb_pair[1]}
            and type(isa) is dict and isa.keys() == {
                "baseline_object_has_entry", "baseline_has_no_avx2_marker",
                "v3_object_has_expected_avx2_markers", "linked_image_has_v3_markers",
                "entry_va", "v3_va",
            } and all(isa[key] is True for key in (
                "baseline_object_has_entry", "baseline_has_no_avx2_marker",
                "v3_object_has_expected_avx2_markers", "linked_image_has_v3_markers",
            )) and type(isa["entry_va"]) is int and type(isa["v3_va"]) is int
            and isa["entry_va"] == preentry["image_base"] + preentry["entry_rva"]
            and isa["entry_va"] < isa["v3_va"]
            and preentry["direct_import_modules"] == ["kernel32.dll"]
            and preentry["tls_callback_table_rva"] == 0,
            "Inert PE/PDB static readback differs from the selected receipt.")
    return image


def event_resource_image(
    build: Path, receipt_hash: str, generation: Path, root: Path, source: Path | None,
) -> bytes:
    """Read and independently verify the fixed lab DLL before any staging writes.

    The externally supplied receipt digest pins input bytes for this fixture.
    Artifact authenticity and installed provider policy have separate owners.
    """
    model: Metadata
    generated: dict[str, bytes]
    model, generated = _read_checked_generation(root, generation, source, stage="source")
    provider: EventProvider | None = model.event_provider
    if provider is None or provider.package_resource_file != EVENT_RESOURCE_FILE:
        raise ValueError("The checked generation must select the fixed lab event resource.")

    directory: int = _open_directory(build)
    try:
        before: tuple[int, int, int, int, int, int] = file_version(os.fstat(directory))
        missing: set[str] = {"receipt.json", EVENT_RESOURCE_FILE}
        entries: Iterator[os.DirEntry[str]]
        with os.scandir(directory) as entries:
            entry: os.DirEntry[str]
            for entry in entries:
                require(entry.name in missing, "Unexpected event resource build inventory.")
                missing.remove(entry.name)
        require(not missing, "Incomplete event resource build inventory.")
        raw_receipt: bytes = _read_regular(directory, "receipt.json", EVENT_RESOURCE_MAX)
        require(digest(raw_receipt) == receipt_hash, "Event resource receipt SHA-256 differs.")
        image: bytes = _read_regular(directory, EVENT_RESOURCE_FILE, EVENT_RESOURCE_MAX)
        require(file_version(os.fstat(directory)) == before, "Event resource build directory changed.")
        _parent_unchanged(build, directory)
    finally:
        os.close(directory)

    try:
        receipt: object = _json(raw_receipt)
    except RecursionError as error:
        raise ValueError("Event resource receipt nesting exceeds parser limits.") from error
    if type(receipt) is not dict:
        raise ValueError("Unexpected event resource receipt profile.")
    require(type(receipt.get("schema_version")) is int and receipt["schema_version"] == 1
            and receipt.get("status") == "linked-and-read-back"
            and receipt.get("target") == "x86_64-pc-windows-msvc"
            and receipt.get("file") == EVENT_RESOURCE_FILE, "Unexpected event resource receipt profile.")
    require(receipt.get("manifest_sha256") == digest(generated["authoring/service-events.man"])
            and receipt.get("generation_receipt_sha256") == digest(generated["receipt.json"]),
            "Event resource receipt does not match the checked generation.")
    require(type(receipt.get("bytes")) is int and 0 < len(image) == receipt["bytes"]
            and receipt.get("sha256") == digest(image), "Event resource DLL size or digest differs.")
    observed: dict[str, object] = verify_event_resources(provider, read_resource_dll(image))
    require(_equal(receipt.get("readback"), observed), "Event resource receipt readback differs from the DLL.")
    return image


def png_logo(size):
    """Generate a deterministic square, solid-color PNG for the hidden lab app."""
    def chunk(kind, data):
        """Encode a PNG chunk with its own length and CRC."""
        return struct.pack(">I", len(data)) + kind + data + struct.pack(
            ">I", zlib.crc32(kind + data),
        )

    header = struct.pack(">IIBBBBB", size, size, 8, 2, 0, 0, 0)
    rows = (b"\0" + bytes((25, 58, 94)) * size) * size
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(rows, level=9)) + chunk(b"IEND", b""))


def write_group(staging: int, name: str, files: dict[str, bytes]) -> None:
    """Write a complete fixed group below the owned staging directory."""
    os.mkdir(name, mode=0o700, dir_fd=staging)
    flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC
    group = os.open(name, flags, dir_fd=staging)
    try:
        for relative, data in files.items():
            _write_payload(group, relative, data)
        # Nested leaves flush their own directory. Commit those directory
        # entries in this group before it becomes part of the final tree.
        os.fsync(group)
    finally:
        os.close(group)


def publish_new(parent: int, temporary: str, name: str) -> None:
    """Publish on Linux without replacing even a concurrently created empty slot."""
    try:
        rename = ctypes.CDLL(None, use_errno=True).renameat2
    except AttributeError as error:
        raise OSError(errno.ENOSYS, "Atomic no-replace publication unavailable") from error
    rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    rename.restype = ctypes.c_int
    rename_noreplace = 1
    if rename(parent, os.fsencode(temporary), parent, os.fsencode(name), rename_noreplace) != 0:
        code = ctypes.get_errno()
        raise OSError(code, os.strerror(code))


def stage_payload(
    output: Path, payload: dict[str, bytes], sdk_source: Path | None,
) -> dict[str, str | dict[str, str]]:
    """Commit a complete payload or pack-input tree in an owned external parent.

    A precommit error leaves the final slot intact. After rename, failed
    durability or final path confirmation preserves the tree for reconciliation.
    """
    output = _outside_source(ROOT, output)
    parent: int = _open_directory(output.parent, private=True)
    temporary: str | None = None
    staging: int | None = None
    failure: BaseException | None = None
    try:
        try:
            os.stat(output.name, dir_fd=parent, follow_symlinks=False)
        except FileNotFoundError:
            pass
        else:
            raise FileExistsError(errno.EEXIST, os.strerror(errno.EEXIST))

        payload_hashes = {name: digest(data) for name, data in payload.items()}
        temporary, staging = _new_staging_directory(parent)
        if sdk_source is None:
            for name, data in payload.items():
                _write_payload(staging, name, data)
            report = payload_hashes
        else:
            sdk = {name: read_bound(sdk_source / name, 3 * 1024**2, expected)
                   for name, expected in SDK_SHA256.items()}
            write_group(staging, "payload", payload)
            write_group(staging, "sdk", sdk)
            inventory = {"sdk": SDK_SHA256, "payload": payload_hashes}
            inventory_bytes = (json.dumps(inventory, sort_keys=True) + "\n").encode("utf-8")
            _write_payload(staging, "input-set.json", inventory_bytes)
            report = {**inventory, "input_set_sha256": digest(inventory_bytes)}

        os.fsync(staging)
        _parent_unchanged(output.parent, parent)
        publish_new(parent, temporary, output.name)
        temporary = None
        try:
            os.fsync(parent)
            _parent_unchanged(output.parent, parent)
            published: os.stat_result = os.stat(output.name, dir_fd=parent, follow_symlinks=False)
            if not os.path.samestat(os.fstat(staging), published):
                raise MetadataError("payload-final-slot-changed")
        except (OSError, MetadataError) as error:
            raise PublicationUncertainError() from error
        return report
    except BaseException as error:
        failure = error
        if temporary is not None and staging is not None:
            try:
                _remove_staging(parent, temporary, staging)
            except (OSError, ValueError) as cleanup:
                error.add_note(f"Private staging cleanup failed: {cleanup}")
        raise
    finally:
        release_failure: PublicationUncertainError | None = None
        descriptor: int | None
        for descriptor in (staging, parent):
            if descriptor is None:
                continue
            try:
                os.close(descriptor)
            except OSError as error:
                if failure is None:
                    release_failure = PublicationUncertainError()
                    failure = release_failure
                failure.add_note(f"Payload directory close failed: {error}")
        if release_failure is not None:
            raise release_failure


def deliver_staging_report(report: dict[str, object] | dict[str, str | dict[str, str]]) -> int:
    """Acknowledge a completed staging operation once, preserving the tree on report loss."""
    line: str = json.dumps(report, sort_keys=True, allow_nan=False)
    if _write_line(sys.stdout, line):
        return 0
    _write_line(sys.stderr, "Staging completed but report delivery is unconfirmed.")
    return 4


def main() -> None:
    """Build only the private source payload; the Windows packer runs separately."""
    parser: _Parser = _Parser(prog=Path(__file__).name, description=__doc__)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--receipt-sha256", required=True)
    parser.add_argument("--inert", type=Path, required=True)
    parser.add_argument("--inert-sha256", required=True)
    parser.add_argument("--inert-receipt-sha256", required=True,
                        help="independently selected SHA-256 of the adjacent static Inert build receipt")
    parser.add_argument("--sdk-source", type=Path,
                        help="stage the six pinned MakeAppx inputs beside payload/ and input-set.json")
    parser.add_argument("--event-resource-build", type=Path,
                        help="directory containing the linked lab DLL and its build receipt")
    parser.add_argument("--event-resource-receipt-sha256",
                        help="independently supplied SHA-256 of the event resource build receipt")
    parser.add_argument("--event-resource-generation", type=Path,
                        help="source generation used to build the event resource")
    parser.add_argument("--event-resource-source-root", type=Path,
                        help="metadata source root used for the generation")
    parser.add_argument("--event-resource-source", type=Path,
                        help="optional metadata source file within that root")
    parser.add_argument("--output", type=Path, required=True)
    args: argparse.Namespace = parser.parse_args()
    event_build: Path | None = args.event_resource_build
    event_receipt_hash: str | None = args.event_resource_receipt_sha256
    event_generation: Path | None = args.event_resource_generation
    event_root: Path | None = args.event_resource_source_root
    event_source: Path | None = args.event_resource_source
    selected: bool = any(
        item is not None for item in (event_build, event_receipt_hash, event_generation, event_root, event_source)
    )
    event_inputs: tuple[Path, str, Path, Path] | None = None
    if selected:
        if event_build is None or event_receipt_hash is None or event_generation is None or event_root is None:
            parser.reject("event resource options require --event-resource-build, --event-resource-receipt-sha256, "
                         "--event-resource-generation, and --event-resource-source-root together")
        event_inputs = (event_build, event_receipt_hash, event_generation, event_root)
    try:
        receipt: Path = args.receipt.absolute()
        _outside_source(receipt.parent, args.output)
        _outside_source(args.inert.absolute().parent, args.output)
        payload: dict[str, bytes] = role_images(receipt, args.receipt_sha256, require_baseline_entry=True)
        payload["AppxManifest.xml"] = (HERE / "AppxManifest.xml").read_bytes()
        payload["Inert.exe"] = inert_image(args.inert.absolute(), args.inert_receipt_sha256, args.inert_sha256)
        for name, size in (("PackageLogo", 50), ("Square44x44Logo", 44), ("Square150x150Logo", 150)):
            payload[f"Assets/{name}.png"] = png_logo(size)
        if event_inputs is not None:
            protected: Path
            for protected in (event_inputs[0], event_inputs[2], event_inputs[3]):
                _outside_source(protected, args.output)
            payload[EVENT_RESOURCE_FILE] = event_resource_image(*event_inputs, event_source)
        sdk_source = args.sdk_source.absolute() if args.sdk_source is not None else None
        report: dict[str, str | dict[str, str]]
        report = stage_payload(args.output, payload, sdk_source)
    except PublicationUncertainError as error:
        messages: tuple[str, ...] = (
            "Pack input rename completed. Publication durability, path or cleanup is unconfirmed.",
            *getattr(error, "__notes__", ()),
        )
        _write_line(sys.stderr, "\n".join(messages))
        raise SystemExit(3) from None
    except (OSError, KeyError, TypeError, ValueError, UnicodeError, RecursionError) as error:
        messages = (str(error), *getattr(error, "__notes__", ()))
        _write_line(sys.stderr, "\n".join(messages))
        raise SystemExit(1) from None
    status: int = deliver_staging_report(report)
    if status != 0:
        raise SystemExit(status)


if __name__ == "__main__":
    main()
