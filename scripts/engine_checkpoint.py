"""Offline setup and ordinary GNU KE checks for verify-engine-checkpoint.py.

Only the funded parent calls verify(). As a sandbox child this file lists
reader identities or exercises a single fixed Python reader group.
"""
from __future__ import annotations

import contextlib
import fcntl
import hashlib
import importlib.util
import json
import os
from pathlib import Path, PurePosixPath
import pwd
import re
import resource
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import unittest
from typing import BinaryIO, Callable, Iterator

ROOT = Path(__file__).resolve().parents[1]
SCRATCH = Path("/dev/shm")
COMPILER_OWNER = "resume-20261220-post-publication.gLCUXH1J"
# C233 archive, C424 canonical vendor map and C560 independent selections.
SNAPSHOT = "33fddf77f0b6d01a52ef6fac698ef25279f8e540678e96294c402f735cd15321"
VENDOR = "4da33026dea6ec558d05fce5e32fccf24f695552c2ffecce0ca30ae79bfd8b55"
ZSTD = "5e7c73ad12dd7bac38a3aed9d803bf2c8be332e5b660bd394c855b830b30a902"
GNU = "b4788da1df6d4063cc973b8f819c62354d99de316992e547d363c523b96d5101"
READERS = "fe9163f13144ababeed9a410a3909670df20be8f52654b743fc5cd4b5bad02cc"
GROUPS = {
    "unit-test_engine_native": "test_engine_native",
    "unit-test_engine_ke_dependency_profile": "test_engine_ke_dependency_profile",
    "unit-test_verifye": "test_verify.ExecutionAccountingTests",
    "analysis-test_engine_1": "scripts.tests.test_verify_engine_analysis.EngineKeAnalysisRoleTests",
    "analysis-test_engine_2": "scripts.tests.test_verify_engine_analysis.EngineSourcePolicyAnalysisRoleTests",
    "analysis-test_verify_time_domain_analysis": "scripts.tests.test_verify_time_domain_analysis",
    "analysis-test_portable_analysis": "scripts.tests.test_portable_analysis",
}


class ReaderResult(unittest.TestResult):
    """Record actual unittest events, independently of verbose descriptions and totals."""

    def __init__(self) -> None:
        """Let unittest capture per-case fixture output and attach it to failures only."""
        super().__init__()
        self.buffer = True
        self.events: list[tuple[str, str]] = []

    def startTest(self, test: unittest.TestCase) -> None:
        """Record the ID entering a case before any outcome."""
        super().startTest(test)
        self.events.append(("start", test.id()))

    def addSuccess(self, test: unittest.TestCase) -> None:
        """Accept only unittest's explicit success event for a case."""
        super().addSuccess(test)
        self.events.append(("pass", test.id()))

    def stopTest(self, test: unittest.TestCase) -> None:
        """Record completion after unittest has restored the output streams."""
        super().stopTest(test)
        self.events.append(("stop", test.id()))

    def completed(self, names: list[str]) -> list[str]:
        """Refuse partial, reordered-within-case or nonpassing results, even on exit zero."""
        passed = [name for event, name in self.events if event == "pass"]
        if (not names or len(set(names)) != len(names) or self.testsRun != len(names)
                or self.shouldStop or not self.wasSuccessful() or self.skipped or self.expectedFailures
                or sorted(passed) != names
                or self.events != [(event, name) for name in passed for event in ("start", "pass", "stop")]):
            raise ValueError("incomplete reader execution")
        return sorted(passed)


def reader_child(args: list[str]) -> None:
    """List the frozen suites or run one group after checking discovery in this process."""
    if args and (len(args) != 2 or args[0] != "--reader" or args[1] not in GROUPS):
        raise SystemExit("unknown reader selection")

    def names(suite: unittest.TestSuite) -> Iterator[str]:
        for test in suite:
            if isinstance(test, unittest.TestSuite):
                yield from names(test)
            else:
                yield test.id()

    sys.path[:0] = [str(ROOT), str(ROOT / "scripts/tests")]
    loader = unittest.TestLoader()
    suites = {key: loader.loadTestsFromName(selector) for key, selector in GROUPS.items()}
    roster = {key: sorted(names(suite)) for key, suite in suites.items()}
    listing = json.dumps(roster, sort_keys=True, separators=(",", ":"))
    if loader.errors or hashlib.sha256(listing.encode()).hexdigest() != READERS:
        raise SystemExit("reader discovery failed")
    if not args:
        print(listing)
        return
    key = args[1]
    result = ReaderResult()
    suites[key].run(result)
    for case, detail in (result.errors + result.failures)[:3]:
        print(case.id(), detail[-1500:], file=sys.stderr)
    passed = result.completed(roster[key])
    print("passed", json.dumps({key: passed}, separators=(",", ":")))


if __name__ == "__main__":
    reader_child(sys.argv[1:])
    sys.exit(0)


SPEC = importlib.util.spec_from_file_location("service_qualification", ROOT / "tools/windows-service-fixture/qualification.py")
Q = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(Q)
C = Q.C
P = C.PRODUCT
A = C.PREPARE
require = Q.require


def inputs(path: Path) -> tuple[Path, list[Path]]:
    """Accept only explicit external regular inputs. No discovery or filename-based package selection."""
    obj = C.read_analysis_json(path, maximum=16_384)
    require(set(obj) == {"snapshot", "crates"} and type(obj["crates"]) is list
            and len(obj["crates"]) == 8, "input inventory")
    paths = []
    for raw in [obj["snapshot"], *obj["crates"]]:
        require(type(raw) is str and 0 < len(raw) <= 1024, "input name")
        item = Path(raw)
        require(item.is_absolute() and str(item) == raw and not item.is_relative_to(ROOT)
                and item.is_file() and item.resolve(strict=True) == item and item not in paths, "external input")
        paths.append(item)
    return paths[0], paths[1:]


@contextlib.contextmanager
def locks(snapshot: Path) -> Iterator[Callable[[], None]]:
    """Hold the original compiler and service writer objects together. Never create a substitute."""
    chain = snapshot.parent.parent
    require(chain == Q.CACHE.parent / COMPILER_OWNER
            and snapshot.name == "vendor.tar.zst", "compiler lock owner")
    owners = (chain / "current-compiler-serial.lock", Q.CACHE / "writer.lock")
    with contextlib.ExitStack() as stack:
        held = []
        for path in owners:
            require(path.resolve(strict=True) == path, "lock path")
            fd = os.open(path, os.O_RDWR | os.O_NOFOLLOW | os.O_NONBLOCK)
            stack.callback(os.close, fd)
            item = os.fstat(fd)
            require(stat.S_ISREG(item.st_mode) and item.st_uid == os.getuid()
                    and item.st_nlink == 1 and stat.S_IMODE(item.st_mode) == 0o600, "lock identity")
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            held.append((path, item))

        def confirm() -> None:
            """Refuse to use a detached lock after acquiring the two original objects."""
            require(all(os.path.samestat(p.lstat(), i) for p, i in held), "lock replacement")

        confirm()
        yield confirm
        confirm()


class UnconfirmedRetirement(Q.Incomplete):
    """The command owner could not establish completion. Preserve its original workspace."""


@contextlib.contextmanager
def workspace(slot: Path) -> Iterator[Path]:
    """One allocation supplies the launch and retirement paths. Leave ambiguous resources charged."""
    marker = slot / "active"
    with marker.open("x") as stream:
        root = Path(tempfile.mkdtemp(prefix="nevrotick-ke.", dir=SCRATCH))
        original = root.lstat()
        print(root, original.st_dev, original.st_ino, file=stream)
    release = True
    try:
        yield root
    except UnconfirmedRetirement:
        # A lost running marker cannot override the runner's actual disposition.
        release = False
        raise
    finally:
        if release:
            require(not os.path.lexists(slot / "running"), "worker retirement unconfirmed")
            require(shutil.rmtree.avoids_symlink_attacks and os.path.samestat(original, root.lstat()),
                    "lost scratch ownership")
            shutil.rmtree(root)
            require(not os.path.lexists(root), "scratch retirement")
            marker.unlink()


def _store(directory: Path, relative: str, data: bytes) -> None:
    """Create exactly one validated package member below the fresh private directory."""
    target = directory / relative
    target.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    with target.open("xb") as stream:
        stream.write(data)
    target.chmod(0o400)


class _Expansion:
    """Bound all zstd output, including hidden TAR headers, padding and trailing data."""

    def __init__(self, stream: BinaryIO) -> None:
        self.stream = stream
        self.remaining = 1280 * 1024**2

    def read(self, size: int) -> bytes:
        """Allow bounded forward-only reads and probe one byte past the ceiling."""
        require(0 < size <= 1024**2, "snapshot read size")
        data = self.stream.read(min(self.remaining + 1, size))
        self.remaining -= len(data)
        require(self.remaining >= 0, "snapshot expansion")
        return data


def _base(raw: _Expansion, dest: Path, packages: set[str]) -> set[str]:
    """Recover only selected directories from the already authenticated, bounded zstd payload."""
    seen: set[str] = set()
    total = 0
    with tarfile.open(fileobj=raw, mode="r|") as archive:
        for count, member in enumerate(archive, 1):
            path = PurePosixPath(member.name)
            require(count <= P.MAX_VENDOR_ENTRIES and len(member.name.encode()) <= P.MAX_VENDOR_PATH_BYTES
                    and path.parts and path.parts[0] == "current-vendor" and ".." not in path.parts
                    and "\\" not in member.name and str(path) == member.name, "snapshot member")
            if member.isdir():
                require(member.size == 0, "snapshot directory size")
                continue
            total += member.size
            require(len(path.parts) >= 3 and member.isreg() and not member.issparse()
                    and 0 <= member.size <= P.MAX_VENDOR_FILE_BYTES
                    and total <= P.MAX_VENDOR_TOTAL_BYTES, "snapshot file bounds")
            if path.parts[1] not in packages:
                continue
            seen.add(path.parts[1])
            with archive.extractfile(member) as stream:
                data = stream.read(member.size + 1)
            require(len(data) == member.size, "short snapshot file")
            _store(dest, str(path.relative_to("current-vendor")), data)
    return seen


def restore(dest: Path, snapshot: Path, crates: list[Path], policy: dict) -> str:
    """Reconstruct a private vendor and require independent product and file-map admission."""
    packages = {item["name"] + "-" + item["version"]: item for item in A.acquisition_records(policy)}
    blob = C.ANALYSIS.read_once(snapshot, maximum=96 * 1024**2)
    require(A.sha(blob) == SNAPSHOT and P.sha256(Path("/usr/bin/zstd")) == ZSTD, "snapshot identity")
    dest.mkdir(mode=0o700)
    # The compressed input fits the worker's 256 MiB file ceiling. The TAR does not.
    with tempfile.TemporaryFile(dir=dest.parent) as source:
        source.write(blob)
        source.seek(0)
        with subprocess.Popen(["/usr/bin/prlimit", "--cpu=30", "--", "/usr/bin/zstd", "-qdc", "--long=27"],
                              stdin=source, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, env={}) as child:
            try:
                raw = _Expansion(child.stdout)
                present = _base(raw, dest, set(packages))
                while raw.read(1024**2):
                    pass
                require(child.wait(timeout=5) == 0, "zstd failure")
            finally:
                if child.poll() is None:
                    child.kill()
    missing = {item["checksum"]: (label, item) for label, item in packages.items() if label not in present}
    require(len(missing) == len(crates) == len(packages) - len(present), "archive gap")
    expanded = 0
    for path in crates:
        data = C.read_analysis_bytes(path, maximum=A.MAX_ARCHIVE)
        pin = A.sha(data)
        require(pin in missing, "unexpected or repeated crate")
        label, record = missing.pop(pin)
        files = A.archive_files(data, record)
        expanded += sum(map(len, files.values()))
        require(expanded <= A.MAX_TOTAL_EXPANDED, "aggregate crate expansion")
        for name, contents in files.items():
            _store(dest / label, name, contents)
        checksums = {"package": pin, "files": {k: A.sha(v) for k, v in files.items()}}
        _store(dest / label, ".cargo-checksum.json", json.dumps(checksums, sort_keys=True).encode())
    identities = P.admit_vendor(dest, policy)
    require(not missing and Q.canonical(identities) == VENDOR, "vendor readback")
    print(f"vendor packages={len(packages)} crates={len(crates)} files={len(identities)}", flush=True)
    return VENDOR


def gnu_cases(text: str, listing: bool) -> dict[str, list[str]]:
    """Read every complete target block, including empty targets, without trusting totals alone."""
    blocks = re.split(r"(?m)^ +Running ", text)
    require("Finished " in blocks[0] and "warning:" not in text and not re.search(r"(?m)^error\b", text),
            "unsuccessful GNU command")
    result = {}
    for block in blocks[1:]:
        title, _, body = block.partition("\n")
        header = re.fullmatch(r"(?:unittests )?([\w./-]+) \(/work/target/debug/[^()\n]+\)", title)
        require(header and header[1] not in result, "missing or duplicate GNU binary")
        lines = [line for line in body.splitlines() if line]
        require(lines, "empty GNU block")
        if listing:
            summary = re.fullmatch(r"([0-9]+) tests?, 0 benchmarks?", lines.pop())
            pattern = r"([\w:]+): test"
        else:
            summary = re.fullmatch(r"test result: ok\. ([0-9]+) passed; 0 failed; 0 ignored; "
                                   r"0 measured; 0 filtered out; finished in [0-9.]+s", lines.pop())
            require(lines and summary and lines.pop(0) == f"running {summary[1]} "
                    + ("test" if summary[1] == "1" else "tests"), "GNU count or status")
            pattern = r"test ([\w:]+) \.\.\. ok"
        names = []
        for line in lines:
            entry = re.fullmatch(pattern, line)
            require(entry, "unrecognized GNU case or nonpass")
            names.append(entry[1])
        require(summary and len(names) == len(set(names)) == int(summary[1]), "GNU summary")
        result[header[1]] = sorted(names)
    require(result and any(result.values()), "no GNU cases")
    return result


def require_roster(cases: dict[str, list[str]]) -> None:
    """Match all original identities, including the single exchange and managed probe."""
    require(len(cases) == 10 and sum(map(len, cases.values())) == 937
            and cases.get("tests/roughtime_verification.rs") == []
            and "adjustment_observation_tests::unconfirmed_send_has_its_own_diagnostic"
            in cases.get("src/bin/nevrotick-observe.rs", []) and Q.canonical(cases) == GNU,
            "GNU binary or case substitution")


def _commands() -> dict[str, list[str]]:
    """Keep offline selection and the live ordinary commands on one fixed feature profile."""
    # Preserve C560's CLI override above workspace configuration as well as CARGO_HOME.
    cargo = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
             "--config", 'source.reviewed.directory="/vendor"']
    selection = ["--frozen", "--offline", "--jobs", "4", "-p", "nevrotick-engine", "--features",
                 P.SLINT.EP1_FEATURE_ARGUMENT, "--lib", "--tests", "--"]
    reader = ["/usr/bin/python3.12", "-I", "-X", "dev", "-Werror", "-B", "scripts/engine_checkpoint.py"]
    return {
        "reader-list": reader,
        **{f"reader-{n}": [*reader, "--reader", key] for n, key in enumerate(GROUPS, 1)},
        "format": ["cargo", "fmt", "--all", "--", "--check"],
        "clippy": [*cargo, "clippy", *selection, "-D", "warnings"],
        "list": [*cargo, "test", *selection, "--list"],
        "test": [*cargo, "test", *selection, "--test-threads=1"],
    }


def _source() -> tuple[dict, dict[str, str]]:
    """Freeze both the reader imports and the inputs consumed only after test entry."""
    policy, identity = Q.source_identity()
    P.SLINT.profile_rows(policy, P.SLINT.EP1_PROFILE)
    extra = ("verify-engine-checkpoint", "engine_checkpoint", "verify-engine-analysis",
             "verify-time-domain-analysis", "verify-time-domain-windows-allocation", "verify-engine-native",
             "windows_pe", "tests/test_windows_pe", "tests/test_slint_dependency_profile", "tests/test_verify",
             "tests/test_engine_native", "tests/test_verify_engine_analysis", "tests/test_verify_time_domain_analysis",
             "tests/test_portable_analysis", "core-adaptive-contracts", "service_diagnostics_analysis")
    for filename in extra:
        key = f"scripts/{filename}.py"
        identity[key] = P.sha256(ROOT / key)
    identity.update(P.windows_ui_source_identity(ROOT))
    for key in (*C.product_recheck_source_inputs(policy), "tools/crypto-cng-lifecycle/Cargo.lock",
                "scripts/tests/fixtures/engine-facade-fault-v19.rs.txt", "tasks/s1.1-exchange-vectors.json",
                "policy/verification-manifest.toml", "policy/time-domain-fuzz.lock",
                "policy/time-domain-fuzz-target.rs", "policy/time-domain-fuzz-manifest.toml",
                "policy/dependency-notices/libfuzzer-sys-0.4.13-LLVM-LICENSE.txt"):
        identity[key] = P.sha256(ROOT / key)
    for name in ("engine", "engine-ke-association", "engine-source-policy", "service", "ntp-wire",
                 "time-core", "time-domain", "phase-step", "conditioned-fit", "conditioned-window", "window-variance"):
        key = f"policy/{name}-analysis.json"
        identity[key] = P.sha256(ROOT / key)
    fixtures = "scripts/tests/fixtures/phase-step-equivalences"
    identity.update({f"{fixtures}/{name}": pin for name, pin in P.inventory(ROOT / fixtures).items()})
    return policy, identity


def check_readers(selected: str, execute: Callable[[str], str] | None) -> None:
    """Authenticate discovery before decoding. Only distinct, exact group results count as execution."""
    require(selected.endswith("\n") and hashlib.sha256(selected[:-1].encode()).hexdigest() == READERS,
            "reader selection")
    roster = json.loads(selected)
    require(roster.keys() == GROUPS.keys() and len(roster) == 7 and sum(map(len, roster.values())) == 617,
            "reader groups")
    if execute is None:
        return
    for n, key in enumerate(GROUPS, 1):
        output = execute(f"reader-{n}")
        expected = json.dumps({key: roster[key]}, separators=(",", ":"))
        require(output == f"passed {expected}\n", "reader execution differs from discovery")


def _tools(toolchain: Path) -> dict[str, str]:
    """Use the shared compiler and OS helper admission without nextest or linker execution."""
    # The shared non-extension row hashes the seven compiler tools and five host helpers.
    tools = P.admit_tools(ROOT, toolchain, None, "windows")
    tools["zstd"] = P.sha256(Path("/usr/bin/zstd"))
    require(tools["zstd"] == ZSTD and tools["python3"] == P.sha256(Path(sys.executable).resolve()),
            "host tool mismatch")
    return tools


def _headroom() -> str | None:
    """Check the original local disk and memory reserves, including the actual writable backing."""
    if min(shutil.disk_usage(p).free for p in (ROOT, SCRATCH, "/mnt/wsl")) < 4 * 1024**3:
        return "DISK_RESERVE"
    if shutil.disk_usage(ROOT).free < 5 * 1024**3:
        return "SOURCE_RESERVE"
    available = re.search(r"(?m)^MemAvailable:\s+([0-9]+) kB$", Path("/proc/meminfo").read_text())
    if not available or int(available[1]) < 1_800_000:
        return "MEMORY_RESERVE"
    return None


def _supervised() -> None:
    """Live GNU work needs the external WSL owner and effective limits. Never start a service here."""
    membership = Path("/proc/self/cgroup").read_text().strip()
    require(re.fullmatch(r"0::/user\.slice/[\w./@-]+\.service", membership), "supervised worker required")
    group = Path("/sys/fs/cgroup") / membership[4:]
    limits = {"memory.max": "4294967296", "memory.swap.max": "0", "pids.max": "128", "cpu.max": "400000 100000"}
    require(all((group / key).read_text().strip() == value for key, value in limits.items())
            and os.sched_getaffinity(0) == set(range(4))
            and resource.getrlimit(resource.RLIMIT_FSIZE) == (268435456, 268435456),
            "worker resource controls")
    Q.check_core_dumps()


def _execute(slot: Path, label: str, argv: list[str], source: Path, limit: int, deadline: float,
             capture: Callable[[Path], Callable[[dict], None]] | None = None) -> str:
    """Release scratch only on confirmed command retirement. Keep nonzero exits and supervisor faults distinct."""
    output = slot / (label + ".json")
    # Register the obligation before dispatch. Even a lost marker or an
    # interruption after reap must leave the CLI charge unresolved.
    publish = capture(output) if capture is not None else None
    running = slot / "running"
    with running.open("x", encoding="ascii") as stream:
        print(label, file=stream)
    retired = False
    try:
        result = P.ENV.run(argv, cwd=source, timeout=limit, wall_deadline=deadline,
                           environment={"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8",
                                        "NEVROTICK_SYNTHETIC_CREDENTIAL": "not-a-real-credential"},
                           stdin=subprocess.DEVNULL, resource_guard=_headroom, max_output=8 * 1024**2)
        # The shared owner checks EOF, leader reap and group retirement before clearing failure.
        retired = result["failure"] is None and type(result["exit_code"]) is int and result["command"] == argv
        if retired:
            running.unlink()
        if publish is None:
            Q.write_new(output, result)
        else:
            publish(result)
        require(retired, "worker retirement unconfirmed")
    except Exception as error:
        if not retired:
            raise UnconfirmedRetirement("worker retirement unconfirmed") from error
        raise
    require(result["exit_code"] == 0 and type(result["output"]) is str, "worker failure")
    return result["output"]


def _wrap(toolchain: Path, work: Path, source: Path, vendor: Path, command: list[str]) -> list[str]:
    """Use the product namespace for the probe and the exact future launch."""
    args = P.sandbox(toolchain, work, source, vendor, command, None)
    cut = args.index("--")
    if command[0] == "/usr/bin/python3.12":
        # Readers independently admit the checkout. They must neither inherit
        # Cargo overrides nor write into the later build's config or target.
        mount = args.index("--bind")
        require(args[mount:mount + 3] == ["--bind", str(work), "/work"], "reader work mount")
        args[mount] = "--ro-bind"
        extra = ["--setenv", "HOME", "/tmp", "--setenv", "PATH", "/usr/bin:/bin"]
        for key in ("CARGO_HOME", "CARGO_TARGET_DIR", "CARGO_INCREMENTAL", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS"):
            extra.extend(["--unsetenv", key])
        return args[:cut] + extra + args[cut:]
    index = args.index("RUST_TEST_THREADS")
    require(args[index - 1:index + 2] == ["--setenv", "RUST_TEST_THREADS", "12"], "thread policy")
    args[index + 1] = "1"
    extra = ["--setenv", "CARGO_PROFILE_TEST_DEBUG", "0", "--setenv", "CARGO_PROFILE_DEV_DEBUG", "0"]
    return args[:cut] + extra + args[cut:]


def verify(slot: Path, action: str, expected: str, deadline: float, current: Callable[[], bool],
           capture: Callable[[Path], Callable[[dict], None]]) -> str:
    """Prepare once per funded invocation. A preflight has no Cargo dispatch path."""
    require(current() and action in {"preflight", "run"} and sys.flags.isolated and __debug__, "invocation mode")
    os.environ["PATH"] = "/usr/bin:/bin"
    Q.no_ambient_flags()
    core = Q.disable_core_dumps()
    if action == "run":
        _supervised()
    require(_headroom() is None and shutil.disk_usage(SCRATCH).free >= 5 * 1024**3, "setup headroom")
    snapshot, crates = inputs(slot.parent / "inputs.json")
    require(Path.home() == Path(pwd.getpwuid(os.getuid()).pw_dir), "owner home mismatch")
    channel = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    toolchain = Path.home() / ".rustup/toolchains" / f"{channel}-x86_64-unknown-linux-gnu"
    with locks(snapshot) as confirm, workspace(slot) as root:
        source, work, vendor = root / "source", root / "work", root / "vendor"
        print("checking source and tools", flush=True)
        policy, identity = _source()
        tools = _tools(toolchain)
        commands = _commands()
        binding = {"source": Q.canonical(identity), "tools": tools, "commands": commands, "core": core,
                   "vendor": VENDOR, "gnu": GNU, "readers": READERS}
        candidate = Q.canonical(binding)
        capture(slot / "candidate.json")(binding)
        require(expected == "-" or candidate == expected, "different candidate")
        for name in identity:
            destination = source / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        require(P.inventory(source) == identity, "source copy")
        print("restoring offline vendor", flush=True)
        restore(vendor, snapshot, crates, policy)
        for directory in ("fixture", "target", "cargo-home"):
            (work / directory).mkdir(parents=True)
        config = work / "cargo-home/config.toml"
        config.write_text('[source.crates-io]\nreplace-with = "reviewed"\n[source.reviewed]\ndirectory = "/vendor"\n')
        config_pin = P.sha256(config)

        def wrap(command: list[str]) -> list[str]:
            """Keep all probes and commands on the one owned allocation."""
            return _wrap(toolchain, work, source, vendor, command)

        def checked(label: str, argv: list[str], limit: int) -> str:
            """Preserve native failures before interpreting output. Never dispatch past the deadline."""
            confirm()
            Q.check_core_dumps()
            require(current() and _headroom() is None and time.monotonic() < deadline, "dispatch reserve")
            return _execute(slot, label, argv, source, limit, deadline, capture)

        def readback() -> None:
            """Invalidate changed owners, checkout, private snapshot, configuration, tools or vendor."""
            require(_source() == (policy, identity) and P.inventory(source) == identity
                    and P.sha256(config) == config_pin and _tools(toolchain) == tools
                    and Q.canonical(P.admit_vendor(vendor, policy)) == VENDOR, "input drift")

        print("checking sandbox and selectors", flush=True)
        prepared = {label: wrap(command) for label, command in commands.items()}
        capture(slot / "launch.json")(prepared)
        P.boundary_control(lambda label, cmd: checked(label, wrap(cmd), 12))
        probe = ("import os,resource,shutil; "
                 f"assert resource.getrlimit(resource.RLIMIT_CORE)==({core['limit_bytes']},)*2; "
                 "assert resource.getrlimit(resource.RLIMIT_FSIZE)==(268435456,)*2; "
                 "assert all(shutil.which(t)=='/toolchain/bin/'+t for t in "
                 "('cargo','cargo-fmt','rustfmt','cargo-clippy','clippy-driver','rustc','rustdoc')); "
                 "assert not os.statvfs('/work/target').f_flag & os.ST_NOEXEC; "
                 "assert os.access('/work/target',os.W_OK); "
                 "assert os.environ['RUST_TEST_THREADS']=='1'; print('LIMITS_OK')")
        require(checked("limits", wrap(["python3", "-c", probe]), 10) == "LIMITS_OK\n", "sandbox limits")
        selected = checked("reader-list", prepared["reader-list"], 25)
        check_readers(selected, None)
        print("readers selected=617 groups=7 executed=0", flush=True)
        readback()
        if action == "run":
            require(expected == candidate, "unapproved GNU input")

            def launch(label: str, limit: int) -> str:
                """Recheck the supervised candidate immediately before each funded command."""
                _supervised()
                require(P.sha256(config) == config_pin and prepared[label] == wrap(commands[label]), "command drift")
                return checked(label, prepared[label], limit)

            check_readers(selected, lambda label: launch(label, 90))
            print("readers passed=617 groups=7", flush=True)
            readback()
            for label, limit in (("format", 60), ("clippy", 170), ("list", 160), ("test", 278)):
                output = launch(label, limit)
                require("warning:" not in output and not re.search(r"(?m)^error\b", output), "GNU diagnostics")
                require(label == "format" or "Finished " in output, "incomplete GNU command")
                if label in ("list", "test"):
                    require_roster(gnu_cases(output, label == "list"))
                    readback()
        require(time.monotonic() < deadline, "cleanup reserve")
    return candidate
