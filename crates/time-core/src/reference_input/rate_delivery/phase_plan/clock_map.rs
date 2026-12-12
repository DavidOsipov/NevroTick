/*
  chronyd/chronyc - Programs for keeping computer clocks accurate.

 **********************************************************************
 * Copyright (C) Miroslav Lichvar  2014-2015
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

  =======================================================================

*/
/*
Original reference.c notice for the adaptive correction-area rule:
Copyright (C) Richard P. Curnow  1997-2003
Copyright (C) Miroslav Lichvar  2009-2018, 2020, 2022
Copyright (C) Andy Fiddaman  2024

This program is free software; you can redistribute it and/or modify
it under the terms of version 2 of the GNU General Public License as
published by the Free Software Foundation.

This program is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
General Public License for more details.

You should have received a copy of the GNU General Public License along
with this program; if not, write to the Free Software Foundation, Inc.,
51 Franklin Street, Fifth Floor, Boston, MA 02110-1301, USA.
*/
// SPDX-License-Identifier: GPL-2.0-only
//! Own checked clock declarations, the first exact span and the intersection of
//! earlier declarations. Both initial construction and post-delivery rebinding
//! validate the entire chart relationship here. Only staged values leave this
//! module. The planner retains the cursor and decides when to commit.
//!
//! Pure mathematical fixture. There is no native timing or clock authority.
//! Invalid Garde input can allocate a bounded temporary report.

use std::fmt;

use garde::Validate;
use time_domain::{ActiveAwakeDurationNs, MonotonicDurationNs, MonotonicNs};

use super::{
    AutomaticState, BaselineIssued, ControllerBasis, FixtureAffineChart, FixtureBaselineCompletion,
    FixtureBaselineError, FixtureChartFrames, FixtureFrequencyError, FixturePhaseBaseline,
    FixturePhaseError, FixturePhaseNow, FixturePhasePlanOwner,
};
use crate::regression::{BaselineMapNumbers, check_active_ratio_span};

/// Untrusted explicit coefficients for one declared no-sleep mathematical segment.
/// Constructing this input creates neither a map nor physical clock authority.
/// Raw input cannot substitute for the checked map at the proposal consumer:
///
/// ```compile_fail,E0308
/// use time_core::{FixtureControllerClockMapInput, FixturePhaseNow, FixturePhasePlanOwner};
/// fn bypass(mut owner: FixturePhasePlanOwner<'_, '_>, input: FixtureControllerClockMapInput,
///     now: FixturePhaseNow) {
///     let _ = owner.issue_baseline(input, now);
/// }
/// ```
#[derive(Clone, Copy)]
pub struct FixtureControllerClockMapInput {
    /// Independently tagged actual readings at the coefficient reference.
    pub reference: FixturePhaseNow,
    /// Inclusive monotonic end of this segment; no automatic extension exists.
    pub valid_until: MonotonicNs,
    /// Declared dA/dM; no unit ratio is assumed.
    pub active_ratio: f64,
    /// Absolute inherited uncertainty of the declared ratio.
    pub active_ratio_error: f64,
    /// Absolute source-to-actual displacement at the reference, not Cold-D.
    pub actual_phase: f64,
    /// Absolute inherited bound on the actual displacement.
    pub actual_phase_error: f64,
    /// Source-to-actual displacement gradient k in seconds per monotonic second.
    pub actual_rate: f64,
    /// Absolute inherited bound on k.
    pub actual_rate_error: f64,
}
impl fmt::Debug for FixtureControllerClockMapInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureControllerClockMapInput { .. }")
    }
}

/// Exact positive rational clock-span witness; this never supplies authority.
/// The first admitted nonzero span fixes one affine ratio for later observations.
#[derive(Clone, Copy)]
struct ControllerRatioWitness {
    /// Exact active-awake duration in the first admitted nonzero span.
    active: ActiveAwakeDurationNs,
    /// Exact positive monotonic duration in that same span.
    monotonic: MonotonicDurationNs,
}
impl ControllerRatioWitness {
    /// Compare exact ratios with checked integers, without floating division.
    /// # Errors
    /// Refuse a contradictory span or unsupported product without any mutation.
    fn admits(
        self,
        active: ActiveAwakeDurationNs,
        monotonic: MonotonicDurationNs,
    ) -> Result<(), FixtureBaselineError> {
        let left = u128::from(self.active.nanoseconds())
            .checked_mul(u128::from(monotonic.nanoseconds()))
            .ok_or(FixtureBaselineError::Map)?;
        let right = u128::from(active.nanoseconds())
            .checked_mul(u128::from(self.monotonic.nanoseconds()))
            .ok_or(FixtureBaselineError::Map)?;
        if left != right {
            return Err(FixtureBaselineError::Map);
        }
        Ok(())
    }
}

/// Original checked coefficients, retained without map or baseline authority.
#[derive(Clone, Copy, PartialEq)]
struct ClockRatio {
    /// Active-awake seconds per monotonic second.
    center: f64,
    /// Absolute inherited error strictly smaller than the positive center.
    radius: f64,
}

impl ClockRatio {
    /// Copy both coefficients of the same checked declaration.
    fn from_map(map: &FixtureControllerClockMap) -> Self {
        Self {
            center: map.numbers.ratio(),
            radius: map.numbers.ratio_error(),
        }
    }

    /// Exact endpoint as a rounded value and signed remainder. `FastTwoSum`
    /// applies because admission guarantees finite endpoints and
    /// `center > |offset|`. Preserve the order of both subtractions. At a rounded tie
    /// the remainders distinguish even a sub-ulp gap, with signed zeros equal.
    fn endpoint(self, upper: bool) -> (f64, f64) {
        let offset: f64 = if upper { self.radius } else { -self.radius };
        let rounded: f64 = self.center + offset;
        (rounded, offset - (rounded - self.center))
    }

    /// Check a tagged integer span with the existing exact numerical owner.
    /// # Errors
    /// Preserve unsupported spans and exact enclosure violations.
    fn check(
        self,
        active: ActiveAwakeDurationNs,
        monotonic: MonotonicDurationNs,
    ) -> Result<(), FixtureBaselineError> {
        check_active_ratio_span(active, monotonic, self.center, self.radius)
            .map_err(|source| FixtureBaselineError::Numeric { source })
    }
}

/// Original declarations whose intersection gives the complete common interval.
#[derive(Clone, Copy)]
struct ClockRatioBounds {
    /// Greatest lower endpoint.
    lower: ClockRatio,
    /// Least upper endpoint.
    upper: ClockRatio,
}

impl ClockRatioBounds {
    /// Start with both endpoints of one declaration.
    const fn new(ratio: ClockRatio) -> Self {
        Self {
            lower: ratio,
            upper: ratio,
        }
    }

    /// Retain the exact intersection without rounding it back into a new map.
    /// # Errors
    /// Refuse disjoint bounds before accepting a replacement.
    fn intersect(mut self, ratio: ClockRatio) -> Result<Self, FixtureBaselineError> {
        if self.lower.endpoint(false) < ratio.endpoint(false) {
            self.lower = ratio;
        }
        if self.upper.endpoint(true) > ratio.endpoint(true) {
            self.upper = ratio;
        }
        if self.lower.endpoint(false) > self.upper.endpoint(true) {
            return Err(FixtureBaselineError::Map);
        }
        Ok(self)
    }

    /// Check a first span against every remaining constraint.
    /// # Errors
    /// Preserve a numerical refusal without publishing the staged witness.
    fn check(
        self,
        span: ControllerRatioWitness,
        checked: ClockRatio,
    ) -> Result<(), FixtureBaselineError> {
        if self.lower != checked {
            self.lower.check(span.active, span.monotonic)?;
        }
        if self.upper != checked && self.upper != self.lower {
            self.upper.check(span.active, span.monotonic)?;
        }
        Ok(())
    }
}

/// Persistent clock-only relation custody; it contains no model or base authority.
#[derive(Clone, Copy)]
pub(super) struct ControllerClockRelation {
    /// Original exact clock pair, retained when a map's coefficient epoch moves.
    reference: FixturePhaseNow,
    /// Compatible exact ratio learned only from admitted nonzero spans.
    witness: Option<ControllerRatioWitness>,
    /// Clock-only horizon. Never extends a map, operation or permission deadline.
    valid_until: MonotonicNs,
    /// Closed common slope bounds at the retained clock origin.
    bounds: ClockRatioBounds,
}
impl ControllerClockRelation {
    /// Observe one terminal point under the issuing map when covered, otherwise
    /// retain only the independent relation's own remaining evidence.
    /// # Errors
    /// Reject an inconsistent covered point before the planner spends its cursor.
    pub(super) fn observe_terminal(
        self,
        issued: &FixtureControllerClockMap,
        point: FixturePhaseNow,
    ) -> Result<Self, FixtureBaselineError> {
        if point.monotonic <= issued.valid_until {
            self.observe(point, ClockRatio::from_map(issued))
        } else {
            self.observe_current(point)
        }
    }

    /// Keep only the clock bounds from a checked map, without its chart or baseline.
    fn from_map(map: &FixtureControllerClockMap) -> Self {
        Self {
            reference: map.reference,
            witness: map.witness,
            valid_until: map.valid_until,
            bounds: ClockRatioBounds::new(ClockRatio::from_map(map)),
        }
    }

    /// Stage current evidence against the retained segment, even after settlement.
    /// # Errors
    /// Refuse contradictions before publishing a reading or spending custody.
    pub(super) fn observe_current(
        self,
        now: FixturePhaseNow,
    ) -> Result<Self, FixtureBaselineError> {
        if now.monotonic > self.valid_until {
            return Ok(self);
        }
        self.observe(now, self.bounds.lower)
    }

    /// Stage a current pair when an owner already has a declared clock segment.
    /// Manual owners without a frequency map retain independent clock ordering.
    /// # Errors
    /// Keep the relevant automatic or frequency association refusal at the caller.
    pub(super) fn stage(
        relation: Option<Self>,
        now: FixturePhaseNow,
        automatic: Option<&AutomaticState>,
    ) -> Result<Option<Self>, FixturePhaseError> {
        relation
            .map(|value| value.observe_current(now))
            .transpose()
            .map_err(|_| {
                if automatic.is_some() {
                    FixturePhaseError::AutomaticClockRelation
                } else {
                    FixturePhaseError::Frequency {
                        source: FixtureFrequencyError::ClockAssociationMismatch,
                    }
                }
            })
    }

    /// Check an observation against the same fixed origin and coefficient bounds.
    /// # Errors
    /// Refuse context/order, ratio-enclosure or exact affine inconsistency.
    fn observe(
        mut self,
        now: FixturePhaseNow,
        ratio: ClockRatio,
    ) -> Result<Self, FixtureBaselineError> {
        if now.context != self.reference.context
            || now.active < self.reference.active
            || now.monotonic < self.reference.monotonic
        {
            return Err(FixtureBaselineError::Map);
        }
        let active = now
            .active
            .duration_since(self.reference.active)
            .map_err(|_| FixtureBaselineError::Map)?;
        let mono = now
            .monotonic
            .duration_since(self.reference.monotonic)
            .map_err(|_| FixtureBaselineError::Map)?;
        ratio.check(active, mono)?;
        let span: ControllerRatioWitness = ControllerRatioWitness {
            active,
            monotonic: mono,
        };
        if mono.nanoseconds() != 0 && now.monotonic <= self.valid_until {
            self.bounds.check(span, ratio)?;
        }
        if let Some(witness) = self.witness {
            ratio.check(witness.active, witness.monotonic)?;
            witness.admits(active, mono)?;
        } else if mono.nanoseconds() != 0 {
            self.witness = Some(span);
        }
        Ok(self)
    }
    /// Merge a changed chart/map declaration without losing original clock custody.
    /// # Errors
    /// Refuse a new intercept or incompatible ratio before any issuance credit.
    pub(super) fn admit_map(
        self,
        mut map: FixtureControllerClockMap,
        now: FixturePhaseNow,
    ) -> Result<(Self, FixtureControllerClockMap), FixtureBaselineError> {
        let ratio: ClockRatio = ClockRatio::from_map(&map);
        let mut current: Self = self.observe(map.reference, ratio)?;
        // A new declaration at the same origin spans part of the original
        // segment even if its first observation arrives after that segment.
        // A genuinely later origin has already supplied its own exact span.
        current.valid_until = current.valid_until.max(map.valid_until);
        if current.witness.is_some() {
            current.bounds = ClockRatioBounds::new(ratio);
        }
        current = current.observe(now, ratio)?;
        if let Some(new) = map.witness {
            if let Some(old) = current.witness {
                old.admits(new.active, new.monotonic)?;
            } else {
                ratio.check(new.active, new.monotonic)?;
                current.bounds.check(new, ratio)?;
                current.witness = Some(new);
            }
        }
        // Until motion, every admitted segment starts at this exact origin and
        // shares a positive interval with the others. One fixed affine slope
        // must satisfy them all, even when their end dates differ.
        if current.witness.is_none() {
            current.bounds = current.bounds.intersect(ratio)?;
        } else {
            current.bounds = ClockRatioBounds::new(ratio);
        }
        map.witness = current.witness;
        Ok((current, map.observe(now)?))
    }
}

/// Checked, immutable declared map; it supplies no production physical issuer.
///
/// ```compile_fail,E0616
/// use time_core::FixtureControllerClockMap;
/// fn replace(map: &mut FixtureControllerClockMap) { map.baseline = 0; }
/// ```
/// ```compile_fail,E0599
/// use time_core::FixtureControllerClockMap;
/// let _ = FixtureControllerClockMap::default();
/// ```
#[derive(Clone, Copy)]
pub struct FixtureControllerClockMap {
    /// Actual complete chart basis to which this declaration belongs.
    basis: ControllerBasis,
    /// Exact clocks at the absolute Cold coefficient epoch.
    reference: FixturePhaseNow,
    /// Explicit segment end, never extended by a query or acknowledgement.
    valid_until: MonotonicNs,
    /// Known achieved baseline identity, including signed zero.
    baseline: u64,
    /// Privately checked affine coefficients and inherited errors.
    numbers: BaselineMapNumbers,
    /// Exact ratio custody survives rebinding the coefficient epoch to an ack.
    witness: Option<ControllerRatioWitness>,
}
impl fmt::Debug for FixtureControllerClockMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixtureControllerClockMap { .. }")
    }
}

/// Mandatory whole-group map/domain admission; numeric fields already have their owner.
#[derive(Validate)]
struct RawControllerMap<'a> {
    #[garde(custom(|value: &(&FixtureAffineChart, &FixtureControllerClockMap), (): &()| {
        controller_map_rule(value.0, value.1).map_err(|_| garde::Error::new("invalid controller clock map"))
    }))]
    /// Actual immutable chart/map group; optional caller validation cannot bypass it.
    value: (&'a FixtureAffineChart, &'a FixtureControllerClockMap),
}
/// Validate the whole immutable map at its real owner boundary.
/// # Errors
/// Refuse unsupported domain or a substituted chart without any effect.
pub(super) fn controller_map_rule(
    chart: &FixtureAffineChart,
    map: &FixtureControllerClockMap,
) -> Result<(), FixtureBaselineError> {
    if !map.basis.matches(chart)
        || map.reference.monotonic < chart.domain().start()
        || map.valid_until > chart.domain().end()
        || map.valid_until <= map.reference.monotonic
    {
        return Err(FixtureBaselineError::Map);
    }
    Ok(())
}
impl FixtureControllerClockMap {
    /// Admit explicit coefficients; current issue/receipt guards still recheck context.
    /// # Errors
    /// Refuse numeric support, domain or mandatory-validation disagreement.
    pub fn new(
        chart: &FixtureAffineChart,
        baseline: FixturePhaseBaseline,
        input: FixtureControllerClockMapInput,
    ) -> Result<Self, FixtureBaselineError> {
        let numbers = BaselineMapNumbers::new(
            input.active_ratio,
            input.active_ratio_error,
            input.actual_phase,
            input.actual_phase_error,
            input.actual_rate,
            input.actual_rate_error,
        )
        .map_err(|source| FixtureBaselineError::Numeric { source })?;
        Self {
            basis: ControllerBasis::from_chart(chart),
            reference: input.reference,
            valid_until: input.valid_until,
            baseline: baseline.rate.to_bits(),
            numbers,
            witness: None,
        }
        .checked(chart)
    }

    /// Check the complete map against the chart that will actually consume it.
    /// # Errors
    /// Preserve the basis or interval refusal, including after a known delivery.
    /// A disagreement with the derived validator cannot release a map.
    fn checked(self, chart: &FixtureAffineChart) -> Result<Self, FixtureBaselineError> {
        let raw: RawControllerMap<'_> = RawControllerMap {
            value: (chart, &self),
        };
        let validated = raw.validate();
        controller_map_rule(chart, &self)?;
        validated.map_err(|_| FixtureBaselineError::Phase {
            source: FixturePhaseError::ValidationInvariant,
        })?;
        Ok(self)
    }

    /// Inclusive end of this map's own authority, independent of longer evidence.
    #[must_use]
    pub(super) const fn valid_until(&self) -> MonotonicNs {
        self.valid_until
    }

    /// Borrow the original checked coefficients without exposing write access.
    #[must_use]
    pub(super) const fn numbers(&self) -> &BaselineMapNumbers {
        &self.numbers
    }

    /// Supply immutable source labels to the original-source prediction check.
    #[must_use]
    pub(super) const fn frames(&self) -> FixtureChartFrames {
        self.basis.frames
    }

    /// Declared ratio; this is a mathematical assertion, not native calibration.
    #[must_use]
    pub const fn active_ratio(&self) -> f64 {
        self.numbers.ratio()
    }
    /// Absolute source-to-actual displacement at the retained reference epoch.
    #[must_use]
    pub const fn actual_phase(&self) -> f64 {
        self.numbers.phase()
    }
    /// Absolute source-to-actual gradient at the retained reference epoch.
    #[must_use]
    pub const fn actual_rate(&self) -> f64 {
        self.numbers.rate()
    }
    /// Epoch of the actual displacement coefficients in the admitted segment.
    #[must_use]
    pub const fn reference(&self) -> FixturePhaseNow {
        self.reference
    }
    /// Recheck both supplied readings against the declared affine segment.
    /// # Errors
    /// Refuse context, expiry, regression or non-unit clock inconsistency.
    pub(super) fn at(self, now: FixturePhaseNow) -> Result<(), FixtureBaselineError> {
        self.observe(now).map(|_| ())
    }
    /// Admit one exact observation and retain one compatible fixed affine ratio.
    /// # Errors
    /// Refuse current context/domain/order, coefficient enclosure or joint ratio.
    pub(super) fn observe(mut self, now: FixturePhaseNow) -> Result<Self, FixtureBaselineError> {
        if now.context != self.reference.context
            || now.monotonic < self.reference.monotonic
            || now.monotonic > self.valid_until
            || now.active < self.reference.active
        {
            return Err(FixtureBaselineError::Map);
        }
        let active = now
            .active
            .duration_since(self.reference.active)
            .map_err(|_| FixtureBaselineError::Map)?;
        let monotonic = now
            .monotonic
            .duration_since(self.reference.monotonic)
            .map_err(|_| FixtureBaselineError::Map)?;
        check_active_ratio_span(
            active,
            monotonic,
            self.numbers.ratio(),
            self.numbers.ratio_error(),
        )
        .map_err(|source| FixtureBaselineError::Numeric { source })?;
        if monotonic.nanoseconds() == 0 {
            if active.nanoseconds() != 0 {
                return Err(FixtureBaselineError::Map);
            }
        } else if let Some(witness) = self.witness {
            witness.admits(active, monotonic)?;
        } else {
            self.witness = Some(ControllerRatioWitness { active, monotonic });
        }
        Ok(self)
    }
}

impl FixturePhasePlanOwner<'_, '_> {
    /// Prepare complete declared-map custody without changing current observations.
    /// # Errors
    /// Refuse basis, baseline, expiry or affine clock-relation inconsistency.
    pub(super) fn prepare_controller_map(
        &self,
        map: FixtureControllerClockMap,
        now: FixturePhaseNow,
    ) -> Result<(ControllerClockRelation, FixtureControllerClockMap), FixtureBaselineError> {
        if !map.basis.matches(self.chart())
            || map.baseline != self.baseline.rate.to_bits()
            || now.monotonic >= map.valid_until
            // An origin after the previous reading need not extend its segment
            // backwards, but neither clock may run backwards across the gap.
            || (map.reference.monotonic > self.last_now.monotonic
                && map.reference.active < self.last_now.active)
        {
            return Err(FixtureBaselineError::Map);
        }
        let relation: ControllerClockRelation = self
            .clock_relation
            .unwrap_or_else(|| ControllerClockRelation::from_map(&map));
        // Stage the declaration before testing any covered prior reading.
        // Otherwise a reading beyond the old end could establish a witness
        // against only the replacement, bypassing the overlap at its origin.
        let (relation, map): (ControllerClockRelation, FixtureControllerClockMap) =
            relation.admit_map(map, now)?;
        if self.last_now.monotonic >= map.reference.monotonic
            && self.last_now.monotonic <= map.valid_until
        {
            relation.observe_current(self.last_now)?;
        }
        Ok((relation, map))
    }
}

/// Rebind absolute Cold to the post-settlement basis without charging it twice.
/// # Errors
/// Preserve elapsed-time/numeric refusal after cursor consumption; no map extension.
pub(super) fn rebound_baseline_map(
    issued: &BaselineIssued,
    receipt: FixtureBaselineCompletion,
    replacement: &FixtureAffineChart,
    relation: Option<ControllerClockRelation>,
) -> Result<FixtureControllerClockMap, FixtureBaselineError> {
    let observed = issued.map.observe(FixturePhaseNow::new(
        receipt.delivery.context,
        receipt.delivery.span.active.1,
        receipt.delivery.span.effective.1,
    ))?;
    // A boundary acknowledgement is inside the effect's inclusive domain but
    // leaves no positive future segment for a newly rebound checked map.
    if receipt.delivery.span.effective.1 >= issued.map.valid_until {
        return Err(FixtureBaselineError::Map);
    }
    let elapsed = receipt
        .delivery
        .span
        .effective
        .1
        .duration_since(issued.map.reference.monotonic)
        .map_err(|_| FixtureBaselineError::Map)?;
    let numbers = issued
        .map
        .numbers
        .advance(issued.old_baseline.rate, receipt.achieved.rate, elapsed)
        .map_err(|source| FixtureBaselineError::Numeric { source })?;
    FixtureControllerClockMap {
        basis: ControllerBasis::from_chart(replacement),
        reference: FixturePhaseNow::new(
            receipt.delivery.context,
            receipt.delivery.span.active.1,
            receipt.delivery.span.effective.1,
        ),
        valid_until: issued.map.valid_until,
        baseline: receipt.achieved.rate.to_bits(),
        numbers,
        // Publication may supply the first nonzero span after a point receipt.
        witness: relation
            .and_then(|value| value.witness)
            .or(observed.witness),
    }
    .checked(replacement)
}

/// Access controlled operands for the existing private tests only. No test
/// constructor or mutation path is available to the normal planner.
#[cfg(test)]
impl FixtureControllerClockMap {
    /// Run the actual derived callback independently of the direct rule.
    pub(super) fn validates_for_test(&self, chart: &FixtureAffineChart) -> bool {
        RawControllerMap {
            value: (chart, self),
        }
        .validate()
        .is_ok()
    }

    /// Borrow only geometry on a copied specimen to isolate one invalid relation.
    pub(super) fn geometry_for_test(
        &mut self,
    ) -> (&mut ControllerBasis, &mut FixturePhaseNow, &mut MonotonicNs) {
        (&mut self.basis, &mut self.reference, &mut self.valid_until)
    }
}

#[cfg(test)]
impl ControllerClockRelation {
    /// Exercise the actual integer comparator with the caller's full-width spans.
    /// # Errors
    /// Return the exact ratio mismatch or arithmetic refusal.
    pub(super) fn compare_for_test(
        first: (ActiveAwakeDurationNs, MonotonicDurationNs),
        next: (ActiveAwakeDurationNs, MonotonicDurationNs),
    ) -> Result<(), FixtureBaselineError> {
        ControllerRatioWitness {
            active: first.0,
            monotonic: first.1,
        }
        .admits(next.0, next.1)
    }

    /// Inspect a real map's initial relation without inventing a span.
    pub(super) fn from_map_for_test(map: &FixtureControllerClockMap) -> Self {
        Self::from_map(map)
    }

    /// Read the exact original pair, even if the issuing map has been replaced.
    pub(super) const fn origin_for_test(&self) -> FixturePhaseNow {
        self.reference
    }

    /// Inspect retained evidence without replacing it or reading another clock.
    pub(super) fn witness_for_test(&self) -> Option<(ActiveAwakeDurationNs, MonotonicDurationNs)> {
        self.witness.map(|span| (span.active, span.monotonic))
    }
}
