"""Run selected real metadata tests in a disposable source tree.

This runner changes unittest reporting and ordering only. Production imports,
handler calls and the tests' isolated command-line subprocesses remain intact.
"""

from __future__ import annotations

import argparse
from functools import partial
import json
from pathlib import Path
import sys
import time
from types import FrameType, ModuleType, TracebackType
from typing import Literal, TextIO
import unittest


ErrorInfo = tuple[type[BaseException], BaseException, TracebackType | None]
FailurePhase = Literal["body", "assertion", "fixture", "fixture-selection", "unknown"]


def _failure_phase(test: unittest.TestCase, trace: TracebackType | None) -> FailurePhase:
    """Identify CPython unittest's actual dispatch for this case before formatting."""
    if trace is None:
        return "unknown"
    # A subtest catches the exception inside the dispatch. Follow the first
    # user frame's callers so both ordinary and subtest failures see that call.
    while trace.tb_next is not None and trace.tb_frame.f_globals is vars(unittest.case):
        trace = trace.tb_next
    frame: FrameType | None = trace.tb_frame
    while frame is not None:
        if frame.f_globals is vars(unittest.case) and frame.f_locals.get("self") is test:
            if frame.f_code is unittest.TestCase._callTestMethod.__code__:
                return "body"
            if frame.f_code in (unittest.TestCase._callSetUp.__code__, unittest.TestCase._callTearDown.__code__,
                                unittest.TestCase._callCleanup.__code__):
                return "fixture"
        frame = frame.f_back
    return "unknown"


class RecordingResult(unittest.TextTestResult):
    """Retain the actual test IDs and durations for selection admission."""

    def __init__(self, stream: TextIO, descriptions: bool, verbosity: int, *,
                 root: Path | None = None, **keywords: int | None) -> None:
        super().__init__(stream, descriptions, verbosity, **keywords)
        self.root: Path | None = root
        self.failure_phase: FailurePhase | None = None
        self.error_origin: dict[str, object] | None = None
        self.executed_ids: list[str] = []
        self.test_durations: dict[str, float] = {}

    def _record_failure(self, test: unittest.TestCase, err: ErrorInfo,
                        subtest: unittest.TestCase | None = None) -> None:
        """Keep phase separate from the raising frame in a loaded module of this worker."""
        trace: TracebackType | None = err[2]
        self.failure_phase = _failure_phase(test, trace)
        if self.failure_phase != "body" or trace is None:
            return
        if issubclass(err[0], test.failureException):
            # Older reports marked both prerequisite assertions and real failures as body.
            self.failure_phase = "assertion"
            return
        if self.root is None:
            return
        while trace.tb_next is not None:
            trace = trace.tb_next
        source: Path = Path(trace.tb_frame.f_code.co_filename)
        fixture: bool = source == self.root / "metadata/tests/fixture_edits.py"
        if not fixture and (source.parent != self.root / "metadata/pipeline" or source.suffix != ".py"):
            return
        module: ModuleType | None = sys.modules.get(source.stem if fixture else "metadata.pipeline." + source.stem)
        function: str = trace.tb_frame.f_code.co_name
        if (module is None or vars(module) is not trace.tb_frame.f_globals
                or module.__file__ != str(source) or function == "<module>"):
            return
        if fixture:
            if (err[0] is not vars(module).get("FixtureUnavailable")
                    or function not in ("require_selector", "inject_source")
                    or getattr(vars(module).get(function), "__code__", None) is not trace.tb_frame.f_code):
                return
            self.failure_phase = "fixture-selection"
        failed: unittest.TestCase = test if subtest is None else subtest
        self.error_origin = {"test": failed.id(), "source": source.relative_to(self.root).as_posix(),
                             "line": trace.tb_lineno, "function": function}

    def addError(self, test: unittest.TestCase, err: ErrorInfo) -> None:
        """Inspect the live traceback before unittest formats it into diagnostic text."""
        self._record_failure(test, err)
        super().addError(test, err)

    def addFailure(self, test: unittest.TestCase, err: ErrorInfo) -> None:
        self._record_failure(test, err)
        super().addFailure(test, err)

    def addSubTest(self, test: unittest.TestCase, subtest: unittest.TestCase, err: ErrorInfo | None) -> None:
        """Subtest errors bypass addError and carry the subtest's own identity."""
        if err is not None:
            self._record_failure(test, err, subtest)
        super().addSubTest(test, subtest, err)

    def startTest(self, test: unittest.TestCase) -> None:
        super().startTest(test)
        self.executed_ids.append(test.id())
        self.started: float = time.monotonic()

    def stopTest(self, test: unittest.TestCase) -> None:
        self.test_durations[test.id()] = time.monotonic() - self.started
        super().stopTest(test)


def test_ids(suite):
    result = []
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            result.extend(test_ids(item))
        else:
            result.append(item.id())
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--selection", type=Path)
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    root = args.root.resolve(strict=True)
    sys.path.insert(0, str(root))
    sys.path.insert(0, str(root / "metadata/tests"))
    loader = unittest.TestLoader()
    if args.selection:
        names = json.loads(args.selection.read_text(encoding="utf-8"))
        if (not names or any(type(name) is not str or not name for name in names)
                or len(names) != len(set(names))):
            raise ValueError("A nonempty test selection is required")
        suite = loader.loadTestsFromNames(names)
    else:
        suite = loader.discover(str(root / "metadata/tests"))
    discovered = suite.countTestCases()
    discovered_ids = test_ids(suite)
    if args.selection and discovered != len(names):
        raise ValueError("Each selected test ID must resolve to exactly one test")
    started = time.monotonic()
    runner: unittest.TextTestRunner = unittest.TextTestRunner(
        verbosity=2, failfast=True, resultclass=partial(RecordingResult, root=root))
    result: unittest.TestResult = runner.run(suite)
    if not isinstance(result, RecordingResult):
        raise RuntimeError("Missing runner observations")
    report: dict[str, object] = {
        "discovered": discovered,
        "discovered_ids": discovered_ids,
        "executed_ids": result.executed_ids,
        "test_durations": result.test_durations,
        "run": result.testsRun,
        "failures": [{"test": test.id(), "traceback": trace} for test, trace in result.failures],
        "errors": [{"test": test.id(), "traceback": trace} for test, trace in result.errors],
        "skipped": [{"test": test.id(), "reason": reason} for test, reason in result.skipped],
        "expected_failures": [{"test": test.id(), "traceback": trace}
                              for test, trace in result.expectedFailures],
        "unexpected_successes": [test.id() for test in result.unexpectedSuccesses],
        "elapsed": time.monotonic() - started,
        "successful": (result.wasSuccessful() and discovered > 0
                       and result.testsRun == discovered and not result.skipped
                       and not result.expectedFailures and not result.unexpectedSuccesses),
    }
    if result.failure_phase is not None:
        report["failure_phase"] = result.failure_phase
    if result.error_origin is not None:
        report["error_origin"] = result.error_origin
    args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    return 0 if report["successful"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
