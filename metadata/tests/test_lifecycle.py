"""Actual source publication/check transitions, with owned deterministic faults."""

from __future__ import annotations

from collections.abc import Callable, Mapping
import errno
import fcntl
import hashlib
import importlib
import inspect
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
from typing import TYPE_CHECKING
import unittest
from unittest import mock

from fixture_edits import inject_source
from test_pipeline import CLI_RUNTIME_FLAGS, EXPECTED_FILES, REJECTED_SENTINEL, REPOSITORY, SourceFixture, snapshot

if TYPE_CHECKING:
    from metadata.pipeline.contract import Metadata


class LifecycleFixture(SourceFixture):
    @classmethod
    def setUpClass(cls) -> None:
        sys.path.insert(0, str(REPOSITORY))
        try:
            cls.contract = importlib.import_module("metadata.pipeline.contract")
            cls.generator = importlib.import_module("metadata.pipeline.generate")
        finally:
            sys.path.remove(str(REPOSITORY))

    def copy_tool(self, driver: str) -> None:
        """Copy the actual tool and instrument only its owned process driver."""
        (self.root / "metadata/__init__.py").write_bytes((REPOSITORY / "metadata/__init__.py").read_bytes())
        shutil.copytree(REPOSITORY / "metadata/pipeline", self.root / "metadata/pipeline")
        self.entrypoint = self.root / "metadata/pipeline/__main__.py"
        text: str = self.entrypoint.read_text(encoding="utf-8")
        marker: str = '\nif __name__ == "__main__":'
        prefix: str = (
            "\nimport importlib as _qa_importlib\n"
            "_qa_generator = _qa_importlib.import_module('metadata.pipeline.generate')\n"
            "_qa_trigger = Path(__file__).absolute().parents[2] / 'qa-trigger'\n"
        )
        self.entrypoint.write_text(inject_source(text, marker, prefix + driver + marker), encoding="utf-8")

    def trigger(self) -> None:
        (self.root / "qa-trigger").write_text("owned deterministic test trigger", encoding="ascii")

    def assert_no_staging(self) -> None:
        self.assertEqual(list(self.base.glob(".nevrotick-metadata-*")), [])


class CodeIdentityLifecycleTests(LifecycleFixture):
    def test_code_change_during_generation_refuses_publication(self) -> None:
        self.copy_tool("""
_qa_write = _qa_generator._write_payload
_qa_changed = False
def _qa_write_then_change(directory, relative, data):
    global _qa_changed
    _qa_write(directory, relative, data)
    if _qa_trigger.exists() and not _qa_changed:
        helper = Path(__file__).parent / '__init__.py'
        helper.write_bytes(helper.read_bytes() + b'\\n# owned code change during generation\\n')
        _qa_changed = True
_qa_generator._write_payload = _qa_write_then_change
""")
        healthy = self.base / "healthy"
        self.require_success(self.cli("generate", output=healthy))
        self.require_success(self.cli("check", output=healthy))
        before = snapshot(healthy)
        self.trigger()
        self.require_rejection(self.cli("generate", output=self.output))
        self.assertIn(b"owned code change during generation", (self.root / "metadata/pipeline/__init__.py").read_bytes())
        self.assertFalse(self.output.exists())
        self.assertEqual(snapshot(healthy), before)
        self.assert_no_staging()

    def test_code_change_during_check_is_rejected_without_repair(self) -> None:
        self.copy_tool("""
_qa_read = _qa_generator._read_regular
_qa_changed = False
def _qa_read_then_change(directory, name, maximum):
    global _qa_changed
    data = _qa_read(directory, name, maximum)
    if _qa_trigger.exists() and name == 'metadata.json' and not _qa_changed:
        helper = Path(__file__).parent / '__init__.py'
        helper.write_bytes(helper.read_bytes() + b'\\n# owned code change during check\\n')
        _qa_changed = True
    return data
_qa_generator._read_regular = _qa_read_then_change
""")
        self.generate()
        self.require_success(self.cli("check", output=self.output))
        before = snapshot(self.output)
        self.trigger()
        self.require_rejection(self.cli("check", output=self.output))
        self.assertIn(b"owned code change during check", (self.root / "metadata/pipeline/__init__.py").read_bytes())
        self.assertEqual(snapshot(self.output), before)

    def test_replaced_output_root_is_rejected_without_touching_either_tree(self) -> None:
        self.generate()
        self.generator.check(self.root, self.output)
        original = snapshot(self.output)
        moved = self.base / "held-original"
        read = self.generator._read_regular
        changed = False
        replacement = None

        def replace_after_read(directory: int, name: str, maximum: int) -> bytes:
            nonlocal changed, replacement
            data = read(directory, name, maximum)
            if name == "metadata.json" and not changed:
                self.output.rename(moved)
                shutil.copytree(moved, self.output)
                (self.output / "metadata.json").write_bytes(b'{"wrong": "' + REJECTED_SENTINEL.encode() + b'"}')
                replacement = snapshot(self.output)
                changed = True
            return data

        with mock.patch.object(self.generator, "_read_regular", side_effect=replace_after_read):
            with self.assertRaises(self.contract.MetadataError):
                self.generator.check(self.root, self.output)
        self.assertTrue(changed)
        self.assertEqual(snapshot(moved), original)
        self.assertEqual(snapshot(self.output), replacement)
        self.assert_no_staging()

    def test_source_change_during_check_is_rejected_without_output_writes(self) -> None:
        self.generate()
        before = snapshot(self.output)
        read = self.generator._read_regular
        changed = False

        def change_after_read(directory: int, name: str, maximum: int) -> bytes:
            nonlocal changed
            data = read(directory, name, maximum)
            if name == "metadata.json" and not changed:
                self.record.write_bytes(self.record.read_bytes() + b"\n# source changed during check\n")
                changed = True
            return data

        with mock.patch.object(self.generator, "_read_regular", side_effect=change_after_read):
            with self.assertRaises(self.contract.MetadataError):
                self.generator.check(self.root, self.output)
        self.assertTrue(changed)
        self.assertEqual(snapshot(self.output), before)


class PublicationFaultTests(LifecycleFixture):
    def test_staging_acquisition_retains_the_actual_directory(self) -> None:
        """Observe the original directory acquisition and retirement before fixture cleanup."""
        real_open: Callable[..., int] = os.open
        real_close: Callable[[int], None] = os.close
        expected_flags: int = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC
        staging_fd: int | None = None
        staging_identity: os.stat_result | None = None
        close_attempted: bool = False
        closed: bool = False

        def release_unretired() -> None:
            if staging_fd is None or staging_identity is None or close_attempted:
                return
            try:
                current: os.stat_result = os.fstat(staging_fd)
            except OSError as error:
                if error.errno != errno.EBADF:
                    raise
                return
            if os.path.samestat(current, staging_identity):
                real_close(staging_fd)

        self.addCleanup(release_unretired)

        def observe_open(path: str | bytes | os.PathLike[str] | os.PathLike[bytes],
                         flags: int, mode: int = 0o777, *, dir_fd: int | None = None) -> int:
            nonlocal staging_fd, staging_identity
            descriptor: int = real_open(path, flags, mode, dir_fd=dir_fd)
            if not isinstance(path, str) or not path.startswith(".nevrotick-metadata-"):
                return descriptor
            try:
                self.assertIsNone(staging_fd, "One original staging directory must be acquired")
                # Record the requested acquisition contract separately from the
                # actual descriptor state. Python also enforces noninheritance.
                self.assertEqual(flags, expected_flags)
                if dir_fd is None:
                    raise AssertionError("Missing parent directory descriptor")
                self.assertTrue(os.path.samestat(os.fstat(dir_fd), self.base.stat()))
                opened: os.stat_result = os.fstat(descriptor)
                self.assertTrue(stat.S_ISDIR(opened.st_mode))
                self.assertEqual(opened.st_mode & 0o077, 0)
                self.assertTrue(os.path.samestat(opened, (self.base / path).lstat()))
                self.assertEqual(fcntl.fcntl(descriptor, fcntl.F_GETFL) & os.O_ACCMODE,
                                 os.O_RDONLY)
                self.assertFalse(os.get_inheritable(descriptor))
                staging_fd = descriptor
                staging_identity = opened
            except BaseException:
                real_close(descriptor)
                raise
            return descriptor

        def observe_close(descriptor: int) -> None:
            nonlocal close_attempted, closed
            if descriptor == staging_fd and not close_attempted:
                close_attempted = True
                real_close(descriptor)
                closed = True
            else:
                real_close(descriptor)

        with (mock.patch.object(os, "open", side_effect=observe_open) as tracked_open,
              mock.patch.object(os, "close", side_effect=observe_close),
              mock.patch.object(os, "supports_dir_fd", os.supports_dir_fd | {tracked_open})):
            result: Mapping[str, object] = self.generator.generate(self.root, self.output)

        self.assertEqual(result["status"], "generated-source")
        self.assertTrue(closed, "The producer must retire the original descriptor")
        if staging_fd is None or staging_identity is None:
            raise AssertionError("Staging acquisition was not observed")
        with self.assertRaises(OSError) as retired:
            os.fstat(staging_fd)
        self.assertEqual(retired.exception.errno, errno.EBADF)
        self.assertTrue(os.path.samestat(staging_identity, self.output.stat()))
        self.assert_no_staging()
        self.require_success(self.cli("check", output=self.output))

    def test_existing_output_refuses_before_staging(self) -> None:
        self.generate()
        before: dict[str, bytes] = snapshot(self.output)
        signature: inspect.Signature = inspect.signature(self.generator.generate)
        name: str
        for name in ("root", "output", "source"):
            self.assertIs(signature.parameters[name].kind,
                          inspect.Parameter.POSITIONAL_OR_KEYWORD)
        with (mock.patch.object(os, "stat", wraps=os.stat) as observe_destination,
              mock.patch.object(self.generator, "_new_staging_directory",
                                wraps=self.generator._new_staging_directory) as create,
              self.assertRaisesRegex(self.contract.MetadataError, "^output-already-exists$")):
            self.generator.generate(root=self.root, output=self.output, source=None,
                                    stage="source")
        entry_checks: list[object] = [
            call.kwargs.get("follow_symlinks")
            for call in observe_destination.call_args_list
            if call.args == (self.output.name,) and call.kwargs.get("dir_fd") is not None
        ]
        self.assertEqual(len(entry_checks), 1)
        self.assertIs(entry_checks[0], False)
        create.assert_not_called()
        self.assertEqual(snapshot(self.output), before)
        self.assert_no_staging()
        fresh: Path = self.base / "fresh"
        self.generator.generate(root=self.root, output=fresh, source=None, stage="source")
        self.require_success(self.cli("check", output=fresh))

    def test_destination_present_at_publication_refuses_before_rename(self) -> None:
        write: Callable[[int, str, bytes], None] = self.generator._write_payload
        introduced: bool = False
        sentinel: bytes = b"owned independent destination"

        def introduce_after_write(directory: int, relative: str, data: bytes) -> None:
            nonlocal introduced
            write(directory, relative, data)
            if not introduced:
                self.output.mkdir()
                (self.output / "original.txt").write_bytes(sentinel)
                introduced = True

        with (mock.patch.object(os, "stat", wraps=os.stat) as observe_destination,
              mock.patch.object(self.generator, "_write_payload", side_effect=introduce_after_write),
              mock.patch.object(os, "rename", wraps=os.rename) as rename,
              self.assertRaisesRegex(self.contract.MetadataError, "^output-already-exists$")):
            self.generator.generate(self.root, self.output)
        self.assertTrue(introduced, "The destination must become present after preparation starts")
        entry_checks: list[object] = [
            call.kwargs.get("follow_symlinks")
            for call in observe_destination.call_args_list
            if call.args == (self.output.name,) and call.kwargs.get("dir_fd") is not None
        ]
        self.assertEqual(len(entry_checks), 2)
        self.assertIs(entry_checks[0], False)
        self.assertIs(entry_checks[1], False)
        rename.assert_not_called()
        self.assertEqual(snapshot(self.output), {"original.txt": sentinel})
        self.assert_no_staging()
        fresh: Path = self.base / "fresh"
        self.generator.generate(self.root, fresh)
        self.require_success(self.cli("check", output=fresh))

    def test_file_flush_failure_is_precommit_and_cleans_staging(self) -> None:
        fsync = self.generator.os.fsync
        reached = False

        def fail_file(descriptor: int) -> None:
            nonlocal reached
            if stat.S_ISREG(os.fstat(descriptor).st_mode):
                reached = True
                raise OSError(errno.EIO, "owned file flush fault")
            fsync(descriptor)

        with mock.patch.object(self.generator.os, "fsync", side_effect=fail_file):
            with self.assertRaises(OSError):
                self.generator.generate(self.root, self.output)
        self.assertTrue(reached)
        self.assertFalse(self.output.exists())
        self.assert_no_staging()
        self.generate()

    def test_child_directory_flush_failure_is_precommit_and_cleans_staging(self) -> None:
        fsync = self.generator.os.fsync
        reached = False

        def fail_child_directory(descriptor: int) -> None:
            nonlocal reached
            info = os.fstat(descriptor)
            if stat.S_ISDIR(info.st_mode):
                for staging in self.base.glob(".nevrotick-metadata-*"):
                    child = staging / "authoring"
                    if child.exists():
                        current = child.stat()
                        if (info.st_dev, info.st_ino) == (current.st_dev, current.st_ino):
                            reached = True
                            raise OSError(errno.EIO, "owned child-directory flush fault")
            fsync(descriptor)

        with mock.patch.object(self.generator.os, "fsync", side_effect=fail_child_directory):
            with self.assertRaises(OSError):
                self.generator.generate(self.root, self.output)
        self.assertTrue(reached, "A containing-directory flush must actually be reached")
        self.assertFalse(self.output.exists())
        self.assert_no_staging()
        self.generate()

    def test_final_staging_flush_failure_is_precommit_and_cleans_staging(self) -> None:
        fsync = self.generator.os.fsync
        reached = False

        def fail_complete_staging(descriptor: int) -> None:
            nonlocal reached
            info = os.fstat(descriptor)
            if stat.S_ISDIR(info.st_mode):
                for staging in self.base.glob(".nevrotick-metadata-*"):
                    current = staging.stat()
                    if ((info.st_dev, info.st_ino) == (current.st_dev, current.st_ino)
                            and set(snapshot(staging)) == EXPECTED_FILES):
                        reached = True
                        raise OSError(errno.EIO, "owned complete-staging flush fault")
            fsync(descriptor)

        with mock.patch.object(self.generator.os, "fsync", side_effect=fail_complete_staging):
            with self.assertRaises(OSError):
                self.generator.generate(self.root, self.output)
        self.assertTrue(reached)
        self.assertFalse(self.output.exists())
        self.assert_no_staging()
        self.generate()

    def test_rename_failure_is_precommit_and_prior_candidate_survives(self) -> None:
        prior = self.base / "prior"
        self.require_success(self.cli("generate", output=prior))
        before = snapshot(prior)
        with mock.patch.object(self.generator.os, "rename", side_effect=OSError(errno.EIO, "owned rename fault")) as rename:
            with self.assertRaises(OSError):
                self.generator.generate(self.root, self.output)
        self.assertEqual(rename.call_count, 1)
        self.assertFalse(self.output.exists())
        self.assertEqual(snapshot(prior), before)
        self.assert_no_staging()
        self.generate()

    def test_zero_progress_write_is_rejected_and_cleans_staging(self) -> None:
        with mock.patch.object(self.generator.os, "write", return_value=0) as write:
            with self.assertRaises(self.contract.MetadataError):
                self.generator.generate(self.root, self.output)
        self.assertEqual(write.call_count, 1)
        self.assertFalse(self.output.exists())
        self.assert_no_staging()
        self.generate()

    def test_precommit_cleanup_error_keeps_the_rename_failure(self) -> None:
        """Fail cleanup reporting after real removal without masking the original refusal."""
        primary = OSError(errno.EIO, "rename fault")
        remove = self.generator._remove_staging

        def remove_then_fail(parent: int, name: str, staging: int) -> None:
            remove(parent, name, staging)
            raise OSError(errno.EIO, REJECTED_SENTINEL)

        with (mock.patch.object(os, "rename", side_effect=primary),
              mock.patch.object(self.generator, "_remove_staging", remove_then_fail),
              self.assertRaises(OSError) as caught):
            self.generator.generate(self.root, self.output)
        self.assertIs(caught.exception, primary)
        self.assertEqual(primary.__notes__, ["Private staging cleanup failed."])
        self.assertFalse(self.output.exists())
        self.assert_no_staging()

    def test_parent_flush_failure_preserves_published_tree_and_reports_uncertainty(self) -> None:
        fsync = self.generator.os.fsync
        parent_info = self.base.stat()
        reached = False

        def fail_parent(descriptor: int) -> None:
            nonlocal reached
            info = os.fstat(descriptor)
            if (info.st_dev, info.st_ino) == (parent_info.st_dev, parent_info.st_ino):
                reached = True
                raise OSError(errno.EIO, "owned parent flush fault")
            fsync(descriptor)

        error = None
        with mock.patch.object(self.generator.os, "fsync", side_effect=fail_parent):
            try:
                self.generator.generate(self.root, self.output)
            except Exception as caught:
                error = caught
        self.assertTrue(reached)
        self.assertEqual(set(snapshot(self.output)), EXPECTED_FILES)
        self.assert_no_staging()
        before = snapshot(self.output)
        self.assertIsInstance(error, self.contract.MetadataError)
        self.assertEqual(type(error).__name__, "PublicationUncertainError")
        self.assertEqual(str(error), "metadata-publication-durability-unconfirmed")
        # Reconciliation checks visible bytes; it cannot prove a lost flush acknowledgement.
        self.require_success(self.cli("check", output=self.output))
        self.require_rejection(self.cli("generate", output=self.output))
        self.assertEqual(snapshot(self.output), before)

    def install_parent_flush_fault(self) -> None:
        """Fail only the final parent flush in a triggered copy of the real CLI."""
        self.copy_tool("""
_qa_fsync = _qa_generator.os.fsync
_qa_close = _qa_generator.os.close
_qa_fail_closes = False
def _qa_fsync_parent(descriptor):
    global _qa_fail_closes
    if _qa_trigger.exists() and '--output' in sys.argv:
        output = Path(sys.argv[sys.argv.index('--output') + 1])
        parent = output.parent.stat()
        observed = _qa_generator.os.fstat(descriptor)
        if (observed.st_dev, observed.st_ino) == (parent.st_dev, parent.st_ino):
            _qa_fail_closes = output.name == 'combined'
            raise OSError(5, 'PRIVATE-REJECTED-CONTENT-934781')
    return _qa_fsync(descriptor)
def _qa_close_after_flush(descriptor):
    _qa_close(descriptor)
    if _qa_fail_closes:
        with _qa_trigger.open('a') as trace:
            trace.write(' close')
        raise OSError(5, 'PRIVATE-REJECTED-CONTENT-934781')
_qa_generator.os.fsync = _qa_fsync_parent
_qa_generator.os.close = _qa_close_after_flush
""")

    def test_cli_publication_uncertainty_has_distinct_redacted_outcome(self) -> None:
        self.install_parent_flush_fault()
        healthy = self.base / "healthy"
        self.require_success(self.cli("generate", output=healthy))
        self.require_success(self.cli("check", output=healthy))
        expected = snapshot(healthy)
        self.assertEqual(set(expected), EXPECTED_FILES)
        self.trigger()
        for output in (self.output, self.base / "combined"):
            with self.subTest(output=output.name):
                result = self.cli("generate", output=output)
                self.assertEqual(snapshot(output), expected)
                self.assertEqual(result.returncode, 3, result.stderr)
                self.assertEqual(result.stderr, "")
                self.assertEqual(json.loads(result.stdout), {
                    "schema_version": 1, "status": "publication-uncertain", "durability": "unconfirmed",
                    "action": "check-existing-output-before-retry",
                })
                self.assertNotIn(str(self.base), result.stdout)
                self.assertNotIn(REJECTED_SENTINEL, result.stdout)
                self.require_success(self.cli("check", output=output))
                self.require_rejection(self.cli("generate", output=output))
                self.assertEqual(snapshot(output), expected)
                self.assert_no_staging()
        self.assertEqual((self.root / "qa-trigger").read_text().count(" close"), 2)

    def failed_delivery(self, command: str, output: Path, sink: str) -> subprocess.CompletedProcess[str]:
        """Observe the interpreter's actual exit after losing its report destination."""
        if sink == "closed-reader":
            reader, writer = os.pipe()
            os.close(reader)
        else:
            writer = os.open("/dev/full", os.O_WRONLY)
        try:
            return subprocess.run(
                [sys.executable, *CLI_RUNTIME_FLAGS, str(self.entrypoint), command,
                 "--root", str(self.root), "--output", str(output)],
                cwd=self.base, stdout=writer, stderr=writer if sink == "both-full" else subprocess.PIPE,
                text=True, encoding="utf-8", timeout=15, check=False,
            )
        finally:
            os.close(writer)

    def test_cli_lost_report_preserves_publication_and_uncertainty(self) -> None:
        """Neither a failed receipt nor a failed diagnostic may mask the rename outcome."""
        for uncertain in (False, True):
            if uncertain:
                self.install_parent_flush_fault()
            healthy = self.base / f"healthy-{uncertain}"
            report = self.require_success(self.cli("generate", output=healthy))
            self.assertEqual(report["status"], "generated-source")
            expected = snapshot(healthy)
            self.assertEqual(set(expected), EXPECTED_FILES)
            if uncertain:
                self.trigger()
            for sink in ("full", "closed-reader", "both-full"):
                with self.subTest(uncertain=uncertain, sink=sink):
                    output = self.base / f"published-{uncertain}-{sink}"
                    result = self.failed_delivery("generate", output, sink)
                    self.assertEqual(snapshot(output), expected)
                    self.assert_no_staging()
                    checked = self.require_success(self.cli("check", output=output))
                    self.assertEqual(checked["status"], "checked-source")
                    self.require_rejection(self.cli("generate", output=output))
                    self.assertEqual(snapshot(output), expected)
                    self.assertEqual(result.returncode, 3 if uncertain else 4, result.stderr)
                    if sink != "both-full":
                        self.assertEqual(result.stderr, "Metadata error: report-delivery-unconfirmed\n")

    def test_cli_short_report_after_acknowledged_publication(self) -> None:
        """Leave space for one byte at stdout's offset, with room for every generated file."""
        limit = 1024 * 1024
        self.copy_tool(f"""
import resource
resource.setrlimit(resource.RLIMIT_FSIZE, ({limit}, resource.getrlimit(resource.RLIMIT_FSIZE)[1]))
""")
        healthy = self.base / "healthy"
        self.require_success(self.cli("generate", output=healthy))
        with (self.base / "short.stdout").open("w+b") as stream:
            offset = limit - 1
            stream.seek(offset)
            result = subprocess.run(
                [sys.executable, *CLI_RUNTIME_FLAGS, str(self.entrypoint), "generate",
                 "--root", str(self.root), "--output", str(self.output)],
                cwd=self.base, stdout=stream, stderr=subprocess.PIPE, timeout=15, check=False,
            )
            stream.seek(offset)
            self.assertEqual(stream.read(), b"{")
        self.assertEqual(result.returncode, 4, result.stderr)
        self.assertEqual(result.stderr, b"Metadata error: report-delivery-unconfirmed\n")
        self.assertEqual(snapshot(self.output), snapshot(healthy))
        self.require_success(self.cli("check", output=self.output))
        self.assert_no_staging()

    def test_cli_lost_read_only_report_does_not_claim_publication(self) -> None:
        self.generate()
        before = snapshot(self.output)
        result = self.failed_delivery("check", self.output, "full")
        self.assertEqual(snapshot(self.output), before)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(result.stderr, "Metadata error: report-delivery-unconfirmed\n")
        self.require_success(self.cli("check", output=self.output))

    def test_directory_close_faults_preserve_cause_and_attempt_both_releases(self) -> None:
        """Observe each real close before injecting its error, including a failed final flush."""
        fsync, close = os.fsync, os.close
        parent = self.base.stat()
        for fail_flush, faults in ((True, ("staging",)), (True, ("parent",)),
                                   (True, ("staging", "parent")), (False, ("staging", "parent"))):
            with self.subTest(fail_flush=fail_flush, faults=faults):
                output = self.base / f"published-{fail_flush}-{'-'.join(faults)}"
                flush_fault = OSError(errno.EIO, REJECTED_SENTINEL)
                close_faults = {role: OSError(errno.EIO, REJECTED_SENTINEL) for role in faults}
                releases: list[str] = []
                pending: set[int] = set()

                def final_flush(descriptor: int) -> None:
                    if os.path.samestat(os.fstat(descriptor), parent):
                        pending.add(descriptor)
                        if fail_flush:
                            raise flush_fault
                    fsync(descriptor)

                def close_directory(descriptor: int) -> None:
                    if not output.exists():
                        return close(descriptor)
                    observed = os.fstat(descriptor)
                    role = "parent" if os.path.samestat(observed, parent) else "staging"
                    if role == "staging":
                        self.assertTrue(os.path.samestat(observed, output.stat()))
                    close(descriptor)
                    pending.discard(descriptor)
                    releases.append(role)
                    if role in close_faults:
                        raise close_faults[role]

                try:
                    with (mock.patch.object(os, "fsync", final_flush),
                          mock.patch.object(os, "close", close_directory),
                          self.assertRaises(self.generator.PublicationUncertainError) as caught):
                        self.generator.generate(self.root, output)
                    self.assertEqual(releases, ["staging", "parent"])
                    self.assertFalse(pending)
                finally:
                    for descriptor in pending:
                        close(descriptor)
                error = caught.exception
                self.assertIs(error.__cause__, flush_fault if fail_flush else close_faults["staging"])
                self.assertEqual(error.__notes__, [f"Metadata {role} directory close failed." for role in faults])
                self.assertEqual(set(snapshot(output)), EXPECTED_FILES)
                self.assert_no_staging()
                self.generator.check(self.root, output)

    def test_owned_descriptors_are_released_after_precommit_failure(self) -> None:
        descriptors = Path("/proc/self/fd")
        if not descriptors.is_dir():
            self.skipTest("Linux descriptor observation is unavailable on this POSIX host")
        before = len(list(descriptors.iterdir()))
        for _ in range(3):
            with mock.patch.object(self.generator.os, "write", return_value=0):
                with self.assertRaises(self.contract.MetadataError):
                    self.generator.generate(self.root, self.output)
        self.assertEqual(len(list(descriptors.iterdir())), before)
        self.assertFalse(self.output.exists())
        self.assert_no_staging()


class ReadbackCleanupBoundaryTests(LifecycleFixture):
    """Exercise current source readback and named staging ownership directly."""

    def test_readback_commands_accept_named_arguments_and_keyword_only_stage(self) -> None:
        self.generate()
        observed: dict[str, bytes] = snapshot(self.output)
        checked: tuple[object, dict[str, bytes]] = self.generator._read_checked_generation(
            root=self.root, output=self.output, source=self.record, stage="source")
        self.assertEqual(checked[0], self.contract.load_metadata(self.root, self.record))
        self.assertEqual(checked[1], observed)
        report: dict[str, object] = self.generator.check(
            root=self.root, output=self.output, source=self.record, stage="source")
        self.assertEqual(report["status"], "checked-source")
        self.assertEqual(report["file_count"], len(observed))
        handoff: dict[str, object] = self.generator.inspect_msix(
            root=self.root, output=self.output, source=self.record, stage="source")
        self.assertEqual(handoff["status"], "assembly-inputs-incomplete")
        self.assertIs(handoff["assembly_ready"], False)
        commands: tuple[Callable[..., object], ...] = (
            self.generator._read_checked_generation, self.generator.check,
            self.generator.inspect_msix)
        for command in commands:
            with self.subTest(command=command.__name__), self.assertRaises(TypeError):
                command(self.root, self.output, self.record, "source")
        self.assertEqual(snapshot(self.output), observed)

    def test_readback_counts_receipt_bytes_at_exact_aggregate_boundary(self) -> None:
        self.generate()
        observed: dict[str, bytes] = snapshot(self.output)
        total: int = sum(len(data) for data in observed.values())
        # The producer's payload budget excludes the final receipt. Leave its
        # payload within budget in both neighbors, reaching the readback sum.
        self.assertGreater(len(observed["receipt.json"]), 1)
        with mock.patch.object(self.generator, "MAX_OUTPUT_TOTAL", total):
            report: dict[str, object] = self.generator.check(self.root, self.output)
            self.assertEqual(report["status"], "checked-source")
            self.assertEqual(report["file_count"], len(observed))
        with (mock.patch.object(self.generator, "MAX_OUTPUT_TOTAL", total - 1),
              self.assertRaisesRegex(self.contract.MetadataError, "^output-content-mismatch$")):
            self.generator.check(self.root, self.output)
        self.assertEqual(snapshot(self.output), observed)

    def test_readback_enforces_default_file_custody_limit(self) -> None:
        self.generate()
        original: dict[str, bytes] = snapshot(self.output)
        self.assertEqual(self.generator.check(self.root, self.output)["status"], "checked-source")
        leaf: Path = self.output / "metadata.json"
        raw: bytes = original["metadata.json"]
        limit: int = 1_048_576
        self.assertLess(len(raw), limit - 1)
        cases: tuple[tuple[int, str], ...] = (
            (limit - 1, "output-content-mismatch"),
            (limit, "output-content-mismatch"),
            (limit + 1, "output-file-custody"),
        )
        size: int
        reason: str
        try:
            for size, reason in cases:
                with self.subTest(size=size):
                    padded: bytes = raw + b" " * (size - len(raw))
                    leaf.write_bytes(padded)
                    self.assertEqual(leaf.stat().st_size, size)
                    observed: dict[str, bytes] = {**original, "metadata.json": padded}
                    self.assertLess(sum(map(len, observed.values())), 4_194_304)
                    with self.assertRaisesRegex(self.contract.MetadataError, f"^{reason}$"):
                        self.generator.check(self.root, self.output)
                    self.assertTrue(snapshot(self.output) == observed, "check changed the owned output tree")
        finally:
            leaf.write_bytes(raw)
        self.assertEqual(self.generator.check(self.root, self.output)["status"], "checked-source")
        self.assertTrue(snapshot(self.output) == original, "restored output tree differs")

    def test_producer_enforces_default_aggregate_output_limit(self) -> None:
        model: Metadata = self.contract.load_metadata(self.root, self.record)
        original: dict[str, bytes] = self.generator.build_outputs(model)
        encoder: Callable[[object], bytes] = self.generator._json
        file_limit: int = 1_048_576
        total_limit: int = 4_194_304
        original_total: int = sum(map(len, original.values()))
        self.assertLess(original_total, total_limit - 1)
        json_names: list[str] = sorted(name for name in original if name.endswith(".json"))
        self.assertEqual(len({original[name] for name in json_names}), len(json_names))
        before: set[Path] = set(self.base.iterdir())
        self.assertFalse(self.output.exists())

        target: int
        for target in (total_limit - 1, total_limit, total_limit + 1):
            with self.subTest(total=target):
                remaining: int = target - original_total
                replacements: dict[bytes, bytes] = {}
                name: str
                for name in json_names:
                    raw: bytes = original[name]
                    room: int = file_limit - len(raw)
                    self.assertGreaterEqual(room, 0)
                    amount: int = min(remaining, room)
                    if amount:
                        replacements[raw] = raw + b" " * amount
                        remaining -= amount
                self.assertEqual(remaining, 0)
                expected: dict[str, bytes] = {
                    name: replacements.get(raw, raw) for name, raw in original.items()
                }
                self.assertEqual(sum(map(len, expected.values())), target)
                self.assertTrue(all(len(raw) <= file_limit for raw in expected.values()))

                observed_padding: list[tuple[int, int]] = []

                def padded_json(value: object) -> bytes:
                    raw: bytes = encoder(value)
                    padded: bytes = replacements.get(raw, raw)
                    if raw in replacements:
                        observed_padding.append((len(raw), len(padded)))
                    return padded

                # Whitespace changes the bytes under the real producer budget
                # while preserving the facts checked by the delivery reader.
                with mock.patch.object(self.generator, "_json", side_effect=padded_json):
                    if target <= total_limit:
                        self.assertTrue(self.generator.build_outputs(model) == expected, "padded producer outputs differ")
                    else:
                        with self.assertRaisesRegex(self.contract.MetadataError, "^output-budget$"):
                            self.generator.generate(self.root, self.output, source=self.record)
                self.assertCountEqual(observed_padding, [
                    (len(raw), len(padded)) for raw, padded in replacements.items()
                ])
                self.assertFalse(self.output.exists())
                self.assertEqual(set(self.base.iterdir()), before)
        self.assertEqual(self.generator.build_outputs(model), original)

    def test_complete_generation_enforces_default_aggregate_output_limit(self) -> None:
        """The actual receipt must fit within the same budget as the payload."""
        self.generator.generate(self.root, self.output, source=self.record)
        original: dict[str, bytes] = snapshot(self.output)
        original_receipt: dict[str, object] = json.loads(original["receipt.json"])
        payload: dict[str, bytes] = {name: raw for name, raw in original.items() if name != "receipt.json"}
        payload_total: int = sum(map(len, payload.values()))
        json_names: list[str] = sorted(name for name in payload if name.endswith(".json"))
        self.assertEqual(len({payload[name] for name in json_names}), len(json_names))
        encoder: Callable[[object], bytes] = self.generator._json
        total_limit: int = 4_194_304
        file_limit: int = 1_048_576

        target: int
        for target in (total_limit - 1, total_limit, total_limit + 1):
            with self.subTest(total=target):
                # Calculate the receipt independently. Padded sizes can gain
                # decimal digits, so adjust the payload until both fit exactly.
                payload_target: int = target - len(original["receipt.json"])
                replacements: dict[bytes, bytes] = {}
                expected: dict[str, bytes] = {}
                for _ in range(4):
                    remaining: int = payload_target - payload_total
                    replacements.clear()
                    name: str
                    for name in json_names:
                        raw: bytes = payload[name]
                        amount: int = min(remaining, file_limit - len(raw))
                        self.assertGreaterEqual(amount, 0)
                        if amount:
                            replacements[raw] = raw + b" " * amount
                            remaining -= amount
                    self.assertEqual(remaining, 0)
                    expected = {name: replacements.get(raw, raw) for name, raw in payload.items()}
                    receipt: dict[str, object] = {**original_receipt, "files": [
                        {"path": name, "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}
                        for name, raw in sorted(expected.items())
                    ]}
                    expected["receipt.json"] = (json.dumps(
                        receipt, ensure_ascii=False, allow_nan=False, sort_keys=True, indent=2) + "\n").encode("utf-8")
                    difference: int = target - sum(map(len, expected.values()))
                    if difference == 0:
                        break
                    payload_target += difference
                self.assertEqual(sum(map(len, expected.values())), target)
                self.assertLess(payload_target, total_limit)
                self.assertTrue(all(len(raw) <= file_limit for raw in expected.values()))

                def padded_json(value: object) -> bytes:
                    raw: bytes = encoder(value)
                    return replacements.get(raw, raw)

                destination: Path = self.base / f"complete-{target}"
                before: set[Path] = set(self.base.iterdir())
                with mock.patch.object(self.generator, "_json", side_effect=padded_json):
                    if target <= total_limit:
                        report: dict[str, object] = self.generator.generate(self.root, destination, source=self.record)
                        self.assertEqual(report["status"], "generated-source")
                        observed: dict[str, bytes] = snapshot(destination)
                        self.assertTrue(observed == expected, "published complete tree differs")
                        self.assertEqual(sum(map(len, observed.values())), target)
                        self.assertEqual(self.generator.check(self.root, destination, source=self.record)["status"], "checked-source")
                    else:
                        with (mock.patch.object(self.generator, "_new_staging_directory",
                                                wraps=self.generator._new_staging_directory) as staging,
                              self.assertRaisesRegex(self.contract.MetadataError, "^output-budget$")):
                            self.generator.generate(self.root, destination, source=self.record)
                        staging.assert_not_called()
                        self.assertFalse(destination.exists())
                        self.assertEqual(set(self.base.iterdir()), before)
                self.assertTrue(snapshot(self.output) == original, "earlier generation changed")
                self.assert_no_staging()
        self.assertEqual(self.generator.check(self.root, self.output, source=self.record)["status"], "checked-source")

    def test_generation_enforces_default_receipt_file_limit(self) -> None:
        """A receipt within the aggregate limit is still a bounded file."""
        self.generator.generate(self.root, self.output, source=self.record)
        original: dict[str, bytes] = snapshot(self.output)
        receipt: bytes = original["receipt.json"]
        encoder: Callable[[object], bytes] = self.generator._json
        file_limit: int = 1_048_576
        self.assertLess(len(receipt), file_limit - 1)

        size: int
        for size in (file_limit - 1, file_limit, file_limit + 1):
            with self.subTest(receipt_size=size):
                padded: bytes = receipt + b" " * (size - len(receipt))
                expected: dict[str, bytes] = {**original, "receipt.json": padded}
                self.assertLess(sum(map(len, expected.values())), 4_194_304)

                def padded_json(value: object) -> bytes:
                    raw: bytes = encoder(value)
                    return padded if raw == receipt else raw

                destination: Path = self.base / f"receipt-{size}"
                before: set[Path] = set(self.base.iterdir())
                with mock.patch.object(self.generator, "_json", side_effect=padded_json):
                    if size <= file_limit:
                        self.generator.generate(self.root, destination, source=self.record)
                        observed: dict[str, bytes] = snapshot(destination)
                        self.assertTrue(observed == expected, "published receipt differs")
                        self.assertEqual(len(observed["receipt.json"]), size)
                        self.assertEqual(self.generator.check(self.root, destination, source=self.record)["status"], "checked-source")
                    else:
                        with (mock.patch.object(self.generator, "_new_staging_directory",
                                                wraps=self.generator._new_staging_directory) as staging,
                              self.assertRaisesRegex(self.contract.MetadataError, "^output-budget$")):
                            self.generator.generate(self.root, destination, source=self.record)
                        staging.assert_not_called()
                        self.assertFalse(destination.exists())
                        self.assertEqual(set(self.base.iterdir()), before)
                self.assertTrue(snapshot(self.output) == original, "earlier generation changed")
                self.assert_no_staging()

    def test_readback_rejects_missing_expected_file_and_preserves_tree(self) -> None:
        self.generate()
        original: dict[str, bytes] = snapshot(self.output)
        removed: Path = self.output / "metadata.json"
        removed.unlink()
        remaining: dict[str, bytes] = {name: data for name, data in original.items()
                                       if name != "metadata.json"}
        with self.assertRaisesRegex(self.contract.MetadataError, "^missing-output-file$"):
            self.generator.check(self.root, self.output)
        self.assertEqual(snapshot(self.output), remaining)
        removed.write_bytes(original["metadata.json"])
        self.generator.check(self.root, self.output)
        self.assertEqual(snapshot(self.output), original)

    def held_directory(self, path: Path) -> int:
        """Own one actual fixture descriptor until test cleanup."""
        descriptor: int = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
                                  | os.O_CLOEXEC)
        self.addCleanup(os.close, descriptor)
        return descriptor

    def test_parent_identity_refuses_both_orders_of_distinct_directories(self) -> None:
        first: Path = self.base / "first-parent"
        second: Path = self.base / "second-parent"
        first.mkdir()
        second.mkdir()
        first_fd: int = self.held_directory(first)
        second_fd: int = self.held_directory(second)
        self.assertFalse(os.path.samestat(os.fstat(first_fd), os.fstat(second_fd)))
        for path, descriptor, foreign in ((first, first_fd, second_fd),
                                          (second, second_fd, first_fd)):
            with self.subTest(path=path.name):
                self.generator._parent_unchanged(path, descriptor)
                with self.assertRaisesRegex(self.contract.MetadataError, "^output-parent-changed$"):
                    self.generator._parent_unchanged(path, foreign)
                self.assertTrue(os.path.samestat(path.stat(), os.fstat(descriptor)))

    def test_staging_cleanup_refuses_distinct_identity_in_both_orders(self) -> None:
        parent_fd: int = self.held_directory(self.base)
        sentinel: bytes = b"owned independent staging sentinel"
        for current_is_lower in (True, False):
            with self.subTest(current_is_lower=current_is_lower):
                first: Path = self.base / f"staging-{current_is_lower}-first"
                second: Path = self.base / f"staging-{current_is_lower}-second"
                for directory in (first, second):
                    directory.mkdir()
                    (directory / "sentinel").write_bytes(sentinel)
                first_fd: int = self.held_directory(first)
                second_fd: int = self.held_directory(second)
                first_info: os.stat_result = os.fstat(first_fd)
                second_info: os.stat_result = os.fstat(second_fd)
                first_identity: tuple[int, int] = (first_info.st_dev, first_info.st_ino)
                second_identity: tuple[int, int] = (second_info.st_dev, second_info.st_ino)
                self.assertNotEqual(first_identity, second_identity)
                current: Path
                foreign_fd: int
                if (first_identity < second_identity) == current_is_lower:
                    current, foreign_fd = first, second_fd
                else:
                    current, foreign_fd = second, first_fd
                with self.assertRaisesRegex(self.contract.MetadataError,
                                            "^output-cleanup-custody-lost$"):
                    self.generator._remove_staging(parent_fd, current.name, foreign_fd)
                for directory in (first, second):
                    self.assertEqual(snapshot(directory), {"sentinel": sentinel})
                self.assertTrue(os.path.samestat(first.stat(), first_info))
                self.assertTrue(os.path.samestat(second.stat(), second_info))

    def test_staging_cleanup_refuses_symlink_even_to_held_directory(self) -> None:
        staging: Path = self.base / "staging-original"
        moved: Path = self.base / "staging-moved"
        staging.mkdir()
        sentinel: bytes = b"owned staging before replacement"
        (staging / "sentinel").write_bytes(sentinel)
        parent_fd: int = self.held_directory(self.base)
        staging_fd: int = self.held_directory(staging)
        staging.rename(moved)
        staging.symlink_to(moved.name, target_is_directory=True)
        self.assertTrue(os.path.samestat(staging.stat(), os.fstat(staging_fd)))
        self.assertTrue(staging.is_symlink())
        with self.assertRaisesRegex(self.contract.MetadataError, "^output-cleanup-custody-lost$"):
            self.generator._remove_staging(parent_fd, staging.name, staging_fd)
        self.assertTrue(staging.is_symlink())
        self.assertEqual(os.readlink(staging), moved.name)
        self.assertEqual(snapshot(moved), {"sentinel": sentinel})
        # Restore the exact held name and observe legitimate owned cleanup.
        staging.unlink()
        moved.rename(staging)
        self.assertTrue(os.path.samestat(staging.stat(), os.fstat(staging_fd)))
        self.generator._remove_staging(parent_fd, staging.name, staging_fd)
        self.assertFalse(staging.exists())
        self.assertFalse(moved.exists())


if __name__ == "__main__":
    unittest.main()
