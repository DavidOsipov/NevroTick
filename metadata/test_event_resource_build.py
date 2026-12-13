"""Portable boundary controls for the maintained Windows event-resource link."""

from __future__ import annotations

from collections.abc import Callable, Iterator
from contextlib import contextmanager, redirect_stderr, redirect_stdout
import errno
import hashlib
import importlib
from io import StringIO
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

REPOSITORY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPOSITORY))

from metadata import build_event_resource as builder
from metadata.tests.test_pipeline import REJECTED_SENTINEL, SourceFixture


def resource_record(kind: bytes, payload: bytes, *, language: int = 1033) -> bytes:
    """Construct independent MS RC records with intentionally inert payloads."""
    fields = kind + struct.pack("<HHIHHII", 0xFFFF, 1, 0, 0x30, language, 0, 0)
    return (struct.pack("<II", len(payload), len(fields) + 8) + fields
            + payload + b"\0" * (-len(payload) % 4))


class EventResourceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        sys.path.insert(0, str(REPOSITORY))
        try:
            cls.builder = importlib.import_module("metadata.build_event_resource")
            cls.parser = importlib.import_module("metadata.event_resource_pe")
        finally:
            sys.path.remove(str(REPOSITORY))

    def test_input_read_preserves_custody_rejection_on_parent_close_failure(self) -> None:
        """The build-input bound is primary even if releasing the directory also fails."""
        with tempfile.TemporaryDirectory() as directory:
            source: Path = Path(directory) / "input.res"
            source.write_bytes(b"AB")
            self.assertEqual(builder._read(source, 2), b"AB")
            with self.assertRaisesRegex(builder.MetadataError, "^output-file-custody$"):
                builder._read(source, 1)
            close: Callable[[int], None] = os.close
            for limit in (2, 1):
                with self.subTest(limit=limit):
                    parent: int = builder._open_directory(source.parent)
                    fault: OSError = OSError(errno.EIO, REJECTED_SENTINEL, str(source))
                    attempts: list[int] = []

                    def release(fd: int) -> None:
                        if fd == parent:
                            attempts.append(fd)
                        close(fd)
                        if fd == parent:
                            raise fault

                    try:
                        with (mock.patch.object(builder, "_open_directory", return_value=parent),
                              mock.patch.object(os, "close", release),
                              self.assertRaises((builder.MetadataError, OSError)) as caught):
                            builder._read(source, limit)
                    finally:
                        if not attempts:
                            close(parent)
                    self.assertEqual(attempts, [parent])
                    if limit == 2:
                        self.assertIs(caught.exception, fault)
                    else:
                        self.assertIsInstance(caught.exception, builder.MetadataError)
                        self.assertEqual(str(caught.exception), "output-file-custody")
                        self.assertEqual(getattr(caught.exception, "__notes__", []),
                                         ["Metadata directory close failed."])

    def test_compiler_receipt_is_bound_to_the_artifact_and_manifest(self) -> None:
        manifest = b"test-only manifest bytes"
        digest = hashlib.sha256(manifest).hexdigest()
        command = {"pid": 7, "exit_code": 0, "reaped": True, "timed_out": False,
                   "kill_attempted": False, "error": None}
        receipt = {
            "status": "compiled", "failure": None, "copied_inputs_rechecked": True,
            "scratch_cleanup": "removed",
            "input_sha256": {**self.builder.SDK_TOOLS, "service-events.man": digest},
            "commands": {
                "mc": {**command, "image": "mc.exe", "arguments": "-um service-events.man"},
                "rc": {**command, "image": "rc.exe",
                       "arguments": "/x /fo service-events.res service-events.rc"},
            },
            "artifact_count": 5,
            "artifacts": [{"name": name, "bytes": 1, "sha256": digest} for name in (
                "service-events.res", "MSG00001.bin", "service-eventsTEMP.BIN",
                "service-events.h", "service-events.rc")],
        }

        def verify(record: dict, *, selected: bytes = manifest) -> dict:
            raw = json.dumps(record).encode("utf-8")
            return self.builder._compiler_artifacts(raw, hashlib.sha256(raw).hexdigest(), selected)

        self.assertEqual(verify(receipt)["service-events.res"], (1, digest))
        with self.assertRaisesRegex(self.builder.MetadataError, "event-compiler-receipt-digest"):
            self.builder._compiler_artifacts(json.dumps(receipt).encode("utf-8"), "0" * 64, manifest)
        with self.assertRaisesRegex(self.builder.MetadataError, "event-compiler-receipt-inputs"):
            verify(receipt, selected=manifest + b" changed")
        with self.assertRaisesRegex(self.builder.MetadataError, "event-compiler-receipt-artifacts"):
            verify({**receipt, "artifacts": [*receipt["artifacts"][:-1], receipt["artifacts"][0]]})
        for changed in ({"exit_code": False}, {"timed_out": True}, {"reaped": False},
                        {"kill_attempted": True}, {"arguments": "/x /fo other.res other.rc"}):
            with self.subTest(changed=changed):
                commands = receipt["commands"]
                with self.assertRaisesRegex(self.builder.MetadataError, "event-compiler-receipt-commands"):
                    verify({**receipt, "commands": {**commands, "rc": {**commands["rc"], **changed}}})

    def test_resource_object_refuses_missing_foreign_and_trailing_records(self) -> None:
        marker = struct.pack("<IIHHHHIIII", 0, 32, 0xFFFF, 0, 0xFFFF, 0, 0, 0, 0, 0)
        message = resource_record(b"\xff\xff\x0b\0", b"MSG")
        template = resource_record("WEVT_TEMPLATE\0".encode("utf-16-le"), b"WEVT")
        valid = marker + message + template
        self.assertEqual(self.parser.read_resource_object(valid), {
            (11, 1, 1033): b"MSG", ("WEVT_TEMPLATE", 1, 1033): b"WEVT",
        })
        foreign_language = resource_record(b"\xff\xff\x0b\0", b"MSG", language=1031)
        for candidate in (marker + message, valid + message, valid + b"\0", valid[:-1],
                          marker + foreign_language + template, marker + template + message):
            with self.subTest(candidate=candidate):
                with self.assertRaises(self.builder.MetadataError):
                    self.parser.read_resource_object(candidate)

    def test_final_publication_preserves_a_late_empty_destination(self) -> None:
        with tempfile.TemporaryDirectory(prefix="nevrotick-event-publish-") as directory:
            root = Path(directory)
            staging, output = root / "staging", root / "output"
            staging.mkdir()
            (staging / "receipt.json").write_bytes(b"fixture")
            parent = self.builder._open_directory(root, private=True)
            try:
                self.builder._require_absent(parent, output.name)
                output.mkdir()
                original = output.stat()
                with self.assertRaisesRegex(self.builder.MetadataError, "event-output-already-exists"):
                    self.builder._publish_new(parent, staging.name, output.name)
                self.assertEqual(output.stat().st_ino, original.st_ino)
                self.assertEqual(list(output.iterdir()), [])
                self.assertEqual((staging / "receipt.json").read_bytes(), b"fixture")
                output.rmdir()
                self.builder._publish_new(parent, staging.name, output.name)
                self.assertFalse(staging.exists())
                self.assertEqual((output / "receipt.json").read_bytes(), b"fixture")
            finally:
                os.close(parent)


class EventProviderlessBuildTests(SourceFixture):
    def test_default_source_refuses_without_linking_or_creating_output(self) -> None:
        self.generate()
        target: Path = self.base / "resource-dll"
        command: list[str] = [
            sys.executable, "-I", "-B", str(REPOSITORY / "metadata/build_event_resource.py"),
            "--root", str(self.root), "--generation", str(self.output),
            "--resource-object", str(self.base / "unused.res"),
            "--compiler-receipt", str(self.base / "unused.json"),
            "--compiler-receipt-sha256", "0" * 64, "--output", str(target),
        ]
        result: subprocess.CompletedProcess[str] = subprocess.run(
            command, capture_output=True, text=True, check=False, timeout=15,
        )
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(result.stdout, "")
        self.assertEqual(result.stderr.strip(), "Event resource error: event-provider-unselected")
        self.assertFalse(target.exists())
        for args, expected in ((command, 1), (command[:-2], 2)):
            with self.subTest(exit=expected), open("/dev/full", "wb") as failed:
                refused: subprocess.CompletedProcess[bytes] = subprocess.run(
                    args, stdout=subprocess.PIPE, stderr=failed, check=False, timeout=15,
                )
                self.assertEqual(refused.returncode, expected)
                self.assertEqual(refused.stdout, b"")
                self.assertFalse(target.exists())


DLL: str = "nevrotick-test-events.dll"
IMAGE: bytes = b"inert linked image"
RESOURCE: bytes = (
    struct.pack("<IIHHHHIIII", 0, 32, 0xFFFF, 0, 0xFFFF, 0, 0, 0, 0, 0)
    + resource_record(b"\xff\xff\x0b\0", b"MSG")
    + resource_record("WEVT_TEMPLATE\0".encode("utf-16-le"), b"WEVT")
)


@contextmanager
def event_publication(faults: dict[str, OSError], *, actual_link: bool = False) -> Iterator[list[str]]:
    """Substitute the SDK and optionally the link, tracing publication directory releases."""
    inventory: dict[str, tuple[int, str]] = {
        name: (len(raw), hashlib.sha256(raw).hexdigest())
        for name, raw in (("service-events.res", RESOURCE), ("MSG00001.bin", b"MSG"),
                          ("service-eventsTEMP.BIN", b"WEVT"))
    }
    create: Callable[[int], tuple[str, int]] = builder._new_staging_directory
    close: Callable[[int], None] = os.close
    flush: Callable[[int], None] = os.fsync
    owned: dict[int, str] = {}
    released: list[str] = []

    def acquire(parent: int) -> tuple[str, int]:
        result: tuple[str, int] = create(parent)
        owned[parent] = "parent"
        owned[result[1]] = "staging"
        return result

    def release(fd: int) -> None:
        role: str | None = owned.get(fd)
        if role is not None:
            if role in released:
                raise AssertionError("Retried a released directory descriptor")
            released.append(role)
        close(fd)
        if role is not None and role in faults:
            raise faults[role]  # Failure after release. A retry could close a new owner.

    def sync(fd: int) -> None:
        if owned.get(fd) == "parent" and "flush" in faults:
            raise faults["flush"]
        flush(fd)

    try:
        with (mock.patch.multiple(
                builder, _new_staging_directory=acquire,
                _compiler_artifacts=mock.Mock(return_value=inventory),
                _linker=mock.Mock(return_value=(Path("unused"), "a" * 64, (), "b" * 64)),
                _link=builder._link if actual_link else mock.Mock(return_value=IMAGE),
                read_resource_dll=mock.Mock(return_value={(11, 1, 1033): b"MSG",
                                                          ("WEVT_TEMPLATE", 1, 1033): b"WEVT"}),
                verify_event_resources=mock.Mock(return_value={})),
              mock.patch.object(os, "close", release), mock.patch.object(os, "fsync", sync)):
            yield released
    finally:
        for descriptor, role in owned.items():
            if role not in released:
                close(descriptor)  # Harness cleanup must not count as a builder release.


class EventPublicationTests(SourceFixture):
    """Exercise the actual source checks, two-file publication and CLI process exit."""

    def setUp(self) -> None:
        super().setUp()
        self.replace_once("[fields]", (
            '[diagnostics.event_provider]\nname = "NevroTick-TestService"\n'
            'guid = "407b0d7f-0220-4ca1-9e6b-d0a6c0d33380"\n'
            f'package_resource_file = "{DLL}"\n\n[fields]'
        ))
        self.generate()
        self.resource: Path = self.base / "service-events.res"
        self.compiler: Path = self.base / "status.json"
        self.resource.write_bytes(RESOURCE)
        self.compiler.write_bytes(b"{}")
        self.digest: str = hashlib.sha256(self.compiler.read_bytes()).hexdigest()

    def published(self, target: Path) -> dict[str, object]:
        """Read the complete visible tree before cleanup, independent of the CLI response."""
        self.assertEqual({item.name for item in target.iterdir()}, {DLL, "receipt.json"})
        self.assertEqual((target / DLL).read_bytes(), IMAGE)
        report: dict[str, object] = json.loads((target / "receipt.json").read_bytes())
        self.assertEqual(report["status"], "linked-and-read-back")
        self.assertEqual(report["file"], DLL)
        self.assertEqual(report["sha256"], hashlib.sha256(IMAGE).hexdigest())
        return report

    def check_notes(self, error: BaseException, roles: tuple[str, ...], *, cleanup: bool = False) -> None:
        """Each failed release must identify its owner, independently of a removal failure."""
        notes: list[str] = getattr(error, "__notes__", [])
        self.assertEqual(len(notes), len(roles) + int(cleanup))
        for role in roles:
            self.assertEqual(sum(role in note and "close" in note for note in notes), 1)
        self.assertEqual(sum("cleanup" in note for note in notes), int(cleanup))
        self.assertNotIn(REJECTED_SENTINEL, str(notes))
        self.assertNotIn(str(self.base), str(notes))

    def test_link_scratch_cleanup_preserves_original_exception(self) -> None:
        """The direct caller receives the original failure and only a fixed cleanup note."""
        primary: OSError = OSError(errno.EIO, "link failed")
        cleanup: Callable[[tempfile.TemporaryDirectory[str]], None] = tempfile.TemporaryDirectory.cleanup

        def release(directory: tempfile.TemporaryDirectory[str]) -> None:
            cleanup(directory)
            raise OSError(errno.EIO, REJECTED_SENTINEL, directory.name)

        with (mock.patch.object(builder.ANALYSIS.RUNTIME, "sandbox_command", return_value=["inert-link"]),
              mock.patch.object(builder.ENV, "run", side_effect=primary),
              mock.patch.object(tempfile.TemporaryDirectory, "cleanup", release),
              self.assertRaises(OSError) as caught):
            builder._link(Path("unused"), (), RESOURCE, DLL, self.base)
        self.assertIs(caught.exception, primary)
        self.assertEqual(getattr(primary, "__notes__", []), ["event-link-scratch-cleanup-failed"])
        self.assertEqual(list(self.base.glob(".nevrotick-event-link-*")), [])

    def test_link_scratch_cleanup_controls_publication_and_diagnostics(self) -> None:
        """Exercise the real link checks and CLI with independent input and cleanup faults."""
        cleanup: Callable[[tempfile.TemporaryDirectory[str]], None] = tempfile.TemporaryDirectory.cleanup
        changed_error: str = "Event resource error: event-link-input-changed\n"
        cleanup_error: str = "Event resource error: event-link-scratch-cleanup-failed\n"
        for changed, failed, diagnostic in (
            (False, False, ""), (True, False, changed_error),
            (False, True, cleanup_error), (True, True, changed_error + cleanup_error),
        ):
            with self.subTest(changed=changed, cleanup_failed=failed):
                target: Path = self.base / f"link-{changed}-{failed}"
                linked: list[Path] = []
                cleaned: list[Path] = []

                def run(command: list[str], *, cwd: Path, **options: object) -> dict[str, object]:
                    """Stand in for the child process only. Leave the input check to the builder."""
                    self.assertEqual(command, ["inert-link"])
                    linked.append(cwd)
                    fixture: Path = cwd / "fixture"
                    resource: Path = fixture / "service-events.res"
                    self.assertEqual(resource.read_bytes(), RESOURCE)
                    (fixture / DLL).write_bytes(IMAGE)
                    if changed:
                        resource.write_bytes(RESOURCE + b"x")
                    return {"exit_code": 0, "failure": None}

                def release(directory: tempfile.TemporaryDirectory[str]) -> None:
                    """Report a late failure after actual release, where retry would be wrong."""
                    path: Path = Path(directory.name)
                    self.assertFalse(target.exists())
                    cleaned.append(path)
                    cleanup(directory)
                    if failed:
                        raise OSError(errno.EIO, REJECTED_SENTINEL, str(path))

                argv: list[str] = [
                    "build_event_resource.py", "--root", str(self.root), "--generation", str(self.output),
                    "--resource-object", str(self.resource), "--compiler-receipt", str(self.compiler),
                    "--compiler-receipt-sha256", self.digest, "--output", str(target),
                ]
                stdout: StringIO = StringIO()
                stderr: StringIO = StringIO()
                with (event_publication({}, actual_link=True),
                      mock.patch.object(builder.ANALYSIS.RUNTIME, "sandbox_command", return_value=["inert-link"]),
                      mock.patch.object(builder.ENV, "run", run),
                      mock.patch.object(tempfile.TemporaryDirectory, "cleanup", release),
                      mock.patch.object(sys, "argv", argv), redirect_stdout(stdout), redirect_stderr(stderr)):
                    status: int = builder.main()
                self.assertEqual(len(linked), 1)
                self.assertEqual(cleaned, linked)
                self.assertFalse(linked[0].exists())
                self.assertEqual(self.resource.read_bytes(), RESOURCE)
                self.assertEqual(stderr.getvalue(), diagnostic)
                if diagnostic:
                    self.assertEqual(status, 1)
                    self.assertEqual(stdout.getvalue(), "")
                    self.assertFalse(target.exists())
                    self.assertEqual(list(self.base.glob(".nevrotick-metadata-*")), [])
                else:
                    self.assertEqual(status, 0)
                    self.assertEqual(json.loads(stdout.getvalue()), self.published(target))

    def test_close_failures_preserve_publication_and_first_cause(self) -> None:
        for failed in (("staging",), ("parent",), ("staging", "parent"), ("flush", "staging", "parent")):
            with self.subTest(failed=failed):
                faults: dict[str, OSError] = {
                    role: OSError(errno.EIO, REJECTED_SENTINEL, str(self.base)) for role in failed
                }
                target: Path = self.base / "-".join(failed)
                with (event_publication(faults) as released,
                      self.assertRaises((OSError, builder.MetadataError)) as caught):
                    builder.build_event_resource(self.root, None, self.output, self.resource,
                                                 self.compiler, self.digest, target)
                self.published(target)
                self.assertCountEqual(released, ["staging", "parent"])
                self.assertIsInstance(caught.exception, builder.PublicationUncertainError)
                first: str = "flush" if "flush" in faults else next(r for r in released if r in faults)
                self.assertIs(caught.exception.__cause__, faults[first])
                self.check_notes(caught.exception, tuple(role for role in failed if role != "flush"))

    def test_precommit_failure_survives_staging_cleanup_and_both_close_faults(self) -> None:
        target: Path = self.base / "unpublished"
        primary: OSError = OSError(errno.EIO, "rename fault")
        remove: Callable[[int, str, int], None] = builder._remove_staging

        def remove_then_fail(parent: int, name: str, staging: int) -> None:
            remove(parent, name, staging)
            raise OSError(errno.EIO, REJECTED_SENTINEL, str(self.base))

        faults: dict[str, OSError] = {
            role: OSError(errno.EIO, REJECTED_SENTINEL, str(self.base)) for role in ("staging", "parent")
        }
        with (event_publication(faults) as released,
              mock.patch.object(builder, "_publish_new", side_effect=primary),
              mock.patch.object(builder, "_remove_staging", remove_then_fail),
              self.assertRaises(OSError) as caught):
            builder.build_event_resource(self.root, None, self.output, self.resource,
                                         self.compiler, self.digest, target)
        self.assertFalse(target.exists())
        self.assertEqual(list(self.base.glob(".nevrotick-metadata-*")), [])
        self.assertCountEqual(released, ["staging", "parent"])
        self.assertIs(caught.exception, primary)
        self.check_notes(primary, ("staging", "parent"), cleanup=True)

    def test_cli_status_survives_interpreter_shutdown_and_lost_stdout(self) -> None:
        driver: str = (
            "import sys\nsys.path.insert(0, sys.argv.pop(1))\n"
            "from metadata import test_event_resource_build as fixture\n"
            "faults: list[str] = sys.argv.pop(1).split()\n"
            "with fixture.event_publication({f: OSError(5, fixture.REJECTED_SENTINEL) for f in faults}):\n"
            "    raise SystemExit(fixture.builder.main())\n"
        )
        for fault, lost, status in (("", False, 0), ("staging", False, 3), ("parent", False, 3),
                                    ("flush staging parent", False, 3), ("", True, 4), ("flush", True, 3)):
            with self.subTest(fault=fault, lost=lost), open("/dev/full", "wb") as failed:
                target: Path = self.base / f"cli-{fault}-{lost}"
                result: subprocess.CompletedProcess[bytes] = subprocess.run([
                    sys.executable, "-I", "-X", "dev", "-Werror", "-B", "-c", driver,
                    str(REPOSITORY), fault, "--root", str(self.root), "--generation", str(self.output),
                    "--resource-object", str(self.resource), "--compiler-receipt", str(self.compiler),
                    "--compiler-receipt-sha256", self.digest, "--output", str(target),
                ], cwd=self.base, stdout=failed if lost else subprocess.PIPE, stderr=subprocess.PIPE,
                    timeout=10, check=False)
                report: dict[str, object] = self.published(target)
                self.assertEqual(result.returncode, status, result.stderr)
                self.assertNotIn(REJECTED_SENTINEL.encode(), result.stderr)
                self.assertNotIn(os.fsencode(self.base), result.stderr)
                self.assertNotIn(b"Traceback", result.stderr)
                if not lost:
                    self.assertEqual(result.stderr, b"")
                    self.assertEqual(json.loads(result.stdout), report if status == 0 else {
                        "schema_version": 1, "status": "publication-uncertain",
                        "durability": "unconfirmed", "action": "check-existing-output-before-retry",
                    })
