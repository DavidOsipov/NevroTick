"""Focused report controls using synthetic discovery, original JUnit and Rust text."""

import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_claims as claims

SHA = "a" * 40
BINARY = "example"
NAME = "tests::accepted"
SKIP = "tests::refused"
UID = "013d6bd8-a00d-49ae-b3ee-ab937c252b8b"
RUST = """#[test]
fn accepted() {
    let facts = input();
    let _result = evaluate(&facts);
    assert_eq!(
        facts.age(),
        original
    );
    observe(&slot);
}
fn observe(slot: &Slot) {
    assert_eq!(slot.published(), first);
    assert_eq!(serial(two_releases), DENY);
    assert_eq!(round(one_release), RATE);
    assert!({
        slot.update();
        slot.valid()
    });
}
#[test]
fn refused() {
    assert_eq!(reversed(), Err(Order));
}
"""
XML = f'''<testsuites name="nevrotick" uuid="{UID}" tests="2" skipped="1" errors="0" failures="0">
<testsuite name="{BINARY}" tests="2" skipped="1" errors="0" failures="0">
<testcase classname="{BINARY}" name="{NAME}"/>
<testcase classname="{BINARY}" name="{SKIP}"><skipped/></testcase>
</testsuite></testsuites>'''


class ReportTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.run = self.root / "first"
        (self.run / "execution").mkdir(parents=True)
        self.xml = self.run / "execution/junit.xml"
        self.xml.write_bytes(XML.encode())
        (self.root / "test.rs").write_bytes(RUST.encode())
        command = ["cargo", "nextest", "run", "--package", BINARY, "--no-tests=fail", "-E", NAME]
        expected = [[BINARY, NAME]]
        listing = {"test-count": 2, "rust-suites": {BINARY: {
            "binary-id": BINARY, "package-name": BINARY, "status": "listed",
            "testcases": {NAME: {"filter-match": {"status": "matches"}, "ignored": False},
                          SKIP: {"filter-match": {"status": "mismatch"}, "ignored": False}}}}}
        self.save("inputs", {"candidate": SHA, "dependencies": {"profile": "default"},
                             "source": {"test.rs": hashlib.sha256(RUST.encode()).hexdigest()}})
        self.save("command", {"command": command, "expected": expected,
                              "profile": "default", "preflight_only": False})
        self.save("01-result", {"command": claims.verify.nextest_discovery_command(command),
                                "failure": None, "exit_code": 0, "output": json.dumps(listing)})
        self.save("execution/result", {"command": command, "failure": None, "exit_code": 0,
                                       "output": f"Nextest run ID {UID} with nextest profile: default"})
        self.save("02-result", claims.read(self.run / "execution/result.json"))
        self.save("summary", {"status": "passed", "passed": expected, "selected": 1,
                              "filtered": 1, "discovered": 2})
        self.row = dict(run="first", uuid=UID, profile="default", binary=BINARY, test=NAME,
                        entry="test.rs:2", case="test.rs:3", via=[], assertion="test.rs:5",
                        expression="assert_eq!( facts.age(), original );",
                        fact="After evaluation the input facts retain their age.")
        self.helper = dict(self.row, via=["test.rs:9"], assertion="test.rs:12",
                           expression="assert_eq!(slot.published(), first);",
                           fact="The Engine slot retains the first publication.")

    def save(self, name, value):
        (self.run / (name + ".json")).write_text(json.dumps(value), encoding="utf-8")

    def render(self, **changes):
        return claims.render({"age": dict(self.row, **changes), "slot": self.helper},
                             self.root, self.root, SHA)

    def test_direct_multiline_and_helper(self):
        block = self.render()
        self.assertIn("QA/age", block)
        self.assertIn("test.rs:12", block)
        claims.check_report("# Results\n" + block + "\n\nOpen questions", block)

    def test_filtered_refusal_and_wrong_identity(self):
        for changes in ({"test": SKIP, "entry": "test.rs:21", "assertion": "test.rs:22",
                         "expression": "assert_eq!(reversed(), Err(Order));"},
                        {"binary": "other"}, {"uuid": "previous"}, {"profile": "optional"}):
            with self.subTest(changes=changes), self.assertRaisesRegex(ValueError, "matching passed"):
                self.render(**changes)

    def test_only_the_reviewed_observation_survives(self):
        block = self.render()
        for row, overstatement in ((self.row, "The output retains the age."),
                                   (self.helper, "A committed Core store refused replacement.")):
            with self.subTest(fact=row["fact"]), self.assertRaisesRegex(ValueError, "differ"):
                claims.check_report(block.replace(row["fact"], overstatement), block)

    def test_separate_schedules_cannot_be_merged_in_prose(self):
        self.row = dict(self.helper, case="test.rs:13", assertion="test.rs:13",
                        expression="assert_eq!(serial(two_releases), DENY);",
                        fact="Two releases led to DENY.")
        self.helper.update(case="test.rs:14", assertion="test.rs:14",
                           expression="assert_eq!(round(one_release), RATE);",
                           fact="One release led to RATE.")
        block = self.render()
        with self.assertRaisesRegex(ValueError, "differ"):
            claims.check_report(block.replace("DENY", "RATE"), block)

    def test_other_test_unrelated_helper_or_operand(self):
        for changes in ({"case": "test.rs:22"}, {"entry": "test.rs:21"},
                        {"expression": "assert_eq!( _result.age(), original );"},
                        {"assertion": "test.rs:22", "expression": "assert_eq!(reversed(), Err(Order));"},
                        dict(self.helper, via=[]), dict(self.helper, via=["test.rs:4"])):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                self.render(**changes)

    def test_nested_statement_is_not_a_complete_assertion(self):
        with self.assertRaisesRegex(ValueError, "complete Rust assertion"):
            self.render(**dict(self.helper, assertion="test.rs:15", expression="assert!({ slot.update();"))

    def test_independent_review_digest(self):
        path = self.root / "observations.json"
        path.write_bytes(b'{"age": {}}')
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        self.assertEqual(claims.reviewed(path, digest), {"age": {}})
        path.write_bytes(b'{"age": {"fact": "revised"}}')
        with self.assertRaisesRegex(ValueError, "Reviewed rows changed"):
            claims.reviewed(path, digest)

    def test_source_and_report_binding(self):
        block = self.render()
        with self.assertRaisesRegex(ValueError, "differ"):
            claims.check_report(block, self.render(case="test.rs:4"))
        (self.root / "test.rs").write_bytes(RUST.replace("facts.age", "_result.age").encode())
        with self.assertRaisesRegex(ValueError, "Changed source"):
            self.render()

    def test_changed_junit(self):
        for changed in (XML.replace(UID, "older"), XML.replace(SKIP, NAME),
                        XML.replace("<skipped/>", ""), XML.replace('tests="2"', 'tests="3"'),
                        XML.replace(f'{NAME}"/>', f'{NAME}"><failure/></testcase>')):
            self.xml.write_bytes(changed.encode())
            with self.subTest(xml=changed), self.assertRaises(ValueError):
                self.render()

    def test_inconsistent_run(self):
        for name, field, value in (("inputs", "candidate", "b" * 40), ("command", "expected", []),
                                   ("command", "preflight_only", True), ("01-result", "exit_code", 1),
                                   ("execution/result", "failure", "timeout"), ("02-result", "exit_code", 9), ("summary", "passed", [])):
            original = claims.read(self.run / (name + ".json"))
            self.save(name, {**original, field: value})
            with self.subTest(file=name), self.assertRaises(ValueError):
                self.render()
            self.save(name, original)

    def test_missing_duplicate_or_extra_claims(self):
        block = self.render()
        for text in ("", block + block, block + "\n- **QA/x** extra", block.replace("QA/age", "QA/slot"),
                     block.replace(claims.END, "extra\n" + claims.END)):
            with self.subTest(text=text), self.assertRaises(ValueError):
                claims.check_report(text, block)
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            json.loads('{"x": 1, "x": 1}', object_pairs_hook=claims.unique)


if __name__ == "__main__":
    unittest.main()
