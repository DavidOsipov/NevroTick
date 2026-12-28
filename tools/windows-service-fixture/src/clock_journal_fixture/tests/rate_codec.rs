// SPDX-License-Identifier: GPL-2.0-only
//! Exact rate records across the bounded file, owner and simulated actuator.

use windows_platform::clock_journal::{
    ActiveRateSpan, MonotonicRateSpan, OperationId, RateDelivery, RateInterval, ValidationError,
};

use super::super::support::check_rate_trace;
use super::{
    BackendPlan, ClockOperation, CurrentGuard, Execution, FILE_BYTES, FenceReason, InstallationId,
    JournalOwner, JournalRecord, KnownOutcome, Lab, LabFile, LockedFileBytes, NoEffectReason,
    OperationError, ReadFailure, SLOT_BYTES, SimulatedBackend, Slot, StoreError, TestError,
    WriteFault, assert_status, codec, current_guard, header, observed_effects, operation, owner,
    raw_slot, replace_slot,
};

/// The same ledger entry before movement, after early stop and after full time.
/// These literals are independent of the writer. Requested +1/2 and +1/8,
/// observed +1/4 and negative zero. Both endpoints are in nanoseconds.
const RESERVATION: &str = r#"{"schema_version":4,"kind":1,"operation_id":81,"installation_id":41,"ownership_epoch":7,"policy_epoch":11,"clock_epoch":13,"outcome":0,"a0":7,"m0":19,"a1":1007,"m1":2020,"rate":4602678819172646912,"base":4593671619917905920}"#;
/// Early cancellation after 800 active ns and 2,000 elapsed ns.
const CANCELLED: &str = r#"{"schema_version":4,"kind":2,"operation_id":81,"installation_id":41,"ownership_epoch":7,"policy_epoch":11,"clock_epoch":13,"outcome":8,"a0":7,"m0":19,"a1":1007,"m1":2020,"rate":4602678819172646912,"base":4593671619917905920,"a_end":807,"m_end":2019,"actual":4598175219545276416,"stable":9223372036854775808}"#;
/// Full active interval with the same observed elapsed end.
const COMPLETED: &str = r#"{"schema_version":4,"kind":2,"operation_id":81,"installation_id":41,"ownership_epoch":7,"policy_epoch":11,"clock_epoch":13,"outcome":7,"a0":7,"m0":19,"a1":1007,"m1":2020,"rate":4602678819172646912,"base":4593671619917905920,"a_end":1007,"m_end":2019,"actual":4598175219545276416,"stable":9223372036854775808}"#;

/// Keep unexpected fixture admission errors distinct from refusals under test.
/// # Errors
/// Return `Construction` if the checked positive input was rejected.
fn checked<T>(result: Result<T, ValidationError>) -> Result<T, TestError> {
    result.map_err(|_: ValidationError| TestError::Construction)
}

/// Bind the exact request common to the wire and actuator cases.
/// # Errors
/// Propagate a rejected clock, guard, rate or operation.
fn request() -> Result<ClockOperation, TestError> {
    numbered_request(81)
}

/// Bind the original request terms to a new operation number.
/// # Errors
/// Propagate invalid identity, guard or clock terms.
fn numbered_request(id: u64) -> Result<ClockOperation, TestError> {
    let interval: RateInterval = checked(RateInterval::new(
        checked(ActiveRateSpan::new(7, 1007))?,
        checked(MonotonicRateSpan::new(19, 2020))?,
        0.5,
        0.125,
    ))?;
    checked(ClockOperation::rate(
        checked(OperationId::new(id))?,
        current_guard()?,
        interval,
    ))
}

/// A different ordinal cannot renew elapsed starts, even on a newly scripted
/// backend. Replaying the original must still return the original delivery.
/// # Errors
/// Propagate checked construction, replay, observation and cleanup failures.
/// # Panics
/// Panic on a second admission, lost replay or changed accounting.
#[test]
fn spent_rate_starts_are_not_reissued_under_a_fresh_id() -> Result<(), TestError> {
    let first: ClockOperation = request()?;
    let second: ClockOperation = numbered_request(82)?;
    let actual: RateInterval = observed(
        checked(ActiveRateSpan::new(7, 807))?,
        checked(MonotonicRateSpan::new(19, 2019))?,
    )?;
    let result: KnownOutcome = KnownOutcome::Rate(checked(RateDelivery::new(first, actual))?);
    let lab: Lab = Lab::new()?;
    let mut live: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::create_new(&lab.journal(), header(4)?)?,
        &lab.trace(),
        BackendPlan::Rate(actual),
    )?;
    assert_eq!(live.execute(first), Ok(Execution::Committed(result)));
    check_rate_trace(&lab.trace(), first.id(), actual)?;
    assert_eq!(live.execute(second), Err(OperationError::OverlappingRate));
    assert_status(live.status(), 5, 1, 2);
    assert_eq!(live.execute(first), Ok(Execution::Replayed(result)));
    drop(live);
    for _ in 0..2 {
        let mut reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
            LabFile::recover(&lab.journal())?,
            &lab.trace(),
            BackendPlan::Rate(actual),
        )?;
        assert_eq!(
            reopened.execute(second),
            Err(OperationError::OverlappingRate)
        );
        assert_eq!(reopened.replay(second), Ok(None));
        assert_eq!(reopened.execute(first), Ok(Execution::Replayed(result)));
        assert_status(reopened.status(), 5, 1, 2);
        assert_eq!(reopened.status().fence(), None);
        check_rate_trace(&lab.trace(), first.id(), actual)?;
    }
    lab.finish()
}

/// A stale reading is consumed too. A subsequent matching request needs
/// an independent new observation even when the first attempt did not act.
/// # Errors
/// Propagate checked construction, observation and cleanup failures.
/// # Panics
/// Panic if a spent reading moves the clock or if a fresh neighbor cannot act.
#[test]
fn one_declined_attempt_also_consumes_its_scripted_clocks() -> Result<(), TestError> {
    let first: ClockOperation = request()?;
    let actual: RateInterval = observed(
        checked(ActiveRateSpan::new(8, 807))?,
        checked(MonotonicRateSpan::new(19, 2019))?,
    )?;
    let lab: Lab = Lab::new()?;
    let mut live: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::create_new(&lab.journal(), header(4)?)?,
        &lab.trace(),
        BackendPlan::Rate(actual),
    )?;
    let refusal: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
    assert_eq!(live.execute(first), Ok(Execution::Committed(refusal)));
    let second: ClockOperation = checked(ClockOperation::rate(
        checked(OperationId::new(82))?,
        current_guard()?,
        actual,
    ))?;
    assert_eq!(live.execute(second), Ok(Execution::Committed(refusal)));
    assert_eq!(observed_effects(&lab.trace())?, []);
    assert_status(live.status(), 7, 2, 4);
    drop(live);
    let third: ClockOperation = checked(ClockOperation::rate(
        checked(OperationId::new(83))?,
        current_guard()?,
        actual,
    ))?;
    let mut fresh: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::recover(&lab.journal())?,
        &lab.trace(),
        BackendPlan::Rate(actual),
    )?;
    assert_eq!(
        fresh.execute(third),
        Ok(Execution::Committed(KnownOutcome::Rate(checked(
            RateDelivery::new(third, actual)
        )?)))
    );
    check_rate_trace(&lab.trace(), third.id(), actual)?;
    assert_status(fresh.status(), 9, 3, 6);
    drop(fresh);
    lab.finish()
}

/// Independent observed clocks and movement for the script.
/// # Errors
/// Return `Construction` for any invalid observation.
fn observed(
    active: ActiveRateSpan,
    monotonic: MonotonicRateSpan,
) -> Result<RateInterval, TestError> {
    checked(RateInterval::new(active, monotonic, 0.25, -0.0))
}

/// Verify both directions against independent wire bytes, including zero padding.
/// # Errors
/// Propagate framing or encoding failure.
/// # Panics
/// Panic on any disagreement in bytes, decoded values or spare storage.
fn literal(record: JournalRecord, text: &str) -> Result<(), TestError> {
    let slot: [u8; SLOT_BYTES] = raw_slot(text.as_bytes())?;
    let written: Slot = codec::encode_record(record).map_err(|_| TestError::Construction)?;
    assert_eq!(written.bytes(), &slot);
    assert_eq!(codec::decode_record(&slot), Ok(record));
    Ok(())
}

/// Pin every valid kind and outcome without sharing the encoder's numbering.
/// # Errors
/// Propagate rejected positive inputs or wire construction.
/// # Panics
/// Panic if any expected slot fails to match.
#[test]
fn reservation_and_every_terminal_shape_have_exact_wire_values() -> Result<(), TestError> {
    let operation: ClockOperation = request()?;
    literal(JournalRecord::Reserved(operation), RESERVATION)?;
    for (end, text) in [(807, CANCELLED), (1007, COMPLETED)] {
        let actual: RateInterval = observed(
            checked(ActiveRateSpan::new(7, end))?,
            checked(MonotonicRateSpan::new(19, 2019))?,
        )?;
        let report: RateDelivery = checked(RateDelivery::new(operation, actual))?;
        literal(
            JournalRecord::Outcome {
                operation,
                outcome: KnownOutcome::Rate(report),
            },
            text,
        )?;
    }
    for (code, reason) in [
        (2, NoEffectReason::GuardChanged),
        (3, NoEffectReason::AuthorityUnavailable),
        (4, NoEffectReason::BackendRejected),
        (5, NoEffectReason::ReservationNotAcknowledged),
    ] {
        let expected: String = RESERVATION
            .replace("\"kind\":1", "\"kind\":2")
            .replace("\"outcome\":0", &format!("\"outcome\":{code}"));
        literal(
            JournalRecord::Outcome {
                operation,
                outcome: KnownOutcome::NoEffect(reason),
            },
            &expected,
        )?;
    }
    Ok(())
}

/// All fifteen wide unsigned fields have twenty decimal digits at once.
/// # Errors
/// Propagate checked-value admission, encoding or frame construction failure.
/// # Panics
/// Panic if valid data overflows, if the last allowed byte fails, or if the
/// decoder consumes bytes beyond the exact slot or tolerates a hidden tail.
#[test]
fn widest_delivery_fits_and_the_physical_limit_is_enforced() -> Result<(), TestError> {
    let top: u64 = u64::MAX;
    let guard: CurrentGuard = checked(CurrentGuard::new(
        checked(InstallationId::new(top))?,
        top,
        top,
        top,
    ))?;
    let terms: RateInterval = checked(RateInterval::new(
        checked(ActiveRateSpan::new(top - 100, top - 1))?,
        checked(MonotonicRateSpan::new(top - 500, top))?,
        -0.5,
        -0.125,
    ))?;
    let operation: ClockOperation = checked(ClockOperation::rate(
        checked(OperationId::new(top))?,
        guard,
        terms,
    ))?;
    let outcome: KnownOutcome = KnownOutcome::Rate(checked(RateDelivery::new(operation, terms))?);
    let record: JournalRecord = JournalRecord::Outcome { operation, outcome };
    let encoded: Slot = codec::encode_record(record).map_err(|_| TestError::Construction)?;
    let mut bytes: [u8; SLOT_BYTES] = *encoded.bytes();
    assert_eq!(&bytes[..2], &504_u16.to_be_bytes());
    assert_eq!(codec::decode_record(&bytes), Ok(record));
    bytes[506..].fill(b' ');
    assert_eq!(codec::decode_record(&bytes), Err(ReadFailure::Corrupt));
    bytes[..2].copy_from_slice(&510_u16.to_be_bytes());
    assert_eq!(codec::decode_record(&bytes), Ok(record));
    bytes[..2].copy_from_slice(&511_u16.to_be_bytes());
    assert_eq!(codec::decode_record(&bytes), Err(ReadFailure::Corrupt));
    Ok(())
}

/// A rate cannot masquerade as a step, overrun either budget or smuggle in a
/// contradictory kind, completion, scalar, duplicate or untrusted field.
/// # Errors
/// Propagate test setup, write, read and cleanup failures.
/// # Panics
/// Panic if a changed record becomes actionable or recovery edits the file.
#[test]
fn inconsistent_records_refuse_recovery_without_rewriting_the_file() -> Result<(), TestError> {
    check_future_versions()?;
    let lab: Lab = Lab::new()?;
    drop(LabFile::create_new(&lab.journal(), header(4)?)?);
    replace_slot(&lab, 1, &raw_slot(RESERVATION.as_bytes())?)?;
    let valid: [u8; SLOT_BYTES] = raw_slot(CANCELLED.as_bytes())?;
    replace_slot(&lab, 2, &valid)?;
    drop(LabFile::recover(&lab.journal())?);
    for (old, new) in [
        ("\"schema_version\":4", "\"schema_version\":3"),
        ("\"kind\":2", "\"kind\":1"),
        ("\"outcome\":8", "\"outcome\":1"),
        ("\"outcome\":8", "\"outcome\":6"),
        ("\"outcome\":8", "\"outcome\":7"),
        ("\"outcome\":8", "\"outcome\":4"),
        ("\"a0\":7", "\"a0\":1007"),
        ("\"a0\":7", "\"a0\":-0"),
        ("\"m0\":19", "\"m0\":19.0"),
        ("\"a_end\":807", "\"a_end\":7"),
        ("\"m_end\":2019", "\"m_end\":19"),
        ("\"a_end\":807", "\"a_end\":1008"),
        ("\"m_end\":2019", "\"m_end\":2021"),
        ("\"a_end\":807", "\"a_end\":1007"),
        ("\"a_end\":807", "\"a_end\":807,\"a_\\u0065nd\":807"),
        ("\"a1\":1007,", ""),
        ("\"m1\":2020", "\"m1\":true"),
        ("\"a1\":1007", "\"a1\":1007,\"correction_100ns\":1"),
        ("\"m1\":2020", "\"m1\":2020,\"other\":1"),
        ("4602678819172646912", "0"),
        ("4593671619917905920", "9218868437227405312"),
        ("4598175219545276416", "9221120237041090560"),
        ("4598175219545276416", "13821547256400052224"),
        ("4598175219545276416", "4602678819172646913"),
        ("9223372036854775808", "18446744073709551616"),
        (",\"stable\":9223372036854775808", ""),
    ] {
        let altered: String = CANCELLED.replace(old, new);
        assert_ne!(altered, CANCELLED);
        let slot: [u8; SLOT_BYTES] = raw_slot(altered.as_bytes())?;
        assert_eq!(
            codec::decode_record(&slot),
            Err(ReadFailure::Corrupt),
            "{old} -> {new}"
        );
        replace_slot(&lab, 2, &slot)?;
        let before: Vec<u8> = std::fs::read(lab.journal()).map_err(|_| TestError::Io)?;
        assert!(matches!(
            LabFile::recover(&lab.journal()),
            Err(StoreError::Read(ReadFailure::Corrupt))
        ));
        assert_eq!(
            std::fs::read(lab.journal()).map_err(|_| TestError::Io)?,
            before
        );
    }
    replace_slot(&lab, 2, &valid)?;
    drop(LabFile::recover(&lab.journal())?);
    lab.finish()
}

/// An unknown version does not promise any current header or record shape.
/// Compare the exact slot refusal with two cold opens before restoring it.
/// # Errors
/// Preserve fixture setup, file access, recovery and cleanup failures.
/// # Panics
/// Reject a changed file, a new actuator trace or a misclassified version.
fn check_future_versions() -> Result<(), TestError> {
    // A version tag cannot override a failure in the common slot decoder.
    for malformed in [
        r#"{"schema_version":5,"schema_\u0076ersion":5}"#,
        r#"{"schema_version":5,"other":1}"#,
        r#"{"schema_version":5,"kind":1.0}"#,
        r#"{"schema_version":-1}"#,
    ] {
        let slot: [u8; SLOT_BYTES] = raw_slot(malformed.as_bytes())?;
        assert_eq!(codec::decode_header(&slot), Err(ReadFailure::Corrupt));
        assert_eq!(codec::decode_record(&slot), Err(ReadFailure::Corrupt));
    }
    let lab: Lab = Lab::new()?;
    drop(LabFile::create_new(&lab.journal(), header(4)?)?);
    for (index, original) in [
        (0, super::HEADER),
        (1, RESERVATION.as_bytes()),
        (2, CANCELLED.as_bytes()),
        (2, COMPLETED.as_bytes()),
    ] {
        let valid: [u8; SLOT_BYTES] = raw_slot(original)?;
        replace_slot(&lab, index, &valid)?;
        drop(LabFile::recover(&lab.journal())?);
        let text: &str = std::str::from_utf8(original).map_err(|_| TestError::Construction)?;
        let version: &str = if index == 0 {
            "\"schema_version\":1"
        } else {
            "\"schema_version\":4"
        };
        let future: String = text.replacen(version, "\"schema_version\":5", 1);
        assert_ne!(text, future);
        for document in [future.as_str(), r#"{"schema_version":5}"#] {
            let unsupported: [u8; SLOT_BYTES] = raw_slot(document.as_bytes())?;
            if index == 0 {
                assert_eq!(
                    codec::decode_header(&unsupported),
                    Err(ReadFailure::Unsupported)
                );
            } else {
                assert_eq!(
                    codec::decode_record(&unsupported),
                    Err(ReadFailure::Unsupported)
                );
            }
            replace_slot(&lab, index, &unsupported)?;
            let before: Vec<u8> = std::fs::read(lab.journal()).map_err(|_| TestError::Io)?;
            for _ in 0..2 {
                assert!(matches!(
                    LabFile::recover(&lab.journal()),
                    Err(StoreError::Read(ReadFailure::Unsupported))
                ));
                assert_eq!(
                    std::fs::read(lab.journal()).map_err(|_| TestError::Io)?,
                    before
                );
                assert!(!lab.trace().try_exists().map_err(|_| TestError::Io)?);
            }
            replace_slot(&lab, index, &valid)?;
            drop(LabFile::recover(&lab.journal())?);
        }
    }
    lab.finish()
}

/// Check the independent start clocks where a reserved command would act.
/// # Errors
/// Propagate fixture setup, recovery, observation and cleanup failures.
/// # Panics
/// Panic on wrong charge, movement, replay or identity disposition.
#[test]
fn both_readings_must_still_match_at_effect_entry() -> Result<(), TestError> {
    let requested: ClockOperation = request()?;
    let declined: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
    for (active, elapsed) in [(7, 19), (8, 19), (7, 20), (7, 19)] {
        let lab: Lab = Lab::new()?;
        let actual: RateInterval = observed(
            checked(ActiveRateSpan::new(active, 807))?,
            checked(MonotonicRateSpan::new(elapsed, 2019))?,
        )?;
        let expected: KnownOutcome = if (active, elapsed) == (7, 19) {
            KnownOutcome::Rate(checked(RateDelivery::new(requested, actual))?)
        } else {
            declined
        };
        let mut live: JournalOwner<LabFile, SimulatedBackend> = owner(
            LabFile::create_new(&lab.journal(), header(4)?)?,
            &lab.trace(),
            BackendPlan::Rate(actual),
        )?;
        assert_eq!(live.replay(requested), Ok(None));
        assert_eq!(live.execute(requested), Ok(Execution::Committed(expected)));
        assert_status(live.status(), 5, 1, 2);
        drop(live);
        let restarted: JournalOwner<LabFile, SimulatedBackend> = owner(
            LabFile::recover(&lab.journal())?,
            &lab.trace(),
            BackendPlan::Stable,
        )?;
        assert_eq!(
            restarted.replay(requested),
            Ok(Some(Execution::Replayed(expected)))
        );
        assert_eq!(
            restarted.replay(operation(81, 5)?),
            Err(OperationError::IdentityConflict)
        );
        assert_status(restarted.status(), 5, 1, 2);
        if expected == declined {
            assert_eq!(observed_effects(&lab.trace())?, []);
        } else {
            check_rate_trace(&lab.trace(), requested.id(), actual)?;
            assert_eq!(observed_effects(&lab.trace()), Err(TestError::Trace));
        }
        drop(restarted);
        lab.finish()?;
    }
    Ok(())
}

/// Confirm an exact, durable v4 outcome under its original lock. The file
/// starts with independently authored step history. Two subsequent owners
/// must recover both, with no repeat and no mutation of the original bytes.
/// # Errors
/// Propagate fixture construction, I/O, observation or cleanup failure.
/// # Panics
/// Panic on any change to either outcome, replay, accounting or retained bytes.
#[test]
fn rate_readback_after_an_older_step_confirms_only_the_original_outcome() -> Result<(), TestError> {
    let lab: Lab = Lab::new()?;
    drop(LabFile::create_new(&lab.journal(), header(4)?)?);
    replace_slot(&lab, 1, &raw_slot(super::RESERVED)?)?;
    replace_slot(&lab, 2, &raw_slot(super::APPLIED)?)?;
    let step: ClockOperation = operation(81, 25)?;
    let next: ClockOperation = numbered_request(82)?;
    let actual: RateInterval = observed(
        checked(ActiveRateSpan::new(7, 807))?,
        checked(MonotonicRateSpan::new(19, 2019))?,
    )?;
    let expected: KnownOutcome = KnownOutcome::Rate(checked(RateDelivery::new(next, actual))?);
    let storage: LabFile =
        LabFile::recover(&lab.journal())?.with_fault(WriteFault::UncertainOutcome);
    let locked: LockedFileBytes = storage.observe_bytes();
    let mut live: JournalOwner<LabFile, SimulatedBackend> =
        owner(storage, &lab.trace(), BackendPlan::Rate(actual))?;
    assert_eq!(live.execute(next), Err(OperationError::OutcomeUncertain));
    let before: [u8; FILE_BYTES] = locked.read().map_err(StoreError::Read)?;
    assert_eq!(
        live.reconcile_uncertain_outcome(),
        Ok(Execution::Replayed(expected))
    );
    assert_eq!(
        live.reconcile_uncertain_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_status(live.status(), 30, 2, 4);
    assert_eq!(live.status().fence(), None);
    assert_eq!(locked.read().map_err(StoreError::Read)?, before);
    drop(locked);
    drop(live);
    for _ in 0..2 {
        let storage: LabFile = LabFile::recover(&lab.journal())?;
        let snapshot: LockedFileBytes = storage.observe_bytes();
        let mut reopened: JournalOwner<LabFile, SimulatedBackend> =
            owner(storage, &lab.trace(), BackendPlan::Rate(actual))?;
        assert_eq!(
            reopened.execute(step),
            Ok(Execution::Replayed(KnownOutcome::Applied))
        );
        assert_eq!(reopened.execute(next), Ok(Execution::Replayed(expected)));
        assert_eq!(reopened.status().fence(), None);
        assert_status(reopened.status(), 30, 2, 4);
        assert_eq!(snapshot.read().map_err(StoreError::Read)?, before);
        check_rate_trace(&lab.trace(), next.id(), actual)?;
    }
    lab.finish()
}

/// Coherent replacement bytes are insufficient to confirm a known interval.
/// # Errors
/// Propagate setup, observation, readback or cleanup failure.
/// # Panics
/// Panic on a changed file, an extra movement or acknowledged disagreement.
#[test]
fn divergent_known_delivery_remains_fenced_under_the_original_lock() -> Result<(), TestError> {
    let request: ClockOperation = request()?;
    let effective: MonotonicRateSpan = checked(MonotonicRateSpan::new(19, 2019))?;
    let actual: RateInterval = observed(checked(ActiveRateSpan::new(7, 807))?, effective)?;
    let changed: RateInterval = observed(checked(ActiveRateSpan::new(7, 808))?, effective)?;
    let substitute: KnownOutcome =
        KnownOutcome::Rate(checked(RateDelivery::new(request, changed))?);
    let lab: Lab = Lab::new()?;
    let storage: LabFile = LabFile::create_new(&lab.journal(), header(4)?)?
        .with_fault(WriteFault::UncertainOutcomeWithReplacement(substitute));
    let locked: LockedFileBytes = storage.observe_bytes();
    let mut live: JournalOwner<LabFile, SimulatedBackend> =
        owner(storage, &lab.trace(), BackendPlan::Rate(actual))?;
    assert_eq!(live.execute(request), Err(OperationError::OutcomeUncertain));
    let before: [u8; FILE_BYTES] = locked.read().map_err(StoreError::Read)?;
    assert_eq!(
        live.reconcile_uncertain_outcome(),
        Err(OperationError::OutcomeReadback(ReadFailure::Corrupt))
    );
    assert_eq!(live.replay(request), Err(OperationError::UnknownOutcome));
    assert_eq!(live.status().fence(), Some(FenceReason::OutcomeUncertain));
    assert_status(live.status(), 5, 1, 2);
    assert_eq!(locked.read().map_err(StoreError::Read)?, before);
    check_rate_trace(&lab.trace(), request.id(), actual)?;
    drop(locked);
    drop(live);
    // A fresh process sees only the syntactically valid substitute. File
    // integrity is a separate deployment requirement. Its independent effect
    // observation must fail before a test could claim that interval was seen.
    let recovered: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::recover(&lab.journal())?,
        &lab.trace(),
        BackendPlan::Stable,
    )?;
    assert_eq!(
        recovered.replay(request),
        Ok(Some(Execution::Replayed(substitute)))
    );
    assert_eq!(
        check_rate_trace(&lab.trace(), request.id(), changed),
        Err(TestError::Trace)
    );
    check_rate_trace(&lab.trace(), request.id(), actual)?;
    drop(recovered);
    lab.finish()
}
