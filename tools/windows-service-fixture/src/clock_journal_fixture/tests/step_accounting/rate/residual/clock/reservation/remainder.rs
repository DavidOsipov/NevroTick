// SPDX-License-Identifier: GPL-2.0-only
//! Spend the recovered chart's remaining three seconds under the original
//! limits. The fourth request reaches the journal only after both readers
//! have released their locks. The file backend records only simulated rates.

use super::super::super::super::rate_feedback;
use super::{
    ActiveAwakeNs, AttemptCount, BASELINE, BackendPlan, ClockChange, ClockOperation, ClockRevision,
    Edge, Execution, FILE_BYTES, FULL, FixtureAffineChart, FixturePhaseBaseline, FixturePhaseError,
    FixturePhaseNow, FixturePhasePlanOwner, FixturePhaseProposal, FixturePhaseResidualPermission,
    FixturePhaseRetirement, FixturePhaseRetirementReason, FixturePhaseSettlement, FixtureRateClock,
    FixtureRateClockContext, FixtureRateSettlement, FixtureRateSettlementCursor, Journal,
    JournalOwner, KnownOutcome, Lab, LabFile, LockedFileBytes, MonotonicNs, NoEffectReason, Notice,
    OperationError, OperationId, POSITIVE, RateDelivery, RateInterval, SECOND, SimulatedBackend,
    TestError, Third, Watched, WriteFault, assert_status, check_rate_history, checked,
    current_guard, installation, issued_request, label, monitored, observed, recover,
    require_unchanged, second_actual,
};
use crate::clock_journal_fixture::codec::{self, SLOT_BYTES};
use std::num::NonZeroU64;
use windows_platform::clock_journal::{ActiveRateSpan, JournalRecord, MonotonicRateSpan};

/// Three seconds at 13/512 including baseline cost 761,718.75 ticks.
/// The original gross charge includes the second, unattempted request.
const EXACT: u64 = FULL + 761_719;
/// Retirement after booking spends authority with no observed movement.
const VETO: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::AuthorityUnavailable);

/// Provision one more operation in every case. Vary funding and revision separately.
#[derive(Clone, Copy)]
pub(super) enum Fourth {
    /// A free slot and live authority cannot pay the missing fraction of a tick.
    Short,
    /// The reservation is durable when the original generation is withdrawn.
    Withdraw,
    /// Authorization remains current through delivery at the exact ceiling.
    Funded,
}

impl Fourth {
    /// Choose the immutable allowance before writing even the first reservation.
    pub(super) const fn allowance(self) -> u64 {
        match self {
            Self::Short => EXACT - 1,
            Self::Withdraw | Self::Funded => EXACT,
        }
    }
}

/// Resume exactly once from the confirmed third receipt and issue before expiry.
/// # Errors
/// Propagate transfer, issuance, binding, file or movement failures.
/// # Panics
/// Panic on substituted frames, ordinal, clocks, rate, limit or permission.
pub(super) fn run(
    lab: &Lab,
    original: &ClockRevision<'_>,
    context: FixtureRateClockContext,
    mut retired: FixturePhaseRetirement<'_>,
    case: Fourth,
    signal: &impl Fn(Notice) -> bool,
) -> Result<(), TestError> {
    let stale: FixtureRateSettlement = *retired.event();
    let now: FixturePhaseNow = retired.current_time().ok_or(TestError::Execution)?;
    let permission: FixturePhaseResidualPermission = FixturePhaseResidualPermission::Allow;
    let mut owner: FixturePhasePlanOwner<'_, '_> = checked(retired.resume(now, permission))?;
    assert_eq!(owner.remaining_phase_seconds(), Some(9.0 / 128.0));
    assert_eq!(owner.cursor().next_ordinal(), Some(label(4)?));
    assert!(owner.proposal().is_none());
    assert!(original.admits());
    let proposal: FixturePhaseProposal<'_> = checked(owner.issue(now, permission))?;
    assert_eq!(proposal.ordinal(), label(4)?);
    assert_eq!(proposal.transient_rate(), 12.0 / 512.0);
    let (request, terms): (ClockOperation, RateInterval) = issued_request(&proposal, context, now)?;
    assert_eq!(request.id().value(), 4);
    assert_eq!(request.change(), ClockChange::Rate(terms));
    assert_eq!(terms.active().endpoints_ns(), (6 * SECOND, 9 * SECOND));
    assert_eq!(terms.monotonic().endpoints_ns(), (11 * SECOND, 20 * SECOND));
    assert_eq!(terms.aggregate(), 13.0 / 512.0);
    assert_eq!(terms.baseline(), 1.0 / 512.0);
    // Three active seconds pass without another suspension. Do not derive
    // the delivery plan or the expected charge from the issued interval.
    let actual: RateInterval = checked(RateInterval::new(
        checked(ActiveRateSpan::new(6 * SECOND, 9 * SECOND))?,
        checked(MonotonicRateSpan::new(11 * SECOND, 14 * SECOND))?,
        13.0 / 512.0,
        1.0 / 512.0,
    ))?;
    let saved: [u8; FILE_BYTES] = execute(lab, original, request, actual, case, signal)?;
    let recovered: Option<KnownOutcome> = reopen(lab, request, actual, case, &saved)?;
    assert_eq!(original.admits(), !matches!(case, Fourth::Withdraw));
    assert_eq!(owner.cursor().next_ordinal(), Some(label(4)?));
    assert_eq!(owner.remaining_phase_seconds(), Some(9.0 / 128.0));
    assert!(owner.proposal().is_some());
    // The previous delivery starts before the fourth issue.
    let FixturePhaseSettlement::OuterRejected { owner, error } = owner.settle(stale, None, now)
    else {
        return Err(TestError::Execution);
    };
    assert_eq!(
        error,
        FixturePhaseError::TimeRegression {
            clock: FixtureRateClock::ActiveAwake
        }
    );
    settle_fourth(owner, original, request, recovered, context, now)
}

/// Require operation four after six earlier rows, before any terminal row.
/// Read the live handle without opening another writer or issuing a sync.
/// # Errors
/// Reject a failed read, unavailable slot or any mismatched byte.
fn verify_reservation(
    locked: &LockedFileBytes,
    before: &[u8; FILE_BYTES],
    request: ClockOperation,
) -> Result<(), TestError> {
    let mut expected: [u8; FILE_BYTES] = *before;
    let (slots, _): (&mut [[u8; SLOT_BYTES]], &mut [u8]) = expected.as_chunks_mut::<SLOT_BYTES>();
    let destination: &mut [u8; SLOT_BYTES] = slots.get_mut(7).ok_or(TestError::Recovery)?;
    let record: JournalRecord = JournalRecord::Reserved(request);
    *destination = *checked(codec::encode_record(record))?.bytes();
    require_unchanged(locked, &expected)
}

/// Recover the real ledger with the original veto. Inspect the locked bytes,
/// charge and distinct authority edges before permitting a second reader.
/// # Errors
/// Propagate I/O, construction or recovery failures.
/// # Panics
/// Panic on an incorrect decision, unexpected effect, missing charge or early guard.
fn execute(
    lab: &Lab,
    original: &ClockRevision<'_>,
    operation: ClockOperation,
    actual: RateInterval,
    case: Fourth,
    signal: &impl Fn(Notice) -> bool,
) -> Result<[u8; FILE_BYTES], TestError> {
    let file: LabFile = LabFile::recover(&lab.journal())?;
    let locked: LockedFileBytes = file.observe_bytes();
    let before: [u8; FILE_BYTES] = checked(locked.read())?;
    let mut edges: Vec<Edge> = Vec::with_capacity(4);
    let mut observe = |edge: Edge| -> () {
        edges.push(edge);
        if edge == Edge::Reserved && matches!(case, Fourth::Withdraw) {
            // The second lookup by itself cannot establish the booking order.
            assert!(original.admits());
            assert!(verify_reservation(&locked, &before, operation).is_ok());
            assert!(!signal(Notice::Change));
        }
    };
    let inner: SimulatedBackend =
        SimulatedBackend::open(&lab.trace(), current_guard()?, BackendPlan::Rate(actual))?;
    let calls: AttemptCount = inner.attempts();
    let watched: Watched<'_> = Watched {
        original,
        request: operation,
        inner,
        first: true,
        observe: &mut observe,
    };
    let mut live: JournalOwner<LabFile, Watched<'_>> =
        checked(JournalOwner::recover(file, watched, installation()?))?;
    assert_status(live.status(), FULL, 3, 6);
    assert_eq!(live.status().fence(), None);
    assert_eq!(live.replay(operation), Ok(None));
    assert!(original.admits());
    let result: Result<Execution, OperationError> = live.execute(operation);
    match case {
        Fourth::Short => {
            assert_eq!(result, Err(OperationError::ChargeLimit));
            assert_status(live.status(), FULL, 3, 6);
            require_unchanged(&locked, &before)?;
        }
        Fourth::Withdraw => {
            assert_eq!(result, Ok(Execution::Committed(VETO)));
            assert_status(live.status(), EXACT, 4, 8);
        }
        Fourth::Funded => {
            let delivered: RateDelivery = checked(RateDelivery::new(operation, actual))?;
            assert!(delivered.completed());
            assert_eq!(
                result,
                Ok(Execution::Committed(KnownOutcome::Rate(delivered)))
            );
            assert_status(live.status(), EXACT, 4, 8);
        }
    }
    let stored: [u8; FILE_BYTES] = checked(locked.read())?;
    drop(live);
    match case {
        Fourth::Short => super::verify_attempt(&edges, calls.get(), false),
        Fourth::Withdraw => {
            assert_eq!(edges, [Edge::Admission, Edge::Reserved]);
            assert_eq!(calls.get(), 0);
        }
        Fourth::Funded => super::verify_attempt(&edges, calls.get(), true),
    }
    Ok(stored)
}

/// Reread the original journal with an armed recorder. Replaying a booked
/// command is historical even when its issuing Broker has since retired.
/// # Errors
/// Return I/O, binding, trace or recovery failures.
/// # Panics
/// Panic on changed storage, duplicate movement, gross refund or false replay.
fn reopen(
    lab: &Lab,
    operation: ClockOperation,
    actual: RateInterval,
    case: Fourth,
    saved: &[u8; FILE_BYTES],
) -> Result<Option<KnownOutcome>, TestError> {
    let file: LabFile = LabFile::recover(&lab.journal())?;
    let snapshot: LockedFileBytes = file.observe_bytes();
    let (mut journal, calls): (Journal, AttemptCount) =
        monitored(lab, file, current_guard()?, BackendPlan::Rate(actual))?;
    require_unchanged(&snapshot, saved)?;
    assert_eq!(journal.status().fence(), None);
    let initial: (OperationId, RateInterval) = (
        checked(OperationId::new(1))?,
        observed(
            ActiveAwakeNs::new(5 * SECOND),
            MonotonicNs::new(9 * SECOND),
            5.0 / 512.0,
            BASELINE,
        )?,
    );
    let third: (OperationId, RateInterval) =
        (checked(OperationId::new(3))?, second_actual(POSITIVE)?);
    // The shortened elapsed window still admits the observed delivery.
    // Identity lookup must distinguish it from the issued request.
    let neighbor: ClockOperation = checked(ClockOperation::rate(
        operation.id(),
        operation.expected_guard(),
        actual,
    ))?;
    assert_ne!(operation, neighbor);
    let receipt: Option<KnownOutcome> = match journal.replay(operation) {
        Ok(Some(Execution::Replayed(outcome))) => {
            assert_eq!(
                journal.replay(neighbor),
                Err(OperationError::IdentityConflict)
            );
            Some(outcome)
        }
        Ok(None) => {
            assert_eq!(journal.replay(neighbor), Ok(None));
            None
        }
        _ => return Err(TestError::Recovery),
    };
    match case {
        Fourth::Short => {
            assert_eq!(receipt, None);
            assert_eq!(journal.execute(operation), Err(OperationError::ChargeLimit));
            assert_status(journal.status(), FULL, 3, 6);
        }
        Fourth::Withdraw => {
            assert_eq!(receipt, Some(VETO));
            assert_eq!(journal.execute(operation), Ok(Execution::Replayed(VETO)));
            assert_status(journal.status(), EXACT, 4, 8);
        }
        Fourth::Funded => {
            let result: KnownOutcome =
                KnownOutcome::Rate(checked(RateDelivery::new(operation, actual))?);
            assert_eq!(receipt, Some(result));
            assert_eq!(journal.execute(operation), Ok(Execution::Replayed(result)));
            assert_status(journal.status(), EXACT, 4, 8);
        }
    }
    assert_eq!(calls.get(), 0);
    require_unchanged(&snapshot, saved)?;
    if matches!(case, Fourth::Funded) {
        check_rate_history(&lab.trace(), &[initial, third, (operation.id(), actual)])?;
        assert_eq!(
            check_rate_history(&lab.trace(), &[initial, third]),
            Err(TestError::Trace)
        );
    } else {
        check_rate_history(&lab.trace(), &[initial, third])?;
    }
    Ok(receipt)
}

/// Settle the exact recovered fourth result on the original proposal owner.
/// A refusal before reservation supplies no terminal evidence. A historical
/// veto consumes its ordinal even after the issuing revision has retired.
/// # Errors
/// Propagate missing movement, mismatched identity or unexpected disposition.
/// # Panics
/// Panic on changed debt, duplicated feedback or renewed issue authority.
fn settle_fourth(
    mut owner: FixturePhasePlanOwner<'_, '_>,
    original: &ClockRevision<'_>,
    request: ClockOperation,
    receipt: Option<KnownOutcome>,
    context: FixtureRateClockContext,
    now: FixturePhaseNow,
) -> Result<(), TestError> {
    assert_eq!(owner.cursor().next_ordinal(), Some(label(4)?));
    assert_eq!(owner.remaining_phase_seconds(), Some(9.0 / 128.0));
    assert_eq!(owner.cursor().last_active_end(), Some(now.active()));
    assert_eq!(owner.cursor().last_monotonic_end(), Some(now.monotonic()));
    assert!(owner.proposal().is_some());
    let allow: FixturePhaseResidualPermission = FixturePhaseResidualPermission::Allow;
    let ordinal: NonZeroU64 = label(request.id().value())?;
    if !original.admits() {
        owner.retire(FixturePhaseRetirementReason::Generation);
    }
    match receipt {
        None => {
            assert!(original.admits());
            assert!(matches!(
                owner.issue(now, allow),
                Err(FixturePhaseError::OutstandingOperation)
            ));
            assert_eq!(owner.cursor().next_ordinal(), Some(label(4)?));
            assert_eq!(owner.remaining_phase_seconds(), Some(9.0 / 128.0));
            assert!(owner.proposal().is_some());
        }
        Some(KnownOutcome::NoEffect(NoEffectReason::AuthorityUnavailable)) => {
            assert!(!original.admits());
            let veto: FixtureRateSettlement =
                FixtureRateSettlement::ProvenNoEffect { context, ordinal };
            let FixturePhaseSettlement::ProvenNoEffect(mut held) = owner.settle(veto, None, now)
            else {
                return Err(TestError::Execution);
            };
            assert_eq!(held.cursor().next_ordinal(), Some(label(5)?));
            assert_eq!(held.cursor().last_active_end(), Some(now.active()));
            assert_eq!(held.cursor().last_monotonic_end(), Some(now.monotonic()));
            assert_eq!(held.chart().phase_at_reference_seconds(), 33.0 / 512.0);
            assert_eq!(held.remaining_phase_seconds(), Some(9.0 / 128.0));
            assert!(matches!(
                held.issue(now, allow),
                Err(FixturePhaseError::Retired {
                    reason: FixturePhaseRetirementReason::Generation
                })
            ));
            let FixturePhaseSettlement::OuterRejected { owner, error } =
                held.settle(veto, None, now)
            else {
                return Err(TestError::Execution);
            };
            assert_eq!(error, FixturePhaseError::NoOutstandingOperation);
            assert_eq!(owner.cursor().next_ordinal(), Some(label(5)?));
            assert_eq!(owner.remaining_phase_seconds(), Some(9.0 / 128.0));
        }
        Some(KnownOutcome::Rate(report)) => {
            assert!(original.admits());
            settle_movement(owner, context, request, report)?;
        }
        _ => return Err(TestError::Recovery),
    }
    Ok(())
}

/// Debit the recovered movement once at its actual delivery endpoints.
/// The original active deadline now prevents spending this residual again.
/// # Errors
/// Propagate request binding, chart, delivery or cursor failure.
/// # Panics
/// Panic on a duplicate charge, false expiry, lost phase or changed deadline.
fn settle_movement(
    owner: FixturePhasePlanOwner<'_, '_>,
    context: FixtureRateClockContext,
    request: ClockOperation,
    report: RateDelivery,
) -> Result<(), TestError> {
    let ordinal: NonZeroU64 = label(request.id().value())?;
    let allow: FixturePhaseResidualPermission = FixturePhaseResidualPermission::Allow;
    let delivered: RateInterval = checked(report.achieved_for(request))?;
    let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) = rate_feedback(
        owner.chart(),
        context,
        ordinal,
        delivered,
        report.completed(),
        (53, 59),
    )?;
    assert!(matches!(event, FixtureRateSettlement::Completed(_)));
    let end: FixturePhaseNow = FixturePhaseNow::new(
        context,
        ActiveAwakeNs::new(9 * SECOND),
        MonotonicNs::new(14 * SECOND),
    );
    let FixturePhaseSettlement::Known(mut retired) = owner.settle(event, baseline, end) else {
        return Err(TestError::Execution);
    };
    // The chart records the full aggregate. Only the transient component
    // pays the remaining phase. Both are exact binary fractions.
    let chart: &FixtureAffineChart = checked(retired.replacement())?;
    assert_eq!(chart.phase_at_reference_seconds(), 72.0 / 512.0);
    assert_eq!(chart.rate_seconds_per_second(), 0.0);
    assert_eq!(chart.frames().target_frame(), label(53)?);
    assert_eq!(chart.frames().target_generation(), label(59)?);
    assert_eq!(retired.remaining_phase_seconds(), Some(0.0));
    assert_eq!(retired.debt_error(), Some(&FixturePhaseError::Expired));
    assert_eq!(retired.active_deadline(), Some(end.active()));
    assert_eq!(
        retired.monotonic_deadline(),
        Some(MonotonicNs::new(20 * SECOND))
    );
    let cursor: &FixtureRateSettlementCursor = retired.cursor().ok_or(TestError::Execution)?;
    assert_eq!(cursor.next_ordinal(), Some(label(5)?));
    assert_eq!(cursor.last_active_end(), Some(end.active()));
    assert_eq!(cursor.last_monotonic_end(), Some(end.monotonic()));
    assert!(matches!(
        retired.resume(end, allow),
        Err(FixturePhaseError::Expired)
    ));
    Ok(())
}

/// Carry the issuing producer across lost status and charge every request
/// against the same allowance, irrespective of delivered displacement.
/// # Errors
/// Propagate admission, execution, settlement or cleanup failures.
/// # Panics
/// Panic on a refunded reservation, stale grant or second entry on replay.
#[test]
fn recovered_debt_requires_gross_funding_and_a_live_revision() -> Result<(), TestError> {
    for case in [Fourth::Short, Fourth::Withdraw, Fourth::Funded] {
        recover(
            WriteFault::UncertainReservation,
            Notice::Unrelated,
            Third::Continue(case),
        )?;
    }
    Ok(())
}
