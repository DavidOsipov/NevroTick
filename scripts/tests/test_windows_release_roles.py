"""Independent source-only controls for fixed Windows release and diagnostic roles."""
from __future__ import annotations

from collections.abc import Callable
from contextlib import redirect_stderr, redirect_stdout
import copy
import hashlib
import io
import json
import importlib.util
from pathlib import Path
import shutil
import tempfile
import tomllib
import unittest
from unittest.mock import patch


ROOT: Path = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("windows_release_strict", ROOT / "scripts/check-strict.py")
STRICT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(STRICT)
SOURCE_FILES: tuple[str, ...] = (
    "policy/verification-manifest.toml",
    "crates/nevrotick-ui/Cargo.toml", "crates/nevrotick-ui/src/main.rs",
    "crates/nevrotick-engine/Cargo.toml", "crates/nevrotick-engine/src/bin/nevrotick-observe.rs",
)
CNG_SOURCE_FILES: tuple[str, ...] = (
    "tools/crypto-cng-lifecycle/Cargo.toml",
    "tools/crypto-cng-lifecycle/src/main.rs",
    "tools/crypto-cng-lifecycle/src/bin/init-probe.rs",
    "tools/crypto-cng-lifecycle/src/bin/nts-ke-probe.rs",
    "tools/crypto-cng-lifecycle/src/bin/nts-ke-peer.rs",
    "tools/windows-sandbox/cng-lab-launch.ps1",
)
ALLOCATION_SOURCE_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_ALLOCATION_ROLE_SOURCES)
EVENT_RESOURCE_FILES: tuple[str, ...] = (
    "metadata/build_event_resource.py", "metadata/event_resource_pe.py", "metadata/product.toml",
    "tools/windows-service-fixture/msix/prepare_payload.py",
    "tools/windows-service-fixture/msix/check_package.py",
)
ENGINE_HELPER_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_ENGINE_HELPER_SOURCES)
ENGINE_SELECTED_FILES: tuple[str, ...] = (
    "scripts/verify-time-domain-windows-allocation.py",
)
SERVICE_LIBTEST_FILES: tuple[str, ...] = (
    "tools/windows-service-fixture/Cargo.toml",
    "tools/windows-service-fixture/src/lib.rs",
    "scripts/cross-link-service-fixture.py",
)
MSIX_INERT_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_MSIX_INERT_SOURCES)
PRESTART_IDENTITY_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_PRESTART_IDENTITY_SOURCES)


class WindowsReleaseRoleTests(unittest.TestCase):
    """Challenge the admission table and actual source checkout independently."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(prefix="nevrotick-release-roles-")
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        name: str
        for name in (*SOURCE_FILES, *CNG_SOURCE_FILES, *ALLOCATION_SOURCE_FILES,
                     *EVENT_RESOURCE_FILES, *ENGINE_HELPER_FILES, *ENGINE_SELECTED_FILES,
                     *SERVICE_LIBTEST_FILES, *MSIX_INERT_FILES, *PRESTART_IDENTITY_FILES):
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory: dict = tomllib.loads((self.root / SOURCE_FILES[0]).read_text(encoding="utf-8"))

    def test_engine_selected_images_and_managed_observer_are_pending_and_distinct(self) -> None:
        roles: dict = STRICT.windows_engine_selected_roles(self.root)
        self.assertEqual(set(roles), {"engine-tests", "engine-facade-consumer",
                                      "engine-powershell-host", "engine-supervisor-script",
                                      "engine-supervisor-adapter"})
        self.assertEqual(roles["engine-tests"].image_class, "cargo-libtest-exe")
        self.assertEqual(roles["engine-facade-consumer"].image_class,
                         "direct-rustc-cargo-linked-exe")
        self.assertEqual(roles["engine-tests"].target_cpu, "x86-64-v3")
        self.assertEqual(roles["engine-tests"].feature_profiles,
                         ("no-default-features", "ke-association-prototype"))
        self.assertEqual(roles["engine-facade-consumer"].feature_profiles,
                         ("ke-association-prototype",))
        self.assertEqual(roles["engine-powershell-host"].target_cpu, "os-owned")
        self.assertEqual(roles["engine-supervisor-adapter"].image_class,
                         "generated-clr-code-dll")
        self.assertEqual({role.observed_evidence for role in roles.values()},
                         {"source-attribution-only"})

    def test_engine_selected_omitted_crossed_feature_and_false_evidence_refuse(self) -> None:
        for mutation in ("omitted", "crossed", "feature", "facade-feature", "qualified"):
            with self.subTest(mutation=mutation):
                changed: dict = copy.deepcopy(self.inventory)
                rows: list[dict] = changed["windows_engine_selected_roles"]["roles"]
                if mutation == "omitted":
                    rows.pop()
                elif mutation == "crossed":
                    rows[0]["image_class"] = rows[1]["image_class"]
                elif mutation == "feature":
                    rows[0]["feature_profiles"] = ["ke-association-prototype"]
                elif mutation == "facade-feature":
                    rows[1]["feature_profiles"] = ["no-default-features", "ke-association-prototype"]
                else:
                    rows[0]["observed_evidence"] = "native-qualified"
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_engine_selected_roles(self.root, changed)
        self.assertEqual(len(STRICT.windows_engine_selected_roles(self.root)), 5)

    def test_engine_selected_facade_source_drift_after_capture_refuses(self) -> None:
        snapshot: dict[str, bytes] = {
            name: (self.root / name).read_bytes()
            for name in STRICT.WINDOWS_ENGINE_HELPER_SOURCES
        }
        self.assertEqual(len(STRICT.windows_engine_selected_roles(
            self.root, source_snapshot=snapshot)), 5)
        facade: Path = self.root / "tools/windows-sandbox/engine-facade-consumer.rs"
        facade.write_bytes(snapshot["tools/windows-sandbox/engine-facade-consumer.rs"]
                           + b"\n// changed selected image source\n")
        with patch.object(STRICT.ENV, "inspect") as inspect:
            with self.assertRaisesRegex(STRICT.ENV.Incomplete, "source is stale"):
                STRICT.windows_engine_selected_roles(self.root, source_snapshot=snapshot)
            inspect.assert_not_called()

    def test_engine_libtest_target_cannot_be_disabled_by_cargo(self) -> None:
        manifest: Path = self.root / "crates/nevrotick-engine/Cargo.toml"
        source: str = manifest.read_text()
        self.assertEqual(len(STRICT.windows_engine_selected_roles(self.root)), 5)
        variants: tuple[str, ...] = (
            source.replace("[package]\n", "[package]\nautolib = false\n", 1),
            source + '\n[lib]\npath = "src/other.rs"\n',
        )
        for changed in variants:
            with self.subTest(changed=changed[-80:]):
                self.assertNotEqual(changed, source)
                self.assertEqual(tomllib.loads(changed)["package"]["name"], "nevrotick-engine")
                manifest.write_text(changed)
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "libtest target"):
                    STRICT.windows_engine_selected_roles(self.root)
        manifest.write_text(source)
        self.assertEqual(len(STRICT.windows_engine_selected_roles(self.root)), 5)

    def test_engine_helper_false_policy_is_refused_by_strict_configuration(self) -> None:
        for name in STRICT.CONFIG_FILES:
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        snapshot: dict[str, bytes] = {name: (self.root / name).read_bytes() for name in STRICT.CONFIG_FILES}
        self.assertIn("policy/verification-manifest.toml", STRICT.read_configuration(self.root, snapshot))
        snapshot["policy/verification-manifest.toml"] = snapshot["policy/verification-manifest.toml"].replace(
            b'scope = "direct-rustc-engine-diagnostic-source-binding"',
            b'scope = "product-qualified"', 1)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.read_configuration(self.root, snapshot)

    def test_engine_helper_current_sources_bind_three_pending_diagnostics(self) -> None:
        roles: dict = STRICT.windows_engine_diagnostic_roles(self.root)
        self.assertEqual(set(roles), {"gated-launcher", "cpu-v3-probe", "gate-control"})
        self.assertEqual([role.entry_source for role in roles.values()], [
            "tools/windows-sandbox/gated-console-launcher.rs",
            "tools/windows-sandbox/cpu-os-v3-admission.rs",
            "scripts/verify-engine-native.py::CONTROL_SOURCE",
        ])
        self.assertEqual({role.target_cpu for role in roles.values()}, {"x86-64"})
        self.assertEqual({role.profile for role in roles.values()}, {"release"})
        self.assertEqual({role.runtime_policy for role in roles.values()},
                         {"pending-complete-role-qualification"})
        with self.assertRaises(AttributeError):
            roles["gate-control"].runtime_policy = "enforced"

    def test_engine_helper_missing_duplicate_foreign_and_crossed_rows_refuse(self) -> None:
        section: dict = self.inventory["windows_engine_diagnostic_roles"]
        changed: dict = copy.deepcopy(self.inventory)
        del changed["windows_engine_diagnostic_roles"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_engine_diagnostic_roles(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_engine_diagnostic_roles"]["schema_version"] = True
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_engine_diagnostic_roles(self.root, changed)
        for index, value in ((1, "gated-launcher"), (2, "foreign-helper")):
            with self.subTest(value=value):
                changed = copy.deepcopy(self.inventory)
                changed["windows_engine_diagnostic_roles"]["roles"][index]["role"] = value
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_engine_diagnostic_roles(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_engine_diagnostic_roles"]["roles"][0], changed[
            "windows_engine_diagnostic_roles"]["roles"][1] = section["roles"][1], section["roles"][0]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_engine_diagnostic_roles(self.root, changed)

    def test_engine_helper_wrong_attribution_and_false_qualification_refuse(self) -> None:
        cases: tuple[tuple[str, object], ...] = (
            ("artifact", "engine-service.exe"),
            ("entry_source", "tools/windows-sandbox/gated-console-launcher.rs"),
            ("producer", "scripts/verify.py::export_windows_artifacts"),
            ("exporter", "scripts/verify.py::export_windows_artifacts"),
            ("receiver", "scripts/verify-engine-native.py::native/launcher"),
            ("target", "x86_64-unknown-linux-gnu"),
            ("profile", "debug"), ("target_cpu", "x86-64-v3"),
            ("image_class", "product-exe"), ("source_state", "product"),
            ("runtime_policy", "qualified-native"), ("activation_owner", "SCM"),
        )
        for field, value in cases:
            with self.subTest(field=field):
                changed: dict = copy.deepcopy(self.inventory)
                changed["windows_engine_diagnostic_roles"]["roles"][1][field] = value
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_engine_diagnostic_roles(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_engine_diagnostic_roles"]["product_target_cpu"] = "x86-64"
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_engine_diagnostic_roles(self.root, changed)

    def test_engine_helper_recipe_substitution_and_control_bypass_refuse(self) -> None:
        path: Path = self.root / "scripts/verify-engine-native.py"
        original: str = path.read_text(encoding="utf-8")
        cases: tuple[tuple[str, str], ...] = (
            ('LAUNCHER = "tools/windows-sandbox/gated-console-launcher.rs"',
             'LAUNCHER = "tools/windows-sandbox/cpu-os-v3-admission.rs"'),
            ('CPU = "tools/windows-sandbox/cpu-os-v3-admission.rs"',
             'CPU = "tools/windows-sandbox/gated-console-launcher.rs"'),
            ("CONTROL_SOURCE = '''", "CONTROL_SOURCE = +'''"),
            ('control.write_text(CONTROL_SOURCE)', 'control.write_text("fn main() {}")'),
            ('flags[flags.index("target-cpu=x86-64-v3")] = "target-cpu=x86-64"',
             'flags[flags.index("target-cpu=x86-64-v3")] = "target-cpu=x86-64-v3"'),
            ('*ALLOCATION.profile_flags("release"), *ALLOCATION.lint_flags(workspace)]',
             '*ALLOCATION.profile_flags("debug"), *ALLOCATION.lint_flags(workspace)]'),
            ('run(name + "-link", ["rustc", *direct,',
             'run(name + "-link", ["clippy-driver", *direct,'),
            ('("gate-control", "gate-control.rs")):', '("gate-control", "other.rs")):'),
            ('images[name] = image', 'images[name] = work / "other.exe"'),
            ('images, work, args.output_dir, run, facade_pdb_page_size=facade_pdb_page_size,',
             '{}, work, args.output_dir, run, facade_pdb_page_size=facade_pdb_page_size,'),
            ('for name, image in images.items():', 'for name, image in {}.items():'),
            ('"cpu-v3-probe.exe" if mode == "cpu" else',
             '"gate-control.exe" if mode == "cpu" else'),
            ('selected_child = mode_profile(mode)[2]', 'selected_child = "gate-control.exe"'),
        )
        for before, after in cases:
            with self.subTest(before=before):
                self.assertEqual(original.count(before), 1)
                path.write_text(original.replace(before, after, 1), encoding="utf-8")
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_engine_diagnostic_roles(self.root)
        path.write_text(original, encoding="utf-8")
        self.assertEqual(set(STRICT.windows_engine_diagnostic_roles(self.root)),
                         {"gated-launcher", "cpu-v3-probe", "gate-control"})

    def test_engine_helper_later_top_level_rebinding_refuses(self) -> None:
        path: Path = self.root / "scripts/verify-engine-native.py"
        original: str = path.read_text(encoding="utf-8")
        marker: str = "\ndef build("
        self.assertEqual(original.count(marker), 1)
        additions: tuple[str, ...] = (
            "\nLAUNCHER, CPU = CPU, LAUNCHER\n",
            '\nCONTROL_SOURCE: str = "fn main() {}"\n',
        )
        for addition in additions:
            with self.subTest(addition=addition):
                path.write_text(original.replace(marker, addition + marker, 1), encoding="utf-8")
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "producer source changed"):
                    STRICT.windows_engine_diagnostic_roles(self.root)
        path.write_text(original, encoding="utf-8")
        self.assertEqual(set(STRICT.windows_engine_diagnostic_roles(self.root)),
                         {"gated-launcher", "cpu-v3-probe", "gate-control"})

    def test_engine_helper_source_drift_after_snapshot_refuses(self) -> None:
        snapshot: dict[str, bytes] = {name: (self.root / name).read_bytes()
                                      for name in ENGINE_HELPER_FILES}
        self.assertEqual(len(STRICT.windows_engine_diagnostic_roles(
            self.root, source_snapshot=snapshot)), 3)
        for name in ENGINE_HELPER_FILES:
            with self.subTest(name=name):
                path: Path = self.root / name
                path.write_bytes(snapshot[name] + b"\n// source drift\n"
                                 if name.endswith(".rs") else snapshot[name] + b"\n# source drift\n")
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_engine_diagnostic_roles(self.root, source_snapshot=snapshot)
                path.write_bytes(snapshot[name])
        self.assertEqual(len(STRICT.windows_engine_diagnostic_roles(
            self.root, source_snapshot=snapshot)), 3)

    def refused(self, inventory: dict) -> None:
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_release_role_bindings(self.root, inventory)

    def test_current_source_is_healthy_and_records_remain_immutable(self) -> None:
        bindings: dict[str, STRICT.WindowsReleaseRole] = STRICT.windows_release_role_bindings(self.root)
        self.assertEqual(set(bindings), {"ui", "observer"})
        self.assertEqual((bindings["ui"].artifact, bindings["ui"].package,
                          bindings["ui"].subsystem, bindings["ui"].source_state),
                         ("nevrotick-ui.exe", "nevrotick-ui", "gui", "fixture"))
        self.assertEqual((bindings["observer"].artifact, bindings["observer"].package,
                          bindings["observer"].subsystem, bindings["observer"].source_state),
                         ("nevrotick-observe.exe", "nevrotick-engine", "console", "experiment"))
        self.assertEqual(bindings["ui"].preentry_owner, "scripts/verify.py:compile_ui_entry")
        self.assertEqual(bindings["observer"].preentry_owner, "toolchain")
        self.assertEqual(bindings["observer"].required_features, ())
        self.assertEqual(bindings["ui"].runtime_policy, "pending-complete-role-qualification")
        with self.assertRaises(AttributeError):
            bindings["ui"].subsystem = "console"

    def test_missing_duplicate_and_unknown_roles_are_refused(self) -> None:
        changed: dict = copy.deepcopy(self.inventory)
        del changed["windows_release_roles"]
        self.refused(changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_release_roles"]["roles"].pop()
        self.refused(changed)
        replacement: str
        for replacement in ("ui", "broker"):
            with self.subTest(replacement=replacement):
                changed = copy.deepcopy(self.inventory)
                changed["windows_release_roles"]["roles"][1]["role"] = replacement
                self.refused(changed)

    def test_strict_configuration_uses_the_same_source_binding_admission(self) -> None:
        name: str
        for name in STRICT.CONFIG_FILES:
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        snapshot: dict[str, bytes] = {name: (self.root / name).read_bytes() for name in STRICT.CONFIG_FILES}
        self.assertIn("policy/verification-manifest.toml", STRICT.read_configuration(self.root, snapshot))
        snapshot["policy/verification-manifest.toml"] = snapshot["policy/verification-manifest.toml"].replace(
            b'runtime_policy = "pending-complete-role-qualification"', b'runtime_policy = "enforced"', 1)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.read_configuration(self.root, snapshot)

    def test_resource_role_missing_crossed_or_false_qualified_refuses_configuration(self) -> None:
        for name in STRICT.CONFIG_FILES:
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        snapshot: dict[str, bytes] = {name: (self.root / name).read_bytes() for name in STRICT.CONFIG_FILES}
        manifest: bytes = snapshot["policy/verification-manifest.toml"]
        self.assertIn("policy/verification-manifest.toml", STRICT.read_configuration(self.root, snapshot))
        missing: bytes = manifest.split(b"\n[windows_event_resource_role]\n", 1)[0] + b"\n"
        crossed: bytes = manifest.replace(b'artifact = "nevrotick-test-events.dll"',
                                          b'artifact = "native-supervisor-adapter.dll"', 1)
        false_qualified: bytes = manifest.replace(
            b'runtime_policy = "pending-signed-installed-resource-qualification"',
            b'runtime_policy = "qualified-installed-resource"', 1)
        for changed in (missing, crossed, false_qualified):
            with self.subTest(changed=changed[-75:]):
                snapshot["policy/verification-manifest.toml"] = changed
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "Event resource"):
                    STRICT.read_configuration(self.root, snapshot)

    def test_closed_section_and_exact_primitive_types_are_required(self) -> None:
        field: str
        value: object
        for field, value in (("schema_version", True), ("schema_version", 1.0),
                             ("schema_version", "1"), ("scope", False), ("roles", {})):
            with self.subTest(field=field, value=value):
                changed: dict = copy.deepcopy(self.inventory)
                changed["windows_release_roles"][field] = value
                self.refused(changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_release_roles"]["observed_enforced"] = True
        self.refused(changed)
        for field, value in (("role", True), ("artifact", 1), ("subsystem", False),
                             ("required_features", ""), ("required_features", [True])):
            with self.subTest(field=field, value=value):
                changed = copy.deepcopy(self.inventory)
                changed["windows_release_roles"]["roles"][0][field] = value
                self.refused(changed)

    def test_role_target_entry_and_qualification_substitution_are_refused(self) -> None:
        field: str
        value: object
        for field, value in (
                ("artifact", "nevrotick-observe.exe"), ("package", "nevrotick-engine"),
                ("cargo_manifest", "crates/nevrotick-engine/Cargo.toml"),
                ("entry_source", "crates/nevrotick-engine/src/bin/nevrotick-observe.rs"),
                ("entry_source", "../main.rs"), ("cargo_target", "declared-bin"),
                ("required_features", ["ke-association-prototype"]), ("subsystem", "console"),
                ("source_state", "production"), ("activation_owner", "SCM"),
                ("entry_scope", "complete-native-startup"), ("preentry_owner", "none"),
                ("runtime_policy", "enforced")):
            with self.subTest(field=field, value=value):
                changed: dict = copy.deepcopy(self.inventory)
                changed["windows_release_roles"]["roles"][0][field] = value
                self.refused(changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_release_roles"]["roles"][0]["observed"] = "passed"
        self.refused(changed)
        changed = copy.deepcopy(self.inventory)
        del changed["windows_release_roles"]["roles"][0]["runtime_policy"]
        self.refused(changed)

    def test_selected_cargo_target_changes_are_refused(self) -> None:
        manifest_path: Path = self.root / "crates/nevrotick-engine/Cargo.toml"
        original: str = manifest_path.read_text(encoding="utf-8")
        before: str
        after: str
        for before, after in (
                ('name = "nevrotick-engine"', 'name = "other-package"'),
                ('name = "nevrotick-observe"', 'name = "other-target"'),
                ('path = "src/bin/nevrotick-observe.rs"', 'path = "src/main.rs"'),
                ('path = "src/bin/nevrotick-observe.rs"',
                 'path = "src/bin/nevrotick-observe.rs"\nrequired-features = ["ke-association-prototype"]'),
                ('path = "src/bin/nevrotick-observe.rs"',
                 'path = "src/bin/nevrotick-observe.rs"\nrequired-features = false')):
            with self.subTest(change=after):
                self.assertEqual(original.count(before), 1)
                manifest_path.write_text(original.replace(before, after, 1), encoding="utf-8")
                self.refused(self.inventory)
        manifest_path.write_text(original, encoding="utf-8")
        self.assertEqual(set(STRICT.windows_release_role_bindings(self.root)), {"ui", "observer"})

    def test_default_main_cannot_be_disabled_or_replaced(self) -> None:
        manifest_path: Path = self.root / "crates/nevrotick-ui/Cargo.toml"
        original: str = manifest_path.read_text(encoding="utf-8")
        changed: str
        for changed in (
                original.replace('[package]', '[package]\nautobins = false', 1),
                original.replace('[package]', '[package]\nautobins = 1', 1),
                original + '\n[[bin]]\nname = "nevrotick-ui"\npath = "src/other.rs"\n',
                original + '\n[[bin]]\nname = "renamed-ui"\npath = "src/main.rs"\n'):
            with self.subTest(change=changed[-100:]):
                manifest_path.write_text(changed, encoding="utf-8")
                self.refused(self.inventory)

    def test_explicit_source_root_cannot_fall_back_to_global_checkout(self) -> None:
        with patch.object(STRICT, "ROOT", self.root / "absent-checkout"):
            self.assertEqual(set(STRICT.windows_release_role_bindings(self.root)), {"ui", "observer"})
        (self.root / "crates/nevrotick-ui/src/main.rs").unlink()
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_release_role_bindings(self.root)

    def test_missing_redirected_and_oversized_sources_are_refused(self) -> None:
        name: str
        for name in SOURCE_FILES:
            with self.subTest(source=name):
                path: Path = self.root / name
                payload: bytes = path.read_bytes()
                path.unlink()
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_release_role_bindings(self.root)
                path.symlink_to(ROOT / name)
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_release_role_bindings(self.root)
                path.unlink()
                path.write_bytes(payload)
        path = self.root / "crates/nevrotick-ui/Cargo.toml"
        path.write_bytes(b"#" * (64 * 1024 + 1))
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_release_role_bindings(self.root)

    def test_redirected_source_ancestor_is_refused(self) -> None:
        directory: Path = self.root / "crates/nevrotick-ui"
        retained: Path = self.root / "retained-ui"
        directory.rename(retained)
        directory.symlink_to(retained, target_is_directory=True)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_release_role_bindings(self.root)


class WindowsLabServiceRoleTests(unittest.TestCase):
    """Check standalone source attribution without granting runtime credit."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(prefix="nevrotick-lab-roles-")
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        name: str
        for name in ("policy/verification-manifest.toml", "tools/windows-service-fixture/Cargo.toml",
                     "tools/windows-service-fixture/src/bin/engine.rs",
                     "tools/windows-service-fixture/src/bin/broker.rs"):
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory: dict = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def refused(self, inventory: dict) -> None:
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_lab_service_role_bindings(self.root, inventory)

    def test_current_targets_bind_distinct_immutable_fixture_roles(self) -> None:
        bindings: dict[str, STRICT.WindowsReleaseRole] = STRICT.windows_lab_service_role_bindings(self.root)
        self.assertEqual(set(bindings), {"lab-engine", "lab-broker"})
        role: str
        basename: str
        entry: str
        for role, basename, entry in (
                ("lab-engine", "nevrotick-lab-s02-engine.exe", "engine.rs"),
                ("lab-broker", "nevrotick-lab-s02-broker.exe", "broker.rs")):
            self.assertEqual(bindings[role].artifact, basename)
            self.assertEqual(bindings[role].entry_source, "tools/windows-service-fixture/src/bin/" + entry)
            self.assertEqual(bindings[role].package, "nevrotick-windows-service-fixture")
            self.assertEqual(bindings[role].required_features, ())
            self.assertEqual((bindings[role].subsystem, bindings[role].source_state), ("console", "fixture"))
            self.assertEqual(bindings[role].activation_owner, "SCM-laboratory-controller")
            self.assertEqual(bindings[role].runtime_policy, "pending-complete-role-qualification")
            with self.assertRaises(AttributeError):
                bindings[role].role = "ui"

    def test_missing_duplicate_and_foreign_rosters_are_refused(self) -> None:
        changed: dict = copy.deepcopy(self.inventory)
        del changed["windows_lab_service_roles"]
        self.refused(changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_lab_service_roles"]["roles"].pop()
        self.refused(changed)
        replacement: str
        for replacement in ("lab-engine", "ui", "observer"):
            changed = copy.deepcopy(self.inventory)
            changed["windows_lab_service_roles"]["roles"][1]["role"] = replacement
            self.refused(changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_lab_service_roles"] = changed["windows_release_roles"]
        self.refused(changed)

    def test_schema_and_runtime_claims_are_closed(self) -> None:
        field: str
        value: object
        for field, value in (("schema_version", True), ("schema_version", 1.0), ("schema_version", 2),
                             ("scope", "workspace-release-export-pair-source-binding"),
                             ("roles", {}), ("observed_enforced", True)):
            changed: dict = copy.deepcopy(self.inventory)
            changed["windows_lab_service_roles"][field] = value
            self.refused(changed)
        for field, value in (("runtime_policy", "enforced"), ("source_state", "production"),
                             ("activation_owner", "entrypoint"), ("entry_scope", "complete-native-startup"),
                             ("preentry_owner", "toolchain"), ("role", True), ("required_features", [True]),
                             ("artifact", "nevrotick-lab-s02-broker.exe"), ("subsystem", "gui"),
                             ("entry_source", "tools/windows-service-fixture/src/bin/broker.rs"),
                             ("package", "nevrotick-engine"), ("observed", "passed")):
            changed = copy.deepcopy(self.inventory)
            changed["windows_lab_service_roles"]["roles"][0][field] = value
            self.refused(changed)

    def test_actual_package_entry_and_feature_drift_is_refused(self) -> None:
        manifest: Path = self.root / "tools/windows-service-fixture/Cargo.toml"
        original: str = manifest.read_text()
        altered: str
        for altered in (
                original.replace('name = "nevrotick-windows-service-fixture"', 'name = "other"', 1),
                original.replace('path = "src/bin/engine.rs"', 'path = "src/bin/broker.rs"', 1),
                original.replace('name = "nevrotick-lab-s02-engine"', 'name = "another-engine"', 1),
                original.replace('path = "src/bin/engine.rs"', 'path = "src/bin/engine.rs"\nrequired-features = ["changed"]', 1),
                original + '\n[[bin]]\nname = "nevrotick-lab-s02-engine"\npath = "src/bin/engine.rs"\n'):
            self.assertNotEqual(altered, original)
            try:
                manifest.write_text(altered)
                self.refused(self.inventory)
            finally:
                manifest.write_text(original)
        self.assertEqual(set(STRICT.windows_lab_service_role_bindings(self.root)), {"lab-engine", "lab-broker"})

    def test_missing_oversized_and_redirected_sources_are_refused(self) -> None:
        entry: Path = self.root / "tools/windows-service-fixture/src/bin/engine.rs"
        original: bytes = entry.read_bytes()
        try:
            entry.unlink()
            self.refused(self.inventory)
            entry.write_bytes(b"x" * (512 * 1024 + 1))
            self.refused(self.inventory)
            entry.unlink()
            retained: Path = self.root / "retained-engine.rs"
            retained.write_bytes(original)
            entry.symlink_to(retained)
            self.refused(self.inventory)
        finally:
            entry.unlink(missing_ok=True)
            entry.write_bytes(original)
        self.assertEqual(STRICT.windows_lab_service_role_bindings(self.root)["lab-engine"].artifact,
                         "nevrotick-lab-s02-engine.exe")

    def test_redirected_source_ancestor_is_refused(self) -> None:
        directory: Path = self.root / "tools/windows-service-fixture"
        retained: Path = self.root / "retained-service"
        directory.rename(retained)
        directory.symlink_to(retained, target_is_directory=True)
        self.refused(self.inventory)


class WindowsServiceLibtestRoleTests(unittest.TestCase):
    """Challenge the separate Cargo library-test image and strict consumer."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-service-libtest-role-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in (*SOURCE_FILES, *CNG_SOURCE_FILES, *ALLOCATION_SOURCE_FILES,
                     *EVENT_RESOURCE_FILES, *ENGINE_HELPER_FILES, *ENGINE_SELECTED_FILES,
                     *MSIX_INERT_FILES, *PRESTART_IDENTITY_FILES,
                     "tools/windows-service-fixture/Cargo.toml",
                     "tools/windows-service-fixture/src/lib.rs",
                     "tools/windows-service-fixture/src/bin/engine.rs",
                     "tools/windows-service-fixture/src/bin/broker.rs",
                     "scripts/cross-link-service-fixture.py"):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def test_healthy_libtest_is_a_distinct_pending_source_role(self) -> None:
        role = STRICT.windows_service_libtest_role(self.root)
        self.assertEqual(role.role, "lab-service-libtest")
        self.assertEqual(role.image_class, "cargo-libtest-exe")
        self.assertEqual(role.entry_source, "tools/windows-service-fixture/src/lib.rs")
        self.assertEqual(role.features, ())
        self.assertEqual(role.activation_owner, "owned-fixture-test-harness")
        self.assertEqual(role.observed_evidence, "source-attribution-only")
        self.assertEqual(role.preentry_owner, "toolchain-Cargo-libtest")
        self.assertEqual(role.artifact_pattern,
                         "/work/target/x86_64-pc-windows-msvc/release/build/"
                         "nevrotick-windows-service-fixture/{hash}/out/"
                         "nevrotick_windows_service_fixture-{hash}.exe")
        with self.assertRaises(AttributeError):
            role.role = "lab-engine"

    def test_missing_crossed_malformed_and_false_qualification_refuse(self) -> None:
        for field, value in (("schema_version", True), ("schema_version", 2),
                             ("role", "lab-engine"), ("artifact_pattern", "nevrotick-lab-s02-engine.exe"),
                             ("features", ["changed"]), ("observed_evidence", "native-enforced"),
                             ("required_evidence", "passed"), ("activation_owner", "SCM-laboratory-controller"),
                             ("source_state", "production"), ("unknown", "passed")):
            with self.subTest(field=field, value=value):
                changed = copy.deepcopy(self.inventory)
                changed["windows_service_libtest_role"][field] = value
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_service_libtest_role(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        del changed["windows_service_libtest_role"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_service_libtest_role(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_service_libtest_role"] = changed["windows_lab_service_roles"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_service_libtest_role(self.root, changed)

    def test_cargo_implicit_target_and_development_scope_drift_refuse(self) -> None:
        path = self.root / "tools/windows-service-fixture/Cargo.toml"
        original = path.read_text()
        engine = ('nevrotick-engine = { version = "=0.0.0", path = "../../crates/nevrotick-engine", '
                  'default-features = false }\n')
        self.assertEqual(original.count(engine), 1)
        variants = (
            original.replace("[package]\n", "[package]\nautolib = false\n", 1),
            original + '\n[lib]\npath = "src/other.rs"\n',
            original + '\n[features]\ndefault = ["changed"]\n',
            original.replace("[dependencies]\n", "[dependencies]\n" + engine, 1).replace(
                "[dev-dependencies]\n" + engine, "[dev-dependencies]\n", 1),
            original.replace("default-features = false }", "default-features = true }", 1),
            original.replace("default-features = false }", "default-features = 0 }", 1),
            original.replace(
                'features = ["Win32_Security_Authorization", "Win32_System_Diagnostics_Etw", "Win32_System_Time"] }',
                'features = ["Win32_Security_Authorization", "Win32_System_Diagnostics_Etw", "Win32_System_Time"], optional = true }',
                1),
            original.replace(
                'windows-sys = { version = "=0.61.2", default-features = false, features = ["Win32_Security_Authorization"',
                'windows-sys = { version = "=0.61.2", default-features = 0, features = ["Win32_Security_Authorization"',
                1),
        )
        for changed in variants:
            with self.subTest(changed=changed[-90:]):
                self.assertNotEqual(changed, original)
                path.write_text(changed)
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_service_libtest_role(self.root)
        path.write_text(original)
        self.assertEqual(STRICT.windows_service_libtest_role(self.root).role, "lab-service-libtest")

    def test_source_snapshot_and_strict_configuration_consumer(self) -> None:
        for name in STRICT.CONFIG_FILES:
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        snapshot = {name: (self.root / name).read_bytes()
                    for name in ("tools/windows-service-fixture/Cargo.toml",
                                 "tools/windows-service-fixture/src/lib.rs",
                                 "scripts/cross-link-service-fixture.py")}
        self.assertEqual(STRICT.windows_service_libtest_role(self.root, source_snapshot=snapshot).role,
                         "lab-service-libtest")
        configuration = {name: (self.root / name).read_bytes() for name in STRICT.CONFIG_FILES}
        self.assertIn("policy/verification-manifest.toml", STRICT.read_configuration(self.root, configuration))
        changed = dict(configuration)
        changed["policy/verification-manifest.toml"] = changed["policy/verification-manifest.toml"].replace(
            b'role = "lab-service-libtest"', b'role = "lab-engine"', 1)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.read_configuration(self.root, changed)
        runner = self.root / "scripts/cross-link-service-fixture.py"
        runner.write_bytes(snapshot["scripts/cross-link-service-fixture.py"] + b"\n# changed recipe\n")
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_service_libtest_role(self.root, source_snapshot=snapshot)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.read_configuration(self.root, configuration, service_libtest_snapshot=snapshot)


class WindowsMsixInertRoleTests(unittest.TestCase):
    """Bind only the hidden ScmFixture application source and package route."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-msix-inert-role-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in ("policy/verification-manifest.toml", *MSIX_INERT_FILES):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def test_healthy_role_is_source_only_and_separate_from_services_and_artwork(self) -> None:
        self.assertEqual(MSIX_INERT_FILES, (
            "tools/windows-service-fixture/msix/inert.c",
            "tools/windows-service-fixture/msix/baseline_native_cpuid.h",
            "tools/windows-service-fixture/msix/inert_admission.h",
            "tools/windows-service-fixture/msix/inert_v3.c",
            "tools/windows-service-fixture/msix/AppxManifest.xml",
            "tools/windows-service-fixture/msix/prepare_payload.py",
            "tools/windows-service-fixture/msix/check_package.py",
            "tools/windows-service-fixture/msix/build_inert.py",
        ))
        role = STRICT.windows_msix_inert_role(self.root)
        self.assertEqual(role.role, "lab-msix-inert")
        self.assertEqual(role.artifact, "Inert.exe")
        self.assertEqual(role.image_class, "c-source-laboratory-exe")
        self.assertEqual(role.entry_symbol, "inert_entry")
        self.assertEqual(role.v3_symbol, "inert_v3_payload")
        self.assertEqual((role.intended_baseline_cpu, role.intended_v3_cpu),
                         ("x86-64", "x86-64-v3"))
        self.assertEqual(role.build_recipe_source, MSIX_INERT_FILES[-1])
        self.assertEqual(role.observed_evidence, "source-attribution-only")
        self.assertIn("static-feasibility", role.build_recipe_state)
        self.assertIn("final-build-pending", role.build_recipe_state)
        self.assertIn("final-emitted-image-identity", role.required_evidence)
        self.assertEqual(role.activation_owner, "ScmFixture-Application-Inert-direct-launch")
        self.assertNotIn("prepare_artwork_payload.py", " ".join(MSIX_INERT_FILES))
        with self.assertRaises(AttributeError):
            role.artifact = "nevrotick-lab-s02-engine.exe"

    def test_missing_crossed_unknown_and_false_qualification_refuse(self) -> None:
        for field, replacement in (
            ("role", "lab-engine"), ("artifact", "nevrotick-lab-s02-engine.exe"),
            ("image_class", "freestanding-clang-c-exe"),
            ("entry_source", "tools/windows-service-fixture/msix/inert_v3.c"),
            ("intended_baseline_cpu", "x86-64-v3"),
            ("build_recipe_source", "tools/windows-service-fixture/msix/prepare_payload.py"),
            ("build_recipe_state", "warning-free-native"),
            ("payload_producer", "tools/windows-service-fixture/msix/prepare_artwork_payload.py::main"),
            ("activation_owner", "SCM-laboratory-controller"),
            ("observed_evidence", "native-enforced"), ("required_evidence", "passed"),
            ("schema_version", True), ("unknown", "allowed"),
        ):
            with self.subTest(field=field):
                changed = copy.deepcopy(self.inventory)
                changed["windows_msix_inert_role"][field] = replacement
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_msix_inert_role(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        del changed["windows_msix_inert_role"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_msix_inert_role(self.root, changed)
        changed["windows_msix_inert_role"] = changed["windows_lab_service_roles"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_msix_inert_role(self.root, changed)

    def test_source_and_policy_digest_drift_refuse(self) -> None:
        name = "tools/windows-service-fixture/msix/inert_v3.c"
        snapshot = {item: (self.root / item).read_bytes() for item in MSIX_INERT_FILES}
        self.assertEqual(STRICT.windows_msix_inert_role(
            self.root, source_snapshot=snapshot).role, "lab-msix-inert")
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_msix_inert_role(self.root, source_snapshot={name: snapshot[name]})
        changed = copy.deepcopy(self.inventory)
        changed["windows_msix_inert_role"]["source_sha256"][0]["sha256"] = "0" * 64
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_msix_inert_role(self.root, changed)
        path = self.root / name
        path.write_bytes(snapshot[name] + b"\n/* changed after capture */\n")
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_msix_inert_role(self.root, source_snapshot=snapshot)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_msix_inert_role(self.root)

    def test_repinned_source_cannot_change_selected_route(self) -> None:
        variants = (
            ("tools/windows-service-fixture/msix/inert.c",
             b"inert_launch(query_cpuid, query_xcr0, inert_v3_payload)",
             b"inert_v3_payload()"),
            ("tools/windows-service-fixture/msix/AppxManifest.xml",
             b'Id="Inert" Executable="Inert.exe"', b'Id="Other" Executable="Inert.exe"'),
            ("tools/windows-service-fixture/msix/AppxManifest.xml",
             b'<uap10:Content Enforcement="on" />', b'<uap10:Content Enforcement="off" />'),
            ("tools/windows-service-fixture/msix/AppxManifest.xml",
             b'<desktop6:Service Name="NevroTick-Lab-S02-Engine" StartupType="disabled"',
             b'<desktop6:Service Name="NevroTick-Lab-S02-Engine" StartupType="automatic"'),
            ("tools/windows-service-fixture/msix/AppxManifest.xml",
             b'Executable="nevrotick-lab-s02-engine.exe"',
             b'Executable="nevrotick-lab-s02-other.exe"'),
            ("tools/windows-service-fixture/msix/prepare_payload.py",
             b'payload["Inert.exe"] = read_bound(args.inert.absolute(), 64 * 1024, args.inert_sha256)',
             b'payload["Inert.exe"] = read_bound(args.inert.absolute(), 64 * 1024, "0" * 64)'),
            ("tools/windows-service-fixture/msix/prepare_payload.py",
             b'payload["Inert.exe"] = read_bound(args.inert.absolute(), 64 * 1024, args.inert_sha256)',
             b'payload["Inert.exe"] = read_bound(args.inert.absolute(), 64 * 1024, args.inert_sha256)\n'
             b'        payload["Inert.exe"] = b"substituted after pinned read"'),
            ("tools/windows-service-fixture/msix/prepare_payload.py",
             b'report = stage_payload(args.output, payload, sdk_source)',
             b'report = stage_payload(args.output, {}, sdk_source)'),
            ("tools/windows-service-fixture/msix/check_package.py",
             b'BASE_PAYLOAD: set[str] = {MANIFEST, "Inert.exe", *SERVICES, *ASSETS}',
             b'BASE_PAYLOAD: set[str] = {MANIFEST, *SERVICES, *ASSETS}'),
        )
        for name, before, after in variants:
            with self.subTest(name=name):
                path = self.root / name
                original = path.read_bytes()
                self.assertEqual(original.count(before), 1)
                candidate = original.replace(before, after, 1)
                path.write_bytes(candidate)
                changed = copy.deepcopy(self.inventory)
                for item in changed["windows_msix_inert_role"]["source_sha256"]:
                    if item["path"] == name:
                        item["sha256"] = hashlib.sha256(candidate).hexdigest()
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_msix_inert_role(self.root, changed)
                path.write_bytes(original)
        self.assertEqual(STRICT.windows_msix_inert_role(self.root).role, "lab-msix-inert")


class WindowsPrestartIdentityRoleTests(unittest.TestCase):
    """The selected installed-identity child source chain has no binary credit."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-prestart-identity-role-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in ("policy/verification-manifest.toml", *PRESTART_IDENTITY_FILES):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def test_healthy_route_is_source_only(self) -> None:
        role = STRICT.windows_prestart_identity_role(self.root)
        self.assertEqual(role.role, "lab-prestart-installed-identity")
        self.assertEqual(role.host_image,
                         "Environment.SystemDirectory\\WindowsPowerShell\\v1.0\\powershell.exe")
        self.assertEqual(role.host_owner, "Windows-System32")
        self.assertEqual(role.entry_script, PRESTART_IDENTITY_FILES[1])
        self.assertEqual(role.imported_module, PRESTART_IDENTITY_FILES[2])
        self.assertEqual(role.intended_helper_source, PRESTART_IDENTITY_FILES[3])
        self.assertEqual(role.helper_artifact, "prestart_image_path.dll")
        self.assertIn("argv-and-source-to-dll-attribution-unavailable", role.build_recipe_state)
        self.assertEqual(role.observed_evidence, "source-attribution-only")
        with self.assertRaises(AttributeError):
            role.host_image = "other"

    def test_missing_crossed_wrong_type_and_false_qualification_refuse(self) -> None:
        for field, replacement in (
            ("host_image", "other.exe"), ("launch_source", PRESTART_IDENTITY_FILES[1]),
            ("entry_script", PRESTART_IDENTITY_FILES[2]),
            ("imported_module", PRESTART_IDENTITY_FILES[1]),
            ("helper_artifact", "other.dll"),
            ("intended_helper_source", PRESTART_IDENTITY_FILES[2]),
            ("build_recipe_state", "compiler-reviewed"),
            ("observed_evidence", "native-enforced"),
            ("required_evidence", "passed"), ("schema_version", True),
            ("schema_version", 1.0), ("unknown", "allowed"),
        ):
            with self.subTest(field=field, replacement=replacement):
                changed = copy.deepcopy(self.inventory)
                changed["windows_prestart_identity_role"][field] = replacement
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_prestart_identity_role(self.root, changed)
        for replacement in (None, self.inventory["windows_msix_inert_role"]):
            changed = copy.deepcopy(self.inventory)
            if replacement is None:
                del changed["windows_prestart_identity_role"]
            else:
                changed["windows_prestart_identity_role"] = replacement
            with self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_prestart_identity_role(self.root, changed)

    def test_bounded_snapshot_and_digest_drift_refuse(self) -> None:
        snapshot = {name: (self.root / name).read_bytes() for name in PRESTART_IDENTITY_FILES}
        self.assertEqual(STRICT.windows_prestart_identity_role(
            self.root, source_snapshot=snapshot).role, "lab-prestart-installed-identity")
        for changed in (
            {PRESTART_IDENTITY_FILES[0]: snapshot[PRESTART_IDENTITY_FILES[0]]},
            {**snapshot, PRESTART_IDENTITY_FILES[0]: bytearray(snapshot[PRESTART_IDENTITY_FILES[0]])},
            {**snapshot, PRESTART_IDENTITY_FILES[1]: b"x" * (16 * 1024 + 1)},
        ):
            with self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_prestart_identity_role(self.root, source_snapshot=changed)
        changed_inventory = copy.deepcopy(self.inventory)
        changed_inventory["windows_prestart_identity_role"]["source_sha256"][0]["sha256"] = "0" * 64
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_identity_role(self.root, changed_inventory)
        name = PRESTART_IDENTITY_FILES[2]
        (self.root / name).write_bytes(snapshot[name] + b"\n# changed after capture\n")
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_identity_role(self.root, source_snapshot=snapshot)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_identity_role(self.root)

    def test_rebound_selected_fragment_changes_refuse(self) -> None:
        variants = (
            (PRESTART_IDENTITY_FILES[0], b'CheckLocalPath(helperPath, IdentityHelperName);',
             b'CheckLocalPath(helperPath, null);'),
            (PRESTART_IDENTITY_FILES[1],
             b"Import-Module -Name ([IO.Path]::Combine($PSScriptRoot, 'installed_identity.psm1'))",
             b"Import-Module -Name ([IO.Path]::Combine($PSScriptRoot, 'other.psm1'))"),
            (PRESTART_IDENTITY_FILES[2],
             b"[Reflection.Assembly]::LoadFile($path)", b"[Reflection.Assembly]::LoadFile('other.dll')"),
            (PRESTART_IDENTITY_FILES[3], b'public static string Read(SafeFileHandle handle)',
             b'public static string Read(string handle)'),
        )
        for name, before, after in variants:
            with self.subTest(name=name):
                path = self.root / name
                original = path.read_bytes()
                self.assertEqual(original.count(before), 1)
                candidate = original.replace(before, after, 1)
                path.write_bytes(candidate)
                changed = copy.deepcopy(self.inventory)
                for item in changed["windows_prestart_identity_role"]["source_sha256"]:
                    if item["path"] == name:
                        item["sha256"] = hashlib.sha256(candidate).hexdigest()
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "selected source route"):
                    STRICT.windows_prestart_identity_role(self.root, changed)
                path.write_bytes(original)
        self.assertEqual(STRICT.windows_prestart_identity_role(self.root).role,
                         "lab-prestart-installed-identity")


class WindowsCngRoleTests(unittest.TestCase):
    """Bind all four CNG diagnostic targets without manufacturing runtime credit."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(prefix="nevrotick-cng-roles-")
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        name: str
        for name in ("policy/verification-manifest.toml", *CNG_SOURCE_FILES):
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory: dict = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def refused(self, inventory: dict | None = None) -> None:
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_cng_fixture_role_bindings(
                self.root, self.inventory if inventory is None else inventory)

    def test_exact_four_roles_are_immutable_and_keep_runtime_pending(self) -> None:
        bindings: dict[str, STRICT.WindowsReleaseRole] = STRICT.windows_cng_fixture_role_bindings(self.root)
        self.assertEqual(set(bindings), {"cng-public-api", "cng-init-probe", "nts-ke-probe", "nts-ke-peer"})
        self.assertEqual(bindings["cng-public-api"].cargo_target, "package-default-main")
        self.assertEqual(bindings["cng-init-probe"].required_features, ("init-probe",))
        self.assertEqual({binding.subsystem for binding in bindings.values()}, {"console"})
        self.assertEqual({binding.source_state for binding in bindings.values()}, {"fixture"})
        self.assertEqual({binding.runtime_policy for binding in bindings.values()},
                         {"pending-complete-role-qualification"})
        self.assertEqual(bindings["cng-public-api"].activation_owner,
                         "tools/windows-sandbox/cng-lab-launch.ps1")
        self.assertEqual(bindings["cng-init-probe"].activation_owner,
                         "tools/windows-sandbox/cng-lab-launch.ps1")
        self.assertEqual(bindings["nts-ke-peer"].activation_owner,
                         "Windows-Sandbox-KE-laboratory-controller")
        with self.assertRaises(AttributeError):
            bindings["nts-ke-peer"].artifact = "other.exe"

    def test_missing_duplicate_foreign_and_crossed_rows_refuse(self) -> None:
        changed: dict = copy.deepcopy(self.inventory)
        del changed["windows_cng_fixture_roles"]
        self.refused(changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_cng_fixture_roles"]["roles"].pop()
        self.refused(changed)
        replacement: str
        for replacement in ("cng-public-api", "ui", "lab-engine"):
            changed = copy.deepcopy(self.inventory)
            changed["windows_cng_fixture_roles"]["roles"][1]["role"] = replacement
            self.refused(changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_cng_fixture_roles"]["roles"][1]["entry_source"] = (
            changed["windows_cng_fixture_roles"]["roles"][2]["entry_source"])
        self.refused(changed)

    def test_schema_identity_and_false_qualification_refuse(self) -> None:
        field: str
        value: object
        for field, value in (("schema_version", True), ("scope", "product-runtime"),
                             ("roles", {}), ("observed", "passed")):
            changed: dict = copy.deepcopy(self.inventory)
            changed["windows_cng_fixture_roles"][field] = value
            self.refused(changed)
        for field, value in (("artifact", "nevrotick-nts-ke-peer.exe"),
                             ("package", "nevrotick-engine"), ("cargo_target", "package-default-main"),
                             ("required_features", []), ("subsystem", "gui"),
                             ("source_state", "production"), ("activation_owner", "SCM"),
                             ("entry_scope", "complete-native-startup"),
                             ("preentry_owner", "none"), ("runtime_policy", "enforced"),
                             ("observed", "passed")):
            changed = copy.deepcopy(self.inventory)
            changed["windows_cng_fixture_roles"]["roles"][1][field] = value
            self.refused(changed)

    def test_laboratory_recipe_selection_and_owner_cannot_drift(self) -> None:
        source: Path = self.root / "tools/windows-sandbox/cng-lab-launch.ps1"
        original: bytes = source.read_bytes()
        substitutions: tuple[tuple[bytes, bytes], ...] = (
            (b"'cng-init-probe' = @{", b"'foreign-probe' = @{"),
            (b"Image = 'nevrotick-cng-init-probe.exe'",
             b"Image = 'nevrotick-crypto-cng-lifecycle.exe'"),
            (b"Features = @('init-probe')", b"Features = @()"),
            (b"CargoTarget = 'nevrotick-cng-init-probe'",
             b"CargoTarget = 'nevrotick-nts-ke-probe'"),
            (b"Cases = @('healthy', 'peer-short', 'peer-long')",
             b"Cases = @('healthy', 'peer-short', 'peer-long', 'extra')"),
            (b"$Role -cnotin @('cng-public-api', 'cng-init-probe')",
             b"$selection.ContainsKey($Role) -eq $false"),
            (b"$info.FileName = $imagePath", b"$info.FileName = $Role"),
            (b"$reaped = $process.WaitForExit(2000)", b"$reaped = $false"),
            (b"if ($exitCode -ne 0) { throw 'cng-launch:child-refused' }\n    Check-Deadline",
             b"if ($exitCode -ne 0) { throw 'cng-launch:child-refused' }"),
        )
        old: bytes
        new: bytes
        for old, new in substitutions:
            with self.subTest(old=old):
                self.assertEqual(original.count(old), 1)
                try:
                    source.write_bytes(original.replace(old, new, 1))
                    self.refused()
                finally:
                    source.write_bytes(original)
        changed: dict = copy.deepcopy(self.inventory)
        changed["windows_cng_fixture_roles"]["roles"][0]["activation_owner"] = (
            "tools/windows-sandbox/nts-ke-healthy-peer.ps1")
        self.refused(changed)
        self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(self.root)), 4)

    def test_manifest_target_and_forwarding_changes_refuse_with_healthy_restore(self) -> None:
        path: Path = self.root / CNG_SOURCE_FILES[0]
        original: str = path.read_text()
        before: str
        after: str
        for before, after in (
                ('name = "nevrotick-crypto-cng-lifecycle"', 'name = "other-package"'),
                ('init-probe = ["rustls-cng-crypto/fixture-init-probe"]', 'init-probe = []'),
                ('init-probe = ["rustls-cng-crypto/fixture-init-probe"]',
                 'init-probe = ["rustls-cng-crypto/other"]'),
                ('init-probe = ["rustls-cng-crypto/fixture-init-probe"]',
                 'default = ["init-probe"]\ninit-probe = ["rustls-cng-crypto/fixture-init-probe"]'),
                ('path = "src/bin/init-probe.rs"', 'path = "src/bin/nts-ke-peer.rs"'),
                ('required-features = ["init-probe"]', 'required-features = []'),
                ('name = "nevrotick-nts-ke-peer"', 'name = "other-peer"')):
            with self.subTest(change=after):
                self.assertEqual(original.count(before), 1)
                try:
                    path.write_text(original.replace(before, after, 1))
                    self.refused()
                finally:
                    path.write_text(original)
                self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(self.root)), 4)

    def test_direct_windows_vendor_feature_cannot_bypass_probe_gate(self) -> None:
        path: Path = self.root / CNG_SOURCE_FILES[0]
        original: bytes = path.read_bytes()
        selected: bytes = b'rustls-cng-crypto = { version = "=0.1.2", default-features = false }'
        self.assertEqual(original.count(selected), 1)
        try:
            path.write_bytes(original.replace(selected, selected[:-2] +
                                              b', features = ["fixture-init-probe"] }', 1))
            self.refused()
        finally:
            path.write_bytes(original)
        self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(self.root)), 4)

    def test_vendor_defaults_and_alternate_direct_activation_refuse(self) -> None:
        path: Path = self.root / CNG_SOURCE_FILES[0]
        original: bytes = path.read_bytes()
        selected: bytes = b'rustls-cng-crypto = { version = "=0.1.2", default-features = false }'
        self.assertEqual(original.count(selected), 1)
        candidates: tuple[bytes, ...] = (
            original.replace(selected, b'rustls-cng-crypto = { version = "=0.1.2" }', 1),
            original.replace(selected,
                             b'rustls-cng-crypto = { version = "=0.1.2", default-features = true }', 1),
            original.replace(b'[dependencies]\n',
                             b'[dependencies]\nrustls-cng-crypto = { version = "=0.1.2", '
                             b'default-features = false, features = ["fixture-init-probe"] }\n', 1),
            original.replace(selected, selected + b'\ncng-alias = { package = "rustls-cng-crypto", '
                             b'version = "=0.1.2", default-features = false, '
                             b'features = ["fixture-init-probe"] }', 1),
            original + b'\n[target.\'cfg(target_os = "windows")\'.dependencies]\n'
                       b'rustls-cng-crypto = { version = "=0.1.2", default-features = false, '
                       b'features = ["fixture-init-probe"] }\n',
        )
        candidate: bytes
        for candidate in candidates:
            with self.subTest(candidate=candidate[-130:]):
                self.assertNotEqual(candidate, original)
                try:
                    path.write_bytes(candidate)
                    self.refused()
                finally:
                    path.write_bytes(original)
                self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(self.root)), 4)

    def test_vendor_default_feature_flag_requires_a_boolean(self) -> None:
        path: Path = self.root / CNG_SOURCE_FILES[0]
        original: bytes = path.read_bytes()
        selected: bytes = b'rustls-cng-crypto = { version = "=0.1.2", default-features = false }'
        self.assertEqual(original.count(selected), 1)
        try:
            path.write_bytes(original.replace(selected,
                b'rustls-cng-crypto = { version = "=0.1.2", default-features = 0 }', 1))
            self.refused()
        finally:
            path.write_bytes(original)
        self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(self.root)), 4)

    def test_workspace_inherited_vendor_alias_cannot_enable_probe(self) -> None:
        path: Path = self.root / CNG_SOURCE_FILES[0]
        original: bytes = path.read_bytes()
        self.assertEqual(original.count(b'[dependencies]\n'), 1)
        candidate: bytes = original.replace(
            b'[dependencies]\n', b'[dependencies]\ncng-workspace-alias = { workspace = true }\n', 1)
        candidate += (b'\n[workspace.dependencies]\n'
                      b'cng-workspace-alias = { package = "rustls-cng-crypto", version = "=0.1.2", '
                      b'default-features = false, features = ["fixture-init-probe"] }\n')
        try:
            path.write_bytes(candidate)
            self.refused()
        finally:
            path.write_bytes(original)
        self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(self.root)), 4)

    def test_extra_declared_or_auto_discovered_binary_refuses(self) -> None:
        path: Path = self.root / CNG_SOURCE_FILES[0]
        original: bytes = path.read_bytes()
        try:
            path.write_bytes(original + b'\n[[bin]]\nname = "extra"\npath = "src/bin/extra.rs"\n')
            self.refused()
        finally:
            path.write_bytes(original)
        source_dir: Path = self.root / "tools/crypto-cng-lifecycle/src/bin"
        extra: Path = source_dir / "extra.rs"
        extra.write_text("fn main() {}\n")
        self.refused()
        extra.unlink()
        nested: Path = source_dir / "extra"
        nested.mkdir()
        (nested / "main.rs").write_text("fn main() {}\n")
        self.refused()
        shutil.rmtree(nested)
        self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(self.root)), 4)

    def test_missing_redirected_oversized_and_incomplete_snapshot_refuse(self) -> None:
        name: str
        for name in CNG_SOURCE_FILES:
            path: Path = self.root / name
            payload: bytes = path.read_bytes()
            try:
                path.unlink()
                self.refused()
                path.symlink_to(ROOT / name)
                self.refused()
                path.unlink()
                path.write_bytes(b"x" * (STRICT.WINDOWS_CNG_ROLE_SOURCES[name] + 1))
                self.refused()
            finally:
                path.unlink(missing_ok=True)
                path.write_bytes(payload)
        source: dict[str, bytes] = {name: (self.root / name).read_bytes() for name in CNG_SOURCE_FILES}
        self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(
            self.root, source_snapshot=source)), 4)
        changed: dict = dict(source)
        del changed[CNG_SOURCE_FILES[-1]]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_cng_fixture_role_bindings(self.root, source_snapshot=changed)
        changed = dict(source)
        changed[CNG_SOURCE_FILES[1]] = bytearray(changed[CNG_SOURCE_FILES[1]])
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_cng_fixture_role_bindings(self.root, source_snapshot=changed)
        self.assertEqual(len(STRICT.windows_cng_fixture_role_bindings(self.root)), 4)


class AllocationObserverRoleTests(unittest.TestCase):
    """Check the diagnostic direct-rustc role without Cargo or native work."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(prefix="nevrotick-allocation-role-")
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        for name in ("policy/verification-manifest.toml", *ALLOCATION_SOURCE_FILES):
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory: dict = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def test_current_role_is_separate_and_pending(self) -> None:
        role: STRICT.WindowsAllocationObserverRole = STRICT.windows_allocation_observer_role(self.root)
        self.assertEqual(role.profiles, ("debug", "release", "verify-release"))
        self.assertEqual(role.target, "x86_64-pc-windows-msvc")
        self.assertEqual(role.activation_owner, "ordinary-user-supervisor")
        self.assertEqual(role.runtime_policy, "pending-complete-role-qualification")
        self.assertNotIn(role.role, STRICT.windows_release_role_bindings(ROOT))

    def test_generated_managed_roles_bind_separate_literal_sources(self) -> None:
        self.assertEqual(self.inventory["windows_allocation_managed_roles"]["host"]["role"],
                         "time-domain-allocation-powershell-host")
        roles: tuple[STRICT.WindowsAllocationManagedRole, STRICT.WindowsAllocationManagedRole] = (
            STRICT.windows_allocation_managed_roles(self.root))
        self.assertEqual(tuple(role.artifact for role in roles),
                         ("native-supervisor.ps1", "native-supervisor-adapter.dll"))
        self.assertEqual(roles[0].entry_scope, "literal-powershell-source-only")
        self.assertEqual(roles[1].entry_scope, "literal-csharp-source-only")
        self.assertEqual(roles[1].runtime_policy, "pending-emitted-dll-and-clr-qualification")
        self.assertEqual(roles[0].execution_host, "os-owned-WindowsPowerShell-native-hash-only")
        self.assertNotEqual(roles[0].role, roles[1].role)
        source: bytes = (self.root / "scripts/verify-time-domain-windows-allocation.py").read_bytes()
        supervisor: bytes
        adapter: bytes
        supervisor, adapter = STRICT.allocation_managed_source_bytes(source)
        self.assertIn(b"Add-Type -OutputAssembly $adapterPath", supervisor)
        self.assertIn(b"public static class NevroTickAllocationSupervisor", adapter)
        self.assertNotEqual(hashlib.sha256(supervisor).digest(), hashlib.sha256(adapter).digest())

    def test_managed_role_missing_changed_and_mismatched_producers_refuse(self) -> None:
        missing: dict = copy.deepcopy(self.inventory)
        del missing["windows_allocation_managed_roles"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_allocation_managed_roles(self.root, missing)
        for field, replacement in (("producer", "foreign::generate"),
                                   ("receiver", "foreign::load"),
                                   ("runtime_policy", "qualified-managed-runtime")):
            with self.subTest(field=field):
                changed: dict = copy.deepcopy(self.inventory)
                changed["windows_allocation_managed_roles"]["roles"][1][field] = replacement
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_allocation_managed_roles(self.root, changed)
        changed_host: dict = copy.deepcopy(self.inventory)
        changed_host["windows_allocation_managed_roles"]["host"]["artifact"] = "foreign.exe"
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_allocation_managed_roles(self.root, changed_host)
        snapshot: dict[str, bytes] = {name: (self.root / name).read_bytes()
                                       for name in ALLOCATION_SOURCE_FILES}
        runner: str = "scripts/verify-time-domain-windows-allocation.py"
        for original, replacement in ((b"Add-Type -Path $adapterPath", b"Add-Type -Path $otherPath"),
                                      (b"    Add-Type -Path $adapterPath\n",
                                       b"    # Add-Type -Path $adapterPath\n"),
                                      (b"    Add-Type -Path $adapterPath\n",
                                       b'    $inert = @"\n    Add-Type -Path $adapterPath\n"@\n'),
                                      (b"    Add-Type -Path $adapterPath\n",
                                       b"    $inert = @'\n    Add-Type -Path $adapterPath\n'@\n"),
                                      (b"supervisor.write_text(NATIVE_SUPERVISOR, encoding=\"utf-8\")",
                                       b"supervisor.write_text(other_source, encoding=\"utf-8\")"),
                                      (b'supervisor = directory / "native-supervisor.ps1"',
                                       b'supervisor = directory / "other-supervisor.ps1"'),
                                      (b'Path("/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe")',
                                       b'Path("/mnt/c/foreign.exe")')):
            with self.subTest(original=original):
                changed_source: dict[str, bytes] = dict(snapshot)
                self.assertIn(original, snapshot[runner])
                changed_source[runner] = snapshot[runner].replace(original, replacement, 1)
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_allocation_managed_roles(self.root, source_snapshot=changed_source)
        snapshot.pop(runner)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_allocation_managed_roles(self.root, source_snapshot=snapshot)

    def test_missing_foreign_and_false_qualification_refuse(self) -> None:
        changes: tuple[tuple[str, object], ...] = (
            ("role", "ui"), ("producer", "foreign::build"), ("receiver", "foreign::native"),
            ("profiles", ["release"]), ("subsystem", "gui"), ("target", "x86_64-unknown-linux-gnu"),
            ("activation_owner", "elevated"), ("runtime_policy", "qualified-native"),
            ("image_pattern", "*.exe"), ("symbols_pattern", "*.pdb"),
        )
        missing: dict = copy.deepcopy(self.inventory)
        del missing["windows_allocation_observer_role"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_allocation_observer_role(self.root, missing)
        for field, replacement in changes:
            with self.subTest(field=field):
                changed: dict = copy.deepcopy(self.inventory)
                changed["windows_allocation_observer_role"][field] = replacement
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_allocation_observer_role(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_allocation_observer_role"]["observed_native"] = True
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_allocation_observer_role(self.root, changed)

    def test_bounded_sources_and_snapshot_roster(self) -> None:
        snapshot: dict[str, bytes] = {name: (self.root / name).read_bytes() for name in ALLOCATION_SOURCE_FILES}
        self.assertEqual(STRICT.windows_allocation_observer_role(self.root, source_snapshot=snapshot).role,
                         "time-domain-allocation-observer")
        changed: dict[str, bytes] = dict(snapshot)
        changed.pop(ALLOCATION_SOURCE_FILES[-1])
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_allocation_observer_role(self.root, source_snapshot=changed)
        for name in ALLOCATION_SOURCE_FILES:
            path: Path = self.root / name
            original: bytes = path.read_bytes()
            try:
                path.unlink()
                path.symlink_to(ROOT / name)
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_allocation_observer_role(self.root)
            finally:
                path.unlink(missing_ok=True)
                path.write_bytes(original)


class EventResourceRoleTests(unittest.TestCase):
    """Bind one optional no-code lab image without emitting or loading it."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(prefix="nevrotick-event-role-")
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        for name in ("policy/verification-manifest.toml", *EVENT_RESOURCE_FILES):
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory: dict = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def test_current_optional_role_is_resource_only_and_default_provider_is_pending(self) -> None:
        role: STRICT.WindowsEventResourceRole = STRICT.windows_event_resource_role(self.root)
        self.assertEqual(role.artifact, "nevrotick-test-events.dll")
        self.assertEqual(role.image_class, "resource-only-dll")
        self.assertEqual(role.selection, "explicit-laboratory-profile-only")
        self.assertEqual(role.entry_scope, "unsigned-no-code-resource-source-only")
        self.assertEqual(role.runtime_policy, "pending-signed-installed-resource-qualification")
        source: dict = tomllib.loads((self.root / "metadata/product.toml").read_text())
        self.assertNotIn("event_provider", source.get("diagnostics", {}))
        self.assertEqual([row["owner"] for row in source["pending"]
                          if row["path"] == "diagnostics.provider"], ["W11-W08"])
        with self.assertRaises(AttributeError):
            role.image_class = "code-dll"

    def test_closed_role_refuses_missing_crossed_and_false_qualified_rows(self) -> None:
        missing: dict = copy.deepcopy(self.inventory)
        del missing["windows_event_resource_role"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_event_resource_role(self.root, missing)
        for field, replacement in (("role", "time-domain-allocation-adapter"),
                                   ("artifact", "native-supervisor-adapter.dll"),
                                   ("image_class", "code-bearing-dll"),
                                   ("producer", "foreign::build"),
                                   ("reader", "scripts/windows_pe.py::pe_image_declarations"),
                                   ("payload_consumer", "foreign::stage"),
                                   ("package_consumer", "foreign::package"),
                                   ("selection", "default-product"),
                                   ("runtime_policy", "enforced"),
                                   ("schema_version", True)):
            with self.subTest(field=field):
                changed: dict = copy.deepcopy(self.inventory)
                changed["windows_event_resource_role"][field] = replacement
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_event_resource_role(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        changed["windows_event_resource_role"]["cfg_enforced"] = True
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_event_resource_role(self.root, changed)

    def test_changed_producer_reader_optional_routes_and_provider_default_refuse(self) -> None:
        snapshot: dict[str, bytes] = {name: (self.root / name).read_bytes()
                                      for name in EVENT_RESOURCE_FILES}
        changes: tuple[tuple[str, bytes, bytes], ...] = (
            ("metadata/build_event_resource.py", b'"/noentry",', b'"/entry:foreign",'),
            ("metadata/build_event_resource.py", b'"/nodefaultlib",', b'"/defaultlib",'),
            ("metadata/build_event_resource.py",
             b'argv = [str(linker), *LINK_FLAGS, "/out:" + name, "service-events.res"]',
             b'argv = [str(linker), "/out:" + name, "service-events.res"]'),
            ("metadata/build_event_resource.py",
             b'argv = [str(linker), *LINK_FLAGS, "/out:" + name, "service-events.res"]',
             b'argv = [str(linker), *LINK_FLAGS, "/out:" + name, "service-events.res"]\n'
             b'        argv += ["/entry:foreign"]'),
            ("metadata/build_event_resource.py",
             b'_write_payload(staging, provider.package_resource_file, image)',
             b'_write_payload(staging, provider.package_resource_file, b"foreign")'),
            ("metadata/event_resource_pe.py", b'section = _pe_resource_section(data)',
             b'section = data'),
            ("metadata/event_resource_pe.py", b'section = _pe_resource_section(data)',
             b'return {}\n    section = _pe_resource_section(data)'),
            ("tools/windows-service-fixture/msix/prepare_payload.py",
             b'payload[EVENT_RESOURCE_FILE] = event_resource_image(*event_inputs, event_source)',
             b'payload[EVENT_RESOURCE_FILE] = b"foreign"'),
            ("tools/windows-service-fixture/msix/check_package.py",
             b'BASE_PAYLOAD | {EVENT_RESOURCE} if args.include_event_resource else BASE_PAYLOAD',
             b'BASE_PAYLOAD | {EVENT_RESOURCE}'),
            ("tools/windows-service-fixture/msix/check_package.py",
             b'BASE_PAYLOAD: set[str] = {MANIFEST, "Inert.exe", *SERVICES, *ASSETS}',
             b'BASE_PAYLOAD: set[str] = {MANIFEST, "Inert.exe", *SERVICES, *ASSETS, EVENT_RESOURCE}'),
            ("tools/windows-service-fixture/msix/check_package.py",
             b'args = cli.parse_args()',
             b'cli.set_defaults(include_event_resource=True)\n    args = cli.parse_args()'),
            ("metadata/product.toml", b'path = "diagnostics.provider"',
             b'path = "diagnostics.already_selected"'),
        )
        for name, before, after in changes:
            with self.subTest(name=name, before=before):
                self.assertEqual(snapshot[name].count(before), 1)
                changed: dict[str, bytes] = dict(snapshot)
                changed[name] = snapshot[name].replace(before, after, 1)
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_event_resource_role(self.root, source_snapshot=changed)
        selected: dict[str, bytes] = dict(snapshot)
        selected["metadata/product.toml"] += b'\n[diagnostics.event_provider]\nname = "foreign"\n'
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_event_resource_role(self.root, source_snapshot=selected)
        self.assertEqual(STRICT.windows_event_resource_role(self.root, source_snapshot=snapshot).role,
                         "lab-event-resource")

    def test_source_snapshot_requires_bounded_immutable_complete_files(self) -> None:
        snapshot: dict[str, bytes] = {name: (self.root / name).read_bytes()
                                      for name in EVENT_RESOURCE_FILES}
        missing: dict[str, bytes] = dict(snapshot)
        del missing[EVENT_RESOURCE_FILES[-1]]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_event_resource_role(self.root, source_snapshot=missing)
        for value in (bytearray(snapshot[EVENT_RESOURCE_FILES[0]]), b"x" * (64 * 1024 + 1)):
            changed: dict = dict(snapshot)
            changed[EVENT_RESOURCE_FILES[0]] = value
            with self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_event_resource_role(self.root, source_snapshot=changed)


class StandaloneRoleCustodyTests(unittest.TestCase):
    """Observe standalone admission, receipt identity and completion bookends."""

    ROLE_FILES: tuple[str, ...] = (
        "crates/nevrotick-ui/Cargo.toml", "crates/nevrotick-ui/src/main.rs",
        "crates/nevrotick-engine/Cargo.toml", "crates/nevrotick-engine/src/bin/nevrotick-observe.rs",
    )
    CNG_FILES: tuple[str, ...] = CNG_SOURCE_FILES
    SERVICE_LIBTEST_FILES: tuple[str, ...] = SERVICE_LIBTEST_FILES
    MSIX_INERT_FILES: tuple[str, ...] = MSIX_INERT_FILES
    PRESTART_IDENTITY_FILES: tuple[str, ...] = PRESTART_IDENTITY_FILES
    ENGINE_FILES: tuple[str, ...] = ENGINE_HELPER_FILES
    ALLOCATION_FILES: tuple[str, ...] = ALLOCATION_SOURCE_FILES
    EVENT_RESOURCE_FILES: tuple[str, ...] = EVENT_RESOURCE_FILES

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(prefix="nevrotick-standalone-role-")
        self.addCleanup(temporary.cleanup)
        private: Path = Path(temporary.name)
        self.root: Path = private / "source"
        self.receipt: Path = private / "receipt.json"
        name: str
        for name in (*STRICT.CONFIG_FILES, *self.ROLE_FILES, *self.CNG_FILES,
                     *self.SERVICE_LIBTEST_FILES, *self.MSIX_INERT_FILES,
                     *self.PRESTART_IDENTITY_FILES,
                     *self.ENGINE_FILES,
                     *ENGINE_SELECTED_FILES,
                     *self.ALLOCATION_FILES, *EVENT_RESOURCE_FILES,
                     ".cargo/config.toml", "rust-toolchain.toml",
                     "policy/tool-manifest.json", "scripts/check-strict.py", "scripts/check-environment.py"):
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)

    def invoke(self, inspection: Callable[[Path], dict] | None = None) -> tuple[int, dict]:
        with (patch.object(STRICT, "ROOT", self.root),
              patch.object(STRICT.ENV, "inspect", side_effect=inspection, return_value={}),
              patch.object(STRICT, "admit_extensions", return_value={}),
              redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO())):
            status: int = STRICT.main(["--json", str(self.receipt)])
        return status, json.loads(self.receipt.read_text())

    def test_healthy_standalone_receipt_binds_every_role_source(self) -> None:
        expected: dict[str, str] = {name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
                                    for name in self.ROLE_FILES}
        cng_expected: dict[str, str] = {name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
                                        for name in self.CNG_FILES}
        service_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.SERVICE_LIBTEST_FILES}
        inert_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.MSIX_INERT_FILES}
        prestart_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.PRESTART_IDENTITY_FILES}
        engine_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.ENGINE_FILES}
        allocation_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.ALLOCATION_FILES}
        event_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.EVENT_RESOURCE_FILES}
        status: int
        report: dict
        status, report = self.invoke()
        self.assertEqual(status, 0)
        self.assertEqual(report["role_source_sha256"], expected)
        self.assertEqual(report["cng_role_source_sha256"], cng_expected)
        self.assertEqual(report["service_libtest_source_sha256"], service_expected)
        self.assertEqual(report["msix_inert_source_sha256"], inert_expected)
        self.assertEqual(report["prestart_identity_source_sha256"], prestart_expected)
        self.assertEqual(report["engine_helper_source_sha256"], engine_expected)
        self.assertEqual(report["allocation_role_source_sha256"], allocation_expected)
        self.assertEqual(report["event_resource_role_source_sha256"], event_expected)
        producer_text: str = (self.root / "scripts/verify-time-domain-windows-allocation.py").read_text()
        literal: str = producer_text.split("NATIVE_SUPERVISOR = r'''", 1)[1].split("'''", 1)[0]
        csharp: str = literal.split("-TypeDefinition @'\n", 1)[1].split("\n'@\n", 1)[0]
        self.assertEqual(report["allocation_managed_source_sha256"], {
            "native-supervisor.ps1": hashlib.sha256(literal.encode("utf-8")).hexdigest(),
            "native-supervisor-adapter.dll::csharp-source": hashlib.sha256(csharp.encode("utf-8")).hexdigest(),
        })
        self.assertFalse(set(expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(cng_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(service_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(inert_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(prestart_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(engine_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(event_expected) & set(STRICT.CONFIG_FILES))

    def test_each_post_admission_edit_refuses_and_restored_sources_work(self) -> None:
        name: str
        for name in (*self.ROLE_FILES, *self.CNG_FILES, *self.SERVICE_LIBTEST_FILES,
                     *self.MSIX_INERT_FILES, *self.PRESTART_IDENTITY_FILES,
                     *self.ENGINE_FILES, *self.ALLOCATION_FILES,
                     *self.EVENT_RESOURCE_FILES):
            path: Path = self.root / name
            original: bytes = path.read_bytes()

            def edit(_root: Path) -> dict:
                self.assertEqual(_root, self.root)
                path.write_bytes(b"changed after role admission")
                return {}

            try:
                status: int
                report: dict
                status, report = self.invoke(edit)
                self.assertEqual(status, 1, name)
                self.assertEqual(report["status"], "incomplete")
                self.assertIn("source", report["error"])
            finally:
                path.write_bytes(original)
            status, report = self.invoke()
            self.assertEqual((status, report["status"]), (0, "passed"))


    def test_validation_uses_captured_bytes_and_completion_refuses_later_live_change(self) -> None:
        original_reader: Callable[..., bytes] = STRICT._windows_role_source_bytes
        manifest: Path = self.root / self.ROLE_FILES[0]
        original: bytes = manifest.read_bytes()
        inspection_calls: list[Path] = []
        changed: bool = False

        def capture(root: Path, name: str, *, maximum: int) -> bytes:
            nonlocal changed
            payload: bytes = original_reader(root, name, maximum=maximum)
            if name == self.ROLE_FILES[-1] and not changed:
                manifest.write_bytes(b"invalid Cargo TOML after capture")
                changed = True
            return payload

        def inspect(root: Path) -> dict:
            inspection_calls.append(root)
            return {}

        try:
            with patch.object(STRICT, "_windows_role_source_bytes", side_effect=capture):
                status: int
                report: dict
                status, report = self.invoke(inspect)
            self.assertTrue(changed)
            self.assertEqual(inspection_calls, [self.root])
            self.assertEqual(status, 1)
            self.assertIn("role source", report["error"])
            self.assertEqual(report["role_source_sha256"][self.ROLE_FILES[0]],
                             hashlib.sha256(original).hexdigest())
        finally:
            manifest.write_bytes(original)
        status, report = self.invoke()
        self.assertEqual((status, report["status"]), (0, "passed"))

    def test_cng_validation_uses_capture_and_rejects_a_later_live_change(self) -> None:
        original_reader: Callable[..., bytes] = STRICT._windows_role_source_bytes
        manifest: Path = self.root / self.CNG_FILES[0]
        original: bytes = manifest.read_bytes()
        inspection_calls: list[Path] = []
        changed: bool = False

        def capture(root: Path, name: str, *, maximum: int) -> bytes:
            nonlocal changed
            payload: bytes = original_reader(root, name, maximum=maximum)
            if name == self.CNG_FILES[-1] and not changed:
                manifest.write_bytes(b"invalid Cargo TOML after capture")
                changed = True
            return payload

        def inspect(root: Path) -> dict:
            inspection_calls.append(root)
            return {}

        try:
            with patch.object(STRICT, "_windows_role_source_bytes", side_effect=capture):
                status: int
                report: dict
                status, report = self.invoke(inspect)
            self.assertTrue(changed)
            self.assertEqual(inspection_calls, [self.root])
            self.assertEqual(status, 1)
            self.assertIn("CNG role source", report["error"])
            self.assertEqual(report["cng_role_source_sha256"][self.CNG_FILES[0]],
                             hashlib.sha256(original).hexdigest())
        finally:
            manifest.write_bytes(original)
        status, report = self.invoke()
        self.assertEqual((status, report["status"]), (0, "passed"))

    def test_cng_refusal_precedes_tool_inspection_and_restores_cleanly(self) -> None:
        manifest: Path = self.root / self.CNG_FILES[0]
        original: bytes = manifest.read_bytes()
        inspection_calls: list[Path] = []

        def inspect(root: Path) -> dict:
            inspection_calls.append(root)
            return {}

        try:
            manifest.write_bytes(original.replace(
                b'init-probe = ["rustls-cng-crypto/fixture-init-probe"]', b'init-probe = []', 1))
            status: int
            report: dict
            status, report = self.invoke(inspect)
            self.assertEqual(status, 1)
            self.assertEqual(report["status"], "incomplete")
            self.assertIn("feature forwarding", report["error"])
            self.assertEqual(inspection_calls, [])
        finally:
            manifest.write_bytes(original)
        status, report = self.invoke()
        self.assertEqual((status, report["status"]), (0, "passed"))

    def test_event_resource_source_change_after_snapshot_refuses_standalone_success(self) -> None:
        source: Path = self.root / EVENT_RESOURCE_FILES[0]
        original: bytes = source.read_bytes()
        inspected: list[Path] = []

        def edit(root: Path) -> dict:
            inspected.append(root)
            source.write_bytes(original + b"\n# changed after source admission\n")
            return {}

        try:
            status: int
            report: dict
            status, report = self.invoke(edit)
            self.assertEqual(inspected, [self.root])
            self.assertEqual(status, 1)
            self.assertIn("Event resource role source", report["error"])
        finally:
            source.write_bytes(original)
        status, report = self.invoke()
        self.assertEqual((status, report["status"]), (0, "passed"))

    def test_event_resource_default_on_refuses_before_tool_inspection(self) -> None:
        source: Path = self.root / "tools/windows-service-fixture/msix/check_package.py"
        original: bytes = source.read_bytes()
        inspected: list[Path] = []

        def inspect(root: Path) -> dict:
            inspected.append(root)
            return {}

        try:
            self.assertEqual(original.count(b"args = cli.parse_args()"), 1)
            source.write_bytes(original.replace(b"args = cli.parse_args()",
                                                b"cli.set_defaults(include_event_resource=True)\n"
                                                b"    args = cli.parse_args()", 1))
            with self.assertRaisesRegex(STRICT.ENV.Incomplete, "optional payload or package route"):
                STRICT.windows_event_resource_role(self.root)
            status: int
            report: dict
            status, report = self.invoke(inspect)
            self.assertEqual(status, 1)
            self.assertIn("MSIX Inert role differs from its closed source binding", report["error"])
            self.assertEqual(inspected, [])
        finally:
            source.write_bytes(original)
        status, report = self.invoke()
        self.assertEqual((status, report["status"]), (0, "passed"))

    def test_new_auto_discovered_bin_after_admission_refuses_completion(self) -> None:
        extra: Path = self.root / "tools/crypto-cng-lifecycle/src/bin/extra.rs"

        def inspect(root: Path) -> dict:
            self.assertEqual(root, self.root)
            extra.write_text("fn main() {}\n")
            return {}

        try:
            status: int
            report: dict
            status, report = self.invoke(inspect)
            self.assertEqual(status, 1)
            self.assertIn("auto-discovered binary roster", report["error"])
        finally:
            extra.unlink(missing_ok=True)
        status, report = self.invoke()
        self.assertEqual((status, report["status"]), (0, "passed"))

    def test_supplied_role_snapshots_require_the_complete_bounded_immutable_roster(self) -> None:
        source: dict[str, bytes] = {name: (self.root / name).read_bytes() for name in self.ROLE_FILES}
        self.assertEqual(set(STRICT.windows_release_role_bindings(self.root, source_snapshot=source)),
                         {"ui", "observer"})
        changed: dict = dict(source)
        del changed[self.ROLE_FILES[-1]]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_release_role_bindings(self.root, source_snapshot=changed)
        value: object
        for value in (bytearray(source[self.ROLE_FILES[1]]), None, b"x" * (512 * 1024 + 1)):
            changed = dict(source)
            changed[self.ROLE_FILES[1]] = value
            with self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_release_role_bindings(self.root, source_snapshot=changed)


if __name__ == "__main__":
    unittest.main()
