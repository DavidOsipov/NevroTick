"""Classify raw fail-fast observations and score the reviewed metadata inventory.

The runner and historical review reader retain the original records. Only
validated observations and explicit review transitions can earn score credit.
"""

from __future__ import annotations

from collections import Counter
from collections.abc import Mapping, Sequence
from enum import StrEnum
import hashlib
import json
import math
import re
from typing import Literal, NamedTuple, TypedDict, assert_never


CRITICAL_FILES: frozenset[str] = frozenset(
    "metadata/pipeline/" + name for name in
    ("__main__.py", "contract.py", "delivery.py", "fields.py", "generate.py", "text_policy.py")
)


class Outcome(StrEnum):
    """Closed labels with the existing JSON spelling, including non-scoring failures."""

    ASSERTION = "killed-assertion"
    ERROR = "killed-behavior-error"
    UNATTRIBUTED = "incomplete-unattributed-error"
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


def _worker_root(command: object) -> str | None:
    """Read the single original worker path without resolving a retained path on this host."""
    if type(command) is not list:
        return None
    arguments: list[object] = command
    if len(arguments) < 6 or arguments[4] != "--root" or arguments.count("--root") != 1:
        return None
    root: object = arguments[5]
    if (type(root) is not str or not root.startswith("/")
            or any(part in ("", ".", "..") for part in root.split("/")[1:])):
        return None
    return root


def _matches_origin(origin: object, command: object, failure: Failure, *, fixture: bool) -> bool:
    """Bind a live exception to its selected test, role and terminal frame in this worker."""
    root: str | None = _worker_root(command)
    if type(origin) is not dict or root is None:
        return False
    fields: dict[str, object] = origin
    source: object = fields.get("source")
    line: object = fields.get("line")
    function: object = fields.get("function")
    if (len(fields) != 4 or fields.get("test") != failure["test"]
            or type(source) is not str
            or type(line) is not int or line < 1 or type(function) is not str or not function.isidentifier()):
        return False
    if fixture:
        if source != "metadata/tests/fixture_edits.py" or function not in ("require_selector", "inject_source"):
            return False
    elif source not in CRITICAL_FILES:
        return False
    terminal: str = failure["traceback"].rpartition('\n  File "')[2]
    if not terminal.startswith(f'{root}/{source}", line {line}, in {function}\n'):
        return False
    if fixture:
        # An earlier cause may include another exception. The final frame
        # must end with the same exception the runner actually observed.
        lines: list[str] = terminal.splitlines()[1:]
        return (bool(lines) and lines[-1].startswith("fixture_edits.FixtureUnavailable: ")
                and all(part.startswith(" ") for part in lines[:-1]))
    return True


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
    if ("error_origin" in report and not exceptions) or ("failure_phase" in report and not (assertions or exceptions)):
        return invalid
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
    if exceptions and test == actual[-1] and test.startswith("unittest.loader._FailedTest."):
        return Observation(Outcome.TEST_IMPORT)
    # unittest reports subtests with a bracketed message or parenthesized parameters.
    if ((expected is not None and roster != expected)
            or (test != actual[-1] and not test.startswith((actual[-1] + " (", actual[-1] + " [")))):
        return invalid
    trace: str = failure["traceback"]
    if "subprocess.TimeoutExpired:" in trace or "TimeoutError:" in trace:
        return Observation(Outcome.CHILD_TIMEOUT)
    # A chained cause may print first. Only the runner observes which unittest
    # phase was executing when the actual exception escaped.
    phase: object = report.get("failure_phase")
    if phase == "fixture":
        return invalid if "error_origin" in report else Observation(Outcome.TEST_SETUP)
    if phase == "fixture-selection":
        if not exceptions or not _matches_origin(
                report.get("error_origin"), execution.get("command"), failure, fixture=True):
            return invalid
        return Observation(Outcome.FIXTURE, failure, run)
    if exceptions and phase is None:
        return Observation(Outcome.UNATTRIBUTED)
    if phase != ("assertion" if assertions else "body"):
        # A historical body assertion could be a failure to set up a challenge.
        return invalid
    if assertions:
        root: str | None = _worker_root(execution.get("command"))
        test_id: list[str] = actual[-1].rsplit(".", 2)
        if root is None or len(test_id) != 3 or not all(part.isidentifier() for part in actual[-1].split(".")):
            return invalid
        # The first user frame must be the selected test in this worker.
        source: str = root + "/metadata/tests/" + test_id[0].replace(".", "/") + ".py"
        prefix: str = f'Traceback (most recent call last):\n  File "{source}", line '
        if (not trace.startswith(prefix)
                or not re.match(r"[1-9][0-9]*, in " + re.escape(test_id[-1]) + "\n", trace[len(prefix):])):
            return invalid
    if assertions and not re.search(r"\nAssertionError(?::|\n|$)", trace):
        return invalid
    # A fixture path or subtest label may itself quote import diagnostics.
    if exceptions and not _matches_origin(report.get("error_origin"), execution.get("command"), failure, fixture=False):
        return Observation(Outcome.UNATTRIBUTED)
    # CLI assertions may quote an import failure from the child. Only the
    # exact selected assertion can support a separately reviewed startup kill.
    assertion: Failure | None = failure if assertions and test == actual[-1] else None
    if "ModuleNotFoundError:" in trace or "ImportError:" in trace:
        return Observation(Outcome.STARTUP, assertion)
    if assertions:
        return Observation(Outcome.ASSERTION, assertion)
    return Observation(Outcome.ERROR)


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


def _admitted_tests(baseline: list[str] | None) -> set[str]:
    """An absent, malformed or duplicate measured roster admits no test selection."""
    if type(baseline) is not list or not baseline or any(type(name) is not str or not name for name in baseline):
        return set()
    names: set[str] = set(baseline)
    return names if len(names) == len(baseline) else set()


def _valid_selection(record: Mapping[str, object], admitted: set[str]) -> bool:
    """Require an unambiguous subset of the measured roster, or an explicit full-suite fallback."""
    if not admitted or "tests" not in record:
        return False
    selected: object = record["tests"]
    if selected is None:
        return True
    if type(selected) is not list or not selected:
        return False
    names: list[object] = selected
    return all(type(name) is str and name in admitted for name in names) and len(set(names)) == len(names)


def _import_exit(record: Mapping[str, object]) -> int | None:
    """Only a completed import permits a decision about later work."""
    imported: object = record.get("import")
    if type(imported) is not dict:
        return None
    observation: dict[str, object] = imported
    code: object = observation.get("exit")
    return code if type(code) is int and observation.get("timeout") is False else None


def matches_runs(record: Mapping[str, object], raw: Outcome, baseline: list[str] | None) -> bool:
    """Recheck retained errors and any supplied execution chain, including anchor retries."""
    if (_import_exit(record) != 0 or "setup_cli_positive" in record
            or (raw is not Outcome.STARTUP and any(
                key in record for key in ("startup_cli_positive", "startup_probe_classification", "startup_probe_failure")))
            or not _valid_selection(record, _admitted_tests(baseline))):
        return False
    runs: object = record.get("executions")
    anchors: object = record.get("fixture_anchor_failures", [])
    selection: object = record.get("tests")
    if (type(runs) is not list or type(anchors) is not list or len(runs) != len(anchors) + 1
            or "tests" not in record or (selection is not None and type(selection) is not list)):
        return False
    executions: list[object] = runs
    refusals: list[object] = anchors
    remaining: list[str] | None = baseline if selection is None else selection
    if not remaining:
        return False
    for index, refusal in enumerate(refusals):
        observed: Observation = inspect_execution(executions[index], remaining)
        if observed.outcome is not Outcome.FIXTURE or observed.failure != refusal:
            return False
        remaining = remaining[observed.consumed:]
    return inspect_execution(executions[-1], remaining).outcome is raw


def startup_observed(record: Mapping[str, object], baseline: list[str] | None) -> bool:
    """Require the original startup failure independently of any later positive probe."""
    if "executions" in record:
        return matches_runs(record, Outcome.STARTUP, baseline)
    # Only a normal Python import failure can be paired with a startup probe.
    return _import_exit(record) == 1 and not record.get("fixture_anchor_failures")


class ReviewDecision(NamedTuple):
    """An in-process disposition issued after both original and current evidence checks."""

    id: str
    decision: Outcome
    review: str
    review_sha256: str
    argument: str
    result_sha256: str


def result_digest(record: Mapping[str, object]) -> str:
    """Bind the entire reviewed row, including the current failure or startup probe."""
    encoded: str = json.dumps(record, sort_keys=True, allow_nan=False)
    return hashlib.sha256(encoded.encode("utf-8")).hexdigest()


def _disposition(record: Mapping[str, object], raw: Outcome, review: ReviewDecision | None,
                 baseline: list[str] | None) -> Outcome:
    """Accept only the two source-bound transitions issued by apply_reviews for this row."""
    if fixture_outcome_unresolved(record):
        return Outcome.FIXTURE
    if raw in (Outcome.SYNTAX, Outcome.UNCHANGED) and "executions" in record:
        return Outcome.REPORT
    if raw is Outcome.STARTUP:
        if not startup_observed(record, baseline):
            return Outcome.REPORT
    elif raw in (Outcome.ASSERTION, Outcome.ERROR, Outcome.SURVIVED):
        if not matches_runs(record, raw, baseline):
            return Outcome.REPORT
    if "reviewed_outcome" in record or review is not None:
        reviewed: Outcome = _outcome(record.get("reviewed_outcome"))
        if review is None or review.decision is not reviewed or review.result_sha256 != result_digest(record):
            return Outcome.INVALID_REVIEW
        if raw is Outcome.STARTUP and reviewed is Outcome.STARTUP_KILL:
            probe: Failure | None = inspect_execution(record.get("startup_cli_positive")).failure
            if probe is not None and baseline is not None and probe["test"] in baseline:
                return reviewed
        if raw is Outcome.SURVIVED and reviewed is Outcome.EQUIVALENT:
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
        case (Outcome.UNATTRIBUTED | Outcome.FIXTURE | Outcome.TIMEOUT | Outcome.CHILD_TIMEOUT
              | Outcome.EXIT | Outcome.REPORT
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
    unreviewed_survivors: int
    score_threshold_met: bool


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
                    critical_files: list[str], minimum: int, reviews: Sequence[ReviewDecision] = (),
                    *, baseline: list[str] | None = None) -> CampaignScore:
    """Require the per-file integer threshold and independent closure of every survivor."""
    if type(minimum) is not int or minimum > 100:
        raise ValueError("Invalid mutation minimum")
    minimum = max(95, minimum)
    planned: dict[str, Mapping[str, object]] = {_identity(row)[0]: row for row in rows}
    completed: dict[str, str] = dict(_identity(item) for item in results)
    complete: bool = (bool(rows) and len(planned) == len(rows) == len(results) == len(completed)
                      and all(completed.get(key) == row["file"] for key, row in planned.items())
                      and set(completed.values()) <= set(critical_files)
                      and len(set(critical_files)) == len(critical_files))
    admitted: set[str] = _admitted_tests(baseline)
    decisions: dict[str, ReviewDecision] = {review.id: review for review in reviews
                                           if type(review) is ReviewDecision}
    passed: bool = (complete and (baseline is None or bool(admitted))
                    and len(decisions) == len(reviews) and decisions.keys() <= completed.keys())
    per_file: dict[str, FileScore] = {}
    for name in critical_files:
        counts: Counter[str] = Counter()
        reviewed: Counter[str] = Counter()
        credits: Counter[str] = Counter()
        for item in results:
            if item["file"] != name:
                continue
            raw: Outcome = _outcome(item.get("outcome"))
            identity: str = _identity(item)[0]
            plan: Mapping[str, object] | None = planned.get(identity)
            outcome: Outcome = (_disposition(item, raw, decisions.get(identity), baseline)
                                if plan is not None and plan["file"] == name and _valid_selection(plan, admitted)
                                and "tests" in item and item["tests"] == plan["tests"] else Outcome.REPORT)
            counts[raw.value] += 1
            reviewed[outcome.value] += 1
            credits[_credit(outcome)] += 1
        killed: int = credits["kill"]
        unresolved: int = credits["unresolved"]
        excluded: int = credits["equivalent"]
        survivors: int = credits["survivor"]
        adjusted: int = killed + survivors + unresolved
        viable: int = adjusted + excluded
        threshold_met: bool = adjusted > 0 and 100 * killed >= minimum * adjusted
        per_file[name] = {"generated": sum(row["file"] == name for row in rows),
                          "outcomes": dict(counts), "reviewed_outcomes": dict(reviewed),
                          "viable": viable, "killed": killed, "unresolved": unresolved,
                          "raw_percent": 100 * killed / viable if viable else None,
                          "adjusted_percent": 100 * killed / adjusted if adjusted else None,
                          "excluded_equivalent": excluded, "unreviewed_survivors": survivors,
                          "score_threshold_met": threshold_met}
        if unresolved or survivors or not threshold_met:
            passed = False
    return {"complete_inventory_executed": complete, "per_file": per_file,
            "minimum_per_file_percent": minimum, "gate_satisfied": passed}
