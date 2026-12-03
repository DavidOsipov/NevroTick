"""Pure accounting for a source-bound, serial journal fixture library block.

Callers must admit successful/failed command custody, exact source/graph/tools,
library launch/profile and serial environment independently. The parser receives
the post-launch block, including its running marker and own final summary.
Interrupted worker output is not independent evidence of termination or cause.
GPL-2.0-only.
"""
from dataclasses import dataclass
from enum import Enum
import re
from typing import NoReturn, TypeAlias


MAX_TEXT_BYTES: int = 64 * 1024 * 1024
MAX_LINES: int = 262_144
MAX_NAMES: int = 65_536
MAX_NAME_LENGTH: int = 4096
MAX_COUNT: int = MAX_NAMES
MAX_SOURCE_LINE: int = 9_999_999
_PREFIX: str = "clock_journal_fixture::tests::process::"
WORKER: str = _PREFIX + "journal_child_worker"
HEALTHY_PARENT: str = _PREFIX + "healthy_process_reply_and_concurrent_writer_refusal"
FAILURE_PARENT: str = _PREFIX + "ordinary_child_error_after_durable_marker_is_not_forced_termination"
CUT_PARENT: str = _PREFIX + "process_termination_at_reservation_effect_outcome_and_reply"
IGNORED_REASON: str = "internal child worker; parent supplies exact case and owned directory"
_PARENTS: tuple[str, ...] = (HEALTHY_PARENT, FAILURE_PARENT, CUT_PARENT)
_COUNT: str = r"([0-9]{1,7})"
_SUMMARY: re.Pattern[str] = re.compile(
    r"test result: (ok|FAILED)\. " + _COUNT + r" passed; " + _COUNT
    + r" failed; " + _COUNT + r" ignored; " + _COUNT + r" measured; "
    + _COUNT + r" filtered out; finished in [0-9]{1,7}(?:\.[0-9]{1,9})?s"
)
_RUNNING: re.Pattern[str] = re.compile(r"running " + _COUNT + r" tests?")
_PARENT_ASSERTION: re.Pattern[str] = re.compile(
    r"assertion(?: `(?:left == right|left != right)`)? failed(?::[^\r\n]*)?"
)
_BACKTRACE_HINT: str = "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace"


class ReceiptCode(Enum):
    """Finite errors never interpolate received text."""

    REPRESENTATION = "invalid-representation"
    RESOURCE = "resource-bound"
    GRAMMAR = "unexpected-transcript"
    INCOMPLETE = "incomplete-transcript"
    COUNT = "inconsistent-count"
    IDENTITY = "unexpected-identity"
    DUPLICATE = "duplicate-observation"
    CONSTRUCTION = "invalid-observation-construction"


class ReceiptError(ValueError):
    """Bounded refusal and one-based source line, or zero before parsing."""

    def __init__(self, code: ReceiptCode, line_number: int = 0) -> None:
        if (type(code) is not ReceiptCode or type(line_number) is not int
                or not 0 <= line_number <= MAX_LINES):
            raise ValueError("Invalid receipt error construction.")
        self.code: ReceiptCode = code
        self.line_number: int = line_number
        super().__init__(f"{code.value} at line {line_number}")


def _refuse(code: ReceiptCode, line_number: int = 0) -> NoReturn:
    raise ReceiptError(code, line_number)


def _name(value: object) -> str:
    """Validate an exact bounded name without normalization or role inference."""
    if type(value) is not str or not 0 < len(value) <= MAX_NAME_LENGTH:
        _refuse(ReceiptCode.CONSTRUCTION)
    for character in value:
        point: int = ord(character)
        if (point < 32 or point == 127 or point in (0x85, 0x2028, 0x2029)
                or 0xD800 <= point <= 0xDFFF):
            _refuse(ReceiptCode.REPRESENTATION)
    return value


def _integer(value: object, minimum: int, maximum: int) -> int:
    if type(value) is not int or not minimum <= value <= maximum:
        _refuse(ReceiptCode.CONSTRUCTION)
    return value


class ChildKind(Enum):
    """Nested observations, never ordinary test or mutation credit."""

    SUCCESSFUL = "successful"
    INTENTIONAL_FAILURE = "intentional_failure"
    INTERRUPTED_OUTPUT = "interrupted_output"


@dataclass(frozen=True, slots=True)
class ChildObservation:
    """Checked child identity and inclusive one-based source-line region.

    A region runs from the child's running marker through its summary or pending
    line. The last cut's trailing ok belongs to the outer parent, not the child.
    """

    kind: ChildKind
    parent_name: str
    ordinal: int
    start_line: int
    end_line: int

    def __post_init__(self) -> None:
        _name(self.parent_name)
        ordinal: int = _integer(self.ordinal, 1, 4)
        start: int = _integer(self.start_line, 1, MAX_LINES)
        end: int = _integer(self.end_line, start, MAX_LINES)
        if type(self.kind) is not ChildKind or end <= start:
            _refuse(ReceiptCode.CONSTRUCTION)
        if self.parent_name == HEALTHY_PARENT:
            valid: bool = self.kind is ChildKind.SUCCESSFUL and ordinal <= 2
        elif self.parent_name == FAILURE_PARENT:
            valid = self.kind is ChildKind.INTENTIONAL_FAILURE and ordinal == 1
        elif self.parent_name == CUT_PARENT:
            valid = self.kind is ChildKind.INTERRUPTED_OUTPUT
        else:
            valid = False
        if not valid:
            _refuse(ReceiptCode.CONSTRUCTION)


def _roster(names: tuple[str, ...]) -> tuple[str, ...]:
    if type(names) is not tuple or len(names) > MAX_NAMES:
        _refuse(ReceiptCode.CONSTRUCTION)
    for name in names:
        _name(name)
    if tuple(sorted(names)) != names or len(set(names)) != len(names) or WORKER in names:
        _refuse(ReceiptCode.CONSTRUCTION)
    return names


def _observations(ignored: tuple[str, ...], children: tuple[ChildObservation, ...]) -> None:
    if type(ignored) is not tuple or len(ignored) != 1 or type(children) is not tuple or len(children) != 7:
        _refuse(ReceiptCode.CONSTRUCTION)
    if _name(ignored[0]) != WORKER:
        _refuse(ReceiptCode.CONSTRUCTION)
    expected: tuple[tuple[str, int], ...] = (
        (HEALTHY_PARENT, 1), (HEALTHY_PARENT, 2), (FAILURE_PARENT, 1),
        (CUT_PARENT, 1), (CUT_PARENT, 2), (CUT_PARENT, 3), (CUT_PARENT, 4),
    )
    previous_end: int = 0
    for child, identity in zip(children, expected, strict=True):
        if (type(child) is not ChildObservation or (child.parent_name, child.ordinal) != identity
                or child.start_line <= previous_end):
            _refuse(ReceiptCode.CONSTRUCTION)
        previous_end = child.end_line


@dataclass(frozen=True, slots=True)
class CompleteJournalRun:
    """Checked complete observations. outer_summary_count is the passed count.

    Discovered total additionally includes the one ignored worker. Construction
    checks stable invariants; the parser binds them to text under caller-owned
    context. Frozen dataclasses do not establish a Python privacy boundary.
    """

    ordinary_names: tuple[str, ...]
    ignored_workers: tuple[str, ...]
    children: tuple[ChildObservation, ...]
    outer_summary_count: int

    def __post_init__(self) -> None:
        names: tuple[str, ...] = _roster(self.ordinary_names)
        count: int = _integer(self.outer_summary_count, len(_PARENTS), MAX_COUNT - 1)
        if len(names) != count or not all(parent in names for parent in _PARENTS):
            _refuse(ReceiptCode.CONSTRUCTION)
        _observations(self.ignored_workers, self.children)


def _parent_children(parent_name: str, children: tuple[ChildObservation, ...],
                     start_line: int, end_line: int, *, failed: bool) -> None:
    """Check a closed source-reachable child prefix within its parent region.

    Regions describe captured text only. Neither a pending child nor a failed
    parent's assertion establishes a native exit or successful cleanup.
    """
    _name(parent_name)
    start: int = _integer(start_line, 1, MAX_LINES)
    end: int = _integer(end_line, start, MAX_LINES)
    if type(children) is not tuple or type(failed) is not bool or end <= start:
        _refuse(ReceiptCode.CONSTRUCTION)
    expected_kind: ChildKind
    minimum: int
    maximum: int
    if parent_name == HEALTHY_PARENT:
        expected_kind = ChildKind.SUCCESSFUL
        minimum = maximum = 2
    elif parent_name == FAILURE_PARENT:
        expected_kind = ChildKind.INTENTIONAL_FAILURE
        minimum = maximum = 1
    elif parent_name == CUT_PARENT:
        expected_kind = ChildKind.INTERRUPTED_OUTPUT
        minimum = 1 if failed else 4
        maximum = 4
    else:
        _refuse(ReceiptCode.CONSTRUCTION)
    if not minimum <= len(children) <= maximum:
        _refuse(ReceiptCode.CONSTRUCTION)
    previous_end: int = start
    ordinal: int
    child: ChildObservation
    for ordinal, child in enumerate(children, 1):
        if (type(child) is not ChildObservation or child.parent_name != parent_name
                or child.ordinal != ordinal or child.kind is not expected_kind
                or child.start_line <= previous_end or child.end_line > end):
            _refuse(ReceiptCode.CONSTRUCTION)
        previous_end = child.end_line


@dataclass(frozen=True, slots=True)
class PassedJournalParent:
    """One complete parent success and its exact source-owned child history."""

    parent_name: str
    children: tuple[ChildObservation, ...]
    start_line: int
    end_line: int

    def __post_init__(self) -> None:
        _parent_children(self.parent_name, self.children, self.start_line, self.end_line, failed=False)
        if ((self.parent_name == CUT_PARENT and self.children[-1].end_line != self.end_line)
                or (self.parent_name != CUT_PARENT and self.children[-1].end_line >= self.end_line)):
            _refuse(ReceiptCode.CONSTRUCTION)


@dataclass(frozen=True, slots=True)
class FailedJournalParent:
    """Completed nocapture own-assertion failure after a reachable child prefix.

    The inclusive assertion region begins with the parent's named panic and
    ends before its actual FAILED suffix. The source spelling is unnormalized;
    its selected-owner allowlist and evidence custody remain caller obligations.
    No field represents an OS termination or a successful native teardown.
    """

    parent_name: str
    children: tuple[ChildObservation, ...]
    start_line: int
    end_line: int
    assertion_start_line: int
    assertion_end_line: int
    assertion_source: str
    assertion_line: int

    def __post_init__(self) -> None:
        _parent_children(self.parent_name, self.children, self.start_line, self.end_line, failed=True)
        start: int = _integer(self.assertion_start_line, self.start_line + 1, self.end_line - 1)
        end: int = _integer(self.assertion_end_line, start + 1, self.end_line - 1)
        _name(self.assertion_source)
        _integer(self.assertion_line, 1, MAX_SOURCE_LINE)
        if self.children[-1].end_line >= start or end >= self.end_line:
            _refuse(ReceiptCode.CONSTRUCTION)


JournalParent: TypeAlias = PassedJournalParent | FailedJournalParent


@dataclass(frozen=True, slots=True)
class FailedJournalRun:
    """Complete outer failure with three checked, uniquely ordered parent outcomes.

    ordinary_names contains only successful ordinary tests. failed_names must be
    reconciled by the caller against its already admitted complete source roster.
    Child regions permit attribution without turning their intentional failure
    into a kill. Failed parents require their own nocapture assertion; buffered
    unrelated failures remain distinct. No method grants mutation credit.
    """

    ordinary_names: tuple[str, ...]
    failed_names: tuple[str, ...]
    ignored_workers: tuple[str, ...]
    children: tuple[ChildObservation, ...]
    outer_summary_count: int
    parent_outcomes: tuple[JournalParent, ...]

    def __post_init__(self) -> None:
        names: tuple[str, ...] = _roster(self.ordinary_names)
        failed: tuple[str, ...] = _roster(self.failed_names)
        count: int = _integer(self.outer_summary_count, 0, MAX_COUNT - 2)
        if (count != len(names) or not failed or len(names) + len(failed) >= MAX_COUNT
                or set(names).intersection(failed)
                or type(self.ignored_workers) is not tuple or self.ignored_workers != (WORKER,)
                or type(self.children) is not tuple or not 4 <= len(self.children) <= 7
                or type(self.parent_outcomes) is not tuple or len(self.parent_outcomes) != len(_PARENTS)):
            _refuse(ReceiptCode.CONSTRUCTION)
        _name(self.ignored_workers[0])
        flattened: list[ChildObservation] = []
        previous_end: int = 0
        parent_name: str
        outcome: JournalParent
        for parent_name, outcome in zip(_PARENTS, self.parent_outcomes, strict=True):
            if type(outcome) is PassedJournalParent:
                if parent_name not in names:
                    _refuse(ReceiptCode.CONSTRUCTION)
            elif type(outcome) is FailedJournalParent:
                if parent_name not in failed:
                    _refuse(ReceiptCode.CONSTRUCTION)
            else:
                _refuse(ReceiptCode.CONSTRUCTION)
            if outcome.parent_name != parent_name or outcome.start_line <= previous_end:
                _refuse(ReceiptCode.CONSTRUCTION)
            previous_end = outcome.end_line
            flattened.extend(outcome.children)
        if tuple(flattened) != self.children:
            _refuse(ReceiptCode.CONSTRUCTION)


@dataclass(frozen=True, slots=True)
class _Summary:
    status: str
    passed: int
    failed: int
    ignored: int
    measured: int
    filtered: int

    def __post_init__(self) -> None:
        if type(self.status) is not str or self.status not in ("ok", "FAILED"):
            _refuse(ReceiptCode.CONSTRUCTION)
        for count in (self.passed, self.failed, self.ignored, self.measured, self.filtered):
            _integer(count, 0, MAX_COUNT)


def _summary(line: str, position: int) -> _Summary:
    match: re.Match[str] | None = _SUMMARY.fullmatch(line)
    if match is None:
        _refuse(ReceiptCode.GRAMMAR, position)
    counts: tuple[int, ...] = tuple(int(token) for token in match.groups()[1:])
    if any(count > MAX_COUNT for count in counts):
        _refuse(ReceiptCode.RESOURCE, position)
    return _Summary(match[1], counts[0], counts[1], counts[2], counts[3], counts[4])


def _lines(raw: object) -> list[str]:
    """Bound text work/allocation before splitting; preserve exact line meaning."""
    if type(raw) is not str:
        _refuse(ReceiptCode.REPRESENTATION)
    if len(raw) > MAX_TEXT_BYTES or raw.count("\n") + 1 > MAX_LINES:
        _refuse(ReceiptCode.RESOURCE)
    byte_count: int = 0
    for character in raw:
        point: int = ord(character)
        if ((point < 32 and character not in "\n\r\t") or point == 127
                or point in (0x85, 0x2028, 0x2029) or 0xD800 <= point <= 0xDFFF):
            _refuse(ReceiptCode.REPRESENTATION)
        byte_count += 1 if point < 0x80 else 2 if point < 0x800 else 3 if point < 0x10000 else 4
        if byte_count > MAX_TEXT_BYTES:
            _refuse(ReceiptCode.RESOURCE)
    normalized: str = raw.replace("\r\n", "\n")
    if "\r" in normalized:
        _refuse(ReceiptCode.REPRESENTATION)
    return normalized.split("\n")


class _Reader:
    """Forward cursor; nested states accept only exact expected nonblank lines."""

    def __init__(self, lines: list[str], total: int) -> None:
        self.lines: list[str] = lines
        self.index: int = 0
        self.total: int = _integer(total, len(_PARENTS) + 1, MAX_COUNT)

    def next_nonblank(self) -> tuple[str, int]:
        while self.index < len(self.lines):
            line: str = self.lines[self.index]
            self.index += 1
            if line != "":
                return line, self.index
        _refuse(ReceiptCode.INCOMPLETE, min(self.index, MAX_LINES))

    def exact(self, expected: str) -> int:
        line: str
        position: int
        line, position = self.next_nonblank()
        if line != expected:
            _refuse(ReceiptCode.GRAMMAR, position)
        return position

    def peek_nonblank(self) -> tuple[str, int]:
        """Inspect bounded lookahead without consuming a subsequent parent token."""
        position: int = self.index
        while position < len(self.lines):
            line: str = self.lines[position]
            position += 1
            if line != "":
                return line, position
        _refuse(ReceiptCode.INCOMPLETE, min(position, MAX_LINES))

    def child_summary(self, *, failed: bool) -> int:
        line: str
        position: int
        line, position = self.next_nonblank()
        summary: _Summary = _summary(line, position)
        expected: _Summary = _Summary("FAILED" if failed else "ok", 0 if failed else 1,
                                     1 if failed else 0, 0, 0, self.total - 1)
        if summary != expected:
            _refuse(ReceiptCode.COUNT, position)
        return position

    def parent_assertion(self, name: str, children: tuple[ChildObservation, ...],
                         start_line: int, first_line: str, position: int) -> FailedJournalParent:
        """Consume one own-thread assertion, bounded payload and actual FAILED.

        This source-derived nocapture subset admits boolean/equality assertions,
        their optional value pair and the standard backtrace hint. Buffered
        output, actual backtraces, generic panics and cleanup warnings refuse.
        The caller still owns source allowlisting and complete outer admission.
        """
        grammar: str = (r"thread '" + re.escape(name) + r"'(?: \([0-9]{1,10}\))? panicked at "
                        r"([^\r\n]+):([0-9]{1,7}):([0-9]{1,7}):")
        panic: re.Match[str] | None = re.fullmatch(grammar, first_line)
        if panic is None:
            _refuse(ReceiptCode.GRAMMAR, position)
        source: str = _name(panic[1])
        source_line: int = _integer(int(panic[2]), 1, MAX_SOURCE_LINE)
        _integer(int(panic[3]), 1, MAX_SOURCE_LINE)
        # The assertion must be the immediately following physical line; blank
        # skipping here would accept a different diagnostic relationship.
        if self.index >= len(self.lines):
            _refuse(ReceiptCode.INCOMPLETE, min(self.index, MAX_LINES))
        message: str = self.lines[self.index]
        self.index += 1
        if _PARENT_ASSERTION.fullmatch(message) is None:
            _refuse(ReceiptCode.GRAMMAR, self.index)
        assertion_end: int = self.index
        line: str
        line_position: int
        line, line_position = self.next_nonblank()
        if line.startswith("  left: ") and len(line) > len("  left: "):
            right: str
            right_position: int
            right, right_position = self.next_nonblank()
            if not right.startswith(" right: ") or len(right) <= len(" right: "):
                _refuse(ReceiptCode.GRAMMAR, right_position)
            assertion_end = right_position
            line, line_position = self.next_nonblank()
        if line == _BACKTRACE_HINT:
            assertion_end = line_position
            line, line_position = self.next_nonblank()
        if line != "FAILED":
            _refuse(ReceiptCode.GRAMMAR, line_position)
        return FailedJournalParent(name, children, start_line, line_position,
                                   position, assertion_end, source, source_line)

    def parent(self, name: str, start_line: int, *, allow_failed: bool) -> JournalParent:
        """Parse full success or a source-reachable own-assertion failure prefix."""
        children: list[ChildObservation] = []
        if name == HEALTHY_PARENT:
            for ordinal in (1, 2):
                start: int = self.exact("running 1 test")
                self.exact(f"test {WORKER} ... ok")
                end: int = self.child_summary(failed=False)
                children.append(ChildObservation(ChildKind.SUCCESSFUL, name, ordinal, start, end))
        elif name == FAILURE_PARENT:
            start = self.exact("running 1 test")
            self.exact(f"test {WORKER} ... Error: Deadline")
            self.exact("FAILED")
            self.exact("failures:")
            self.exact("failures:")
            self.exact("    " + WORKER)
            end = self.child_summary(failed=True)
            children.append(ChildObservation(ChildKind.INTENTIONAL_FAILURE, name, 1, start, end))
        elif name == CUT_PARENT:
            for ordinal in (1, 2, 3, 4):
                start = self.exact("running 1 test")
                line: str
                position: int
                line, position = self.next_nonblank()
                pending: str = f"test {WORKER} ... "
                if line != pending and not (ordinal == 4 and line == pending + "ok"):
                    _refuse(ReceiptCode.GRAMMAR, position)
                end = position
                children.append(ChildObservation(ChildKind.INTERRUPTED_OUTPUT, name, ordinal, start, end))
                # A joined final ok completes the parent, never its worker.
                if line == pending + "ok":
                    return PassedJournalParent(name, tuple(children), start_line, end)
                next_line: str
                next_position: int
                next_line, next_position = self.peek_nonblank()
                if next_line.startswith("thread '"):
                    if not allow_failed:
                        _refuse(ReceiptCode.GRAMMAR, next_position)
                    next_line, next_position = self.next_nonblank()
                    return self.parent_assertion(name, tuple(children), start_line, next_line, next_position)
                if ordinal == 4:
                    _refuse(ReceiptCode.GRAMMAR, next_position)
            _refuse(ReceiptCode.INCOMPLETE, self.index)
        else:
            _refuse(ReceiptCode.IDENTITY, self.index)
        completion: str
        completion_position: int
        completion, completion_position = self.next_nonblank()
        if completion == "ok":
            return PassedJournalParent(name, tuple(children), start_line, completion_position)
        if not allow_failed:
            _refuse(ReceiptCode.GRAMMAR, completion_position)
        return self.parent_assertion(name, tuple(children), start_line, completion, completion_position)

    def ordinary_failure(self, name: str, first_line: str) -> None:
        """Consume one named nocapture panic through its actual FAILED suffix.

        Attribution to an admitted semantic assertion belongs to the caller.
        A partial panic, foreign thread or structural child output is no complete
        ordinary failure and refuses here.
        """
        line: str = first_line
        if not line:
            line, _ = self.next_nonblank()
        grammar: str = (r"thread '" + re.escape(name) + r"'(?: \([0-9]{1,10}\))? panicked at "
                        r"[^\r\n]+:[0-9]{1,7}:[0-9]{1,7}:")
        if re.fullmatch(grammar, line) is None:
            _refuse(ReceiptCode.GRAMMAR, self.index)
        position: int
        while True:
            line, position = self.next_nonblank()
            if line == "FAILED":
                return
            if _structural(line) or line.startswith("thread '"):
                _refuse(ReceiptCode.GRAMMAR, position)


def _structural(line: str) -> bool:
    return (line.startswith(("test ", "test result", "running ", "     Running ", "   Doc-tests "))
            or line in ("ok", "FAILED"))


def _parse(text: object, *, failed_run: bool) -> CompleteJournalRun | FailedJournalRun:
    lines: list[str] = _lines(text)
    first: int = 0
    while first < len(lines) and lines[first] == "":
        first += 1
    if first == len(lines):
        _refuse(ReceiptCode.INCOMPLETE)
    running: re.Match[str] | None = _RUNNING.fullmatch(lines[first])
    if running is None:
        _refuse(ReceiptCode.GRAMMAR, first + 1)
    total: int = int(running[1])
    if total < len(_PARENTS) + 1 or total > MAX_COUNT:
        _refuse(ReceiptCode.COUNT, first + 1)
    if lines[first] != f"running {total} tests":
        _refuse(ReceiptCode.GRAMMAR, first + 1)
    reader: _Reader = _Reader(lines, total)
    reader.index = first + 1
    names: list[str] = []
    failed: list[str] = []
    observed: set[str] = set()
    ignored: list[str] = []
    children: list[ChildObservation] = []
    parent_outcomes: list[JournalParent] = []
    parent_index: int = 0
    failure_phase: int = 0
    failure_listing: set[str] = set()
    unbuffered_failure: bool | None = None
    while True:
        line: str
        position: int
        line, position = reader.next_nonblank()
        if line.startswith("test result:"):
            summary: _Summary = _summary(line, position)
            expected: _Summary = _Summary("FAILED" if failed_run else "ok", len(names), len(failed), 1, 0, 0)
            if summary != expected or len(names) + len(failed) + len(ignored) != total:
                _refuse(ReceiptCode.COUNT, position)
            if (parent_index != len(_PARENTS) or ignored != [WORKER]
                    or (failed_run and (not failed or failure_phase != 2 or failure_listing != set(failed)))):
                _refuse(ReceiptCode.INCOMPLETE, position)
            while reader.index < len(lines):
                if lines[reader.index] != "":
                    _refuse(ReceiptCode.GRAMMAR, reader.index + 1)
                reader.index += 1
            if failed_run:
                return FailedJournalRun(tuple(sorted(names)), tuple(sorted(failed)), tuple(ignored),
                                        tuple(children), summary.passed, tuple(parent_outcomes))
            return CompleteJournalRun(tuple(sorted(names)), tuple(ignored), tuple(children), summary.passed)
        if failed_run and line == "failures:":
            if not failed or failure_phase >= 2:
                _refuse(ReceiptCode.GRAMMAR, position)
            # Pinned pretty formatting emits both headings even when nocapture
            # leaves no captured stdout between them.
            failure_phase += 1
            continue
        if failure_phase:
            if _structural(line):
                _refuse(ReceiptCode.GRAMMAR, position)
            if failure_phase == 1 and unbuffered_failure is True:
                _refuse(ReceiptCode.GRAMMAR, position)
            if failure_phase == 2:
                if not line.startswith("    ") or line[4:] not in failed:
                    _refuse(ReceiptCode.IDENTITY, position)
                if line[4:] in failure_listing:
                    _refuse(ReceiptCode.DUPLICATE, position)
                failure_listing.add(line[4:])
            continue
        if line.startswith("test "):
            if len(line) > MAX_NAME_LENGTH + len(IGNORED_REASON) + 32:
                _refuse(ReceiptCode.RESOURCE, position)
            parent: str | None = next((name for name in _PARENTS if line == f"test {name} ... "), None)
            failed_case: bool = False
            if parent is not None:
                if parent_index >= len(_PARENTS) or parent != _PARENTS[parent_index]:
                    _refuse(ReceiptCode.IDENTITY, position)
                name: str = parent
                outcome: JournalParent = reader.parent(parent, position, allow_failed=failed_run)
                parent_outcomes.append(outcome)
                children.extend(outcome.children)
                if type(outcome) is FailedJournalParent:
                    if unbuffered_failure is False:
                        _refuse(ReceiptCode.GRAMMAR, position)
                    failed_case = True
                    unbuffered_failure = True
                elif type(outcome) is not PassedJournalParent:
                    _refuse(ReceiptCode.CONSTRUCTION, position)
                parent_index += 1
            elif line == f"test {WORKER} ... ignored, {IGNORED_REASON}":
                if ignored:
                    _refuse(ReceiptCode.DUPLICATE, position)
                ignored.append(WORKER)
                continue
            elif line.endswith(" ... ok"):
                name = _name(line[5:-7])
            elif failed_run and line.endswith(" ... FAILED"):
                name = _name(line[5:-11])
                failed_case = True
                if unbuffered_failure is True:
                    _refuse(ReceiptCode.GRAMMAR, position)
                unbuffered_failure = False
            elif failed_run and " ... " in line:
                pending_name: str
                first_line: str
                pending_name, first_line = line[5:].split(" ... ", 1)
                name = _name(pending_name)
                if name in _PARENTS or name == WORKER or unbuffered_failure is False:
                    _refuse(ReceiptCode.IDENTITY, position)
                reader.ordinary_failure(name, first_line)
                failed_case = True
                unbuffered_failure = True
            else:
                _refuse(ReceiptCode.GRAMMAR, position)
            if parent is None and (name in _PARENTS or name == WORKER):
                _refuse(ReceiptCode.IDENTITY, position)
            if name in observed:
                _refuse(ReceiptCode.DUPLICATE, position)
            if len(observed) >= total - 1:
                _refuse(ReceiptCode.COUNT, position)
            observed.add(name)
            if failed_case:
                failed.append(name)
            else:
                names.append(name)
        elif (_structural(line) or line.startswith(("thread '", "failures:", "Error:"))):
            _refuse(ReceiptCode.GRAMMAR, position)


def parse_journal_library(text: object) -> CompleteJournalRun:
    """Admit one complete successful journal-library block; no side effects.

    Context/custody is a mandatory caller obligation, never inferred from text.
    Runtime refusal is ReceiptError; returned names exclude all worker records.
    """
    result: CompleteJournalRun | FailedJournalRun = _parse(text, failed_run=False)
    if type(result) is not CompleteJournalRun:
        _refuse(ReceiptCode.CONSTRUCTION)
    return result


def parse_failed_journal_library(text: object) -> FailedJournalRun:
    """Admit a complete outer failure with exact checked parent outcomes.

    Failed process parents require reachable child prefixes and their own named
    nocapture assertions. Buffered parent failures and incomplete/ambiguous runs
    refuse. The caller must reconcile the complete library roster, source-map
    any assertion and admit command custody. The nested intentional child
    failure itself is never an ordinary assertion cause. Cargo footers belong
    to that caller and must not be supplied to this pure libtest parser.
    """
    result: CompleteJournalRun | FailedJournalRun = _parse(text, failed_run=True)
    if type(result) is not FailedJournalRun:
        _refuse(ReceiptCode.CONSTRUCTION)
    return result
