// SPDX-License-Identifier: GPL-2.0-only
//! Consume original, normally joined ordinary receipts before historical projection.

use std::sync::Arc;
use std::time::Instant;

#[cfg(windows)]
use windows_platform_native::ClockCoordinates;

use super::datagram::{ManagedProtectedHistory, PendingJoinedOrdinary};
use super::power_target::{ActivePower, ManagedPowerObservation};
use super::{Control, ScopeGuard, StopScope};
#[cfg(windows)]
use super::{ManagedClockRead, ProtectedTimingObservationRefusal, check_managed_clock_reads};
use crate::SourcePolicyError;
#[cfg(any(windows, all(test, target_os = "linux")))]
use crate::clock_capture::NativeCaptureExtent;
use crate::source_policy::{ConfiguredKePreview, KePreviewPolicyGuard, ProtectedReceiptPolicy};
#[cfg(windows)]
use crate::{
    ProtectedNativeCaptureRefusal, ProtectedNativeCaptureSpan, ProtectedNativeClockObservation,
};

#[cfg(test)]
mod fixture;
#[cfg(test)]
pub(super) use fixture::{FixtureLeap, FixtureMapping, FixtureMappingOwner};

/// What the original leap indicator establishes under the controlled calendar.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixtureLeapWarning {
    /// No warning was issued.
    Silent,
    /// The warning agrees with the signed event at the claim day's end.
    Corroborated,
    /// Coverage is absent at the possible month-end described by the warning.
    Uncovered,
}

/// The receiving decision for an original, joined ordinary protected receipt.
///
/// This disposition is separate from authenticated packet and cookie history.
#[non_exhaustive]
#[must_use = "retain the receiving decision beside the original receipt"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProtectedReceiptAdmission {
    /// Historical facts reached a diagnostic or abnormal route outside the managed join.
    NotEvaluated,
    /// The actual acquisition scope stopped or lost its control gate.
    ControlUnavailable,
    /// Delivery invalidated the original power binding before receipt transfer.
    PowerInvalidated,
    /// The original power binding could not be observed at receipt transfer.
    PowerUnavailable,
    /// The receipt does not carry this invocation's original authority.
    ForeignReceipt,
    /// The original acceptance, commit and final read fail the lifetime bound.
    Deadline,
    /// The live source or endpoint policy refused receiving.
    SourcePolicy(SourcePolicyError),
    /// The original Windows presentation or adjustment observations refused timing use.
    #[cfg(windows)]
    ClockObservations(ProtectedTimingObservationRefusal),
    /// This receipt lacks a usable span of original Windows packet captures.
    #[cfg(windows)]
    NativeCaptures(ProtectedNativeCaptureRefusal),
    /// A later original capture in this receipt has a lower Windows `FILETIME`.
    #[cfg(any(windows, test))]
    NativeFiletimeReversed,
    /// No qualified read-side mapping was available.
    MappingUnavailable,
    /// The controlled supplier withdrew the original revision before receipt transfer.
    #[cfg(test)]
    MappingWithdrawn,
    /// The controlled supplier issued evidence for a different source definition.
    #[cfg(test)]
    ForeignMapping,
    /// An original capture edge or the guarded receiving time falls outside the mapping window.
    #[cfg(test)]
    MappingValidity,
    /// The controlled error exceeds the independent allowance.
    #[cfg(test)]
    MappingUncertainty,
    /// The original acceptance is too old under the controlled lifetime policy.
    #[cfg(test)]
    ReceiptAge,
    /// The controlled fixture received this original receipt exactly once.
    #[cfg(test)]
    FixtureHandoff,
    /// The controlled exchange retained a compatible claim and separate span knowledge.
    #[cfg(test)]
    FixtureLeapCompatible(FixtureLeapWarning, time_domain::LeapEventKnowledge),
    /// This fixture requires an explicit unsmeared declaration.
    #[cfg(test)]
    FixtureLeapUnknownScale,
    /// The original source declared a smeared scale.
    #[cfg(test)]
    FixtureLeapSmeared,
    /// Original peer timestamps cannot be reconciled with the declared fixture windows.
    #[cfg(test)]
    FixtureLeapPeerTime,
    /// The original nonzero claim has more than one possible UTC day.
    #[cfg(test)]
    FixtureLeapAmbiguousDay,
    /// The original warning conflicts with the controlled calendar or is unusable.
    #[cfg(test)]
    FixtureLeapClaimRefused,
    /// The full possible exchange crosses a known or possible uncovered event.
    #[cfg(test)]
    FixtureLeapCrossing,
    /// The full possible exchange touches the independently supplied inclusive guard.
    #[cfg(test)]
    FixtureLeapGuard,
}

/// An evaluated decision, or a checked original span awaiting the pair comparison.
enum ReceivingDecision {
    /// Only this disposition is available for the original receipt.
    Complete(ProtectedReceiptAdmission),
    /// Current guards accepted this receipt's native captures for comparison.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    CheckedSpan(NativeCaptureExtent),
}

/// One original ordinary history moved through the joined receiving decision.
#[must_use = "retain the joined receipt together with its receiving decision"]
pub(super) struct ReceivedOrdinaryReceipt {
    /// Original immutable facts, with neither a live policy owner nor a socket.
    history: Arc<ManagedProtectedHistory>,
    /// Decision evaluated exactly once during transfer at joined take.
    decision: ReceivingDecision,
}

impl ReceivedOrdinaryReceipt {
    /// Record the non-native disposition without manufacturing a capture span.
    fn with_admission(
        history: Arc<ManagedProtectedHistory>,
        admission: ProtectedReceiptAdmission,
    ) -> Self {
        Self {
            history,
            decision: ReceivingDecision::Complete(admission),
        }
    }

    /// Copy the comparable boundaries from this receipt's checked span.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    pub(super) fn native_capture(&self) -> Option<NativeCaptureExtent> {
        match &self.decision {
            ReceivingDecision::CheckedSpan(span) => Some(*span),
            ReceivingDecision::Complete(_) => None,
        }
    }

    /// Consume the completed receiving decision for historical report projection.
    pub(super) fn into_parts(self) -> (Arc<ManagedProtectedHistory>, ProtectedReceiptAdmission) {
        #[cfg(any(windows, all(test, target_os = "linux")))]
        let admission: ProtectedReceiptAdmission = match self.decision {
            ReceivingDecision::Complete(admission) => admission,
            ReceivingDecision::CheckedSpan(_) => ProtectedReceiptAdmission::MappingUnavailable,
        };
        #[cfg(not(any(windows, all(test, target_os = "linux"))))]
        let ReceivingDecision::Complete(admission): ReceivingDecision = self.decision;
        (self.history, admission)
    }

    /// Inspect original facts in the joined component assertions.
    #[cfg(test)]
    pub(super) fn history(&self) -> &ManagedProtectedHistory {
        &self.history
    }

    /// Consume a genuine receipt when the collector has no original authority.
    pub(super) fn without_context(receipt: PendingJoinedOrdinary) -> Self {
        Self::with_admission(
            receipt.into_history(),
            ProtectedReceiptAdmission::ControlUnavailable,
        )
    }
}

/// Controlled wall coordinates and an ordered point from the scripted capture clock.
#[cfg(all(test, any(windows, target_os = "linux")))]
#[derive(Clone, Copy)]
pub(super) struct FixtureNativeCapture {
    /// Ordered zero-width QPC bracket used at all three capture points.
    pub(super) qpc: i64,
    /// Independent raw wall input for pre-send, send-return and receive-return.
    pub(super) filetime: [u64; 3],
}

/// Live guard context retained only by the collector of the original prepared job.
pub(super) struct ManagedReceivingContext {
    /// Exact definition as issued before the job entered the worker.
    definition: ConfiguredKePreview,
    /// Original association identity to which the committed facts must belong.
    association: Arc<()>,
    /// Actual stop authority shared with the current observer and worker.
    scope: Arc<StopScope>,
    /// Full-job exclusive cutoff, already clamped to the owner's original cutoff.
    deadline: Instant,
    /// Controlled issuer bound before acquisition. This input has no native route.
    #[cfg(test)]
    fixture: Option<fixture::FixtureMappingLease>,
    /// Independent monotonic observation consumed only at the final guarded point.
    #[cfg(test)]
    observed_at: Option<Instant>,
    /// Separate modeled clock input bound to the exact two joined histories.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    native_fixture: Option<[(Arc<ManagedProtectedHistory>, FixtureNativeCapture); 2]>,
}

/// Original receiving context paired with its live power binding.
pub(super) enum ManagedReceiving<'a> {
    /// Observe the actual binding while transferring both receipts.
    Observed {
        /// Original receipt, Stop and source owner.
        context: &'a ManagedReceivingContext,
        /// Exact binding installed before the original acquisition.
        power: &'a ActivePower<'a>,
    },
    /// Exercise the controlled receiving boundary in tests with no registered observer.
    #[cfg(test)]
    Controlled(&'a ManagedReceivingContext),
}

impl ManagedReceiving<'_> {
    /// Run the joined receipt transfer while serialized with the observed binding.
    /// Compare only the original clock reads, outside the power gate.
    pub(super) fn while_observed<T>(
        self,
        #[cfg(windows)] clock_reads: Option<[ManagedClockRead; 2]>,
        receive: impl FnOnce(GuardedReceiving<'_>) -> T,
    ) -> T {
        match self {
            Self::Observed { context, power } => {
                #[cfg(windows)]
                let clock_check: Result<(), ProtectedTimingObservationRefusal> =
                    check_managed_clock_reads(clock_reads);
                power.while_observed(
                    &context.scope,
                    |observation: Option<ManagedPowerObservation>| {
                        let refusal: Option<ProtectedReceiptAdmission> = match observation {
                            Some(ManagedPowerObservation::NoEventObserved) => None,
                            Some(ManagedPowerObservation::Invalidated) => {
                                Some(ProtectedReceiptAdmission::PowerInvalidated)
                            }
                            Some(ManagedPowerObservation::Unavailable) => {
                                Some(ProtectedReceiptAdmission::PowerUnavailable)
                            }
                            None => Some(ProtectedReceiptAdmission::ForeignReceipt),
                        };
                        receive(GuardedReceiving {
                            context,
                            refusal,
                            #[cfg(windows)]
                            clock_check,
                        })
                    },
                )
            }
            #[cfg(test)]
            Self::Controlled(context) => receive(GuardedReceiving {
                context,
                refusal: None,
                #[cfg(windows)]
                clock_check: Ok(()),
            }),
        }
    }
}

/// Receipt decision reachable only inside the original observation transaction.
pub(super) struct GuardedReceiving<'a> {
    /// Original association, Stop and source authorities.
    context: &'a ManagedReceivingContext,
    /// A power refusal preserves the original facts without consulting mapping.
    refusal: Option<ProtectedReceiptAdmission>,
    /// Checked result from the exact opening and closing Windows observations.
    #[cfg(windows)]
    clock_check: Result<(), ProtectedTimingObservationRefusal>,
}

impl GuardedReceiving<'_> {
    /// Transfer the original receipt or retain it alongside the power refusal.
    pub(super) fn receive(&self, receipt: PendingJoinedOrdinary) -> ReceivedOrdinaryReceipt {
        match self.refusal {
            Some(admission) => {
                ReceivedOrdinaryReceipt::with_admission(receipt.into_history(), admission)
            }
            None => self.context.receive(
                receipt,
                #[cfg(windows)]
                self.clock_check,
            ),
        }
    }
}

/// Keep both gate owners through the decision. Drop Stop before policy releases.
struct ReceivingGuards<'a> {
    /// Actual current stop latch.
    scope: ScopeGuard<'a>,
    /// Actual source and endpoint policy custody.
    policy: KePreviewPolicyGuard<'a>,
}

impl ManagedReceivingContext {
    /// Retain original receiving authority while the checked job is still owned.
    pub(super) fn from_prepared(definition: &ConfiguredKePreview, control: &Control) -> Self {
        Self {
            definition: definition.receiving_definition(),
            association: Arc::clone(&control.first_receipt_identity),
            scope: Arc::clone(&control.stop_scope),
            deadline: control.expiry,
            #[cfg(test)]
            fixture: None,
            #[cfg(test)]
            observed_at: None,
            #[cfg(all(test, any(windows, target_os = "linux")))]
            native_fixture: None,
        }
    }

    /// Move the receipt once under the original scope and source policy gates.
    /// A refusal neither changes the original facts nor restores spent work.
    fn receive(
        &self,
        receipt: PendingJoinedOrdinary,
        #[cfg(windows)] clock_check: Result<(), ProtectedTimingObservationRefusal>,
    ) -> ReceivedOrdinaryReceipt {
        let guards: ReceivingGuards<'_> = match self.lock() {
            Ok(guards) => guards,
            Err(admission) => {
                return ReceivedOrdinaryReceipt::with_admission(receipt.into_history(), admission);
            }
        };
        let history: Arc<ManagedProtectedHistory> = receipt.into_history();
        if let Err(admission) = self.check_current(&guards, &history) {
            return ReceivedOrdinaryReceipt::with_admission(history, admission);
        }
        #[cfg(test)]
        if let Some(fixture) = &self.fixture {
            return fixture.receive(self, history);
        }
        if let Err(refusal) = self.receiving_time(&history) {
            return ReceivedOrdinaryReceipt::with_admission(history, refusal);
        }
        #[cfg(all(test, any(windows, target_os = "linux")))]
        if let Some(captures) = &self.native_fixture {
            let decision: ReceivingDecision = check_fixture_native_inputs(captures, &history);
            return ReceivedOrdinaryReceipt { history, decision };
        }
        #[cfg(windows)]
        let decision: ReceivingDecision =
            match check_windows_mapping_inputs(clock_check, history.history().native_captures()) {
                Ok(span) => ReceivingDecision::CheckedSpan(span.ordered_extent()),
                Err(refusal) => ReceivingDecision::Complete(refusal),
            };
        #[cfg(not(windows))]
        let decision: ReceivingDecision =
            ReceivingDecision::Complete(ProtectedReceiptAdmission::MappingUnavailable);
        ReceivedOrdinaryReceipt { history, decision }
    }

    /// Bind simulated timing inputs to the actual normally joined allocations.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn with_fixture_native_captures(
        mut self,
        histories: &[Arc<ManagedProtectedHistory>; 2],
        [first, successor]: [FixtureNativeCapture; 2],
    ) -> Self {
        let [first_history, successor_history]: &[Arc<ManagedProtectedHistory>; 2] = histories;
        self.native_fixture = Some([
            (Arc::clone(first_history), first),
            (Arc::clone(successor_history), successor),
        ]);
        self
    }

    /// Bind only an actual current fixture revision to this prepared receipt owner.
    #[cfg(test)]
    pub(super) fn with_fixture_mapping(mut self, owner: &Arc<FixtureMappingOwner>) -> Self {
        self.fixture = owner.lease();
        self
    }

    /// Supply the final monotonic observation for one controlled joined invocation.
    #[cfg(test)]
    pub(super) const fn with_observed_at(mut self, observed_at: Instant) -> Self {
        self.observed_at = Some(observed_at);
        self
    }

    /// Acquire original custody in Stop then policy order.
    /// # Errors
    /// Preserve unavailable Stop or policy custody as a receiving refusal.
    fn lock(&self) -> Result<ReceivingGuards<'_>, ProtectedReceiptAdmission> {
        let scope: ScopeGuard<'_> = self
            .scope
            .lock()
            .map_err(|_| ProtectedReceiptAdmission::ControlUnavailable)?;
        let policy: KePreviewPolicyGuard<'_> = self
            .definition
            .lock()
            .map_err(ProtectedReceiptAdmission::SourcePolicy)?;
        Ok(ReceivingGuards { scope, policy })
    }

    /// Check the original facts and current ownership under both retained gates.
    /// # Errors
    /// Refuse closed control, foreign receipt, or changed source or endpoint policy.
    fn check_current(
        &self,
        guards: &ReceivingGuards<'_>,
        original: &ManagedProtectedHistory,
    ) -> Result<(), ProtectedReceiptAdmission> {
        use super::datagram::ProtectedHistory;

        if guards.scope.is_stopped() {
            return Err(ProtectedReceiptAdmission::ControlUnavailable);
        }
        let history: &ProtectedHistory = original.history();
        if !history.belongs_to_association(&self.association)
            || !original
                .configuration()
                .same_configuration(self.definition.snapshot())
        {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
        let Some(policy): Option<&ProtectedReceiptPolicy> = original.receipt_policy() else {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        };
        guards
            .policy
            .check_receipt(history.endpoints().1, policy)
            .map_err(ProtectedReceiptAdmission::SourcePolicy)
    }

    /// Observe the final time under current receiving custody.
    /// # Errors
    /// Refuse before the original commit or at/after the original cutoff.
    fn receiving_time(
        &self,
        original: &ManagedProtectedHistory,
    ) -> Result<Instant, ProtectedReceiptAdmission> {
        #[cfg(not(test))]
        let now: Instant = Instant::now();
        #[cfg(test)]
        let now: Instant = self.observed_at.unwrap_or_else(Instant::now);
        if now < original.history().committed_at() || now >= self.deadline {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        Ok(now)
    }
}

/// Compare modeled `FILETIME` values only for their bound original history.
#[cfg(all(test, any(windows, target_os = "linux")))]
fn check_fixture_native_inputs(
    captures: &[(Arc<ManagedProtectedHistory>, FixtureNativeCapture); 2],
    history: &Arc<ManagedProtectedHistory>,
) -> ReceivingDecision {
    let Some((_, capture)) = captures
        .iter()
        .find(|(original, _)| Arc::ptr_eq(original, history))
    else {
        return ReceivingDecision::Complete(ProtectedReceiptAdmission::ForeignReceipt);
    };
    if let Err(refusal) = check_native_filetime_order(capture.filetime) {
        return ReceivingDecision::Complete(refusal);
    }
    let [first, _, last]: [u64; 3] = capture.filetime;
    ReceivingDecision::CheckedSpan(NativeCaptureExtent::fixture(capture.qpc, [first, last]))
}

/// Check the original job-wide Windows reads and each receipt's own capture span.
/// A checked span is necessary for a mapping lease. No clock is read here.
/// # Errors
/// Preserve the earlier job-wide refusal, then the original QPC-span refusal.
/// Refuse a decrease in the raw `FILETIME` between consecutive captures.
#[cfg(windows)]
fn check_windows_mapping_inputs(
    clock_check: Result<(), ProtectedTimingObservationRefusal>,
    captures: [Option<ProtectedNativeClockObservation>; 3],
) -> Result<ProtectedNativeCaptureSpan, ProtectedReceiptAdmission> {
    clock_check.map_err(ProtectedReceiptAdmission::ClockObservations)?;
    let span: ProtectedNativeCaptureSpan = ProtectedNativeCaptureSpan::from_observations(captures)
        .map_err(ProtectedReceiptAdmission::NativeCaptures)?;
    check_native_filetime_order(
        span.captures()
            .each_ref()
            .map(ClockCoordinates::filetime_100ns),
    )?;
    Ok(span)
}

/// Compare the original Windows wall coordinates within one receipt. Equal
/// values are valid. Success conveys no clock continuity or mapping authority.
/// # Errors
/// Return the receiving refusal if either original edge decreases.
#[cfg(any(windows, test))]
fn check_native_filetime_order(
    [pre_send, send_return, receive_return]: [u64; 3],
) -> Result<(), ProtectedReceiptAdmission> {
    if pre_send > send_return || send_return > receive_return {
        return Err(ProtectedReceiptAdmission::NativeFiletimeReversed);
    }
    Ok(())
}

#[cfg(test)]
mod filetime_tests {
    use super::{ProtectedReceiptAdmission, check_native_filetime_order};

    /// Exercise both hidden decreases beside ordered and equal captures.
    /// # Panics
    /// Fails if a decrease passes merely because the last reading exceeds the first,
    /// or an equal or increasing sequence is refused.
    #[test]
    fn windows_receiving_refuses_either_original_filetime_decrease() {
        let first: u64 = 134_413_641_600_000_000;
        let one_later: u64 = first + 1;
        let two_later: u64 = first + 2;
        assert_eq!(check_native_filetime_order([first; 3]), Ok(()));
        assert_eq!(
            check_native_filetime_order([first, one_later, two_later]),
            Ok(())
        );
        for captures in [[one_later, first, two_later], [first, two_later, one_later]] {
            assert_eq!(
                check_native_filetime_order(captures),
                Err(ProtectedReceiptAdmission::NativeFiletimeReversed),
            );
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::{
        ProtectedNativeCaptureRefusal, ProtectedNativeClockObservation, ProtectedReceiptAdmission,
        ProtectedTimingObservationRefusal, check_windows_mapping_inputs,
    };
    use windows_platform_native::ClockReadError;

    /// Retain the original job-wide refusal, then the first unusable packet capture.
    /// # Panics
    /// Fail if missing or refused coordinates reach the mapping decision or take
    /// precedence over the already refused job-wide clock observations.
    #[test]
    fn windows_mapping_requires_original_packet_captures_after_job_clock_checks() {
        let before: ClockReadError = ClockReadError::Before(5);
        let after: ClockReadError = ClockReadError::After(9);
        let failed_reads: [Option<ProtectedNativeClockObservation>; 3] = [
            Some(ProtectedNativeClockObservation::ReadRefused(before)),
            Some(ProtectedNativeClockObservation::ReadRefused(after)),
            None,
        ];
        let unavailable: ProtectedTimingObservationRefusal =
            ProtectedTimingObservationRefusal::PresentationUnavailable;
        assert_eq!(
            check_windows_mapping_inputs(Err(unavailable), failed_reads).err(),
            Some(ProtectedReceiptAdmission::ClockObservations(unavailable)),
        );
        assert_eq!(
            check_windows_mapping_inputs(Ok(()), failed_reads).err(),
            Some(ProtectedReceiptAdmission::NativeCaptures(
                ProtectedNativeCaptureRefusal::ReadRefused(before,)
            )),
        );
        assert_eq!(
            check_windows_mapping_inputs(Ok(()), [None, failed_reads[0], failed_reads[1]]).err(),
            Some(ProtectedReceiptAdmission::NativeCaptures(
                ProtectedNativeCaptureRefusal::Absent
            )),
        );
    }
}
