# SPDX-License-Identifier: GPL-2.0-only
"""Source-only controls for the distinct six-input watchdog EXE plan."""

from __future__ import annotations

from pathlib import Path
import shutil
import tempfile
import unittest

import prestart_watchdog_build as BUILD


SOURCE: Path = Path(__file__).parent
NAMES: tuple[str, ...] = (
    "prestart_actor_token.cs", "prestart_archive_facts.cs",
    "prestart_observer_child.cs", "prestart_scm_window.cs",
    "prestart_deployment_job.cs", "prestart_deployment_watchdog.cs",
)


class PrestartWatchdogBuildTests(unittest.TestCase):
    def test_six_inputs_and_exe_command_are_fixed(self) -> None:
        self.assertEqual(BUILD.admit_sources(SOURCE), NAMES)
        self.assertEqual(tuple(name for name, _ in BUILD.SOURCE_PINS), NAMES)
        self.assertEqual(BUILD.compiler_args(), (
            "/nologo", "/noconfig", "/target:exe", "/platform:x64",
            "/warnaserror+", "/debug-", "/nostdlib+",
            "/out:output/prestart_deployment_watchdog.exe",
            r"/reference:C:\Windows\Microsoft.NET\Framework64\v4.0.30319\mscorlib.dll",
            r"/reference:C:\Windows\Microsoft.NET\Framework64\v4.0.30319\System.dll",
            r"/reference:C:\Windows\Microsoft.NET\Framework64\v4.0.30319\System.Core.dll",
            r"/reference:C:\Windows\Microsoft.NET\Framework64\v4.0.30319\System.Security.dll",
            *("source/" + name for name in NAMES),
        ))
        BUILD.admit_command(BUILD.compiler_args())
        self.assertIn("private static int Main(string[] args)",
                      (SOURCE / NAMES[-1]).read_text(encoding="utf-8"))

    def test_source_omission_substitution_change_and_link_refuse(self) -> None:
        with self.assertRaisesRegex(BUILD.Incomplete, "source directory unavailable"):
            BUILD.admit_sources(Path("/tmp/watchdog-invalid\0path"))
        with tempfile.TemporaryDirectory() as temporary:
            root: Path = Path(temporary)
            for name in NAMES:
                shutil.copyfile(SOURCE / name, root / name)
            self.assertEqual(BUILD.admit_sources(root), NAMES)
            victim: Path = root / NAMES[-1]
            original: bytes = victim.read_bytes()
            victim.unlink()
            with self.assertRaisesRegex(BUILD.Incomplete, "source unavailable"):
                BUILD.admit_sources(root)
            victim.write_bytes((SOURCE / NAMES[0]).read_bytes())
            with self.assertRaisesRegex(BUILD.Incomplete, "source changed"):
                BUILD.admit_sources(root)
            victim.write_bytes(original + b"\n// changed\n")
            with self.assertRaisesRegex(BUILD.Incomplete, "source changed"):
                BUILD.admit_sources(root)
            victim.unlink()
            victim.symlink_to(SOURCE / NAMES[-1])
            with self.assertRaisesRegex(BUILD.Incomplete, "source type or size refused"):
                BUILD.admit_sources(root)
            victim.unlink()
            victim.write_bytes(original)
            self.assertEqual(BUILD.admit_sources(root), NAMES)

    def test_command_omissions_reordering_ambient_and_crossed_role_refuse(self) -> None:
        expected: tuple[str, ...] = BUILD.compiler_args()
        variants: tuple[object, ...] = (
            expected[:-1], expected + ("@ambient.rsp",),
            tuple(arg for arg in expected if arg != "/noconfig"),
            tuple(arg for arg in expected if arg != "/nostdlib+"),
            tuple("/target:library" if arg == "/target:exe" else arg for arg in expected),
            tuple("/platform:anycpu" if arg == "/platform:x64" else arg for arg in expected),
            tuple("/out:output/prestart_deployment_helpers.dll" if arg.startswith("/out:") else arg
                  for arg in expected),
            tuple(arg for arg in expected if not arg.endswith("\\System.Security.dll")),
            (*expected[:-2], expected[-1], expected[-2]),
            list(expected), (*expected[:-1], True),
        )
        for observed in variants:
            with self.subTest(observed=observed), self.assertRaisesRegex(
                BUILD.Incomplete, "watchdog compiler command differs"
            ):
                BUILD.admit_command(observed)  # type: ignore[arg-type]
        BUILD.admit_command(expected)


if __name__ == "__main__":
    unittest.main()
