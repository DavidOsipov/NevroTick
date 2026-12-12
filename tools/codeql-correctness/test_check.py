"""Challenge the result consumer independently of Rust extraction and compilation."""
from contextlib import redirect_stderr, redirect_stdout
import io
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import check


class EvidenceTests(unittest.TestCase):
    """Missing extraction, false positives and undetected faults must all be visible."""

    def setUp(self) -> None:
        self.sites = {("span", "crates/test/src/lib.rs")}
        self.rows = [check.Row("span", prefix + "crates/test/src/lib.rs", 3, 4, "lower", value)
                     for prefix, value in [("", "lower"), ("healthy/", "lower"), ("faulty/", "upper")]]
        self.rows.extend(check.Row("duration-unit", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.UNITS)

        self.rows.extend(check.Row("getter-field", path, 1, 2, wanted, got)
                         for path, wanted, got in check.GETTERS)

    @patch.dict("os.environ", {"GITHUB_STEP_SUMMARY": ""})
    def test_complete(self) -> None:
        with redirect_stdout(io.StringIO()):
            check.verify(self.sites, self.rows)

    @patch.dict("os.environ", {"GITHUB_ACTIONS": "false"})
    def test_broken_selector_or_control(self) -> None:
        for bad in [[], self.rows[1:], self.rows + self.rows[:1], self.rows[:-1],
                    [self.rows[0]._replace(actual="upper"), *self.rows[1:]],
                    [self.rows[0], self.rows[1]._replace(actual="upper"), *self.rows[2:]],
                    [*self.rows[:2], self.rows[2]._replace(actual="lower"), *self.rows[3:]],
                    [*self.rows[:2], self.rows[2]._replace(expected="upper", actual="lower"), *self.rows[3:]],
                    [row for row in self.rows if row.rule != "duration-unit"],
                    [*self.rows, self.rows[-1]._replace(path="crates/test/src/lib.rs")]]:
            with self.subTest(rows=bad), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
                check.verify(self.sites, bad)

    @patch.dict("os.environ", {"GITHUB_ACTIONS": "true"})
    def test_annotates_product_mismatch(self) -> None:
        output = io.StringIO()
        rows = [self.rows[0]._replace(actual="upper"), *self.rows[1:]]
        with redirect_stdout(output), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            check.verify(self.sites, rows)
        self.assertIn("::error file=crates/test/src/lib.rs,line=3,col=4::span", output.getvalue())

    def test_inventory_matches_workspace(self) -> None:
        with tempfile.TemporaryDirectory() as folder, redirect_stdout(io.StringIO()):
            sites = check.project(Path(folder), Path(folder))
            self.assertEqual(len(sites), 52)
            self.assertEqual(len({path.split("/")[1] for _, path in sites}), 8)

    def test_missing_or_changed_source(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "lib.rs"
            file.write_bytes(b"fn original() {}")
            with check.ZipFile(root / "src.zip", "w") as archive:
                archive.write(file)
            with redirect_stdout(io.StringIO()):
                check.check_inputs(root, root)
            file.write_bytes(b"fn modified() {}")
            with self.assertRaises(ValueError):
                check.check_inputs(root, root)
            (root / "absent.rs").touch()
            with self.assertRaises(KeyError):
                check.check_inputs(root, root)

    def test_truncated_result(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            results = root / "results/nevrotick/rust-correctness/queries"
            results.mkdir(parents=True)
            for query in (check.PACK / "queries").glob("*.ql"):
                (results / query.with_suffix(".bqrs").name).touch()
            replies = [b'{"result-sets":[{"name":"#select","rows":1}]}', b'{"#select":{"tuples":[]}}']
            with patch("subprocess.check_output", side_effect=replies), self.assertRaisesRegex(
                    ValueError, "Incomplete decode"):
                check.read_rows(root / "codeql", root)
