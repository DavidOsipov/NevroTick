// SPDX-License-Identifier: GPL-2.0-only
//! Consume original, normally joined ordinary receipts before historical projection.

use std::sync::Arc;
use std::time::{Duration, Instant};

use ntp_wire::RawHeader;

#[cfg(windows)]
use windows_platform_native::ClockCoordinates;

use super::datagram::{ManagedProtectedHistory, PendingJoinedOrdinary};
use super::power_target::{ActivePower, ManagedPowerObservation};
use super::{Control, ScopeGuard, StopScope};
#[cfg(windows)]
use super::{ManagedClockRead, ProtectedTimingObservationRefusal, check_managed_job_clock_reads};
#[cfg(any(windows, all(test, target_os = "linux")))]
use crate::clock_capture::{
    JobClockEvidence, NativeCaptureExtent, ProtectedNativeJobCaptureRefusal,
};
use crate::source_policy::{ConfiguredKePreview, KePreviewPolicyGuard, ProtectedReceiptPolicy};
#[cfg(windows)]
use crate::{
    ProtectedNativeCaptureRefusal, ProtectedNativeCaptureSpan, ProtectedNativeClockObservation,
};
use crate::{SourcePolicyError, SourceScale};

pub(super) mod history;
pub(crate) use history::mapping::CalendarBarrier;
pub(super) use history::mapping::HistoryClock;
pub(super) use history::mapping::HistoryMappingLease;
#[cfg(test)]
pub(super) use history::mapping::{
    HistoryDeclaration, HistoryMapping, HistoryMappingOwner, MappingBounds,
};
pub(crate) use history::{CatalogueBinding, SourceAttempt, SourceHistory};

#[cfg(test)]
mod fixture;
#[cfg(all(test, any(windows, target_os = "linux")))]
pub(super) use fixture::guarded_core::check_newest_projection;
#[cfg(test)]
pub(super) use fixture::guarded_core::{CoreCommit, CoreDraft, ProjectionCase};
#[cfg(test)]
pub(super) use fixture::{
    FixtureHistory, FixtureLeap, FixtureMapping, FixtureMappingOwner, PreparedSeries,
    PublicationRefusal, PublishedSeries,
};

pub use time_core::leap::{
    LeapAssessment as ProtectedLeapAssessment, LeapWarning as ProtectedLeapWarning,
};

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
    /// The original lifetime bound or the order of final processing reads failed.
    Deadline,
    /// The live source or endpoint policy refused receiving.
    SourcePolicy(SourcePolicyError),
    /// An original Windows settings query or job clock read refused timing use.
    #[cfg(windows)]
    ClockObservations(ProtectedTimingObservationRefusal),
    /// This receipt lacks a usable span of original Windows packet captures.
    #[cfg(windows)]
    NativeCaptures(ProtectedNativeCaptureRefusal),
    /// The packet span contradicted the original job's QPC or raw wall readings.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    NativeJobCaptures(ProtectedNativeJobCaptureRefusal),
    /// Two original jobs on the same clock disagree on the system adjustment settings.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    NativeAdjustmentChanged,
    /// A later packet or job observation has a lower Windows `FILETIME`.
    #[cfg(any(windows, test))]
    NativeFiletimeReversed,
    /// The original source definition established no time scale.
    SourceScaleUnknown,
    /// The original source declared a smeared scale, incompatible with ordinary UTC.
    SourceScaleSmeared,
    /// The authenticated ordinary reply has an all-zero peer receive or transmit timestamp.
    PeerTimestampUnavailable,
    /// No qualified read-side mapping was available.
    MappingUnavailable,
    /// The original supplier withdrew its revision before receipt transfer or publication.
    MappingWithdrawn,
    /// The supplier or the original evidence belongs to a different source definition.
    ForeignMapping,
    /// An original capture edge or the guarded receiving time falls outside the mapping window.
    MappingValidity,
    /// The original mapping error exceeds the independent allowance.
    MappingUncertainty,
    /// The original acceptance or receive observation is too old.
    ReceiptAge,
    /// The original independent calendar or full possible exchange refused.
    HistoryCalendar,
    /// A peer warning contradicts the independent claim-day knowledge.
    /// The whole update refused. Identify the first conflicting contributor.
    HistoryLeapConflict {
        /// Zero-based position among the proposed rows, excluding any noncontributing opener.
        contributor: usize,
    },
    /// Original numerical input or its checked Core preparation refused.
    HistoryNumerics,
    /// The adjusted peer delay exceeded the relative limit on this declared path.
    ExcessPeerDelay,
    /// The original association or invocation already consumed its history opportunity.
    HistoryDuplicate,
    /// A contributor or delay donor still covered the first send.
    /// A missing timestamp cannot displace a live historical row.
    HistoryPresent,
    /// This original committed one historical row in the source's actual Core history.
    /// The retained report grants no current eligibility or permission to correct the clock.
    HistoryCommitted,
    /// The controlled fixture received this original receipt exactly once.
    #[cfg(test)]
    FixtureHandoff,
    /// The controlled exchange retained a compatible claim and separate span knowledge.
    #[cfg(test)]
    FixtureLeapCompatible(ProtectedLeapWarning, time_domain::LeapEventKnowledge),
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
    /// Current guards accepted the native captures for independent comparison.
    #[cfg(windows)]
    CheckedSpan {
        /// Original checked captures for paired comparison.
        span: ProtectedNativeCaptureSpan,
        /// Checked outer readings from the same joined job as this packet.
        job: Option<JobClockEvidence>,
        /// Ordinary UTC admission while qualified mapping is unavailable.
        admission: ProtectedReceiptAdmission,
    },
    /// Checked endpoints from the portable timing model.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    FixtureSpan {
        /// Checked modeled endpoints from the original timing comparison.
        span: NativeCaptureExtent,
        /// Ordinary UTC admission determined from the original joined source.
        admission: ProtectedReceiptAdmission,
    },
}

/// Both guarded reads follow the worker's final commit at a normal joined take.
/// Equal ticks suffice. A reversal invalidates joint use without changing either
/// receipt's own admission, or the greatest observation for the next job.
pub(super) fn joined_reads_ordered(
    terminal_commit: Instant,
    first_read: Instant,
    terminal_read: Instant,
) -> bool {
    terminal_commit <= first_read && first_read <= terminal_read
}

/// Require the original exchanges of one ordered job (one to three replies). Both the
/// historical probe and the catalogue publication use the same rule.
/// # Errors
/// Refuse a read before the final commit, a reversed capture or processing
/// order, a foreign run, an unexpected serial or a repeated socket identity.
fn check_joined_series<const N: usize>(
    originals: [&ManagedProtectedHistory; N],
    observed: [Option<Instant>; N],
) -> Result<(), ProtectedReceiptAdmission> {
    let terminal: &ManagedProtectedHistory = match originals.as_slice() {
        [last] | [_, last] | [_, _, last] => last,
        _ => return Err(ProtectedReceiptAdmission::ForeignReceipt),
    };
    let committed: Instant = terminal.history().committed_at();
    let ordered: bool = match observed.as_slice() {
        [Some(only)] => committed <= *only,
        [Some(first), Some(last)] => joined_reads_ordered(committed, *first, *last),
        [Some(first), Some(middle), Some(last)] => {
            joined_reads_ordered(committed, *first, *middle) && middle <= last
        }
        _ => false,
    };
    if !ordered {
        return Err(ProtectedReceiptAdmission::Deadline);
    }
    for (index, original) in originals.iter().enumerate() {
        if original.history().receipt().serial() != index + 1
            || !Arc::ptr_eq(
                original.history().run_context(),
                terminal.history().run_context(),
            )
            || originals[..index]
                .iter()
                .any(|earlier: &&ManagedProtectedHistory| {
                    Arc::ptr_eq(earlier.history().identity(), original.history().identity())
                })
        {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
    }
    for [earlier, later] in originals.array_windows() {
        if earlier.history().committed_at() > later.history().captures()[0].monotonic() {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
    }
    Ok(())
}

/// A single original after its own ordered, timely read under the receiving gates.
/// Keep the checked delay with the history even if a subsequent mapping check refuses.
#[must_use = "complete receiving for this original history"]
struct JoinedRead {
    /// Move the original allocation through the decision exactly once.
    history: Arc<ManagedProtectedHistory>,
    /// Elapsed since authenticated packet acceptance, including the commit delay.
    since_acceptance: Duration,
    /// Same guarded endpoint for the original mapping's validity interval.
    observed_at: Instant,
}

impl JoinedRead {
    /// Bind this original to an already ordered, in-window processing read.
    /// Keep acceptance, commit and processing distinct even at clock resolution.
    /// # Errors
    /// Return the original without an age on reversal or unrepresentable delay.
    fn at(
        history: Arc<ManagedProtectedHistory>,
        observed_at: Instant,
    ) -> Result<Self, (Arc<ManagedProtectedHistory>, ProtectedReceiptAdmission)> {
        let accepted: Instant = history.history().receipt().accepted_at();
        let committed: Instant = history.history().committed_at();
        if committed < accepted || observed_at < committed {
            return Err((history, ProtectedReceiptAdmission::Deadline));
        }
        let Some(since_acceptance): Option<Duration> = observed_at.checked_duration_since(accepted)
        else {
            return Err((history, ProtectedReceiptAdmission::Deadline));
        };
        Ok(Self {
            history,
            since_acceptance,
            observed_at,
        })
    }

    /// Retire this observation with its own disposition, without a second clock read.
    fn finish(self, decision: ReceivingDecision) -> ReceivedOrdinaryReceipt {
        ReceivedOrdinaryReceipt {
            history: self.history,
            decision,
            leap: None,
            acceptance_to_join: Some(self.since_acceptance),
            observed_at: Some(self.observed_at),
        }
    }
}

/// One original ordinary history moved through the joined receiving decision.
#[must_use = "retain the joined receipt together with its receiving decision"]
pub(super) struct ReceivedOrdinaryReceipt {
    /// Original immutable facts, with neither a live policy owner nor a socket.
    history: Arc<ManagedProtectedHistory>,
    /// Decision evaluated exactly once during transfer at joined take.
    decision: ReceivingDecision,
    /// Present only for this original's successful contribution to the source epoch.
    leap: Option<ProtectedLeapAssessment>,
    /// No interval exists when a gate or the clock check refused the read.
    acceptance_to_join: Option<Duration>,
    /// Original guarded processing instant, never renewed by report projection.
    observed_at: Option<Instant>,
}

/// The original receipt and its detached receiving facts for historical projection.
#[must_use = "retain the original receipt and its receiving decision"]
pub(super) struct OrdinaryReportFacts {
    /// Original immutable exchange facts.
    pub(super) history: Arc<ManagedProtectedHistory>,
    /// Original packet-acceptance to guarded processing delay, when observed.
    pub(super) acceptance_to_join: Option<Duration>,
    /// Historical disposition of this exact transfer.
    pub(super) admission: ProtectedReceiptAdmission,
    /// Original committed evaluation, never recomputed from a newer calendar.
    pub(super) leap: Option<ProtectedLeapAssessment>,
    /// The original guarded Windows span when the joined receiver checked it.
    #[cfg(windows)]
    pub(super) checked_span: Option<ProtectedNativeCaptureSpan>,
}

/// Keep the same receiving disposition for incompatible captures within or between jobs.
#[cfg(any(windows, all(test, target_os = "linux")))]
pub(super) const fn capture_refusal(
    refusal: crate::ProtectedNativePairRefusal,
) -> ProtectedReceiptAdmission {
    use crate::ProtectedNativePairRefusal;
    match refusal {
        ProtectedNativePairRefusal::FrequencyChanged => ProtectedReceiptAdmission::MappingValidity,
        ProtectedNativePairRefusal::CaptureOrder => ProtectedReceiptAdmission::Deadline,
        ProtectedNativePairRefusal::FiletimeReversed => {
            ProtectedReceiptAdmission::NativeFiletimeReversed
        }
    }
}

impl ReceivedOrdinaryReceipt {
    /// Record a refusal before any usable processing read or capture span.
    fn with_admission(
        history: Arc<ManagedProtectedHistory>,
        admission: ProtectedReceiptAdmission,
    ) -> Self {
        Self {
            history,
            decision: ReceivingDecision::Complete(admission),
            leap: None,
            acceptance_to_join: None,
            observed_at: None,
        }
    }

    /// Borrow the historical disposition without changing the original span.
    pub(super) fn admission(&self) -> ProtectedReceiptAdmission {
        match &self.decision {
            ReceivingDecision::Complete(admission) => *admission,
            #[cfg(windows)]
            ReceivingDecision::CheckedSpan { admission, .. } => *admission,
            #[cfg(all(test, any(windows, target_os = "linux")))]
            ReceivingDecision::FixtureSpan { admission, .. } => *admission,
        }
    }

    /// Complete the source-history disposition of the actual joined receipt.
    /// Preserve the original checked span and receiving delay.
    pub(super) fn set_history_admission(
        &mut self,
        result: ProtectedReceiptAdmission,
        leap: Option<ProtectedLeapAssessment>,
    ) {
        let admission: &mut ProtectedReceiptAdmission = match &mut self.decision {
            ReceivingDecision::Complete(admission) => admission,
            #[cfg(windows)]
            ReceivingDecision::CheckedSpan { admission, .. } => admission,
            #[cfg(all(test, any(windows, target_os = "linux")))]
            ReceivingDecision::FixtureSpan { admission, .. } => admission,
        };
        *admission = result;
        self.leap = leap;
    }

    /// Copy the comparable boundaries from this receipt's checked span.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    pub(super) fn native_capture(&self) -> Option<NativeCaptureExtent> {
        match &self.decision {
            #[cfg(windows)]
            ReceivingDecision::CheckedSpan { span, job, .. } => Some(span.ordered_extent(*job)),
            #[cfg(all(test, any(windows, target_os = "linux")))]
            ReceivingDecision::FixtureSpan { span, .. } => Some(*span),
            ReceivingDecision::Complete(_) => None,
        }
    }

    /// Consume the completed receiving decision for historical report projection.
    pub(super) fn into_report_facts(self) -> OrdinaryReportFacts {
        let admission: ProtectedReceiptAdmission = self.admission();
        OrdinaryReportFacts {
            history: self.history,
            acceptance_to_join: self.acceptance_to_join,
            admission,
            leap: self.leap,
            #[cfg(windows)]
            checked_span: match self.decision {
                ReceivingDecision::CheckedSpan { span, .. } => Some(span),
                ReceivingDecision::Complete(_) => None,
                #[cfg(test)]
                ReceivingDecision::FixtureSpan { .. } => None,
            },
        }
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

/// Modeled inputs are usable only with the exact histories captured by the joined test.
#[cfg(all(test, any(windows, target_os = "linux")))]
struct FixtureNativeInputs {
    /// One capture input for each original receipt allocation.
    captures: Box<[(Arc<ManagedProtectedHistory>, FixtureNativeCapture)]>,
    /// Independent boundaries from the test's original modeled job.
    job_brackets: Option<JobClockEvidence>,
}

/// Bounded clock inputs relative to the original terminal commit. Readback is
/// independent of the chronology retained by the production receiving guard.
#[cfg(test)]
pub(super) struct PairReceivingClock {
    /// Signed nanoseconds from the terminal commit to each processing read.
    pub(super) offsets_ns: [i64; 2],
    /// Optionally shorten only the simulated job's receiving window after commit.
    pub(super) expires_after_ns: Option<u64>,
    /// Exact observations supplied, in transfer order, including refused reads.
    pub(super) reads: [std::sync::OnceLock<Instant>; 2],
}

#[cfg(test)]
impl PairReceivingClock {
    /// Supply one reading and the earlier of the two test deadlines.
    /// # Errors
    /// Refuse a third sample or unrepresentable instant without a host-clock fallback.
    fn sample(
        &self,
        commit: Instant,
        cutoff: Instant,
    ) -> Result<(Instant, Instant), ProtectedReceiptAdmission> {
        use std::time::Duration;

        let [first, second] = &self.reads;
        let [initial, successor]: [i64; 2] = self.offsets_ns;
        let (record, offset): (&std::sync::OnceLock<Instant>, i64) = if first.get().is_none() {
            (first, initial)
        } else {
            (second, successor)
        };
        let distance: Duration = Duration::from_nanos(offset.unsigned_abs());
        let now: Instant = if offset < 0 {
            commit.checked_sub(distance)
        } else {
            commit.checked_add(distance)
        }
        .ok_or(ProtectedReceiptAdmission::ControlUnavailable)?;
        let deadline: Instant = match self.expires_after_ns {
            Some(ticks) => commit
                .checked_add(Duration::from_nanos(ticks))
                .ok_or(ProtectedReceiptAdmission::ControlUnavailable)?
                .min(cutoff),
            None => cutoff,
        };
        record
            .set(now)
            .map_err(|_| ProtectedReceiptAdmission::ControlUnavailable)?;
        Ok((now, deadline))
    }
}

/// Historical boundary of one ordered acquisition. Packet and job spans
/// remain diagnostic even after joined processing disqualifies this prefix.
#[cfg(any(windows, all(test, target_os = "linux")))]
#[derive(Clone, Copy)]
pub(super) struct AcquisitionBoundary {
    /// The actual checked packet and enclosing job coordinates.
    pub(super) extent: NativeCaptureExtent,
    /// Checked processing order, including any earlier refusal on this chart.
    pub(super) joined: Result<(), ProtectedReceiptAdmission>,
}

/// Live guard context retained only by the collector of the original prepared job.
pub(super) struct ManagedReceivingContext {
    /// Exact definition as issued before the job entered the worker.
    definition: ConfiguredKePreview,
    /// Retain this job's original full authentication until the decision.
    origin_ke: Arc<super::KeOrigin>,
    /// Actual stop authority shared with the current observer and worker.
    scope: Arc<StopScope>,
    /// Full-job exclusive cutoff, already clamped to the owner's original cutoff.
    deadline: Instant,
    /// Original revision transferred before reservation. Native issuance remains held.
    history_mapping: Option<HistoryMappingLease>,
    /// Original predecessor on the same acquisition chart. A failed
    /// observation is distinct from a job with no predecessor.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    preceding_capture: Option<Result<AcquisitionBoundary, ProtectedReceiptAdmission>>,
    /// Original job origin, checked against persistent processing at binding.
    origin: Instant,
    /// Independently scripted prepare and closing reads for this component only.
    #[cfg(test)]
    history_publication_reads: Option<[Instant; 2]>,
    /// Controlled challenge to original issuer identity at the closing check.
    #[cfg(test)]
    history_closing_mapping: Option<HistoryMappingLease>,
    /// A controlled collector can watch the actual provider without keeping it alive.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) provider_witness: Option<std::sync::Weak<()>>,
    /// Controlled issuer bound before acquisition. This input has no native route.
    #[cfg(test)]
    fixture: Option<fixture::FixtureMappingLease>,
    /// Fixed, independent guarded reads in transfer order. An absent slot refuses.
    #[cfg(test)]
    observed_at: Option<[Option<Instant>; 3]>,
    /// Controlled readings anchored at the actual joined terminal commit.
    #[cfg(test)]
    pair_clock: Option<Arc<PairReceivingClock>>,
    /// Optional arithmetic input for the original collector. Grants no receipt eligibility.
    #[cfg(test)]
    measurement: Option<crate::ExperimentalProfile>,
    /// Checked inputs for this controlled series only. No production calibration.
    #[cfg(test)]
    quality: Option<crate::DeclaredQualityAssumptions>,
    /// Separate modeled clock input bound to the exact joined histories.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    native_fixture: Option<FixtureNativeInputs>,
}

/// Original receiving context paired with its live power binding.
pub(super) enum ManagedReceiving<'a> {
    /// Observe the actual binding while transferring the original receipts.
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
                let clock_check: JobClockCheck =
                    JobClockCheck::Observed(check_managed_job_clock_reads(clock_reads));
                power.while_observed(
                    &context.scope,
                    |observation: Option<ManagedPowerObservation>| {
                        let refusal: Option<ProtectedReceiptAdmission> =
                            check_receiving_power(observation).err();
                        receive(GuardedReceiving {
                            context,
                            refusal,
                            last_read: None,
                            #[cfg(test)]
                            history: false,
                            #[cfg(test)]
                            series: Some(fixture::Series::First),
                            #[cfg(test)]
                            pair_commit: None,
                            #[cfg(test)]
                            retained: None,
                            #[cfg(test)]
                            scripted_reads: context.observed_at.map(IntoIterator::into_iter),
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
                last_read: None,
                series: None,
                history: false,
                pair_commit: None,
                retained: None,
                scripted_reads: context.observed_at.map(IntoIterator::into_iter),
                #[cfg(windows)]
                clock_check: JobClockCheck::Controlled,
            }),
        }
    }
}

/// Exact job input retained beside the existing current observation transaction.
#[cfg(windows)]
#[derive(Clone, Copy)]
enum JobClockCheck {
    /// Original settings and clock reads from the production-shaped Windows adapter.
    Observed(Result<JobClockEvidence, ProtectedTimingObservationRefusal>),
    /// Test-only routing without the managed clock owner.
    #[cfg(test)]
    Controlled,
}

/// Receipt decision reachable only inside the original observation transaction.
pub(super) struct GuardedReceiving<'a> {
    /// Original association, Stop and source authorities.
    context: &'a ManagedReceivingContext,
    /// A power refusal preserves the original facts without consulting mapping.
    refusal: Option<ProtectedReceiptAdmission>,
    /// Greatest final read from this transfer, including a read refused at expiry.
    last_read: Option<Instant>,
    /// A controlled series never invokes a two-row fixture decision.
    #[cfg(test)]
    history: bool,
    /// Only observed custody can retain a series through its final gated decision.
    #[cfg(test)]
    series: Option<fixture::Series>,
    /// Anchor for controlled paired readings, supplied only by the joined receiver.
    #[cfg(test)]
    pair_commit: Option<Instant>,
    /// An eligible original and its own first read, scoped to this guarded take.
    #[cfg(test)]
    retained: Option<(Arc<ManagedProtectedHistory>, Instant)>,
    /// Advance the fixture clock even if the receiver forgets a refused sample.
    #[cfg(test)]
    scripted_reads: Option<std::array::IntoIter<Option<Instant>, 3>>,
    /// Checked result from the exact opening and closing Windows observations.
    #[cfg(windows)]
    clock_check: JobClockCheck,
}

impl GuardedReceiving<'_> {
    /// Retain the greatest actual observation across all receipts, even after a
    /// refusal. A gate that prevented all reads supplies no additional bound.
    pub(super) const fn greatest_read(&self) -> Option<Instant> {
        self.last_read
    }

    /// Suppress the pair-only observer before consuming any history member.
    #[cfg(test)]
    pub(super) const fn select_history(&mut self) {
        self.history = true;
    }

    /// Anchor the controlled clock at this job's actual terminal commit.
    #[cfg(test)]
    pub(super) const fn set_pair_commit(&mut self, commit: Instant) {
        self.pair_commit = Some(commit);
    }

    /// Consume each original once under the same observed job. Power, Stop and
    /// source refusals keep precedence over the final clock and mapping checks.
    pub(super) fn receive(&mut self, receipt: PendingJoinedOrdinary) -> ReceivedOrdinaryReceipt {
        if let Some(admission) = self.refusal {
            return ReceivedOrdinaryReceipt::with_admission(receipt.into_history(), admission);
        }
        #[cfg(test)]
        if let Some(fixture) = &self.context.fixture {
            fixture.before_receipt();
        }
        let history: Arc<ManagedProtectedHistory> = receipt.into_history();
        let guards: ReceivingGuards<'_> = match self.context.lock_for_originals(&history, &[]) {
            Ok(guards) => guards,
            Err(admission) => {
                return ReceivedOrdinaryReceipt::with_admission(history, admission);
            }
        };
        #[cfg(test)]
        if let Some(fixture) = &self.context.fixture {
            return fixture.receive(self, &guards, history);
        }
        let read: JoinedRead = match self.read_original(history) {
            Ok(read) => read,
            Err((history, refusal)) => {
                return ReceivedOrdinaryReceipt::with_admission(history, refusal);
            }
        };
        let history: &Arc<ManagedProtectedHistory> = &read.history;
        let admission: ProtectedReceiptAdmission =
            source_scale_refusal(history.configuration().declared_scale())
                .or_else(|| peer_timestamp_refusal(history.history().receipt().fields().header()))
                .unwrap_or(ProtectedReceiptAdmission::MappingUnavailable);
        #[cfg(all(test, any(windows, target_os = "linux")))]
        if let Some(captures) = &self.context.native_fixture {
            let decision: ReceivingDecision =
                check_fixture_native_inputs(captures, history, admission);
            return read.finish(decision);
        }
        #[cfg(windows)]
        let decision: ReceivingDecision = match check_windows_mapping_inputs(
            self.clock_check,
            history.history().native_captures(),
        ) {
            Ok((span, job)) => ReceivingDecision::CheckedSpan {
                span,
                job,
                admission,
            },
            Err(refusal) => ReceivingDecision::Complete(refusal),
        };
        #[cfg(not(windows))]
        let decision: ReceivingDecision = ReceivingDecision::Complete(admission);
        let received: ReceivedOrdinaryReceipt = read.finish(decision);
        // Complete the ordinary decision before releasing its original custody.
        drop(guards);
        received
    }

    /// Take the final read for this original only. Charge elapsed time from
    /// authenticated acceptance even when the later commit was delayed.
    /// # Errors
    /// Retain the original refusal and history without assigning a zero delay
    /// to a missing, reversed, expired or unrepresentable observation.
    fn read_original(
        &mut self,
        history: Arc<ManagedProtectedHistory>,
    ) -> Result<JoinedRead, (Arc<ManagedProtectedHistory>, ProtectedReceiptAdmission)> {
        let now: Instant = match self.receiving_time() {
            Ok(now) => now,
            Err(refusal) => return Err((history, refusal)),
        };
        JoinedRead::at(history, now)
    }

    /// Observe the final time under current receiving custody. A reversal leaves
    /// the greater reading intact. Other refusals retain the new observation
    /// for both the next receipt and any subsequent job on the same chart.
    /// # Errors
    /// Refuse a reversal or a read at or after cutoff. The original's
    /// acceptance and commit bounds are enforced by `JoinedRead::at`.
    /// An exhausted fixture clock refuses without consulting the host clock.
    fn receiving_time(&mut self) -> Result<Instant, ProtectedReceiptAdmission> {
        let deadline: Instant = self.context.deadline;
        #[cfg(not(test))]
        let now: Instant = Instant::now();
        #[cfg(test)]
        let (now, deadline): (Instant, Instant) =
            match (&self.context.pair_clock, &mut self.scripted_reads) {
                (Some(clock), None) => clock.sample(
                    self.pair_commit
                        .ok_or(ProtectedReceiptAdmission::ControlUnavailable)?,
                    deadline,
                )?,
                (None, Some(reads)) => (
                    reads
                        .next()
                        .flatten()
                        .ok_or(ProtectedReceiptAdmission::ControlUnavailable)?,
                    deadline,
                ),
                (None, None) => (Instant::now(), deadline),
                (Some(_), Some(_)) => return Err(ProtectedReceiptAdmission::ControlUnavailable),
            };
        if now < self.last_read.unwrap_or(self.context.origin) {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        self.last_read = Some(now);
        if now >= deadline {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        Ok(now)
    }
}

/// Keep both gate owners through the decision. Drop Stop before policy releases.
#[must_use = "retain Stop and source policy through the receiving decision"]
struct ReceivingGuards<'a> {
    /// Actual current stop latch.
    scope: ScopeGuard<'a>,
    /// Actual source and endpoint policy custody.
    policy: KePreviewPolicyGuard<'a>,
}

impl ManagedReceivingContext {
    /// Isolate post-retirement custody faults in the controlled collector.
    /// This grants no access to the worker or any public diagnostic.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn fixture_origin_ke(&mut self) -> &mut Arc<super::KeOrigin> {
        &mut self.origin_ke
    }

    /// Retain original receiving authority while the checked job is still owned.
    pub(super) fn from_prepared(
        definition: &ConfiguredKePreview,
        control: &Control,
        history_mapping: Option<HistoryMappingLease>,
    ) -> Self {
        Self {
            definition: definition.receiving_definition(),
            origin_ke: Arc::clone(&control.origin_ke),
            scope: Arc::clone(&control.stop_scope),
            deadline: control.expiry,
            history_mapping,
            #[cfg(any(windows, all(test, target_os = "linux")))]
            preceding_capture: None,
            origin: control.origin,
            #[cfg(test)]
            history_publication_reads: None,
            #[cfg(test)]
            history_closing_mapping: None,
            #[cfg(all(test, any(windows, target_os = "linux")))]
            provider_witness: None,
            #[cfg(test)]
            fixture: None,
            #[cfg(test)]
            observed_at: None,
            #[cfg(test)]
            pair_clock: None,
            #[cfg(test)]
            measurement: None,
            #[cfg(test)]
            quality: None,
            #[cfg(all(test, any(windows, target_os = "linux")))]
            native_fixture: None,
        }
    }

    /// Bind the persistent source's exclusive attempt to this exact prepared job
    /// before reservation. The job starts no earlier than the source's latest
    /// processing read, so this same origin bounds its first receiving read.
    /// # Errors
    /// Refuse a foreign definition, repeated binding or regressed origin.
    pub(super) fn bind_history(
        self,
        attempt: &mut SourceAttempt<'_>,
        #[cfg(any(windows, all(test, target_os = "linux")))] preceding_capture: Option<
            Result<AcquisitionBoundary, ProtectedReceiptAdmission>,
        >,
    ) -> Result<Self, ProtectedReceiptAdmission> {
        attempt.bind_original(
            self.definition.snapshot(),
            &self.origin_ke.identity,
            self.origin,
        )?;
        Ok(Self {
            #[cfg(any(windows, all(test, target_os = "linux")))]
            preceding_capture,
            ..self
        })
    }

    /// Retain the mapping's original measurement declaration for historical
    /// reporting, even when its current authority is withdrawn later.
    pub(super) fn history_measurement(&self) -> Option<crate::ExperimentalProfile> {
        self.history_mapping
            .as_ref()
            .map(HistoryMappingLease::profile)
    }

    /// Add a controlled lease only to an unbound component fixture.
    /// # Panics
    /// A late test hook must never replace the revision taken at preparation.
    #[cfg(test)]
    pub(super) fn with_history_mapping(mut self, lease: HistoryMappingLease) -> Self {
        assert!(self.history_mapping.is_none());
        self.history_mapping = Some(lease);
        self
    }

    /// Select independent controlled preparation/closing observations, without
    /// changing the original mapping, job cutoff or source histories.
    #[cfg(test)]
    pub(super) const fn with_history_publication_reads(mut self, readings: [Instant; 2]) -> Self {
        self.history_publication_reads = Some(readings);
        self
    }

    /// Challenge the original issuer during the actual closing decision.
    #[cfg(test)]
    pub(super) fn with_history_closing_mapping(mut self, lease: HistoryMappingLease) -> Self {
        self.history_closing_mapping = Some(lease);
        self
    }

    /// Rejoin specified originals against this job's real capture bindings at
    /// one instant. Challenge the pair opening before admission, or replay the
    /// entire pair or triplet to test the consumption guard after publication.
    /// # Errors
    /// Preserve an invalid shape or unordered observation. Return the actual
    /// terminal disposition once the history consumer has been reached.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn repeat_history_fixture(
        &self,
        originals: &[&Arc<ManagedProtectedHistory>],
        observed: Instant,
        power: &ActivePower<'_>,
        attempt: &mut SourceAttempt<'_>,
    ) -> Result<ProtectedReceiptAdmission, ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{ForeignReceipt, MappingUnavailable};
        let fixture: &FixtureNativeInputs = self.native_fixture.as_ref().ok_or(ForeignReceipt)?;
        let rejoin = |item: &Arc<ManagedProtectedHistory>|
         -> Result<ReceivedOrdinaryReceipt, ProtectedReceiptAdmission> {
            let read: JoinedRead =
                JoinedRead::at(Arc::clone(item), observed).map_err(|(_, refusal)| refusal)?;
            Ok(read.finish(check_fixture_native_inputs(fixture, item, MappingUnavailable)))
        };
        let [earlier @ .., last] = originals else {
            return Err(ForeignReceipt);
        };
        let mut receipt: ReceivedOrdinaryReceipt = rejoin(last)?;
        match earlier {
            [] => history::finish_originals(None, [&mut receipt], self, power, attempt),
            [first] => {
                history::finish_originals(
                    Some(&rejoin(first)?),
                    [&mut receipt],
                    self,
                    power,
                    attempt,
                );
            }
            [first, middle] => {
                history::finish_originals(
                    None,
                    [&mut rejoin(first)?, &mut rejoin(middle)?, &mut receipt],
                    self,
                    power,
                    attempt,
                );
            }
            _ => return Err(ForeignReceipt),
        }
        Ok(receipt.admission())
    }

    /// Bind simulated timing inputs to the actual normally joined allocations.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn with_fixture_native_captures<const N: usize>(
        mut self,
        histories: &[Arc<ManagedProtectedHistory>; N],
        captures: [FixtureNativeCapture; N],
        job_brackets: Option<JobClockEvidence>,
    ) -> Self {
        self.native_fixture = Some(FixtureNativeInputs {
            captures: histories.iter().cloned().zip(captures).collect(),
            job_brackets,
        });
        self
    }

    /// Bind only an actual current fixture revision to this prepared receipt owner.
    #[cfg(test)]
    pub(super) fn with_fixture_mapping(mut self, owner: &Arc<FixtureMappingOwner>) -> Self {
        self.fixture = owner.lease();
        self
    }

    /// Attach controlled receiving inputs to this invocation alone.
    #[cfg(test)]
    pub(super) fn with_pair_clock(mut self, clock: Option<Arc<PairReceivingClock>>) -> Self {
        self.pair_clock = clock;
        self
    }

    /// Retain only this controlled invocation's checked pre-submission declaration.
    #[cfg(test)]
    pub(super) const fn with_fixture_measurement(
        mut self,
        declaration: Option<crate::ExperimentalProfile>,
    ) -> Self {
        self.measurement = declaration;
        self
    }

    /// Bind or withdraw checked quality terms for this collector alone.
    /// The caller sets the initial declaration before submitting the worker.
    #[cfg(test)]
    pub(super) const fn with_fixture_quality(
        mut self,
        declaration: Option<crate::DeclaredQualityAssumptions>,
    ) -> Self {
        self.quality = declaration;
        self
    }

    /// Read the original arithmetic declaration without consulting the worker or peer.
    #[cfg(test)]
    pub(super) const fn fixture_measurement(&self) -> Option<crate::ExperimentalProfile> {
        self.measurement
    }

    /// Supply the final monotonic observation for one controlled joined invocation.
    #[cfg(test)]
    pub(super) const fn with_observed_at(self, observed_at: Instant) -> Self {
        self.with_observed_pair([observed_at; 2])
    }

    /// Script successive reads without changing either receipt or the cutoff.
    #[cfg(test)]
    pub(super) const fn with_observed_pair(mut self, readings: [Instant; 2]) -> Self {
        let [first, second]: [Instant; 2] = readings;
        self.observed_at = Some([Some(first), Some(second), None]);
        self
    }

    /// Fix all three guarded reads separately without changing the original cutoff.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn with_history_reads(mut self, readings: [Instant; 3]) -> Self {
        self.observed_at = Some(readings.map(Some));
        self
    }

    /// Acquire Stop then policy custody for at least one original receipt.
    /// Keep the returned guards through the caller's synchronous decision.
    /// # Errors
    /// Refuse unavailable custody or any original that is no longer current.
    fn lock_for_originals(
        &self,
        first: &ManagedProtectedHistory,
        remaining: &[Arc<ManagedProtectedHistory>],
    ) -> Result<ReceivingGuards<'_>, ProtectedReceiptAdmission> {
        let scope: ScopeGuard<'_> = self
            .scope
            .lock()
            .map_err(|_| ProtectedReceiptAdmission::ControlUnavailable)?;
        let policy: KePreviewPolicyGuard<'_> = self
            .definition
            .lock()
            .map_err(ProtectedReceiptAdmission::SourcePolicy)?;
        let guards: ReceivingGuards<'_> = ReceivingGuards { scope, policy };
        self.check_current(&guards, first)?;
        for original in remaining {
            self.check_current(&guards, original)?;
        }
        Ok(guards)
    }

    /// Check the original facts and current ownership under both retained gates.
    /// # Errors
    /// Refuse closed control, foreign receipt, changed source or endpoint
    /// policy, or detached authentication. An unavailable native observation
    /// remains an unavailable observation, never a new TLS decision.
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
        if !history.belongs_to_association(&self.origin_ke.identity)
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
            .map_err(ProtectedReceiptAdmission::SourcePolicy)?;
        let original: &super::profile::StrictProfile = self
            .origin_ke
            .profile
            .get()
            .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?;
        if history.authentication() != original.history() {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
        Ok(())
    }
}

/// Classify the observation made under the original power binding's gate.
/// # Errors
/// Refuse a delivery, unavailable observation or foreign binding.
fn check_receiving_power(
    observation: Option<ManagedPowerObservation>,
) -> Result<(), ProtectedReceiptAdmission> {
    match observation {
        Some(ManagedPowerObservation::NoEventObserved) => Ok(()),
        Some(ManagedPowerObservation::Invalidated) => {
            Err(ProtectedReceiptAdmission::PowerInvalidated)
        }
        Some(ManagedPowerObservation::Unavailable) => {
            Err(ProtectedReceiptAdmission::PowerUnavailable)
        }
        None => Err(ProtectedReceiptAdmission::ForeignReceipt),
    }
}

/// Refuse ordinary time use when the authenticated header has an unspecified peer stamp.
fn peer_timestamp_refusal(header: RawHeader) -> Option<ProtectedReceiptAdmission> {
    (!crate::ordinary_peer_timestamps_present(header))
        .then_some(ProtectedReceiptAdmission::PeerTimestampUnavailable)
}

/// Classify the original declaration's compatibility with ordinary UTC admission.
fn source_scale_refusal(scale: SourceScale) -> Option<ProtectedReceiptAdmission> {
    match scale {
        SourceScale::UnsmearedUtc => None,
        SourceScale::Unknown => Some(ProtectedReceiptAdmission::SourceScaleUnknown),
        SourceScale::Smeared => Some(ProtectedReceiptAdmission::SourceScaleSmeared),
    }
}

/// Compare modeled `FILETIME` values only for their bound original history.
#[cfg(all(test, any(windows, target_os = "linux")))]
fn check_fixture_native_inputs(
    fixture: &FixtureNativeInputs,
    history: &Arc<ManagedProtectedHistory>,
    admission: ProtectedReceiptAdmission,
) -> ReceivingDecision {
    let Some((_, capture)) = fixture
        .captures
        .iter()
        .find(|(original, _)| Arc::ptr_eq(original, history))
    else {
        return ReceivingDecision::Complete(ProtectedReceiptAdmission::ForeignReceipt);
    };
    if let Err(refusal) = check_native_filetime_order(capture.filetime) {
        return ReceivingDecision::Complete(refusal);
    }
    let [first, _, last]: [u64; 3] = capture.filetime;
    let span: NativeCaptureExtent =
        NativeCaptureExtent::fixture(capture.qpc, [first, last], fixture.job_brackets);
    if let Some(JobClockEvidence {
        brackets: [opening, closing],
        ..
    }) = fixture.job_brackets
        && let Err(refusal) = span.check_job_brackets(opening, closing)
    {
        return ReceivingDecision::Complete(ProtectedReceiptAdmission::NativeJobCaptures(refusal));
    }
    ReceivingDecision::FixtureSpan { span, admission }
}

/// Check the original job-wide Windows reads and each receipt's own capture span.
/// A checked span is necessary for a mapping lease. No clock is read here.
/// # Errors
/// Preserve the earlier job-wide refusal, then the original QPC-span refusal.
/// Refuse a decrease in the raw `FILETIME` or a span outside its original job.
#[cfg(windows)]
fn check_windows_mapping_inputs(
    clock_check: JobClockCheck,
    captures: [Option<ProtectedNativeClockObservation>; 3],
) -> Result<(ProtectedNativeCaptureSpan, Option<JobClockEvidence>), ProtectedReceiptAdmission> {
    let job_brackets: Option<JobClockEvidence> = match clock_check {
        JobClockCheck::Observed(result) => {
            Some(result.map_err(ProtectedReceiptAdmission::ClockObservations)?)
        }
        #[cfg(test)]
        JobClockCheck::Controlled => None,
    };
    let span: ProtectedNativeCaptureSpan = ProtectedNativeCaptureSpan::from_observations(captures)
        .map_err(ProtectedReceiptAdmission::NativeCaptures)?;
    check_native_filetime_order(
        span.captures()
            .each_ref()
            .map(ClockCoordinates::filetime_100ns),
    )?;
    if let Some(JobClockEvidence {
        brackets: [opening, closing],
        ..
    }) = job_brackets
    {
        span.ordered_extent(job_brackets)
            .check_job_brackets(opening, closing)
            .map_err(ProtectedReceiptAdmission::NativeJobCaptures)?;
    }
    Ok((span, job_brackets))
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
        JobClockCheck, ProtectedNativeCaptureRefusal, ProtectedNativeClockObservation,
        ProtectedReceiptAdmission, ProtectedTimingObservationRefusal, check_windows_mapping_inputs,
    };
    use std::num::NonZeroU64;
    use windows_platform_native::{ClockReadError, LeapPresentation};

    use crate::clock_capture::JobClockBracket;
    use crate::nts_ke_experiment::{
        ManagedAdjustmentRead, ManagedClockRead, RawClockAdjustment, check_managed_job_clock_reads,
    };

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
            check_windows_mapping_inputs(JobClockCheck::Observed(Err(unavailable)), failed_reads)
                .err(),
            Some(ProtectedReceiptAdmission::ClockObservations(unavailable)),
        );
        assert_eq!(
            check_windows_mapping_inputs(JobClockCheck::Controlled, failed_reads).err(),
            Some(ProtectedReceiptAdmission::NativeCaptures(
                ProtectedNativeCaptureRefusal::ReadRefused(before,)
            )),
        );
        assert_eq!(
            check_windows_mapping_inputs(
                JobClockCheck::Controlled,
                [None, failed_reads[0], failed_reads[1]]
            )
            .err(),
            Some(ProtectedReceiptAdmission::NativeCaptures(
                ProtectedNativeCaptureRefusal::Absent
            )),
        );
    }
    /// Preserve exact earlier clock and native refusal precedence before reading a packet span.
    ///
    /// # Panics
    /// Fails if the exact opening or closing cause is lost or a healthy bracket refuses.
    #[test]
    fn windows_mapping_preserves_the_first_original_job_clock_failure() {
        use ProtectedTimingObservationRefusal::{
            AdjustmentReadFailed, ClosingClockRead, OpeningClockRead,
        };

        let valid: ManagedClockRead = ManagedClockRead {
            presentation: Ok(LeapPresentation::Compatibility),
            adjustment: ManagedAdjustmentRead::Scripted(RawClockAdjustment {
                adjustment: 5,
                increment: 7,
                periodic_adjustment_disabled: true,
            }),
            job_clock: Ok(JobClockBracket::fixture(NonZeroU64::MIN, [11, 12], 0)),
        };
        let opening: ManagedClockRead = ManagedClockRead {
            job_clock: Err(ClockReadError::After(7)),
            ..valid
        };
        let closing: ManagedClockRead = ManagedClockRead {
            job_clock: Err(ClockReadError::Before(11)),
            ..valid
        };
        let cases: [([ManagedClockRead; 2], ProtectedTimingObservationRefusal); 3] = [
            (
                [opening, closing],
                OpeningClockRead(ClockReadError::After(7)),
            ),
            (
                [valid, closing],
                ClosingClockRead(ClockReadError::Before(11)),
            ),
            (
                [
                    ManagedClockRead {
                        adjustment: ManagedAdjustmentRead::Native(Err(0)),
                        ..opening
                    },
                    closing,
                ],
                AdjustmentReadFailed,
            ),
        ];
        for (reads, expected) in cases {
            assert_eq!(
                check_managed_job_clock_reads(Some(reads)).err(),
                Some(expected)
            );
        }
        assert!(check_managed_job_clock_reads(Some([valid; 2])).is_ok());
    }
}
