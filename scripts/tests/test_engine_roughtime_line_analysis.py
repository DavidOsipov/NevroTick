"""Controls for the Engine Roughtime runner's coverage evidence boundary."""
from __future__ import annotations

import argparse
from contextlib import redirect_stderr, redirect_stdout
from importlib.machinery import ModuleSpec
import importlib.util
import io
import json
from pathlib import Path
import re
import shutil
import tempfile
import textwrap
from types import ModuleType
import unittest
from unittest.mock import patch

ROOT: Path = Path(__file__).resolve().parents[2]
SPEC: ModuleSpec | None = importlib.util.spec_from_file_location(
    "engine_roughtime_line_test", ROOT / "scripts/verify-engine-analysis.py")
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("Engine analysis wrapper is unavailable.")
MODULE: ModuleType = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

LIBRARY: str = "src/lib.rs"
INTEGRATION: str = "tests/roughtime_verification.rs"
ROSTER: dict[str, list[str]] = {
    LIBRARY: [f"roughtime::fixture::unit_{index:02}" for index in range(41)],
    INTEGRATION: [f"fixture::integration_{index:02}" for index in range(69)],
}
LIB_HEADER: str = (
    "     Running unittests src/lib.rs "
    "(/work/target/llvm-cov-target/x86_64-unknown-linux-gnu/debug/build/nevrotick-engine/"
    "0123456789abcdef/out/nevrotick_engine-0123456789abcdef)")
INTEGRATION_HEADER: str = (
    "     Running tests/roughtime_verification.rs "
    "(/work/target/llvm-cov-target/x86_64-unknown-linux-gnu/debug/build/nevrotick-engine/"
    "fedcba9876543210/out/roughtime_verification-fedcba9876543210)")


MODULE_DECLARATION: re.Pattern[str] = re.compile(
    r'(?m)^(?:#\[path = "([^"\n]+)"\]\n)?(?:pub(?:\([^)]+\))? )?mod (\w+)(;| \{)$'
)


def declared_tests(path: Path, prefix: tuple[str, ...] = ()) -> list[str]:
    """Read test identities from the current formatted source's declared module tree."""
    def collect(source: str, directory: Path, names: tuple[str, ...]) -> list[str]:
        result: list[str] = []
        for test in re.finditer(r"(?m)^#\[test\]\nfn (\w+)\(", source):
            result.append("::".join((*names, test[1])))
        for module in MODULE_DECLARATION.finditer(source):
            override: str | None
            name: str
            placement: str
            override, name, placement = module.groups()
            qualified: tuple[str, ...] = (*names, name)
            if placement == ";":
                child: Path = path.parent / override if override else directory / (name + ".rs")
                result.extend(declared_tests(child, qualified))
            else:
                body: str = source[module.end():]
                close: re.Match[str] | None = re.search(r"(?m)^}", body)
                if close is None:
                    raise AssertionError("Inline test module has no closing delimiter.")
                result.extend(collect(textwrap.dedent(body[:close.start()]), directory / name, qualified))
        return result

    return sorted(collect(path.read_text(), path.with_suffix(""), prefix))


def libtest_block(header: str, names: list[str], filtered: int) -> str:
    """Construct a literal-shaped transcript without invoking Cargo or libtest."""
    count: int = len(names)
    cases: str = "".join(f"test {name} ... ok\n" for name in reversed(names))
    return (
        f"{header}\n\nrunning {count} tests\n{cases}\n"
        f"test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; "
        f"{filtered} filtered out; finished in 0.12s\n"
    )


class RoughtimeLineExecutionTests(unittest.TestCase):
    """Check identity and terminal evidence through the actual result reader."""

    def test_reconciles_both_selected_binaries(self) -> None:
        text: str = self.healthy()
        result: dict[str, list[str]] = MODULE.roughtime_line_execution(text, ROSTER)
        self.assertEqual({key: sorted(names) for key, names in result.items()}, ROSTER)

    def test_refuses_identity_and_status_changes(self) -> None:
        text: str = self.healthy()
        unit: str = ROSTER[LIBRARY][0]
        neighbor: str = ROSTER[LIBRARY][1]
        integration: str = ROSTER[INTEGRATION][0]
        cases: dict[str, str] = {
            "same-count substitution": text.replace(unit, "roughtime::fixture::alien", 1),
            "same-count duplicate": text.replace(unit, neighbor, 1),
            "wrong binary": text.replace(unit, "swap_marker", 1)
            .replace(integration, unit, 1).replace("swap_marker", integration, 1),
            "duplicate binary": text.replace(INTEGRATION_HEADER, LIB_HEADER, 1),
            "wrong executable in correct header": text.replace(
                "/out/nevrotick_engine-", "/out/roughtime_verification-", 1),
            "ignored case": text.replace(f"test {unit} ... ok", f"test {unit} ... ignored", 1)
            .replace("41 passed; 0 failed; 0 ignored", "40 passed; 0 failed; 1 ignored", 1),
            "undeclared ignored case": text.replace(
                f"test {unit} ... ok", f"test {unit} ... ok\ntest extra ... ignored", 1),
            "extra filtered case": text.replace("318 filtered out", "319 filtered out", 1),
            "previous filtered count": text.replace("318 filtered out", "317 filtered out", 1),
            "preliminary filtered count": text.replace("318 filtered out", "316 filtered out", 1),
            "historical filtered count": text.replace("318 filtered out", "311 filtered out", 1),
            "previous library count": (libtest_block(LIB_HEADER, ROSTER[LIBRARY][:-1], 318)
                                       + "\n" + libtest_block(INTEGRATION_HEADER, ROSTER[INTEGRATION], 0)),
            "previous integration count": (libtest_block(LIB_HEADER, ROSTER[LIBRARY], 318)
                                           + "\n" + libtest_block(INTEGRATION_HEADER, ROSTER[INTEGRATION][:-1], 0)),
        }
        for label, damaged in cases.items():
            with self.subTest(label=label), self.assertRaises(MODULE.Incomplete):
                MODULE.roughtime_line_execution(damaged, ROSTER)

    @staticmethod
    def healthy() -> str:
        return (libtest_block(LIB_HEADER, ROSTER[LIBRARY], 318) + "\n"
                + libtest_block(INTEGRATION_HEADER, ROSTER[INTEGRATION], 0))


class RoughtimeLineAdmissionTests(unittest.TestCase):
    """Check policy, manifest and CLI role isolation without opening a Session."""

    def test_reads_exact_current_declarations_by_binary(self) -> None:
        roster: dict[str, list[str]]
        _, roster = MODULE.read_roughtime_line_policy(ROOT)
        engine: Path = ROOT / "crates/nevrotick-engine"
        self.assertIn(
            '#[cfg(feature = "roughtime-verification")]\npub mod roughtime;',
            (engine / LIBRARY).read_text(),
        )
        declared: dict[str, list[str]] = {
            LIBRARY: declared_tests(engine / "src/roughtime.rs", ("roughtime",)),
            INTEGRATION: declared_tests(engine / INTEGRATION),
        }
        self.assertEqual({binary: len(names) for binary, names in declared.items()},
                         {LIBRARY: 41, INTEGRATION: 69})
        self.assertEqual(roster, declared)

    def test_registered_sources_separate_fixture_implementations(self) -> None:
        policy: dict[str, object]
        policy, _ = MODULE.read_roughtime_line_policy(ROOT)
        fixture_declarations: str = (
            r'(?:#\[path = "[^"\n]+"\]\s*)?'
            r"(?:pub\([^)]+\) )?(?:mod \w+;|use [^;]+;)"
        )
        for path in policy["critical_files"]:
            source: str = (ROOT / path).read_text()
            for attribute in re.finditer(r"(?m)^[ \t]*#\[cfg\(test\)\]\s*", source):
                with self.subTest(path=path, line=source.count("\n", 0, attribute.start()) + 1):
                    self.assertRegex(source[attribute.end():], "^" + fixture_declarations)

    def test_test_source_does_not_supply_production_line_credit(self) -> None:
        scope = MODULE.ROUGHTIME_LINE_SCOPE
        for owner, fixture_name in (("disclosure", "tests"), ("clock_observation", "test_support")):
            production: str = "/work/source/" + scope.select("all")[owner]
            fixture: str = production.removesuffix(".rs") + f"/{fixture_name}.rs"
            production_lines: dict[str, int] = {"count": 100, "covered": 89}
            report: dict[str, object] = {"data": [{"files": [
                {"filename": production, "summary": {"lines": production_lines}},
                {"filename": fixture, "summary": {"lines": {"count": 300, "covered": 300}}},
            ]}]}
            with self.subTest(owner=owner):
                with self.assertRaisesRegex(MODULE.Incomplete, "below 90 percent"):
                    MODULE.COMMON.coverage_counts(scope, report, production)
                production_lines["covered"] = 90
                self.assertEqual(MODULE.COMMON.coverage_counts(scope, report, production)["covered_lines"], 90)

    def test_reads_current_policy_and_challenges_threshold_and_manifest(self) -> None:
        scope_path: Path = Path("policy/engine-roughtime-line-analysis.json")
        manifest_path: Path = Path("policy/verification-manifest.toml")
        with tempfile.TemporaryDirectory() as folder:
            root: Path = Path(folder)
            (root / "policy").mkdir()
            policy_file: Path = root / scope_path
            manifest_file: Path = root / manifest_path
            shutil.copyfile(ROOT / scope_path, policy_file)
            shutil.copyfile(ROOT / manifest_path, manifest_file)
            policy: dict[str, object]
            roster: dict[str, list[str]]
            policy, roster = MODULE.read_roughtime_line_policy(root)
            self.assertEqual({name: len(cases) for name, cases in roster.items()},
                             {LIBRARY: 41, INTEGRATION: 69})
            self.assertEqual(policy["line_minimum_percent"], 90)
            self.assertEqual(len(policy["critical_files"]), 12)

            policy_bytes: bytes = policy_file.read_bytes()
            policy_file.write_text(json.dumps({**policy, "line_minimum_percent": 89}))
            with self.assertRaisesRegex(MODULE.Incomplete, "differs from its fixed role"):
                MODULE.read_roughtime_line_policy(root)
            policy_file.write_bytes(policy_bytes)

            manifest: str = manifest_file.read_text()
            threshold: str = "security_module_minimum_executable_line_percent = 90"
            self.assertEqual(manifest.count(threshold), 1)
            manifest_file.write_text(manifest.replace(threshold, threshold[:-2] + "89", 1))
            with self.assertRaisesRegex(MODULE.Incomplete, "registered security line threshold"):
                MODULE.read_roughtime_line_policy(root)
            request_owner: str = '"crates/nevrotick-engine/src/roughtime/request.rs"'
            self.assertEqual(manifest.count(request_owner), 2)
            manifest_file.write_text(manifest.replace(
                request_owner, '"crates/ntp-wire/src/roughtime.rs"', 1))
            with self.assertRaisesRegex(MODULE.Incomplete, "registered security owner"):
                MODULE.read_roughtime_line_policy(root)

            clock: str = '"crates/nevrotick-engine/src/roughtime/round/recovery/clock_observation.rs"'
            self.assertEqual(manifest.count(clock), 2)
            for index in (manifest.index(clock), manifest.rindex(clock)):
                with self.subTest(clock_entry=index), self.assertRaisesRegex(
                        MODULE.Incomplete, "registered security owner"):
                    manifest_file.write_text(manifest[:index] + clock.replace(".rs", "_other.rs")
                                             + manifest[index + len(clock):])
                    MODULE.read_roughtime_line_policy(root)

            disclosure: str = '"crates/nevrotick-engine/src/roughtime/round/recovery/disclosure.rs"'
            self.assertEqual(manifest.count(disclosure), 2)
            for changed in (
                manifest.replace(disclosure, '"crates/ntp-wire/src/roughtime.rs"', 1),
                manifest.replace(disclosure, disclosure + ", " + disclosure, 1),
                manifest.replace(disclosure, '"crates/nevrotick-engine/src/roughtime/round/recovery/proof.rs"', 1),
            ):
                with self.subTest(manifest=changed), self.assertRaisesRegex(
                        MODULE.Incomplete, "registered security owner"):
                    manifest_file.write_text(changed)
                    MODULE.read_roughtime_line_policy(root)
            before, separator, after = manifest.rpartition(disclosure)
            self.assertEqual(separator, disclosure)
            for replacement in ('"crates/ntp-wire/src/roughtime.rs"', disclosure + ", " + disclosure):
                with self.subTest(critical_file=replacement), self.assertRaisesRegex(
                        MODULE.Incomplete, "registered security owner"):
                    manifest_file.write_text(before + replacement + after)
                    MODULE.read_roughtime_line_policy(root)

    def test_refuses_missing_misassigned_and_substituted_current_cases(self) -> None:
        scope_path: Path = Path("policy/engine-roughtime-line-analysis.json")
        manifest_path: Path = Path("policy/verification-manifest.toml")
        with tempfile.TemporaryDirectory() as folder:
            root: Path = Path(folder)
            (root / "policy").mkdir()
            shutil.copyfile(ROOT / scope_path, root / scope_path)
            shutil.copyfile(ROOT / manifest_path, root / manifest_path)
            policy, roster = MODULE.read_roughtime_line_policy(root)
            clock: str = (
                "roughtime::round::recovery::publication_tests::"
                "local_clock_readback_refuses_original_round_withdrawal_during_capture"
            )
            required: tuple[tuple[str, str], ...] = (
                (LIBRARY, clock),
                (LIBRARY, "roughtime::round::recovery::publication_tests::round_final_acceptance_rechecks_original_cutoff"),
                (INTEGRATION, "ordered_round::fixed_fallback_admission_preserves_authority_and_retry_debt"),
            )
            binary: str
            case: str
            for binary, case in required:
                self.assertIn(case, roster[binary])
                other: str = INTEGRATION if binary == LIBRARY else LIBRARY
                for label in ("missing", "wrong binary", "same count substitution"):
                    inventory: dict[str, list[str]] = {key: names.copy() for key, names in roster.items()}
                    inventory[binary].remove(case)
                    if label == "wrong binary":
                        other_case: str = inventory[other].pop(0)
                        inventory[binary].append(other_case)
                        inventory[other].append(case)
                    elif label == "same count substitution":
                        alien: str = "roughtime::fixture::alien" if binary == LIBRARY else "fixture::alien"
                        inventory[binary].append(alien)
                    inventory[binary].sort()
                    inventory[other].sort()
                    with self.subTest(case=case, label=label):
                        (root / scope_path).write_text(json.dumps({**policy, "test_inventory": inventory}))
                        expected: str = ("malformed or assigned to the wrong binary" if label == "wrong binary"
                                         else "test roster")
                        with self.assertRaisesRegex(MODULE.Incomplete, expected):
                            MODULE.read_roughtime_line_policy(root)

    def test_stable_session_role_rejects_wider_or_borrowed_scope(self) -> None:
        args: argparse.Namespace = argparse.Namespace(
            profile="roughtime", subject="all", lane="coverage", tool_admission_profile="stable-core")
        scope = MODULE.ROUGHTIME_LINE_SCOPE
        policy: dict[str, str] = {
            "admission_status": "engine-roughtime-line-coverage-only",
            "tool_admission_profile": "stable-core",
        }
        self.assertEqual(MODULE.COMMON.admission_profile(args, scope, policy), "stable-core")
        for key, value in (("profile", "legacy"), ("subject", "library"), ("lane", "mutation")):
            widened: argparse.Namespace = argparse.Namespace(**{**vars(args), key: value})
            with self.subTest(key=key), self.assertRaisesRegex(MODULE.Incomplete, "exact stable coverage-only role"):
                MODULE.COMMON.admission_profile(widened, scope, policy)
        wrong_scope = scope._replace(policy="policy/engine-analysis.json")
        with self.assertRaisesRegex(MODULE.Incomplete, "exact stable coverage-only role"):
            MODULE.COMMON.admission_profile(args, wrong_scope, policy)

    def test_cli_refuses_widening_before_dispatch(self) -> None:
        base: list[str] = ["--profile", "roughtime", "--output-dir", "/unused/analysis",
                           "--vendor-dir", "/unused/vendor"]
        for options in (["--lane", "mutation", "--tool-admission-profile", "stable-core"],
                        ["--lane", "coverage", "--subject", "library", "--tool-admission-profile", "stable-core"],
                        ["--lane", "coverage"]):
            stderr: io.StringIO = io.StringIO()
            with self.subTest(options=options), patch.object(MODULE, "execute") as execute, redirect_stderr(stderr):
                with self.assertRaises(SystemExit) as refused:
                    MODULE.main([*base, *options])
                self.assertEqual(refused.exception.code, 2)
                self.assertIn("only stable-core coverage", stderr.getvalue())
                execute.assert_not_called()

        with patch.object(MODULE, "execute") as execute, redirect_stdout(io.StringIO()):
            result: int = MODULE.main([*base, "--lane", "coverage", "--tool-admission-profile", "stable-core"])
        self.assertEqual(result, 0)
        execute.assert_called_once()
        admitted: argparse.Namespace = execute.call_args.args[0]
        self.assertEqual((admitted.profile, admitted.subject, admitted.lane, admitted.tool_admission_profile),
                         ("roughtime", "all", "coverage", "stable-core"))


if __name__ == "__main__":
    unittest.main()
