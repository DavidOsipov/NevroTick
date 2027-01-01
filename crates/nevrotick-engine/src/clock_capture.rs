// SPDX-License-Identifier: GPL-2.0-only
//! Local application captures at the original datagram adapter boundaries.

#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
use std::num::NonZeroU64;
#[cfg(windows)]
use std::time::Instant;
#[cfg(any(windows, test))]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use windows_platform_native::{ClockCoordinates, ClockReadError, read_clock_coordinates};

use crate::SoftwareClock;

/// The native clock-read outcome retained at an original adapter boundary.
///
/// Recorded coordinates identify the original local QPC and FILETIME reading.
/// They convey no clock continuity, UTC accuracy, or eligibility.
#[cfg(windows)]
#[must_use = "preserve the original native read disposition"]
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum NativeClockObservation {
    /// The exact raw read also supplied this point's software wall value.
    Recorded(ClockCoordinates),
    /// The original clock adapter refused; transport used its fallback wall read.
    ReadRefused(ClockReadError),
    /// The exact raw read was retained but cannot supply a checked software wall value.
    UnrepresentableWall(ClockCoordinates),
}

/// Why the original native capture triplet cannot supply an ordered QPC span.
#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProtectedNativeCaptureRefusal {
    /// The adapter did not attempt a native read at one of the original points.
    #[cfg(windows)]
    Absent,
    /// An original native read refused with this typed cause.
    #[cfg(windows)]
    ReadRefused(ClockReadError),
    /// An original raw wall reading had no checked software representation.
    #[cfg(windows)]
    UnrepresentableWall,
    /// The original captures report different QPC frequencies.
    FrequencyChanged,
    /// One bracket is reversed or two successive brackets overlap.
    CaptureOrder,
}

/// A contradiction between two original native clock observations or capture spans.
#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProtectedNativePairRefusal {
    /// The two spans have different original QPC frequencies.
    FrequencyChanged,
    /// The earlier observation's QPC bracket ends after the later one starts.
    CaptureOrder,
    /// The later observation's raw `FILETIME` is lower than the earlier one.
    FiletimeReversed,
}

/// Why the original packet span does not fit the job's clock brackets.
#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProtectedNativeJobCaptureRefusal {
    /// The two job brackets and the packet span do not share one QPC frequency.
    FrequencyChanged,
    /// The first packet bracket begins before the opening job bracket ends.
    BeforeOpening,
    /// The last packet bracket ends after the closing job bracket begins.
    AfterClosing,
    /// The packet's first raw `FILETIME` is lower than the opening job reading.
    FiletimeBeforeOpening,
    /// The packet's last raw `FILETIME` is higher than the closing job reading.
    FiletimeAfterClosing,
}

/// The original three application brackets from a protected receipt.
///
/// Each bracket is ordered and the three share one reported QPC frequency.
/// Success makes the original application span available for comparison to a
/// mapping's validity. Physical placement, continuity and eligibility need
/// separate evidence.
#[cfg(all(feature = "ke-association-prototype", windows))]
#[must_use = "retain the original checked application capture span"]
pub struct ProtectedNativeCaptureSpan {
    /// Pre-send, send-return and selected receive-return readings, in order.
    captures: [ClockCoordinates; 3],
}

#[cfg(all(feature = "ke-association-prototype", windows))]
impl ProtectedNativeCaptureSpan {
    /// Check the original receipt's native read dispositions in capture order.
    ///
    /// # Errors
    /// Preserve the first absent, failed or unrepresentable read, then refuse
    /// incompatible frequencies or unordered brackets. No clock is read here.
    pub(crate) fn from_observations(
        [pre_send, send_return, receive_return]: [Option<NativeClockObservation>; 3],
    ) -> Result<Self, ProtectedNativeCaptureRefusal> {
        let captures: [ClockCoordinates; 3] = [
            recorded_coordinates(pre_send)?,
            recorded_coordinates(send_return)?,
            recorded_coordinates(receive_return)?,
        ];
        check_qpc_triplet(
            captures.map(|capture: ClockCoordinates| capture.frequency_hz()),
            captures.map(|capture: ClockCoordinates| [capture.qpc_before(), capture.qpc_after()]),
        )?;
        Ok(Self { captures })
    }

    /// Keep the checked span's exact end coordinates for the joined comparison.
    pub(crate) fn ordered_extent(&self, job: Option<JobClockEvidence>) -> NativeCaptureExtent {
        let [pre_send, _, receive_return]: [ClockCoordinates; 3] = self.captures;
        NativeCaptureExtent {
            frequency: self.frequency_hz(),
            qpc: self.qpc_bounds(),
            filetime: [pre_send.filetime_100ns(), receive_return.filetime_100ns()],
            job,
        }
    }

    /// Return the original pre-send, send-return and receive-return brackets.
    pub const fn captures(&self) -> [ClockCoordinates; 3] {
        self.captures
    }

    /// Return the shared frequency, in QPC ticks per second.
    #[must_use]
    pub const fn frequency_hz(&self) -> NonZeroU64 {
        let [first, _, _]: [ClockCoordinates; 3] = self.captures;
        first.frequency_hz()
    }

    /// Return the inclusive first and last QPC ticks of the original span.
    #[must_use]
    pub const fn qpc_bounds(&self) -> [i64; 2] {
        let [first, _, last]: [ClockCoordinates; 3] = self.captures;
        [first.qpc_before(), last.qpc_after()]
    }
}

/// The three independently compared values of one adjustment setting.
#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RawClockAdjustment {
    /// Raw Windows adjustment word.
    pub(crate) adjustment: u64,
    /// Raw Windows increment word.
    pub(crate) increment: u64,
    /// Windows' periodic programmed adjustment disabled status.
    pub(crate) periodic_adjustment_disabled: bool,
}

/// The original job brackets with the setting shared by both successful reads.
/// Equality records only agreement at those sites. It grants neither
/// physical continuity nor authority over a later acquisition.
#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
#[derive(Clone, Copy)]
pub(crate) struct JobClockEvidence {
    /// Opening and closing QPC and wall brackets from the same joined invocation.
    pub(crate) brackets: [JobClockBracket; 2],
    /// All three words compared by the original settings guard.
    pub(crate) adjustment: RawClockAdjustment,
}

#[cfg(all(
    test,
    feature = "ke-association-prototype",
    any(windows, target_os = "linux")
))]
impl JobClockEvidence {
    /// A stable setting for controlled receiving jobs, never a native observation.
    pub(crate) const fn fixture(brackets: [JobClockBracket; 2]) -> Self {
        Self {
            brackets,
            adjustment: RawClockAdjustment {
                adjustment: 8_000,
                increment: 10_000,
                periodic_adjustment_disabled: false,
            },
        }
    }
}

/// One original job clock observation with its QPC bracket and raw `FILETIME`.
#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
#[derive(Clone, Copy)]
pub(crate) struct JobClockBracket {
    /// Original QPC frequency in ticks per second.
    frequency: NonZeroU64,
    /// Original beginning and end of the bracket, in signed QPC ticks.
    qpc: [i64; 2],
    /// Original raw wall reading, in 100 ns FILETIME units.
    filetime: u64,
}

#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
impl JobClockBracket {
    /// Keep the QPC frequency, both ticks and raw wall reading from one checked Windows read.
    #[cfg(windows)]
    pub(crate) const fn from_windows(coordinates: ClockCoordinates) -> Self {
        Self {
            frequency: coordinates.frequency_hz(),
            qpc: [coordinates.qpc_before(), coordinates.qpc_after()],
            filetime: coordinates.filetime_100ns(),
        }
    }

    /// Compare two original job-facing brackets without reading either clock again.
    /// Touching QPC endpoints and equal raw `FILETIME` readings are valid.
    /// # Errors
    /// Refuse a changed QPC frequency, unordered QPC brackets, or decreasing `FILETIME`.
    pub(crate) fn check_successor(self, successor: Self) -> Result<(), ProtectedNativePairRefusal> {
        let [_, first_end]: [i64; 2] = self.qpc;
        let [next_begin, _]: [i64; 2] = successor.qpc;
        check_capture_pair(
            [self.frequency, successor.frequency],
            [first_end, next_begin],
            [self.filetime, successor.filetime],
        )
    }

    /// Create one ordered job bracket for controlled receiving checks.
    /// # Panics
    /// Panics if the fixture endpoints are reversed.
    #[cfg(test)]
    pub(crate) const fn fixture(frequency: NonZeroU64, qpc: [i64; 2], filetime: u64) -> Self {
        let [before, after]: [i64; 2] = qpc;
        assert!(before <= after);
        Self {
            frequency,
            qpc,
            filetime,
        }
    }
}

/// Endpoints of previously checked native captures for historical ordering.
#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
#[derive(Clone, Copy)]
pub(crate) struct NativeCaptureExtent {
    /// Shared original QPC frequency in ticks per second.
    frequency: NonZeroU64,
    /// Inclusive beginning and end of the QPC span.
    qpc: [i64; 2],
    /// Raw wall readings at the first and last original capture.
    filetime: [u64; 2],
    /// Original enclosing reads checked at receiving. Only the controlled
    /// packet model omits them when exercising a source handoff.
    job: Option<JobClockEvidence>,
}

#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
impl NativeCaptureExtent {
    /// Check the original packet span against the interior of the original job brackets.
    /// Equal endpoints are valid. Success records order of the observed coordinates.
    /// # Errors
    /// Refuse differing frequencies, then QPC crossings, then raw wall contradictions.
    /// Within each coordinate, check the opening edge before the closing edge.
    pub(crate) fn check_job_brackets(
        self,
        opening: JobClockBracket,
        closing: JobClockBracket,
    ) -> Result<(), ProtectedNativeJobCaptureRefusal> {
        if self.frequency != opening.frequency || self.frequency != closing.frequency {
            return Err(ProtectedNativeJobCaptureRefusal::FrequencyChanged);
        }
        let [begin, end]: [i64; 2] = self.qpc;
        let [_, opening_end]: [i64; 2] = opening.qpc;
        let [closing_begin, _]: [i64; 2] = closing.qpc;
        if begin < opening_end {
            return Err(ProtectedNativeJobCaptureRefusal::BeforeOpening);
        }
        if end > closing_begin {
            return Err(ProtectedNativeJobCaptureRefusal::AfterClosing);
        }
        let [first_wall, last_wall]: [u64; 2] = self.filetime;
        if first_wall < opening.filetime {
            return Err(ProtectedNativeJobCaptureRefusal::FiletimeBeforeOpening);
        }
        if last_wall > closing.filetime {
            return Err(ProtectedNativeJobCaptureRefusal::FiletimeAfterClosing);
        }
        Ok(())
    }

    /// Use only the original, enclosing clock reads for a history handoff.
    /// Packet ordering and the two jobs' individual containment are separate.
    pub(crate) const fn job_brackets(self) -> Option<JobClockEvidence> {
        self.job
    }

    /// Compare original checked spans without arithmetic or new clock reads.
    /// # Errors
    /// Refuse a changed frequency, reversed QPC boundaries, or decreasing `FILETIME`.
    pub(crate) fn check_successor(self, successor: Self) -> Result<(), ProtectedNativePairRefusal> {
        let [_, first_end]: [i64; 2] = self.qpc;
        let [next_begin, _]: [i64; 2] = successor.qpc;
        let [_, first_wall]: [u64; 2] = self.filetime;
        let [next_wall, _]: [u64; 2] = successor.filetime;
        check_capture_pair(
            [self.frequency, successor.frequency],
            [first_end, next_begin],
            [first_wall, next_wall],
        )
    }

    /// Retain the outer endpoints after both original spans pass the ordering check.
    /// Their extent records an observation envelope without establishing continuity.
    /// # Errors
    /// Preserve the original boundary refusal.
    pub(crate) fn join(self, successor: Self) -> Result<Self, ProtectedNativePairRefusal> {
        self.check_successor(successor)?;
        let [begin, _]: [i64; 2] = self.qpc;
        let [_, end]: [i64; 2] = successor.qpc;
        let [begin_wall, _]: [u64; 2] = self.filetime;
        let [_, end_wall]: [u64; 2] = successor.filetime;
        Ok(Self {
            frequency: self.frequency,
            qpc: [begin, end],
            filetime: [begin_wall, end_wall],
            // The collector binds every original to the same job. Never
            // replace its boundaries with packet-facing coordinates.
            job: self.job,
        })
    }

    /// Supply one deliberate zero-width QPC span to controlled receiving tests.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(crate) const fn fixture(
        qpc: i64,
        filetime: [u64; 2],
        job: Option<JobClockEvidence>,
    ) -> Self {
        Self {
            frequency: NonZeroU64::MIN,
            qpc: [qpc; 2],
            filetime,
            job,
        }
    }
}

/// Preserve the original disposition when a capture cannot furnish coordinates.
///
/// # Errors
/// Return the typed absence, read refusal or wall representation failure.
#[cfg(all(feature = "ke-association-prototype", windows))]
const fn recorded_coordinates(
    observation: Option<NativeClockObservation>,
) -> Result<ClockCoordinates, ProtectedNativeCaptureRefusal> {
    match observation {
        Some(NativeClockObservation::Recorded(coordinates)) => Ok(coordinates),
        Some(NativeClockObservation::ReadRefused(error)) => {
            Err(ProtectedNativeCaptureRefusal::ReadRefused(error))
        }
        Some(NativeClockObservation::UnrepresentableWall(_)) => {
            Err(ProtectedNativeCaptureRefusal::UnrepresentableWall)
        }
        None => Err(ProtectedNativeCaptureRefusal::Absent),
    }
}

/// Check the whole triplet in its original order without tick arithmetic.
///
/// # Errors
/// Refuse unequal frequencies or any reversed edge. Touching endpoints are valid.
#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
fn check_qpc_triplet(
    [pre_frequency, send_frequency, receive_frequency]: [NonZeroU64; 3],
    [
        [pre_start, pre_end],
        [send_start, send_end],
        [receive_start, receive_end],
    ]: [[i64; 2]; 3],
) -> Result<(), ProtectedNativeCaptureRefusal> {
    if pre_frequency != send_frequency || pre_frequency != receive_frequency {
        return Err(ProtectedNativeCaptureRefusal::FrequencyChanged);
    }
    if pre_start > pre_end
        || pre_end > send_start
        || send_start > send_end
        || send_end > receive_start
        || receive_start > receive_end
    {
        return Err(ProtectedNativeCaptureRefusal::CaptureOrder);
    }
    Ok(())
}

/// Compare the two checked spans without subtracting or converting tick values.
///
/// # Errors
/// Refuse changed frequency, reversed QPC boundaries, or decreasing raw `FILETIME`, in that order.
#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
fn check_capture_pair(
    [first_frequency, next_frequency]: [NonZeroU64; 2],
    [first_end, next_start]: [i64; 2],
    [first_filetime, next_filetime]: [u64; 2],
) -> Result<(), ProtectedNativePairRefusal> {
    if first_frequency != next_frequency {
        return Err(ProtectedNativePairRefusal::FrequencyChanged);
    }
    if first_end > next_start {
        return Err(ProtectedNativePairRefusal::CaptureOrder);
    }
    if first_filetime > next_filetime {
        return Err(ProtectedNativePairRefusal::FiletimeReversed);
    }
    Ok(())
}

/// The original software bracket and, on Windows, the result of its native read.
#[must_use = "retain the original adapter capture"]
#[derive(Clone, Copy)]
pub(super) struct ApplicationClockCapture {
    /// This point's process-local scheduling bracket and wall observation.
    software: SoftwareClock,
    /// Absence identifies an alternate backend that did not invoke Windows.
    #[cfg(windows)]
    native: Option<NativeClockObservation>,
}

impl ApplicationClockCapture {
    /// Retain a compatibility observation without any native evidence.
    #[cfg(any(not(windows), test))]
    pub(super) const fn software_only(software: SoftwareClock) -> Self {
        Self {
            software,
            #[cfg(windows)]
            native: None,
        }
    }

    /// Read immediately at the original datagram socket boundary.
    ///
    /// The Windows path uses a single QPC/`FILETIME`/QPC read for the retained
    /// coordinates and wall observation. A refused native read preserves its
    /// typed result and takes an ordinary wall reading inside the original
    /// scheduling bracket. Such a wall value supplies no native evidence.
    pub(super) fn capture() -> Self {
        #[cfg(not(windows))]
        {
            Self::software_only(SoftwareClock::capture())
        }
        #[cfg(windows)]
        {
            let mono: Instant = Instant::now();
            let (utc, observation): (SystemTime, NativeClockObservation) =
                select_native_wall(read_clock_coordinates(), SystemTime::now);
            Self {
                software: SoftwareClock {
                    mono,
                    utc,
                    mono_after: Instant::now(),
                },
                native: Some(observation),
            }
        }
    }

    /// Keep a controlled read refusal alongside the script's original compatibility reading.
    #[cfg(all(windows, test))]
    pub(super) fn with_scripted_refusal(self, error: Option<ClockReadError>) -> Self {
        let Some(error) = error else {
            return self;
        };
        let (utc, observation): (SystemTime, NativeClockObservation) =
            select_native_wall(Err(error), || self.software.utc);
        Self {
            software: SoftwareClock {
                utc,
                ..self.software
            },
            native: Some(observation),
        }
    }

    /// Copy the original software bracket for the bounded transport consumers.
    pub(super) const fn software(self) -> SoftwareClock {
        self.software
    }

    /// Copy the original raw native read outcome, when this backend attempted it.
    #[cfg(windows)]
    pub(super) const fn native(self) -> Option<NativeClockObservation> {
        self.native
    }
}

/// Keep the native read's wall when representable, or evaluate one fallback.
#[cfg(windows)]
fn select_native_wall(
    read: Result<ClockCoordinates, ClockReadError>,
    fallback: impl FnOnce() -> SystemTime,
) -> (SystemTime, NativeClockObservation) {
    match read {
        Ok(coordinates) => match wall_from_filetime(coordinates.filetime_100ns()) {
            Some(utc) => (utc, NativeClockObservation::Recorded(coordinates)),
            None => (
                fallback(),
                NativeClockObservation::UnrepresentableWall(coordinates),
            ),
        },
        Err(error) => (fallback(), NativeClockObservation::ReadRefused(error)),
    }
}

/// UTC-coordinate epoch distance in 100 ns ticks. It establishes no UTC truth.
#[cfg(any(windows, test))]
const UNIX_EPOCH_FILETIME: u64 = 116_444_736_000_000_000;
/// Number of `FILETIME` ticks in one whole second.
#[cfg(any(windows, test))]
const FILETIME_TICKS_PER_SECOND: u64 = 10_000_000;

/// Convert the original raw wall value. A host representation refusal cannot
/// become a successful native timing observation. Dividing before conversion
/// keeps the subsecond scaling independent of the full raw tick magnitude.
#[cfg(any(windows, test))]
fn wall_from_filetime(filetime: u64) -> Option<SystemTime> {
    let elapsed: u64 = filetime.abs_diff(UNIX_EPOCH_FILETIME);
    let subsecond: u32 = u32::try_from((elapsed % FILETIME_TICKS_PER_SECOND) * 100).ok()?;
    let offset: Duration = Duration::new(elapsed / FILETIME_TICKS_PER_SECOND, subsecond);
    if filetime < UNIX_EPOCH_FILETIME {
        UNIX_EPOCH.checked_sub(offset)
    } else {
        UNIX_EPOCH.checked_add(offset)
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, UNIX_EPOCH, wall_from_filetime};
    #[cfg(all(
        feature = "ke-association-prototype",
        any(windows, target_os = "linux")
    ))]
    use super::{JobClockBracket, NativeCaptureExtent, ProtectedNativeJobCaptureRefusal};
    #[cfg(feature = "ke-association-prototype")]
    use super::{
        NonZeroU64, ProtectedNativeCaptureRefusal, ProtectedNativePairRefusal, check_capture_pair,
        check_qpc_triplet,
    };

    /// Challenge both interior job edges with touching and one-tick-overlapping spans.
    /// # Panics
    /// Panics if a packet can overlap a job bracket or if a contained span refuses.
    #[cfg(all(
        feature = "ke-association-prototype",
        any(windows, target_os = "linux")
    ))]
    #[test]
    fn packet_qpc_span_must_fit_between_the_inner_job_edges() {
        use ProtectedNativeJobCaptureRefusal::{AfterClosing, BeforeOpening};

        type Case = ([i64; 2], Result<(), ProtectedNativeJobCaptureRefusal>);
        let common: NonZeroU64 = NonZeroU64::MAX;
        let opening: JobClockBracket = JobClockBracket::fixture(common, [i64::MIN, -7], 0);
        let closing: JobClockBracket = JobClockBracket::fixture(common, [13, i64::MAX], 0);
        let cases: [Case; 5] = [
            ([-6, 12], Ok(())),
            ([-7, 13], Ok(())),
            ([-8, 13], Err(BeforeOpening)),
            ([-7, 14], Err(AfterClosing)),
            ([-8, 14], Err(BeforeOpening)),
        ];
        for (qpc, expected) in cases {
            let span: NativeCaptureExtent = NativeCaptureExtent {
                job: None,
                frequency: common,
                qpc,
                filetime: [0; 2],
            };
            assert_eq!(span.check_job_brackets(opening, closing), expected);
        }
    }

    /// Exercise raw wall containment and its ordering after QPC containment.
    /// # Panics
    /// Panics if an equal reading refuses, a reversal passes, or the original refusal changes.
    #[cfg(all(
        feature = "ke-association-prototype",
        any(windows, target_os = "linux")
    ))]
    #[test]
    fn packet_filetime_must_fit_the_original_job_wall_readings() {
        use ProtectedNativeJobCaptureRefusal::{
            BeforeOpening, FiletimeAfterClosing, FiletimeBeforeOpening,
        };

        type Case = (
            [i64; 2],
            [u64; 2],
            Result<(), ProtectedNativeJobCaptureRefusal>,
        );
        let frequency: NonZeroU64 = NonZeroU64::MIN;
        let opening: JobClockBracket = JobClockBracket::fixture(frequency, [-8, -5], 1);
        let closing: JobClockBracket = JobClockBracket::fixture(frequency, [5, 8], u64::MAX - 1);
        let cases: [Case; 6] = [
            ([-5, 5], [1, u64::MAX - 1], Ok(())),
            ([-4, 4], [2, u64::MAX - 2], Ok(())),
            ([-5, 5], [0, u64::MAX - 1], Err(FiletimeBeforeOpening)),
            ([-5, 5], [1, u64::MAX], Err(FiletimeAfterClosing)),
            ([-5, 5], [0, u64::MAX], Err(FiletimeBeforeOpening)),
            ([-6, 5], [0, u64::MAX], Err(BeforeOpening)),
        ];
        for (qpc, filetime, expected) in cases {
            let span: NativeCaptureExtent = NativeCaptureExtent {
                job: None,
                frequency,
                qpc,
                filetime,
            };
            assert_eq!(span.check_job_brackets(opening, closing), expected);
        }
    }

    /// Challenge each bracket's frequency and the precedence over both order refusals.
    /// # Panics
    /// Panics if either unequal frequency is ignored or if order is decided first.
    #[cfg(all(
        feature = "ke-association-prototype",
        any(windows, target_os = "linux")
    ))]
    #[test]
    fn packet_qpc_span_checks_both_job_frequencies_before_order() {
        let common: NonZeroU64 = NonZeroU64::MAX;
        let other: NonZeroU64 = NonZeroU64::MIN;
        let span: NativeCaptureExtent = NativeCaptureExtent {
            job: None,
            frequency: common,
            qpc: [-8, 14],
            filetime: [0; 2],
        };
        for [opening, closing] in [[common, other], [other, common], [other; 2]] {
            assert_eq!(
                span.check_job_brackets(
                    JobClockBracket::fixture(opening, [-9, -7], 1),
                    JobClockBracket::fixture(closing, [13, 15], 0),
                ),
                Err(ProtectedNativeJobCaptureRefusal::FrequencyChanged),
            );
        }
    }

    /// Challenge the original seam, including different time coordinates.
    /// # Panics
    /// Fails if a touching edge is refused, reversal accepted, or unequal frequency
    /// loses precedence to tick ordering.
    #[cfg(feature = "ke-association-prototype")]
    #[test]
    fn qpc_pair_checks_touching_reversed_and_incomparable_capture_spans() {
        type Case = (
            [NonZeroU64; 2],
            [i64; 2],
            Result<(), ProtectedNativePairRefusal>,
        );
        let common: NonZeroU64 = NonZeroU64::MAX;
        let other: NonZeroU64 = NonZeroU64::MIN;
        let cases: [Case; 6] = [
            ([common; 2], [i64::MIN, i64::MAX], Ok(())),
            ([common; 2], [-7, -6], Ok(())),
            ([common; 2], [-7, -7], Ok(())),
            (
                [common; 2],
                [-7, -8],
                Err(ProtectedNativePairRefusal::CaptureOrder),
            ),
            (
                [common, other],
                [-7, -6],
                Err(ProtectedNativePairRefusal::FrequencyChanged),
            ),
            (
                [other, common],
                [-7, -8],
                Err(ProtectedNativePairRefusal::FrequencyChanged),
            ),
        ];
        for (frequencies, edges, expected) in cases {
            assert_eq!(check_capture_pair(frequencies, edges, [0; 2]), expected);
        }
    }

    /// Exercise original `FILETIME` order while keeping the other pair predicates visible.
    /// # Panics
    /// Fails if equal or increasing readings refuse, a decrease passes, or a wall
    /// decrease masks an earlier frequency or QPC-order failure.
    #[cfg(feature = "ke-association-prototype")]
    #[test]
    fn native_capture_pair_refuses_a_one_tick_filetime_decrease() {
        let common: NonZeroU64 = NonZeroU64::MAX;
        let other: NonZeroU64 = NonZeroU64::MIN;
        let first: u64 = 134_413_641_600_000_000;
        let touching: [i64; 2] = [-7, -7];

        assert_eq!(
            check_capture_pair([common; 2], touching, [first; 2]),
            Ok(())
        );
        assert_eq!(
            check_capture_pair([common; 2], touching, [first, first + 1]),
            Ok(())
        );
        let decreasing: [u64; 2] = [first, first - 1];
        assert_eq!(
            check_capture_pair([common; 2], touching, decreasing),
            Err(ProtectedNativePairRefusal::FiletimeReversed),
        );
        assert_eq!(
            check_capture_pair([common; 2], [-7, -8], decreasing),
            Err(ProtectedNativePairRefusal::CaptureOrder),
        );
        assert_eq!(
            check_capture_pair([common, other], [-7, -8], decreasing),
            Err(ProtectedNativePairRefusal::FrequencyChanged),
        );
    }

    /// Check inclusive ordering across the full signed tick range.
    /// # Panics
    /// Panics if an equal edge or extreme tick is refused, or an overlap is admitted.
    #[cfg(feature = "ke-association-prototype")]
    #[test]
    fn qpc_triplet_checks_each_one_tick_overlap_beside_touching_edges() {
        let frequency: NonZeroU64 = NonZeroU64::MIN;
        let touching: [[i64; 2]; 3] = [[i64::MIN, -4], [-4, 2], [2, i64::MAX]];
        assert_eq!(check_qpc_triplet([frequency; 3], touching), Ok(()));

        let overlaps: [[[i64; 2]; 3]; 2] = [
            [[i64::MIN, -4], [-5, 2], [2, i64::MAX]],
            [[i64::MIN, -4], [-4, 2], [1, i64::MAX]],
        ];
        for triplet in overlaps {
            assert_eq!(
                check_qpc_triplet([frequency; 3], triplet),
                Err(ProtectedNativeCaptureRefusal::CaptureOrder),
            );
        }
    }

    /// Challenge the second and third frequency independently.
    /// # Panics
    /// Panics if a triplet mixes frequencies or refuses a common nondefault frequency.
    #[cfg(feature = "ke-association-prototype")]
    #[test]
    fn qpc_triplet_rejects_frequency_changes_at_either_later_capture() {
        let alternate: NonZeroU64 = NonZeroU64::MIN;
        let frequency: NonZeroU64 = NonZeroU64::MAX;
        let ticks: [[i64; 2]; 3] = [[1, 2], [3, 4], [5, 6]];
        assert_eq!(check_qpc_triplet([frequency; 3], ticks), Ok(()));
        for frequencies in [
            [frequency, alternate, frequency],
            [frequency, frequency, alternate],
        ] {
            assert_eq!(
                check_qpc_triplet(frequencies, ticks),
                Err(ProtectedNativeCaptureRefusal::FrequencyChanged),
            );
        }
    }

    /// Enumerate six ticks over a small signed range and compare with sorting.
    /// # Panics
    /// Panics if the real comparison disagrees with the independent sorted sequence.
    #[cfg(feature = "ke-association-prototype")]
    #[test]
    fn qpc_triplet_order_matches_sorted_sequence_for_small_signed_ticks() {
        for mut encoding in 0..729_u32 {
            let mut original: [i64; 6] = [0; 6];
            for tick in &mut original {
                *tick = i64::from(encoding % 3) - 1;
                encoding /= 3;
            }
            let mut sorted: [i64; 6] = original;
            sorted.sort_unstable();
            let [first, second, third, fourth, fifth, sixth]: [i64; 6] = original;
            assert_eq!(
                check_qpc_triplet(
                    [NonZeroU64::MIN; 3],
                    [[first, second], [third, fourth], [fifth, sixth]],
                )
                .is_ok(),
                original == sorted,
                "{original:?}",
            );
        }
    }

    /// Independent epoch neighbors and mixed seconds/fractions on both sides.
    ///
    /// # Panics
    /// Panics if conversion changes an anchor's epoch, direction or 100 ns precision.
    #[test]
    fn filetime_conversion_preserves_direction_and_100ns_precision() {
        assert_eq!(
            wall_from_filetime(116_444_736_000_000_000),
            Some(UNIX_EPOCH)
        );
        assert_eq!(
            wall_from_filetime(116_444_735_989_999_999),
            UNIX_EPOCH.checked_sub(Duration::new(1, 100)),
        );
        assert_eq!(
            wall_from_filetime(116_444_736_010_000_001),
            UNIX_EPOCH.checked_add(Duration::new(1, 100)),
        );
        assert_eq!(
            wall_from_filetime(0),
            UNIX_EPOCH.checked_sub(Duration::from_hours(3_234_576)),
        );
    }

    /// Maximum unsigned value neither scales the full value nor truncates it.
    ///
    /// # Panics
    /// Panics if the maximum tick value yields a different time or representability result.
    #[test]
    fn filetime_conversion_preserves_maximum_tick_representation_result() {
        assert_eq!(
            wall_from_filetime(u64::MAX),
            UNIX_EPOCH.checked_add(Duration::new(1_833_029_933_770, 955_161_500)),
        );
    }

    /// The pinned Windows time representation admits the signed boundary tick.
    ///
    /// # Panics
    /// Panics if the highest signed tick refuses or its unsigned neighbor wraps.
    #[cfg(windows)]
    #[test]
    fn windows_filetime_signed_boundary_refuses_the_next_tick() {
        assert!(wall_from_filetime(9_223_372_036_854_775_807).is_some());
        assert!(wall_from_filetime(9_223_372_036_854_775_808).is_none());
    }

    /// Observe one real read-only Windows capture through the application capture adapter.
    ///
    /// # Errors
    /// Returns an error if the native coordinate or the independent epoch comparison is unavailable.
    ///
    /// # Panics
    /// Panics if the software wall differs from the retained raw tick value or the
    /// scheduling bracket falls outside the surrounding monotonic observations.
    #[cfg(windows)]
    #[test]
    fn native_capture_retains_its_original_wall_and_scheduling_bracket() -> Result<(), String> {
        use std::time::{Instant, SystemTime};
        use windows_platform_native::ClockCoordinates;

        use super::{ApplicationClockCapture, NativeClockObservation};
        use crate::SoftwareClock;

        let before: Instant = Instant::now();
        let capture: ApplicationClockCapture = ApplicationClockCapture::capture();
        let after: Instant = Instant::now();
        let coordinates: ClockCoordinates = match capture.native() {
            Some(NativeClockObservation::Recorded(coordinates)) => coordinates,
            Some(NativeClockObservation::ReadRefused(error)) => {
                return Err(format!("native clock read refused: {error:?}"));
            }
            Some(NativeClockObservation::UnrepresentableWall(_)) => {
                return Err(String::from("native wall coordinate was not representable"));
            }
            None => return Err(String::from("native clock read was absent")),
        };
        let software: SoftwareClock = capture.software();
        assert!(before <= software.monotonic());
        assert!(software.monotonic() <= software.monotonic_after());
        assert!(software.monotonic_after() <= after);

        // Measure from the Windows epoch and widen the entire raw tick value.
        let filetime_epoch: SystemTime = UNIX_EPOCH
            .checked_sub(Duration::from_hours(3_234_576))
            .ok_or_else(|| String::from("Windows epoch was not representable"))?;
        let observed: Duration = software
            .utc()
            .duration_since(filetime_epoch)
            .map_err(|_| String::from("software wall preceded the Windows epoch"))?;
        let expected_ns: u128 = u128::from(coordinates.filetime_100ns()) * 100;
        assert_eq!(observed.as_nanos(), expected_ns);
        #[cfg(feature = "ke-association-prototype")]
        {
            use super::ProtectedNativeCaptureSpan;

            assert!(matches!(
                ProtectedNativeCaptureSpan::from_observations([
                    Some(NativeClockObservation::Recorded(coordinates)),
                    Some(NativeClockObservation::UnrepresentableWall(coordinates)),
                    None,
                ]),
                Err(ProtectedNativeCaptureRefusal::UnrepresentableWall)
            ));
        }
        Ok(())
    }
}
