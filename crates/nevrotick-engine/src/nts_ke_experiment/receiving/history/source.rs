// SPDX-License-Identifier: GPL-2.0-only
//! Source-local numerical state carried across ordinary protected invocations.
//! Live mapping, Stop, power and policy authority remain with the receiving owner.

use std::fmt;
use std::net::SocketAddr;
use std::num::NonZeroU64;
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use time_core::{
    DeclaredObservationContext, ExactObservationRow, FixtureConditionedError,
    FixtureConditionedSource, FixtureConditionedView, FixtureContributor, FixtureDelayRatio,
    FixturePeerHalfDelay, FixturePositionRole, FixtureProjectionTerms,
    PreparedFixtureConditionedAppend,
};
use time_domain::{MonotonicDurationNs, MonotonicNs};

use crate::nts_ke_experiment::datagram::ManagedProtectedHistory;
use crate::nts_ke_experiment::managed_preview::ManagedProtectedSeriesReport;
use crate::relative::reference_from_instants;
use crate::{
    ExperimentalReferenceNs, NominalPhaseNs, SoftwareClock, SourceConfigurationSnapshot,
    SourceIdentity, SourcePolicyError,
};

use super::super::{ProtectedReceiptAdmission, ReceivedOrdinaryReceipt};
#[cfg(any(windows, all(test, target_os = "linux")))]
use super::NativeCaptureExtent;
use super::mapping::{
    CalendarGap, HistoryClock, HistoryDeclaration, HistoryMappingGuard, HistoryMappingOwner,
    HistoryMappingRevision,
};
use super::{Preparation, ReceivingGuards, RetiredChart, prepare_sample};

/// The bounded committed epoch, retaining the exact original receipt without worker custody.
struct CommittedSource {
    /// Original immutable clock chart, without live authority.
    clock: Arc<HistoryClock>,
    /// Original packet and enclosing job edges survive delay expiry and path changes.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    capture: NativeCaptureExtent,
    /// The actual original receipt that supplied the terminal observation.
    original: Arc<ManagedProtectedHistory>,
    /// The committed numerical owner, including the original cutoff and admission instant.
    core: FixtureConditionedSource,
    /// Optional bounded path evidence independent of this association's fit.
    delays: Option<PathDelays>,
}

/// Delay evidence can cross a new association only on a declared continuous
/// path. It never supplies an extra fit row, a new cutoff or a live lease.
#[derive(Clone)]
struct PathDelays {
    /// Fixed for this configured path even when every row has expired.
    ratio: FixtureDelayRatio,
    /// Compare allocation identity without keeping the issuer alive.
    issuer: Weak<HistoryMappingOwner>,
    /// Oldest first. Only the occupied prefix participates in a decision.
    rows: [Delay; 6],
    /// Warm up on exactly six accepted observations.
    used: usize,
}

/// One measured peer value with its original inclusive eligibility end.
#[derive(Clone, Copy)]
struct Delay {
    /// Half the adjusted local peer delay, excluding advertised root terms.
    half: FixturePeerHalfDelay,
    /// Independent of later admissions, including on this same path.
    through: MonotonicNs,
}

impl PathDelays {
    /// The last inclusive donor end must precede the leading capture.
    /// Incomplete occupancy is never evidence for restarting a path.
    fn expired_before(&self, sent: MonotonicNs) -> bool {
        self.rows
            .get(..self.used)
            .is_some_and(|occupied: &[Delay]| -> bool {
                !occupied.is_empty()
                    && occupied
                        .iter()
                        .all(|row: &Delay| -> bool { sent > row.through })
            })
    }

    /// Fold in acquisition order on a private proposal. Compare before eviction.
    /// # Errors
    /// Refuse an unbounded end, invalid arithmetic or an excessive sample.
    /// A failed suffix discards the entire proposal, including accepted prefixes.
    fn propose<const N: usize>(
        previous: Option<&Self>,
        prepared: &Preparation<N>,
        inputs: &[HistoryInput; N],
    ) -> Result<Option<Self>, ProtectedReceiptAdmission> {
        let Some(ratio) = prepared.declaration.delay_ratio else {
            return Ok(None);
        };
        let mut proposal: Option<Self> = previous.cloned();
        for input in inputs {
            if input.through == MonotonicNs::new(u64::MAX) {
                return Err(ProtectedReceiptAdmission::Deadline);
            }
            let incoming: Delay = Delay {
                half: input.half,
                through: input.through,
            };
            let path: &mut Self = proposal.get_or_insert_with(|| -> Self {
                Self {
                    ratio,
                    issuer: prepared.mapping.issuer(),
                    rows: [incoming; 6],
                    used: 0,
                }
            });
            if let Some(slot) = path.rows.get_mut(path.used) {
                *slot = incoming;
                path.used += 1;
            } else {
                ratio
                    .check_six(
                        &path
                            .rows
                            .map(|row: Delay| -> FixturePeerHalfDelay { row.half }),
                        incoming.half,
                    )
                    .map_err(core_error)?;
                path.rows.rotate_left(1);
                path.rows[5] = incoming;
            }
        }
        Ok(proposal)
    }
}

/// One original contribution to a protected history epoch.
///
/// The key identifies a receipt only within the enclosing epoch.
/// Both times are historical coordinates on that catalogue's monotonic chart.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "inspect the receipt within its original series context"]
pub struct ProtectedSeriesInput {
    /// Observation label copied from the committed input.
    key: NonZeroU64,
    /// The trailing receive, never advanced by fitting or prediction.
    received: MonotonicNs,
    /// Last eligible input coordinate, inclusive.
    through: MonotonicNs,
}

impl ProtectedSeriesInput {
    /// Read the key of the original committed row.
    #[must_use]
    pub const fn observation_key(self) -> NonZeroU64 {
        self.key
    }

    /// Read the original trailing receive on the source chart.
    #[must_use]
    pub const fn received_at(self) -> MonotonicNs {
        self.received
    }

    /// Read the inclusive input cutoff. Other guards can refuse earlier.
    #[must_use]
    pub const fn valid_through(self) -> MonotonicNs {
        self.through
    }
}

impl fmt::Debug for ProtectedSeriesInput {
    /// Keep the original key and time coordinates private.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("ProtectedSeriesInput { .. }")
    }
}

/// Original committed history of one laboratory job, without live authority.
/// A single row establishes warmup only. The default three rows form a series.
/// Replacing a slot cannot change these facts or grant a new lifetime.
#[derive(Eq, PartialEq)]
#[must_use = "keep the original context with all committed inputs"]
pub struct ProtectedSeriesEvidence<const N: usize = 3> {
    /// Logical source and the five generations supplied to Core.
    context: DeclaredObservationContext,
    /// The actual guarded Core admission on the same chart.
    admitted: MonotonicNs,
    /// Original input order, including any warmup replies.
    inputs: [ProtectedSeriesInput; N],
}

impl<const N: usize> ProtectedSeriesEvidence<N> {
    /// Inspect the original chart declaration. Equal labels alone do not
    /// establish common ownership or physical clock continuity.
    #[must_use]
    pub const fn context(&self) -> DeclaredObservationContext {
        self.context
    }

    /// Read the guarded admission of the complete epoch.
    #[must_use]
    pub const fn admitted_at(&self) -> MonotonicNs {
        self.admitted
    }

    /// Borrow exactly the committed contributions in request order.
    #[must_use]
    pub const fn inputs(&self) -> &[ProtectedSeriesInput; N] {
        &self.inputs
    }
}

impl<const N: usize> fmt::Debug for ProtectedSeriesEvidence<N> {
    /// Keep the labels and original observations private.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("ProtectedSeriesEvidence { .. }")
    }
}

/// One catalogue position's exclusive numerical owner and persistent monotonic chart.
/// The owner stores historical state. Its observations confer no current authority.
pub(crate) struct SourceHistory {
    /// Exact logical source identity from the original catalogue.
    source: SourceIdentity,
    /// Nonzero label allocated from that catalogue position.
    logical: NonZeroU64,
    /// Immutable origin for all this source's checked receipt coordinates.
    origin: Instant,
    /// Next unique association identity; exhaustion is permanent.
    next: Option<NonZeroU64>,
    /// Greatest actual processing observation, including refused invocations.
    greatest: Option<Instant>,
    /// At most one committed association epoch, replaced only after a successful append.
    committed: Option<CommittedSource>,
}

impl SourceHistory {
    /// Create an empty historical destination at the source owner's original instant.
    pub(crate) const fn new(source: SourceIdentity, logical: NonZeroU64, origin: Instant) -> Self {
        Self {
            source,
            logical,
            origin,
            next: Some(NonZeroU64::MIN),
            greatest: None,
            committed: None,
        }
    }

    /// Reserve one non-reused identity for the exact source before acquisition.
    /// A refused or abandoned invocation never returns its identity to the owner.
    /// # Errors
    /// Refuse a foreign source or exhausted identity sequence without issuing an attempt.
    pub(crate) fn begin(
        &mut self,
        expected: &SourceConfigurationSnapshot,
    ) -> Result<SourceAttempt<'_>, SourcePolicyError> {
        if !self.source.same_source(expected.source_identity()) {
            return Err(SourcePolicyError::Foreign);
        }
        let invocation: NonZeroU64 = self.next.ok_or(SourcePolicyError::Unavailable)?;
        self.next = invocation.checked_add(1);
        Ok(SourceAttempt {
            owner: self,
            expected: expected.clone(),
            invocation,
            association: None,
            opportunity: Some(invocation),
            #[cfg(test)]
            transpose_frames: false,
            #[cfg(test)]
            publications: 0,
            pass: PassUse::Other,
            binding: None,
        })
    }

    /// Even an abandoned successor consumes an identity. Exhaustion after
    /// the final reservation leaves that reservation current.
    pub(in crate::nts_ke_experiment) fn latest_attempt(
        &self,
        expected: &SourceConfigurationSnapshot,
        invocation: NonZeroU64,
    ) -> bool {
        self.source.same_source(expected.source_identity())
            && self.next == invocation.checked_add(1)
    }

    /// Match the retained donor path for refusal attribution only. This
    /// grants neither a projection nor a fresh lease on the older fit.
    pub(in crate::nts_ke_experiment) fn retains_path(
        &self,
        expected: &SourceConfigurationSnapshot,
        peer: SocketAddr,
    ) -> bool {
        self.committed
            .as_ref()
            .is_some_and(|epoch: &CommittedSource| -> bool {
                epoch.delays.is_some()
                    && epoch.original.configuration().same_configuration(expected)
                    && epoch.original.history().endpoints().1 == peer
            })
    }

    /// Identify this installed slot independently of which views still project.
    #[must_use]
    pub(crate) const fn logical_source(&self) -> NonZeroU64 {
        self.logical
    }

    /// Borrow the original measured chart and its catalogue origin while the
    /// source is locked. An old epoch at an absent position cannot anchor a pass.
    pub(in crate::nts_ke_experiment) fn reference_clock(
        &self,
    ) -> Option<(Instant, &Arc<HistoryClock>)> {
        let epoch: &CommittedSource = self.committed.as_ref()?;
        Some((self.origin, &epoch.clock))
    }

    /// Borrow the measured anchor's whole exchange under the original slot lock.
    /// # Errors
    /// Empty history cannot supply a calendar for a comparison.
    pub(crate) fn exchange_calendar(
        &self,
    ) -> Result<&time_domain::LeapInterpretation, crate::ProtectedHistoryError> {
        let (_, clock): (Instant, &Arc<HistoryClock>) =
            self.reference_clock()
                .ok_or(crate::ProtectedHistoryError::Core(
                    FixtureConditionedError::Anchor,
                ))?;
        Ok(clock.exchange())
    }

    /// Recheck the measured anchor before returning a new historical projection.
    /// Every other view must already match its allocation and projection chart.
    /// # Errors
    /// Keep historical reports readable but refuse renewed use after retirement.
    pub(crate) fn check_calendar(
        &self,
        policy: &crate::source_policy::PolicyGuard<'_>,
    ) -> Result<(), crate::ProtectedHistoryError> {
        use crate::ProtectedHistoryError::{MappingWithdrawn, Policy};
        if let Some(required) = policy.calendar().map_err(Policy)? {
            let epoch: &CommittedSource = self.committed.as_ref().ok_or(MappingWithdrawn)?;
            if !required.admits(
                &epoch.clock,
                epoch.core.history().context().mapping_generation(),
            ) {
                return Err(MappingWithdrawn);
            }
        }
        Ok(())
    }

    /// Keep the measured anchor usable throughout a new projection.
    /// # Errors
    /// Refuse a missing anchor or unavailable original chart. Historical
    /// readback of already sealed geometry needs no new projection grant.
    pub(crate) fn projection_guard(&self) -> Result<impl Drop + '_, crate::ProtectedHistoryError> {
        let (_, clock): (Instant, &Arc<HistoryClock>) =
            self.reference_clock()
                .ok_or(crate::ProtectedHistoryError::Core(
                    FixtureConditionedError::Anchor,
                ))?;
        clock
            .read()
            .map_err(|_: ProtectedReceiptAdmission| crate::ProtectedHistoryError::MappingWithdrawn)
    }

    /// Measure the comparison instant on the catalogue's immutable origin.
    /// # Errors
    /// Refuse a reversal or a coordinate outside the Core representation.
    pub(crate) fn comparison_time(
        &self,
        at: Instant,
    ) -> Result<MonotonicNs, FixtureConditionedError> {
        coordinate(self.origin, at)
            .map_err(|_: ProtectedReceiptAdmission| FixtureConditionedError::Chronology)
    }

    /// Read only the exact committed population belonging to this terminal allocation.
    /// A different width or a later commit with identical numbers cannot supply it.
    /// Publication checked every stamp against its original row before the swap.
    #[must_use]
    pub(in crate::nts_ke_experiment) fn series_for<const N: usize>(
        &self,
        terminal: &Arc<ManagedProtectedHistory>,
    ) -> Option<ProtectedSeriesEvidence<N>> {
        let epoch: &CommittedSource = self.committed.as_ref()?;
        if !Arc::ptr_eq(&epoch.original, terminal) {
            return None;
        }
        let (admitted, stamps, _): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
            epoch.core.committed_timing()?;
        let originals: &[FixtureContributor; N] = stamps.try_into().ok()?;
        Some(ProtectedSeriesEvidence {
            context: epoch.core.history().context(),
            admitted,
            inputs: originals.map(|stamp: FixtureContributor| ProtectedSeriesInput {
                key: stamp.key(),
                received: stamp.received_at(),
                through: stamp.valid_through(),
            }),
        })
    }

    /// Borrow this slot's newest committed fit on the measured anchor's original clock.
    /// Equal generation numbers alone cannot identify the same clock declaration.
    /// # Errors
    /// Reject missing history, a foreign chart or Core's projection refusal.
    pub(crate) fn project_on(
        &self,
        first: &Self,
        at: MonotonicNs,
        horizon: MonotonicDurationNs,
    ) -> Result<FixtureConditionedView<'_>, FixtureConditionedError> {
        let epoch: &CommittedSource = self
            .committed
            .as_ref()
            .ok_or(FixtureConditionedError::Anchor)?;
        let anchor: &CommittedSource = first
            .committed
            .as_ref()
            .ok_or(FixtureConditionedError::Anchor)?;
        // A position that expires at projection will not reach the subsequent
        // comparison of live views. It must still belong to the same chart.
        if self.origin != first.origin
            || !Arc::ptr_eq(&epoch.clock, &anchor.clock)
            || !epoch
                .core
                .history()
                .context()
                .shares_projection_chart(anchor.core.history().context())
        {
            return Err(FixtureConditionedError::Chart);
        }
        let newest: &ExactObservationRow = epoch
            .core
            .history()
            .newest_row()
            .ok_or(FixtureConditionedError::Anchor)?;
        epoch.core.project_latest(newest, at, horizon)
    }

    /// Observe the terminal allocation across attempts without keeping the packet alive.
    #[cfg(test)]
    #[must_use]
    pub(in crate::nts_ke_experiment) fn terminal_witness(
        &self,
    ) -> Option<Weak<ManagedProtectedHistory>> {
        self.committed
            .as_ref()
            .map(|epoch: &CommittedSource| Arc::downgrade(&epoch.original))
    }

    /// Check a pass-local absence against this locked position, both at
    /// preparation and at comparison. A missing stamp cannot displace
    /// a live fit. A proven conflict withholds only this pass's vote.
    /// # Errors
    /// Refuse an unrelated chart or incomplete timing. Only a conflict may
    /// withhold a vote across the exact retirement recorded by this policy.
    /// The prior epoch remains intact on both success and refusal.
    fn check_absence(&self, gap: &UnmeasuredSeries) -> Result<(), ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{
            Deadline, ForeignMapping, HistoryNumerics, HistoryPresent,
        };

        let Some(previous): Option<&CommittedSource> = self.committed.as_ref() else {
            return Ok(());
        };
        let first: &ManagedProtectedHistory = &gap.originals[0];
        let context: DeclaredObservationContext = previous.core.history().context();
        if previous
            .original
            .history()
            .same_ke_association(first.history())
        {
            return Err(ProtectedReceiptAdmission::HistoryDuplicate);
        }
        // The replacement has to use the measured chart of this pass. Its
        // predecessor identifies a withheld fit, never a donor or a vote.
        let same: bool =
            Arc::ptr_eq(&previous.clock, &gap.clock) && context.shares_projection_chart(gap.chart);
        let successor: bool = gap.reason == CalendarGap::Conflict
            && context.configuration_generation() == gap.chart.configuration_generation()
            && match &gap.retired {
                Some(RetiredChart::Movement(original)) => {
                    // Check both declarations against their actual allocations.
                    original.ptr_eq(&Arc::downgrade(&previous.clock))
                        && context.clock_generation() == previous.clock.generation
                        && context.mapping_generation()
                            == previous.clock.reference.frames().source_generation()
                        && gap.chart.clock_generation() == gap.clock.generation
                        && gap.chart.mapping_generation()
                            == gap.clock.reference.frames().source_generation()
                }
                Some(RetiredChart::Calendar(original)) => {
                    original.ptr_eq(&Arc::downgrade(&previous.clock))
                        && context.clock_generation() == gap.chart.clock_generation()
                        && context.mapping_generation().checked_add(1)
                            == Some(gap.chart.mapping_generation())
                }
                None => false,
            };
        if !previous
            .original
            .configuration()
            .same_configuration(first.configuration())
            || !(same || successor)
            || gap.chart.path_generation() < context.path_generation()
        {
            return Err(ForeignMapping);
        }
        let sent: MonotonicNs = coordinate(self.origin, first.history().captures()[0].monotonic())?;
        let (admitted, stamps, _): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
            previous.core.committed_timing().ok_or(HistoryNumerics)?;
        // A terminal-only job commits one complete row. A fit commits three.
        // Publication matched every timing entry to its original row.
        if !matches!(stamps.len(), 1 | 3)
            || stamps.len() != previous.core.history().original_rows().len()
        {
            return Err(HistoryNumerics);
        }
        if sent < admitted {
            return Err(Deadline);
        }
        // The complete authenticated triplet contradicted independent
        // calendar knowledge. Neither its timestamps nor the retained
        // fit may vote in its place. No history or expiry is changed.
        if gap.reason == CalendarGap::Conflict {
            return Ok(());
        }
        if stamps
            .iter()
            .any(|stamp: &FixtureContributor| -> bool { sent <= stamp.valid_through() })
            || previous
                .delays
                .as_ref()
                .is_some_and(|path: &PathDelays| -> bool { !path.expired_before(sent) })
        {
            return Err(HistoryPresent);
        }
        Ok(())
    }

    /// Borrow the actual committed numerical owner, if any.
    #[must_use]
    pub(crate) fn committed(&self) -> Option<&FixtureConditionedSource> {
        self.committed
            .as_ref()
            .map(|epoch: &CommittedSource| &epoch.core)
    }

    /// Return the greatest original processing observation without advancing it.
    #[must_use]
    pub(crate) const fn floor(&self) -> Option<Instant> {
        self.greatest
    }

    /// Exercise the last identity without executing every preceding job.
    /// # Panics
    /// Refuse to alter a slot that already issued an identity.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn reserve_only_final_for_test(&mut self) {
        assert_eq!(self.next, Some(NonZeroU64::MIN));
        self.next = Some(NonZeroU64::MAX);
    }

    /// Observe the unspent association identity without beginning another job.
    #[cfg(test)]
    #[must_use]
    pub(in crate::nts_ke_experiment) const fn next_invocation(&self) -> Option<NonZeroU64> {
        self.next
    }
}

/// Keep an absent lease distinct from a refusal while using a supplied lease.
#[derive(Clone, Copy, Eq, PartialEq)]
enum PassUse {
    /// No independent working-group comparison.
    Other,
    /// Requested before the worker receives this job.
    Working,
    /// An ordered score update requires a measurement unless a complete
    /// authenticated series proves a conflict with the independent calendar.
    ScoredReplacement,
    /// Three ordinary replies reached the receiver with no lease supplied.
    Unmapped,
}

/// Exclusive source custody for one invocation. Numerical preparation never publishes
/// and the actual receiving owner must recheck the final live authority.
#[must_use = "retain the original source through receipt retirement"]
pub(crate) struct SourceAttempt<'owner> {
    /// The original catalogue position's mutable numerical state.
    owner: &'owner mut SourceHistory,
    /// The exact source configuration selected before acquisition.
    expected: SourceConfigurationSnapshot,
    /// Non-reused identity for this association.
    invocation: NonZeroU64,
    /// Actual original association allocation bound before submission.
    association: Option<Arc<()>>,
    /// The only opportunity to prepare received numerics for this invocation.
    opportunity: Option<NonZeroU64>,
    /// Controlled mislabelling before numerical staging, without changing the issuer.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) transpose_frames: bool,
    /// Observe actual replacements even when the same reports are delivered twice.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) publications: usize,
    /// A working pass may check an absence. Any complete series may lack a lease.
    pass: PassUse,
    /// Pass-local publication or absence. A refused absence retains just
    /// the original cause and cannot transfer a binding.
    binding: Option<Result<CatalogueBinding, ProtectedReceiptAdmission>>,
}

/// A checked absence grants no vote and installs no persistent history.
/// The catalogue may recheck it until replacement or the first input expiry.
struct UnmeasuredSeries {
    /// Checked across all contributors before binding the original triplet.
    reason: CalendarGap,
    /// The exact three joined receipts, in exchange order.
    originals: [Arc<ManagedProtectedHistory>; 3],
    /// Source, invocation and clock generations spent by this attempt.
    chart: DeclaredObservationContext,
    /// Original clock allocation, including when this is position zero.
    clock: Arc<HistoryClock>,
    /// Recheck the same predecessor against the locked position at comparison.
    retired: Option<RetiredChart>,
    /// Inclusive minimum of all three original eligibility ends.
    through: MonotonicNs,
}

/// Revocable custody for the original position. Ordered replacements retain
/// untouched bindings. No binding escapes on a historical report.
pub(crate) struct CatalogueBinding {
    /// Retained even for a position which has no vote.
    mapping: HistoryMappingRevision,
    /// A measured binding must instead match the exact committed series.
    missing: Option<UnmeasuredSeries>,
}

impl CatalogueBinding {
    /// Reconcile the sealed decision with the original series before handoff.
    /// This never renews authority. Even a measured position that expired
    /// before projection must still identify its committed triplet.
    pub(in crate::nts_ke_experiment) fn matches_member(
        &self,
        report: &ManagedProtectedSeriesReport,
        role: FixturePositionRole,
    ) -> bool {
        match role {
            FixturePositionRole::Unmeasured => {
                self.missing
                    .as_ref()
                    .is_some_and(|gap: &UnmeasuredSeries| -> bool {
                        report.matches_unmeasured(&gap.originals)
                    })
            }
            FixturePositionRole::ExpiredAtProjection
            | FixturePositionRole::Sibling
            | FixturePositionRole::ComparedOnly
            | FixturePositionRole::OuterSupporter => {
                self.missing.is_none() && report.committed_terminal().is_some()
            }
        }
    }

    /// Borrow the original revision for the all-position closing check.
    pub(in crate::nts_ke_experiment) const fn mapping(&self) -> &HistoryMappingRevision {
        &self.mapping
    }

    /// Return the independent cutoff only for a checked absence.
    #[must_use]
    pub(crate) fn absence_through(&self) -> Option<MonotonicNs> {
        self.missing
            .as_ref()
            .map(|gap: &UnmeasuredSeries| gap.through)
    }

    /// Only a verified conflict supplies an on-turn nonvoter. Use the
    /// leading send from the original triplet matched under the slot lock.
    #[must_use]
    pub(crate) fn conflict_send(&self) -> Option<Instant> {
        let gap: &UnmeasuredSeries = self.missing.as_ref()?;
        (gap.reason == CalendarGap::Conflict)
            .then(|| gap.originals[0].history().captures()[0].monotonic())
    }

    /// Carry the original triplet's identity and earliest cutoff to Core.
    /// The catalogue has matched the locked slot and its operator declaration.
    #[must_use]
    pub(in crate::nts_ke_experiment) fn absence_declaration(
        &self,
        operator: time_core::DeclaredOperator,
        horizon: MonotonicDurationNs,
    ) -> Option<time_core::FixtureSeriesDeclaration> {
        let gap: &UnmeasuredSeries = self.missing.as_ref()?;
        Some(time_core::FixtureSeriesDeclaration::new(
            gap.chart,
            operator,
            horizon,
            gap.through,
        ))
    }

    /// Exchange only the first two original allocations for a controlled
    /// handoff. Refuse a measured slot or an indistinguishable substitution.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn transpose_absence(&mut self) -> bool {
        let Some(gap) = &mut self.missing else {
            return false;
        };
        if Arc::ptr_eq(&gap.originals[0], &gap.originals[1]) {
            return false;
        }
        gap.originals.swap(0, 1);
        true
    }

    /// Reconcile a nonvoting position under the locked original slots.
    /// A later abandoned invocation also consumes the old opportunity.
    pub(crate) fn matches_absence(
        &self,
        report: &ManagedProtectedSeriesReport,
        slot: &SourceHistory,
        first: &SourceHistory,
    ) -> bool {
        let (Some(gap), Some(anchor)) = (&self.missing, &first.committed) else {
            return false;
        };
        slot.check_absence(gap).is_ok()
            && slot.latest_attempt(report.configuration(), gap.chart.association_generation())
            && slot.logical == gap.chart.logical_source()
            && slot.origin == first.origin
            && Arc::ptr_eq(&gap.clock, &anchor.clock)
            && gap
                .chart
                .shares_projection_chart(anchor.core.history().context())
            && report.matches_unmeasured(&gap.originals)
    }
}

/// Checked receipt-derived numerics and independent mapping declarations supplied
/// by the actual receiving owner. The Core constructors recheck its numeric domain.
pub(super) struct HistorySample {
    /// Checked nominal phase in rational nanoseconds, retained until Core conversion.
    pub(super) phase: NominalPhaseNs,
    /// Original peer half-delay before advertised root contributions.
    pub(super) half: FixturePeerHalfDelay,
    /// Peer distance used for weighting, in seconds.
    pub(super) peer_distance: f64,
    /// Keep root half-delay, dispersion and skew together. Defer any refusal
    /// until the exact reference and observation have been checked.
    pub(super) projection: Result<FixtureProjectionTerms, ProtectedReceiptAdmission>,
}

impl SourceAttempt<'_> {
    /// Keep the old allocation available for a nonblocking read through the
    /// final swap. The caller retains the exclusive source slot throughout.
    pub(super) fn previous_clock(&self) -> Option<Arc<HistoryClock>> {
        let previous: &Arc<HistoryClock> = self.owner.reference_clock()?.1;
        Some(Arc::clone(previous))
    }

    /// Snapshot this attempt's actual publication before transferring its
    /// mapping. Never fall back to history left in the slot by a previous job.
    #[must_use]
    pub(in crate::nts_ke_experiment) fn published_series<const N: usize>(
        &self,
        terminal: &Arc<ManagedProtectedHistory>,
    ) -> Option<ProtectedSeriesEvidence<N>> {
        if self.binding.as_ref()?.as_ref().ok()?.missing.is_some() {
            return None;
        }
        let evidence: ProtectedSeriesEvidence<N> = self.owner.series_for(terminal)?;
        (evidence.context.association_generation() == self.invocation).then_some(evidence)
    }

    /// Select working-group comparison before the worker receives the job.
    pub(in crate::nts_ke_experiment) fn request_working_pass(&mut self) {
        self.pass = PassUse::Working;
    }

    /// Select the stricter replacement rule before the ordered job starts.
    pub(in crate::nts_ke_experiment) fn request_scored_replacement(&mut self) {
        self.pass = PassUse::ScoredReplacement;
    }

    /// Keep the missing lease for both collection and comparison. Only
    /// the original ordered triplet can identify this unmapped attempt.
    /// This grants no vote and cannot relabel a refused lease.
    pub(super) fn note_missing_mapping(&mut self) {
        self.pass = PassUse::Unmapped;
    }

    /// Retain the identity only for the complete, ordered originals of
    /// this attempt. No numerical proposal or later read may stand in.
    pub(in crate::nts_ke_experiment) fn unmapped_invocation(
        &self,
        receipts: [&ReceivedOrdinaryReceipt; 3],
    ) -> Option<NonZeroU64> {
        (self.pass == PassUse::Unmapped
            && self.binding.is_none()
            && self.opportunity == Some(self.invocation)
            && receipts[2].observed_at == self.floor()
            && receipts.iter().all(|r: &&ReceivedOrdinaryReceipt| -> bool {
                r.admission() == ProtectedReceiptAdmission::MappingUnavailable
                    && self.belongs_to_original(&r.history)
            })
            && super::check_series(receipts).is_ok())
        .then_some(self.invocation)
    }

    /// Snapshot only the local absence decision before transferring
    /// the binding. A measured publication has no such decision.
    pub(in crate::nts_ke_experiment) fn unmeasured_admission(
        &self,
    ) -> Option<Result<(), ProtectedReceiptAdmission>> {
        match self.binding.as_ref()? {
            Err(refusal) => Some(Err(*refusal)),
            Ok(binding) if binding.missing.is_some() => Some(Ok(())),
            Ok(_) => None,
        }
    }

    /// Transfer this invocation's checked disposition to its catalogue once.
    pub(in crate::nts_ke_experiment) fn take_binding(&mut self) -> Option<CatalogueBinding> {
        self.binding.take()?.ok()
    }

    /// Bind this exclusive attempt to its one actual original prepared job.
    /// # Errors
    /// Refuse foreign or repeated binding, or a job started before this source’s last read.
    pub(in crate::nts_ke_experiment::receiving) fn bind_original(
        &mut self,
        expected: &SourceConfigurationSnapshot,
        association: &Arc<()>,
        origin: Instant,
    ) -> Result<(), ProtectedReceiptAdmission> {
        if !self.expected.same_configuration(expected) {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
        if self.association.is_some() {
            return Err(ProtectedReceiptAdmission::HistoryDuplicate);
        }
        self.check_chronology(origin)?;
        self.association = Some(Arc::clone(association));
        Ok(())
    }

    /// Compare the original allocation and definition, even for an equal label.
    fn belongs_to_original(&self, original: &ManagedProtectedHistory) -> bool {
        self.expected.same_configuration(original.configuration())
            && self
                .association
                .as_ref()
                .is_some_and(|association: &Arc<()>| {
                    original.history().belongs_to_association(association)
                })
    }

    /// A new association cannot replay the current observation or begin behind
    /// the actual admission retained by the previous committed Core history.
    /// # Errors
    /// Preserve the prior epoch on a duplicate, missing timing or reversed chart.
    fn check_replacement(
        &self,
        original: &ManagedProtectedHistory,
        observed: Instant,
    ) -> Result<(), ProtectedReceiptAdmission> {
        let Some(previous): Option<&CommittedSource> = self.owner.committed.as_ref() else {
            return Ok(());
        };
        if previous
            .original
            .history()
            .same_ke_association(original.history())
        {
            return Err(ProtectedReceiptAdmission::HistoryDuplicate);
        }
        let (admitted, _, _): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
            previous
                .core
                .committed_timing()
                .ok_or(ProtectedReceiptAdmission::HistoryNumerics)?;
        if coordinate(self.owner.origin, observed)? < admitted {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        Ok(())
    }
    /// Return the last actual observation for initializing this invocation's chronology.
    #[must_use]
    pub(crate) const fn floor(&self) -> Option<Instant> {
        self.owner.floor()
    }

    /// Compare an original acquisition or processing instant on this slot's chart.
    /// An abandoned preparation spends its identity without advancing the read floor.
    /// # Errors
    /// Refuse an instant before the chart origin or greatest processing observation.
    fn check_chronology(&self, actual: Instant) -> Result<(), ProtectedReceiptAdmission> {
        if actual < self.owner.greatest.unwrap_or(self.owner.origin) {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        Ok(())
    }

    /// Record a new actual processing observation, including on refused paths.
    /// # Errors
    /// Refuse a time before the chart origin or previous greatest read, preserving the floor.
    pub(crate) fn observe(&mut self, actual: Instant) -> Result<(), ProtectedReceiptAdmission> {
        self.check_chronology(actual)?;
        self.owner.greatest = Some(actual);
        Ok(())
    }

    /// Spend this invocation once on its original receipts and chart.
    /// # Errors
    /// Refuse repeated preparation, foreign receipt, chronology or invalid Core numeric input.
    fn take_chart<const N: usize>(
        &mut self,
        receipts: &[&ReceivedOrdinaryReceipt; N],
        prepared: &Preparation<N>,
    ) -> Result<DeclaredObservationContext, ProtectedReceiptAdmission> {
        let invocation: NonZeroU64 = self
            .opportunity
            .take()
            .ok_or(ProtectedReceiptAdmission::HistoryDuplicate)?;
        if !matches!(N, 1 | 3)
            || !receipts.iter().all(|receipt: &&ReceivedOrdinaryReceipt| {
                self.belongs_to_original(&receipt.history)
            })
        {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
        self.observe(prepared.at)?;
        let clock: NonZeroU64 = prepared.declaration.clock.generation;
        let mapping: NonZeroU64 = prepared.mapping.revision();
        #[cfg(test)]
        let (clock, mapping): (NonZeroU64, NonZeroU64) = if self.transpose_frames {
            (mapping, clock)
        } else {
            (clock, mapping)
        };
        Ok(DeclaredObservationContext::new(
            self.owner.logical,
            self.expected.generation(),
            invocation,
            clock,
            mapping,
            prepared.declaration.path_generation,
        ))
    }

    /// Check a missing timestamp only on request. For a conflicting warning
    /// consume the existing preparation once. The comparison must reacquire
    /// the same mapping and clock, even for a nonvoting position.
    pub(super) fn record_unmeasured<const N: usize>(
        &mut self,
        receipts: &[&ReceivedOrdinaryReceipt; N],
        prepare: impl FnOnce(&mut Self) -> Result<Preparation<N>, ProtectedReceiptAdmission>,
    ) {
        // A missing stamp cannot advance a scored replacement. A complete
        // triplet still has to prove the conflict under its original guards.
        let requested: bool = match self.pass {
            PassUse::Working => true,
            PassUse::ScoredReplacement => {
                receipts.iter().all(|receipt: &&ReceivedOrdinaryReceipt| {
                    receipt.admission() == ProtectedReceiptAdmission::MappingUnavailable
                })
            }
            PassUse::Other | PassUse::Unmapped => false,
        };
        if requested && self.binding.is_none() {
            self.binding = Some(if self.opportunity.is_some() {
                prepare(self)
                    .and_then(|inputs: Preparation<N>| self.check_unmeasured(receipts, inputs))
            } else {
                Err(ProtectedReceiptAdmission::HistoryDuplicate)
            });
        }
    }

    /// Bind the unmeasured triplet to the original catalogue. Check complete
    /// inputs, including any contradictory row, through numerical construction.
    /// Never stage a Core append, even for the compatible neighbors.
    /// # Errors
    /// Preserve the first refusal from the lease, guarded inputs, neighboring
    /// measurement, cutoff conversion or original slot.
    fn check_unmeasured<const N: usize>(
        &mut self,
        receipts: &[&ReceivedOrdinaryReceipt; N],
        prepared: Preparation<N>,
    ) -> Result<CatalogueBinding, ProtectedReceiptAdmission> {
        let chart: DeclaredObservationContext = self.take_chart(receipts, &prepared)?;
        let mut missing: bool = false;
        for (index, receipt) in receipts.iter().enumerate() {
            match receipt.admission() {
                ProtectedReceiptAdmission::PeerTimestampUnavailable => missing = true,
                ProtectedReceiptAdmission::MappingUnavailable => {
                    HistoryInput::new(self.owner.origin, chart, receipt, &prepared, index)?;
                }
                refusal => return Err(refusal),
            }
        }
        let reason: CalendarGap = match (missing, prepared.first_conflict()) {
            (true, Some(conflict)) => return Err(conflict),
            (false, None) => return Err(ProtectedReceiptAdmission::ForeignReceipt),
            (true, None) => CalendarGap::MissingTimestamp,
            (false, Some(_)) => CalendarGap::Conflict,
        };
        let through: Instant = prepared
            .validity
            .into_iter()
            .map(|value: super::ReceiptValidity| value.through)
            .min()
            .ok_or(ProtectedReceiptAdmission::Deadline)?;
        let [first, middle, last] = prepared.originals.as_slice() else {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        };
        let gap: UnmeasuredSeries = UnmeasuredSeries {
            reason,
            originals: [first, middle, last].map(Arc::clone),
            chart,
            clock: prepared.declaration.clock,
            retired: prepared.retired,
            through: coordinate(self.owner.origin, through)?,
        };
        self.owner.check_absence(&gap)?;
        Ok(CatalogueBinding {
            mapping: prepared.mapping,
            missing: Some(gap),
        })
    }

    /// Determine the prior population from immutable inputs and the exclusively
    /// held source. A later decision can expire that population, never shrink it.
    /// # Errors
    /// Refuse a regressed generation or changed rule on the same path, even
    /// across clocks. Only a new configuration, an explicit path advance or
    /// full expiry before acquisition can start a new delay window. Live
    /// donors require the same peer, clock, issuer and revision.
    fn delay_donors<const N: usize>(
        &self,
        prepared: &Preparation<N>,
    ) -> Result<Option<(&ManagedProtectedHistory, &PathDelays)>, ProtectedReceiptAdmission> {
        use ProtectedReceiptAdmission::{
            Deadline, ForeignMapping, ForeignReceipt, HistoryNumerics,
        };

        let current: &HistoryDeclaration = &prepared.declaration;
        let first: &ManagedProtectedHistory = prepared.originals.first().ok_or(ForeignReceipt)?;
        let peer: SocketAddr = first.history().endpoints().1;
        if current.delay_ratio.is_some()
            && prepared.originals.iter().chain(&prepared.opener).any(
                |row: &Arc<ManagedProtectedHistory>| -> bool {
                    row.history().endpoints().1 != peer
                },
            )
        {
            return Err(ForeignMapping);
        }
        let Some(previous) = &self.owner.committed else {
            return Ok(None);
        };
        if !previous
            .original
            .configuration()
            .same_configuration(&self.expected)
        {
            return Ok(None);
        }
        let context: DeclaredObservationContext = previous.core.history().context();
        // Expiry retires measurements, never the configured rule. A new clock
        // cannot silently disable, enable or relax screening on the same path.
        let original_ratio: Option<FixtureDelayRatio> =
            previous.delays.as_ref().map(|path: &PathDelays| path.ratio);
        if current.path_generation < context.path_generation()
            || (current.path_generation == context.path_generation()
                && current.delay_ratio != original_ratio)
        {
            return Err(ForeignMapping);
        }
        let Some(delays) = &previous.delays else {
            return Ok(None);
        };
        let opening: &ManagedProtectedHistory = prepared.opener.as_deref().unwrap_or(first);
        let sent: MonotonicNs = coordinate(
            self.owner.origin,
            opening.history().captures()[0].monotonic(),
        )?;
        let (admitted, _, _): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
            previous.core.committed_timing().ok_or(HistoryNumerics)?;
        if sent < admitted {
            return Err(Deadline);
        }
        if current.path_generation > context.path_generation() || delays.expired_before(sent) {
            return Ok(None);
        }
        if !Arc::ptr_eq(&previous.clock, &current.clock)
            || previous.original.history().endpoints().1 != peer
            || !delays.issuer.ptr_eq(&prepared.mapping.issuer())
            || context.mapping_generation() != prepared.mapping.revision()
        {
            return Err(ForeignMapping);
        }
        Ok(Some((&previous.original, delays)))
    }

    /// Check the original acquisition under the receiving gates at preparation
    /// and measured close. A path restart retires delay samples, not the clock.
    /// # Errors
    /// Preserve donor and replay refusals. On the same chart require the whole
    /// next job, including a noncontributing opener, to follow the committed job.
    pub(super) fn check_continuity<const N: usize>(
        &self,
        prepared: &Preparation<N>,
        guards: &ReceivingGuards<'_>,
        at: Instant,
    ) -> Result<(), ProtectedReceiptAdmission> {
        self.check_delay_path(prepared, guards, at)?;
        let terminal: &ManagedProtectedHistory = prepared
            .originals
            .last()
            .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?;
        self.check_replacement(terminal, at)?;
        #[cfg(any(windows, all(test, target_os = "linux")))]
        if let Some(previous) = &self.owner.committed
            && Arc::ptr_eq(&previous.clock, &prepared.declaration.clock)
        {
            super::check_handoff(previous.capture, prepared.capture)?;
        }
        Ok(())
    }

    /// Recheck live donors against both policy periods at preparation and close.
    /// # Errors
    /// Reject stale policy or any expired donor, even a proposed eviction.
    fn check_delay_path<const N: usize>(
        &self,
        prepared: &Preparation<N>,
        guards: &ReceivingGuards<'_>,
        at: Instant,
    ) -> Result<(), ProtectedReceiptAdmission> {
        let Some((terminal, delays)) = self.delay_donors(prepared)? else {
            return Ok(());
        };
        guards
            .policy
            .check_receipt(
                terminal.history().endpoints().1,
                terminal
                    .receipt_policy()
                    .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?,
            )
            .map_err(ProtectedReceiptAdmission::SourcePolicy)?;
        let now: MonotonicNs = coordinate(self.owner.origin, at)?;
        if delays
            .rows
            .iter()
            .take(delays.used)
            .any(|row: &Delay| -> bool { now > row.through })
        {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        Ok(())
    }

    /// Prepare a private new epoch without relabeling any previous row.
    /// # Errors
    /// Refuse duplicate or foreign inputs, chronology or invalid Core numerics.
    pub(super) fn prepare<const N: usize>(
        &mut self,
        receipts: &[&ReceivedOrdinaryReceipt; N],
        prepared: &Preparation<N>,
    ) -> Result<HistoryDraft<N>, ProtectedReceiptAdmission> {
        if let Some(conflict) = prepared.first_conflict() {
            return Err(conflict);
        }
        let chart: DeclaredObservationContext = self.take_chart(receipts, prepared)?;
        let Some((terminal, earlier)) = receipts.split_last() else {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        };
        let origin: Instant = self.owner.origin;
        let last: HistoryInput =
            HistoryInput::new(origin, chart, terminal, prepared, earlier.len())?;
        let mut inputs: [HistoryInput; N] = [last; N];
        for (index, receipt) in earlier.iter().enumerate() {
            inputs[index] = HistoryInput::new(origin, chart, receipt, prepared, index)?;
        }
        let prior: Option<&PathDelays> = self
            .delay_donors(prepared)?
            .map(|(_, delays): (&ManagedProtectedHistory, &PathDelays)| -> &PathDelays { delays });
        Ok(HistoryDraft {
            delays: PathDelays::propose(prior, prepared, &inputs)?,
            clock: Arc::clone(&prepared.declaration.clock),
            #[cfg(any(windows, all(test, target_os = "linux")))]
            capture: prepared.capture,
            original: Arc::clone(&terminal.history),
            origin,
            core: FixtureConditionedSource::new(chart, 3).map_err(core_error)?,
            inputs,
            prepared: coordinate(origin, prepared.at)?,
            precision: prepared.declaration.precision,
        })
    }

    /// Install exactly the committed population of this attempt while the caller holds
    /// the original receiving gates. The Core proposal must already have consumed its
    /// final check in the same guards. No fallible action follows owner replacement.
    /// # Errors
    /// Refuse any detached, duplicate, uncommitted, or differently timed draft unchanged.
    /// # Panics
    /// In controlled tests, an independent custody observation can refuse the effect.
    pub(super) fn publish<const N: usize>(
        &mut self,
        draft: HistoryDraft<N>,
        original: &Arc<ManagedProtectedHistory>,
        closing: Instant,
        mapping: &HistoryMappingGuard<'_>,
        #[cfg(all(test, any(windows, target_os = "linux")))] observe_custody: impl FnOnce(),
    ) -> Result<(), ProtectedReceiptAdmission> {
        self.observe(closing)?;
        let chart: DeclaredObservationContext = draft.core.history().context();
        if self.opportunity.is_some()
            || chart.logical_source() != self.owner.logical
            || chart.configuration_generation() != self.expected.generation()
            || chart.association_generation() != self.invocation
            || !Arc::ptr_eq(original, &draft.original)
            || !self.belongs_to_original(original)
        {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
        // The numerical chart carries labels, while the closing guard owns
        // their meaning. A coherent draft can still have transposed labels.
        let declaration: &HistoryDeclaration = mapping.evidence()?.declaration();
        let revision: HistoryMappingRevision = mapping.retain_revision();
        if chart.clock_generation() != declaration.clock.generation
            || chart.mapping_generation() != revision.revision()
            || chart.path_generation() != declaration.path_generation
        {
            return Err(ProtectedReceiptAdmission::ForeignMapping);
        }
        self.check_replacement(original, closing)?;
        draft.check_committed(coordinate(self.owner.origin, closing)?)?;
        #[cfg(all(test, any(windows, target_os = "linux")))]
        observe_custody();
        self.owner.committed = Some(CommittedSource {
            clock: draft.clock,
            #[cfg(any(windows, all(test, target_os = "linux")))]
            capture: draft.capture,
            original: draft.original,
            core: draft.core,
            delays: draft.delays,
        });
        #[cfg(test)]
        {
            self.publications += 1;
        }
        self.binding = Some(Ok(CatalogueBinding {
            mapping: revision,
            missing: None,
        }));
        Ok(())
    }
}

/// The checked private proposal for one new association epoch.
#[must_use = "publish the prepared epoch under the original gates or discard it"]
pub(super) struct HistoryDraft<const N: usize> {
    /// Preserve the original chart through the consuming commit.
    clock: Arc<HistoryClock>,
    /// Only publication advances the clock boundary. Discard it with a refused draft.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    capture: NativeCaptureExtent,
    /// Original terminal receipt identifying this epoch's association.
    original: Arc<ManagedProtectedHistory>,
    /// Source chart origin, unchanged across invocations.
    origin: Instant,
    /// Private warmup until the final consuming decision succeeds.
    core: FixtureConditionedSource,
    /// Staged together with the new observations and discarded on any refusal.
    delays: Option<PathDelays>,
    /// All original numerical and timing records in acquisition order.
    inputs: [HistoryInput; N],
    /// Common guarded preparation instant.
    prepared: MonotonicNs,
    /// Original weighting precision.
    precision: f64,
}

/// One original row and its independently expiring contributor.
#[derive(Clone, Copy)]
struct HistoryInput {
    /// Exact checked Core observation.
    row: ExactObservationRow,
    /// Original trailing receive coordinate.
    received: MonotonicNs,
    /// Original inclusive contributor cutoff.
    through: MonotonicNs,
    /// Adjusted peer half-delay for the path comparison only.
    half: FixturePeerHalfDelay,
    /// Exact original admitted root geometry.
    terms: FixtureProjectionTerms,
}

impl HistoryInput {
    /// Keep the singleton key stable. A series uses each original serial within its association.
    /// # Errors
    /// Refuse invalid exact coordinates, insufficient precision or Core numeric admission.
    fn new<const N: usize>(
        origin: Instant,
        chart: DeclaredObservationContext,
        receipt: &ReceivedOrdinaryReceipt,
        prepared: &Preparation<N>,
        index: usize,
    ) -> Result<Self, ProtectedReceiptAdmission> {
        let original: &ManagedProtectedHistory = &receipt.history;
        let validity: &super::ReceiptValidity = prepared
            .validity
            .get(index)
            .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?;
        if validity.leap == Err(CalendarGap::MissingTimestamp) {
            return Err(ProtectedReceiptAdmission::HistoryCalendar);
        }
        let through: Instant = validity.through;
        if prepared.at < original.history().committed_at() || through < prepared.at {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        let key: NonZeroU64 = if N == 1 {
            chart.association_generation()
        } else {
            u64::try_from(original.history().receipt().serial())
                .ok()
                .and_then(NonZeroU64::new)
                .ok_or(ProtectedReceiptAdmission::ForeignReceipt)?
        };
        let sample: HistorySample = prepare_sample(receipt, &prepared.declaration)?;
        let [send, _, receive]: [SoftwareClock; 3] = original.history().captures();
        let reference: ExperimentalReferenceNs =
            reference_from_instants(origin, send.monotonic(), receive.monotonic())
                .map_err(|_| ProtectedReceiptAdmission::Deadline)?;
        let phase_numerator: i128 = sample.phase.numerator();
        let row: ExactObservationRow = ExactObservationRow::new(
            chart,
            key,
            reference.whole_nanoseconds(),
            reference.has_half_nanosecond(),
            phase_numerator,
            sample.peer_distance,
        )
        .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?;
        let terms: FixtureProjectionTerms = sample.projection?;
        Ok(Self {
            row,
            received: coordinate(origin, original.history().received_at())?,
            through: coordinate(origin, through)?,
            half: sample.half,
            terms,
        })
    }

    /// Compare the retained row and timing fields without disclosing their values.
    fn matches(&self, row: &ExactObservationRow, stamp: &FixtureContributor) -> bool {
        row.context() == self.row.context()
            && row.observation_key() == self.row.observation_key()
            && row.reference_whole_ns() == self.row.reference_whole_ns()
            && row.reference_half() == self.row.reference_half()
            && row.corrected_phase_numerator() == self.row.corrected_phase_numerator()
            && row.peer_distance_seconds().to_bits() == self.row.peer_distance_seconds().to_bits()
            && stamp.key() == self.row.observation_key()
            && stamp.received_at() == self.received
            && stamp.valid_through() == self.through
            && stamp.half_delay_seconds().to_bits() == self.terms.half_delay_seconds().to_bits()
    }
}

impl<const N: usize> HistoryDraft<N> {
    /// Warm up only this private epoch. Leave its final append pending until
    /// the receiving owner reacquires every gate and rechecks every original.
    /// # Errors
    /// Preserve chronology, expiration or numerical refusal without publication.
    pub(super) fn stage(&mut self) -> Result<PreparedSourceAppend<'_>, ProtectedReceiptAdmission> {
        let (last, prefix): (&HistoryInput, &[HistoryInput]) = self
            .inputs
            .split_last()
            .ok_or(ProtectedReceiptAdmission::HistoryNumerics)?;
        for input in prefix {
            self.core
                .append(
                    input.row,
                    self.precision,
                    input.received,
                    input.through,
                    self.prepared,
                    input.terms,
                )
                .map_err(core_error)?;
        }
        let append: PreparedFixtureConditionedAppend<'_> = self
            .core
            .prepare_append(
                last.row,
                self.precision,
                last.received,
                last.through,
                self.prepared,
                last.terms,
            )
            .map_err(core_error)?;
        Ok(PreparedSourceAppend {
            append,
            origin: self.origin,
        })
    }

    /// Check the entire committed population before replacing the visible source.
    /// # Errors
    /// Reject an incomplete, differently timed or altered Core epoch.
    fn check_committed(&self, closing: MonotonicNs) -> Result<(), ProtectedReceiptAdmission> {
        let rows: &[ExactObservationRow] = self.core.history().original_rows();
        let (admitted, stamps, terms): (
            MonotonicNs,
            &[FixtureContributor],
            FixtureProjectionTerms,
        ) = self
            .core
            .committed_timing()
            .ok_or(ProtectedReceiptAdmission::HistoryNumerics)?;
        if admitted != closing {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        let last: &HistoryInput = self
            .inputs
            .last()
            .ok_or(ProtectedReceiptAdmission::HistoryNumerics)?;
        if rows.len() != N
            || stamps.len() != N
            || self
                .inputs
                .iter()
                .zip(rows)
                .zip(stamps)
                .any(|((input, row), stamp)| !input.matches(row, stamp))
            || terms.half_delay_seconds().to_bits() != last.terms.half_delay_seconds().to_bits()
            || terms.dispersion_seconds().to_bits() != last.terms.dispersion_seconds().to_bits()
            || terms.skew_seconds_per_second().to_bits()
                != last.terms.skew_seconds_per_second().to_bits()
            || self
                .core
                .history()
                .current_precision_seconds()
                .map(f64::to_bits)
                != Some(self.precision.to_bits())
        {
            return Err(ProtectedReceiptAdmission::HistoryNumerics);
        }
        Ok(())
    }
}

/// The actual staged Core append borrowed from the private epoch.
#[must_use = "commit under the original receiving gates or discard the append"]
pub(super) struct PreparedSourceAppend<'draft> {
    /// Consuming Core numerical/timing update.
    append: PreparedFixtureConditionedAppend<'draft>,
    /// Original source chart for the actual closing observation.
    origin: Instant,
}

impl PreparedSourceAppend<'_> {
    /// Commit both Core populations at the actual guarded instant using current precision.
    /// The private draft remains inaccessible through persistent source state until publication.
    /// # Errors
    /// Consume the proposal on a reversed, expired or invalid numerical decision.
    /// # Panics
    /// In controlled tests, an independent custody observation can refuse the effect.
    pub(super) fn commit_at(
        self,
        closing: Instant,
        current_precision: f64,
        #[cfg(all(test, any(windows, target_os = "linux")))] observe_custody: impl FnOnce(),
    ) -> Result<(), ProtectedReceiptAdmission> {
        #[cfg(all(test, any(windows, target_os = "linux")))]
        observe_custody();
        self.append
            .commit_at(coordinate(self.origin, closing)?, current_precision)
            .map_err(core_error)
    }
}

/// Convert a monotonic observation exactly on the original immutable source chart.
/// # Errors
/// Reject reversals explicitly and refuse durations outside the Core coordinate.
fn coordinate(origin: Instant, actual: Instant) -> Result<MonotonicNs, ProtectedReceiptAdmission> {
    if actual < origin {
        return Err(ProtectedReceiptAdmission::Deadline);
    }
    let elapsed: Duration = actual
        .checked_duration_since(origin)
        .ok_or(ProtectedReceiptAdmission::Deadline)?;
    let nanoseconds: u64 =
        u64::try_from(elapsed.as_nanos()).map_err(|_| ProtectedReceiptAdmission::Deadline)?;
    Ok(MonotonicNs::new(nanoseconds))
}

/// Preserve chronology and cutoff refusal separately from other redacted Core failures.
fn core_error(error: FixtureConditionedError) -> ProtectedReceiptAdmission {
    match error {
        FixtureConditionedError::Chronology | FixtureConditionedError::Expired => {
            ProtectedReceiptAdmission::Deadline
        }
        FixtureConditionedError::ExcessDelay => ProtectedReceiptAdmission::ExcessPeerDelay,
        _ => ProtectedReceiptAdmission::HistoryNumerics,
    }
}
