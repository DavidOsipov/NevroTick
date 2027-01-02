#!/usr/bin/python3 -IB
"""Reserve a local Engine checkpoint before loading any verification helpers.

An operator supplies the private directory and budget. There is no automatic
enrolment, reset, clock-based refill or command-line budget. An alternate
directory can exercise offline preparation only. Never interpret that result
as permission to run the product. See TOOLING.md for the custody boundary.
"""
from __future__ import annotations

import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pwd
import re
import runpy
import signal
import stat
import sys
import time
from typing import Callable, NamedTuple

ROOT = Path(__file__).resolve().parents[1]
SECONDS = {"preflight": 120, "run": 750}
DIGEST = r"[0-9a-f]{64}"


class Refused(ValueError):
    """An admission condition failed. Only fixed diagnostic strings are public."""


class Balance(NamedTuple):
    """Unspent ceilings, distinct from actual elapsed time and test outcomes."""

    units: int
    repairs: int
    seconds: int
    last: str


def _live() -> Path:
    """Only the real account selects the live directory. Isolated rehearsals need no account database."""
    try:
        home = Path(pwd.getpwuid(os.getuid()).pw_dir)
    except KeyError as error:
        raise Refused("operator account unavailable") from error
    return home / ".local/share/nevrotick/engine-ke-checkpoint"


def _read(path: Path, maximum: int = 512) -> str:
    """Read one bounded private ASCII record without waiting on a pipe or device."""
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
        item = os.fstat(stream.fileno())
        if (not stat.S_ISREG(item.st_mode) or item.st_uid != os.getuid() or item.st_nlink != 1
                or stat.S_IMODE(item.st_mode) != 0o600 or item.st_size > maximum):
            raise Refused("unowned or oversized record")
        raw = stream.read(item.st_size + 1)
        if (len(raw) != item.st_size or not raw.endswith(b"\n")
                or not os.path.samestat(item, path.lstat()) or os.fstat(stream.fileno()).st_ctime_ns != item.st_ctime_ns):
            raise Refused("incomplete record")
        return raw.decode("ascii")[:-1]


def _write(path: Path, record: str, parent: int) -> None:
    """Create once and flush both record and directory before the next effect."""
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "w", encoding="ascii") as stream:
        stream.write(record + "\n")
        stream.flush()
        os.fsync(stream.fileno())
    os.fsync(parent)


def _private(path: Path) -> None:
    """Require an existing private external directory with no path aliases."""
    item = path.lstat()
    if (path.resolve() != path or path.is_relative_to(ROOT) or not stat.S_ISDIR(item.st_mode)
            or item.st_uid != os.getuid() or stat.S_IMODE(item.st_mode) != 0o700):
        raise Refused("expected a private external directory")


def _debit(left: Balance, action: str, candidate: str) -> Balance:
    """Allow only preparation, then the exact prepared run. Re-entry costs a repair."""
    if action == "run":
        if candidate == "-" or left.last != candidate:
            raise Refused("no matching successful preflight and run grant")
    elif action != "preflight" or left.last not in ("new", "failed"):
        raise Refused("checkpoint already prepared or terminal")
    after = Balance(left.units - 1, left.repairs - int(left.last == "failed"),
                    left.seconds - SECONDS[action], "pending")
    if min(after[:3]) < 0:
        raise Refused("unit, repair or time allowance exhausted")
    return after


def _outputs(action: str) -> list[str]:
    """Return the closed roster in the original successful receipt order."""
    files = ["candidate", "launch", "boundary-control", "limits", "reader-list"]
    if action == "run":
        files.extend(f"reader-{n}" for n in range(1, 8))
        files.extend(("format", "clippy", "list", "test"))
    return [stem + ".json" for stem in files]


def _receipt(slot: Path, action: str, result: str, owed: dict[str, bytes] | None = None) -> str:
    """Seal the original outputs and recompute before status or another debit.

    Only a failure permits partial output. Include each name as well as its
    digest so equal bytes in different phases cannot substitute for one another.
    """
    seal = hashlib.sha256((action + " " + result).encode())
    files = _outputs(action)
    if result == "failed":
        present: set[str] = set()
        with os.scandir(slot) as entries:
            for entry in entries:
                if entry.name in ("failure", "result"):
                    continue
                if entry.name not in files:
                    raise Refused("unexpected failure evidence")
                present.add(entry.name)
        files = ["failure", *sorted(present)]
    if owed is not None and owed.keys() != set(files):
        raise Refused("incomplete output inventory")
    for name in files:
        raw = _read(slot / name, 512 if name == "failure" else 16 * 1024**2)
        digest = hashlib.sha256(raw.encode("ascii")).digest()
        if owed is not None and owed[name] != digest:
            raise Refused("changed output before sealing")
        if result == "failed":
            seal.update(name.encode("ascii") + b"\0")
        seal.update(digest)
    return result + " " + seal.hexdigest()


def _unresolved(slot: Path) -> bool:
    """Losing a scratch marker must never stand in for confirmation of child retirement."""
    return any(os.path.lexists(slot / name) for name in ("running", "active"))


def _balance(directory: Path, grant: str) -> tuple[Balance, int, str]:
    """Reconcile every immutable reservation. A torn write or lost worker blocks replay."""
    match = re.fullmatch(rf"NV1 ([1-9][0-9]?) (0|[1-9][0-9]?) ([1-9][0-9]{{0,5}}) (-|{DIGEST})", grant)
    if match is None:
        raise Refused("invalid budget")
    candidate = match[4]
    left = Balance(int(match[1]), int(match[2]), int(match[3]), "new")
    entries = set()
    with os.scandir(directory) as children:
        for child in children:
            if child.name not in ("budget", "inputs.json"):
                entries.add(child.name)
                if len(entries) > 2 * left.units:
                    raise Refused("unexpected campaign entry")
    count = len(entries) // 2
    if entries != {f"{kind}-{n:02}" for n in range(1, count + 1) for kind in ("reserved", "attempt")}:
        raise Refused("missing reservation or attempt directory")
    for number in range(1, count + 1):
        slot = directory / f"attempt-{number:02}"
        _private(slot)
        if _unresolved(slot):
            raise Refused("charged attempt has unresolved resources")
        reservation = _read(directory / f"reserved-{number:02}")
        action, _, original = reservation.partition(" ")
        if original != grant:
            raise Refused("the original budget changed")
        left = _debit(left, action, candidate)
        try:
            receipt = _read(slot / "result")
        except FileNotFoundError as error:
            raise Refused("charged attempt needs reconciliation") from error
        result = receipt.partition(" ")[0]
        success = result == "complete" if action == "run" else (
            re.fullmatch(DIGEST, result) and candidate in ("-", result))
        failure = re.fullmatch("failed " + DIGEST, receipt)
        if not (success or failure) or receipt != _receipt(slot, action, result):
            raise Refused("invalid status or changed evidence")
        left = left._replace(last=result)
    return left, count, candidate


def _timeout(_signum: int, _frame: object) -> None:
    """Interrupt stalled setup with time left for cleanup. Never retry automatically."""
    raise TimeoutError("checkpoint deadline")


def checkpoint(directory: Path, action: str) -> int:
    """Serialize reservation, setup, execution and retirement under the same owner."""
    started = time.monotonic()
    if action == "run" and directory != _live():
        raise Refused("execution must use the fixed operator directory")
    _private(directory)
    descriptor = os.open(directory, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if not os.path.samestat(os.fstat(descriptor), directory.lstat()):
            raise Refused("campaign directory changed")
        grant = _read(directory / "budget")
        left, count, expected = _balance(directory, grant)
        if action == "status":
            print(f"attempts={count} remaining={left}")
            return 0
        left = _debit(left, action, expected)
        slot = directory / f"attempt-{count + 1:02}"
        reservation = directory / f"reserved-{count + 1:02}"
        _write(reservation, action + " " + grant, descriptor)
        slot.mkdir(mode=0o700)
        os.fsync(descriptor)
        held = os.open(slot, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        try:
            def current() -> bool:
                """Tie all writes and dispatch to this campaign, slot and unchanged allowance."""
                return (os.path.samestat(os.fstat(descriptor), directory.lstat())
                        and os.path.samestat(os.fstat(held), slot.lstat())
                        and _read(directory / "budget") == grant
                        and _read(reservation) == action + " " + grant)

            owed: dict[str, bytes] = {}

            def capture(path: Path) -> Callable[[dict], None]:
                """Register the original response before dispatch and return its single writer."""
                if path.parent != slot or path.name not in _outputs(action) or path.name in owed:
                    raise Refused("unexpected worker output")
                owed[path.name] = b""

                def publish(value: dict) -> None:
                    """Only a complete durable write may satisfy this output obligation."""
                    payload = json.dumps(value, indent=2)
                    digest = hashlib.sha256(payload.encode("ascii")).digest()
                    _write(path, payload, held)
                    owed[path.name] = digest

                return publish

            print(f"reserved={SECONDS[action]}s attempt={slot.name} remaining={left[:3]}", flush=True)
            deadline = started + SECONDS[action]
            previous = signal.signal(signal.SIGALRM, _timeout)
            returned = False
            worker: dict = {}
            try:
                signal.setitimer(signal.ITIMER_REAL, max(0.001, deadline - time.monotonic() - 10))
                worker = runpy.run_path(str(ROOT / "scripts/engine_checkpoint.py"))
                result = worker["verify"](slot, action, expected, deadline - 15, current, capture)
                if not current() or time.monotonic() >= deadline:
                    raise Refused("campaign changed or expired")
                if not re.fullmatch(DIGEST, result) or expected not in ("-", result):
                    raise Refused("candidate result differs")
                returned = True
                receipt = _receipt(slot, action, "complete" if action == "run" else result, owed)
            except Exception as error:
                # Give a stable call site without echoing untrusted paths, raw inputs or credentials.
                frames = []
                frame = error.__traceback__
                while frame:
                    name = Path(frame.tb_frame.f_code.co_filename).name
                    if name in ("engine_checkpoint.py", "verify-engine-checkpoint.py"):
                        frames.append(f"{name}:{frame.tb_lineno}")
                    frame = frame.tb_next
                kind = type(error).__name__
                if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]{0,63}", kind):
                    kind = "Error"
                diagnostic = f"incomplete: {kind} at {' '.join(frames[-3:])}"
                print(diagnostic, file=sys.stderr)
                # An incomplete write, lost output, failed success readback or
                # uncertain retirement leaves the original charge unresolved.
                if (current() and not _unresolved(slot)
                        and not isinstance(error, worker.get("UnconfirmedRetirement", ()))):
                    _write(slot / "failure", diagnostic, held)
                    if not returned and all(owed.values()):
                        owed["failure"] = hashlib.sha256(diagnostic.encode("ascii")).digest()
                        failure = _receipt(slot, action, "failed", owed)
                        if current() and not _unresolved(slot) and time.monotonic() < deadline:
                            _write(slot / "result", failure, held)
                return 1
            finally:
                signal.setitimer(signal.ITIMER_REAL, 0)
                signal.signal(signal.SIGALRM, previous)
            if not current() or _unresolved(slot) or time.monotonic() >= deadline:
                raise Refused("cleanup not confirmed")
            _write(slot / "result", receipt, held)
            print(f"{action} complete candidate={result}")
            return 0
        finally:
            os.close(held)
    finally:
        os.close(descriptor)


def main() -> int:
    """Expose only fixed actions. Offline rehearsals never select live execution."""
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("action", choices=("preflight", "run", "status"))
    parser.add_argument("--offline-dir", type=Path, help="private preflight-only budget and inputs")
    args = parser.parse_args()
    if args.action == "run" and args.offline_dir is not None:
        parser.error("run cannot select a different campaign")
    if not sys.flags.isolated or not sys.flags.dont_write_bytecode or not __debug__:
        parser.error("use /usr/bin/python3.12 -IB")
    os.umask(0o077)
    try:
        return checkpoint(args.offline_dir or _live(), args.action)
    except Refused as error:
        print(f"refused: {error}", file=sys.stderr)
    except (OSError, UnicodeError, RuntimeError) as error:
        print(f"incomplete campaign state: {type(error).__name__}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
