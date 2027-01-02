#!/usr/bin/python3.12 -IB
"""Own one WSL Engine checkpoint, including failure before the first worker debit.

The operator provisions the live directory. This entry point never creates
or replenishes it. The probe only exercises the service and its retirement.
"""
from __future__ import annotations

from functools import cache
import importlib.util
import os
from pathlib import Path
import pwd
import re
import runpy
import secrets
import signal
import stat
import subprocess
import sys
import tempfile
import time
from types import ModuleType

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "scripts/verify-engine-checkpoint.py"
OWNER = ROOT / "scripts/engine-checkpoint-unit.sh"
PYTHON = "/usr/bin/python3.12"
GRANT = r"NV1 2 0 870 [0-9a-f]{64}"
TOTAL_SECONDS = 970
RETIREMENT_SECONDS = 40


@cache
def admission() -> ModuleType:
    """Delay repository imports until the live startup is durably charged."""
    spec = importlib.util.spec_from_file_location("checkpoint", CLI)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def require(condition: object) -> None:
    """Refuse incomplete or changed evidence without echoing external records."""
    if not condition:
        raise admission().Refused("checkpoint supervision incomplete")


def record(packet: Path, name: str, value: str) -> None:
    """Write an exclusive, durable record using the same rules as the worker."""
    fd = os.open(packet, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        admission()._write(packet / name, value, fd)
    finally:
        os.close(fd)


def check_ledger(grant: str, completed: int) -> None:
    """Recompute all prior receipts. A readable failed attempt is never a pass."""
    gate = admission()
    live = gate._live()
    gate._private(live)
    require(gate._read(live / "budget") == grant)
    left, count, candidate = gate._balance(live, grant)
    expected = (gate.Balance(2, 0, 870, "new"), gate.Balance(1, 0, 750, candidate),
                gate.Balance(0, 0, 0, "complete"))
    require(candidate != "-" and count == completed and left == expected[completed])


def live_path() -> Path:
    """Resolve the operator from the real account even when the CLI is missing."""
    return Path(pwd.getpwuid(os.getuid()).pw_dir) / ".local/share/nevrotick/engine-ke-checkpoint"


def reserve(mode: str, token: str) -> Path:
    """Consume the fixed live launch before setup. Even an empty reservation blocks restart."""
    if mode == "probe":
        packet = Path(tempfile.mkdtemp(prefix="nevrotick-ke-probe.", dir="/tmp"))
        grant = "probe"
    else:
        require(mode == "run")
        live = live_path()
        item = live.lstat()
        require(live.resolve() == live and stat.S_ISDIR(item.st_mode)
                and item.st_uid == os.getuid() and stat.S_IMODE(item.st_mode) == 0o700)
        flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
        with os.fdopen(os.open(live / "budget", flags), "rb") as stream:
            item = os.fstat(stream.fileno())
            require(stat.S_ISREG(item.st_mode) and item.st_uid == os.getuid() and item.st_nlink == 1
                    and stat.S_IMODE(item.st_mode) == 0o600)
            raw = stream.read(128)
        require(re.fullmatch(GRANT.encode() + b"\n", raw))
        grant = raw[:-1].decode("ascii")
        packet = live.with_name(live.name + "-supervisor")
        packet.mkdir(mode=0o700)
        parent = os.open(packet.parent, os.O_DIRECTORY | os.O_RDONLY | os.O_NOFOLLOW)
        try:
            os.fsync(parent)
        finally:
            os.close(parent)
        require(live == admission()._live())
    record(packet, "reservation", token + " " + grant)
    if mode == "run":
        check_ledger(grant, 0)
    return packet


def authorization(packet: Path, mode: str, token: str) -> str:
    """Keep both sides of this service tied to one reservation and purpose."""
    gate = admission()
    gate._private(packet)
    identity, _, grant = gate._read(packet / "reservation").partition(" ")
    require(identity == token and re.fullmatch(r"[0-9a-f]{16}", identity))
    if mode == "probe":
        require(grant == "probe" and packet.parent == Path("/tmp"))
    else:
        live = gate._live()
        require(mode == "run" and packet == live.with_name(live.name + "-supervisor")
                and re.fullmatch(GRANT, grant))
    return grant


def environment() -> dict[str, str]:
    """Do not import Cargo overrides, scratch HOME or service-manager state into the worker."""
    return {"HOME": pwd.getpwuid(os.getuid()).pw_dir, "PATH": "/usr/bin:/bin", "LANG": "C.UTF-8"}


def confirmed(packet: Path, mode: str, token: str, invocation: str, phase: str) -> None:
    """Each phase needs its own confirmation. A lost owner cannot authorize the next action."""
    ready = packet / (phase + ".ready")
    failure = packet / "unit.guard-failure"
    deadline = time.monotonic() + 8
    while not ready.exists() and time.monotonic() < deadline:
        require(not os.path.lexists(failure))
        time.sleep(0.05)
    membership = Path("/proc/self/cgroup").read_text().strip()
    require(time.monotonic() < deadline and re.fullmatch(r"[0-9a-f]{32}", invocation)
            and membership.startswith("0::/user.slice/") and membership.endswith(f"/nv-ke-{token}.service"))
    budget = 20 if mode == "probe" else 890
    require(admission()._read(ready) == f"{invocation} {membership[3:]} {os.getpid()} {budget}"
            and not os.path.lexists(failure))


def enter(packet: Path, mode: str, token: str) -> None:
    """Observe the same service on both sides of preflight, including in the inert probe."""
    grant = authorization(packet, mode, token)
    invocation = os.environ.get("INVOCATION_ID", "")
    os.environ.clear()
    os.environ.update(environment())
    confirmed(packet, mode, token, invocation, "unit")
    worker = runpy.run_path(str(ROOT / "scripts/engine_checkpoint.py"))
    for count, action in enumerate(("preflight", "run"), 1):
        if count == 2:
            require(not os.path.lexists(packet / "run.ready"))
            record(packet, "requesting", invocation)
            (packet / "requesting").rename(packet / "request-run")
            confirmed(packet, mode, token, invocation, "run")
        worker["_supervised"]()
        record(packet, "entered" if count == 1 else "confirmed-run", invocation)
        if mode == "probe":
            continue
        if count == 1:
            check_ledger(grant, 0)
        require(authorization(packet, mode, token) == grant)
        require(not os.path.lexists(packet / "unit.guard-failure"))
        subprocess.run([PYTHON, "-IB", str(CLI), action], cwd=ROOT, env=environment(),
                       stdin=subprocess.DEVNULL, check=True)
        check_ledger(grant, count)


def _expired(_signum: int, _frame: object) -> None:
    """Interrupt stalled setup or readback without loading the worker before reservation."""
    raise TimeoutError("checkpoint supervision deadline")


def supervise(mode: str) -> None:
    """Charge setup, the service, retirement and publication to one monotonic deadline."""
    limit = TOTAL_SECONDS if mode == "run" else 75
    deadline = time.monotonic() + limit
    previous = signal.signal(signal.SIGALRM, _expired)
    try:
        signal.setitimer(signal.ITIMER_REAL, limit)
        _supervise(mode, deadline)
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, previous)


def _supervise(mode: str, deadline: float) -> None:
    """Allow the original shell to stop its own invocation before the outer guard expires."""
    token = secrets.token_hex(8)
    packet = reserve(mode, token)
    gate = admission()
    print(f"supervision={packet}", flush=True)
    grant = authorization(packet, mode, token)
    runtime = f"/run/user/{os.getuid()}"
    env = environment() | {"XDG_RUNTIME_DIR": runtime, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={runtime}/bus"}
    remaining = deadline - time.monotonic()
    operating = remaining - RETIREMENT_SECONDS
    require(operating >= (890 if mode == "run" else 20))
    # TERM goes to the shell. Its trap verifies the invocation before a
    # stop, waits for the client and records unresolved retirement on loss.
    subprocess.run(["/usr/bin/timeout", "--foreground", "--kill-after=35s", f"{operating:.6f}s",
                    "/usr/bin/bash", "--noprofile", "--norc", str(OWNER), mode, str(packet), token],
                   cwd=ROOT, env=env, stdin=subprocess.DEVNULL, timeout=remaining, check=True)
    require(time.monotonic() < deadline)
    require(authorization(packet, mode, token) == grant and not os.path.lexists(packet / "unit.guard-failure"))
    invocation = gate._read(packet / "unit.invocation")
    group = gate._read(packet / "unit.cgroup")
    require(re.fullmatch(r"[0-9a-f]{32}", invocation) and gate._read(packet / "entered") == invocation
            and group.endswith(f"/nv-ke-{token}.service")
            and gate._read(packet / "unit.retired") == f"/sys/fs/cgroup{group} absent; invocation {invocation}"
            and not os.path.lexists("/sys/fs/cgroup" + group)
            and gate._read(packet / "confirmed-run") == invocation)
    if mode == "run":
        check_ledger(grant, 2)
    require(time.monotonic() < deadline)
    try:
        record(packet, "result", mode + " retired " + invocation)
        require(time.monotonic() < deadline)
    except (OSError, ValueError):
        # Preserve a partial or late write for inspection without allowing
        # the usual success path to consume it.
        if (packet / "result").is_file():
            (packet / "result").rename(packet / "incomplete-result")
        raise
    print(f"{mode} complete and retired")


if __name__ == "__main__":
    os.umask(0o077)
    try:
        require(sys.flags.isolated and sys.flags.dont_write_bytecode and __debug__)
        if len(sys.argv) == 2 and sys.argv[1] in ("probe", "run"):
            supervise(sys.argv[1])
        elif len(sys.argv) == 5 and sys.argv[1] == "--inside":
            enter(Path(sys.argv[3]), sys.argv[2], sys.argv[4])
        else:
            sys.exit("usage: supervise-engine-checkpoint.py probe|run")
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        sys.exit(f"supervision incomplete ({type(error).__name__}); retain the original reservation and logs")
