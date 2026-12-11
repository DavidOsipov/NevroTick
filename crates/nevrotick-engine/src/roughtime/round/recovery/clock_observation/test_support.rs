// SPDX-License-Identifier: GPL-2.0-only
//! Script local reads around the real signed recovery enclosure.

use super::{ControlledEnclosedDate, Instant, IntervalError, RecoveryRound};

impl RecoveryRound<'_> {
    /// Exercise the original sampling and guarded return with supplied read observations.
    ///
    /// # Errors
    /// Returns the same original authority, read, enclosure or calendar refusal.
    pub(in crate::roughtime::round::recovery) fn observe_local_clock_for_test<C, S, E>(
        &self,
        capture_time: impl FnMut() -> Instant,
        state: impl FnMut() -> S,
        coordinates: impl FnOnce() -> Result<C, E>,
        close: impl FnOnce() -> Option<Instant>,
    ) -> Result<(ControlledEnclosedDate<'_>, C, [S; 2]), E>
    where
        E: From<IntervalError>,
    {
        self.observe_local_clock_with_state(capture_time, state, coordinates, close)
    }
}
