// SPDX-License-Identifier: GPL-2.0-only
//! Bind one local clock observation to the original guarded recovery enclosure.

use super::{ControlledEnclosedDate, ControlledFaultBudget, Instant, IntervalError, RecoveryRound};
use crate::roughtime::interval::ControlledEnclosure;
#[cfg(windows)]
use windows_platform_native::{
    ClockAdjustment, ClockCoordinates, ClockReadError, LeapPresentation, LeapPresentationError,
    read_clock_adjustment, read_clock_coordinates, read_leap_presentation,
};

#[cfg(test)]
mod test_support;

/// One raw Windows bracket and the signed recovery enclosure spanning its read.
///
/// The enclosed calendar describes the remote evidence. The local raw
/// coordinates require separate scale and clock-continuity qualification
/// before interpreting their difference from that evidence.
#[cfg(windows)]
#[must_use = "retain the raw local observation with its original signed evidence"]
pub struct RecoveryClockObservation<'a> {
    /// Calendar readback over the full enclosing monotonic capture window.
    date: ControlledEnclosedDate<'a>,
    /// Original Windows QPC/FILETIME/QPC observation from within that window.
    local: ClockCoordinates,
    /// Raw state observations before and after the coordinate read, in that order.
    state: [RecoveryClockState; 2],
}

#[cfg(windows)]
impl<'a> RecoveryClockObservation<'a> {
    /// Borrow the complete signed enclosure and its original calendar answer.
    #[must_use]
    pub const fn enclosed_date(&self) -> &ControlledEnclosedDate<'a> {
        &self.date
    }

    /// Borrow the raw Windows coordinates from inside the enclosure's evaluation window.
    #[must_use]
    pub const fn local_coordinates(&self) -> &ClockCoordinates {
        &self.local
    }

    /// Borrow the state reads before and after the coordinate read, in that order.
    ///
    /// Equality of successful observations establishes neither continuity nor UTC scale.
    #[must_use]
    pub const fn local_clock_state_reads(&self) -> &[RecoveryClockState; 2] {
        &self.state
    }
}

/// Original read results from one edge of a recovery clock capture.
///
/// The process presentation and system adjustment are two separate Windows calls.
#[cfg(windows)]
#[must_use = "retain both historical clock state query results"]
pub struct RecoveryClockState {
    /// Exact outcome of the current process's leap-second presentation query.
    presentation: Result<LeapPresentation, LeapPresentationError>,
    /// Exact outcome of the system clock adjustment query.
    adjustment: Result<ClockAdjustment, u32>,
}

#[cfg(windows)]
impl RecoveryClockState {
    /// Read both values once, in order, even if the first query fails.
    fn read() -> Self {
        let presentation: Result<LeapPresentation, LeapPresentationError> =
            read_leap_presentation();
        let adjustment: Result<ClockAdjustment, u32> = read_clock_adjustment();
        Self {
            presentation,
            adjustment,
        }
    }

    /// Return the original process presentation result.
    ///
    /// # Errors
    /// Returns the original query error or unknown reply fields.
    pub const fn leap_presentation(&self) -> Result<LeapPresentation, LeapPresentationError> {
        self.presentation
    }

    /// Return the original system adjustment result.
    ///
    /// # Errors
    /// Returns the original Win32 error, including zero.
    pub const fn adjustment(&self) -> Result<ClockAdjustment, u32> {
        self.adjustment
    }
}

/// The first refusal of the guarded recovery clock observation.
#[cfg(windows)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryClockRefusal {
    /// Original recovery evidence, authority, window or calendar check refused.
    Evidence(IntervalError),
    /// The fixed native read refused with this original cause.
    NativeRead(ClockReadError),
}

#[cfg(windows)]
impl From<IntervalError> for RecoveryClockRefusal {
    fn from(error: IntervalError) -> Self {
        Self::Evidence(error)
    }
}

impl RecoveryRound<'_> {
    /// Read one Windows coordinate bracket and its two surrounding state observations.
    ///
    /// Encloses the signed remote evidence over the entire native sampling
    /// window. The result is read-only historical evidence and grants no
    /// current trust, clock mapping, retry reset or correction authority.
    ///
    /// # Errors
    /// Preserves the first coordinate, authority, evidence, age or deadline refusal.
    /// State query errors remain in their original observations on a successful capture.
    #[cfg(windows)]
    pub fn observe_local_clock(
        &self,
    ) -> Result<RecoveryClockObservation<'_>, RecoveryClockRefusal> {
        let (date, local, state): (
            ControlledEnclosedDate<'_>,
            ClockCoordinates,
            [RecoveryClockState; 2],
        ) = self.observe_local_clock_with_state(
            Instant::now,
            RecoveryClockState::read,
            || read_clock_coordinates().map_err(RecoveryClockRefusal::NativeRead),
            || Some(Instant::now()),
        )?;
        Ok(RecoveryClockObservation { date, local, state })
    }

    /// Enclose the full sequence of state, coordinate and state reads.
    ///
    /// # Errors
    /// Refuses an expired opening before reading state, and preserves the original coordinate
    /// refusal without reading closing state. Enclosure and return checks remain mandatory.
    fn observe_local_clock_with_state<C, S, E: From<IntervalError>>(
        &self,
        mut capture_time: impl FnMut() -> Instant,
        mut state: impl FnMut() -> S,
        coordinates: impl FnOnce() -> Result<C, E>,
        close: impl FnOnce() -> Option<Instant>,
    ) -> Result<(ControlledEnclosedDate<'_>, C, [S; 2]), E> {
        let (date, (local, observations)): (ControlledEnclosedDate<'_>, (C, [S; 2])) = self
            .observe_local_clock_with(
                || {
                    let opening: Instant = capture_time();
                    if opening >= self.round.cutoff {
                        return Err(E::from(IntervalError::Expired));
                    }
                    let before: S = state();
                    let local: C = coordinates()?;
                    let after: S = state();
                    Ok(([opening, capture_time()], (local, [before, after])))
                },
                close,
            )?;
        Ok((date, local, observations))
    }

    /// Admit the local read and guard the returned enclosure against withdrawal.
    ///
    /// Release the guards during read-only sampling so either original owner
    /// can acknowledge withdrawal. Reacquire both before using the capture.
    ///
    /// # Errors
    /// Preserves the first admission, capture, enclosure or calendar refusal.
    fn observe_local_clock_with<C, E: From<IntervalError>>(
        &self,
        capture: impl FnOnce() -> Result<([Instant; 2], C), E>,
        close: impl FnOnce() -> Option<Instant>,
    ) -> Result<(ControlledEnclosedDate<'_>, C), E> {
        let budget: ControlledFaultBudget = self.enclosure_budget()?;
        drop(self.round.evaluation_guard()?);
        let captured: ([Instant; 2], C) = capture()?;
        self.round.evaluate_enclosure_with(
            &self.date.interval,
            budget,
            || Ok(captured),
            close,
            |enclosure: ControlledEnclosure<'_>, local: C| {
                Ok((
                    ControlledEnclosedDate::interpret(
                        enclosure,
                        self.date.scope,
                        self.date.calendar,
                    )?,
                    local,
                ))
            },
        )
    }
}
