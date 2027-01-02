// SPDX-License-Identifier: GPL-2.0-only
//! Current, identity-bound reference admission from ordered comparisons.
//! Keep principal credit, model acceptance and the original time axes separate.

use std::{num::NonZeroU64, ptr};

use time_core::{
    ExactObservationRow, FixtureCatalogueReference, FixtureConditionedAgreement,
    FixtureConditionedCombination, FixtureConditionedError, FixtureConditionedForecast,
    FixtureConditionedFrequency, FixtureFrequencyAdmission, FixtureFrequencyError,
    FixtureOperatorFaultBudget, FixturePrincipalOutcomeKind, FixturePrincipalStratum,
    FixtureReferenceUpdate, FixtureTerminalFeedback,
};
use time_domain::MonotonicNs;

use super::{
    CombineError, CombineSettings, DENOMINATOR, FixtureCombinationParameters,
    FixturePrincipalParameters, RefreshSeries, SECOND_NS, TestResult, check_mean,
    frequency_profile, horizon, with_refresh_views,
};

/// Use only real three-row histories. The initial selection is B. A's
/// first replacement stays pending until B is itself renewed two seconds
/// later. The fresh principal therefore differs from the updated position.
/// # Errors
/// Preserve invalid combination limits.
fn reference_settings() -> TestResult<CombineSettings> {
    Ok(CombineSettings::new(
        FixturePrincipalParameters::new(1.0 / 32.0, 0.0)?,
        FixtureCombinationParameters::new(1.0, 0.0)?,
        1.0,
    )?
    .with_operator_support(FixtureOperatorFaultBudget::NoFaults))
}

/// Construct a distinct chart for each call, including equal declarations.
/// # Errors
/// Propagate invalid tags, endpoint order or unsupported coefficients.
fn reference_chart(
    end: u64,
    start: u64,
    tags: [u64; 2],
    phase: f64,
    rate: f64,
) -> TestResult<time_core::FixtureAffineChart> {
    let frames: time_core::FixtureChartFrames = time_core::FixtureChartFrames::new(
        NonZeroU64::new(tags[0]).ok_or("clock")?,
        NonZeroU64::new(tags[1]).ok_or("mapping")?,
        NonZeroU64::new(5).ok_or("target")?,
        NonZeroU64::new(7).ok_or("generation")?,
    )?;
    let lower: MonotonicNs = MonotonicNs::new(start);
    let domain: time_core::FixtureChartDomain =
        time_core::FixtureChartDomain::new(lower, lower, MonotonicNs::new(end))?;
    Ok(time_core::FixtureAffineChart::new(
        frames, domain, phase, rate,
    )?)
}

/// Admit a catalogue seed using an independently supplied readiness owner, actual
/// live source chart and the complete population. End all view borrows on return.
/// # Errors
/// Preserve constructor errors and return the genuine closure decision separately.
/// # Panics
/// Require a seed to have no outgoing projection.
fn reference_seed<'chart>(
    receiver: time_core::FixtureReferenceInputState<'chart>,
    chart: &time_core::FixtureAffineChart,
    inputs: &[RefreshSeries; 2],
    settings: CombineSettings,
    close: u64,
) -> TestResult<Result<FixtureCatalogueReference<'chart>, CombineError>> {
    with_refresh_views(
        inputs,
        3,
        2,
        1.0,
        |agreement: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult<Result<FixtureCatalogueReference<'chart>, CombineError>> {
            let staged: time_core::FixturePendingReference<'_, 'chart> =
                receiver.prepare_catalogue(chart, agreement, settings, strata, &[None, None])?;
            // The first comparison has no departing measurement.
            assert!(!staged.replaced_projection_covers(MonotonicNs::new(close)));
            Ok(staged.close(MonotonicNs::new(close)))
        },
    )
}

/// Consume exactly one replacement with its own actual view and closing sample.
/// # Errors
/// Propagate setup refusal and keep the real close outcome distinct.
fn reference_renew<'chart>(
    previous: FixtureCatalogueReference<'chart>,
    chart: &time_core::FixtureAffineChart,
    inputs: &[RefreshSeries; 2],
    at: u64,
    close: u64,
) -> TestResult<Result<FixtureCatalogueReference<'chart>, CombineError>> {
    with_refresh_views(
        inputs,
        at,
        2,
        1.0,
        |agreement: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult<Result<FixtureCatalogueReference<'chart>, CombineError>> {
            let staged: time_core::FixturePendingReference<'_, 'chart> =
                match previous.advance(chart, agreement, strata) {
                    Ok(next) => next,
                    Err(cause) => return Ok(Err(cause)),
                };
            Ok(staged.close(MonotonicNs::new(close)))
        },
    )
}

/// Check the selected single contributor with an independent line fit.
/// # Panics
/// Reject a crossed rate or evaluation at the later closing sample.
fn check_whole_tick_estimate(current: &FixtureConditionedCombination) {
    // Whole ticks at 3, 4, 5 carry [0, 5, 4]/1024 seconds.
    // Only A contributes. Mean 3/1024 at 4, slope 2/1024,
    // hence 9/1024 at projection 7 and 11/1024 at close 8.
    check_mean(
        current.phase_seconds(),
        current.phase_roundoff_seconds(),
        [9.0 / 1024.0; 2],
        4.0 * f64::EPSILON,
    );
    check_mean(
        current.phase_rate_seconds_per_second(),
        current.rate_roundoff_seconds_per_second(),
        [1.0 / 512.0; 2],
        4.0 * f64::EPSILON,
    );
}

/// Check the initial principal, receipt and single retained event before renewal.
/// # Errors
/// Refuse a missing emission.
/// # Panics
/// Require a single original B event at three seconds.
fn check_seed(seed: &FixtureCatalogueReference<'_>) -> TestResult {
    let initial: &time_core::FixtureConditionedEmission = seed.emission().ok_or("initial")?;
    assert_eq!(initial.emitted_round().get(), 1);
    assert_eq!(initial.newest_row().context().logical_source().get(), 2);
    assert_eq!(initial.received_at(), MonotonicNs::new(3 * SECOND_NS));
    assert!(ptr::eq(initial, seed.emission().ok_or("original")?));
    Ok(())
}

/// Require retention without a second estimate or fresh credit.
/// # Panics
/// Fail on a changed event, estimate or emission at the first replacement.
fn check_pending(middle: &FixtureCatalogueReference<'_>) {
    assert_eq!(
        middle.observation().kind(),
        FixturePrincipalOutcomeKind::RetainedWithoutNewEstimate
    );
    assert!(middle.observation().estimate().is_none());
    assert!(middle.emission().is_none());
}

/// Return a closed renewal with a pending principal but no new estimate.
/// # Errors
/// Propagate the original history, ranking or closing error.
/// # Panics
/// Require the seed emission and no repeated credit at the supplied close.
fn retained_reference<'chart>(
    chart: &'chart time_core::FixtureAffineChart,
    originals: &[RefreshSeries; 2],
    incoming: RefreshSeries,
    options: CombineSettings,
    close: u64,
) -> TestResult<FixtureCatalogueReference<'chart>> {
    let seed: FixtureCatalogueReference<'_> = reference_seed(
        time_core::FixtureReferenceInputState::new(chart),
        chart,
        originals,
        options,
        3 * SECOND_NS,
    )??;
    check_seed(&seed)?;
    let middle: FixtureCatalogueReference<'_> =
        reference_renew(seed, chart, &[incoming, originals[1]], 5, close)??;
    check_pending(&middle);
    Ok(middle)
}

/// Earn the first observation once. An intervening replacement supplies no
/// credit. When a pending principal earns the next estimate, its actual
/// association, midpoint and age must survive even a refused model update.
/// # Errors
/// Preserve the failed history, ranking or admission.
/// # Panics
/// Discriminate the principal from the latest replacement and retained model.
#[test]
fn accepts_earned_source() -> TestResult {
    use time_core::FixtureConditionedEmission;
    let chart: time_core::FixtureAffineChart = reference_chart(8 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
    let first: RefreshSeries = RefreshSeries::initial(1, 21.0 / 32.0);
    let second: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
    let latest: RefreshSeries = RefreshSeries {
        start: 5,
        generation: 2,
        ..second
    };
    for skew_refusal in [false, true] {
        let incoming: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 3,
            distance: 1.0 / 32.0,
            increment: DENOMINATOR / 512,
            terminal_half: !skew_refusal,
            ..first
        };
        let options: CombineSettings = if skew_refusal {
            reference_settings()?.with_frequency_profile(frequency_profile(
                7.0 / 8.0,
                12.0,
                10 * SECOND_NS,
            )?)
        } else {
            reference_settings()?
        };
        // The second close orders the next acquisition even without an emission.
        let retained = |close: u64| -> TestResult<FixtureCatalogueReference<'_>> {
            retained_reference(&chart, &[first, second], incoming, options, close)
        };
        assert_eq!(
            reference_renew(
                retained(5 * SECOND_NS + 1)?,
                &chart,
                &[incoming, latest],
                7,
                8 * SECOND_NS
            )?
            .err(),
            Some(CombineError::Renewal { index: 1 })
        );
        let middle: FixtureCatalogueReference<'_> = retained(5 * SECOND_NS)?;
        let last: FixtureCatalogueReference<'_> =
            reference_renew(middle, &chart, &[incoming, latest], 7, 8 * SECOND_NS)??;
        let update: FixtureReferenceUpdate = last.observation();
        assert_eq!(update.kind(), FixturePrincipalOutcomeKind::ReferenceReady);
        assert_eq!(update.principal_position(), Some(0));
        assert_eq!(update.updated_position(), Some(1));
        let emission: &FixtureConditionedEmission = last.emission().ok_or("earned")?;
        assert_eq!(emission.emitted_round().get(), 3);
        let original: &ExactObservationRow = emission.newest_row();
        assert_eq!(original.context().logical_source().get(), 1);
        assert_eq!(original.context().association_generation().get(), 2);
        assert_eq!(original.observation_key().get(), 3);
        assert_eq!(
            original.reference_whole_ns(),
            5 * SECOND_NS - u64::from(!skew_refusal)
        );
        assert_eq!(original.reference_half(), !skew_refusal);
        assert_eq!(emission.received_at(), MonotonicNs::new(5 * SECOND_NS));
        assert_eq!(emission.projected_at(), MonotonicNs::new(7 * SECOND_NS));
        assert_eq!(emission.closed_at(), MonotonicNs::new(8 * SECOND_NS));
        assert_eq!(emission.evidence_age(), horizon(3 * SECOND_NS)?);
        assert_eq!(emission.frames(), chart.frames());
        assert_eq!(emission.domain(), chart.domain());
        assert_eq!(last.estimate(), update.estimate());
        let current: &FixtureConditionedCombination = last.estimate().ok_or("missing estimate")?;
        assert_eq!(current.principal_position(), 0);
        assert!(current.phase_standard_deviation_seconds() > current.phase_roundoff_seconds());
        assert!(
            current.rate_standard_deviation_seconds_per_second()
                > current.rate_roundoff_seconds_per_second()
        );
        assert!(current.maximum_displacement_q33().is_some());
        if skew_refusal {
            check_whole_tick_estimate(current);
            let frequency: &FixtureConditionedFrequency = last.frequency().ok_or("model")?;
            assert_eq!(
                frequency.admission(),
                FixtureFrequencyAdmission::Refused {
                    emitted_round: NonZeroU64::new(3).ok_or("round")?,
                    reason: FixtureFrequencyError::MeasuredSkew,
                }
            );
            let old: FixtureConditionedForecast = frequency.closing_forecast().ok_or("prior")?;
            assert_eq!(old.emitted_round().get(), 1);
            assert_eq!(old.principal_position(), 1);
            assert_eq!(old.evidence_age(), horizon(5 * SECOND_NS)?);
        } else {
            assert!(last.frequency().is_none());
        }
    }
    Ok(())
}

/// Chart identity is an allocation, not a tuple of labels. Independently
/// vary the source tags, displacement, rate, and receiver readiness.
/// # Errors
/// Preserve fixture construction and unrelated agreement failures.
/// # Panics
/// Require each exact refusal and no accepted replacement.
#[test]
fn requires_original_chart() -> TestResult {
    use time_core::{
        FixtureAffineChart, FixtureChartError, FixtureCorrectionFeedback,
        FixtureReferenceInputError as Refusal, FixtureReferenceInputState,
        FixtureReferenceReadiness,
    };
    let end: u64 = 8 * SECOND_NS;
    let a: RefreshSeries = RefreshSeries::initial(1, 3.0 / 4.0);
    let b: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
    let settings: CombineSettings = reference_settings()?;
    let chart: FixtureAffineChart = reference_chart(end, 0, [1, 1], 0.0, 0.0)?;
    let other: FixtureAffineChart = reference_chart(end, 0, [1, 1], 0.0, 0.0)?;
    let cutoff: u64 = 3 * SECOND_NS;
    let receive = || -> TestResult<FixtureCatalogueReference<'_>> {
        Ok(reference_seed(
            FixtureReferenceInputState::new(&chart),
            &chart,
            &[a, b],
            settings,
            cutoff,
        )??)
    };
    let first: FixtureCatalogueReference<'_> = receive()?;
    assert!(first.emission().is_some());
    let next: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        distance: 1.0 / 32.0,
        ..a
    };
    assert_eq!(
        reference_renew(first, &other, &[next, b], 5, 5 * SECOND_NS)?.err(),
        Some(CombineError::Reference(Refusal::ForeignChartView))
    );
    let changed: Refusal = Refusal::Projection {
        source: FixtureChartError::SourceMappingMismatch,
    };
    for (tags, phase, rate, reason) in [
        ([2, 1], 0.0, 0.0, changed),
        ([1, 2], 0.0, 0.0, changed),
        ([1, 1], 0.25, 0.0, Refusal::NonIdentityChart),
        ([1, 1], 0.0, 0.125, Refusal::NonIdentityChart),
    ] {
        let actual: FixtureAffineChart = reference_chart(end, 0, tags, phase, rate)?;
        let receiver: FixtureReferenceInputState<'_> = FixtureReferenceInputState::new(&actual);
        assert_eq!(
            reference_seed(receiver, &actual, &[a, b], settings, cutoff)?.err(),
            Some(CombineError::Reference(reason))
        );
    }
    let mut stale: FixtureCatalogueReference<'_> = receive()?;
    assert_eq!(
        stale.receive_feedback(FixtureCorrectionFeedback::CoordinateChanged),
        FixtureReferenceReadiness::CoordinateChanged
    );
    assert_eq!(
        stale.receive_feedback(FixtureCorrectionFeedback::Unknown),
        FixtureReferenceReadiness::Unknown
    );
    assert_eq!(
        stale.receive_feedback(FixtureCorrectionFeedback::ProvenNoEffect),
        FixtureReferenceReadiness::Unknown
    );
    assert_eq!(
        reference_renew(stale, &chart, &[next, b], 5, 5 * SECOND_NS)?.err(),
        Some(CombineError::Reference(Refusal::Unavailable {
            readiness: FixtureReferenceReadiness::Unknown
        }))
    );
    assert!(receive()?.emission().is_some());
    Ok(())
}

/// Use a renewal that really switches principals. Keep the equal-to-ten
/// retained case in the neighboring chart test.
/// # Errors
/// Propagate unexpected admission, fixture or arithmetic errors.
/// # Panics
/// Reject replay before closing and reject a foreign or invalidated chart
/// even on a comparison that would otherwise admit an earned reference.
#[test]
fn guards_earned_renewal() -> TestResult {
    use time_core::{
        FixtureAffineChart, FixtureCorrectionFeedback, FixtureReferenceInputError as Refusal,
        FixtureReferenceInputState, FixtureReferenceReadiness,
    };
    phase::check_withheld_renewal()?;
    let end: u64 = 5 * SECOND_NS;
    let through: u64 = 6 * SECOND_NS;
    let chart: FixtureAffineChart = reference_chart(through, 0, [1, 1], 0.0, 0.0)?;
    let other: FixtureAffineChart = reference_chart(through, 0, [1, 1], 0.0, 0.0)?;
    let a: RefreshSeries = RefreshSeries::initial(1, 3.0 / 4.0);
    let b: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
    let fresh: [RefreshSeries; 2] = [
        RefreshSeries {
            generation: 2,
            start: 3,
            distance: 1.0 / 64.0,
            ..a
        },
        b,
    ];
    let seed = |close: u64| -> TestResult<FixtureCatalogueReference<'_>> {
        Ok(reference_seed(
            FixtureReferenceInputState::new(&chart),
            &chart,
            &[a, b],
            reference_settings()?,
            close,
        )??)
    };
    let start: u64 = 3 * SECOND_NS;
    let healthy = || -> TestResult {
        let original: FixtureCatalogueReference<'_> = seed(start)?;
        assert_eq!(original.observation().principal_position(), Some(1));
        let switched: FixtureCatalogueReference<'_> =
            reference_renew(original, &chart, &fresh, 5, end)??;
        assert_eq!(switched.observation().principal_position(), Some(0));
        assert_eq!(
            switched.emission().ok_or("switch")?.emitted_round().get(),
            2
        );
        Ok(())
    };
    healthy()?;
    assert_eq!(
        reference_renew(seed(start)?, &chart, &[a, b], 5, end)?.err(),
        Some(CombineError::Renewal { index: 0 })
    );
    assert_eq!(
        reference_renew(seed(start)?, &other, &fresh, 5, end)?.err(),
        Some(CombineError::Reference(Refusal::ForeignChartView))
    );
    let mut stale: FixtureCatalogueReference<'_> = seed(start)?;
    assert_eq!(
        stale.receive_feedback(FixtureCorrectionFeedback::CoordinateChanged),
        FixtureReferenceReadiness::CoordinateChanged
    );
    assert_eq!(
        reference_renew(stale, &chart, &fresh, 5, end)?.err(),
        Some(CombineError::Reference(Refusal::Unavailable {
            readiness: FixtureReferenceReadiness::CoordinateChanged
        }))
    );
    // Reject both a reversed close and an older first row masked by a
    // later projection. Exercise the exact half-nanosecond lower boundary.
    for close in [through, start + 1] {
        assert_eq!(
            reference_renew(seed(close)?, &chart, &fresh, 5, end)?.err(),
            Some(CombineError::Renewal { index: 0 })
        );
    }
    let floor: u64 = 4 * SECOND_NS;
    let exact: RefreshSeries = RefreshSeries {
        start: 4,
        ..fresh[0]
    };
    let early: RefreshSeries = RefreshSeries {
        half_early: true,
        ..exact
    };
    assert_eq!(
        reference_renew(seed(floor)?, &chart, &[early, b], 6, through)?.err(),
        Some(CombineError::Renewal { index: 0 })
    );
    for (first, close) in [(early, floor - 1), (exact, floor)] {
        let next: FixtureCatalogueReference<'_> =
            reference_renew(seed(close)?, &chart, &[first, b], 6, through)??;
        assert_eq!(next.emission().ok_or("boundary")?.emitted_round().get(), 2);
    }
    check_consecutive_renewals()?;
    check_departing_projection()?;
    healthy()
}

/// Check the old and new series at the same closing sample. Neither
/// current series can hit its horizon or distance limit at six seconds.
/// # Errors
/// Preserve construction, comparison and admission failures.
/// # Panics
/// Check the original limits independently of the replacement's validity.
fn check_departing_projection() -> TestResult {
    let edge: u64 = 6 * SECOND_NS;
    let chart: time_core::FixtureAffineChart = reference_chart(edge + 1, 0, [1, 1], 0.0, 0.0)?;
    let b: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
    let whole: RefreshSeries = RefreshSeries {
        horizon_ns: 3 * SECOND_NS,
        ..RefreshSeries::initial(1, 3.0 / 4.0)
    };
    let half: RefreshSeries = RefreshSeries {
        terminal_half: true,
        ..whole
    };
    let growing: RefreshSeries = RefreshSeries {
        growth: 1.0 / 8.0,
        ..RefreshSeries::initial(1, 5.0 / 8.0)
    };
    // At six seconds the first age is exactly 3 s, the second 3 s + 0.5 ns.
    // The third distance is 5/8 + 3/8 before outward rounding. Its upper
    // endpoint exceeds one. A nanosecond earlier the margin is 1.25e-10.
    for (departing, at_edge) in [(whole, true), (half, false), (growing, false)] {
        let fresh: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 3,
            horizon_ns: departing.horizon_ns,
            ..RefreshSeries::initial(1, 1.0 / 64.0)
        };
        let original: FixtureCatalogueReference<'_> = reference_seed(
            time_core::FixtureReferenceInputState::new(&chart),
            &chart,
            &[departing, b],
            reference_settings()?,
            3 * SECOND_NS,
        )??;
        with_refresh_views(
            &[fresh, b],
            5,
            2,
            1.0,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult {
                let next: time_core::FixturePendingReference<'_, '_> =
                    original.advance(&chart, agreement, strata)?;
                for (stamp, allowed) in [
                    (5 * SECOND_NS - 1, false),
                    (5 * SECOND_NS, true),
                    (edge - 1, true),
                    (edge, at_edge),
                    (edge + 1, false),
                ] {
                    assert_eq!(
                        next.replaced_projection_covers(MonotonicNs::new(stamp)),
                        allowed,
                        "outgoing support at {stamp}, half {}, growth {}",
                        departing.terminal_half,
                        departing.growth
                    );
                }
                // Losing old support need not discard healthy replacement data.
                let next_series: FixtureCatalogueReference<'_> =
                    next.close(MonotonicNs::new(edge + 1))?;
                assert_eq!(next_series.observation().principal_position(), Some(0));
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Complete the original renewal with or without the measurement handoff.
/// # Errors
/// Preserve setup and renewal errors.
/// # Panics
/// Require B's replacement to earn the third round.
fn complete_first_renewal(
    chart: &time_core::FixtureAffineChart,
    [a, b]: [RefreshSeries; 2],
    [first, last]: [RefreshSeries; 2],
    confirm: bool,
) -> TestResult<FixtureCatalogueReference<'_>> {
    use time_core::FixturePendingReference;
    let settings: CombineSettings =
        reference_settings()?.with_frequency_profile(frequency_profile(1.0, 12.0, 10 * SECOND_NS)?);
    let prefix: FixtureCatalogueReference<'_> =
        retained_reference(chart, &[a, b], first, settings, 5 * SECOND_NS)?;
    with_refresh_views(
        &[first, last],
        7,
        2,
        1.0,
        |views: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult<FixtureCatalogueReference<'_>> {
            let update: FixturePendingReference<'_, '_> = prefix.advance(chart, views, strata)?;
            let at: MonotonicNs = MonotonicNs::new(7 * SECOND_NS);
            let closed: FixtureCatalogueReference<'_> = if confirm {
                update.close_for_renewal(at)?
            } else {
                update.close(at)?
            };
            assert_eq!(
                closed.emission().ok_or("missing B")?.emitted_round().get(),
                3
            );
            Ok(closed)
        },
    )
}

/// Replace both positions one more time on the original chart. The first
/// renewal changes A's score from one to two to four while B stays principal.
/// # Errors
/// Preserve consumer and setup errors.
/// # Panics
/// Reject an implicit restart, an old series, a new chart or a premature origin.
/// Distinguish retention at exactly ten from a switch above ten.
fn check_consecutive_renewals() -> TestResult {
    use time_core::{FixtureAffineChart, FixtureReferenceInputError};

    let end: u64 = 14 * SECOND_NS;
    let chart: FixtureAffineChart = reference_chart(end, 0, [1, 1], 0.0, 0.0)?;
    let other: FixtureAffineChart = reference_chart(end, 0, [1, 1], 0.0, 0.0)?;
    let a: RefreshSeries = RefreshSeries::initial(1, 3.0 / 4.0);
    let b: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
    let first: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        distance: 9.0 / 32.0,
        ..a
    };
    let last: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 5,
        ..b
    };
    let complete = |confirm: bool| -> TestResult<FixtureCatalogueReference<'_>> {
        complete_first_renewal(&chart, [a, b], [first, last], confirm)
    };
    let replace: RefreshSeries = RefreshSeries {
        generation: 3,
        start: 7,
        ..first
    };
    let at: u64 = 9 * SECOND_NS;
    assert_eq!(
        reference_renew(complete(false)?, &chart, &[replace, last], 9, at)?.err(),
        Some(CombineError::Complete)
    );
    for stale in [
        first,
        RefreshSeries {
            generation: 2,
            ..replace
        },
        RefreshSeries {
            half_early: true,
            ..replace
        },
    ] {
        assert_eq!(
            reference_renew(complete(true)?, &chart, &[stale, last], 9, at)?.err(),
            Some(CombineError::Renewal { index: 0 })
        );
    }
    assert_eq!(
        reference_renew(complete(true)?, &other, &[replace, last], 9, at)?.err(),
        Some(CombineError::Reference(
            FixtureReferenceInputError::ForeignChartView
        ))
    );
    let changed: RefreshSeries = RefreshSeries {
        distance: 0.5,
        ..last
    };
    assert_eq!(
        reference_renew(complete(true)?, &chart, &[replace, changed], 9, at)?.err(),
        Some(CombineError::Changed { index: 1 })
    );
    for (distance, switch) in [(7.0 / 32.0, false), (6.0 / 32.0, true)] {
        // Four times (20 / 8) is ten. Four times (20 / 7) exceeds ten.
        let next: RefreshSeries = RefreshSeries {
            distance,
            ..replace
        };
        let closed: FixtureCatalogueReference<'_> =
            reference_renew(complete(true)?, &chart, &[next, last], 9, at)??;
        assert_eq!(
            closed.observation().principal_position(),
            Some(usize::from(!switch))
        );
        assert_eq!(closed.emission().is_some(), switch);
        if switch {
            check_new_votes(&closed, 4, &[true, false])?;
        }
    }
    check_confirmation_end(&chart, [replace, last], complete)?;
    check_straddling_votes(&chart, [a, b], [first, last])
}

/// B earns round three. Renewing C and then A across the boundary
/// changes exactly those two votes before A wins at round five.
/// # Errors
/// Preserve actual view, acquisition and frequency errors.
/// # Panics
/// Require the original principal until A passes the switching threshold
/// and distinguish both renewed votes from B's retained one.
fn check_straddling_votes(
    chart: &time_core::FixtureAffineChart,
    [a, b]: [RefreshSeries; 2],
    [first, last]: [RefreshSeries; 2],
) -> TestResult {
    use time_core::{FixturePendingReference, FixtureReferenceInputState};
    let settings: CombineSettings =
        reference_settings()?.with_frequency_profile(frequency_profile(1.0, 12.0, 10 * SECOND_NS)?);
    let c: RefreshSeries = RefreshSeries::initial(3, 7.0 / 8.0);
    let mut state: FixtureCatalogueReference<'_> = with_refresh_views(
        &[a, b, c],
        3,
        3,
        1.0,
        |views: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult<FixtureCatalogueReference<'_>> {
            let seed: FixturePendingReference<'_, '_> = FixtureReferenceInputState::new(chart)
                .prepare_catalogue(chart, views, settings, strata, &[None; 3])?;
            Ok(seed.close(MonotonicNs::new(3 * SECOND_NS))?)
        },
    )?;
    let third: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 7,
        ..c
    };
    // C cannot update the A/B pair. A still has four points. Its
    // fresh distance now makes the score four times 20/7, above ten.
    let winner: RefreshSeries = RefreshSeries {
        distance: 6.0 / 32.0,
        generation: 3,
        start: 9,
        ..first
    };
    for (at, inputs) in [
        (5, [first, b, c]),
        (7, [first, last, c]),
        (9, [first, last, third]),
        (11, [winner, last, third]),
    ] {
        assert_eq!(state.observation().principal_position(), Some(1));
        state = with_refresh_views(
            &inputs,
            at,
            3,
            1.0,
            |views: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<FixtureCatalogueReference<'_>> {
                let pending: FixturePendingReference<'_, '_> =
                    state.advance(chart, views, strata)?;
                let close: MonotonicNs = MonotonicNs::new(at * SECOND_NS);
                if at == 9 {
                    Ok(pending.close_for_renewal(close)?)
                } else {
                    Ok(pending.close(close)?)
                }
            },
        )?;
    }
    assert_eq!(state.observation().principal_position(), Some(0));
    check_new_votes(&state, 5, &[true, false, true])
}

/// Check the model that actually supplied the prior and which positions
/// have changed since it was learned, including across the roster boundary.
/// # Errors
/// Propagate missing evidence and enclosure failures.
/// # Panics
/// Require a new emission without losing the preceding model's identity.
fn check_new_votes(
    state: &FixtureCatalogueReference<'_>,
    round: u64,
    changed: &[bool],
) -> TestResult {
    use time_core::FixtureForecastWitness::{Renewed, Retained};
    let model: &FixtureConditionedFrequency = state.frequency().ok_or("no model")?;
    assert_eq!(model.forecast()?.emitted_round().get(), round);
    assert_eq!(
        state.emission().ok_or("emission")?.emitted_round().get(),
        round
    );
    let comparison: time_core::FixtureForecastDifference =
        model.forecast_difference().ok_or("prior")??;
    assert_eq!(comparison.prior_round().get(), 3);
    for (position, &new) in changed.iter().enumerate() {
        assert_eq!(
            comparison.witness(position),
            Some(if new { Renewed } else { Retained })
        );
    }
    assert_eq!(comparison.witness(changed.len()), None);
    Ok(())
}

/// A's score doubles again to eight and then sixteen. B's arrival
/// releases A's pending observation from two seconds earlier.
/// # Errors
/// Preserve ordered comparison and model failures.
/// # Panics
/// Require A's original age and deny both a loan and another renewal.
fn check_confirmation_end<'chart>(
    chart: &'chart time_core::FixtureAffineChart,
    [a, b]: [RefreshSeries; 2],
    complete: impl Fn(bool) -> TestResult<FixtureCatalogueReference<'chart>>,
) -> TestResult {
    use time_core::{FixturePendingReference, FixtureTerminalReference};
    let prefix = || -> TestResult<FixtureCatalogueReference<'chart>> {
        let state: FixtureCatalogueReference<'_> =
            reference_renew(complete(true)?, chart, &[a, b], 9, 9 * SECOND_NS)??;
        assert_eq!(state.observation().principal_position(), Some(1));
        assert!(state.emission().is_none());
        assert_eq!(
            state
                .frequency()
                .ok_or("model")?
                .forecast()?
                .emitted_round()
                .get(),
            3
        );
        Ok(state)
    };
    let last: RefreshSeries = RefreshSeries {
        generation: 3,
        start: 9,
        ..b
    };
    with_refresh_views(
        &[a, last],
        11,
        2,
        1.0,
        |views: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            let at: MonotonicNs = MonotonicNs::new(11 * SECOND_NS);
            let repeated: FixturePendingReference<'_, '_> =
                prefix()?.advance(chart, views, strata)?;
            assert_eq!(
                repeated.close_for_renewal(at).err(),
                Some(CombineError::Catalogue)
            );
            let attempt: FixturePendingReference<'_, '_> =
                prefix()?.advance(chart, views, strata)?;
            let mut called: bool = false;
            let refused: Result<((), FixtureTerminalFeedback), CombineError> =
                attempt.finish(at, |_: FixtureTerminalReference<'_, '_>| -> () {
                    called = true;
                });
            assert_eq!(refused, Err(CombineError::Catalogue));
            assert!(!called);
            let closed: FixtureCatalogueReference<'_> =
                prefix()?.advance(chart, views, strata)?.close(at)?;
            assert_eq!(closed.observation().principal_position(), Some(0));
            let emission: &time_core::FixtureConditionedEmission =
                closed.emission().ok_or("pending A")?;
            assert_eq!(
                emission
                    .newest_row()
                    .context()
                    .association_generation()
                    .get(),
                3
            );
            assert_eq!(emission.received_at(), MonotonicNs::new(9 * SECOND_NS));
            assert_eq!(emission.evidence_age(), horizon(2 * SECOND_NS)?);
            check_new_votes(&closed, 5, &[true, true])
        },
    )
}

/// A half tick outside the common chart on an older nonprincipal input
/// and a late close both matter. Exercise chart and receipt limits apart.
/// # Errors
/// Preserve an unexpected setup or numerical error.
/// # Panics
/// Require the exact accepted and rejected sides of each boundary.
#[test]
fn closes_current_members() -> TestResult {
    use time_core::{
        FixtureAffineChart, FixtureChartError, FixtureReferenceInputError as Refusal,
        FixtureReferenceInputState,
    };
    let first: RefreshSeries = RefreshSeries::initial(1, 3.0 / 4.0);
    let other: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
    let close: u64 = 4 * SECOND_NS;
    let chart: FixtureAffineChart = reference_chart(close, SECOND_NS, [1, 1], 0.0, 0.0)?;
    let trial = |row: RefreshSeries,
                 at: u64|
     -> TestResult<Result<FixtureCatalogueReference<'_>, CombineError>> {
        reference_seed(
            FixtureReferenceInputState::new(&chart),
            &chart,
            &[row, other],
            reference_settings()?,
            at,
        )
    };
    assert!(trial(first, close)??.emission().is_some());
    assert_eq!(
        trial(
            RefreshSeries {
                half_early: true,
                ..first
            },
            close
        )?
        .err(),
        Some(CombineError::Reference(Refusal::Projection {
            source: FixtureChartError::HistoryOutsideDomain { index: 0 }
        }))
    );
    assert_eq!(
        trial(first, close + 1)?.err(),
        Some(CombineError::Reference(Refusal::Projection {
            source: FixtureChartError::QueryOutsideDomain
        }))
    );
    let expiring: RefreshSeries = RefreshSeries {
        middle_end: 3,
        ..first
    };
    assert!(trial(expiring, 3 * SECOND_NS)??.emission().is_some());
    assert_eq!(
        trial(expiring, 3 * SECOND_NS + 1)?.err(),
        Some(CombineError::Closing(FixtureConditionedError::Expired))
    );
    assert!(trial(first, close)??.emission().is_some());
    Ok(())
}

/// Drive the actual scorer to the final replacement with a new principal.
/// The final row is from A even though B finished the sequence. At close
/// one contributor has exactly reached its inclusive cutoff.
/// # Errors
/// Separate construction or terminal admission failure from test assertions.
/// # Panics
/// Require the original producer's feedback independently of the returned value.
fn finish_earned<T>(
    chart: &time_core::FixtureAffineChart,
    half: bool,
    close: u64,
    expected: &FixtureTerminalFeedback,
    inspect: impl FnOnce(time_core::FixtureTerminalReference<'_, '_>) -> TestResult<T>,
) -> TestResult<Result<T, CombineError>> {
    let a: RefreshSeries = RefreshSeries::initial(1, 21.0 / 32.0);
    let b: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
    match finish_series(chart, [a, b], reference_settings()?, half, close, inspect)? {
        Ok((result, feedback, _)) => {
            assert_eq!(&feedback, expected);
            Ok(Ok(result))
        }
        Err(reason) => Ok(Err(reason)),
    }
}

/// One controlled close with the actual feedback and every historical
/// return. Keep the original loan refusal separate from a callback error.
type SeriesClose<T> = TestResult<
    Result<
        (
            T,
            FixtureTerminalFeedback,
            time_core::FixtureCatalogueAccounting,
        ),
        CombineError,
    >,
>;

/// Carry a controlled initial pair and profile through the same two
/// replacements. Return the actual feedback independently of the callback.
/// # Errors
/// Distinguish setup and observer failures from a rejected terminal close.
fn finish_series<T>(
    chart: &time_core::FixtureAffineChart,
    [a, b]: [RefreshSeries; 2],
    settings: CombineSettings,
    half: bool,
    close: u64,
    inspect: impl FnOnce(time_core::FixtureTerminalReference<'_, '_>) -> TestResult<T>,
) -> SeriesClose<T> {
    let next: RefreshSeries = RefreshSeries {
        start: 3,
        generation: 2,
        distance: 1.0 / 32.0,
        increment: DENOMINATOR / 512,
        terminal_half: half,
        middle_end: 8,
        ..a
    };
    let last: RefreshSeries = RefreshSeries {
        start: 5,
        generation: 2,
        ..b
    };
    let retained: FixtureCatalogueReference<'_> =
        retained_reference(chart, &[a, b], next, settings, 5 * SECOND_NS)?;
    with_refresh_views(
        &[next, last],
        7,
        2,
        1.0,
        |agreement: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> SeriesClose<T> {
            let pending: time_core::FixturePendingReference<'_, '_> =
                retained.advance(chart, agreement, strata)?;
            let mut result: Option<TestResult<T>> = None;
            match pending.finish_with_accounting(
                MonotonicNs::new(close),
                |loan: time_core::FixtureTerminalReference<'_, '_>| -> () {
                    result = Some(inspect(loan));
                },
            ) {
                Ok((feedback, accounting)) => Ok(Ok((
                    result.ok_or("missing terminal loan")??,
                    feedback,
                    accounting,
                ))),
                Err(reason) => Ok(Err(reason)),
            }
        },
    )
}

/// Inspect an earned result before the final replacement.
/// # Panics
/// The pending estimate cannot lend the original reference early.
fn check_early_terminal(pending: time_core::FixturePendingReference<'_, '_>, at: u64) {
    use time_core::FixtureTerminalReference;
    assert!(pending.observation().estimate().is_some());
    let mut seen: bool = false;
    let result: Result<((), FixtureTerminalFeedback), CombineError> = pending.finish(
        MonotonicNs::new(at * SECOND_NS),
        |_: FixtureTerminalReference<'_, '_>| -> () {
            seen = true;
        },
    );
    assert_eq!(result, Err(CombineError::Catalogue));
    assert!(!seen);
}

/// A rank change may earn an estimate before the last position, just
/// like the seed. Neither grants terminal access to the controller.
/// # Errors
/// Propagate setup and ordinary renewal errors.
/// # Panics
/// Reject early delivery, replay of an old emission, or loss of an earned one.
#[test]
fn terminal_requires_last_replacement() -> TestResult {
    use time_core::{
        FixtureAffineChart, FixturePendingReference, FixtureReferenceInputState,
        FixtureTerminalReference,
    };
    let chart: FixtureAffineChart = reference_chart(25 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
    let a: RefreshSeries = RefreshSeries::initial(1, 3.0 / 4.0);
    let b: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
    let next: RefreshSeries = RefreshSeries {
        start: 3,
        generation: 2,
        distance: 1.0 / 64.0,
        ..a
    };
    let last: RefreshSeries = RefreshSeries {
        start: 5,
        generation: 2,
        ..b
    };
    with_refresh_views(
        &[a, b],
        3,
        2,
        1.0,
        |views: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            check_early_terminal(
                FixtureReferenceInputState::new(&chart).prepare_catalogue(
                    &chart,
                    views,
                    reference_settings()?,
                    strata,
                    &[None, None],
                )?,
                3,
            );
            Ok(())
        },
    )?;
    let seed = || -> TestResult<FixtureCatalogueReference<'_>> {
        Ok(reference_seed(
            FixtureReferenceInputState::new(&chart),
            &chart,
            &[a, b],
            reference_settings()?,
            3 * SECOND_NS,
        )??)
    };
    with_refresh_views(
        &[next, b],
        5,
        2,
        1.0,
        |views: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            let at: MonotonicNs = MonotonicNs::new(5 * SECOND_NS);
            assert_eq!(
                seed()?
                    .advance(&chart, views, strata)?
                    .close_for_renewal(at)
                    .err(),
                Some(CombineError::Catalogue)
            );
            check_early_terminal(seed()?.advance(&chart, views, strata)?, 5);
            Ok(())
        },
    )?;
    let switched: FixtureCatalogueReference<'_> =
        reference_renew(seed()?, &chart, &[next, b], 5, 5 * SECOND_NS)??;
    assert!(switched.emission().is_some());
    with_refresh_views(
        &[next, last],
        7,
        2,
        1.0,
        |views: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            let pending: FixturePendingReference<'_, '_> =
                switched.advance(&chart, views, strata)?;
            let (result, feedback): (TestResult, FixtureTerminalFeedback) = pending.finish(
                MonotonicNs::new(8 * SECOND_NS),
                |terminal: FixtureTerminalReference<'_, '_>| -> TestResult {
                    phase::retained(&chart, terminal)
                },
            )?;
            result?;
            assert_eq!(feedback, FixtureTerminalFeedback::Unissued);
            Ok(())
        },
    )?;
    Ok(())
}

/// Two earned models, received at 3 s and 5 s. Only the new model
/// needs to survive a later poll once the comparison has closed at 7 s.
/// # Errors
/// Preserve any loss of genuine support or checked history.
/// # Panics
/// Detect a reset age, a reset growth epoch, a rechecked predecessor
/// or rounding away the exclusive upper limit.
fn check_poll_limits() -> TestResult {
    use super::{FrequencySequence, frequency_of, frequency_sequence};
    use time_core::FixtureFrequencyError::{Expired, QueryBeforeReference, ValidationInvariant};
    let a: RefreshSeries = RefreshSeries::initial(41, 3.0 / 4.0);
    let b: RefreshSeries = RefreshSeries::initial(17, 5.0 / 8.0);
    let next: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        distance: 1.0 / 32.0,
        increment: DENOMINATOR / 512,
        ..a
    };
    let end: u64 = 7 * SECOND_NS;
    let (_, _, state): FrequencySequence =
        frequency_sequence(a, b, next, frequency_profile(1.0, 12.0, 4 * SECOND_NS + 1)?)?;
    let projected: FixtureConditionedFrequency = frequency_of(&state)?;
    assert_eq!(
        projected.check_forecast_at(MonotonicNs::new(end)),
        Err(ValidationInvariant)
    );
    let closed: FixtureConditionedFrequency = state
        .frequency_at_close(MonotonicNs::new(end))?
        .ok_or("profile")?;
    let point: FixtureConditionedForecast = closed.closing_forecast().ok_or("close")?;
    assert_eq!(point.received_at(), MonotonicNs::new(5 * SECOND_NS));
    assert_eq!(
        state.check_frequency_at_close(MonotonicNs::new(end + 1)),
        Err(CombineError::Frequency(Expired))
    );
    let age_limit: u64 = 9 * SECOND_NS + 1;
    for (at, expected) in [
        (end, Ok(())),
        (end + 1, Ok(())),
        (age_limit - 1, Ok(())),
        (age_limit, Err(Expired)),
        (age_limit + 1, Err(Expired)),
        (end, Ok(())),
    ] {
        assert_eq!(closed.check_forecast_at(MonotonicNs::new(at)), expected);
        assert_eq!(closed.closing_forecast(), Some(point));
    }
    // Both models survive to 12s under a wide cap. Use the independent
    // call to the full refresh to obtain the outward enclosure at 12s.
    let (_, _, wide): FrequencySequence =
        frequency_sequence(a, b, next, frequency_profile(1.0, 12.0, 10 * SECOND_NS)?)?;
    let later: u64 = 12 * SECOND_NS;
    let predicted: FixtureConditionedForecast = wide
        .frequency_at_close(MonotonicNs::new(later))?
        .as_ref()
        .and_then(FixtureConditionedFrequency::closing_forecast)
        .ok_or("12s")?;
    let expected: f64 = 5.0 * (1.125 + (1.0 + 3.0_f64.sqrt()) / 2048.0);
    let cap: f64 = predicted.added_growth_upper_seconds();
    assert!((predicted.added_growth_seconds() - expected).abs() <= 8.0 * f64::EPSILON * expected);
    assert!(cap > predicted.added_growth_seconds());
    for (bound, outcome) in [
        (cap.next_down(), Err(Expired)),
        (cap, Err(Expired)),
        (cap.next_up(), Ok(())),
    ] {
        let (_, _, active): FrequencySequence =
            frequency_sequence(a, b, next, frequency_profile(1.0, bound, 10 * SECOND_NS)?)?;
        let close: u64 = end + SECOND_NS / 2;
        let retained: FixtureConditionedFrequency = active
            .frequency_at_close(MonotonicNs::new(close))?
            .ok_or("active")?;
        assert_eq!(
            retained.check_forecast_at(MonotonicNs::new(close - 1)),
            Err(QueryBeforeReference)
        );
        retained.check_forecast_at(MonotonicNs::new(close))?;
        retained.check_forecast_at(MonotonicNs::new(later - 1))?;
        assert_eq!(retained.check_forecast_at(MonotonicNs::new(later)), outcome);
        assert_eq!(
            retained.check_forecast_at(MonotonicNs::new(later + 1)),
            Err(Expired)
        );
        retained.check_forecast_at(MonotonicNs::new(later - 1))?;
    }
    Ok(())
}

/// The last replacement must still satisfy every earlier contribution.
/// # Errors
/// Preserve setup errors and unexpected closure refusals.
/// # Panics
/// Require callbacks at equality only, on either side of late refusal.
#[test]
fn closes_at_individual_limit() -> TestResult {
    use time_core::FixtureTerminalReference;
    check_poll_limits()?;
    let chart: time_core::FixtureAffineChart =
        reference_chart(25 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
    let mut calls: usize = 0;
    for extra in [0, 1, 0] {
        let outcome: Result<(), CombineError> = finish_earned(
            &chart,
            true,
            8 * SECOND_NS + extra,
            &FixtureTerminalFeedback::Unissued,
            |terminal: FixtureTerminalReference<'_, '_>| -> TestResult {
                calls += 1;
                let emission: &time_core::FixtureConditionedEmission =
                    terminal.emission().ok_or("earned")?;
                assert_eq!(emission.emitted_round().get(), 3);
                assert_eq!(emission.closed_at(), terminal.closed_at());
                assert!(emission.newest_row().reference_half());
                assert!(terminal.estimate().is_some());
                Ok(())
            },
        )?;
        if extra == 0 {
            outcome?;
        } else {
            assert_eq!(
                outcome,
                Err(CombineError::Closing(FixtureConditionedError::Expired))
            );
        }
    }
    assert_eq!(calls, 2);
    Ok(())
}

mod phase {
    //! One terminal permit, two independent clock readings and actual feedback.
    use super::{
        CombineError, FixtureConditionedAgreement, FixtureOperatorFaultBudget,
        FixturePrincipalStratum,
    };
    use super::{
        DENOMINATOR, FixtureConditionedForecast, FixtureConditionedFrequency,
        FixtureFrequencyAdmission, NonZeroU64, RefreshSeries, SECOND_NS, TestResult, check_mean,
        finish_earned, finish_series, frequency_profile, horizon, reference_chart,
        reference_settings,
    };
    use time_core::{
        FixtureAdaptiveHorizonProfile, FixtureAffineChart, FixtureAutomaticCorrectionProfile,
        FixtureBaselineError, FixtureChartFrames, FixtureConditionedCombination,
        FixtureConditionedEmission, FixtureControllerClockMap, FixtureControllerClockMapInput,
        FixtureFrequencyClockAssociation, FixtureFrequencyError, FixturePhaseBaseline,
        FixturePhaseError, FixturePhaseNow, FixturePhasePlanOwner, FixturePhaseProfile,
        FixturePhaseProposal, FixturePhaseReferenceAdmission,
        FixturePhaseResidualPermission::{Allow, Deny},
        FixturePhaseRetirementReason, FixturePhaseSettlement, FixtureRateClock,
        FixtureRateClockContext, FixtureRateCursorStatus, FixtureRateDeliveryError,
        FixtureRateSettlement, FixtureRateSettlementCursor, FixtureRateSpan,
        FixtureReferenceReadiness, FixtureSettledPrediction, FixtureSettledRateInterval,
        FixtureStepDirections, FixtureStepError, FixtureStepLimits, FixtureStepUpdateWindow,
        FixtureTerminalFeedback, FixtureTerminalReference,
    };
    use time_core::{
        FixtureOperatorFaultBudget::{NoFaults, OneFault},
        FixtureOperatorSupport, FixtureSettledDifference,
    };
    use time_domain::{ActiveAwakeDurationNs, ActiveAwakeNs, MonotonicNs};

    /// Complete one catalogue issue on the original basis. The active
    /// displacement uses 1/128 s, the end advances by 2/128 s, and the
    /// caller specifies the later acknowledgement.
    /// # Errors
    /// Preserve any input, setup or terminal classification failure.
    /// # Panics
    /// Check the real issuance, consumption and independent deadline.
    fn deliver<'producer, 'chart>(
        chart: &'chart FixtureAffineChart,
        terminal: FixtureTerminalReference<'producer, 'chart>,
        half: bool,
        completed: bool,
        rate: f64,
        received: u64,
    ) -> TestResult<time_core::FixturePhaseRetirement<'producer>> {
        let (mut owner, admission): (
            FixturePhasePlanOwner<'_, '_>,
            FixturePhaseReferenceAdmission,
        ) = receive(chart, terminal, 1.0 / 16.0)?;
        assert!(
            matches!(admission, FixturePhaseReferenceAdmission::Accepted { emitted_round }
            if emitted_round.get() == 3)
        );
        check_proposal(&mut owner, half)?;
        settle_issued(owner, CLOSE, completed, rate, received)
    }

    /// Apply one measured interval to the outstanding proposal, with
    /// a later acknowledgement and the same active duration on both charts.
    /// # Errors
    /// Preserve interval, chart and settlement failures.
    /// # Panics
    /// Require the exact issuing instant, consumed ordinal and expiry behavior.
    fn settle_issued<'producer>(
        owner: FixturePhasePlanOwner<'producer, '_>,
        issued: u64,
        completed: bool,
        rate: f64,
        received: u64,
    ) -> TestResult<time_core::FixturePhaseRetirement<'producer>> {
        let start: FixturePhaseNow = owner.current_time();
        assert_eq!(start.monotonic(), MonotonicNs::new(issued));
        let end: FixturePhaseNow = FixturePhaseNow::new(
            context()?,
            ActiveAwakeNs::new(ACTIVE + SECOND_NS / 128),
            MonotonicNs::new(issued.checked_add(SECOND_NS / 64).ok_or("end")?),
        );
        let interval: FixtureSettledRateInterval = FixtureSettledRateInterval::new(
            context()?,
            label(17)?,
            FixtureRateSpan::new(
                (start.active(), end.active()),
                (start.monotonic(), end.monotonic()),
            )?,
            rate,
            FixtureChartFrames::new(label(5)?, label(7)?, label(9)?, label(11)?)?,
            owner.chart().domain(),
        )?;
        let event: FixtureRateSettlement = if completed {
            FixtureRateSettlement::Completed(interval)
        } else {
            FixtureRateSettlement::Cancelled(interval)
        };
        let at: FixturePhaseNow =
            FixturePhaseNow::new(context()?, end.active(), MonotonicNs::new(received));
        let FixturePhaseSettlement::Known(mut retired) = owner.settle(event, Some(baseline()?), at)
        else {
            return Err("known movement refused".into());
        };
        assert_eq!(
            retired.cursor().ok_or("cursor")?.next_ordinal(),
            Some(label(18)?)
        );
        if received == 24 * SECOND_NS {
            assert_eq!(retired.debt_error(), Some(&FixturePhaseError::Expired));
            assert_eq!(
                retired.resume(at, Allow).err(),
                Some(FixturePhaseError::TerminalCatalogue)
            );
        }
        Ok(retired)
    }

    /// Cancel or complete the issued rate after one active tick of 1/128 s.
    /// Return the original forecast for a separate custody comparison.
    /// # Errors
    /// Preserve any setup, controller or delivery error.
    /// # Panics
    /// Check exact debt, old model and cursor accounting.
    fn settle_brief(
        chart: &FixtureAffineChart,
        terminal: FixtureTerminalReference<'_, '_>,
        half: bool,
        retain: bool,
        received: u64,
    ) -> TestResult<FixtureConditionedForecast> {
        let frequency: &FixtureConditionedFrequency =
            terminal.frequency().ok_or("missing profile")?;
        let closed: FixtureConditionedForecast =
            frequency.closing_forecast().ok_or("no closing forecast")?;
        assert_eq!(closed.evaluated_at(), MonotonicNs::new(CLOSE));
        assert_eq!(closed.principal_position(), usize::from(retain));
        assert_eq!(
            closed.newest_row().context().association_generation().get(),
            if retain { 1 } else { 2 }
        );
        let round: NonZeroU64 = label(3)?;
        assert_eq!(
            frequency.admission(),
            if retain {
                FixtureFrequencyAdmission::Refused {
                    emitted_round: round,
                    reason: FixtureFrequencyError::MeasuredSkew,
                }
            } else {
                FixtureFrequencyAdmission::Accepted {
                    emitted_round: round,
                }
            }
        );
        let retired: time_core::FixturePhaseRetirement<'_> =
            deliver(chart, terminal, half, retain, 3.0 / 4096.0, received)?;
        assert_eq!(
            retired
                .replacement()?
                .phase_at_reference_seconds()
                .to_bits(),
            (3.0_f64 / 524_288.0).to_bits()
        );
        // (3 - (-1)) / (4096 * 128) reduces debt, while the
        // anchor must move by only 3 / (4096 * 128).
        check_mean(
            retired.remaining_phase_seconds().ok_or("missing debt")?,
            retired
                .remaining_phase_error_seconds()
                .ok_or("missing error")?,
            bounds(half, 0x3f81_fc00_0000_0000),
            4.0 * f64::EPSILON,
        );
        Ok(closed)
    }

    /// A is finally principal at second seven. With a tight measured-skew
    /// ceiling only the earlier B model may survive. Both paths issue at eight.
    /// # Errors
    /// Return setup or unexpected custody failures before numerical checks.
    /// # Panics
    /// Fail on a wrong clock, learned round, actual delivery or finite debt.
    fn predict_delivered(
        half: bool,
        retain: bool,
        profile: time_core::FixtureFrequencyProfile,
        received: u64,
        chart_end: u64,
    ) -> TestResult<Result<FixtureSettledPrediction, FixtureFrequencyError>> {
        let chart: FixtureAffineChart = reference_chart(chart_end, 0, [1, 1], 0.0, 0.0)?;
        let initial: i128 = if retain { -DENOMINATOR / 1024 } else { 0 };
        let a: RefreshSeries = RefreshSeries {
            increment: initial,
            ..RefreshSeries::initial(1, if retain { 21.0 / 32.0 } else { 3.0 / 4.0 })
        };
        let b: RefreshSeries = RefreshSeries {
            increment: initial,
            ..RefreshSeries::initial(2, 5.0 / 8.0)
        };
        let settings: super::CombineSettings =
            reference_settings()?.with_frequency_profile(profile);
        let (prior, outcome, _): (
            FixtureConditionedForecast,
            FixtureTerminalFeedback,
            time_core::FixtureCatalogueAccounting,
        ) = finish_series(
            &chart,
            [a, b],
            settings,
            half,
            CLOSE,
            |terminal: FixtureTerminalReference<'_, '_>| -> TestResult<FixtureConditionedForecast> {
                settle_brief(&chart, terminal, half, retain, received)
            },
        )??;
        let FixtureTerminalFeedback::Settled {
            ordinal,
            observed_at,
            replacement,
            readiness: FixtureReferenceReadiness::CoordinateChanged,
            retirement: None,
            prediction: Some(prediction),
        } = outcome
        else {
            return Err("lost model decision".into());
        };
        assert_eq!(ordinal, label(17)?);
        assert_eq!(observed_at, MonotonicNs::new(received));
        assert_eq!(replacement, Some(delivered_frames()?));
        assert_eq!(format!("{outcome:?}"), "Settled { .. }");
        if let Ok(value) = &prediction {
            assert!(value.follows(&prior));
            assert_eq!(value.emitted_round(), label(if retain { 1 } else { 3 })?);
            assert_eq!(value.ordinal(), label(17)?);
            assert_eq!(
                value.received_at(),
                MonotonicNs::new(if retain { 3 } else { 5 } * SECOND_NS)
            );
            assert_eq!(
                value.projected_at(),
                MonotonicNs::new(if retain { 3 } else { 7 } * SECOND_NS)
            );
            assert_eq!(value.evaluated_at(), MonotonicNs::new(received));
            assert_eq!(
                value.evidence_age(),
                horizon(received - value.received_at().nanoseconds())?
            );
            assert_eq!(
                value.frames(),
                FixtureChartFrames::new(label(1)?, label(1)?, label(9)?, label(11)?)?
            );
            assert_eq!(format!("{value:?}"), "FixtureSettledPrediction { .. }");
        }
        Ok(prediction)
    }

    /// Keep the final principal, labels and times while changing the rate
    /// learned from B at the seed. Separately change the phase and the close.
    /// # Errors
    /// Preserve chart, learning and closing failures for every comparison.
    /// # Panics
    /// Confirm each distinct input before checking that the join refuses it.
    fn check_prediction_origin(prediction: &FixtureSettledPrediction, at: u64) -> TestResult {
        let chart: FixtureAffineChart = reference_chart(at, 0, [1, 1], 0.0, 0.0)?;
        let read_close =
            |terminal: FixtureTerminalReference<'_, '_>| -> TestResult<FixtureConditionedForecast> {
                terminal
                    .frequency()
                    .and_then(FixtureConditionedFrequency::closing_forecast)
                    .ok_or_else(|| "missing closing forecast".into())
            };
        let observe = |offset: i128,
                       rate: i128,
                       close: u64,
                       age: u64|
         -> TestResult<FixtureConditionedForecast> {
            let settings: super::CombineSettings =
                reference_settings()?.with_frequency_profile(frequency_profile(2.0, 12.0, age)?);
            let a: RefreshSeries = RefreshSeries {
                center: offset,
                ..RefreshSeries::initial(1, 3.0 / 4.0)
            };
            let b: RefreshSeries = RefreshSeries {
                center: offset,
                increment: rate,
                ..RefreshSeries::initial(2, 5.0 / 8.0)
            };
            let (closed, feedback, _): (
                FixtureConditionedForecast,
                FixtureTerminalFeedback,
                time_core::FixtureCatalogueAccounting,
            ) = finish_series(&chart, [a, b], settings, false, close, read_close)??;
            assert_eq!(feedback, FixtureTerminalFeedback::Unissued);
            Ok(closed)
        };
        let age: u64 = 10 * SECOND_NS;
        let same: FixtureConditionedForecast = observe(0, 0, CLOSE, age)?;
        // Identical observations and close, but no permission to predict at
        // the final instant the original profile still admits.
        let shorter: FixtureConditionedForecast = observe(0, 0, CLOSE, age - 1)?;
        let changed: FixtureConditionedForecast = observe(0, DENOMINATOR / 4096, CLOSE, age)?;
        let shifted: FixtureConditionedForecast = observe(DENOMINATOR / 4096, 0, CLOSE, age)?;
        let earlier: FixtureConditionedForecast = observe(0, 0, CLOSE - 1, age)?;
        assert_eq!(same.principal_position(), 0);
        for other in [&changed, &shifted, &earlier, &shorter] {
            assert_eq!(other.principal_position(), same.principal_position());
            assert_eq!(other.emitted_round(), same.emitted_round());
            assert_eq!(other.received_at(), same.received_at());
            assert_eq!(other.projected_at(), same.projected_at());
            assert_eq!(other.newest_row().context(), same.newest_row().context());
            assert_eq!(
                other.newest_row().observation_key(),
                same.newest_row().observation_key()
            );
        }
        assert_eq!(
            changed.newest_row().corrected_phase_numerator(),
            same.newest_row().corrected_phase_numerator()
        );
        assert_eq!(changed.evaluated_at(), same.evaluated_at());
        assert_ne!(
            changed.mean_seconds_per_second().to_bits(),
            same.mean_seconds_per_second().to_bits()
        );
        assert!(
            (shifted.anchor_phase_seconds() - same.anchor_phase_seconds() - 1.0 / 4096.0).abs()
                < f64::EPSILON
        );
        assert_eq!(earlier.evaluated_at(), MonotonicNs::new(CLOSE - 1));
        assert_eq!(
            earlier.anchor_phase_seconds().to_bits(),
            same.anchor_phase_seconds().to_bits()
        );
        assert!(prediction.follows(&same));
        assert!(!prediction.follows(&changed));
        assert!(!prediction.follows(&shifted));
        assert!(!prediction.follows(&earlier));
        assert_eq!(shorter.evaluated_at(), same.evaluated_at());
        assert_eq!(
            shorter.mean_seconds_per_second().to_bits(),
            same.mean_seconds_per_second().to_bits()
        );
        assert_eq!(
            shorter.anchor_phase_seconds().to_bits(),
            same.anchor_phase_seconds().to_bits()
        );
        assert!(!prediction.follows(&shorter));
        Ok(())
    }

    /// # Errors
    /// Healthy aggregate acknowledgements and both learning paths must settle.
    /// # Panics
    /// Distinguish total movement from baseline refund, and receipt from end.
    #[test]
    fn predicts_after_known_delivery() -> TestResult {
        let at: u64 = CLOSE + 3 * SECOND_NS / 128;
        for half in [false, true] {
            let prediction: FixtureSettledPrediction = predict_delivered(
                half,
                false,
                frequency_profile(2.0, 12.0, 10 * SECOND_NS)?,
                at,
                at,
            )??;
            // Equal whole-tick skews give 3/4 gain. Phase 9/1024 minus
            // 3/524288 plus (3/2048)*(131/128). For a half tick use the
            // independent rational three-point fit at [3,4,5-1/2e9].
            let expected: [f64; 2] = if half {
                [
                    f64::from_bits(0x3f85_0f00_001b_22c0),
                    f64::from_bits(0x3f85_0f00_001b_22c1),
                ]
            } else {
                [5391.0 / 524_288.0; 2]
            };
            check_mean(
                prediction.nominal_phase_seconds(),
                prediction.phase_roundoff_seconds(),
                expected,
                8.0 * f64::EPSILON,
            );
            if !half {
                check_prediction_origin(&prediction, at)?;
                let growth: f64 = (1.125 + (1.0 + 3.0_f64.sqrt()) / 2048.0) * 131.0 / 128.0;
                assert!((prediction.added_growth_seconds() - growth).abs() < 32.0 * f64::EPSILON);
                assert!(prediction.added_growth_upper_seconds() >= growth);
                assert!(prediction.added_growth_upper_seconds() < growth + 1.0e-10);
            }
        }
        let retained: FixtureSettledPrediction = predict_delivered(
            false,
            true,
            frequency_profile(7.0 / 8.0, 12.0, 10 * SECOND_NS)?,
            at,
            at,
        )??;
        // Seed B's -1/1024 anchor and slope at second three survive A's
        // refused skew. The old model drifts for 643/128 seconds.
        check_mean(
            retained.nominal_phase_seconds(),
            retained.phase_roundoff_seconds(),
            [-3087.0 / 524_288.0; 2],
            8.0 * f64::EPSILON,
        );
        Ok(())
    }

    /// A missing prediction cannot erase completed work. Verify the effect
    /// from the scripted rate and active span independently of chart reuse.
    /// # Errors
    /// Reject a missing receipt or a failed, expected representable movement.
    /// # Panics
    /// Check the precise settlement, endpoint and independent failure step.
    fn check_delivery_history(
        accounting: &time_core::FixtureCatalogueAccounting,
        cause: FixtureFrequencyError,
    ) -> TestResult {
        assert_eq!(accounting.retirement, None);
        let receipt: time_core::FixtureRateReceipt = accounting.receipt.ok_or("lost completion")?;
        assert_eq!(
            receipt.kind(),
            time_core::FixtureRateSettlementKind::Completed
        );
        assert_eq!(
            receipt.ended_at(),
            Some(MonotonicNs::new(CLOSE + SECOND_NS / 64))
        );
        if cause == FixtureFrequencyError::NoModel {
            // The chart exists independently of the missing prediction.
            let (movement, error): (f64, f64) =
                receipt.movement_seconds()?.ok_or("missing movement")?;
            assert_eq!(movement.to_bits(), (3.0_f64 / 524_288.0).to_bits());
            assert!(error > 0.0 && error <= movement * 4.0 * f64::EPSILON);
        } else {
            assert!(matches!(
                receipt.movement_seconds(),
                Err(time_core::FixtureChartError::Arithmetic {
                    step: time_core::FixtureChartStep::RateTimesElapsed,
                    ..
                })
            ));
        }
        Ok(())
    }

    /// Keep consumed movement separate from two independently unusable
    /// predictions. No learned row and a failed chart are different refusals.
    /// # Errors
    /// Return unexpected setup or closure errors.
    /// # Panics
    /// Check the actual model, replacement and immutable historical refusal.
    #[test]
    fn preserves_failed_prediction() -> TestResult {
        let at: u64 = CLOSE + 3 * SECOND_NS / 128;
        let chart: FixtureAffineChart = reference_chart(at, 0, [1, 1], 0.0, 0.0)?;
        let pair: [RefreshSeries; 2] = [
            RefreshSeries::initial(1, 3.0 / 4.0),
            RefreshSeries::initial(2, 5.0 / 8.0),
        ];
        // MIN_POSITIVE is normal on receipt. Its product with 1/128 is subnormal.
        for (skew, rate, cause) in [
            (0.0, 3.0 / 4096.0, FixtureFrequencyError::NoModel),
            (
                2.0,
                f64::MIN_POSITIVE,
                FixtureFrequencyError::AnchorRebaseUnavailable,
            ),
        ] {
            let settings: super::CombineSettings = reference_settings()?
                .with_frequency_profile(frequency_profile(skew, 12.0, 10 * SECOND_NS)?);
            let inspect = |terminal: FixtureTerminalReference<'_, '_>| -> TestResult {
                let state: &FixtureConditionedFrequency =
                    terminal.frequency().ok_or("missing profile")?;
                if cause == FixtureFrequencyError::NoModel {
                    assert_eq!(state.forecast(), Err(FixtureFrequencyError::NoModel));
                    assert!(state.closing_forecast().is_none());
                } else {
                    assert_eq!(
                        state.closing_forecast().ok_or("no model")?.emitted_round(),
                        label(3)?
                    );
                }
                let retired: time_core::FixturePhaseRetirement<'_> =
                    deliver(&chart, terminal, false, true, rate, at)?;
                if cause == FixtureFrequencyError::NoModel {
                    assert!(retired.replacement().is_ok());
                    assert!(retired.remaining_phase_seconds().is_some());
                } else {
                    assert!(matches!(
                        retired.replacement(),
                        Err(time_core::FixtureChartError::Arithmetic {
                            step: time_core::FixtureChartStep::RateTimesElapsed,
                            ..
                        })
                    ));
                }
                Ok(())
            };
            let ((), outcome, accounting): (
                (),
                FixtureTerminalFeedback,
                time_core::FixtureCatalogueAccounting,
            ) = finish_series(&chart, pair, settings, false, CLOSE, inspect)??;
            check_delivery_history(&accounting, cause)?;
            assert_eq!(
                outcome,
                FixtureTerminalFeedback::Settled {
                    ordinal: label(17)?,
                    observed_at: MonotonicNs::new(at),
                    replacement: (cause == FixtureFrequencyError::NoModel)
                        .then_some(delivered_frames()?),
                    readiness: FixtureReferenceReadiness::CoordinateChanged,
                    retirement: None,
                    prediction: Some(Err(cause)),
                }
            );
        }
        Ok(())
    }

    /// Construct two independent series in the next association.
    fn fresh_pair(start: u64) -> [RefreshSeries; 2] {
        [1, 2].map(|id: u64| -> RefreshSeries {
            RefreshSeries {
                start,
                generation: 3,
                ..RefreshSeries::initial(id, 1.0 / 16.0)
            }
        })
    }

    /// Project two independently labelled operators on the new
    /// chart. Both fault budgets produce the same hull, so a crossed budget
    /// cannot hide behind unequal numbers. The caller sees the actual
    /// support separately from the historical result.
    /// # Errors
    /// Preserve setup errors separately from the attempted comparison.
    /// # Panics
    /// Check the equal-hull premise for every trial.
    fn successor(
        prior: &FixtureSettledPrediction,
        [configuration, clock, mapping]: [u64; 3],
        pair: [RefreshSeries; 2],
        at: u64,
        closing: u64,
        budget: FixtureOperatorFaultBudget,
    ) -> TestResult<(
        FixtureOperatorSupport,
        Result<FixtureSettledDifference, CombineError>,
    )> {
        super::super::with_chart_views(
            &pair,
            [label(configuration)?, label(clock)?, label(mapping)?],
            MonotonicNs::new(at),
            2,
            1.0,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             _: &[FixturePrincipalStratum]|
             -> TestResult<(
                FixtureOperatorSupport,
                Result<FixtureSettledDifference, CombineError>,
            )> {
                let prepared: Result<time_core::FixturePendingSettledDifference<'_>, CombineError> =
                    prior.prepare_difference(agreement);
                let current: FixtureOperatorSupport = agreement.operator_support(budget)?;
                assert!(current.bounds_q33().is_some());
                assert_eq!(
                    current.bounds_q33(),
                    agreement.operator_support(NoFaults)?.bounds_q33()
                );
                let result: Result<FixtureSettledDifference, CombineError> = match prepared {
                    Ok(value) => value.close(current, MonotonicNs::new(closing)),
                    Err(reason) => Err(reason),
                };
                Ok((current, result))
            },
        )
    }

    /// Use a coherent whole replacement configuration, then move just the
    /// second source's first midpoint backwards half a nanosecond. Both
    /// changes preserve a valid fresh agreement and trailing receive times.
    /// # Errors
    /// Propagate setup or delivery failure before checking either refusal.
    /// # Panics
    /// Accept equality at acknowledgement, reject both foreign histories.
    #[test]
    fn checks_original_successor_chart_and_first_midpoint() -> TestResult {
        let at: u64 = 12 * SECOND_NS;
        let prior: FixtureSettledPrediction = predict_delivered(
            false,
            false,
            frequency_profile(2.0, 12.0, 10 * SECOND_NS)?,
            9 * SECOND_NS,
            at,
        )??;
        let healthy: [RefreshSeries; 2] = fresh_pair(9);
        let mut early: [RefreshSeries; 2] = healthy;
        early[1].half_early = true;
        let chart: [u64; 3] = [1, 9, 11];
        let (_, result): (
            FixtureOperatorSupport,
            Result<FixtureSettledDifference, CombineError>,
        ) = successor(&prior, chart, healthy, at, at, NoFaults)?;
        assert_eq!(result?.projected_at(), MonotonicNs::new(at));
        let foreign: Option<CombineError> =
            successor(&prior, [2, 9, 11], healthy, at, at, NoFaults)?
                .1
                .err();
        let stale: Option<CombineError> =
            successor(&prior, chart, early, at, at, NoFaults)?.1.err();
        assert_eq!(
            (foreign, stale),
            (
                Some(CombineError::Frequency(
                    FixtureFrequencyError::ClockContextMismatch
                )),
                Some(CombineError::Frequency(
                    FixtureFrequencyError::QueryBeforeReference
                )),
            )
        );
        Ok(())
    }

    /// Translate C27's prune by nine seconds. The first midpoint precedes
    /// acknowledgement by one tick, but the receive is exactly current.
    /// The twelfth input uses that row and discards it. Only the thirteenth
    /// may clear the refusal, despite identical final query and chart.
    /// # Errors
    /// Return acquisition, fitting and comparison errors independently.
    /// # Panics
    /// Check both the numerical population and the actual eligibility change.
    #[test]
    fn checks_midpoint_until_its_last_contribution() -> TestResult {
        use time_core::{
            ConfiguredQuorum, DeclaredObservationContext, DeclaredOperator, ExactObservationRow,
            FixtureConditionedSource, FixtureConditionedView, FixtureProjectionTerms,
            FixtureRootDistanceLimit,
        };
        let start: u64 = 9 * SECOND_NS;
        let at: MonotonicNs = MonotonicNs::new(21 * SECOND_NS + 1);
        let prior: FixtureSettledPrediction = predict_delivered(
            false,
            false,
            frequency_profile(2.0, 24.0, 20 * SECOND_NS)?,
            start + 1,
            at.nanoseconds(),
        )??;
        let make = |id: u64| -> TestResult<FixtureConditionedSource> {
            Ok(FixtureConditionedSource::new(
                DeclaredObservationContext::new(
                    label(id)?,
                    label(1)?,
                    label(3)?,
                    label(9)?,
                    label(11)?,
                    label(1)?,
                ),
                3,
            )?)
        };
        let mut sources: Box<[FixtureConditionedSource]> =
            vec![make(1)?, make(2)?].into_boxed_slice();
        let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(1.0 / 16.0, 0.0, 0.0)?;
        let input: Vec<ExactObservationRow> =
            super::super::append_trajectory(&[0, 0, 35, 49, 42, 43, 25, 16, 9, 4, 1, 0, 0])?;
        let mut inspected: usize = 0;
        for row in input {
            let time: u64 = start + row.reference_whole_ns();
            let receive: MonotonicNs = MonotonicNs::new(time + 1);
            for source in &mut sources {
                let shifted: ExactObservationRow = ExactObservationRow::new(
                    source.history().context(),
                    row.observation_key(),
                    time,
                    false,
                    row.corrected_phase_numerator(),
                    1.0,
                )?;
                source.append(shifted, 0.25, receive, at, receive, terms)?;
            }
            let key: u64 = row.observation_key().get();
            if key < 12 {
                continue;
            }
            // C27 predicts both the previous input and next decision independently.
            let (original, decision): (u64, u64) = match key {
                12 => (1, 5),
                13 => (5, 6),
                _ => return Err("unexpected prune step".into()),
            };
            let mut views: Vec<FixtureConditionedView<'_>> = Vec::new();
            for source in &sources {
                let retained: &[ExactObservationRow] = source.history().decision_rows();
                assert_eq!(
                    retained.first().ok_or("empty decision")?.observation_key(),
                    label(decision)?
                );
                let newest: &ExactObservationRow = retained.last().ok_or("missing newest")?;
                let operator: DeclaredOperator =
                    DeclaredOperator::new(newest.context().logical_source());
                let view: FixtureConditionedView<'_> = source
                    .project_latest(newest, at, horizon(2 * SECOND_NS)?)?
                    .for_operator(operator);
                assert_eq!(
                    view.contributors().first().ok_or("empty input")?.key(),
                    label(original)?
                );
                views.push(view);
            }
            let agreement: FixtureConditionedAgreement<'_, '_> = FixtureRootDistanceLimit::new(
                1.0,
            )?
            .compare(&views, at, ConfiguredQuorum::new(2)?)?;
            let current: FixtureOperatorSupport = agreement.operator_support(NoFaults)?;
            assert!(current.bounds_q33().is_some());
            let result: Result<FixtureSettledDifference, CombineError> =
                match prior.prepare_difference(&agreement) {
                    Ok(pending) => pending.close(current, at),
                    Err(reason) => Err(reason),
                };
            if key == 12 {
                assert_eq!(
                    result,
                    Err(CombineError::Frequency(
                        FixtureFrequencyError::QueryBeforeReference
                    ))
                );
            } else {
                assert_eq!(result?.projected_at(), at);
            }
            inspected += 1;
        }
        assert_eq!(inspected, 2);
        Ok(())
    }

    /// Apply the confirmed movement after the fourth renewal. Return the
    /// last forecast separately from the feedback to check provenance.
    /// # Errors
    /// Propagate a missing closing forecast or failed movement.
    /// # Panics
    /// Detect a stale model, missing issue or lost replacement.
    fn settle_last(
        chart: &FixtureAffineChart,
        loan: FixtureTerminalReference<'_, '_>,
    ) -> TestResult<FixtureConditionedForecast> {
        let closed: FixtureConditionedForecast = loan
            .frequency()
            .and_then(FixtureConditionedFrequency::closing_forecast)
            .ok_or("model")?;
        assert_eq!(closed.principal_position(), 3);
        let (mut owner, admitted): (
            FixturePhasePlanOwner<'_, '_>,
            FixturePhaseReferenceAdmission,
        ) = receive(chart, loan, 1.0 / 16.0)?;
        assert!(
            matches!(admitted, FixturePhaseReferenceAdmission::Accepted { emitted_round } if emitted_round.get() == 5)
        );
        assert_eq!(
            owner.issue(owner.current_time(), Deny)?.ordinal(),
            label(17)?
        );
        let retired: time_core::FixturePhaseRetirement<'_> =
            settle_issued(owner, 11 * SECOND_NS, true, 3.0 / 4096.0, 12 * SECOND_NS)?;
        assert!(retired.replacement().is_ok());
        Ok(closed)
    }

    /// Settle the principal from an ordered four-operator pass. The
    /// first operator's middle row expires exactly at the old close.
    /// # Errors
    /// Preserve catalogue, learning, issuance and settlement failures.
    /// # Panics
    /// Require four working groups, the original last principal and a
    /// confirmed model from the final renewal.
    fn settled_quartet(
        demand: Demand,
    ) -> TestResult<(FixtureConditionedForecast, FixtureSettledPrediction)> {
        use super::{FixtureCatalogueReference, with_refresh_views};
        let chart: FixtureAffineChart = reference_chart(28 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
        let mut rows: [RefreshSeries; 4] = [1, 2, 3, 4].map(|id: u64| -> RefreshSeries {
            RefreshSeries {
                center: DENOMINATOR / 128,
                ..RefreshSeries::initial(id, if id == 4 { 1.0 / 32.0 } else { 3.0 / 4.0 })
            }
        });
        let mut staged: FixtureCatalogueReference<'_> = with_refresh_views(
            &rows,
            3,
            demand.quorum,
            demand.ceiling,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<FixtureCatalogueReference<'_>> {
                let settings: super::CombineSettings = reference_settings()?
                    .with_frequency_profile(frequency_profile(2.0, 12.0, 10 * SECOND_NS)?);
                let seed: time_core::FixturePendingReference<'_, '_> =
                    time_core::FixtureReferenceInputState::new(&chart)
                        .prepare_catalogue(&chart, agreement, settings, strata, &[None; 4])?;
                Ok(seed.close(MonotonicNs::new(3 * SECOND_NS))?)
            },
        )?;
        rows[0].middle_end = 11;
        for (index, start) in [3, 5, 7].into_iter().enumerate() {
            rows[index].generation = 2;
            rows[index].start = start;
            staged = catalogue_stage(&chart, Some(staged), &rows, start + 2, demand)?;
        }
        rows[3].generation = 2;
        rows[3].start = 9;
        let (closed, feedback): (
            TestResult<FixtureConditionedForecast>,
            FixtureTerminalFeedback,
        ) = with_refresh_views(
            &rows,
            11,
            demand.quorum,
            demand.ceiling,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<(
                TestResult<FixtureConditionedForecast>,
                FixtureTerminalFeedback,
            )> {
                assert_eq!(agreement.threshold().working(), 4);
                assert_eq!(agreement.threshold().required(), 3);
                let last: time_core::FixturePendingReference<'_, '_> =
                    staged.advance(&chart, agreement, strata)?;
                let settle = |loan: FixtureTerminalReference<'_, '_>| -> TestResult<FixtureConditionedForecast> {
                    settle_last(&chart, loan)
                };
                Ok(last.finish(MonotonicNs::new(11 * SECOND_NS), settle)?)
            },
        )?;
        let FixtureTerminalFeedback::Settled {
            prediction: Some(prediction),
            ordinal,
            observed_at,
            ..
        } = feedback
        else {
            return Err("missing prediction".into());
        };
        assert_eq!(ordinal, label(17)?);
        assert_eq!(observed_at, MonotonicNs::new(12 * SECOND_NS));
        Ok((closed?, prediction?))
    }

    /// Keep the first declared position unavailable. Its absence lowers
    /// W from four to three and the majority from three to two. Changing
    /// the configured minimum or distance bound is a separate decision.
    /// # Errors
    /// Propagate acquisition and comparison failures independently.
    /// # Panics
    /// Require an actual difference only under the original checked inputs.
    fn check_working_change() -> TestResult {
        use time_core::{DeclaredObservationContext, DeclaredOperator, FixtureSeriesDeclaration};
        let original: Demand = Demand {
            quorum: 2,
            ceiling: 1.0,
        };
        let (closed, prior): (FixtureConditionedForecast, FixtureSettledPrediction) =
            settled_quartet(original)?;
        assert!(prior.follows(&closed));
        let rows: [RefreshSeries; 3] = [2, 3, 4].map(|id: u64| -> RefreshSeries {
            RefreshSeries {
                start: 12,
                generation: 3,
                ..RefreshSeries::initial(id, 1.0 / 16.0)
            }
        });
        let at: MonotonicNs = MonotonicNs::new(14 * SECOND_NS);
        let first: FixtureSeriesDeclaration = FixtureSeriesDeclaration::new(
            DeclaredObservationContext::new(
                label(1)?,
                label(1)?,
                label(3)?,
                label(9)?,
                label(11)?,
                label(1)?,
            ),
            DeclaredOperator::new(label(1)?),
            horizon(12 * SECOND_NS)?,
            at,
        );
        let compare = |previous: &FixtureSettledPrediction|
         -> TestResult<Result<FixtureSettledDifference, CombineError>> {
            let assess = |agreement: &FixtureConditionedAgreement<'_, '_>, strata: &[FixturePrincipalStratum]|
             -> TestResult<Result<FixtureSettledDifference, CombineError>> {
                assert_eq!(agreement.threshold().configured(), 2);
                assert_eq!(agreement.threshold().working(), 3);
                assert_eq!(agreement.threshold().required(), 2);
                let comparison: Result<time_core::FixturePendingSettledDifference<'_>, CombineError> =
                    previous.prepare_difference(agreement);
                // Require an independent fresh result even if the old comparison failed.
                let scores: time_core::FixtureConditionedRefresh = agreement.begin_catalogue_refresh(
                    reference_settings()?, strata, &[Some(first), None, None, None])?;
                scores.check_frequency_at_close(at)?;
                let support: FixtureOperatorSupport = scores.observation().estimate()
                    .and_then(FixtureConditionedCombination::operator_support).ok_or("fresh support")?;
                assert_eq!(support.working(), 3);
                Ok(match comparison {
                    Ok(pending) => pending.close(support, at),
                    Err(reason) => Err(reason),
                })
            };
            super::super::with_chart_views(&rows, [label(1)?, label(9)?, label(11)?], at, 2, 1.0, assess)
        };
        let difference: FixtureSettledDifference = compare(&prior)??;
        assert_eq!(difference.ordinal(), label(17)?);
        assert_eq!(difference.prior_round(), label(5)?);
        assert_eq!(difference.projected_at(), at);
        assert_eq!(difference.evidence_age(), horizon(3 * SECOND_NS)?);
        for changed in [
            Demand {
                quorum: 1,
                ..original
            },
            Demand {
                ceiling: original.ceiling.next_down(),
                ..original
            },
            Demand {
                ceiling: original.ceiling.next_up(),
                ..original
            },
        ] {
            let (other, prediction): (FixtureConditionedForecast, FixtureSettledPrediction) =
                settled_quartet(changed)?;
            assert_eq!(
                other.anchor_phase_seconds().to_bits(),
                closed.anchor_phase_seconds().to_bits()
            );
            assert_eq!(
                other.mean_seconds_per_second().to_bits(),
                closed.mean_seconds_per_second().to_bits()
            );
            assert_eq!(
                compare(&prediction)?,
                Err(CombineError::IncompatibleSupport),
                "{changed:?}"
            );
            assert!(!prediction.follows(&closed));
            assert!(!prior.follows(&other));
            assert!(prediction.follows(&other));
        }
        assert_eq!(compare(&prior)??, difference);
        Ok(())
    }

    /// Compare close neighbors and a wrong premise against one actual receipt.
    /// # Errors
    /// Preserve delivery, new source and comparison failure.
    /// # Panics
    /// Require prior age, original displacement, signed movement and growth
    /// from the learned epoch, independently of when the new inputs close.
    #[test]
    fn compares_settled_support_before_learning() -> TestResult {
        check_working_change()?;
        let at: u64 = 12 * SECOND_NS;
        let prior: FixtureSettledPrediction = predict_delivered(
            false,
            false,
            frequency_profile(2.0, 12.0, 10 * SECOND_NS)?,
            CLOSE + 3 * SECOND_NS / 128,
            at + SECOND_NS,
        )??;
        let (support, result): (
            FixtureOperatorSupport,
            Result<FixtureSettledDifference, CombineError>,
        ) = successor(&prior, [1, 9, 11], fresh_pair(9), at, at, NoFaults)?;
        let value: FixtureSettledDifference = result?;
        assert_eq!(value.ordinal(), label(17)?);
        assert_eq!(value.prior_round(), label(3)?);
        assert_eq!(value.projected_at(), MonotonicNs::new(at));
        assert_eq!(value.evidence_age(), horizon(7 * SECOND_NS)?);
        assert_eq!(
            successor(
                &prior,
                [1, 9, 11],
                fresh_pair(9),
                at,
                at + SECOND_NS,
                NoFaults
            )?
            .1?,
            value
        );

        // Phase 9/1024 - 3/524288 + 5*(3/2048). The old raw principal
        // projects to 8/1024 with radius 1/32. For five elapsed seconds
        // growth is 5*(9/8 + (1 + sqrt(3))/2048), rounded up in Q33.
        let center: i128 = (33 << 22) - (3 << 14);
        let displacement: i128 = 33 << 23;
        let scale: i128 = 5 << 22;
        let growth: i128 = (45_i128 << 30) + scale + (3 * scale * scale).isqrt() + 1;
        let radius: i128 = displacement + growth;
        let (low, high): (i64, i64) = support.bounds_q33().ok_or("current hull")?;
        // The new pulse has zero slope but a nonzero enclosure at one
        // second. At these lattice points the old support, learned phase
        // and projected phase each contribute one further outward tick.
        let fresh_radius: i64 = (1 << 29) + 1;
        assert_eq!((low, high), (-fresh_radius, fresh_radius));
        assert_eq!(
            value.bounds_q33(),
            (
                i128::from(low) - center - radius - 3,
                i128::from(high) - center + radius + 3
            )
        );
        assert_eq!(
            successor(&prior, [1, 9, 11], fresh_pair(9), at, at, OneFault)?.1,
            Err(CombineError::IncompatibleSupport)
        );
        for chart in [[1, 9, 1], [1, 1, 11]] {
            assert_eq!(
                successor(&prior, chart, fresh_pair(9), at, at, NoFaults)?.1,
                Err(CombineError::Frequency(
                    FixtureFrequencyError::ClockContextMismatch
                ))
            );
        }
        assert_eq!(
            successor(&prior, [1, 9, 11], fresh_pair(8), at, at, NoFaults)?.1,
            Err(CombineError::Frequency(
                FixtureFrequencyError::QueryBeforeReference
            ))
        );
        assert_eq!(
            successor(&prior, [1, 9, 11], fresh_pair(9), at, at - 1, NoFaults)?.1,
            Err(CombineError::Closing(
                time_core::FixtureConditionedError::Chronology
            ))
        );
        Ok(())
    }

    /// Keep the seed when the final skew was refused. Its earlier receive
    /// sets the boundary for comparison, even with newer operator evidence.
    /// # Errors
    /// Propagate acquisition, delivery or comparison failure.
    /// # Panics
    /// Verify signed displacement, drift and expiry from round one alone.
    #[test]
    fn compares_retained_seed_after_delivery() -> TestResult {
        let at: u64 = 12 * SECOND_NS;
        let end: u64 = at + SECOND_NS;
        let prior: FixtureSettledPrediction = predict_delivered(
            false,
            true,
            frequency_profile(7.0 / 8.0, 12.0, 10 * SECOND_NS)?,
            CLOSE + 3 * SECOND_NS / 128,
            end,
        )??;
        let compare = |close: u64| -> TestResult<Result<FixtureSettledDifference, CombineError>> {
            Ok(successor(&prior, [1, 9, 11], fresh_pair(9), at, close, NoFaults)?.1)
        };
        let value: FixtureSettledDifference = compare(at)??;
        assert_eq!(value.prior_round(), label(1)?);
        assert_eq!(value.evidence_age(), horizon(9 * SECOND_NS)?);
        // Seed B has phase and slope -1/1024, support half-width 5/8
        // and zero initial extrapolation. Delivery shifts by 3/524288.
        // Growth is 9*(1/8+1/sqrt(2)). Round the irrational term up.
        let phase: i128 = -(10 << 23) - (3 << 14);
        let displacement: i128 = (5 << 30) + (1 << 23) + 1;
        let growth: i128 = (9 << 30) + (81_i128 << 65).isqrt() + 1;
        let radius: i128 = (1 << 29) + 1 + displacement + growth + 1;
        assert_eq!(value.bounds_q33(), (-phase - radius, -phase + radius));
        assert_eq!(compare(end - 1)??, value);
        assert_eq!(
            compare(end)?,
            Err(CombineError::Frequency(FixtureFrequencyError::Expired))
        );
        Ok(())
    }

    /// Test the original exclusive age and growth limits separately from
    /// the inclusive composed domain. Neither starts anew at settlement.
    /// # Errors
    /// Propagate any failed fixture setup or unexpected healthy refusal.
    /// # Panics
    /// Reject expiry at either check, including exactly at the growth cap.
    #[test]
    fn rechecks_settled_prediction_at_close() -> TestResult {
        let receipt: u64 = CLOSE + 3 * SECOND_NS / 128;
        let edge: u64 = 12 * SECOND_NS;
        let delivered = |age: u64, cap: f64, end: u64| -> TestResult<FixtureSettledPrediction> {
            Ok(predict_delivered(
                false,
                false,
                frequency_profile(2.0, cap, age)?,
                receipt,
                end,
            )??)
        };
        let compare = |prior: &FixtureSettledPrediction,
                       projection: u64,
                       close: u64|
         -> TestResult<Result<FixtureSettledDifference, CombineError>> {
            Ok(successor(
                prior,
                [1, 9, 11],
                fresh_pair(9),
                projection,
                close,
                NoFaults,
            )?
            .1)
        };
        let age: u64 = 7 * SECOND_NS;
        let aged: FixtureSettledPrediction = delivered(age, 12.0, edge + 1)?;
        let fresh: FixtureSettledPrediction = delivered(age + 1, 12.0, edge + 1)?;
        assert_eq!(
            aged.nominal_phase_seconds().to_bits(),
            fresh.nominal_phase_seconds().to_bits()
        );
        let still_valid: FixtureSettledDifference = compare(&fresh, edge, edge)??;
        assert_eq!(still_valid.evidence_age(), horizon(age)?);
        let inside: FixtureSettledDifference = compare(&aged, edge - 1, edge - 1)??;
        assert_eq!(inside.evidence_age(), horizon(age - 1)?);
        let cap: f64 = predict_delivered(
            false,
            false,
            frequency_profile(2.0, 12.0, age + 1)?,
            edge,
            edge,
        )??
        .added_growth_upper_seconds();
        assert!((5.63..5.64).contains(&cap));
        let open: FixtureSettledPrediction = delivered(age + 1, cap.next_up(), edge)?;
        assert_eq!(compare(&open, edge, edge)??, still_valid);
        for prior in [aged, delivered(age + 1, cap, edge + 1)?] {
            for at in [edge - 1, edge] {
                assert_eq!(
                    compare(&prior, at, edge)?,
                    Err(CombineError::Frequency(FixtureFrequencyError::Expired))
                );
            }
        }
        let limited: FixtureSettledPrediction = delivered(age + 1, 12.0, edge)?;
        assert_eq!(compare(&limited, edge, edge)??, still_valid);
        for at in [edge, edge + 1] {
            assert_eq!(
                compare(&limited, at, edge + 1)?,
                Err(CombineError::Frequency(
                    FixtureFrequencyError::QueryOutsideDomain
                ))
            );
        }
        Ok(())
    }

    /// # Errors
    /// All deliveries must still settle at each prediction boundary.
    /// # Panics
    /// Accept the last in-domain instant and reject age or growth equality.
    #[test]
    fn limits_prediction_at_receipt() -> TestResult {
        let at: u64 = 11 * SECOND_NS;
        let aged: time_core::FixtureFrequencyProfile = frequency_profile(2.0, 12.0, 6 * SECOND_NS)?;
        let last: FixtureSettledPrediction =
            predict_delivered(false, false, aged, at - 1, at - 1)??;
        assert_eq!(last.evidence_age().nanoseconds(), 6 * SECOND_NS - 1);
        for receipt in [at, at + 1] {
            assert_eq!(
                predict_delivered(false, false, aged, receipt, receipt)?,
                Err(FixtureFrequencyError::Expired)
            );
        }
        assert_eq!(
            predict_delivered(false, false, aged, at - 1, at - 2)?,
            Err(FixtureFrequencyError::QueryOutsideDomain)
        );

        // At the phase deadline the model can still support a historical
        // point. It keeps its original nineteen-second age and grants no resumption.
        let deadline: u64 = 24 * SECOND_NS;
        let still_supported: FixtureSettledPrediction = predict_delivered(
            false,
            false,
            frequency_profile(2.0, 24.0, 20 * SECOND_NS)?,
            deadline,
            deadline,
        )??;
        check_mean(
            still_supported.nominal_phase_seconds(),
            still_supported.phase_roundoff_seconds(),
            [17_661.0 / 524_288.0; 2],
            16.0 * f64::EPSILON,
        );
        assert_eq!(still_supported.evidence_age(), horizon(19 * SECOND_NS)?);
        let late: u64 = 13 * SECOND_NS;
        let bounded =
            |cap: f64| -> TestResult<Result<FixtureSettledPrediction, FixtureFrequencyError>> {
                predict_delivered(
                    false,
                    false,
                    frequency_profile(2.0, cap, 12 * SECOND_NS)?,
                    late,
                    late,
                )
            };
        let growth: f64 = bounded(12.0)??.added_growth_upper_seconds();
        assert!((6.75..6.76).contains(&growth));
        for cap in [growth.next_down(), growth] {
            assert_eq!(bounded(cap)?, Err(FixtureFrequencyError::Expired));
        }
        assert_eq!(
            bounded(growth.next_up())??
                .added_growth_upper_seconds()
                .to_bits(),
            growth.to_bits()
        );
        Ok(())
    }

    const ACTIVE: u64 = 101 * SECOND_NS;
    const CLOSE: u64 = 8 * SECOND_NS;

    /// Configured comparison inputs. Both quorum settings below need two
    /// votes, and both neighboring ceilings admit every measured source.
    #[derive(Clone, Copy, Debug)]
    struct Demand {
        /// Saved quorum before calculating the working majority.
        quorum: u8,
        /// Inclusive maximum per-source root distance in seconds.
        ceiling: f64,
    }

    /// Close the actual two-position controller with a delayed receipt.
    /// The callback can reserve its own transfer, never supply one.
    /// # Errors
    /// Preserve the exact issuance or synchronous closing failure.
    /// # Panics
    /// Require explicit operation 17 and the charged origin under its real loan.
    fn escrow(receipt: u64, original: Demand) -> TestResult<time_core::FixtureCatalogueHandoff> {
        use super::{FixtureCatalogueReference, with_refresh_views};
        let chart: FixtureAffineChart = reference_chart(28 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
        let a: RefreshSeries = RefreshSeries::initial(1, 21.0 / 32.0);
        let b: RefreshSeries = RefreshSeries::initial(2, 5.0 / 8.0);
        let half: bool = false;
        let next: RefreshSeries = RefreshSeries {
            start: 3,
            generation: 2,
            distance: 1.0 / 32.0,
            increment: DENOMINATOR / 512,
            terminal_half: half,
            middle_end: 8,
            ..a
        };
        let last: RefreshSeries = RefreshSeries {
            start: 5,
            generation: 2,
            ..b
        };
        let seed: FixtureCatalogueReference<'_> =
            catalogue_stage(&chart, None, &[a, b], 3, original)?;
        super::check_seed(&seed)?;
        let retained: FixtureCatalogueReference<'_> =
            catalogue_stage(&chart, Some(seed), &[next, b], 5, original)?;
        super::check_pending(&retained);
        with_refresh_views(
            &[next, last],
            7,
            original.quorum,
            original.ceiling,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<time_core::FixtureCatalogueHandoff> {
                let pending: time_core::FixturePendingReference<'_, '_> =
                    retained.advance(&chart, agreement, strata)?;

                let result: std::cell::OnceCell<TestResult> = std::cell::OnceCell::new();
                let (feedback, handback): (
                    FixtureTerminalFeedback,
                    Option<time_core::FixtureCatalogueHandoff>,
                ) = pending.finish_with_handoff(
                    MonotonicNs::new(CLOSE),
                    |loan: FixtureTerminalReference<'_, '_>| -> () {
                        let reserve = || -> TestResult {
                            let last: time_core::FixturePhaseRetirement<'_> =
                                deliver(&chart, loan, false, false, 3.0 / 4096.0, receipt)?;
                            last.reserve_catalogue_handoff()?;
                            Ok(())
                        };
                        assert!(result.set(reserve()).is_ok());
                    },
                )?;
                result.into_inner().ok_or("missing delivery")??;
                assert!(
                    matches!(feedback,FixtureTerminalFeedback::Settled{ordinal,replacement:Some(labels),..}
                    if ordinal.get()==17 && Some(labels)==delivered_frames().ok())
                );
                handback.ok_or_else(|| "missing charged sequence".into())
            },
        )
    }

    /// Stage a seed or a renewal on its own source frame and fixed demand.
    /// # Errors
    /// Return mapping, agreement and terminal admission failures.
    fn catalogue_stage<'chart, const N: usize>(
        chart: &'chart FixtureAffineChart,
        retained: Option<super::FixtureCatalogueReference<'chart>>,
        rows: &[RefreshSeries; N],
        at: u64,
        demand: Demand,
    ) -> TestResult<super::FixtureCatalogueReference<'chart>> {
        let frames: FixtureChartFrames = chart.frames();
        let projected: MonotonicNs = MonotonicNs::new(at * SECOND_NS);
        super::super::with_chart_views(
            rows,
            [label(1)?, frames.source_frame(), frames.source_generation()],
            projected,
            demand.quorum,
            demand.ceiling,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<super::FixtureCatalogueReference<'chart>> {
                let pending: time_core::FixturePendingReference<'_, 'chart> = match retained {
                    Some(prior) => prior.advance(chart, agreement, strata)?,
                    None => time_core::FixtureReferenceInputState::new(chart).prepare_catalogue(
                        chart,
                        agreement,
                        reference_settings()?,
                        strata,
                        &[None; N],
                    )?,
                };
                Ok(pending.close(projected)?)
            },
        )
    }

    /// Declare an unmeasured turn on the chart used by the real seed.
    /// # Errors
    /// Refuse zero labels and an invalid horizon.
    fn withheld(
        id: u64,
        generation: u64,
        group: u64,
        end: u64,
    ) -> TestResult<time_core::FixtureSeriesDeclaration> {
        use time_core::{DeclaredObservationContext, DeclaredOperator, FixtureSeriesDeclaration};
        Ok(FixtureSeriesDeclaration::new(
            DeclaredObservationContext::new(
                label(id)?,
                label(1)?,
                label(generation)?,
                label(1)?,
                label(1)?,
                label(1)?,
            ),
            DeclaredOperator::new(label(group)?),
            horizon(12 * SECOND_NS)?,
            MonotonicNs::new(end),
        ))
    }

    /// Withholding C must not erase the pending observations from A and
    /// B. The tie goes to A. Its original receive was three seconds ago.
    /// # Errors
    /// Preserve every setup, stage and closing error.
    /// # Panics
    /// Detect a compacted position, missing credit or reset receive time.
    fn check_pending_survivor(
        chart: &FixtureAffineChart,
        demand: Demand,
        &[a, b, c]: &[RefreshSeries; 3],
    ) -> TestResult {
        use super::FixtureCatalogueReference;
        let fresh: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 3,
            ..a
        };
        let other: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 5,
            ..b
        };
        let seed: FixtureCatalogueReference<'_> =
            catalogue_stage(chart, None, &[a, b, c], 3, demand)?;
        let one: FixtureCatalogueReference<'_> =
            catalogue_stage(chart, Some(seed), &[fresh, b, c], 5, demand)?;
        let two: FixtureCatalogueReference<'_> =
            catalogue_stage(chart, Some(one), &[fresh, other, c], 7, demand)?;
        assert_eq!(two.observation().principal_position(), Some(2));
        assert!(two.emission().is_none());
        let renewed: FixtureCatalogueReference<'_> = super::with_refresh_views(
            &[fresh, other],
            8,
            2,
            1.0,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<FixtureCatalogueReference<'_>> {
                let through: u64 = 8 * SECOND_NS;
                Ok(two
                    .advance_unmeasured(
                        chart,
                        agreement,
                        strata,
                        withheld(3, 2, 3, through)?,
                        MonotonicNs::new(7 * SECOND_NS),
                    )?
                    .close_for_renewal(MonotonicNs::new(through))?)
            },
        )?;
        assert_eq!(renewed.observation().updated_position(), Some(2));
        assert_eq!(renewed.observation().principal_position(), Some(0));
        let earned: &FixtureConditionedEmission =
            renewed.emission().ok_or("missing pending survivor")?;
        assert_eq!(earned.emitted_round().get(), 4);
        assert_eq!(earned.received_at().nanoseconds(), 5 * SECOND_NS);
        assert_eq!(earned.evidence_age(), horizon(3 * SECOND_NS)?);
        Ok(())
    }

    /// Stage the loss of the original principal on its turn. A has no
    /// pending replacement at the first turn. On the last turn A and B
    /// have each earned one pending observation, both still unconsumed.
    /// # Errors
    /// Preserve setup errors and distinguish staging from a refused close.
    /// # Panics
    /// Detect a hidden vote, crossed label or relabelled receipt time.
    pub(super) fn check_withheld_renewal() -> TestResult {
        use super::{FixtureCatalogueReference, FixturePrincipalOutcomeKind};
        use time_core::FixtureSeriesDeclaration;
        const DEMAND: Demand = Demand {
            quorum: 2,
            ceiling: 1.0,
        };
        let chart: FixtureAffineChart = reference_chart(14 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
        let a: RefreshSeries = RefreshSeries::initial(1, 0.75);
        let b: RefreshSeries = RefreshSeries::initial(2, 0.75);
        let c: RefreshSeries = RefreshSeries::initial(3, 0.5);
        let floor: u64 = 3 * SECOND_NS;
        let at: u64 = 4 * SECOND_NS;
        let first = |declaration: FixtureSeriesDeclaration,
                     sent: u64,
                     close: u64|
         -> TestResult<Result<FixtureCatalogueReference<'_>, CombineError>> {
            let principal: RefreshSeries = RefreshSeries {
                distance: 0.25,
                ..a
            };
            let seed: FixtureCatalogueReference<'_> =
                catalogue_stage(&chart, None, &[principal, b, c], 3, DEMAND)?;
            assert_eq!(seed.observation().principal_position(), Some(0));
            super::with_refresh_views(&[b, c], 4, 2, 1.0,
                |agreement: &FixtureConditionedAgreement<'_, '_>, strata: &[FixturePrincipalStratum]|
                 -> TestResult<Result<FixtureCatalogueReference<'_>, CombineError>> {
                    match seed.advance_unmeasured(&chart, agreement, strata, declaration, MonotonicNs::new(sent)) {
                        Ok(pending) => Ok(pending.close(MonotonicNs::new(close))),
                        Err(error) => Ok(Err(error)),
                    }
                })
        };
        let next: FixtureSeriesDeclaration = withheld(1, 2, 1, at)?;
        for sent in [floor, at] {
            let held: FixtureCatalogueReference<'_> = first(next, sent, at)??;
            assert_eq!(held.observation().updated_position(), Some(0));
            assert_eq!(
                held.observation().kind(),
                FixturePrincipalOutcomeKind::WaitingForUpdate
            );
            assert!(held.emission().is_none() && held.estimate().is_none());
        }
        for (declaration, sent) in [
            (next, floor - 1),
            (next, at + 1),
            (withheld(1, 2, 1, at - 1)?, floor),
            (withheld(1, 1, 1, at)?, floor),
            (withheld(1, 2, 2, at)?, floor),
            (withheld(2, 2, 1, at)?, floor),
        ] {
            assert_eq!(
                first(declaration, sent, at)?.err(),
                Some(CombineError::Renewal { index: 0 })
            );
        }
        assert_eq!(
            first(next, floor, at + 1)?.err(),
            Some(CombineError::Catalogue)
        );

        check_pending_survivor(&chart, DEMAND, &[a, b, c])
    }

    /// Vary only the seed of the successor's selection scores. Both
    /// positions are replaced before the terminal reference is presented.
    #[derive(Clone, Copy, Debug)]
    enum Opening {
        /// Original 1–3 s measurements followed by new 9–13 s observations.
        Historical,
        /// Both measurements start at 9 s.
        Fresh,
        /// The first position starts half a tick before 9 s.
        EarlyFirst,
        /// Only the second position starts half a tick before 9 s.
        EarlySecond,
    }

    impl Opening {
        /// Build both inputs on the same validity interval. Shift only the
        /// specified original midpoint, leaving the receive times unchanged.
        fn seeds(self, start: u64, close: u64) -> [RefreshSeries; 2] {
            let initial: RefreshSeries = RefreshSeries {
                start,
                outer_end: close,
                half_early: matches!(self, Opening::EarlyFirst),
                ..RefreshSeries::initial(1, 21.0 / 32.0)
            };
            let other: RefreshSeries = RefreshSeries {
                start,
                outer_end: close,
                half_early: matches!(self, Opening::EarlySecond),
                ..RefreshSeries::initial(2, 5.0 / 8.0)
            };
            [initial, other]
        }
    }

    /// Present a complete renewed reference, including the original seed.
    /// # Errors
    /// Preserve the new chart, loan and deployment refusals separately.
    /// # Panics
    /// Only the estimate from the new system may mature into ordinal 18.
    fn renew_catalogue(
        receipt: u64,
        frame: u64,
        original: Demand,
        demand: Demand,
        opening: Opening,
    ) -> TestResult<Result<(), FixturePhaseError>> {
        use super::FixtureCatalogueReference;
        let saved: time_core::FixtureCatalogueHandoff = escrow(receipt, original)?;
        let frames: FixtureChartFrames =
            FixtureChartFrames::new(label(frame)?, label(11)?, label(13)?, label(19)?)?;
        let shape: FixtureAffineChart = reference_chart(28 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
        let chart: FixtureAffineChart = FixtureAffineChart::new(frames, shape.domain(), 0.0, 0.0)?;
        let association: FixtureFrequencyClockAssociation = FixtureFrequencyClockAssociation::new(
            label(frame)?,
            label(11)?,
            label(101)?,
            label(107)?,
        );
        let (start, renewal, close): (u64, u64, u64) = match opening {
            Opening::Historical => (1, 9, 14),
            Opening::Fresh | Opening::EarlyFirst | Opening::EarlySecond => (9, 11, 16),
        };
        let [initial, other]: [RefreshSeries; 2] = opening.seeds(start, close);
        let principal: RefreshSeries = RefreshSeries {
            start: renewal,
            half_early: false,
            generation: 2,
            increment: DENOMINATOR / 512,
            distance: 1.0 / 32.0,
            ..initial
        };
        let update: RefreshSeries = RefreshSeries {
            start: renewal + 2,
            half_early: false,
            generation: 2,
            ..other
        };
        let first: FixtureCatalogueReference<'_> =
            catalogue_stage(&chart, None, &[initial, other], start + 2, demand)?;
        let rotated: FixtureCatalogueReference<'_> = catalogue_stage(
            &chart,
            Some(first),
            &[principal, other],
            renewal + 2,
            demand,
        )?;
        super::super::with_chart_views(
            &[principal, update],
            [label(1)?, label(frame)?, label(11)?],
            MonotonicNs::new((renewal + 4) * SECOND_NS),
            demand.quorum,
            demand.ceiling,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<Result<(), FixturePhaseError>> {
                assert_eq!(agreement.threshold().configured(), demand.quorum);
                assert_eq!(agreement.threshold().working(), 2);
                assert_eq!(agreement.threshold().required(), 2);
                let pending: time_core::FixturePendingReference<'_, '_> =
                    rotated.advance(&chart, agreement, strata)?;
                let inspect = |current: FixtureTerminalReference<'_, '_>|
                 -> TestResult<Result<(), FixturePhaseError>> {
                    assert!(current.emission().is_some_and(
                        |value: &FixtureConditionedEmission| -> bool {
                            value.received_at() >= MonotonicNs::new((renewal + 2) * SECOND_NS)
                        },
                    ));
                    let support: FixtureOperatorSupport = current.estimate()
                        .and_then(FixtureConditionedCombination::operator_support)
                        .ok_or("new operator support")?;
                    assert_eq!(support.budget(), NoFaults);
                    assert!(support.bounds_q33().is_some());
                    let active: ActiveAwakeNs = ActiveAwakeNs::new(ACTIVE + SECOND_NS / 128);
                    let mut owner: FixturePhasePlanOwner<'_, '_> =
                        match saved.admit(current, active, association) {
                            Ok(owner) => owner,
                            Err(reason) => return Ok(Err(reason)),
                        };
                    assert_eq!(owner.cursor().next_ordinal(), Some(label(18)?));
                    assert_eq!(
                        owner.cursor().last_monotonic_end(),
                        Some(MonotonicNs::new(CLOSE + SECOND_NS / 64))
                    );
                    assert_eq!(owner.issue(owner.current_time(), Deny)?.ordinal(), label(18)?);
                    Ok(Ok(()))
                };
                let (report, feedback): (
                    TestResult<Result<(), FixturePhaseError>>,
                    FixtureTerminalFeedback,
                ) = pending.finish(MonotonicNs::new(close * SECOND_NS), inspect)?;
                let admission: Result<(), FixturePhaseError> = report?;
                assert_eq!(
                    feedback,
                    if admission.is_ok() {
                        FixtureTerminalFeedback::Unsettled
                    } else {
                        FixtureTerminalFeedback::Unissued
                    }
                );
                Ok(admission)
            },
        )
    }

    /// # Errors
    /// Refuse missing or failed custody, input or generation controls.
    /// # Panics
    /// Compare independent acknowledgement and evidence edges.
    #[test]
    fn custody_uses_the_first_input_and_the_original_receipt() -> TestResult {
        let first: u64 = 9 * SECOND_NS;
        let standard: Demand = Demand {
            quorum: 2,
            ceiling: 1.0,
        };
        let lower: Demand = Demand {
            quorum: 1,
            ..standard
        };
        let tighter: Demand = Demand {
            ceiling: standard.ceiling.next_down(),
            ..standard
        };
        let wider: Demand = Demand {
            ceiling: standard.ceiling.next_up(),
            ..standard
        };
        let next_catalogue = |at: u64,
                              frame: u64,
                              before: Demand,
                              after: Demand|
         -> TestResult<Result<(), FixturePhaseError>> {
            renew_catalogue(at, frame, before, after, Opening::Fresh)
        };
        for same in [standard, lower, tighter, wider] {
            next_catalogue(first, 9, same, same)??;
        }
        next_catalogue(first - 1, 9, standard, standard)??;
        for opening in [
            Opening::Historical,
            Opening::EarlyFirst,
            Opening::EarlySecond,
        ] {
            assert_eq!(
                renew_catalogue(first, 9, standard, standard, opening)?,
                Err(FixturePhaseError::NoReference),
                "{opening:?}"
            );
        }
        assert_eq!(
            next_catalogue(first + 1, 9, standard, standard)?.err(),
            Some(FixturePhaseError::NoReference)
        );
        // Reject chronology and chart errors before deciding support.
        for demand in [standard, lower] {
            assert_eq!(
                next_catalogue(16 * SECOND_NS + 1, 9, standard, demand)?.err(),
                Some(FixturePhaseError::TimeRegression {
                    clock: FixtureRateClock::Monotonic
                })
            );
            assert!(matches!(
                next_catalogue(first, 8, standard, demand)?,
                Err(FixturePhaseError::Reference {
                    source: time_core::FixtureReferenceInputError::Chart {
                        source: time_core::FixtureChartError::CompositionMappingMismatch
                    }
                })
            ));
        }
        // Only the demand differs. Each side earned a usable estimate above.
        for changed in [lower, tighter, wider] {
            for (before, after) in [(standard, changed), (changed, standard)] {
                assert_eq!(
                    next_catalogue(first, 9, before, after)?,
                    Err(FixturePhaseError::NoReference),
                    "{before:?} -> {after:?}"
                );
            }
        }
        Ok(())
    }

    /// Keep all nonzero identity checks outside the receiver under test.
    /// # Errors
    /// Reject a zero test label.
    fn label(value: u64) -> TestResult<NonZeroU64> {
        NonZeroU64::new(value).ok_or_else(|| "zero test label".into())
    }

    /// Admit the test's independent clock origins and shared generation.
    /// # Errors
    /// Preserve label errors.
    fn context() -> TestResult<FixtureRateClockContext> {
        Ok(FixtureRateClockContext::new(
            label(101)?,
            label(103)?,
            label(107)?,
        ))
    }

    /// Bind the source, independently of the cursor's target tags.
    /// # Errors
    /// Preserve label errors.
    fn relation() -> TestResult<FixtureFrequencyClockAssociation> {
        Ok(FixtureFrequencyClockAssociation::new(
            NonZeroU64::MIN,
            NonZeroU64::MIN,
            label(101)?,
            label(107)?,
        ))
    }

    /// Construct a duration exclusively in the active clock.
    /// # Errors
    /// Preserve clock failures.
    fn duration(ns: u64) -> TestResult<ActiveAwakeDurationNs> {
        Ok(ActiveAwakeNs::new(ns).duration_since(ActiveAwakeNs::new(0))?)
    }

    /// Compose the input and delivered endpoints independently of Core.
    /// # Errors
    /// Preserve invalid fixture labels.
    fn delivered_frames() -> TestResult<FixtureChartFrames> {
        Ok(FixtureChartFrames::new(
            label(1)?,
            label(1)?,
            label(9)?,
            label(11)?,
        )?)
    }

    /// Four active seconds, sixteen monotonic seconds and explicit caps.
    /// # Errors
    /// Propagate profile refusals.
    fn profile(cap: f64) -> TestResult<FixturePhaseProfile> {
        Ok(FixturePhaseProfile::new(
            duration(4 * SECOND_NS)?,
            horizon(16 * SECOND_NS)?,
            cap,
            1.0 / 128.0,
            1.0 / 64.0,
        )?)
    }

    /// Use a nonzero achieved baseline so aggregate and transient differ.
    /// # Errors
    /// Propagate invalid fixture rates.
    fn baseline() -> TestResult<FixturePhaseBaseline> {
        Ok(FixturePhaseBaseline::new(-1.0 / 4096.0)?)
    }

    /// Consume the actual terminal reference with no externally supplied phase.
    /// # Errors
    /// Preserve admission and test input errors.
    fn receive<'producer, 'chart>(
        chart: &FixtureAffineChart,
        terminal: FixtureTerminalReference<'producer, 'chart>,
        cap: f64,
    ) -> TestResult<(
        FixturePhasePlanOwner<'producer, 'chart>,
        FixturePhaseReferenceAdmission,
    )> {
        Ok(FixturePhasePlanOwner::from_catalogue(
            terminal,
            FixtureRateSettlementCursor::new(chart, context()?, label(17)?),
            context()?,
            ActiveAwakeNs::new(ACTIVE),
            relation()?,
            profile(cap)?,
            baseline()?,
        )?)
    }

    /// A retained estimate cannot be used as a new correction.
    /// # Errors
    /// Propagate construction errors.
    /// # Panics
    /// Detect any new round, estimate or operation.
    pub(super) fn retained(
        chart: &FixtureAffineChart,
        terminal: FixtureTerminalReference<'_, '_>,
    ) -> TestResult {
        assert!(terminal.emission().is_none() && terminal.estimate().is_none());
        let (mut owner, admission): (
            FixturePhasePlanOwner<'_, '_>,
            FixturePhaseReferenceAdmission,
        ) = receive(chart, terminal, 1.0 / 16.0)?;
        assert!(matches!(
            admission,
            FixturePhaseReferenceAdmission::AdmittedNoPlan {
                emitted_round: None,
                reason: FixturePhaseError::NoReference,
            }
        ));
        assert!(owner.catalogue_reference().is_none());
        assert!(owner.last_known_phase_seconds().is_none());
        assert_eq!(
            owner.issue(owner.current_time(), Allow).err(),
            Some(FixturePhaseError::NoReference)
        );
        Ok(())
    }

    /// Give one test exclusive access to a real accepted sequence.
    /// # Errors
    /// Propagate closure, chronology and fixture errors.
    /// # Panics
    /// Require round three, the original delayed close and independent clocks.
    fn earned(
        half: bool,
        expected: &FixtureTerminalFeedback,
        inspect: impl FnOnce(FixturePhasePlanOwner<'_, '_>) -> TestResult,
    ) -> TestResult {
        let chart: FixtureAffineChart = reference_chart(25 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
        finish_earned(
            &chart,
            half,
            CLOSE,
            expected,
            |terminal: FixtureTerminalReference<'_, '_>| -> TestResult {
                let (owner, admission): (
                    FixturePhasePlanOwner<'_, '_>,
                    FixturePhaseReferenceAdmission,
                ) = receive(&chart, terminal, 1.0 / 16.0)?;
                assert!(
                    matches!(admission, FixturePhaseReferenceAdmission::Accepted { emitted_round }
                if emitted_round.get() == 3)
                );
                assert_eq!(owner.current_time().active(), ActiveAwakeNs::new(ACTIVE));
                assert_eq!(owner.current_time().monotonic(), MonotonicNs::new(CLOSE));
                assert_eq!(owner.cursor().next_ordinal(), Some(label(17)?));
                assert!(owner.provenance().is_none());
                inspect(owner)
            },
        )??;
        Ok(())
    }

    /// At whole ticks, [0,5,4]/1024 on [3,4,5] has mean 3/1024 and slope 1/512.
    /// For the half tick use the exact centered fit on [3,4,5 - 1/2e9].
    /// At t=7 this gives 215999999954000000005/24575999987712000002048.
    /// Dividing by four shifts the exponent. Subtract 1/4096 for total rate,
    /// or 1/1024 from phase after one active second at delivered 3/4096.
    fn bounds(half: bool, base: u64) -> [f64; 2] {
        if half {
            [
                f64::from_bits(base + 0x16_30cf),
                f64::from_bits(base + 0x16_30d0),
            ]
        } else {
            [f64::from_bits(base); 2]
        }
    }

    /// Check the original projection and the one issued proposal.
    /// # Errors
    /// Preserve construction errors and refusals.
    /// # Panics
    /// Reject different debt, provenance, deadlines, rates or duplicate issue.
    fn check_proposal(owner: &mut FixturePhasePlanOwner<'_, '_>, half: bool) -> TestResult {
        let (source, estimate): (&FixtureConditionedEmission, &FixtureConditionedCombination) =
            owner.catalogue_reference().ok_or("missing source")?;
        assert_eq!(source.projected_at(), MonotonicNs::new(7 * SECOND_NS));
        assert_eq!(source.newest_row().reference_half(), half);
        assert_eq!(source.emitted_round(), label(3)?);
        let error: f64 = owner.remaining_phase_error_seconds().ok_or("error bound")?;
        assert_eq!(error.to_bits(), estimate.phase_roundoff_seconds().to_bits());
        assert!(error < estimate.phase_standard_deviation_seconds());
        check_mean(
            owner.remaining_phase_seconds().ok_or("debt")?,
            error,
            bounds(half, 0x3f82_0000_0000_0000),
            4.0 * f64::EPSILON,
        );

        let start: FixturePhaseNow = owner.current_time();
        let proposal: FixturePhaseProposal<'_> = owner.issue(start, Deny)?;
        assert_eq!(proposal.ordinal(), label(17)?);
        assert_eq!(
            proposal.requested_active_duration(),
            duration(4 * SECOND_NS)?
        );
        assert_eq!(
            proposal.active_deadline(),
            ActiveAwakeNs::new(105 * SECOND_NS)
        );
        assert_eq!(
            proposal.monotonic_deadline(),
            MonotonicNs::new(24 * SECOND_NS)
        );
        check_mean(
            proposal.transient_rate(),
            proposal.transient_error(),
            bounds(half, 0x3f62_0000_0000_0000),
            4.0 * f64::EPSILON,
        );
        check_mean(
            proposal.aggregate_rate(),
            proposal.aggregate_error(),
            bounds(half, 0x3f60_0000_0000_0000),
            4.0 * f64::EPSILON,
        );
        assert_eq!(
            owner.issue(start, Allow).err(),
            Some(FixturePhaseError::OutstandingOperation)
        );
        Ok(())
    }

    /// Two monotonic seconds include just one active second at +3/4096.
    /// Debit the difference from the original achieved baseline, even on Stop.
    /// # Errors
    /// Preserve settlement or construction errors.
    /// # Panics
    /// Check proposal bounds, lifetime, exact attribution and irreversible delivery.
    #[test]
    fn settles_projected_debt() -> TestResult {
        check_known_boundaries()?;
        for half in [false, true] {
            earned(
                half,
                &FixtureTerminalFeedback::Settled {
                    ordinal: label(17)?,
                    observed_at: MonotonicNs::new(10 * SECOND_NS),
                    replacement: Some(delivered_frames()?),
                    readiness: FixtureReferenceReadiness::CoordinateChanged,
                    retirement: half.then_some(FixturePhaseRetirementReason::Stop),
                    prediction: (!half).then_some(Err(FixtureFrequencyError::Disabled)),
                },
                |mut owner: FixturePhasePlanOwner<'_, '_>| -> TestResult {
                    let start: FixturePhaseNow = owner.current_time();
                    check_proposal(&mut owner, half)?;

                    let end: FixturePhaseNow = FixturePhaseNow::new(
                        context()?,
                        ActiveAwakeNs::new(102 * SECOND_NS),
                        MonotonicNs::new(10 * SECOND_NS),
                    );
                    let event: FixtureRateSettlement =
                        FixtureRateSettlement::Cancelled(FixtureSettledRateInterval::new(
                            context()?,
                            label(17)?,
                            FixtureRateSpan::new(
                                (start.active(), end.active()),
                                (start.monotonic(), end.monotonic()),
                            )?,
                            3.0 / 4096.0,
                            FixtureChartFrames::new(label(5)?, label(7)?, label(9)?, label(11)?)?,
                            owner.chart().domain(),
                        )?);
                    if half {
                        owner.retire(FixturePhaseRetirementReason::Stop);
                    }
                    let FixturePhaseSettlement::Known(mut retired) =
                        owner.settle(event, Some(baseline()?), end)
                    else {
                        return Err("known result lost".into());
                    };
                    assert_eq!(
                        retired
                            .replacement()?
                            .phase_at_reference_seconds()
                            .to_bits(),
                        (3.0_f64 / 4096.0).to_bits()
                    );
                    check_mean(
                        retired.remaining_phase_seconds().ok_or("remaining debt")?,
                        retired
                            .remaining_phase_error_seconds()
                            .ok_or("remaining error")?,
                        bounds(half, 0x3f80_0000_0000_0000),
                        4.0 * f64::EPSILON,
                    );
                    assert_eq!(
                        retired.resume(end, Allow).err(),
                        Some(FixturePhaseError::TerminalCatalogue)
                    );
                    assert_eq!(
                        retired.resume_fresh(end, baseline()?).err(),
                        Some(FixturePhaseError::TerminalCatalogue)
                    );
                    let cursor: &FixtureRateSettlementCursor = retired.cursor().ok_or("cursor")?;
                    assert_eq!(cursor.next_ordinal(), Some(label(18)?));
                    assert_eq!(cursor.last_active_end(), Some(end.active()));
                    assert_eq!(cursor.last_monotonic_end(), Some(end.monotonic()));
                    assert_eq!(
                        retired
                            .catalogue_reference()
                            .ok_or("history")?
                            .0
                            .newest_row()
                            .reference_half(),
                        half
                    );
                    Ok(())
                },
            )?;
        }
        Ok(())
    }

    /// A changed generation retires the predecessor even at zero
    /// delivered distance or when replacement arithmetic fails.
    /// # Errors
    /// Preserve the independent clock, input and event checks.
    /// # Panics
    /// Require the original receipt to advance the cursor on both paths.
    fn check_known_boundaries() -> TestResult {
        for elapsed in [0, (1_u64 << 53) + 1] {
            earned(
                false,
                &FixtureTerminalFeedback::Settled {
                    ordinal: label(17)?,
                    observed_at: MonotonicNs::new(CLOSE + elapsed),
                    replacement: (elapsed == 0).then_some(delivered_frames()?),
                    readiness: FixtureReferenceReadiness::CoordinateChanged,
                    retirement: None,
                    prediction: Some(Err(FixtureFrequencyError::Disabled)),
                },
                |mut owner: FixturePhasePlanOwner<'_, '_>| -> TestResult {
                    let start: FixturePhaseNow = owner.current_time();
                    assert_eq!(owner.issue(start, Deny)?.ordinal(), label(17)?);
                    let end: FixturePhaseNow = FixturePhaseNow::new(
                        context()?,
                        ActiveAwakeNs::new(ACTIVE + elapsed),
                        MonotonicNs::new(CLOSE + elapsed),
                    );
                    let event: FixtureRateSettlement =
                        FixtureRateSettlement::Completed(FixtureSettledRateInterval::new(
                            context()?,
                            label(17)?,
                            FixtureRateSpan::new(
                                (start.active(), end.active()),
                                (start.monotonic(), end.monotonic()),
                            )?,
                            0.0,
                            FixtureChartFrames::new(label(5)?, label(7)?, label(9)?, label(11)?)?,
                            owner.chart().domain(),
                        )?);
                    let FixturePhaseSettlement::Known(retired) =
                        owner.settle(event, Some(baseline()?), end)
                    else {
                        return Err("missing changed coordinates".into());
                    };
                    let cursor: &FixtureRateSettlementCursor = retired.cursor().ok_or("cursor")?;
                    assert_eq!(cursor.next_ordinal(), Some(label(18)?));
                    assert_eq!(cursor.last_active_end(), Some(end.active()));
                    assert_eq!(cursor.last_monotonic_end(), Some(end.monotonic()));
                    if elapsed == 0 {
                        assert_eq!(
                            retired
                                .replacement()?
                                .phase_at_reference_seconds()
                                .abs()
                                .to_bits(),
                            0
                        );
                        assert!(retired.remaining_phase_seconds().is_some());
                    } else {
                        assert!(matches!(
                            retired.replacement(),
                            Err(time_core::FixtureChartError::Normalization { .. })
                        ));
                        assert!(retired.debt_error().is_some());
                        assert!(retired.remaining_phase_seconds().is_none());
                    }
                    Ok(())
                },
            )?;
        }
        Ok(())
    }

    /// Build two valid chart modes, both forbidden for a terminal handoff.
    /// # Errors
    /// Preserve fixture profile errors.
    fn chart_modes(fixed: FixturePhaseProfile) -> TestResult<[FixturePhaseProfile; 2]> {
        let automatic: FixtureAutomaticCorrectionProfile = FixtureAutomaticCorrectionProfile::new(
            1.0 / 32.0,
            FixtureStepUpdateWindow::Unlimited,
            FixtureStepLimits::new(1.0 / 8.0, FixtureStepDirections::Both)?,
        )?;
        let adaptive: FixtureAdaptiveHorizonProfile = FixtureAdaptiveHorizonProfile::new(
            4.0,
            duration(SECOND_NS)?,
            duration(16 * SECOND_NS)?,
            0.0,
        )?;
        Ok([
            fixed.with_adaptive_horizon(adaptive)?,
            fixed.with_automatic_correction(automatic),
        ])
    }

    /// A bad association, cursor or profile must return the original ordinal.
    /// # Errors
    /// Preserve fixture and scorer errors.
    /// # Panics
    /// Detect a substituted generation, mode, target or accidental request.
    #[test]
    fn rejects_mismatched_inputs() -> TestResult {
        let chart: FixtureAffineChart = reference_chart(25 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
        let wrong: FixtureAffineChart = FixtureAffineChart::new(
            FixtureChartFrames::new(label(1)?, label(1)?, label(5)?, label(8)?)?,
            chart.domain(),
            0.0,
            0.0,
        )?;
        let fixed: FixturePhaseProfile = profile(1.0 / 16.0)?;
        let [adaptive, automatic]: [FixturePhaseProfile; 2] = chart_modes(fixed)?;
        let bad_clock: FixtureRateClockContext =
            FixtureRateClockContext::new(label(101)?, label(109)?, label(107)?);
        let wrong_source: FixtureFrequencyClockAssociation =
            FixtureFrequencyClockAssociation::new(label(1)?, label(2)?, label(101)?, label(107)?);
        let wrong_origin: FixtureFrequencyClockAssociation =
            FixtureFrequencyClockAssociation::new(label(1)?, label(1)?, label(103)?, label(107)?);
        for (basis, clocks, association, limits, expected) in [
            (
                &wrong,
                context()?,
                relation()?,
                fixed,
                FixturePhaseError::CursorMappingMismatch,
            ),
            (
                &chart,
                bad_clock,
                relation()?,
                fixed,
                FixturePhaseError::ClockContextMismatch,
            ),
            (
                &chart,
                context()?,
                wrong_source,
                fixed,
                FixturePhaseError::Frequency {
                    source: FixtureFrequencyError::ClockAssociationMismatch,
                },
            ),
            (
                &chart,
                context()?,
                wrong_origin,
                fixed,
                FixturePhaseError::Frequency {
                    source: FixtureFrequencyError::ClockContextMismatch,
                },
            ),
            (
                &chart,
                context()?,
                relation()?,
                adaptive,
                FixturePhaseError::TerminalCatalogue,
            ),
            (
                &chart,
                context()?,
                relation()?,
                automatic,
                FixturePhaseError::TerminalCatalogue,
            ),
        ] {
            finish_earned(
                &chart,
                false,
                CLOSE,
                &FixtureTerminalFeedback::Unissued,
                |terminal: FixtureTerminalReference<'_, '_>| -> TestResult {
                    let rejected: time_core::FixturePhaseConstructionRejected =
                        FixturePhasePlanOwner::from_catalogue(
                            terminal,
                            FixtureRateSettlementCursor::new(basis, clocks, label(17)?),
                            context()?,
                            ActiveAwakeNs::new(ACTIVE),
                            association,
                            limits,
                            baseline()?,
                        )
                        .err()
                        .ok_or("construction accepted")?;
                    let (cursor, error): (FixtureRateSettlementCursor, FixturePhaseError) =
                        rejected.into_parts();
                    assert_eq!(error, expected);
                    assert_eq!(cursor.next_ordinal(), Some(label(17)?));
                    assert!(
                        cursor.last_active_end().is_none() && cursor.last_monotonic_end().is_none()
                    );
                    Ok(())
                },
            )??;
        }
        Ok(())
    }

    /// A real emission exceeding its correction cap remains historical.
    /// # Errors
    /// Preserve setup and input errors.
    /// # Panics
    /// Require the emitted round and absence of an issuable obligation.
    #[test]
    fn retains_consumed_credit() -> TestResult {
        let chart: FixtureAffineChart = reference_chart(25 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
        finish_earned(
            &chart,
            false,
            CLOSE,
            &FixtureTerminalFeedback::Unissued,
            |terminal: FixtureTerminalReference<'_, '_>| -> TestResult {
                let (mut owner, admission): (
                    FixturePhasePlanOwner<'_, '_>,
                    FixturePhaseReferenceAdmission,
                ) = receive(&chart, terminal, 1.0 / 128.0)?;
                assert!(
                    matches!(admission, FixturePhaseReferenceAdmission::AdmittedNoPlan {
                emitted_round: Some(round), reason: FixturePhaseError::PhaseEnvelope,
            } if round.get() == 3)
                );
                assert_eq!(
                    owner
                        .catalogue_reference()
                        .ok_or("lost original")?
                        .0
                        .emitted_round(),
                    label(3)?
                );
                assert!(owner.last_known_phase_seconds().is_some());
                assert_eq!(
                    owner.issue(owner.current_time(), Allow).err(),
                    Some(FixturePhaseError::NoReference)
                );
                Ok(())
            },
        )??;
        Ok(())
    }

    /// Neither horizon authorizes a deferred first issue. Reject rewind too.
    /// # Errors
    /// Propagate setup failures.
    /// # Panics
    /// Reject later issue on either clock, even after permission or retirement.
    #[test]
    fn restricts_issue_to_close() -> TestResult {
        use FixturePhaseRetirementReason::{Conflict, Generation, Stop};

        for (active, elapsed, clock) in [
            (ACTIVE + 1, CLOSE, FixtureRateClock::ActiveAwake),
            (ACTIVE, CLOSE + 1, FixtureRateClock::Monotonic),
        ] {
            earned(
                false,
                &FixtureTerminalFeedback::Unissued,
                |mut owner: FixturePhasePlanOwner<'_, '_>| -> TestResult {
                    let start: FixturePhaseNow = owner.current_time();
                    let later: FixturePhaseNow = FixturePhaseNow::new(
                        context()?,
                        ActiveAwakeNs::new(active),
                        MonotonicNs::new(elapsed),
                    );
                    assert!(
                        owner
                            .active_deadline()
                            .is_some_and(|limit: ActiveAwakeNs| limit > later.active())
                    );
                    assert!(
                        owner
                            .monotonic_deadline()
                            .is_some_and(|limit: MonotonicNs| limit > later.monotonic())
                    );
                    assert_eq!(
                        owner.issue(later, Allow).err(),
                        Some(FixturePhaseError::TerminalCatalogue)
                    );
                    assert_eq!(
                        owner.issue(start, Allow).err(),
                        Some(FixturePhaseError::TimeRegression { clock })
                    );
                    assert!(owner.proposal().is_none());
                    assert_eq!(owner.cursor().next_ordinal(), Some(label(17)?));
                    Ok(())
                },
            )?;
        }
        for (reason, later) in [(Conflict, Generation), (Generation, Stop), (Stop, Conflict)] {
            earned(
                false,
                &FixtureTerminalFeedback::RetiredBeforeIssue { reason },
                |mut owner: FixturePhasePlanOwner<'_, '_>| -> TestResult {
                    owner.retire(reason);
                    owner.retire(later);
                    assert_eq!(
                        owner.issue(owner.current_time(), Allow).err(),
                        Some(FixturePhaseError::Retired { reason })
                    );
                    assert!(owner.proposal().is_none() && owner.catalogue_reference().is_some());
                    assert_eq!(owner.cursor().next_ordinal(), Some(label(17)?));
                    Ok(())
                },
            )?;
        }
        Ok(())
    }

    /// An independently ready receiver is only observer output. A forgotten
    /// issued owner still leaves its own original close unsettled.
    /// # Errors
    /// Preserve genuine acquisition and issuance refusal.
    /// # Panics
    /// Require opposite conclusions for the fresh value and the original loan.
    fn check_abandoned_loan() -> TestResult {
        let chart: FixtureAffineChart = reference_chart(25 * SECOND_NS, 0, [1, 1], 0.0, 0.0)?;
        let independent: FixtureReferenceReadiness = finish_earned(
            &chart,
            false,
            CLOSE,
            &FixtureTerminalFeedback::Unsettled,
            |terminal: FixtureTerminalReference<'_, '_>| -> TestResult<FixtureReferenceReadiness> {
                let (mut owner, admission): (
                    FixturePhasePlanOwner<'_, '_>,
                    FixturePhaseReferenceAdmission,
                ) = receive(&chart, terminal, 1.0 / 16.0)?;
                assert!(matches!(
                    admission,
                    FixturePhaseReferenceAdmission::Accepted { .. }
                ));
                assert_eq!(
                    owner.issue(owner.current_time(), Deny)?.ordinal(),
                    label(17)?
                );
                let independent: FixtureReferenceReadiness =
                    time_core::FixtureReferenceInputState::new(owner.chart()).readiness();
                let _abandoned: std::mem::ManuallyDrop<FixturePhasePlanOwner<'_, '_>> =
                    std::mem::ManuallyDrop::new(owner);
                Ok(independent)
            },
        )??;
        assert_eq!(independent, FixtureReferenceReadiness::Ready);
        Ok(())
    }

    /// No other operation can consume the slot or extend its close. A
    /// foreign settlement leaves the real operation intact for one outcome.
    /// # Errors
    /// Propagate input, map and issue errors.
    /// # Panics
    /// Require exactly one terminal outcome and no renewed authority.
    #[test]
    fn consumes_once_without_delivery() -> TestResult {
        check_abandoned_loan()?;
        for unknown in [false, true] {
            earned(
                true,
                &FixtureTerminalFeedback::Settled {
                    ordinal: label(17)?,
                    observed_at: MonotonicNs::new(CLOSE),
                    replacement: None,
                    readiness: if unknown {
                        FixtureReferenceReadiness::Unknown
                    } else {
                        FixtureReferenceReadiness::Ready
                    },
                    retirement: None,
                    prediction: None,
                },
                |mut owner: FixturePhasePlanOwner<'_, '_>| -> TestResult {
                    let start: FixturePhaseNow = owner.current_time();
                    check_competing_modes(&mut owner)?;
                    assert_eq!(owner.issue(start, Deny)?.ordinal(), label(17)?);
                    let foreign: FixtureRateSettlement = FixtureRateSettlement::Unknown {
                        context: context()?,
                        ordinal: label(18)?,
                    };
                    let FixturePhaseSettlement::OuterRejected {
                        owner,
                        error:
                            FixturePhaseError::Delivery {
                                source: FixtureRateDeliveryError::OrdinalMismatch,
                            },
                    } = owner.settle(foreign, None, start)
                    else {
                        return Err("wrong ordinal consumed".into());
                    };
                    assert_eq!(owner.proposal().ok_or("operation")?.ordinal(), label(17)?);
                    let context: FixtureRateClockContext = context()?;
                    let ordinal: NonZeroU64 = label(17)?;
                    if unknown {
                        let FixturePhaseSettlement::Unknown(blocked) = owner.settle(
                            FixtureRateSettlement::Unknown { context, ordinal },
                            None,
                            start,
                        ) else {
                            return Err("unknown result lost".into());
                        };
                        assert_eq!(
                            blocked.cursor().status(),
                            FixtureRateCursorStatus::Unresolved
                        );
                        assert!(blocked.cursor().next_ordinal().is_none());
                        assert!(blocked.catalogue_reference().is_some());
                    } else {
                        let FixturePhaseSettlement::ProvenNoEffect(mut owner) = owner.settle(
                            FixtureRateSettlement::ProvenNoEffect { context, ordinal },
                            None,
                            start,
                        ) else {
                            return Err("no effect lost".into());
                        };
                        assert_eq!(
                            owner.issue(start, Allow).err(),
                            Some(FixturePhaseError::TerminalCatalogue)
                        );
                        assert!(
                            owner.catalogue_reference().is_some() && owner.proposal().is_none()
                        );
                        assert_eq!(owner.cursor().next_ordinal(), Some(label(18)?));
                        assert!(
                            owner.cursor().last_active_end().is_none()
                                && owner.cursor().last_monotonic_end().is_none()
                        );
                    }
                    Ok(())
                },
            )?;
        }
        Ok(())
    }

    /// A valid chart batch at a later time must never switch producer.
    /// Refusal must leave the just-earned issue at the old close intact.
    /// # Errors
    /// Propagate map, domain and batch input refusals.
    /// # Panics
    /// Detect an alternate issue branch or a second credit path.
    fn check_competing_modes(owner: &mut FixturePhasePlanOwner<'_, '_>) -> TestResult {
        use time_core::{FixtureAutomaticError, FixtureChartBatch};
        let later: FixturePhaseNow = FixturePhaseNow::new(
            context()?,
            ActiveAwakeNs::new(ACTIVE + 1),
            MonotonicNs::new(CLOSE + 1),
        );
        let map: FixtureControllerClockMap = FixtureControllerClockMap::new(
            owner.chart(),
            baseline()?,
            FixtureControllerClockMapInput {
                reference: FixturePhaseNow::new(
                    context()?,
                    ActiveAwakeNs::new(0),
                    MonotonicNs::new(0),
                ),
                valid_until: MonotonicNs::new(23 * SECOND_NS),
                active_ratio: 0.5,
                active_ratio_error: 0.0,
                actual_phase: 1.0 / 8.0,
                actual_phase_error: 0.0,
                actual_rate: 1.0 / 32.0,
                actual_rate_error: 0.0,
            },
        )?;
        let batch: FixtureChartBatch<'_, '_> =
            FixtureChartBatch::new(owner.chart(), later.monotonic(), &[])?;
        assert!(matches!(
            owner.receive_reference(&batch, &[], later),
            Err(FixturePhaseError::TerminalCatalogue)
        ));
        assert!(matches!(
            owner.receive_automatic_reference(&batch, &[], later, &map),
            Err(FixtureAutomaticError::Disabled)
        ));
        assert!(matches!(
            owner.issue_automatic(later, &map, Allow),
            Err(FixtureAutomaticError::Disabled)
        ));
        assert!(matches!(
            owner.issue_baseline(map, later),
            Err(FixtureBaselineError::Phase {
                source: FixturePhaseError::TerminalCatalogue
            })
        ));
        let limits: FixtureStepLimits =
            FixtureStepLimits::new(1.0 / 8.0, FixtureStepDirections::Both)?;
        assert!(matches!(
            owner.issue_step(later, Allow, limits),
            Err(FixtureStepError::Phase {
                source: FixturePhaseError::TerminalCatalogue
            })
        ));
        Ok(())
    }
}
