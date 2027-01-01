"""Closed EP1 graph-profile controls; no Cargo or native execution."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import tomllib
from types import SimpleNamespace
import unittest
import xml.etree.ElementTree as ET
from unittest.mock import patch

BASE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("ep1_dependency_fixtures", BASE / "test_slint_dependency_profile.py")
FIXTURE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(FIXTURE)
VERIFY, PROFILE = FIXTURE.VERIFY, FIXTURE.PROFILE


def without_native_lanes(test, rows, lane):
    """Check the complete independently specified delta before historical comparison."""
    package = "windows-platform-native"
    cargo = ["cargo", "--config", 'source.crates-io.replace-with="reviewed"',
             "--config", 'source.reviewed.directory="/vendor"']
    targets = (FIXTURE.HOST, FIXTURE.WINDOWS) if lane == "dependencies" else (
        FIXTURE.HOST if lane == "portable" else FIXTURE.WINDOWS,)
    expected = {
        "dependency-tree-" + package + "-" + target:
            [*cargo, "tree", "--frozen", "--offline", "--target", target,
             "--package", package, "--edges", "normal,build,dev", "--prefix", "indent",
             "--charset", "ascii", "--format", "{p}|{f}"]
        for target in targets}
    if lane == "portable":
        expected.update({
            "product-tests:" + package: [*cargo, "nextest", "run", "--package", package,
                "--frozen", "--build-jobs", "12", "--lib", "--tests",
                "--user-config-file", "none", "--no-tests=fail"],
            "doctests:" + package: [*cargo, "test", "--package", package,
                "--frozen", "--jobs", "12", "--doc"],
        })
    actual = [(label, command) for label, command in rows if package in label]
    test.assertEqual(len(actual), len(expected))
    test.assertEqual(dict(actual), expected)
    return [(label, command) for label, command in rows if label not in expected]


class EngineKeProfileControls(unittest.TestCase):
    def test_explicit_profile_selects_both_targets_and_exact_feature(self):
        rows = VERIFY.commands("dependencies", schema_version=3, profile="engine-ke-association")
        targets = set()
        for label, command in rows:
            if "cargo" in command and ("metadata" in command or "tree" in command):
                selected = ("metadata" in command or "--workspace" in command or
                            "--package" in command and command[command.index("--package") + 1] == "nevrotick-engine")
                if selected:
                    self.assertIn("--features", command)
                    self.assertEqual(command[command.index("--features") + 1], "nevrotick-engine/ke-association-prototype")
                else:
                    self.assertNotIn("--features", command)
                self.assertNotIn("--all-features", command)
                flag = "--filter-platform" if "metadata" in command else "--target"
                targets.add(command[command.index(flag) + 1])
        self.assertEqual(targets, {FIXTURE.HOST, FIXTURE.WINDOWS})
        self.assertEqual(VERIFY.commands("dependencies", schema_version=3),
                         VERIFY.commands("dependencies", schema_version=3, profile="default"))

    def test_roughtime_selects_only_the_reviewed_workspace_and_engine_dependency_commands(self) -> None:
        ke: str = "nevrotick-engine/ke-association-prototype"
        roughtime: str = "nevrotick-engine/roughtime-verification"
        selections: dict[str, str] = {
            "engine-roughtime-verification": roughtime,
            "engine-ke-roughtime-verification": f"{ke},{roughtime}",
        }
        baseline: dict[str, list[str]] = dict(VERIFY.commands("dependencies", schema_version=3))
        targets: tuple[str, str] = (FIXTURE.HOST, FIXTURE.WINDOWS)
        changed: set[str] = {
            prefix + target for target in targets
            for prefix in ("dependency-metadata-", "dependency-tree-", "dependency-tree-nevrotick-engine-")
        }
        for profile, feature in selections.items():
            with self.subTest(profile=profile):
                expected: dict[str, list[str]] = {
                    label: [*command, "--features", feature] if label in changed else command
                    for label, command in baseline.items()
                }
                rows: list[tuple[str, list[str]]] = VERIFY.commands(
                    "dependencies", schema_version=3, profile=profile)
                self.assertEqual(rows, list(expected.items()))
                for label, command in rows:
                    VERIFY.command_resources("dependencies", label, command, profile=profile)
                    self.assertIsNone(VERIFY.validate_test_result(label, "", FIXTURE.ROOT, profile=profile))

    def test_roughtime_build_lanes_refuse_before_product_admission(self) -> None:
        profiles: tuple[str, str] = ("engine-roughtime-verification", "engine-ke-roughtime-verification")
        for profile in profiles:
            for lane in ("portable", "windows"):
                with self.subTest(profile=profile, lane=lane):
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "only the dependency lane"):
                        VERIFY.commands(lane, schema_version=3, profile=profile)
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "only the dependency lane"):
                        VERIFY.command_resources(lane, "compiler", ["cargo", "check"], profile=profile)
                    args: SimpleNamespace = SimpleNamespace(lane=lane, profile=profile)
                    with patch.object(VERIFY, "admit_product") as admit:
                        with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "only the dependency lane"):
                            VERIFY.execute(FIXTURE.ROOT, args, {})
                        admit.assert_not_called()
            with self.subTest(profile=profile), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.commands("dependencies", schema_version=2, profile=profile)
            with self.subTest(profile=profile), self.assertRaisesRegex(VERIFY.ENV.Incomplete, "cannot credit"):
                VERIFY.validate_test_result("product-tests:nevrotick-engine", "", FIXTURE.ROOT, profile=profile)

    def test_foreign_profile_unknown_lane_and_old_schema_refuse(self):
        for lane, profile in (("dependencies", "foreign"), ("portable", "foreign"),
                              ("windows", "foreign"), ("foreign", "engine-ke-association")):
            with self.subTest(lane=lane, profile=profile), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.commands(lane, schema_version=3, profile=profile)
        for lane in ("dependencies", "portable", "windows"):
            with self.subTest(lane=lane), self.assertRaises(VERIFY.ENV.Incomplete):
                VERIFY.commands(lane, schema_version=2, profile="engine-ke-association")

    def test_default_commands_preserve_historical_bytes_except_workspace_build_budget(self) -> None:
        # Retain frozen identities, allowing only the independently asserted
        # six-job workspace compilation change after the observed linker failure.
        expected: dict[tuple[int, tuple[str, ...], str], str] = {
            (2, (), "dependencies"): "d97186f0130fa1c3df2db5d91f23863b244ce1612b888b481f98171c3cb19520",
            (2, (), "portable"): "6bae25fcc559a08fafdc923002d89c8ed3190342b80d79f1fd65db6363b4efaf",
            (2, (), "windows"): "eefebb2d44d144667cbb1699c09cdca8faf2f9731bb9d28b6a4410dd86c0d554",
            (3, (), "dependencies"): "c0688575d7a630dc5ddaa69271b3982125a2bc8cb250f7601bc87f5e626eb7e6",
            (3, (), "portable"): "0e480699228856ea37bd1ef0a905abf4a7128c989a449bd1cf836510c5761840",
            (3, (), "windows"): "0641c9021308191c276e53bdb78907f7143e8b28e07a6ef3b23e624b18aa0d66",
            (3, ("spin_on", "accesskit_windows", "accesskit_consumer"), "dependencies"):
                "dd475f4ace066cb4989af9697c631c34fdc9504053a4e043a9887166f055b982",
            (3, ("spin_on", "accesskit_windows", "accesskit_consumer"), "portable"):
                "d9daea5303ece7a38b027db822d6224a5f3bc62cf878e3717f29d2a9286ba6ce",
            (3, ("spin_on", "accesskit_windows", "accesskit_consumer"), "windows"):
                "a3c3252e7da60d3ed1a4a7d2217cd4ce11d6910cc7eab43fc966a38ae3818a8b",
        }
        for (schema, patches, lane), digest in expected.items():
            rows: list[tuple[str, list[str]]] = VERIFY.commands(lane, schema_version=schema, patched_packages=patches)
            with self.subTest(schema=schema, patches=patches, lane=lane):
                compared: list[tuple[str, list[str]]] = without_native_lanes(self, rows, lane) if schema == 3 else rows
                # Remove only the separately checked exact adapter lanes;
                # restore only the five named scheduling values for comparison.
                # All other historical bytes and their order must still match.
                compared = [(label, command.copy()) for label, command in compared]
                workspace_rows: set[str] = {"compiler", "clippy", "rustdoc",
                                            "windows-compiler", "windows-clippy"}
                for label, command in compared:
                    if label in workspace_rows:
                        job_index: int = command.index("--jobs") + 1
                        self.assertEqual(command[job_index], "6")
                        command[job_index] = "12"
                actual: str = hashlib.sha256(json.dumps(compared, separators=(",", ":")).encode()).hexdigest()
                self.assertEqual(actual, digest)
                self.assertEqual(rows, VERIFY.commands(lane, schema_version=schema,
                    patched_packages=patches, profile="default"))

    def test_feature_reaches_only_engine_and_workspace_ordinary_commands(self):
        selected = {
            "portable": {"compiler", "clippy", "host-engine-build", "rustdoc",
                         "product-tests:nevrotick-engine", "doctests:nevrotick-engine",
                         "optimized-tests:nevrotick-engine"},
            "windows": {"windows-compiler", "windows-clippy", "windows-engine-link"},
        }
        for lane, required in selected.items():
            default = dict(VERIFY.commands(lane, schema_version=3, patched_packages=("spin_on",)))
            prototype = dict(VERIFY.commands(lane, schema_version=3, patched_packages=("spin_on",),
                                            profile="engine-ke-association"))
            self.assertEqual(set(default), set(prototype))
            actual = set()
            for label, command in prototype.items():
                if label.startswith("dependency-"):
                    if "--package" not in command or command[command.index("--package") + 1] == "nevrotick-engine":
                        self.assertEqual(command[-2:], ["--features", "nevrotick-engine/ke-association-prototype"])
                    else:
                        self.assertEqual(command, default[label])
                    continue
                if label in required:
                    actual.add(label)
                    self.assertEqual(command.count("--features"), 1)
                    index = command.index("--features")
                    self.assertEqual(command[index + 1], "nevrotick-engine/ke-association-prototype")
                    if "--" in command:
                        self.assertLess(index, command.index("--"))
                    expected = default[label].copy()
                    job_flag = "--build-jobs" if "--build-jobs" in expected else "--jobs"
                    expected[expected.index(job_flag) + 1] = "6"
                    self.assertEqual(command[:index] + command[index + 2:], expected)
                else:
                    self.assertEqual(command, default[label])
                self.assertNotIn("--all-features", command)
            self.assertEqual(actual, required)

    def test_feature_build_concurrency_is_six_without_other_argument_changes(self) -> None:
        """Bound concurrent LLVM jobs after the actual 128-task setup failure."""
        patches: tuple[str, ...] = ("spin_on", "accesskit_windows", "accesskit_consumer",
                   "rustls-cng-crypto", "rustls-platform-verifier")
        for lane in ("portable", "windows"):
            ordinary: dict[str, list[str]] = dict(VERIFY.commands(lane, schema_version=3, patched_packages=patches))
            for label, command in VERIFY.commands(lane, schema_version=3,
                                                 patched_packages=patches, profile="engine-ke-association"):
                if label.startswith("dependency-"):
                    continue
                if "--features" not in command:
                    self.assertEqual(command, ordinary[label])
                    continue
                with self.subTest(lane=lane, label=label):
                    job_flag: str = "--build-jobs" if "--build-jobs" in command else "--jobs"
                    self.assertEqual(command[command.index(job_flag) + 1], "6")
                    # Shared workspace compilation now uses six in both
                    # profiles. Other default Engine/build rows retain twelve.
                    default_jobs: str = "6" if label in {
                        "compiler", "clippy", "rustdoc", "windows-compiler", "windows-clippy",
                    } else "12"
                    self.assertEqual(ordinary[label][ordinary[label].index(job_flag) + 1], default_jobs)
                    self.assertIn("--frozen", command)
                    original: list[str] = command.copy()
                    original[original.index(job_flag) + 1] = default_jobs
                    index: int = original.index("--features")
                    del original[index:index + 2]
                    self.assertEqual(original, ordinary[label])
        graph: list[tuple[str, list[str]]] = VERIFY.commands("dependencies", schema_version=3,
                                patched_packages=patches, profile="engine-ke-association")
        compared: list[tuple[str, list[str]]] = without_native_lanes(self, graph, "dependencies")
        self.assertEqual(hashlib.sha256(json.dumps(compared, separators=(",", ":")).encode()).hexdigest(),
                         "ed0422b68a97aa87d8641d270fa370feb013c47ebdf8fc63984018b8e6010fa0")

    def test_native_lanes_remain_exact_and_feature_free_in_both_profiles(self):
        for profile in ("default", "engine-ke-association"):
            for lane in ("dependencies", "portable", "windows"):
                with self.subTest(profile=profile, lane=lane):
                    without_native_lanes(self, VERIFY.commands(lane, schema_version=3, profile=profile), lane)

    def test_profile_still_requires_product_and_matching_policy_before_execution(self):
        import argparse
        for lane in ("portable", "windows"):
            args = argparse.Namespace(lane=lane, profile="engine-ke-association")
            with self.subTest(lane=lane), \
                    patch.object(VERIFY, "admit_product", side_effect=VERIFY.ENV.Incomplete("source admission refused")) as admission, \
                    patch.object(VERIFY.ENV, "run") as runner:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "source admission refused"):
                    VERIFY.execute(Path("/unused"), args, {})
                admission.assert_called_once()
                runner.assert_not_called()
            with self.subTest(lane=lane, policy="missing EP1"), \
                    patch.object(VERIFY, "admit_product", return_value=(FIXTURE.fixture_policy(), {})), \
                    patch.object(VERIFY, "admit_vendor") as vendor, patch.object(VERIFY.ENV, "run") as runner:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "unadmitted dependency profile"):
                    VERIFY.execute(Path("/unused"), args, {})
                vendor.assert_not_called()
                runner.assert_not_called()
            with tempfile.TemporaryDirectory() as temporary:
                args.vendor_dir = Path(temporary)
                with self.subTest(lane=lane, admission="vendor"), \
                        patch.object(VERIFY, "admit_product", return_value=(prototype_policy(), {})), \
                        patch.object(VERIFY, "admit_vendor", side_effect=VERIFY.ENV.Incomplete("vendor admission refused")) as vendor, \
                        patch.object(VERIFY.ENV, "run") as runner:
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "vendor admission refused"):
                        VERIFY.execute(Path("/unused"), args, {})
                    vendor.assert_called_once()
                    runner.assert_not_called()

    def test_exact_five_patch_cohort_admitted_foreign_sixth_duplicate_and_order_refuse(self):
        patches = [FIXTURE.fixture_path_patch(), *FIXTURE.fixture_accesskit_patches(),
                   *prototype_policy()["patched_packages"][1:]]
        expected = ("spin_on", "accesskit_windows", "accesskit_consumer",
                    "rustls-cng-crypto", "rustls-platform-verifier")
        self.assertEqual(PROFILE.patch_names({"patched_packages": patches}), expected)
        for changed in (patches + [{"name": "foreign"}], patches[:-1] + [patches[0]],
                        [patches[1], patches[0], *patches[2:]], patches + [patches[-1]]):
            with self.subTest(names=[item["name"] for item in changed]), self.assertRaises(PROFILE.Incomplete):
                PROFILE.patch_names({"patched_packages": changed})

    def test_default_execution_does_not_enter_prototype_row_selection(self):
        """Default execution retains its pre-EP1 flow after product admission."""
        import argparse
        with tempfile.TemporaryDirectory() as temporary:
            args = argparse.Namespace(lane="portable", vendor_dir=Path(temporary))
            with patch.object(VERIFY, "admit_product", return_value=({"schema_version": 2}, {})), \
                    patch.object(PROFILE, "profile_rows", side_effect=AssertionError("prototype selector entered")), \
                    patch.object(VERIFY, "admit_vendor", side_effect=VERIFY.ENV.Incomplete("vendor admission reached")), \
                    patch.object(VERIFY.ENV, "run") as runner:
                with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "vendor admission reached"):
                    VERIFY.execute(Path("/unused"), args, {})
                runner.assert_not_called()




def prototype_policy():
    """Independent tiny graph; synthetic source pins confer no execution grant."""
    policy = FIXTURE.add_patch(FIXTURE.fixture_policy())
    for name, version in (("aes-siv", "0.8.0"), ("aes", "0.9.3"), ("cmac", "0.8.0"),
                          ("rustls-pki-types", "1.15.1"), ("zeroize", "1.9.1"), ("rustls", "0.23.46")):
        policy["packages"].append({"name": name, "version": version, "checksum": "a" * 64,
            "license": "MIT", "selected_license": "MIT", "build_script": False, "proc_macro": False,
            "links": None, "files_sha256": "b" * 64, "upstream_revision": None})
    policy["packages"].sort(key=PROFILE.identity)
    for name in PROFILE.EP1_PATCH_NAMES:
        policy["patched_packages"].append({**PROFILE.EP1_PATCH_UPSTREAM[name], "upstream_files_sha256": "c" * 64,
            "files_sha256": "d" * 64,
            "modified_files_sha256": {path: "e" * 64 for path in PROFILE.EP1_MODIFIED_FILES[name]}})
    rows = copy.deepcopy(policy["rows"])
    for target, row in rows.items():
        crypto = {"aes-siv@0.8.0": {"target": [["zeroize"]]}, "aes@0.9.3": {"target": [["zeroize"]]},
            "cmac@0.8.0": {"target": [["zeroize"]]}, "rustls-pki-types@1.15.1": {"target": [["alloc", "std"]]},
            "zeroize@1.9.1": {"target": [["alloc", "default"]]}}
        if target == FIXTURE.WINDOWS:
            crypto.update({"rustls@0.23.46": {"target": [["std"]]},
                "rustls-cng-crypto@0.1.2": {"target": [[]]}, "rustls-platform-verifier@0.7.1": {"target": [[]]}})
        row["features"].update(crypto)
        row["metadata_features"].update({key: roles["target"][0] for key, roles in crypto.items()})
        row["local_features"]["nevrotick-engine@0.0.0"] = {"target": [["ke-association-prototype"]]}
        row["local_features"]["nevrotick-s115-aes-siv-fixture@0.0.0"] = {"target": [[]]}
        engine = row["package_scopes"]["nevrotick-engine"]
        engine["features"] = copy.deepcopy(crypto)
        engine["local_features"]["nevrotick-engine@0.0.0"] = {"target": [["ke-association-prototype"]]}
        engine["local_features"]["nevrotick-s115-aes-siv-fixture@0.0.0"] = {"target": [[]]}
        engine["local_features"]["time-core@0.0.0"] = {"target": [[]]}
    policy["engine_ke_association"] = {"rows": rows, "first_party_dependency": {
        "name": "nevrotick-s115-aes-siv-fixture", "version": "0.0.0", "path": "tools/crypto-aes-siv-witness",
        "license": "GPL-2.0-only", "selected_license": "GPL-2.0-only", "build_script": False,
        "proc_macro": False, "links": None, "files_sha256": "f" * 64, "manifest_sha256": "1" * 64}}
    return policy


def prototype_metadata(policy, target):
    """Build actual-format metadata with a nonmember local node and exact feature."""
    selected = copy.deepcopy(policy)
    selected["rows"] = selected["engine_ke_association"]["rows"]
    value = FIXTURE.fixture_metadata(selected, target)
    aes_id = "path+file:///work/fixture/tools/crypto-aes-siv-witness#0.0.0"
    value["packages"].append({"id": aes_id, "name": "nevrotick-s115-aes-siv-fixture", "version": "0.0.0",
        "source": None, "license": "GPL-2.0-only", "manifest_path": "/work/fixture/tools/crypto-aes-siv-witness/Cargo.toml",
        "targets": [{"kind": ["lib"]}], "links": None, "dependencies": [], "features": {}})
    value["resolve"]["nodes"].append({"id": aes_id, "features": [], "dependencies": [], "deps": []})
    engine = next(p for p in value["packages"] if p["name"] == "nevrotick-engine")
    node = next(n for n in value["resolve"]["nodes"] if n["id"] == engine["id"])
    node["features"] = ["ke-association-prototype"]
    engine["features"] = {"ke-association-prototype": []}
    children = set(selected["rows"][target]["package_scopes"]["nevrotick-engine"]["features"]) | {"nevrotick-s115-aes-siv-fixture@0.0.0", "time-core@0.0.0"}
    for child in value["packages"]:
        if PROFILE.identity(child) not in children:
            continue
        alias = child["name"].replace("-", "_")
        node["dependencies"].append(child["id"])
        node["deps"].append({"name": alias, "pkg": child["id"], "dep_kinds": [{"kind": None, "target": None}]})
        engine["dependencies"].append({"name": child["name"], "rename": None, "req": "=" + child["version"],
            "kind": None, "target": None, "optional": True, "uses_default_features": False, "features": []})
        engine["features"]["ke-association-prototype"].append("dep:" + child["name"])
    return value


def prototype_trees(policy, target):
    row = policy["engine_ke_association"]["rows"][target]
    engine = "nevrotick-engine v0.0.0 (/work/fixture/crates/nevrotick-engine)|ke-association-prototype\n"
    for name in ("ntp-wire", "time-domain"):
        engine += "|-- " + name + " v0.0.0 (/work/fixture/crates/" + name + ")|\n"
    engine += "|-- nevrotick-s115-aes-siv-fixture v0.0.0 (/work/fixture/tools/crypto-aes-siv-witness)|\n"
    engine += "|-- time-core v0.0.0 (/work/fixture/crates/time-core)|\n"
    engine += "|   `-- time-domain v0.0.0 (/work/fixture/crates/time-domain)|\n"
    for key, roles in sorted(row["package_scopes"]["nevrotick-engine"]["features"].items()):
        name, version = key.split("@")
        annotation = " (/work/fixture/" + PROFILE.EP1_PATCH_UPSTREAM[name]["path"] + ")" if name in PROFILE.EP1_PATCH_NAMES else ""
        engine += "|-- " + name + " v" + version + annotation + "|" + ",".join(roles["target"][0]) + "\n"
    workspace = FIXTURE.patch_tree(FIXTURE.fixture_tree(target)).replace(
        "nevrotick-engine v0.0.0 (/work/fixture/crates/nevrotick-engine)|\n", engine)
    workspace = workspace.replace(
        "\ntime-core v0.0.0 (/work/fixture/crates/time-core)|\n",
        "\ntime-core v0.0.0 (/work/fixture/crates/time-core)|\n"
        "`-- time-domain v0.0.0 (/work/fixture/crates/time-domain)|\n", 1)
    scopes = FIXTURE.fixture_package_trees(target)
    scopes["nevrotick-ui"] = FIXTURE.patch_tree(scopes["nevrotick-ui"])
    scopes["spin_on"] = "spin_on v0.1.1 (/work/fixture/third-party/spin_on)|\n"
    scopes["nevrotick-engine"] = engine
    return workspace, scopes


class EngineKeAdmissionControls(unittest.TestCase):
    def setUp(self):
        age = patch.object(PROFILE.COOLDOWN, "validate_policy_admission", return_value=None)
        age.start()
        self.addCleanup(age.stop)
        self.policy = prototype_policy()
        self.pin = patch.object(PROFILE, "REVIEWED_POLICY_SHA256", PROFILE.canonical_policy_sha256(self.policy))
        self.pin.start()
        self.addCleanup(self.pin.stop)

    def test_native_closure_stays_target_specific_in_default_and_ep1(self):
        value = FIXTURE.with_native_platform(self.policy)
        key = "windows-platform-native@0.0.0"
        with patch.object(PROFILE, "REVIEWED_POLICY_SHA256", PROFILE.canonical_policy_sha256(value)):
            PROFILE.validate_policy(value)
            for profile, rows in (("default", value["rows"]),
                                  ("engine-ke-association", value["engine_ke_association"]["rows"])):
                for target in (FIXTURE.HOST, FIXTURE.WINDOWS):
                    with self.subTest(profile=profile, target=target):
                        local = rows[target]["package_scopes"]["nevrotick-engine"]["local_features"]
                        self.assertEqual(key in local, target == FIXTURE.WINDOWS)
                        data = (prototype_metadata(value, target) if profile == "engine-ke-association"
                                else FIXTURE.fixture_metadata(value, target))
                        PROFILE.validate_metadata(target, json.dumps(data), value, profile=profile)
                bad = copy.deepcopy(value)
                selected = bad["rows"] if profile == "default" else bad["engine_ke_association"]["rows"]
                selected[FIXTURE.HOST]["package_scopes"]["nevrotick-engine"]["local_features"][key] = {"target": [[]]}
                with self.assertRaises(PROFILE.Incomplete):
                    PROFILE.validate_policy_shape(bad)

    def test_prototype_and_default_rows_have_distinct_healthy_consumers(self):
        PROFILE.validate_policy(self.policy)
        import json
        for target in (FIXTURE.HOST, FIXTURE.WINDOWS):
            with self.subTest(target=target):
                metadata = prototype_metadata(self.policy, target)
                workspace, scopes = prototype_trees(self.policy, target)
                PROFILE.validate_metadata(target, json.dumps(metadata), self.policy, profile="engine-ke-association")
                PROFILE.validate_tree(target, workspace, self.policy, profile="engine-ke-association")
                projection = PROFILE.selected_metadata(target, json.dumps(metadata), workspace, self.policy,
                    package_trees=scopes, profile="engine-ke-association")
                self.assertEqual(len(projection["workspace_members"]), 7)
                self.assertTrue(any(p["name"] == "nevrotick-s115-aes-siv-fixture" for p in projection["packages"]))
                PROFILE.validate_tree(target, FIXTURE.patch_tree(FIXTURE.fixture_tree(target)), self.policy)

    def test_local_core_edge_requires_ke_and_a_direct_normal_role(self) -> None:
        """A local workspace member alone cannot establish its selected Engine edge."""
        import json
        for target in (FIXTURE.HOST, FIXTURE.WINDOWS):
            healthy: dict = prototype_metadata(self.policy, target)
            engine_id: str = next(package["id"] for package in healthy["packages"]
                                  if package["name"] == "nevrotick-engine")
            core_id: str = next(package["id"] for package in healthy["packages"]
                                if package["name"] == "time-core" and package["source"] is None)
            PROFILE.validate_metadata(target, json.dumps(healthy), self.policy, profile="engine-ke-association")
            for change in ("omitted", "wrong-kind"):
                with self.subTest(target=target, change=change):
                    faulty: dict = copy.deepcopy(healthy)
                    node: dict = next(row for row in faulty["resolve"]["nodes"] if row["id"] == engine_id)
                    edge: dict = next(edge for edge in node["deps"] if edge["pkg"] == core_id)
                    if change == "omitted":
                        node["deps"].remove(edge)
                        node["dependencies"].remove(core_id)
                    else:
                        edge["dep_kinds"] = [{"kind": "dev", "target": None}]
                    with self.assertRaisesRegex(PROFILE.Incomplete, "local Core metadata edge"):
                        PROFILE.validate_metadata(target, json.dumps(faulty), self.policy, profile="engine-ke-association")
            default: dict = FIXTURE.fixture_metadata(self.policy, target)
            node = next(row for row in default["resolve"]["nodes"] if row["id"] == engine_id)
            node["dependencies"].append(core_id)
            node["deps"].append({"name": "time_core", "pkg": core_id, "dep_kinds": [{"kind": None, "target": None}]})
            with self.assertRaisesRegex(PROFILE.Incomplete, "local Core metadata edge"):
                PROFILE.validate_metadata(target, json.dumps(default), self.policy)
            _, scopes = prototype_trees(self.policy, target)
            engine_tree: str = scopes["nevrotick-engine"]
            branch: str = ("|-- time-core v0.0.0 (/work/fixture/crates/time-core)|\n"
                           "|   `-- time-domain v0.0.0 (/work/fixture/crates/time-domain)|\n")
            self.assertIn(branch, engine_tree)
            faulty_tree: str = engine_tree.replace(branch, "") + "[dev-dependencies]\n" + branch
            with self.assertRaisesRegex(PROFILE.Incomplete, "local Core tree edge"):
                PROFILE.validate_tree(target, faulty_tree, self.policy, scope="nevrotick-engine",
                                      profile="engine-ke-association")

    def test_shape_rejects_default_leak_foreign_path_feature_and_workspace_promotion(self):
        for change in ("default-leak", "foreign-path", "foreign-feature", "provider-host", "gnu-tls", "foreign-profile"):
            value = copy.deepcopy(self.policy)
            row = value["engine_ke_association"]["rows"][FIXTURE.WINDOWS]
            if change == "default-leak":
                value["rows"][FIXTURE.WINDOWS]["features"]["zeroize@1.9.1"] = {"target": [["alloc"]]}
                value["rows"][FIXTURE.WINDOWS]["metadata_features"]["zeroize@1.9.1"] = ["alloc"]
            elif change == "foreign-path": value["engine_ke_association"]["first_party_dependency"]["path"] = "tools/foreign"
            elif change == "foreign-feature": row["local_features"]["nevrotick-engine@0.0.0"] = {"target": [["default", "ke-association-prototype"]]}
            elif change == "provider-host": row["features"]["rustls-cng-crypto@0.1.2"] = {"host": [[]]}
            elif change == "gnu-tls": value["engine_ke_association"]["rows"][FIXTURE.HOST]["features"]["rustls@0.23.46"] = {"target": [["std"]]}
            else: value["engine_ke_association"]["foreign"] = {}
            with self.subTest(change=change), self.assertRaises(PROFILE.Incomplete):
                PROFILE.validate_policy_shape(value)

    def test_actual_metadata_and_tree_cannot_promote_or_relabel_nonmember(self):
        import json
        healthy = prototype_metadata(self.policy, FIXTURE.HOST)
        workspace, _ = prototype_trees(self.policy, FIXTURE.HOST)
        for change in ("member", "path", "feature", "grant"):
            value = copy.deepcopy(healthy)
            aes = next(p for p in value["packages"] if p["name"] == "nevrotick-s115-aes-siv-fixture")
            if change == "member": value["workspace_members"].append(aes["id"])
            elif change == "path": aes["manifest_path"] = "/work/fixture/tools/foreign/Cargo.toml"
            elif change == "feature": next(n for n in value["resolve"]["nodes"] if n["id"] == aes["id"])["features"] = ["forged"]
            else: aes["license"] = "MIT"
            with self.subTest(change=change), self.assertRaises(PROFILE.Incomplete):
                PROFILE.validate_metadata(FIXTURE.HOST, json.dumps(value), self.policy, profile="engine-ke-association")
        with self.assertRaises(PROFILE.Incomplete):
            PROFILE.validate_tree(FIXTURE.HOST, workspace.replace("tools/crypto-aes-siv-witness", "tools/foreign"), self.policy, profile="engine-ke-association")

    def test_bad_patch_and_unrelated_scope_cannot_acquire_provider(self):
        for change in ("path", "revision", "features", "unrelated"):
            value = copy.deepcopy(self.policy)
            record = value["patched_packages"][-1]
            if change == "path": record["path"] = "tools/foreign"
            elif change == "revision": record["upstream_revision"] = "0" * 40
            elif change == "features": value["engine_ke_association"]["rows"][FIXTURE.WINDOWS]["features"]["rustls-platform-verifier@0.7.1"] = {"target": [["default"]]}
            else: value["engine_ke_association"]["rows"][FIXTURE.WINDOWS]["package_scopes"]["time-core"]["features"]["rustls-cng-crypto@0.1.2"] = {"target": [[]]}
            with self.subTest(change=change), self.assertRaises(PROFILE.Incomplete):
                PROFILE.validate_policy_shape(value)


class EngineKeSourceControls(unittest.TestCase):
    def test_standalone_crypto_lints_match_workspace_with_unsafe_forbidden(self):
        import tomllib
        expected = tomllib.loads((FIXTURE.ROOT / "policy/rust-workspace.toml").read_text())["workspace"]["lints"]
        expected["rust"]["unsafe_code"] = "forbid"
        for package in ("crypto-aes-siv-witness", "crypto-cng-lifecycle"):
            with self.subTest(package=package):
                manifest = tomllib.loads((FIXTURE.ROOT / "tools" / package / "Cargo.toml").read_text())
                self.assertEqual(manifest["lints"], expected)

    def test_exact_nonmember_source_is_bound_and_cannot_change_after_admission(self):
        import shutil
        import tomllib
        workspace_lints = tomllib.loads((FIXTURE.ROOT / "policy/rust-workspace.toml").read_text())["workspace"]["lints"]
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            directory = root / "tools/crypto-aes-siv-witness"
            directory.mkdir(parents=True)
            original = FIXTURE.ROOT / "tools/crypto-aes-siv-witness"
            for name in ("Cargo.toml", "lib.rs", "sealing.rs", "staged.rs"):
                shutil.copyfile(original / name, directory / name)
            record = prototype_policy()["engine_ke_association"]["first_party_dependency"]

            def refresh_inventory(record):
                files = VERIFY.inventory(directory)
                record["files_sha256"] = hashlib.sha256(
                    json.dumps(files, sort_keys=True, separators=(",", ":")).encode()
                ).hexdigest()
                record["manifest_sha256"] = files["Cargo.toml"]

            refresh_inventory(record)
            accepted = VERIFY.admit_first_party_dependency(root, record, workspace_lints)
            self.assertIn("tools/crypto-aes-siv-witness/lib.rs", accepted)
            manifest = directory / "Cargo.toml"
            reviewed = manifest.read_text()
            for before, after in (("unused_must_use = \"deny\"\n", ""),
                                  ('unsafe_code = "forbid"', 'unsafe_code = "deny"')):
                with self.subTest(change=before):
                    self.assertEqual(reviewed.count(before), 1)
                    manifest.write_text(reviewed.replace(before, after, 1))
                    rebound = dict(record)
                    refresh_inventory(rebound)
                    with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "strict lint tables"):
                        VERIFY.admit_first_party_dependency(root, rebound, workspace_lints)
            manifest.write_text(reviewed)
            (directory / "sealing.rs").write_text("changed source")
            with self.assertRaisesRegex(VERIFY.ENV.Incomplete, "nonmember source"):
                VERIFY.admit_first_party_dependency(root, record, workspace_lints)

    def test_prototype_deny_view_preserves_default_and_adds_exact_selected_grants(self):
        import tomllib
        policy = prototype_policy()
        with patch.object(PROFILE, "REVIEWED_POLICY_SHA256", PROFILE.canonical_policy_sha256(policy)), \
                patch.object(PROFILE.COOLDOWN, "validate_policy_admission", return_value=None):
            base = (FIXTURE.ROOT / "deny.toml").read_text()
            default = tomllib.loads(VERIFY.product_deny(base, policy, FIXTURE.WINDOWS))
            prototype = tomllib.loads(VERIFY.product_deny(base, policy, FIXTURE.WINDOWS, profile="engine-ke-association"))
            first = {item["crate"] for item in default["licenses"]["exceptions"]}
            second = {item["crate"] for item in prototype["licenses"]["exceptions"]}
            self.assertNotIn("rustls-cng-crypto@0.1.2", first)
            self.assertIn("rustls-cng-crypto@0.1.2", second)
            self.assertNotIn("ring", str(prototype["licenses"]["exceptions"]))
            self.assertEqual(default["bans"]["deny"], prototype["bans"]["deny"])


class EngineKeExecutionAccountingControls(unittest.TestCase):
    """Synthetic JUnit admission controls, not executed Rust test evidence."""

    MIDPOINT: str = "relative::tests::oscillator_phase_belongs_to_the_exchange_midpoint"
    PEER_DISTANCE: str = "quality::tests::conditional_peer_distance_preserves_exchange"
    SERIES_QUALITY: str = "actual_series_quality_retains_signed_intervals_source_and_original_age"
    REBIND_CASES: tuple[str, ...] = (
        "three_real_requests_retain_distinct_identity_and_one_exact_origin",
        "ipv6_real_requests_retain_distinct_identity_and_one_exact_origin",
        "unavailable_measurements_still_consume_once_after_rejected_neighbors",
        "middle_request_timeout_preserves_earlier_facts_and_starts_final_attempt",
        "stop_preserves_first_completion_and_marks_third_not_started",
        "invalidation_preserves_first_completion_and_marks_third_not_started",
        "total_deadline_preserves_first_completion_and_prevents_third_send",
    )
    OBSERVERS: tuple[str, str] = (MIDPOINT, PEER_DISTANCE)
    ATTEMPT_CASES: tuple[str, str] = (
        "series::tests::post_commit_control_preserves_header_and_measurement_refusal",
        "series::address_round::tests::later_terminal_transfer_refusal_retains_completed_attempt_and_registration",
    )
    PILOT_OBSERVERS: tuple[str, ...] = (
        "cli_worker_binary_preserves_literal_transport_contracts",
        "cli_result_balances_variable_receive_history",
        "cli_measurement_bounds_share_the_same_timeline",
    )
    UDP_TIMING_CASES: tuple[str, ...] = (
        "processing_guard_tests::unmanaged_send_cutoff_uses_both_clock_readings",
        "source_policy::tests::managed_send_cutoff_uses_both_clock_readings",
        "source_policy::tests::managed_plain_receive_cutoff_charges_once_before_policy_effect",
        "processing_guard_tests::pilot_final_guard_time_cutoff_rejects_selected_reply_once",
        "processing_guard_tests::pilot_completion_encloses_both_terminals_and_socket_drop",
        "series::tests::reply_final_guard_time_cutoff_keeps_its_actual_receiving_checkpoint",
        "source_policy::tests::modeled_final_commit_read_equality_and_original_deadline_preserve_history",
        "source_policy::tests::modeled_contended_send_and_commit_leave_deferred_observations_unread",
        "source_policy::tests::managed_serial_retry_transfers_latest_control_across_two_releases",
    )
    COMMON_NEIGHBORS: tuple[str, ...] = (
        *UDP_TIMING_CASES,
        *ATTEMPT_CASES,
        "processing_guard_tests::processing_uses_fresh_deadline_and_current_control",
        "source_policy::tests::managed_series_retains_one_deny_across_final_policy_release",
        "series::tests::managed_serial_reply_preserves_queued_second_datagram",
    )

    REQUIRED_BY_SOURCE = {
        "tests.rs": ["configuration_admission_and_typed_identity",
                     "strict_deadline_neighbors_and_fixed_expiry"],
        "process.rs": ["claim_is_permanent_before_and_after_provider_scope"],
        "association/tests.rs": ["genuine_owner_boundary_moves_cookies_and_consumes_completion_once",
                                 "foreign_completion_refuses_without_partial_publication",
                                 "post_ke_cancellation_refuses_before_entropy",
                                 "association_expiry_after_ke_prevents_preview",
                                 "published_association_reaches_actual_sealer_and_finishes_once",
                                 "preview_refusal_does_not_reset_work_credit"],
        "request_tests.rs": ["complete_request_matches_existing_independent_answer",
                             "s2c_changes_do_not_select_the_outgoing_key"],
        "handoff/tests.rs": ["cancellation_after_sealing_refuses_final_completion"],
        "managed_preview_tests.rs": ["managed_protected_requires_original_authentication_before_publication"],
        "datagram/tests.rs": [
            "protected_send_requires_an_ordered_bracket_before_the_original_deadline",
            "managed_first_send_must_start_after_or_at_full_authentication",
            "managed_archive_and_send_follow_original_publication",
            "managed_sender_refuses_authentication_after_final_send_observation",
            "managed_protected_send_uses_the_exact_shared_floor",
            "managed_successor_send_starts_at_or_after_first_commit",
            "managed_send_return_and_first_read_require_ordered_observations",
            "ordinary_protected_reversed_receive_bracket_cannot_commit",
            "managed_retired_control_requires_ordered_stage_and_decision",
        ],
        "power_target.rs": ["retirement_fences_old_preparation_and_stop_scope",
                            "observed_suspend_refuses_preparation_until_automatic_resume"],
        "recovery/receiving_tests.rs": [
            "consuming_history_rejects_foreign_receiver_context_and_population",
            "history_series_retains_three_original_commits",
            "history_series_charges_across_retirements",
            "history_series_preserves_the_second_commit_floor",
            "history_series_never_promotes_an_existing_pair",
            "history_series_failed_initial_cannot_restart",
        ],
        "recovery/worker_tests.rs": ["managed_pair_idle_resume_invalidates_only_the_gap",
                                     "managed_pair_reuses_provider_across_two_joined_loopback_jobs",
                                     "managed_pair_late_power_event_invalidates_only_first_joined_observation",
                                     "managed_pair_requires_second_origin_at_or_after_terminal_commit",
                                     "managed_pair_refuses_second_origin_one_tick_before_joined_read",
                                     "managed_pair_accepts_second_origin_at_joined_read",
                                     "managed_pair_accepts_second_origin_one_tick_after_joined_read",
                                     "managed_pair_uses_greatest_joined_read_after_regression",
                                     "managed_pair_keeps_expired_joined_read_before_shared_cutoff",
                                     "managed_pair_refuses_contended_first_history",
                                     "managed_pair_rechecks_original_history_floor_and_second_custody",
                                     "managed_joined_successor_requires_latest_receive_tail",
                                     "managed_joined_quality_keeps_each_leg_on_its_own_era",
                                     "history_worker_retains_originals",
                                     "history_worker_checks_oldest_at_terminal",
                                     "history_worker_requires_complete_ordered_reads",
                                     "history_worker_requires_observed_power",
                                     "history_worker_keeps_original_declaration",
                                     "history_worker_rechecks_receive_and_acceptance",
                                     "history_worker_rechecks_prepared_authority",
                                     "history_worker_projects_newest_root_terms",
                                     "history_worker_keeps_middle_nak",
                                     "history_worker_retains_middle_read",
                                     "history_worker_rejects_reissued_mapping",
                                     "history_worker_retains_partial_results",
                                     "history_worker_refuses_abnormal_retirement",
                                     "history_worker_never_projects_a_pair",
                                     "history_worker_commits_guarded_core_history",
                                     "history_worker_publishes_persistent_series",
                                     "history_worker_collects_catalogue_pass",
                                     "history_worker_checks_catalogue_boundaries",
                                     "history_worker_compares_catalogue_series",
                                     "history_worker_compares_declared_operators",
                                     "history_worker_closes_operator_pass",
                                     "history_worker_keeps_submission_and_close_failures",
                                     "history_worker_groups_live_positions_at_projection",
                                     "history_worker_bounds_unmeasured_positions",
                                     "history_worker_requires_positive_absence",
                                     "history_worker_reacquires_unmeasured_group",
                                     "history_worker_refreshes_working_support",
                                     "history_worker_computes_live_estimate_in_catalogue_order",
                                     "history_worker_refuses_late_group_losses",
                                     "history_worker_repeats_catalogue_under_one_owner",
                                     "history_worker_distinguishes_rounded_contact",
                                     "history_worker_exposes_joined_series",
                                     "history_worker_guarded_core_rechecks_receipt_ages",
                                     "history_worker_guarded_core_rechecks_authority",
                                     "whole_job_protected_history_retains_nonzero_and_zero_timestamps"],
        "recovery/history_worker/absence.rs": [
            "history_worker_excludes_missing_stamp_only_after_last_cutoff",
        ],
        "recovery/history_worker/delay.rs": [
            "history_worker_screens_adjusted_peer_delay",
            "history_worker_relearns_delay_after_full_expiry",
            "history_worker_checks_delay_donor_at_close",
            "history_worker_requires_original_delay_path",
            "history_worker_checks_delay_restriction_epochs",
            "history_worker_retains_path_across_unfiltered_series",
            "history_worker_keeps_precision_floor_on_path",
            "history_worker_rolls_back_a_mixed_delay_window",
            "history_worker_preserves_singleton_at_missing_stamp",
            "history_worker_preserves_delay_donors_at_missing_stamp",
            "history_worker_rejects_send_during_partial_delay_expiry",
            "history_worker_restarts_only_after_last_delay_cutoff",
        ],
        "recovery/history_worker/delay/continuity.rs": [
            "history_worker_requires_the_original_pair_opener",
            "history_worker_times_pair_restart_from_opener",
            "history_worker_keeps_declared_ratio_after_expiry",
            "history_worker_retains_delay_path_across_clock_change",
            "history_worker_checks_delay_rule_for_expired_absence",
        ],
        "recovery/history_worker/delay/renewal.rs": [
            "history_worker_refuses_delayed_catalogue_member",
            "history_worker_stops_scored_renewal_on_delay",
        ],
        "recovery/history_worker/absence/expiry.rs": [
            "history_worker_keeps_last_live_contributor",
            "history_worker_excludes_only_fully_expired_fit",
            "history_worker_rejects_withdrawn_absence_after_expiry",
            "history_worker_requires_original_clock_for_expired_fit",
            "history_worker_rechecks_expired_absence_on_shortage",
            "history_worker_requires_measured_anchor_after_expiry",
            "history_worker_rechecks_expiry_on_support_replacement",
            "history_worker_demands_measured_scored_replacement",
        ],
        "recovery/history_worker/forecast.rs": ["history_worker_requires_reference_revision"],
        "recovery/history_worker/phase.rs": [
            "history_worker_delivers_terminal_phase",
            "history_worker_refuses_uncertain_delivery",
            "history_worker_checks_authority_after_no_effect",
            "history_worker_requires_available_chart",
            "history_worker_carries_expired_receipt_to_first_support",
            "history_worker_closes_at_original_prediction_limit",
            "history_worker_reserves_first_nonempty_support",
            "history_worker_checks_delay_rule_after_settlement",
            "working::history_worker_requires_fresh_support_at_settlement",
            "working::history_worker_settles_under_the_default_quorum",
        ],
        "recovery/history_worker/phase/cycle/handoff.rs": [
            "history_worker_checks_both_readings_on_the_original_chart",
            "history_worker_rejects_a_successor_after_late_acknowledgement",
            "history_worker_reports_unmapped_initial_score_acquisition",
        ],
        "recovery/history_worker/phase/cycle.rs": [
            "history_worker_continues_settled_catalogue_sequence",
            "history_worker_spends_refused_sequences_under_renewed_gates",
            "acquisition::history_worker_reacquires_at_original_handoff",
            "acquisition::history_worker_keeps_power_across_movement",
            "acquisition::history_worker_requires_reserved_successor",
            "acquisition::history_worker_recovers_support_after_missing_stamp",
            "acquisition::history_worker_retains_paid_handoff_after_missing_stamp",
            "acquisition::history_worker_accepts_a_fresh_request_on_the_original_watch",
            "acquisition::history_worker_declines_new_work_on_the_original_watch",
            "acquisition::history_worker_blocks_a_fresh_request_during_suspension",
            "acquisition::history_worker_keeps_idle_resume_and_watch_retirement_failure",
            "acquisition::history_worker_keeps_a_completed_idle_power_cycle",
            "acquisition::history_worker_keeps_pending_rights_on_watch_withdrawal",
        ],
        "recovery/history_worker/poll.rs": [
            "history_worker_checks_poll_against_input_cutoff",
            "history_worker_defers_one_supported_poll",
            "history_worker_keeps_poll_after_lost_confirmation",
            "history_worker_keeps_ordinary_poll_after_interruption",
            "history_worker_keeps_poll_after_predecessor_withdrawal",
            "history_worker_keeps_poll_on_disjoint_support",
            "history_worker_preserves_stronger_poll_restrictions",
        ],
        "recovery/worker_tests/persistent_source.rs": [
            "persistent_source_history_refuses_withdrawal_and_reissues",
            "persistent_source_history_refuses_foreign_and_invalid_mapping",
            "persistent_source_history_rechecks_closing_lifetimes",
            "persistent_source_history_keeps_the_original_exchange_end",
            "persistent_source_history_rechecks_closing_authority",
            "persistent_source_history_loses_clock_at_publication",
        ],
        "recovery/receiving_cases.rs": [
            "managed_joined_read_order_equal", "managed_joined_read_order_forward",
            "managed_joined_read_order_backward", "managed_joined_read_order_after_expiry",
            "managed_joined_receiving_requires_new_receipts_after_mapping_reissue",
            "managed_joined_receiving_checks_bundled_leap_claims_at_midnight",
            "managed_joined_calendar_requires_fresh_receipts_after_withdrawal",
        ],
    }

    @classmethod
    def expected_names(cls) -> set[str]:
        """Independently name required real unit tests across the changed owners."""
        modules: dict[str, str]
        modules = {"tests.rs": "tests", "process.rs": "process::tests",
                   "association/tests.rs": "association::tests", "request_tests.rs": "request::tests",
                   "handoff/tests.rs": "handoff::tests", "datagram/tests.rs": "datagram::tests",
                   "managed_preview_tests.rs": "managed_preview_tests",
                   "power_target.rs": "power_target::tests",
                   "recovery/receiving_tests.rs": "recovery::receiving_tests",
                   "recovery/worker_tests.rs": "datagram::tests::recovery_tests::worker_tests",
                   "recovery/history_worker/absence.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::absence"),
                   "recovery/history_worker/delay.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::delay"),
                   "recovery/history_worker/delay/continuity.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::delay::continuity"),
                   "recovery/history_worker/delay/renewal.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::delay::renewal"),
                   "recovery/history_worker/absence/expiry.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::absence::expiry"),
                   "recovery/history_worker/forecast.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::forecast"),
                   "recovery/history_worker/phase.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::phase"),
                   "recovery/history_worker/phase/cycle/handoff.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::phase::cycle::handoff"),
                   "recovery/history_worker/phase/cycle.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::phase::cycle"),
                   "recovery/history_worker/poll.rs": (
                       "datagram::tests::recovery_tests::worker_tests::history_worker::poll"),
                   "recovery/worker_tests/persistent_source.rs": "datagram::tests::recovery_tests::worker_tests::persistent_source",
                   "recovery/receiving_cases.rs": "datagram::tests::recovery_tests::worker_tests::receiving_cases"}
        return {"nts_ke_experiment::" + modules[path] + "::" + name
                for path, names in cls.REQUIRED_BY_SOURCE.items() for name in names}

    @classmethod
    def expected_cases(cls, *, optimized: bool, ke: bool = True) -> set[tuple[str, str]]:
        """Build a fresh Engine plan from fixture identities, independent of the reader."""
        units: set[str] = {*cls.OBSERVERS, *cls.COMMON_NEIGHBORS}
        if ke:
            units.update(cls.expected_names())
        cases: set[tuple[str, str]] = {("nevrotick-engine", name) for name in units}
        cases.add(("nevrotick-engine::quality", cls.SERIES_QUALITY))
        cases.update(("nevrotick-engine::runtime_boundary", name) for name in cls.PILOT_OBSERVERS)
        cases.update(("nevrotick-engine::series", name) for name in cls.REBIND_CASES)
        if optimized:
            cases.add(("nevrotick-engine::prepare_entered", "prepare_rejects_entered_runtime_before_native_startup"))
        return cases

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.work = Path(temporary.name)
        self.junit = self.work / "target/nextest/default/junit.xml"
        self.junit.parent.mkdir(parents=True)

    def junit_with(self, names: set[str], *, unit_suite: str = "nevrotick-engine",
                   common: tuple[str, ...] = COMMON_NEIGHBORS,
                   outcome: str | None = None, observers: tuple[str, str] = OBSERVERS,
                   quality: str = SERIES_QUALITY, rebind: tuple[str, ...] = REBIND_CASES,
                   pilot: tuple[str, ...] = PILOT_OBSERVERS) -> None:
        """Write the selected Engine units and integration cases to the owned report."""
        root = ET.Element("testsuites", name="nevrotick")
        units = ET.SubElement(root, "testsuite", name="nevrotick-engine")
        for name in (*common, *observers):
            ET.SubElement(units, "testcase", name=name, classname="nevrotick-engine")
        target = units if unit_suite == "nevrotick-engine" else ET.SubElement(root, "testsuite", name=unit_suite)
        for name in sorted(names):
            case = ET.SubElement(target, "testcase", name=name, classname=unit_suite)
            if outcome:
                ET.SubElement(case, outcome)
        integration: ET.Element = ET.SubElement(root, "testsuite", name="nevrotick-engine::quality")
        ET.SubElement(integration, "testcase", name=quality, classname="nevrotick-engine::quality")
        series = ET.SubElement(root, "testsuite", name="nevrotick-engine::series")
        for name in rebind:
            ET.SubElement(series, "testcase", name=name, classname="nevrotick-engine::series")
        neighbor = ET.SubElement(root, "testsuite", name="nevrotick-engine::prepare_entered")
        ET.SubElement(neighbor, "testcase", name="prepare_rejects_entered_runtime_before_native_startup",
                      classname="nevrotick-engine::prepare_entered")
        runtime: ET.Element = ET.SubElement(root, "testsuite", name="nevrotick-engine::runtime_boundary")
        for name in pilot:
            ET.SubElement(runtime, "testcase", name=name, classname="nevrotick-engine::runtime_boundary")
        for element in root, *root:
            element.attrib.update(tests=str(len(list(element.iter("testcase")))), failures="0", errors="0", skipped="0")
        ET.ElementTree(root).write(self.junit)

    def discovery(self, unit_names: set[str], *, filtered: str | None = None,
                  common: tuple[str, ...] = COMMON_NEIGHBORS,
                  moved: str | None = None, observers: tuple[str, str] = OBSERVERS,
                  quality: str = SERIES_QUALITY, rebind: tuple[str, ...] = REBIND_CASES,
                  pilot: tuple[str, ...] = PILOT_OBSERVERS) -> str:
        """Build a fresh listing independently of the reader and execution report."""
        units: set[str] = {*common, *observers, *unit_names}
        neighbor = {"prepare_rejects_entered_runtime_before_native_startup"}
        if moved:
            units.remove(moved)
            neighbor.add(moved)
        binaries = {}
        for suite, names in (("nevrotick-engine", units), ("nevrotick-engine::quality", {quality}),
                             ("nevrotick-engine::series", set(rebind)), ("nevrotick-engine::runtime_boundary", set(pilot)),
                             ("nevrotick-engine::prepare_entered", neighbor)):
            cases = {name: {"ignored": False, "filter-match": {"status": "matches"}} for name in names}
            if filtered in names:
                cases[filtered] = {"ignored": True, "filter-match": {"status": "mismatch", "reason": "ignored"}}
            binaries[suite] = {"binary-id": suite, "package-name": "nevrotick-engine",
                               "status": "listed", "testcases": cases}
        return json.dumps({"test-count": len(units) + 1 + len(rebind) + len(pilot) + len(neighbor), "rust-suites": binaries})

    def test_engine_midpoint_cannot_be_replaced_in_both_rosters(self) -> None:
        replacement: str = "relative::tests::shared_origin_distinguishes_equal_values_from_run_identity"
        self._check_engine_replacement((replacement, self.PEER_DISTANCE))

    def test_engine_peer_distance_cannot_be_replaced_in_both_rosters(self) -> None:
        replacement: str = "quality::tests::dyadic_calculation_borrows_original_facts_and_assumptions"
        self._check_engine_replacement((self.MIDPOINT, replacement))

    def test_engine_series_quality_requires_its_name_and_binary_in_both_rosters(self) -> None:
        replacement: str = "actual_quality_limits_refuse_without_rewriting_completion_or_age"
        for unit_copy in (None, self.SERIES_QUALITY):
            with self.subTest(unit_copy=unit_copy):
                self._check_engine_replacement(self.OBSERVERS, quality=replacement, unit_copy=unit_copy)

    def test_engine_series_rebind_plan_matches_serialized_cases(self) -> None:
        """Pin each binary and case independently of the reader and the scheduler."""
        config = tomllib.loads((FIXTURE.ROOT / ".config/nextest.toml").read_text())
        override, = config["profile"]["default"]["overrides"]
        self.assertEqual(override["threads-required"], "num-test-threads")
        self.assertEqual(override["filter"], " |\n".join(f"test(={name})" for name in self.REBIND_CASES) + "\n")
        for profile in ("default", "engine-ke-association"):
            for kind in ("product-tests", "optimized-tests"):
                with self.subTest(profile=profile, kind=kind):
                    expected = self.expected_cases(ke=profile == "engine-ke-association", optimized=kind == "optimized-tests")
                    self.assertEqual(VERIFY.planned_test_cases(kind + ":nevrotick-engine", profile), expected)

    def test_engine_series_rebind_cases_cannot_be_replaced_in_both_rosters(self) -> None:
        """Swap each serial case for another real series test at unchanged cardinality."""
        neighbor = "address_round_exports_original_attempt_timings"
        for case in self.REBIND_CASES:
            substituted = tuple(neighbor if name == case else name for name in self.REBIND_CASES)
            self.assertEqual(len(set(substituted)), 7)
            for unit_copy in (None, case):
                with self.subTest(case=case, unit_copy=unit_copy):
                    self._check_engine_replacement(self.OBSERVERS, rebind=substituted, unit_copy=unit_copy)

    def test_pilot_timing_observers_require_the_runtime_binary(self) -> None:
        """Preserve cardinality while substituting a unit for one runtime case."""
        for missing in self.PILOT_OBSERVERS:
            changed: tuple[str, ...] = tuple(
                "cli_worker_binary_rejects_arguments_and_observes_sink_failures" if case == missing else case
                for case in self.PILOT_OBSERVERS)
            for unit_copy in (None, missing):
                with self.subTest(missing=missing, unit_copy=unit_copy):
                    self._check_engine_replacement(self.OBSERVERS, pilot=changed, unit_copy=unit_copy)

    def test_udp_timing_cases_cannot_be_replaced_in_both_rosters(self) -> None:
        """Hold the count and all neighbors fixed across discovery and execution."""
        first: str = "relative::tests::shared_origin_distinguishes_equal_values_from_run_identity"
        second: str = "series::tests::receiver_retains_original_monotonic_times_with_terminal_cause"
        send: tuple[str, ...] = self.UDP_TIMING_CASES[:2]
        for missing in (*((case,) for case in self.UDP_TIMING_CASES), send):
            replacements: dict[str, str] = dict(zip(missing, (first, second)[:len(missing)], strict=True))
            common: tuple[str, ...] = tuple(replacements.get(name, name) for name in self.COMMON_NEIGHBORS)
            self.assertEqual(len(set(common)), len(self.COMMON_NEIGHBORS))
            with self.subTest(missing=missing):
                self._check_engine_replacement(self.OBSERVERS, common=common)

    def test_attempt_history_guards_cannot_be_replaced_in_both_rosters(self) -> None:
        """Challenge each transfer independently with another genuine Engine unit."""
        neighbor: str = "series::tests::receiver_retains_original_monotonic_times_with_terminal_cause"
        for case in self.ATTEMPT_CASES:
            common: tuple[str, ...] = tuple(neighbor if name == case else name for name in self.COMMON_NEIGHBORS)
            self.assertEqual(len(set(common)), len(self.COMMON_NEIGHBORS))
            with self.subTest(case=case):
                self._check_engine_replacement(self.OBSERVERS, common=common)

    def _check_engine_replacement(self, substituted: tuple[str, str], *,
                                  common: tuple[str, ...] = COMMON_NEIGHBORS,
                                  quality: str = SERIES_QUALITY, rebind: tuple[str, ...] = REBIND_CASES,
                                  pilot: tuple[str, ...] = PILOT_OBSERVERS,
                                  unit_copy: str | None = None) -> None:
        """Change one identity in both inventories while retaining the optimized discriminator."""
        for profile, names in (("default", set[str]()), ("engine-ke-association", self.expected_names())):
            if unit_copy:
                # Keep a same-named unit in both controls. Only the integration identity changes.
                names.add(unit_copy)
            for lane in ("product-tests:nevrotick-engine", "optimized-tests:nevrotick-engine"):
                with self.subTest(profile=profile, lane=lane, control="healthy"):
                    healthy: set[tuple[str, str]] = VERIFY.validate_test_discovery(lane, self.discovery(names), profile)
                    self.junit_with(names)
                    result: dict[str, object] | None = VERIFY.validate_test_result(lane, "", self.work, profile=profile)
                    self.assertIn(("nevrotick-engine", self.MIDPOINT), healthy)
                    self.assertIn(("nevrotick-engine", self.PEER_DISTANCE), healthy)
                    self.assertIn(("nevrotick-engine::quality", self.SERIES_QUALITY), healthy)
                    if unit_copy:
                        self.assertIn(("nevrotick-engine", unit_copy), healthy)
                    if result is None:
                        self.fail("Missing execution account")
                    planned: object = result["planned_cases"]
                    if not isinstance(planned, list):
                        self.fail("Expected planned identities")
                    self.assertIn(("nevrotick-engine::quality", self.SERIES_QUALITY), planned)
                    executed: object = result["executed_cases"]
                    if not isinstance(executed, list):
                        self.fail("Expected execution identities")
                    self.assertCountEqual(healthy, executed)
                listing: str = self.discovery(names, common=common, observers=substituted,
                                             quality=quality, rebind=rebind, pilot=pilot)
                self.junit_with(names, common=common, observers=substituted,
                                             quality=quality, rebind=rebind, pilot=pilot)
                with self.subTest(profile=profile, lane=lane, control="discovery"), self.assertRaisesRegex(
                        VERIFY.ENV.Incomplete, "discovery lacks mandatory qualified"):
                    VERIFY.validate_test_discovery(lane, listing, profile)
                with self.subTest(profile=profile, lane=lane, control="execution"), self.assertRaisesRegex(
                        VERIFY.ENV.Incomplete, "JUnit execution lacks mandatory qualified"):
                    VERIFY.validate_test_result(lane, "", self.work, profile=profile)

    def test_ep1_requires_each_unit_even_when_both_rosters_lose_the_same_case(self):
        profile = "engine-ke-association"
        names = self.expected_names()
        for lane in ("product-tests:nevrotick-engine", "optimized-tests:nevrotick-engine"):
            healthy = VERIFY.validate_test_discovery(lane, self.discovery(names), profile)
            self.junit_with(names)
            actual = VERIFY.validate_test_result(lane, "", self.work, profile=profile)
            self.assertEqual(healthy, set(actual["executed_cases"]))
            for name in sorted(names):
                replaced = (names - {name}) | {"unrelated_neighbor"}
                for kind, listing in (("substituted", self.discovery(replaced)),
                                      ("filtered", self.discovery(names, filtered=name)),
                                      ("wrong binary", self.discovery(names, moved=name))):
                    with self.subTest(row=lane, name=name, fault=kind), self.assertRaisesRegex(
                            VERIFY.ENV.Incomplete, "mandatory qualified"):
                        VERIFY.validate_test_discovery(lane, listing, profile)
                self.junit_with(replaced)
                with self.subTest(row=lane, name=name, fault="execution"), self.assertRaisesRegex(
                        VERIFY.ENV.Incomplete, "mandatory qualified"):
                    VERIFY.validate_test_result(lane, "", self.work, profile=profile)

    def test_ke_discriminators_exist_in_actual_migrated_source(self) -> None:
        self.assertEqual(VERIFY.ENGINE_KE_TEST_CASES, self.expected_names())
        for relative, names in self.REQUIRED_BY_SOURCE.items():
            source: str = (FIXTURE.ROOT / "crates/nevrotick-engine/src/nts_ke_experiment" / relative).read_text()
            for name in names:
                with self.subTest(source=relative, name=name):
                    # Check the inline module and leaf here. The full Rust
                    # identity must also run in both product profiles.
                    parts: list[str] = name.split("::")
                    for module in parts[:-1]:
                        self.assertIn("mod " + module + " {", source)
                    self.assertIn("fn " + parts[-1] + "(", source)

    def test_feature_report_accepts_required_real_unit_names_in_both_profiles(self):
        self.junit_with(self.expected_names())
        # The same report includes prepare_entered even when the ordinary lane does not require it.
        executed: set[tuple[str, str]] = self.expected_cases(optimized=True)
        for lane, optimized in (("product-tests:nevrotick-engine", False), ("optimized-tests:nevrotick-engine", True)):
            with self.subTest(lane=lane):
                result = VERIFY.validate_test_result(lane, "", self.work, profile="engine-ke-association")
                self.assertEqual(result["planned_cases"], sorted(self.expected_cases(optimized=optimized)))
                self.assertCountEqual(result["executed_cases"], executed)
                self.assertEqual(result["executed"], len(executed))

    def test_old_report_or_each_missing_ke_control_cannot_qualify_feature(self):
        for names in (set(), *(self.expected_names() - {name} for name in sorted(self.expected_names()))):
            self.junit_with(names)
            for lane in ("product-tests:nevrotick-engine", "optimized-tests:nevrotick-engine"):
                with self.subTest(lane=lane, missing=self.expected_names() - names), \
                        self.assertRaisesRegex(VERIFY.ENV.Incomplete, "mandatory qualified"):
                    VERIFY.validate_test_result(lane, "", self.work, profile="engine-ke-association")
        # The original no-feature row continues to admit its own healthy report.
        self.junit_with(set())
        self.assertEqual(VERIFY.validate_test_result("product-tests:nevrotick-engine", "", self.work)["executed"], 28)

    def test_names_from_other_binary_or_skipped_cases_cannot_stand_in_for_units(self):
        for suite, outcome in (("nevrotick-engine::unrelated", None), ("foreign", None),
                               ("nevrotick-engine", "skipped"), ("nevrotick-engine", "failure"),
                               ("nevrotick-engine", "error")):
            self.junit_with(self.expected_names(), unit_suite=suite, outcome=outcome)
            for lane in ("product-tests:nevrotick-engine", "optimized-tests:nevrotick-engine"):
                with self.subTest(lane=lane, suite=suite, outcome=outcome), self.assertRaises(VERIFY.ENV.Incomplete):
                    VERIFY.validate_test_result(lane, "", self.work, profile="engine-ke-association")

    def test_foreign_test_profile_is_not_silently_defaulted(self):
        self.junit_with(self.expected_names())
        with self.assertRaises(VERIFY.ENV.Incomplete):
            VERIFY.validate_test_result("product-tests:nevrotick-engine", "", self.work, profile="foreign")


if __name__ == "__main__":
    unittest.main()
