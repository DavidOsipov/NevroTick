"""Keep original evidence from one focused nextest invocation in private scratch."""

from collections.abc import Callable
import json
from pathlib import Path
import re
from types import ModuleType
from uuid import UUID

MAX_XML = 4 * 1024 * 1024


def junit_run_id(uid: str | None, output: str) -> str:
    """Require one canonical nextest identity shared by the supervisor and the report."""
    try:
        canonical = str(UUID(uid or ""))
    except ValueError as error:
        raise ValueError("Invalid JUnit run UUID") from error
    headers = [line.strip() for line in output.splitlines() if "Nextest run ID" in line]
    if (uid != canonical or len(headers) != 1
            or not re.fullmatch(rf"Nextest run ID {canonical}(?: with nextest profile: \S+)?", headers[0])):
        raise ValueError("Wrong JUnit run")
    return canonical


def _save_xml(report: Path, attempt: Path) -> bytes:
    if not report.is_file() or report.resolve(strict=True) != report or report.stat().st_nlink != 1:
        raise ValueError("Missing or linked nextest report")
    with report.open("rb") as stream:
        xml = stream.read(MAX_XML + 1)
    if len(xml) > MAX_XML:
        raise ValueError("Nextest report exceeds the capture budget")
    with (attempt / "junit.xml").open("xb") as stream:
        stream.write(xml)
    return xml


def run_with_junit(verify: ModuleType, lane: str, work: Path, attempt: Path,
                   invoke: Callable[[], dict]) -> bytes:
    """Call the admitted ENV.run once. The caller still checks selection and XML."""
    if not lane.startswith(("product-tests:", "optimized-tests:")):
        raise ValueError("Expected a nextest execution lane")
    work = work.resolve(strict=True)
    report = work / "target/nextest/default/junit.xml"
    if report.parent.resolve() != report.parent or attempt.resolve().is_relative_to(work):
        raise ValueError("Use owned work and a separate evidence directory")
    attempt.mkdir(mode=0o700)
    verify.clear_test_report(lane, work)
    try:
        result = invoke()
    except BaseException as primary:
        try:
            _save_xml(report, attempt)
        except (OSError, ValueError) as error:
            primary.add_note(f"JUnit capture failed: {error}")
        raise

    # Neither write depends on the other or on a successful command.
    problems = []
    try:
        xml = _save_xml(report, attempt)
    except (OSError, ValueError) as error:
        problems.append(f"JUnit capture failed: {error}")
    try:
        with (attempt / "result.json").open("x", encoding="utf-8") as stream:
            json.dump(result, stream, indent=2)
    except (OSError, TypeError, ValueError) as error:
        problems.append(f"Result capture failed: {error}")

    try:
        verify.ENV.require_ok(result)
    except verify.ENV.Incomplete as primary:
        for problem in problems:
            primary.add_note(problem)
        raise
    if problems:
        raise verify.ENV.Incomplete("\n".join(problems))
    return xml
