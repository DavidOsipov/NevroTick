// SPDX-License-Identifier: GPL-2.0-only
//! OD-23 static quorum settings and arithmetic, without current vote authority.
//!
//! A receiving owner must establish one frozen count of current, fresh,
//! admissible, authenticated ordinary NTS operator groups before disagreement
//! filtering. This module cannot establish that evidence or make a saved setting
//! current. Apply and actual consumers must recheck their original source,
//! policy and evidence revisions and the current group population.

use std::fmt;

/// Maximum saved setting under the current sixteen-source bound.
const MAX_CONFIGURED: u8 = 15;
/// Maximum accepted group count under the current source bound.
const MAX_WORKING: u8 = 16;
/// OD-23 default, independent of current availability.
const DEFAULT_CONFIGURED: u8 = 3;

/// Fixed, input-free reason a static quorum decision cannot be made.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuorumError {
    /// The saved integer setting was outside 1..=15.
    ConfiguredOutOfRange,
    /// The working group count is unknown, stale or still being checked.
    PopulationUnknown,
    /// The asserted group count exceeds the current sixteen-source bound.
    PopulationOutOfRange,
    /// The `W >= 2` and `q <= W` requirements are not both met.
    InsufficientWorkingGroups,
}

impl fmt::Display for QuorumError {
    /// Format one bounded typed cause without retaining the rejected input.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "quorum policy: {self:?}")
    }
}

impl std::error::Error for QuorumError {}

/// Saved minimum `q` for agreeing groups, independent of the working majority.
///
/// Only integer values 1..=15 can be constructed. Parsing an Advanced-setting
/// draft and recording an acknowledged saved policy belong to other owners.
/// In particular, losing working sources never rewrites this value.
///
/// A caller can use the checked constructor and inspect the retained setting:
///
/// ```
/// use time_core::ConfiguredQuorum;
/// let configured: ConfiguredQuorum = ConfiguredQuorum::new(3)?;
/// assert_eq!(configured.value(), 3);
/// # Ok::<(), time_core::QuorumError>(())
/// ```
///
/// The checked field cannot be supplied by an external caller:
///
/// ```compile_fail,E0451
/// use time_core::ConfiguredQuorum;
/// let _ = ConfiguredQuorum { value: 3 };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConfiguredQuorum {
    /// Checked setting independent of available source count.
    value: u8,
}

/// Admit the saved minimum independently of any current population.
#[derive(garde::Validate)]
struct QuorumCandidate {
    /// OD-23 limits the configured minimum even when all sixteen sources work.
    #[garde(range(min = 1, max = MAX_CONFIGURED))]
    value: u8,
}

/// Static numeric threshold for a caller-asserted, frozen working population.
///
/// This is not an accepted vote or source decision. It establishes no operator
/// identity, common witness, freshness, measurement or clock effect. The caller
/// must check those facts and current revisions at the actual consumer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QuorumThreshold {
    /// Original configured value used for the calculation.
    configured: u8,
    /// Asserted working count before disagreement filtering.
    working: u8,
    /// Required number of distinct agreeing witnesses.
    required: u8,
}

impl Default for ConfiguredQuorum {
    /// Construct the accepted default without observing availability.
    fn default() -> Self {
        Self {
            value: DEFAULT_CONFIGURED,
        }
    }
}

impl ConfiguredQuorum {
    /// Construct a checked quorum setting value without inspecting source state
    /// or recording policy.
    ///
    /// # Errors
    /// Rejects zero or an integer above fifteen. Fractional, negative and
    /// nonfinite drafts must be rejected before they reach this typed boundary.
    pub fn new(value: u8) -> Result<Self, QuorumError> {
        let candidate: QuorumCandidate = QuorumCandidate { value };
        garde::Validate::validate(&candidate).map_err(|_| QuorumError::ConfiguredOutOfRange)?;
        Ok(Self {
            value: candidate.value,
        })
    }

    /// Calculate a threshold from one caller-asserted working group count.
    ///
    /// `None` represents unknown, stale or still-checking availability. The
    /// caller must freeze and qualify `W` before disagreement filtering; this
    /// pure calculation cannot decide which operator groups are eligible. It
    /// never clamps or changes the saved setting.
    ///
    /// # Errors
    /// Refuses unknown `W`, a count above sixteen, `W < 2` or `q > W`.
    pub fn threshold_for_count(self, working: Option<u8>) -> Result<QuorumThreshold, QuorumError> {
        let count: u8 = working.ok_or(QuorumError::PopulationUnknown)?;
        if count > MAX_WORKING {
            return Err(QuorumError::PopulationOutOfRange);
        }
        if count < 2 || self.value > count {
            return Err(QuorumError::InsufficientWorkingGroups);
        }
        let strict_majority: u8 = count / 2 + 1;
        let required: u8 = self.value.max(strict_majority);
        Ok(QuorumThreshold {
            configured: self.value,
            working: count,
            required,
        })
    }

    /// Read the unchanged saved value without manufacturing current authority.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.value
    }
}

impl QuorumThreshold {
    /// Return the original configured value used in this arithmetic result.
    #[must_use]
    pub const fn configured(self) -> u8 {
        self.configured
    }

    /// Return the caller-asserted population before disagreement filtering.
    #[must_use]
    pub const fn working(self) -> u8 {
        self.working
    }

    /// Return the minimum number of distinct agreeing witnesses needed.
    #[must_use]
    pub const fn required(self) -> u8 {
        self.required
    }
}

#[cfg(test)]
#[path = "../tests/private/quorum_policy.rs"]
mod tests;
