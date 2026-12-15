// SPDX-License-Identifier: GPL-2.0-only
//! CHR-D08. Three stable fixture labels, saved minima of two and three, and both phase signs.
//! Insert only as an offline child of the automatic_correction integration tests.
//! This exercises numerical agreement and simulated feedback. The carried peers
//! retain their original observations and convey no production freshness or authority.
#![forbid(unsafe_code)]

use super::{
    RESIDUAL_Q32, Request, Source, TestResult, accepted, at, chart, clocks, known, label,
    product_ok, profile, request,
};
use std::{io, num::NonZeroU64};
use time_core::{
    FixtureAdaptiveChartView, FixtureAdaptiveHistory, FixtureAffineChart, FixtureAutomaticError,
    FixtureAutomaticReferenceAdmission, FixtureAutomaticSelection, FixtureAutomaticStatus,
    FixtureChartBatch, FixtureChartCombinationError, FixtureChartCombinationOutcome,
    FixtureChartCombinedEstimate, FixtureChartFrames, FixtureChartInterval, FixtureChartOutcome,
    FixtureChartPrincipalError, FixtureChartProjection, FixtureChartSelection,
    FixtureCombinationParameters, FixtureCombinationState, FixtureContext,
    FixtureControllerClockMap, FixtureControllerClockMapInput, FixtureMinimum, FixtureObservation,
    FixtureOutcomeKind, FixturePhaseBaseline, FixturePhaseError, FixturePhaseNow,
    FixturePhasePlanOwner, FixturePhaseProvenance, FixturePhaseResidualPermission,
    FixturePhaseRetirement, FixturePhaseSettlement, FixturePrincipalError,
    FixturePrincipalParameters, FixturePrincipalSourceState, FixturePrincipalState,
    FixturePrincipalStratum, FixtureProjectedBatch, FixtureProjectedInterval,
    FixtureProjectionTerms, FixtureRateSettlement, FixtureRateSettlementCursor, FixtureRateSpan,
    FixtureReferenceInputError, FixtureSettledRateInterval, FixtureStepUpdateWindow,
    enclose_fixture_chart_projection, enclose_fixture_projection,
};
use time_domain::{ExchangeArithmetic, MonotonicNs, UtcCoordinateQ32, exchange_arithmetic};

/// Smallest independently injected raw deviation, in seconds.
const NOISE: f64 = 1.0 / 4096.0;
/// One isolated deviation d = 1/32 second, in Q32 ticks.
const SPIKE: i128 = 1 << 27;

/// Check a computed phase or rate against the independent fit in SI units.
/// # Panics
/// Refuse a nonfinite or displaced result, well below one Q33 tick.
#[track_caller]
fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1.0 / 4_398_046_511_104.0,
        "{actual} versus {expected}"
    );
}

/// Add one instantaneous exchange to the same labeled history, with unit weight.
/// # Errors
/// Propagate bad times, checked coordinate arithmetic or history rejection.
fn append(source: &mut Source, second: u64, offset: i128) -> TestResult {
    let now: FixturePhaseNow = at(second, second)?;
    let ticks: i128 = i128::from(second) << 32;
    let local: UtcCoordinateQ32 = product_ok(UtcCoordinateQ32::new(ticks))?;
    let remote: UtcCoordinateQ32 = product_ok(UtcCoordinateQ32::new(
        ticks
            .checked_add(offset)
            .ok_or_else(|| io::Error::other("exchange outside Q32"))?,
    ))?;
    let exchange: ExchangeArithmetic =
        product_ok(exchange_arithmetic(local, remote, remote, local))?;
    product_ok(
        source
            .history
            .try_append(product_ok(FixtureObservation::new(
                source.context,
                now.monotonic(),
                exchange.offset(),
                1.0,
            ))?),
    )?;
    Ok(())
}

/// Create a real fit with zero first moment and a newest raw row above its mean.
/// # Errors
/// Reject invalid labels, time or observation arithmetic before leasing the producer.
fn fitted(id: u64, phase: i128) -> TestResult<Source> {
    let context: FixtureContext = FixtureContext::new(label(id)?, label(17)?, label(23)?);
    let mut source: Source = Source {
        context,
        history: product_ok(FixtureAdaptiveHistory::new(context, 3))?,
    };
    for (time, delta) in [(0, RESIDUAL_Q32), (1, -2 * RESIDUAL_Q32), (2, RESIDUAL_Q32)] {
        append(
            &mut source,
            time,
            phase
                .checked_add(delta)
                .ok_or_else(|| io::Error::other("phase overflow"))?,
        )?;
    }
    Ok(source)
}

/// Enclose the newest actual raw anchor with its tracking attachment in this chart.
/// # Errors
/// Reject an empty fit, missing reference or failed projection.
fn enclosure<'chart>(
    source: &Source,
    mapping: &'chart FixtureAffineChart,
    time: u64,
    half_delay: f64,
) -> TestResult<FixtureChartInterval<'chart>> {
    let view: FixtureAdaptiveChartView<'_, '_> = product_ok(
        source
            .history
            .prepare_chart(source.context, FixtureChartOutcome::Known(mapping)),
    )?
    .ok_or_else(|| io::Error::other("missing fit"))?;
    let index: usize = source
        .history
        .sample_count()
        .checked_sub(1)
        .ok_or_else(|| io::Error::other("empty history"))?;
    let reference: MonotonicNs = source
        .history
        .reference()
        .ok_or_else(|| io::Error::other("absent fit reference"))?;
    let projection: FixtureChartProjection<'_> = product_ok(view.project_tracking(
        view.context(),
        index,
        reference,
        at(time, time)?.monotonic(),
        product_ok(FixtureProjectionTerms::new(half_delay, 0.0, 0.0))?,
        1.0 / 1024.0,
    ))?;
    product_ok(enclose_fixture_chart_projection(&projection))
}

/// Project stable roster order at one evaluation instant without refreshing any row.
/// # Errors
/// Preserve the first failed enclosure.
fn rows<'chart>(
    sources: &[Source; 3],
    mapping: &'chart FixtureAffineChart,
    time: u64,
) -> TestResult<[FixtureChartInterval<'chart>; 3]> {
    let [a, b, c]: &[Source; 3] = sources;
    Ok([
        enclosure(a, mapping, time, 1.0 / 512.0)?,
        enclosure(b, mapping, time, 1.0 / 512.0)?,
        enclosure(c, mapping, time, 1.0 / 512.0)?,
    ])
}

/// Independent equal-stratum table, sliced with each admitted population.
/// # Errors
/// Propagate label and stratum refusals.
fn metadata() -> TestResult<[FixturePrincipalStratum; 3]> {
    Ok([
        product_ok(FixturePrincipalStratum::new(label(11)?, 2))?,
        product_ok(FixturePrincipalStratum::new(label(12)?, 2))?,
        product_ok(FixturePrincipalStratum::new(label(13)?, 2))?,
    ])
}

/// Seed once from the actual original projections, preserving the saved minimum.
/// # Errors
/// Reject invalid original charts, projections, fixed roster or numerical parameters.
fn producer(
    entries: &[FixtureChartInterval<'_>; 3],
    minimum: usize,
) -> TestResult<FixtureCombinationState> {
    let [a, b, c]: &[FixtureChartInterval<'_>; 3] = entries;
    let original: [FixtureProjectedInterval; 3] = [
        product_ok(enclose_fixture_projection(
            a.projection().source_projection(),
        ))?,
        product_ok(enclose_fixture_projection(
            b.projection().source_projection(),
        ))?,
        product_ok(enclose_fixture_projection(
            c.projection().source_projection(),
        ))?,
    ];
    let batch: FixtureProjectedBatch<'_> = product_ok(FixtureProjectedBatch::new(
        label(17)?,
        label(23)?,
        at(2, 2)?.monotonic(),
        &original,
    ))?;
    product_ok(FixtureCombinationState::seed(
        &[label(11)?, label(12)?, label(13)?],
        product_ok(FixturePrincipalParameters::new(1.0 / 1024.0, 0.0))?,
        product_ok(FixtureCombinationParameters::new(4.0, 0.0))?,
        product_ok(FixtureMinimum::new(minimum))?,
        &batch,
        &metadata()?,
    ))
}

/// Declare equal clocks with zero running rate at the initial or settled phase.
/// # Errors
/// Reject an inconsistent chart, time or baseline through the real map constructor.
fn clock(
    mapping: &FixtureAffineChart,
    time: u64,
    displacement: f64,
) -> TestResult<FixtureControllerClockMap> {
    product_ok(FixtureControllerClockMap::new(
        mapping,
        product_ok(FixturePhaseBaseline::new(0.0))?,
        FixtureControllerClockMapInput {
            reference: at(time, time)?,
            valid_until: at(64, 64)?.monotonic(),
            active_ratio: 1.0,
            active_ratio_error: 0.0,
            actual_phase: displacement,
            actual_phase_error: 0.0,
            actual_rate: 0.0,
            actual_rate_error: 0.0,
        },
    ))
}

/// Independently observe the actual batch that the controller will consume once.
/// # Errors
/// Propagate chart and selection rejection.
/// # Panics
/// Distinguish missing population from a strict majority short of the saved minimum.
fn observed<'entries, 'chart>(
    mapping: &'chart FixtureAffineChart,
    time: u64,
    entries: &'entries [FixtureChartInterval<'chart>],
    expected: FixtureOutcomeKind,
) -> TestResult<FixtureChartBatch<'entries, 'chart>> {
    let batch: FixtureChartBatch<'_, '_> = product_ok(FixtureChartBatch::new(
        mapping,
        at(time, time)?.monotonic(),
        entries,
    ))?;
    let geometry: FixtureChartSelection<'_, '_, '_> =
        product_ok(batch.select(product_ok(FixtureMinimum::new(3))?))?;
    assert_eq!(geometry.selection().minimum(), 3);
    assert_eq!(geometry.selection().population(), entries.len());
    assert!(geometry.selection().strict_majority());
    assert_eq!(
        geometry.selection().maximum_depth(),
        if expected == FixtureOutcomeKind::WitnessedFixture {
            3
        } else {
            2
        }
    );
    assert_eq!(geometry.selection().outcome(), expected);
    Ok(batch)
}

/// Compare the issuer's joined source metadata and update window to the original fit.
/// # Errors
/// Reject missing historical observations or invalid table coordinates.
/// # Panics
/// Reject a refreshed observation, wrong principal, phase, round or update credit.
fn historical(
    owner: &FixturePhasePlanOwner<'_, '_>,
    round: u64,
    time: u64,
    principal: u64,
    phase: f64,
) -> TestResult<FixtureAutomaticStatus> {
    let first: &FixturePhaseProvenance = owner
        .provenance()
        .ok_or_else(|| io::Error::other("missing provenance"))?;
    let reading: MonotonicNs = at(time, time)?.monotonic();
    assert_eq!(first.emitted_round(), label(round)?);
    assert_eq!(first.source_context().source_id(), label(principal)?);
    assert_eq!(first.anchor_observed_at(), reading);
    assert_eq!(first.latest_observed_at(), reading);
    assert_eq!(first.fit_reference(), reading);
    assert_eq!(first.projected_at(), reading);
    near(first.phase_seconds(), phase);
    let status: FixtureAutomaticStatus = owner
        .automatic_status()
        .ok_or_else(|| io::Error::other("missing automatic status"))?;
    assert_eq!(status.last_counted_round(), Some(label(round)?));
    assert_eq!(status.remaining_updates(), Some(u64::from(round == 1)));
    near(
        status
            .intent_point()
            .ok_or_else(|| io::Error::other("missing intent"))?,
        phase,
    );
    Ok(status)
}

/// Spend one real emission and check the eight-second request for the physical phase.
/// # Errors
/// Preserve the first receiving or issuance refusal.
/// # Panics
/// Require raw and fitted observations to retain distinct roles and both cutoff clocks.
fn issue(
    owner: &mut FixturePhasePlanOwner<'_, '_>,
    map: &FixtureControllerClockMap,
    sources: &[Source; 3],
    time: u64,
    round: u64,
    phase: f64,
) -> TestResult<Request> {
    let now: FixturePhaseNow = at(time, time)?;
    let entries: [FixtureChartInterval<'_>; 3] = rows(sources, owner.chart(), time)?;
    for row in &entries {
        near(
            row.projection()
                .tracking()
                .ok_or_else(|| io::Error::other("missing tracking fit"))?
                .phase_seconds(),
            phase,
        );
        near(row.projection().phase_rate_seconds_per_second(), 0.0);
    }
    let batch: FixtureChartBatch<'_, '_> = observed(
        owner.chart(),
        time,
        &entries,
        FixtureOutcomeKind::WitnessedFixture,
    )?;
    accepted(
        product_ok(owner.receive_automatic_reference(&batch, &metadata()?, now, map))?,
        round,
        FixtureAutomaticSelection::Phase,
    )?;
    let status: FixtureAutomaticStatus = historical(owner, round, time, 11, phase)?;
    assert_eq!(status.selection(), FixtureAutomaticSelection::Phase);
    assert_eq!(owner.cursor().next_ordinal(), Some(label(round)?));
    let issued: Request = request(owner, map, now, false, phase)?;
    assert_eq!(issued.ordinal, label(round)?);
    assert_eq!(issued.round, label(round)?);
    assert_eq!(issued.active_end, at(time + 8, time + 32)?.active());
    assert_eq!(issued.monotonic_end, at(time + 8, time + 32)?.monotonic());
    assert_eq!(issued.phase_rate, Some(phase / 8.0));
    Ok(issued)
}

/// Return the actual owner after exactly one matched operation with zero delivery.
/// # Errors
/// Reject every other settlement branch, including a lost or renewed lease.
/// # Panics
/// Reject a returned ordinal or discarded update.
fn no_effect<'producer, 'chart>(
    owner: FixturePhasePlanOwner<'producer, 'chart>,
    issued: Request,
    time: u64,
) -> TestResult<FixturePhasePlanOwner<'producer, 'chart>> {
    let event: FixtureRateSettlement = FixtureRateSettlement::ProvenNoEffect {
        context: clocks()?,
        ordinal: issued.ordinal,
    };
    let FixturePhaseSettlement::ProvenNoEffect(next) = owner.settle(event, None, at(time, time)?)
    else {
        return Err(io::Error::other("no-effect receipt refused").into());
    };
    assert_eq!(
        next.cursor().next_ordinal().map(NonZeroU64::get),
        issued.ordinal.get().checked_add(1)
    );
    assert_eq!(next.active_deadline(), Some(issued.active_end));
    assert_eq!(next.monotonic_deadline(), Some(issued.monotonic_end));
    Ok(next)
}

/// Refuse precisely the original principal cause before a combination can commit.
/// # Errors
/// Propagate a missing typed cause or non-refusal.
/// # Panics
/// Reject a different principal error even when it also preserves the owner.
fn refused(
    result: &Result<FixtureAutomaticReferenceAdmission, FixtureAutomaticError>,
    expected: FixturePrincipalError,
) -> TestResult {
    let Err(FixtureAutomaticError::Phase {
        source:
            FixturePhaseError::Combination {
                source:
                    FixtureChartCombinationError::Principal {
                        source: FixtureChartPrincipalError::Principal { source },
                    },
            },
    }) = result
    else {
        return Err(io::Error::other("missing principal refusal").into());
    };
    assert_eq!(*source, expected);
    Ok(())
}

/// A committed non-emission retires the usable decision but preserves the first fit.
/// # Errors
/// Propagate missing prior evidence and any unexpected outer refusal.
/// # Panics
/// Reject an issued operation, renewed lease or lost historical intent.
fn unavailable<'chart>(
    owner: &mut FixturePhasePlanOwner<'_, 'chart>,
    map: &FixtureControllerClockMap,
    batch: &FixtureChartBatch<'_, 'chart>,
    strata: &[FixturePrincipalStratum],
    time: u64,
    phase: f64,
) -> TestResult {
    let now: FixturePhaseNow = at(time, time)?;
    let outcome: FixtureAutomaticReferenceAdmission =
        product_ok(owner.receive_automatic_reference(batch, strata, now, map))?;
    if let FixtureAutomaticReferenceAdmission::Accepted {
        emitted_round,
        selection,
    } = &outcome
    {
        return Err(io::Error::other(format!(
            "lost quorum admitted round {emitted_round} as {selection:?}"
        ))
        .into());
    }
    assert!(matches!(
        outcome,
        FixtureAutomaticReferenceAdmission::AdmittedNoPlan {
            emitted_round: None,
            reason: FixtureAutomaticError::Phase {
                source: FixturePhaseError::Reference {
                    source: FixtureReferenceInputError::NotReady
                }
            }
        }
    ));
    assert_eq!(owner.remaining_phase_seconds(), None);
    assert_eq!(owner.last_known_phase_seconds(), Some(phase));
    assert_eq!(owner.active_deadline(), None);
    assert_eq!(owner.monotonic_deadline(), None);
    assert_eq!(
        historical(owner, 1, 2, 11, phase)?.selection(),
        FixtureAutomaticSelection::Unavailable
    );
    assert!(matches!(
        owner.issue_automatic(now, map, FixturePhaseResidualPermission::Allow),
        Err(FixtureAutomaticError::NoDecision)
    ));
    assert_eq!(owner.cursor().next_ordinal(), Some(label(2)?));
    Ok(())
}

/// At t=3, reject extra strata before commit and compare a live permitted retry.
/// # Errors
/// Preserve observation, exact refusal and retry admission failures.
/// # Panics
/// Reject renewed deadlines or a retry preceding explicit residual permission.
fn retry(
    mut owner: FixturePhasePlanOwner<'_, '_>,
    map: &FixtureControllerClockMap,
    sources: &[Source; 3],
    original: Request,
) -> TestResult {
    let now: FixturePhaseNow = at(3, 3)?;
    let entries: [FixtureChartInterval<'_>; 3] = rows(sources, owner.chart(), 3)?;
    let missing: FixtureChartBatch<'_, '_> = observed(
        owner.chart(),
        3,
        &entries[1..],
        FixtureOutcomeKind::InsufficientPopulation,
    )?;
    refused(
        &owner.receive_automatic_reference(&missing, &metadata()?, now, map),
        FixturePrincipalError::MetadataCountMismatch,
    )?;
    assert!(matches!(
        owner.issue_automatic(now, map, FixturePhaseResidualPermission::Deny),
        Err(FixtureAutomaticError::Phase {
            source: FixturePhaseError::ResidualPermission
        })
    ));
    let second: Request = request(&mut owner, map, now, false, original.intent)?;
    assert_eq!(second.round, original.round);
    assert_eq!(second.ordinal, label(2)?);
    assert_eq!(second.active_end, original.active_end);
    assert_eq!(second.monotonic_end, original.monotonic_end);
    near(
        second
            .phase_rate
            .ok_or_else(|| io::Error::other("missing retry rate"))?,
        original.intent / 7.0,
    );
    let settled: FixturePhasePlanOwner<'_, '_> = no_effect(owner, second, 3)?;
    assert_eq!(
        settled
            .automatic_status()
            .and_then(|status: FixtureAutomaticStatus| status.remaining_updates()),
        Some(1)
    );
    Ok(())
}

/// Settle the simulated rate over the reported interval before resuming.
/// # Errors
/// Reject a foreign cursor, invalid span, chart replacement or failed retirement.
fn cancelled<'producer>(
    owner: FixturePhasePlanOwner<'producer, '_>,
    ordinal: NonZeroU64,
    start: FixturePhaseNow,
    end: FixturePhaseNow,
    achieved: f64,
) -> TestResult<FixturePhaseRetirement<'producer>> {
    let frames: FixtureChartFrames = owner.chart().frames();
    let actual: FixtureSettledRateInterval = product_ok(FixtureSettledRateInterval::new(
        clocks()?,
        ordinal,
        product_ok(FixtureRateSpan::new(
            (start.active(), end.active()),
            (start.monotonic(), end.monotonic()),
        ))?,
        achieved,
        product_ok(FixtureChartFrames::new(
            frames.target_frame(),
            frames.target_generation(),
            label(31)?,
            label(37)?,
        ))?,
        owner.chart().domain(),
    ))?;
    known(owner.settle(
        FixtureRateSettlement::Cancelled(actual),
        Some(product_ok(FixturePhaseBaseline::new(0.0))?),
        end,
    ))
}

/// Compare physical intent and chart debt against the integral of the acknowledged
/// motion. A requested-as-applied substitution would leave only 3/16 second.
/// # Errors
/// Preserve real settlement, replacement, mandatory resume and reissue failure.
/// # Panics
/// Reject any renewal of source credit, unsupported movement or deadline extension.
fn feedback(
    owner: FixturePhasePlanOwner<'_, '_>,
    sources: &[Source; 3],
    issued: Request,
    sign: f64,
) -> TestResult {
    let end: FixturePhaseNow = at(10, 10)?;
    let mut retired: FixturePhaseRetirement<'_> =
        cancelled(owner, issued.ordinal, at(8, 8)?, end, sign / 128.0)?;
    let residual: f64 = sign * 15.0 / 64.0;
    let status: FixtureAutomaticStatus = retired
        .automatic_status()
        .ok_or_else(|| io::Error::other("lost settled status"))?;
    assert_eq!(status.intent_point(), Some(residual));
    assert_eq!(status.predicted_point(), Some(residual));
    assert_eq!(retired.remaining_phase_seconds(), Some(residual));
    let cursor: &FixtureRateSettlementCursor = retired
        .cursor()
        .ok_or_else(|| io::Error::other("lost cursor"))?;
    assert_eq!(cursor.next_ordinal(), Some(label(3)?));
    assert_eq!(cursor.last_active_end(), Some(end.active()));
    assert_eq!(cursor.last_monotonic_end(), Some(end.monotonic()));
    let replacement: &FixtureAffineChart = product_ok(retired.replacement())?;
    near(replacement.phase_at_reference_seconds(), sign / 64.0);
    near(replacement.rate_seconds_per_second(), 0.0);
    for row in rows(sources, replacement, 10)? {
        near(row.projection().center_seconds(), residual + NOISE);
        near(
            row.projection()
                .tracking()
                .ok_or_else(|| io::Error::other("lost fitted row"))?
                .phase_seconds(),
            residual,
        );
    }
    let mut next: FixturePhasePlanOwner<'_, '_> =
        product_ok(retired.resume(end, FixturePhaseResidualPermission::Allow))?;
    let rebound: FixtureControllerClockMap = clock(next.chart(), 10, sign / 64.0)?;
    let third: Request = request(&mut next, &rebound, end, false, residual)?;
    assert_eq!(third.round, issued.round);
    assert_eq!(third.ordinal, label(3)?);
    assert_eq!(third.phase_rate, Some(sign * 5.0 / 128.0));
    assert_eq!(third.active_end, issued.active_end);
    assert_eq!(third.monotonic_end, issued.monotonic_end);
    let final_owner: FixturePhasePlanOwner<'_, '_> = no_effect(next, third, 10)?;
    assert_eq!(
        final_owner
            .automatic_status()
            .and_then(|s: FixtureAutomaticStatus| s.remaining_updates()),
        Some(0)
    );
    Ok(())
}

/// Present two agreeing peers, then the complete original rows at a later evaluation.
/// # Errors
/// Preserve genuine batch, selection and admission errors.
/// # Panics
/// Reject a reused observation or a decision after a committed omission.
fn omit(
    owner: &mut FixturePhasePlanOwner<'_, '_>,
    map: &FixtureControllerClockMap,
    sources: &[Source; 3],
    phase: f64,
) -> TestResult {
    let entries: [FixtureChartInterval<'_>; 3] = rows(sources, owner.chart(), 3)?;
    let missing: FixtureChartBatch<'_, '_> = observed(
        owner.chart(),
        3,
        &entries[1..],
        FixtureOutcomeKind::InsufficientPopulation,
    )?;
    unavailable(owner, map, &missing, &metadata()?[1..], 3, phase)?;
    let old: [FixtureChartInterval<'_>; 3] = rows(sources, owner.chart(), 4)?;
    let replay: FixtureChartBatch<'_, '_> =
        observed(owner.chart(), 4, &old, FixtureOutcomeKind::WitnessedFixture)?;
    unavailable(owner, map, &replay, &metadata()?, 4, phase)
}

/// Preserve a pre-spike projection, then advance only the principal through a
/// rejected quorum, its exact replay, a backward observation and the recovery fit.
/// # Errors
/// Reject an invalid exchange, enclosure, wrong refusal or failed admission.
/// # Panics
/// Reject lost rows, a wrong outward enclosure or a recovered obsolete decision.
fn dispute(
    owner: &mut FixturePhasePlanOwner<'_, '_>,
    map: &FixtureControllerClockMap,
    sources: &mut [Source; 3],
    sign: i8,
) -> TestResult {
    let ticks: i128 = i128::from(sign) << 30;
    let phase: f64 = f64::from(sign) / 4.0;
    let prior: [FixtureChartInterval<'_>; 3] = rows(sources, owner.chart(), 3)?;
    append(&mut sources[0], 3, ticks + SPIKE)?;
    let entries: [FixtureChartInterval<'_>; 3] = rows(sources, owner.chart(), 3)?;
    let first: &FixtureChartProjection<'_> = entries[0].projection();
    near(first.center_seconds(), phase + 1.0 / 32.0);
    near(first.phase_rate_seconds_per_second(), 3.0 / 320.0);
    near(
        first
            .tracking()
            .ok_or_else(|| io::Error::other("missing spike fit"))?
            .phase_seconds(),
        phase + 7.0 / 320.0,
    );
    assert_eq!(
        entries[0]
            .interval()
            .lower()
            .checked_sub(entries[1].interval().upper()),
        Some(232_783_870)
    );
    let split: FixtureChartBatch<'_, '_> = observed(
        owner.chart(),
        3,
        &entries,
        FixtureOutcomeKind::InsufficientAgreement,
    )?;
    unavailable(owner, map, &split, &metadata()?, 3, phase)?;
    unavailable(owner, map, &split, &metadata()?, 3, phase)?;
    let stale: FixtureChartBatch<'_, '_> = observed(
        owner.chart(),
        3,
        &prior,
        FixtureOutcomeKind::WitnessedFixture,
    )?;
    refused(
        &owner.receive_automatic_reference(&stale, &metadata()?, at(3, 3)?, map),
        FixturePrincipalError::BackwardObservation { index: 0 },
    )?;
    assert!(matches!(
        owner.issue_automatic(at(3, 3)?, map, FixturePhaseResidualPermission::Allow),
        Err(FixtureAutomaticError::NoDecision)
    ));
    for (time, delta) in [
        (4, -2 * SPIKE),
        (5, SPIKE),
        (6, RESIDUAL_Q32),
        (7, -2 * RESIDUAL_Q32),
        (8, RESIDUAL_Q32),
    ] {
        append(&mut sources[0], time, ticks + delta)?;
    }
    assert_eq!(sources[0].history.sample_count(), 9);
    assert_eq!(sources[0].history.auxiliary_count(), 0);
    Ok(())
}

/// Lease a saved roster at second two with two available updates.
/// # Errors
/// Reject a mismatched chart, cursor, profile or initial baseline.
fn controller<'producer, 'chart>(
    state: &'producer mut FixtureCombinationState,
    mapping: &'chart FixtureAffineChart,
    threshold: f64,
) -> TestResult<FixturePhasePlanOwner<'producer, 'chart>> {
    product_ok(FixturePhasePlanOwner::new(
        state,
        mapping,
        FixtureRateSettlementCursor::new(mapping, clocks()?, label(1)?),
        at(2, 2)?,
        profile(threshold, FixtureStepUpdateWindow::FirstUpdates(label(2)?))?,
        product_ok(FixturePhaseBaseline::new(0.0))?,
    ))
}

/// Independent continuations from the same no-effect event.
#[derive(Clone, Copy)]
enum Scenario {
    /// Same round after malformed metadata.
    Retry,
    /// New observation which still agrees at t=3.
    Agree,
    /// Principal absent, original population replayed, then one genuine update.
    Missing,
    /// Outlier, replay, stale projection, recovery and partial movement.
    Split,
}

/// Drive a single original producer through all effects for each sign.
/// # Errors
/// Propagate actual owner, delivery and fitted-history refusals.
/// # Panics
/// Reject wrong timing, stale issuance, extra rounds or refreshed peer evidence.
fn cycle(scenario: Scenario) -> TestResult {
    for sign in [-1_i8, 1] {
        let ticks: i128 = i128::from(sign) << 30;
        let phase: f64 = f64::from(sign) / 4.0;
        let mut sources: [Source; 3] = [fitted(11, ticks)?, fitted(12, ticks)?, fitted(13, ticks)?];
        let mapping: FixtureAffineChart = chart(0)?;
        let map: FixtureControllerClockMap = clock(&mapping, 0, 0.0)?;
        let entries: [FixtureChartInterval<'_>; 3] = rows(&sources, &mapping, 2)?;
        for row in &entries {
            near(row.projection().center_seconds(), phase + NOISE);
        }
        let mut state: FixtureCombinationState = producer(&entries, 3)?;
        let mut initial: FixturePhasePlanOwner<'_, '_> = controller(&mut state, &mapping, 0.5)?;
        let first: Request = issue(&mut initial, &map, &sources, 2, 1, phase)?;
        let mut owner: FixturePhasePlanOwner<'_, '_> = no_effect(initial, first, 2)?;
        let (rounds, latest): (u64, u64) = match scenario {
            Scenario::Retry => {
                retry(owner, &map, &sources, first)?;
                (1, 2)
            }
            Scenario::Agree | Scenario::Missing => {
                let time: u64 = if matches!(scenario, Scenario::Missing) {
                    omit(&mut owner, &map, &sources, phase)?;
                    8
                } else {
                    3
                };
                append(&mut sources[0], time, ticks)?;
                let next: Request = issue(&mut owner, &map, &sources, time, 2, phase)?;
                let settled: FixturePhasePlanOwner<'_, '_> = no_effect(owner, next, time)?;
                assert_eq!(settled.cursor().next_ordinal(), Some(label(3)?));
                (2, time)
            }
            Scenario::Split => {
                dispute(&mut owner, &map, &mut sources, sign)?;
                let restored: Request = issue(&mut owner, &map, &sources, 8, 2, phase)?;
                feedback(owner, &sources, restored, f64::from(sign))?;
                (2, 8)
            }
        };
        assert_eq!(state.emitted_rounds(), rounds);
        let principal: &FixturePrincipalState = state.principal_state();
        assert_eq!(principal.minimum().get(), 3);
        assert_eq!(principal.roster_len(), 3);
        assert_eq!(principal.principal(), Some(label(11)?));
        for (id, observed_at) in [(11, latest), (12, 2), (13, 2)] {
            let source: &FixturePrincipalSourceState = principal
                .source_state(label(id)?)
                .ok_or_else(|| io::Error::other("lost roster entry"))?;
            assert_eq!(
                source.latest_observed_at(),
                Some(at(observed_at, observed_at)?.monotonic())
            );
            assert!(!source.pending());
        }
    }
    Ok(())
}

/// Compare direct retry with a genuinely new agreeing observation at t=3.
/// # Errors
/// Propagate any controller refusal or missing settlement.
/// # Panics
/// Detect renewal or accidental loss of the original reference.
#[test]
fn retry_and_agreeing_update_keep_distinct_deadlines() -> TestResult {
    cycle(Scenario::Retry)?;
    cycle(Scenario::Agree)
}

/// Missing membership and unchanged replay cannot restore correction authority.
/// # Errors
/// Reject an unexpected branch through the actual owner.
/// # Panics
/// Detect an issue before genuine recovery or a substituted source.
#[test]
fn missing_principal_cannot_recover_by_replay() -> TestResult {
    cycle(Scenario::Missing)
}

/// Restore agreement on the same fitted sources and consume actual partial delivery.
/// # Errors
/// Reject unavailable history, unexpected receipt or lost continuation.
/// # Panics
/// Detect premature agreement, double credit or substitution of requested motion.
#[test]
fn disputed_majority_recovers_then_accounts_actual_delivery() -> TestResult {
    cycle(Scenario::Split)
}

/// Only 12 advances after 11 disappears. The tied best survivor has genuine
/// observation credit, so it can issue immediately if the saved minimum permits.
/// # Errors
/// Preserve real fit, admission, issue and settlement failures.
/// # Panics
/// Detect a changed quorum, wrong winner, lost pending credit or stale issue.
fn fresh_pair(sign: i8, minimum: usize) -> TestResult {
    let ticks: i128 = i128::from(sign) << 30;
    let phase: f64 = f64::from(sign) / 4.0;
    let mut sources: [Source; 3] = [fitted(11, ticks)?, fitted(12, ticks)?, fitted(13, ticks)?];
    let mapping: FixtureAffineChart = chart(0)?;
    let map: FixtureControllerClockMap = clock(&mapping, 0, 0.0)?;
    let initial: [FixtureChartInterval<'_>; 3] = rows(&sources, &mapping, 2)?;
    let mut state: FixtureCombinationState = producer(&initial, minimum)?;
    let mut first: FixturePhasePlanOwner<'_, '_> = controller(&mut state, &mapping, 0.5)?;
    let issued: Request = issue(&mut first, &map, &sources, 2, 1, phase)?;
    let mut owner: FixturePhasePlanOwner<'_, '_> = no_effect(first, issued, 2)?;
    let now: FixturePhaseNow = at(3, 3)?;
    let prior: [FixtureChartInterval<'_>; 3] = rows(&sources, &mapping, 3)?;
    append(&mut sources[1], 3, ticks)?;
    let entries: [FixtureChartInterval<'_>; 3] = rows(&sources, &mapping, 3)?;
    let batch: FixtureChartBatch<'_, '_> = product_ok(FixtureChartBatch::new(
        &mapping,
        now.monotonic(),
        &entries[1..],
    ))?;
    let geometry: FixtureChartSelection<'_, '_, '_> =
        product_ok(batch.select(product_ok(FixtureMinimum::new(minimum))?))?;
    assert_eq!(geometry.selection().minimum(), minimum);
    assert_eq!(geometry.selection().population(), 2);
    assert_eq!(geometry.selection().maximum_depth(), 2);
    assert!(geometry.selection().strict_majority());
    let strata: [FixturePrincipalStratum; 3] = metadata()?;
    let allowed: bool = minimum == 2;
    if allowed {
        assert_eq!(
            geometry.selection().outcome(),
            FixtureOutcomeKind::WitnessedFixture
        );
        accepted(
            product_ok(owner.receive_automatic_reference(&batch, &strata[1..], now, &map))?,
            2,
            FixtureAutomaticSelection::Phase,
        )?;
        let status: FixtureAutomaticStatus = historical(&owner, 2, 3, 12, phase)?;
        assert_eq!(status.selection(), FixtureAutomaticSelection::Phase);
        let second: Request = request(&mut owner, &map, now, false, phase)?;
        assert_eq!((second.round, second.ordinal), (label(2)?, label(2)?));
        assert_eq!(second.phase_rate, Some(phase / 8.0));
        assert_eq!(second.active_end, at(11, 35)?.active());
        assert_eq!(second.monotonic_end, at(11, 35)?.monotonic());
        let settled: FixturePhasePlanOwner<'_, '_> = no_effect(owner, second, 3)?;
        assert_eq!(settled.cursor().next_ordinal(), Some(label(3)?));
    } else {
        assert_eq!(minimum, 3);
        assert_eq!(
            geometry.selection().outcome(),
            FixtureOutcomeKind::InsufficientPopulation
        );
        unavailable(&mut owner, &map, &batch, &strata[1..], 3, phase)?;
        let regressed: FixtureChartBatch<'_, '_> = product_ok(FixtureChartBatch::new(
            &mapping,
            now.monotonic(),
            &prior[1..],
        ))?;
        refused(
            &owner.receive_automatic_reference(&regressed, &strata[1..], now, &map),
            FixturePrincipalError::BackwardObservation { index: 0 },
        )?;
        assert_eq!(owner.cursor().next_ordinal(), Some(label(2)?));
    }
    let principal: &FixturePrincipalState = state.principal_state();
    assert_eq!(principal.minimum().get(), minimum);
    assert_eq!(principal.roster_len(), 3);
    assert_eq!(principal.principal(), allowed.then_some(label(12)?));
    assert_eq!(state.emitted_rounds(), 1 + u64::from(allowed));
    for (id, time) in [(11, 2), (12, 3), (13, 2)] {
        let member: &FixturePrincipalSourceState = principal
            .source_state(label(id)?)
            .ok_or_else(|| io::Error::other("lost original roster member"))?;
        assert_eq!(
            member.latest_observed_at(),
            Some(at(time, time)?.monotonic())
        );
        assert_eq!(member.pending(), id == 12 && !allowed);
    }
    Ok(())
}

/// Change only the saved minimum between otherwise identical two-source observations.
/// # Errors
/// Propagate any lost control or failure of the expected refusal.
#[test]
fn fresh_survivor_cannot_lower_saved_quorum() -> TestResult {
    for sign in [-1_i8, 1] {
        fresh_pair(sign, 2)?;
        fresh_pair(sign, 3)?;
    }
    Ok(())
}

/// Inspect the same inputs on a separate producer after checking the real effect.
/// The three equal-noise fits each have phase variance 5c². Disagreement from
/// the principal contributes another (2×9 + 64)c²/7 to the combined variance.
/// # Errors
/// Preserve the actual combination error or missing emission.
/// # Panics
/// Reject a changed contributor, a raw-anchor mean or a substituted uncertainty.
fn check_supporters(
    entries: &[FixtureChartInterval<'_>; 3],
    chart: &FixtureAffineChart,
    batch: &FixtureChartBatch<'_, '_>,
    phase: f64,
) -> TestResult {
    let mut observer: FixtureCombinationState = producer(entries, 3)?;
    let outcome: FixtureChartCombinationOutcome<'_, '_, '_> =
        product_ok(observer.advance_chart(chart, batch, &metadata()?))?;
    assert_eq!(outcome.witness_count(), Some(3));
    assert_eq!(outcome.contributor_count(), Some(3));
    let combined: &FixtureChartCombinedEstimate<'_, '_, '_> = outcome
        .combined()
        .ok_or_else(|| io::Error::other("missing three-source estimate"))?;
    assert!(
        combined
            .supporters()
            .eq([label(11)?, label(12)?, label(13)?])
    );
    near(combined.phase_seconds(), phase);
    near(combined.phase_rate_seconds_per_second(), 0.0);
    near(
        combined.phase_standard_deviation_seconds(),
        (117.0_f64 / 7.0).sqrt() * NOISE,
    );
    near(combined.rate_standard_deviation_seconds_per_second(), NOISE);
    near(
        combined.tracking_skew_seconds_per_second(),
        4.0 * NOISE / 3.0_f64.sqrt(),
    );
    Ok(())
}

/// At second two reciprocal distances give 4:2:1 and magnitude 1026c.
/// Equal weights give 1027⅔c and would cross the strict 1026½c Step limit.
/// # Errors
/// Preserve projection, physical selection, settlement and reissue failures.
/// # Panics
/// Reject a wrong branch or a residual based on requested motion.
fn weighted_cycle(sign: i8) -> TestResult {
    let scale: f64 = f64::from(sign);
    let tick: i128 = i128::from(sign) * RESIDUAL_Q32;
    let mapping: FixtureAffineChart = chart(0)?;
    let map: FixtureControllerClockMap = clock(&mapping, 0, 0.0)?;
    let entries: [FixtureChartInterval<'_>; 3] = [
        enclosure(&fitted(11, 1024 * tick)?, &mapping, 2, 8.0 * NOISE)?,
        enclosure(&fitted(12, 1027 * tick)?, &mapping, 2, 16.0 * NOISE)?,
        enclosure(&fitted(13, 1032 * tick)?, &mapping, 2, 32.0 * NOISE)?,
    ];
    for (entry, (units, distance)) in
        entries
            .iter()
            .zip([(1024.0, 8.0), (1027.0, 16.0), (1032.0, 32.0)])
    {
        let row: &FixtureChartProjection<'_> = entry.projection();
        let fitted_phase: f64 = scale * units * NOISE;
        near(row.center_seconds(), fitted_phase + NOISE);
        near(row.source_projection().distance_seconds(), distance * NOISE);
        near(
            row.tracking()
                .ok_or_else(|| io::Error::other("missing weighted fit"))?
                .phase_seconds(),
            fitted_phase,
        );
        near(row.phase_rate_seconds_per_second(), 0.0);
    }
    let batch: FixtureChartBatch<'_, '_> =
        observed(&mapping, 2, &entries, FixtureOutcomeKind::WitnessedFixture)?;
    let mut state: FixtureCombinationState = producer(&entries, 3)?;
    let mut owner: FixturePhasePlanOwner<'_, '_> =
        controller(&mut state, &mapping, 2053.0 / 8192.0)?;
    let start: FixturePhaseNow = at(2, 2)?;
    accepted(
        product_ok(owner.receive_automatic_reference(&batch, &metadata()?, start, &map))?,
        1,
        FixtureAutomaticSelection::Phase,
    )?;
    let phase: f64 = scale * 513.0 / 2048.0;
    let status: FixtureAutomaticStatus = historical(&owner, 1, 2, 11, phase)?;
    assert_eq!(status.selection(), FixtureAutomaticSelection::Phase);
    let error: f64 = status
        .intent_error()
        .ok_or_else(|| io::Error::other("missing intent bound"))?;
    assert!((0.0..NOISE / 2.0).contains(&error));
    let first: Request = request(&mut owner, &map, start, false, phase)?;
    assert_eq!((first.round, first.ordinal), (label(1)?, label(1)?));
    assert_eq!(first.phase_rate, Some(scale * 513.0 / 16384.0));
    assert_eq!(first.active_end, at(10, 34)?.active());
    assert_eq!(first.monotonic_end, at(10, 34)?.monotonic());

    // Two seconds at 3/256 deliver 96c, leaving 930c over six seconds.
    let end: FixturePhaseNow = at(4, 4)?;
    let mut retired: FixturePhaseRetirement<'_> =
        cancelled(owner, first.ordinal, start, end, scale * 3.0 / 256.0)?;
    let residual: f64 = scale * 465.0 / 2048.0;
    let remaining: FixtureAutomaticStatus = retired
        .automatic_status()
        .ok_or_else(|| io::Error::other("lost residual"))?;
    assert_eq!(remaining.intent_point(), Some(residual));
    assert_eq!(remaining.predicted_point(), Some(residual));
    assert_eq!(retired.remaining_phase_seconds(), Some(residual));
    near(
        product_ok(retired.replacement())?.phase_at_reference_seconds(),
        scale * 3.0 / 128.0,
    );
    let mut resumed: FixturePhasePlanOwner<'_, '_> =
        product_ok(retired.resume(end, FixturePhaseResidualPermission::Allow))?;
    let rebound: FixtureControllerClockMap = clock(resumed.chart(), 4, scale * 3.0 / 128.0)?;
    let second: Request = request(&mut resumed, &rebound, end, false, residual)?;
    assert_eq!((second.round, second.ordinal), (first.round, label(2)?));
    assert_eq!(second.phase_rate, Some(scale * 155.0 / 4096.0));
    assert_eq!(second.active_end, first.active_end);
    assert_eq!(second.monotonic_end, first.monotonic_end);
    let settled: FixturePhasePlanOwner<'_, '_> = no_effect(resumed, second, 4)?;
    assert_eq!(
        settled
            .automatic_status()
            .and_then(|s: FixtureAutomaticStatus| s.remaining_updates()),
        Some(1)
    );
    assert_eq!(state.emitted_rounds(), 1);
    check_supporters(&entries, &mapping, &batch, phase)
}

/// Exercise both clock directions with unequal agreeing fits and distances.
/// # Errors
/// Preserve the first unexpected controller outcome.
#[test]
fn unequal_distances_drive_physical_intent_and_residual() -> TestResult {
    weighted_cycle(-1)?;
    weighted_cycle(1)
}
