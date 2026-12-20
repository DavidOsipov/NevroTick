// SPDX-License-Identifier: GPL-2.0-only
//! Controlled mapping revisions for exercises of the actual joined receiving owner.

use std::num::NonZeroU64;
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, TryLockError, Weak};
use std::time::{Duration, Instant};

use ntp_wire::{NtpTimestamp, RawHeader};
use time_domain::{
    DomainError, EraWindow, LeapAtDayEnd, LeapDateScope, LeapError, LeapInterpretation,
    LeapKnowledge, UtcCoordinateQ32, unfold_ntp,
};

use super::super::datagram::ProtectedHistory;
use super::super::managed_preview::SeriesMeasurement;
use super::{
    ActivePower, FixtureLeapWarning, GuardedReceiving, JoinedRead, ManagedPowerObservation,
    ManagedProtectedHistory, ManagedReceivingContext, ProtectedReceiptAdmission,
    ReceivedOrdinaryReceipt, ReceivingDecision, ReceivingGuards, peer_timestamp_refusal,
    source_scale_refusal,
};
use crate::{SoftwareClock, SourceConfigurationSnapshot};

/// Independent calendar and span facts for this controlled mapping revision.
pub(in super::super) struct FixtureLeap {
    /// Original independent peer claim-time hypothesis.
    claim_time: EraWindow,
    /// Signed knowledge at the end of the entire peer claim-time hypothesis.
    day_end: LeapAtDayEnd,
    /// Whole possible exchange, with the original calendar's identity and coverage.
    exchange: LeapInterpretation,
    /// The independent inclusive guard intersects the possible exchange.
    guard_overlap: bool,
}

impl FixtureLeap {
    /// Interpret the fixture's independent claim time, exchange and guard.
    /// # Errors
    /// Refuse unsupported date scopes or a claim window outside the whole exchange.
    pub(in super::super) fn new(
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

    /// Decide the fixture outcome from the already admitted peer stamps and authenticated LI.
    /// A compatible result remains a controlled receiving observation.
    fn evaluate(&self, header: RawHeader) -> ProtectedReceiptAdmission {
        use ProtectedReceiptAdmission::{
            FixtureLeapAmbiguousDay, FixtureLeapClaimRefused, FixtureLeapCompatible,
            FixtureLeapCrossing, FixtureLeapGuard, FixtureLeapPeerTime,
        };

        if !self.covers_peer(header) {
            return FixtureLeapPeerTime;
        }
        if self.exchange.crosses_leap_boundary() {
            return FixtureLeapCrossing;
        }
        if self.guard_overlap {
            return FixtureLeapGuard;
        }
        let li: u8 = header.leap_indicator();
        let warning: FixtureLeapWarning = match (li, self.day_end) {
            (0, _) => FixtureLeapWarning::Silent,
            (1, LeapAtDayEnd::Positive) | (2, LeapAtDayEnd::Negative) => {
                FixtureLeapWarning::Corroborated
            }
            (1 | 2, LeapAtDayEnd::Unknown) => FixtureLeapWarning::Uncovered,
            (1 | 2, LeapAtDayEnd::AmbiguousDay) => return FixtureLeapAmbiguousDay,
            _ => return FixtureLeapClaimRefused,
        };
        FixtureLeapCompatible(warning, self.exchange.events())
    }

    /// Require both original peer stamps in the full independently issued support.
    /// The peer transmit stamp must also fit the narrower claim-time hypothesis.
    fn covers_peer(&self, header: RawHeader) -> bool {
        let [receive, transmit]: [NtpTimestamp; 2] =
            [header.receive_timestamp(), header.transmit_timestamp()];
        let exchange: EraWindow = self.exchange.dates();
        let Ok(received): Result<UtcCoordinateQ32, DomainError> =
            unfold_ntp(receive.seconds(), receive.fraction(), &exchange)
        else {
            return false;
        };
        let Ok(transmitted): Result<UtcCoordinateQ32, DomainError> =
            unfold_ntp(transmit.seconds(), transmit.fraction(), &exchange)
        else {
            return false;
        };
        received <= transmitted
            && self.claim_time.earliest() <= transmitted
            && transmitted <= self.claim_time.latest()
    }
}

/// The independent mapping and admission limits selected for a controlled exchange.
pub(in super::super) struct FixtureMapping {
    /// The actual issued definition selected by this supplier.
    source: SourceConfigurationSnapshot,
    /// Half-open interval for every original capture edge and the guarded receiving time.
    validity: Range<Instant>,
    /// Error supplied by the controlled mapping.
    uncertainty: Duration,
    /// Independent receiving limit for this fixture.
    uncertainty_limit: Duration,
    /// Limit on age from original packet acceptance in this fixture.
    age_limit: Duration,
    /// Optional independent leap evidence bound to this fixture mapping revision.
    leap: Option<FixtureLeap>,
}

impl FixtureMapping {
    /// Keep the half-open monotonic interval and the independent limits for receiving.
    pub(in super::super) const fn new(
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
            leap: None,
        }
    }

    /// Bind the independent leap evidence before issuing and leasing the mapping.
    pub(in super::super) const fn with_leap(mut self, leap: FixtureLeap) -> Self {
        self.leap = Some(leap);
        self
    }

    /// Evaluate the original exchange at the current receiving time under its original lease.
    /// Check every original capture edge and the final reading before error, age or leap use.
    fn evaluate(&self, read: &JoinedRead) -> ProtectedReceiptAdmission {
        let original: &ManagedProtectedHistory = &read.history;
        if !original.configuration().same_configuration(&self.source) {
            return ProtectedReceiptAdmission::ForeignMapping;
        }
        let history: &ProtectedHistory = original.history();
        let captures: [SoftwareClock; 3] = history.captures();
        if !covers_captures(&self.validity, &captures) || !self.validity.contains(&read.observed_at)
        {
            return ProtectedReceiptAdmission::MappingValidity;
        }
        if self.uncertainty > self.uncertainty_limit {
            return ProtectedReceiptAdmission::MappingUncertainty;
        }
        if read.since_acceptance > self.age_limit {
            return ProtectedReceiptAdmission::ReceiptAge;
        }
        if self.leap.is_some()
            && let Some(refusal) = source_scale_refusal(original.configuration().declared_scale())
        {
            return refusal;
        }
        let header: RawHeader = history.receipt().fields().header();
        if let Some(refusal) = peer_timestamp_refusal(header) {
            return refusal;
        }
        match &self.leap {
            Some(leap) => leap.evaluate(header),
            None => ProtectedReceiptAdmission::FixtureHandoff,
        }
    }
}

/// Require both edges of every original bracket to lie inside the half-open interval.
fn covers_captures(validity: &Range<Instant>, captures: &[SoftwareClock; 3]) -> bool {
    captures.iter().all(|capture: &SoftwareClock| {
        validity.contains(&capture.monotonic()) && validity.contains(&capture.monotonic_after())
    })
}

/// Isolate each outer edge so an inner timestamp cannot stand in for the whole span.
/// # Errors
/// Refuse an unrepresentable test coordinate.
/// # Panics
/// Fail if equality at the lower edge refuses or equality at expiry is accepted.
#[test]
fn controlled_validity_covers_both_outer_capture_edges() -> Result<(), ProtectedReceiptAdmission> {
    use std::time::UNIX_EPOCH;

    let start: Instant = Instant::now();
    let shift = |offset: u64| -> Result<Instant, ProtectedReceiptAdmission> {
        start
            .checked_add(Duration::from_nanos(offset))
            .ok_or(ProtectedReceiptAdmission::MappingValidity)
    };
    let captures: [SoftwareClock; 3] = [
        SoftwareClock {
            mono: start,
            utc: UNIX_EPOCH,
            mono_after: shift(1)?,
        },
        SoftwareClock {
            mono: shift(2)?,
            utc: UNIX_EPOCH,
            mono_after: shift(3)?,
        },
        SoftwareClock {
            mono: shift(4)?,
            utc: UNIX_EPOCH,
            mono_after: shift(5)?,
        },
    ];
    assert!(covers_captures(&(start..shift(6)?), &captures));
    assert!(!covers_captures(&(shift(1)?..shift(6)?), &captures));
    assert!(!covers_captures(&(start..shift(5)?), &captures));
    assert!(!covers_captures(&(start..shift(4)?), &captures));
    Ok(())
}

/// One current revision at an independently controlled issuer.
struct FixtureMappingState {
    /// No revision remains after checked exhaustion.
    revision: Option<NonZeroU64>,
    /// Withdrawal removes evidence even when the revision can advance.
    mapping: Option<FixtureMapping>,
}

/// A controlled issuer action outside the per-receipt locks. It receives
/// neither the pending history nor a way to supply the receiving decision.
type BeforeReceipt = Box<dyn Fn(&FixtureMappingOwner) + Send + Sync>;

/// The guarded history observer borrows the result synchronously. It cannot
/// supply the originals, revisions or the processing observation.
type HistoryProbe = Box<
    dyn Fn(&FixtureMappingOwner, Result<FixtureHistory<'_>, ProtectedReceiptAdmission>)
        + Send
        + Sync,
>;

/// One ordered take. Advancing consumes the previous stage. No third receipt
/// or missing member can start a replacement series under the same guard.
pub(super) enum Series {
    /// No original has yet been passed to the controlled mapping.
    First,
    /// The first successful individual reading under this same power gate.
    Middle(JoinedRead),
    /// Exactly two successful original readings, in acquisition order.
    Terminal([JoinedRead; 2]),
}

/// A joint observation borrowed only while the third leg holds all four gates.
/// Keep the individual reads for historical projection even when their ages
/// differ from the rechecked ages at the common terminal instant.
pub(in super::super) struct FixtureHistory<'a> {
    /// Original pre-acquisition lease, never supplied by the observer.
    context: &'a ManagedReceivingContext,
    /// Two retained originals and the actual terminal read.
    members: [&'a JoinedRead; 3],
    /// The original pre-submission measurement declaration.
    profile: Option<crate::ExperimentalProfile>,
    /// Delays from each acceptance to the very same terminal read.
    ages: [Duration; 3],
}

/// Bind every leg to the collector's declaration before preparation or publication.
/// Supplemental observations cannot supply or replace these inputs.
/// # Errors
/// Refuse missing terms or any mismatch before sampling or changing the destination.
fn require_quality<T>(
    context: &ManagedReceivingContext,
    rows: &[(SeriesMeasurement, T); 3],
) -> Result<(), PublicationRefusal> {
    let expected: &crate::DeclaredQualityAssumptions = context
        .quality
        .as_ref()
        .ok_or(PublicationRefusal::Quality)?;
    if rows
        .iter()
        .all(|row: &(SeriesMeasurement, T)| -> bool { row.0.matches_quality(expected) })
    {
        Ok(())
    } else {
        Err(PublicationRefusal::Quality)
    }
}

impl FixtureHistory<'_> {
    /// Consume the joint decision with its three conditional calculations.
    /// Capture authority from the original receiving context under its gates.
    /// # Errors
    /// Reject a missing declaration or lease, invalid precision or a calculation
    /// detached from its original position or quality inputs. Supplemental observations travel
    /// with each measurement and cannot supply its identity or values.
    pub(in super::super) fn prepare<T>(
        self,
        rows: [(SeriesMeasurement, T); 3],
        receive_limit: Duration,
        precision: f64,
    ) -> Result<PreparedSeries<T>, PublicationRefusal> {
        if !precision.is_finite() || precision <= 0.0 {
            return Err(PublicationRefusal::Precision);
        }
        let lease: &FixtureMappingLease = self
            .context
            .fixture
            .as_ref()
            .ok_or(ProtectedReceiptAdmission::MappingWithdrawn)?;
        for ((row, _), member) in rows.iter().zip(self.members) {
            if !row.belongs_to(&member.history) {
                return Err(ProtectedReceiptAdmission::ForeignReceipt.into());
            }
        }
        let profile: crate::ExperimentalProfile =
            self.profile.ok_or(PublicationRefusal::Declaration)?;
        require_quality(self.context, &rows)?;
        Ok(PreparedSeries {
            profile,
            issuer: Arc::downgrade(&lease.owner),
            revision: lease.revision,
            originals: self
                .members
                .map(|member: &JoinedRead| Arc::clone(&member.history)),
            terminal: self.members[2].observed_at,
            receive_limit,
            precision,
            rows,
        })
    }

    /// Borrow the exact allocations and their individual processing delays.
    pub(in super::super) fn originals(&self) -> [(&Arc<ManagedProtectedHistory>, Duration); 3] {
        self.members
            .map(|member: &JoinedRead| (&member.history, member.since_acceptance))
    }

    /// Return only the declaration retained outside the worker.
    pub(in super::super) const fn profile(&self) -> Option<crate::ExperimentalProfile> {
        self.profile
    }

    /// Keep the common endpoint and acceptance ages distinct from receive ages.
    pub(in super::super) const fn timing(&self) -> (Instant, [Duration; 3]) {
        (self.members[2].observed_at, self.ages)
    }
}

/// A private calculation is neither a fresh sample nor a live clock lease.
/// Consume the original three allocations together or discard the whole attempt.
#[must_use = "publish under the original gates or discard the calculation"]
pub(in super::super) struct PreparedSeries<T> {
    /// Weak custody avoids a cycle through the issuer's test observer.
    issuer: Weak<FixtureMappingOwner>,
    /// Original pre-acquisition revision, even if the mapping is reissued.
    revision: NonZeroU64,
    /// Checked era window and residual allowance used for all three measurements.
    profile: crate::ExperimentalProfile,
    /// Original histories in the same order as the numerical payload.
    originals: [Arc<ManagedProtectedHistory>; 3],
    /// Greatest processing observation already used by the calculation.
    terminal: Instant,
    /// Independent maximum from the trailing receive edge, inclusive.
    receive_limit: Duration,
    /// The weighting declaration, distinct from the combined peer precision.
    precision: f64,
    /// No numerical row may leave before all three qualify together.
    rows: [(SeriesMeasurement, T); 3],
}

/// Historical numerical publication on the original invocation chart.
/// These upper bounds cannot establish that the authority is still live.
pub(in super::super) struct PublishedSeries<T> {
    /// Numerical payload in original receipt order.
    pub(in super::super) rows: [(SeriesMeasurement, T); 3],
    /// Actual observation under the closing guards, which can be later than preparation.
    pub(in super::super) at: Instant,
    /// Last usable nanosecond relative to `at`, inclusive, one per original row.
    pub(in super::super) remaining: [Duration; 3],
}

/// Disposition of the separate, one-shot controlled publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in super::super) enum PublicationRefusal {
    /// The original job or one of its contributors is no longer current.
    Receiving(ProtectedReceiptAdmission),
    /// The original date or residual declaration is missing or changed.
    Declaration,
    /// Required quality inputs are missing or differ from the original calculation.
    Quality,
    /// The declared weighting precision changed since preparation.
    Precision,
    /// The exclusive destination already contains a result.
    Occupied,
}

impl From<ProtectedReceiptAdmission> for PublicationRefusal {
    fn from(reason: ProtectedReceiptAdmission) -> Self {
        Self::Receiving(reason)
    }
}

impl<T> PreparedSeries<T> {
    /// Reenter the same power binding after preparation. Preserve the original
    /// terminal floor and consume the attempt even if observation now fails.
    /// The scripted fourth reading is local to this test and never does I/O.
    /// # Errors
    /// Refuse unavailable power, lost authority, changed measurement inputs,
    /// expiry, changed weighting or a populated destination without modifying it.
    pub(in super::super) fn publish(
        self,
        context: &ManagedReceivingContext,
        power: &ActivePower<'_>,
        observe: impl FnOnce() -> (Instant, f64),
        slot: &mut Option<PublishedSeries<T>>,
    ) -> Result<(), PublicationRefusal> {
        self.with_current_publication(
            context,
            power,
            observe,
            |batch: PublishedSeries<T>| -> Result<(), PublicationRefusal> {
                if slot.is_some() {
                    return Err(PublicationRefusal::Occupied);
                }
                *slot = Some(batch);
                Ok(())
            },
        )?
    }

    /// Apply one bounded, synchronous controlled-history effect under the original gates.
    /// Its numerical preparation and destination ownership must already be established.
    /// The batch carries checked inputs at the closing instant; after the gates release
    /// it is historical. The effect must not wait, acquire the gates again, or perform I/O.
    /// # Errors
    /// Refuse loss of the original authority, chronology, inputs or availability
    /// before reaching the effect. A downstream refusal remains the effect's own result.
    fn with_current_publication<R>(
        self,
        context: &ManagedReceivingContext,
        power: &ActivePower<'_>,
        observe: impl FnOnce() -> (Instant, f64),
        effect: impl FnOnce(PublishedSeries<T>) -> R,
    ) -> Result<R, PublicationRefusal> {
        power.while_observed(&context.scope, |power: Option<ManagedPowerObservation>| {
            match power {
                Some(ManagedPowerObservation::NoEventObserved) => {}
                Some(ManagedPowerObservation::Invalidated) => {
                    return Err(ProtectedReceiptAdmission::PowerInvalidated.into());
                }
                Some(ManagedPowerObservation::Unavailable) => {
                    return Err(ProtectedReceiptAdmission::PowerUnavailable.into());
                }
                None => return Err(ProtectedReceiptAdmission::ForeignReceipt.into()),
            }
            let guards: ReceivingGuards<'_> = context.lock()?;
            for original in &self.originals {
                context.check_current(&guards, original)?;
            }
            let lease: &FixtureMappingLease = context
                .fixture
                .as_ref()
                .ok_or(ProtectedReceiptAdmission::MappingWithdrawn)?;
            if !self.issuer.ptr_eq(&Arc::downgrade(&lease.owner)) {
                return Err(ProtectedReceiptAdmission::ForeignMapping.into());
            }
            let state: MutexGuard<'_, FixtureMappingState> = lease
                .owner
                .state
                .try_lock()
                .map_err(|_| ProtectedReceiptAdmission::MappingWithdrawn)?;
            let mapping: &FixtureMapping = state
                .mapping
                .as_ref()
                .filter(|_| {
                    lease.revision == self.revision && state.revision == Some(self.revision)
                })
                .ok_or(ProtectedReceiptAdmission::MappingWithdrawn)?;
            // A current mapping cannot restore a dropped declaration or authorize
            // calculations made under a different date window or residual limit.
            if context.fixture_measurement() != Some(self.profile) {
                return Err(PublicationRefusal::Declaration);
            }
            require_quality(context, &self.rows)?;
            let (closing, precision): (Instant, f64) = observe();
            if closing < self.terminal || closing >= context.deadline {
                return Err(ProtectedReceiptAdmission::Deadline.into());
            }
            if precision.to_bits() != self.precision.to_bits() {
                return Err(PublicationRefusal::Precision);
            }
            let remaining: [Duration; 3] = self.remaining(mapping, closing, context.deadline)?;
            Ok(effect(PublishedSeries {
                rows: self.rows,
                at: closing,
                remaining,
            }))
        })
    }

    /// Intersect each original's inclusive age limits with both exclusive ends.
    /// Work in elapsed nanoseconds so a long allowance never advances an Instant.
    /// # Errors
    /// Reject invalid mapping evidence, reversal, expiry or either age overrun.
    fn remaining(
        &self,
        mapping: &FixtureMapping,
        closing: Instant,
        deadline: Instant,
    ) -> Result<[Duration; 3], ProtectedReceiptAdmission> {
        let exclusive: Instant = deadline.min(mapping.validity.end);
        let mut remaining: [Duration; 3] = [Duration::ZERO; 3];
        for (original, bound) in self.originals.iter().zip(&mut remaining) {
            let current: JoinedRead =
                JoinedRead::at(Arc::clone(original), closing).map_err(|(_, refusal)| refusal)?;
            let decision: ProtectedReceiptAdmission = mapping.evaluate(&current);
            if decision != ProtectedReceiptAdmission::FixtureHandoff {
                return Err(decision);
            }
            let capture: SoftwareClock = original.history().captures()[2];
            let age: Duration = closing
                .checked_duration_since(capture.monotonic_after())
                .ok_or(ProtectedReceiptAdmission::Deadline)?;
            let receive: Duration = self
                .receive_limit
                .checked_sub(age)
                .ok_or(ProtectedReceiptAdmission::ReceiptAge)?;
            let acceptance: Duration = mapping
                .age_limit
                .checked_sub(current.since_acceptance)
                .ok_or(ProtectedReceiptAdmission::ReceiptAge)?;
            // Both exclusive guards already passed. Only the duration is
            // narrowed by one tick, never either inclusive age allowance.
            let last: Duration = exclusive
                .checked_duration_since(closing)
                .and_then(|span: Duration| span.checked_sub(Duration::from_nanos(1)))
                .ok_or(ProtectedReceiptAdmission::Deadline)?;
            *bound = receive.min(acceptance).min(last);
        }
        Ok(remaining)
    }
}

impl Series {
    /// Retain individual observations only in the two prescribed slots, then
    /// consume those slots during the terminal lease visit. Missing or refused
    /// members, reordered serials and a spent take cannot issue a joint result.
    fn visit(
        self,
        read: &JoinedRead,
        context: &ManagedReceivingContext,
        guards: &ReceivingGuards<'_>,
        mapping: &FixtureMapping,
        owner: &FixtureMappingOwner,
        probe: &HistoryProbe,
    ) -> Option<Self> {
        let retain = || JoinedRead {
            history: Arc::clone(&read.history),
            since_acceptance: read.since_acceptance,
            observed_at: read.observed_at,
        };
        match (self, read.history.history().receipt().serial()) {
            (Self::First, 1) => Some(Self::Middle(retain())),
            (Self::Middle(first), 2) => Some(Self::Terminal([first, retain()])),
            (Self::Terminal([first, middle]), 3) => {
                let result: Result<FixtureHistory<'_>, ProtectedReceiptAdmission> =
                    mapping.recheck(context, guards, [&first, &middle, read]);
                probe(owner, result);
                None
            }
            _ => None,
        }
    }
}

impl FixtureMapping {
    /// Recheck both previous approvals at the third original's own approved
    /// observation, without acquiring another lock or advancing the clock.
    /// # Errors
    /// Refuse a crossed chart or exchange, an early first read, changed
    /// authority or a stale contributor. Individual results remain unchanged.
    fn recheck<'a>(
        &self,
        context: &'a ManagedReceivingContext,
        guards: &ReceivingGuards<'_>,
        members: [&'a JoinedRead; 3],
    ) -> Result<FixtureHistory<'a>, ProtectedReceiptAdmission> {
        let [first, middle, last]: [&JoinedRead; 3] = members;
        let terminal: &ProtectedHistory = last.history.history();
        if !super::joined_reads_ordered(
            terminal.committed_at(),
            first.observed_at,
            middle.observed_at,
        ) || middle.observed_at > last.observed_at
        {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        let mut ages: [Duration; 3] = [last.since_acceptance; 3];
        for (index, earlier) in [first, middle].into_iter().enumerate() {
            let original: &ProtectedHistory = earlier.history.history();
            if !Arc::ptr_eq(original.run_context(), terminal.run_context())
                || members[index + 1..].iter().any(|later: &&JoinedRead| {
                    Arc::ptr_eq(original.identity(), later.history.history().identity())
                })
            {
                return Err(ProtectedReceiptAdmission::ForeignReceipt);
            }
            context.check_current(guards, &earlier.history)?;
            let current: JoinedRead =
                JoinedRead::at(Arc::clone(&earlier.history), last.observed_at)
                    .map_err(|(_, refusal)| refusal)?;
            let decision: ProtectedReceiptAdmission = self.evaluate(&current);
            if decision != ProtectedReceiptAdmission::FixtureHandoff {
                return Err(decision);
            }
            ages[index] = current.since_acceptance;
        }
        Ok(FixtureHistory {
            context,
            members,
            profile: context.fixture_measurement(),
            ages,
        })
    }
}

/// The actual issuing and withdrawing owner for joined source controls.
pub(in super::super) struct FixtureMappingOwner {
    /// Carries current validity through each receiving transfer.
    state: Mutex<FixtureMappingState>,
    /// Schedule a change before Stop, policy and mapping custody.
    before_receipt: Option<BeforeReceipt>,
    /// Observe custody only after the actual consumer admits the original history.
    receiving_probe: Option<Box<dyn Fn() + Send + Sync>>,
    /// Scope an optional three-row comparison to the actual final mapping guard.
    history_probe: Option<HistoryProbe>,
    /// Separate controlled two-row decision, never a second per-packet handoff.
    pair_probe: Option<Box<dyn Fn(ProtectedReceiptAdmission) + Send + Sync>>,
}

impl FixtureMappingOwner {
    /// Construct the selected controlled authority before binding any acquisition.
    pub(in super::super) const fn new(revision: NonZeroU64, mapping: FixtureMapping) -> Self {
        Self {
            state: Mutex::new(FixtureMappingState {
                revision: Some(revision),
                mapping: Some(mapping),
            }),
            before_receipt: None,
            receiving_probe: None,
            history_probe: None,
            pair_probe: None,
        }
    }

    /// Bind the issuer schedule before acquisition. Each visit must be
    /// nonblocking because the joined receiver still owns power observation.
    pub(in super::super) fn with_before_receipt(
        mut self,
        action: impl Fn(&Self) + Send + Sync + 'static,
    ) -> Self {
        self.before_receipt = Some(Box::new(action));
        self
    }

    /// Inspect the real receiving gates without supplying a decision or history.
    pub(in super::super) fn with_receiving_probe(
        mut self,
        probe: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        self.receiving_probe = Some(Box::new(probe));
        self
    }

    /// Observe only the disposition of two originals at the second guarded read.
    /// A failed prerequisite leaves the observer without a successful pair.
    pub(in super::super) fn with_pair_probe(
        mut self,
        probe: impl Fn(ProtectedReceiptAdmission) + Send + Sync + 'static,
    ) -> Self {
        self.pair_probe = Some(Box::new(probe));
        self
    }

    /// Install a bounded nonblocking observer before submitting the worker.
    pub(in super::super) fn with_history_probe(
        mut self,
        probe: impl Fn(&Self, Result<FixtureHistory<'_>, ProtectedReceiptAdmission>)
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.history_probe = Some(Box::new(probe));
        self
    }

    /// Inspect custody without acquiring the held lock or replacing its revision.
    pub(in super::super) fn gate_is_held(&self) -> bool {
        matches!(self.state.try_lock(), Err(TryLockError::WouldBlock))
    }

    /// Bind this actual currently issued revision, without allowing later rebinding.
    pub(super) fn lease(self: &Arc<Self>) -> Option<FixtureMappingLease> {
        let state: MutexGuard<'_, FixtureMappingState> = self.state.try_lock().ok()?;
        state.mapping.as_ref()?;
        Some(FixtureMappingLease {
            owner: Arc::clone(self),
            revision: state.revision?,
        })
    }

    /// Replace or withdraw evidence. Exhaustion irrevocably disables issuance.
    /// # Errors
    /// Refuse unavailable custody or checked revision exhaustion.
    pub(in super::super) fn replace(
        &self,
        mapping: Option<FixtureMapping>,
    ) -> Result<(), ProtectedReceiptAdmission> {
        let mut state: MutexGuard<'_, FixtureMappingState> = self
            .state
            .try_lock()
            .map_err(|_| ProtectedReceiptAdmission::MappingWithdrawn)?;
        state.revision = state
            .revision
            .and_then(|revision: NonZeroU64| revision.checked_add(1));
        state.mapping = None;
        if state.revision.is_none() {
            return Err(ProtectedReceiptAdmission::MappingWithdrawn);
        }
        state.mapping = mapping;
        Ok(())
    }
}

/// The original input, bound before acquisition to one issuer and revision.
pub(super) struct FixtureMappingLease {
    /// Retain the exact current issuer through its synchronous receiving decision.
    owner: Arc<FixtureMappingOwner>,
    /// The original revision; fresh issuance permits a genuinely new receipt only.
    revision: NonZeroU64,
}

impl FixtureMappingLease {
    /// Visit this lease's original issuer before entering the per-leg gates.
    /// The lease keeps its original revision even if the issuer replaces it.
    pub(super) fn before_receipt(&self) {
        if let Some(action) = &self.owner.before_receipt {
            action(&self.owner);
        }
    }

    /// Consume the exact history under this issuer's gate and the caller's live gates.
    pub(super) fn receive(
        &self,
        receiving: &mut GuardedReceiving<'_>,
        guards: &ReceivingGuards<'_>,
        history: Arc<ManagedProtectedHistory>,
    ) -> ReceivedOrdinaryReceipt {
        let Ok(state): Result<
            MutexGuard<'_, FixtureMappingState>,
            TryLockError<MutexGuard<'_, FixtureMappingState>>,
        > = self.owner.state.try_lock() else {
            return ReceivedOrdinaryReceipt::with_admission(
                history,
                ProtectedReceiptAdmission::MappingWithdrawn,
            );
        };
        if let Some(probe) = &self.owner.receiving_probe {
            probe();
        }
        let Some(mapping): Option<&FixtureMapping> = state
            .mapping
            .as_ref()
            .filter(|_| state.revision == Some(self.revision))
        else {
            return ReceivedOrdinaryReceipt::with_admission(
                history,
                ProtectedReceiptAdmission::MappingWithdrawn,
            );
        };
        let read: JoinedRead = match receiving.read_original(history) {
            Ok(read) => read,
            Err((history, refusal)) => {
                return ReceivedOrdinaryReceipt::with_admission(history, refusal);
            }
        };
        let admission: ProtectedReceiptAdmission = mapping.evaluate(&read);
        if receiving.history {
            if let (Some(series), Some(probe)) =
                (receiving.series.take(), &self.owner.history_probe)
                && admission == ProtectedReceiptAdmission::FixtureHandoff
            {
                receiving.series = series.visit(
                    &read,
                    receiving.context,
                    guards,
                    mapping,
                    &self.owner,
                    probe,
                );
            }
        } else if let Some(probe) = &self.owner.pair_probe {
            if let Some((first, initial)) = receiving.retained.take() {
                // The second leg still owns Stop, policy and the original mapping
                // revision. A later refusal cannot rewrite either leg's history.
                let decision: ProtectedReceiptAdmission =
                    if admission != ProtectedReceiptAdmission::FixtureHandoff {
                        admission
                    } else if let Err(refusal) = receiving.context.check_current(guards, &first) {
                        refusal
                    } else if !super::joined_reads_ordered(
                        read.history.history().committed_at(),
                        initial,
                        read.observed_at,
                    ) {
                        ProtectedReceiptAdmission::Deadline
                    } else {
                        match JoinedRead::at(first, read.observed_at) {
                            Ok(retained) => mapping.evaluate(&retained),
                            Err((_, refusal)) => refusal,
                        }
                    };
                probe(decision);
            } else if admission == ProtectedReceiptAdmission::FixtureHandoff {
                receiving.retained = Some((Arc::clone(&read.history), read.observed_at));
            }
        }
        read.finish(ReceivingDecision::Complete(admission))
    }
}
