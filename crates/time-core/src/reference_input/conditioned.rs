// SPDX-License-Identifier: GPL-2.0-only
//! A single ordered, controlled catalogue and its reference receiver.
//!
//! The projected agreement stays borrowed until the caller closes under its
//! original authority. The receiver accepts only the identical mathematical
//! chart with no translation. Clock and mapping generations are its source
//! frame and generation. Neither tag proves ownership of a physical clock.
//! Only a complete ordered pass may lend its actual final state to the
//! finite phase planner. No affine refit, second ranking or clock read occurs.

use std::{fmt, num::NonZeroU64};

use garde::Validate;
use time_domain::{MonotonicDurationNs, MonotonicNs};

use super::{
    FixtureCorrectionFeedback, FixtureReferenceInputError as Refusal, FixtureReferenceInputState,
    FixtureReferenceReadiness, reference_chart_identity,
};
use crate::{
    ExactObservationRow, FixtureAffineChart, FixtureChartDomain, FixtureChartError,
    FixtureChartFrames, FixtureConditionedAgreement, FixtureConditionedCombination,
    FixtureConditionedCombinationError as Failure, FixtureConditionedCombinationParameters,
    FixtureConditionedFrequency, FixtureConditionedRefresh, FixturePrincipalStratum,
    FixtureReferenceUpdate, FixtureSeriesDeclaration,
    conditioned_fit::history::agreement::ProjectionWindow,
};

/// Original reference provenance. The sibling estimate retains its measured
/// deviations, tracking skew, arithmetic errors and conditional displacement.
/// A copy records an admission and cannot be fed back as a producer.
#[derive(Clone, Copy)]
#[must_use = "a conditioned emission is historical, not issuance authority"]
pub struct FixtureConditionedEmission {
    /// Original ordered comparison, not a count of successful updates.
    round: NonZeroU64,
    /// Exact principal observation, including association, path and half tick.
    newest: ExactObservationRow,
    /// Original trailing capture, distinct from the observation midpoint.
    received: MonotonicNs,
    /// Common coordinate of the fitted estimate.
    projected: MonotonicNs,
    /// Final checked instant, without re-evaluating the estimate.
    closed: MonotonicNs,
    /// Actual age at close, never reset by a switch or projection.
    age: MonotonicDurationNs,
    /// Unchanged coordinate mapping and its exact common domain.
    frames: FixtureChartFrames,
    /// Includes the original common displacement reference.
    domain: FixtureChartDomain,
}

impl fmt::Debug for FixtureConditionedEmission {
    /// Hide all timing, labels and source data.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureConditionedEmission { .. }")
    }
}

impl PartialEq for FixtureConditionedEmission {
    /// Compare the exact provenance and all admitted observation bits.
    fn eq(&self, other: &Self) -> bool {
        let Self {
            round,
            newest,
            received,
            projected,
            closed,
            age,
            frames,
            domain,
        } = self;
        *round == other.round
            && newest.same_input(&other.newest)
            && *received == other.received
            && *projected == other.projected
            && *closed == other.closed
            && *age == other.age
            && *frames == other.frames
            && *domain == other.domain
    }
}
impl Eq for FixtureConditionedEmission {}

impl FixtureConditionedEmission {
    /// Original one-based comparison ordinal of this earned emission.
    #[must_use]
    pub const fn emitted_round(&self) -> NonZeroU64 {
        self.round
    }

    /// Most recent original row on the selected association.
    #[must_use]
    pub const fn newest_row(&self) -> &ExactObservationRow {
        &self.newest
    }

    /// Original receive instant of the selected observation.
    #[must_use]
    pub const fn received_at(&self) -> MonotonicNs {
        self.received
    }

    /// Actual common evaluation time of the combined phase and rate.
    #[must_use]
    pub const fn projected_at(&self) -> MonotonicNs {
        self.projected
    }

    /// Instant at which the complete population was last checked.
    #[must_use]
    pub const fn closed_at(&self) -> MonotonicNs {
        self.closed
    }

    /// Age from the original capture to the guarded close.
    #[must_use]
    pub const fn evidence_age(&self) -> MonotonicDurationNs {
        self.age
    }

    /// Checked source and target labels, without native authority.
    #[must_use]
    pub const fn frames(&self) -> FixtureChartFrames {
        self.frames
    }

    /// Original common mathematical domain.
    #[must_use]
    pub const fn domain(&self) -> FixtureChartDomain {
        self.domain
    }
}

/// One transition in progress. Only the scoring owner can produce it.
/// The caller must retain the original slots, revisions and live authority
/// through close. Dropping this value abandons the entire sequence.
#[must_use = "close this comparison under the original guards or abandon the sequence"]
pub struct FixturePendingReference<'step, 'chart> {
    /// Same readiness state from first acquisition through every renewal.
    receiver: FixtureReferenceInputState<'chart>,
    /// Actual allocation of this comparison, supplied by the source owner.
    chart: &'step FixtureAffineChart,
    /// Full population, including dissenting observations.
    agreement: &'step FixtureConditionedAgreement<'step, 'step>,
    /// Departing numerical terms for this handoff alone. Absent on the
    /// initial comparison and on replacement of an unmeasured position.
    outgoing: Option<ProjectionWindow>,
    /// Actual consumed transition, never reconstructed from a report.
    scores: FixtureConditionedRefresh,
}

/// Single non-cloneable producer and receiver after the guarded close.
/// New credit requires advancing the same state with the next association.
#[must_use = "retain the original reference owner through ordered renewal"]
pub struct FixtureCatalogueReference<'chart> {
    /// Existing monotone readiness and exact chart identity.
    receiver: FixtureReferenceInputState<'chart>,
    /// Sole owner of source credit, estimate and any learned model.
    scores: FixtureConditionedRefresh,
    /// Lower bound for the next acquisition, even after a round without credit.
    closed: MonotonicNs,
    /// Only this transition's earned reference, never a carried forecast.
    emission: Option<FixtureConditionedEmission>,
}

impl fmt::Debug for FixturePendingReference<'_, '_> {
    /// Hide the staged work and original population.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixturePendingReference { .. }")
    }
}

impl fmt::Debug for FixtureCatalogueReference<'_> {
    /// Hide history, declarations and reference status.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureCatalogueReference { .. }")
    }
}

impl<'chart> FixtureReferenceInputState<'chart> {
    /// Begin one ordered catalogue on the actual source chart. The source
    /// owner binds the original monotonic origin, chart and gap identities
    /// before comparison and must check them again through publication.
    /// # Errors
    /// Preserve the original catalogue, principal and combination failures.
    pub fn prepare_catalogue<'step>(
        self,
        chart: &'step FixtureAffineChart,
        agreement: &'step FixtureConditionedAgreement<'step, 'step>,
        settings: FixtureConditionedCombinationParameters,
        strata: &[FixturePrincipalStratum],
        gaps: &[Option<FixtureSeriesDeclaration>],
    ) -> Result<FixturePendingReference<'step, 'chart>, Failure> {
        Ok(FixturePendingReference {
            receiver: self,
            chart,
            agreement,
            outgoing: None,
            scores: agreement.begin_catalogue_refresh(settings, strata, gaps)?,
        })
    }
}

impl<'chart> FixtureCatalogueReference<'chart> {
    /// Carry feedback forward on the same receiver. Earlier results remain historical.
    pub fn receive_feedback(
        &mut self,
        feedback: FixtureCorrectionFeedback,
    ) -> FixtureReferenceReadiness {
        self.receiver.receive_feedback(feedback)
    }

    /// Renew only the next position. Its first exact midpoint must reach
    /// the previous close, including when that round emitted no estimate.
    /// Losing authority abandons this acquisition.
    /// # Errors
    /// Reject an invalid replacement or a failed ordered calculation.
    pub fn advance<'step>(
        self,
        chart: &'step FixtureAffineChart,
        agreement: &'step FixtureConditionedAgreement<'step, 'step>,
        strata: &[FixturePrincipalStratum],
    ) -> Result<FixturePendingReference<'step, 'chart>, Failure> {
        self.replace(chart, agreement, strata, None)
    }

    /// Withhold only the next position on a complete, authenticated
    /// contradiction. The caller must verify the original receipts, clock,
    /// issuer and leading send, and hold all guards through close. No new
    /// observation is credited. Other pending observations can still earn
    /// a reference. Failure consumes this ordered acquisition.
    /// # Errors
    /// Refuse a changed declaration, stale evidence, a send before the
    /// previous close, a missing live neighbor or a failed calculation.
    pub fn advance_unmeasured<'step>(
        self,
        chart: &'step FixtureAffineChart,
        agreement: &'step FixtureConditionedAgreement<'step, 'step>,
        strata: &[FixturePrincipalStratum],
        declaration: FixtureSeriesDeclaration,
        sent: MonotonicNs,
    ) -> Result<FixturePendingReference<'step, 'chart>, Failure> {
        self.replace(chart, agreement, strata, Some((declaration, sent)))
    }

    /// Stage the original receiver and outgoing projection once per turn.
    /// # Errors
    /// Preserve the ordered score owner's first refusal without fallback.
    fn replace<'step>(
        self,
        chart: &'step FixtureAffineChart,
        agreement: &'step FixtureConditionedAgreement<'step, 'step>,
        strata: &[FixturePrincipalStratum],
        withheld: Option<(FixtureSeriesDeclaration, MonotonicNs)>,
    ) -> Result<FixturePendingReference<'step, 'chart>, Failure> {
        Ok(FixturePendingReference {
            receiver: self.receiver,
            chart,
            agreement,
            outgoing: self.scores.outgoing_projection(),
            scores: self
                .scores
                .advance_after(agreement, strata, self.closed, withheld)?,
        })
    }

    /// Historical scores and the original estimate, if one was earned.
    pub const fn observation(&self) -> FixtureReferenceUpdate {
        self.scores.observation()
    }

    /// Borrow the admitted numerical value with its unmodified uncertainties.
    #[must_use]
    pub const fn estimate(&self) -> Option<&FixtureConditionedCombination> {
        self.scores.estimate()
    }

    /// Only a newly earned reference has provenance for this transition.
    #[must_use]
    pub const fn emission(&self) -> Option<&FixtureConditionedEmission> {
        self.emission.as_ref()
    }

    /// Optional frequency result. A rejected update may retain an older model.
    #[must_use]
    pub const fn frequency(&self) -> Option<&FixtureConditionedFrequency> {
        self.scores.frequency()
    }
}

/// Actual transition and the final observation, never independent scalar inputs.
struct Closing<'value> {
    /// The full staged roster, credit, chart and monotone receiver.
    pending: &'value FixturePendingReference<'value, 'value>,
    /// One original, checked same-domain closing sample.
    at: MonotonicNs,
}

/// Admit a genuine emission independently of any optional model update.
/// # Errors
/// Reject a stale receiver, foreign chart, translation, unsupported domain
/// or crossed producer fields. No payload or statistical data is logged.
fn admit(value: &Closing<'_>) -> Result<Option<FixtureConditionedEmission>, Refusal> {
    let staged: &FixturePendingReference<'_, '_> = value.pending;
    let chart: &FixtureAffineChart = staged.chart;
    reference_chart_identity(&staged.receiver, chart)?;
    if chart.phase_at_reference_seconds() != 0.0
        || chart.rate_seconds_per_second() != 0.0
        || chart.phase_coefficient_roundoff_seconds() != 0.0
        || chart.rate_coefficient_roundoff_seconds_per_second() != 0.0
    {
        return Err(Refusal::NonIdentityChart);
    }
    for view in staged.agreement.views() {
        view.check_reference_chart(chart)
            .map_err(|source: FixtureChartError| Refusal::Projection { source })?;
    }
    if value.at > chart.domain().end() {
        return Err(Refusal::Projection {
            source: FixtureChartError::QueryOutsideDomain,
        });
    }
    let scores: &FixtureConditionedRefresh = &staged.scores;
    let update: FixtureReferenceUpdate = scores.observation();
    if !update.kind().reference_ready() {
        return match update.estimate() {
            None => Ok(None),
            Some(_) => Err(Refusal::ValidationInvariant),
        };
    }
    let estimate: &FixtureConditionedCombination = update.estimate().ok_or(Refusal::NotReady)?;
    if Some(estimate.principal_position()) != update.principal_position() {
        return Err(Refusal::ValidationInvariant);
    }
    let (newest, received): (&ExactObservationRow, MonotonicNs) = scores
        .reference_origin()
        .ok_or(Refusal::ValidationInvariant)?;
    let projected: MonotonicNs = scores.evaluated_at();
    if received > projected || projected > value.at {
        return Err(Refusal::ValidationInvariant);
    }
    Ok(Some(FixtureConditionedEmission {
        round: scores
            .comparison_round()
            .map_err(|_: Failure| Refusal::ValidationInvariant)?,
        newest: *newest,
        received,
        projected,
        closed: value.at,
        age: value
            .at
            .duration_since(received)
            .map_err(|_: time_domain::DomainError| Refusal::ValidationInvariant)?,
        frames: chart.frames(),
        domain: chart.domain(),
    }))
}

/// Validate the single borrowed transition and closing coordinate as a unit.
#[derive(Validate)]
struct RawClosing<'value> {
    /// Check one relationship on the actual borrowed producer.
    #[garde(custom(|value: &Closing<'_>, (): &()| {
        admit(value).map(|_| ()).map_err(|_| garde::Error::new("invalid conditioned reference"))
    }))]
    value: Closing<'value>,
}

/// Terminal use of one loan, independent of the observer's return value.
/// Preserves the predecessor disposition and optional historical estimate.
/// Neither is correction permission.
#[derive(Eq, PartialEq)]
#[must_use = "reconcile the original chart before releasing catalogue custody"]
#[expect(
    clippy::large_enum_variant,
    reason = "Keep the fixed closing forecast inline. Reconciliation after an acknowledged movement must not require allocation."
)]
pub enum FixtureTerminalFeedback {
    /// The loan ended without issuance or independent retirement.
    Unissued,
    /// Authority was lost before issuance. No ordinal was spent, but this
    /// chart cannot be reused for a new observation or proposal.
    RetiredBeforeIssue {
        /// The first stop, conflict or generation loss on this loan.
        reason: super::FixturePhaseRetirementReason,
    },
    /// An issued operation has no admitted terminal record.
    Unsettled,
    /// One terminal record consumed the original ordinal. A retired
    /// controller can still account for delivery, including no effect.
    Settled {
        /// Operation actually consumed, including no effect and unknown delivery.
        ordinal: NonZeroU64,
        /// Actual acknowledgement on the original monotonic coordinate.
        observed_at: MonotonicNs,
        /// Composed frames only after successful translation of a known
        /// interval. These labels alone cannot authorize a new measurement.
        replacement: Option<FixtureChartFrames>,
        /// The actual old chart after receipt, even on failed replacement.
        readiness: FixtureReferenceReadiness,
        /// The first independent stop, conflict or generation change.
        retirement: Option<super::FixturePhaseRetirementReason>,
        /// Attempted only for a known movement without independent retirement.
        /// Calculation failure leaves consumption and chart change intact.
        prediction: Option<Result<crate::FixtureSettledPrediction, crate::FixtureFrequencyError>>,
    },
}

impl fmt::Debug for FixtureTerminalFeedback {
    /// Classify the outcome without disclosing timing, chart or operation labels.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Unissued => "Unissued",
            Self::RetiredBeforeIssue { .. } => "RetiredBeforeIssue { .. }",
            Self::Unsettled => "Unsettled",
            Self::Settled { .. } => "Settled { .. }",
        })
    }
}

/// Independent historical returns of one guarded loan. Inspecting a historical
/// rate receipt cannot create, clone or satisfy the optional continuation.
#[must_use = "account for the movement and reconcile any continuation under the original gates"]
pub struct FixtureCatalogueAccounting {
    /// Consumable historical sequence custody, exclusively from retirement.
    pub handoff: Option<crate::FixtureCatalogueHandoff>,
    /// Present only after a rate receipt passed admission on this loan.
    pub receipt: Option<crate::FixtureRateReceipt>,
    /// First explicit controller withdrawal on this loan. An unanswered
    /// request stays spent even if authority ended before any reply.
    pub retirement: Option<super::FixturePhaseRetirementReason>,
}

impl fmt::Debug for FixtureCatalogueAccounting {
    /// Neither loan availability nor numerical results belong in diagnostics.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureCatalogueAccounting { .. }")
    }
}

impl<'chart> FixturePendingReference<'_, 'chart> {
    /// Check the outgoing midpoint's horizon and aged distance at this
    /// replacement's closing instant. The ordered advance has already
    /// matched the distance ceiling. No predecessor, no measured input
    /// or any numerical refusal leaves voluntary delay unsupported.
    /// A closing sample cannot predate the new comparison.
    /// This does not close the new agreement or check external leases.
    #[must_use]
    pub fn replaced_projection_covers(&self, closing: MonotonicNs) -> bool {
        let Some(prior): &Option<ProjectionWindow> = &self.outgoing else {
            return false;
        };
        let Some(limit): Option<crate::FixtureRootDistanceLimit> = self.agreement.distance_limit()
        else {
            return false;
        };
        closing >= self.scores.evaluated_at() && prior.check_at(closing, Some(limit)).is_ok()
    }

    /// End the entire ordered pass at its final replacement. Close once
    /// at the guarded instant, then lend the producer to one synchronous
    /// consumer. Neither an earlier estimate nor a stored report suffices.
    /// The acquisition owner must hold its external guards through the
    /// consumer and reconcile the returned feedback before releasing them.
    /// Only an unretired loan with no issuance or proof of no effect can
    /// preserve the predecessor. Neither permits another issue from this close.
    /// # Errors
    /// Reject a prefix, a measurement-only confirmation or a failed close
    /// before lending the producer. A refusal cannot refund the comparison.
    pub fn finish<T>(
        self,
        at: MonotonicNs,
        consume: impl for<'producer> FnOnce(FixtureTerminalReference<'producer, 'chart>) -> T,
    ) -> Result<(T, FixtureTerminalFeedback), Failure> {
        let (value, feedback): (T, FixtureTerminalFeedback) = self.close_loan(at, None, consume)?;
        Ok((value, feedback))
    }

    /// Lend the terminal producer as in [`Self::finish`], with explicit
    /// custody of a possible catalogue continuation. The new value can
    /// come only from retirement of this loan. A callback return value
    /// supplies no operation authority. Hold the same catalogue locks and
    /// reconcile feedback and transfer together before releasing them.
    /// # Errors
    /// Preserve the roster and closing refusals of [`Self::finish`].
    pub fn finish_with_handoff(
        self,
        at: MonotonicNs,
        consume: impl for<'producer> FnOnce(FixtureTerminalReference<'producer, 'chart>),
    ) -> Result<
        (
            FixtureTerminalFeedback,
            Option<crate::FixtureCatalogueHandoff>,
        ),
        Failure,
    > {
        let (feedback, accounting): (FixtureTerminalFeedback, FixtureCatalogueAccounting) =
            self.finish_with_accounting(at, consume)?;
        Ok((feedback, accounting.handoff))
    }

    /// As in [`Self::finish_with_handoff`], retain the observed effect even
    /// if retirement, chart composition or prediction prevents continuation.
    /// Reconcile these outputs together under the original guards. An issued
    /// operation without a receipt has unresolved effect, never inferred zero.
    /// # Errors
    /// Preserve closing refusals before the controlled loan starts.
    pub fn finish_with_accounting(
        self,
        at: MonotonicNs,
        consume: impl for<'producer> FnOnce(FixtureTerminalReference<'producer, 'chart>),
    ) -> Result<(FixtureTerminalFeedback, FixtureCatalogueAccounting), Failure> {
        let mut slot: FixtureCatalogueAccounting = FixtureCatalogueAccounting {
            handoff: None,
            receipt: None,
            retirement: None,
        };
        let ((), feedback): ((), FixtureTerminalFeedback) =
            self.close_loan(at, Some(&mut slot), consume)?;
        Ok((feedback, slot))
    }

    /// Keep the return channel private to the actual closing producer.
    /// # Errors
    /// Refuse before lending a partial or ineligible staged result.
    fn close_loan<T>(
        self,
        at: MonotonicNs,
        slot: Option<&mut FixtureCatalogueAccounting>,
        consume: impl for<'producer> FnOnce(FixtureTerminalReference<'producer, 'chart>) -> T,
    ) -> Result<(T, FixtureTerminalFeedback), Failure> {
        self.scores.require_terminal_catalogue()?;
        let FixtureCatalogueReference {
            receiver,
            mut scores,
            closed,
            emission,
        } = self.close(at)?;
        let mut feedback: FixtureTerminalFeedback = FixtureTerminalFeedback::Unissued;
        let observed: T = consume(FixtureTerminalReference {
            feedback: &mut feedback,
            slot,
            receiver,
            scores: &mut scores,
            closed,
            emission: emission.as_ref(),
        });
        Ok((observed, feedback))
    }

    /// Inspect the staged choice without receiving or consuming another input.
    pub const fn observation(&self) -> FixtureReferenceUpdate {
        self.scores.observation()
    }

    /// Close the last replacement of the first catalogue renewal under the
    /// original guards. Give up the terminal loan and retain the same receiver
    /// for one more ordered measurement of each original position. Advance
    /// from position zero on the unchanged chart using [`FixtureCatalogueReference::advance`].
    /// The extra pass can only close for observation.
    /// # Errors
    /// Preserve [`Self::close`] errors. Refuse an incomplete or repeated renewal.
    pub fn close_for_renewal(
        self,
        at: MonotonicNs,
    ) -> Result<FixtureCatalogueReference<'chart>, Failure> {
        let mut next: FixtureCatalogueReference<'chart> = self.close(at)?;
        next.scores.confirm_catalogue()?;
        Ok(next)
    }

    /// Check every original and close exactly once. The caller must hold all
    /// external guards continuously through this call. A late refusal drops
    /// the staged state, including any uncommitted numerical update.
    /// # Errors
    /// Preserve full-population, forecast and receiver errors without fallback.
    pub fn close(mut self, at: MonotonicNs) -> Result<FixtureCatalogueReference<'chart>, Failure> {
        self.agreement
            .check_closing_time(at)
            .map_err(Failure::Closing)?;
        self.scores.close_frequency(at)?;
        let raw: RawClosing<'_> = RawClosing {
            value: Closing { pending: &self, at },
        };
        let validated: Result<(), garde::Report> = raw.validate();
        let emission: Option<FixtureConditionedEmission> =
            admit(&raw.value).map_err(Failure::Reference)?;
        validated.map_err(|_: garde::Report| Failure::Reference(Refusal::ValidationInvariant))?;
        Ok(FixtureCatalogueReference {
            receiver: self.receiver,
            scores: self.scores,
            closed: at,
            emission,
        })
    }
}

/// A live loan of the terminal score owner and its original readiness.
/// Copying its historical observations never creates another loan.
#[must_use = "consume the terminal reference once or end this pass"]
pub struct FixtureTerminalReference<'producer, 'chart> {
    /// Remains at the original close even if an issued owner is forgotten.
    pub(super) feedback: &'producer mut FixtureTerminalFeedback,
    /// Optional exclusive return route. Only this loan's retirement may fill it.
    pub(super) slot: Option<&'producer mut FixtureCatalogueAccounting>,
    /// The receiver checked during this exact close, moved into the controller.
    pub(super) receiver: FixtureReferenceInputState<'chart>,
    /// Retain the actual producer without a second copy of the roster.
    pub(super) scores: &'producer mut FixtureConditionedRefresh,
    /// Actual closing sample, including when no reference was earned.
    pub(super) closed: MonotonicNs,
    /// The original selected row remains distinct from the last replacement.
    pub(super) emission: Option<&'producer FixtureConditionedEmission>,
}

impl fmt::Debug for FixtureTerminalReference<'_, '_> {
    /// Hide all timing, chart and source identities.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureTerminalReference { .. }")
    }
}

impl FixtureTerminalReference<'_, '_> {
    /// Return the original closing sample without a new clock observation.
    #[must_use]
    pub const fn closed_at(&self) -> MonotonicNs {
        self.closed
    }

    /// Inspect the sole newly earned reference, if any.
    #[must_use]
    pub const fn emission(&self) -> Option<&FixtureConditionedEmission> {
        self.emission
    }

    /// Borrow the original conditioned scalars with distinct uncertainties.
    #[must_use]
    pub const fn estimate(&self) -> Option<&FixtureConditionedCombination> {
        self.scores.estimate()
    }

    /// Preserve the same optional model history independently of phase use.
    #[must_use]
    pub const fn frequency(&self) -> Option<&FixtureConditionedFrequency> {
        self.scores.frequency()
    }
}
