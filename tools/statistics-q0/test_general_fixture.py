"""Independent source-prepared Q-S03 controls; root admits execution separately.

Original Q0 generator/oracle are imported only by these tests and remain intact.
All SQLite instances are disposable, owned, in-memory fixtures. No performance,
durability, production lineage, native storage or clock authority is claimed.
"""

from __future__ import annotations

from fractions import Fraction
import math
import sqlite3
import struct
import unittest
from unittest.mock import MagicMock, patch

import fixture as original
import general_fixture as producer
import general_moments as numeric
import oracle
import sql_fixture as adapter
import typed_fixture as boundary


_HISTORY: bytes = b"h" * 16
_PATH: tuple[object, ...] = (1, 4, b"\x7f\x00\x00\x01", 123, 1)
_EXACT: int = 9_007_199_254_740_993
_I64_MAX: int = (1 << 63) - 1


def _seeds(source: int = 1) -> tuple[tuple[object, ...], tuple[object, ...], tuple[object, ...]]:
    snapshot: tuple[object, ...] = (
        _HISTORY, source, "fixture", f"source-{source}", "endpoint", b"d" * 32, "label",
    )
    coverage: tuple[object, ...] = (
        _HISTORY, 1, source, 1, 1, b"n" * 16, _PATH, b"p" * 32, b"c" * 16, b"f" * 32,
    )
    transport: tuple[object, ...] = coverage[:1] + (2, source, 2) + coverage[4:]
    return snapshot, coverage, transport


def _bucket(identifier: int, version: tuple[int, int] = (1, 1)) -> tuple[object, ...]:
    return (_HISTORY, identifier, b"p" * 16, 1, identifier, identifier,
            100 * identifier, 100 * identifier + 100, None, 2, identifier, version)


def _owner(source: int = 1, profile: boundary._Profile = boundary._GENERAL_PROFILE) -> adapter._Fixture:
    snapshot: tuple[object, ...]
    coverage: tuple[object, ...]
    transport: tuple[object, ...]
    snapshot, coverage, transport = _seeds(source)
    identifier: int
    return adapter._Fixture(_HISTORY, snapshot, coverage, transport,
                            tuple(_bucket(identifier, profile.schema) for identifier in (1, 2, 3)),
                            profile=profile)


def _facts(values: tuple[int | None, ...], context: boundary._Context,
           first: int = 1) -> tuple[producer._Fact, ...]:
    index: int
    value: int | None
    return tuple(producer._fact((first + index).to_bytes(16, "big"), context,
                                value, 2 if value is None else None)
                 for index, value in enumerate(values))


def _bits(value: float | None) -> bytes:
    if type(value) is not float:
        raise AssertionError("expected-real-field")
    return struct.pack(">d", value)


class GeneralRttFixtureControls(unittest.TestCase):
    def _observe(self, owner: adapter._Fixture, bucket: int,
                 facts: tuple[producer._Fact, ...]) -> adapter._FamilyView:
        row: tuple[object, ...]
        absences: tuple[tuple[int, int], ...]
        row, absences = producer._population(bucket, owner._coverage, owner._transport, facts)
        owner.write_family(bucket, row, absences)
        view: adapter._FamilyView = owner.read_page(_HISTORY, 2, bucket - 1, 1)[0]
        fact: producer._Fact
        values: tuple[int, ...] = tuple(fact.rtt_ns for fact in facts if fact.rtt_ns is not None)
        count: int
        mean: Fraction | None
        m2: Fraction | None
        variance: Fraction | None
        count, mean, m2, variance = oracle.exact_moments(values)
        summary: boundary._Advisory = view.summary
        self.assertEqual((summary.schema, summary.representation_revision, summary.evaluator), ((1, 1), 2, 1))
        self.assertEqual((summary.population, summary.valid), (len(facts), count))
        self.assertEqual(view.absences, absences)
        self.assertEqual(summary.age, "unknown")
        self.assertEqual((summary.truth, summary.original_identity_proof, summary.authentication,
                          summary.eligibility, summary.clock_authority), ("unavailable",) * 5)
        self.assertIsNone(summary.original_observation_ns)
        if count == 0:
            self.assertEqual(summary.status, "no-valid-values")
            self.assertEqual((summary.min_ns, summary.max_ns, summary.anchor_ns,
                              summary.mean_delta_ns, summary.m2_ns2), (None,) * 5)
            self.assertIsNone(summary.mean_codec_abs_error_ns)
            self.assertIsNone(summary.m2_codec_abs_error_ns2)
        else:
            self.assertIsNotNone(mean)
            self.assertIsNotNone(m2)
            anchor: int = min(values)
            delta: Fraction = mean - anchor
            self.assertEqual(summary.status, "available")
            self.assertEqual((summary.min_ns, summary.max_ns, summary.anchor_ns), (anchor, max(values), anchor))
            self.assertEqual(_bits(summary.mean_delta_ns), _bits(float(delta)))
            self.assertEqual(_bits(summary.m2_ns2), _bits(float(m2)))
            self.assertEqual(summary.mean_codec_abs_error_ns, Fraction(1, 1 << 43))
            self.assertEqual(summary.m2_codec_abs_error_ns2, Fraction(1, 1 << 27))
            self.assertLessEqual(abs(Fraction.from_float(summary.mean_delta_ns) - delta), Fraction(1, 1 << 43))
            self.assertLessEqual(abs(Fraction.from_float(summary.m2_ns2) - m2), Fraction(1, 1 << 27))
            self.assertEqual(owner._connection.execute(
                "SELECT typeof(anchor_ns),typeof(mean_delta_ns),typeof(m2_ns2) FROM metric_summary WHERE bucket_id=?",
                (bucket,)).fetchone(), ("integer", "real", "real"))
            # A second actual SQL read retains the canonical bits, without arithmetic.
            again: boundary._Advisory = owner.read_page(_HISTORY, 2, bucket - 1, 1)[0].summary
            self.assertEqual((_bits(again.mean_delta_ns), _bits(again.m2_ns2)),
                             (_bits(summary.mean_delta_ns), _bits(summary.m2_ns2)))
        return view

    def test_empty_singleton_equal_general_and_every_supported_count(self) -> None:
        count: int
        index: int
        owner: adapter._Fixture
        for count in range(185):
            with _owner() as owner:
                values: tuple[int, ...] = tuple(_EXACT + (index * 37 % 1650) for index in range(count))
                self._observe(owner, 1, _facts(values, owner._transport))
        with _owner() as owner:
            view: adapter._FamilyView = self._observe(owner, 1, _facts((_I64_MAX,) * 184, owner._transport))
            self.assertEqual((_bits(view.summary.mean_delta_ns), _bits(view.summary.m2_ns2)), (b"\0" * 8,) * 2)
            self._observe(owner, 2, _facts((None, None), owner._transport))
            reason: int
            all_reasons: tuple[producer._Fact, ...] = tuple(
                producer._fact(reason.to_bytes(16, "big"), owner._transport, None, reason)
                for reason in range(1, 8))
            absent: adapter._FamilyView = self._observe(owner, 3, all_reasons)
            self.assertEqual(absent.absences, tuple((reason, 1) for reason in range(1, 8)))

    def test_literal_cancellation_integer_endpoints_and_codec_tie_parities(self) -> None:
        owner: adapter._Fixture
        with _owner() as owner:
            base: int = _I64_MAX - 1
            view: adapter._FamilyView = self._observe(owner, 1, _facts((base, base + 1, base + 1), owner._transport))
            # Independent literal 2/3 in both centered fields; converting the
            # absolute endpoints before subtracting loses these differences.
            self.assertEqual(_bits(view.summary.mean_delta_ns).hex(), "3fe5555555555555")
            self.assertEqual(_bits(view.summary.m2_ns2).hex(), "3fe5555555555555")
            literal: adapter._FamilyView = self._observe(owner, 2, _facts((48, 96), owner._transport))
            self.assertEqual((literal.summary.anchor_ns, literal.summary.mean_delta_ns, literal.summary.m2_ns2),
                             (48, 24.0, 1152.0))
        # The supported integer populations cannot themselves reach a binary64
        # halfway tie. These are direct rational-codec controls, not that claim.
        self.assertEqual(_bits(numeric._rounded(Fraction((1 << 53) + 1, 1 << 53))).hex(), "3ff0000000000000")
        self.assertEqual(_bits(numeric._rounded(Fraction((1 << 53) + 3, 1 << 53))).hex(), "3ff0000000000002")
        self.assertEqual(_bits(numeric._rounded(Fraction((1 << 54) - 1, 1 << 53))).hex(), "4000000000000000")

    def test_maximum_profile_and_full_original_q0_source_populations(self) -> None:
        owner: adapter._Fixture
        with _owner() as owner:
            values: tuple[int | None, ...] = (0,) * 92 + (1649,) * 92 + (None,) * 16
            view: adapter._FamilyView = self._observe(owner, 1, _facts(values, owner._transport))
            self.assertEqual((view.summary.valid, view.summary.mean_delta_ns, view.summary.m2_ns2),
                             (184, 824.5, 125_083_246.0))
            self.assertEqual(view.absences, ((2, 16),))
        source: int
        start: int
        stop: int
        bucket: int
        tick: int
        for source in range(16):
            for bucket, start, stop in ((1, 0, 100), (2, 100, 200), (3, 0, 200)):
                # Separate owners compare independent constructions; no claim
                # that overlapping half/whole summaries are disjoint cohorts.
                with _owner(source + 1) as owner:
                    facts: list[producer._Fact] = []
                    for tick in range(start, stop):
                        slot: int = tick * 16 + source
                        record: dict[str, object] = original.slot_record(slot)
                        self.assertEqual((record["slot"], record["source"], record["run"], record["context_label"],
                                          record["catalogue_revision"], record["evaluator_revision"]),
                                         (slot, source, "pilot-0", 0, 1, 1))
                        metric: dict[str, object] = record["rtt_ns"]
                        value: object = metric.get("ns")
                        # The original scheduled slot is the fact identity even
                        # when absent; this does not invent a measurement ID.
                        facts.append(producer._fact(slot.to_bytes(16, "big"), owner._transport,
                                                    value, 2 if value is None else None))
                    observed: adapter._FamilyView = self._observe(owner, bucket, tuple(facts))
                    self.assertEqual(observed.summary.valid, 184 if bucket == 3 else 92)
                    self.assertEqual(observed.summary.population, stop - start)
                    self.assertEqual(observed.absences, ((2, 16 if bucket == 3 else 8),))

    def test_original_fact_bound_identity_context_and_type_refusals(self) -> None:
        owner: adapter._Fixture
        with _owner() as owner:
            self._observe(owner, 1, _facts((48, 96), owner._transport))
            prior: tuple[adapter._FamilyView, ...] = owner.read_page(_HISTORY, 2, 0, 16)
            legal: tuple[producer._Fact, ...] = _facts((0, 1), owner._transport)
            foreign_raw: tuple[object, ...] = boundary._context_row(owner._transport)
            index: int
            replacement: object
            invalid: list[tuple[producer._Fact, ...]] = [
                _facts((0,) * 185, owner._transport),
                _facts((None,) * 201, owner._transport),
                _facts((0, 1650), owner._transport),
                (legal[0], legal[0]),
            ]
            for index, replacement in ((0, b"x" * 16), (1, 3), (2, 2), (5, b"x" * 16), (9, b"x" * 32)):
                context: boundary._Context = boundary._context(foreign_raw[:index] + (replacement,) + foreign_raw[index + 1:])
                invalid.append((producer._fact(b"x" * 16, context, 1, None),))
            facts: tuple[producer._Fact, ...]
            for facts in invalid:
                with self.assertRaises(ValueError):
                    row: tuple[object, ...]
                    absences: tuple[tuple[int, int], ...]
                    row, absences = producer._population(2, owner._coverage, owner._transport, facts)
                    owner.write_family(2, row, absences)
                self.assertEqual(owner.read_page(_HISTORY, 2, 0, 16), prior)
            value: object
            for value in (True, 1.0, "1", -1, 1 << 63, float("nan"), float("inf")):
                with self.assertRaises(ValueError):
                    producer._fact(b"v" * 16, owner._transport, value, None)
                forged: producer._Fact = producer._Fact(b"v" * 16, owner._transport, value, None)
                with self.assertRaises(ValueError):
                    producer._population(2, owner._coverage, owner._transport, (forged,))
            with self.assertRaises(ValueError):
                producer._population(2, owner._coverage, owner._transport, list(legal))
            self.assertEqual(owner.read_page(_HISTORY, 2, 0, 16), prior)

    def test_actual_write_and_transformed_read_numeric_refusals(self) -> None:
        owner: adapter._Fixture
        with _owner() as owner:
            facts: tuple[producer._Fact, ...] = _facts((_EXACT, _EXACT + 1, _EXACT + 1), owner._transport)
            row: tuple[object, ...]
            absences: tuple[tuple[int, int], ...]
            row, absences = producer._population(1, owner._coverage, owner._transport, facts)
            owner.write_family(1, row, absences)
            stored: tuple[object, ...] = owner._connection.execute(*boundary._query(_HISTORY, 2, 0, 1)).fetchone()
            count_neighbor: tuple[object, ...] = row[:4] + (185, 185) + (0, 0, 0, 0.0, 0.0, 2, 1)
            with self.assertRaises(ValueError):
                owner.write_family(2, count_neighbor[:1] + (2,) + count_neighbor[2:], ())
            with self.assertRaises(ValueError):
                boundary._read_row(count_neighbor + stored[13:], _HISTORY, 2, (), boundary._GENERAL_PROFILE)
            index: int
            replacement: object
            for index, replacement in (
                (4, True), (5, True), (6, float(_EXACT)), (7, _EXACT + 1650), (8, _EXACT + 1),
                (9, 0), (9, float("nan")), (9, float("inf")), (9, -0.0), (9, 0.0),
                (9, math.nextafter(2 / 3, math.inf)), (10, -1.0), (10, float("inf")),
                (10, float("nan")), (10, math.nextafter(2 / 3, math.inf)), (11, 1), (11, 3),
            ):
                malformed: tuple[object, ...] = row[:index] + (replacement,) + row[index + 1:]
                with self.assertRaises(ValueError):
                    owner.write_family(2, malformed[:1] + (2,) + malformed[2:], ())
                changed_read: tuple[object, ...] = malformed + stored[13:]
                with self.assertRaises(ValueError):
                    boundary._read_row(changed_read, _HISTORY, 2, (), boundary._GENERAL_PROFILE)
            owner._connection.execute("PRAGMA ignore_check_constraints=ON").close()
            value: float
            for value in (float("inf"), float("nan"), -1.0, math.nextafter(2 / 3, math.inf)):
                owner._connection.execute("UPDATE metric_summary SET m2_ns2=? WHERE bucket_id=1", (value,)).close()
                with self.assertRaises(ValueError):
                    owner.read_page(_HISTORY, 2, 0, 16)
                self.assertFalse(owner._connection.in_transaction)
            owner._connection.execute("UPDATE metric_summary SET m2_ns2=? WHERE bucket_id=1", (row[10],)).close()
            owner._connection.execute("PRAGMA ignore_check_constraints=OFF").close()
            self.assertEqual(len(owner.read_page(_HISTORY, 2, 0, 16)), 1)

    def test_canonical_but_impossible_numeric_shape_neighbors(self) -> None:
        owner: adapter._Fixture
        with _owner() as owner:
            # Both rows have canonical exact dyadic fields. The first violates
            # integer parity; the second violates the required extrema M2 floor.
            malformed: tuple[object, ...]
            for malformed in (
                (_HISTORY, 2, 1, 2, 4, 4, 0, 2, 0, 1.0, 3.0, 2, 1),
                (_HISTORY, 2, 1, 2, 4, 4, 0, 3, 0, 1.5, 1.0, 2, 1),
            ):
                with self.assertRaises(ValueError):
                    owner.write_family(2, malformed, ())
            self.assertEqual(owner.read_page(_HISTORY, 2, 0, 16), ())
            self._observe(owner, 1, _facts((0, 1, 1, 2), owner._transport))

    def test_unknown_cross_profile_and_legacy_semantics(self) -> None:
        schema: object
        revision: object
        evaluator: object
        for schema, revision, evaluator in (((1, 0), 2, 1), ((1, 1), 1, 1), ((1, 2), 2, 1),
                                             ((1, 1), 2, 2), ((True, 1), 2, 1), ((1, 1), True, 1)):
            with self.assertRaises(ValueError):
                boundary._profile(schema, revision, evaluator)
        snapshot: tuple[object, ...]
        coverage: tuple[object, ...]
        transport: tuple[object, ...]
        snapshot, coverage, transport = _seeds()
        connect: MagicMock
        with patch.object(adapter.sqlite3, "connect", side_effect=AssertionError("profile-reached-connect")) as connect:
            with self.assertRaises(ValueError):
                adapter._Fixture(_HISTORY, snapshot, coverage, transport, (_bucket(1),),
                                 profile=boundary._Profile((1, 1), 1, 1))
            connect.assert_not_called()
        owner: adapter._Fixture
        with _owner(profile=boundary._LEGACY_PROFILE) as owner:
            one: tuple[object, ...] = (_HISTORY, 1, 1, 2, 1, 1, _EXACT, _EXACT, _EXACT, 0.0, 0.0, 1, 1)
            owner.write_family(1, one, ())
            summary: boundary._Advisory = owner.read_page(_HISTORY, 2, 0, 1)[0].summary
            self.assertEqual((summary.schema, summary.representation_revision, summary.anchor_ns), ((1, 0), 1, _EXACT))
            self.assertIsNone(summary.mean_codec_abs_error_ns)
            with self.assertRaises(ValueError):
                # The producer returns revision2; the legacy SQL owner refuses it.
                row: tuple[object, ...]
                absences: tuple[tuple[int, int], ...]
                row, absences = producer._population(2, owner._coverage, owner._transport, _facts((48, 96), owner._transport))
                owner.write_family(2, row, absences)
            unavailable: tuple[object, ...] = (_HISTORY, 2, 1, 2, 2, 2) + (None,) * 5 + (1, 2)
            owner.write_family(2, unavailable, ())
            self.assertEqual(owner.read_page(_HISTORY, 2, 1, 1)[0].summary.unavailability_reason,
                             "moments-profile-unqualified")
        with _owner() as owner:
            unavailable = (_HISTORY, 1, 1, 2, 187, 185) + (None,) * 5 + (2, 2)
            owner.write_family(1, unavailable, ((2, 2),))
            summary = owner.read_page(_HISTORY, 2, 0, 1)[0].summary
            self.assertEqual((summary.status, summary.population, summary.valid), ("unavailable", 187, 185))
            self.assertIsNone(summary.mean_codec_abs_error_ns)
            self.assertIsNone(summary.m2_codec_abs_error_ns2)

    def test_seed_profile_substitutions_on_empty_read_and_atomic_write(self) -> None:
        owner: adapter._Fixture
        with _owner() as owner:
            row: tuple[object, ...]
            absences: tuple[tuple[int, int], ...]
            row, absences = producer._population(1, owner._coverage, owner._transport, _facts((48, 96), owner._transport))
            changed: str
            restored: str
            for changed, restored in (
                ("UPDATE q_meta SET schema_minor=0", "UPDATE q_meta SET schema_minor=1"),
                ("UPDATE source_snapshot SET label='substituted'", "UPDATE source_snapshot SET label='label'"),
                ("UPDATE aggregate_context SET evaluator_revision=2", "UPDATE aggregate_context SET evaluator_revision=1"),
                ("UPDATE quality_bucket SET last_observation_ns=999", "UPDATE quality_bucket SET last_observation_ns=NULL"),
            ):
                owner._connection.execute("PRAGMA ignore_check_constraints=ON").close()
                owner._connection.execute(changed).close()
                with self.assertRaises(ValueError):
                    owner.read_page(_HISTORY, 2, 0, 16)
                with self.assertRaises(ValueError):
                    owner.write_family(1, row, absences)
                self.assertFalse(owner._connection.in_transaction)
                self.assertEqual(owner._connection.execute("SELECT count(*) FROM metric_summary").fetchone(), (0,))
                owner._connection.execute(restored).close()
                owner._connection.execute("PRAGMA ignore_check_constraints=OFF").close()
                self.assertEqual(owner.read_page(_HISTORY, 2, 0, 16), ())
            self._observe(owner, 1, _facts((48, 96), owner._transport))
            prior: tuple[adapter._FamilyView, ...] = owner.read_page(_HISTORY, 2, 0, 16)
            owner._connection.execute("UPDATE source_snapshot SET label='substituted'").close()
            with self.assertRaises(ValueError):
                owner.write_family(2, row[:1] + (2,) + row[2:], ())
            owner._connection.execute("UPDATE source_snapshot SET label='label'").close()
            self.assertEqual(owner.read_page(_HISTORY, 2, 0, 16), prior)

    def test_general_late_sql_failure_preserves_previous_family_and_absences(self) -> None:
        owner: adapter._Fixture
        with _owner() as owner:
            self._observe(owner, 1, _facts((48, 96, None), owner._transport))
            prior: tuple[adapter._FamilyView, ...] = owner.read_page(_HISTORY, 2, 0, 16)
            owner._connection.execute("""CREATE TEMP TRIGGER general_late_child
BEFORE INSERT ON metric_absence_count WHEN NEW.bucket_id=2 AND NEW.reason=3
BEGIN SELECT CASE WHEN
    (SELECT count(*) FROM metric_summary WHERE bucket_id=2)=1
    AND (SELECT count(*) FROM metric_absence_count WHERE bucket_id=2 AND reason=2)=1
    THEN RAISE(ABORT,'general-late-child') ELSE RAISE(ABORT,'general-missing-prior-write') END; END""").close()
            facts: tuple[producer._Fact, ...] = _facts((48, 96, None), owner._transport) + (
                producer._fact(b"z" * 16, owner._transport, None, 3),)
            row: tuple[object, ...]
            absences: tuple[tuple[int, int], ...]
            row, absences = producer._population(2, owner._coverage, owner._transport, facts)
            with self.assertRaisesRegex(sqlite3.IntegrityError, "general-late-child"):
                owner.write_family(2, row, absences)
            self.assertFalse(owner._connection.in_transaction)
            self.assertEqual(owner._connection.execute("SELECT count(*) FROM metric_summary WHERE bucket_id=2").fetchone(), (0,))
            self.assertEqual(owner._connection.execute("SELECT count(*) FROM metric_absence_count WHERE bucket_id=2").fetchone(), (0,))
            self.assertEqual(owner.read_page(_HISTORY, 2, 0, 16), prior)
            owner._connection.execute("DROP TRIGGER general_late_child").close()
            owner.write_family(2, row, absences)
            self.assertEqual(owner.read_page(_HISTORY, 2, 1, 1)[0].absences, ((2, 1), (3, 1)))


if __name__ == "__main__":
    unittest.main()
