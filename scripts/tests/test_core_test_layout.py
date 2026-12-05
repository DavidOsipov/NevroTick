"""Independent closed-layout controls; no Rust or test process is dispatched."""
from __future__ import annotations

import errno
import hashlib
import importlib.util
import os
from pathlib import Path
import tempfile
import unittest

ROOT: Path = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("tested_core_layout", ROOT / "scripts/core-test-layout.py")
assert SPEC is not None and SPEC.loader is not None
LAYOUT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(LAYOUT)
EXPECTED_MODULES: tuple[str, ...] = (
    "adaptive_history", "automatic_correction", "chart", "chart_combination_edges",
    "chart_combination_lifecycle", "combination_lifecycle", "conditioned_fit",
    "conditioned_window", "frequency_prior", "history", "normalization", "phase_plan",
    "principal", "projected_batch", "projection", "projection_enclosure", "rate_delivery",
    "regression", "residuals", "retained_runs", "runs", "selection", "window_variance",
)
MANIFEST: str = ('[package]\nname = "time-core"\nautotests = false\n'
                 '[[test]]\nname = "integration"\npath = "tests/integration.rs"\n')


class CoreTestLayoutControls(unittest.TestCase):
    def fixture(self, directory: str) -> Path:
        root: Path = Path(directory)
        tests: Path = root / "crates/time-core/tests"
        tests.mkdir(parents=True)
        (tests.parent / "Cargo.toml").write_text(MANIFEST)
        (tests / "integration.rs").write_bytes((ROOT / "crates/time-core/tests/integration.rs").read_bytes())
        name: str
        for name in EXPECTED_MODULES:
            (tests / (name + ".rs")).write_text("#[test]\nfn independent_fixture_case() {}\n")
        return root

    def captured(self, root: Path) -> dict[str, str]:
        path: Path
        return {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest()
                for path in (root / "crates/time-core").rglob("*") if path.is_file()}

    def test_exact_layout_and_source_roles_have_healthy_neighbors(self) -> None:
        directory: str
        with tempfile.TemporaryDirectory() as directory:
            root: Path = self.fixture(directory)
            LAYOUT.require_grouped_layout(root, identity=self.captured(root))
            self.assertEqual(LAYOUT.MODULE_NAMES, EXPECTED_MODULES)
            self.assertEqual(LAYOUT.module_for_source("crates/time-core/tests/phase_plan.rs"), "phase_plan")
            self.assertIsNone(LAYOUT.module_for_source("crates/time-core/tests/private/phase_plan.rs"))
            self.assertIsNone(LAYOUT.module_for_source("crates/time-core/tests/../tests/phase_plan.rs"))

    def test_autotests_requires_exact_false_not_numeric_or_string_aliases(self) -> None:
        replacement: str
        directory: str
        for replacement in ("true", "0", "0.0", '"false"'):
            with self.subTest(replacement=replacement), tempfile.TemporaryDirectory() as directory:
                root: Path = self.fixture(directory)
                (root / "crates/time-core/Cargo.toml").write_text(
                    MANIFEST.replace("autotests = false", "autotests = " + replacement))
                with self.assertRaisesRegex(LAYOUT.CoreTestLayoutError, "unsupported target declaration"):
                    LAYOUT.require_grouped_layout(root, identity=self.captured(root))

    def test_missing_extra_or_retargeted_manifest_declarations_refuse_after_rebinding(self) -> None:
        altered: str
        directory: str
        for altered in (MANIFEST.replace("autotests = false\n", ""),
                        MANIFEST.replace('name = "integration"', 'name = "phase_plan"'),
                        MANIFEST.replace('path = "tests/integration.rs"', 'path = "tests/phase_plan.rs"'),
                        MANIFEST + "harness = false\n",
                        MANIFEST + '[[test]]\nname = "extra"\npath = "tests/phase_plan.rs"\n',
                        MANIFEST + '[lib]\npath = "tests/phase_plan.rs"\n',
                        MANIFEST + '[[bin]]\nname = "foreign"\npath = "tests/phase_plan.rs"\n',
                        MANIFEST + '[[bench]]\nname = "foreign"\npath = "tests/phase_plan.rs"\n',
                        MANIFEST + '[[example]]\nname = "foreign"\npath = "tests/phase_plan.rs"\n'):
            with self.subTest(manifest=altered), tempfile.TemporaryDirectory() as directory:
                root: Path = self.fixture(directory)
                (root / "crates/time-core/Cargo.toml").write_text(altered)
                with self.assertRaisesRegex(LAYOUT.CoreTestLayoutError, "unsupported target declaration"):
                    LAYOUT.require_grouped_layout(root, identity=self.captured(root))

    def test_same_count_wrong_ancestry_and_inactive_or_duplicate_modules_refuse(self) -> None:
        directory: str
        variant: str
        for variant in ("swap", "commented", "missing", "duplicate"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root: Path = self.fixture(directory)
                target: Path = root / "crates/time-core/tests/integration.rs"
                text: str = target.read_text()
                if variant == "swap":
                    text = text.replace('path = "phase_plan.rs"', 'path = "regression.rs"')
                elif variant == "commented":
                    text = "/*\n" + text + "*/\n"
                elif variant == "missing":
                    text = text.replace('mod phase_plan;', '')
                else:
                    text += '#[path = "phase_plan.rs"]\nmod extra;\n'
                target.write_text(text)
                with self.assertRaisesRegex(LAYOUT.CoreTestLayoutError, "closed literal module roster"):
                    LAYOUT.require_grouped_layout(root, identity=self.captured(root))

    def test_root_roster_and_captured_bindings_are_both_required(self) -> None:
        directory: str
        variant: str
        for variant in ("missing", "extra", "stale", "missing_binding"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root: Path = self.fixture(directory)
                identity: dict[str, str] = self.captured(root)
                if variant == "missing":
                    (root / "crates/time-core/tests/regression.rs").unlink()
                elif variant == "extra":
                    (root / "crates/time-core/tests/unlisted.rs").write_text("// foreign root\n")
                elif variant == "stale":
                    identity["crates/time-core/tests/integration.rs"] = "0" * 64
                else:
                    del identity["crates/time-core/tests/phase_plan.rs"]
                expected: str = ("captured binding" if variant == "stale" else
                                 "captured source bindings" if variant == "missing_binding" else "root source roster")
                with self.assertRaisesRegex(LAYOUT.CoreTestLayoutError, expected):
                    LAYOUT.require_grouped_layout(root, identity=identity)

    def test_nonregular_or_oversized_inputs_refuse_without_following_them(self) -> None:
        directory: str
        variant: str
        for variant in ("symlink", "fifo", "oversized"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root: Path = self.fixture(directory)
                manifest: Path = root / "crates/time-core/Cargo.toml"
                manifest.unlink()
                if variant == "symlink":
                    sibling: Path = root / "sibling.toml"
                    sibling.write_text(MANIFEST)
                    manifest.symlink_to(sibling)
                elif variant == "fifo":
                    os.mkfifo(manifest)
                else:
                    manifest.write_bytes(b"x" * (64 * 1024 + 1))
                expected: str = ("source could not be admitted" if variant == "symlink"
                                 else "not a bounded regular file")
                try:
                    LAYOUT.require_grouped_layout(root)
                except LAYOUT.CoreTestLayoutError as error:
                    self.assertRegex(str(error), expected)
                    if variant == "symlink":
                        cause: BaseException | None = error.__cause__
                        if not isinstance(cause, OSError):
                            self.fail("symlink refusal lost its original native open cause")
                        self.assertEqual(cause.errno, errno.ELOOP)
                else:
                    self.fail("nonregular/oversized source was admitted")


if __name__ == "__main__":
    unittest.main()
