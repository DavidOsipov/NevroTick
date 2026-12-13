"""Independent SBOM expectations through the real offline generator boundary.

Fixtures contain only locally owned path packages. Real admitted Cargo and
cargo-cyclonedx run in the normal cleared-environment network sandbox; only the
environment-inspection result is reused from the real repository for temp roots.
"""

from collections import Counter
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
from typing import Any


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


def read_raw_producer_reports(output: Path) -> dict[str, bytes]:
    """Read the separate unchanged producer diagnostics by original report path."""
    directory: Path = output / "diagnostics/producer"
    return {path.relative_to(directory).as_posix().removesuffix(".raw"): path.read_bytes()
            for path in directory.rglob("*.raw")}


class BomStructureControls(unittest.TestCase):
    def test_cargo_metadata_root_must_be_an_object(self) -> None:
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "metadata object"):
            SBOM.cargo_package_graph([])

    def test_cargo_resolve_keeps_normal_build_and_shared_dev_packages(self) -> None:
        identities: dict[str, str] = {
            "root": "root-control", "shared": "shared-control", "build": "build-control",
            "transitive": "transitive-control", "dev-only": "dev-control",
        }
        graph: dict[str, Any] = {
            "packages": [{"id": package_id, "name": name, "version": "1.0.0"}
                         for package_id, name in identities.items()],
            "resolve": {"nodes": [
                {"id": "root", "deps": [
                    {"name": "shared-dev", "pkg": "shared", "dep_kinds": [{"kind": "dev"}]},
                    {"name": "shared-normal", "pkg": "shared", "dep_kinds": [{"kind": None}]},
                    {"name": "shared-alias", "pkg": "shared", "dep_kinds": [{"kind": None}]},
                    {"name": "build", "pkg": "build", "dep_kinds": [{"kind": "build"}]},
                    {"name": "dev-only", "pkg": "dev-only", "dep_kinds": [{"kind": "dev"}]},
                ]},
                {"id": "shared", "deps": [
                    {"name": "transitive", "pkg": "transitive", "dep_kinds": [{"kind": None}]},
                ]},
                {"id": "build", "deps": []},
                {"id": "transitive", "deps": []},
                {"id": "dev-only", "deps": []},
            ]},
        }
        packages: dict[str, tuple[str, str]]
        nodes: dict[str, Counter[str]]
        packages, nodes = SBOM.cargo_package_graph(graph)
        reached: dict[str, tuple[str, str]]
        edges: dict[str, Counter[str]]
        reached, edges = SBOM.reachable_member_graph(packages, nodes, "root")
        self.assertEqual(set(reached), {"root", "shared", "build", "transitive"})
        self.assertEqual(edges["root"], Counter({"shared": 2, "build": 1}))
        bom: dict[str, Any] = valid_bom()
        bom["components"] = [{"bom-ref": package_id, "name": identities[package_id], "version": "1.0.0"}
                             for package_id in ("shared", "build", "transitive")]
        bom["dependencies"] = [
            {"ref": "root", "dependsOn": ["shared", "shared", "build"]},
            {"ref": "shared", "dependsOn": ["transitive"]},
            {"ref": "build", "dependsOn": []},
            {"ref": "transitive", "dependsOn": []},
        ]
        SBOM.validate_bom(bom)
        SBOM.validate_report_graph(bom, reached, edges)
        for altered in (["shared", "build"], ["shared", "shared", "shared", "build"]):
            with self.subTest(altered=altered):
                invalid: dict[str, Any] = copy.deepcopy(bom)
                invalid["dependencies"][0]["dependsOn"] = altered
                SBOM.validate_bom(invalid)
                with self.assertRaisesRegex(SBOM.ENV.Incomplete, "Cargo graph"):
                    SBOM.validate_report_graph(invalid, reached, edges)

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


class ActiveTreeProjectionControls(unittest.TestCase):
    """Specify selected packages/edges independently of the projection code."""

    def setUp(self) -> None:
        self.root_id: str = "path+file:///work/fixture#root-control@1.0.0"
        self.a_id: str = "registry+https://github.com/rust-lang/crates.io-index#a-control@1.0.0"
        self.b_id: str = "registry+https://github.com/rust-lang/crates.io-index#b-control@1.0.0"
        self.off_id: str = "registry+https://github.com/rust-lang/crates.io-index#off-control@1.0.0"
        registry: str = "registry+https://github.com/rust-lang/crates.io-index"
        self.packages: dict[str, dict[str, Any]] = {}
        for package_id, name in ((self.root_id, "root-control"), (self.a_id, "a-control"),
                                 (self.b_id, "b-control"), (self.off_id, "off-control")):
            self.packages[package_id] = {
                "id": package_id, "name": name, "version": "1.0.0",
                "source": None if package_id == self.root_id else registry,
                "manifest_path": ("/work/fixture/Cargo.toml" if package_id == self.root_id
                                  else "/vendor/" + name + "/Cargo.toml"),
                "targets": [{"kind": ["bin" if package_id == self.root_id else "lib"]}],
            }
        self.tree: str = ("0root-control v1.0.0 (/work/fixture)\n"
                          "1a-control v1.0.0\n1b-control v1.0.0")
        self.normal_tree: str = ("0root-control v1.0.0 (/work/fixture)\n"
                                 "1a-control v1.0.0")
        self.bom: dict[str, Any] = {
            "bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1,
            "metadata": {"timestamp": "2026-11-29T00:00:00Z",
                         "tools": [{"vendor": "CycloneDX", "name": "cargo-cyclonedx",
                                    "version": "0.5.9"}],
                         "component": {"bom-ref": self.root_id, "name": "root-control",
                                       "version": "1.0.0", "type": "application", "scope": "required",
                                       "components": []},
                         "properties": [{"name": "cdx:rustc:sbom:target:triple",
                                         "value": "x86_64-pc-windows-msvc"}]},
            "components": [{"bom-ref": package_id, "name": name, "version": "1.0.0",
                            "type": "library", "scope": "excluded"}
                           for package_id, name in ((self.a_id, "a-control"),
                                                    (self.b_id, "b-control"),
                                                    (self.off_id, "off-control"))],
            "dependencies": [
                {"ref": self.root_id, "dependsOn": [self.a_id, self.b_id, self.off_id]},
                {"ref": self.a_id, "dependsOn": [self.b_id]},
                {"ref": self.b_id}, {"ref": self.off_id},
            ],
        }
        normal_ids: set[str]
        normal_edges: dict[str, set[str]]
        normal_ids, normal_edges = SBOM.parse_active_tree(
            self.normal_tree, self.root_id, self.packages)
        selected: set[str]
        edges: dict[str, set[str]]
        selected, edges = SBOM.parse_active_tree(self.tree, self.root_id, self.packages)
        self.scopes: dict[str, str] = SBOM.selected_component_scopes(
            normal_ids, normal_edges, selected, edges, self.packages, self.root_id)

    def test_selected_nodes_edges_and_scopes_follow_active_context(self) -> None:
        original: dict[str, Any] = copy.deepcopy(self.bom)
        selected: set[str]
        edges: dict[str, set[str]]
        selected, edges = SBOM.parse_active_tree(self.tree, self.root_id, self.packages)
        self.assertEqual(selected, {self.root_id, self.a_id, self.b_id})
        self.assertEqual(edges, {self.root_id: {self.a_id, self.b_id},
                                 self.a_id: set(), self.b_id: set()})
        encoded: bytes = SBOM.project_active_report(self.bom, selected, edges, self.scopes)
        report: dict[str, Any] = SBOM.decode_report(encoded)
        self.assertEqual(self.bom, original)
        self.assertEqual({component["bom-ref"] for component in report["components"]},
                         {self.a_id, self.b_id})
        self.assertEqual({component["bom-ref"]: component["scope"]
                          for component in report["components"]},
                         {self.a_id: "required", self.b_id: "excluded"})
        self.assertEqual(report["dependencies"], [
            {"ref": self.root_id, "dependsOn": [self.a_id, self.b_id]},
            {"ref": self.a_id, "dependsOn": []}, {"ref": self.b_id, "dependsOn": []},
        ])
        self.assertNotIn(self.off_id, encoded.decode("utf-8"))

    def test_dual_context_and_proc_macro_paths_use_runtime_reachability(self) -> None:
        dual_tree: str = ("0root-control v1.0.0 (/work/fixture)\n"
                          "1a-control v1.0.0\n2b-control v1.0.0\n"
                          "1b-control v1.0.0 (*)")
        dual_ids: set[str]
        dual_edges: dict[str, set[str]]
        dual_ids, dual_edges = SBOM.parse_active_tree(dual_tree, self.root_id, self.packages)
        normal_tree: str = ("0root-control v1.0.0 (/work/fixture)\n"
                            "1a-control v1.0.0\n2b-control v1.0.0")
        normal_ids: set[str]
        normal_edges: dict[str, set[str]]
        normal_ids, normal_edges = SBOM.parse_active_tree(
            normal_tree, self.root_id, self.packages)
        scopes: dict[str, str] = SBOM.selected_component_scopes(
            normal_ids, normal_edges, dual_ids, dual_edges, self.packages, self.root_id)
        self.assertEqual(scopes[self.b_id], "required", "The normal path wins over a build path")

        macro_id: str = "registry+https://github.com/rust-lang/crates.io-index#macro-control@1.0.0"
        packages: dict[str, dict[str, Any]] = copy.deepcopy(self.packages)
        packages[macro_id] = {
            "id": macro_id, "name": "macro-control", "version": "1.0.0",
            "source": "registry+https://github.com/rust-lang/crates.io-index",
            "manifest_path": "/vendor/macro-control/Cargo.toml",
            "targets": [{"kind": ["proc-macro"]}],
        }
        macro_tree: str = ("0root-control v1.0.0 (/work/fixture)\n"
                           "1macro-control v1.0.0 (proc-macro)\n"
                           "2b-control v1.0.0")
        macro_ids: set[str]
        macro_edges: dict[str, set[str]]
        macro_ids, macro_edges = SBOM.parse_active_tree(macro_tree, self.root_id, packages)
        runtime_ids: set[str]
        runtime_edges: dict[str, set[str]]
        runtime_ids, runtime_edges = SBOM.parse_active_tree(
            "0root-control v1.0.0 (/work/fixture)", self.root_id, packages)
        scopes: dict[str, str] = SBOM.selected_component_scopes(
            runtime_ids, runtime_edges, macro_ids, macro_edges, packages, self.root_id)
        self.assertEqual(scopes[macro_id], "excluded")
        self.assertEqual(scopes[self.b_id], "excluded",
                         "Normal descendants of a compile-time macro stay build-only")

    def test_generator_preserves_shared_package_scope_across_macro_features(self) -> None:
        """A shared package's host-only child stays excluded in the emitted report."""
        macro_id: str = "registry+https://github.com/rust-lang/crates.io-index#macro-control@1.0.0"
        packages: dict[str, dict[str, Any]] = copy.deepcopy(self.packages)
        packages[self.root_id]["targets"][0]["name"] = "root-control"
        packages[macro_id] = {**packages[self.a_id], "id": macro_id, "name": "macro-control",
                              "manifest_path": "/vendor/macro-control/Cargo.toml",
                              "targets": [{"kind": ["proc-macro"]}]}
        children: dict[str, list[str]] = {
            self.root_id: [self.a_id, macro_id], self.a_id: [self.b_id, self.off_id],
            macro_id: [self.a_id], self.b_id: [], self.off_id: [],
        }
        graph: dict[str, Any] = {
            "packages": list(packages.values()), "workspace_members": [self.root_id],
            "resolve": {"nodes": [{"id": owner, "deps": [
                {"pkg": child, "dep_kinds": [{"kind": None}]} for child in dependencies
            ]} for owner, dependencies in children.items()]},
        }
        bom: dict[str, Any] = copy.deepcopy(self.bom)
        bom["metadata"]["component"]["components"] = [{
            "bom-ref": self.root_id + " bin-target-0", "name": "root-control",
            "version": "1.0.0", "type": "application",
        }]
        bom["components"].append({"bom-ref": macro_id, "name": "macro-control",
                                  "version": "1.0.0", "type": "library"})
        bom["dependencies"] = [{"ref": owner, "dependsOn": dependencies}
                               for owner, dependencies in children.items()]
        producer: bytes = json.dumps(bom).encode("utf-8")

        # The two full shared expansions model the target and host feature sets.
        runtime_tree: str = ("0root-control v1.0.0 (/work/fixture)\n"
                             "1a-control v1.0.0\n2b-control v1.0.0\n")
        combined_tree: str = (runtime_tree + "1macro-control v1.0.0 (proc-macro)\n"
                              "2a-control v1.0.0\n3off-control v1.0.0")
        report_name: str = "root-control.cdx.json"
        area: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="sbom-macro-scope-")))
        root: Path = area / "source"
        root.mkdir()
        inputs: dict[str, bytes] = {
            "Cargo.toml": b'[package]\nname = "root-control"\nversion = "1.0.0"\n[features]\nfixture-extra = []\n',
            "Cargo.lock": b"version = 4\n",
            **{name: (ROOT / name).read_bytes() for name in ("policy/sbom.toml", "policy/tool-manifest.json")},
        }
        name: str
        data: bytes
        for name, data in inputs.items():
            path: Path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)

        revision_fault: str | None = None
        contaminated: bool = False

        def run(command: list[str], **_kwargs: object) -> dict[str, object]:
            """Use inert upstream outputs with the real wrapper and publisher."""
            if command[:2] == ["git", "ls-files"]:
                output: str = "\0".join(inputs)
            elif command[:2] == ["git", "show"]:
                if revision_fault == "unavailable":
                    return {"exit_code": 128, "output": "", "failure": None}
                if revision_fault == "read":
                    return {"exit_code": -9, "output": "", "failure": "stdout read failed"}
                output = "0" * 40 + " 0"
            else:
                args: list[str] = command[command.index("--") + 1:]
                self.assertEqual(args[-3:], ["--no-default-features", "--features", "fixture-extra"])
                target_flag: str = "--filter-platform" if args[:2] == ["cargo", "metadata"] else "--target"
                self.assertEqual(args[args.index(target_flag) + 1], "x86_64-pc-windows-msvc")
                if args[:2] == ["cargo", "metadata"]:
                    output = json.dumps(graph)
                elif args[:2] == ["/tools/cargo-cyclonedx", "cyclonedx"]:
                    (Path(command[0]) / "fixture" / report_name).write_bytes(producer)
                    output = ""
                elif args[:2] == ["cargo", "tree"]:
                    edges: str = args[args.index("--edges") + 1]
                    self.assertIn(edges, ("normal,build", "normal", "normal,no-proc-macro"))
                    output = runtime_tree if edges == "normal,no-proc-macro" and not contaminated else combined_tree
                else:
                    self.fail(f"Unexpected synthetic SBOM command: {args}")
            return {"exit_code": 0, "output": output, "failure": None}

        with (
            patch.object(SBOM.ENV, "inspect", return_value={"tools": {"rustc": {"path": "/toolchain/bin/rustc"}}}),
            patch.object(SBOM.ENV, "require_admitted_binary"),
            patch.object(SBOM.ENV, "sandbox_command", side_effect=lambda _toolchain, work, args: [str(work), "--", *args]),
            patch.object(SBOM.ENV, "run", side_effect=run),
        ):
            healthy: Path = area / "healthy"
            SBOM.generate(root, healthy, ["fixture-extra"], True)
            report: dict[str, Any] = json.loads((healthy / report_name).read_bytes())
            self.assertEqual({component["bom-ref"]: component["scope"] for component in report["components"]},
                             {self.a_id: "required", self.b_id: "required",
                              macro_id: "excluded", self.off_id: "excluded"})
            self.assertEqual(report["dependencies"], bom["dependencies"])
            self.assertEqual(read_raw_producer_reports(healthy), {report_name: producer})
            runtime_path: Path = healthy / "diagnostics/tree" / (report_name + ".normal.tree")
            self.assertEqual(runtime_path.read_text(encoding="utf-8"), runtime_tree.strip())

            revision_fault = "read"
            lost: Path = area / "lost"
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "Git revision observation failed"):
                SBOM.generate(root, lost, ["fixture-extra"], True)
            self.assertFalse(lost.exists())

            revision_fault = "unavailable"
            absent: Path = area / "absent"
            SBOM.generate(root, absent, ["fixture-extra"], True)
            receipt: dict[str, Any] = json.loads((absent / "sbom-inputs.json").read_bytes())
            self.assertIsNone(receipt["source_commit"])
            self.assertEqual(receipt["source_date_epoch"], 0)

            revision_fault = None
            contaminated = True
            refused: Path = area / "refused"
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "Runtime Cargo tree contains a proc-macro"):
                SBOM.generate(root, refused, ["fixture-extra"], True)
            self.assertFalse(refused.exists())

    def test_normal_tree_outside_selected_graph_refuses_scope(self) -> None:
        selected: set[str]
        edges: dict[str, set[str]]
        selected, edges = SBOM.parse_active_tree(self.tree, self.root_id, self.packages)
        for normal, normal_edges in (
            ({self.root_id, self.off_id}, {self.root_id: {self.off_id}, self.off_id: set()}),
            ({self.root_id, self.a_id}, {self.root_id: {self.a_id}, self.a_id: {self.b_id}}),
        ):
            with self.subTest(normal=normal, normal_edges=normal_edges), \
                 self.assertRaisesRegex(SBOM.ENV.Incomplete, "Normal Cargo"):
                SBOM.selected_component_scopes(
                    normal, normal_edges, selected, edges, self.packages, self.root_id)

    def test_repeated_expansions_union_edges_and_star_keeps_parent(self) -> None:
        tree: str = ("0root-control v1.0.0 (/work/fixture)\n"
                     "1a-control v1.0.0\n2b-control v1.0.0\n"
                     "1a-control v1.0.0\n2b-control v1.0.0 (*)\n"
                     "2off-control v1.0.0\n"
                     "1b-control v1.0.0 (*)")
        selected: set[str]
        edges: dict[str, set[str]]
        selected, edges = SBOM.parse_active_tree(tree, self.root_id, self.packages)
        self.assertEqual(selected, {self.root_id, self.a_id, self.b_id, self.off_id})
        self.assertEqual(edges[self.root_id], {self.a_id, self.b_id})
        self.assertEqual(edges[self.a_id], {self.b_id, self.off_id})

    def test_malformed_tree_and_ambiguous_identity_refuse(self) -> None:
        bad: tuple[str, ...] = (
            self.tree.replace("1a-control", "2a-control"),
            self.tree.replace("1a-control", "1unknown-control"),
            self.tree.replace("1a-control v1.0.0", "1a-control v9.9.9"),
            self.tree.replace("(/work/fixture)", "(/foreign/fixture)"),
            self.tree.replace("1a-control v1.0.0", "1a-control v1.0.0 (*)"),
            self.tree.replace("1a-control v1.0.0", "1a-control v1.0.0 (surprise)"),
            self.tree + "\n0root-control v1.0.0 (/work/fixture)",
            "[build-dependencies]\n" + self.tree,
            self.tree + "\n[proc-macro]",
            self.tree + "\n3off-control v1.0.0",
        )
        for tree in bad:
            with self.subTest(tree=tree), self.assertRaises(SBOM.ENV.Incomplete):
                SBOM.parse_active_tree(tree, self.root_id, self.packages)
        ambiguous: dict[str, dict[str, Any]] = copy.deepcopy(self.packages)
        ambiguous["foreign-source#a-control@1.0.0"] = {
            **ambiguous[self.a_id], "id": "foreign-source#a-control@1.0.0"
        }
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "multiple Cargo IDs"):
            SBOM.parse_active_tree(self.tree, self.root_id, ambiguous)

    def test_tree_budgets_have_healthy_neighbors(self) -> None:
        self.assertEqual(len(SBOM.parse_active_tree(self.tree, self.root_id, self.packages)[0]), 3)
        with patch.object(SBOM, "MAX_TREE_BYTES", len(self.tree.encode("utf-8")) - 1):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "text budget"):
                SBOM.parse_active_tree(self.tree, self.root_id, self.packages)
        with patch.object(SBOM, "MAX_TREE_ROWS", 2):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "row budget"):
                SBOM.parse_active_tree(self.tree, self.root_id, self.packages)
        deep: str = self.tree.replace("1b-control", "2b-control")
        with patch.object(SBOM, "MAX_TREE_DEPTH", 1):
            with self.assertRaises(SBOM.ENV.Incomplete):
                SBOM.parse_active_tree(deep, self.root_id, self.packages)

    def test_projection_rejects_missing_duplicate_and_unreviewed_fields(self) -> None:
        selected: set[str]
        edges: dict[str, set[str]]
        selected, edges = SBOM.parse_active_tree(self.tree, self.root_id, self.packages)
        missing: dict[str, Any] = copy.deepcopy(self.bom)
        missing["dependencies"][0]["dependsOn"].remove(self.b_id)
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "selected Cargo edge"):
            SBOM.project_active_report(missing, selected, edges, self.scopes)
        duplicate: dict[str, Any] = copy.deepcopy(self.bom)
        duplicate["dependencies"][0]["dependsOn"].append(self.a_id)
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "unique selected Cargo edge"):
            SBOM.project_active_report(duplicate, selected, edges, self.scopes)
        for path, value in (("top", {"vulnerabilities": []}),
                            ("metadata", {"annotations": []}),
                            ("component", {"evidence": {}}),
                            ("edge", {"provides": []})):
            with self.subTest(path=path):
                report: dict[str, Any] = copy.deepcopy(self.bom)
                if path == "top":
                    report.update(value)
                elif path == "metadata":
                    report["metadata"].update(value)
                elif path == "component":
                    report["components"][0].update(value)
                else:
                    report["dependencies"][0].update(value)
                with self.assertRaisesRegex(SBOM.ENV.Incomplete, "unreviewed"):
                    SBOM.project_active_report(report, selected, edges, self.scopes)
        for field, value in (
            ("tools", [{"vendor": "CycloneDX", "name": "other", "version": "0.5.9"}]),
            ("properties", [{"name": "cdx:rustc:sbom:target:triple",
                             "value": "x86_64-unknown-linux-gnu"}]),
            ("properties", [{"name": "cdx:rustc:sbom:target:triple", "value": []}]),
            ("properties", [{"name": "cdx:rustc:sbom:target:triple",
                             "value": "x86_64-pc-windows-msvc"},
                            {"name": "omitted-package", "value": self.off_id}]),
        ):
            with self.subTest(field=field, value=value):
                report = copy.deepcopy(self.bom)
                report["metadata"][field] = value
                with self.assertRaisesRegex(SBOM.ENV.Incomplete, "producer or target property"):
                    SBOM.project_active_report(report, selected, edges, self.scopes)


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


class LegacyLicenseWarningControls(unittest.TestCase):
    """Use literal producer rows and package identities independent of the allowlist."""

    REGISTRY: str = "registry+https://github.com/rust-lang/crates.io-index"
    SPECIMENS: tuple[tuple[str, str, str, str], ...] = (
        ("cexpr", "0.6.0", "Apache-2.0/MIT", "Apache-2.0 OR MIT"),
        ("filetime", "0.2.29", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
        ("minimal-lexical", "0.2.1", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
        ("quick-error", "2.0.1", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
        ("rustc-hash", "1.1.0", "Apache-2.0/MIT", "Apache-2.0 OR MIT"),
        ("scoped-tls-hkt", "0.1.5", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
        ("unicode-vo", "0.1.0", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
        ("version_check", "0.9.5", "MIT/Apache-2.0", "MIT OR Apache-2.0"),
    )

    def setUp(self) -> None:
        self.packages: dict[str, dict[str, str]] = {}
        self.lines: list[str] = []
        for name, version, raw, _ in self.SPECIMENS:
            package_id: str = f"{self.REGISTRY}#{name}@{version}"
            self.packages[package_id] = {"id": package_id, "name": name, "version": version,
                                         "source": self.REGISTRY, "license": raw}
            self.lines.append(self.warning(name, raw))
        # This simultaneously reached version is valid SPDX and must not be
        # mistaken for the older rustc-hash warning, which lacks a version.
        valid_id: str = f"{self.REGISTRY}#rustc-hash@2.1.3"
        self.packages[valid_id] = {"id": valid_id, "name": "rustc-hash", "version": "2.1.3",
                                   "source": self.REGISTRY, "license": "Apache-2.0 OR MIT"}
        self.reached: set[str] = set(self.packages)

    def warning(self, name: str, raw: str) -> str:
        return ("[2026-11-28T23:28:31Z WARN  cargo_cyclonedx::generator] Package "
                f"{name} has an invalid license expression ({raw}), using as named license: "
                "Invalid SPDX expression: invalid character(s)")

    def report(self) -> dict[str, Any]:
        components: list[dict[str, Any]] = []
        for package in self.packages.values():
            raw: str = package["license"]
            licenses: list[dict[str, Any]] = ([{"license": {"name": raw}}] if "/" in raw
                                            else [{"expression": raw}])
            components.append({"bom-ref": package["id"], "name": package["name"],
                               "version": package["version"], "licenses": licenses})
        return {"metadata": {"component": {"bom-ref": "local-root", "licenses": []}},
                "components": components}

    def test_exact_eight_warnings_and_named_reports_are_admitted(self) -> None:
        warnings: dict[str, dict[str, str]] = SBOM.admit_legacy_license_warnings(
            "\n".join(self.lines), self.packages, self.reached)
        self.assertEqual(len(warnings), 8)
        self.assertEqual({entry["name"] for entry in warnings.values()},
                         {row[0] for row in self.SPECIMENS})
        for name, version, raw, conventional in self.SPECIMENS:
            package_id: str = f"{self.REGISTRY}#{name}@{version}"
            self.assertEqual(warnings[package_id]["raw_cargo_license"], raw)
            self.assertEqual(warnings[package_id]["conventional_or_reading"], conventional)
            self.assertIn("not an SPDX expression", warnings[package_id]["cyclonedx_representation"])
        seen: set[str] = SBOM.validate_report_legacy_licenses(self.report(), self.reached, warnings)
        SBOM.require_warned_licenses_reported(warnings, seen)
        self.assertNotIn(f"{self.REGISTRY}#rustc-hash@2.1.3", seen)

    def test_all_raw_warnings_remain_while_three_named_components_are_pruned(self) -> None:
        warnings: dict[str, dict[str, str]] = SBOM.admit_legacy_license_warnings(
            "\n".join(self.lines), self.packages, self.reached)
        raw_seen: set[str] = SBOM.validate_report_legacy_licenses(
            self.report(), self.reached, warnings)
        SBOM.require_warned_licenses_reported(warnings, raw_seen)
        removed: set[str] = {f"{self.REGISTRY}#{name}@{version}" for name, version, _, _
                             in self.SPECIMENS if name in {"cexpr", "filetime", "minimal-lexical"}}
        selected_ids: set[str] = self.reached - removed
        selected: dict[str, Any] = self.report()
        selected["components"] = [component for component in selected["components"]
                                  if component["bom-ref"] in selected_ids]
        selected_seen: set[str] = SBOM.validate_report_legacy_licenses(
            selected, selected_ids, warnings)
        self.assertEqual(selected_seen, set(warnings) - removed)
        self.assertEqual(len(selected_seen), 5)
        self.assertEqual(len(raw_seen), 8)

    def test_wrong_metadata_identity_version_source_and_raw_license_refuse(self) -> None:
        first_id: str = f"{self.REGISTRY}#cexpr@0.6.0"
        for field, value in (("id", "foreign"), ("version", "9.9.9"),
                             ("source", "registry+https://foreign.invalid"),
                             ("license", "Apache-2.0 OR MIT")):
            with self.subTest(field=field):
                packages: dict[str, dict[str, str]] = copy.deepcopy(self.packages)
                packages[first_id][field] = value
                with self.assertRaises(SBOM.ENV.Incomplete):
                    SBOM.admit_legacy_license_warnings("\n".join(self.lines), packages, self.reached)
        foreign_id: str = f"{self.REGISTRY}#cexpr@9.9.9"
        packages = copy.deepcopy(self.packages)
        packages[foreign_id] = {**packages.pop(first_id), "id": foreign_id, "version": "9.9.9"}
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "ambiguous or unreviewed"):
            SBOM.admit_legacy_license_warnings("\n".join(self.lines), packages,
                                               (self.reached - {first_id}) | {foreign_id})
        companion_id: str = f"{self.REGISTRY}#rustc-hash@2.1.3"
        packages = copy.deepcopy(self.packages)
        packages[companion_id]["license"] = "MIT"
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "companion license"):
            SBOM.admit_legacy_license_warnings("\n".join(self.lines), packages, self.reached)

    def test_extra_missing_duplicate_and_ambiguous_warnings_refuse(self) -> None:
        complete: str = "\n".join(self.lines)
        for output in (complete + "\nwarning: unexpected", complete + "\n" + self.warning("foreign", "MIT/Apache-2.0"),
                       complete + "\n" + self.lines[0], "\n".join(self.lines[1:])):
            with self.subTest(output_tail=output[-90:]), self.assertRaises(SBOM.ENV.Incomplete):
                SBOM.admit_legacy_license_warnings(output, self.packages, self.reached)
        duplicate_id: str = f"{self.REGISTRY}#rustc-hash@9.9.9"
        packages: dict[str, dict[str, str]] = copy.deepcopy(self.packages)
        packages[duplicate_id] = {"id": duplicate_id, "name": "rustc-hash", "version": "9.9.9",
                                  "source": self.REGISTRY, "license": "Apache-2.0/MIT"}
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "ambiguous or unreviewed"):
            SBOM.admit_legacy_license_warnings(complete, packages, self.reached | {duplicate_id})

    def test_wrong_or_unlisted_named_report_and_missing_component_refuse(self) -> None:
        warnings: dict[str, dict[str, str]] = SBOM.admit_legacy_license_warnings(
            "\n".join(self.lines), self.packages, self.reached)
        first_id: str = f"{self.REGISTRY}#cexpr@0.6.0"
        for license_value in ([{"expression": "Apache-2.0 OR MIT"}],
                              [{"license": {"name": "MIT/Apache-2.0"}}]):
            with self.subTest(license_value=license_value):
                bom: dict[str, Any] = self.report()
                matching: dict[str, Any] = next(c for c in bom["components"] if c["bom-ref"] == first_id)
                matching["licenses"] = license_value
                with self.assertRaisesRegex(SBOM.ENV.Incomplete, "named legacy license differs"):
                    SBOM.validate_report_legacy_licenses(bom, self.reached, warnings)
        bom = self.report()
        newer: dict[str, Any] = next(c for c in bom["components"]
                                     if c["bom-ref"] == f"{self.REGISTRY}#rustc-hash@2.1.3")
        newer["licenses"] = [{"license": {"name": "Apache-2.0/MIT"}}]
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "companion SPDX license"):
            SBOM.validate_report_legacy_licenses(bom, self.reached, warnings)
        bom = self.report()
        newer = next(c for c in bom["components"]
                     if c["bom-ref"] == f"{self.REGISTRY}#rustc-hash@2.1.3")
        newer["licenses"] = [{"expression": "MIT"}]
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "companion SPDX license"):
            SBOM.validate_report_legacy_licenses(bom, self.reached, warnings)
        bom = self.report()
        bom["metadata"]["component"]["components"] = [
            {"bom-ref": "nested-parent", "components": [
                {"bom-ref": "nested-grandchild", "licenses": [{"license": {"name": "MIT/Apache-2.0"}}]},
            ]},
        ]
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "unreviewed slash-form"):
            SBOM.validate_report_legacy_licenses(bom, self.reached, warnings)
        bom = self.report()
        bom["components"] = [c for c in bom["components"] if c["bom-ref"] != first_id]
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "omitted a reached"):
            SBOM.validate_report_legacy_licenses(bom, self.reached, warnings)
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "no matching emitted report"):
            SBOM.require_warned_licenses_reported(warnings, set())

    def test_no_reached_legacy_license_needs_no_warning(self) -> None:
        root_id: str = "path+file:///work/fixture#local-root@1.0.0"
        package: dict[str, str] = {"id": root_id, "name": "local-root", "version": "1.0.0",
                                   "source": "", "license": "GPL-2.0-only"}
        warnings: dict[str, dict[str, str]] = SBOM.admit_legacy_license_warnings(
            "", {root_id: package}, {root_id})
        self.assertEqual(warnings, {})
        self.assertEqual(SBOM.validate_report_legacy_licenses(
            {"metadata": {"component": {"bom-ref": root_id}}, "components": []},
            {root_id}, warnings), set())


class PrivateVendorAdmissionControls(unittest.TestCase):
    """Exercise the real vendor-file reader with an independent small policy."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory[str] = tempfile.TemporaryDirectory(
            prefix="nevrotick-sbom-vendor-control-", dir="/tmp")
        self.addCleanup(temporary.cleanup)
        self.area: Path = Path(temporary.name)
        self.root: Path = self.area / "checkout"
        self.vendor: Path = self.area / "vendor"
        package: Path = self.vendor / "fixture-1.0.0"
        package.mkdir(parents=True)
        source: bytes = b'[package]\nname = "fixture"\nversion = "1.0.0"\n'
        (package / "Cargo.toml").write_bytes(source)
        file_map: dict[str, str] = {"Cargo.toml": hashlib.sha256(source).hexdigest()}
        archive_hash: str = "2" * 64
        (package / ".cargo-checksum.json").write_text(
            json.dumps({"package": archive_hash, "files": file_map}), encoding="utf-8")
        self.lock: bytes = (b'version = 4\n\n[[package]]\nname = "fixture"\nversion = "1.0.0"\n'
                            b'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
                            + f'checksum = "{archive_hash}"\n'.encode())
        self.policy_source: bytes = b'{"controlled":"fixture"}'
        policy_path: Path = self.root / "policy/ui-m0-dependencies.json"
        policy_path.parent.mkdir(parents=True)
        policy_path.write_bytes(self.policy_source)
        (self.root / "Cargo.lock").write_bytes(self.lock)
        self.inputs: dict[str, bytes] = {"Cargo.lock": self.lock,
                                         "policy/ui-m0-dependencies.json": self.policy_source}
        self.policy: dict[str, Any] = {
            "lockfile_sha256": hashlib.sha256(self.lock).hexdigest(),
            "packages": [{"name": "fixture", "version": "1.0.0", "checksum": archive_hash,
                          "files_sha256": hashlib.sha256(json.dumps(
                              file_map, sort_keys=True, separators=(",", ":")).encode()).hexdigest()}],
        }
        self.cooldown: dict[str, Any] = {
            "configuration": {"cwd": str(self.root.resolve()), "config_sha256": "0" * 64},
            "decision_sha256": "1" * 64,
        }

    def admit(self, vendor: Path | None = None) -> tuple[dict[str, str], dict[str, object]]:
        with patch.object(SBOM.VENDOR, "read_dependency_policy", return_value=self.policy), \
             patch.object(SBOM.VENDOR, "validated_dependency_records", return_value=self.policy["packages"]), \
             patch.object(SBOM.VENDOR, "require_root_cooldown_admission",
                          return_value=self.cooldown):
            return SBOM.admit_private_vendor(self.root, vendor or self.vendor, self.inputs)

    def test_healthy_missing_linked_foreign_and_malformed_vendor(self) -> None:
        identities: dict[str, str]
        receipt: dict[str, object]
        identities, receipt = self.admit()
        self.assertIn("fixture-1.0.0/Cargo.toml", identities)
        self.assertEqual(receipt["files"], len(identities))
        self.assertEqual(receipt["role"], "explicit-private-vendor")
        self.assertEqual(receipt["lockfile_sha256"], hashlib.sha256(self.lock).hexdigest())
        self.assertEqual(receipt["cargo_config_sha256"], "0" * 64)
        self.assertEqual(receipt["cooldown_decision_sha256"], "1" * 64)
        serialized: str = json.dumps(receipt, sort_keys=True)
        self.assertNotIn(str(self.root), serialized)
        self.assertNotIn(str(self.vendor), serialized)
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "canonical external"):
            self.admit(self.area / "missing")
        linked: Path = self.area / "linked"
        linked.symlink_to(self.vendor, target_is_directory=True)
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "canonical external"):
            self.admit(linked)
        foreign: Path = self.vendor / "foreign-1.0.0"
        foreign.mkdir()
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "unexpected packages"):
            self.admit()
        foreign.rmdir()
        metadata: Path = self.vendor / "fixture-1.0.0/.cargo-checksum.json"
        metadata.write_bytes(b'{"package":"' + b"2" * 64 + b'","files":{},"files":{}}')
        with self.assertRaisesRegex(SBOM.ENV.Incomplete, "Duplicate vendor checksum"):
            self.admit()

    def test_lock_and_vendor_byte_drift_refuse(self) -> None:
        changed: dict[str, bytes] = {**self.inputs, "Cargo.lock": self.lock + b"\n"}
        with patch.object(SBOM.VENDOR, "read_dependency_policy", return_value=self.policy), \
             patch.object(SBOM.VENDOR, "validated_dependency_records", return_value=self.policy["packages"]):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "lockfile differs"):
                SBOM.admit_private_vendor(self.root, self.vendor, changed)
        identities: dict[str, str]
        identities, _ = self.admit()
        (self.vendor / "fixture-1.0.0/Cargo.toml").write_bytes(b"changed")
        with patch.object(SBOM.VENDOR, "read_dependency_policy", return_value=self.policy), \
             patch.object(SBOM.VENDOR, "validated_dependency_records", return_value=self.policy["packages"]), \
             patch.object(SBOM.VENDOR, "require_root_cooldown_admission",
                          return_value=self.cooldown):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "Vendor source bytes differ"):
                SBOM.recheck_private_vendor(self.vendor, identities, self.inputs, self.root)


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

    def test_policy_and_tool_manifest_exact_bytes_are_bound_before_admission(self) -> None:
        native_run: Callable[..., dict[str, Any]] = SBOM.ENV.run
        for name in ("policy/sbom.toml", "policy/tool-manifest.json"):
            with self.subTest(name=name):
                source: Path = self.root / name
                original: bytes = source.read_bytes()
                # A semantically harmless change must still invalidate the
                # exact bytes used for admission and named in the receipt.
                changed: bytes = original + (b"\n# concurrent edit\n" if name.endswith(".toml") else b"\n")
                output: Path = self.area / ("changed-" + source.name)
                commands: list[list[str]] = []
                inspections: list[Path] = []

                def change_on_inspection(root: Path) -> dict[str, Any]:
                    inspections.append(root)
                    source.write_bytes(changed)
                    return self.admitted_environment

                def observe(command: list[str], **kwargs: object) -> dict[str, Any]:
                    commands.append(command)
                    return native_run(command, **kwargs)

                try:
                    with patch.object(SBOM.ENV, "inspect", side_effect=change_on_inspection), \
                         patch.object(SBOM.ENV, "run", side_effect=observe):
                        with self.assertRaisesRegex(SBOM.ENV.Incomplete,
                                                    "policy or tool manifest changed after source capture"):
                            SBOM.generate(self.root, output, [], False)
                finally:
                    source.write_bytes(original)
                self.assertEqual(inspections, [self.root])
                self.assertFalse(output.exists())
                self.assertFalse(any("/tools/cargo-cyclonedx" in command or "metadata" in command
                                     for command in commands))

    def test_explicit_missing_vendor_refuses_before_cargo_or_output(self) -> None:
        output: Path = self.area / "missing-vendor-output"
        missing: Path = self.area / "missing-vendor"
        native_run: Callable[..., dict[str, Any]] = SBOM.ENV.run
        commands: list[list[str]] = []

        def observe(command: list[str], **kwargs: object) -> dict[str, Any]:
            commands.append(command)
            return native_run(command, **kwargs)

        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
             patch.object(SBOM.ENV, "run", side_effect=observe):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "canonical external"):
                SBOM.generate(self.root, output, [], False, missing)
        self.assertFalse(output.exists())
        self.assertFalse(any("/tools/cargo-cyclonedx" in command or "metadata" in command
                             for command in commands))

    def test_default_cache_route_keeps_any_producer_warning_fatal(self) -> None:
        output: Path = self.area / "default-warning-output"
        native_run: Callable[..., dict[str, Any]] = SBOM.ENV.run

        def add_warning(command: list[str], **kwargs: object) -> dict[str, Any]:
            result: dict[str, Any] = native_run(command, **kwargs)
            if command.count("/tools/cargo-cyclonedx") == 2 and result["exit_code"] == 0:
                result["output"] += "\nwarning: unreviewed producer condition\n"
            return result

        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
             patch.object(SBOM.ENV, "run", side_effect=add_warning):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "reported a warning"):
                SBOM.generate(self.root, output, [], False)
        self.assertFalse(output.exists())

    def test_private_vendor_route_binds_config_read_only_and_retains_receipt(self) -> None:
        vendor: Path = self.area / "path-only-vendor"
        vendor.mkdir()
        output: Path = self.area / "private-vendor-output"
        native_run: Callable[..., dict[str, Any]] = SBOM.ENV.run
        commands: list[list[str]] = []
        vendor_receipt: dict[str, object] = {"files": 0, "files_sha256": "f" * 64}

        def observe(command: list[str], **kwargs: object) -> dict[str, Any]:
            commands.append(command)
            return native_run(command, **kwargs)

        # The fixture has only path dependencies. The separate controls above
        # exercise real vendor-byte admission; this checks sandbox wiring.
        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
             patch.object(SBOM.ENV, "run", side_effect=observe), \
             patch.object(SBOM, "admit_private_vendor", return_value=({}, vendor_receipt)), \
             patch.object(SBOM, "recheck_private_vendor") as recheck:
            SBOM.generate(self.root, output, [], False, vendor)
        bwrap_commands: list[list[str]] = [command for command in commands if "/vendor" in command]
        self.assertTrue(bwrap_commands)
        for command in bwrap_commands:
            self.assertIn("/work/cargo-home/config.toml", command)
            self.assertEqual(command[command.index("/vendor") - 2], "--ro-bind")
            self.assertEqual(command[command.index("/vendor") - 1], str(vendor))
            self.assertEqual(command[command.index("/work/cargo-home/config.toml") - 2], "--ro-bind")
        self.assertEqual(recheck.call_count, 1)
        receipt: dict[str, Any] = json.loads((output / "sbom-inputs.json").read_text())
        self.assertEqual(receipt["vendor"], vendor_receipt)

    def test_changed_private_vendor_config_withholds_output(self) -> None:
        vendor: Path = self.area / "path-only-vendor"
        vendor.mkdir()
        output: Path = self.area / "changed-private-config-output"
        native_run: Callable[..., dict[str, Any]] = SBOM.ENV.run

        def alter_after_generator(command: list[str], **kwargs: object) -> dict[str, Any]:
            result: dict[str, Any] = native_run(command, **kwargs)
            if command.count("/tools/cargo-cyclonedx") == 2:
                config: Path = Path(command[command.index("/work/cargo-home/config.toml") - 1])
                config.write_bytes(b"changed after generator")
            return result

        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
             patch.object(SBOM.ENV, "run", side_effect=alter_after_generator), \
             patch.object(SBOM, "admit_private_vendor", return_value=({}, {"files": 0})), \
             patch.object(SBOM, "recheck_private_vendor"):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "private Cargo source configuration"):
                SBOM.generate(self.root, output, [], False, vendor)
        self.assertFalse(output.exists())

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
        expected: set[str] = {"control-normal", "control-build", "control-windows-only"}
        for name, features in (("optional-off", []), ("optional-on", ["extra"])):
            with self.subTest(features=features):
                bom = self.generate(name, features)
                wanted: set[str] = expected | ({"control-optional"} if features else set())
                self.assertEqual({component["name"] for component in bom["components"]}, wanted)
                self.assertEqual({component["name"]: component["scope"]
                                  for component in bom["components"]},
                                 {"control-normal": "required", "control-build": "excluded",
                                  "control-windows-only": "required"}
                                 | ({"control-optional": "required"} if features else {}))
                originals: list[Path] = list((self.area / name / "diagnostics/producer").rglob("*.raw"))
                self.assertEqual(len(originals), 1)
                original: dict[str, Any] = json.loads(originals[0].read_bytes())
                self.assertEqual({component["name"]: component["scope"]
                                  for component in original["components"]},
                                 {"control-normal": "required", "control-build": "excluded",
                                  "control-windows-only": "required"}
                                 | ({"control-optional": "required"} if features else {}))
                self.assertIn({"name": "cdx:rustc:sbom:target:triple", "value": "x86_64-pc-windows-msvc"},
                              bom["metadata"]["properties"])
                self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())
                self.assertEqual(SBOM.source_snapshot(self.root), before)

    def test_actual_dual_build_transitive_and_target_filtered_scope(self) -> None:
        name: str
        for name in ("dual", "switch", "transitive"):
            self.package(name)
        build_manifest: Path = self.root / "deps/build/Cargo.toml"
        build_manifest.write_text(
            build_manifest.read_text(encoding="utf-8")
            + '[dependencies]\ncontrol-transitive = { path = "../transitive", version = "=0.1.0" }\n',
            encoding="utf-8")
        self.manifest = self.manifest.replace(
            '"deps/branch-unix"]',
            '"deps/branch-unix", "deps/dual", "deps/switch", "deps/transitive"]',
        ).replace(
            'control-normal = { path = "deps/normal", version = "=0.1.0" }\n',
            'control-normal = { path = "deps/normal", version = "=0.1.0" }\n'
            'control-dual = { path = "deps/dual", version = "=0.1.0" }\n',
        ).replace(
            '[build-dependencies]\n',
            '[build-dependencies]\n'
            'control-dual = { path = "deps/dual", version = "=0.1.0" }\n'
            'control-switch = { path = "deps/switch", version = "=0.1.0" }\n',
        ).replace(
            "[target.'cfg(unix)'.dependencies]\n",
            "[target.'cfg(unix)'.dependencies]\n"
            'control-switch = { path = "deps/switch", version = "=0.1.0" }\n',
        )
        (self.root / "Cargo.toml").write_text(self.manifest, encoding="utf-8")
        self.lock()
        bom: dict[str, Any] = self.generate("mixed-context")
        scopes: dict[str, str] = {component["name"]: component["scope"]
                                  for component in bom["components"]}
        self.assertEqual(scopes, {
            "control-normal": "required", "control-windows-only": "required",
            "control-build": "excluded", "control-transitive": "excluded",
            "control-dual": "required", "control-switch": "excluded",
        })
        output: Path = self.area / "mixed-context"
        receipt: dict[str, Any] = json.loads((output / "sbom-inputs.json").read_text())
        tree_hashes: dict[str, str] = receipt["cargo_tree_sha256"]
        self.assertEqual(len(tree_hashes), 2)
        self.assertEqual(sum(name.endswith(".normal.tree") for name in tree_hashes), 1)
        path: str
        digest: str
        for path, digest in tree_hashes.items():
            self.assertEqual(hashlib.sha256((output / path).read_bytes()).hexdigest(), digest)
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_actual_shared_package_uses_separate_proc_macro_features(self) -> None:
        self.package("macro-scope-child")
        self.package("macro-scope-shared", """
[dependencies]
control-macro-scope-child = { path = "../macro-scope-child", version = "=0.1.0", optional = true }
[features]
host-child = ["dep:control-macro-scope-child"]
""")
        self.package("macro-scope", """
[lib]
proc-macro = true
[dependencies]
control-macro-scope-shared = { path = "../macro-scope-shared", version = "=0.1.0", features = ["host-child"] }
""")
        (self.root / "deps/macro-scope/src/lib.rs").write_text(
            "extern crate proc_macro;\n#[proc_macro]\n"
            "pub fn passthrough(input: proc_macro::TokenStream) -> proc_macro::TokenStream { input }\n",
            encoding="utf-8",
        )
        manifest: str = self.manifest.replace(
            '"deps/branch-unix"]',
            '"deps/branch-unix", "deps/macro-scope", "deps/macro-scope-shared", "deps/macro-scope-child"]',
        ).replace(
            "[dependencies]\n",
            '[dependencies]\n'
            'control-macro-scope = { path = "deps/macro-scope", version = "=0.1.0" }\n'
            'control-macro-scope-shared = { path = "deps/macro-scope-shared", version = "=0.1.0" }\n',
            1,
        ) + 'runtime-child = ["control-macro-scope-shared/host-child"]\n'
        (self.root / "Cargo.toml").write_text(manifest, encoding="utf-8")
        self.lock()
        before: dict[str, bytes] = SBOM.source_snapshot(self.root)

        cases: tuple[tuple[str, tuple[str, ...], str], ...] = (
            ("host-child-only", (), "excluded"),
            ("ordinary-child-too", ("runtime-child",), "required"),
        )
        output_name: str
        features: tuple[str, ...]
        child_scope: str
        for output_name, features, child_scope in cases:
            with self.subTest(features=features):
                bom: dict[str, Any] = self.generate(output_name, features)
                scopes: dict[str, str] = {component["name"]: component["scope"]
                                          for component in bom["components"]}
                self.assertEqual(scopes["control-macro-scope-child"], child_scope)
                self.assertEqual(scopes["control-macro-scope-shared"], "required")
                self.assertEqual(scopes["control-macro-scope"], "excluded")

                output: Path = self.area / output_name
                receipt: dict[str, Any] = json.loads((output / "sbom-inputs.json").read_bytes())
                trees: dict[str, str] = receipt["cargo_tree_sha256"]
                self.assertEqual(len(trees), 2)
                runtime_path: str
                selected_path: str
                runtime_path, = [name for name in trees if name.endswith(".normal.tree")]
                selected_path, = [name for name in trees if name != runtime_path]
                runtime: bytes = (output / runtime_path).read_bytes()
                selected: bytes = (output / selected_path).read_bytes()
                self.assertEqual(hashlib.sha256(runtime).hexdigest(), trees[runtime_path])
                self.assertEqual(hashlib.sha256(selected).hexdigest(), trees[selected_path])
                self.assertIn(b"1control-macro-scope v0.1.0 (proc-macro)", selected)
                self.assertIn(b"3control-macro-scope-child v0.1.0", selected)
                self.assertIn(b"1control-macro-scope-shared v0.1.0", runtime)
                self.assertNotIn(b"control-macro-scope v0.1.0", runtime)
                self.assertEqual(b"2control-macro-scope-child v0.1.0" in runtime, bool(features))
                self.assertEqual(SBOM.source_snapshot(self.root), before)
                self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_actual_report_requires_exact_package_and_dependency_graph(self) -> None:
        self.add_second_workspace_member()
        before: dict[str, bytes] = SBOM.source_snapshot(self.root)
        native_run: Callable[..., dict[str, Any]] = SBOM.ENV.run
        emissions: list[dict[str, bytes]] = []

        def generate(output_name: str, mutation: str | None) -> Path:
            output: Path = self.area / output_name
            reached: list[str] = []

            def inspect_emission(command: list[str], **kwargs: object) -> dict[str, Any]:
                result: dict[str, Any] = native_run(command, **kwargs)
                if ("--" not in command or result["exit_code"] != 0
                        or "/tools/cargo-cyclonedx" not in command[command.index("--") + 1:]):
                    return result
                fixture: Path = Path(command[command.index("--bind") + 1]) / "fixture"
                reports: list[Path] = list(fixture.rglob("*.cdx.json"))
                self.assertEqual(len(reports), 2)
                originals: dict[str, bytes] = {
                    report.relative_to(fixture).as_posix(): report.read_bytes() for report in reports
                }
                emissions.append(originals)
                reached.append("generator")
                if mutation is None:
                    return result
                report: Path = next(report for report in reports if json.loads(report.read_bytes())
                                    ["metadata"]["component"]["name"] == "independent-sbom-root")
                bom: dict[str, Any] = json.loads(report.read_bytes())
                root_ref: str = bom["metadata"]["component"]["bom-ref"]
                root_row: dict[str, Any] = next(row for row in bom["dependencies"] if row["ref"] == root_ref)
                if mutation == "duplicate-component-identity":
                    duplicate: dict[str, Any] = copy.deepcopy(bom["components"][0])
                    duplicate["bom-ref"] = "extra-package-reference"
                    bom["components"].append(duplicate)
                elif mutation == "missing-direct-edge":
                    root_row["dependsOn"].pop()
                elif mutation == "altered-direct-edge":
                    self.assertGreaterEqual(len(root_row["dependsOn"]), 2)
                    root_row["dependsOn"][0] = root_row["dependsOn"][1]
                elif mutation == "extra-direct-edge-occurrence":
                    root_row["dependsOn"].append(root_row["dependsOn"][0])
                elif mutation == "duplicate-dependency-row":
                    bom["dependencies"].append(copy.deepcopy(bom["dependencies"][1]))
                else:
                    self.fail("Unknown test mutation")
                report.write_text(json.dumps(bom), encoding="utf-8")
                return result

            with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
                 patch.object(SBOM.ENV, "run", side_effect=inspect_emission):
                if mutation is None:
                    SBOM.generate(self.root, output, [], False)
                else:
                    with self.assertRaisesRegex(SBOM.ENV.Incomplete, "Cargo graph"):
                        SBOM.generate(self.root, output, [], False)
            self.assertEqual(reached, ["generator"])
            return output

        for mutation in ("duplicate-component-identity", "missing-direct-edge",
                         "altered-direct-edge", "extra-direct-edge-occurrence",
                         "duplicate-dependency-row"):
            with self.subTest(mutation=mutation):
                refused: Path = generate("refused-" + mutation, mutation)
                self.assertFalse(refused.exists(), "No partial output may be published")
        healthy: Path = generate("healthy-graph", None)
        retained: dict[str, bytes] = {report.relative_to(healthy).as_posix(): report.read_bytes()
                                      for report in healthy.rglob("*.cdx.json")}
        self.assertEqual(set(retained), set(emissions[-1]))
        self.assertEqual(read_raw_producer_reports(healthy), emissions[-1],
                         "Healthy publication retains original producer bytes as diagnostics")
        self.assertEqual(SBOM.source_snapshot(self.root), before)
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

    def test_actual_report_requires_exact_ordered_root_targets(self) -> None:
        # A package with a named library and binary gives the producer two
        # distinguishable nested targets. The build script is excluded.
        (self.root / "src/lib.rs").write_text("pub fn target_control() {}\n", encoding="utf-8")
        (self.root / "Cargo.toml").write_text(
            self.manifest + '\n[lib]\nname = "independent_target_lib"\n'
            '[[bin]]\nname = "independent_target_bin"\npath = "src/main.rs"\n', encoding="utf-8",
        )
        self.lock()
        before: dict[str, bytes] = SBOM.source_snapshot(self.root)
        native_run: Callable[..., dict[str, Any]] = SBOM.ENV.run
        emissions: list[bytes] = []

        def generate(output_name: str, mutation: str | None) -> Path:
            output: Path = self.area / output_name
            reached: list[str] = []

            def inspect_emission(command: list[str], **kwargs: object) -> dict[str, Any]:
                result: dict[str, Any] = native_run(command, **kwargs)
                if ("--" not in command or result["exit_code"] != 0
                        or "/tools/cargo-cyclonedx" not in command[command.index("--") + 1:]):
                    return result
                fixture: Path = Path(command[command.index("--bind") + 1]) / "fixture"
                reports: list[Path] = list(fixture.rglob("*.cdx.json"))
                self.assertEqual(len(reports), 1)
                report: Path = reports[0]
                original: bytes = report.read_bytes()
                emissions.append(original)
                reached.append("generator")
                bom: dict[str, Any] = json.loads(original)
                root: dict[str, Any] = bom["metadata"]["component"]
                targets: list[dict[str, Any]] = root["components"]
                self.assertEqual([(target["name"], target["type"]) for target in targets],
                                 [("independent_target_lib", "library"),
                                  ("independent_target_bin", "application")])
                self.assertEqual([target["bom-ref"] for target in targets],
                                 [root["bom-ref"] + f" bin-target-{index}" for index in range(2)])
                self.assertEqual([target["version"] for target in targets], ["0.1.0", "0.1.0"])
                if mutation == "omitted":
                    targets.pop()
                elif mutation == "inserted":
                    targets.append({"name": "untracked-target", "type": "library", "version": "0.1.0"})
                elif mutation == "altered":
                    targets[0]["name"] = "wrong-target"
                elif mutation == "reordered":
                    targets.reverse()
                elif mutation == "dependency-inserted":
                    bom["components"][0]["components"] = [
                        {"name": "untracked-dependency-target", "type": "library", "version": "0.1.0"}
                    ]
                elif mutation is not None:
                    self.fail("Unknown nested-target mutation")
                if mutation is not None:
                    report.write_text(json.dumps(bom), encoding="utf-8")
                return result

            with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
                 patch.object(SBOM.ENV, "run", side_effect=inspect_emission):
                if mutation is None:
                    SBOM.generate(self.root, output, [], False)
                else:
                    with self.assertRaisesRegex(SBOM.ENV.Incomplete, "nested target"):
                        SBOM.generate(self.root, output, [], False)
            self.assertEqual(reached, ["generator"])
            return output

        for mutation in ("omitted", "inserted", "altered", "reordered", "dependency-inserted"):
            with self.subTest(mutation=mutation):
                refused: Path = generate("refused-target-" + mutation, mutation)
                self.assertFalse(refused.exists(), "No partial target inventory may be published")
        healthy: Path = generate("healthy-targets", None)
        retained: list[bytes] = [report.read_bytes() for report in healthy.rglob("*.cdx.json")]
        self.assertEqual(len(retained), 1)
        self.assertEqual(list(read_raw_producer_reports(healthy).values()), emissions[-1:])
        self.assertEqual(SBOM.source_snapshot(self.root), before)
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())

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
        self.assertEqual(len(rejected_tree_calls), 2,
                         "Both selected and normal trees for one healthy report precede refusal")
        self.assertFalse(rejected.exists())
        healthy: Path = generate("unambiguous", duplicate=False)
        self.assertEqual(len(emissions), 2, "Both controls must reach successful generator emission")
        retained: dict[str, bytes] = {report.relative_to(healthy).as_posix(): report.read_bytes()
                                      for report in healthy.rglob("*.cdx.json")}
        self.assertEqual(set(retained), set(emissions[-1]))
        self.assertEqual(read_raw_producer_reports(healthy), emissions[-1])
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
        self.assertEqual(set(retained), set(emissions[-1]))
        self.assertEqual(read_raw_producer_reports(healthy), emissions[-1])
        receipt: dict = json.loads((healthy / "sbom-inputs.json").read_text())
        self.assertEqual(receipt["sbom_sha256"],
                         {name: hashlib.sha256(data).hexdigest() for name, data in retained.items()})
        self.assertEqual(receipt["producer_raw_sha256"],
                         {"diagnostics/producer/" + name + ".raw": hashlib.sha256(data).hexdigest()
                          for name, data in emissions[-1].items()})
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

    def test_target_conditional_feature_projection_and_unrepresentable_edge(self) -> None:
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
        output: Path = self.area / "selected-windows-branch"
        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment):
            SBOM.generate(self.root, output, [], False)
        selected_files: list[Path] = list(output.rglob("*.cdx.json"))
        self.assertEqual(len(selected_files), 1)
        selected: dict[str, Any] = json.loads(selected_files[0].read_bytes())
        raw_files: list[bytes] = list(read_raw_producer_reports(output).values())
        self.assertEqual(len(raw_files), 1)
        raw: dict[str, Any] = json.loads(raw_files[0])
        selected_names: set[str] = {component["name"] for component in selected["components"]}
        raw_names: set[str] = {component["name"] for component in raw["components"]}
        self.assertIn("control-branch-windows", selected_names)
        self.assertNotIn("control-branch-unix", selected_names)
        self.assertTrue(selected_names.issubset(raw_names),
                        "The selected report must retain only producer components")
        self.assertEqual({component["name"]: component["scope"]
                          for component in selected["components"]},
                         {"control-normal": "required", "control-build": "excluded",
                          "control-windows-only": "required", "control-switch": "required",
                          "control-branch-windows": "required"})
        switch_id: str = next(component["bom-ref"] for component in selected["components"]
                              if component["name"] == "control-switch")
        windows_id: str = next(component["bom-ref"] for component in selected["components"]
                               if component["name"] == "control-branch-windows")
        switch_row: dict[str, Any] = next(row for row in selected["dependencies"]
                                          if row["ref"] == switch_id)
        self.assertEqual(switch_row["dependsOn"], [windows_id])

        native_run: Callable[..., dict[str, Any]] = SBOM.ENV.run
        injected: list[str] = []

        def add_foreign_tree_edge(command: list[str], **kwargs: object) -> dict[str, Any]:
            result: dict[str, Any] = native_run(command, **kwargs)
            if ("--" in command and result["exit_code"] == 0
                    and "tree" in command[command.index("--") + 1:]
                    and command[command.index("--edges") + 1] == "normal,build"):
                lines: list[str] = result["output"].splitlines()
                parent_index: int = next(index for index, line in enumerate(lines)
                                         if line.startswith("1control-normal v"))
                branch: str = next(line for line in lines
                                   if line.startswith("2control-branch-windows v"))
                lines.insert(parent_index + 1, branch)
                result = {**result, "output": "\n".join(lines)}
                injected.append("tree-edge")
            return result

        refused: Path = self.area / "unrepresentable-selected-edge"
        with patch.object(SBOM.ENV, "inspect", return_value=self.admitted_environment), \
             patch.object(SBOM.ENV, "run", side_effect=add_foreign_tree_edge):
            with self.assertRaisesRegex(SBOM.ENV.Incomplete, "selected Cargo edge"):
                SBOM.generate(self.root, refused, [], False)
        self.assertEqual(injected, ["tree-edge"])
        self.assertFalse(refused.exists())
        self.assertFalse((self.root / "BUILD_SCRIPT_EXECUTED").exists())


if __name__ == "__main__":
    unittest.main()
