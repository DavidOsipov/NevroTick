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
    let initial: &time_core::FixtureConditionedEmission = seed.emission().ok_or("initial")?;
    assert_eq!(initial.emitted_round().get(), 1);
    assert_eq!(initial.newest_row().context().logical_source().get(), 2);
    assert_eq!(initial.received_at(), MonotonicNs::new(3 * SECOND_NS));
    assert!(ptr::eq(initial, seed.emission().ok_or("original")?));
    let middle: FixtureCatalogueReference<'_> =
        reference_renew(seed, chart, &[incoming, originals[1]], 5, close)??;
    assert_eq!(
        middle.observation().kind(),
        FixturePrincipalOutcomeKind::RetainedWithoutNewEstimate
    );
    assert!(middle.observation().estimate().is_none());
    assert!(middle.emission().is_none());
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
    healthy()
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
        Ok((result, feedback)) => {
            assert_eq!(&feedback, expected);
            Ok(Ok(result))
        }
        Err(reason) => Ok(Err(reason)),
    }
}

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
) -> TestResult<Result<(T, FixtureTerminalFeedback), CombineError>> {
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
         -> TestResult<Result<(T, FixtureTerminalFeedback), CombineError>> {
            let pending: time_core::FixturePendingReference<'_, '_> =
                retained.advance(chart, agreement, strata)?;
            match pending.finish(MonotonicNs::new(close), inspect) {
                Ok((result, feedback)) => Ok(Ok((result?, feedback))),
                Err(reason) => Ok(Err(reason)),
            }
        },
    )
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
    let early = |pending: FixturePendingReference<'_, '_>, at: u64| -> TestResult {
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
        Ok(())
    };
    with_refresh_views(
        &[a, b],
        3,
        2,
        1.0,
        |views: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            early(
                FixtureReferenceInputState::new(&chart).prepare_catalogue(
                    &chart,
                    views,
                    reference_settings()?,
                    strata,
                    &[None, None],
                )?,
                3,
            )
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
         -> TestResult { early(seed()?.advance(&chart, views, strata)?, 5) },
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

/// The last replacement must still satisfy every earlier contribution.
/// # Errors
/// Preserve setup errors and unexpected closure refusals.
/// # Panics
/// Require callbacks at equality only, on either side of late refusal.
#[test]
fn closes_at_individual_limit() -> TestResult {
    use time_core::FixtureTerminalReference;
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
        let start: FixturePhaseNow = owner.current_time();
        check_proposal(&mut owner, half)?;
        let end: FixturePhaseNow = FixturePhaseNow::new(
            context()?,
            ActiveAwakeNs::new(ACTIVE + SECOND_NS / 128),
            MonotonicNs::new(CLOSE + SECOND_NS / 64),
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
            chart.domain(),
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
        let (prior, outcome): (FixtureConditionedForecast, FixtureTerminalFeedback) =
            finish_series(&chart, [a, b], settings, half, CLOSE,
                |terminal: FixtureTerminalReference<'_, '_>| -> TestResult<FixtureConditionedForecast> {
                    settle_brief(&chart, terminal, half, retain, received)
                })??;
        let FixtureTerminalFeedback::Settled {
            readiness: FixtureReferenceReadiness::CoordinateChanged,
            retirement: None,
            prediction: Some(prediction),
        } = outcome
        else {
            return Err("lost model decision".into());
        };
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
            let ((), outcome): ((), FixtureTerminalFeedback) =
                finish_series(&chart, pair, settings, false, CLOSE, inspect)??;
            assert_eq!(
                outcome,
                FixtureTerminalFeedback::Settled {
                    readiness: FixtureReferenceReadiness::CoordinateChanged,
                    retirement: None,
                    prediction: Some(Err(cause)),
                }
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
        earned(
            false,
            &FixtureTerminalFeedback::Unissued,
            |mut owner: FixturePhasePlanOwner<'_, '_>| -> TestResult {
                owner.retire(FixturePhaseRetirementReason::Conflict);
                assert_eq!(
                    owner.issue(owner.current_time(), Allow).err(),
                    Some(FixturePhaseError::Retired {
                        reason: FixturePhaseRetirementReason::Conflict,
                    })
                );
                assert!(owner.proposal().is_none() && owner.catalogue_reference().is_some());
                Ok(())
            },
        )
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
