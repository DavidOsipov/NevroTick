// SPDX-License-Identifier: GPL-2.0-only
//! Test the selected broker composition through its real host driver.

use std::{
    cell::{Cell, RefCell},
    error::Error,
    num::NonZeroU64,
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering::SeqCst},
    time::{Duration, Instant},
};

use windows_platform::{
    scm::{ScmStatus, StopNotification},
    service::{LifecycleError, ServiceState, ServiceStatus, StatusReporter},
};

use super::{HealthyTokenObserver, TestClock, Time};
use crate::{
    BrokerClockRead, FixtureError, LabRole, NativeError, NativeOperation,
    broker_clock_change::{
        BrokerClockChanges, BrokerClockReader, ClockReadRetirement, ClockRevision,
        ControlDisposition, NativeBrokerReader, ReplyRevision, SampledClockTransition, deliver,
        dispatch, report_status,
    },
    host::{HostReceipt, StatusFactory, Wait, run_broker_service},
};

#[path = "broker_clock_sampling_tests.rs"]
mod sampling_tests;

#[path = "broker_availability_tests.rs"]
mod availability_tests;

/// Independent callback state for the acknowledged host history.
static HEALTHY: BrokerClockChanges = BrokerClockChanges::new();
/// Independent callback state for the refused Running acknowledgement.
static FAILED: BrokerClockChanges = BrokerClockChanges::new();
/// Independent callback state for the initial revision without an early notice.
static QUIET: BrokerClockChanges = BrokerClockChanges::new();
/// Count actual getter calls, independently reset between these fixtures.
static READS: AtomicU32 = AtomicU32::new(0);
/// Distinct last captured raw value.
#[cfg(not(windows))]
const RAW: u64 = 0x7abc_def0_1234_5678;
/// Fixed test-clock advance between the crossing read and the next poll.
const ADVANCE: Duration = Duration::from_millis(23);

/// Raw result from the selected Windows reader.
#[cfg(windows)]
type ReadResult = Result<crate::BrokerClockSample, crate::BrokerClockSampleError>;
/// Portable positive and zero-error test inputs to the same receiver.
#[cfg(not(windows))]
type ReadResult = Result<u64, u32>;

/// Read the actual native sample at the selected invocation's read edge.
/// # Errors
/// Return the original staged native refusal.
#[cfg(windows)]
fn sample(_fail: bool) -> ReadResult {
    crate::BrokerClockSample::read()
}

/// Script either a useful sample or original native error zero.
/// # Errors
/// Return the selected zero failure.
#[cfg(not(windows))]
fn sample(fail: bool) -> ReadResult {
    if fail { Err(0) } else { Ok(RAW) }
}

/// Run the selected getter across the first notice, then allow a fresh read.
/// # Errors
/// Preserve the original selected getter failure.
/// # Panics
/// Panics if the second broker control cannot reach its running mailbox.
fn read() -> ReadResult {
    let earlier: u32 = READS.fetch_add(1, SeqCst);
    let result: ReadResult = sample(earlier == 0);
    if earlier == 0 {
        assert!(deliver(Some(&HEALTHY), &StopNotification::new(), 16, 0).wake);
    }
    result
}

/// Observe the unmodified initial generation with its marked call count.
/// # Errors
/// Return the original native refusal from the unchanged adapter.
fn read_quiet() -> ReadResult {
    let _previous: u32 = READS.fetch_add(1, SeqCst);
    sample(false)
}

/// The actual registration seam records acknowledgements separately from attempts.
struct Reporting<'a> {
    /// Original registered process-local mailbox.
    changes: &'static BrokerClockChanges,
    /// Both status attempts and delivered notices refer to this source's Stop bit.
    stop: &'a StopNotification,
    /// Independent accepted-control observations.
    masks: &'a RefCell<Vec<(ServiceState, u32)>>,
    /// Whether the scripted Running report acknowledges its attempt.
    accept_running: bool,
    /// Optional control and subtype delivered during the status attempt.
    early_notice: Option<(u32, u32)>,
    /// Actual getter count, observed before acknowledging Running.
    reads: &'static AtomicU32,
}

impl StatusFactory for Reporting<'_> {
    type Reporter = Self;

    /// Bind the reporter only for the broker's fixed role.
    fn register(&mut self, role: LabRole) -> Result<Self::Reporter, NativeError> {
        if role != LabRole::ClockBroker {
            return Err(NativeError::new(NativeOperation::Register, 5));
        }
        Ok(Self {
            changes: self.changes,
            stop: self.stop,
            masks: self.masks,
            accept_running: self.accept_running,
            early_notice: self.early_notice,
            reads: self.reads,
        })
    }
}

impl StatusReporter for Reporting<'_> {
    type Error = NativeError;

    /// Model delivery during `SetServiceStatus` using the actual shared adapter.
    ///
    /// # Errors
    /// Returns the selected Running refusal without manufacturing acknowledgement.
    /// # Panics
    /// Panics if the getter ran before acknowledged Running or the notice was dropped.
    fn report(&mut self, status: ServiceStatus) -> Result<(), NativeError> {
        report_status(Some(self.changes), status.state(), |extra: u32| {
            self.masks.borrow_mut().push((
                status.state(),
                ScmStatus::from_status(status).controls_accepted() | extra,
            ));
            if status.state() == ServiceState::Running {
                assert_eq!(self.reads.load(SeqCst), 0);
                if let Some((raw, event)) = self.early_notice {
                    assert!(deliver(Some(self.changes), self.stop, raw, event).wake);
                }
                if !self.accept_running {
                    return Err(NativeError::new(NativeOperation::Status, 0));
                }
            }
            Ok(())
        })
    }
}

/// Bound the actual host loop to one or two waiting observations.
struct TwoPolls<'a> {
    /// Same sticky Stop notification used by the actual host.
    stop: &'a StopNotification,
    /// Mailbox closed by the same callback branch as the broker handler.
    changes: &'static BrokerClockChanges,
    /// Actual waits observed after the two expected attempts.
    waits: u32,
    /// Number of actual waits this history allows.
    limit: u32,
    /// Shared time advanced only at the first renewal wake.
    time: Rc<RefCell<Time>>,
}

impl Wait for TwoPolls<'_> {
    /// First wait models the retained notice wake. The second delivers Stop.
    /// # Panics
    /// Panics on a renewed deadline, missing getter call, or an unexpected third wait.
    fn park(&mut self, timeout: Duration) {
        self.waits += 1;
        assert!(self.waits <= self.limit);
        let elapsed: Duration = if self.waits == 1 {
            Duration::ZERO
        } else {
            ADVANCE
        };
        assert_eq!(
            timeout.checked_add(elapsed),
            Some(Duration::from_millis(60_000))
        );
        assert_eq!(READS.load(SeqCst), self.waits);
        if self.waits == self.limit {
            assert!(deliver(Some(self.changes), self.stop, 1, 0).wake);
        } else {
            self.time.borrow_mut().current += ADVANCE;
        }
    }
}

/// Admit an early notice, retire crossed work, and require actual re-observation.
/// # Errors
/// Return a missing native observation or wall-clock reference in the Windows fixture.
/// # Panics
/// Panics if privileges/registration/status bypass the host, or capture/history or closure differ.
#[test]
#[cfg_attr(
    windows,
    ignore = "requires an explicitly admitted read-only Windows clock fixture"
)]
fn selected_broker_renews_after_crossing_and_refuses_failed_running() -> Result<(), Box<dyn Error>>
{
    for (changes, accept_running, early_notice) in [
        (&FAILED, false, true),
        (&QUIET, true, false),
        (&HEALTHY, true, true),
    ] {
        READS.store(0, SeqCst);
        let stop: StopNotification = StopNotification::new();
        let masks: RefCell<Vec<(ServiceState, u32)>> = RefCell::default();
        let now: Instant = Instant::now();
        let mut clock: TestClock = TestClock(Rc::new(RefCell::new(Time {
            current: now,
            backwards_once: false,
            backwards_persistent: false,
        })));
        let mut reporter: Reporting<'_> = Reporting {
            changes,
            stop: &stop,
            masks: &masks,
            accept_running,
            early_notice: early_notice.then_some((16, 0)),
            reads: &READS,
        };
        let limit: u32 = if early_notice { 2 } else { 1 };
        let mut wait: TwoPolls<'_> = TwoPolls {
            stop: &stop,
            changes,
            waits: 0,
            limit,
            time: Rc::clone(&clock.0),
        };
        #[cfg(windows)]
        let wall_lower: Option<u64> = reference_filetime();
        let receipt: HostReceipt = run_broker_service(
            0,
            &mut reporter,
            &mut HealthyTokenObserver(LabRole::ClockBroker),
            &mut clock,
            &mut wait,
            &stop,
            NativeBrokerReader::new(changes, if early_notice { read } else { read_quiet }),
        );
        assert!(!deliver(Some(changes), &stop, 16, 0).wake);
        assert_eq!(
            masks
                .borrow()
                .iter()
                .filter(|(state, _)| *state == ServiceState::Running)
                .count(),
            1
        );
        assert!(masks.borrow().iter().all(|(state, mask)| *mask
            == if *state == ServiceState::Running {
                0x241
            } else {
                0
            }));
        if accept_running {
            assert_eq!(receipt.result(), &Ok(()));
            assert_eq!(wait.waits, limit);
            let expected: Instant = if early_notice { now + ADVANCE } else { now };
            let number: Option<NonZeroU64> = NonZeroU64::new(if early_notice { 3 } else { 1 });
            let read: crate::NativeBrokerClockRead = receipt
                .broker_clock_read()
                .ok_or("broker read receipt unavailable")?;
            assert!(matches!(read, BrokerClockRead::Completed {
                revision, before, after, result: Ok(_),
            } if Some(revision) == number && before == expected && after == expected));
            #[cfg(not(windows))]
            assert!(matches!(
                read,
                BrokerClockRead::Completed {
                    result: Ok(RAW),
                    ..
                }
            ));
            #[cfg(windows)]
            if early_notice {
                observe_native(read, wall_lower)?;
            }
        } else {
            assert_eq!(
                receipt.result(),
                &Err(FixtureError::Lifecycle(LifecycleError::Report(
                    NativeError::new(NativeOperation::Status, 0)
                )))
            );
            assert_eq!(READS.load(SeqCst), 0);
            assert_eq!(receipt.broker_clock_read(), None);
        }
    }
    check_failed_signals();
    Ok(())
}

/// Which control delivery must end the real invocation with a failed status.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FailedWake {
    /// The wake fails between arming the mask and acknowledging Running.
    Starting,
    /// A fresh clock notice fails before the next Running step.
    Change,
    /// Stop and its wake failure both precede the next poll.
    Stop,
    /// A second Stop arrives while the owner acknowledges the first.
    Draining,
}

/// Observe a terminal status and inject signal failure at a chosen owner edge.
#[derive(Clone, Copy)]
struct SignalScript<'a> {
    /// One mailbox shared by callback, getter and owner.
    changes: &'static BrokerClockChanges,
    /// Original sticky Stop state.
    stop: &'a StopNotification,
    /// Failure edge independent of the owner's decisions.
    when: FailedWake,
    /// Count ordinary waits and reject an unintended second one.
    parked: &'a Cell<bool>,
    /// Exact terminal projection sent by the lifecycle owner.
    terminal: &'a Cell<Option<(u32, u32)>>,
}

impl SignalScript<'_> {
    /// Deliver a real control with a failing signal and verify fallback.
    /// # Panics
    /// Fails if the callback fails to close the source or acknowledge delivery.
    fn inject(self, raw: u32) {
        let mut notified: bool = false;
        let status: u32 = dispatch(
            Some(self.changes),
            self.stop,
            raw,
            0,
            || Some(Err(NativeError::new(NativeOperation::BrokerWakeSignal, 0))),
            || {
                assert!(self.changes.revision().is_none());
                notified = true;
            },
        );
        assert_eq!((status, notified), (0, true));
    }
}

impl StatusFactory for SignalScript<'_> {
    type Reporter = Self;

    /// Only the broker has a registered event and reader in this fixture.
    fn register(&mut self, role: LabRole) -> Result<Self, NativeError> {
        assert_eq!(role, LabRole::ClockBroker);
        Ok(*self)
    }
}

impl StatusReporter for SignalScript<'_> {
    type Error = NativeError;

    /// Route actual control masks and retain the first Stopped report.
    fn report(&mut self, status: ServiceStatus) -> Result<(), NativeError> {
        report_status(Some(self.changes), status.state(), |_| {
            if status.state() == ServiceState::Running && self.when == FailedWake::Starting {
                self.inject(16);
            }
            if status.state() == ServiceState::StopPending && self.when == FailedWake::Draining {
                self.inject(1);
            }
            if status.state() == ServiceState::Stopped {
                let projected: ScmStatus = ScmStatus::from_status(status);
                let codes: (u32, u32) = (
                    projected.win32_exit_code(),
                    projected.service_specific_exit_code(),
                );
                assert_eq!(self.terminal.replace(Some(codes)), None);
            }
            Ok(())
        })
    }
}

impl Wait for SignalScript<'_> {
    /// A second wait would hide reliance on a later native error observation.
    fn park(&mut self, _timeout: Duration) {
        assert!(!self.parked.replace(true));
        assert_eq!(READS.load(SeqCst), 1);
        match self.when {
            FailedWake::Starting | FailedWake::Change => self.inject(16),
            FailedWake::Stop => self.inject(1),
            FailedWake::Draining => assert!(deliver(Some(self.changes), self.stop, 1, 0).wake),
        }
    }
}

/// A signal failure reaches both the receipt and SCM without a later wait.
/// # Panics
/// Fails on a clean exit, extra read or changed primary code.
fn check_failed_signals() {
    static START: BrokerClockChanges = BrokerClockChanges::new();
    static CHANGE: BrokerClockChanges = BrokerClockChanges::new();
    static STOP: BrokerClockChanges = BrokerClockChanges::new();
    static DRAIN: BrokerClockChanges = BrokerClockChanges::new();
    for (changes, when) in [
        (&START, FailedWake::Starting),
        (&STOP, FailedWake::Stop),
        (&CHANGE, FailedWake::Change),
        (&DRAIN, FailedWake::Draining),
    ] {
        READS.store(0, SeqCst);
        let stop: StopNotification = StopNotification::new();
        let terminal: Cell<Option<(u32, u32)>> = Cell::new(None);
        let parked: Cell<bool> = Cell::new(false);
        let mut reporter: SignalScript<'_> = SignalScript {
            changes,
            stop: &stop,
            when,
            terminal: &terminal,
            parked: &parked,
        };
        let mut wait: SignalScript<'_> = reporter;
        let mut clock: TestClock = TestClock(Rc::new(RefCell::new(Time {
            current: Instant::now(),
            backwards_once: false,
            backwards_persistent: false,
        })));
        let receipt: HostReceipt = run_broker_service(
            0,
            &mut reporter,
            &mut HealthyTokenObserver(LabRole::ClockBroker),
            &mut clock,
            &mut wait,
            &stop,
            NativeBrokerReader::new(changes, read_quiet),
        );
        let running: bool = when != FailedWake::Starting;
        assert_eq!(parked.get(), running);
        assert_eq!(READS.load(SeqCst), u32::from(running));
        assert_eq!(
            receipt.result(),
            &Err(FixtureError::Native(NativeError::new(
                NativeOperation::BrokerWakeSignal,
                0
            )))
        );
        assert_eq!(terminal.get(), Some((1066, 1)));
    }
}

/// Check the already-issued successor during the callback's incomplete retirement.
/// # Errors
/// Return a missing positive successor from either of the two real reader slots.
/// # Panics
/// Fails if either the failed origin still admits work or the healthy peer loses admission.
#[test]
fn recorded_wake_failure_withdraws_the_successor_before_close() -> Result<(), &'static str> {
    static FAILED_CHANGE: BrokerClockChanges = BrokerClockChanges::new();
    static HEALTHY_CHANGE: BrokerClockChanges = BrokerClockChanges::new();
    static GETTERS: AtomicU32 = AtomicU32::new(0);
    assert!(FAILED_CHANGE.arm());
    assert!(HEALTHY_CHANGE.arm());
    let stop: StopNotification = StopNotification::new();
    let now: Instant = Instant::now();
    let mut failed: BrokerClockReader<u64, u32> = BrokerClockReader::new(&FAILED_CHANGE, || {
        let _prior: u32 = GETTERS.fetch_add(1, SeqCst);
        Ok(7)
    })
    .with_sampling(|_, _| None);
    // The failed callback has already delivered the notice before attempting its wake.
    assert!(deliver(Some(&FAILED_CHANGE), &stop, 16, 0).wake);
    failed.poll(now, || Ok(now));
    let previous: Option<BrokerClockRead<u64, u32>> = failed.history();
    let successor: ClockRevision<'static> = failed
        .observed_awake_revision()
        .ok_or("failed-wake setup did not sample the successor")?;
    let reply: ReplyRevision = successor.for_status_reply();
    assert_eq!(successor.number().get(), 2);
    assert!(reply.is_current());

    let mut healthy: BrokerClockReader<u64, u32> =
        BrokerClockReader::new(&HEALTHY_CHANGE, || Ok(8));
    healthy.poll(now, || Ok(now));
    let original: ClockRevision<'static> = healthy
        .observed_awake_revision()
        .ok_or("healthy setup did not sample the original revision")?;
    assert!(original.admits());

    FAILED_CHANGE.record_signal_failure_before_close_for_test(0);
    FAILED_CHANGE.record_signal_failure_before_close_for_test(u32::MAX);
    assert_eq!(
        failed.signal_failure(),
        Some(NativeError::new(NativeOperation::BrokerWakeSignal, 0))
    );
    assert!(!reply.is_current());
    let due: Instant = now + Duration::from_secs(1);
    failed.poll(due, || Ok(due));
    assert_eq!(GETTERS.load(SeqCst), 1);
    assert_eq!(failed.history(), previous);
    assert!(FAILED_CHANGE.revision().is_none());
    assert!(!successor.admits());
    assert!(!failed.status_source_open());
    assert!(failed.observed_awake_revision().is_none());

    assert_eq!(
        dispatch(Some(&HEALTHY_CHANGE), &stop, 16, 0, || Some(Ok(())), || {}),
        0
    );
    assert!(!original.admits());
    healthy.poll(now, || Ok(now));
    let renewed: ClockRevision<'static> = healthy
        .observed_awake_revision()
        .ok_or("successful wake did not sample the unrelated successor")?;
    assert_eq!(renewed.number(), successor.number());
    assert!(renewed.admits());
    assert_eq!(healthy.signal_failure(), None);
    FAILED_CHANGE.close();
    Ok(())
}

/// Check the ordinary and sampled final decisions after a real read has started.
/// # Panics
/// Fails if a result crosses a recorded wake failure or either original error is lost.
#[test]
fn recorded_wake_failure_retires_the_in_progress_capture() {
    static PLAIN: BrokerClockChanges = BrokerClockChanges::new();
    static SAMPLED: BrokerClockChanges = BrokerClockChanges::new();
    assert!(PLAIN.arm());
    assert!(SAMPLED.arm());
    // Each callback advances its original mailbox before attempting the wake.
    let stop: StopNotification = StopNotification::new();
    assert!(deliver(Some(&PLAIN), &stop, 16, 0).wake);
    assert!(deliver(Some(&SAMPLED), &stop, 16, 0).wake);
    let now: Instant = Instant::now();

    let mut plain: BrokerClockReader<u64, u32> = BrokerClockReader::new(&PLAIN, || {
        PLAIN.record_signal_failure_before_close_for_test(u32::MAX);
        Err(5)
    });
    plain.poll(now, || Ok(now));
    assert_recorded_signal_retirement(&plain, Some(5));

    let mut sampled: BrokerClockReader<u64, u32> = BrokerClockReader::new(&SAMPLED, || Ok(7))
        .with_sampling(|_, _| Some(SampledClockTransition::PresentationGap));
    sampled.poll(now, || Ok(now));
    assert!(sampled.observed_awake_revision().is_some());
    let due: Instant = now + Duration::from_secs(1);
    let edges: Cell<u8> = Cell::new(0);
    sampled.poll(due, || {
        if edges.replace(edges.get() + 1) == 1 {
            SAMPLED.record_signal_failure_before_close_for_test(u32::MAX);
        }
        Ok(due)
    });
    assert_eq!(edges.get(), 2);
    assert_recorded_signal_retirement(&sampled, None);
    PLAIN.close();
    SAMPLED.close();
}

/// Verify historical retirement by the original revision and both error owners.
/// # Panics
/// Fails if the candidate is published or either original cause is lost.
fn assert_recorded_signal_retirement(
    reader: &BrokerClockReader<u64, u32>,
    native_failure: Option<u32>,
) {
    let history: Option<BrokerClockRead<u64, u32>> = reader.history();
    assert!(
        matches!(history, Some(BrokerClockRead::Retired {
            revision, reason: ClockReadRetirement::Generation, native_failure: observed,
        }) if revision.get() == 2 && observed == native_failure),
        "unexpected retirement {history:?}"
    );
    assert_eq!(
        reader.signal_failure(),
        Some(NativeError::new(
            NativeOperation::BrokerWakeSignal,
            u32::MAX
        ))
    );
    assert!(reader.observed_awake_revision().is_none());
}

/// Separate process-like mailbox for the bounded power history.
static POWER_HISTORY: BrokerClockChanges = BrokerClockChanges::new();
/// A second mailbox for the terminal crossing-read control.
static POWER_CROSSING: BrokerClockChanges = BrokerClockChanges::new();
/// Count actual reads independently of the time-change test.
static POWER_READS: AtomicU32 = AtomicU32::new(0);

/// Observe one raw sample in the renewable fixture.
/// # Errors
/// Preserve the selected getter's original error.
fn read_power() -> ReadResult {
    let _previous: u32 = POWER_READS.fetch_add(1, SeqCst);
    sample(false)
}

/// Deliver a complete suspend/resume pair before the getter returns to its owner.
/// # Errors
/// Preserve the selected getter's original error.
/// # Panics
/// Panics if an injected notice does not reach the original mailbox.
fn read_power_crossing() -> ReadResult {
    let _previous: u32 = POWER_READS.fetch_add(1, SeqCst);
    let result: ReadResult = sample(true);
    let stop: StopNotification = StopNotification::new();
    assert!(deliver(Some(&POWER_CROSSING), &stop, 13, 4).wake);
    assert!(deliver(Some(&POWER_CROSSING), &stop, 13, 18).wake);
    result
}

/// Independent expectation at one real wait, then the next fixture event.
struct PowerStep {
    /// Exact calls issued by the owner before the wait.
    reads: u32,
    /// Raw control number and subtype delivered by the fixture.
    control: (u32, u32),
    /// Expected callback acknowledgement and wake decision.
    response: (u32, bool),
}

/// Drive finite power scenarios through the existing host waiter.
struct PowerWait<'a> {
    /// Exact event/read-count history independent of the implementation.
    steps: std::slice::Iter<'static, PowerStep>,
    /// Broker's registered signal and actual sticky Stop bit.
    changes: &'static BrokerClockChanges,
    /// Original host Stop notification.
    stop: &'a StopNotification,
    /// Fake monotonic source preserving one initial absolute deadline.
    time: Rc<RefCell<Time>>,
    /// Total elapsed in the script.
    elapsed: Duration,
}

impl Wait for PowerWait<'_> {
    /// Observe the fixed deadline before delivering each scripted notice.
    /// # Panics
    /// Panics on missing/extra reads, wrong callback, or a renewed deadline.
    fn park(&mut self, duration: Duration) {
        assert_eq!(
            duration.checked_add(self.elapsed),
            Some(Duration::from_secs(60))
        );
        let step: Option<&PowerStep> = self.steps.next();
        assert!(step.is_some(), "unexpected extra broker wait");
        let Some(step) = step else {
            return;
        };
        assert_eq!(POWER_READS.load(SeqCst), step.reads);
        let response: ControlDisposition = deliver(
            Some(self.changes),
            self.stop,
            step.control.0,
            step.control.1,
        );
        assert_eq!((response.status, response.wake), step.response);
        self.elapsed += ADVANCE;
        self.time.borrow_mut().current += ADVANCE;
    }
}

/// Two complete delivered power cycles followed by an unpaired automatic resume.
const HISTORY: &[PowerStep] = &[
    PowerStep {
        reads: 0,
        control: (16, 0),
        response: (0, true),
    },
    PowerStep {
        reads: 0,
        control: (13, 18),
        response: (0, true),
    },
    PowerStep {
        reads: 1,
        control: (13, 4),
        response: (0, true),
    },
    PowerStep {
        reads: 1,
        control: (13, 18),
        response: (0, true),
    },
    PowerStep {
        reads: 2,
        control: (13, 7),
        response: (120, false),
    },
    PowerStep {
        reads: 2,
        control: (13, 18),
        response: (0, true),
    },
    PowerStep {
        reads: 3,
        control: (1, 0),
        response: (0, true),
    },
];
/// Observe the crossed attempt before any fresh revision can replace its record.
const CROSSED: &[PowerStep] = &[PowerStep {
    reads: 1,
    control: (1, 0),
    response: (0, true),
}];

/// Run the original host through repeated sleep contexts without renewing its deadline.
/// # Errors
/// Return a missing read or independent native reference from the fixture.
/// # Panics
/// Panics if actual callback admission, observations or terminal retirement differ.
#[test]
#[cfg_attr(
    windows,
    ignore = "requires an explicitly admitted read-only Windows clock fixture"
)]
fn selected_broker_power_resumes_across_repeated_callbacks() -> Result<(), Box<dyn Error>> {
    for crossing in [true, false] {
        POWER_READS.store(0, SeqCst);
        let (changes, steps): (&'static BrokerClockChanges, &'static [PowerStep]) = if crossing {
            (&POWER_CROSSING, CROSSED)
        } else {
            (&POWER_HISTORY, HISTORY)
        };
        let stop: StopNotification = StopNotification::new();
        let masks: RefCell<Vec<(ServiceState, u32)>> = RefCell::default();
        let now: Instant = Instant::now();
        let mut clock: TestClock = TestClock(Rc::new(RefCell::new(Time {
            current: now,
            backwards_once: false,
            backwards_persistent: false,
        })));
        let mut reporter: Reporting<'_> = Reporting {
            changes,
            stop: &stop,
            masks: &masks,
            accept_running: true,
            early_notice: (!crossing).then_some((13, 4)),
            reads: &POWER_READS,
        };
        let mut wait: PowerWait<'_> = PowerWait {
            steps: steps.iter(),
            changes,
            stop: &stop,
            time: Rc::clone(&clock.0),
            elapsed: Duration::ZERO,
        };
        #[cfg(windows)]
        let wall_lower: Option<u64> = reference_filetime();
        let receipt: HostReceipt = run_broker_service(
            0,
            &mut reporter,
            &mut HealthyTokenObserver(LabRole::ClockBroker),
            &mut clock,
            &mut wait,
            &stop,
            NativeBrokerReader::new(
                changes,
                if crossing {
                    read_power_crossing
                } else {
                    read_power
                },
            ),
        );
        assert!(wait.steps.as_slice().is_empty());
        assert_eq!(receipt.result(), &Ok(()));
        assert_eq!(deliver(Some(changes), &stop, 13, 18).status, 120);
        let read: crate::NativeBrokerClockRead = receipt
            .broker_clock_read()
            .ok_or("missing power observation receipt")?;
        if crossing {
            #[cfg(not(windows))]
            let native_failure: Option<u32> = Some(0);
            #[cfg(windows)]
            let native_failure: Option<crate::BrokerClockSampleError> = None;
            assert_eq!(
                read,
                BrokerClockRead::Retired {
                    revision: NonZeroU64::MIN,
                    reason: ClockReadRetirement::Generation,
                    native_failure
                }
            );
        } else {
            let expected: Instant = now + ADVANCE * 6;
            assert!(
                matches!(read, BrokerClockRead::Completed { revision, before, after, result: Ok(_) }
                if revision.get() == 7 && before == expected && after == expected)
            );
            #[cfg(windows)]
            observe_native(read, wall_lower)?;
        }
    }
    Ok(())
}

/// Get a separate Windows wall-clock read in unsigned FILETIME ticks.
#[cfg(windows)]
fn reference_filetime() -> Option<u64> {
    let nanos: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    let offset: u128 = 134_774 * 86_400 * 10_000_000;
    u64::try_from(nanos / 100 + offset).ok()
}

/// Read back the independently bounded final native bracket.
/// # Errors
/// Return an unavailable native bracket or absent wall reference.
/// # Panics
/// Panics if the retained native coordinates escape their wall references.
#[cfg(windows)]
fn observe_native(
    read: crate::NativeBrokerClockRead,
    lower: Option<u64>,
) -> Result<(), Box<dyn Error>> {
    let lower: u64 = lower.ok_or("lower wall reference unavailable")?;
    let upper: u64 = reference_filetime().ok_or("upper wall reference unavailable")?;
    let BrokerClockRead::Completed {
        result: Ok(sample), ..
    } = read
    else {
        return Err("native clock sample unavailable".into());
    };
    let raw: &windows_platform_native::ClockCoordinates = sample.coordinates();
    assert!((lower..=upper).contains(&raw.filetime_100ns()));
    println!(
        "broker renewal observed: hz={} qpc_before={} qpc_after={} filetime_lower={} filetime={} filetime_upper={}",
        raw.frequency_hz(),
        raw.qpc_before(),
        raw.qpc_after(),
        lower,
        raw.filetime_100ns(),
        upper
    );
    Ok(())
}
