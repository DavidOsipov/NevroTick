// SPDX-License-Identifier: GPL-2.0-only
//! Join modeled step and rate issuance/settlement to the bounded laboratory journal.
//!
//! The three synthetic histories, clocks and signed tick cases belong solely to
//! this fixture. The separate effect trace checks the simulated effect; only
//! the original operation and durable journal result supply historical feedback.

use std::num::NonZeroU64;

use time_core::{
    FixtureAdaptiveChartView, FixtureAdaptiveHistory, FixtureAffineChart, FixtureChartBatch,
    FixtureChartDomain, FixtureChartFrames, FixtureChartInterval, FixtureChartOutcome,
    FixtureChartProjection, FixtureCombinationParameters, FixtureCombinationState, FixtureContext,
    FixtureMinimum, FixtureObservation, FixturePhaseBaseline, FixturePhaseError, FixturePhaseNow,
    FixturePhasePlanOwner, FixturePhaseProfile, FixturePhaseReferenceAdmission,
    FixturePhaseResidualPermission, FixturePrincipalParameters, FixturePrincipalStratum,
    FixtureProjectedBatch, FixtureProjectedInterval, FixtureProjectionTerms,
    FixtureRateClockContext, FixtureRateCursorStatus, FixtureRateSettlement,
    FixtureRateSettlementCursor, FixtureRateSpan, FixtureSettledRateInterval,
    FixtureStepCompletion, FixtureStepDirections, FixtureStepError, FixtureStepFeedback,
    FixtureStepLimits, FixtureStepProposal, FixtureStepSettlement,
    enclose_fixture_chart_projection, enclose_fixture_projection,
};
use time_domain::{
    ActiveAwakeNs, MonotonicNs, RationalSign, RoundedRationalSeconds, UtcCoordinateQ32,
    exchange_arithmetic,
};
use windows_platform::clock_journal::{
    ClockOperation, Correction100ns, Execution, FenceReason, JournalHeader, JournalLimits,
    JournalOwner, KnownOutcome, NoEffectReason, OperationError, PartialCorrection100ns,
};

use super::{
    BackendPlan, Lab, LabFile, SimulatedBackend, StoreError, TestError, WriteFault, assert_status,
    installation, observed_effects, operation, owner,
};

mod rate;

/// Exact independent inputs in nanoseconds per second.
const SECOND: u64 = 1_000_000_000;
/// Exact signed-step magnitude in 100 ns ticks; one eighth of a second.
const STEP_TICKS: i64 = 1_250_000;
/// Gross charge for one such attempt, regardless of sign or settlement.
const CHARGE: u64 = 1_250_000;

/// Project an unexpected construction refusal to a bounded fixture error.
/// # Errors
/// Returns `Construction` on a failed checked setup or numeric conversion.
fn checked<T, E>(value: Result<T, E>) -> Result<T, TestError> {
    value.map_err(|_| TestError::Construction)
}

/// Admit a nonzero fixture identity without a fallback.
/// # Errors
/// Returns `Construction` for zero.
fn label(value: u64) -> Result<NonZeroU64, TestError> {
    NonZeroU64::new(value).ok_or(TestError::Construction)
}

/// Convert a finite case's signed 100 ns ticks through the real rational owner.
/// # Errors
/// Rejects a failed conversion or a nonexact binary64 representation; this
/// fixture exercises exact dyadic steps only.
fn exact_tick_seconds(ticks: i64) -> Result<f64, TestError> {
    let sign: RationalSign = if ticks < 0 {
        RationalSign::Negative
    } else {
        RationalSign::Positive
    };
    let rounded: RoundedRationalSeconds = checked(RoundedRationalSeconds::new(
        sign,
        u128::from(ticks.unsigned_abs()),
        label(10_000_000)?,
    ))?;
    if rounded.absolute_roundoff_seconds().to_bits() != 0.0_f64.to_bits() {
        return Err(TestError::Construction);
    }
    Ok(rounded.seconds())
}

/// Enroll a case-local checked header with room for two bounded operations.
/// # Errors
/// Returns `Construction` for a failed installation, limits or header check.
fn accounting_header() -> Result<JournalHeader, TestError> {
    let limits: JournalLimits = checked(JournalLimits::new(CHARGE, 2_500_000, 2))?;
    checked(JournalHeader::new(installation()?, limits))
}

/// Fit three genuine exchange-derived observations from one independent source.
/// Symmetric residuals `[c,-2c,c]` at seconds 0, 1, 2 have zero slope and leave
/// the exact Q32 centre as the mean, with nonzero spread.
/// # Errors
/// Returns `Construction` for any coordinate, observation or history refusal.
fn fitted_history(
    source: NonZeroU64,
    centre_q32: i128,
) -> Result<FixtureAdaptiveHistory, TestError> {
    let context: FixtureContext = FixtureContext::new(source, label(17)?, label(23)?);
    let mut history: FixtureAdaptiveHistory = checked(FixtureAdaptiveHistory::new(context, 3))?;
    for (second, residual) in [
        (0_u64, 1_i128 << 26),
        (1, -(1_i128 << 27)),
        (2, 1_i128 << 26),
    ] {
        let offset: i128 = centre_q32
            .checked_add(residual)
            .ok_or(TestError::Construction)?;
        let zero: UtcCoordinateQ32 = checked(UtcCoordinateQ32::new(0))?;
        let shifted: UtcCoordinateQ32 = checked(UtcCoordinateQ32::new(offset))?;
        let observation: FixtureObservation = checked(FixtureObservation::new(
            context,
            MonotonicNs::new(second * SECOND),
            checked(exchange_arithmetic(zero, shifted, shifted, zero))?.offset(),
            1.0,
        ))?;
        checked(history.try_append(observation))?;
    }
    Ok(history)
}

/// Project the actual fitted history onto the explicit synthetic chart.
/// # Errors
/// Returns `Construction` for missing fit/reference or failed projection.
fn fitted_entry<'chart>(
    history: &FixtureAdaptiveHistory,
    chart: &'chart FixtureAffineChart,
) -> Result<FixtureChartInterval<'chart>, TestError> {
    let view: FixtureAdaptiveChartView<'_, '_> =
        checked(history.prepare_chart(history.context(), FixtureChartOutcome::Known(chart)))?
            .ok_or(TestError::Construction)?;
    let reference: MonotonicNs = history.reference().ok_or(TestError::Construction)?;
    let projection: FixtureChartProjection<'_> = checked(view.project_tracking(
        view.context(),
        2,
        reference,
        MonotonicNs::new(4 * SECOND),
        checked(FixtureProjectionTerms::new(0.25, 0.0, 0.125))?,
        0.125,
    ))?;
    checked(enclose_fixture_chart_projection(&projection))
}

/// Seed the original combination producer from all three real raw projections.
/// # Errors
/// Returns `Construction` for rejected enclosures or producer admission.
fn seed(
    sources: &[NonZeroU64; 3],
    entries: &[FixtureChartInterval<'_>; 3],
    strata: &[FixturePrincipalStratum; 3],
) -> Result<FixtureCombinationState, TestError> {
    let raw: [FixtureProjectedInterval; 3] = [
        checked(enclose_fixture_projection(
            entries[0].projection().source_projection(),
        ))?,
        checked(enclose_fixture_projection(
            entries[1].projection().source_projection(),
        ))?,
        checked(enclose_fixture_projection(
            entries[2].projection().source_projection(),
        ))?,
    ];
    let raw_batch: FixtureProjectedBatch<'_> = checked(FixtureProjectedBatch::new(
        label(17)?,
        label(23)?,
        MonotonicNs::new(4 * SECOND),
        &raw,
    ))?;
    checked(FixtureCombinationState::seed(
        sources,
        checked(FixturePrincipalParameters::new(1.0 / 1024.0, 0.0))?,
        checked(FixtureCombinationParameters::new(2.0, 0.0))?,
        checked(FixtureMinimum::new(3))?,
        &raw_batch,
        strata,
    ))
}

/// Verify the original pending step remains leased and has no delivered interval.
/// # Errors
/// Returns `Execution` if the pending proposal is missing.
/// # Panics
/// Fails on changed identity, requested point, debt, cursor or original expiry.
fn assert_pending(
    core: &FixturePhasePlanOwner<'_, '_>,
    expected_point: f64,
) -> Result<(), TestError> {
    let proposal: FixtureStepProposal<'_> = core.step_proposal().ok_or(TestError::Execution)?;
    assert_eq!(proposal.ordinal(), NonZeroU64::MIN);
    assert_eq!(proposal.requested_phase_seconds(), expected_point);
    assert_eq!(proposal.known_baseline().rate(), 0.0);
    assert_eq!(proposal.active_deadline(), ActiveAwakeNs::new(8 * SECOND));
    assert_eq!(proposal.monotonic_deadline(), MonotonicNs::new(20 * SECOND));
    assert_eq!(core.remaining_phase_seconds(), Some(expected_point));
    assert_eq!(core.cursor().status(), FixtureRateCursorStatus::Pending);
    assert_eq!(core.cursor().next_ordinal(), Some(NonZeroU64::MIN));
    assert_eq!(core.cursor().last_active_end(), None);
    assert_eq!(core.cursor().last_monotonic_end(), None);
    Ok(())
}

/// Lend one admitted reference to a step or rate action under identical
/// producer, epoch, chart and guard assumptions. No command is issued here.
/// # Errors
/// Reject unsupported signs or setup failures and propagate the action result.
/// # Panics
/// Panic if the known three-source reference fails to emit once.
fn with_reference(
    sign: i8,
    active: ActiveAwakeNs,
    baseline: FixturePhaseBaseline,
    action: impl for<'producer, 'chart> FnOnce(
        FixturePhasePlanOwner<'producer, 'chart>,
        FixtureRateClockContext,
        FixturePhaseNow,
    ) -> Result<(), TestError>,
) -> Result<(), TestError> {
    if !matches!(sign, -1 | 1) {
        return Err(TestError::Construction);
    }
    let centre_q32: i128 = i128::from(sign) * (1_i128 << 29);
    let sources: [NonZeroU64; 3] = [label(11)?, label(22)?, label(33)?];
    let [first, second, third]: [FixtureAdaptiveHistory; 3] = [
        fitted_history(sources[0], centre_q32)?,
        fitted_history(sources[1], centre_q32)?,
        fitted_history(sources[2], centre_q32)?,
    ];
    let chart: FixtureAffineChart = checked(FixtureAffineChart::new(
        checked(FixtureChartFrames::new(
            label(17)?,
            label(23)?,
            label(19)?,
            label(29)?,
        ))?,
        checked(FixtureChartDomain::new(
            MonotonicNs::new(0),
            MonotonicNs::new(2 * SECOND),
            MonotonicNs::new(64 * SECOND),
        ))?,
        0.0,
        0.0,
    ))?;
    let entries: [FixtureChartInterval<'_>; 3] = [
        fitted_entry(&first, &chart)?,
        fitted_entry(&second, &chart)?,
        fitted_entry(&third, &chart)?,
    ];
    let strata: [FixturePrincipalStratum; 3] = [
        checked(FixturePrincipalStratum::new(sources[0], 2))?,
        checked(FixturePrincipalStratum::new(sources[1], 2))?,
        checked(FixturePrincipalStratum::new(sources[2], 2))?,
    ];
    let mut producer: FixtureCombinationState = seed(&sources, &entries, &strata)?;
    let batch: FixtureChartBatch<'_, '_> = checked(FixtureChartBatch::new(
        &chart,
        MonotonicNs::new(4 * SECOND),
        &entries,
    ))?;
    // The synthetic clock-generation label equals the independently supplied
    // journal guard's clock epoch. Both elapsed-clock origins remain distinct.
    let context: FixtureRateClockContext =
        FixtureRateClockContext::new(label(101)?, label(103)?, label(13)?);
    let now: FixturePhaseNow = FixturePhaseNow::new(context, active, MonotonicNs::new(4 * SECOND));
    let profile: FixturePhaseProfile = checked(FixturePhaseProfile::new(
        checked(ActiveAwakeNs::new(8 * SECOND).duration_since(ActiveAwakeNs::new(0)))?,
        checked(MonotonicNs::new(16 * SECOND).duration_since(MonotonicNs::new(0)))?,
        1.0 / 4.0,
        1.0 / 4.0,
        1.0 / 2.0,
    ))?;
    let mut core: FixturePhasePlanOwner<'_, '_> = checked(FixturePhasePlanOwner::new(
        &mut producer,
        &chart,
        FixtureRateSettlementCursor::new(&chart, context, NonZeroU64::MIN),
        now,
        profile,
        baseline,
    ))?;
    assert!(
        matches!(checked(core.receive_reference(&batch, &strata, now))?,
        FixturePhaseReferenceAdmission::Accepted { emitted_round } if emitted_round == NonZeroU64::MIN)
    );
    action(core, context, now)
}

/// Lease the genuine producer and issue exactly one pending Core step.
/// The supplied action receives that owner, its bound journal operation, the
/// independent clock association and literal signed case expectations.
/// # Errors
/// Returns a bounded setup refusal or the selected journey's fixture failure.
/// # Panics
/// Fails if the real first emitted reference, proposal or exact tick binding
/// differs from the independent finite case.
fn with_step(
    sign: i8,
    action: impl for<'producer, 'chart> FnOnce(
        FixturePhasePlanOwner<'producer, 'chart>,
        ClockOperation,
        FixtureRateClockContext,
        f64,
        i64,
    ) -> Result<(), TestError>,
) -> Result<(), TestError> {
    with_reference(
        sign,
        ActiveAwakeNs::new(0),
        checked(FixturePhaseBaseline::new(0.0))?,
        |mut core: FixturePhasePlanOwner<'_, '_>,
         context: FixtureRateClockContext,
         now: FixturePhaseNow|
         -> Result<(), TestError> {
            let expected_point: f64 = f64::from(sign) / 8.0;
            let expected_ticks: i64 = i64::from(sign) * STEP_TICKS;
            let proposal: FixtureStepProposal<'_> = checked(core.issue_step(
                now,
                FixturePhaseResidualPermission::Allow,
                checked(FixtureStepLimits::new(
                    1.0 / 4.0,
                    FixtureStepDirections::Both,
                ))?,
            ))?;
            let tick_point: f64 = exact_tick_seconds(expected_ticks)?;
            assert_eq!(tick_point, expected_point);
            assert_eq!(proposal.requested_phase_seconds(), tick_point);
            let request: ClockOperation = operation(proposal.ordinal().get(), expected_ticks)?;
            assert_eq!(request.id().value(), 1);
            assert_eq!(request.expected_guard().clock_epoch(), 13);
            assert_pending(&core, expected_point)?;
            action(core, request, context, expected_point, expected_ticks)
        },
    )
}

/// Prepare Known feedback using the acknowledged exact or partial displacement.
/// The separately read trace is an assertion gate before Core consumption.
/// # Errors
/// Returns `Recovery` for a non-applied replay, `Trace` for mismatched
/// observation, or `Construction` for a failed exact completion conversion.
fn replay_completion(
    core: &FixturePhasePlanOwner<'_, '_>,
    request: ClockOperation,
    replay: Result<Execution, OperationError>,
    observed: &[(u64, i64)],
    context: FixtureRateClockContext,
) -> Result<FixtureStepCompletion, TestError> {
    let Ok(Execution::Replayed(outcome)) = replay else {
        return Err(TestError::Recovery);
    };
    let achieved: Correction100ns = outcome
        .applied_correction_for(request.step_correction().map_err(|_| TestError::Recovery)?)
        .map_err(|_| TestError::Recovery)?
        .ok_or(TestError::Recovery)?;
    if observed != [(request.id().value(), achieved.value())] {
        return Err(TestError::Trace);
    }
    let chart: &FixtureAffineChart = core.chart();
    let old: FixtureChartFrames = chart.frames();
    let interval: FixtureSettledRateInterval = checked(FixtureSettledRateInterval::new(
        context,
        label(request.id().value())?,
        checked(FixtureRateSpan::new(
            (ActiveAwakeNs::new(0), ActiveAwakeNs::new(2 * SECOND)),
            (MonotonicNs::new(4 * SECOND), MonotonicNs::new(8 * SECOND)),
        ))?,
        0.0,
        checked(FixtureChartFrames::new(
            old.target_frame(),
            old.target_generation(),
            label(31)?,
            label(37)?,
        ))?,
        chart.domain(),
    ))?;
    checked(FixtureStepCompletion::new(
        interval,
        exact_tick_seconds(achieved.value())?,
        checked(FixtureChartFrames::new(
            label(31)?,
            label(37)?,
            label(41)?,
            label(43)?,
        ))?,
    ))
}

/// Confirm released journal custody by acquiring and releasing its lock before cleanup.
/// # Errors
/// Propagates file reopen and explicit laboratory cleanup failures.
fn finish(lab: Lab) -> Result<(), TestError> {
    drop(LabFile::recover(&lab.journal())?);
    lab.finish()
}

/// Reopen the original durable owner again and independently observe exact replay.
/// # Errors
/// Propagates file recovery, backend construction or effect-observer refusal.
/// # Panics
/// Fails if recovery changes the original charge, outcome, fence or effect count.
fn observe_second_replay(
    lab: &Lab,
    request: ClockOperation,
    expected: Result<Execution, OperationError>,
    records: u32,
    fence: Option<FenceReason>,
    effects: &[(u64, i64)],
) -> Result<(), TestError> {
    let mut recovered: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::recover(&lab.journal())?,
        &lab.trace(),
        BackendPlan::Stable,
    )?;
    assert_status(recovered.status(), CHARGE, 1, records);
    assert_eq!(recovered.status().fence(), fence);
    assert_eq!(recovered.execute(request), expected);
    assert_status(recovered.status(), CHARGE, 1, records);
    assert_eq!(recovered.status().fence(), fence);
    assert_eq!(observed_effects(&lab.trace())?, effects);
    Ok(())
}

/// Both signed exact movements settle from the same original durable replay,
/// including acknowledgements observed at the original monotonic expiry.
/// # Errors
/// Propagates checked setup, actual journal and trace I/O or settlement failures.
/// # Panics
/// Fails for false/duplicate acknowledgement, mismatched trace admission,
/// refunded charge, changed historical accounting, or renewed correction credit.
#[test]
fn durable_step_replay_settles_original_core_once() -> Result<(), TestError> {
    for sign in [-1_i8, 1] {
        for observed_at in [8 * SECOND, 20 * SECOND] {
            let lab: Lab = Lab::new()?;
            with_step(
                sign,
                |core: FixturePhasePlanOwner<'_, '_>,
                 request: ClockOperation,
                 context: FixtureRateClockContext,
                 point: f64,
                 ticks: i64| {
                    let expected: KnownStepObservation = KnownStepObservation {
                        requested_point: point,
                        requested_ticks: ticks,
                        achieved_point: point,
                        achieved_ticks: ticks,
                        residual: 0.0,
                        observed_at,
                    };
                    check_known_replay(&lab, core, request, context, expected)
                },
            )?;
            finish(lab)?;
        }
    }
    Ok(())
}

/// Independently specified results for one exact or partial step settlement.
#[derive(Clone, Copy)]
struct KnownStepObservation {
    /// Original requested signed point and its exactly bound journal amount.
    requested_point: f64,
    requested_ticks: i64,
    /// Actual signed displacement chosen independently of the original request.
    achieved_point: f64,
    achieved_ticks: i64,
    /// Historical Core phase remaining after the actual displacement.
    residual: f64,
    /// Independent observation instant; the original expiry is untouched.
    observed_at: u64,
}

/// Half and quarter signed movements survive a lost acknowledgement and replay.
/// # Errors
/// Propagates checked fixture construction, recovery or Core feedback refusal.
/// # Panics
/// Fails if requested and achieved are confused, charge is refunded or effects repeat.
#[test]
fn durable_partial_step_replay_accounts_actual_movement_once() -> Result<(), TestError> {
    for sign in [-1_i8, 1] {
        let requested_point: f64 = f64::from(sign) / 8.0;
        let requested_ticks: i64 = i64::from(sign) * STEP_TICKS;
        for observed_at in [8 * SECOND, 20 * SECOND] {
            let half: KnownStepObservation = KnownStepObservation {
                requested_point,
                requested_ticks,
                achieved_point: f64::from(sign) / 16.0,
                achieved_ticks: i64::from(sign) * 625_000,
                residual: f64::from(sign) / 16.0,
                observed_at,
            };
            let quarter: KnownStepObservation = KnownStepObservation {
                requested_point,
                requested_ticks,
                achieved_point: f64::from(sign) / 32.0,
                achieved_ticks: i64::from(sign) * 312_500,
                residual: f64::from(sign) * 3.0 / 32.0,
                observed_at,
            };
            // The requested eighth, achieved thirty-second and remaining
            // three thirty-seconds are pairwise distinct for either sign.
            assert_ne!(quarter.requested_point, quarter.achieved_point);
            assert_ne!(quarter.requested_point, quarter.residual);
            assert_ne!(quarter.achieved_point, quarter.residual);
            for expected in [half, quarter] {
                let lab: Lab = Lab::new()?;
                with_step(
                    sign,
                    |core: FixturePhasePlanOwner<'_, '_>,
                     request: ClockOperation,
                     context: FixtureRateClockContext,
                     point: f64,
                     ticks: i64| {
                        assert_eq!(point, expected.requested_point);
                        assert_eq!(ticks, expected.requested_ticks);
                        check_known_replay(&lab, core, request, context, expected)
                    },
                )?;
                finish(lab)?;
            }
        }
    }
    Ok(())
}

/// Exercise real uncertain-outcome storage, exact restart replay, independent
/// trace refusals and one actual Known settlement of the leased Core owner.
/// # Errors
/// Propagates checked setup, storage, trace and original-owner settlement failures.
/// # Panics
/// Fails if either owner repeats, refunds or loses the observed signed step.
fn check_known_replay(
    lab: &Lab,
    core: FixturePhasePlanOwner<'_, '_>,
    request: ClockOperation,
    context: FixtureRateClockContext,
    expected: KnownStepObservation,
) -> Result<(), TestError> {
    let KnownStepObservation {
        requested_point: point,
        requested_ticks: ticks,
        achieved_point,
        achieved_ticks,
        residual: _,
        observed_at: _,
    } = expected;
    let achieved: Correction100ns = checked(Correction100ns::new(achieved_ticks))?;
    assert_eq!(checked(request.step_correction())?.value(), ticks);
    assert_eq!(exact_tick_seconds(achieved_ticks)?, achieved_point);
    let (plan, outcome): (BackendPlan, KnownOutcome) = if achieved_ticks == ticks {
        (BackendPlan::Stable, KnownOutcome::Applied)
    } else {
        let partial: PartialCorrection100ns = checked(PartialCorrection100ns::new(
            checked(request.step_correction())?,
            achieved,
        ))?;
        (
            BackendPlan::PartiallyApplied(achieved),
            KnownOutcome::PartiallyApplied(partial),
        )
    };
    let storage: LabFile = LabFile::create_new(&lab.journal(), accounting_header()?)?
        .with_fault(WriteFault::UncertainOutcome);
    let mut journal: JournalOwner<LabFile, SimulatedBackend> = owner(storage, &lab.trace(), plan)?;
    assert_eq!(
        journal.execute(request),
        Err(OperationError::OutcomeUncertain)
    );
    assert_status(journal.status(), CHARGE, 1, 2);
    assert_eq!(
        journal.status().fence(),
        Some(FenceReason::OutcomeUncertain)
    );
    assert_eq!(
        journal.execute(request),
        Err(OperationError::UnknownOutcome)
    );
    assert_eq!(observed_effects(&lab.trace())?, [(1, achieved_ticks)]);
    assert_pending(&core, point)?;
    assert!(matches!(
        LabFile::recover(&lab.journal()),
        Err(StoreError::Locked)
    ));
    drop(journal);

    let mut reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::recover(&lab.journal())?,
        &lab.trace(),
        BackendPlan::Stable,
    )?;
    let replay: Result<Execution, OperationError> = reopened.execute(request);
    assert_eq!(replay, Ok(Execution::Replayed(outcome)));
    assert_eq!(
        reopened.execute(operation(request.id().value(), -ticks)?),
        Err(OperationError::IdentityConflict)
    );
    assert_status(reopened.status(), CHARGE, 1, 2);
    assert_eq!(reopened.status().fence(), None);
    let observed: Vec<(u64, i64)> = observed_effects(&lab.trace())?;
    assert_eq!(observed, [(1, achieved_ticks)]);

    if achieved_ticks != ticks {
        assert!(matches!(
            replay_completion(&core, request, replay, &[(1, ticks)], context),
            Err(TestError::Trace)
        ));
        assert_pending(&core, point)?;
    }
    for wrong in [[(2, achieved_ticks)], [(1, -achieved_ticks)]] {
        assert!(matches!(
            replay_completion(&core, request, replay, &wrong, context),
            Err(TestError::Trace)
        ));
        assert_pending(&core, point)?;
    }
    let completion: FixtureStepCompletion =
        replay_completion(&core, request, replay, &observed, context)?;
    settle_known(core, completion, context, expected)?;
    assert_eq!(reopened.execute(request), replay);
    assert_status(reopened.status(), CHARGE, 1, 2);
    assert_eq!(observed_effects(&lab.trace())?, [(1, achieved_ticks)]);
    drop(reopened);
    observe_second_replay(lab, request, replay, 2, None, &[(1, achieved_ticks)])
}

/// Consume the original Core pending step and inspect its historical accounting
/// and single-use or expired continuation.
/// # Errors
/// Returns a bounded construction or settlement failure.
/// # Panics
/// Fails for erased Known effects or repeated admission of the same feedback.
fn settle_known(
    core: FixturePhasePlanOwner<'_, '_>,
    completion: FixtureStepCompletion,
    context: FixtureRateClockContext,
    expected: KnownStepObservation,
) -> Result<(), TestError> {
    let KnownStepObservation {
        requested_point: point,
        achieved_point,
        residual,
        observed_at,
        requested_ticks: _,
        achieved_ticks: _,
    } = expected;
    let now: FixturePhaseNow = FixturePhaseNow::new(
        context,
        ActiveAwakeNs::new(2 * SECOND),
        MonotonicNs::new(observed_at),
    );
    let FixtureStepSettlement::Known(mut retired) =
        core.settle_step(FixtureStepFeedback::Known(completion), now)
    else {
        return Err(TestError::Execution);
    };
    assert_eq!(retired.requested_phase_seconds(), point);
    assert_eq!(retired.achieved_step_seconds(), achieved_point);
    assert_eq!(retired.pre_step_phase_seconds(), Some(point));
    assert_eq!(retired.remaining_phase_seconds(), Some(residual));
    let replacement: &FixtureAffineChart = checked(retired.replacement())?;
    assert_eq!(replacement.phase_at_reference_seconds(), achieved_point);
    assert_eq!(replacement.frames().target_frame(), label(41)?);
    assert_eq!(replacement.frames().target_generation(), label(43)?);
    assert!(retired.feedback_error().is_none());
    assert!(retired.debt_error().is_none());
    let cursor: &FixtureRateSettlementCursor = retired.cursor().ok_or(TestError::Execution)?;
    assert_eq!(cursor.next_ordinal(), Some(label(2)?));
    assert_eq!(
        cursor.last_active_end(),
        Some(ActiveAwakeNs::new(2 * SECOND))
    );
    assert_eq!(
        cursor.last_monotonic_end(),
        Some(MonotonicNs::new(8 * SECOND))
    );
    if observed_at == 20 * SECOND {
        assert_eq!(
            retired.continuation_error(),
            Some(&FixtureStepError::Phase {
                source: FixturePhaseError::Expired
            })
        );
        assert!(retired.resume_fresh(now).is_err());
        assert!(retired.cursor().is_some());
    } else {
        assert!(retired.continuation_error().is_none());
        {
            let fresh: FixturePhasePlanOwner<'_, '_> = checked(retired.resume_fresh(now))?;
            assert_eq!(fresh.remaining_phase_seconds(), None);
            assert_eq!(fresh.cursor().next_ordinal(), Some(label(2)?));
            let FixtureStepSettlement::OuterRejected {
                owner: fresh,
                error,
            } = fresh.settle_step(FixtureStepFeedback::Known(completion), now)
            else {
                return Err(TestError::Execution);
            };
            assert_eq!(
                error,
                FixtureStepError::Phase {
                    source: FixturePhaseError::NoOutstandingOperation,
                }
            );
            assert_eq!(fresh.remaining_phase_seconds(), None);
            assert_eq!(fresh.cursor().next_ordinal(), Some(label(2)?));
            assert_eq!(fresh.chart().frames().target_frame(), label(41)?);
            assert_eq!(fresh.chart().frames().target_generation(), label(43)?);
            assert_eq!(fresh.chart().phase_at_reference_seconds(), achieved_point);
            assert!(fresh.step_proposal().is_none());
        }
        assert!(retired.resume_fresh(now).is_err());
    }
    Ok(())
}

/// A reached uncertain effect remains charged after reopening and blocks the
/// original Core cursor even when the independent trace saw a physical-model move.
/// # Errors
/// Propagates checked setup, actual journal and trace I/O or settlement failures.
/// # Panics
/// Fails for a repeated effect, fabricated durable feedback or new Core credit.
#[test]
fn uncertain_step_consumes_core_as_unknown_without_known_correction() -> Result<(), TestError> {
    let lab: Lab = Lab::new()?;
    with_step(-1, |core, request, context, point, ticks| {
        let debt_error: Option<u64> = core.remaining_phase_error_seconds().map(f64::to_bits);
        let mut journal: JournalOwner<LabFile, SimulatedBackend> = owner(
            LabFile::create_new(&lab.journal(), accounting_header()?)?,
            &lab.trace(),
            BackendPlan::EffectUncertain,
        )?;
        assert_eq!(
            journal.execute(request),
            Err(OperationError::EffectUncertain)
        );
        assert_status(journal.status(), CHARGE, 1, 1);
        assert_eq!(journal.status().fence(), Some(FenceReason::EffectUncertain));
        assert_eq!(observed_effects(&lab.trace())?, [(1, ticks)]);
        assert_pending(&core, point)?;
        drop(journal);

        let mut reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
            LabFile::recover(&lab.journal())?,
            &lab.trace(),
            BackendPlan::Stable,
        )?;
        assert_status(reopened.status(), CHARGE, 1, 1);
        assert_eq!(
            reopened.status().fence(),
            Some(FenceReason::UnresolvedReservation)
        );
        assert_eq!(
            reopened.reconcile_uncertain_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        let replay: Result<Execution, OperationError> = reopened.execute(request);
        assert_eq!(replay, Err(OperationError::UnknownOutcome));
        let observed: Vec<(u64, i64)> = observed_effects(&lab.trace())?;
        assert_eq!(observed, [(1, ticks)]);
        assert!(matches!(
            replay_completion(&core, request, replay, &observed, context),
            Err(TestError::Recovery)
        ));
        assert_pending(&core, point)?;
        let ordinal: NonZeroU64 = label(request.id().value())?;
        let now: FixturePhaseNow =
            FixturePhaseNow::new(context, ActiveAwakeNs::new(0), MonotonicNs::new(5 * SECOND));
        let FixtureStepSettlement::Unknown(blocked) =
            core.settle_step(FixtureStepFeedback::Unknown { context, ordinal }, now)
        else {
            return Err(TestError::Execution);
        };
        assert_eq!(
            blocked.cursor().status(),
            FixtureRateCursorStatus::Unresolved
        );
        assert_eq!(blocked.cursor().next_ordinal(), None);
        assert_eq!(blocked.cursor().last_active_end(), None);
        assert_eq!(blocked.cursor().last_monotonic_end(), None);
        assert!(
            matches!(blocked.event(), FixtureRateSettlement::Unknown { context: original, ordinal: consumed } if *original == context && *consumed == NonZeroU64::MIN)
        );
        assert_eq!(blocked.last_known_phase_seconds(), Some(point));
        assert_eq!(
            blocked.last_known_phase_error_seconds().map(f64::to_bits),
            debt_error
        );
        assert_eq!(
            reopened.execute(request),
            Err(OperationError::UnknownOutcome)
        );
        assert_status(reopened.status(), CHARGE, 1, 1);
        assert_eq!(observed_effects(&lab.trace())?, [(1, ticks)]);
        drop(reopened);
        observe_second_replay(
            &lab,
            request,
            Err(OperationError::UnknownOutcome),
            1,
            Some(FenceReason::UnresolvedReservation),
            &[(1, ticks)],
        )
    })?;
    finish(lab)
}

/// A proven backend rejection keeps the original debt and advances its ordinal
/// exactly once, despite a second delivery of the durable no-effect replay.
/// # Errors
/// Propagates checked setup, actual journal and trace I/O or settlement failures.
/// # Panics
/// Fails for an observed effect, refunded charge, changed debt or duplicate delivery.
#[test]
fn proven_no_effect_step_preserves_debt_and_refuses_duplicate_delivery() -> Result<(), TestError> {
    let lab: Lab = Lab::new()?;
    with_step(1, |core, request, context, point, _ticks| {
        let debt_error: Option<u64> = core.remaining_phase_error_seconds().map(f64::to_bits);
        let original_frames: FixtureChartFrames = core.chart().frames();
        let no_effect: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
        let mut journal: JournalOwner<LabFile, SimulatedBackend> = owner(
            LabFile::create_new(&lab.journal(), accounting_header()?)?,
            &lab.trace(),
            BackendPlan::Reject,
        )?;
        assert_eq!(
            journal.execute(request),
            Ok(Execution::Committed(no_effect))
        );
        assert_status(journal.status(), CHARGE, 1, 2);
        assert_eq!(journal.status().fence(), None);
        assert_eq!(observed_effects(&lab.trace())?, Vec::<(u64, i64)>::new());
        assert_pending(&core, point)?;
        drop(journal);

        let mut reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
            LabFile::recover(&lab.journal())?,
            &lab.trace(),
            BackendPlan::Stable,
        )?;
        assert_eq!(
            reopened.execute(request),
            Ok(Execution::Replayed(no_effect))
        );
        assert_status(reopened.status(), CHARGE, 1, 2);
        assert_eq!(observed_effects(&lab.trace())?, Vec::<(u64, i64)>::new());
        let feedback: FixtureStepFeedback = FixtureStepFeedback::ProvenNoEffect {
            context,
            ordinal: label(request.id().value())?,
        };
        let now: FixturePhaseNow =
            FixturePhaseNow::new(context, ActiveAwakeNs::new(0), MonotonicNs::new(4 * SECOND));
        let FixtureStepSettlement::ProvenNoEffect(core) = core.settle_step(feedback, now) else {
            return Err(TestError::Execution);
        };
        assert_eq!(core.remaining_phase_seconds(), Some(point));
        assert_eq!(
            core.remaining_phase_error_seconds().map(f64::to_bits),
            debt_error
        );
        assert_eq!(core.chart().frames(), original_frames);
        assert_eq!(core.chart().phase_at_reference_seconds(), 0.0);
        assert_eq!(core.cursor().next_ordinal(), Some(label(2)?));
        assert_eq!(core.cursor().last_active_end(), None);
        assert_eq!(core.cursor().last_monotonic_end(), None);
        assert_eq!(core.active_deadline(), Some(ActiveAwakeNs::new(8 * SECOND)));
        assert_eq!(
            core.monotonic_deadline(),
            Some(MonotonicNs::new(20 * SECOND))
        );
        assert!(core.step_proposal().is_none());

        assert_eq!(
            reopened.execute(request),
            Ok(Execution::Replayed(no_effect))
        );
        let FixtureStepSettlement::OuterRejected { owner: core, error } =
            core.settle_step(feedback, now)
        else {
            return Err(TestError::Execution);
        };
        assert_eq!(
            error,
            FixtureStepError::Phase {
                source: FixturePhaseError::NoOutstandingOperation
            }
        );
        assert_eq!(core.remaining_phase_seconds(), Some(point));
        assert_eq!(core.cursor().next_ordinal(), Some(label(2)?));
        assert!(core.step_proposal().is_none());
        assert_status(reopened.status(), CHARGE, 1, 2);
        assert_eq!(observed_effects(&lab.trace())?, Vec::<(u64, i64)>::new());
        drop(reopened);
        observe_second_replay(
            &lab,
            request,
            Ok(Execution::Replayed(no_effect)),
            2,
            None,
            &[],
        )
    })?;
    finish(lab)
}
