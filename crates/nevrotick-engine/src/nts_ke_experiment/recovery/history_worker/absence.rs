// SPDX-License-Identifier: GPL-2.0-only
//! Observe the local admission and whole-catalogue decision separately.
//! Use authenticated replies and actual retained slots. No trial supplies UTC.

use std::sync::{Arc, Weak};
use std::time::{Instant, UNIX_EPOCH};

use crate::{
    ManagedProtectedReceipt, ProtectedReceiptAdmission, SourceConfigurationSnapshot,
    SourcePolicyAuthority, SourcePolicyError,
};

use super::super::persistent_source::history_clock;
use super::{
    AGE, Failure, HistoryClock, MISSING_BOTH, MISSING_FIRST, MISSING_MIDDLE, MISSING_RECEIVE,
    MISSING_TRANSMIT, MISSING_WITH_PRECISION, MISSING_WITH_WARNING, OpeningRequest, PassDecision,
    PassEpoch, PassTrial, ProcessAdmission, Transport, UNSUPPORTED_RECEIVE, UNSUPPORTED_TRANSMIT,
    WorkerSlot, assert_coordinate, assert_quorum, check_operator_members, collect_with_decision,
    opening_pass, operator_catalogue, pass_epochs,
};

/// Authenticated gaps at catalogue position zero and independent refusals.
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
}

impl MissingStamp {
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
        let pass: crate::ManagedProtectedCatalogueReport = collect_with_decision(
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

/// Exercise authenticated missing stamps on the guarded pass. Every
/// packet still consumes its original request and retirement budget.
/// # Errors
/// Preserve fixture, ownership, comparison and timing setup failures.
/// # Panics
/// Refuse an invented measurement, a late reduction or a hidden dissenter.
pub(in super::super) fn missing_groups() -> Result<(), Failure> {
    use crate::ProtectedAgreementKind::{AvailabilityUnknown, BelowMinimum, Witnessed};
    use crate::ProtectedHistoryError::{Core, MappingWithdrawn};
    use crate::{
        ManagedProtectedCatalogueReport, ProtectedHistoryError, ProtectedOperatorObservation,
    };
    use MissingStamp::{Both, Every, First, Receive, Transmit};
    use PassDecision::{CollectionOnly, Compare, WithdrawMapping};
    use time_core::FixtureConditionedError::Expired;
    use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter, Unmeasured};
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
        let qualified: bool = decision == Compare(3);
        assert_quorum(
            &pass,
            Some(if qualified {
                (3, Witnessed)
            } else {
                (4, BelowMinimum)
            }),
        );
        assert_eq!(observation.comparison().threshold().working(), 4);
        assert_eq!(
            observation.comparison().threshold().required(),
            if qualified { 3 } else { 4 }
        );
        assert_eq!(observation.comparison().maximum_depth(), 3);
        assert_eq!(observation.projected_at(), at);
        assert_eq!(observation.checked_at(), at);
        assert_coordinate(
            observation.earliest_input_cutoff(),
            observation.projection_coordinate(),
        );
        let agreeing: time_core::FixturePositionRole = if qualified {
            OuterSupporter
        } else {
            ComparedOnly
        };
        check_operator_members(
            &pass,
            &positions,
            &[Unmeasured, agreeing, agreeing, ComparedOnly, agreeing],
        )?;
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
    use crate::{ManagedProtectedCatalogueReport, ProtectedAgreementKind, ProtectedHistoryError};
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
