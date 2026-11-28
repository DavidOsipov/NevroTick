"""Independent SBOM expectations through the real offline generator boundary.

Fixtures contain only locally owned path packages. Real admitted Cargo and
cargo-cyclonedx run in the normal cleared-environment network sandbox; only the
environment-inspection result is reused from the real repository for temp roots.
"""

from collections.abc import Callable
import copy
import errno
import hashlib
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("sbom_controls", ROOT / "scripts/generate-sbom.py")
SBOM = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SBOM)


def valid_bom():
    return {
        "bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1,
        "metadata": {
            "component": {"type": "application", "name": "root-control", "version": "1.0.0", "bom-ref": "root"},
            "properties": [{"name": "cdx:rustc:sbom:target:triple", "value": "x86_64-pc-windows-msvc"}],
        },
        "components": [{"type": "library", "name": "normal-control", "version": "1.0.0", "bom-ref": "normal"}],
        "dependencies": [{"ref": "root", "dependsOn": ["normal"]}, {"ref": "normal", "dependsOn": []}],
    }


class BomStructureControls(unittest.TestCase):
    def test_identified_connected_graph_is_a_healthy_control(self):
        SBOM.validate_bom(valid_bom())

    def test_dangling_dependency_and_missing_root_edges_are_rejected(self):
        for edges in ([{"ref": "root", "dependsOn": ["missing"]}],
                      [{"ref": "normal", "dependsOn": []}], []):
            with self.subTest(edges=edges):
                bom = valid_bom()
                bom["dependencies"] = edges
                with self.assertRaises(SBOM.ENV.Incomplete):
                    SBOM.validate_bom(bom)

    def test_duplicate_component_identity_is_rejected(self):
        bom = valid_bom()
        bom["components"].append(copy.deepcopy(bom["components"][0]))
        with self.assertRaises(SBOM.ENV.Incomplete):
            SBOM.validate_bom(bom)

    def test_malformed_or_unidentified_bom_is_rejected(self):
        for mutation in ({"specVersion": "1.3"}, {"bomFormat": "other"},
                         {"version": True}, {"metadata": {}}, {"version": 0}):
            with self.subTest(mutation=mutation):
                bom = valid_bom()
                bom.update(mutation)
                with self.assertRaises(SBOM.ENV.Incomplete):
                    SBOM.validate_bom(bom)

    def test_raw_consumed_shapes_fail_with_bounded_incomplete(self) -> None:
        for field, value, diagnostic in (
            ("metadata", [], "root crate"),
            ("metadata", {"component": []}, "root crate"),
            ("components", {}, "components must be an array"),
            ("components", [False], "identity"),
            ("components", [{"name": [], "version": "1.0", "bom-ref": "dep"}], "identity"),
            ("dependencies", [{"ref": "root", "dependsOn": "normal"}], "edge list"),
            ("dependencies", [{"ref": [], "dependsOn": []}], "reference"),
            ("dependencies", [{"ref": "root", "dependsOn": [[]]}], "reference"),
        ):
            with self.subTest(field=field, value=value):
                raw: bytes = json.dumps({**valid_bom(), field: value}).encode("utf-8")
                with self.assertRaisesRegex(SBOM.ENV.Incomplete, diagnostic):
                    SBOM.decode_report(raw)
        bom: dict = valid_bom()
        bom["components"][0]["components"] = [{"bom-ref": []}]
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "nested component reference"):
            SBOM.decode_report(json.dumps(bom).encode("utf-8"))
        bom["components"][0]["components"] = [{"bom-ref": "child"}]
        bom["dependencies"][0]["dependsOn"].append("child")
        self.assertEqual(SBOM.decode_report(json.dumps(bom).encode("utf-8")), bom)

    def test_absent_product_source_does_not_create_output_or_admit_tools(self):
        with tempfile.TemporaryDirectory(prefix="sbom-no-source-") as temporary:
            area = Path(temporary)
            root, output = area / "checkout", area / "output"
            root.mkdir()
            with patch.object(SBOM.ENV, "inspect") as inspect:
                with self.assertRaisesRegex(SBOM.ENV.Incomplete, "pending"):
                    SBOM.generate(root, output, [], False)
                inspect.assert_not_called()
            self.assertFalse(output.exists())


class ReportAdmissionControls(unittest.TestCase):
    def test_completed_directory_publication_never_replaces_existing_output(self) -> None:
        with tempfile.TemporaryDirectory(prefix="sbom-no-replace-", dir="/tmp") as temporary:
            parent: Path = Path(temporary)
            staged: Path = parent / "staged"
            output: Path = parent / "output"
            staged.mkdir()
            output.mkdir()
            destination_inode: int = output.stat().st_ino
            with self.assertRaises(OSError) as caught:
                SBOM.publish_new_directory(staged, output)
            self.assertEqual(caught.exception.errno, errno.EEXIST)
            self.assertEqual(output.stat().st_ino, destination_inode)
            self.assertEqual(list(output.iterdir()), [])
            self.assertTrue(staged.is_dir())

    def test_completed_publication_survives_parent_close_error(self) -> None:
        with tempfile.TemporaryDirectory(prefix="sbom-published-close-", dir="/tmp") as temporary:
            parent: Path = Path(temporary)
            staged: Path = parent / "staged"
            output: Path = parent / "output"
            staged.mkdir()
            (staged / "accepted").write_bytes(b"complete")
            native_close: Callable[[int], None] = SBOM.os.close

            def close_then_fail(descriptor: int) -> None:
                native_close(descriptor)
                raise OSError(errno.EIO, "injected close error after publication")

            with patch.object(SBOM.os, "close", new=close_then_fail):
                SBOM.publish_new_directory(staged, output)
            self.assertFalse(staged.exists())
            self.assertEqual((output / "accepted").read_bytes(), b"complete")

    def test_exact_byte_budget_has_a_healthy_neighbor_and_rejects_one_more_byte(self):
        with tempfile.TemporaryDirectory(prefix="sbom-report-budget-", dir="/tmp") as temporary:
            report = Path(temporary) / "component.cdx.json"
            report.write_bytes(b"1234")
            with patch.object(SBOM, "MAX_REPORT_BYTES", 4):
                self.assertEqual(SBOM.read_report(report, 4), b"1234")
                with self.assertRaises(SBOM.ENV.Incomplete):
                    SBOM.read_report(report, 3)
                report.write_bytes(b"12345")
                with self.assertRaises(SBOM.ENV.Incomplete):
                    SBOM.read_report(report, 10)

    def test_symlink_and_directory_cannot_be_consumed_as_reports(self):
        with tempfile.TemporaryDirectory(prefix="sbom-report-kind-", dir="/tmp") as temporary:
            root = Path(temporary)
            report, alias = root / "component.cdx.json", root / "linked.cdx.json"
            report.write_bytes(b"{}")
            alias.symlink_to(report)
            for path in (alias, root):
                with self.subTest(path=path.name), self.assertRaises(SBOM.ENV.Incomplete):
                    SBOM.read_report(path, 1024)

    def test_report_requires_complete_utf8_and_finite_numbers(self) -> None:
        bom: dict = {**valid_bom(), "description": 'Example [ } says "λ"'}
        text: str = json.dumps(bom, ensure_ascii=False)
        original: bytes = text.encode("utf-8")
        self.assertEqual(SBOM.decode_report(original), bom)
        for malformed in (text.encode("utf-16"), b"\xef\xbb\xbf" + original,
                          original[:-1] + b',"description2":"\xff"}', original + b"{}"):
            with self.subTest(malformed=malformed), self.assertRaisesRegex(SBOM.ENV.Incomplete, "UTF-8"):
                SBOM.decode_report(malformed)
        for number in (b"NaN", b"Infinity", b"-Infinity", b"1e999"):
            with self.subTest(number=number), self.assertRaisesRegex(SBOM.ENV.Incomplete, "nonfinite"):
                SBOM.decode_report(original[:-1] + b',"score":' + number + b"}")

    def test_exact_depth_bound_ignores_punctuation_inside_escaped_strings(self) -> None:
        within: str = '{"description":["[}\\\""]}'
        over: str = '{"description":[["[}\\\""]]}'
        with patch.object(SBOM, "MAX_REPORT_DEPTH", 2):
            SBOM.bound_report_structure(within)
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "nesting bound"):
                SBOM.bound_report_structure(over)
        SBOM.bound_report_structure("[" * 64 + "0" + "]" * 64)
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "nesting bound"):
            SBOM.bound_report_structure("[" * 65 + "0" + "]" * 65)

    def test_exact_node_bound_counts_keys_containers_and_scalar_values(self) -> None:
        within: str = '{"nodes":[1,"two",null]}'
        over: str = '{"nodes":[1,"two",null,false]}'
        with patch.object(SBOM, "MAX_REPORT_NODES", 6):
            SBOM.bound_report_structure(within)
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "node bound"):
                SBOM.bound_report_structure(over)
        SBOM.bound_report_structure("[" + ",".join(["0"] * 262_143) + "]")
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "node bound"):
            SBOM.bound_report_structure("[" + ",".join(["0"] * 262_144) + "]")

    def test_exact_number_token_limit_has_a_healthy_neighbor(self) -> None:
        prefix: bytes = json.dumps(valid_bom(), separators=(",", ":")).encode("utf-8")[:-1]
        within: bytes = prefix + b',"sequence":' + b"1" * 128 + b"}"
        over: bytes = prefix + b',"sequence":' + b"1" * 129 + b"}"
        self.assertEqual(SBOM.decode_report(within)["sequence"], int("1" * 128))
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "number length"):
            SBOM.decode_report(over)


class ActualCargoSbomControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.admitted_environment = SBOM.ENV.inspect(ROOT)
        cls.toolchain = Path(cls.admitted_environment["tools"]["rustc"]["path"]).parent.parent

    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="nevrotick-sbom-control-", dir="/tmp")
        self.addCleanup(temporary.cleanup)
        self.area = Path(temporary.name)
        self.work = self.area / "work"
        self.root = self.work / "fixture"
        (self.root / "src").mkdir(parents=True)
        (self.work / "cargo-home").mkdir()
        for name in ("policy/sbom.toml", "policy/tool-manifest.json", ".cargo/config.toml", "rust-toolchain.toml"):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, path)
        subprocess.run(["git", "init", "--quiet", str(self.root)], check=True, capture_output=True, timeout=10)
        for name in ("normal", "build", "dev", "optional", "windows-only", "unix-only"):
            self.package(name)
        self.manifest = '''[package]
name = "independent-sbom-root"
version = "0.1.0"
edition = "2024"
license = "GPL-2.0-only"
[workspace]
resolver = "3"
exclude = ["deps/normal", "deps/build", "deps/dev", "deps/optional", "deps/windows-only", "deps/unix-only", "deps/switch", "deps/branch-windows", "deps/branch-unix"]
[dependencies]
control-normal = { path = "deps/normal", version = "=0.1.0" }
control-optional = { path = "deps/optional", version = "=0.1.0", optional = true }
[build-dependencies]
control-build = { path = "deps/build", version = "=0.1.0" }
[dev-dependencies]
control-dev = { path = "deps/dev", version = "=0.1.0" }
[target.'cfg(windows)'.dependencies]
control-windows-only = { path = "deps/windows-only", version = "=0.1.0" }
[target.'cfg(unix)'.dependencies]
control-unix-only = { path = "deps/unix-only", version = "=0.1.0" }
[features]
extra = ["dep:control-optional"]
'''
        (self.root / "Cargo.toml").write_text(self.manifest, encoding="utf-8")
        (self.root / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")
        (self.root / "build.rs").write_text(
            'fn main() { std::fs::write("BUILD_SCRIPT_EXECUTED", "unexpected").unwrap(); }\n',
            encoding="utf-8",
        )
        self.lock()

    def package(self, name, extra=""):
        path = self.root / "deps" / name
        (path / "src").mkdir(parents=True)
        (path / "Cargo.toml").write_text(
            f'[package]\nname = "control-{name}"\nversion = "0.1.0"\nedition = "2024"\n'
            f'license = "GPL-2.0-only"\n{extra}', encoding="utf-8",
        )
        (path / "src/lib.rs").write_text("pub fn control() {}\n", encoding="utf-8")

    def lock(self):
        command = SBOM.ENV.sandbox_command(self.toolchain, self.work, ["cargo", "generate-lockfile", "--offline"])
        SBOM.ENV.require_ok(SBOM.ENV.run(command, cwd=ROOT, timeout=30))

    def generate(self, output_name, features=()):
        output = self.area / output_name
        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment):
            SBOM.generate(self.root, output, list(features), False)
        boms = [json.loads(path.read_text()) for path in output.rglob("*.cdx.json")]
        self.assertEqual(len(boms), 1, "Only the independently selected root is a workspace member")
        self.assertEqual(boms[0]["metadata"]["component"]["name"], "independent-sbom-root")
        scope = json.loads((output / "sbom-inputs.json").read_text())["scope"]
        self.assertIn("Rust dependency inventory only", scope)
        self.assertIn("built, signed and directly distributed MSIX", scope)
        self.assertIn("installed payload", scope)
        self.assertNotIn("Store", scope)
        return boms[0]

    def add_second_workspace_member(self):
        member = self.root / "member-two"
        (member / "src").mkdir(parents=True)
        (member / "Cargo.toml").write_text(
            '[package]\nname = "independent-second-root"\nversion = "0.1.0"\n'
            'edition = "2024"\nlicense = "GPL-2.0-only"\n', encoding="utf-8",
        )
        (member / "src/lib.rs").write_text("pub fn second_control() {}\n", encoding="utf-8")
        (self.root / "Cargo.toml").write_text(self.manifest.replace(
            '[workspace]\n', '[workspace]\nmembers = ["member-two"]\n',
        ), encoding="utf-8")
        self.lock()

    def test_every_actual_workspace_member_has_exactly_one_inventory(self):
        self.add_second_workspace_member()
        output = self.area / "two-member-control"
        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment):
            SBOM.generate(self.root, output, [], False)
        boms = [json.loads(path.read_text()) for path in output.rglob("*.cdx.json")]
        self.assertEqual(len(boms), 2)
        self.assertEqual(
            {bom["metadata"]["component"]["name"] for bom in boms},
            {"independent-sbom-root", "independent-second-root"},
        )
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_missing_duplicate_and_dependency_root_reports_are_withheld(self):
        self.add_second_workspace_member()
        native_run = SBOM.ENV.run
        for mutation in ("omitted", "duplicated", "dependency-root"):
            output = self.area / ("rejected-" + mutation)
            reached_generator = []

            def corrupt_emission(command, **kwargs):
                result = native_run(command, **kwargs)
                if ("--" in command and "/tools/cargo-cyclonedx" in command[command.index("--") + 1:]
                        and result["exit_code"] == 0):
                    reached_generator.append(True)
                    fixture = Path(command[command.index("--bind") + 1]) / "fixture"
                    reports = {json.loads(path.read_text())["metadata"]["component"]["name"]: path
                               for path in fixture.rglob("*.cdx.json")}
                    self.assertEqual(set(reports), {"independent-sbom-root", "independent-second-root"})
                    report = reports["independent-second-root"]
                    if mutation == "omitted":
                        report.unlink()
                    elif mutation == "duplicated":
                        (fixture / "duplicated-root.cdx.json").write_bytes(report.read_bytes())
                    else:
                        # A dependency is a real package in the graph, but it
                        # cannot replace the intended workspace member's BOM.
                        report.write_text(json.dumps({
                            "bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1,
                            "metadata": {"component": {
                                "type": "library", "name": "control-normal",
                                "version": "0.1.0", "bom-ref": "replacement",
                            }},
                            "dependencies": [{"ref": "replacement", "dependsOn": []}],
                        }), encoding="utf-8")
                return result

            with self.subTest(mutation=mutation), \
                 patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
                 patch.object(SBOM.ENV, "run", side_effect=corrupt_emission):
                with self.assertRaisesRegex(SBOM.ENV.Incomplete, "workspace member"):
                    SBOM.generate(self.root, output, [], False)
            self.assertEqual(reached_generator, [True], "Fault must reach actual successful generator emission")
            self.assertFalse(output.exists(), "Partial, duplicate or wrong-root inventory must never become output")
            self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_actual_windows_graph_and_optional_feature_rows(self):
        before = SBOM.source_snapshot(self.root)
        expected = {"control-normal": "required", "control-build": "excluded", "control-windows-only": "required"}
        for name, features in (("optional-off", []), ("optional-on", ["extra"])):
            with self.subTest(features=features):
                bom = self.generate(name, features)
                wanted = expected | ({"control-optional": "required"} if features else {})
                self.assertEqual({component["name"]: component["scope"] for component in bom["components"]}, wanted)
                self.assertIn({"name": "cdx:rustc:sbom:target:triple", "value": "x86_64-pc-windows-msvc"},
                              bom["metadata"]["properties"])
                self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())
                self.assertEqual(SBOM.source_snapshot(self.root), before)

    def test_actual_emission_requires_unambiguous_report_before_output(self) -> None:
        self.add_second_workspace_member()
        native_run = SBOM.ENV.run
        emissions: list[dict[str, bytes]] = []
        rejected_tree_calls: list[list[str]] = []

        def generate(output_name: str, *, duplicate: bool) -> Path:
            output: Path = self.area / output_name

            def inspect_emission(command: list[str], **kwargs: object) -> dict:
                result: dict = native_run(command, **kwargs)
                if "--" not in command or result["exit_code"] != 0:
                    return result
                inner: list[str] = command[command.index("--") + 1:]
                if duplicate and "tree" in inner:
                    rejected_tree_calls.append(inner)
                if "/tools/cargo-cyclonedx" in inner:
                    fixture: Path = Path(command[command.index("--bind") + 1]) / "fixture"
                    reports: list[Path] = list(fixture.rglob("*.cdx.json"))
                    self.assertEqual(len(reports), 2)
                    originals: dict[str, bytes] = {
                        report.relative_to(fixture).as_posix(): report.read_bytes() for report in reports
                    }
                    emissions.append(originals)
                    if duplicate:
                        report: Path = reports[-1]
                        original: bytes = originals[report.relative_to(fixture).as_posix()]
                        self.assertTrue(original.startswith(b"{"))
                        report.write_bytes(b'{"ver\\u0073ion":999,' + original[1:])
                return result

            with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
                 patch.object(SBOM.ENV, "run", side_effect=inspect_emission):
                if duplicate:
                    with self.assertRaisesRegex(SBOM.ENV.Incomplete, "duplicate"):
                        SBOM.generate(self.root, output, [], False)
                else:
                    SBOM.generate(self.root, output, [], False)
            return output

        rejected: Path = generate("duplicate-field", duplicate=True)
        self.assertEqual(len(rejected_tree_calls), 1, "One healthy report was checked before the refusal")
        self.assertFalse(rejected.exists())
        healthy: Path = generate("unambiguous", duplicate=False)
        self.assertEqual(len(emissions), 2, "Both controls must reach successful generator emission")
        retained: dict[str, bytes] = {report.relative_to(healthy).as_posix(): report.read_bytes()
                                      for report in healthy.rglob("*.cdx.json")}
        self.assertEqual(retained, emissions[-1])
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_write_failures_leave_no_output_and_a_healthy_retry_preserves_emission(self) -> None:
        self.add_second_workspace_member()
        before: dict[str, bytes] = SBOM.source_snapshot(self.root)
        native_run: Callable[..., dict] = SBOM.ENV.run
        native_write_bytes: Callable[[Path, bytes], int] = Path.write_bytes
        native_write_text: Callable[..., int] = Path.write_text
        emissions: list[dict[str, bytes]] = []

        def inspect_emission(command: list[str], **kwargs: object) -> dict:
            result: dict = native_run(command, **kwargs)
            if ("--" in command and result["exit_code"] == 0
                    and "/tools/cargo-cyclonedx" in command[command.index("--") + 1:]):
                fixture: Path = Path(command[command.index("--bind") + 1]) / "fixture"
                reports: list[Path] = list(fixture.rglob("*.cdx.json"))
                self.assertEqual(len(reports), 2)
                emissions.append({report.relative_to(fixture).as_posix(): report.read_bytes()
                                  for report in reports})
            return result

        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
             patch.object(SBOM.ENV, "run", side_effect=inspect_emission):
            failure: str
            for failure in ("report", "receipt"):
                with self.subTest(failure=failure):
                    output: Path = self.area / ("failed-" + failure)
                    children_before: set[Path] = set(self.area.iterdir())
                    injected: list[str] = []
                    completed_reports: list[Path] = []
                    report_writes: list[Path] = []

                    def fail_report(path: Path, data: bytes) -> int:
                        if path.is_relative_to(self.area) and path.name.endswith(".cdx.json"):
                            report_writes.append(path)
                            if failure == "report" and len(report_writes) == 2:
                                injected.append("report")
                                native_write_bytes(path, data[:max(1, len(data) // 2)])
                                raise OSError("injected partial report write")
                            written: int = native_write_bytes(path, data)
                            completed_reports.append(path)
                            return written
                        return native_write_bytes(path, data)

                    def fail_receipt(path: Path, data: str, **kwargs: object) -> int:
                        if (failure == "receipt" and not injected and path.is_relative_to(self.area)
                                and path.name == "sbom-inputs.json"):
                            injected.append("receipt")
                            native_write_text(path, "partial", **kwargs)
                            raise OSError("injected partial receipt write")
                        return native_write_text(path, data, **kwargs)

                    with patch.object(Path, "write_bytes", new=fail_report), \
                         patch.object(Path, "write_text", new=fail_receipt):
                        with self.assertRaisesRegex(OSError, "injected partial"):
                            SBOM.generate(self.root, output, [], False)
                    self.assertEqual(injected, [failure], "Fault must reach the intended output write")
                    self.assertEqual(len(report_writes), 2)
                    self.assertEqual(len(completed_reports), 1 if failure == "report" else 2,
                                     "The first report must finish before the injected second-write fault")
                    self.assertFalse(output.exists())
                    self.assertEqual(set(self.area.iterdir()), children_before,
                                     "A failed write must leave no final output or owned staging directory")

            healthy: Path = self.area / "healthy-after-write-failures"
            children_before_healthy: set[Path] = set(self.area.iterdir())
            with patch("builtins.print", side_effect=OSError("injected postcommit status failure")):
                SBOM.generate(self.root, healthy, [], False)
            self.assertEqual(set(self.area.iterdir()), children_before_healthy | {healthy},
                             "Successful publication must remove its owned staging directory")

        self.assertEqual(len(emissions), 3, "Each case must reach the pinned generator")
        retained: dict[str, bytes] = {report.relative_to(healthy).as_posix(): report.read_bytes()
                                      for report in healthy.rglob("*.cdx.json")}
        self.assertEqual(retained, emissions[-1])
        receipt: dict = json.loads((healthy / "sbom-inputs.json").read_text())
        self.assertEqual(receipt["sbom_sha256"],
                         {name: hashlib.sha256(data).hexdigest() for name, data in retained.items()})
        self.assertEqual(SBOM.source_snapshot(self.root), before)
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_source_drift_after_receipt_write_is_withheld(self) -> None:
        self.add_second_workspace_member()
        output: Path = self.area / "stale-after-staging"
        children_before: set[Path] = set(self.area.iterdir())
        source: Path = self.root / "src/main.rs"
        original: bytes = source.read_bytes()
        before: dict[str, bytes] = SBOM.source_snapshot(self.root)
        native_write_text: Callable[..., int] = Path.write_text
        staged_receipts: list[Path] = []

        def change_source_after_receipt(path: Path, data: str, **kwargs: object) -> int:
            written: int = native_write_text(path, data, **kwargs)
            if path.is_relative_to(self.area) and path.name == "sbom-inputs.json":
                staged_receipts.append(path)
                source.write_bytes(original + b"// changed while staging\n")
            return written

        try:
            with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
                 patch.object(Path, "write_text", new=change_source_after_receipt):
                with self.assertRaisesRegex(SBOM.ENV.Incomplete, "Source changed"):
                    SBOM.generate(self.root, output, [], False)
        finally:
            source.write_bytes(original)
        self.assertEqual(len(staged_receipts), 1, "The fault must follow a complete staged receipt")
        self.assertFalse(output.exists())
        self.assertEqual(set(self.area.iterdir()), children_before)
        self.assertEqual(SBOM.source_snapshot(self.root), before)
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_generator_scratch_cleanup_fails_before_output_publication(self) -> None:
        self.add_second_workspace_member()
        output: Path = self.area / "failed-scratch-cleanup"
        children_before: set[Path] = set(self.area.iterdir())
        native_temporary: Callable[..., tempfile.TemporaryDirectory] = SBOM.tempfile.TemporaryDirectory

        class FailAfterCleanup:
            def __init__(self, *args: object, **kwargs: object) -> None:
                self.temporary: tempfile.TemporaryDirectory = native_temporary(*args, **kwargs)

            def __enter__(self) -> str:
                return self.temporary.__enter__()

            def __exit__(self, kind: object, error: object, traceback: object) -> bool:
                self.temporary.__exit__(kind, error, traceback)
                if kind is None:
                    raise OSError("injected generator scratch cleanup failure")
                return False

        def cleanup_fault(*args: object, **kwargs: object) -> object:
            if kwargs.get("prefix") == "nevrotick-sbom-":
                return FailAfterCleanup(*args, **kwargs)
            return native_temporary(*args, **kwargs)

        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
             patch.object(SBOM.tempfile, "TemporaryDirectory", new=cleanup_fault):
            with self.assertRaisesRegex(OSError, "injected generator scratch cleanup failure"):
                SBOM.generate(self.root, output, [], False)
        self.assertFalse(output.exists())
        self.assertEqual(set(self.area.iterdir()), children_before)
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_target_conditional_feature_leakage_is_rejected_without_output(self):
        self.package("branch-windows")
        self.package("branch-unix")
        self.package("switch", '''[dependencies]
control-branch-windows = { path = "../branch-windows", optional = true }
control-branch-unix = { path = "../branch-unix", optional = true }
[features]
windows = ["dep:control-branch-windows"]
unix = ["dep:control-branch-unix"]
''')
        manifest = self.manifest.replace(
            "[target.'cfg(windows)'.dependencies]\n",
            "[target.'cfg(windows)'.dependencies]\n"
            'control-switch = { path = "deps/switch", default-features = false, features = ["windows"] }\n',
        ).replace(
            "[target.'cfg(unix)'.dependencies]\n",
            "[target.'cfg(unix)'.dependencies]\n"
            'control-switch = { path = "deps/switch", default-features = false, features = ["unix"] }\n',
        )
        (self.root / "Cargo.toml").write_text(manifest, encoding="utf-8")
        self.lock()
        output = self.area / "rejected-leak"
        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "Cargo tree"):
                SBOM.generate(self.root, output, [], False)
        self.assertFalse(output.exists(), "Known false target inventory must never be published as successful output")
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())


if __name__ == "__main__":
    unittest.main()
