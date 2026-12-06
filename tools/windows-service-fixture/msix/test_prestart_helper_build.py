# SPDX-License-Identifier: GPL-2.0-only
"""Identity-only controls for the unexecuted pre-start helper build contract."""

from __future__ import annotations

from collections.abc import Iterator
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import tempfile
from typing import ContextManager
import unittest
from unittest.mock import patch

import prestart_helper_build as BUILD


SOURCE = Path(__file__).parent
NAMES = (
    "prestart_actor_token.cs", "prestart_observer_child.cs",
    "prestart_archive_facts.cs", "prestart_scm_window.cs",
)


class PrestartHelperBuildTests(unittest.TestCase):
    def test_native_owner_literals_match_independent_helper_contract(self) -> None:
        source = (SOURCE.parent / "src/bin/prestart_compiler_owner.rs").read_text(encoding="utf-8")
        command = re.search(r"const ARGS: \[&str; 16\] = \[(.*?)\n    \];", source, re.S)
        self.assertIsNotNone(command)
        assert command is not None
        literals = re.findall(r'"(?:\\.|[^"\\])*"', command.group(1))
        self.assertEqual(tuple(json.loads(item) for item in literals), BUILD.compiler_args())
        pins = re.search(r"const SOURCES: \[\(&str, &str\); 4\] = \[(.*?)\n    \];", source, re.S)
        self.assertIsNotNone(pins)
        assert pins is not None
        pairs = re.findall(r'\(\s*"([^"\\]+)",\s*"([0-9a-f]{64})",?\s*\)', pins.group(1))
        self.assertEqual(tuple(pairs), BUILD.SOURCE_PINS)

    def test_current_four_sources_and_closed_compiler_command(self) -> None:
        pins = BUILD.admit_sources(SOURCE)
        self.assertEqual(len(pins), 4)
        self.assertEqual(tuple(name for name, _ in BUILD.SOURCE_PINS), NAMES)
        self.assertEqual(BUILD.compiler_args(), (
            "/nologo", "/noconfig", "/target:library", "/platform:x64",
            "/warnaserror+", "/debug-", "/nostdlib+",
            "/out:output/prestart_deployment_helpers.dll",
            r"/reference:C:\Windows\Microsoft.NET\Framework64\v4.0.30319\mscorlib.dll",
            r"/reference:C:\Windows\Microsoft.NET\Framework64\v4.0.30319\System.dll",
            r"/reference:C:\Windows\Microsoft.NET\Framework64\v4.0.30319\System.Core.dll",
            r"/reference:C:\Windows\Microsoft.NET\Framework64\v4.0.30319\System.Security.dll",
            *("source/" + name for name in NAMES),
        ))
        BUILD.admit_command(BUILD.compiler_args())
        child = (SOURCE / "prestart_child.psm1").read_text(encoding="utf-8")
        for label in ("PrestartObserverChild", "PrestartActor", "PrestartArchiveFacts",
                      "PrestartScmWindow"):
            self.assertIn("'NevroTick." + label + "'", child)

    def test_omitted_crossed_and_changed_source_refuse(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in NAMES:
                shutil.copyfile(SOURCE / name, root / name)
            self.assertEqual(BUILD.admit_sources(root), BUILD.admit_sources(SOURCE))
            victim = root / NAMES[2]
            original = victim.read_bytes()
            victim.unlink()
            with self.assertRaisesRegex(BUILD.Incomplete, "helper file unavailable"):
                BUILD.admit_sources(root)
            victim.write_bytes(original)
            first, second = root / NAMES[0], root / NAMES[1]
            first_bytes, second_bytes = first.read_bytes(), second.read_bytes()
            first.write_bytes(second_bytes)
            second.write_bytes(first_bytes)
            with self.assertRaisesRegex(BUILD.Incomplete, "helper source changed"):
                BUILD.admit_sources(root)
            first.write_bytes(first_bytes)
            second.write_bytes(second_bytes)
            victim.write_bytes(original + b"\n// changed\n")
            with self.assertRaisesRegex(BUILD.Incomplete, "helper source changed"):
                BUILD.admit_sources(root)

    def test_command_mutations_refuse_before_any_compiler_effect(self) -> None:
        expected = BUILD.compiler_args()
        for observed in (
            expected[:-1], expected + ("@foreign.rsp",),
            tuple("/target:exe" if arg == "/target:library" else arg for arg in expected),
            tuple(arg for arg in expected if arg != "/nostdlib+"),
            tuple("/reference:System.dll" if arg.endswith("\\System.dll") else arg for arg in expected),
            (*expected[:-2], expected[-1], expected[-2]),
            list(expected), (*expected[:-1], True),
        ):
            with self.subTest(observed=observed), self.assertRaisesRegex(
                BUILD.Incomplete, "helper compiler command differs"
            ):
                BUILD.admit_command(observed)  # type: ignore[arg-type]

    def test_output_requires_independent_pin_and_only_fixed_regular_leaf(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "output"
            output.mkdir()
            body = b"synthetic identity witness, not a CLR assembly"
            leaf = output / BUILD.OUTPUT_NAME
            leaf.write_bytes(body)
            pin = BUILD.FilePin(len(body), sha256(body).hexdigest())
            self.assertEqual(BUILD.admit_output(output, pin), body)
            leaf.write_bytes(b"x" + body[1:])
            with self.assertRaisesRegex(BUILD.Incomplete, "helper output differs"):
                BUILD.admit_output(output, pin)
            leaf.write_bytes(body)
            (output / "foreign.dll").write_bytes(b"foreign")
            (output / "extra.dll").write_bytes(b"extra")
            with self.assertRaisesRegex(BUILD.Incomplete, "helper output inventory differs"):
                BUILD.admit_output(output, pin)
            (output / "foreign.dll").unlink()
            (output / "extra.dll").unlink()
            leaf.unlink()
            leaf.symlink_to(SOURCE / NAMES[0])
            with self.assertRaisesRegex(BUILD.Incomplete, "helper file type or size refused"):
                BUILD.admit_output(output, pin)

    def test_invalid_output_pin_refuses_before_read(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            for pin in (BUILD.FilePin(True, "0" * 64), BUILD.FilePin(1.0, "0" * 64),
                        BUILD.FilePin(1, "A" * 64), BUILD.FilePin(2 * 1024 * 1024 + 1, "0" * 64)):
                with self.subTest(pin=pin), self.assertRaisesRegex(BUILD.Incomplete,
                                                                    "helper output pin invalid"):
                    BUILD.admit_output(output, pin)

    def test_single_output_closes_leaf_if_fdopen_fails(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            body = b"synthetic single DLL"
            (output / BUILD.OUTPUT_NAME).write_bytes(body)
            pin = BUILD.FilePin(len(body), sha256(body).hexdigest())
            real_open = os.open
            opened: list[int] = []

            def track_open(path: object, flags: int, **options: object) -> int:
                descriptor = real_open(path, flags, **options)  # type: ignore[arg-type]
                opened.append(descriptor)
                return descriptor

            with patch.object(BUILD.os, "open", side_effect=track_open), \
                 patch.object(BUILD.os, "fdopen", side_effect=OSError("synthetic fdopen failure")):
                with self.assertRaisesRegex(BUILD.Incomplete, "helper file unavailable"):
                    BUILD.admit_output(output, pin)
            self.assertEqual(len(opened), 1)
            with self.assertRaises(OSError):
                os.fstat(opened[0])
            self.assertEqual(BUILD.admit_output(output, pin), body)

    def test_owner_output_requires_exact_receipt_and_independent_pins(self) -> None:
        """A synthetic receipt cannot select its expected input or output identities."""
        run = "a29f7769-2a4c-40cd-9ee9-6679d47b85da"
        body = b"synthetic DLL witness, not a CLR assembly"
        pin = BUILD.FilePin(len(body), sha256(body).hexdigest())
        compiler = "0" * 64
        references = ("1" * 64, "2" * 64, "3" * 64, "4" * 64)
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            (output / BUILD.OUTPUT_NAME).write_bytes(body)
            receipt_path = output / "receipt.json"
            receipt = {
                "schema": 1, "status": "OutputObservedOnly", "run": run,
                "compiler_sha256": compiler,
                "reference_sha256": list(references),
                "source_sha256": [sha256((SOURCE / name).read_bytes()).hexdigest()
                                  for name in NAMES],
                "command": "fixed-prestart-helper-v1", "original_pid": 123,
                "total_processes": 1, "job_active_processes": 0,
                "job_limit_terminations": 0, "exit_code": 0,
                "stdout_bytes": 0, "stdout_sha256": sha256(b"").hexdigest(),
                "stderr_bytes": 0, "stderr_sha256": sha256(b"").hexdigest(),
                "dll_bytes": len(body), "dll_sha256": sha256(body).hexdigest(),
                "native_execution": True, "independent_output_pin": False,
                "terminal_handles_closed": True,
            }

            def write_receipt() -> None:
                receipt_path.write_text(json.dumps(receipt, separators=(",", ":")))

            def read_output(expected: BUILD.FilePin = pin) -> bytes:
                return BUILD.admit_owner_output(
                    output, expected, run, expected_compiler_sha256=compiler,
                    expected_reference_sha256=references,
                )

            write_receipt()
            self.assertEqual(read_output(), body)
            with self.assertRaisesRegex(BUILD.Incomplete, "independent pin"):
                read_output(BUILD.FilePin(len(body), "f" * 64))
            for field, changed, reason in (
                ("status", "Complete", "meaning differs"),
                ("run", "b29f7769-2a4c-40cd-9ee9-6679d47b85da", "meaning differs"),
                ("schema", True, "meaning differs"),
                ("native_execution", 1, "meaning differs"),
                ("independent_output_pin", True, "meaning differs"),
                ("terminal_handles_closed", False, "meaning differs"),
                ("source_sha256", ["f" * 64] * 4, "source digests differ"),
                ("compiler_sha256", "f" * 64, "helper owner compiler digest differs"),
                ("reference_sha256", list(reversed(references)), "helper owner reference digests differ"),
                ("reference_sha256", [*references[:-1], "f" * 64], "helper owner reference digests differ"),
                ("job_active_processes", 1, "count invalid"),
                ("dll_bytes", len(body) + 1, "observed DLL differs"),
                ("dll_sha256", "f" * 64, "observed DLL differs"),
            ):
                with self.subTest(field=field):
                    original = receipt[field]
                    receipt[field] = changed
                    write_receipt()
                    with self.assertRaisesRegex(BUILD.Incomplete, reason):
                        read_output()
                    receipt[field] = original
            write_receipt()
            receipt_path.write_text(receipt_path.read_text().replace('"schema":1,',
                                                                    '"schema":1,"schema":1,'))
            with self.assertRaisesRegex(BUILD.Incomplete, "receipt invalid"):
                read_output()
            write_receipt()
            (output / "extra.dll").write_bytes(b"foreign")
            with self.assertRaisesRegex(BUILD.Incomplete, "inventory differs"):
                read_output()
            (output / "extra.dll").unlink()
            self.assertEqual(read_output(), body)
            receipt_path.unlink()
            receipt_path.symlink_to(SOURCE / NAMES[0])
            with self.assertRaisesRegex(BUILD.Incomplete, "file type or size refused: receipt.json"):
                read_output()
            receipt_path.unlink()
            write_receipt()
            dll_path = output / BUILD.OUTPUT_NAME
            dll_path.unlink()
            dll_path.symlink_to(SOURCE / NAMES[0])
            with self.assertRaisesRegex(BUILD.Incomplete, "file type or size refused: prestart"):
                read_output()
            dll_path.unlink()
            dll_path.write_bytes(body)
            receipt_path.write_bytes(b"x" * (BUILD.MAX_RECEIPT_BYTES + 1))
            with self.assertRaisesRegex(BUILD.Incomplete, "file type or size refused: receipt.json"):
                read_output()
            write_receipt()
            dll_path.write_bytes(body[:-1])
            with self.assertRaisesRegex(BUILD.Incomplete, "helper output differs from independent pin"):
                read_output()
            dll_path.write_bytes(body)
            self.assertEqual(read_output(), body)
            with self.assertRaisesRegex(BUILD.Incomplete, "directory unavailable"):
                BUILD._directory_bookend(output / "withdrawn-share")

    def test_invalid_owner_input_pins_refuse_before_reading_output(self) -> None:
        run = "a29f7769-2a4c-40cd-9ee9-6679d47b85da"
        pin = BUILD.FilePin(1, sha256(b"x").hexdigest())
        compiler = "0" * 64
        references = ("1" * 64, "2" * 64, "3" * 64, "4" * 64)
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)  # No receipt or DLL is present to read.
            for changed_compiler in ("", "A" * 64, True):
                with self.subTest(compiler=changed_compiler), self.assertRaisesRegex(
                    BUILD.Incomplete, "helper expected compiler digest invalid"
                ):
                    BUILD.admit_owner_output(output, pin, run,
                                             expected_compiler_sha256=changed_compiler,  # type: ignore[arg-type]
                                             expected_reference_sha256=references)
            for changed_references in (references[:-1], list(references), (*references[:-1], "A" * 64)):
                with self.subTest(references=changed_references), self.assertRaisesRegex(
                    BUILD.Incomplete, "helper expected reference digests invalid"
                ):
                    BUILD.admit_owner_output(output, pin, run, expected_compiler_sha256=compiler,
                                             expected_reference_sha256=changed_references)  # type: ignore[arg-type]

    def test_owner_output_reads_both_leaves_from_one_held_directory(self) -> None:
        """A path swap between inventory and reads cannot substitute the DLL."""
        run = "a29f7769-2a4c-40cd-9ee9-6679d47b85da"
        original_body = b"original synthetic DLL"
        replacement_body = b"crossed synthetic DLL"
        expected = BUILD.FilePin(len(replacement_body), sha256(replacement_body).hexdigest())
        compiler = "0" * 64
        references = ("1" * 64, "2" * 64, "3" * 64, "4" * 64)
        receipt = {
            "schema": 1, "status": "OutputObservedOnly", "run": run,
            "compiler_sha256": compiler, "reference_sha256": list(references),
            "source_sha256": [pin for _, pin in BUILD.SOURCE_PINS],
            "command": "fixed-prestart-helper-v1", "original_pid": 123,
            "total_processes": 1, "job_active_processes": 0,
            "job_limit_terminations": 0, "exit_code": 0,
            "stdout_bytes": 0, "stdout_sha256": sha256(b"").hexdigest(),
            "stderr_bytes": 0, "stderr_sha256": sha256(b"").hexdigest(),
            "dll_bytes": len(replacement_body),
            "dll_sha256": sha256(replacement_body).hexdigest(),
            "native_execution": True, "independent_output_pin": False,
            "terminal_handles_closed": True,
        }
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            parent, replacement_parent, parked_parent = (
                root / name for name in ("parent", "replacement_parent", "parked_parent")
            )
            parent.mkdir()
            replacement_parent.mkdir()
            output = parent / "output"
            replacement = replacement_parent / "output"
            output.mkdir()
            replacement.mkdir()
            (output / BUILD.OUTPUT_NAME).write_bytes(original_body)
            (replacement / BUILD.OUTPUT_NAME).write_bytes(replacement_body)
            for destination in (output, replacement):
                (destination / "receipt.json").write_text(json.dumps(receipt))
            real_scandir = os.scandir
            real_loads = json.loads
            state = {"swapped": False, "restored": False}

            class SwappingInventory:
                def __init__(self, iterator: ContextManager[Iterator[os.DirEntry[str]]]) -> None:
                    self.iterator = iterator

                def __enter__(self) -> Iterator[os.DirEntry[str]]:
                    return self.iterator.__enter__()

                def __exit__(self, *error: object) -> object:
                    result = self.iterator.__exit__(*error)
                    if not state["swapped"]:
                        parent.rename(parked_parent)
                        replacement_parent.rename(parent)
                        state["swapped"] = True
                    return result

            def swap_after_inventory(path: object) -> SwappingInventory:
                return SwappingInventory(real_scandir(path))  # type: ignore[arg-type]

            def restore_before_parse(document: object, **options: object) -> object:
                if state["swapped"] and not state["restored"]:
                    parent.rename(replacement_parent)
                    parked_parent.rename(parent)
                    state["restored"] = True
                return real_loads(document, **options)  # type: ignore[arg-type]

            try:
                with patch.object(BUILD.os, "scandir", side_effect=swap_after_inventory), \
                     patch.object(BUILD.json, "loads", side_effect=restore_before_parse):
                    with self.assertRaisesRegex(BUILD.Incomplete, "helper output differs from independent pin"):
                        BUILD.admit_owner_output(
                            output, expected, run, expected_compiler_sha256=compiler,
                            expected_reference_sha256=references,
                        )
                self.assertEqual(state, {"swapped": True, "restored": True})
            finally:
                if state["swapped"] and not state["restored"]:
                    parent.rename(replacement_parent)
                    parked_parent.rename(parent)
            (output / BUILD.OUTPUT_NAME).write_bytes(replacement_body)
            self.assertEqual(BUILD.admit_owner_output(
                output, expected, run, expected_compiler_sha256=compiler,
                expected_reference_sha256=references,
            ), replacement_body)

    def test_owner_output_closes_leaf_and_directory_if_fdopen_fails(self) -> None:
        run = "a29f7769-2a4c-40cd-9ee9-6679d47b85da"
        compiler = "0" * 64
        references = ("1" * 64, "2" * 64, "3" * 64, "4" * 64)
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            (output / "receipt.json").write_bytes(b"{}")
            (output / BUILD.OUTPUT_NAME).write_bytes(b"x")
            real_open = os.open
            opened: list[int] = []

            def track_open(path: object, flags: int, **options: object) -> int:
                descriptor = real_open(path, flags, **options)  # type: ignore[arg-type]
                opened.append(descriptor)
                return descriptor

            with patch.object(BUILD.os, "open", side_effect=track_open), \
                 patch.object(BUILD.os, "fdopen", side_effect=OSError("synthetic fdopen failure")):
                with self.assertRaisesRegex(BUILD.Incomplete, "helper file unavailable: receipt.json"):
                    BUILD.admit_owner_output(
                        output, BUILD.FilePin(1, sha256(b"x").hexdigest()), run,
                        expected_compiler_sha256=compiler,
                        expected_reference_sha256=references,
                    )
            self.assertEqual(len(opened), 2)
            for descriptor in opened:
                with self.subTest(descriptor=descriptor), self.assertRaises(OSError):
                    os.fstat(descriptor)


if __name__ == "__main__":
    unittest.main()
