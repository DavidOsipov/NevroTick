"""Synthetic custody controls for the additive OD-23 Core analysis role."""
from __future__ import annotations

import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("core_quorum_analysis", ROOT / "scripts/verify-core-analysis.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


def native_log(names: list[str]) -> str:
    """Invented complete libtest records; no target program runs in this fixture."""
    return ("running " + str(len(names)) + " tests\n"
            + "".join("test " + name + " ... ok\n" for name in names)
            + "test result: ok. " + str(len(names))
            + " passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n")


class CoreQuorumAnalysisTests(unittest.TestCase):
    """A synthetic policy cannot borrow historical subjects or grant effects."""

    def policy(self) -> dict[str, object]:
        """Build one invented roster; it is never product evidence."""
        source: str = MODULE.CORE_QUORUM_FILE
        ordinary: list[str] = sorted(MODULE.CORE_QUORUM_REQUIRED_TESTS | {"healthy_other_core_test"})
        docs: list[str] = [
            f"{source} - quorum_policy::ConfiguredQuorum (line 50)",
            f"{source} - quorum_policy::ConfiguredQuorum (line 60) - compile fail",
        ]
        return {
            **copy.deepcopy(MODULE.COMMON.core_quorum_role_facts()),
            "source_file_count": 1, "candidate_sha256": "a" * 64,
            "inputs_sha256": {name: "b" * 64 for name in MODULE.CORE_QUORUM_BOUND_INPUTS},
            "mutation_inventories": {},
            "test_inventories": {"baseline": sorted([*ordinary, *docs]), "coverage": ordinary},
            "scope": "Synthetic single-owner admission; no product qualification.",
        }

    def physical_campaign(self, root: Path) -> tuple[dict[str, object], dict[str, dict[str, object]]]:
        """Build four on-disk, hashed synthetic receipts with copied source maps."""
        product_name: str = "synthetic/product.rs"
        product_file: Path = root / product_name
        product_file.parent.mkdir(parents=True)
        product_file.write_bytes(b"pub fn invented() -> bool { true }\n")
        product: dict[str, str] = {product_name: hashlib.sha256(product_file.read_bytes()).hexdigest()}
        policy: dict[str, object] = self.policy()
        pins: dict[str, str] = {}
        for name in MODULE.CORE_QUORUM_BOUND_INPUTS:
            path: Path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(("synthetic protected input: " + name + "\n").encode())
            pins[name] = hashlib.sha256(path.read_bytes()).hexdigest()
        policy["candidate_sha256"] = MODULE.COMMON.canonical_sha256(product)
        policy["inputs_sha256"] = pins
        item: dict[str, str] = {"name": "synthetic-quorum-mutant", "package": "time-core",
                                "file": MODULE.CORE_QUORUM_FILE}
        listing: str = json.dumps([item])
        observed: dict[str, dict[str, object]] = MODULE.COMMON.mutation_inventory(
            MODULE.CORE_QUORUM_SCOPE, [item], 512, MODULE.CORE_QUORUM_FILE)
        policy["mutation_inventories"] = {MODULE.CORE_QUORUM_SUBJECT: {
            "count": 1, "sha256": MODULE.COMMON.canonical_sha256(observed)}}
        previous: dict[str, object] = copy.deepcopy(policy)
        previous["campaigns_admitted"] = False
        vendor: Path = root / "vendor"
        vendor.mkdir()
        stable: Path = root / "stable"
        (stable / "bin").mkdir(parents=True)
        for name in ("cargo", "rustc", "rustdoc", "cargo-llvm-cov", "cargo-mutants"):
            (stable / "bin" / name).write_bytes(("synthetic tool: " + name).encode())
        inventory: list[dict[str, object]] = [{"name": "synthetic-stable", "sha256": "a" * 64}]
        roots: list[str] = [str(stable / "bin")]
        helpers: dict[str, str] = MODULE.COMMON.RUNTIME._helpers(ROOT)
        reports: dict[str, dict[str, object]] = {}

        def wrapped(work: Path, value: dict[str, object], label: str,
                    command: list[str], sealed: tuple[str, ...], cpu: int) -> list[str]:
            readonly: list[tuple[str, str]] = MODULE._core_quorum_readonly(value)
            argv: list[str] = [helpers["bwrap"], "--unshare-all", "--die-with-parent",
                "--new-session", "--cap-drop", "ALL", "--clearenv", "--bind", str(work), "/work",
                "--bind", str(work / "tmp"), "/tmp"]
            for source, target in readonly:
                argv.extend(("--ro-bind", source, target))
            for name in sealed:
                argv.extend(("--ro-bind", str(work / name), "/work/" + name))
            argv.extend(("--proc", "/proc", "--dev", "/dev", "--chdir", "/work/source"))
            jobs: int = 1 if label.startswith("mutation-enumeration:") else 6
            env: dict[str, str] = {"PATH": f"{stable / 'bin'}:{work.parent / 'tools'}:/usr/bin:/bin",
                "LANG": "C.UTF-8", "HOME": "/work/home", "TMPDIR": "/work/tmp", "TMP": "/work/tmp",
                "TEMP": "/work/tmp", "CARGO_HOME": "/work/cargo-home", "CARGO_TARGET_DIR": "/work/target",
                "CARGO_NET_OFFLINE": "true", "CARGO_INCREMENTAL": "0", "CARGO_BUILD_JOBS": str(jobs),
                "CARGO_TERM_COLOR": "never", "RUSTUP_AUTO_INSTALL": "0",
                "RUSTC": str(stable / "bin/rustc"), "RUSTDOC": str(stable / "bin/rustdoc"),
                "RUST_TEST_THREADS": str(jobs)}
            for key, value_text in env.items():
                argv.extend(("--setenv", key, value_text))
            return [*argv, "--", helpers["prlimit"],
                f"--as={MODULE.COMMON.RUNTIME.DEFAULT_ADDRESS_SPACE}", f"--cpu={cpu}",
                "--nproc=128", "--nofile=256", "--fsize=268435456", "--", *command]

        for lane in ("baseline", "coverage", "enumeration", "contracts"):
            base: Path = root / "evidence" / lane
            work: Path = base / "work"
            (work / "tmp").mkdir(parents=True)
            (base / "tools").mkdir()
            (work / "cargo-home").mkdir()
            config: str = ('[source.crates-io]\nreplace-with="reviewed"\n[source.reviewed]\n'
                           + 'directory=' + json.dumps(str(vendor)) + '\n')
            (work / "cargo-home/config.toml").write_text(config)
            snapshot: Path = work / "source"
            for name in (*product, *pins):
                copied: Path = snapshot / name
                copied.parent.mkdir(parents=True, exist_ok=True)
                copied.write_bytes((root / name).read_bytes())
            old_policy: Path = snapshot / MODULE.COMMON.CORE_QUORUM_POLICY
            old_policy.parent.mkdir(parents=True, exist_ok=True)
            old_policy.write_text(json.dumps(previous))
            source_map: dict[str, str] = {**product, **pins,
                MODULE.COMMON.CORE_QUORUM_POLICY: hashlib.sha256(old_policy.read_bytes()).hexdigest()}
            tool_name: str | None = {"coverage": "cargo-llvm-cov",
                                     "enumeration": "cargo-mutants"}.get(lane)
            tools_sha: dict[str, str] = {}
            if tool_name is not None:
                copied_tool: Path = base / "tools" / tool_name
                copied_tool.write_bytes((stable / "bin" / tool_name).read_bytes())
                tools_sha[tool_name] = hashlib.sha256(copied_tool.read_bytes()).hexdigest()
            selected: str = "enumerate" if lane == "enumeration" else lane
            value: dict[str, object] = {"status": "enumerated" if lane == "enumeration" else "passed",
                "selected_lane": selected, "selected_lane_passed": True, "qualification_passed": False,
                "candidate_sha256": policy["candidate_sha256"],
                "subjects": MODULE.CORE_QUORUM_SCOPE.select("all"),
                "tool_admission_profile": "stable-core", "work": str(work),
                "source_sha256": source_map, "lanes": [], "tools_sha256": tools_sha,
                "analysis_admission": {"profile": "stable-core", "readonly_roots": roots,
                                       "inventories": inventory},
                "analysis_admission_after": {"profile": "stable-core", "unchanged": True,
                                             "inventories": inventory}}
            base_sealed: tuple[str, ...] = ("source", "cargo-home/config.toml")
            if lane in {"baseline", "coverage"}:
                names: list[str] = policy["test_inventories"][lane]
                command: list[str] = (["cargo", "test", "--package", "time-core", "--frozen",
                    "--jobs", "6", "--", "--test-threads=1"] if lane == "baseline" else
                    [str(base / "tools/cargo-llvm-cov"), "llvm-cov", "--package", "time-core",
                    "--frozen", "--jobs", "6", "--lib", "--tests", "--json", "--output-path",
                    "/work/coverage.json", "--failure-mode", "any", "--ignore-filename-regex",
                    "(^|/)tests/|/rustlib/src/rust/library/", "--", "--test-threads=1"])
                output: str = native_log(names)
                value["lanes"] = [{"lane": lane, "command": wrapped(work, value, lane,
                    command, base_sealed, 300), "output": output, "exit_code": 0, "failure": None}]
                value[lane + "_execution"] = MODULE._conditioned_test_execution(
                    output, policy, MODULE._core_quorum_role(), doctests=lane == "baseline")
                if lane == "coverage":
                    coverage: dict[str, object] = {"data": [{"files": [{"filename":
                        "/work/source/" + MODULE.CORE_QUORUM_FILE,
                        "summary": {"lines": {"count": 10, "covered": 10}}}]}]}
                    (work / "coverage.json").write_text(json.dumps(coverage))
                    value["coverage"] = {MODULE.CORE_QUORUM_SUBJECT: MODULE.COMMON.coverage_counts(
                        MODULE.CORE_QUORUM_SCOPE, coverage,
                        "/work/source/" + MODULE.CORE_QUORUM_FILE)}
            elif lane == "enumeration":
                command = [str(base / "tools/cargo-mutants"), "mutants", "--package", "time-core",
                    "--file", MODULE.CORE_QUORUM_FILE, "--test-workspace", "false", "--cap-lints",
                    "false", "--jobs", "6", "--jobserver", "true", "--jobserver-tasks", "0",
                    "--cargo-arg=--message-format=json", "--list", "--json"]
                label: str = "mutation-enumeration:quorum_policy"
                value["lanes"] = [{"lane": label, "command": wrapped(work, value, label,
                    command, base_sealed, 240), "output": listing, "exit_code": 0, "failure": None}]
                value.update(campaign_admission=False,
                    listed_inventory_bindings=policy["mutation_inventories"],
                    listed_inventories={MODULE.CORE_QUORUM_SUBJECT: observed})
            else:
                examples: dict[str, dict[str, object]] = MODULE.core_quorum_contract_examples()
                inputs: Path = work / "contract-inputs"
                inputs.mkdir()
                specimens: dict[str, dict[str, object]] = {}
                for name, specimen in examples.items():
                    (inputs / (name + ".rs")).write_text(specimen["source"])
                    specimens[name] = {key: content for key, content in specimen.items() if key != "source"}
                    specimens[name]["source_sha256"] = hashlib.sha256(specimen["source"].encode()).hexdigest()
                target: Path = work / "target/debug"
                deps: Path = work / "contract-deps"
                target.mkdir(parents=True)
                deps.mkdir()
                libraries: dict[str, str] = {}
                for name in ("libtime_core.rlib", "libtime_domain.rlib"):
                    payload: bytes = ("synthetic " + name).encode()
                    (target / name).write_bytes(payload)
                    (deps / name).write_bytes(payload)
                    libraries[name] = hashlib.sha256(payload).hexdigest()
                binary: Path = work / "contracts/core_quorum_legal"
                binary.parent.mkdir()
                binary.write_bytes(b"synthetic legal consumer")
                specimens["core_quorum_legal"]["binary_sha256"] = hashlib.sha256(binary.read_bytes()).hexdigest()
                specimen_path: str = "/work/contract-inputs/core_quorum_private_field.rs"
                span: dict[str, object] = {"file_name": specimen_path, "byte_start": 0, "byte_end": 1,
                    "line_start": 3, "line_end": 3, "column_start": 1, "column_end": 2,
                    "is_primary": True, "text": [], "label": None, "suggested_replacement": None,
                    "suggestion_applicability": None, "expansion": None}
                diagnostic: dict[str, object] = {"$message_type": "diagnostic",
                    "message": "field value is private", "code": {"code": "E0451", "explanation": None},
                    "level": "error", "spans": [span], "children": [], "rendered": None}
                commands: list[list[str]] = [
                    [str(stable / "bin/cargo"), "build", "--package", "time-core", "--frozen",
                     "--jobs", "6", "--lib", "--message-format=json"],
                    [str(stable / "bin/rustc"), "--edition", "2024", "--crate-name",
                     "core_quorum_legal", "--error-format=json",
                     "/work/contract-inputs/core_quorum_legal.rs", "--extern",
                     "time_core=/work/contract-deps/libtime_core.rlib", "--extern",
                     "time_domain=/work/contract-deps/libtime_domain.rlib", "-L",
                     "dependency=/work/contract-deps", "--out-dir", "/work/contracts"],
                    ["/work/contracts/core_quorum_legal"],
                    [str(stable / "bin/rustc"), "--edition", "2024", "--crate-name",
                     "core_quorum_private_field", "--error-format=json",
                     "/work/contract-inputs/core_quorum_private_field.rs", "--extern",
                     "time_core=/work/contract-deps/libtime_core.rlib", "--extern",
                     "time_domain=/work/contract-deps/libtime_domain.rlib", "-L",
                     "dependency=/work/contract-deps", "--out-dir", "/work/contracts"],
                ]
                labels: list[str] = ["contract-library", "external-consumer-core_quorum_legal",
                                     "external-legal-execution", "external-consumer-core_quorum_private_field"]
                sealed: list[tuple[str, ...]] = [base_sealed,
                    (*base_sealed, "contract-deps", "contract-inputs"),
                    (*base_sealed, "contract-deps", "contract-inputs", "contracts/core_quorum_legal"),
                    (*base_sealed, "contract-deps", "contract-inputs")]
                outputs: list[str] = ["", "", "CORE_QUORUM_CONTRACT_PROFILE\n", json.dumps(diagnostic)]
                value["lanes"] = [{"lane": labels[index], "command": wrapped(work, value,
                    labels[index], commands[index], sealed[index], 120 if index == 0 else 30 if index == 2 else 60),
                    "output": outputs[index], "exit_code": 1 if index == 3 else 0, "failure": None}
                    for index in range(4)]
                value["external_contracts"] = {"legal_executions": 1, "negative_compilations": 1,
                    "specimens": specimens, "libraries_sha256": libraries,
                    "dependency_inventory_sha256": MODULE.PRODUCT.inventory(deps)}
            reports[lane] = value
        policy["campaigns_admitted"] = True
        policy["campaign_admission"] = {}
        for lane, value in reports.items():
            path: Path = root / "evidence" / lane / "verification.json"
            path.write_text(json.dumps(value))
            policy["campaign_admission"][lane] = {"path": str(path),
                "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
        return policy, reports

    def test_four_physical_receipts_are_admitted_and_semantic_changes_refused(self) -> None:
        """Reader composition sees all four physical bundles, not a campaign run."""
        with tempfile.TemporaryDirectory(prefix="core-quorum-reader-") as temporary:
            root: Path = Path(temporary)
            policy: dict[str, object]
            reports: dict[str, dict[str, object]]
            policy, reports = self.physical_campaign(root)
            product_name: str = "synthetic/product.rs"
            product: dict[str, str] = {product_name: MODULE.PRODUCT.sha256(root / product_name)}
            stable: Path = root / "stable"
            tool_inventory: list[dict[str, object]] = reports["baseline"]["analysis_admission"]["inventories"]

            def artifact(_output: str, package: str, _manifest: str) -> str:
                return "/work/target/debug/lib" + package.replace("-", "_") + ".rlib"

            def write_receipt(lane: str, value: dict[str, object], candidate: dict[str, object]) -> None:
                path: Path = Path(candidate["campaign_admission"][lane]["path"])
                path.write_text(json.dumps(value))
                candidate["campaign_admission"][lane]["sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()

            with patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, product)), \
                 patch.object(MODULE.PRODUCT, "admit_vendor"), \
                 patch.object(MODULE.COMMON.ANALYSIS, "admit", return_value={
                     "stable": stable, "readonly_roots": [str(stable / "bin")],
                     "inventories": tool_inventory}), \
                 patch.object(MODULE.COMMON, "tool_path", side_effect=lambda _root, name: stable / "bin" / name), \
                 patch.object(MODULE.COMMON, "library_artifact", side_effect=artifact):
                result: dict[str, object] = MODULE.admit_core_quorum_campaign(root, policy)
                self.assertEqual(result["line_coverage"]["covered_lines"], 10)
                self.assertEqual(result["compiler_diagnostic"], "E0451")
                same_count: dict[str, object] = copy.deepcopy(reports["baseline"])
                names: list[str] = list(policy["test_inventories"]["baseline"])
                names[0] = "foreign_same_count_test"
                same_count["lanes"][0]["output"] = native_log(names)
                changed: dict[str, object] = copy.deepcopy(policy)
                write_receipt("baseline", same_count, changed)
                with self.assertRaisesRegex(MODULE.Incomplete, "passing identities differ"):
                    MODULE.admit_core_quorum_campaign(root, changed)
                write_receipt("baseline", reports["baseline"], policy)

                coverage_file: Path = Path(reports["coverage"]["work"]) / "coverage.json"
                coverage_file.write_text(json.dumps({"data": [{"files": [{"filename":
                    "/work/source/" + MODULE.CORE_QUORUM_FILE,
                    "summary": {"lines": {"count": 10, "covered": 8}}}]}]}))
                with self.assertRaisesRegex(MODULE.Incomplete, "below 90 percent"):
                    MODULE.admit_core_quorum_campaign(root, policy)
                coverage_file.write_text(json.dumps({"data": [{"files": [{"filename":
                    "/work/source/" + MODULE.CORE_QUORUM_FILE,
                    "summary": {"lines": {"count": 10, "covered": 10}}}]}]}))

                wrong_listing: dict[str, object] = copy.deepcopy(reports["enumeration"])
                wrong_listing["lanes"][0]["output"] = json.dumps([{ "name": "foreign-mutant",
                    "package": "time-core", "file": MODULE.CORE_QUORUM_FILE}])
                changed = copy.deepcopy(policy)
                write_receipt("enumeration", wrong_listing, changed)
                with self.assertRaisesRegex(MODULE.Incomplete, "listed descriptors differ"):
                    MODULE.admit_core_quorum_campaign(root, changed)
                write_receipt("enumeration", reports["enumeration"], policy)

                old_policy: Path = Path(reports["contracts"]["work"]) / "source" / MODULE.COMMON.CORE_QUORUM_POLICY
                wrong_previous: dict[str, object] = json.loads(old_policy.read_text())
                wrong_previous["candidate_sha256"] = "f" * 64
                old_policy.write_text(json.dumps(wrong_previous))
                wrong_contracts: dict[str, object] = copy.deepcopy(reports["contracts"])
                wrong_contracts["source_sha256"][MODULE.COMMON.CORE_QUORUM_POLICY] = hashlib.sha256(
                    old_policy.read_bytes()).hexdigest()
                changed = copy.deepcopy(policy)
                write_receipt("contracts", wrong_contracts, changed)
                with self.assertRaisesRegex(MODULE.Incomplete, "reviewed closed predecessor"):
                    MODULE.admit_core_quorum_campaign(root, changed)

    def test_isolated_subject_and_exact_rosters(self) -> None:
        role: MODULE.ConditionedAnalysisRole = MODULE._core_quorum_role()
        self.assertEqual(role.scope.select("all"), {"quorum_policy": MODULE.CORE_QUORUM_FILE})
        self.assertNotEqual(role.scope.policy, MODULE.CORE_H02_SCOPE.policy)
        policy: dict[str, object] = self.policy()
        self.assertEqual(MODULE._conditioned_test_inventories(policy, role), policy["test_inventories"])
        changed: dict[str, object] = copy.deepcopy(policy)
        for lane in ("baseline", "coverage"):
            changed["test_inventories"][lane].remove(
                "quorum_policy::tests::invalid_settings_and_populations_have_distinct_causes")
        with self.assertRaises(MODULE.Incomplete):
            MODULE._conditioned_test_inventories(changed, role)
        altered: dict[str, object] = copy.deepcopy(policy)
        altered["test_inventories"]["baseline"].append("unlisted_ordinary_core_test")
        with self.assertRaises(MODULE.Incomplete):
            MODULE._conditioned_test_inventories(altered, role)

    def test_campaign_is_closed_before_session_or_native_effect(self) -> None:
        policy: dict[str, object] = self.policy()
        args: SimpleNamespace = SimpleNamespace(subject="quorum_policy", lane="mutation",
            tool_admission_profile="stable-core", inventory_admission=None,
            cohort_plan=None, cohort_id=None, cohort_receipt=[])
        with patch.object(MODULE, "read_core_quorum_policy", return_value=policy), \
             patch.object(MODULE.COMMON, "Session") as session, \
             self.assertRaises(MODULE.Incomplete):
            MODULE.execute_core_quorum(args, {})
        session.assert_not_called()

    def test_dispatch_does_not_rewrite_historical_role(self) -> None:
        with patch.object(MODULE, "execute_core_quorum") as selected, \
             patch.object(MODULE, "execute_core_h02") as historical:
            MODULE.execute(SimpleNamespace(subject="quorum_policy"), {})
        selected.assert_called_once()
        historical.assert_not_called()

    def test_archived_tool_rehash_cannot_replace_manifest_binary(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            base: Path = Path(temporary)
            work: Path = base / "work"
            work.mkdir()
            tools: Path = base / "tools"
            tools.mkdir()
            admitted: Path = base / "admitted-cargo-llvm-cov"
            admitted.write_bytes(b"manifest-pinned-tool")
            copied: Path = tools / "cargo-llvm-cov"
            copied.write_bytes(admitted.read_bytes())
            value: dict[str, object] = {"work": str(work),
                "tools_sha256": {"cargo-llvm-cov": hashlib.sha256(copied.read_bytes()).hexdigest()}}
            with patch.object(MODULE.COMMON, "tool_path", return_value=admitted):
                MODULE._core_quorum_tool_custody(ROOT, value, "coverage")
                copied.write_bytes(b"different tool")
                value["tools_sha256"]["cargo-llvm-cov"] = hashlib.sha256(copied.read_bytes()).hexdigest()
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._core_quorum_tool_custody(ROOT, value, "coverage")

    def test_archived_compiler_commands_and_physical_bytes_are_bound(self) -> None:
        """A changed command, source, binary or library cannot reopen mutation."""
        with tempfile.TemporaryDirectory() as temporary, tempfile.TemporaryDirectory() as vendor_dir:
            work: Path = Path(temporary)
            stable: Path = Path("/admitted/stable")
            vendor: Path = Path(vendor_dir)
            config: Path = work / "cargo-home/config.toml"
            config.parent.mkdir(exist_ok=True)
            config.write_text('[source.crates-io]\nreplace-with="reviewed"\n[source.reviewed]\n'
                              + 'directory=' + json.dumps(str(vendor)) + '\n')
            examples: dict[str, dict[str, object]] = MODULE.core_quorum_contract_examples()
            specimens: dict[str, dict[str, object]] = {}
            for name, specimen in examples.items():
                path: Path = work / "contract-inputs" / (name + ".rs")
                path.parent.mkdir(exist_ok=True)
                path.write_text(specimen["source"])
                specimens[name] = {"source_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                                   **{key: value for key, value in specimen.items() if key != "source"}}
            libraries: dict[str, str] = {}
            for package, filename in (("time-core", "libtime_core.rlib"),
                                      ("time-domain", "libtime_domain.rlib")):
                payload: bytes = package.encode()
                original: Path = work / "target/debug" / filename
                copied: Path = work / "contract-deps" / filename
                original.parent.mkdir(parents=True, exist_ok=True)
                copied.parent.mkdir(parents=True, exist_ok=True)
                original.write_bytes(payload)
                copied.write_bytes(payload)
                libraries[filename] = hashlib.sha256(payload).hexdigest()
            transitive: str = "libhelper-deadbeefdeadbeef.rlib"
            (work / "target/debug" / transitive).write_bytes(b"helper")
            (work / "contract-deps" / transitive).write_bytes(b"helper")
            cargo_lines: list[str] = [json.dumps({
                "reason": "compiler-artifact", "target": {"kind": ["lib"]},
                "filenames": ["/work/target/debug/" + name]})
                for name in ("libtime_core.rlib", "libtime_domain.rlib", transitive)]
            binary: Path = work / "contracts/core_quorum_legal"
            binary.parent.mkdir(exist_ok=True)
            binary.write_bytes(b"legal consumer")
            specimens["core_quorum_legal"]["binary_sha256"] = hashlib.sha256(binary.read_bytes()).hexdigest()
            build: list[str] = [str(stable / "bin/cargo"), "build", "--package", "time-core",
                                "--frozen", "--jobs", "6", "--lib", "--message-format=json"]

            def compile_command(name: str) -> list[str]:
                return [str(stable / "bin/rustc"), "--edition", "2024", "--crate-name", name,
                        "--error-format=json", "/work/contract-inputs/" + name + ".rs",
                        "--extern", "time_core=/work/contract-deps/libtime_core.rlib",
                        "--extern", "time_domain=/work/contract-deps/libtime_domain.rlib",
                        "-L", "dependency=/work/contract-deps", "--out-dir", "/work/contracts"]

            def wrapped(command: list[str], sealed: tuple[str, ...], cpu: int) -> list[str]:
                helpers: dict[str, str] = MODULE.COMMON.RUNTIME._helpers(ROOT)
                argv: list[str] = [helpers["bwrap"], "--unshare-all", "--die-with-parent",
                    "--new-session", "--cap-drop", "ALL", "--clearenv", "--bind", str(work),
                    "/work", "--bind", str(work / "tmp"), "/tmp"]
                readonly: list[str] = [path for path in MODULE.COMMON.RUNTIME.PUBLIC
                                       if Path(path).exists()]
                readonly.extend((str(stable / "bin"), str(vendor), str(work.parent / "tools")))
                for path in readonly:
                    argv.extend(("--ro-bind", path, path))
                for name in sealed:
                    argv.extend(("--ro-bind", str(work / name), "/work/" + name))
                argv.extend(("--proc", "/proc", "--dev", "/dev", "--chdir", "/work/source"))
                environment: dict[str, str] = {"PATH": f"{stable / 'bin'}:{work.parent / 'tools'}:/usr/bin:/bin",
                    "LANG": "C.UTF-8", "HOME": "/work/home", "TMPDIR": "/work/tmp",
                    "TMP": "/work/tmp", "TEMP": "/work/tmp", "CARGO_HOME": "/work/cargo-home",
                    "CARGO_TARGET_DIR": "/work/target", "CARGO_NET_OFFLINE": "true",
                    "CARGO_INCREMENTAL": "0", "CARGO_BUILD_JOBS": "6", "CARGO_TERM_COLOR": "never",
                    "RUSTUP_AUTO_INSTALL": "0", "RUSTC": str(stable / "bin/rustc"),
                    "RUSTDOC": str(stable / "bin/rustdoc"), "RUST_TEST_THREADS": "6"}
                for key, item in environment.items():
                    argv.extend(("--setenv", key, item))
                return [*argv, "--", helpers["prlimit"],
                    f"--as={MODULE.COMMON.RUNTIME.DEFAULT_ADDRESS_SPACE}", f"--cpu={cpu}",
                    "--nproc=128", "--nofile=256", "--fsize=268435456", "--", *command]
            base_sealed: tuple[str, ...] = ("source", "cargo-home/config.toml")
            compiler_sealed: tuple[str, ...] = (*base_sealed, "contract-deps", "contract-inputs")
            value: dict[str, object] = {"work": str(work),
                "analysis_admission": {"readonly_roots": [str(stable / "bin")]}, "lanes": [
                {"lane": "contract-library", "command": wrapped(build, base_sealed, 120),
                 "output": "\n".join(cargo_lines), "exit_code": 0},
                {"lane": "external-consumer-core_quorum_legal",
                 "command": wrapped(compile_command("core_quorum_legal"), compiler_sealed, 60),
                 "exit_code": 0},
                {"lane": "external-legal-execution", "command": wrapped(
                    ["/work/contracts/core_quorum_legal"], (*compiler_sealed,
                     "contracts/core_quorum_legal"), 30),
                 "output": "CORE_QUORUM_CONTRACT_PROFILE\n", "exit_code": 0, "failure": None},
                {"lane": "external-consumer-core_quorum_private_field",
                 "command": wrapped(compile_command("core_quorum_private_field"),
                                    compiler_sealed, 60), "exit_code": 1},
            ], "external_contracts": {"legal_executions": 1, "negative_compilations": 1,
                                      "specimens": specimens, "libraries_sha256": libraries,
                                      "dependency_inventory_sha256": MODULE.PRODUCT.inventory(
                                          work / "contract-deps")}}

            def artifact(_output: str, package: str, _manifest: str) -> str:
                return "/work/target/debug/" + ("libtime_core.rlib" if package == "time-core"
                                                else "libtime_domain.rlib")

            with patch.object(MODULE.COMMON, "library_artifact", side_effect=artifact), \
                 patch.object(MODULE.COMMON, "compiler_cause") as diagnosed:
                MODULE._admit_core_quorum_contracts(value, stable)
                diagnosed.assert_called_once()
                listing_command: list[str] = ["cargo-mutants", "--list", "--json"]
                listing_argv: list[str] = wrapped(listing_command, base_sealed, 120)
                for key in ("CARGO_BUILD_JOBS", "RUST_TEST_THREADS"):
                    listing_argv[listing_argv.index(key) + 1] = "1"
                listing_row: dict[str, object] = {"lane": "mutation-enumeration:quorum_policy",
                                                  "command": listing_argv}
                self.assertTrue(MODULE._core_quorum_exact_argv(listing_row, listing_command,
                    work, stable, MODULE._core_quorum_readonly(value), base_sealed, 240))
                listing_argv[listing_argv.index("RUST_TEST_THREADS") + 1] = "6"
                self.assertFalse(MODULE._core_quorum_exact_argv(listing_row, listing_command,
                    work, stable, MODULE._core_quorum_readonly(value), base_sealed, 240))
                for index in (0, 1, 2, 3):
                    changed: dict[str, object] = copy.deepcopy(value)
                    changed["lanes"][index]["command"] = ["unreviewed-command"]
                    with self.subTest(command=index), self.assertRaises(MODULE.Incomplete):
                        MODULE._admit_core_quorum_contracts(changed, stable)
                changed = copy.deepcopy(value)
                changed["lanes"][0]["command"][-1] = "--wrong-format"
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._admit_core_quorum_contracts(changed, stable)
                changed = copy.deepcopy(value)
                wrapper: list[str] = changed["lanes"][1]["command"]
                wrapper[7:7] = ["--bind", "/unreviewed", "/work/contract-inputs"]
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._admit_core_quorum_contracts(changed, stable)
                changed = copy.deepcopy(value)
                wrapper = changed["lanes"][1]["command"]
                wrapper[wrapper.index("--proc"):wrapper.index("--proc")] = [
                    "--ro-bind", "/unreviewed", "/unreviewed"]
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._admit_core_quorum_contracts(changed, stable)
                changed = copy.deepcopy(value)
                wrapper = changed["lanes"][2]["command"]
                wrapper[wrapper.index("--cpu=30")] = "--cpu=300"
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._admit_core_quorum_contracts(changed, stable)
                source: Path = work / "contract-inputs/core_quorum_private_field.rs"
                source.write_text("fn main() {}\n")
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._admit_core_quorum_contracts(value, stable)
                source.write_text(examples["core_quorum_private_field"]["source"])
                binary.write_bytes(b"different binary")
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._admit_core_quorum_contracts(value, stable)
                binary.write_bytes(b"legal consumer")
                (work / "contract-deps/libtime_core.rlib").write_bytes(b"different library")
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._admit_core_quorum_contracts(value, stable)
                (work / "contract-deps/libtime_core.rlib").write_bytes(b"time-core")
                (work / "contract-deps" / transitive).write_bytes(b"changed helper")
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._admit_core_quorum_contracts(value, stable)


if __name__ == "__main__":
    unittest.main()
