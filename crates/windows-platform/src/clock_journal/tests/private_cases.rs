// SPDX-License-Identifier: GPL-2.0-only
//! Private settlement controls with checked values and normally reserved entries.
//!
//! Fixed two-record storage models successful durability without native I/O.
//! The backend refuses authority and effects; neither settlement nor recovery
//! may consult it. Tests inspect private entries but never construct or mutate them.

use std::error::Error;

use super::{
    AuthorityUnavailable, ClockOperation, Correction100ns, CurrentAuthority, CurrentGuard,
    EffectAttempt, EffectResult, Execution, FenceReason, InstallationId, JournalEntry,
    JournalHeader, JournalLimits, JournalOwner, JournalRecord, JournalStorage, KnownOutcome,
    NoEffectReason, OperationError, OperationId, ReadFailure, WriteFailure,
};

/// An append-only two-slot journal with a checked immutable header.
struct TwoRecordStorage {
    /// Original provisioned limits and installation, never replaced during recovery.
    header: JournalHeader,
    /// Contiguous retained prefix, with every later slot absent.
    records: [Option<JournalRecord>; 2],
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
    /// A full two-slot journal returns `NoWrite` without changing either slot.
    fn append_and_sync(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        let slot: &mut Option<JournalRecord> = self
            .records
            .iter_mut()
            .find(|slot: &&mut Option<JournalRecord>| slot.is_none())
            .ok_or(WriteFailure::NoWrite)?;
        *slot = Some(record);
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
    let mut owner: Owner = JournalOwner::recover(
        TwoRecordStorage {
            header,
            records: [None; 2],
        },
        RefusingBackend {
            guard_reads: 0,
            effect_attempts: 0,
        },
        header.installation(),
    )?;
    let charge: u64 = owner.check_capacity(operation)?;
    owner.reserve(operation, charge)?;
    Ok(owner)
}

/// Construct the checked header and distinct operations used by both controls.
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

/// Mismatched settlement stays charged and unknown; matching settlement remains useful.
///
/// # Panics
/// Fails for terminal success under another operation, refunded authority,
/// altered pending content, an absent durable record or any backend invocation.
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
    let no_effect: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
    let mismatched_setup: std::thread::Result<Result<Owner, Box<dyn Error>>> =
        std::panic::catch_unwind(move || pending_owner(header, reserved));
    assert!(mismatched_setup.is_ok());
    let mismatched_setup: Result<Owner, Box<dyn Error>> =
        mismatched_setup.map_err(|_| "pending-owner setup unwound")?;
    assert!(mismatched_setup.is_ok());
    let mut mismatched: Owner = mismatched_setup?;
    assert_eq!(mismatched.status().gross_charge_100ns(), 15);
    assert_eq!(mismatched.status().operation_count(), 1);
    assert_eq!(mismatched.status().record_count(), 1);
    assert_eq!(
        mismatched.status().fence(),
        Some(FenceReason::UnresolvedReservation)
    );
    assert_eq!(
        mismatched.settle(other, no_effect),
        Err(OperationError::OutcomeUncertain)
    );
    assert_eq!(mismatched.status().gross_charge_100ns(), 15);
    assert_eq!(mismatched.status().operation_count(), 1);
    assert_eq!(mismatched.status().record_count(), 2);
    assert_eq!(
        mismatched.status().fence(),
        Some(FenceReason::OutcomeUncertain)
    );
    assert_eq!(mismatched.entries.len(), 1);
    assert_eq!(
        mismatched
            .entries
            .first()
            .map(|entry: &JournalEntry| (entry.operation, entry.outcome)),
        Some((reserved, None))
    );
    assert_eq!(
        mismatched.storage.records,
        [
            Some(JournalRecord::Reserved(reserved)),
            Some(JournalRecord::Outcome {
                operation: other,
                outcome: no_effect,
            }),
        ]
    );
    assert_eq!(
        mismatched.replay(reserved),
        Err(OperationError::UnknownOutcome)
    );
    assert_eq!(mismatched.replay(other), Ok(None));
    assert_eq!(mismatched.backend.guard_reads, 0);
    assert_eq!(mismatched.backend.effect_attempts, 0);

    let matching_setup: std::thread::Result<Result<Owner, Box<dyn Error>>> =
        std::panic::catch_unwind(move || pending_owner(header, reserved));
    assert!(matching_setup.is_ok());
    let matching_setup: Result<Owner, Box<dyn Error>> =
        matching_setup.map_err(|_| "pending-owner setup unwound")?;
    assert!(matching_setup.is_ok());
    let mut matching: Owner = matching_setup?;
    assert_eq!(
        matching.settle(reserved, no_effect),
        Ok(Execution::Committed(no_effect))
    );
    assert_eq!(matching.status().gross_charge_100ns(), 15);
    assert_eq!(matching.status().operation_count(), 1);
    assert_eq!(matching.status().record_count(), 2);
    assert_eq!(matching.status().fence(), None);
    assert_eq!(
        matching.storage.records,
        [
            Some(JournalRecord::Reserved(reserved)),
            Some(JournalRecord::Outcome {
                operation: reserved,
                outcome: no_effect,
            }),
        ]
    );
    assert_eq!(
        matching.replay(reserved),
        Ok(Some(Execution::Replayed(no_effect)))
    );
    assert_eq!(matching.backend.guard_reads, 0);
    assert_eq!(matching.backend.effect_attempts, 0);
    Ok(())
}
