#!/usr/bin/env python3
"""Prepare exact resource tools or project a verified hosted SDK inventory.

No package installer or package script is executed. The only data decoder is the
runner's fixed zstd executable, bounded before tar interpretation. Compilation
remains exclusively in the existing verify.py Windows row. This helper supplies
no native Windows, mitigation, signing or release qualification.
"""
from __future__ import annotations

import argparse
from dataclasses import dataclass, field
import hashlib
import importlib.util
from importlib.machinery import ModuleSpec
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import time

import namespace_retirement as retirement
from types import ModuleType
from typing import BinaryIO, Callable, Protocol, TypeVar, cast

ROOT: Path = Path(__file__).resolve().parents[2]
POLICY: Path = Path(__file__).with_name("windows-target-tools.json")
SUFFIXES: tuple[str, ...] = ("crt/lib/x86_64", "sdk/lib/um/x86_64", "sdk/lib/ucrt/x86_64")
MAX_PACKAGE: int = 40 * 1024 ** 2
MAX_EXPANDED: int = 160 * 1024 ** 2


class Readback(Protocol):
    """Existing readback implementation is independently challenged by SDK tests."""

    HOSTED: HostedInventory

    def check(self, profile: Path, receipt: Path) -> dict[str, object]: ...
    def read_at(self, directory: int, relative: str, maximum: int) -> bytes: ...
    def lock_owner(self, profile_descriptor: int) -> int: ...
    def decode_json(self, data: bytes) -> object: ...


class HostedInventory(Protocol):
    def inventory(self, root: Path, *, directory_fd: int) -> dict[str, dict[str, object]]: ...


class BoundedDownload(Protocol):
    def bounded_file_bytes(self, path: Path, maximum_bytes: int) -> bytes: ...
    def download_to_file(self, url: str, destination: Path, expected: str, *,
                         maximum_bytes: int, allowed_origins: tuple[str, ...],
                         timeout: int) -> dict[str, object]: ...


@dataclass(frozen=True)
class Member:
    path: str
    destination: str
    size: int
    sha256: str


@dataclass(frozen=True)
class Package:
    name: str
    url: str
    size: int
    sha256: str
    expanded: int
    member_count: int
    members: tuple[Member, ...]


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def load(path: Path, name: str) -> ModuleType:
    """Load only a fixed repository helper, never a path obtained from data."""
    spec: ModuleSpec | None = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise RuntimeError("Required repository admission primitive is unavailable")
    module: ModuleType = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def object_record(value: object, keys: set[str] | None = None) -> dict[str, object]:
    require(type(value) is dict, "Expected JSON object")
    record: dict[str, object] = cast(dict[str, object], value)
    require(all(type(key) is str for key in record), "Invalid JSON object key")
    require(keys is None or set(record) == keys, "Unexpected JSON fields")
    return record


def integer(value: object, maximum: int) -> int:
    require(type(value) is int, "Expected exact integer")
    number: int = cast(int, value)
    require(0 < number <= maximum, "Integer exceeds fixed budget")
    return number


def string(value: object) -> str:
    require(type(value) is str, "Expected text")
    return cast(str, value)


def digest(value: object) -> str:
    result: str = string(value)
    require(re.fullmatch(r"[0-9a-f]{64}", result) is not None, "Invalid SHA256")
    return result


def safe_relative(value: object) -> str:
    result: str = string(value)
    require(0 < len(result) <= 1024 and not result.startswith("/")
            and all(part not in ("", ".", "..") for part in result.split("/"))
            and "\\" not in result, "Invalid relative path")
    return result


def packages(value: object) -> tuple[Package, ...]:
    """Close raw policy into finite package/member records before any download."""
    policy: dict[str, object] = object_record(value, {
        "schema_version", "purpose", "origin", "apache_license", "packages",
        "required_host_sonames", "execution_qualification"})
    require(type(policy["schema_version"]) is int and policy["schema_version"] == 1
            and policy["purpose"] == "hosted-windows-target-resource-tools-only"
            and policy["origin"] == "https://apt.llvm.org", "Unadmitted tool policy")
    entries: object = policy["packages"]
    require(type(entries) is list and len(cast(list[object], entries)) == 2,
            "Expected exactly two selected packages")
    result: list[Package] = []
    destinations: set[str] = set()
    entry: object
    for entry in cast(list[object], entries):
        row: dict[str, object] = object_record(entry, {
            "name", "url", "bytes", "sha256", "expanded_bytes", "member_count", "members"})
        name: str = string(row["name"])
        url: str = string(row["url"])
        require(name in ("llvm-22", "libllvm22")
                and url.startswith("https://apt.llvm.org/noble/pool/main/l/llvm-toolchain-22/")
                and url.endswith("_amd64.deb") and "?" not in url and "#" not in url,
                "Unexpected package identity or origin")
        raw_members: object = row["members"]
        require(type(raw_members) is list and len(cast(list[object], raw_members)) == 2,
                "Expected executable/library and copyright member")
        selected: list[Member] = []
        raw: object
        for raw in cast(list[object], raw_members):
            item: dict[str, object] = object_record(raw, {"path", "destination", "bytes", "sha256"})
            path: str = string(item["path"])
            require(path.startswith("./"), "Unexpected archive member route")
            safe_relative(path[2:])
            destination: str = safe_relative(item["destination"])
            require(destination not in destinations, "Repeated tool destination")
            destinations.add(destination)
            selected.append(Member(path, destination, integer(item["bytes"], MAX_EXPANDED),
                                   digest(item["sha256"])))
        require(len({item.path for item in selected}) == 2, "Repeated selected archive member")
        result.append(Package(name, url, integer(row["bytes"], MAX_PACKAGE), digest(row["sha256"]),
                              integer(row["expanded_bytes"], MAX_EXPANDED),
                              integer(row["member_count"], 512), tuple(selected)))
    require({item.name for item in result} == {"llvm-22", "libllvm22"}
            and destinations == {"bin/llvm-rc", "lib/libLLVM.so.22.1",
                                 "notices/llvm-22-copyright", "notices/libllvm22-copyright"},
            "Resource-tool output inventory differs")
    return tuple(result)


def ar_payload(data: bytes) -> bytes:
    """Read a pinned Debian carrier as data; reject duplicate/trailing extents."""
    require(data.startswith(b"!<arch>\n") and len(data) <= MAX_PACKAGE, "Invalid ar carrier")
    offset: int = 8
    members: dict[str, bytes] = {}
    while offset < len(data):
        require(len(members) < 8 and offset + 60 <= len(data), "Invalid ar header extent")
        header: bytes = data[offset:offset + 60]
        require(header[58:] == b"`\n", "Invalid ar header terminator")
        name: str = header[:16].decode("ascii").rstrip(" / ")
        require(name in {"debian-binary", "control.tar.xz", "control.tar.zst", "data.tar.zst"}
                and name not in members, "Unexpected or repeated ar member")
        size_text: bytes = header[48:58].strip()
        require(size_text.isdigit(), "Invalid ar size")
        size: int = int(size_text)
        start: int = offset + 60
        end: int = start + size
        require(0 <= size <= MAX_PACKAGE and end <= len(data), "Invalid ar body extent")
        members[name] = data[start:end]
        offset = end + size % 2
        require(offset <= len(data) and (size % 2 == 0 or data[end:offset] == b"\n"), "Invalid ar padding")
    require(members.get("debian-binary") == b"2.0\n" and "data.tar.zst" in members
            and len(members) == 3, "Incomplete Debian carrier")
    return members["data.tar.zst"]


def selected_members(stream: BinaryIO, package: Package) -> dict[str, bytes]:
    """Walk every bounded tar header; copy only exact regular selected members."""
    expected: dict[str, Member] = {member.path: member for member in package.members}
    selected: dict[str, bytes] = {}
    count: int = 0
    expanded: int = 0
    archive: tarfile.TarFile
    item: tarfile.TarInfo
    with tarfile.open(fileobj=stream, mode="r:") as archive:
        for item in archive:
            count += 1
            require(count <= package.member_count, "Archive member count exceeds observation")
            require(type(item.size) is int and 0 <= item.size <= package.expanded,
                    "Archive member extent exceeds fixed budget")
            expanded += item.size
            require(expanded <= package.expanded, "Archive aggregate extent exceeds observation")
            if item.name not in expected:
                continue
            member: Member = expected[item.name]
            require(item.name not in selected and item.isfile() and not item.issparse()
                    and item.size == member.size, "Selected member type/size/multiplicity differs")
            reader: BinaryIO | None = archive.extractfile(item)
            require(reader is not None, "Selected member has no body")
            assert reader is not None
            with reader:
                body: bytes = reader.read(member.size + 1)
            require(len(body) == member.size and hashlib.sha256(body).hexdigest() == member.sha256,
                    "Selected member bytes differ")
            selected[item.name] = body
    require(count == package.member_count and expanded == package.expanded
            and set(selected) == set(expected), "Incomplete selected members")
    return selected


def fresh_file(path: Path, body: bytes, mode: int = 0o400) -> None:
    descriptor: int = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, mode)
    output: BinaryIO
    with os.fdopen(descriptor, "wb") as output:
        output.write(body)
        output.flush()
        os.fsync(output.fileno())


def private_output(path: Path) -> None:
    require(path.is_absolute() and path.parent.resolve(strict=True) == path.parent
            and not path.is_relative_to(ROOT), "Output must be canonical and outside checkout")
    path.mkdir(mode=0o700)
    info: os.stat_result = path.lstat()
    require(stat.S_ISDIR(info.st_mode) and info.st_uid == os.geteuid()
            and stat.S_IMODE(info.st_mode) == 0o700, "Output custody differs")


def acquire_tools(destination: Path) -> dict[str, object]:
    """Bound download, decode and fixed member publication; never install packages."""
    require(sys.platform == "linux" and os.getuid() == os.geteuid() != 0, "Ordinary Linux runner required")
    bounded: BoundedDownload = cast(BoundedDownload, load(ROOT / "scripts/bounded_download.py", "target_bounded"))
    readback: Readback = cast(Readback, load(Path(__file__).with_name("check_xwin_hosted_receipt.py"), "target_readback"))
    admitted_policy: bytes = bounded.bounded_file_bytes(POLICY, 65536)
    policy: dict[str, object] = object_record(readback.decode_json(admitted_policy))
    selected_packages: tuple[Package, ...] = packages(policy)
    license_row: dict[str, object] = object_record(policy["apache_license"], {"path", "bytes", "sha256"})
    require(license_row["path"] == "/usr/share/common-licenses/Apache-2.0", "Apache license route differs")
    license_size: int = integer(license_row["bytes"], 65536)
    license_bytes: bytes = bounded.bounded_file_bytes(Path(string(license_row["path"])), license_size)
    require(len(license_bytes) == license_size
            and hashlib.sha256(license_bytes).hexdigest() == digest(license_row["sha256"]), "Apache license differs")
    require(destination.is_absolute() and destination.parent.resolve(strict=True) == destination.parent
            and not destination.is_relative_to(ROOT) and not destination.exists()
            and not destination.is_symlink(), "Tool destination must be new, canonical and external")
    staging: Path = Path(tempfile.mkdtemp(prefix=".windows-tools-", dir=destination.parent))
    identity: os.stat_result = staging.lstat()
    try:
        prepare_tool_tree(staging, bounded, selected_packages, license_bytes)
        subprocess.run(["/usr/bin/mv", "--no-clobber", "--no-target-directory", "--", str(staging), str(destination)],
                       timeout=5, check=True, env={"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8"})
        observed: os.stat_result = destination.lstat()
        require(not staging.exists() and (observed.st_dev, observed.st_ino) == (identity.st_dev, identity.st_ino),
                "Tool publication did not move the complete owned tree")
    except BaseException as primary:
        # Keep unpublished data for the parent lifecycle owner. Recursive
        # retirement here would precede the outer init's physical ACK/reap.
        primary.add_note("Unpublished tool staging retained for acknowledged parent cleanup")
        raise
    return {"status": "RESOURCE_TOOL_BYTES_PREPARED", "tool_policy_sha256": hashlib.sha256(admitted_policy).hexdigest(),
            "resource_compiler": str(destination / "bin/llvm-rc"), "downloaded_elf_execution": False}


def prepare_tool_tree(destination: Path, bounded: BoundedDownload, selected_packages: tuple[Package, ...],
                      license_bytes: bytes) -> None:
    """Populate only an unpublished caller-owned staging directory."""
    name: str
    for name in ("archives", "bin", "lib", "notices"):
        (destination / name).mkdir(mode=0o700)
    package: Package
    output: BinaryIO
    stream: BinaryIO
    member: Member
    for package in selected_packages:
        archive_path: Path = destination / "archives" / (package.name + ".deb")
        bounded.download_to_file(package.url, archive_path, package.sha256,
                                 maximum_bytes=package.size, allowed_origins=("https://apt.llvm.org",), timeout=120)
        data: bytes = bounded.bounded_file_bytes(archive_path, package.size)
        require(len(data) == package.size and hashlib.sha256(data).hexdigest() == package.sha256,
                "Pinned package size or digest differs")
        compressed: bytes = ar_payload(data)
        expanded_path: Path = destination / "archives" / (package.name + ".tar")
        with expanded_path.open("xb") as output:
            # Fixed OS data decoder; fsize bounds writes before tar interpretation.
            outcome: subprocess.CompletedProcess[bytes] = subprocess.run(
                ["/usr/bin/prlimit", f"--fsize={MAX_EXPANDED}", "--cpu=30", "--as=536870912",
                 "--nofile=32", "--", "/usr/bin/zstd", "--decompress", "--stdout", "--no-progress"],
                input=compressed, stdout=output, stderr=subprocess.DEVNULL, timeout=45, check=False,
                env={"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8"})
        require(outcome.returncode == 0 and package.expanded <= expanded_path.stat().st_size <= MAX_EXPANDED,
                "Bounded package data decode failed")
        with expanded_path.open("rb") as stream:
            bodies: dict[str, bytes] = selected_members(stream, package)
        for member in package.members:
            fresh_file(destination / member.destination, bodies[member.path],
                       0o500 if member.destination == "bin/llvm-rc" else 0o400)
        expanded_path.unlink()
    fresh_file(destination / "notices/Apache-2.0", license_bytes)


def project_library_files(files: object) -> dict[str, str]:
    """One-to-one projection from all observed cache entries to three lib trees."""
    inventory: dict[str, object] = object_record(files)
    result: dict[str, str] = {}
    counts: dict[str, int] = dict.fromkeys(SUFFIXES, 0)
    require(0 < len(inventory) <= 65536, "Invalid complete cache inventory count")
    name: str
    raw: object
    suffix: str
    for name, raw in inventory.items():
        safe_relative(name)
        row: dict[str, object] = object_record(raw, {"bytes", "sha256"})
        require(type(row["bytes"]) is int and 0 <= cast(int, row["bytes"]) <= 2 * 1024 ** 3,
                "Invalid observed file extent")
        observed_hash: str = digest(row["sha256"])
        for suffix in SUFFIXES:
            prefix: str = "splat/" + suffix + "/"
            if name.startswith(prefix):
                relative: str = name[len("splat/"):]
                require(relative not in result, "Repeated projected library")
                result[relative] = observed_hash
                counts[suffix] += 1
    require(all(count > 0 for count in counts.values()), "Missing selected library tree")
    return result


def derive_inventory(profile: Path, receipt: Path, destination: Path) -> dict[str, object]:
    """Hold the existing owner lock for fresh parity, release, then read back."""
    readback: Readback = cast(Readback, load(Path(__file__).with_name("check_xwin_hosted_receipt.py"), "projection_readback"))
    before: dict[str, object] = readback.check(profile, receipt)
    require(destination.is_absolute() and destination.parent.resolve(strict=True) == destination.parent
            and not destination.is_relative_to(profile) and not destination.is_relative_to(ROOT),
            "Derived inventory must be outside cache/profile and checkout")
    profile_fd: int = os.open(profile, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
    owner_fd: int | None = None
    payload_fd: int | None = None
    cache_fd: int | None = None
    try:
        owner_fd = readback.lock_owner(profile_fd)
        payload_fd = os.open("payload", os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC, dir_fd=profile_fd)
        receipt_bytes: bytes = readback.read_at(payload_fd, "receipt.json", 2 * 1024 ** 2)
        receipt_hash: str = hashlib.sha256(receipt_bytes).hexdigest()
        require(receipt_hash == before["receipt_sha256"], "Acquisition receipt changed before projection")
        data: dict[str, object] = object_record(readback.decode_json(receipt_bytes))
        observed_inventory: dict[str, object] = object_record(data["inventory"])
        raw: bytes = readback.read_at(payload_fd, "inventory.json", 16 * 1024 ** 2)
        require(len(raw) == observed_inventory["bytes"]
                and hashlib.sha256(raw).hexdigest() == before["inventory_sha256"] == observed_inventory["sha256"],
                "Original inventory changed before projection")
        declared: dict[str, object] = object_record(readback.decode_json(raw), {"schema_version", "files"})
        require(type(declared["schema_version"]) is int and declared["schema_version"] == 1, "Inventory schema differs")
        cache_fd = os.open("cache", os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC, dir_fd=payload_fd)
        actual: dict[str, dict[str, object]] = readback.HOSTED.inventory(profile / "payload/cache", directory_fd=cache_fd)
        require(actual == declared["files"] and len(actual) == observed_inventory["file_count"], "Full cache parity differs")
        files: dict[str, str] = project_library_files(actual)
        output: bytes = (json.dumps({"acquisition_receipt_sha256": receipt_hash, "files": files},
                                   sort_keys=True, separators=(",", ":")) + "\n").encode("utf-8")
        require(len(output) <= 16 * 1024 ** 2, "Derived inventory exceeds byte budget")
        require(readback.read_at(payload_fd, "inventory.json", 16 * 1024 ** 2) == raw
                and readback.read_at(payload_fd, "receipt.json", 2 * 1024 ** 2) == receipt_bytes,
                "Projection inputs changed before publication")
        fresh_file(destination, output)
    finally:
        descriptor: int | None
        for descriptor in (cache_fd, payload_fd, owner_fd, profile_fd):
            if descriptor is not None:
                os.close(descriptor)
    # check() takes the same nonblocking lock. Calling it inside the held lock
    # would deadlock/refuse rather than independently observe the producer exit.
    after: dict[str, object] = readback.check(profile, receipt)
    require(after == before, "Independent post-projection readback differs")
    return {"status": "WINDOWS_LIBRARY_PROJECTION_OK", "library_files": len(files),
            "acquisition_receipt_sha256": receipt_hash, "original_inventory_sha256": before["inventory_sha256"],
            "derived_inventory_sha256": hashlib.sha256(output).hexdigest()}



# Closed source-owned phase programs. No command/payload argument is admitted.
PHASE_PROGRAMS: dict[str, str] = {'bootstrap': 'env -i PATH=/usr/bin:/bin /usr/bin/pkg-config --exists fontconfig\ntest -x /usr/bin/zstd\nfor soname in libffi.so.8 libedit.so.2 libm.so.6 libz3.so.4 libz.so.1 libzstd.so.1 libxml2.so.2 libstdc++.so.6 libgcc_s.so.1 libc.so.6 ld-linux-x86-64.so.2; do\n  test -f "/usr/lib/x86_64-linux-gnu/${soname}"\ndone\nuname --kernel-release\npython3 --version\nbwrap --version\nsha256sum /usr/bin/python3 /usr/bin/bwrap /usr/bin/prlimit /usr/bin/zstd\npython3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_xwin_setup.py -v\npython3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_xwin_hosted.py -v\npython3 -X dev -Werror -B .github/security/xwin_nested_control.py -v\npython3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_check_environment.py -v\npython3 -X dev -Werror -B -m unittest discover -s .github/security -p test_hosted_windows_target.py -v\npython3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_verify.py -v\npython3 -X dev -Werror -B -m unittest -v scripts.tests.test_strict_policy scripts.tests.test_strict_analysis_config scripts.tests.test_preview_contract\npython3 -X dev -Werror -B scripts/check-strict.py --preview-contract\npython3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_engine_ke_dependency_profile.py -v\npython3 -B .github/security/prepare_rust.py\nexport RUSTUP_HOME="${RUNNER_TEMP}/nevrotick-rust/rustup"\nexport CARGO_HOME="${RUNNER_TEMP}/nevrotick-rust/cargo"\nenv -u RUSTUP_TOOLCHAIN python3 -B scripts/prepare-product.py --vendor-dir "${RUNNER_TEMP}/ui-m0-vendor"\ncd "${RUNNER_TEMP}"\ndownload_pinned() {\n  local attempt\n  for attempt in 1 2 3; do\n    if timeout --kill-after=5s 180s python3 -B "${GITHUB_WORKSPACE}/scripts/bounded_download.py" \\\n      --url "$1" --destination "$2" --sha256 "$3" --maximum-bytes 33554432 \\\n      --allowed-origin https://github.com \\\n      --allowed-origin https://release-assets.githubusercontent.com; then\n      return 0\n    fi\n    if [[ "${attempt}" != 3 ]]; then sleep 2; fi\n  done\n  return 1\n}\ndownload_pinned \\\n  \'https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-0.9.150/cargo-nextest-0.9.150-x86_64-unknown-linux-gnu.tar.gz\' \\\n  nextest.tar.gz b0959bc64232974224cf9fb22c915845398c0e8668fa7831eb5b43fb1eef781f\necho \'b0959bc64232974224cf9fb22c915845398c0e8668fa7831eb5b43fb1eef781f  nextest.tar.gz\' | sha256sum --check --strict\nmkdir nextest-tool\ntar --extract --gzip --file nextest.tar.gz --directory nextest-tool cargo-nextest\necho \'62dcc4348e189f5fbd5881f6b753c59d62f2e664b28c6357898644288d703c02  nextest-tool/cargo-nextest\' | sha256sum --check --strict\ndownload_pinned \\\n  \'https://github.com/EmbarkStudios/cargo-deny/releases/download/0.20.2/cargo-deny-0.20.2-x86_64-unknown-linux-musl.tar.gz\' \\\n  deny.tar.gz 9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f\necho \'9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f  deny.tar.gz\' | sha256sum --check --strict\nmkdir deny-tool\ntar --extract --gzip --file deny.tar.gz --directory deny-tool --strip-components=1 \\\n  cargo-deny-0.20.2-x86_64-unknown-linux-musl/cargo-deny\necho \'b329e25933d01c36dd7c47d84ea5716694f9b7caf53a5003d45674703a8ed54a  deny-tool/cargo-deny\' | sha256sum --check --strict\ncd "${GITHUB_WORKSPACE}"\nenv -u RUSTUP_TOOLCHAIN PATH=/usr/bin:/bin python3 -X dev -Werror -B scripts/check-strict.py --fixtures \\\n  --fixture-toolchain-dir "${RUSTUP_HOME}/toolchains/1.100.0-x86_64-unknown-linux-gnu" \\\n  --fixture-nextest "${RUNNER_TEMP}/nextest-tool/cargo-nextest" \\\n  --json "${RUNNER_TEMP}/windows-target-strict-fixtures.json"\n', 'advisories': 'env -u RUSTUP_TOOLCHAIN python3 -B scripts/refresh-product-advisories.py \\\n  --acquisition-root "${WINDOWS_METADATA_QUOTA}" \\\n  --cargo-home "${RUNNER_TEMP}/ui-m0-metadata" --receipt "${RUNNER_TEMP}/ui-m0-metadata.json" \\\n  --deny "${RUNNER_TEMP}/deny-tool/cargo-deny" \\\n  --toolchain-dir "${RUSTUP_HOME}/toolchains/1.100.0-x86_64-unknown-linux-gnu"\n', 'dependencies': 'env -u RUSTUP_TOOLCHAIN python3 -B scripts/verify.py --lane dependencies \\\n  --toolchain-dir "${RUSTUP_HOME}/toolchains/1.100.0-x86_64-unknown-linux-gnu" \\\n  --vendor-dir "${RUNNER_TEMP}/ui-m0-vendor" --scratch-root "${RUNNER_TEMP}" \\\n  --deny "${RUNNER_TEMP}/deny-tool/cargo-deny" --advisory-receipt "${RUNNER_TEMP}/ui-m0-metadata.json" \\\n  --json "${RUNNER_TEMP}/windows-target-dependencies.json"\nenv -u RUSTUP_TOOLCHAIN python3 -B scripts/verify.py --lane dependencies --profile engine-ke-association \\\n  --toolchain-dir "${RUSTUP_HOME}/toolchains/1.100.0-x86_64-unknown-linux-gnu" \\\n  --vendor-dir "${RUNNER_TEMP}/ui-m0-vendor" --scratch-root "${RUNNER_TEMP}" \\\n  --deny "${RUNNER_TEMP}/deny-tool/cargo-deny" --advisory-receipt "${RUNNER_TEMP}/ui-m0-metadata.json" \\\n  --json "${RUNNER_TEMP}/windows-target-ke-dependencies.json"\npython3 -B .github/security/hosted_windows_target.py tools --destination "${WINDOWS_TOOLS_ROOT}/complete" > "${WINDOWS_TOOLS_ROOT}/resource-receipt.json"\n', 'sdk': 'python3 -B .github/security/check_xwin_quota.py --root "${WINDOWS_QUOTA_PROBE}"\ntimeout --kill-after=5s 620s python3 -B scripts/setup-xwin.py \\\n  --hosted-runner --accept-license --cache-dir "${WINDOWS_PROFILE}" --receipt "${WINDOWS_PROFILE}/payload/receipt.json"\ntimeout --kill-after=5s 120s python3 -B .github/security/check_xwin_hosted_receipt.py \\\n  --profile "${WINDOWS_PROFILE}" --receipt "${WINDOWS_PROFILE}/payload/receipt.json"\ntimeout --kill-after=5s 120s python3 -B .github/security/hosted_windows_target.py inventory \\\n  --profile "${WINDOWS_PROFILE}" --receipt "${WINDOWS_PROFILE}/payload/receipt.json" --destination "${WINDOWS_SCRATCH}/libraries.json"\n', 'compiler': 'env -u RUSTUP_TOOLCHAIN -u NEXTEST_BINARY python3 -B scripts/verify.py --lane windows --profile engine-ke-association \\\n  --toolchain-dir "${RUSTUP_HOME}/toolchains/1.100.0-x86_64-unknown-linux-gnu" \\\n  --vendor-dir "${RUNNER_TEMP}/ui-m0-vendor" --scratch-root "${WINDOWS_SCRATCH}" \\\n  --xwin-config "${WINDOWS_PROFILE}/payload/receipt.json" --xwin-inventory "${WINDOWS_SCRATCH}/libraries.json" \\\n  --llvm-rc "${WINDOWS_TOOLS_ROOT}/complete/bin/llvm-rc" --output-dir "${RUNNER_TEMP}/private-export" --json "${WINDOWS_SCRATCH}/windows-target.json"\n'}


def main() -> int:
    parser: argparse.ArgumentParser = argparse.ArgumentParser(description=__doc__)
    subcommands: argparse._SubParsersAction[argparse.ArgumentParser] = parser.add_subparsers(dest='operation', required=True)
    tools: argparse.ArgumentParser = subcommands.add_parser('tools')
    tools.add_argument('--destination', required=True, type=Path)
    inventory: argparse.ArgumentParser = subcommands.add_parser('inventory')
    inventory.add_argument('--profile', required=True, type=Path)
    inventory.add_argument('--receipt', required=True, type=Path)
    inventory.add_argument('--destination', required=True, type=Path)
    subcommands.add_parser('evidence-check')
    run: argparse.ArgumentParser = subcommands.add_parser('run')
    run.add_argument('--json', required=True, type=Path)
    args: argparse.Namespace = parser.parse_args()
    try:
        result: dict[str, object]
        if args.operation == 'evidence-check':
            check_retained_evidence(_inspection_deadline())
            return 0
        if args.operation == 'run':
            try:
                result = run_closed_method()
            except (OSError, ValueError, KeyError, RuntimeError, retirement.Refusal, subprocess.SubprocessError):
                result = {'status': 'incomplete', 'exit_code': 1, 'first_failure': 'method-prerequisite', 'phases': [], 'cleanup_complete': False, 'retained_root': None}
            primary: int = cast(int, result['exit_code'])
            deadline: float = cast(float, result.pop('_retention_deadline', 0.0))
            try:
                require(args.json == Path(os.environ['RUNNER_TEMP']) / 'windows-target-method.json', 'Fixed final method path required')
                write_final_companions(result, deadline)
            except (OSError, ValueError, KeyError, RuntimeError, retirement.Refusal):
                print('FAILED: final method seal incomplete', file=sys.stderr)
                return primary if primary != 0 else 1
            return primary
        if args.operation == 'tools':
            result = acquire_tools(args.destination)
        elif args.operation == 'inventory':
            result = derive_inventory(args.profile, args.receipt, args.destination)
        else:
            raise ValueError('Unknown hosted preparation operation')
        print(json.dumps(result, sort_keys=True))
        return 0
    except (OSError, ValueError, KeyError, RuntimeError, tarfile.TarError, subprocess.SubprocessError) as error:
        print('FAILED: hosted Windows method is incomplete (' + type(error).__name__ + ')', file=sys.stderr)
        return 1





@dataclass(frozen=True)
class MethodPaths:
    root: Path
    github_env: Path

    @property
    def profile(self) -> Path:
        return self.root / "profile"

    @property
    def payload(self) -> Path:
        return self.profile / "payload"

    @property
    def probe(self) -> Path:
        return self.root / "quota-control"

    @property
    def metadata(self) -> Path:
        return self.root / "metadata-quota"

    @property
    def scratch(self) -> Path:
        return self.root / "scratch"


# Closed retention routes follow scripts/verify.py's current export producer.
EVIDENCE_LIMIT: int = 1024 ** 3
EVIDENCE_FILES: int = 128
JSON_LIMIT: int = 16 * 1024 ** 2
PHASE_RECEIPTS: dict[str, tuple[tuple[str, int], ...]] = {
    "bootstrap": (("windows-target-strict-fixtures.json", 4 * 1024 ** 2),),
    "advisories": (("ui-m0-metadata.json", 8 * 1024 ** 2),),
    "dependencies": (("windows-target-dependencies.json", 4 * 1024 ** 2),
                     ("windows-target-ke-dependencies.json", 4 * 1024 ** 2),
                     ("tools/resource-receipt.json", 4 * 1024 ** 2)),
    "sdk": (("profile/payload/receipt.json", 2 * 1024 ** 2),
            ("profile/payload/xwin.json", 2 * 1024 ** 2),
            ("profile/payload/inventory.json", JSON_LIMIT),
            ("profile/payload/cache/setup-xwin.log", 2097152), ("scratch/libraries.json", JSON_LIMIT)),
    "compiler": (("scratch/windows-target.json", 4 * 1024 ** 2),)}
AUTHORING_NAMES: frozenset[str] = frozenset({"receipt.json", "authoring/msix-inputs.json",
    "authoring/service-inputs.json", "authoring/event-inputs.json", "authoring/service-events.man",
    "authoring/msix-properties.xml"})


R = TypeVar("R")


def _retention_check(deadline: float) -> None:
    require(0 < deadline < float("inf") and time.monotonic() < deadline, "Retention deadline exhausted")


def _retention_io(deadline: float, action: Callable[..., R], *args: object, **kwargs: object) -> R:
    """Late native completion cannot authorize another operation or cleanup."""
    _retention_check(deadline)
    result: R = action(*args, **kwargs)
    _retention_check(deadline)
    return result


def _inspection_deadline() -> float:
    raw: str = os.environ["WINDOWS_JOB_DEADLINE"]
    require(raw.isascii() and raw.isdecimal(), "Job inspection deadline unavailable")
    remaining: float = int(raw) - time.clock_gettime(time.CLOCK_BOOTTIME)
    require(0 < remaining <= 4200.0, "Job inspection allowance exhausted")
    return time.monotonic() + min(60.0, remaining)


def _retention_bytes(descriptor: int, maximum: int, deadline: float) -> bytes:
    chunks: list[bytes] = []
    total: int = 0
    while True:
        part: bytes = _retention_io(deadline, os.read, descriptor, min(65536, maximum + 1 - total))
        if not part:
            return b"".join(chunks)
        total += len(part)
        require(total <= maximum, "Retention byte limit exceeded")
        chunks.append(part)


def _retention_path_hash(path: Path, maximum: int, deadline: float) -> str:
    require(_retention_io(deadline, path.parent.resolve, strict=True) == path.parent, "Hash ancestry differs")
    descriptor, held = _held_file(path.parent, path.name, deadline)
    try:
        before: os.stat_result = _retention_io(deadline, os.fstat, descriptor)
        require(stat.S_ISREG(before.st_mode) and before.st_nlink == 1
                and before.st_uid == os.getuid() and before.st_size <= maximum, "Hash custody differs")
        count, result = _stream_hash(descriptor, maximum, deadline)
        require(count == before.st_size and _file_state(before) == _file_state(
            _retention_io(deadline, os.fstat, descriptor)), "Hash source changed")
        _bookend(path.parent, path.name, held, deadline)
        return result
    finally:
        os.close(descriptor)
        for item in reversed(held):
            os.close(item)


def _retention_write(root: Path, relative: str, raw: bytes, deadline: float) -> os.stat_result:
    """Create one bounded fixed output, close writer, then independently read it."""
    parent: int = _retention_io(deadline, os.open, root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
    descriptor: int | None = None
    try:
        descriptor = _retention_io(deadline, os.open, safe_relative(relative),
            os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | os.O_CLOEXEC, 0o400, dir_fd=parent)
        view: memoryview = memoryview(raw)
        while view:
            written: int = _retention_io(deadline, os.write, descriptor, view[:65536])
            require(written > 0, "Retention write stalled")
            view = view[written:]
        _retention_io(deadline, os.fsync, descriptor)
        observed: os.stat_result = _retention_io(deadline, os.fstat, descriptor)
        os.close(descriptor)
        descriptor = None
        readback, held = _held_file(root, relative, deadline)
        try:
            require(_file_state(observed) == _file_state(_retention_io(deadline, os.fstat, readback))
                    and _retention_bytes(readback, len(raw), deadline) == raw, "Retention writer/readback differs")
            _bookend(root, relative, held, deadline)
        finally:
            os.close(readback)
            for item in reversed(held):
                os.close(item)
        return observed
    finally:
        if descriptor is not None:
            os.close(descriptor)
        os.close(parent)


def evidence_root(deadline: float) -> Path:
    """Only original coordinator RUNNER_TEMP supplies the retained slot."""
    runner: Path = Path(os.environ['RUNNER_TEMP'])
    require(runner.is_absolute() and _retention_io(deadline, runner.resolve, strict=True) == runner and (not runner.is_relative_to(ROOT)), 'Evidence runner custody differs')
    return runner / 'windows-target-evidence'


def _held_file(root: Path, relative: str, deadline: float) -> tuple[int, list[int]]:
    """NOFOLLOW every component; caller retains ancestry through readback."""
    parts: tuple[str, ...] = tuple(safe_relative(relative).split('/'))
    held: list[int] = []
    try:
        descriptor: int = _retention_io(deadline, os.open, root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
        held.append(descriptor)
        for name in parts[:-1]:
            descriptor = _retention_io(deadline, os.open, name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC, dir_fd=descriptor)
            held.append(descriptor)
        leaf: int = _retention_io(deadline, os.open, parts[-1], os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC | os.O_NONBLOCK, dir_fd=descriptor)
        return (leaf, held)
    except BaseException:
        for item in reversed(held):
            os.close(item)
        raise


def _bookend(root: Path, relative: str, held: list[int], deadline: float) -> None:
    candidate: Path = root
    for index, descriptor in enumerate(held):
        observed: os.stat_result = _retention_io(deadline, candidate.lstat)
        require(stat.S_ISDIR(observed.st_mode) and observed.st_uid == os.getuid() and os.path.samestat(observed, _retention_io(deadline, os.fstat, descriptor)), 'Evidence ancestry changed')
        if index < len(held) - 1:
            candidate /= relative.split('/')[index]


def _file_state(info: os.stat_result) -> tuple[int, int, int, int, int]:
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def _stream_hash(descriptor: int, maximum: int, deadline: float) -> tuple[int, str]:
    _retention_io(deadline, os.lseek, descriptor, 0, os.SEEK_SET)
    accumulator = hashlib.sha256()
    total: int = 0
    while True:
        part: bytes = _retention_io(deadline, os.read, descriptor, min(65536, maximum + 1 - total))
        if not part:
            return (total, _retention_io(deadline, accumulator.hexdigest))
        total += len(part)
        require(total <= maximum, 'Evidence file extent exceeded')
        _retention_io(deadline, accumulator.update, part)


def _retained_json(root: Path, relative: str, maximum: int, deadline: float) -> dict[str, object]:
    descriptor, held = _held_file(root, relative, deadline)
    try:
        info: os.stat_result = _retention_io(deadline, os.fstat, descriptor)
        require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and (info.st_nlink == 1) and (0 <= info.st_size <= maximum), 'Evidence JSON custody differs')
        raw: bytes = _retention_bytes(descriptor, maximum, deadline)
        require(_file_state(info) == _file_state(_retention_io(deadline, os.fstat, descriptor)), 'Evidence JSON changed')
        _retention_io(deadline, os.lseek, descriptor, 0, os.SEEK_SET)
        require(_retention_bytes(descriptor, maximum, deadline) == raw, 'Evidence JSON bytes changed')
        _bookend(root, relative, held, deadline)
        return object_record(_retention_io(deadline, json.loads, raw.decode('utf-8'), object_pairs_hook=retirement._unique_object, parse_constant=retirement._nonfinite))
    finally:
        os.close(descriptor)
        for item in reversed(held):
            os.close(item)


def _retention_directory_names(descriptor: int, deadline: float) -> set[str]:
    result: set[str] = set()
    entries = _retention_io(deadline, os.scandir, descriptor)
    try:
        while True:
            _retention_check(deadline)
            try:
                entry: os.DirEntry[str] = next(entries)
            except StopIteration:
                _retention_check(deadline)
                return result
            _retention_check(deadline)
            require(len(result) < EVIDENCE_FILES, "Evidence directory count exceeded")
            result.add(entry.name)
    finally:
        entries.close()


def _exact_roster(root: Path, names: set[str], deadline: float, *, sealed: bool) -> None:
    """Inspect prefixes of a closed declared roster; never select export paths."""
    directories: set[str] = {''}
    for name in names:
        _retention_io(deadline, directories.update, ('/'.join(name.split('/')[:index]) for index in range(1, len(name.split('/')))))
    for relative in sorted(directories):
        base: Path = root / relative
        info: os.stat_result = _retention_io(deadline, base.lstat)
        require(stat.S_ISDIR(info.st_mode) and info.st_uid == os.getuid() and (not sealed or info.st_mode & 146 == 0), 'Evidence directory custody differs')
        expected: set[str] = {name[len(relative) + (1 if relative else 0):].split('/')[0] for name in names if not relative or name.startswith(relative + '/')}
        descriptor: int = _retention_io(deadline, os.open, base, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
        try:
            require(os.path.samestat(info, _retention_io(deadline, os.fstat, descriptor)) and _retention_directory_names(descriptor, deadline) == expected, 'Evidence roster differs')
            require(os.path.samestat(info, _retention_io(deadline, base.lstat)), 'Evidence directory changed')
        finally:
            os.close(descriptor)


def compiler_exports(paths: MethodPaths, deadline: float) -> tuple[tuple[str, int], ...]:
    """Exact current verify.py output; report paths never become source paths."""
    export: Path = paths.root / 'private-export'
    report: dict[str, object] = _retained_json(export, 'verification.json', 4 * 1024 ** 2, deadline)
    require(report['status'] == 'passed', 'Compiler export incomplete')
    artifact: dict[str, object] = object_record(report['artifact'])
    routes: list[tuple[str, int]] = [('verification.json', 4 * 1024 ** 2)]
    for record, name in ((artifact, 'nevrotick-ui'), (object_record(artifact['engine']), 'nevrotick-observe')):
        require(record['path'] == str(export / (name + '.exe')), 'Compiler image route differs')
        symbol: dict[str, object] = object_record(record['symbols'])
        pdb: str = Path(string(symbol['path'])).name
        require(pdb in {name + '.pdb', name.replace('-', '_') + '.pdb'} and symbol['path'] == str(export / pdb), 'Compiler symbol route differs')
        require(_retention_path_hash(export / (name + '.exe'), 64 * 1024 ** 2, deadline) == digest(record['sha256']) and _retention_path_hash(export / pdb, 256 * 1024 ** 2, deadline) == digest(symbol['sha256']), 'Compiler export differs from declared image/symbol bytes')
        routes.extend(((name + '.exe', 64 * 1024 ** 2), (pdb, 256 * 1024 ** 2)))
    entry: object = report.get('ui_preentry')
    if entry is not None:
        require(object_record(entry)['map_artifact'] == 'nevrotick-ui-entry.map', 'Compiler map route differs')
        require(_retention_path_hash(export / 'nevrotick-ui-entry.map', 32 * 1024 ** 2, deadline) == digest(object_record(entry)['map_sha256']), 'Compiler map bytes differ')
        routes.append(('nevrotick-ui-entry.map', 32 * 1024 ** 2))
    inspection: dict[str, object] = object_record(report.get('msix_assembly_inputs', {}))
    if 'authoring_export' in inspection:
        authoring: dict[str, object] = object_record(inspection['authoring_export'])
        declared: dict[str, object] = object_record(authoring['files'])
        require(authoring['export_root'] == 'msix-authoring' and authoring['scope'] == 'private-assembly-source' and (set(declared) <= AUTHORING_NAMES) and ({'receipt.json', 'authoring/msix-inputs.json', 'authoring/service-inputs.json', 'authoring/event-inputs.json'} <= set(declared)), 'Compiler authoring route differs')
        for name, raw in declared.items():
            row: dict[str, object] = object_record(raw, {'bytes', 'sha256'})
            require(_retention_path_hash(export / 'msix-authoring' / name, 1024 ** 2, deadline) == digest(row['sha256']) and _retention_io(deadline, (export / 'msix-authoring' / name).lstat).st_size == row['bytes'], 'Compiler authoring bytes differ')
        routes.extend((('msix-authoring/' + name, 1024 ** 2) for name in sorted(declared)))
    require('base_artwork' not in inspection, 'Unselected compiler artwork export')
    _exact_roster(export, {name for name, _ in routes}, deadline, sealed=False)
    return tuple((('private-export/' + name, limit) for name, limit in routes))


@dataclass
class EvidenceStore:
    root: Path
    identity: tuple[int, int]
    deadline: float
    used: int = 0
    count: int = 0
    files: dict[str, dict[str, object]] = field(default_factory=dict)
    phases: list[str] = field(default_factory=list)

    @classmethod
    def create(cls, root: Path, owned: Path, deadline: float) -> EvidenceStore:
        require(root == evidence_root(deadline) and (not root.is_relative_to(owned)) and (not owned.is_relative_to(root)), 'Evidence overlaps disposable root')
        _retention_io(deadline, root.mkdir, mode=448)
        info: os.stat_result = _retention_io(deadline, root.lstat)
        result: EvidenceStore = cls(root, (info.st_dev, info.st_ino), deadline)
        result.charge(65536)
        result.charge(4096)
        return result

    def guard(self) -> None:
        info: os.stat_result = _retention_io(self.deadline, self.root.lstat)
        require(stat.S_ISDIR(info.st_mode) and info.st_uid == os.getuid() and ((info.st_dev, info.st_ino) == self.identity) and (_retention_io(self.deadline, self.root.resolve, strict=True) == self.root), 'Evidence root identity changed')

    def charge(self, size: int) -> None:
        require(0 <= size <= EVIDENCE_LIMIT - self.used and self.count < EVIDENCE_FILES, 'Evidence aggregate/count limit')
        self.used += size
        self.count += 1

    def copy(self, source: Path, relative: str, destination: str, maximum: int) -> None:
        self.guard()
        require(destination not in self.files, 'Evidence destination collision')
        descriptor, held = _held_file(source, relative, self.deadline)
        output: int | None = None
        destination_held: list[int] = []
        try:
            before: os.stat_result = _retention_io(self.deadline, os.fstat, descriptor)
            require(stat.S_ISREG(before.st_mode) and before.st_uid == os.getuid() and (before.st_nlink == 1) and (0 <= before.st_size <= maximum), 'Evidence source custody/extent differs')
            self.charge(before.st_size)
            target: Path = self.root / safe_relative(destination)
            destination_held = [_retention_io(self.deadline, os.open, self.root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)]
            for name in destination.split('/')[:-1]:
                try:
                    _retention_io(self.deadline, os.mkdir, name, mode=448, dir_fd=destination_held[-1])
                except FileExistsError:
                    pass
                destination_held.append(_retention_io(self.deadline, os.open, name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC, dir_fd=destination_held[-1]))
            output = _retention_io(self.deadline, os.open, target.name, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | os.O_CLOEXEC, 384, dir_fd=destination_held[-1])
            destination_info: os.stat_result = _retention_io(self.deadline, os.fstat, output)
            accumulator = hashlib.sha256()
            total: int = 0
            while True:
                part: bytes = _retention_io(self.deadline, os.read, descriptor, min(65536, maximum + 1 - total))
                if not part:
                    break
                total += len(part)
                require(total <= before.st_size, 'Evidence source grew')
                _retention_io(self.deadline, accumulator.update, part)
                view: memoryview = memoryview(part)
                while view:
                    written: int = _retention_io(self.deadline, os.write, output, view)
                    require(written > 0, 'Evidence copy stalled')
                    view = view[written:]
            _retention_io(self.deadline, os.fsync, output)
            require(total == before.st_size and _file_state(before) == _file_state(_retention_io(self.deadline, os.fstat, descriptor)) and (_stream_hash(descriptor, maximum, self.deadline) == (total, _retention_io(self.deadline, accumulator.hexdigest))), 'Evidence source changed')
            _bookend(source, relative, held, self.deadline)
            _bookend(self.root, destination, destination_held, self.deadline)
            _retention_io(self.deadline, os.fchmod, output, 256)
            os.close(output)
            output = None
            row: dict[str, object] = {'bytes': total, 'sha256': _retention_io(self.deadline, accumulator.hexdigest), 'maximum': maximum, 'identity': [destination_info.st_dev, destination_info.st_ino]}
            self.files[destination] = row
            self.verify_file(destination, row)
            self.guard()
        finally:
            if output is not None:
                os.close(output)
            for item in reversed(destination_held):
                os.close(item)
            os.close(descriptor)
            for item in reversed(held):
                os.close(item)

    def write(self, relative: str, raw: bytes, maximum: int) -> None:
        self.guard()
        require(len(raw) <= maximum and relative not in self.files, 'Evidence generated extent/collision')
        self.charge(len(raw))
        info: os.stat_result = _retention_write(self.root, relative, raw, self.deadline)
        row: dict[str, object] = {'bytes': len(raw), 'sha256': _retention_io(self.deadline, _retention_io(self.deadline, hashlib.sha256, raw).hexdigest), 'maximum': maximum, 'identity': [info.st_dev, info.st_ino]}
        self.files[relative] = row
        self.verify_file(relative, row)

    def verify_file(self, relative: str, row: dict[str, object]) -> None:
        self.guard()
        descriptor, held = _held_file(self.root, relative, self.deadline)
        try:
            before: os.stat_result = _retention_io(self.deadline, os.fstat, descriptor)
            require(stat.S_ISREG(before.st_mode) and before.st_uid == os.getuid() and (before.st_nlink == 1) and (row['identity'] == [before.st_dev, before.st_ino]) and (before.st_mode & 146 == 0) and (0 <= before.st_size <= cast(int, row['maximum'])) and (_stream_hash(descriptor, cast(int, row['maximum']), self.deadline) == (row['bytes'], row['sha256'])) and (_file_state(before) == _file_state(_retention_io(self.deadline, os.fstat, descriptor))), 'Retained evidence readback differs')
            _bookend(self.root, relative, held, self.deadline)
        finally:
            os.close(descriptor)
            for item in reversed(held):
                os.close(item)

    def capture(self, paths: MethodPaths, phase: str, owner: retirement.OwnedCase, *, success: bool) -> None:
        retirement.require_retired(owner)
        require(phase in PHASE_RECEIPTS and phase not in self.phases, 'Evidence phase collision')
        self.write(phase + '.log', owner.phase_output, 2097152)
        require(owner.phase_output_eof and owner.phase_output_bytes == len(owner.phase_output) and (len(owner.phase_output) <= 2097152), 'Complete phase log unavailable')
        for relative, maximum in PHASE_RECEIPTS[phase]:
            try:
                self.copy(paths.root, relative, phase + '/' + relative, maximum)
            except FileNotFoundError:
                if success:
                    raise
        if phase == 'compiler' and (success or _retention_io(self.deadline, (paths.root / 'private-export').exists)):
            exports: tuple[tuple[str, int], ...] = compiler_exports(paths, self.deadline)
            for relative, maximum in exports:
                self.copy(paths.root, relative, 'compiler/' + relative, maximum)
            require(compiler_exports(paths, self.deadline) == exports, 'Compiler export roster changed')
        for relative, row in self.files.items():
            self.verify_file(relative, row)
        self.phases.append(phase)
        owner.evidence_ack = True

    def seal(self) -> None:
        self.guard()
        manifest: dict[str, object] = {'schema_version': 1, 'root_identity': list(self.identity), 'retained_sdk_export': False, 'phases': self.phases, 'files': self.files}
        raw: bytes = (_retention_io(self.deadline, json.dumps, manifest, sort_keys=True, allow_nan=False) + '\n').encode('utf-8')
        self.write('evidence-manifest.json', raw, JSON_LIMIT)
        _exact_roster(self.root, set(self.files), self.deadline, sealed=False)
        directories: set[Path] = {self.root}
        for name in self.files:
            _retention_io(self.deadline, directories.update, (parent for parent in (self.root / name).parents if parent.is_relative_to(self.root)))
        for directory in sorted(directories, key=lambda path: len(path.parts), reverse=True):
            descriptor: int = _retention_io(self.deadline, os.open, directory, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
            try:
                _retention_io(self.deadline, os.fchmod, descriptor, 320)
                _retention_io(self.deadline, os.fsync, descriptor)
            finally:
                os.close(descriptor)
        check_retained_evidence(self.deadline, allow_pending_final=True)


def _companion_snapshot(runner: Path, name: str, maximum: int, deadline: float) -> tuple[bytes, dict[str, object]]:
    require(name in {"windows-target-method.json", "windows-target-method.seal.json"}, "Unselected companion")
    descriptor, held = _held_file(runner, name, deadline)
    try:
        before: os.stat_result = _retention_io(deadline, os.fstat, descriptor)
        require(stat.S_ISREG(before.st_mode) and stat.S_IMODE(before.st_mode) == 0o400
                and before.st_uid == os.getuid() and before.st_nlink == 1 and 0 <= before.st_size <= maximum,
                "Final companion custody differs")
        raw: bytes = _retention_bytes(descriptor, maximum, deadline)
        size, pin = _stream_hash(descriptor, maximum, deadline)
        require(size == len(raw) == before.st_size and _file_state(before) == _file_state(
            _retention_io(deadline, os.fstat, descriptor)), "Final companion bytes changed")
        _bookend(runner, name, held, deadline)
        record: dict[str, object] = {"dev": before.st_dev, "ino": before.st_ino, "size": before.st_size,
            "mtime_ns": before.st_mtime_ns, "ctime_ns": before.st_ctime_ns, "mode": before.st_mode,
            "nlink": before.st_nlink, "uid": before.st_uid, "sha256": pin}
        return raw, record
    finally:
        os.close(descriptor)
        for item in reversed(held):
            os.close(item)


def check_final_companions(runner: Path, deadline: float) -> dict[str, object]:
    seal_raw, _seal_identity = _companion_snapshot(runner, "windows-target-method.seal.json", 4096, deadline)
    seal: dict[str, object] = object_record(_retention_io(deadline, json.loads, seal_raw.decode("utf-8"),
        object_pairs_hook=retirement._unique_object, parse_constant=retirement._nonfinite), {"schema_version", "method"})
    require(type(seal["schema_version"]) is int and seal["schema_version"] == 1, "Final seal version differs")
    raw, actual = _companion_snapshot(runner, "windows-target-method.json", 65536, deadline)
    declared: dict[str, object] = object_record(seal["method"], set(actual))
    require(all(type(declared[key]) is int for key in actual if key != "sha256")
            and declared == actual, "Final companion seal differs")
    result: dict[str, object] = object_record(_retention_io(deadline, json.loads, raw.decode("utf-8"),
        object_pairs_hook=retirement._unique_object, parse_constant=retirement._nonfinite))
    require(result.get("status") in {"passed", "incomplete"} and type(result.get("exit_code")) is int,
            "Final method shape differs")
    return result


def write_final_companions(result: dict[str, object], deadline: float) -> None:
    runner: Path = evidence_root(deadline).parent
    raw: bytes = (_retention_io(deadline, json.dumps, result, sort_keys=True, allow_nan=False) + "\n").encode("utf-8")
    require(len(raw) <= 65536, "Final method report extent exceeded")
    original: os.stat_result = _retention_write(runner, "windows-target-method.json", raw, deadline)
    observed, identity = _companion_snapshot(runner, "windows-target-method.json", 65536, deadline)
    require(observed == raw and identity["dev"] == original.st_dev and identity["ino"] == original.st_ino,
            "Final writer identity changed")
    seal: bytes = (_retention_io(deadline, json.dumps, {"schema_version": 1, "method": identity},
        sort_keys=True, allow_nan=False) + "\n").encode("utf-8")
    require(len(seal) <= 4096, "Final seal extent exceeded")
    _retention_write(runner, "windows-target-method.seal.json", seal, deadline)
    require(check_final_companions(runner, deadline) == result, "Final method readback differs")
    parent: int = _retention_io(deadline, os.open, runner, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
    try:
        _retention_io(deadline, os.fsync, parent)
    finally:
        os.close(parent)
    _retention_check(deadline)


def check_retained_evidence(deadline: float, *, allow_pending_final: bool=False) -> None:
    """Fixed post-run publication guard: no SDK/tool execution."""
    root: Path = evidence_root(deadline)
    manifest: dict[str, object] = _retained_json(root, 'evidence-manifest.json', JSON_LIMIT, deadline)
    require(set(manifest) == {'schema_version', 'root_identity', 'retained_sdk_export', 'phases', 'files'} and type(manifest['schema_version']) is int and (manifest['schema_version'] == 1) and (manifest['retained_sdk_export'] is False), 'Evidence manifest differs')
    identity: object = manifest['root_identity']
    info: os.stat_result = _retention_io(deadline, root.lstat)
    require(type(identity) is list and identity == [info.st_dev, info.st_ino], 'Evidence seal identity differs')
    store: EvidenceStore = EvidenceStore(root, (info.st_dev, info.st_ino), deadline)
    store.charge(65536)
    store.charge(4096)
    files: dict[str, object] = object_record(manifest['files'])
    require(len(files) < EVIDENCE_FILES, 'Evidence file count differs')
    phases: object = manifest['phases']
    require(type(phases) is list and len(phases) <= len(PHASE_RECEIPTS) and (phases == list(PHASE_RECEIPTS)[:len(phases)]), 'Evidence phase roster differs')
    for name, raw in files.items():
        safe_relative(name)
        row: dict[str, object] = object_record(raw, {'bytes', 'sha256', 'maximum', 'identity'})
        require(type(row['bytes']) is int and 0 <= cast(int, row['bytes']) <= EVIDENCE_LIMIT, 'Evidence size differs')
        size: int = cast(int, row['bytes'])
        maximum: int = integer(row['maximum'], 256 * 1024 ** 2)
        require(size <= maximum and digest(row['sha256']) == row['sha256'], 'Evidence extent differs')
        store.charge(size)
        store.verify_file(name, row)
    store.charge(_retention_io(deadline, (root / 'evidence-manifest.json').lstat).st_size)
    _exact_roster(root, set(files) | {'evidence-manifest.json'}, deadline, sealed=True)
    companion: Path = root.parent / 'windows-target-method.json'
    if _retention_io(deadline, companion.exists) or _retention_io(deadline, companion.is_symlink):
        final: dict[str, object] = check_final_companions(root.parent, deadline)
        require(final.get('status') in {'passed', 'incomplete'} and type(final.get('exit_code')) is int, 'Final method companion differs')
        if final['status'] == 'passed':
            require(final['exit_code'] == 0 and final.get('cleanup_complete') is True and (final.get('retained_root') is None) and (phases == list(PHASE_RECEIPTS)), 'Final method success is incomplete')
            required: set[str] = {'retirement.json', 'method-outcome.json'}
            for phase, routes in PHASE_RECEIPTS.items():
                required.add(phase + '.log')
                _retention_io(deadline, required.update, (phase + '/' + name for name, _ in routes))
            _retention_io(deadline, required.update, {'compiler/private-export/verification.json', 'compiler/private-export/nevrotick-ui.exe', 'compiler/private-export/nevrotick-observe.exe'})
            require(required <= set(files), 'Successful evidence roster incomplete')
            for name in ('nevrotick-ui', 'nevrotick-observe'):
                candidates: set[str] = {'compiler/private-export/' + name + '.pdb', 'compiler/private-export/' + name.replace('-', '_') + '.pdb'}
                require(len(candidates & set(files)) == 1, 'Successful symbol evidence incomplete')
    else:
        require(allow_pending_final, 'Final method companion unavailable')


def phase_environment(paths: MethodPaths, phase: str) -> dict[str, str]:
    require(phase in PHASE_PROGRAMS, "Unknown closed Windows phase")
    environment: dict[str, str] = {
        "PATH": "/usr/bin:/bin", "LANG": "C.UTF-8", "HOME": str(paths.root / "home"),
        "TMPDIR": str(paths.root / "tmp"), "RUNNER_TEMP": str(paths.root),
        "GITHUB_WORKSPACE": str(ROOT), "GITHUB_ACTIONS": "true",
        "RUNNER_ENVIRONMENT": "github-hosted", "RUNNER_OS": "Linux",
        "RUSTUP_HOME": str(paths.root / "nevrotick-rust/rustup"),
        "CARGO_HOME": str(paths.root / "nevrotick-rust/cargo"),
        "WINDOWS_TOOLS_ROOT": str(paths.root / "tools"),
        "WINDOWS_METADATA_QUOTA": str(paths.metadata),
        "WINDOWS_PROFILE": str(paths.profile), "WINDOWS_QUOTA_PROBE": str(paths.probe),
        "WINDOWS_SCRATCH": str(paths.scratch)}
    if phase == "bootstrap":
        environment["GITHUB_ENV"] = str(paths.github_env)
    return environment


def phase_argv(paths: MethodPaths, phase: str, owner: retirement.OwnedCase) -> list[str]:
    """Explicit minimal root; bind the private RUNNER_TEMP exactly once.

    Do not recursively bind host / and then shadow its writable descendants:
    that can alias the SDK filesystem. The one owned-root bind carries the
    parent-created quota submounts at their original canonical paths. No SDK
    readback is moved to a fresh namespace. Real effective no-alias readback
    remains a prerequisite; this source topology alone is not qualification.
    """
    environment: dict[str, str] = phase_environment(paths, phase)
    program: str = retirement.ARM_GATE + (
        "import os\n"
        "os.execve('/bin/bash', ['bash','--noprofile','--norc','-euo','pipefail','-c',"
        + repr(PHASE_PROGRAMS[phase]) + "], dict(os.environ))\n")
    argv: list[str] = ["/usr/bin/bwrap", "--unshare-user", "--unshare-pid",
                       "--unshare-ipc", "--unshare-uts", "--die-with-parent",
                       "--new-session", "--cap-drop", "ALL", "--tmpfs", "/"]
    if phase == "compiler":
        argv += ["--unshare-net"]
    for host in ("/usr", "/etc", "/run", "/sys"):
        argv += ["--ro-bind", host, host]
    for name in ("bin", "sbin", "lib", "lib64"):
        argv += ["--symlink", "usr/" + name, "/" + name]
    argv += ["--ro-bind", str(ROOT), str(ROOT), "--bind", str(paths.root), str(paths.root),
             "--proc", "/proc", "--dev", "/dev", "--dir", "/tmp"]
    if phase == "bootstrap":
        argv += ["--bind", str(paths.github_env), str(paths.github_env)]
    argv += ["--chdir", str(ROOT), "--clearenv"]
    for key, value in environment.items():
        argv += ["--setenv", key, value]
    return [*argv, "--info-fd", str(owner.info_write), "--block-fd", str(owner.block_read),
            "--", "/usr/bin/python3", "-I", "-S", "-c", program]


def phase_json(path: Path, maximum: int, deadline: float) -> dict[str, object]:
    descriptor: int = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
    try:
        observed: os.stat_result = os.fstat(descriptor)
        require(stat.S_ISREG(observed.st_mode) and observed.st_uid == os.getuid()
                and observed.st_nlink == 1 and observed.st_size <= maximum,
                "Phase output custody/extent differs")
        raw: bytes = _retention_bytes(descriptor, maximum, deadline)
    finally:
        os.close(descriptor)
    return object_record(json.loads(raw.decode("utf-8"), object_pairs_hook=retirement._unique_object,
                                    parse_constant=retirement._nonfinite))


def consume_phase(paths: MethodPaths, phase: str, deadline: float) -> None:
    """Read actual phase outputs after physical retirement, before next ARM."""
    if phase == 'bootstrap':
        require(_retained_json(paths.root, 'windows-target-strict-fixtures.json', 4 * 1024 ** 2, deadline)['status'] == 'passed', 'Strict compiler controls did not pass')
    elif phase == 'advisories':
        receipt: dict[str, object] = _retained_json(paths.root, 'ui-m0-metadata.json', 8 * 1024 ** 2, deadline)
        require(type(receipt['schema_version']) is int and receipt['schema_version'] == 1 and (type(receipt['exit_code']) is int) and (receipt['exit_code'] == 0) and (receipt['cargo_home'] == str(paths.root / 'ui-m0-metadata')), 'Advisory output differs')
    elif phase == 'dependencies':
        for name in ('windows-target-dependencies.json', 'windows-target-ke-dependencies.json'):
            require(_retained_json(paths.root, name, 4 * 1024 ** 2, deadline)['status'] == 'passed', 'Dependency row did not pass')
        receipt = _retained_json(paths.root, 'tools/resource-receipt.json', 4 * 1024 ** 2, deadline)
        require(receipt['status'] == 'RESOURCE_TOOL_BYTES_PREPARED' and receipt['tool_policy_sha256'] == _retention_path_hash(POLICY, 65536, deadline), 'Resource-tool output differs')
        policy: dict[str, object] = _retained_json(POLICY.parent, POLICY.name, 65536, deadline)
        for package in packages(policy):
            for member in package.members:
                require(_retention_path_hash(paths.root / 'tools/complete' / member.destination, MAX_EXPANDED, deadline) == member.sha256, 'Published tool bytes differ at consumption')
    elif phase == 'sdk':
        inventory: dict[str, object] = _retained_json(paths.root, 'scratch/libraries.json', 16 * 1024 ** 2, deadline)
        require(inventory['acquisition_receipt_sha256'] == _retention_path_hash(paths.payload / 'receipt.json', 2 * 1024 ** 2, deadline) and bool(project_library_files_for_consumer(inventory['files'])), 'SDK projection changed before consumption')
    elif phase == 'compiler':
        require(_retained_json(paths.root, 'scratch/windows-target.json', 4 * 1024 ** 2, deadline)['status'] == 'passed', 'Complete Windows row did not pass')
    else:
        raise ValueError('Unknown closed Windows phase')


def admit_retirement_controls(runner: Path, deadline: float) -> None:
    """Bind the prerequisite controls to this owner, tools and current host."""
    report: dict[str, object] = phase_json(runner / "windows-target-retirement.json", 65536, deadline)
    require(report["status"] == "qualified"
            and report["scope"] == "linux-namespace-retirement-mechanism-only",
            "Shared lifecycle controls are unqualified")
    cases: object = report["cases"]
    require(type(cases) is list and len(cast(list[object], cases)) == len(retirement.CASES),
            "Shared lifecycle control roster differs")
    rows: list[dict[str, object]] = [object_record(value) for value in cast(list[object], cases)]
    require(tuple(row["case"] for row in rows) == retirement.CASES
            and all(row["status"] == "PASS" for row in rows), "Shared lifecycle controls incomplete")
    identity: dict[str, object] = object_record(report["identity"])
    source: Path = Path(retirement.__file__).resolve(strict=True)
    for key, path in (("source_sha256", source),
                      ("tests_sha256", source.with_name("test_namespace_retirement.py")),
                      ("bwrap_sha256", Path("/usr/bin/bwrap").resolve(strict=True)),
                      ("python_sha256", Path("/usr/bin/python3").resolve(strict=True))):
        require(identity[key] == retirement._file_hash(path, 67108864),
                "Shared lifecycle control identity changed")
    require(identity["uid"] == os.getuid() and identity["gid"] == os.getgid()
            and identity["kernel"] == os.uname().release[:256]
            and identity["parent_pid_namespace"] == os.stat("/proc/self/ns/pid").st_ino,
            "Shared lifecycle control environment changed")


def project_library_files_for_consumer(value: object) -> dict[str, str]:
    files: dict[str, object] = object_record(value)
    require(0 < len(files) <= 65536, "Projected library count differs")
    result: dict[str, str] = {}
    for key, item in files.items():
        result[safe_relative(key)] = digest(item)
    require(all(any(name.startswith(prefix + "/") for name in result) for prefix in SUFFIXES),
            "Projected library tree is missing")
    return result


def parent_mount(path: Path, limits: str, deadline: float) -> None:
    require(path.resolve(strict=True) == path and stat.S_ISDIR(path.lstat().st_mode),
            "Mount target must be a precreated canonical directory")
    remaining: float = min(20.0, deadline - time.monotonic())
    require(remaining > 0, "Preparation deadline exhausted")
    options: str = limits + f",nodev,nosuid,noexec,mode=700,uid={os.getuid()},gid={os.getgid()}"
    subprocess.run(["/usr/bin/sudo", "/usr/bin/mount", "-t", "tmpfs", "-o", options,
                    "tmpfs", str(path)], timeout=remaining, check=True)
    subprocess.run(["/usr/bin/sudo", "/usr/bin/mount", "--make-private", "--", str(path)],
                   timeout=min(20.0, max(0.001, deadline - time.monotonic())), check=True)


def cleanup_method(paths: MethodPaths, original: tuple[int, int], owners: list[retirement.OwnedCase], mounts: list[Path], deadline: float) -> bool:
    """No unmount/removal without every actual init ACK + monitor reap.

    Unknown identity/retirement or failed mount observation retains ALL resources.
    Original phase status belongs to the caller and is never rewritten here.
    """
    for owner in owners:
        retirement._cleanup(owner, deadline)
        retirement.require_retired(owner)
        retirement.require_evidence(owner)
    check_retained_evidence(deadline, allow_pending_final=True)
    _retention_check(deadline)
    observed: os.stat_result = _retention_io(deadline, paths.root.lstat)
    require((observed.st_dev, observed.st_ino) == original and _retention_io(deadline, paths.root.resolve, strict=True) == paths.root, 'Method root identity changed')
    quota: ModuleType = _retention_io(deadline, load, Path(__file__).with_name('check_xwin_quota.py'), 'method_cleanup_mounts')
    for path in reversed(mounts):
        for owner in owners:
            retirement.require_evidence(owner)
        check_retained_evidence(deadline, allow_pending_final=True)
        require(time.monotonic() < deadline, 'Cleanup deadline exhausted')
        mounted: bool = _retention_io(deadline, path.is_mount)
        _retention_check(deadline)
        if mounted:
            _retention_check(deadline)
            subprocess.run(['/usr/bin/sudo', '/usr/bin/umount', '--', str(path)], timeout=min(90.0, deadline - time.monotonic()), check=True)
        _retention_check(deadline)
        quota.assert_unmounted(path)
        _retention_check(deadline)
    for owner in owners:
        retirement.require_evidence(owner)
    check_retained_evidence(deadline, allow_pending_final=True)
    _retention_check(deadline)
    quota.assert_unmounted(paths.root)
    _retention_check(deadline)
    require(shutil.rmtree.avoids_symlink_attacks, 'Descriptor-anchored cleanup unavailable')
    _retention_check(deadline)
    shutil.rmtree(paths.root)
    _retention_check(deadline)
    for owner in owners:
        retirement.close_operation(owner)
    return True


def run_closed_phase(paths: MethodPaths, phase: str, owners: list[retirement.OwnedCase], parent: retirement.ProcStatus, parent_namespace: int, work_deadline: float, cleanup_deadline: float, evidence: EvidenceStore) -> retirement.OwnedCase:
    evidence.deadline = cleanup_deadline
    _retention_check(cleanup_deadline)
    _retention_check(work_deadline)
    if owners:
        retirement.require_transition(owners[-1])
        for relative, row in evidence.files.items():
            evidence.verify_file(relative, row)
    owner: retirement.OwnedCase = retirement.OwnedCase(paths.root, evidence_required=True)
    owners.append(owner)
    retirement.launch_operation(owner, lambda item: phase_argv(paths, phase, item), parent, parent_namespace, min(work_deadline, time.monotonic() + 3.0), environment={'PATH': '/usr/bin:/bin', 'LANG': 'C.UTF-8'}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    _retention_check(work_deadline)
    retirement.arm_operation(owner)
    _retention_check(work_deadline)
    status: int = retirement.finish_operation(owner, work_deadline, cleanup_deadline)
    if status == 0:
        try:
            retirement.consume_operation(owner, lambda: consume_phase(paths, phase, cleanup_deadline))
        except (OSError, ValueError, KeyError, RuntimeError, retirement.Refusal):
            evidence.capture(paths, phase, owner, success=False)
            owner.evidence_ack = False
            raise
    evidence.capture(paths, phase, owner, success=status == 0)
    if status == 0:
        _retention_check(cleanup_deadline)
        retirement.require_transition(owner)
    return owner


def run_closed_method() -> dict[str, object]:
    """Future hosted-only route. This source does not admit its own dispatch."""
    require(os.environ.get('GITHUB_ACTIONS') == 'true' and os.environ.get('RUNNER_ENVIRONMENT') == 'github-hosted' and (os.environ.get('RUNNER_OS') == 'Linux') and (os.getuid() == os.geteuid() != 0), 'Ordinary hosted Linux owner required')
    runner: Path = Path(os.environ['RUNNER_TEMP'])
    github_env: Path = Path(os.environ['GITHUB_ENV'])
    require(runner.is_absolute() and runner.resolve(strict=True) == runner and (not runner.is_relative_to(ROOT)), 'Canonical external RUNNER_TEMP required')
    require(github_env.is_absolute() and github_env.resolve(strict=True) == github_env and stat.S_ISREG(github_env.lstat().st_mode) and (github_env.lstat().st_uid == os.getuid()), 'Pre-existing canonical GITHUB_ENV file required')
    raw_deadline: str = os.environ['WINDOWS_PREPARATION_DEADLINE']
    require(raw_deadline.isascii() and raw_deadline.isdecimal(), 'Invalid preparation deadline')
    remaining: float = int(raw_deadline) - time.clock_gettime(time.CLOCK_BOOTTIME)
    require(0 < remaining <= 2700.0, 'Aggregate preparation allowance exhausted')
    preparation_deadline: float = time.monotonic() + remaining
    admit_retirement_controls(runner, preparation_deadline)
    whole_deadline: float = preparation_deadline + 1500.0
    cleanup_deadline: float = preparation_deadline + 300.0
    root: Path = Path(tempfile.mkdtemp(prefix='windows-target-owned-', dir=runner))
    paths: MethodPaths = MethodPaths(root, github_env)
    original_info: os.stat_result = root.lstat()
    original: tuple[int, int] = (original_info.st_dev, original_info.st_ino)
    evidence: EvidenceStore | None = None
    owners: list[retirement.OwnedCase] = []
    mounts: list[Path] = []
    report: dict[str, object] = {'status': 'incomplete', 'exit_code': 1, 'first_failure': None, 'phases': [], 'cleanup_complete': False, 'retained_root': str(root), 'retained_root_identity': list(original), 'evidence_root': str(evidence_root(cleanup_deadline)), 'retained_sdk_export': False}
    rows: list[dict[str, object]] = []
    primary: int = 1
    try:
        evidence = EvidenceStore.create(evidence_root(cleanup_deadline), root, cleanup_deadline)
        evidence.copy(runner, 'windows-target-retirement.json', 'retirement.json', 65536)
        for directory in (root / 'tmp', root / 'home', root / 'tools', paths.profile, paths.payload, paths.probe, paths.metadata, paths.scratch):
            directory.mkdir(mode=448)
        for path, limits in ((paths.metadata, 'size=512m,nr_inodes=16384'), (paths.probe, 'size=1m,nr_inodes=16'), (paths.payload, 'size=2g,nr_inodes=65536')):
            mounts.append(path)
            parent_mount(path, limits, preparation_deadline)
        proc: int = os.open('/proc/self', os.O_PATH | os.O_DIRECTORY | os.O_CLOEXEC)
        try:
            parent: retirement.ProcStatus = retirement.parse_status(retirement._read_at(proc, 'status', retirement.STATUS_LIMIT))
            parent_namespace: int = os.stat('ns/pid', dir_fd=proc).st_ino
        finally:
            os.close(proc)
        for phase in PHASE_PROGRAMS:
            work_deadline: float = preparation_deadline
            if phase == 'compiler':
                require(time.monotonic() < preparation_deadline, 'Preparation deadline exhausted')
                work_deadline = time.monotonic() + 1200.0
                cleanup_deadline = min(work_deadline + 300.0, whole_deadline)
            require(time.monotonic() < work_deadline, 'Phase work deadline exhausted')
            owner: retirement.OwnedCase = run_closed_phase(paths, phase, owners, parent, parent_namespace, work_deadline, cleanup_deadline, evidence)
            status: int | None = owner.phase_returncode
            require(status is not None, 'Phase outcome unavailable')
            rows.append({'phase': phase, 'original_exit': status, 'cleanup_ack': owner.cleanup_ack, 'monitor_reaped': owner.monitor_reaped, 'consumer_ack': owner.consumer_ack, 'output_bytes': owner.phase_output_bytes, 'output_prefix_hex': owner.phase_output_prefix.hex()})
            primary = status if status >= 0 else 128 - status
            if status != 0:
                report['first_failure'] = 'phase-' + phase
                break
        if len(rows) == len(PHASE_PROGRAMS) and primary == 0:
            report['status'] = 'passed'
    except (OSError, ValueError, KeyError, RuntimeError, retirement.Refusal, subprocess.SubprocessError):
        if owners and owners[-1].phase_returncode not in (None, 0):
            status = owners[-1].phase_returncode
            primary = status if status >= 0 else 128 - status
        elif primary == 0:
            primary = 1
        report['first_failure'] = report['first_failure'] or 'method-operation'
    finally:
        try:
            require(evidence is not None, 'Evidence creation incomplete')
            evidence.deadline = cleanup_deadline
            _retention_check(cleanup_deadline)
            snapshot: dict[str, object] = {**report, 'phases': [{'phase': phase, 'original_exit': owner.phase_returncode, 'failure': owner.first_failure, 'evidence_ack': owner.evidence_ack} for phase, owner in zip(PHASE_PROGRAMS, owners)], 'exit_code': primary, 'cleanup_pending': True, 'scope': 'pre-cleanup-method-outcome'}
            evidence.write('method-outcome.json', (json.dumps(snapshot, sort_keys=True, allow_nan=False) + '\n').encode('utf-8'), JSON_LIMIT)
            evidence.seal()
            complete: bool = cleanup_method(paths, original, owners, mounts, cleanup_deadline)
            report['cleanup_complete'] = complete
            if complete:
                report['retained_root'] = None
        except (OSError, ValueError, RuntimeError, retirement.Refusal, subprocess.SubprocessError):
            report['status'] = 'incomplete'
            report['first_failure'] = report['first_failure'] or 'cleanup-operation'
            if primary == 0:
                primary = 1
        rows = [{'phase': phase, 'original_exit': owner.phase_returncode, 'cleanup_ack': owner.cleanup_ack, 'monitor_reaped': owner.monitor_reaped, 'consumer_ack': owner.consumer_ack, 'evidence_ack': owner.evidence_ack, 'failure': owner.first_failure, 'output_bytes': owner.phase_output_bytes, 'output_prefix_hex': owner.phase_output_prefix.hex()} for phase, owner in zip(PHASE_PROGRAMS, owners)]
    report['phases'] = rows
    report['exit_code'] = primary
    report['_retention_deadline'] = cleanup_deadline
    if primary != 0:
        report['status'] = 'incomplete'
    return report


if __name__ == "__main__":
    raise SystemExit(main())
