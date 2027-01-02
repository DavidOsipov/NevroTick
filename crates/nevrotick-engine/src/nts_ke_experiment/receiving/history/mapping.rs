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
use time_core::leap::{LeapClaim, LeapContext, LeapRefusal};
use time_core::{
    FixtureConditionedForecast, FixtureConditionedFrequency, FixtureFrequencyError,
    FixtureReferenceReadiness, FixtureSettledPrediction, FixtureTerminalFeedback,
};
#[cfg(test)]
use time_domain::LeapError;
use time_domain::{
    DomainError, EraWindow, LeapInterpretation, MonotonicNs, UtcCoordinateQ32, unfold_ntp,
};

use super::super::{
    JoinedRead, ProtectedLeapAssessment, ProtectedReceiptAdmission, peer_timestamp_refusal,
    source_scale_refusal,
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
    /// Checked claim with its original ledger, exchange and protection.
    claim: LeapClaim<'static>,
    /// Additional fixture exclusion, independent of calendar protection.
    #[cfg(test)]
    guard_overlap: bool,
}

/// These are the only two calendar outcomes eligible for a nonvoting
/// check. Neither can contribute a row or substitute for an assessment.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum CalendarGap {
    /// One or both peer timestamps were absent and LI was silent.
    MissingTimestamp,
    /// Both timestamps were present and the independent day contradicts LI.
    Conflict,
}

/// Facts checked under the same mapping at preparation and at publication.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct ReceiptValidity {
    /// Inclusive end of this original's eligibility.
    pub(super) through: Instant,
    /// Keep the reason for withholding a row through the whole triplet check.
    pub(super) leap: Result<ProtectedLeapAssessment, CalendarGap>,
}

/// An independent date, claim or full-span check failed.
pub(in crate::nts_ke_experiment::receiving) enum CalendarRefusal {
    /// An original peer timestamp is outside the independent support or order.
    PeerTime,
    /// The original calendar or indicator prevented publication.
    Local(LeapRefusal),
}

impl ReceiptCalendar {
    /// Bind this peer's claim to the clock's complete independent protection.
    /// A fixture can also exclude an explicit interval.
    /// # Errors
    /// Refuse unsupported dates or a claim window outside the whole exchange.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn new(
        calendar: &LeapContext<'static>,
        claim_time: EraWindow,
        guard: Option<EraWindow>,
    ) -> Result<Self, LeapError> {
        let exchange: EraWindow = calendar.exchange().dates();
        Ok(Self {
            claim: calendar.claim(claim_time)?,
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
        unfold_ntp(
            stamp.seconds(),
            stamp.fraction(),
            &self.claim.context().exchange().dates(),
        )
        .map(Some)
        .map_err(|_: DomainError| CalendarRefusal::PeerTime)
    }

    /// Check every available time. A surviving receive must allow at least
    /// one transmit in the original claim window, even if no transmit arrived.
    /// # Errors
    /// Refuse incompatible peer dates. The mapping lock requires an event-free
    /// segment even when a missing timestamp prevents warning assessment.
    fn check_peer_dates(&self, header: RawHeader) -> Result<(), CalendarRefusal> {
        let claim: EraWindow = self.claim.dates();
        let received: Option<UtcCoordinateQ32> = self.peer_time(header.receive_timestamp())?;
        let sent: Option<UtcCoordinateQ32> = self.peer_time(header.transmit_timestamp())?;
        if sent
            .is_some_and(|time: UtcCoordinateQ32| time < claim.earliest() || time > claim.latest())
            || received.is_some_and(|time: UtcCoordinateQ32| time > sent.unwrap_or(claim.latest()))
        {
            return Err(CalendarRefusal::PeerTime);
        }
        Ok(())
    }

    /// Apply the independent calendar to both authenticated peer stamps.
    /// # Errors
    /// Refuse missing or incompatible claims, crossings and inclusive guard overlap.
    pub(in crate::nts_ke_experiment::receiving) fn check(
        &self,
        header: RawHeader,
    ) -> Result<ProtectedLeapAssessment, CalendarRefusal> {
        if peer_timestamp_refusal(header).is_some() {
            return Err(CalendarRefusal::PeerTime);
        }
        self.check_peer_dates(header)?;
        #[cfg(test)]
        if self.guard_overlap {
            self.claim
                .context()
                .check_segment()
                .map_err(CalendarRefusal::Local)?;
            return Err(CalendarRefusal::Local(LeapRefusal::Guard));
        }
        self.claim
            .assess(header.leap_indicator())
            .map_err(CalendarRefusal::Local)
    }
}

/// Issued once from the actual settled feedback. Keep the lower bound on
/// capture time even if the numerical prediction is unavailable or spent.
struct AfterMovement {
    /// The earlier identity chart. Keep its tags, never a link back to its owner.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    retired: time_core::FixtureChartFrames,
    /// Original catalogue and its acknowledgement, including the historical age origin.
    movement: CatalogueMovement,
    /// Only an explicitly reserved transition also binds the later guarded read.
    reserved_at: Option<Instant>,
    /// Historical result at acknowledgement, with no lease or reference loan.
    prediction: Result<FixtureSettledPrediction, FixtureFrequencyError>,
}

/// The sole post-event chart allowed by the whole catalogue. Retaining a
/// historical position never keeps the supplier alive through this requirement.
pub(crate) struct CalendarBarrier {
    /// Last protected instant on the same monotonic axis as every opening send.
    through: Instant,
    /// Original allocation only. A lost chart does not remove the barrier.
    clock: std::sync::Weak<HistoryClock>,
    /// Exact predecessor retired by this policy, without retaining custody.
    pub(super) retired: std::sync::Weak<HistoryClock>,
    /// Required issuer revision on this chart, distinct from the clock frame.
    revision: NonZeroU64,
    /// Only the controlled supplier can advance an event in this experiment.
    #[cfg(test)]
    boundary: UtcCoordinateQ32,
}

impl CalendarBarrier {
    /// A strong original must still exist. A replacement with the same labels
    /// cannot reuse the allocation while this weak reference survives.
    pub(super) fn admits(&self, clock: &Arc<HistoryClock>, revision: NonZeroU64) -> bool {
        self.revision == revision && self.clock.ptr_eq(&Arc::downgrade(clock))
    }

    /// The leading edge of the first send must be beyond the entire guard.
    pub(super) fn protects(&self, opening: Instant) -> bool {
        opening <= self.through
    }
}

/// One original local clock chart, shared before acquisition. Its allocation
/// distinguishes equal labels from different issuers. Retaining the chart
/// never retains the live mapping lease or permission to act.
pub(in crate::nts_ke_experiment) struct HistoryClock {
    /// Original date and measurement profile.
    pub(in crate::nts_ke_experiment) profile: ExperimentalProfile,
    /// Original ledger, exchange and protection shared before any peer claim.
    calendar: LeapContext<'static>,
    /// Clock generation on the declared numerical chart.
    pub(in crate::nts_ke_experiment) generation: NonZeroU64,
    /// Controlled identity view of coordinates relative to the catalogue's
    /// common history origin. Its source generation declares the expected
    /// mapping revision independently of each retained lease.
    pub(in crate::nts_ke_experiment) reference: time_core::FixtureAffineChart,
    /// The successor's history starts at acknowledgement or the later reserved handoff.
    after: Option<AfterMovement>,
    /// One disposition across all positions, retained even after withdrawal.
    terminal: RwLock<ClockDisposition>,
}

#[cfg(test)]
/// One test-only close under the complete catalogue lock. A successor
/// cannot restart the ordinal sequence through the original constructor.
pub(in crate::nts_ke_experiment) struct ReferenceTurn<'producer, 'chart> {
    /// Present only with a charged sequence from the exact prior close.
    transfer: Option<time_core::FixtureCatalogueHandoff>,
    /// Fresh permission ends with this particular guarded close.
    reference: time_core::FixtureTerminalReference<'producer, 'chart>,
}

#[cfg(test)]
impl<'producer, 'chart> ReferenceTurn<'producer, 'chart> {
    /// Only a genuine original close can start with the initial controller.
    #[must_use]
    pub(in crate::nts_ke_experiment) fn initial(
        self,
    ) -> Option<time_core::FixtureTerminalReference<'producer, 'chart>> {
        self.transfer.is_none().then_some(self.reference)
    }
    /// Spend once at this close. No prior chart, issue authority or active
    /// clock reading may be reconstructed from the forecast.
    /// # Errors
    /// Preserve the exact new admission refusal. No retry is possible.
    pub(in crate::nts_ke_experiment) fn admit(
        self,
        active: time_domain::ActiveAwakeNs,
        association: time_core::FixtureFrequencyClockAssociation,
    ) -> Result<time_core::FixturePhasePlanOwner<'producer, 'chart>, time_core::FixturePhaseError>
    {
        self.transfer
            .ok_or(time_core::FixturePhaseError::TerminalCatalogue)?
            .admit(self.reference, active, association)
    }
}

/// Only a reserved close can cross a movement. At the second retirement
/// discard the controller cursor inside the guard, before issuing any chart.
#[cfg(test)]
#[expect(
    clippy::large_enum_variant,
    reason = "retain Core's single-use transfer inline without allocating at a guarded close"
)]
enum Reservation {
    /// Continue the original charged sequence once.
    Continue(time_core::FixtureCatalogueHandoff),
    /// Allow only a final fresh measurement on the new coordinates.
    Measure,
}

/// Each consumed chart owns one successor at most. The last chart has
/// a predecessor and no controller, so it cannot extend the chain.
pub(in crate::nts_ke_experiment) struct ClockDisposition {
    /// Historical Core outcome. A prediction is never a clock supplier.
    pub(in crate::nts_ke_experiment) feedback: FixtureTerminalFeedback,
    /// Consumed once by the supplier. Detached terminal data cannot issue it.
    movement: Option<CatalogueMovement>,
    /// Only a committed nonempty support on the successor spends this comparison.
    compared: bool,
    /// Only a guarded retirement can reserve the next acquisition.
    #[cfg(test)]
    reservation: Option<Reservation>,
    /// Exact allocation issued after confirmation, independent of the leases.
    next: Option<Arc<HistoryClock>>,
}

impl ClockDisposition {
    /// Classify the already checked edge while the original is read-locked.
    /// Only confirmed movement installs a successor on this disposition.
    #[must_use]
    pub(super) const fn issued_successor(&self) -> bool {
        self.next.is_some()
    }

    /// The original movement, borrowed through the catalogue's read guard.
    /// Only its owner may record a successful handoff.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    #[must_use]
    pub(in crate::nts_ke_experiment) const fn movement(&self) -> Option<&CatalogueMovement> {
        self.movement.as_ref()
    }
}

/// Exclusive custody of the original chart through one synchronous decision.
#[must_use = "reconcile terminal use before releasing the catalogue"]
pub(in crate::nts_ke_experiment) struct HistoryClockClosing<'a> {
    /// Never shared with the observing callback.
    prior: RwLockWriteGuard<'a, ClockDisposition>,
    /// Original clock movement and binding, only for the exact issued successor.
    predecessor: Option<&'a CatalogueMovement>,
    /// Only this close took a verified transfer from the original controller.
    #[cfg(test)]
    continuing: bool,
}

impl HistoryClockClosing<'_> {
    /// A new receipt can still update an unchanged chart after proof of no
    /// effect. It cannot restart the simulated correction sequence.
    pub(in crate::nts_ke_experiment) fn unused(&self) -> bool {
        #[cfg(test)]
        if matches!(self.prior.reservation, Some(Reservation::Measure)) {
            return false;
        }
        self.predecessor.is_none()
            && matches!(self.prior.feedback, FixtureTerminalFeedback::Unissued)
    }

    /// Reserve the first completed comparison under the same lock as the
    /// fresh publication. An expired historical forecast still spends it.
    /// A second reader can have prepared a value but cannot publish it.
    pub(in crate::nts_ke_experiment) fn take_comparison(&mut self) -> bool {
        self.predecessor.is_some() && !std::mem::replace(&mut self.prior.compared, true)
    }
    /// Check the live successor's exact ordered originals. Readiness alone
    /// lends nothing; only the matching terminal close can consume custody.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn pending_for<'config>(
        &self,
        current: impl Iterator<Item = &'config SourceConfigurationSnapshot>,
    ) -> bool {
        self.predecessor
            .is_some_and(|prior: &CatalogueMovement| -> bool { prior.matches(current) })
            && matches!(self.prior.reservation, Some(Reservation::Continue(_)))
            && matches!(self.prior.feedback, FixtureTerminalFeedback::Unissued)
    }

    /// Finish Core's real loan under this guarded close. Only the original
    /// producer can write its continuation. A callback return or a matching
    /// historical report cannot seed the successor slot. Neither user of
    /// the scoped loans can retain the reference or substitute another token.
    /// # Errors
    /// Preserve a rejected close. A continuation admitted to the consumer
    /// is spent on any result, including refusal or no issuance.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn finish_trial<'chart>(
        &mut self,
        pending: time_core::FixturePendingReference<'_, 'chart>,
        at: MonotonicNs,
        roster: crate::source_policy::CatalogueOriginals<'_>,
        inspect: Option<&crate::nts_ke_experiment::managed_preview::ReferenceObserver<'_>>,
        report: &mut crate::ProtectedOperatorObservation,
        publish: impl FnOnce(
            &time_core::FixtureTerminalReference<'_, 'chart>,
            &mut crate::ProtectedOperatorObservation,
        ),
    ) -> Result<FixtureTerminalFeedback, time_core::FixtureConditionedCombinationError> {
        let (outcome, accounting): (
            FixtureTerminalFeedback,
            time_core::FixtureCatalogueAccounting,
        ) = pending.finish_with_accounting(
            at,
            |terminal: time_core::FixtureTerminalReference<'_, 'chart>| -> () {
                publish(&terminal, report);
                let Some(inspect) = inspect else {
                    return;
                };
                if self.unused() {
                    inspect(
                        report,
                        Some(ReferenceTurn {
                            transfer: None,
                            reference: terminal,
                        }),
                    );
                } else if self.pending_for(
                    roster
                        .iter()
                        .map(crate::ManagedProtectedSeriesReport::configuration),
                ) && let Some(Reservation::Continue(transfer)) =
                    self.prior.reservation.take()
                {
                    self.continuing = true;
                    inspect(
                        report,
                        Some(ReferenceTurn {
                            transfer: Some(transfer),
                            reference: terminal,
                        }),
                    );
                }
            },
        )?;
        if self.unused() {
            self.prior.reservation = accounting.handoff.map(Reservation::Continue);
        } else if self.continuing {
            self.prior.reservation =
                accounting
                    .handoff
                    .map(|_: time_core::FixtureCatalogueHandoff| -> Reservation {
                        Reservation::Measure
                    });
        }
        report.delivery = accounting.retirement.map_or(Ok(accounting.receipt), Err);
        Ok(outcome)
    }

    /// Only the final Core close can report a new operation. A later pass
    /// without a request must preserve a previously consumed opportunity.
    /// Retain a numerical result only for the same guarded close and the
    /// complete model that actually survived it. Losing that join never erases
    /// movement or reopens a poll or request.
    pub(in crate::nts_ke_experiment) fn record(
        &mut self,
        mut feedback: FixtureTerminalFeedback,
        closing: MonotonicNs,
        frequency: Option<&FixtureConditionedFrequency>,
        mut movement: Option<CatalogueMovement>,
    ) -> Option<&FixtureTerminalFeedback> {
        #[cfg(test)]
        let eligible: bool = self.unused() || self.continuing;
        #[cfg(not(test))]
        let eligible: bool = self.unused();
        if !eligible || matches!(feedback, FixtureTerminalFeedback::Unissued) {
            return None;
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
        Some(&self.prior.feedback)
    }
}

impl HistoryClock {
    /// Retire one controlled generation under policy custody. The independent
    /// supplier declares the protected instant and first usable chart, never
    /// a peer. Reallocate the successor here so no earlier work can carry it.
    /// This issues no Windows mapping or authority over a transient operation.
    /// # Errors
    /// Refuse a repeated or regressed boundary, wrong original, ambiguous span,
    /// substituted generation or shared successor without changing policy.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn retire_at_event(
        self: &Arc<Self>,
        authority: &crate::SourcePolicyAuthority,
        calendar: &LeapContext<'static>,
        boundary: UtcCoordinateQ32,
        through: Instant,
        successor: Arc<Self>,
    ) -> Result<Arc<Self>, ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{HistoryCalendar, MappingWithdrawn, SourcePolicy};
        calendar
            .check_reacquisition(boundary, &successor.calendar)
            .map_err(|_: LeapError| HistoryCalendar)?;
        let current: NonZeroU64 = self.reference.frames().source_generation();
        let revision: NonZeroU64 = current.checked_add(1).ok_or(MappingWithdrawn)?;
        if successor.reference.frames().source_generation() != revision
            || self.generation != self.reference.frames().source_frame()
            || successor.generation != self.generation
            || successor.reference.frames().source_frame() != self.generation
            || successor.after.is_some()
        {
            return Err(HistoryCalendar);
        }
        let mut policy: crate::source_policy::PolicyGuard<'_> =
            authority.catalogue_policy().map_err(|_| MappingWithdrawn)?;
        if let Some(prior) = policy.calendar().map_err(SourcePolicy)?
            && (boundary <= prior.boundary
                || through <= prior.through
                || current != prior.revision
                || !prior.clock.ptr_eq(&Arc::downgrade(self)))
        {
            return Err(HistoryCalendar);
        }
        // A calendar change can retire a measured chart. It cannot settle a
        // pending operation, transfer a controller or restart a spent sequence.
        let prior: RwLockReadGuard<'_, ClockDisposition> =
            self.terminal.try_read().map_err(|_| MappingWithdrawn)?;
        if !matches!(prior.feedback, FixtureTerminalFeedback::Unissued)
            || matches!(prior.reservation, Some(Reservation::Continue(_)))
            || prior.next.is_some()
        {
            return Err(MappingWithdrawn);
        }
        #[cfg(any(windows, target_os = "linux"))]
        if let Some(after) = &self.after {
            let anchor: &crate::SourceIdentity = after.movement.anchor();
            let _original_policy: Option<&mut CalendarBarrier> =
                policy.movement_calendar(anchor).map_err(SourcePolicy)?;
            if through < after.movement.earliest(anchor).ok_or(MappingWithdrawn)?
                || after.reserved_at.is_some_and(|at: Instant| through < at)
            {
                return Err(HistoryCalendar);
            }
        }
        let mut issued: Self = Arc::try_unwrap(successor).map_err(|_| MappingWithdrawn)?;
        let fresh: &mut ClockDisposition =
            issued.terminal.get_mut().map_err(|_| MappingWithdrawn)?;
        if !matches!(fresh.feedback, FixtureTerminalFeedback::Unissued)
            || fresh.reservation.is_some()
            || fresh.next.is_some()
        {
            return Err(MappingWithdrawn);
        }
        if self.after.is_some() || matches!(prior.reservation, Some(Reservation::Measure)) {
            fresh.reservation = Some(Reservation::Measure);
        }
        let clock: Arc<Self> = Arc::new(issued);
        policy
            .retire_calendar(CalendarBarrier {
                through,
                clock: Arc::downgrade(&clock),
                retired: Arc::downgrade(self),
                revision,
                boundary,
            })
            .map_err(SourcePolicy)?;
        Ok(clock)
    }

    /// Bind checked fixture inputs to a new allocation. No reset is available.
    /// # Errors
    /// Refuse a chart without an interpretation over its full date support.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn controlled(
        profile: ExperimentalProfile,
        calendar: &LeapContext<'static>,
        generation: NonZeroU64,
        reference: time_core::FixtureAffineChart,
    ) -> Result<Self, LeapError> {
        if profile.dates() != calendar.exchange().dates() {
            return Err(LeapError::UnsupportedDates);
        }
        Ok(Self {
            profile,
            calendar: *calendar,
            generation,
            reference,
            after: None,
            terminal: RwLock::new(ClockDisposition {
                feedback: FixtureTerminalFeedback::Unissued,
                movement: None,
                compared: false,
                #[cfg(test)]
                reservation: None,
                next: None,
            }),
        })
    }

    /// Supply the original immutable inputs to a controlled issuer.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) const fn calendar(&self) -> &LeapContext<'static> {
        &self.calendar
    }

    /// Historical interval knowledge, without any right to reuse the clock.
    pub(in crate::nts_ke_experiment) const fn exchange(&self) -> &LeapInterpretation {
        self.calendar.exchange()
    }

    /// Check an original monotonic observation against this transformation's
    /// inclusive bounds. This neither extends the mapping nor attests custody.
    pub(in crate::nts_ke_experiment) fn covers_coordinate(&self, at: MonotonicNs) -> bool {
        let domain: time_core::FixtureChartDomain = self.reference.domain();
        domain.start() <= at && at <= domain.end()
    }

    /// Issue a standalone measurement chart after a confirmed change.
    /// A failed forecast cannot erase the receipt. A reserved transfer
    /// always requires the original catalogue and its guarded handoff.
    /// # Errors
    /// Refuse contention, uncertain delivery, a late acknowledgement,
    /// invalidation, a crossed frame or a second issuance. Leave the original
    /// disposition intact.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn successor(
        self: &Arc<Self>,
        authority: &crate::SourcePolicyAuthority,
        frames: time_core::FixtureChartFrames,
    ) -> Result<Arc<Self>, ProtectedReceiptAdmission> {
        self.issue_successor(authority, frames, None)
    }

    /// Bind the delivered replacement without reusing either retired frame.
    /// # Errors
    /// Refuse a crossed generation, conflicting frame or unrepresentable chart.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    fn successor_reference(
        &self,
        delivered: time_core::FixtureChartFrames,
        frames: time_core::FixtureChartFrames,
    ) -> Result<time_core::FixtureAffineChart, ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::ForeignMapping;
        let original: time_core::FixtureChartFrames = self.reference.frames();
        let conflicts = |prior: time_core::FixtureChartFrames| -> bool {
            [prior.source_frame(), prior.target_frame()]
                .iter()
                .any(|id: &NonZeroU64| *id == frames.source_frame() || *id == frames.target_frame())
                || [prior.source_generation(), prior.target_generation()]
                    .iter()
                    .any(|revision: &NonZeroU64| {
                        *revision == frames.source_generation()
                            || *revision == frames.target_generation()
                    })
        };
        if delivered.source_frame() != self.generation
            || delivered.source_frame() != original.source_frame()
            || delivered.source_generation() != original.source_generation()
            || frames.source_frame() != delivered.target_frame()
            || frames.source_generation() != delivered.target_generation()
            || conflicts(original)
            || self
                .after
                .as_ref()
                .is_some_and(|prior: &AfterMovement| conflicts(prior.retired))
        {
            return Err(ForeignMapping);
        }
        let reference: time_core::FixtureAffineChart =
            time_core::FixtureAffineChart::new(frames, self.reference.domain(), 0.0, 0.0)
                .map_err(|_| ForeignMapping)?;
        Ok(reference)
    }

    /// The guarded caller retains the ordered population through both
    /// movements. Require the actual revalidated handoff instant for this
    /// exact movement before transferring either kind of reservation.
    /// Retired frames and revisions may occur on neither side of the new chart.
    /// # Errors
    /// Reject changed custody or frames atomically, leaving the receipt intact.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn issue_successor(
        self: &Arc<Self>,
        authority: &crate::SourcePolicyAuthority,
        frames: time_core::FixtureChartFrames,
        continuing: Option<(&[SourceConfigurationSnapshot], Instant)>,
    ) -> Result<Arc<Self>, ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{ForeignMapping, HistoryDuplicate, MappingWithdrawn};

        // Match receiving lock order. No other receipt may see a successor
        // before the issuing policy requires that exact allocation.
        let mut policy: crate::source_policy::PolicyGuard<'_> =
            authority.catalogue_policy().map_err(|_| MappingWithdrawn)?;
        let mut state: RwLockWriteGuard<'_, ClockDisposition> =
            self.terminal.try_write().map_err(|_| MappingWithdrawn)?;
        let FixtureTerminalFeedback::Settled {
            readiness: FixtureReferenceReadiness::CoordinateChanged,
            retirement: None,
            replacement: Some(delivered),
            observed_at,
            prediction: Some(prediction),
            ..
        } = &state.feedback
        else {
            return Err(MappingWithdrawn);
        };
        if state.next.is_some() || (self.after.is_some() && continuing.is_none()) {
            return Err(HistoryDuplicate);
        }
        if let Some((expected, at)) = continuing {
            if !matches!(
                (&self.after, &state.reservation),
                (None, Some(Reservation::Continue(_))) | (Some(_), Some(Reservation::Measure))
            ) {
                return Err(MappingWithdrawn);
            }
            let movement: &CatalogueMovement = state.movement.as_ref().ok_or(MappingWithdrawn)?;
            if !movement.matches(expected.iter()) {
                return Err(ForeignMapping);
            }
            if movement.handoff_at() != Some(at) {
                return Err(ProtectedReceiptAdmission::MappingUnavailable);
            }
        } else if state.reservation.is_some() {
            return Err(ProtectedReceiptAdmission::MappingUnavailable);
        }
        // The standalone caller has no reserved handoff sample. A confirmed
        // movement stays spent, even when its acknowledgement is outside the
        // chart. Expiry of the forecast alone does not retire the chart.
        if !self.covers_coordinate(*observed_at) {
            return Err(ProtectedReceiptAdmission::MappingUnavailable);
        }
        let original: time_core::FixtureChartFrames = self.reference.frames();
        let reference: time_core::FixtureAffineChart =
            self.successor_reference(*delivered, frames)?;
        let movement: &CatalogueMovement = state.movement.as_ref().ok_or(MappingWithdrawn)?;
        let required: Option<&mut CalendarBarrier> = policy
            .movement_calendar(movement.anchor())
            .map_err(ProtectedReceiptAdmission::SourcePolicy)?;
        if required
            .as_ref()
            .is_some_and(|barrier| !barrier.admits(self, original.source_generation()))
        {
            return Err(ProtectedReceiptAdmission::HistoryCalendar);
        }
        let mut issued: Self = Self::controlled(
            self.profile,
            &self.calendar,
            frames.source_frame(),
            reference,
        )
        .map_err(|_| ProtectedReceiptAdmission::HistoryCalendar)?;
        issued.after = Some(AfterMovement {
            retired: original,
            reserved_at: continuing
                .map(|(_, at): (&[SourceConfigurationSnapshot], Instant)| -> Instant { at }),
            prediction: *prediction,
            movement: state.movement.take().ok_or(MappingWithdrawn)?,
        });
        if let Some(Reservation::Continue(transfer)) = state.reservation.take() {
            issued
                .terminal
                .get_mut()
                .map_err(|_| MappingWithdrawn)?
                .reservation = Some(Reservation::Continue(transfer));
        }
        let next: Arc<Self> = Arc::new(issued);
        if let Some(barrier) = required {
            // Movement changes the required chart, never the original event
            // edge, opening floor or retired predecessor.
            barrier.clock = Arc::downgrade(&next);
            barrier.revision = frames.source_generation();
        }
        state.next = Some(Arc::clone(&next));
        Ok(next)
    }

    /// Read only the spent operation on the original allocation. Taking
    /// the sole successor ends readback on this generation, even though the
    /// historic terminal record survives. The guard excludes that transfer
    /// through the handoff sample and cannot issue another operation.
    /// # Errors
    /// Refuse contention, interrupted ownership or a replaced generation.
    #[cfg(any(windows, test))]
    pub(in crate::nts_ke_experiment) fn for_handoff(
        &self,
    ) -> Result<RwLockReadGuard<'_, ClockDisposition>, crate::ProtectedHistoryError> {
        self.terminal
            .try_read()
            .ok()
            .filter(|state: &RwLockReadGuard<'_, ClockDisposition>| state.next.is_none())
            .ok_or(crate::ProtectedHistoryError::MappingWithdrawn)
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
            predecessor: self
                .after
                .as_ref()
                .map(|after: &AfterMovement| &after.movement),
            #[cfg(test)]
            continuing: false,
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
    /// Refuse invalid calendar or numerical declarations before issuance.
    /// The locked consumer checks the original chart on every use.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn controlled(
        bounds: MappingBounds,
        calendar_source: &LeapContext<'static>,
        claim: EraWindow,
        declaration: HistoryDeclaration,
    ) -> Result<Self, ProtectedReceiptAdmission> {
        let calendar: ReceiptCalendar = ReceiptCalendar::new(calendar_source, claim, None)
            .map_err(|_| ProtectedReceiptAdmission::HistoryCalendar)?;
        Self {
            bounds,
            calendar,
            declaration,
        }
        .checked()
    }

    /// Validate the original numerical inputs without recomputing or losing the guard.
    /// # Errors
    /// Reject unusable precision or skew even for an unmeasured series.
    #[cfg(test)]
    fn checked(self) -> Result<Self, ProtectedReceiptAdmission> {
        let declaration: &HistoryDeclaration = &self.declaration;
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
        Ok(self)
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
        if &self.declaration.clock.calendar != self.calendar.claim.context() {
            return Err(ProtectedReceiptAdmission::HistoryCalendar);
        }
        self.checked()
    }

    /// Recheck the original in contributor order. Keep its expiry and
    /// assessment together. The mapping guard remains with the caller.
    /// # Errors
    /// Refuse a changed/invalid mapping, calendar, source scale or age.
    pub(super) fn check_contributor(
        &self,
        read: &JoinedRead,
        deadline: Instant,
        original: ProtectedReceiptAdmission,
    ) -> Result<ReceiptValidity, ProtectedReceiptAdmission> {
        self.bounds.check(read)?;
        let header: RawHeader = read.history.history().receipt().fields().header();
        if let Some(refusal) = source_scale_refusal(read.history.configuration().declared_scale()) {
            return Err(refusal);
        }
        let leap: Result<ProtectedLeapAssessment, CalendarGap> =
            match (original, peer_timestamp_refusal(header)) {
                (ProtectedReceiptAdmission::MappingUnavailable, None) => {
                    match self.calendar.check(header) {
                        Ok(assessment) => Ok(assessment),
                        Err(CalendarRefusal::Local(LeapRefusal::Conflict)) => {
                            Err(CalendarGap::Conflict)
                        }
                        Err(_) => return Err(ProtectedReceiptAdmission::HistoryCalendar),
                    }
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
                        .check_peer_dates(header)
                        .map_err(|_: CalendarRefusal| ProtectedReceiptAdmission::HistoryCalendar)?;
                    let local: crate::measurement::CheckedLocal = crate::measurement::check_local(
                        self.declaration.clock.profile,
                        read.history.history().captures(),
                        read.history.history().receipt().accepted_at(),
                    )
                    .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?;
                    crate::quality::check_unmeasured_claims(
                        header,
                        local,
                        &self.declaration.quality,
                    )
                    .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?;
                    Err(CalendarGap::MissingTimestamp)
                }
                (_, Some(reason)) => return Err(reason),
                (_, None) => return Err(ProtectedReceiptAdmission::ForeignReceipt),
            };
        let remaining: Duration =
            self.bounds
                .remaining(read, deadline, self.declaration.receive_limit)?;
        let through: Instant = read
            .observed_at
            .checked_add(remaining)
            .ok_or(ProtectedReceiptAdmission::Deadline)?;
        Ok(ReceiptValidity { through, leap })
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
    /// unspent charts may switch as before. A settled position may reach
    /// its confirmed successor or the new chart that directly retired it.
    /// The caller locks the incoming clock and checks the capture bounds.
    /// # Errors
    /// Reject a detached successor, retired predecessor substitution, stale
    /// mapping revision or mapping whose validity predates acknowledgement.
    pub(super) fn predecessor<'prior>(
        &self,
        previous: Option<&'prior Arc<HistoryClock>>,
        barrier: Option<&CalendarBarrier>,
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
            if bounds.validity.start < received
                || after
                    .reserved_at
                    .is_some_and(|at: Instant| bounds.validity.start < at)
            {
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
            // A nonvoter may still hold the settled chart. Only issuance
            // under that chart's write lock installs its confirmed next.
            // Follow at most this single edge to the actual event retirement.
            let retired: &Arc<HistoryClock> = match &held.feedback {
                FixtureTerminalFeedback::Unissued => prior,
                FixtureTerminalFeedback::Settled {
                    readiness: FixtureReferenceReadiness::CoordinateChanged,
                    ..
                } => held.next.as_ref().ok_or(MappingWithdrawn)?,
                _ => return Err(MappingWithdrawn),
            };
            let event: &CalendarBarrier = barrier.ok_or(MappingWithdrawn)?;
            if !event.admits(current, self.binding.revision)
                || !event.retired.ptr_eq(&Arc::downgrade(retired))
            {
                return Err(MappingWithdrawn);
            }
            let after: &AfterMovement = retired.after.as_ref().ok_or(MappingWithdrawn)?;
            let received: Instant = after
                .movement
                .earliest(self.evidence()?.bounds.source.source_identity())
                .ok_or(ForeignMapping)?;
            if event.through < received
                || after
                    .reserved_at
                    .is_some_and(|at: Instant| event.through < at)
            {
                return Err(MappingValidity);
            }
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
    /// Challenge a measured position with a different settled original
    /// under the very same policy, chart and live lease. Publish nothing.
    /// # Errors
    /// Preserve any policy, lease or predecessor refusal at its actual gate.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn check_predecessor(
        &self,
        authority: &crate::SourcePolicyAuthority,
        original: &Arc<HistoryClock>,
    ) -> Result<(), ProtectedReceiptAdmission> {
        let policy: crate::source_policy::PolicyGuard<'_> = authority
            .catalogue_policy()
            .map_err(|_| ProtectedReceiptAdmission::MappingWithdrawn)?;
        let guard: HistoryMappingGuard<'_> = self.lock(&policy)?;
        let barrier: Option<&CalendarBarrier> = policy
            .calendar()
            .map_err(ProtectedReceiptAdmission::SourcePolicy)?;
        let _prior: RwLockReadGuard<'_, ClockDisposition> = guard
            .predecessor(Some(original), barrier)?
            .ok_or(ProtectedReceiptAdmission::ForeignMapping)?;
        Ok(())
    }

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
    pub(super) fn lock(
        &self,
        policy: &crate::source_policy::PolicyGuard<'_>,
    ) -> Result<HistoryMappingGuard<'_>, ProtectedReceiptAdmission> {
        self.binding.lock(policy)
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
        policy: &crate::source_policy::PolicyGuard<'_>,
    ) -> Result<HistoryMappingGuard<'_>, ProtectedReceiptAdmission> {
        let state: MutexGuard<'_, MappingState> = self
            .owner
            .state
            .try_lock()
            .map_err(|_| ProtectedReceiptAdmission::MappingWithdrawn)?;
        if state.revision != Some(self.revision) {
            return Err(ProtectedReceiptAdmission::MappingWithdrawn);
        }
        let mapping: &HistoryMapping = state
            .evidence
            .as_ref()
            .ok_or(ProtectedReceiptAdmission::MappingWithdrawn)?;
        let clock: &Arc<HistoryClock> = &self.owner.clock;
        if !Arc::ptr_eq(clock, &mapping.declaration.clock) {
            return Err(ProtectedReceiptAdmission::ForeignMapping);
        }
        // Bind all data and guard limits before checking any contribution
        // or absence, including at publication under the original locks.
        if policy
            .calendar()
            .map_err(ProtectedReceiptAdmission::SourcePolicy)?
            .is_some_and(|required: &CalendarBarrier| -> bool {
                !required.admits(clock, self.revision)
            })
            || mapping.calendar.claim.context() != &clock.calendar
            || clock.calendar.check_segment().is_err()
        {
            return Err(ProtectedReceiptAdmission::HistoryCalendar);
        }
        Ok(HistoryMappingGuard {
            binding: self,
            state,
        })
    }
}
