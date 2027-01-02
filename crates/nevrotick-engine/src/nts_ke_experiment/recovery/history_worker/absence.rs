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

use super::super::persistent_source::{await_processing_floor, history_clock, uncovered_clock};
use super::{
    AGE, Failure, HistoryClock, MISSING_BOTH, MISSING_FIRST, MISSING_MIDDLE, MISSING_RECEIVE,
    MISSING_TRANSMIT, MISSING_WITH_PRECISION, MISSING_WITH_WARNING, OpeningRequest, PassDecision,
    PassEpoch, PassTrial, ProcessAdmission, Transport, UNSUPPORTED_RECEIVE, UNSUPPORTED_TRANSMIT,
    WorkerSlot, assert_coordinate, assert_quorum, check_operator_members, check_same_epoch,
    collect_with_decision, opening_pass, operator_catalogue, pass_epochs,
};

/// Public LI neighbor of the original 140-byte packet. The independent
/// cryptography 41.0.7 AESSIV fixture reproduced the exact original first.
/// # Panics
/// A changed template size fails constant evaluation.
const fn warning(packet: &[u8], first: u8, seal: &[u8; 32]) -> [u8; 140] {
    let mut reply: [u8; 140] = [0; 140];
    reply.copy_from_slice(packet);
    reply[0] = first;
    reply.split_at_mut(108).1.copy_from_slice(seal);
    reply
}

/// LI=1 for the original second packet on 11 May 2063.
const ANNOUNCE: [u8; 140] = warning(super::fixtures::WRONG_UID, 0x64,
    b"\x80\xe7\x9b\x6a\x7b\x56\x3a\xd0\xa0\xcf\x12\xa5\x4d\x64\x90\xbc\x5c\xc3\x54\x79\xb1\xa7\xc2\x0e\xdd\x9f\x96\x95\x69\xb8\xad\x4e");
/// LI=2 for the same independent claim day on the terminal reply.
const DELETE: [u8; 140] = warning(super::NEWEST_QUALITY_REPLY, 0xa4,
    b"\xa9\x19\xaf\x91\x95\xf8\xb3\x3f\x32\x51\x95\x22\x8f\xf9\x69\x01\x3d\x79\x74\xb2\xc1\x3f\xc9\xeb\x00\x31\x65\x88\xa4\x13\x6b\xa8");

/// Authenticated gaps and independent refusals on selected catalogue positions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum GapCase {
    LeapMiddle,
    LeapLast,
    LeapBoth,
    LeapAll,
    /// A live retained fit precedes this contradiction. The caller names
    /// the expected binding independently of the comparison result.
    LeapLive {
        expected: Result<(), ProtectedReceiptAdmission>,
    },
    /// The selected operator contradicts the calendar on its second job only.
    LeapRenewal(usize),
    LeapMixed,
    AmbiguousWarning,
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

impl GapCase {
    /// Use the independently selected mid-month transmit day only for
    /// positions receiving the conflict fixtures. Keep the complete exchange.
    pub(super) const fn narrow_claim(self, index: usize) -> bool {
        matches!(self, Self::LeapAll)
            || matches!(self, Self::LeapRenewal(position) if position == index)
            || (index == 0
                && matches!(
                    self,
                    Self::LeapMiddle
                        | Self::LeapLast
                        | Self::LeapBoth
                        | Self::LeapLive { .. }
                        | Self::LeapMixed
                ))
    }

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
            Self::Retained { position, .. } | Self::LeapRenewal(position) => position,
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
        if self == Self::LeapAll {
            transport.later_peer = false;
            self.configure(transport);
        } else if index == self.position() {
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
            Self::LeapMiddle | Self::LeapBoth => {
                transport.replies[1] = Some(&ANNOUNCE);
                (self == Self::LeapBoth).then_some(DELETE.as_slice())
            }
            Self::LeapLast
            | Self::LeapLive { .. }
            | Self::LeapAll
            | Self::LeapRenewal(_)
            | Self::AmbiguousWarning => Some(&DELETE),
            Self::LeapMixed => {
                transport.replies[0] = Some(MISSING_FIRST);
                Some(&DELETE)
            }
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
            Self::First | Self::LeapMixed => [Gap, Ready, Ready],
            Self::LeapMiddle | Self::LeapBoth => {
                [ProtectedReceiptAdmission::HistoryLeapConflict { contributor: 1 }; 3]
            }
            Self::LeapLast | Self::LeapAll | Self::LeapLive { .. } | Self::LeapRenewal(_) => {
                [ProtectedReceiptAdmission::HistoryLeapConflict { contributor: 2 }; 3]
            }
            Self::AmbiguousWarning => [ProtectedReceiptAdmission::HistoryCalendar; 3],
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
        assert!(
            receipts
                .iter()
                .all(|r: &&ManagedProtectedReceipt| r.leap_assessment().is_none())
        );
        let indicators: [u8; 3] = match self {
            Self::LeapMiddle => [0, 1, 0],
            Self::LeapBoth => [0, 1, 2],
            Self::LeapLast
            | Self::LeapLive { .. }
            | Self::LeapRenewal(_)
            | Self::LeapAll
            | Self::AmbiguousWarning
            | Self::LeapMixed => [0, 0, 2],
            _ => return,
        };
        assert_eq!(
            receipts.map(ManagedProtectedReceipt::leap_indicator),
            indicators
        );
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
            missing: Some(GapCase::Receive),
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
pub(super) fn check_population(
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

/// Keep both age limits and the original mapping beyond the caller's window.
/// # Errors
/// Preserve declaration, issuer and calendar setup failures.
fn long_leases(
    positions: &[SourceConfigurationSnapshot],
    clock: &Arc<HistoryClock>,
    start: Instant,
) -> Result<Vec<Option<super::HistoryMappingLease>>, Failure> {
    use super::super::persistent_source::mapping_for_claims;
    use super::{
        HistoryMapping, HistoryMappingLease, HistoryMappingOwner, MappingBounds, series_lease,
    };
    let lifetime: Duration = Duration::from_secs(120);
    let until: Instant = start.checked_add(lifetime).ok_or(Failure::Deadline)?;
    positions
        .iter()
        .map(|position: &SourceConfigurationSnapshot| -> Result<Option<HistoryMappingLease>, Failure> {
            let evidence: HistoryMapping = mapping_for_claims(
                MappingBounds::new(position.clone(), start..until, Duration::ZERO, Duration::from_nanos(1), lifetime),
                Arc::clone(clock),
                lifetime,
                [super::FIRST_TRANSMIT, 0x5566_7788_99aa_bbcc],
            )?;
            series_lease(evidence, 23, |_: &HistoryMappingOwner| -> () {}).map(Some)
        })
        .collect()
}

/// Compare the saved result with the first worker's time on the original
/// chart. Require every measured input to survive even the later close.
/// # Errors
/// Preserve unavailable history and unrepresentable chart coordinates.
/// # Panics
/// A quorum cannot excuse late evidence from a nonvoting position.
fn check_exchange_close(
    authority: &SourcePolicyAuthority,
    positions: &[SourceConfigurationSnapshot],
    current: &[PassEpoch],
    pass: &ManagedProtectedCatalogueReport,
    project: Instant,
    end: Instant,
    closing: Instant,
) -> Result<(), Failure> {
    let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
        .history_slot(&positions[0])
        .map_err(Failure::SourcePolicy)?;
    assert_eq!(slot.next_invocation(), std::num::NonZeroU64::new(3));
    let expiry: time_domain::MonotonicNs =
        slot.comparison_time(end).map_err(|_| Failure::Deadline)?;
    for epoch in &current[1..] {
        assert!(epoch.timing.iter().all(
            |&(_, valid): &(time_domain::MonotonicNs, time_domain::MonotonicNs)| -> bool {
                valid > expiry
            }
        ));
    }
    if closing == end {
        assert_eq!(
            pass.operator_decision(),
            Some(Err(ProtectedHistoryError::Core(
                time_core::FixtureConditionedError::Expired
            )))
        );
        assert_quorum(pass, Some((3, ProtectedAgreementKind::AvailabilityUnknown)));
        assert!(pass.operator_members().is_none());
    } else {
        check_population(pass, positions, 3, Some(0))?;
        let observation: crate::ProtectedOperatorObservation = pass
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        assert_eq!(observation.projected_at(), project);
        assert_eq!(observation.checked_at(), closing);
        assert_coordinate(
            observation.earliest_input_cutoff(),
            slot.comparison_time(project)
                .map_err(|_| Failure::Deadline)?,
        );
    }
    Ok(())
}

/// Let only the absent position reach its own exchange end. All five
/// mappings, receipt ages and the caller still permit the closing read.
/// # Errors
/// Preserve missing history, policy, setup and projection failures.
/// # Panics
/// Refuse an extended absence, a lost neighbor or a rolled-back debit.
fn exchange_boundary(
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    late: bool,
) -> Result<(), Failure> {
    use super::{HistoryMappingLease, HistoryMappingOwner, PassProbe, check_pass_jobs};
    use crate::nts_ke_experiment::managed_preview::CatalogueRead::{self, Closing, Projection};
    // Each collection owns its provider. Only the same owner can reissue a retired slot.
    static SEED_SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static SEED_ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33, 55, 66])?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let warm: ManagedProtectedCatalogueReport = collect_with_decision(
        &authority,
        &positions,
        &clock,
        PassTrial::Complete,
        (
            &SEED_SLOTS[usize::from(late)],
            &SEED_ADMISSIONS[usize::from(late)],
        ),
        PassDecision::CollectionOnly,
    )?;
    let previous: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
    let first: &ManagedProtectedSeriesReport = &warm.series()[0];
    let peer: std::net::SocketAddr = first.first().ok_or(Failure::Control)?.peer_endpoint();
    let source: crate::SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
    let before: SourcePolicySnapshot = source
        .policy_snapshot(peer)
        .map_err(Failure::SourcePolicy)?;
    let tick: Duration = Duration::from_nanos(1);
    let through: Instant = last_cutoff(first, &previous[0], &authority)?;
    await_processing_floor(through.checked_add(tick).ok_or(Failure::Deadline)?)?;
    let start: Instant = Instant::now();
    let caller: Instant = start
        .checked_add(Duration::from_secs(90))
        .ok_or(Failure::Deadline)?;
    let leases: Vec<Option<HistoryMappingLease>> = long_leases(&positions, &clock, start)?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = leases
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect();
    let trial: PassTrial = GapCase::Receive.opening(caller, &[], None);
    let mut probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &issuers,
        trial,
        PassDecision::Compare(3),
        caller,
    );
    // The catalogue samples its chart after this setup. The caller is an
    // invalid sentinel until the first preparation supplies the real start.
    let origin: std::cell::Cell<Instant> = std::cell::Cell::new(caller);
    probe.first_origin = Some(&origin);
    let readings = || -> (Instant, Instant, Instant) {
        let end: Instant = origin
            .get()
            .checked_add(Duration::from_secs(60))
            .unwrap_or(caller);
        let project: Instant = end.checked_sub(tick).unwrap_or(caller);
        assert!(project < end && end < caller);
        (project, end, if late { end } else { project })
    };
    let mut reads: Vec<CatalogueRead> = Vec::new();
    let (pair, sent): (crate::ManagedProtectedCataloguePairReport, usize) = probe.run(
        owners,
        None,
        leases,
        None,
        &mut |edge: CatalogueRead| -> Instant {
            reads.push(edge);
            let (project, _, closing): (Instant, Instant, Instant) = readings();
            match edge {
                Projection => project,
                Closing => closing,
                _ => Instant::now(),
            }
        },
        &mut |estimate: Option<&time_core::FixtureConditionedCombination>,
              support: Option<&time_core::FixtureOperatorSupport>|
         -> () {
            assert!(estimate.is_none() && support.is_none());
        },
    )?;
    assert_eq!(reads, [Projection, Closing]);
    let (project, end, closing): (Instant, Instant, Instant) = readings();
    assert!(pair.second().is_none());
    let pass: &ManagedProtectedCatalogueReport = pair.first();
    check_pass_jobs(pass, &positions, trial, sent, None, None)?;
    assert_eq!(pass.series()[0].unmeasured_admission(), Some(Ok(())));
    let after: SourcePolicySnapshot = source
        .policy_snapshot(peer)
        .map_err(Failure::SourcePolicy)?;
    check_charges(&pass.series()[0], &before, &after)?;
    let current: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
    check_same_epoch(&previous[0], &current[0]);
    super::check_epoch_prefix(&previous[1..], &current[1..], 4);
    check_exchange_close(
        &authority, &positions, &current, pass, project, end, closing,
    )
}

/// Retain all declared operators and the independent minimum around a
/// contradictory observation. A second fault cannot create a checked gap.
/// # Errors
/// Preserve worker, policy, clock and history inspection failures.
/// # Panics
/// Detect a vote, lost supporter, changed minimum or admission on withdrawal.
#[test]
fn history_worker_preserves_quorum_on_leap_conflict() -> Result<(), Failure> {
    use crate::ProtectedAgreementKind::AvailabilityUnknown;
    use crate::ProtectedHistoryError::{MappingWithdrawn, Policy};
    use GapCase::{AmbiguousWarning, LeapAll, LeapBoth, LeapLast, LeapMiddle, LeapMixed};
    use PassDecision::{CollectionOnly, Compare, WithdrawMapping};
    static SLOTS: [WorkerSlot; 8] = [const { WorkerSlot::new() }; 8];
    static CLAIMS: [ProcessAdmission; 8] = [const { ProcessAdmission::new() }; 8];
    for ((gap, decision), owners) in [
        (AmbiguousWarning, Compare(3)),
        (LeapMixed, Compare(3)),
        (LeapLast, CollectionOnly),
        (LeapMiddle, Compare(3)),
        (LeapLast, Compare(4)),
        (LeapBoth, Compare(3)),
        (LeapLast, WithdrawMapping(0)),
        (LeapAll, Compare(3)),
    ]
    .into_iter()
    .zip(SLOTS.iter().zip(&CLAIMS))
    {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 55, 66])?;
        let clock: Arc<HistoryClock> = history_clock()?;
        let at: Instant = Instant::now()
            .checked_add(AGE / 2)
            .ok_or(Failure::Deadline)?;
        let pass: ManagedProtectedCatalogueReport = collect_with_decision(
            &authority,
            &positions,
            &clock,
            gap.opening(at, &[], Some(0)),
            owners,
            decision,
        )?;
        for (index, series) in pass.series().iter().enumerate() {
            let committed: bool = index != 0 && gap != LeapAll;
            assert_eq!(series.evidence().is_some(), committed);
            assert_eq!(
                authority
                    .history_slot(&positions[index])
                    .map_err(Failure::SourcePolicy)?
                    .committed()
                    .is_some(),
                committed
            );
            let expected: Option<Result<(), ProtectedReceiptAdmission>> =
                if committed || gap == AmbiguousWarning || decision == CollectionOnly {
                    None
                } else if gap == LeapMixed {
                    Some(Err(ProtectedReceiptAdmission::HistoryLeapConflict {
                        contributor: 2,
                    }))
                } else {
                    Some(Ok(()))
                };
            assert_eq!(series.unmeasured_admission(), expected, "{gap:?} {index}");
        }
        if decision == CollectionOnly {
            assert_eq!(pass.operator_decision(), None);
            assert_quorum(&pass, None);
        } else if matches!(gap, AmbiguousWarning | LeapMixed | LeapAll) {
            assert_eq!(
                pass.operator_decision(),
                Some(Err(Policy(SourcePolicyError::Stale)))
            );
            assert_quorum(&pass, Some((3, AvailabilityUnknown)));
        } else if decision == WithdrawMapping(0) {
            assert_eq!(pass.operator_decision(), Some(Err(MappingWithdrawn)));
            assert_quorum(&pass, Some((3, AvailabilityUnknown)));
        } else {
            check_population(
                &pass,
                &positions,
                if decision == Compare(4) { 4 } else { 3 },
                Some(0),
            )?;
            let observed: crate::ProtectedOperatorObservation = pass
                .operator_decision()
                .and_then(Result::ok)
                .ok_or(Failure::Control)?;
            assert_eq!(observed.comparison().calendar_revision(), 1);
            assert_eq!(
                observed.comparison().exchange_events(),
                time_domain::LeapEventKnowledge::NoEvents
            );
            assert_eq!(
                observed.comparison().exchange_offset(),
                time_domain::LeapOffsetKnowledge::Known(10)
            );
            assert_coordinate(
                observed.earliest_input_cutoff(),
                observed.projection_coordinate(),
            );
        }
    }
    check_leap_shortage()
}

/// Keep the original minimum of three when a known conflict leaves two voters.
/// # Errors
/// Preserve policy, job and catalogue setup failures.
/// # Panics
/// Reject a lowered minimum or confusion with an unavailable comparison.
fn check_leap_shortage() -> Result<(), Failure> {
    use crate::ProtectedAgreementKind::InsufficientGroups;
    use crate::ProtectedHistoryError::Core;
    use time_core::{FixtureConditionedError::Quorum, QuorumError::InsufficientWorkingGroups};
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33])?;
    let pass: ManagedProtectedCatalogueReport = collect_with_decision(
        &authority,
        &positions,
        &history_clock()?,
        GapCase::LeapLast.opening(
            Instant::now()
                .checked_add(AGE / 2)
                .ok_or(Failure::Deadline)?,
            &[],
            None,
        ),
        (&SLOT, &CLAIM),
        PassDecision::Insufficient(3),
    )?;
    assert_eq!(pass.series()[0].unmeasured_admission(), Some(Ok(())));
    assert_eq!(
        pass.operator_decision(),
        Some(Err(Core(Quorum(InsufficientWorkingGroups))))
    );
    assert_quorum(&pass, Some((3, InsufficientGroups)));
    Ok(())
}

/// Retire a measured pass and keep its historical report and each original epoch.
/// # Errors
/// Preserve missing histories, clock refusals or a failed processing wait.
/// # Panics
/// A replay cannot extend the cutoff. Neither comparison can reuse the old chart.
fn retire_measured_pass(
    authority: &SourcePolicyAuthority,
    positions: &[SourceConfigurationSnapshot],
    first: &ManagedProtectedCatalogueReport,
    prior: &Arc<HistoryClock>,
    recorded: &[PassEpoch],
) -> Result<Arc<HistoryClock>, Failure> {
    use super::super::persistent_source::after_event;
    use crate::ProtectedHistoryError::MappingWithdrawn;
    let original: crate::ProtectedOperatorObservation = first
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    let horizon: time_domain::MonotonicDurationNs = PassDecision::Compare(3)
        .request(PassTrial::Complete)?
        .ok_or(Failure::Control)?
        .horizon;
    let quorum: time_core::ConfiguredQuorum =
        time_core::ConfiguredQuorum::new(3).map_err(|_| Failure::Control)?;
    let compare = || -> Result<crate::ProtectedHistoryComparison, ProtectedHistoryError> {
        first.compare_operators_at(authority, original.projected_at(), horizon, quorum)
    };
    assert_eq!(compare(), Ok(original.comparison()));
    let through: Instant = original.checked_at();
    let next: Arc<HistoryClock> =
        after_event(authority, prior, through, 24).map_err(|_| Failure::Control)?;
    let later: Instant = through.checked_add(AGE).ok_or(Failure::Deadline)?;
    assert_eq!(
        after_event(authority, &next, later, 25).err(),
        Some(ProtectedReceiptAdmission::HistoryCalendar),
    );
    assert_eq!(compare(), Err(MappingWithdrawn));
    assert_eq!(
        authority.compare_protected_history(original.projected_at(), horizon, quorum),
        Err(MappingWithdrawn)
    );
    assert_eq!(first.operator_decision(), Some(Ok(original)));
    for (old, retained) in recorded
        .iter()
        .zip(pass_epochs(authority, positions)?.iter())
    {
        check_same_epoch(old, retained);
    }
    await_processing_floor(through)?;
    Ok(next)
}

/// Reuse the original five declared operators, never a pre-event vote.
/// # Errors
/// Propagate clock, policy and actual acquisition failures.
/// # Panics
/// Reject a stale projection, lower quorum, changed cutoff or unearned supporter.
#[test]
fn history_worker_reacquires_after_calendar_guard() -> Result<(), Failure> {
    use crate::ProtectedHistoryError::Core;
    use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter};
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static CLAIMS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33, 55, 66])?;
    let prior: Arc<HistoryClock> = history_clock()?;
    let first: ManagedProtectedCatalogueReport = collect_with_decision(
        &authority,
        &positions,
        &prior,
        PassTrial::Complete,
        (&SLOTS[0], &CLAIMS[0]),
        PassDecision::Compare(3),
    )?;
    check_population(&first, &positions, 3, None)?;
    let recorded: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
    let next: Arc<HistoryClock> =
        retire_measured_pass(&authority, &positions, &first, &prior, &recorded)?;
    let at: Instant = Instant::now()
        .checked_add(AGE / 2)
        .ok_or(Failure::Deadline)?;
    let short: ManagedProtectedCatalogueReport = super::collect_on_revision(
        &authority,
        &positions,
        &next,
        24,
        PassTrial::Opening {
            at,
            expired: &[0, 2, 3],
            last_valid: None,
            missing: None,
            request: OpeningRequest::Quorum,
        },
        (&SLOTS[1], &CLAIMS[1]),
        PassDecision::Insufficient(3),
    )?;
    assert_eq!(short.series().len(), 5);
    assert_eq!(
        short.operator_decision(),
        Some(Err(Core(time_core::FixtureConditionedError::Quorum(
            time_core::QuorumError::InsufficientWorkingGroups
        ))))
    );
    assert_quorum(
        &short,
        Some((3, ProtectedAgreementKind::InsufficientGroups)),
    );
    await_processing_floor(at)?;
    let fresh: ManagedProtectedCatalogueReport = super::collect_on_revision(
        &authority,
        &positions,
        &next,
        24,
        PassTrial::Split,
        (&SLOTS[2], &CLAIMS[2]),
        PassDecision::Compare(3),
    )?;
    assert_quorum(&fresh, Some((3, ProtectedAgreementKind::Witnessed)));
    check_operator_members(
        &fresh,
        &positions,
        &[
            OuterSupporter,
            OuterSupporter,
            ComparedOnly,
            ComparedOnly,
            OuterSupporter,
        ],
    )?;
    let result: crate::ProtectedHistoryComparison = fresh
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?
        .comparison();
    assert_eq!(
        (
            result.threshold().working(),
            result.threshold().required(),
            result.maximum_depth()
        ),
        (5, 3, 3)
    );
    for (old, current) in recorded
        .iter()
        .zip(pass_epochs(&authority, &positions)?.iter())
    {
        assert_eq!((old.association.get(), current.association.get()), (1, 3));
        assert!(old.published < current.published);
    }
    Ok(())
}

/// Restore all original positions from a partial or wholly conflicting pass.
/// # Errors
/// Preserve original acquisition and chart failures.
/// # Panics
/// The same authority must admit the next complete set without a reset.
#[test]
fn history_worker_restores_calendar_after_conflict() -> Result<(), Failure> {
    use time_domain::{LeapEventKnowledge, LeapOffsetKnowledge, MonotonicDurationNs, MonotonicNs};
    static SLOTS: [[WorkerSlot; 2]; 2] = [const { [const { WorkerSlot::new() }; 2] }; 2];
    static CLAIMS: [[ProcessAdmission; 2]; 2] =
        [const { [const { ProcessAdmission::new() }; 2] }; 2];
    let check = |value: crate::ProtectedHistoryComparison| {
        assert_eq!(value.calendar_revision(), 2);
        assert_eq!(value.exchange_events(), LeapEventKnowledge::Unknown);
        assert_eq!(value.exchange_offset(), LeapOffsetKnowledge::Unknown);
    };
    for (index, gap) in [GapCase::LeapMiddle, GapCase::LeapAll]
        .into_iter()
        .enumerate()
    {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 55, 66])?;
        let clock: Arc<HistoryClock> = uncovered_clock()?;
        let run = |slot: usize, trial: PassTrial| {
            collect_with_decision(
                &authority,
                &positions,
                &clock,
                trial,
                (&SLOTS[index][slot], &CLAIMS[index][slot]),
                PassDecision::Compare(3),
            )
        };
        let at: Instant = Instant::now()
            .checked_add(AGE / 2)
            .ok_or(Failure::Deadline)?;
        let pass: ManagedProtectedCatalogueReport = run(0, gap.opening(at, &[], None))?;
        let initial: Option<Result<crate::ProtectedOperatorObservation, ProtectedHistoryError>> =
            pass.operator_decision();
        if gap == GapCase::LeapAll {
            assert!(matches!(
                initial,
                Some(Err(ProtectedHistoryError::Policy(SourcePolicyError::Stale)))
            ));
            assert_quorum(
                &pass,
                Some((3, ProtectedAgreementKind::AvailabilityUnknown)),
            );
        } else {
            check_population(&pass, &positions, 3, Some(0))?;
            check(
                initial
                    .and_then(Result::ok)
                    .ok_or(Failure::Control)?
                    .comparison(),
            );
        }
        await_processing_floor(at)?;
        let fresh: ManagedProtectedCatalogueReport = run(1, PassTrial::Complete)?;
        check_population(&fresh, &positions, 3, None)?;
        assert_eq!(pass_epochs(&authority, &positions)?.len(), 5);
        assert_eq!(pass.operator_decision(), initial);
        for series in fresh.series() {
            let ManagedProtectedTerminal::Ordinary(last) = series.terminal() else {
                return Err(Failure::Control);
            };
            for receipt in [
                series.first().ok_or(Failure::Control)?,
                series.middle().ok_or(Failure::Control)?,
                last,
            ] {
                assert_eq!(receipt.leap_indicator(), 0);
                assert_eq!(
                    receipt
                        .leap_assessment()
                        .ok_or(Failure::Control)?
                        .exchange(),
                    LeapEventKnowledge::Unknown
                );
            }
        }
        let observed: crate::ProtectedOperatorObservation = fresh
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        check(observed.comparison());
        let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| Failure::Deadline)?;
        let saved: time_core::ConfiguredQuorum =
            time_core::ConfiguredQuorum::new(3).map_err(|_| Failure::Arguments)?;
        check(
            fresh
                .compare_operators_at(&authority, observed.checked_at(), horizon, saved)
                .map_err(|_| Failure::Control)?,
        );
        check(
            fresh
                .compare_at(&authority, observed.checked_at(), horizon, saved)
                .map_err(|_| Failure::Control)?,
        );
    }
    Ok(())
}

/// Show that expiry cannot account for an excluded vote at the first send.
/// # Errors
/// Preserve a missing original or unrepresentable acquisition coordinate.
/// # Panics
/// The first slot stays intact and live. All four neighbors replace their
/// complete fit exactly once under the requested mapping revision.
fn check_live_replacement(
    authority: &SourcePolicyAuthority,
    positions: &[SourceConfigurationSnapshot],
    previous: &[PassEpoch],
    pass: &ManagedProtectedCatalogueReport,
    revision: u64,
) -> Result<Vec<PassEpoch>, Failure> {
    let sent: Instant = pass.series()[0]
        .first()
        .ok_or(Failure::Control)?
        .original_worker_history()
        .history()
        .captures()[0]
        .monotonic();
    let at: time_domain::MonotonicNs = authority
        .history_slot(&positions[0])
        .map_err(Failure::SourcePolicy)?
        .comparison_time(sent)
        .map_err(|_| Failure::Deadline)?;
    assert!(previous[0].published <= at);
    assert!(previous[0].timing.iter().all(
        |&(_, end): &(time_domain::MonotonicNs, time_domain::MonotonicNs)| -> bool { at <= end }
    ));
    let retained: Vec<PassEpoch> = pass_epochs(authority, positions)?;
    check_same_epoch(&previous[0], &retained[0]);
    super::check_epoch_prefix(&previous[1..], &retained[1..], 4);
    for (prior, epoch) in previous[1..].iter().zip(&retained[1..]) {
        assert_eq!(prior.association.checked_add(1), Some(epoch.association));
        for row in &epoch.rows {
            assert_eq!(row.context.mapping_generation().get(), revision);
        }
    }
    Ok(retained)
}

/// Demand the original five positions after movement, including the live
/// excluded fit and the measured dissenter. Revoke only after staging.
/// # Errors
/// Preserve missing input, worker or publication failures.
/// # Panics
/// Require a checked absence, unchanged retained vote age and exact quorum.
pub(super) fn conflict_after_movement(
    authority: &SourcePolicyAuthority,
    positions: &[SourceConfigurationSnapshot],
    moved: &Arc<HistoryClock>,
    revision: u64,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    decision: PassDecision,
) -> Result<ManagedProtectedCatalogueReport, Failure> {
    let previous: Vec<PassEpoch> = pass_epochs(authority, positions)?;
    assert!(matches!(revision, 47 | 48));
    for (index, epoch) in previous.iter().enumerate() {
        let original: bool = revision == 47 || index == 0;
        assert_eq!(epoch.association.get(), if original { 2 } else { 3 });
        assert_eq!(
            epoch.rows[0].context.mapping_generation().get(),
            if original { 23 } else { 47 }
        );
    }
    let at: Instant = Instant::now()
        .checked_add(AGE / 4)
        .ok_or(Failure::Deadline)?;
    let pass: ManagedProtectedCatalogueReport = super::collect_on_revision(
        authority,
        positions,
        moved,
        revision,
        GapCase::LeapLive { expected: Ok(()) }.opening(at, &[], None),
        owners,
        decision,
    )?;
    let epochs: Vec<PassEpoch> =
        check_live_replacement(authority, positions, &previous, &pass, revision)?;
    assert_eq!(pass.series()[0].unmeasured_admission(), Some(Ok(())));
    for (job, epoch) in pass.series()[1..].iter().zip(&epochs[1..]) {
        super::check_series_evidence(job, epoch)?;
        assert_eq!(epoch.rows[0].context.clock_generation().get(), 43);
    }
    if decision == PassDecision::WithdrawMapping(0) {
        assert_eq!(
            pass.operator_decision(),
            Some(Err(ProtectedHistoryError::MappingWithdrawn))
        );
        assert_quorum(
            &pass,
            Some((3, ProtectedAgreementKind::AvailabilityUnknown)),
        );
    } else {
        check_population(&pass, positions, 3, Some(0))?;
        let observed: crate::ProtectedOperatorObservation = pass
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        assert_eq!(observed.checked_at(), at);
        assert!(observed.correction().is_none());
        let close: time_domain::MonotonicNs = authority
            .history_slot(&positions[0])
            .map_err(Failure::SourcePolicy)?
            .comparison_time(observed.checked_at())
            .map_err(|_| Failure::Deadline)?;
        assert!(previous[0].timing.iter().all(
            |&(_, end): &(time_domain::MonotonicNs, time_domain::MonotonicNs)| -> bool {
                close <= end
            }
        ));
        if revision == 48 {
            let comparison: crate::ProtectedHistoryComparison = observed.comparison();
            assert_eq!(comparison.calendar_revision(), 2);
            assert_eq!(
                comparison.exchange_events(),
                time_domain::LeapEventKnowledge::Unknown
            );
            assert_eq!(
                comparison.exchange_offset(),
                time_domain::LeapOffsetKnowledge::Unknown
            );
        }
    }
    Ok(pass)
}

/// Single custody or input variation from the same local transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Retirement {
    ForeignClock,
    ForeignPolicy,
    Missing,
    Local,
    Withdrawn,
}

/// Exercise the first replacement after retirement, varying just the
/// predecessor, retiring policy, peer stamp or final lease custody.
/// # Errors
/// Keep clock, acquisition, projection and readback failures distinct.
/// # Panics
/// Only the original transition can isolate a conflict. Every healthy
/// neighbor must publish on the successor even when comparison refuses.
fn check_first_conflict() -> Result<(), Failure> {
    use super::super::persistent_source::after_event;
    use ProtectedHistoryError::{MappingWithdrawn, Policy};
    use ProtectedReceiptAdmission::ForeignMapping;
    use Retirement::{ForeignClock, ForeignPolicy, Local, Missing, Withdrawn};
    static SLOTS: [[WorkerSlot; 2]; 5] = [const { [const { WorkerSlot::new() }; 2] }; 5];
    static CLAIMS: [[ProcessAdmission; 2]; 5] =
        [const { [const { ProcessAdmission::new() }; 2] }; 5];
    const GROUPS: [u64; 5] = [44, 22, 33, 55, 66];
    for (index, variant) in [ForeignClock, ForeignPolicy, Missing, Local, Withdrawn]
        .into_iter()
        .enumerate()
    {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue(GROUPS)?;
        let prior: Arc<HistoryClock> = history_clock()?;
        let first: ManagedProtectedCatalogueReport = collect_with_decision(
            &authority,
            &positions,
            &prior,
            PassTrial::Complete,
            (&SLOTS[index][0], &CLAIMS[index][0]),
            PassDecision::Compare(3),
        )?;
        check_population(&first, &positions, 3, None)?;
        let previous: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
        let through: Instant = first
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?
            .checked_at();
        let next: Arc<HistoryClock> = match variant {
            ForeignClock => after_event(&authority, &history_clock()?, through, 24),
            ForeignPolicy => {
                let (other, _positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                    operator_catalogue(GROUPS)?;
                after_event(&other, &prior, through, 24)
            }
            _ => after_event(&authority, &prior, through, 24),
        }
        .map_err(|_| Failure::Control)?;
        await_processing_floor(through)?;
        let at: Instant = Instant::now()
            .checked_add(AGE / 2)
            .ok_or(Failure::Deadline)?;
        let expected: Result<(), ProtectedReceiptAdmission> =
            if matches!(variant, Local | Withdrawn) {
                Ok(())
            } else {
                Err(ForeignMapping)
            };
        let gap: GapCase = if variant == Missing {
            GapCase::PreviousFit
        } else {
            GapCase::LeapLive { expected }
        };
        let decision: PassDecision = if variant == Withdrawn {
            PassDecision::WithdrawMapping(0)
        } else {
            PassDecision::Compare(3)
        };
        let partial: ManagedProtectedCatalogueReport = super::collect_on_revision(
            &authority,
            &positions,
            &next,
            24,
            gap.opening(at, &[], None),
            (&SLOTS[index][1], &CLAIMS[index][1]),
            decision,
        )?;
        assert_eq!(
            partial.series()[0].unmeasured_admission(),
            Some(expected),
            "{variant:?}"
        );
        let _retained: Vec<PassEpoch> =
            check_live_replacement(&authority, &positions, &previous, &partial, 24)?;
        if variant == Local {
            check_population(&partial, &positions, 3, Some(0))?;
        } else {
            let error: ProtectedHistoryError = if variant == Withdrawn {
                MappingWithdrawn
            } else {
                Policy(SourcePolicyError::Stale)
            };
            assert_eq!(partial.operator_decision(), Some(Err(error)), "{variant:?}");
            assert_quorum(
                &partial,
                Some((3, ProtectedAgreementKind::AvailabilityUnknown)),
            );
        }
    }
    Ok(())
}

/// Seed a real fit, reject a contradiction and reacquire without an
/// administrative reset. Repeat exclusion on the first guarded successor.
/// # Errors
/// Keep setup, acquisition and historical inspection failures.
/// # Panics
/// A live fit cannot be discarded or refreshed by a conflicting observation.
#[test]
fn history_worker_holds_conflicting_slot_and_reenters() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static CLAIMS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33, 55, 66])?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let run = |index: usize, trial: PassTrial| {
        collect_with_decision(
            &authority,
            &positions,
            &clock,
            trial,
            (&SLOTS[index], &CLAIMS[index]),
            PassDecision::Compare(3),
        )
    };
    let first: ManagedProtectedCatalogueReport = run(0, PassTrial::Complete)?;
    check_population(&first, &positions, 3, None)?;
    let previous: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
    let at: Instant = Instant::now()
        .checked_add(AGE / 2)
        .ok_or(Failure::Deadline)?;
    let partial: ManagedProtectedCatalogueReport = run(
        1,
        GapCase::LeapLive { expected: Ok(()) }.opening(at, &[], None),
    )?;
    assert_eq!(partial.series()[0].unmeasured_admission(), Some(Ok(())));
    check_population(&partial, &positions, 3, Some(0))?;
    let retained: Vec<PassEpoch> =
        check_live_replacement(&authority, &positions, &previous, &partial, 23)?;
    await_processing_floor(at)?;
    let fresh: ManagedProtectedCatalogueReport = run(2, PassTrial::Complete)?;
    check_population(&fresh, &positions, 3, None)?;
    let current: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
    super::check_epoch_prefix(&retained, &current, 5);
    let series: &ManagedProtectedSeriesReport = &fresh.series()[0];
    let ManagedProtectedTerminal::Ordinary(last) = series.terminal() else {
        return Err(Failure::Control);
    };
    for receipt in [
        series.first().ok_or(Failure::Control)?,
        series.middle().ok_or(Failure::Control)?,
        last,
    ] {
        assert_eq!(receipt.leap_indicator(), 0);
        assert_eq!(
            receipt
                .leap_assessment()
                .map(crate::ProtectedLeapAssessment::warning),
            Some(crate::ProtectedLeapWarning::Silent)
        );
    }
    check_first_conflict()
}

/// Compare the original five identities at every close. One operator
/// contradicts the known day and a different operator still dissents.
/// # Errors
/// Refuse any missing decision, measurement or original stamped history.
/// # Panics
/// Detect lost votes, a reduced quorum, stale credit or a changed slot.
fn check_conflict_votes(
    pair: &crate::ManagedProtectedCataloguePairReport,
    position: usize,
    quorum: u8,
) -> Result<(), Failure> {
    use time_core::FixturePositionRole::{self, ComparedOnly, OuterSupporter, Unmeasured};
    for replaced in 0..=5 {
        let withheld: bool = replaced > position;
        let enough: bool = !withheld || quorum == 3;
        let decision: crate::ProtectedOperatorObservation = super::read_refresh(
            pair,
            replaced,
            |index: usize,
             member: &ManagedProtectedSeriesReport,
             role: FixturePositionRole|
             -> Result<(), Failure> {
                let expected: FixturePositionRole = if withheld && index == position {
                    Unmeasured
                } else if index == 3 || !enough {
                    ComparedOnly
                } else {
                    OuterSupporter
                };
                assert_eq!(role, expected, "replacement {replaced}, operator {index}");
                assert_eq!(member.evidence().is_none(), role == Unmeasured);
                Ok(())
            },
        )?;
        let comparison: crate::ProtectedHistoryComparison = decision.comparison();
        assert_eq!(comparison.threshold().configured(), quorum);
        assert_eq!(comparison.threshold().required(), quorum);
        assert_eq!(
            comparison.threshold().working(),
            if withheld { 4 } else { 5 }
        );
        assert_eq!(comparison.maximum_depth(), if withheld { 3 } else { 4 });
        let update: &time_core::FixtureReferenceUpdate =
            decision.reference_update().ok_or(Failure::Control)?;
        assert_eq!(update.updated_position(), replaced.checked_sub(1));
        if withheld {
            assert_ne!(update.principal_position(), Some(position));
        }
        if enough {
            assert_eq!(decision.agreement_kind(), ProtectedAgreementKind::Witnessed);
        } else {
            assert_eq!(
                decision.agreement_kind(),
                ProtectedAgreementKind::BelowMinimum
            );
            assert!(update.estimate().is_none() && decision.emission().is_none());
        }
    }
    Ok(())
}

/// A still-live fit must survive both withdrawal and a checked conflict
/// with the same timing. Every successful neighbor spent its own job.
/// # Errors
/// Preserve a missing send, refused slot or incompatible time.
/// # Panics
/// Detect a changed original, stale test premise or lost neighbor.
fn check_scored_slots(
    probe: &super::PassProbe<'_>,
    prior: &[PassEpoch],
    pass: &ManagedProtectedCatalogueReport,
    position: usize,
) -> Result<(), Failure> {
    let sent: Instant = pass.series()[position]
        .first()
        .ok_or(Failure::Control)?
        .application_clock_captures()[0]
        .monotonic();
    let at: time_domain::MonotonicNs = probe
        .authority
        .history_slot(&probe.positions[position])
        .map_err(Failure::SourcePolicy)?
        .comparison_time(sent)
        .map_err(|_| Failure::Deadline)?;
    assert!(prior[position].published <= at);
    for &(_, through) in &prior[position].timing {
        assert!(at <= through);
    }
    let after: Vec<PassEpoch> = pass_epochs(probe.authority, probe.positions)?;
    for (index, (old, current)) in prior.iter().zip(&after).enumerate() {
        if index == position || index >= pass.series().len() {
            check_same_epoch(old, current);
        } else {
            assert!(current.association > old.association && current.published > old.published);
        }
    }
    Ok(())
}

/// Run both complete cohorts with one controlled contradictory terminal.
/// The optional withdrawal takes the replacement's own issuer after staging.
/// # Errors
/// Preserve the setup, observer, acquisition or readback failure.
/// # Panics
/// Require the original conflict and retirement even on a failed close.
fn scored_conflict(
    (position, quorum, withdraw): (usize, u8, bool),
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    use super::{
        HistoryMappingLease, HistoryMappingOwner, PassCalculation, PassProbe, PassWorker,
        RefreshTrial, ReturnTrial, check_collected_series, check_refresh_gates, pass_leases,
    };
    use crate::nts_ke_experiment::managed_preview::CatalogueRead;
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33, 55, 66])?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let gap: GapCase = GapCase::LeapRenewal(position);
    let trial: PassTrial = PassTrial::Opening {
        at: start.checked_add(AGE / 2).ok_or(Failure::Deadline)?,
        expired: &[],
        last_valid: None,
        missing: Some(gap),
        request: OpeningRequest::Ranked(PassCalculation::Supported(
            time_core::FixtureOperatorFaultBudget::OneFault,
        )),
    };
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, PassTrial::Complete)?;
    let original: Vec<Arc<HistoryMappingOwner>> = expiry::issuers(&leases);
    let second: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, trial)?;
    let fresh: Vec<Arc<HistoryMappingOwner>> = expiry::issuers(&second);
    leases.extend(second);
    let probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &original,
        trial,
        PassDecision::Compare(quorum),
        cutoff,
    );
    let mut before: Option<Vec<PassEpoch>> = None;
    let mut closed: usize = 0;
    let mut staged: usize = 0;
    let (pair, sent): (crate::ManagedProtectedCataloguePairReport, usize) = probe.run_on(
        PassWorker::new(owners),
        Some(ReturnTrial::Refresh(RefreshTrial::Unanimous)),
        leases,
        None,
        &mut |edge: CatalogueRead| -> Instant {
            check_refresh_gates(&probe, &fresh, closed, edge == CatalogueRead::Closing);
            if edge == CatalogueRead::Closing {
                closed += 1;
            } else {
                assert_eq!(edge, CatalogueRead::Projection);
                if closed == 0 {
                    before = pass_epochs(&authority, &positions).ok();
                }
            }
            Instant::now()
        },
        &mut |_: Option<&time_core::FixtureConditionedCombination>,
              _: Option<&time_core::FixtureOperatorSupport>| {
            if withdraw && staged == position + 1 {
                assert_eq!(fresh[position].replace(None), Ok(()));
            }
            staged += 1;
        },
    )?;
    let pass: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    let acquired: usize = if withdraw { position + 1 } else { 5 };
    assert_eq!(
        sent,
        5 + acquired,
        "position {position}, decision {:?}",
        pass.operator_decision()
    );
    assert_eq!(pass.series().len(), acquired);
    assert!(pass.interruption().is_none() && pass.power_unregistration_error().is_none());
    check_collected_series(
        pass,
        &positions,
        PassTrial::Complete,
        None,
        Some((position, gap)),
    )?;
    super::check_fresh_jobs(pair.first(), pass)?;
    assert_eq!(pass.series()[position].unmeasured_admission(), Some(Ok(())));
    let prior: Vec<PassEpoch> = before.ok_or(Failure::Control)?;
    check_scored_slots(&probe, &prior, pass, position)?;
    assert_eq!(staged, acquired + 1);
    if withdraw {
        assert_eq!(
            pass.operator_decision(),
            Some(Err(ProtectedHistoryError::MappingWithdrawn))
        );
        assert!(pass.operator_members().is_none() && pass.combined_estimate().is_none());
    } else {
        assert_eq!(closed, 6);
        check_conflict_votes(&pair, position, quorum)?;
    }
    Ok(())
}

/// Compare the same three operators without the five-source dissenter.
/// Both passes keep a measured last principal. Only the complete renewal
/// can extend that source's poll. Its endpoint always pays the normal debit.
/// # Errors
/// Preserve worker, mapping, reference or policy readback failures.
/// # Panics
/// Detect an absent control, a short acquisition or the wrong paid floor.
fn check_conflict_poll(
    conflict: bool,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    use super::{
        HistoryMappingLease, HistoryMappingOwner, PassCalculation, PassProbe, RefreshTrial,
        ReturnTrial, pass_leases,
    };
    use crate::nts_ke_experiment::managed_preview::CatalogueRead;
    use time_core::FixtureOperatorFaultBudget::NoFaults;
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33])?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    // Both principals send BACKWARD_PULSE. Give each its own ranked
    // transmit bound. Only the renewal can receive the conflicting reply.
    let at: Instant = start.checked_add(AGE / 2).ok_or(Failure::Deadline)?;
    let ranked = |missing: Option<GapCase>| -> PassTrial {
        PassTrial::Opening {
            at,
            expired: &[],
            last_valid: None,
            missing,
            request: OpeningRequest::Ranked(PassCalculation::Supported(NoFaults)),
        }
    };
    let trial: PassTrial = ranked(conflict.then_some(GapCase::LeapRenewal(0)));
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, ranked(None))?;
    let original: Vec<Arc<HistoryMappingOwner>> = expiry::issuers(&leases);
    leases.extend(pass_leases(&positions, &clock, start..cutoff, trial)?);
    let mut probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &original,
        trial,
        PassDecision::Compare(2),
        cutoff,
    );
    probe.principal_pulse = Some(2);
    probe.boundary = super::PassBoundary::PollTerminal;
    probe.frequency = true;
    let mut closed_count: usize = 0;
    let mut sample: Option<Instant> = None;
    let (pair, submitted): (crate::ManagedProtectedCataloguePairReport, usize) = probe.run(
        owners,
        Some(ReturnTrial::Refresh(RefreshTrial::Unanimous)),
        leases,
        None,
        &mut |edge: CatalogueRead| -> Instant {
            // Close one tick after the final history write, independent of
            // host scheduling. The conflict is always on the first turn.
            if edge == CatalogueRead::Projection && closed_count == 3 {
                sample = authority
                    .history_slot(&positions[2])
                    .ok()
                    .and_then(
                        |slot: std::sync::MutexGuard<
                            '_,
                            crate::nts_ke_experiment::SourceHistory,
                        >|
                         -> Option<Instant> { slot.floor() },
                    )
                    .and_then(|at: Instant| -> Option<Instant> {
                        at.checked_add(Duration::from_nanos(1))
                    });
                assert!(sample.is_some());
            }
            closed_count += usize::from(edge == CatalogueRead::Closing);
            sample.unwrap_or_else(Instant::now)
        },
        &mut |_: Option<&time_core::FixtureConditionedCombination>,
              _: Option<&time_core::FixtureOperatorSupport>|
         -> () {},
    )?;
    assert_eq!(
        submitted,
        6,
        "conflict {conflict}, closes {closed_count}, opening {:?}, interruption {:?}, renewal {:?}",
        pair.first().operator_decision(),
        pair.first().interruption(),
        pair.second()
            .and_then(ManagedProtectedCatalogueReport::interruption)
    );
    assert_eq!(closed_count, 4);
    let second: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    super::check_collected_series(pair.first(), &positions, PassTrial::Complete, None, None)?;
    super::check_collected_series(
        second,
        &positions,
        PassTrial::Complete,
        None,
        conflict.then_some((0, GapCase::LeapRenewal(0))),
    )?;
    check_paid_floor(&authority, second, conflict)
}

/// Read back the original debit and compare it to the independent source
/// schedule after the final measured principal has earned quorum.
/// # Errors
/// Reject an incomplete decision or an unavailable principal.
/// # Panics
/// Require agreement and the exact new source and endpoint schedules.
fn check_paid_floor(
    authority: &SourcePolicyAuthority,
    second: &ManagedProtectedCatalogueReport,
    conflict: bool,
) -> Result<(), Failure> {
    let closed: crate::ProtectedOperatorObservation = second
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    assert_eq!(
        closed.comparison().threshold().working(),
        if conflict { 2 } else { 3 }
    );
    assert_eq!(closed.agreement_kind(), ProtectedAgreementKind::Witnessed);
    assert_eq!(
        closed
            .reference_update()
            .ok_or(Failure::Control)?
            .principal_position(),
        Some(2)
    );
    assert_eq!(
        second.series()[0].unmeasured_admission(),
        conflict.then_some(Ok(()))
    );
    let ManagedProtectedTerminal::Ordinary(receipt) = second.series()[2].terminal() else {
        return Err(Failure::Control);
    };
    let sent: Instant = receipt.application_clock_captures()[0].monotonic_after();
    let received: Instant = receipt.application_clock_captures()[2].monotonic_after();
    assert_eq!(sent.checked_add(Duration::from_nanos(1)), Some(received));
    assert_eq!(
        sent.checked_add(Duration::from_nanos(3)),
        Some(receipt.committed_at())
    );
    assert_eq!(
        sent.checked_add(Duration::from_nanos(4)),
        Some(closed.checked_at())
    );
    let policy: SourcePolicySnapshot = authority
        .source(2)
        .map_err(Failure::SourcePolicy)?
        .policy_snapshot(receipt.peer_endpoint())
        .map_err(Failure::SourcePolicy)?;
    let ordinary: Duration = Duration::from_millis(2);
    let later: Instant = sent
        .checked_add(Duration::from_millis(4))
        .ok_or(Failure::Deadline)?;
    assert!(closed.checked_at() < later);
    assert_eq!(policy.endpoint().floor(), sent.checked_add(ordinary));
    assert_eq!(
        policy.source().floor(),
        if conflict {
            sent.checked_add(ordinary)
        } else {
            Some(later)
        }
    );
    Ok(())
}

/// Keep quorum, shortage and late withdrawal distinct on the same sealed input.
/// # Errors
/// Preserve the first failed original acquisition or comparison check.
#[test]
fn history_worker_isolates_scored_leap_conflict() -> Result<(), Failure> {
    const CASES: [(usize, u8, bool); 4] =
        [(0, 3, false), (4, 3, false), (2, 4, false), (0, 3, true)];
    static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
    static CLAIMS: [ProcessAdmission; CASES.len()] =
        [const { ProcessAdmission::new() }; CASES.len()];
    static POLL: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static PAID: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for (case, owners) in CASES.into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
        scored_conflict(case, owners)?;
    }
    for (conflict, owners) in [false, true].into_iter().zip(POLL.iter().zip(&PAID)) {
        check_conflict_poll(conflict, owners)?;
    }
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
    use GapCase::{Both, Every, First, Receive, Transmit};
    use PassDecision::{CollectionOnly, Compare, WithdrawMapping};
    use time_core::FixtureConditionedError::Expired;
    static SLOTS: [WorkerSlot; 11] = [const { WorkerSlot::new() }; 11];
    static CLAIMS: [ProcessAdmission; 11] = [const { ProcessAdmission::new() }; 11];
    static ENDS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static STARTS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    short_population()?;
    exchange_boundary((&ENDS[0], &STARTS[0]), false)?;
    exchange_boundary((&ENDS[1], &STARTS[1]), true)?;
    let cases: [(
        GapCase,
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
    use GapCase::{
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
    let cases: [(GapCase, Result<(), ProtectedReceiptAdmission>); 11] = [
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
    stamp: GapCase,
    through: Instant,
) -> Result<(), Failure> {
    let GapCase::Retained {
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
        let stamp: GapCase = GapCase::Retained {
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
