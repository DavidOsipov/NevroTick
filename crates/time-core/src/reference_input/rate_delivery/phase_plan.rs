/*
  chronyd/chronyc - Programs for keeping computer clocks accurate.

 **********************************************************************
 * Copyright (C) Miroslav Lichvar  2014-2015
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of version 2 of the GNU General Public License as
 * published by the Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License along
 * with this program; if not, write to the Free Software Foundation, Inc.,
 * 51 Franklin Street, Fifth Floor, Boston, MA  02110-1301, USA.
 *
 **********************************************************************

  =======================================================================

*/
/*
Original reference.c notice for the adaptive correction-area rule:
Copyright (C) Richard P. Curnow  1997-2003
Copyright (C) Miroslav Lichvar  2009-2018, 2020, 2022
Copyright (C) Andy Fiddaman  2024

This program is free software; you can redistribute it and/or modify
it under the terms of version 2 of the GNU General Public License as
published by the Free Software Foundation.

This program is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
General Public License for more details.

You should have received a copy of the GNU General Public License along
with this program; if not, write to the Free Software Foundation, Inc.,
51 Franklin Street, Fifth Floor, Boston, MA 02110-1301, USA.
*/
// SPDX-License-Identifier: GPL-2.0-only
//! Owning finite modeled phase obligations, adapted from Chrony 4.9 accounting.
//!
//! David Osipov with AI assistance, 8 November 2026: the achieved-total-minus-base
//! accounting order is adapted from `sys_generic.c`. This is a modified pure Rust
//! fixture, not a clean-room claim or a translation of the native controller.
//! One exclusive producer lease and persistent cursor prevent local duplicate
//! issuance. Known delivery commits before any replacement failure. No retained heap state,
//! clocks, I/O, actual acknowledgement or physical mapping is supplied here.
//! Failed Garde admission may allocate its bounded temporary validation report.
//!
//! 10 November 2026: stable-base requests extend this same exclusive owner. The
//! reference/local/sys_generic requested-to-achieved feedback chain remains the
//! Chrony 4.9 provenance; the explicit affine conversion is displacement-rate
//! algebra in Core units, not a copy of upstream ppm or incremental dfreq units.
//! A request alone never changes the known baseline, chart, estimator or clock.
//!
//! 13 November 2026: the opt-in adaptive horizon follows reference.c's
//! get_correction_rate/REF_SetReference and sys_generic.c's update_slew at the
//! pinned Chrony 4.9 revision. Its explicit active-time adaptation selects a
//! computed correction time constant independently of original permission
//! deadlines. It supplies no native timer heuristics, defaults or clock mapping.

use std::{fmt, num::NonZeroU64};

use garde::Validate;
use time_domain::{ActiveAwakeDurationNs, ActiveAwakeNs, MonotonicDurationNs, MonotonicNs};

use super::{
    FixtureFrequencyAdmission, FixtureFrequencyClockAssociation, FixtureFrequencyError,
    FixtureFrequencyHistory, FixtureFrequencyProfile, FixtureFrequencyProjection, FixtureRateClock,
    FixtureRateClockContext, FixtureRateCursorStatus, FixtureRateDeliveryError,
    FixtureRateSettlement, FixtureRateSettlementCursor, FixtureRateSettlementKind,
    FixtureReferenceInputState, frequency_prior::FrequencyState,
};
use crate::{
    FixtureAffineChart, FixtureChartBatch, FixtureChartCombinationError, FixtureChartDomain,
    FixtureChartError, FixtureChartFrames, FixtureCombinationState, FixtureConditionedCombination,
    FixtureConditionedEmission, FixtureConditionedRefresh, FixtureContext,
    FixtureFrequencyNumericError, FixturePrincipalStratum, FixtureReferenceInputError,
    FixtureTerminalFeedback, FixtureTerminalReference,
    regression::{
        BaselineOperands, BaselineRequest, FixturePhaseNumericError, PhaseDebt, PhaseRates,
        check_active_ratio_span,
    },
};

/// The only constructor and rebinding owner for declared clock segments.
mod clock_map;
#[cfg(test)]
use clock_map::controller_map_rule;
use clock_map::{ControllerClockRelation, rebound_baseline_map};
pub use clock_map::{FixtureControllerClockMap, FixtureControllerClockMapInput};

/// Checked adaptive-horizon parameters and numerical policy share one private owner.
mod adaptive;

use adaptive::{AdaptiveArea, adaptive_error, adaptive_profile_valid};
pub use adaptive::{FixtureAdaptiveHorizonError, FixtureAdaptiveHorizonProfile};

/// Matched finite step operations share this owner's operation and transfer custody.
mod step;

/// Opt-in physical intent and the finite reference-update selector.
mod automatic;
use automatic::{AutomaticState, CorrectionDebt, ReferencePreparation, SourceLine};
pub use automatic::{
    FixtureAutomaticCorrectionProfile, FixtureAutomaticError, FixtureAutomaticPhaseProposal,
    FixtureAutomaticProposal, FixtureAutomaticReferenceAdmission, FixtureAutomaticSelection,
    FixtureAutomaticStatus, FixtureAutomaticStepProposal, FixtureStepUpdateWindow,
};

pub use step::{
    FixtureStepCompletion, FixtureStepDirections, FixtureStepError, FixtureStepFeedback,
    FixtureStepLimits, FixtureStepProposal, FixtureStepRetirement, FixtureStepSettlement,
};

/// Typed fixture readings; their context is asserted, never a clock supplier.
#[derive(Clone, Copy)]
pub struct FixturePhaseNow {
    /// Caller-asserted association shared by these two independent clock readings.
    context: FixtureRateClockContext,
    /// Supplied active-awake nanoseconds; only same-domain ordering is checked.
    active: ActiveAwakeNs,
    /// Supplied monotonic nanoseconds, never substituted for elapsed delivery.
    monotonic: MonotonicNs,
}

impl FixturePhaseNow {
    /// Retain already unit-tagged readings; current ordering belongs to receivers.
    #[must_use]
    pub const fn new(
        context: FixtureRateClockContext,
        active: ActiveAwakeNs,
        monotonic: MonotonicNs,
    ) -> Self {
        Self {
            context,
            active,
            monotonic,
        }
    }

    /// Copy the original active-awake reading without clock conversion.
    #[must_use]
    pub const fn active(&self) -> ActiveAwakeNs {
        self.active
    }

    /// Copy the original independent monotonic reading.
    #[must_use]
    pub const fn monotonic(&self) -> MonotonicNs {
        self.monotonic
    }
}

impl fmt::Debug for FixturePhaseNow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseNow { .. }")
    }
}

/// Known modeled effective baseline, not a requested or native frequency.
///
/// Checked construction retains signed zero and rejects unsupported raw values:
///
/// ```
/// use time_core::FixturePhaseBaseline;
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let baseline = FixturePhaseBaseline::new(-0.0)?;
/// assert_eq!(baseline.rate().to_bits(), (-0.0_f64).to_bits());
/// assert!(FixturePhaseBaseline::new(f64::NAN).is_err());
/// assert_eq!(FixturePhaseBaseline::new(1.0 / 1024.0)?.rate(), 1.0 / 1024.0);
/// # Ok(()) }
/// ```
#[derive(Clone, Copy)]
pub struct FixturePhaseBaseline {
    /// Checked finite normal-or-zero effective baseline in seconds per active second.
    rate: f64,
}

#[derive(Validate)]
/// Mandatory scalar admission for otherwise untrusted effective-baseline bits.
struct RawBaseline {
    #[garde(custom(|value: &f64, (): &()| {
        FixtureAffineChart::check_delivery_rate(*value)
            .map_err(|_| garde::Error::new("unsupported fixture baseline"))
    }))]
    /// Untrusted stored baseline bits checked by the shared delivery-rate rule.
    rate: f64,
}

impl FixturePhaseBaseline {
    /// Admit supported stored rate bits through the existing scalar owner.
    /// # Errors
    /// Preserve unsupported rate or mandatory-validation disagreement.
    pub fn new(rate: f64) -> Result<Self, FixturePhaseError> {
        let raw = RawBaseline { rate };
        let validated = raw.validate();
        FixtureAffineChart::check_delivery_rate(rate)
            .map_err(|source| FixturePhaseError::Chart { source })?;
        validated.map_err(|_| FixturePhaseError::ValidationInvariant)?;
        Ok(Self { rate })
    }

    /// Copy modeled seconds per active-awake second, including signed-zero bits.
    #[must_use]
    pub const fn rate(&self) -> f64 {
        self.rate
    }
}

impl fmt::Debug for FixturePhaseBaseline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseBaseline { .. }")
    }
}

/// Explicit finite fixture parameters; no shipping default is selected.
#[derive(Clone, Copy)]
pub struct FixturePhaseProfile {
    /// Positive finite active allowance and initial proposal denominator.
    active_horizon: ActiveAwakeDurationNs,
    /// Positive independent monotonic expiry interval; no clock conversion is implied.
    monotonic_horizon: MonotonicDurationNs,
    /// Explicit positive cap on the magnitude of a useful phase-debt point.
    phase_cap: f64,
    /// Explicit positive cap on the requested transient rate alone.
    transient_cap: f64,
    /// Explicit positive cap on the aggregate baseline-plus-transient proposal.
    aggregate_cap: f64,
    /// Optional immutable controller law; fixed mode retains the original denominator.
    adaptive: Option<FixtureAdaptiveHorizonProfile>,
    /// Immutable checked opt-in selection; absent in manual mode.
    automatic: Option<FixtureAutomaticCorrectionProfile>,
}

/// Check the explicit positive finite profile without mutation.
fn profile_valid(value: &FixturePhaseProfile) -> bool {
    value.active_horizon.nanoseconds() > 0
        && value.active_horizon.nanoseconds() <= (1_u64 << 53)
        && value.monotonic_horizon.nanoseconds() > 0
        && [value.phase_cap, value.transient_cap, value.aggregate_cap]
            .iter()
            .all(|v| v.is_normal() && *v > 0.0)
        && value.adaptive.as_ref().is_none_or(adaptive_profile_valid)
        && value
            .automatic
            .as_ref()
            .is_none_or(automatic::profile_valid)
}

#[derive(Validate)]
/// Mandatory shared admission of the complete explicit finite profile.
struct RawProfile {
    #[garde(custom(|value: &FixturePhaseProfile, (): &()| {
        if profile_valid(value) { Ok(()) } else { Err(garde::Error::new("invalid finite phase profile")) }
    }))]
    /// Complete profile group whose positivity and supported horizon share one rule.
    value: FixturePhaseProfile,
}

impl FixturePhaseProfile {
    /// Admit positive horizons and finite positive normal point/rate caps.
    /// # Errors
    /// Reject zero/unsupported horizons, invalid caps or validation disagreement.
    pub fn new(
        active_horizon: ActiveAwakeDurationNs,
        monotonic_horizon: MonotonicDurationNs,
        phase_cap: f64,
        transient_cap: f64,
        aggregate_cap: f64,
    ) -> Result<Self, FixturePhaseError> {
        let raw = RawProfile {
            value: Self {
                active_horizon,
                monotonic_horizon,
                phase_cap,
                transient_cap,
                aggregate_cap,
                adaptive: None,
                automatic: None,
            },
        };
        let validated = raw.validate();
        if !profile_valid(&raw.value) {
            return Err(FixturePhaseError::InvalidProfile);
        }
        validated.map_err(|_| FixturePhaseError::ValidationInvariant)?;
        Ok(raw.value)
    }

    /// Compose already checked immutable profiles, without raw input or defaults.
    #[must_use]
    pub fn with_automatic_correction(self, profile: FixtureAutomaticCorrectionProfile) -> Self {
        Self {
            automatic: Some(profile),
            ..self
        }
    }

    /// Opt into checked adaptive selection without changing either original lifetime.
    /// # Errors
    /// Preserve complete shared phase-profile admission; no owner or debt is changed.
    pub fn with_adaptive_horizon(
        self,
        adaptive: FixtureAdaptiveHorizonProfile,
    ) -> Result<Self, FixturePhaseError> {
        let raw = RawProfile {
            value: Self {
                adaptive: Some(adaptive),
                ..self
            },
        };
        let validated = raw.validate();
        if !profile_valid(&raw.value) {
            return Err(FixturePhaseError::InvalidProfile);
        }
        validated.map_err(|_| FixturePhaseError::ValidationInvariant)?;
        Ok(raw.value)
    }
}

impl fmt::Debug for FixturePhaseProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseProfile { .. }")
    }
}

/// Explicit conditional permission to continue old evidence without fresh credit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixturePhaseResidualPermission {
    /// Explicit fixture permission; no native authority is inferred.
    Allow,
    /// No continuation from old evidence may be issued.
    Deny,
}

/// Terminal proposal-authority retirement; historical settlement remains available.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixturePhaseRetirementReason {
    /// Explicit stop permanently retires useful proposals.
    Stop,
    /// Conflicting current evidence retires useful proposals.
    Conflict,
    /// Current generation no longer permits useful proposals.
    Generation,
}

/// Bounded lifecycle refusal, retaining typed causes rather than inputs.
#[derive(PartialEq)]
pub enum FixturePhaseError {
    /// The enabled model rejected its explicit clock/profile association.
    Frequency {
        /// Bounded conditional-model cause with no raw labels or input values.
        source: FixtureFrequencyError,
    },
    /// An explicit horizon or numerical cap is unsupported.
    InvalidProfile,
    /// A terminal catalogue permits only one finite issue at its original close.
    TerminalCatalogue,
    /// This opted-in owner requires the current physical-map entry point.
    AutomaticInputsRequired,
    /// An automatic receipt or continuation contradicts its admitted clock relation.
    AutomaticClockRelation,
    /// Mandatory validation disagreed with its shared typed rule.
    ValidationInvariant,
    /// The supplied fixture clock association differs.
    ClockContextMismatch,
    /// An independently ordered clock moved behind known readings.
    TimeRegression {
        /// Independently ordered clock whose current value was rejected.
        clock: FixtureRateClock,
    },
    /// The reference batch was projected after the admitted monotonic reading.
    ReferenceInFuture,
    /// Adding an explicit finite horizon overflowed its own clock.
    ClockOverflow,
    /// The local settlement cursor is unresolved or exhausted.
    CursorUnavailable,
    /// The actual chart does not match the cursor target tags.
    CursorMappingMismatch,
    /// One issued operation must settle before another action.
    OutstandingOperation,
    /// No issued operation owns this terminal result.
    NoOutstandingOperation,
    /// No usable admitted phase debt exists.
    NoReference,
    /// An original active or monotonic deadline was reached.
    Expired,
    /// Useful proposal authority was explicitly retired.
    Retired {
        /// Original closed retirement reason.
        reason: FixturePhaseRetirementReason,
    },
    /// Conditional permission to reuse old evidence is absent.
    ResidualPermission,
    /// No known effective baseline accompanies actual delivery.
    BaselineUnavailable,
    /// The declared effective baseline changed during this obligation.
    BaselineChanged,
    /// The signed point exceeds the explicit phase cap.
    PhaseEnvelope,
    /// Known delivered aggregate exceeds the explicit cap.
    DeliveredOutOfEnvelope,
    /// Known transient delivery opposes the original debt direction.
    DeliveredOppositeDirection,
    /// Known transient delivery crossed the debt sign.
    DeliveredOvershoot,
    /// The producer and cursor already left this retirement.
    TransferConsumed,
    /// The existing chart owner rejected a checked transformation.
    Chart {
        /// Original bounded typed cause without input payloads.
        source: FixtureChartError,
    },
    /// The actual reference receiver rejected an outcome.
    Reference {
        /// Original bounded typed cause without input payloads.
        source: FixtureReferenceInputError,
    },
    /// The actual settled-rate receiver rejected the event.
    Delivery {
        /// Original bounded typed cause without input payloads.
        source: FixtureRateDeliveryError,
    },
    /// The leased producer rejected its actual batch transition.
    Combination {
        /// Original bounded typed cause without input payloads.
        source: FixtureChartCombinationError,
    },
    /// The numerical owner rejected debt or proposal arithmetic.
    Numeric {
        /// Original bounded typed cause without input payloads.
        source: FixturePhaseNumericError,
    },
    /// The opt-in adaptive policy could not produce a supported checked decision.
    AdaptiveHorizon {
        /// Original bounded policy/arithmetic cause, with no raw source values.
        source: FixtureAdaptiveHorizonError,
    },
}

impl fmt::Debug for FixturePhaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseError { .. }")
    }
}

impl fmt::Display for FixturePhaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Frequency { .. } => "fixture phase: frequency association rejected",
            Self::InvalidProfile => "fixture phase: invalid profile",
            Self::TerminalCatalogue => "fixture phase: outside terminal catalogue permission",
            Self::AutomaticInputsRequired => "fixture phase: automatic physical inputs required",
            Self::AutomaticClockRelation => {
                "fixture phase: automatic terminal clock relation refused"
            }
            Self::ValidationInvariant => "fixture phase: validation invariant",
            Self::ClockContextMismatch => "fixture phase: clock context mismatch",
            Self::TimeRegression { .. } => "fixture phase: clock moved backwards",
            Self::ReferenceInFuture => "fixture phase: reference projection is in the future",
            Self::ClockOverflow => "fixture phase: deadline overflow",
            Self::CursorUnavailable => "fixture phase: cursor unavailable",
            Self::CursorMappingMismatch => "fixture phase: cursor mapping mismatch",
            Self::OutstandingOperation => "fixture phase: operation outstanding",
            Self::NoOutstandingOperation => "fixture phase: no operation outstanding",
            Self::NoReference => "fixture phase: no admitted reference",
            Self::Expired => "fixture phase: deadline reached",
            Self::Retired { .. } => "fixture phase: proposal authority retired",
            Self::ResidualPermission => "fixture phase: residual permission absent",
            Self::BaselineUnavailable => "fixture phase: baseline unavailable",
            Self::BaselineChanged => "fixture phase: baseline changed",
            Self::PhaseEnvelope => "fixture phase: phase envelope exceeded",
            Self::DeliveredOutOfEnvelope => "fixture phase: delivered rate exceeded envelope",
            Self::DeliveredOppositeDirection => "fixture phase: opposite transient delivered",
            Self::DeliveredOvershoot => "fixture phase: transient overshot",
            Self::TransferConsumed => "fixture phase: continuation already transferred",
            Self::Chart { .. } => "fixture phase: chart rejected",
            Self::Reference { .. } => "fixture phase: reference rejected",
            Self::Delivery { .. } => "fixture phase: delivery rejected",
            Self::Combination { .. } => "fixture phase: producer rejected",
            Self::Numeric { .. } => "fixture phase: arithmetic rejected",
            Self::AdaptiveHorizon { .. } => "fixture phase: adaptive horizon rejected",
        })
    }
}

impl std::error::Error for FixturePhaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Frequency { source } => Some(source),
            Self::Chart { source } => Some(source),
            Self::Reference { source } => Some(source),
            Self::Delivery { source } => Some(source),
            Self::Combination { source } => Some(source),
            Self::Numeric { source } => Some(source),
            Self::AdaptiveHorizon { source } => Some(source),
            _ => None,
        }
    }
}

/// Original checked emission metadata, preserved without fresh credit or ages.
#[derive(Clone, Copy)]
pub struct FixturePhaseProvenance {
    /// Original admitted positive-behind phase in seconds, not the current remainder.
    phase: f64,
    /// Original numerical mean-roundoff bound, distinct from source statistics.
    error: f64,
    /// Actual committed local producer emission, never caller-supplied issuance credit.
    round: NonZeroU64,
    /// Original source assertions retained independently of mathematical remapping.
    context: FixtureContext,
    /// Checked mathematical frame and generation tags at reference acceptance.
    frames: FixtureChartFrames,
    /// Original anchor observation time, unchanged by plan or delivery transitions.
    anchor: MonotonicNs,
    /// Original latest source observation time; continuation cannot refresh its age.
    latest: MonotonicNs,
    /// Original fitted reference instant associated with this genuine estimate.
    fit_reference: MonotonicNs,
    /// Actual common evaluation instant from the admitted producer outcome.
    projected_at: MonotonicNs,
}

impl FixturePhaseProvenance {
    /// Original admitted fitted phase in seconds, not the mutable remainder.
    #[must_use]
    pub const fn phase_seconds(&self) -> f64 {
        self.phase
    }
    /// Original numerical mean error, separate from statistics.
    #[must_use]
    pub const fn phase_error_seconds(&self) -> f64 {
        self.error
    }
    /// Actual local emission ordinal of the exclusively leased producer.
    #[must_use]
    pub const fn emitted_round(&self) -> NonZeroU64 {
        self.round
    }
    /// Original source context without remapping or source authority.
    #[must_use]
    pub const fn source_context(&self) -> FixtureContext {
        self.context
    }
    /// Mathematical descriptor tags at acceptance.
    #[must_use]
    pub const fn frames(&self) -> FixtureChartFrames {
        self.frames
    }
    /// Original anchor reading, never refreshed by delivery.
    #[must_use]
    pub const fn anchor_observed_at(&self) -> MonotonicNs {
        self.anchor
    }
    /// Original latest observation reading.
    #[must_use]
    pub const fn latest_observed_at(&self) -> MonotonicNs {
        self.latest
    }
    /// Original fitted reference reading.
    #[must_use]
    pub const fn fit_reference(&self) -> MonotonicNs {
        self.fit_reference
    }
    /// Actual common projection evaluation reading.
    #[must_use]
    pub const fn projected_at(&self) -> MonotonicNs {
        self.projected_at
    }
}

impl fmt::Debug for FixturePhaseProvenance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseProvenance { .. }")
    }
}

#[derive(Clone, Copy)]
/// One carried numerical debt and its immutable original deadline budget.
struct Obligation {
    /// Current carried debt point and its accumulated deterministic numerical bound.
    debt: PhaseDebt,
    /// Original checked active deadline, retained across partial delivery and resume.
    active_deadline: ActiveAwakeNs,
    /// Original independent monotonic expiry, never restarted by continuation.
    monotonic_deadline: MonotonicNs,
    /// Whether another issue requires explicit permission to reuse old evidence.
    residual: bool,
    /// Latched expiry of this obligation; valid later observations cannot rewind it.
    expired: bool,
    /// Accepted-reference control area; only adaptive mode carries this checked value.
    adaptive_area: Option<AdaptiveArea>,
}

#[derive(Clone, Copy)]
/// One checked local proposal, distinct from any modeled applied interval.
struct Issued {
    /// Exact pending cursor ordinal assigned to this one issued operation.
    ordinal: NonZeroU64,
    /// Original typed issuance readings used to reject predating terminal spans.
    started: FixturePhaseNow,
    /// Checked requested rates and bounds; these values never acknowledge delivery.
    rates: PhaseRates,
    /// Exact selected rate denominator, independent of original permission remaining.
    correction_horizon: ActiveAwakeDurationNs,
    /// Requested active span, capped only after rate selection by original permission.
    requested_active_duration: ActiveAwakeDurationNs,
    /// Same-domain end of the requested span; neither expiry nor actual completion.
    requested_active_deadline: ActiveAwakeNs,
}

/// One shared issued slot; a base request cannot coexist with phase work.
#[derive(Clone, Copy)]
enum PendingOperation {
    /// Existing finite phase proposal and its real terminal identity.
    Phase(Issued),
    /// Model-derived stable-base request sharing the same operation slot.
    Baseline(BaselineIssued),
    /// Explicit finite step request sharing the same cursor and original obligation.
    Step(step::StepIssued),
}

/// An immutable view of one actual issued operation; it borrows its owner.
pub struct FixturePhaseProposal<'view> {
    /// Borrow of the actual immutable issued record owned by the live lifecycle.
    issued: &'view Issued,
    /// Borrow of its original finite obligation and unchanged deadline metadata.
    obligation: &'view Obligation,
}

impl FixturePhaseProposal<'_> {
    /// Existing cursor identity reserved for this issued operation.
    #[must_use]
    pub const fn ordinal(&self) -> NonZeroU64 {
        self.issued.ordinal
    }
    /// Requested transient, never a delivery acknowledgement.
    #[must_use]
    pub fn transient_rate(&self) -> f64 {
        self.issued.rates.transient_rate()
    }
    /// Numerical error of the transient proposal alone.
    #[must_use]
    pub fn transient_error(&self) -> f64 {
        self.issued.rates.transient_error()
    }
    /// Aggregate proposal including the separately retained baseline.
    #[must_use]
    pub fn aggregate_rate(&self) -> f64 {
        self.issued.rates.aggregate_rate()
    }
    /// Numerical aggregate addition/proposal bound.
    #[must_use]
    pub fn aggregate_error(&self) -> f64 {
        self.issued.rates.aggregate_error()
    }
    /// Whether this view proposes a numerically sign-established transient.
    #[must_use]
    pub fn has_useful_transient(&self) -> bool {
        self.issued.rates.has_useful_transient()
    }
    /// Exact active-time constant used by the requested-rate arithmetic.
    /// This may exceed the original remaining permission and proves no delivery.
    #[must_use]
    pub const fn correction_horizon(&self) -> ActiveAwakeDurationNs {
        self.issued.correction_horizon
    }
    /// Requested active duration, at most the original allowance remaining at issue.
    /// This is independent of actual acknowledged completion and monotonic expiry.
    #[must_use]
    pub const fn requested_active_duration(&self) -> ActiveAwakeDurationNs {
        self.issued.requested_active_duration
    }
    /// Issuance active reading plus the requested span; no clock conversion occurs.
    #[must_use]
    pub const fn requested_active_deadline(&self) -> ActiveAwakeNs {
        self.issued.requested_active_deadline
    }
    /// Original active deadline, unchanged by cancellation or continuation.
    #[must_use]
    pub const fn active_deadline(&self) -> ActiveAwakeNs {
        self.obligation.active_deadline
    }
    /// Original independent monotonic expiry.
    #[must_use]
    pub const fn monotonic_deadline(&self) -> MonotonicNs {
        self.obligation.monotonic_deadline
    }
}

impl fmt::Debug for FixturePhaseProposal<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseProposal { .. }")
    }
}

/// Producer admission committed independently of useful phase-plan admission.
/// Propagating an outer error alone does not handle a committed refusal.
/// ```compile_fail
/// #![deny(unused_must_use)]
/// use time_core::{FixturePhaseError, FixturePhaseReferenceAdmission};
/// fn forward(value: FixturePhaseReferenceAdmission) -> FixturePhaseReferenceAdmission { value }
/// fn discard(result: Result<FixturePhaseReferenceAdmission, FixturePhaseError>) -> Result<(), FixturePhaseError> {
///     forward(result?);
///     Ok(())
/// }
/// ```
#[must_use = "distinguish a useful phase plan from a committed admission without one"]
pub enum FixturePhaseReferenceAdmission {
    /// A genuine new emission supplied a checked finite obligation.
    Accepted {
        /// Actual emitted producer round, not caller-supplied credit.
        emitted_round: NonZeroU64,
    },
    /// Producer state committed, while no useful finite plan was admitted.
    AdmittedNoPlan {
        /// Actual producer emission if this committed result emitted one.
        emitted_round: Option<NonZeroU64>,
        /// Bounded phase admission failure after the producer commit.
        reason: FixturePhaseError,
    },
}

impl fmt::Debug for FixturePhaseReferenceAdmission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseReferenceAdmission { .. }")
    }
}

/// Failed construction returns the supplied persistent cursor without resetting it.
pub struct FixturePhaseConstructionRejected {
    /// The supplied persistent cursor, returned intact rather than reconstructed.
    cursor: FixtureRateSettlementCursor,
    /// Compact construction-only refusal that retains no chart or producer payload.
    error: ConstructionFailure,
}

#[derive(Clone, Copy)]
/// Construction-only refusal codes keep the cursor-returning error bounded.
/// No branch owns producer state, charts, reference payloads or validation reports.
enum ConstructionFailure {
    /// Enabled model construction rejected the actual monotonic clock assertion.
    FrequencyClock,
    /// Enabled model construction rejected the original source/chart assertion.
    FrequencyAssociation,
    /// Enabled model construction rejected the actual cursor status/mapping.
    FrequencyCursor,
    /// Enabled model construction disagreed with its mandatory invariant rule.
    FrequencyInvariant,
    /// Supplied clock association differs from the actual cursor context.
    ClockContext,
    /// Active time precedes the cursor's last known active endpoint.
    ActiveOrder,
    /// Monotonic time precedes its independently known endpoint.
    MonotonicOrder,
    /// An explicit initial deadline cannot be represented in its clock domain.
    Overflow,
    /// The supplied cursor is unresolved or exhausted.
    Cursor,
    /// Supplied chart target tags differ from the actual cursor target.
    Mapping,
    /// Known effective baseline exceeds the explicit aggregate point cap.
    Baseline,
    /// A terminal catalogue cannot enable another controller or adaptive horizon.
    TerminalCatalogue,
    /// Mandatory validation or an unexpected construction-only family disagreed.
    Invariant,
}

impl ConstructionFailure {
    /// Keep only the four actual enabled-construction causes beside the cursor.
    /// Numerical and quality errors cannot arise before any model exists; an
    /// unexpected such result is a construction invariant disagreement.
    fn from_frequency_error(error: FixtureFrequencyError) -> Self {
        match error {
            FixtureFrequencyError::ClockContextMismatch => Self::FrequencyClock,
            FixtureFrequencyError::ClockAssociationMismatch => Self::FrequencyAssociation,
            FixtureFrequencyError::CursorUnavailable => Self::FrequencyCursor,
            _ => Self::FrequencyInvariant,
        }
    }

    /// Project a construction-time refusal into its bounded stored family.
    /// The borrowed cause is neither mutated nor retained.
    fn from_error(error: &FixturePhaseError) -> Self {
        match error {
            FixturePhaseError::Frequency { source } => Self::from_frequency_error(*source),
            FixturePhaseError::ClockContextMismatch => Self::ClockContext,
            FixturePhaseError::TimeRegression {
                clock: FixtureRateClock::ActiveAwake,
            } => Self::ActiveOrder,
            FixturePhaseError::TimeRegression {
                clock: FixtureRateClock::Monotonic,
            } => Self::MonotonicOrder,
            FixturePhaseError::ClockOverflow => Self::Overflow,
            FixturePhaseError::CursorUnavailable => Self::Cursor,
            FixturePhaseError::CursorMappingMismatch => Self::Mapping,
            FixturePhaseError::DeliveredOutOfEnvelope => Self::Baseline,
            FixturePhaseError::TerminalCatalogue => Self::TerminalCatalogue,
            _ => Self::Invariant,
        }
    }
    /// Expand the stored construction refusal back to its exact lifecycle family.
    /// This changes no cursor, producer, clock reading or useful-plan state.
    fn into_error(self) -> FixturePhaseError {
        match self {
            Self::FrequencyClock => FixturePhaseError::Frequency {
                source: FixtureFrequencyError::ClockContextMismatch,
            },
            Self::FrequencyAssociation => FixturePhaseError::Frequency {
                source: FixtureFrequencyError::ClockAssociationMismatch,
            },
            Self::FrequencyCursor => FixturePhaseError::Frequency {
                source: FixtureFrequencyError::CursorUnavailable,
            },
            Self::FrequencyInvariant => FixturePhaseError::Frequency {
                source: FixtureFrequencyError::ValidationInvariant,
            },
            Self::ClockContext => FixturePhaseError::ClockContextMismatch,
            Self::ActiveOrder => FixturePhaseError::TimeRegression {
                clock: FixtureRateClock::ActiveAwake,
            },
            Self::MonotonicOrder => FixturePhaseError::TimeRegression {
                clock: FixtureRateClock::Monotonic,
            },
            Self::Overflow => FixturePhaseError::ClockOverflow,
            Self::Cursor => FixturePhaseError::CursorUnavailable,
            Self::Mapping => FixturePhaseError::CursorMappingMismatch,
            Self::Baseline => FixturePhaseError::DeliveredOutOfEnvelope,
            Self::TerminalCatalogue => FixturePhaseError::TerminalCatalogue,
            Self::Invariant => FixturePhaseError::ValidationInvariant,
        }
    }
}

impl FixturePhaseConstructionRejected {
    /// Recover the unchanged owned cursor and exact bounded rejection.
    #[must_use]
    pub fn into_parts(self) -> (FixtureRateSettlementCursor, FixturePhaseError) {
        (self.cursor, self.error.into_error())
    }
}

impl fmt::Debug for FixturePhaseConstructionRejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseConstructionRejected { .. }")
    }
}
impl fmt::Display for FixturePhaseConstructionRejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("fixture phase: construction rejected")
    }
}
impl std::error::Error for FixturePhaseConstructionRejected {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}

/// The original producer moves with the cursor. A catalogue loan ends
/// inside the guarded close and cannot be converted into a chart producer.
enum PhaseProducer<'producer> {
    /// Ordinary chart plans may receive later genuinely new batches.
    Chart(&'producer mut FixtureCombinationState),
    /// Only the final comparison of this complete catalogue is available.
    Catalogue {
        /// Private terminal disposition retained by the original close.
        feedback: &'producer mut FixtureTerminalFeedback,
        /// Present only for a terminal close that retains acknowledgement custody.
        slot: Option<&'producer mut crate::FixtureCatalogueAccounting>,
        /// Exclusive scored roster, including any already learned frequency.
        scores: &'producer mut FixtureConditionedRefresh,
        /// Original row, projection and close for this comparison only.
        emission: Option<&'producer FixtureConditionedEmission>,
        /// Active clock supplied independently at the original close.
        active: ActiveAwakeNs,
    },
}

impl PhaseProducer<'_> {
    /// The actual conditioned origin and estimate stay linked after settlement.
    fn catalogue_reference(
        &self,
    ) -> Option<(&FixtureConditionedEmission, &FixtureConditionedCombination)> {
        match self {
            Self::Chart(_) => None,
            Self::Catalogue {
                scores, emission, ..
            } => Some(((*emission)?, scores.estimate()?)),
        }
    }

    /// # Errors
    /// Only chart producers permit a Step or another reference cycle.
    fn require_chart(&self) -> Result<(), FixturePhaseError> {
        match self {
            Self::Chart(_) => Ok(()),
            Self::Catalogue { .. } => Err(FixturePhaseError::TerminalCatalogue),
        }
    }
}

/// One current mathematical chart and exclusive local producer/settlement custody.
///
/// The leased producer cannot be independently inspected or advanced while the
/// owner remains live:
///
/// ```compile_fail,E0502
/// use time_core::{FixtureAffineChart, FixtureCombinationState, FixturePhaseBaseline,
///     FixturePhaseNow, FixturePhasePlanOwner, FixturePhaseProfile,
///     FixtureRateSettlementCursor};
/// fn overlap(producer: &mut FixtureCombinationState, chart: &FixtureAffineChart,
///     cursor: FixtureRateSettlementCursor, now: FixturePhaseNow,
///     profile: FixturePhaseProfile, baseline: FixturePhaseBaseline)
///     -> Result<(), Box<dyn std::error::Error>> {
///     let owner = FixturePhasePlanOwner::new(producer, chart, cursor, now, profile, baseline)?;
///     std::hint::black_box(producer.emitted_rounds());
///     std::hint::black_box(owner);
///     Ok(())
/// }
/// ```
///
/// A proposal view cannot survive the consuming terminal transition:
///
/// ```compile_fail,E0505
/// use time_core::{FixturePhaseBaseline, FixturePhaseError, FixturePhaseNow,
///     FixturePhasePlanOwner, FixturePhaseResidualPermission, FixtureRateSettlement};
/// fn stale_view(mut owner: FixturePhasePlanOwner<'_, '_>, event: FixtureRateSettlement,
///     baseline: FixturePhaseBaseline, now: FixturePhaseNow) -> Result<(), FixturePhaseError> {
///     let proposal = owner.issue(now, FixturePhaseResidualPermission::Allow)?;
///     let settled = owner.settle(event, Some(baseline), now);
///     std::hint::black_box(proposal.ordinal());
///     std::hint::black_box(settled);
///     Ok(())
/// }
/// ```
pub struct FixturePhasePlanOwner<'producer, 'chart> {
    /// Sole non-cloneable selector moves with producer and cursor custody.
    automatic: Option<AutomaticState>,
    /// Same-owner optional feature mode; enabled assimilation cannot be bypassed.
    frequency: FrequencyState,
    /// Exclusive actual producer lease preventing concurrent emission-credit changes.
    producer: PhaseProducer<'producer>,
    /// Local readiness bound to the exact currently borrowed mathematical chart.
    readiness: FixtureReferenceInputState<'chart>,
    /// Persistent operation ordinal, target labels and known endpoint high-water marks.
    cursor: FixtureRateSettlementCursor,
    /// Checked finite fixture caps and horizon lengths, without shipping defaults.
    profile: FixturePhaseProfile,
    /// Known modeled effective baseline used for this obligation and its proposals.
    baseline: FixturePhaseBaseline,
    /// Last admitted clock readings; valid observations survive later plan refusal.
    last_now: FixturePhaseNow,
    /// Previous actually Accepted adaptive reference, never settlement/projection time.
    last_accepted_reference_active: Option<ActiveAwakeNs>,
    /// Monotone stop, conflict or generation retirement of useful proposal authority.
    authority: Option<FixturePhaseRetirementReason>,
    /// Optional useful debt and original deadlines; absent for a context-only owner.
    obligation: Option<Obligation>,
    /// Original genuine reference metadata retained without creating another emission.
    provenance: Option<FixturePhaseProvenance>,
    /// Last known numerical debt, retained as history when useful admission fails.
    historical_debt: Option<PhaseDebt>,
    /// At most one issued operation, retained until its matching terminal admission.
    issued: Option<PendingOperation>,
    /// Last actual accepted frequency emission reserved for a base request.
    baseline_round: Option<NonZeroU64>,
    /// Same-context exact affine clock relation, independent of model/base credit.
    clock_relation: Option<ControllerClockRelation>,
}

impl fmt::Debug for FixturePhasePlanOwner<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhasePlanOwner { .. }")
    }
}

/// Borrowed current-clock admission context; checking changes neither owner.
struct NowRelationship<'value> {
    /// Last admitted current readings supplying independent clock-order lower bounds.
    previous: FixturePhaseNow,
    /// Actual cursor supplying immutable context and known terminal endpoint bounds.
    cursor: &'value FixtureRateSettlementCursor,
    /// New supplied typed readings whose relationship is being checked.
    now: FixturePhaseNow,
}

/// Check both current clock orders and context without converting clocks.
/// # Errors
/// Reject foreign context first, then active or monotonic regression against
/// the prior readings and independently known cursor endpoints. No mutation.
fn now_relationship(value: &NowRelationship<'_>) -> Result<(), FixturePhaseError> {
    if value.now.context != value.cursor.context || value.now.context != value.previous.context {
        return Err(FixturePhaseError::ClockContextMismatch);
    }
    if value.now.active < value.previous.active
        || value
            .cursor
            .last_active
            .is_some_and(|last| value.now.active < last)
    {
        return Err(FixturePhaseError::TimeRegression {
            clock: FixtureRateClock::ActiveAwake,
        });
    }
    if value.now.monotonic < value.previous.monotonic
        || value
            .cursor
            .last_monotonic
            .is_some_and(|last| value.now.monotonic < last)
    {
        return Err(FixturePhaseError::TimeRegression {
            clock: FixtureRateClock::Monotonic,
        });
    }
    Ok(())
}

#[derive(Validate)]
/// Mandatory Garde adapter for the same independent-clock relationship.
struct RawNow<'value> {
    #[garde(custom(|value: &NowRelationship<'_>, (): &()| {
        now_relationship(value).map_err(|_| garde::Error::new("invalid current fixture clocks"))
    }))]
    /// Whole current-clock relationship validated by the same rule as the typed path.
    value: NowRelationship<'value>,
}

/// Consume mandatory Garde and the same current-clock relationship.
/// # Errors
/// Preserve the shared context/order refusal, or report mandatory Garde
/// disagreement. Both clock domains and the borrowed cursor remain unchanged.
fn check_now(
    previous: FixturePhaseNow,
    cursor: &FixtureRateSettlementCursor,
    now: FixturePhaseNow,
) -> Result<(), FixturePhaseError> {
    let raw = RawNow {
        value: NowRelationship {
            previous,
            cursor,
            now,
        },
    };
    let validated = raw.validate();
    now_relationship(&raw.value)?;
    validated.map_err(|_| FixturePhaseError::ValidationInvariant)
}

/// Compute two independent checked deadlines without state mutation.
/// # Errors
/// Reject checked addition overflow in active time before monotonic time.
/// No deadline, owner or input reading is published or changed on failure.
fn deadlines(
    profile: FixturePhaseProfile,
    now: FixturePhaseNow,
) -> Result<(ActiveAwakeNs, MonotonicNs), FixturePhaseError> {
    let active = now
        .active
        .checked_add(profile.active_horizon)
        .map_err(|_| FixturePhaseError::ClockOverflow)?;
    let monotonic = now
        .monotonic
        .checked_add(profile.monotonic_horizon)
        .map_err(|_| FixturePhaseError::ClockOverflow)?;
    Ok((active, monotonic))
}

/// Require a pending cursor bound to the actual mathematical target.
/// # Errors
/// Reject an unresolved/exhausted cursor before unequal mathematical target
/// frame or generation tags; no ordering between generation labels is inferred.
fn cursor_mapping(
    cursor: &FixtureRateSettlementCursor,
    chart: &FixtureAffineChart,
) -> Result<(), FixturePhaseError> {
    if cursor.status() != FixtureRateCursorStatus::Pending {
        return Err(FixturePhaseError::CursorUnavailable);
    }
    let frames = chart.frames();
    if cursor.target_frame != frames.target_frame()
        || cursor.target_generation != frames.target_generation()
    {
        return Err(FixturePhaseError::CursorMappingMismatch);
    }
    Ok(())
}

impl<'producer, 'chart> FixturePhasePlanOwner<'producer, 'chart> {
    /// Admit the last guarded, identity-chart comparison to one finite
    /// modeled phase request. Supply an independent active reading at
    /// close. The original monotonic reading is taken from that close.
    /// A retained forecast or a pending observation supplies no credit.
    /// There is no later issue window or transfer of correction authority.
    /// # Errors
    /// Return the unchanged cursor on unsupported mode, clock, target,
    /// baseline or deadline failure. The score transition remains committed.
    /// Later debt failures are reported alongside the owner without a plan.
    pub fn from_catalogue(
        reference: FixtureTerminalReference<'producer, 'chart>,
        cursor: FixtureRateSettlementCursor,
        context: FixtureRateClockContext,
        active: ActiveAwakeNs,
        association: FixtureFrequencyClockAssociation,
        profile: FixturePhaseProfile,
        baseline: FixturePhaseBaseline,
    ) -> Result<(Self, FixturePhaseReferenceAdmission), FixturePhaseConstructionRejected> {
        if profile.automatic.is_some() || profile.adaptive.is_some() {
            return Err(FixturePhaseConstructionRejected {
                cursor,
                error: ConstructionFailure::TerminalCatalogue,
            });
        }
        if let Err(error) = association.check(reference.receiver.chart, context) {
            return Err(FixturePhaseConstructionRejected {
                cursor,
                error: ConstructionFailure::from_frequency_error(error),
            });
        }
        let now: FixturePhaseNow = FixturePhaseNow::new(context, active, reference.closed);
        let producer: PhaseProducer<'producer> = PhaseProducer::Catalogue {
            feedback: reference.feedback,
            slot: reference.slot,
            scores: reference.scores,
            emission: reference.emission,
            active,
        };
        let (mut owner, active_deadline, monotonic_deadline): (Self, ActiveAwakeNs, MonotonicNs) =
            Self::start(producer, reference.receiver, cursor, now, profile, baseline)?;
        let Some((emission, estimate)) = owner.catalogue_reference() else {
            return Ok((
                owner,
                FixturePhaseReferenceAdmission::AdmittedNoPlan {
                    emitted_round: None,
                    reason: FixturePhaseError::NoReference,
                },
            ));
        };
        let round: NonZeroU64 = emission.emitted_round();
        let phase: f64 = estimate.phase_seconds();
        let error: f64 = estimate.phase_roundoff_seconds();
        let deviation: f64 = estimate.phase_standard_deviation_seconds();
        let installed: Result<(), FixturePhaseError> =
            owner.admit_debt(phase, error).and_then(|debt: PhaseDebt| {
                owner.install_obligation(debt, deviation, now, active_deadline, monotonic_deadline)
            });
        let admission: FixturePhaseReferenceAdmission = match installed {
            Ok(()) => FixturePhaseReferenceAdmission::Accepted {
                emitted_round: round,
            },
            Err(reason) => FixturePhaseReferenceAdmission::AdmittedNoPlan {
                emitted_round: Some(round),
                reason,
            },
        };
        Ok((owner, admission))
    }

    /// The exact conditioned reference, independent of any later delivery.
    /// Chart batches use the separate whole-tick provenance accessor.
    #[must_use]
    pub fn catalogue_reference(
        &self,
    ) -> Option<(&FixtureConditionedEmission, &FixtureConditionedCombination)> {
        self.producer.catalogue_reference()
    }

    /// Lease the actual producer and retain an unchanged local settlement cursor.
    /// # Errors
    /// Return the supplied cursor on invalid clock/mapping/baseline/deadline input.
    pub fn new(
        producer: &'producer mut FixtureCombinationState,
        chart: &'chart FixtureAffineChart,
        cursor: FixtureRateSettlementCursor,
        now: FixturePhaseNow,
        profile: FixturePhaseProfile,
        baseline: FixturePhaseBaseline,
    ) -> Result<Self, FixturePhaseConstructionRejected> {
        let (owner, _, _): (Self, ActiveAwakeNs, MonotonicNs) = Self::start(
            PhaseProducer::Chart(producer),
            FixtureReferenceInputState::new(chart),
            cursor,
            now,
            profile,
            baseline,
        )?;
        Ok(owner)
    }

    /// Bind one actual producer, its original receiver and one cursor.
    /// # Errors
    /// Preserve the cursor and return no owner on clock, mapping, deadline
    /// or baseline failure. No phase or frequency observation occurs here.
    fn start(
        producer: PhaseProducer<'producer>,
        readiness: FixtureReferenceInputState<'chart>,
        cursor: FixtureRateSettlementCursor,
        now: FixturePhaseNow,
        profile: FixturePhaseProfile,
        baseline: FixturePhaseBaseline,
    ) -> Result<(Self, ActiveAwakeNs, MonotonicNs), FixturePhaseConstructionRejected> {
        let bounds: Result<(ActiveAwakeNs, MonotonicNs), FixturePhaseError> =
            check_now(now, &cursor, now)
                .and_then(|()| cursor_mapping(&cursor, readiness.chart))
                .and_then(|()| deadlines(profile, now))
                .and_then(|ends: (ActiveAwakeNs, MonotonicNs)| {
                    if baseline.rate.abs() <= profile.aggregate_cap {
                        Ok(ends)
                    } else {
                        Err(FixturePhaseError::DeliveredOutOfEnvelope)
                    }
                });
        let (active, monotonic): (ActiveAwakeNs, MonotonicNs) = match bounds {
            Ok(ends) => ends,
            Err(error) => {
                return Err(FixturePhaseConstructionRejected {
                    cursor,
                    error: ConstructionFailure::from_error(&error),
                });
            }
        };
        Ok((
            Self {
                frequency: FrequencyState::disabled(),
                automatic: profile.automatic.map(AutomaticState::new),
                producer,
                readiness,
                cursor,
                profile,
                baseline,
                last_now: now,
                last_accepted_reference_active: None,
                authority: None,
                obligation: None,
                provenance: None,
                historical_debt: None,
                issued: None,
                baseline_round: None,
                clock_relation: None,
            },
            active,
            monotonic,
        ))
    }

    /// Construct the same exclusive owner with compulsory frequency assimilation.
    ///
    /// The explicit immutable association is a fixture assertion, not a native
    /// clock mapping. Both constructor paths retain the same cursor/producer
    /// custody. There is no later public enable or raw model setter.
    /// # Errors
    /// Preserve the supplied cursor on association or existing phase admission
    /// failure; no producer advancement or model observation occurs.
    #[expect(
        clippy::too_many_arguments,
        reason = "Both independent profiles and the explicit clock association are mandatory inputs; no ambient/default policy is selected."
    )]
    pub fn new_with_frequency(
        producer: &'producer mut FixtureCombinationState,
        chart: &'chart FixtureAffineChart,
        cursor: FixtureRateSettlementCursor,
        now: FixturePhaseNow,
        profile: FixturePhaseProfile,
        baseline: FixturePhaseBaseline,
        frequency_profile: FixtureFrequencyProfile,
        association: FixtureFrequencyClockAssociation,
    ) -> Result<Self, FixturePhaseConstructionRejected> {
        let frequency =
            match FrequencyState::enabled(frequency_profile, association, chart, &cursor) {
                Ok(frequency) => frequency,
                Err(source) => {
                    return Err(FixturePhaseConstructionRejected {
                        cursor,
                        error: ConstructionFailure::from_frequency_error(source),
                    });
                }
            };
        let mut owner = Self::new(producer, chart, cursor, now, profile, baseline)?;
        owner.frequency = frequency;
        Ok(owner)
    }

    /// Last actual source-admission outcome, separate from finite phase admission.
    #[must_use]
    pub fn frequency_admission(&self) -> FixtureFrequencyAdmission {
        self.frequency.admission()
    }

    /// Copy historical diagnostics without claiming current model availability.
    #[must_use]
    pub fn frequency_history(&self) -> Option<FixtureFrequencyHistory> {
        self.frequency.history()
    }

    /// Project the conditional model on the explicitly associated monotonic axis.
    ///
    /// Enabled valid current readings commit before later quality/pending/model
    /// rejection, so an earlier query cannot revive quality. This creates no
    /// fresh source, phase obligation, baseline acknowledgement or clock effect.
    /// # Errors
    /// Disabled, inconsistent and regressing clocks change no state. Later refusals retain
    /// the valid time high-water and all issued-operation/history custody.
    ///
    /// Prediction is not a fresh-reference admission path:
    /// ```compile_fail,E0308
    /// use time_core::{FixtureFrequencyProjection, FixturePhaseNow,
    ///     FixturePhasePlanOwner, FixturePrincipalStratum};
    /// fn substitute(owner: &mut FixturePhasePlanOwner<'_, '_>,
    ///     prediction: FixtureFrequencyProjection, strata: &[FixturePrincipalStratum],
    ///     now: FixturePhaseNow) {
    ///     let _result = owner.receive_reference(&prediction, strata, now);
    /// }
    /// ```
    /// Nor can callers bypass genuine intake with a scalar learning method:
    /// ```compile_fail,E0599
    /// use time_core::FixturePhasePlanOwner;
    /// fn bypass(owner: &mut FixturePhasePlanOwner<'_, '_>) {
    ///     owner.learn(0.0, 0.0);
    /// }
    /// ```
    pub fn project_model(
        &mut self,
        now: FixturePhaseNow,
    ) -> Result<FixtureFrequencyProjection, FixtureFrequencyError> {
        if !self.frequency.is_enabled() {
            return Err(FixtureFrequencyError::Disabled);
        }
        check_now(self.last_now, &self.cursor, now).map_err(|error| match error {
            FixturePhaseError::ClockContextMismatch => FixtureFrequencyError::ClockContextMismatch,
            FixturePhaseError::TimeRegression { clock } => {
                FixtureFrequencyError::TimeRegression { clock }
            }
            _ => FixtureFrequencyError::ValidationInvariant,
        })?;
        self.clock_relation = self
            .clock_relation
            .map(|relation| relation.observe_current(now))
            .transpose()
            .map_err(|_| FixtureFrequencyError::ClockAssociationMismatch)?;
        self.last_now = now;
        self.frequency.project(
            self.readiness.chart,
            self.cursor.context,
            now.monotonic,
            self.issued.is_some(),
        )
    }

    /// Borrow the actual chart with its existing lifetime for genuine new batches.
    #[must_use]
    pub const fn chart(&self) -> &'chart FixtureAffineChart {
        self.readiness.chart
    }

    /// Borrow the persistent local cursor without a mutation/reset path.
    #[must_use]
    pub const fn cursor(&self) -> &FixtureRateSettlementCursor {
        &self.cursor
    }

    /// Last admitted current readings, independently ordered in their own domains.
    #[must_use]
    pub const fn current_time(&self) -> FixturePhaseNow {
        self.last_now
    }

    /// Original whole-tick chart provenance. For conditioned inputs use
    /// [`Self::catalogue_reference`] to retain the actual midpoint and estimate.
    #[must_use]
    pub const fn provenance(&self) -> Option<&FixturePhaseProvenance> {
        self.provenance.as_ref()
    }

    /// Copy the useful current debt, absent in a context-only owner.
    #[must_use]
    pub fn remaining_phase_seconds(&self) -> Option<f64> {
        self.obligation.map(|v| v.debt.point())
    }

    /// Separate numerical enclosure of the current debt.
    #[must_use]
    pub fn remaining_phase_error_seconds(&self) -> Option<f64> {
        self.obligation.map(|v| v.debt.error())
    }

    /// Last known historical debt remains inspectable after useful admission fails.
    #[must_use]
    pub fn last_known_phase_seconds(&self) -> Option<f64> {
        self.historical_debt.map(|v| v.point())
    }

    /// Numerical bound of the historical debt, never a new source observation.
    #[must_use]
    pub fn last_known_phase_error_seconds(&self) -> Option<f64> {
        self.historical_debt.map(|v| v.error())
    }

    /// Original active deadline, absent before a useful reference obligation.
    #[must_use]
    pub fn active_deadline(&self) -> Option<ActiveAwakeNs> {
        self.obligation.map(|v| v.active_deadline)
    }

    /// Original independent monotonic expiry.
    #[must_use]
    pub fn monotonic_deadline(&self) -> Option<MonotonicNs> {
        self.obligation.map(|v| v.monotonic_deadline)
    }

    /// Retire proposal authority monotonically, even before the first issue.
    /// Preserve an outstanding receiver and any already acknowledged movement.
    pub fn retire(&mut self, reason: FixturePhaseRetirementReason) {
        self.frequency.retire(reason);
        if self.authority.is_none() {
            self.authority = Some(reason);
            if let PhaseProducer::Catalogue { feedback, slot, .. } = &mut self.producer {
                // Pending custody remains outstanding. Preserve withdrawal on
                // the same return route even if no answer ever arrives.
                if let Some(accounting) = slot {
                    accounting.retirement = self.authority;
                }
                match &mut **feedback {
                    state @ FixtureTerminalFeedback::Unissued => {
                        *state = FixtureTerminalFeedback::RetiredBeforeIssue { reason };
                    }
                    FixtureTerminalFeedback::Settled {
                        retirement,
                        prediction,
                        ..
                    } => {
                        *retirement = self.authority;
                        *prediction = None;
                    }
                    FixtureTerminalFeedback::RetiredBeforeIssue { .. }
                    | FixtureTerminalFeedback::Unsettled => {}
                }
            }
        }
    }

    /// Check monotone proposal retirement without changing historical reception.
    /// # Errors
    /// Return the original stop, conflict or generation reason; never restore authority.
    fn authority_ready(&self) -> Result<(), FixturePhaseError> {
        if let Some(reason) = self.authority {
            return Err(FixturePhaseError::Retired { reason });
        }
        Ok(())
    }

    /// Prepare the actual reference's area without installing debt or advancing time.
    ///
    /// The receiving boundary has admitted this same owner's active reading and
    /// obtains deviation from its genuine token. Fixed mode performs no new work.
    /// Only successful obligation installation commits the accepted-reference stamp.
    /// # Errors
    /// Preserve interval/statistical/arithmetic refusal without changing owner or credit.
    fn prepare_reference_area(
        &self,
        deviation: f64,
        active: ActiveAwakeNs,
    ) -> Result<Option<AdaptiveArea>, FixturePhaseError> {
        let Some(profile) = self.profile.adaptive else {
            return Ok(None);
        };
        let previous = self.last_accepted_reference_active.unwrap_or(active);
        let elapsed = active
            .duration_since(previous)
            .map_err(|_| adaptive_error(FixtureAdaptiveHorizonError::ValidationInvariant))?;
        AdaptiveArea::from_reference(profile, deviation, elapsed).map(Some)
    }

    /// Commit genuine producer advancement, then separately admit one finite debt.
    /// The batch projection must be at or before the current monotonic reading.
    /// # Errors
    /// Reject a future projection before advancing the producer or changing the
    /// owner. Post-advance phase refusal is `AdmittedNoPlan` and retains the
    /// producer's actual consumed credit.
    pub fn receive_reference<'batch, 'entries>(
        &mut self,
        batch: &'batch FixtureChartBatch<'entries, 'chart>,
        strata: &[FixturePrincipalStratum],
        now: FixturePhaseNow,
    ) -> Result<FixturePhaseReferenceAdmission, FixturePhaseError> {
        if self.automatic.is_some() {
            return Err(FixturePhaseError::AutomaticInputsRequired);
        }
        match self.prepare_reference(batch, strata, now)? {
            ReferencePreparation::NoPlan {
                emitted_round,
                reason,
            } => Ok(FixturePhaseReferenceAdmission::AdmittedNoPlan {
                emitted_round,
                reason,
            }),
            ReferencePreparation::Ready {
                original,
                debt,
                deviation,
                active_deadline,
                monotonic_deadline,
                ..
            } => {
                match self.install_obligation(
                    debt,
                    deviation,
                    now,
                    active_deadline,
                    monotonic_deadline,
                ) {
                    Ok(()) => Ok(FixturePhaseReferenceAdmission::Accepted {
                        emitted_round: original.round,
                    }),
                    Err(reason) => Ok(FixturePhaseReferenceAdmission::AdmittedNoPlan {
                        emitted_round: Some(original.round),
                        reason,
                    }),
                }
            }
        }
    }

    /// Advance the actual sole producer once and preserve committed refusal.
    /// # Errors
    /// Preserve original identity, clock and producer failure before consumption.
    fn prepare_reference<'batch, 'entries>(
        &mut self,
        batch: &'batch FixtureChartBatch<'entries, 'chart>,
        strata: &[FixturePrincipalStratum],
        now: FixturePhaseNow,
    ) -> Result<ReferencePreparation, FixturePhaseError> {
        self.authority_ready()?;
        if self.issued.is_some() {
            return Err(FixturePhaseError::OutstandingOperation);
        }
        let PhaseProducer::Chart(producer) = &mut self.producer else {
            return Err(FixturePhaseError::TerminalCatalogue);
        };
        cursor_mapping(&self.cursor, self.readiness.chart)?;
        if !std::ptr::eq(self.readiness.chart, batch.chart()) {
            return Err(FixturePhaseError::Reference {
                source: FixtureReferenceInputError::ForeignChartView,
            });
        }
        check_now(self.last_now, &self.cursor, now)?;
        let relation: Option<ControllerClockRelation> =
            ControllerClockRelation::stage(self.clock_relation, now, self.automatic.as_ref())?;
        if batch.projected_at() > now.monotonic {
            return Err(FixturePhaseError::ReferenceInFuture);
        }
        let (active_deadline, monotonic_deadline): (ActiveAwakeNs, MonotonicNs) =
            deadlines(self.profile, now)?;
        let outcome: crate::FixtureChartCombinationOutcome<'batch, 'entries, 'chart> = producer
            .advance_chart(self.readiness.chart, batch, strata)
            .map_err(|source| FixturePhaseError::Combination { source })?;
        self.last_now = now;
        self.clock_relation = relation;
        self.obligation = None;
        if let Some(state) = self.automatic.as_mut() {
            state.invalidate();
        }
        let round: Option<NonZeroU64> = outcome.emitted_round();
        let (original, deviation, line): (FixturePhaseProvenance, f64, SourceLine) = {
            let token: crate::FixtureReferenceInput<'_, 'batch, 'entries, 'chart> =
                match self.readiness.admit_reference_input(&outcome) {
                    Ok(token) => token,
                    Err(source) => {
                        self.frequency.no_ready(round);
                        return Ok(ReferencePreparation::NoPlan {
                            emitted_round: round,
                            reason: FixturePhaseError::Reference { source },
                        });
                    }
                };
            // The facade intentionally shortens all inner borrows to this token.
            let estimate: &crate::FixtureChartCombinedEstimate<'_, '_, '_> = token.combined();
            self.frequency.assimilate(
                estimate,
                token.emitted_round(),
                self.cursor.context,
                now.monotonic,
            );
            let provenance: FixturePhaseProvenance = FixturePhaseProvenance {
                phase: estimate.phase_seconds(),
                error: estimate.phase_mean_roundoff_seconds(),
                round: token.emitted_round(),
                context: estimate.source_context(),
                frames: estimate.chart().frames(),
                anchor: estimate.anchor_observed_at(),
                latest: estimate.latest_observed_at(),
                fit_reference: estimate.fit_reference(),
                projected_at: estimate.projected_at(),
            };
            (
                provenance,
                estimate.phase_standard_deviation_seconds(),
                SourceLine::from_estimate(estimate),
            )
        };
        self.provenance = Some(original);
        let debt: PhaseDebt = match self.admit_debt(original.phase, original.error) {
            Ok(debt) => debt,
            Err(reason) => {
                return Ok(ReferencePreparation::NoPlan {
                    emitted_round: round,
                    reason,
                });
            }
        };
        Ok(ReferencePreparation::Ready {
            original,
            debt,
            deviation,
            line,
            active_deadline,
            monotonic_deadline,
        })
    }

    /// Keep checked projected debt even if it exceeds the useful envelope.
    /// # Errors
    /// Preserve the numerical refusal or original cap without issuing.
    fn admit_debt(&mut self, phase: f64, error: f64) -> Result<PhaseDebt, FixturePhaseError> {
        let debt: PhaseDebt = PhaseDebt::new(phase, error)
            .map_err(|source: FixturePhaseNumericError| FixturePhaseError::Numeric { source })?;
        self.historical_debt = Some(debt);
        if debt.point().abs() > self.profile.phase_cap {
            return Err(FixturePhaseError::PhaseEnvelope);
        }
        Ok(debt)
    }

    /// Install original finite permission after reference and role admission.
    /// # Errors
    /// Preserve adaptive refusal without refunding consumed source credit.
    fn install_obligation(
        &mut self,
        debt: PhaseDebt,
        deviation: f64,
        now: FixturePhaseNow,
        active_deadline: ActiveAwakeNs,
        monotonic_deadline: MonotonicNs,
    ) -> Result<(), FixturePhaseError> {
        let adaptive_area: Option<AdaptiveArea> =
            self.prepare_reference_area(deviation, now.active)?;
        self.obligation = Some(Obligation {
            debt,
            active_deadline,
            monotonic_deadline,
            residual: false,
            expired: false,
            adaptive_area,
        });
        if self.profile.adaptive.is_some() {
            self.last_accepted_reference_active = Some(now.active);
        }
        Ok(())
    }

    /// Commit the current clocks before either Phase or Step can reserve an ordinal.
    /// # Errors
    /// Leave both readings and the exact witness unchanged on invalid input.
    fn admit_issue_time(&mut self, now: FixturePhaseNow) -> Result<(), FixturePhaseError> {
        check_now(self.last_now, &self.cursor, now)?;
        self.clock_relation =
            ControllerClockRelation::stage(self.clock_relation, now, self.automatic.as_ref())?;
        self.last_now = now;
        Ok(())
    }

    /// Issue at most one operation through the original remaining active allowance.
    /// # Errors
    /// Reject absent/retired/expired debt, missing residual permission, duplicate
    /// issuance, changed clocks or numerical failure. Valid time is never rewound.
    pub fn issue(
        &mut self,
        now: FixturePhaseNow,
        permission: FixturePhaseResidualPermission,
    ) -> Result<FixturePhaseProposal<'_>, FixturePhaseError> {
        if self.automatic.is_some() {
            return Err(FixturePhaseError::AutomaticInputsRequired);
        }
        self.prepare_phase(now, permission, CorrectionDebt::Chart)?;
        self.proposal()
            .ok_or(FixturePhaseError::ValidationInvariant)
    }

    /// Prepare one checked role through the original exclusive slot.
    /// # Errors
    /// Preserve authority, time, expiry, permission and arithmetic refusal.
    fn prepare_phase(
        &mut self,
        now: FixturePhaseNow,
        permission: FixturePhaseResidualPermission,
        role: CorrectionDebt,
    ) -> Result<(), FixturePhaseError> {
        self.authority_ready()?;
        if self.issued.is_some() {
            return Err(FixturePhaseError::OutstandingOperation);
        }
        self.admit_issue_time(now)?;
        let obligation: &mut Obligation = self
            .obligation
            .as_mut()
            .ok_or(FixturePhaseError::NoReference)?;
        // A planner horizon can outlast the original contributors. Their
        // checks cover only this close. Even proven no effect consumed the
        // first operation and marked the surviving obligation residual.
        if let PhaseProducer::Catalogue {
            active, emission, ..
        } = &self.producer
            && (obligation.residual
                || now.active != *active
                || emission.map(FixtureConditionedEmission::closed_at) != Some(now.monotonic))
        {
            return Err(FixturePhaseError::TerminalCatalogue);
        }
        if obligation.expired
            || now.active >= obligation.active_deadline
            || now.monotonic >= obligation.monotonic_deadline
        {
            obligation.expired = true;
            return Err(FixturePhaseError::Expired);
        }
        if obligation.residual && permission != FixturePhaseResidualPermission::Allow {
            return Err(FixturePhaseError::ResidualPermission);
        }
        let ordinal: NonZeroU64 = self
            .cursor
            .next_ordinal()
            .ok_or(FixturePhaseError::CursorUnavailable)?;
        let remaining: ActiveAwakeDurationNs = obligation
            .active_deadline
            .duration_since(now.active)
            .map_err(|_| FixturePhaseError::Expired)?;
        let requested_debt: PhaseDebt = role.resolve(obligation.debt);
        // Automatic intent has different coordinates from the original chart
        // debt. The existing hard point cap must constrain the actual request.
        if requested_debt.point().abs() > self.profile.phase_cap {
            return Err(FixturePhaseError::PhaseEnvelope);
        }
        let correction_horizon: ActiveAwakeDurationNs =
            match (self.profile.adaptive, obligation.adaptive_area) {
                (Some(profile), Some(area)) => area.horizon(profile, requested_debt)?,
                (None, None) => remaining,
                _ => return Err(FixturePhaseError::ValidationInvariant),
            };
        let requested_active_duration: ActiveAwakeDurationNs =
            if correction_horizon.nanoseconds() < remaining.nanoseconds() {
                correction_horizon
            } else {
                remaining
            };
        let requested_active_deadline: ActiveAwakeNs = now
            .active
            .checked_add(requested_active_duration)
            .map_err(|_| FixturePhaseError::ClockOverflow)?;
        if requested_active_deadline > obligation.active_deadline {
            return Err(FixturePhaseError::ValidationInvariant);
        }
        let rates: PhaseRates = requested_debt
            .proposal(
                self.baseline.rate,
                correction_horizon,
                self.profile.transient_cap,
                self.profile.aggregate_cap,
            )
            .map_err(|source| FixturePhaseError::Numeric { source })?;
        // Record loss of continuity before exposing any proposal. Abandoning
        // the owner, even without running Drop, cannot undo this transition.
        if let PhaseProducer::Catalogue { feedback, .. } = &mut self.producer {
            **feedback = FixtureTerminalFeedback::Unsettled;
        }
        self.issued = Some(PendingOperation::Phase(Issued {
            ordinal,
            started: now,
            rates,
            correction_horizon,
            requested_active_duration,
            requested_active_deadline,
        }));
        Ok(())
    }

    /// Borrow an already-issued proposal without minting another operation.
    #[must_use]
    pub fn proposal(&self) -> Option<FixturePhaseProposal<'_>> {
        if self.automatic.is_some()
            || self.authority.is_some()
            || self.obligation.is_some_and(|v| v.expired)
        {
            return None;
        }
        Some(FixturePhaseProposal {
            issued: match self.issued.as_ref()? {
                PendingOperation::Phase(issued) => issued,
                PendingOperation::Baseline(_) | PendingOperation::Step(_) => return None,
            },
            obligation: self.obligation.as_ref()?,
        })
    }
}

/// One consuming terminal path; only outer rejection returns an unchanged owner.
#[must_use]
#[expect(
    clippy::large_enum_variant,
    reason = "Known settlement retains fixed inline facts and sole continuation; allocating after an actual effect would add an unsupported failure path."
)]
pub enum FixturePhaseSettlement<'producer, 'chart> {
    /// The event was not admitted and ownership is returned intact.
    OuterRejected {
        /// Original owner, including the outstanding operation and producer lease.
        owner: FixturePhasePlanOwner<'producer, 'chart>,
        /// Exact pre-consumption refusal.
        error: FixturePhaseError,
    },
    /// The ordinal was consumed, with no invented numerical effect or endpoints.
    ProvenNoEffect(FixturePhasePlanOwner<'producer, 'chart>),
    /// Known delivery was committed; no predecessor chart lifetime is retained.
    Known(FixturePhaseRetirement<'producer>),
    /// Current Unknown consumed and blocked the local operation permanently.
    Unknown(FixturePhaseBlocked<'producer>),
}

impl fmt::Debug for FixturePhaseSettlement<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseSettlement { .. }")
    }
}

/// Owned transfer custody without any predecessor-chart borrow or useful proposal.
struct Continuation<'producer> {
    /// The same model/profile/clock association moves through the sole custody slot.
    frequency: FrequencyState,
    /// Same window and intent move once; snapshots cannot restore authority.
    automatic: Option<AutomaticState>,
    /// Reserved source-emission credit survives every chart/owner transfer.
    baseline_round: Option<NonZeroU64>,
    /// Same exact clock relation moves through all take-once transfer paths.
    clock_relation: Option<ControllerClockRelation>,
    /// Exclusively leased producer transferred once, never cloned or reconstructed.
    producer: PhaseProducer<'producer>,
    /// Actual advanced cursor retaining consumption and historical endpoint marks.
    cursor: FixtureRateSettlementCursor,
    /// Checked fixture limits preserved for residual or genuinely fresh admission.
    profile: FixturePhaseProfile,
    /// Prior known baseline; fresh admission must explicitly supply its current base.
    baseline: FixturePhaseBaseline,
    /// Last admitted current readings, including valid rejected-resume observations.
    last_now: FixturePhaseNow,
    /// Only accepted-reference time survives; terminal observations cannot replace it.
    last_accepted_reference_active: Option<ActiveAwakeNs>,
    /// Monotone retirement that neither transfer path may silently revive.
    authority: Option<FixturePhaseRetirementReason>,
}

/// Owned committed settlement, with one optional transfer slot and actual chart.
///
/// The first returned owner borrows the actual replacement, so another live
/// transfer cannot borrow the same retirement concurrently:
///
/// ```compile_fail,E0499
/// use time_core::{FixturePhaseBaseline, FixturePhaseError, FixturePhaseNow,
///     FixturePhaseResidualPermission, FixturePhaseRetirement};
/// fn concurrent(retired: &mut FixturePhaseRetirement<'_>, now: FixturePhaseNow,
///     baseline: FixturePhaseBaseline) -> Result<(), FixturePhaseError> {
///     let first = retired.resume(now, FixturePhaseResidualPermission::Allow)?;
///     let second = retired.resume_fresh(now, baseline)?;
///     std::hint::black_box((first, second));
///     Ok(())
/// }
/// ```
#[must_use]
pub struct FixturePhaseRetirement<'producer> {
    /// Known automatic diagnostics survive taking the sole continuation.
    automatic_history: Option<FixtureAutomaticStatus>,
    /// Historical model diagnostics survive consumption of the continuation slot.
    frequency_history: Option<FixtureFrequencyHistory>,
    /// Sole producer-and-cursor transfer slot; taking either path empties it.
    continuation: Option<Continuation<'producer>>,
    /// Original typed known terminal event, retained independently of arithmetic.
    event: FixtureRateSettlement,
    /// Actual owned replacement chart or the original post-consumption chart error.
    replacement: Result<FixtureAffineChart, FixtureChartError>,
    /// New accounted debt and bound, or its exact baseline/numerical failure.
    debt: Result<PhaseDebt, FixturePhaseError>,
    /// Post-accounting policy refusal without erasing a computed signed remainder.
    refusal: Option<FixturePhaseError>,
    /// Prior carried debt and deadlines, preserving history when new accounting fails.
    original: Option<Obligation>,
    /// Original accepted source evidence, independent of transfer-slot consumption.
    provenance: Option<FixturePhaseProvenance>,
}

impl fmt::Debug for FixturePhaseRetirement<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseRetirement { .. }")
    }
}

/// Unknown terminal custody; no chart or useful continuation is manufactured.
#[must_use]
pub struct FixturePhaseBlocked<'producer> {
    /// Owned unresolved cursor and producer lease, with no recovery or issuance path.
    continuation: Continuation<'producer>,
    /// Actual current Unknown event whose ordinal was consumed and blocked.
    event: FixtureRateSettlement,
    /// Prior genuine source evidence retained strictly as historical metadata.
    provenance: Option<FixturePhaseProvenance>,
    /// Last known pre-Unknown debt; this cannot stand for unknown delivered phase.
    historical_debt: Option<PhaseDebt>,
}

impl FixturePhaseBlocked<'_> {
    /// Inspect terminal catalogue history without unblocking the cursor.
    #[must_use]
    pub fn catalogue_reference(
        &self,
    ) -> Option<(&FixtureConditionedEmission, &FixtureConditionedCombination)> {
        self.continuation.producer.catalogue_reference()
    }

    /// Copy historical diagnostics; Unknown grants no useful model projection.
    #[must_use]
    pub fn frequency_history(&self) -> Option<FixtureFrequencyHistory> {
        self.continuation.frequency.history()
    }
    /// Borrow the actually consumed unresolved cursor without a reset path.
    #[must_use]
    pub const fn cursor(&self) -> &FixtureRateSettlementCursor {
        &self.continuation.cursor
    }
    /// Borrow the original typed Unknown event.
    #[must_use]
    pub const fn event(&self) -> &FixtureRateSettlement {
        &self.event
    }
    /// Retain prior accepted source metadata as historical evidence only.
    #[must_use]
    pub const fn provenance(&self) -> Option<&FixturePhaseProvenance> {
        self.provenance.as_ref()
    }
    /// Historical pre-Unknown debt is not a new current residual.
    #[must_use]
    pub fn last_known_phase_seconds(&self) -> Option<f64> {
        self.historical_debt.map(|v| v.point())
    }
    /// Historical numerical bound; Unknown supplies no new debt calculation.
    #[must_use]
    pub fn last_known_phase_error_seconds(&self) -> Option<f64> {
        self.historical_debt.map(|v| v.error())
    }
}

impl fmt::Debug for FixturePhaseBlocked<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixturePhaseBlocked { .. }")
    }
}

/// Bind known terminal spans to the issued operation and supplied current readings.
/// # Errors
/// Reject a known span predating issuance or ending after supplied current
/// readings, active first. No-effect and Unknown invent no endpoints.
fn terminal_now(
    issued: Issued,
    event: FixtureRateSettlement,
    now: FixturePhaseNow,
) -> Result<(), FixturePhaseError> {
    if let FixtureRateSettlement::Completed(interval) | FixtureRateSettlement::Cancelled(interval) =
        event
    {
        if interval.span.active.0 < issued.started.active || now.active < interval.span.active.1 {
            return Err(FixturePhaseError::TimeRegression {
                clock: FixtureRateClock::ActiveAwake,
            });
        }
        if interval.span.effective.0 < issued.started.monotonic
            || now.monotonic < interval.span.effective.1
        {
            return Err(FixturePhaseError::TimeRegression {
                clock: FixtureRateClock::Monotonic,
            });
        }
    }
    Ok(())
}

/// Immutable issued-operation and terminal-span relationship before consumption.
struct TerminalRelationship {
    /// Actual issued record binding known spans to the local operation start.
    issued: Issued,
    /// Immutable typed terminal event; no requested rate or duration is substituted.
    event: FixtureRateSettlement,
    /// Supplied current readings required to contain each known same-domain end.
    now: FixturePhaseNow,
}

#[derive(Validate)]
/// Mandatory Garde adapter for the same issued-span admission rule.
struct RawTerminal {
    #[garde(custom(|value: &TerminalRelationship, (): &()| {
        terminal_now(value.issued, value.event, value.now)
            .map_err(|_| garde::Error::new("invalid issued terminal relationship"))
    }))]
    /// Complete issued-span relationship checked before any terminal consumption.
    value: TerminalRelationship,
}

/// Consume the shared issued-span relationship and its mandatory validation.
/// # Errors
/// Preserve the shared issued-span refusal or mandatory-validation
/// disagreement; no event, ordinal or endpoint has yet been consumed.
fn check_terminal(
    issued: Issued,
    event: FixtureRateSettlement,
    now: FixturePhaseNow,
) -> Result<(), FixturePhaseError> {
    let raw = RawTerminal {
        value: TerminalRelationship { issued, event, now },
    };
    let validated = raw.validate();
    terminal_now(issued, event, now)?;
    validated.map_err(|_| FixturePhaseError::ValidationInvariant)
}

/// Account only a known matching baseline and the newly delivered typed interval.
/// # Errors
/// Reject unavailable/changed baseline or missing carried debt/known interval;
/// otherwise preserve the numerical owner's exact post-settlement cause.
/// The caller already retains committed total delivery independently.
fn settled_debt(
    obligation: Option<Obligation>,
    event: FixtureRateSettlement,
    baseline: FixturePhaseBaseline,
    observed: Option<FixturePhaseBaseline>,
) -> Result<PhaseDebt, FixturePhaseError> {
    let known = observed.ok_or(FixturePhaseError::BaselineUnavailable)?;
    if known.rate.to_bits() != baseline.rate.to_bits() {
        return Err(FixturePhaseError::BaselineChanged);
    }
    let old = obligation.ok_or(FixturePhaseError::NoReference)?;
    let (FixtureRateSettlement::Completed(interval) | FixtureRateSettlement::Cancelled(interval)) =
        event
    else {
        return Err(FixturePhaseError::NoOutstandingOperation);
    };
    old.debt
        .settled(interval.rate, known.rate, interval.span.active_elapsed)
        .map_err(|source| FixturePhaseError::Numeric { source })
}

/// Classify post-accounting policy retirement without erasing its signed result.
fn continuation_refusal(
    profile: FixturePhaseProfile,
    baseline: FixturePhaseBaseline,
    obligation: Option<Obligation>,
    event: FixtureRateSettlement,
    debt: &Result<PhaseDebt, FixturePhaseError>,
    now: FixturePhaseNow,
) -> Option<FixturePhaseError> {
    let (Some(old), Ok(next)) = (obligation, debt) else {
        return None;
    };
    let (FixtureRateSettlement::Completed(interval) | FixtureRateSettlement::Cancelled(interval)) =
        event
    else {
        return None;
    };
    if interval.rate.abs() > profile.aggregate_cap {
        return Some(FixturePhaseError::DeliveredOutOfEnvelope);
    }
    if (old.debt.point() > 0.0 && interval.rate < baseline.rate)
        || (old.debt.point() < 0.0 && interval.rate > baseline.rate)
    {
        return Some(FixturePhaseError::DeliveredOppositeDirection);
    }
    if (old.debt.point() > 0.0 && next.point() < 0.0)
        || (old.debt.point() < 0.0 && next.point() > 0.0)
    {
        return Some(FixturePhaseError::DeliveredOvershoot);
    }
    if next.point().abs() > profile.phase_cap {
        return Some(FixturePhaseError::PhaseEnvelope);
    }
    if old.expired || now.active >= old.active_deadline || now.monotonic >= old.monotonic_deadline {
        return Some(FixturePhaseError::Expired);
    }
    None
}

impl<'producer, 'chart> FixturePhasePlanOwner<'producer, 'chart> {
    /// Move the actual producer lease and cursor into chart-independent custody.
    /// The prior readiness borrow and issued view do not escape this transfer.
    fn into_continuation(self) -> Continuation<'producer> {
        Continuation {
            frequency: self.frequency,
            automatic: self.automatic,
            baseline_round: self.baseline_round,
            clock_relation: self.clock_relation,
            producer: self.producer,
            cursor: self.cursor,
            profile: self.profile,
            baseline: self.baseline,
            last_now: self.last_now,
            last_accepted_reference_active: self.last_accepted_reference_active,
            authority: self.authority,
        }
    }

    /// Check the issued interval and its separate publication as one transaction.
    /// Unknown delivery must still consume the cursor. An out-of-segment current
    /// pair cannot erase supported historical endpoint evidence.
    /// # Errors
    /// Preserve the pending owner on an inconsistent in-segment publication.
    fn terminal_relation(
        &self,
        event: FixtureRateSettlement,
        now: FixturePhaseNow,
    ) -> Result<Option<ControllerClockRelation>, FixturePhaseError> {
        let mut relation: Option<ControllerClockRelation> =
            self.check_automatic_terminal(event, now)?;
        match event {
            // Neither event declares a delivered span. Keep the original automatic
            // NoEffect check and the manual owner's independent expiry latches.
            FixtureRateSettlement::Unknown { .. }
            | FixtureRateSettlement::ProvenNoEffect { .. } => return Ok(relation),
            FixtureRateSettlement::Completed(interval)
            | FixtureRateSettlement::Cancelled(interval) => {
                // Automatic settlement already checks both ends against the issuing
                // map. A manual operation can inherit a segment from a prior baseline.
                if self.automatic.is_none() && relation.is_some() {
                    for (active, monotonic) in [
                        (interval.span.active.0, interval.span.effective.0),
                        (interval.span.active.1, interval.span.effective.1),
                    ] {
                        let point: FixturePhaseNow =
                            FixturePhaseNow::new(interval.context, active, monotonic);
                        relation = ControllerClockRelation::stage(relation, point, None)?;
                    }
                }
            }
        }
        ControllerClockRelation::stage(relation, now, self.automatic.as_ref())
    }

    /// Consume the issued operation once its cursor has committed. Report
    /// the actual predecessor disposition and any historical prediction
    /// before debt or continuation checks. A chart plan has no waiting loan.
    fn record_settlement(
        &mut self,
        relation: Option<ControllerClockRelation>,
        now: FixturePhaseNow,
        completion: &super::FixtureRateSettlementCompletion,
        event: FixtureRateSettlement,
    ) {
        self.clock_relation = relation;
        self.last_now = now;
        self.issued = None;
        if let PhaseProducer::Catalogue {
            feedback,
            scores,
            slot,
            ..
        } = &mut self.producer
        {
            if let Some(custody) = slot {
                custody.receipt = Some(super::FixtureRateReceipt::recorded(completion, event));
            }
            let (_, ordinal): (FixtureRateClockContext, NonZeroU64) = event.identity();
            let prediction: Option<Result<crate::FixtureSettledPrediction, FixtureFrequencyError>> =
                match (self.authority, completion.kind()) {
                    (
                        None,
                        FixtureRateSettlementKind::Completed | FixtureRateSettlementKind::Cancelled,
                    ) => Some(scores.settled_prediction(
                        self.readiness.chart,
                        completion,
                        ordinal,
                        now.monotonic,
                    )),
                    (Some(_), _)
                    | (
                        None,
                        FixtureRateSettlementKind::ProvenNoEffect
                        | FixtureRateSettlementKind::Unknown,
                    ) => None,
                };
            **feedback = FixtureTerminalFeedback::Settled {
                ordinal,
                observed_at: now.monotonic,
                replacement: completion
                    .replacement()
                    .ok()
                    .flatten()
                    .map(FixtureAffineChart::frames),
                readiness: self.readiness.readiness(),
                retirement: self.authority,
                prediction,
            };
        }
    }

    /// Consume one issued operation through the existing total-rate receiver once.
    ///
    /// Stop/expiry does not prevent historical admission of a matching terminal.
    /// Only structural/identity/order rejection returns the original owner. Known
    /// numerical or policy failure remains inside the committed retirement.
    /// # Panics
    /// None: invalid optional state is an explicit outer refusal.
    pub fn settle(
        mut self,
        event: FixtureRateSettlement,
        observed_baseline: Option<FixturePhaseBaseline>,
        now: FixturePhaseNow,
    ) -> FixturePhaseSettlement<'producer, 'chart> {
        let Some(PendingOperation::Phase(issued)) = self.issued else {
            return FixturePhaseSettlement::OuterRejected {
                owner: self,
                error: FixturePhaseError::NoOutstandingOperation,
            };
        };
        let preflight: Result<Option<ControllerClockRelation>, FixturePhaseError> =
            check_now(self.last_now, &self.cursor, now)
                .and_then(|()| check_terminal(issued, event, now))
                .and_then(|()| self.terminal_relation(event, now));
        let relation: Option<ControllerClockRelation> = match preflight {
            Ok(value) => value,
            Err(error) => return FixturePhaseSettlement::OuterRejected { owner: self, error },
        };
        let predecessor = self.readiness.chart;
        let completion =
            match self
                .readiness
                .receive_rate_settlement(&mut self.cursor, predecessor, event)
            {
                Ok(completion) => completion,
                Err(source) => {
                    return FixturePhaseSettlement::OuterRejected {
                        owner: self,
                        error: FixturePhaseError::Delivery { source },
                    };
                }
            };
        self.record_settlement(relation, now, &completion, event);
        match completion.kind() {
            FixtureRateSettlementKind::ProvenNoEffect => {
                if let Some(state) = self.automatic.as_mut() {
                    state.pending = None;
                }
                if let Some(old) = self.obligation.as_mut() {
                    old.residual = true;
                    old.expired |= now.active >= old.active_deadline
                        || now.monotonic >= old.monotonic_deadline;
                }
                FixturePhaseSettlement::ProvenNoEffect(self)
            }
            FixtureRateSettlementKind::Unknown => {
                if let Some(state) = self.automatic.as_mut() {
                    state.invalidate();
                }
                self.frequency.unknown();
                let provenance = self.provenance;
                let historical_debt = self.historical_debt;
                FixturePhaseSettlement::Unknown(FixturePhaseBlocked {
                    continuation: self.into_continuation(),
                    event,
                    provenance,
                    historical_debt,
                })
            }
            FixtureRateSettlementKind::Completed | FixtureRateSettlementKind::Cancelled => {
                self.frequency
                    .rebase(predecessor, completion.effect(), completion.replacement());
                let debt = settled_debt(self.obligation, event, self.baseline, observed_baseline);
                let intent_obligation: Option<Obligation> = self.automatic_obligation();
                let intent_debt: Option<Result<PhaseDebt, FixturePhaseError>> =
                    self.complete_automatic(event, observed_baseline, now, None);
                let refusal = continuation_refusal(
                    self.profile,
                    self.baseline,
                    intent_obligation.or(self.obligation),
                    event,
                    intent_debt.as_ref().unwrap_or(&debt),
                    now,
                );
                let replacement = match completion.into_replacement() {
                    Ok(Some(chart)) => Ok(chart),
                    Ok(None) => Err(FixtureChartError::Invariant),
                    Err(error) => Err(error),
                };
                let original = self.obligation;
                let provenance = self.provenance;
                if let Ok(value) = &debt {
                    self.historical_debt = Some(*value);
                }
                let frequency_history = self.frequency.history();
                let automatic_history: Option<FixtureAutomaticStatus> = self.automatic_status();
                FixturePhaseSettlement::Known(FixturePhaseRetirement {
                    automatic_history,
                    frequency_history,
                    continuation: Some(self.into_continuation()),
                    event,
                    replacement,
                    debt,
                    refusal,
                    original,
                    provenance,
                })
            }
        }
    }
}

/// Owned settlement record for a new controlled catalogue after measured movement.
///
/// The earlier decision can no longer issue work. This transfer retains the
/// original pending ordinal, both clock floors and fixed operating limits.
/// The acquisition owner must bind this value to the actual clock allocation,
/// original operator positions and live permissions under the same guards.
/// It carries no estimate, correction debt or permission to issue.
///
/// ```compile_fail,E0382
/// use time_core::FixtureCatalogueHandoff;
/// fn duplicate(input: FixtureCatalogueHandoff) {
///     let first = input;
///     let second = input;
/// }
/// ```
#[must_use = "retain custody until fresh catalogue closure or retirement"]
pub struct FixtureCatalogueHandoff {
    /// Original charged operation sequence with both delivered endpoint floors.
    cursor: FixtureRateSettlementCursor,
    /// Last readings at acknowledgement. These can follow the delivery endpoints.
    acknowledged: FixturePhaseNow,
    /// Limits of the original fixed correction trial.
    profile: FixturePhaseProfile,
    /// The baseline confirmed at that settlement.
    baseline: FixturePhaseBaseline,
    /// Original checked quorum and distance ceiling, independent of working votes.
    limits: crate::combination::CatalogueLimits,
    /// Required independent support policy at the next guarded turn.
    budget: crate::FixtureOperatorFaultBudget,
    /// Actual map returned by the admitted movement.
    delivered: FixtureAffineChart,
}

impl fmt::Debug for FixtureCatalogueHandoff {
    /// Keep the chart, state and clock labels private.
    fn fmt(&self, sink: &mut fmt::Formatter<'_>) -> fmt::Result {
        sink.write_str("FixtureCatalogueHandoff { .. }")
    }
}

impl FixtureCatalogueHandoff {
    /// Consume the sole transfer at a guarded close on the newly measured chart.
    /// Preserve the configured quorum, distance ceiling and fault budget.
    /// The working population may change. Every measured series, including
    /// replaced inputs to the scores, must start at or after acknowledgement.
    /// The acquisition owner must verify the full capture brackets,
    /// real clock allocation and unchanged roster through this call.
    /// A failure spends the transfer and keeps the charged cursor inaccessible.
    ///
    /// # Errors
    /// Reject changed coordinates, a regressed reading, different comparison
    /// limits, missing support or a refused admission. Never return the prior
    /// cursor or its stored work.
    pub fn admit<'producer, 'chart>(
        self,
        reference: FixtureTerminalReference<'producer, 'chart>,
        active: ActiveAwakeNs,
        association: FixtureFrequencyClockAssociation,
    ) -> Result<FixturePhasePlanOwner<'producer, 'chart>, FixturePhaseError> {
        let context: FixtureRateClockContext = self.acknowledged.context;
        let now: FixturePhaseNow = FixturePhaseNow::new(context, active, reference.closed);
        check_now(self.acknowledged, &self.cursor, now)?;
        let issued: &FixtureAffineChart = reference.receiver.chart;
        super::super::reference_chart_mapping(&self.delivered, issued.frames(), issued.domain())
            .map_err(
                |source: FixtureReferenceInputError| FixturePhaseError::Reference { source },
            )?;
        if reference.emission().is_none()
            || self.limits != reference.scores.catalogue_limits()
            || !reference.scores.measured_since(self.acknowledged.monotonic)
            || reference
                .estimate()
                .and_then(FixtureConditionedCombination::operator_support)
                .filter(|support: &crate::FixtureOperatorSupport| support.budget() == self.budget)
                .and_then(|support: crate::FixtureOperatorSupport| support.bounds_q33())
                .is_none()
        {
            return Err(FixturePhaseError::NoReference);
        }
        // Keep the delivery sequence and both endpoints. Only the target of
        // the newly admitted measurement chart replaces the delivered target.
        let mut cursor: FixtureRateSettlementCursor = self.cursor;
        cursor.target_frame = issued.frames().target_frame();
        cursor.target_generation = issued.frames().target_generation();
        let (owner, admission): (
            FixturePhasePlanOwner<'producer, 'chart>,
            FixturePhaseReferenceAdmission,
        ) = FixturePhasePlanOwner::from_catalogue(
            reference,
            cursor,
            context,
            active,
            association,
            self.profile,
            self.baseline,
        )
        .map_err(|rejected: FixturePhaseConstructionRejected| rejected.into_parts().1)?;
        match admission {
            FixturePhaseReferenceAdmission::Accepted { .. } => Ok(owner),
            FixturePhaseReferenceAdmission::AdmittedNoPlan { reason, .. } => Err(reason),
        }
    }
}

impl<'producer> FixturePhaseRetirement<'producer> {
    /// Finish this terminal loan and carry its charged cursor to fresh evidence.
    /// Return custody only to the enclosing [`crate::FixturePendingReference::finish_with_handoff`].
    /// The callback never receives a transferable continuation. The caller
    /// must retain custody of the actual chart change and catalogue membership.
    /// Refusal consumes this retirement and permanently ends local transfer.
    ///
    /// # Errors
    /// Require a known, timely catalogue settlement with consistent accounting,
    /// a usable successor and an unspent, live operation sequence.
    pub fn reserve_catalogue_handoff(self) -> Result<(), FixturePhaseError> {
        let (_, estimate): (&FixtureConditionedEmission, &FixtureConditionedCombination) = self
            .catalogue_reference()
            .ok_or(FixturePhaseError::NoReference)?;
        let support: crate::FixtureOperatorSupport = estimate
            .operator_support()
            .ok_or(FixturePhaseError::NoReference)?;
        if support.bounds_q33().is_none() {
            return Err(FixturePhaseError::NoReference);
        }
        let prior: Continuation<'producer> = self
            .continuation
            .ok_or(FixturePhaseError::TransferConsumed)?;
        if let Some(reason) = prior.authority {
            return Err(FixturePhaseError::Retired { reason });
        }
        let _: PhaseDebt = self.debt?;
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let delivered: FixtureAffineChart = self
            .replacement
            .map_err(|source: FixtureChartError| FixturePhaseError::Chart { source })?;
        cursor_mapping(&prior.cursor, &delivered)?;
        let PhaseProducer::Catalogue {
            slot: Some(onward),
            scores,
            ..
        } = prior.producer
        else {
            return Err(FixturePhaseError::TerminalCatalogue);
        };
        if onward.handoff.is_some() {
            return Err(FixturePhaseError::TransferConsumed);
        }
        onward.handoff = Some(FixtureCatalogueHandoff {
            cursor: prior.cursor,
            acknowledged: prior.last_now,
            profile: prior.profile,
            baseline: prior.baseline,
            limits: scores.catalogue_limits(),
            budget: support.budget(),
            delivered,
        });
        Ok(())
    }

    /// Actual conditioned source history, independent of delivery success.
    #[must_use]
    pub fn catalogue_reference(
        &self,
    ) -> Option<(&FixtureConditionedEmission, &FixtureConditionedCombination)> {
        self.continuation.as_ref()?.producer.catalogue_reference()
    }

    /// Copy the historical rebase result without supplying a usable projection.
    /// The snapshot survives a successful take-once transfer.
    #[must_use]
    pub const fn frequency_history(&self) -> Option<FixtureFrequencyHistory> {
        self.frequency_history
    }
    /// Borrow the actual replacement or preserve its original composition error.
    /// # Errors
    /// Return the original post-consumption chart failure.
    pub const fn replacement(&self) -> Result<&FixtureAffineChart, FixtureChartError> {
        match &self.replacement {
            Ok(chart) => Ok(chart),
            Err(error) => Err(*error),
        }
    }

    /// Borrow the original typed known terminal event, including its delivered span.
    #[must_use]
    pub const fn event(&self) -> &FixtureRateSettlement {
        &self.event
    }
    /// Borrow the real cursor only until the take-once transfer consumes it.
    #[must_use]
    pub fn cursor(&self) -> Option<&FixtureRateSettlementCursor> {
        self.continuation.as_ref().map(|v| &v.cursor)
    }
    /// Historical original source metadata survives a successful transfer.
    #[must_use]
    pub const fn provenance(&self) -> Option<&FixturePhaseProvenance> {
        self.provenance.as_ref()
    }
    /// Copy the historical accounted remainder, even if policy prohibits its use.
    #[must_use]
    pub fn remaining_phase_seconds(&self) -> Option<f64> {
        self.debt.as_ref().ok().map(PhaseDebt::point)
    }
    /// Copy the separately retained historical numerical bound.
    #[must_use]
    pub fn remaining_phase_error_seconds(&self) -> Option<f64> {
        self.debt.as_ref().ok().map(PhaseDebt::error)
    }
    /// Last known signed debt survives failed baseline or numerical accounting.
    /// A prior value is historical, not an assertion of the unavailable remainder.
    #[must_use]
    pub fn last_known_phase_seconds(&self) -> Option<f64> {
        self.debt
            .as_ref()
            .ok()
            .copied()
            .or_else(|| self.original.map(|v| v.debt))
            .map(|v| v.point())
    }
    /// Bound paired with the same historical debt selection, including prior error.
    #[must_use]
    pub fn last_known_phase_error_seconds(&self) -> Option<f64> {
        self.debt
            .as_ref()
            .ok()
            .copied()
            .or_else(|| self.original.map(|v| v.debt))
            .map(|v| v.error())
    }
    /// Borrow the original debt failure or subsequent residual-policy refusal.
    #[must_use]
    pub fn debt_error(&self) -> Option<&FixturePhaseError> {
        match &self.debt {
            Err(error) => Some(error),
            Ok(_) => self.refusal.as_ref(),
        }
    }
    /// Original active deadline is historical, never reset by resume.
    #[must_use]
    pub fn active_deadline(&self) -> Option<ActiveAwakeNs> {
        self.original.map(|v| v.active_deadline)
    }
    /// Original independent monotonic deadline.
    #[must_use]
    pub fn monotonic_deadline(&self) -> Option<MonotonicNs> {
        self.original.map(|v| v.monotonic_deadline)
    }
    /// Last current readings remain in the actual transfer slot until consumed.
    #[must_use]
    pub fn current_time(&self) -> Option<FixturePhaseNow> {
        self.continuation.as_ref().map(|v| v.last_now)
    }

    /// Check the occupied transfer slot without yet recording either reading.
    /// A baseline transfer also has to establish clock consistency before commit.
    /// # Errors
    /// Reject chart failure, consumed custody, retired authority, terminal cursor
    /// or invalid context/order. Invalid context or regressed clocks mutate nothing.
    fn checked_transfer(
        &mut self,
        now: FixturePhaseNow,
    ) -> Result<&mut Continuation<'producer>, FixturePhaseError> {
        self.replacement()
            .map_err(|source| FixturePhaseError::Chart { source })?;
        let value: &mut Continuation<'producer> = self
            .continuation
            .as_mut()
            .ok_or(FixturePhaseError::TransferConsumed)?;
        value.producer.require_chart()?;
        if let Some(reason) = value.authority {
            return Err(FixturePhaseError::Retired { reason });
        }
        if value.cursor.status() != FixtureRateCursorStatus::Pending {
            return Err(FixturePhaseError::CursorUnavailable);
        }
        check_now(value.last_now, &value.cursor, now)?;
        Ok(value)
    }

    /// Retain valid current readings and expiry even if a later resume check fails.
    /// # Errors
    /// Refuse unavailable custody or invalid clocks before changing either fact.
    fn admit_transfer(&mut self, now: FixturePhaseNow) -> Result<(), FixturePhaseError> {
        let value: &mut Continuation<'producer> = self.checked_transfer(now)?;
        value.clock_relation =
            ControllerClockRelation::stage(value.clock_relation, now, value.automatic.as_ref())?;
        value.last_now = now;
        if let Some(old) = self.original.as_mut() {
            old.expired |=
                now.active >= old.active_deadline || now.monotonic >= old.monotonic_deadline;
        }
        Ok(())
    }

    /// Take the sole admitted custody slot and borrow its actual replacement chart.
    /// Only a completed transfer constructs the next local readiness owner.
    /// # Errors
    /// Reject a failed replacement or already consumed slot before moving custody.
    fn take_owner<'new>(
        &'new mut self,
        obligation: Option<Obligation>,
        baseline: FixturePhaseBaseline,
    ) -> Result<FixturePhasePlanOwner<'producer, 'new>, FixturePhaseError> {
        let chart = self
            .replacement
            .as_ref()
            .map_err(|source| FixturePhaseError::Chart { source: *source })?;
        let mut value: Continuation<'producer> = self
            .continuation
            .take()
            .ok_or(FixturePhaseError::TransferConsumed)?;
        if obligation.is_none()
            && let Some(state) = value.automatic.as_mut()
        {
            state.invalidate();
        }
        Ok(FixturePhasePlanOwner {
            frequency: value.frequency,
            automatic: value.automatic,
            baseline_round: value.baseline_round,
            clock_relation: value.clock_relation,
            producer: value.producer,
            readiness: FixtureReferenceInputState::new(chart),
            cursor: value.cursor,
            profile: value.profile,
            baseline,
            last_now: value.last_now,
            last_accepted_reference_active: value.last_accepted_reference_active,
            authority: value.authority,
            obligation,
            provenance: self.provenance,
            historical_debt: self
                .debt
                .as_ref()
                .ok()
                .copied()
                .or_else(|| self.original.map(|v| v.debt)),
            issued: None,
        })
    }

    /// Transfer one permitted residual context without issuing an operation.
    /// # Errors
    /// Reject consumed/retired/unknown/exhausted/expired/failed debt or missing
    /// permission before taking the producer/cursor slot. Historical facts remain.
    pub fn resume<'new>(
        &'new mut self,
        now: FixturePhaseNow,
        permission: FixturePhaseResidualPermission,
    ) -> Result<FixturePhasePlanOwner<'producer, 'new>, FixturePhaseError> {
        self.admit_transfer(now)?;
        if permission != FixturePhaseResidualPermission::Allow {
            return Err(FixturePhaseError::ResidualPermission);
        }
        let debt = *self
            .debt
            .as_ref()
            .map_err(|_| FixturePhaseError::NoReference)?;
        if let Some(error) = &self.refusal {
            return Err(match error {
                FixturePhaseError::Expired => FixturePhaseError::Expired,
                FixturePhaseError::DeliveredOutOfEnvelope => {
                    FixturePhaseError::DeliveredOutOfEnvelope
                }
                FixturePhaseError::DeliveredOppositeDirection => {
                    FixturePhaseError::DeliveredOppositeDirection
                }
                FixturePhaseError::DeliveredOvershoot => FixturePhaseError::DeliveredOvershoot,
                FixturePhaseError::PhaseEnvelope => FixturePhaseError::PhaseEnvelope,
                _ => FixturePhaseError::ValidationInvariant,
            });
        }
        let value = self
            .continuation
            .as_ref()
            .ok_or(FixturePhaseError::TransferConsumed)?;
        let mut old = self.original.ok_or(FixturePhaseError::NoReference)?;
        if old.expired {
            return Err(FixturePhaseError::Expired);
        }
        old.debt = debt;
        old.residual = true;
        let baseline = value.baseline;
        self.take_owner(Some(old), baseline)
    }

    /// Transfer a context-only owner for genuinely new evidence and a known base.
    ///
    /// Old expiry/debt failure is not inherited as new-source authority; stop,
    /// conflict, generation retirement and cursor terminal state still block.
    /// # Errors
    /// Reject invalid current clocks/base or an unavailable take-once slot first.
    pub fn resume_fresh<'new>(
        &'new mut self,
        now: FixturePhaseNow,
        known_current_baseline: FixturePhaseBaseline,
    ) -> Result<FixturePhasePlanOwner<'producer, 'new>, FixturePhaseError> {
        self.admit_transfer(now)?;
        let value = self
            .continuation
            .as_ref()
            .ok_or(FixturePhaseError::TransferConsumed)?;
        if known_current_baseline.rate.abs() > value.profile.aggregate_cap {
            return Err(FixturePhaseError::DeliveredOutOfEnvelope);
        }
        self.take_owner(None, known_current_baseline)
    }
}

#[cfg(test)]
#[path = "../../../tests/private/phase_plan_lifecycle.rs"]
mod tests;

/// Bounded stable-compensation refusal; no rejected clocks, rates or maps escape.
pub enum FixtureBaselineError {
    /// Existing phase/cursor/context guard rejected this operation.
    Phase {
        /// Exact existing phase/cursor cause without rejected payloads.
        source: FixturePhaseError,
    },
    /// Existing supported-model consumer refused this request.
    Frequency {
        /// Exact existing supported-model cause.
        source: FixtureFrequencyError,
    },
    /// Checked conversion or affine feedback failed.
    Numeric {
        /// Original checked conversion/transform cause.
        source: FixtureFrequencyNumericError,
    },
    /// The declared map does not match the actual basis, baseline or clock window.
    Map,
    /// This actual emission already reserved its one stable-base operation.
    ReusedEmission,
    /// The received event does not match this issued base operation.
    Receipt,
}
impl fmt::Debug for FixtureBaselineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureBaselineError { .. }")
    }
}
impl fmt::Display for FixtureBaselineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Phase { .. } => "fixture baseline: phase owner refused",
            Self::Frequency { .. } => "fixture baseline: model refused",
            Self::Numeric { .. } => "fixture baseline: numeric refusal",
            Self::Map => "fixture baseline: clock map refused",
            Self::ReusedEmission => "fixture baseline: emission already used",
            Self::Receipt => "fixture baseline: unmatched receipt",
        })
    }
}
impl std::error::Error for FixtureBaselineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Phase { source } => Some(source),
            Self::Frequency { source } => Some(source),
            Self::Numeric { source } => Some(source),
            _ => None,
        }
    }
}

/// Full immutable basis equality; no tag-only numerical substitution is admitted.
#[derive(Clone, Copy)]
struct ControllerBasis {
    /// Full checked source/target equality labels.
    frames: FixtureChartFrames,
    /// Exact supported geometry including its coefficient epoch.
    domain: FixtureChartDomain,
    /// Phase/rate and their independent error bits, in fixed order.
    coefficients: [u64; 4],
}
impl ControllerBasis {
    /// Capture already checked immutable coefficients and their error bits.
    fn from_chart(chart: &FixtureAffineChart) -> Self {
        Self {
            frames: chart.frames(),
            domain: chart.domain(),
            coefficients: [
                chart.phase_at_reference_seconds().to_bits(),
                chart.rate_seconds_per_second().to_bits(),
                chart.phase_coefficient_roundoff_seconds().to_bits(),
                chart
                    .rate_coefficient_roundoff_seconds_per_second()
                    .to_bits(),
            ],
        }
    }
    /// Compare complete geometry without granting any native identity.
    fn matches(self, chart: &FixtureAffineChart) -> bool {
        let other = Self::from_chart(chart);
        self.frames == other.frames
            && self.coefficients == other.coefficients
            && self.domain.start() == other.domain.start()
            && self.domain.common_reference() == other.domain.common_reference()
            && self.domain.end() == other.domain.end()
    }
}

/// Actual one-slot baseline command retained by the existing exclusive owner.
#[derive(Clone, Copy)]
struct BaselineIssued {
    /// Current shared persistent cursor identity reserved by this operation.
    ordinal: NonZeroU64,
    /// Exact clocks at request admission, bounding the known old-rate span.
    started: FixturePhaseNow,
    /// Original active request cutoff; no acknowledgement renews it.
    active_deadline: ActiveAwakeNs,
    /// Original monotonic cutoff bounded by the declared map segment.
    monotonic_deadline: MonotonicNs,
    /// Genuine accepted frequency emission consumed by this request.
    round: NonZeroU64,
    /// Checked desired/clipped request and its arithmetic enclosure.
    numbers: BaselineRequest,
    /// Immutable full-basis map admitted at issue time.
    map: FixtureControllerClockMap,
    /// Known old achieved rate; requested rate never substitutes for it.
    old_baseline: FixturePhaseBaseline,
}
/// Borrowed requested compensation; no method converts it into an achieved baseline.
///
/// ```compile_fail,E0505
/// use time_core::{FixtureBaselineError, FixtureBaselineFeedback, FixtureControllerClockMap,
///     FixturePhaseNow, FixturePhasePlanOwner};
/// fn stale(mut owner: FixturePhasePlanOwner<'_, '_>, map: FixtureControllerClockMap,
///     now: FixturePhaseNow, event: FixtureBaselineFeedback) -> Result<(), FixtureBaselineError> {
///     let proposal = owner.issue_baseline(map, now)?;
///     let settled = owner.settle_baseline(event, now);
///     std::hint::black_box(proposal.ordinal());
///     std::hint::black_box(settled);
///     Ok(())
/// }
/// ```
pub struct FixtureBaselineProposal<'a> {
    /// Borrow of the actual one pending operation, never an owned issuer token.
    issued: &'a BaselineIssued,
}
impl FixtureBaselineProposal<'_> {
    /// Sole shared-cursor operation ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> NonZeroU64 {
        self.issued.ordinal
    }
    /// Actual accepted frequency emission reserved for this request.
    #[must_use]
    pub const fn emitted_round(&self) -> NonZeroU64 {
        self.issued.round
    }
    /// Requested additive stable displacement per active second.
    #[must_use]
    pub fn requested_rate(&self) -> f64 {
        self.issued.numbers.requested()
    }
    /// Unclipped desire, separate from policy clipping and achievement.
    #[must_use]
    pub fn desired_rate(&self) -> f64 {
        self.issued.numbers.desired()
    }
    /// Arithmetic/map error on the unclipped desire, not statistical uncertainty.
    #[must_use]
    pub fn desired_error(&self) -> f64 {
        self.issued.numbers.desired_error()
    }
    /// Whether the explicit aggregate cap clipped the numerical desire.
    #[must_use]
    pub fn clipped(&self) -> bool {
        self.issued.numbers.clipped()
    }
    /// Original independent monotonic request deadline.
    #[must_use]
    pub const fn monotonic_deadline(&self) -> MonotonicNs {
        self.issued.monotonic_deadline
    }
    /// Original active-awake request deadline.
    #[must_use]
    pub const fn active_deadline(&self) -> ActiveAwakeNs {
        self.issued.active_deadline
    }
}
impl fmt::Debug for FixtureBaselineProposal<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureBaselineProposal { .. }")
    }
}

/// Checked Known receipt, distinct from a requested rate and native authority.
///
/// ```compile_fail,E0451
/// use time_core::FixtureBaselineCompletion;
/// fn bypass(base: FixtureBaselineCompletion) {
///     let _ = FixtureBaselineCompletion { achieved: todo!(), ..base };
/// }
/// ```
#[derive(Clone, Copy)]
pub struct FixtureBaselineCompletion {
    /// Known old total rate and exact effective boundary on both clocks.
    delivery: super::FixtureSettledRateInterval,
    /// Separately known achieved new base at the interval endpoint.
    achieved: FixturePhaseBaseline,
    /// Rate-effect chart step after the constant-delivery intermediate target.
    final_frames: FixtureChartFrames,
}
impl FixtureBaselineCompletion {
    /// Retain an explicitly known old-rate interval and achieved rate at its endpoint.
    /// Current identity, exact start, actual old rate and clocks belong to the receiver.
    /// # Errors
    /// Reject a broken two-step frame chain without constructing a receipt.
    pub fn new(
        delivery: super::FixtureSettledRateInterval,
        achieved: FixturePhaseBaseline,
        final_frames: FixtureChartFrames,
    ) -> Result<Self, FixtureBaselineError> {
        let raw = RawBaselineCompletion {
            value: Self {
                delivery,
                achieved,
                final_frames,
            },
        };
        let validated = raw.validate();
        baseline_completion_rule(&raw.value)?;
        validated.map_err(|_| FixtureBaselineError::Phase {
            source: FixturePhaseError::ValidationInvariant,
        })?;
        Ok(raw.value)
    }
}
/// Check the complete immutable two-step descriptor before publishing a receipt.
/// # Errors
/// Preserve mapping mismatch and the checked full endpoint-cycle refusal.
fn baseline_completion_rule(value: &FixtureBaselineCompletion) -> Result<(), FixtureBaselineError> {
    let delivery = value.delivery;
    let final_frames = value.final_frames;
    if final_frames.source_frame() != delivery.frames.target_frame()
        || final_frames.source_generation() != delivery.frames.target_generation()
    {
        return Err(FixtureBaselineError::Receipt);
    }
    FixtureChartFrames::new(
        delivery.frames.source_frame(),
        delivery.frames.source_generation(),
        final_frames.target_frame(),
        final_frames.target_generation(),
    )
    .map_err(|source| FixtureBaselineError::Phase {
        source: FixturePhaseError::Chart { source },
    })?;
    Ok(())
}
#[derive(Validate)]
/// Mandatory whole immutable receipt-construction group.
struct RawBaselineCompletion {
    #[garde(custom(|value: &FixtureBaselineCompletion, (): &()| {
        baseline_completion_rule(value).map_err(|_| garde::Error::new("invalid baseline receipt descriptor"))
    }))]
    /// Existing immutable typed operands plus their changed frame relationship.
    value: FixtureBaselineCompletion,
}
impl fmt::Debug for FixtureBaselineCompletion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureBaselineCompletion { .. }")
    }
}
/// Actual modeled terminal observation; equal rates never imply `ProvenNoEffect`.
#[derive(Clone, Copy)]
pub enum FixtureBaselineFeedback {
    /// Known old-rate delivery and explicitly achieved new stable base.
    Known(FixtureBaselineCompletion),
    /// Explicit absence of a base change; no endpoint or delivered rate is invented.
    ProvenNoEffect {
        /// Actual clock association of the matching operation.
        context: FixtureRateClockContext,
        /// Exact pending shared cursor identity.
        ordinal: NonZeroU64,
    },
    /// Uncertain effect or effective boundary, irreversibly blocking this cursor.
    Unknown {
        /// Actual uncertain operation's clock association.
        context: FixtureRateClockContext,
        /// Shared ordinal consumed into unresolved custody.
        ordinal: NonZeroU64,
    },
}
impl FixtureBaselineFeedback {
    /// Retain the exact modeled terminal identity; no endpoint is invented.
    fn terminal(self) -> FixtureRateSettlement {
        match self {
            Self::Known(receipt) => FixtureRateSettlement::Completed(receipt.delivery),
            Self::ProvenNoEffect { context, ordinal } => {
                FixtureRateSettlement::ProvenNoEffect { context, ordinal }
            }
            Self::Unknown { context, ordinal } => {
                FixtureRateSettlement::Unknown { context, ordinal }
            }
        }
    }
}
impl fmt::Debug for FixtureBaselineFeedback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureBaselineFeedback { .. }")
    }
}

/// Consume-once result of the same owner's baseline operation.
#[must_use]
#[expect(
    clippy::large_enum_variant,
    reason = "The bounded inline result returns the original owner on rejection and retains known producer/cursor custody and model history without a success-path heap allocation; no variant is input-sized."
)]
pub enum FixtureBaselineSettlement<'producer, 'chart> {
    /// Admission failed without consuming the original issued owner.
    OuterRejected {
        /// Original actual owner, still retaining its pending request and credit.
        owner: FixturePhasePlanOwner<'producer, 'chart>,
        /// Exact bounded structural/current-context refusal.
        error: FixtureBaselineError,
    },
    /// The request/ordinal was consumed without an invented correction.
    ProvenNoEffect(FixturePhasePlanOwner<'producer, 'chart>),
    /// Known effect custody, including post-consumption numerical failure.
    Known(FixtureBaselineRetirement<'producer>),
    /// Uncertain effect consumes/blocks the shared cursor.
    Unknown(FixturePhaseBlocked<'producer>),
}
impl fmt::Debug for FixtureBaselineSettlement<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureBaselineSettlement { .. }")
    }
}
/// Known achieved-base history plus the same take-once producer/cursor continuation.
pub struct FixtureBaselineRetirement<'producer> {
    /// Existing take-once producer/cursor custody and committed chart/debt history.
    inner: FixturePhaseRetirement<'producer>,
    /// Known actual new base, retained independently of all later failures.
    achieved: FixturePhaseBaseline,
    /// Absolute Cold rebound to the actual final basis, or its original refusal.
    map: Result<FixtureControllerClockMap, FixtureBaselineError>,
    /// Bit-level baseline change, independently of a rounded zero gradient.
    changed: bool,
    /// Original post-consumption transform refusal, retained independently of custody.
    failure: Option<FixtureBaselineError>,
    /// Original active-awake cutoff for the issued baseline operation.
    active_deadline: ActiveAwakeNs,
    /// Original monotonic cutoff, already limited by the issuing map.
    monotonic_deadline: MonotonicNs,
    /// Base-operation deadline/cap refusal, distinct from retired old phase debt.
    operation_refusal: Option<FixturePhaseError>,
}
impl fmt::Debug for FixtureBaselineRetirement<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureBaselineRetirement { .. }")
    }
}
impl<'producer> FixtureBaselineRetirement<'producer> {
    /// Borrow the actual replacement or retained post-consumption chart failure.
    /// # Errors
    /// Return the exact retained descriptor/composition failure without a refund.
    pub fn replacement(&self) -> Result<&FixtureAffineChart, &FixtureBaselineError> {
        self.inner
            .replacement
            .as_ref()
            .map_err(|_| self.failure.as_ref().unwrap_or(&INTERNAL_BASELINE_REFUSAL))
    }
    /// Exact retained transform failure after the matching event was consumed.
    #[must_use]
    pub fn feedback_error(&self) -> Option<&FixtureBaselineError> {
        self.failure.as_ref()
    }
    /// Original finite obligation deadlines remain historical across the base change.
    #[must_use]
    pub fn original_phase_deadlines(&self) -> (Option<ActiveAwakeNs>, Option<MonotonicNs>) {
        (
            self.inner.active_deadline(),
            self.inner.monotonic_deadline(),
        )
    }
    /// Actual cap/deadline refusal after the achieved fact was retained.
    #[must_use]
    pub fn continuation_error(&self) -> Option<&FixturePhaseError> {
        self.operation_refusal.as_ref()
    }
    /// Borrow the exact committed old finite-delivery event independently of feedback.
    #[must_use]
    pub const fn event(&self) -> &FixtureRateSettlement {
        self.inner.event()
    }
    /// The shared consumed cursor remains observable until custody is transferred.
    #[must_use]
    pub fn cursor(&self) -> Option<&FixtureRateSettlementCursor> {
        self.inner.cursor()
    }
    /// Observe the original automatic correction history without restoring credit.
    #[must_use]
    pub fn automatic_status(&self) -> Option<FixtureAutomaticStatus> {
        self.inner.automatic_status()
    }
    /// Borrow the separate prediction cause while this retirement owns the slot.
    #[must_use]
    pub fn automatic_prediction_failure(&self) -> Option<&FixtureAutomaticError> {
        self.inner.automatic_prediction_failure()
    }
    /// Known achieved fact survives numeric/profile failure and continuation consumption.
    #[must_use]
    pub const fn achieved_baseline(&self) -> FixturePhaseBaseline {
        self.achieved
    }
    /// Borrow model history without granting current projection or issuance.
    #[must_use]
    pub const fn frequency_history(&self) -> Option<FixtureFrequencyHistory> {
        self.inner.frequency_history()
    }
    /// Return the rebound current map or original post-consumption cause.
    /// # Errors
    /// Borrow the exact original map-transform refusal; no replacement is invented.
    pub fn clock_map(&self) -> Result<&FixtureControllerClockMap, &FixtureBaselineError> {
        self.map.as_ref()
    }
    /// Resume at most once; changed baseline admits context only, not fresh debt.
    /// # Errors
    /// Preserve unavailable map, profile/authority/cursor and consumed-transfer causes.
    pub fn resume<'a>(
        &'a mut self,
        now: FixturePhaseNow,
        permission: FixturePhaseResidualPermission,
    ) -> Result<FixturePhasePlanOwner<'producer, 'a>, FixtureBaselineError> {
        self.transfer_ready(now)?;
        let owner = if self.changed || self.inner.original.is_none() {
            self.inner.resume_fresh(now, self.achieved)
        } else {
            self.inner.resume(now, permission)
        };
        owner.map_err(|source| FixtureBaselineError::Phase { source })
    }
    /// Transfer context only, retaining history without creating fresh phase debt.
    /// The known baseline is the private actual achieved fact, never a new input.
    /// # Errors
    /// Preserve consumed/retired/cursor/profile failures after admitting current clocks.
    pub fn resume_fresh<'a>(
        &'a mut self,
        now: FixturePhaseNow,
    ) -> Result<FixturePhasePlanOwner<'producer, 'a>, FixtureBaselineError> {
        self.transfer_ready(now)?;
        self.inner
            .resume_fresh(now, self.achieved)
            .map_err(|source| FixtureBaselineError::Phase { source })
    }
    /// Recheck both original cutoffs and the current pair before either transfer.
    /// Keep admitted clock evidence even when residual permission is later denied.
    /// # Errors
    /// Latch expiry without extrapolating the map. Invalid clocks and unavailable
    /// custody leave the last admitted readings and the historical delivery intact.
    fn transfer_ready(&mut self, now: FixturePhaseNow) -> Result<(), FixtureBaselineError> {
        if self.failure.is_some() || self.operation_refusal.is_some() {
            return Err(FixtureBaselineError::Receipt);
        }
        let map: &mut FixtureControllerClockMap = self
            .map
            .as_mut()
            .map_err(|_| FixtureBaselineError::Receipt)?;
        let value: &mut Continuation<'producer> = self
            .inner
            .checked_transfer(now)
            .map_err(|source| FixtureBaselineError::Phase { source })?;
        if now.monotonic <= map.valid_until() {
            let relation: ControllerClockRelation =
                value.clock_relation.ok_or(FixtureBaselineError::Map)?;
            let (updated, observed): (ControllerClockRelation, FixtureControllerClockMap) =
                relation.admit_map(*map, now)?;
            value.clock_relation = Some(updated);
            *map = observed;
        }
        if now.active >= self.active_deadline || now.monotonic >= self.monotonic_deadline {
            self.operation_refusal = Some(FixturePhaseError::Expired);
            return Err(FixtureBaselineError::Phase {
                source: FixturePhaseError::Expired,
            });
        }
        Ok(())
    }
}

impl FixturePhasePlanOwner<'_, '_> {
    /// Reserve one model-derived requested base, never an acknowledged baseline.
    /// The actual supported model, complete map/baseline and shared cursor are checked here.
    /// # Errors
    /// Refuse pending, retired, stale/reused emission, map/time or arithmetic failures.
    pub fn issue_baseline(
        &mut self,
        map: FixtureControllerClockMap,
        now: FixturePhaseNow,
    ) -> Result<FixtureBaselineProposal<'_>, FixtureBaselineError> {
        self.authority_ready()
            .map_err(|source| FixtureBaselineError::Phase { source })?;
        self.producer
            .require_chart()
            .map_err(|source: FixturePhaseError| FixtureBaselineError::Phase { source })?;
        if self.issued.is_some() {
            return Err(FixtureBaselineError::Phase {
                source: FixturePhaseError::OutstandingOperation,
            });
        }
        cursor_mapping(&self.cursor, self.chart())
            .map_err(|source| FixtureBaselineError::Phase { source })?;
        check_now(self.last_now, &self.cursor, now)
            .map_err(|source| FixtureBaselineError::Phase { source })?;
        if !self.frequency.is_enabled() {
            return Err(FixtureBaselineError::Frequency {
                source: FixtureFrequencyError::Disabled,
            });
        }
        let (relation, map): (ControllerClockRelation, FixtureControllerClockMap) =
            self.prepare_controller_map(map, now)?;
        self.clock_relation = Some(relation);
        self.last_now = now;
        let operands = BaselineOperands {
            chart_rate: self.chart().rate_seconds_per_second(),
            chart_rate_error: self.chart().rate_coefficient_roundoff_seconds_per_second(),
            actual_rate: map.numbers().rate(),
            actual_rate_error: map.numbers().rate_error(),
            active_ratio: map.numbers().ratio(),
            active_ratio_error: map.numbers().ratio_error(),
            baseline: self.baseline.rate,
            cap: self.profile.aggregate_cap,
        };
        let (round, numbers) = self
            .frequency
            .baseline_request(
                self.readiness.chart,
                self.cursor.context,
                now.monotonic,
                operands,
            )
            .map_err(|source| FixtureBaselineError::Frequency { source })?;
        if self.baseline_round.is_some_and(|old| round <= old) {
            return Err(FixtureBaselineError::ReusedEmission);
        }
        let (active_deadline, mono) = deadlines(self.profile, now)
            .map_err(|source| FixtureBaselineError::Phase { source })?;
        let ordinal = self
            .cursor
            .next_ordinal()
            .ok_or(FixtureBaselineError::Phase {
                source: FixturePhaseError::CursorUnavailable,
            })?;
        self.record_automatic_pending(map);
        self.baseline_round = Some(round);
        self.issued = Some(PendingOperation::Baseline(BaselineIssued {
            ordinal,
            started: now,
            active_deadline,
            monotonic_deadline: mono.min(map.valid_until()),
            round,
            numbers,
            map,
            old_baseline: self.baseline,
        }));
        self.baseline_proposal()
            .ok_or(FixtureBaselineError::Receipt)
    }
    /// Borrow the existing base proposal without another credit or clock read.
    #[must_use]
    pub fn baseline_proposal(&self) -> Option<FixtureBaselineProposal<'_>> {
        if self.authority.is_some() {
            return None;
        }
        match self.issued.as_ref()? {
            PendingOperation::Baseline(issued) => Some(FixtureBaselineProposal { issued }),
            PendingOperation::Phase(_) | PendingOperation::Step(_) => None,
        }
    }
}

/// This sentinel is unreachable after a successful affine feedback construction;
/// exact failure diagnostics are retained in `failure` before any useful resume.
const INTERNAL_BASELINE_REFUSAL: FixtureBaselineError = FixtureBaselineError::Receipt;

/// Current pending request and exact immutable terminal relationship.
struct BaselineTerminal {
    /// Actual pending operation retained by the exclusive owner.
    issued: BaselineIssued,
    /// Supplied immutable event whose current relationship is checked here.
    event: FixtureBaselineFeedback,
    /// Supplied current clocks containing every admitted known endpoint.
    now: FixturePhaseNow,
}
/// Check all caller-declared receipt relationships before consuming any ordinal.
/// # Errors
/// Refuse context/identity, wrong old baseline, endpoint or affine segment mismatch.
fn baseline_terminal(value: &BaselineTerminal) -> Result<(), FixtureBaselineError> {
    let (context, ordinal) = match value.event {
        FixtureBaselineFeedback::Known(receipt) => {
            (receipt.delivery.context, receipt.delivery.ordinal)
        }
        FixtureBaselineFeedback::ProvenNoEffect { context, ordinal }
        | FixtureBaselineFeedback::Unknown { context, ordinal } => (context, ordinal),
    };
    if context != value.issued.started.context || ordinal != value.issued.ordinal {
        return Err(FixtureBaselineError::Receipt);
    }
    if let FixtureBaselineFeedback::Known(receipt) = value.event {
        let span = receipt.delivery.span;
        if receipt.delivery.rate.to_bits() != value.issued.old_baseline.rate.to_bits()
            || span.active.0 != value.issued.started.active
            || span.effective.0 != value.issued.started.monotonic
            || span.active.1 > value.now.active
            || span.effective.1 > value.now.monotonic
        {
            return Err(FixtureBaselineError::Receipt);
        }
        if span.effective.1 <= value.issued.map.valid_until() {
            value.issued.map.at(FixturePhaseNow::new(
                context,
                span.active.1,
                span.effective.1,
            ))?;
            // Inside the admitted domain, the actual operation must also fit
            // the same bounds; expired maps authorize no extrapolated guard.
            let mono = span
                .effective
                .1
                .duration_since(span.effective.0)
                .map_err(|_| FixtureBaselineError::Map)?;
            check_active_ratio_span(
                span.active_elapsed,
                mono,
                value.issued.map.numbers().ratio(),
                value.issued.map.numbers().ratio_error(),
            )
            .map_err(|source| FixtureBaselineError::Numeric { source })?;
        }
    }
    Ok(())
}
#[derive(Validate)]
/// Mandatory current pending-operation/terminal relationship adapter.
struct RawBaselineTerminal {
    #[garde(custom(|value: &BaselineTerminal, (): &()| {
        baseline_terminal(value).map_err(|_| garde::Error::new("invalid matched baseline receipt"))
    }))]
    /// Complete actual relationship, validated before cursor consumption.
    value: BaselineTerminal,
}
/// Mandatory whole-group validation of the same real pending-operation rule.
/// # Errors
/// Preserve the original relationship cause or report validation disagreement.
fn check_baseline_terminal(value: BaselineTerminal) -> Result<(), FixtureBaselineError> {
    let raw = RawBaselineTerminal { value };
    let validated = raw.validate();
    baseline_terminal(&raw.value)?;
    validated.map_err(|_| FixtureBaselineError::Phase {
        source: FixturePhaseError::ValidationInvariant,
    })
}

/// Compose the already committed finite delivery with the continuous rate effect.
/// # Errors
/// Retain chart or numeric failure after commitment; no cursor is refunded.
fn baseline_feedback_charts(
    predecessor: &FixtureAffineChart,
    completion: &super::FixtureRateSettlementCompletion,
    issued: &BaselineIssued,
    receipt: FixtureBaselineCompletion,
) -> Result<(FixtureAffineChart, FixtureAffineChart), FixtureBaselineError> {
    let constant = completion
        .effect()
        .map_err(|source| FixtureBaselineError::Phase {
            source: FixturePhaseError::Chart { source },
        })?
        .ok_or(FixtureBaselineError::Receipt)?;
    // The constant receiver has already committed and constructed its actual
    // intermediate replacement; preserve its original failure before extending.
    completion
        .replacement()
        .map_err(|source| FixtureBaselineError::Phase {
            source: FixturePhaseError::Chart { source },
        })?
        .ok_or(FixtureBaselineError::Receipt)?;
    if receipt.delivery.span.effective.1 > issued.map.valid_until() {
        return Err(FixtureBaselineError::Map);
    }
    let affine = FixtureAffineChart::baseline_rate_effect(
        receipt.final_frames,
        predecessor.domain(),
        issued.map.numbers().ratio(),
        issued.map.numbers().ratio_error(),
        issued.old_baseline.rate,
        receipt.achieved.rate,
        receipt.delivery.span.effective.1,
    )
    .map_err(|source| FixtureBaselineError::Numeric { source })?;
    // Fixed RN association is predecessor.compose(constant.compose(affine));
    // sequential predecessor composition can have different point bits.
    let effect = constant
        .compose(&affine)
        .map_err(|source| FixtureBaselineError::Phase {
            source: FixturePhaseError::Chart { source },
        })?;
    let replacement =
        predecessor
            .compose(&effect)
            .map_err(|source| FixtureBaselineError::Phase {
                source: FixturePhaseError::Chart { source },
            })?;
    Ok((effect, replacement))
}

impl<'producer, 'chart> FixturePhasePlanOwner<'producer, 'chart> {
    /// Consume one matched stable-base receipt through the existing shared cursor.
    /// Known achieved facts survive arithmetic, cap, stop and deadline refusal.
    /// # Panics
    /// None: absent pending state and malformed receipts are explicit outer refusals.
    pub fn settle_baseline(
        mut self,
        event: FixtureBaselineFeedback,
        now: FixturePhaseNow,
    ) -> FixtureBaselineSettlement<'producer, 'chart> {
        let Some(PendingOperation::Baseline(issued)) = self.issued else {
            return FixtureBaselineSettlement::OuterRejected {
                owner: self,
                error: FixtureBaselineError::Phase {
                    source: FixturePhaseError::NoOutstandingOperation,
                },
            };
        };
        let preflight = check_now(self.last_now, &self.cursor, now)
            .map_err(|source| FixtureBaselineError::Phase { source })
            .and_then(|()| check_baseline_terminal(BaselineTerminal { issued, event, now }));
        if let Err(error) = preflight {
            return FixtureBaselineSettlement::OuterRejected { owner: self, error };
        }
        let relation = match self.baseline_terminal_relation(&issued, event, now) {
            Ok(value) => value,
            Err(error) => return FixtureBaselineSettlement::OuterRejected { owner: self, error },
        };
        let predecessor = self.readiness.chart;
        let terminal = event.terminal();
        let consumed = match event {
            FixtureBaselineFeedback::Known(receipt) => self.readiness.receive_baseline_settlement(
                &mut self.cursor,
                predecessor,
                receipt.delivery,
                receipt.final_frames,
            ),
            _ => self
                .readiness
                .receive_rate_settlement(&mut self.cursor, predecessor, terminal),
        };
        let completion = match consumed {
            Ok(value) => value,
            Err(source) => {
                return FixtureBaselineSettlement::OuterRejected {
                    owner: self,
                    error: FixtureBaselineError::Phase {
                        source: FixturePhaseError::Delivery { source },
                    },
                };
            }
        };
        self.last_now = now;
        self.clock_relation = relation;
        self.issued = None;
        match event {
            FixtureBaselineFeedback::ProvenNoEffect { .. } => {
                if let Some(state) = self.automatic.as_mut() {
                    state.pending = None;
                }
                if let Some(old) = self.obligation.as_mut() {
                    old.residual = true;
                    old.expired |= now.active >= old.active_deadline
                        || now.monotonic >= old.monotonic_deadline;
                }
                FixtureBaselineSettlement::ProvenNoEffect(self)
            }
            FixtureBaselineFeedback::Unknown { .. } => {
                if let Some(state) = self.automatic.as_mut() {
                    state.invalidate();
                }
                self.frequency.unknown();
                let provenance = self.provenance;
                let historical_debt = self.historical_debt;
                FixtureBaselineSettlement::Unknown(FixturePhaseBlocked {
                    continuation: self.into_continuation(),
                    event: terminal,
                    provenance,
                    historical_debt,
                })
            }
            FixtureBaselineFeedback::Known(receipt) => {
                self.finish_baseline(predecessor, &completion, &issued, receipt, terminal, now)
            }
        }
    }

    /// Retain only clock observations inside the admitted map segment.
    /// `ProvenNoEffect` changes neither baseline/model nor source credit; `Unknown` blocks.
    /// # Errors
    /// Refuse an inconsistent known/in-segment clock relation before consumption.
    fn baseline_terminal_relation(
        &self,
        issued: &BaselineIssued,
        event: FixtureBaselineFeedback,
        now: FixturePhaseNow,
    ) -> Result<Option<ControllerClockRelation>, FixtureBaselineError> {
        let endpoint: Option<FixturePhaseNow> = match event {
            FixtureBaselineFeedback::Known(receipt) => Some(FixturePhaseNow::new(
                receipt.delivery.context,
                receipt.delivery.span.active.1,
                receipt.delivery.span.effective.1,
            )),
            FixtureBaselineFeedback::ProvenNoEffect { .. } => None,
            FixtureBaselineFeedback::Unknown { .. } => return Ok(self.clock_relation),
        };
        let mut relation: ControllerClockRelation =
            self.clock_relation.ok_or(FixtureBaselineError::Map)?;
        for observed in [endpoint, Some(now)].into_iter().flatten() {
            relation = relation.observe_terminal(&issued.map, observed)?;
        }
        Ok(Some(relation))
    }

    /// Finish post-consumption arithmetic; no outer rejection or refund is possible.
    fn finish_baseline(
        mut self,
        predecessor: &FixtureAffineChart,
        completion: &super::FixtureRateSettlementCompletion,
        issued: &BaselineIssued,
        receipt: FixtureBaselineCompletion,
        terminal: FixtureRateSettlement,
        now: FixturePhaseNow,
    ) -> FixtureBaselineSettlement<'producer, 'chart> {
        let charts = baseline_feedback_charts(predecessor, completion, issued, receipt);
        let changed = receipt.achieved.rate.to_bits() != issued.old_baseline.rate.to_bits();
        let mut failure = None;
        let mut rebound = Err(FixtureBaselineError::Receipt);
        let replacement = match charts {
            Ok((effect, replacement)) => {
                if let Err(source) =
                    self.frequency
                        .rebase_baseline(predecessor, &effect, &replacement)
                {
                    failure = Some(FixtureBaselineError::Frequency { source });
                }
                rebound = rebound_baseline_map(issued, receipt, &replacement, self.clock_relation);
                Ok(replacement)
            }
            Err(error) => {
                self.frequency.rebase(
                    predecessor,
                    Err(FixtureChartError::Invariant),
                    Err(FixtureChartError::Invariant),
                );
                if matches!(&error, FixtureBaselineError::Map) {
                    rebound = Err(FixtureBaselineError::Map);
                }
                failure = Some(error);
                Err(FixtureChartError::Invariant)
            }
        };
        let debt = settled_debt(
            self.obligation,
            terminal,
            self.baseline,
            Some(self.baseline),
        );
        let intent_obligation: Option<Obligation> = self.automatic_obligation();
        let intent_debt: Option<Result<PhaseDebt, FixturePhaseError>> =
            self.complete_automatic(terminal, Some(self.baseline), now, None);
        let refusal = continuation_refusal(
            self.profile,
            self.baseline,
            intent_obligation.or(self.obligation),
            terminal,
            intent_debt.as_ref().unwrap_or(&debt),
            now,
        );
        let operation_refusal = if receipt.achieved.rate.abs() > self.profile.aggregate_cap {
            Some(FixturePhaseError::DeliveredOutOfEnvelope)
        } else if now.active >= issued.active_deadline || now.monotonic >= issued.monotonic_deadline
        {
            Some(FixturePhaseError::Expired)
        } else {
            None
        };
        if changed {
            self.baseline = receipt.achieved;
            if let Some(state) = self.automatic.as_mut() {
                state.invalidate();
            }
        }
        let original = self.obligation;
        let provenance = self.provenance;
        if let Ok(value) = &debt {
            self.historical_debt = Some(*value);
        }
        let frequency_history = self.frequency.history();
        let automatic_history: Option<FixtureAutomaticStatus> = self.automatic_status();
        let inner = FixturePhaseRetirement {
            automatic_history,
            frequency_history,
            continuation: Some(self.into_continuation()),
            event: terminal,
            replacement,
            debt,
            refusal,
            original,
            provenance,
        };
        FixtureBaselineSettlement::Known(FixtureBaselineRetirement {
            inner,
            achieved: receipt.achieved,
            map: rebound,
            changed,
            failure,
            active_deadline: issued.active_deadline,
            monotonic_deadline: issued.monotonic_deadline,
            operation_refusal,
        })
    }
}
