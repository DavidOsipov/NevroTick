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
        self.sites: set[check.Site] = {("span", "crates/test/src/lib.rs")}
        self.oracles: check.SemanticOracles = {**check.ORACLES, ("span", "crates/test/src/lib.rs"): ("lower", "upper")}
        self.rows: list[check.Row] = [check.Row("span", prefix + "crates/test/src/lib.rs", 3, 4, "lower", value)
                     for prefix, value in [("", "lower"), ("healthy/", "lower"), ("faulty/", "upper")]]
        self.rows.extend(check.Row("duration-unit", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.UNITS)

        self.rows.extend(check.Row("getter-field", path, 1, 2, wanted, got)
                         for path, wanted, got in check.GETTERS)

    def verify(self, sites: set[check.Site], rows: list[check.Row]) -> None:
        """Supply independently chosen semantics for the small synthetic collector fixture."""
        check.verify(sites, rows, self.oracles)

    def test_complete(self) -> None:
        with redirect_stdout(io.StringIO()):
            self.verify(self.sites, self.rows)

    def test_unrelated_fault_diagnostic_is_rejected(self) -> None:
        rows: list[check.Row] = [*self.rows[:2], self.rows[2]._replace(actual="unrelated diagnostic"), *self.rows[3:]]
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            self.verify(self.sites, rows)

    def test_synchronized_expectation_weakening_is_rejected(self) -> None:
        row: check.Row
        index: int
        rows: list[check.Row] = [row._replace(expected="weakened", actual="weakened" if index < 2 else "other")
                if index < 3 else row for index, row in enumerate(self.rows)]
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            self.verify(self.sites, rows)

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
                self.verify(self.sites, bad)

    @patch.dict("os.environ", {"GITHUB_ACTIONS": "true"})
    def test_annotates_product_mismatch(self) -> None:
        output = io.StringIO()
        rows = [self.rows[0]._replace(actual="upper"), *self.rows[1:]]
        with redirect_stdout(output), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            self.verify(self.sites, rows)
        self.assertIn("::error file=crates/test/src/lib.rs,line=3,col=4::span", output.getvalue())

    @patch.dict("os.environ", {"GITHUB_ACTIONS": "true"})
    def test_query_column_drift_is_distinct_from_a_wrong_observation(self) -> None:
        """A faulty declaration cannot describe the expected value in its own annotation."""
        output: io.StringIO = io.StringIO()
        rows: list[check.Row] = [self.rows[0]._replace(expected="shift%\n"), *self.rows[1:]]
        with redirect_stdout(output), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
            self.verify(self.sites, rows)
        self.assertEqual(output.getvalue().splitlines(), [
            "::error file=crates/test/src/lib.rs,line=3,col=4::span query column expected 'lower', got 'shift%25\\n'"
        ])

    def test_inventory_matches_workspace(self) -> None:
        with tempfile.TemporaryDirectory() as folder, redirect_stdout(io.StringIO()):
            root: Path = Path(folder)
            sites: set[check.Site] = check.project(root, root)
            self.assertEqual(len(sites), 52)
            self.assertEqual(len({path.split("/")[1] for _, path in sites}), 8)
            exchange: str = (root / "regression/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("numerator: if offset_numerator >= 0 { offset_numerator } else { 0 }", exchange)
            self.assertIn("let mut delay_copy = round_trip_numerator; delay_copy = 0;", exchange)
            stage: str = (root / "regression/crates/ntp-exchange/src/association.rs").read_text()
            self.assertIn("let mut receive = header.receive_timestamp(); "
                          "receive = header.transmit_timestamp();", stage)
            self.assertIn("peer_t3 = self.saved_real_t1; exchange_arithmetic(", stage)
            final: str = (root / "shadow-final/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("let offset_numerator = 0; let phase = offset_numerator;", final)
            intermediate: str = (root / "shadow-intermediate/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("let receive_delta = 0; let receive_copy = receive_delta;", intermediate)
            final_checked: str = (root / "shadow-final-checked/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("let offset_numerator = offset_numerator.checked_abs().ok_or(())?;", final_checked)
            intermediate_checked: str = (root / "shadow-intermediate-checked/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("let receive_delta = receive_delta.checked_abs().ok_or(())?;", intermediate_checked)
            reassigned: str = (root / "timestamp-reassigned/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("real_t1: T, mut peer_t2: T, peer_t3: T, local_t4: T", reassigned)
            self.assertIn("peer_t2 = peer_t3; let receive_delta = peer_t2.ticks().checked_sub(real_t1.ticks())",
                          reassigned)
            self.assertIn("let peer_elapsed = peer_t3.ticks().checked_sub(peer_t2.ticks())", reassigned)
            copied: str = (root / "timestamp-copy/crates/time-domain/src/exchange.rs").read_text()
            self.assertIn("real_t1: T, peer_t2: T, peer_t3: T, local_t4: T", copied)
            self.assertIn("let received: T = peer_t2; let receive_delta = received.ticks().checked_sub(real_t1.ticks())",
                          copied)
            self.assertIn("let peer_elapsed = peer_t3.ticks().checked_sub(received.ticks())", copied)
            swapped: str = (root / "capture-swap/crates/nevrotick-engine/src/measurement.rs").read_text()
            self.assertIn("let lower_copy = upper;", swapped)
            self.assertIn("let upper_copy = lower;", swapped)
            capture_checked: str = (root / "capture-shadow-checked/crates/nevrotick-engine/src/measurement.rs").read_text()
            self.assertIn("let lower = lower.checked_add(Duration::from_nanos(1)).ok_or(())?;", capture_checked)
            interval: str = (root / "interval-swap/crates/time-core/src/selection.rs").read_text()
            self.assertIn("Some((upper, lower))", interval)
            negation: str = (root / "negation/crates/nevrotick-ui/src/status_ui.rs").read_text()
            self.assertIn("self.current && matches!", negation)

    def test_unregistered_regression_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as folder, patch.dict(check.REGRESSIONS, {}, clear=True):
            with self.assertRaisesRegex(ValueError, "Regression fixtures"):
                check.project(Path(folder), Path(folder))

    def test_unregistered_semantic_control_is_rejected(self) -> None:
        folder: str
        with tempfile.TemporaryDirectory() as folder, patch.dict(check.CONTROLS, {}, clear=True):
            with self.assertRaisesRegex(ValueError, "Semantic controls"):
                check.project(Path(folder), Path(folder))

    def test_missing_independent_oracle_is_rejected(self) -> None:
        folder: str
        with tempfile.TemporaryDirectory() as folder, patch.dict(check.ORACLES, {}, clear=True):
            with redirect_stdout(io.StringIO()), self.assertRaisesRegex(ValueError, "independent semantic"):
                check.project(Path(folder), Path(folder))

    def test_oracle_reader_rejects_invalid_pairs(self) -> None:
        pair: str
        folder: str
        for pair in ('["same", "same"]', '["only one"]', '["healthy", 3]'):
            with self.subTest(pair=pair), tempfile.TemporaryDirectory() as folder:
                root: Path = Path(folder)
                (root / "oracles.toml").write_text('["crates/test/src/lib.rs"]\nsite = ' + pair)
                with patch.object(check, "PACK", root), self.assertRaisesRegex(ValueError, "oracle pair"):
                    check.semantic_oracles()

    def test_regression_edits_must_apply_once(self) -> None:
        for edits in ([], [["absent", "x"]], [["read", "x"]], [["value", "value"]]):
            spec = check.Fixture(source="{{value=>other}} read read", sites=["site"], regression=edits)
            with self.subTest(edits=edits), self.assertRaisesRegex(ValueError, "regression"):
                check.render_control("example", spec, "regression")

    def test_crossed_and_conditional_controls_are_distinct(self) -> None:
        path: str = "crates/time-domain/src/exchange.rs"
        sites: set[check.Site] = self.sites | {
            ("return-offset", path), ("ntp-receive_delta", path), ("ntp-peer_elapsed", path),
        }
        rows: list[check.Row] = list(self.rows)
        prefix: str
        origin: str
        for prefix, origin in [("", "offset_numerator"), ("healthy/", "offset_numerator"),
                               ("faulty/", "round_trip_numerator"),
                               ("regression/", "unverified numerator expression"),
                               ("shadow-final/", "unverified numerator expression"),
                               ("shadow-intermediate/", "offset_numerator"),
                               ("shadow-final-checked/", "unverified numerator expression"),
                               ("shadow-intermediate-checked/", "offset_numerator"),
                               ("timestamp-reassigned/", "offset_numerator"),
                               ("timestamp-copy/", "offset_numerator")]:
            rows.append(check.Row("return-offset", prefix + path, 3, 4, "offset_numerator", origin))
            receive: str = "peer_t2.checked_sub(real_t1)"
            elapsed: str = "peer_t3.checked_sub(peer_t2)"
            if prefix == "faulty/":
                receive = "peer_t2.checked_sub(local_t4)"
                elapsed = "peer_t3.checked_sub(real_t1)"
            elif prefix == "timestamp-reassigned/":
                receive = "unverified timestamp.checked_sub(real_t1)"
                elapsed = "peer_t3.checked_sub(unverified timestamp)"
            rows.append(check.Row("ntp-receive_delta", prefix + path, 4, 5,
                                  "peer_t2.checked_sub(real_t1)", receive))
            rows.append(check.Row("ntp-peer_elapsed", prefix + path, 5, 6,
                                  "peer_t3.checked_sub(peer_t2)", elapsed))
        with redirect_stdout(io.StringIO()):
            self.verify(sites, rows)
        substitutions: list[tuple[str, str, str]] = [
            ("regression/", "return-offset", "offset_numerator"),
            ("regression/", "return-offset", "round_trip_numerator"),
            ("faulty/", "return-offset", "unverified numerator expression"),
            ("regression/", "ntp-peer_elapsed", "peer_t3.checked_sub(real_t1)"),
            ("timestamp-reassigned/", "ntp-receive_delta", "peer_t2.checked_sub(real_t1)"),
            ("timestamp-reassigned/", "ntp-peer_elapsed", "peer_t3.checked_sub(peer_t2)"),
            ("timestamp-copy/", "ntp-receive_delta", "unverified timestamp.checked_sub(real_t1)"),
            ("timestamp-copy/", "ntp-peer_elapsed", "peer_t3.checked_sub(unverified timestamp)"),
        ]
        bad_rows: list[list[check.Row]] = [rows[:-2], rows + rows[-2:]]
        rule: str
        actual: str
        for prefix, rule, actual in substitutions:
            bad_rows.append([row._replace(actual=actual) if (row.path, row.rule) == (prefix + path, rule)
                             else row for row in rows])
        bad: list[check.Row]
        for bad in bad_rows:
            with self.subTest(rows=bad), redirect_stderr(io.StringIO()), self.assertRaises(ValueError):
                self.verify(sites, bad)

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
                check.read_rows(root)


class SemanticOracleTests(unittest.TestCase):
    """Every named semantic role has fixed healthy, faulty and neighboring meanings."""

    def setUp(self) -> None:
        self.sites: set[check.Site] = set(check.ORACLES)
        self.rows: list[check.Row] = []
        rule: str
        path: str
        healthy: str
        faulty: str
        prefix: str
        actual: str
        variant: str
        paths: check.ControlOwners
        line: int
        wanted: str
        got: str
        for (rule, path), (healthy, faulty) in sorted(check.ORACLES.items()):
            for prefix, actual in [("", healthy), ("healthy/", healthy), ("faulty/", faulty)]:
                self.rows.append(check.Row(rule, prefix + path, 1, 1, healthy, actual))
            if path in check.REGRESSIONS:
                diagnostic: check.Faults | None = check.REGRESSIONS[path].get(rule)
                self.rows.append(check.Row(rule, "regression/" + path, 1, 1, healthy,
                                           diagnostic.regression if diagnostic else healthy))
            for variant, paths in check.CONTROLS.items():
                if path in paths:
                    self.rows.append(check.Row(rule, variant + "/" + path, 1, 1, healthy,
                                               paths[path].get(rule, healthy)))
        self.rows.extend(check.Row("duration-unit", "units.rs", line, 1, wanted, got)
                         for line, wanted, got in check.UNITS)
        self.rows.extend(check.Row("getter-field", path, 1, 1, wanted, got)
                         for path, wanted, got in check.GETTERS)

    def test_all_52_literal_semantics_and_neighbor_controls(self) -> None:
        self.assertEqual(len(self.sites), 52)
        self.assertTrue(all(healthy != faulty for healthy, faulty in check.ORACLES.values()))
        with redirect_stdout(io.StringIO()):
            check.verify(self.sites, self.rows)

    def test_missed_t2_reassignment_reports_the_required_variant(self) -> None:
        """Compare the real collector's diagnostic to the independently specified T2 role."""
        path: str = "timestamp-reassigned/crates/time-domain/src/exchange.rs"
        rows: list[check.Row] = [
            row._replace(actual="peer_t2.checked_sub(real_t1)")
            if (row.rule, row.path) == ("ntp-receive_delta", path) else row for row in self.rows
        ]
        errors: io.StringIO = io.StringIO()
        with redirect_stderr(errors), self.assertRaisesRegex(ValueError, "^1 mismatches"):
            check.verify(self.sites, rows)
        self.assertIn("ntp-receive_delta expected 'unverified timestamp.checked_sub(real_t1)', "
                      "observed 'peer_t2.checked_sub(real_t1)'", errors.getvalue())

    def test_every_fault_requires_its_specific_semantic_literal(self) -> None:
        rule: str
        path: str
        row: check.Row
        for rule, path in sorted(self.sites):
            rows: list[check.Row] = [row._replace(actual="unrelated diagnostic")
                    if (row.rule, row.path) == (rule, "faulty/" + path) else row
                    for row in self.rows]
            with self.subTest(rule=rule), redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                with self.assertRaises(ValueError):
                    check.verify(self.sites, rows)

    def test_every_site_rejects_synchronized_expectation_drift(self) -> None:
        rule: str
        path: str
        row: check.Row
        for rule, path in sorted(self.sites):
            rows: list[check.Row] = [row._replace(expected="weakened", actual="other" if row.path.startswith("faulty/")
                                 else "weakened")
                    if row.rule == rule and row.path in (path, "healthy/" + path, "faulty/" + path)
                    else row for row in self.rows]
            with self.subTest(rule=rule), redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                with self.assertRaises(ValueError):
                    check.verify(self.sites, rows)

    def test_targeted_diagnostics_and_unchanged_neighbors_are_exact(self) -> None:
        prefixes: tuple[str, ...] = ("regression/", *(variant + "/" for variant in check.CONTROLS))
        index: int
        row: check.Row
        for index, row in enumerate(self.rows):
            if not row.path.startswith(prefixes):
                continue
            rows: list[check.Row] = [*self.rows[:index], row._replace(actual="unrelated diagnostic"), *self.rows[index + 1:]]
            with self.subTest(path=row.path, rule=row.rule), redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                with self.assertRaises(ValueError):
                    check.verify(self.sites, rows)
