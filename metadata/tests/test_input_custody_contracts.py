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
