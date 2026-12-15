// SPDX-License-Identifier: GPL-2.0-only
//! Controlled mapping revisions for exercises of the actual joined receiving owner.

use std::num::NonZeroU64;
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use ntp_wire::{NtpTimestamp, RawHeader};
use time_domain::{
    DomainError, EraWindow, LeapAtDayEnd, LeapDateScope, LeapError, LeapInterpretation,
    LeapKnowledge, UtcCoordinateQ32, unfold_ntp,
};

use super::super::datagram::ProtectedHistory;
use super::{
    FixtureLeapWarning, GuardedReceiving, JoinedRead, ManagedProtectedHistory,
    ProtectedReceiptAdmission, ReceivedOrdinaryReceipt, ReceivingDecision, ReceivingGuards,
    peer_timestamp_refusal, source_scale_refusal,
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

/// The actual issuing and withdrawing owner for joined source controls.
pub(in super::super) struct FixtureMappingOwner {
    /// Carries current validity through each receiving transfer.
    state: Mutex<FixtureMappingState>,
    /// Schedule a change before Stop, policy and mapping custody.
    before_receipt: Option<BeforeReceipt>,
    /// Observe custody only after the actual consumer admits the original history.
    receiving_probe: Option<Box<dyn Fn() + Send + Sync>>,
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
        if !receiving.history
            && let Some(probe) = &self.owner.pair_probe
        {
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
