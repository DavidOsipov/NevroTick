// SPDX-License-Identifier: GPL-2.0-only
//! Source-local numerical state carried across ordinary protected invocations.
//! Live mapping, Stop, power and policy authority remain with the receiving owner.

use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::{Duration, Instant};

use time_core::{
    DeclaredObservationContext, ExactObservationRow, FixtureConditionedError,
    FixtureConditionedSource, FixtureContributor, FixtureProjectionTerms,
    PreparedFixtureConditionedAppend,
};
use time_domain::MonotonicNs;

use crate::nts_ke_experiment::datagram::ManagedProtectedHistory;
use crate::relative::reference_from_instants;
use crate::{
    ExperimentalReferenceNs, NominalPhaseNs, SoftwareClock, SourceConfigurationSnapshot,
    SourceIdentity, SourcePolicyError,
};

use super::super::ProtectedReceiptAdmission;

/// The bounded committed epoch, retaining the exact original receipt without worker custody.
struct CommittedSource {
    /// The actual original receipt that supplied this association's first observation.
    original: Arc<ManagedProtectedHistory>,
    /// The committed numerical owner, including the original cutoff and admission instant.
    core: FixtureConditionedSource,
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
    /// Next unique association and first-observation key; exhaustion is permanent.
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
        })
    }

    /// Borrow the actual committed numerical owner for independent historical assertions.
    #[cfg(test)]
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
}

/// Exclusive source custody for one invocation. Numerical preparation never publishes
/// and the actual receiving owner must recheck the final live authority.
#[must_use = "retain the original source through receipt retirement"]
pub(crate) struct SourceAttempt<'owner> {
    /// The original catalogue position's mutable numerical state.
    owner: &'owner mut SourceHistory,
    /// The exact source configuration selected before acquisition.
    expected: SourceConfigurationSnapshot,
    /// Non-reused identity for this association and its first observation.
    invocation: NonZeroU64,
    /// Actual original association allocation bound before submission.
    association: Option<Arc<()>>,
    /// The only opportunity to prepare received numerics for this invocation.
    opportunity: Option<NonZeroU64>,
}

/// Checked receipt-derived numerics and independent mapping declarations supplied
/// by the actual receiving owner. The Core constructors recheck its numeric domain.
pub(super) struct HistorySample {
    /// Checked nominal phase in rational nanoseconds, retained until Core conversion.
    pub(super) phase: NominalPhaseNs,
    /// Peer distance used for weighting, in seconds.
    pub(super) peer_distance: f64,
    /// Total root delay and root dispersion, separately retained in seconds.
    pub(super) root_terms: [f64; 2],
    /// Precision in seconds used for this preparation.
    pub(super) precision: f64,
    /// Declared projection skew, in seconds per second.
    pub(super) skew: f64,
    /// Original clock generation from the mapping.
    pub(super) clock_generation: NonZeroU64,
    /// Original mapping generation.
    pub(super) mapping_generation: NonZeroU64,
    /// Original path generation.
    pub(super) path_generation: NonZeroU64,
    /// Actual monotonic preparation observation.
    pub(super) prepared_at: Instant,
    /// Original inclusive eligibility cutoff.
    pub(super) valid_through: Instant,
}

impl SourceAttempt<'_> {
    /// Bind this exclusive attempt to its one actual original prepared job.
    /// # Errors
    /// Refuse a different definition or repeated original binding.
    pub(in crate::nts_ke_experiment::receiving) fn bind_original(
        &mut self,
        expected: &SourceConfigurationSnapshot,
        association: &Arc<()>,
    ) -> Result<(), ProtectedReceiptAdmission> {
        if !self.expected.same_configuration(expected) {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
        if self.association.is_some() {
            return Err(ProtectedReceiptAdmission::HistoryDuplicate);
        }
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

    /// Record a new actual processing observation, including on refused paths.
    /// # Errors
    /// Refuse a time before the chart origin or previous greatest read, preserving the floor.
    pub(crate) fn observe(&mut self, actual: Instant) -> Result<(), ProtectedReceiptAdmission> {
        if actual < self.owner.origin
            || self.owner.greatest.is_some_and(|old: Instant| actual < old)
        {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        self.owner.greatest = Some(actual);
        Ok(())
    }

    /// Spend the invocation's numerical opportunity and construct a private new epoch.
    /// A later association never relabels any previous row, including on equal configuration.
    /// # Errors
    /// Refuse repeated preparation, foreign receipt, chronology or invalid Core numeric input.
    pub(super) fn prepare(
        &mut self,
        original: &Arc<ManagedProtectedHistory>,
        sample: &HistorySample,
    ) -> Result<HistoryDraft, ProtectedReceiptAdmission> {
        let key: NonZeroU64 = self
            .opportunity
            .take()
            .ok_or(ProtectedReceiptAdmission::HistoryDuplicate)?;
        self.observe(sample.prepared_at)?;
        if !self.belongs_to_original(original) {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
        self.check_replacement(original, sample.prepared_at)?;
        if sample.prepared_at < original.history().committed_at()
            || sample.valid_through < sample.prepared_at
        {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        let chart: DeclaredObservationContext = DeclaredObservationContext::new(
            self.owner.logical,
            self.expected.generation(),
            key,
            sample.clock_generation,
            sample.mapping_generation,
            sample.path_generation,
        );
        HistoryDraft::new(self.owner.origin, chart, key, original, sample)
    }

    /// Install exactly the committed first row of this attempt while the caller holds
    /// the original receiving gates. The Core proposal must already have consumed its
    /// final check in the same guards. No fallible action follows owner replacement.
    /// # Errors
    /// Refuse any detached, duplicate, uncommitted, or differently timed draft unchanged.
    /// # Panics
    /// In controlled tests, an independent custody observation can refuse the effect.
    pub(super) fn publish(
        &mut self,
        draft: HistoryDraft,
        original: &Arc<ManagedProtectedHistory>,
        closing: Instant,
        #[cfg(all(test, any(windows, target_os = "linux")))] observe_custody: impl FnOnce(),
    ) -> Result<(), ProtectedReceiptAdmission> {
        self.observe(closing)?;
        if self.opportunity.is_some()
            || draft.row.observation_key() != self.invocation
            || !Arc::ptr_eq(original, &draft.original)
            || !self.belongs_to_original(original)
        {
            return Err(ProtectedReceiptAdmission::ForeignReceipt);
        }
        self.check_replacement(original, closing)?;
        draft.check_committed(coordinate(self.owner.origin, closing)?)?;
        #[cfg(all(test, any(windows, target_os = "linux")))]
        observe_custody();
        self.owner.committed = Some(CommittedSource {
            original: draft.original,
            core: draft.core,
        });
        Ok(())
    }
}

/// The checked private first-row proposal for one new association epoch.
#[must_use = "publish the prepared epoch under the original gates or discard it"]
pub(super) struct HistoryDraft {
    /// Actual original allocation from which every numerical input derives.
    original: Arc<ManagedProtectedHistory>,
    /// Source chart origin, unchanged across invocations.
    origin: Instant,
    /// Empty Core owner until the consuming append succeeds.
    core: FixtureConditionedSource,
    /// Exact checked Core observation.
    row: ExactObservationRow,
    /// Original trailing receive coordinate.
    received: MonotonicNs,
    /// Original inclusive contributor cutoff.
    through: MonotonicNs,
    /// Actual preparation coordinate.
    prepared: MonotonicNs,
    /// Original precision used throughout preparation.
    precision: f64,
    /// Exact original admitted root geometry.
    terms: FixtureProjectionTerms,
}

impl HistoryDraft {
    /// Build the new empty context and first row in the source's original chart.
    /// # Errors
    /// Refuse invalid exact coordinates, insufficient precision or Core numeric admission.
    fn new(
        origin: Instant,
        chart: DeclaredObservationContext,
        key: NonZeroU64,
        original: &Arc<ManagedProtectedHistory>,
        sample: &HistorySample,
    ) -> Result<Self, ProtectedReceiptAdmission> {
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
        let [delay, dispersion]: [f64; 2] = sample.root_terms;
        let terms: FixtureProjectionTerms =
            FixtureProjectionTerms::new(delay / 2.0, dispersion, sample.skew)
                .map_err(|_| ProtectedReceiptAdmission::HistoryNumerics)?;
        Ok(Self {
            original: Arc::clone(original),
            origin,
            core: FixtureConditionedSource::new(chart, 3).map_err(core_error)?,
            row,
            received: coordinate(origin, original.history().received_at())?,
            through: coordinate(origin, sample.valid_through)?,
            prepared: coordinate(origin, sample.prepared_at)?,
            precision: sample.precision,
            terms,
        })
    }

    /// Do the actual Core numerical preparation before entering the closing guards.
    /// # Errors
    /// Preserve chronology, expiration or any numerical refusal without publication.
    pub(super) fn stage(&mut self) -> Result<PreparedSourceAppend<'_>, ProtectedReceiptAdmission> {
        let append: PreparedFixtureConditionedAppend<'_> = self
            .core
            .prepare_append(
                self.row,
                self.precision,
                self.received,
                self.through,
                self.prepared,
                self.terms,
            )
            .map_err(core_error)?;
        Ok(PreparedSourceAppend {
            append,
            origin: self.origin,
        })
    }

    /// Require the one original row and its actual retained admission timing before replacement.
    /// # Errors
    /// Refuse an uncommitted or altered Core result without affecting the persistent owner.
    fn check_committed(&self, closing: MonotonicNs) -> Result<(), ProtectedReceiptAdmission> {
        let [row]: &[ExactObservationRow] = self.core.history().original_rows() else {
            return Err(ProtectedReceiptAdmission::HistoryNumerics);
        };
        let Some((admitted, [stamp], terms)): Option<(
            MonotonicNs,
            &[FixtureContributor],
            FixtureProjectionTerms,
        )> = self.core.committed_timing() else {
            return Err(ProtectedReceiptAdmission::HistoryNumerics);
        };
        if admitted != closing {
            return Err(ProtectedReceiptAdmission::Deadline);
        }
        if row.context() != self.row.context()
            || row.observation_key() != self.row.observation_key()
            || row.reference_whole_ns() != self.row.reference_whole_ns()
            || row.reference_half() != self.row.reference_half()
            || row.corrected_phase_numerator() != self.row.corrected_phase_numerator()
            || row.peer_distance_seconds().to_bits() != self.row.peer_distance_seconds().to_bits()
            || stamp.key() != self.row.observation_key()
            || stamp.received_at() != self.received
            || stamp.valid_through() != self.through
            || stamp.half_delay_seconds().to_bits() != self.terms.half_delay_seconds().to_bits()
            || terms.half_delay_seconds().to_bits() != self.terms.half_delay_seconds().to_bits()
            || terms.dispersion_seconds().to_bits() != self.terms.dispersion_seconds().to_bits()
            || terms.skew_seconds_per_second().to_bits()
                != self.terms.skew_seconds_per_second().to_bits()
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
        _ => ProtectedReceiptAdmission::HistoryNumerics,
    }
}
