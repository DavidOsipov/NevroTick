// SPDX-License-Identifier: GPL-2.0-only
//! Observe the local admission and whole-catalogue decision separately.
//! Use authenticated replies and actual retained slots. No trial supplies UTC.

mod expiry;

pub(super) use expiry::ExpiredFit;

use std::sync::{Arc, Weak};
use std::time::{Duration, Instant, UNIX_EPOCH};

use crate::{
    ManagedProtectedCatalogueReport, ManagedProtectedReceipt, ManagedProtectedSeriesReport,
    ManagedProtectedTerminal, ProtectedAgreementKind, ProtectedHistoryError,
    ProtectedReceiptAdmission, SourceConfigurationSnapshot, SourcePolicyAuthority,
    SourcePolicyError, SourcePolicySnapshot,
};

use super::super::persistent_source::{await_processing_floor, history_clock};
use super::{
    AGE, Failure, HistoryClock, MISSING_BOTH, MISSING_FIRST, MISSING_MIDDLE, MISSING_RECEIVE,
    MISSING_TRANSMIT, MISSING_WITH_PRECISION, MISSING_WITH_WARNING, OpeningRequest, PassDecision,
    PassEpoch, PassTrial, ProcessAdmission, Transport, UNSUPPORTED_RECEIVE, UNSUPPORTED_TRANSMIT,
    WorkerSlot, assert_coordinate, assert_quorum, check_operator_members, check_same_epoch,
    collect_with_decision, opening_pass, operator_catalogue, pass_epochs,
};

/// Authenticated gaps and independent refusals on selected catalogue positions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MissingStamp {
    First,
    Every,
    Overflow,
    Subnormal,
    Receive,
    Transmit,
    Both,
    OutsideClaim,
    TooLateForClaim,
    LocalDate,
    NeighborDate,
    Warning,
    Precision,
    NoLease,
    AbandonedSuccessor,
    PreviousFit,
    /// First send on a retained chart, with an incomplete third reply.
    At(Instant),
    /// Every position omits the last receive stamp. Script only the first send.
    AcrossCatalogue(Instant),
    /// Set the leading send and expected local disposition independently.
    Retained {
        position: usize,
        send: Instant,
        expected: Result<(), ProtectedReceiptAdmission>,
    },
}

impl MissingStamp {
    /// Select the one affected source on an opening pass.
    pub(super) const fn position(self) -> usize {
        match self {
            Self::Retained { position, .. } => position,
            _ => 0,
        }
    }

    /// Select the missing member of the ordered refresh trial. A
    /// replacement normally targets the third position, while an
    /// expired fit or first-position gap names its own original.
    pub(super) const fn renewal_position(self) -> usize {
        match self {
            Self::First => 0,
            Self::Retained { position, .. } => position,
            _ => 2,
        }
    }

    /// Choose the collection inputs before the jobs run. Each case
    /// independently checks the retained reports and the full decision.
    const fn opening(
        self,
        at: Instant,
        expired: &'static [usize],
        last_valid: Option<usize>,
    ) -> PassTrial {
        PassTrial::Opening {
            at,
            expired,
            last_valid,
            missing: Some(self),
            request: OpeningRequest::Quorum,
        }
    }

    /// Keep unselected peers intact. In an entirely missing pass only the
    /// first position needs a scripted send. Later positions follow it.
    /// # Panics
    /// Require the normal response template at every substituted position.
    pub(super) fn configure_position(self, index: usize, transport: &mut Transport) {
        if index == self.position() {
            self.configure(transport);
        } else if matches!(self, Self::AcrossCatalogue(_)) {
            transport.later_peer = false;
            Self::Receive.configure(transport);
        }
    }

    /// Select complete sealed packets and independent wall inputs before
    /// the ordinary authentication and measurement path reads them.
    /// # Panics
    /// Detect conflicts with other controlled response substitutions.
    pub(super) fn configure(self, transport: &mut Transport) {
        assert!(!transport.later_peer && transport.replies == [None; 3]);
        transport.replies[2] = match self {
            Self::First => {
                transport.replies[0] = Some(MISSING_FIRST);
                None
            }
            Self::Every | Self::Overflow => {
                transport.replies[0] = Some(MISSING_FIRST);
                transport.replies[1] = Some(MISSING_MIDDLE);
                Some(MISSING_RECEIVE)
            }
            Self::Subnormal
            | Self::Receive
            | Self::NoLease
            | Self::AbandonedSuccessor
            | Self::PreviousFit => Some(MISSING_RECEIVE),
            Self::At(leading)
            | Self::AcrossCatalogue(leading)
            | Self::Retained { send: leading, .. } => {
                transport.initial_send = Some(leading);
                Some(MISSING_RECEIVE)
            }
            Self::Transmit => Some(MISSING_TRANSMIT),
            Self::Both => Some(MISSING_BOTH),
            Self::OutsideClaim => Some(UNSUPPORTED_TRANSMIT),
            Self::TooLateForClaim => Some(UNSUPPORTED_RECEIVE),
            Self::LocalDate => {
                transport.fixed_utc[2] = Some(UNIX_EPOCH);
                Some(MISSING_RECEIVE)
            }
            Self::NeighborDate => {
                transport.fixed_utc[1] = Some(UNIX_EPOCH);
                Some(MISSING_RECEIVE)
            }
            Self::Warning => Some(MISSING_WITH_WARNING),
            Self::Precision => Some(MISSING_WITH_PRECISION),
        };
    }

    /// Check the individual decisions before interpreting the grouped
    /// result. Every complete neighbor keeps its original mapping refusal.
    /// # Panics
    /// Reject a different location or number of unavailable timestamps.
    pub(super) fn check_admissions(self, receipts: [&ManagedProtectedReceipt; 3]) {
        use ProtectedReceiptAdmission::{
            MappingUnavailable as Ready, PeerTimestampUnavailable as Gap,
        };
        let expected: [ProtectedReceiptAdmission; 3] = match self {
            Self::First => [Gap, Ready, Ready],
            Self::Every | Self::Overflow => [Gap; 3],
            _ => [Ready, Ready, Gap],
        };
        let serials: [usize; 3] = receipts.map(|receipt: &ManagedProtectedReceipt| {
            receipt
                .original_worker_history()
                .history()
                .receipt()
                .serial()
        });
        assert_eq!(serials, [1, 2, 3]);
        assert_eq!(receipts.map(ManagedProtectedReceipt::admission), expected);
    }
}

/// Halfway between the advertised 16 s and 17 s dispersions, including
/// the common half-delay and local dispersion. Aging is below one ms.
pub(super) const BETWEEN_MEASURED_SECONDS: f64 = f64::from_bits(0x41a1_1111_3a13_1111);

/// Keep q=3 and every job fixed. A valid absence does not explain a bad
/// measurement, even when the two remaining operators could never reach q.
/// # Errors
/// Propagate setup, acquisition or missing retained measurement errors.
/// # Panics
/// Reject a lost receipt, vote, configured threshold or distinct refusal.
fn short_population() -> Result<(), Failure> {
    use super::PassCalculation;
    use crate::ProtectedAgreementKind::{AvailabilityUnknown, InsufficientGroups, Witnessed};
    use crate::ProtectedHistoryError::{Core, MappingWithdrawn};
    use time_core::FixtureConditionedError::{ExcessDistance, Quorum};
    use time_core::FixturePositionRole::OuterSupporter;
    use time_core::QuorumError::InsufficientWorkingGroups;

    const GROUPS: [u64; 3] = [44, 22, 33];
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    opening_pass(
        GROUPS,
        &[],
        None,
        PassDecision::Compare(3),
        (&SLOTS[0], &CLAIMS[0]),
        Ok(([OuterSupporter; 3], 3, 3, 3)),
        (3, Witnessed),
    )?;
    for (index, (decision, cause, status)) in [
        (
            PassDecision::Insufficient(3),
            Quorum(InsufficientWorkingGroups),
            InsufficientGroups,
        ),
        (
            PassDecision::LastBeyondLimit,
            ExcessDistance,
            AvailabilityUnknown,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue(GROUPS)?;
        let clock: Arc<HistoryClock> = history_clock()?;
        let trial: PassTrial = PassTrial::Opening {
            at: Instant::now()
                .checked_add(AGE / 2)
                .ok_or(Failure::Deadline)?,
            expired: &[],
            last_valid: None,
            missing: Some(MissingStamp::Receive),
            request: OpeningRequest::Ranked(PassCalculation::Pulses),
        };
        let pass: ManagedProtectedCatalogueReport = collect_with_decision(
            &authority,
            &positions,
            &clock,
            trial,
            (&SLOTS[index + 1], &CLAIMS[index + 1]),
            decision,
        )?;
        assert_eq!(pass.series()[0].unmeasured_admission(), Some(Ok(())));
        assert!(
            authority
                .history_slot(&positions[0])
                .map_err(Failure::SourcePolicy)?
                .committed()
                .is_none()
        );
        let measured: Vec<PassEpoch> = pass_epochs(&authority, &positions[1..])?;
        assert_eq!(measured.len(), 2);
        for (row, expected) in measured
            .iter()
            .zip([0x41a1_1111_3913_1111, 0x41a1_1111_3b13_1111])
        {
            let [delay, dispersion, skew]: [f64; 3] = row.root_terms.map(f64::from_bits);
            assert_eq!((delay + dispersion).to_bits(), expected);
            assert!(2.0 * skew < 0.001);
        }
        assert_eq!(pass.operator_decision(), Some(Err(Core(cause))));
        assert_quorum(&pass, Some((3, status)));
    }
    opening_pass(
        GROUPS,
        &[],
        None,
        PassDecision::WithdrawMapping(2),
        (&SLOTS[3], &CLAIMS[3]),
        Err(MappingWithdrawn),
        (3, AvailabilityUnknown),
    )
}

/// The dissenting group still counts. The original threshold can separate
/// a three-group witness from a completed disagreement.
/// # Errors
/// Reject a missing decision or membership list.
/// # Panics
/// Check the original ordered positions and fixed majority independently.
fn check_population(
    pass: &ManagedProtectedCatalogueReport,
    positions: &[SourceConfigurationSnapshot],
    q: u8,
    gap: Option<usize>,
) -> Result<(), Failure> {
    use time_core::FixturePositionRole::{self, ComparedOnly, OuterSupporter, Unmeasured};
    let working: u8 = if gap.is_some() { 4 } else { 5 };
    let supporters: u8 = working - 1;
    let (role, kind): (FixturePositionRole, ProtectedAgreementKind) = if q <= supporters {
        (OuterSupporter, ProtectedAgreementKind::Witnessed)
    } else {
        (ComparedOnly, ProtectedAgreementKind::BelowMinimum)
    };
    let mut roles: [FixturePositionRole; 5] = [role, role, role, ComparedOnly, role];
    if let Some(index) = gap {
        assert!(matches!(index, 0 | 2));
        roles[index] = Unmeasured;
    }
    check_operator_members(pass, positions, &roles)?;
    assert_quorum(pass, Some((q, kind)));
    let observation: crate::ProtectedOperatorObservation = pass
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    let comparison: crate::ProtectedHistoryComparison = observation.comparison();
    assert_eq!(comparison.threshold().working(), working);
    assert_eq!(comparison.threshold().required(), q);
    assert_eq!(comparison.maximum_depth(), usize::from(supporters));
    Ok(())
}

/// Exercise authenticated missing stamps on the guarded pass. Every
/// packet still consumes its original request and retirement budget.
/// # Errors
/// Preserve fixture, ownership, comparison and timing setup failures.
/// # Panics
/// Refuse an invented measurement, a late reduction or a hidden dissenter.
pub(in super::super) fn missing_groups() -> Result<(), Failure> {
    use crate::ProtectedAgreementKind::AvailabilityUnknown;
    use crate::ProtectedHistoryError::{Core, MappingWithdrawn};
    use crate::ProtectedOperatorObservation;
    use MissingStamp::{Both, Every, First, Receive, Transmit};
    use PassDecision::{CollectionOnly, Compare, WithdrawMapping};
    use time_core::FixtureConditionedError::Expired;
    static SLOTS: [WorkerSlot; 11] = [const { WorkerSlot::new() }; 11];
    static CLAIMS: [ProcessAdmission; 11] = [const { ProcessAdmission::new() }; 11];
    short_population()?;
    let cases: [(
        MissingStamp,
        PassDecision,
        &'static [usize],
        Option<ProtectedHistoryError>,
    ); 11] = [
        (Receive, CollectionOnly, &[], None),
        (Receive, Compare(3), &[], None),
        (Receive, Compare(4), &[], None),
        (Transmit, Compare(3), &[], None),
        (Transmit, Compare(4), &[], None),
        (Both, Compare(3), &[], None),
        (First, Compare(3), &[], None),
        (Every, Compare(3), &[], None),
        (Receive, WithdrawMapping(0), &[], Some(MappingWithdrawn)),
        (Transmit, PassDecision::Expired, &[], Some(Core(Expired))),
        (Receive, Compare(3), &[0], Some(Core(Expired))),
    ];
    for ((missing, decision, expired, refusal), owners) in
        cases.into_iter().zip(SLOTS.iter().zip(&CLAIMS))
    {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 55, 66])?;
        let common: Arc<HistoryClock> = history_clock()?;
        let at: Instant = Instant::now()
            .checked_add(AGE / 2)
            .ok_or(Failure::Deadline)?;
        let trial: PassTrial = missing.opening(at, expired, expired.is_empty().then_some(0));
        let pass: ManagedProtectedCatalogueReport =
            collect_with_decision(&authority, &positions, &common, trial, owners, decision)?;
        assert!(
            authority
                .history_slot(&positions[0])
                .map_err(Failure::SourcePolicy)?
                .committed()
                .is_none()
        );
        if decision == CollectionOnly {
            assert_eq!(pass.series()[0].unmeasured_admission(), None);
            assert_eq!(pass.operator_decision(), None);
            assert_quorum(&pass, None);
            continue;
        }
        // Projection, threshold and withdrawal may still refuse this pass.
        assert_eq!(pass.series()[0].unmeasured_admission(), Some(Ok(())));
        let outcome: Result<ProtectedOperatorObservation, ProtectedHistoryError> =
            pass.operator_decision().ok_or(Failure::Control)?;
        assert_eq!(outcome.err(), refusal, "{trial:?} {decision:?}");
        if refusal.is_some() {
            assert_quorum(&pass, Some((3, AvailabilityUnknown)));
            continue;
        }
        let observation: ProtectedOperatorObservation = outcome.map_err(|_| Failure::Control)?;
        check_population(
            &pass,
            &positions,
            if decision == Compare(3) { 3 } else { 4 },
            Some(0),
        )?;
        assert_eq!(observation.projected_at(), at);
        assert_eq!(observation.checked_at(), at);
        assert_coordinate(
            observation.earliest_input_cutoff(),
            observation.projection_coordinate(),
        );
    }
    Ok(())
}

/// Require fresh positive absence evidence, even when dropping just the
/// suspect position would have produced three agreeing groups.
/// # Errors
/// Preserve worker and retained-history observation failures.
/// # Panics
/// Detect use of a stale fit or broad acceptance of a second failure.
pub(in super::super) fn missing_refusals() -> Result<(), Failure> {
    use MissingStamp::{
        AbandonedSuccessor, LocalDate, NeighborDate, NoLease, OutsideClaim, Overflow, Precision,
        PreviousFit, Subnormal, TooLateForClaim, Warning,
    };
    static SEED: WorkerSlot = WorkerSlot::new();
    static START: ProcessAdmission = ProcessAdmission::new();
    static SLOTS: [WorkerSlot; 11] = [const { WorkerSlot::new() }; 11];
    static CLAIMS: [ProcessAdmission; 11] = [const { ProcessAdmission::new() }; 11];
    use ProtectedReceiptAdmission::{
        HistoryCalendar, HistoryNumerics, HistoryPresent, MappingUnavailable,
    };
    let cases: [(MissingStamp, Result<(), ProtectedReceiptAdmission>); 11] = [
        (OutsideClaim, Err(HistoryCalendar)),
        (TooLateForClaim, Err(HistoryCalendar)),
        (Warning, Err(HistoryCalendar)),
        (Precision, Err(HistoryNumerics)),
        (LocalDate, Err(HistoryNumerics)),
        (NeighborDate, Err(HistoryNumerics)),
        (Overflow, Err(HistoryNumerics)),
        // Only the supplier observed why the subnormal declaration failed.
        (Subnormal, Err(MappingUnavailable)),
        (NoLease, Err(MappingUnavailable)),
        // The empty slot changes only after the job sealed its originals.
        (AbandonedSuccessor, Ok(())),
        (PreviousFit, Err(HistoryPresent)),
    ];
    for ((missing, local), owners) in cases.into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 55, 66])?;
        let common: Arc<HistoryClock> = history_clock()?;
        let prior: Option<Vec<PassEpoch>> = if missing == PreviousFit {
            let seed: ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &common,
                PassTrial::Complete,
                (&SEED, &START),
                PassDecision::Compare(3),
            )?;
            assert_quorum(&seed, Some((3, ProtectedAgreementKind::Witnessed)));
            Some(pass_epochs(&authority, &positions)?)
        } else {
            None
        };
        let at: Instant = Instant::now()
            .checked_add(AGE / 2)
            .ok_or(Failure::Deadline)?;
        let trial: PassTrial = missing.opening(at, &[], None);
        let pass: ManagedProtectedCatalogueReport = collect_with_decision(
            &authority,
            &positions,
            &common,
            trial,
            owners,
            PassDecision::Compare(3),
        )?;
        assert_eq!(
            pass.series()[0].unmeasured_admission(),
            Some(local),
            "{missing:?}"
        );
        assert_quorum(
            &pass,
            Some((3, ProtectedAgreementKind::AvailabilityUnknown)),
        );
        assert_eq!(
            pass.operator_decision(),
            Some(Err(ProtectedHistoryError::Policy(SourcePolicyError::Stale))),
            "{missing:?}"
        );
        if let Some(before) = prior {
            let after: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
            assert!(Weak::ptr_eq(&before[0].terminal, &after[0].terminal));
            assert!(
                before[0].timing == after[0].timing
                    && before[0].published == after[0].published
                    && before[0].rows == after[0].rows
            );
        } else {
            assert!(
                authority
                    .history_slot(&positions[0])
                    .map_err(Failure::SourcePolicy)?
                    .committed()
                    .is_none()
            );
        }
    }
    Ok(())
}

/// Keep both independent send records charged even if none of the new
/// observations can supply a measurement.
/// # Errors
/// Preserve a missing terminal or an unrepresentable send floor.
/// # Panics
/// Require exactly three charges and the actual terminal reservation.
fn check_charges(
    member: &ManagedProtectedSeriesReport,
    before: &SourcePolicySnapshot,
    after: &SourcePolicySnapshot,
) -> Result<(), Failure> {
    let ManagedProtectedTerminal::Ordinary(last) = member.terminal() else {
        return Err(Failure::Control);
    };
    super::delay::check_debit(last, before, after, 3)
}

/// Bring the worker close enough to the test cutoff for the scripted
/// first capture to span it. The original receipt checks prove the span.
/// # Errors
/// Reject an unrepresentable instant or a wait beyond the fixture budget.
fn approach_cutoff(through: Instant) -> Result<(), Failure> {
    await_processing_floor(
        through
            .checked_sub(Duration::from_millis(200))
            .ok_or(Failure::Deadline)?,
    )
}

/// Use the original admission and declared acceptance age, independently
/// of the history under test. The job and mapping end later than this limit.
/// # Errors
/// Reject missing controlled inputs and unrepresentable instants.
/// # Panics
/// Both earlier receipts must expire before the boundary under test.
fn last_valid(series: &ManagedProtectedSeriesReport) -> Result<Instant, Failure> {
    let ManagedProtectedTerminal::Ordinary(last) = series.terminal() else {
        return Err(Failure::Control);
    };
    let end = |receipt: &ManagedProtectedReceipt| -> Result<Instant, Failure> {
        receipt
            .original_worker_history()
            .history()
            .receipt()
            .accepted_at()
            .checked_add(AGE)
            .ok_or(Failure::Deadline)
    };
    let through: Instant = end(last)?;
    let before: Instant = through
        .checked_sub(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    assert!(end(series.first().ok_or(Failure::Control)?)? < before);
    assert!(end(series.middle().ok_or(Failure::Control)?)? < before);
    Ok(through)
}

/// Read the old terminal acceptance independently of the stored cutoff.
/// # Errors
/// Preserve missing receipts or an unrepresentable end.
/// # Panics
/// Require a real partial-expiry window before the final inclusive end.
fn last_cutoff(
    member: &ManagedProtectedSeriesReport,
    epoch: &PassEpoch,
    authority: &SourcePolicyAuthority,
) -> Result<Instant, Failure> {
    let through: Instant = last_valid(member)?;
    let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
        .history_slot(member.configuration())
        .map_err(Failure::SourcePolicy)?;
    let end: time_domain::MonotonicNs = slot
        .comparison_time(through)
        .map_err(|_| Failure::Deadline)?;
    assert_coordinate(epoch.timing[2].1, end);
    for (_, cutoff) in &epoch.timing[..2] {
        assert!(
            cutoff
                .nanoseconds()
                .checked_add(1)
                .is_some_and(|at: u64| at < end.nanoseconds())
        );
    }
    Ok(through)
}

/// Observe the actual send bracket, original local result, processing
/// floor and spent invocation while the committed owner remains unchanged.
/// # Errors
/// Reject a missing receipt, slot or misplaced trial.
/// # Panics
/// The first send must straddle or follow the old cutoff as scripted.
fn check_attempt(
    authority: &SourcePolicyAuthority,
    gap: &ManagedProtectedCatalogueReport,
    stamp: MissingStamp,
    through: Instant,
) -> Result<(), Failure> {
    let MissingStamp::Retained {
        position,
        send,
        expected,
    } = stamp
    else {
        return Err(Failure::Control);
    };
    let member: &ManagedProtectedSeriesReport = &gap.series()[position];
    let first: &ManagedProtectedReceipt = member.first().ok_or(Failure::Control)?;
    assert_eq!(first.application_clock_captures()[0].monotonic(), send);
    assert!(first.application_clock_captures()[0].monotonic_after() > through);
    assert_eq!(member.unmeasured_admission(), Some(expected));
    let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
        .history_slot(member.configuration())
        .map_err(Failure::SourcePolicy)?;
    assert!(slot.floor().is_some_and(|time: Instant| time > through));
    assert_eq!(slot.next_invocation(), std::num::NonZeroU64::new(3));
    Ok(())
}

/// Age a real committed triplet, acquire a missing terminal stamp, then
/// require one measured return without rewriting either earlier report.
/// # Errors
/// Preserve setup, acquisition, original decision and readback failures.
/// # Panics
/// Neither projection time nor the trailing send can excuse a live donor.
#[test]
fn history_worker_excludes_missing_stamp_only_after_last_cutoff() -> Result<(), Failure> {
    use PassDecision::{Compare, WithdrawMapping};
    use ProtectedReceiptAdmission::{ForeignMapping, HistoryPresent};
    use std::cmp::Ordering::{Equal, Greater, Less};
    static SLOTS: [[WorkerSlot; 3]; 6] = [const { [const { WorkerSlot::new() }; 3] }; 6];
    static CLAIMS: [[ProcessAdmission; 3]; 6] =
        [const { [const { ProcessAdmission::new() }; 3] }; 6];
    let tick: Duration = Duration::from_nanos(1);
    for ((position, edge, foreign, decision, expected), (slots, claims)) in [
        (0, Less, false, Compare(3), Err(HistoryPresent)),
        (0, Equal, false, Compare(3), Err(HistoryPresent)),
        (0, Greater, false, Compare(3), Ok(())),
        (2, Greater, false, Compare(3), Ok(())),
        (0, Greater, true, Compare(3), Err(ForeignMapping)),
        (0, Greater, false, WithdrawMapping(0), Ok(())),
    ]
    .into_iter()
    .zip(SLOTS.iter().zip(&CLAIMS))
    {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 55, 66])?;
        let clock: Arc<HistoryClock> = history_clock()?;
        let collect = |pass: usize,
                       common: &Arc<HistoryClock>,
                       trial: PassTrial,
                       action: PassDecision|
         -> Result<ManagedProtectedCatalogueReport, Failure> {
            let owners: (&'static WorkerSlot, &'static ProcessAdmission) =
                (&slots[pass], &claims[pass]);
            collect_with_decision(&authority, &positions, common, trial, owners, action)
        };
        let initial: ManagedProtectedCatalogueReport =
            collect(0, &clock, PassTrial::Complete, Compare(3))?;
        check_population(&initial, &positions, 3, None)?;
        let prior: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
        let through: Instant =
            last_cutoff(&initial.series()[position], &prior[position], &authority)?;
        let send: Instant = match edge {
            Less => through.checked_sub(tick).ok_or(Failure::Deadline)?,
            Equal => through,
            Greater => through.checked_add(tick).ok_or(Failure::Deadline)?,
        };
        let at: Instant = through.checked_add(AGE / 3).ok_or(Failure::Deadline)?;
        let stamp: MissingStamp = MissingStamp::Retained {
            position,
            send,
            expected,
        };
        let source: crate::SourceHandle =
            authority.source(position).map_err(Failure::SourcePolicy)?;
        let peer: std::net::SocketAddr = initial.series()[position]
            .first()
            .ok_or(Failure::Control)?
            .peer_endpoint();
        let charges = || -> Result<SourcePolicySnapshot, Failure> {
            source.policy_snapshot(peer).map_err(Failure::SourcePolicy)
        };
        let before: SourcePolicySnapshot = charges()?;
        let other: Option<Arc<HistoryClock>> = foreign.then(history_clock).transpose()?;
        let current: &Arc<HistoryClock> = other.as_ref().unwrap_or(&clock);
        approach_cutoff(through)?;
        let gap: ManagedProtectedCatalogueReport =
            collect(1, current, stamp.opening(at, &[], None), decision)?;
        check_attempt(&authority, &gap, stamp, through)?;
        let paid: SourcePolicySnapshot = charges()?;
        check_charges(&gap.series()[position], &before, &paid)?;
        let retained: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
        check_same_epoch(&prior[position], &retained[position]);
        if expected.is_err() || decision == WithdrawMapping(position) {
            let cause: ProtectedHistoryError = if expected.is_err() {
                ProtectedHistoryError::Policy(SourcePolicyError::Stale)
            } else {
                ProtectedHistoryError::MappingWithdrawn
            };
            assert_eq!(gap.operator_decision(), Some(Err(cause)));
            assert_quorum(&gap, Some((3, ProtectedAgreementKind::AvailabilityUnknown)));
            continue;
        }
        check_population(&gap, &positions, 3, Some(position))?;
        await_processing_floor(at)?;
        let fresh: ManagedProtectedCatalogueReport =
            collect(2, &clock, PassTrial::Complete, Compare(3))?;
        check_charges(&fresh.series()[position], &paid, &charges()?)?;
        check_population(&fresh, &positions, 3, None)?;
        let after: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
        super::check_epoch_prefix(&retained, &after, positions.len());
        assert_eq!(
            after[position].association.get(),
            prior[position].association.get() + 2
        );
        check_population(&gap, &positions, 3, Some(position))?;
        check_population(&initial, &positions, 3, None)?;
    }
    Ok(())
}
