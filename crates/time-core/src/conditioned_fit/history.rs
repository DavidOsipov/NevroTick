// SPDX-License-Identifier: GPL-2.0-only
/*
  chronyd/chronyc - Programs for keeping computer clocks accurate.

 **********************************************************************
 * Copyright (C) Richard P. Curnow  1997-2003
 * Copyright (C) Miroslav Lichvar  2011-2014, 2016-2018, 2021
 * Copyright (C) Miroslav Lichvar  2009-2024 (ntp_core.c)
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of version 2 of the GNU General Public License as
 * published by the Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License along
 * with this program; if not, write to the Free Software Foundation, Inc.,
 * 51 Franklin Street, Fifth Floor, Boston, MA  02110-1301, USA.
 *
 **********************************************************************
*/
//! One numerical history transaction on original conditioned observations.
//!
//! Modified by David Osipov with AI assistance, 13 December 2026. Adapted from
//! Chrony 4.9 revision 8df4f1263e206585e6c4e61352d042c2dd12916a, sourcestats.c
//! lines 270–329 and 556–598. On 15 December 2026 the same authors adapted
//! the optional delay comparison from ntp_core.c 1716–1734, 2239 and
//! sourcestats.c 817–846. See the additive ledger and ../../PROVENANCE.md.
//! On 28 December 2026 the same authors shared the comparison with the
//! bounded peer-only input from protected reauthentication.
//! A single 64-row bound covers the decision prefix and current population.
//! Refusal preserves committed state. No ambient clock, physical calibration,
//! source authentication, correction authority, persistence or I/O is implied.

use std::{fmt, num::NonZeroU64, ptr};
use time_domain::{
    MonotonicDurationNs, MonotonicNs, RationalSecondsError, RationalSign, RoundedRationalSeconds,
};

use super::{
    ArithmeticError, ConditionedFitIssue, ConditionedFitOperation, ConditionedPhaseSeconds,
    ConditionedPhaseStandardError, ConditionedRateRatio, ConditionedRateStandardError,
    ConditionedSelection, ConditionedSelectionError, ConditionedSelectionStop,
    ConditionedWeightedSecondsSquared, Interval, MAX_ROWS, PhaseStatistics, ScalarEnclosure,
    StagedEstimate, check_minimum, point_add, point_mul, point_sqrt, point_sub,
};
use crate::{
    ConditionedBatchOutcome, ConditionedWindowError, DeclaredObservationContext,
    ExactObservationRow, PreparedConditionedBatch,
    conditioned_window::{REFERENCE_DENOMINATOR, reference_ticks},
    prepare_conditioned_history,
};

/// Bounded refusal before publication. No raw key, time or phase is logged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConditionedHistoryError {
    /// The new declaration differs from the immutable history context.
    ContextMismatch,
    /// The incoming key occurs in the retained population, even in an eviction victim.
    DuplicateObservationKey,
    /// The incoming exact midpoint does not follow the last committed midpoint.
    NonIncreasingReference,
    /// The candidate window failed admission, quality derivation or conditioning.
    Window(ConditionedWindowError),
    /// The configured minimum or actual suffix search failed.
    Selection(ConditionedSelectionError),
    /// The staged population and the resulting numerical view disagree.
    Invariant,
}

impl fmt::Display for ConditionedHistoryError {
    /// Emit a bounded category, retaining the precise cause separately.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ContextMismatch => "conditioned history context changed",
            Self::DuplicateObservationKey => "conditioned history key repeated",
            Self::NonIncreasingReference => "conditioned history reference did not advance",
            Self::Window(_) => "conditioned history window refused",
            Self::Selection(_) => "conditioned history selection refused",
            Self::Invariant => "inconsistent conditioned history result",
        })
    }
}

impl std::error::Error for ConditionedHistoryError {
    /// Borrow the original numerical cause when a nested operation refused.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Window(error) => Some(error),
            Self::Selection(error) => Some(error),
            Self::ContextMismatch
            | Self::DuplicateObservationKey
            | Self::NonIncreasingReference
            | Self::Invariant => None,
        }
    }
}

/// Owned terminal diagnostics, borrowed only through the committed history.
///
/// Starts are relative to that append's combined input after capacity eviction
/// and before pruning. Its newest observation is the separate exact phase
/// anchor. Coefficient errors and the line come from the same selected fit.
pub struct ConditionedHistoryReport {
    /// Combined index of the oldest fitted row in the original decision input.
    start: usize,
    /// Explicit effective pruning floor for this search.
    minimum: usize,
    /// Outcome of the last comparison.
    stop: ConditionedSelectionStop,
    /// Absolute index of the first decision residual.
    decision_start: usize,
    /// Number of compared residuals.
    decision_count: usize,
    /// Runs on the extended decision window.
    decision_runs: usize,
    /// Runs on the fitted rows alone.
    fitted_runs: usize,
    /// Pinned value for the decision length.
    critical_runs: usize,
    /// Number of fitted observations less the two model coefficients.
    degrees_of_freedom: usize,
    /// Fitted correction relative to the parent's newest phase.
    phase: ConditionedPhaseSeconds,
    /// Fitted change in phase per second.
    rate: ConditionedRateRatio,
    /// Weighted squared residuals from the fitted rows alone.
    sse: ConditionedWeightedSecondsSquared,
    /// Intercept error and original geometry before any population pruning.
    phase_statistics: PhaseStatistics,
    /// Standard error of the fitted rate.
    rate_error: ConditionedRateStandardError,
}

impl fmt::Debug for ConditionedHistoryReport {
    /// Exclude the input, estimates and statistical results even in pretty output.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ConditionedHistoryReport { .. }")
    }
}

impl ConditionedHistoryReport {
    /// Consume one terminal choice while its actual input is still borrowed.
    /// # Errors
    /// Refuse a different parent, any invalid range or a contradictory stopping
    /// condition before releasing the suffix. No statistic is recomputed.
    fn capture(
        batch: &PreparedConditionedBatch<'_>,
        selection: ConditionedSelection<'_, '_>,
        configured: usize,
    ) -> Result<Self, ConditionedHistoryError> {
        let ConditionedSelection {
            suffix,
            start,
            minimum,
            stop,
            decision_start,
            decision_count,
            decision_runs,
            fitted_runs,
            critical_runs,
            degrees_of_freedom,
            phase,
            rate,
            sse,
            phase_statistics,
            rate_error,
        }: ConditionedSelection<'_, '_> = selection;
        let count: usize = batch.decision_rows().len();
        let fitted: usize = suffix.sample_count();
        if !ptr::eq(suffix.parent(), batch)
            || batch.retained_prefix().checked_add(suffix.original_start()) != Some(start)
            || start.checked_add(fitted) != Some(count)
            || minimum != configured.min(batch.sample_count())
            || fitted < minimum
            || degrees_of_freedom.checked_add(2) != Some(fitted)
            || decision_start.checked_add(decision_count) != Some(count)
            || decision_count != count.min(2 * fitted)
            || !matches!(
                (stop, decision_runs > critical_runs),
                (ConditionedSelectionStop::RunsPassed, true)
                    | (ConditionedSelectionStop::MinimumFallback, false)
            )
            || (stop == ConditionedSelectionStop::MinimumFallback && fitted != minimum)
        {
            return Err(ConditionedHistoryError::Invariant);
        }
        Ok(Self {
            start,
            minimum,
            stop,
            decision_start,
            decision_count,
            decision_runs,
            fitted_runs,
            critical_runs,
            degrees_of_freedom,
            phase,
            rate,
            sse,
            phase_statistics,
            rate_error,
        })
    }

    /// Fitted start in the original combined decision rows, including any prefix.
    #[must_use]
    pub const fn start(&self) -> usize {
        self.start
    }

    /// Effective minimum supplied for this search.
    #[must_use]
    pub const fn minimum(&self) -> usize {
        self.minimum
    }

    /// Strict pass or fallback after exhausting the permitted starts.
    #[must_use]
    pub const fn stop(&self) -> ConditionedSelectionStop {
        self.stop
    }

    /// First parent index evaluated by the terminal run test.
    #[must_use]
    pub const fn decision_start(&self) -> usize {
        self.decision_start
    }

    /// Length of the terminal decision window.
    #[must_use]
    pub const fn decision_count(&self) -> usize {
        self.decision_count
    }

    /// Runs used in the terminal comparison.
    #[must_use]
    pub const fn decision_runs(&self) -> usize {
        self.decision_runs
    }

    /// Runs counted on the selected suffix alone.
    #[must_use]
    pub const fn fitted_runs(&self) -> usize {
        self.fitted_runs
    }

    /// Critical value for the complete decision window.
    #[must_use]
    pub const fn critical_runs(&self) -> usize {
        self.critical_runs
    }

    /// Fitted count less two, as used for the terminal residual scale.
    #[must_use]
    pub const fn degrees_of_freedom(&self) -> usize {
        self.degrees_of_freedom
    }

    /// Enclosed fitted correction to the separate newest phase anchor.
    #[must_use]
    pub const fn phase_correction_seconds(&self) -> ConditionedPhaseSeconds {
        self.phase
    }

    /// Enclosed fitted phase change in seconds per second.
    #[must_use]
    pub const fn frequency_ratio(&self) -> ConditionedRateRatio {
        self.rate
    }

    /// Enclosed weighted sum of squared residuals over the selected rows.
    #[must_use]
    pub const fn weighted_seconds_squared(&self) -> ConditionedWeightedSecondsSquared {
        self.sse
    }

    /// Enclosed phase standard error on the terminal geometry.
    pub const fn phase_standard_error(&self) -> ConditionedPhaseStandardError {
        self.phase_statistics.at_anchor
    }

    /// Enclosed rate standard error on the terminal geometry.
    pub const fn rate_standard_error(&self) -> ConditionedRateStandardError {
        self.rate_error
    }
}

/// One nonempty admitted window. After commit only the decision suffix is live.
/// Range starts are defined once by the checked report, or zero in warmup.
struct Population {
    /// The staged chronological input. Inactive slots contain the newest row.
    rows: [ExactObservationRow; MAX_ROWS],
    /// Exclusive end of both the decision and fitted suffixes, in 1..=64.
    end: usize,
    /// Actual positive finite precision used for this complete operation.
    precision: f64,
    /// Present exactly when at least three current rows were fitted.
    report: Option<ConditionedHistoryReport>,
}

impl Population {
    /// Assemble a private candidate. Prior rows already belong to this history.
    /// The caller checked the incoming row against every retained observation.
    /// # Errors
    /// Reject impossible capacity or prefix relations, conditioning failures
    /// (including during warmup), and selection failures without a partial result.
    fn prepare(
        history: &ConditionedHistory,
        incoming: ExactObservationRow,
        precision: f64,
    ) -> Result<(Self, usize), ConditionedHistoryError> {
        let prior: &[ExactObservationRow] = history.decision_rows();
        let remove: usize = usize::from(prior.len() == MAX_ROWS);
        let kept: &[ExactObservationRow] = prior
            .get(remove..)
            .ok_or(ConditionedHistoryError::Invariant)?;
        // At capacity only an existing auxiliary row reduces this count.
        let prefix: usize = history.retained_prefix().saturating_sub(remove);
        let mut rows: [ExactObservationRow; MAX_ROWS] = [incoming; MAX_ROWS];
        let end: usize = kept
            .len()
            .checked_add(1)
            .ok_or(ConditionedHistoryError::Invariant)?;
        let input: &mut [ExactObservationRow] = rows
            .get_mut(..end)
            .ok_or(ConditionedHistoryError::Invariant)?;
        input[..kept.len()].copy_from_slice(kept);
        let report: Option<ConditionedHistoryReport> = assess(history, input, prefix, precision)?;
        Ok((
            Self {
                rows,
                end,
                precision,
                report,
            },
            prefix,
        ))
    }

    /// First surviving decision row, inclusive. Bounded by the original input.
    fn first(&self) -> usize {
        self.report
            .as_ref()
            .map_or(0, ConditionedHistoryReport::decision_start)
    }

    /// First current row, inclusive. During warmup every row is current.
    fn current(&self) -> usize {
        self.report
            .as_ref()
            .map_or(0, ConditionedHistoryReport::start)
    }
}

/// Validate the actual staged input and retain only owned results of its one search.
/// # Errors
/// Reject a mismatched population, precision or warmup shape. Preserve the
/// original numerical refusal without dropping another observation or retrying.
fn assess(
    history: &ConditionedHistory,
    rows: &[ExactObservationRow],
    prefix: usize,
    precision: f64,
) -> Result<Option<ConditionedHistoryReport>, ConditionedHistoryError> {
    let outcome: ConditionedBatchOutcome<'_> =
        prepare_conditioned_history(history.context, rows, prefix, precision)
            .map_err(ConditionedHistoryError::Window)?;
    match outcome {
        ConditionedBatchOutcome::Insufficient(short) => {
            if prefix != 0
                || !(1..=2).contains(&rows.len())
                || !ptr::eq(short.original_rows(), rows)
                || short.declared_context() != history.context
                || short.current_precision_seconds().to_bits() != precision.to_bits()
            {
                return Err(ConditionedHistoryError::Invariant);
            }
            Ok(None)
        }
        ConditionedBatchOutcome::Prepared(batch) => {
            let current: &[ExactObservationRow] = rows
                .get(prefix..)
                .ok_or(ConditionedHistoryError::Invariant)?;
            if current.len() < 3
                || !ptr::eq(batch.decision_rows(), rows)
                || !ptr::eq(batch.original_rows(), current)
                || !current
                    .last()
                    .is_some_and(|last: &ExactObservationRow| ptr::eq(last, batch.newest_row()))
                || batch.retained_prefix() != prefix
                || batch.declared_context() != history.context
                || batch.current_precision_seconds().to_bits() != precision.to_bits()
            {
                return Err(ConditionedHistoryError::Invariant);
            }
            let selected: ConditionedSelection<'_, '_> = batch
                .select_history_suffix(history.minimum)
                .map_err(ConditionedHistoryError::Selection)?;
            ConditionedHistoryReport::capture(&batch, selected, history.minimum).map(Some)
        }
    }
}

/// Bounded numerical history for one immutable declared context.
///
/// This owner checks identity within the retained rows. It provides no
/// cross-history replay prevention, evidence of freshness or source authority.
/// Committed views borrow this owner, so a new preparation cannot invalidate
/// a report or change a population during its use.
///
/// ```
/// use std::num::NonZeroU64;
/// use time_core::{ConditionedHistory, DeclaredObservationContext, ExactObservationRow};
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let one: NonZeroU64 = NonZeroU64::MIN;
/// let context: DeclaredObservationContext = DeclaredObservationContext::new(one, one, one, one, one, one);
/// let row: ExactObservationRow = ExactObservationRow::new(context, one, 1, true, 0, 1.0)?;
/// let mut history: ConditionedHistory = ConditionedHistory::new(context, 3)?;
/// history.prepare_append(row, 0.25)?.commit();
/// assert_eq!(history.sample_count(), 1);
/// assert!(history.report().is_none());
/// # Ok(()) }
/// ```
///
/// ```compile_fail,E0616
/// use time_core::ConditionedHistory;
/// fn reconfigure(history: &mut ConditionedHistory) {
///     history.minimum = 1;
/// }
/// ```
pub struct ConditionedHistory {
    /// The six immutable declarations used for every numerical admission.
    context: DeclaredObservationContext,
    /// Configured minimum checked independently of warmup, in 3..=64.
    minimum: usize,
    /// Empty until the first commit. All changing state is replaced together.
    population: Option<Population>,
}

impl fmt::Debug for ConditionedHistory {
    /// Redact the declaration and all row, precision and fit data.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ConditionedHistory { .. }")
    }
}

impl ConditionedHistory {
    /// Create an empty numerical owner without defaults or ambient reads.
    /// # Errors
    /// Reject any configured minimum outside 3..=64 via the selector's validator.
    pub fn new(
        context: DeclaredObservationContext,
        configured_minimum: usize,
    ) -> Result<Self, ConditionedHistoryError> {
        check_minimum(configured_minimum, MAX_ROWS).map_err(ConditionedHistoryError::Selection)?;
        Ok(Self {
            context,
            minimum: configured_minimum,
            population: None,
        })
    }

    /// Return the original declaration, without asserting authority.
    #[must_use]
    pub const fn context(&self) -> DeclaredObservationContext {
        self.context
    }

    /// Return the configured floor even during warmup.
    #[must_use]
    pub const fn configured_minimum(&self) -> usize {
        self.minimum
    }

    /// Return the last committed operation's precision, absent while empty.
    #[must_use]
    pub fn current_precision_seconds(&self) -> Option<f64> {
        self.population
            .as_ref()
            .map(|population: &Population| population.precision)
    }

    /// Borrow the retained chronological range including earlier decision rows.
    #[must_use]
    pub fn decision_rows(&self) -> &[ExactObservationRow] {
        self.population
            .as_ref()
            .map_or(&[], |p: &Population| &p.rows[p.first()..p.end])
    }

    /// Borrow the current population, including one or two rows during warmup.
    #[must_use]
    pub fn original_rows(&self) -> &[ExactObservationRow] {
        self.population
            .as_ref()
            .map_or(&[], |p: &Population| &p.rows[p.current()..p.end])
    }

    /// Number of retained earlier rows excluded from the next quality window.
    #[must_use]
    pub fn retained_prefix(&self) -> usize {
        self.population
            .as_ref()
            .map_or(0, |p: &Population| p.current() - p.first())
    }

    /// Number of current rows, excluding the decision-only prefix.
    #[must_use]
    pub fn sample_count(&self) -> usize {
        self.original_rows().len()
    }

    /// Borrow the exact newest reference and corrected phase anchor, if present.
    #[must_use]
    pub fn newest_row(&self) -> Option<&ExactObservationRow> {
        self.original_rows().last()
    }

    /// Borrow the terminal diagnostics together with their immutable owner.
    /// Empty and warmup histories have no fitted report.
    #[must_use]
    pub fn report(&self) -> Option<&ConditionedHistoryReport> {
        self.population.as_ref()?.report.as_ref()
    }

    /// Stage one observation, using the supplied current precision for every
    /// current row. Capacity eviction precedes conditioning. The caller may
    /// inspect all contributors before publishing or abandoning this operation.
    /// # Errors
    /// Reject changed context, a repeated retained key and a nonincreasing
    /// exact reference in that order before any eviction. Preserve window
    /// and selection failures. No error changes the committed history.
    pub fn prepare_append(
        &mut self,
        incoming: ExactObservationRow,
        precision: f64,
    ) -> Result<PreparedConditionedAppend<'_>, ConditionedHistoryError> {
        if incoming.context() != self.context {
            return Err(ConditionedHistoryError::ContextMismatch);
        }
        if self
            .decision_rows()
            .iter()
            .any(|row: &ExactObservationRow| row.observation_key() == incoming.observation_key())
        {
            return Err(ConditionedHistoryError::DuplicateObservationKey);
        }
        if self.newest_row().is_some_and(|row: &ExactObservationRow| {
            reference_ticks(row) >= reference_ticks(&incoming)
        }) {
            return Err(ConditionedHistoryError::NonIncreasingReference);
        }
        let (next, prefix): (Population, usize) = Population::prepare(self, incoming, precision)?;
        Ok(PreparedConditionedAppend {
            history: self,
            next,
            prefix,
            incoming,
        })
    }
}

/// Exclusive preparation. Dropping it discards only the proposed state.
/// The owning receiver must check its live authority and every contributing
/// capture before committing. Preparation establishes numerical readiness only.
///
/// ```compile_fail,E0382
/// use time_core::PreparedConditionedAppend;
/// fn repeat(prepared: PreparedConditionedAppend<'_>) {
///     prepared.commit();
///     prepared.commit();
/// }
/// ```
///
/// ```compile_fail,E0499
/// use time_core::{ConditionedHistory, ConditionedHistoryError, ExactObservationRow};
/// fn overlap(h: &mut ConditionedHistory, row: ExactObservationRow) -> Result<(), ConditionedHistoryError> {
///     let first: time_core::PreparedConditionedAppend<'_> = h.prepare_append(row, 1.0)?;
///     h.prepare_append(row, 1.0)?.commit();
///     first.commit();
///     Ok(())
/// }
/// ```
///
/// ```compile_fail,E0515
/// use time_core::{PreparedConditionedAppend, ExactObservationRow};
/// fn detach<'a>(prepared: PreparedConditionedAppend<'a>) -> &'a [ExactObservationRow] {
///     prepared.input_rows()
/// }
/// ```
#[must_use = "check every contributing observation before committing or cancelling the append"]
pub struct PreparedConditionedAppend<'history> {
    /// Sole publication destination for this operation.
    history: &'history mut ConditionedHistory,
    /// One complete and fully validated proposed state.
    next: Population,
    /// Operation prefix after capacity eviction and before selection.
    prefix: usize,
    /// Exact incoming row used to clear inactive storage only at publication.
    incoming: ExactObservationRow,
}

impl fmt::Debug for PreparedConditionedAppend<'_> {
    /// Keep both prior and proposed states out of diagnostics.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PreparedConditionedAppend { .. }")
    }
}

impl PreparedConditionedAppend<'_> {
    /// Borrow the whole numerical input in order, including rows that will be
    /// pruned on commit. A capacity victim did not contribute and is absent.
    #[must_use]
    pub fn input_rows(&self) -> &[ExactObservationRow] {
        &self.next.rows[..self.next.end]
    }

    /// Count earlier rows preceding the current input for this operation.
    #[must_use]
    pub const fn input_prefix(&self) -> usize {
        self.prefix
    }

    /// Consume this exclusive preparation once. Clear the discarded part of
    /// the scratch array before replacing the original owner's complete state.
    /// No callback, allocation, fallible step, clock read or external action.
    pub fn commit(mut self) {
        let discarded: usize = self.next.first();
        for slot in self.next.rows.iter_mut().take(discarded) {
            *slot = self.incoming;
        }
        self.history.population = Some(self.next);
    }
}

/// Reason that a committed line could not be evaluated. No operand is exposed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConditionedProjectionError {
    /// One or more of the six declarations differ from the original chart.
    ContextMismatch,
    /// No committed line exists yet.
    NoFit,
    /// The evaluation would run backwards from the exact newest midpoint.
    BeforeAnchor,
    /// The exact midpoint separation exceeds the supplied inclusive limit.
    BeyondHorizon,
    /// The checked conversion of relative half ticks refused.
    Elapsed(RationalSecondsError),
    /// A checked operation on the original line or its enclosure refused.
    Arithmetic {
        /// Primitive which refused the calculation.
        operation: ConditionedFitOperation,
        /// Fixed numerical diagnosis without the raw arguments.
        issue: ConditionedFitIssue,
    },
    /// The fitted population or its fixed time unit contradicted its contract.
    Invariant,
}

impl fmt::Display for ConditionedProjectionError {
    /// Emit only the bounded diagnostic category and operation.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContextMismatch => formatter.write_str("projection context changed"),
            Self::NoFit => formatter.write_str("no committed conditioned line"),
            Self::BeforeAnchor => formatter.write_str("projection before newest observation"),
            Self::BeyondHorizon => formatter.write_str("projection exceeds horizon"),
            Self::Elapsed(_) => formatter.write_str("projection interval conversion failed"),
            Self::Arithmetic { operation, issue } => {
                write!(formatter, "projection {operation:?} failed: {issue:?}")
            }
            Self::Invariant => formatter.write_str("inconsistent conditioned projection"),
        }
    }
}

impl std::error::Error for ConditionedProjectionError {
    /// Preserve the original conversion refusal if present.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Elapsed(error) => Some(error),
            Self::ContextMismatch
            | Self::NoFit
            | Self::BeforeAnchor
            | Self::BeyondHorizon
            | Self::Arithmetic { .. }
            | Self::Invariant => None,
        }
    }
}

/// Evaluation of the selected line, borrowing its original committed anchors.
///
/// The phase is the exact newest corrected numerator over
/// 8,589,934,592,000,000,000 seconds plus the returned relative correction.
/// Positive means behind. The phase standard error describes the fitted mean
/// at the requested instant. Its bounds cover arithmetic only. This supplies
/// no physical error bound, evidence renewal or fresh vote.
///
/// ```
/// use std::num::NonZeroU64;
/// use time_core::{ConditionedHistory, DeclaredObservationContext, ExactObservationRow};
/// use time_domain::MonotonicNs;
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let one: NonZeroU64 = NonZeroU64::MIN;
/// let chart: DeclaredObservationContext = DeclaredObservationContext::new(one, one, one, one, one, one);
/// let mut history: ConditionedHistory = ConditionedHistory::new(chart, 3)?;
/// for index in 1..=3 {
///     let key: NonZeroU64 = NonZeroU64::new(index).ok_or("zero key")?;
///     let row: ExactObservationRow = ExactObservationRow::new(chart, key, index, false, 19, 1.0)?;
///     history.prepare_append(row, 1.0)?.commit();
/// }
/// let at: MonotonicNs = MonotonicNs::new(4);
/// let value: time_core::ConditionedProjection<'_> =
///     history.project(chart, at, at.duration_since(MonotonicNs::new(3))?)?;
/// assert_eq!(value.newest_row().corrected_phase_numerator(), 19);
/// assert_eq!(value.phase_correction_seconds().value().to_bits(), 0);
/// assert_eq!(value.phase_standard_error().value().to_bits(), 0);
/// # Ok(()) }
/// ```
///
/// ```compile_fail,E0616
/// use time_core::ConditionedProjection;
/// fn retime(value: &mut ConditionedProjection<'_>) {
///     value.at = time_domain::MonotonicNs::new(0);
/// }
/// ```
///
/// ```compile_fail,E0308
/// use time_core::ConditionedHistory;
/// use time_domain::{ActiveAwakeNs, MonotonicDurationNs};
/// fn wrong_clock(history: &ConditionedHistory, limit: MonotonicDurationNs) {
///     let _ = history.project(history.context(), ActiveAwakeNs::new(1), limit);
/// }
/// ```
///
/// ```compile_fail,E0502
/// use time_core::{ConditionedHistory, ExactObservationRow};
/// use time_domain::{MonotonicNs, MonotonicDurationNs};
/// fn replace(history: &mut ConditionedHistory, row: ExactObservationRow,
///            at: MonotonicNs, limit: MonotonicDurationNs) -> Result<(), Box<dyn std::error::Error>> {
///     let view: time_core::ConditionedProjection<'_> = history.project(history.context(), at, limit)?;
///     history.prepare_append(row, 1.0)?.commit();
///     println!("{:?}", view.newest_row());
///     Ok(())
/// }
/// ```
pub struct ConditionedProjection<'history> {
    /// Original exact anchor, including half ticks and the unrounded phase.
    newest: &'history ExactObservationRow,
    /// Selected statistics before extrapolation on this same population.
    report: &'history ConditionedHistoryReport,
    /// Common coordinate within the caller-declared chart.
    at: MonotonicNs,
    /// Exact nonnegative separation and conversion error.
    elapsed: RoundedRationalSeconds,
    /// Relative seconds including the original intercept.
    correction: ConditionedPhaseSeconds,
    /// Fitted mean standard error at the same instant, in seconds.
    phase_error: ConditionedPhaseStandardError,
}

impl fmt::Debug for ConditionedProjection<'_> {
    /// Redact all observations, labels, times and results.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ConditionedProjection { .. }")
    }
}

impl<'history> ConditionedProjection<'history> {
    /// Borrow the original anchor without rounding the absolute phase.
    #[must_use]
    pub const fn newest_row(&self) -> &'history ExactObservationRow {
        self.newest
    }

    /// Borrow the original statistics at their original reference.
    #[must_use]
    pub const fn report(&self) -> &'history ConditionedHistoryReport {
        self.report
    }

    /// Return the supplied evaluation instant in the declared chart.
    #[must_use]
    pub const fn projected_at(&self) -> MonotonicNs {
        self.at
    }

    /// Return the exact interval from the newest midpoint and its rounded seconds.
    #[must_use]
    pub const fn elapsed(&self) -> RoundedRationalSeconds {
        self.elapsed
    }

    /// Return the correction to add to the separate exact anchor at this instant.
    #[must_use]
    pub const fn phase_correction_seconds(&self) -> ConditionedPhaseSeconds {
        self.correction
    }

    /// Return the standard error of the fitted mean at the requested instant.
    /// This excludes the noise of a new observation and any physical clock aging.
    pub const fn phase_standard_error(&self) -> ConditionedPhaseStandardError {
        self.phase_error
    }
}

/// Attribute the first failed projection operation without retaining operands.
/// # Errors
/// Propagate the typed arithmetic issue without altering the committed report.
fn projection_step<T>(
    operation: ConditionedFitOperation,
    result: Result<T, ArithmeticError>,
) -> Result<T, ConditionedProjectionError> {
    result.map_err(
        |cause: ArithmeticError| ConditionedProjectionError::Arithmetic {
            operation,
            issue: super::arithmetic_issue(cause),
        },
    )
}

impl ConditionedHistoryReport {
    /// Evaluate a + b * t relative to the same exact newest phase. Keep the
    /// operation order and propagate both coefficient hulls even for rounded zero.
    /// # Errors
    /// Refuse the first failed point, interval or publication operation.
    fn projected_line(
        &self,
        elapsed: RoundedRationalSeconds,
    ) -> Result<(ConditionedPhaseSeconds, ConditionedPhaseStandardError), ConditionedProjectionError>
    {
        use ConditionedFitOperation::{Add, Multiply, Publish, Seed};
        let intercept: ConditionedPhaseSeconds = self.phase_correction_seconds();
        if elapsed.numerator_magnitude() == 0 {
            return Ok((intercept, self.phase_standard_error()));
        }
        let rate: ConditionedRateRatio = self.frequency_ratio();
        let drift: f64 = projection_step(Multiply, point_mul(rate.value(), elapsed.seconds()))?;
        let point: f64 = projection_step(Add, point_add(intercept.value(), drift))?;
        let span: Interval = projection_step(
            Seed,
            Interval::from_error(elapsed.seconds(), elapsed.absolute_roundoff_seconds()),
        )?;
        let slope: Interval = projection_step(Seed, rate.enclosed.hull())?;
        let change: Interval = projection_step(Multiply, slope.mul(span))?;
        let offset: Interval = projection_step(Seed, intercept.enclosed.hull())?;
        let target: Interval = projection_step(Add, offset.add(change))?;
        let enclosed: ScalarEnclosure =
            projection_step(Publish, ScalarEnclosure::new(point, target))?;
        let error: ConditionedPhaseStandardError = self.projected_error(StagedEstimate {
            point: elapsed.seconds(),
            target: span,
        })?;
        Ok((ConditionedPhaseSeconds { enclosed }, error))
    }

    /// Evaluate the fitted mean's variance about the original weighted center.
    /// The signed separation preserves the intercept and rate covariance.
    /// Use the same elapsed point and conversion interval as the correction.
    /// # Errors
    /// Reject the first arithmetic or enclosure failure before exposing either
    /// result. Even a zero rate-error point can have a nonzero upper bound.
    fn projected_error(
        &self,
        elapsed: StagedEstimate,
    ) -> Result<ConditionedPhaseStandardError, ConditionedProjectionError> {
        use ConditionedFitOperation::{Add, Multiply, Publish, Seed, Square, SquareRoot, Subtract};

        let mean: ScalarEnclosure = self.phase_statistics.mean_time;
        let base: StagedEstimate = self.phase_statistics.mean_variance;
        let rate: ConditionedRateStandardError = self.rate_standard_error();
        let dt: f64 = projection_step(Subtract, point_sub(elapsed.point, mean.value()))?;
        let growth: f64 = projection_step(Multiply, point_mul(dt, rate.value()))?;
        let square: f64 = projection_step(Multiply, point_mul(growth, growth))?;
        let variance: f64 = projection_step(Add, point_add(base.point, square))?;
        let point: f64 = projection_step(SquareRoot, point_sqrt(variance))?;

        let center: Interval = projection_step(Seed, mean.hull())?;
        let separation: Interval = projection_step(Subtract, elapsed.target.sub(center))?;
        let slope: Interval = projection_step(Seed, rate.enclosed.hull())?;
        let product: Interval = projection_step(Multiply, separation.mul(slope))?;
        let squared: Interval = projection_step(Square, product.square())?;
        let total: Interval = projection_step(Add, base.target.add(squared))?;
        let target: Interval = projection_step(SquareRoot, total.sqrt())?;
        let enclosed: ScalarEnclosure =
            projection_step(Publish, ScalarEnclosure::new(point, target))?;
        Ok(ConditionedPhaseStandardError { enclosed })
    }
}

/// Measure the interval in half nanoseconds without rounding the newest anchor.
/// # Errors
/// Reject a reversed interval or one beyond the inclusive projection horizon.
fn projection_ticks(
    newest_half_ns: u128,
    at: MonotonicNs,
    horizon: MonotonicDurationNs,
) -> Result<u128, ConditionedProjectionError> {
    // Both doubled u64 coordinates and the half-tick anchor fit in 65 bits.
    let ticks: u128 = (u128::from(at.nanoseconds()) * 2)
        .checked_sub(newest_half_ns)
        .ok_or(ConditionedProjectionError::BeforeAnchor)?;
    if ticks > u128::from(horizon.nanoseconds()) * 2 {
        return Err(ConditionedProjectionError::BeyondHorizon);
    }
    Ok(ticks)
}

/// Convert the checked half-nanosecond span without rounding its origin.
/// # Errors
/// Preserve an unsupported time unit or a refused rational conversion.
fn elapsed_seconds(ticks: u128) -> Result<RoundedRationalSeconds, ConditionedProjectionError> {
    let denominator: NonZeroU64 =
        NonZeroU64::new(REFERENCE_DENOMINATOR).ok_or(ConditionedProjectionError::Invariant)?;
    RoundedRationalSeconds::new(RationalSign::Positive, ticks, denominator)
        .map_err(ConditionedProjectionError::Elapsed)
}

impl ConditionedHistory {
    /// Evaluate this committed fit and its phase standard error together at a
    /// whole nanosecond. The caller supplies a compatible origin, declarations
    /// and inclusive extrapolation limit. These do not establish live authority.
    /// No refit, mutation, ambient reading, freshness change or clock effect.
    /// # Errors
    /// Refuse a context mismatch before warmup, then a reversed or excessive
    /// interval before conversion. Preserve arithmetic and conversion failures.
    pub fn project(
        &self,
        context: DeclaredObservationContext,
        at: MonotonicNs,
        horizon: MonotonicDurationNs,
    ) -> Result<ConditionedProjection<'_>, ConditionedProjectionError> {
        if context != self.context {
            return Err(ConditionedProjectionError::ContextMismatch);
        }
        let report: &ConditionedHistoryReport =
            self.report().ok_or(ConditionedProjectionError::NoFit)?;
        let newest: &ExactObservationRow = self
            .newest_row()
            .ok_or(ConditionedProjectionError::Invariant)?;
        let ticks: u128 = projection_ticks(reference_ticks(newest), at, horizon)?;
        let elapsed: RoundedRationalSeconds = elapsed_seconds(ticks)?;
        let (correction, phase_error): (ConditionedPhaseSeconds, ConditionedPhaseStandardError) =
            report.projected_line(elapsed)?;
        Ok(ConditionedProjection {
            newest,
            report,
            at,
            elapsed,
            correction,
            phase_error,
        })
    }
}

/// Observe inactive slots on the committed owner after actual suffix selection.
#[cfg(test)]
#[path = "../../tests/private/conditioned_history.rs"]
mod tests;

/// Same-owner timing and agreement on a declared synthetic chart.
///
/// A contributor to the suffix search can disappear from numerical storage
/// during commit. Keep its original timing until the next successful search.
/// All times, source labels and terms are fixture assertions. They establish
/// no operator independence, actual receipt authenticity, physical accuracy,
/// clock continuity or permission to act.
pub(crate) mod agreement {
    use garde::Validate;
    use std::{fmt, num::NonZeroU64};
    use time_domain::{MonotonicDurationNs, MonotonicNs, RationalSign, RoundedRationalSeconds};

    use super::{
        ConditionedFitIssue, ConditionedFitOperation, ConditionedHistory, ConditionedHistoryError,
        ConditionedProjection, ConditionedProjectionError, DeclaredObservationContext,
        ExactObservationRow, Interval, MAX_ROWS, PreparedConditionedAppend, elapsed_seconds,
        point_mul, projection_step, projection_ticks, reference_ticks,
    };
    use crate::{
        BatchError, ConfiguredQuorum, FixtureBatch, FixtureEnclosureError, FixtureEndpointRounding,
        FixtureInterval, FixtureMinimum, FixtureProjectionTerms, FixtureSelection, FixtureWitness,
        QuorumError, QuorumThreshold, SelectionError, conditioned_window::PHASE_DENOMINATOR,
        projection_enclosure::enclose_labeled_scalars, select_fixture,
    };

    /// Refusal at the first failed numerical, timing or population boundary.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum FixtureConditionedError {
        /// The numerical owner refused construction or the proposed observation.
        History(ConditionedHistoryError),
        /// A path change, midpoint, receive or admission violated chronological order.
        Chronology,
        /// Reacquisition requires a newer path on the otherwise unchanged chart.
        PathGeneration,
        /// An explicit restart needs a nonempty history with every input expired.
        RestartUnavailable,
        /// The declared delay multiplier must be finite and at least one.
        InvalidDelayRatio,
        /// Invalid peer half-delay, invalid peer distance or half-delay above distance.
        InvalidPeerDelay,
        /// An inclusive final chart tick would preclude observing expiry.
        UnboundedLifetime,
        /// The relative cutoff could not be computed from the minimum delay.
        DelayArithmetic(ConditionedFitIssue),
        /// The adjusted peer delay exceeds the declared relative cutoff.
        ExcessDelay,
        /// A required distance limit was missing or was not positive, finite and normal.
        InvalidDistanceLimit,
        /// An original position's outward distance exceeds its inclusive ceiling.
        ExcessDistance,
        /// The original inclusive validity end of an input was exceeded.
        Expired,
        /// Final precision differs from the precision used for this preparation.
        PrecisionChanged,
        /// The caller's expected observation is absent or differs from the actual newest row.
        Anchor,
        /// The context, projection time, horizon or arithmetic was refused.
        Projection(ConditionedProjectionError),
        /// The unsigned fractional Q33 remainder could not be converted.
        Conversion(time_domain::RationalSecondsError),
        /// The signed Q33 geometry cannot be represented.
        Enclosure(FixtureEnclosureError),
        /// The saved quorum cannot be applied to the declared population.
        Quorum(QuorumError),
        /// A different configuration, mapping, clock or instant was supplied.
        Chart,
        /// The complete batch failed admission, including repeated group labels.
        Batch(BatchError),
        /// The original maximum-depth evaluator refused the batch.
        Selection(SelectionError),
        /// An internal exact row or range relationship was inconsistent.
        Invariant,
    }

    impl fmt::Display for FixtureConditionedError {
        /// Only fixed codes, bounded indices and declared causes reach diagnostics.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(out, "conditioned fixture: {self:?}")
        }
    }

    impl std::error::Error for FixtureConditionedError {
        /// Retain the original owner of each nested failure.
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            match self {
                Self::History(cause) => Some(cause),
                Self::Projection(cause) => Some(cause),
                Self::Conversion(cause) => Some(cause),
                Self::Enclosure(cause) => Some(cause),
                Self::Quorum(cause) => Some(cause),
                Self::Batch(cause) => Some(cause),
                Self::Selection(cause) => Some(cause),
                Self::Chronology
                | Self::PathGeneration
                | Self::RestartUnavailable
                | Self::InvalidDelayRatio
                | Self::InvalidPeerDelay
                | Self::UnboundedLifetime
                | Self::DelayArithmetic(_)
                | Self::ExcessDelay
                | Self::InvalidDistanceLimit
                | Self::ExcessDistance
                | Self::Expired
                | Self::PrecisionChanged
                | Self::Anchor
                | Self::Chart
                | Self::Invariant => None,
            }
        }
    }

    /// Original contributor identity and declared lifetime on its source's chart.
    #[derive(Clone, Copy)]
    pub struct FixtureContributor {
        /// Key copied from this operation's actual row.
        key: NonZeroU64,
        /// Trailing receive instant, distinct from the exchange midpoint.
        received: MonotonicNs,
        /// Last permitted evaluation, fixed on admission.
        through: MonotonicNs,
        /// Original projection term. In ratio mode this is half the adjusted peer delay.
        half_delay_seconds: f64,
    }

    impl fmt::Debug for FixtureContributor {
        /// Keep capture times and labels private.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("FixtureContributor { .. }")
        }
    }

    impl FixtureContributor {
        /// Return the original observation label within the source.
        #[must_use]
        pub const fn key(self) -> NonZeroU64 {
            self.key
        }

        /// Return the declared trailing receive, unchanged by projection.
        #[must_use]
        pub const fn received_at(self) -> MonotonicNs {
            self.received
        }

        /// Return the original inclusive validity end.
        #[must_use]
        pub const fn valid_through(self) -> MonotonicNs {
            self.through
        }

        /// Inspect the original half-delay term without deriving it from distance.
        #[must_use]
        pub const fn half_delay_seconds(self) -> f64 {
            self.half_delay_seconds
        }
    }

    /// All contributors must remain live through the same inclusive cutoff.
    fn earliest_cutoff(contributors: &[FixtureContributor]) -> Option<MonotonicNs> {
        contributors
            .iter()
            .copied()
            .map(FixtureContributor::valid_through)
            .min()
    }

    /// Timing for the entire most recent successful numerical input.
    struct InputTimes {
        /// Whole part of the earliest contributing midpoint before pruning.
        /// An integral lower bound never needs the additional half tick.
        first_midpoint_floor: MonotonicNs,
        /// Occupied prefix includes contributors removed by this commit.
        stamps: [FixtureContributor; MAX_ROWS],
        /// Input length before the suffix search discarded any rows.
        len: usize,
        /// Last successful admission, including during warmup.
        admitted: MonotonicNs,
        /// Checked raw geometry terms from the newest append.
        terms: FixtureProjectionTerms,
    }

    impl InputTimes {
        /// Stage original timings aligned to the numerical owner's exact inputs.
        /// # Errors
        /// Refuse impossible suffix lengths, crossed keys or a stale input.
        fn prepare(
            prior: Option<&Self>,
            append: &PreparedConditionedAppend<'_>,
            incoming: FixtureContributor,
            admitted: MonotonicNs,
            terms: FixtureProjectionTerms,
        ) -> Result<Self, FixtureConditionedError> {
            let (newest, kept): (&ExactObservationRow, &[ExactObservationRow]) = append
                .input_rows()
                .split_last()
                .ok_or(FixtureConditionedError::Invariant)?;
            if newest.observation_key() != incoming.key {
                return Err(FixtureConditionedError::Invariant);
            }
            let mut stamps: [FixtureContributor; MAX_ROWS] = [incoming; MAX_ROWS];
            if let Some(old) = prior {
                // Numerical preparation keeps a contiguous suffix after the prior
                // pruning and at most one capacity eviction. Neither renews age.
                let first: usize = old
                    .len
                    .checked_sub(kept.len())
                    .ok_or(FixtureConditionedError::Invariant)?;
                let original: &[FixtureContributor] = &old.stamps[first..old.len];
                if kept
                    .iter()
                    .zip(original)
                    .any(|(row, stamp)| row.observation_key() != stamp.key)
                {
                    return Err(FixtureConditionedError::Invariant);
                }
                stamps[..kept.len()].copy_from_slice(original);
            } else if !kept.is_empty() {
                return Err(FixtureConditionedError::Invariant);
            }
            // The append enforces strictly increasing half-tick midpoints.
            // Keep the first even if suffix selection drops its numerical row.
            let first: &ExactObservationRow = kept.first().unwrap_or(newest);
            let next: Self = Self {
                first_midpoint_floor: MonotonicNs::new(first.reference_whole_ns()),
                stamps,
                len: append.input_rows().len(),
                admitted,
                terms,
            };
            next.check_at(admitted)?;
            Ok(next)
        }

        /// Verify all original cutoffs without changing any reading or history.
        /// # Errors
        /// Reject a pre-admission instant or any expired contributor.
        fn check_at(&self, at: MonotonicNs) -> Result<(), FixtureConditionedError> {
            if at < self.admitted {
                return Err(FixtureConditionedError::Chronology);
            }
            if earliest_cutoff(&self.stamps[..self.len]).is_some_and(|end: MonotonicNs| at > end) {
                return Err(FixtureConditionedError::Expired);
            }
            Ok(())
        }
    }

    /// One exclusive numerical and timing update on a declared chart.
    /// Inspect both slices in lockstep before deciding whether to publish.
    /// The caller must discard the preparation on loss of authority.
    /// No operation here establishes live clock continuity.
    ///
    /// ```
    /// use std::num::NonZeroU64;
    /// use time_core::{DeclaredObservationContext, ExactObservationRow, FixtureConditionedSource,
    ///     FixtureProjectionTerms, PreparedFixtureConditionedAppend};
    /// use time_domain::MonotonicNs;
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let one: NonZeroU64 = NonZeroU64::MIN;
    /// let chart: DeclaredObservationContext = DeclaredObservationContext::new(one, one, one, one, one, one);
    /// let row: ExactObservationRow = ExactObservationRow::new(chart, one, 1, true, 0, 1.0)?;
    /// let mut source: FixtureConditionedSource = FixtureConditionedSource::new(chart, 3)?;
    /// let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    /// let receive: MonotonicNs = MonotonicNs::new(2);
    /// let end: MonotonicNs = MonotonicNs::new(4);
    /// let attempt: PreparedFixtureConditionedAppend<'_> =
    ///     source.prepare_append(row, 0.25, receive, end, receive, terms)?;
    /// assert_eq!(attempt.input_rows()[0].observation_key(), attempt.contributors()[0].key());
    /// attempt.commit_at(end, 0.25)?;
    /// assert_eq!(source.history().sample_count(), 1);
    /// # Ok(()) }
    /// ```
    ///
    /// ```compile_fail,E0382
    /// use time_core::{FixtureConditionedError, PreparedFixtureConditionedAppend};
    /// use time_domain::MonotonicNs;
    /// fn repeat(p: PreparedFixtureConditionedAppend<'_>, at: MonotonicNs) -> Result<(), FixtureConditionedError> {
    ///     p.commit_at(at, 0.25)?;
    ///     p.commit_at(at, 0.25)
    /// }
    /// ```
    ///
    /// ```compile_fail,E0499
    /// use time_core::{DeclaredObservationContext, ExactObservationRow, FixtureConditionedError,
    ///     FixtureConditionedSource, FixtureProjectionTerms};
    /// use time_domain::MonotonicNs;
    /// fn change(s: &mut FixtureConditionedSource, row: ExactObservationRow, t: MonotonicNs,
    ///           terms: FixtureProjectionTerms, next: DeclaredObservationContext) -> Result<(), FixtureConditionedError> {
    ///     let p: time_core::PreparedFixtureConditionedAppend<'_> = s.prepare_append(row, 0.25, t, t, t, terms)?;
    ///     s.reacquire_path(next, t)?;
    ///     p.commit_at(t, 0.25)
    /// }
    /// ```
    ///
    /// ```compile_fail,E0515
    /// use time_core::{FixtureContributor, PreparedFixtureConditionedAppend};
    /// fn detach<'a>(p: PreparedFixtureConditionedAppend<'a>) -> &'a [FixtureContributor] {
    ///     p.contributors()
    /// }
    /// ```
    ///
    /// ```compile_fail
    /// #![deny(unused_must_use)]
    /// use time_core::PreparedFixtureConditionedAppend;
    /// fn forward(p: PreparedFixtureConditionedAppend<'_>) -> PreparedFixtureConditionedAppend<'_> { p }
    /// fn ignore(p: PreparedFixtureConditionedAppend<'_>) {
    ///     forward(p);
    /// }
    /// ```
    #[must_use = "inspect the original contributors before committing or cancelling the paired append"]
    pub struct PreparedFixtureConditionedAppend<'source> {
        /// Exclusive numerical destination and fully evaluated proposed population.
        numerical: PreparedConditionedAppend<'source>,
        /// Other half of the same exclusively borrowed source.
        destination: &'source mut Option<InputTimes>,
        /// Original lifetimes for the exact numerical input, checked at preparation.
        times: InputTimes,
    }

    impl fmt::Debug for PreparedFixtureConditionedAppend<'_> {
        /// Omit observations, terms and times from diagnostics.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("PreparedFixtureConditionedAppend { .. }")
        }
    }

    impl PreparedFixtureConditionedAppend<'_> {
        /// Borrow every input to this search, including rows pruned by its result.
        #[must_use]
        pub fn input_rows(&self) -> &[ExactObservationRow] {
            self.numerical.input_rows()
        }

        /// Borrow the original timing records aligned with the input rows.
        /// A capacity victim removed before this search is absent from both.
        #[must_use]
        pub fn contributors(&self) -> &[FixtureContributor] {
            &self.times.stamps[..self.times.len]
        }

        /// Publish both populations once at the declared final instant.
        /// No clock read, callback, allocation or fallible work follows the guard.
        /// # Errors
        /// A rewind, any expired input or a different current precision in
        /// seconds consumes the proposal and leaves the source unchanged.
        pub fn commit_at(
            mut self,
            at: MonotonicNs,
            current_precision_seconds: f64,
        ) -> Result<(), FixtureConditionedError> {
            // The preparation already checked every input at its own instant.
            if at != self.times.admitted {
                self.times.check_at(at)?;
            }
            // Only an exact match to the validated positive finite value can pass.
            if current_precision_seconds.to_bits() != self.numerical.next.precision.to_bits() {
                return Err(FixtureConditionedError::PrecisionChanged);
            }
            self.times.admitted = at;
            self.numerical.commit();
            *self.destination = Some(self.times);
            Ok(())
        }
    }

    /// A positive adjusted peer half-delay in seconds. Construct this from
    /// the absolute-quality result, before adding any advertised root delay.
    /// The distance guard checks the numerical relation, not provenance.
    #[derive(Clone, Copy, Validate)]
    #[garde(context(f64))]
    #[must_use = "keep the checked half-delay with its original path and cutoff"]
    pub struct FixturePeerHalfDelay {
        /// Checked against this receipt's own peer distance, including in warmup.
        #[garde(custom(|half: &f64, distance: &f64| peer_delay_rule(*half, *distance)))]
        seconds: f64,
    }

    /// # Errors
    /// Reject unsupported seconds or a half-delay larger than its peer distance.
    fn peer_delay_rule(half: f64, distance: f64) -> garde::Result {
        if half.is_normal() && half > 0.0 && distance.is_normal() && half <= distance {
            Ok(())
        } else {
            Err(garde::Error::new("invalid peer delay"))
        }
    }

    impl FixturePeerHalfDelay {
        /// Check both original quantities before storing even one observation.
        /// # Errors
        /// Require finite positive normal seconds and half-delay at most distance.
        pub fn new(
            half_delay_seconds: f64,
            peer_distance_seconds: f64,
        ) -> Result<Self, FixtureConditionedError> {
            let delay: Self = Self {
                seconds: half_delay_seconds,
            };
            delay
                .validate_with(&peer_distance_seconds)
                .map_err(|_| FixtureConditionedError::InvalidPeerDelay)?;
            Ok(delay)
        }
    }

    /// Dimensionless ceiling on the ratio to the prior minimum. This
    /// laboratory comparison supplies no default, lifetime or path evidence.
    /// Equality compares the exact multiplier. Construction excludes NaN,
    /// infinities and both zeros, so equal values have identical bits.
    #[derive(Clone, Copy, PartialEq, Validate)]
    #[must_use = "keep the declared delay ratio fixed across a path"]
    pub struct FixtureDelayRatio {
        /// Maximum multiplier of the minimum carried half-delay.
        #[garde(custom(|value: &f64, (): &()| ratio_rule(*value)))]
        multiplier: f64,
    }

    /// Check finiteness explicitly because a NaN is unordered.
    /// # Errors
    /// Reject an unsupported multiplier without exposing its value.
    fn ratio_rule(value: f64) -> garde::Result {
        if value.is_finite() && value >= 1.0 {
            Ok(())
        } else {
            Err(garde::Error::new("invalid delay ratio"))
        }
    }

    impl FixtureDelayRatio {
        /// Fix a multiplier before admitting any peer delay on a path.
        /// # Errors
        /// Reject a nonfinite multiplier or one below one.
        pub fn new(multiplier: f64) -> Result<Self, FixtureConditionedError> {
            let ratio: Self = Self { multiplier };
            ratio
                .validate()
                .map_err(|_| FixtureConditionedError::InvalidDelayRatio)?;
            Ok(ratio)
        }

        /// Check a new observation against the six preceding adjusted
        /// peer half-delays, before eviction. The caller owns the ordered
        /// path population, original lifetimes and admission decision.
        /// # Errors
        /// Refuse an unrepresentable limit or a delay above that limit.
        pub fn check_six(
            self,
            previous: &[FixturePeerHalfDelay; 6],
            incoming: FixturePeerHalfDelay,
        ) -> Result<(), FixtureConditionedError> {
            self.compare(
                previous
                    .iter()
                    .map(|delay: &FixturePeerHalfDelay| -> f64 { delay.seconds }),
                incoming,
            )
        }

        /// Compare once against the inclusive rounded product, without growth.
        /// Both callers supply only positive, previously checked observations.
        /// # Errors
        /// Refuse an empty population, arithmetic failure or excess delay.
        fn compare(
            self,
            prior: impl Iterator<Item = f64>,
            incoming: FixturePeerHalfDelay,
        ) -> Result<(), FixtureConditionedError> {
            let minimum: f64 = prior
                .reduce(f64::min)
                .ok_or(FixtureConditionedError::Invariant)?;
            let limit: f64 =
                point_mul(minimum, self.multiplier).map_err(|cause: super::ArithmeticError| {
                    FixtureConditionedError::DelayArithmetic(super::super::arithmetic_issue(cause))
                })?;
            if incoming.seconds > limit {
                return Err(FixtureConditionedError::ExcessDelay);
            }
            Ok(())
        }

        /// Check the incoming sample against this operation's aligned prior
        /// inputs. The auxiliary prefix contributes to the minimum only.
        /// # Errors
        /// Reject an invalid declaration even in warmup. Refuse an impossible
        /// population, failed product or excessive delay before publication.
        fn check(
            self,
            times: &InputTimes,
            prefix: usize,
            peer_distance: f64,
        ) -> Result<(), FixtureConditionedError> {
            let (incoming, carried): (&FixtureContributor, &[FixtureContributor]) = times.stamps
                [..times.len]
                .split_last()
                .ok_or(FixtureConditionedError::Invariant)?;
            if incoming.through.nanoseconds() == u64::MAX {
                return Err(FixtureConditionedError::UnboundedLifetime);
            }
            let delay: FixturePeerHalfDelay =
                FixturePeerHalfDelay::new(incoming.half_delay_seconds, peer_distance)?;
            let current: usize = carried
                .len()
                .checked_sub(prefix)
                .ok_or(FixtureConditionedError::Invariant)?;
            if current < 6 {
                return Ok(());
            }
            self.compare(
                carried
                    .iter()
                    .map(|stamp: &FixtureContributor| -> f64 { stamp.half_delay_seconds }),
                delay,
            )
        }
    }

    /// Bounded mathematical source retaining the original timing of each donor.
    /// Read-only evaluation cannot refresh observations or establish live eligibility.
    pub struct FixtureConditionedSource {
        /// The only numerical owner. Mutation must go through the paired append.
        history: ConditionedHistory,
        /// Comparison fixed at construction across path changes and expiry.
        delay_ratio: Option<FixtureDelayRatio>,
        /// Earliest permitted midpoint since creation, path change or restart.
        path_start: MonotonicNs,
        /// Empty exactly until the first successful append on this path.
        times: Option<InputTimes>,
    }

    impl fmt::Debug for FixtureConditionedSource {
        /// Redact original labels, values and timing.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("FixtureConditionedSource { .. }")
        }
    }

    impl FixtureConditionedSource {
        /// Create an empty source on its initial path at the declared chart origin.
        /// # Errors
        /// Preserve an unsupported numerical history minimum.
        pub fn new(
            context: DeclaredObservationContext,
            minimum: usize,
        ) -> Result<Self, FixtureConditionedError> {
            let history: ConditionedHistory = ConditionedHistory::new(context, minimum)
                .map_err(FixtureConditionedError::History)?;
            Ok(Self {
                history,
                delay_ratio: None,
                path_start: MonotonicNs::new(0),
                times: None,
            })
        }

        /// Start a fixture with an explicit adjusted peer delay comparison.
        /// The caller must pass the original adjusted peer delay divided by two
        /// as each projection's half-delay, after absolute quality checks.
        /// With six prior current inputs, compare against the minimum of all
        /// carried inputs times the ratio, inclusive after one binary64 multiply.
        /// No elapsed growth is assumed. Original lifetimes bound retention.
        /// # Errors
        /// Reject a nonfinite multiplier, a ratio below one or an invalid minimum.
        pub fn with_delay_ratio(
            context: DeclaredObservationContext,
            minimum: usize,
            multiplier: f64,
        ) -> Result<Self, FixtureConditionedError> {
            let ratio: FixtureDelayRatio = FixtureDelayRatio::new(multiplier)?;
            let mut source: Self = Self::new(context, minimum)?;
            source.delay_ratio = Some(ratio);
            Ok(source)
        }

        /// Inspect the committed numerical owner without mutable access to it.
        #[must_use]
        pub const fn history(&self) -> &ConditionedHistory {
            &self.history
        }

        /// Borrow the last committed timing and anchor terms, even when raw projection refuses.
        /// These historical observations establish neither current eligibility nor authority.
        #[must_use]
        pub fn committed_timing(
            &self,
        ) -> Option<(MonotonicNs, &[FixtureContributor], FixtureProjectionTerms)> {
            self.times
                .as_ref()
                .map(|times: &InputTimes| (times.admitted, &times.stamps[..times.len], times.terms))
        }

        /// Retire this path immediately and require fresh warmup under the same minimum.
        /// The caller declares the change at its observation time on this chart.
        /// No delay measurement infers a change or resets a transport budget.
        /// # Errors
        /// Preserve both owners on a repeated, older or unrelated declaration,
        /// a rewind behind the last change or admission, or a refused minimum.
        pub fn reacquire_path(
            &mut self,
            next: DeclaredObservationContext,
            observed: MonotonicNs,
        ) -> Result<(), FixtureConditionedError> {
            if !next.advances_path_of(self.history.context()) {
                return Err(FixtureConditionedError::PathGeneration);
            }
            if observed < self.path_start
                || self
                    .times
                    .as_ref()
                    .is_some_and(|old: &InputTimes| observed < old.admitted)
            {
                return Err(FixtureConditionedError::Chronology);
            }
            self.restart(next, observed)
        }

        /// Retire a wholly expired population without claiming a path change.
        /// Keep the context, minimum and any delay ratio. Require fresh warmup
        /// with midpoints at or after this instant. The caller still owns
        /// exchange span, replay, authorization and all transport accounting.
        /// # Errors
        /// Keep both owners on an empty source, rewind, any still valid input
        /// (including the inclusive cutoff), or a refused history minimum.
        pub fn restart_after_expiry(
            &mut self,
            observed: MonotonicNs,
        ) -> Result<(), FixtureConditionedError> {
            let times: &InputTimes = self
                .times
                .as_ref()
                .ok_or(FixtureConditionedError::RestartUnavailable)?;
            if observed < times.admitted {
                return Err(FixtureConditionedError::Chronology);
            }
            if times.stamps[..times.len]
                .iter()
                .any(|stamp: &FixtureContributor| observed <= stamp.through)
            {
                return Err(FixtureConditionedError::RestartUnavailable);
            }
            self.restart(self.history.context(), observed)
        }

        /// Replace the two populations together after the transition guard.
        /// # Errors
        /// Preserve the previous state if construction refuses the minimum.
        fn restart(
            &mut self,
            context: DeclaredObservationContext,
            observed: MonotonicNs,
        ) -> Result<(), FixtureConditionedError> {
            self.history = ConditionedHistory::new(context, self.history.configured_minimum())
                .map_err(FixtureConditionedError::History)?;
            self.path_start = observed;
            self.times = None;
            Ok(())
        }

        /// Admit a chronological row, timing and raw-anchor terms at one declared instant.
        /// The caller declares the trailing receive, inclusive expiry and the
        /// instant of admission. Already received rows may be processed together.
        /// The caller must bind the full exchange to its original path. This
        /// numerical boundary can check the midpoint but has no send timestamp.
        /// # Errors
        /// Reject reversed time, invalid history or any expired input before
        /// replacing either owner. Preserve any declared delay comparison
        /// refusal. No clock read, callback or other effect.
        pub fn append(
            &mut self,
            row: ExactObservationRow,
            precision: f64,
            received: MonotonicNs,
            through: MonotonicNs,
            admitted: MonotonicNs,
            terms: FixtureProjectionTerms,
        ) -> Result<(), FixtureConditionedError> {
            self.prepare_append(row, precision, received, through, admitted, terms)?
                .commit_at(admitted, precision)
        }

        /// Stage the complete numerical decision and its original timing records.
        /// The caller binds the exchange to its path and supplies the trailing
        /// receive, inclusive validity end and preparation time on that chart.
        /// No row becomes visible until the consuming final check. Dropping the
        /// preparation on withdrawal preserves both populations.
        /// # Errors
        /// Reject reversed time, invalid history or any already expired input.
        /// In ratio mode require positive peer half-delay at most the peer
        /// distance, observable expiry and a passing comparison after warmup.
        pub fn prepare_append(
            &mut self,
            row: ExactObservationRow,
            precision: f64,
            received: MonotonicNs,
            through: MonotonicNs,
            prepared_at: MonotonicNs,
            terms: FixtureProjectionTerms,
        ) -> Result<PreparedFixtureConditionedAppend<'_>, FixtureConditionedError> {
            if reference_ticks(&row) < u128::from(self.path_start.nanoseconds()) * 2
                || u128::from(received.nanoseconds()) * 2 < reference_ticks(&row)
                || prepared_at < received
                || self.times.as_ref().is_some_and(|old: &InputTimes| {
                    prepared_at < old.admitted || received < old.stamps[old.len - 1].received
                })
            {
                return Err(FixtureConditionedError::Chronology);
            }
            let incoming: FixtureContributor = FixtureContributor {
                key: row.observation_key(),
                received,
                through,
                half_delay_seconds: terms.half_delay_seconds(),
            };
            let prepared: PreparedConditionedAppend<'_> = self
                .history
                .prepare_append(row, precision)
                .map_err(FixtureConditionedError::History)?;
            let times: InputTimes =
                InputTimes::prepare(self.times.as_ref(), &prepared, incoming, prepared_at, terms)?;
            if let Some(ratio) = self.delay_ratio {
                ratio.check(&times, prepared.input_prefix(), row.peer_distance_seconds())?;
            }
            Ok(PreparedFixtureConditionedAppend {
                numerical: prepared,
                destination: &mut self.times,
                times,
            })
        }

        /// Evaluate the explicitly expected newest observation and its fitted line.
        /// This is an as-of query. The supplied horizon bounds extrapolation only.
        /// # Errors
        /// Reject an absent or substituted anchor, invalid timing or failed
        /// numerical projection or enclosure. The source stays unchanged.
        pub fn project_latest(
            &self,
            expected: &ExactObservationRow,
            at: MonotonicNs,
            horizon: MonotonicDurationNs,
        ) -> Result<FixtureConditionedView<'_>, FixtureConditionedError> {
            let row: &ExactObservationRow = self
                .history
                .newest_row()
                .ok_or(FixtureConditionedError::Anchor)?;
            if !row.same_input(expected) {
                return Err(FixtureConditionedError::Anchor);
            }
            let times: &InputTimes = self
                .times
                .as_ref()
                .ok_or(FixtureConditionedError::Invariant)?;
            times.check_at(at)?;
            let fit: ConditionedProjection<'_> = self
                .history
                .project(expected.context(), at, horizon)
                .map_err(FixtureConditionedError::Projection)?;
            let bounds: AnchorBounds = raw_interval(&fit, times.terms)?;
            Ok(FixtureConditionedView {
                history: &self.history,
                fit,
                horizon,
                times,
                bounds,
                operator: None,
            })
        }
    }

    /// A caller-declared laboratory group, distinct from a source or generation.
    /// Equality is meaningful only within the same frozen catalogue. It supplies
    /// no evidence of provider identity or independence.
    #[derive(Clone, Copy, Eq, PartialEq)]
    pub struct DeclaredOperator(NonZeroU64);

    impl DeclaredOperator {
        /// Name one group in the caller's configuration before acquisition.
        #[must_use]
        pub const fn new(label: NonZeroU64) -> Self {
            Self(label)
        }
    }

    impl fmt::Debug for DeclaredOperator {
        /// Keep correlatable labels out of diagnostics.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("DeclaredOperator { .. }")
        }
    }

    /// One source at one supplied instant. The fitted line and the raw-anchor
    /// interval are distinct. Neither grants permission to adjust a clock.
    pub struct FixtureConditionedView<'source> {
        /// The immutable input to this projection, for exact continuity across evaluations.
        history: &'source ConditionedHistory,
        /// Projection on the exact committed population.
        fit: ConditionedProjection<'source>,
        /// Original inclusive limit, fixed before comparing this projection.
        horizon: MonotonicDurationNs,
        /// Original timing of every input to the last suffix search.
        times: &'source InputTimes,
        /// Raw geometry computed once from this exact projection.
        bounds: AnchorBounds,
        /// Absent only for positional geometry without operator declarations.
        operator: Option<DeclaredOperator>,
    }

    /// Identity and timing of a position in an ordered laboratory acquisition.
    /// Neither these assertions nor the absence of a timestamp grant a vote.
    #[derive(Clone, Copy, Eq, PartialEq)]
    #[must_use = "bind the declaration to its original catalogue position"]
    pub struct FixtureSeriesDeclaration {
        /// Original source, association and chart generations.
        chart: DeclaredObservationContext,
        /// Pre-selection operator, including nonvoting positions.
        operator: DeclaredOperator,
        /// Extrapolation policy to preserve on replacement.
        horizon: MonotonicDurationNs,
        /// Earliest inclusive end of the original triplet.
        through: MonotonicNs,
    }

    impl FixtureSeriesDeclaration {
        /// Declare a position without a measured series. The refresh checks
        /// label, chart, horizon and cutoff against the compared population.
        /// The acquisition owner must verify the original receipts and clock.
        pub const fn new(
            chart: DeclaredObservationContext,
            operator: DeclaredOperator,
            horizon: MonotonicDurationNs,
            through: MonotonicNs,
        ) -> Self {
            Self {
                chart,
                operator,
                horizon,
                through,
            }
        }
    }

    /// Keep the original declaration even when the triplet was unmeasured.
    /// Only an actual fit can supply numerical observations.
    pub(crate) struct OriginalSeries {
        /// Same identity and timing checks on both kinds of predecessor.
        declaration: FixtureSeriesDeclaration,
        /// No substitutes for missing rows, cutoffs or measurement terms.
        measured: Option<MeasuredSeries>,
    }

    /// Reprojection changes the evaluation time and output, never these inputs.
    struct MeasuredSeries {
        /// Original ordered observations on one declared association.
        rows: [ExactObservationRow; 3],
        /// Aligned receive times, deadlines and individual delay terms.
        contributors: [FixtureContributor; 3],
        /// Precision used for the committed fit.
        precision: f64,
        /// Successful append time, distinct from the most recent receive.
        admitted: MonotonicNs,
        /// Terms of the raw interval, independent of the fitted error.
        terms: FixtureProjectionTerms,
    }

    impl FixtureContributor {
        /// Preserve every admitted deadline and the bit pattern of each delay.
        fn same_input(&self, other: &Self) -> bool {
            let Self {
                key,
                received,
                through,
                half_delay_seconds,
            } = self;
            *key == other.key
                && *received == other.received
                && *through == other.through
                && half_delay_seconds.to_bits() == other.half_delay_seconds.to_bits()
        }
    }

    impl MeasuredSeries {
        /// Compare every original row, timestamp and precision bit.
        fn same_input(&self, other: &Self) -> bool {
            let Self {
                rows,
                contributors,
                precision,
                admitted,
                terms,
            } = self;
            *admitted == other.admitted
                && precision.to_bits() == other.precision.to_bits()
                && terms.same_input(&other.terms)
                && rows.iter().zip(&other.rows).all(
                    |(old, new): (&ExactObservationRow, &ExactObservationRow)| old.same_input(new),
                )
                && contributors.iter().zip(&other.contributors).all(
                    |(old, new): (&FixtureContributor, &FixtureContributor)| old.same_input(new),
                )
        }
    }

    /// Only the numerical terms needed to recheck one original at a later
    /// instant. No receipt, score or authority survives in this value.
    pub(crate) struct ProjectionWindow {
        /// Exact midpoint in half nanoseconds on the original clock.
        newest_half_ns: u128,
        /// Inclusive extrapolation limit chosen before the comparison.
        horizon: MonotonicDurationNs,
        /// Original delay, dispersion and growth rate.
        terms: FixtureProjectionTerms,
    }

    impl ProjectionWindow {
        /// Apply the same horizon and outward distance at the proposed close
        /// to a current view or to the one it just replaced.
        /// # Errors
        /// Preserve reversal, projection, arithmetic and distance failures.
        pub(crate) fn check_at(
            &self,
            closing: MonotonicNs,
            limit: Option<FixtureRootDistanceLimit>,
        ) -> Result<(), FixtureConditionedError> {
            let ticks: u128 = projection_ticks(self.newest_half_ns, closing, self.horizon)
                .map_err(FixtureConditionedError::Projection)?;
            if let Some(ceiling) = limit {
                let distance: Interval = elapsed_seconds(ticks)
                    .and_then(age_interval)
                    .and_then(|age: Interval| aged_distance(self.terms, age))
                    .map_err(FixtureConditionedError::Projection)?;
                ceiling.check(distance)?;
            }
            Ok(())
        }
    }

    impl OriginalSeries {
        /// Retain only this departing series' own projection limits. An
        /// unmeasured position cannot supply continuous numerical support.
        pub(crate) fn projection_window(&self) -> Option<ProjectionWindow> {
            Some(ProjectionWindow {
                newest_half_ns: reference_ticks(self.newest_input()?.0),
                horizon: self.declaration.horizon,
                terms: self.measured.as_ref()?.terms,
            })
        }

        /// Borrow the actual principal input from the retained position. A gap
        /// has neither an observation nor an independent receipt time.
        pub(crate) fn newest_input(&self) -> Option<(&ExactObservationRow, MonotonicNs)> {
            let measured: &MeasuredSeries = self.measured.as_ref()?;
            let row: &ExactObservationRow = measured.rows.last()?;
            let latest: &FixtureContributor = measured.contributors.last()?;
            (latest.key() == row.observation_key()).then_some((row, latest.received_at()))
        }

        /// Bind a complete three-row fit without fitting or projecting it again.
        /// Refuse longer searches, discarded rows and undeclared operators.
        pub(crate) fn capture(view: &FixtureConditionedView<'_>) -> Option<Self> {
            let history: &ConditionedHistory = view.history;
            if history.configured_minimum() != 3 || history.retained_prefix() != 0 {
                return None;
            }
            Some(Self {
                declaration: FixtureSeriesDeclaration::new(
                    history.context(),
                    view.declared_operator()?,
                    view.horizon,
                    earliest_cutoff(view.contributors())?,
                ),
                measured: Some(MeasuredSeries {
                    rows: history.original_rows().try_into().ok()?,
                    contributors: view.contributors().try_into().ok()?,
                    precision: history.current_precision_seconds()?,
                    admitted: view.admitted_at(),
                    terms: view.terms(),
                }),
            })
        }

        /// Match a nonvoting position to the actual measured chart. A gap
        /// with expired evidence cannot start a sequence.
        pub(crate) fn unmeasured(
            declaration: FixtureSeriesDeclaration,
            label: NonZeroU64,
            anchor: &FixtureConditionedView<'_>,
        ) -> Option<Self> {
            (label == declaration.chart.logical_source()
                && declaration
                    .chart
                    .shares_projection_chart(anchor.history.context())
                && declaration.horizon == anchor.horizon
                && anchor.fit.projected_at() <= declaration.through)
                .then_some(Self {
                    declaration,
                    measured: None,
                })
        }

        /// An untouched gap has no fit, even while the declaration is current.
        pub(crate) const fn is_unmeasured(&self) -> bool {
            self.measured.is_none()
        }

        /// Replace this position's declaration only. The acquisition owner
        /// verifies all receipts and supplies the original leading send.
        /// Refuse a different identity or policy, reused association, late
        /// projection or a send outside the interval since the previous close.
        pub(crate) fn replace_unmeasured(
            &self,
            declaration: FixtureSeriesDeclaration,
            sent: MonotonicNs,
            floor: MonotonicNs,
            anchor: &FixtureConditionedView<'_>,
        ) -> Option<Self> {
            if sent < floor
                || sent > anchor.fit.projected_at()
                || declaration.operator != self.declaration.operator
                || declaration.horizon != self.declaration.horizon
                || !declaration
                    .chart
                    .advances_association_of(self.declaration.chart)
            {
                return None;
            }
            Self::unmeasured(declaration, self.declaration.chart.logical_source(), anchor)
        }

        /// Equality at the earliest original cutoff is still live.
        pub(crate) fn expired_at(&self, at: MonotonicNs) -> bool {
            at > self.declaration.through
        }

        /// Only identical measurements can reappear as untouched live views.
        pub(crate) fn same_input(&self, other: &Self) -> bool {
            self.declaration == other.declaration
                && matches!((&self.measured, &other.measured), (Some(a), Some(b)) if a.same_input(b))
        }

        /// Check the first fitted midpoint with full half-tick precision.
        /// An unmeasured declaration contributes no earlier observation.
        pub(crate) fn measured_since(&self, bound: MonotonicNs) -> bool {
            self.measured
                .as_ref()
                .is_none_or(|series: &MeasuredSeries| -> bool {
                    reference_ticks(&series.rows[0]) >= u128::from(bound.nanoseconds()) * 2
                })
        }

        /// Require an actual new series on the same chart, starting no earlier
        /// than the prior projection. The acquisition owner also checks its
        /// previous closing time. Both coordinates fit exactly in 65 bits.
        pub(crate) fn renews(&self, prior: &Self, floor: MonotonicNs) -> bool {
            let Some(current) = &self.measured else {
                return false;
            };
            self.declaration.operator == prior.declaration.operator
                && self.declaration.horizon == prior.declaration.horizon
                && self
                    .declaration
                    .chart
                    .advances_association_of(prior.declaration.chart)
                && self.measured_since(floor)
                && prior.measured.as_ref().is_none_or(|old: &MeasuredSeries| {
                    current.contributors[2].received > old.contributors[2].received
                })
        }
    }

    /// Outer selection and sufficient common points have different rounding
    /// directions. Both use the same checked anchor, rate and distance terms.
    struct AnchorBounds {
        /// Same outward distance used to enclose the raw anchor, before Q33 rounding.
        distance: Interval,
        /// Closed outer enclosure for comparison with every other source.
        outer: FixtureInterval,
        /// Integer ticks covered for every center and radius in the arithmetic bounds.
        inner: Option<FixtureInterval>,
    }

    impl fmt::Debug for FixtureConditionedView<'_> {
        /// Omit labels, coordinates and estimates.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("FixtureConditionedView { .. }")
        }
    }

    impl<'source> FixtureConditionedView<'source> {
        /// Check the original fitted coordinates, including half ticks, on
        /// the unchanged chart. Expiry remains a separate, earlier gate.
        /// # Errors
        /// Reject a foreign clock, revision, row, receive or admission time.
        pub(crate) fn check_reference_chart(
            &self,
            chart: &crate::FixtureAffineChart,
        ) -> Result<(), crate::FixtureChartError> {
            let context: DeclaredObservationContext = self.history.context();
            if context.clock_generation() != chart.frames().source_frame()
                || context.mapping_generation() != chart.frames().source_generation()
            {
                return Err(crate::FixtureChartError::SourceMappingMismatch);
            }
            let domain: crate::FixtureChartDomain = chart.domain();
            let inside: std::ops::RangeInclusive<MonotonicNs> = domain.start()..=domain.end();
            let ticks: std::ops::RangeInclusive<u128> = u128::from(domain.start().nanoseconds()) * 2
                ..=u128::from(domain.end().nanoseconds()) * 2;
            for (index, row) in self.history.original_rows().iter().enumerate() {
                if !ticks.contains(&reference_ticks(row)) {
                    return Err(crate::FixtureChartError::HistoryOutsideDomain { index });
                }
            }
            if !inside.contains(&self.admitted_at())
                || !inside.contains(&self.fit().projected_at())
                || self
                    .contributors()
                    .iter()
                    .any(|c: &FixtureContributor| !inside.contains(&c.received_at()))
            {
                return Err(crate::FixtureChartError::QueryOutsideDomain);
            }
            Ok(())
        }

        /// Attach this position's original declaration for a grouped comparison.
        /// The caller owns its provenance and order. Never derive the declaration
        /// from a fitted value. This consumes the view and leaves history unchanged.
        #[must_use]
        pub const fn for_operator(mut self, operator: DeclaredOperator) -> Self {
            self.operator = Some(operator);
            self
        }

        /// Read the declaration supplied with this original position, if any.
        #[must_use]
        pub const fn declared_operator(&self) -> Option<DeclaredOperator> {
            self.operator
        }

        /// Inspect the fitted estimate without substituting it for raw geometry.
        #[must_use]
        pub const fn fit(&self) -> &ConditionedProjection<'source> {
            &self.fit
        }

        /// Return the original earliest midpoint rounded down. This preserves
        /// comparison against an integral lower bound even at a half tick.
        /// The acquisition owner still checks the entire capture bracket.
        pub(crate) const fn first_midpoint_floor(&self) -> MonotonicNs {
            self.times.first_midpoint_floor
        }

        /// Inspect all original timing records in numerical input order.
        #[must_use]
        pub fn contributors(&self) -> &[FixtureContributor] {
            &self.times.stamps[..self.times.len]
        }

        /// Read the instant of the last successful admission.
        #[must_use]
        pub const fn admitted_at(&self) -> MonotonicNs {
            self.times.admitted
        }

        /// Read the raw-anchor terms admitted with the newest row.
        #[must_use]
        pub const fn terms(&self) -> FixtureProjectionTerms {
            self.times.terms
        }

        /// Inspect the exact interval passed to the batch owner.
        #[must_use]
        pub const fn interval(&self) -> &FixtureInterval {
            &self.bounds.outer
        }
    }

    /// Enclose the fractional anchor plus drift, and the declared distance.
    /// The large integral Q33 shift is handled separately with integer arithmetic.
    /// # Errors
    /// Preserve the first failed arithmetic operation, publishing no interval.
    fn geometry(
        fit: &ConditionedProjection<'_>,
        fractional: RoundedRationalSeconds,
        terms: FixtureProjectionTerms,
    ) -> Result<(Interval, Interval), ConditionedProjectionError> {
        use ConditionedFitOperation::{Add, Multiply, Seed};
        let fraction: Interval = projection_step(
            Seed,
            Interval::from_error(fractional.seconds(), fractional.absolute_roundoff_seconds()),
        )?;
        let age: Interval = age_interval(fit.elapsed())?;
        let rate: Interval = projection_step(Seed, fit.report().frequency_ratio().enclosed.hull())?;
        let drift: Interval = projection_step(Multiply, age.mul(rate))?;
        let center: Interval = projection_step(Add, fraction.add(drift))?;
        Ok((center, aged_distance(terms, age)?))
    }

    /// Enclose the age including the original rational conversion error.
    /// # Errors
    /// Preserve any error admitting the interval endpoints.
    fn age_interval(
        elapsed: RoundedRationalSeconds,
    ) -> Result<Interval, ConditionedProjectionError> {
        projection_step(
            ConditionedFitOperation::Seed,
            Interval::from_error(elapsed.seconds(), elapsed.absolute_roundoff_seconds()),
        )
    }

    /// Enclose the newest row's aged distance for both selection and consumption.
    /// # Errors
    /// Preserve the first failed operation without producing partial geometry.
    fn aged_distance(
        terms: FixtureProjectionTerms,
        age: Interval,
    ) -> Result<Interval, ConditionedProjectionError> {
        use ConditionedFitOperation::{Add, Multiply, Seed};
        let delay: Interval = projection_step(Seed, Interval::exact(terms.half_delay_seconds()))?;
        let dispersion: Interval =
            projection_step(Seed, Interval::exact(terms.dispersion_seconds()))?;
        let skew: Interval =
            projection_step(Seed, Interval::exact(terms.skew_seconds_per_second()))?;
        let initial: Interval = projection_step(Add, delay.add(dispersion))?;
        let growth: Interval = projection_step(Multiply, age.mul(skew))?;
        projection_step(Add, initial.add(growth))
    }

    /// Restore the signed integral shift after outward rounding on the lattice.
    /// # Errors
    /// Refuse overflow without clipping a bound or publishing a partial result.
    fn shifted(whole: i128, endpoint: i64) -> Result<i64, FixtureConditionedError> {
        whole
            .checked_add(i128::from(endpoint))
            .and_then(|value: i128| i64::try_from(value).ok())
            .ok_or(FixtureConditionedError::Enclosure(
                FixtureEnclosureError::Unrepresentable,
            ))
    }

    /// Enclose the raw newest observation at the projected instant. One Q33
    /// tick equals exactly one billion units of the corrected phase numerator.
    /// # Errors
    /// Refuse invalid conversion, range or arithmetic, including a residual
    /// interval outside the signed lattice even if translation could rescue it.
    fn raw_interval(
        fit: &ConditionedProjection<'_>,
        terms: FixtureProjectionTerms,
    ) -> Result<AnchorBounds, FixtureConditionedError> {
        const UNITS: i128 = 1_000_000_000;
        let row: &ExactObservationRow = fit.newest_row();
        let label: u64 = row.context().logical_source().get();
        let whole: i128 = row.corrected_phase_numerator().div_euclid(UNITS);
        let remainder: u128 = row
            .corrected_phase_numerator()
            .rem_euclid(UNITS)
            .unsigned_abs();
        let denominator: NonZeroU64 =
            NonZeroU64::new(PHASE_DENOMINATOR).ok_or(FixtureConditionedError::Invariant)?;
        let fractional: RoundedRationalSeconds =
            RoundedRationalSeconds::new(RationalSign::Positive, remainder, denominator)
                .map_err(FixtureConditionedError::Conversion)?;
        let (center, distance): (Interval, Interval) =
            geometry(fit, fractional, terms).map_err(FixtureConditionedError::Projection)?;
        let (low, ..) = enclose_labeled_scalars(label, center.lower(), distance.upper())
            .map_err(FixtureConditionedError::Enclosure)?;
        let (high, ..) = enclose_labeled_scalars(label, center.upper(), distance.upper())
            .map_err(FixtureConditionedError::Enclosure)?;
        let outer: FixtureInterval = checked_interval(
            label,
            shifted(whole, low.lower())?,
            shifted(whole, high.upper())?,
        )?;
        // The largest possible left endpoint uses the upper center and
        // smallest radius. The smallest right endpoint uses the lower center
        // and the same radius. Round *toward* the intersection, retaining
        // equality only for an endpoint exactly on the lattice.
        let (left, lower, _) = enclose_labeled_scalars(label, center.upper(), distance.lower())
            .map_err(FixtureConditionedError::Enclosure)?;
        let (right, _, upper) = enclose_labeled_scalars(label, center.lower(), distance.lower())
            .map_err(FixtureConditionedError::Enclosure)?;
        let start: i64 = shifted(whole, left.lower())?
            .checked_add(i64::from(lower == FixtureEndpointRounding::OutwardFraction))
            .ok_or(FixtureConditionedError::Invariant)?;
        let end: i64 = shifted(whole, right.upper())?
            .checked_sub(i64::from(upper == FixtureEndpointRounding::OutwardFraction))
            .ok_or(FixtureConditionedError::Invariant)?;
        let inner: Option<FixtureInterval> = if start <= end {
            Some(checked_interval(label, start, end)?)
        } else {
            None
        };
        Ok(AnchorBounds {
            distance,
            outer,
            inner,
        })
    }

    /// Build one nonempty interval without exposing unchecked endpoints.
    /// # Errors
    /// Preserve the checked interval owner's refusal without publishing a view.
    fn checked_interval(
        label: u64,
        low: i64,
        high: i64,
    ) -> Result<FixtureInterval, FixtureConditionedError> {
        FixtureInterval::new(label, low, high).map_err(|source| {
            FixtureConditionedError::Enclosure(FixtureEnclosureError::Interval { source })
        })
    }

    /// The selection fixture admits at most this many original positions.
    const MAX_POSITIONS: usize = 16;

    /// One original position's role at the common projection instant.
    /// No role establishes a tracking contributor or a physical time bound.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum FixturePositionRole {
        /// The acquisition owner verified an authenticated series with a missing
        /// peer timestamp or a conflicting leap warning. No interval can vote.
        Unmeasured,
        /// The acquisition owner proved that an original input had already
        /// expired. This position supplied no interval to the comparison.
        ExpiredAtProjection,
        /// Another position represented this declared operator.
        Sibling,
        /// The position was compared but is outside the witness, or none exists.
        ComparedOnly,
        /// The position belongs to the unique outer witness. The inward bounds
        /// may still lack a common tick.
        OuterSupporter,
    }

    /// Original view order, independent of the ordering of the witness labels.
    #[derive(Clone, Copy, Eq, PartialEq)]
    #[must_use = "inspect the roles in the original comparison order"]
    pub struct FixtureConditionedMembership {
        /// Only the initialized prefix describes the original population.
        roles: [FixturePositionRole; MAX_POSITIONS],
        /// Checked number of views before operator grouping.
        len: usize,
    }

    impl fmt::Debug for FixtureConditionedMembership {
        /// Keep the population and selection out of diagnostics.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("FixtureConditionedMembership { .. }")
        }
    }

    impl FixtureConditionedMembership {
        /// Match the final selection batch and witness to the checked unique
        /// labels of the original views. No group or interval is chosen again.
        /// # Errors
        /// Refuse an unrepresentable population or an unmatched batch or witness.
        fn from_selection(
            views: &[FixtureConditionedView<'_>],
            batch: &FixtureBatch,
            selection: &FixtureSelection,
        ) -> Result<Self, FixtureConditionedError> {
            use FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};

            let mut roles: [FixturePositionRole; MAX_POSITIONS] = [Sibling; MAX_POSITIONS];
            let active: &mut [FixturePositionRole] = roles
                .get_mut(..views.len())
                .ok_or(FixtureConditionedError::Invariant)?;
            let witness: Option<&FixtureWitness> = selection.witnessed();
            let mut compared: usize = 0;
            let mut supporters: usize = 0;
            for (role, view) in active.iter_mut().zip(views) {
                let label: NonZeroU64 = view.interval().label();
                if batch
                    .iter()
                    .any(|entry: &FixtureInterval| entry.label() == label)
                {
                    compared += 1;
                    *role = ComparedOnly;
                    if witness.is_some_and(|set: &FixtureWitness| {
                        set.supporters().any(|id: NonZeroU64| id == label)
                    }) {
                        supporters += 1;
                        *role = OuterSupporter;
                    }
                }
            }
            if compared != selection.population()
                || supporters != witness.map_or(0, |set: &FixtureWitness| set.supporters().len())
            {
                return Err(FixtureConditionedError::Invariant);
            }
            Ok(Self {
                roles,
                len: views.len(),
            })
        }

        /// Restore the original ordinals after checking the full roster.
        /// An unmeasured position cannot be a voter or an expired measurement.
        pub(crate) fn on_roster(
            self,
            order: &[usize],
            originals: &[Option<OriginalSeries>],
        ) -> Option<Self> {
            let len: usize = originals.len();
            if order.len() != self.len
                || !order.is_sorted_by(|a: &usize, b: &usize| -> bool { a < b })
            {
                return None;
            }
            let mut roles: [FixturePositionRole; MAX_POSITIONS] =
                [FixturePositionRole::ExpiredAtProjection; MAX_POSITIONS];
            let active: &mut [FixturePositionRole] = roles.get_mut(..len)?;
            for (slot, role) in originals.iter().zip(active.iter_mut()) {
                if slot.as_ref()?.is_unmeasured() {
                    *role = FixturePositionRole::Unmeasured;
                }
            }
            for (&position, &role) in order.iter().zip(self.roles()) {
                let target: &mut FixturePositionRole = active.get_mut(position)?;
                if *target == FixturePositionRole::Unmeasured {
                    return None;
                }
                *target = role;
            }
            Some(Self { roles, len })
        }
        /// Exactly one role per original position, including nonvoting siblings.
        #[must_use]
        pub fn roles(&self) -> &[FixturePositionRole] {
            &self.roles[..self.len]
        }
    }

    /// A caller's inclusive maximum aged root distance, in seconds. It applies
    /// to each original interval, independently of the fitted standard errors
    /// and any relative filter used to combine supporters. This laboratory
    /// setting supplies no physical accuracy or clock authority.
    #[derive(Clone, Copy)]
    #[must_use = "bind the limit to the original comparison"]
    pub struct FixtureRootDistanceLimit {
        /// One admitted upper bound, unchanged through the closing check.
        seconds: f64,
    }

    impl fmt::Debug for FixtureRootDistanceLimit {
        /// Omit the caller's supplied value.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("FixtureRootDistanceLimit { .. }")
        }
    }

    /// Raw input used only to construct a checked maximum.
    #[derive(Validate)]
    struct RawDistanceLimit {
        /// Strictly positive, finite, normal seconds.
        #[garde(custom(|value: &f64, (): &()| distance_rule(*value)))]
        seconds: f64,
    }

    /// Reject NaN explicitly along with infinities and unsupported magnitudes.
    /// # Errors
    /// Return only a fixed diagnostic for an invalid limit.
    fn distance_rule(seconds: f64) -> garde::Result {
        if seconds.is_finite() && seconds >= f64::MIN_POSITIVE {
            Ok(())
        } else {
            Err(garde::Error::new("invalid root distance limit"))
        }
    }

    impl FixtureRootDistanceLimit {
        /// A refresh cannot loosen or replace the original ceiling.
        pub(crate) fn same_input(self, other: Self) -> bool {
            let Self { seconds } = self;
            seconds.to_bits() == other.seconds.to_bits()
        }

        /// Declare a laboratory ceiling before evaluating any source.
        /// # Errors
        /// Refuse nonpositive, subnormal or nonfinite seconds without a default.
        pub fn new(seconds: f64) -> Result<Self, FixtureConditionedError> {
            RawDistanceLimit { seconds }
                .validate()
                .map_err(|_: garde::Report| FixtureConditionedError::InvalidDistanceLimit)?;
            Ok(Self { seconds })
        }

        /// Check the complete arithmetic enclosure before integer rounding.
        /// # Errors
        /// Refuse any position whose upper endpoint exceeds the declared maximum.
        fn check(self, distance: Interval) -> Result<(), FixtureConditionedError> {
            if distance.upper() <= self.seconds {
                Ok(())
            } else {
                Err(FixtureConditionedError::ExcessDistance)
            }
        }

        /// Apply [`compare_conditioned`] with this additional ceiling on every
        /// original position. Keep the exact same limit at the closing check.
        /// # Errors
        /// Preserve comparison failures and refuse excessive distance before
        /// choosing operator representatives. No position is removed or renewed.
        pub fn compare<'views, 'source>(
            self,
            views: &'views [FixtureConditionedView<'source>],
            at: MonotonicNs,
            quorum: ConfiguredQuorum,
        ) -> Result<FixtureConditionedAgreement<'views, 'source>, FixtureConditionedError> {
            compare_population(views, at, quorum, Some(self))
        }
    }

    /// Laboratory assumption over the whole observation window. Shared failures
    /// can affect several groups. The caller must fix the assumption in advance.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum FixtureOperatorFaultBudget {
        /// Every representative must cover the offset.
        NoFaults,
        /// At most one declared group can be wrong throughout this window.
        OneFault,
    }

    /// Relative offset hypotheses at the original projection instant. Conditional
    /// on the declared grouping, distance terms and fault assumption. This
    /// observation establishes neither a physical UTC bound nor authority to act.
    #[derive(Clone, Copy, Eq, PartialEq)]
    #[must_use = "inspect the declared fault assumption and possible offsets"]
    pub struct FixtureOperatorSupport {
        /// Assumption used for the entire comparison.
        budget: FixtureOperatorFaultBudget,
        /// All working groups, including dissenters.
        working: u8,
        /// Extreme supported ticks, or no supported tick.
        hull: Option<(i64, i64)>,
    }

    impl fmt::Debug for FixtureOperatorSupport {
        /// Omit the population, assumption and offsets.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("FixtureOperatorSupport { .. }")
        }
    }

    impl FixtureOperatorSupport {
        /// Original assumption, independent of the agreement threshold.
        #[must_use]
        pub const fn budget(&self) -> FixtureOperatorFaultBudget {
            self.budget
        }

        /// Number of representatives before considering disagreement.
        #[must_use]
        pub const fn working(&self) -> u8 {
            self.working
        }

        /// Inclusive signed Q33 hull. This keeps gaps between disconnected
        /// components. `None` means no offset met the requested depth.
        #[must_use]
        pub const fn bounds_q33(&self) -> Option<(i64, i64)> {
            self.hull
        }
    }

    /// Evidence of a completed comparison, including dissent and ambiguity.
    /// Only a unique witnessed outcome identifies a numerical agreement.
    #[must_use]
    pub struct FixtureConditionedAgreement<'views, 'source> {
        /// Complete caller-declared population before considering values.
        views: &'views [FixtureConditionedView<'source>],
        /// Saved minimum, declared working count and effective threshold.
        threshold: QuorumThreshold,
        /// Outcome over the first position of every group in catalogue order.
        selection: FixtureSelection,
        /// Original positions of the representatives and any outer supporters.
        membership: FixtureConditionedMembership,
        /// Optional extra ceiling fixed at comparison, never supplied at close.
        limit: Option<FixtureRootDistanceLimit>,
    }

    impl fmt::Debug for FixtureConditionedAgreement<'_, '_> {
        /// Omit the population, observations and numerical results.
        fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("FixtureConditionedAgreement { .. }")
        }
    }

    impl<'views, 'source> FixtureConditionedAgreement<'views, 'source> {
        /// Retain the ceiling selected before comparison for a multi-event request.
        pub(crate) const fn distance_limit(&self) -> Option<FixtureRootDistanceLimit> {
            self.limit
        }

        /// Inspect the unchanged ordered inputs, including dissenters.
        #[must_use]
        pub const fn views(&self) -> &'views [FixtureConditionedView<'source>] {
            self.views
        }

        /// Roles corresponding to the full ordered slice returned by [`Self::views`].
        /// Inspect [`Self::guaranteed_overlap_q33`] separately for inward contact.
        pub const fn membership(&self) -> FixtureConditionedMembership {
            self.membership
        }

        /// Bound every offset covered by at least W minus the assumed number
        /// of faulty groups. Use each original representative's outward interval
        /// even when there is no unique winning component. Do not select a
        /// different assumption after inspecting this result. The caller still
        /// owns closing eligibility, continuity and authority checks.
        ///
        /// Every nonempty intersection of the required size is closed and both
        /// extrema are input endpoints. Checking both endpoints per representative
        /// takes at most 512 inclusive containment tests and no tick arithmetic.
        /// # Errors
        /// Refuse a comparison without its original distance limit or declared
        /// groups, or an inconsistent working population.
        pub fn operator_support(
            &self,
            budget: FixtureOperatorFaultBudget,
        ) -> Result<FixtureOperatorSupport, FixtureConditionedError> {
            if self.limit.is_none() {
                return Err(FixtureConditionedError::InvalidDistanceLimit);
            }
            if self
                .views
                .iter()
                .any(|view: &FixtureConditionedView<'_>| view.operator.is_none())
            {
                return Err(FixtureConditionedError::Quorum(
                    QuorumError::PopulationUnknown,
                ));
            }
            let roles: &[FixturePositionRole] = self.membership.roles();
            let working: u8 = self.threshold.working();
            let representatives = self.views.iter().zip(roles).filter_map(
                |(view, role): (
                    &'views FixtureConditionedView<'source>,
                    &FixturePositionRole,
                )|
                 -> Option<&'views FixtureInterval> {
                    match role {
                        FixturePositionRole::Sibling
                        | FixturePositionRole::ExpiredAtProjection
                        | FixturePositionRole::Unmeasured => None,
                        FixturePositionRole::OuterSupporter | FixturePositionRole::ComparedOnly => {
                            Some(view.interval())
                        }
                    }
                },
            );
            if roles.len() != self.views.len()
                || working < 2
                || representatives.clone().count() != usize::from(working)
            {
                return Err(FixtureConditionedError::Invariant);
            }
            let required: usize = usize::from(working)
                - match budget {
                    FixtureOperatorFaultBudget::NoFaults => 0,
                    FixtureOperatorFaultBudget::OneFault => 1,
                };
            let mut hull: Option<(i64, i64)> = None;
            for source in representatives.clone() {
                for tick in [source.lower(), source.upper()] {
                    let depth: usize = representatives
                        .clone()
                        .filter(|interval: &&FixtureInterval| {
                            interval.lower() <= tick && tick <= interval.upper()
                        })
                        .count();
                    if depth >= required {
                        hull = Some(match hull {
                            Some((low, high)) => (low.min(tick), high.max(tick)),
                            None => (tick, tick),
                        });
                    }
                }
            }
            Ok(FixtureOperatorSupport {
                budget,
                working,
                hull,
            })
        }

        /// Check the original population's time limits after numerical work.
        /// A declared distance ceiling is rechecked from each original midpoint
        /// without reselection. Geometry remains at its evaluation instant. The
        /// caller owns the closing observation, chart continuity and authority.
        /// # Errors
        /// Refuse reversal, expired inputs, a passed horizon, failed arithmetic
        /// or excessive distance, including for dissenters and nonvoting siblings.
        pub fn check_closing_time(
            &self,
            closing: MonotonicNs,
        ) -> Result<(), FixtureConditionedError> {
            for view in self.views {
                if closing < view.fit.projected_at() {
                    return Err(FixtureConditionedError::Chronology);
                }
                view.times.check_at(closing)?;
                ProjectionWindow {
                    newest_half_ns: reference_ticks(view.fit.newest_row()),
                    horizon: view.horizon,
                    terms: view.terms(),
                }
                .check_at(closing, self.limit)?;
            }
            Ok(())
        }

        /// Read the quorum result before considering any disagreement.
        #[must_use]
        pub const fn threshold(&self) -> &QuorumThreshold {
            &self.threshold
        }

        /// Inspect the selection and any unique numerical witness.
        #[must_use]
        pub const fn selection(&self) -> &FixtureSelection {
            &self.selection
        }

        /// Return the inclusive Q33 ticks guaranteed to lie in every winning
        /// source's unrounded interval under its declared terms. Look up all
        /// original supporters by label, without reducing the winning set
        /// to a quorum or counting a dissenter. At most 16 by 16 comparisons.
        ///
        /// No unique outer witness or no provable common tick yields `None`.
        /// This can include true fractional overlap. Neither outcome establishes
        /// physical accuracy, current eligibility or authority to act.
        #[must_use]
        pub fn guaranteed_overlap_q33(&self) -> Option<(i64, i64)> {
            let witness: &FixtureWitness = self.selection.witnessed()?;
            let mut low: i64 = witness.intersection_lower();
            let mut high: i64 = witness.intersection_upper();
            for label in witness.supporters() {
                let view: &FixtureConditionedView<'_> = self
                    .views
                    .iter()
                    .find(|view| view.interval().label() == label)?;
                let inner: &FixtureInterval = view.bounds.inner.as_ref()?;
                low = low.max(inner.lower());
                high = high.min(inner.upper());
            }
            (low <= high).then_some((low, high))
        }
    }

    /// Compare all declared working groups at the same instant. With no group
    /// declarations each logical source denotes one fixture group. Otherwise the
    /// first configured position of each operator represents that group even
    /// when another would give better agreement. Preserve every original view.
    /// Association generations are local to each source. The caller owns the
    /// original order, completeness, declarations and choice of saved quorum.
    /// This pure operation cannot validate live membership or independence.
    /// # Errors
    /// Reject an unsupported count, quorum, duplicate label, mixed chart,
    /// timing or selection failure. Within capacity, a short population still
    /// requires valid views and unique labels. Never retry a subset.
    pub fn compare_conditioned<'views, 'source>(
        views: &'views [FixtureConditionedView<'source>],
        at: MonotonicNs,
        quorum: ConfiguredQuorum,
    ) -> Result<FixtureConditionedAgreement<'views, 'source>, FixtureConditionedError> {
        compare_population(views, at, quorum, None)
    }

    /// Admit the entire population before choosing any representatives.
    /// # Errors
    /// Reject invalid geometry, eligibility or group declarations without
    /// changing the original positions or weakening the requested quorum.
    fn compare_population<'views, 'source>(
        views: &'views [FixtureConditionedView<'source>],
        at: MonotonicNs,
        quorum: ConfiguredQuorum,
        limit: Option<FixtureRootDistanceLimit>,
    ) -> Result<FixtureConditionedAgreement<'views, 'source>, FixtureConditionedError> {
        if views.len() > MAX_POSITIONS {
            return Err(FixtureConditionedError::Batch(BatchError::CapacityExceeded));
        }
        let first: &FixtureConditionedView<'_> = views.first().ok_or(
            FixtureConditionedError::Quorum(QuorumError::InsufficientWorkingGroups),
        )?;
        let chart: DeclaredObservationContext = first.fit.newest_row().context();
        let mut intervals: [FixtureInterval; MAX_POSITIONS] = [*first.interval(); MAX_POSITIONS];
        for (slot, view) in intervals.iter_mut().zip(views) {
            let context: DeclaredObservationContext = view.fit.newest_row().context();
            if view.fit.projected_at() != at || !chart.shares_projection_chart(context) {
                return Err(FixtureConditionedError::Chart);
            }
            view.times.check_at(at)?;
            if let Some(limit) = limit {
                limit.check(view.bounds.distance)?;
            }
            if view.operator.is_some() != first.operator.is_some() {
                return Err(FixtureConditionedError::Quorum(
                    QuorumError::PopulationUnknown,
                ));
            }
            *slot = *view.interval();
        }
        // Validate every label before collapsing duplicates of an operator.
        let mut batch: FixtureBatch =
            FixtureBatch::new(&intervals[..views.len()]).map_err(FixtureConditionedError::Batch)?;
        if first.operator.is_some() {
            let mut groups: usize = 0;
            for (index, view) in views.iter().enumerate() {
                if !views[..index]
                    .iter()
                    .any(|prior: &FixtureConditionedView<'_>| prior.operator == view.operator)
                {
                    intervals[groups] = *view.interval();
                    groups += 1;
                }
            }
            batch =
                FixtureBatch::new(&intervals[..groups]).map_err(FixtureConditionedError::Batch)?;
        }
        // A short count is meaningful only after every remaining position
        // qualifies, including siblings that do not represent their operator.
        let working: u8 =
            u8::try_from(batch.len()).map_err(|_| FixtureConditionedError::Invariant)?;
        let threshold: QuorumThreshold = quorum
            .threshold_for_count(Some(working))
            .map_err(FixtureConditionedError::Quorum)?;
        let minimum: FixtureMinimum = FixtureMinimum::new(usize::from(quorum.value()))
            .map_err(|_| FixtureConditionedError::Invariant)?;
        let selection: FixtureSelection =
            select_fixture(&batch, minimum).map_err(FixtureConditionedError::Selection)?;
        let membership: FixtureConditionedMembership =
            FixtureConditionedMembership::from_selection(views, &batch, &selection)?;
        Ok(FixtureConditionedAgreement {
            views,
            threshold,
            selection,
            membership,
            limit,
        })
    }
}
