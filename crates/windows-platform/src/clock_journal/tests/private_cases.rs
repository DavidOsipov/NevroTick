// SPDX-License-Identifier: GPL-2.0-only
//! Private settlement controls with checked values and normally reserved entries.
//!
//! Fixed two-record storage models durability, uncertain reservation acknowledgement,
//! and one proven no-write refusal.
//! The backend refuses authority and effects; neither settlement nor recovery
//! may consult it. Tests inspect private entries but never construct or mutate them.
//! Deliberate private bookkeeping faults exercise defensive guards; they do not
//! claim those states are reachable through the checked public API.

use std::error::Error;

use garde::Validate;

use super::{
    ActiveRateSpan, AuthorityUnavailable, ClockChange, ClockOperation, Correction100ns,
    CurrentAuthority, CurrentGuard, EffectAttempt, EffectResult, Execution, FenceReason,
    InstallationId, JournalEntry, JournalHeader, JournalLimits, JournalOwner, JournalRecord,
    JournalStatus, JournalStorage, KnownOutcome, MonotonicRateSpan, NoEffectReason, OperationError,
    OperationId, PartialCorrection100ns, RateBounds, RateDelivery, RateInterval, ReadFailure,
    ReservationReadbackStorage, UnattemptedReservation, ValidationError, WriteFailure,
};

/// Challenge every nested Garde edge in mandatory constructor validation.
///
/// Only this child test can forge invalid private fields. Constructors perform
/// no storage, authority or clock operation; valid neighbors remain admitted.
///
/// # Errors
/// Propagates unexpected refusal of valid neighboring values.
/// # Panics
/// Fails if an outer constructor skips a nested rule or rejects a valid neighbor.
#[test]
fn nested_constructors_enforce_private_garde_rules() -> Result<(), Box<dyn Error>> {
    let installation: InstallationId = InstallationId::new(1)?;
    let id: OperationId = OperationId::new(1)?;
    let correction: Correction100ns = Correction100ns::new(1)?;
    let guard: CurrentGuard = CurrentGuard::new(installation, 1, 1, 1)?;
    let limits: JournalLimits = JournalLimits::new(2, 2, 1)?;

    assert_eq!(CurrentGuard::new(installation, 1, 1, 1), Ok(guard));
    assert_eq!(
        CurrentGuard::new(InstallationId { value: 0 }, 1, 1, 1),
        Err(ValidationError)
    );

    let operation: ClockOperation = ClockOperation::new(id, guard, correction)?;
    assert_eq!(ClockOperation::new(id, guard, correction), Ok(operation));
    assert_eq!(
        ClockOperation::new(OperationId { value: 0 }, guard, correction),
        Err(ValidationError)
    );
    assert_eq!(
        ClockOperation::new(
            id,
            CurrentGuard {
                policy_epoch: 0,
                ..guard
            },
            correction
        ),
        Err(ValidationError)
    );
    assert_eq!(
        ClockOperation::new(id, guard, Correction100ns { ticks: 0 }),
        Err(ValidationError)
    );

    let requested: Correction100ns = Correction100ns::new(i64::MIN + 1)?;
    let achieved: Correction100ns = Correction100ns::new(-1)?;
    let partial: PartialCorrection100ns = PartialCorrection100ns::new(requested, achieved)?;
    assert_eq!(partial.achieved_for(requested), Ok(achieved));
    assert_eq!(
        PartialCorrection100ns::new(Correction100ns { ticks: i64::MIN }, achieved),
        Err(ValidationError)
    );
    let invalid_achieved: Correction100ns = Correction100ns { ticks: 0 };
    assert_eq!(
        PartialCorrection100ns::new(requested, invalid_achieved),
        Err(ValidationError)
    );
    // The relative bound also rejects zero. Observe the private nested rule
    // separately so that the outer refusal cannot mask its omission.
    let raw: PartialCorrection100ns = PartialCorrection100ns {
        requested,
        achieved: invalid_achieved,
    };
    let report: garde::Report = raw.validate().err().ok_or(ValidationError)?;
    let nested_path: garde::Path = garde::Path::new("achieved").join("ticks");
    assert!(
        report
            .iter()
            .any(|(path, error): &(garde::Path, garde::Error)| {
                path == &nested_path && error.message() == "invalid correction representation"
            })
    );

    let header: JournalHeader = JournalHeader::new(installation, limits)?;
    assert_eq!(JournalHeader::new(installation, limits), Ok(header));
    assert_eq!(
        JournalHeader::new(InstallationId { value: 0 }, limits),
        Err(ValidationError)
    );
    assert_eq!(
        JournalHeader::new(
            installation,
            JournalLimits {
                max_abs_correction_100ns: 3,
                max_gross_charge_100ns: 2,
                operation_capacity: 1,
            },
        ),
        Err(ValidationError)
    );
    Ok(())
}

/// An append-only two-slot journal with a checked immutable header.
struct TwoRecordStorage {
    /// Original provisioned limits and installation, never replaced during recovery.
    header: JournalHeader,
    /// Contiguous retained prefix, with every later slot absent.
    records: [Option<JournalRecord>; 2],
    /// Saturating count includes refused appends, independently of retained bytes.
    append_attempts: u32,
    /// Report an uncertain acknowledgement after retaining the next reservation.
    uncertain_next_reservation: bool,
    /// Count actual entries into the reservation readback callback.
    reservation_readbacks: u32,
    /// Refuse exactly the next outcome append without retaining any record.
    refuse_next_outcome: bool,
}

impl JournalStorage for TwoRecordStorage {
    /// Return the checked provisioned header without creation or backend access.
    fn read_header(&mut self) -> Result<JournalHeader, ReadFailure> {
        Ok(self.header)
    }

    /// Read the fixed contiguous prefix, proving all slots past it absent.
    ///
    /// # Errors
    /// Refuses an index not representable on the host rather than truncating it.
    fn read_record(&mut self, index: u32) -> Result<Option<JournalRecord>, ReadFailure> {
        let position: usize = usize::try_from(index).map_err(|_| ReadFailure::Corrupt)?;
        Ok(self.records.get(position).copied().flatten())
    }

    /// Retain the next record before acknowledging the modeled durable barrier.
    ///
    /// # Errors
    /// A selected outcome or full journal returns `NoWrite` without changing slots.
    /// A selected reservation is retained before returning `Uncertain`.
    fn append_and_sync(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        self.append_attempts = self.append_attempts.saturating_add(1);
        if matches!(record, JournalRecord::Outcome { .. }) && self.refuse_next_outcome {
            self.refuse_next_outcome = false;
            return Err(WriteFailure::NoWrite);
        }
        let slot: &mut Option<JournalRecord> = self
            .records
            .iter_mut()
            .find(|slot: &&mut Option<JournalRecord>| slot.is_none())
            .ok_or(WriteFailure::NoWrite)?;
        *slot = Some(record);
        if matches!(record, JournalRecord::Reserved(_)) && self.uncertain_next_reservation {
            self.uncertain_next_reservation = false;
            return Err(WriteFailure::Uncertain);
        }
        Ok(())
    }
}

impl ReservationReadbackStorage for TwoRecordStorage {
    /// Observe the readback call and check the exact modeled durable two-slot prefix.
    ///
    /// # Errors
    /// Refuses a foreign reservation or any occupied outcome slot.
    fn confirm_uncertain_reservation(
        &mut self,
        reservation: &UnattemptedReservation,
    ) -> Result<(), ReadFailure> {
        self.reservation_readbacks = self.reservation_readbacks.saturating_add(1);
        if self.records != [Some(JournalRecord::Reserved(reservation.operation())), None] {
            return Err(ReadFailure::Corrupt);
        }
        Ok(())
    }
}

/// Refuse every backend request while retaining bounded invocation observations.
struct RefusingBackend {
    /// Saturating count detects any forbidden authority observation.
    guard_reads: u32,
    /// Saturating count detects any forbidden effect attempt.
    effect_attempts: u32,
}

impl CurrentAuthority for RefusingBackend {
    /// Record a forbidden observation and return no current authority.
    ///
    /// # Errors
    /// Always returns `AuthorityUnavailable`; this fixture grants no fresh authority.
    fn current_guard(&mut self) -> Result<CurrentGuard, AuthorityUnavailable> {
        self.guard_reads = self.guard_reads.saturating_add(1);
        Err(AuthorityUnavailable)
    }

    /// Consume and count an unexpected attempt without performing any effect.
    fn apply_once(&mut self, _attempt: EffectAttempt) -> EffectResult {
        self.effect_attempts = self.effect_attempts.saturating_add(1);
        EffectResult::NoEffect
    }
}

/// The actual journal owner with finite storage and a backend that cannot grant effects.
type Owner = JournalOwner<TwoRecordStorage, RefusingBackend>;

/// Recover empty checked storage, then admit capacity and durably reserve one operation.
///
/// The supplied checked operation uses the header's installation and fits its
/// original limits. No entry is forged and no backend observation is performed.
///
/// # Errors
/// Propagates actual recovery, capacity or reservation refusal.
fn pending_owner(
    header: JournalHeader,
    operation: ClockOperation,
) -> Result<Owner, Box<dyn Error>> {
    let mut owner: Owner = empty_owner(header)?;
    let charge: u64 = owner.check_capacity(operation)?;
    owner.reserve(operation, charge)?;
    Ok(owner)
}

/// Recover the original empty two-slot journal without querying the backend.
///
/// # Errors
/// Propagates a refusal by the actual recovery owner.
fn empty_owner(header: JournalHeader) -> Result<Owner, super::RecoveryError> {
    JournalOwner::recover(
        TwoRecordStorage {
            header,
            records: [None; 2],
            append_attempts: 0,
            uncertain_next_reservation: false,
            reservation_readbacks: 0,
            refuse_next_outcome: false,
        },
        RefusingBackend {
            guard_reads: 0,
            effect_attempts: 0,
        },
        header.installation(),
    )
}

/// Construct the checked header and distinct operations used by the settlement controls.
///
/// # Errors
/// Propagates any refusal of these valid fixture values by their real constructors.
fn settlement_inputs() -> Result<(JournalHeader, ClockOperation, ClockOperation), Box<dyn Error>> {
    let installation: InstallationId = InstallationId::new(1)?;
    let guard: CurrentGuard = CurrentGuard::new(installation, 1, 1, 1)?;
    let limits: JournalLimits = JournalLimits::new(20, 50, 1)?;
    let header: JournalHeader = JournalHeader::new(installation, limits)?;
    let reserved: ClockOperation =
        ClockOperation::new(OperationId::new(1)?, guard, Correction100ns::new(15)?)?;
    let other: ClockOperation =
        ClockOperation::new(OperationId::new(2)?, guard, Correction100ns::new(-7)?)?;
    Ok((header, reserved, other))
}

/// A valid foreign operation cannot authorize reservation readback for the pending slot.
///
/// # Errors
/// Propagates unexpected checked construction, recovery, or capacity refusal.
/// # Panics
/// Fails for storage entry, spent proof reuse, loss of the reserved record, or an effect.
#[test]
fn unattempted_reservation_rejects_the_wrong_pending_slot_before_readback()
-> Result<(), Box<dyn Error>> {
    let (header, reserved, other): (JournalHeader, ClockOperation, ClockOperation) =
        settlement_inputs()?;
    let mut owner: Owner = empty_owner(header)?;
    let charge: u64 = owner.check_capacity(reserved)?;
    owner.storage.uncertain_next_reservation = true;
    assert_eq!(
        owner.reserve(reserved, charge),
        Err(OperationError::ReservationUncertain)
    );
    let before: JournalStatus = owner.status();
    assert_eq!(before.gross_charge_100ns(), 15);
    assert_eq!(before.operation_count(), 1);
    assert_eq!(before.record_count(), 1);
    assert_eq!(before.fence(), Some(FenceReason::ReservationUncertain));
    let original: Option<ClockOperation> = owner
        .unattempted_reservation
        .as_ref()
        .map(UnattemptedReservation::operation);
    assert_eq!(original, Some(reserved));

    // Substitute only the proof's checked operation. The original charged entry
    // and retained record still belong to the real reservation.
    owner.unattempted_reservation = Some(UnattemptedReservation { operation: other });
    assert_eq!(
        owner.reconcile_unattempted_reservation(),
        Err(OperationError::SettlementUnavailable)
    );
    assert!(owner.unattempted_reservation.is_none());
    assert_eq!(
        owner.reconcile_unattempted_reservation(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        owner.retry_known_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(owner.replay(reserved), Err(OperationError::UnknownOutcome));
    assert_eq!(owner.replay(other), Ok(None));
    assert_eq!(owner.status(), before);
    assert_eq!(
        owner.storage.records,
        [Some(JournalRecord::Reserved(reserved)), None]
    );
    assert_eq!(owner.storage.append_attempts, 1);
    assert_eq!(owner.storage.reservation_readbacks, 0);
    assert_eq!(owner.backend.guard_reads, 0);
    assert_eq!(owner.backend.effect_attempts, 0);
    Ok(())
}

/// Observe the fixture's single charged pending reservation and expected fence.
///
/// Uses a shared borrow of the normally reserved owner and the distinct checked
/// operations. The original records, replay results and effect counters are observed
/// before and after the tested transition.
///
/// # Panics
/// Fails if the pending reservation, charge, counts, fence or forbidden-effect
/// observations differ from the original pending reservation.
fn assert_pending_settlement_state(
    owner: &Owner,
    reserved: ClockOperation,
    other: ClockOperation,
    fence: FenceReason,
) {
    assert_eq!(owner.status().gross_charge_100ns(), 15);
    assert_eq!(owner.status().operation_count(), 1);
    assert_eq!(owner.status().record_count(), 1);
    assert_eq!(owner.status().fence(), Some(fence));
    assert_eq!(owner.entries.len(), 1);
    assert_eq!(
        owner
            .entries
            .first()
            .map(|entry: &JournalEntry| (entry.operation, entry.outcome)),
        Some((reserved, None))
    );
    assert_eq!(
        owner.storage.records,
        [Some(JournalRecord::Reserved(reserved)), None]
    );
    assert_eq!(owner.replay(reserved), Err(OperationError::UnknownOutcome));
    assert_eq!(owner.replay(other), Ok(None));
    assert_eq!(owner.storage.append_attempts, 1);
    assert_eq!(owner.storage.reservation_readbacks, 0);
    assert_eq!(owner.backend.guard_reads, 0);
    assert_eq!(owner.backend.effect_attempts, 0);
}

/// Observe the fixture's exact durable terminal outcome through a shared borrow.
///
/// The original checked reservation and expected terminal outcome define the
/// retained history, unchanged charge and two occupied record slots.
///
/// # Panics
/// Fails if the original outcome, accounting, fence, storage or replay changes,
/// or if the journal consults current authority or attempts an effect.
fn assert_terminal_settlement_state(
    owner: &Owner,
    reserved: ClockOperation,
    other: ClockOperation,
    outcome: KnownOutcome,
) {
    assert_eq!(owner.status().gross_charge_100ns(), 15);
    assert_eq!(owner.status().operation_count(), 1);
    assert_eq!(owner.status().record_count(), 2);
    assert_eq!(owner.status().fence(), None);
    assert_eq!(owner.entries.len(), 1);
    assert_eq!(
        owner
            .entries
            .first()
            .map(|entry: &JournalEntry| (entry.operation, entry.outcome)),
        Some((reserved, Some(outcome)))
    );
    assert_eq!(
        owner.storage.records,
        [
            Some(JournalRecord::Reserved(reserved)),
            Some(JournalRecord::Outcome {
                operation: reserved,
                outcome,
            }),
        ]
    );
    assert_eq!(
        owner.replay(reserved),
        Ok(Some(Execution::Replayed(outcome)))
    );
    assert_eq!(owner.replay(other), Ok(None));
    assert_eq!(owner.storage.append_attempts, 2);
    assert_eq!(owner.storage.reservation_readbacks, 0);
    assert_eq!(owner.backend.guard_reads, 0);
    assert_eq!(owner.backend.effect_attempts, 0);
}

/// Settlement requires the original unresolved operation and retains its exact outcome.
///
/// # Panics
/// Fails for incorrect reserved counts, terminal success under another operation,
/// refunded authority, replaced terminal history, altered pending content, an absent
/// durable record or any backend invocation.
///
/// # Errors
/// Propagates unexpected checked construction or normal pending-state admission refusal.
#[test]
fn settlement_requires_the_pending_operation_and_preserves_charged_uncertainty()
-> Result<(), Box<dyn Error>> {
    let setup: Result<(JournalHeader, ClockOperation, ClockOperation), Box<dyn Error>> =
        settlement_inputs();
    assert!(setup.is_ok());
    let (header, reserved, other): (JournalHeader, ClockOperation, ClockOperation) = setup?;
    assert_ne!(reserved, other);
    let no_effect: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
    let matching_setup: std::thread::Result<Result<Owner, Box<dyn Error>>> =
        std::panic::catch_unwind(move || pending_owner(header, reserved));
    assert!(matching_setup.is_ok());
    let matching_setup: Result<Owner, Box<dyn Error>> =
        matching_setup.map_err(|_| "pending-owner setup unwound")?;
    assert!(matching_setup.is_ok());
    let mut matching: Owner = matching_setup?;
    assert_pending_settlement_state(
        &matching,
        reserved,
        other,
        FenceReason::UnresolvedReservation,
    );
    assert_eq!(matching.reserved_outcome_record_count(reserved), Some(2));
    assert_eq!(matching.reserved_outcome_record_count(other), None);
    assert_eq!(
        matching.acknowledge_outcome(other, no_effect),
        Err(OperationError::OutcomeUncertain)
    );
    assert_pending_settlement_state(
        &matching,
        reserved,
        other,
        FenceReason::UnresolvedReservation,
    );
    assert_eq!(
        matching.settle(reserved, no_effect),
        Ok(Execution::Committed(no_effect))
    );
    assert_terminal_settlement_state(&matching, reserved, other, no_effect);
    assert_eq!(matching.reserved_outcome_record_count(reserved), None);
    let different_outcome: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::GuardChanged);
    assert_eq!(
        matching.acknowledge_outcome(reserved, different_outcome),
        Err(OperationError::OutcomeUncertain)
    );
    assert_terminal_settlement_state(&matching, reserved, other, no_effect);

    let mismatched_setup: std::thread::Result<Result<Owner, Box<dyn Error>>> =
        std::panic::catch_unwind(move || pending_owner(header, reserved));
    assert!(mismatched_setup.is_ok());
    let mismatched_setup: Result<Owner, Box<dyn Error>> =
        mismatched_setup.map_err(|_| "pending-owner setup unwound")?;
    assert!(mismatched_setup.is_ok());
    let mut mismatched: Owner = mismatched_setup?;
    assert_pending_settlement_state(
        &mismatched,
        reserved,
        other,
        FenceReason::UnresolvedReservation,
    );
    assert_eq!(
        mismatched.settle(other, no_effect),
        Err(OperationError::OutcomeUncertain)
    );
    assert_pending_settlement_state(&mismatched, reserved, other, FenceReason::OutcomeUncertain);
    Ok(())
}

/// Admit a real reservation, making setup refusal or unwind an explicit failure.
///
/// # Errors
/// Propagates checked construction or ordinary admission failure after asserting it.
/// # Panics
/// Fails if valid checked construction or reservation cannot reach the control.
fn admitted_pending_control() -> Result<(Owner, ClockOperation), Box<dyn Error>> {
    let inputs: Result<(JournalHeader, ClockOperation, ClockOperation), Box<dyn Error>> =
        settlement_inputs();
    assert!(inputs.is_ok());
    let (header, reserved, _other): (JournalHeader, ClockOperation, ClockOperation) = inputs?;
    let setup: std::thread::Result<Result<Owner, Box<dyn Error>>> =
        std::panic::catch_unwind(move || pending_owner(header, reserved));
    assert!(setup.is_ok());
    let setup: Result<Owner, Box<dyn Error>> = setup.map_err(|_| "pending-owner setup unwound")?;
    assert!(setup.is_ok());
    let owner: Owner = setup?;
    assert_eq!(owner.header().limits().max_operations(), 1);
    assert_eq!(owner.header().limits().max_records(), 2);
    assert_eq!(owner.status().gross_charge_100ns(), 15);
    assert_eq!(owner.status().operation_count(), 1);
    assert_eq!(owner.status().record_count(), 1);
    assert_eq!(owner.storage.append_attempts, 1);
    assert_eq!(
        owner.status().fence(),
        Some(FenceReason::UnresolvedReservation)
    );
    Ok((owner, reserved))
}

/// Obtain retry knowledge only from actual settlement with a proven no-write.
///
/// # Errors
/// Propagates unexpected setup failure after asserting successful ordinary admission.
/// # Panics
/// Fails unless the real producer retains exact volatile knowledge without a record.
fn known_no_write_control() -> Result<(Owner, ClockOperation, KnownOutcome), Box<dyn Error>> {
    let (mut owner, reserved): (Owner, ClockOperation) = admitted_pending_control()?;
    let outcome: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
    owner.storage.refuse_next_outcome = true;
    let setup: std::thread::Result<(Owner, Result<Execution, OperationError>)> =
        std::panic::catch_unwind(move || {
            let result: Result<Execution, OperationError> = owner.settle(reserved, outcome);
            (owner, result)
        });
    assert!(setup.is_ok());
    let (owner, result): (Owner, Result<Execution, OperationError>) =
        setup.map_err(|_| "known-outcome setup unwound")?;
    assert_eq!(result, Err(OperationError::OutcomeUncertain));
    assert!(owner.known_settlement.is_some());
    assert_eq!(owner.status().record_count(), 1);
    assert_eq!(owner.status().fence(), Some(FenceReason::OutcomeUncertain));
    assert_eq!(owner.storage.append_attempts, 2);
    assert_eq!(
        owner.storage.records,
        [Some(JournalRecord::Reserved(reserved)), None]
    );
    assert!(!owner.storage.refuse_next_outcome);
    assert_eq!(owner.backend.guard_reads, 0);
    assert_eq!(owner.backend.effect_attempts, 0);
    Ok((owner, reserved, outcome))
}

/// Either ineligible fence or consumed slot must independently consume retry knowledge.
///
/// # Errors
/// Propagates unexpected checked fixture admission failure.
/// # Panics
/// Fails on any append, backend access, refund, terminal replay or renewed eligibility
/// after refusal; the healthy neighbor must append its original outcome exactly once.
#[test]
fn retry_requires_both_outcome_fence_and_unused_slot() -> Result<(), Box<dyn Error>> {
    let faults: [(FenceReason, u32); 2] = [
        (FenceReason::EffectUncertain, 1),
        (FenceReason::OutcomeUncertain, 2),
    ];
    for (fence, records) in faults {
        let (mut owner, reserved, _outcome): (Owner, ClockOperation, KnownOutcome) =
            known_no_write_control()?;
        // Fault only private bookkeeping after the real producer retained knowledge.
        // The first fault retains the exact tail/slot; the second retains the fence.
        owner.status.fence = Some(fence);
        owner.status.record_count = records;
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert!(owner.known_settlement.is_none());
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(owner.status().gross_charge_100ns(), 15);
        assert_eq!(owner.status().operation_count(), 1);
        assert_eq!(owner.status().record_count(), records);
        assert_eq!(owner.status().fence(), Some(fence));
        assert_eq!(owner.entries.len(), 1);
        assert_eq!(
            owner
                .entries
                .first()
                .map(|entry: &JournalEntry| (entry.operation, entry.outcome)),
            Some((reserved, None))
        );
        assert_eq!(
            owner.storage.records,
            [Some(JournalRecord::Reserved(reserved)), None]
        );
        assert_eq!(owner.storage.append_attempts, 2);
        assert_eq!(owner.replay(reserved), Err(OperationError::UnknownOutcome));
        assert_eq!(owner.backend.guard_reads, 0);
        assert_eq!(owner.backend.effect_attempts, 0);
    }
    let (mut owner, reserved, outcome): (Owner, ClockOperation, KnownOutcome) =
        known_no_write_control()?;
    assert_eq!(
        owner.retry_known_outcome(),
        Ok(Execution::Committed(outcome))
    );
    assert_eq!(
        owner.retry_known_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert!(owner.known_settlement.is_none());
    assert_eq!(owner.status().gross_charge_100ns(), 15);
    assert_eq!(owner.status().operation_count(), 1);
    assert_eq!(owner.status().record_count(), 2);
    assert_eq!(owner.status().fence(), None);
    assert_eq!(owner.storage.append_attempts, 3);
    assert_eq!(
        owner.storage.records,
        [
            Some(JournalRecord::Reserved(reserved)),
            Some(JournalRecord::Outcome {
                operation: reserved,
                outcome,
            }),
        ]
    );
    assert_eq!(
        owner.replay(reserved),
        Ok(Some(Execution::Replayed(outcome)))
    );
    assert_eq!(owner.backend.guard_reads, 0);
    assert_eq!(owner.backend.effect_attempts, 0);
    Ok(())
}

/// Exact slot accounting and the immutable ceiling each independently reject settlement.
///
/// # Errors
/// Propagates unexpected checked fixture admission failure.
/// # Panics
/// Fails if either fault appends, changes charged/pending content or reports terminal
/// history. The earlier matching control exercises the legitimate exact-limit case.
#[test]
fn settlement_requires_exact_reserved_count_and_original_ceiling() -> Result<(), Box<dyn Error>> {
    let faults: [(u32, u32); 2] = [(1, 0), (2, 3)];
    for (operations, records) in faults {
        let (mut owner, reserved): (Owner, ClockOperation) = admitted_pending_control()?;
        let outcome: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
        // Isolated private count corruption: next=1 differs from reserved=2 but is
        // within max=2; next=4 equals reserved=4 but exceeds the original max=2.
        // The checked header/operation and the normally reserved entry stay intact.
        owner.status.operation_count = operations;
        owner.status.record_count = records;
        assert_eq!(
            owner.settle(reserved, outcome),
            Err(OperationError::OutcomeUncertain)
        );
        assert_eq!(owner.status().gross_charge_100ns(), 15);
        assert_eq!(owner.status().operation_count(), operations);
        assert_eq!(owner.status().record_count(), records);
        assert_eq!(owner.status().fence(), Some(FenceReason::OutcomeUncertain));
        assert_eq!(owner.entries.len(), 1);
        assert_eq!(
            owner
                .entries
                .first()
                .map(|entry: &JournalEntry| (entry.operation, entry.outcome)),
            Some((reserved, None))
        );
        assert_eq!(
            owner.storage.records,
            [Some(JournalRecord::Reserved(reserved)), None]
        );
        assert_eq!(owner.storage.append_attempts, 1);
        assert!(owner.known_settlement.is_none());
        assert_eq!(owner.replay(reserved), Err(OperationError::UnknownOutcome));
        assert_eq!(owner.backend.guard_reads, 0);
        assert_eq!(owner.backend.effect_attempts, 0);
    }
    Ok(())
}

/// A valid report under another request cannot release this pending operation,
/// even with the same ID, ceilings, timings and aggregate. Challenge both the
/// append and the independent acknowledgement transition.
/// # Errors
/// Propagate valid construction and recovery failures.
/// # Panics
/// Fails if wrong delivery is accepted or a matching result cannot settle.
#[test]
fn rate_outcome_matches_at_persistence_and_publication() -> Result<(), Box<dyn Error>> {
    let (header, step, other): (JournalHeader, ClockOperation, ClockOperation) =
        settlement_inputs()?;
    let active: ActiveRateSpan = ActiveRateSpan::new(7, 3007)?;
    let monotonic: MonotonicRateSpan = MonotonicRateSpan::new(11, 6011)?;
    let terms: RateInterval = RateInterval::new(active, monotonic, 0.5, 0.0)?;
    let operation: ClockOperation = ClockOperation::rate(step.id(), step.expected_guard(), terms)?;
    let foreign: ClockOperation = ClockOperation::rate(
        step.id(),
        step.expected_guard(),
        RateInterval::new(active, monotonic, 0.5, -0.0)?,
    )?;
    let actual: RateInterval =
        RateInterval::new(ActiveRateSpan::new(7, 807)?, monotonic, 0.25, 0.125)?;
    let wrong: KnownOutcome = KnownOutcome::Rate(RateDelivery::new(foreign, actual)?);
    let correct: KnownOutcome = KnownOutcome::Rate(RateDelivery::new(operation, actual)?);
    let mut owner: Owner = pending_owner(header, operation)?;
    assert_eq!(
        owner.acknowledge_outcome(operation, wrong),
        Err(OperationError::OutcomeUncertain)
    );
    assert_pending_settlement_state(&owner, operation, other, FenceReason::UnresolvedReservation);
    assert_eq!(
        owner.settle(operation, wrong),
        Err(OperationError::OutcomeUncertain)
    );
    assert_pending_settlement_state(&owner, operation, other, FenceReason::OutcomeUncertain);
    assert!(owner.known_settlement.is_none());
    assert!(owner.unconfirmed_outcome.is_none());
    assert_eq!(
        owner.settle(operation, correct),
        Ok(Execution::Committed(correct))
    );
    assert_terminal_settlement_state(&owner, operation, other, correct);
    Ok(())
}

/// Exercise nested mandatory validation beyond public constructors. A bad
/// baseline does not influence aggregate or span comparisons.
/// # Errors
/// Propagate refusal of healthy neighbors.
/// # Panics
/// Fails if a nested projection can smuggle an invalid field into a checked pair.
#[test]
fn rate_construction_rechecks_the_nested_fields() -> Result<(), Box<dyn Error>> {
    let (_, step, _other): (JournalHeader, ClockOperation, ClockOperation) = settlement_inputs()?;
    let active: ActiveRateSpan = ActiveRateSpan::new(3, 4)?;
    let monotonic: MonotonicRateSpan = MonotonicRateSpan::new(11, 19)?;
    let terms: RateInterval = RateInterval::new(active, monotonic, -0.5, 0.125)?;
    let id: OperationId = step.id();
    let guard: CurrentGuard = step.expected_guard();
    let request: ClockOperation = ClockOperation::rate(id, guard, terms)?;
    let invalid: RateInterval = RateInterval {
        baseline_bits: f64::INFINITY.to_bits(),
        ..terms
    };
    let broken: ClockOperation = ClockOperation {
        change: ClockChange::Rate(invalid),
        ..request
    };
    assert_eq!(
        ClockOperation::rate(id, guard, invalid),
        Err(ValidationError)
    );
    assert_eq!(RateDelivery::new(request, invalid), Err(ValidationError));
    assert_eq!(RateDelivery::new(broken, terms), Err(ValidationError));
    let bounds: RateBounds = RateBounds { start: 3, end: 3 };
    assert_eq!(
        RateInterval::new(ActiveRateSpan(bounds), monotonic, -0.5, 0.125),
        Err(ValidationError)
    );
    assert_eq!(
        RateInterval::new(active, MonotonicRateSpan(bounds), -0.5, 0.125),
        Err(ValidationError)
    );
    assert_eq!(
        RateDelivery::new(request, terms)?.achieved_for(request),
        Ok(terms)
    );
    Ok(())
}
