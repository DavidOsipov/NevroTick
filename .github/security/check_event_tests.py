"""Require the reviewed cleanup cases and one successful run of every discovered event test."""

from collections import Counter
from collections.abc import Iterator
from pathlib import Path
import sys
import unittest


REQUIRED: frozenset[str] = frozenset({
    "test_event_resource_build.EventPublicationTests.test_link_scratch_cleanup_preserves_original_exception",
    "test_event_resource_build.EventPublicationTests.test_link_scratch_cleanup_controls_publication_and_diagnostics",
})


def discovered_ids(suite: unittest.TestSuite) -> Iterator[str]:
    """Read each leaf before unittest consumes the suite, retaining duplicate identities."""
    for test in suite:
        if isinstance(test, unittest.TestSuite):
            yield from discovered_ids(test)
        else:
            yield unittest.TestCase.id(test)


def main() -> int:
    """Run the candidate's event suite once. Incomplete discovery or execution fails the job."""
    metadata: Path = Path(__file__).resolve().parents[2] / "metadata"
    suite: unittest.TestSuite = unittest.TestLoader().discover(str(metadata), "test_event_resource_build.py")
    discovered: Counter[str] = Counter(discovered_ids(suite))
    missing: list[str] = sorted(REQUIRED.difference(discovered))
    if missing:
        print("Missing required event tests:", *missing, file=sys.stderr)
        return 1
    if any(count != 1 for count in discovered.values()):
        print("Duplicate event test discovery.", file=sys.stderr)
        return 1

    started: Counter[str] = Counter()
    passed: Counter[str] = Counter()

    class EventResult(unittest.TextTestResult):
        """Record the same module, class and method at start and after successful cleanup."""

        def startTest(self, test: unittest.TestCase) -> None:
            super().startTest(test)
            started[unittest.TestCase.id(test)] += 1

        def addSuccess(self, test: unittest.TestCase) -> None:
            super().addSuccess(test)
            passed[unittest.TestCase.id(test)] += 1

    runner: unittest.TextTestRunner = unittest.TextTestRunner(verbosity=2, resultclass=EventResult)
    result: unittest.TestResult = runner.run(suite)
    if (not result.wasSuccessful() or result.skipped or result.expectedFailures
            or result.unexpectedSuccesses or result.shouldStop or result.testsRun != len(discovered)
            or started != discovered or passed != discovered):
        print("Every discovered event test must run and pass exactly once.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    try:
        status: int = main()
    except SystemExit:
        print("Event tests exited before accounting completed.", file=sys.stderr)
        status = 1
    raise SystemExit(status)
