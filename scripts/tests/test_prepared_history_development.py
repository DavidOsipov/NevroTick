"""Exercise the development entry and real registry/diagnostic readers; no compiler."""
from __future__ import annotations

import importlib.util
from contextlib import ExitStack, redirect_stdout
import io
import json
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


def diagnostic(source: str, specimen: dict) -> str:
    """Build a controlled rustc envelope for the real diagnostic reader."""
    return json.dumps({
        "$message_type": "diagnostic", "level": "error",
        "code": {"code": specimen["code"], "explanation": None},
        "message": " ".join(specimen["tokens"]), "children": [], "rendered": None,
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

    def exercise(self, *, fault: str = "", publication_elapsed: float | None = None
                 ) -> tuple[int, dict, list, int]:
        """Run the actual entry/registry with controlled subprocess observations."""
        calls: list = []
        finishes: list = []
        deadlines: list[float] = []
        helper = VERIFY["ADAPTIVE_CONTRACTS"]
        original_timeout = COMMON.remaining_timeout

        def remaining(deadline, maximum):
            deadlines.append(deadline)
            return original_timeout(deadline, maximum)

        class Session:
            """Own fresh fake files while retaining real causal result readers."""

            def __init__(self, root, args, report, scope, settings, inputs):
                self.report = report
                self.output = args.output_dir
                self.output.mkdir(mode=0o700)
                self.work = self.output / "work"
                self.work.mkdir(mode=0o700)
                self.stable = Path("/admitted/stable")
                self.product_identity = {"Cargo.toml": "test-product"}
                self.identity = {name: "test-helper" for name in inputs}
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
                    actual = helper.prepared_append_must_use_example()
                    if fault == "wrong-lint":
                        actual = {**actual, "tokens": ["unused", "UnrelatedType"]}
                    result.update(exit_code=1, output=diagnostic(source, actual))
                elif label == "external-legal-execution":
                    result["output"] = ("unrelated\n" if fault == "failed-legal" else
                                        "legal-prepared-adaptive-append\n")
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

        def publish(path, text, *args, **kwargs):
            result = original_write(path, text, *args, **kwargs)
            if path.name == "development.json":
                clock[0] = 100.0 + publication_elapsed
            return result

        with tempfile.TemporaryDirectory() as temporary, ExitStack() as patches:
            if publication_elapsed is not None:
                patches.enter_context(patch.object(MODULE.time, "monotonic", side_effect=lambda: clock[0]))
                patches.enter_context(patch.object(Path, "write_text", publish))
            output = Path(temporary) / "output"
            with patch.object(MODULE, "_load_verifier", return_value=VERIFY), \
                    patch.object(COMMON, "Session", Session), \
                    patch.object(COMMON, "library_artifact", return_value="fake artifact"), \
                    patch.object(COMMON, "remaining_timeout", side_effect=remaining), \
                    patch.dict(globals_, {"copy_contract_dependencies": dependencies}):
                status = MODULE.main([
                    "--output-dir", str(output), "--vendor-dir", temporary])
            report = json.loads((output / "development.json").read_text())
        if not fault:
            self.assertGreaterEqual(len(deadlines), 9)
            self.assertEqual(len(set(deadlines)), 1)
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

                def fail_after_ownership(root, args, report, *unused):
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
