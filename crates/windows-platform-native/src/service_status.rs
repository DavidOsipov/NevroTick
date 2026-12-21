// SPDX-License-Identifier: GPL-2.0-only
//! Checked input and a historical report for a local SCM status query.

use std::num::NonZeroU32;

/// Maximum service key length in wide code units, excluding the terminator.
const MAX_KEY_UNITS: usize = 256;
/// Win32 service type for a dedicated process.
const SERVICE_WIN32_OWN_PROCESS: u32 = 0x10;
/// Win32 state reported after the service starts running.
const SERVICE_RUNNING: u32 = 4;

/// An immutable, NUL-terminated wide service key, suitable for `OpenServiceW`.
/// The caller selects an SCM key, as distinct from a localized display name.
#[derive(Clone, Copy, Debug)]
pub struct ServiceKey<'a> {
    /// Original checked units, including exactly one final NUL.
    wide: &'a [u16],
}

impl<'a> ServiceKey<'a> {
    /// Check the length, terminator, and excluded units without allocation.
    ///
    /// # Errors
    /// Return [`InvalidServiceKey`] for empty or overlong content, a missing or
    /// embedded NUL, or a slash or backslash in the content.
    pub fn new(wide: &'a [u16]) -> Result<Self, InvalidServiceKey> {
        let Some((&0, content)) = wide.split_last() else {
            return Err(InvalidServiceKey);
        };
        if !(1..=MAX_KEY_UNITS).contains(&content.len())
            || content
                .iter()
                .any(|&unit| matches!(unit, 0 | 0x002f | 0x005c))
        {
            return Err(InvalidServiceKey);
        }
        Ok(Self { wide })
    }

    /// Return the same checked units with the terminator still present.
    #[must_use]
    pub const fn as_wide_with_nul(self) -> &'a [u16] {
        self.wide
    }
}

/// The wide units do not meet the service key representation contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidServiceKey;

/// Service type, state, and process ID from the last status reported to SCM.
///
/// The report can lag service transitions. A caller authenticating a broker must
/// independently bind the connected handle to the current service, process, and token.
#[must_use = "retain the actual service status report"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReportedServiceStatus {
    /// Win32 `dwServiceType` from the report.
    service_type: u32,
    /// Win32 `dwCurrentState` from the report.
    state: u32,
    /// Win32 `dwProcessId` from the same report, possibly absent or stale.
    process_id: u32,
}

impl ReportedServiceStatus {
    /// Preserve the selected fields from a successful status query.
    pub(crate) const fn new(service_type: u32, state: u32, process_id: u32) -> Self {
        Self {
            service_type,
            state,
            process_id,
        }
    }

    /// Return the reported Win32 service type bits.
    #[must_use]
    pub const fn service_type(self) -> u32 {
        self.service_type
    }

    /// Return the reported Win32 service state value.
    #[must_use]
    pub const fn state(self) -> u32 {
        self.state
    }

    /// Return the reported PID of an own-process service reported as running.
    /// The PID is a lead for further observation and can be stale or reused.
    ///
    /// # Errors
    /// Refuse any other service type, a non-running state, or a zero PID.
    pub fn reported_running_process(self) -> Result<NonZeroU32, RunningServiceRefusal> {
        if self.service_type != SERVICE_WIN32_OWN_PROCESS {
            return Err(RunningServiceRefusal::NotOwnProcess);
        }
        if self.state != SERVICE_RUNNING {
            return Err(RunningServiceRefusal::NotRunning);
        }
        NonZeroU32::new(self.process_id).ok_or(RunningServiceRefusal::MissingProcessId)
    }
}

/// Reason the report cannot supply a candidate running service PID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunningServiceRefusal {
    /// The reported service type differs from an own-process Win32 service.
    NotOwnProcess,
    /// The reported state differs from `SERVICE_RUNNING`.
    NotRunning,
    /// The otherwise eligible report contains a zero PID.
    MissingProcessId,
}

/// Collect a report between matching samples of the selected SCM status fields.
///
/// The caller chooses the retained query and report reads. The two samples
/// compare the reported service type, state and PID; configuration and other
/// native state can change independently between the observations.
/// # Errors
/// Preserve the first query refusal, or discard the report on differing status.
pub(super) fn report_between_status_samples<R, E>(
    mut read_status: impl FnMut() -> Result<ReportedServiceStatus, E>,
    read_report: impl FnOnce(ReportedServiceStatus) -> Result<R, E>,
    changed: E,
) -> Result<R, E> {
    let initial: ReportedServiceStatus = read_status()?;
    let report: R = read_report(initial)?;
    if read_status()? != initial {
        return Err(changed);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        num::NonZeroU32,
    };

    use super::{
        InvalidServiceKey, ReportedServiceStatus, RunningServiceRefusal, ServiceKey,
        report_between_status_samples,
    };

    /// Check exact key boundaries and preserve a surrogate pair without normalization.
    /// # Panics
    /// Require every valid key to preserve its full original sequence of wide units.
    #[test]
    fn service_key_preserves_valid_wide_units() {
        let shortest: [u16; 2] = [0x0041, 0];
        let multilingual: [u16; 4] = [0x0410, 0xd83d, 0xde80, 0];
        let mut longest: [u16; 257] = [0x0041; 257];
        longest[256] = 0;
        let valid: [&[u16]; 3] = [&shortest, &multilingual, &longest];
        for wide in valid {
            assert_eq!(
                ServiceKey::new(wide).map(ServiceKey::as_wide_with_nul),
                Ok(wide)
            );
        }
    }

    /// Refuse each representation error independently of service lookup.
    /// # Panics
    /// Require every malformed key to return the representation error.
    #[test]
    fn service_key_refuses_malformed_wide_units() {
        let mut too_long: [u16; 258] = [0x0041; 258];
        too_long[257] = 0;
        let invalid: [&[u16]; 7] = [
            &[],
            &[0],
            &[0x0041],
            &[0x0041, 0, 0],
            &[0x0041, 0x002f, 0],
            &[0x0041, 0x005c, 0],
            &too_long,
        ];
        for wide in invalid {
            assert!(matches!(ServiceKey::new(wide), Err(InvalidServiceKey)));
        }
    }

    /// A documented own-process running report preserves the type, state, and PID.
    /// # Panics
    /// Require the reported service type, Running state and nonzero process ID.
    #[test]
    fn status_reports_nonzero_running_own_process() {
        let status: ReportedServiceStatus = ReportedServiceStatus::new(0x10, 4, 42);
        assert_eq!(status.service_type(), 0x10);
        assert_eq!(status.state(), 4);
        assert_eq!(
            status.reported_running_process().map(NonZeroU32::get),
            Ok(42)
        );
    }

    /// Distinguish the adjacent shared-service, absent-PID, and state refusals.
    /// # Panics
    /// Require the exact refusal when the inputs cannot establish a usable Running PID.
    #[test]
    fn status_refuses_unusable_running_process_reports() {
        assert_eq!(
            ReportedServiceStatus::new(0x20, 4, 42).reported_running_process(),
            Err(RunningServiceRefusal::NotOwnProcess)
        );
        let mixed_type: ReportedServiceStatus = ReportedServiceStatus::new(0x110, 4, 42);
        assert_eq!(mixed_type.service_type(), 0x110);
        assert_eq!(
            mixed_type.reported_running_process(),
            Err(RunningServiceRefusal::NotOwnProcess)
        );
        for state in [1_u32, 2, 3, 5, 6, 7, u32::MAX] {
            assert_eq!(
                ReportedServiceStatus::new(0x10, state, 42).reported_running_process(),
                Err(RunningServiceRefusal::NotRunning)
            );
        }
        assert_eq!(
            ReportedServiceStatus::new(0x10, 4, 0).reported_running_process(),
            Err(RunningServiceRefusal::MissingProcessId)
        );
    }

    /// Distinct refusals from the independent status and report collaborators.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum ReportFault {
        /// The opening sample was unavailable.
        Initial,
        /// An intervening report read failed.
        Report,
        /// The closing sample was unavailable.
        Closing,
        /// The selected opening and closing status fields differ.
        Changed,
    }

    /// Observe each selected status field independently, preserving call order.
    /// # Panics
    /// Refuse each changed field even when the other fields match the original.
    #[test]
    fn record_requires_matching_selected_status_samples() {
        let initial: ReportedServiceStatus = ReportedServiceStatus::new(0x10, 4, 42);
        let cases: [(ReportedServiceStatus, Result<u8, ReportFault>); 4] = [
            (initial, Ok(7)),
            (
                ReportedServiceStatus::new(0x20, 4, 42),
                Err(ReportFault::Changed),
            ),
            (
                ReportedServiceStatus::new(0x10, 1, 42),
                Err(ReportFault::Changed),
            ),
            (
                ReportedServiceStatus::new(0x10, 4, 43),
                Err(ReportFault::Changed),
            ),
        ];
        for (closing, expected) in cases {
            let calls: RefCell<Vec<u8>> = RefCell::new(Vec::new());
            let next: Cell<ReportedServiceStatus> = Cell::new(initial);
            let result: Result<u8, ReportFault> = report_between_status_samples(
                || {
                    calls.borrow_mut().push(1);
                    Ok(next.replace(closing))
                },
                |opening: ReportedServiceStatus| {
                    calls.borrow_mut().push(2);
                    assert_eq!(opening, initial);
                    Ok(7)
                },
                ReportFault::Changed,
            );
            assert_eq!(result, expected);
            assert_eq!(*calls.borrow(), [1, 2, 1]);
        }
    }

    /// The report is retained only on success and dropped once on late refusal.
    struct ReportDrop<'a>(
        /// Independent count of actual report drops.
        &'a Cell<u8>,
    );

    impl Drop for ReportDrop<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    /// Check opening, report and closing failures through the common collector.
    /// # Panics
    /// A failure must preserve its cause, suppress later reads and retire any report.
    #[test]
    fn record_preserves_first_failure_and_partial_report_custody() {
        let initial: ReportedServiceStatus = ReportedServiceStatus::new(0x10, 4, 42);
        for failure in [
            ReportFault::Initial,
            ReportFault::Report,
            ReportFault::Closing,
            ReportFault::Changed,
        ] {
            let calls: RefCell<Vec<u8>> = RefCell::new(Vec::new());
            let dropped: Cell<u8> = Cell::new(0);
            let status_count: Cell<u8> = Cell::new(0);
            let result: Result<ReportDrop<'_>, ReportFault> = report_between_status_samples(
                || {
                    calls.borrow_mut().push(1);
                    let count: u8 = status_count.replace(status_count.get() + 1);
                    match (count, failure) {
                        (0, ReportFault::Initial) => Err(ReportFault::Initial),
                        (1, ReportFault::Closing) => Err(ReportFault::Closing),
                        (1, ReportFault::Changed) => Ok(ReportedServiceStatus::new(0x10, 4, 43)),
                        _ => Ok(initial),
                    }
                },
                |opening: ReportedServiceStatus| {
                    calls.borrow_mut().push(2);
                    assert_eq!(opening, initial);
                    if failure == ReportFault::Report {
                        return Err(ReportFault::Report);
                    }
                    Ok(ReportDrop(&dropped))
                },
                ReportFault::Changed,
            );
            assert_eq!(result.err(), Some(failure));
            let (expected_calls, expected_drops): (&[u8], u8) = match failure {
                ReportFault::Initial => (&[1], 0),
                ReportFault::Report => (&[1, 2], 0),
                ReportFault::Closing | ReportFault::Changed => (&[1, 2, 1], 1),
            };
            assert_eq!(calls.borrow().as_slice(), expected_calls);
            assert_eq!(dropped.get(), expected_drops);
        }
    }
}
