// SPDX-License-Identifier: GPL-2.0-only
//! Compare adjacent raw captures from one awake broker revision.

#![cfg(any(windows, test))]
#![forbid(unsafe_code)]

use std::num::NonZeroU64;

use super::SampledClockTransition;

#[cfg(windows)]
use windows_platform_native::{
    ActiveAwakeTicks100ns, ClockAdjustment, ClockCoordinates, ClockReadError, LeapPresentation,
    LeapPresentationError, read_active_awake_ticks, read_clock_adjustment, read_clock_coordinates,
    read_leap_presentation,
};

/// One completed broker sample with separately observed Windows clock state.
#[cfg(windows)]
#[must_use = "retain the checked coordinates, adjustment, presentation and active-awake observation"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BrokerClockSample {
    /// Original QPC bracket around the precise wall-clock read.
    coordinates: ClockCoordinates,
    /// One adjustment read immediately after that bracket.
    adjustment: ClockAdjustment,
    /// This broker process's separately queried presentation after adjustment.
    leap_presentation: Result<LeapPresentation, LeapPresentationError>,
    /// Original unbiased interrupt-time reading after the presentation query.
    active_awake: ActiveAwakeTicks100ns,
}

#[cfg(windows)]
impl BrokerClockSample {
    /// Read coordinates, adjustment, process leap presentation and active-awake time in order.
    ///
    /// The separate reads confer no mapping, continuity or clock authority.
    ///
    /// # Errors
    /// Return the first coordinate or adjustment refusal. Retain the presentation
    /// query result within the sample so the reader can compare it with prior evidence.
    pub(crate) fn read() -> Result<Self, BrokerClockSampleError> {
        Self::read_with(
            read_clock_coordinates,
            read_clock_adjustment,
            read_leap_presentation,
            read_active_awake_ticks,
        )
    }

    /// Complete the original clock reads, retaining presentation and active-awake observations.
    ///
    /// # Errors
    /// Stop at the first coordinate or adjustment failure before either later read.
    fn read_with(
        coordinates: impl FnOnce() -> Result<ClockCoordinates, ClockReadError>,
        adjustment: impl FnOnce() -> Result<ClockAdjustment, u32>,
        leap_presentation: impl FnOnce() -> Result<LeapPresentation, LeapPresentationError>,
        active_awake: impl FnOnce() -> ActiveAwakeTicks100ns,
    ) -> Result<Self, BrokerClockSampleError> {
        let coordinates: ClockCoordinates =
            coordinates().map_err(BrokerClockSampleError::Coordinates)?;
        let adjustment: ClockAdjustment =
            adjustment().map_err(BrokerClockSampleError::Adjustment)?;
        let leap_presentation: Result<LeapPresentation, LeapPresentationError> =
            leap_presentation();
        let active_awake: ActiveAwakeTicks100ns = active_awake();
        Ok(Self {
            coordinates,
            adjustment,
            leap_presentation,
            active_awake,
        })
    }

    /// Use the actual coordinate getter and a controlled adjustment result in tests.
    ///
    /// # Errors
    /// Preserve the real coordinate failure or the scripted adjustment refusal.
    #[cfg(test)]
    pub(crate) fn read_with_adjustment(
        adjustment: impl FnOnce() -> Result<ClockAdjustment, u32>,
    ) -> Result<Self, BrokerClockSampleError> {
        Self::read_with(
            read_clock_coordinates,
            adjustment,
            read_leap_presentation,
            read_active_awake_ticks,
        )
    }

    /// Use actual clock coordinates and adjustment with a controlled presentation refusal.
    ///
    /// # Errors
    /// Preserve the original coordinate or adjustment failure.
    #[cfg(test)]
    pub(crate) fn read_with_presentation_failure(
        failure: LeapPresentationError,
    ) -> Result<Self, BrokerClockSampleError> {
        Self::read_with(
            read_clock_coordinates,
            read_clock_adjustment,
            || Err(failure),
            read_active_awake_ticks,
        )
    }

    /// Return the original checked bracket without further clock reads.
    #[must_use]
    pub const fn coordinates(&self) -> &ClockCoordinates {
        &self.coordinates
    }

    /// Return the raw adjustment state observed after the bracket.
    #[must_use]
    pub const fn adjustment(&self) -> &ClockAdjustment {
        &self.adjustment
    }

    /// Return this process's original presentation observation, including an exact refusal.
    /// The result describes one historical query after the clock reads.
    ///
    /// # Errors
    /// Returns the original presentation query refusal, when recorded.
    pub const fn leap_presentation(&self) -> Result<LeapPresentation, LeapPresentationError> {
        self.leap_presentation
    }

    /// Return the retained active-awake coordinate without another native read.
    pub const fn active_awake(&self) -> ActiveAwakeTicks100ns {
        self.active_awake
    }
}

/// First stage that prevented a complete raw broker sample.
#[cfg(windows)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BrokerClockSampleError {
    /// The checked coordinate getter refused its own operation.
    Coordinates(ClockReadError),
    /// The adjustment getter failed with this original Win32 code, including zero.
    Adjustment(u32),
}

/// An observed conflict between two serialized broker clock captures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SampledClockDiscontinuity {
    /// The second capture reports a different QPC frequency.
    FrequencyChanged,
    /// The second capture's first QPC tick precedes the first capture's last tick.
    QpcReversed,
    /// The second capture reports a smaller raw FILETIME value.
    FiletimeReversed,
    /// At least one raw adjustment word or the reported mode differs.
    AdjustmentChanged,
    /// The two successful process presentation observations report different modes.
    LeapPresentationChanged,
    /// The later unbiased interrupt-time reading is strictly smaller.
    ActiveAwakeReversed,
}

/// A raw signed QPC reading in counter ticks, with no implied elapsed time.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct QpcTick(
    /// Signed coordinate in the original native counter units.
    i64,
);

/// A raw Windows wall coordinate in FILETIME 100-nanosecond units.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct FiletimeTicks100ns(
    /// Unsigned coordinate in the original native wall-clock units.
    u64,
);

/// Portable test observation in the exact native active-awake counter units.
/// All `u64` values are representable; this establishes no native provenance.
#[cfg(all(test, not(windows)))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ActiveAwakeTicks100ns(
    /// Unsigned coordinate in the original native active-awake units.
    u64,
);

#[cfg(all(test, not(windows)))]
impl ActiveAwakeTicks100ns {
    /// Tag a supplied test reading without changing its units or claiming continuity.
    const fn new(ticks: u64) -> Self {
        Self(ticks)
    }

    /// Read the original test coordinate without arithmetic or effects.
    const fn ticks_100ns(self) -> u64 {
        self.0
    }
}

/// The raw components needed to compare two completed observations.
#[cfg_attr(test, derive(Clone, Copy))]
struct ClockSample<Adjustment, Presentation> {
    /// Positive QPC frequency in ticks per second.
    frequency_hz: NonZeroU64,
    /// Signed QPC tick observed before FILETIME.
    qpc_before: QpcTick,
    /// Signed QPC tick observed after FILETIME, at least `qpc_before`.
    qpc_after: QpcTick,
    /// Raw wall coordinate in 100-nanosecond units.
    filetime_100ns: FiletimeTicks100ns,
    /// Original complete adjustment state observed after this bracket.
    adjustment: Adjustment,
    /// Known process mode for comparison; the original query result stays in the raw sample.
    presentation: Option<Presentation>,
    /// Raw unbiased interrupt-time coordinate in 100-nanosecond units.
    active_awake_100ns: ActiveAwakeTicks100ns,
}

#[cfg(windows)]
impl ClockSample<ClockAdjustment, LeapPresentation> {
    /// Project the checked coordinates, adjustment, presentation and active-awake counter.
    /// The immutable native sample retains the original presentation query error.
    fn from_native(sample: &BrokerClockSample) -> Self {
        let coordinates: &ClockCoordinates = sample.coordinates();
        Self {
            frequency_hz: coordinates.frequency_hz(),
            qpc_before: QpcTick(coordinates.qpc_before()),
            qpc_after: QpcTick(coordinates.qpc_after()),
            filetime_100ns: FiletimeTicks100ns(coordinates.filetime_100ns()),
            adjustment: *sample.adjustment(),
            presentation: sample.leap_presentation().ok(),
            active_awake_100ns: sample.active_awake(),
        }
    }
}

/// Compare two same-domain raw active-awake readings in their original units.
/// Ordering does not itself establish continuity or mapping authority.
fn active_awake_precedes(
    candidate: ActiveAwakeTicks100ns,
    previous: ActiveAwakeTicks100ns,
) -> bool {
    candidate.ticks_100ns() < previous.ticks_100ns()
}

/// Compare completed native observations in the order the broker read them.
/// The owner supplies adjacent synchronous captures from the same thread and
/// awake revision. Results identify withdrawal evidence and confer no UTC mapping.
#[cfg(windows)]
#[must_use]
pub(super) fn compare_native(
    previous: &BrokerClockSample,
    candidate: &BrokerClockSample,
) -> Option<SampledClockTransition> {
    compare_for_sampling(
        &ClockSample::from_native(previous),
        &ClockSample::from_native(candidate),
    )
}

/// Preserve contradiction precedence and distinguish loss of a known observation.
fn compare_for_sampling<Adjustment: Eq, Presentation: Eq>(
    previous: &ClockSample<Adjustment, Presentation>,
    candidate: &ClockSample<Adjustment, Presentation>,
) -> Option<SampledClockTransition> {
    if let Some(reason) = compare(previous, candidate) {
        return Some(SampledClockTransition::Discontinuity(reason));
    }
    (previous.presentation.is_some() && candidate.presentation.is_none())
        .then_some(SampledClockTransition::PresentationGap)
}

/// Return the first conflict in frequency, counter order, wall order, adjustment,
/// observed leap presentation and active-awake order. Equal endpoints, wall and
/// active-awake readings satisfy their ordering checks. Raw adjustment comparison
/// uses exact equality. Presentation
/// comparison requires two successful observations, leaving a refused query's
/// original error in the raw sample. No result establishes a UTC mapping.
fn compare<Adjustment: Eq, Presentation: Eq>(
    previous: &ClockSample<Adjustment, Presentation>,
    candidate: &ClockSample<Adjustment, Presentation>,
) -> Option<SampledClockDiscontinuity> {
    if candidate.frequency_hz != previous.frequency_hz {
        return Some(SampledClockDiscontinuity::FrequencyChanged);
    }
    if candidate.qpc_before < previous.qpc_after {
        return Some(SampledClockDiscontinuity::QpcReversed);
    }
    if candidate.filetime_100ns < previous.filetime_100ns {
        return Some(SampledClockDiscontinuity::FiletimeReversed);
    }
    if candidate.adjustment != previous.adjustment {
        return Some(SampledClockDiscontinuity::AdjustmentChanged);
    }
    if previous
        .presentation
        .as_ref()
        .zip(candidate.presentation.as_ref())
        .is_some_and(|(before, after): (&Presentation, &Presentation)| before != after)
    {
        return Some(SampledClockDiscontinuity::LeapPresentationChanged);
    }
    if active_awake_precedes(candidate.active_awake_100ns, previous.active_awake_100ns) {
        return Some(SampledClockDiscontinuity::ActiveAwakeReversed);
    }
    None
}

#[cfg(test)]
#[path = "broker_clock_continuity_tests.rs"]
mod tests;
