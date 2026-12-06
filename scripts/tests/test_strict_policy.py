"""Counterexamples for strict-policy admission without executing Cargo.

Real tool behavior belongs to the sandboxed Cargo controls. These tests mutate
owned copies of the policy and parse actual member manifests; only Cargo's
metadata subprocess is replaced with a declared fixture response.
"""

from contextlib import redirect_stderr, redirect_stdout
import importlib.util
import io
import json
from pathlib import Path
import re
import shutil
import sys
import tempfile
import tomllib
import unittest
from unittest.mock import patch
from types import SimpleNamespace


ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("strict_policy", ROOT / "scripts/check-strict.py")
STRICT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(STRICT)
PURE_CLIPPY_FILES = tuple(
    f"crates/{package}/clippy.toml"
    for package in ("time-domain", "ntp-exchange", "time-core")
)


class PolicyAdmissionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-policy-admission-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        name: str
        for name in (*STRICT.CONFIG_FILES,
                     "crates/nevrotick-ui/Cargo.toml",
                     "crates/nevrotick-ui/src/main.rs",
                     "crates/nevrotick-engine/Cargo.toml",
                     "crates/nevrotick-engine/src/bin/nevrotick-observe.rs",
                     *STRICT.WINDOWS_CNG_ROLE_SOURCES,
                     *STRICT.WINDOWS_SERVICE_LIBTEST_SOURCES,
                     *STRICT.WINDOWS_PRESTART_COMPILER_SOURCES,
                     *STRICT.WINDOWS_MSIX_INERT_SOURCES,
                     *STRICT.WINDOWS_PRESTART_IDENTITY_SOURCES,
                     *STRICT.WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES,
                     *STRICT.WINDOWS_PRESTART_GUARDIAN_SOURCES,
                     *STRICT.WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES,
                     *STRICT.WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES,
                     *STRICT.WINDOWS_ENGINE_HELPER_SOURCES,
                     *STRICT.WINDOWS_ALLOCATION_ROLE_SOURCES,
                     *STRICT.WINDOWS_EVENT_RESOURCE_ROLE_SOURCES):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)

    def replace(self, name, before, after):
        path = self.root / name
        source = path.read_text(encoding="utf-8")
        self.assertEqual(source.count(before), 1, "Mutation must reach exactly one intended input")
        path.write_text(source.replace(before, after, 1), encoding="utf-8")

    def assert_refused(self, diagnostic):
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, diagnostic):
            STRICT.read_configuration(self.root)

    def write_clippy_configuration(self, name, configuration):
        """Write the small Clippy input grammar independently of policy constants."""
        lines = []
        for key, value in configuration.items():
            if isinstance(value, bool):
                encoded = "true" if value else "false"
            else:
                self.assertIsInstance(value, list)
                entries = []
                for entry in value:
                    if isinstance(entry, str):
                        entries.append(json.dumps(entry))
                    else:
                        self.assertIsInstance(entry, dict)
                        entries.append("{ " + ", ".join(
                            f"{field} = {json.dumps(content)}"
                            for field, content in entry.items()
                        ) + " }")
                encoded = "[" + ", ".join(entries) + "]"
            lines.append(f"{key} = {encoded}")
        (self.root / name).write_text("\n".join(lines) + "\n", encoding="utf-8")

    def test_admitted_repository_configuration_is_a_healthy_control(self):
        parsed = STRICT.read_configuration(self.root)
        self.assertEqual(set(parsed), set(STRICT.CONFIG_FILES))

    def test_allocation_managed_role_schema_version_requires_an_integer(self):
        manifest: Path = self.root / "policy/verification-manifest.toml"
        original: str = manifest.read_text(encoding="utf-8")
        marker: str = "[windows_allocation_managed_roles]\nschema_version = 1\n"
        self.assertEqual(original.count(marker), 1)
        admitted: dict[str, object] = tomllib.loads(original)
        self.assertEqual(len(STRICT.windows_allocation_managed_roles(self.root, admitted)), 2)
        STRICT.read_configuration(self.root)
        for encoded in ("true", "1.0", '"1"'):
            with self.subTest(schema_version=encoded):
                changed: str = original.replace(marker,
                    "[windows_allocation_managed_roles]\nschema_version = " + encoded + "\n", 1)
                manifest.write_text(changed, encoding="utf-8")
                malformed: dict[str, object] = tomllib.loads(changed)
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "Allocation managed roles differ"):
                    STRICT.windows_allocation_managed_roles(self.root, malformed)
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "Allocation managed roles differ"):
                    STRICT.read_configuration(self.root)
        manifest.write_text(original, encoding="utf-8")
        STRICT.read_configuration(self.root)

    def test_prestart_guardian_source_role_is_mandatory(self):
        STRICT.read_configuration(self.root)
        manifest = self.root / "policy/verification-manifest.toml"
        original = manifest.read_text()
        try:
            manifest.write_text(original.replace(
                '[windows_prestart_guardian_role]\n', '[windows_prestart_guardian_role_omitted]\n', 1))
            self.assert_refused("Pre-start guardian role differs")
        finally:
            manifest.write_text(original)
        STRICT.read_configuration(self.root)

    def test_prestart_watchdog_relay_source_role_is_mandatory(self):
        STRICT.read_configuration(self.root)
        manifest = self.root / "policy/verification-manifest.toml"
        original = manifest.read_text()
        try:
            manifest.write_text(original.replace(
                '[windows_prestart_watchdog_relay_role]\n',
                '[windows_prestart_watchdog_relay_role_omitted]\n', 1))
            self.assert_refused("Pre-start watchdog/relay role differs")
        finally:
            manifest.write_text(original)
        STRICT.read_configuration(self.root)

    def test_prestart_observer_fixture_role_is_mandatory(self) -> None:
        STRICT.read_configuration(self.root)
        manifest: Path = self.root / "policy/verification-manifest.toml"
        original: str = manifest.read_text()
        try:
            manifest.write_text(original.replace(
                '[windows_prestart_observer_fixture_role]\n',
                '[windows_prestart_observer_fixture_role_omitted]\n', 1))
            self.assert_refused("Pre-start observer fixture role differs")
        finally:
            manifest.write_text(original)
        STRICT.read_configuration(self.root)

    def test_pure_role_configuration_retains_shared_strict_settings(self):
        parsed = STRICT.read_configuration(self.root)
        common = {
            "check-private-items": True,
            "allow-unwrap-in-tests": False,
            "allow-expect-in-tests": False,
            "allow-panic-in-tests": False,
            "allow-dbg-in-tests": False,
        }
        self.assertEqual(parsed["clippy.toml"], common)
        for name in PURE_CLIPPY_FILES:
            with self.subTest(configuration=name):
                self.assertIn(name, parsed)
                for key, value in common.items():
                    self.assertIs(parsed[name][key], value)
                for family in ("disallowed-methods", "disallowed-types", "disallowed-macros"):
                    self.assertTrue(parsed[name].get(family), f"Empty role restriction: {family}")

    def test_each_pure_role_requires_the_clock_method_ban(self):
        for name in PURE_CLIPPY_FILES:
            path = self.root / name
            original = path.read_bytes()
            healthy = tomllib.loads(original.decode("utf-8"))
            methods = healthy["disallowed-methods"]
            for method in ("std::time::Instant::now", "std::time::SystemTime::now",
                           "std::time::Instant::elapsed", "std::time::SystemTime::elapsed"):
                selected = [entry for entry in methods
                            if (entry if isinstance(entry, str) else entry.get("path")) == method]
                self.assertEqual(len(selected), 1)
                configuration = dict(healthy)
                configuration["disallowed-methods"] = [entry for entry in methods
                                                       if entry not in selected]
                with self.subTest(configuration=name, method=method):
                    self.write_clippy_configuration(name, configuration)
                    with self.assertRaises(STRICT.ENV.Incomplete):
                        STRICT.read_configuration(self.root)
                path.write_bytes(original)
                STRICT.read_configuration(self.root)

    def test_pure_role_common_settings_cannot_be_changed_or_omitted(self):
        for name in PURE_CLIPPY_FILES:
            path = self.root / name
            original = path.read_bytes()
            healthy = tomllib.loads(original.decode("utf-8"))
            for setting in ("check-private-items", "allow-unwrap-in-tests",
                            "allow-expect-in-tests", "allow-panic-in-tests", "allow-dbg-in-tests"):
                for mutation in ("change", "remove"):
                    configuration = dict(healthy)
                    if mutation == "change":
                        configuration[setting] = not configuration[setting]
                    else:
                        del configuration[setting]
                    with self.subTest(configuration=name, setting=setting, mutation=mutation):
                        self.write_clippy_configuration(name, configuration)
                        with self.assertRaises(STRICT.ENV.Incomplete):
                            STRICT.read_configuration(self.root)
                    path.write_bytes(original)

    def test_pure_role_disallowed_families_cannot_be_emptied_or_removed(self):
        for name in PURE_CLIPPY_FILES:
            path = self.root / name
            original = path.read_bytes()
            healthy = tomllib.loads(original.decode("utf-8"))
            for family in ("disallowed-methods", "disallowed-types", "disallowed-macros"):
                for mutation in ("empty", "remove"):
                    configuration = dict(healthy)
                    if mutation == "empty":
                        configuration[family] = []
                    else:
                        del configuration[family]
                    with self.subTest(configuration=name, family=family, mutation=mutation):
                        self.write_clippy_configuration(name, configuration)
                        with self.assertRaises(STRICT.ENV.Incomplete):
                            STRICT.read_configuration(self.root)
                    path.write_bytes(original)

    def test_alternate_clippy_configuration_cannot_shadow_admitted_policy(self):
        for name in (".clippy.toml", *(f"{Path(path).parent}/.clippy.toml"
                                      for path in PURE_CLIPPY_FILES)):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            with self.subTest(configuration=name):
                path.write_text("check-private-items = false\n", encoding="utf-8")
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.read_configuration(self.root)
            path.unlink()
            STRICT.read_configuration(self.root)

    def test_nested_clippy_configuration_is_not_admitted(self):
        for role in ("time-domain", "ntp-exchange", "time-core"):
            path = self.root / f"crates/{role}/src/clippy.toml"
            path.parent.mkdir(parents=True, exist_ok=True)
            with self.subTest(role=role):
                path.write_text("check-private-items = false\n", encoding="utf-8")
                with self.assertRaises(STRICT.ENV.Incomplete):
                    STRICT.read_configuration(self.root)
            path.unlink()
            STRICT.read_configuration(self.root)

    def test_release_optimization_is_explicit_and_keeps_correctness_guards(self):
        parsed = STRICT.read_configuration(self.root)
        release = parsed["policy/rust-workspace.toml"]["profile"]["release"]
        self.assertEqual(release.get("opt-level"), 3)
        self.assertEqual(release.get("lto"), "thin")
        self.assertEqual(release.get("codegen-units"), 1)
        self.assertIs(release["overflow-checks"], True)
        self.assertEqual(release["panic"], "unwind")
        self.assertEqual(release["strip"], "none")

    def test_ui_test_debug_budget_cannot_expand_or_remove_checks(self):
        parsed = STRICT.read_configuration(self.root)
        self.assertEqual(parsed["policy/rust-workspace.toml"]["profile"]["test"],
                         {"package": {"nevrotick-ui": {"debug": 0}}})
        path = self.root / "policy/rust-workspace.toml"
        original = path.read_text()
        for changed in (original.replace("debug = 0", "debug = 2"),
                        original.replace("debug = 0", "debug = false"),
                        original + "overflow-checks = false\n",
                        original + "debug-assertions = false\n",
                        original + "\n[profile.test.package.time-core]\ndebug = 0\n"):
            with self.subTest(changed=changed[-100:]):
                path.write_text(changed)
                self.assert_refused("profiles differ")
        path.write_text(original)
        STRICT.read_configuration(self.root)

    def test_removing_required_unwrap_rule_is_rejected(self):
        self.replace("policy/rust-workspace.toml", 'unwrap_used = "deny"\n', "")
        self.assert_refused("Required strict lint missing")

    def test_removing_private_contract_documentation_rule_is_rejected(self):
        self.replace("policy/rust-workspace.toml", 'missing_docs_in_private_items = "deny"\n', "")
        self.assert_refused("Required strict lint missing")

    def four_lint_candidate(self):
        """Build the same complete candidate before and after policy adoption."""
        path = self.root / "policy/rust-workspace.toml"
        source = path.read_text(encoding="utf-8")
        for tool, names in (
            ("rust", ("let_underscore_drop", "unused_macro_rules", "unused_lifetimes")),
            ("clippy", ("string_slice",)),
        ):
            for name in names:
                if name not in tomllib.loads(source)["workspace"]["lints"][tool]:
                    header = f"[workspace.lints.{tool}]\n"
                    self.assertEqual(source.count(header), 1)
                    source = source.replace(header, header + f'{name} = "deny"\n', 1)
        path.write_text(source, encoding="utf-8")
        return source

    def assert_four_lint_is_required(self, name):
        """Challenge removal and downgrade beside an accepted complete candidate."""
        path = self.root / "policy/rust-workspace.toml"
        original = self.four_lint_candidate()
        STRICT.read_configuration(self.root)
        for change, replacement, diagnostic in (
            ("removed", "", "Required strict lint missing"),
            ("lowered", f'{name} = "warn"\n', "Unexpected non-deny workspace rule"),
        ):
            with self.subTest(lint=name, change=change):
                path.write_text(original, encoding="utf-8")
                self.replace("policy/rust-workspace.toml", f'{name} = "deny"\n', replacement)
                self.assert_refused(diagnostic)

    def test_four_lint_candidate_is_a_healthy_control(self):
        self.four_lint_candidate()
        parsed = STRICT.read_configuration(self.root)
        rules = parsed["policy/rust-workspace.toml"]["workspace"]["lints"]
        for name in ("let_underscore_drop", "unused_macro_rules", "unused_lifetimes"):
            self.assertEqual(rules["rust"][name], "deny")
        self.assertEqual(rules["clippy"]["string_slice"], "deny")

    def test_let_underscore_drop_cannot_be_removed_or_lowered(self):
        self.assert_four_lint_is_required("let_underscore_drop")

    def test_unused_macro_rules_cannot_be_removed_or_lowered(self):
        self.assert_four_lint_is_required("unused_macro_rules")

    def test_unused_lifetimes_cannot_be_removed_or_lowered(self):
        self.assert_four_lint_is_required("unused_lifetimes")

    def test_string_slice_cannot_be_removed_or_lowered(self):
        self.assert_four_lint_is_required("string_slice")

    def test_clone_policy_groups_cannot_be_removed_or_lowered(self):
        """Existing broad groups own the clone guard; no duplicate rule needed."""
        original = (self.root / "policy/rust-workspace.toml").read_bytes()
        for name in ("all", "pedantic"):
            before = f'{name} = {{ level = "deny", priority = -1 }}'
            # rustdoc also has an `all` entry: alter only the Clippy table.
            for replacement, diagnostic in (
                ("", "Required strict lint missing"),
                (before.replace('"deny"', '"warn"'), "Unexpected non-deny"),
            ):
                with self.subTest(group=name, replacement=replacement):
                    path = self.root / "policy/rust-workspace.toml"
                    text = original.decode("utf-8")
                    start = text.index("[workspace.lints.clippy]")
                    end = text.index("[workspace.lints.rustdoc]", start)
                    table = text[start:end]
                    self.assertEqual(table.count(before), 1)
                    path.write_text(text[:start] + table.replace(before, replacement, 1)
                                    + text[end:], encoding="utf-8")
                    self.assert_refused(diagnostic)

    def test_security_restrictions_cannot_be_removed(self):
        original = (self.root / "policy/rust-workspace.toml").read_bytes()
        for name in ("allow_attributes", "multiple_unsafe_ops_per_block", "unused_result_ok"):
            with self.subTest(lint=name):
                (self.root / "policy/rust-workspace.toml").write_bytes(original)
                self.replace("policy/rust-workspace.toml", f'{name} = "deny"\n', "")
                self.assert_refused("Required strict lint missing")

    def test_empty_clippy_table_cannot_become_an_empty_success(self):
        path = self.root / "policy/rust-workspace.toml"
        source, count = re.subn(
            r"(?ms)^\[workspace\.lints\.clippy\]\n.*?(?=^\[)",
            "[workspace.lints.clippy]\n",
            path.read_text(encoding="utf-8"),
        )
        self.assertEqual(count, 1)
        path.write_text(source, encoding="utf-8")
        self.assert_refused("Required strict lint missing")

    def test_missing_tool_tables_are_rejected(self):
        path = self.root / "policy/rust-workspace.toml"
        source = path.read_text(encoding="utf-8")
        profiles = source[source.index("[profile.release]"):]
        path.write_text("[workspace.lints]\n" + profiles, encoding="utf-8")
        self.assert_refused("workspace lint tool tables")

    def test_disabled_release_overflow_checks_are_rejected(self):
        self.replace("policy/rust-workspace.toml", "overflow-checks = true", "overflow-checks = false")
        self.assert_refused("profiles differ")

    def test_release_optimization_cannot_be_silently_overridden(self):
        path = self.root / "policy/rust-workspace.toml"
        original = path.read_text()
        for before, after in (("opt-level = 3", "opt-level = 2"),
                              ('lto = "thin"', 'lto = "off"'),
                              ("codegen-units = 1", "codegen-units = 16")):
            for replacement in (after, ""):
                with self.subTest(setting=before, replacement=replacement):
                    path.write_text(original)
                    self.replace("policy/rust-workspace.toml", before, replacement)
                    self.assert_refused("profiles differ")

    def test_unreviewed_abort_profile_is_rejected(self):
        self.replace("policy/rust-workspace.toml", 'panic = "unwind"', 'panic = "abort"')
        self.assert_refused("profiles differ")

    def test_equal_group_priority_is_rejected(self):
        self.replace(
            "policy/rust-workspace.toml",
            'pedantic = { level = "deny", priority = -1 }',
            'pedantic = { level = "deny", priority = 0 }',
        )
        self.assert_refused("lint priority")

    def test_lowered_unsafe_level_is_rejected(self):
        self.replace("policy/rust-workspace.toml", 'unsafe_code = "deny"', 'unsafe_code = "allow"')
        self.assert_refused("non-deny workspace rule")

    def test_unknown_rustfmt_key_is_not_silently_ignored(self):
        with (self.root / "rustfmt.toml").open("a", encoding="utf-8") as output:
            output.write("\nunknown-formatting-policy = true\n")
        self.assert_refused("configuration keys or values: rustfmt")

    def test_disabling_explicit_abi_formatting_is_rejected(self):
        self.replace("rustfmt.toml", "force_explicit_abi = true", "force_explicit_abi = false")
        self.assert_refused("configuration keys or values: rustfmt")

    def test_unknown_clippy_key_is_rejected(self):
        with (self.root / "clippy.toml").open("a", encoding="utf-8") as output:
            output.write("\nunknown-clippy-policy = true\n")
        self.assert_refused("configuration keys or values: clippy")

    def test_blanket_test_unwrap_exemption_is_rejected(self):
        self.replace("clippy.toml", "allow-unwrap-in-tests = false", "allow-unwrap-in-tests = true")
        self.assert_refused("configuration keys or values: clippy")

    def test_configuration_parser_uses_frozen_bytes_instead_of_rereading(self):
        snapshot = {name: (self.root / name).read_bytes() for name in STRICT.CONFIG_FILES}
        expected = STRICT.read_configuration(self.root, snapshot)
        self.replace("clippy.toml", "allow-unwrap-in-tests = false", "allow-unwrap-in-tests = true")
        self.assertEqual(STRICT.read_configuration(self.root, snapshot), expected)
        self.assert_refused("configuration keys or values: clippy")


class ExplicitFixtureAdmissionTests(unittest.TestCase):
    def test_runner_delivers_product_admission_error_as_incomplete_receipt(self):
        class ProductIncomplete(RuntimeError):
            pass

        def refuse(root, toolchain, nextest, lane):
            self.assertEqual((root, toolchain, nextest, lane), (ROOT, owned, executable, "portable"))
            raise ProductIncomplete("pinned executable differs")

        with tempfile.TemporaryDirectory() as directory:
            owned = Path(directory).resolve()
            executable = owned / "nextest"
            executable.touch()
            receipt = owned / "receipt.json"
            product = SimpleNamespace(admit_tools=refuse, ENV=SimpleNamespace(Incomplete=ProductIncomplete))
            with (patch.dict(sys.modules, {"verify": product}),
                  patch.object(STRICT.ENV, "require_cargo_context", return_value={}),
                  patch.object(STRICT.ENV, "smoke") as smoke,
                  redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO())):
                status = STRICT.main(["--fixtures", "--fixture-toolchain-dir", str(owned),
                                      "--fixture-nextest", str(executable), "--json", str(receipt)])
            smoke.assert_not_called()
            self.assertEqual(status, 1)
            report = json.loads(receipt.read_text())
            self.assertEqual(report["status"], "incomplete")
            self.assertEqual(report["error"], "pinned executable differs")
            self.assertNotIn("fixtures", report)

    def test_runner_requires_both_paths_and_the_fixture_lane(self):
        for args in (
            ["--fixtures", "--fixture-toolchain-dir", "runner"],
            ["--fixture-toolchain-dir", "runner", "--fixture-nextest", "nextest"],
            ["--fixtures", "--workspace", "--fixture-toolchain-dir", "runner", "--fixture-nextest", "nextest"],
        ):
            with self.subTest(args=args), redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as error:
                    STRICT.main(args)
                self.assertEqual(error.exception.code, 2)


class FixtureProfileConstructionTests(unittest.TestCase):
    """Observe the generated graph at its execution boundary, without Cargo."""

    class Observed(Exception):
        """Stop after inspecting the actual generated fixture manifest."""

    def observe(self, work):
        fixture = work / "fixture"
        parsed = tomllib.loads((fixture / "Cargo.toml").read_text())
        packages = ({parsed["package"]["name"]} if "package" in parsed else {
            tomllib.loads((fixture / member / "Cargo.toml").read_text())["package"]["name"]
            for member in parsed["workspace"]["members"]
        })
        overrides = parsed["profile"]["test"]["package"]
        self.assertTrue(set(overrides).issubset(packages),
                        "Every profile override must identify a package in the fixture graph")
        self.assertEqual(list(overrides.values()), [{"debug": 0}])
        original = tomllib.loads((ROOT / "policy/rust-workspace.toml").read_text())
        self.assertEqual(parsed["profile"]["release"], original["profile"]["release"])
        self.assertEqual(parsed["profile"]["verify-release"], original["profile"]["verify-release"])
        self.assertEqual(parsed["workspace"]["lints"], original["workspace"]["lints"])
        raise self.Observed()

    def inputs(self):
        return {name: (ROOT / name).read_bytes()
                for name in (*STRICT.CONFIG_FILES, ".cargo/config.toml")}

    def test_single_package_fixture_profiles_apply_to_its_actual_graph(self):
        def boundary(metadata, work, command, extensions):
            self.observe(work)
        with patch.object(STRICT, "fixture_command", side_effect=boundary):
            with self.assertRaises(self.Observed):
                STRICT.qualify_fixtures(ROOT, {}, {}, {}, self.inputs())

    def test_pure_role_fixture_profiles_apply_to_its_actual_graph(self):
        def boundary(toolchain, work, command):
            self.observe(work)
        metadata = {"tools": {"rustc": {"path": "/admitted/toolchain/bin/rustc"}}}
        with patch.object(STRICT.ENV, "sandbox_command", side_effect=boundary):
            with self.assertRaises(self.Observed):
                STRICT.qualify_pure_api_fixtures(ROOT, metadata, {}, self.inputs())


class CloneFixtureConstructionTests(unittest.TestCase):
    """Check fixture construction only; actual lint behavior requires Clippy."""

    def test_controls_preserve_required_owned_outputs(self):
        healthy, negatives = STRICT.clone_policy_controls()
        self.assertIn("(value.clone(), value)", healthy)
        self.assertIn("pub const fn copy_tick", healthy)
        self.assertEqual(len(negatives), 2)
        self.assertEqual(len({label for label, _, _ in negatives}), 2)
        for _, source, diagnostic in negatives:
            self.assertIn("(value.clone(), value)", source)
            self.assertEqual(diagnostic, "clippy::clone_on_copy")
            self.assertNotEqual(source, healthy)
        self.assertIn("value.clone()", negatives[0][1].split("pub fn two_owned")[0])
        self.assertIn("Clone::clone(&value)", negatives[1][1])


class FutureFixtureConstructionTests(unittest.TestCase):
    """Controls preserve deliberate cancellation, not proof of async execution."""

    def test_only_implicit_discard_changes_and_diagnostic_is_specific(self):
        healthy, negatives = STRICT.future_policy_controls()
        self.assertEqual(len(negatives), 1)
        label, negative, diagnostic = negatives[0]
        self.assertEqual(label, "future-implicit-discard-negative")
        self.assertEqual(diagnostic, "clippy::let_underscore_future")
        self.assertEqual(healthy.count("drop(future);"), 1)
        self.assertEqual(negative, healthy.replace("drop(future);", "let _ = future;", 1))
        self.assertIn("pub fn forward_future", healthy)
        self.assertIn("pub fn forward_future", negative)
        self.assertNotIn("tokio", healthy)
        self.assertEqual(STRICT.with_control(healthy).count(healthy), 1)


class WorkspaceAdoptionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-adoption-control-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        fragment = (ROOT / "policy/rust-workspace.toml").read_text(encoding="utf-8")
        self.policy = tomllib.loads(fragment)
        (self.root / "Cargo.toml").write_text(
            '[workspace]\nmembers = ["engine", "broker"]\nresolver = "3"\n' + fragment,
            encoding="utf-8",
        )
        self.packages = []
        for name in ("engine", "broker"):
            directory = self.root / name
            directory.mkdir()
            manifest = directory / "Cargo.toml"
            manifest.write_text(
                f'[package]\nname = "{name}"\nversion = "0.0.0"\n'
                '[lints]\nworkspace = true\n',
                encoding="utf-8",
            )
            self.packages.append({"id": name, "name": name, "manifest_path": str(manifest)})
        self.metadata = {"tools": {"cargo": {"path": "/admitted/cargo"}}}

    def result(self, packages=None, members=None):
        return {
            "command": ["/admitted/cargo", "metadata"],
            "exit_code": 0,
            "failure": None,
            "output": json.dumps({
                "workspace_members": ["engine", "broker"] if members is None else members,
                "packages": self.packages if packages is None else packages,
            }),
        }

    def test_every_declared_member_inherits_in_the_healthy_neighbor(self):
        with patch.object(STRICT.ENV, "run", return_value=self.result()) as run:
            result = STRICT.require_workspace_adoption(self.root, self.policy, self.metadata)
        self.assertEqual({entry["path"] for entry in result["members"]},
                         {"engine/Cargo.toml", "broker/Cargo.toml"})
        run.assert_called_once_with(
            ["/admitted/cargo", "metadata", "--no-deps", "--frozen", "--format-version", "1"],
            cwd=self.root,
        )

    def test_second_member_cannot_silently_omit_lint_inheritance(self):
        manifest = self.root / "broker/Cargo.toml"
        manifest.write_text('[package]\nname = "broker"\nversion = "0.0.0"\n', encoding="utf-8")
        with patch.object(STRICT.ENV, "run", return_value=self.result()):
            with self.assertRaisesRegex(STRICT.ENV.Incomplete, "inherit all workspace lints: broker"):
                STRICT.require_workspace_adoption(self.root, self.policy, self.metadata)

    def test_missing_application_workspace_is_incomplete_before_cargo(self):
        (self.root / "Cargo.toml").unlink()
        with patch.object(STRICT.ENV, "run") as run:
            with self.assertRaisesRegex(STRICT.ENV.Incomplete, "No application Cargo workspace"):
                STRICT.require_workspace_adoption(self.root, self.policy, self.metadata)
        run.assert_not_called()

    def test_empty_metadata_selection_is_incomplete(self):
        with patch.object(STRICT.ENV, "run", return_value=self.result(packages=[], members=[])):
            with self.assertRaisesRegex(STRICT.ENV.Incomplete, "selection is empty or incomplete"):
                STRICT.require_workspace_adoption(self.root, self.policy, self.metadata)

    def test_member_omitted_from_metadata_packages_is_incomplete(self):
        with patch.object(STRICT.ENV, "run", return_value=self.result(packages=self.packages[:1])):
            with self.assertRaisesRegex(STRICT.ENV.Incomplete, "selection is empty or incomplete"):
                STRICT.require_workspace_adoption(self.root, self.policy, self.metadata)


class ToolOutcomeTests(unittest.TestCase):
    @staticmethod
    def result(output, *, exit_code=0, failure=None):
        return {"command": ["admitted-tool"], "output": output,
                "exit_code": exit_code, "failure": failure}

    def test_clean_output_is_a_healthy_control(self):
        output = "Checking warning_controls v0.0.0\nFinished successfully\n"
        self.assertEqual(STRICT.require_warning_free(self.result(output)), output.strip())

    def test_successful_exit_with_native_diagnostic_is_rejected(self):
        for output in (
            "Warning: Unknown configuration option `unreviewed`\n",
            "warning[unknown_lints]: unknown lint `unreviewed`\n",
            "  warning: configuration setting was ignored\n",
        ):
            with self.subTest(output=output):
                with self.assertRaisesRegex(STRICT.ENV.Incomplete, "success with warnings"):
                    STRICT.require_warning_free(self.result(output))

    def test_nonzero_exit_is_rejected_without_requiring_a_warning(self):
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "Command failed"):
            STRICT.require_warning_free(self.result("fatal fixture rejection", exit_code=7))

    def test_timeout_is_rejected_even_when_leader_returned_zero(self):
        with self.assertRaisesRegex(STRICT.ENV.Incomplete, "wall timeout"):
            STRICT.require_warning_free(self.result("", failure="wall timeout (90s)"))


if __name__ == "__main__":
    unittest.main()
