// SPDX-License-Identifier: GPL-2.0-only
//! Original read-side mapping custody for the bounded history handoff.
//!
//! Issuance here is confined to the controlled fixture until a qualified
//! mapping supplier exists. Numerical admission cannot construct that supplier.

use std::num::NonZeroU64;
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::{Duration, Instant};

use ntp_wire::{NtpTimestamp, RawHeader};
use time_core::{
    FixtureConditionedForecast, FixtureConditionedFrequency, FixtureFrequencyError,
    FixtureReferenceReadiness, FixtureSettledPrediction, FixtureTerminalFeedback,
};
use time_domain::{
    DomainError, EraWindow, LeapAtDayEnd, LeapInterpretation, MonotonicNs, UtcCoordinateQ32,
    unfold_ntp,
};
#[cfg(test)]
use time_domain::{LeapDateScope, LeapError, LeapKnowledge};

use super::super::{
    JoinedRead, ProtectedReceiptAdmission, peer_timestamp_refusal, source_scale_refusal,
};
use crate::nts_ke_experiment::managed_preview::CatalogueMovement;
use crate::{
    DeclaredQualityAssumptions, ExperimentalProfile, SoftwareClock, SourceConfigurationSnapshot,
};

/// Original definition, half-open capture window and independent error/age limits.
pub(in crate::nts_ke_experiment) struct MappingBounds {
    /// Original source configuration, including its owner and revision.
    source: SourceConfigurationSnapshot,
    /// Monotonic interval covering the original captures and observations.
    validity: Range<Instant>,
    /// Uncertainty supplied by the mapping.
    uncertainty: Duration,
    /// Maximum inclusive permitted uncertainty.
    uncertainty_limit: Duration,
    /// Maximum inclusive age since authenticated acceptance.
    age_limit: Duration,
}

impl MappingBounds {
    /// Preserve the controlled declaration without issuing current authority.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) const fn new(
        source: SourceConfigurationSnapshot,
        validity: Range<Instant>,
        uncertainty: Duration,
        uncertainty_limit: Duration,
        age_limit: Duration,
    ) -> Self {
        Self {
            source,
            validity,
            uncertainty,
            uncertainty_limit,
            age_limit,
        }
    }

    /// Require the exact original source and every capture edge, then apply
    /// the error limit and the original authenticated-acceptance age.
    /// # Errors
    /// Refuse a foreign source, uncovered capture, excessive error or age.
    pub(in crate::nts_ke_experiment::receiving) fn check(
        &self,
        read: &JoinedRead,
    ) -> Result<(), ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{
            ForeignMapping, MappingUncertainty, MappingValidity, ReceiptAge,
        };
        if !read
            .history
            .configuration()
            .same_configuration(&self.source)
        {
            return Err(ForeignMapping);
        }
        if !covers_captures(&self.validity, &read.history.history().captures())
            || !self.validity.contains(&read.observed_at)
        {
            return Err(MappingValidity);
        }
        if self.uncertainty > self.uncertainty_limit {
            return Err(MappingUncertainty);
        }
        if read.since_acceptance > self.age_limit {
            return Err(ReceiptAge);
        }
        Ok(())
    }

    /// Intersect the two inclusive age limits and the two exclusive deadlines.
    /// Call after checking the original at this same observation.
    /// # Errors
    /// Refuse reversed time, exhausted age or an exclusive end already reached.
    pub(in crate::nts_ke_experiment::receiving) fn remaining(
        &self,
        read: &JoinedRead,
        deadline: Instant,
        receive_limit: Duration,
    ) -> Result<Duration, ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{Deadline, ReceiptAge};
        let capture: SoftwareClock = read.history.history().captures()[2];
        if read.observed_at < capture.monotonic_after() {
            return Err(Deadline);
        }
        let age: Duration = read
            .observed_at
            .checked_duration_since(capture.monotonic_after())
            .ok_or(Deadline)?;
        let receive: Duration = receive_limit.checked_sub(age).ok_or(ReceiptAge)?;
        let acceptance: Duration = self
            .age_limit
            .checked_sub(read.since_acceptance)
            .ok_or(ReceiptAge)?;
        let exclusive: Instant = deadline.min(self.validity.end);
        let last: Duration = exclusive
            .checked_duration_since(read.observed_at)
            .and_then(|span: Duration| span.checked_sub(Duration::from_nanos(1)))
            .ok_or(Deadline)?;
        Ok(receive.min(acceptance).min(last))
    }
}

/// Require both edges of every original bracket inside the half-open mapping.
pub(in crate::nts_ke_experiment::receiving) fn covers_captures(
    validity: &Range<Instant>,
    captures: &[SoftwareClock; 3],
) -> bool {
    captures.iter().all(|capture: &SoftwareClock| {
        validity.contains(&capture.monotonic()) && validity.contains(&capture.monotonic_after())
    })
}

/// Independent calendar and full possible exchange supplied by the original mapping.
pub(in crate::nts_ke_experiment) struct ReceiptCalendar {
    /// Independent window for the peer's transmit-time claim.
    claim_time: EraWindow,
    /// Independent knowledge of the leap event at the claim day's end.
    day_end: LeapAtDayEnd,
    /// Calendar interpretation of the full possible exchange.
    exchange: LeapInterpretation,
    /// Whether that exchange overlaps the independent leap guard.
    guard_overlap: bool,
}

/// Result of reconciling the original authenticated leap indication.
pub(in crate::nts_ke_experiment::receiving) enum CalendarWarning {
    /// The peer made no leap warning claim.
    Silent,
    /// The independent calendar corroborates the peer warning.
    Corroborated,
    /// The calendar has no knowledge of the claimed event.
    Uncovered,
}

/// An independent date, claim or full-span check failed.
pub(in crate::nts_ke_experiment::receiving) enum CalendarRefusal {
    /// An original peer timestamp is outside the independent support or order.
    PeerTime,
    /// The independent claim window does not establish a single warning day.
    AmbiguousDay,
    /// The peer warning conflicts with the independently known event.
    Claim,
    /// The exchange crosses a leap boundary.
    Crossing,
    /// The exchange overlaps the independent leap guard interval.
    Guard,
}

impl ReceiptCalendar {
    /// Interpret the controlled independent claim time, exchange and guard.
    /// # Errors
    /// Refuse unsupported dates or a claim window outside the whole exchange.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn new(
        calendar: &LeapKnowledge<'_>,
        scope: LeapDateScope,
        claim_time: EraWindow,
        exchange: EraWindow,
        guard: Option<EraWindow>,
    ) -> Result<Self, LeapError> {
        if claim_time.earliest() < exchange.earliest() || claim_time.latest() > exchange.latest() {
            return Err(LeapError::UnsupportedDates);
        }
        Ok(Self {
            claim_time,
            day_end: calendar.event_at_day_end(claim_time, scope)?,
            exchange: calendar.interpret(exchange, scope)?,
            guard_overlap: guard.is_some_and(|guard: EraWindow| {
                exchange.earliest() <= guard.latest() && guard.earliest() <= exchange.latest()
            }),
        })
    }

    /// A zero sentinel provides no coordinate. A present peer stamp must
    /// unfold uniquely inside this exchange's independent support.
    /// # Errors
    /// Refuse an unsupported stamp instead of treating it as absent.
    fn peer_time(&self, stamp: NtpTimestamp) -> Result<Option<UtcCoordinateQ32>, CalendarRefusal> {
        if stamp.bits() == 0 {
            return Ok(None);
        }
        unfold_ntp(stamp.seconds(), stamp.fraction(), &self.exchange.dates())
            .map(Some)
            .map_err(|_: DomainError| CalendarRefusal::PeerTime)
    }

    /// Check every available time. A surviving receive must allow at least
    /// one transmit in the original claim window, even if no transmit arrived.
    /// # Errors
    /// Refuse incompatible peer dates, possible crossings and inclusive guard overlap.
    fn check_dates(&self, header: RawHeader) -> Result<(), CalendarRefusal> {
        let received: Option<UtcCoordinateQ32> = self.peer_time(header.receive_timestamp())?;
        let sent: Option<UtcCoordinateQ32> = self.peer_time(header.transmit_timestamp())?;
        if sent.is_some_and(|time: UtcCoordinateQ32| {
            time < self.claim_time.earliest() || time > self.claim_time.latest()
        }) || received
            .is_some_and(|time: UtcCoordinateQ32| time > sent.unwrap_or(self.claim_time.latest()))
        {
            return Err(CalendarRefusal::PeerTime);
        }
        if self.exchange.crosses_leap_boundary() {
            return Err(CalendarRefusal::Crossing);
        }
        if self.guard_overlap {
            return Err(CalendarRefusal::Guard);
        }
        Ok(())
    }

    /// Apply the independent calendar to both authenticated peer stamps.
    /// # Errors
    /// Refuse missing or incompatible claims, crossings and inclusive guard overlap.
    pub(in crate::nts_ke_experiment::receiving) fn check(
        &self,
        header: RawHeader,
    ) -> Result<CalendarWarning, CalendarRefusal> {
        if peer_timestamp_refusal(header).is_some() {
            return Err(CalendarRefusal::PeerTime);
        }
        self.check_dates(header)?;
        match (header.leap_indicator(), self.day_end) {
            (0, _) => Ok(CalendarWarning::Silent),
            (1, LeapAtDayEnd::Positive) | (2, LeapAtDayEnd::Negative) => {
                Ok(CalendarWarning::Corroborated)
            }
            (1 | 2, LeapAtDayEnd::Unknown) => Ok(CalendarWarning::Uncovered),
            (1 | 2, LeapAtDayEnd::AmbiguousDay) => Err(CalendarRefusal::AmbiguousDay),
            _ => Err(CalendarRefusal::Claim),
        }
    }

    /// Preserve the independent calendar's original span knowledge in fixture reports.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment::receiving) const fn events(
        &self,
    ) -> time_domain::LeapEventKnowledge {
        self.exchange.events()
    }
}

/// Issued once from the actual settled feedback. Keep the lower bound on
/// capture time even if the numerical prediction is unavailable or spent.
struct AfterMovement {
    /// Original catalogue and the earliest admissible new capture.
    movement: CatalogueMovement,
    /// Historical result at acknowledgement, with no lease or reference loan.
    prediction: Result<FixtureSettledPrediction, FixtureFrequencyError>,
}

/// One original local clock chart, shared before acquisition. Its allocation
/// distinguishes equal labels from different issuers. Retaining the chart
/// never retains the live mapping lease or permission to act.
pub(in crate::nts_ke_experiment) struct HistoryClock {
    /// Original date and measurement profile.
    pub(in crate::nts_ke_experiment) profile: ExperimentalProfile,
    /// Clock generation on the declared numerical chart.
    pub(in crate::nts_ke_experiment) generation: NonZeroU64,
    /// Controlled identity view of coordinates relative to the catalogue's
    /// common history origin. Its source generation declares the expected
    /// mapping revision independently of each retained lease.
    pub(in crate::nts_ke_experiment) reference: time_core::FixtureAffineChart,
    /// An observation-only successor may cover no capture before this receipt.
    after: Option<AfterMovement>,
    /// One disposition across all positions, retained even after withdrawal.
    terminal: RwLock<ClockDisposition>,
}

/// The consumed chart owns exactly one successor. There is no reverse edge
/// or unbounded chain. A successor may measure, but cannot issue a correction.
pub(in crate::nts_ke_experiment) struct ClockDisposition {
    /// Historical Core outcome. A prediction is never a clock supplier.
    pub(in crate::nts_ke_experiment) feedback: FixtureTerminalFeedback,
    /// Consumed once by the supplier. Detached terminal data cannot issue it.
    movement: Option<CatalogueMovement>,
    /// Only a committed nonempty support on the successor spends this comparison.
    compared: bool,
    /// Exact allocation issued after confirmation, independent of the leases.
    next: Option<Arc<HistoryClock>>,
}

/// Exclusive custody of the original chart through one synchronous decision.
#[must_use = "reconcile terminal use before releasing the catalogue"]
pub(in crate::nts_ke_experiment) struct HistoryClockClosing<'a> {
    /// Never shared with the observing callback.
    prior: RwLockWriteGuard<'a, ClockDisposition>,
    /// A fresh coordinate after movement does not restart the consumed cursor.
    original: bool,
}

impl HistoryClockClosing<'_> {
    /// A new receipt can still update an unchanged chart after proof of no
    /// effect. It cannot restart the simulated correction sequence.
    pub(in crate::nts_ke_experiment) fn unused(&self) -> bool {
        self.original && matches!(self.prior.feedback, FixtureTerminalFeedback::Unissued)
    }

    /// Reserve the first completed comparison under the same lock as the
    /// fresh publication. An expired historical forecast still spends it.
    /// A second reader can have prepared a value but cannot publish it.
    pub(in crate::nts_ke_experiment) fn take_comparison(&mut self) -> bool {
        !self.original && !std::mem::replace(&mut self.prior.compared, true)
    }

    /// Only the final Core close can report a new operation. A later pass
    /// without a request must preserve a previously consumed opportunity.
    /// Retain a numerical result only for the same guarded close and the
    /// complete model that actually survived it. Losing that join never erases
    /// movement or reopens a poll or request.
    pub(in crate::nts_ke_experiment) fn record(
        mut self,
        mut feedback: FixtureTerminalFeedback,
        closing: MonotonicNs,
        frequency: Option<&FixtureConditionedFrequency>,
        mut movement: Option<CatalogueMovement>,
    ) {
        if !self.unused() || matches!(feedback, FixtureTerminalFeedback::Unissued) {
            return;
        }
        if let FixtureTerminalFeedback::Settled {
            ordinal,
            observed_at,
            replacement,
            readiness,
            retirement,
            prediction: Some(result),
        } = &mut feedback
            && let Ok(value) = result
            && (*readiness != FixtureReferenceReadiness::CoordinateChanged
                || retirement.is_some()
                || value.ordinal() != *ordinal
                || value.evaluated_at() != *observed_at
                || Some(value.frames()) != *replacement
                || !frequency
                    .and_then(FixtureConditionedFrequency::closing_forecast)
                    .is_some_and(|closed: FixtureConditionedForecast| -> bool {
                        closed.evaluated_at() == closing && value.follows(&closed)
                    }))
        {
            *result = Err(FixtureFrequencyError::ValidationInvariant);
            *replacement = None;
            movement = None;
        }
        self.prior.movement = movement;
        self.prior.feedback = feedback;
    }
}

impl HistoryClock {
    /// Bind checked fixture inputs to a new allocation. No reset is available.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn controlled(
        profile: ExperimentalProfile,
        generation: NonZeroU64,
        reference: time_core::FixtureAffineChart,
    ) -> Self {
        Self {
            profile,
            generation,
            reference,
            after: None,
            terminal: RwLock::new(ClockDisposition {
                feedback: FixtureTerminalFeedback::Unissued,
                movement: None,
                compared: false,
                next: None,
            }),
        }
    }

    /// Bind an independently declared identity chart to a confirmed change.
    /// A failed forecast cannot erase the receipt. No lease, cursor, vote or
    /// fitted row transfers. Only the controlled supplier can issue this chart.
    /// # Errors
    /// Refuse contention, uncertain delivery, invalidation, a crossed frame,
    /// or a second issuance without disturbing the original disposition.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn successor(
        &self,
        frames: time_core::FixtureChartFrames,
    ) -> Result<Arc<Self>, ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{ForeignMapping, HistoryDuplicate, MappingWithdrawn};

        let mut state: RwLockWriteGuard<'_, ClockDisposition> =
            self.terminal.try_write().map_err(|_| MappingWithdrawn)?;
        let FixtureTerminalFeedback::Settled {
            readiness: FixtureReferenceReadiness::CoordinateChanged,
            retirement: None,
            replacement: Some(delivered),
            prediction: Some(prediction),
            ..
        } = &state.feedback
        else {
            return Err(MappingWithdrawn);
        };
        if self.after.is_some() || state.next.is_some() {
            return Err(HistoryDuplicate);
        }
        let original: time_core::FixtureChartFrames = self.reference.frames();
        if delivered.source_frame() != self.generation
            || delivered.source_frame() != original.source_frame()
            || delivered.source_generation() != original.source_generation()
            || frames.source_frame() != delivered.target_frame()
            || frames.source_generation() != delivered.target_generation()
            || [original.source_frame(), original.target_frame()].contains(&frames.target_frame())
            || [original.source_generation(), original.target_generation()]
                .contains(&frames.target_generation())
        {
            return Err(ForeignMapping);
        }
        let reference: time_core::FixtureAffineChart =
            time_core::FixtureAffineChart::new(frames, self.reference.domain(), 0.0, 0.0)
                .map_err(|_| ForeignMapping)?;
        let mut issued: Self = Self::controlled(self.profile, frames.source_frame(), reference);
        issued.after = Some(AfterMovement {
            prediction: *prediction,
            movement: state.movement.take().ok_or(MappingWithdrawn)?,
        });
        let next: Arc<Self> = Arc::new(issued);
        state.next = Some(Arc::clone(&next));
        Ok(next)
    }

    /// Borrow the retained disposition even after withdrawal. Contention
    /// or poison gives no reading. Never acquire a new publication permit.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn terminal(
        &self,
    ) -> Option<RwLockReadGuard<'_, ClockDisposition>> {
        self.terminal.try_read().ok()
    }

    /// Preserve a retired controller's receipt without restoring eligibility.
    fn unchanged(feedback: &FixtureTerminalFeedback) -> bool {
        match feedback {
            FixtureTerminalFeedback::Unissued => true,
            FixtureTerminalFeedback::RetiredBeforeIssue { .. }
            | FixtureTerminalFeedback::Unsettled => false,
            FixtureTerminalFeedback::Settled {
                readiness,
                retirement,
                prediction,
                replacement,
                ordinal: _,
                observed_at: _,
            } => {
                *readiness == FixtureReferenceReadiness::Ready
                    && retirement.is_none()
                    && replacement.is_none()
                    && prediction.is_none()
            }
        }
    }

    /// Borrow the immutable input before learning. A concurrent close can
    /// only make this speculative computation redundant. Publication checks
    /// the one-use marker again under exclusive custody.
    pub(in crate::nts_ke_experiment) fn prior_prediction(
        &self,
    ) -> Option<&Result<FixtureSettledPrediction, FixtureFrequencyError>> {
        let after: &AfterMovement = self.after.as_ref()?;
        if self
            .terminal
            .try_read()
            .is_ok_and(|state: RwLockReadGuard<'_, ClockDisposition>| -> bool { state.compared })
        {
            return None;
        }
        Some(&after.prediction)
    }

    /// Prevent a concurrent terminal decision through publication or projection.
    /// # Errors
    /// Refuse contention, poisoning or lost continuity without waiting.
    pub(super) fn read(&self) -> Result<impl Drop + '_, ProtectedReceiptAdmission> {
        let prior: RwLockReadGuard<'_, ClockDisposition> = self
            .terminal
            .try_read()
            .map_err(|_| ProtectedReceiptAdmission::MappingWithdrawn)?;
        if !Self::unchanged(&prior.feedback) {
            return Err(ProtectedReceiptAdmission::MappingWithdrawn);
        }
        Ok(prior)
    }

    /// Acquire once for the entire roster, after locking all its issuers.
    /// # Errors
    /// Refuse a publication in progress, interrupted writer or retired chart.
    pub(in crate::nts_ke_experiment) fn closing(
        &self,
    ) -> Result<HistoryClockClosing<'_>, crate::ProtectedHistoryError> {
        let prior: RwLockWriteGuard<'_, ClockDisposition> = self
            .terminal
            .try_write()
            .map_err(|_| crate::ProtectedHistoryError::MappingWithdrawn)?;
        if !Self::unchanged(&prior.feedback) {
            return Err(crate::ProtectedHistoryError::MappingWithdrawn);
        }
        Ok(HistoryClockClosing {
            prior,
            original: self.after.is_none(),
        })
    }

    /// Observe live custody at the controlled commit without changing feedback.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn in_use(&self) -> bool {
        matches!(
            self.terminal.try_write(),
            Err(std::sync::TryLockError::WouldBlock)
        )
    }
}

/// Original independently declared history inputs, fixed by the mapping issuer.
#[derive(Clone)]
pub(in crate::nts_ke_experiment) struct HistoryDeclaration {
    /// Original clock identity, date and generation, independent of the source lease.
    pub(in crate::nts_ke_experiment) clock: Arc<HistoryClock>,
    /// Original declared quality assumptions for the receipt measurements.
    pub(in crate::nts_ke_experiment) quality: DeclaredQualityAssumptions,
    /// Declared positive regression weighting precision.
    pub(in crate::nts_ke_experiment) precision: f64,
    /// Declared nonnegative clock skew for Core conditioning.
    pub(in crate::nts_ke_experiment) skew: f64,
    /// Maximum inclusive age since the trailing capture.
    pub(in crate::nts_ke_experiment) receive_limit: Duration,
    /// Explicitly arm the protected delay comparison for this issuer and path.
    /// No continuity claim is implied by a configuration or endpoint alone.
    pub(in crate::nts_ke_experiment) delay_ratio: Option<time_core::FixtureDelayRatio>,
    /// Original path generation for Core history.
    pub(in crate::nts_ke_experiment) path_generation: NonZeroU64,
}

/// The original evidence and declarations for a single source context.
pub(in crate::nts_ke_experiment) struct HistoryMapping {
    /// Original source, capture, uncertainty and acceptance bounds.
    bounds: MappingBounds,
    /// Original independent calendar and leap guard.
    calendar: ReceiptCalendar,
    /// Original checked numerical and generation declarations.
    declaration: HistoryDeclaration,
}

impl HistoryMapping {
    /// Assemble a controlled supplier only; no native path can issue it yet.
    /// # Errors
    /// Refuse invalid numerical declarations before issuance.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn controlled(
        bounds: MappingBounds,
        calendar: ReceiptCalendar,
        declaration: HistoryDeclaration,
    ) -> Result<Self, ProtectedReceiptAdmission> {
        if calendar.exchange.dates() != declaration.clock.profile.dates() {
            return Err(ProtectedReceiptAdmission::HistoryCalendar);
        }
        if !declaration.precision.is_finite()
            || declaration.precision <= 0.0
            || !declaration.skew.is_finite()
            // Core projection terms require a normal skew or either zero.
            // This also applies when no row can be constructed.
            || declaration.skew.is_subnormal()
            || declaration.skew < 0.0
        {
            return Err(ProtectedReceiptAdmission::HistoryNumerics);
        }
        Ok(Self {
            bounds,
            calendar,
            declaration,
        })
    }

    /// Replace one controlled declaration before issue and run the same
    /// admission again. A refused change leaves no usable replacement.
    /// # Errors
    /// Preserve any declaration refusal from the original constructor.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn redeclare(
        mut self,
        adjust: impl FnOnce(&mut HistoryDeclaration),
    ) -> Result<Self, ProtectedReceiptAdmission> {
        adjust(&mut self.declaration);
        Self::controlled(self.bounds, self.calendar, self.declaration)
    }

    /// Recheck full original evidence at this read and obtain the absolute
    /// inclusive eligibility end. The mapping guard remains with the caller.
    /// # Errors
    /// Refuse a changed/invalid mapping, calendar, source scale or age.
    pub(super) fn valid_through(
        &self,
        read: &JoinedRead,
        deadline: Instant,
        original: ProtectedReceiptAdmission,
    ) -> Result<Instant, ProtectedReceiptAdmission> {
        self.bounds.check(read)?;
        let header: RawHeader = read.history.history().receipt().fields().header();
        if let Some(refusal) = source_scale_refusal(read.history.configuration().declared_scale()) {
            return Err(refusal);
        }
        match (original, peer_timestamp_refusal(header)) {
            (ProtectedReceiptAdmission::MappingUnavailable, None) => {
                self.calendar
                    .check(header)
                    .map_err(|_: CalendarRefusal| ProtectedReceiptAdmission::HistoryCalendar)?;
            }
            (
                ProtectedReceiptAdmission::PeerTimestampUnavailable,
                Some(ProtectedReceiptAdmission::PeerTimestampUnavailable),
            ) => {
                // No numerical claim or leap warning can be carried across
                // a missing timestamp. Keep every independent local check.
                if header.leap_indicator() != 0 {
                    return Err(ProtectedReceiptAdmission::HistoryCalendar);
                }
                self.calendar
                    .check_dates(header)
                    .map_err(|_: CalendarRefusal| ProtectedReceiptAdmission::HistoryCalendar)?;
                let local: crate::measurement::CheckedLocal = crate::measurement::check_local(
                    self.declaration.clock.profile,
                    read.history.history().captures(),
                    read.history.history().receipt().accepted_at(),
                )
                .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?;
                crate::quality::check_unmeasured_claims(header, local, &self.declaration.quality)
                    .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?;
            }
            (_, Some(reason)) => return Err(reason),
            (_, None) => return Err(ProtectedReceiptAdmission::ForeignReceipt),
        }
        let remaining: Duration =
            self.bounds
                .remaining(read, deadline, self.declaration.receive_limit)?;
        read.observed_at
            .checked_add(remaining)
            .ok_or(ProtectedReceiptAdmission::Deadline)
    }

    /// Borrow the fixed numerical declarations from this mapping.
    pub(super) const fn declaration(&self) -> &HistoryDeclaration {
        &self.declaration
    }
}

/// One original issuer; replacing evidence never resets or reuses its revision.
pub(in crate::nts_ke_experiment) struct HistoryMappingOwner {
    /// Original coordinates survive even a period without current evidence.
    clock: Arc<HistoryClock>,
    /// The issuer's current revision and evidence, changed under one lock.
    state: Mutex<MappingState>,
    #[cfg(test)]
    before_publish: Option<BeforePublish>,
}

/// Locked revision and evidence of one original issuer.
struct MappingState {
    /// Current revision, or permanent exhaustion when absent.
    revision: Option<NonZeroU64>,
    /// Current evidence, or a withdrawn mapping when absent.
    evidence: Option<HistoryMapping>,
}

#[cfg(test)]
type BeforePublish = Box<dyn Fn(&HistoryMappingOwner) + Send + Sync>;

impl HistoryMappingOwner {
    /// Create the controlled original supplier, with no production issuance path.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn new(revision: NonZeroU64, mapping: HistoryMapping) -> Self {
        Self {
            clock: Arc::clone(&mapping.declaration.clock),
            state: Mutex::new(MappingState {
                revision: Some(revision),
                evidence: Some(mapping),
            }),
            before_publish: None,
        }
    }

    /// Bind a controlled change between actual Core preparation and closing custody.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn with_before_publish(
        mut self,
        action: impl Fn(&Self) + Send + Sync + 'static,
    ) -> Self {
        self.before_publish = Some(Box::new(action));
        self
    }

    /// Bind the exact current original evidence before the acquisition starts.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn lease(self: &Arc<Self>) -> Option<HistoryMappingLease> {
        let state: MutexGuard<'_, MappingState> = self.state.try_lock().ok()?;
        let profile: ExperimentalProfile = state.evidence.as_ref()?.declaration.clock.profile;
        Some(HistoryMappingLease {
            binding: HistoryMappingRevision {
                owner: Arc::clone(self),
                revision: state.revision?,
            },
            profile,
        })
    }

    /// Observe contention only. A poisoned issuer is never evidence of custody.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn gate_is_held(&self) -> bool {
        matches!(
            self.state.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        )
    }

    /// Hold a controlled issuer busy through a real nonblocking pass decision.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn hold_for_test(&self) -> Option<impl Drop + '_> {
        self.state.try_lock().ok()
    }

    /// Withdraw or reissue the controlled mapping, preserving sticky exhaustion.
    /// # Errors
    /// Refuse contested custody or exhausted revision. A foreign chart
    /// consumes the revision and leaves the old mapping withdrawn.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn replace(
        &self,
        mapping: Option<HistoryMapping>,
    ) -> Result<(), ProtectedReceiptAdmission> {
        let mut state: MutexGuard<'_, MappingState> = self
            .state
            .try_lock()
            .map_err(|_| ProtectedReceiptAdmission::MappingWithdrawn)?;
        let next: Option<NonZeroU64> = state
            .revision
            .and_then(|revision: NonZeroU64| revision.checked_add(1));
        *state = MappingState {
            revision: next,
            evidence: None,
        };
        state
            .revision
            .ok_or(ProtectedReceiptAdmission::MappingWithdrawn)?;
        if let Some(candidate) = &mapping
            && !Arc::ptr_eq(&self.clock, &candidate.declaration.clock)
        {
            return Err(ProtectedReceiptAdmission::ForeignMapping);
        }
        state.evidence = mapping;
        Ok(())
    }
}

/// The exact issuer and revision captured before submitting the original job.
pub(in crate::nts_ke_experiment) struct HistoryMappingLease {
    /// Original, non-renewing identity for this publication.
    binding: HistoryMappingRevision,
    /// Original immutable date/measurement declaration for historical reporting.
    profile: ExperimentalProfile,
}

/// Identity retained for a synchronous recheck only. It cannot issue a new lease.
pub(in crate::nts_ke_experiment) struct HistoryMappingRevision {
    /// Retained identity of the original issuer.
    owner: Arc<HistoryMappingOwner>,
    /// Exact revision issued to this invocation.
    revision: NonZeroU64,
}

/// Mapping custody held through a source publication or the joined decision.
#[must_use = "retain the original revision through the history decision"]
pub(in crate::nts_ke_experiment) struct HistoryMappingGuard<'a> {
    /// The same identity that passed the check under this lock.
    binding: &'a HistoryMappingRevision,
    /// Locked original issuer state held through the synchronous decision.
    state: MutexGuard<'a, MappingState>,
}

impl HistoryMappingGuard<'_> {
    /// Check the supplied chart against the original measured slot. Keep a
    /// different predecessor locked until the publication decision. Ordinary
    /// unspent charts may switch as before. After a loan, only the original
    /// allocation or its one confirmed successor can match. The caller also
    /// locks the incoming clock and rechecks every capture against the bounds.
    /// # Errors
    /// Reject a detached successor, retired predecessor substitution, stale
    /// mapping revision or mapping whose validity predates acknowledgement.
    pub(super) fn predecessor<'prior>(
        &self,
        previous: Option<&'prior Arc<HistoryClock>>,
    ) -> Result<Option<RwLockReadGuard<'prior, ClockDisposition>>, ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{ForeignMapping, MappingValidity, MappingWithdrawn};

        let current: &Arc<HistoryClock> = &self.binding.owner.clock;
        let Some(prior) = previous else {
            return if current.after.is_none() {
                Ok(None)
            } else {
                Err(ForeignMapping)
            };
        };
        if let Some(after) = &current.after {
            if current.reference.frames().source_generation() != self.binding.revision {
                return Err(ForeignMapping);
            }
            let bounds: &MappingBounds = &self.evidence()?.bounds;
            let received: Instant = after
                .movement
                .earliest(bounds.source.source_identity())
                .ok_or(ForeignMapping)?;
            if bounds.validity.start < received {
                return Err(MappingValidity);
            }
        }
        if self.on_clock(prior) {
            return Ok(None);
        }
        let held: RwLockReadGuard<'prior, ClockDisposition> =
            prior.terminal.try_read().map_err(|_| MappingWithdrawn)?;
        if current.after.is_some() {
            if !held
                .next
                .as_ref()
                .is_some_and(|next: &Arc<HistoryClock>| self.on_clock(next))
            {
                return Err(ForeignMapping);
            }
        } else if prior.after.is_some()
            || !matches!(held.feedback, FixtureTerminalFeedback::Unissued)
        {
            return Err(MappingWithdrawn);
        }
        Ok(Some(held))
    }

    /// Check the allocation shared across measured and missing positions.
    pub(in crate::nts_ke_experiment) fn on_clock(&self, original: &Arc<HistoryClock>) -> bool {
        Arc::ptr_eq(&self.binding.owner.clock, original)
    }

    /// Preserve exactly the locked revision for this pass, without sampling again.
    pub(super) fn retain_revision(&self) -> HistoryMappingRevision {
        HistoryMappingRevision {
            owner: Arc::clone(&self.binding.owner),
            revision: self.binding.revision,
        }
    }

    /// Borrow the evidence retained by this actual locked issuer.
    /// # Errors
    /// Refuse a missing withdrawn value.
    pub(super) fn evidence(&self) -> Result<&HistoryMapping, ProtectedReceiptAdmission> {
        self.state
            .evidence
            .as_ref()
            .ok_or(ProtectedReceiptAdmission::MappingWithdrawn)
    }
}

impl HistoryMappingLease {
    /// Return the exact original mapping revision for numerical context.
    pub(super) const fn revision(&self) -> NonZeroU64 {
        self.binding.revision
    }

    /// Return the immutable original measurement profile for historical reporting.
    pub(in crate::nts_ke_experiment::receiving) const fn profile(&self) -> ExperimentalProfile {
        self.profile
    }

    /// Equal numeric revisions alone cannot identify an original issuer.
    pub(super) fn same_issuer(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.binding.owner, &other.binding.owner)
    }

    /// Keep the original controlled supplier for independent late changes.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn original_issuer(&self) -> Arc<HistoryMappingOwner> {
        Arc::clone(&self.binding.owner)
    }

    /// Observe actual mapping contention at the controlled consumer.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn gate_is_held(&self) -> bool {
        self.binding.owner.gate_is_held()
    }

    /// Recheck the original job's evidence without refreshing it.
    /// # Errors
    /// Preserve the exact custody refusal of the retained revision.
    pub(super) fn lock(&self) -> Result<HistoryMappingGuard<'_>, ProtectedReceiptAdmission> {
        self.binding.lock()
    }

    /// Deliver only the selected controlled interruption after actual preparation.
    #[cfg(test)]
    pub(super) fn before_publish(&self) {
        if let Some(action) = &self.binding.owner.before_publish {
            action(&self.binding.owner);
        }
    }
}

impl HistoryMappingRevision {
    /// Retain identity for comparisons only. This cannot authorize a new commit.
    pub(super) fn issuer(&self) -> std::sync::Weak<HistoryMappingOwner> {
        Arc::downgrade(&self.owner)
    }

    /// Return the checked generation without reacquiring or extending custody.
    pub(super) const fn revision(&self) -> NonZeroU64 {
        self.revision
    }

    /// Retain the exact current mapping revision for a bounded decision.
    /// # Errors
    /// Reject unavailable or withdrawn evidence before invoking any operation.
    pub(in crate::nts_ke_experiment) fn lock(
        &self,
    ) -> Result<HistoryMappingGuard<'_>, ProtectedReceiptAdmission> {
        let state: MutexGuard<'_, MappingState> = self
            .owner
            .state
            .try_lock()
            .map_err(|_| ProtectedReceiptAdmission::MappingWithdrawn)?;
        if state.revision != Some(self.revision) || state.evidence.is_none() {
            return Err(ProtectedReceiptAdmission::MappingWithdrawn);
        }
        Ok(HistoryMappingGuard {
            binding: self,
            state,
        })
    }
}
