// SPDX-License-Identifier: GPL-2.0-only
//! Pure event protection and authenticated peer warning decisions.
//!
//! The caller supplies the full independent exchange support and its enclosing
//! protection interval. The latter includes all applicable timing margins.
//! Neither interval comes from the packet. A compatible answer confers no
//! freshness, scale, mapping, vote or permission to change a clock.

use time_domain::{
    EraWindow, LeapAtDayEnd, LeapDateScope, LeapError, LeapEventKnowledge, LeapInterpretation,
    LeapKnowledge, UtcCoordinateQ32,
};

/// One immutable ledger and the two different intervals used on a clock chart.
/// Equality includes the records, coverage rules and original protection limits.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct LeapContext<'a> {
    /// Checked release data, including its coverage and revision.
    knowledge: LeapKnowledge<'a>,
    /// Exact possible exchange, retained for peer unfolding and reporting.
    exchange: LeapInterpretation,
    /// Closed independent scope, including uncertainty around the exchange.
    protection: LeapDateScope,
    /// At least one recorded or possible event in the protection interval.
    guarded: bool,
}

impl<'a> LeapContext<'a> {
    /// Interpret both intervals on one ledger before any peer is considered.
    /// # Errors
    /// Refuse an unsupported date or protection missing any exchange tick.
    pub fn new(
        knowledge: LeapKnowledge<'a>,
        exchange: EraWindow,
        protection: LeapDateScope,
    ) -> Result<Self, LeapError> {
        let exchange: LeapInterpretation = knowledge.interpret(exchange, protection)?;
        let span: LeapInterpretation = knowledge.interpret(protection.dates(), protection)?;
        Ok(Self {
            knowledge,
            exchange,
            protection,
            guarded: span.known_transition_count() != 0
                || span.first_uncovered_month_boundary().is_some(),
        })
    }

    /// Return the original whole exchange, without widening peer date support.
    #[must_use]
    pub const fn exchange(&self) -> &LeapInterpretation {
        &self.exchange
    }

    /// Return the exact inclusive guard bounds for checking another declaration.
    #[must_use]
    pub const fn protection(&self) -> LeapDateScope {
        self.protection
    }

    /// Check even an unmeasured position. Crossing excludes the opening tick,
    /// whereas protection includes both endpoints, even at a single instant.
    /// # Errors
    /// Distinguish an exchange spanning segments from other guard contact.
    pub const fn check_segment(&self) -> Result<(), LeapRefusal> {
        if self.exchange.crosses_leap_boundary() {
            return Err(LeapRefusal::Crossing);
        }
        if self.guarded {
            return Err(LeapRefusal::Guard);
        }
        Ok(())
    }

    /// Check the first protected segment after a locally identified boundary.
    /// The original independent scope must cover the boundary through the last
    /// protected tick. No peer warning, host reading or elapsed timer is used.
    /// # Errors
    /// Reject a changed ledger, unsubstantiated boundary, touching successor
    /// or intervening known or possible event, including a skipped month.
    pub fn check_reacquisition(
        &self,
        boundary: UtcCoordinateQ32,
        next: &Self,
    ) -> Result<(), LeapError> {
        let dates: EraWindow = next.protection.dates();
        if self.knowledge != next.knowledge || dates.earliest() <= boundary {
            return Err(LeapError::UnsupportedDates);
        }
        let span: EraWindow = EraWindow::new(boundary.ticks(), dates.latest().ticks())
            .map_err(|_| LeapError::UnsupportedDates)?;
        let events: LeapInterpretation = self.knowledge.interpret(span, self.protection)?;
        // Crossing excludes the first tick. Membership includes it.
        if events.crosses_leap_boundary()
            || (events.known_transition_count() == 0
                && events.first_uncovered_month_boundary() != Some(boundary))
        {
            return Err(LeapError::UnsupportedDates);
        }
        Ok(())
    }

    /// Bind the independent transmit window to this clock's narrower exchange.
    /// # Errors
    /// Refuse dates outside the exchange or an unsupported following midnight.
    pub fn claim(&self, dates: EraWindow) -> Result<LeapClaim<'a>, LeapError> {
        let scope: LeapDateScope = LeapDateScope::new(self.exchange.dates())?;
        Ok(LeapClaim {
            context: *self,
            dates,
            day_end: self.knowledge.event_at_day_end(dates, scope)?,
        })
    }
}

/// An original transmit hypothesis with its independently determined day end.
pub struct LeapClaim<'a> {
    /// Retain the very context that determined the day and segment.
    context: LeapContext<'a>,
    /// Inclusive bounds on the possible peer transmit time.
    dates: EraWindow,
    /// Independent day-end answer, including ambiguity across days.
    day_end: LeapAtDayEnd,
}

/// Calendar reason preventing ordinary publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeapRefusal {
    /// One exchange covers times on different sides of a possible event.
    Crossing,
    /// An event is inside the original protection interval.
    Guard,
    /// A nonzero warning lacks a single independently supported day.
    AmbiguousDay,
    /// A signed warning contradicts local knowledge of the day.
    Conflict,
    /// The peer is unsynchronized or the value exceeds the two-bit field.
    InvalidIndicator,
}

impl<'a> LeapClaim<'a> {
    /// Read the original context to verify current custody.
    #[must_use]
    pub const fn context(&self) -> &LeapContext<'a> {
        &self.context
    }

    /// Read the independently bound claim dates for the actual wire check.
    #[must_use]
    pub const fn dates(&self) -> EraWindow {
        self.dates
    }

    /// Check local protection first. A signed warning refers to the final
    /// minute of its day, even when no event lies in the exchange itself.
    /// # Errors
    /// Refuse guard contact, an invalid indicator or an incompatible claim.
    pub fn assess(&self, indicator: u8) -> Result<LeapAssessment, LeapRefusal> {
        self.context.check_segment()?;
        let warning: LeapWarning = match (indicator, self.day_end) {
            (0, _) => LeapWarning::Silent,
            (1, LeapAtDayEnd::Positive) | (2, LeapAtDayEnd::Negative) => LeapWarning::Corroborated,
            (1 | 2, LeapAtDayEnd::Unknown) => LeapWarning::Uncovered,
            (1 | 2, LeapAtDayEnd::AmbiguousDay) => return Err(LeapRefusal::AmbiguousDay),
            (1 | 2, _) => return Err(LeapRefusal::Conflict),
            _ => return Err(LeapRefusal::InvalidIndicator),
        };
        Ok(LeapAssessment {
            warning,
            day_end: self.day_end,
            exchange: self.context.exchange.events(),
        })
    }
}

/// Meaning of an authenticated warning on the independently established claim day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeapWarning {
    /// No warning was issued.
    Silent,
    /// The warning agrees with the signed event at the claim day's end.
    Corroborated,
    /// Coverage is absent at the possible month-end described by the warning.
    Uncovered,
}

/// Calendar evidence for one original observation.
/// This describes the original exchange. It cannot authorize an event or a clock change.
#[must_use = "keep warning, day-end knowledge and exchange coverage distinct"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LeapAssessment {
    /// Assessment of this packet's original LI.
    warning: LeapWarning,
    /// Independent knowledge of the end of the possible transmit day.
    day_end: LeapAtDayEnd,
    /// Independent coverage across the complete exchange interval.
    exchange: LeapEventKnowledge,
}

impl LeapAssessment {
    /// Read the checked warning without interpreting silence as a calendar.
    #[must_use]
    pub const fn warning(self) -> LeapWarning {
        self.warning
    }

    /// Read the local answer for the claim day, including a possible ambiguous day.
    pub const fn day_end(self) -> LeapAtDayEnd {
        self.day_end
    }

    /// Read the original whole-span knowledge, which can differ from the day-end answer.
    #[must_use]
    pub const fn exchange(self) -> LeapEventKnowledge {
        self.exchange
    }
}

/// Exact Q32 boundaries from independent UTC calendar dates.
#[cfg(test)]
#[path = "../tests/private/leap.rs"]
mod tests;
