#!/usr/bin/env python3
"""Run the exact portable service producer and preserve its raw output in-repo.

Execution stays in the existing private persistent cache: Common's external-work
guard is unchanged. The archive records original paths; copied reports are never
rewritten. Full LLVM coverage targets and every profile are evidence. Only the
literal ordinary Cargo target caches below are omitted. No native/formal lane.
GPL-2.0-only.
"""
from __future__ import annotations

import sys

if sys.flags.optimize:
    raise SystemExit("Service analysis export refuses optimized Python.")

import argparse
import fcntl
import hashlib
import importlib.util
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import signal
import stat
import subprocess
import tempfile
import time
from importlib.machinery import ModuleSpec
from types import ModuleType
from typing import TYPE_CHECKING, NamedTuple

if TYPE_CHECKING:
    from service_journal_contracts import Binding

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
RECORDS = ROOT / "artifacts/windows-services/recovery-20261107-v1"
CACHE = Path.home() / ".local/share/nevrotick/service-verification-cache-20261107-v1"
PRODUCER = ROOT / "scripts/verify-service-analysis.py"
LANES = ("enumerate", "coverage", "mutation", "all", "contracts", "fuzz")
DISK_FLOOR = 2 * 1024 ** 3
MAX_FILE = 268435456  # Existing runtime's exact RLIMIT_FSIZE, including binaries.
MAX_ENTRIES = 200000
BOUND_FILES = ("scripts/run-service-analysis.py", "scripts/verify-service-analysis.py",
               "scripts/portable-analysis.py", "scripts/check-analysis.py",
               "scripts/analysis-runtime.py", "policy/service-analysis.json")
CODEC_BOUND_FILES = (*BOUND_FILES,
               "scripts/service_diagnostics_analysis.py", "policy/service-diagnostics-fuzz-manifest.toml",
               "policy/service-diagnostics-fuzz.lock", "policy/service-diagnostics-fuzz-target.rs",
               "scripts/tests/test_verify_service_analysis.py", "scripts/tests/test_portable_analysis.py",
               "policy/dependency-notices/libfuzzer-sys-0.4.13-LLVM-LICENSE.txt")
JOURNAL_METRIC_BOUND_FILES: tuple[str, ...] = (
    *BOUND_FILES, "policy/service-journal-analysis.json",
    "crates/windows-platform/src/clock_journal.rs",
    "crates/windows-platform/tests/clock_journal.rs",
    "crates/windows-platform/src/clock_journal/tests/private_cases.rs",
    "scripts/tests/test_verify_service_analysis.py",
    "scripts/tests/test_service_journal_metrics.py",
    "policy/verification-manifest.toml",
    "tasks/clock-journal-mutation-equivalences.md",
)
RULES = {
    "retain": ["work/target/llvm-cov-target/**", "**/*.profdata", "**/*.profraw",
               "all other regular producer files except the literal caches below"],
    "derived_only": ["work/target/** except retained LLVM target/profiles",
                     "work/tmp/cargo-mutants-<worker>.tmp/target/** except profiles"],
    "original_paths_rewritten": False,
}


def require(condition, message):
    """Refuse an incomplete observation without relying on Python assertions."""
    if not condition:
        raise ValueError(message)


def check_deadline(deadline: float | None, stage: str) -> None:
    """Keep the one original deadline, including the exact boundary instant."""
    if deadline is not None and time.monotonic() > deadline:
        raise TimeoutError(f"Shared wall deadline exhausted during {stage}.")


def file_digest(path: Path, deadline: float | None, stage: str) -> str:
    """Hash retained bytes with a deadline check at each bounded read."""
    check_deadline(deadline, stage)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(1024 * 1024):
            check_deadline(deadline, stage)
            digest.update(chunk)
    check_deadline(deadline, stage)
    return digest.hexdigest()


def identity(item: os.stat_result) -> tuple[int, ...]:
    """Capture attachment and byte-change metadata, allowing internal hardlinks."""
    return (item.st_dev, item.st_ino, item.st_mode, item.st_uid, item.st_gid,
            item.st_nlink, item.st_size, item.st_mtime_ns, item.st_ctime_ns)


def write_new(path, value):
    """Create a new raw record without replacing previous evidence."""
    with path.open("x", encoding="utf-8") as stream:
        json.dump(value, stream, indent=2, sort_keys=True)
        stream.write("\n")


def directory(path):
    """Require a canonical owned directory with no linked path component."""
    require(path.is_absolute() and path.resolve() == path, "Noncanonical directory: " + str(path))
    for parent in (path, *path.parents):
        require(not parent.is_symlink(), "Linked directory: " + str(parent))
    item = path.stat()
    require(stat.S_ISDIR(item.st_mode) and item.st_uid == os.geteuid(),
            "Directory is not owned: " + str(path))


def retained(relative):
    """Select evidence before applying the two literal regenerable-cache rules."""
    parts = PurePosixPath(relative).parts
    if relative.endswith((".profraw", ".profdata")):
        return True
    if parts[:3] == ("work", "target", "llvm-cov-target"):
        return True
    if parts[:2] == ("work", "target"):
        return False
    if (len(parts) >= 4 and parts[:2] == ("work", "tmp")
            and re.fullmatch(r"cargo-mutants-[A-Za-z0-9_.-]+\.tmp", parts[2])
            and parts[3] == "target"):
        return False
    return True


def inventory(origin: Path, deadline: float | None = None) -> dict[str, tuple[int, ...]]:
    """Snapshot the complete bounded tree, refusing special/linked entries."""
    check_deadline(deadline, "evidence inventory")
    directory(origin)
    result: dict[str, tuple[int, ...]] = {}
    pending: list[Path] = [origin]
    while pending:
        check_deadline(deadline, "evidence inventory")
        with os.scandir(pending.pop()) as entries:
            for entry in entries:
                check_deadline(deadline, "evidence inventory")
                path: Path = Path(entry.path)
                item: os.stat_result = entry.stat(follow_symlinks=False)
                require(item.st_uid == os.geteuid() and
                        (stat.S_ISREG(item.st_mode) or stat.S_ISDIR(item.st_mode)),
                        "Unowned, linked or special producer entry: " + str(path))
                relative: str = path.relative_to(origin).as_posix()
                result[relative] = identity(item)
                require(len(result) <= MAX_ENTRIES, "Producer tree exceeds entry bound.")
                if stat.S_ISDIR(item.st_mode):
                    pending.append(path)
    check_deadline(deadline, "evidence inventory")
    return result


def copy_regular(source, destination, expected, *, deadline: float | None = None):
    """Stream one bounded regular file through pinned nonlinked ancestors.

    Hardlinked Cargo executables become independent archive files; link count and
    inode custody remain recorded. All leaf and directory attachments are checked
    again after copying. The original producer output remains untouched.
    """
    descriptors, bindings = [], []
    flags = os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW | os.O_NONBLOCK
    try:
        check_deadline(deadline, "evidence copy")
        descriptors.append(os.open("/", flags | os.O_DIRECTORY))
        for component in source.parts[1:-1]:
            check_deadline(deadline, "evidence copy")
            parent = descriptors[-1]
            descriptor = os.open(component, flags | os.O_DIRECTORY, dir_fd=parent)
            descriptors.append(descriptor)
            bindings.append((parent, component, os.fstat(descriptor)))
        parent = descriptors[-1]
        descriptor = os.open(source.name, flags, dir_fd=parent)
        descriptors.append(descriptor)
        before = os.fstat(descriptor)
        require(identity(before) == expected and stat.S_ISREG(before.st_mode)
                and before.st_size <= MAX_FILE, "Producer file changed or exceeds byte bound: " + str(source))
        destination.parent.mkdir(parents=True, exist_ok=True)
        digest, size = hashlib.sha256(), 0
        with destination.open("xb") as stream:
            while chunk := os.read(descriptor, 1024 * 1024):
                check_deadline(deadline, "evidence copy")
                size += len(chunk)
                require(size <= MAX_FILE, "Producer file grew past byte bound.")
                digest.update(chunk)
                stream.write(chunk)
        after = os.fstat(descriptor)
        require(size == before.st_size and identity(after) == expected
                and identity(os.stat(source.name, dir_fd=parent, follow_symlinks=False)) == expected,
                "Producer file changed during export: " + str(source))
        for parent_fd, name, opened in bindings:
            attached = os.stat(name, dir_fd=parent_fd, follow_symlinks=False)
            require(stat.S_ISDIR(attached.st_mode) and
                    (attached.st_dev, attached.st_ino) == (opened.st_dev, opened.st_ino),
                    "Producer directory changed during export.")
        copied_hash: str = file_digest(destination, deadline, "evidence copy readback")
        require(copied_hash == digest.hexdigest(), "Archive bytes differ from producer bytes.")
        return {"source": str(source), "archive": str(destination), "bytes": size,
                "sha256": copied_hash, "source_stat": list(expected)}
    finally:
        for descriptor in reversed(descriptors):
            os.close(descriptor)


def export_tree(origin, archive, record, *, disk_floor=DISK_FLOOR, deadline: float | None = None):
    """Retain every selected file and a complete selection/byte hash ledger."""
    require(type(disk_floor) is int and disk_floor >= DISK_FLOOR,
            "Evidence export requires an integer disk floor at least the existing reserve.")
    before = inventory(origin, deadline)
    selected = {name: item for name, item in before.items()
                if stat.S_ISREG(item[2]) and retained(name)}
    required_bytes = sum(item[6] for item in selected.values())
    # Persist a complete planned ledger first; retain completed rows on any failure.
    write_new(record / "export-plan.json", {"rules": RULES, "origin": str(origin),
              "archive": str(archive), "inventory": {k: list(v) for k, v in before.items()},
              "selected": sorted(selected), "selected_bytes": required_bytes, "disk_floor_bytes": disk_floor})
    check_deadline(deadline, "export planning")
    require(shutil.disk_usage(RECORDS).free >= disk_floor + required_bytes,
            "Insufficient disk to export evidence while retaining the selected disk floor.")
    archive.mkdir(mode=0o700)
    for name, item in sorted(before.items()):
        if stat.S_ISDIR(item[2]) and retained(name):
            check_deadline(deadline, "evidence directory creation")
            (archive / name).mkdir(parents=True, exist_ok=True)
    copied = {}
    with (record / "export-progress.jsonl").open("x", encoding="utf-8") as progress:
        for name, expected in sorted(selected.items()):
            check_deadline(deadline, "evidence export")
            require(shutil.disk_usage(RECORDS).free >= disk_floor + expected[6],
                    "Disk headroom fell below the evidence export floor.")
            row = copy_regular(origin / name, archive / name, expected, deadline=deadline)
            copied[name] = row
            progress.write(json.dumps({"relative": name, **row}, sort_keys=True) + "\n")
            progress.flush()
    require(inventory(origin, deadline) == before, "Producer tree changed during complete export.")
    archived = inventory(archive, deadline)
    require({k for k, v in archived.items() if stat.S_ISREG(v[2])} == set(selected),
            "Archive inventory differs from selected producer files.")
    write_new(record / "export-map.json", {"complete": True, "rules": RULES,
              "files": copied, "excluded_files": sorted(k for k, v in before.items()
              if stat.S_ISREG(v[2]) and k not in selected), "bytes": required_bytes, "disk_floor_bytes": disk_floor})
    check_deadline(deadline, "export ledger")
    return copied


def index_identity():
    """Observe staging without changing it; each new invocation owns its epoch."""
    result = subprocess.run(["git", "rev-parse", "--git-path", "index"], cwd=ROOT,
                            env={"PATH": "/usr/bin:/bin", "GIT_OPTIONAL_LOCKS": "0"},
                            capture_output=True, text=True, check=True, timeout=10)
    path = Path(result.stdout.strip())
    if not path.is_absolute():
        path = ROOT / path
    return {"path": str(path), "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}


def journal_module(common: ModuleType) -> ModuleType:
    """Load the fixed journal registry for input and result admission only."""
    spec: ModuleSpec | None = importlib.util.spec_from_file_location(
        "service_journal_export", ROOT / "scripts/service_journal_contracts.py")
    if spec is None or spec.loader is None:
        raise ValueError("Journal compiler registry is unavailable.")
    module: ModuleType = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    module.bind(common, ROOT)
    return module


def bindings(common: ModuleType, role: str = "current") -> dict[str, str]:
    """Use the existing bounded custody reader for frontend/producer inputs."""
    if role == "journal-contracts":
        helper: ModuleType = journal_module(common)
        names: tuple[str, ...] = (helper.POLICY, *helper.BOUND_INPUTS)
    elif role == "journal-metrics":
        names = JOURNAL_METRIC_BOUND_FILES
    elif role == "current":
        policy = common.read_analysis_json(ROOT / "policy/service-analysis.json")
        names = CODEC_BOUND_FILES if policy.get("schema_version") == 7 else BOUND_FILES
    else:
        raise ValueError("Unknown service export role.")
    return {name: hashlib.sha256(common.read_analysis_bytes(ROOT / name, maximum=16 * 1024 * 1024)).hexdigest()
            for name in names}


def validate_role(role: str, lane: str, deadline: object, now: float) -> None:
    """Reject crossed roles or unbounded new recipes before archive effects.

    The original producer and Common own admission, per-stage/child limits and
    final custody. This check neither creates a binding nor admits execution.
    """
    require(type(role) is str and role in {"current", "journal-contracts", "journal-metrics"}
            and type(lane) is str and lane in LANES and type(now) is float,
            "Unknown service archive role or lane.")
    if role == "journal-contracts":
        require(lane == "contracts", "Journal role permits only compiler contracts.")
        require(type(deadline) is float and 0 < deadline - now <= 300,
                "Journal contracts retain the original remaining 300-second deadline.")
    elif role == "journal-metrics":
        require(lane in {"enumerate", "coverage", "mutation", "all"},
                "Journal metric role cannot borrow compiler or fuzz lanes.")
        require(type(deadline) is float and 0 < deadline - now <= 1800,
                "Journal metrics require the original remaining 1800-second deadline.")
    if lane in {"contracts", "fuzz"}:
        require(type(deadline) is float and 1 < deadline - now <= 3600,
                "Codec lanes require the original remaining shared wall deadline, at most one hour.")


class JournalSource(NamedTuple):
    """The independently frozen product identity and captured source closure."""
    candidate_sha256: str
    inventory: dict[str, str]


def freeze_journal_source(common: ModuleType, protected: dict[str, str]) -> JournalSource:
    """Reconcile the product and protected helper bytes before producer dispatch."""
    helper: ModuleType = journal_module(common)
    binding: Binding = helper.policy_binding(common.read_analysis_json(ROOT / helper.POLICY))
    product: dict[str, str]
    _, product = common.PRODUCT.admit_product(ROOT)
    helpers: dict[str, str] = {name: digest for name, digest in protected.items() if name != helper.POLICY}
    require(len(product) == binding["source_file_count"]
            and common.canonical_sha256(product) == binding["candidate_sha256"]
            and helpers == binding["inputs_sha256"]
            and all(product.get(name, digest) == digest for name, digest in protected.items()),
            "Journal product or protected inputs differ from the frozen policy.")
    return JournalSource(binding["candidate_sha256"], {**product, **protected})


def exported_hashes(exported: dict[str, dict], prefix: str) -> dict[str, str]:
    """Receive one complete archived file namespace from the checked export map."""
    return {name.removeprefix(prefix): row["sha256"]
            for name, row in exported.items() if name.startswith(prefix)}


def validate_journal_export(common: ModuleType, report: dict, exported: dict[str, dict], *,
                            source: JournalSource, archived_source: Path | None = None,
                            deadline: float | None = None) -> None:
    """Bind the final compiler result to the already hashed retained raw files."""
    require(report.get("journal_custody_finished") is True
            and report.get("contracts_qualification_passed") is True,
            "Journal compiler result lacks completed final custody.")
    admission: object = report.get("analysis_admission")
    readback: object = report.get("analysis_admission_after")
    require(isinstance(admission, dict) and isinstance(readback, dict)
            and admission.get("profile") == readback.get("profile") == "stable-core"
            and isinstance(admission.get("inventories"), list) and bool(admission["inventories"])
            and readback.get("inventories") == admission["inventories"]
            and readback.get("unchanged") is True,
            "Journal final tool custody differs from the original admission.")
    require(report.get("source_sha256") == source.inventory,
            "Journal producer source differs from the independent candidate freeze.")
    require(exported_hashes(exported, "work/source/") == source.inventory,
            "Archived journal source differs from the complete frozen inventory.")
    if archived_source is not None:
        archived: dict[str, tuple[int, ...]] = inventory(archived_source, deadline)
        archived_files: set[str] = {name for name, item in archived.items() if stat.S_ISREG(item[2])}
        require(archived_files == source.inventory.keys()
                and all(file_digest(archived_source / name, deadline, "archived journal source readback") == digest
                        for name, digest in source.inventory.items())
                and inventory(archived_source, deadline) == archived,
                "Archived journal source bytes or membership changed after export.")
    helper: ModuleType = journal_module(common)
    helper.validate_result(report, candidate_sha256=source.candidate_sha256, source=archived_source)
    check_deadline(deadline, "journal result validation")
    summary: dict = report["journal_contracts"]
    field: str
    prefix: str
    for field, prefix in (("contract_inputs_sha256", "work/contract-inputs/"),
                          ("immutable_dependencies_sha256", "work/contract-deps/")):
        expected: dict[str, str] = summary[field]
        actual: dict[str, str] = exported_hashes(exported, prefix)
        require(actual == expected, "Archived journal compiler inputs differ from the final result.")
    require(exported.get("work/contracts-legal/journal_legal", {}).get("sha256")
            == summary["legal_binary_sha256"],
            "Archived journal legal executable differs from the final result.")


def publish_verdict(record: Path, receipt: dict, deadline: float | None) -> None:
    """Publish a complete receipt and reject success if publication crosses the deadline."""
    destination: Path = record / "verification.json"
    if receipt["status"] == "passed" and deadline is not None:
        published: bool = False
        try:
            with tempfile.TemporaryDirectory(prefix=".verdict-", dir=record) as temporary:
                draft: Path = Path(temporary) / "verification.json"
                write_new(draft, receipt)
                check_deadline(deadline, "verdict publication")
                os.link(draft, destination, follow_symlinks=False)
                published = True
            check_deadline(deadline, "verdict publication")
            return
        except OSError as error:
            if published:
                destination.unlink()
            receipt["status"] = "incomplete"
            receipt["errors"].append(str(error))
            receipt["finished_ns"] = time.time_ns()
    write_new(destination, receipt)


def require_journal_invocation(report: dict, output: Path, vendor: Path) -> None:
    """Require the runtime coordinates owned by this frontend invocation."""
    context: object = report.get("journal_runtime_context")
    work: str = str(output / "work")
    require(isinstance(context, dict) and context.get("work") == work
            and report.get("work") == work and report.get("owned_output") == str(output)
            and context.get("vendor") == str(vendor),
            "Archived journal result belongs to a different producer invocation.")


def main(argv=None):
    """Invoke only the unchanged literal producer and archive successful or failed runs."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lane", required=True, choices=LANES)
    parser.add_argument("--role", choices=("current", "journal-contracts", "journal-metrics"), default="current")
    parser.add_argument("--label", required=True)
    parser.add_argument("--vendor-dir", required=True, type=Path)
    parser.add_argument("--deadline-monotonic", type=float)
    args = parser.parse_args(argv)
    deadline: float | None = args.deadline_monotonic
    validate_role(args.role, args.lane, deadline, time.monotonic())
    require(re.fullmatch(r"[a-z0-9][a-z0-9-]{0,63}", args.label), "Invalid fresh record label.")
    require(not any(key in {"RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_ENCODED_RUSTDOCFLAGS"}
                    or (key.startswith("CARGO_TARGET_") and key.endswith(("_RUSTFLAGS", "_RUSTDOCFLAGS")))
                    for key in os.environ), "Ambient compiler flag overrides are forbidden.")
    require(args.vendor_dir.is_absolute() and args.vendor_dir.resolve() == args.vendor_dir,
            "Select an explicit canonical vendor directory.")
    for path in (RECORDS, CACHE):
        path.mkdir(parents=True, exist_ok=True)
        directory(path)
    require(shutil.disk_usage(CACHE).free >= DISK_FLOOR, "Less than 2 GiB execution disk headroom.")
    writer = os.open(CACHE / "writer.lock", os.O_CREAT | os.O_RDWR | os.O_CLOEXEC | os.O_NOFOLLOW, 0o600)
    try:
        item = os.fstat(writer)
        require(stat.S_ISREG(item.st_mode) and item.st_uid == os.geteuid() and item.st_nlink == 1,
                "Writer lock is not an owned regular file.")
        fcntl.flock(writer, fcntl.LOCK_EX | fcntl.LOCK_NB)
        record, output = RECORDS / ("analysis-" + args.label), CACHE / ("analysis-" + args.label)
        require(not record.exists() and not output.exists(), "Label already owns records or execution output.")
        record.mkdir(mode=0o700)
        receipt = {"status": "incomplete", "qualification_passed": False, "lane": args.lane,
                   "record": str(record), "execution_output": str(output), "rules": RULES,
                   "started_ns": time.time_ns(), "native_execution": "NOTRUN", "formal_execution": "NOTRUN"}
        command = [sys.executable, "-B", str(PRODUCER), "--lane", args.lane,
                   "--output-dir", str(output), "--vendor-dir", str(args.vendor_dir)]
        if args.role != "current":
            command.extend(["--role", args.role])
        if args.deadline_monotonic is not None:
            command.extend(["--deadline-monotonic", str(args.deadline_monotonic)])
        receipt["command"] = command
        receipt["deadline_monotonic"] = args.deadline_monotonic
        write_new(record / "invocation.json", receipt)
        common, before, epoch, result = None, None, None, None
        journal_source: JournalSource | None = None
        errors = []
        try:
            spec = importlib.util.spec_from_file_location("service_export_common", ROOT / "scripts/portable-analysis.py")
            common = importlib.util.module_from_spec(spec)
            sys.modules[spec.name] = common
            spec.loader.exec_module(common)
            before, epoch = bindings(common, args.role), index_identity()
            receipt.update(input_hashes_before=before, index_before=epoch)
            admission: dict[str, object] = {"input_hashes": before, "index": epoch}
            if args.role == "journal-contracts":
                check_deadline(deadline, "journal source admission")
                journal_source = freeze_journal_source(common, before)
                admission.update(journal_candidate_sha256=journal_source.candidate_sha256,
                                 journal_source_sha256=journal_source.inventory)
            write_new(record / "admission.json", admission)
            with (record / "producer.stdout").open("xb") as stdout, (record / "producer.stderr").open("xb") as stderr:
                if args.deadline_monotonic is not None:
                    left = args.deadline_monotonic - time.monotonic()
                    require(left > 0, "Shared wall deadline exhausted before producer dispatch.")
                else:
                    left = None
                if left is None:
                    result = subprocess.run(command, cwd=ROOT, stdout=stdout, stderr=stderr, check=False)
                else:
                    # Own the entire new-lane producer tree through timeout and reap.
                    process = subprocess.Popen(command, cwd=ROOT, stdout=stdout, stderr=stderr, start_new_session=True)
                    try:
                        code = process.wait(timeout=left)
                        result = subprocess.CompletedProcess(command, code)
                    except subprocess.TimeoutExpired:
                        os.killpg(process.pid, signal.SIGKILL)
                        process.wait()
                        raise TimeoutError("Shared wall deadline exhausted; owned producer tree killed and reaped.")
            receipt["producer_exit_code"] = result.returncode
        except Exception as error:
            errors.append(type(error).__name__ + ": " + str(error))
        # Export partial/failed producer output even when frontend bookends fail.
        try:
            if before is not None:
                check_deadline(deadline, "frontend bookends")
                receipt["input_hashes_after"] = bindings(common, args.role)
                receipt["index_after"] = index_identity()
                receipt["frontend_bookends_passed"] = (receipt["input_hashes_after"] == before
                                                         and receipt["index_after"] == epoch)
                require(receipt["frontend_bookends_passed"], "Frontend input or index custody changed during producer job.")
                check_deadline(deadline, "frontend bookends")
        except Exception as error:
            errors.append(type(error).__name__ + ": " + str(error))
        try:
            if output.exists():
                exported = export_tree(output, record / "raw", record, deadline=deadline)
                check_deadline(deadline, "evidence export")
                receipt["export_complete"] = True
                receipt["exported_files"] = len(exported)
                report = common.read_analysis_json(record / "raw/verification.json")
                receipt["producer_status"] = report.get("status")
                receipt["producer_metrics_passed"] = report.get("metrics_passed")
                receipt["export_map_sha256"] = file_digest(record / "export-map.json", deadline, "export map readback")
                if args.role == "journal-contracts" and report.get("status") == "passed":
                    if journal_source is None:
                        raise ValueError("Journal export lacks its independent source freeze.")
                    require_journal_invocation(report, output, args.vendor_dir)
                    validate_journal_export(common, report, exported, source=journal_source,
                                            archived_source=record / "raw/work/source", deadline=deadline)
                check_deadline(deadline, "final validation")
                if (not errors and result is not None and result.returncode == 0
                        and report.get("status") == "passed" and receipt.get("frontend_bookends_passed")):
                    receipt["status"] = "passed"
        except Exception as error:
            errors.append(type(error).__name__ + ": " + str(error))
        receipt["errors"] = errors
        record_hashes: dict[str, str] = {}
        receipt["record_hashes"] = record_hashes
        try:
            check_deadline(deadline, "final evidence readback")
            for path in record.iterdir():
                if path.is_file():
                    record_hashes[path.name] = file_digest(path, deadline, "final evidence readback")
        except OSError as error:
            receipt["status"] = "incomplete"
            errors.append(type(error).__name__ + ": " + str(error))
        receipt["finished_ns"] = time.time_ns()
        publish_verdict(record, receipt, deadline)
        print(receipt["status"].upper() + ": " + str(record))
        return 0 if receipt["status"] == "passed" else 1
    finally:
        os.close(writer)


if __name__ == "__main__":
    raise SystemExit(main())
