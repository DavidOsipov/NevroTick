#!/usr/bin/env python3
"""Acquire a fresh public RustSec/index snapshot for a separate frozen check.

Runs only pinned cargo-deny/Cargo metadata acquisition. It builds no packages,
executes no proc macros and never silently refreshes during product verification.
"""

from __future__ import annotations

import argparse
import fcntl
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("advisory_environment", ROOT / "scripts/check-environment.py")
ENV = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ENV)
SNAPSHOT_SPEC = importlib.util.spec_from_file_location("advisory_snapshot", ROOT / "scripts/advisory_snapshot.py")
SNAPSHOT = importlib.util.module_from_spec(SNAPSHOT_SPEC)
SNAPSHOT_SPEC.loader.exec_module(SNAPSHOT)
REGISTRY_READER = ROOT / "scripts/dependency_cooldown.py"
NTS_KE_PEER_WORKSPACE = Path("tools/crypto-cng-lifecycle")
# Exact standalone inputs recorded by the Engine peer qualification owner.
NTS_KE_PEER_INPUTS = {
    "Cargo.lock": "9969ca7781fb872cfcf824435ebf349a084186267ca4ae8de96896ae066a97a3",
    "Cargo.toml": "e2eb4dfa6a2417dbf06d626a3dd9ec69a52e3e92154b0cc200b35d46d51a8f15",
    "deny.toml": "ec80998d7d8ec4a9c572a2b4511317a036371cc1d604c1bd59660de187a87db6",
}
NTS_KE_PEER_DURABLE_START_BYTES = 5 * 1024**3
NTS_KE_PEER_DURABLE_STOP_BYTES = 4 * 1024**3


def peer_inputs(workspace: Path) -> dict[str, str]:
    """Bind the fixed nested lock, manifest and advisory policy to regular bytes."""
    SNAPSHOT.regular_root(workspace)
    for directory in (workspace.parent, workspace):
        cargo_directory: Path = directory / ".cargo"
        if cargo_directory.is_symlink() or any(
            config.exists() or config.is_symlink()
            for config in (cargo_directory / "config", cargo_directory / "config.toml")
        ):
            raise ValueError("Nested Cargo configuration is outside the standalone peer scope")
    hashes: dict[str, str] = {
        name: SNAPSHOT.CUSTODY.digest(workspace / name, maximum=SNAPSHOT.MAX_RECEIPT_BYTES)
        for name in NTS_KE_PEER_INPUTS
    }
    if hashes != NTS_KE_PEER_INPUTS:
        changed: str = ", ".join(name for name in hashes if hashes[name] != NTS_KE_PEER_INPUTS[name])
        raise ValueError(f"Standalone peer input differs from the admitted bytes: {changed}")
    return hashes


def require_peer_index(workspace: Path, metadata: Path) -> dict[str, str]:
    """Bind every locked registry identity to its freshly acquired sparse record."""
    spec = importlib.util.spec_from_file_location("peer_registry_records", REGISTRY_READER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    lock: bytes = SNAPSHOT.CUSTODY.read_file(workspace / "Cargo.lock", maximum=SNAPSHOT.MAX_RECEIPT_BYTES)
    packages: list[dict[str, str]] = module.registry_records(lock)
    if not packages:
        raise ValueError("Standalone peer lock omitted its admitted registry records")
    records: list[dict] = module._publication(metadata, packages, SNAPSHOT)
    return {
        record["package"]["name"] + "@" + record["package"]["version"]: record["index_record_sha256"]
        for record in records
    }


def require_peer_durable_reserve(destinations: tuple[Path, Path], minimum: int) -> None:
    """Check both destination volumes before the next operation can publish data."""
    parents: set[Path] = {
        next(parent for parent in destination.parents if parent.is_dir())
        for destination in destinations
    }
    if any(shutil.disk_usage(parent).free < minimum for parent in parents):
        raise ValueError("Standalone peer metadata destination is below its durable reserve")


def inventory(directory: Path) -> dict[str, str]:
    """Record a bounded regular snapshot through the shared custody owner."""
    return SNAPSHOT.inventory(directory)


def main() -> int:
    """Create one new snapshot and receipt without replacing prior evidence."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cargo-home", type=Path, required=True)
    parser.add_argument("--acquisition-root", type=Path, required=True,
                        help="Existing private empty dedicated filesystem, at most 512 MiB and 16,384 inodes")
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--nts-ke-peer", action="store_true",
                        help="Refresh only the admitted standalone NTS-KE peer workspace")
    parser.add_argument("--deny", type=Path)
    parser.add_argument("--toolchain-dir", type=Path)
    args = parser.parse_args()
    quota_descriptor = None
    created_home = created_receipt = None
    accepted = False
    try:
        configuration: dict[str, str] = ENV.require_cargo_context(ROOT)
        workspace: Path = ROOT / NTS_KE_PEER_WORKSPACE if args.nts_ke_peer else ROOT
        standalone_inputs: dict[str, str] | None = peer_inputs(workspace) if args.nts_ke_peer else None
        policy = json.loads((ROOT / "policy/tool-manifest.json").read_text())
        deny = (args.deny or Path(shutil.which("cargo-deny") or "/missing-cargo-deny")).resolve(strict=True)
        deny_policy = next(item for item in policy["tools"] if item["name"] == "cargo-deny")
        ENV.require_admitted_binary(deny, deny_policy["binary_sha256"], "cargo-deny")
        if args.toolchain_dir:
            toolchain = args.toolchain_dir.resolve(strict=True)
        else:
            manager = Path(shutil.which("rustup") or "/missing-rustup").resolve(strict=True)
            ENV.require_admitted_binary(manager, policy["rust"]["rustup_linux_sha256"], "rustup")
            toolchain = Path(ENV.require_ok(ENV.run(
                [str(manager), "which", "--toolchain", policy["rust"]["channel"], "rustc"], cwd=ROOT))).parent.parent
        for name in ("rustc", "cargo"):
            ENV.require_admitted_binary(toolchain / "bin" / name, policy["rust"]["linux_binary_sha256"][name], name)
        output = args.receipt.expanduser().resolve()
        home = args.cargo_home.expanduser().resolve()
        quota = args.acquisition_root.expanduser().absolute()
        if output.exists() or output.is_relative_to(ROOT) or home.is_relative_to(ROOT) or home.exists():
            raise ValueError("Snapshot and receipt must be new external destinations")
        if (quota.is_relative_to(ROOT) or home.is_relative_to(quota) or output.is_relative_to(quota)
                or output.is_relative_to(home) or home.is_relative_to(output)):
            raise ValueError("Quota work, exported snapshot and receipt must have separate external custody")
        if standalone_inputs is not None:
            require_peer_durable_reserve((home, output), NTS_KE_PEER_DURABLE_START_BYTES)
        SNAPSHOT.regular_root(quota)
        quota_descriptor = os.open(quota, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
        fcntl.flock(quota_descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
        capacity = SNAPSHOT.quota_root(quota)
        if SNAPSHOT.stamp(os.fstat(quota_descriptor)) != SNAPSHOT.stamp(quota.lstat()):
            raise ValueError("Acquisition root changed before work admission")
        lockfile: Path = workspace / "Cargo.lock"
        lock: str = ENV.digest(lockfile) if standalone_inputs is None else standalone_inputs["Cargo.lock"]

        def require_original_inputs(stage: str) -> None:
            """Reject checkout, selected workspace or configuration drift before export."""
            if ENV.require_cargo_context(ROOT) != configuration:
                raise ValueError(f"Cargo configuration changed {stage}")
            if standalone_inputs is None:
                if ENV.digest(lockfile) != lock:
                    raise ValueError(f"Lockfile changed {stage}")
            else:
                peer_inputs(workspace)
                require_peer_durable_reserve((home, output), NTS_KE_PEER_DURABLE_STOP_BYTES)

        # cargo-deny's `fetch index` invokes `cargo fetch`, including source
        # downloads. Resolve only registry metadata, then fetch RustSec alone.
        planned = (
            ("registry-index", [str(toolchain / "bin/cargo"), "update", "--workspace", "--locked"]),
            ("advisory-database", [str(deny), "--locked", "fetch", "db"]),
        )
        commands = []
        with tempfile.TemporaryDirectory(prefix="advisory-", dir=quota) as folder:
            work = Path(folder)
            transient, temporary = work / "cargo-home", work / "tmp"
            transient.mkdir(mode=0o700)
            temporary.mkdir(mode=0o700)
            environment = {"PATH": f"{toolchain / 'bin'}:/usr/bin:/bin", "CARGO_HOME": str(transient),
                           "RUSTC": str(toolchain / "bin/rustc"), "LANG": "C.UTF-8", "TMPDIR": str(temporary)}
            if standalone_inputs is not None:
                anonymous: Path = work / "home"
                anonymous.mkdir(mode=0o700)
                environment.update(HOME=str(anonymous), XDG_CONFIG_HOME=str(anonymous))
            for stage, command in planned:
                require_original_inputs("before metadata acquisition stage")
                started = time.time()
                result = SNAPSHOT.run(command, cwd=workspace, environment=environment)
                commands.append({**result, "stage": stage, "started_unix": started,
                                 "finished_unix": time.time()})
                ENV.require_ok(result)
                require_original_inputs("during metadata acquisition")
                files = inventory(transient)
                if {"config", "config.toml"} & set(files):
                    raise ValueError("Metadata acquisition produced an unreviewed Cargo home configuration")
                if any(path.startswith(("registry/src/", "registry/cache/")) for path in files):
                    raise ValueError("Metadata acquisition produced a crate source or archive payload")
                if not any(path.startswith("registry/index/") for path in files):
                    raise ValueError("Acquisition omitted the registry index")
                if stage == "advisory-database" and not any(path.startswith("advisory-dbs/") for path in files):
                    raise ValueError("Acquisition omitted the RustSec database")
            registry_index: dict[str, str] | None = (
                require_peer_index(workspace, transient) if standalone_inputs is not None else None
            )
            home.mkdir(parents=True, mode=0o700)
            created_home = home.lstat()
            require_original_inputs("before metadata export")
            SNAPSHOT.export(transient, home, files)
            require_original_inputs("during metadata export")
        output.parent.mkdir(parents=True, exist_ok=True)
        record = {"schema_version": 1, "acquired_unix": commands[0]["started_unix"],
                  "completed_unix": commands[-1]["finished_unix"], "commands": commands,
                  "cargo_home": str(home),
                  "files": files, "lockfile_sha256": lock, "command": command,
                  "exit_code": result["exit_code"], "output": result["output"],
                  "tool_sha256": ENV.digest(deny),
                  "cargo_sha256": ENV.digest(toolchain / "bin/cargo"),
                  "cargo_configuration": {**configuration, "cwd": str(workspace)},
                  "acquisition_filesystem": capacity,
                  "scope": "Public metadata acquisition only; no graph selection, cooldown attestation or application/advisory check"}
        if standalone_inputs is not None:
            record["standalone_inputs"] = standalone_inputs
            record["standalone_registry_index"] = registry_index
        payload = json.dumps(record, indent=2).encode("utf-8")
        if len(payload) > SNAPSHOT.MAX_RECEIPT_BYTES:
            raise ValueError("Metadata receipt exceeds its byte bound")
        descriptor = os.open(output, os.O_CREAT | os.O_EXCL | os.O_WRONLY | os.O_NOFOLLOW, 0o600)
        created_receipt = os.fstat(descriptor)
        with os.fdopen(descriptor, "wb") as stream:
            stream.write(payload)
        require_original_inputs("during metadata export")
        accepted = True
        print(f"Acquired and recorded {len(files)} metadata files; run the frozen dependency row next.")
        return 0
    except (OSError, ValueError, RuntimeError, KeyError, StopIteration, subprocess.SubprocessError, ENV.Incomplete) as error:
        # Context-manager cleanup can fail after a fetch/validation refusal.
        # Preserve that first cause instead of replacing it with cleanup alone.
        if error.__context__ is not None:
            print(f"INCOMPLETE: earlier acquisition failure: {str(error.__context__)[:3000]}")
        print(f"INCOMPLETE: metadata acquisition: {error}")
        return 1
    finally:
        try:
            if not accepted:
                if created_receipt is not None and output.exists():
                    current = output.lstat()
                    if (current.st_dev, current.st_ino) == (created_receipt.st_dev, created_receipt.st_ino):
                        output.unlink()
                if created_home is not None and home.exists():
                    current = home.lstat()
                    if (current.st_dev, current.st_ino) == (created_home.st_dev, created_home.st_ino):
                        shutil.rmtree(home)
        finally:
            if quota_descriptor is not None:
                os.close(quota_descriptor)


if __name__ == "__main__":
    raise SystemExit(main())
