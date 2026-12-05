# SPDX-License-Identifier: GPL-2.0-only
"""Focused source/tool/command refusals for the WSL-only Inert image recipe."""
from __future__ import annotations

import importlib.util
import errno
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


RECIPE = Path(__file__).with_name("build_inert.py")
SPEC = importlib.util.spec_from_file_location("build_inert", RECIPE)
assert SPEC is not None and SPEC.loader is not None
build_inert = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(build_inert)


class BuildInertControls(unittest.TestCase):
    def test_unisolated_or_bytecode_enabled_interpreter_refuses_before_output(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "candidate"
            for flags in (("-B",), ("-I",)):
                with self.subTest(flags=flags):
                    result = subprocess.run(
                        [sys.executable, *flags, str(RECIPE), "--output", str(output)],
                        capture_output=True, text=True, timeout=5, check=False,
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("requires Python -I -B", result.stderr)
                    self.assertEqual(list(Path(directory).iterdir()), [])

    def test_exact_source_and_tool_bytes_refuse_same_size_substitution(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "inert.c"
            tool = Path(directory) / "clang"
            source.write_bytes(b"current source")
            tool.write_bytes(b"current tool")
            source_pin = build_inert.hashlib.sha256(source.read_bytes()).hexdigest()
            tool_pin = build_inert.hashlib.sha256(tool.read_bytes()).hexdigest()
            build_inert.admit_pins({source: source_pin}, maximum=64, subject="Inert source")
            build_inert.admit_pins({tool: tool_pin}, maximum=64, subject="Inert tool")
            source.write_bytes(b"foreign source")
            with self.assertRaisesRegex(build_inert.Incomplete, "Inert source changed: inert.c"):
                build_inert.admit_pins({source: source_pin}, maximum=64, subject="Inert source")
            tool.write_bytes(b"foreign tool")
            with self.assertRaisesRegex(build_inert.Incomplete, "Inert tool changed: clang"):
                build_inert.admit_pins({tool: tool_pin}, maximum=64, subject="Inert tool")

    def test_symlink_and_oversized_input_refuse_before_build(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            regular = root / "real"
            alias = root / "alias"
            regular.write_bytes(b"A" * 65)
            alias.symlink_to(regular)
            pin = build_inert.hashlib.sha256(regular.read_bytes()).hexdigest()
            for path in (regular, alias):
                with self.subTest(path=path.name), self.assertRaisesRegex(
                    build_inert.Incomplete, "Invalid file type or size"
                ):
                    build_inert.admit_pins({path: pin}, maximum=64, subject="Inert source")

    def test_literal_compiler_and_linker_vectors_refuse_mutation_before_effect(self) -> None:
        sdk = Path("/fixed/splat")
        plan = dict(build_inert.command_plan(sdk))
        self.assertEqual(set(plan), {"baseline", "v3", "link", "pe-inspect", "baseline-isa", "v3-isa",
                                      "image-isa"})
        for stage, argv in plan.items():
            build_inert.require_exact_command(sdk, stage, argv)
        self.assertIn("-march=x86-64", plan["baseline"])
        self.assertNotIn("-march=x86-64-v3", plan["baseline"])
        self.assertIn("-march=x86-64-v3", plan["v3"])
        self.assertIn("-fno-lto", plan["baseline"])
        self.assertIn("-fno-lto", plan["v3"])
        self.assertIn("-gcodeview", plan["baseline"])
        self.assertIn("/guard:cf", plan["link"])
        self.assertIn("/cetcompatstrict", plan["link"])
        self.assertIn("/nodefaultlib", plan["link"])
        self.assertIn("/pdbaltpath:Inert.pdb", plan["link"])
        self.assertIn("/fixed:no", plan["link"])
        self.assertIn("/largeaddressaware", plan["link"])
        cases = (
            ("baseline", tuple("-march=x86-64-v3" if arg == "-march=x86-64" else arg
                               for arg in plan["baseline"])),
            ("v3", tuple(arg for arg in plan["v3"] if arg != "-fno-lto")),
            ("link", tuple(arg for arg in plan["link"] if arg != "/guard:cf")),
            ("link", (*plan["link"], "@foreign.rsp")),
            ("link", tuple("/entry:foreign" if arg == "/entry:inert_entry" else arg
                            for arg in plan["link"])),
        )
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            for stage, altered in cases:
                with self.subTest(stage=stage, altered=altered), self.assertRaisesRegex(
                    build_inert.Incomplete, "command differs from the fixed recipe"
                ):
                    build_inert.execute(sdk, stage, altered, work)
                self.assertEqual(list(work.iterdir()), [], "Rejected command must create no log or child output")

    def test_actual_current_source_and_recipe_pins(self) -> None:
        source = {build_inert.SOURCE_DIR / name: value for name, value in build_inert.SOURCE_PINS.items()}
        build_inert.admit_pins(source, maximum=64 * 1024, subject="Inert source")
        self.assertEqual(set(build_inert.SOURCE_PINS), {
            "inert.c", "inert_v3.c", "inert_admission.h", "baseline_native_cpuid.h"
        })
        self.assertEqual(build_inert.SELF, RECIPE)

    def test_actual_build_admission_refuses_source_or_tool_drift_before_output(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "candidate"
            with patch.dict(build_inert.SOURCE_PINS, {"inert.c": "0" * 64}):
                with self.assertRaisesRegex(build_inert.Incomplete, "Inert source changed: inert.c"):
                    build_inert.build(output)
            self.assertFalse(output.exists())
            with patch.dict(build_inert.TOOL_PINS, {build_inert.CLANG: "0" * 64}):
                with self.assertRaisesRegex(build_inert.Incomplete, "Inert tool changed: clang"):
                    build_inert.build(output)
            self.assertFalse(output.exists())

    def test_private_pe_reader_survives_live_substitution_and_detects_drift(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            live = root / "scripts/windows_pe.py"
            copied = root / "work/reader/windows_pe.py"
            live.parent.mkdir()
            copied.parent.mkdir(parents=True)
            live.write_text("ORIGIN = 'private'\n")
            expected = build_inert.hashlib.sha256(live.read_bytes()).hexdigest()
            shutil.copyfile(live, copied)
            build_inert.admit_pins({live: expected, copied: expected}, maximum=64,
                                   subject="Inert PE reader")
            live.write_text("ORIGIN = 'substituted'\n")
            with patch.object(build_inert, "ROOT", root), patch.object(build_inert, "PE_READER", live), \
                    patch.object(build_inert, "PE_READER_PIN", expected):
                self.assertEqual(build_inert.load_reader(root / "work").ORIGIN, "private")
                with self.assertRaisesRegex(build_inert.Incomplete, "Inert PE reader changed"):
                    build_inert.admit_pins({live: expected}, maximum=64, subject="Inert PE reader")

    def test_pdb_path_and_final_pair_must_match_observed_bytes(self) -> None:
        build_inert.require_pdb_path({"codeview_path": "Inert.pdb"})
        for wrong in ("/deleted/build/Inert.pdb", "Other.pdb", ""):
            with self.subTest(path=wrong), self.assertRaisesRegex(
                build_inert.Incomplete, "transient or foreign PDB path"
            ):
                build_inert.require_pdb_path({"codeview_path": wrong})
        artifacts = {"Inert.exe": {"sha256": "a" * 64, "bytes": 4096},
                     "Inert.pdb": {"sha256": "b" * 64, "bytes": 90112}}
        observations = {"pair_sha256": {"image": "a" * 64, "pdb": "b" * 64}}
        build_inert.require_observed_pair(artifacts, observations)
        artifacts["Inert.pdb"]["sha256"] = "c" * 64
        with self.assertRaisesRegex(build_inert.Incomplete, "differ from static readback"):
            build_inert.require_observed_pair(artifacts, observations)

    def test_atomic_publication_never_replaces_late_occupied_slot(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            parent = Path(directory)
            temporary = parent / "pending"
            final = parent / "candidate"
            temporary.mkdir()
            (temporary / "image").write_bytes(b"new")
            final.mkdir()
            (final / "owner").write_bytes(b"existing")
            fd = os.open(parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
            try:
                with self.assertRaises(OSError) as caught:
                    build_inert.publish_new(fd, temporary.name, final.name)
                self.assertEqual(caught.exception.errno, errno.EEXIST)
                self.assertEqual((final / "owner").read_bytes(), b"existing")
                self.assertEqual((temporary / "image").read_bytes(), b"new")
                (final / "owner").unlink()
                final.rmdir()
                build_inert.publish_new(fd, temporary.name, final.name)
                self.assertFalse(temporary.exists())
                self.assertEqual((final / "image").read_bytes(), b"new")
            finally:
                os.close(fd)

    def test_completed_direct_child_cannot_leave_a_live_group(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            script = "import os,time; child=os.fork(); time.sleep(10) if child == 0 else None; os._exit(0)"
            command = (sys.executable, "-c", script)
            with patch.object(build_inert, "require_exact_command"), patch.object(build_inert, "headroom"):
                with self.assertRaisesRegex(build_inert.Incomplete, "with descendants"):
                    build_inert.execute(Path("/unused"), "baseline", command, work)


if __name__ == "__main__":
    unittest.main()
