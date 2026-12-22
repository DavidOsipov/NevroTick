"""Observe actual file consumption and descriptor release across controlled faults."""

from __future__ import annotations

from collections.abc import Iterator
from contextlib import contextmanager
import errno
import importlib
import os
from pathlib import Path
import sys
import tempfile
import types
import unittest
from unittest import mock

from test_pipeline import REJECTED_SENTINEL, REPOSITORY, SourceFixture, snapshot


FILE_LIMIT = 256 * 1024


class InputCustodyContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        sys.path.insert(0, str(REPOSITORY))
        try:
            cls.contract = importlib.import_module("metadata.pipeline.contract")
        finally:
            sys.path.remove(str(REPOSITORY))

    def observe_read(self, grow: bool) -> tuple[bytes | None, Exception | None, list[tuple[int, int]], list[os.stat_result], int]:
        """Mutate only our real file, after the receiving reader's first read."""
        with tempfile.TemporaryDirectory(prefix="nevrotick-read-budget-") as temporary:
            root = Path(temporary)
            path = root / "data"
            content = b"x" * FILE_LIMIT
            path.write_bytes(content)
            root_fd = os.open(root, os.O_RDONLY | os.O_DIRECTORY)
            original_read = os.read
            original_stat = os.fstat
            reads: list[tuple[int, int]] = []
            snapshots: list[os.stat_result] = []
            changed = False

            def truthful_stat(descriptor: int) -> os.stat_result:
                observed = original_stat(descriptor)
                snapshots.append(observed)
                return observed

            def observed_read(descriptor: int, requested: int) -> bytes:
                nonlocal changed
                actual = original_read(descriptor, requested)
                reads.append((requested, len(actual)))
                if grow and not changed:
                    # Initial fstat and this read are real. Extra data exists
                    # before all later reads; no metadata is forged or restored.
                    with path.open("ab") as writer:
                        writer.write(b"y" * (2 * FILE_LIMIT))
                    changed = True
                return actual

            native = types.SimpleNamespace(**{name: getattr(os, name) for name in dir(os)})
            native.read = observed_read
            native.fstat = truthful_stat
            value = None
            error = None
            try:
                with mock.patch.object(self.contract, "os", native):
                    try:
                        value = self.contract._read(root_fd, "data")
                    except self.contract.MetadataError as caught:
                        error = caught
                os.fstat(root_fd)  # The caller's qualified root remains owned.
            finally:
                os.close(root_fd)
            return value, error, reads, snapshots, path.stat().st_size

    def test_stable_exact_byte_limit_returns_the_complete_file(self) -> None:
        self.assertEqual(self.contract.MAX_FILE_BYTES, FILE_LIMIT)
        value, error, reads, snapshots, final_size = self.observe_read(False)
        self.assertIsNone(error)
        self.assertEqual(value, b"x" * FILE_LIMIT)
        self.assertEqual(sum(returned for _requested, returned in reads), FILE_LIMIT)
        self.assertEqual(snapshots[0].st_size, FILE_LIMIT)
        self.assertEqual(snapshots[-1].st_size, FILE_LIMIT)
        self.assertEqual(final_size, FILE_LIMIT)

    def test_growth_after_truthful_initial_stat_cannot_consume_over_budget(self) -> None:
        self.assertEqual(self.contract.MAX_FILE_BYTES, FILE_LIMIT)
        value, error, reads, snapshots, final_size = self.observe_read(True)
        self.assertIsNone(value)
        self.assertIsInstance(error, self.contract.MetadataError)
        self.assertIn("file changed during its bounded read", str(error))
        self.assertEqual(snapshots[0].st_size, FILE_LIMIT)
        self.assertEqual(snapshots[-1].st_size, 3 * FILE_LIMIT)
        self.assertEqual(final_size, 3 * FILE_LIMIT)
        # Count actual bytes returned by the native reader, not requested sizes
        # or final rejection. The extra byte is a permitted oversize sentinel.
        self.assertLessEqual(sum(returned for _requested, returned in reads), FILE_LIMIT + 1)


class OutputReadBudgetTests(unittest.TestCase):
    """Observe the separate generator output reader at its actual read boundary."""

    contract: types.ModuleType
    generator: types.ModuleType

    @classmethod
    def setUpClass(cls) -> None:
        sys.path.insert(0, str(REPOSITORY))
        try:
            cls.contract = importlib.import_module("metadata.pipeline.contract")
            cls.generator = importlib.import_module("metadata.pipeline.generate")
        finally:
            sys.path.remove(str(REPOSITORY))

    def observe_read(self, content: bytes, maximum: int, expected: tuple[tuple[int, int], ...],
                     *, short_limit: int | None = None, growth: bytes = b""
                     ) -> tuple[bytes | None, str | None, list[int], int]:
        """Use real owned file bytes, with a bounded scripted short read or append."""
        with tempfile.TemporaryDirectory(prefix="nevrotick-output-read-budget-") as temporary:
            root: Path = Path(temporary)
            path: Path = root / "data"
            path.write_bytes(content)
            read_flags: tuple[int, ...] = (os.O_NOFOLLOW, os.O_NONBLOCK, os.O_CLOEXEC)
            self.assertEqual(os.O_RDONLY, 0)
            self.assertEqual(len(set(read_flags)), 3)
            self.assertTrue(all(flag > 0 and flag & (flag - 1) == 0 for flag in read_flags))
            expected_flags: int = sum(read_flags, os.O_RDONLY)
            opened: list[int] = []
            reads: list[tuple[int, int]] = []
            sizes: list[int] = []
            value: bytes | None = None
            error: str | None = None

            def observed_open(name: str, flags: int, mode: int = 0o777, *,
                              dir_fd: int | None = None) -> int:
                self.assertEqual(opened, [])
                self.assertEqual(name, "data")
                self.assertIs(type(flags), int)
                self.assertEqual(flags, expected_flags)
                self.assertEqual(dir_fd, root_fd)
                descriptor: int = os.open(name, flags, mode, dir_fd=dir_fd)
                opened.append(descriptor)
                return descriptor

            def truthful_stat(descriptor: int) -> os.stat_result:
                observed: os.stat_result = os.fstat(descriptor)
                sizes.append(observed.st_size)
                return observed

            def observed_read(descriptor: int, requested: int) -> bytes:
                self.assertEqual(opened, [descriptor])
                self.assertTrue(os.path.samestat(os.fstat(descriptor), path.stat()))
                # Watch the consumer's requested length before allocating a read,
                # even if an incorrect request would eventually reach correct EOF.
                index: int = len(reads)
                self.assertLess(index, len(expected), "unexpected additional read")
                self.assertIs(type(requested), int)
                self.assertEqual(requested, expected[index][0])
                count: int = requested if short_limit is None else min(short_limit, requested)
                actual: bytes = os.read(descriptor, count)
                reads.append((requested, len(actual)))
                if growth and index == 0:
                    with path.open("ab") as writer:
                        writer.write(growth)
                return actual

            native: types.SimpleNamespace = types.SimpleNamespace(**vars(os))
            native.open = observed_open
            native.read = observed_read
            native.fstat = truthful_stat
            root_fd: int = os.open(root, os.O_RDONLY | os.O_DIRECTORY)
            try:
                with mock.patch.object(self.generator, "os", native):
                    try:
                        value = self.generator._read_regular(root_fd, "data", maximum)
                    except self.contract.MetadataError as caught:
                        error = str(caught)
                # The regular-file reader borrows the caller's directory.
                self.assertTrue(os.path.samestat(os.fstat(root_fd), root.stat()))
                self.assertEqual(len(opened), 1)
                self.assertEqual(reads, list(expected))
                self.assertLessEqual(sum(returned for _requested, returned in reads), maximum + 1)
                return value, error, sizes, path.stat().st_size
            finally:
                os.close(root_fd)

    def test_adjacent_small_file_limits(self) -> None:
        cases: tuple[
            tuple[bytes, tuple[tuple[int, int], ...], bytes | None, str | None, list[int]], ...
        ] = (
            (b"abcdef", ((8, 6), (2, 0)), b"abcdef", None, [6, 6]),
            (b"abcdefg", ((8, 7), (1, 0)), b"abcdefg", None, [7, 7]),
            (b"abcdefgh", (), None, "output-file-custody", [8]),
        )
        for content, expected, value, error, sizes in cases:
            with self.subTest(size=len(content)):
                self.assertEqual(self.observe_read(content, 7, expected),
                                 (value, error, sizes, len(content)))

    def test_read_chunk_cap_and_small_final_read(self) -> None:
        content: bytes = b"x" * 65537
        self.assertEqual(self.observe_read(content, 65537, ((65536, 65536), (2, 1), (1, 0))),
                         (content, None, [65537, 65537], 65537))

    def test_short_reads_preserve_progress_and_exact_remaining_allowance(self) -> None:
        self.assertEqual(self.observe_read(b"abcdefg", 7, ((8, 3), (5, 3), (2, 1), (1, 0)),
                                           short_limit=3),
                         (b"abcdefg", None, [7, 7], 7))

    def test_growth_consumes_only_one_oversize_sentinel_byte(self) -> None:
        self.assertEqual(self.observe_read(b"abcdefg", 7, ((8, 7), (1, 1)), growth=b"hij"),
                         (None, "output-file-changed", [7, 10], 10))


class DirectoryAdmissionTests(unittest.TestCase):
    """Observe original directory acquisitions and bounded private staging."""

    contract: types.ModuleType
    generator: types.ModuleType

    @classmethod
    def setUpClass(cls) -> None:
        sys.path.insert(0, str(REPOSITORY))
        try:
            cls.contract = importlib.import_module("metadata.pipeline.contract")
            cls.generator = importlib.import_module("metadata.pipeline.generate")
        finally:
            sys.path.remove(str(REPOSITORY))

    def test_directory_walk_requests_exact_flags_and_relative_components(self) -> None:
        with tempfile.TemporaryDirectory(prefix="nevrotick-directory-admission-") as temporary:
            target: Path = Path(temporary) / "child"
            target.mkdir(mode=0o700)
            target.chmod(0o700)
            expected: list[Path] = [*reversed(target.parents), target]
            bits: tuple[int, ...] = (os.O_DIRECTORY, os.O_NOFOLLOW, os.O_CLOEXEC)
            self.assertEqual(os.O_RDONLY, 0)
            self.assertEqual(len(set(bits)), 3)
            self.assertTrue(all(bit > 0 and bit & (bit - 1) == 0 for bit in bits))
            flags_expected: int = sum(bits, os.O_RDONLY)
            opened: list[Path] = []
            closed: list[Path] = []
            active: dict[int, Path] = {}

            def observe_open(name: str, flags: int, mode: int = 0o777, *,
                             dir_fd: int | None = None) -> int:
                index: int = len(opened)
                self.assertLess(index, len(expected))
                intended: Path = expected[index]
                self.assertIs(type(flags), int)
                self.assertEqual(flags, flags_expected)
                if index == 0:
                    self.assertEqual(name, str(intended))
                    self.assertIsNone(dir_fd)
                else:
                    self.assertEqual(name, intended.name)
                    self.assertEqual(list(active), [dir_fd])
                    self.assertEqual(active[dir_fd], intended.parent)
                descriptor: int = os.open(name, flags, mode, dir_fd=dir_fd)
                active[descriptor] = intended
                self.assertTrue(os.path.samestat(os.fstat(descriptor), intended.stat()))
                opened.append(intended)
                return descriptor

            def observe_close(descriptor: int) -> None:
                intended: Path = active.pop(descriptor)
                os.close(descriptor)
                closed.append(intended)

            native: types.SimpleNamespace = types.SimpleNamespace(**vars(os))
            native.open = observe_open
            native.close = observe_close
            native.supports_dir_fd = os.supports_dir_fd | {observe_open}
            try:
                with (mock.patch.object(self.generator, "os", native),
                      mock.patch.object(self.contract, "os", native)):
                    descriptor: int = self.generator._open_directory(path=target, private=True)
                self.assertEqual(opened, expected)
                self.assertEqual(closed, expected[:-1])
                self.assertEqual(active, {descriptor: target})
                self.assertTrue(os.path.samestat(os.fstat(descriptor), target.stat()))
                observe_close(descriptor)
                self.assertEqual(closed, expected)
            finally:
                for descriptor, intended in active.items():
                    if os.path.samestat(os.fstat(descriptor), intended.stat()):
                        os.close(descriptor)
            with self.assertRaises(TypeError):
                unexpected: int = self.generator._open_directory(target, True)
                os.close(unexpected)

    def test_directory_refuses_each_missing_native_capability_before_open(self) -> None:
        with tempfile.TemporaryDirectory(prefix="nevrotick-directory-capability-") as temporary:
            target: Path = Path(temporary)
            for missing in ("nofollow", "dir_fd"):
                with self.subTest(missing=missing):
                    opens: list[str] = []

                    def forbidden_open(name: str, flags: int, mode: int = 0o777, *,
                                       dir_fd: int | None = None) -> int:
                        opens.append(name)
                        raise AssertionError("unadmitted native open")

                    native: types.SimpleNamespace = types.SimpleNamespace(**vars(os))
                    native.open = forbidden_open
                    native.supports_dir_fd = {forbidden_open} if missing == "nofollow" else set()
                    if missing == "nofollow":
                        del native.O_NOFOLLOW
                    with (mock.patch.object(self.generator, "os", native),
                          self.assertRaisesRegex(self.contract.MetadataError,
                                                   "^filesystem-custody-unavailable$")):
                        self.generator._open_directory(target)
                    self.assertEqual(opens, [])

    def test_private_permission_boundaries_and_public_default(self) -> None:
        with tempfile.TemporaryDirectory(prefix="nevrotick-directory-mode-") as temporary:
            target: Path = Path(temporary) / "child"
            target.mkdir()
            cases: tuple[tuple[int, bool], ...] = (
                (0o700, True), (0o701, True), (0o702, False), (0o720, False))
            for mode, allowed in cases:
                with self.subTest(mode=oct(mode)):
                    target.chmod(mode)
                    self.assertEqual(target.stat().st_mode & 0o777, mode)
                    if allowed:
                        descriptor: int = self.generator._open_directory(target, private=True)
                        try:
                            self.assertTrue(os.path.samestat(os.fstat(descriptor), target.stat()))
                        finally:
                            os.close(descriptor)
                    else:
                        with self.assertRaisesRegex(self.contract.MetadataError, "^output-parent-not-owned$"):
                            unexpected: int = self.generator._open_directory(target, private=True)
                            os.close(unexpected)
                        # Omitted private mode must admit this existing public directory.
                        public: int = self.generator._open_directory(path=target)
                        try:
                            self.assertTrue(os.path.samestat(os.fstat(public), target.stat()))
                        finally:
                            os.close(public)

    def test_private_owner_comparison_in_both_directions(self) -> None:
        """Keep the real descriptor and mode; model only the owner observations."""
        with tempfile.TemporaryDirectory(prefix="nevrotick-directory-owner-") as temporary:
            target: Path = Path(temporary)
            target.chmod(0o700)
            effective_uid: int = 2000

            def effective_user() -> int:
                return effective_uid

            for owner in (1999, 2000, 2001):
                with self.subTest(owner=owner):
                    def observe_owner(descriptor: int) -> os.stat_result:
                        actual: os.stat_result = os.fstat(descriptor)
                        self.assertTrue(os.path.samestat(actual, target.stat()))
                        fields: list[int | float] = list(actual)
                        fields[4] = owner
                        return os.stat_result(fields)

                    native: types.SimpleNamespace = types.SimpleNamespace(**vars(os))
                    native.fstat = observe_owner
                    native.geteuid = effective_user
                    with mock.patch.object(self.generator, "os", native):
                        if owner == effective_uid:
                            opened: int = self.generator._open_directory(target, private=True)
                            try:
                                self.assertTrue(os.path.samestat(os.fstat(opened), target.stat()))
                            finally:
                                os.close(opened)
                        else:
                            with self.assertRaisesRegex(self.contract.MetadataError, "^output-parent-not-owned$"):
                                unexpected: int = self.generator._open_directory(target, private=True)
                                os.close(unexpected)

    def observe_staging(self, collisions: int) -> None:
        """Use real occupied siblings and controlled names; the caller holds parent."""
        with tempfile.TemporaryDirectory(prefix="nevrotick-staging-admission-") as temporary:
            parent: Path = Path(temporary)
            tokens: tuple[str, ...] = tuple(f"{number:032x}" for number in range(1, 9))
            names: list[str] = [".nevrotick-metadata-" + token for token in tokens]
            retained: dict[str, os.stat_result] = {}
            for name in names[:collisions]:
                existing: Path = parent / name
                existing.mkdir()
                (existing / "kept").write_bytes(b"owned collision sentinel")
                retained[name] = existing.stat()
            requests: list[int] = []
            attempts: list[str] = []
            opened: list[tuple[str, int]] = []

            def token_hex(count: int) -> str:
                index: int = len(requests)
                self.assertLess(index, 8, "staging collision budget")
                self.assertIs(type(count), int)
                self.assertEqual(count, 16)
                requests.append(count)
                return tokens[index]

            def observe_mkdir(name: str, mode: int = 0o777, *, dir_fd: int | None = None) -> None:
                self.assertEqual(dir_fd, parent_fd)
                self.assertEqual(name, names[len(attempts)])
                self.assertIs(type(mode), int)
                self.assertEqual(mode, 0o700)
                attempts.append(name)
                os.mkdir(name, mode, dir_fd=dir_fd)

            def observe_open(name: str, flags: int, mode: int = 0o777, *,
                             dir_fd: int | None = None) -> int:
                self.assertEqual(dir_fd, parent_fd)
                self.assertEqual(name, names[7])
                self.assertEqual(opened, [])
                self.assertNotIn(name, retained)
                descriptor: int = os.open(name, flags, mode, dir_fd=dir_fd)
                opened.append((name, descriptor))
                return descriptor

            native: types.SimpleNamespace = types.SimpleNamespace(**vars(os))
            native.mkdir = observe_mkdir
            native.open = observe_open
            entropy: types.SimpleNamespace = types.SimpleNamespace(token_hex=token_hex)
            parent_fd: int = os.open(parent, os.O_RDONLY | os.O_DIRECTORY)
            try:
                with (mock.patch.object(self.generator, "os", native),
                      mock.patch.object(self.generator, "secrets", entropy)):
                    if collisions == 7:
                        name: str
                        descriptor: int
                        name, descriptor = self.generator._new_staging_directory(parent_fd)
                        self.assertEqual(name, names[7])
                        self.assertEqual(opened, [(name, descriptor)])
                        self.assertTrue(os.path.samestat(os.fstat(descriptor), (parent / name).stat()))
                        self.assertEqual(os.fstat(descriptor).st_mode & 0o077, 0)
                        self.assertEqual(list((parent / name).iterdir()), [])
                    else:
                        with self.assertRaisesRegex(self.contract.MetadataError,
                                                     "^output-staging-collision-budget$"):
                            self.generator._new_staging_directory(parent_fd)
                        self.assertEqual(opened, [])
                self.assertEqual(requests, [16] * 8)
                self.assertEqual(attempts, names)
                self.assertEqual({entry.name for entry in parent.iterdir()}, set(names))
                self.assertTrue(os.path.samestat(os.fstat(parent_fd), parent.stat()))
                for name, original in retained.items():
                    existing: Path = parent / name
                    self.assertTrue(os.path.samestat(existing.stat(), original))
                    self.assertEqual(list(existing.iterdir()), [existing / "kept"])
                    self.assertEqual((existing / "kept").read_bytes(), b"owned collision sentinel")
            finally:
                try:
                    for name, descriptor in opened:
                        if os.path.samestat(os.fstat(descriptor), (parent / name).stat()):
                            os.close(descriptor)
                finally:
                    os.close(parent_fd)

    def test_staging_collision_budget_keeps_existing_directories(self) -> None:
        for collisions in (7, 8):
            with self.subTest(collisions=collisions):
                self.observe_staging(collisions)


class DescriptorReleaseTests(SourceFixture):
    """Observe the actual descriptors before fixture recovery can hide a leak."""

    @classmethod
    def setUpClass(cls) -> None:
        sys.path.insert(0, str(REPOSITORY))
        try:
            cls.contract = importlib.import_module("metadata.pipeline.contract")
            cls.generator = importlib.import_module("metadata.pipeline.generate")
        finally:
            sys.path.remove(str(REPOSITORY))

    @contextmanager
    def releases(self, expected: list[Path], failures: dict[int, OSError]) -> Iterator[None]:
        """Track only pipeline opens and duplicates. Inject after a real close."""
        pending: set[int] = set()
        released: list[Path] = []
        native = types.SimpleNamespace(**vars(os))

        def acquire(path: str, flags: int, mode: int = 0o777, *, dir_fd: int | None = None) -> int:
            descriptor = os.open(path, flags, mode, dir_fd=dir_fd)
            pending.add(descriptor)
            return descriptor

        def duplicate(descriptor: int) -> int:
            copied = os.dup(descriptor)
            pending.add(copied)
            return copied

        def close(descriptor: int) -> None:
            self.assertIn(descriptor, pending, "attempt to close a retired or borrowed descriptor")
            observed = os.fstat(descriptor)
            os.close(descriptor)
            pending.remove(descriptor)
            for path in expected:
                if path.exists() and os.path.samestat(observed, path.stat()):
                    released.append(path)
                    self.assertEqual(released, expected[:len(released)])
                    if len(released) in failures:
                        raise failures[len(released)]
                    break

        native.open, native.dup, native.close = acquire, duplicate, close
        native.supports_dir_fd = os.supports_dir_fd | {acquire}
        try:
            with (mock.patch.object(self.contract, "os", native),
                  mock.patch.object(self.generator, "os", native)):
                yield
            self.assertEqual(released, expected)
            self.assertFalse(pending, "descriptors retained before fixture cleanup")
        finally:
            for descriptor in pending:
                os.close(descriptor)

    def test_directory_walks_retire_parent_once_and_release_child_after_error(self) -> None:
        for walk in (self.contract._open_root, self.generator._open_directory):
            with self.subTest(walk=walk.__name__):
                first = OSError(errno.EIO, "parent close fault")
                faults = {1: first, 2: OSError(errno.EIO, REJECTED_SENTINEL)}
                with self.releases([self.base, self.root], faults), self.assertRaises(OSError) as raised:
                    walk(self.root)
                self.assertIs(raised.exception, first)
                self.assertEqual(first.__notes__, ["Metadata directory close failed."])
                descriptor = walk(self.root)
                try:
                    self.assertTrue(os.path.samestat(os.fstat(descriptor), self.root.stat()))
                finally:
                    os.close(descriptor)

    def test_read_and_write_transfer_keep_borrowed_root_and_release_child(self) -> None:
        root = os.open(self.root, os.O_RDONLY | os.O_DIRECTORY)
        self.addCleanup(os.close, root)
        child = self.record.parent
        for write in (False, True):
            with self.subTest(write=write):
                first = OSError(errno.EIO, "parent close fault")
                faults = {1: first, 2: OSError(errno.EIO, REJECTED_SENTINEL)}
                with self.releases([self.root, child], faults):
                    if write:
                        with self.assertRaises(OSError) as raised:
                            self.generator._write_payload(root, "metadata/fresh", b"new")
                        self.assertIs(raised.exception, first)
                        self.assertFalse((child / "fresh").exists())
                    else:
                        with self.assertRaises(self.contract.MetadataError) as raised:
                            self.contract._read(root, "metadata/product.toml")
                        self.assertIs(raised.exception.__cause__, first)
                self.assertEqual(first.__notes__, ["Metadata directory close failed."])
                self.assertTrue(os.path.samestat(os.fstat(root), self.root.stat()))
        with self.releases([self.root, self.record, child], {}):
            self.assertEqual(self.contract._read(root, "metadata/product.toml"), self.record.read_bytes())
        with self.releases([self.root, child / "fresh", child], {}):
            self.generator._write_payload(root, "metadata/fresh", b"new")
        self.assertEqual((child / "fresh").read_bytes(), b"new")

    def test_file_close_failure_still_releases_directory_and_refuses_bytes(self) -> None:
        directory = self.record.parent
        root = os.open(directory, os.O_RDONLY | os.O_DIRECTORY)
        self.addCleanup(os.close, root)
        first = OSError(errno.EIO, REJECTED_SENTINEL)
        faults = {1: first, 2: OSError(errno.EIO, REJECTED_SENTINEL)}
        with (self.releases([self.record, directory], faults),
              self.assertRaises((self.contract.MetadataError, OSError)) as raised):
            self.contract._read(root, self.record.name)
        self.assertIsInstance(raised.exception, self.contract.MetadataError)
        self.assertIs(raised.exception.__cause__, first)
        self.assertNotIn(REJECTED_SENTINEL, str(raised.exception))
        self.assertEqual(first.__notes__, ["Metadata directory close failed."])
        self.assertTrue(os.path.samestat(os.fstat(root), directory.stat()))

    def test_admission_error_survives_file_directory_and_root_close_faults(self) -> None:
        # A second link triggers the actual regular-file guard before decoding.
        (self.base / "extra-link").hardlink_to(self.record)
        faults = {index: OSError(errno.EIO, REJECTED_SENTINEL) for index in (2, 3, 4)}
        with self.releases([self.root, self.record, self.record.parent, self.root], faults):
            with self.assertRaisesRegex(self.contract.MetadataError, "bounded single-linked") as raised:
                self.generator.generate(self.root, self.output)
        self.assertEqual(raised.exception.__notes__, ["Metadata input file close failed.",
                                                      "Metadata directory close failed.",
                                                      "Metadata directory close failed."])
        self.assertFalse(self.output.exists())

    def test_failed_payload_write_survives_both_close_errors(self) -> None:
        directory = self.record.parent
        destination = directory / "fresh"
        root = os.open(directory, os.O_RDONLY | os.O_DIRECTORY)
        self.addCleanup(os.close, root)
        faults = {index: OSError(errno.EIO, REJECTED_SENTINEL) for index in (1, 2)}
        with self.releases([destination, directory], faults), mock.patch.object(self.generator.os, "write", return_value=0):
            with self.assertRaisesRegex(self.contract.MetadataError, "output-write-incomplete") as raised:
                self.generator._write_payload(root, "fresh", b"new")
        self.assertEqual(raised.exception.__notes__, ["Metadata output file close failed.",
                                                      "Metadata directory close failed."])
        self.assertEqual(destination.read_bytes(), b"")
        self.assertTrue(os.path.samestat(os.fstat(root), directory.stat()))

    def test_code_snapshot_failure_survives_file_and_container_close_faults(self) -> None:
        directory = REPOSITORY / "metadata"
        first = OSError(errno.EIO, "read fault")
        faults = {index: OSError(errno.EIO, REJECTED_SENTINEL) for index in (1, 2)}
        with (self.releases([directory / "__init__.py", directory], faults),
              mock.patch.object(self.generator.os, "read", side_effect=first),
              self.assertRaises(OSError) as raised):
            self.generator._code_identity()
        self.assertIs(raised.exception, first)
        self.assertEqual(first.__notes__, ["Metadata regular file close failed.",
                                           "Metadata directory close failed."])

    def test_parent_mismatch_survives_close_failure(self) -> None:
        other = os.open(self.base, os.O_RDONLY | os.O_DIRECTORY)
        self.addCleanup(os.close, other)
        with (self.releases([self.root], {1: OSError(errno.EIO, REJECTED_SENTINEL)}),
              self.assertRaisesRegex(self.contract.MetadataError, "output-parent-changed") as raised):
            self.generator._parent_unchanged(self.root, other)
        self.assertEqual(raised.exception.__notes__, ["Metadata directory close failed."])
        self.assertTrue(os.path.samestat(os.fstat(other), self.base.stat()))

    def test_failed_readback_keeps_the_file_refusal_through_every_release(self) -> None:
        self.generator.generate(self.root, self.output)
        self.generator.check(self.root, self.output)
        file = self.output / "authoring/display.xml"
        (self.base / "another-link").hardlink_to(file)
        before = snapshot(self.output)
        # The path recheck releases its descriptor before the recursive read.
        releases = [self.output, file, file.parent, self.output]
        faults = {index: OSError(errno.EIO, REJECTED_SENTINEL) for index in (2, 3, 4)}
        with (self.releases(releases, faults),
              self.assertRaisesRegex(self.contract.MetadataError, "output-file-custody") as raised):
            self.generator.check(self.root, self.output)
        self.assertEqual(raised.exception.__notes__, ["Metadata regular file close failed.",
                                                      "Metadata directory close failed.",
                                                      "Metadata directory close failed."])
        self.assertEqual(snapshot(self.output), before)


if __name__ == "__main__":
    unittest.main()
