// SPDX-License-Identifier: GPL-2.0-only
//! Actual public-owner controls for the explicitly opted-in automatic fixture.
//!
//! Source rows, declared maps and achieved effects are independent inputs.
//! Finite intent, predicted physical phase and chart debt have separate oracles.
//! These cases grant no production identity, native mapping or clock authority.
#![forbid(unsafe_code)]

use std::{error::Error, fmt, io, num::NonZeroU64};

use time_core::{
    ArithmeticIssue, ArithmeticOperation, ArithmeticStage, FitError, FixtureAdaptiveChartView,
    FixtureAdaptiveHistory, FixtureAdaptiveHorizonProfile, FixtureAffineChart,
    FixtureAutomaticCorrectionProfile, FixtureAutomaticError, FixtureAutomaticProposal,
    FixtureAutomaticReferenceAdmission, FixtureAutomaticSelection, FixtureBaselineCompletion,
    FixtureBaselineError, FixtureBaselineFeedback, FixtureBaselineSettlement, FixtureChartBatch,
    FixtureChartDomain, FixtureChartFrames, FixtureChartInterval, FixtureChartOutcome,
    FixtureChartProjection, FixtureCombinationParameters, FixtureCombinationState, FixtureContext,
    FixtureControllerClockMap, FixtureControllerClockMapInput, FixtureFrequencyClockAssociation,
    FixtureFrequencyNumericError, FixtureFrequencyProfile, FixtureMinimum, FixtureObservation,
    FixturePhaseBaseline, FixturePhaseError, FixturePhaseNow, FixturePhaseNumericError,
    FixturePhaseNumericStep, FixturePhasePlanOwner, FixturePhaseProfile,
    FixturePhaseReferenceAdmission, FixturePhaseResidualPermission, FixturePhaseRetirement,
    FixturePhaseSettlement, FixturePrincipalParameters, FixturePrincipalStratum,
    FixtureProjectedBatch, FixtureProjectedInterval, FixtureProjectionTerms,
    FixtureRateClockContext, FixtureRateCursorStatus, FixtureRateSettlement,
    FixtureRateSettlementCursor, FixtureRateSpan, FixtureReferenceInputError,
    FixtureSettledRateInterval, FixtureStepCompletion, FixtureStepDirections, FixtureStepError,
    FixtureStepFeedback, FixtureStepLimits, FixtureStepRetirement, FixtureStepSettlement,
    FixtureStepUpdateWindow, enclose_fixture_chart_projection, enclose_fixture_projection,
};
use time_domain::{
    ActiveAwakeDurationNs, ActiveAwakeNs, ExchangeArithmetic, MonotonicNs, UtcCoordinateQ32,
    exchange_arithmetic,
};

/// Setup failures remain distinct from the specifically asserted consumer error.
type TestResult<T = ()> = Result<T, Box<dyn Error>>;
/// Exact nanoseconds in an independently supplied second.
const SECOND: u64 = 1_000_000_000;
/// Symmetric raw residual c=2^-12 seconds.
const RESIDUAL_Q32: i128 = 1 << 20;

/// Require healthy setup/positive behavior and preserve the bounded actual error.
/// # Errors
/// Preserve checked construction or actual owner failure.
/// # Panics
/// Reject an unexpected positive-control refusal.
#[track_caller]
fn product_ok<T, E: fmt::Debug + fmt::Display>(value: Result<T, E>) -> TestResult<T> {
    assert!(
        value.is_ok(),
        "valid automatic fixture refused: {:?}",
        value.as_ref().err()
    );
    value.map_err(|error: E| io::Error::other(format!("automatic fixture: {error:?}")).into())
}

/// Admit an exact nonzero fixture label without a replacement default.
/// # Errors
/// Reject zero before product admission.
fn label(value: u64) -> TestResult<NonZeroU64> {
    NonZeroU64::new(value).ok_or_else(|| io::Error::other("zero automatic label").into())
}

/// Independent clock labels; the map, separately, asserts a mathematical ratio.
/// # Errors
/// Preserve fixed-label construction failure.
fn clocks() -> TestResult<FixtureRateClockContext> {
    Ok(FixtureRateClockContext::new(
        label(101)?,
        label(103)?,
        label(107)?,
    ))
}

/// Supply separately tagged readings within this finite 64-second fixture.
/// # Errors
/// Reject out-of-table values rather than wrapping either clock.
fn at(active: u64, monotonic: u64) -> TestResult<FixturePhaseNow> {
    if active > 64 || monotonic > 64 {
        return Err(io::Error::other("automatic time outside fixture table").into());
    }
    Ok(FixturePhaseNow::new(
        clocks()?,
        ActiveAwakeNs::new(active * SECOND),
        MonotonicNs::new(monotonic * SECOND),
    ))
}

/// Immutable raw source evidence and its actual fitted history.
struct Source {
    /// Original source/frame/generation, unrelated to target chart labels.
    context: FixtureContext,
    /// Checked exchange-derived observations, never a forged combined estimate.
    history: FixtureAdaptiveHistory,
}

impl Source {
    /// Fit P+v*(M-last)+[c,-2c,c]; independent OLS endpoint=P and slope=v.
    /// # Errors
    /// Preserve exchange, observation and history construction failures.
    fn new(first: u64, phase_at_last: i128, gradient: i128) -> TestResult<Self> {
        if first > 32
            || !(-(1_i128 << 36)..=(1_i128 << 36)).contains(&phase_at_last)
            || !(-(1_i128 << 32)..=(1_i128 << 32)).contains(&gradient)
        {
            return Err(io::Error::other("source outside bounded automatic fixture").into());
        }
        let context: FixtureContext = FixtureContext::new(label(11)?, label(17)?, label(23)?);
        let mut history: FixtureAdaptiveHistory =
            product_ok(FixtureAdaptiveHistory::new(context, 3))?;
        for (index, noise) in [RESIDUAL_Q32, -2 * RESIDUAL_Q32, RESIDUAL_Q32]
            .into_iter()
            .enumerate()
        {
            let position: i128 = i128::try_from(index)? - 2;
            let raw_phase: i128 = phase_at_last + gradient * position + noise;
            if !(-(1_i128 << 32)..=(1_i128 << 32)).contains(&raw_phase) {
                return Err(io::Error::other(
                    "raw observation exceeds the admitted one-second envelope",
                )
                .into());
            }
            let coordinate: UtcCoordinateQ32 = product_ok(UtcCoordinateQ32::new(raw_phase))?;
            let zero: UtcCoordinateQ32 = product_ok(UtcCoordinateQ32::new(0))?;
            let observation: ExchangeArithmetic =
                product_ok(exchange_arithmetic(zero, coordinate, coordinate, zero))?;
            let second: u64 = first + u64::try_from(index)?;
            product_ok(history.try_append(product_ok(FixtureObservation::new(
                context,
                MonotonicNs::new(second * SECOND),
                observation.offset(),
                1.0,
            ))?))?;
        }
        Ok(Self { context, history })
    }

    /// Project the actual fitted attachment through this exact borrowed chart.
    /// # Errors
    /// Preserve absent-fit and real projection/enclosure refusals.
    fn entry<'chart>(
        &self,
        chart: &'chart FixtureAffineChart,
        second: u64,
    ) -> TestResult<FixtureChartInterval<'chart>> {
        if second > 64 {
            return Err(io::Error::other("projection outside automatic fixture").into());
        }
        let view: FixtureAdaptiveChartView<'_, '_> = product_ok(
            self.history
                .prepare_chart(self.context, FixtureChartOutcome::Known(chart)),
        )?
        .ok_or_else(|| io::Error::other("missing automatic source fit"))?;
        let reference: MonotonicNs = self
            .history
            .reference()
            .ok_or_else(|| io::Error::other("missing source epoch"))?;
        let projection: FixtureChartProjection<'_> = product_ok(view.project_tracking(
            view.context(),
            2,
            reference,
            MonotonicNs::new(second * SECOND),
            product_ok(FixtureProjectionTerms::new(0.25, 0.0, 0.125))?,
            1.0 / 1024.0,
        ))?;
        product_ok(enclose_fixture_chart_projection(&projection))
    }
}

/// One explicit numerical source; this selects no production quorum.
/// # Errors
/// Preserve checked source-label admission.
fn strata() -> TestResult<[FixturePrincipalStratum; 1]> {
    Ok([product_ok(FixturePrincipalStratum::new(label(11)?, 2))?])
}

/// Seed the actual principal/combination producer from a real projection.
/// # Errors
/// Preserve actual batch, parameter and producer constructor errors.
fn seed(entry: &FixtureChartInterval<'_>, projected: u64) -> TestResult<FixtureCombinationState> {
    let original: [FixtureProjectedInterval; 1] = [product_ok(enclose_fixture_projection(
        entry.projection().source_projection(),
    ))?];
    let batch: FixtureProjectedBatch<'_> = product_ok(FixtureProjectedBatch::new(
        label(17)?,
        label(23)?,
        MonotonicNs::new(projected * SECOND),
        &original,
    ))?;
    product_ok(FixtureCombinationState::seed(
        &[label(11)?],
        product_ok(FixturePrincipalParameters::new(1.0 / 1024.0, 0.0))?,
        product_ok(FixtureCombinationParameters::new(2.0, 0.0))?,
        product_ok(FixtureMinimum::new(1))?,
        &batch,
        &strata()?,
    ))
}

/// D(M)=sign*(1/2+(M-2)/64), with a different actual-clock coefficient epoch.
/// # Errors
/// Preserve full chart/domain construction failures.
fn chart(sign: i8) -> TestResult<FixtureAffineChart> {
    product_ok(FixtureAffineChart::new(
        product_ok(FixtureChartFrames::new(
            label(17)?,
            label(23)?,
            label(19)?,
            label(29)?,
        ))?,
        product_ok(FixtureChartDomain::new(
            MonotonicNs::new(0),
            MonotonicNs::new(2 * SECOND),
            MonotonicNs::new(64 * SECOND),
        ))?,
        f64::from(sign) / 2.0,
        f64::from(sign) / 64.0,
    ))
}

/// Cold(M)=sign*(1/8+M/32); A=M/2 and b0=sign/16 are explicit fixture inputs.
/// # Errors
/// Preserve current map/full-chart/known-baseline construction failures.
fn clock_map(
    chart: &FixtureAffineChart,
    sign: i8,
    phase_error: f64,
) -> TestResult<FixtureControllerClockMap> {
    product_ok(FixtureControllerClockMap::new(
        chart,
        product_ok(FixturePhaseBaseline::new(f64::from(sign) / 16.0))?,
        FixtureControllerClockMapInput {
            reference: at(0, 0)?,
            valid_until: MonotonicNs::new(64 * SECOND),
            active_ratio: 0.5,
            active_ratio_error: 0.0,
            actual_phase: f64::from(sign) / 8.0,
            actual_phase_error: phase_error,
            actual_rate: f64::from(sign) / 32.0,
            actual_rate_error: 0.0,
        },
    ))
}

/// All limits and both lifetimes are explicit and pass their real constructors.
/// # Errors
/// Preserve automatic/Step/phase profile and exact-duration admission errors.
fn profile(threshold: f64, window: FixtureStepUpdateWindow) -> TestResult<FixturePhaseProfile> {
    profile_with_cap(threshold, window, 2.0)
}

/// Vary only the explicit phase cap, preserving the same checked automatic policy.
/// # Errors
/// Preserve all three real profile constructors' scalar/duration refusals.
fn profile_with_cap(
    threshold: f64,
    window: FixtureStepUpdateWindow,
    phase_cap: f64,
) -> TestResult<FixturePhaseProfile> {
    let limits: FixtureStepLimits =
        product_ok(FixtureStepLimits::new(1.0, FixtureStepDirections::Both))?;
    let automatic: FixtureAutomaticCorrectionProfile = product_ok(
        FixtureAutomaticCorrectionProfile::new(threshold, window, limits),
    )?;
    let phase: FixturePhaseProfile = product_ok(FixturePhaseProfile::new(
        ActiveAwakeNs::new(8 * SECOND).duration_since(ActiveAwakeNs::new(0))?,
        MonotonicNs::new(32 * SECOND).duration_since(MonotonicNs::new(0))?,
        phase_cap,
        2.0,
        4.0,
    ))?;
    Ok(phase.with_automatic_correction(automatic))
}

/// Opt the actual automatic owner into explicit adaptive bounds and a rate cap.
/// # Errors
/// Preserve all duration, adaptive, automatic and finite-profile admission errors.
fn adaptive_automatic_profile(
    minimum_seconds: u64,
    maximum_seconds: u64,
    small_debt_threshold: f64,
    transient_cap: f64,
) -> TestResult<FixturePhaseProfile> {
    if !(1..=64).contains(&minimum_seconds) || !(minimum_seconds..=64).contains(&maximum_seconds) {
        return Err(io::Error::other("adaptive horizon outside fixture table").into());
    }
    let minimum: ActiveAwakeDurationNs =
        ActiveAwakeNs::new(minimum_seconds * SECOND).duration_since(ActiveAwakeNs::new(0))?;
    let maximum: ActiveAwakeDurationNs =
        ActiveAwakeNs::new(maximum_seconds * SECOND).duration_since(ActiveAwakeNs::new(0))?;
    let adaptive: FixtureAdaptiveHorizonProfile = product_ok(FixtureAdaptiveHorizonProfile::new(
        4.0,
        minimum,
        maximum,
        small_debt_threshold,
    ))?;
    let phase: FixturePhaseProfile = product_ok(FixturePhaseProfile::new(
        ActiveAwakeNs::new(8 * SECOND).duration_since(ActiveAwakeNs::new(0))?,
        MonotonicNs::new(32 * SECOND).duration_since(MonotonicNs::new(0))?,
        2.0,
        transient_cap,
        4.0,
    ))?;
    let automatic: FixtureAutomaticCorrectionProfile =
        product_ok(FixtureAutomaticCorrectionProfile::new(
            1.0,
            FixtureStepUpdateWindow::Disabled,
            product_ok(FixtureStepLimits::new(1.0, FixtureStepDirections::Both))?,
        ))?;
    product_ok(
        phase
            .with_automatic_correction(automatic)
            .with_adaptive_horizon(adaptive),
    )
}

/// Lease S(4)=sign*5/8 with original chart epoch2, projection3 and decision4.
/// # Errors
/// Preserve independently valid setup failure before invoking the test body.
fn with_owner(
    sign: i8,
    gradient: i128,
    threshold: f64,
    window: FixtureStepUpdateWindow,
    action: impl for<'producer, 'chart> FnOnce(
        FixturePhasePlanOwner<'producer, 'chart>,
        FixtureControllerClockMap,
        &Source,
    ) -> TestResult,
) -> TestResult {
    if !matches!(sign, -1 | 1) || !(-(1_i128 << 32)..=(1_i128 << 32)).contains(&gradient) {
        return Err(io::Error::other("unsupported automatic fixture sign or gradient").into());
    }
    let source: Source = Source::new(
        0,
        i128::from(sign) * (5_i128 << 29) - 2 * gradient,
        gradient,
    )?;
    with_source_owner(sign, &source, threshold, window, action)
}

/// Lease the same real owner with independently selected original source rows.
/// # Errors
/// Preserve healthy setup before testing phase-cap or physical-zero admission.
fn with_source_owner(
    sign: i8,
    source: &Source,
    threshold: f64,
    window: FixtureStepUpdateWindow,
    action: impl for<'producer, 'chart> FnOnce(
        FixturePhasePlanOwner<'producer, 'chart>,
        FixtureControllerClockMap,
        &Source,
    ) -> TestResult,
) -> TestResult {
    with_source_profile(sign, source, profile(threshold, window)?, action)
}

/// Lease the same actual producer with an independently checked finite profile.
/// # Errors
/// Preserve actual source, chart, map and owner admission failures.
fn with_source_profile(
    sign: i8,
    source: &Source,
    profile: FixturePhaseProfile,
    action: impl for<'producer, 'chart> FnOnce(
        FixturePhasePlanOwner<'producer, 'chart>,
        FixtureControllerClockMap,
        &Source,
    ) -> TestResult,
) -> TestResult {
    let chart: FixtureAffineChart = chart(sign)?;
    let entry: FixtureChartInterval<'_> = source.entry(&chart, 3)?;
    let mut producer: FixtureCombinationState = seed(&entry, 3)?;
    let map: FixtureControllerClockMap = clock_map(&chart, sign, 0.0)?;
    let owner: FixturePhasePlanOwner<'_, '_> = product_ok(FixturePhasePlanOwner::new(
        &mut producer,
        &chart,
        FixtureRateSettlementCursor::new(&chart, clocks()?, label(1)?),
        at(2, 4)?,
        profile,
        product_ok(FixturePhaseBaseline::new(f64::from(sign) / 16.0))?,
    ))?;
    action(owner, map, source)
}

/// Reach real fitted rows, batch admission and the current-map receiving entry.
/// # Errors
/// Preserve genuine projection/batch and outer automatic admission failures.
fn receive(
    owner: &mut FixturePhasePlanOwner<'_, '_>,
    source: &Source,
    projected: u64,
    now: FixturePhaseNow,
    map: &FixtureControllerClockMap,
) -> TestResult<FixtureAutomaticReferenceAdmission> {
    let entries: [FixtureChartInterval<'_>; 1] = [source.entry(owner.chart(), projected)?];
    let batch: FixtureChartBatch<'_, '_> = product_ok(FixtureChartBatch::new(
        owner.chart(),
        MonotonicNs::new(projected * SECOND),
        &entries,
    ))?;
    product_ok(owner.receive_automatic_reference(&batch, &strata()?, now, map))
}

/// Actual requested operation identity, independent of its achieved outcome.
#[derive(Clone, Copy)]
struct Request {
    /// Shared operation ordinal obtained only from the automatic view.
    ordinal: NonZeroU64,
    /// Actual source emission associated with this finite intent.
    round: NonZeroU64,
    /// Issued immutable intent, not a current prediction or applied effect.
    intent: f64,
    /// Original active deadline that a retry must preserve.
    active_end: ActiveAwakeNs,
    /// Original monotonic deadline that a retry must preserve.
    monotonic_end: MonotonicNs,
    /// Frozen-intent transient request; Step carries no invented rate request.
    phase_rate: Option<f64>,
}

/// Borrow the actual automatic request and check the selected branch/literal intent.
/// # Errors
/// Preserve actual current-map issuance refusal.
/// # Panics
/// Reject chart-debt substitution, branch fallback or incorrect deadlines.
fn request(
    owner: &mut FixturePhasePlanOwner<'_, '_>,
    map: &FixtureControllerClockMap,
    now: FixturePhaseNow,
    step: bool,
    expected: f64,
) -> TestResult<Request> {
    let proposal: FixtureAutomaticProposal<'_> =
        product_ok(owner.issue_automatic(now, map, FixturePhaseResidualPermission::Allow))?;
    let request: Request = match proposal {
        FixtureAutomaticProposal::Phase(value) => {
            assert!(!step);
            assert_eq!(value.physical_intent_point(), expected);
            assert!(value.physical_intent_error() >= 0.0);
            assert_eq!(value.started().active(), now.active());
            assert_eq!(value.started().monotonic(), now.monotonic());
            assert_eq!(
                value.requested_aggregate_rate(),
                value.baseline().rate() + value.requested_transient_rate()
            );
            Request {
                ordinal: value.ordinal(),
                round: value.emitted_round(),
                intent: value.physical_intent_point(),
                active_end: value.active_deadline(),
                monotonic_end: value.monotonic_deadline(),
                phase_rate: Some(value.requested_transient_rate()),
            }
        }
        FixtureAutomaticProposal::Step(value) => {
            assert!(step);
            assert_eq!(value.physical_intent_point(), expected);
            assert_eq!(value.requested_displacement(), expected);
            assert!(value.physical_intent_error() >= 0.0);
            assert_eq!(value.started().active(), now.active());
            assert_eq!(value.started().monotonic(), now.monotonic());
            Request {
                ordinal: value.ordinal(),
                round: value.emitted_round(),
                intent: value.physical_intent_point(),
                active_end: value.active_deadline(),
                monotonic_end: value.monotonic_deadline(),
                phase_rate: None,
            }
        }
    };
    Ok(request)
}

/// Independently choose actual aggregate delivery and bind the current chart identity.
/// # Errors
/// Preserve existing span, frame-chain and scalar admission failures.
fn interval(
    chart: &FixtureAffineChart,
    ordinal: NonZeroU64,
    aggregate: f64,
) -> TestResult<FixtureSettledRateInterval> {
    interval_until(chart, ordinal, aggregate, at(3, 6)?)
}

/// Supply a separately chosen end while retaining the genuine issued start.
/// # Errors
/// Preserve checked span, delivery-rate and frame-chain admission failures.
fn interval_until(
    chart: &FixtureAffineChart,
    ordinal: NonZeroU64,
    aggregate: f64,
    end: FixturePhaseNow,
) -> TestResult<FixtureSettledRateInterval> {
    let frames: FixtureChartFrames = chart.frames();
    product_ok(FixtureSettledRateInterval::new(
        clocks()?,
        ordinal,
        product_ok(FixtureRateSpan::new(
            (ActiveAwakeNs::new(2 * SECOND), end.active()),
            (MonotonicNs::new(4 * SECOND), end.monotonic()),
        ))?,
        aggregate,
        product_ok(FixtureChartFrames::new(
            frames.target_frame(),
            frames.target_generation(),
            label(31)?,
            label(37)?,
        ))?,
        chart.domain(),
    ))
}

/// Extract only the asserted actual Known branch, retaining its real continuation.
/// # Errors
/// Refuse a wrong branch without manufacturing custody.
/// # Panics
/// Reject an unexpected outer refusal or ambiguous result.
fn known<'producer>(
    result: FixturePhaseSettlement<'producer, '_>,
) -> TestResult<FixturePhaseRetirement<'producer>> {
    assert!(
        matches!(&result, FixturePhaseSettlement::Known(_)),
        "expected Known Phase"
    );
    match result {
        FixturePhaseSettlement::Known(value) => Ok(value),
        _ => Err(io::Error::other("not Known Phase").into()),
    }
}

/// The actual receiver must publish the asserted real emission and branch.
/// # Errors
/// Preserve fixed expected-label construction failure.
/// # Panics
/// Reject `NoPlan`, a substituted round or a different selected operation.
fn accepted(
    value: FixtureAutomaticReferenceAdmission,
    round: u64,
    selection: FixtureAutomaticSelection,
) -> TestResult {
    match value {
        FixtureAutomaticReferenceAdmission::Accepted {
            emitted_round,
            selection: actual,
        } => {
            assert_eq!(emitted_round, label(round)?);
            assert_eq!(actual, selection);
        }
        FixtureAutomaticReferenceAdmission::AdmittedNoPlan { reason, .. } => {
            return Err(Box::new(reason));
        }
    }
    Ok(())
}

/// An unstarted owner exposes neither numerical predictions nor a stale failure.
/// # Panics
/// Reject preexisting intent, predicted error, prediction time or failure state.
fn assert_unstarted_automatic_status(owner: &FixturePhasePlanOwner<'_, '_>) {
    assert_eq!(
        owner
            .automatic_status()
            .and_then(|status| status.intent_error()),
        None
    );
    assert_eq!(
        owner
            .automatic_status()
            .and_then(|status| status.predicted_error()),
        None
    );
    assert_eq!(
        owner
            .automatic_status()
            .and_then(|status| status.last_prediction_at()),
        None
    );
    assert!(owner.automatic_prediction_failure().is_none());
}

/// Readback preserves exact finite threshold values; both zero signs mean zero.
/// # Errors
/// Preserve checked Step-limit and automatic-profile construction failures.
/// # Panics
/// Reject nonzero sign/magnitude changes, truncation or a substituted value.
fn assert_supported_threshold_readback() -> TestResult {
    let limits: FixtureStepLimits =
        product_ok(FixtureStepLimits::new(1.0, FixtureStepDirections::Both))?;
    let cases: [(f64, u64); 5] = [
        (0.0, 0x0000_0000_0000_0000),
        (-0.0, 0x0000_0000_0000_0000),
        (0.25, 0x3fd0_0000_0000_0000),
        (1.0, 0x3ff0_0000_0000_0000),
        (f64::MIN_POSITIVE, 0x0010_0000_0000_0000),
    ];
    for (threshold, expected_bits) in cases {
        let admitted: FixtureAutomaticCorrectionProfile =
            product_ok(FixtureAutomaticCorrectionProfile::new(
                threshold,
                FixtureStepUpdateWindow::Unlimited,
                limits,
            ))?;
        let actual: f64 = admitted.threshold_seconds();
        // Threshold zero has one numeric meaning; this is not the baseline's
        // separately specified signed-zero identity contract.
        let comparable: f64 = if actual == 0.0 { 0.0 } else { actual };
        assert_eq!(comparable.to_bits(), expected_bits);
    }
    Ok(())
}

/// A rejected ingress leaves this context-only owner's reference and cursor unused.
/// # Errors
/// Preserve fixed time and label construction failures.
/// # Panics
/// Reject published reference/debt/deadlines, changed readings or operation credit.
fn assert_reference_not_received(owner: &FixturePhasePlanOwner<'_, '_>) -> TestResult {
    assert_eq!(owner.current_time().active(), at(2, 4)?.active());
    assert_eq!(owner.current_time().monotonic(), at(2, 4)?.monotonic());
    assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
    assert!(owner.provenance().is_none());
    assert_eq!(owner.remaining_phase_seconds(), None);
    assert_eq!(owner.active_deadline(), None);
    assert_eq!(owner.monotonic_deadline(), None);
    assert!(owner.proposal().is_none());
    Ok(())
}

/// The adaptive time constant may lie below, at or above the original permission.
/// First-reference area is zero, so each explicit minimum selects the horizon.
/// With intent +/-3/8 second, the independent rates are +/-3/32, +/-3/64 and
/// +/-3/128; permission truncates duration only, never the rate denominator.
/// # Errors
/// Preserve real source/producer, opt-in profile and automatic issuance failures.
/// # Panics
/// Reject manual-view exposure, renewed permission or substituted timing fields.
#[test]
fn automatic_adaptive_horizon_keeps_original_permission_and_request_duration_distinct() -> TestResult
{
    let cases: [(u64, u64, u64, f64, f64); 3] = [
        (4, 4, 6, 3.0 / 32.0, 5.0 / 32.0),
        (8, 8, 10, 3.0 / 64.0, 7.0 / 64.0),
        (16, 8, 10, 3.0 / 128.0, 11.0 / 128.0),
    ];
    for sign in [-1_i8, 1] {
        for (horizon_seconds, duration_seconds, deadline_seconds, transient, aggregate) in cases {
            let source: Source = Source::new(0, i128::from(sign) * (5_i128 << 29), 0)?;
            let policy: FixturePhaseProfile =
                adaptive_automatic_profile(horizon_seconds, 16, 0.0, 2.0)?;
            with_source_profile(sign, &source, policy, |mut owner, map, source| {
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                assert!(owner.proposal().is_none());
                assert!(owner.step_proposal().is_none());
                let issued: FixtureAutomaticProposal<'_> = product_ok(owner.issue_automatic(
                    at(2, 4)?,
                    &map,
                    FixturePhaseResidualPermission::Allow,
                ))?;
                let FixtureAutomaticProposal::Phase(phase) = issued else {
                    return Err(io::Error::other("adaptive automatic Phase missing").into());
                };
                let horizon: ActiveAwakeDurationNs = phase.correction_horizon();
                let duration: ActiveAwakeDurationNs = phase.requested_active_duration();
                let deadline: ActiveAwakeNs = phase.requested_active_deadline();
                assert_eq!(horizon.nanoseconds(), horizon_seconds * SECOND);
                assert_eq!(duration.nanoseconds(), duration_seconds * SECOND);
                assert_eq!(deadline, ActiveAwakeNs::new(deadline_seconds * SECOND));
                assert_eq!(phase.active_deadline(), ActiveAwakeNs::new(10 * SECOND));
                assert_eq!(phase.monotonic_deadline(), MonotonicNs::new(36 * SECOND));
                assert_eq!(phase.started().active(), ActiveAwakeNs::new(2 * SECOND));
                assert_eq!(phase.started().monotonic(), MonotonicNs::new(4 * SECOND));
                assert_eq!(phase.physical_intent_point(), f64::from(sign) * 3.0 / 8.0);
                assert_eq!(
                    phase.requested_transient_rate().to_bits(),
                    (f64::from(sign) * transient).to_bits()
                );
                assert_eq!(
                    phase.requested_aggregate_rate().to_bits(),
                    (f64::from(sign) * aggregate).to_bits()
                );
                assert_eq!(phase.ordinal(), label(1)?);
                assert_eq!(phase.emitted_round(), label(1)?);
                assert!(owner.proposal().is_none());
                assert!(owner.step_proposal().is_none());
                Ok(())
            })?;
        }
    }
    Ok(())
}

/// A capped request retains its selected horizon without inventing delivered area.
/// Intent 3/8 over four seconds asks for 3/32, capped to 1/16; the actual
/// one-active-second aggregate 1/8 over baseline 1/16 leaves intent 5/16.
/// # Errors
/// Preserve actual source, issue, Known settlement and take-once resumption errors.
/// # Panics
/// Reject cap-derived duration, requested-as-applied credit or unsafe continuation.
#[test]
fn automatic_adaptive_rate_cap_preserves_timing_and_accounts_only_actual_delivery() -> TestResult {
    for sign in [-1_i8, 1] {
        let source: Source = Source::new(0, i128::from(sign) * (5_i128 << 29), 0)?;
        let policy: FixturePhaseProfile = adaptive_automatic_profile(4, 16, 0.0, 1.0 / 16.0)?;
        with_source_profile(sign, &source, policy, |mut owner, map, source| {
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Phase,
            )?;
            let issued: FixtureAutomaticProposal<'_> = product_ok(owner.issue_automatic(
                at(2, 4)?,
                &map,
                FixturePhaseResidualPermission::Allow,
            ))?;
            let FixtureAutomaticProposal::Phase(phase) = issued else {
                return Err(io::Error::other("capped automatic Phase missing").into());
            };
            assert_eq!(phase.correction_horizon().nanoseconds(), 4 * SECOND);
            assert_eq!(phase.requested_active_duration().nanoseconds(), 4 * SECOND);
            assert_eq!(
                phase.requested_active_deadline(),
                ActiveAwakeNs::new(6 * SECOND)
            );
            assert_eq!(phase.active_deadline(), ActiveAwakeNs::new(10 * SECOND));
            assert_eq!(phase.monotonic_deadline(), MonotonicNs::new(36 * SECOND));
            assert_eq!(phase.requested_transient_rate(), f64::from(sign) / 16.0);
            assert_eq!(phase.requested_aggregate_rate(), f64::from(sign) / 8.0);
            let ordinal: NonZeroU64 = phase.ordinal();
            assert!(owner.proposal().is_none());
            assert!(owner.step_proposal().is_none());
            let achieved: FixtureSettledRateInterval =
                interval(owner.chart(), ordinal, f64::from(sign) / 8.0)?;
            let mut retired: FixturePhaseRetirement<'_> = known(owner.settle(
                FixtureRateSettlement::Cancelled(achieved),
                Some(product_ok(FixturePhaseBaseline::new(
                    f64::from(sign) / 16.0,
                ))?),
                at(3, 6)?,
            ))?;
            assert_eq!(
                retired
                    .automatic_status()
                    .and_then(|status| status.intent_point()),
                Some(f64::from(sign) * 5.0 / 16.0)
            );
            let mut next: FixturePhasePlanOwner<'_, '_> =
                product_ok(retired.resume(at(3, 6)?, FixturePhaseResidualPermission::Allow))?;
            let rebound: FixtureControllerClockMap =
                rebound_map(next.chart(), sign, f64::from(sign) * 3.0 / 8.0)?;
            assert!(matches!(
                next.issue_automatic(at(3, 6)?, &rebound, FixturePhaseResidualPermission::Allow),
                Err(FixtureAutomaticError::CurrentPhysicalBelowIntent)
            ));
            assert!(next.proposal().is_none());
            assert!(next.step_proposal().is_none());
            assert_eq!(next.cursor().next_ordinal(), Some(label(2)?));
            Ok(())
        })?;
    }
    Ok(())
}

/// Actual Known delivery changes adaptive selection while original permission ages.
/// One active second, two monotonic seconds and aggregate 1/4 over baseline 1/16
/// reduce intent 3/8 to 3/16. Crossing the explicit 1/4 small-debt threshold
/// selects sixteen seconds; seven remaining seconds truncate only the request.
/// # Errors
/// Preserve genuine history, current-map admission, Known effect and resumption.
/// # Panics
/// Reject requested-time credit, renewed deadlines or lost residual permission.
#[test]
fn automatic_adaptive_known_residual_recomputes_horizon_from_actual_delivery() -> TestResult {
    for sign in [-1_i8, 1] {
        let gradient: i128 = i128::from(sign) * (1_i128 << 28);
        let source: Source = Source::new(0, i128::from(sign) * (4_i128 << 29), gradient)?;
        let policy: FixturePhaseProfile = adaptive_automatic_profile(4, 16, 1.0 / 4.0, 2.0)?;
        with_source_profile(sign, &source, policy, |mut owner, map, source| {
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Phase,
            )?;
            let issued: FixtureAutomaticProposal<'_> = product_ok(owner.issue_automatic(
                at(2, 4)?,
                &map,
                FixturePhaseResidualPermission::Allow,
            ))?;
            let FixtureAutomaticProposal::Phase(first) = issued else {
                return Err(io::Error::other("initial adaptive Phase missing").into());
            };
            assert_eq!(first.correction_horizon().nanoseconds(), 4 * SECOND);
            assert_eq!(first.requested_active_duration().nanoseconds(), 4 * SECOND);
            assert_eq!(
                first.requested_active_deadline(),
                ActiveAwakeNs::new(6 * SECOND)
            );
            assert_eq!(
                first.requested_transient_rate(),
                f64::from(sign) * 3.0 / 32.0
            );
            let ordinal: NonZeroU64 = first.ordinal();
            let round: NonZeroU64 = first.emitted_round();
            assert!(owner.proposal().is_none());
            assert!(owner.step_proposal().is_none());
            let achieved: FixtureSettledRateInterval =
                interval(owner.chart(), ordinal, f64::from(sign) / 4.0)?;
            let mut retired: FixturePhaseRetirement<'_> = known(owner.settle(
                FixtureRateSettlement::Cancelled(achieved),
                Some(product_ok(FixturePhaseBaseline::new(
                    f64::from(sign) / 16.0,
                ))?),
                at(3, 6)?,
            ))?;
            assert_eq!(
                retired
                    .automatic_status()
                    .and_then(|status| status.intent_point()),
                Some(f64::from(sign) * 3.0 / 16.0)
            );
            let mut next: FixturePhasePlanOwner<'_, '_> =
                product_ok(retired.resume(at(3, 6)?, FixturePhaseResidualPermission::Allow))?;
            let rebound: FixtureControllerClockMap =
                rebound_map(next.chart(), sign, f64::from(sign) / 2.0)?;
            assert!(matches!(
                next.issue_automatic(at(3, 6)?, &rebound, FixturePhaseResidualPermission::Deny),
                Err(FixtureAutomaticError::Phase {
                    source: FixturePhaseError::ResidualPermission
                })
            ));
            assert!(next.proposal().is_none());
            assert!(next.step_proposal().is_none());
            assert_eq!(next.cursor().next_ordinal(), Some(label(2)?));
            let continued: FixtureAutomaticProposal<'_> = product_ok(next.issue_automatic(
                at(3, 6)?,
                &rebound,
                FixturePhaseResidualPermission::Allow,
            ))?;
            let FixtureAutomaticProposal::Phase(second) = continued else {
                return Err(io::Error::other("residual adaptive Phase missing").into());
            };
            assert_eq!(second.correction_horizon().nanoseconds(), 16 * SECOND);
            assert_eq!(second.requested_active_duration().nanoseconds(), 7 * SECOND);
            assert_eq!(
                second.requested_active_deadline(),
                ActiveAwakeNs::new(10 * SECOND)
            );
            assert_eq!(second.active_deadline(), ActiveAwakeNs::new(10 * SECOND));
            assert_eq!(second.monotonic_deadline(), MonotonicNs::new(36 * SECOND));
            assert_eq!(second.started().active(), ActiveAwakeNs::new(3 * SECOND));
            assert_eq!(second.started().monotonic(), MonotonicNs::new(6 * SECOND));
            assert_eq!(second.physical_intent_point(), f64::from(sign) * 3.0 / 16.0);
            assert_eq!(
                second.requested_transient_rate(),
                f64::from(sign) * 3.0 / 256.0
            );
            assert_eq!(
                second.requested_aggregate_rate(),
                f64::from(sign) * 19.0 / 256.0
            );
            assert_eq!(second.ordinal(), label(2)?);
            assert_eq!(second.emitted_round(), round);
            assert!(next.proposal().is_none());
            assert!(next.step_proposal().is_none());
            Ok(())
        })?;
    }
    Ok(())
}

/// Raw constructor rejection must precede the accepted profile's actual consumer.
/// # Errors
/// Preserve checked Step/phase profile and genuine fixture construction failures.
/// # Panics
/// Reject unsupported raw thresholds or an implementation rejecting valid neighbors.
#[test]
fn raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance() -> TestResult {
    assert_supported_threshold_readback()?;
    let limits: FixtureStepLimits =
        product_ok(FixtureStepLimits::new(1.0, FixtureStepDirections::Both))?;
    for threshold in [
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE / 2.0,
    ] {
        assert!(matches!(
            FixtureAutomaticCorrectionProfile::new(
                threshold,
                FixtureStepUpdateWindow::Unlimited,
                limits
            ),
            Err(FixtureAutomaticError::Configuration { .. })
        ));
    }
    for window in [
        FixtureStepUpdateWindow::Disabled,
        FixtureStepUpdateWindow::FirstUpdates(label(1)?),
        FixtureStepUpdateWindow::Unlimited,
    ] {
        with_owner(1, 0, 0.0, window, |mut owner, map, source| {
            assert_unstarted_automatic_status(&owner);
            let selection: FixtureAutomaticSelection =
                if matches!(window, FixtureStepUpdateWindow::Disabled) {
                    FixtureAutomaticSelection::Phase
                } else {
                    FixtureAutomaticSelection::Step
                };
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                selection,
            )?;
            // Numerical enclosure is distinct from the 2^-12 statistical
            // residual: these fixed dyadic inputs require sub-microsecond error.
            let intent_error: f64 = owner
                .automatic_status()
                .and_then(|status| status.intent_error())
                .ok_or_else(|| io::Error::other("accepted intent error missing"))?;
            assert!(intent_error > 0.0 && intent_error < 1.0 / 1_048_576.0);
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.predicted_error()),
                Some(intent_error)
            );
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.last_prediction_at()),
                Some(MonotonicNs::new(4 * SECOND))
            );
            assert!(owner.automatic_prediction_failure().is_none());
            let proposal: FixtureAutomaticProposal<'_> = product_ok(owner.issue_automatic(
                at(2, 4)?,
                &map,
                FixturePhaseResidualPermission::Allow,
            ))?;
            match proposal {
                FixtureAutomaticProposal::Phase(value) => {
                    assert_eq!(selection, FixtureAutomaticSelection::Phase);
                    assert_eq!(value.ordinal(), label(1)?);
                    assert_eq!(value.physical_intent_point(), 3.0 / 8.0);
                    assert_eq!(value.physical_intent_error(), intent_error);
                    assert_eq!(value.started().active(), at(2, 4)?.active());
                    assert_eq!(value.started().monotonic(), at(2, 4)?.monotonic());
                    assert_eq!(
                        value.requested_aggregate_rate(),
                        value.baseline().rate() + value.requested_transient_rate()
                    );
                }
                FixtureAutomaticProposal::Step(value) => {
                    assert_eq!(selection, FixtureAutomaticSelection::Step);
                    assert_eq!(value.ordinal(), label(1)?);
                    assert_eq!(value.physical_intent_point(), 3.0 / 8.0);
                    assert_eq!(value.physical_intent_error(), intent_error);
                    assert_eq!(value.requested_displacement(), 3.0 / 8.0);
                    assert_eq!(value.started().active(), at(2, 4)?.active());
                    assert_eq!(value.started().monotonic(), at(2, 4)?.monotonic());
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// Automatic ingress on a manual owner preserves its actual round-one reference.
/// # Errors
/// Preserve genuine source, manual profile, batch and accepted receive failures.
/// # Panics
/// Reject a different refusal, changed state or consumption before manual admission.
#[test]
fn automatic_receiving_on_manual_owner_refuses_without_advancing_reference() -> TestResult {
    let source: Source = Source::new(0, 5_i128 << 29, 0)?;
    let manual: FixturePhaseProfile = product_ok(FixturePhaseProfile::new(
        ActiveAwakeNs::new(8 * SECOND).duration_since(ActiveAwakeNs::new(0))?,
        MonotonicNs::new(32 * SECOND).duration_since(MonotonicNs::new(0))?,
        2.0,
        2.0,
        4.0,
    ))?;
    with_source_profile(1, &source, manual, |mut owner, map, source| {
        let entries: [FixtureChartInterval<'_>; 1] = [source.entry(owner.chart(), 3)?];
        let batch: FixtureChartBatch<'_, '_> = product_ok(FixtureChartBatch::new(
            owner.chart(),
            MonotonicNs::new(3 * SECOND),
            &entries,
        ))?;
        assert!(matches!(
            owner.receive_automatic_reference(&batch, &strata()?, at(3, 6)?, &map),
            Err(FixtureAutomaticError::Disabled)
        ));
        assert_reference_not_received(&owner)?;
        assert!(owner.automatic_status().is_none());
        let admitted: FixturePhaseReferenceAdmission =
            product_ok(owner.receive_reference(&batch, &strata()?, at(3, 6)?))?;
        assert!(matches!(
            admitted,
            FixturePhaseReferenceAdmission::Accepted { emitted_round }
                if emitted_round == label(1)?
        ));
        assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
        assert_eq!(
            owner
                .provenance()
                .map(time_core::FixturePhaseProvenance::emitted_round),
            Some(label(1)?)
        );
        Ok(())
    })
}

/// A checked foreign map cannot spend producer or first-update eligibility.
/// # Errors
/// Preserve independently valid map/source construction and healthy same-batch receive.
/// # Panics
/// Reject a different cause, changed state, lost Step eligibility or a later round.
#[test]
fn foreign_map_at_automatic_receiving_preserves_round_and_first_update() -> TestResult {
    with_owner(
        1,
        0,
        1.0 / 4.0,
        FixtureStepUpdateWindow::FirstUpdates(label(1)?),
        |mut owner, map, source| {
            let other: FixtureAffineChart = product_ok(FixtureAffineChart::new(
                product_ok(FixtureChartFrames::new(
                    label(17)?,
                    label(23)?,
                    label(53)?,
                    label(59)?,
                ))?,
                owner.chart().domain(),
                1.0 / 2.0,
                1.0 / 64.0,
            ))?;
            let foreign: FixtureControllerClockMap = clock_map(&other, 1, 0.0)?;
            let entries: [FixtureChartInterval<'_>; 1] = [source.entry(owner.chart(), 3)?];
            let batch: FixtureChartBatch<'_, '_> = product_ok(FixtureChartBatch::new(
                owner.chart(),
                MonotonicNs::new(3 * SECOND),
                &entries,
            ))?;
            assert!(matches!(
                owner.receive_automatic_reference(&batch, &strata()?, at(3, 6)?, &foreign),
                Err(FixtureAutomaticError::ClockMap {
                    source: FixtureBaselineError::Map
                })
            ));
            assert_reference_not_received(&owner)?;
            assert_eq!(
                owner
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(1))
            );
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.last_counted_round()),
                None
            );
            assert_unstarted_automatic_status(&owner);
            assert!(owner.step_proposal().is_none());
            accepted(
                product_ok(owner.receive_automatic_reference(&batch, &strata()?, at(3, 6)?, &map))?,
                1,
                FixtureAutomaticSelection::Step,
            )?;
            assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
            assert_eq!(
                owner
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(0))
            );
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.last_counted_round()),
                Some(label(1)?)
            );
            Ok(())
        },
    )
}

/// Refuse an inconsistent Step publication before consuming the same receipt once.
/// # Errors
/// Preserve bad fixture readings and missing pending or known custody.
/// # Panics
/// Require the exact clock refusal and an unspent cursor before coherent retry.
fn settle_step_after_bad_publication<'producer>(
    owner: FixturePhasePlanOwner<'producer, '_>,
    receipt: FixtureStepCompletion,
) -> TestResult<FixtureStepRetirement<'producer>> {
    let inconsistent: FixtureStepSettlement<'_, '_> =
        owner.settle_step(FixtureStepFeedback::Known(receipt), at(4, 7)?);
    let FixtureStepSettlement::OuterRejected { owner, error } = inconsistent else {
        return Err(io::Error::other("inconsistent publication consumed Step").into());
    };
    assert!(matches!(
        error,
        FixtureStepError::Phase {
            source: FixturePhaseError::AutomaticClockRelation
        }
    ));
    assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
    let result: FixtureStepSettlement<'_, '_> =
        owner.settle_step(FixtureStepFeedback::Known(receipt), at(3, 6)?);
    assert!(matches!(&result, FixtureStepSettlement::Known(_)));
    let FixtureStepSettlement::Known(retired) = result else {
        return Err(io::Error::other("expected Known automatic Step").into());
    };
    Ok(retired)
}

/// The last positive window update is eligible before its count becomes zero.
/// # Errors
/// Preserve real history, profile, selected issue and completion admission.
/// # Panics
/// Reject chart-debt/physical substitution, lost eligibility or fake Step feedback.
#[test]
fn first_update_one_steps_in_both_signs_and_known_step_retains_separate_intent() -> TestResult {
    for sign in [-1_i8, 1] {
        with_owner(
            sign,
            i128::from(sign) << 25,
            1.0 / 4.0,
            FixtureStepUpdateWindow::FirstUpdates(label(1)?),
            |mut owner, map, source| {
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Step,
                )?;
                assert_eq!(
                    owner
                        .automatic_status()
                        .map(|status| status.remaining_updates()),
                    Some(Some(0))
                );
                assert_eq!(
                    owner
                        .automatic_status()
                        .and_then(|status| status.last_counted_round()),
                    Some(label(1)?)
                );
                assert_eq!(
                    owner.remaining_phase_seconds(),
                    Some(f64::from(sign) * 13.0 / 128.0)
                );
                let issued: Request = request(
                    &mut owner,
                    &map,
                    at(2, 4)?,
                    true,
                    f64::from(sign) * 3.0 / 8.0,
                )?;
                assert_eq!(issued.round, label(1)?);
                let delivery: FixtureSettledRateInterval =
                    interval(owner.chart(), issued.ordinal, f64::from(sign) / 16.0)?;
                let receipt: FixtureStepCompletion = product_ok(FixtureStepCompletion::new(
                    delivery,
                    f64::from(sign) / 8.0,
                    product_ok(FixtureChartFrames::new(
                        label(31)?,
                        label(37)?,
                        label(41)?,
                        label(43)?,
                    ))?,
                ))?;
                let mut retired: FixtureStepRetirement<'_> =
                    settle_step_after_bad_publication(owner, receipt)?;
                assert_eq!(retired.achieved_step_seconds(), f64::from(sign) / 8.0);
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.intent_point()),
                    Some(f64::from(sign) / 4.0)
                );
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.predicted_point()),
                    Some(f64::from(sign) * 13.0 / 64.0)
                );
                assert_eq!(
                    retired
                        .cursor()
                        .and_then(FixtureRateSettlementCursor::next_ordinal),
                    Some(label(2)?)
                );
                assert!(matches!(
                    retired.resume_fresh(at(4, 7)?),
                    Err(FixtureStepError::Phase {
                        source: FixturePhaseError::AutomaticClockRelation
                    })
                ));
                let mut next: FixturePhasePlanOwner<'_, '_> =
                    product_ok(retired.resume_fresh(at(3, 6)?))?;
                let rebound: FixtureControllerClockMap =
                    rebound_map(next.chart(), sign, f64::from(sign) * 7.0 / 16.0)?;
                assert!(matches!(
                    next.issue_automatic(
                        at(3, 6)?,
                        &rebound,
                        FixturePhaseResidualPermission::Allow
                    ),
                    Err(FixtureAutomaticError::NoDecision)
                ));
                assert_eq!(
                    next.automatic_status()
                        .map(|status| status.remaining_updates()),
                    Some(Some(0))
                );
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Return the independently known post-effect actual clock at M=6, not chart D.
/// # Errors
/// Preserve exact baseline and full current-map admission.
fn rebound_map(
    chart: &FixtureAffineChart,
    sign: i8,
    actual_phase: f64,
) -> TestResult<FixtureControllerClockMap> {
    product_ok(FixtureControllerClockMap::new(
        chart,
        product_ok(FixturePhaseBaseline::new(f64::from(sign) / 16.0))?,
        FixtureControllerClockMapInput {
            reference: at(3, 6)?,
            valid_until: MonotonicNs::new(64 * SECOND),
            active_ratio: 0.5,
            active_ratio_error: 0.0,
            actual_phase,
            actual_phase_error: 0.0,
            actual_rate: f64::from(sign) / 32.0,
            actual_rate_error: 0.0,
        },
    ))
}

/// Small updates spend eligibility too; an exhausted window cannot be restarted.
/// # Errors
/// Preserve fresh history/actual reference admission and selected proposal checks.
/// # Panics
/// Reject decrement-after-comparison, remaining-after eligibility or window refill.
#[test]
fn below_threshold_update_spends_window_and_only_fresh_updates_advance_it() -> TestResult {
    with_owner(
        1,
        0,
        0.5,
        FixtureStepUpdateWindow::FirstUpdates(label(2)?),
        |mut owner, map, source| {
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Phase,
            )?;
            assert_eq!(
                owner
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(1))
            );
            let replay: FixtureAutomaticReferenceAdmission =
                receive(&mut owner, source, 4, at(2, 4)?, &map)?;
            assert!(matches!(
                replay,
                FixtureAutomaticReferenceAdmission::AdmittedNoPlan {
                    emitted_round: None,
                    reason: FixtureAutomaticError::Phase {
                        source: FixturePhaseError::Reference {
                            source: FixtureReferenceInputError::NotReady
                        }
                    }
                }
            ));
            assert_eq!(
                owner
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(1))
            );
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.last_counted_round()),
                Some(label(1)?)
            );
            let second: Source = Source::new(3, 7_i128 << 29, 0)?;
            let second_admission: FixtureAutomaticReferenceAdmission =
                receive(&mut owner, &second, 5, at(3, 6)?, &map)?;
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.last_counted_round()),
                Some(label(2)?)
            );
            accepted(second_admission, 2, FixtureAutomaticSelection::Step)?;
            assert_eq!(
                owner
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(0))
            );
            let third: Source = Source::new(6, 15_i128 << 28, 0)?;
            accepted(
                receive(&mut owner, &third, 8, at(4, 8)?, &map)?,
                3,
                FixtureAutomaticSelection::Phase,
            )?;
            let issued: Request = request(&mut owner, &map, at(4, 8)?, false, 9.0 / 16.0)?;
            assert_eq!(issued.round, label(3)?);
            assert_eq!(
                owner
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(0))
            );
            Ok(())
        },
    )
}

/// Strict enclosure comparison refuses a threshold intersecting its nonzero bound.
/// # Errors
/// Preserve valid fixture and real receiving entry failures.
/// # Panics
/// Reject point-only equality, refunded post-credit refusal or a missing healthy neighbor.
#[test]
fn threshold_point_equality_is_explicit_ambiguity_with_consumed_reference_credit() -> TestResult {
    for (threshold, selection) in [
        (1.0 / 4.0, FixtureAutomaticSelection::Step),
        (1.0 / 2.0, FixtureAutomaticSelection::Phase),
    ] {
        with_owner(
            1,
            0,
            threshold,
            FixtureStepUpdateWindow::FirstUpdates(label(1)?),
            |mut owner, map, source| {
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    selection,
                )?;
                let issued: Request = request(
                    &mut owner,
                    &map,
                    at(2, 4)?,
                    selection == FixtureAutomaticSelection::Step,
                    3.0 / 8.0,
                )?;
                assert_eq!(issued.intent, 3.0 / 8.0);
                Ok(())
            },
        )?;
    }
    with_owner(
        1,
        0,
        3.0 / 8.0,
        FixtureStepUpdateWindow::FirstUpdates(label(1)?),
        |mut owner, map, source| {
            let result: FixtureAutomaticReferenceAdmission =
                receive(&mut owner, source, 3, at(2, 4)?, &map)?;
            assert!(
                matches!(result, FixtureAutomaticReferenceAdmission::AdmittedNoPlan { emitted_round: Some(round), reason: FixtureAutomaticError::AmbiguousThreshold } if round == label(1)?)
            );
            assert_eq!(
                owner
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(0))
            );
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.last_counted_round()),
                Some(label(1)?)
            );
            assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
            assert!(matches!(
                owner.issue_automatic(at(2, 4)?, &map, FixturePhaseResidualPermission::Allow),
                Err(FixtureAutomaticError::NoDecision)
            ));
            Ok(())
        },
    )
}

/// Legacy calls lacking current inputs cannot mint or expose automatic authority.
/// # Errors
/// Preserve actual fitted batches and healthy automatic issue construction.
/// # Panics
/// Reject any legacy receive/issue/Step/getter bypass or lost healthy operation.
#[test]
fn legacy_receiving_issuance_and_proposal_views_cannot_bypass_enabled_mode() -> TestResult {
    with_owner(
        1,
        0,
        1.0 / 4.0,
        FixtureStepUpdateWindow::Unlimited,
        |mut owner, map, source| {
            let entries: [FixtureChartInterval<'_>; 1] = [source.entry(owner.chart(), 3)?];
            let batch: FixtureChartBatch<'_, '_> = product_ok(FixtureChartBatch::new(
                owner.chart(),
                MonotonicNs::new(3 * SECOND),
                &entries,
            ))?;
            assert!(matches!(
                owner.receive_reference(&batch, &strata()?, at(2, 4)?),
                Err(FixturePhaseError::AutomaticInputsRequired)
            ));
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.last_counted_round()),
                None
            );
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Step,
            )?;
            assert!(matches!(
                owner.issue(at(2, 4)?, FixturePhaseResidualPermission::Allow),
                Err(FixturePhaseError::AutomaticInputsRequired)
            ));
            let substituted: FixtureStepLimits =
                product_ok(FixtureStepLimits::new(2.0, FixtureStepDirections::Both))?;
            assert!(matches!(
                owner.issue_step(
                    at(2, 4)?,
                    FixturePhaseResidualPermission::Allow,
                    substituted
                ),
                Err(FixtureStepError::Phase {
                    source: FixturePhaseError::AutomaticInputsRequired
                })
            ));
            assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
            let issued: Request = request(&mut owner, &map, at(2, 4)?, true, 3.0 / 8.0)?;
            assert_eq!(issued.ordinal, label(1)?);
            assert!(owner.proposal().is_none());
            assert!(owner.step_proposal().is_none());
            assert!(matches!(
                owner.issue_automatic(at(2, 4)?, &map, FixturePhaseResidualPermission::Allow),
                Err(FixtureAutomaticError::Phase {
                    source: FixturePhaseError::OutstandingOperation
                })
            ));
            Ok(())
        },
    )
}

/// Current prediction can refuse use but cannot replace or clamp frozen intent.
/// # Errors
/// Preserve real reference setup and accepted neighboring issuance.
/// # Panics
/// Reject sign/zero/shrinkage bypass, retargeting or lost unchanged credit.
#[test]
fn delayed_issue_refuses_shrink_zero_and_opposition_without_retargeting_intent() -> TestResult {
    for sign in [-1_i8, 1] {
        for (gradient, readings, family) in [
            (i128::from(sign) << 25, at(3, 6)?, 0_u8),
            (-i128::from(sign) * (1_i128 << 28), at(4, 8)?, 1_u8),
            (-i128::from(sign) * (1_i128 << 28), at(5, 10)?, 2_u8),
        ] {
            with_owner(
                sign,
                gradient,
                1.0,
                FixtureStepUpdateWindow::Disabled,
                |mut owner, map, source| {
                    accepted(
                        receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                        1,
                        FixtureAutomaticSelection::Phase,
                    )?;
                    let error: Option<FixtureAutomaticError> = owner
                        .issue_automatic(readings, &map, FixturePhaseResidualPermission::Allow)
                        .err();
                    match family {
                        0 => assert!(matches!(
                            error,
                            Some(FixtureAutomaticError::CurrentPhysicalBelowIntent)
                        )),
                        1 => assert!(matches!(
                            error,
                            Some(FixtureAutomaticError::CurrentPhysicalUnavailable)
                        )),
                        2 => assert!(matches!(
                            error,
                            Some(FixtureAutomaticError::CurrentPhysicalOpposesIntent)
                        )),
                        _ => {
                            return Err(
                                io::Error::other("unknown finite current-state case").into()
                            );
                        }
                    }
                    assert_eq!(
                        owner
                            .automatic_status()
                            .and_then(|status| status.intent_point()),
                        Some(f64::from(sign) * 3.0 / 8.0)
                    );
                    assert_eq!(
                        owner
                            .automatic_status()
                            .and_then(|status| status.last_counted_round()),
                        Some(label(1)?)
                    );
                    assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                    assert!(owner.proposal().is_none());
                    assert!(owner.step_proposal().is_none());
                    Ok(())
                },
            )?;
        }
        // Source grows faster than Cold: prediction7/16 does not refill intent3/8.
        with_owner(
            sign,
            i128::from(sign) << 28,
            1.0,
            FixtureStepUpdateWindow::Disabled,
            |mut owner, map, source| {
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                let issued: Request = request(
                    &mut owner,
                    &map,
                    at(3, 6)?,
                    false,
                    f64::from(sign) * 3.0 / 8.0,
                )?;
                assert_eq!(issued.ordinal, label(1)?);
                assert_eq!(
                    owner
                        .automatic_status()
                        .and_then(|status| status.predicted_point()),
                    Some(f64::from(sign) * 7.0 / 16.0)
                );
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// A no-effect retry retains original prediction bounds and consumed reference credit.
/// # Errors
/// Preserve fixed nonzero reference-label construction failure.
/// # Panics
/// Reject changed numerical errors, renewed update credit or substituted reference time.
fn assert_retry_reference_status(
    owner: &FixturePhasePlanOwner<'_, '_>,
    original_intent_error: Option<f64>,
    original_prediction_error: Option<f64>,
) -> TestResult {
    assert_eq!(
        owner
            .automatic_status()
            .and_then(|status| status.intent_error()),
        original_intent_error
    );
    assert_eq!(
        owner
            .automatic_status()
            .and_then(|status| status.predicted_error()),
        original_prediction_error
    );
    assert_eq!(
        owner
            .automatic_status()
            .and_then(|status| status.last_prediction_at()),
        Some(MonotonicNs::new(4 * SECOND))
    );
    assert!(owner.automatic_prediction_failure().is_none());
    assert_eq!(
        owner
            .automatic_status()
            .map(|status| status.remaining_updates()),
        Some(Some(0))
    );
    assert_eq!(
        owner
            .automatic_status()
            .and_then(|status| status.last_counted_round()),
        Some(label(1)?)
    );
    Ok(())
}

/// `NoEffect` spends only the issued ordinal; retry retains intent and deadlines.
/// # Errors
/// Preserve real receiving, `NoEffect` settlement and selected retry admission.
/// # Panics
/// Reject invented delivery, renewed allowance or residual-permission bypass.
#[test]
fn no_effect_retry_preserves_selected_reference_window_and_original_deadlines() -> TestResult {
    for step in [false, true] {
        let window: FixtureStepUpdateWindow = if step {
            FixtureStepUpdateWindow::FirstUpdates(label(1)?)
        } else {
            FixtureStepUpdateWindow::Disabled
        };
        with_owner(1, 0, 1.0 / 4.0, window, |mut owner, map, source| {
            let selection: FixtureAutomaticSelection = if step {
                FixtureAutomaticSelection::Step
            } else {
                FixtureAutomaticSelection::Phase
            };
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                selection,
            )?;
            let first: Request = request(&mut owner, &map, at(2, 4)?, step, 3.0 / 8.0)?;
            let original_intent_error: Option<f64> = owner
                .automatic_status()
                .and_then(|status| status.intent_error());
            let original_prediction_error: Option<f64> = owner
                .automatic_status()
                .and_then(|status| status.predicted_error());
            assert!(
                original_intent_error
                    .is_some_and(|error: f64| { error > 0.0 && error < 1.0 / 1_048_576.0 })
            );
            assert_eq!(original_prediction_error, original_intent_error);
            let mut next: FixturePhasePlanOwner<'_, '_> = if step {
                let result: FixtureStepSettlement<'_, '_> = owner.settle_step(
                    FixtureStepFeedback::ProvenNoEffect {
                        context: clocks()?,
                        ordinal: first.ordinal,
                    },
                    at(2, 4)?,
                );
                assert!(matches!(&result, FixtureStepSettlement::ProvenNoEffect(_)));
                match result {
                    FixtureStepSettlement::ProvenNoEffect(value) => value,
                    _ => return Err(io::Error::other("Step NoEffect missing").into()),
                }
            } else {
                let result: FixturePhaseSettlement<'_, '_> = owner.settle(
                    FixtureRateSettlement::ProvenNoEffect {
                        context: clocks()?,
                        ordinal: first.ordinal,
                    },
                    None,
                    at(2, 4)?,
                );
                assert!(matches!(&result, FixturePhaseSettlement::ProvenNoEffect(_)));
                match result {
                    FixturePhaseSettlement::ProvenNoEffect(value) => value,
                    _ => return Err(io::Error::other("Phase NoEffect missing").into()),
                }
            };
            assert!(matches!(
                next.issue_automatic(at(2, 4)?, &map, FixturePhaseResidualPermission::Deny),
                Err(FixtureAutomaticError::Phase {
                    source: FixturePhaseError::ResidualPermission
                } | FixtureAutomaticError::Step {
                    source: FixtureStepError::Phase {
                        source: FixturePhaseError::ResidualPermission
                    }
                })
            ));
            let retry: Request = request(&mut next, &map, at(2, 4)?, step, first.intent)?;
            assert_eq!(retry.ordinal, label(2)?);
            assert_eq!(retry.round, first.round);
            assert_eq!(retry.active_end, first.active_end);
            assert_eq!(retry.monotonic_end, first.monotonic_end);
            assert_retry_reference_status(&next, original_intent_error, original_prediction_error)?;
            Ok(())
        })?;
    }
    Ok(())
}

/// Known delivery accounts intent separately from source drift and chart debt.
/// # Errors
/// Preserve actual aggregate receipt, chart replacement and sole continuation.
/// # Panics
/// Reject chart-debt classification, source-drift credit or requested feedback.
#[test]
fn known_phase_full_and_partial_delivery_keep_three_distinct_quantities() -> TestResult {
    for sign in [-1_i8, 1] {
        for (aggregate, intent, prediction, actual_at_six, chart_debt) in [
            (7.0 / 16.0, 0.0, -3.0 / 64.0, 11.0 / 16.0, -35.0 / 128.0),
            (1.0 / 4.0, 3.0 / 16.0, 9.0 / 64.0, 1.0 / 2.0, -11.0 / 128.0),
        ] {
            with_owner(
                sign,
                i128::from(sign) << 25,
                1.0,
                FixtureStepUpdateWindow::Disabled,
                |mut owner, map, source| {
                    let signed: f64 = f64::from(sign);
                    accepted(
                        receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                        1,
                        FixtureAutomaticSelection::Phase,
                    )?;
                    let issued: Request =
                        request(&mut owner, &map, at(2, 4)?, false, signed * 3.0 / 8.0)?;
                    let achieved: FixtureSettledRateInterval =
                        interval(owner.chart(), issued.ordinal, signed * aggregate)?;
                    let mut retired: FixturePhaseRetirement<'_> = known(owner.settle(
                        FixtureRateSettlement::Cancelled(achieved),
                        Some(product_ok(FixturePhaseBaseline::new(signed / 16.0))?),
                        at(3, 6)?,
                    ))?;
                    assert_eq!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.intent_point()),
                        Some(signed * intent)
                    );
                    assert_eq!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.predicted_point()),
                        Some(signed * prediction)
                    );
                    assert_eq!(retired.remaining_phase_seconds(), Some(signed * chart_debt));
                    assert!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.intent_error())
                            .is_some_and(|error: f64| { error > 0.0 && error < 1.0 / 1_048_576.0 })
                    );
                    assert!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.predicted_error())
                            .is_some_and(|error: f64| { error > 0.0 && error < 1.0 / 1_048_576.0 })
                    );
                    assert_eq!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.last_prediction_at()),
                        Some(MonotonicNs::new(6 * SECOND))
                    );
                    assert!(retired.automatic_prediction_failure().is_none());
                    assert_eq!(
                        retired
                            .cursor()
                            .and_then(FixtureRateSettlementCursor::next_ordinal),
                        Some(label(2)?)
                    );
                    assert_eq!(retired.active_deadline(), Some(issued.active_end));
                    assert_eq!(retired.monotonic_deadline(), Some(issued.monotonic_end));
                    let mut next: FixturePhasePlanOwner<'_, '_> = product_ok(
                        retired.resume(at(3, 6)?, FixturePhaseResidualPermission::Allow),
                    )?;
                    let rebound: FixtureControllerClockMap =
                        rebound_map(next.chart(), sign, signed * actual_at_six)?;
                    let error: Option<FixtureAutomaticError> = next
                        .issue_automatic(at(3, 6)?, &rebound, FixturePhaseResidualPermission::Allow)
                        .err();
                    if intent == 0.0 {
                        assert!(matches!(error, Some(FixtureAutomaticError::NoUsefulIntent)));
                    } else {
                        assert!(matches!(
                            error,
                            Some(FixtureAutomaticError::CurrentPhysicalBelowIntent)
                        ));
                    }
                    assert_eq!(
                        next.automatic_status()
                            .and_then(|status| status.last_counted_round()),
                        Some(label(1)?)
                    );
                    assert_eq!(next.cursor().next_ordinal(), Some(label(2)?));
                    Ok(())
                },
            )?;
        }
    }
    Ok(())
}

/// Unknown consumes the actual operation and retains only historical intent.
/// # Errors
/// Preserve admitted reference/issue and exact current clock inputs.
/// # Panics
/// Reject fake delivery, useful retry entitlement or refunded window credit.
#[test]
fn unknown_phase_and_step_keep_historical_intent_and_terminal_cursor() -> TestResult {
    for step in [false, true] {
        let window: FixtureStepUpdateWindow = if step {
            FixtureStepUpdateWindow::FirstUpdates(label(1)?)
        } else {
            FixtureStepUpdateWindow::Disabled
        };
        with_owner(1, 0, 1.0 / 4.0, window, |mut owner, map, source| {
            let selection: FixtureAutomaticSelection = if step {
                FixtureAutomaticSelection::Step
            } else {
                FixtureAutomaticSelection::Phase
            };
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                selection,
            )?;
            let issued: Request = request(&mut owner, &map, at(2, 4)?, step, 3.0 / 8.0)?;
            let original_intent_error: Option<f64> = owner
                .automatic_status()
                .and_then(|status| status.intent_error());
            let original_prediction_error: Option<f64> = owner
                .automatic_status()
                .and_then(|status| status.predicted_error());
            assert!(
                original_intent_error
                    .is_some_and(|error: f64| { error > 0.0 && error < 1.0 / 1_048_576.0 })
            );
            assert_eq!(original_prediction_error, original_intent_error);
            let blocked: time_core::FixturePhaseBlocked<'_> = if step {
                match owner.settle_step(
                    FixtureStepFeedback::Unknown {
                        context: clocks()?,
                        ordinal: issued.ordinal,
                    },
                    at(2, 4)?,
                ) {
                    FixtureStepSettlement::Unknown(value) => value,
                    _ => return Err(io::Error::other("Step Unknown did not block").into()),
                }
            } else {
                match owner.settle(
                    FixtureRateSettlement::Unknown {
                        context: clocks()?,
                        ordinal: issued.ordinal,
                    },
                    None,
                    at(2, 4)?,
                ) {
                    FixturePhaseSettlement::Unknown(value) => value,
                    _ => return Err(io::Error::other("Phase Unknown did not block").into()),
                }
            };
            assert_eq!(
                blocked.cursor().status(),
                FixtureRateCursorStatus::Unresolved
            );
            assert_eq!(blocked.cursor().next_ordinal(), None);
            assert_eq!(
                blocked
                    .automatic_status()
                    .and_then(|status| status.intent_error()),
                original_intent_error
            );
            assert_eq!(
                blocked
                    .automatic_status()
                    .and_then(|status| status.predicted_error()),
                original_prediction_error
            );
            assert_eq!(
                blocked
                    .automatic_status()
                    .and_then(|status| status.last_prediction_at()),
                Some(MonotonicNs::new(4 * SECOND))
            );
            assert!(blocked.automatic_prediction_failure().is_none());
            assert_eq!(
                blocked
                    .automatic_status()
                    .and_then(|status| status.intent_point()),
                Some(3.0 / 8.0)
            );
            assert_eq!(
                blocked
                    .automatic_status()
                    .and_then(|status| status.last_counted_round()),
                Some(label(1)?)
            );
            assert_eq!(
                blocked
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(0))
            );
            Ok(())
        })?;
    }
    Ok(())
}

/// Immutable source slope must not be replaced by the assimilated frequency mean.
/// # Errors
/// Preserve genuine old/new histories, frequency-enabled construction and intake.
/// # Panics
/// Reject substituting fused mean for the original fitted source line.
#[test]
fn new_reference_physical_intent_uses_original_source_line_not_fused_frequency_prior() -> TestResult
{
    let old: Source = Source::new(0, 5_i128 << 29, 0)?;
    let fresh: Source = Source::new(3, 11_i128 << 28, 1_i128 << 28)?;
    let chart: FixtureAffineChart = chart(1)?;
    let original: FixtureChartInterval<'_> = old.entry(&chart, 3)?;
    let mut producer: FixtureCombinationState = seed(&original, 3)?;
    let map: FixtureControllerClockMap = clock_map(&chart, 1, 0.0)?;
    let frequency: FixtureFrequencyProfile = product_ok(FixtureFrequencyProfile::new(
        1.0,
        0.0,
        4.0,
        MonotonicNs::new(64 * SECOND).duration_since(MonotonicNs::new(0))?,
    ))?;
    let association: FixtureFrequencyClockAssociation =
        FixtureFrequencyClockAssociation::new(label(17)?, label(23)?, label(101)?, label(107)?);
    let mut owner: FixturePhasePlanOwner<'_, '_> =
        product_ok(FixturePhasePlanOwner::new_with_frequency(
            &mut producer,
            &chart,
            FixtureRateSettlementCursor::new(&chart, clocks()?, label(1)?),
            at(2, 4)?,
            profile(1.0, FixtureStepUpdateWindow::Disabled)?,
            product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?,
            frequency,
            association,
        ))?;
    accepted(
        receive(&mut owner, &old, 3, at(2, 4)?, &map)?,
        1,
        FixtureAutomaticSelection::Phase,
    )?;
    accepted(
        receive(&mut owner, &fresh, 5, at(3, 6)?, &map)?,
        2,
        FixtureAutomaticSelection::Phase,
    )?;
    assert_eq!(
        owner
            .frequency_history()
            .map(|history| history.mean_seconds_per_second()),
        Some(1.0 / 32.0)
    );
    // Fresh fitted chart gradient is3/64, while fused mean is2/64. With unequal
    // projection/decision epochs, incorrect fused extrapolation gives27/64.
    let issued: Request = request(&mut owner, &map, at(3, 6)?, false, 7.0 / 16.0)?;
    assert_eq!(issued.round, label(2)?);
    assert_ne!(issued.intent, 27.0 / 64.0);
    Ok(())
}

/// Pre-eligibility phase-cap refusal spends producer credit, not a Step window.
/// # Errors
/// Preserve genuine large and neighboring fresh source history admission.
/// # Panics
/// Reject early window debit, producer-credit refund or missing fresh recovery.
#[test]
fn phase_cap_no_plan_precedes_window_credit_but_fresh_recovery_counts_once() -> TestResult {
    let oversized: Source = Source::new(0, 15_i128 << 28, 0)?;
    let capped: FixturePhaseProfile = profile_with_cap(
        1.0 / 8.0,
        FixtureStepUpdateWindow::FirstUpdates(label(1)?),
        1.0 / 4.0,
    )?;
    with_source_profile(1, &oversized, capped, |mut owner, map, source| {
        let refusal: FixtureAutomaticReferenceAdmission =
            receive(&mut owner, source, 3, at(2, 4)?, &map)?;
        assert!(
            matches!(refusal, FixtureAutomaticReferenceAdmission::AdmittedNoPlan { emitted_round: Some(round), reason: FixtureAutomaticError::Phase { source: FixturePhaseError::PhaseEnvelope } } if round == label(1)?)
        );
        assert_eq!(
            owner
                .automatic_status()
                .map(|status| status.remaining_updates()),
            Some(Some(1))
        );
        assert_eq!(
            owner
                .automatic_status()
                .and_then(|status| status.last_counted_round()),
            None
        );
        assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
        let fresh: Source = Source::new(3, 1_i128 << 31, 0)?;
        accepted(
            receive(&mut owner, &fresh, 5, at(3, 6)?, &map)?,
            2,
            FixtureAutomaticSelection::Step,
        )?;
        assert_eq!(
            owner
                .automatic_status()
                .map(|status| status.remaining_updates()),
            Some(Some(0))
        );
        assert_eq!(
            owner
                .automatic_status()
                .and_then(|status| status.last_counted_round()),
            Some(label(2)?)
        );
        let issued: Request = request(&mut owner, &map, at(3, 6)?, true, 3.0 / 16.0)?;
        assert_eq!(issued.ordinal, label(1)?);
        Ok(())
    })
}

/// A large chart offset is not useful physical intent when Cold cancels Source.
/// # Errors
/// Preserve real source, current-map and selected receiving construction.
/// # Panics
/// Reject chart-debt substitution or a zero-overlapping intent command.
#[test]
fn current_physical_zero_and_uncertainty_overlap_issue_no_command() -> TestResult {
    for phase_error in [0.0, 1.0 / 2.0] {
        with_owner(
            1,
            0,
            1.0,
            FixtureStepUpdateWindow::Disabled,
            |mut owner, _ordinary, source| {
                let map: FixtureControllerClockMap = if phase_error == 0.0 {
                    product_ok(FixtureControllerClockMap::new(
                        owner.chart(),
                        product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?,
                        FixtureControllerClockMapInput {
                            reference: at(0, 0)?,
                            valid_until: MonotonicNs::new(64 * SECOND),
                            active_ratio: 0.5,
                            active_ratio_error: 0.0,
                            actual_phase: 1.0 / 2.0,
                            actual_phase_error: 0.0,
                            actual_rate: 1.0 / 32.0,
                            actual_rate_error: 0.0,
                        },
                    ))?
                } else {
                    clock_map(owner.chart(), 1, phase_error)?
                };
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                assert!(matches!(
                    owner.issue_automatic(at(2, 4)?, &map, FixturePhaseResidualPermission::Allow),
                    Err(FixtureAutomaticError::NoUsefulIntent)
                ));
                assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                assert_eq!(owner.remaining_phase_seconds(), Some(7.0 / 64.0));
                // New evidence creates a useful intent with the SAME map. The zero
                // case has Source=15/16, Cold=11/16; the broad-bound case has
                // the same Source, Cold=5/16 and uncertainty1/2.
                let expected: f64 = if phase_error == 0.0 {
                    1.0 / 4.0
                } else {
                    5.0 / 8.0
                };
                let fresh: Source = Source::new(3, 15_i128 << 28, 0)?;
                accepted(
                    receive(&mut owner, &fresh, 5, at(3, 6)?, &map)?,
                    2,
                    FixtureAutomaticSelection::Phase,
                )?;
                let issued: Request = request(&mut owner, &map, at(3, 6)?, false, expected)?;
                assert_eq!(issued.round, label(2)?);
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// A compliant partial correction can continue with old intent and original cutoffs.
/// # Errors
/// Preserve real Known feedback, replacement map and one actual continuation.
/// # Panics
/// Reject chart-overshoot confusion, prediction-as-credit or renewed deadlines.
#[test]
fn known_residual_uses_remaining_intent_and_original_reference_deadlines() -> TestResult {
    with_owner(
        1,
        1_i128 << 28,
        1.0,
        FixtureStepUpdateWindow::Disabled,
        |mut owner, map, source| {
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Phase,
            )?;
            let first: Request = request(&mut owner, &map, at(2, 4)?, false, 3.0 / 8.0)?;
            assert_eq!(first.phase_rate, Some(3.0 / 64.0));
            let achieved: FixtureSettledRateInterval =
                interval(owner.chart(), first.ordinal, 1.0 / 4.0)?;
            let mut retired: FixturePhaseRetirement<'_> = known(owner.settle(
                FixtureRateSettlement::Cancelled(achieved),
                Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                at(3, 6)?,
            ))?;
            assert_eq!(
                retired
                    .automatic_status()
                    .and_then(|status| status.intent_point()),
                Some(3.0 / 16.0)
            );
            assert_eq!(
                retired
                    .automatic_status()
                    .and_then(|status| status.predicted_point()),
                Some(1.0 / 4.0)
            );
            assert!(matches!(
                retired.resume(at(4, 7)?, FixturePhaseResidualPermission::Allow),
                Err(FixturePhaseError::AutomaticClockRelation)
            ));
            assert_eq!(
                retired.current_time().map(|value| value.monotonic()),
                Some(MonotonicNs::new(6 * SECOND))
            );
            let mut next: FixturePhasePlanOwner<'_, '_> =
                product_ok(retired.resume(at(3, 6)?, FixturePhaseResidualPermission::Allow))?;
            let map: FixtureControllerClockMap = rebound_map(next.chart(), 1, 1.0 / 2.0)?;
            let second: Request = request(&mut next, &map, at(3, 6)?, false, 3.0 / 16.0)?;
            assert_eq!(second.phase_rate, Some(3.0 / 112.0));
            assert_eq!(second.ordinal, label(2)?);
            assert_eq!(second.round, first.round);
            assert_eq!(second.active_end, first.active_end);
            assert_eq!(second.monotonic_end, first.monotonic_end);
            assert_eq!(
                next.automatic_status()
                    .and_then(|status| status.last_counted_round()),
                Some(first.round)
            );
            Ok(())
        },
    )
}

/// Known feedback commits its actual span and ordinal before later accounting.
/// # Errors
/// Preserve nonzero-label construction and report missing real cursor custody.
/// # Panics
/// Reject a lost receipt, refunded operation, changed endpoint or renewed lease.
fn assert_known_consumed(
    retired: &FixturePhaseRetirement<'_>,
    issued: Request,
    end: FixturePhaseNow,
) -> TestResult {
    assert!(matches!(
        retired.event(),
        FixtureRateSettlement::Cancelled(_)
    ));
    let cursor: &FixtureRateSettlementCursor = retired
        .cursor()
        .ok_or_else(|| io::Error::other("Known Phase lost cursor custody"))?;
    assert_eq!(cursor.status(), FixtureRateCursorStatus::Pending);
    assert_eq!(cursor.next_ordinal(), Some(label(2)?));
    assert_eq!(cursor.last_active_end(), Some(end.active()));
    assert_eq!(cursor.last_monotonic_end(), Some(end.monotonic()));
    assert_eq!(issued.active_end, ActiveAwakeNs::new(10 * SECOND));
    assert_eq!(issued.monotonic_end, MonotonicNs::new(36 * SECOND));
    assert_eq!(retired.active_deadline(), Some(issued.active_end));
    assert_eq!(retired.monotonic_deadline(), Some(issued.monotonic_end));
    assert_eq!(
        retired.current_time().map(|now| now.active()),
        Some(end.active())
    );
    assert_eq!(
        retired.current_time().map(|now| now.monotonic()),
        Some(end.monotonic())
    );
    Ok(())
}

/// Physical intent governs continuation even when the reference chart disagrees.
/// # Errors
/// Preserve actual histories, Known feedback and the sole residual transfer.
/// # Panics
/// Reject chart-sign refusal, erased actual delivery or renewed reference limits.
#[test]
fn opposite_chart_debt_and_physical_intent_allow_known_partial_continuation() -> TestResult {
    let cases: [(i128, f64, f64, f64); 2] = [
        (3_i128 << 29, 1.0 / 8.0, -9.0 / 64.0, -13.0 / 64.0),
        (5_i128 << 29, 3.0 / 8.0, 7.0 / 64.0, 3.0 / 64.0),
    ];
    for (source_phase, initial_intent, initial_chart_debt, remaining_chart_debt) in cases {
        let source: Source = Source::new(0, source_phase, 0)?;
        with_source_owner(
            1,
            &source,
            1.0,
            FixtureStepUpdateWindow::Disabled,
            |mut owner, map, source| {
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                // The admitted chart estimate is at M3: D(3)=33/64.
                // The physical decision is at M4: Cold(4)=1/4.
                assert_eq!(owner.remaining_phase_seconds(), Some(initial_chart_debt));
                let issued: Request = request(&mut owner, &map, at(2, 4)?, false, initial_intent)?;
                let receipt: FixtureSettledRateInterval =
                    interval(owner.chart(), issued.ordinal, 1.0 / 8.0)?;
                let mut retired: FixturePhaseRetirement<'_> = known(owner.settle(
                    FixtureRateSettlement::Cancelled(receipt),
                    Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                    at(3, 6)?,
                ))?;
                assert_known_consumed(&retired, issued, at(3, 6)?)?;
                // One active second delivers exactly 1/8-1/16=1/16 transient.
                assert_eq!(
                    retired.remaining_phase_seconds(),
                    Some(remaining_chart_debt)
                );
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.intent_point()),
                    Some(initial_intent - 1.0 / 16.0)
                );
                assert!(retired.debt_error().is_none());
                assert!(retired.automatic_prediction_failure().is_none());
                let next: FixturePhasePlanOwner<'_, '_> =
                    product_ok(retired.resume(at(3, 6)?, FixturePhaseResidualPermission::Allow))?;
                assert_eq!(next.cursor().next_ordinal(), Some(label(2)?));
                assert_eq!(next.remaining_phase_seconds(), Some(remaining_chart_debt));
                assert_eq!(next.active_deadline(), Some(issued.active_end));
                assert_eq!(next.monotonic_deadline(), Some(issued.monotonic_end));
                assert_eq!(
                    next.automatic_status()
                        .and_then(|status| status.last_counted_round()),
                    Some(issued.round)
                );
                assert_eq!(
                    next.automatic_status()
                        .map(|status| status.remaining_updates()),
                    Some(Some(0))
                );
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// A map diagnostic is a retained typed cause, not an absent prediction alone.
/// # Panics
/// Reject a lost original cause or an error invented on the healthy map neighbor.
fn assert_map_failure(error: Option<&FixtureAutomaticError>, expired: bool) {
    if expired {
        assert!(matches!(
            error,
            Some(FixtureAutomaticError::ClockMap {
                source: FixtureBaselineError::Map
            })
        ));
    } else {
        assert!(error.is_none());
    }
}

/// Actual Unknown preserves earlier facts and the first cause without new effects.
/// # Errors
/// Preserve expected fixture-label construction failures.
/// # Panics
/// Reject a revived cursor, invented endpoint, lost error or retargeted intent.
fn assert_unknown_after_residual(
    blocked: &time_core::FixturePhaseBlocked<'_>,
    expired: bool,
    intent_error: Option<f64>,
    prediction_error: Option<f64>,
) -> TestResult {
    assert_map_failure(blocked.automatic_prediction_failure(), expired);
    assert_eq!(
        blocked.cursor().status(),
        FixtureRateCursorStatus::Unresolved
    );
    assert_eq!(blocked.cursor().next_ordinal(), None);
    assert_eq!(
        blocked.cursor().last_active_end(),
        Some(ActiveAwakeNs::new(3 * SECOND))
    );
    assert_eq!(
        blocked.cursor().last_monotonic_end(),
        Some(MonotonicNs::new(6 * SECOND))
    );
    assert_eq!(
        blocked
            .automatic_status()
            .and_then(|status| status.intent_point()),
        Some(3.0 / 16.0)
    );
    assert_eq!(
        blocked
            .automatic_status()
            .and_then(|status| status.intent_error()),
        intent_error
    );
    assert_eq!(
        blocked
            .automatic_status()
            .and_then(|status| status.predicted_point()),
        Some(1.0 / 4.0)
    );
    assert_eq!(
        blocked
            .automatic_status()
            .and_then(|status| status.predicted_error()),
        prediction_error
    );
    assert_eq!(
        blocked
            .automatic_status()
            .and_then(|status| status.last_prediction_at()),
        Some(MonotonicNs::new(6 * SECOND))
    );
    assert_eq!(
        blocked
            .automatic_status()
            .and_then(|status| status.last_counted_round()),
        Some(label(1)?)
    );
    assert_eq!(
        blocked
            .automatic_status()
            .map(|status| status.remaining_updates()),
        Some(Some(0))
    );
    assert_eq!(
        blocked.automatic_status().map(|status| status.selection()),
        Some(FixtureAutomaticSelection::Unavailable)
    );
    Ok(())
}

/// Construct the checked baseline-held map with an explicit monotonic deadline.
/// # Errors
/// Preserve real baseline, clock and map constructor refusals without an assertion.
fn diagnostic_map_until(
    chart: &FixtureAffineChart,
    valid_until: MonotonicNs,
) -> TestResult<FixtureControllerClockMap> {
    let baseline: FixturePhaseBaseline = FixturePhaseBaseline::new(1.0 / 16.0)?;
    let input: FixtureControllerClockMapInput = FixtureControllerClockMapInput {
        reference: at(0, 0)?,
        valid_until,
        active_ratio: 0.5,
        active_ratio_error: 0.0,
        actual_phase: 1.0 / 8.0,
        actual_phase_error: 0.0,
        actual_rate: 1.0 / 32.0,
        actual_rate_error: 0.0,
    };
    Ok(FixtureControllerClockMap::new(chart, baseline, input)?)
}

/// A first post-consumption map failure follows its sole real owner into Unknown.
/// # Errors
/// Preserve real map/source construction, Known retirement and residual issuance.
/// # Panics
/// Reject erased diagnostics at any custody boundary or reissued reference limits.
#[test]
fn known_map_failure_survives_retirement_residual_owner_and_next_unknown() -> TestResult {
    let validities: [u64; 2] = [5, 64];
    for valid_until in validities {
        with_owner(
            1,
            1_i128 << 28,
            1.0,
            FixtureStepUpdateWindow::Disabled,
            |mut owner, _ordinary, source| {
                let expired: bool = valid_until == 5;
                let map: FixtureControllerClockMap = product_ok(diagnostic_map_until(
                    owner.chart(),
                    MonotonicNs::new(valid_until * SECOND),
                ))?;
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                let first: Request = request(&mut owner, &map, at(2, 4)?, false, 3.0 / 8.0)?;
                let receipt: FixtureSettledRateInterval =
                    interval(owner.chart(), first.ordinal, 1.0 / 4.0)?;
                let mut retired: FixturePhaseRetirement<'_> = known(owner.settle(
                    FixtureRateSettlement::Cancelled(receipt),
                    Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                    at(3, 6)?,
                ))?;
                assert_known_consumed(&retired, first, at(3, 6)?)?;
                assert!(retired.replacement().is_ok());
                assert_map_failure(retired.automatic_prediction_failure(), expired);
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.intent_point()),
                    Some(3.0 / 16.0)
                );
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.predicted_point()),
                    if expired { None } else { Some(1.0 / 4.0) }
                );
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.predicted_error())
                        .is_some(),
                    !expired
                );
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.last_prediction_at()),
                    if expired {
                        None
                    } else {
                        Some(MonotonicNs::new(6 * SECOND))
                    }
                );
                let mut next: FixturePhasePlanOwner<'_, '_> =
                    product_ok(retired.resume(at(3, 6)?, FixturePhaseResidualPermission::Allow))?;
                assert_map_failure(next.automatic_prediction_failure(), expired);
                let rebound: FixtureControllerClockMap = rebound_map(next.chart(), 1, 1.0 / 2.0)?;
                let second: Request = request(&mut next, &rebound, at(3, 6)?, false, 3.0 / 16.0)?;
                assert_eq!(second.ordinal, label(2)?);
                assert_eq!(second.round, first.round);
                assert_eq!(second.active_end, first.active_end);
                assert_eq!(second.monotonic_end, first.monotonic_end);
                assert_map_failure(next.automatic_prediction_failure(), expired);
                let prediction_error: Option<f64> = next
                    .automatic_status()
                    .and_then(|status| status.predicted_error());
                let intent_error: Option<f64> = next
                    .automatic_status()
                    .and_then(|status| status.intent_error());
                assert!(
                    prediction_error
                        .is_some_and(|error: f64| error > 0.0 && error < 1.0 / 1_048_576.0)
                );
                assert!(
                    intent_error.is_some_and(|error: f64| error > 0.0 && error < 1.0 / 1_048_576.0)
                );
                let blocked: time_core::FixturePhaseBlocked<'_> = match next.settle(
                    FixtureRateSettlement::Unknown {
                        context: clocks()?,
                        ordinal: second.ordinal,
                    },
                    None,
                    at(3, 6)?,
                ) {
                    FixturePhaseSettlement::Unknown(value) => value,
                    _ => return Err(io::Error::other("residual Unknown did not block").into()),
                };
                assert_unknown_after_residual(&blocked, expired, intent_error, prediction_error)
            },
        )?;
    }
    Ok(())
}

/// Missing or changed observed baseline preserves the actual Known effect first.
/// # Errors
/// Preserve real Phase construction and the matching-baseline healthy control.
/// # Panics
/// Reject missing original typed diagnostics, refunded delivery or invented intent.
#[test]
fn known_phase_baseline_failures_retain_exact_automatic_diagnostic_after_consumption() -> TestResult
{
    let observations: [Option<f64>; 3] = [None, Some(1.0 / 8.0), Some(1.0 / 16.0)];
    for observed_rate in observations {
        with_owner(
            1,
            0,
            1.0,
            FixtureStepUpdateWindow::Disabled,
            |mut owner, map, source| {
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                let issued: Request = request(&mut owner, &map, at(2, 4)?, false, 3.0 / 8.0)?;
                let receipt: FixtureSettledRateInterval =
                    interval(owner.chart(), issued.ordinal, 1.0 / 4.0)?;
                let observed: Option<FixturePhaseBaseline> =
                    product_ok(observed_rate.map(FixturePhaseBaseline::new).transpose())?;
                let retired: FixturePhaseRetirement<'_> = known(owner.settle(
                    FixtureRateSettlement::Cancelled(receipt),
                    observed,
                    at(3, 6)?,
                ))?;
                assert_known_consumed(&retired, issued, at(3, 6)?)?;
                assert!(retired.replacement().is_ok());
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.predicted_point()),
                    Some(1.0 / 8.0)
                );
                match observed_rate {
                    None => assert!(matches!(
                        retired.automatic_prediction_failure(),
                        Some(FixtureAutomaticError::Phase {
                            source: FixturePhaseError::BaselineUnavailable
                        })
                    )),
                    Some(rate) if rate.to_bits() == (1.0_f64 / 8.0).to_bits() => assert!(matches!(
                        retired.automatic_prediction_failure(),
                        Some(FixtureAutomaticError::Phase {
                            source: FixturePhaseError::BaselineChanged
                        })
                    )),
                    Some(_) => assert!(retired.automatic_prediction_failure().is_none()),
                }
                let matched: bool = observed_rate == Some(1.0 / 16.0);
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.intent_point()),
                    Some(if matched { 3.0 / 16.0 } else { 3.0 / 8.0 })
                );
                assert_eq!(
                    retired.remaining_phase_seconds(),
                    if matched { Some(-5.0 / 64.0) } else { None }
                );
                assert_eq!(
                    retired.automatic_status().map(|status| status.selection()),
                    Some(if matched {
                        FixtureAutomaticSelection::Phase
                    } else {
                        FixtureAutomaticSelection::Refused
                    })
                );
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Finite-normal actual input can overflow intent arithmetic after cursor charge.
/// # Errors
/// Preserve real two-second interval admission and the finite neighboring receipt.
/// # Panics
/// Reject a later prediction cause replacing the first exact intent failure.
#[test]
fn known_phase_overflow_retains_original_aggregate_delivery_intent_cause() -> TestResult {
    let aggregates: [f64; 2] = [1.0 / 4.0, f64::MAX];
    for aggregate in aggregates {
        with_owner(
            1,
            0,
            1.0,
            FixtureStepUpdateWindow::Disabled,
            |mut owner, map, source| {
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                let issued: Request = request(&mut owner, &map, at(2, 4)?, false, 3.0 / 8.0)?;
                let receipt: FixtureSettledRateInterval =
                    interval_until(owner.chart(), issued.ordinal, aggregate, at(4, 8)?)?;
                let retired: FixturePhaseRetirement<'_> = known(owner.settle(
                    FixtureRateSettlement::Cancelled(receipt),
                    Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                    at(4, 8)?,
                ))?;
                assert_known_consumed(&retired, issued, at(4, 8)?)?;
                if aggregate.to_bits() == f64::MAX.to_bits() {
                    // MAX is legal stored input; its first primitive MAX*2 is not finite.
                    assert!(matches!(
                        retired.automatic_prediction_failure(),
                        Some(FixtureAutomaticError::IntentNumeric {
                            source: FixturePhaseNumericError::Arithmetic {
                                step: FixturePhaseNumericStep::AggregateDelivery,
                                source: FitError::Arithmetic {
                                    stage: ArithmeticStage::Coefficients,
                                    operation: ArithmeticOperation::Multiply,
                                    issue: ArithmeticIssue::NonFinite,
                                },
                            },
                        })
                    ));
                    assert!(retired.replacement().is_err());
                    assert_eq!(retired.remaining_phase_seconds(), None);
                    assert_eq!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.intent_point()),
                        Some(3.0 / 8.0)
                    );
                    assert_eq!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.predicted_point()),
                        None
                    );
                    assert_eq!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.predicted_error()),
                        None
                    );
                } else {
                    // Two active seconds deliver 2*(1/4-1/16)=3/8 transient.
                    assert!(retired.automatic_prediction_failure().is_none());
                    assert!(retired.replacement().is_ok());
                    assert_eq!(retired.remaining_phase_seconds(), Some(-17.0 / 64.0));
                    assert_eq!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.intent_point()),
                        Some(0.0)
                    );
                    assert_eq!(
                        retired
                            .automatic_status()
                            .and_then(|status| status.predicted_point()),
                        Some(-1.0 / 8.0)
                    );
                }
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// A selected Step cannot fall back when current uncertainty loses its threshold.
/// # Errors
/// Preserve real initial Step selection and independently widened current map.
/// # Panics
/// Reject silent Phase fallback, threshold-point comparison or refunded credit.
#[test]
fn selected_step_losing_current_threshold_support_never_falls_back_to_phase() -> TestResult {
    with_owner(
        1,
        0,
        1.0 / 4.0,
        FixtureStepUpdateWindow::FirstUpdates(label(1)?),
        |mut owner, map, source| {
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Step,
            )?;
            let uncertain: FixtureControllerClockMap = clock_map(owner.chart(), 1, 3.0 / 16.0)?;
            assert!(matches!(
                owner.issue_automatic(at(2, 4)?, &uncertain, FixturePhaseResidualPermission::Allow),
                Err(FixtureAutomaticError::StepThresholdNoLongerSupported)
            ));
            assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
            assert_eq!(
                owner.automatic_status().map(|status| status.selection()),
                Some(FixtureAutomaticSelection::Step)
            );
            assert_eq!(
                owner
                    .automatic_status()
                    .map(|status| status.remaining_updates()),
                Some(Some(0))
            );
            assert!(owner.proposal().is_none());
            assert!(owner.step_proposal().is_none());
            // Restored supported current inputs do not create another reference or
            // another eligibility credit, and still use the originally selected Step.
            let issued: Request = request(&mut owner, &map, at(2, 4)?, true, 3.0 / 8.0)?;
            assert_eq!(issued.ordinal, label(1)?);
            assert_eq!(issued.round, label(1)?);
            Ok(())
        },
    )
}

/// An out-of-contract Step aggregate remains Known before baseline refusal.
/// A map ending at six monotonic seconds covers delivery. A five-second map expires first.
/// # Errors
/// Preserve actual Step/interval construction and consuming settlement.
/// # Panics
/// Reject erased effects, hidden prediction failures or a useful continuation.
#[test]
fn known_step_baseline_mismatch_retains_actual_intent_and_prediction_before_refusal() -> TestResult
{
    let cases: [(u64, Option<f64>); 3] = [(64, Some(5.0 / 64.0)), (6, Some(5.0 / 64.0)), (5, None)];
    for (valid_until, expected_prediction) in cases {
        let expired: bool = expected_prediction.is_none();
        with_owner(
            1,
            1_i128 << 25,
            1.0 / 4.0,
            FixtureStepUpdateWindow::Unlimited,
            |mut owner, _ordinary, source| {
                let map: FixtureControllerClockMap =
                    diagnostic_map_until(owner.chart(), MonotonicNs::new(valid_until * SECOND))?;
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Step,
                )?;
                let issued: Request = request(&mut owner, &map, at(2, 4)?, true, 3.0 / 8.0)?;
                let delivery: FixtureSettledRateInterval =
                    interval(owner.chart(), issued.ordinal, 1.0 / 4.0)?;
                let receipt: FixtureStepCompletion = product_ok(FixtureStepCompletion::new(
                    delivery,
                    1.0 / 16.0,
                    product_ok(FixtureChartFrames::new(
                        label(31)?,
                        label(37)?,
                        label(41)?,
                        label(43)?,
                    ))?,
                ))?;
                let result: FixtureStepSettlement<'_, '_> =
                    owner.settle_step(FixtureStepFeedback::Known(receipt), at(3, 6)?);
                assert!(matches!(&result, FixtureStepSettlement::Known(_)));
                let mut retired: FixtureStepRetirement<'_> = match result {
                    FixtureStepSettlement::Known(value) => value,
                    FixtureStepSettlement::OuterRejected { error, owner: _ } => {
                        return Err(error.into());
                    }
                    FixtureStepSettlement::ProvenNoEffect(_)
                    | FixtureStepSettlement::Unknown(_) => {
                        return Err(io::Error::other("missing Known mismatched Step").into());
                    }
                };
                assert_eq!(retired.achieved_step_seconds(), 1.0 / 16.0);
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.intent_point()),
                    Some(1.0 / 8.0)
                );
                assert_eq!(
                    retired
                        .automatic_status()
                        .and_then(|status| status.predicted_point()),
                    expected_prediction
                );
                assert_map_failure(retired.automatic_prediction_failure(), expired);
                assert!(matches!(
                    retired.continuation_error(),
                    Some(FixtureStepError::Phase {
                        source: FixturePhaseError::BaselineChanged
                    })
                ));
                assert_eq!(
                    retired
                        .cursor()
                        .and_then(FixtureRateSettlementCursor::next_ordinal),
                    Some(label(2)?)
                );
                assert!(matches!(
                    retired.resume_fresh(at(3, 6)?),
                    Err(FixtureStepError::Receipt)
                ));
                assert_map_failure(retired.automatic_prediction_failure(), expired);
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Current-map identity and expiry are rechecked at the automatic issuing entry.
/// # Errors
/// Preserve actual profile/source admission and valid neighboring map construction.
/// # Panics
/// Reject map substitution, expiry equality, changed credit or lost legal issuance.
#[test]
fn foreign_and_expired_current_maps_refuse_without_spending_operation_credit() -> TestResult {
    for foreign in [false, true] {
        with_owner(
            1,
            0,
            1.0,
            FixtureStepUpdateWindow::FirstUpdates(label(2)?),
            |mut owner, map, source| {
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                let invalid: FixtureControllerClockMap = if foreign {
                    let other: FixtureAffineChart = product_ok(FixtureAffineChart::new(
                        product_ok(FixtureChartFrames::new(
                            label(17)?,
                            label(23)?,
                            label(53)?,
                            label(59)?,
                        ))?,
                        owner.chart().domain(),
                        1.0 / 2.0,
                        1.0 / 64.0,
                    ))?;
                    clock_map(&other, 1, 0.0)?
                } else {
                    product_ok(FixtureControllerClockMap::new(
                        owner.chart(),
                        product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?,
                        FixtureControllerClockMapInput {
                            reference: at(0, 0)?,
                            valid_until: MonotonicNs::new(4 * SECOND),
                            active_ratio: 0.5,
                            active_ratio_error: 0.0,
                            actual_phase: 1.0 / 8.0,
                            actual_phase_error: 0.0,
                            actual_rate: 1.0 / 32.0,
                            actual_rate_error: 0.0,
                        },
                    ))?
                };
                assert!(matches!(
                    owner.issue_automatic(
                        at(2, 4)?,
                        &invalid,
                        FixturePhaseResidualPermission::Allow
                    ),
                    Err(FixtureAutomaticError::ClockMap {
                        source: FixtureBaselineError::Map
                    })
                ));
                assert_eq!(owner.current_time().active(), at(2, 4)?.active());
                assert_eq!(owner.current_time().monotonic(), at(2, 4)?.monotonic());
                assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                assert_eq!(
                    owner
                        .automatic_status()
                        .map(|status| status.remaining_updates()),
                    Some(Some(1))
                );
                assert_eq!(
                    owner
                        .automatic_status()
                        .and_then(|status| status.last_counted_round()),
                    Some(label(1)?)
                );
                assert!(owner.proposal().is_none());
                assert!(owner.step_proposal().is_none());
                let issued: Request = request(&mut owner, &map, at(2, 4)?, false, 3.0 / 8.0)?;
                assert_eq!(issued.ordinal, label(1)?);
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Coefficient uncertainty cannot replace the one fixed exact clock-span witness.
/// # Errors
/// Preserve actual uncertain-map, reference and healthy automatic proposal admission.
/// # Panics
/// Reject an individually enclosed but non-affine span, window debit or fallback.
#[test]
fn automatic_issue_checks_coefficient_ratio_and_persistent_exact_affine_witness() -> TestResult {
    for uncertain in [false, true] {
        with_owner(
            1,
            1_i128 << 28,
            1.0,
            FixtureStepUpdateWindow::FirstUpdates(label(2)?),
            |mut owner, _ordinary, source| {
                let map: FixtureControllerClockMap = product_ok(FixtureControllerClockMap::new(
                    owner.chart(),
                    product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?,
                    FixtureControllerClockMapInput {
                        reference: at(0, 0)?,
                        valid_until: MonotonicNs::new(64 * SECOND),
                        active_ratio: 0.5,
                        active_ratio_error: if uncertain { 1.0 / 8.0 } else { 0.0 },
                        actual_phase: 1.0 / 8.0,
                        actual_phase_error: 0.0,
                        actual_rate: 1.0 / 32.0,
                        actual_rate_error: 0.0,
                    },
                ))?;
                accepted(
                    receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                // 3/5 lies within the uncertain ratio interval [3/8,5/8], but
                // disagrees with the already admitted exact 2/4 witness.
                let invalid: FixturePhaseNow = if uncertain { at(3, 5)? } else { at(4, 6)? };
                let error: Option<FixtureAutomaticError> = owner
                    .issue_automatic(invalid, &map, FixturePhaseResidualPermission::Allow)
                    .err();
                if uncertain {
                    assert!(matches!(
                        error,
                        Some(FixtureAutomaticError::ClockMap {
                            source: FixtureBaselineError::Map
                        })
                    ));
                } else {
                    assert!(matches!(
                        error,
                        Some(FixtureAutomaticError::ClockMap {
                            source: FixtureBaselineError::Numeric {
                                source: FixtureFrequencyNumericError::ActiveRatioMismatch
                            }
                        })
                    ));
                }
                assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                assert_eq!(
                    owner
                        .automatic_status()
                        .map(|status| status.remaining_updates()),
                    Some(Some(1))
                );
                assert_eq!(
                    owner
                        .automatic_status()
                        .and_then(|status| status.last_counted_round()),
                    Some(label(1)?)
                );
                let issued: Request = request(&mut owner, &map, at(3, 6)?, false, 3.0 / 8.0)?;
                assert_eq!(issued.ordinal, label(1)?);
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// A chart-admitted small debt cannot authorize an oversized physical request.
/// # Errors
/// Preserve actual source, checked profile/map and legitimate cap-boundary setup.
/// # Panics
/// Reject either a lost physical cap or rejection of its useful exact-point neighbor.
#[test]
fn automatic_phase_cap_applies_to_requested_physical_intent_not_chart_debt() -> TestResult {
    for (oversized, actual_phase) in [(true, 1.0 / 8.0), (false, 1.0 / 4.0)] {
        let source: Source = Source::new(0, 5_i128 << 29, 0)?;
        let selected: FixturePhaseProfile =
            profile_with_cap(1.0, FixtureStepUpdateWindow::Disabled, 1.0 / 4.0)?;
        with_source_profile(1, &source, selected, |mut owner, _original, source| {
            let map: FixtureControllerClockMap = product_ok(FixtureControllerClockMap::new(
                owner.chart(),
                product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?,
                FixtureControllerClockMapInput {
                    reference: at(0, 0)?,
                    valid_until: MonotonicNs::new(64 * SECOND),
                    active_ratio: 0.5,
                    active_ratio_error: 0.0,
                    actual_phase,
                    actual_phase_error: 0.0,
                    actual_rate: 1.0 / 32.0,
                    actual_rate_error: 0.0,
                },
            ))?;
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Phase,
            )?;
            assert_eq!(owner.remaining_phase_seconds(), Some(7.0 / 64.0));
            if oversized {
                assert!(matches!(
                    owner.issue_automatic(at(2, 4)?, &map, FixturePhaseResidualPermission::Allow),
                    Err(FixtureAutomaticError::Phase {
                        source: FixturePhaseError::PhaseEnvelope
                    })
                ));
                assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                assert!(owner.proposal().is_none());
            } else {
                let issued: Request = request(&mut owner, &map, at(2, 4)?, false, 1.0 / 4.0)?;
                assert_eq!(issued.ordinal, label(1)?);
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// Matching ends cannot certify a delayed start outside the issued affine line.
/// # Errors
/// Preserve actual source, request, span and known receipt constructor failures.
/// # Panics
/// Reject premature consumption or refusal of the legitimate neighboring span.
#[test]
fn automatic_phase_receipt_checks_both_clock_pairs_before_consuming() -> TestResult {
    with_owner(
        1,
        0,
        1.0,
        FixtureStepUpdateWindow::Disabled,
        |mut owner, map, source| {
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Phase,
            )?;
            let issued: Request = request(&mut owner, &map, at(2, 4)?, false, 3.0 / 8.0)?;
            let frames: FixtureChartFrames = owner.chart().frames();
            let invalid: FixtureSettledRateInterval = product_ok(FixtureSettledRateInterval::new(
                clocks()?,
                issued.ordinal,
                product_ok(FixtureRateSpan::new(
                    (
                        ActiveAwakeNs::new(2 * SECOND),
                        ActiveAwakeNs::new(3 * SECOND),
                    ),
                    (MonotonicNs::new(5 * SECOND), MonotonicNs::new(6 * SECOND)),
                ))?,
                1.0 / 16.0,
                product_ok(FixtureChartFrames::new(
                    frames.target_frame(),
                    frames.target_generation(),
                    label(31)?,
                    label(37)?,
                ))?,
                owner.chart().domain(),
            ))?;
            let refusal: FixturePhaseSettlement<'_, '_> = owner.settle(
                FixtureRateSettlement::Completed(invalid),
                Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                at(3, 6)?,
            );
            let FixturePhaseSettlement::OuterRejected { mut owner, error } = refusal else {
                return Err(
                    io::Error::other("inconsistent start consumed an automatic receipt").into(),
                );
            };
            assert!(matches!(error, FixturePhaseError::AutomaticClockRelation));
            assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.intent_point()),
                Some(3.0 / 8.0)
            );
            assert!(matches!(
                owner.issue_automatic(at(2, 4)?, &map, FixturePhaseResidualPermission::Allow),
                Err(FixtureAutomaticError::Phase {
                    source: FixturePhaseError::OutstandingOperation
                })
            ));
            let healthy: FixtureSettledRateInterval =
                interval(owner.chart(), issued.ordinal, 1.0 / 16.0)?;
            let inconsistent: FixturePhaseSettlement<'_, '_> = owner.settle(
                FixtureRateSettlement::Completed(healthy),
                Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                at(4, 7)?,
            );
            let FixturePhaseSettlement::OuterRejected { owner, error } = inconsistent else {
                return Err(io::Error::other("inconsistent publication consumed Phase").into());
            };
            assert!(matches!(error, FixturePhaseError::AutomaticClockRelation));
            assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
            let retired: FixturePhaseRetirement<'_> = known(owner.settle(
                FixtureRateSettlement::Completed(healthy),
                Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                at(4, 8)?,
            ))?;
            assert_eq!(
                retired
                    .cursor()
                    .and_then(FixtureRateSettlementCursor::next_ordinal),
                Some(label(2)?)
            );
            assert_eq!(
                retired
                    .automatic_status()
                    .and_then(|status| status.intent_point()),
                Some(3.0 / 8.0)
            );
            Ok(())
        },
    )
}

/// Uncertain coefficient bounds cannot admit two incompatible exact span ratios.
/// # Errors
/// Preserve real map, source, operation and known-span constructor failures.
/// # Panics
/// Reject consumption of a changing ratio or refusal of the fixed-ratio neighbor.
#[test]
fn automatic_phase_receipt_stages_one_witness_across_both_clock_pairs() -> TestResult {
    with_owner(
        1,
        0,
        1.0,
        FixtureStepUpdateWindow::Disabled,
        |mut owner, _old_map, source| {
            let map: FixtureControllerClockMap = witnessless_issue_map(owner.chart())?;
            accepted(
                receive(&mut owner, source, 3, at(2, 4)?, &map)?,
                1,
                FixtureAutomaticSelection::Phase,
            )?;
            let issued: Request = request(&mut owner, &map, at(2, 4)?, false, 3.0 / 8.0)?;
            let frames: FixtureChartFrames = owner.chart().frames();
            let invalid: FixtureSettledRateInterval = product_ok(FixtureSettledRateInterval::new(
                clocks()?,
                issued.ordinal,
                product_ok(FixtureRateSpan::new(
                    (
                        ActiveAwakeNs::new(19 * SECOND / 8),
                        ActiveAwakeNs::new(13 * SECOND / 4),
                    ),
                    (MonotonicNs::new(5 * SECOND), MonotonicNs::new(6 * SECOND)),
                ))?,
                1.0 / 16.0,
                product_ok(FixtureChartFrames::new(
                    frames.target_frame(),
                    frames.target_generation(),
                    label(31)?,
                    label(37)?,
                ))?,
                owner.chart().domain(),
            ))?;
            let invalid_now: FixturePhaseNow = FixturePhaseNow::new(
                clocks()?,
                ActiveAwakeNs::new(13 * SECOND / 4),
                MonotonicNs::new(6 * SECOND),
            );
            let result: FixturePhaseSettlement<'_, '_> = owner.settle(
                FixtureRateSettlement::Completed(invalid),
                Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                invalid_now,
            );
            let FixturePhaseSettlement::OuterRejected { owner, error } = result else {
                return Err(io::Error::other("changing-ratio automatic span was consumed").into());
            };
            assert!(matches!(error, FixturePhaseError::AutomaticClockRelation));
            assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
            assert_eq!(
                owner
                    .automatic_status()
                    .and_then(|status| status.intent_point()),
                Some(3.0 / 8.0)
            );
            let healthy: FixtureSettledRateInterval = product_ok(FixtureSettledRateInterval::new(
                clocks()?,
                issued.ordinal,
                product_ok(FixtureRateSpan::new(
                    (
                        ActiveAwakeNs::new(5 * SECOND / 2),
                        ActiveAwakeNs::new(3 * SECOND),
                    ),
                    (MonotonicNs::new(5 * SECOND), MonotonicNs::new(6 * SECOND)),
                ))?,
                1.0 / 16.0,
                product_ok(FixtureChartFrames::new(
                    frames.target_frame(),
                    frames.target_generation(),
                    label(31)?,
                    label(37)?,
                ))?,
                owner.chart().domain(),
            ))?;
            let retired: FixturePhaseRetirement<'_> = known(owner.settle(
                FixtureRateSettlement::Completed(healthy),
                Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?),
                at(3, 6)?,
            ))?;
            assert_eq!(
                retired
                    .cursor()
                    .and_then(FixtureRateSettlementCursor::next_ordinal),
                Some(label(2)?)
            );
            assert_eq!(
                retired
                    .automatic_status()
                    .and_then(|status| status.intent_point()),
                Some(3.0 / 8.0)
            );
            Ok(())
        },
    )
}

/// A shorter issue map must not conceal a contradiction in a longer declaration.
/// `ProvenNoEffect` reports no delivery endpoint. Its current clock pair remains observable.
/// # Errors
/// Preserve actual constructor, reference and first-issue failures.
/// # Panics
/// Reject consumed credit on disagreement and a lost healthy terminal.
#[test]
fn shorter_issue_map_preserves_the_reference_clock_at_settlement() -> TestResult {
    for delivered in [true, false] {
        with_owner(
            1,
            0,
            1.0,
            FixtureStepUpdateWindow::Disabled,
            |mut owner, _, source| {
                let origin: FixturePhaseNow = at(2, 4)?;
                let original: FixtureControllerClockMap = witnessless_issue_map(owner.chart())?;
                accepted(
                    receive(&mut owner, source, 3, origin, &original)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                let short: FixtureControllerClockMap =
                    declared_issue_map(owner.chart(), origin, 5, 0.5, 0.125)?;
                let issued: Request = request(&mut owner, &short, origin, false, 3.0 / 8.0)?;
                if delivered {
                    let baseline: Option<FixturePhaseBaseline> =
                        Some(product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?);
                    let bad: FixtureSettledRateInterval =
                        interval_until(owner.chart(), issued.ordinal, 1.0 / 16.0, at(4, 6)?)?;
                    let FixturePhaseSettlement::OuterRejected { owner, error } =
                        owner.settle(FixtureRateSettlement::Completed(bad), baseline, at(4, 8)?)
                    else {
                        return Err(io::Error::other(
                            "late publication hid a contradictory endpoint",
                        )
                        .into());
                    };
                    assert!(matches!(error, FixturePhaseError::AutomaticClockRelation));
                    assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                    let good: FixtureSettledRateInterval =
                        interval_until(owner.chart(), issued.ordinal, 1.0 / 16.0, at(3, 6)?)?;
                    let retired: FixturePhaseRetirement<'_> = known(owner.settle(
                        FixtureRateSettlement::Completed(good),
                        baseline,
                        at(4, 8)?,
                    ))?;
                    assert_eq!(
                        retired
                            .cursor()
                            .and_then(FixtureRateSettlementCursor::next_ordinal),
                        Some(label(2)?)
                    );
                    return Ok(());
                }
                let event: FixtureRateSettlement = FixtureRateSettlement::ProvenNoEffect {
                    context: clocks()?,
                    ordinal: issued.ordinal,
                };
                let FixturePhaseSettlement::OuterRejected { owner, error } =
                    owner.settle(event, None, at(4, 6)?)
                else {
                    return Err(
                        io::Error::other("contradictory current pair spent the cursor").into(),
                    );
                };
                assert!(matches!(error, FixturePhaseError::AutomaticClockRelation));
                assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                assert!(matches!(
                    owner.settle(event, None, at(3, 6)?),
                    FixturePhaseSettlement::ProvenNoEffect(_)
                ));
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Admit an independently declared uncertain map with no nonzero span witness.
/// # Errors
/// Preserve actual baseline, map and literal clock construction failures.
fn witnessless_issue_map(chart: &FixtureAffineChart) -> TestResult<FixtureControllerClockMap> {
    declared_issue_map(chart, at(2, 4)?, 64, 0.5, 1.0 / 8.0)
}

/// Keep the baseline and physical coefficients fixed while varying only the clock relation.
/// # Errors
/// Preserve the checked chart, clock and ratio refusals for these literal fixture segments.
fn declared_issue_map(
    chart: &FixtureAffineChart,
    reference: FixturePhaseNow,
    until: u64,
    ratio: f64,
    error: f64,
) -> TestResult<FixtureControllerClockMap> {
    if until > 64 {
        return Err(io::Error::other("automatic segment outside fixture table").into());
    }
    let map: FixtureControllerClockMap = product_ok(FixtureControllerClockMap::new(
        chart,
        product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?,
        FixtureControllerClockMapInput {
            reference,
            valid_until: MonotonicNs::new(until * SECOND),
            active_ratio: ratio,
            active_ratio_error: error,
            actual_phase: 1.0 / 4.0,
            actual_phase_error: 0.0,
            actual_rate: 1.0 / 32.0,
            actual_rate_error: 0.0,
        },
    ))?;
    Ok(map)
}

/// The origin alone does not establish a slope. A2/M4 with ratio 3/8..=5/8
/// allows A2.75..=3.25 at M6, even if another map claims an exact unit slope.
/// # Errors
/// Preserve actual source, map, reference and coherent retry failures.
/// # Panics
/// Reject a changed reading, consumed ordinal, or lost first operation after refusal.
#[test]
fn automatic_issue_cannot_replace_live_bounds_before_the_first_span() -> TestResult {
    for (active, mono, ratio, error) in [
        (4, 6, 1.0, 0.0),
        (2, 4, 1.0, 0.0),
        (2, 4, 0.75, 0.125_f64.next_down()),
    ] {
        with_owner(
            1,
            1_i128 << 28,
            1.0,
            FixtureStepUpdateWindow::FirstUpdates(label(2)?),
            |mut owner, _, source| {
                let map: FixtureControllerClockMap = witnessless_issue_map(owner.chart())?;
                let origin: FixturePhaseNow = at(2, 4)?;
                accepted(
                    receive(&mut owner, source, 3, origin, &map)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                let conflict: FixtureControllerClockMap =
                    declared_issue_map(owner.chart(), origin, 64, ratio, error)?;
                let result = owner.issue_automatic(
                    at(active, mono)?,
                    &conflict,
                    FixturePhaseResidualPermission::Allow,
                );
                let Err(refusal) = result else {
                    return Err(io::Error::other(format!(
                        "issued contradictory A{active}/M{mono}"
                    ))
                    .into());
                };
                if mono == 4 {
                    assert!(matches!(
                        refusal,
                        FixtureAutomaticError::ClockMap {
                            source: FixtureBaselineError::Map
                        }
                    ));
                } else {
                    assert!(matches!(
                        refusal,
                        FixtureAutomaticError::ClockMap {
                            source: FixtureBaselineError::Numeric {
                                source: FixtureFrequencyNumericError::ActiveRatioMismatch
                            }
                        }
                    ));
                }
                assert_eq!(owner.current_time().active(), origin.active());
                assert_eq!(owner.current_time().monotonic(), origin.monotonic());
                assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                assert_eq!(
                    owner
                        .automatic_status()
                        .map(|state| state.remaining_updates()),
                    Some(Some(1))
                );
                let issued: Request = request(&mut owner, &map, at(3, 6)?, false, 3.0 / 8.0)?;
                assert_eq!((issued.ordinal, issued.round), (label(1)?, label(1)?));
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Two declarations touch at exactly 5/8. Their common slope permits A3.25/M6.
/// The previous end is inclusive. Beyond it a fresh, later segment still works.
/// # Errors
/// Preserve healthy reference and automatic issue admission failures.
/// # Panics
/// Reject lost credit, wrong chart readings or an incorrect boundary decision.
#[test]
fn automatic_issue_accepts_touching_bounds_and_a_later_supported_segment() -> TestResult {
    for fresh in [false, true] {
        with_owner(
            1,
            1_i128 << 28,
            1.0,
            FixtureStepUpdateWindow::Disabled,
            |mut owner, _, source| {
                let origin: FixturePhaseNow = at(2, 4)?;
                let end: u64 = if fresh { 5 } else { 6 };
                let original: FixtureControllerClockMap =
                    declared_issue_map(owner.chart(), origin, end, 0.5, 0.125)?;
                accepted(
                    receive(&mut owner, source, 3, origin, &original)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                if fresh {
                    // An observation after expiry cannot legitimize a declaration
                    // that rewrites the shared interval from M4 through M5.
                    let backdated: FixtureControllerClockMap =
                        declared_issue_map(owner.chart(), origin, 64, 1.0, 0.0)?;
                    assert!(matches!(
                        owner.issue_automatic(
                            at(4, 6)?,
                            &backdated,
                            FixturePhaseResidualPermission::Allow,
                        ),
                        Err(FixtureAutomaticError::ClockMap {
                            source: FixtureBaselineError::Numeric {
                                source: FixtureFrequencyNumericError::ActiveRatioMismatch
                            }
                        })
                    ));
                    assert_eq!(owner.current_time().monotonic(), origin.monotonic());
                    assert_eq!(owner.cursor().next_ordinal(), Some(label(1)?));
                }
                let (reference, reading, ratio, error) = if fresh {
                    (at(4, 6)?, at(4, 6)?, 1.0, 0.0)
                } else {
                    (
                        origin,
                        FixturePhaseNow::new(
                            clocks()?,
                            ActiveAwakeNs::new(13 * SECOND / 4),
                            MonotonicNs::new(6 * SECOND),
                        ),
                        0.75,
                        0.125,
                    )
                };
                let replacement: FixtureControllerClockMap =
                    declared_issue_map(owner.chart(), reference, 64, ratio, error)?;
                let issued: Request = request(&mut owner, &replacement, reading, false, 3.0 / 8.0)?;
                assert_eq!(issued.ordinal, label(1)?);
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// At A2/M4 the declarations [3/8, 5/8] and [1/2, 3/4] share [1/2, 5/8].
/// A retry spanning their overlap must give A4 through A4.5 at M8, even
/// after both declarations expire. A new segment starting at M8 is separate.
/// # Errors
/// Preserve real reference, phase issue, no-effect settlement and retry failures.
/// # Panics
/// Reject an overwritten bound, invented delivery, lost credit or renewed deadline.
#[test]
fn automatic_retry_preserves_overlapping_bounds_until_expiry_then_accepts_replacement() -> TestResult
{
    // Refused and accepted active nanoseconds, fresh origin, prediction and transient.
    // S(8) = 5/8 + 4/16 = 7/8. The map's phase is 3/8 from M4 or 1/4 from M8.
    // The original 3/8 intent has 6, 11/2 or 4 active seconds left until A10.
    let cases: [(u64, u64, bool, f64, f64); 3] = [
        (4 * SECOND - 1, 4 * SECOND, false, 0.5, 1.0 / 16.0),
        (4_500_000_001, 4_500_000_000, false, 0.5, 3.0 / 44.0),
        (6 * SECOND, 6 * SECOND, true, 5.0 / 8.0, 3.0 / 32.0),
    ];
    for (bad_ns, good_ns, fresh, prediction, transient) in cases {
        with_owner(
            1,
            1_i128 << 28,
            1.0,
            FixtureStepUpdateWindow::FirstUpdates(label(2)?),
            |mut owner, _, source| {
                let origin: FixturePhaseNow = at(2, 4)?;
                let reference: FixtureControllerClockMap =
                    declared_issue_map(owner.chart(), origin, 5, 0.5, 0.125)?;
                let issue: FixtureControllerClockMap =
                    declared_issue_map(owner.chart(), origin, 6, 0.625, 0.125)?;
                accepted(
                    receive(&mut owner, source, 3, origin, &reference)?,
                    1,
                    FixtureAutomaticSelection::Phase,
                )?;
                let first: Request = request(&mut owner, &issue, origin, false, 3.0 / 8.0)?;
                assert_eq!((first.ordinal, first.round), (label(1)?, label(1)?));
                let event: FixtureRateSettlement = FixtureRateSettlement::ProvenNoEffect {
                    context: clocks()?,
                    ordinal: first.ordinal,
                };
                let FixturePhaseSettlement::ProvenNoEffect(mut next) =
                    owner.settle(event, None, origin)
                else {
                    return Err(io::Error::other("missing interrupted phase settlement").into());
                };
                assert_eq!(next.cursor().next_ordinal(), Some(label(2)?));
                // S(3) - D(3) = 9/16 - 33/64. No delivery changes this chart debt.
                assert_eq!(next.remaining_phase_seconds(), Some(3.0 / 64.0));

                // Each bad pair fits the wide replacement alone, including slope 1.
                let wide: FixtureControllerClockMap =
                    declared_issue_map(next.chart(), origin, 64, 0.625, 0.375)?;
                let mono: MonotonicNs = MonotonicNs::new(8 * SECOND);
                let bad: FixturePhaseNow =
                    FixturePhaseNow::new(clocks()?, ActiveAwakeNs::new(bad_ns), mono);
                assert!(matches!(
                    next.issue_automatic(bad, &wide, FixturePhaseResidualPermission::Allow),
                    Err(FixtureAutomaticError::ClockMap {
                        source: FixtureBaselineError::Numeric {
                            source: FixtureFrequencyNumericError::ActiveRatioMismatch
                        }
                    })
                ));
                assert_eq!(next.current_time().active(), origin.active());
                assert_eq!(next.current_time().monotonic(), origin.monotonic());
                assert_eq!(next.cursor().next_ordinal(), Some(label(2)?));
                let status: time_core::FixtureAutomaticStatus = next
                    .automatic_status()
                    .ok_or_else(|| io::Error::other("lost interrupted reference"))?;
                assert_eq!(status.last_prediction_at(), Some(origin.monotonic()));
                assert_eq!(status.remaining_updates(), Some(1));
                assert_eq!(status.intent_point(), Some(3.0 / 8.0));

                let good: FixturePhaseNow =
                    FixturePhaseNow::new(clocks()?, ActiveAwakeNs::new(good_ns), mono);
                let replacement: FixtureControllerClockMap = if fresh {
                    declared_issue_map(next.chart(), good, 64, 1.0, 0.0)?
                } else {
                    wide
                };
                let retry: Request = request(&mut next, &replacement, good, false, 3.0 / 8.0)?;
                assert_eq!((retry.ordinal, retry.round), (label(2)?, label(1)?));
                assert_eq!(retry.active_end, ActiveAwakeNs::new(10 * SECOND));
                assert_eq!(retry.monotonic_end, MonotonicNs::new(36 * SECOND));
                assert_eq!(retry.phase_rate, Some(transient));
                assert_eq!(
                    next.automatic_status()
                        .and_then(|state| state.predicted_point()),
                    Some(prediction)
                );
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// A frequency-enabled automatic owner retains the original prediction cause
/// even if the achieved baseline cannot provide a future chart or transfer.
/// # Errors
/// Preserve actual fitted-source, frequency, cursor and receipt setup failures.
/// # Panics
/// Reject a hidden map failure, lost physical intent or refunded ordinal.
#[test]
fn known_automatic_baseline_keeps_prediction_cause_across_map_expiry() -> TestResult {
    for valid_until in [5_u64, 64] {
        let source: Source = Source::new(0, 5_i128 << 29, 0)?;
        let chart: FixtureAffineChart = chart(1)?;
        let mut producer: FixtureCombinationState = seed(&source.entry(&chart, 3)?, 3)?;
        let map: FixtureControllerClockMap =
            diagnostic_map_until(&chart, MonotonicNs::new(valid_until * SECOND))?;
        let frequency: FixtureFrequencyProfile = product_ok(FixtureFrequencyProfile::new(
            1.0,
            0.0,
            4.0,
            MonotonicNs::new(64 * SECOND).duration_since(MonotonicNs::new(0))?,
        ))?;
        let baseline: FixturePhaseBaseline = product_ok(FixturePhaseBaseline::new(1.0 / 16.0))?;
        let mut owner: FixturePhasePlanOwner<'_, '_> =
            product_ok(FixturePhasePlanOwner::new_with_frequency(
                &mut producer,
                &chart,
                FixtureRateSettlementCursor::new(&chart, clocks()?, label(1)?),
                at(2, 4)?,
                profile(1.0, FixtureStepUpdateWindow::Disabled)?,
                baseline,
                frequency,
                FixtureFrequencyClockAssociation::new(
                    label(17)?,
                    label(23)?,
                    label(101)?,
                    label(107)?,
                ),
            ))?;
        accepted(
            receive(&mut owner, &source, 3, at(2, 4)?, &map)?,
            1,
            FixtureAutomaticSelection::Phase,
        )?;
        let intent: Option<f64> = owner
            .automatic_status()
            .and_then(|value| value.intent_point());
        assert_eq!(intent, Some(3.0 / 8.0));
        let ordinal: NonZeroU64 = product_ok(owner.issue_baseline(map, at(2, 4)?))?.ordinal();
        let receipt: FixtureBaselineCompletion = product_ok(FixtureBaselineCompletion::new(
            interval(&chart, ordinal, baseline.rate())?,
            baseline,
            product_ok(FixtureChartFrames::new(
                label(31)?,
                label(37)?,
                label(41)?,
                label(43)?,
            ))?,
        ))?;
        let result: FixtureBaselineSettlement<'_, '_> =
            owner.settle_baseline(FixtureBaselineFeedback::Known(receipt), at(3, 6)?);
        let FixtureBaselineSettlement::Known(mut retired) = result else {
            return Err(io::Error::other("lost known automatic baseline").into());
        };
        assert_eq!(retired.achieved_baseline().rate(), baseline.rate());
        assert_eq!(
            retired
                .cursor()
                .and_then(FixtureRateSettlementCursor::next_ordinal),
            Some(label(2)?)
        );
        assert_eq!(
            retired
                .automatic_status()
                .and_then(|value| value.intent_point()),
            intent
        );
        assert_map_failure(retired.automatic_prediction_failure(), valid_until == 5);
        if valid_until == 5 {
            assert!(matches!(
                retired.continuation_error(),
                Some(FixturePhaseError::Expired)
            ));
            assert!(matches!(
                retired.resume_fresh(at(3, 6)?),
                Err(FixtureBaselineError::Receipt)
            ));
            assert_map_failure(retired.automatic_prediction_failure(), true);
        } else {
            assert!(
                retired
                    .automatic_status()
                    .and_then(|value| value.predicted_point())
                    .is_some()
            );
            product_ok(retired.resume_fresh(at(3, 6)?))?;
        }
    }
    Ok(())
}
