// SPDX-License-Identifier: GPL-2.0-only
//! Bounded reservation, simulated effect, durable outcome and historical replay.
//!
//! This portable S3.3 preparation makes no Windows calls and grants no privilege.
//! Storage owns protected custody, strict bounded decoding and durability barriers.
//! One trusted backend owns current readiness/epochs together with the simulated
//! effect. Recovered records and checked values confer no current authority.
//!
//! Every admitted operation reserves two logical slots and its full gross absolute
//! correction. This initial laboratory slice never refunds charge, including for
//! known no-effect outcomes. There is no reset, retirement, migration or uncertainty
//! clearing of unknown effects. A live owner may retry a conclusively known
//! result whose append was proven unwritten. Under original storage custody it
//! may also settle a confirmed reservation whose uncertain return skipped the
//! effect. The live owner can confirm a known result after an uncertain outcome
//! append by verifying its durable record. Unknown state fences fresh effects;
//! exact terminal replay still works.
//! Steps use signed 100 ns units. Finite rates use seconds per active second.
//!
//! Checked fields cannot bypass construction:
//! ```compile_fail,E0451
//! use windows_platform::clock_journal::Correction100ns;
//! let invalid = Correction100ns { ticks: 0 };
//! ```
//! Identity fields cannot bypass mandatory nonzero admission:
//! ```compile_fail,E0451
//! use windows_platform::clock_journal::OperationId;
//! let invalid = OperationId { value: 0 };
//! ```
//! A context representation cannot bypass epoch admission:
//! ```compile_fail,E0451
//! use windows_platform::clock_journal::{CurrentGuard, InstallationId};
//! pub fn bypass(installation: InstallationId) -> CurrentGuard {
//!     CurrentGuard { installation, ownership_epoch: 0, policy_epoch: 1, clock_epoch: 1 }
//! }
//! ```
//! Complete operation fields also remain private:
//! ```compile_fail,E0451
//! use windows_platform::clock_journal::{ClockChange, ClockOperation, CurrentGuard, OperationId};
//! pub fn bypass(id: OperationId, expected_guard: CurrentGuard, change: ClockChange)
//!     -> ClockOperation {
//!     ClockOperation { id, expected_guard, change }
//! }
//! ```
//! A checked request cannot manufacture an effect attempt:
//! ```compile_fail,E0451
//! use windows_platform::clock_journal::{ClockOperation, EffectAttempt};
//! pub fn bypass(operation: ClockOperation) -> EffectAttempt {
//!     EffectAttempt { operation }
//! }
//! ```
//! Recovery cannot manufacture proof that the live owner withheld an effect:
//! ```compile_fail,E0451
//! use windows_platform::clock_journal::{ClockOperation, UnattemptedReservation};
//! pub fn bypass(operation: ClockOperation) -> UnattemptedReservation {
//!     UnattemptedReservation { operation }
//! }
//! ```
//! Callers cannot fabricate the original result of a returned uncertain append:
//! ```compile_fail,E0451
//! use windows_platform::clock_journal::{ClockOperation, KnownOutcome, UnconfirmedOutcome};
//! pub fn bypass(operation: ClockOperation, outcome: KnownOutcome) -> UnconfirmedOutcome {
//!     UnconfirmedOutcome { operation, outcome }
//! }
//! ```
//! Even cloneable dependencies cannot duplicate the owner:
//! ```compile_fail,E0599
//! use windows_platform::clock_journal::{CurrentAuthority, JournalOwner, JournalStorage};
//! pub fn duplicate<S: JournalStorage + Clone, B: CurrentAuthority + Clone>(
//!     owner: JournalOwner<S, B>,
//! ) -> JournalOwner<S, B> { owner.clone() }
//! ```
//! Attempts cannot be cloned:
//! ```compile_fail,E0599
//! use windows_platform::clock_journal::EffectAttempt;
//! pub fn duplicate(attempt: EffectAttempt) -> EffectAttempt { attempt.clone() }
//! ```
//! A wrapper cannot silently discard an important historical outcome:
//! ```compile_fail
//! #![deny(unused_must_use)]
//! use windows_platform::clock_journal::{Execution, KnownOutcome};
//! pub fn wrapper() -> Execution { Execution::Replayed(KnownOutcome::Applied) }
//! fn main() { wrapper(); }
//! ```
//! Legal construction and ownership transfer remain available:
//! ```
//! use windows_platform::clock_journal::{
//!     ClockOperation, Correction100ns, CurrentAuthority, CurrentGuard, EffectAttempt,
//!     InstallationId, JournalOwner, JournalStorage, OperationId, ValidationError,
//! };
//! pub fn request() -> Result<ClockOperation, ValidationError> {
//!     ClockOperation::new(OperationId::new(1)?,
//!         CurrentGuard::new(InstallationId::new(1)?, 1, 1, 1)?,
//!         Correction100ns::new(25)?)
//! }
//! pub fn move_owner<S: JournalStorage, B: CurrentAuthority>(
//!     owner: JournalOwner<S, B>,
//! ) -> JournalOwner<S, B> { owner }
//! pub fn inspect_step(attempt: EffectAttempt) -> Result<i64, ValidationError> {
//!     Ok(attempt.operation().step_correction()?.value())
//! }
//! pub fn inspect_reply(result: windows_platform::clock_journal::Execution) -> bool {
//!     matches!(result, windows_platform::clock_journal::Execution::Committed(
//!         windows_platform::clock_journal::KnownOutcome::Applied))
//! }
//! # fn main() -> Result<(), ValidationError> { request()?; Ok(()) }
//! ```

use std::{error::Error, fmt};

use garde::Validate;

/// Supported source-preparation ceiling, not a selected production allowance.
pub const MAX_OPERATIONS: u32 = 1_024;

/// Sole supported portable journal header version. Adapters own record encoding.
pub const SCHEMA_VERSION: u32 = 1;

/// Fixed refusal retaining neither rejected input nor garde reports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidationError;

impl fmt::Display for ValidationError {
    /// Render a bounded constant without exposing rejected values.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("invalid clock journal value")
    }
}

impl Error for ValidationError {}

/// Nonzero provisioned installation identity; structural validity is not custody.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct InstallationId {
    /// Exact opaque identity with no default installation.
    #[garde(range(min = 1))]
    value: u64,
}

impl InstallationId {
    /// Admit an exact nonzero installation label without granting authority.
    ///
    /// # Errors
    /// Returns `ValidationError` for zero; performs no I/O or state changes.
    pub fn new(value: u64) -> Result<Self, ValidationError> {
        let candidate: Self = Self { value };
        candidate
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(candidate)
    }

    /// Read the exact opaque value for strict persistence encoding.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.value
    }
}

/// Nonzero operation identity, unique for the retained journal lifetime.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct OperationId {
    /// Exact deduplication key; changed content cannot reuse this identity.
    #[garde(range(min = 1))]
    value: u64,
}

impl OperationId {
    /// Admit an opaque nonzero key; the owner separately enforces uniqueness.
    ///
    /// # Errors
    /// Returns `ValidationError` for zero; reserves or executes nothing.
    pub fn new(value: u64) -> Result<Self, ValidationError> {
        let candidate: Self = Self { value };
        candidate
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(candidate)
    }

    /// Read the exact key without renewing its spent identity.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.value
    }
}

/// Exact nonzero signed correction in 100 ns units; positive means advance.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct Correction100ns {
    /// Excludes zero and the unpaired negative endpoint; policy caps are separate.
    #[garde(custom(valid_correction))]
    ticks: i64,
}

impl Correction100ns {
    /// Admit a relative correction with representable positive magnitude.
    ///
    /// # Errors
    /// Returns `ValidationError` for zero or `i64::MIN`; performs no effect.
    pub fn new(ticks: i64) -> Result<Self, ValidationError> {
        let candidate: Self = Self { ticks };
        candidate
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(candidate)
    }

    /// Read signed 100 ns units, preserving direction and exact magnitude.
    #[must_use]
    pub const fn value(self) -> i64 {
        self.ticks
    }

    /// Read gross absolute charge; checked construction excludes `i64::MIN`.
    #[must_use]
    pub const fn magnitude(self) -> u64 {
        self.ticks.unsigned_abs()
    }
}

/// Enforce correction representation in mandatory garde construction, without effects.
///
/// # Errors
/// Refuses zero and `i64::MIN`, whose magnitude exceeds the signed bound.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "garde custom validators receive the borrowed field and context"
)]
fn valid_correction(ticks: &i64, _context: &()) -> garde::Result {
    if *ticks == 0 || *ticks == i64::MIN {
        Err(garde::Error::new("invalid correction representation"))
    } else {
        Ok(())
    }
}

/// A known smaller same-direction simulated displacement and its original request.
///
/// Exact application retains the separate `KnownOutcome::Applied` representation.
/// These immutable values describe a historical quantity and confer no authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct PartialCorrection100ns {
    /// Original reserved quantity retained for contextual recovery admission.
    #[garde(dive)]
    requested: Correction100ns,
    /// Known nonzero actual movement strictly inside the reserved direction/magnitude.
    #[garde(dive, custom(strict_partial(self.requested)))]
    achieved: Correction100ns,
}

impl PartialCorrection100ns {
    /// Admit a strictly smaller correction in the same direction as the request.
    ///
    /// # Errors
    /// Returns `ValidationError` for equal, larger or opposite-direction movement;
    /// never grants an effect or interprets these cases as proof of no effect.
    pub fn new(
        requested: Correction100ns,
        achieved: Correction100ns,
    ) -> Result<Self, ValidationError> {
        let candidate: Self = Self {
            requested,
            achieved,
        };
        candidate
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(candidate)
    }

    /// Read the actual signed displacement for the caller's already matched request.
    ///
    /// # Errors
    /// Refuses a different requested quantity without any effect. Operation identity
    /// and current authority remain the journal owner's separate obligations.
    pub fn achieved_for(
        self,
        requested: Correction100ns,
    ) -> Result<Correction100ns, ValidationError> {
        if self.requested != requested {
            return Err(ValidationError);
        }
        Ok(self.achieved)
    }
}

/// Check the relation between the original request and the actual bounded result.
fn strict_partial(
    requested: Correction100ns,
) -> impl FnOnce(&Correction100ns, &()) -> garde::Result {
    move |achieved: &Correction100ns, _context: &()| {
        if achieved.value().signum() == requested.value().signum()
            && achieved.magnitude() < requested.magnitude()
        {
            Ok(())
        } else {
            Err(garde::Error::new("invalid partial correction"))
        }
    }
}

/// Immutable expected/current identity and epochs, not transferable permission.
///
/// `CurrentAuthority::current_guard` must refuse when its backend is unready.
/// A saved guard never establishes current readiness.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct CurrentGuard {
    /// Installation supplied by the actual backend or expected request context.
    #[garde(dive)]
    installation: InstallationId,
    /// Nonzero ownership incarnation; successors supply their current identity.
    #[garde(range(min = 1))]
    ownership_epoch: u64,
    /// Nonzero policy revision governing the operation.
    #[garde(range(min = 1))]
    policy_epoch: u64,
    /// Nonzero clock/boot validity epoch; unknown epochs cannot be constructed.
    #[garde(range(min = 1))]
    clock_epoch: u64,
}

impl CurrentGuard {
    /// Admit exact context labels without checking actual current authority.
    ///
    /// # Errors
    /// Returns `ValidationError` for any zero epoch; changes no external state.
    pub fn new(
        installation: InstallationId,
        ownership_epoch: u64,
        policy_epoch: u64,
        clock_epoch: u64,
    ) -> Result<Self, ValidationError> {
        let candidate: Self = Self {
            installation,
            ownership_epoch,
            policy_epoch,
            clock_epoch,
        };
        candidate
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(candidate)
    }

    /// Read an installation label, not an operating-system identity proof.
    #[must_use]
    pub const fn installation(self) -> InstallationId {
        self.installation
    }

    /// Read the expected or observed ownership epoch.
    #[must_use]
    pub const fn ownership_epoch(self) -> u64 {
        self.ownership_epoch
    }

    /// Read the expected or observed policy epoch.
    #[must_use]
    pub const fn policy_epoch(self) -> u64 {
        self.policy_epoch
    }

    /// Read the expected or observed clock/boot epoch.
    #[must_use]
    pub const fn clock_epoch(self) -> u64 {
        self.clock_epoch
    }
}
/// A bounded, nonempty range of raw nanosecond readings in one clock domain.
/// Only the tagged outer types can cross the public effect boundary.
#[derive(Clone, Copy, Eq, PartialEq, Validate)]
struct RateBounds {
    /// A nonempty successor must exist.
    #[garde(range(max = u64::MAX - 1))]
    start: u64,
    /// Strict order also excludes zero width at the last representable instant.
    #[garde(custom(|end: &u64, (): &()| if *end > self.start {
        Ok(())
    } else {
        Err(garde::Error::new("empty or reversed rate span"))
    }))]
    end: u64,
}

impl RateBounds {
    /// Check one half-open range before attaching its clock tag. No effect.
    /// # Errors
    /// Reject an empty or reversed interval.
    fn new(start: u64, end: u64) -> Result<Self, ValidationError> {
        let bounds: Self = Self { start, end };
        bounds
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(bounds)
    }

    /// Check the simulated immediate start and the reserved upper limit.
    const fn admits(self, actual: Self) -> bool {
        self.start == actual.start && actual.end <= self.end
    }
}

/// Active-awake time for integrating a simulated rate.
#[derive(Clone, Copy, Eq, PartialEq, Validate)]
pub struct ActiveRateSpan(#[garde(dive)] RateBounds);

impl ActiveRateSpan {
    /// Tag an ordered active-awake interval, without reading any clock.
    /// # Errors
    /// Reject an empty or reversed span.
    pub fn new(start_ns: u64, end_ns: u64) -> Result<Self, ValidationError> {
        RateBounds::new(start_ns, end_ns).map(Self)
    }

    /// Read the exact active-awake start and exclusive end in nanoseconds.
    #[must_use]
    pub const fn endpoints_ns(self) -> (u64, u64) {
        (self.0.start, self.0.end)
    }
}

/// Independent monotonic time for effect ordering and cutoff only.
#[derive(Clone, Copy, Eq, PartialEq, Validate)]
pub struct MonotonicRateSpan(#[garde(dive)] RateBounds);

impl MonotonicRateSpan {
    /// Tag an ordered monotonic interval, without reading any clock.
    /// # Errors
    /// Reject an empty or reversed span.
    pub fn new(start_ns: u64, end_ns: u64) -> Result<Self, ValidationError> {
        RateBounds::new(start_ns, end_ns).map(Self)
    }

    /// Read the exact monotonic start and exclusive end in nanoseconds.
    #[must_use]
    pub const fn endpoints_ns(self) -> (u64, u64) {
        (self.0.start, self.0.end)
    }
}

/// Check a binary64 rate in seconds per active second for this finite simulation.
/// # Errors
/// Reject nonnormal rates, except either stable zero, and magnitudes at least one.
fn rate_field(stable: bool) -> impl FnOnce(&u64, &()) -> garde::Result {
    move |bits: &u64, (): &()| -> garde::Result {
        let value: f64 = f64::from_bits(*bits);
        if (value.is_normal() && value.abs() < 1.0) || (stable && value == 0.0) {
            Ok(())
        } else {
            Err(garde::Error::new("unsupported simulated rate"))
        }
    }
}

/// A finite, constant simulated adjustment. The same units describe a request
/// and an independently observed interval. The latter needs a separate match.
/// Clock epoch identifies the fixed pair of origins in this laboratory only.
#[derive(Clone, Copy, Eq, PartialEq, Validate)]
pub struct RateInterval {
    /// Integral of the aggregate uses only the active clock.
    #[garde(dive)]
    active: ActiveRateSpan,
    /// Independent effective interval. No conversion to active time.
    #[garde(dive)]
    monotonic: MonotonicRateSpan,
    /// Exact signed binary64 aggregate adjustment, including stable compensation.
    #[garde(custom(rate_field(false)))]
    aggregate_bits: u64,
    /// Stable component kept separately, including the sign of zero.
    #[garde(custom(rate_field(true)))]
    baseline_bits: u64,
}

impl fmt::Debug for RateInterval {
    /// Keep clock positions and adjustment data out of diagnostic rendering.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RateInterval { .. }")
    }
}

impl RateInterval {
    /// Bind checked spans and exact signed rates in seconds per active second.
    /// This supplies data only. It grants no permission or evidence of execution.
    /// # Errors
    /// Refuse unsupported clock spans or rates, including a zero aggregate.
    pub fn new(
        active: ActiveRateSpan,
        monotonic: MonotonicRateSpan,
        aggregate: f64,
        baseline: f64,
    ) -> Result<Self, ValidationError> {
        let interval: Self = Self {
            active,
            monotonic,
            aggregate_bits: aggregate.to_bits(),
            baseline_bits: baseline.to_bits(),
        };
        interval
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(interval)
    }

    /// Read the active-awake integration interval.
    #[must_use]
    pub const fn active(self) -> ActiveRateSpan {
        self.active
    }

    /// Read the independently ordered effective interval.
    #[must_use]
    pub const fn monotonic(self) -> MonotonicRateSpan {
        self.monotonic
    }

    /// Read the exact aggregate in seconds per active second.
    #[must_use]
    pub const fn aggregate(self) -> f64 {
        f64::from_bits(self.aggregate_bits)
    }

    /// Read the exact stable component in seconds per active second.
    #[must_use]
    pub const fn baseline(self) -> f64 {
        f64::from_bits(self.baseline_bits)
    }

    /// Round absolute aggregate movement outward to whole budget ticks once.
    /// For normal |r| < 1 the 53-bit significand times elapsed ns fits 117 bits.
    /// For positive n, ceil(n / (100 * 2^k)) = 1 + floor((n - 1) / 2^k) / 100
    /// with integer division. Shifting beyond the product leaves zero.
    /// # Errors
    /// Reject inconsistent operands or an unrepresentable charge before reservation.
    fn charge(self) -> Result<u64, OperationError> {
        let (start, end): (u64, u64) = self.active.endpoints_ns();
        let elapsed: u64 = end.checked_sub(start).ok_or(OperationError::ChargeLimit)?;
        let bits: u64 = self.aggregate().abs().to_bits();
        let significand: u64 = (1_u64 << 52) | (bits & ((1_u64 << 52) - 1));
        let shift: u32 = 1075_u32
            .checked_sub(u32::try_from(bits >> 52).map_err(|_| OperationError::ChargeLimit)?)
            .ok_or(OperationError::ChargeLimit)?;
        let product: u128 = u128::from(significand) * u128::from(elapsed);
        let below: u128 = product.checked_sub(1).ok_or(OperationError::ChargeLimit)?;
        let ticks: u128 = 1 + below.checked_shr(shift).unwrap_or(0) / 100;
        u64::try_from(ticks).map_err(|_| OperationError::ChargeLimit)
    }

    /// Compare observed starts, cutoffs and signed aggregate, independently of
    /// baseline continuity. A changed baseline remains part of known history.
    fn admits(self, actual: Self) -> bool {
        self.active.0.admits(actual.active.0)
            && self.monotonic.0.admits(actual.monotonic.0)
            && self.aggregate().is_sign_negative() == actual.aggregate().is_sign_negative()
            && actual.aggregate().abs() <= self.aggregate().abs()
    }
}

/// Disjoint simulation modes. A rate reservation can never serve as a step.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub enum ClockChange {
    /// One signed relative step.
    Step(#[garde(dive)] Correction100ns),
    /// One bounded aggregate rate from the two original issue readings.
    Rate(#[garde(dive)] RateInterval),
}

/// Complete immutable operation content. Equality includes every bound fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct ClockOperation {
    /// Lifetime identity for exact replay and conflict refusal.
    #[garde(dive)]
    id: OperationId,
    /// Expected context, rechecked at the actual effect owner.
    #[garde(dive)]
    expected_guard: CurrentGuard,
    /// Complete tagged intent. Content alone confers no effect permission.
    #[garde(dive)]
    change: ClockChange,
}

impl ClockOperation {
    /// Bind checked identity, context and signed relative step.
    /// # Errors
    /// Returns `ValidationError` on nested failure. No charge or effect.
    pub fn new(
        id: OperationId,
        expected_guard: CurrentGuard,
        correction: Correction100ns,
    ) -> Result<Self, ValidationError> {
        Self::bind(id, expected_guard, ClockChange::Step(correction))
    }

    /// Bind one finite aggregate rate under the same reservation and replay rules.
    /// # Errors
    /// Returns `ValidationError` on nested failure. No charge or effect.
    pub fn rate(
        id: OperationId,
        expected_guard: CurrentGuard,
        interval: RateInterval,
    ) -> Result<Self, ValidationError> {
        Self::bind(id, expected_guard, ClockChange::Rate(interval))
    }

    /// Check a complete inert request without reserving its identity.
    /// # Errors
    /// Reject malformed identity, epochs or change.
    fn bind(
        id: OperationId,
        expected_guard: CurrentGuard,
        change: ClockChange,
    ) -> Result<Self, ValidationError> {
        let candidate: Self = Self {
            id,
            expected_guard,
            change,
        };
        candidate
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(candidate)
    }

    /// Read the immutable lifetime replay key.
    #[must_use]
    pub const fn id(self) -> OperationId {
        self.id
    }

    /// Read expected context. Only a fresh backend check establishes authority.
    #[must_use]
    pub const fn expected_guard(self) -> CurrentGuard {
        self.expected_guard
    }

    /// Read the complete tagged request without creating another attempt.
    #[must_use]
    pub const fn change(self) -> ClockChange {
        self.change
    }

    /// Project a step for a step-only consumer, without creating an attempt.
    /// # Errors
    /// A rate cannot be interpreted as a relative step.
    pub const fn step_correction(self) -> Result<Correction100ns, ValidationError> {
        match self.change {
            ClockChange::Step(correction) => Ok(correction),
            ClockChange::Rate(_) => Err(ValidationError),
        }
    }
}

/// A checked pairing of one complete reservation and an observed rate interval.
/// Only the journal owner can acknowledge persistence. The pair alone grants
/// no authority, provenance or entitlement to a fresh operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct RateDelivery {
    /// Original identity, epochs, clock spans and aggregate/baseline request.
    #[garde(dive)]
    operation: ClockOperation,
    /// Independently observed clocks and components, never filled from intent.
    #[garde(dive, custom(delivery_within(self.operation)))]
    actual: RateInterval,
}

/// Enforce immediate starts and both bounds with the original signed rate.
/// # Errors
/// Reject steps or unsupported reports without granting new effect authority.
fn delivery_within(operation: ClockOperation) -> impl FnOnce(&RateInterval, &()) -> garde::Result {
    move |actual: &RateInterval, (): &()| -> garde::Result {
        match operation.change {
            ClockChange::Rate(request) if request.admits(*actual) => Ok(()),
            _ => Err(garde::Error::new("unmatched simulated rate")),
        }
    }
}

impl RateDelivery {
    /// Match an observed interval to an exact request. A trusted backend that
    /// cannot establish a supported result after acting must report uncertainty.
    /// # Errors
    /// Reject a step, changed start, overrun or unsupported signed rate.
    pub fn new(operation: ClockOperation, actual: RateInterval) -> Result<Self, ValidationError> {
        let delivery: Self = Self { operation, actual };
        delivery
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(delivery)
    }

    /// Read the historical interval without renewing authority.
    /// # Errors
    /// Reject a different request, including a different ID under identical terms.
    pub fn achieved_for(self, operation: ClockOperation) -> Result<RateInterval, ValidationError> {
        if self.operation != operation {
            return Err(ValidationError);
        }
        Ok(self.actual)
    }

    /// Completion means the entire reserved active interval ran. A strict prefix
    /// means cancellation, independent of the observed aggregate or elapsed time.
    #[must_use]
    pub const fn completed(self) -> bool {
        matches!(self.operation.change, ClockChange::Rate(request)
            if request.active.0.end == self.actual.active.0.end)
    }
}

/// Explicit finite laboratory allowances, with no selected production defaults.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct JournalLimits {
    /// Positive per-operation magnitude, bounded by signed representation.
    #[garde(
        range(min = 1, max = 9_223_372_036_854_775_807),
        custom(within_gross(&self.max_gross_charge_100ns))
    )]
    max_abs_correction_100ns: u64,
    /// Cumulative absolute charge; no settlement refunds this allowance.
    #[garde(range(min = 1))]
    max_gross_charge_100ns: u64,
    /// Whole-lifetime cap bounding retained values and recovery work.
    #[garde(range(min = 1, max = MAX_OPERATIONS))]
    operation_capacity: u32,
}

impl JournalLimits {
    /// Admit finite caps with two logical record slots per operation.
    ///
    /// # Errors
    /// Refuses zero, absolute cap above gross/signed limits, or an operation cap
    /// above `MAX_OPERATIONS`. Storage may impose a smaller explicit ceiling.
    pub fn new(
        max_abs_correction_100ns: u64,
        max_gross_charge_100ns: u64,
        max_operations: u32,
    ) -> Result<Self, ValidationError> {
        let candidate: Self = Self {
            max_abs_correction_100ns,
            max_gross_charge_100ns,
            operation_capacity: max_operations,
        };
        candidate
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(candidate)
    }

    /// Read provisioned maximum absolute correction in 100 ns units.
    #[must_use]
    pub const fn max_abs_correction_100ns(self) -> u64 {
        self.max_abs_correction_100ns
    }

    /// Read provisioned lifetime gross charge ceiling in 100 ns units.
    #[must_use]
    pub const fn max_gross_charge_100ns(self) -> u64 {
        self.max_gross_charge_100ns
    }

    /// Read the explicit operation cap, bounded by the implementation ceiling.
    #[must_use]
    pub const fn max_operations(self) -> u32 {
        self.operation_capacity
    }

    /// Read exact paired-slot cap; checked construction bounds it to 2,048.
    #[must_use]
    pub const fn max_records(self) -> u32 {
        self.operation_capacity * 2
    }
}

/// Enforce allowance relationship inside mandatory garde validation, without effects.
fn within_gross(gross: &u64) -> impl FnOnce(&u64, &()) -> garde::Result + '_ {
    move |absolute: &u64, _context: &()| {
        if absolute <= gross {
            Ok(())
        } else {
            Err(garde::Error::new(
                "absolute correction exceeds gross allowance",
            ))
        }
    }
}

/// Provisioned schema-v1 binding of one installation to fixed lifetime allowances.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Validate)]
pub struct JournalHeader {
    /// Protected installation binding, compared with enrollment on recovery.
    #[garde(dive)]
    installation: InstallationId,
    /// Original allowances; reopening never accepts substitute caller limits.
    #[garde(dive)]
    limits: JournalLimits,
}

impl JournalHeader {
    /// Construct a checked header for explicit provisioning or supported decoding.
    ///
    /// # Errors
    /// Returns `ValidationError` on nested failure. Storage must reject missing,
    /// corrupt and unsupported persisted state. This authorizes no reset or creation.
    pub fn new(
        installation: InstallationId,
        limits: JournalLimits,
    ) -> Result<Self, ValidationError> {
        let candidate: Self = Self {
            installation,
            limits,
        };
        candidate
            .validate()
            .map_err(|_: garde::Report| ValidationError)?;
        Ok(candidate)
    }

    /// Read the sole supported schema interpretation.
    #[must_use]
    pub const fn schema_version(self) -> u32 {
        SCHEMA_VERSION
    }

    /// Read the provisioned installation binding without granting current rights.
    #[must_use]
    pub const fn installation(self) -> InstallationId {
        self.installation
    }

    /// Read stored allowances; reopening cannot replace them.
    #[must_use]
    pub const fn limits(self) -> JournalLimits {
        self.limits
    }
}

/// Durable explanation that the simulated effect was not performed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoEffectReason {
    /// Current installation or epoch changed after reservation.
    GuardChanged,
    /// Current readiness was unavailable after reservation.
    AuthorityUnavailable,
    /// The backend conclusively rejected the effect without applying it.
    BackendRejected,
    /// Reservation persistence returned uncertainty before the effect was entered.
    ReservationNotAcknowledged,
}

/// Durably recorded historical result, never a current synchronization claim.
#[must_use = "inspect whether the recorded operation applied or had no effect"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KnownOutcome {
    /// The exact reserved simulated correction was conclusively applied.
    Applied,
    /// The backend conclusively applied a checked smaller same-direction correction.
    PartiallyApplied(PartialCorrection100ns),
    /// Known full active delivery or cancellation under the original rate request.
    Rate(RateDelivery),
    /// Terminal no-effect result; gross charge remains consumed.
    NoEffect(NoEffectReason),
}

impl KnownOutcome {
    /// Read the historical applied quantity for an already matched operation.
    ///
    /// # Errors
    /// Refuses a rate or a partial result bound to a different quantity. This
    /// method performs no effect and neither matches identity nor renews authority.
    pub fn applied_correction_for(
        self,
        requested: Correction100ns,
    ) -> Result<Option<Correction100ns>, ValidationError> {
        match self {
            Self::Applied => Ok(Some(requested)),
            Self::PartiallyApplied(partial) => partial.achieved_for(requested).map(Some),
            Self::Rate(_) => Err(ValidationError),
            Self::NoEffect(_) => Ok(None),
        }
    }

    /// Check a terminal result before storage, acknowledgement or recovery.
    /// # Errors
    /// Reject a wrong mode, foreign delivery or mismatched partial step.
    fn check_for(self, operation: ClockOperation) -> Result<(), ValidationError> {
        match self {
            Self::NoEffect(_) => Ok(()),
            Self::Rate(delivery) => delivery.achieved_for(operation).map(|_: RateInterval| ()),
            Self::Applied | Self::PartiallyApplied(_) => self
                .applied_correction_for(operation.step_correction()?)
                .map(|_: Option<Correction100ns>| ()),
        }
    }
}

/// Inert typed record; the owner separately checks ordering and full identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JournalRecord {
    /// Complete operation durably charged before any effect attempt.
    Reserved(ClockOperation),
    /// Result bound to exactly the preceding unresolved reservation.
    Outcome {
        /// Complete immutable content, not merely a reused identity.
        operation: ClockOperation,
        /// Known result; uncertainty has no fabricated terminal representation.
        outcome: KnownOutcome,
    },
}

/// Bounded read failure; no failure authorizes a new empty journal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadFailure {
    /// Required provisioned storage is missing.
    Missing,
    /// Storage is truncated, malformed or inconsistent with the expected records.
    Corrupt,
    /// Custody, I/O or recovery durability barrier is unavailable.
    Unavailable,
    /// Persisted version or adapter profile is unsupported.
    Unsupported,
}

/// Whether an unsuccessful append is proven absent or might have persisted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WriteFailure {
    /// No bytes or durability state changed; definitely not written.
    NoWrite,
    /// Partial write, failed barrier or unknown persistence.
    Uncertain,
}

/// Exclusive bounded storage with synchronous durability acknowledgements.
///
/// Before exposing any recovered header/record, validate the whole protected
/// bounded file, establish the complete prefix and absent tail, and complete the
/// declared recovery durability barrier under exclusive custody. Readable bytes
/// after a failed flush alone do not establish durable replay. Custody must cover
/// the owner lifetime and exclude independent/stale writers.
///
/// No creation/reset/migration API is provided. Barriers are scoped to the declared
/// adapter model, not Windows power-loss or hardware rollback qualification.
pub trait JournalStorage {
    /// Read the actual provisioned header after complete recovery admission.
    ///
    /// # Errors
    /// Refuse missing/corrupt/unsupported/unavailable state, never substitute limits.
    fn read_header(&mut self) -> Result<JournalHeader, ReadFailure>;

    /// Read an exact contiguous record or prove the whole remaining tail absent.
    ///
    /// # Errors
    /// Refuse malformed/unreadable/skipped tails. `None` proves every remaining
    /// slot absent. Recovery calls at most `max_records + 1` bounded indices.
    fn read_record(&mut self, index: u32) -> Result<Option<JournalRecord>, ReadFailure>;

    /// Append an immutable record and finish the declared durability barrier.
    ///
    /// # Errors
    /// `NoWrite` requires proof nothing changed. Partial writes, failed flush or
    /// uncertain completion return `Uncertain`. Only durable commit returns `Ok`.
    fn append_and_sync(&mut self, record: JournalRecord) -> Result<(), WriteFailure>;
}

/// Volatile proof that the original reservation returned uncertainty before any effect.
///
/// Only the live journal owner creates this value. A storage adapter receives a
/// temporary borrow. Neither `Clone` nor `Copy` is available for this proof.
pub struct UnattemptedReservation {
    /// Exact original reservation and its operation identity.
    operation: ClockOperation,
}

impl UnattemptedReservation {
    /// Read the original operation for exact storage comparison.
    #[must_use]
    pub const fn operation(&self) -> ClockOperation {
        self.operation
    }
}

/// Optional reconciliation under the original exclusive storage custody.
pub trait ReservationReadbackStorage: JournalStorage {
    /// Revalidate the original header and entire acknowledged prefix, followed
    /// by exactly this reservation and an absent tail. Complete a fresh durability
    /// barrier on the same held storage before permitting the reserved append.
    /// This method performs no append, replacement or reopen.
    ///
    /// # Errors
    /// Any failed read, comparison or barrier retains the adapter's fence.
    fn confirm_uncertain_reservation(
        &mut self,
        reservation: &UnattemptedReservation,
    ) -> Result<(), ReadFailure>;
}

/// The live owner's exact known result after its outcome append returned uncertainty.
///
/// Only the original owner can construct this value. Storage borrows the
/// expectation to compare against durable bytes. Neither `Clone` nor `Copy` is
/// available for this expectation.
pub struct UnconfirmedOutcome {
    /// Exact charged operation with a possibly persisted outcome slot.
    operation: ClockOperation,
    /// The original known result, pending proof of persistence.
    outcome: KnownOutcome,
}

impl UnconfirmedOutcome {
    /// Read the expected terminal record for exact storage comparison.
    #[must_use]
    pub const fn record(&self) -> JournalRecord {
        JournalRecord::Outcome {
            operation: self.operation,
            outcome: self.outcome,
        }
    }
}

/// Optional readback of one outcome under the original exclusive storage custody.
pub trait OutcomeReadbackStorage: JournalStorage {
    /// Validate the unchanged header and full acknowledged prefix, the exact
    /// expected terminal record, and the absent remainder. Complete a fresh
    /// durability barrier under the original lock before returning success.
    /// This method performs no append, replacement or reopen.
    ///
    /// # Errors
    /// Any failed read, comparison or barrier leaves the adapter fenced.
    fn confirm_uncertain_outcome(
        &mut self,
        outcome: &UnconfirmedOutcome,
    ) -> Result<(), ReadFailure>;
}

/// The backend cannot currently establish every required readiness guard.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuthorityUnavailable;

/// One-shot handoff created only after durable reservation and current recheck.
///
/// No public constructor, `Clone` or `Copy` is provided. The trusted backend must
/// also preserve actual single-attempt semantics; this type cannot constrain lies.
#[must_use = "consume the reserved attempt through the actual simulated backend"]
#[derive(Debug)]
pub struct EffectAttempt {
    /// Full operation with charged authority and reserved settlement space.
    operation: ClockOperation,
}

impl EffectAttempt {
    /// Inspect immutable content; this copy creates no new attempt.
    #[must_use]
    pub const fn operation(&self) -> ClockOperation {
        self.operation
    }
}

/// Actual backend result; uncertain effects must not masquerade as no effect.
#[must_use = "settle a known result durably or retain the charged unknown attempt"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectResult {
    /// Exactly the reserved correction was conclusively applied.
    Applied,
    /// The backend reports a known smaller movement for the original request.
    /// The owner checks this quantity before recording a terminal result.
    PartiallyApplied(Correction100ns),
    /// Exact paired observation of a completed or cancelled simulated rate.
    Rate(RateDelivery),
    /// The backend conclusively made no simulated clock change.
    NoEffect,
    /// The effect might have applied; no automatic replay is safe.
    Uncertain,
}

/// One trusted current-authority/effect owner, never a recovery oracle.
///
/// Serialize readiness and epoch changes with the effect. If facts may change
/// between `current_guard` and `apply_once`, recheck the attempt's full expected
/// guard inside `apply_once` before acting. Never defer work, duplicate attempts
/// or return `NoEffect` while delayed effects remain possible. Rust borrowing
/// alone proves no external operating-system ownership.
pub trait CurrentAuthority {
    /// Freshly establish readiness and every current context label.
    ///
    /// # Errors
    /// Return `AuthorityUnavailable` for unready/unknown facts. Stored snapshots
    /// are not fresh authority. The owner calls again after durable reservation.
    fn current_guard(&mut self) -> Result<CurrentGuard, AuthorityUnavailable>;

    /// Consume one attempt and report the actual bounded simulated result.
    ///
    /// For a finite rate, compare both fresh, independently observed starts
    /// with the issued readings immediately before acting. Refuse a stale
    /// start or unsupported mode without acting. After an attempt, unknown
    /// or unrepresentable effects require `Uncertain`. No native calls.
    fn apply_once(&mut self, attempt: EffectAttempt) -> EffectResult;
}

/// Reason an invocation must refuse additional effects.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FenceReason {
    /// Durable reservation lacks a durable known outcome, including after restart.
    UnresolvedReservation,
    /// Reservation persistence might have changed; no effect was attempted.
    ReservationUncertain,
    /// The effect might have occurred; no terminal result is asserted.
    EffectUncertain,
    /// Result durability is unknown; no successful acknowledgement is allowed.
    OutcomeUncertain,
}

/// Historical acknowledgement distinguishing settlement from exact replay.
///
/// `Committed(NoEffect(_))` acknowledges durable refusal, not clock correction.
/// Neither result asserts current synchronization or authority.
#[must_use = "inspect the durable historical result before reporting applied state"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Execution {
    /// This invocation durably recorded the known result.
    Committed(KnownOutcome),
    /// Exact terminal history matched; no effect was attempted.
    Replayed(KnownOutcome),
}

/// Bounded startup refusal; no error resets mandatory state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryError {
    /// Storage refused complete protected recovery admission.
    Storage(ReadFailure),
    /// Stored installation differs from current enrollment.
    InstallationMismatch,
    /// Duplicate, reordered, conflicting or interleaved records exist.
    InvalidSequence,
    /// Records exceed original count/correction/aggregate allowances.
    CapacityExceeded,
    /// Finite index allocation failed before recovery.
    AllocationFailed,
}

impl fmt::Display for RecoveryError {
    /// Render bounded closed codes without input content or paths.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "clock journal recovery refused: {self:?}")
    }
}

impl Error for RecoveryError {}

/// Refusal preserving pre-effect versus uncertain-state semantics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationError {
    /// Retained identity has different immutable content.
    IdentityConflict,
    /// This operation lacks a durable terminal result.
    UnknownOutcome,
    /// Another unresolved operation or storage failure fenced this invocation.
    Fenced(FenceReason),
    /// Operation belongs to another installation.
    InstallationMismatch,
    /// The rate starts before a known delivery ended on either original clock.
    OverlappingRate,
    /// Current context differs from the request.
    GuardChanged,
    /// Readiness/current authority is unavailable before admission.
    AuthorityUnavailable,
    /// Per-operation magnitude exceeds its allowance.
    CorrectionLimit,
    /// Gross charge overflows or exceeds its lifetime allowance.
    ChargeLimit,
    /// Lifetime operation cap is exhausted.
    OperationLimit,
    /// No logical space remains for both reservation and outcome.
    RecordLimit,
    /// Reservation definitely was not written; no effect/charge was admitted.
    ReservationNotWritten,
    /// Reservation is uncertain; no effect and no charge refund.
    ReservationUncertain,
    /// The original reservation could not be confirmed on the same held storage.
    ReservationReadback(ReadFailure),
    /// Effect may have happened; full charge stays consumed.
    EffectUncertain,
    /// Known result lacks a durable barrier; no success acknowledgement.
    OutcomeUncertain,
    /// The original terminal record could not be confirmed on the same held storage.
    OutcomeReadback(ReadFailure),
    /// This owner retains no eligible evidence for the requested settlement.
    SettlementUnavailable,
    /// The settlement append definitely wrote nothing. The original live owner
    /// retains eligibility to retry the known outcome.
    OutcomeNotWritten,
}

impl fmt::Display for OperationError {
    /// Render bounded closed codes without operation content.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "clock journal operation refused: {self:?}")
    }
}

impl Error for OperationError {}

/// Read-only conservative accounting, never fresh authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JournalStatus {
    /// Full absolute magnitude of durable or possibly persisted reservations.
    gross_charge_100ns: u64,
    /// Retained reservations, including uncertain writes in this invocation.
    operation_count: u32,
    /// Durable or possibly persisted slots under this invocation's view.
    record_count: u32,
    /// New-effect fence; exact terminal replay remains available.
    fence: Option<FenceReason>,
}

impl JournalStatus {
    /// Read consumed absolute units; opposite signs never net this charge.
    #[must_use]
    pub const fn gross_charge_100ns(self) -> u64 {
        self.gross_charge_100ns
    }

    /// Read retained reservation count for this invocation.
    #[must_use]
    pub const fn operation_count(self) -> u32 {
        self.operation_count
    }

    /// Read durable or possibly persisted record slots.
    #[must_use]
    pub const fn record_count(self) -> u32 {
        self.record_count
    }

    /// Read the fence reason without clearing it.
    #[must_use]
    pub const fn fence(self) -> Option<FenceReason> {
        self.fence
    }
}

/// Bounded internal index retaining full content and a durable terminal fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct JournalEntry {
    /// Reservation used for conflicts and exact replay.
    operation: ClockOperation,
    /// Set only after successful outcome barrier or admitted durable recovery.
    outcome: Option<KnownOutcome>,
}

/// Volatile exact result for an outcome append or its proven no-write retry.
///
/// Consuming this noncloneable value before storage entry prevents uncertain or
/// unwinding persistence from leaving another permitted append attempt.
struct KnownSettlement {
    /// Exact trailing charged reservation, never a new operation.
    operation: ClockOperation,
    /// Conclusive original result; this is not yet a durable terminal fact.
    outcome: KnownOutcome,
}

impl KnownSettlement {
    /// Consume this witness into its exact immutable outcome record.
    #[must_use]
    fn into_record(self) -> JournalRecord {
        JournalRecord::Outcome {
            operation: self.operation,
            outcome: self.outcome,
        }
    }
}

/// Noncloneable serialized owner with no reset or unknown-effect-clearing route.
///
/// Exclusive mutable methods serialize local transitions. Storage/backend retain
/// external custody/current-guard duties. Drop never refunds charge or settles work.
pub struct JournalOwner<S: JournalStorage, B: CurrentAuthority> {
    /// Sole storage custody through all persistence barriers.
    storage: S,
    /// Sole current guard/effect backend, never queried by recovery.
    backend: B,
    /// Original immutable recovered header.
    header: JournalHeader,
    /// Finite preallocated index, never externally mutable.
    entries: Vec<JournalEntry>,
    /// Conservative accounting and latched uncertainty.
    status: JournalStatus,
    /// At most one retryable known result, never reconstructed from storage.
    known_settlement: Option<KnownSettlement>,
    /// A known result awaiting confirmation after an explicitly uncertain append.
    unconfirmed_outcome: Option<UnconfirmedOutcome>,
    /// Exact volatile pre-effect fact after one returned uncertain reservation.
    unattempted_reservation: Option<UnattemptedReservation>,
}

impl<S: JournalStorage, B: CurrentAuthority> JournalOwner<S, B> {
    /// Recover a compatible journal without any backend or effect-oracle query.
    ///
    /// Reads at most 2,049 positions and retains at most 1,024 operations; duplicate
    /// checks are bounded by that finite population. Stored limits only reduce
    /// these ceilings. A trailing reservation stays fully charged and fenced.
    ///
    /// # Errors
    /// Refuses missing/corrupt/unknown storage, installation mismatch, malformed
    /// sequences, exceeded original allowances or finite allocation failure.
    /// No recovery path initializes empty state or performs an effect.
    pub fn recover(
        mut storage: S,
        backend: B,
        expected_installation: InstallationId,
    ) -> Result<Self, RecoveryError> {
        let header: JournalHeader = storage.read_header().map_err(RecoveryError::Storage)?;
        if header.installation != expected_installation {
            return Err(RecoveryError::InstallationMismatch);
        }
        let capacity: usize = usize::try_from(header.limits.operation_capacity)
            .map_err(|_| RecoveryError::CapacityExceeded)?;
        let mut entries: Vec<JournalEntry> = Vec::new();
        entries
            .try_reserve_exact(capacity)
            .map_err(|_| RecoveryError::AllocationFailed)?;
        let mut owner: Self = Self {
            storage,
            backend,
            header,
            entries,
            known_settlement: None,
            unconfirmed_outcome: None,
            unattempted_reservation: None,
            status: JournalStatus {
                gross_charge_100ns: 0,
                operation_count: 0,
                record_count: 0,
                fence: None,
            },
        };
        for index in 0_u32..=header.limits.max_records() {
            let record: Option<JournalRecord> = owner
                .storage
                .read_record(index)
                .map_err(RecoveryError::Storage)?;
            match record {
                Some(value) => owner.recover_record(value)?,
                None => return Ok(owner),
            }
        }
        Err(RecoveryError::CapacityExceeded)
    }

    /// Read the original protected header, not fresh effect authority.
    #[must_use]
    pub const fn header(&self) -> JournalHeader {
        self.header
    }

    /// Read conservative accounting without changing admission or uncertainty.
    #[must_use]
    pub const fn status(&self) -> JournalStatus {
        self.status
    }

    /// Already delivered time cannot be the start of new work, even with
    /// new policy or ownership labels. A clock epoch binds the pair of
    /// origins. Compare only within that epoch, and only actual delivery
    /// ends. No effect, unused reserved time and other clocks set no floor.
    fn overlaps_delivery(&self, operation: ClockOperation) -> bool {
        let ClockChange::Rate(request) = operation.change else {
            return false;
        };
        self.entries.iter().any(|entry: &JournalEntry| -> bool {
            let Some(KnownOutcome::Rate(delivery)) = entry.outcome else {
                return false;
            };
            entry.operation.expected_guard.clock_epoch == operation.expected_guard.clock_epoch
                && (request.active.0.start < delivery.actual.active.0.end
                    || request.monotonic.0.start < delivery.actual.monotonic.0.end)
        })
    }

    /// Replay exact terminal history or attempt one currently permitted operation.
    ///
    /// New work requires durable reservation, a fresh post-reservation guard, at
    /// most one consumed backend attempt, then durable known outcome before reply.
    /// No-effect results are terminal only after that barrier. Exact replay makes
    /// no effect/current-state assertion and bypasses readiness/capacity checks.
    ///
    /// # Errors
    /// Refuses changed identity content, unresolved/fenced state, overlapping
    /// rates, stale guards or capacity before effects. Uncertainty retains charge
    /// and fences subsequent effects. This method never automatically retries.
    pub fn execute(&mut self, operation: ClockOperation) -> Result<Execution, OperationError> {
        if let Some(result) = self.replay(operation)? {
            return Ok(result);
        }
        if let Some(reason) = self.status.fence {
            return Err(OperationError::Fenced(reason));
        }
        if operation.expected_guard.installation != self.header.installation {
            return Err(OperationError::InstallationMismatch);
        }
        if self.overlaps_delivery(operation) {
            return Err(OperationError::OverlappingRate);
        }
        let next_charge: u64 = self.check_capacity(operation)?;
        let initial_guard: CurrentGuard = self
            .backend
            .current_guard()
            .map_err(|AuthorityUnavailable| OperationError::AuthorityUnavailable)?;
        if initial_guard != operation.expected_guard {
            return Err(OperationError::GuardChanged);
        }
        self.reserve(operation, next_charge)?;
        let current_guard: Result<CurrentGuard, AuthorityUnavailable> =
            self.backend.current_guard();
        match current_guard {
            Ok(guard) if guard == operation.expected_guard => {}
            Ok(_) => {
                return self.settle(
                    operation,
                    KnownOutcome::NoEffect(NoEffectReason::GuardChanged),
                );
            }
            Err(AuthorityUnavailable) => {
                return self.settle(
                    operation,
                    KnownOutcome::NoEffect(NoEffectReason::AuthorityUnavailable),
                );
            }
        }
        // Latch before backend entry: unwinding cannot leave reusable authority.
        self.status.fence = Some(FenceReason::EffectUncertain);
        let attempt: EffectAttempt = EffectAttempt { operation };
        let result: EffectResult = self.backend.apply_once(attempt);
        let outcome: KnownOutcome = match result {
            EffectResult::Applied => KnownOutcome::Applied,
            EffectResult::PartiallyApplied(achieved) => {
                let requested: Correction100ns = operation
                    .step_correction()
                    .map_err(|_: ValidationError| OperationError::EffectUncertain)?;
                KnownOutcome::PartiallyApplied(
                    PartialCorrection100ns::new(requested, achieved)
                        .map_err(|_: ValidationError| OperationError::EffectUncertain)?,
                )
            }
            EffectResult::Rate(delivery) => KnownOutcome::Rate(delivery),
            EffectResult::NoEffect => KnownOutcome::NoEffect(NoEffectReason::BackendRejected),
            EffectResult::Uncertain => return Err(OperationError::EffectUncertain),
        };
        outcome
            .check_for(operation)
            .map_err(|_: ValidationError| OperationError::EffectUncertain)?;
        self.settle(operation, outcome)
    }

    /// Persist one retained known result without attempting or authorizing an effect.
    ///
    /// Only this live owner's conclusively known result after a proven `NoWrite`
    /// is eligible. One call attempts at most one append into the already reserved
    /// slot, without another charge, operation, current-guard read or refund.
    /// Successful settlement acknowledges only the original historical result.
    ///
    /// # Errors
    /// Returns `SettlementUnavailable` without storage/backend calls when no exact
    /// eligible trailing reservation remains. `OutcomeNotWritten` retains
    /// eligibility only after a returned proven `NoWrite`. Uncertain completion
    /// returns `OutcomeUncertain`; uncertainty, unwind and restart cannot retry.
    pub fn retry_known_outcome(&mut self) -> Result<Execution, OperationError> {
        let settlement: KnownSettlement = self
            .known_settlement
            .take()
            .ok_or(OperationError::SettlementUnavailable)?;
        if self.status.fence != Some(FenceReason::OutcomeUncertain)
            || self.settlement_record_count(settlement.operation).is_none()
        {
            return Err(OperationError::SettlementUnavailable);
        }
        self.persist_known_outcome(settlement)
    }

    /// Settle an original reservation whose uncertain return skipped the effect.
    ///
    /// Consume the live proof before calling storage. A fresh barrier confirming
    /// the exact reservation permits one no-effect append in its reserved slot.
    /// This reads no current guard, attempts no effect and keeps all original charge.
    ///
    /// # Errors
    /// `SettlementUnavailable` means no eligible live proof or trailing slot.
    /// A refused readback consumes eligibility and leaves the reservation fenced.
    /// An outcome `NoWrite` returns `OutcomeNotWritten` and permits only the
    /// existing known-outcome retry.
    /// A returned uncertain outcome permits only exact readback. An unwinding
    /// settlement leaves neither retry eligibility nor a terminal acknowledgement.
    pub fn reconcile_unattempted_reservation(&mut self) -> Result<Execution, OperationError>
    where
        S: ReservationReadbackStorage,
    {
        let reservation: UnattemptedReservation = self
            .unattempted_reservation
            .take()
            .ok_or(OperationError::SettlementUnavailable)?;
        let operation: ClockOperation = reservation.operation();
        if self.status.fence != Some(FenceReason::ReservationUncertain)
            || self.pending_outcome_record_count(operation).is_none()
        {
            return Err(OperationError::SettlementUnavailable);
        }
        self.storage
            .confirm_uncertain_reservation(&reservation)
            .map_err(OperationError::ReservationReadback)?;
        self.status.fence = Some(FenceReason::UnresolvedReservation);
        self.persist_known_outcome(KnownSettlement {
            operation,
            outcome: KnownOutcome::NoEffect(NoEffectReason::ReservationNotAcknowledged),
        })
    }

    /// Confirm the original known result after a returned uncertain outcome append.
    ///
    /// Consume the live expectation before storage entry. A fresh readback barrier
    /// permits historical replay with the original charge and slot count. This
    /// calls no append, authority reader, or effect backend.
    ///
    /// # Errors
    /// Returns `SettlementUnavailable` if the live expectation or exact pending
    /// slot is unavailable. A refused or unwinding readback spends the expectation
    /// and preserves the outcome fence. Restart creates no live expectation.
    pub fn reconcile_uncertain_outcome(&mut self) -> Result<Execution, OperationError>
    where
        S: OutcomeReadbackStorage,
    {
        let expected: UnconfirmedOutcome = self
            .unconfirmed_outcome
            .take()
            .ok_or(OperationError::SettlementUnavailable)?;
        let operation: ClockOperation = expected.operation;
        if self.status.fence != Some(FenceReason::OutcomeUncertain)
            || self.reserved_outcome_record_count(operation) != Some(self.status.record_count)
        {
            return Err(OperationError::SettlementUnavailable);
        }
        self.storage
            .confirm_uncertain_outcome(&expected)
            .map_err(OperationError::OutcomeReadback)?;
        self.acknowledge_outcome(operation, expected.outcome)?;
        Ok(Execution::Replayed(expected.outcome))
    }

    /// Recover one contiguous record without ever querying the backend.
    ///
    /// # Errors
    /// Refuses exceeded allowance, reused identity, mismatched/repeated outcome
    /// or a reservation after unresolved work or before prior delivery ended.
    fn recover_record(&mut self, record: JournalRecord) -> Result<(), RecoveryError> {
        if self.status.record_count >= self.header.limits.max_records() {
            return Err(RecoveryError::CapacityExceeded);
        }
        match record {
            JournalRecord::Reserved(operation) => {
                if operation.expected_guard.installation != self.header.installation {
                    return Err(RecoveryError::InstallationMismatch);
                }
                if self.status.fence.is_some()
                    || self.overlaps_delivery(operation)
                    || self
                        .entries
                        .iter()
                        .any(|entry: &JournalEntry| entry.operation.id == operation.id)
                {
                    return Err(RecoveryError::InvalidSequence);
                }
                let next_charge: u64 = self
                    .check_capacity(operation)
                    .map_err(|_| RecoveryError::CapacityExceeded)?;
                self.entries.push(JournalEntry {
                    operation,
                    outcome: None,
                });
                self.status.gross_charge_100ns = next_charge;
                self.status.operation_count += 1;
                self.status.fence = Some(FenceReason::UnresolvedReservation);
            }
            JournalRecord::Outcome { operation, outcome } => {
                let entry: &mut JournalEntry = self
                    .entries
                    .last_mut()
                    .ok_or(RecoveryError::InvalidSequence)?;
                if entry.operation != operation
                    || entry.outcome.is_some()
                    || outcome.check_for(operation).is_err()
                {
                    return Err(RecoveryError::InvalidSequence);
                }
                entry.outcome = Some(outcome);
                self.status.fence = None;
            }
        }
        self.status.record_count += 1;
        Ok(())
    }

    /// Read only retained history. An absent identity returns `Ok(None)` and
    /// cannot reserve, call the backend, consume capacity or refund charge.
    ///
    /// # Errors
    /// Refuses changed content under a retained key or unresolved exact replay.
    pub fn replay(&self, operation: ClockOperation) -> Result<Option<Execution>, OperationError> {
        let found: Option<&JournalEntry> = self
            .entries
            .iter()
            .find(|entry: &&JournalEntry| entry.operation.id == operation.id);
        let Some(entry) = found else {
            return Ok(None);
        };
        if entry.operation != operation {
            return Err(OperationError::IdentityConflict);
        }
        entry
            .outcome
            .map(|outcome: KnownOutcome| Some(Execution::Replayed(outcome)))
            .ok_or(OperationError::UnknownOutcome)
    }

    /// Calculate gross charge and reserve logical outcome headroom without mutation.
    ///
    /// # Errors
    /// Refuses per-operation, aggregate or paired-count exhaustion.
    fn check_capacity(&self, operation: ClockOperation) -> Result<u64, OperationError> {
        let magnitude: u64 = match operation.change {
            ClockChange::Step(correction) => correction.magnitude(),
            ClockChange::Rate(requested) => requested.charge()?,
        };
        if magnitude > self.header.limits.max_abs_correction_100ns {
            return Err(OperationError::CorrectionLimit);
        }
        let charge: u64 = self
            .status
            .gross_charge_100ns
            .checked_add(magnitude)
            .ok_or(OperationError::ChargeLimit)?;
        if charge > self.header.limits.max_gross_charge_100ns {
            return Err(OperationError::ChargeLimit);
        }
        let operations: u32 = self
            .status
            .operation_count
            .checked_add(1)
            .ok_or(OperationError::OperationLimit)?;
        if operations > self.header.limits.operation_capacity {
            return Err(OperationError::OperationLimit);
        }
        let records: u32 = self
            .status
            .record_count
            .checked_add(2)
            .ok_or(OperationError::RecordLimit)?;
        if records > self.header.limits.max_records() {
            return Err(OperationError::RecordLimit);
        }
        Ok(charge)
    }

    /// Retain charge/uncertainty before entering reservation persistence.
    ///
    /// Requires prior capacity admission and preallocated index space. Only proven
    /// `NoWrite` restores prior memory state; this method calls no effect backend.
    ///
    /// # Errors
    /// Definite refusal remains retryable. Uncertain reservation fences this
    /// invocation and retains complete content and full gross charge.
    fn reserve(
        &mut self,
        operation: ClockOperation,
        next_charge: u64,
    ) -> Result<(), OperationError> {
        let before: JournalStatus = self.status;
        let before_len: usize = self.entries.len();
        self.entries.push(JournalEntry {
            operation,
            outcome: None,
        });
        self.status.gross_charge_100ns = next_charge;
        self.status.operation_count += 1;
        self.status.record_count += 1;
        self.status.fence = Some(FenceReason::ReservationUncertain);
        match self
            .storage
            .append_and_sync(JournalRecord::Reserved(operation))
        {
            Ok(()) => {
                self.status.fence = Some(FenceReason::UnresolvedReservation);
                Ok(())
            }
            Err(WriteFailure::NoWrite) => {
                self.entries.truncate(before_len);
                self.status = before;
                Err(OperationError::ReservationNotWritten)
            }
            Err(WriteFailure::Uncertain) => {
                self.unattempted_reservation = Some(UnattemptedReservation { operation });
                Err(OperationError::ReservationUncertain)
            }
        }
    }

    /// Durably settle a known result before publishing any terminal acknowledgement.
    ///
    /// Requires the sole pending reservation and pre-reserved outcome slot. Durable
    /// no-effect releases the fence but never refunds gross authority.
    ///
    /// # Errors
    /// Any absent outcome durability keeps the reservation unresolved and fenced.
    /// In-memory effect knowledge never becomes a successful historical replay.
    fn settle(
        &mut self,
        operation: ClockOperation,
        outcome: KnownOutcome,
    ) -> Result<Execution, OperationError> {
        // Preserve execute's existing failure meaning, even for proven NoWrite.
        self.persist_known_outcome(KnownSettlement { operation, outcome })
            .map_err(|error: OperationError| match error {
                OperationError::OutcomeNotWritten => OperationError::OutcomeUncertain,
                other => other,
            })
    }

    /// Check the exact pending tail and its one remaining pre-reserved slot.
    ///
    /// No new operation or charge is admitted. Absence refuses malformed internal
    /// settlement state before any storage call, including a mismatched identity.
    fn settlement_record_count(&self, operation: ClockOperation) -> Option<u32> {
        if !matches!(
            self.status.fence,
            Some(
                FenceReason::UnresolvedReservation
                    | FenceReason::EffectUncertain
                    | FenceReason::OutcomeUncertain
            )
        ) {
            return None;
        }
        self.pending_outcome_record_count(operation)
    }

    /// Check the charged tail and its reserved slot without establishing durability.
    fn pending_outcome_record_count(&self, operation: ClockOperation) -> Option<u32> {
        let next_records: u32 = self.status.record_count.checked_add(1)?;
        (self.reserved_outcome_record_count(operation)? == next_records).then_some(next_records)
    }

    /// Read the complete logical record count for the exact charged operation.
    fn reserved_outcome_record_count(&self, operation: ClockOperation) -> Option<u32> {
        let entry: &JournalEntry = self.entries.last()?;
        if entry.operation != operation || entry.outcome.is_some() {
            return None;
        }
        let reserved_records: u32 = self.status.operation_count.checked_mul(2)?;
        (reserved_records <= self.header.limits.max_records()).then_some(reserved_records)
    }

    /// Consume exact volatile knowledge before entering the single append attempt.
    ///
    /// # Errors
    /// Only returned proven `NoWrite` restores that knowledge and the unused slot.
    /// Every uncertain or unwinding call retains the charge and possible slot,
    /// with no append retry or successful acknowledgement. An explicit uncertain
    /// return retains only the exact expectation for readback.
    fn persist_known_outcome(
        &mut self,
        settlement: KnownSettlement,
    ) -> Result<Execution, OperationError> {
        let next_records: Option<u32> = self.settlement_record_count(settlement.operation);
        self.status.fence = Some(FenceReason::OutcomeUncertain);
        let before_records: u32 = self.status.record_count;
        let next_records: u32 = next_records.ok_or(OperationError::OutcomeUncertain)?;
        let operation: ClockOperation = settlement.operation;
        let outcome: KnownOutcome = settlement.outcome;
        if outcome.check_for(operation).is_err() {
            return Err(OperationError::OutcomeUncertain);
        }
        self.status.record_count = next_records;
        match self.storage.append_and_sync(settlement.into_record()) {
            Ok(()) => {}
            Err(WriteFailure::NoWrite) => {
                self.status.record_count = before_records;
                self.known_settlement = Some(KnownSettlement { operation, outcome });
                return Err(OperationError::OutcomeNotWritten);
            }
            Err(WriteFailure::Uncertain) => {
                self.unconfirmed_outcome = Some(UnconfirmedOutcome { operation, outcome });
                return Err(OperationError::OutcomeUncertain);
            }
        }
        self.acknowledge_outcome(operation, outcome)?;
        Ok(Execution::Committed(outcome))
    }

    /// Publish the durable result without changing accounting or entering storage.
    ///
    /// # Errors
    /// A missing, different, or already resolved tail cannot acknowledge settlement.
    fn acknowledge_outcome(
        &mut self,
        operation: ClockOperation,
        outcome: KnownOutcome,
    ) -> Result<(), OperationError> {
        let entry: &mut JournalEntry = self
            .entries
            .last_mut()
            .ok_or(OperationError::OutcomeUncertain)?;
        if entry.operation != operation
            || entry.outcome.is_some()
            || outcome.check_for(operation).is_err()
        {
            return Err(OperationError::OutcomeUncertain);
        }
        entry.outcome = Some(outcome);
        self.status.fence = None;
        Ok(())
    }
}

/// Private settlement controls over normally admitted pending reservations.
#[cfg(test)]
#[path = "clock_journal/tests/private_cases.rs"]
mod contract_tests;
