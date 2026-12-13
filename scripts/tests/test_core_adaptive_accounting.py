"""Fail-closed transport and disjoint source reservation controls."""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "core_adaptive_accounting", Path(__file__).resolve().parents[1] / "core-adaptive-accounting.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

# Independent fixed literal transport: not copied from a running helper's output.
ROWS = (
    "CORE_RETAINED_RUNS_PROFILE case=retained_prefix_preserves_second_round_information points=37 inputs=3 selections=3",
    "CORE_RETAINED_RUNS_PROFILE case=zero_prefix_preserves_legacy_selection points=13 inputs=1 selections=2",
    "CORE_RETAINED_RUNS_PROFILE case=invalid_prefix_and_minimum_boundaries points=11 inputs=2 selections=7",
    "CORE_RETAINED_RUNS_PROFILE case=maximum_combined_window_and_prefix_boundary points=64 inputs=1 selections=2",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=adaptive_retains_decision_prefix_across_two_rounds observations=13 appends=13 histories=1",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=configured_minimum_warms_up_without_claiming_eligibility observations=3 appends=3 histories=6",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=rejected_appends_preserve_complete_state_and_recover observations=20 appends=20 histories=1",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=selector_failure_preserves_cause_and_committed_history observations=13 appends=13 histories=1",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=adaptive_successful_compaction_preserves_decision_rows observations=12 appends=12 histories=1",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=adaptive_minimum_fallback_commits_full_checked_window observations=9 appends=9 histories=1",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=full_history_evicts_retained_auxiliary_first observations=65 appends=65 histories=1",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=full_fitted_history_evicts_oldest_fitted_row observations=65 appends=65 histories=1",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=prepared_adaptive_append_drop_preserves_history_and_reissue_commits_once observations=68 appends=68 histories=1",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=prepared_adaptive_append_matches_existing_capacity_and_pruning observations=130 appends=260 histories=4",
    "CORE_ADAPTIVE_HISTORY_PROFILE case=prepared_adaptive_append_preserves_real_errors_and_old_state observations=28 appends=28 histories=2",
    "CORE_LIFECYCLE_RAW_VALIDATION_PROFILE case=lifecycle_raw_parameter_validation validations=26",
    "CORE_LIFECYCLE_RAW_VALIDATION_PROFILE case=lifecycle_raw_ordinal_validation validations=3",
    "CORE_LIFECYCLE_RAW_VALIDATION_PROFILE case=lifecycle_raw_event_validation validations=8",
)
COMPLETE_PROFILE = "\n".join(ROWS) + "\n"
RAW_EVENT_TEST = "combination::lifecycle::counter_tests::lifecycle_raw_event_validation"
RAW_EVENT_ZERO = (
    "test " + RAW_EVENT_TEST + " ... "
    "CORE_LIFECYCLE_RAW_VALIDATION_PROFILE case=lifecycle_raw_event_validation validations=0\n"
    "FAILED\n\n"
    "---- " + RAW_EVENT_TEST + " stdout ----\n"
    "Error: FixtureCombinationLifecycleError { .. }\n\n"
    "failures:\n\n    " + RAW_EVENT_TEST + "\n\n"
    "test result: FAILED. 61 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n"
)


def stream(rows=ROWS):
    """Build a fixed native-style line stream for one isolated test."""
    return "".join(row + "\n" for row in rows)


class AdaptiveAccountingTests(unittest.TestCase):
    """The independently stated rows establish parser and reservation mechanics."""

    def test_complete_source_counts_and_indirect_work(self):
        result = MODULE.package_counts(stream(), require_complete=True)
        self.assertTrue(result["adaptive_observation_complete"])
        self.assertEqual(result["adaptive_missing_cases"], [])
        self.assertEqual(result["adaptive_partial_cases"], [])
        calls = result["adaptive_observed_calls"]
        self.assertEqual(calls, {
            "retained_points": 125, "retained_inputs": 7, "retained_selections": 14,
            "adaptive_observations": 426, "adaptive_appends": 556, "adaptive_histories": 20,
            "raw_parameter_validations": 26, "raw_ordinal_validations": 3, "raw_event_validations": 8,
            "external_normalizations": 0,
        })
        work = result["adaptive_recorded_source_work_upper"]
        # The private fixtures add 25 preparations and 29 observations.
        # Each of 581 preparations reserves a full normalization, even on
        # refusal. The 14 direct selections bring the selector count to 595.
        self.assertEqual(work["adaptive_observation_validations_upper"], 455)
        self.assertEqual(work["adaptive_observation_rule_callbacks_upper"], 910)
        self.assertEqual(work["adaptive_normalizations_upper"], 581)
        self.assertEqual(work["adaptive_generated_points_upper"], 37184)
        self.assertEqual(work["selector_entries_upper"], 595)
        self.assertEqual(work["charged_fit_work_upper"], 36890)
        self.assertEqual(work["selector_point_copy_upper"], 1235815)
        self.assertEqual(work["point_admissions_upper"], 1273124)
        self.assertEqual(work["selector_decision_residuals_upper"], 1843310)
        self.assertEqual(work["selector_checked_float_upper"], 31856300)
        self.assertEqual(work["adaptive_minimum_validations_upper"], 33)
        self.assertEqual(work["adaptive_minimum_predicates_upper"], 60)
        self.assertEqual(work["adaptive_error_display_requests_upper"], 7)
        self.assertEqual(work["adaptive_error_nested_display_calls_upper"], 2)
        self.assertEqual(work["adaptive_error_source_requests_upper"], 12)
        self.assertEqual(work["adaptive_error_source_downcasts_upper"], 6)
        self.assertEqual(work["raw_lifecycle_validations_upper"], 37)
        self.assertEqual(work["raw_lifecycle_rule_callbacks_upper"], 63)
        self.assertEqual(work["raw_event_update_constructions_upper"], 9)
        self.assertEqual(work["raw_event_fixture_entries_upper"], 1)
        self.assertEqual(work["adaptive_compaction_copies_upper"], 36603)
        # Six 64-slot handoffs per preparation, separate from raw private rows.
        self.assertEqual(work["adaptive_array_transfer_slots_upper"], 223104)
        self.assertEqual(work["adaptive_private_prefix_calls_upper"], 11)
        self.assertEqual(work["adaptive_private_final_validator_calls_upper"], 24)
        self.assertEqual(work["adaptive_private_context_checks_upper"], 83)
        self.assertEqual(work["adaptive_private_order_checks_upper"], 59)
        self.assertEqual(work["adaptive_private_observation_constructions_upper"], 29)
        self.assertEqual(work["adaptive_private_append_calls_upper"], 25)
        self.assertEqual(work["adaptive_private_history_constructions_upper"], 7)
        self.assertEqual(work["adaptive_private_array_init_slots_upper"], 128)
        self.assertEqual(work["adaptive_private_array_row_writes_upper"], 2)
        self.assertEqual(work["adaptive_private_array_transfer_slots_upper"], 256)

    def test_package_reservation_is_separate_and_flat(self):
        reservation = MODULE.full_package_reservation()
        self.assertEqual(reservation["adaptive.call.adaptive_observations"], 426)
        self.assertEqual(reservation["adaptive.call.adaptive_appends"], 556)
        self.assertEqual(reservation["adaptive.call.adaptive_histories"], 20)
        self.assertEqual(reservation["adaptive.call.retained_selections"], 14)
        self.assertEqual(reservation["adaptive.work.charged_fit_work_upper"], 36890)
        self.assertEqual(reservation["adaptive.work.point_admissions_upper"], 1273124)
        self.assertEqual(reservation["adaptive.work.adaptive_array_transfer_slots_upper"], 223104)
        self.assertEqual(reservation["adaptive.work.adaptive_private_array_transfer_slots_upper"], 256)
        self.assertEqual(reservation["adaptive.work.adaptive_error_source_requests_upper"], 12)
        self.assertEqual(reservation["adaptive.work.adaptive_error_source_downcasts_upper"], 6)
        self.assertTrue(all(type(value) is int and value >= 0 for value in reservation.values()))
        self.assertEqual(len(MODULE.SOURCE_TESTS), 26)
        self.assertEqual(len(set(MODULE.SOURCE_TESTS)), 26)
        self.assertEqual(len(MODULE.SOURCE_ONLY_TESTS), 8)
        self.assertTrue(set(MODULE.SOURCE_ONLY_TESTS) <= set(MODULE.SOURCE_TESTS))

    def test_adaptive_case_ceilings_keep_legacy_and_named_preparation_counts(self) -> None:
        expected: dict[str, tuple[int, int, int]]
        ceilings: dict[str, tuple[int, ...]]
        case: str
        expected = {
            "adaptive_retains_decision_prefix_across_two_rounds": (13, 13, 1),
            "configured_minimum_warms_up_without_claiming_eligibility": (3, 3, 6),
            "rejected_appends_preserve_complete_state_and_recover": (20, 20, 1),
            "selector_failure_preserves_cause_and_committed_history": (13, 13, 1),
            "adaptive_successful_compaction_preserves_decision_rows": (12, 12, 1),
            "adaptive_minimum_fallback_commits_full_checked_window": (9, 9, 1),
            "full_history_evicts_retained_auxiliary_first": (65, 65, 1),
            "full_fitted_history_evicts_oldest_fitted_row": (65, 65, 1),
            "prepared_adaptive_append_drop_preserves_history_and_reissue_commits_once": (68, 68, 1),
            "prepared_adaptive_append_matches_existing_capacity_and_pruning": (130, 260, 4),
            "prepared_adaptive_append_preserves_real_errors_and_old_state": (28, 28, 2),
        }
        ceilings = MODULE.case_ceilings()
        self.assertEqual({case: ceilings[case] for case in expected}, expected)
        self.assertEqual(list(ceilings)[-3:], [
            "lifecycle_raw_parameter_validation", "lifecycle_raw_ordinal_validation",
            "lifecycle_raw_event_validation"])
        for case in expected:
            self.assertEqual(MODULE.SOURCE_TESTS.count("adaptive_history::" + case), 1)

    def test_each_preparation_row_reaches_the_named_consumer(self) -> None:
        row: str
        expected: tuple[int, int, int]
        case: str
        prefix: str
        actual: dict[str, object]
        for row, expected in zip(ROWS[12:15], ((68, 68, 1), (130, 260, 4), (28, 28, 2)), strict=True):
            case = row.split("case=", 1)[1].split(" ", 1)[0]
            with self.subTest(case=case):
                for prefix in ("", "test " + case + " ... ", "test adaptive_history::" + case + " ... "):
                    actual = MODULE.package_counts(prefix + row + "\n")
                    self.assertEqual(actual["adaptive_profiles"], {case: dict(zip(
                        ("observations", "appends", "histories"), expected, strict=True))})
                    self.assertFalse(actual["adaptive_observation_complete"])
                    self.assertIsNone(actual["adaptive_observed_calls"])

    def test_missing_or_partial_preparation_rows_never_complete_the_package(self) -> None:
        row: str
        case: str
        missing: str
        partial: str
        actual: dict[str, object]
        text: str
        for row in ROWS[12:15]:
            case = row.split("case=", 1)[1].split(" ", 1)[0]
            missing = stream(tuple(item for item in ROWS if item != row))
            # A valid-shaped prefix remains observable without claiming completion.
            partial = stream().replace(row, row.rsplit("histories=", 1)[0] + "histories=1")
            if "histories=1" in row:
                partial = stream().replace(row, row.replace("appends=68", "appends=67"))
            with self.subTest(case=case):
                actual = MODULE.package_counts(missing)
                self.assertEqual(actual["adaptive_missing_cases"], [case])
                self.assertIsNone(actual["adaptive_observed_calls"])
                actual = MODULE.package_counts(partial)
                self.assertEqual(actual["adaptive_partial_cases"], [case])
                self.assertFalse(actual["adaptive_observation_complete"])
                self.assertIsNone(actual["adaptive_observed_calls"])
                for text in (missing, partial):
                    with self.assertRaises(MODULE.Incomplete):
                        MODULE.package_counts(text, require_complete=True)
        self.assertTrue(MODULE.package_counts(stream(), require_complete=True)["adaptive_observation_complete"])

    def test_preparation_multiplicity_is_case_owned_and_history_is_required(self) -> None:
        capacity: str
        healthy: dict[str, object]
        invalid: list[str]
        row: str
        observations: int
        appends: int
        prefix: str
        fields: str
        histories: str
        capacity = ROWS[13]
        healthy = MODULE.package_counts(capacity + "\n")
        self.assertEqual(healthy["adaptive_recorded_calls"]["adaptive_appends"], 260)
        invalid = [
            ROWS[12].replace("observations=68", "observations=69"),
            ROWS[12].replace("appends=68", "appends=69"),
            capacity.replace("appends=260", "appends=261"),
            capacity.replace("observations=130", "observations=129"),
        ]
        # Keep each doubled attempt below its own ceiling, isolating call order.
        for row, observations, appends in (
            (ROWS[4], 6, 12), (ROWS[5], 1, 2), (ROWS[6], 10, 20),
            (ROWS[7], 6, 12), (ROWS[8], 6, 12), (ROWS[9], 4, 8),
            (ROWS[10], 32, 64), (ROWS[11], 32, 64),
            (ROWS[12], 34, 68), (ROWS[14], 14, 28),
        ):
            prefix, fields = row.split(" observations=", 1)
            histories = fields.rsplit("histories=", 1)[1]
            invalid.append(prefix + f" observations={observations} appends={appends} histories={histories}")
        invalid.extend(row.rsplit("histories=", 1)[0] + "histories=0" for row in ROWS[12:15])
        for row in invalid:
            with self.subTest(row=row), self.assertRaises(MODULE.Incomplete):
                MODULE.package_counts(row + "\n")
        self.assertTrue(MODULE.package_counts(stream(), require_complete=True)["adaptive_observation_complete"])

    def test_preparation_markers_retain_exact_transport_grammar(self) -> None:
        row: str
        text: str
        for row in ROWS[12:15]:
            for text in (
                stream((row, row)), "test adaptive_history::foreign ... " + row + "\n",
                row, row + " extra=1\n", row.rsplit(" histories=", 1)[0] + "\n",
                row.replace("CORE_ADAPTIVE_HISTORY_PROFILE", "CORE_RETAINED_RUNS_PROFILE") + "\n",
            ):
                with self.subTest(text=text), self.assertRaises(MODULE.Incomplete):
                    MODULE.package_counts(text)
        self.assertTrue(MODULE.package_counts(stream(), require_complete=True)["adaptive_observation_complete"])

    def test_missing_and_partial_are_not_observed_zero_or_complete(self):
        empty = MODULE.package_counts("")
        self.assertIsNone(empty["adaptive_recorded_calls"])
        self.assertIsNone(empty["adaptive_observed_calls"])
        self.assertIsNone(empty["adaptive_recorded_source_work_upper"])
        self.assertFalse(empty["adaptive_observation_complete"])
        partial = MODULE.package_counts(ROWS[0].replace("points=37", "points=36") + "\n")
        self.assertIsNone(partial["adaptive_observed_calls"])
        # This retained-only prefix still reserves the 25 private appends.
        self.assertEqual(partial["adaptive_recorded_source_work_upper"]["adaptive_array_transfer_slots_upper"], 9600)
        self.assertEqual(partial["adaptive_partial_cases"], ["retained_prefix_preserves_second_round_information"])
        self.assertTrue(partial["adaptive_missing_cases"])
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(ROWS[0] + "\n", require_complete=True)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(stream((ROWS[0].replace("points=37", "points=36"),) + ROWS[1:]), require_complete=True)

    def test_native_prefix_must_identify_same_case(self):
        case = "retained_prefix_preserves_second_round_information"
        self.assertIn(case, MODULE.package_counts("test " + case + " ... " + ROWS[0] + "\n")["adaptive_profiles"])
        self.assertIn(case, MODULE.package_counts("test retained_runs::" + case + " ... " + ROWS[0] + "\n")["adaptive_profiles"])
        raw_name = "combination::lifecycle::counter_tests::lifecycle_raw_event_validation"
        self.assertIn("lifecycle_raw_event_validation", MODULE.package_counts("test " + raw_name + " ... " + ROWS[-1] + "\n")["adaptive_profiles"])
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts("test wrong_case ... " + ROWS[0] + "\n")

    def test_unknown_duplicate_wrong_marker_and_truncation_reject(self):
        for text in (
            ROWS[0].replace("case=retained_prefix_preserves_second_round_information", "case=unknown") + "\n",
            stream((ROWS[0], ROWS[0])),
            ROWS[0].replace("CORE_RETAINED_RUNS_PROFILE", "CORE_ADAPTIVE_HISTORY_PROFILE") + "\n",
            ROWS[0],
            ROWS[0] + "\n" + "CORE_RETAINED_RUNS_PROFILE nonsense\n",
        ):
            with self.subTest(text=text), self.assertRaises(MODULE.Incomplete):
                MODULE.package_counts(text)

    def test_malformed_extra_fields_zero_and_overflow_reject(self):
        for text in (
            ROWS[0] + " extra=1\n",
            ROWS[0].replace("points=37", "points=037") + "\n",
            ROWS[0].replace("points=37 inputs=3 selections=3", "points=0 inputs=0 selections=0") + "\n",
            ROWS[0].replace("points=37", "points=18446744073709551616") + "\n",
            ROWS[0].replace("points=37", "points=38") + "\n",
            ROWS[0].replace("inputs=3", "inputs=0") + "\n",
            ROWS[4].replace("observations=13", "observations=12") + "\n",
            ROWS[4].replace("histories=1", "histories=0") + "\n",
        ):
            with self.subTest(text=text), self.assertRaises(MODULE.Incomplete):
                MODULE.package_counts(text)

    def test_source_work_rejects_unowned_or_malformed_vectors(self):
        calls = MODULE.package_counts(stream(), require_complete=True)["adaptive_observed_calls"]
        for bad in ({}, {**calls, "extra": 1}, {**calls, "adaptive_appends": True},
                    {**calls, "adaptive_observations": 427}, {**calls, "adaptive_appends": 557},
                    {**calls, "retained_points": -1}):
            with self.subTest(bad=bad), self.assertRaises(MODULE.Incomplete):
                MODULE.source_work(bad)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(stream(), require_complete=1)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(b"not text")

    def test_event_fixture_is_charged_once_and_not_as_fit(self):
        event = MODULE.package_counts(ROWS[-1] + "\n")["adaptive_recorded_source_work_upper"]
        self.assertEqual(event["raw_lifecycle_validations_upper"], 8)
        self.assertEqual(event["raw_event_fixture_entries_upper"], 1)
        self.assertEqual(event["raw_event_update_constructions_upper"], 9)
        self.assertEqual(event["raw_event_state_equalities_upper"], 8)
        # The independently reserved private guard setup contributes 25 appends;
        # the event fixture itself creates no history, normalization or fit.
        self.assertEqual(event["charged_fit_work_upper"], 1550)
        no_event = MODULE.package_counts(ROWS[-2] + "\n")["adaptive_recorded_source_work_upper"]
        self.assertEqual(no_event["raw_event_fixture_entries_upper"], 0)
        self.assertEqual(no_event["raw_event_update_constructions_upper"], 0)

    def test_caught_event_zero_is_partial_and_reserves_reached_fixture(self):
        healthy = MODULE.package_counts(stream(), require_complete=True)
        self.assertEqual(healthy["adaptive_observed_calls"]["raw_event_validations"], 8)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(RAW_EVENT_ZERO)
        token = MODULE.caught_raw_event_zero_prefix(RAW_EVENT_ZERO)
        self.assertIsNotNone(token)
        observed = MODULE.package_counts(RAW_EVENT_ZERO, event_zero_prefix=token)
        self.assertEqual(observed["adaptive_recorded_calls"]["raw_event_validations"], 0)
        self.assertIsNone(observed["adaptive_observed_calls"])
        self.assertFalse(observed["adaptive_observation_complete"])
        self.assertEqual(observed["adaptive_partial_cases"], ["lifecycle_raw_event_validation"])
        work = observed["adaptive_recorded_source_work_upper"]
        self.assertEqual(work["raw_lifecycle_validations_upper"], 0)
        self.assertEqual(work["raw_event_fixture_entries_upper"], 1)
        self.assertEqual(work["raw_event_update_constructions_upper"], 9)
        self.assertEqual(work["raw_event_state_equalities_upper"], 8)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(RAW_EVENT_ZERO, require_complete=True, event_zero_prefix=token)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.source_work(observed["adaptive_recorded_calls"], event_fixture_reached=1)

    def test_caught_event_zero_requires_exact_unchanged_failed_context(self):
        token = MODULE.caught_raw_event_zero_prefix(RAW_EVENT_ZERO)
        self.assertIsNotNone(token)
        for bad_token in (True, MODULE.CaughtRawEventZeroPrefix("0" * 64)):
            with self.subTest(token=bad_token), self.assertRaises(MODULE.Incomplete):
                MODULE.package_counts(RAW_EVENT_ZERO, event_zero_prefix=bad_token)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(RAW_EVENT_ZERO + "changed\n", event_zero_prefix=token)
        for bad in (
            RAW_EVENT_ZERO.replace("\nFAILED\n", "\nok\n", 1),
            RAW_EVENT_ZERO.replace("Error: FixtureCombinationLifecycleError { .. }", "Error: other"),
            RAW_EVENT_ZERO.replace("---- " + RAW_EVENT_TEST, "---- other"),
            RAW_EVENT_ZERO.replace("    " + RAW_EVENT_TEST + "\n", "    other\n"),
            RAW_EVENT_ZERO.replace("1 failed;", "2 failed;"),
            RAW_EVENT_ZERO.replace("validations=0", "validations=9"),
            RAW_EVENT_ZERO.replace("validations=0\n", "validations=0 extra=0\n"),
            RAW_EVENT_ZERO + RAW_EVENT_ZERO,
            RAW_EVENT_ZERO.rstrip("\n"),
        ):
            with self.subTest(bad=bad[:120]):
                context = MODULE.caught_raw_event_zero_prefix(bad)
                self.assertIsNone(context)
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.package_counts(bad, event_zero_prefix=token)
        other_zero = ROWS[0].replace("points=37 inputs=3 selections=3", "points=0 inputs=0 selections=0")
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(RAW_EVENT_ZERO + other_zero + "\n", event_zero_prefix=
                                  MODULE.caught_raw_event_zero_prefix(RAW_EVENT_ZERO + other_zero + "\n"))

    def test_caught_event_zero_accepts_only_two_observed_block_separators(self):
        error = "Error: FixtureCombinationLifecycleError { .. }"
        for newline_count in (2, 3):
            for newline in ("\n", "\r\n"):
                text = RAW_EVENT_ZERO.replace(error + "\n\n", error + "\n" * newline_count)
                text = text.replace("\n", newline)
                with self.subTest(newline_count=newline_count, newline=repr(newline)):
                    token = MODULE.caught_raw_event_zero_prefix(text)
                    self.assertIsNotNone(token)
                    observed = MODULE.package_counts(text, event_zero_prefix=token)
                    self.assertEqual(observed["adaptive_recorded_calls"]["raw_event_validations"], 0)
                    self.assertEqual(observed["adaptive_recorded_source_work_upper"]
                                     ["raw_event_fixture_entries_upper"], 1)
                    self.assertFalse(observed["adaptive_observation_complete"])
                    with self.assertRaises(MODULE.Incomplete):
                        MODULE.package_counts(text, require_complete=True, event_zero_prefix=token)
        for newline_count in (1, 4):
            text = RAW_EVENT_ZERO.replace(error + "\n\n", error + "\n" * newline_count)
            with self.subTest(newline_count=newline_count):
                self.assertIsNone(MODULE.caught_raw_event_zero_prefix(text))
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.package_counts(text)


    def test_s157_direct_principal_setup_zero_is_partial_and_keeps_healthy_neighbor(self):
        """A direct parameter error precedes the lifecycle error wrapper."""
        healthy = MODULE.package_counts(COMPLETE_PROFILE, require_complete=True)
        self.assertEqual(healthy['adaptive_observed_calls']['raw_event_validations'], 8)
        self.assertEqual(MODULE.case_ceilings()['lifecycle_raw_event_validation'], (8,))
        for family in ('FixtureCombinationLifecycleError', 'FixturePrincipalError'):
            error = 'Error: ' + family + ' { .. }'
            base = RAW_EVENT_ZERO.replace('Error: FixtureCombinationLifecycleError { .. }', error)
            for separators in (2, 3):
                for newline in ('\n', '\r\n'):
                    text = base.replace(error + '\n\n', error + '\n' * separators)
                    text = text.replace('\n', newline)
                    with self.subTest(family=family, separators=separators, newline=repr(newline)):
                        token = MODULE.caught_raw_event_zero_prefix(text)
                        self.assertIsNotNone(token)
                        observed = MODULE.package_counts(text, event_zero_prefix=token)
                        self.assertEqual(observed['adaptive_recorded_calls']['raw_event_validations'], 0)
                        self.assertEqual(observed['adaptive_profiles']['lifecycle_raw_event_validation'],
                                         {'validations': 0})
                        self.assertIsNone(observed['adaptive_observed_calls'])
                        self.assertFalse(observed['adaptive_observation_complete'])
                        self.assertEqual(observed['adaptive_partial_cases'], ['lifecycle_raw_event_validation'])
                        with self.assertRaises(MODULE.Incomplete):
                            MODULE.package_counts(text, require_complete=True, event_zero_prefix=token)

    def test_s157_principal_zero_requires_exact_failed_block_footer_and_bound_digest(self):
        text = RAW_EVENT_ZERO.replace('FixtureCombinationLifecycleError', 'FixturePrincipalError')
        token = MODULE.caught_raw_event_zero_prefix(text)
        self.assertIsNotNone(token)
        for bad in (
            text.replace('FixturePrincipalError', 'FixtureAlienError'),
            text.replace('Error: FixturePrincipalError { .. }', 'Error: other'),
            text.replace('\nFAILED\n', '\nok\n', 1),
            text.replace('---- ' + RAW_EVENT_TEST, '---- other'),
            text.replace('    ' + RAW_EVENT_TEST + '\n', '    other\n'),
            text.replace('1 failed;', '2 failed;'),
            text.replace('validations=0', 'validations=9'),
            text.replace('validations=0\n', 'validations=0 extra=0\n'),
            text + text,
            text.rstrip('\n'),
        ):
            with self.subTest(bad=bad[:160]):
                self.assertIsNone(MODULE.caught_raw_event_zero_prefix(bad))
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.package_counts(bad, event_zero_prefix=token)
        for bad_token in (None, True, MODULE.CaughtRawEventZeroPrefix('0' * 64)):
            with self.subTest(token=bad_token), self.assertRaises(MODULE.Incomplete):
                MODULE.package_counts(text, event_zero_prefix=bad_token)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(text + 'changed\n', event_zero_prefix=token)

    def test_s157_principal_zero_preserves_source_upper_without_inventing_work(self):
        text = RAW_EVENT_ZERO.replace('FixtureCombinationLifecycleError', 'FixturePrincipalError')
        token = MODULE.caught_raw_event_zero_prefix(text)
        self.assertIsNotNone(token)
        observed = MODULE.package_counts(text, event_zero_prefix=token)
        work = observed['adaptive_recorded_source_work_upper']
        no_event = MODULE.source_work(observed['adaptive_recorded_calls'], include_raw_minimum=True)
        self.assertEqual(work['raw_lifecycle_validations_upper'], 0)
        self.assertEqual(work['raw_event_fixture_entries_upper'], 1)
        self.assertEqual(no_event['raw_event_fixture_entries_upper'], 0)
        for key in ('charged_fit_work_upper', 'point_admissions_upper'):
            self.assertEqual(work[key], no_event[key])
        other_zero = ROWS[0].replace('points=37 inputs=3 selections=3', 'points=0 inputs=0 selections=0')
        mixed = text + other_zero + '\n'
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(mixed, event_zero_prefix=MODULE.caught_raw_event_zero_prefix(mixed))

    def test_doctest_and_source_bound_external_consumer(self):
        doc = MODULE.literal_doctest_reservation()
        self.assertEqual(doc["adaptive_history_constructions_upper"], 1)
        self.assertEqual(doc["adaptive_minimum_validations_upper"], 1)
        self.assertEqual(doc["adaptive_minimum_predicates_upper"], 2)
        self.assertEqual(doc["adaptive_history_getter_requests_upper"], 3)
        self.assertEqual(doc["charged_fit_work_upper"], 0)
        legal = MODULE.external_legal_reservation()
        self.assertEqual(legal["adaptive.call.retained_selections"], 2)
        self.assertEqual(legal["adaptive.call.external_normalizations"], 1)
        self.assertEqual(legal["adaptive.call.adaptive_appends"], 3)
        self.assertEqual(legal["adaptive.work.adaptive_array_transfer_slots_upper"], 1152)
        self.assertEqual(legal["adaptive.work.adaptive_private_array_transfer_slots_upper"], 0)
        self.assertEqual(legal["adaptive.work.adaptive_minimum_validations_upper"], 1)
        self.assertEqual(legal["adaptive.work.raw_event_fixture_entries_upper"], 0)
        self.assertEqual(legal["adaptive.work.adaptive_private_prefix_calls_upper"], 0)
        self.assertEqual(legal["adaptive.work.adaptive_private_append_calls_upper"], 0)
        self.assertEqual(legal["adaptive.work.adaptive_error_display_requests_upper"], 0)
        self.assertEqual(legal["adaptive.work.charged_fit_work_upper"], 310)
        self.assertEqual(legal["adaptive.work.point_admissions_upper"], 10641)
        self.assertEqual(set(legal), set(MODULE.full_package_reservation()))
        self.assertEqual(MODULE.EXTERNAL_LEGAL_SOURCE_SHA256,
                         "e33303f800c2358de41beb526958c98978c4e30f89408878ca32406761d32998")

    def test_external_normalizer_is_disjoint_from_package_guards(self):
        calls = dict.fromkeys(MODULE.FIELDS, 0)
        calls.update(retained_selections=2, adaptive_observations=3,
                     adaptive_appends=3, adaptive_histories=1, external_normalizations=1)
        work = MODULE.source_work(calls)
        self.assertEqual(work["adaptive_normalizations_upper"], 4)
        self.assertEqual(work["selector_entries_upper"], 5)
        self.assertEqual(work["charged_fit_work_upper"], 310)
        self.assertEqual(work["point_admissions_upper"], 10641)
        self.assertEqual(work["adaptive_minimum_validations_upper"], 1)
        self.assertEqual(work["raw_event_fixture_entries_upper"], 0)

    def test_output_size_and_mixed_marker_guards(self):
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts("x" * (MODULE.MAX_OUTPUT_CHARACTERS + 1))
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(ROWS[0] + " CORE_ADAPTIVE_HISTORY_PROFILE\n")
        with self.assertRaises(MODULE.Incomplete):
            MODULE.package_counts(ROWS[0] + "x" * MODULE.MAX_MARKER_CHARACTERS + "\n")
