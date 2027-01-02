// SPDX-License-Identifier: GPL-2.0-only
//! The bounded ordinary joined receipt to persistent Core publication path.

use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(any(windows, all(test, target_os = "linux")))]
use super::AcquisitionBoundary;
use super::{
    ActivePower, JoinedRead, ManagedProtectedHistory, ManagedReceivingContext,
    ProtectedReceiptAdmission, ReceivedOrdinaryReceipt, ReceivingGuards, check_receiving_power,
};
#[cfg(any(windows, all(test, target_os = "linux")))]
use crate::clock_capture::NativeCaptureExtent;
use crate::nts_ke_experiment::managed_preview::{ManagedProtectedReceipt, MeasuredReceipt};
use crate::nts_ke_experiment::power_target::PowerObservationGuard;
use crate::{ConditionalQuality, quality::evaluate_protected_quality};

pub(super) mod mapping;
mod source;
use mapping::HistoryMappingRevision;
#[cfg(test)]
pub(in crate::nts_ke_experiment) use mapping::ReferenceTurn;
use mapping::{
    CalendarGap, HistoryClock, HistoryDeclaration, HistoryMapping, HistoryMappingLease,
    ReceiptValidity,
};
pub(in crate::nts_ke_experiment) use mapping::{
    ClockDisposition, HistoryClockClosing, HistoryMappingGuard,
};
pub(crate) use source::{CatalogueBinding, SourceAttempt, SourceHistory};
use source::{HistoryDraft, HistorySample, PreparedSourceAppend};
pub use source::{ProtectedSeriesEvidence, ProtectedSeriesInput};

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
    edge: PublicationRead,
) -> Result<Instant, ProtectedReceiptAdmission> {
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
    Ok(now)
}

/// A withheld fit retains its original allocation identity without custody.
/// Only a confirmed movement permits both numerical coordinates to change.
enum RetiredChart {
    /// The event advanced only the mapping revision.
    Calendar(std::sync::Weak<HistoryClock>),
    /// The measured chart issued the successor, possibly retired by one event.
    Movement(std::sync::Weak<HistoryClock>),
}

/// The original, immutable numerical inputs from the preparation decision.
struct Preparation<const N: usize> {
    /// Original policy and exchange allocations held through the final check.
    originals: [Arc<ManagedProtectedHistory>; N],
    /// Original pair opener. It fixes acquisition time but contributes no row.
    opener: Option<Arc<ManagedProtectedHistory>>,
    /// Checked span from the actual opening packet through the terminal.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    capture: NativeCaptureExtent,
    /// Original monotonic observation used for preparation.
    at: Instant,
    /// Expiry and calendar assessment in original contributor order.
    validity: [ReceiptValidity; N],
    /// Numerical assumptions retained from the original mapping.
    declaration: HistoryDeclaration,
    /// Revision of the very lease which supplied all originals.
    mapping: HistoryMappingRevision,
    /// Verified predecessor of a potential nonvoter on this pass.
    retired: Option<RetiredChart>,
}

impl<const N: usize> Preparation<N> {
    /// Name the first conflicting proposal, even if several warnings disagree.
    fn first_conflict(&self) -> Option<ProtectedReceiptAdmission> {
        self.validity
            .iter()
            .position(|entry: &ReceiptValidity| entry.leap == Err(CalendarGap::Conflict))
            .map(
                |contributor: usize| ProtectedReceiptAdmission::HistoryLeapConflict { contributor },
            )
    }
}

/// Observe the original guards and any provider witness at the controlled
/// Core and source effects without advancing time or taking custody.
/// # Panics
/// Fail if either effect can run outside any of its original guards.
#[cfg(all(test, any(windows, target_os = "linux")))]
fn assert_publication_custody(
    context: &ManagedReceivingContext,
    power: &ActivePower<'_>,
    mapping: &HistoryMappingLease,
    clock: &HistoryClock,
) {
    use std::sync::TryLockError;

    if let Some(provider) = &context.provider_witness {
        assert!(
            context.origin_ke.profile.get().is_some(),
            "KE retired before publication"
        );
        assert_eq!(
            provider.strong_count(),
            1,
            "provider retired before publication"
        );
    }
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
    assert!(clock.in_use(), "shared clock released before publication");
}

/// Check every contributor at one common guarded instant, including the oldest.
/// # Errors
/// Preserve any original deadline, calendar, capture, mapping or age refusal.
fn check_contributors<const N: usize>(
    receipts: &[&ReceivedOrdinaryReceipt; N],
    mapping: &HistoryMapping,
    now: Instant,
    deadline: Instant,
) -> Result<[ReceiptValidity; N], ProtectedReceiptAdmission> {
    let mut values: [ReceiptValidity; N] = [ReceiptValidity {
        through: now,
        leap: Err(CalendarGap::MissingTimestamp),
    }; N];
    for (receipt, validity) in receipts.iter().zip(&mut values) {
        let read: JoinedRead =
            JoinedRead::at(Arc::clone(&receipt.history), now).map_err(|(_, refusal)| refusal)?;
        *validity = mapping.check_contributor(&read, deadline, receipt.admission())?;
    }
    Ok(values)
}

/// Require current authority over every original, including a pair opener
/// which supplies only the acquisition boundary. Reuse this order at closing.
/// # Errors
/// Reject a missing contributor or a stale or foreign receipt.
fn lock_acquisition<'a>(
    context: &'a ManagedReceivingContext,
    opener: Option<&ManagedProtectedHistory>,
    originals: &[Arc<ManagedProtectedHistory>],
) -> Result<ReceivingGuards<'a>, ProtectedReceiptAdmission> {
    let (first, later): (&ManagedProtectedHistory, &[Arc<ManagedProtectedHistory>]) =
        if let Some(first) = opener {
            (first, originals)
        } else {
            let (head, tail): (
                &Arc<ManagedProtectedHistory>,
                &[Arc<ManagedProtectedHistory>],
            ) = originals
                .split_first()
                .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?;
            (head, tail)
        };
    let guards: ReceivingGuards<'a> = context.lock_for_originals(first, later)?;
    if guards
        .policy
        .retained()
        .calendar()
        .map_err(ProtectedReceiptAdmission::SourcePolicy)?
        .is_some_and(|required: &mapping::CalendarBarrier| -> bool {
            required.protects(first.history().captures()[0].monotonic())
        })
    {
        return Err(ProtectedReceiptAdmission::HistoryCalendar);
    }
    Ok(guards)
}

/// Check the original mapping, custody and full span before doing Core arithmetic.
/// No protected numerical effect runs during this first decision.
/// # Errors
/// Preserve original power, Stop, policy, mapping, calendar or lifetime refusal.
fn prepare_inputs<const N: usize>(
    context: &ManagedReceivingContext,
    power: &ActivePower<'_>,
    attempt: &mut SourceAttempt<'_>,
    opener: Option<&ReceivedOrdinaryReceipt>,
    receipts: &[&ReceivedOrdinaryReceipt; N],
    lease: &HistoryMappingLease,
) -> Result<Preparation<N>, ProtectedReceiptAdmission> {
    let terminal: &ReceivedOrdinaryReceipt = match (opener, receipts.as_slice()) {
        (None, [only]) if only.history.is_single() => {
            check_processing_order([only])?;
            only
        }
        (Some(first), [last]) if !first.history.is_single() => {
            super::check_joined_series(
                [first.history.as_ref(), last.history.as_ref()],
                [first.observed_at, last.observed_at],
            )?;
            last
        }
        (None, [first, middle, last]) => {
            check_series([first, middle, last])?;
            last
        }
        _ => return Err(ProtectedReceiptAdmission::ForeignReceipt),
    };
    attempt.observe(
        terminal
            .observed_at
            .ok_or(ProtectedReceiptAdmission::Deadline)?,
    )?;
    let originals: [Arc<ManagedProtectedHistory>; N] =
        receipts.map(|r: &ReceivedOrdinaryReceipt| Arc::clone(&r.history));
    let power_guard: PowerObservationGuard<'_> = power.lock_observed(&context.scope);
    check_receiving_power(power_guard.observation())?;
    let opening: Option<Arc<ManagedProtectedHistory>> =
        opener.map(|first: &ReceivedOrdinaryReceipt| Arc::clone(&first.history));
    let guards: ReceivingGuards<'_> = lock_acquisition(context, opening.as_deref(), &originals)?;
    let mapping_guard: HistoryMappingGuard<'_> = lease.lock(guards.policy.retained())?;
    let mapping: &HistoryMapping = mapping_guard.evidence()?;
    let previous: Option<Arc<HistoryClock>> = attempt.previous_clock();
    let barrier: Option<&mapping::CalendarBarrier> = guards
        .policy
        .retained()
        .calendar()
        .map_err(ProtectedReceiptAdmission::SourcePolicy)?;
    let prior: Option<std::sync::RwLockReadGuard<'_, ClockDisposition>> =
        mapping_guard.predecessor(previous.as_ref(), barrier)?;
    let chart = mapping.declaration().clock.read()?;
    let at: Instant = read_under_guards(context, attempt, PublicationRead::Preparation)?;
    let validity: [ReceiptValidity; N] =
        check_contributors(receipts, mapping, at, context.deadline)?;
    // A pair publishes just its terminal. Preserve its guarded mapping and
    // age refusals before checking the noncontributing opener's native span.
    // Require the original boundary before either a measured proposal or
    // a checked absence can reach Core. A refusal still spends the attempt.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    let capture: NativeCaptureExtent = match opener {
        Some(first) => ordered_extent([first, terminal])?,
        None => ordered_extent(*receipts)?,
    };
    #[cfg(any(windows, all(test, target_os = "linux")))]
    if let Some(previous) = context.preceding_capture {
        let prefix: AcquisitionBoundary = previous?;
        check_handoff(prefix.extent, capture)?;
        prefix.joined?;
    }
    let inputs: Preparation<N> = Preparation {
        originals,
        opener: opening,
        #[cfg(any(windows, all(test, target_os = "linux")))]
        capture,
        at,
        validity,
        declaration: mapping.declaration().clone(),
        mapping: mapping_guard.retain_revision(),
        // The locked predecessor proved the exact issuance, including when
        // the next calendar retired it before this position could measure.
        retired: match (prior.as_deref(), previous.as_ref()) {
            (Some(held), Some(original)) if held.issued_successor() => {
                Some(RetiredChart::Movement(Arc::downgrade(original)))
            }
            (Some(_), _) => barrier.map(|event: &mapping::CalendarBarrier| {
                RetiredChart::Calendar(event.retired.clone())
            }),
            (None, _) => None,
        },
    };
    attempt.check_continuity(&inputs, &guards, at)?;
    drop(chart);
    drop(prior);
    drop(mapping_guard);
    drop(guards);
    drop(power_guard);
    Ok(inputs)
}

/// Project the actual original's checked conditional arithmetic outside the live
/// gates. The result stays bound to the same original, with no current authority.
/// # Errors
/// Refuse absent or invalid arithmetic and quality inputs before preparing Core.
fn prepare_sample(
    receipt: &ReceivedOrdinaryReceipt,
    declaration: &HistoryDeclaration,
) -> Result<HistorySample, ProtectedReceiptAdmission> {
    let delay: Duration = receipt
        .acceptance_to_join
        .ok_or(ProtectedReceiptAdmission::Deadline)?;
    let projected: ManagedProtectedReceipt = ManagedProtectedReceipt::project(
        Arc::clone(&receipt.history),
        ProtectedReceiptAdmission::MappingUnavailable,
        None,
        Some(delay),
        #[cfg(windows)]
        None,
    );
    let measured: MeasuredReceipt<'_> =
        projected.conditional_measurement(Some(declaration.clock.profile));
    let quality: ConditionalQuality<'_, ManagedProtectedReceipt> =
        evaluate_protected_quality(measured, &declaration.quality)
            .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?;
    Ok(HistorySample {
        phase: quality.nominal_phase(),
        half: time_core::FixturePeerHalfDelay::new(
            quality.adjusted_delay_seconds() / 2.0,
            quality.peer_distance_seconds(),
        )
        .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?,
        peer_distance: quality.peer_distance_seconds(),
        projection: time_core::FixtureProjectionTerms::new(
            quality.root_delay_seconds() / 2.0,
            quality.root_dispersion_seconds(),
            declaration.skew,
        )
        .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics),
    })
}

/// Verify that the individually received originals belong to one
/// chronological acquisition before making any numerical proposal.
/// # Errors
/// Reject substituted, reordered or repeated exchanges and incompatible clocks.
fn check_series<const N: usize>(
    receipts: [&ReceivedOrdinaryReceipt; N],
) -> Result<(), ProtectedReceiptAdmission> {
    check_processing_order(receipts)?;
    check_capture_order(receipts)
}

/// Use the joined reads from the original take even without a mapping.
/// # Errors
/// Refuse processing before terminal commit, reordering or substituted originals.
fn check_processing_order<const N: usize>(
    receipts: [&ReceivedOrdinaryReceipt; N],
) -> Result<(), ProtectedReceiptAdmission> {
    super::check_joined_series(
        receipts.map(|receipt: &ReceivedOrdinaryReceipt| receipt.history.as_ref()),
        receipts.map(|receipt: &ReceivedOrdinaryReceipt| receipt.observed_at),
    )
}

/// Compare original jobs linked by a catalogue or the same committed clock. Each member
/// already checked both settings reads. A contradiction across the boundary
/// invalidates this handoff even when packet and job coordinates remain ordered.
/// Check packet order first, independently of the enclosing job readings.
/// # Errors
/// Keep the earliest broken prefix. Reject missing or mixed observations.
#[cfg(any(windows, all(test, target_os = "linux")))]
fn check_handoff(
    prior: NativeCaptureExtent,
    current: NativeCaptureExtent,
) -> Result<(), ProtectedReceiptAdmission> {
    prior
        .check_successor(current)
        .map_err(super::capture_refusal)?;
    match (prior.job_brackets(), current.job_brackets()) {
        (Some(earlier), Some(later)) => {
            if earlier.adjustment != later.adjustment {
                return Err(ProtectedReceiptAdmission::NativeAdjustmentChanged);
            }
            earlier.brackets[1]
                .check_successor(later.brackets[0])
                .map_err(super::capture_refusal)
        }
        // Portable packet-only controls do not model either Windows job.
        #[cfg(test)]
        (None, None) => Ok(()),
        _ => Err(ProtectedReceiptAdmission::ForeignReceipt),
    }
}

#[cfg(any(windows, all(test, target_os = "linux")))]
impl super::GuardedReceiving<'_> {
    /// Retain the native span and joined processing order independently.
    /// A later source can report ordered captures even when an early guarded
    /// read prevents further publication on this chart. Transfer no lease or vote.
    /// # Errors
    /// Preserve a broken link or invalid internal boundary on this chart.
    pub(in crate::nts_ke_experiment) fn catalogue_capture(
        &self,
        [first, middle, last]: [&ReceivedOrdinaryReceipt; 3],
    ) -> Result<AcquisitionBoundary, ProtectedReceiptAdmission> {
        let prior: Result<(), ProtectedReceiptAdmission> =
            if let Some(previous) = self.context.preceding_capture {
                let prefix: AcquisitionBoundary = previous?;
                let opening: NativeCaptureExtent = first
                    .native_capture()
                    .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?;
                check_handoff(prefix.extent, opening)?;
                prefix.joined
            } else {
                Ok(())
            };
        let receipts: [&ReceivedOrdinaryReceipt; 3] = [first, middle, last];
        Ok(AcquisitionBoundary {
            extent: ordered_extent(receipts)?,
            joined: prior.and_then(|()| check_processing_order(receipts)),
        })
    }
}

/// Join only the checked spans of the supplied originals, in receipt order.
/// # Errors
/// Refuse an absent extent, a reversed interior or incompatible frequencies.
#[cfg(any(windows, all(test, target_os = "linux")))]
fn ordered_extent<const N: usize>(
    receipts: [&ReceivedOrdinaryReceipt; N],
) -> Result<NativeCaptureExtent, ProtectedReceiptAdmission> {
    let [first, rest @ ..] = receipts.as_slice() else {
        return Err(ProtectedReceiptAdmission::ForeignReceipt);
    };
    let mut extent: NativeCaptureExtent = first
        .native_capture()
        .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?;
    for receipt in rest {
        let next: NativeCaptureExtent = receipt
            .native_capture()
            .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?;
        extent = extent.join(next).map_err(super::capture_refusal)?;
    }
    Ok(extent)
}

/// Confirm native continuity on already identified originals, before Core.
/// # Errors
/// Refuse missing, reversed or inconsistent native spans.
fn check_capture_order<const N: usize>(
    receipts: [&ReceivedOrdinaryReceipt; N],
) -> Result<(), ProtectedReceiptAdmission> {
    #[cfg(any(windows, all(test, target_os = "linux")))]
    ordered_extent(receipts)?;
    Ok(())
}

/// Publish a complete numerical association under the closing gates and
/// never install just its warmup. Every input must still be measurable.
/// # Errors
/// Preserve all earlier refusals and retain the previous epoch on any failure.
/// # Panics
/// The controlled observer refuses publication outside the original guards.
fn commit_originals<const N: usize>(
    receipts: &[&ReceivedOrdinaryReceipt; N],
    inputs: &Preparation<N>,
    context: &ManagedReceivingContext,
    power: &ActivePower<'_>,
    attempt: &mut SourceAttempt<'_>,
    lease: &HistoryMappingLease,
) -> Result<[ReceiptValidity; N], ProtectedReceiptAdmission> {
    let Some((terminal, _)) = inputs.originals.split_last() else {
        return Err(ProtectedReceiptAdmission::ForeignReceipt);
    };
    let mut draft: HistoryDraft<N> = attempt.prepare(receipts, inputs)?;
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
    let guards: ReceivingGuards<'_> =
        lock_acquisition(context, inputs.opener.as_deref(), &inputs.originals)?;
    if !lease.same_issuer(closing_lease) {
        return Err(ProtectedReceiptAdmission::ForeignMapping);
    }
    if lease.revision() != closing_lease.revision() {
        return Err(ProtectedReceiptAdmission::MappingWithdrawn);
    }
    let mapping_guard: HistoryMappingGuard<'_> = closing_lease.lock(guards.policy.retained())?;
    let mapping: &HistoryMapping = mapping_guard.evidence()?;
    if !mapping_guard.on_clock(&inputs.declaration.clock) {
        return Err(ProtectedReceiptAdmission::ForeignMapping);
    }
    let previous: Option<Arc<HistoryClock>> = attempt.previous_clock();
    let barrier: Option<&mapping::CalendarBarrier> = guards
        .policy
        .retained()
        .calendar()
        .map_err(ProtectedReceiptAdmission::SourcePolicy)?;
    let prior: Option<std::sync::RwLockReadGuard<'_, ClockDisposition>> =
        mapping_guard.predecessor(previous.as_ref(), barrier)?;
    let chart = inputs.declaration.clock.read()?;
    let closing: Instant = read_under_guards(context, attempt, PublicationRead::Closing)?;
    let validated: [ReceiptValidity; N] =
        check_contributors(receipts, mapping, closing, context.deadline)?;
    if validated != inputs.validity {
        return Err(ProtectedReceiptAdmission::MappingValidity);
    }
    attempt.check_continuity(inputs, &guards, closing)?;
    pending.commit_at(
        closing,
        mapping.declaration().precision,
        #[cfg(all(test, any(windows, target_os = "linux")))]
        || assert_publication_custody(context, power, closing_lease, &inputs.declaration.clock),
    )?;
    attempt.publish(
        draft,
        terminal,
        closing,
        &mapping_guard,
        #[cfg(all(test, any(windows, target_os = "linux")))]
        || assert_publication_custody(context, power, closing_lease, &inputs.declaration.clock),
    )?;
    drop(chart);
    drop(prior);
    drop(mapping_guard);
    drop(guards);
    drop(power_guard);
    Ok(validated)
}

/// Publish a single terminal, a terminal with its pair opener or a complete triplet.
/// A missing lease or prior individual refusal preserves all receiving facts.
/// Keep missing-stamp dispositions and distinguish a definite group refusal
/// from the independent check of whether that group can sit out a comparison.
pub(in crate::nts_ke_experiment) fn finish_originals<const N: usize>(
    opener: Option<&ReceivedOrdinaryReceipt>,
    receipts: [&mut ReceivedOrdinaryReceipt; N],
    context: &ManagedReceivingContext,
    power: &ActivePower<'_>,
    attempt: &mut SourceAttempt<'_>,
) {
    let mut missing: bool = false;
    for original in &receipts {
        match original.admission() {
            ProtectedReceiptAdmission::MappingUnavailable => {}
            ProtectedReceiptAdmission::PeerTimestampUnavailable if N == 3 => missing = true,
            _ => return,
        }
    }
    let borrowed: [&ReceivedOrdinaryReceipt; N] = receipts
        .each_ref()
        .map(|receipt: &&mut ReceivedOrdinaryReceipt| &**receipt);
    if missing {
        attempt.record_unmeasured(&borrowed, |slot: &mut SourceAttempt<'_>| {
            let lease: &HistoryMappingLease = context
                .history_mapping
                .as_ref()
                .ok_or(ProtectedReceiptAdmission::MappingUnavailable)?;
            prepare_inputs(context, power, slot, None, &borrowed, lease)
        });
        return;
    }
    let Some(lease): Option<&HistoryMappingLease> = context.history_mapping.as_ref() else {
        if N == 3 {
            attempt.note_missing_mapping();
        }
        return;
    };
    let prepared: Result<Preparation<N>, ProtectedReceiptAdmission> =
        prepare_inputs(context, power, attempt, opener, &borrowed, lease);
    match prepared.and_then(|inputs: Preparation<N>| {
        if let Some(conflict) = inputs.first_conflict() {
            if N == 3 {
                attempt.record_unmeasured(&borrowed, |_| Ok(inputs));
            }
            return Err(conflict);
        }
        commit_originals(&borrowed, &inputs, context, power, attempt, lease)
    }) {
        Ok(validated) => {
            for (receipt, validity) in receipts.into_iter().zip(validated) {
                receipt.set_history_admission(
                    ProtectedReceiptAdmission::HistoryCommitted,
                    validity.leap.ok(),
                );
            }
        }
        Err(reason) => {
            for receipt in receipts {
                receipt.set_history_admission(reason, None);
            }
        }
    }
}
