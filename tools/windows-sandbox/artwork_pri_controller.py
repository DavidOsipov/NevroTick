# SPDX-License-Identifier: GPL-2.0-only
"""Prepare custody for one fresh, offline ArtworkLab PRI Sandbox run.

The real wsb.exe path currently refuses before launch until a Windows
descendant owner is admitted. Injected CLI fixtures exercise the prepared
dispatch; check_artwork_pri_lab.py separately qualifies native PRI bytes.
"""

import argparse
from collections.abc import Callable
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import selectors
import signal
import stat
import subprocess
import sys
from time import monotonic
from typing import Any, Literal, NamedTuple, NotRequired, TypedDict
from uuid import UUID
from xml.etree import ElementTree as ET

MSIX: Path = Path(__file__).resolve().parents[1] / "windows-service-fixture" / "msix"
sys.path.insert(0, str(MSIX))
from check_artwork_pri_lab import ARTIFACT_LIMITS, optional_console_line  # noqa: E402
from check_package import require_directory_roster  # noqa: E402
from prepare_artwork_pri import CONFIG_SHA256, INPUT_SET_SHA256, MAKEPRI_SHA256  # noqa: E402
import prepare_payload as stage  # noqa: E402

SCRIPT_SHA256: str = "15ae5785935dc98e75a929c5227d44d2d1958b40776753cbab0bbfa389d99c34"
TEMPLATE: Path = Path(__file__).with_name("artwork-pri-offline.wsb")
GUEST_INPUT: str = r"C:\NvPriIn"
GUEST_OUTPUT: str = r"C:\NvPriOut"
TOTAL_SECONDS: float = 240.0
CLEANUP_SECONDS: float = 30.0
CLI_LIMIT: int = 65_536
OUTPUT_LIMIT: int = 10 * 1024 * 1024
PREFLIGHT_FILE: str = "preflight.txt"
WINDOWS_RESERVED_BASENAMES: frozenset[str] = frozenset(
    {"CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"}
    | {f"COM{digit}" for digit in "123456789¹²³"}
    | {f"LPT{digit}" for digit in "123456789¹²³"}
)


Interruption = Literal["control-timeout", "control-output-limit", "control-collection-failed"]
StreamName = Literal["stdout", "stderr"]
CleanupOperation = Literal["group-signal", "child-wait", "selector-close", "stdout-close", "stderr-close"]


class CallRecord(TypedDict):
    args: list[str]
    exit_code: int | None
    stdout_sha256: str
    stderr_sha256: str
    interruption: NotRequired[Interruption]
    stdout_eof: NotRequired[bool]
    stderr_eof: NotRequired[bool]
    overflow_stream: NotRequired[StreamName]
    cleanup_failures: NotRequired[list[CleanupOperation]]
    capture_failure: NotRequired[Literal["control-capture-unconfirmed"]]
    deadline_failure: NotRequired[Literal["control-deadline", "whole-run-deadline"]]


class HostReport(TypedDict):
    schema_version: Literal[1]
    scope: Literal["artwork-pri-host"]
    status: Literal["incomplete", "native-dispatch-observed"]
    run_id: str
    sandbox_id: str
    config_sha256: str
    input_tree_sha256: str
    guest_script_sha256: str
    guest_report_sha256: str | None
    failure: str | None
    stop_confirmed: bool
    final_inventory_empty: bool
    calls: list[CallRecord]
    control_cleanup_failure: NotRequired[Literal["control-cleanup-unconfirmed"]]
    stop_failure: NotRequired[str]
    inventory_failure: NotRequired[str]
    output_mapping_failure: NotRequired[str]
    output_close_failure: NotRequired[str]
    guest_output_cleanup_failure: NotRequired[Literal["guest-output-cleanup-unconfirmed"]]


class Refusal(ValueError):
    """A fixed ownership, input, or observation contract was not met."""


class _PartialCapture(NamedTuple):
    """Post-spawn observations only. Even two EOFs and exit zero cannot admit a failed call."""

    reason: Interruption
    exit_code: int | None
    stdout: bytes
    stderr: bytes
    stdout_eof: bool
    stderr_eof: bool
    overflow: StreamName | None
    cleanup_failures: tuple[CleanupOperation, ...]


# Preserve the three direct caller exception contracts. Attach the bounded
# observation only after the group signal and the original child's wait.
class _CaptureTimeout(subprocess.TimeoutExpired):
    observed: _PartialCapture


class _CaptureError(OSError):
    observed: _PartialCapture


class _CaptureRefusal(Refusal):
    observed: _PartialCapture


class _CleanupAfterExit(Refusal):
    """Keep a reaped child's bounded evidence available only to the call recorder."""

    def __init__(self, code: int, stdout: bytes, stderr: bytes,
                 cleanup_failures: tuple[CleanupOperation, ...]) -> None:
        super().__init__("control-exit" if code != 0 else "control-cleanup-unconfirmed")
        self.result: tuple[int, bytes, bytes] = code, stdout, stderr
        self.cleanup_failures: tuple[CleanupOperation, ...] = cleanup_failures
        if code != 0:
            self.add_note("control-cleanup-unconfirmed")


def read_opened(fd: int, limit: int) -> bytes:
    """Read a held regular file with a size and identity bookend."""
    before: os.stat_result = os.fstat(fd)
    if not stat.S_ISREG(before.st_mode) or before.st_size > limit:
        raise Refusal("file-kind-or-size")
    chunks: list[bytes] = []
    length: int = 0
    while length < before.st_size:
        chunk: bytes = os.read(fd, min(65_536, before.st_size - length))
        if not chunk:
            raise Refusal("file-changed")
        chunks.append(chunk)
        length += len(chunk)
    data: bytes = b"".join(chunks)
    after: os.stat_result = os.fstat(fd)
    if len(data) != before.st_size or (before.st_dev, before.st_ino, before.st_mtime_ns, before.st_size) != (
        after.st_dev, after.st_ino, after.st_mtime_ns, after.st_size
    ):
        raise Refusal("file-changed")
    return data


def read_file(path: Path, limit: int) -> bytes:
    """Read one bounded regular file without following its final link."""
    fd: int = os.open(path, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW | os.O_CLOEXEC)
    try:
        return read_opened(fd, limit)
    finally:
        os.close(fd)


def sha(data: bytes) -> str:
    """Name exact bytes in the host receipt."""
    return sha256(data).hexdigest()


def roster(path: Path, expected: set[str]) -> None:
    """Stop enumeration on the first unexpected, repeated or linked child."""
    if not stat.S_ISDIR(path.lstat().st_mode):
        raise Refusal("directory-kind")
    remaining: set[str] = expected.copy()
    with os.scandir(path) as entries:
        for entry in entries:
            if entry.name not in remaining or entry.is_symlink():
                raise Refusal("directory-roster")
            remaining.remove(entry.name)
    if remaining:
        raise Refusal("directory-roster")


def output_identity(path: Path, descriptor: int) -> None:
    """Keep the mapped output path attached to the originally opened directory."""
    held: os.stat_result = os.fstat(descriptor)
    current: os.stat_result = path.lstat()
    if not stat.S_ISDIR(held.st_mode) or not stat.S_ISDIR(current.st_mode) or (
        held.st_dev, held.st_ino
    ) != (current.st_dev, current.st_ino):
        raise Refusal("output-mapping-changed")


def output_roster(path: Path, descriptor: int, expected: set[str]) -> None:
    """Check exact regular leaves relative to the held mapped directory."""
    output_identity(path, descriptor)
    require_directory_roster(descriptor, expected, "output-roster")
    name: str
    for name in expected:
        if not stat.S_ISREG(os.stat(name, dir_fd=descriptor, follow_symlinks=False).st_mode):
            raise Refusal("output-member-kind")
    output_identity(path, descriptor)


def read_output_member(descriptor: int, name: str, limit: int) -> bytes:
    """Keep the reader's single-link, size and held-name checks during collection."""
    try:
        return stage._read_regular(descriptor, name, limit)
    except stage.MetadataError as error:
        if str(error) == "output-file-custody":
            raise Refusal("file-kind-or-size") from error
        raise Refusal("file-changed") from error


def close_output(descriptor: int) -> None:
    """Retire the held output directory after the final identity bookend."""
    os.close(descriptor)


def input_fingerprint(root: Path, *, manifest_pin: str = INPUT_SET_SHA256,
                      script_pin: str = SCRIPT_SHA256) -> str:
    """Bind all 53 recipe members and the guest script before and after dispatch."""
    roster(root, {"input-set.json", "priconfig.xml", "artwork-pri-lab.ps1", "project", "tools"})
    roster(root / "tools", {"makepri.exe"})
    roster(root / "project", {"Assets"})
    manifest: bytes = read_file(root / "input-set.json", 16_384)
    if sha(manifest) != manifest_pin:
        raise Refusal("input-manifest-pin")
    document: Any = json.loads(manifest)
    if type(document) is not dict or set(document) != {"files"} or type(document["files"]) is not dict:
        raise Refusal("input-manifest-shape")
    rows: dict[str, Any] = document["files"]
    assets: set[str] = {key.removeprefix("project/Assets/") for key in rows
                        if key.startswith("project/Assets/")}
    if len(rows) != 53 or len(assets) != 51 or set(rows) != {
        "priconfig.xml", "tools/makepri.exe", *{"project/Assets/" + name for name in assets}
    } or "Square44x44Logo.targetsize-16_altform-unplated.png" not in assets:
        raise Refusal("input-manifest-roster")
    roster(root / "project" / "Assets", assets)
    lines: list[str] = ["input-set.json\t" + sha(manifest)]
    name: str
    for name in sorted(rows):
        row: Any = rows[name]
        data: bytes = read_file(root.joinpath(*name.split("/")), 1_048_576 if name == "tools/makepri.exe" else 262_144)
        if type(row) is not dict or type(row.get("bytes")) is not int or row["bytes"] != len(data) or (
            type(row.get("sha256")) is not str or row["sha256"] != sha(data)
        ):
            raise Refusal("input-member-pin")
        lines.append(name + "\t" + str(len(data)) + "\t" + sha(data))
    if rows["priconfig.xml"]["sha256"] != CONFIG_SHA256 or (
        rows["tools/makepri.exe"]["sha256"] != MAKEPRI_SHA256
    ):
        raise Refusal("fixed-input-pin")
    script: bytes = read_file(root / "artwork-pri-lab.ps1", 65_536)
    if sha(script) != script_pin:
        raise Refusal("guest-script-pin")
    lines.append("artwork-pri-lab.ps1\t" + str(len(script)) + "\t" + sha(script))
    return sha(("\n".join(lines) + "\n").encode("ascii"))


def mount_table() -> str:
    """Read a bounded kernel mount snapshot for the WSL drive admission."""
    with Path("/proc/self/mountinfo").open("rb") as stream:
        data: bytes = stream.read(131_073)
    if len(data) > 131_072:
        raise Refusal("mount-table-limit")
    return data.decode("utf-8")


def mount_point(raw: str) -> Path:
    """Decode the octal escapes used for mountinfo path fields."""
    decoded: str = re.sub(r"\\([0-7]{3})", lambda match: chr(int(match.group(1), 8)), raw)
    return Path(decoded)


def ambiguous_windows_component(component: str) -> bool:
    """Refuse names whose Win32 mapping can differ from their WSL spelling."""
    if not component or component.endswith((" ", ".")):
        return True
    if any(char == "%" or char in '\\/:*?"<>|' or ord(char) < 32 for char in component):
        return True
    return component.split(".", 1)[0].upper() in WINDOWS_RESERVED_BASENAMES


def windows_path(path: Path, *, mounts: Path = Path("/mnt"),
                 mountinfo: str | None = None) -> str:
    """Accept only a direct, nonlinked C: or D: WSL DrvFS directory."""
    absolute: Path = path.absolute()
    if absolute.resolve(strict=True) != absolute:
        raise Refusal("mapped-path-link")
    try:
        parts: tuple[str, ...] = absolute.relative_to(mounts).parts
    except ValueError as error:
        raise Refusal("mapped-path-drive") from error
    if len(parts) < 2 or parts[0] not in ("c", "d"):
        raise Refusal("mapped-path-drive")
    if any(ambiguous_windows_component(component) for component in parts[1:]):
        # Sandbox expands percent variables in HostFolder. Other Win32 path
        # aliases also defeat the checked WSL directory identity.
        raise Refusal("mapped-path-ambiguous")
    table: str = mount_table() if mountinfo is None else mountinfo
    drive_root: Path = mounts / parts[0]
    mounted: list[tuple[str, str, str]] = []
    line: str
    for line in table.splitlines():
        halves: list[str] = line.split(" - ", 1)
        if len(halves) != 2:
            raise Refusal("mount-table-shape")
        left: list[str] = halves[0].split()
        right: list[str] = halves[1].split()
        if len(left) < 5 or len(right) < 3:
            raise Refusal("mount-table-shape")
        current_mount: Path = mount_point(left[4])
        if current_mount == drive_root:
            mounted.append((left[3], right[0], right[2]))
        elif current_mount == absolute or current_mount in absolute.parents:
            if drive_root in current_mount.parents:
                raise Refusal("mapped-path-mount")
    expected: str = "aname=drvfs;path=" + parts[0].upper() + ":\\"
    options: list[str] = mounted[0][2].split(",") if len(mounted) == 1 else []
    if len(mounted) != 1 or mounted[0][0] != "/" or mounted[0][1] != "9p" or not any(
        option == expected or option.startswith(expected + ";") for option in options
    ):
        raise Refusal("mapped-path-mount")
    return parts[0].upper() + ":\\" + "\\".join(parts[1:])


def receipt_parent(path: Path, source: Path, output: Path,
                   *, mounted_root: Path = Path("/mnt")) -> None:
    """Admit the eventual private export location before creating any host files."""
    try:
        parent: Path = stage._outside_source(stage.ROOT, path).parent
    except stage.MetadataError as error:
        raise Refusal("receipt-parent") from error
    if not stat.S_ISDIR(parent.lstat().st_mode) or parent.resolve(strict=True) != parent or (
        parent == source or parent == output or source in parent.parents or output in parent.parents
    ):
        raise Refusal("receipt-parent")
    if mounted_root == parent or mounted_root in parent.parents:
        raise Refusal("receipt-parent")


def admitted_alias(path: Path, *, users_root: Path = Path("/mnt/c/Users")) -> Path:
    """Constrain the supplied CLI to the current WindowsApps alias location.

    Path shape alone is not native registration or protection from a caller
    already controlling this Windows account; that preflight stays separate.
    """
    alias: Path = path.absolute()
    try:
        parts: tuple[str, ...] = alias.relative_to(users_root).parts
    except ValueError as error:
        raise Refusal("cli-path") from error
    if len(parts) != 6 or parts[1:] != (
        "AppData", "Local", "Microsoft", "WindowsApps", "wsb.exe"
    ) or not parts[0] or not alias.is_file() or alias.resolve(strict=True) != alias:
        raise Refusal("cli-path")
    return alias


def config_xml(input_path: str, output_path: str, *, template: Path = TEMPLATE) -> bytes:
    """Fill only the fixed two-share offline profile."""
    root: ET.Element = ET.fromstring(read_file(template, 4096))
    values: dict[str, str] = {
        "vGPU": "Disable", "Networking": "Disable", "AudioInput": "Disable",
        "VideoInput": "Disable", "ProtectedClient": "Enable",
        "PrinterRedirection": "Disable", "ClipboardRedirection": "Disable", "MemoryInMB": "3072",
    }
    if root.tag != "Configuration" or root.attrib or (
        [child.tag for child in root] != [*values, "MappedFolders"]
    ):
        raise Refusal("template-shape")
    for name, value in values.items():
        if root.findtext(name) != value:
            raise Refusal("template-profile")
    folders: ET.Element | None = root.find("MappedFolders")
    if folders is None or [child.tag for child in folders] != ["MappedFolder", "MappedFolder"]:
        raise Refusal("template-shares")
    for folder, marker, guest, access, actual in zip(
        folders, ("INPUT_HOST_PATH", "OUTPUT_HOST_PATH"), (GUEST_INPUT, GUEST_OUTPUT),
        ("true", "false"), (input_path, output_path), strict=True,
    ):
        if folder.attrib or [child.tag for child in folder] != [
            "HostFolder", "SandboxFolder", "ReadOnly"
        ] or (
            folder.findtext("HostFolder") != marker or folder.findtext("SandboxFolder") != guest or
            folder.findtext("ReadOnly") != access
        ):
            raise Refusal("template-share")
        host: ET.Element | None = folder.find("HostFolder")
        if host is None:
            raise Refusal("template-share")
        host.text = actual
    return ET.tostring(root, encoding="utf-8", xml_declaration=True)


def ids(raw: bytes) -> set[str]:
    """Accept only the observed native inventory wrapper and exact UUID rows."""
    data: object = stage._json(raw)
    rows: object = data.get("WindowsSandboxEnvironments") if type(data) is dict else None
    if type(rows) is not list:
        raise Refusal("inventory-shape")
    found: set[str] = set()
    for row in rows:
        if type(row) is not dict or type(row.get("Id")) is not str:
            raise Refusal("inventory-row")
        identity: str = row["Id"].lower()
        if str(UUID(identity)) != identity or identity in found:
            raise Refusal("inventory-id")
        found.add(identity)
    return found


def native(cli: Path, args: tuple[str, ...], timeout: float) -> tuple[int, bytes, bytes]:
    """Collect a waitable local child as its sole reaper under the normal signal policy."""
    if cli.name.casefold() == "wsb.exe":
        # Killing the WSL interop process cannot establish retirement of its
        # Windows descendants. A Windows job owner needs native qualification.
        raise Refusal("windows-descendant-custody-unavailable")
    # Popen.wait can report zero when the OS has discarded the wait status.
    # Never change a caller's signal disposition to obtain a usable child.
    if signal.getsignal(signal.SIGCHLD) != signal.SIG_DFL:
        raise Refusal("control-child-wait-unavailable")
    process: subprocess.Popen[bytes] = subprocess.Popen(
        [str(cli), *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        start_new_session=True,
    )
    deadline: float = monotonic() + timeout
    captured: dict[StreamName, bytearray] = {"stdout": bytearray(), "stderr": bytearray()}
    eof: set[StreamName] = set()
    overflow: StreamName | None = None
    selector: selectors.BaseSelector | None = None
    code: int | None = None
    primary: BaseException | None = None
    try:
        selector = selectors.DefaultSelector()
        if process.stdout is None or process.stderr is None:
            raise Refusal("control-stream-unavailable")
        selector.register(process.stdout, selectors.EVENT_READ, "stdout")
        selector.register(process.stderr, selectors.EVENT_READ, "stderr")
        while selector.get_map():
            remaining: float = deadline - monotonic()
            if remaining <= 0:
                raise subprocess.TimeoutExpired([str(cli), *args], timeout)
            events: list[tuple[selectors.SelectorKey, int]] = selector.select(remaining)
            for key, _ in events:
                name: StreamName = key.data
                space: int = CLI_LIMIT + 1 - len(captured[name])
                chunk: bytes = os.read(key.fileobj.fileno(), min(4096, space))
                if not chunk:
                    eof.add(name)
                    selector.unregister(key.fileobj)
                else:
                    captured[name].extend(chunk)
                    if len(captured[name]) > CLI_LIMIT:
                        overflow = name
                        del captured[name][CLI_LIMIT:]
                        raise Refusal("control-output-limit")
        remaining = deadline - monotonic()
        if remaining <= 0:
            raise subprocess.TimeoutExpired([str(cli), *args], timeout)
        code = process.wait(timeout=remaining)
    except subprocess.TimeoutExpired as error:
        primary = _CaptureTimeout(error.cmd, error.timeout)
        raise primary from error
    except OSError as error:
        primary = _CaptureError(*error.args)
        raise primary from error
    except Refusal as error:
        primary = _CaptureRefusal(str(error))
        raise primary from error
    except BaseException as error:
        primary = error
        raise
    finally:
        # Only the fixed names, in attempted order, may leave this call in a report.
        cleanup: dict[CleanupOperation, Exception] = {}
        if code is None:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            except OSError as error:
                cleanup["group-signal"] = error
            try:
                # Keep the leader unreaped until after signaling its group.
                # The leader can have exited while a descendant holds a writer.
                code = process.wait(timeout=2)
            except (OSError, subprocess.TimeoutExpired) as error:
                cleanup["child-wait"] = error
        if selector is not None:
            try:
                selector.close()
            except Exception as error:
                cleanup["selector-close"] = error
        if process.stdout is not None:
            try:
                process.stdout.close()
            except Exception as error:
                cleanup["stdout-close"] = error
        if process.stderr is not None:
            try:
                process.stderr.close()
            except Exception as error:
                cleanup["stderr-close"] = error
        if isinstance(primary, (_CaptureTimeout, _CaptureError, _CaptureRefusal)):
            reason: Interruption = (
                "control-timeout" if isinstance(primary, _CaptureTimeout) else
                "control-output-limit" if overflow is not None else "control-collection-failed"
            )
            primary.observed = _PartialCapture(
                reason, code, bytes(captured["stdout"]), bytes(captured["stderr"]),
                "stdout" in eof, "stderr" in eof, overflow, tuple(cleanup),
            )
        if cleanup:
            if primary is not None:
                primary.add_note("control-cleanup-unconfirmed")
            elif code is not None:
                raise _CleanupAfterExit(
                    code, bytes(captured["stdout"]), bytes(captured["stderr"]), tuple(cleanup),
                ) from next(iter(cleanup.values()))
    return code, bytes(captured["stdout"]), bytes(captured["stderr"])


def output_snapshot(output: Path, descriptor: int, run_id: str) -> dict[str, bytes]:
    """Collect the exact bounded export for one run. The lab reader owns PRI semantics."""
    names: set[str] = {"guest.json", *ARTIFACT_LIMITS}
    before: tuple[int, ...] = stage.file_version(os.fstat(descriptor))
    output_roster(output, descriptor, names)
    total: int = 0
    files: dict[str, bytes] = {}
    name: str
    for name in sorted(names):
        data: bytes = read_output_member(descriptor, name, 16_384 if name == "guest.json" else ARTIFACT_LIMITS[name])
        total += len(data)
        if total > OUTPUT_LIMIT:
            raise Refusal("output-limit")
        files[name] = data
    output_roster(output, descriptor, names)
    if stage.file_version(os.fstat(descriptor)) != before:
        raise Refusal("guest-output-changed")
    document: object = stage._json(files["guest.json"])
    if type(document) is not dict or document.get("run_id") != run_id or document.get("status") != "passed":
        raise Refusal("guest-terminal")
    return files


def guest_exit(raw: bytes) -> int:
    """Keep host dispatch success distinct from the guest process result."""
    record: object = stage._json(raw)
    if type(record) is not dict or type(record.get("ExitCode")) is not int:
        raise Refusal("guest-exit-shape")
    return record["ExitCode"]


def run(cli: Path, input_root: Path, output: Path, receipt: Path, run_id: str,
        xml: bytes, input_pin: str,
        *, invoke: Callable[[Path, tuple[str, ...], float], tuple[int, bytes, bytes]] = native,
        clock: Callable[[], float] = monotonic) -> HostReport:
    """Publish the original export privately only after owned retirement and stable readback."""
    end: float = clock() + TOTAL_SECONDS
    main_end: float = end - CLEANUP_SECONDS
    cleanup_end: float = end
    calls: list[CallRecord] = []
    report: HostReport = {
        "schema_version": 1, "scope": "artwork-pri-host", "status": "incomplete",
        "run_id": run_id, "sandbox_id": run_id, "config_sha256": sha(xml),
        "input_tree_sha256": input_pin, "guest_script_sha256": SCRIPT_SHA256,
        "guest_report_sha256": None, "failure": None, "stop_confirmed": False,
        "final_inventory_empty": False, "calls": calls,
    }
    start_attempted: bool = False
    output_fd: int | None = None
    collected: dict[str, bytes] | None = None
    verified: dict[str, bytes] | None = None

    def control_failure(error: Exception) -> str:
        """Keep the phase's primary failure and only the fixed secondary cleanup warning."""
        notes: object = getattr(error, "__notes__", ())
        if type(notes) is list and "control-cleanup-unconfirmed" in notes:
            report["control_cleanup_failure"] = "control-cleanup-unconfirmed"
        if isinstance(error, (_CaptureTimeout, _CaptureError, _CaptureRefusal)):
            return error.observed.reason
        return str(error)

    def call(args: tuple[str, ...], seconds: float, *, cleanup: bool = False) -> bytes:
        """Charge invocation to its own limit and retention to the original phase.

        Keep a completed exit and its evidence even when too late to use.
        Only an attempted Start incurs the obligation to stop this ID.
        """
        nonlocal start_attempted
        phase_end: float = cleanup_end if cleanup else main_end
        begin: float = clock()
        remaining: float = phase_end - begin
        if remaining <= 0:
            raise Refusal("whole-run-deadline")
        code: int | None
        stdout: bytes
        stderr: bytes
        pending: _CleanupAfterExit | _CaptureTimeout | _CaptureError | _CaptureRefusal | None = None
        partial: _PartialCapture | None = None
        cleanup_failures: tuple[CleanupOperation, ...] = ()
        allowance: float = min(seconds, remaining)
        if args[0] == "start":
            start_attempted = True  # A timeout can follow actual creation.
        try:
            code, stdout, stderr = invoke(cli, args, allowance)
        except _CleanupAfterExit as error:
            # Retain the same call evidence as a cleanly released process.
            # Its output must never advance dispatch or confirm retirement.
            pending = error
            code, stdout, stderr = error.result
            cleanup_failures = error.cleanup_failures
        except (_CaptureTimeout, _CaptureError, _CaptureRefusal) as error:
            pending = error
            partial = error.observed
            code, stdout, stderr = partial.exit_code, partial.stdout, partial.stderr
            cleanup_failures = partial.cleanup_failures
        returned: float = clock()
        if len(stdout) > CLI_LIMIT or len(stderr) > CLI_LIMIT:
            raise Refusal("control-output-limit")
        index: int = len(calls)
        # Reserve this ordinal before fallible retention. Even a failed
        # start must leave distinct slots for stop and final inventory.
        record: CallRecord = {"args": list(args), "exit_code": code,
                              "stdout_sha256": sha(stdout), "stderr_sha256": sha(stderr)}
        if cleanup_failures:
            record["cleanup_failures"] = list(cleanup_failures)
        if partial is not None:
            record["interruption"] = partial.reason
            record["stdout_eof"] = partial.stdout_eof
            record["stderr_eof"] = partial.stderr_eof
            if partial.overflow is not None:
                record["overflow_stream"] = partial.overflow
        calls.append(record)
        for stream, data in (("stdout", stdout), ("stderr", stderr)):
            try:
                if (receipt / f"{index:02d}.{stream}.raw").write_bytes(data) != len(data):
                    record["capture_failure"] = "control-capture-unconfirmed"
            except OSError:
                record["capture_failure"] = "control-capture-unconfirmed"
        if returned >= phase_end:
            record["deadline_failure"] = "whole-run-deadline"
        elif returned >= begin + seconds:
            record["deadline_failure"] = "control-deadline"
        elif clock() >= phase_end:
            record["deadline_failure"] = "whole-run-deadline"
        if pending is not None:
            raise pending
        if code != 0:
            raise Refusal("control-exit")
        if "capture_failure" in record:
            raise Refusal("control-capture-unconfirmed")
        if "deadline_failure" in record:
            raise Refusal(record["deadline_failure"])
        return stdout

    try:
        output_fd = os.open(output, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
        output_roster(output, output_fd, set())
        version: bytes = call(("--version",), 10)
        if b"0.8.114.0" not in version:
            raise Refusal("cli-version")
        if ids(call(("list", "--raw"), 20)):
            raise Refusal("inventory-occupied")
        opened: object = stage._json(call(("start", "--id", run_id, "--config", xml.decode("utf-8"), "--raw"), 45))
        if type(opened) is not dict or type(opened.get("Id")) is not str or opened["Id"].lower() != run_id:
            raise Refusal("start-id")
        if ids(call(("list", "--raw"), 20)) != {run_id}:
            raise Refusal("live-id")
        call(("connect", "--id", run_id), 45)
        # Parse the exact guest script and retain both guest policy views before
        # invoking it. This command is fixed; no caller bytes enter its source.
        preflight_command: str = (
            r'C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -Command "'
            r'$t=$null;$e=$null;'
            r'[System.Management.Automation.Language.Parser]::ParseFile('
            r"'C:\NvPriIn\artwork-pri-lab.ps1',[ref]$t,[ref]$e)|Out-Null;"
            r'$p=Get-ExecutionPolicy -List|Out-String;$effective=Get-ExecutionPolicy;'
            r"[IO.File]::WriteAllText('C:\NvPriOut\preflight.txt',"
            r"$p+'Effective='+$effective+';ParseErrors='+$e.Count,"
            r'[Text.UTF8Encoding]::new($false));if($e.Count -ne 0){exit 2}"'
        )
        preflight_result: bytes = call(("exec", "--id", run_id, "--run-as", "ExistingLogin",
                                        "--command", preflight_command, "--raw"), 30)
        if guest_exit(preflight_result) != 0:
            raise Refusal("guest-preflight-exit")
        output_roster(output, output_fd, {PREFLIGHT_FILE})
        preflight_bytes: bytes = read_output_member(output_fd, PREFLIGHT_FILE, 8192)
        if b"Effective=" not in preflight_bytes or not preflight_bytes.endswith(b";ParseErrors=0"):
            raise Refusal("guest-preflight-record")
        (receipt / PREFLIGHT_FILE).write_bytes(preflight_bytes)
        os.unlink(PREFLIGHT_FILE, dir_fd=output_fd)
        output_roster(output, output_fd, set())
        command: str = (
            r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe "
            r"-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "
            + GUEST_INPUT + r"\artwork-pri-lab.ps1 -InputRoot " + GUEST_INPUT
            + " -OutputRoot " + GUEST_OUTPUT + " -RunId " + run_id
            + " -ScriptSha256 " + SCRIPT_SHA256
        )
        completed: bytes = call(("exec", "--id", run_id, "--run-as", "ExistingLogin",
                                 "--command", command, "--raw"), 100)
        if guest_exit(completed) != 0:
            raise Refusal("guest-exit")
        collected = output_snapshot(output, output_fd, run_id)
        # Retain this observation even if retirement or publication later fails.
        report["guest_report_sha256"] = sha(collected["guest.json"])
        if input_fingerprint(input_root) != input_pin:
            raise Refusal("input-bookend")
    except (Refusal, OSError, ValueError, TypeError, RecursionError,
            subprocess.TimeoutExpired) as error:
        report["failure"] = control_failure(error)
    finally:
        if start_attempted:
            # A blocked filesystem bookend can exceed the planned control
            # window. Still attempt a finite stop of this one owned ID.
            now: float = clock()
            if now >= main_end and report["failure"] is None:
                report["failure"] = "whole-run-deadline"
            cleanup_end = max(end, now + CLEANUP_SECONDS)
            try:
                call(("stop", "--id", run_id, "--raw"), 20, cleanup=True)
                report["stop_confirmed"] = True
            except (Refusal, OSError, subprocess.TimeoutExpired) as error:
                report["stop_failure"] = control_failure(error)
            try:
                report["final_inventory_empty"] = not ids(call(("list", "--raw"), 10, cleanup=True))
            except (Refusal, OSError, ValueError, RecursionError,
                    subprocess.TimeoutExpired) as error:
                report["inventory_failure"] = control_failure(error)
        if output_fd is not None:
            try:
                output_identity(output, output_fd)
            except (Refusal, OSError) as error:
                report["output_mapping_failure"] = str(error)
            else:
                if (collected is not None and report["failure"] is None
                        and report["stop_confirmed"] and report["final_inventory_empty"]):
                    try:
                        if output_snapshot(output, output_fd, run_id) != collected:
                            raise Refusal("guest-output-changed")
                        verified = collected
                    except (OSError, ValueError, RecursionError) as error:
                        report["failure"] = str(error)
            finally:
                try:
                    close_output(output_fd)
                except OSError as error:
                    report["output_close_failure"] = str(error)
    if verified is not None and "output_close_failure" not in report:
        if clock() >= end:
            report["failure"] = "whole-run-deadline"
            return report
        try:
            stage.stage_payload(receipt / "guest-output", verified, None)
        except (OSError, ValueError) as error:
            # The complete tree may already be visible. Never retry or remove it.
            report["failure"] = (
                "guest-output-publication-uncertain"
                if isinstance(error, stage.PublicationUncertainError)
                else "guest-output-publication-failed"
            )
            # stage_payload notes secondary staging/close failures with private details.
            if getattr(error, "__notes__", ()):
                report["guest_output_cleanup_failure"] = "guest-output-cleanup-unconfirmed"
        else:
            if clock() >= end:
                # Successful retention is irreversible even without dispatch credit.
                report["failure"] = "guest-output-published-late"
            else:
                report["status"] = "native-dispatch-observed"
    return report


def main() -> int:
    """Admit current mounted inputs and preserve one bounded host run record."""
    parser: argparse.ArgumentParser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wsb-cli", type=Path, required=True)
    parser.add_argument("--host-input", type=Path, required=True)
    parser.add_argument("--host-output", type=Path, required=True)
    parser.add_argument("--receipt-dir", type=Path, required=True)
    parser.add_argument("--run-id", required=True)
    args: argparse.Namespace = parser.parse_args()
    try:
        identity: UUID = UUID(args.run_id)
        if identity.int == 0 or str(identity) != args.run_id:
            raise Refusal("run-id")
        cli: Path = admitted_alias(args.wsb_cli)
        source: Path = args.host_input.absolute()
        output: Path = args.host_output.absolute()
        source_path: str = windows_path(source)
        output_path: str = windows_path(output)
        if source == output or source in output.parents or output in source.parents:
            raise Refusal("share-overlap")
        roster(output, set())
        input_pin: str = input_fingerprint(source)
        xml: bytes = config_xml(source_path, output_path)
        receipt: Path = args.receipt_dir.absolute()
        if source == receipt or output == receipt or source in receipt.parents or output in receipt.parents:
            raise Refusal("receipt-in-share")
        receipt_parent(receipt, source, output)
        receipt.mkdir(mode=0o700, exist_ok=False)
        (receipt / "config.wsb").write_bytes(xml)
        result: HostReport = run(cli, source, output, receipt, args.run_id, xml, input_pin,
                                 invoke=native)
        uncertain: bool = result["failure"] == "guest-output-publication-uncertain"
        published: bool = (result["status"] == "native-dispatch-observed"
                           or result["failure"] == "guest-output-published-late")
        try:
            record: str = json.dumps(result, sort_keys=True) + "\n"
            if (receipt / "host.json").write_text(record, encoding="utf-8") != len(record):
                raise OSError("incomplete-host-record")
        except OSError:
            if not uncertain and not published:
                raise
            optional_console_line(sys.stderr, "ArtworkLab PRI export may be visible. Host acknowledgement unconfirmed.")
            return 3
        # The private host record owns this result. The summary is optional.
        optional_console_line(sys.stdout, json.dumps(
            {"status": result["status"], "receipt_dir": str(receipt)}, sort_keys=True,
        ))
        if uncertain:
            return 3
        return 0 if result["status"] == "native-dispatch-observed" else 1
    except (Refusal, OSError, ValueError, KeyError, TypeError, RecursionError) as error:
        optional_console_line(sys.stderr, "ArtworkLab PRI controller refused: " + str(error))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
