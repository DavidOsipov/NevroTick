// SPDX-License-Identifier: GPL-2.0-only
/*
  chronyd/chronyc - Programs for keeping computer clocks accurate.

 **********************************************************************
 * Copyright (C) Richard P. Curnow  1997-2003
 * Copyright (C) Miroslav Lichvar  2011-2014, 2016-2018, 2021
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
//! lines 270–329 and 556–598. See the additive ledger and ../../PROVENANCE.md.
//! A single 64-row bound covers the decision prefix and current population.
//! Refusal preserves committed state. No ambient clock, physical calibration,
//! source authentication, correction authority, persistence or I/O is implied.

use std::{fmt, ptr};

use super::{
    ConditionedPhaseSeconds, ConditionedPhaseStandardError, ConditionedRateRatio,
    ConditionedRateStandardError, ConditionedSelection, ConditionedSelectionError,
    ConditionedSelectionStop, ConditionedWeightedSecondsSquared, MAX_ROWS, check_minimum,
};
use crate::{
    ConditionedBatchOutcome, ConditionedWindowError, DeclaredObservationContext,
    ExactObservationRow, PreparedConditionedBatch, conditioned_window::reference_ticks,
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
    /// Standard error of the fitted correction.
    phase_error: ConditionedPhaseStandardError,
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
            phase_error,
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
            phase_error,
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
        self.phase_error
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
/// let context: DeclaredObservationContext = DeclaredObservationContext::new(one, one, one, one, one);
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
    /// The five immutable declarations used for every numerical admission.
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

/// Observe inactive slots on the committed owner after actual suffix selection.
#[cfg(test)]
#[path = "../../tests/private/conditioned_history.rs"]
mod tests;
