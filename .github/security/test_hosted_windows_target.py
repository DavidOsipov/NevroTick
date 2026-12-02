"""Discriminating offline controls for the hosted Windows compiler method.

Resource boundaries retain their earlier controls. Shared-operation controls
replace the retired outer-monitor/shell-cleanup harness. Discovery executes no
SDK/full compiler row and grants no namespace, Windows or product qualification.
"""
from __future__ import annotations

import copy
import ast
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import textwrap
import time
from types import ModuleType
import unittest
from unittest import mock

ROOT: Path = Path(__file__).resolve().parents[2]
MODULE_PATH: Path = Path(__file__).with_name("hosted_windows_target.py")
SPEC = importlib.util.spec_from_file_location("hosted_windows_target_controls", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
METHOD: ModuleType = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = METHOD
SPEC.loader.exec_module(METHOD)
POLICY: dict[str, object] = json.loads(Path(__file__).with_name("windows-target-tools.json").read_text())
HASH: str = hashlib.sha256(b"library").hexdigest()


def ar_member(name: str, body: bytes) -> bytes:
    header: bytes = (f"{name + '/':<16}{0:<12}{0:<6}{0:<6}{100644:<8}{len(body):<10}`\n").encode("ascii")
    assert len(header) == 60
    return header + body + (b"\n" if len(body) % 2 else b"")


class ResourceArchiveControls(unittest.TestCase):
    def test_policy_has_exact_existing_verifier_binary_answers(self) -> None:
        packages: tuple = METHOD.packages(POLICY)
        self.assertEqual({package.name for package in packages}, {"llvm-22", "libllvm22"})
        members: dict[str, tuple[int, str]] = {
            member.destination: (member.size, member.sha256)
            for package in packages for member in package.members
        }
        self.assertEqual(members["bin/llvm-rc"], (
            202112, "4bc604021aa8f408dfe212ae1de12b785e60d914f19e9ade02333d842135556e"))
        self.assertEqual(members["lib/libLLVM.so.22.1"], (
            149344344, "3f02d721ee01ce618a2317fe5552ab3bbd44331cd6d65e602dae2876fbf35e2e"))
        # Read the real verifier as inert source, without importing or running it.
        tree: ast.Module = ast.parse((ROOT / "scripts/verify.py").read_text())
        assignments: list[ast.Assign] = [node for node in tree.body if isinstance(node, ast.Assign)
                                         and any(isinstance(target, ast.Name)
                                                 and target.id == "WINDOWS_UI_TOOL_PINS" for target in node.targets)]
        self.assertEqual(len(assignments), 1)
        self.assertIsInstance(assignments[0].value, ast.Dict)
        values: list[ast.expr] = assignments[0].value.values
        self.assertEqual(members["bin/llvm-rc"], ast.literal_eval(values[0]))
        self.assertEqual(members["lib/libLLVM.so.22.1"], ast.literal_eval(values[1]))

    def test_policy_rejects_boolean_budget_duplicate_and_escape(self) -> None:
        for field, replacement in (("bytes", True), ("member_count", 513),
                                   ("url", "https://example.invalid/tool.deb")):
            policy: dict = copy.deepcopy(POLICY)
            policy["packages"][0][field] = replacement
            with self.subTest(field=field), self.assertRaises(ValueError):
                METHOD.packages(policy)
        for replacement in ("../bin/llvm-rc", "/bin/llvm-rc", "bin\\llvm-rc", "lib/libLLVM.so.22.1"):
            policy = copy.deepcopy(POLICY)
            policy["packages"][0]["members"][0]["destination"] = replacement
            with self.subTest(path=replacement), self.assertRaises(ValueError):
                METHOD.packages(policy)

    def test_carrier_selects_data_and_rejects_duplicate_truncation_and_scripts(self) -> None:
        data: bytes = b"!<arch>\n" + ar_member("debian-binary", b"2.0\n")
        data += ar_member("control.tar.xz", b"inert-script-carrier") + ar_member("data.tar.zst", b"zstd-data")
        self.assertEqual(METHOD.ar_payload(data), b"zstd-data")
        for malformed in (data[:-1], data + ar_member("data.tar.zst", b"duplicate"),
                          data + ar_member("postinst", b"forbidden"), data + b"x"):
            with self.subTest(size=len(malformed)), self.assertRaises(ValueError):
                METHOD.ar_payload(malformed)

    def fixture(self, *, duplicate: bool = False, linked: bool = False,
                wrong_body: bool = False) -> tuple[io.BytesIO, object]:
        stream: io.BytesIO = io.BytesIO()
        body: bytes = b"resource-tool"
        member: object = METHOD.Member("./usr/bin/tool", "bin/llvm-rc", len(body), hashlib.sha256(body).hexdigest())
        count: int = 2 if duplicate else 1
        with tarfile.open(fileobj=stream, mode="w") as archive:
            for _ in range(count):
                info: tarfile.TarInfo = tarfile.TarInfo("./usr/bin/tool")
                info.size = len(body)
                if linked:
                    info.type = tarfile.SYMTYPE
                    info.linkname = "/outside"
                    info.size = 0
                archive.addfile(info, io.BytesIO(b"x" * len(body) if wrong_body else body) if not linked else None)
        stream.seek(0)
        package: object = METHOD.Package("fixture", "https://example.invalid", 1, HASH,
                                         len(body) * count, count, (member,))
        return stream, package

    def test_exact_regular_member_with_neighboring_refusals(self) -> None:
        stream: io.BytesIO
        package: object
        stream, package = self.fixture()
        self.assertEqual(METHOD.selected_members(stream, package), {"./usr/bin/tool": b"resource-tool"})
        for arguments in ({"duplicate": True}, {"linked": True}, {"wrong_body": True}):
            stream, package = self.fixture(**arguments)
            with self.subTest(arguments=arguments), self.assertRaises(ValueError):
                METHOD.selected_members(stream, package)


@unittest.skipUnless(sys.platform == "linux", "Actual Linux publication and anchored cleanup required")
class ToolPublicationControls(unittest.TestCase):
    def exercise(self, failure: str | None) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            destination: Path = root / "complete"
            policy: dict = copy.deepcopy(POLICY)
            license_body: bytes = b"license with exception retained separately"
            policy["apache_license"]["bytes"] = len(license_body)
            policy["apache_license"]["sha256"] = hashlib.sha256(license_body).hexdigest()
            admitted: bytes = json.dumps(policy).encode()
            packages: list = []
            carriers: dict[str, bytes] = {}
            decoded: dict[bytes, bytes] = {}
            for index, relative in enumerate(("bin/llvm-rc", "lib/libLLVM.so.22.1")):
                body: bytes = ("member-" + str(index)).encode()
                member: object = METHOD.Member("./selected-" + str(index), relative, len(body), hashlib.sha256(body).hexdigest())
                stream: io.BytesIO = io.BytesIO()
                with tarfile.open(fileobj=stream, mode="w") as archive:
                    info: tarfile.TarInfo = tarfile.TarInfo(member.path)
                    info.size = len(body)
                    archive.addfile(info, io.BytesIO(body))
                compressed: bytes = ("compressed-" + str(index)).encode()
                decoded[compressed] = stream.getvalue()
                carrier: bytes = b"!<arch>\n" + ar_member("debian-binary", b"2.0\n")
                carrier += ar_member("control.tar.xz", b"inert") + ar_member("data.tar.zst", compressed)
                name: str = "fixture-" + str(index)
                carriers[name] = carrier
                packages.append(METHOD.Package(name, name, len(carrier), hashlib.sha256(carrier).hexdigest(),
                                               len(body), 1, (member,)))
            primary: RuntimeError = RuntimeError("selected collaborator failure")
            reads: list[Path] = []

            def read(path: Path, _maximum: int) -> bytes:
                reads.append(path)
                if path == METHOD.POLICY:
                    return admitted
                if str(path) == "/usr/share/common-licenses/Apache-2.0":
                    if failure == "license":
                        raise primary
                    return license_body
                return path.read_bytes()

            def download(url: str, path: Path, _expected: str, **_limits: object) -> dict:
                if failure == "later-package" and url == "fixture-1":
                    raise primary
                path.write_bytes(carriers[url])
                return {}

            real_run = subprocess.run
            real_load = METHOD.load
            real_fresh = METHOD.fresh_file

            def run(command: list[str], **options: object) -> subprocess.CompletedProcess:
                if command[0] != "/usr/bin/prlimit":
                    return real_run(command, **options)
                if failure == "decode-timeout":
                    raise subprocess.TimeoutExpired(command, 45)
                options["stdout"].write(decoded[options["input"]])
                return subprocess.CompletedProcess(command, 1 if failure == "decode-refusal" else 0)

            def fresh(path: Path, body: bytes, mode: int = 0o400) -> None:
                if failure == "write" and path.name == "libLLVM.so.22.1":
                    raise primary
                real_fresh(path, body, mode)

            bounded: mock.Mock = mock.Mock()
            bounded.bounded_file_bytes.side_effect = read
            bounded.download_to_file.side_effect = download
            readback: mock.Mock = mock.Mock()
            readback.decode_json.side_effect = json.loads

            def load(path: Path, name: str) -> object:
                if name == "target_bounded":
                    return bounded
                if name == "target_readback":
                    return readback
                return real_load(path, name)

            with mock.patch.object(METHOD, "load", side_effect=load), \
                    mock.patch.object(METHOD, "packages", return_value=tuple(packages)), \
                    mock.patch.object(METHOD.subprocess, "run", side_effect=run), \
                    mock.patch.object(METHOD, "fresh_file", side_effect=fresh):
                if failure is None:
                    result: dict = METHOD.acquire_tools(destination)
                    self.assertEqual(result["tool_policy_sha256"], hashlib.sha256(admitted).hexdigest())
                    self.assertEqual(reads.count(METHOD.POLICY), 1)
                    self.assertEqual((destination / "bin/llvm-rc").read_bytes(), b"member-0")
                    self.assertEqual((destination / "lib/libLLVM.so.22.1").read_bytes(), b"member-1")
                    self.assertEqual((destination / "notices/Apache-2.0").read_bytes(), license_body)
                else:
                    with self.assertRaises((RuntimeError, ValueError, subprocess.TimeoutExpired)) as captured:
                        METHOD.acquire_tools(destination)
                    if failure in ("license", "later-package", "write"):
                        self.assertIs(captured.exception, primary)
                    self.assertFalse(destination.exists())
            retained: list[Path] = list(root.glob(".windows-tools-*"))
            self.assertEqual(len(retained), 0 if failure in (None, "license") else 1)

    def test_healthy_publication_uses_exact_admitted_policy_bytes(self) -> None:
        self.exercise(None)

    def test_failures_preserve_primary_and_defer_staging_until_parent_ack(self) -> None:
        for failure in ("later-package", "decode-refusal", "decode-timeout", "license", "write"):
            with self.subTest(failure=failure):
                self.exercise(failure)


class LibraryProjectionControls(unittest.TestCase):
    def inventory(self) -> dict[str, dict[str, object]]:
        return {"splat/" + suffix + "/library.lib": {"bytes": 7, "sha256": HASH}
                for suffix in METHOD.SUFFIXES} | {"provenance/input.json": {"bytes": 0, "sha256": HASH}}

    def test_projection_preserves_all_selected_files_and_original(self) -> None:
        inventory: dict[str, dict[str, object]] = self.inventory()
        original: dict = copy.deepcopy(inventory)
        expected: dict[str, str] = {suffix + "/library.lib": HASH for suffix in METHOD.SUFFIXES}
        self.assertEqual(METHOD.project_library_files(inventory), expected)
        self.assertEqual(inventory, original)
        inventory["splat/sdk/lib/um/x86_64/nested/another.lib"] = {"bytes": 1, "sha256": HASH}
        self.assertEqual(len(METHOD.project_library_files(inventory)), 4)

    def test_missing_tree_bad_hash_escape_and_boolean_are_rejected(self) -> None:
        for mode in ("missing", "digest", "escape", "boolean"):
            inventory: dict[str, dict[str, object]] = self.inventory()
            selected: str = "splat/crt/lib/x86_64/library.lib"
            if mode == "missing":
                del inventory[selected]
            elif mode == "digest":
                inventory[selected]["sha256"] = "a" * 63
            elif mode == "escape":
                inventory["splat/crt/lib/x86_64/../outside"] = {"bytes": 0, "sha256": HASH}
            else:
                inventory[selected]["bytes"] = True
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                METHOD.project_library_files(inventory)

    @unittest.skipUnless(sys.platform == "linux", "Actual POSIX no-follow descriptors required")
    def test_fresh_output_rejects_existing_file_and_link(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            target: Path = root / "output.json"
            METHOD.fresh_file(target, b"admitted")
            self.assertEqual(target.read_bytes(), b"admitted")
            with self.assertRaises(FileExistsError):
                METHOD.fresh_file(target, b"replacement")
            link: Path = root / "linked.json"
            link.symlink_to(target)
            with self.assertRaises(FileExistsError):
                METHOD.fresh_file(link, b"replacement")
            self.assertEqual(target.read_bytes(), b"admitted")

    @unittest.skipUnless(sys.platform == "linux", "Actual POSIX no-follow descriptors required")
    def test_inventory_contract_releases_lock_before_independent_readback(self) -> None:
        """Use real descriptors and the actual projection, control only SDK policy."""
        import fcntl

        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            profile: Path = root / "profile"
            payload: Path = profile / "payload"
            cache: Path = payload / "cache"
            cache.mkdir(parents=True)
            (profile / ".owner.lock").write_bytes(b"owner")
            declared: dict = {"schema_version": 1, "files": self.inventory()}
            inventory_bytes: bytes = json.dumps(declared).encode()
            (payload / "inventory.json").write_bytes(inventory_bytes)
            receipt: dict = {"inventory": {"bytes": len(inventory_bytes), "file_count": len(declared["files"]),
                                          "sha256": hashlib.sha256(inventory_bytes).hexdigest()}}
            receipt_bytes: bytes = json.dumps(receipt).encode()
            (payload / "receipt.json").write_bytes(receipt_bytes)
            observations: dict[str, object] = {
                "receipt_sha256": hashlib.sha256(receipt_bytes).hexdigest(),
                "inventory_sha256": hashlib.sha256(inventory_bytes).hexdigest()}
            checks: list[str] = []

            def check(_profile: Path, _receipt: Path) -> dict[str, object]:
                with (profile / ".owner.lock").open("rb") as owner:
                    fcntl.flock(owner, fcntl.LOCK_EX | fcntl.LOCK_NB)
                checks.append("independent")
                return observations.copy()

            def owner_lock(descriptor: int) -> int:
                owner: int = os.open(".owner.lock", os.O_RDWR, dir_fd=descriptor)
                fcntl.flock(owner, fcntl.LOCK_EX | fcntl.LOCK_NB)
                return owner

            def read_at(descriptor: int, relative: str, maximum: int) -> bytes:
                source: int = os.open(relative, os.O_RDONLY | os.O_NOFOLLOW, dir_fd=descriptor)
                try:
                    return os.read(source, maximum + 1)
                finally:
                    os.close(source)

            primitive: mock.Mock = mock.Mock()
            primitive.check.side_effect = check
            primitive.lock_owner.side_effect = owner_lock
            primitive.read_at.side_effect = read_at
            primitive.decode_json.side_effect = json.loads
            primitive.HOSTED.inventory.return_value = declared["files"]
            output: Path = root / "libraries.json"
            with mock.patch.object(METHOD, "load", return_value=primitive):
                result: dict = METHOD.derive_inventory(profile, payload / "receipt.json", output)
            self.assertEqual(checks, ["independent", "independent"])
            self.assertEqual(result["status"], "WINDOWS_LIBRARY_PROJECTION_OK")
            self.assertEqual(json.loads(output.read_bytes())["acquisition_receipt_sha256"], observations["receipt_sha256"])
            self.assertEqual((payload / "inventory.json").read_bytes(), inventory_bytes)
            primitive.HOSTED.inventory.return_value = self.inventory() | {"unexpected": {"bytes": 0, "sha256": HASH}}
            with mock.patch.object(METHOD, "load", return_value=primitive), self.assertRaisesRegex(ValueError, "Full cache parity"):
                METHOD.derive_inventory(profile, payload / "receipt.json", root / "refused.json")
            self.assertFalse((root / "refused.json").exists())


class SharedOperationControls(unittest.TestCase):
    def paths(self) -> object:
        return METHOD.MethodPaths(Path('/runner/owned'), Path('/runner/github-env'))

    def test_closed_sdk_group_has_one_namespace_and_parent_only_mounts(self) -> None:
        source: str = METHOD.PHASE_PROGRAMS['sdk']
        self.assertLess(source.index('scripts/setup-xwin.py'), source.index('check_xwin_hosted_receipt.py'))
        self.assertLess(source.index('check_xwin_hosted_receipt.py'), source.index('hosted_windows_target.py inventory'))
        self.assertNotIn('bwrap', source)
        self.assertNotIn('sudo', source)
        self.assertEqual(tuple(METHOD.PHASE_PROGRAMS), ('bootstrap', 'advisories', 'dependencies', 'sdk', 'compiler'))

    def test_bootstrap_network_env_append_and_owned_tmp_are_reachable(self) -> None:
        owner: object = METHOD.retirement.OwnedCase(Path('/runner/owned'))
        owner.info_write, owner.block_read = 11, 12
        argv: list[str] = METHOD.phase_argv(self.paths(), 'bootstrap', owner)
        self.assertNotIn('--unshare-net', argv)
        self.assertNotIn('--ro-bind / /', ' '.join(argv))
        bind_index: int = argv.index('--bind')
        self.assertEqual(argv[bind_index + 1:bind_index + 3], ['/runner/owned', '/runner/owned'])
        self.assertIn('/runner/github-env', argv)
        environment: dict[str, str] = METHOD.phase_environment(self.paths(), 'compiler')
        self.assertEqual(environment['TMPDIR'], '/runner/owned/tmp')
        self.assertEqual(environment['RUNNER_TEMP'], '/runner/owned')
        self.assertNotIn('GITHUB_ENV', environment)
        with self.assertRaises(ValueError):
            METHOD.phase_environment(self.paths(), 'arbitrary-payload')

    def test_windows_phase_uses_shared_launch_arm_finish_consume_transition(self) -> None:
        events: list[str] = []
        shared: object = METHOD.retirement
        def launch(owner: object, *_args: object, **_kwargs: object) -> tuple[object, int]:
            events.append('launch')
            return object(), 1
        def finish(owner: object, *_args: object) -> int:
            events.append('finish')
            owner.phase_returncode = 0
            return 0
        def consume(owner: object, callback: object) -> None:
            events.append('consume')
            callback()
            owner.consumer_ack = True
        with mock.patch.object(shared, 'launch_operation', side_effect=launch), \
             mock.patch.object(shared, 'arm_operation', side_effect=lambda _owner: events.append('arm')), \
             mock.patch.object(shared, 'finish_operation', side_effect=finish), \
             mock.patch.object(shared, 'consume_operation', side_effect=consume), \
             mock.patch.object(shared, 'require_transition', side_effect=lambda _owner: events.append('transition')), \
             mock.patch.object(METHOD, 'consume_phase', side_effect=lambda *_args: events.append('actual-output')):
            METHOD.run_closed_phase(self.paths(), 'sdk', [], object(), 1, time.monotonic() + 10.0, time.monotonic() + 20.0, mock.Mock())
        self.assertEqual(events, ['launch', 'arm', 'finish', 'consume', 'actual-output', 'transition'])

    def test_original_nonzero_phase_status_never_consumes_or_transitions(self) -> None:
        shared: object = METHOD.retirement
        def finish(owner: object, *_args: object) -> int:
            owner.phase_returncode = 23
            return 23
        with mock.patch.object(shared, 'launch_operation'), \
             mock.patch.object(shared, 'arm_operation'), \
             mock.patch.object(shared, 'finish_operation', side_effect=finish), \
             mock.patch.object(shared, 'consume_operation') as consume, \
             mock.patch.object(shared, 'require_transition') as transition:
            owner: object = METHOD.run_closed_phase(self.paths(), 'compiler', [], object(), 1, time.monotonic() + 10.0, time.monotonic() + 20.0, mock.Mock())
        self.assertEqual(owner.phase_returncode, 23)
        consume.assert_not_called()
        transition.assert_not_called()

    def test_unknown_ack_never_reaches_unmount_or_recursive_removal(self) -> None:
        shared: object = METHOD.retirement
        owner: object = shared.OwnedCase(Path('/runner/owned'))
        with mock.patch.object(shared, '_cleanup'), \
             mock.patch.object(shared, 'require_retired', side_effect=shared.Refusal('retirement-consumer-refused')), \
             mock.patch.object(METHOD.subprocess, 'run') as run, \
             mock.patch.object(METHOD.shutil, 'rmtree') as remove:
            with self.assertRaises(shared.Refusal):
                METHOD.cleanup_method(self.paths(), (1, 2), [owner], [Path('/runner/owned/profile/payload')], 20.0)
        run.assert_not_called()
        remove.assert_not_called()

    def test_missing_sdk_tree_retains_valid_neighbor(self) -> None:
        files: dict[str, str] = {prefix + '/answer.lib': 'a' * 64 for prefix in METHOD.SUFFIXES}
        self.assertEqual(METHOD.project_library_files_for_consumer(files), files)
        del files['sdk/lib/ucrt/x86_64/answer.lib']
        with self.assertRaises(ValueError):
            METHOD.project_library_files_for_consumer(files)


@unittest.skipUnless(os.environ.get('NEVROTICK_WINDOWS_METHOD_QUALIFY') == '1',
                     'Separate explicit real phase-failure lifecycle qualification')
class SharedPhaseFailureQualification(unittest.TestCase):
    def test_real_phase_exit23_is_preserved_without_continuation(self) -> None:
        shared: object = METHOD.retirement
        METHOD.admit_retirement_controls(Path(os.environ['RUNNER_TEMP']), METHOD._inspection_deadline())
        proc: int = os.open('/proc/self', os.O_PATH | os.O_DIRECTORY | os.O_CLOEXEC)
        try:
            parent: object = shared.parse_status(shared._read_at(proc, 'status', shared.STATUS_LIMIT))
            namespace: int = os.stat('ns/pid', dir_fd=proc).st_ino
        finally:
            os.close(proc)
        began: float = time.monotonic()
        result: object = shared._run_case(
            'phase-failure', Path('/usr/bin/bwrap'), Path('/usr/bin/python3'),
            parent, namespace, began + 12.0, began + 30.0)
        self.assertEqual(result.status, 'PASS', result)
        self.assertEqual(result.monitor_returncode_before_cleanup, 23)
        self.assertTrue(result.cleanup_ack and result.monitor_reaped and result.directory_removed)
        self.assertFalse(result.consumer_ack or result.continuation)




class RetainedEvidenceControls(unittest.TestCase):
    def fixture(self, base: Path) -> tuple[object, object]:
        owned: Path = base / 'owned'
        owned.mkdir()
        paths: object = METHOD.MethodPaths(owned, base / 'env')
        store: object = METHOD.EvidenceStore.create(base / 'windows-target-evidence', owned, time.monotonic() + 60.0)
        return paths, store

    def test_exact_copy_readback_and_missing_receipt_withhold_evidence_ack(self) -> None:
        with tempfile.TemporaryDirectory() as temporary, mock.patch.dict(os.environ, RUNNER_TEMP=temporary):
            paths, store = self.fixture(Path(temporary))
            raw: bytes = b'{"status":"passed"}\n'
            (paths.root / 'windows-target-strict-fixtures.json').write_bytes(raw)
            owner: object = METHOD.retirement.OwnedCase(paths.root, phase_output=b'prefix\ntail\n',
                phase_output_bytes=12, phase_output_eof=True, evidence_required=True)
            with mock.patch.object(METHOD.retirement, 'require_retired'):
                store.capture(paths, 'bootstrap', owner, success=True)
            self.assertTrue(owner.evidence_ack)
            self.assertEqual((store.root / 'bootstrap/windows-target-strict-fixtures.json').read_bytes(), raw)
            self.assertEqual((store.root / 'bootstrap.log').read_bytes(), b'prefix\ntail\n')
            owner.evidence_ack = False
            with mock.patch.object(METHOD.retirement, 'require_retired'), self.assertRaises(FileNotFoundError):
                store.capture(paths, 'advisories', owner, success=True)
            self.assertFalse(owner.evidence_ack)
            self.assertTrue(paths.root.exists())

    def test_source_links_hardlinks_and_per_file_limit_preserve_original(self) -> None:
        for specimen in ('symlink', 'hardlink', 'oversize'):
            with self.subTest(specimen=specimen), tempfile.TemporaryDirectory() as temporary, \
                 mock.patch.dict(os.environ, RUNNER_TEMP=temporary):
                paths, store = self.fixture(Path(temporary))
                original: Path = paths.root / 'original'
                original.write_bytes(b'valid-neighbor')
                source: Path = paths.root / 'source'
                if specimen == 'symlink':
                    source.symlink_to(original)
                elif specimen == 'hardlink':
                    os.link(original, source)
                else:
                    source.write_bytes(b'x' * 17)
                with self.assertRaises((OSError, ValueError)):
                    store.copy(paths.root, 'source', 'bootstrap/source', 16 if specimen == 'oversize' else 1024)
                self.assertEqual(original.read_bytes(), b'valid-neighbor')

    def test_aggregate_count_and_partial_collision_remain_charged(self) -> None:
        with tempfile.TemporaryDirectory() as temporary, mock.patch.dict(os.environ, RUNNER_TEMP=temporary):
            paths, store = self.fixture(Path(temporary))
            store.used = METHOD.EVIDENCE_LIMIT - 1
            store.charge(1)
            with self.assertRaisesRegex(ValueError, 'aggregate/count'):
                store.charge(1)
            store.used = 0
            store.count = METHOD.EVIDENCE_FILES
            with self.assertRaisesRegex(ValueError, 'aggregate/count'):
                store.charge(0)
            store.count = 0
            (paths.root / 'source').write_bytes(b'abc')
            (store.root / 'collision').write_bytes(b'sentinel')
            with self.assertRaises(FileExistsError):
                store.copy(paths.root, 'source', 'collision', 16)
            self.assertEqual(store.used, 3)
            self.assertEqual(store.count, 1)
            self.assertEqual((store.root / 'collision').read_bytes(), b'sentinel')

    def test_destination_identity_change_refuses_readback(self) -> None:
        with tempfile.TemporaryDirectory() as temporary, mock.patch.dict(os.environ, RUNNER_TEMP=temporary):
            paths, store = self.fixture(Path(temporary))
            store.write('bootstrap.log', b'healthy', 2097152)
            target: Path = store.root / 'bootstrap.log'
            original: os.stat_result = target.lstat()
            target.rename(paths.root / 'retained-original.log')
            target.write_bytes(b'healthy')
            target.chmod(0o400)
            replacement: os.stat_result = target.lstat()
            self.assertNotEqual((original.st_dev, original.st_ino),
                                (replacement.st_dev, replacement.st_ino))
            with self.assertRaisesRegex(ValueError, 'readback'):
                store.verify_file('bootstrap.log', store.files['bootstrap.log'])
            moved: Path = store.root.with_name('moved')
            store.root.rename(moved)
            store.root.mkdir()
            with self.assertRaisesRegex(ValueError, 'identity'):
                store.guard()

    def test_export_failure_preserves_phase23_and_disposable_root(self) -> None:
        shared: object = METHOD.retirement
        evidence: mock.Mock = mock.Mock()
        evidence.capture.side_effect = ValueError('injected-copy-failure')
        owners: list[object] = []
        def finish(owner: object, *_args: object) -> int:
            owner.phase_returncode = 23
            return 23
        with mock.patch.object(shared, 'launch_operation'), mock.patch.object(shared, 'arm_operation'), \
             mock.patch.object(shared, 'finish_operation', side_effect=finish), \
             mock.patch.object(shared, 'consume_operation') as semantic:
            with self.assertRaisesRegex(ValueError, 'copy-failure'):
                METHOD.run_closed_phase(self.paths(), 'compiler', owners, object(), 1, time.monotonic() + 10.0, time.monotonic() + 20.0, evidence)
        self.assertEqual(owners[0].phase_returncode, 23)
        self.assertFalse(owners[0].evidence_ack)
        semantic.assert_not_called()

    def paths(self) -> object:
        return METHOD.MethodPaths(Path('/runner/owned'), Path('/runner/env'))

    def test_semantic_ack_without_evidence_cannot_arm_or_unmount(self) -> None:
        shared: object = METHOD.retirement
        owner: object = shared.OwnedCase(Path('/runner/owned'), evidence_required=True, consumer_ack=True)
        with mock.patch.object(shared, 'require_retired'), mock.patch.object(shared, '_cleanup'), \
             mock.patch.object(METHOD.subprocess, 'run') as effect, mock.patch.object(METHOD.shutil, 'rmtree') as remove:
            with self.assertRaisesRegex(shared.Refusal, 'retained-evidence'):
                shared.require_transition(owner)
            with self.assertRaisesRegex(shared.Refusal, 'retained-evidence'):
                METHOD.cleanup_method(self.paths(), (1, 2), [owner], [Path('/runner/owned/mount')], 20.0)
        effect.assert_not_called()
        remove.assert_not_called()

    def test_compiler_selects_existing_export_and_complete_roster(self) -> None:
        self.assertIn('--output-dir "${RUNNER_TEMP}/private-export"', METHOD.PHASE_PROGRAMS['compiler'])
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            export: Path = root / 'private-export'
            export.mkdir()
            def image(name: str) -> dict[str, object]:
                return {'path': str(export / (name + '.exe')), 'sha256': hashlib.sha256(b'fixture').hexdigest(), 'symbols': {'path': str(export / (name.replace('-', '_') + '.pdb')), 'sha256': hashlib.sha256(b'fixture').hexdigest()}}
            artifact: dict[str, object] = image('nevrotick-ui')
            artifact['engine'] = image('nevrotick-observe')
            report: dict[str, object] = {'status': 'passed', 'artifact': artifact,
                'ui_preentry': {'map_artifact': 'nevrotick-ui-entry.map', 'map_sha256': hashlib.sha256(b'fixture').hexdigest()}}
            (export / 'verification.json').write_text(json.dumps(report))
            names: set[str] = {'nevrotick-ui.exe', 'nevrotick-observe.exe', 'nevrotick_ui.pdb',
                               'nevrotick_observe.pdb', 'nevrotick-ui-entry.map'}
            for name in names:
                (export / name).write_bytes(b'fixture')
            rows: dict[str, int] = dict(METHOD.compiler_exports(METHOD.MethodPaths(root, root / 'env'), time.monotonic() + 60.0))
            self.assertEqual(set(rows), {'private-export/' + name for name in names | {'verification.json'}})
            self.assertEqual(rows['private-export/nevrotick-ui-entry.map'], 32 * 1024 ** 2)
            (export / 'unexpected').write_bytes(b'not selected')
            with self.assertRaisesRegex(ValueError, 'roster'):
                METHOD.compiler_exports(METHOD.MethodPaths(root, root / 'env'), time.monotonic() + 60.0)

class EvidenceRepairControls(unittest.TestCase):
    def test_phase_receipt_reader_observes_the_supplied_deadline(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            receipt: Path = Path(directory) / "receipt.json"
            receipt.write_bytes(b'{"status":"qualified"}')
            self.assertEqual(METHOD.phase_json(receipt, 65536, time.monotonic() + 10.0),
                             {"status": "qualified"})
            with self.assertRaisesRegex(ValueError, "Retention deadline exhausted"):
                METHOD.phase_json(receipt, 65536, time.monotonic() - 1.0)

    def test_expired_before_and_during_copy_preserves_R_without_cleanup(self) -> None:
        for during in (False, True):
            with self.subTest(during=during), tempfile.TemporaryDirectory() as temporary, \
                 mock.patch.dict(os.environ, RUNNER_TEMP=temporary):
                paths, store = RetainedEvidenceControls().fixture(Path(temporary))
                source: Path = paths.root / 'source'
                source.write_bytes(b'original')
                observed: list[float] = [0.0 if during else 2.0]
                store.deadline = 1.0
                real_read = os.read
                def late_read(fd: int, size: int) -> bytes:
                    result: bytes = real_read(fd, size)
                    observed[0] = 2.0
                    return result
                with mock.patch.object(METHOD.time, 'monotonic', side_effect=lambda: observed[0]), \
                     mock.patch.object(METHOD.os, 'read', side_effect=late_read), \
                     mock.patch.object(METHOD.shutil, 'rmtree') as remove:
                    with self.assertRaisesRegex(ValueError, 'deadline'):
                        store.copy(paths.root, 'source', 'partial', 64)
                    remove.assert_not_called()
                self.assertEqual(source.read_bytes(), b'original')

    def test_expired_hash_and_last_mount_observation_refuse_destructive_call(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary) / 'owned'
            root.mkdir()
            source: Path = root / 'source'
            source.write_bytes(b'original')
            observed: list[float] = [0.0]
            real_read = os.read
            def late_read(fd: int, size: int) -> bytes:
                result: bytes = real_read(fd, size)
                observed[0] = 2.0
                return result
            descriptor: int = os.open(source, os.O_RDONLY)
            try:
                with mock.patch.object(METHOD.time, 'monotonic', side_effect=lambda: observed[0]), \
                     mock.patch.object(METHOD.os, 'read', side_effect=late_read):
                    with self.assertRaisesRegex(ValueError, 'deadline'):
                        METHOD._stream_hash(descriptor, 64, 1.0)
            finally:
                os.close(descriptor)
            observed[0] = 0.0
            quota: mock.Mock = mock.Mock(spec=['assert_unmounted'])
            quota.assert_unmounted.side_effect = lambda _path: observed.__setitem__(0, 2.0)
            info: os.stat_result = root.lstat()
            with mock.patch.object(METHOD.time, 'monotonic', side_effect=lambda: observed[0]), \
                 mock.patch.object(METHOD, 'check_retained_evidence'), mock.patch.object(METHOD, 'load', return_value=quota), \
                 mock.patch.object(METHOD.shutil, 'rmtree') as remove:
                with self.assertRaisesRegex(ValueError, 'deadline'):
                    METHOD.cleanup_method(METHOD.MethodPaths(root, root / 'env'), (info.st_dev, info.st_ino), [], [], 1.0)
                remove.assert_not_called()
            self.assertTrue(source.exists())

    def test_readonly_companion_seal_accepts_exact_bytes_and_refuses_writable_replaced_changed(self) -> None:
        for fault in ('healthy', 'writable', 'replaced', 'hash-changed'):
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as temporary, \
                 mock.patch.dict(os.environ, RUNNER_TEMP=temporary):
                runner: Path = Path(temporary)
                deadline: float = time.monotonic() + 60.0
                report: dict[str, object] = {'status': 'incomplete', 'exit_code': 23, 'cleanup_complete': False}
                METHOD.write_final_companions(report, deadline)
                companion: Path = runner / 'windows-target-method.json'
                self.assertEqual(companion.stat().st_mode & 0o777, 0o400)
                self.assertEqual(METHOD.check_final_companions(runner, deadline), report)
                if fault == 'healthy':
                    continue
                if fault == 'writable':
                    companion.chmod(0o600)
                elif fault == 'replaced':
                    raw: bytes = companion.read_bytes()
                    companion.unlink()
                    companion.write_bytes(raw)
                    companion.chmod(0o400)
                else:
                    companion.chmod(0o600)
                    companion.write_bytes(b'{"status":"incomplete","exit_code":24}')
                    companion.chmod(0o400)
                with self.assertRaisesRegex(ValueError, 'companion'):
                    METHOD.check_final_companions(runner, deadline)

    def test_actual_optional_map_and_authoring_capture_has_missing_neighbor(self) -> None:
        for missing in (False, True):
            with self.subTest(missing=missing), tempfile.TemporaryDirectory() as temporary, \
                 mock.patch.dict(os.environ, RUNNER_TEMP=temporary):
                paths, store = RetainedEvidenceControls().fixture(Path(temporary))
                export: Path = paths.root / 'private-export'
                (export / 'msix-authoring/authoring').mkdir(parents=True)
                body: bytes = b'fixture'
                pin: str = hashlib.sha256(body).hexdigest()
                def image(name: str) -> dict[str, object]:
                    return {'path': str(export / (name + '.exe')), 'sha256': pin,
                        'symbols': {'path': str(export / (name.replace('-', '_') + '.pdb')), 'sha256': pin}}
                artifact: dict[str, object] = image('nevrotick-ui')
                artifact['engine'] = image('nevrotick-observe')
                authoring: set[str] = {'receipt.json', 'authoring/msix-inputs.json',
                    'authoring/service-inputs.json', 'authoring/event-inputs.json', 'authoring/msix-properties.xml'}
                report: dict[str, object] = {'status': 'passed', 'artifact': artifact,
                    'ui_preentry': {'map_artifact': 'nevrotick-ui-entry.map', 'map_sha256': pin},
                    'msix_assembly_inputs': {'authoring_export': {'export_root': 'msix-authoring',
                        'scope': 'private-assembly-source', 'files': {name: {'bytes': len(body), 'sha256': pin} for name in authoring}}}}
                (export / 'verification.json').write_text(json.dumps(report))
                for name in {'nevrotick-ui.exe','nevrotick-observe.exe','nevrotick_ui.pdb','nevrotick_observe.pdb','nevrotick-ui-entry.map'}:
                    (export / name).write_bytes(body)
                for name in authoring:
                    (export / 'msix-authoring' / name).write_bytes(body)
                (paths.root / 'scratch').mkdir()
                (paths.root / 'scratch/windows-target.json').write_bytes(b'{"status":"passed"}')
                owner: object = METHOD.retirement.OwnedCase(paths.root, phase_output=b'tail',
                    phase_output_bytes=4, phase_output_eof=True, evidence_required=True)
                if missing:
                    (export / 'msix-authoring/authoring/event-inputs.json').unlink()
                with mock.patch.object(METHOD.retirement, 'require_retired'):
                    if missing:
                        with self.assertRaises(FileNotFoundError):
                            store.capture(paths, 'compiler', owner, success=True)
                        self.assertFalse(owner.evidence_ack)
                    else:
                        store.capture(paths, 'compiler', owner, success=True)
                        self.assertTrue(owner.evidence_ack)
                        for name in authoring:
                            self.assertEqual((store.root / 'compiler/private-export/msix-authoring' / name).read_bytes(), body)
                        self.assertEqual((store.root / 'compiler/private-export/nevrotick-ui-entry.map').read_bytes(), body)
                self.assertTrue(export.exists())

class WorkflowReportControls(unittest.TestCase):
    def test_actual_shell_preserves_helper_status_and_bounded_reports(self) -> None:
        workflow: str = (ROOT / '.github/workflows/windows-target.yml').read_text()
        suffix: str = workflow.split('      - name: Requalify the shared owner before closed Windows phases', 1)[1]
        body: str = suffix.split('        run: |', 1)[1].split('      - name:', 1)[0]
        program: str = textwrap.dedent(body)
        probe: str = """#!/usr/bin/python3
import json,os,pathlib,sys
args: list[str]=sys.argv[1:]
with pathlib.Path(os.environ['PROBE_LOG']).open('a') as stream:
    stream.write(json.dumps({'program':pathlib.Path(sys.argv[0]).name,'args':args})+'\\n')
if pathlib.Path(sys.argv[0]).name=='python3' and '--json' in args:
    role: str='retirement' if '--qualify' in args else 'method'
    mode: str=os.environ['PROBE_MODE']
    destination: pathlib.Path=pathlib.Path(args[args.index('--json')+1])
    if mode==role+'-directory':destination.mkdir()
    elif mode==role+'-link':
        original: pathlib.Path=destination.with_suffix('.original')
        original.write_bytes(b'unexposed')
        destination.symlink_to(original)
    elif mode==role+'-large':destination.write_bytes(b'x'*65537)
    elif mode not in (role+'-missing',role+'-fail-missing'):
        destination.write_text(json.dumps({'fixture':role})+'\\n')
    if mode==role+'-fail' or mode==role+'-fail-missing':sys.exit(23 if role=='retirement' else 37)
"""
        cases: tuple[tuple[str, int, bool, tuple[str, ...]], ...] = (
            ('healthy', 0, True, ('retirement', 'method')),
            ('retirement-fail', 23, False, ('retirement',)),
            ('retirement-missing', 1, False, ()),
            ('retirement-fail-missing', 23, False, ()),
            ('retirement-large', 1, False, ()),
            ('retirement-link', 1, False, ()),
            ('retirement-directory', 1, False, ()),
            ('method-fail', 37, True, ('retirement', 'method')),
            ('method-missing', 1, True, ('retirement',)),
        )
        mode: str
        expected_status: int
        method_reached: bool
        expected_reports: tuple[str, ...]
        for mode, expected_status, method_reached, expected_reports in cases:
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as temporary:
                root: Path = Path(temporary)
                binaries: Path = root / 'bin'
                binaries.mkdir()
                runner: Path = root / 'runner'
                runner.mkdir()
                name: str
                for name in ('python3', 'timeout'):
                    executable: Path = binaries / name
                    executable.write_text(probe)
                    executable.chmod(0o700)
                log: Path = root / 'calls.jsonl'
                github_env: Path = root / 'github-env'
                github_env.touch()
                environment: dict[str, str] = {'PATH': str(binaries) + ':/usr/bin:/bin',
                    'LANG': 'C.UTF-8', 'RUNNER_TEMP': str(runner), 'GITHUB_WORKSPACE': str(ROOT),
                    'GITHUB_ENV': str(github_env), 'PROBE_MODE': mode, 'PROBE_LOG': str(log)}
                result: subprocess.CompletedProcess[bytes] = subprocess.run(
                    ['/bin/bash', '--noprofile', '--norc', '-euo', 'pipefail', '-c', program],
                    cwd=ROOT, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
                self.assertEqual(result.returncode, expected_status, result.stderr.decode())
                self.assertLessEqual(len(result.stdout), 128)
                self.assertEqual(tuple(json.loads(line)['fixture'] for line in result.stdout.splitlines()),
                                 expected_reports)
                calls: list[dict[str, object]] = [json.loads(line) for line in log.read_text().splitlines()]
                reached: bool = any(call['program'] == 'python3' and 'run' in call['args']
                    and '.github/security/hosted_windows_target.py' in call['args'] for call in calls)
                self.assertEqual(reached, method_reached)

if __name__ == '__main__':
    unittest.main()
