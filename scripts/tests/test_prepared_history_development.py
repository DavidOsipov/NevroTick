"""Exercise the development entry and real registry/diagnostic readers; no compiler."""
from __future__ import annotations

import importlib.util
from contextlib import ExitStack, redirect_stdout
import io
import json
import os
from pathlib import Path
import runpy
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "prepared_history_development", ROOT / "scripts/verify-prepared-history-development.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
VERIFY = runpy.run_path(str(ROOT / "scripts/verify-core-analysis.py"))
COMMON = VERIFY["COMMON"]
EXPECTED = {
    "legal_prepared_adaptive_append": None,
    "adaptive_prepared_private_update": "E0451",
    "adaptive_prepared_exclusive_owner": "E0499",
    "adaptive_prepared_double_commit": "E0382",
    "adaptive_prepared_clone_bound": "E0277",
    "adaptive_prepared_copy_bound": "E0277",
    "adaptive_prepared_forwarded_append": "unused_must_use",
}
CONDITIONED_EXPECTED = {
    "legal_prepared_conditioned_append": None,
    "conditioned_prepared_forwarded_append": "unused_must_use",
}
EXPECTED_NOTE = "check every contributing observation before committing or cancelling the append"


def diagnostic(source: str, specimen: dict, *, note: str | None = None) -> str:
    """Build a controlled rustc envelope for the real diagnostic reader."""
    children: list[dict[str, object]] = [] if note is None else [{
        "message": note, "level": "note", "code": None, "children": [], "spans": [], "rendered": None}]
    return json.dumps({
        "$message_type": "diagnostic", "level": "error",
        "code": {"code": specimen["code"], "explanation": None},
        "message": " ".join(specimen["tokens"]), "children": children, "rendered": None,
        "spans": [{"file_name": source, "byte_start": 0, "byte_end": 1,
                   "line_start": specimen["line"], "line_end": specimen["line"],
                   "column_start": 1, "column_end": 2, "is_primary": True,
                   "text": [{"text": specimen.get("call", "value"),
                             "highlight_start": 1, "highlight_end": 2}],
                   "label": None, "suggested_replacement": None,
                   "suggestion_applicability": None, "expansion": None}],
    })


class PreparedDevelopmentTests(unittest.TestCase):
    """The fake execution boundary preserves actual dispatch and attribution."""

    def exercise(self, *, fault: str = "", publication_elapsed: float | None = None,
                 conditioned: bool = False,
                 conditioned_type: str = "PreparedConditionedAppend") -> tuple[int, dict, list, int]:
        """Run the actual entry/registry with controlled subprocess observations."""
        calls: list = []
        finishes: list = []
        deadlines: list[float] = []
        subjects: list[dict[str, str]] = []
        original_timeout = COMMON.remaining_timeout

        def remaining(deadline, maximum):
            deadlines.append(deadline)
            return original_timeout(deadline, maximum)

        class Session:
            """Own fresh fake files while retaining real causal result readers."""

            def __init__(self, root, args, report, scope, settings, inputs, **options):
                self.report = report
                self.output = args.output_dir
                self.output.mkdir(mode=0o700)
                self.work = self.output / "work"
                self.work.mkdir(mode=0o700)
                self.stable = Path("/admitted/stable")
                self.product_identity = {"Cargo.toml": "test-product"}
                self.identity = {name: "test-helper" for name in inputs}
                subjects.append(scope.select("all"))
                deadlines.append(options["wall_deadline"])
                calls.append(("session", settings, inputs))

            def protect(self, path):
                self.assert_exists(path)

            @staticmethod
            def assert_exists(path):
                if not path.exists():
                    raise AssertionError("missing sealed input")

            def run(self, label, command, timeout, **options):
                calls.append((label, list(command), options))
                result = {"exit_code": 0, "failure": None, "output": ""}
                source = next((item for item in command if item.endswith(".rs")), "")
                specimen = options.get("specimen")
                if specimen:
                    actual = dict(specimen)
                    if fault == "wrong-ecode":
                        actual["code"] = "E0308"
                    result.update(exit_code=1, output=diagnostic(source, actual))
                elif options.get("negative"):
                    note: str | None = None
                    if conditioned:
                        path: Path = self.work / "prepared-lint-input" / Path(source).name
                        line: int = path.read_text().splitlines().index("    wrapper(attempt);") + 1
                        actual = {
                            "code": "unused_must_use", "line": line + 1 if fault == "wrong-line" else line,
                            "tokens": [f"unused `{conditioned_type}` that must be used"],
                            "call": "wrapper();" if fault == "wrong-call" else "wrapper(attempt);",
                        }
                        if fault == "wrong-type":
                            actual["tokens"] = ["unused `PreparedFixtureAdaptiveAppend` that must be used"]
                        if fault != "missing-note":
                            note = EXPECTED_NOTE + ("!" if fault == "wrong-note" else "")
                    else:
                        actual = {
                            "code": "unused_must_use", "line": 5, "call": "wrapper(attempt);",
                            "tokens": ["unused `PreparedFixtureAdaptiveAppend` that must be used"],
                        }
                    if fault == "wrong-lint":
                        actual = {**actual, "tokens": ["unused `UnrelatedType` that must be used"]}
                    result.update(exit_code=1, output=diagnostic(source, actual, note=note))
                elif label == "external-legal-execution":
                    marker: str = ("legal-prepared-conditioned-append\n" if conditioned else
                                   "legal-prepared-adaptive-append\n")
                    result["output"] = "unrelated\n" if fault == "failed-legal" else marker
                    if fault == "failed-legal-exit":
                        result["exit_code"] = 1
                elif source:
                    name = command[command.index("--crate-name") + 1]
                    (self.work / "contracts" / name).write_bytes(b"fake executable")
                self.report["lanes"].append({"lane": label, "command": command, **result})
                if specimen:
                    COMMON.compiler_cause(result, specimen, source)
                elif options.get("negative"):
                    if result["exit_code"] == 0 or options["negative"] not in result["output"]:
                        raise COMMON.Incomplete("Seeded control did not reach its intended actual failure.")
                else:
                    COMMON.PRODUCT.ENV.require_ok({**result, "command": command})
                return result["output"]

            def finish(self):
                finishes.append(True)
                if fault == "bookend":
                    raise COMMON.Incomplete("controlled bookend identity failure")
                self.report["analysis_admission_after"] = {"unchanged": True}

        def dependencies(session, *args, **kwargs):
            target = session.work / "contract-deps"
            target.mkdir(mode=0o700)
            for name in ("libtime_core.rlib", "libtime_domain.rlib"):
                (target / name).write_bytes(b"fake dependency")
            return target

        globals_ = VERIFY["_external_contract_registry"].__globals__
        clock: list[float] = [100.0]
        original_write = Path.write_text
        original_link = os.link

        def link(source, destination, **options):
            original_link(source, destination, **options)
            if fault == "late-link" and Path(destination).name == "development.json":
                clock[0] = 100.0 + publication_elapsed

        def publish(path, text, *args, **kwargs):
            if path.name == "development.json" and fault == "reopen" and path.exists():
                raise PermissionError("controlled receipt reopen failure")
            result = original_write(path, text, *args, **kwargs)
            if path.name == "development.json" and fault != "late-link":
                clock[0] = 100.0 + publication_elapsed
            return result

        with tempfile.TemporaryDirectory() as temporary, ExitStack() as patches:
            if publication_elapsed is not None:
                patches.enter_context(patch.object(MODULE.time, "monotonic", side_effect=lambda: clock[0]))
                patches.enter_context(patch.object(Path, "write_text", publish))
                patches.enter_context(patch.object(os, "link", link))
            output = Path(temporary) / "output"
            with patch.object(MODULE, "_load_verifier", return_value=VERIFY), \
                    patch.object(COMMON, "Session", Session), \
                    patch.object(COMMON, "library_artifact", return_value="fake artifact"), \
                    patch.object(COMMON, "remaining_timeout", side_effect=remaining), \
                    patch.dict(globals_, {"copy_contract_dependencies": dependencies}):
                args: list[str] = ["--output-dir", str(output), "--vendor-dir", temporary]
                if conditioned:
                    args.append("--conditioned")
                status = MODULE.main(args)
            report = json.loads((output / "development.json").read_text())
        if not fault:
            self.assertGreaterEqual(len(deadlines), 5 if conditioned else 10)
            self.assertEqual(len(set(deadlines)), 1)
            if conditioned:
                self.assertEqual(subjects, [
                    {"conditioned_history": "crates/time-core/src/conditioned_fit/history.rs"}])
        return status, report, calls, len(finishes)

    def test_exact_seven_dispatch_and_independent_development_scope(self):
        status, report, calls, finishes = self.exercise()
        self.assertEqual(status, 0)
        self.assertEqual(report["status"], "passed")
        self.assertFalse(report["qualification_passed"])
        self.assertFalse(report["historical_metric_policy_admitted"])
        self.assertEqual(report["selected_controls"], EXPECTED)
        commands = [command for label, command, _ in calls if label != "session"]
        names = [command[command.index("--crate-name") + 1] for command in commands
                 if "--crate-name" in command]
        self.assertEqual(names, list(EXPECTED))
        self.assertEqual(report["completed_controls"], list(EXPECTED))
        self.assertEqual(report["external_contracts"]["legal_executions"], 1)
        self.assertEqual(report["external_contracts"]["negative_compilations"], 5)
        self.assertTrue(report["prepared_forwarder_lint_attributed"])
        self.assertEqual(finishes, 1)
        self.assertEqual(len(VERIFY["ADAPTIVE_CONTRACTS"].contract_examples()), 14)
        self.assertEqual(calls[0][1]["jobs"], 1)
        self.assertIn("scripts/verify-prepared-history-development.py", calls[0][2])

    def test_unrelated_ecode_and_lint_diagnostics_propagate(self):
        for fault in ("wrong-ecode", "wrong-lint"):
            with self.subTest(fault=fault):
                status, report, _, finishes = self.exercise(fault=fault)
                self.assertEqual(status, 1)
                self.assertEqual(report["status"], "incomplete")
                self.assertNotIn("completed_controls", report)
                self.assertIn("unrelated code", report["error"])
                self.assertEqual(finishes, 1)

    def test_conditioned_pair_has_its_own_scope_dispatch_and_receipt(self):
        status, report, calls, finishes = self.exercise(conditioned=True)
        self.assertEqual((status, report["status"], finishes), (0, "passed", 1))
        self.assertFalse(report["qualification_passed"])
        self.assertFalse(report["historical_metric_policy_admitted"])
        self.assertIn("conditioned-history", report["scope"])
        self.assertEqual(report["selected_controls"], CONDITIONED_EXPECTED)
        self.assertEqual(report["completed_controls"], list(CONDITIONED_EXPECTED))
        self.assertEqual(calls[0][1]["contracts_wall_seconds"], 300)
        self.assertIn("scripts/tests/test_prepared_history_development.py", calls[0][2])
        self.assertEqual([command[command.index("--crate-name") + 1] for _, command, _ in calls
                          if "--crate-name" in command], list(CONDITIONED_EXPECTED))
        self.assertEqual(report["external_contracts"]["legal_executions"], 1)
        self.assertEqual(report["external_contracts"]["negative_compilations"], 0)
        self.assertEqual(report["prepared_forwarder_specimen"]["note"], EXPECTED_NOTE)
        self.assertTrue(report["prepared_forwarder_lint_attributed"])

    def test_conditioned_requires_legal_execution_and_exact_forwarded_cause(self):
        for fault, message in (("failed-legal", "exact marker"), ("wrong-lint", "unrelated code"),
                               ("wrong-type", "unrelated code"),
                               ("wrong-line", "primary span"), ("wrong-call", "owned wrapper call"),
                               ("missing-note", "exact must-use note"),
                               ("wrong-note", "exact must-use note")):
            with self.subTest(fault=fault):
                status, report, _, finishes = self.exercise(conditioned=True, fault=fault)
                self.assertEqual((status, report["status"], finishes), (1, "incomplete", 1))
                self.assertIn(message, report["error"])
                self.assertNotIn("completed_controls", report)
                self.assertNotIn("prepared_forwarder_lint_attributed", report)

    def test_conditioned_lint_requires_the_discarded_type_itself(self) -> None:
        """Keep the same wrapper, lint and handling note while changing the diagnosed type."""
        for owner in ("PreparedConditionedAppend<'_>", "time_core::PreparedConditionedAppend",
                      "time_core::conditioned_fit::PreparedConditionedAppend<'history>"):
            with self.subTest(owner=owner):
                status, report, _, finishes = self.exercise(conditioned=True, conditioned_type=owner)
                self.assertEqual((status, report["status"], finishes), (0, "passed", 1))
                self.assertTrue(report["prepared_forwarder_lint_attributed"])
        for owner in ("PreparedConditionedAppend2", "PreparedConditionedAppendResult",
                      "OtherPreparedConditionedAppend", "PreparedConditionedAppend::Other",
                      "Result<PreparedConditionedAppend<'_>, Error>"):
            with self.subTest(owner=owner):
                status, report, _, finishes = self.exercise(conditioned=True, conditioned_type=owner)
                self.assertEqual((status, report["status"], finishes), (1, "incomplete", 1))
                self.assertIn("outcome type", report["error"])
                self.assertNotIn("prepared_forwarder_lint_attributed", report)
                self.assertNotIn("completed_controls", report)

    def test_failed_legal_stops_negative_dispatch_and_retains_failure(self):
        for fault, message in (("failed-legal", "exact marker"),
                               ("failed-legal-exit", "Command failed")):
            with self.subTest(fault=fault):
                status, report, calls, finishes = self.exercise(fault=fault)
                self.assertEqual(status, 1)
                self.assertIn(message, report["error"])
                self.assertEqual(report["external_contracts"]["negative_compilations"], 0)
                self.assertEqual(len([label for label, _, _ in calls
                                      if label.startswith("external-consumer-")]), 1)
                self.assertEqual(finishes, 1)

    def test_bookend_failure_cannot_publish_passed(self):
        status, report, _, finishes = self.exercise(fault="bookend")
        self.assertEqual(status, 1)
        self.assertEqual(report["status"], "incomplete")
        self.assertIn("bookend identity", report["bookend_error"])
        self.assertEqual(finishes, 1)

    def test_help_cannot_load_or_execute_compiler_machinery(self):
        with patch.object(MODULE, "_load_verifier", side_effect=AssertionError("unexpected load")), \
                redirect_stdout(io.StringIO()) as output, self.assertRaises(SystemExit) as result:
            MODULE.main(["--help"])
        self.assertEqual(result.exception.code, 0)
        self.assertIn("--vendor-dir", output.getvalue())
        self.assertIn("--output-dir", output.getvalue())

    def test_constructor_failure_never_overwrites_unowned_output(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            receipt = output / "development.json"
            receipt.write_text("existing receipt\n")
            with patch.object(MODULE, "_load_verifier", return_value=VERIFY), \
                    patch.object(COMMON, "Session", side_effect=FileExistsError("owned elsewhere")):
                status = MODULE.execute(SimpleNamespace(output_dir=output, vendor_dir=output))
            self.assertEqual(status, 1)
            self.assertEqual(receipt.read_text(), "existing receipt\n")

    def test_constructor_failure_retains_only_the_exact_created_output(self):
        for stage in ("before-ownership", "after-ownership", "different-marker"):
            with self.subTest(stage=stage), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary) / "new-output"
                other = Path(temporary) / "other-output"
                other.mkdir()
                original = other / "development.json"
                original.write_text("unrelated receipt\n")

                def fail_after_ownership(root, args, report, *unused, **options):
                    if stage != "before-ownership":
                        args.output_dir.mkdir(mode=0o700)
                        report["owned_output"] = str(other if stage == "different-marker" else output)
                    raise ValueError("original constructor source capture failure")

                with patch.object(MODULE, "_load_verifier", return_value=VERIFY), \
                        patch.object(COMMON, "Session", side_effect=fail_after_ownership) as constructor:
                    status = MODULE.main([
                        "--output-dir", str(output), "--vendor-dir", temporary])
                self.assertEqual(status, 1)
                constructor.return_value.finish.assert_not_called()
                self.assertEqual(original.read_text(), "unrelated receipt\n")
                if stage == "after-ownership":
                    report = json.loads((output / "development.json").read_text())
                    self.assertEqual(report["status"], "incomplete")
                    self.assertEqual(report["error"], "original constructor source capture failure")
                    self.assertNotIn("source_tool_vendor_bookends_passed", report)
                elif stage == "before-ownership":
                    self.assertFalse(output.exists())
                else:
                    self.assertEqual(list(output.iterdir()), [])

    def test_expired_shared_budget_dispatches_no_compiler(self):
        with patch.object(MODULE, "WALL_SECONDS", 0):
            status, report, calls, finishes = self.exercise(fault="expired")
        self.assertEqual(status, 1)
        self.assertFalse(report["deadline_respected"])
        self.assertIn("unexpired bounded shared deadline", report["error"])
        self.assertEqual([label for label, _, _ in calls], ["session"])
        self.assertEqual(finishes, 1)

    def test_original_deadline_reaches_real_session_and_namespace_dispatch(self):
        """Intercept the first compiler after controlled source and namespace work."""
        runtime = COMMON.RUNTIME
        product = COMMON.PRODUCT
        identity = {".cargo/mutants.toml": product.sha256(ROOT / ".cargo/mutants.toml")}
        for elapsed, check_seconds, sandbox_seconds, session_cap, launch_cap in (
                (297.0, 1.0, 0.0, 2, 2), (298.5, 2.0, 0.0, None, None),
                (298.0, 2.0, 0.0, None, None), (298.0, 1.5, 0.0, None, None),
                (297.0, 1.0, 2.0, 2, None), (297.0, 1.0, 1.0, 2, 1)):
            with self.subTest(elapsed=elapsed, check=check_seconds, sandbox=sandbox_seconds), \
                    tempfile.TemporaryDirectory() as temporary, ExitStack() as patches:
                now: float = 100.0
                admissions: int = 0
                output = Path(temporary) / "result"

                def admit(root):
                    nonlocal now, admissions
                    admissions += 1
                    if admissions == 1:
                        now += elapsed
                    elif admissions == 2:
                        now += check_seconds
                    return {}, identity

                def sandbox(root, work, command, **options):
                    nonlocal now
                    now += sandbox_seconds
                    return command

                tools = {"stable": Path("/stable"), "base": Path("/base"), "readonly_roots": (),
                         "policy": {"common_nightly": "nightly"}, "policy_sha256": "policy",
                         "inventories": [], "admission_profile": "stable-core",
                         "installation_pointer": "installation", "installation_pointer_sha256": "pin"}
                patches.enter_context(patch.object(MODULE, "_load_verifier", return_value=VERIFY))
                patches.enter_context(patch.object(MODULE.time, "monotonic", side_effect=lambda: now))
                patches.enter_context(patch.object(COMMON, "_require_private_output"))
                patches.enter_context(patch.object(product, "admit_product", side_effect=admit))
                patches.enter_context(patch.object(product, "admit_vendor", return_value={}))
                patches.enter_context(patch.object(COMMON.ANALYSIS, "admit", return_value=tools))
                dispatch = patches.enter_context(patch.object(runtime, "run", wraps=runtime.run))
                patches.enter_context(patch.object(runtime, "sandbox_command", side_effect=sandbox))
                launch = patches.enter_context(patch.object(
                    runtime.ENV, "run", side_effect=COMMON.Incomplete("controlled compiler interception")))
                status = MODULE.main(["--output-dir", str(output), "--vendor-dir", temporary])
                self.assertEqual(status, 1)
                report = json.loads((output / "development.json").read_text())
                self.assertTrue(report["source_tool_vendor_bookends_passed"])
                self.assertEqual(admissions, 3)
                if session_cap is None:
                    dispatch.assert_not_called()
                else:
                    dispatch.assert_called_once()
                    self.assertEqual(dispatch.call_args.kwargs["timeout"], session_cap)
                    self.assertEqual(dispatch.call_args.kwargs["cpu_seconds"], session_cap)
                if launch_cap is None:
                    launch.assert_not_called()
                    self.assertIn("budget", report["error"])
                else:
                    launch.assert_called_once()
                    self.assertEqual(launch.call_args.args[0][:2], ["/stable/bin/cargo", "build"])
                    self.assertEqual(launch.call_args.kwargs["timeout"], launch_cap)
                    self.assertEqual(launch.call_args.kwargs["wall_deadline"], 400.0)
                    self.assertEqual(report["error"], "controlled compiler interception")

    def test_late_verdict_cannot_leave_a_pass_if_reopen_fails(self):
        for fault in ("reopen", "late-link"):
            with self.subTest(fault=fault):
                status, report, _, finishes = self.exercise(fault=fault, publication_elapsed=301.0)
                self.assertEqual(status, 1)
                self.assertEqual(report["status"], "incomplete")
                self.assertFalse(report["deadline_respected"])
                self.assertEqual(report["elapsed_wall_seconds"], 301.0)
                self.assertEqual(finishes, 1)

    def test_publication_failure_cannot_overwrite_or_leave_a_late_pass(self):
        """Inspect the official path before failed recovery and before teardown."""
        original_link = os.link
        original_open = Path.open
        for occupied in (False, True):
            with self.subTest(occupied=occupied), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                receipt = output / "development.json"
                if occupied:
                    receipt.write_text("unrelated receipt")
                session = SimpleNamespace(output=output, product_identity={}, finish=lambda: None)
                now: float = 100.0
                recovery_attempts: list[Path] = []

                def link(source, destination, **options):
                    nonlocal now
                    original_link(source, destination, **options)
                    now = 401.0

                def deny_recovery(path, mode="r", *args, **options):
                    if path == receipt and mode == "x":
                        self.assertFalse(receipt.exists())
                        recovery_attempts.append(path)
                        raise PermissionError("controlled recovery failure")
                    return original_open(path, mode, *args, **options)

                with (patch.object(MODULE, "_load_verifier", return_value=VERIFY),
                      patch.object(COMMON, "Session", return_value=session),
                      patch.object(MODULE, "_run_controls"),
                      patch.object(MODULE.time, "monotonic", side_effect=lambda: now),
                      patch.object(os, "link", link), patch.object(Path, "open", deny_recovery),
                      redirect_stdout(io.StringIO()) as text):
                    status = MODULE.main(["--output-dir", temporary, "--vendor-dir", temporary])
                summary = json.loads(text.getvalue())
                self.assertEqual(status, 1)
                self.assertEqual(summary["status"], "incomplete")
                self.assertEqual(summary["deadline_respected"], occupied)
                self.assertEqual(summary["publication_error"], "FileExistsError" if occupied else "PermissionError")
                self.assertEqual(recovery_attempts, [] if occupied else [receipt])
                self.assertEqual(list(output.iterdir()), [receipt] if occupied else [])
                if occupied:
                    self.assertEqual(receipt.read_text(), "unrelated receipt")

    def test_verdict_publication_observes_original_deadline_and_exact_neighbor(self):
        for elapsed, expected in ((300.0, 0), (301.0, 1)):
            with self.subTest(publication_elapsed=elapsed):
                status, report, _, finishes = self.exercise(publication_elapsed=elapsed)
                self.assertEqual(status, expected)
                self.assertEqual(report["deadline_respected"], expected == 0)
                self.assertEqual(report["status"], "passed" if expected == 0 else "incomplete")
                self.assertEqual(finishes, 1)
        status, report, _, finishes = self.exercise(fault="bookend", publication_elapsed=301.0)
        self.assertEqual(status, 1)
        self.assertFalse(report["deadline_respected"])
        self.assertIn("bookend identity", report["bookend_error"])
        self.assertEqual(finishes, 1)


if __name__ == "__main__":
    unittest.main()
