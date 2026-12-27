"""Classify raw fail-fast observations and score the reviewed metadata inventory.

The runner and historical review reader retain the original records. Only
validated observations and explicit review transitions can earn score credit.
"""

from __future__ import annotations

from collections import Counter
from collections.abc import Mapping, Sequence
from enum import StrEnum
import math
import re
from typing import Literal, NamedTuple, TypedDict, assert_never


class Outcome(StrEnum):
    """Closed labels with the existing JSON spelling, including non-scoring failures."""

    ASSERTION = "killed-assertion"
    ERROR = "killed-behavior-error"
    SURVIVED = "survived"
    FIXTURE = "incomplete-fixture-anchor"
    TIMEOUT = "timed-out"
    CHILD_TIMEOUT = "timed-out-test-child"
    EXIT = "incomplete-runner-exit"
    REPORT = "incomplete-runner-report"
    SKIPPED = "incomplete-skipped-tests"
    EXPECTATION = "incomplete-expected-failure-or-unexpected-success"
    TEST_SETUP = "unviable-test-setup"
    TEST_IMPORT = "unviable-test-import"
    STARTUP = "startup-review-required"
    SETUP = "setup-review-required"
    IMPORT_TIMEOUT = "timed-out-import"
    DRIVER = "unviable-driver-exception"
    CACHE = "incomplete-source-cache-custody"
    SYNTAX = "unviable-syntax"
    UNCHANGED = "unviable-no-change"
    STARTUP_KILL = "killed-application-startup"
    EQUIVALENT = "equivalent-reviewed"
    MISSING_REVIEW = "incomplete-missing-reviewed-disposition"
    INVALID_REVIEW = "incomplete-invalid-reviewed-outcome"
    INVALID = "incomplete-invalid-outcome"


class Failure(TypedDict):
    test: str
    traceback: str


class Observation(NamedTuple):
    """Only a verified fixture refusal permits advancing the selected test prefix."""

    outcome: Outcome
    failure: Failure | None = None
    consumed: int = 0


def _failure(value: object) -> Failure | None:
    """Copy only the exact nonempty test/trace pair from a runner or retained row."""
    if type(value) is not dict:
        return None
    fields: dict[str, object] = value
    test: object = fields.get("test")
    trace: object = fields.get("traceback")
    if len(fields) != 2 or type(test) is not str or not test or type(trace) is not str or not trace:
        return None
    return {"test": test, "traceback": trace}


def _anchor(failure: Failure) -> bool:
    """Recognize the reviewed source-injection preconditions, never a product kill."""
    test: str = failure["test"]
    trace: str = failure["traceback"]
    return ((test.startswith("test_delivery.ProducerDeliveryCliTests.")
             and "self.assertEqual(text.count(old), 1)" in trace)
            or (test.startswith(("test_lifecycle.CodeIdentityLifecycleTests.",
                                 "test_lifecycle.PublicationFaultTests."))
                and "self.assertEqual(text.count(marker), 1)" in trace))


def inspect_execution(result: object, expected: list[str] | None = None) -> Observation:
    """Bind a runner exit to its exact roster and fail-fast execution prefix."""
    invalid: Observation = Observation(Outcome.REPORT)
    if type(result) is not dict:
        return invalid
    execution: dict[str, object] = result
    if execution.get("timeout") is True:
        return Observation(Outcome.TIMEOUT)
    code: object = execution.get("exit")
    if execution.get("timeout") is not False or type(code) is not int or code not in (0, 1):
        return Observation(Outcome.EXIT)
    raw: object = execution.get("report")
    if type(raw) is not dict:
        return Observation(Outcome.TEST_SETUP) if code == 1 else invalid
    report: dict[str, object] = raw
    successful: object = report.get("successful")
    if type(successful) is not bool or successful != (code == 0):
        return Observation(Outcome.EXIT)
    count: object = report.get("discovered")
    run: object = report.get("run")
    discovered: object = report.get("discovered_ids")
    executed: object = report.get("executed_ids")
    failures: object = report.get("failures")
    errors: object = report.get("errors")
    if (type(count) is not int or type(run) is not int or not 0 <= run <= count
            or type(discovered) is not list or type(executed) is not list
            or type(failures) is not list or type(errors) is not list
            or any(type(report.get(key)) is not list for key in
                   ("skipped", "expected_failures", "unexpected_successes"))):
        return invalid
    roster: list[str] = discovered
    actual: list[str] = executed
    if (len(roster) != count or len(actual) != run
            or any(type(name) is not str or not name for name in roster)
            or any(type(name) is not str for name in actual)
            or len(set(roster)) != count or actual != roster[:run]):
        return invalid
    if not run:
        return invalid if successful else Observation(Outcome.TEST_SETUP)
    assertions: list[object] = failures
    exceptions: list[object] = errors
    if successful:
        if (run != count or (expected is not None and roster != expected) or assertions or exceptions
                or report["skipped"] or report["expected_failures"] or report["unexpected_successes"]):
            return invalid
        return Observation(Outcome.SURVIVED)
    if report["skipped"]:
        return Observation(Outcome.SKIPPED)
    if report["expected_failures"] or report["unexpected_successes"]:
        return Observation(Outcome.EXPECTATION)
    if len(assertions) + len(exceptions) != 1:
        return invalid
    failure: Failure | None = _failure((assertions or exceptions)[0])
    if failure is None:
        return invalid
    test: str = failure["test"]
    if exceptions and "_FailedTest" in test:
        return Observation(Outcome.TEST_IMPORT)
    # unittest reports subtests with a bracketed message or parenthesized parameters.
    if ((expected is not None and roster != expected)
            or (test != actual[-1] and not test.startswith((actual[-1] + " (", actual[-1] + " [")))):
        return invalid
    trace: str = failure["traceback"]
    if "subprocess.TimeoutExpired:" in trace or "TimeoutError:" in trace:
        return Observation(Outcome.CHILD_TIMEOUT)
    # unittest starts counting before setUp and attributes teardown and cleanup
    # to the same ID. Require the selected method's leading frame for a kill.
    method: str = actual[-1].rpartition(".")[2]
    frame: re.Match[str] | None = re.match(
        r'Traceback \(most recent call last\):\n  File "[^"\n]+", line [1-9][0-9]*, in ', trace)
    if frame is None or not trace.startswith(method + "\n", frame.end()):
        return Observation(Outcome.TEST_SETUP)
    if assertions and not re.search(r"\nAssertionError(?::|\n|$)", trace):
        return invalid
    # CLI assertions may quote an import failure from the child. Only the
    # exact selected assertion can support a separately reviewed startup kill.
    assertion: Failure | None = failure if assertions and test == actual[-1] else None
    if "ModuleNotFoundError:" in trace or "ImportError:" in trace:
        return Observation(Outcome.STARTUP, assertion)
    if assertions and _anchor(failure):
        return Observation(Outcome.FIXTURE, failure, run)
    return Observation(Outcome.ASSERTION if assertions else Outcome.ERROR, assertion)


class PassingBaseline(NamedTuple):
    """Complete runner order with one measured duration per executed test."""

    tests: list[str]
    durations: dict[str, float]
    elapsed: float


def passing_baseline(execution: Mapping[str, object]) -> PassingBaseline:
    """Require an actual unmodified pass and the runner's timing fields before reuse."""
    report: object = execution.get("report")
    if type(report) is not dict or inspect_execution(execution).outcome is not Outcome.SURVIVED:
        raise ValueError("Unmodified complete suite did not pass; no mutants executed")
    tests: list[str] = report["discovered_ids"]
    durations: object = report.get("test_durations")
    elapsed: object = report.get("elapsed")
    if (type(elapsed) is not float or not math.isfinite(elapsed) or elapsed < 0
            or type(durations) is not dict or len(durations) != len(tests)):
        raise ValueError("Invalid complete suite timings")
    measured: dict[str, float] = {}
    for name in tests:
        value: object = durations.get(name)
        if type(value) is not float or not math.isfinite(value) or value < 0:
            raise ValueError("Invalid complete suite timings")
        measured[name] = value
    return PassingBaseline(tests, measured, elapsed)


def fixture_outcome_unresolved(record: Mapping[str, object]) -> bool:
    """Veto current, carried and malformed fixture evidence before review or scoring."""
    if record.get("fixture_only_unresolved", False) is not False:
        return True
    anchors: object = record.get("fixture_anchor_failures", [])
    if type(anchors) is not list:
        return True
    retained: list[object] = anchors
    raw: Outcome = _outcome(record.get("outcome"))
    # A real detection can follow a refused fixture. Syntax and no-change
    # both terminate before test execution and cannot have a fixture trace.
    return (raw is Outcome.FIXTURE or any(_failure(item) is None for item in retained)
            or (bool(retained) and raw in (Outcome.SURVIVED, Outcome.SYNTAX, Outcome.UNCHANGED)))


def _outcome(value: object) -> Outcome:
    """Reject missing, malformed and future labels without interpreting a prefix."""
    if type(value) is Outcome:
        return value
    if type(value) is str:
        try:
            return Outcome(value)
        except ValueError:
            pass
    return Outcome.INVALID


def _disposition(record: Mapping[str, object], raw: Outcome) -> Outcome:
    """Accept only the two source-bound transitions produced by apply_reviews."""
    if fixture_outcome_unresolved(record):
        return Outcome.FIXTURE
    if "reviewed_outcome" in record:
        reviewed: Outcome = _outcome(record["reviewed_outcome"])
        if ((raw is Outcome.STARTUP and reviewed is Outcome.STARTUP_KILL)
                or (raw is Outcome.SURVIVED and reviewed is Outcome.EQUIVALENT)):
            return reviewed
        return Outcome.INVALID_REVIEW
    if raw in (Outcome.STARTUP_KILL, Outcome.EQUIVALENT):
        return Outcome.MISSING_REVIEW
    return raw


def _credit(outcome: Outcome) -> Literal["kill", "survivor", "equivalent", "nonviable", "unresolved"]:
    """Decide every status explicitly. New variants require a scoring decision."""
    match outcome:
        case Outcome.ASSERTION | Outcome.ERROR | Outcome.STARTUP_KILL:
            return "kill"
        case Outcome.SURVIVED:
            return "survivor"
        case Outcome.EQUIVALENT:
            return "equivalent"
        case Outcome.SYNTAX | Outcome.UNCHANGED:
            return "nonviable"
        case (Outcome.FIXTURE | Outcome.TIMEOUT | Outcome.CHILD_TIMEOUT | Outcome.EXIT | Outcome.REPORT
              | Outcome.SKIPPED | Outcome.EXPECTATION | Outcome.TEST_SETUP | Outcome.TEST_IMPORT
              | Outcome.STARTUP | Outcome.SETUP | Outcome.IMPORT_TIMEOUT | Outcome.DRIVER | Outcome.CACHE
              | Outcome.MISSING_REVIEW | Outcome.INVALID_REVIEW | Outcome.INVALID):
            return "unresolved"
    assert_never(outcome)


class FileScore(TypedDict):
    generated: int
    outcomes: dict[str, int]
    reviewed_outcomes: dict[str, int]
    viable: int
    killed: int
    unresolved: int
    raw_percent: float | None
    adjusted_percent: float | None
    excluded_equivalent: int


class CampaignScore(TypedDict):
    complete_inventory_executed: bool
    per_file: dict[str, FileScore]
    minimum_per_file_percent: int
    gate_satisfied: bool


def _identity(row: Mapping[str, object]) -> tuple[str, str]:
    """An unattributable record cannot be assigned to any file denominator."""
    identity: object = row.get("id")
    name: object = row.get("file")
    if type(identity) is not str or not identity or type(name) is not str or not name:
        raise ValueError("Invalid mutation inventory identity")
    return identity, name


def campaign_scores(rows: Sequence[Mapping[str, object]], results: Sequence[Mapping[str, object]],
                    critical_files: list[str], minimum: int) -> CampaignScore:
    """Require a complete unique inventory and an exact integer threshold per file."""
    if type(minimum) is not int or minimum > 100:
        raise ValueError("Invalid mutation minimum")
    minimum = max(95, minimum)
    planned: dict[str, str] = dict(_identity(row) for row in rows)
    completed: dict[str, str] = dict(_identity(item) for item in results)
    complete: bool = (bool(rows) and len(planned) == len(rows) == len(results) == len(completed)
                      and planned == completed and set(planned.values()) <= set(critical_files)
                      and len(set(critical_files)) == len(critical_files))
    passed: bool = complete
    per_file: dict[str, FileScore] = {}
    for name in critical_files:
        counts: Counter[str] = Counter()
        reviewed: Counter[str] = Counter()
        credits: Counter[str] = Counter()
        for item in results:
            if item["file"] != name:
                continue
            raw: Outcome = _outcome(item.get("outcome"))
            outcome: Outcome = _disposition(item, raw)
            counts[raw.value] += 1
            reviewed[outcome.value] += 1
            credits[_credit(outcome)] += 1
        killed: int = credits["kill"]
        unresolved: int = credits["unresolved"]
        excluded: int = credits["equivalent"]
        adjusted: int = killed + credits["survivor"] + unresolved
        viable: int = adjusted + excluded
        per_file[name] = {"generated": sum(row["file"] == name for row in rows),
                          "outcomes": dict(counts), "reviewed_outcomes": dict(reviewed),
                          "viable": viable, "killed": killed, "unresolved": unresolved,
                          "raw_percent": 100 * killed / viable if viable else None,
                          "adjusted_percent": 100 * killed / adjusted if adjusted else None,
                          "excluded_equivalent": excluded}
        if unresolved or not adjusted or 100 * killed < minimum * adjusted:
            passed = False
    return {"complete_inventory_executed": complete, "per_file": per_file,
            "minimum_per_file_percent": minimum, "gate_satisfied": passed}
