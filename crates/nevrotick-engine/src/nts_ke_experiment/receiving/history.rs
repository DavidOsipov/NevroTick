// SPDX-License-Identifier: GPL-2.0-only
//! The bounded ordinary joined receipt to persistent Core publication path.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{
    ActivePower, JoinedRead, ManagedProtectedHistory, ManagedReceivingContext,
    ProtectedReceiptAdmission, ReceivedOrdinaryReceipt, ReceivingGuards, check_receiving_power,
};
use crate::nts_ke_experiment::managed_preview::{ManagedProtectedReceipt, MeasuredReceipt};
use crate::nts_ke_experiment::power_target::PowerObservationGuard;
use crate::{ConditionalQuality, quality::evaluate_protected_quality};

pub(super) mod mapping;
mod source;
use mapping::{HistoryDeclaration, HistoryMapping, HistoryMappingGuard, HistoryMappingLease};
use source::{HistoryDraft, HistorySample, PreparedSourceAppend};
pub(crate) use source::{SourceAttempt, SourceHistory};

/// The two fresh observations on the original publication path.
#[derive(Clone, Copy)]
enum PublicationRead {
    /// The observation before numerical preparation begins.
    Preparation,
    /// The observation immediately preceding the guarded commit decision.
    Closing,
}

/// Read the original monotonic domain under current custody and remember even
/// an expired observation. A future invocation cannot move its floor backward.
/// # Errors
/// Refuse reversed or expired time without replacing the greatest earlier read.
fn read_under_guards(
    context: &ManagedReceivingContext,
    attempt: &mut SourceAttempt<'_>,
    original: &Arc<ManagedProtectedHistory>,
    edge: PublicationRead,
) -> Result<JoinedRead, ProtectedReceiptAdmission> {
    #[cfg(test)]
    let now: Instant = match context.history_publication_reads {
        Some([prepare, close]) => match edge {
            PublicationRead::Preparation => prepare,
            PublicationRead::Closing => close,
        },
        None => Instant::now(),
    };
    #[cfg(not(test))]
    let now: Instant = match edge {
        PublicationRead::Preparation | PublicationRead::Closing => Instant::now(),
    };
    attempt.observe(now)?;
    if now >= context.deadline {
        return Err(ProtectedReceiptAdmission::Deadline);
    }
    JoinedRead::at(Arc::clone(original), now).map_err(|(_, refusal)| refusal)
}

/// The original, immutable numerical inputs from the preparation decision.
struct Preparation {
    /// Original monotonic observation used for preparation.
    at: Instant,
    /// Inclusive end of the original sample's eligibility.
    through: Instant,
    /// Numerical assumptions retained from the original mapping.
    declaration: HistoryDeclaration,
}

/// Observe the four actual original mutexes at the controlled Core and source
/// effects without advancing time, withdrawing evidence or taking custody.
/// # Panics
/// Fail if either effect can run outside any of its original guards.
#[cfg(all(test, any(windows, target_os = "linux")))]
fn assert_publication_custody(
    context: &ManagedReceivingContext,
    power: &ActivePower<'_>,
    mapping: &HistoryMappingLease,
) {
    use std::sync::TryLockError;

    assert!(
        power.receiving_gate_is_held(),
        "power gate released before publication"
    );
    assert!(matches!(
        context.scope.stopped.try_lock(),
        Err(TryLockError::WouldBlock)
    ));
    assert!(matches!(
        context.definition.lock(),
        Err(crate::SourcePolicyError::Contended)
    ));
    assert!(
        mapping.gate_is_held(),
        "mapping gate released before publication"
    );
}

/// Check the original mapping, custody and full span before doing Core arithmetic.
/// No protected numerical effect runs during this first decision.
/// # Errors
/// Preserve original power, Stop, policy, mapping, calendar or lifetime refusal.
fn prepare_inputs(
    context: &ManagedReceivingContext,
    power: &ActivePower<'_>,
    attempt: &mut SourceAttempt<'_>,
    original: &Arc<ManagedProtectedHistory>,
    lease: &HistoryMappingLease,
) -> Result<Preparation, ProtectedReceiptAdmission> {
    let power_guard: PowerObservationGuard<'_> = power.lock_observed(&context.scope);
    check_receiving_power(power_guard.observation())?;
    let guards: ReceivingGuards<'_> = context.lock_for_originals(original, &[])?;
    let mapping_guard: HistoryMappingGuard<'_> = lease.lock()?;
    let mapping: &HistoryMapping = mapping_guard.evidence()?;
    let read: JoinedRead =
        read_under_guards(context, attempt, original, PublicationRead::Preparation)?;
    let through: Instant = mapping.valid_through(&read, context.deadline)?;
    let declaration: HistoryDeclaration = *mapping.declaration();
    drop(mapping_guard);
    drop(guards);
    drop(power_guard);
    Ok(Preparation {
        at: read.observed_at,
        through,
        declaration,
    })
}

/// Project the actual original's checked conditional arithmetic outside the live
/// gates. The result stays bound to the same original, with no current authority.
/// # Errors
/// Refuse absent or invalid arithmetic and quality inputs before preparing Core.
fn prepare_sample(
    original: &Arc<ManagedProtectedHistory>,
    delay: Duration,
    input: &Preparation,
    lease: &HistoryMappingLease,
) -> Result<HistorySample, ProtectedReceiptAdmission> {
    let projected: ManagedProtectedReceipt = ManagedProtectedReceipt::project(
        Arc::clone(original),
        ProtectedReceiptAdmission::MappingUnavailable,
        Some(delay),
        #[cfg(windows)]
        None,
    );
    let declaration: &HistoryDeclaration = &input.declaration;
    let measured: MeasuredReceipt<'_> =
        projected.conditional_measurement(Some(declaration.profile));
    let quality: ConditionalQuality<'_, ManagedProtectedReceipt> =
        evaluate_protected_quality(measured, &declaration.quality)
            .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?;
    Ok(HistorySample {
        phase: quality.nominal_phase(),
        peer_distance: quality.peer_distance_seconds(),
        root_terms: [
            quality.root_delay_seconds(),
            quality.root_dispersion_seconds(),
        ],
        precision: declaration.precision,
        skew: declaration.skew,
        clock_generation: declaration.clock_generation,
        mapping_generation: lease.revision(),
        path_generation: declaration.path_generation,
        prepared_at: input.at,
        valid_through: input.through,
    })
}

/// Consume the actual original and install one new association's first row
/// while all four original guards remain held. The previous committed epoch
/// is inaccessible for mutation until the staged Core append succeeds.
/// # Errors
/// Preserve every earlier refusal. A later refusal leaves prior history and
/// its admission instant unchanged, including after the Core draft is prepared.
/// # Panics
/// The controlled observation refuses any effect outside its original guards.
fn commit_original(
    receipt: &ReceivedOrdinaryReceipt,
    context: &ManagedReceivingContext,
    power: &ActivePower<'_>,
    attempt: &mut SourceAttempt<'_>,
    lease: &HistoryMappingLease,
) -> Result<(), ProtectedReceiptAdmission> {
    let original: &Arc<ManagedProtectedHistory> = &receipt.history;
    let observed: Instant = receipt
        .observed_at
        .ok_or(ProtectedReceiptAdmission::Deadline)?;
    attempt.observe(observed)?;
    let delay: Duration = receipt
        .acceptance_to_join
        .ok_or(ProtectedReceiptAdmission::Deadline)?;
    let inputs: Preparation = prepare_inputs(context, power, attempt, original, lease)?;
    let sample: HistorySample = prepare_sample(original, delay, &inputs, lease)?;
    let mut draft: HistoryDraft = attempt.prepare(original, &sample)?;
    let pending: PreparedSourceAppend<'_> = draft.stage()?;

    #[cfg(test)]
    lease.before_publish();
    #[cfg(test)]
    let closing_lease: &HistoryMappingLease =
        context.history_closing_mapping.as_ref().unwrap_or(lease);
    #[cfg(not(test))]
    let closing_lease: &HistoryMappingLease = lease;

    let power_guard: PowerObservationGuard<'_> = power.lock_observed(&context.scope);
    check_receiving_power(power_guard.observation())?;
    let guards: ReceivingGuards<'_> = context.lock_for_originals(original, &[])?;
    if !lease.same_issuer(closing_lease) {
        return Err(ProtectedReceiptAdmission::ForeignMapping);
    }
    if lease.revision() != closing_lease.revision() {
        return Err(ProtectedReceiptAdmission::MappingWithdrawn);
    }
    let mapping_guard: HistoryMappingGuard<'_> = closing_lease.lock()?;
    let mapping: &HistoryMapping = mapping_guard.evidence()?;
    let read: JoinedRead = read_under_guards(context, attempt, original, PublicationRead::Closing)?;
    if mapping.valid_through(&read, context.deadline)? != inputs.through {
        return Err(ProtectedReceiptAdmission::MappingValidity);
    }
    pending.commit_at(
        read.observed_at,
        mapping.declaration().precision,
        #[cfg(all(test, any(windows, target_os = "linux")))]
        || assert_publication_custody(context, power, closing_lease),
    )?;
    attempt.publish(
        draft,
        original,
        read.observed_at,
        #[cfg(all(test, any(windows, target_os = "linux")))]
        || assert_publication_custody(context, power, closing_lease),
    )?;
    drop(mapping_guard);
    drop(guards);
    drop(power_guard);
    Ok(())
}

/// Finish the ordinary selected terminal receipt at its original joined boundary.
/// A missing supplier stays unmapped; earlier receiving refusals stay historical.
pub(in crate::nts_ke_experiment) fn finish_terminal(
    receipt: &mut ReceivedOrdinaryReceipt,
    context: &ManagedReceivingContext,
    power: &ActivePower<'_>,
    attempt: &mut SourceAttempt<'_>,
) {
    if receipt.admission() != ProtectedReceiptAdmission::MappingUnavailable {
        return;
    }
    let Some(lease): Option<&HistoryMappingLease> = context.history_mapping.as_ref() else {
        return;
    };
    let admission: ProtectedReceiptAdmission =
        match commit_original(receipt, context, power, attempt, lease) {
            Ok(()) => ProtectedReceiptAdmission::HistoryCommitted,
            Err(refusal) => refusal,
        };
    receipt.set_history_admission(admission);
}
