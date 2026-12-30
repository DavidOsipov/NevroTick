"""Bind reviewed observations to retained focused nextest runs and final Markdown."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[4] / "scripts")]
from nextest_evidence import MAX_XML
import verify

START, END = "<!-- nextest:start -->", "<!-- nextest:end -->"


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def unique(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs), "Duplicate JSON key")
    return result


def read(path):
    return json.loads(path.read_bytes(), object_pairs_hook=unique)


def reviewed(path, digest):
    raw = path.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == digest, "Reviewed rows changed")
    return json.loads(raw, object_pairs_hook=unique)


def inside(root, relative):
    path = root / relative
    require(path.resolve(strict=True) == path and path.is_relative_to(root)
            and path.relative_to(root).as_posix() == relative, f"Invalid evidence path {relative}")
    return path


def successful(path, argv):
    result = read(path)
    require(argv and type(result["exit_code"]) is int and result["exit_code"] == 0
            and result["failure"] is None and result["command"][-len(argv):] == argv,
            f"Failed or mismatched command in {path}")
    return result


def discovery(output, package):
    """Return every discovered pair and whether the exact filter selected it."""
    (line,) = [line for line in output.splitlines() if line.startswith("{")]
    data = json.loads(line, object_pairs_hook=unique)
    roster = {}
    for owner, suite in data["rust-suites"].items():
        tests = suite["testcases"]
        require(suite["binary-id"] == owner and suite["package-name"] == package
                and verify.test_suite_belongs_to(owner, package)
                and (suite["status"] == "listed" or (suite["status"] == "skipped" and not tests)),
                f"Incomplete or foreign suite {owner}")
        for name, case in tests.items():
            match = case["filter-match"]["status"]
            require(match == "mismatch" or (match == "matches" and case["ignored"] is False),
                    f"Ineligible test {name}")
            roster[owner, name] = match == "matches"
    require(len(roster) == data["test-count"], "Discovery count mismatch")
    return roster


def junit(path, roster, output):
    with path.open("rb") as stream:
        raw = stream.read(MAX_XML + 1)
    require(len(raw) <= MAX_XML and b"<!DOCTYPE" not in raw, "Unexpected JUnit data")
    root = ET.fromstring(raw)
    uid = root.attrib["uuid"]
    require(root.tag == "testsuites" and root.get("name") == "nevrotick"
            and re.findall(r"Nextest run ID (\S+)", output) == [uid], "Wrong JUnit run")
    seen, owners = set(), set()
    for suite in root:
        owner = suite.attrib["name"]
        require(suite.tag == "testsuite" and owner not in owners, f"Duplicate or invalid suite {owner}")
        owners.add(owner)
        for case in suite:
            pair = owner, case.attrib["name"]
            require(case.tag == "testcase" and case.get("classname") == owner
                    and pair in roster and pair not in seen, f"Unexpected or repeated case {pair}")
            require([child.tag for child in case] == ([] if roster[pair] else ["skipped"]),
                    f"Failed, retried or misselected case {pair}")
            seen.add(pair)
    require(seen == roster.keys(), "JUnit roster differs from discovery")
    for node in (root, *root):
        for key, n in (("tests", len(node.findall(".//testcase"))),
                       ("skipped", len(node.findall(".//skipped"))), ("errors", 0), ("failures", 0)):
            require(node.get(key) == str(n), f"Inconsistent JUnit {key}")
    return uid


def run_evidence(folder, candidate):
    inputs, plan = read(folder / "inputs.json"), read(folder / "command.json")
    require(inputs["candidate"] == candidate and plan["preflight_only"] is False
            and not (folder / "failure.json").exists()
            and inputs["dependencies"]["profile"] == plan["profile"], "Wrong or incomplete run")
    command = plan["command"]
    listing = successful(folder / "01-result.json", verify.nextest_discovery_command(command))
    roster = discovery(listing["output"], command[command.index("--package") + 1])
    passed = sorted(list(pair) for pair, selected in roster.items() if selected)
    require(passed and passed == sorted(plan["expected"]), "Selection differs from discovery")
    execution = successful(folder / "execution/result.json", command)
    require(read(folder / "02-result.json") == execution, "Conflicting execution records")
    uid = junit(folder / "execution/junit.xml", roster, execution["output"])
    require(read(folder / "summary.json") == {
        "status": "passed", "discovered": len(roster), "selected": len(passed),
        "passed": passed, "filtered": len(roster) - len(passed)
    }, "Inconsistent run summary")
    return uid, plan["profile"], inputs["source"], passed


def check_source(root, hashes, row):
    """Check literal Rust anchors. Reviewers establish reachability and meaning."""
    files = {}

    def anchor(ref):
        name, _, number = ref.rpartition(":")
        require(name.endswith(".rs") and number.isdecimal(), f"Invalid Rust anchor {ref}")
        if name not in files:
            raw = inside(root, name).read_bytes()
            require(hashlib.sha256(raw).hexdigest() == hashes[name], f"Changed source {name}")
            files[name] = raw.decode().splitlines()
        lines, index = files[name], int(number) - 1
        require(0 <= index < len(lines) and lines[index].strip(), f"Empty or missing line {ref}")
        return name, index, lines

    def enclosing(ref):
        name, pos, lines = anchor(ref)
        for i in range(pos, -1, -1):
            match = re.match(r"^(\s*)(?:pub(?:\([^)]+\))? )?(?:async )?fn (\w+)\b", lines[i])
            if match:
                require(match[1] + "}" not in lines[i:pos], f"Outside a supported function at {ref}")
                return name, i, match[2]
        raise ValueError(f"No enclosing function at {ref}")

    name, start, _ = anchor(row["entry"])
    current = (name, start, row["test"].split("::")[-1])
    require(enclosing(row["entry"]) == current, "Wrong test function")
    require(isinstance(row["via"], list), "Expected ordered helper call sites")
    # A lexical link rejects neighboring tests. It cannot resolve Rust dispatch.
    route = [*row["via"], row["assertion"]]
    owners = {current}
    for call, target in zip(route, route[1:]):
        require(enclosing(call) == current, f"Unrelated call site {call}")
        current = enclosing(target)
        owners.add(current)
        _, pos, body = anchor(call)
        require(re.search(rf"\b{re.escape(current[2])}\s*\(", body[pos]),
                f"Missing helper call at {call}")
    require(enclosing(row["case"]) in owners and enclosing(row["assertion"]) == current,
            "Case or assertion outside the cited route")
    _, pos, body = anchor(row["assertion"])
    expression = row["expression"]
    require(re.match(r"^assert(?:_eq|_ne)?!\(", expression) and expression.endswith(");")
            and ";" not in expression[:-1] and expression.count("(") == expression.count(")"),
            "Expected a complete Rust assertion")
    actual = []
    for line in body[pos:pos + 40]:
        actual.append(line.strip())
        if line.rstrip().endswith(");"):
            break
    require(" ".join(actual) == expression, f"Assertion mismatch at {row['assertion']}")


def render(rows, source, evidence, candidate):
    require(re.fullmatch("[0-9a-f]{40}", candidate) and isinstance(rows, dict) and rows,
            "Expected a full candidate and reviewed observations")
    binding = hashlib.sha256(json.dumps([candidate, rows], sort_keys=True).encode()).hexdigest()
    runs, lines = {}, [START, f"<!-- reviewed-sha256 {binding} -->"]
    for key, row in rows.items():
        require(re.fullmatch("[A-Za-z0-9_-]+", key) and set(row) == {
            "run", "uuid", "profile", "binary", "test", "entry", "case",
            "via", "assertion", "expression", "fact"
        }, f"Invalid observation {key}")
        require(all(isinstance(v, str) and v.strip() == v and len(v.splitlines()) == 1
                    for k, v in row.items() if k != "via"), f"Invalid field in {key}")
        run = row["run"]
        if run not in runs:
            runs[run] = run_evidence(inside(evidence, run), candidate)
        uid, profile, hashes, passed = runs[run]
        require((uid, profile) == (row["uuid"], row["profile"])
                and [row["binary"], row["test"]] in passed, f"No matching passed test for {key}")
        check_source(source, hashes, row)
        lines.append(f"- **QA/{key}** {row['fact']} (`{row['assertion']}`)")
    return "\n".join([*lines, END])


def check_report(text, block):
    lines = text.splitlines()
    require(text.count(START) == text.count(END) == 1
            and START in lines and END in lines and text.count("**QA/") == block.count("**QA/"),
            "Missing, extra or repeated evidence markers")
    require("\n".join(lines[lines.index(START):lines.index(END) + 1]) == block,
            "Reported observations differ from the reviewed evidence")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", required=True)
    parser.add_argument("--review-sha256", required=True, help="Frozen JSON digest from the reviewer")
    for name in ("source", "evidence", "observations"):
        parser.add_argument("--" + name, required=True, type=Path)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--render", action="store_true")
    mode.add_argument("--report", type=Path)
    args = parser.parse_args()
    rows = reviewed(args.observations, args.review_sha256)
    block = render(rows, args.source.resolve(strict=True), args.evidence.resolve(strict=True), args.candidate)
    if args.render:
        print(block)
    else:
        check_report(args.report.read_text(encoding="utf-8"), block)
        print(f"Matched {len(rows)} reviewed observations. Check unmarked prose and reachability separately.")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, AttributeError, IndexError, OSError,
            ET.ParseError, verify.ENV.Incomplete) as error:
        sys.exit(f"Incomplete evidence: {error}")
