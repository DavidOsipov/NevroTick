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
PRESTART_COMPILER_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_PRESTART_COMPILER_SOURCES)
MSIX_INERT_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_MSIX_INERT_SOURCES)
PRESTART_IDENTITY_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_PRESTART_IDENTITY_SOURCES)
PRESTART_DEPLOYMENT_OWNER_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES)
PRESTART_GUARDIAN_FILES: tuple[str, ...] = tuple(STRICT.WINDOWS_PRESTART_GUARDIAN_SOURCES)
PRESTART_WATCHDOG_RELAY_FILES: tuple[str, ...] = (
    "tools/windows-service-fixture/msix/prestart_actor_token.cs",
    "tools/windows-service-fixture/msix/prestart_archive_facts.cs",
    "tools/windows-service-fixture/msix/prestart_observer_child.cs",
    "tools/windows-service-fixture/msix/prestart_scm_window.cs",
    "tools/windows-service-fixture/msix/prestart_deployment_job.cs",
    "tools/windows-service-fixture/msix/prestart_deployment_guardian.ps1",
    "tools/windows-service-fixture/msix/prestart_deployment_watchdog.cs",
    "tools/windows-service-fixture/msix/prestart_deployment_relay.psm1",
    "tools/windows-service-fixture/msix/prestart_deployment_activation.psm1",
    "tools/windows-service-fixture/msix/test_prestart_mapped_deployment.ps1",
    "tools/windows-service-fixture/msix/prestart_watchdog_build.py",
)
PRESTART_OBSERVER_FIXTURE_FILES: tuple[str, ...] = tuple(
    STRICT.WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES)


class WindowsReleaseRoleTests(unittest.TestCase):
    """Challenge the admission table and actual source checkout independently."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(prefix="nevrotick-release-roles-")
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        name: str
        for name in (*SOURCE_FILES, *CNG_SOURCE_FILES, *ALLOCATION_SOURCE_FILES,
                     *EVENT_RESOURCE_FILES, *ENGINE_HELPER_FILES, *ENGINE_SELECTED_FILES,
                     *SERVICE_LIBTEST_FILES, *PRESTART_COMPILER_FILES,
                     *MSIX_INERT_FILES, *PRESTART_IDENTITY_FILES,
                     *PRESTART_DEPLOYMENT_OWNER_FILES, *PRESTART_GUARDIAN_FILES,
                     *PRESTART_WATCHDOG_RELAY_FILES, *PRESTART_OBSERVER_FIXTURE_FILES):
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

    def test_engine_watch_profiles_require_the_checked_ordinary_actor(self) -> None:
        """Missing provenance or a different verifier cannot identify the isolated supervisor."""
        actor: str = "tools/windows-service-fixture/msix/prestart_actor_token.cs"
        path: Path = self.root / actor
        original: bytes = path.read_bytes()
        role: str
        for role in ("engine-supervisor-script", "engine-supervisor-adapter"):
            changed: dict = copy.deepcopy(self.inventory)
            row: dict = next(item for item in changed["windows_engine_selected_roles"]["roles"]
                             if item["role"] == role)
            row["module_build_inputs_to_reconcile"].remove(actor)
            with self.subTest(role=role), self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_engine_selected_roles(self.root, changed)
        path.write_bytes(original + b"\n")
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "ordinary-user"):
            STRICT.windows_engine_selected_roles(self.root)
        path.write_bytes(original)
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


class WindowsPrestartCompilerRoleTests(unittest.TestCase):
    """Keep the first-helper compiler image distinct from SCM service roles."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-prestart-compiler-role-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in ("policy/verification-manifest.toml", *PRESTART_COMPILER_FILES,
                     "tools/windows-service-fixture/src/bin/engine.rs",
                     "tools/windows-service-fixture/src/bin/broker.rs"):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def test_healthy_source_role_is_diagnostic_and_pending(self) -> None:
        bound = STRICT.windows_prestart_compiler_role_bindings(self.root)
        self.assertEqual(set(bound), {"prestart-compiler-owner"})
        role = bound["prestart-compiler-owner"]
        self.assertEqual(role.artifact, "prestart-compiler-owner.exe")
        self.assertEqual(role.entry_source,
                         "tools/windows-service-fixture/src/bin/prestart_compiler_owner.rs")
        self.assertEqual(role.activation_owner, "ordinary-user-sandbox-controller")
        self.assertEqual(role.preentry_owner, "scripts/cross-link-service-fixture.py:run/prestart-link")
        self.assertEqual(role.runtime_policy, "pending-complete-role-qualification")
        self.assertEqual(set(STRICT.windows_lab_service_role_bindings(self.root)),
                         {"lab-engine", "lab-broker"})

    def test_wrong_roster_claim_and_target_refuse(self) -> None:
        for field, value in (("role", "lab-engine"), ("artifact", "nevrotick-lab-s02-engine.exe"),
                             ("activation_owner", "SCM-laboratory-controller"),
                             ("preentry_owner", "toolchain"),
                             ("runtime_policy", "enforced"), ("schema_version", True)):
            with self.subTest(field=field):
                changed = copy.deepcopy(self.inventory)
                section = changed["windows_prestart_compiler_role"]
                if field == "schema_version":
                    section[field] = value
                else:
                    section["roles"][0][field] = value
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_prestart_compiler_role_bindings(self.root, changed)
        changed = copy.deepcopy(self.inventory)
        del changed["windows_prestart_compiler_role"]
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_compiler_role_bindings(self.root, changed)
        manifest = self.root / "tools/windows-service-fixture/Cargo.toml"
        original = manifest.read_text()
        manifest.write_text(original.replace('name = "prestart-compiler-owner"',
                                             'name = "substituted-owner"', 1))
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_compiler_role_bindings(self.root)

    def test_source_snapshot_requires_complete_exact_bytes(self) -> None:
        snapshot = {name: (self.root / name).read_bytes() for name in PRESTART_COMPILER_FILES}
        self.assertEqual(set(STRICT.windows_prestart_compiler_role_bindings(
            self.root, source_snapshot=snapshot)), {"prestart-compiler-owner"})
        source = "tools/windows-service-fixture/src/bin/prestart_compiler_owner.rs"
        for changed in ({source: snapshot[source]},
                        {**snapshot, source: bytearray(snapshot[source])},
                        {**snapshot, source: b"x" * (128 * 1024 + 1)}):
            with self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_prestart_compiler_role_bindings(self.root, source_snapshot=changed)
        (self.root / source).unlink()
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_compiler_role_bindings(self.root)


class WindowsServiceLibtestRoleTests(unittest.TestCase):
    """Challenge the separate Cargo library-test image and strict consumer."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-service-libtest-role-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in (*SOURCE_FILES, *CNG_SOURCE_FILES, *ALLOCATION_SOURCE_FILES,
                     *EVENT_RESOURCE_FILES, *ENGINE_HELPER_FILES, *ENGINE_SELECTED_FILES,
                     *MSIX_INERT_FILES, *PRESTART_IDENTITY_FILES, *PRESTART_DEPLOYMENT_OWNER_FILES,
                     *PRESTART_GUARDIAN_FILES, *PRESTART_WATCHDOG_RELAY_FILES,
                     *PRESTART_OBSERVER_FIXTURE_FILES,
                     *PRESTART_COMPILER_FILES,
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
        self.assertIn("warning-fatal", role.build_recipe_state)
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
            ("build_recipe_state", "wsl-static-feasibility-warning-exception-final-build-pending"),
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
             b'parser.add_argument("--inert-receipt-sha256", required=True,',
             b'parser.add_argument("--inert-receipt-sha256", required=False,'),
            ("tools/windows-service-fixture/msix/prepare_payload.py",
             b'payload["Inert.exe"] = inert_image(args.inert.absolute(), '
             b'args.inert_receipt_sha256, args.inert_sha256)',
             b'payload["Inert.exe"] = read_bound(args.inert.absolute(), 64 * 1024, args.inert_sha256)'),
            ("tools/windows-service-fixture/msix/prepare_payload.py",
             b'payload["Inert.exe"] = inert_image(args.inert.absolute(), '
             b'args.inert_receipt_sha256, args.inert_sha256)',
             b'payload["Inert.exe"] = inert_image(args.inert.absolute(), '
             b'args.inert_receipt_sha256, args.inert_sha256)\n'
             b'        payload["Inert.exe"] = b"substituted after pinned read"'),
            ("tools/windows-service-fixture/msix/prepare_payload.py",
             b'payload["Inert.exe"] = inert_image(args.inert.absolute(), '
             b'args.inert_receipt_sha256, args.inert_sha256)',
             b'payload["Inert.exe"] = inert_image(args.inert.absolute(), '
             b'"0" * 64, args.inert_sha256)'),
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


class WindowsPrestartDeploymentOwnerRoleTests(unittest.TestCase):
    """Bind candidate host sources without claiming a concrete guest owner."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-prestart-owner-role-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in ("policy/verification-manifest.toml", *PRESTART_DEPLOYMENT_OWNER_FILES):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def test_healthy_test_composed_host_sources_keep_guest_pending(self) -> None:
        role = STRICT.windows_prestart_deployment_owner_role(self.root)
        self.assertEqual(role.role, "lab-prestart-deployment-owner-entry")
        self.assertEqual(role.image_class, "rendered-powershell-script-source")
        self.assertEqual(role.intended_entry_name, "prestart_deployment_owner.ps1")
        self.assertEqual(role.renderer_source, PRESTART_DEPLOYMENT_OWNER_FILES[0])
        self.assertEqual(role.template_source, PRESTART_DEPLOYMENT_OWNER_FILES[1])
        self.assertEqual(role.mapped_attempt_source, PRESTART_DEPLOYMENT_OWNER_FILES[2])
        self.assertEqual(role.activation_publisher_source, PRESTART_DEPLOYMENT_OWNER_FILES[3])
        self.assertEqual(role.declared_session_module, "prestart_deployment_session.psm1")
        self.assertEqual(role.session_module_source, "tools/windows-service-fixture/msix/prestart_deployment_session.psm1")
        self.assertEqual(role.child_module_source, "tools/windows-service-fixture/msix/prestart_child.psm1")
        self.assertEqual(role.helper_recipe_source, "tools/windows-service-fixture/msix/prestart_helper_build.py")
        self.assertEqual(tuple(getattr(role, field) for field in (
            "helper_actor_source", "helper_observer_source", "helper_archive_source",
            "helper_scm_source")), PRESTART_DEPLOYMENT_OWNER_FILES[7:11])
        self.assertEqual(role.helper_build_state, "fixed-command-plan-and-output-admission-source-only")
        self.assertIn("test-composed-host-attempt", role.guest_activation_state)
        self.assertIn("session-child-source-bound", role.downstream_module_state)
        self.assertIn("helper-emission", role.downstream_module_state)
        self.assertIn("helper-source-to-dll", role.required_evidence)
        self.assertEqual(role.observed_evidence, "source-attribution-only")
        self.assertIn("guest-receiver", role.required_evidence)
        self.assertIn("rendered-staged-bytes", role.required_evidence)
        self.assertFalse(hasattr(role, "host_image"))
        with self.assertRaises(AttributeError):
            role.intended_entry_name = "other.ps1"

    def test_omitted_crossed_wrong_type_and_false_qualification_refuse(self) -> None:
        for field, replacement in (
            ("renderer_source", PRESTART_DEPLOYMENT_OWNER_FILES[1]),
            ("template_source", PRESTART_DEPLOYMENT_OWNER_FILES[0]),
            ("activation_publisher_source", PRESTART_DEPLOYMENT_OWNER_FILES[2]),
            ("mapped_attempt_source", PRESTART_DEPLOYMENT_OWNER_FILES[3]),
            ("declared_session_module", "other.psm1"),
            ("session_module_source", PRESTART_DEPLOYMENT_OWNER_FILES[5]),
            ("child_module_source", PRESTART_DEPLOYMENT_OWNER_FILES[4]),
            ("helper_recipe_source", PRESTART_DEPLOYMENT_OWNER_FILES[7]),
            ("helper_actor_source", PRESTART_DEPLOYMENT_OWNER_FILES[8]),
            ("helper_observer_source", PRESTART_DEPLOYMENT_OWNER_FILES[7]),
            ("helper_archive_source", PRESTART_DEPLOYMENT_OWNER_FILES[10]),
            ("helper_scm_source", PRESTART_DEPLOYMENT_OWNER_FILES[9]),
            ("helper_build_state", "helper-dll-native-qualified"),
            ("guest_activation_state", "installed-activation-qualified"),
            ("downstream_module_state", "module-closure-qualified"),
            ("intended_entry_name", "other.ps1"), ("host_image", "pwsh.exe"),
            ("source_state", "product"), ("observed_evidence", "native-qualified"),
            ("required_evidence", "passed"), ("schema_version", True),
            ("schema_version", 1.0), ("unknown", "allowed"),
        ):
            with self.subTest(field=field):
                changed = copy.deepcopy(self.inventory)
                changed["windows_prestart_deployment_owner_role"][field] = replacement
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.windows_prestart_deployment_owner_role(self.root, changed)
        for replacement in (None, self.inventory["windows_prestart_identity_role"]):
            changed = copy.deepcopy(self.inventory)
            if replacement is None:
                del changed["windows_prestart_deployment_owner_role"]
            else:
                changed["windows_prestart_deployment_owner_role"] = replacement
            with self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_prestart_deployment_owner_role(self.root, changed)

    def test_snapshot_digest_and_post_snapshot_drift_refuse(self) -> None:
        snapshot = {name: (self.root / name).read_bytes() for name in PRESTART_DEPLOYMENT_OWNER_FILES}
        self.assertEqual(STRICT.windows_prestart_deployment_owner_role(
            self.root, source_snapshot=snapshot).role, "lab-prestart-deployment-owner-entry")
        for changed in (
            {PRESTART_DEPLOYMENT_OWNER_FILES[0]: snapshot[PRESTART_DEPLOYMENT_OWNER_FILES[0]]},
            {**snapshot, PRESTART_DEPLOYMENT_OWNER_FILES[0]: bytearray(snapshot[PRESTART_DEPLOYMENT_OWNER_FILES[0]])},
            {**snapshot, PRESTART_DEPLOYMENT_OWNER_FILES[1]: b"x" * (32 * 1024 + 1)},
        ):
            with self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_prestart_deployment_owner_role(self.root, source_snapshot=changed)
        changed_inventory = copy.deepcopy(self.inventory)
        changed_inventory["windows_prestart_deployment_owner_role"]["source_sha256"][0]["sha256"] = "0" * 64
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_deployment_owner_role(self.root, changed_inventory)
        name = PRESTART_DEPLOYMENT_OWNER_FILES[-1]
        (self.root / name).write_bytes(snapshot[name] + b"\n# changed after capture\n")
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_deployment_owner_role(self.root, source_snapshot=snapshot)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_deployment_owner_role(self.root)

    def test_repinned_selected_route_changes_refuse(self) -> None:
        base = "tools/windows-service-fixture/msix/"
        variants = (
            (base + "prestart_deployment_owner.py", b'entry: bytes = b"".join(block if line == _BINDINGS else line for line in lines)',
             b'entry: bytes = b"".join(lines)'),
            (base + "prestart_deployment_owner.py",
             b"expected_payload_sha256=inputs.expected_payload_sha256, full_prestart=True,",
             b"expected_payload_sha256=inputs.expected_payload_sha256, full_prestart=False,"),
            (base + "prestart_deployment_owner.ps1.in", b"$null = Import-Module -Name $sessionPath -DisableNameChecking",
             b"$null = Import-Module -Name 'other.psm1' -DisableNameChecking"),
            (base + "prestart_mapped_deployment.py",
             b"publish_deployment_activation(self._in, entry, deadline, retirement_deadline)",
             b"publish_deployment_activation(self._out, entry, deadline, retirement_deadline)"),
            (base + "prestart_mapped_deployment.py", b"class MappedRelayGuest(Protocol):",
             b"class MappedRelayGuest:",),
            (base + "prestart_deployment_activation.py", b"stream.write(entry.contents)", b"stream.write(b'other')"),
            (base + "prestart_deployment_session.psm1",
             b"Import-Module (Join-Path $PSScriptRoot 'prestart_child.psm1')",
             b"Import-Module (Join-Path $PSScriptRoot 'other.psm1')"),
            (base + "prestart_deployment_session.psm1",
             b"-Path ([IO.Path]::Combine($PSScriptRoot, 'prestart_deployment_helpers.dll'))",
             b"-Path ([IO.Path]::Combine($PSScriptRoot, 'other.dll'))"),
            (base + "prestart_child.psm1",
             b"$script:PrestartDeploymentAssemblyName = 'prestart_deployment_helpers'",
             b"$script:PrestartDeploymentAssemblyName = 'other'"),
            (base + "prestart_child.psm1",
             b"[Reflection.Assembly]$assembly = [Reflection.Assembly]::Load($bytes)",
             b"[Reflection.Assembly]$assembly = [Reflection.Assembly]::LoadFile($Path)"),
            (base + "prestart_helper_build.py",
             b'"/warnaserror+", "/debug-", "/nostdlib+",',
             b'"/warnaserror-", "/debug-", "/nostdlib+",'),
            (base + "prestart_helper_build.py",
             b'"mscorlib.dll", "System.dll", "System.Core.dll", "System.Security.dll",',
             b'"mscorlib.dll", "System.Net.dll", "System.Core.dll", "System.Security.dll",'),
            (base + "prestart_helper_build.py",
             b'def admit_output(output_directory: Path, expected: FilePin) -> bytes:',
             b'def admit_unchecked_output(output_directory: Path, expected: FilePin) -> bytes:'),
            (base + "prestart_helper_build.py",
             b'"prestart_actor_token.cs",\n        "'
             b'b36ac697c3959c957361feff7779860abd3c7d7b67c85f30fc496145e33da4b1"',
             b'"prestart_actor_token.cs",\n        "'
             b'0000000000000000000000000000000000000000000000000000000000000000"'),
            (base + "prestart_actor_token.cs", b"public sealed class PrestartActor : IDisposable",
             b"public class PrestartActor : IDisposable"),
            (base + "prestart_observer_child.cs", b"public sealed partial class PrestartObserverChild : IDisposable",
             b"public partial class PrestartObserverChild : IDisposable"),
            (base + "prestart_archive_facts.cs", b"public sealed class PrestartArchiveFacts",
             b"public class PrestartArchiveFacts"),
            (base + "prestart_scm_window.cs", b"public sealed class PrestartScmWindow : IDisposable",
             b"public class PrestartScmWindow : IDisposable"),
        )
        for name, before, after in variants:
            with self.subTest(name=name):
                path = self.root / name
                original = path.read_bytes()
                self.assertEqual(original.count(before), 1)
                candidate = original.replace(before, after, 1)
                path.write_bytes(candidate)
                changed = copy.deepcopy(self.inventory)
                for item in changed["windows_prestart_deployment_owner_role"]["source_sha256"]:
                    if item["path"] == name:
                        item["sha256"] = hashlib.sha256(candidate).hexdigest()
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "selected host source"):
                    STRICT.windows_prestart_deployment_owner_role(self.root, changed)
                path.write_bytes(original)
        self.assertEqual(STRICT.windows_prestart_deployment_owner_role(self.root).role,
                         "lab-prestart-deployment-owner-entry")


class WindowsPrestartGuardianRoleTests(unittest.TestCase):
    """Bind the five-input in-memory route without awarding CLR or native credit."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-prestart-guardian-role-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in ("policy/verification-manifest.toml", *PRESTART_GUARDIAN_FILES):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory = tomllib.loads((self.root / "policy/verification-manifest.toml").read_text())

    def test_healthy_roster_is_distinct_and_source_only(self) -> None:
        self.assertEqual(PRESTART_GUARDIAN_FILES, (
            "tools/windows-service-fixture/msix/prestart_actor_token.cs",
            "tools/windows-service-fixture/msix/prestart_archive_facts.cs",
            "tools/windows-service-fixture/msix/prestart_observer_child.cs",
            "tools/windows-service-fixture/msix/prestart_scm_window.cs",
            "tools/windows-service-fixture/msix/prestart_deployment_job.cs",
            "tools/windows-service-fixture/msix/prestart_deployment_guardian.ps1",
        ))
        role = STRICT.windows_prestart_guardian_role(self.root)
        self.assertEqual(role.role, "lab-prestart-guardian-add-type")
        self.assertEqual(role.image_class, "powershell-hosted-in-memory-clr-source")
        self.assertEqual(role.job_source, PRESTART_GUARDIAN_FILES[4])
        self.assertEqual(role.guardian_script_source, PRESTART_GUARDIAN_FILES[5])
        self.assertEqual(role.assembly_state, "in-memory-add-type-no-outputassembly-source-only")
        self.assertIn("test-composed", role.launch_state)
        self.assertEqual(role.observed_evidence, "source-attribution-only")
        self.assertIn("loaded-modules", role.required_evidence)
        with self.assertRaises(AttributeError):
            role.observed_evidence = "native-qualified"

    def test_omitted_crossed_and_false_native_manifest_refuse(self) -> None:
        for field, replacement in (
            ("job_source", PRESTART_GUARDIAN_FILES[3]),
            ("guardian_script_source", PRESTART_GUARDIAN_FILES[4]),
            ("host_image", "pwsh.exe"),
            ("assembly_state", "precompiled-dll-qualified"),
            ("observed_evidence", "native-qualified"),
            ("required_evidence", "passed"),
            ("schema_version", True),
            ("unknown", "allowed"),
        ):
            with self.subTest(field=field):
                changed = copy.deepcopy(self.inventory)
                changed["windows_prestart_guardian_role"][field] = replacement
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "guardian role differs"):
                    STRICT.windows_prestart_guardian_role(self.root, changed)
        for operation in ("omit-role", "omit-job-pin", "cross-job-pin"):
            with self.subTest(operation=operation):
                changed = copy.deepcopy(self.inventory)
                if operation == "omit-role":
                    del changed["windows_prestart_guardian_role"]
                elif operation == "omit-job-pin":
                    changed["windows_prestart_guardian_role"]["source_sha256"].pop(4)
                else:
                    changed["windows_prestart_guardian_role"]["source_sha256"][4]["path"] = PRESTART_GUARDIAN_FILES[3]
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "guardian role differs"):
                    STRICT.windows_prestart_guardian_role(self.root, changed)

    def test_repinned_guardian_and_job_route_changes_refuse(self) -> None:
        guardian = PRESTART_GUARDIAN_FILES[5]
        job = PRESTART_GUARDIAN_FILES[4]
        variants = (
            (guardian, b"'prestart_scm_window.cs', 'prestart_deployment_job.cs')",
             b"'prestart_scm_window.cs')"),
            (guardian, b"'prestart_scm_window.cs', 'prestart_deployment_job.cs')",
             b"'prestart_deployment_job.cs', 'prestart_scm_window.cs')"),
            (guardian, b"    Add-Type -LiteralPath $sources -ReferencedAssemblies",
             b"    $sources = @()\n    Add-Type -LiteralPath $sources -ReferencedAssemblies"),
            (guardian, b"    [string[]]$sources =",
             b"    Set-Variable -Name names -Value @('other.cs')\n    [string[]]$sources ="),
            (guardian, b"-WarningAction Stop\n", b"-WarningAction Stop -OutputAssembly 'wrong.dll'\n"),
            (guardian, b"[NevroTick.PrestartObserverChild]::RunDeploymentOwnerJob(",
             b"[NevroTick.PrestartObserverChild]::RunDeploymentOtherJob("),
            (job, b"public static DeploymentJobReport RunDeploymentOwnerJob(",
             b"public static DeploymentJobReport RunDeploymentOtherJob("),
            (job, b'private const string DeploymentGuardianName = "prestart_deployment_guardian.ps1";',
             b'private const string DeploymentGuardianName = "other.ps1";'),
        )
        for name, before, after in variants:
            with self.subTest(name=name, before=before):
                path = self.root / name
                original = path.read_bytes()
                self.assertEqual(original.count(before), 1)
                candidate = original.replace(before, after, 1)
                path.write_bytes(candidate)
                changed = copy.deepcopy(self.inventory)
                for pin in changed["windows_prestart_guardian_role"]["source_sha256"]:
                    if pin["path"] == name:
                        pin["sha256"] = hashlib.sha256(candidate).hexdigest()
                try:
                    with self.assertRaisesRegex(STRICT.ENV.Incomplete, "guardian (Add-Type roster|selected source route)"):
                        STRICT.windows_prestart_guardian_role(self.root, changed)
                finally:
                    path.write_bytes(original)
        self.assertEqual(STRICT.windows_prestart_guardian_role(self.root).role,
                         "lab-prestart-guardian-add-type")

    def test_repinned_comment_spanning_entire_add_type_block_refuses(self) -> None:
        name = PRESTART_GUARDIAN_FILES[5]
        path = self.root / name
        original = path.read_bytes()
        opening = b"    [string[]]$names = @('prestart_actor_token.cs'"
        add_type = (b"    Add-Type -LiteralPath $sources -ReferencedAssemblies "
                    b"@('System.dll', 'System.Core.dll', 'System.Security.dll') -WarningAction Stop\n")
        self.assertEqual(original.count(opening), 1)
        self.assertEqual(original.count(add_type), 1)
        changed_source = original.replace(opening, b"    <#\n" + opening, 1).replace(
            add_type, add_type + b"    #>\n", 1)
        path.write_bytes(changed_source)
        changed = copy.deepcopy(self.inventory)
        for pin in changed["windows_prestart_guardian_role"]["source_sha256"]:
            if pin["path"] == name:
                pin["sha256"] = hashlib.sha256(changed_source).hexdigest()
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "code-owned source pin"):
            STRICT.windows_prestart_guardian_role(self.root, changed)

    def test_snapshot_shape_digest_and_post_snapshot_drift_refuse(self) -> None:
        snapshot = {name: (self.root / name).read_bytes() for name in PRESTART_GUARDIAN_FILES}
        self.assertEqual(STRICT.windows_prestart_guardian_role(
            self.root, source_snapshot=snapshot).role, "lab-prestart-guardian-add-type")
        for changed in (
            {PRESTART_GUARDIAN_FILES[0]: snapshot[PRESTART_GUARDIAN_FILES[0]]},
            {**snapshot, PRESTART_GUARDIAN_FILES[4]: bytearray(snapshot[PRESTART_GUARDIAN_FILES[4]])},
            {**snapshot, PRESTART_GUARDIAN_FILES[5]: b"x" * (16 * 1024 + 1)},
        ):
            with self.assertRaises(STRICT.ENV.Incomplete):
                STRICT.windows_prestart_guardian_role(self.root, source_snapshot=changed)
        changed_inventory = copy.deepcopy(self.inventory)
        changed_inventory["windows_prestart_guardian_role"]["source_sha256"][4]["sha256"] = "0" * 64
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "guardian role differs"):
            STRICT.windows_prestart_guardian_role(self.root, changed_inventory)
        job = PRESTART_GUARDIAN_FILES[4]
        (self.root / job).write_bytes(snapshot[job] + b"\n// changed after capture\n")
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "changed after its bounded snapshot"):
            STRICT.windows_prestart_guardian_role(self.root, source_snapshot=snapshot)
        with self.assertRaises(STRICT.ENV.Incomplete):
            STRICT.windows_prestart_guardian_role(self.root)


class WindowsPrestartWatchdogRelayRoleTests(unittest.TestCase):
    """Bind the test-composed watchdog/relay chain without an image claim."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory[str] = tempfile.TemporaryDirectory(
            prefix="nevrotick-prestart-watchdog-role-")
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        name: str
        for name in ("policy/verification-manifest.toml", *PRESTART_WATCHDOG_RELAY_FILES):
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory: dict = tomllib.loads(
            (self.root / "policy/verification-manifest.toml").read_text())

    def test_healthy_source_chain_retains_pending_image_and_native_evidence(self) -> None:
        role: STRICT.WindowsPrestartWatchdogRelayRole = (
            STRICT.windows_prestart_watchdog_relay_role(self.root))
        self.assertEqual(role.role, "lab-prestart-watchdog-relay")
        self.assertEqual(role.artifact, "prestart_deployment_watchdog.exe")
        self.assertEqual(role.watchdog_source, PRESTART_WATCHDOG_RELAY_FILES[6])
        self.assertEqual(role.watchdog_recipe_source, PRESTART_WATCHDOG_RELAY_FILES[10])
        self.assertEqual(role.relay_module_source, PRESTART_WATCHDOG_RELAY_FILES[7])
        self.assertEqual(role.activation_module_source, PRESTART_WATCHDOG_RELAY_FILES[8])
        self.assertEqual(role.relay_entry_producer_source, PRESTART_WATCHDOG_RELAY_FILES[9])
        self.assertEqual(role.managed_host, "managed-CLR-host-unselected")
        self.assertEqual(role.intended_csharp_sources,
                         (*PRESTART_WATCHDOG_RELAY_FILES[:5], PRESTART_WATCHDOG_RELAY_FILES[6]))
        self.assertEqual(role.observed_evidence, "source-attribution-only")
        self.assertEqual(role.build_state, "fixed-six-source-x64-command-plan-no-compiler-or-image")
        self.assertIn("emitted-image", role.required_evidence)
        with self.assertRaises(AttributeError):
            role.observed_evidence = "native-qualified"

    def test_omitted_crossed_and_false_evidence_refuse(self) -> None:
        mutation: str
        for mutation in ("omitted", "crossed", "crossed-recipe", "missing-pin", "false-native"):
            with self.subTest(mutation=mutation):
                changed: dict = copy.deepcopy(self.inventory)
                if mutation == "omitted":
                    del changed["windows_prestart_watchdog_relay_role"]
                elif mutation == "crossed":
                    changed["windows_prestart_watchdog_relay_role"]["relay_module_source"] = (
                        PRESTART_WATCHDOG_RELAY_FILES[8]
                    )
                elif mutation == "crossed-recipe":
                    changed["windows_prestart_watchdog_relay_role"]["watchdog_recipe_source"] = (
                        PRESTART_WATCHDOG_RELAY_FILES[6]
                    )
                elif mutation == "missing-pin":
                    changed["windows_prestart_watchdog_relay_role"]["source_sha256"].pop()
                else:
                    changed["windows_prestart_watchdog_relay_role"]["observed_evidence"] = "native-qualified"
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "watchdog/relay role differs"):
                    STRICT.windows_prestart_watchdog_relay_role(self.root, changed)

    def test_repinned_source_route_changes_refuse_and_restored_chain_passes(self) -> None:
        variants: tuple[tuple[str, bytes, bytes], ...] = (
            (PRESTART_WATCHDOG_RELAY_FILES[10], b'"/noconfig", "/target:exe", "/platform:x64"',
             b'"/target:exe", "/platform:x64"'),
            (PRESTART_WATCHDOG_RELAY_FILES[6], b"PrestartObserverChild.RunDeploymentGuardianJob(",
             b"PrestartObserverChild.RunDeploymentOtherJob("),
            (PRESTART_WATCHDOG_RELAY_FILES[7],
             b"Import-Module (Join-Path $PSScriptRoot 'prestart_deployment_activation.psm1')",
             b"Import-Module (Join-Path $PSScriptRoot 'other.psm1')"),
            (PRESTART_WATCHDOG_RELAY_FILES[8],
             b"[IO.Path]::Combine($Stage, 'prestart_deployment_watchdog.exe')",
             b"[IO.Path]::Combine($Stage, 'other.exe')"),
            (PRESTART_WATCHDOG_RELAY_FILES[7],
             b"Import-Module (Join-Path $PSScriptRoot 'prestart_deployment_activation.psm1') -ErrorAction Stop",
             b"<# Import-Module (Join-Path $PSScriptRoot 'prestart_deployment_activation.psm1') -ErrorAction Stop #>"),
            (PRESTART_WATCHDOG_RELAY_FILES[8], b"$start.FileName = $watchdog",
             b"$start.FileName = $watchdog\n    $start.FileName = 'other.exe'"),
            (PRESTART_WATCHDOG_RELAY_FILES[9],
             b"[IO.File]::WriteAllText((Join-Path $root 'job\\prestart_deployment_relay.ps1'),",
             b"[IO.File]::WriteAllText((Join-Path $root 'job\\other.ps1'),"),
        )
        name: str
        before: bytes
        after: bytes
        for name, before, after in variants:
            with self.subTest(name=name):
                path: Path = self.root / name
                original: bytes = path.read_bytes()
                self.assertEqual(original.count(before), 1)
                candidate: bytes = original.replace(before, after, 1)
                path.write_bytes(candidate)
                changed: dict = copy.deepcopy(self.inventory)
                pin: dict[str, str]
                for pin in changed["windows_prestart_watchdog_relay_role"]["source_sha256"]:
                    if pin["path"] == name:
                        pin["sha256"] = hashlib.sha256(candidate).hexdigest()
                try:
                    with self.assertRaisesRegex(STRICT.ENV.Incomplete, "watchdog/relay source route"):
                        STRICT.windows_prestart_watchdog_relay_role(self.root, changed)
                finally:
                    path.write_bytes(original)
        self.assertEqual(STRICT.windows_prestart_watchdog_relay_role(self.root).role,
                         "lab-prestart-watchdog-relay")

    def test_snapshot_drift_refuses(self) -> None:
        snapshot: dict[str, bytes] = {
            name: (self.root / name).read_bytes() for name in PRESTART_WATCHDOG_RELAY_FILES
        }
        self.assertEqual(STRICT.windows_prestart_watchdog_relay_role(
            self.root, source_snapshot=snapshot).role, "lab-prestart-watchdog-relay")
        name: str = PRESTART_WATCHDOG_RELAY_FILES[7]
        (self.root / name).write_bytes(snapshot[name] + b"\n# changed after capture\n")
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "changed after its bounded snapshot"):
            STRICT.windows_prestart_watchdog_relay_role(self.root, source_snapshot=snapshot)


class WindowsPrestartObserverFixtureRoleTests(unittest.TestCase):
    """The fixture's compiler and launch source is a distinct EXE image class."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory = tempfile.TemporaryDirectory(
            prefix="nevrotick-observer-fixture-role-")
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        for name in ("policy/verification-manifest.toml", *PRESTART_OBSERVER_FIXTURE_FILES):
            destination: Path = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inventory: dict = tomllib.loads(
            (self.root / "policy/verification-manifest.toml").read_text())

    def test_healthy_fixture_exe_has_explicit_compiler_inputs(self) -> None:
        role: STRICT.WindowsPrestartObserverFixtureRole = (
            STRICT.windows_prestart_observer_fixture_role(self.root))
        self.assertEqual(role.role, "lab-prestart-observer-fixture-exe")
        self.assertEqual(role.artifact, "nevrotick-prestart-observer.exe")
        self.assertEqual(role.producer_source, PRESTART_OBSERVER_FIXTURE_FILES[0])
        self.assertEqual(role.launcher_host_sources,
                         (PRESTART_OBSERVER_FIXTURE_FILES[2], PRESTART_OBSERVER_FIXTURE_FILES[3],
                          PRESTART_OBSERVER_FIXTURE_FILES[4], PRESTART_OBSERVER_FIXTURE_FILES[5]))
        self.assertEqual(role.consumer_module_source, PRESTART_OBSERVER_FIXTURE_FILES[1])
        self.assertEqual(role.launcher_source, PRESTART_OBSERVER_FIXTURE_FILES[3])
        self.assertEqual(role.compiler_flags, ("/nologo", "/noconfig", "/target:exe",
                                               "/platform:x64", "/warnaserror+", "/debug-",
                                               "/nostdlib+"))
        self.assertEqual(role.compiler_references, ("mscorlib.dll", "System.dll"))
        self.assertIn("explicit-command-source-bound", role.compiler_state)
        self.assertEqual(role.launch_state,
                         "fixture-wrapper-and-direct-csharp-start-branches-source-only")
        self.assertEqual(role.observed_evidence, "source-attribution-only")
        self.assertIn("emitted-image", role.required_evidence)
        with self.assertRaises(AttributeError):
            role.observed_evidence = "native-qualified"

    def test_omitted_crossed_and_false_evidence_refuse(self) -> None:
        for mutation in ("omitted", "crossed", "wrong-flags", "wrong-reference",
                         "missing-pin", "false-native"):
            with self.subTest(mutation=mutation):
                changed: dict = copy.deepcopy(self.inventory)
                section: dict = changed["windows_prestart_observer_fixture_role"]
                if mutation == "omitted":
                    del changed["windows_prestart_observer_fixture_role"]
                elif mutation == "crossed":
                    section["consumer_module_source"] = PRESTART_OBSERVER_FIXTURE_FILES[3]
                elif mutation == "wrong-flags":
                    section["compiler_flags"][-1] = "/nostdlib-"
                elif mutation == "wrong-reference":
                    section["compiler_references"][-1] = "System.Core.dll"
                elif mutation == "missing-pin":
                    section["source_sha256"].pop()
                else:
                    section["observed_evidence"] = "native-qualified"
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "observer fixture role differs"):
                    STRICT.windows_prestart_observer_fixture_role(self.root, changed)

    def test_repinned_compiler_or_consumer_change_refuses(self) -> None:
        variants: tuple[tuple[str, bytes, bytes], ...] = (
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b"$sourceImage = Join-Path $fixtureRoot $imageName",
             b"$sourceImage = Join-Path $fixtureRoot $otherName"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b"$image = Join-Path $Directory $imageName",
             b"$image = Join-Path $Directory $otherName"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b"$sourcePath = Join-Path $fixtureRoot 'observer.cs'",
             b"$sourcePath = Join-Path $fixtureRoot 'other.cs'"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b"        '/noconfig'\n",
             b"        '/noconfig-'\n"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b"        '/nostdlib+'\n",
             b"        '/nostdlib-'\n"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b'        "/reference:$system"\n',
             b'        "/reference:$otherSystem"\n'),
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b"$compilerOutput = @(& $compiler @compilerArgs 2>&1)",
             b"$compilerOutput = @(& $otherCompiler @compilerArgs 2>&1)"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b"$imageBytes = (Get-Item -LiteralPath $sourceImage).Length",
             b"$imageBytes = (Get-Item -LiteralPath $otherImage).Length"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0], b"[IO.File]::Copy($sourceImage, $image)",
             b"[IO.File]::Copy($otherImage, $image)"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0],
             b"$imageDigest = (Get-FileHash -LiteralPath $sourceImage -Algorithm SHA256).Hash.ToLowerInvariant()",
             b"$imageDigest = (Get-FileHash -LiteralPath $otherImage -Algorithm SHA256).Hash.ToLowerInvariant()"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0],
             b"Invoke-PrestartObserver -Actor $Actor -ImagePath $ImagePath",
             b"Invoke-OtherObserver -Actor $Actor -ImagePath $ImagePath"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0],
             b"$child = [NevroTick.PrestartObserverChild]::Start($ImagePath, $imageBytes, $Digest, $Selector,\n"
             b"                        $Actor, $clock, $TimeoutMilliseconds, $StandardUserSid, $ProvisioningUserSid)",
             b"$child = [NevroTick.PrestartObserverChild]::Other($ImagePath, $imageBytes, $Digest, $Selector,\n"
             b"                        $Actor, $clock, $TimeoutMilliseconds, $StandardUserSid, $ProvisioningUserSid)"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0],
             b"$child = [NevroTick.PrestartObserverChild]::Start($ImagePath, $imageBytes, $Digest, $Selector,\n"
             b"                        $Actor, $clock, $TimeoutMilliseconds, $StandardUserSid)",
             b"$child = [NevroTick.PrestartObserverChild]::Other($ImagePath, $imageBytes, $Digest, $Selector,\n"
             b"                        $Actor, $clock, $TimeoutMilliseconds, $StandardUserSid)"),
            (PRESTART_OBSERVER_FIXTURE_FILES[0],
             b"-ProvisioningUserSid $currentSid -DirectLauncher:$direct",
             b"-ProvisioningUserSid $currentSid -OtherLauncher:$direct"),
            (PRESTART_OBSERVER_FIXTURE_FILES[1],
             b"$launcher::Start($ImagePath, $ExpectedBytes, $ExpectedSha256, $Selector, $Actor, $Clock",
             b"$launcher::Other($ImagePath, $ExpectedBytes, $ExpectedSha256, $Selector, $Actor, $Clock"),
            (PRESTART_OBSERVER_FIXTURE_FILES[3], b"public static PrestartObserverChild Start(",
             b"public static PrestartObserverChild Other("),
        )
        for name, old, replacement in variants:
            with self.subTest(name=name):
                path: Path = self.root / name
                original: bytes = path.read_bytes()
                self.assertEqual(original.count(old), 1)
                candidate: bytes = original.replace(old, replacement, 1)
                path.write_bytes(candidate)
                changed: dict = copy.deepcopy(self.inventory)
                for pin in changed["windows_prestart_observer_fixture_role"]["source_sha256"]:
                    if pin["path"] == name:
                        pin["sha256"] = hashlib.sha256(candidate).hexdigest()
                try:
                    leaf: str = Path(name).name
                    if leaf in STRICT.WINDOWS_PRESTART_OBSERVER_FIXTURE_PINS:
                        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "code-owned pin"):
                            STRICT.windows_prestart_observer_fixture_role(self.root, changed)
                    with patch.dict(STRICT.WINDOWS_PRESTART_OBSERVER_FIXTURE_PINS,
                                    {leaf: hashlib.sha256(candidate).hexdigest()}
                                    if leaf in STRICT.WINDOWS_PRESTART_OBSERVER_FIXTURE_PINS else {}):
                        with self.assertRaisesRegex(STRICT.ENV.Incomplete,
                                                    "selected source route differs"):
                            STRICT.windows_prestart_observer_fixture_role(self.root, changed)
                finally:
                    path.write_bytes(original)
        self.assertEqual(STRICT.windows_prestart_observer_fixture_role(self.root).role,
                         "lab-prestart-observer-fixture-exe")

    def test_snapshot_drift_refuses_after_healthy_capture(self) -> None:
        snapshot: dict[str, bytes] = {
            name: (self.root / name).read_bytes() for name in PRESTART_OBSERVER_FIXTURE_FILES}
        self.assertEqual(STRICT.windows_prestart_observer_fixture_role(
            self.root, source_snapshot=snapshot).role, "lab-prestart-observer-fixture-exe")
        name: str = PRESTART_OBSERVER_FIXTURE_FILES[0]
        (self.root / name).write_bytes(snapshot[name] + b"\n# changed after capture\n")
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "changed after its bounded snapshot"):
            STRICT.windows_prestart_observer_fixture_role(self.root, source_snapshot=snapshot)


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
    PRESTART_COMPILER_FILES: tuple[str, ...] = PRESTART_COMPILER_FILES
    MSIX_INERT_FILES: tuple[str, ...] = MSIX_INERT_FILES
    PRESTART_IDENTITY_FILES: tuple[str, ...] = PRESTART_IDENTITY_FILES
    PRESTART_DEPLOYMENT_OWNER_FILES: tuple[str, ...] = PRESTART_DEPLOYMENT_OWNER_FILES
    PRESTART_GUARDIAN_FILES: tuple[str, ...] = PRESTART_GUARDIAN_FILES
    PRESTART_WATCHDOG_RELAY_FILES: tuple[str, ...] = PRESTART_WATCHDOG_RELAY_FILES
    PRESTART_OBSERVER_FIXTURE_FILES: tuple[str, ...] = PRESTART_OBSERVER_FIXTURE_FILES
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
                     *self.SERVICE_LIBTEST_FILES, *self.PRESTART_COMPILER_FILES,
                     *self.MSIX_INERT_FILES,
                     *self.PRESTART_IDENTITY_FILES,
                     *self.PRESTART_DEPLOYMENT_OWNER_FILES,
                     *self.PRESTART_GUARDIAN_FILES, *self.PRESTART_WATCHDOG_RELAY_FILES,
                     *self.PRESTART_OBSERVER_FIXTURE_FILES,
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
        compiler_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.PRESTART_COMPILER_FILES}
        inert_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.MSIX_INERT_FILES}
        prestart_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.PRESTART_IDENTITY_FILES}
        deployment_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.PRESTART_DEPLOYMENT_OWNER_FILES}
        guardian_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.PRESTART_GUARDIAN_FILES}
        watchdog_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.PRESTART_WATCHDOG_RELAY_FILES}
        observer_fixture_expected: dict[str, str] = {
            name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
            for name in self.PRESTART_OBSERVER_FIXTURE_FILES}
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
        self.assertEqual(report["prestart_compiler_source_sha256"], compiler_expected)
        self.assertEqual(report["msix_inert_source_sha256"], inert_expected)
        self.assertEqual(report["prestart_identity_source_sha256"], prestart_expected)
        self.assertEqual(report["prestart_deployment_owner_source_sha256"], deployment_expected)
        self.assertEqual(report["prestart_guardian_source_sha256"], guardian_expected)
        self.assertEqual(report["prestart_watchdog_relay_source_sha256"], watchdog_expected)
        self.assertEqual(report["prestart_observer_fixture_source_sha256"], observer_fixture_expected)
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
        self.assertFalse(set(compiler_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(inert_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(prestart_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(deployment_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(guardian_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(watchdog_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(observer_fixture_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(engine_expected) & set(STRICT.CONFIG_FILES))
        self.assertFalse(set(event_expected) & set(STRICT.CONFIG_FILES))

    def test_each_post_admission_edit_refuses_and_restored_sources_work(self) -> None:
        name: str
        for name in (*self.ROLE_FILES, *self.CNG_FILES, *self.SERVICE_LIBTEST_FILES,
                     *self.PRESTART_COMPILER_FILES,
                     *self.MSIX_INERT_FILES, *self.PRESTART_IDENTITY_FILES,
                     *self.PRESTART_DEPLOYMENT_OWNER_FILES,
                     *self.PRESTART_GUARDIAN_FILES, *self.PRESTART_WATCHDOG_RELAY_FILES,
                     *self.PRESTART_OBSERVER_FIXTURE_FILES,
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
