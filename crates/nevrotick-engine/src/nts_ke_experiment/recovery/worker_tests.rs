// SPDX-License-Identifier: GPL-2.0-only
//! Whole-call controls reuse the actual Script producer, receiving path and static slot.

use std::cell::{Cell, RefCell};
#[cfg(any(windows, target_os = "linux"))]
use std::net::Ipv4Addr;
use std::num::NonZeroU32;
use std::sync::OnceLock;
use std::sync::atomic::AtomicUsize;

#[cfg(windows)]
use windows_platform_native::{
    ClockCoordinates, ClockReadError, LeapPresentation, LeapPresentationError,
    read_clock_adjustment, read_clock_coordinates,
};

/// Actual joined protected-history adaptation, with independent numerical expectations.
#[path = "numerics_tests.rs"]
mod numerics_tests;

/// Real joined controls with a separately controlled mapping issuer.
#[cfg(any(windows, target_os = "linux"))]
#[path = "receiving_cases.rs"]
mod receiving_cases;

/// Persistent ordinary source histories through the real joined worker decision.
#[cfg(any(windows, target_os = "linux"))]
#[path = "worker_tests/persistent_source.rs"]
mod persistent_source;

use super::{
    Arc, AtomicBool, Config, Control, Duration, ExchangeCase, ExchangeMode, Failed, Failure,
    Instant, Ordering, ProcessAdmission, ProviderScope, Receiver, ScriptProducer, StopDisposition,
    StopHandle, SyncSender, Weak, failed, runtime, sync_channel,
};
#[cfg(windows)]
use crate::clock_capture::JobClockBracket;
use crate::nts_ke_experiment::association::ledger::AppliedProtectedControl;
#[cfg(any(windows, target_os = "linux"))]
use crate::nts_ke_experiment::datagram::tests::{LoopbackPeerLeg, serve_managed_loopback};
use crate::nts_ke_experiment::datagram::{
    ReceivedInvocation, receive_joined, tests::managed_attempt_config,
};
#[cfg(any(windows, target_os = "linux"))]
use crate::nts_ke_experiment::job::ReceivingOutcome;
use crate::nts_ke_experiment::job::{
    CollectError, Hooks, JoinedOutcome, Observation, Operation, PreparedInvocation,
    SubmissionReservation, SubmitError, Termination, WorkerSlot,
};
#[cfg(any(windows, target_os = "linux"))]
use crate::nts_ke_experiment::managed_preview::{
    ManagedPowerObservation, ManagedProtectedPairReport,
};
#[cfg(any(windows, target_os = "linux"))]
use crate::nts_ke_experiment::power_target::{PowerEvent, PowerTarget};
use crate::nts_ke_experiment::process::ProcessClaim;
#[cfg(any(windows, target_os = "linux"))]
use crate::nts_ke_experiment::profile::CertificateTimeProvenance;
#[cfg(any(windows, target_os = "linux"))]
use crate::nts_ke_experiment::receiving::{ManagedReceivingContext, PairReceivingClock};
#[cfg(windows)]
use crate::nts_ke_experiment::{
    ClockAdjustmentRead, ManagedAdjustmentRead, ManagedClockEdge, ManagedClockRead,
    RawClockAdjustment,
};
use crate::nts_ke_experiment::{
    InvocationCompletion, ObservedInvocation, ObserverStartError, ProtectedControlKind, RunFailed,
    Summary, drive_invocation_with, drive_successor_fixture, output, run_joined_with,
    run_observing, run_observing_with_cutoff, run_reserved_observing, run_synchronously_with,
    write_observed_run,
};
#[cfg(any(windows, target_os = "linux"))]
use crate::{
    ConditionalQuality, DeclaredFrequencyInterval, DeclaredQualityAssumptions,
    DeclaredQualityLimits, ExperimentalMeasurement, ExperimentalProfile, ExperimentalReferenceNs,
    MeasurementRefusal, ProtectedReceiptAdmission, QualityRefusal, RelativeMeasurementRefusal,
    SourceScale,
};
use crate::{
    ManagedProtectedReport, RunClockContext, SoftwareClock, SourceProtectedProbeFailure,
    SourceProtectedProbeReport,
};
#[cfg(windows)]
use crate::{
    ProtectedNativeCaptureSpan, ProtectedNativeClockObservation, ProtectedTimingObservationRefusal,
};

/// Finite component-handshake allowance, not a product/native-operation deadline.
const WAIT: Duration = Duration::from_secs(2);

/// Adapt the existing component constructor with the actual late-bound claim lifetime.
/// This creates only its genuine test scope and consumes the original checked claim.
/// # Errors
/// This inert adapter always succeeds within the actual worker's fallible factory type.
#[expect(
    clippy::unnecessary_wraps,
    reason = "The shared worker requires its fallible provider-factory signature."
)]
fn component_provider(claim: ProcessClaim<'_>) -> Result<ProviderScope<'_>, Failure> {
    Ok(ProviderScope::component(claim))
}

/// Actual checked input with independently retained stop and non-owning lifetime observation.
struct Input {
    /// Actual immutable Config and original checked Control, not replacements.
    prepared: PreparedInvocation,
    /// Stop endpoint derived before submission from that original scope.
    stop: StopHandle,
    /// Weak witness attached by the actual checked Config constructor.
    config_lifetime: Weak<()>,
}

/// Admit fixed loopback arguments through the real constructor before job preparation.
/// # Errors
/// Preserve actual argument/Control admission failure.
fn input(mode: &ExchangeMode) -> Result<Input, Failure> {
    let mut arguments: Vec<std::ffi::OsString> =
        vec!["127.0.0.1:4460".into(), "Time.Example".into()];
    if matches!(mode, ExchangeMode::ProtectedDatagram) {
        arguments.push("--protected-datagram".into());
    }
    let config: Config = Config::from_arguments(arguments.into_iter())?;
    let config_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let (prepared, stop): (PreparedInvocation, StopHandle) =
        PreparedInvocation::prepare(config).map_err(|failure: Failed| failure.primary)?;
    Ok(Input {
        prepared,
        stop,
        config_lifetime,
    })
}

/// Outside controller of one capacity-one component callback handshake.
struct Gate {
    /// Receipt proves callback entry, never operation completion.
    entered: Receiver<()>,
    /// One release lets the actual callback return.
    release: SyncSender<()>,
    /// This controller makes at most one release attempt, including early-exit cleanup.
    released: bool,
}

impl Gate {
    /// Observe actual entry within the independent component watchdog.
    /// # Errors
    /// Refuse missing entry rather than accepting a timeout as application behavior.
    /// # Panics
    /// Fail at the actual installed-state assertion before a missing worker can time out.
    fn wait(&self, slot: &'static WorkerSlot) -> Result<(), Failure> {
        assert_eq!(
            slot.observer().poll_until(Instant::now() + WAIT),
            Observation::Running(false),
            "KE-JOB-03-installed-running-before-barrier"
        );
        self.entered
            .recv_timeout(WAIT)
            .map_err(|_| Failure::Control)?;
        assert_eq!(
            slot.observer().poll_until(Instant::now() + WAIT),
            Observation::Running(false),
            "KE-JOB-04-running-at-actual-barrier"
        );
        Ok(())
    }

    /// Release the held callback once without claiming any subsequent retirement.
    /// # Errors
    /// Refuse an already-lost callback receiver.
    fn release(mut self) -> Result<(), Failure> {
        self.released = true;
        self.release.try_send(()).map_err(|_| Failure::Control)
    }
}

impl Drop for Gate {
    /// Release an owned callback nonblockingly on assertion failure or early return.
    /// Full/disconnected cleanup is not a completion acknowledgement; the actual static
    /// slot retains its worker and any eventual joined result.
    fn drop(&mut self) {
        if !self.released {
            self.released = true;
            let _release_attempt = self.release.try_send(());
        }
    }
}

/// Construct only bounded channel endpoints; no application operation is simulated here.
fn producer_gate() -> ((SyncSender<()>, Receiver<()>), Gate) {
    let (entered_tx, entered_rx) = sync_channel(1);
    let (release_tx, release_rx) = sync_channel(1);
    (
        (entered_tx, release_rx),
        Gate {
            entered: entered_rx,
            release: release_tx,
            released: false,
        },
    )
}

/// Hold an actual whole-owner seam outside all authority/custody gates.
/// # Panics
/// Fail on missing release; its finite timeout prevents a broken control from hanging.
fn owner_gate() -> (Box<dyn FnOnce() + Send>, Gate) {
    let ((entered, release), controller) = producer_gate();
    (
        Box::new(move || {
            assert!(entered.send(()).is_ok());
            assert!(release.recv_timeout(WAIT).is_ok());
        }),
        controller,
    )
}

/// Retry only temporary fixture-observer contention within its existing watchdog.
/// # Errors
/// Preserve every non-Busy refusal and a Busy result after the watchdog expires.
fn collect_available(slot: &'static WorkerSlot) -> Result<(), CollectError> {
    let deadline = Instant::now() + WAIT;
    loop {
        match slot.collect() {
            Err(CollectError::Busy) if Instant::now() < deadline => std::thread::yield_now(),
            result => return result,
        }
    }
}

/// Obtain actual joined facts once, retaining sealed payload custody across consumption.
/// # Errors
/// Preserve actual collection/take refusal as a component failure.
/// # Panics
/// Fail if early hints replace join or a second result can be consumed.
fn collect(slot: &'static WorkerSlot) -> Result<JoinedOutcome, Failure> {
    collect_available(slot).map_err(|_| Failure::Control)?;
    assert_eq!(
        slot.observer().poll_until(Instant::now() + WAIT),
        Observation::Joined
    );
    let outcome = slot.take_fixture_result().map_err(|_| Failure::Control)?;
    assert!(matches!(
        slot.take_fixture_result(),
        Err(CollectError::NotReady)
    ));
    assert_eq!(
        slot.observer().poll_until(Instant::now() + WAIT),
        Observation::Taken
    );
    Ok(outcome)
}

/// Original stop is available while actual startup is held and before permanent admission.
/// # Errors
/// Preserve real preparation, handshake, stop and joined-result failures.
/// # Panics
/// Fail if startup creates a new Control, enters Producer or spends process admission.
#[test]
fn whole_job_prestart_stop_preserves_original_control_and_no_producer() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let Input {
        prepared,
        stop,
        config_lifetime,
    } = input(&ExchangeMode::Preview)?;
    let original = prepared.original_times();
    let entered_producer = Arc::new(AtomicBool::new(false));
    let entered = Arc::clone(&entered_producer);
    let (start, gate) = owner_gate();
    let mut hooks = Hooks::none();
    hooks.before_start = Some(start);
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        move |config, provider, control| {
            entered.store(true, Ordering::Release);
            assert_eq!(
                (control.origin, control.handshake_deadline, control.expiry),
                original
            );
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            drive_invocation_with(config, provider, control, &mut producer)
        },
        hooks,
    )
    .map_err(|_| Failure::Control)?;
    gate.wait(&SLOT)?;
    let stopped = stop.request_stop()?;
    let pending = SLOT.take_fixture_result();
    gate.release()?;
    let outcome = collect(&SLOT)?;
    assert_eq!(stopped, StopDisposition::Latched);
    assert!(matches!(pending, Err(CollectError::NotReady)));
    assert!(
        matches!(&outcome.operation, Some(Err(actual)) if *actual == failed(Failure::Cancelled))
    );
    assert_eq!(outcome.termination, Termination::Returned);
    assert!(outcome.retired && !entered_producer.load(Ordering::Acquire));
    assert_eq!(config_lifetime.strong_count(), 0);
    assert!(
        ADMISSION.claim().is_ok(),
        "pre-start stop must precede the permanent claim"
    );
    Ok(())
}

/// A real checked expired Control reaches startup without any renewed origin or claim.
/// # Errors
/// Preserve checked fixture construction, spawning and actual joined return.
/// # Panics
/// Fail if expired startup reaches Producer or claims process use.
#[test]
fn whole_job_expired_original_refuses_actual_startup() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let origin = Instant::now().checked_sub(WAIT).ok_or(Failure::Deadline)?;
    let control = Control::clamped(origin, origin + Duration::from_millis(1))?;
    let prepared = PreparedInvocation::checked_fixture(config, control);
    let entered = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&entered);
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        move |config, provider, control| {
            observed.store(true, Ordering::Release);
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            drive_invocation_with(config, provider, control, &mut producer)
        },
        Hooks::none(),
    )
    .map_err(|_| Failure::Control)?;
    let outcome = collect(&SLOT)?;
    assert!(
        matches!(&outcome.operation, Some(Err(actual)) if *actual == failed(Failure::Deadline)),
        "KE-JOB-02-original-startup-deadline"
    );
    assert!(outcome.retired && !entered.load(Ordering::Acquire));
    assert!(ADMISSION.claim().is_ok());
    Ok(())
}

/// Abandoned observation cannot release a held actual Producer or its permanent slot.
/// Entered Tokio collection refuses without moving its real handle.
/// # Errors
/// Preserve actual callback, runtime, stop and whole-call collection failures.
/// # Panics
/// Fail if timeout/drop/stop detach work, lose secondary facts or admit a second job.
#[test]
fn whole_job_callback_abandonment_keeps_custody_and_failure_facts() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let Input {
        prepared,
        stop,
        config_lifetime,
    } = input(&ExchangeMode::Preview)?;
    let original = prepared.original_times();
    let primary = Failed {
        primary: Failure::Connect(std::io::ErrorKind::TimedOut),
        cleanup: Some(Failure::Shutdown(std::io::ErrorKind::BrokenPipe)),
        admission_cleanup: Some(Failure::Control),
    };
    let (producer_hold, gate) = producer_gate();
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        move |config, provider, control| {
            assert_eq!(
                (control.origin, control.handshake_deadline, control.expiry),
                original
            );
            let mut producer =
                ScriptProducer::new(config, provider, vec![Err(primary)], ExchangeCase::Healthy);
            producer.establish_gate = Some(producer_hold);
            let result = drive_invocation_with(config, provider, control, &mut producer);
            assert_eq!(
                (
                    producer.establish_calls,
                    producer.exchange_calls,
                    producer.preview_calls
                ),
                (1, 0, 0)
            );
            result
        },
        Hooks::none(),
    )
    .map_err(|_| Failure::Control)?;
    gate.wait(&SLOT)?;
    let timed_out = {
        let observer = SLOT.observer();
        observer.poll_until(Instant::now())
    };
    let entered_refusal = runtime()?.block_on(async { SLOT.collect() });
    let stopped = stop.request_stop()?;
    let still_running = SLOT.observer().poll_until(Instant::now() + WAIT);
    let second: Input = input(&ExchangeMode::Preview)?;
    let refused = SLOT.submit_fixture(
        second.prepared,
        &ADMISSION,
        component_provider,
        |config, provider, control| {
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            drive_invocation_with(config, provider, control, &mut producer)
        },
        Hooks::none(),
    );
    let premature = SLOT.take_fixture_result();
    gate.release()?;
    let outcome = collect(&SLOT)?;
    assert_eq!(timed_out, Observation::TimedOut);
    assert_eq!(entered_refusal, Err(CollectError::EnteredRuntime));
    assert_eq!(stopped, StopDisposition::Latched);
    assert_eq!(still_running, Observation::Running(false));
    assert_eq!(refused, Err(SubmitError::Used), "KE-JOB-04-occupied-slot");
    assert!(matches!(premature, Err(CollectError::NotReady)));
    assert!(matches!(&outcome.operation, Some(Err(actual)) if *actual == primary));
    assert_eq!(outcome.termination, Termination::Returned);
    assert!(outcome.retired);
    assert_eq!(config_lifetime.strong_count(), 0);
    assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
    Ok(())
}

/// Genuine protected completion stays withheld until provider-before-Config retirement.
/// Late stop preserves the already committed historical result.
/// # Errors
/// Preserve actual protected Script, barrier, stop and joined-result failures.
/// # Panics
/// Fail if a hint exposes results early, actual retirement reverses or late stop erases commit.
#[test]
fn whole_job_protected_commit_waits_for_actual_outer_retirement() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let Input {
        prepared,
        stop,
        config_lifetime,
    } = input(&ExchangeMode::ProtectedDatagram)?;
    let original = prepared.original_times();
    let provider_witness = Arc::new(OnceLock::<Weak<()>>::new());
    let observed_provider = Arc::clone(&provider_witness);
    let retired_provider = Arc::clone(&provider_witness);
    let config_at_provider = config_lifetime.clone();
    let ordered = Arc::new(AtomicBool::new(false));
    let observed_order = Arc::clone(&ordered);
    let (retire, gate) = owner_gate();
    let mut hooks = Hooks::none();
    hooks.before_retire = Some(retire);
    hooks.after_provider = Some(Box::new(move || {
        assert_eq!(retired_provider.get().map(Weak::strong_count), Some(0));
        assert_eq!(config_at_provider.strong_count(), 1);
        observed_order.store(true, Ordering::Release);
    }));
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        move |config, provider, control| {
            assert!(observed_provider.set(provider.retirement_witness()).is_ok());
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            let result = drive_invocation_with(config, provider, control, &mut producer);
            assert_eq!(
                (
                    producer.establish_calls,
                    producer.exchange_calls,
                    producer.entropy_calls
                ),
                (1, 1, 1)
            );
            assert_eq!(producer.controls.len(), 1);
            let times = producer
                .controls
                .first()
                .ok_or_else(|| failed(Failure::Control))?;
            assert_eq!((times.origin, times.handshake, times.expiry), original);
            assert_eq!(
                producer.backend_lifetime.as_ref().map(Weak::strong_count),
                Some(0)
            );
            assert!(tokio::runtime::Handle::try_current().is_err());
            result
        },
        hooks,
    )
    .map_err(|_| Failure::Control)?;
    gate.wait(&SLOT)?;
    let live_config = config_lifetime.strong_count();
    let live_provider = provider_witness.get().map(Weak::strong_count);
    let withheld = SLOT.take_fixture_result();
    let hint = SLOT.observer().poll_until(Instant::now() + WAIT);
    let stopped = stop.request_stop()?;
    gate.release()?;
    let outcome = collect(&SLOT)?;
    assert_eq!((live_config, live_provider), (1, Some(1)));
    assert!(
        matches!(withheld, Err(CollectError::NotReady)),
        "KE-JOB-04-result-before-retirement"
    );
    assert_eq!(hint, Observation::Running(false));
    assert_eq!(stopped, StopDisposition::Latched);
    let completion = outcome
        .operation
        .ok_or(Failure::Control)?
        .map_err(|failure| failure.primary)?;
    let summary: &Summary = completion.summary().ok_or(Failure::Control)?;
    assert!(summary.transmitted && summary.packet_bytes > 48);
    assert_eq!((summary.cookies, summary.cookie_bytes), (1, 12));
    assert!(outcome.retired && ordered.load(Ordering::Acquire));
    assert_eq!(outcome.termination, Termination::Returned);
    assert_eq!(provider_witness.get().map(Weak::strong_count), Some(0));
    assert_eq!(config_lifetime.strong_count(), 0);
    assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
    Ok(())
}

/// Stop during the genuine protected entropy callback prevents commit and preserves charges.
/// # Errors
/// Preserve actual protected callback, stop and joined-result failures.
/// # Panics
/// Fail if stopping refunds the operation, sends a packet or produces a success fact.
#[test]
fn whole_job_stop_before_protected_commit_cannot_publish() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let Input { prepared, stop, .. } = input(&ExchangeMode::ProtectedDatagram)?;
    let (hold, gate) = producer_gate();
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        move |config, provider, control| {
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            producer.protected_gate = Some(hold);
            let result = drive_invocation_with(config, provider, control, &mut producer);
            assert_eq!(
                (
                    producer.establish_calls,
                    producer.exchange_calls,
                    producer.entropy_calls
                ),
                (1, 1, 1)
            );
            let observation = producer
                .last_exchange
                .ok_or_else(|| failed(Failure::Control))?;
            assert!(!observation.has_receipt);
            assert_eq!(observation.after.attempts, observation.before.attempts - 1);
            result
        },
        Hooks::none(),
    )
    .map_err(|_| Failure::Control)?;
    gate.wait(&SLOT)?;
    let stopped = stop.request_stop()?;
    gate.release()?;
    let outcome = collect(&SLOT)?;
    assert_eq!(stopped, StopDisposition::Latched);
    assert!(
        matches!(&outcome.operation, Some(Err(actual)) if *actual == failed(Failure::Cancelled))
    );
    assert_eq!(outcome.termination, Termination::Returned);
    assert!(outcome.retired);
    Ok(())
}

/// Trusted pre-Builder refusal disposes unsubmitted input without claim or completion.
/// # Errors
/// Preserve actual checked preparation and observation errors.
/// # Panics
/// Fail if refusal starts a closure, claims a process or creates collectible completion.
#[test]
fn whole_job_prespawn_refusal_is_not_completion_or_process_use() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let Input {
        prepared,
        config_lifetime,
        ..
    } = input(&ExchangeMode::Preview)?;
    let entered = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&entered);
    let mut hooks = Hooks::none();
    hooks.spawn_refusal = Some(std::io::ErrorKind::OutOfMemory);
    let submission = SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        move |config, provider, control| {
            observed.store(true, Ordering::Release);
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            drive_invocation_with(config, provider, control, &mut producer)
        },
        hooks,
    );
    let expected = SubmitError::Spawn(std::io::ErrorKind::OutOfMemory);
    assert_eq!(submission, Err(expected));
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::NotSubmitted(expected)
    );
    assert!(matches!(SLOT.collect(), Err(CollectError::NotReady)));
    assert!(matches!(
        SLOT.take_fixture_result(),
        Err(CollectError::NotReady)
    ));
    assert!(!entered.load(Ordering::Acquire));
    assert_eq!(config_lifetime.strong_count(), 0);
    assert!(ADMISSION.claim().is_ok());
    Ok(())
}

/// Fixed opaque test payload; ordinary result collection must not execute this destructor.
struct Payload {
    /// Observe destructor execution without formatting or exposing payload contents.
    drops: &'static AtomicUsize,
}

impl Drop for Payload {
    /// Count destruction only; the sealed-payload contract requires this to remain zero.
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::AcqRel);
    }
}

/// Actual Producer unwinding before any result remains abnormal and unconfirmed.
/// # Errors
/// Preserve actual submission/collection and sealed-count observation failures.
/// # Panics
/// Fail if panic invents operation facts or its opaque payload is dropped by collection.
#[test]
fn whole_job_panic_before_result_seals_payload_without_completion() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    let Input {
        prepared,
        config_lifetime,
        ..
    } = input(&ExchangeMode::Preview)?;
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        |config, provider, control| {
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            producer.establish_panic = Some(Box::new(Payload { drops: &DROPS }));
            drive_invocation_with(config, provider, control, &mut producer)
        },
        Hooks::none(),
    )
    .map_err(|_| Failure::Control)?;
    let outcome = collect(&SLOT)?;
    assert!(outcome.operation.is_none());
    assert_eq!(outcome.termination, Termination::Panicked);
    assert!(!outcome.retired);
    assert_eq!(config_lifetime.strong_count(), 0);
    assert_eq!(SLOT.sealed_count().map_err(|_| Failure::Control)?, 1);
    assert_eq!(DROPS.load(Ordering::Acquire), 0);
    assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
    Ok(())
}

/// Genuine recorded failure and its cleanup facts survive a later outer-retirement panic.
/// # Errors
/// Preserve actual submission/collection and sealed-count observation failures.
/// # Panics
/// Fail if retirement panic overwrites the primary or exposes/drops its sealed payload.
#[test]
fn whole_job_retirement_panic_preserves_recorded_primary_and_secondaries() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    /// Opaque synthetic payload whose bytes must never enter either failure row.
    const PANIC_SECRET: &str = "synthetic-retirement-panic-secret-7461";
    let Input {
        prepared,
        config_lifetime,
        ..
    } = input(&ExchangeMode::Preview)?;
    let primary = Failed {
        primary: Failure::Handshake(std::io::ErrorKind::ConnectionReset),
        cleanup: Some(Failure::Shutdown(std::io::ErrorKind::BrokenPipe)),
        admission_cleanup: Some(Failure::Control),
    };
    let mut hooks = Hooks::none();
    hooks.before_retire = Some(Box::new(|| {
        std::panic::resume_unwind(Box::new((Payload { drops: &DROPS }, PANIC_SECRET)))
    }));
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        move |config, provider, control| {
            let mut producer =
                ScriptProducer::new(config, provider, vec![Err(primary)], ExchangeCase::Healthy);
            drive_invocation_with(config, provider, control, &mut producer)
        },
        hooks,
    )
    .map_err(|_| Failure::Control)?;
    let failure = RunFailed::Abnormal(collect(&SLOT)?);
    let mut emitted = Vec::new();
    assert!(output::write_run_failure(&failure, &mut emitted).is_ok());
    let expected = concat!(
        "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=worker-termination cause=panicked retirement_confirmed=0\n",
        "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=handshake cause=io cleanup_stage=shutdown cleanup_cause=io admission_stage=currentness admission_cause=control\n"
    );
    assert_eq!(emitted, expected.as_bytes());
    assert!(
        !emitted
            .windows(PANIC_SECRET.len())
            .any(|bytes| bytes == PANIC_SECRET.as_bytes())
    );
    assert!(
        !emitted
            .windows(b"completed=1".len())
            .any(|bytes| bytes == b"completed=1")
    );

    let mut full = std::io::Cursor::new([0_u8; 32]);
    let result = output::write_run_failure(&failure, &mut full);
    assert!(result.is_err(), "full failure sink must refuse");
    let error = result.err().ok_or(Failure::Control)?;
    assert_eq!(error.kind(), std::io::ErrorKind::WriteZero);
    assert_eq!(full.position(), 32);
    assert_eq!(full.get_ref(), &expected.as_bytes()[..32]);
    let mut empty = std::io::Cursor::new([]);
    let result = output::write_run_failure(&failure, &mut empty);
    assert!(result.is_err(), "empty failure sink must refuse");
    let error = result.err().ok_or(Failure::Control)?;
    assert_eq!(error.kind(), std::io::ErrorKind::WriteZero);
    assert_eq!(empty.position(), 0);

    let RunFailed::Abnormal(outcome) = &failure else {
        return Err(Failure::Control);
    };
    assert!(
        matches!(&outcome.operation, Some(Err(actual)) if *actual == primary),
        "KE-JOB-05-recorded-failure-survives"
    );
    assert_eq!(outcome.termination, Termination::Panicked);
    assert!(!outcome.retired);
    assert_eq!(config_lifetime.strong_count(), 0);
    assert_eq!(SLOT.sealed_count().map_err(|_| Failure::Control)?, 1);
    assert_eq!(DROPS.load(Ordering::Acquire), 0);
    Ok(())
}

/// The actual worker cannot consume/detach its own handle; outside collection stays healthy.
/// # Errors
/// Preserve real startup, Script, channel and joined-result failures.
/// # Panics
/// Fail if self-collection mutates custody or the outside collector cannot consume once.
#[test]
fn whole_job_self_join_refuses_without_moving_the_actual_handle() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let Input { prepared, .. } = input(&ExchangeMode::Preview)?;
    let (start, gate) = owner_gate();
    let mut hooks = Hooks::none();
    hooks.before_start = Some(start);
    let (observed_tx, observed_rx) = sync_channel(1);
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        move |config, provider, control| {
            observed_tx
                .send(SLOT.collect())
                .map_err(|_| failed(Failure::Control))?;
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            drive_invocation_with(config, provider, control, &mut producer)
        },
        hooks,
    )
    .map_err(|_| Failure::Control)?;
    gate.wait(&SLOT)?;
    gate.release()?;
    let refused = observed_rx
        .recv_timeout(WAIT)
        .map_err(|_| Failure::Control)?;
    let outcome = collect(&SLOT)?;
    assert_eq!(refused, Err(CollectError::SelfJoin));
    assert_eq!(outcome.termination, Termination::Returned);
    assert!(outcome.retired);
    assert!(
        matches!(outcome.operation, Some(Ok(completion)) if completion.summary().is_some_and(|summary: &Summary| !summary.transmitted))
    );
    assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
    Ok(())
}

thread_local! {
    /// Actual worker-thread-local destruction, later than whole-call normal return.
    static TLS_TAIL: RefCell<Option<TlsTail>> = const { RefCell::new(None) };
}

/// One bounded actual TLS destructor handshake; its destructor never asserts or panics.
struct TlsTail {
    /// Reports entry into the actual worker thread's TLS destruction tail.
    entered: SyncSender<()>,
    /// Finite controller release, owned inside the retained collector's scope.
    release: Receiver<()>,
    /// Failed entry/release observations stay typed as an atomic watchdog failure.
    watchdog_failed: Arc<AtomicBool>,
    /// Set at the end of this actual destructor, independently of joined slot state.
    finished: Arc<AtomicBool>,
}

impl TlsTail {
    /// Install this sentinel only in the actual current Script worker's TLS slot.
    /// # Errors
    /// Refuse conflicting TLS ownership instead of replacing a prior sentinel.
    fn install(self) -> Result<(), Failure> {
        TLS_TAIL.with(|slot| {
            let mut current = slot.try_borrow_mut().map_err(|_| Failure::Control)?;
            if current.is_some() {
                return Err(Failure::Control);
            }
            *current = Some(self);
            Ok(())
        })
    }
}

impl Drop for TlsTail {
    /// Observe bounded entry/release failures without unwinding from TLS destruction.
    /// No assertion, formatting, operation fact or completion acknowledgement occurs here.
    fn drop(&mut self) {
        if self.entered.try_send(()).is_err() {
            self.watchdog_failed.store(true, Ordering::Release);
        }
        if self.release.recv_timeout(WAIT).is_err() {
            self.watchdog_failed.store(true, Ordering::Release);
        }
        self.finished.store(true, Ordering::Release);
    }
}

/// Logical return and retired Config cannot substitute for actual joined TLS termination.
/// This tests the reached portable standard-library lifetime, not a native stop deadline.
/// # Errors
/// Preserve actual Script, finite handshake, retained collector and final result failures.
/// # Panics
/// Assert only after the tail is released and the scoped collector explicitly joined.
#[test]
fn whole_job_actual_join_waits_for_thread_local_destruction() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let Input {
        prepared,
        config_lifetime,
        ..
    } = input(&ExchangeMode::Preview)?;
    let finished = Arc::new(AtomicBool::new(false));
    let watchdog_failed = Arc::new(AtomicBool::new(false));
    std::thread::scope(|threads| -> Result<(), Failure> {
        // On error/unwind this gate drops before scope performs any implicit join.
        let ((entered, release), gate) = producer_gate();
        let tail = TlsTail {
            entered,
            release,
            watchdog_failed: Arc::clone(&watchdog_failed),
            finished: Arc::clone(&finished),
        };
        SLOT.submit_fixture(
            prepared,
            &ADMISSION,
            component_provider,
            move |config, provider, control| {
                tail.install().map_err(failed)?;
                let mut producer =
                    ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
                drive_invocation_with(config, provider, control, &mut producer)
            },
            Hooks::none(),
        )
        .map_err(|_| Failure::Control)?;
        gate.entered
            .recv_timeout(WAIT)
            .map_err(|_| Failure::Control)?;
        let config_dropped_at_tail = config_lifetime.strong_count();
        let (collected_tx, collected_rx) = sync_channel(1);
        let finished_at_collection = Arc::clone(&finished);
        let collector = threads.spawn(move || {
            let collected = collect_available(&SLOT);
            // Capture immediately after collect returns, before any further handshake.
            let tail_finished = finished_at_collection.load(Ordering::Acquire);
            let receipt = (collected, tail_finished);
            let delivered = collected_tx.try_send(receipt).is_ok();
            (receipt, delivered)
        });
        let observation_deadline = Instant::now() + Duration::from_secs(1);
        let phase_while_held = loop {
            let observed = SLOT.observer().poll_until(observation_deadline);
            match observed {
                Observation::Running(_) | Observation::Busy => std::thread::yield_now(),
                _ => break observed,
            }
        };
        let take_while_held = SLOT.take_fixture_result();
        let receipt_while_held = collected_rx.recv_timeout(Duration::from_millis(50));
        let finished_before_release = finished.load(Ordering::Acquire);
        let released = gate.release();
        let collector_return = collector.join().map_err(|_| Failure::Control)?;
        let final_result = SLOT.take_fixture_result();

        // Reject fixture failures before any marker that can establish behavioral RED.
        released?;
        assert!(
            !watchdog_failed.load(Ordering::Acquire),
            "KE-JOB-SETUP-TLS-watchdog"
        );
        let ((collected, tail_finished_at_return), delivered) = collector_return;
        assert!(delivered, "KE-JOB-SETUP-collector-delivery");
        assert_eq!(collected, Ok(()), "KE-JOB-SETUP-collector-refusal");

        // Every behavioral assertion follows release and actual collector join.
        assert_eq!(
            phase_while_held,
            Observation::Joining,
            "KE-JOB-06-actual-join-required"
        );
        assert!(
            matches!(take_while_held, Err(CollectError::NotReady)),
            "KE-JOB-06-actual-join-required"
        );
        assert!(
            matches!(
                receipt_while_held,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ),
            "KE-JOB-06-actual-join-required"
        );
        assert!(!finished_before_release, "KE-JOB-06-actual-join-required");
        assert!(tail_finished_at_return, "KE-JOB-06-actual-join-required");
        assert!(finished.load(Ordering::Acquire));
        assert_eq!(config_dropped_at_tail, 0);
        assert_eq!(config_lifetime.strong_count(), 0);
        let outcome = final_result.map_err(|_| Failure::Control)?;
        assert_eq!(outcome.termination, Termination::Returned);
        assert!(outcome.retired);
        assert!(
            matches!(outcome.operation, Some(Ok(completion)) if completion.summary().is_some_and(|summary: &Summary| !summary.transmitted))
        );
        assert!(matches!(
            SLOT.take_fixture_result(),
            Err(CollectError::NotReady)
        ));
        assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
        Ok(())
    })
}

/// Submit only the actual component job while observing genuine adapter/producer entry.
/// # Errors
/// Preserve actual slot refusal; supply no collector, result or retirement substitute.
fn submit_facade_script(
    slot: &'static WorkerSlot,
    prepared: PreparedInvocation,
    admission: &'static ProcessAdmission,
    submissions: &AtomicUsize,
    producers: Arc<AtomicUsize>,
) -> Result<(), SubmitError> {
    submit_reserved_facade_script(
        slot.try_reserve(prepared),
        admission,
        submissions,
        producers,
    )
}

/// Run a permitted component submission while recording adapter and producer entry.
///
/// # Errors
/// Forward a slot or actual spawn refusal without creating a substitute worker.
fn submit_reserved_facade_script(
    reservation: Result<SubmissionReservation, SubmitError>,
    admission: &'static ProcessAdmission,
    submissions: &AtomicUsize,
    producers: Arc<AtomicUsize>,
) -> Result<(), SubmitError> {
    submissions.fetch_add(1, Ordering::AcqRel);
    reservation?.submit_fixture(
        admission,
        component_provider,
        move |config, provider, control| {
            producers.fetch_add(1, Ordering::AcqRel);
            let mut producer =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            drive_invocation_with(config, provider, control, &mut producer)
        },
        Hooks::none(),
    )
}

/// Drain unexpected work in this exclusively owned case slot outside entered Tokio.
/// # Errors
/// Preserve unavailable/unknown custody and actual join/take refusal as setup failures.
/// # Panics
/// The existing actual collector checks joined one-take custody after it returns.
fn drain_facade_observation(
    slot: &'static WorkerSlot,
    observation: Observation,
) -> Result<(), Failure> {
    match observation {
        Observation::Running(_) => {
            collect(slot)?;
        }
        Observation::Joined => {
            slot.take_fixture_result().map_err(|_| Failure::Control)?;
        }
        Observation::Unused | Observation::Taken | Observation::NotSubmitted(_) => {}
        Observation::Busy | Observation::Joining | Observation::Control | Observation::TimedOut => {
            return Err(Failure::Control);
        }
    }
    Ok(())
}

/// The actual synchronous facade refuses entered context before any adapter work.
/// Its same slot/admission then completes a genuine successful protected Script neighbor.
/// # Errors
/// Preserve checked input, runtime, actual unexpected-work drain and genuine Script failures.
/// # Panics
/// Drain unexpected work outside Tokio before asserting the no-submission boundary.
#[test]
fn synchronous_facade_refuses_entered_context_before_submission_then_same_slot_succeeds()
-> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let refused_config = Arc::downgrade(&config.lifetime);
    let submissions = Arc::new(AtomicUsize::new(0));
    let producers = Arc::new(AtomicUsize::new(0));
    let submitted = Arc::clone(&submissions);
    let produced = Arc::clone(&producers);
    let refused = runtime()?.block_on(async {
        run_synchronously_with(config, &SLOT, None, move |slot, prepared| {
            submit_facade_script(slot, prepared, &ADMISSION, &submitted, produced)
        })
    });
    let after_refusal = SLOT.observer().poll_until(Instant::now() + WAIT);
    // A moved/removed facade guard may have admitted real work. Drain outside Tokio
    // before the semantic assertion, without substituting a result or resetting custody.
    drain_facade_observation(&SLOT, after_refusal)?;
    assert_eq!(
        submissions.load(Ordering::Acquire),
        0,
        "KE-FACADE-01-no-submission-before-context-refusal"
    );
    assert_eq!(
        producers.load(Ordering::Acquire),
        0,
        "KE-FACADE-01-no-producer-before-context-refusal"
    );
    assert!(
        matches!(refused, Err(RunFailed::CallerContext)),
        "KE-FACADE-01-distinct-caller-context-refusal"
    );
    assert_eq!(after_refusal, Observation::Unused);
    assert_eq!(refused_config.strong_count(), 0);

    let config = Config::from_arguments(
        vec![
            "127.0.0.1:4460".into(),
            "Time.Example".into(),
            "--protected-datagram".into(),
        ]
        .into_iter(),
    )?;
    let completed_config = Arc::downgrade(&config.lifetime);
    let submitted = Arc::clone(&submissions);
    let produced = Arc::clone(&producers);
    let completed = run_synchronously_with(config, &SLOT, None, move |slot, prepared| {
        submit_facade_script(slot, prepared, &ADMISSION, &submitted, produced)
    });
    let after_completion = SLOT.observer().poll_until(Instant::now() + WAIT);
    // Keep cleanup explicit if a faulty facade returns before its actual job joins.
    drain_facade_observation(&SLOT, after_completion)?;
    let completion = completed.map_err(|_| Failure::Control)?;
    let summary: &Summary = completion.summary();
    assert!(summary.transmitted);
    assert_eq!((summary.cookies, summary.cookie_bytes), (1, 12));
    assert_eq!(submissions.load(Ordering::Acquire), 1);
    assert_eq!(producers.load(Ordering::Acquire), 1);
    assert_eq!(after_completion, Observation::Taken);
    assert_eq!(completed_config.strong_count(), 0);
    assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
    Ok(())
}

/// Project a pre-start refusal before any operation or observer cleanup can occur.
/// # Errors
/// Refuse a successful projection in a pre-start failure specimen.
/// # Panics
/// Fail if the original outer label is obscured or cleanup/history is invented.
fn assert_prestart_report(
    observed: Result<ObservedInvocation, ObserverStartError>,
    expected: (&str, &str),
) -> Result<(), Failure> {
    let Err(failure) = SourceProtectedProbeReport::from_observed(observed) else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.labels(), expected);
    assert_eq!(
        (
            failure.primary_labels(),
            failure.cleanup_labels(),
            failure.admission_cleanup_labels()
        ),
        (None, None, None)
    );
    assert!(failure.source_policy_error().is_none());
    assert!(failure.retained_configuration().is_none());
    assert!(!failure.power_stop_failed());
    assert_eq!(failure.power_unregistration_error(), None);
    Ok(())
}

/// A failed power subscription refuses the actual submission adapter.
/// # Errors
/// Preserve checked setup and explicit draining if the facade unexpectedly submits.
/// # Panics
/// Fail if refusal invokes the adapter or spends the original process admission.
#[test]
fn observed_facade_registration_failure_refuses_submission() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let submissions: AtomicUsize = AtomicUsize::new(0);
    let producers: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let registrations: Cell<usize> = Cell::new(0);
    let entered_config: Config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let entered: Result<ObservedInvocation, ObserverStartError> = runtime()?.block_on(async {
        run_observing(
            entered_config,
            &SLOT,
            |_: StopHandle| {
                registrations.set(1);
                Err::<fn() -> Result<(), NonZeroU32>, ()>(())
            },
            |reservation| {
                submit_reserved_facade_script(
                    Ok(reservation),
                    &ADMISSION,
                    &submissions,
                    Arc::clone(&producers),
                )
            },
        )
    });
    assert!(matches!(
        entered,
        Err(ObserverStartError::Preparation(RunFailed::CallerContext))
    ));
    assert_prestart_report(entered, ("caller-context", "entered-runtime"))?;
    assert_eq!(registrations.get(), 0);
    let config: Config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let competing_config: Config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let result: Result<ObservedInvocation, ObserverStartError> = run_observing(
        config,
        &SLOT,
        |_: StopHandle| {
            assert_eq!(SLOT.sealed_count(), Ok(0));
            assert_eq!(
                SLOT.observer().poll_until(Instant::now() + WAIT),
                Observation::Busy
            );
            let competing: Result<ObservedInvocation, ObserverStartError> = run_observing(
                competing_config,
                &SLOT,
                |_: StopHandle| {
                    registrations.set(2);
                    Err::<fn() -> Result<(), NonZeroU32>, ()>(())
                },
                |_| Err(SubmitError::Control),
            );
            assert!(matches!(
                competing,
                Err(ObserverStartError::Preparation(RunFailed::Submission(
                    SubmitError::Busy
                )))
            ));
            assert!(assert_prestart_report(competing, ("worker-submission", "busy")).is_ok());
            assert_eq!(registrations.get(), 0);
            assert_eq!(SLOT.collect(), Err(CollectError::Busy));
            assert_eq!(submissions.load(Ordering::Acquire), 0);
            Err::<fn() -> Result<(), NonZeroU32>, ()>(())
        },
        |reservation| {
            submit_reserved_facade_script(Ok(reservation), &ADMISSION, &submissions, producers)
        },
    );
    let state: Observation = SLOT.observer().poll_until(Instant::now() + WAIT);
    drain_facade_observation(&SLOT, state)?;
    assert!(matches!(result, Err(ObserverStartError::Registration)));
    assert_prestart_report(
        Err(ObserverStartError::Registration),
        ("power-registration", "unavailable"),
    )?;
    assert_managed_registration_refusal(result)?;
    let mut diagnostic: Vec<u8> = Vec::new();
    output::write_power_registration_failure(&mut diagnostic).map_err(|_| Failure::Control)?;
    assert_eq!(diagnostic, b"scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=power-registration cause=unavailable retirement_confirmed=0\n");
    assert_eq!(submissions.load(Ordering::Acquire), 0);
    assert_eq!(state, Observation::Unused);
    assert!(ADMISSION.claim().is_ok());
    Ok(())
}

/// Preserve the actual observer refusal at the successor consumer boundary.
/// # Errors
/// Report a false successful projection of a failed registration.
/// # Panics
/// Fail if the projection invents operation, cleanup or retained reply facts.
fn assert_managed_registration_refusal(
    observed: Result<ObservedInvocation, ObserverStartError>,
) -> Result<(), Failure> {
    let Err(failure): Result<ManagedProtectedReport, SourceProtectedProbeFailure> =
        ManagedProtectedReport::from_observed(observed)
    else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.labels(), ("power-registration", "unavailable"));
    assert_eq!(
        (
            failure.primary_labels(),
            failure.cleanup_labels(),
            failure.admission_cleanup_labels()
        ),
        (None, None, None)
    );
    assert!(failure.source_policy_error().is_none());
    assert!(failure.retained_configuration().is_none());
    assert_eq!(failure.power_unregistration_error(), None);
    assert!(!failure.power_stop_failed());
    assert!(failure.retained_first().is_none());
    assert_eq!(failure.retained_first_nak_at(), None);
    Ok(())
}

/// An already elapsed owner cutoff refuses before the slot or observer is used.
/// # Errors
/// Preserve checked setup and a missing refusal at the actual report boundary.
/// # Panics
/// Fail if an expired plan reaches reservation, registration or submission.
#[test]
fn observed_managed_cutoff_refuses_preparation_before_reservation() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    let now: Instant = Instant::now();
    let earlier: Instant = now
        .checked_sub(Duration::from_millis(50))
        .ok_or(Failure::Deadline)?;
    let (config, _source, _authority): (Config, crate::SourceHandle, crate::SourcePolicyAuthority) =
        managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(8))?;
    let lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let registered: Cell<bool> = Cell::new(false);
    let submitted: Cell<bool> = Cell::new(false);
    let observed: Result<ObservedInvocation, ObserverStartError> = run_observing_with_cutoff(
        config,
        Some(now),
        &SLOT,
        |_: StopHandle| {
            registered.set(true);
            Ok(|| Ok(()))
        },
        |_: SubmissionReservation| {
            submitted.set(true);
            Err(SubmitError::Control)
        },
    );
    assert!(
        !registered.get() && !submitted.get(),
        "expired owner entered the observer path"
    );
    assert!(matches!(
        &observed,
        Err(ObserverStartError::Preparation(RunFailed::Preparation(actual)))
            if *actual == failed(Failure::Deadline)
    ));
    let Err(failure) = ManagedProtectedReport::from_observed(observed) else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.labels(), ("currentness", "deadline"));
    assert_eq!(failure.power_unregistration_error(), None);
    assert!(!failure.power_stop_failed());
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Unused
    );
    assert_eq!(lifetime.strong_count(), 0);
    Ok(())
}

/// Refuse a once-valid plan that reaches registration after its original cutoff.
/// # Errors
/// Preserve fixture admission and unexpected report failures.
/// # Panics
/// Fail if expired work registers or submits, or its reservation blocks a healthy invocation.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn observed_managed_cutoff_refuses_expired_reservation_before_registration() -> Result<(), Failure>
{
    use crate::ManagedProtectedTerminal;
    use crate::nts_ke_experiment::IoPhase;

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let cutoff: Instant = Instant::now();
    let origin: Instant = cutoff.checked_sub(WAIT).ok_or(Failure::Deadline)?;
    let (config, _, _) =
        managed_attempt_config(origin, Duration::from_millis(4), Duration::from_millis(8))?;
    let control: Control = Control::clamped(origin, cutoff)?;
    assert!(
        control
            .guard()?
            .remaining(IoPhase::Handshake, origin)
            .is_ok()
    );
    let prepared: PreparedInvocation = PreparedInvocation::checked_fixture(config, control);
    let reservation: SubmissionReservation =
        SLOT.try_reserve(prepared).map_err(|_| Failure::Control)?;
    assert_eq!(SLOT.collect(), Err(CollectError::Busy));

    let registrations: Cell<usize> = Cell::new(0);
    let submissions: Cell<usize> = Cell::new(0);
    let observed: Result<ObservedInvocation, ObserverStartError> = run_reserved_observing(
        reservation,
        |_: StopHandle| {
            registrations.set(registrations.get() + 1);
            Ok(|| Ok(()))
        },
        |_: SubmissionReservation| {
            submissions.set(submissions.get() + 1);
            Err(SubmitError::Control)
        },
    );
    assert_eq!(
        registrations.get(),
        0,
        "expired reservation registered its observer"
    );
    assert_eq!(submissions.get(), 0, "expired reservation submitted work");
    assert!(matches!(
        observed,
        Err(ObserverStartError::Preparation(RunFailed::Preparation(actual)))
            if actual == failed(Failure::Deadline)
    ));
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Unused
    );

    let (config, _, _) =
        managed_attempt_config(origin, Duration::from_millis(4), Duration::from_millis(8))?;
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let closes: Cell<usize> = Cell::new(0);
    let entries: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let observed: ObservedInvocation = run_observing_with_cutoff(
        config,
        Some(cutoff),
        &SLOT,
        |_: StopHandle| {
            registrations.set(registrations.get() + 1);
            Ok(|| {
                closes.set(closes.get() + 1);
                Ok(())
            })
        },
        |reservation: SubmissionReservation| {
            submissions.set(submissions.get() + 1);
            submit_managed_cutoff_worker(&SLOT, reservation, &ADMISSION, Arc::clone(&entries), None)
        },
    )
    .map_err(|_| Failure::Control)?;
    let report: ManagedProtectedReport =
        ManagedProtectedReport::from_observed(Ok(observed)).map_err(|_| Failure::Control)?;
    assert!(
        matches!(report.terminal(), ManagedProtectedTerminal::Restriction(restriction)
        if restriction.code() == "DENY" && restriction.authenticated())
    );
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Taken
    );
    assert_eq!(registrations.get(), 1);
    assert_eq!(submissions.get(), 1);
    assert_eq!(entries.load(Ordering::Acquire), 1);
    assert_eq!(closes.get(), 1);
    Ok(())
}

/// Carry the cutoff through submission, actual startup and the observer close.
/// The timely neighbor applies a genuine managed restriction in the same worker route.
/// # Errors
/// Preserve setup, submission and unexpected joined-result failures.
/// # Panics
/// Fail if delayed startup admits a producer, loses its join or reports a policy effect.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn observed_managed_cutoff_survives_worker_start_and_join() -> Result<(), Failure> {
    use crate::{
        ManagedProtectedTerminal, SourceHandle, SourcePolicyAuthority, SourcePolicySnapshot,
    };
    use std::net::SocketAddr;

    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for ((slot, admission), delayed) in SLOTS.iter().zip(&ADMISSIONS).zip([true, false]) {
        let earlier: Instant = Instant::now()
            .checked_sub(Duration::from_millis(50))
            .ok_or(Failure::Deadline)?;
        let (config, source, _authority): (Config, SourceHandle, SourcePolicyAuthority) =
            managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(8))?;
        let original: crate::SourceConfigurationSnapshot = source
            .configuration_snapshot()
            .map_err(Failure::SourcePolicy)?
            .ok_or(Failure::Control)?;
        let remote: SocketAddr = SocketAddr::new(config.peer.ip(), 123);
        let before: SourcePolicySnapshot = source
            .policy_snapshot(remote)
            .map_err(Failure::SourcePolicy)?;
        let lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
        let producer_entries: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let entries: Arc<AtomicUsize> = Arc::clone(&producer_entries);
        let closes: Cell<usize> = Cell::new(0);
        let window: Duration = if delayed {
            Duration::from_millis(500)
        } else {
            WAIT
        };
        let cutoff: Instant = Instant::now()
            .checked_add(window)
            .ok_or(Failure::Deadline)?;
        let observed: Result<ObservedInvocation, ObserverStartError> = run_observing_with_cutoff(
            config,
            Some(cutoff),
            slot,
            |stop: StopHandle| {
                let closes: &Cell<usize> = &closes;
                Ok(move || {
                    assert_eq!(
                        slot.observer().poll_until(Instant::now() + WAIT),
                        Observation::Taken
                    );
                    assert_eq!(stop.request_stop(), Ok(StopDisposition::Latched));
                    assert_eq!(stop.request_stop(), Ok(StopDisposition::AlreadyLatched));
                    closes.set(closes.get() + 1);
                    Err(NonZeroU32::MIN)
                })
            },
            |reservation: SubmissionReservation| {
                submit_managed_cutoff_worker(
                    slot,
                    reservation,
                    admission,
                    entries,
                    delayed.then_some(cutoff),
                )
            },
        );
        let state: Observation = slot.observer().poll_until(Instant::now() + WAIT);
        drain_facade_observation(slot, state)?;
        assert_eq!(state, Observation::Taken);
        assert_eq!(closes.get(), 1);
        assert_eq!(lifetime.strong_count(), 0);
        assert_eq!(
            producer_entries.load(Ordering::Acquire),
            usize::from(!delayed)
        );
        let after: SourcePolicySnapshot = source
            .policy_snapshot(remote)
            .map_err(Failure::SourcePolicy)?;
        let report: ManagedProtectedReport =
            ManagedProtectedReport::from_observed(observed).map_err(|_| Failure::Control)?;
        assert!(report.configuration().same_configuration(&original));
        if delayed {
            confirm_unstarted_deadline(&report)?;
            assert_eq!(after.source().revision(), before.source().revision());
            assert_eq!(after.endpoint().revision(), before.endpoint().revision());
            assert!(admission.claim().is_ok());
        } else {
            assert!(
                matches!(report.terminal(), ManagedProtectedTerminal::Restriction(restriction)
                if restriction.code() == "DENY" && restriction.authenticated())
            );
            assert_eq!(report.power_unregistration_error(), Some(NonZeroU32::MIN));
            assert!(after.source().refused() && after.endpoint().refused());
            assert!(matches!(admission.claim(), Err(Failure::ProcessUsed)));
        }
    }
    Ok(())
}

/// Confirm the refused terminal report of the actual joined, unstarted worker.
/// # Errors
/// Refuse a result that does not carry the original deadline disposition.
/// # Panics
/// Fail if expiry loses observer cleanup or invents protected work or history.
#[cfg(any(windows, target_os = "linux"))]
fn confirm_unstarted_deadline(report: &ManagedProtectedReport) -> Result<(), Failure> {
    let crate::ManagedProtectedTerminal::Refused(failure) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.labels(), ("currentness", "deadline"));
    assert_eq!(failure.primary_labels(), Some(("currentness", "deadline")));
    assert_eq!(failure.cleanup_labels(), None);
    assert_eq!(failure.admission_cleanup_labels(), None);
    assert!(!failure.power_stop_failed());
    assert_eq!(failure.power_unregistration_error(), Some(NonZeroU32::MIN));
    assert_eq!(report.power_unregistration_error(), Some(NonZeroU32::MIN));
    assert!(report.first().is_none() && report.first_nak_at().is_none());
    assert_eq!(report.remaining_association_work(), None);
    assert_eq!(
        (
            report.attempted_sends(),
            report.fully_submitted_sends(),
            report.remaining_driver_work()
        ),
        (0, 0, 64)
    );
    Ok(())
}

/// Spawn the actual managed worker, optionally holding its startup through expiry.
/// # Errors
/// Preserve submission refusal. Report a missing worker entry or lost release as fixture failure.
/// # Panics
/// Fail if the held worker exposes a joined result before release.
#[cfg(any(windows, target_os = "linux"))]
fn submit_managed_cutoff_worker(
    slot: &'static WorkerSlot,
    reservation: SubmissionReservation,
    admission: &'static ProcessAdmission,
    entries: Arc<AtomicUsize>,
    hold_until: Option<Instant>,
) -> Result<(), SubmitError> {
    let mut hooks: Hooks = Hooks::none();
    let hold: Option<(Instant, Gate)> = hold_until.map(|cutoff: Instant| {
        let (pause, gate): (Box<dyn FnOnce() + Send>, Gate) = owner_gate();
        hooks.before_start = Some(pause);
        (cutoff, gate)
    });
    reservation.submit_bounded_successor_fixture(
        admission,
        component_provider,
        move |config, provider, control, writer| {
            entries.fetch_add(1, Ordering::AcqRel);
            let mut producer: ScriptProducer<'_> =
                ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
            producer.managed_initial_control = Some(ProtectedControlKind::Deny);
            drive_successor_fixture(config, provider, control, &mut producer, writer)
        },
        hooks,
    )?;
    if let Some((cutoff, gate)) = hold {
        gate.wait(slot).map_err(|_| SubmitError::Control)?;
        assert!(matches!(
            slot.take_for_receiving(),
            Err(CollectError::NotReady)
        ));
        std::thread::sleep(cutoff.saturating_duration_since(Instant::now()));
        assert!(Instant::now() >= cutoff);
        assert_eq!(
            slot.observer().poll_until(Instant::now() + WAIT),
            Observation::Running(false)
        );
        gate.release().map_err(|_| SubmitError::Control)?;
    }
    Ok(())
}

/// Deliver an event during subscription through the real facade's stop endpoint.
/// # Errors
/// Preserve checked setup and an unexpected facade failure.
/// # Panics
/// Fail if event delivery enters a producer, spends admission or loses Cancelled.
#[test]
fn observed_facade_early_event_cancels_the_original_worker() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let config: Config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let submissions: AtomicUsize = AtomicUsize::new(0);
    let producers: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let observer_closed: Cell<bool> = Cell::new(false);
    let observed: ObservedInvocation = run_observing(
        config,
        &SLOT,
        |stop| {
            assert_eq!(stop.request_stop(), Ok(StopDisposition::Latched));
            Ok(|| {
                observer_closed.set(true);
                Err(NonZeroU32::MIN)
            })
        },
        |reservation| {
            submit_reserved_facade_script(
                Ok(reservation),
                &ADMISSION,
                &submissions,
                Arc::clone(&producers),
            )
        },
    )
    .map_err(|_| Failure::Control)?;
    assert!(
        matches!(&observed.result, Err(RunFailed::Operation(actual)) if *actual == failed(Failure::Cancelled))
    );
    assert!(observer_closed.get() && !observed.cleanup.stop_failed);
    assert_eq!(observed.cleanup.unregistration_error, Some(NonZeroU32::MIN));
    let mut diagnostic: Vec<u8> = Vec::new();
    let mut completed: Vec<u8> = Vec::new();
    assert!(!write_observed_run(
        observed,
        &mut completed,
        &mut diagnostic
    ));
    assert_eq!(completed, [0_u8; 0]);
    assert_eq!(diagnostic, concat!(
        "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=currentness cause=cancelled cleanup_stage=none cleanup_cause=none admission_stage=none admission_cause=none\n",
        "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=power-cleanup stop_failed=0 unregistration_failed=1\n"
    ).as_bytes());
    assert_eq!(submissions.load(Ordering::Acquire), 1);
    assert_eq!(producers.load(Ordering::Acquire), 0);
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Taken
    );
    assert!(ADMISSION.claim().is_ok());
    Ok(())
}

/// A normal protected result remains historical through late stop and failed close.
/// # Errors
/// Preserve checked setup, facade and observed late-stop failure.
/// # Panics
/// Fail if close precedes the actual joined take or changes the original history.
#[test]
fn observed_facade_late_event_preserves_joined_protected_result() -> Result<(), Failure> {
    /// Consumer of the same genuinely joined probe result.
    enum Consumer {
        /// Output to an accepting diagnostic and result writer.
        Output,
        /// Output to a writer that cannot retain the result bytes.
        UnwritableOutput,
        /// Present the probe to the distinct public successor report.
        ManagedSuccessor,
    }

    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static ADMISSIONS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    let cases: [(bool, Consumer); 4] = [
        (false, Consumer::Output),
        (true, Consumer::Output),
        (false, Consumer::UnwritableOutput),
        (true, Consumer::ManagedSuccessor),
    ];
    for ((slot, admission), (late_event, consumer)) in SLOTS.iter().zip(&ADMISSIONS).zip(cases) {
        let config: Config = Config::from_arguments(
            [
                "127.0.0.1:4460".into(),
                "Time.Example".into(),
                "--protected-datagram".into(),
            ]
            .into_iter(),
        )?;
        let submissions: AtomicUsize = AtomicUsize::new(0);
        let producers: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let observed: ObservedInvocation = run_observing(
            config,
            slot,
            |stop| {
                Ok(move || {
                    assert_eq!(
                        slot.observer().poll_until(Instant::now() + WAIT),
                        Observation::Taken
                    );
                    if late_event {
                        assert_eq!(stop.request_stop(), Ok(StopDisposition::Latched));
                        Err(NonZeroU32::MIN)
                    } else {
                        Ok(())
                    }
                })
            },
            |reservation| {
                submit_reserved_facade_script(
                    Ok(reservation),
                    admission,
                    &submissions,
                    Arc::clone(&producers),
                )
            },
        )
        .map_err(|_| Failure::Control)?;
        let Ok(ReceivedInvocation::Probe(completion)) = &observed.result else {
            return Err(Failure::Control);
        };
        let summary: &Summary = completion.summary();
        assert!(summary.transmitted);
        assert_eq!((summary.cookies, summary.cookie_bytes), (1, 12));
        assert_eq!(submissions.load(Ordering::Acquire), 1);
        assert_eq!(producers.load(Ordering::Acquire), 1);
        assert_eq!(
            observed.cleanup.unregistration_error,
            late_event.then_some(NonZeroU32::MIN)
        );
        assert!(!observed.cleanup.stop_failed);
        if matches!(consumer, Consumer::ManagedSuccessor) {
            assert_wrong_managed_mode(observed)?;
            continue;
        }
        let mut diagnostic: Vec<u8> = Vec::new();
        if matches!(consumer, Consumer::UnwritableOutput) {
            let mut rejected: [u8; 0] = [];
            let mut sink = std::io::Cursor::new(rejected.as_mut_slice());
            assert!(!write_observed_run(observed, &mut sink, &mut diagnostic));
        } else {
            let mut completed: Vec<u8> = Vec::new();
            assert_eq!(
                write_observed_run(observed, &mut completed, &mut diagnostic),
                !late_event
            );
            assert!(completed.starts_with(b"scope=engine-ke-prototype eligible=0 fresh_sync=0 completed=1 cookies=1 cookie_bytes=12 "));
        }
        if late_event {
            assert_eq!(diagnostic, b"scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=power-cleanup stop_failed=0 unregistration_failed=1\n");
        } else {
            assert_eq!(diagnostic, [0_u8; 0]);
        }
    }
    Ok(())
}

/// The successor projection refuses a joined probe and preserves its close failure.
/// # Errors
/// Report unexpected successful projection of another operation mode.
/// # Panics
/// Fail if refusal obscures the exact close status or invents successor history.
fn assert_wrong_managed_mode(observed: ObservedInvocation) -> Result<(), Failure> {
    let Err(failure): Result<ManagedProtectedReport, SourceProtectedProbeFailure> =
        ManagedProtectedReport::from_observed(Ok(observed))
    else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.labels(), ("currentness", "control"));
    assert_eq!(failure.primary_labels(), Some(("currentness", "control")));
    assert_eq!(failure.power_unregistration_error(), Some(NonZeroU32::MIN));
    assert!(!failure.power_stop_failed());
    assert!(failure.retained_first().is_none());
    assert_eq!(failure.retained_first_nak_at(), None);
    Ok(())
}

/// Drive both real UDP legs under the actual checked config and one worker.
/// # Errors
/// Preserve the actual operation and cleanup outcome.
/// # Panics
/// Fail if the actual invocation initiates another KE, first leg or preview.
#[cfg(any(windows, target_os = "linux"))]
fn loopback_control_operation<'scope>(
    config: &'scope Config,
    provider: &'scope ProviderScope<'scope>,
    control: Control,
    first_receipt: crate::nts_ke_experiment::job::FirstReceiptWriter<'scope>,
    remote: std::net::SocketAddr,
    before_commit: super::LoopbackBeforeCommit,
    component_authentication_bracket: bool,
) -> Operation {
    let original_expiry: Instant = control.expiry;
    let mut producer: ScriptProducer<'_> =
        ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
    producer.managed_loopback = Some(remote);
    producer.synthetic_authentication_bracket = component_authentication_bracket;
    producer.before_loopback_commit = Some(before_commit);
    let result: Operation =
        drive_successor_fixture(config, provider, control, &mut producer, first_receipt);
    assert_eq!(
        (
            producer.establish_calls,
            producer.exchange_calls,
            producer.preview_calls
        ),
        (1, 1, 0)
    );
    assert!(matches!(
        producer.controls.as_slice(),
        [observed] if observed.expiry == original_expiry
    ));
    result
}

/// Prepare one checked window across both loopback legs.
///
/// A refused first reply can leave the request Pending while it waits for
/// another datagram. This fixture bounds that wait under its original deadline.
/// # Errors
/// Preserve deadline arithmetic and Control construction refusals.
#[cfg(any(windows, target_os = "linux"))]
fn prepare_managed_loopback(config: Config) -> Result<(PreparedInvocation, StopHandle), Failure> {
    let origin: Instant = Instant::now();
    let window: Duration = WAIT.checked_mul(2).ok_or(Failure::Deadline)?;
    let cutoff: Instant = origin.checked_add(window).ok_or(Failure::Deadline)?;
    let control: Control = Control::clamped(origin, cutoff)?;
    let stop: StopHandle = StopHandle {
        scope: Arc::clone(&control.stop_scope),
    };
    Ok((PreparedInvocation::checked_fixture(config, control), stop))
}

/// Submit the actual bounded first request and observe the sealed result after join.
/// # Errors
/// Preserve source admission, fixture, worker and joined operation refusal.
/// # Panics
/// Fail if the invocation admits another producer operation or loses its original facts.
#[cfg(any(windows, target_os = "linux"))]
fn run_initial_restriction(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    kind: ProtectedControlKind,
    replace_configuration: bool,
) -> Result<(), Failure> {
    use std::net::SocketAddr;

    use crate::{
        SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority, SourcePolicySnapshot,
        SourceScale,
    };

    let earlier: Instant = Instant::now()
        .checked_sub(Duration::from_millis(50))
        .ok_or(Failure::Deadline)?;
    let (config, source, mut authority): (Config, SourceHandle, SourcePolicyAuthority) =
        managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(16))?;
    let original: SourceConfigurationSnapshot = source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    let remote: SocketAddr = SocketAddr::new(config.peer.ip(), 123);
    let expect_denial: bool = kind != ProtectedControlKind::Rate && !replace_configuration;
    let denial_scope: Option<InitialDenialScope> = expect_denial
        .then(|| InitialDenialScope::capture(&authority, remote))
        .transpose()?;
    let (observe_retired, retired_rx): (
        Option<super::LoopbackBeforeCommit>,
        Receiver<SourcePolicySnapshot>,
    ) = initial_retirement_observer(&source, remote, expect_denial);
    let before: SourcePolicySnapshot = source
        .policy_snapshot(remote)
        .map_err(Failure::SourcePolicy)?;
    let config_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let expected: SourceConfigurationSnapshot = original.clone();
    let observed: Result<ReceivedInvocation, RunFailed> =
        run_joined_with(config, slot, None, |slot, prepared| {
            slot.try_reserve(prepared)?
                .submit_bounded_successor_fixture(
                    admission,
                    component_provider,
                    move |config, provider, control, writer| {
                        let mut producer: ScriptProducer<'_> = ScriptProducer::new(
                            config,
                            provider,
                            vec![Ok(())],
                            ExchangeCase::Healthy,
                        );
                        producer.managed_initial_control = Some(kind);
                        if replace_configuration {
                            producer.before_initial_control_commit = Some(Box::new(move || {
                                let replacement: SourceConfigurationSnapshot = authority
                                    .replace_source_scale(&expected, SourceScale::UnsmearedUtc)
                                    .map_err(Failure::SourcePolicy)?;
                                assert!(!replacement.same_configuration(&expected));
                                Ok(())
                            }));
                        } else {
                            producer.before_initial_control_commit = observe_retired;
                        }
                        let outcome: Operation = drive_successor_fixture(
                            config,
                            provider,
                            control,
                            &mut producer,
                            writer,
                        );
                        assert_eq!((producer.establish_calls, producer.exchange_calls), (1, 1));
                        outcome
                    },
                    Hooks::none(),
                )
        });
    let report: ManagedProtectedReport =
        ManagedProtectedReport::from_observed(Ok(ObservedInvocation {
            result: observed,
            cleanup: crate::nts_ke_experiment::PowerObserverCleanup::default(),
        }))
        .map_err(|_| Failure::Control)?;
    let after: SourcePolicySnapshot = assert_initial_restriction_policy(
        &report,
        &before,
        &source,
        &original,
        remote,
        kind,
        replace_configuration,
    )?;
    if let Some(denial_scope) = denial_scope {
        let retired: SourcePolicySnapshot = retired_rx.try_recv().map_err(|_| Failure::Control)?;
        denial_scope.verify(remote, &retired, &after)?;
    }
    assert_eq!(config_lifetime.strong_count(), 0);
    assert_eq!(
        slot.observer().poll_until(Instant::now() + WAIT),
        Observation::Taken
    );
    Ok(())
}

/// Capture one retired send before a selected denial reaches the policy owner.
#[cfg(any(windows, target_os = "linux"))]
fn initial_retirement_observer(
    source: &crate::SourceHandle,
    remote: std::net::SocketAddr,
    observe: bool,
) -> (
    Option<super::LoopbackBeforeCommit>,
    Receiver<crate::SourcePolicySnapshot>,
) {
    use crate::{SourceHandle, SourcePolicySnapshot};

    let (tx, rx): (
        SyncSender<SourcePolicySnapshot>,
        Receiver<SourcePolicySnapshot>,
    ) = sync_channel(1);
    let source: SourceHandle = source.clone();
    let publish: super::LoopbackBeforeCommit = Box::new(move || {
        let retired: SourcePolicySnapshot = source
            .policy_snapshot(remote)
            .map_err(Failure::SourcePolicy)?;
        tx.try_send(retired).map_err(|_| Failure::Control)
    });
    (observe.then_some(publish), rx)
}

/// Check the original joined decision and return the observed live policy records.
/// # Errors
/// Preserve an unexpected result path or an unrepresentable observed floor.
/// # Panics
/// Fail if the joined history, receive debits or live restriction differ.
#[cfg(any(windows, target_os = "linux"))]
fn assert_initial_restriction_policy(
    report: &ManagedProtectedReport,
    before: &crate::SourcePolicySnapshot,
    source: &crate::SourceHandle,
    original: &crate::SourceConfigurationSnapshot,
    remote: std::net::SocketAddr,
    kind: ProtectedControlKind,
    replaced: bool,
) -> Result<crate::SourcePolicySnapshot, Failure> {
    use crate::{ManagedProtectedTerminal, SourceConfigurationSnapshot, SourcePolicySnapshot};

    let after: SourcePolicySnapshot = source
        .policy_snapshot(remote)
        .map_err(Failure::SourcePolicy)?;
    let current: SourceConfigurationSnapshot = source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    assert!(report.configuration().same_configuration(original));
    assert_eq!(
        report.configuration().same_configuration(&current),
        !replaced
    );
    assert!(report.first().is_none());
    assert!(report.first_nak_at().is_none());
    assert_eq!(
        (report.attempted_sends(), report.fully_submitted_sends()),
        (1, 1)
    );
    assert_eq!(
        report.remaining_association_work(),
        Some((31, 28, 131_072 - 84 - 84 - 124 - 124))
    );
    match (replaced, report.terminal()) {
        (true, ManagedProtectedTerminal::Refused(failure)) => {
            assert_eq!(
                failure.source_policy_error(),
                Some(crate::SourcePolicyError::ConfigurationChanged)
            );
            assert_eq!(after.source().interval(), Duration::from_millis(4));
            assert_eq!(after.endpoint().interval(), Duration::from_millis(8));
        }
        (false, ManagedProtectedTerminal::Restriction(control)) => {
            let expected_code: &str = match kind {
                ProtectedControlKind::Rate => "RATE",
                ProtectedControlKind::Deny => "DENY",
                ProtectedControlKind::Restrict => "RSTR",
            };
            assert_eq!(control.code(), expected_code);
            assert!(control.authenticated());
            assert_eq!((control.remote(), control.serial()), (remote, 1));
            assert!(control.configuration().same_configuration(original));
            if kind == ProtectedControlKind::Rate {
                let source_interval: Duration = Duration::from_millis(8);
                let endpoint_interval: Duration = Duration::from_millis(16);
                assert_eq!(after.source().interval(), source_interval);
                assert_eq!(after.endpoint().interval(), endpoint_interval);
                assert_eq!(
                    after.source().floor(),
                    control.decided_at().checked_add(source_interval)
                );
                assert_eq!(
                    after.endpoint().floor(),
                    control.decided_at().checked_add(endpoint_interval)
                );
            } else {
                assert_eq!(after.source().interval(), Duration::from_millis(4));
                assert_eq!(after.endpoint().interval(), Duration::from_millis(8));
            }
        }
        _ => return Err(Failure::Control),
    }
    let expected_revision_change: u64 = if replaced { 1 } else { 2 };
    for (before, after) in [
        (before.source(), after.source()),
        (before.endpoint(), after.endpoint()),
    ] {
        assert_eq!(
            after.refused(),
            !replaced && kind != ProtectedControlKind::Rate
        );
        assert!(!after.unavailable());
        assert!(after.floor() > before.floor());
        assert_eq!(
            after.revision().checked_sub(before.revision()),
            Some(expected_revision_change)
        );
    }
    Ok(after)
}

/// Retain the records that must survive the original send and initial denial.
#[cfg(any(windows, target_os = "linux"))]
struct InitialDenialScope {
    /// Actual second source of the same policy owner.
    alias: crate::SourceHandle,
    /// Already-bound endpoint on the same IP with a different port.
    other_remote: std::net::SocketAddr,
    /// Alias source record before worker entry.
    alias_source: crate::SourceRestrictionSnapshot,
    /// Distinct endpoint record before worker entry.
    other_endpoint: crate::SourceRestrictionSnapshot,
}

#[cfg(any(windows, target_os = "linux"))]
impl InitialDenialScope {
    /// Bind the untouched neighbor and capture both original records.
    /// # Errors
    /// Preserve genuine binding and snapshot failure.
    fn capture(
        authority: &crate::SourcePolicyAuthority,
        remote: std::net::SocketAddr,
    ) -> Result<Self, Failure> {
        use crate::{SourceHandle, SourcePolicySnapshot};

        let other_remote: std::net::SocketAddr = std::net::SocketAddr::new(remote.ip(), 124);
        let alias: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
        let _other_binding: crate::source_policy::SourceBinding =
            alias.bind(other_remote).map_err(Failure::SourcePolicy)?;
        let shared: SourcePolicySnapshot = alias
            .policy_snapshot(remote)
            .map_err(Failure::SourcePolicy)?;
        let other: SourcePolicySnapshot = alias
            .policy_snapshot(other_remote)
            .map_err(Failure::SourcePolicy)?;
        Ok(Self {
            alias,
            other_remote,
            alias_source: *shared.source(),
            other_endpoint: *other.endpoint(),
        })
    }

    /// Compare retired send floors and exact shared and untouched records.
    /// # Errors
    /// Preserve readback refusal from the original policy cell.
    /// # Panics
    /// Fail if a denial changes either floor or spreads beyond direct records.
    fn verify(
        &self,
        remote: std::net::SocketAddr,
        retired: &crate::SourcePolicySnapshot,
        applied: &crate::SourcePolicySnapshot,
    ) -> Result<(), Failure> {
        use crate::SourcePolicySnapshot;

        assert!(!retired.source().refused() && !retired.source().unavailable());
        assert!(!retired.endpoint().refused() && !retired.endpoint().unavailable());
        assert_eq!(applied.source().floor(), retired.source().floor());
        assert_eq!(applied.endpoint().floor(), retired.endpoint().floor());
        let shared: SourcePolicySnapshot = self
            .alias
            .policy_snapshot(remote)
            .map_err(Failure::SourcePolicy)?;
        let other: SourcePolicySnapshot = self
            .alias
            .policy_snapshot(self.other_remote)
            .map_err(Failure::SourcePolicy)?;
        assert_same_initial_record(shared.source(), &self.alias_source);
        assert_same_initial_record(shared.endpoint(), applied.endpoint());
        assert_same_initial_record(other.endpoint(), &self.other_endpoint);
        Ok(())
    }
}

/// Compare stored facts independently of the time of each readback.
/// # Panics
/// Fail if any stable restriction property differs.
#[cfg(any(windows, target_os = "linux"))]
fn assert_same_initial_record(
    actual: &crate::SourceRestrictionSnapshot,
    expected: &crate::SourceRestrictionSnapshot,
) {
    assert_eq!(actual.refused(), expected.refused());
    assert_eq!(actual.unavailable(), expected.unavailable());
    assert_eq!(actual.interval(), expected.interval());
    assert_eq!(actual.maximum_interval(), expected.maximum_interval());
    assert_eq!(actual.floor(), expected.floor());
    assert_eq!(actual.revision(), expected.revision());
}

/// Correlated-only and invalid controls spend receive work before initial authenticated RATE.
/// # Errors
/// Preserve actual fixture, operation or joined outcome refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn joined_initial_authenticated_rate_commits_without_successor() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_initial_restriction(&SLOT, &ADMISSION, ProtectedControlKind::Rate, false)
}

/// Apply an initial authenticated DENY to the exact source and endpoint.
/// # Errors
/// Preserve actual fixture, operation or joined outcome refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn joined_initial_authenticated_deny_commits_without_successor() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_initial_restriction(&SLOT, &ADMISSION, ProtectedControlKind::Deny, false)
}

/// Apply an initial authenticated RSTR to the exact source and endpoint.
/// # Errors
/// Preserve actual fixture, operation or joined outcome refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn joined_initial_authenticated_restrict_commits_without_successor() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_initial_restriction(&SLOT, &ADMISSION, ProtectedControlKind::Restrict, false)
}

/// A genuine first control cannot apply after its original policy revision is replaced.
/// # Errors
/// Preserve actual fixture, operation or joined outcome refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn joined_initial_authenticated_rate_refuses_replaced_definition() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_initial_restriction(&SLOT, &ADMISSION, ProtectedControlKind::Rate, true)
}

/// Terminal actions at the retired second reply's final policy boundary.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy)]
enum LoopbackSuccessor {
    /// A later ordinary authenticated reply completes the same pending request.
    ApplyOrdinary,
    /// Let the genuine retired DENY commit under the original authority.
    ApplyDeny,
    /// Replace the actual source revision before the DENY can commit.
    ReplaceConfiguration,
    /// Unwind the real worker before it records any terminal operation result.
    Unwind,
}

/// One controlled receiving input after both original ordinary receipts join.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy)]
enum LoopbackReceivingEvent {
    /// Preserve the joined job's original authority.
    None,
    /// Hold the actual policy cell only during the joined receiving decision.
    PolicyContended,
    /// Advance the live source definition while preserving its values.
    ReplaceConfiguration,
    /// Advance only the actual source restriction epoch while it remains available.
    ReenableSource,
    /// Advance only the actual endpoint restriction epoch while it remains available.
    ReenableEndpoint,
    /// Latch the original prepared invocation's Stop scope.
    Stop,
    /// Poison the original, still-unlatched Stop gate after actual join.
    StopPoisoned,
    /// Deliver the joined originals without a receiving context.
    WithoutContext,
    /// Observe the first receipt at its exact original commit.
    AtFirstCommit,
    /// Observe the first receipt one nanosecond before its original commit.
    BeforeFirstCommit,
    /// Observe both receipts one nanosecond before the original job cutoff.
    BeforeOriginalCutoff,
    /// Observe both receipts at the exact original job cutoff.
    AtOriginalCutoff,
}

/// Select the peer script and the receiving-side event independently.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy)]
struct LoopbackScenario {
    /// Action selected for the final transport commit.
    successor: LoopbackSuccessor,
    /// Whether the independently scripted peer sends its original NTS NAK.
    sends_nak: bool,
    /// Outside event after joined take and before receiving.
    receiving_event: LoopbackReceivingEvent,
    /// Attach a synthetic component bracket to test one association's two receipts.
    component_authentication_bracket: bool,
}

#[cfg(any(windows, target_os = "linux"))]
impl LoopbackScenario {
    /// Keep the original worker and peer scenario without a receiving-side event.
    const fn new(successor: LoopbackSuccessor, sends_nak: bool) -> Self {
        Self {
            successor,
            sends_nak,
            receiving_event: LoopbackReceivingEvent::None,
            component_authentication_bracket: true,
        }
    }

    /// Check the prescribed policy effects after both joins and the receiving event.
    /// # Errors
    /// Preserve refusal to inspect the original source or endpoint state.
    /// # Panics
    /// Fail if the observed restriction, revisions or original floors differ.
    fn assert_final_policy(
        self,
        source: &crate::SourceHandle,
        alias: &crate::SourceHandle,
        remote: std::net::SocketAddr,
    ) -> Result<(), Failure> {
        let deny_applied: bool = matches!(self.successor, LoopbackSuccessor::ApplyDeny);
        let revisions: [u64; 2] = match self.receiving_event {
            LoopbackReceivingEvent::ReenableSource => [4, 3],
            LoopbackReceivingEvent::ReenableEndpoint => [3, 4],
            LoopbackReceivingEvent::None
            | LoopbackReceivingEvent::PolicyContended
            | LoopbackReceivingEvent::ReplaceConfiguration
            | LoopbackReceivingEvent::Stop
            | LoopbackReceivingEvent::StopPoisoned
            | LoopbackReceivingEvent::WithoutContext
            | LoopbackReceivingEvent::AtFirstCommit
            | LoopbackReceivingEvent::BeforeFirstCommit
            | LoopbackReceivingEvent::BeforeOriginalCutoff
            | LoopbackReceivingEvent::AtOriginalCutoff => {
                if deny_applied {
                    [4, 4]
                } else {
                    [3, 3]
                }
            }
        };
        assert_loopback_policy(source, alias, remote, deny_applied, revisions)
    }
}

#[cfg(any(windows, target_os = "linux"))]
impl LoopbackSuccessor {
    /// Select the independently sealed first response sent by the loopback peer.
    const fn first_reply(self) -> &'static [u8] {
        use crate::nts_ke_experiment::response::fixtures;

        match self {
            Self::ApplyOrdinary => fixtures::LOOPBACK_FIRST_QUALITY_REPLY,
            Self::ApplyDeny => fixtures::LEAP_ANNOUNCED_REPLY,
            Self::ReplaceConfiguration | Self::Unwind => fixtures::LOOPBACK_DELETION_QUALITY_REPLY,
        }
    }
}

/// Count destruction of the opaque payload sealed by the actual unwind case.
#[cfg(any(windows, target_os = "linux"))]
static SUCCESSOR_UNWIND_DROPS: AtomicUsize = AtomicUsize::new(0);

/// Hold the actual terminal boundary and deliver the selected outside event.
/// The component controller observes and releases only this one boundary.
/// # Panics
/// The returned hook resumes the selected fixture unwind or fails if the
/// replacement retains the original revision.
#[cfg(any(windows, target_os = "linux"))]
fn loopback_successor_hook(
    successor: LoopbackSuccessor,
    mut authority: Option<crate::SourcePolicyAuthority>,
    original: crate::SourceConfigurationSnapshot,
    target: crate::KePreviewTarget,
) -> (super::LoopbackBeforeCommit, Gate) {
    let ((entered, release), gate) = producer_gate();
    let before_commit: super::LoopbackBeforeCommit = Box::new(move || {
        entered.send(()).map_err(|_| Failure::Control)?;
        release.recv_timeout(WAIT).map_err(|_| Failure::Control)?;
        match successor {
            LoopbackSuccessor::ApplyOrdinary | LoopbackSuccessor::ApplyDeny => {}
            LoopbackSuccessor::ReplaceConfiguration => {
                let replacement: crate::SourceConfigurationSnapshot = authority
                    .as_mut()
                    .ok_or(Failure::Control)?
                    .replace_ke_preview_configuration(
                        &original,
                        original.addresses().clone(),
                        target,
                    )
                    .map_err(Failure::SourcePolicy)?;
                assert_eq!(replacement.declared_scale(), original.declared_scale());
                assert!(!replacement.same_configuration(&original));
            }
            LoopbackSuccessor::Unwind => std::panic::resume_unwind(Box::new(Payload {
                drops: &SUCCESSOR_UNWIND_DROPS,
            })),
        }
        Ok(())
    });
    (before_commit, gate)
}

/// Wait for the actual finished hint without collecting or taking the worker.
/// # Errors
/// Refuse a watchdog timeout or any inapplicable custody phase.
#[cfg(any(windows, target_os = "linux"))]
fn wait_for_unjoined_successor(slot: &'static WorkerSlot) -> Result<(), Failure> {
    let deadline: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    loop {
        match slot.observer().poll_until(deadline) {
            Observation::Running(true) => return Ok(()),
            Observation::Running(false) | Observation::Busy => std::thread::yield_now(),
            _ => return Err(Failure::Control),
        }
    }
}

/// Observe the first history across normally and abnormally joined successors.
/// Both UDP legs share one original finite fixture window.
///
/// # Errors
/// Preserve checked setup and worker failure ahead of a separate peer failure.
/// # Panics
/// Fail if sent work, committed history, or the exact policy effect is lost.
#[cfg(any(windows, target_os = "linux"))]
fn run_managed_loopback_control(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    successor: LoopbackSuccessor,
) -> Result<(), Failure> {
    let mut point: u8 = 0;
    let measurement: Option<LoopbackMeasurement> = match successor {
        LoopbackSuccessor::ApplyDeny | LoopbackSuccessor::ReplaceConfiguration => {
            Some(LoopbackMeasurement {
                profile: valid_loopback_measurement_profile()?,
                // Keep the original scale equal to the replacement's default.
                scale: SourceScale::Unknown,
            })
        }
        LoopbackSuccessor::ApplyOrdinary | LoopbackSuccessor::Unwind => None,
    };
    run_managed_loopback_observing(
        slot,
        admission,
        LoopbackScenario::new(successor, true),
        measurement,
        move || {
            point = point.checked_add(1).ok_or(Failure::Control)?;
            Ok(point)
        },
        |_, [first, successor]: [LoopbackPeerLeg<u8>; 2]| {
            assert_eq!(
                [
                    first.received,
                    first.sending,
                    successor.received,
                    successor.sending
                ],
                [1, 2, 3, 4]
            );
            Ok(())
        },
    )
}

/// Bind the fixture to an ephemeral IPv4 loopback port with finite I/O deadlines.
/// # Errors
/// Preserve bind refusal and refuse a missing timeout or local address.
#[cfg(any(windows, target_os = "linux"))]
fn bind_managed_loopback_peer() -> Result<(std::net::UdpSocket, std::net::SocketAddr), Failure> {
    use crate::nts_ke_experiment::datagram::DatagramError;

    let peer: std::net::UdpSocket = std::net::UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
        .map_err(|error: std::io::Error| Failure::Datagram(DatagramError::Bind(error.kind())))?;
    peer.set_read_timeout(Some(WAIT))
        .map_err(|_| Failure::Control)?;
    peer.set_write_timeout(Some(WAIT))
        .map_err(|_| Failure::Control)?;
    let remote: std::net::SocketAddr = peer.local_addr().map_err(|_| Failure::Endpoint)?;
    Ok((peer, remote))
}

/// Explicit checked assumptions for one component observation.
#[cfg(any(windows, target_os = "linux"))]
struct LoopbackMeasurement {
    profile: ExperimentalProfile,
    scale: SourceScale,
}

/// Finite coherence allowance for the experimental loopback calculation.
#[cfg(any(windows, target_os = "linux"))]
const LOOPBACK_MEASUREMENT_ALLOWANCE_NS: u64 = 30_000_000_000;

/// Construct the same fixture model for ordinary and control successors.
/// # Errors
/// Refuse a date window or allowance rejected by the checked constructor.
#[cfg(any(windows, target_os = "linux"))]
fn valid_loopback_measurement_profile() -> Result<ExperimentalProfile, Failure> {
    ExperimentalProfile::new(0, u64::from(u32::MAX), LOOPBACK_MEASUREMENT_ALLOWANCE_NS)
        .map_err(|_| Failure::Control)
}

/// The installed source and its alias under one fixture policy authority.
#[cfg(any(windows, target_os = "linux"))]
struct LoopbackSource {
    authority: crate::SourcePolicyAuthority,
    source: crate::SourceHandle,
    alias: crate::SourceHandle,
    expected: crate::SourceConfigurationSnapshot,
    target: crate::KePreviewTarget,
}

/// Install the exact loopback configuration with an optional scale declaration.
/// # Errors
/// Preserve source, address, target and configuration refusals.
#[cfg(any(windows, target_os = "linux"))]
fn prepare_loopback_source(
    remote: std::net::SocketAddr,
    scale: Option<SourceScale>,
) -> Result<LoopbackSource, Failure> {
    use crate::{
        KePreviewTarget, SourceAddressSet, SourceConfigurationSnapshot, SourceHandle,
        SourcePolicyAuthority, SourcePolicyLimits,
    };

    let limits: SourcePolicyLimits =
        SourcePolicyLimits::new(2, 2, Duration::from_millis(1), Duration::from_millis(4))
            .map_err(Failure::SourcePolicy)?;
    let mut authority: SourcePolicyAuthority =
        crate::source_policy::isolated_authority(limits).map_err(Failure::SourcePolicy)?;
    let source: SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
    let alias: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    let target: KePreviewTarget = KePreviewTarget::new(
        std::net::SocketAddr::from((Ipv4Addr::LOCALHOST, 4460)),
        "Time.Example",
    )
    .map_err(|_| Failure::Arguments)?;
    let addresses: SourceAddressSet =
        SourceAddressSet::new(&[remote]).map_err(Failure::SourcePolicy)?;
    let expected: SourceConfigurationSnapshot = authority
        .install_ke_preview_configuration(&source, addresses, target.clone())
        .map_err(Failure::SourcePolicy)?;
    let expected: SourceConfigurationSnapshot = if let Some(scale) = scale {
        authority
            .replace_source_scale(&expected, scale)
            .map_err(Failure::SourcePolicy)?
    } else {
        expected
    };
    Ok(LoopbackSource {
        authority,
        source,
        alias,
        expected,
        target,
    })
}

/// The original job and its independent test controllers, before submission.
#[cfg(any(windows, target_os = "linux"))]
struct PreparedLoopbackInvocation {
    /// Live policy readback for the originally selected source and its alias.
    source: crate::SourceHandle,
    alias: crate::SourceHandle,
    /// Exact original definition and its checked KE target.
    expected: crate::SourceConfigurationSnapshot,
    target: crate::KePreviewTarget,
    /// Observe release of the original configuration before cleanup.
    config_lifetime: Weak<()>,
    /// Retained only if the worker does not own the policy replacement.
    receiver_authority: Option<crate::SourcePolicyAuthority>,
    /// One worker-side gate and its outside controller.
    before_commit: super::LoopbackBeforeCommit,
    gate: Gate,
    /// Single checked job submission and its original authority.
    job: PreparedInvocation,
    stop: StopHandle,
    receiving: ManagedReceivingContext,
}

/// Prepare the original job and assign live authority to the selected controller.
/// # Errors
/// Preserve source admission, original timing or missing receiving authority.
#[cfg(any(windows, target_os = "linux"))]
fn prepare_loopback_invocation(
    remote: std::net::SocketAddr,
    scale: Option<SourceScale>,
    successor: LoopbackSuccessor,
) -> Result<PreparedLoopbackInvocation, Failure> {
    let LoopbackSource {
        authority,
        source,
        alias,
        expected,
        target,
    }: LoopbackSource = prepare_loopback_source(remote, scale)?;
    let config: Config = Config::from_managed_protected(
        authority
            .authorize_protected_ke(&expected)
            .map_err(Failure::SourcePolicy)?,
    );
    let config_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);

    let (worker_authority, receiver_authority): (
        Option<crate::SourcePolicyAuthority>,
        Option<crate::SourcePolicyAuthority>,
    ) = if matches!(successor, LoopbackSuccessor::ReplaceConfiguration) {
        (Some(authority), None)
    } else {
        (None, Some(authority))
    };
    let (before_commit, gate): (super::LoopbackBeforeCommit, Gate) = loopback_successor_hook(
        successor,
        worker_authority,
        expected.clone(),
        target.clone(),
    );
    let (job, stop): (PreparedInvocation, StopHandle) = prepare_managed_loopback(config)?;
    let receiving: ManagedReceivingContext = job.managed_receiving().ok_or(Failure::Control)?;
    Ok(PreparedLoopbackInvocation {
        source,
        alias,
        expected,
        target,
        config_lifetime,
        receiver_authority,
        before_commit,
        gate,
        job,
        stop,
        receiving,
    })
}

/// Check the real take before a successful worker join.
/// # Panics
/// Fail if the slot allows an early take or reports an unrelated refusal.
#[cfg(any(windows, target_os = "linux"))]
#[track_caller]
fn assert_loopback_receiving_pending(slot: &WorkerSlot) {
    assert!(matches!(
        slot.take_for_receiving(),
        Err(CollectError::NotReady)
    ));
}

/// Run the bounded worker while a separate peer owns its socket observations.
/// Pass actual peer and Engine observations to the verifier after both joins.
/// # Errors
/// Preserve fixture setup, worker, peer and verifier failures.
/// # Panics
/// Fail if the actual worker or policy state differs from the selected scenario.
#[cfg(any(windows, target_os = "linux"))]
fn run_managed_loopback_observing<T: Send>(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    scenario: LoopbackScenario,
    measurement: Option<LoopbackMeasurement>,
    peer_clock: impl FnMut() -> Result<T, Failure> + Send,
    verify: impl FnOnce(Option<&ManagedProtectedReport>, [LoopbackPeerLeg<T>; 2]) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let (peer, remote): (std::net::UdpSocket, std::net::SocketAddr) = bind_managed_loopback_peer()?;
    let scale: Option<SourceScale> = measurement
        .as_ref()
        .map(|input: &LoopbackMeasurement| input.scale);
    let profile: Option<ExperimentalProfile> =
        measurement.map(|input: LoopbackMeasurement| input.profile);
    let mut fixture: PreparedLoopbackInvocation =
        prepare_loopback_invocation(remote, scale, scenario.successor)?;
    let (original_origin, _, original_cutoff): (Instant, Instant, Instant) =
        fixture.job.original_times();
    std::thread::scope(|scope| {
        let peer_socket: &std::net::UdpSocket = &peer;
        let peer_worker: std::thread::ScopedJoinHandle<
            '_,
            Result<[LoopbackPeerLeg<T>; 2], Failure>,
        > = std::thread::Builder::new()
            .spawn_scoped(scope, move || {
                serve_managed_loopback(
                    peer_socket,
                    scenario.successor.first_reply(),
                    matches!(scenario.successor, LoopbackSuccessor::ApplyOrdinary),
                    scenario.sends_nak,
                    peer_clock,
                )
            })
            .map_err(|_| Failure::Control)?;
        let provider_lifetime: Arc<OnceLock<Weak<()>>> = submit_managed_loopback_worker(
            slot,
            admission,
            fixture.job,
            remote,
            fixture.before_commit,
            scenario.component_authentication_bracket,
        )?;
        fixture.gate.wait(slot)?;
        let before_successor_commit: Instant = Instant::now();
        assert_loopback_receiving_pending(slot);
        assert_loopback_policy(&fixture.source, &fixture.alias, remote, false, [3, 3])?;
        fixture.gate.release()?;
        wait_for_unjoined_successor(slot)?;
        assert_loopback_receiving_pending(slot);
        let provider_before_join: Option<usize> = provider_lifetime.get().map(Weak::strong_count);
        let result: Result<ReceivedInvocation, RunFailed> = slot
            .collect()
            .and_then(|()| slot.take_for_receiving())
            .map_err(RunFailed::Collection)
            .and_then(|joined: ReceivingOutcome| {
                apply_loopback_receiving_event(
                    scenario.receiving_event,
                    fixture.receiver_authority.as_mut(),
                    &fixture.expected,
                    fixture.target,
                    &fixture.stop,
                    remote,
                )
                .map_err(|failure: Failure| RunFailed::Operation(Failed::from(failure)))?;
                receive_loopback_selected(
                    joined,
                    profile,
                    fixture.receiving,
                    scenario.receiving_event,
                    original_cutoff,
                    &fixture.source,
                    remote,
                )
            });
        let peer_result: Result<[LoopbackPeerLeg<T>; 2], Failure> =
            peer_worker.join().unwrap_or(Err(Failure::Control));
        assert_eq!(provider_before_join, Some(1));
        assert_eq!(provider_lifetime.get().map(Weak::strong_count), Some(0));
        let first_endpoints: Result<(std::net::SocketAddr, std::net::SocketAddr), Failure> =
            peer_result
                .as_ref()
                .map(|[first, _]: &[LoopbackPeerLeg<T>; 2]| {
                    (first.client_endpoint, first.peer_endpoint)
                })
                .map_err(|failure: &Failure| *failure);
        let report: Option<ManagedProtectedReport> = assert_joined_loopback_successor(
            result,
            scenario.successor,
            scenario.sends_nak,
            LoopbackFirstExpectation {
                remote,
                configuration: &fixture.expected,
                commit_window: &(original_origin..=before_successor_commit),
                authentication_bracket: scenario
                    .component_authentication_bracket
                    .then_some([original_origin; 2]),
            },
            first_endpoints,
        )?;
        verify(report.as_ref(), peer_result?)
    })?;
    scenario.assert_final_policy(&fixture.source, &fixture.alias, remote)?;
    assert_loopback_custody(slot, &peer, &fixture.config_lifetime, scenario.successor)
}

/// Select the real post-join receiving path with an optional held original policy cell.
/// # Errors
/// Preserve binding, readback or joined receiving refusal.
/// # Panics
/// Fail if receiving contention changes already committed policy records.
#[cfg(any(windows, target_os = "linux"))]
fn receive_loopback_selected(
    joined: ReceivingOutcome,
    profile: Option<ExperimentalProfile>,
    receiving: ManagedReceivingContext,
    event: LoopbackReceivingEvent,
    original_cutoff: Instant,
    source: &crate::SourceHandle,
    remote: std::net::SocketAddr,
) -> Result<ReceivedInvocation, RunFailed> {
    if !matches!(event, LoopbackReceivingEvent::PolicyContended) {
        return receive_loopback_join(joined, profile, receiving, event, original_cutoff);
    }
    let as_failure = |error: crate::SourcePolicyError| -> RunFailed {
        RunFailed::Operation(Failed::from(Failure::SourcePolicy(error)))
    };
    let binding: crate::source_policy::SourceBinding = source.bind(remote).map_err(as_failure)?;
    let before: crate::SourcePolicySnapshot = source.policy_snapshot(remote).map_err(as_failure)?;
    let received: ReceivedInvocation = crate::source_policy::fixture_while_locked(&binding, || {
        receive_loopback_join(
            joined,
            profile,
            receiving,
            LoopbackReceivingEvent::PolicyContended,
            original_cutoff,
        )
    })
    .map_err(as_failure)??;
    let after: crate::SourcePolicySnapshot = source.policy_snapshot(remote).map_err(as_failure)?;
    let original_records: [&crate::SourceRestrictionSnapshot; 2] =
        [before.source(), before.endpoint()];
    let current_records: [&crate::SourceRestrictionSnapshot; 2] =
        [after.source(), after.endpoint()];
    // Compare retained record facts; each snapshot recomputes its own elapsed wait.
    for (original, current) in original_records.into_iter().zip(current_records) {
        assert_eq!(
            (
                original.interval(),
                original.maximum_interval(),
                original.floor(),
                original.refused(),
                original.unavailable(),
                original.revision(),
            ),
            (
                current.interval(),
                current.maximum_interval(),
                current.floor(),
                current.refused(),
                current.unavailable(),
                current.revision(),
            ),
        );
    }
    Ok(received)
}

/// Send the sealed originals through the selected real receiving path.
/// # Errors
/// Preserve a missing commit, unrepresentable sample or actual receiving refusal.
/// # Panics
/// Fail if receiving changes the first original's commit coordinate.
#[cfg(any(windows, target_os = "linux"))]
fn receive_loopback_join(
    joined: ReceivingOutcome,
    profile: Option<ExperimentalProfile>,
    receiving: ManagedReceivingContext,
    event: LoopbackReceivingEvent,
    original_cutoff: Instant,
) -> Result<ReceivedInvocation, RunFailed> {
    let first_commit: Option<Instant> = joined.first_committed_at();
    let context: Option<ManagedReceivingContext> = match event {
        LoopbackReceivingEvent::WithoutContext => None,
        LoopbackReceivingEvent::AtFirstCommit | LoopbackReceivingEvent::BeforeFirstCommit => {
            let commit: Instant =
                first_commit.ok_or_else(|| RunFailed::Operation(Failed::from(Failure::Control)))?;
            let sample: Instant = if matches!(event, LoopbackReceivingEvent::BeforeFirstCommit) {
                commit
                    .checked_sub(Duration::from_nanos(1))
                    .ok_or_else(|| RunFailed::Operation(Failed::from(Failure::Deadline)))?
            } else {
                commit
            };
            Some(receiving.with_observed_at(sample))
        }
        LoopbackReceivingEvent::BeforeOriginalCutoff => {
            let sample: Instant = original_cutoff
                .checked_sub(Duration::from_nanos(1))
                .ok_or_else(|| RunFailed::Operation(Failed::from(Failure::Deadline)))?;
            Some(receiving.with_observed_at(sample))
        }
        LoopbackReceivingEvent::AtOriginalCutoff => {
            Some(receiving.with_observed_at(original_cutoff))
        }
        LoopbackReceivingEvent::None
        | LoopbackReceivingEvent::PolicyContended
        | LoopbackReceivingEvent::ReplaceConfiguration
        | LoopbackReceivingEvent::ReenableSource
        | LoopbackReceivingEvent::ReenableEndpoint
        | LoopbackReceivingEvent::Stop
        | LoopbackReceivingEvent::StopPoisoned => Some(receiving),
    };
    let result: ReceivedInvocation = receive_joined(
        joined,
        profile,
        context
            .as_ref()
            .map(crate::nts_ke_experiment::receiving::ManagedReceiving::Controlled),
        #[cfg(windows)]
        || None,
    )?;
    if let ReceivedInvocation::ManagedSuccessor(received) = &result {
        let projected: Option<Instant> = received.first_history().map(
            |receipt: &crate::nts_ke_experiment::datagram::ManagedProtectedHistory| {
                receipt.history().committed_at()
            },
        );
        assert_eq!(projected, first_commit);
    }
    Ok(result)
}

/// Change current authority after the actual joined take and before receiving.
/// # Errors
/// Preserve failure to change the live source or latch the original Stop.
/// # Panics
/// Fail if equal-valued replacement does not advance identity or Stop is already latched.
#[cfg(any(windows, target_os = "linux"))]
fn apply_loopback_receiving_event(
    event: LoopbackReceivingEvent,
    authority: Option<&mut crate::SourcePolicyAuthority>,
    original: &crate::SourceConfigurationSnapshot,
    target: crate::KePreviewTarget,
    stop: &StopHandle,
    remote: std::net::SocketAddr,
) -> Result<(), Failure> {
    match event {
        LoopbackReceivingEvent::None
        | LoopbackReceivingEvent::PolicyContended
        | LoopbackReceivingEvent::WithoutContext
        | LoopbackReceivingEvent::AtFirstCommit
        | LoopbackReceivingEvent::BeforeFirstCommit
        | LoopbackReceivingEvent::BeforeOriginalCutoff
        | LoopbackReceivingEvent::AtOriginalCutoff => {}
        LoopbackReceivingEvent::ReplaceConfiguration => {
            let replacement: crate::SourceConfigurationSnapshot = authority
                .ok_or(Failure::Control)?
                .replace_ke_preview_configuration(original, original.addresses().clone(), target)
                .map_err(Failure::SourcePolicy)?;
            assert_eq!(replacement.declared_scale(), original.declared_scale());
            assert!(!replacement.same_configuration(original));
        }
        LoopbackReceivingEvent::ReenableSource => {
            let owner: &mut crate::SourcePolicyAuthority = authority.ok_or(Failure::Control)?;
            let source: crate::SourceHandle = owner.source(0).map_err(Failure::SourcePolicy)?;
            let target: crate::SourcePolicyTarget = owner
                .source_target(&source)
                .map_err(Failure::SourcePolicy)?;
            owner.reenable(&[target]).map_err(Failure::SourcePolicy)?;
        }
        LoopbackReceivingEvent::ReenableEndpoint => {
            let owner: &mut crate::SourcePolicyAuthority = authority.ok_or(Failure::Control)?;
            let target: crate::SourcePolicyTarget = owner
                .endpoint_target(remote)
                .map_err(Failure::SourcePolicy)?;
            owner.reenable(&[target]).map_err(Failure::SourcePolicy)?;
        }
        LoopbackReceivingEvent::Stop => {
            assert_eq!(stop.request_stop()?, StopDisposition::Latched);
        }
        LoopbackReceivingEvent::StopPoisoned => poison_joined_receiving_stop(stop)?,
    }
    Ok(())
}

/// Poison only the genuine joined invocation's original, false Stop latch.
/// # Errors
/// Refuse contention, a latched scope, or failure to observe poison with the latch unchanged.
#[cfg(any(windows, target_os = "linux"))]
fn poison_joined_receiving_stop(stop: &StopHandle) -> Result<(), Failure> {
    let latch: &std::sync::Mutex<bool> = &stop.scope.stopped;
    let caught: Result<Result<(), Failure>, Box<dyn std::any::Any + Send>> =
        std::panic::catch_unwind(|| -> Result<(), Failure> {
            let guard: std::sync::MutexGuard<'_, bool> =
                latch.try_lock().map_err(|_| Failure::Control)?;
            if *guard {
                return Err(Failure::Control);
            }
            std::panic::resume_unwind(Box::new(()));
        });
    let Err(payload): Result<Result<(), Failure>, Box<dyn std::any::Any + Send>> = caught else {
        return Err(Failure::Control);
    };
    drop(payload);
    let Err(std::sync::TryLockError::Poisoned(original)): std::sync::TryLockResult<
        std::sync::MutexGuard<'_, bool>,
    > = latch.try_lock() else {
        return Err(Failure::Control);
    };
    if **original.get_ref() {
        return Err(Failure::Control);
    }
    Ok(())
}

/// Submit the actual component worker and permit observation of its provider lifetime.
/// # Errors
/// Preserve reservation and submission refusal as a fixture control failure.
#[cfg(any(windows, target_os = "linux"))]
fn submit_managed_loopback_worker(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    prepared: PreparedInvocation,
    remote: std::net::SocketAddr,
    before_commit: super::LoopbackBeforeCommit,
    component_authentication_bracket: bool,
) -> Result<Arc<OnceLock<Weak<()>>>, Failure> {
    let provider_lifetime: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let worker_provider_lifetime: Arc<OnceLock<Weak<()>>> = Arc::clone(&provider_lifetime);
    slot.try_reserve(prepared)
        .and_then(|reservation: SubmissionReservation| {
            reservation.submit_bounded_successor_fixture(
                admission,
                component_provider,
                move |config, provider, control, first_receipt| {
                    worker_provider_lifetime
                        .set(provider.retirement_witness())
                        .map_err(|_: Weak<()>| Failed::from(Failure::Control))?;
                    loopback_control_operation(
                        config,
                        provider,
                        control,
                        first_receipt,
                        remote,
                        before_commit,
                        component_authentication_bracket,
                    )
                },
                Hooks::none(),
            )
        })
        .map_err(|_: SubmitError| Failure::Control)?;
    Ok(provider_lifetime)
}

#[cfg(any(windows, target_os = "linux"))]
/// One installed source and its separately observed UDP endpoint.
struct PairLoopbackPeer {
    /// Exact source revision that must appear in both of the worker's receipts.
    expected: crate::SourceConfigurationSnapshot,
    /// Independent loopback peer, held through its actual scoped join.
    socket: std::net::UdpSocket,
    /// Bound destination used by the actual component transport.
    remote: std::net::SocketAddr,
}

/// Install the private bounded policy root for the managed pair fixture.
/// # Errors
/// Preserve the actual policy-limit and root admission refusal.
#[cfg(any(windows, target_os = "linux"))]
fn pair_loopback_authority() -> Result<crate::SourcePolicyAuthority, Failure> {
    let limits: crate::SourcePolicyLimits =
        crate::SourcePolicyLimits::new(2, 2, Duration::from_millis(1), Duration::from_millis(4))
            .map_err(Failure::SourcePolicy)?;
    crate::source_policy::isolated_authority(limits).map_err(Failure::SourcePolicy)
}

/// Capture the first installed source through the same issuer as the native facade.
/// # Errors
/// Preserve the actual source authority refusal.
#[cfg(any(windows, target_os = "linux"))]
fn pair_loopback_config(
    authority: &crate::SourcePolicyAuthority,
    expected: &crate::SourceConfigurationSnapshot,
) -> Result<Config, Failure> {
    authority
        .authorize_protected_ke(expected)
        .map(Config::from_managed_protected)
        .map_err(Failure::SourcePolicy)
}

/// Install one of the pair's sources using the genuine policy owner.
/// # Errors
/// Preserve socket, source, address and target refusal.
#[cfg(any(windows, target_os = "linux"))]
fn pair_loopback_peer(
    authority: &mut crate::SourcePolicyAuthority,
    index: usize,
) -> Result<PairLoopbackPeer, Failure> {
    let (socket, remote): (std::net::UdpSocket, std::net::SocketAddr) =
        bind_managed_loopback_peer()?;
    let expected: crate::SourceConfigurationSnapshot =
        install_pair_loopback_source(authority, index, &[remote])?;
    Ok(PairLoopbackPeer {
        expected,
        socket,
        remote,
    })
}

/// Issue a checked definition for the selected bound peers.
/// # Errors
/// Preserve the actual source, address, target and installation refusals.
#[cfg(any(windows, target_os = "linux"))]
fn install_pair_loopback_source(
    authority: &mut crate::SourcePolicyAuthority,
    index: usize,
    peers: &[std::net::SocketAddr],
) -> Result<crate::SourceConfigurationSnapshot, Failure> {
    let source: crate::SourceHandle = authority.source(index).map_err(Failure::SourcePolicy)?;
    let target: crate::KePreviewTarget = crate::KePreviewTarget::new(
        std::net::SocketAddr::from((Ipv4Addr::LOCALHOST, 4460)),
        "Time.Example",
    )
    .map_err(|_| Failure::Arguments)?;
    let addresses: crate::SourceAddressSet =
        crate::SourceAddressSet::new(peers).map_err(Failure::SourcePolicy)?;
    authority
        .install_ke_preview_configuration(&source, addresses, target)
        .map_err(Failure::SourcePolicy)
}

/// Choose whether both jobs use a single installed source definition.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy)]
enum PairConfigurations {
    /// Two peer sockets selected from one original configuration.
    Shared,
    /// Each independently bound peer has its own source configuration.
    Distinct,
}

/// Locate the scripted resume relative to the original pair's binding lifetimes.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy)]
enum PairResumeDelivery {
    /// No delivery during either job or the intervening idle interval.
    None,
    /// The first owner has detached and the second has not activated.
    BetweenJobs,
    /// Deliver after the worker records the operation, before it retires.
    BeforeWorkerRetirement,
    /// Resume after the first receiving gate opens, before its binding detaches.
    AfterFirstReads,
    /// Resume at the equivalent boundary for the second binding.
    AfterSecondReads,
    /// Deliver inside the presentation reader after the joined take.
    #[cfg(windows)]
    DuringClosingRead,
}

/// Bind two independent peers and install their selected source configuration(s).
/// # Errors
/// Preserve peer binding and source installation refusals.
#[cfg(any(windows, target_os = "linux"))]
fn pair_loopback_peers(
    authority: &mut crate::SourcePolicyAuthority,
    configurations: PairConfigurations,
) -> Result<[PairLoopbackPeer; 2], Failure> {
    if matches!(configurations, PairConfigurations::Distinct) {
        return Ok([
            pair_loopback_peer(authority, 0)?,
            pair_loopback_peer(authority, 1)?,
        ]);
    }
    let (first_socket, first_remote): (std::net::UdpSocket, std::net::SocketAddr) =
        bind_managed_loopback_peer()?;
    let (second_socket, second_remote): (std::net::UdpSocket, std::net::SocketAddr) =
        bind_managed_loopback_peer()?;
    let expected: crate::SourceConfigurationSnapshot =
        install_pair_loopback_source(authority, 0, &[first_remote, second_remote])?;
    Ok([
        PairLoopbackPeer {
            expected: expected.clone(),
            socket: first_socket,
            remote: first_remote,
        },
        PairLoopbackPeer {
            expected,
            socket: second_socket,
            remote: second_remote,
        },
    ])
}

/// Observe one pair job's original first and terminal receipts.
/// # Errors
/// Refuse a missing receipt or a nonordinary terminal.
/// # Panics
/// Fail if source custody, exchange identity, observed endpoints, cutoff or completed work differs.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_loopback_report(
    report: &ManagedProtectedReport,
    expected: &crate::SourceConfigurationSnapshot,
    cutoff: Instant,
    peer: [LoopbackPeerLeg<Instant>; 2],
) -> Result<(), Failure> {
    assert_pair_loopback_report_with_nak(report, expected, cutoff, peer, false)
}

/// Verify the same owned pair while binding the peer's optional NTS NAK script.
/// # Errors
/// Refuse a missing receipt or nonordinary terminal.
/// # Panics
/// Fail if the report changes identities, endpoints, cutoff, work or NAK presence.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_loopback_report_with_nak(
    report: &ManagedProtectedReport,
    expected: &crate::SourceConfigurationSnapshot,
    cutoff: Instant,
    peer: [LoopbackPeerLeg<Instant>; 2],
    sends_nak: bool,
) -> Result<(), Failure> {
    let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let crate::ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert!(first.same_invocation(terminal));
    assert!(first.same_ke_association(terminal));
    assert!(!first.same_exchange(terminal));
    assert_eq!(
        first.certificate_time_provenance(),
        CertificateTimeProvenance::Component
    );
    assert_eq!(
        terminal.certificate_time_provenance(),
        CertificateTimeProvenance::Component
    );
    assert!(report.configuration().same_configuration(expected));
    assert!(first.configuration().same_configuration(expected));
    assert!(terminal.configuration().same_configuration(expected));
    assert!(first.committed_at() <= terminal.committed_at());
    assert!(terminal.committed_at() < cutoff);
    for (leg, receipt) in peer.into_iter().zip([first, terminal]) {
        assert_eq!(receipt.local_endpoint(), leg.client_endpoint);
        assert_eq!(receipt.peer_endpoint(), leg.peer_endpoint);
        assert!(leg.received <= leg.sending);
        assert!(leg.sending <= receipt.received_at());
    }
    assert_loopback_work(report, true, sends_nak);
    assert_eq!(report.first_nak_at().is_some(), sends_nak);
    assert_eq!(report.power_unregistration_error(), None);
    Ok(())
}

/// Submit the real bounded job and inspect its provider before the worker uses it.
/// # Errors
/// Preserve the actual reserved submission refusal.
/// # Panics
/// Fail if the worker substitutes its provider or renews the caller's cutoff.
#[cfg(any(windows, target_os = "linux"))]
fn submit_pair_loopback(
    reservation: SubmissionReservation,
    admission: &'static ProcessAdmission,
    provider_witness: Arc<OnceLock<Weak<()>>>,
    cutoff: Instant,
    remote: std::net::SocketAddr,
    hooks: Hooks,
) -> Result<crate::nts_ke_experiment::job::SubmittedJob, SubmitError> {
    reservation.submit_selected_fixture(
        crate::nts_ke_experiment::job::ProtectedRequests::Successor,
        admission,
        component_provider,
        move |config, provider, control, writer| {
            assert!(config.fixture_measurement.is_none());
            let current: Weak<()> = provider.retirement_witness();
            let first: &Weak<()> = provider_witness.get_or_init(|| Weak::clone(&current));
            assert!(Weak::ptr_eq(first, &current));
            assert_eq!(current.strong_count(), 1);
            assert_eq!(control.expiry, cutoff);
            loopback_control_operation(
                config,
                provider,
                control,
                writer,
                remote,
                Box::new(|| Ok(())),
                true,
            )
        },
        hooks,
    )
}

/// Deliver resume after the original operation is recorded, when selected.
/// # Errors
/// Refuse a missing original target if a late event was requested.
/// # Panics
/// Fail if the original target has no active binding or refuses the event.
#[cfg(any(windows, target_os = "linux"))]
fn pair_retirement_hooks(
    observer: Option<&Weak<PowerTarget>>,
    index: usize,
    delivery: PairResumeDelivery,
) -> Result<Hooks, SubmitError> {
    let mut hooks: Hooks = Hooks::none();
    if matches!(
        (index, delivery),
        (0, PairResumeDelivery::AfterFirstReads) | (1, PairResumeDelivery::AfterSecondReads)
    ) {
        observer
            .and_then(Weak::upgrade)
            .ok_or(SubmitError::Control)?
            .schedule_receiving_resume()
            .map_err(|_| SubmitError::Control)?;
    }
    if index == 0 && matches!(delivery, PairResumeDelivery::BeforeWorkerRetirement) {
        let target: Arc<PowerTarget> = observer
            .and_then(Weak::upgrade)
            .ok_or(SubmitError::Control)?;
        hooks.before_retire = Some(Box::new(move || assert!(deliver_pair_resume(&target))));
    }
    Ok(hooks)
}

/// Deliver resume to the active binding and report whether it accepted delivery.
/// # Panics
/// Fail if the original target is idle before delivery.
#[cfg(any(windows, target_os = "linux"))]
fn deliver_pair_resume(target: &PowerTarget) -> bool {
    assert!(matches!(target.prepare(), Err(Failure::Control)));
    target.deliver(PowerEvent::AutomaticResume).is_ok()
}

/// Actual synthetically authenticated UDP peer result for one managed job.
#[cfg(any(windows, target_os = "linux"))]
type PairPeerJoin<'scope> =
    std::thread::ScopedJoinHandle<'scope, Result<[LoopbackPeerLeg<Instant>; 2], Failure>>;

/// Start one independent two-leg peer within the test's scoped threads.
/// # Errors
/// Preserve the fixture thread submission refusal.
#[cfg(any(windows, target_os = "linux"))]
fn spawn_pair_loopback_peer<'scope, 'env>(
    scope: &'scope std::thread::Scope<'scope, 'env>,
    socket: &'env std::net::UdpSocket,
    successor: LoopbackSuccessor,
) -> Result<PairPeerJoin<'scope>, Failure> {
    spawn_pair_loopback_peer_with_nak(scope, socket, successor, false)
}

/// Start the two-leg peer with a selected correlated NTS NAK before its terminal reply.
/// # Errors
/// Preserve the fixture thread submission refusal.
#[cfg(any(windows, target_os = "linux"))]
fn spawn_pair_loopback_peer_with_nak<'scope, 'env>(
    scope: &'scope std::thread::Scope<'scope, 'env>,
    socket: &'env std::net::UdpSocket,
    successor: LoopbackSuccessor,
    sends_nak: bool,
) -> Result<PairPeerJoin<'scope>, Failure> {
    std::thread::Builder::new()
        .spawn_scoped(scope, move || {
            serve_managed_loopback(
                socket,
                successor.first_reply(),
                matches!(successor, LoopbackSuccessor::ApplyOrdinary),
                sends_nak,
                || Ok(Instant::now()),
            )
        })
        .map_err(|_| Failure::Control)
}

/// Observe the independently scripted clock reads around each actual worker take.
/// # Panics
/// Fail if a reading moves across the actual submission or joined take.
#[cfg(windows)]
fn pair_clock_read(
    reads: &Cell<usize>,
    submissions: &Cell<usize>,
    slot: &'static WorkerSlot,
    cutoff: Instant,
    observer: Option<&Weak<PowerTarget>>,
    resume_delivery: PairResumeDelivery,
    script: &PairClockScript,
) -> ManagedClockRead {
    let index: usize = reads.get();
    reads.set(index + 1);
    let job: usize = index / 2;
    if index.is_multiple_of(2) {
        assert_eq!(submissions.get(), job);
    } else {
        assert_eq!(submissions.get(), job + 1);
        assert_eq!(slot.observer().poll_until(cutoff), Observation::Taken);
    }
    if index == 1 && matches!(resume_delivery, PairResumeDelivery::DuringClosingRead) {
        assert!(
            observer
                .and_then(Weak::upgrade)
                .is_some_and(|target: Arc<PowerTarget>| deliver_pair_resume(&target)),
            "the first closing read must deliver to the original target"
        );
    }
    let ScriptedClockSettings {
        presentation,
        adjustment,
    }: ScriptedClockSettings = script.reads[index];
    let job_clock: Result<JobClockBracket, ClockReadError> =
        match (index, script.opening_coordinate_refusal) {
            (0, Some(error)) => Err(error),
            _ => read_clock_coordinates().map(JobClockBracket::from_windows),
        };
    ManagedClockRead {
        presentation,
        adjustment,
        job_clock,
    }
}

/// Select original clock reads, controlled settings or a single coordinate refusal.
#[cfg(windows)]
#[derive(Clone, Copy)]
enum PairClockCase {
    /// Repeat one native adjustment value, optionally refusing the designated first-job read.
    Native(Option<usize>),
    /// Give both jobs compatible presentations and independently specified settings.
    Scripted {
        /// The opening and closing settings for the first and second jobs in order.
        settings: [RawClockAdjustment; 4],
        /// The exact expected outcome of the first job's timing guard.
        first_timing: Result<(), ProtectedTimingObservationRefusal>,
        /// The exact expected result for the first close and second open.
        between_timing: Result<(), ProtectedTimingObservationRefusal>,
    },
    /// Refuse the first opening coordinate while keeping every setting compatible.
    FailedOpeningCoordinate {
        /// Stable original adjustment settings across all four reads.
        settings: RawClockAdjustment,
        /// Typed outcome of the first original opening coordinate.
        error: ClockReadError,
    },
}

/// Scripted settings supplied separately from the job's real QPC reads.
#[cfg(windows)]
#[derive(Clone, Copy)]
struct ScriptedClockSettings {
    /// Original expected presentation read at this callback.
    presentation: crate::nts_ke_experiment::ProcessLeapPresentationRead,
    /// Independently selected settings or native refusal.
    adjustment: ManagedAdjustmentRead,
}

/// Expected timing results for the first job, between jobs, and the second job.
#[cfg(windows)]
type PairTimingDecisions = [Result<(), ProtectedTimingObservationRefusal>; 3];

/// All private clock observations and the expected no-event decisions for two jobs.
#[cfg(windows)]
struct PairClockScript {
    /// The four original read values, in expected callback order.
    reads: [ScriptedClockSettings; 4],
    /// Expected timing for the first job, the boundary, and the second job.
    timing: PairTimingDecisions,
    /// Failure supplied in place of the first opening coordinate.
    opening_coordinate_refusal: Option<ClockReadError>,
}

/// Build the fixture independently of the managed report's observation projections.
/// # Errors
/// Refuse if the healthy fixture cannot obtain an original adjustment value.
#[cfg(windows)]
fn pair_clock_script(case: PairClockCase) -> Result<PairClockScript, Failure> {
    use ProtectedTimingObservationRefusal::{
        AdjustmentReadFailed, OpeningClockRead, UnsupportedPresentation,
    };

    let (adjustments, timing, second_close, opening_coordinate_refusal): (
        [ManagedAdjustmentRead; 4],
        PairTimingDecisions,
        LeapPresentation,
        Option<ClockReadError>,
    ) = match case {
        PairClockCase::Native(failed_read) => {
            let native: ClockAdjustmentRead =
                Ok(read_clock_adjustment().map_err(|_| Failure::Control)?);
            let mut adjustments: [ManagedAdjustmentRead; 4] =
                [ManagedAdjustmentRead::Native(native); 4];
            let first_timing: Result<(), ProtectedTimingObservationRefusal> = match failed_read {
                Some(index) => {
                    adjustments[index] = ManagedAdjustmentRead::Native(Err(0));
                    Err(AdjustmentReadFailed)
                }
                None => Ok(()),
            };
            let between_timing: Result<(), ProtectedTimingObservationRefusal> =
                if failed_read == Some(1) {
                    Err(AdjustmentReadFailed)
                } else {
                    Ok(())
                };
            (
                adjustments,
                [first_timing, between_timing, Err(UnsupportedPresentation)],
                LeapPresentation::SixtySecond,
                None,
            )
        }
        PairClockCase::Scripted {
            settings,
            first_timing,
            between_timing,
        } => (
            settings.map(ManagedAdjustmentRead::Scripted),
            [first_timing, between_timing, Ok(())],
            LeapPresentation::Compatibility,
            None,
        ),
        PairClockCase::FailedOpeningCoordinate { settings, error } => (
            [ManagedAdjustmentRead::Scripted(settings); 4],
            [Err(OpeningClockRead(error)), Ok(()), Ok(())],
            LeapPresentation::Compatibility,
            Some(error),
        ),
    };
    let mut reads: [ScriptedClockSettings; 4] =
        adjustments.map(|adjustment: ManagedAdjustmentRead| ScriptedClockSettings {
            presentation: Ok(LeapPresentation::Compatibility),
            adjustment,
        });
    reads[3].presentation = Ok(second_close);
    Ok(PairClockScript {
        reads,
        timing,
        opening_coordinate_refusal,
    })
}

/// Check both projections from this job's actual joined report using the input script.
/// # Panics
/// Fail if the report mixes boundaries or jobs, loses fields or treats scripted values as native.
#[cfg(windows)]
fn assert_joined_clock_reads(report: &ManagedProtectedReport, reads: [ScriptedClockSettings; 2]) {
    let settings: [Result<RawClockAdjustment, u32>; 2] =
        reads.map(|read: ScriptedClockSettings| match read.adjustment {
            ManagedAdjustmentRead::Native(Ok(native)) => Ok(RawClockAdjustment {
                adjustment: native.adjustment(),
                increment: native.increment(),
                periodic_adjustment_disabled: native.periodic_adjustment_disabled(),
            }),
            ManagedAdjustmentRead::Native(Err(code)) => Err(code),
            ManagedAdjustmentRead::Scripted(raw) => Ok(raw),
        });
    let [opening, closing]: [ScriptedClockSettings; 2] = reads;
    let native: Option<[ClockAdjustmentRead; 2]> = match (opening.adjustment, closing.adjustment) {
        (ManagedAdjustmentRead::Native(before), ManagedAdjustmentRead::Native(after)) => {
            Some([before, after])
        }
        _ => None,
    };
    assert_eq!(report.clock_adjustment_settings(), Some(settings));
    assert_eq!(report.clock_adjustment_reads(), native);
    assert_eq!(
        report.process_leap_presentation(),
        Some([opening.presentation, closing.presentation])
    );
}

/// Check the original modes and timing export decisions on both joined reports.
/// # Panics
/// Fail if the jobs share readings, lose an observed mode change, or admit invalidated timing.
#[cfg(windows)]
fn assert_pair_timing_observations(
    pair: &ManagedProtectedPairReport,
    second: &ManagedProtectedReport,
    reads: usize,
    resume_delivery: PairResumeDelivery,
    script: &PairClockScript,
) {
    let [first_open, first_close, second_open, second_close]: [ScriptedClockSettings; 4] =
        script.reads;
    let [first_timing, between_timing, second_timing]: [Result<
        (),
        ProtectedTimingObservationRefusal,
    >; 3] = script.timing;
    let expected: Result<(), ProtectedTimingObservationRefusal> = match resume_delivery {
        PairResumeDelivery::None
        | PairResumeDelivery::BetweenJobs
        | PairResumeDelivery::AfterSecondReads => first_timing,
        PairResumeDelivery::BeforeWorkerRetirement
        | PairResumeDelivery::DuringClosingRead
        | PairResumeDelivery::AfterFirstReads => {
            Err(ProtectedTimingObservationRefusal::PowerInvalidated)
        }
    };
    assert_eq!(pair.first().check_timing_observations(), expected);
    let expected_second: Result<(), ProtectedTimingObservationRefusal> =
        if matches!(resume_delivery, PairResumeDelivery::AfterSecondReads) {
            Err(ProtectedTimingObservationRefusal::PowerInvalidated)
        } else {
            second_timing
        };
    assert_eq!(second.check_timing_observations(), expected_second);
    assert_eq!(pair.clock_observations_between_jobs(), Some(between_timing));
    assert_eq!(reads, 4);
    assert_joined_clock_reads(pair.first(), [first_open, first_close]);
    assert_joined_clock_reads(second, [second_open, second_close]);
}

/// Compare the original first receipts across the two actual joined jobs.
///
/// # Errors
/// Refuse if either job lost its first ordinary receipt.
///
/// # Panics
/// Fail if the second send precedes the first terminal commit or the jobs share identity.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_invocation_order(
    first: &ManagedProtectedReport,
    second: &ManagedProtectedReport,
    configurations: PairConfigurations,
) -> Result<(), Failure> {
    let first_receipt: &crate::ManagedProtectedReceipt = first.first().ok_or(Failure::Control)?;
    let second_receipt: &crate::ManagedProtectedReceipt = second.first().ok_or(Failure::Control)?;
    let crate::ManagedProtectedTerminal::Ordinary(terminal) = first.terminal() else {
        return Err(Failure::Control);
    };
    assert!(terminal.committed_at() <= second_receipt.application_clock_captures()[0].monotonic());
    assert_eq!(
        first_receipt
            .configuration()
            .same_configuration(second_receipt.configuration()),
        matches!(configurations, PairConfigurations::Shared)
    );
    assert!(!first_receipt.same_invocation(second_receipt));
    assert!(!first_receipt.same_ke_association(second_receipt));
    assert!(!first_receipt.same_exchange(second_receipt));
    Ok(())
}

/// Check exact common-origin midpoints using the original capture endpoints.
/// # Errors
/// Refuse incomplete joined history or unavailable chart coordinates.
/// # Panics
/// Fail if a job loses the original chart or accepts a foreign equal-origin chart.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_nominal_references(
    pair: &ManagedProtectedPairReport,
    second: &ManagedProtectedReport,
) -> Result<(), Failure> {
    use crate::nts_ke_experiment::ProtectedPairChart;

    let chart: &Arc<ProtectedPairChart> = pair.original_pair_chart();
    let foreign: Arc<ProtectedPairChart> = Arc::new(ProtectedPairChart {
        origin: chart.origin,
    });
    let references: [[ExperimentalReferenceNs; 2]; 2] = pair
        .nominal_references()
        .map_err(|_| Failure::Control)?
        .ok_or(Failure::Control)?;
    for (report, [first_reference, successor_reference]) in
        [pair.first(), second].into_iter().zip(references)
    {
        let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
        let crate::ManagedProtectedTerminal::Ordinary(successor) = report.terminal() else {
            return Err(Failure::Control);
        };
        for (receipt, reference) in [(first, first_reference), (successor, successor_reference)] {
            let [send, _, read]: [SoftwareClock; 3] = receipt.application_clock_captures();
            let pre_send: Instant = send.monotonic();
            let returning: Instant = read.monotonic();
            assert!(chart.origin <= pre_send && pre_send <= returning);
            let expected_twice_ns: u128 =
                (pre_send - chart.origin).as_nanos() + (returning - chart.origin).as_nanos();
            assert_eq!(
                (
                    u128::from(reference.whole_nanoseconds()),
                    reference.has_half_nanosecond()
                ),
                (expected_twice_ns / 2, expected_twice_ns % 2 == 1)
            );
            assert!(matches!(
                receipt.nominal_reference_on_pair(&foreign),
                Err(RelativeMeasurementRefusal::DifferentRun)
            ));
        }
    }
    Ok(())
}

/// Check the report's guarded spans independently of its raw packet history.
/// # Panics
/// Fail if a receipt retains a guarded span after job observation failed,
/// or if the coordinate refusal changes its complete historical captures.
#[cfg(windows)]
fn assert_pair_native_captures(
    report: &ManagedProtectedReport,
    receipts: [&crate::ManagedProtectedReceipt; 2],
    receiving: ProtectedReceiptAdmission,
) {
    let spans_checked: bool = receiving == ProtectedReceiptAdmission::SourceScaleUnknown;
    assert_eq!(
        report.native_capture_pair(),
        spans_checked.then_some(Ok(()))
    );
    assert_eq!(
        report.joined_native_capture_spans().is_some(),
        spans_checked
    );
    for receipt in receipts {
        assert_eq!(receipt.has_checked_native_capture(), spans_checked);
        let original: [Option<ProtectedNativeClockObservation>; 3] =
            receipt.original_native_clock_captures();
        assert!(
            receipt.application_native_clock_captures() == original,
            "joined receipt must preserve the original native clock captures"
        );
        if matches!(
            receiving,
            ProtectedReceiptAdmission::ClockObservations(
                ProtectedTimingObservationRefusal::OpeningClockRead(_)
            )
        ) {
            // The failed job-wide read must leave the original packet captures available.
            assert!(receipt.native_capture_span().is_ok());
        }
    }
}

/// Match the two actual joined reports to the independent peer and power histories.
/// # Errors
/// Preserve a missing report, peer failure or inconsistent receipt.
/// # Panics
/// Fail if original work, identity, chronology or the scope of power delivery differs,
/// including the availability of individual and combined receive ages.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_loopback_reports(
    pair: &ManagedProtectedPairReport,
    peers: [(PairPeerJoin<'_>, &crate::SourceConfigurationSnapshot); 2],
    cutoff: Instant,
    configurations: PairConfigurations,
    resume_delivery: PairResumeDelivery,
    #[cfg(windows)] presentation_reads: usize,
    #[cfg(windows)] clock_script: &PairClockScript,
) -> Result<(), Failure> {
    let [(first_peer, first_expected), (second_peer, second_expected)] = peers;
    let first: &ManagedProtectedReport = pair.first();
    let second: &ManagedProtectedReport = pair
        .second()
        .ok_or(Failure::Control)?
        .map_err(|_| Failure::Control)?;
    let clean: ManagedPowerObservation = ManagedPowerObservation::NoEventObserved;
    let invalid: ManagedPowerObservation = ManagedPowerObservation::Invalidated;
    let [first_power, idle_power, second_power]: [ManagedPowerObservation; 3] =
        match resume_delivery {
            PairResumeDelivery::None => [clean, clean, clean],
            PairResumeDelivery::BetweenJobs => [clean, invalid, clean],
            PairResumeDelivery::BeforeWorkerRetirement | PairResumeDelivery::AfterFirstReads => {
                [invalid, clean, clean]
            }
            PairResumeDelivery::AfterSecondReads => [clean, clean, invalid],
            #[cfg(windows)]
            PairResumeDelivery::DuringClosingRead => [invalid, clean, clean],
        };
    let after_reads: bool = matches!(
        resume_delivery,
        PairResumeDelivery::AfterFirstReads | PairResumeDelivery::AfterSecondReads
    );
    assert_eq!(pair.power_observation_between_jobs(), Some(idle_power));
    #[cfg(windows)]
    let [first_admission, second_admission]: [ProtectedReceiptAdmission; 2] = {
        let [first, _, second]: [Result<(), ProtectedTimingObservationRefusal>; 3] =
            clock_script.timing;
        [first, second].map(
            |timing: Result<(), ProtectedTimingObservationRefusal>| match timing {
                Ok(()) => ProtectedReceiptAdmission::SourceScaleUnknown,
                Err(refusal) => ProtectedReceiptAdmission::ClockObservations(refusal),
            },
        )
    };
    #[cfg(not(windows))]
    let [first_admission, second_admission]: [ProtectedReceiptAdmission; 2] =
        [ProtectedReceiptAdmission::SourceScaleUnknown; 2];
    for (report, peer, expected, power, admission) in [
        (
            first,
            first_peer,
            first_expected,
            first_power,
            first_admission,
        ),
        (
            second,
            second_peer,
            second_expected,
            second_power,
            second_admission,
        ),
    ] {
        let observed: [LoopbackPeerLeg<Instant>; 2] =
            peer.join().map_err(|_| Failure::Control)??;
        assert_pair_loopback_report(report, expected, cutoff, observed)?;
        assert_eq!(report.power_observation(), Some(power));
        let receiving: ProtectedReceiptAdmission = match power {
            ManagedPowerObservation::Invalidated if after_reads => admission,
            ManagedPowerObservation::NoEventObserved => admission,
            ManagedPowerObservation::Invalidated => ProtectedReceiptAdmission::PowerInvalidated,
            ManagedPowerObservation::Unavailable => return Err(Failure::Control),
        };
        let first_receipt: &crate::ManagedProtectedReceipt =
            report.first().ok_or(Failure::Control)?;
        let crate::ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
            return Err(Failure::Control);
        };
        assert_eq!(
            [first_receipt.admission(), terminal.admission()],
            [receiving; 2]
        );
        #[cfg(windows)]
        assert_pair_native_captures(report, [first_receipt, terminal], receiving);
    }
    #[cfg(windows)]
    assert_pair_timing_observations(
        pair,
        second,
        presentation_reads,
        resume_delivery,
        clock_script,
    );
    assert_pair_invocation_order(first, second, configurations)?;
    assert_pair_power_ages(pair, second, first_power, idle_power, after_reads);
    assert_pair_nominal_references(pair, second)
}

/// Compare the joined ages with the scripted delivery and preserve each
/// unaffected job's own observations, even when the observer close failed.
/// # Panics
/// Fail if invalidation crosses a job boundary or permits a combined age.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_power_ages(
    pair: &ManagedProtectedPairReport,
    second: &ManagedProtectedReport,
    first_power: ManagedPowerObservation,
    idle_power: ManagedPowerObservation,
    after_reads: bool,
) {
    let first_ages: Option<[Duration; 2]> = pair.first().receive_ages_at_terminal_join();
    let second_ages: Option<[Duration; 2]> = second.receive_ages_at_terminal_join();
    assert_eq!(
        first_ages.is_some(),
        after_reads || first_power == ManagedPowerObservation::NoEventObserved
    );
    assert!(second_ages.is_some());
    let ages: Option<[[Duration; 2]; 2]> = pair.receive_ages_at_pair_join();
    if idle_power == ManagedPowerObservation::Invalidated {
        assert!(
            ages.is_none(),
            "idle power invalidation must withhold pair ages"
        );
    } else if after_reads || first_power == ManagedPowerObservation::Invalidated {
        assert!(
            ages.is_none(),
            "late power invalidation must withhold pair ages"
        );
    } else {
        assert!(
            ages.is_some_and(|[_, later]| Some(later) == second_ages),
            "a clean reissue must preserve the second job's terminal ages"
        );
    }
}

/// Compare clean retirement with a resume after each job's guarded reads.
/// Retain one provider, observer and configuration across both loopback jobs.
/// # Errors
/// Preserve admission, worker result and independent peer refusal.
/// # Panics
/// Fail if the pair overlaps worker ownership, loses original history, resets
/// its cutoff, duplicates a subscription, or closes before provider retirement.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_reuses_provider_across_two_joined_loopback_jobs() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    for ((slot, admission), delivery) in SLOTS.iter().zip(&ADMISSIONS).zip([
        PairResumeDelivery::None,
        PairResumeDelivery::AfterFirstReads,
        PairResumeDelivery::AfterSecondReads,
    ]) {
        assert_managed_pair_reissue(
            slot,
            admission,
            PairConfigurations::Shared,
            delivery,
            |_| Ok(()),
            #[cfg(windows)]
            PairClockCase::Native(None),
        )?;
    }
    Ok(())
}

/// Deliver automatic resume after the first terminal commit and before its join.
/// # Errors
/// Preserve admission, worker result and independent peer refusal.
/// # Panics
/// Fail if a late delivery changes original work or history, if the first
/// report misses the invalidation, or if the new invocation inherits it.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_late_power_event_invalidates_only_first_joined_observation() -> Result<(), Failure>
{
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_managed_pair_reissue(
        &SLOT,
        &ADMISSION,
        PairConfigurations::Shared,
        PairResumeDelivery::BeforeWorkerRetirement,
        |_| Ok(()),
        #[cfg(windows)]
        PairClockCase::Native(None),
    )
}

/// Deliver resume during the first closing read, after its joined result was taken.
/// # Errors
/// Preserve admission, worker result and independent peer refusal.
/// # Panics
/// Fail on early binding retirement, discarded receipt facts or inherited invalidation.
#[cfg(windows)]
#[test]
fn managed_pair_closing_read_resume_invalidates_only_first_joined_observation()
-> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_managed_pair_reissue(
        &SLOT,
        &ADMISSION,
        PairConfigurations::Shared,
        PairResumeDelivery::DuringClosingRead,
        |_| Ok(()),
        PairClockCase::Native(Some(1)),
    )
}

/// Refuse either adjustment query failure without losing the joined receipts.
/// # Errors
/// Preserve native fixture preparation or independently checked peer refusal.
/// # Panics
/// Fail if either scripted query is lost or timing accepts the failed read.
#[cfg(windows)]
#[test]
fn managed_pair_refuses_a_failed_opening_or_closing_adjustment_read() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for index in 0..2_usize {
        assert_managed_pair_reissue(
            &SLOTS[index],
            &ADMISSIONS[index],
            PairConfigurations::Shared,
            PairResumeDelivery::None,
            |_| Ok(()),
            PairClockCase::Native(Some(index)),
        )?;
    }
    Ok(())
}

/// Refuse one original opening coordinate through the joined Windows receiver.
/// # Errors
/// Preserve native preparation, acquisition and independent peer refusal.
/// # Panics
/// Fail if the typed observation refusal loses charged history, leaves a checked
/// span, or affects the second job. The healthy case uses the same settings.
#[cfg(windows)]
#[test]
fn managed_pair_refuses_a_failed_opening_clock_coordinate_without_losing_joined_history()
-> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let settings: RawClockAdjustment = RawClockAdjustment {
        adjustment: 0x1_0000_0011,
        increment: 0x2_0000_0023,
        periodic_adjustment_disabled: false,
    };
    let cases: [PairClockCase; 2] = [
        PairClockCase::Scripted {
            settings: [settings; 4],
            first_timing: Ok(()),
            between_timing: Ok(()),
        },
        PairClockCase::FailedOpeningCoordinate {
            settings,
            error: ClockReadError::Before(83),
        },
    ];
    for ((case, slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        assert_managed_pair_reissue(
            slot,
            admission,
            PairConfigurations::Shared,
            PairResumeDelivery::None,
            |_| Ok(()),
            case,
        )?;
    }
    Ok(())
}

/// Retain both successful adjustment reads while refusing each independent change.
/// # Errors
/// Preserve original worker admission, collection or peer failure.
/// # Panics
/// Fail if timing loses an observed adjustment change or the joined reports lose
/// original receipt custody or charged work.
#[cfg(windows)]
#[test]
fn managed_pair_retains_unequal_successful_adjustment_reads() -> Result<(), Failure> {
    use ProtectedTimingObservationRefusal::AdjustmentChanged;

    static SLOTS: [WorkerSlot; 7] = [const { WorkerSlot::new() }; 7];
    static ADMISSIONS: [ProcessAdmission; 7] = [const { ProcessAdmission::new() }; 7];
    let opening: RawClockAdjustment = RawClockAdjustment {
        adjustment: 0x1_0000_0011,
        increment: 0x2_0000_0023,
        periodic_adjustment_disabled: false,
    };
    let changed_word: RawClockAdjustment = RawClockAdjustment {
        adjustment: 0x3_0000_0011,
        ..opening
    };
    let changed_increment: RawClockAdjustment = RawClockAdjustment {
        increment: 0x4_0000_0023,
        ..opening
    };
    let changed_mode: RawClockAdjustment = RawClockAdjustment {
        periodic_adjustment_disabled: true,
        ..opening
    };
    let unchanged: PairClockCase = PairClockCase::Scripted {
        settings: [opening; 4],
        first_timing: Ok(()),
        between_timing: Ok(()),
    };
    let changed: [[PairClockCase; 2]; 3] =
        [changed_word, changed_increment, changed_mode].map(|second: RawClockAdjustment| {
            [
                PairClockCase::Scripted {
                    settings: [opening, second, second, second],
                    first_timing: Err(AdjustmentChanged),
                    between_timing: Ok(()),
                },
                PairClockCase::Scripted {
                    settings: [opening, opening, second, second],
                    first_timing: Ok(()),
                    between_timing: Err(AdjustmentChanged),
                },
            ]
        });
    for (index, case) in std::iter::once(unchanged)
        .chain(changed.into_iter().flatten())
        .enumerate()
    {
        assert_managed_pair_reissue(
            &SLOTS[index],
            &ADMISSIONS[index],
            PairConfigurations::Shared,
            PairResumeDelivery::None,
            |_| Ok(()),
            case,
        )?;
    }
    Ok(())
}

/// Observe an idle resume even without a corresponding delivered suspend.
/// # Errors
/// Preserve delivery, admission, worker result and independent peer refusal.
/// # Panics
/// Fail on a clean interval, an inherited member event or a changed receipt.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_idle_resume_invalidates_only_the_gap() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_managed_pair_reissue(
        &SLOT,
        &ADMISSION,
        PairConfigurations::Shared,
        PairResumeDelivery::BetweenJobs,
        |target: &PowerTarget| target.deliver(PowerEvent::AutomaticResume),
        #[cfg(windows)]
        PairClockCase::Native(None),
    )
}

/// Reissue the actual joined pair after delivered suspend and automatic resume.
/// # Errors
/// Preserve delivery, admission, worker result and independent peer refusal.
/// # Panics
/// Fail if suspension admits preparation or resume fails to restore the second
/// job's fresh admission under the original provider, observer and cutoff.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_reissues_after_delivered_suspend_and_automatic_resume() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_managed_pair_reissue(
        &SLOT,
        &ADMISSION,
        PairConfigurations::Distinct,
        PairResumeDelivery::BetweenJobs,
        |target: &PowerTarget| {
            target.deliver(PowerEvent::Suspending)?;
            assert!(matches!(target.prepare(), Err(Failure::Control)));
            target.deliver(PowerEvent::AutomaticResume)
        },
        #[cfg(windows)]
        PairClockCase::Native(None),
    )
}

/// Preserve a transition or source refusal in the second preparation outcome.
#[cfg(any(windows, target_os = "linux"))]
fn pair_preparation_refusal(cause: Failure) -> SourceProtectedProbeFailure {
    SourceProtectedProbeFailure::from_run_failure(RunFailed::Preparation(Failed::from(cause)))
}

/// Check that the first job has relinquished its original resources before reissue.
/// # Panics
/// Fail on missing collection, overlapping ownership or a replaced provider.
#[cfg(any(windows, target_os = "linux"))]
fn pair_first_taken(
    slot: &'static WorkerSlot,
    cutoff: Instant,
    submissions: usize,
    first_lifetime: &Weak<()>,
    provider: &OnceLock<Weak<()>>,
) {
    assert_eq!(submissions, 1);
    assert_eq!(slot.observer().poll_until(cutoff), Observation::Taken);
    assert_eq!(first_lifetime.strong_count(), 0);
    assert_eq!(provider.get().map(Weak::strong_count), Some(1));
}

/// Retain the original target and verify provider retirement at observer close.
/// # Errors
/// Refuse a duplicate subscription and return the original scripted close failure.
/// # Panics
/// Fail if the original last worker or provider has yet to retire.
#[cfg(any(windows, target_os = "linux"))]
fn pair_subscription<'a>(
    target: Arc<PowerTarget>,
    observer: &std::cell::OnceCell<Weak<PowerTarget>>,
    provider: &'a OnceLock<Weak<()>>,
    closes: &'a Cell<usize>,
    slot: &'static WorkerSlot,
    cutoff: Instant,
) -> Result<impl FnOnce() -> Result<(), NonZeroU32> + use<'a>, ()> {
    observer.set(Arc::downgrade(&target)).map_err(|_| ())?;
    Ok(move || {
        assert_eq!(slot.observer().poll_until(cutoff), Observation::Taken);
        assert_eq!(provider.get().map(Weak::strong_count), Some(0));
        closes.set(closes.get() + 1);
        drop(target);
        Err(NonZeroU32::MIN)
    })
}

/// Join both original worker jobs and observe selected power delivery boundaries.
/// # Errors
/// Preserve the transition, admission, worker result and independent peer refusal.
/// # Panics
/// Fail if a job overlaps original custody, loses receipt identity, resets the
/// cutoff, substitutes the provider, or closes before actual worker retirement.
#[cfg(any(windows, target_os = "linux"))]
fn assert_managed_pair_reissue(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    configurations: PairConfigurations,
    delivery: PairResumeDelivery,
    after_first_take: impl FnOnce(&PowerTarget) -> Result<(), Failure>,
    #[cfg(windows)] clock_case: PairClockCase,
) -> Result<(), Failure> {
    let pair: ManagedProtectedPairReport = observe_managed_pair(
        slot,
        admission,
        configurations,
        delivery,
        after_first_take,
        [None; 2],
        #[cfg(windows)]
        clock_case,
    )?;
    let second: &ManagedProtectedReport = pair
        .second()
        .ok_or(Failure::Control)?
        .map_err(|_| Failure::Control)?;
    for report in [pair.first(), second] {
        assert_pair_declaration(report, [Err(MeasurementRefusal::Unavailable); 2])?;
    }
    Ok(())
}

/// Authorize one job and bind only its own optional arithmetic declaration.
/// # Errors
/// Preserve the authority's original refusal without preparing a worker.
/// # Panics
/// Fail if the ordinary configuration supplies an implicit declaration.
#[cfg(any(windows, target_os = "linux"))]
fn pair_declared_config(
    authority: &crate::SourcePolicyAuthority,
    expected: &crate::SourceConfigurationSnapshot,
    declaration: Option<ExperimentalProfile>,
) -> Result<Config, Failure> {
    let mut config: Config = pair_loopback_config(authority, expected)?;
    assert!(config.fixture_measurement.is_none());
    config.fixture_measurement = declaration;
    Ok(config)
}

/// Inspect the original source owner after a normally joined pair member.
/// # Errors
/// Preserve an unavailable history slot or missing original processing coordinate.
/// # Panics
/// Fail if the owner retains a mapped row without a supplier or loses the observed floor.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_source_floor(
    authority: &crate::SourcePolicyAuthority,
    expected: &crate::SourceConfigurationSnapshot,
    terminal: &crate::ManagedProtectedReceipt,
) -> Result<(), Failure> {
    let history: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
        .history_slot(expected)
        .map_err(Failure::SourcePolicy)?;
    assert!(history.committed().is_none());
    if let Some(delay) = terminal.acceptance_to_join_delay() {
        let processing: Instant = terminal
            .original_worker_history()
            .history()
            .receipt()
            .accepted_at()
            .checked_add(delay)
            .ok_or(Failure::Deadline)?;
        assert_eq!(history.floor(), Some(processing));
    }
    Ok(())
}

/// Check the second member's history and independently extend the first member's
/// pair-preparation floor beyond the original joined observation.
/// # Errors
/// Preserve unavailable history or an unrepresentable preparation coordinate.
/// # Panics
/// Fail if a later history floor permits an earlier second origin or refuses equality.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_history_readback(
    authority: &crate::SourcePolicyAuthority,
    second: &crate::SourceConfigurationSnapshot,
    pair: &ManagedProtectedPairReport,
) -> Result<(), Failure> {
    use crate::nts_ke_experiment::{ProtectedPairChart, managed_preview::PairPreparation};

    if let crate::ManagedProtectedTerminal::Ordinary(terminal) = pair.first().terminal()
        && let Some(delay) = terminal.acceptance_to_join_delay()
    {
        let read: Instant = terminal
            .original_worker_history()
            .history()
            .receipt()
            .accepted_at()
            .checked_add(delay)
            .ok_or(Failure::Deadline)?;
        let before: Instant = read
            .checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?;
        let history_floor: Instant = read
            .checked_add(Duration::from_nanos(2))
            .ok_or(Failure::Deadline)?;
        let chart: &Arc<ProtectedPairChart> = pair.original_pair_chart();
        assert!(matches!(
            PairPreparation::following(chart, pair.first(), Some(history_floor)).chart_at(before),
            Err(Failure::Control)
        ));
        let admitted_chart: &Arc<ProtectedPairChart> =
            PairPreparation::following(chart, pair.first(), Some(history_floor))
                .chart_at(history_floor)?;
        assert!(Arc::ptr_eq(chart, admitted_chart));
    }
    if let Some(Ok(report)) = pair.second()
        && let crate::ManagedProtectedTerminal::Ordinary(terminal) = report.terminal()
    {
        assert_pair_source_floor(authority, second, terminal)?;
    }
    Ok(())
}

/// Reconcile both submissions, the single observer close and permanent process claim.
/// # Panics
/// Fail if the bounded pair repeats work, leaves a power owner or resets admission.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_release(
    pair: &ManagedProtectedPairReport,
    admission: &ProcessAdmission,
    submissions: &Cell<usize>,
    closes: &Cell<usize>,
    observer: &std::cell::OnceCell<Weak<PowerTarget>>,
) {
    assert_eq!((submissions.get(), closes.get()), (2, 1));
    assert_eq!(observer.get().map(Weak::strong_count), Some(0));
    assert_eq!(pair.power_unregistration_error(), Some(NonZeroU32::MIN));
    assert!(matches!(admission.claim(), Err(Failure::ProcessUsed)));
}

/// Join both original worker jobs and observe selected power delivery boundaries.
/// # Errors
/// Preserve the transition, admission, worker result and independent peer refusal.
/// # Panics
/// Fail if a job overlaps original custody, loses receipt identity, resets the
/// cutoff, substitutes the provider, or closes before actual worker retirement.
#[cfg(any(windows, target_os = "linux"))]
fn observe_managed_pair(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    configurations: PairConfigurations,
    delivery: PairResumeDelivery,
    after_first_take: impl FnOnce(&PowerTarget) -> Result<(), Failure>,
    declarations: [Option<ExperimentalProfile>; 2],
    #[cfg(windows)] clock_case: PairClockCase,
) -> Result<ManagedProtectedPairReport, Failure> {
    use std::cell::OnceCell;

    use crate::nts_ke_experiment::managed_preview::run_managed_pair_for_test;

    let mut authority: crate::SourcePolicyAuthority = pair_loopback_authority()?;
    let [first, second]: [PairLoopbackPeer; 2] =
        pair_loopback_peers(&mut authority, configurations)?;
    let config: Config = pair_declared_config(&authority, &first.expected, declarations[0])?;
    let first_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let observer: OnceCell<Weak<PowerTarget>> = OnceCell::new();
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let submissions: Cell<usize> = Cell::new(0);
    let closes: Cell<usize> = Cell::new(0);
    #[cfg(windows)]
    let presentation_reads: Cell<usize> = Cell::new(0);
    #[cfg(windows)]
    let clock_script: PairClockScript = pair_clock_script(clock_case)?;

    let pair: ManagedProtectedPairReport =
        std::thread::scope(|scope: &std::thread::Scope<'_, '_>| {
            let first_peer: PairPeerJoin<'_> =
                spawn_pair_loopback_peer(scope, &first.socket, LoopbackSuccessor::ApplyOrdinary)?;
            let second_peer: PairPeerJoin<'_> =
                spawn_pair_loopback_peer(scope, &second.socket, LoopbackSuccessor::ApplyOrdinary)?;
            let cutoff: Instant = Instant::now()
                .checked_add(WAIT.checked_mul(2).ok_or(Failure::Deadline)?)
                .ok_or(Failure::Deadline)?;
            let pair: ManagedProtectedPairReport = run_managed_pair_for_test(
                config,
                |terminal: &crate::ManagedProtectedReceipt| {
                    pair_first_taken(slot, cutoff, submissions.get(), &first_lifetime, &provider);
                    // The first member has released its history guard before second authorization.
                    assert_pair_source_floor(&authority, &first.expected, terminal)
                        .map_err(pair_preparation_refusal)?;
                    let target: Arc<PowerTarget> = observer
                        .get()
                        .and_then(Weak::upgrade)
                        .ok_or(Failure::Control)
                        .map_err(pair_preparation_refusal)?;
                    assert!(target.prepare().is_ok());
                    after_first_take(&target).map_err(pair_preparation_refusal)?;
                    pair_declared_config(&authority, &second.expected, declarations[1])
                        .map_err(pair_preparation_refusal)
                },
                cutoff,
                (slot, Some(&authority)),
                |target: Arc<PowerTarget>| {
                    pair_subscription(target, &observer, &provider, &closes, slot, cutoff)
                },
                |reservation: SubmissionReservation| {
                    let index: usize = submissions.get();
                    let remote: std::net::SocketAddr = [first.remote, second.remote]
                        .get(index)
                        .copied()
                        .ok_or(SubmitError::Control)?;
                    let hooks: Hooks = pair_retirement_hooks(observer.get(), index, delivery)?;
                    submissions.set(index + 1);
                    submit_pair_loopback(
                        reservation,
                        admission,
                        Arc::clone(&provider),
                        cutoff,
                        remote,
                        hooks,
                    )
                },
                #[cfg(windows)]
                Some(&mut |edge: ManagedClockEdge| {
                    assert_eq!(
                        matches!(edge, ManagedClockEdge::Opening),
                        presentation_reads.get().is_multiple_of(2)
                    );
                    pair_clock_read(
                        &presentation_reads,
                        &submissions,
                        slot,
                        cutoff,
                        observer.get(),
                        delivery,
                        &clock_script,
                    )
                }),
            )
            .map_err(|_| Failure::Control)?;
            assert_pair_loopback_reports(
                &pair,
                [
                    (first_peer, &first.expected),
                    (second_peer, &second.expected),
                ],
                cutoff,
                configurations,
                delivery,
                #[cfg(windows)]
                presentation_reads.get(),
                #[cfg(windows)]
                &clock_script,
            )?;
            Ok::<ManagedProtectedPairReport, Failure>(pair)
        })?;

    assert_pair_release(&pair, admission, &submissions, &closes, &observer);
    assert_pair_history_readback(&authority, &second.expected, &pair)?;
    Ok(pair)
}

/// Keep an already joined first job and refuse the second after a delivered suspend.
/// # Errors
/// Preserve the actual first job and independent peer refusals.
/// # Panics
/// Fail if the suspended attempt reserves or submits another worker or loses first history.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_delivered_suspend_between_jobs_refuses_second_submission() -> Result<(), Failure> {
    use std::cell::OnceCell;

    use crate::nts_ke_experiment::managed_preview::{
        ManagedProtectedPairReport, run_managed_pair_for_test,
    };
    use crate::nts_ke_experiment::power_target::{PowerEvent, PowerTarget};

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut authority: crate::SourcePolicyAuthority = pair_loopback_authority()?;
    let first: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    let second: PairLoopbackPeer = pair_loopback_peer(&mut authority, 1)?;
    let config: Config = pair_loopback_config(&authority, &first.expected)?;
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let observer: OnceCell<Arc<PowerTarget>> = OnceCell::new();
    let submissions: Cell<usize> = Cell::new(0);
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let preparation_refusal = |cause: Failure| {
        SourceProtectedProbeFailure::from_run_failure(RunFailed::Preparation(Failed::from(cause)))
    };

    let report: ManagedProtectedPairReport =
        std::thread::scope(|scope: &std::thread::Scope<'_, '_>| {
            let peer: PairPeerJoin<'_> =
                spawn_pair_loopback_peer(scope, &first.socket, LoopbackSuccessor::ApplyOrdinary)?;
            let report: ManagedProtectedPairReport = run_managed_pair_for_test(
                config,
                |_| {
                    assert_eq!(SLOT.observer().poll_until(cutoff), Observation::Taken);
                    let target: &Arc<PowerTarget> = observer
                        .get()
                        .ok_or_else(|| preparation_refusal(Failure::Control))?;
                    target
                        .deliver(PowerEvent::Suspending)
                        .map_err(preparation_refusal)?;
                    pair_loopback_config(&authority, &second.expected).map_err(preparation_refusal)
                },
                cutoff,
                (&SLOT, None),
                |target: Arc<PowerTarget>| {
                    observer.set(Arc::clone(&target)).map_err(|_| ())?;
                    Ok(move || {
                        assert_eq!(SLOT.observer().poll_until(cutoff), Observation::Taken);
                        drop(target);
                        Ok(())
                    })
                },
                |reservation: SubmissionReservation| {
                    let index: usize = submissions.replace(submissions.get() + 1);
                    if index != 0 {
                        return Err(SubmitError::Control);
                    }
                    submit_pair_loopback(
                        reservation,
                        &ADMISSION,
                        Arc::clone(&provider),
                        cutoff,
                        first.remote,
                        Hooks::none(),
                    )
                },
                #[cfg(windows)]
                None,
            )
            .map_err(|_| Failure::Control)?;
            let observations: [LoopbackPeerLeg<Instant>; 2] =
                peer.join().map_err(|_| Failure::Control)??;
            assert_pair_loopback_report(report.first(), &first.expected, cutoff, observations)?;
            #[cfg(windows)]
            {
                let refusal: ProtectedTimingObservationRefusal =
                    ProtectedTimingObservationRefusal::PresentationUnavailable;
                let first: &ManagedProtectedReport = report.first();
                assert_eq!(first.check_timing_observations(), Err(refusal));
                let crate::ManagedProtectedTerminal::Ordinary(terminal) = first.terminal() else {
                    return Err(Failure::Control);
                };
                assert_eq!(
                    [
                        first.first().ok_or(Failure::Control)?.admission(),
                        terminal.admission()
                    ],
                    [ProtectedReceiptAdmission::ClockObservations(refusal); 2],
                );
            }
            Ok::<ManagedProtectedPairReport, Failure>(report)
        })?;

    let refused: &SourceProtectedProbeFailure = report
        .second()
        .ok_or(Failure::Control)?
        .err()
        .ok_or(Failure::Control)?;
    assert_eq!(refused.labels(), ("currentness", "control"));
    assert_unjoined_pair_observations(&report);
    assert_eq!(submissions.get(), 1);
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    assert_eq!(report.power_unregistration_error(), None);
    assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
    Ok(())
}

/// Require two normal joins before exposing observations across an invocation boundary.
/// # Panics
/// Fail if a missing or refused second join supplies timing or idle delivery evidence.
#[cfg(any(windows, target_os = "linux"))]
fn assert_unjoined_pair_observations(report: &ManagedProtectedPairReport) {
    assert_eq!(report.power_observation_between_jobs(), None);
    assert!(matches!(report.nominal_references(), Ok(None)));
    assert!(
        report.receive_ages_at_pair_join().is_none(),
        "an incomplete join must withhold pair ages"
    );
    #[cfg(windows)]
    assert_eq!(report.clock_observations_between_jobs(), None);
}

/// Refuse the first member before subscription or submission while another
/// owner retains its catalogue history.
/// # Errors
/// Preserve an unavailable controlled source or history owner.
/// # Panics
/// Fail if contention acquires work or changes the original history.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_refuses_contended_first_history() -> Result<(), Failure> {
    use crate::nts_ke_experiment::managed_preview::run_managed_pair_for_test;

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut authority: crate::SourcePolicyAuthority = pair_loopback_authority()?;
    let first: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    let config: Config = pair_loopback_config(&authority, &first.expected)?;
    let lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let mut held: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
        .history_slot(&first.expected)
        .map_err(Failure::SourcePolicy)?;
    let floor: Instant = Instant::now();
    {
        let mut previous: crate::nts_ke_experiment::receiving::SourceAttempt<'_> =
            held.begin(&first.expected).map_err(Failure::SourcePolicy)?;
        previous.observe(floor).map_err(|_| Failure::Control)?;
    }
    let calls: Cell<usize> = Cell::new(0);
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let outcome: Result<ManagedProtectedPairReport, SourceProtectedProbeFailure> =
        run_managed_pair_for_test(
            config,
            |_: &crate::ManagedProtectedReceipt| {
                calls.set(calls.get() + 1);
                Err(pair_preparation_refusal(Failure::Control))
            },
            cutoff,
            (&SLOT, Some(&authority)),
            |_: Arc<PowerTarget>| {
                calls.set(calls.get() + 1);
                Ok(|| Ok(()))
            },
            |reservation: SubmissionReservation| {
                calls.set(calls.get() + 1);
                submit_pair_loopback(
                    reservation,
                    &ADMISSION,
                    Arc::new(OnceLock::new()),
                    cutoff,
                    first.remote,
                    Hooks::none(),
                )
            },
            #[cfg(windows)]
            None,
        );
    let Err(refused) = outcome else {
        return Err(Failure::Control);
    };
    assert_eq!(
        refused.source_policy_error(),
        Some(crate::SourcePolicyError::Contended)
    );
    assert_eq!(refused.power_unregistration_error(), None);
    assert_eq!(calls.get(), 0);
    assert_eq!(lifetime.strong_count(), 0);
    assert_eq!(held.floor(), Some(floor));
    assert!(held.committed().is_none());
    assert_eq!(SLOT.observer().poll_until(cutoff), Observation::Unused);
    assert!(ADMISSION.claim().is_ok());
    Ok(())
}

/// Independently choose the second member's expected admission and history access.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy, PartialEq, Eq)]
enum PairHistorySecond {
    /// The second catalogue position remains held across the first join.
    Contended,
    /// The second origin follows joined receiving but precedes the later history read.
    BeforeFloor,
    /// The second origin equals the later history read.
    AtFloor,
}

/// Exercise the actual pair handoff, including the catalogue's second lock refusal.
/// # Errors
/// Preserve the actual worker, peer or history preparation failure.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_rechecks_original_history_floor_and_second_custody() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    for ((slot, admission), case) in SLOTS.iter().zip(&ADMISSIONS).zip([
        PairHistorySecond::Contended,
        PairHistorySecond::BeforeFloor,
        PairHistorySecond::AtFloor,
    ]) {
        assert_pair_history_second(slot, admission, case)?;
    }
    Ok(())
}

/// Witness one actual pair, retaining its catalogue, peer and worker owners.
#[cfg(any(windows, target_os = "linux"))]
struct PairHistoryRun<'a> {
    /// Original source catalogue.
    authority: &'a crate::SourcePolicyAuthority,
    /// Separate source and UDP endpoint for the first member.
    first: &'a PairLoopbackPeer,
    /// Separate source and UDP endpoint for the second member.
    second: &'a PairLoopbackPeer,
    /// Permanent slot reused only after physical collection.
    slot: &'static WorkerSlot,
    /// Permanent process admission.
    admission: &'static ProcessAdmission,
    /// One original pair cutoff.
    cutoff: Instant,
    /// Witness of first configuration retirement.
    first_lifetime: Weak<()>,
    /// The first member's independently scripted joined reads.
    clock: Arc<PairReceivingClock>,
    /// Original power subscription witness.
    observer: std::cell::OnceCell<Weak<PowerTarget>>,
    /// Original provider witness.
    provider: Arc<OnceLock<Weak<()>>>,
    /// Actual submission calls.
    submissions: Cell<usize>,
    /// Actual observer close calls.
    closes: Cell<usize>,
    /// Independently observed time after the first worker finishes.
    completed_at: Cell<Option<Instant>>,
    /// Original history floor observed before second preparation.
    retained_floor: Cell<Option<Instant>>,
}

#[cfg(any(windows, target_os = "linux"))]
impl PairHistoryRun<'_> {
    /// Inspect the first completed member and choose the second origin.
    /// # Errors
    /// Preserve missing chronology, source or preparation evidence.
    fn second_config(
        &self,
        terminal: &crate::ManagedProtectedReceipt,
        case: PairHistorySecond,
    ) -> Result<Config, SourceProtectedProbeFailure> {
        pair_first_taken(
            self.slot,
            self.cutoff,
            self.submissions.get(),
            &self.first_lifetime,
            &self.provider,
        );
        let floor: Instant = pair_later_history_read(
            self.authority,
            &self.first.expected,
            terminal,
            &self.clock,
            self.completed_at.get(),
        )
        .map_err(pair_preparation_refusal)?;
        self.retained_floor.set(Some(floor));
        let mut config: Config = pair_loopback_config(self.authority, &self.second.expected)
            .map_err(pair_preparation_refusal)?;
        config.fixture_origin = Some(if case == PairHistorySecond::BeforeFloor {
            floor
                .checked_sub(Duration::from_nanos(1))
                .ok_or_else(|| pair_preparation_refusal(Failure::Deadline))?
        } else {
            floor
        });
        Ok(config)
    }

    /// Submit one actual member and separately observe first-worker completion.
    /// # Errors
    /// Retain an unexpected submission attempt; preserve actual submission failure.
    fn submit(
        &self,
        reservation: SubmissionReservation,
        admits_second: bool,
    ) -> Result<crate::nts_ke_experiment::job::SubmittedJob, SubmitError> {
        let index: usize = self.submissions.replace(self.submissions.get() + 1);
        if index != 0 && !admits_second {
            return Err(SubmitError::Control);
        }
        let remote: std::net::SocketAddr = [self.first.remote, self.second.remote]
            .get(index)
            .copied()
            .ok_or(SubmitError::Control)?;
        let submitted: crate::nts_ke_experiment::job::SubmittedJob = submit_pair_loopback(
            reservation,
            self.admission,
            Arc::clone(&self.provider),
            self.cutoff,
            remote,
            Hooks::none(),
        )?;
        if index == 0 && wait_for_unjoined_successor(self.slot).is_ok() {
            // Observe a distinct real monotonic reading after the worker finished.
            std::thread::sleep(Duration::from_millis(1));
            self.completed_at.set(Some(Instant::now()));
        }
        Ok(submitted)
    }

    /// Run the real pair owner and independently join both admitted peers.
    /// # Errors
    /// Preserve the actual controlled source, worker or peer refusal.
    fn run(
        &self,
        config: Config,
        case: PairHistorySecond,
    ) -> Result<ManagedProtectedPairReport, Failure> {
        use crate::nts_ke_experiment::managed_preview::run_managed_pair_for_test;
        #[cfg(windows)]
        let presentation_reads: Cell<usize> = Cell::new(0);
        #[cfg(windows)]
        let clock_script: PairClockScript = pair_clock_script(PairClockCase::Native(None))?;
        let admitted: bool = case == PairHistorySecond::AtFloor;
        std::thread::scope(|scope: &std::thread::Scope<'_, '_>| {
            let first_peer: PairPeerJoin<'_> = spawn_pair_loopback_peer(
                scope,
                &self.first.socket,
                LoopbackSuccessor::ApplyOrdinary,
            )?;
            let second_peer: Option<PairPeerJoin<'_>> = admitted
                .then(|| {
                    spawn_pair_loopback_peer(
                        scope,
                        &self.second.socket,
                        LoopbackSuccessor::ApplyOrdinary,
                    )
                })
                .transpose()?;
            let pair: ManagedProtectedPairReport = run_managed_pair_for_test(
                config,
                |terminal: &crate::ManagedProtectedReceipt| self.second_config(terminal, case),
                self.cutoff,
                (self.slot, Some(self.authority)),
                |target: Arc<PowerTarget>| {
                    pair_subscription(
                        target,
                        &self.observer,
                        &self.provider,
                        &self.closes,
                        self.slot,
                        self.cutoff,
                    )
                },
                |reservation: SubmissionReservation| self.submit(reservation, admitted),
                #[cfg(windows)]
                Some(&mut |_: ManagedClockEdge| {
                    pair_clock_read(
                        &presentation_reads,
                        &self.submissions,
                        self.slot,
                        self.cutoff,
                        self.observer.get(),
                        PairResumeDelivery::None,
                        &clock_script,
                    )
                }),
            )
            .map_err(|_| Failure::Control)?;
            let first_observations: [LoopbackPeerLeg<Instant>; 2] =
                first_peer.join().map_err(|_| Failure::Control)??;
            assert_pair_loopback_report(
                pair.first(),
                &self.first.expected,
                self.cutoff,
                first_observations,
            )?;
            self.assert_second(&pair, second_peer, case)?;
            Ok(pair)
        })
    }

    /// Check the selected second outcome, exact origin and original peer history.
    /// # Errors
    /// Preserve missing or refused controlled observations.
    /// # Panics
    /// Fail if the wrong gate refused, equality was refused or a refused pair exposes joined observations.
    fn assert_second(
        &self,
        pair: &ManagedProtectedPairReport,
        peer: Option<PairPeerJoin<'_>>,
        case: PairHistorySecond,
    ) -> Result<(), Failure> {
        let outcome: Result<&ManagedProtectedReport, &SourceProtectedProbeFailure> =
            pair.second().ok_or(Failure::Control)?;
        if let Some(peer) = peer {
            let observations: [LoopbackPeerLeg<Instant>; 2] =
                peer.join().map_err(|_| Failure::Control)??;
            let report: &ManagedProtectedReport = outcome.map_err(|_| Failure::Control)?;
            assert_pair_loopback_report(report, &self.second.expected, self.cutoff, observations)?;
            let receipt: &crate::ManagedProtectedReceipt =
                report.first().ok_or(Failure::Control)?;
            let floor: Instant = self.retained_floor.get().ok_or(Failure::Control)?;
            assert_eq!(receipt.component_authentication_bracket(), Some([floor; 2]));
            assert_pair_history_readback(self.authority, &self.second.expected, pair)?;
        } else {
            let refused: &SourceProtectedProbeFailure = outcome.err().ok_or(Failure::Control)?;
            if case == PairHistorySecond::Contended {
                assert_eq!(
                    refused.source_policy_error(),
                    Some(crate::SourcePolicyError::Contended)
                );
            } else {
                assert_eq!(refused.labels(), ("currentness", "control"));
                assert_eq!(refused.source_policy_error(), None);
            }
            assert_unjoined_pair_observations(pair);
        }
        Ok(())
    }

    /// Inspect actual submission counts, worker retirement and unchanged first history.
    /// # Errors
    /// Preserve an unavailable original history or peer readback.
    /// # Panics
    /// Fail if the pair repeats work, loses the first floor or retains provider custody.
    fn assert_retired(
        &self,
        pair: &ManagedProtectedPairReport,
        admitted: bool,
    ) -> Result<(), Failure> {
        assert_eq!(
            (self.submissions.get(), self.closes.get()),
            (1 + usize::from(admitted), 1)
        );
        assert_eq!(self.observer.get().map(Weak::strong_count), Some(0));
        assert_eq!(self.provider.get().map(Weak::strong_count), Some(0));
        assert_eq!(pair.power_unregistration_error(), Some(NonZeroU32::MIN));
        assert!(matches!(self.admission.claim(), Err(Failure::ProcessUsed)));
        let first_owner: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = self
            .authority
            .history_slot(&self.first.expected)
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(first_owner.floor(), self.retained_floor.get());
        assert!(first_owner.committed().is_none());
        assert_loopback_custody(
            self.slot,
            &self.second.socket,
            &self.first_lifetime,
            LoopbackSuccessor::ApplyOrdinary,
        )
    }
}

/// Require guarded processing of the original mapped receipt after actual
/// worker completion, using an independent observation before the joined take.
/// # Errors
/// Preserve the actual controlled source, mapping or worker failure.
/// # Panics
/// Fail if a contended or refused second job changes its prior history.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_history_second(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    case: PairHistorySecond,
) -> Result<(), Failure> {
    use crate::nts_ke_experiment::receiving::{HistoryMapping, HistoryMappingOwner, SourceHistory};
    use std::cell::OnceCell;
    use std::num::NonZeroU64;
    use std::sync::MutexGuard;

    let mut authority: crate::SourcePolicyAuthority = pair_loopback_authority()?;
    let [mut first, second]: [PairLoopbackPeer; 2] =
        pair_loopback_peers(&mut authority, PairConfigurations::Distinct)?;
    first.expected = authority
        .replace_source_scale(&first.expected, SourceScale::UnsmearedUtc)
        .map_err(Failure::SourcePolicy)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(WAIT.checked_mul(2).ok_or(Failure::Deadline)?)
        .ok_or(Failure::Deadline)?;
    let mapping: HistoryMapping = persistent_source::controlled_mapping(
        &first.expected,
        start..cutoff,
        Duration::from_nanos(2),
        false,
        WAIT,
        WAIT,
    )?;
    let mapping: Arc<HistoryMappingOwner> =
        Arc::new(HistoryMappingOwner::new(NonZeroU64::MIN, mapping));
    let clock: Arc<PairReceivingClock> = Arc::new(PairReceivingClock {
        offsets_ns: [0, 0],
        expires_after_ns: None,
        reads: [const { OnceLock::new() }; 2],
    });
    let mut config: Config = pair_loopback_config(&authority, &first.expected)?;
    config.fixture_pair_clock = Some(Arc::clone(&clock));
    config.fixture_pair_mapping = Some(mapping.lease().ok_or(Failure::Control)?);
    let run: PairHistoryRun<'_> = PairHistoryRun {
        authority: &authority,
        first: &first,
        second: &second,
        slot,
        admission,
        cutoff,
        first_lifetime: Arc::downgrade(&config.lifetime),
        clock,
        observer: OnceCell::new(),
        provider: Arc::new(OnceLock::new()),
        submissions: Cell::new(0),
        closes: Cell::new(0),
        completed_at: Cell::new(None),
        retained_floor: Cell::new(None),
    };
    let mut second_owner: Option<MutexGuard<'_, SourceHistory>> = (case
        == PairHistorySecond::Contended)
        .then(|| authority.history_slot(&second.expected))
        .transpose()
        .map_err(Failure::SourcePolicy)?;
    let initial_second_floor: Option<Instant> = if let Some(held) = &mut second_owner {
        let mut prior: crate::nts_ke_experiment::receiving::SourceAttempt<'_> = held
            .begin(&second.expected)
            .map_err(Failure::SourcePolicy)?;
        prior.observe(start).map_err(|_| Failure::Control)?;
        Some(start)
    } else {
        None
    };
    let admitted: bool = case == PairHistorySecond::AtFloor;
    let pair: ManagedProtectedPairReport = run.run(config, case)?;
    run.assert_retired(&pair, admitted)?;
    if !admitted {
        let held: MutexGuard<'_, SourceHistory> = match second_owner.take() {
            Some(held) => held,
            None => authority
                .history_slot(&second.expected)
                .map_err(Failure::SourcePolicy)?,
        };
        assert_eq!(held.floor(), initial_second_floor);
        assert!(held.committed().is_none());
    }
    Ok(())
}

/// Read the actual later guarded source observation while the second job is dormant.
/// # Errors
/// Refuse absent original timing evidence or an unavailable source history.
/// # Panics
/// Fail if an earlier receipt refusal masked the later mapping check or its read.
#[cfg(any(windows, target_os = "linux"))]
fn pair_later_history_read(
    authority: &crate::SourcePolicyAuthority,
    expected: &crate::SourceConfigurationSnapshot,
    terminal: &crate::ManagedProtectedReceipt,
    clock: &PairReceivingClock,
    completed_at: Option<Instant>,
) -> Result<Instant, Failure> {
    assert_eq!(
        terminal.admission(),
        ProtectedReceiptAdmission::MappingUncertainty
    );
    let commit: Instant = terminal.committed_at();
    assert_eq!(
        clock.reads.each_ref().map(OnceLock::get),
        [Some(&commit); 2]
    );
    let completed: Instant = completed_at.ok_or(Failure::Control)?;
    let history: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
        .history_slot(expected)
        .map_err(Failure::SourcePolicy)?;
    let floor: Instant = history.floor().ok_or(Failure::Control)?;
    assert!(commit < completed && completed <= floor);
    assert!(history.committed().is_none());
    Ok(floor)
}

/// Select controlled receiving reads relative to each job's actual terminal commit.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy)]
enum PairReadSequence {
    /// Both receiving reads advance before the shared cutoff.
    Forward,
    /// Select the first processing read around each job's own terminal commit.
    CommitBoundary([std::cmp::Ordering; 2]),
    /// The second observation reverses without erasing the higher first observation.
    Reversed,
    /// The first job's final observation reaches its shorter deadline.
    FirstAtExpiry,
    /// The first job advances normally, then the second terminal read reaches expiry.
    SecondAtExpiry,
}

/// Put the initial read one tick around the original commit and the final read two ticks later.
#[cfg(any(windows, target_os = "linux"))]
const fn commit_offsets(order: std::cmp::Ordering) -> [i64; 2] {
    use std::cmp::Ordering::{Equal, Greater, Less};

    match order {
        Less => [-1, 2],
        Equal => [0, 2],
        Greater => [1, 2],
    }
}

/// Select which snapshot the second job presents after an equal-valued replacement.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy)]
enum PairReplacementRevision {
    /// Present the original, now withdrawn revision.
    Original,
    /// Present the newly issued revision of the same source.
    Current,
    /// Use a fresh revision with an original reading one tick around the terminal commit.
    AtCommit(std::cmp::Ordering),
    /// Set the new origin relative to the later of the first job's two receiving reads.
    AtReceivingRead(PairReadSequence, std::cmp::Ordering),
}

#[cfg(any(windows, target_os = "linux"))]
impl PairReplacementRevision {
    /// Anchor each bounded script to the real commit, never to the guard's retained value.
    fn receiving_clock(self) -> Option<Arc<PairReceivingClock>> {
        use std::cmp::Ordering::{Equal, Greater, Less};

        let (offsets_ns, expires_after_ns): ([i64; 2], Option<u64>) = match self {
            Self::Original | Self::Current => return None,
            // Isolate the commit bound even when both receiving reads precede it.
            Self::AtCommit(Less) => ([-1, -1], None),
            Self::AtCommit(Equal | Greater) => ([0, 0], None),
            Self::AtReceivingRead(
                PairReadSequence::Forward | PairReadSequence::SecondAtExpiry,
                _,
            ) => ([1, 2], None),
            Self::AtReceivingRead(PairReadSequence::CommitBoundary([first, _]), _) => {
                (commit_offsets(first), None)
            }
            Self::AtReceivingRead(PairReadSequence::Reversed, _) => ([2, 1], None),
            Self::AtReceivingRead(PairReadSequence::FirstAtExpiry, _) => ([1, 2], Some(2)),
        };
        Some(Arc::new(PairReceivingClock {
            offsets_ns,
            expires_after_ns,
            reads: [const { OnceLock::new() }; 2],
        }))
    }

    /// Issue an independent two-read script for the replacement job alone.
    /// Only the selected expiry shortens this job's window at its terminal read.
    fn second_receiving_clock(self) -> Arc<PairReceivingClock> {
        let expires: bool = matches!(
            self,
            Self::AtReceivingRead(PairReadSequence::SecondAtExpiry, _)
        );
        Arc::new(PairReceivingClock {
            offsets_ns: match self {
                Self::AtReceivingRead(PairReadSequence::CommitBoundary([_, second]), _) => {
                    commit_offsets(second)
                }
                _ => [5, 11],
            },
            expires_after_ns: expires.then_some(11),
            reads: [const { OnceLock::new() }; 2],
        })
    }

    /// Select the expected peer and submission count independently of the actual readings.
    const fn admits_second(self) -> bool {
        use std::cmp::Ordering::{Equal, Greater, Less};

        match self {
            Self::Original | Self::AtCommit(Less) | Self::AtReceivingRead(_, Less) => false,
            Self::Current
            | Self::AtCommit(Equal | Greater)
            | Self::AtReceivingRead(_, Equal | Greater) => true,
        }
    }
}

/// Exercise the dormant second job at the original first terminal commit and both neighbors.
/// # Errors
/// Preserve the actual preparation, loopback or collection refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_requires_second_origin_at_or_after_terminal_commit() -> Result<(), Failure> {
    use std::cmp::Ordering::{Equal, Greater, Less};

    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    for ((slot, admission), order) in SLOTS.iter().zip(&ADMISSIONS).zip([Equal, Greater, Less]) {
        assert_pair_replacement_revision(
            slot,
            admission,
            PairReplacementRevision::AtCommit(order),
        )?;
    }
    Ok(())
}

/// A new source revision cannot reopen time before a joined receiving observation.
/// # Errors
/// Preserve the actual preparation, loopback or collection refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_refuses_second_origin_one_tick_before_joined_read() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_pair_replacement_revision(
        &SLOT,
        &ADMISSION,
        PairReplacementRevision::AtReceivingRead(
            PairReadSequence::Forward,
            std::cmp::Ordering::Less,
        ),
    )
}

/// A second origin equal to the latest receiving read remains usable. Only
/// the timely second terminal read can supply ages for the whole pair.
/// # Errors
/// Preserve the actual preparation, loopback or collection refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_accepts_second_origin_at_joined_read() -> Result<(), Failure> {
    use std::cmp::Ordering::{Equal, Greater, Less};

    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static ADMISSIONS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
    let sequences: [PairReadSequence; 6] = [
        PairReadSequence::Forward,
        PairReadSequence::SecondAtExpiry,
        PairReadSequence::CommitBoundary([Equal, Equal]),
        PairReadSequence::CommitBoundary([Greater, Greater]),
        PairReadSequence::CommitBoundary([Less, Greater]),
        PairReadSequence::CommitBoundary([Greater, Less]),
    ];
    for ((slot, admission), sequence) in SLOTS.iter().zip(&ADMISSIONS).zip(sequences) {
        assert_pair_replacement_revision(
            slot,
            admission,
            PairReplacementRevision::AtReceivingRead(sequence, Equal),
        )?;
    }
    Ok(())
}

/// A second origin just after receiving retains the shared cutoff and provider.
/// # Errors
/// Preserve the actual preparation, loopback or collection refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_accepts_second_origin_one_tick_after_joined_read() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_pair_replacement_revision(
        &SLOT,
        &ADMISSION,
        PairReplacementRevision::AtReceivingRead(
            PairReadSequence::Forward,
            std::cmp::Ordering::Greater,
        ),
    )
}

/// A refused backward read cannot lower the bound inherited from the first receipt.
/// # Errors
/// Preserve an incomplete controlled operation or missing observation.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_uses_greatest_joined_read_after_regression() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    assert_refused_pair_read(PairReadSequence::Reversed, &SLOTS, &ADMISSIONS)
}

/// An expired read still orders the jobs without expiring the shared chart.
/// # Errors
/// Preserve an incomplete controlled operation or missing observation.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_keeps_expired_joined_read_before_shared_cutoff() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    assert_refused_pair_read(PairReadSequence::FirstAtExpiry, &SLOTS, &ADMISSIONS)
}

/// Require a refused receiving read to preserve the boundary and permit equality.
/// # Errors
/// Preserve the independent worker or peer failure for either neighbor.
#[cfg(any(windows, target_os = "linux"))]
fn assert_refused_pair_read(
    sequence: PairReadSequence,
    slots: &'static [WorkerSlot; 2],
    admissions: &'static [ProcessAdmission; 2],
) -> Result<(), Failure> {
    use std::cmp::Ordering::{Equal, Less};

    for ((slot, admission), order) in slots.iter().zip(admissions).zip([Less, Equal]) {
        assert_pair_replacement_revision(
            slot,
            admission,
            PairReplacementRevision::AtReceivingRead(sequence, order),
        )?;
    }
    Ok(())
}

/// Revalidate the second source revision after the first job's actual joined take.
/// # Errors
/// Preserve the worker, peer, or source fixture refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_rechecks_equal_definition_replacement_before_second_submission()
-> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for ((slot, admission), revision) in SLOTS.iter().zip(&ADMISSIONS).zip([
        PairReplacementRevision::Original,
        PairReplacementRevision::Current,
    ]) {
        assert_pair_replacement_revision(slot, admission, revision)?;
    }
    Ok(())
}

/// Choose the new origin from the original commit or the independent receiving readback.
/// # Errors
/// Preserve absent clock evidence or an unrepresentable neighbor as a fixture refusal.
/// # Panics
/// Fail if the actual reads or terminal refusal differ from the independent
/// sequence, or if a receiving neighbor falls outside the original window.
#[cfg(any(windows, target_os = "linux"))]
fn pair_fixture_origin(
    revision: PairReplacementRevision,
    terminal: &crate::ManagedProtectedReceipt,
    clock: Option<&PairReceivingClock>,
    cutoff: Instant,
) -> Result<Option<Instant>, Failure> {
    use std::cmp::Ordering::{Equal, Greater, Less};

    let Some(clock) = clock else {
        assert!(matches!(
            revision,
            PairReplacementRevision::Original | PairReplacementRevision::Current
        ));
        return Ok(None);
    };
    let [Some(&first), Some(&second)] = clock.reads.each_ref().map(OnceLock::get) else {
        return Err(Failure::Control);
    };
    let commit: Instant = terminal.committed_at();
    let deadline_refused: bool = terminal.admission() == ProtectedReceiptAdmission::Deadline;
    let (reference, order): (Instant, std::cmp::Ordering) = match revision {
        PairReplacementRevision::Original | PairReplacementRevision::Current => {
            return Err(Failure::Control);
        }
        PairReplacementRevision::AtCommit(order) => {
            let expected: Instant = if order == Less {
                commit
                    .checked_sub(Duration::from_nanos(1))
                    .ok_or(Failure::Control)?
            } else {
                commit
            };
            assert!(
                [first, second] == [expected; 2],
                "first-job reads must match the selected commit boundary"
            );
            assert_eq!(deadline_refused, order == Less);
            (commit, order)
        }
        PairReplacementRevision::AtReceivingRead(sequence, order) => {
            let earlier: Instant = commit
                .checked_add(Duration::from_nanos(1))
                .ok_or(Failure::Control)?;
            let later: Instant = commit
                .checked_add(Duration::from_nanos(2))
                .ok_or(Failure::Control)?;
            let expected: [Instant; 2] = match sequence {
                PairReadSequence::Forward
                | PairReadSequence::FirstAtExpiry
                | PairReadSequence::SecondAtExpiry => [earlier, later],
                PairReadSequence::Reversed => [later, earlier],
                PairReadSequence::CommitBoundary([initial, _]) => {
                    assert_eq!(first.cmp(&commit), initial);
                    [first, later]
                }
            };
            assert!(
                [first, second] == expected,
                "first-job reads must follow the selected script"
            );
            assert_eq!(
                deadline_refused,
                matches!(
                    sequence,
                    PairReadSequence::Reversed | PairReadSequence::FirstAtExpiry
                )
            );
            (later, order)
        }
    };
    let origin: Instant = match order {
        Less => reference.checked_sub(Duration::from_nanos(1)),
        Equal => Some(reference),
        Greater => reference.checked_add(Duration::from_nanos(1)),
    }
    .ok_or(Failure::Control)?;
    if matches!(revision, PairReplacementRevision::AtReceivingRead(_, _)) {
        assert!(commit < origin && origin < cutoff);
        assert_eq!(origin.cmp(&reference), order);
    }
    Ok(Some(origin))
}

/// Issue a new scale revision and retain it even if presenting the old snapshot fails.
/// # Errors
/// Propagate the actual policy or protected configuration refusal before preparation.
/// # Panics
/// Fail if replacement changes the logical source or reuses the old revision.
#[cfg(any(windows, target_os = "linux"))]
fn pair_replacement_config(
    authority: &mut crate::SourcePolicyAuthority,
    previous: &crate::SourceConfigurationSnapshot,
    replacement: &mut Option<crate::SourceConfigurationSnapshot>,
    revision: PairReplacementRevision,
) -> Result<Config, Failure> {
    let issued: crate::SourceConfigurationSnapshot = authority
        .replace_source_scale(previous, previous.declared_scale())
        .map_err(Failure::SourcePolicy)?;
    assert!(
        issued
            .source_identity()
            .same_source(previous.source_identity())
    );
    assert!(!issued.same_configuration(previous));
    let current: &crate::SourceConfigurationSnapshot = replacement.insert(issued);
    let expected: &crate::SourceConfigurationSnapshot = match revision {
        PairReplacementRevision::Original => previous,
        PairReplacementRevision::Current
        | PairReplacementRevision::AtCommit(_)
        | PairReplacementRevision::AtReceivingRead(_, _) => current,
    };
    pair_loopback_config(authority, expected)
}

/// Replace the source after both first-job receipts have joined, then offer the
/// selected revision to the real protected-configuration issuer.
/// # Errors
/// Preserve setup, original peer, or worker refusal.
/// # Panics
/// Fail if replacement changes logical source, permits a stale second submission,
/// drops the first history or closes the observer more than once.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_replacement_revision(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    revision: PairReplacementRevision,
) -> Result<(), Failure> {
    use std::cell::OnceCell;

    use crate::SourceConfigurationSnapshot;
    use crate::nts_ke_experiment::managed_preview::run_managed_pair_for_test;

    let mut authority: crate::SourcePolicyAuthority = pair_loopback_authority()?;
    let [first, second]: [PairLoopbackPeer; 2] =
        pair_loopback_peers(&mut authority, PairConfigurations::Shared)?;
    let mut config: Config = pair_loopback_config(&authority, &first.expected)?;
    let clock: Option<Arc<PairReceivingClock>> = revision.receiving_clock();
    let second_clock: Arc<PairReceivingClock> = revision.second_receiving_clock();
    config.fixture_pair_clock = clock.as_ref().map(Arc::clone);
    let first_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let observer: OnceCell<Weak<PowerTarget>> = OnceCell::new();
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let submissions: Cell<usize> = Cell::new(0);
    let closes: Cell<usize> = Cell::new(0);
    let cutoff: Instant = Instant::now()
        .checked_add(WAIT.checked_mul(2).ok_or(Failure::Deadline)?)
        .ok_or(Failure::Deadline)?;
    std::thread::scope(|scope: &std::thread::Scope<'_, '_>| {
        let first_peer: PairPeerJoin<'_> =
            spawn_pair_loopback_peer(scope, &first.socket, LoopbackSuccessor::ApplyOrdinary)?;
        let admitted: bool = revision.admits_second();
        let second_peer: Option<PairPeerJoin<'_>> = admitted
            .then(|| {
                spawn_pair_loopback_peer(scope, &second.socket, LoopbackSuccessor::ApplyOrdinary)
            })
            .transpose()?;
        let mut replacement: Option<SourceConfigurationSnapshot> = None;
        let mut origin: Option<Instant> = None;
        let pair: ManagedProtectedPairReport = run_managed_pair_for_test(
            config,
            |terminal: &crate::ManagedProtectedReceipt| {
                pair_first_taken(slot, cutoff, submissions.get(), &first_lifetime, &provider);
                let mut config: Config = pair_replacement_config(
                    &mut authority,
                    &second.expected,
                    &mut replacement,
                    revision,
                )
                .map_err(pair_preparation_refusal)?;
                origin = pair_fixture_origin(revision, terminal, clock.as_deref(), cutoff)
                    .map_err(pair_preparation_refusal)?;
                config.fixture_origin = origin;
                config.fixture_pair_clock = Some(Arc::clone(&second_clock));
                Ok(config)
            },
            cutoff,
            (slot, None),
            |target: Arc<PowerTarget>| {
                pair_subscription(target, &observer, &provider, &closes, slot, cutoff)
            },
            |reservation: SubmissionReservation| {
                let index: usize = submissions.replace(submissions.get() + 1);
                if index != 0 && !admitted {
                    return Err(SubmitError::Control);
                }
                let remote: std::net::SocketAddr = [first.remote, second.remote]
                    .get(index)
                    .copied()
                    .ok_or(SubmitError::Control)?;
                submit_pair_loopback(
                    reservation,
                    admission,
                    Arc::clone(&provider),
                    cutoff,
                    remote,
                    Hooks::none(),
                )
            },
            #[cfg(windows)]
            None,
        )
        .map_err(|_| Failure::Control)?;
        let replacement: SourceConfigurationSnapshot = replacement.ok_or(Failure::Control)?;
        let first_observations: [LoopbackPeerLeg<Instant>; 2] =
            first_peer.join().map_err(|_| Failure::Control)??;
        assert_pair_loopback_report(pair.first(), &first.expected, cutoff, first_observations)?;
        assert_eq!(observer.get().map(Weak::strong_count), Some(0));
        assert_eq!(pair.power_unregistration_error(), Some(NonZeroU32::MIN));
        assert_eq!(closes.get(), 1);
        assert_eq!(submissions.get(), 1 + usize::from(admitted));
        assert_pair_replacement_outcome(
            &pair,
            &replacement,
            cutoff,
            second_peer,
            origin,
            revision,
            &second_clock,
        )?;
        assert_loopback_custody(
            slot,
            &second.socket,
            &first_lifetime,
            LoopbackSuccessor::ApplyOrdinary,
        )
    })
}

/// Confirm the exact stale refusal or the second peer's two genuine receipts.
/// # Errors
/// Preserve incomplete peer or report custody as a fixture refusal.
/// # Panics
/// Fail if the second outcome or its processing reads drift from the selected case.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_replacement_outcome(
    pair: &ManagedProtectedPairReport,
    replacement: &crate::SourceConfigurationSnapshot,
    cutoff: Instant,
    peer: Option<PairPeerJoin<'_>>,
    origin: Option<Instant>,
    revision: PairReplacementRevision,
    second_clock: &PairReceivingClock,
) -> Result<(), Failure> {
    let outcome: Result<&ManagedProtectedReport, &SourceProtectedProbeFailure> =
        pair.second().ok_or(Failure::Control)?;
    if matches!(revision, PairReplacementRevision::AtReceivingRead(_, _)) {
        let first: &crate::ManagedProtectedReceipt =
            pair.first().first().ok_or(Failure::Control)?;
        assert_ne!(first.admission(), ProtectedReceiptAdmission::Deadline);
    }
    if let PairReplacementRevision::AtCommit(order) = revision {
        let crate::ManagedProtectedTerminal::Ordinary(terminal) = pair.first().terminal() else {
            return Err(Failure::Control);
        };
        let start: Instant = origin.ok_or(Failure::Control)?;
        assert!(start >= pair.original_pair_chart().origin);
        assert_eq!(start.cmp(&terminal.committed_at()), order);
    }
    if let Some(peer) = peer {
        let observations: [LoopbackPeerLeg<Instant>; 2] =
            peer.join().map_err(|_| Failure::Control)??;
        let report: &ManagedProtectedReport = outcome.map_err(|_| Failure::Control)?;
        assert_pair_loopback_report(report, replacement, cutoff, observations)?;
        assert_pair_nominal_references(pair, report)?;
        if let PairReplacementRevision::AtReceivingRead(
            PairReadSequence::CommitBoundary(orders),
            _,
        ) = revision
        {
            assert_commit_read_ages(pair, report, orders)?;
        } else {
            assert_pair_replacement_ages(pair, report, revision, second_clock)?;
        }
        if let Some(start) = origin {
            let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
            assert!(
                first.component_authentication_bracket() == Some([start; 2]),
                "replacement authentication must retain the selected origin"
            );
            assert!(start <= first.application_clock_captures()[0].monotonic());
        }
    } else {
        assert!(second_clock.reads.iter().all(|read| read.get().is_none()));
        let refused: &SourceProtectedProbeFailure = outcome.err().ok_or(Failure::Control)?;
        if origin.is_some() {
            assert_eq!(refused.labels(), ("currentness", "control"));
        } else {
            assert_eq!(
                refused.source_policy_error(),
                Some(crate::SourcePolicyError::ConfigurationChanged)
            );
        }
        assert_unjoined_pair_observations(pair);
    }
    Ok(())
}

/// Replay each capture up to its own read and then to the actual common endpoint.
/// # Errors
/// Refuse absent receipts, lost independent times or an unrepresentable neighbor.
/// # Panics
/// Fail on changed individual decisions or combined ages across an early first read.
#[cfg(any(windows, target_os = "linux"))]
fn assert_commit_read_ages(
    pair: &ManagedProtectedPairReport,
    second: &ManagedProtectedReport,
    orders: [std::cmp::Ordering; 2],
) -> Result<(), Failure> {
    use std::cmp::Ordering::{Equal, Greater, Less};

    #[cfg(windows)]
    let individual: ProtectedReceiptAdmission = ProtectedReceiptAdmission::ClockObservations(
        ProtectedTimingObservationRefusal::PresentationUnavailable,
    );
    #[cfg(not(windows))]
    let individual: ProtectedReceiptAdmission = ProtectedReceiptAdmission::SourceScaleUnknown;
    let jobs: [&ManagedProtectedReport; 2] = [pair.first(), second];
    let ages: Option<[[Duration; 2]; 2]> = pair.receive_ages_at_pair_join();
    assert_eq!(
        ages.is_none(),
        orders.contains(&Less),
        "combined pair order"
    );
    let crate::ManagedProtectedTerminal::Ordinary(last) = second.terminal() else {
        return Err(Failure::Control);
    };
    let end: Instant = last
        .committed_at()
        .checked_add(Duration::from_nanos(2))
        .ok_or(Failure::Deadline)?;
    for (index, (job, order)) in jobs.into_iter().zip(orders).enumerate() {
        let first: &crate::ManagedProtectedReceipt = job.first().ok_or(Failure::Control)?;
        let crate::ManagedProtectedTerminal::Ordinary(terminal) = job.terminal() else {
            return Err(Failure::Control);
        };
        let commit: Instant = terminal.committed_at();
        let tick: Duration = Duration::from_nanos(1);
        let opening: Instant = match order {
            Less => commit.checked_sub(tick),
            Equal => Some(commit),
            Greater => commit.checked_add(tick),
        }
        .ok_or(Failure::Deadline)?;
        let closing: Instant = commit
            .checked_add(Duration::from_nanos(2))
            .ok_or(Failure::Deadline)?;
        assert!(first.committed_at() < commit && first.committed_at() <= opening);
        let common: Option<[Duration; 2]> = job.receive_ages_at_terminal_join();
        assert_eq!(common.is_none(), order == Less, "combined job order");
        for (leg, (receipt, at)) in [(first, opening), (terminal, closing)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(receipt.admission(), individual);
            let [_, _, receive]: [SoftwareClock; 3] = receipt.application_clock_captures();
            let start: Instant = receive.monotonic_after();
            assert_eq!(
                receipt.age_at_join(),
                Some(at.checked_duration_since(start).ok_or(Failure::Control)?)
            );
            if let Some(row) = common {
                assert_eq!(
                    start
                        .checked_add(row[leg])
                        .map(|at: Instant| at.cmp(&closing)),
                    Some(Equal)
                );
            }
            if let Some(rows) = ages {
                assert_eq!(
                    start
                        .checked_add(rows[index][leg])
                        .map(|at: Instant| at.cmp(&end)),
                    Some(Equal)
                );
            }
        }
    }
    Ok(())
}

/// Reconstruct the replacement job's recorded terminal read from each raw
/// receive tail and its corresponding age, without consulting a live clock.
/// # Errors
/// Refuse a missing script observation or incomplete ordinary history.
/// # Panics
/// Fail if a refused read supplies ages, an earlier age is reused or a leg is crossed.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_replacement_ages(
    pair: &ManagedProtectedPairReport,
    second: &ManagedProtectedReport,
    revision: PairReplacementRevision,
    clock: &PairReceivingClock,
) -> Result<(), Failure> {
    let [Some(&initial), Some(&closing)] = clock.reads.each_ref().map(OnceLock::get) else {
        return Err(Failure::Control);
    };
    let crate::ManagedProtectedTerminal::Ordinary(terminal) = second.terminal() else {
        return Err(Failure::Control);
    };
    let commit: Instant = terminal.committed_at();
    assert!(
        commit.checked_add(Duration::from_nanos(5)) == Some(initial)
            && commit.checked_add(Duration::from_nanos(11)) == Some(closing),
        "both replacement reads must follow the second terminal commit"
    );
    let first_refused: bool = matches!(
        revision,
        PairReplacementRevision::AtReceivingRead(
            PairReadSequence::Reversed | PairReadSequence::FirstAtExpiry,
            _
        )
    );
    let second_expired: bool = matches!(
        revision,
        PairReplacementRevision::AtReceivingRead(PairReadSequence::SecondAtExpiry, _)
    );
    assert_eq!(
        terminal.admission() == ProtectedReceiptAdmission::Deadline,
        second_expired
    );
    assert_eq!(terminal.age_at_join().is_none(), second_expired);
    let opening: &crate::ManagedProtectedReceipt = second.first().ok_or(Failure::Control)?;
    let [_, _, opening_capture]: [SoftwareClock; 3] = opening.application_clock_captures();
    assert!(
        opening
            .age_at_join()
            .and_then(|age: Duration| opening_capture.monotonic_after().checked_add(age))
            == Some(initial),
        "the replacement's first read must stay timely even at terminal expiry"
    );
    let prior: Option<[Duration; 2]> = pair.first().receive_ages_at_terminal_join();
    assert_eq!(prior.is_none(), first_refused);
    assert_eq!(
        second.receive_ages_at_terminal_join().is_none(),
        second_expired
    );
    let ages: Option<[[Duration; 2]; 2]> = pair.receive_ages_at_pair_join();
    if first_refused || second_expired {
        assert!(
            ages.is_none(),
            "a refused terminal read must withhold pair ages"
        );
        return Ok(());
    }
    assert!(
        ages.is_some(),
        "a timely replacement must report all four receive ages"
    );
    let rows: [[Duration; 2]; 2] = ages.ok_or(Failure::Control)?;
    for (report, [first_age, successor_age]) in [pair.first(), second].into_iter().zip(rows) {
        let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
        let crate::ManagedProtectedTerminal::Ordinary(successor) = report.terminal() else {
            return Err(Failure::Control);
        };
        for (receipt, age) in [(first, first_age), (successor, successor_age)] {
            let [_, _, receive]: [SoftwareClock; 3] = receipt.application_clock_captures();
            assert!(
                receive.monotonic_after().checked_add(age) == Some(closing),
                "pair ages must reach the second guarded terminal read"
            );
        }
    }
    // The scripted 11 ns ensure distinct endpoints even at coarse host resolution.
    let previous: [Duration; 2] = prior.ok_or(Failure::Control)?;
    assert!(
        rows[0]
            .into_iter()
            .zip(previous)
            .all(|(age, old)| age > old),
        "both first-job ages must advance through replacement"
    );
    Ok(())
}

/// Keep the actual first commit when the first job's successor authenticates DENY.
/// # Errors
/// Preserve fixture setup, worker, or independent peer failures.
/// # Panics
/// Fail if the genuine restriction still permits second source authorization or submission.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_terminal_deny_suppresses_second_authorization() -> Result<(), Failure> {
    use crate::nts_ke_experiment::managed_preview::{
        ManagedProtectedPairReport, run_managed_pair_for_test,
    };
    use crate::nts_ke_experiment::power_target::PowerTarget;

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut authority: crate::SourcePolicyAuthority = pair_loopback_authority()?;
    let first: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    let config: Config = pair_loopback_config(&authority, &first.expected)?;
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let second_preparations: Cell<usize> = Cell::new(0);
    let submissions: Cell<usize> = Cell::new(0);
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let report: ManagedProtectedPairReport = std::thread::scope(|scope| {
        let peer: PairPeerJoin<'_> =
            spawn_pair_loopback_peer(scope, &first.socket, LoopbackSuccessor::ApplyDeny)?;
        let report: ManagedProtectedPairReport = run_managed_pair_for_test(
            config,
            |_| {
                second_preparations.set(second_preparations.get() + 1);
                Err(SourceProtectedProbeFailure::from_run_failure(
                    RunFailed::Operation(Failed::from(Failure::Control)),
                ))
            },
            cutoff,
            (&SLOT, None),
            |target: Arc<PowerTarget>| {
                Ok(move || {
                    drop(target);
                    Ok(())
                })
            },
            |reservation: SubmissionReservation| {
                submissions.set(submissions.get() + 1);
                submit_pair_loopback(
                    reservation,
                    &ADMISSION,
                    Arc::clone(&provider),
                    cutoff,
                    first.remote,
                    Hooks::none(),
                )
            },
            #[cfg(windows)]
            Some(&mut |_edge: ManagedClockEdge| {
                let presentation: crate::nts_ke_experiment::ProcessLeapPresentationRead =
                    if submissions.get() == 0 {
                        Err(LeapPresentationError::QueryFailed(5))
                    } else {
                        Err(LeapPresentationError::InvalidReply {
                            flags: 1,
                            reserved: 4,
                        })
                    };
                ManagedClockRead {
                    presentation,
                    adjustment: ManagedAdjustmentRead::Native(Err(5)),
                    job_clock: Err(ClockReadError::Before(0)),
                }
            }),
        )
        .map_err(|_| Failure::Control)?;
        #[cfg(windows)]
        assert_unavailable_pair_presentation(report.first());
        let [ordinary, deny]: [LoopbackPeerLeg<Instant>; 2] =
            peer.join().map_err(|_| Failure::Control)??;
        let receipt: &crate::ManagedProtectedReceipt =
            report.first().first().ok_or(Failure::Control)?;
        let crate::ManagedProtectedTerminal::Restriction(restriction) = report.first().terminal()
        else {
            return Err(Failure::Control);
        };
        assert!(ordinary.sending <= receipt.received_at());
        assert!(receipt.committed_at() <= deny.received);
        assert!(deny.sending <= restriction.decided_at() && restriction.decided_at() < cutoff);
        assert!(receipt.configuration().same_configuration(&first.expected));
        assert!(
            restriction
                .configuration()
                .same_configuration(&first.expected)
        );
        assert_eq!(restriction.code(), "DENY");
        assert!(restriction.authenticated());
        assert_eq!(restriction.remote(), first.remote);
        assert_loopback_work(report.first(), false, false);
        Ok::<ManagedProtectedPairReport, Failure>(report)
    })?;

    assert_eq!(submissions.get(), 1);
    assert_eq!(
        second_preparations.get(),
        0,
        "an authenticated terminal DENY must veto authorization even with a genuine first receipt"
    );
    assert!(report.second().is_none());
    assert_unjoined_pair_observations(&report);
    assert_eq!(report.power_unregistration_error(), None);
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    Ok(())
}

/// Refuse timing export after a presentation query failure and preserve both raw errors.
/// # Panics
/// Fail if an unsupported query supplies timing evidence or changes either error.
#[cfg(windows)]
fn assert_unavailable_pair_presentation(report: &ManagedProtectedReport) {
    let refusal: ProtectedTimingObservationRefusal =
        ProtectedTimingObservationRefusal::PresentationReadFailed;
    assert_eq!(report.check_timing_observations(), Err(refusal));
    assert_eq!(
        report
            .first()
            .map(crate::ManagedProtectedReceipt::admission),
        Some(ProtectedReceiptAdmission::ClockObservations(refusal)),
    );
    assert_eq!(
        report.process_leap_presentation(),
        Some([
            Err(LeapPresentationError::QueryFailed(5)),
            Err(LeapPresentationError::InvalidReply {
                flags: 1,
                reserved: 4,
            }),
        ]),
    );
    assert_eq!(report.clock_adjustment_reads(), Some([Err(5); 2]));
}

/// Stop the original active binding during subscription and collect its refusal.
/// # Errors
/// Preserve preparation, collection, or an unexpected terminal disposition.
/// # Panics
/// Fail if the joined Stop refusal spends provider admission, reaches a producer
/// or permits the second job, or if cleanup loses its exact nonzero status.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_joined_stop_refusal_suppresses_second_job() -> Result<(), Failure> {
    use crate::nts_ke_experiment::managed_preview::{
        ManagedProtectedPairReport, run_managed_pair_for_test,
    };
    use crate::nts_ke_experiment::power_target::PowerTarget;

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let (config, _source, _authority): (Config, crate::SourceHandle, crate::SourcePolicyAuthority) =
        managed_attempt_config(
            Instant::now(),
            Duration::from_millis(4),
            Duration::from_millis(8),
        )?;
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let submissions: Cell<usize> = Cell::new(0);
    let second_preparations: Cell<usize> = Cell::new(0);
    let closes: Cell<usize> = Cell::new(0);
    let producer_entries: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let report: ManagedProtectedPairReport = run_managed_pair_for_test(
        config,
        |_| {
            second_preparations.set(second_preparations.get() + 1);
            Err(SourceProtectedProbeFailure::from_run_failure(
                RunFailed::Operation(Failed::from(Failure::Control)),
            ))
        },
        cutoff,
        (&SLOT, None),
        |target: Arc<PowerTarget>| {
            target
                .deliver(PowerEvent::AutomaticResume)
                .map_err(|_| ())?;
            let closes: &Cell<usize> = &closes;
            Ok(move || {
                assert_eq!(SLOT.observer().poll_until(cutoff), Observation::Taken);
                closes.set(closes.get() + 1);
                drop(target);
                Err(NonZeroU32::MIN)
            })
        },
        |reservation: SubmissionReservation| {
            submissions.set(submissions.get() + 1);
            let entries: Arc<AtomicUsize> = Arc::clone(&producer_entries);
            reservation.submit_selected_fixture(
                crate::nts_ke_experiment::job::ProtectedRequests::Successor,
                &ADMISSION,
                component_provider,
                move |_, _, _, _| {
                    entries.fetch_add(1, Ordering::AcqRel);
                    Err(Failed::from(Failure::Control))
                },
                Hooks::none(),
            )
        },
        #[cfg(windows)]
        None,
    )
    .map_err(|_| Failure::Control)?;

    #[cfg(windows)]
    assert_eq!(report.first().process_leap_presentation(), None);
    let crate::ManagedProtectedTerminal::Refused(failure) = report.first().terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.labels(), ("currentness", "cancelled"));
    assert!(report.first().first().is_none());
    assert_eq!(
        (
            report.first().attempted_sends(),
            report.first().fully_submitted_sends()
        ),
        (0, 0)
    );
    assert!(report.second().is_none());
    assert_unjoined_pair_observations(&report);
    assert_eq!(
        (submissions.get(), second_preparations.get(), closes.get()),
        (1, 0, 1)
    );
    assert_eq!(producer_entries.load(Ordering::Acquire), 0);
    assert_eq!(report.power_unregistration_error(), Some(NonZeroU32::MIN));
    assert!(ADMISSION.claim().is_ok());
    Ok(())
}

/// Retain the genuine abnormal join without manufacturing a closing process read.
/// # Errors
/// Preserve preparation and reject an unexpectedly normal result.
/// # Panics
/// Fail if closing observations or second work follow abnormal retirement.
#[cfg(windows)]
#[test]
fn managed_pair_abnormal_join_omits_closing_process_observation() -> Result<(), Failure> {
    use crate::nts_ke_experiment::managed_preview::{
        ManagedProtectedPairReport, run_managed_pair_for_test,
    };
    use crate::nts_ke_experiment::power_target::PowerTarget;

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut authority: crate::SourcePolicyAuthority = pair_loopback_authority()?;
    let source: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    let config: Config = pair_loopback_config(&authority, &source.expected)?;
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let reads: Cell<usize> = Cell::new(0);
    let second_preparations: Cell<usize> = Cell::new(0);

    let result: Result<ManagedProtectedPairReport, SourceProtectedProbeFailure> =
        run_managed_pair_for_test(
            config,
            |_| {
                second_preparations.set(second_preparations.get() + 1);
                Err(SourceProtectedProbeFailure::from_run_failure(
                    RunFailed::Operation(Failed::from(Failure::Control)),
                ))
            },
            cutoff,
            (&SLOT, None),
            |target: Arc<PowerTarget>| {
                Ok(move || {
                    assert_eq!(SLOT.observer().poll_until(cutoff), Observation::Taken);
                    drop(target);
                    Ok(())
                })
            },
            |reservation: SubmissionReservation| {
                let mut hooks: Hooks = Hooks::none();
                hooks.before_retire = Some(Box::new(|| {
                    std::panic::resume_unwind(Box::new(()));
                }));
                reservation.submit_selected_fixture(
                    crate::nts_ke_experiment::job::ProtectedRequests::Successor,
                    &ADMISSION,
                    component_provider,
                    |_, _, _, _| Err(Failed::from(Failure::Control)),
                    hooks,
                )
            },
            Some(&mut |_edge: ManagedClockEdge| {
                reads.set(reads.get() + 1);
                ManagedClockRead {
                    presentation: Ok(LeapPresentation::Compatibility),
                    adjustment: ManagedAdjustmentRead::Native(Err(0)),
                    job_clock: Err(ClockReadError::Before(0)),
                }
            }),
        );
    let Err(failure) = result else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.labels(), ("worker-termination", "panicked"));
    assert_eq!(reads.get(), 1);
    assert_eq!(second_preparations.get(), 0);
    Ok(())
}

/// Retain the first join and the second job's original history after unwind.
/// # Errors
/// Preserve setup, loopback and worker disposition failures.
/// # Panics
/// Fail on overlapping ownership, changed history, or closing reads after unwind.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_pair_keeps_first_join_when_second_retirement_panics() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut authority: crate::SourcePolicyAuthority = pair_loopback_authority()?;
    let first: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    let second: PairLoopbackPeer = pair_loopback_peer(&mut authority, 1)?;
    let config: Config = pair_loopback_config(&authority, &first.expected)?;
    let first_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let observer: std::cell::OnceCell<Weak<PowerTarget>> = std::cell::OnceCell::new();
    let submissions: Cell<usize> = Cell::new(0);
    let closes: Cell<usize> = Cell::new(0);
    #[cfg(windows)]
    let read_at_submissions: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    let cutoff: Instant = Instant::now()
        .checked_add(WAIT.checked_mul(2).ok_or(Failure::Deadline)?)
        .ok_or(Failure::Deadline)?;

    std::thread::scope(|scope: &std::thread::Scope<'_, '_>| {
        let first_peer: PairPeerJoin<'_> =
            spawn_pair_loopback_peer(scope, &first.socket, LoopbackSuccessor::ApplyOrdinary)?;
        let second_peer: PairPeerJoin<'_> =
            spawn_pair_loopback_peer(scope, &second.socket, LoopbackSuccessor::ApplyOrdinary)?;
        let pair: ManagedProtectedPairReport =
            crate::nts_ke_experiment::managed_preview::run_managed_pair_for_test(
                config,
                |_| {
                    pair_first_taken(&SLOT, cutoff, submissions.get(), &first_lifetime, &provider);
                    pair_loopback_config(&authority, &second.expected)
                        .map_err(pair_preparation_refusal)
                },
                cutoff,
                (&SLOT, None),
                |target: Arc<PowerTarget>| {
                    pair_subscription(target, &observer, &provider, &closes, &SLOT, cutoff)
                },
                |reservation: SubmissionReservation| {
                    let index: usize = submissions.replace(submissions.get() + 1);
                    let remote: std::net::SocketAddr = [first.remote, second.remote]
                        .get(index)
                        .copied()
                        .ok_or(SubmitError::Control)?;
                    let mut hooks: Hooks = Hooks::none();
                    if index == 1 {
                        hooks.before_retire =
                            Some(Box::new(|| std::panic::resume_unwind(Box::new(()))));
                    }
                    submit_pair_loopback(
                        reservation,
                        &ADMISSION,
                        Arc::clone(&provider),
                        cutoff,
                        remote,
                        hooks,
                    )
                },
                #[cfg(windows)]
                Some(&mut |_edge: ManagedClockEdge| {
                    let adjustment: Result<windows_platform_native::ClockAdjustment, u32> =
                        [Err(5), Err(6), Err(7)]
                            .get(read_at_submissions.borrow().len())
                            .copied()
                            .unwrap_or(Err(8));
                    read_at_submissions.borrow_mut().push(submissions.get());
                    ManagedClockRead {
                        presentation: Ok(LeapPresentation::Compatibility),
                        adjustment: ManagedAdjustmentRead::Native(adjustment),
                        job_clock: Err(ClockReadError::Before(0)),
                    }
                }),
            )
            .map_err(|_| Failure::Control)?;
        let first_legs: [LoopbackPeerLeg<Instant>; 2] =
            first_peer.join().map_err(|_| Failure::Control)??;
        let second_legs: [LoopbackPeerLeg<Instant>; 2] =
            second_peer.join().map_err(|_| Failure::Control)??;
        assert_pair_loopback_report(pair.first(), &first.expected, cutoff, first_legs)?;
        assert_abnormal_second_history(&pair, &second.expected, second_legs)?;
        #[cfg(windows)]
        {
            assert_eq!(*read_at_submissions.borrow(), [0, 1, 1]);
            assert_eq!(
                pair.first().clock_adjustment_reads(),
                Some([Err(5), Err(6)])
            );
        }
        assert_eq!((submissions.get(), closes.get()), (2, 1));
        assert_eq!(observer.get().map(Weak::strong_count), Some(0));
        assert_eq!(pair.power_unregistration_error(), Some(NonZeroU32::MIN));
        assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
        Ok(())
    })
}

/// Compare the abnormal receipt with independent peer and invocation observations.
/// # Errors
/// Refuse a missing abnormal result or missing genuine first receipt in either job.
/// # Panics
/// Fail if the stored receipt changed or was admitted by normal receiving.
#[cfg(any(windows, target_os = "linux"))]
fn assert_abnormal_second_history(
    pair: &ManagedProtectedPairReport,
    expected: &crate::SourceConfigurationSnapshot,
    [first, successor]: [LoopbackPeerLeg<Instant>; 2],
) -> Result<(), Failure> {
    let refusal: &SourceProtectedProbeFailure = pair
        .second()
        .ok_or(Failure::Control)?
        .err()
        .ok_or(Failure::Control)?;
    assert_eq!(refusal.labels(), ("worker-termination", "panicked"));
    let retained: crate::ManagedProtectedReceipt =
        refusal.retained_first().ok_or(Failure::Control)?;
    let original: &crate::ManagedProtectedReceipt = pair.first().first().ok_or(Failure::Control)?;
    assert!(retained.configuration().same_configuration(expected));
    assert!(!retained.same_invocation(original));
    assert_eq!(retained.local_endpoint(), first.client_endpoint);
    assert_eq!(retained.peer_endpoint(), first.peer_endpoint);
    assert_eq!(
        retained.admission(),
        ProtectedReceiptAdmission::NotEvaluated
    );
    assert!(first.received <= first.sending && first.sending <= retained.received_at());
    assert!(
        retained.received_at() <= retained.committed_at()
            && retained.committed_at() <= successor.received
    );
    let repeated: crate::ManagedProtectedReceipt =
        refusal.retained_first().ok_or(Failure::Control)?;
    assert!(retained.same_exchange(&repeated));
    assert!(
        retained
            .nominal_reference_on_pair(pair.original_pair_chart())
            .is_ok()
    );
    assert_unjoined_pair_observations(pair);
    Ok(())
}

/// Inspect worker ownership and peer work before the fixture destroys its resources.
/// # Errors
/// Preserve clock arithmetic and the peer inspection setup refusal.
/// # Panics
/// Fail if the joined result can be taken twice, a panic payload escapes, or
/// any extra datagram or original input owner remains outstanding.
#[cfg(any(windows, target_os = "linux"))]
fn assert_loopback_custody(
    slot: &'static WorkerSlot,
    peer: &std::net::UdpSocket,
    config_lifetime: &Weak<()>,
    successor: LoopbackSuccessor,
) -> Result<(), Failure> {
    assert_eq!(
        slot.sealed_count(),
        Ok(usize::from(matches!(successor, LoopbackSuccessor::Unwind)))
    );
    assert_eq!(config_lifetime.strong_count(), 0);
    let inspect_until: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    assert_eq!(
        slot.observer().poll_until(inspect_until),
        Observation::Taken
    );
    assert!(matches!(
        slot.take_for_receiving(),
        Err(CollectError::NotReady)
    ));

    peer.set_nonblocking(true).map_err(|_| Failure::Control)?;
    assert!(matches!(
        peer.recv_from(&mut [0_u8; 1]),
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock
    ));
    Ok(())
}

/// Link the two real send debits and optional DENY to their direct policy records.
/// # Errors
/// Preserve readback failures from the actual original policy cell.
/// # Panics
/// Fail for missing attempt floors, a lost restriction or alias propagation.
#[cfg(any(windows, target_os = "linux"))]
fn assert_loopback_policy(
    source: &crate::SourceHandle,
    alias: &crate::SourceHandle,
    remote: std::net::SocketAddr,
    deny_applied: bool,
    revisions: [u64; 2],
) -> Result<(), Failure> {
    use crate::SourcePolicySnapshot;

    let after: SourcePolicySnapshot = source
        .policy_snapshot(remote)
        .map_err(Failure::SourcePolicy)?;
    let alias_after: SourcePolicySnapshot = alias
        .policy_snapshot(remote)
        .map_err(Failure::SourcePolicy)?;
    assert_eq!(after.source().refused(), deny_applied);
    assert_eq!(after.endpoint().refused(), deny_applied);
    assert!(!alias_after.source().refused());
    assert_eq!(alias_after.endpoint().refused(), deny_applied);
    assert_eq!(
        [after.source().revision(), after.endpoint().revision()],
        revisions
    );
    assert!(after.source().floor().is_some());
    assert!(after.endpoint().floor().is_some());
    Ok(())
}

/// Original receive and transmit bits shared by the independently sealed first replies.
#[cfg(any(windows, target_os = "linux"))]
const FIRST_PEER_TIMESTAMPS: [u64; 2] = [0x2233_4455_6677_8899, 0x3344_5566_7788_99aa];

/// Compare both exact wire values without interpreting either timestamp.
/// # Panics
/// Fail if the joined receipt changes or swaps the two values.
#[cfg(any(windows, target_os = "linux"))]
fn assert_peer_timestamps(receipt: &crate::ManagedProtectedReceipt, expected: [u64; 2]) {
    assert_eq!(
        receipt.peer_timestamps().map(|timestamp| timestamp.bits()),
        expected
    );
}

/// Compare the four advertised peer values against the independently selected wire facts.
/// # Panics
/// Fail if the joined receipt changes, drops or swaps a peer quality field.
#[cfg(any(windows, target_os = "linux"))]
fn assert_peer_quality(receipt: &crate::ManagedProtectedReceipt, expected: (u8, i8, u32, u32)) {
    assert_eq!(
        (
            receipt.peer_stratum(),
            receipt.peer_precision_exponent(),
            receipt.peer_root_delay_bits(),
            receipt.peer_root_dispersion_bits(),
        ),
        expected
    );
}

/// Expected independently sealed fields for the first receipt in the LI=2 histories.
#[cfg(any(windows, target_os = "linux"))]
const FIRST_DELETION_QUALITY: (u8, i8, u32, u32) = (6, -25, 0x9a12_3456, 0xe0b0_c0d0);

/// Independently selected identity, timing and authentication facts for the first leg.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy)]
struct LoopbackFirstExpectation<'a> {
    /// Original peer selected before the real exchange starts.
    remote: std::net::SocketAddr,
    /// Original source definition that must survive into the first receipt.
    configuration: &'a crate::SourceConfigurationSnapshot,
    /// Independent interval bracketing the first commit before successor release.
    commit_window: &'a std::ops::RangeInclusive<Instant>,
    /// Synthetic component bracket attached to both receipts of the same KE leg.
    authentication_bracket: Option<[Instant; 2]>,
}

/// Check the first projected bracket and both ordinary receipts when present.
/// # Errors
/// Refuse a missing or changed ordinary authentication ancestry.
/// # Panics
/// Fail if the first projection changes the independently selected bracket.
#[cfg(any(windows, target_os = "linux"))]
fn assert_loopback_authentication(
    report: &ManagedProtectedReport,
    projected: &crate::ManagedProtectedReceipt,
    expected: Option<[Instant; 2]>,
    ordinary: bool,
) -> Result<(), Failure> {
    if let Some(bracket) = expected {
        assert_eq!(projected.component_authentication_bracket(), Some(bracket));
        assert_eq!(projected.full_authentication_bracket(), None);
        if ordinary {
            assert_loopback_authentication_ancestry(report, bracket)?;
        }
    }
    Ok(())
}

/// Inspect the first genuine receipt beside the independently expected terminal facts.
/// # Errors
/// Preserve unexpected operation failures and refuse absent or mismatched custody.
/// # Panics
/// Fail if the first history or the second-leg decision is overwritten or fabricated.
#[cfg(any(windows, target_os = "linux"))]
fn assert_joined_loopback_successor(
    result: Result<ReceivedInvocation, RunFailed>,
    successor: LoopbackSuccessor,
    sends_nak: bool,
    first: LoopbackFirstExpectation<'_>,
    first_endpoints: Result<(std::net::SocketAddr, std::net::SocketAddr), Failure>,
) -> Result<Option<ManagedProtectedReport>, Failure> {
    let LoopbackFirstExpectation {
        remote,
        configuration: expected,
        commit_window: first_commit_window,
        authentication_bracket: expected_bracket,
    } = first;
    match (successor, result) {
        (
            LoopbackSuccessor::ApplyOrdinary
            | LoopbackSuccessor::ApplyDeny
            | LoopbackSuccessor::ReplaceConfiguration,
            Ok(ReceivedInvocation::ManagedSuccessor(joined)),
        ) => {
            use crate::ManagedProtectedTerminal;
            use crate::nts_ke_experiment::datagram::ManagedProtectedHistory;

            let first: &ManagedProtectedHistory = joined.first_history().ok_or(Failure::Control)?;
            let ordinary: bool = matches!(successor, LoopbackSuccessor::ApplyOrdinary);
            assert_loopback_first_receipt(first, remote, expected, first_commit_window, ordinary);
            let first_timing: ReceiptTiming = original_receipt_timing(first)?;
            let terminal_timing: Option<ReceiptTiming> = joined
                .terminal_history()
                .map(original_receipt_timing)
                .transpose()?;
            let report: ManagedProtectedReport =
                ManagedProtectedReport::from_observed(Ok(ObservedInvocation {
                    result: Ok(ReceivedInvocation::ManagedSuccessor(joined)),
                    cleanup: crate::nts_ke_experiment::PowerObserverCleanup::default(),
                }))
                .map_err(|_| Failure::Control)?;
            let projected: &crate::ManagedProtectedReceipt = assert_first_loopback_projection(
                &report,
                &first_timing,
                expected,
                successor,
                sends_nak,
                first_commit_window,
            )?;
            assert_loopback_authentication(&report, projected, expected_bracket, ordinary)?;
            let nak: Option<Instant> = report.first_nak_at();
            assert_loopback_work(&report, ordinary, sends_nak);
            assert_eq!(
                report.recovery_unavailable(),
                matches!(successor, LoopbackSuccessor::ReplaceConfiguration),
            );
            assert_eq!(report.power_unregistration_error(), None);
            if !ordinary {
                assert_eq!(report.terminal_measurement(), None);
                #[cfg(windows)]
                assert!(report.joined_native_capture_spans().is_none());
            }
            match (successor, report.terminal()) {
                (LoopbackSuccessor::ApplyOrdinary, ManagedProtectedTerminal::Ordinary(receipt)) => {
                    let timing: ReceiptTiming = terminal_timing.ok_or(Failure::Control)?;
                    assert_ordinary_loopback_receipt(
                        projected,
                        receipt,
                        expected,
                        nak.unwrap_or(first_timing.committed_at),
                        &timing,
                        *first_commit_window.end(),
                        report.terminal_measurement(),
                    )?;
                }
                (LoopbackSuccessor::ApplyDeny, ManagedProtectedTerminal::Restriction(history)) => {
                    assert_eq!(projected.leap_indicator(), 1);
                    assert_eq!(history.code(), "DENY");
                    assert!(history.authenticated());
                    assert_eq!(history.remote(), remote);
                    assert_eq!(history.serial(), 2);
                    assert!(history.configuration().same_configuration(expected));
                    assert!(history.decided_at() >= *first_commit_window.end());
                    assert_joined_restriction_debug(&report);
                }
                (
                    LoopbackSuccessor::ReplaceConfiguration,
                    ManagedProtectedTerminal::Refused(failure),
                ) => {
                    assert_eq!(projected.leap_indicator(), 2);
                    assert_eq!(
                        failure.source_policy_error(),
                        Some(crate::SourcePolicyError::ConfigurationChanged),
                    );
                }
                _ => return Err(Failure::Control),
            }
            Ok(Some(report))
        }
        (LoopbackSuccessor::Unwind, Err(RunFailed::Abnormal(joined))) => {
            assert_abnormal_loopback_successor(
                joined,
                remote,
                expected,
                first_commit_window,
                first_endpoints,
            )
            .map(|()| None)
        }
        (_, Err(RunFailed::Operation(failure))) => Err(failure.primary),
        _ => Err(Failure::Control),
    }
}

/// Preserve one KE component's bracket across its two distinct ordinary exchanges.
/// # Errors
/// Refuse a missing first receipt or a terminal that is not the expected ordinary leg.
/// # Panics
/// Fail if either bracket changes, a full bracket is invented or ancestry is lost.
#[cfg(any(windows, target_os = "linux"))]
fn assert_loopback_authentication_ancestry(
    report: &ManagedProtectedReport,
    expected_bracket: [Instant; 2],
) -> Result<(), Failure> {
    use crate::ManagedProtectedTerminal;

    let first_receipt: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal_receipt) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(
        first_receipt.component_authentication_bracket(),
        Some(expected_bracket)
    );
    assert_eq!(
        terminal_receipt.component_authentication_bracket(),
        Some(expected_bracket)
    );
    assert_eq!(first_receipt.full_authentication_bracket(), None);
    assert_eq!(terminal_receipt.full_authentication_bracket(), None);
    assert!(first_receipt.same_ke_association(terminal_receipt));
    assert!(!first_receipt.same_exchange(terminal_receipt));
    Ok(())
}

/// Inspect the original first receipt independently of the terminal disposition.
/// # Errors
/// Refuse a missing first receipt or failed independent measurement oracle.
/// # Panics
/// Fail if receipt custody, original numerics or first NAK chronology changes.
#[cfg(any(windows, target_os = "linux"))]
fn assert_first_loopback_projection<'a>(
    report: &'a ManagedProtectedReport,
    first_timing: &ReceiptTiming,
    expected: &crate::SourceConfigurationSnapshot,
    successor: LoopbackSuccessor,
    sends_nak: bool,
    first_commit_window: &std::ops::RangeInclusive<Instant>,
) -> Result<&'a crate::ManagedProtectedReceipt, Failure> {
    let committed_at: Instant = first_timing.committed_at;
    let projected: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let nak: Option<Instant> = report.first_nak_at();
    assert_eq!(nak.is_some(), sends_nak);
    assert_eq!(projected.committed_at(), committed_at);
    assert_eq!(projected.packet_bytes(), 252);
    assert_eq!(projected.initial_cookie_population(), (1, 12));
    assert_peer_timestamps(projected, FIRST_PEER_TIMESTAMPS);
    let first_quality: (u8, i8, u32, u32) = match successor {
        LoopbackSuccessor::ApplyOrdinary => (5, -23, 0x8123_4567, 0xf102_0304),
        LoopbackSuccessor::ApplyDeny => (2, 0, 0, 0),
        LoopbackSuccessor::ReplaceConfiguration | LoopbackSuccessor::Unwind => {
            FIRST_DELETION_QUALITY
        }
    };
    assert_peer_quality(projected, first_quality);
    first_timing.assert_projection(projected);
    let first_measurement: Option<Result<ExperimentalMeasurement, MeasurementRefusal>> =
        report.first_measurement();
    if matches!(
        successor,
        LoopbackSuccessor::ApplyDeny | LoopbackSuccessor::ReplaceConfiguration
    ) {
        assert!(
            matches!(first_measurement, Some(Ok(measurement)) if
                measurement.declared_limit_ns() == LOOPBACK_MEASUREMENT_ALLOWANCE_NS),
            "first receipt lost its original measurement: {first_measurement:?}"
        );
        let assumptions: DeclaredQualityAssumptions = loopback_quality_assumptions(131_072.0)?;
        let quality: ConditionalQuality<'_, crate::ManagedProtectedReceipt> = report
            .first_quality(&assumptions)
            .ok_or(Failure::Control)?
            .map_err(|_| Failure::Control)?;
        assert_joined_quality(
            &quality,
            projected,
            &assumptions,
            first_quality,
            FIRST_PEER_TIMESTAMPS,
        )?;
        assert!(report.terminal_quality(&assumptions).is_none());
    }
    if let Some(Ok(measurement)) = first_measurement {
        first_timing.assert_measurement(measurement, FIRST_PEER_TIMESTAMPS)?;
    }
    assert!(projected.configuration().same_configuration(expected));
    assert!(projected.received_at() <= committed_at);
    if let Some(nak) = nak {
        assert!(committed_at <= nak && first_commit_window.contains(&nak));
    }
    Ok(projected)
}

/// Debit exactly two real requests and each prescribed peer reply.
/// # Panics
/// Fail on a missing full send or a refunded receive frame, byte or readiness debit.
#[cfg(any(windows, target_os = "linux"))]
fn assert_loopback_work(report: &ManagedProtectedReport, ordinary: bool, sends_nak: bool) {
    assert_eq!(
        (report.attempted_sends(), report.fully_submitted_sends()),
        (2, 2)
    );
    // Each leg needs write and read readiness. Each datagram needs a receive attempt.
    let nak_count: usize = usize::from(sends_nak);
    assert!(report.remaining_driver_work() <= 58 - nak_count);
    let (first_bytes, last_bytes): (usize, usize) = if ordinary { (156, 140) } else { (140, 124) };
    assert_eq!(
        report.remaining_association_work(),
        Some((
            30,
            30 - nak_count,
            131_072 - first_bytes - last_bytes - 84 * nak_count
        )),
    );
}

/// Coordinates of each original application wall-read bracket.
#[cfg(any(windows, target_os = "linux"))]
type CaptureCoordinates = [(Instant, std::time::SystemTime, Instant); 3];

/// Original coordinates and independently derived elapsed bounds.
#[cfg(any(windows, target_os = "linux"))]
struct ReceiptTiming {
    /// Local monotonic and wall coordinates from the original history.
    captures: CaptureCoordinates,
    /// The allocation retained by the actual joined history.
    run_context: Arc<RunClockContext>,
    /// Exact midpoint in half nanoseconds from the original chart.
    reference_half_ns: u128,
    /// Independently paired bounds from the original local brackets.
    bounds: [Duration; 2],
    /// Original authenticated acceptance, before the final commit and join.
    accepted_at: Instant,
    /// Original guard observation, distinct from the receive and midpoint references.
    committed_at: Instant,
    /// Exact original native dispositions, retained before projecting the receipt.
    #[cfg(windows)]
    native: [Option<ProtectedNativeClockObservation>; 3],
}

#[cfg(any(windows, target_os = "linux"))]
impl ReceiptTiming {
    /// Compare with independent fixed-point arithmetic over original captures and peer bits.
    /// # Errors
    /// Preserve a wall conversion or original receipt order failure.
    /// # Panics
    /// Fail if a joined measurement uses the wrong leg, bracket, age, or units.
    fn assert_measurement(
        &self,
        measurement: ExperimentalMeasurement,
        [receive, transmit]: [u64; 2],
    ) -> Result<(), Failure> {
        const NANOSECONDS: i128 = 1_000_000_000;
        const Q32: i128 = 1_i128 << 32;
        let t1: i128 = numerics_tests::ntp_nanoseconds(self.captures[0].1)?;
        let send_return_wall: i128 = numerics_tests::ntp_nanoseconds(self.captures[1].1)?;
        let t4: i128 = numerics_tests::ntp_nanoseconds(self.captures[2].1)?;
        let (t2, t3): (i128, i128) = (i128::from(receive), i128::from(transmit));
        let q1: i128 = (t1 * Q32) / NANOSECONDS;
        let q4: i128 = (t4 * Q32) / NANOSECONDS;
        let send_return_q32: i128 = (send_return_wall * Q32) / NANOSECONDS;
        assert_eq!(
            measurement
                .coordinates()
                .map(time_domain::UtcCoordinateQ32::ticks),
            [q1, t2, t3, q4],
        );
        let coordinates: [i128; 5] = [q1, send_return_q32, t2, t3, q4];
        let window: time_domain::EraWindow = measurement.software_window();
        assert_eq!(Some(&window.earliest().ticks()), coordinates.iter().min());
        assert_eq!(Some(&window.latest().ticks()), coordinates.iter().max());
        assert_eq!(
            measurement.nominal_phase().numerator(),
            NANOSECONDS * (t2 + t3) - Q32 * (t1 + t4),
        );
        assert_eq!(
            measurement.nominal_round_trip().numerator(),
            Q32 * (t4 - t1) - NANOSECONDS * (t3 - t2),
        );
        let age: Duration = self
            .accepted_at
            .checked_duration_since(self.captures[2].2)
            .ok_or(Failure::Control)?;
        assert_eq!(measurement.acquisition_age(), age);
        Ok(())
    }

    /// Require public receipt accessors to preserve the original timing facts.
    /// # Panics
    /// Fail if the projection changes or discards an original timing value.
    fn assert_projection(&self, receipt: &crate::ManagedProtectedReceipt) {
        assert_eq!(
            capture_coordinates(receipt.application_clock_captures()),
            self.captures
        );
        assert_eq!(receipt.application_wall_elapsed_bounds(), Some(self.bounds));
        assert_eq!(receipt.received_at(), self.captures[2].2);
        assert_eq!(receipt.committed_at(), self.committed_at);
        assert!(receipt.retains_run_context(&self.run_context));
        let reference: Result<u128, RelativeMeasurementRefusal> =
            receipt
                .nominal_reference()
                .map(|value: ExperimentalReferenceNs| {
                    2 * u128::from(value.whole_nanoseconds())
                        + u128::from(value.has_half_nanosecond())
                });
        assert_eq!(reference, Ok(self.reference_half_ns));
        #[cfg(windows)]
        assert!(
            receipt.application_native_clock_captures() == self.native,
            "joined receipt changed the original native clock observations"
        );
    }
}

/// Keep the leading monotonic read, wall value and trailing monotonic read.
#[cfg(any(windows, target_os = "linux"))]
fn capture_coordinates(captures: [SoftwareClock; 3]) -> CaptureCoordinates {
    captures.map(|capture: SoftwareClock| {
        (
            capture.monotonic(),
            capture.utc(),
            capture.monotonic_after(),
        )
    })
}

/// Capture all original readings and independently pair their elapsed endpoints.
/// # Errors
/// Preserve an unexpected reversal in the genuine joined capture sequence.
/// # Panics
/// Fail if the retained captures or original commit are out of order.
#[cfg(any(windows, target_os = "linux"))]
fn original_receipt_timing(
    original: &crate::nts_ke_experiment::datagram::ManagedProtectedHistory,
) -> Result<ReceiptTiming, Failure> {
    let captures: [SoftwareClock; 3] = original.history().captures();
    let [before, after, read]: [SoftwareClock; 3] = captures;
    assert!(before.monotonic() <= before.monotonic_after());
    assert!(before.monotonic_after() <= after.monotonic());
    assert!(after.monotonic() <= after.monotonic_after());
    assert!(after.monotonic_after() <= read.monotonic());
    assert!(read.monotonic() <= read.monotonic_after());
    assert!(read.monotonic_after() <= original.history().committed_at());
    let minimum: Duration = read
        .monotonic()
        .checked_duration_since(before.monotonic_after())
        .ok_or(Failure::Control)?;
    let maximum: Duration = read
        .monotonic_after()
        .checked_duration_since(before.monotonic())
        .ok_or(Failure::Control)?;
    let run_context: &Arc<RunClockContext> = original.history().run_context();
    let origin: Instant = run_context.origin;
    assert!(origin <= before.monotonic());
    let send_offset_ns: u128 = before.monotonic().duration_since(origin).as_nanos();
    let read_offset_ns: u128 = read.monotonic().duration_since(origin).as_nanos();
    let reference_half_ns: u128 = send_offset_ns
        .checked_add(read_offset_ns)
        .ok_or(Failure::Control)?;
    Ok(ReceiptTiming {
        captures: capture_coordinates(captures),
        run_context: Arc::clone(run_context),
        reference_half_ns,
        bounds: [minimum, maximum],
        accepted_at: original.history().receipt().accepted_at(),
        committed_at: original.history().committed_at(),
        #[cfg(windows)]
        native: original.history().native_captures(),
    })
}

/// Compare the ordinary terminal receipt with its original history and first receipt.
/// # Errors
/// Preserve independent numerical and original age check failures.
/// # Panics
/// Fail if either receipt loses invocation, timing, configuration or packet facts.
#[cfg(any(windows, target_os = "linux"))]
fn assert_ordinary_loopback_receipt(
    first: &crate::ManagedProtectedReceipt,
    receipt: &crate::ManagedProtectedReceipt,
    expected: &crate::SourceConfigurationSnapshot,
    earliest_arrival: Instant,
    timing: &ReceiptTiming,
    before_commit: Instant,
    measurement: Option<Result<ExperimentalMeasurement, MeasurementRefusal>>,
) -> Result<(), Failure> {
    assert_eq!(first.leap_indicator(), 0);
    assert!(first.same_invocation(receipt));
    assert!(receipt.configuration().same_configuration(expected));
    assert!(earliest_arrival <= receipt.received_at());
    assert!(receipt.received_at() <= receipt.committed_at());
    assert_eq!(receipt.packet_bytes(), 236);
    assert_eq!(receipt.initial_cookie_population(), (2, 24));
    assert_eq!(receipt.leap_indicator(), 0);
    assert_peer_timestamps(receipt, [0x4455_6677_8899_aabb, 0x5566_7788_99aa_bbcc]);
    assert_peer_quality(receipt, (7, -19, 0xcafe_4321, 0xa0b0_9080));
    timing.assert_projection(receipt);
    if let Some(Ok(measurement)) = measurement {
        assert!(timing.accepted_at <= before_commit);
        assert!(before_commit < timing.committed_at);
        timing.assert_measurement(measurement, [0x4455_6677_8899_aabb, 0x5566_7788_99aa_bbcc])?;
    }
    Ok(())
}

/// Compare joined DENY diagnostics with the permitted summary fields.
/// # Panics
/// Fail if formatting leaks source configuration, endpoint, packet or timing data.
#[cfg(any(windows, target_os = "linux"))]
fn assert_joined_restriction_debug(report: &ManagedProtectedReport) {
    assert_eq!(
        format!("{report:?}"),
        format!(
            concat!(
                "ManagedProtectedReport {{ first: Some(ManagedProtectedReceipt ",
                "{{ packet_bytes: 252, leap_indicator: 1, .. }}), ",
                "terminal: Restriction(ManagedProtectedRestriction ",
                "{{ code: \"DENY\", authenticated: true, .. }}), ",
                "attempted_sends: 2, fully_submitted_sends: 2, ",
                "remaining_driver_work: {}, .. }}",
            ),
            report.remaining_driver_work()
        ),
        "joined diagnostics disclose only the selected summary fields"
    );
}

/// Compare the public failure with genuine first-reply custody after abnormal join.
/// # Errors
/// Preserve wrong-mode refusal, missing history or independent peer failure.
/// # Panics
/// Fail if retirement changes the first receipt or manufactures terminal history.
#[cfg(any(windows, target_os = "linux"))]
fn assert_abnormal_loopback_successor(
    joined: JoinedOutcome,
    remote: std::net::SocketAddr,
    expected: &crate::SourceConfigurationSnapshot,
    first_commit_window: &std::ops::RangeInclusive<Instant>,
    first_endpoints: Result<(std::net::SocketAddr, std::net::SocketAddr), Failure>,
) -> Result<(), Failure> {
    assert_eq!(joined.termination, Termination::Panicked);
    assert!(!joined.retired);
    assert!(joined.operation.is_none());
    let first: &crate::nts_ke_experiment::datagram::ManagedProtectedHistory =
        joined.first_receipt().ok_or(Failure::Control)?;
    assert_loopback_first_receipt(first, remote, expected, first_commit_window, false);
    let committed_at: Instant = first.history().committed_at();
    let first_timing: ReceiptTiming = original_receipt_timing(first)?;
    let Err(failure): Result<ManagedProtectedReport, SourceProtectedProbeFailure> =
        ManagedProtectedReport::from_observed(Ok(ObservedInvocation {
            result: Err(RunFailed::Abnormal(joined)),
            cleanup: crate::nts_ke_experiment::PowerObserverCleanup::default(),
        }))
    else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.labels(), ("worker-termination", "panicked"));
    assert!(failure.primary_labels().is_none());
    assert!(failure.retained_configuration().is_none());
    assert_eq!(failure.power_unregistration_error(), None);
    let retained: crate::ManagedProtectedReceipt =
        failure.retained_first().ok_or(Failure::Control)?;
    assert_eq!(
        retained.admission(),
        ProtectedReceiptAdmission::NotEvaluated
    );
    assert_eq!(
        retained.certificate_time_provenance(),
        CertificateTimeProvenance::Component
    );
    let nak_at: Instant = failure.retained_first_nak_at().ok_or(Failure::Control)?;
    assert!(retained.configuration().same_configuration(expected));
    assert_eq!(retained.committed_at(), committed_at);
    assert_eq!(retained.initial_cookie_population(), (1, 12));
    assert_eq!(retained.packet_bytes(), 252);
    assert_eq!(retained.leap_indicator(), 2);
    assert_peer_timestamps(&retained, FIRST_PEER_TIMESTAMPS);
    assert_peer_quality(&retained, FIRST_DELETION_QUALITY);
    first_timing.assert_projection(&retained);
    let projected_again: crate::ManagedProtectedReceipt =
        failure.retained_first().ok_or(Failure::Control)?;
    assert!(retained.same_exchange(&projected_again));
    assert!(retained.same_ke_association(&projected_again));
    let (client, peer): (std::net::SocketAddr, std::net::SocketAddr) = first_endpoints?;
    assert_eq!(retained.local_endpoint(), client);
    assert_eq!(retained.peer_endpoint(), peer);
    assert!(committed_at <= nak_at && first_commit_window.contains(&nak_at));
    Ok(())
}

/// Match the original wire vector, pre-checkout population and receiving context.
/// # Panics
/// Fail if later work replaces or renews any of the retained original facts.
#[cfg(any(windows, target_os = "linux"))]
fn assert_loopback_first_receipt(
    first: &crate::nts_ke_experiment::datagram::ManagedProtectedHistory,
    remote: std::net::SocketAddr,
    expected: &crate::SourceConfigurationSnapshot,
    first_commit_window: &std::ops::RangeInclusive<Instant>,
    two_replacements: bool,
) {
    let history: &crate::nts_ke_experiment::datagram::ProtectedHistory = first.history();
    let receipt: crate::nts_ke_experiment::association::ledger::Receipt = history.receipt();
    assert!(first.configuration().same_configuration(expected));
    assert_eq!(history.endpoints().1, remote);
    assert_eq!(history.run_context().origin, *first_commit_window.start());
    assert_eq!(receipt.serial(), 1);
    assert_eq!(
        receipt.fields().header().origin_timestamp().bits(),
        0x1122_3344_5566_7788
    );
    let replacements: usize = if two_replacements { 2 } else { 1 };
    assert_eq!(receipt.cookie_counts(), (replacements, replacements));
    assert_eq!(history.population(), (replacements, 12 * replacements));
    assert_eq!(
        first.summary(),
        &Summary {
            cookies: 1,
            cookie_bytes: 12,
            packet_bytes: 252,
            transmitted: true,
        }
    );
    assert!(first_commit_window.contains(&receipt.accepted_at()));
    assert!(first_commit_window.contains(&history.committed_at()));
    assert!(receipt.accepted_at() <= history.committed_at());
}

/// Compare the genuine applied control with the independent fixed peer's decision.
/// # Panics
/// Fail if protection, policy scope or the successor ordinal is lost.
#[cfg(windows)]
fn assert_loopback_deny(
    history: &AppliedProtectedControl,
    remote: std::net::SocketAddr,
    expected: &crate::SourceConfigurationSnapshot,
) {
    use crate::nts_ke_experiment::response::ControlProtection;

    assert_eq!(history.kind(), ProtectedControlKind::Deny);
    assert_eq!(history.protection(), ControlProtection::Authenticated);
    assert_eq!(history.remote(), remote);
    assert_eq!(history.serial(), 2);
    assert!(history.configuration().same_configuration(expected));
}

/// Require the real normally joined native fixture result.
/// # Errors
/// Preserve original unexpected operation failures and refuse the wrong disposition.
/// # Panics
/// Fail if the original control differs from the fixed peer's decision.
#[cfg(windows)]
fn assert_native_loopback_control(
    result: Result<ReceivedInvocation, RunFailed>,
    remote: std::net::SocketAddr,
    expected: &crate::SourceConfigurationSnapshot,
) -> Result<(), Failure> {
    match result {
        Ok(ReceivedInvocation::ProtectedControl(joined)) => {
            let history: AppliedProtectedControl = joined.into_history();
            assert_loopback_deny(&history, remote, expected);
        }
        Err(RunFailed::Operation(failure)) => return Err(failure.primary),
        _ => return Err(Failure::Control),
    }
    Ok(())
}

/// Refuse a different Control even when its timing and actual Stop scope match.
/// # Errors
/// Preserve checked fixture setup and actual joined receiving refusals.
/// # Panics
/// Fail if attaching the original writer admits the sibling's producer or history.
#[test]
fn successor_writer_refuses_equal_value_foreign_control_before_producer() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let earlier: Instant = Instant::now()
        .checked_sub(Duration::from_millis(20))
        .ok_or(Failure::Deadline)?;
    let (config, _source, _authority): (Config, crate::SourceHandle, crate::SourcePolicyAuthority) =
        managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(8))?;
    let result: Result<ReceivedInvocation, RunFailed> = run_joined_with(
        config,
        &SLOT,
        None,
        |slot: &'static WorkerSlot, prepared: PreparedInvocation| {
            slot.submit_successor_fixture(
                prepared,
                &ADMISSION,
                component_provider,
                |config, provider, original, writer| {
                    let sibling: Control = Control::clamped_in(
                        original.origin,
                        original.expiry,
                        Arc::clone(&original.stop_scope),
                    )?;
                    assert_eq!(sibling.origin, original.origin);
                    assert_eq!(sibling.expiry, original.expiry);
                    assert_eq!(sibling.handshake_deadline, original.handshake_deadline);
                    assert!(Arc::ptr_eq(&sibling.stop_scope, &original.stop_scope));
                    let mut producer: ScriptProducer<'_> =
                        ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
                    producer.managed_control = Some(ProtectedControlKind::Deny);
                    let outcome: Operation =
                        drive_successor_fixture(config, provider, sibling, &mut producer, writer);
                    assert_eq!((producer.establish_calls, producer.exchange_calls), (0, 0));
                    outcome
                },
                Hooks::none(),
            )
        },
    );
    assert!(
        matches!(result, Err(RunFailed::Operation(actual)) if actual == failed(Failure::Control))
    );
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Taken
    );
    Ok(())
}

/// The actual worker's matching writer requires a still-Due invocation.
/// # Errors
/// Preserve checked setup, worker submission and joined operation refusals.
/// # Panics
/// Fail if closing admission permits attachment or a fresh valid owner refuses it.
#[test]
fn successor_writer_requires_due_invocation_before_matching_attachment() -> Result<(), Failure> {
    static FRESH_SLOT: WorkerSlot = WorkerSlot::new();
    static FRESH_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static CLOSED_SLOT: WorkerSlot = WorkerSlot::new();
    static CLOSED_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_successor_writer_attachment(&FRESH_SLOT, &FRESH_ADMISSION, false)?;
    check_successor_writer_attachment(&CLOSED_SLOT, &CLOSED_ADMISSION, true)
}

/// Pair fresh attachment with the same genuine owner's pre-admission closure.
/// `close_before_attachment` selects the negative case without replacing its Control.
/// # Errors
/// Preserve checked configuration, submission and synchronous settlement failure.
/// # Panics
/// Fail if attachment changes the closed snapshot, failure or unspent producer state.
fn check_successor_writer_attachment(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    close_before_attachment: bool,
) -> Result<(), Failure> {
    let earlier: Instant = Instant::now()
        .checked_sub(Duration::from_millis(20))
        .ok_or(Failure::Deadline)?;
    let (config, _source, _authority): (Config, crate::SourceHandle, crate::SourcePolicyAuthority) =
        managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(8))?;
    let result: Result<ReceivedInvocation, RunFailed> = run_joined_with(
        config,
        slot,
        None,
        move |slot: &'static WorkerSlot, prepared: PreparedInvocation| {
            slot.submit_successor_fixture(
                prepared,
                admission,
                component_provider,
                move |config: &Config,
                      provider: &ProviderScope<'_>,
                      original: Control,
                      writer: crate::nts_ke_experiment::job::FirstReceiptWriter<'_>|
                      -> Operation {
                    assert!(matches!(config.mode, ExchangeMode::ManagedProtected(_)));
                    assert!(writer.owns(&original));
                    let mut invocation: super::Invocation<'_> =
                        super::Invocation::one_shot(config, provider, original)?;
                    let mut producer: ScriptProducer<'_> =
                        ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
                    let original_failure: Failed = if close_before_attachment {
                        let failure: Failed =
                            invocation.admission_failed(Failure::Control, super::End::Control);
                        let closed: super::Snapshot = invocation.snapshot();
                        assert_eq!(closed.end, Some(super::End::Control));
                        assert_eq!(invocation.retain_first_with(writer), Err(Failure::Control));
                        assert_eq!(invocation.snapshot(), closed);
                        assert_eq!(invocation.last_failure(), Some(&failure));
                        failure
                    } else {
                        let fresh: super::Snapshot = invocation.snapshot();
                        assert_eq!(fresh.end, None);
                        assert_eq!(invocation.retain_first_with(writer), Ok(()));
                        assert_eq!(invocation.snapshot(), fresh);
                        invocation.admission_failed(Failure::Control, super::End::Control)
                    };
                    assert_eq!(original_failure, failed(Failure::Control));
                    let closed: super::Snapshot = invocation.snapshot();
                    assert!(matches!(
                        super::step_with(&mut invocation, &mut producer),
                        Ok(super::Step::Closed(super::End::Control))
                    ));
                    assert_eq!(invocation.snapshot(), closed);
                    assert_eq!(invocation.last_failure(), Some(&original_failure));
                    assert_eq!(
                        (
                            closed.transactions,
                            closed.refusals,
                            closed.observations,
                            closed.contexts
                        ),
                        (0, 0, 0, 0)
                    );
                    assert_eq!(
                        (
                            producer.establish_calls,
                            producer.preview_calls,
                            producer.exchange_calls
                        ),
                        (0, 0, 0)
                    );
                    assert!(producer.controls.is_empty());
                    assert_eq!(producer.draw_bounds, Vec::<Duration>::new());
                    assert_eq!(producer.entropy_calls, 0);
                    Err(original_failure)
                },
                Hooks::none(),
            )
        },
    );
    assert!(
        matches!(result, Err(RunFailed::Operation(actual)) if actual == failed(Failure::Control))
    );
    let closing_deadline: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    assert_eq!(
        slot.observer().poll_until(closing_deadline),
        Observation::Taken
    );
    Ok(())
}

/// Joined exact DENY preserves the first real-socket receipt's measurement.
/// # Errors
/// Preserve fixture or actual worker failure.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_loopback_successor_commits_exact_deny_after_normal_join() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_managed_loopback_control(&SLOT, &ADMISSION, LoopbackSuccessor::ApplyDeny)
}

/// An admitted NAK leaves the original pending opportunity for an ordinary reply.
/// # Errors
/// Preserve fixture or actual worker failure.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_loopback_successor_preserves_nak_and_ordinary_reply_after_join() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_managed_loopback_control(&SLOT, &ADMISSION, LoopbackSuccessor::ApplyOrdinary)
}

/// The same active receiver retains its association bracket on first and terminal receipts.
/// # Errors
/// Preserve the actual bounded worker, loopback peer and joined receiving refusals.
/// # Panics
/// Reject lost/rebound bracket custody or accidental public component authentication credit.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_loopback_first_and_terminal_receipts_keep_same_association_bracket()
-> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut scenario: LoopbackScenario =
        LoopbackScenario::new(LoopbackSuccessor::ApplyOrdinary, true);
    scenario.component_authentication_bracket = true;
    run_managed_loopback_observing(
        &SLOT,
        &ADMISSION,
        scenario,
        None,
        || Ok(()),
        |report, _peer: [LoopbackPeerLeg<()>; 2]| {
            let report: &ManagedProtectedReport = report.ok_or(Failure::Control)?;
            let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
            let crate::ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
                return Err(Failure::Control);
            };
            let bracket: Option<[Instant; 2]> = first.component_authentication_bracket();
            assert!(bracket.is_some());
            assert_eq!(terminal.component_authentication_bracket(), bracket);
            assert_eq!(first.full_authentication_bracket(), None);
            assert_eq!(terminal.full_authentication_bracket(), None);
            assert!(first.same_ke_association(terminal));
            assert!(!first.same_exchange(terminal));
            Ok(())
        },
    )
}

/// Withhold only the terminal reply after the peer's optional NAK send.
/// # Errors
/// Preserve the separate peer's actual I/O or script failure.
/// # Panics
/// Fail if the peer does not reach its terminal response boundary.
#[cfg(any(windows, target_os = "linux"))]
fn withhold_terminal_loopback_reply(
    peer: &std::net::UdpSocket,
    sends_nak: bool,
) -> Result<(), Failure> {
    let mut observations: u8 = 0;
    let result: Result<[LoopbackPeerLeg<()>; 2], Failure> = serve_managed_loopback(
        peer,
        LoopbackSuccessor::ApplyDeny.first_reply(),
        false,
        sends_nak,
        || {
            observations = observations.checked_add(1).ok_or(Failure::Control)?;
            if observations == 4 {
                return Err(Failure::Arguments);
            }
            Ok(())
        },
    );
    match result {
        Err(Failure::Arguments) => {
            assert_eq!(observations, 4);
            Ok(())
        }
        Err(failure) => Err(failure),
        Ok(_) => Err(Failure::Control),
    }
}

/// Keep the worker's actual driver observations separate from its projected report.
/// # Errors
/// Preserve independent peer, worker admission and normal joined receiving failures.
/// # Panics
/// Fail if terminal cancellation loses the first receipt, original NAK or charged work.
#[cfg(any(windows, target_os = "linux"))]
fn assert_joined_nak_receive_stop(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    sends_nak: bool,
) -> Result<(), Failure> {
    use crate::nts_ke_experiment::datagram::ProtectedDatagramWork;

    let (peer, remote): (std::net::UdpSocket, std::net::SocketAddr) = bind_managed_loopback_peer()?;
    let LoopbackSource {
        authority,
        source,
        alias,
        expected,
        ..
    }: LoopbackSource = prepare_loopback_source(remote, None)?;
    let config: Config = Config::from_managed_protected(
        authority
            .authorize_protected_ke(&expected)
            .map_err(Failure::SourcePolicy)?,
    );
    let (job, stop): (PreparedInvocation, StopHandle) = prepare_managed_loopback(config)?;
    let cutoff: Instant = job.original_times().2;
    let watchdog: Instant = cutoff.checked_add(WAIT).ok_or(Failure::Deadline)?;
    let receiving: ManagedReceivingContext = job.managed_receiving().ok_or(Failure::Control)?;
    let work: Arc<OnceLock<Arc<ProtectedDatagramWork>>> = Arc::new(OnceLock::new());
    let worker_work: Arc<OnceLock<Arc<ProtectedDatagramWork>>> = Arc::clone(&work);
    let joined: ReceivingOutcome = std::thread::scope(|scope| {
        let peer_worker = std::thread::Builder::new()
            .spawn_scoped(scope, || withhold_terminal_loopback_reply(&peer, sends_nak))
            .map_err(|_| Failure::Control)?;
        slot.try_reserve(job)
            .and_then(|reservation: SubmissionReservation| {
                reservation.submit_bounded_successor_fixture(
                    admission,
                    component_provider,
                    move |config, provider, control, first_receipt| {
                        let observed: &Arc<ProtectedDatagramWork> = control
                            .datagram_work
                            .as_ref()
                            .ok_or_else(|| Failed::from(Failure::Control))?;
                        worker_work
                            .set(Arc::clone(observed))
                            .map_err(|_| Failed::from(Failure::Control))?;
                        loopback_control_operation(
                            config,
                            provider,
                            control,
                            first_receipt,
                            remote,
                            Box::new(|| Err(Failure::Control)),
                            true,
                        )
                    },
                    Hooks::none(),
                )
            })
            .map_err(|_| Failure::Control)?;
        let checkpoint: Result<(), Failure> = (|| {
            peer_worker.join().map_err(|_| Failure::Control)??;
            // The peer saw the successor send. The marked case also needs actual NAK admission.
            let driver: &ProtectedDatagramWork = work.get().ok_or(Failure::Control)?;
            while sends_nak && driver.first_nak_at().is_none() {
                if Instant::now() >= cutoff {
                    return Err(Failure::Deadline);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(())
        })();
        let stopped: Result<StopDisposition, Failure> = stop.request_stop();
        let collected: Result<ReceivingOutcome, Failure> = (|| {
            while !matches!(
                slot.observer().poll_until(watchdog),
                Observation::Running(true)
            ) {
                if Instant::now() >= watchdog {
                    return Err(Failure::Deadline);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            collect_available(slot).map_err(|_| Failure::Control)?;
            slot.take_for_receiving().map_err(|_| Failure::Control)
        })();
        // Always settle the submitted worker before returning the original fixture error.
        checkpoint?;
        assert_eq!(stopped?, StopDisposition::Latched);
        collected
    })?;
    let result: Result<ReceivedInvocation, RunFailed> = receive_loopback_join(
        joined,
        None,
        receiving,
        LoopbackReceivingEvent::None,
        cutoff,
    );
    let report: ManagedProtectedReport =
        ManagedProtectedReport::from_observed(Ok(ObservedInvocation {
            result,
            cleanup: crate::nts_ke_experiment::PowerObserverCleanup::default(),
        }))
        .map_err(|_| Failure::Control)?;
    let observed: &ProtectedDatagramWork = work.get().ok_or(Failure::Control)?;
    assert_nak_receive_stop_report(&report, observed, &expected, remote, cutoff, sends_nak)?;
    assert_loopback_policy(&source, &alias, remote, false, [3, 3])
}

/// Compare joined report contents against the socket driver's original observations.
/// # Errors
/// Refuse absent first history or a disposition other than terminal receive cancellation.
/// # Panics
/// Fail if the first receipt, NAK or debits differ from the independent observations.
#[cfg(any(windows, target_os = "linux"))]
fn assert_nak_receive_stop_report(
    report: &ManagedProtectedReport,
    observed: &crate::nts_ke_experiment::datagram::ProtectedDatagramWork,
    expected: &crate::SourceConfigurationSnapshot,
    remote: std::net::SocketAddr,
    cutoff: Instant,
    sends_nak: bool,
) -> Result<(), Failure> {
    use crate::ManagedProtectedTerminal;

    let ManagedProtectedTerminal::Refused(failure) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(failure.primary_labels(), Some(("currentness", "cancelled")));
    assert!(report.terminal_measurement().is_none());
    let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    assert!(first.configuration().same_configuration(expected));
    assert_eq!(first.peer_endpoint(), remote);
    assert_eq!(first.packet_bytes(), 252);
    assert_peer_timestamps(first, FIRST_PEER_TIMESTAMPS);
    let nak: Option<Instant> = observed.first_nak_at();
    assert_eq!(nak.is_some(), sends_nak);
    assert_eq!(report.first_nak_at(), nak);
    if let Some(mark) = nak {
        assert!(first.committed_at() <= mark && mark < cutoff);
    }
    assert_eq!(report.recovery_unavailable(), sends_nak);
    let driver: (usize, usize, usize) = observed.snapshot();
    assert_eq!((driver.0, driver.1), (2, 2));
    assert_eq!(
        (
            report.attempted_sends(),
            report.fully_submitted_sends(),
            report.remaining_driver_work()
        ),
        driver,
    );
    let charged_nak: usize = usize::from(sends_nak);
    assert_eq!(
        report.remaining_association_work(),
        Some((30, 31 - charged_nak, 131_072 - 140 - 84 * charged_nak)),
    );
    Ok(())
}

/// A normal joined receive cancellation preserves an actual NAK only when admitted.
/// # Errors
/// Preserve the first failing genuine marked or unmarked invocation.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receive_stop_preserves_original_nak_and_work() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for ((sends_nak, slot), admission) in [true, false].into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        assert_joined_nak_receive_stop(slot, admission, sends_nak)?;
    }
    Ok(())
}

/// Both ordinarily committed replies have diagnostics but lack an admitted mapping.
/// # Errors
/// Preserve fixture, joined receiving and original arithmetic refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_reports_absent_mapping_for_both_originals() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_joined_receiving_event(
        &SLOT,
        &ADMISSION,
        LoopbackReceivingEvent::None,
        ProtectedReceiptAdmission::MappingUnavailable,
    )
}

/// Contention at the joined receiving gate preserves both originals and retires the slot.
/// # Errors
/// Preserve fixture, joined receiving and original arithmetic refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_refuses_contended_policy_with_healthy_neighbor() -> Result<(), Failure>
{
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    assert_joined_receiving_event(
        &SLOTS[0],
        &ADMISSIONS[0],
        LoopbackReceivingEvent::PolicyContended,
        ProtectedReceiptAdmission::SourcePolicy(crate::SourcePolicyError::Contended),
    )?;
    assert_joined_receiving_event(
        &SLOTS[1],
        &ADMISSIONS[1],
        LoopbackReceivingEvent::None,
        ProtectedReceiptAdmission::MappingUnavailable,
    )
}

/// Preserve both original replies when the joined collector has no receiving context.
/// # Errors
/// Preserve fixture, joined receiving and original arithmetic refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_without_context_preserves_originals() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_joined_receiving_event(
        &SLOT,
        &ADMISSION,
        LoopbackReceivingEvent::WithoutContext,
        ProtectedReceiptAdmission::ControlUnavailable,
    )
}

/// Exercise the original commit and its immediate early neighbor with no supplied mapping.
/// # Errors
/// Preserve fixture, joined receiving and original arithmetic refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_checks_original_commit_boundary() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let cases: [(LoopbackReceivingEvent, ProtectedReceiptAdmission); 2] = [
        (
            LoopbackReceivingEvent::AtFirstCommit,
            ProtectedReceiptAdmission::MappingUnavailable,
        ),
        (
            LoopbackReceivingEvent::BeforeFirstCommit,
            ProtectedReceiptAdmission::Deadline,
        ),
    ];
    for (((event, expected), slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        assert_joined_receiving_event(slot, admission, event, expected)?;
    }
    Ok(())
}

/// Exercise the exclusive original job cutoff and its immediate early neighbor.
/// # Errors
/// Preserve fixture, joined receiving and original arithmetic refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_checks_original_cutoff_boundary() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let cases: [(LoopbackReceivingEvent, ProtectedReceiptAdmission); 2] = [
        (
            LoopbackReceivingEvent::BeforeOriginalCutoff,
            ProtectedReceiptAdmission::MappingUnavailable,
        ),
        (
            LoopbackReceivingEvent::AtOriginalCutoff,
            ProtectedReceiptAdmission::Deadline,
        ),
    ];
    for (((event, expected), slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        assert_joined_receiving_event(slot, admission, event, expected)?;
    }
    Ok(())
}

/// Replace the equal-valued definition after both ordinary packets commit.
/// # Errors
/// Preserve fixture, joined receiving and original arithmetic refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_refuses_equal_source_replacement_after_commit() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_joined_receiving_event(
        &SLOT,
        &ADMISSION,
        LoopbackReceivingEvent::ReplaceConfiguration,
        ProtectedReceiptAdmission::SourcePolicy(crate::SourcePolicyError::ConfigurationChanged),
    )
}

/// Stop the original scope after actual join without erasing either packet result.
/// # Errors
/// Preserve fixture, joined receiving and original arithmetic refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_refuses_stop_after_commit() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_joined_receiving_event(
        &SLOT,
        &ADMISSION,
        LoopbackReceivingEvent::Stop,
        ProtectedReceiptAdmission::ControlUnavailable,
    )
}

/// A poisoned original Stop gate refuses both histories before ordinary latch checks.
/// # Errors
/// Preserve real loopback, joined receiving and original arithmetic failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_refuses_poisoned_stop_with_healthy_neighbor() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    assert_joined_receiving_event(
        &SLOTS[0],
        &ADMISSIONS[0],
        LoopbackReceivingEvent::StopPoisoned,
        ProtectedReceiptAdmission::ControlUnavailable,
    )?;
    assert_joined_receiving_event(
        &SLOTS[1],
        &ADMISSIONS[1],
        LoopbackReceivingEvent::None,
        ProtectedReceiptAdmission::MappingUnavailable,
    )
}

/// Current available policy cannot revive a receipt from an earlier restriction epoch.
/// # Errors
/// Preserve fixture, joined receiving and original arithmetic refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_receiving_refuses_each_changed_restriction_epoch() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let events: [LoopbackReceivingEvent; 2] = [
        LoopbackReceivingEvent::ReenableSource,
        LoopbackReceivingEvent::ReenableEndpoint,
    ];
    for ((event, slot), admission) in events.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        assert_joined_receiving_event(
            slot,
            admission,
            event,
            ProtectedReceiptAdmission::SourcePolicy(crate::SourcePolicyError::Stale),
        )?;
    }
    Ok(())
}

/// Verify both receipts against the same outside event at the joined consumer.
/// # Errors
/// Preserve checked fixture, worker and numerical failures.
/// # Panics
/// Fail if either original exchange is lost or a joined decision changes on reporting.
#[cfg(any(windows, target_os = "linux"))]
fn assert_joined_receiving_event(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    receiving_event: LoopbackReceivingEvent,
    expected: ProtectedReceiptAdmission,
) -> Result<(), Failure> {
    let scenario: LoopbackScenario = LoopbackScenario {
        successor: LoopbackSuccessor::ApplyOrdinary,
        sends_nak: false,
        receiving_event,
        component_authentication_bracket: true,
    };
    let measurement: LoopbackMeasurement = LoopbackMeasurement {
        profile: valid_loopback_measurement_profile()?,
        scale: if matches!(
            receiving_event,
            LoopbackReceivingEvent::ReplaceConfiguration
        ) {
            // Replacing the endpoint configuration initializes its scale to unknown.
            SourceScale::Unknown
        } else {
            SourceScale::UnsmearedUtc
        },
    };
    run_managed_loopback_observing(
        slot,
        admission,
        scenario,
        Some(measurement),
        || Ok(()),
        |report, _: [LoopbackPeerLeg<()>; 2]| {
            let report: &ManagedProtectedReport = report.ok_or(Failure::Control)?;
            let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
            let crate::ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
                return Err(Failure::Control);
            };
            assert!(!first.same_exchange(terminal));
            assert!(first.committed_at() <= terminal.committed_at());
            let terminal_expected: ProtectedReceiptAdmission =
                if matches!(receiving_event, LoopbackReceivingEvent::AtFirstCommit)
                    && first.committed_at() != terminal.committed_at()
                {
                    ProtectedReceiptAdmission::Deadline
                } else {
                    expected
                };
            let dispositions: [ProtectedReceiptAdmission; 2] = [expected, terminal_expected];
            assert_eq!([first.admission(), terminal.admission()], dispositions);
            #[cfg(windows)]
            {
                let checked: bool =
                    dispositions == [ProtectedReceiptAdmission::MappingUnavailable; 2];
                assert_eq!(report.native_capture_pair(), checked.then_some(Ok(())));
                assert_eq!(report.joined_native_capture_spans().is_some(), checked);
            }
            assert_ordinary_joined_measurements(report, None)?;
            assert_eq!([first.admission(), terminal.admission()], dispositions);
            Ok(())
        },
    )
}

/// Compare both original ordinary exchanges through the joined numerical consumer.
/// # Errors
/// Preserve checked fixture, worker and numerical failures.
/// # Panics
/// Fail on dropped declarations, numerical fabrication or a lost original refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_loopback_measures_both_joined_ordinary_receipts() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static ADMISSIONS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    struct Scenario {
        measurement: Option<LoopbackMeasurement>,
        refusal: Option<MeasurementRefusal>,
    }
    let valid: ExperimentalProfile = valid_loopback_measurement_profile()?;
    let wrong_date: ExperimentalProfile =
        ExperimentalProfile::new(0, 0, LOOPBACK_MEASUREMENT_ALLOWANCE_NS)
            .map_err(|_| Failure::Control)?;
    let scenarios: [Scenario; 4] = [
        Scenario {
            measurement: None,
            refusal: Some(MeasurementRefusal::Unavailable),
        },
        Scenario {
            measurement: Some(LoopbackMeasurement {
                profile: wrong_date,
                scale: SourceScale::UnsmearedUtc,
            }),
            refusal: Some(MeasurementRefusal::DateScope),
        },
        Scenario {
            measurement: Some(LoopbackMeasurement {
                profile: valid,
                scale: SourceScale::Smeared,
            }),
            refusal: Some(MeasurementRefusal::SourceScaleConflict),
        },
        Scenario {
            measurement: Some(LoopbackMeasurement {
                profile: valid,
                scale: SourceScale::UnsmearedUtc,
            }),
            refusal: None,
        },
    ];
    for (
        (slot, admission),
        Scenario {
            measurement,
            refusal,
        },
    ) in SLOTS.iter().zip(&ADMISSIONS).zip(scenarios)
    {
        run_managed_loopback_observing(
            slot,
            admission,
            LoopbackScenario::new(LoopbackSuccessor::ApplyOrdinary, true),
            measurement,
            || Ok(()),
            |report, _: [LoopbackPeerLeg<()>; 2]| {
                let report: &ManagedProtectedReport = report.ok_or(Failure::Control)?;
                assert_ordinary_joined_measurements(report, refusal)
            },
        )?;
    }
    Ok(())
}

/// Distinguish zero, one and multiple peer eras through both original joined receipts.
/// # Errors
/// Preserve fixture setup, actual worker and joined numerical failures.
/// # Panics
/// Fail if a peer era is guessed, a refusal is changed or a successful measurement is lost.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_loopback_distinguishes_joined_peer_era_outcomes() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let last_era_zero_second: u64 = u64::from(u32::MAX);
    let scenarios: [(u64, u64, Option<MeasurementRefusal>); 3] = [
        // Include the first sealed receive second at the lower endpoint.
        (0x2233_4455, last_era_zero_second, None),
        // Start one second beyond the last sealed transmit second, with the local captures in scope.
        (
            0x5566_7789,
            last_era_zero_second,
            Some(MeasurementRefusal::EraNoCandidate),
        ),
        // Include two complete eras while retaining the same sealed peer replies.
        (0, 8_589_934_591, Some(MeasurementRefusal::EraAmbiguous)),
    ];
    for ((slot, admission), (earliest, latest, refusal)) in
        SLOTS.iter().zip(&ADMISSIONS).zip(scenarios)
    {
        let profile: ExperimentalProfile =
            ExperimentalProfile::new(earliest, latest, LOOPBACK_MEASUREMENT_ALLOWANCE_NS)
                .map_err(|_| Failure::Control)?;
        run_managed_loopback_observing(
            slot,
            admission,
            LoopbackScenario::new(LoopbackSuccessor::ApplyOrdinary, true),
            Some(LoopbackMeasurement {
                profile,
                scale: SourceScale::UnsmearedUtc,
            }),
            || Ok(()),
            |report, _: [LoopbackPeerLeg<()>; 2]| {
                let report: &ManagedProtectedReport = report.ok_or(Failure::Control)?;
                assert_ordinary_joined_measurements(report, refusal)
            },
        )?;
    }
    Ok(())
}

/// Check both original measurements and their corresponding quality outcomes.
/// # Errors
/// Preserve a missing receipt, unexpected refusal or independent quality-oracle failure.
/// # Panics
/// Fail if either receipt loses its declared allowance or returns the wrong refusal.
#[cfg(any(windows, target_os = "linux"))]
fn assert_ordinary_joined_measurements(
    report: &ManagedProtectedReport,
    refusal: Option<MeasurementRefusal>,
) -> Result<(), Failure> {
    for result in [report.first_measurement(), report.terminal_measurement()] {
        let result: Result<ExperimentalMeasurement, MeasurementRefusal> =
            result.ok_or(Failure::Control)?;
        if let Some(expected) = refusal {
            assert_eq!(result, Err(expected));
        } else {
            let measurement: ExperimentalMeasurement = result.map_err(|_| Failure::Control)?;
            assert_eq!(
                measurement.declared_limit_ns(),
                LOOPBACK_MEASUREMENT_ALLOWANCE_NS
            );
        }
    }
    assert_ordinary_joined_quality(report, refusal)
}

/// Declare broad test-only time limits so the literal peer timestamps reach the Q1 checks.
/// # Errors
/// Preserve a refusal from the real checked quality declaration.
#[cfg(any(windows, target_os = "linux"))]
fn loopback_quality_assumptions(
    maximum_advertised_distance: f64,
) -> Result<DeclaredQualityAssumptions, Failure> {
    let frequency: DeclaredFrequencyInterval =
        DeclaredFrequencyInterval::new(-1.0 / 64.0, 1.0 / 64.0).map_err(|_| Failure::Control)?;
    let limits: DeclaredQualityLimits = DeclaredQualityLimits::new(
        maximum_advertised_distance,
        1_073_741_824.0,
        1_073_741_824.0,
    )
    .map_err(|_| Failure::Control)?;
    DeclaredQualityAssumptions::new(1.0 / 1_024.0, 1.0 / 256.0, 1.0 / 512.0, frequency, limits)
        .map_err(|_| Failure::Control)
}

/// Check both actual joined receipts and each original measurement refusal.
/// # Errors
/// Preserve missing receipt, numeric refusal and independent timing-oracle failure.
/// # Panics
/// Fail on a wrong measurement error or a root-limit comparison that is not strict.
#[cfg(any(windows, target_os = "linux"))]
fn assert_ordinary_joined_quality(
    report: &ManagedProtectedReport,
    refusal: Option<MeasurementRefusal>,
) -> Result<(), Failure> {
    use crate::ManagedProtectedTerminal;

    let assumptions: DeclaredQualityAssumptions = loopback_quality_assumptions(131_072.0)?;
    let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    for (receipt, outcome, claims, timestamps) in [
        (
            first,
            report.first_quality(&assumptions),
            (5, -23, 0x8123_4567, 0xf102_0304),
            FIRST_PEER_TIMESTAMPS,
        ),
        (
            terminal,
            report.terminal_quality(&assumptions),
            (7, -19, 0xcafe_4321, 0xa0b0_9080),
            [0x4455_6677_8899_aabb, 0x5566_7788_99aa_bbcc],
        ),
    ] {
        let outcome: Result<
            ConditionalQuality<'_, crate::ManagedProtectedReceipt>,
            QualityRefusal,
        > = outcome.ok_or(Failure::Control)?;
        if let Some(expected) = refusal {
            assert!(
                matches!(outcome, Err(QualityRefusal::Measurement(actual)) if actual == expected)
            );
        } else {
            let quality: ConditionalQuality<'_, crate::ManagedProtectedReceipt> =
                outcome.map_err(|_| Failure::Control)?;
            assert_joined_quality(&quality, receipt, &assumptions, claims, timestamps)?;
        }
    }
    if refusal.is_none() {
        // First distance equals the limit exactly. The terminal uses smaller claims.
        let boundary: f64 =
            f64::from(0x8123_4567_u32) / 131_072.0 + f64::from(0xf102_0304_u32) / 65_536.0;
        let assumptions: DeclaredQualityAssumptions = loopback_quality_assumptions(boundary)?;
        assert!(matches!(
            report.first_quality(&assumptions),
            Some(Err(QualityRefusal::AdvertisedDistance))
        ));
        assert!(matches!(report.terminal_quality(&assumptions), Some(Ok(_))));
    }
    Ok(())
}

/// Compare receipt identity and computed quality with literal wire fields and brackets.
/// # Errors
/// Preserve a failed independent wall conversion from the original joined receipt.
/// # Panics
/// Fail on cross-leg substitution, rounded-first RTT or changed signed wire interpretation.
#[cfg(any(windows, target_os = "linux"))]
fn assert_joined_quality(
    quality: &ConditionalQuality<'_, crate::ManagedProtectedReceipt>,
    receipt: &crate::ManagedProtectedReceipt,
    assumptions: &DeclaredQualityAssumptions,
    (_, precision, root_delay_bits, root_dispersion_bits): (u8, i8, u32, u32),
    [receive, transmit]: [u64; 2],
) -> Result<(), Failure> {
    assert!(std::ptr::eq(quality.original_receipt(), receipt));
    assert!(std::ptr::eq(quality.declared_assumptions(), assumptions));
    assert_eq!(
        quality.peer_precision_seconds().to_bits(),
        2.0_f64.powi(i32::from(precision)).to_bits()
    );
    assert_eq!(
        quality.advertised_root_delay_seconds().to_bits(),
        (f64::from(root_delay_bits) / 65_536.0).to_bits()
    );
    assert_eq!(
        quality.advertised_root_dispersion_seconds().to_bits(),
        (f64::from(root_dispersion_bits) / 65_536.0).to_bits()
    );

    let [send, _, read]: [SoftwareClock; 3] = receipt.application_clock_captures();
    let local_ns: i128 =
        numerics_tests::ntp_nanoseconds(read.utc())? - numerics_tests::ntp_nanoseconds(send.utc())?;
    let server_q32: i128 = i128::from(transmit) - i128::from(receive);
    let raw_numerator: i128 = (local_ns << 32) - 1_000_000_000 * server_q32;
    let raw: time_domain::RoundedRationalSeconds = quality.raw_round_trip();
    assert!(raw_numerator < 0);
    assert_eq!(raw.sign(), time_domain::RationalSign::Negative);
    assert_eq!(raw.numerator_magnitude(), raw_numerator.unsigned_abs());
    assert_eq!(raw.denominator().get(), 4_294_967_296_000_000_000);
    Ok(())
}

/// Pair the genuine joined application captures with an independently timed peer.
/// Both authenticated replies cross the real Windows UDP adapter.
/// # Errors
/// Preserve the fixture and actual worker failures or refuse absent clocks.
#[cfg(windows)]
#[test]
fn managed_loopback_ordinary_legs_preserve_native_capture_placement() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_managed_loopback_observing(
        &SLOT,
        &ADMISSION,
        LoopbackScenario::new(LoopbackSuccessor::ApplyOrdinary, false),
        None,
        || {
            read_clock_coordinates().map_err(|error: ClockReadError| {
                eprintln!("native loopback peer clock read failed: {error:?}");
                Failure::Control
            })
        },
        verify_native_loopback_timing,
    )
}

/// Require both ordinary receipts from the actual join and pair each with its peer leg.
/// # Errors
/// Refuse absent first/ordinary terminal history or missing joined native spans.
/// # Panics
/// Fail if either leg lacks independent placement evidence, repeats the first
/// exchange, or overlaps the other leg.
#[cfg(windows)]
fn verify_native_loopback_timing(
    report: Option<&ManagedProtectedReport>,
    [peer_first, peer_second]: [LoopbackPeerLeg<ClockCoordinates>; 2],
) -> Result<(), Failure> {
    let report: &ManagedProtectedReport = report.ok_or(Failure::Control)?;
    let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let crate::ManagedProtectedTerminal::Ordinary(second) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert!(first.same_invocation(second));
    assert!(!first.same_exchange(second));
    let admissions: [ProtectedReceiptAdmission; 2] = [first.admission(), second.admission()];
    assert_eq!(
        admissions,
        [ProtectedReceiptAdmission::SourceScaleUnknown; 2]
    );
    let [first_span, second_span]: [&ProtectedNativeCaptureSpan; 2] = report
        .joined_native_capture_spans()
        .ok_or(Failure::Control)?;
    verify_native_loopback_leg("first", first_span, first, peer_first)?;
    verify_native_loopback_leg("successor", second_span, second, peer_second)?;
    let [_, _, first_receive]: [ClockCoordinates; 3] = first_span.captures();
    let [second_pre_send, _, _]: [ClockCoordinates; 3] = second_span.captures();
    assert_eq!(first_receive.frequency_hz(), second_pre_send.frequency_hz());
    assert!(
        first_receive.qpc_after() <= second_pre_send.qpc_before(),
        "first receive-return must complete before the worker's successor pre-send"
    );
    assert!(first_receive.filetime_100ns() <= second_pre_send.filetime_100ns());
    assert_eq!(report.native_capture_pair(), Some(Ok(())));
    assert_eq!(report.power_observation(), None);
    assert_eq!(
        report.check_timing_observations(),
        Err(ProtectedTimingObservationRefusal::PowerUnavailable),
    );
    Ok(())
}

/// Compare every joined point with the original native history.
/// # Errors
/// Refuse absent, refused or unrepresentable native history at any Engine point.
/// # Panics
/// Fail if either the joined span or historical accessors change any original point.
#[cfg(windows)]
fn verify_joined_capture_history(
    leg: &str,
    span: &ProtectedNativeCaptureSpan,
    receipt: &crate::ManagedProtectedReceipt,
) -> Result<[ClockCoordinates; 3], Failure> {
    use crate::ProtectedNativeClockObservation::Recorded;

    let original: [Option<ProtectedNativeClockObservation>; 3] =
        receipt.original_native_clock_captures();
    assert!(
        receipt.application_native_clock_captures() == original,
        "{leg} historical capture readback"
    );
    let [
        Some(Recorded(raw_pre_send)),
        Some(Recorded(raw_send_return)),
        Some(Recorded(raw_receive_return)),
    ]: [Option<ProtectedNativeClockObservation>; 3] = original
    else {
        return Err(Failure::Control);
    };
    let captures: [ClockCoordinates; 3] = span.captures();
    let raw_captures: [ClockCoordinates; 3] = [raw_pre_send, raw_send_return, raw_receive_return];
    assert_eq!(captures, raw_captures, "{leg}");
    assert_eq!(
        receipt
            .native_capture_span()
            .map(|history: ProtectedNativeCaptureSpan| history.captures()),
        Ok(raw_captures),
        "{leg} historical span"
    );
    assert_eq!(span.frequency_hz(), raw_pre_send.frequency_hz(), "{leg}");
    assert_eq!(
        span.qpc_bounds(),
        [raw_pre_send.qpc_before(), raw_receive_return.qpc_after()],
        "{leg}",
    );
    Ok(captures)
}

/// Check the joined leg against the original receipt and the actual peer.
/// # Errors
/// Preserve an absent, refused or unrepresentable original native capture.
/// # Panics
/// Fail on changed capture coordinates, different socket endpoints or frequencies,
/// reversed same-thread intervals, or ambiguous or reversed cross-thread order.
#[cfg(windows)]
fn verify_native_loopback_leg(
    leg: &str,
    span: &ProtectedNativeCaptureSpan,
    receipt: &crate::ManagedProtectedReceipt,
    peer: LoopbackPeerLeg<ClockCoordinates>,
) -> Result<(), Failure> {
    let [pre_send, send_return, receive_return]: [ClockCoordinates; 3] =
        verify_joined_capture_history(leg, span, receipt)?;
    assert_eq!(receipt.local_endpoint(), peer.client_endpoint, "{leg}");
    assert_eq!(receipt.peer_endpoint(), peer.peer_endpoint, "{leg}");
    let points: [(&str, ClockCoordinates); 5] = [
        ("engine-pre-send", pre_send),
        ("engine-send-return", send_return),
        ("peer-receive-return", peer.received),
        ("peer-pre-send", peer.sending),
        ("engine-receive-return", receive_return),
    ];
    for (point, coordinates) in points {
        assert_eq!(
            coordinates.frequency_hz(),
            pre_send.frequency_hz(),
            "{leg} {point}: different QPC frequency"
        );
        assert!(
            coordinates.qpc_before() <= coordinates.qpc_after(),
            "{leg} {point}: reversed same-thread bracket"
        );
    }

    assert!(pre_send.qpc_after() <= send_return.qpc_before(), "{leg}");
    assert!(
        send_return.qpc_after() <= receive_return.qpc_before(),
        "{leg}"
    );
    assert!(
        pre_send.filetime_100ns() <= send_return.filetime_100ns(),
        "{leg}"
    );
    assert!(
        send_return.filetime_100ns() <= receive_return.filetime_100ns(),
        "{leg}"
    );
    assert!(
        peer.received.qpc_after() <= peer.sending.qpc_before(),
        "{leg}"
    );
    assert_cross_thread_qpc_order(
        leg,
        "Engine pre-send to peer receive-return",
        pre_send.qpc_after(),
        peer.received.qpc_before(),
    );
    assert_cross_thread_qpc_order(
        leg,
        "peer pre-send to Engine receive-return",
        peer.sending.qpc_after(),
        receive_return.qpc_before(),
    );

    for (point, coordinates) in points {
        println!(
            "loopback-native leg={leg} point={point} frequency_hz={} qpc_before={} qpc_after={} filetime_100ns={}",
            coordinates.frequency_hz(),
            coordinates.qpc_before(),
            coordinates.qpc_after(),
            coordinates.filetime_100ns()
        );
    }
    Ok(())
}

/// Require an observed cross-thread QPC separation larger than one tick.
/// # Panics
/// Fail separately on ambiguous or demonstrably reversed readings.
#[cfg(windows)]
fn assert_cross_thread_qpc_order(leg: &str, interval: &str, earlier: i64, later: i64) {
    let ticks: i128 = i128::from(later) - i128::from(earlier);
    assert!(
        !(-1..=1).contains(&ticks),
        "{leg} {interval}: ambiguous cross-thread QPC order ({ticks} ticks)"
    );
    assert!(
        ticks >= 2,
        "{leg} {interval}: reversed cross-thread QPC order ({ticks} ticks)"
    );
}

/// Equal-value replacement refuses the retired control and preserves first measurement.
/// # Errors
/// Preserve fixture failure or unexpected typed refusal.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_loopback_successor_refuses_same_values_replacement_before_commit() -> Result<(), Failure>
{
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_managed_loopback_control(&SLOT, &ADMISSION, LoopbackSuccessor::ReplaceConfiguration)
}

/// Unwinding before the second decision retains only the genuine first receipt.
/// # Errors
/// Preserve fixture or actual worker receiving failure.
/// # Panics
/// Fail if joining the worker destroys the original opaque unwind payload.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_loopback_successor_unwind_preserves_first_receipt_after_join() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    run_managed_loopback_control(&SLOT, &ADMISSION, LoopbackSuccessor::Unwind)?;
    assert_eq!(SUCCESSOR_UNWIND_DROPS.load(Ordering::Acquire), 0);
    Ok(())
}

/// Admit only the fixed owned fixture's numeric IPv4 loopback endpoint.
/// # Errors
/// Refuse missing, non-Unicode, oversized, nonloopback or zero-port input before a
/// native observation/provider/worker can start.
#[cfg(windows)]
fn native_successor_endpoint(name: &str) -> Result<std::net::SocketAddr, Failure> {
    use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

    let value: std::ffi::OsString = std::env::var_os(name).ok_or(Failure::Arguments)?;
    if value.len() > 32 {
        return Err(Failure::Arguments);
    }
    let endpoint: SocketAddrV4 = value
        .to_str()
        .ok_or(Failure::Arguments)?
        .parse()
        .map_err(|_| Failure::Arguments)?;
    if endpoint.ip() != &Ipv4Addr::LOCALHOST || endpoint.port() == 0 {
        return Err(Failure::Endpoint);
    }
    Ok(SocketAddr::V4(endpoint))
}

/// Verify full native establishment, authenticated UDP continuation and joined DENY.
/// The explicitly selected peer and trust fixture must already be owned by the
/// disposable native test controller. No test clock or verifier is substituted.
/// # Errors
/// Preserve setup, normal worker operation and bounded output refusals.
/// # Panics
/// Fail if the worker or observer is not retired or the exact policy effect differs.
#[cfg(windows)]
#[test]
#[ignore = "requires the owned offline Windows TLS and UDP successor peer"]
fn native_provider_managed_loopback_successor_commits_exact_deny_after_normal_join()
-> Result<(), Failure> {
    use std::io::{self, Write};
    use std::net::SocketAddr;

    use crate::nts_ke_experiment::{report_run_failure, subscribe_power_observer};
    use crate::{
        KePreviewTarget, SourceAddressSet, SourceConfigurationSnapshot, SourceHandle,
        SourcePolicyAuthority, SourcePolicyLimits,
    };

    static SLOT: WorkerSlot = WorkerSlot::new();
    let ke: SocketAddr = native_successor_endpoint("NV_NTS_SUCCESSOR_KE_PEER")?;
    let udp: SocketAddr = native_successor_endpoint("NV_NTS_SUCCESSOR_UDP_PEER")?;
    let target: KePreviewTarget =
        KePreviewTarget::new(ke, "ke-a7e40ec4eade477dbaba6ca9e9f975a4.invalid")
            .map_err(|_| Failure::Arguments)?;
    let limits: SourcePolicyLimits =
        SourcePolicyLimits::new(2, 2, Duration::from_millis(1), Duration::from_millis(4))
            .map_err(Failure::SourcePolicy)?;
    let mut authority: SourcePolicyAuthority =
        crate::source_policy::isolated_authority(limits).map_err(Failure::SourcePolicy)?;
    let source: SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
    let alias: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    let addresses: SourceAddressSet =
        SourceAddressSet::new(&[udp]).map_err(Failure::SourcePolicy)?;
    let expected: SourceConfigurationSnapshot = authority
        .install_ke_preview_configuration(&source, addresses, target)
        .map_err(Failure::SourcePolicy)?;
    let config: Config = Config::from_managed_protected(
        authority
            .authorize_protected_ke(&expected)
            .map_err(Failure::SourcePolicy)?,
    );
    let config_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let observed: ObservedInvocation = run_observing(
        config,
        &SLOT,
        subscribe_power_observer,
        SubmissionReservation::submit_native_successor_fixture,
    )
    .map_err(|error: ObserverStartError| {
        let failure: RunFailed = match error {
            ObserverStartError::Preparation(failure) => failure,
            ObserverStartError::Registration => RunFailed::PowerRegistration,
        };
        let _reported: std::process::ExitCode = report_run_failure(&failure);
        Failure::Control
    })?;
    if let Err(failure) = &observed.result {
        let _reported: std::process::ExitCode = report_run_failure(failure);
    }
    assert_native_loopback_control(observed.result, udp, &expected)?;
    assert_loopback_policy(&source, &alias, udp, true, [4, 4])?;
    assert!(!observed.cleanup.stop_failed);
    assert_eq!(observed.cleanup.unregistration_error, None);
    assert_eq!(config_lifetime.strong_count(), 0);
    let inspect_until: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    assert_eq!(
        SLOT.observer().poll_until(inspect_until),
        Observation::Taken
    );
    assert_eq!(SLOT.sealed_count(), Ok(0));

    writeln!(
        io::stdout().lock(),
        "scope=engine-ke-prototype eligible=0 fresh_sync=0 native_successor=deny requests=2 replies=2 retained_replacements=1 worker_joined=1"
    )
    .map_err(|_| Failure::Control)
}

/// Closed actual-owner retirement choices; neither simulates native cleanup.
#[derive(Clone, Copy)]
enum HistoryRetirement {
    Ordinary,
    Panics,
}

/// Drive one actual establishment and the selected same-association managed step.
/// # Errors
/// Preserve the existing invocation owner's operation and cleanup facts.
/// # Panics
/// Fail if the scripted managed step enters another establishment or a preview.
fn scripted_managed_control_operation<'scope>(
    config: &'scope Config,
    provider: &'scope ProviderScope<'scope>,
    control: Control,
    kind: ProtectedControlKind,
) -> Operation {
    let original_expiry: Instant = control.expiry;
    let mut producer: ScriptProducer<'_> =
        ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
    producer.managed_control = Some(kind);
    let result: Operation = drive_invocation_with(config, provider, control, &mut producer);
    assert_eq!(
        (
            producer.establish_calls,
            producer.exchange_calls,
            producer.preview_calls
        ),
        (1, 1, 0)
    );
    assert!(matches!(
        producer.controls.as_slice(),
        [observed] if observed.expiry == original_expiry
    ));
    result
}

/// Exercise the actual managed two-request step through submission and joined receiving.
/// # Errors
/// Preserve source, assertion fixture, worker or receiving refusal.
/// # Panics
/// Fail if the real retired control loses its history or enters the wrong result path.
fn run_managed_control_history(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    retirement: HistoryRetirement,
    expected_kind: ProtectedControlKind,
) -> Result<(), Failure> {
    use std::net::SocketAddr;

    use crate::{
        SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority, SourcePolicySnapshot,
    };

    let earlier: Instant = Instant::now()
        .checked_sub(Duration::from_millis(20))
        .ok_or(Failure::Deadline)?;
    let (config, source, _authority): (Config, SourceHandle, SourcePolicyAuthority) =
        managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(8))?;
    let definition: SourceConfigurationSnapshot = source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    let remote: SocketAddr = SocketAddr::new(config.peer.ip(), 123);
    let before: SourcePolicySnapshot = source
        .policy_snapshot(remote)
        .map_err(Failure::SourcePolicy)?;
    let config_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let mut hooks: Hooks = Hooks::none();
    if matches!(retirement, HistoryRetirement::Panics) {
        hooks.before_retire = Some(Box::new(|| {
            std::panic::resume_unwind(Box::new(()));
        }));
    }
    let started: Instant = Instant::now();
    let result: Result<ReceivedInvocation, RunFailed> = run_joined_with(
        config,
        slot,
        None,
        |slot: &'static WorkerSlot, prepared: PreparedInvocation| {
            slot.submit_fixture(
                prepared,
                admission,
                component_provider,
                move |config, provider, control| {
                    scripted_managed_control_operation(config, provider, control, expected_kind)
                },
                hooks,
            )
        },
    );
    let history: AppliedProtectedControl = match (retirement, result) {
        (HistoryRetirement::Ordinary, Ok(ReceivedInvocation::ProtectedControl(joined))) => {
            joined.into_history()
        }
        (HistoryRetirement::Panics, Err(RunFailed::Abnormal(joined))) => {
            assert_eq!(joined.termination, Termination::Panicked);
            assert!(!joined.retired);
            assert_eq!(slot.sealed_count().map_err(|_| Failure::Control)?, 1);
            let completion: InvocationCompletion = joined
                .operation
                .ok_or(Failure::Control)?
                .map_err(|failure: Failed| failure.primary)?;
            assert!(completion.summary().is_none());
            let InvocationCompletion::ManagedProtectedControl(history) = completion else {
                return Err(Failure::Control);
            };
            history
        }
        _ => return Err(Failure::Control),
    };
    assert_eq!(history.kind(), expected_kind);
    assert!(history.configuration().same_configuration(&definition));
    assert_eq!(history.remote(), remote);
    assert_eq!(history.serial(), 2);
    assert!((started..=Instant::now()).contains(&history.decided_at()));
    let after: SourcePolicySnapshot = source
        .policy_snapshot(remote)
        .map_err(Failure::SourcePolicy)?;
    let refused: bool = expected_kind != ProtectedControlKind::Rate;
    assert_eq!(
        (after.source().refused(), after.endpoint().refused()),
        (refused, refused)
    );
    assert_eq!(
        after
            .source()
            .revision()
            .checked_sub(before.source().revision()),
        Some(3)
    );
    assert_eq!(
        after
            .endpoint()
            .revision()
            .checked_sub(before.endpoint().revision()),
        Some(3)
    );
    assert_eq!(config_lifetime.strong_count(), 0);
    let inspect_until: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    assert_eq!(
        slot.observer().poll_until(inspect_until),
        Observation::Taken
    );
    Ok(())
}

/// Preserve the three exact control histories through normal joins and DENY during unwind.
/// # Errors
/// Preserve any failure from the real joined component worker.
#[test]
fn managed_deny_worker_retains_exact_history_without_numerical_projection() -> Result<(), Failure> {
    static NORMAL: WorkerSlot = WorkerSlot::new();
    static ABNORMAL: WorkerSlot = WorkerSlot::new();
    static NORMAL_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static ABNORMAL_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static RESTRICTED: WorkerSlot = WorkerSlot::new();
    static RESTRICTED_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static THROTTLED: WorkerSlot = WorkerSlot::new();
    static THROTTLED_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    for (slot, admission, retirement, kind) in [
        (
            &NORMAL,
            &NORMAL_ADMISSION,
            HistoryRetirement::Ordinary,
            ProtectedControlKind::Deny,
        ),
        (
            &ABNORMAL,
            &ABNORMAL_ADMISSION,
            HistoryRetirement::Panics,
            ProtectedControlKind::Deny,
        ),
        (
            &RESTRICTED,
            &RESTRICTED_ADMISSION,
            HistoryRetirement::Ordinary,
            ProtectedControlKind::Restrict,
        ),
        (
            &THROTTLED,
            &THROTTLED_ADMISSION,
            HistoryRetirement::Ordinary,
            ProtectedControlKind::Rate,
        ),
    ] {
        run_managed_control_history(slot, admission, retirement, kind)?;
    }
    Ok(())
}

/// A Stop after the recorded effect cannot undo it or expose it before actual join.
/// # Errors
/// Preserve source setup, real worker, Stop and receiving refusal.
/// # Panics
/// Fail if a held or already-taken slot exposes a result, or the late Stop erases
/// the historical denial or changes the policy already applied by that denial.
#[test]
fn managed_deny_worker_post_record_stop_preserves_only_once_joined_history() -> Result<(), Failure>
{
    use std::net::SocketAddr;

    use crate::nts_ke_experiment::job::ReceivingOutcome;
    use crate::{
        ExperimentalProfile, SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority,
        SourcePolicySnapshot,
    };

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let earlier: Instant = Instant::now()
        .checked_sub(Duration::from_millis(20))
        .ok_or(Failure::Deadline)?;
    let (config, source, _authority): (Config, SourceHandle, SourcePolicyAuthority) =
        managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(8))?;
    let definition: SourceConfigurationSnapshot = source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    let remote: SocketAddr = SocketAddr::new(config.peer.ip(), 123);
    let config_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let (prepared, stop): (PreparedInvocation, StopHandle) =
        PreparedInvocation::prepare(config).map_err(|failure: Failed| failure.primary)?;
    let (hold, gate): (Box<dyn FnOnce() + Send>, Gate) = owner_gate();
    let mut hooks: Hooks = Hooks::none();
    hooks.before_retire = Some(hold);
    SLOT.submit_fixture(
        prepared,
        &ADMISSION,
        component_provider,
        |config, provider, control| {
            scripted_managed_control_operation(
                config,
                provider,
                control,
                ProtectedControlKind::Deny,
            )
        },
        hooks,
    )
    .map_err(|_| Failure::Control)?;
    gate.wait(&SLOT)?;
    assert_eq!(config_lifetime.strong_count(), 1);
    assert!(matches!(
        SLOT.take_for_receiving(),
        Err(CollectError::NotReady)
    ));
    let recorded: SourcePolicySnapshot = source
        .policy_snapshot(remote)
        .map_err(Failure::SourcePolicy)?;
    assert!(recorded.source().refused() && recorded.endpoint().refused());
    assert_eq!(stop.request_stop()?, StopDisposition::Latched);
    gate.release()?;
    collect_available(&SLOT).map_err(|_| Failure::Control)?;
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Joined
    );
    let joined: ReceivingOutcome = SLOT.take_for_receiving().map_err(|_| Failure::Control)?;
    let profile: ExperimentalProfile =
        ExperimentalProfile::new(0, u64::from(u32::MAX), 0).map_err(|_| Failure::Control)?;
    let ReceivedInvocation::ProtectedControl(received) = receive_joined(
        joined,
        Some(profile),
        None,
        #[cfg(windows)]
        || None,
    )
    .map_err(|_| Failure::Control)?
    else {
        return Err(Failure::Control);
    };
    let history: &AppliedProtectedControl = received.history();
    assert_eq!(history.kind(), ProtectedControlKind::Deny);
    assert!(history.configuration().same_configuration(&definition));
    assert_eq!(history.remote(), remote);
    assert_eq!(history.serial(), 2);
    assert!(history.decided_at() <= recorded.captured_at());
    let after: SourcePolicySnapshot = source
        .policy_snapshot(remote)
        .map_err(Failure::SourcePolicy)?;
    assert!(after.source().refused() && after.endpoint().refused());
    assert_eq!(after.source().revision(), recorded.source().revision());
    assert_eq!(after.endpoint().revision(), recorded.endpoint().revision());
    assert_eq!(config_lifetime.strong_count(), 0);
    assert!(matches!(
        SLOT.take_for_receiving(),
        Err(CollectError::NotReady)
    ));
    assert_eq!(SLOT.collect(), Err(CollectError::NotReady));
    Ok(())
}

/// Compare the actual retained payload with its pre-record observation and literals.
/// No raw constructor, fresh timestamp or result publication is performed here.
/// # Panics
/// Fail if original bytes, captures, ordinal, time or identities change during transfer.
fn assert_retained_history(
    history: &crate::nts_ke_experiment::datagram::ProtectedHistory,
    expected: &super::ProtectedWitness,
    original_chart: &Weak<RunClockContext>,
    original_origin: Instant,
    peer_times: (u64, u64),
) {
    let receipt = history.receipt();
    assert_eq!(
        history.population(),
        expected.population,
        "KE-HIST-01-original-pool-population"
    );
    assert_eq!(
        receipt.fields().header(),
        expected.receipt.fields().header(),
        "KE-HIST-01-full-header"
    );
    assert_eq!(
        (
            receipt.fields().receive().bits(),
            receipt.fields().transmit().bits()
        ),
        peer_times,
        "KE-HIST-07-exact-peer-bits"
    );
    assert_eq!(receipt.serial(), expected.receipt.serial());
    assert_eq!(
        receipt.accepted_at(),
        expected.receipt.accepted_at(),
        "KE-HIST-01-original-packet-time"
    );
    assert_eq!(receipt.local_t1(), None);
    let captures: [SoftwareClock; 3] = history.captures();
    for (actual, expected) in captures.into_iter().zip(expected.captures) {
        assert_eq!(
            (actual.monotonic(), actual.utc(), actual.monotonic_after()),
            (
                expected.monotonic(),
                expected.utc(),
                expected.monotonic_after()
            ),
            "KE-HIST-01-original-capture"
        );
    }
    assert_eq!(history.endpoints(), expected.endpoints);
    assert!(
        Weak::ptr_eq(&Arc::downgrade(history.identity()), &expected.identity),
        "KE-HIST-01-socket-identity"
    );
    assert!(
        Weak::ptr_eq(&Arc::downgrade(history.run_context()), original_chart),
        "KE-HIST-01-chart-identity"
    );
    assert_eq!(history.run_context().origin, original_origin);
    assert_eq!(expected.identity.strong_count(), 1);
}

/// Observe actual component-resource retirement independently of retained history.
/// # Panics
/// Fail on a missing witness or any backend/provider/Config still owned after join.
fn assert_retired_resources(
    config: &Weak<()>,
    provider: Option<&Weak<()>>,
    backend: Option<&Weak<()>>,
) {
    assert_eq!(
        backend.map(Weak::strong_count),
        Some(0),
        "KE-HIST-01-backend-retired-while-history-lives"
    );
    assert_eq!(provider.map(Weak::strong_count), Some(0));
    assert_eq!(config.strong_count(), 0);
}

/// Confirm that the selected wall-step fixture keeps ordered monotonic brackets.
/// # Panics
/// Fail if the selected fixture loses its genuine stepped-wall placement.
fn assert_original_wall_step(
    history: &crate::nts_ke_experiment::datagram::ProtectedHistory,
    case: ExchangeCase,
) {
    if matches!(case, ExchangeCase::AfterWallStep) {
        let [before, after, read]: [SoftwareClock; 3] = history.captures();
        assert!(before.monotonic_after() <= after.monotonic());
        assert!(after.monotonic_after() <= read.monotonic());
        assert!(after.utc() > read.utc());
    }
}

/// Carry genuine Script facts through the real driver, worker, join and final take.
/// The witness observes actual retired operation output; it cannot issue a result.
/// # Errors
/// Preserve checked input, actual Script/worker and missing-observation failures.
/// # Panics
/// Fail on changed history, refreshed time/identity, false retirement or duplicate take.
fn check_joined_protected_history(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    case: ExchangeCase,
    peer_times: (u64, u64),
    retirement: HistoryRetirement,
) -> Result<(), Failure> {
    static PANIC_DROPS: AtomicUsize = AtomicUsize::new(0);
    let Input {
        prepared,
        config_lifetime,
        ..
    } = input(&ExchangeMode::ProtectedDatagram)?;
    let original_origin = prepared.original_times().0;
    let witness = Arc::new(OnceLock::<super::ProtectedWitness>::new());
    let observed = Arc::clone(&witness);
    let chart: Arc<OnceLock<Weak<RunClockContext>>> = Arc::new(OnceLock::new());
    let observed_chart = Arc::clone(&chart);
    let resource = Arc::new(OnceLock::<Weak<()>>::new());
    let observed_resource = Arc::clone(&resource);
    let provider = Arc::new(OnceLock::<Weak<()>>::new());
    let observed_provider = Arc::clone(&provider);
    let mut hooks = Hooks::none();
    if matches!(retirement, HistoryRetirement::Panics) {
        hooks.before_retire = Some(Box::new(|| {
            std::panic::resume_unwind(Box::new(Payload {
                drops: &PANIC_DROPS,
            }))
        }));
    }
    slot.submit_fixture(
        prepared,
        admission,
        component_provider,
        move |config, provider, control| {
            assert!(observed_provider.set(provider.retirement_witness()).is_ok());
            let mut producer = ScriptProducer::new(config, provider, vec![Ok(())], case);
            let completion = drive_invocation_with(config, provider, control, &mut producer);
            if let Ok(InvocationCompletion::Protected(history)) = &completion {
                assert_eq!(history.run_context().origin, original_origin);
                assert!(
                    observed_chart
                        .set(Arc::downgrade(history.run_context()))
                        .is_ok()
                );
            }
            if let Some(history) = producer.last_protected.take() {
                assert!(observed.set(history).is_ok());
            }
            if let Some(lifetime) = producer.backend_lifetime.take() {
                assert!(observed_resource.set(lifetime).is_ok());
            }
            assert_eq!((producer.establish_calls, producer.exchange_calls), (1, 1));
            completion
        },
        hooks,
    )
    .map_err(|_| Failure::Control)?;
    let outcome = collect(slot)?;
    let expected = witness.get().ok_or(Failure::Control)?;
    let original_chart = chart.get().ok_or(Failure::Control)?;
    let completion = outcome
        .operation
        .ok_or(Failure::Control)?
        .map_err(|failure| failure.primary)?;
    let InvocationCompletion::Protected(history) = &completion else {
        return Err(Failure::Control);
    };
    assert_retained_history(
        history,
        expected,
        original_chart,
        original_origin,
        peer_times,
    );
    assert_original_wall_step(history, case);
    assert_retired_resources(&config_lifetime, provider.get(), resource.get());
    let summary: &Summary = completion.summary().ok_or(Failure::Control)?;
    assert!(summary.transmitted && summary.packet_bytes > 48);
    assert_eq!((summary.cookies, summary.cookie_bytes), (1, 12));
    match retirement {
        HistoryRetirement::Ordinary => {
            assert_eq!(outcome.termination, Termination::Returned);
            assert!(outcome.retired);
        }
        HistoryRetirement::Panics => {
            assert_eq!(
                outcome.termination,
                Termination::Panicked,
                "KE-HIST-04-retirement-panic"
            );
            assert!(!outcome.retired);
            assert_eq!(slot.sealed_count().map_err(|_| Failure::Control)?, 1);
            assert_eq!(PANIC_DROPS.load(Ordering::Acquire), 0);
        }
    }
    assert!(matches!(
        slot.take_fixture_result(),
        Err(CollectError::NotReady)
    ));
    assert!(matches!(admission.claim(), Err(Failure::ProcessUsed)));
    drop(completion);
    assert_eq!(expected.identity.strong_count(), 0);
    assert_eq!(original_chart.strong_count(), 0);
    Ok(())
}

/// Valid-tag zero T2/T3 values and a scripted local wall step remain inert history.
/// # Errors
/// Preserve actual joined Script failures; no numerical/sample constructor is invoked.
/// # Panics
/// Fail if any original bits/captures/identity are lost or cleanup is falsely inferred.
#[test]
fn whole_job_protected_history_retains_nonzero_and_zero_timestamps() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static ADMISSIONS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
    let cases: [(ExchangeCase, (u64, u64)); 6] = [
        (
            ExchangeCase::Healthy,
            (0x2233_4455_6677_8899, 0x3344_5566_7788_99aa),
        ),
        (
            ExchangeCase::AfterWallStep,
            (0x2233_4455_6677_8899, 0x3344_5566_7788_99aa),
        ),
        (ExchangeCase::ZeroReceive, (0, 0x3344_5566_7788_99aa)),
        (ExchangeCase::ZeroTransmit, (0x2233_4455_6677_8899, 0)),
        (ExchangeCase::ZeroTimestamps, (0, 0)),
        (
            ExchangeCase::MultipleCookies,
            (0x2233_4455_6677_8899, 0x3344_5566_7788_99aa),
        ),
    ];
    for ((slot, admission), (case, peer_times)) in SLOTS.iter().zip(&ADMISSIONS).zip(cases) {
        check_joined_protected_history(
            slot,
            admission,
            case,
            peer_times,
            HistoryRetirement::Ordinary,
        )?;
    }
    Ok(())
}

/// Later actual worker unwind keeps the original owning protected result available.
/// # Errors
/// Preserve actual checked input, Script and collection failures.
/// # Panics
/// Fail if panic loses recorded history, claims normal retirement or drops sealed data.
#[test]
fn whole_job_protected_history_survives_later_retirement_panic() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_joined_protected_history(
        &SLOT,
        &ADMISSION,
        ExchangeCase::Healthy,
        (0x2233_4455_6677_8899, 0x3344_5566_7788_99aa),
        HistoryRetirement::Panics,
    )
}

/// A second actual facade call receives the permanent slot refusal after healthy join.
/// # Errors
/// Preserve actual checked input, Script and synchronous facade failures.
/// # Panics
/// Fail if refusal loses its cause, re-enters Producer or retains unsubmitted input.
#[test]
fn facade_permanent_submission_refusal_preserves_cause_after_healthy_join() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let submissions = AtomicUsize::new(0);
    let producers = Arc::new(AtomicUsize::new(0));
    let config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let produced = Arc::clone(&producers);
    let completed = run_synchronously_with(config, &SLOT, None, |slot, prepared| {
        submit_facade_script(slot, prepared, &ADMISSION, &submissions, produced)
    })
    .map_err(|_| Failure::Control)?;
    assert!(completed.protected().is_none());
    assert_eq!(completed.projection().numerical(), "not_attempted");
    assert_eq!(completed.projection().numerical_reason(), "none");
    drop(completed);
    let config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let unsubmitted = Arc::downgrade(&config.lifetime);
    let produced = Arc::clone(&producers);
    let refused = run_synchronously_with(config, &SLOT, None, |slot, prepared| {
        submit_facade_script(slot, prepared, &ADMISSION, &submissions, produced)
    });
    let Err(RunFailed::Submission(cause)) = refused else {
        return Err(Failure::Control);
    };
    assert_eq!(
        cause,
        SubmitError::Used,
        "KE-HIST-06-facade-original-submission"
    );
    let registrations: Cell<usize> = Cell::new(0);
    let observed_refusal: Result<ObservedInvocation, ObserverStartError> = run_observing(
        Config::new("127.0.0.1:4460".into(), "Time.Example".into())?,
        &SLOT,
        |_stop: StopHandle| {
            registrations.set(registrations.get() + 1);
            Ok(|| Ok(()))
        },
        |reservation: SubmissionReservation| {
            submit_reserved_facade_script(
                Ok(reservation),
                &ADMISSION,
                &submissions,
                Arc::clone(&producers),
            )
        },
    );
    assert!(matches!(
        observed_refusal,
        Err(ObserverStartError::Preparation(RunFailed::Submission(
            SubmitError::Used
        )))
    ));
    assert_prestart_report(observed_refusal, ("worker-submission", "used"))?;
    assert_eq!(registrations.get(), 0);
    assert_eq!(submissions.load(Ordering::Acquire), 2);
    assert_eq!(producers.load(Ordering::Acquire), 1);
    assert_eq!(unsubmitted.strong_count(), 0);
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Taken
    );
    assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
    Ok(())
}

/// Normally joined failure retains the original primary and all three secondary facts.
/// # Errors
/// Preserve actual checked construction and genuine whole-call refusal.
/// # Panics
/// Fail if the facade replaces a cause or claims a submission/abnormal disposition.
#[test]
fn facade_actual_operation_failure_preserves_all_original_causes() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let primary: Failed = Failed {
        primary: Failure::Handshake(std::io::ErrorKind::ConnectionReset),
        cleanup: Some(Failure::Shutdown(std::io::ErrorKind::BrokenPipe)),
        admission_cleanup: Some(Failure::Control),
    };
    let config: Config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    let lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let close_code: NonZeroU32 = NonZeroU32::new(5).ok_or(Failure::Control)?;
    let closes: Cell<usize> = Cell::new(0);
    let observed: ObservedInvocation = run_observing(
        config,
        &SLOT,
        |_: StopHandle| {
            Ok(|| {
                closes.set(closes.get() + 1);
                Err(close_code)
            })
        },
        |reservation: SubmissionReservation| {
            reservation.submit_fixture(
                &ADMISSION,
                component_provider,
                move |config: &Config, provider: &ProviderScope<'_>, control: Control| {
                    let mut producer: ScriptProducer<'_> = ScriptProducer::new(
                        config,
                        provider,
                        vec![Err(primary)],
                        ExchangeCase::Healthy,
                    );
                    drive_invocation_with(config, provider, control, &mut producer)
                },
                Hooks::none(),
            )
        },
    )
    .map_err(|_| Failure::Control)?;
    let Err(RunFailed::Operation(actual)) = &observed.result else {
        return Err(Failure::Control);
    };
    assert_eq!(*actual, primary, "KE-HIST-06-facade-original-operation");
    let Err(failure) = SourceProtectedProbeReport::from_observed(Ok(observed)) else {
        return Err(Failure::Control);
    };
    assert_joined_failure_report(&failure, close_code);
    assert_eq!(closes.get(), 1);
    assert_eq!(lifetime.strong_count(), 0);
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Taken
    );
    Ok(())
}

/// Assert the specific joined failure and allowlisted output after the actual close.
/// # Panics
/// Fail if any disposition, cleanup status or redacted rendering changes.
fn assert_joined_failure_report(failure: &SourceProtectedProbeFailure, close_code: NonZeroU32) {
    assert_eq!(failure.labels(), ("handshake", "io"));
    assert_eq!(failure.primary_labels(), Some(("handshake", "io")));
    assert_eq!(failure.cleanup_labels(), Some(("shutdown", "io")));
    assert_eq!(
        failure.admission_cleanup_labels(),
        Some(("currentness", "control"))
    );
    assert_eq!(failure.power_unregistration_error(), Some(close_code));
    assert!(!failure.power_stop_failed());
    assert!(failure.source_policy_error().is_none());
    assert!(failure.retained_configuration().is_none());
    assert_eq!(
        failure.to_string(),
        "source protected probe refused: handshake/io"
    );
    assert_eq!(
        format!("{failure:?}"),
        r#"SourceProtectedProbeFailure { stage: "handshake", cause: "io", .. }"#
    );
}

/// The facade moves the complete abnormal outcome, including its genuine history.
/// # Errors
/// Preserve actual protected Script/worker failures and missing joined facts.
/// # Panics
/// Fail if partial movement loses history or changes the actual retirement disposition.
#[test]
fn facade_actual_retirement_panic_retains_owning_protected_history() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    let config = Config::from_arguments(
        vec![
            "127.0.0.1:4460".into(),
            "Time.Example".into(),
            "--protected-datagram".into(),
        ]
        .into_iter(),
    )?;
    let lifetime = Arc::downgrade(&config.lifetime);
    let result = run_synchronously_with(config, &SLOT, None, |slot, prepared| {
        let mut hooks = Hooks::none();
        hooks.before_retire = Some(Box::new(|| {
            std::panic::resume_unwind(Box::new(Payload { drops: &DROPS }))
        }));
        slot.submit_fixture(
            prepared,
            &ADMISSION,
            component_provider,
            |config, provider, control| {
                let mut producer =
                    ScriptProducer::new(config, provider, vec![Ok(())], ExchangeCase::Healthy);
                drive_invocation_with(config, provider, control, &mut producer)
            },
            hooks,
        )
    });
    let Err(RunFailed::Abnormal(outcome)) = result else {
        return Err(Failure::Control);
    };
    assert_eq!(outcome.termination, Termination::Panicked);
    assert!(!outcome.retired);
    let completion = outcome
        .operation
        .ok_or(Failure::Control)?
        .map_err(|failure| failure.primary)?;
    let InvocationCompletion::Protected(history) = &completion else {
        return Err(Failure::Control);
    };
    assert_eq!(
        (
            history.receipt().fields().receive().bits(),
            history.receipt().fields().transmit().bits()
        ),
        (0x2233_4455_6677_8899, 0x3344_5566_7788_99aa)
    );
    assert!(completion.summary().ok_or(Failure::Control)?.transmitted);
    assert_eq!(lifetime.strong_count(), 0);
    assert_eq!(SLOT.sealed_count().map_err(|_| Failure::Control)?, 1);
    assert_eq!(DROPS.load(Ordering::Acquire), 0);
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Taken
    );
    Ok(())
}

/// Submit a fixed successor sequence and inspect the actual joined report once.
/// # Errors
/// Preserve setup, submission, join and missing historical evidence failures.
/// # Panics
/// Fail on a lost NAK, missing charge, invented receipt or changed admission boundary.
#[cfg(any(windows, target_os = "linux"))]
fn check_joined_receive_sequence(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    steps: &'static [super::super::ReceiveStep],
    accepted_at: Option<u64>,
) -> Result<(), Failure> {
    use super::super::ReceiveSchedule;
    use crate::{
        ManagedProtectedReceipt, ManagedProtectedTerminal, SourceHandle, SourcePolicyAuthority,
    };

    let earlier: Instant = Instant::now()
        .checked_sub(Duration::from_millis(50))
        .ok_or(Failure::Deadline)?;
    let (config, _source, _authority): (Config, SourceHandle, SourcePolicyAuthority) =
        managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(16))?;
    let epoch: Arc<OnceLock<Instant>> = Arc::new(OnceLock::new());
    let schedule: ReceiveSchedule = ReceiveSchedule {
        epoch: Arc::clone(&epoch),
        steps,
    };
    let result: Result<ReceivedInvocation, RunFailed> =
        run_joined_with(config, slot, None, |slot, prepared| {
            slot.try_reserve(prepared)?
                .submit_bounded_successor_fixture(
                    admission,
                    component_provider,
                    move |config, provider, control, writer| {
                        let mut producer: ScriptProducer<'_> = ScriptProducer::new(
                            config,
                            provider,
                            vec![Ok(())],
                            ExchangeCase::Healthy,
                        );
                        producer.successor_reads = Some(schedule);
                        drive_successor_fixture(config, provider, control, &mut producer, writer)
                    },
                    Hooks::none(),
                )
        });
    let report: ManagedProtectedReport =
        ManagedProtectedReport::from_observed(Ok(ObservedInvocation {
            result,
            cleanup: crate::nts_ke_experiment::PowerObserverCleanup::default(),
        }))
        .map_err(|_| Failure::Control)?;
    let base: Instant = *epoch.get().ok_or(Failure::Control)?;
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    assert!(first.committed_at() <= base);
    assert_eq!(report.first_nak_at(), Some(base + Duration::from_nanos(30)));
    assert_eq!(
        (report.attempted_sends(), report.fully_submitted_sends()),
        (2, 2)
    );
    let read_bytes: usize = steps.iter().map(|(packet, _, _)| packet.len()).sum();
    assert_eq!(
        report.remaining_association_work(),
        Some((30, 31 - steps.len(), 131_072 - 140 - read_bytes))
    );
    assert_eq!(
        report.recovery_unavailable(),
        accepted_at.is_none(),
        "successor begins at {:?}",
        steps.last().map(|step| step.1)
    );
    match (report.terminal(), accepted_at) {
        (ManagedProtectedTerminal::Refused(failure), None) => {
            assert_eq!(
                failure.primary_labels(),
                Some(("protected-datagram", "refused"))
            );
            assert!(report.terminal_measurement().is_none());
        }
        (ManagedProtectedTerminal::Ordinary(receipt), Some(tick)) => {
            let [_, _, terminal]: [SoftwareClock; 3] = receipt.application_clock_captures();
            assert_eq!(terminal.monotonic(), base + Duration::from_nanos(tick));
            assert_eq!(receipt.received_at(), base + Duration::from_nanos(tick + 1));
            assert!(receipt.committed_at() >= receipt.received_at());
        }
        _ => return Err(Failure::Control),
    }
    Ok(())
}

/// Check the preceding consumed tail independently of the first NAK mark.
/// # Errors
/// Preserve each worker's actual submission and receiving failures.
/// # Panics
/// Fail on an overlapping commit, refused equality or lost first-leg history.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_successor_requires_latest_receive_tail() -> Result<(), Failure> {
    use super::super::{CORRELATED_NTSN, NTSN_WITH_COOKIE, ReceiveStep};
    use crate::nts_ke_experiment::response::fixtures::SUCCESSOR_OLD_S2C;

    const NAK: ReceiveStep = (&CORRELATED_NTSN, 30, 40);
    const REPLY: &[u8] = SUCCESSOR_OLD_S2C;
    // The second read consumes time even when it yields no receipt. In
    // particular, a discarded [50, 41] still rules out a start at 49.
    const REPEATED: ReceiveStep = (&CORRELATED_NTSN, 41, 50);
    const DISCARDED: ReceiveStep = (&NTSN_WITH_COOKIE, 41, 50);
    const REVERSED: ReceiveStep = (&NTSN_WITH_COOKIE, 50, 41);
    const CASES: [(&[ReceiveStep], Option<u64>); 13] = [
        (&[NAK, (REPLY, 40, 41)], Some(40)),
        (&[NAK, (REPLY, 41, 42)], Some(41)),
        (&[NAK, (REPLY, 20, 21)], None),
        (&[NAK, (REPLY, 39, 41)], None),
        (&[NAK, REPEATED, (REPLY, 49, 51)], None),
        (&[NAK, REPEATED, (REPLY, 50, 51)], Some(50)),
        (&[NAK, REPEATED, (REPLY, 51, 52)], Some(51)),
        (&[NAK, DISCARDED, (REPLY, 49, 51)], None),
        (&[NAK, DISCARDED, (REPLY, 50, 51)], Some(50)),
        (&[NAK, DISCARDED, (REPLY, 51, 52)], Some(51)),
        (&[NAK, REVERSED, (REPLY, 49, 51)], None),
        (&[NAK, REVERSED, (REPLY, 50, 51)], Some(50)),
        (&[NAK, REVERSED, (REPLY, 51, 52)], Some(51)),
    ];
    static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
    static ADMISSIONS: [ProcessAdmission; CASES.len()] =
        [const { ProcessAdmission::new() }; CASES.len()];
    for (((steps, expected), slot), admission) in CASES.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        check_joined_receive_sequence(slot, admission, steps, expected)?;
    }
    Ok(())
}

/// Check each joined ordinary receipt against one declared era window.
/// Only the first peer receive second precedes the lower bound. Both local
/// capture spans and the other three peer timestamps remain in scope.
/// # Errors
/// Preserve loopback and worker failures or refuse missing terminal evidence.
/// # Panics
/// Fail if a declaration crosses jobs, a first refusal changes or a terminal loses quality.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn managed_joined_quality_keeps_each_leg_on_its_own_era() -> Result<(), Failure> {
    use crate::{ManagedProtectedReceipt, ManagedProtectedTerminal};

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let profile: ExperimentalProfile = ExperimentalProfile::new(
        0x2233_4456,
        u64::from(u32::MAX),
        LOOPBACK_MEASUREMENT_ALLOWANCE_NS,
    )
    .map_err(|_| Failure::Control)?;
    let assumptions: DeclaredQualityAssumptions = loopback_quality_assumptions(131_072.0)?;
    run_managed_loopback_observing(
        &SLOT,
        &ADMISSION,
        LoopbackScenario::new(LoopbackSuccessor::ApplyOrdinary, false),
        Some(LoopbackMeasurement {
            profile,
            scale: SourceScale::UnsmearedUtc,
        }),
        || Ok(()),
        |report, _: [LoopbackPeerLeg<()>; 2]| {
            let report: &ManagedProtectedReport = report.ok_or(Failure::Control)?;
            let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
            let ManagedProtectedTerminal::Ordinary(terminal): &ManagedProtectedTerminal =
                report.terminal()
            else {
                return Err(Failure::Control);
            };
            assert!(!first.same_exchange(terminal));
            assert_eq!(
                report.first_measurement(),
                Some(Err(MeasurementRefusal::EraNoCandidate))
            );
            assert!(matches!(
                report.first_quality(&assumptions),
                Some(Err(QualityRefusal::Measurement(
                    MeasurementRefusal::EraNoCandidate
                )))
            ));

            let measurement: ExperimentalMeasurement = report
                .terminal_measurement()
                .ok_or(Failure::Control)?
                .map_err(|_| Failure::Control)?;
            assert_eq!(
                measurement.declared_limit_ns(),
                LOOPBACK_MEASUREMENT_ALLOWANCE_NS
            );
            let quality: ConditionalQuality<'_, ManagedProtectedReceipt> = report
                .terminal_quality(&assumptions)
                .ok_or(Failure::Control)?
                .map_err(|_| Failure::Control)?;
            assert_eq!(quality.nominal_phase(), measurement.nominal_phase());
            assert_eq!(quality.acquisition_age(), measurement.acquisition_age());
            assert_joined_quality(
                &quality,
                terminal,
                &assumptions,
                (7, -19, 0xcafe_4321, 0xa0b0_9080),
                [0x4455_6677_8899_aabb, 0x5566_7788_99aa_bbcc],
            )
        },
    )?;
    check_managed_pair_declarations()
}

/// Exercise distinct checked profiles and both directions of declared/absent transfer.
/// # Errors
/// Preserve declaration, actual loopback, report and numerical observation failures.
/// # Panics
/// Fail on a declaration shared across jobs or applied to the wrong original receipt.
#[cfg(any(windows, target_os = "linux"))]
fn check_managed_pair_declarations() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];

    let full: Option<ExperimentalProfile> = Some(valid_loopback_measurement_profile()?);
    let narrow: Option<ExperimentalProfile> = Some(
        ExperimentalProfile::new(0x2233_4456, u64::from(u32::MAX), 29_000_000_000)
            .map_err(|_| Failure::Control)?,
    );
    let both: [Result<u64, MeasurementRefusal>; 2] = [Ok(30_000_000_000); 2];
    let terminal: [Result<u64, MeasurementRefusal>; 2] =
        [Err(MeasurementRefusal::EraNoCandidate), Ok(29_000_000_000)];
    let absent: [Result<u64, MeasurementRefusal>; 2] = [Err(MeasurementRefusal::Unavailable); 2];
    for ((slot, admission), (declarations, [first_expected, second_expected])) in
        SLOTS.iter().zip(&ADMISSIONS).zip([
            ([full, narrow], [both, terminal]),
            ([None, full], [absent, both]),
            ([narrow, None], [terminal, absent]),
        ])
    {
        let pair: ManagedProtectedPairReport = observe_managed_pair(
            slot,
            admission,
            PairConfigurations::Shared,
            PairResumeDelivery::None,
            |_| Ok(()),
            declarations,
            #[cfg(windows)]
            PairClockCase::Native(None),
        )?;
        let second: &ManagedProtectedReport = pair
            .second()
            .ok_or(Failure::Control)?
            .map_err(|_| Failure::Control)?;
        assert_pair_declaration(pair.first(), first_expected)?;
        assert_pair_declaration(second, second_expected)?;
    }
    Ok(())
}

/// Inspect the ordinary legs with the same broad and precision-bound Q1 declarations.
/// # Errors
/// Preserve missing observations, invalid assumptions and unavailable time differences.
/// # Panics
/// Fail on changed declaration, age, quality, original receipt or boundary semantics.
#[cfg(any(windows, target_os = "linux"))]
fn assert_pair_declaration(
    report: &ManagedProtectedReport,
    [first_expected, terminal_expected]: [Result<u64, MeasurementRefusal>; 2],
) -> Result<(), Failure> {
    let first: &crate::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let crate::ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    let broad: DeclaredQualityAssumptions = loopback_quality_assumptions(131_072.0)?;
    // Local quantum 2^-10 plus peer quantum 2^-23 equals 8193 / 2^23 s.
    // Only the first leg fits. Its literal peer span still exceeds this ceiling.
    let limits: DeclaredQualityLimits =
        DeclaredQualityLimits::new(131_072.0, 8_193.0 / 8_388_608.0, 1_073_741_824.0)
            .map_err(|_| Failure::Control)?;
    let frequency: DeclaredFrequencyInterval =
        DeclaredFrequencyInterval::new(-1.0 / 64.0, 1.0 / 64.0).map_err(|_| Failure::Control)?;
    let tight: DeclaredQualityAssumptions =
        DeclaredQualityAssumptions::new(1.0 / 1_024.0, 1.0 / 256.0, 1.0 / 512.0, frequency, limits)
            .map_err(|_| Failure::Control)?;
    for (
        receipt,
        expected,
        measurement,
        quality,
        limited,
        delay_refusal,
        precision,
        claims,
        timestamps,
    ) in [
        (
            first,
            first_expected,
            report.first_measurement(),
            report.first_quality(&broad),
            report.first_quality(&tight),
            QualityRefusal::AdjustedDelay,
            8_193.0_f64,
            (5, -23, 0x8123_4567, 0xf102_0304),
            FIRST_PEER_TIMESTAMPS,
        ),
        (
            terminal,
            terminal_expected,
            report.terminal_measurement(),
            report.terminal_quality(&broad),
            report.terminal_quality(&tight),
            QualityRefusal::PrecisionDelay,
            8_208.0_f64,
            (7, -19, 0xcafe_4321, 0xa0b0_9080),
            [0x4455_6677_8899_aabb, 0x5566_7788_99aa_bbcc],
        ),
    ] {
        // The wire intervals are identical. Check each endpoint even on refusal.
        assert_peer_timestamps(receipt, timestamps);
        assert_peer_quality(receipt, claims);
        assert_eq!(receipt.leap_indicator(), 0);
        let timing: ReceiptTiming = original_receipt_timing(receipt.original_worker_history())?;
        timing.assert_projection(receipt);
        let measured: Result<ExperimentalMeasurement, MeasurementRefusal> =
            measurement.ok_or(Failure::Control)?;
        assert_eq!(
            measured.map(ExperimentalMeasurement::declared_limit_ns),
            expected,
            "per-job declaration"
        );
        let refused: QualityRefusal =
            expected.map_or_else(QualityRefusal::Measurement, |_| delay_refusal);
        assert_eq!(
            limited.ok_or(Failure::Control)?.err(),
            Some(refused),
            "quality limit"
        );
        let outcome: Result<
            ConditionalQuality<'_, crate::ManagedProtectedReceipt>,
            QualityRefusal,
        > = quality.ok_or(Failure::Control)?;
        if let Err(reason) = expected {
            assert_eq!(outcome.err(), Some(QualityRefusal::Measurement(reason)));
            continue;
        }
        let value: ConditionalQuality<'_, crate::ManagedProtectedReceipt> =
            outcome.map_err(|_| Failure::Control)?;
        assert_joined_quality(&value, receipt, &broad, claims, timestamps)?;
        assert_eq!(
            value.combined_precision_seconds().to_bits(),
            (precision / 8_388_608.0).to_bits()
        );
        let measurement: ExperimentalMeasurement = measured.map_err(|_| Failure::Control)?;
        timing.assert_measurement(measurement, timestamps)?;
        let joined: Duration = measurement
            .acquisition_age()
            .checked_add(receipt.acceptance_to_join_delay().ok_or(Failure::Control)?)
            .ok_or(Failure::Control)?;
        assert_eq!(value.acquisition_age(), measurement.acquisition_age());
        assert_eq!(value.nominal_phase(), measurement.nominal_phase());
        assert_eq!(receipt.age_at_join(), Some(joined));
        assert_eq!(value.age_at_join(), Some(joined));
    }
    Ok(())
}

/// Controlled transport through the real submitted worker, physical join and guarded take.
#[cfg(any(windows, target_os = "linux"))]
mod history_worker {
    mod absence;
    mod delay;
    mod forecast;
    mod phase;
    mod poll;

    use absence::MissingStamp;
    pub(super) use absence::{missing_groups, missing_refusals};

    use forecast::{check_forecast_difference, check_frequency_points};
    use std::cell::Cell;
    use std::io;
    use std::net::SocketAddr;
    use std::num::{NonZeroU32, NonZeroU64};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, OnceLock, Weak};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use zeroize::Zeroizing;

    use super::{
        Gate, ReceiptTiming, assert_joined_quality, assert_loopback_policy, assert_peer_quality,
        assert_peer_timestamps, component_provider, loopback_quality_assumptions, numerics_tests,
        original_receipt_timing, owner_gate, valid_loopback_measurement_profile,
    };
    use crate::nts_ke_experiment::association::ledger::{AppliedProtectedControl, Status};
    use crate::nts_ke_experiment::association::{AssociationCandidate, AssociationOwner};
    use crate::nts_ke_experiment::datagram::tests::{
        CORRELATED_NTSN, PROTECTED_DENY, ReceiveSchedule, ReceiveStep, Script, ScriptRead,
        ScriptSend, backend, entropy, exchange_successor_observing, history_initial_with_wall,
        managed_attempt_config, managed_component_keys, successor_entropy,
    };
    use crate::nts_ke_experiment::datagram::{
        DatagramError, JoinedDatagramWork, ManagedProtectedHistory, ObservedRetiredSuccessor,
        ProtectedCompletion, ReceivedInvocation, RetiredProtectedResponse, SuccessorFailure,
        receive_joined,
    };
    use crate::nts_ke_experiment::job::{
        CollectError, FirstReceiptWriter, Hooks, JoinedOutcome, ManagedWorker, Operation,
        ProtectedRequests, ReceivingOutcome, SubmissionReservation, SubmitError, SubmittedJob,
        Termination, WorkerSlot,
    };
    use crate::nts_ke_experiment::managed_preview::{MeasuredReceipt, SeriesMeasurement};
    use crate::nts_ke_experiment::power_target::{
        ActivePower, ManagedPowerObservation, PowerTarget,
    };
    use crate::nts_ke_experiment::process::{ProcessAdmission, ProviderScope};
    use crate::nts_ke_experiment::profile::{FullAuthenticationBracket, StrictProfile};
    use crate::nts_ke_experiment::receiving::{
        CoreCommit, CoreDraft, FixtureHistory, FixtureMapping, FixtureMappingOwner,
        FixtureNativeCapture, HistoryClock, HistoryDeclaration, HistoryMapping,
        HistoryMappingLease, HistoryMappingOwner, ManagedReceiving, ManagedReceivingContext,
        MappingBounds, OrdinaryReportFacts, PreparedSeries, ProjectionCase, PublicationRefusal,
        PublishedSeries, ReceivedOrdinaryReceipt,
    };
    use crate::nts_ke_experiment::recovery::Producer;
    use crate::nts_ke_experiment::response::{ControlProtection, ProtectedControlKind, fixtures};
    use crate::nts_ke_experiment::{
        Config, Control, Failed, Failure, InvocationCompletion, ManagedObservedJob,
        ManagedSuccessorEffect, ManagedSuccessorTerminal, ObservedInvocation, RunFailed,
        StopDisposition, StopHandle, Summary, drive_successor_fixture, finish_observing,
        prepare_managed_observed,
    };
    use crate::source_policy::observations::{InstantRead, ReadCount};
    use crate::{
        ConditionalQuality, DeclaredQualityAssumptions, ExperimentalProfile,
        ManagedProtectedReceipt, ManagedProtectedReport, ManagedProtectedSeriesReport,
        ManagedProtectedTerminal, MeasurementRefusal, ProtectedAgreementKind,
        ProtectedReceiptAdmission, QualityRefusal, SoftwareClock, SourceConfigurationSnapshot,
        SourceHandle, SourcePolicyAuthority, SourcePolicyError, SourcePolicyTarget,
        SourceProtectedProbeFailure,
    };

    /// Each case gets one static slot, one process claim and a new managed source.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(super) enum Case {
        /// Consume three original allocations with ordered, equal final observations.
        Healthy,
        /// A separately sealed middle reply advertises nonzero root contributions.
        Advertised,
        /// The three fixed wall observations give a representable constant phase.
        /// The newest authenticated reply adds distinct root delay and dispersion.
        NewestAdvertised,
        /// Common observation exactly one second after the oldest acceptance.
        AgeLimit,
        /// The oldest alone expires before the last original is processed.
        PastLimit,
        /// All three reads are individually valid but the first predates the final commit.
        BeforeCommit,
        /// A timely terminal cannot replace a refused middle visit.
        MiddleReversal,
        /// Reaching job expiry prevents even the terminal mapping observation.
        JobCutoff,
        /// Three individual controls without a power gate cannot form a joint decision.
        Unobserved,
        /// Only the middle peer receive stamp lies in the narrower declared era.
        Narrow,
        /// A correlated NAK precedes the middle ordinary packet.
        Nak,
        /// The last request observes two NAKs and an authenticated ordinary packet.
        Repeated,
        /// Each continuation observes one NAK before its own ordinary packet.
        Across,
        /// The same two terminal NAKs precede an authenticated DENY.
        Denied,
        /// Two joinable modeled extents cannot turn this history into a pair.
        Outer,
        /// A read after the middle reverts to a still otherwise valid instant.
        Reversed,
        /// Replace the prebound mapping with an identical later issuance.
        Withdrawn,
        /// No association or protected entry may be invented on setup failure.
        Establish,
        /// The middle commit samples exactly the original expiry.
        Expiry,
        /// Same definition, new epoch after middle retirement.
        Stale,
        /// Latch the original scope before spending the final continuation.
        Stop,
        /// Keep the same middle NAK through a third send and a failed local read.
        Read,
        /// Unwind after the second checkpoint but before another checkout.
        Unwind,
        /// Unwind after the worker has recorded its final ordinary result.
        Retirement,
        /// Poison the occupied second checkpoint without a worker unwind.
        Poison,
        /// Challenge the public projection with a complete series.
        Pair,
        /// Challenge it with a series that never established.
        EmptyPair,
    }

    /// Weight assumed by the private Core comparison, unrelated to peer precision.
    const WEIGHT_PRECISION: f64 = 1.0 / 2048.0;

    /// No supplemental recording outside the isolated export build.
    type Trace = ();

    /// The receipt owner supplies the numerical payload, even in the export build.
    type Row = (SeriesMeasurement, Trace);
    /// Original measurements retained across the occupied-destination refusal.
    type SavedMeasurement = (Weak<ManagedProtectedHistory>, i128, u64, [u64; 2], u64);

    /// The receiving callback only prepares. The collector alone takes the rows.
    struct Handoff {
        /// Only the selected history routes have this independent consumer.
        selected: bool,
        /// Choose an input substitution before consuming the original histories.
        action: Closing,
        /// Retain the exact preparation refusal until normal retirement.
        refused: OnceLock<PublicationRefusal>,
        /// Count actual closing callbacks independently of a successful publication.
        samples: AtomicUsize,
        /// One pending calculation, inaccessible to the worker.
        pending: Mutex<Option<PreparedSeries<Trace>>>,
        /// Fixed pre-submission limit on age from the trailing receive edge.
        receive_limit: Duration,
    }

    impl Handoff {
        /// Fix the selected publication routes and receive allowance before submission.
        fn new(case: Case, action: Closing) -> Self {
            Self {
                action,
                refused: OnceLock::new(),
                samples: AtomicUsize::new(0),
                selected: matches!(
                    case,
                    Case::Healthy
                        | Case::Advertised
                        | Case::NewestAdvertised
                        | Case::AgeLimit
                        | Case::Repeated
                        | Case::Across
                        | Case::Denied
                ),
                pending: Mutex::new(None),
                receive_limit: if matches!(
                    case,
                    Case::Healthy
                        | Case::Advertised
                        | Case::NewestAdvertised
                        | Case::Repeated
                        | Case::Across
                        | Case::Denied
                ) {
                    AGE
                } else {
                    super::WAIT
                },
            }
        }

        /// Stage only the complete result of this original guarded visit.
        /// # Errors
        /// Refuse busy or occupied custody. Record a preparation refusal
        /// separately so the caller can observe it without publishing a row.
        fn stage(&self, history: FixtureHistory<'_>, mut rows: [Row; 3]) -> Result<(), Failure> {
            let mut pending: std::sync::MutexGuard<'_, Option<PreparedSeries<Trace>>> =
                self.pending.try_lock().map_err(|_| Failure::Control)?;
            if pending.is_some() {
                return Err(Failure::Control);
            }
            match self.action {
                Closing::Crossed => rows.swap(0, 1),
                Closing::DuplicateFirst => rows[0].0 = rows[1].0.clone(),
                Closing::DuplicateMiddle => rows[1].0 = rows[0].0.clone(),
                Closing::DuplicateLast => rows[2].0 = rows[1].0.clone(),
                _ => {}
            }
            match history.prepare(rows, self.receive_limit, WEIGHT_PRECISION) {
                Ok(prepared) => *pending = Some(prepared),
                Err(reason) => self.refused.set(reason).map_err(|_| Failure::Control)?,
            }
            Ok(())
        }

        /// Take at most once, releasing this private slot before entering power.
        /// # Errors
        /// Fail on unavailable custody. Never substitute a prior result.
        fn take(&self) -> Result<Option<PreparedSeries<Trace>>, Failure> {
            Ok(self
                .pending
                .try_lock()
                .map_err(|_| Failure::Control)?
                .take())
        }
    }

    /// A single changed field or a translated interval of unchanged width.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(super) enum QualityChange {
        /// Historical quantum, distinct from weighting precision.
        Quantum,
        /// Transmit capture allowance.
        Transmit,
        /// Receive capture allowance.
        Receive,
        /// Lower signed frequency endpoint.
        Lower,
        /// Upper signed frequency endpoint.
        Upper,
        /// Maximum advertised distance.
        Advertised,
        /// Maximum delay.
        Delay,
        /// Maximum peer processing.
        Processing,
        /// Translate both endpoints to start at positive zero.
        Shifted,
        /// Same translated interval with negative zero as its lower bound.
        NegativeZero,
    }

    impl QualityChange {
        /// Rebuild checked inputs from the independent acquisition literals.
        /// The translated intervals preserve the half-width used for dispersion.
        /// # Errors
        /// Refuse any failed interval, limit or quality construction.
        fn declaration(self) -> Result<DeclaredQualityAssumptions, Failure> {
            let adjust = |field: Self, value: f64| -> f64 {
                if self == field {
                    value.next_up()
                } else {
                    value
                }
            };
            let (lower, upper): (f64, f64) = match self {
                Self::Shifted => (0.0, 1.0 / 32.0),
                Self::NegativeZero => (-0.0, 1.0 / 32.0),
                _ => (
                    adjust(Self::Lower, -1.0 / 64.0),
                    adjust(Self::Upper, 1.0 / 64.0),
                ),
            };
            let interval: crate::DeclaredFrequencyInterval =
                crate::DeclaredFrequencyInterval::new(lower, upper)
                    .map_err(|_| Failure::Control)?;
            let limits: crate::DeclaredQualityLimits = crate::DeclaredQualityLimits::new(
                adjust(Self::Advertised, 131_072.0),
                adjust(Self::Delay, 1_073_741_824.0),
                adjust(Self::Processing, 1_073_741_824.0),
            )
            .map_err(|_| Failure::Control)?;
            DeclaredQualityAssumptions::new(
                adjust(Self::Quantum, 1.0 / 1_024.0),
                adjust(Self::Transmit, 1.0 / 256.0),
                adjust(Self::Receive, 1.0 / 512.0),
                interval,
                limits,
            )
            .map_err(|_| Failure::Control)
        }
    }

    /// A controlled change in the calculation or after its preparation.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(super) enum Closing {
        /// Reuse the terminal tick for an independent read at equal time.
        Equal,
        /// The oldest receive is exactly one second old.
        ReceiveLimit,
        /// Only the oldest trailing receive is stale.
        ReceiveLate,
        /// Only the oldest acceptance is stale.
        AcceptanceLate,
        /// Admit at the last tick of a shorter job.
        JobLast,
        /// Refuse at the earlier job end with the mapping still valid.
        JobEnd,
        /// Admit at the last tick of a shorter mapping.
        MappingLast,
        /// Refuse at the earlier mapping end with the job still live.
        MappingEnd,
        /// The original deadline is exclusive.
        Deadline,
        /// The closing observation must not precede preparation.
        Reversed,
        /// Withdraw the original evidence.
        Withdraw,
        /// Replace the original revision with numerically identical evidence.
        Reissue,
        /// Attempt a substitution by a different owner on revision one.
        Foreign,
        /// Deliver a real controlled resume immediately after releasing power.
        Resume,
        /// Deliver Resume after the third Core append has been prepared.
        LateResume,
        /// Stop the original scope independently of power.
        Stop,
        /// Reissue the source epoch using the real authority.
        Policy,
        /// Change only the current weighting by one representable value.
        Precision,
        /// Change only the middle calculation under the original context.
        MixedQuality,
        /// Change only the first calculation under the original context.
        FirstQuality,
        /// Change only the last calculation under the original context.
        LastQuality,
        /// Supply three mutually consistent calculations from another interval.
        SharedQuality,
        /// Calculate without a declaration on the original collector.
        MissingQuality,
        /// Withdraw only the quality declaration after preparation.
        LostQuality,
        /// Replace valid quality inputs after preparation.
        ChangedQuality(QualityChange),
        /// Restate the original negative zero with a fresh checked declaration.
        RestatedZero,
        /// Change only the sign of the original zero endpoint.
        ChangedSign,
        /// A withdrawn mapping must take precedence over changed quality inputs.
        WithdrawChanged,
        /// Reconstruct an equal checked declaration after staging.
        Restated,
        /// Remove the declaration only after all three calculations succeeded.
        Undeclared,
        /// Retain the allowance but exclude the two outer peer stamps.
        Narrowed,
        /// Change only the residual allowance by a single nanosecond.
        LessResidual,
        /// Replace the first calculation alone. Swapping would also break the middle check.
        DuplicateFirst,
        /// Supply the first calculation in place of the middle one.
        DuplicateMiddle,
        /// Permute the first two successful calculations.
        Crossed,
        /// Supply the middle calculation again in place of the last one.
        DuplicateLast,
        /// A different, already published series owns the destination.
        Occupied,
    }

    impl Closing {
        /// Select the original quality declaration independently of the three results.
        /// # Errors
        /// Refuse invalid assumptions before reserving the worker.
        /// # Panics
        /// Require the negative-zero neighbor to start with the original sign bit.
        fn initial_quality(self) -> Result<DeclaredQualityAssumptions, Failure> {
            if matches!(self, Self::RestatedZero | Self::ChangedSign) {
                let initial: DeclaredQualityAssumptions =
                    QualityChange::NegativeZero.declaration()?;
                assert_eq!(
                    initial.frequency_interval().lower().to_bits(),
                    (-0.0_f64).to_bits()
                );
                Ok(initial)
            } else {
                loopback_quality_assumptions(131_072.0)
            }
        }

        /// Fix the independent job and mapping ends before starting any worker.
        /// # Errors
        /// Reject overflow in either exclusive cutoff.
        fn ends(self, start: Instant) -> Result<(Instant, Instant), Failure> {
            let later: Instant = start.checked_add(super::WAIT).ok_or(Failure::Deadline)?;
            let earlier_end: Instant = start.checked_add(AGE).ok_or(Failure::Deadline)?;
            Ok(match self {
                Closing::JobLast | Closing::JobEnd => (earlier_end, later),
                Closing::MappingLast | Closing::MappingEnd => (later, earlier_end),
                _ => (later, later),
            })
        }

        /// Script the fourth read independently from the original three.
        /// # Errors
        /// Refuse missing originals or unrepresentable boundaries.
        /// # Panics
        /// Establish that the chosen expiry discriminates just one age.
        fn reading(
            self,
            facts: &Expected,
            cutoff: Instant,
            mapping_end: Instant,
        ) -> Result<Instant, Failure> {
            let terminal: Instant = facts.readings[2];
            let tick: Duration = Duration::from_nanos(1);
            let prior: &Originals = &facts.receipts;
            let first: ReceiptTiming =
                original_receipt_timing(prior[0].as_deref().ok_or(Failure::Control)?)?;
            let from_receive: Instant = first.captures[2]
                .2
                .checked_add(AGE)
                .ok_or(Failure::Deadline)?;
            let from_accept: Instant = first
                .accepted_at
                .checked_add(AGE)
                .ok_or(Failure::Deadline)?;
            let now: Instant = match self {
                Self::ReceiveLimit => from_receive,
                Self::ReceiveLate => from_receive.checked_add(tick).ok_or(Failure::Deadline)?,
                Self::AcceptanceLate => from_accept.checked_add(tick).ok_or(Failure::Deadline)?,
                Self::JobLast => cutoff.checked_sub(tick).ok_or(Failure::Deadline)?,
                Self::MappingLast => mapping_end.checked_sub(tick).ok_or(Failure::Deadline)?,
                Self::MappingEnd => mapping_end,
                Self::Deadline | Self::JobEnd => cutoff,
                Self::Reversed => terminal.checked_sub(tick).ok_or(Failure::Deadline)?,
                _ => terminal,
            };
            if matches!(
                self,
                Self::ReceiveLimit | Self::ReceiveLate | Self::AcceptanceLate
            ) {
                assert!(terminal <= now && now < cutoff);
                if self == Self::AcceptanceLate {
                    assert_eq!(terminal, from_accept);
                    assert!(now.duration_since(first.captures[2].2) < super::WAIT);
                } else {
                    assert!(now < from_accept);
                }
                for later in &prior[1..] {
                    let timing: ReceiptTiming =
                        original_receipt_timing(later.as_deref().ok_or(Failure::Control)?)?;
                    assert!(now.duration_since(timing.captures[2].2) < AGE);
                }
            }
            if matches!(
                self,
                Self::JobLast | Self::JobEnd | Self::MappingLast | Self::MappingEnd
            ) {
                assert!(terminal < now);
                assert_ne!(cutoff, mapping_end);
                assert_eq!(
                    cutoff < mapping_end,
                    matches!(self, Self::JobLast | Self::JobEnd)
                );
                assert!(now.duration_since(first.captures[2].2) < AGE);
                assert!(now.duration_since(first.accepted_at) < AGE);
            }
            Ok(now)
        }

        /// Fixed expectations for the effect, independent of the historical reports.
        /// # Errors
        /// Return only the refusal required by the selected scenario.
        const fn expected(self) -> Result<(), PublicationRefusal> {
            use ProtectedReceiptAdmission as Admission;
            let reason: Admission = match self {
                Self::Equal
                | Self::Restated
                | Self::RestatedZero
                | Self::ReceiveLimit
                | Self::JobLast
                | Self::MappingLast => {
                    return Ok(());
                }
                Self::MappingEnd => Admission::MappingValidity,
                Self::ReceiveLate | Self::AcceptanceLate => Admission::ReceiptAge,
                Self::JobEnd | Self::Deadline | Self::Reversed => Admission::Deadline,
                Self::Withdraw | Self::WithdrawChanged | Self::Reissue => {
                    Admission::MappingWithdrawn
                }
                Self::MixedQuality
                | Self::FirstQuality
                | Self::LastQuality
                | Self::SharedQuality
                | Self::MissingQuality
                | Self::LostQuality
                | Self::ChangedQuality(_)
                | Self::ChangedSign => {
                    return Err(PublicationRefusal::Quality);
                }
                Self::Foreign => Admission::ForeignMapping,
                Self::Crossed
                | Self::DuplicateFirst
                | Self::DuplicateMiddle
                | Self::DuplicateLast => Admission::ForeignReceipt,
                Self::Narrowed | Self::Undeclared | Self::LessResidual => {
                    return Err(PublicationRefusal::Declaration);
                }
                Self::Resume | Self::LateResume => Admission::PowerInvalidated,
                Self::Stop => Admission::ControlUnavailable,
                Self::Policy => Admission::SourcePolicy(SourcePolicyError::Stale),
                Self::Precision => return Err(PublicationRefusal::Precision),
                Self::Occupied => return Err(PublicationRefusal::Occupied),
            };
            Err(PublicationRefusal::Receiving(reason))
        }
    }

    /// A missing proposal has no closing decision, even after a successful join.
    enum ClosingAttempt {
        /// No complete preparation survived the original transfer.
        Absent,
        /// The closing consumer took the calculation exactly once.
        Taken(Result<(), PublicationRefusal>),
    }

    /// Independently select the controlled consumer before acquiring a worker.
    #[derive(Clone, Copy)]
    enum PublicationTarget {
        /// Retain the original fixture-only publication control.
        Fixture,
        /// Prepare and commit the actual Core history under the original gates.
        Core,
    }

    impl PublicationTarget {
        /// Prepare the selected private destination before the late action.
        /// # Errors
        /// Preserve any refusal to construct the original Core draft.
        fn draft(
            self,
            prepared: &PreparedSeries<Trace>,
            context: &ManagedReceivingContext,
            case: Case,
        ) -> Result<Option<CoreDraft>, Failure> {
            match self {
                Self::Fixture => Ok(None),
                Self::Core => {
                    let projection_case: ProjectionCase = match case {
                        Case::NewestAdvertised => ProjectionCase::AdvertisedNewest,
                        Case::Advertised => ProjectionCase::AdvertisedMiddle,
                        _ => ProjectionCase::Baseline,
                    };
                    CoreDraft::new(prepared, context, projection_case).map(Some)
                }
            }
        }
    }

    /// Production uses no closing adapter. This one can affect only local tests.
    struct Trial<'a> {
        /// Selected consumer for this original prepared batch.
        publication_target: PublicationTarget,
        /// Scripted event after preparation.
        action: Closing,
        /// Original prepared collector, never a new acquisition.
        context: ManagedReceivingContext,
        /// Identity and live state of the original issuer.
        mapping: &'a Arc<FixtureMappingOwner>,
        /// Exact configured definition and half-open mapping lifetime.
        issue: FixtureMapping,
        /// The source owner remains here unless needed in the worker.
        authority: Option<SourcePolicyAuthority>,
        /// Independent power custody observer.
        power: &'a PowerTarget,
        /// Independent exclusive end of this mapping, fixed before the worker.
        mapping_end: Instant,
        /// Unchanged absolute job cutoff.
        cutoff: Instant,
    }

    impl Trial<'_> {
        /// Exercise the unlocked interval before taking the prepared decision.
        /// # Errors
        /// Preserve an unexpected control, policy, mapping or clock refusal.
        /// # Panics
        /// Require the scripted inputs and all live gates at observation.
        fn close(
            mut self,
            handoff: &Handoff,
            active: &ActivePower<'_>,
            facts: &Expected,
            published: &mut Option<PublishedSeries<Trace>>,
        ) -> Result<ClosingAttempt, Failure> {
            let occupied: bool = self.action == Closing::Occupied;
            assert_eq!(published.is_some(), occupied);
            let Some(prepared): Option<PreparedSeries<Trace>> = handoff.take()? else {
                return Ok(ClosingAttempt::Absent);
            };
            let mut core: Option<CoreDraft> =
                self.publication_target
                    .draft(&prepared, &self.context, facts.case)?;
            let pending: Option<CoreCommit<'_>> =
                core.as_mut().map(CoreDraft::prepare).transpose()?;
            match self.action {
                Closing::LateResume => {
                    assert!(
                        pending.is_some(),
                        "late Resume without a prepared Core append"
                    );
                    self.power.deliver(
                        crate::nts_ke_experiment::power_target::PowerEvent::AutomaticResume,
                    )?;
                }
                Closing::Undeclared => self.context = self.context.with_fixture_measurement(None),
                Closing::Restated | Closing::Narrowed | Closing::LessResidual => {
                    let declaration: ExperimentalProfile = match self.action {
                        Closing::Narrowed => Case::Narrow.profile()?,
                        Closing::LessResidual => ExperimentalProfile::new(
                            0,
                            u64::from(u32::MAX),
                            super::LOOPBACK_MEASUREMENT_ALLOWANCE_NS - 1,
                        )
                        .map_err(|_| Failure::Control)?,
                        _ => Case::Healthy.profile()?,
                    };
                    self.context = self.context.with_fixture_measurement(Some(declaration));
                }
                Closing::Withdraw | Closing::WithdrawChanged => {
                    assert_eq!(self.mapping.replace(None), Ok(()));
                }
                Closing::Reissue => assert_eq!(self.mapping.replace(Some(self.issue)), Ok(())),
                Closing::Foreign => {
                    let other: Arc<FixtureMappingOwner> =
                        Arc::new(FixtureMappingOwner::new(NonZeroU64::MIN, self.issue));
                    self.context = self.context.with_fixture_mapping(&other);
                }
                Closing::Stop => assert_eq!(facts.stop.request_stop()?, StopDisposition::Latched),
                Closing::Policy => {
                    let authority: &mut SourcePolicyAuthority =
                        self.authority.as_mut().ok_or(Failure::Control)?;
                    let target: SourcePolicyTarget = authority
                        .source_target(&facts.source)
                        .map_err(Failure::SourcePolicy)?;
                    authority
                        .reenable(&[target])
                        .map_err(Failure::SourcePolicy)?;
                }
                _ => {}
            }
            let replacement: Option<DeclaredQualityAssumptions> = match self.action {
                Closing::Restated => Some(loopback_quality_assumptions(131_072.0)?),
                Closing::RestatedZero => Some(QualityChange::NegativeZero.declaration()?),
                Closing::ChangedQuality(field) => Some(field.declaration()?),
                Closing::ChangedSign | Closing::WithdrawChanged => {
                    Some(QualityChange::Shifted.declaration()?)
                }
                _ => None,
            };
            if replacement.is_some() || self.action == Closing::LostQuality {
                self.context = self.context.with_fixture_quality(replacement);
            }
            let at: Instant = self.action.reading(facts, self.cutoff, self.mapping_end)?;
            let observe = || -> (Instant, f64) {
                facts.gates(self.power, self.mapping);
                handoff.samples.fetch_add(1, Ordering::Relaxed);
                let precision: f64 = if self.action == Closing::Precision {
                    WEIGHT_PRECISION.next_up()
                } else {
                    WEIGHT_PRECISION
                };
                (at, precision)
            };
            let result: Result<(), PublicationRefusal> = match pending {
                Some(append) => append.publish(
                    prepared,
                    &self.context,
                    active,
                    observe,
                    || facts.gates(self.power, self.mapping),
                    published,
                )?,
                None => prepared.publish(&self.context, active, observe, published),
            };
            if let Some(draft) = core.as_ref() {
                draft.inspect(
                    result,
                    published.as_ref(),
                    occupied,
                    facts.case.mapping_revision()?,
                )?;
            }
            Ok(ClosingAttempt::Taken(result))
        }
    }

    impl Handoff {
        /// Check proposal custody and the actual closing effects after retirement.
        /// # Errors
        /// Preserve a busy or poisoned pending slot.
        /// # Panics
        /// Reject a missing attempt, an extra sample or a changed destination.
        fn check_closing(
            &self,
            case: Case,
            attempt: &ClosingAttempt,
            populated: bool,
        ) -> Result<(), Failure> {
            let action: Closing = self.action;
            let crossed: bool = matches!(
                action,
                Closing::Crossed
                    | Closing::DuplicateFirst
                    | Closing::DuplicateMiddle
                    | Closing::DuplicateLast
            );
            let invalid_quality: bool = matches!(
                action,
                Closing::MixedQuality
                    | Closing::FirstQuality
                    | Closing::LastQuality
                    | Closing::SharedQuality
                    | Closing::MissingQuality
            );
            let prepared: bool = !crossed
                && !invalid_quality
                && matches!(
                    case,
                    Case::Healthy
                        | Case::Advertised
                        | Case::NewestAdvertised
                        | Case::AgeLimit
                        | Case::Repeated
                        | Case::Across
                );
            match attempt {
                ClosingAttempt::Absent => assert!(!prepared, "lost preparation"),
                ClosingAttempt::Taken(result) => {
                    assert!(prepared, "unexpected preparation {action:?}");
                    assert_eq!(
                        result,
                        &action.expected(),
                        "closing declaration or authority {action:?}"
                    );
                }
            }
            let sampled: bool = prepared
                && matches!(
                    action,
                    Closing::Equal
                        | Closing::Restated
                        | Closing::RestatedZero
                        | Closing::ReceiveLimit
                        | Closing::ReceiveLate
                        | Closing::AcceptanceLate
                        | Closing::JobLast
                        | Closing::JobEnd
                        | Closing::MappingLast
                        | Closing::MappingEnd
                        | Closing::Deadline
                        | Closing::Reversed
                        | Closing::Precision
                        | Closing::Occupied
                );
            assert_eq!(
                self.samples.load(Ordering::Relaxed),
                usize::from(sampled),
                "closing samples {action:?}"
            );
            assert_eq!(
                self.refused.get().copied(),
                if invalid_quality {
                    Some(PublicationRefusal::Quality)
                } else {
                    crossed.then_some(PublicationRefusal::Receiving(
                        ProtectedReceiptAdmission::ForeignReceipt,
                    ))
                },
                "preparation refusal"
            );
            assert_eq!(
                populated,
                (prepared && action.expected().is_ok()) || action == Closing::Occupied
            );
            assert!(self.take()?.is_none());
            Ok(())
        }
    }

    /// Independent observations available only after joining the worker.
    struct Expected {
        /// The preselected peer script, independent of the decoded header.
        case: Case,
        /// Original fixed quality input, independently bound before acquisition.
        assumptions: DeclaredQualityAssumptions,
        /// The latch and policy cell that must still be held on the final visit.
        stop: StopHandle,
        /// Second handle to the source installed before preparation.
        source: SourceHandle,
        /// Original policy endpoint.
        peer: SocketAddr,
        /// Retained before any individual processing, never used to issue a decision.
        receipts: Originals,
        /// Actual scripted individual endpoints, in receipt order.
        readings: [Instant; 3],
    }

    /// A refusal before calculation or the three separate conditional quality outcomes.
    type Joint = Result<[Option<QualityRefusal>; 3], ProtectedReceiptAdmission>;

    /// Independent witnesses, never inputs to commit or worker retirement.
    #[derive(Default)]
    struct Witness {
        /// Actual ledger on entry to the third adapter, not a final count on later work.
        before_third: OnceLock<Status>,
        /// Original reads for the middle exchange and any scripted terminal NAKs.
        captures: Arc<Mutex<Vec<SoftwareClock>>>,
        /// Only a joined restriction supplies a decision for transfer.
        denial: OnceLock<Instant>,
        /// Visits to the original receiving lease before any per-receipt gate.
        visits: AtomicUsize,
        /// Actual admissions to the mapping guard.
        probes: AtomicUsize,
        /// Established after physical retirement and before entering the actual take.
        expected: OnceLock<Expected>,
        /// At most one decision may reach the real guarded calculation.
        joint: OnceLock<Joint>,
        /// A two-row decision is never available to this series.
        pairs: AtomicUsize,
    }

    /// Script only establishment, packet delivery and selected fault timing.
    struct Transport {
        /// Controlled wall input for each of the three original exchanges.
        fixed_utc: [Option<SystemTime>; 3],
        /// Supply a controlled leading edge on the first send only.
        initial_send: Option<Instant>,
        /// Reach a fixed third send bracket after actual readiness.
        final_send: Option<Instant>,
        /// Select the later peer timestamps on all three sealed responses.
        later_peer: bool,
        /// Optional public wire records for the three original exchanges.
        replies: [Option<&'static [u8]>; 3],
        /// One fixed branch selected before submission.
        case: Case,
        /// Same source as the preparation, used for the policy floor.
        source: SourceHandle,
        /// Original owner for the administrative epoch change.
        authority: Option<SourcePolicyAuthority>,
        /// Exact endpoint charged for each send.
        peer: SocketAddr,
        /// No receipt or commit authority crosses this observation channel.
        witness: Arc<Witness>,
        /// The same clock capability observed under the real middle guard.
        cutoff_read: Option<ReadCount>,
    }

    impl Transport {
        /// Construct only on the original worker. Both receiving paths start
        /// without a cutoff observer and keep the same source and wall input.
        fn scripted(
            case: Case,
            source: SourceHandle,
            authority: Option<SourcePolicyAuthority>,
            peer: SocketAddr,
            witness: Arc<Witness>,
            fixed_utc: Option<SystemTime>,
        ) -> Self {
            Self {
                case,
                source,
                authority,
                peer,
                witness,
                fixed_utc: [fixed_utc; 3],
                initial_send: None,
                final_send: None,
                later_peer: false,
                replies: [None; 3],
                cutoff_read: None,
            }
        }

        /// Wait for the original policy debit outside transport. No driver wait
        /// is included in the expected three credits per successful request.
        /// # Errors
        /// Preserve snapshot, missing floor or unexpected wait horizon.
        fn wait_due(&self) -> Result<(), Failure> {
            let deadline: Instant = self
                .source
                .policy_snapshot(self.peer)
                .map_err(Failure::SourcePolicy)?
                .endpoint()
                .floor()
                .ok_or(Failure::Control)?;
            let wait: Duration = deadline.saturating_duration_since(Instant::now());
            if wait > Duration::from_millis(8) {
                return Err(Failure::Deadline);
            }
            std::thread::sleep(wait);
            Ok(())
        }
    }

    /// Match the public origin and UID in `WRONG_UID`. This fixture is the exact
    /// ordinary reply to the independently selected alternate request.
    /// # Errors
    /// Propagate an entropy failure before request construction.
    fn alternate_entropy(output: &mut [u8; 56]) -> Result<(), Failure> {
        entropy(output)?;
        output[8] ^= 1;
        output[40..].fill(0x77);
        Ok(())
    }

    /// Public correlation-only NTSN for the alternate request. Keep the literal
    /// header and extension framing, changing only the origin and UID payload.
    const ALTERNATE_NAK: [u8; 84] = {
        let mut packet: [u8; 84] = CORRELATED_NTSN;
        let (_, origin): (&mut [u8], &mut [u8]) = packet.split_at_mut(24);
        origin
            .split_at_mut(8)
            .0
            .copy_from_slice(fixtures::WRONG_UID.split_at(32).0.split_at(24).1);
        packet
            .split_at_mut(52)
            .1
            .copy_from_slice(fixtures::WRONG_UID.split_at(84).0.split_at(52).1);
        packet
    };

    /// Inclusive T3 in the original calendar hypothesis, in era-relative Q32.
    const FIRST_TRANSMIT: u64 = 0x3344_5566_7788_99aa;

    /// Public quality neighbor sealed independently with cryptography 41.0.7 AESSIV.
    /// Retain the successor reply's correlation, nonce, encrypted cookie and length.
    /// Its lower peer timestamps match both preceding observations; root delay = 8 s,
    /// root dispersion = 16 s, precision exponent = -19.
    const NEWEST_QUALITY_REPLY: &[u8] = &[
        0x24, 0x07, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0x25, 0x9f, 0xaa, 0x60, 0x24, 0xab, 0xb7, 0x95, 0xab, 0x9c, 0x6d, 0xff,
        0x44, 0xfd, 0x48, 0xff, 0xfa, 0xe3, 0x79, 0x73, 0x74, 0x43, 0x70, 0x92, 0xd4, 0x0e, 0x7a,
        0xb4, 0xd0, 0x3b, 0xa5, 0x7f,
    ];

    /// `WRONG_ORIGIN` under the same public fixture key, with only T2 cleared before sealing.
    const MISSING_FIRST: &[u8] = &[
        0x24, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66,
        0x77, 0x89, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16,
        0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c,
        0x1d, 0x1e, 0x1f, 0x8c, 0x7c, 0x9d, 0x87, 0x1a, 0x27, 0x0a, 0xa9, 0xd9, 0x91, 0x86, 0xc4,
        0x90, 0x80, 0xd6, 0x45, 0xad, 0x25, 0x56, 0xa6, 0xe7, 0xdf, 0xb1, 0x6e, 0x7f, 0x58, 0x38,
        0x5e, 0xc5, 0x7e, 0xb9, 0xaf,
    ];

    /// `WRONG_UID` under the same public fixture key, with only T2 cleared before sealing.
    const MISSING_MIDDLE: &[u8] = &[
        0x24, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66,
        0x77, 0x88, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x01, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16,
        0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c,
        0x1d, 0x1e, 0x1f, 0x28, 0x2e, 0x31, 0x4d, 0x3b, 0x10, 0x6d, 0x9a, 0x92, 0xdd, 0xbc, 0x16,
        0xac, 0x4b, 0xe3, 0x91, 0xff, 0x46, 0x79, 0xbe, 0xee, 0x9c, 0x03, 0x22, 0x5b, 0x95, 0xc8,
        0xa1, 0x59, 0x36, 0xee, 0x8e,
    ];

    // Public laboratory siblings of NEWEST_QUALITY_REPLY. Authenticated with
    // the same test key, nonce and cookie using cryptography 41.0.7 AESSIV.
    /// Terminal laboratory reply, T2 = 0x0000000000000000 and T3 = 0x33445566778899aa.
    const MISSING_RECEIVE: &[u8] = &[
        0x24, 0x07, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0x98, 0xd5, 0x36, 0xd7, 0xdf, 0x37, 0xa3, 0x46, 0x62, 0x15, 0x3f, 0xd2,
        0x2f, 0xf4, 0x1b, 0x5d, 0xd1, 0xe8, 0xfd, 0x59, 0xd3, 0x1f, 0xd9, 0x89, 0x1d, 0xb4, 0x4b,
        0xec, 0xde, 0x2d, 0x53, 0xe3,
    ];

    /// Terminal laboratory reply, T2 = 0x2233445566778899 and T3 = 0x0000000000000000.
    const MISSING_TRANSMIT: &[u8] = &[
        0x24, 0x07, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0x5e, 0x06, 0x25, 0x4e, 0x72, 0x42, 0xee, 0x39, 0x7e, 0x2d, 0x67, 0x80,
        0x2a, 0x90, 0x88, 0x79, 0x40, 0x84, 0x41, 0xb8, 0x48, 0x90, 0x78, 0xdd, 0x9b, 0xce, 0x62,
        0xa5, 0x7a, 0x99, 0x15, 0x3e,
    ];

    /// Terminal laboratory reply, T2 = 0x0000000000000000 and T3 = 0x33445566778899a9.
    const UNSUPPORTED_TRANSMIT: &[u8] = &[
        0x24, 0x07, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xa9, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0xa0, 0x07, 0x19, 0xba, 0x47, 0xe9, 0xac, 0x9e, 0x6b, 0x7a, 0x7f, 0x6a,
        0xb0, 0xb8, 0x6b, 0x53, 0x07, 0xfb, 0x62, 0x61, 0xee, 0x25, 0xf3, 0x6e, 0x08, 0x0b, 0x74,
        0x7b, 0xaa, 0x54, 0xf4, 0x9e,
    ];

    /// Terminal laboratory reply, T2 = 0x5566778899aabbcd and T3 = 0x0000000000000000.
    const UNSUPPORTED_RECEIVE: &[u8] = &[
        0x24, 0x07, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcd, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0x9c, 0x8f, 0xcc, 0x49, 0xe5, 0x80, 0x47, 0xe9, 0x66, 0x3f, 0x21, 0x21,
        0x31, 0x65, 0x4b, 0x32, 0x1c, 0xfb, 0x5d, 0xe2, 0x32, 0xe7, 0xeb, 0x17, 0x19, 0x35, 0x41,
        0x35, 0x83, 0xf0, 0x01, 0xe4,
    ];

    /// Terminal laboratory reply, T2 = 0x0000000000000000 and T3 = 0x0000000000000000.
    const MISSING_BOTH: &[u8] = &[
        0x24, 0x07, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0x98, 0x31, 0x2a, 0x2d, 0x54, 0x62, 0xa8, 0x9e, 0xe3, 0x4f, 0x95, 0x7a,
        0xc0, 0x09, 0x9f, 0xfb, 0x4c, 0xb2, 0x58, 0xaa, 0xe2, 0xf2, 0x30, 0x4a, 0xad, 0xeb, 0x53,
        0x1e, 0xcf, 0x3e, 0x0e, 0xe3,
    ];

    /// Terminal laboratory reply, T2 = 0x0000000000000000 and T3 = 0x33445566778899aa.
    const MISSING_WITH_WARNING: &[u8] = &[
        0x64, 0x07, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0x03, 0xa3, 0x9a, 0xd6, 0x6f, 0xeb, 0xc5, 0x83, 0xd7, 0x73, 0x66, 0x64,
        0x77, 0xc8, 0xec, 0x07, 0x08, 0xaf, 0x5d, 0xb8, 0xd2, 0x8b, 0xa4, 0x43, 0xf4, 0x66, 0xa2,
        0xda, 0xcf, 0xba, 0xc1, 0x84,
    ];

    /// Terminal laboratory reply, T2 = 0x0000000000000000 and T3 = 0x33445566778899aa.
    const MISSING_WITH_PRECISION: &[u8] = &[
        0x24, 0x07, 0x00, 0x1f, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0xcf, 0x2c, 0x23, 0x99, 0xb1, 0xe1, 0xc6, 0xf8, 0xba, 0x7a, 0x57, 0x85,
        0x00, 0x1b, 0x76, 0x39, 0xf3, 0xa3, 0xa2, 0x30, 0xd7, 0x25, 0xea, 0x23, 0x57, 0xbb, 0x4e,
        0x05, 0x0d, 0x09, 0x82, 0x80,
    ];

    /// Public AESSIV neighbor of `NEWEST_QUALITY_REPLY` (cryptography 41.0.7).
    /// Stratum 2, root delay 8 s and dispersion 17 s, same timestamps and cookie.
    const LOWER_STRATUM_REPLY: &[u8] = &[
        0x24, 0x02, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0xf9, 0xb5, 0xb9, 0x92, 0xfe, 0xe2, 0x82, 0x0c, 0x7b, 0xbf, 0xd1, 0x25,
        0x84, 0x79, 0x5d, 0x68, 0xde, 0xd3, 0xe4, 0x19, 0x92, 0xca, 0xd1, 0xcd, 0xe6, 0x9e, 0xd5,
        0x93, 0xd3, 0xb9, 0x1f, 0x65,
    ];

    /// Public AESSIV neighbor of `NEWEST_QUALITY_REPLY` (cryptography 41.0.7).
    /// Stratum 1, root delay 0 s and dispersion 0 s, same timestamps and cookie.
    const NONVOTING_REPLY: &[u8] = &[
        0x24, 0x01, 0x00, 0xed, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0xf0, 0x2d, 0x9f, 0xa9, 0xf7, 0xb3, 0xfc, 0x98, 0xcf, 0xa3, 0xe1, 0x28,
        0xea, 0x10, 0x84, 0x4f, 0x6a, 0xdb, 0x38, 0xfd, 0x32, 0x88, 0xe5, 0xed, 0xad, 0x59, 0xe1,
        0x36, 0x48, 0x2d, 0x6a, 0xce,
    ];

    /// Public `NEWEST_QUALITY_REPLY` with both server timestamps shifted by 4194304 Q32
    /// ticks. Independently sealed with cryptography 41.0.7 AESSIV.
    const FORWARD_PULSE: &[u8] = &[
        0x24, 0x07, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x22, 0x33, 0x44, 0x55, 0x66, 0xb7, 0x88, 0x99, 0x33, 0x44, 0x55, 0x66, 0x77,
        0xc8, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0x76, 0x02, 0x47, 0x9c, 0x42, 0x68, 0x1d, 0x05, 0x38, 0x29, 0x52, 0xc3,
        0xa7, 0xab, 0x15, 0x27, 0x31, 0xda, 0x6b, 0x26, 0x77, 0x2e, 0x5c, 0xb6, 0xbf, 0x50, 0xbf,
        0x5c, 0x52, 0x08, 0xc7, 0xe9,
    ];

    /// Public `LOWER_STRATUM_REPLY` with both server timestamps shifted by -2097152 Q32
    /// ticks. Independently sealed with cryptography 41.0.7 AESSIV.
    const BACKWARD_PULSE: &[u8] = &[
        0x24, 0x02, 0x00, 0xed, 0x00, 0x08, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
        0xee, 0xff, 0x22, 0x33, 0x44, 0x55, 0x66, 0x57, 0x88, 0x99, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x68, 0x99, 0xaa, 0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
        0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36,
        0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10,
        0x00, 0x20, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
        0x7d, 0x7e, 0x7f, 0xe5, 0xcb, 0xdd, 0x90, 0x53, 0xec, 0x16, 0xc4, 0x64, 0x1c, 0x96, 0x45,
        0xbb, 0x1d, 0x30, 0x82, 0xe9, 0x78, 0x7e, 0x55, 0x02, 0x2a, 0xf6, 0xa8, 0x0e, 0x21, 0x0b,
        0xa0, 0x32, 0x5b, 0x03, 0x29,
    ];

    impl Case {
        /// Reserve the sealed control's request coordinates for operation three.
        const fn alternate_middle(self) -> bool {
            matches!(
                self,
                Self::Repeated | Self::Across | Self::Denied | Self::NewestAdvertised
            )
        }

        /// Use the same synthetic era-zero wall date in every original capture of
        /// the constant-phase case (716,950,750 NTP seconds). Monotonic time and
        /// its bounds continue to come from the actual fixture backend.
        /// # Errors
        /// Refuse an unrepresentable fixture wall reading.
        fn fixed_utc(self) -> Result<Option<SystemTime>, Failure> {
            if self == Self::NewestAdvertised {
                Ok(Some(
                    UNIX_EPOCH
                        .checked_sub(Duration::from_secs(1_492_038_050))
                        .ok_or(Failure::Control)?,
                ))
            } else {
                Ok(None)
            }
        }

        /// The ordinary reply and DENY see the same two charged NAK reads.
        /// Across has already charged one NAK before the middle ordinary.
        fn terminal_script(self, peer: SocketAddr, witness: &Witness) -> Script {
            const FIRST: ReceiveStep = (&CORRELATED_NTSN, 30, 40);
            const SECOND: ReceiveStep = (&CORRELATED_NTSN, 41, 50);
            const REPLY: ReceiveStep = (fixtures::SUCCESSOR_OLD_S2C, 50, 51);
            const DENY: ReceiveStep = (&PROTECTED_DENY, 50, 51);
            let schedule: ReceiveSchedule = ReceiveSchedule {
                epoch: Arc::new(OnceLock::new()),
                steps: match self {
                    Self::Denied => &[FIRST, SECOND, DENY],
                    Self::Across => &[SECOND, REPLY],
                    _ => &[FIRST, SECOND, REPLY],
                },
            };
            let mut script: Script = Script::new(ScriptSend::Full, schedule.packets(peer));
            script.read_captures = Some(Arc::clone(&witness.captures));
            script.read_schedule = Some(schedule);
            script
        }
    }

    impl Producer for Transport {
        fn establish<'tx>(
            &mut self,
            config: &'tx Config,
            control: &'tx Control,
            provider: &'tx ProviderScope<'tx>,
        ) -> Result<AssociationOwner<'tx>, Failed> {
            if matches!(self.case, Case::Establish | Case::EmptyPair) {
                return Err(Failure::Endpoint.into());
            }
            let bracket: FullAuthenticationBracket = FullAuthenticationBracket::within(
                control.origin,
                control.origin,
                control.origin,
                control.handshake_deadline,
            )
            .ok_or(Failure::Control)?;
            let candidate: AssociationCandidate<'_> = AssociationCandidate::new(
                config,
                control,
                provider,
                self.peer,
                StrictProfile::component_with_authentication_bracket(bracket),
                managed_component_keys(),
                vec![
                    Zeroizing::new(vec![0x11; 16]),
                    Zeroizing::new(vec![0x22; 20]),
                ],
            );
            AssociationOwner::receive(config, control, provider, candidate).map_err(Failed::from)
        }

        fn exchange_initial<'tx>(
            &mut self,
            association: &mut AssociationOwner<'tx>,
            control: &'tx Control,
        ) -> Result<RetiredProtectedResponse<'tx>, Failure> {
            self.wait_due()?;
            assert_eq!(association.cookie_population()?, (2, 36));
            history_initial_with_wall(
                association,
                control,
                0,
                self.fixed_utc[0],
                self.initial_send,
                if self.later_peer {
                    fixtures::LATER_INITIAL
                } else {
                    self.replies[0].unwrap_or(fixtures::WRONG_ORIGIN)
                },
            )
            .map(RetiredProtectedResponse::Ordinary)
        }

        fn exchange_successor<'tx>(
            &mut self,
            association: &mut AssociationOwner<'tx>,
            control: &'tx Control,
        ) -> Option<Result<ObservedRetiredSuccessor<'tx>, SuccessorFailure>> {
            assert_eq!(self.wait_due(), Ok(()));
            let previous: usize = association.last_receipt()?.serial();
            if previous == 1 {
                assert_eq!(association.cookie_population(), Ok((2, 32)));
                return Some(exchange_successor_observing(
                    association,
                    control,
                    if self.case.alternate_middle() {
                        alternate_entropy
                    } else {
                        successor_entropy
                    },
                    |peer: SocketAddr| {
                        let mut reads: Vec<ScriptRead> = Vec::with_capacity(2);
                        if matches!(self.case, Case::Nak | Case::Read) {
                            reads.push(ScriptRead::Packet(&CORRELATED_NTSN, peer));
                        } else if self.case == Case::Across {
                            reads.push(ScriptRead::Packet(&ALTERNATE_NAK, peer));
                        }
                        let reply: &'static [u8] = if self.later_peer {
                            fixtures::LATER_MIDDLE
                        } else if self.case.alternate_middle() {
                            self.replies[1].unwrap_or(fixtures::WRONG_UID)
                        } else if self.case == Case::Advertised {
                            fixtures::LOOPBACK_SUCCESSOR_QUALITY_REPLY
                        } else {
                            fixtures::SUCCESSOR_OLD_S2C
                        };
                        reads.push(ScriptRead::Packet(reply, peer));
                        let mut script: Script = Script::new(ScriptSend::Full, reads);
                        script.read_captures = Some(Arc::clone(&self.witness.captures));
                        script.fixed_utc = self.fixed_utc[1];
                        Ok(backend(peer, script))
                    },
                ));
            }
            assert_eq!(previous, 2);
            assert_eq!(association.cookie_population(), Ok((2, 24)));
            assert!(self.witness.before_third.set(association.status()).is_ok());
            if self.case == Case::Unwind {
                std::panic::resume_unwind(Box::new(()));
            }
            if self.case == Case::Stop {
                let stop: StopHandle = StopHandle {
                    scope: Arc::clone(&control.stop_scope),
                };
                assert_eq!(stop.request_stop(), Ok(StopDisposition::Latched));
            }
            Some(exchange_successor_observing(
                association,
                control,
                if self.case.alternate_middle() {
                    successor_entropy
                } else {
                    alternate_entropy
                },
                |peer: SocketAddr| {
                    if self.case == Case::NewestAdvertised {
                        let mut script: Script = Script::new(
                            ScriptSend::Full,
                            vec![ScriptRead::Packet(
                                if self.later_peer {
                                    fixtures::SUCCESSOR_OLD_S2C
                                } else {
                                    self.replies[2].unwrap_or(NEWEST_QUALITY_REPLY)
                                },
                                peer,
                            )],
                        );
                        script.fixed_utc = self.fixed_utc[2];
                        if let Some(at) = self.final_send {
                            use crate::nts_ke_experiment::datagram::tests::ScriptReady;
                            let utc: SystemTime = self.fixed_utc[2].ok_or(Failure::Control)?;
                            script.ready.push_back(ScriptReady::After(at));
                            // Keep the archive and send observations on one
                            // ordered clock, independent of timer wake latency.
                            script.archive_read = Some(at);
                            script.send_before = Some(SoftwareClock {
                                mono: at,
                                utc,
                                mono_after: at,
                            });
                        }
                        return Ok(backend(peer, script));
                    }
                    if self.case.alternate_middle() {
                        return Ok(backend(
                            peer,
                            self.case.terminal_script(peer, &self.witness),
                        ));
                    }
                    let read: ScriptRead = if self.case == Case::Read {
                        ScriptRead::Failed(io::ErrorKind::UnexpectedEof)
                    } else {
                        ScriptRead::Packet(fixtures::WRONG_UID, peer)
                    };
                    Ok(backend(peer, Script::new(ScriptSend::Full, vec![read])))
                },
            ))
        }

        fn before_successor_commit(&mut self) -> Result<(), Failure> {
            if self.case == Case::Stale {
                let authority: &mut SourcePolicyAuthority =
                    self.authority.as_mut().ok_or(Failure::Control)?;
                let target: SourcePolicyTarget = authority
                    .source_target(&self.source)
                    .map_err(Failure::SourcePolicy)?;
                authority
                    .reenable(&[target])
                    .map_err(Failure::SourcePolicy)?;
            }
            Ok(())
        }

        fn middle_clock(&mut self, expiry: Instant) -> InstantRead {
            if self.case == Case::Expiry {
                let (clock, count): (InstantRead, ReadCount) = InstantRead::fixed(expiry);
                self.cutoff_read = Some(count);
                return clock;
            }
            InstantRead::hardware()
        }

        fn exchange<'tx>(
            &mut self,
            _owner: &mut AssociationOwner<'tx>,
            _control: &'tx Control,
        ) -> Result<ProtectedCompletion<'tx>, Failure> {
            Err(Failure::Control)
        }

        fn preview_entropy(&mut self, _output: &mut [u8; 48]) -> Result<(), Failure> {
            Err(Failure::Control)
        }

        fn jitter(&mut self, _upper: Duration) -> Result<Duration, Failure> {
            Err(Failure::Control)
        }
    }

    /// Use the actual generation ticket. Middle poison is introduced by the
    /// controller while the worker still owns retirement, never by a panic there.
    /// # Errors
    /// Preserve setup, submission, test gate or physical collection failure.
    /// # Panics
    /// Refuse a renewed slot take, missing expiry read or premature custody.
    fn collect_history(
        reservation: SubmissionReservation,
        slot: &'static WorkerSlot,
        admission: &'static ProcessAdmission,
        requests: ProtectedRequests,
        case: Case,
        build: impl FnOnce() -> Transport + Send + 'static,
    ) -> Result<ReceivingOutcome, Failure> {
        let mut hooks: Hooks = Hooks::none();
        let mut gate: Option<Gate> = None;
        match case {
            Case::Retirement => {
                hooks.before_retire = Some(Box::new(|| std::panic::resume_unwind(Box::new(()))));
            }
            Case::Poison => {
                let (hold, controller): (Box<dyn FnOnce() + Send>, Gate) = owner_gate();
                hooks.before_retire = Some(hold);
                gate = Some(controller);
            }
            _ => {}
        }
        let job: SubmittedJob = reservation
            .submit_selected_fixture(
                requests,
                admission,
                component_provider,
                move |config, provider, control, writer| {
                    // Construct the clock observer on its own worker. Only the
                    // original transport inputs cross the submission boundary.
                    let mut transport: Transport = build();
                    let result: Operation =
                        drive_successor_fixture(config, provider, control, &mut transport, writer);
                    if transport.case == Case::Expiry {
                        assert_eq!(
                            transport.cutoff_read.as_ref().map(ReadCount::reads),
                            Some(1)
                        );
                    }
                    result
                },
                hooks,
            )
            .map_err(|_| Failure::Control)?;
        let held: Result<(), Failure> = if let Some(controller) = gate {
            let observation: Result<(), Failure> =
                controller.wait(slot).and_then(|()| job.poison_middle());
            let early: Result<ReceivingOutcome, CollectError> = slot.take_for_receiving();
            let released: Result<(), Failure> = controller.release();
            assert!(matches!(early, Err(CollectError::NotReady)));
            observation.and(released)
        } else {
            Ok(())
        };
        let outcome: ReceivingOutcome = job.receive().map_err(|_| Failure::Control)?;
        held?;
        assert!(matches!(job.receive(), Err(CollectError::NotReady)));
        assert!(matches!(
            slot.take_for_receiving(),
            Err(CollectError::NotReady)
        ));
        Ok(outcome)
    }

    /// Expected work is derived from the fixed packet sizes and selected I/O,
    /// independently of the worker's status snapshots.
    type Counts = (usize, usize, usize);

    impl Case {
        /// Original driver balance and final ledger when a terminal result was recorded.
        fn work(self) -> (Counts, Option<Counts>) {
            match self {
                Self::Establish | Self::EmptyPair => ((0, 0, 64), None),
                Self::Expiry | Self::Stale | Self::Stop => ((2, 2, 58), Some((30, 30, 130_792))),
                Self::Unwind => ((2, 2, 58), None),
                Self::Read => ((3, 3, 54), Some((29, 29, 130_708))),
                Self::Nak => ((3, 3, 54), Some((29, 28, 130_568))),
                Self::Repeated | Self::Across => ((3, 3, 53), Some((29, 27, 130_484))),
                Self::Denied => ((3, 3, 53), Some((29, 27, 130_500))),
                Self::Outer
                | Self::Healthy
                | Self::Advertised
                | Self::NewestAdvertised
                | Self::AgeLimit
                | Self::PastLimit
                | Self::BeforeCommit
                | Self::MiddleReversal
                | Self::JobCutoff
                | Self::Unobserved
                | Self::Narrow
                | Self::Reversed
                | Self::Withdrawn
                | Self::Retirement
                | Self::Poison
                | Self::Pair => ((3, 3, 55), Some((29, 29, 130_652))),
            }
        }

        /// A worker may have committed genuine earlier receipts despite a later error.
        fn refusal(self) -> Option<Failure> {
            match self {
                Self::Establish | Self::EmptyPair => Some(Failure::Endpoint),
                Self::Expiry => Some(Failure::Deadline),
                Self::Stale => Some(Failure::SourcePolicy(SourcePolicyError::Stale)),
                Self::Stop => Some(Failure::Cancelled),
                Self::Read => Some(Failure::Datagram(DatagramError::Receive(
                    io::ErrorKind::UnexpectedEof,
                ))),
                _ => None,
            }
        }

        /// Only complete, unpoisoned and normally retired results may reach receiving.
        fn termination(self) -> Termination {
            match self {
                Self::Unwind | Self::Retirement => Termination::Panicked,
                Self::Poison => Termination::Contract(Failure::Control),
                _ => Termination::Returned,
            }
        }
    }

    /// Original joined allocations retained solely for independent identity comparisons.
    type Originals = [Option<Arc<ManagedProtectedHistory>>; 3];

    impl Witness {
        /// Expect an original mark from the actual adapter reads before inspecting
        /// either the worker terminal record or the receiving transfer.
        /// # Errors
        /// Refuse an unavailable observation log.
        /// # Panics
        /// Reject a missing, reordered or substituted NAK.
        fn assert_mark(&self, case: Case, mark: Option<Instant>) -> Result<(), Failure> {
            let reads: std::sync::MutexGuard<'_, Vec<SoftwareClock>> =
                self.captures.lock().map_err(|_| Failure::Control)?;
            match case {
                Case::Repeated | Case::Denied | Case::Across => {
                    assert_eq!(reads.len(), 4);
                    let first: usize = usize::from(case != Case::Across);
                    assert!(reads[first].monotonic() < reads[2].monotonic());
                    assert_eq!(mark, Some(reads[first].monotonic()));
                }
                Case::Nak | Case::Read => {
                    assert_eq!(reads.len(), 2);
                    assert_eq!(mark, Some(reads[0].monotonic()));
                }
                _ => assert!(mark.is_none()),
            }
            Ok(())
        }
    }

    /// Match the applied terminal record to the original middle allocation.
    /// # Errors
    /// Refuse a restriction on another branch or without a preceding receipt.
    /// # Panics
    /// Reject a different source, decision, ordinal or negotiated destination.
    fn denial(
        case: Case,
        applied: &AppliedProtectedControl,
        middle: Option<&Arc<ManagedProtectedHistory>>,
    ) -> Result<Instant, Failure> {
        if case != Case::Denied {
            return Err(Failure::Control);
        }
        let original: &ManagedProtectedHistory = middle.ok_or(Failure::Control)?;
        assert_eq!(applied.kind(), ProtectedControlKind::Deny);
        assert_eq!(applied.protection(), ControlProtection::Authenticated);
        assert_eq!(applied.serial(), 3, "terminal restriction ordinal");
        assert!(
            applied
                .configuration()
                .same_configuration(original.configuration())
        );
        assert_eq!(applied.remote(), original.history().endpoints().1);
        assert!(applied.decided_at() >= original.history().committed_at());
        Ok(applied.decided_at())
    }

    /// Check the actual record before normal or abnormal take, including the two
    /// unwind positions on opposite sides of final operation recording.
    /// # Errors
    /// Refuse an unexpected operation shape, unavailable observer or lost packet.
    /// # Panics
    /// Fail on incorrect custody, NAK provenance, ledger or driver debits.
    fn originals(
        case: Case,
        joined: &JoinedOutcome,
        witness: &Witness,
    ) -> Result<Originals, Failure> {
        let (driver, remaining): (Counts, Option<Counts>) = case.work();
        assert_eq!(joined.termination, case.termination());
        assert_eq!(joined.retired, case.termination() != Termination::Panicked);
        assert_eq!(joined.datagram_work_snapshot(), Some(driver));
        let before: Option<Counts> = witness
            .before_third
            .get()
            .map(|status: &Status| (status.attempts, status.frames, status.bytes));
        let expected: Option<Counts> = match case {
            Case::Establish | Case::EmptyPair | Case::Stale | Case::Expiry => None,
            Case::Nak | Case::Read | Case::Across => Some((30, 29, 130_708)),
            _ => Some((30, 30, 130_792)),
        };
        assert_eq!(before, expected);
        let mark: Option<Instant> = joined.first_nak_at();
        witness.assert_mark(case, mark)?;
        let last: Option<Arc<ManagedProtectedHistory>> = match &joined.operation {
            None if case == Case::Unwind => None,
            Some(Err(failure)) if matches!(case, Case::Establish | Case::EmptyPair) => {
                assert_eq!(*failure, Failed::from(Failure::Endpoint));
                None
            }
            Some(Ok(InvocationCompletion::ManagedSuccessor(terminal))) if remaining.is_some() => {
                assert_eq!(terminal.first_nak_at, mark, "original earliest NAK");
                assert_eq!(terminal.remaining_association_work, remaining);
                assert_eq!(
                    terminal.result.as_ref().err().copied(),
                    case.refusal().map(Failed::from)
                );
                match &terminal.result {
                    Ok(ManagedSuccessorEffect::Ordinary(history)) => Some(Arc::clone(history)),
                    Ok(ManagedSuccessorEffect::Restriction(applied)) => {
                        let at: Instant = denial(case, applied, joined.middle_receipt())?;
                        assert!(witness.denial.set(at).is_ok());
                        None
                    }
                    Err(_) => None,
                }
            }
            _ => return Err(Failure::Control),
        };
        let receipts: Originals = [
            joined.first_receipt().cloned(),
            joined.middle_receipt().cloned(),
            last,
        ];
        assert_eq!(
            receipts.each_ref().map(Option::is_some),
            [
                driver.0 > 0,
                expected.is_some(),
                case.refusal().is_none() && !matches!(case, Case::Unwind | Case::Denied)
            ]
        );
        Ok(receipts)
    }

    /// Compare FIFO cookie costs and original ordinal, allocation, authority and socket.
    /// The three requests carry seven cookie-shaped fields of 20, 24 and 16 bytes.
    /// # Panics
    /// Reject a post-exchange population, wrong packet extent, shifted history or renewed chart.
    fn assert_packets(receipts: &Originals, original: &SourceConfigurationSnapshot) {
        for (index, history) in receipts.iter().enumerate() {
            let Some(history) = history else { continue };
            let summary: &Summary = history.summary();
            assert_eq!(
                (summary.cookies, summary.cookie_bytes, summary.packet_bytes),
                [(2, 36, 264), (2, 32, 292), (2, 24, 236)][index]
            );
            assert!(summary.transmitted);
            assert_eq!(history.history().receipt().serial(), index + 1);
            assert!(history.configuration().same_configuration(original));
            for earlier in receipts[..index].iter().flatten() {
                assert!(!Arc::ptr_eq(earlier, history));
                assert!(earlier.history().same_ke_association(history.history()));
                assert!(Arc::ptr_eq(
                    earlier.history().run_context(),
                    history.history().run_context()
                ));
                assert!(!Arc::ptr_eq(
                    earlier.history().identity(),
                    history.history().identity()
                ));
                assert!(
                    earlier.history().committed_at() <= history.history().captures()[0].monotonic()
                );
            }
        }
    }

    /// Separate the fixture acceptance lifetime from the strict job expiry.
    const AGE: Duration = Duration::from_secs(1);

    /// Literal stratum, precision exponent, root delay and root dispersion in wire order.
    type Claims = (u8, i8, u32, u32);

    impl Case {
        /// Each independently sealed quality neighbor changes one selected header.
        const fn claims(self, index: usize) -> Claims {
            match (self, index) {
                (Self::Advertised, 1) => (7, -19, 0xcafe_4321, 0xa0b0_9080),
                (Self::NewestAdvertised, 2) => (7, -19, 0x0008_0000, 0x0010_0000),
                _ => (2, 0, 0, 0),
            }
        }

        /// Expected peer timestamps in original acquisition order, independent of decoding.
        const fn peer_timestamps(self, index: usize) -> [u64; 2] {
            let successor: usize = if self.alternate_middle() { 2 } else { 1 };
            if !matches!(self, Self::NewestAdvertised) && index == successor {
                [0x4455_6677_8899_aabb, 0x5566_7788_99aa_bbcc]
            } else {
                [0x2233_4455_6677_8899, 0x3344_5566_7788_99aa]
            }
        }

        /// Bind a non-default revision independently of the numerical labels.
        /// # Errors
        /// Refuse an invalid fixture revision.
        fn mapping_revision(self) -> Result<NonZeroU64, Failure> {
            let revision: u64 = if self == Self::NewestAdvertised { 7 } else { 1 };
            NonZeroU64::new(revision).ok_or(Failure::Control)
        }

        /// Choose the genuine pre-submission declaration. Only the two outside
        /// peer receive stamps fall below the narrow profile's lower boundary.
        /// # Errors
        /// Preserve a checked declaration or era bound refusal.
        fn profile(self) -> Result<ExperimentalProfile, Failure> {
            if self == Self::Narrow {
                ExperimentalProfile::new(
                    0x2233_4456,
                    u64::from(u32::MAX),
                    super::LOOPBACK_MEASUREMENT_ALLOWANCE_NS,
                )
                .map_err(|_| Failure::Control)
            } else {
                valid_loopback_measurement_profile()
            }
        }

        /// Script the joined observations independently of the mapping owner.
        /// # Errors
        /// Fail on an absent origin or unrepresentable boundary.
        /// # Panics
        /// Require exactly the intended contributor to cross the age limit.
        fn readings(self, receipts: &Originals, cutoff: Instant) -> Result<[Instant; 3], Failure> {
            let tick: Duration = Duration::from_nanos(1);
            let base: Instant = Instant::now();
            let middle: Instant = base
                .checked_add(Duration::from_nanos(3))
                .ok_or(Failure::Deadline)?;
            match self {
                Self::AgeLimit | Self::PastLimit => {
                    let [Some(first), Some(second), Some(last)] = receipts else {
                        return Err(Failure::Control);
                    };
                    let limit: Instant = first
                        .history()
                        .receipt()
                        .accepted_at()
                        .checked_add(AGE)
                        .ok_or(Failure::Deadline)?;
                    let closing: Instant = if self == Self::PastLimit {
                        limit.checked_add(tick).ok_or(Failure::Deadline)?
                    } else {
                        limit
                    };
                    assert!(middle < limit && closing < cutoff);
                    for later in [second, last] {
                        assert!(
                            closing
                                .checked_duration_since(later.history().receipt().accepted_at())
                                .is_some_and(|age: Duration| age < AGE)
                        );
                    }
                    Ok([base, middle, closing])
                }
                Self::BeforeCommit => {
                    let last: Instant = receipts[2]
                        .as_ref()
                        .ok_or(Failure::Control)?
                        .history()
                        .committed_at();
                    Ok([
                        last.checked_sub(tick).ok_or(Failure::Deadline)?,
                        last,
                        middle,
                    ])
                }
                Self::Reversed => Ok([
                    base,
                    middle,
                    middle.checked_sub(tick).ok_or(Failure::Deadline)?,
                ]),
                Self::MiddleReversal => Ok([middle, base, middle]),
                Self::JobCutoff => Ok([base, middle, cutoff]),
                Self::Outer => Ok([
                    base,
                    middle,
                    middle.checked_add(tick).ok_or(Failure::Deadline)?,
                ]),
                _ => Ok([base, middle, middle]),
            }
        }

        /// Check the actual observer. An earlier read or an individual decision
        /// may never substitute for a missing terminal observation.
        /// # Panics
        /// Fail if even one quality outcome or the reason for refusal changes.
        fn assert_joint(self, actual: Option<&Joint>) {
            let excluded: Option<QualityRefusal> = Some(QualityRefusal::Measurement(
                MeasurementRefusal::EraNoCandidate,
            ));
            let expected: Option<Joint> = match self {
                Self::Healthy
                | Self::Advertised
                | Self::NewestAdvertised
                | Self::AgeLimit
                | Self::Nak
                | Self::Pair
                | Self::Repeated
                | Self::Across => Some(Ok([None; 3])),
                Self::Narrow => Some(Ok([excluded, None, excluded])),
                Self::PastLimit => Some(Err(ProtectedReceiptAdmission::ReceiptAge)),
                Self::BeforeCommit => Some(Err(ProtectedReceiptAdmission::Deadline)),
                Self::Reversed
                | Self::Denied
                | Self::Outer
                | Self::MiddleReversal
                | Self::JobCutoff
                | Self::Unobserved
                | Self::Withdrawn
                | Self::Establish
                | Self::Expiry
                | Self::Stale
                | Self::Stop
                | Self::Read
                | Self::Unwind
                | Self::Retirement
                | Self::Poison
                | Self::EmptyPair => None,
            };
            assert_eq!(actual, expected.as_ref(), "joint decision for {self:?}");
        }
    }

    impl Witness {
        /// Compare the guarded joint observation before any held gate is dropped.
        /// # Errors
        /// Refuse absent expectations, failed comparisons and repeat deliveries.
        fn observe(
            &self,
            handoff: &Handoff,
            power: &PowerTarget,
            owner: &FixtureMappingOwner,
            result: Result<FixtureHistory<'_>, ProtectedReceiptAdmission>,
        ) -> Result<(), Failure> {
            let facts: &Expected = self.expected.get().ok_or(Failure::Control)?;
            facts.gates(power, owner);
            let decision: Joint = match result {
                Ok(history) => Ok(facts.compare(history, handoff)?),
                Err(refusal) => Err(refusal),
            };
            self.joint.set(decision).map_err(|_| Failure::Control)
        }

        /// Inspect all visit counts and outcomes after releasing the original binding.
        /// # Panics
        /// Refuse missing, duplicated or shortened observations.
        fn assert_visits(&self, case: Case, receipts: &Originals) {
            let expected: usize =
                if case.termination() == Termination::Returned && case != Case::Outer {
                    receipts.iter().flatten().count()
                } else {
                    0
                };
            assert_eq!(self.visits.load(Ordering::Acquire), expected);
            let probes: usize = if matches!(case, Case::Stop | Case::Stale | Case::Denied) {
                0
            } else {
                expected
            };
            assert_eq!(self.probes.load(Ordering::Acquire), probes);
            assert_eq!(self.pairs.load(Ordering::Acquire), 0);
            case.assert_joint(self.joint.get());
        }
    }

    impl Expected {
        /// Check all four live gates without acquiring them or changing the clock.
        /// # Panics
        /// Fail if the conditional comparison runs after any gate was released.
        fn gates(&self, target: &PowerTarget, owner: &FixtureMappingOwner) {
            assert!(target.receiving_gate_is_held());
            assert!(matches!(
                self.stop.scope.stopped.try_lock(),
                Err(std::sync::TryLockError::WouldBlock)
            ));
            assert!(matches!(
                self.source.policy_snapshot(self.peer),
                Err(SourcePolicyError::Contended)
            ));
            assert!(owner.gate_is_held());
        }

        /// Compare each conditional calculation with its pre-take origin and
        /// literal peer fields. The quality result cannot grant clock authority.
        /// # Errors
        /// Preserve an absent original, inconsistent capture order or invalid local date.
        /// # Panics
        /// Reject substitution of any processing age, packet, midpoint or quality term.
        fn compare(
            &self,
            history: FixtureHistory<'_>,
            handoff: &Handoff,
        ) -> Result<[Option<QualityRefusal>; 3], Failure> {
            let (closing, ages): (Instant, [Duration; 3]) = history.timing();
            assert_eq!(closing, self.readings[2]);
            let histories: [(&Arc<ManagedProtectedHistory>, Duration); 3] = history.originals();
            let shifted: DeclaredQualityAssumptions = QualityChange::Shifted.declaration()?;
            let mut rows: [Option<Row>; 3] = [None, None, None];
            let outcomes: [Option<QualityRefusal>; 3] = history.with_measurements(
                |receipts: &[ManagedProtectedReceipt; 3], measured: [MeasuredReceipt<'_>; 3]| {
                    let mut refusals: [Option<QualityRefusal>; 3] = [None; 3];
                    for (index, ((receipt, measurement), (member, delay))) in
                        receipts.iter().zip(measured).zip(histories).enumerate()
                    {
                        let original: &ManagedProtectedHistory =
                            self.receipts[index].as_deref().ok_or(Failure::Control)?;
                        assert!(std::ptr::eq(member.as_ref(), original));
                        assert!(std::ptr::eq(receipt.original_worker_history(), original));
                        assert!(std::ptr::eq(measurement.original(), receipt));
                        assert_eq!(
                            receipt.admission(),
                            ProtectedReceiptAdmission::FixtureHandoff
                        );
                        let timing: ReceiptTiming = original_receipt_timing(original)?;
                        timing.assert_projection(receipt);
                        assert_eq!(receipt.acceptance_to_join_delay(), Some(delay));
                        assert_eq!(
                            receipt.acceptance_to_join_delay(),
                            self.readings[index].checked_duration_since(timing.accepted_at)
                        );
                        assert_eq!(timing.accepted_at.checked_add(ages[index]), Some(closing));
                        let stamps: [u64; 2] = self.case.peer_timestamps(index);
                        if self.case == Case::NewestAdvertised {
                            for (_, wall, _) in timing.captures {
                                assert_eq!(
                                    numerics_tests::ntp_nanoseconds(wall)?,
                                    716_950_750_000_000_000
                                );
                            }
                        }
                        assert_peer_timestamps(receipt, stamps);
                        let claims: Claims = self.case.claims(index);
                        assert_peer_quality(receipt, claims);
                        let assumptions: &DeclaredQualityAssumptions = match handoff.action {
                            Closing::MixedQuality if index == 1 => &shifted,
                            Closing::FirstQuality if index == 0 => &shifted,
                            Closing::LastQuality if index == 2 => &shifted,
                            Closing::SharedQuality => &shifted,
                            _ => &self.assumptions,
                        };
                        match measurement.fixture_quality(assumptions) {
                            Ok(value) => {
                                assert_joined_quality(
                                    &value,
                                    receipt,
                                    assumptions,
                                    claims,
                                    stamps,
                                )?;
                                assert_terms(
                                    &value,
                                    &timing,
                                    stamps,
                                    ages[index],
                                    closing,
                                    claims,
                                )?;
                                let row: SeriesMeasurement =
                                    SeriesMeasurement::from_quality(&value)?;
                                rows[index] = Some((row, ()));
                            }
                            Err(reason) => refusals[index] = Some(reason),
                        }
                    }
                    Ok::<_, Failure>(refusals)
                },
            )?;
            if handoff.selected
                && let [Some(first), Some(second), Some(third)] = rows
            {
                handoff.stage(history, [first, second, third])?;
            }
            Ok(outcomes)
        }
    }

    /// Check the phase by integer arithmetic over independent wall nanoseconds.
    /// Both sealed quality neighbors' precision falls below the transmit allowance.
    /// # Errors
    /// Reject a failed local conversion or a missing original elapsed time.
    /// # Panics
    /// Fail on the wrong age origin, numerator, weight or dispersion.
    fn assert_terms(
        value: &ConditionalQuality<'_, ManagedProtectedReceipt>,
        timing: &ReceiptTiming,
        [t2, t3]: [u64; 2],
        elapsed: Duration,
        closing: Instant,
        claims: Claims,
    ) -> Result<(), Failure> {
        let t1: i128 = numerics_tests::ntp_nanoseconds(timing.captures[0].1)?;
        let t4: i128 = numerics_tests::ntp_nanoseconds(timing.captures[2].1)?;
        let expected: i128 = (i128::from(t2) + i128::from(t3)) * 1_000_000_000 - ((t1 + t4) << 32);
        assert!(
            value.nominal_phase().numerator() == expected,
            "wrong nominal phase"
        );
        let age: Duration = closing
            .checked_duration_since(timing.captures[2].2)
            .ok_or(Failure::Deadline)?;
        assert_eq!(value.acquisition_age().checked_add(elapsed), Some(age));
        let (precision, floor): (f64, f64) = match claims {
            (2, 0, 0, 0) => (1_025.0 / 1_024.0, 1_025.0 / 1_024.0),
            (7, -19, 0xcafe_4321, 0xa0b0_9080) | (7, -19, 0x0008_0000, 0x0010_0000) => {
                (513.0 / 524_288.0, 1.0 / 256.0)
            }
            _ => return Err(Failure::Control),
        };
        assert_eq!(
            value.frequency_half_width().to_bits(),
            (1.0_f64 / 64.0).to_bits()
        );
        let dispersion: f64 = floor + value.local_interval().seconds().abs() / 64.0;
        assert_eq!(
            value.combined_precision_seconds().to_bits(),
            precision.to_bits()
        );
        assert_eq!(
            value.peer_dispersion_seconds().to_bits(),
            dispersion.to_bits()
        );
        let distance: f64 = value.raw_round_trip().seconds().abs() / 2.0 + dispersion;
        assert_eq!(value.peer_distance_seconds().to_bits(), distance.to_bits());
        if claims.2 == 0 && claims.3 == 0 {
            assert_eq!(value.root_distance_seconds().to_bits(), distance.to_bits());
        } else {
            assert!(
                value.root_distance_seconds() > distance,
                "missing advertised distance"
            );
        }
        Ok(())
    }

    /// Issue the same numerical bounds for initial, replaced and foreign evidence.
    fn evidence(
        case: Case,
        definition: &SourceConfigurationSnapshot,
        start: Instant,
        cutoff: Instant,
    ) -> FixtureMapping {
        FixtureMapping::new(
            definition.clone(),
            start..cutoff,
            Duration::ZERO,
            Duration::ZERO,
            if matches!(
                case,
                Case::Healthy
                    | Case::Advertised
                    | Case::NewestAdvertised
                    | Case::AgeLimit
                    | Case::PastLimit
                    | Case::Repeated
                    | Case::Across
                    | Case::Denied
            ) {
                AGE
            } else {
                super::WAIT
            },
        )
    }

    /// Issue the controlled revision before reservation. Exercise reissue of
    /// identical evidence at member three and reject any two-row probe.
    /// # Errors
    /// Refuse an invalid fixture revision before issuing evidence.
    /// # Panics
    /// Reject missing power serialization, revision exhaustion or unbounded visits.
    fn mapping_owner(
        case: Case,
        definition: SourceConfigurationSnapshot,
        start: Instant,
        cutoff: Instant,
        witness: &Arc<Witness>,
        power: &Arc<PowerTarget>,
        handoff: Arc<Handoff>,
    ) -> Result<Arc<FixtureMappingOwner>, Failure> {
        let issue = move || evidence(case, &definition, start, cutoff);
        let visits: Arc<Witness> = Arc::clone(witness);
        let probes: Arc<Witness> = Arc::clone(witness);
        let joint: Arc<Witness> = Arc::clone(witness);
        let joint_target: Arc<PowerTarget> = Arc::clone(power);
        let pairs: Arc<Witness> = Arc::clone(witness);
        let target: Arc<PowerTarget> = Arc::clone(power);
        Ok(Arc::new(
            FixtureMappingOwner::new(case.mapping_revision()?, issue())
                .with_before_receipt(move |owner: &FixtureMappingOwner| {
                    assert_eq!(target.receiving_gate_is_held(), case != Case::Unobserved);
                    let previous: usize = visits.visits.fetch_add(1, Ordering::AcqRel);
                    assert!(previous < 3);
                    if previous == 2 && case == Case::Withdrawn {
                        assert_eq!(owner.replace(None), Ok(()));
                        assert_eq!(owner.replace(Some(issue())), Ok(()));
                    }
                })
                .with_receiving_probe(move || {
                    probes.probes.fetch_add(1, Ordering::AcqRel);
                })
                .with_history_probe(
                    move |owner: &FixtureMappingOwner,
                          result: Result<FixtureHistory<'_>, ProtectedReceiptAdmission>| {
                        assert_eq!(joint.observe(&handoff, &joint_target, owner, result), Ok(()));
                    },
                )
                .with_pair_probe(move |_| {
                    pairs.pairs.fetch_add(1, Ordering::AcqRel);
                }),
        ))
    }

    /// Verify the one-shot guarded transfer against facts retained before consumption.
    /// # Errors
    /// Refuse a projection that changes the operation shape or loses an original.
    /// # Panics
    /// Reject a lost or refreshed processing read, missing debit or changed allocation.
    fn check_transfer(
        case: Case,
        observed: ObservedInvocation,
        receipts: &Originals,
        readings: [Instant; 3],
        mark: Option<Instant>,
        denied_at: Option<Instant>,
    ) -> Result<(), Failure> {
        if matches!(case, Case::Pair | Case::EmptyPair) {
            let refusal: SourceProtectedProbeFailure =
                ManagedProtectedReport::from_observed(Ok(observed))
                    .err()
                    .ok_or(Failure::Control)?;
            assert_eq!(refusal.labels(), ("currentness", "control"));
            return Ok(());
        }
        if case.termination() != Termination::Returned {
            let Err(RunFailed::Abnormal(abnormal)) = observed.result else {
                return Err(Failure::Control);
            };
            assert_eq!(abnormal.termination, case.termination());
            assert_eq!(abnormal.datagram_work_snapshot(), Some(case.work().0));
            assert_eq!(abnormal.operation.is_some(), case != Case::Unwind);
            for (saved, retained) in receipts
                .iter()
                .zip([abnormal.first_receipt(), abnormal.middle_receipt()])
            {
                assert!(Arc::ptr_eq(
                    saved.as_ref().ok_or(Failure::Control)?,
                    retained.ok_or(Failure::Control)?
                ));
            }
            return Ok(());
        }
        let Ok(ReceivedInvocation::ManagedSuccessor(received)) = observed.result else {
            return Err(Failure::Control);
        };
        assert!(
            received.native_capture_span().is_none(),
            "history cannot expose a pair span"
        );
        let greatest: Option<Instant> = received.greatest_receiving_read();
        let ([first, middle], terminal, work): (
            [Option<ReceivedOrdinaryReceipt>; 2],
            ManagedSuccessorTerminal<ReceivedOrdinaryReceipt>,
            JoinedDatagramWork,
        ) = received.into_parts();
        assert!(work.is_history());
        assert_eq!(work.into_parts().1, case.work().0);
        assert_eq!(terminal.first_nak_at, mark);
        assert_eq!(terminal.remaining_association_work, case.work().1);
        assert_eq!(
            terminal.result.as_ref().err().copied(),
            case.refusal().map(Failed::from)
        );
        let last: Option<ReceivedOrdinaryReceipt> = match terminal.result {
            Ok(ManagedSuccessorEffect::Ordinary(receipt)) => Some(receipt),
            Ok(ManagedSuccessorEffect::Restriction(applied)) => {
                assert_eq!(
                    Some(denial(case, &applied, receipts[1].as_ref())?),
                    denied_at
                );
                None
            }
            Err(_) => None,
        };
        check_members(case, receipts, [first, middle, last], readings, greatest)
    }

    /// Compare each projection with its original allocation and script. In the
    /// span control, establish the two actual operands of the omitted pair.
    /// # Errors
    /// Preserve absence of a required projection or an invalid age.
    /// # Panics
    /// Reject swapped receipts, shifted reads or non-composing outer extents.
    fn check_members(
        case: Case,
        receipts: &Originals,
        members: [Option<ReceivedOrdinaryReceipt>; 3],
        readings: [Instant; 3],
        greatest: Option<Instant>,
    ) -> Result<(), Failure> {
        if case == Case::Outer {
            let captures: [Option<crate::clock_capture::NativeCaptureExtent>; 3] =
                members.each_ref().map(|member| {
                    member
                        .as_ref()
                        .and_then(ReceivedOrdinaryReceipt::native_capture)
                });
            let [Some(first), None, Some(last)] = captures else {
                return Err(Failure::Control);
            };
            assert_eq!(first.check_successor(last), Ok(()));
        }
        let mut latest: Option<Instant> = None;
        for (index, (original, transferred)) in receipts.iter().zip(members).enumerate() {
            assert_eq!(original.is_some(), transferred.is_some());
            let Some(original) = original else { continue };
            let facts: OrdinaryReportFacts =
                transferred.ok_or(Failure::Control)?.into_report_facts();
            assert!(Arc::ptr_eq(original, &facts.history));
            let expected: ProtectedReceiptAdmission = match (case, index) {
                (Case::Withdrawn, 2) => ProtectedReceiptAdmission::MappingWithdrawn,
                (Case::Reversed | Case::JobCutoff, 2) | (Case::MiddleReversal, 1) => {
                    ProtectedReceiptAdmission::Deadline
                }
                (Case::Stop, _) => ProtectedReceiptAdmission::ControlUnavailable,
                (Case::Denied, _) => {
                    ProtectedReceiptAdmission::SourcePolicy(SourcePolicyError::Disabled)
                }
                (Case::Outer, 1) => ProtectedReceiptAdmission::ForeignReceipt,
                (Case::Outer, _) => ProtectedReceiptAdmission::SourceScaleUnknown,
                (Case::Stale, _) => {
                    ProtectedReceiptAdmission::SourcePolicy(SourcePolicyError::Stale)
                }
                _ => ProtectedReceiptAdmission::FixtureHandoff,
            };
            assert_eq!(facts.admission, expected, "{case:?} member {index}");
            // Expiry observes the cutoff but supplies no individual delay. A
            // reversed sample cannot lower an earlier observation.
            if matches!(
                expected,
                ProtectedReceiptAdmission::FixtureHandoff
                    | ProtectedReceiptAdmission::Deadline
                    | ProtectedReceiptAdmission::ForeignReceipt
                    | ProtectedReceiptAdmission::SourceScaleUnknown
            ) {
                latest = latest.max(Some(readings[index]));
            }
            let elapsed: Option<Duration> =
                if expected == ProtectedReceiptAdmission::FixtureHandoff || case == Case::Outer {
                    Some(
                        readings[index]
                            .checked_duration_since(original.history().receipt().accepted_at())
                            .ok_or(Failure::Deadline)?,
                    )
                } else {
                    None
                };
            assert_eq!(facts.acceptance_to_join, elapsed);
        }
        assert_eq!(greatest, latest);
        Ok(())
    }

    /// Model the same touching wall boundary as the positive pair. Leave the
    /// middle receipt unbound. Other cases keep their original fixture mapping.
    /// # Errors
    /// Refuse a missing original before constructing a span control.
    fn bind_outer(
        case: Case,
        context: ManagedReceivingContext,
        receipts: &Originals,
    ) -> Result<ManagedReceivingContext, Failure> {
        /// FILETIME fixture origin in 100 ns units.
        const BASE: u64 = 134_413_641_600_000_000;
        if case != Case::Outer {
            return Ok(context);
        }
        let [Some(first), Some(_), Some(last)] = receipts else {
            return Err(Failure::Control);
        };
        Ok(context.with_fixture_native_captures(
            &[Arc::clone(first), Arc::clone(last)],
            [
                FixtureNativeCapture {
                    qpc: 10,
                    filetime: [BASE, BASE + 1, BASE + 2],
                },
                FixtureNativeCapture {
                    qpc: 11,
                    filetime: [BASE + 2, BASE + 3, BASE + 4],
                },
            ],
            None,
        ))
    }

    /// Compare three debits on the selected source and shared endpoint. Only
    /// terminal DENY adds one restriction revision to each affected record.
    /// # Errors
    /// Preserve missing policy authority or snapshot refusal.
    /// # Panics
    /// Reject a missing effect or a restriction applied to the alias source.
    fn check_policy(
        case: Case,
        retained: Option<&SourcePolicyAuthority>,
        probe_source: &SourceHandle,
        peer: SocketAddr,
    ) -> Result<(), Failure> {
        if case.alternate_middle() {
            let alias: SourceHandle = retained
                .ok_or(Failure::Control)?
                .source(1)
                .map_err(Failure::SourcePolicy)?;
            let denied: bool = case == Case::Denied;
            assert_loopback_policy(
                probe_source,
                &alias,
                peer,
                denied,
                if denied { [5, 7] } else { [4, 6] },
            )?;
        }
        Ok(())
    }

    /// Use one prepared receiver, actual worker and power interval. Keep the
    /// original cutoffs and independent observations for inspecting the destination.
    /// # Errors
    /// Preserve any unexpected authority, timing, worker or collector refusal.
    /// # Panics
    /// Reject any missed visit, shortened pair, premature retirement or power leak.
    fn run_into(
        case: Case,
        action: Closing,
        publication_target: PublicationTarget,
        slot: &'static WorkerSlot,
        admission: &'static ProcessAdmission,
        published: &mut Option<PublishedSeries<Trace>>,
    ) -> Result<(Instant, Instant, Arc<Witness>), Failure> {
        let earlier: Instant = Instant::now()
            .checked_sub(Duration::from_millis(20))
            .ok_or(Failure::Deadline)?;
        let (mut config, source, authority): (Config, SourceHandle, SourcePolicyAuthority) =
            managed_attempt_config(earlier, Duration::from_millis(4), Duration::from_millis(8))?;
        let original: SourceConfigurationSnapshot = source
            .configuration_snapshot()
            .map_err(Failure::SourcePolicy)?
            .ok_or(Failure::Control)?;
        config.fixture_measurement = Some(case.profile()?);
        let assumptions: DeclaredQualityAssumptions = action.initial_quality()?;
        let probe_source: SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
        let witness: Arc<Witness> = Arc::new(Witness::default());
        let lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
        let peer: SocketAddr = SocketAddr::new(config.peer.ip(), 123);
        let power: Arc<PowerTarget> = Arc::new(PowerTarget::new());
        let owner: ManagedWorker = ManagedWorker::new(slot);
        let start: Instant = Instant::now();
        let (cutoff, mapping_end): (Instant, Instant) = action.ends(start)?;
        let handoff: Arc<Handoff> = Arc::new(Handoff::new(case, action));
        let mapping: Arc<FixtureMappingOwner> = mapping_owner(
            case,
            original.clone(),
            start,
            mapping_end,
            &witness,
            &power,
            Arc::clone(&handoff),
        )?;
        let ManagedObservedJob {
            reservation,
            active,
            stop,
            receiving,
        }: ManagedObservedJob<'_> =
            prepare_managed_observed(config, Some(cutoff), &owner, &power, None)
                .map_err(|_| Failure::Control)?;
        let context: ManagedReceivingContext = if case == Case::Outer {
            receiving
        } else {
            receiving.with_fixture_mapping(&mapping)
        };
        let context: ManagedReceivingContext = context
            .with_fixture_quality((action != Closing::MissingQuality).then_some(assumptions));
        let worker_witness: Arc<Witness> = Arc::clone(&witness);
        let (in_worker, retained): (Option<SourcePolicyAuthority>, Option<SourcePolicyAuthority>) =
            if case == Case::Stale {
                (Some(authority), None)
            } else {
                (None, Some(authority))
            };
        let fixed_utc: Option<SystemTime> = case.fixed_utc()?;
        let outcome: ReceivingOutcome = collect_history(
            reservation,
            slot,
            admission,
            ProtectedRequests::History,
            case,
            move || Transport::scripted(case, source, in_worker, peer, worker_witness, fixed_utc),
        )?;
        assert_eq!(lifetime.strong_count(), 0);
        assert_eq!(
            slot.sealed_count(),
            Ok(usize::from(case.termination() == Termination::Panicked))
        );
        let joined: &JoinedOutcome = outcome.original_joined();
        let mark: Option<Instant> = joined.first_nak_at();
        let receipts: Originals = originals(case, joined, &witness)?;
        assert_packets(&receipts, &original);
        let context: ManagedReceivingContext = bind_outer(case, context, &receipts)?;
        check_policy(case, retained.as_ref(), &probe_source, peer)?;
        assert_eq!(witness.visits.load(Ordering::Acquire), 0);
        let readings: [Instant; 3] = case.readings(&receipts, cutoff)?;
        assert!(
            witness
                .expected
                .set(Expected {
                    case,
                    assumptions,
                    source: probe_source,
                    peer,
                    stop: stop.clone(),
                    readings,
                    receipts: receipts.clone(),
                })
                .is_ok()
        );

        let trial: Trial<'_> = Trial {
            publication_target,
            action,
            context: context.with_history_reads(readings),
            mapping: &mapping,
            issue: evidence(case, &original, start, mapping_end),
            mapping_end,
            authority: retained,
            power: &power,
            cutoff,
        };
        trial.finish(published, outcome, active, &handoff, &witness, mark)?;
        Ok((cutoff, mapping_end, witness))
    }

    impl Trial<'_> {
        /// Use the original prepared collector for both decisions and finish
        /// retirement even if taking the numerical calculation reports an error.
        /// # Errors
        /// Return a missing fixture, failed power action or comparison.
        /// # Panics
        /// Refuse any change to the original reports, work, or publication.
        fn finish(
            self,
            published: &mut Option<PublishedSeries<Trace>>,
            outcome: ReceivingOutcome,
            active: ActivePower<'_>,
            handoff: &Handoff,
            witness: &Witness,
            mark: Option<Instant>,
        ) -> Result<(), Failure> {
            let facts: &Expected = witness.expected.get().ok_or(Failure::Control)?;
            let case: Case = facts.case;
            let action: Closing = self.action;
            let power: &PowerTarget = self.power;
            let context: &ManagedReceivingContext = &self.context;
            let take: ManagedReceiving<'_> = if case == Case::Unobserved {
                ManagedReceiving::Controlled(context)
            } else {
                ManagedReceiving::Observed {
                    context,
                    power: &active,
                }
            };
            if action == Closing::Resume {
                power.schedule_receiving_resume()?;
            }
            let result: Result<ReceivedInvocation, RunFailed> = receive_joined(
                outcome,
                context.fixture_measurement(),
                Some(take),
                #[cfg(windows)]
                || None,
            );

            let publication: Result<ClosingAttempt, Failure> =
                self.close(handoff, &active, facts, published);
            let observed: ObservedInvocation =
                finish_observing(result, &facts.stop, Some(active), || Ok(()));
            assert_eq!(
                observed.cleanup.managed_observation,
                Some(if matches!(action, Closing::Resume | Closing::LateResume) {
                    ManagedPowerObservation::Invalidated
                } else {
                    ManagedPowerObservation::NoEventObserved
                })
            );
            assert!(
                !observed.cleanup.stop_failed && observed.cleanup.unregistration_error.is_none()
            );
            assert!(power.prepare().is_ok());
            witness.assert_visits(case, &facts.receipts);
            check_transfer(
                case,
                observed,
                &facts.receipts,
                facts.readings,
                mark,
                witness.denial.get().copied(),
            )?;
            handoff.check_closing(case, &publication?, published.is_some())
        }
    }

    /// Exercise one empty destination and check every successfully published row.
    /// # Errors
    /// Preserve any trial failure, missing witness or original-coordinate refusal.
    fn run(
        case: Case,
        action: Closing,
        publication_target: PublicationTarget,
        slot: &'static WorkerSlot,
        admission: &'static ProcessAdmission,
    ) -> Result<(), Failure> {
        let mut published: Option<PublishedSeries<Trace>> = None;
        let (cutoff, mapping_end, witness): (Instant, Instant, Arc<Witness>) = run_into(
            case,
            action,
            publication_target,
            slot,
            admission,
            &mut published,
        )?;
        if let Some(batch) = published {
            let facts: &Expected = witness.expected.get().ok_or(Failure::Control)?;
            inspect_published(batch, facts, action, case, cutoff, mapping_end)?;
        }
        Ok(())
    }

    /// Publish once, then make a different eligible worker target that occupied slot.
    /// Both workers must retire and relinquish their own authorities normally.
    /// # Errors
    /// Preserve trial failures or a missing publication, witness or original history.
    /// # Panics
    /// Refuse any replacement, partial update or renewal of the first publication.
    pub(super) fn occupied() -> Result<(), Failure> {
        /// Each worker has its own submission slot.
        static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
        /// No process claim transfers from the first worker to the second.
        static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
        occupied_target(PublicationTarget::Fixture, &SLOTS, &ADMISSIONS)
    }

    /// Use separate resource owners for the Core destination's occupied control.
    /// # Errors
    /// Preserve either worker's original trial failure.
    pub(super) fn core_occupied() -> Result<(), Failure> {
        static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
        static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
        occupied_target(PublicationTarget::Core, &SLOTS, &ADMISSIONS)
    }

    /// Require the selected consumer to preserve the other worker's publication.
    /// # Errors
    /// Preserve either worker's original trial failure or missing publication.
    /// # Panics
    /// Refuse replacement, partial update or renewal of the first publication.
    fn occupied_target(
        publication_target: PublicationTarget,
        slots: &'static [WorkerSlot; 2],
        admissions: &'static [ProcessAdmission; 2],
    ) -> Result<(), Failure> {
        let mut published: Option<PublishedSeries<Trace>> = None;
        let (cutoff, mapping_end, first): (Instant, Instant, Arc<Witness>) = run_into(
            Case::Healthy,
            Closing::Equal,
            publication_target,
            &slots[0],
            &admissions[0],
            &mut published,
        )?;
        let before: &PublishedSeries<Trace> = published.as_ref().ok_or(Failure::Control)?;
        let at: Instant = before.at;
        let remaining: [Duration; 3] = before.remaining;
        let saved: [SavedMeasurement; 3] = before.rows.each_ref().map(|(row, ..): &Row| {
            (
                row.exchange().clone(),
                row.phase(),
                row.distance().to_bits(),
                row.root_terms().map(f64::to_bits),
                row.root_distance().to_bits(),
            )
        });

        let (_, _, second): (Instant, Instant, Arc<Witness>) = run_into(
            Case::Healthy,
            Closing::Occupied,
            publication_target,
            &slots[1],
            &admissions[1],
            &mut published,
        )?;
        let challenger: &Expected = second.expected.get().ok_or(Failure::Control)?;
        let retained: PublishedSeries<Trace> = published.ok_or(Failure::Control)?;
        assert!(retained.at == at, "occupied publication time changed");
        assert!(
            retained.remaining == remaining,
            "occupied contributor limits changed"
        );
        for (((identity, phase, peer, terms, root), (row, ..)), other) in saved
            .into_iter()
            .zip(&retained.rows)
            .zip(&challenger.receipts)
        {
            let other: &Arc<ManagedProtectedHistory> = other.as_ref().ok_or(Failure::Control)?;
            assert!(!identity.ptr_eq(&Arc::downgrade(other)), "reused exchange");
            assert!(
                row.exchange().ptr_eq(&identity),
                "occupied exchange changed"
            );
            assert!(row.phase() == phase, "occupied phase changed");
            assert!(
                row.distance().to_bits() == peer,
                "occupied distance changed"
            );
            assert!(
                row.root_terms().map(f64::to_bits) == terms,
                "occupied root terms changed"
            );
            assert!(
                row.root_distance().to_bits() == root,
                "occupied root changed"
            );
        }
        let facts: &Expected = first.expected.get().ok_or(Failure::Control)?;
        inspect_published(
            retained,
            facts,
            Closing::Equal,
            Case::Healthy,
            cutoff,
            mapping_end,
        )
    }

    /// Check placement against the original pre-take observations. Recover
    /// the instants by addition, independently of the producer's subtraction.
    /// # Panics
    /// Fail without revealing the original coordinates or reference.
    fn assert_placement(row: &SeriesMeasurement, timing: &ReceiptTiming, index: usize) {
        let origin: Instant = timing.run_context.origin;
        let readings: [(u64, Instant); 3] = [
            (row.send_ns(), timing.captures[0].0),
            (row.read_ns(), timing.captures[2].0),
            (row.received_ns(), timing.captures[2].2),
        ];
        assert!(row.serial() == index + 1, "published serial changed");
        for (ns, expected) in readings {
            assert!(
                origin.checked_add(Duration::from_nanos(ns)) == Some(expected),
                "published capture changed"
            );
        }
        let reference: crate::ExperimentalReferenceNs = row.reference();
        let ticks: u128 = u128::from(reference.whole_nanoseconds()) * 2
            + u128::from(reference.has_half_nanosecond());
        assert!(
            ticks == timing.reference_half_ns,
            "published reference changed"
        );
    }

    /// Compare the one taken batch with the retained pre-take receipt coordinates.
    /// # Errors
    /// Reject missing histories or unrepresentable reference arithmetic.
    /// # Panics
    /// Fail on a changed weight, phase, closing observation or contributor cutoff.
    fn inspect_published(
        batch: PublishedSeries<Trace>,
        facts: &Expected,
        action: Closing,
        case: Case,
        cutoff: Instant,
        mapping_end: Instant,
    ) -> Result<(), Failure> {
        let PublishedSeries {
            rows,
            at,
            remaining,
        }: PublishedSeries<Trace> = batch;
        assert_eq!(at, action.reading(facts, cutoff, mapping_end)?);
        if matches!(action, Closing::JobLast | Closing::MappingLast) {
            assert_eq!(remaining, [Duration::ZERO; 3]);
        } else if matches!(
            case,
            Case::Healthy
                | Case::Advertised
                | Case::NewestAdvertised
                | Case::Repeated
                | Case::Across
        ) && matches!(
            action,
            Closing::Equal | Closing::Restated | Closing::RestatedZero
        ) {
            assert!(remaining[0] > Duration::ZERO);
        } else {
            assert_eq!(remaining[0], Duration::ZERO);
            assert!(remaining[1] > Duration::ZERO && remaining[2] > Duration::ZERO);
        }
        for (index, ((row, ..), original)) in rows.iter().zip(&facts.receipts).enumerate() {
            let original: &Arc<ManagedProtectedHistory> =
                original.as_ref().ok_or(Failure::Control)?;
            assert!(
                row.exchange().ptr_eq(&Arc::downgrade(original)),
                "published exchange changed"
            );
            let timing: ReceiptTiming = original_receipt_timing(original)?;
            assert_placement(row, &timing, index);
            assert!(
                row.matches_quality(&facts.assumptions),
                "published quality inputs changed"
            );
            let t1: i128 = numerics_tests::ntp_nanoseconds(timing.captures[0].1)?;
            let t4: i128 = numerics_tests::ntp_nanoseconds(timing.captures[2].1)?;
            let [receive, transmit]: [u64; 2] = case.peer_timestamps(index);
            let stamps: i128 = i128::from(receive) + i128::from(transmit);
            assert!(
                row.phase() == stamps * 1_000_000_000 - ((t1 + t4) << 32),
                "published phase changed"
            );
            let local_ns: i128 = t4.checked_sub(t1).ok_or(Failure::Control)?;
            let (peer, terms, root): (f64, [f64; 2], f64) =
                expected_distances(local_ns, case.claims(index))?;
            assert!(
                row.distance().to_bits() == peer.to_bits(),
                "published distance changed"
            );
            assert!(
                row.root_terms().map(f64::to_bits) == terms.map(f64::to_bits),
                "published root terms changed"
            );
            assert!(
                row.root_distance().to_bits() == root.to_bits(),
                "published root changed"
            );
            if matches!(
                (case, index),
                (Case::Advertised, 1) | (Case::NewestAdvertised, 2)
            ) {
                assert!(
                    row.root_distance() > row.distance(),
                    "published distances collapsed"
                );
            }
            // Compare independent absolute endpoints, not the duration calculation.
            let receive: Instant = timing.captures[2]
                .2
                .checked_add(if case == Case::AgeLimit {
                    super::WAIT
                } else {
                    AGE
                })
                .ok_or(Failure::Deadline)?;
            let acceptance: Instant = timing
                .accepted_at
                .checked_add(AGE)
                .ok_or(Failure::Deadline)?;
            let last: Instant = cutoff
                .min(mapping_end)
                .checked_sub(Duration::from_nanos(1))
                .ok_or(Failure::Deadline)?;
            assert_eq!(
                at.checked_add(remaining[index]),
                Some(receive.min(acceptance).min(last)),
                "changed contributor cutoff"
            );
        }
        Ok(())
    }

    /// Reconstruct peer and root from the original wall difference and literal wire claims.
    /// Both peer pairs span `0x1111_1111_1111_1111` Q32 ticks. Round the raw
    /// difference once. The isolated Python comparison also checks the conversion.
    /// # Errors
    /// Preserve an invalid rational or unrepresentable clock difference.
    fn expected_distances(
        local_ns: i128,
        (_, exponent, delay_bits, dispersion_bits): Claims,
    ) -> Result<(f64, [f64; 2], f64), Failure> {
        use time_domain::{RationalSign, RoundedRationalSeconds};

        let seconds = |value: i128, scale: u64| -> Result<f64, Failure> {
            let denominator: NonZeroU64 = NonZeroU64::new(scale).ok_or(Failure::Control)?;
            RoundedRationalSeconds::new(RationalSign::Positive, value.unsigned_abs(), denominator)
                .map(RoundedRationalSeconds::seconds)
                .map_err(|_| Failure::Control)
        };
        let raw: i128 = local_ns
            .checked_mul(1_i128 << 32)
            .and_then(|ticks: i128| ticks.checked_sub(0x1111_1111_1111_1111 * 1_000_000_000))
            .ok_or(Failure::Control)?;
        let precision: f64 = 1.0 / 1_024.0 + 2.0_f64.powi(i32::from(exponent));
        let dispersion: f64 = precision.max(1.0 / 256.0) + seconds(local_ns, 1_000_000_000)? / 64.0;
        let delay: f64 = seconds(raw, 4_294_967_296_000_000_000)?.max(precision);
        // The unsigned Q16 contributions enter their respective totals before halving delay.
        let root_delay: f64 = delay + f64::from(delay_bits) / 65_536.0;
        let root_dispersion: f64 = dispersion + f64::from(dispersion_bits) / 65_536.0;
        Ok((
            delay / 2.0 + dispersion,
            [root_delay, root_dispersion],
            root_delay / 2.0 + root_dispersion,
        ))
    }

    /// Original independently selected closing controls, shared across consumers.
    pub(super) const RECEIPT_AGE_ACTIONS: [Closing; 9] = [
        Closing::ReceiveLimit,
        Closing::ReceiveLate,
        Closing::AcceptanceLate,
        Closing::Reversed,
        Closing::Deadline,
        Closing::JobLast,
        Closing::JobEnd,
        Closing::MappingLast,
        Closing::MappingEnd,
    ];

    /// Original independently selected closing controls, shared across consumers.
    pub(super) const PREPARED_AUTHORITY_ACTIONS: [Closing; 28] = [
        Closing::Crossed,
        Closing::DuplicateFirst,
        Closing::DuplicateMiddle,
        Closing::DuplicateLast,
        Closing::Restated,
        Closing::Narrowed,
        Closing::Undeclared,
        Closing::LessResidual,
        Closing::RestatedZero,
        Closing::ChangedSign,
        Closing::ChangedQuality(QualityChange::Lower),
        Closing::ChangedQuality(QualityChange::Upper),
        Closing::ChangedQuality(QualityChange::Quantum),
        Closing::ChangedQuality(QualityChange::Transmit),
        Closing::ChangedQuality(QualityChange::Receive),
        Closing::ChangedQuality(QualityChange::Advertised),
        Closing::ChangedQuality(QualityChange::Delay),
        Closing::ChangedQuality(QualityChange::Processing),
        Closing::ChangedQuality(QualityChange::Shifted),
        Closing::LostQuality,
        Closing::WithdrawChanged,
        Closing::Withdraw,
        Closing::Reissue,
        Closing::Foreign,
        Closing::Resume,
        Closing::Stop,
        Closing::Policy,
        Closing::Precision,
    ];

    /// Run one distinct worker per intervening change.
    /// # Errors
    /// Stop on the first unexpected control, policy or acquisition result.
    pub(super) fn closing<const N: usize>(
        actions: [Closing; N],
        slots: &'static [WorkerSlot; N],
        admissions: &'static [ProcessAdmission; N],
    ) -> Result<(), Failure> {
        closing_target(PublicationTarget::Fixture, actions, slots, admissions)
    }

    /// Exercise the same original late changes at the real Core commit consumer.
    /// # Errors
    /// Preserve the first unexpected control, policy or numerical result.
    pub(super) fn core_closing<const N: usize>(
        actions: [Closing; N],
        slots: &'static [WorkerSlot; N],
        admissions: &'static [ProcessAdmission; N],
    ) -> Result<(), Failure> {
        closing_target(PublicationTarget::Core, actions, slots, admissions)
    }

    /// Select the original independent age case and one worker per action.
    /// # Errors
    /// Stop on the first unexpected trial result.
    fn closing_target<const N: usize>(
        publication_target: PublicationTarget,
        actions: [Closing; N],
        slots: &'static [WorkerSlot; N],
        admissions: &'static [ProcessAdmission; N],
    ) -> Result<(), Failure> {
        for ((action, slot), admission) in actions.into_iter().zip(slots).zip(admissions) {
            let case: Case = match (publication_target, action) {
                (_, Closing::AcceptanceLate) => Case::AgeLimit,
                (PublicationTarget::Core, Closing::ReceiveLimit) => Case::Advertised,
                _ => Case::Healthy,
            };
            run(case, action, publication_target, slot, admission)?;
        }
        Ok(())
    }

    /// Consume each independently selected case once with its own static resources.
    /// # Errors
    /// Return the first unexpected refusal without retrying a spent reservation.
    pub(super) fn exercise<const N: usize>(
        cases: [Case; N],
        slots: &'static [WorkerSlot; N],
        admissions: &'static [ProcessAdmission; N],
    ) -> Result<(), Failure> {
        exercise_target(PublicationTarget::Fixture, cases, slots, admissions)
    }

    /// Exercise unchanged receipt cases with the actual Core consumer.
    /// # Errors
    /// Preserve the first unexpected controlled acquisition or Core result.
    pub(super) fn core_exercise<const N: usize>(
        cases: [Case; N],
        slots: &'static [WorkerSlot; N],
        admissions: &'static [ProcessAdmission; N],
    ) -> Result<(), Failure> {
        exercise_target(PublicationTarget::Core, cases, slots, admissions)
    }

    /// Use each selected consumer once per original case and process claim.
    /// # Errors
    /// Preserve failures without reusing a spent reservation.
    fn exercise_target<const N: usize>(
        publication_target: PublicationTarget,
        cases: [Case; N],
        slots: &'static [WorkerSlot; N],
        admissions: &'static [ProcessAdmission; N],
    ) -> Result<(), Failure> {
        for ((case, slot), admission) in cases.into_iter().zip(slots).zip(admissions) {
            run(case, Closing::Equal, publication_target, slot, admission)?;
        }
        Ok(())
    }

    /// Select one original acquisition and at most one fault on a retained slot.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum SeriesTrial {
        Aligned,
        Dissent,
        Healthy,
        Unmapped,
        Partial,
        BeforeCommit,
        MiddleReversed,
        Foreign,
        Stop,
        Resume,
        Restrict,
        ReceiveExpired,
        MiddleOutside,
        ReversedSpan,
        Withdraw,
        Expired,
        Equal,
    }

    /// Select the original response script and the controlled era-one wall reading.
    /// # Errors
    /// Refuse an unrepresentable date before submitting a worker.
    fn series_vector(trial: SeriesTrial) -> Result<(Case, Option<SystemTime>), Failure> {
        let case: Case = match trial {
            SeriesTrial::Partial => Case::Read,
            SeriesTrial::Equal | SeriesTrial::Aligned | SeriesTrial::Dissent => {
                Case::NewestAdvertised
            }
            _ => Case::Advertised,
        };
        // Repeat the constant-phase vector in era one, inside the catalogue
        // mapping's calendar. Keep original monotonic reads and packet bytes.
        let fixed_utc: Option<SystemTime> = case
            .fixed_utc()?
            .map(|wall: SystemTime| {
                wall.checked_add(Duration::from_secs(1_u64 << 32))
                    .ok_or(Failure::Deadline)
            })
            .transpose()?;
        Ok((case, fixed_utc))
    }

    /// Expected committed epoch established independently of Core readback.
    struct ExpectedEpoch {
        originals: Originals,
        close: Instant,
        invocation: u64,
        case: Case,
    }

    /// Compare every stored observation and expiry against the original signed
    /// replies, even after a later worker has been refused.
    /// # Errors
    /// Preserve missing rows, fit, contributors or unrepresentable time.
    /// # Panics
    /// Refuse a changed epoch without displaying the local clock.
    fn check_epoch(
        epoch: &ExpectedEpoch,
        origin: Instant,
        core: &time_core::FixtureConditionedSource,
    ) -> Result<(), Failure> {
        use time_core::{ExactObservationRow, FixtureContributor, FixtureProjectionTerms};
        use time_domain::MonotonicNs;
        let rows: &[ExactObservationRow] = core.history().original_rows();
        let (at, stamps, terms): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
            core.committed_timing().ok_or(Failure::Control)?;
        assert_eq!(rows.len(), 3);
        assert_eq!(stamps.len(), 3);
        assert!(core.history().report().is_some());
        assert_eq!(
            origin.checked_add(Duration::from_nanos(at.nanoseconds())),
            Some(epoch.close)
        );
        assert_eq!(
            core.history().context().association_generation().get(),
            epoch.invocation
        );
        assert_eq!(core.history().context().mapping_generation().get(), 23);
        assert_eq!(
            terms.half_delay_seconds().to_bits(),
            stamps[2].half_delay_seconds().to_bits()
        );
        assert_eq!(
            terms.skew_seconds_per_second().to_bits(),
            (1.0_f64 / 1_048_576.0).to_bits()
        );
        assert_eq!(
            core.history().current_precision_seconds().map(f64::to_bits),
            Some((1.0_f64 / 256.0).to_bits())
        );
        assert_eq!(core.history().decision_rows().len(), 3);
        let wall_ns = |wall: SystemTime| -> Result<i128, Failure> {
            if epoch.case != Case::NewestAdvertised {
                return numerics_tests::ntp_nanoseconds(wall);
            }
            // The synthetic wall reading belongs to NTP era one. Check the
            // absolute date independently of the worker's era shift.
            let unix: Duration = wall
                .duration_since(UNIX_EPOCH)
                .map_err(|_| Failure::Control)?;
            if unix != Duration::from_secs(2_802_929_246) {
                return Err(Failure::Control);
            }
            Ok(5_011_918_046 * 1_000_000_000_i128)
        };
        for (index, receipt) in epoch.originals.iter().enumerate() {
            let packet: &ManagedProtectedHistory = receipt.as_deref().ok_or(Failure::Control)?;
            let [send, _, receive]: [SoftwareClock; 3] = packet.history().captures();
            let [t2, t3]: [u64; 2] = epoch.case.peer_timestamps(index);
            let t1: i128 = wall_ns(send.utc())?;
            let t4: i128 = wall_ns(receive.utc())?;
            let wall: i128 = t1 + t4;
            let phase: i128 = 1_000_000_000 * ((2_i128 << 64) + i128::from(t2) + i128::from(t3))
                - (1_i128 << 32) * wall;
            let midpoint: u128 = send
                .monotonic()
                .checked_duration_since(origin)
                .ok_or(Failure::Deadline)?
                .as_nanos()
                + receive
                    .monotonic()
                    .checked_duration_since(origin)
                    .ok_or(Failure::Deadline)?
                    .as_nanos();
            let row: &ExactObservationRow = &rows[index];
            let stamp: &FixtureContributor = &stamps[index];
            // Distinguish root from peer distance in warm-up and at the anchor.
            let claims: Claims = match (epoch.case, index) {
                (Case::Advertised, 1) => (7, -19, 0xcafe_4321, 0xa0b0_9080),
                (Case::NewestAdvertised, 2) => (7, -19, 0x0008_0000, 0x0010_0000),
                _ => (2, 0, 0, 0),
            };
            let (peer, [delay, dispersion], _): (f64, [f64; 2], f64) =
                expected_distances(t4.checked_sub(t1).ok_or(Failure::Control)?, claims)?;
            assert_eq!(row.peer_distance_seconds().to_bits(), peer.to_bits());
            assert_eq!(
                stamp.half_delay_seconds().to_bits(),
                (delay / 2.0).to_bits()
            );
            if index == 2 {
                assert_eq!(terms.dispersion_seconds().to_bits(), dispersion.to_bits());
            }
            assert_eq!(row.observation_key().get(), [1, 2, 3][index]);
            assert_eq!(row.observation_key(), stamp.key());
            assert_eq!(row.context(), core.history().context());
            assert!(
                row.corrected_phase_numerator() == phase
                    && u128::from(row.reference_whole_ns()) * 2 + u128::from(row.reference_half())
                        == midpoint
            );
            assert_eq!(
                origin.checked_add(Duration::from_nanos(stamp.received_at().nanoseconds())),
                Some(packet.history().received_at())
            );
            assert_eq!(
                origin.checked_add(Duration::from_nanos(stamp.valid_through().nanoseconds())),
                packet.history().receipt().accepted_at().checked_add(AGE)
            );
        }
        if epoch.case == Case::NewestAdvertised {
            assert_eq!(at, stamps[0].valid_through());
            check_latest(core, &rows[2], at)?;
        }
        Ok(())
    }

    /// Project the actual stored association at its oldest inclusive cutoff.
    /// The range is historical and grants no clock authority.
    /// # Errors
    /// Fail on a missing projection or unrepresentable observation.
    /// # Panics
    /// Refuse substituted terms, incorrect enclosure or freshened contributors.
    fn check_latest(
        core: &time_core::FixtureConditionedSource,
        newest: &time_core::ExactObservationRow,
        at: time_domain::MonotonicNs,
    ) -> Result<(), Failure> {
        use time_core::{FixtureConditionedError, FixtureConditionedView};
        use time_domain::{MonotonicDurationNs, MonotonicNs};

        let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| Failure::Deadline)?;
        let before: MonotonicNs =
            MonotonicNs::new(at.nanoseconds().checked_sub(1).ok_or(Failure::Deadline)?);
        assert_eq!(
            core.project_latest(newest, before, horizon).err(),
            Some(FixtureConditionedError::Chronology)
        );
        let view: FixtureConditionedView<'_> = core
            .project_latest(newest, at, horizon)
            .map_err(|_| Failure::Control)?;
        assert_eq!(view.contributors().len(), 3);
        assert_eq!(view.admitted_at(), at);
        assert_eq!(
            view.fit().newest_row().context().mapping_generation().get(),
            23
        );
        crate::nts_ke_experiment::receiving::check_newest_projection(&view, newest, at, 1_048_576);
        let after: MonotonicNs =
            MonotonicNs::new(at.nanoseconds().checked_add(1).ok_or(Failure::Deadline)?);
        assert!(
            view.contributors()[1..]
                .iter()
                .all(|stamp: &time_core::FixtureContributor| stamp.valid_through() > after)
        );
        assert_eq!(
            core.project_latest(newest, after, horizon).err(),
            Some(FixtureConditionedError::Expired)
        );
        Ok(())
    }

    /// Issue one source-specific lease for the original single job or catalogue.
    /// # Errors
    /// Preserve invalid bounds and unavailable mapping custody.
    fn series_lease(
        mapping: HistoryMapping,
        revision: u64,
        before_close: impl Fn(&HistoryMappingOwner) + Send + Sync + 'static,
    ) -> Result<HistoryMappingLease, Failure> {
        let revision: NonZeroU64 = NonZeroU64::new(revision).ok_or(Failure::Control)?;
        let owner: Arc<HistoryMappingOwner> =
            Arc::new(HistoryMappingOwner::new(revision, mapping).with_before_publish(before_close));
        owner.lease().ok_or(Failure::Control)
    }

    /// Construct the same original declaration for first issue or identical reissue.
    /// # Errors
    /// Preserve invalid capture, age or calendar bounds.
    fn series_evidence(
        trial: SeriesTrial,
        original: &SourceConfigurationSnapshot,
        clock: &Arc<HistoryClock>,
        interval: std::ops::Range<Instant>,
        claim_start: u64,
    ) -> Result<HistoryMapping, Failure> {
        let end: u64 = if trial == SeriesTrial::MiddleOutside {
            0x3344_5566_7788_99aa
        } else {
            0x5566_7788_99aa_bbcc
        };
        let receive_limit: Duration = if trial == SeriesTrial::ReceiveExpired {
            AGE
        } else {
            super::WAIT
        };
        let accept_limit: Duration = if trial == SeriesTrial::ReceiveExpired {
            super::WAIT
        } else {
            AGE
        };
        super::persistent_source::mapping_for_claims(
            MappingBounds::new(
                original.clone(),
                interval,
                Duration::ZERO,
                Duration::from_nanos(1),
                accept_limit,
            ),
            Arc::clone(clock),
            false,
            receive_limit,
            [claim_start, end],
        )
    }

    /// Bind the original mapping before worker submission. A foreign closing
    /// supplier has the same labels and declarations but independent custody.
    /// # Errors
    /// Refuse invalid declarations and unavailable original or substitute leases.
    fn series_mapping(
        trial: SeriesTrial,
        mut receiving: ManagedReceivingContext,
        original: &SourceConfigurationSnapshot,
        clock: &Arc<HistoryClock>,
        interval: std::ops::Range<Instant>,
        before_close: impl Fn(&HistoryMappingOwner) + Send + Sync + 'static,
    ) -> Result<ManagedReceivingContext, Failure> {
        if trial == SeriesTrial::Unmapped {
            return Ok(receiving);
        }
        receiving = receiving.with_history_mapping(series_lease(
            series_evidence(trial, original, clock, interval.clone(), FIRST_TRANSMIT)?,
            23,
            before_close,
        )?);
        if trial == SeriesTrial::Foreign {
            receiving = receiving.with_history_closing_mapping(series_lease(
                series_evidence(trial, original, clock, interval, FIRST_TRANSMIT)?,
                23,
                |_: &HistoryMappingOwner| {},
            )?);
        }
        Ok(receiving)
    }

    /// Attach the laboratory clock observations to the three original allocations.
    fn series_captures(
        receiving: ManagedReceivingContext,
        originals: [&Arc<ManagedProtectedHistory>; 3],
        reversed: bool,
    ) -> ManagedReceivingContext {
        receiving.with_fixture_native_captures(
            &originals.map(Arc::clone),
            [
                FixtureNativeCapture {
                    qpc: 10,
                    filetime: [100, 101, 102],
                },
                FixtureNativeCapture {
                    qpc: if reversed { 9 } else { 11 },
                    filetime: [102, 103, 104],
                },
                FixtureNativeCapture {
                    qpc: 12,
                    filetime: [104, 105, 106],
                },
            ],
            None,
        )
    }

    /// Drive joined observations and publication on the original receipt allocations.
    /// # Errors
    /// Refuse a missing original or unrepresentable boundary.
    /// # Panics
    /// Reject a trial which misses the intended age or partial-acquisition boundary.
    fn series_reads(
        trial: SeriesTrial,
        mut receiving: ManagedReceivingContext,
        receipts: &Originals,
        cutoff: Instant,
    ) -> Result<(ManagedReceivingContext, Instant), Failure> {
        let [Some(first), Some(middle), last] = receipts else {
            return Err(Failure::Control);
        };
        let now: Instant = Instant::now();
        let tick: Duration = Duration::from_nanos(1);
        let limit: Instant = first
            .history()
            .receipt()
            .accepted_at()
            .checked_add(AGE)
            .ok_or(Failure::Deadline)?;
        let close: Instant = match trial {
            SeriesTrial::Expired => limit.checked_add(tick).ok_or(Failure::Deadline)?,
            SeriesTrial::ReceiveExpired => first
                .history()
                .received_at()
                .checked_add(AGE)
                .and_then(|at: Instant| at.checked_add(tick))
                .ok_or(Failure::Deadline)?,
            SeriesTrial::Equal => limit,
            _ => now,
        };
        let middle_start: Instant = if trial == SeriesTrial::ReceiveExpired {
            middle.history().received_at()
        } else {
            middle.history().receipt().accepted_at()
        };
        assert!(
            now <= close
                && close < cutoff
                && close < middle_start.checked_add(AGE).ok_or(Failure::Deadline)?
        );
        let mut reads: [Instant; 3] = [now; 3];
        if let Some(last) = last {
            if trial == SeriesTrial::BeforeCommit {
                reads[0] = last
                    .history()
                    .committed_at()
                    .checked_sub(tick)
                    .ok_or(Failure::Deadline)?;
            }
            if trial == SeriesTrial::MiddleReversed {
                reads[1] = now.checked_sub(tick).ok_or(Failure::Deadline)?;
            }
            receiving = series_captures(
                receiving,
                [first, middle, last],
                trial == SeriesTrial::ReversedSpan,
            );
        } else {
            assert_eq!(trial, SeriesTrial::Partial);
            receiving = receiving.with_fixture_native_captures(
                &[Arc::clone(first), Arc::clone(middle)],
                [
                    FixtureNativeCapture {
                        qpc: 10,
                        filetime: [100, 101, 102],
                    },
                    FixtureNativeCapture {
                        qpc: 11,
                        filetime: [102, 103, 104],
                    },
                ],
                None,
            );
        }
        let receiving: ManagedReceivingContext = receiving
            .with_history_reads(reads)
            .with_history_publication_reads([now, close]);
        Ok((receiving, close))
    }

    /// Compare all individual admissions, work accounting and closure visits.
    /// # Errors
    /// Fail on a missing worker or original result.
    /// # Panics
    /// Refuse a changed admission, spent budget or unexpected preparation.
    fn check_series_outcome(
        trial: SeriesTrial,
        case: Case,
        observed: ObservedInvocation,
        attempt: &crate::nts_ke_experiment::SourceAttempt<'_>,
        receipts: &Originals,
        visits: usize,
    ) -> Result<(), Failure> {
        let report: ManagedProtectedSeriesReport =
            ManagedProtectedSeriesReport::from_joined_for_test(observed, attempt)
                .map_err(|_| Failure::Control)?;
        assert_eq!(report.driver_work(), case.work().0);
        assert_eq!(report.remaining_association_work(), case.work().1);
        let a: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
        let b: &ManagedProtectedReceipt = report.middle().ok_or(Failure::Control)?;
        for (returned, original) in [a, b].into_iter().zip(receipts) {
            assert!(std::ptr::eq(
                returned.original_worker_history(),
                original.as_deref().ok_or(Failure::Control)?
            ));
        }
        let expected: ProtectedReceiptAdmission = match trial {
            SeriesTrial::Healthy
            | SeriesTrial::Equal
            | SeriesTrial::Aligned
            | SeriesTrial::Dissent => ProtectedReceiptAdmission::HistoryCommitted,
            SeriesTrial::MiddleOutside => ProtectedReceiptAdmission::HistoryCalendar,
            SeriesTrial::BeforeCommit | SeriesTrial::ReversedSpan => {
                ProtectedReceiptAdmission::Deadline
            }
            SeriesTrial::Withdraw => ProtectedReceiptAdmission::MappingWithdrawn,
            SeriesTrial::Expired | SeriesTrial::ReceiveExpired => {
                ProtectedReceiptAdmission::ReceiptAge
            }
            SeriesTrial::Stop => ProtectedReceiptAdmission::ControlUnavailable,
            SeriesTrial::Resume => ProtectedReceiptAdmission::PowerInvalidated,
            SeriesTrial::Restrict => {
                ProtectedReceiptAdmission::SourcePolicy(SourcePolicyError::Disabled)
            }
            SeriesTrial::Foreign => ProtectedReceiptAdmission::ForeignMapping,
            SeriesTrial::Unmapped | SeriesTrial::MiddleReversed | SeriesTrial::Partial => {
                ProtectedReceiptAdmission::MappingUnavailable
            }
        };
        assert_eq!(a.admission(), expected, "first {trial:?}");
        assert_eq!(
            b.admission(),
            if trial == SeriesTrial::MiddleReversed {
                ProtectedReceiptAdmission::Deadline
            } else {
                expected
            },
            "middle {trial:?}"
        );
        assert_eq!(
            report.evidence().is_some(),
            expected == ProtectedReceiptAdmission::HistoryCommitted,
            "series history {trial:?}"
        );
        if trial == SeriesTrial::Partial {
            let ManagedProtectedTerminal::Refused(refusal) = report.terminal() else {
                return Err(Failure::Control);
            };
            assert_eq!(
                refusal.original_failure().copied(),
                case.refusal().map(Failed::from)
            );
        } else {
            let ManagedProtectedTerminal::Ordinary(last) = report.terminal() else {
                return Err(Failure::Control);
            };
            assert!(std::ptr::eq(
                last.original_worker_history(),
                receipts[2].as_deref().ok_or(Failure::Control)?
            ));
            assert_eq!(last.admission(), expected, "last {trial:?}");
        }
        let staged: bool = matches!(
            trial,
            SeriesTrial::Healthy
                | SeriesTrial::Equal
                | SeriesTrial::Aligned
                | SeriesTrial::Dissent
                | SeriesTrial::Withdraw
                | SeriesTrial::Expired
                | SeriesTrial::ReceiveExpired
                | SeriesTrial::Foreign
                | SeriesTrial::Stop
                | SeriesTrial::Resume
                | SeriesTrial::Restrict
        );
        assert_eq!(visits, usize::from(staged));
        Ok(())
    }

    /// Submit one real three-exchange worker and consume the original joined
    /// result through the same prebound receiver as the two-operation plan.
    /// # Errors
    /// Preserve source, peer, worker, collection and timing errors.
    /// # Panics
    /// Fail on incorrect work, lost retirement, missed fault or changed result.
    fn consume_series(
        trial: SeriesTrial,
        (slot, admission): (&'static WorkerSlot, &'static ProcessAdmission),
        clock: &Arc<HistoryClock>,
        config: Config,
        source: SourceHandle,
        original: &SourceConfigurationSnapshot,
        attempt: &mut crate::nts_ke_experiment::SourceAttempt<'_>,
    ) -> Result<(Originals, Instant), Failure> {
        use crate::nts_ke_experiment::receive_managed_joined;
        let start: Instant = Instant::now();
        let peer: SocketAddr = SocketAddr::new(config.peer.ip(), 123);
        let cutoff: Instant = start.checked_add(super::WAIT).ok_or(Failure::Deadline)?;
        let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let seen: Arc<AtomicUsize> = Arc::clone(&visits);
        let power: Arc<PowerTarget> = Arc::new(PowerTarget::new());
        let worker: ManagedWorker = ManagedWorker::new(slot);
        let ManagedObservedJob {
            reservation,
            active,
            stop,
            receiving,
        }: ManagedObservedJob<'_> =
            prepare_managed_observed(config, Some(cutoff), &worker, &power, None)
                .map_err(|_| Failure::Control)?;
        let interrupt: StopHandle = stop.clone();
        let resume: Arc<PowerTarget> = Arc::clone(&power);
        let policy: SourceHandle = source.clone();
        let before_close = move |owner: &HistoryMappingOwner| {
            assert_eq!(seen.fetch_add(1, Ordering::AcqRel), 0);
            match trial {
                SeriesTrial::Withdraw => assert!(owner.replace(None).is_ok()),
                SeriesTrial::Stop => {
                    assert_eq!(interrupt.request_stop(), Ok(StopDisposition::Latched));
                }
                SeriesTrial::Resume => assert!(
                    resume
                        .deliver(
                            crate::nts_ke_experiment::power_target::PowerEvent::AutomaticResume
                        )
                        .is_ok()
                ),
                SeriesTrial::Restrict => assert_eq!(
                    super::persistent_source::restrict_at_publication(&policy, peer),
                    Ok(())
                ),
                _ => {}
            }
        };
        let receiving: ManagedReceivingContext = series_mapping(
            trial,
            receiving
                .bind_history(attempt)
                .map_err(|_| Failure::Control)?,
            original,
            clock,
            start..cutoff,
            before_close,
        )?;
        let witness: Arc<Witness> = Arc::new(Witness::default());
        let observed: Arc<Witness> = Arc::clone(&witness);
        let (case, fixed_utc): (Case, Option<SystemTime>) = series_vector(trial)?;
        let build = move || -> Transport {
            let mut transport: Transport =
                Transport::scripted(case, source, None, peer, observed, fixed_utc);
            transport.later_peer = trial == SeriesTrial::Dissent;
            transport
        };
        let requests: ProtectedRequests = ProtectedRequests::History;
        let outcome: ReceivingOutcome =
            collect_history(reservation, slot, admission, requests, case, build)?;
        let receipts: Originals = originals(case, outcome.original_joined(), &witness)?;
        assert_packets(&receipts, original);
        let (receiving, close): (ManagedReceivingContext, Instant) =
            series_reads(trial, receiving, &receipts, cutoff)?;
        let result: Result<ReceivedInvocation, RunFailed> = receive_managed_joined(
            outcome,
            None,
            &receiving,
            &active,
            Some(attempt),
            #[cfg(windows)]
            || None,
        );
        if trial == SeriesTrial::Healthy {
            let [Some(first), Some(middle), Some(last)] = &receipts else {
                return Err(Failure::Control);
            };
            let rows: [&Arc<ManagedProtectedHistory>; 3] = [first, middle, last];
            assert_eq!(
                receiving.repeat_history_fixture(&rows, close, &active, attempt),
                Ok(ProtectedReceiptAdmission::HistoryDuplicate)
            );
        }
        let observed: ObservedInvocation = finish_observing(result, &stop, Some(active), || Ok(()));
        check_series_outcome(
            trial,
            case,
            observed,
            attempt,
            &receipts,
            visits.load(Ordering::Acquire),
        )?;
        assert_eq!(attempt.floor(), Some(close));
        assert!(power.prepare().is_ok());
        Ok((receipts, close))
    }

    /// Read the report at the public boundary without reconstructing a pair.
    /// # Errors
    /// Preserve a missing prefix, terminal decision or adapter observation.
    /// # Panics
    /// Reject different work, source, admissions, NAK chronology or terminal cause.
    fn check_caller_report(
        case: Case,
        expected: &SourceConfigurationSnapshot,
        report: &ManagedProtectedSeriesReport,
        witness: &Witness,
    ) -> Result<(), Failure> {
        assert!(report.evidence().is_none());
        assert!(report.configuration().same_configuration(expected));
        assert_eq!(report.driver_work(), case.work().0);
        assert_eq!(report.remaining_association_work(), case.work().1);
        assert_eq!(
            report.power_observation(),
            Some(ManagedPowerObservation::NoEventObserved)
        );
        witness.assert_mark(case, report.first_nak_at())?;
        if case == Case::Establish {
            assert!(report.first().is_none() && report.middle().is_none());
            let ManagedProtectedTerminal::Refused(error) = report.terminal() else {
                return Err(Failure::Control);
            };
            assert_eq!(error.labels(), ("response", "endpoint"));
            return Ok(());
        }
        let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
        let middle: &ManagedProtectedReceipt = report.middle().ok_or(Failure::Control)?;
        // The controlled caller supplies neither Windows job clock reads nor
        // a qualified mapping. Windows rejects the former before the latter.
        #[cfg(windows)]
        let unavailable: ProtectedReceiptAdmission = ProtectedReceiptAdmission::ClockObservations(
            crate::ProtectedTimingObservationRefusal::PresentationUnavailable,
        );
        #[cfg(not(windows))]
        let unavailable: ProtectedReceiptAdmission = ProtectedReceiptAdmission::MappingUnavailable;
        let admission: ProtectedReceiptAdmission = if case == Case::Denied {
            ProtectedReceiptAdmission::SourcePolicy(SourcePolicyError::Disabled)
        } else {
            unavailable
        };
        for (index, receipt) in [first, middle].into_iter().enumerate() {
            assert_eq!(
                receipt
                    .original_worker_history()
                    .history()
                    .receipt()
                    .serial(),
                index + 1
            );
            assert_eq!(receipt.admission(), admission);
            assert!(receipt.configuration().same_configuration(expected));
        }
        assert!(first.same_invocation(middle) && first.same_ke_association(middle));
        assert!(!first.same_exchange(middle));
        match (case, report.terminal()) {
            (Case::Repeated, ManagedProtectedTerminal::Ordinary(last)) => {
                assert_eq!(
                    last.original_worker_history().history().receipt().serial(),
                    3
                );
                assert!(last.same_ke_association(middle) && !last.same_exchange(middle));
                assert_eq!(last.admission(), unavailable);
            }
            (Case::Denied, ManagedProtectedTerminal::Restriction(applied)) => {
                assert_eq!(applied.serial(), 3);
                assert_eq!(applied.code(), "DENY");
                assert!(applied.authenticated());
                assert!(applied.configuration().same_configuration(expected));
                assert_eq!(applied.remote(), middle.peer_endpoint());
                assert!(applied.decided_at() >= middle.committed_at());
            }
            (Case::Read, ManagedProtectedTerminal::Refused(error)) => {
                // The middle NAK already resolved with a genuine receipt.
                assert!(
                    report
                        .first_nak_at()
                        .is_some_and(|at: Instant| at <= middle.committed_at())
                );
                assert_eq!(error.labels(), ("protected-datagram", "refused"));
                assert_eq!(
                    error.original_failure().copied(),
                    case.refusal().map(Failed::from)
                );
                assert_eq!(error.power_unregistration_error(), Some(NonZeroU32::MIN));
            }
            _ => return Err(Failure::Control),
        }
        Ok(())
    }

    /// Run the managed caller with only power registration, provider and peer
    /// effects controlled. Supply no timing declaration or mapping lease.
    /// # Errors
    /// Preserve source acquisition, worker and unexpected report failures.
    /// # Panics
    /// Reject late selection, renewed deadlines, lost abnormal custody or duplicate takes.
    fn caller_job(
        authority: &SourcePolicyAuthority,
        original: &SourceConfigurationSnapshot,
        case: Case,
        submitted: ProtectedRequests,
        slot: &'static WorkerSlot,
        admission: &'static ProcessAdmission,
    ) -> Result<(), Failure> {
        let cutoff: Instant = Instant::now()
            .checked_add(super::WAIT)
            .ok_or(Failure::Deadline)?;
        let source: SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
        let peer: SocketAddr = SocketAddr::from(([127, 0, 0, 1], 123));
        let witness: Arc<Witness> = Arc::new(Witness::default());
        let observed: Arc<Witness> = Arc::clone(&witness);
        let closed: Cell<bool> = Cell::new(false);
        let crossed: bool = submitted == ProtectedRequests::Successor;
        let close_error: Option<NonZeroU32> =
            (crossed || matches!(case, Case::Read | Case::Unwind)).then_some(NonZeroU32::MIN);
        let outcome: Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure> = authority
            .invoke_series_for_test(
                original,
                cutoff,
                slot,
                |_: Arc<PowerTarget>| {
                    assert!(matches!(
                        authority.history_slot(original),
                        Err(SourcePolicyError::Contended)
                    ));
                    Ok(|| -> Result<(), NonZeroU32> {
                        assert!(!closed.replace(true));
                        assert!(matches!(
                            authority.history_slot(original),
                            Err(SourcePolicyError::Contended)
                        ));
                        close_error.map_or(Ok(()), Err)
                    })
                },
                |reservation: SubmissionReservation, selection: ProtectedRequests| {
                    assert!(matches!(selection, ProtectedRequests::History));
                    // A pair and a series that both stop before sending have
                    // identical receipt counts. Only the original selection differs.
                    reservation.submit_selected_fixture(
                        if crossed { submitted } else { selection },
                        admission,
                        component_provider,
                        move |config: &Config,
                              provider: &ProviderScope<'_>,
                              control: Control,
                              writer: FirstReceiptWriter<'_>|
                              -> Operation {
                            assert_eq!(control.expiry, cutoff);
                            let mut transport: Transport =
                                Transport::scripted(case, source, None, peer, observed, None);
                            drive_successor_fixture(
                                config,
                                provider,
                                control,
                                &mut transport,
                                writer,
                            )
                        },
                        Hooks::none(),
                    )
                },
            );
        assert_eq!(
            slot.observer().poll_until(cutoff),
            super::Observation::Taken
        );
        assert!(closed.get());
        assert!(matches!(
            slot.take_for_receiving(),
            Err(CollectError::NotReady)
        ));
        if crossed {
            let error: SourceProtectedProbeFailure = outcome.err().ok_or(Failure::Control)?;
            assert_eq!(error.labels(), ("currentness", "control"));
            assert_eq!(error.power_unregistration_error(), close_error);
            assert!(error.retained_first().is_none() && error.retained_middle().is_none());
            return Ok(());
        }
        if case == Case::Unwind {
            let error: SourceProtectedProbeFailure = outcome.err().ok_or(Failure::Control)?;
            assert_eq!(error.labels(), ("worker-termination", "panicked"));
            assert_eq!(error.power_unregistration_error(), close_error);
            assert_eq!(error.retained_driver_work(), Some(case.work().0));
            let first: ManagedProtectedReceipt = error.retained_first().ok_or(Failure::Control)?;
            let middle: ManagedProtectedReceipt =
                error.retained_middle().ok_or(Failure::Control)?;
            assert!(first.same_ke_association(&middle) && !first.same_exchange(&middle));
            assert_eq!(first.admission(), ProtectedReceiptAdmission::NotEvaluated);
            assert_eq!(middle.admission(), ProtectedReceiptAdmission::NotEvaluated);
            assert_eq!(
                middle
                    .original_worker_history()
                    .history()
                    .receipt()
                    .serial(),
                2
            );
            assert_eq!(slot.sealed_count(), Ok(1));
            return Ok(());
        }
        let report: ManagedProtectedSeriesReport = outcome.map_err(|_| Failure::Control)?;
        assert_eq!(report.power_unregistration_error(), close_error);
        check_caller_report(case, original, &report, &witness)
    }

    /// Challenge the real source owner with contended and expired requests.
    /// # Errors
    /// Preserve unexpected slot acquisition or acceptance.
    /// # Panics
    /// Require each specific refusal before registration or submission.
    fn caller_refusals(
        authority: &SourcePolicyAuthority,
        original: &SourceConfigurationSnapshot,
        slot: &'static WorkerSlot,
    ) -> Result<(), Failure> {
        let calls: Cell<usize> = Cell::new(0);
        let refuse = |cutoff: Instant| -> Result<SourceProtectedProbeFailure, Failure> {
            authority
                .invoke_series_for_test(
                    original,
                    cutoff,
                    slot,
                    |_: Arc<PowerTarget>| {
                        calls.set(calls.get() + 1);
                        Ok(|| Ok(()))
                    },
                    |_: SubmissionReservation,
                     _: ProtectedRequests|
                     -> Result<SubmittedJob, SubmitError> {
                        calls.set(calls.get() + 1);
                        Err(SubmitError::Control)
                    },
                )
                .err()
                .ok_or(Failure::Control)
        };
        let held: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
            .history_slot(original)
            .map_err(Failure::SourcePolicy)?;
        let future: Instant = Instant::now()
            .checked_add(super::WAIT)
            .ok_or(Failure::Deadline)?;
        assert_eq!(
            refuse(future)?.source_policy_error(),
            Some(SourcePolicyError::Contended)
        );
        drop(held);
        assert_eq!(
            refuse(Instant::now())?.labels(),
            ("currentness", "deadline")
        );
        assert_eq!(calls.get(), 0);
        Ok(())
    }

    /// Establish real committed history, then submit through the explicit
    /// caller with no lease. Recheck the entire saved epoch after every job.
    /// # Errors
    /// Preserve failed setup, operation or historical readback.
    pub(super) fn caller_series() -> Result<(), Failure> {
        use crate::nts_ke_experiment::{SourceAttempt, SourceHistory};
        use std::sync::MutexGuard;
        const CASES: [(Case, ProtectedRequests); 6] = [
            (Case::Establish, ProtectedRequests::Successor),
            (Case::Establish, ProtectedRequests::History),
            (Case::Repeated, ProtectedRequests::History),
            (Case::Read, ProtectedRequests::History),
            (Case::Unwind, ProtectedRequests::History),
            (Case::Denied, ProtectedRequests::History),
        ];
        static SEED: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        let mut authority: SourcePolicyAuthority = catalogue(1)?;
        let original: SourceConfigurationSnapshot = add_position(&mut authority, 0, 1)?;
        let mut owner: MutexGuard<'_, SourceHistory> = authority
            .history_slot(&original)
            .map_err(Failure::SourcePolicy)?;
        let mut attempt: SourceAttempt<'_> =
            owner.begin(&original).map_err(Failure::SourcePolicy)?;
        let (originals, close): (Originals, Instant) = consume_series(
            SeriesTrial::Healthy,
            (&SEED, &CLAIM),
            &super::persistent_source::history_clock()?,
            super::pair_loopback_config(&authority, &original)?,
            authority.source(0).map_err(Failure::SourcePolicy)?,
            &original,
            &mut attempt,
        )?;
        drop(attempt);
        let epoch: ExpectedEpoch = ExpectedEpoch {
            originals,
            close,
            invocation: 1,
            case: Case::Advertised,
        };
        let core: &time_core::FixtureConditionedSource =
            owner.committed().ok_or(Failure::Control)?;
        let origin: Instant = close
            .checked_sub(Duration::from_nanos(
                core.committed_timing()
                    .ok_or(Failure::Control)?
                    .0
                    .nanoseconds(),
            ))
            .ok_or(Failure::Deadline)?;
        check_epoch(&epoch, origin, core)?;
        drop(owner);
        super::persistent_source::await_processing_floor(close)?;
        caller_refusals(&authority, &original, &SLOTS[0])?;
        for (((case, submitted), slot), admission) in CASES.into_iter().zip(&SLOTS).zip(&CLAIMS) {
            caller_job(&authority, &original, case, submitted, slot, admission)?;
            let saved: MutexGuard<'_, SourceHistory> = authority
                .history_slot(&original)
                .map_err(Failure::SourcePolicy)?;
            check_epoch(&epoch, origin, saved.committed().ok_or(Failure::Control)?)?;
        }
        Ok(())
    }

    /// Create an isolated fixed population with a bounded per-address send interval.
    /// # Errors
    /// Preserve actual capacity and catalogue refusals.
    fn catalogue(count: usize) -> Result<SourcePolicyAuthority, Failure> {
        let limits: crate::SourcePolicyLimits = crate::SourcePolicyLimits::new(
            count,
            count,
            Duration::from_millis(2),
            Duration::from_millis(4),
        )
        .map_err(Failure::SourcePolicy)?;
        crate::source_policy::isolated_authority(limits).map_err(Failure::SourcePolicy)
    }

    /// Seed the real endpoint debit and install an unsmeared source at one position.
    /// # Errors
    /// Refuse missing slots, invalid endpoints or unavailable policy state.
    fn add_position(
        authority: &mut SourcePolicyAuthority,
        position: usize,
        address: u8,
    ) -> Result<SourceConfigurationSnapshot, Failure> {
        install_position(authority, position, address, None, None)
    }

    /// Issue the operator declaration with the target before acquiring any packet.
    /// # Errors
    /// Preserve debit, installation and scale failures.
    fn install_position(
        authority: &mut SourcePolicyAuthority,
        position: usize,
        address: u8,
        operator: Option<time_core::DeclaredOperator>,
        alternate_port: Option<u16>,
    ) -> Result<SourceConfigurationSnapshot, Failure> {
        use crate::source_policy::{SourceBinding, fixture_send};
        use crate::{KePreviewTarget, SourceAddressSet, SourceScale};

        let source: SourceHandle = authority.source(position).map_err(Failure::SourcePolicy)?;
        let peer: SocketAddr = SocketAddr::from(([127, 0, 0, address], 123));
        let earlier: Instant = Instant::now()
            .checked_sub(Duration::from_millis(20))
            .ok_or(Failure::Deadline)?;
        // Seed both independent endpoints before publishing this configuration.
        // Each must already have a floor when the bounded peer fixture starts.
        let addresses: SourceAddressSet = if let Some(port) = alternate_port {
            let alternate: SocketAddr = SocketAddr::new(peer.ip(), port);
            let first: SourceBinding = source.bind(alternate).map_err(Failure::SourcePolicy)?;
            let start: Instant = earlier
                .checked_sub(Duration::from_millis(20))
                .ok_or(Failure::Deadline)?;
            fixture_send(&first, &Arc::new(()), start).map_err(Failure::SourcePolicy)?;
            SourceAddressSet::new(&[peer, alternate])
        } else {
            SourceAddressSet::new(&[peer])
        }
        .map_err(Failure::SourcePolicy)?;
        let binding: SourceBinding = source.bind(peer).map_err(Failure::SourcePolicy)?;
        fixture_send(&binding, &Arc::new(()), earlier).map_err(Failure::SourcePolicy)?;
        let target: KePreviewTarget = KePreviewTarget::for_catalogue(
            SocketAddr::new(peer.ip(), 4460),
            "Time.Example",
            operator,
        )
        .map_err(|_| Failure::Arguments)?;
        let installed: SourceConfigurationSnapshot = authority
            .install_ke_preview_configuration(&source, addresses, target)
            .map_err(Failure::SourcePolicy)?;
        authority
            .replace_source_scale(&installed, SourceScale::UnsmearedUtc)
            .map_err(Failure::SourcePolicy)
    }

    /// Commit one authentic three-reply epoch and independently derive the first
    /// inclusive cutoff from the retained acceptance, before releasing the slot.
    /// # Errors
    /// Preserve worker, clock, policy and history acquisition refusals.
    /// # Panics
    /// Require three actual committed rows under the original position.
    fn join_position(
        authority: &SourcePolicyAuthority,
        original: &SourceConfigurationSnapshot,
        position: usize,
        clock: &Arc<HistoryClock>,
        trial: SeriesTrial,
        resources: (&'static WorkerSlot, &'static ProcessAdmission),
    ) -> Result<(Instant, Instant), Failure> {
        use crate::nts_ke_experiment::{SourceAttempt, SourceHistory};
        use std::sync::MutexGuard;
        let config: Config = super::pair_loopback_config(authority, original)?;
        let source: SourceHandle = authority.source(position).map_err(Failure::SourcePolicy)?;
        let mut owner: MutexGuard<'_, SourceHistory> = authority
            .history_slot(original)
            .map_err(Failure::SourcePolicy)?;
        let mut attempt: SourceAttempt<'_> =
            owner.begin(original).map_err(Failure::SourcePolicy)?;
        let (receipts, close): (Originals, Instant) = consume_series(
            trial,
            resources,
            clock,
            config,
            source,
            original,
            &mut attempt,
        )?;
        drop(attempt);
        let first: &Arc<ManagedProtectedHistory> = receipts[0].as_ref().ok_or(Failure::Control)?;
        let end: Instant = first
            .history()
            .receipt()
            .accepted_at()
            .checked_add(AGE)
            .ok_or(Failure::Deadline)?;
        let core: &time_core::FixtureConditionedSource =
            owner.committed().ok_or(Failure::Control)?;
        assert_eq!(core.history().original_rows().len(), 3);
        // T2 + T3 in Q32 ticks less twice the fixture wall at 716,950,750
        // seconds in era one. All three packets in a job have the same phase.
        let phase_q33: i128 = match trial {
            SeriesTrial::Aligned => -570_416_573,
            SeriesTrial::Dissent => 4_919_131_752_418_797_191,
            _ => return Err(Failure::Control),
        };
        assert!(
            core.history().original_rows().iter().all(
                |row: &time_core::ExactObservationRow| -> bool {
                    row.corrected_phase_numerator() == phase_q33 * 1_000_000_000
                }
            ),
            "wrong committed phase"
        );
        assert_eq!(owner.floor(), Some(close));
        Ok((close, end))
    }

    /// Check population limits before reading a slot and return all four positions.
    /// # Errors
    /// Preserve failed admission of the four-source laboratory catalogue.
    /// # Panics
    /// Reject truncation of a larger catalogue or comparison of a single source.
    fn comparison_population(
        horizon: time_domain::MonotonicDurationNs,
        q: time_core::ConfiguredQuorum,
    ) -> Result<(SourcePolicyAuthority, [SourceConfigurationSnapshot; 4]), Failure> {
        use crate::ProtectedHistoryError::Core;
        use time_core::{FixtureConditionedError, QuorumError};
        for (count, error) in [
            (1, QuorumError::InsufficientWorkingGroups),
            (17, QuorumError::PopulationOutOfRange),
        ] {
            assert_eq!(
                catalogue(count)?.compare_protected_history(Instant::now(), horizon, q),
                Err(Core(FixtureConditionedError::Quorum(error)))
            );
        }
        let mut authority: SourcePolicyAuthority = catalogue(4)?;
        let positions: [SourceConfigurationSnapshot; 4] = [
            add_position(&mut authority, 0, 1)?,
            add_position(&mut authority, 1, 2)?,
            add_position(&mut authority, 2, 3)?,
            add_position(&mut authority, 3, 4)?,
        ];
        Ok((authority, positions))
    }

    /// Require the same four positions on either side of the first cutoff.
    /// # Errors
    /// Propagate invalid quorum construction, duration conversion or missing results.
    /// # Panics
    /// Reject renewed ages, ignored horizons and a quorum derived from supporters only.
    fn check_dissent(
        authority: &SourcePolicyAuthority,
        close: Instant,
        cutoff: Instant,
        horizon: time_domain::MonotonicDurationNs,
    ) -> Result<(), Failure> {
        use crate::ProtectedHistoryComparison;
        use crate::ProtectedHistoryError::Core;
        use time_core::{
            ConditionedProjectionError, ConfiguredQuorum, FixtureConditionedError,
            FixtureOutcomeKind,
        };
        use time_domain::{MonotonicDurationNs, MonotonicNs};
        let zero: MonotonicDurationNs = MonotonicNs::new(0)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| Failure::Deadline)?;
        let late: Instant = cutoff
            .checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?;
        for (minimum, expected) in [
            (3, FixtureOutcomeKind::WitnessedFixture),
            (4, FixtureOutcomeKind::InsufficientAgreement),
        ] {
            let q: ConfiguredQuorum =
                ConfiguredQuorum::new(minimum).map_err(|_| Failure::Control)?;
            assert_eq!(
                authority.compare_protected_history(close, zero, q),
                Err(Core(FixtureConditionedError::Projection(
                    ConditionedProjectionError::BeyondHorizon
                )))
            );
            let result: ProtectedHistoryComparison = authority
                .compare_protected_history(close, horizon, q)
                .map_err(|_| Failure::Control)?;
            assert_eq!(result.threshold().working(), 4);
            assert_eq!(result.threshold().configured(), minimum);
            assert_eq!(result.threshold().required(), minimum);
            assert_eq!(result.maximum_depth(), 3);
            assert_eq!(result.outer(), expected);
            assert_eq!(result.has_common_tick(), minimum == 3);
            assert_eq!(
                authority.compare_protected_history(cutoff, horizon, q),
                Ok(result)
            );
            assert_eq!(
                authority.compare_protected_history(late, horizon, q),
                Err(Core(FixtureConditionedError::Expired))
            );
            assert_eq!(
                authority.compare_protected_history(close, horizon, q),
                Ok(result)
            );
        }
        Ok(())
    }

    /// Numerical request and authenticated edge inputs of a ranked pass.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum PassCalculation {
        /// Only initial principal scoring.
        Rank,
        /// Request combination with the original flat series.
        Flat,
        /// Retain the old T3 floor, intentionally excluding the earlier pulse.
        OutsideCalendar,
        /// Two compatible fitted rates of opposite sign.
        Pulses,
        /// The same two fits with a fault assumption fixed before submission.
        Supported(time_core::FixtureOperatorFaultBudget),
        /// Reverse the two pulses for a no-fault poll, preserving both
        /// fitted rates while the earlier source owns the larger distance.
        ReversedSupport,
        /// Same authenticated inputs with a tighter rate limit.
        Filter,
    }

    /// Numerical demand fixed before acquiring an opening population.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum OpeningRequest {
        /// Examine the agreement alone, using the original flat inputs.
        Quorum,
        /// Retain the interval evidence without selecting a principal.
        Support(time_core::FixtureOperatorFaultBudget),
        /// Carry the preferred source's terminal stratum into ranking.
        Ranked(PassCalculation),
    }

    /// A single change at the controlled edge of an otherwise complete pass.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum PassTrial {
        Complete,
        Split,
        /// Ask for offset hypotheses on the split or pulsed acquisition.
        Support {
            budget: time_core::FixtureOperatorFaultBudget,
            split: bool,
        },
        /// A lower-stratum terminal reply at one chosen position and an
        /// optional earlier end for the final (dissenting) position.
        Ranked {
            preferred: usize,
            end: Option<Instant>,
            calculation: PassCalculation,
        },
        EarlierEnd(Instant),
        /// End selected mapping windows at the opening instant and, for
        /// one optional remaining position, one nanosecond later.
        Opening {
            at: Instant,
            expired: &'static [usize],
            last_valid: Option<usize>,
            missing: Option<MissingStamp>,
            request: OpeningRequest,
        },
        WithdrawLast,
        Unmapped,
        IdleResume,
        BeforeFloor,
        Contended(usize),
        Partial,
    }

    impl PassTrial {
        /// A missing stamp affects only the selected original, before grouping.
        const fn missing_stamp(self) -> Option<MissingStamp> {
            match self {
                Self::Opening { missing, .. } => missing,
                _ => None,
            }
        }

        /// Identify opening trials with no gap, or a fresh gap and no
        /// independent refusal, from the selected inputs alone.
        fn gap_allows_comparison(self) -> bool {
            match self.missing_stamp() {
                None => true,
                Some(
                    MissingStamp::First
                    | MissingStamp::Every
                    | MissingStamp::Receive
                    | MissingStamp::Transmit
                    | MissingStamp::Both,
                ) => !matches!(self, Self::Opening { expired, .. } if expired.contains(&0)),
                Some(MissingStamp::Retained { expected, .. }) => expected.is_ok(),
                Some(_) => false,
            }
        }

        /// Supply exactly the existing authenticated replies and calendar
        /// bounds independently of the fault budget under test.
        fn acquisition(self) -> Self {
            match self {
                Self::Ranked {
                    preferred,
                    end,
                    calculation: PassCalculation::Supported(_),
                } => Self::Ranked {
                    preferred,
                    end,
                    calculation: PassCalculation::Pulses,
                },
                Self::Support { split: true, .. } => Self::Split,
                Self::Support { split: false, .. } => Self::Ranked {
                    preferred: 1,
                    end: None,
                    calculation: PassCalculation::Pulses,
                },
                _ => self,
            }
        }

        /// Whether this trial requires a refused member and no complete fit.
        fn missing_fit(self) -> bool {
            matches!(
                self,
                Self::Unmapped
                    | Self::WithdrawLast
                    | Self::Ranked {
                        calculation: PassCalculation::OutsideCalendar,
                        ..
                    }
            )
        }
    }

    /// One independent change at the grouped decision, after job collection.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum PassDecision {
        CollectionOnly,
        Compare(u8),
        /// Same submission as Compare, with an independently expected
        /// population refusal before the closing read.
        Insufficient(u8),
        /// Keep the requested quorum but cap each live root distance at one second.
        TightDistance(u8),
        /// Admit the same measurements with the next higher distance cap.
        WiderAfterMovement,
        /// Keep the renewed rate change fixed and vary only its growth limit.
        PollGrowth {
            limit: poll::Growth,
            terminal: SystemTime,
        },
        /// Keep the earlier contributor live at close and bound a later poll.
        PollWindow(poll::Window),
        /// Split the two measured distances in the three-group missing-stamp pass.
        LastBeyondLimit,
        /// Publish a newer, valid declaration at an excluded position only.
        IncompatibleChart(usize),
        DistanceOnly,
        DistanceEarly,
        DistanceAtClose,
        DistanceWithin,
        PenaltyOverflow,
        AtCutoff,
        BeforeCutoff,
        Reverse,
        BeforeFloor,
        /// Reserve a successor without advancing the observed floor.
        Superseded,
        /// Unmapped last identity and all three decision instants equal.
        FinalAttempt,
        AtHorizon,
        PastHorizon,
        LastValid,
        Expired,
        Resume,
        Restricted,
        BusyHistory,
        BusyPower,
        BusyPolicy,
        WithdrawMapping(usize),
        ReissueMapping,
        BusyMapping,
        RestrictedWithdrawn,
        DisputedMapping,
    }

    impl PassDecision {
        /// Bind the same distance limit for combination and support. The
        /// narrow control splits the two ages of the second position.
        /// # Errors
        /// Preserve refusal of a malformed fixture maximum.
        fn distance(self) -> Result<time_core::FixtureRootDistanceLimit, Failure> {
            let maximum_seconds: f64 = match self {
                Self::TightDistance(_) => 1.0,
                Self::WiderAfterMovement => 150_000_000.0_f64.next_up(),
                // Independent ceilings 10 and 11 ulps above the earlier
                // contributor's unaged distance on this authenticated path.
                Self::PollWindow(
                    poll::Window::CappedDistance
                    | poll::Window::ExcessDistance
                    | poll::Window::ReplacedDistance,
                ) => f64::from_bits(0x41a1_1111_3b13_111b),
                Self::PollWindow(poll::Window::WiderDistance | poll::Window::ReplacedWithin) => {
                    f64::from_bits(0x41a1_1111_3b13_111c)
                }
                Self::LastBeyondLimit => absence::BETWEEN_MEASURED_SECONDS,
                Self::DistanceEarly | Self::DistanceAtClose | Self::DistanceWithin => {
                    f64::from_bits(0x41a1_1111_3b13_1121)
                }
                _ => 150_000_000.0,
            };
            time_core::FixtureRootDistanceLimit::new(maximum_seconds)
                .map_err(|_: time_core::FixtureConditionedError| Failure::Arguments)
        }

        /// Choose the fixed demand before acquiring any member.
        /// # Errors
        /// Reject an invalid horizon, quorum, principal, combination or distance.
        fn request(
            self,
            trial: PassTrial,
        ) -> Result<Option<crate::nts_ke_experiment::managed_preview::CatalogueComparison>, Failure>
        {
            self.profiled_request(trial, false)
        }

        /// Build the half-second frequency profile before the first submission.
        /// # Errors
        /// Refuse an invalid horizon, skew or configured rate.
        fn frequency_profile(
            self,
            skew: f64,
        ) -> Result<time_core::FixtureFrequencyProfile, Failure> {
            use time_domain::{MonotonicDurationNs, MonotonicNs};
            let age: MonotonicDurationNs = MonotonicNs::new(MODEL_AGE_NS)
                .duration_since(MonotonicNs::new(0))
                .map_err(|_: time_domain::DomainError| -> Failure { Failure::Deadline })?;
            let max_growth: f64 = match self {
                Self::PollGrowth { limit, .. } => limit.seconds(),
                _ => 33_554_432.0,
            };
            time_core::FixtureFrequencyProfile::new(skew, 0.125, max_growth, age)
                .map_err(|_: time_core::FixtureFrequencyError| -> Failure { Failure::Arguments })
        }

        /// Set the requested age, calculation and optional frequency profile.
        /// # Errors
        /// Reject malformed declarations before the first submission.
        fn profiled_request(
            self,
            trial: PassTrial,
            frequency: bool,
        ) -> Result<Option<crate::nts_ke_experiment::managed_preview::CatalogueComparison>, Failure>
        {
            use crate::nts_ke_experiment::managed_preview::{CatalogueChoice, CatalogueComparison};
            use time_core::ConfiguredQuorum;
            use time_domain::{MonotonicDurationNs, MonotonicNs};
            let minimum: u8 = match self {
                Self::CollectionOnly => return Ok(None),
                Self::Compare(q) | Self::Insufficient(q) | Self::TightDistance(q) => q,
                Self::DisputedMapping => 3,
                _ if matches!(trial, PassTrial::Ranked { .. } | PassTrial::Support { .. }) => 2,
                _ => 3,
            };
            let requested_ns: u64 = match self {
                Self::PollWindow(poll::Window::Horizon(_) | poll::Window::ReplacedHorizon(_)) => {
                    250_000_000
                }
                Self::AtHorizon | Self::PastHorizon => 500_000_000,
                _ => 2_000_000_000,
            };
            let horizon: MonotonicDurationNs = MonotonicNs::new(requested_ns)
                .duration_since(MonotonicNs::new(0))
                .map_err(|_: time_domain::DomainError| -> Failure { Failure::Deadline })?;
            Ok(Some(CatalogueComparison {
                quorum: ConfiguredQuorum::new(minimum)
                    .map_err(|_: time_core::QuorumError| Failure::Arguments)?,
                horizon,
                choice: match trial {
                    PassTrial::Support { budget, .. }
                    | PassTrial::Opening {
                        request: OpeningRequest::Support(budget),
                        ..
                    } => Some(CatalogueChoice::Support(budget, self.distance()?)),
                    PassTrial::Ranked { calculation, .. }
                    | PassTrial::Opening {
                        request: OpeningRequest::Ranked(calculation),
                        ..
                    } => {
                        let weight_seconds: f64 = match self {
                            Self::DistanceOnly | Self::PollWindow(_) => 0.0,
                            Self::PenaltyOverflow => f64::MAX,
                            _ => 1.0,
                        };
                        // A's extra second and its greater age must not
                        // exclude it from B's original combination.
                        let reselect: f64 = if matches!(self, Self::PollWindow(_)) {
                            2.0
                        } else {
                            1.0
                        };
                        let rank: time_core::FixturePrincipalParameters =
                            time_core::FixturePrincipalParameters::new(reselect, weight_seconds)
                                .map_err(|_: time_core::FixturePrincipalError| {
                                    Failure::Arguments
                                })?;
                        Some(if calculation == PassCalculation::Rank {
                            CatalogueChoice::Rank(rank)
                        } else {
                            // Fix both assertions before acquisition. The poll trial
                            // isolates model growth from contributor exclusion.
                            let (skew, compatibility): (f64, f64) = match self {
                                Self::PollGrowth { .. } => (0.125, 128.0),
                                _ if calculation == PassCalculation::Filter => {
                                    (1.0 / 1_073_741_824.0, 0.0)
                                }
                                _ => (33_554_432.0, 0.0),
                            };
                            let parameters: time_core::FixtureCombinationParameters =
                                time_core::FixtureCombinationParameters::new(1.0, compatibility)
                                    .map_err(
                                    |_: time_core::FixtureCombinationLifecycleError| -> Failure {
                                        Failure::Arguments
                                    },
                                )?;
                            let settings: time_core::FixtureConditionedCombinationParameters =
                                time_core::FixtureConditionedCombinationParameters::new(
                                    rank, parameters, skew,
                                )
                                .map_err(
                                    |_: time_core::FixtureTrackingProjectionError| {
                                        Failure::Arguments
                                    },
                                )?;
                            let request: time_core::FixtureConditionedCombinationParameters =
                                match calculation {
                                    PassCalculation::ReversedSupport => settings
                                        .with_operator_support(
                                            time_core::FixtureOperatorFaultBudget::NoFaults,
                                        ),
                                    PassCalculation::Supported(budget) => {
                                        settings.with_operator_support(budget)
                                    }
                                    _ => settings,
                                };
                            let requested: time_core::FixtureConditionedCombinationParameters =
                                if frequency {
                                    request.with_frequency_profile(self.frequency_profile(skew)?)
                                } else {
                                    request
                                };
                            CatalogueChoice::Combine(requested, self.distance()?)
                        })
                    }
                    _ => None,
                },
            }))
        }
    }

    /// Supply only the native inputs absent on portable workers. Never construct
    /// a replacement receipt or synthesize an admission result.
    fn pass_captures(
        receiving: ManagedReceivingContext,
        joined: &ReceivingOutcome,
    ) -> ManagedReceivingContext {
        let original: &JoinedOutcome = joined.original_joined();
        let (Some(first), Some(middle), Some(Ok(InvocationCompletion::ManagedSuccessor(terminal)))) = (
            original.first_receipt(),
            original.middle_receipt(),
            &original.operation,
        ) else {
            return receiving;
        };
        let Ok(ManagedSuccessorEffect::Ordinary(last)) = &terminal.result else {
            return receiving;
        };
        series_captures(receiving, [first, middle, last], false)
    }

    /// Include the earlier terminal T3 only for the scripted backward pulse.
    /// Both ordinary and filtered leases must cover the original operator.
    const fn pass_claim_start(index: usize, acquisition: PassTrial) -> u64 {
        if matches!(
            (index, acquisition),
            (
                0,
                PassTrial::Ranked {
                    calculation: PassCalculation::ReversedSupport,
                    ..
                }
            ) | (
                1,
                PassTrial::Ranked {
                    calculation: PassCalculation::Pulses | PassCalculation::Filter,
                    ..
                }
            ) | (
                2,
                PassTrial::Opening {
                    request: OpeningRequest::Support(_) | OpeningRequest::Ranked(_),
                    ..
                }
            )
        ) {
            FIRST_TRANSMIT - (1 << 21)
        } else {
            FIRST_TRANSMIT
        }
    }

    /// Prepare one original lease per mapped position. Withhold the final
    /// mapping only after the third observation reaches its publication edge.
    /// # Errors
    /// Preserve the original issuer's setup errors.
    /// # Panics
    /// Fail if the intended late withdrawal cannot revoke its original lease.
    fn pass_leases(
        positions: &[SourceConfigurationSnapshot],
        common: &Arc<HistoryClock>,
        interval: std::ops::Range<Instant>,
        trial: PassTrial,
    ) -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
        pass_leases_with(
            positions,
            common,
            interval,
            trial,
            23,
            |_: usize, _: &HistoryMappingOwner| -> () {},
        )
    }

    /// Use the ordinary peer-specific calendar and lifetime for every job.
    /// The optional intervention runs after staging and before publication.
    /// # Errors
    /// Propagate invalid declarations and unavailable leases.
    /// # Panics
    /// Detect invalid trial positions and failed withdrawal controls.
    fn pass_leases_with<F>(
        positions: &[SourceConfigurationSnapshot],
        common: &Arc<HistoryClock>,
        interval: std::ops::Range<Instant>,
        trial: PassTrial,
        revision: u64,
        before: F,
    ) -> Result<Vec<Option<HistoryMappingLease>>, Failure>
    where
        F: Fn(usize, &HistoryMappingOwner) + Clone + Send + Sync + 'static,
    {
        let trial: PassTrial = trial.acquisition();
        let mut leases: Vec<Option<HistoryMappingLease>> = Vec::new();
        let count: usize = positions.len();
        for (index, position) in positions.iter().enumerate() {
            let validity: std::ops::Range<Instant> = match trial {
                PassTrial::Opening {
                    at,
                    expired,
                    last_valid,
                    ..
                } => {
                    assert!(
                        last_valid
                            .is_none_or(|last: usize| last < count && !expired.contains(&last))
                    );
                    assert!(expired.iter().all(|position: &usize| *position < count));
                    if expired.contains(&index) {
                        interval.start..at
                    } else if last_valid == Some(index) {
                        interval.start
                            ..at.checked_add(Duration::from_nanos(1))
                                .ok_or(Failure::Deadline)?
                    } else {
                        interval.clone()
                    }
                }
                PassTrial::EarlierEnd(end) | PassTrial::Ranked { end: Some(end), .. }
                    if index + 1 == count =>
                {
                    interval.start..end
                }
                _ => interval.clone(),
            };
            if trial == PassTrial::Unmapped
                || (index == 0 && trial.missing_stamp() == Some(MissingStamp::NoLease))
            {
                leases.push(None);
                continue;
            }
            let mapping: HistoryMapping = series_evidence(
                SeriesTrial::Aligned,
                position,
                common,
                validity,
                pass_claim_start(index, trial),
            )?;
            let mapping: HistoryMapping = match (index, trial.missing_stamp()) {
                (0, Some(MissingStamp::Subnormal)) => {
                    assert!(matches!(
                        mapping.redeclare(|declaration: &mut HistoryDeclaration| {
                            declaration.skew = f64::from_bits(1);
                        }),
                        Err(ProtectedReceiptAdmission::HistoryNumerics)
                    ));
                    leases.push(None);
                    continue;
                }
                (0, Some(MissingStamp::Overflow)) => overflowing_prior(mapping)?,
                _ => mapping,
            };
            let intervene: F = before.clone();
            leases.push(Some(series_lease(
                mapping,
                revision,
                move |owner: &HistoryMappingOwner| -> () {
                    intervene(index, owner);
                    if index + 1 == count && trial == PassTrial::WithdrawLast {
                        assert!(owner.replace(None).is_ok());
                    }
                },
            )?));
        }
        Ok(leases)
    }

    /// Admit finite endpoints whose difference overflows. There are no
    /// complete neighbors to catch it in this particular triplet.
    /// # Errors
    /// Reject any setup failure before the worker can run.
    fn overflowing_prior(mapping: HistoryMapping) -> Result<HistoryMapping, Failure> {
        let quality: DeclaredQualityAssumptions = loopback_quality_assumptions(131_072.0)?;
        let prior: crate::DeclaredFrequencyInterval =
            crate::DeclaredFrequencyInterval::new(-f64::MAX, f64::MAX)
                .map_err(|_| Failure::Control)?;
        let changed: DeclaredQualityAssumptions = DeclaredQualityAssumptions::new(
            quality.historical_local_quantum_seconds(),
            quality.transmit_capture_allowance_seconds(),
            quality.receive_capture_allowance_seconds(),
            prior,
            *quality.limits(),
        )
        .map_err(|_| Failure::Control)?;
        mapping
            .redeclare(|declaration: &mut HistoryDeclaration| declaration.quality = changed)
            .map_err(|_| Failure::Control)
    }

    /// Select the controlled peer replies before they reach authentication.
    #[derive(Clone, Copy, Eq, PartialEq)]
    enum PassReplies {
        Original,
        ChangedPeer,
        /// Keep the same reply bytes and choose a different admitted UDP port.
        NegotiatedPort(u16),
        /// Control the last send independently of the mapping cutoff.
        TerminalSend(Instant),
        /// Use one selected wall coordinate across all three exchanges.
        Wall(SystemTime),
        /// Change only the last exchange of the selected series.
        TerminalWall(SystemTime),
        /// Use centered delay records, with a chosen sealed third response.
        Screened(&'static delay::Replies),
        Reacquisition,
        /// Give the third agreeing series a nonzero rate deviation.
        ThirdPulse,
        /// Supply a real pulse to each measured supporter of a scored return.
        MeasuredPulse,
        /// Select the stratum-two pulse on one measured supporter only.
        PrincipalPulse,
        /// Omit the selected stamp at the requested position alone.
        Missing(MissingStamp),
    }

    impl PassReplies {
        /// Override the prepared transport only for the selected observation.
        /// Explicit delay, pulse and absence trials take precedence over the
        /// opening stamp, which otherwise affects only its designated position.
        fn script_reply(self, trial: PassTrial, index: usize, transport: &mut Transport) {
            match self {
                Self::Screened(last) => delay::script_path(transport, last),
                Self::PrincipalPulse => transport.replies[2] = Some(BACKWARD_PULSE),
                Self::MeasuredPulse => transport.replies[2] = Some(FORWARD_PULSE),
                Self::Missing(gap) => gap.configure(transport),
                Self::TerminalSend(_)
                | Self::Wall(_)
                | Self::TerminalWall(_)
                | Self::Original
                | Self::ChangedPeer
                | Self::NegotiatedPort(_)
                | Self::Reacquisition
                | Self::ThirdPulse => {
                    if let Some(gap) = trial.missing_stamp() {
                        gap.configure_position(index, transport);
                    }
                }
            }
        }

        /// Override only the chosen clock input on this unpublished script.
        /// Keep the ordinary captures on every other trial.
        fn script_clocks(self, transport: &mut Transport) {
            match self {
                Self::TerminalSend(at) => transport.final_send = Some(at),
                Self::Wall(wall) => transport.fixed_utc = [Some(wall); 3],
                Self::TerminalWall(wall) => transport.fixed_utc[2] = Some(wall),
                Self::Original
                | Self::ChangedPeer
                | Self::NegotiatedPort(_)
                | Self::Screened(_)
                | Self::Reacquisition
                | Self::ThirdPulse
                | Self::MeasuredPulse
                | Self::PrincipalPulse
                | Self::Missing(_) => {}
            }
        }
    }

    /// Submit the selected operation with one admitted provider and the original deadline.
    /// # Errors
    /// Preserve reservation and launch refusals.
    /// # Panics
    /// Reject a renewed deadline, changed preparation instant or
    /// a third position in a reversed two-source trial.
    fn submit_pass_member(
        reservation: SubmissionReservation,
        selection: ProtectedRequests,
        (admission, witness): (&'static ProcessAdmission, Arc<OnceLock<Weak<()>>>),
        source: SourceHandle,
        (index, trial, replies): (usize, PassTrial, PassReplies),
        (ordinary, utc): (Case, Option<SystemTime>),
        cutoff: Instant,
    ) -> Result<SubmittedJob, SubmitError> {
        let trial: PassTrial = trial.acquisition();
        let case: Case = if trial == PassTrial::Partial && index == 1 {
            Case::Read
        } else {
            ordinary
        };
        reservation.submit_selected_fixture(
            selection,
            admission,
            component_provider,
            move |config: &Config,
                  provider: &ProviderScope<'_>,
                  control: Control,
                  writer: FirstReceiptWriter<'_>|
                  -> Operation {
                let current: Weak<()> = provider.retirement_witness();
                let first: &Weak<()> = witness.get_or_init(|| Weak::clone(&current));
                assert!(Weak::ptr_eq(first, &current));
                assert_eq!(current.strong_count(), 1);
                assert_eq!(control.expiry, cutoff);
                if let Some(origin) = config.fixture_origin {
                    assert_eq!(control.origin, origin);
                }
                let port: u16 = match replies {
                    PassReplies::NegotiatedPort(value) => value,
                    _ => 123,
                };
                let peer: SocketAddr = SocketAddr::new(config.peer.ip(), port);
                let mut transport: Transport = Transport::scripted(
                    case,
                    source,
                    None,
                    peer,
                    Arc::new(Witness::default()),
                    utc,
                );
                replies.script_clocks(&mut transport);
                transport.later_peer = if replies == PassReplies::ChangedPeer {
                    index < 2
                } else {
                    index == 3 || (trial == PassTrial::Split && index == 2)
                };
                if let PassTrial::Ranked {
                    preferred,
                    calculation,
                    ..
                } = trial
                {
                    let pulse: bool = matches!(
                        calculation,
                        PassCalculation::OutsideCalendar
                            | PassCalculation::Pulses
                            | PassCalculation::Filter
                    );
                    transport.replies[2] = if calculation == PassCalculation::ReversedSupport {
                        Some([BACKWARD_PULSE, FORWARD_PULSE][index])
                    } else if pulse && (index == 0 || replies == PassReplies::ThirdPulse) {
                        Some(FORWARD_PULSE)
                    } else if pulse && index == 1 {
                        Some(BACKWARD_PULSE)
                    } else if index == preferred {
                        Some(LOWER_STRATUM_REPLY)
                    } else if preferred == 1 && index == 2 {
                        Some(NONVOTING_REPLY)
                    } else {
                        None
                    };
                } else if matches!(
                    trial,
                    PassTrial::Opening {
                        request: OpeningRequest::Ranked(_) | OpeningRequest::Support(_),
                        ..
                    }
                ) {
                    // Keep nonzero rate dispersion on each measured supporter
                    // in the five-position pair, including a returning zero.
                    transport.replies[2] = match index {
                        0 | 4
                            if replies == PassReplies::Reacquisition
                                && (index != 0 || trial.missing_stamp().is_none()) =>
                        {
                            Some(FORWARD_PULSE)
                        }
                        1 | 5 => Some(FORWARD_PULSE),
                        2 => Some(BACKWARD_PULSE),
                        _ => None,
                    };
                }
                replies.script_reply(trial, index, &mut transport);
                drive_successor_fixture(config, provider, control, &mut transport, writer)
            },
            Hooks::none(),
        )
    }

    /// Run the actual pass on one worker and one process admission, changing
    /// only the observer, transport and physical mapping inputs.
    /// # Errors
    /// Preserve setup, transport ownership and unexpected report failures.
    /// # Panics
    /// Detect renewal, skipped sources, extra submissions and unretired work.
    fn collect_pass(
        authority: &SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
        common: &Arc<HistoryClock>,
        trial: PassTrial,
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
    ) -> Result<crate::ManagedProtectedCatalogueReport, Failure> {
        collect_with_decision(
            authority,
            positions,
            common,
            trial,
            owners,
            PassDecision::CollectionOnly,
        )
    }

    /// Floor one original midpoint to the preceding whole nanosecond.
    /// Return no instant for a lost, reversed or unrepresentable capture.
    fn pass_midpoint(epoch: &PassEpoch) -> Option<Instant> {
        let [send, _, receive]: [SoftwareClock; 3] = epoch.terminal.upgrade()?.history().captures();
        let start: Instant = send.monotonic();
        let span: Duration = receive.monotonic().checked_duration_since(start)?;
        start.checked_add(span / 2)
    }

    /// Derive the last integral closing instant from the original captures.
    /// Integer division floors a half-nanosecond midpoint. The next whole
    /// nanosecond is late even when the exact boundary is fractional.
    /// Return no instant for an empty, lost, reversed or unrepresentable input.
    fn last_projection_instant(epochs: &[PassEpoch]) -> Option<Instant> {
        let mut earliest: Option<Instant> = None;
        for epoch in epochs {
            let midpoint: Instant = pass_midpoint(epoch)?;
            earliest = Some(earliest.map_or(midpoint, |prior: Instant| prior.min(midpoint)));
        }
        earliest?.checked_add(Duration::from_millis(500))
    }

    /// Script only the final historical view. The lifetime controls derive their
    /// edge from captures independently of Core's checked projection.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Readback {
        /// Exact duration after the final close.
        Elapsed(Duration),
        /// Last supported projection tick, inclusive.
        Last,
        /// First unsupported projection tick.
        Expired,
        /// Exact exclusive work limit.
        Deadline,
        /// Age from valid accounting to the last usable projection tick.
        ReturnLast,
        /// Only the report handoff misses the projection horizon.
        ReturnExpired,
        /// Only the report handoff reaches the worker cutoff.
        ReturnDeadline,
        /// Projection is still good, but handoff regresses one tick.
        Reversed,
        /// Withdraw a renewed mapping after releasing the closing authority.
        Revoke,
    }

    /// Carry a provider across a preliminary collection only when that
    /// invocation borrows its worker. The final invocation owns retirement.
    struct PassWorker<Owner> {
        slot: &'static WorkerSlot,
        admission: &'static ProcessAdmission,
        owner: Owner,
        witness: Arc<OnceLock<Weak<()>>>,
        retained: bool,
    }

    impl PassWorker<ManagedWorker> {
        /// Start with one empty provider and one independent lifetime witness.
        fn new((slot, admission): (&'static WorkerSlot, &'static ProcessAdmission)) -> Self {
            Self {
                slot,
                admission,
                owner: ManagedWorker::new(slot),
                witness: Arc::new(OnceLock::new()),
                retained: false,
            }
        }

        /// Keep the same provider and witness for a later invocation after
        /// the preliminary jobs and their own observer have retired.
        fn lend(&self) -> PassWorker<&ManagedWorker> {
            PassWorker {
                slot: self.slot,
                admission: self.admission,
                owner: &self.owner,
                witness: Arc::clone(&self.witness),
                retained: true,
            }
        }
    }

    /// Independent observations and scripted inputs shared by the pass callbacks.
    struct PassProbe<'a> {
        /// Original suppliers observed independently of the published rows.
        issuers: &'a [Arc<HistoryMappingOwner>],
        /// Original catalogue and order, including any nonrepresentative.
        authority: &'a SourcePolicyAuthority,
        /// Complete population checked before dispatch.
        positions: &'a [SourceConfigurationSnapshot],
        /// Controlled acquisition outcome.
        trial: PassTrial,
        /// Single change under test at the closing decision.
        decision: PassDecision,
        /// Enable the optional model only for the additional ordered trials.
        frequency: bool,
        /// Reissue both leases from the same path owners only for filtered renewal.
        shared_issuers: bool,
        /// Expected emission frames, never read back from the supplier.
        expected_clock: forecast::ExpectedClock,
        /// Optional transposition between the first pass and ordered renewal.
        transpose_absence: Option<usize>,
        /// Supply the actual first renewal's issuers when requesting the
        /// final measurement turn under this same worker and chart.
        confirmation: Option<&'a [Arc<HistoryMappingOwner>]>,
        /// Override the actual remote port on only the first renewed association.
        renewed_port: Option<u16>,
        /// Preferred terminal stratum in a scored opening and its renewal.
        principal_pulse: Option<usize>,
        /// Exact last packet in the two-pass cutoff comparison only.
        final_send: Option<Instant>,
        /// Authenticated wall inputs for two positions in up to three passes.
        pass_walls: Option<[SystemTime; 6]>,
        /// Exclusive invocation deadline shared by every job.
        cutoff: Instant,
        /// Actual observer supplied to registration.
        observer: OnceLock<Arc<PowerTarget>>,
        /// Projection read before reacquiring authority.
        projected: Cell<Option<Instant>>,
        /// Reached the end of the numerical calculation once.
        prepared: Cell<bool>,
        /// Closing reading while the original locks are held.
        checked: Cell<Option<Instant>>,
        /// Independent publication edge relative to the final close only.
        accounting: Option<Readback>,
        /// Independent retirement result after a completed renewal.
        close_error: Option<NonZeroU32>,
        /// Projection limit of the current guarded roster, from the raw receipts.
        last_publication: Cell<Option<Instant>>,
    }

    impl<'a> PassProbe<'a> {
        /// Distinguish an expired measured opening from a vacant slot.
        fn retained_opening(&self) -> bool {
            matches!(
                self.trial.missing_stamp(),
                Some(MissingStamp::Retained { .. })
            )
        }

        /// Borrow exactly the fixtures that should have histories at projection.
        fn measured(&self) -> &[SourceConfigurationSnapshot] {
            match self.trial.missing_stamp() {
                Some(
                    MissingStamp::PreviousFit
                    | MissingStamp::At(_)
                    | MissingStamp::AcrossCatalogue(_)
                    | MissingStamp::Retained { .. },
                )
                | None => self.positions,
                Some(_) => &self.positions[1..],
            }
        }

        /// Observe one bounded request and its original suppliers on a fresh chart.
        fn new(
            authority: &'a SourcePolicyAuthority,
            positions: &'a [SourceConfigurationSnapshot],
            issuers: &'a [Arc<HistoryMappingOwner>],
            trial: PassTrial,
            decision: PassDecision,
            cutoff: Instant,
        ) -> Self {
            Self {
                issuers,
                authority,
                positions,
                trial,
                decision,
                frequency: false,
                shared_issuers: false,
                expected_clock: forecast::ExpectedClock::Original,
                transpose_absence: None,
                confirmation: None,
                renewed_port: None,
                principal_pulse: None,
                final_send: None,
                pass_walls: None,
                cutoff,
                observer: OnceLock::new(),
                projected: Cell::new(None),
                checked: Cell::new(None),
                accounting: None,
                close_error: None,
                last_publication: Cell::new(None),
                prepared: Cell::new(false),
            }
        }

        /// Change one issuer after staging. Only the contention case returns a held lock.
        /// # Panics
        /// Every change must use an unlocked original. Identical reissue must leave
        /// the supplier available for a new lease under a different revision.
        fn change_mapping(&self, reissue: Option<HistoryMapping>) -> Option<impl Drop + 'a> {
            assert!(
                self.issuers
                    .iter()
                    .all(|issuer: &Arc<HistoryMappingOwner>| !issuer.gate_is_held())
            );
            match self.decision {
                PassDecision::WithdrawMapping(index) => {
                    assert_eq!(self.issuers[index].replace(None), Ok(()));
                }
                PassDecision::ReissueMapping => {
                    assert_eq!(self.issuers[2].replace(None), Ok(()));
                    assert!(reissue.is_some());
                    assert_eq!(self.issuers[2].replace(reissue), Ok(()));
                    assert!(self.issuers[2].lease().is_some());
                }
                PassDecision::DisputedMapping => assert_eq!(self.issuers[2].replace(None), Ok(())),
                PassDecision::BusyMapping => {
                    let held = self
                        .issuers
                        .last()
                        .and_then(|issuer: &Arc<HistoryMappingOwner>| issuer.hold_for_test());
                    assert!(held.is_some());
                    return held;
                }
                _ => {}
            }
            None
        }

        /// Change the last policy after optional loss of the first mapping.
        /// # Panics
        /// Both changes must take effect before the caller resumes the check.
        fn restrict_last(&self) {
            if self.decision == PassDecision::RestrictedWithdrawn {
                assert_eq!(self.issuers[0].replace(None), Ok(()));
            }
            assert_eq!(
                self.authority.source(3).and_then(|source: SourceHandle| {
                    super::persistent_source::restrict_at_publication(
                        &source,
                        SocketAddr::from(([127, 0, 0, 4], 123)),
                    )
                }),
                Ok(())
            );
        }

        /// Disturb the original observer or last source once, after the
        /// final job and before the actual closing guards. Retain contention
        /// until the consumer returns.
        /// # Panics
        /// Require delivery to that observer and acquisition of any selected gate.
        fn challenge_close<'pass>(
            &'pass self,
            target: &'pass PowerTarget,
        ) -> (
            Option<impl Drop + 'pass>,
            Option<crate::source_policy::PolicyGuard<'pass>>,
        ) {
            use crate::nts_ke_experiment::power_target::PowerEvent;
            assert!(!target.receiving_gate_is_held());
            match self.decision {
                PassDecision::Resume => {
                    assert!(target.deliver(PowerEvent::AutomaticResume).is_ok());
                }
                PassDecision::BusyPower => {
                    let held = target.lock_after_pass().ok();
                    assert!(held.is_some());
                    return (held, None);
                }
                PassDecision::BusyPolicy => {
                    let held: Option<crate::source_policy::PolicyGuard<'_>> =
                        self.authority.catalogue_policy().ok();
                    assert!(held.is_some());
                    return (None, held);
                }
                PassDecision::Restricted | PassDecision::RestrictedWithdrawn => {
                    self.restrict_last();
                }
                _ => {}
            }
            (None, None)
        }

        /// Observe all actual slots and suppliers again after the caller has released custody.
        /// # Errors
        /// Preserve failure to read the same original histories at the original instant.
        /// # Panics
        /// Fail on a retained issuer, changed source epoch or lost historical comparison.
        fn check_retained(
            &self,
            report: &crate::ManagedProtectedCatalogueReport,
            original: Option<&[PassEpoch]>,
        ) -> Result<(), Failure> {
            let decision: PassDecision = self.decision;
            assert!(
                self.observer
                    .get()
                    .is_some_and(|target: &Arc<PowerTarget>| target.prepare().is_ok())
            );
            for owner in self.issuers {
                assert_eq!(Arc::strong_count(owner), 1, "{decision:?}");
                assert!(!owner.gate_is_held());
            }
            assert_eq!(
                original.is_some(),
                self.projected.get().is_some() && !self.trial.missing_fit(),
                "original committed population at projection for {decision:?}"
            );
            if let Some(epochs) = original {
                check_epoch_prefix(epochs, &pass_epochs(self.authority, self.measured())?, 0);
            }
            if self.trial.missing_stamp().is_some() && decision != PassDecision::CollectionOnly {
                let request: crate::nts_ke_experiment::managed_preview::CatalogueComparison =
                    decision.request(self.trial)?.ok_or(Failure::Control)?;
                let at: Instant = self.projected.get().ok_or(Failure::Control)?;
                assert_eq!(
                    report.compare_operators_at(
                        self.authority,
                        at,
                        request.horizon,
                        request.quorum
                    ),
                    Err(crate::ProtectedHistoryError::Policy(
                        SourcePolicyError::Stale
                    ))
                );
                return Ok(());
            }
            if matches!(
                report.operator_decision(),
                Some(Err(crate::ProtectedHistoryError::MappingWithdrawn))
            ) {
                let request: crate::nts_ke_experiment::managed_preview::CatalogueComparison =
                    decision.request(self.trial)?.ok_or(Failure::Control)?;
                let at: Instant = self.projected.get().ok_or(Failure::Control)?;
                let replay: Result<
                    crate::ProtectedHistoryComparison,
                    crate::ProtectedHistoryError,
                > = report.compare_operators_at(
                    self.authority,
                    at,
                    request.horizon,
                    request.quorum,
                );
                if let PassTrial::Opening { expired, .. } = self.trial
                    && !expired.is_empty()
                {
                    assert_eq!(
                        replay,
                        Err(crate::ProtectedHistoryError::Core(
                            time_core::FixtureConditionedError::Expired
                        ))
                    );
                    return Ok(());
                }
                let historical: crate::ProtectedHistoryComparison =
                    replay.map_err(|_: crate::ProtectedHistoryError| Failure::Control)?;
                assert_eq!(
                    historical.has_common_tick(),
                    decision != PassDecision::DisputedMapping
                );
            }
            Ok(())
        }

        /// Set projection relative to B's actual midpoint, before taking locks.
        /// Return no reading for missing, contended or unrepresentable origins.
        /// # Panics
        /// Require all four original rows to be current for the full trial.
        /// Check the independent header-derived inputs for the unique crossing.
        fn distance_projection(&self, epochs: &[PassEpoch]) -> Option<Instant> {
            use time_domain::MonotonicNs;
            let midpoint: Instant = pass_midpoint(epochs.get(1)?)?;
            let early: Instant = midpoint.checked_add(Duration::from_millis(250))?;
            let late: Instant = midpoint.checked_add(Duration::from_millis(750))?;
            assert_eq!((self.positions.len(), epochs.len()), (4, 4));
            assert!(late < self.cutoff);
            for (index, (position, epoch)) in self.positions.iter().zip(epochs).enumerate() {
                let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> =
                    self.authority.history_slot(position).ok()?;
                let start: MonotonicNs = slot.comparison_time(early).ok()?;
                let end: MonotonicNs = slot.comparison_time(late).ok()?;
                assert!(slot.floor()? <= early && epoch.published <= start);
                for (received, through) in epoch.timing {
                    assert!(received <= start && through >= end);
                }
                assert!(pass_midpoint(epoch)?.checked_add(Duration::from_secs(2))? > late);
                let [delay, dispersion, skew]: [f64; 3] = epoch.root_terms.map(f64::from_bits);
                assert_eq!(skew.to_bits(), (1.0_f64 / 1_048_576.0).to_bits());
                if index == 1 {
                    // |server span| / 2 + 8 / 2 + 1 / 256 + 17. At either
                    // midpoint parity, the outward upper is 6 ulps under at
                    // 250 ms and 10 over at 750 ms, including interval widening.
                    assert_eq!((delay + dispersion).to_bits(), 0x41a1_1111_3b13_1111);
                } else {
                    assert!(
                        delay + dispersion + 2.0 * skew + 0.5
                            < f64::from_bits(0x41a1_1111_3b13_1121)
                    );
                }
            }
            Some(if self.decision == PassDecision::DistanceEarly {
                late
            } else {
                early
            })
        }

        /// Observe the original suppliers, observer, policy and slots at the actual close.
        /// # Panics
        /// Require the entire population to be locked together after staging, exactly once.
        fn assert_closing_custody(&self) {
            assert_eq!(self.issuers.len(), self.positions.len());
            assert!(
                self.issuers
                    .iter()
                    .all(|issuer: &Arc<HistoryMappingOwner>| issuer.gate_is_held())
            );
            assert!(
                self.projected.get().is_some()
                    && self.prepared.get()
                    && self.checked.get().is_none()
            );
            self.assert_population_gates();
        }

        /// Check independent power, policy and all history owners during the
        /// decision. The caller checks the exact expected set of mapping owners.
        /// # Panics
        /// Any missing guard would allow a late change to this population.
        fn assert_population_gates(&self) {
            assert!(
                self.observer
                    .get()
                    .is_some_and(|target: &Arc<PowerTarget>| target.receiving_gate_is_held())
            );
            assert_eq!(
                self.authority.catalogue_policy().err(),
                Some(crate::ProtectedHistoryError::Policy(
                    SourcePolicyError::Contended
                ))
            );
            assert!(
                self.positions
                    .iter()
                    .all(|member: &SourceConfigurationSnapshot| self
                        .authority
                        .history_slot(member)
                        .err()
                        == Some(SourcePolicyError::Contended))
            );
        }

        /// Isolate invocation replacement from advancement of the read floor.
        /// # Panics
        /// Require exclusive original custody and the selected intervening event.
        fn abandon_successor(&self, now: Instant) {
            use crate::nts_ke_experiment::SourceHistory;
            use std::sync::MutexGuard;
            if self.trial.missing_stamp() == Some(MissingStamp::AbandonedSuccessor)
                || self.decision == PassDecision::Superseded
            {
                let first: &SourceConfigurationSnapshot = &self.positions[0];
                assert!(self.authority.history_slot(first).is_ok_and(
                    |mut slot: MutexGuard<'_, SourceHistory>| -> bool {
                        let floor: Option<Instant> = slot.floor();
                        // No new read or write, only loss of the original invocation.
                        slot.begin(first).is_ok() && floor.is_some() && slot.floor() == floor
                    }
                ));
            }
            if self.decision == PassDecision::BeforeFloor && self.trial != PassTrial::Unmapped {
                // A newer abandoned attempt advances only one slot,
                // even when its original inputs already expired.
                let (index, start): (usize, Instant) = match self.trial {
                    PassTrial::Opening {
                        at,
                        expired: [first, ..],
                        ..
                    } => (*first, at),
                    _ => (3, now),
                };
                self.advance_floor(index, start);
            }
        }

        /// Charge one invocation and observe the next nanosecond without
        /// replacing the committed series. Release the slot before comparison.
        /// # Panics
        /// Require the selected slot and the exact later processing time.
        fn advance_floor(&self, index: usize, at: Instant) {
            use crate::nts_ke_experiment::{SourceAttempt, SourceHistory};
            let position: &SourceConfigurationSnapshot = &self.positions[index];
            assert!(self.authority.history_slot(position).is_ok_and(
                |mut owner: std::sync::MutexGuard<'_, SourceHistory>| -> bool {
                    let Some(later) = at.checked_add(Duration::from_nanos(1)) else {
                        return false;
                    };
                    owner
                        .begin(position)
                        .is_ok_and(|mut attempt: SourceAttempt<'_>| -> bool {
                            attempt.observe(later).is_ok()
                        })
                        && owner.floor() == Some(later)
                },
            ));
        }

        /// Use the last real processing floor at or one tick before the
        /// decision boundary. An inaccessible floor fails the read premise.
        fn unmapped_projection(&self) -> Option<Instant> {
            let floor: Instant = self
                .authority
                .history_slot(&self.positions[3])
                .ok()?
                .floor()?;
            if self.decision == PassDecision::BeforeFloor {
                floor.checked_sub(Duration::from_nanos(1))
            } else {
                Some(floor)
            }
        }

        /// Return a single scripted instant at the actual acquisition boundary.
        /// # Panics
        /// Fail on changed read order, a missing lock or a failed test premise.
        fn read(
            &self,
            edge: crate::nts_ke_experiment::managed_preview::CatalogueRead,
            original: &mut Option<Vec<PassEpoch>>,
            held_history: &mut Option<
                std::sync::MutexGuard<'a, crate::nts_ke_experiment::SourceHistory>,
            >,
        ) -> Instant {
            use crate::nts_ke_experiment::managed_preview::CatalogueRead;
            let now: Instant = Instant::now();
            match edge {
                CatalogueRead::Accounting | CatalogueRead::Handoff | CatalogueRead::Released => {
                    self.assert_population_gates();
                    now
                }
                CatalogueRead::Projection => {
                    assert!(self.projected.get().is_none() && !self.prepared.get());
                    if !self.trial.missing_fit() {
                        *original = pass_epochs(self.authority, self.measured()).ok();
                    }
                    self.abandon_successor(now);
                    if self.decision == PassDecision::BusyHistory {
                        *held_history = self.authority.history_slot(&self.positions[3]).ok();
                        assert!(held_history.is_some());
                    }
                    let projection: Option<Instant> = match self.decision {
                        PassDecision::BeforeFloor | PassDecision::FinalAttempt
                            if self.trial == PassTrial::Unmapped =>
                        {
                            self.unmapped_projection()
                        }
                        PassDecision::DistanceEarly
                        | PassDecision::DistanceAtClose
                        | PassDecision::DistanceWithin => original
                            .as_deref()
                            .and_then(|epochs: &[PassEpoch]| self.distance_projection(epochs)),
                        _ => match self.trial {
                            PassTrial::Opening { at, .. } => Some(at),
                            _ => Some(now),
                        },
                    };
                    assert!(projection.is_some());
                    self.projected.set(projection);
                    projection.unwrap_or(now)
                }
                CatalogueRead::Closing => {
                    if self.trial == PassTrial::Unmapped {
                        assert!(self.issuers.is_empty() && !self.prepared.get());
                        assert!(self.projected.get().is_some() && self.checked.get().is_none());
                        self.assert_population_gates();
                    } else {
                        self.assert_closing_custody();
                    }
                    let tick: Duration = Duration::from_nanos(1);
                    let time: Option<Instant> = match (self.decision, self.trial) {
                        (
                            PassDecision::Expired,
                            PassTrial::Opening {
                                at,
                                last_valid: Some(_),
                                ..
                            },
                        ) => at.checked_add(tick),
                        (_, PassTrial::Opening { at, .. }) => Some(at),
                        (PassDecision::AtCutoff, _) => Some(self.cutoff),
                        (PassDecision::DistanceWithin | PassDecision::FinalAttempt, _) => {
                            self.projected.get()
                        }
                        (PassDecision::DistanceAtClose, _) => self
                            .projected
                            .get()
                            .and_then(|at: Instant| at.checked_add(Duration::from_millis(500))),
                        (PassDecision::BeforeCutoff, _) => self.cutoff.checked_sub(tick),
                        (PassDecision::Reverse, _) => self
                            .projected
                            .get()
                            .and_then(|at: Instant| at.checked_sub(tick)),
                        (PassDecision::AtHorizon, _) => {
                            original.as_deref().and_then(last_projection_instant)
                        }
                        (PassDecision::PastHorizon, _) => original
                            .as_deref()
                            .and_then(last_projection_instant)
                            .and_then(|at: Instant| at.checked_add(tick)),
                        (PassDecision::LastValid, PassTrial::EarlierEnd(end)) => {
                            end.checked_sub(tick)
                        }
                        (
                            PassDecision::Expired,
                            PassTrial::EarlierEnd(end) | PassTrial::Ranked { end: Some(end), .. },
                        ) => Some(end),
                        _ => Some(now),
                    };
                    assert!(time.is_some());
                    self.checked.set(time);
                    time.unwrap_or(now)
                }
            }
        }

        /// Carry the first job's floor into the second preparation or deliver
        /// the scripted idle event between the two real reservations.
        /// # Panics
        /// Fail on a missing observation, overflow or failed delivery.
        fn prepare_second(&self, config: &mut Config) {
            use crate::nts_ke_experiment::power_target::PowerEvent;
            if matches!(self.trial, PassTrial::BeforeFloor | PassTrial::Complete) {
                let floor: Option<Instant> = self
                    .authority
                    .history_slot(&self.positions[0])
                    .ok()
                    .and_then(|owner| owner.floor());
                config.fixture_origin = if self.trial == PassTrial::BeforeFloor {
                    floor.and_then(|time: Instant| time.checked_sub(Duration::from_nanos(1)))
                } else {
                    floor
                };
                assert!(config.fixture_origin.is_some());
            }
            if self.trial == PassTrial::IdleResume {
                assert!(
                    self.observer
                        .get()
                        .is_some_and(|target: &Arc<PowerTarget>| {
                            target.deliver(PowerEvent::AutomaticResume).is_ok()
                        })
                );
            }
        }
    }

    /// Vary one input of the incremental comparison. Earlier decisions are
    /// observable even when a later intermediate population is refused.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum RefreshTrial {
        Equal,
        Unanimous,
        /// Three agreeing representatives, the last still on its first series.
        ThirdWitness,
        /// Close exactly at the original model's exclusive age limit.
        ModelExpiry(usize),
        /// Complete the final comparison one nanosecond before that limit.
        ModelLast,
        /// A superseded issuer loses authority after both replacements.
        RetireOriginal,
        /// Only the first renewal moves to the dissenting calendar.
        LostWitness,
        BeforeFloor,
        LastValid(Instant),
        Expired(Instant),
        FirstWithdrawn,
        RetainedWithdrawn,
        RenewedWithdrawn,
        Missing,
        Restricted,
    }

    /// Vary exactly one edge of the repeated acquisition.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum ReturnTrial {
        Equal,
        Reversed,
        Cutoff,
        IdleResume,
        Restricted,
        Unmapped,
        Mixed,
        Missing,
        FinalRefusal,
        FirstWithdrawn,
        SecondWithdrawn,
        Interrupted,
        Disagreement,
        CommittedCollection,
        /// The second independent pass uses its own authenticated inputs.
        Reacquire(PassTrial),
        Refresh(RefreshTrial),
    }

    impl PassProbe<'_> {
        /// Count slots independently of global submissions. Install each lease once.
        /// # Panics
        /// Reject an extra job, a provider change, a missed close or a live
        /// supplier outside its required lifetime.
        fn prepare_position(
            &self,
            (slot, witness): (&'static WorkerSlot, &OnceLock<Weak<()>>),
            leases: &mut [Option<HistoryMappingLease>],
            (sent, index): (usize, usize),
            trial: Option<ReturnTrial>,
            config: &mut Config,
        ) {
            let count: usize = self.positions.len();
            assert!(index < count);
            let successor: bool = sent >= count;
            let confirming: bool = sent >= 2 * count;
            if confirming {
                assert!(self.confirmation.is_some());
                assert_eq!(trial, Some(ReturnTrial::Refresh(RefreshTrial::Equal)));
                assert_eq!(sent, 2 * count + index);
            } else if successor {
                assert!(trial.is_some());
                assert_eq!(sent, count + index);
            } else {
                assert_eq!(sent, index);
            }
            if sent != 0 {
                assert_eq!(
                    slot.observer().poll_until(self.cutoff),
                    super::Observation::Taken
                );
                assert_eq!(witness.get().map(Weak::strong_count), Some(1));
            }
            config.fixture_pair_mapping = leases[sent].take();
            if confirming && index == 0 {
                assert!(
                    self.issuers
                        .iter()
                        .all(|owner: &Arc<HistoryMappingOwner>| -> bool {
                            Arc::strong_count(owner) == 1
                        })
                );
                assert!(self.confirmation.is_some_and(
                    |owners: &[Arc<HistoryMappingOwner>]| -> bool {
                        owners.len() == count
                            && owners
                                .iter()
                                .all(|owner: &Arc<HistoryMappingOwner>| -> bool {
                                    Arc::strong_count(owner) == 2
                                })
                    }
                ));
                self.set_origin(config, count - 1, false);
                // The due-poll case projects a later closing time. Keep the
                // real worker clock at or after that exact scripted origin.
                assert_eq!(
                    config
                        .fixture_origin
                        .map(super::persistent_source::await_processing_floor),
                    Some(Ok(()))
                );
            } else if successor && index == 0 {
                self.prepare_return(trial, config);
            } else if successor
                && index == 1
                && let Some(ReturnTrial::Refresh(
                    edge @ (RefreshTrial::Equal | RefreshTrial::BeforeFloor),
                )) = trial
            {
                self.set_origin(config, 0, edge != RefreshTrial::Equal);
            } else if successor
                && index == 1
                && matches!(
                    trial,
                    Some(ReturnTrial::Refresh(RefreshTrial::LastValid(_)))
                )
            {
                // End this trial at its next preparation. Do not mix a future
                // synthetic expiry with the live startup clock.
                config.fixture_origin = Some(self.cutoff);
            } else if index == 1 {
                self.prepare_second(config);
            }
        }

        /// Isolate the decision's later floor from the last individual job.
        /// # Panics
        /// Even the deliberately early origin must follow that job's floor.
        fn set_origin(&self, config: &mut Config, previous: usize, reversed: bool) {
            let close: Option<Instant> = self.checked.get();
            config.fixture_origin = if reversed {
                close.and_then(|at: Instant| at.checked_sub(Duration::from_nanos(1)))
            } else {
                close
            };
            let floor: Option<Instant> = self
                .authority
                .history_slot(&self.positions[previous])
                .ok()
                .and_then(|owner| owner.floor());
            assert!(
                floor
                    .zip(config.fixture_origin)
                    .is_some_and(|(prior, origin): (Instant, Instant)| prior < origin)
            );
        }

        /// Place the next origin precisely at a checked boundary or withdraw
        /// authority after this position's initial configuration capture.
        /// # Panics
        /// Reject a lost preceding observation, prior lease or missed injection.
        fn prepare_return(&self, trial: Option<ReturnTrial>, config: &mut Config) {
            use crate::nts_ke_experiment::power_target::PowerEvent;
            // While renewing, the original catalogue still holds a revision.
            // A second lease also retains each deliberately shared issuer.
            let refresh: bool = matches!(trial, Some(ReturnTrial::Refresh(_)));
            assert!(!self.shared_issuers || refresh);
            let references: usize = 1 + usize::from(refresh) + usize::from(self.shared_issuers);
            assert!(
                self.issuers
                    .iter()
                    .all(|owner: &Arc<HistoryMappingOwner>| Arc::strong_count(owner) == references)
            );
            match trial {
                Some(ReturnTrial::Reversed | ReturnTrial::Equal) => {
                    self.set_origin(
                        config,
                        self.positions.len() - 1,
                        trial == Some(ReturnTrial::Reversed),
                    );
                }
                Some(ReturnTrial::Cutoff) => config.fixture_origin = Some(self.cutoff),
                Some(ReturnTrial::IdleResume) => assert!(self.observer.get().is_some_and(
                    |target: &Arc<PowerTarget>| target.deliver(PowerEvent::AutomaticResume).is_ok()
                )),
                Some(ReturnTrial::Restricted) => self.restrict_last(),
                _ => {}
            }
        }

        /// Select controlled wall readings without changing any transport
        /// clock in the original acquisition unless a full script requests it.
        /// # Panics
        /// A script must cover the declared population and this submission.
        fn wall_input(&self, submitted: usize) -> Option<PassReplies> {
            let count: usize = self.positions.len();
            if submitted >= count
                && let PassDecision::PollGrowth { terminal, .. } = self.decision
            {
                return Some(PassReplies::TerminalWall(terminal));
            }
            let walls: &[SystemTime; 6] = self.pass_walls.as_ref()?;
            assert_eq!(3 * count, walls.len());
            Some(PassReplies::Wall(walls[submitted]))
        }

        /// Map the lifetime count to the position of this actual submission.
        /// # Errors
        /// Reject an unavailable earlier epoch for a relative terminal send.
        /// # Panics
        /// A reversed successor must never reach submission, even on a retired slot.
        fn submission_position(
            &self,
            submitted: usize,
            repeat: Option<ReturnTrial>,
        ) -> Result<(usize, PassTrial, PassReplies), SubmitError> {
            let count: usize = self.positions.len();
            let confirming: bool = submitted >= 2 * count;
            let total: usize = if confirming {
                assert!(self.confirmation.is_some() && submitted < 3 * count);
                submitted - count
            } else {
                submitted
            };
            let index: usize = if total >= count {
                assert_ne!(
                    repeat,
                    Some(ReturnTrial::Reversed),
                    "submitted a job before the previous decision"
                );
                total - count
            } else {
                total
            };
            if let Some(ReturnTrial::Reacquire(next)) = repeat {
                let selected: PassTrial = if total < count { self.trial } else { next };
                return Ok((index, selected, PassReplies::Reacquisition));
            }
            if matches!(repeat, Some(ReturnTrial::Refresh(_)))
                && let PassTrial::Opening { missing, .. } = self.trial
            {
                // Keep the same dissenting fourth source. Select the gap on
                // the original triplet, on a replacement, or on both.
                let replies: PassReplies = match missing {
                    Some(gap)
                        if index == gap.renewal_position()
                            && (gap == MissingStamp::Every
                                || (total >= count)
                                    == matches!(
                                        gap,
                                        MissingStamp::PreviousFit | MissingStamp::At(_)
                                    )) =>
                    {
                        PassReplies::Missing(gap)
                    }
                    _ if self.principal_pulse == Some(index) => PassReplies::PrincipalPulse,
                    _ if index != 3
                        && matches!(
                            self.trial,
                            PassTrial::Opening {
                                request: OpeningRequest::Ranked(_),
                                ..
                            }
                        ) =>
                    {
                        PassReplies::MeasuredPulse
                    }
                    _ => PassReplies::Original,
                };
                return Ok((index, PassTrial::Complete, replies));
            }
            let current: PassTrial = if matches!(repeat, Some(ReturnTrial::Refresh(_))) {
                assert!(
                    index != 1
                        || total < count
                        || !matches!(
                            repeat,
                            Some(ReturnTrial::Refresh(
                                RefreshTrial::BeforeFloor | RefreshTrial::LastValid(_)
                            ))
                        )
                );
                match self.trial {
                    ranked @ PassTrial::Ranked { .. } => ranked,
                    _ => PassTrial::Complete,
                }
            } else if total >= count && repeat == Some(ReturnTrial::Interrupted) {
                PassTrial::Partial
            } else {
                self.trial
            };
            let change_peer: bool = total >= count
                && match repeat {
                    Some(ReturnTrial::Refresh(RefreshTrial::LostWitness)) => index == 0,
                    Some(ReturnTrial::Refresh(_)) => !matches!(current, PassTrial::Ranked { .. }),
                    _ => false,
                };
            let replies: PassReplies = if total == count
                && let Some(port) = self.renewed_port
            {
                PassReplies::NegotiatedPort(port)
            } else if index + 1 == count
                && let Some(at) = poll::terminal_send(self, total < count)?
            {
                PassReplies::TerminalSend(at)
            } else if let Some(wall) = self.wall_input(submitted) {
                wall
            } else if change_peer {
                PassReplies::ChangedPeer
            } else if index == 2 && repeat == Some(ReturnTrial::Refresh(RefreshTrial::ThirdWitness))
            {
                PassReplies::ThirdPulse
            } else {
                PassReplies::Original
            };
            Ok((index, current, replies))
        }

        /// Reject numerical work outside the declared acquisition boundaries.
        /// # Panics
        /// Closing reads require a complete initial population and live observer.
        fn check_read(&self, phase: usize, repeat: Option<ReturnTrial>, closed: bool) {
            let count: usize = self.positions.len();
            assert_ne!(self.decision, PassDecision::CollectionOnly);
            assert!(!closed);

            assert!(
                phase == count
                    || (self.confirmation.is_some() && (2 * count..=3 * count).contains(&phase))
                    || (repeat.is_some() && phase == 2 * count)
                    || (matches!(repeat, Some(ReturnTrial::Refresh(_)))
                        && (count..2 * count).contains(&phase))
            );
        }

        /// Keep the configured choice and quorum while scripting the last
        /// supported projection tick on a two-member refresh.
        /// # Errors
        /// Refuse invalid policy or duration before any worker submission.
        fn comparison(
            &self,
        ) -> Result<Option<crate::nts_ke_experiment::managed_preview::CatalogueComparison>, Failure>
        {
            let mut request: Option<
                crate::nts_ke_experiment::managed_preview::CatalogueComparison,
            > = self.decision.profiled_request(self.trial, self.frequency)?;
            if matches!(
                self.accounting,
                Some(
                    Readback::Last
                        | Readback::Expired
                        | Readback::ReturnLast
                        | Readback::ReturnExpired
                )
            ) && let Some(comparison) = &mut request
            {
                // Keep the real two-position quorum. Vary only the lifetime.
                comparison.horizon = time_domain::MonotonicNs::new(500_000_000)
                    .duration_since(time_domain::MonotonicNs::new(0))
                    .map_err(|_: time_domain::DomainError| Failure::Deadline)?;
            }
            Ok(request)
        }

        /// Preselect the number of measured passes. Only a healthy ordered
        /// combination has a further measurement slot in this harness.
        fn planned_passes(
            &self,
            repeat: Option<ReturnTrial>,
        ) -> crate::nts_ke_experiment::managed_preview::CataloguePasses {
            use crate::nts_ke_experiment::managed_preview::CataloguePasses;
            match repeat {
                Some(ReturnTrial::Refresh(RefreshTrial::Equal)) if self.confirmation.is_some() => {
                    CataloguePasses::Confirm
                }
                Some(ReturnTrial::Refresh(_)) => CataloguePasses::Refresh,
                Some(_) => CataloguePasses::Pair,
                None => CataloguePasses::One,
            }
        }

        /// Submit the controlled members and observe the actual retirement edges.
        /// # Errors
        /// Propagate preparation, collection or report failures.
        /// # Panics
        /// Require one provider until the decision and no live worker at closure.
        fn run(
            &self,
            owners: (&'static WorkerSlot, &'static ProcessAdmission),
            repeat: Option<ReturnTrial>,
            leases: Vec<Option<HistoryMappingLease>>,
            after_reference: Option<
                &crate::nts_ke_experiment::managed_preview::ReferenceObserver<'_>,
            >,
            read: &mut dyn FnMut(
                crate::nts_ke_experiment::managed_preview::CatalogueRead,
            ) -> Instant,
            before_close: &mut dyn FnMut(
                Option<&time_core::FixtureConditionedCombination>,
                Option<&time_core::FixtureOperatorSupport>,
            ),
        ) -> Result<(crate::ManagedProtectedCataloguePairReport, usize), Failure> {
            self.run_on(
                PassWorker::new(owners),
                repeat,
                leases,
                after_reference,
                read,
                before_close,
            )
        }

        /// Apply only the scripted observer result after provider readback.
        /// # Errors
        /// Return the independent cleanup error for the selected invocation.
        /// # Panics
        /// Reject an injection at a different submission count or trial.
        fn close_result(&self, repeat: Option<ReturnTrial>, sent: usize) -> Result<(), NonZeroU32> {
            if let Some(error) = self.close_error {
                assert_eq!(repeat, Some(ReturnTrial::Refresh(RefreshTrial::Equal)));
                assert_eq!(sent, 2 * self.positions.len());
                return Err(error);
            }
            if self.trial == PassTrial::Partial || repeat == Some(ReturnTrial::Interrupted) {
                Err(NonZeroU32::MIN)
            } else {
                Ok(())
            }
        }

        /// Exercise the same worker consumer with a lent or final owner.
        /// # Errors
        /// Propagate a failed plan, collection or observation.
        /// # Panics
        /// Require exact slot, observer and provider lifetimes at each job.
        fn run_on<Owner: std::borrow::Borrow<ManagedWorker>>(
            &self,
            worker: PassWorker<Owner>,
            repeat: Option<ReturnTrial>,
            mut leases: Vec<Option<HistoryMappingLease>>,
            after_reference: Option<
                &crate::nts_ke_experiment::managed_preview::ReferenceObserver<'_>,
            >,
            read: &mut dyn FnMut(
                crate::nts_ke_experiment::managed_preview::CatalogueRead,
            ) -> Instant,
            before_close: &mut dyn FnMut(
                Option<&time_core::FixtureConditionedCombination>,
                Option<&time_core::FixtureOperatorSupport>,
            ),
        ) -> Result<(crate::ManagedProtectedCataloguePairReport, usize), Failure> {
            use crate::ManagedProtectedCataloguePairReport;
            use crate::nts_ke_experiment::managed_preview::{
                CatalogueInputs, CataloguePasses, CatalogueRead,
            };
            let PassWorker {
                slot,
                admission,
                owner,
                witness,
                retained,
            } = worker;
            let closed: Cell<bool> = Cell::new(false);
            let sent: Cell<usize> = Cell::new(0);
            let (ordinary, utc): (Case, Option<SystemTime>) = series_vector(SeriesTrial::Aligned)?;
            let passes: CataloguePasses = self.planned_passes(repeat);
            let mut watch = |edge: CatalogueRead| -> Instant {
                self.check_read(sent.get(), repeat, closed.get());
                assert_eq!(
                    slot.observer().poll_until(self.cutoff),
                    super::Observation::Taken
                );
                assert_eq!(witness.get().map(Weak::strong_count), Some(1));
                read(edge)
            };
            let mut inputs: CatalogueInputs<'_> = CatalogueInputs {
                prepare: &mut |index: usize, config: &mut Config| {
                    self.prepare_position(
                        (slot, &witness),
                        &mut leases,
                        (sent.get(), index),
                        repeat,
                        config,
                    );
                },
                capture: pass_captures,
                read: Some(&mut watch),
                before_close: Some(before_close),
                after_reference,
                transpose_absence: self.transpose_absence,
                continuation: None,
            };
            let request: Option<crate::nts_ke_experiment::managed_preview::CatalogueComparison> =
                self.comparison()?;
            let outcome: Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> =
                self.authority.invoke_catalogue_for_test(
                    (self.positions, self.cutoff, request, passes),
                    || -> Owner { owner },
                    |target: Arc<PowerTarget>| {
                        assert_eq!(
                            slot.observer().poll_until(self.cutoff),
                            super::Observation::Busy
                        );
                        assert!(self.observer.set(target).is_ok());
                        Ok(|| -> Result<(), NonZeroU32> {
                            assert!(!closed.replace(true));
                            assert_eq!(
                                slot.observer().poll_until(self.cutoff),
                                super::Observation::Taken
                            );
                            assert_eq!(
                                witness.get().map(Weak::strong_count),
                                Some(usize::from(retained))
                            );
                            self.close_result(repeat, sent.get())
                        })
                    },
                    |reservation: SubmissionReservation, selection: ProtectedRequests| {
                        let total: usize = sent.get();
                        let vector: (usize, PassTrial, PassReplies) =
                            self.submission_position(total, repeat)?;
                        let index: usize = vector.0;
                        assert!(matches!(selection, ProtectedRequests::History));
                        assert!(self.observer.get().is_some() && !closed.get());
                        assert!(matches!(
                            self.authority.history_slot(&self.positions[index]),
                            Err(SourcePolicyError::Contended)
                        ));
                        sent.set(total + 1);
                        submit_pass_member(
                            reservation,
                            selection,
                            (admission, Arc::clone(&witness)),
                            self.authority
                                .source(index)
                                .map_err(|_: SourcePolicyError| SubmitError::Control)?,
                            vector,
                            (ordinary, utc),
                            self.cutoff,
                        )
                    },
                    &mut inputs,
                );
            assert!(closed.get());
            Ok((outcome.map_err(|_| Failure::Control)?, sent.get()))
        }
    }

    /// Run the same acquisition with controlled observation and policy edges.
    /// # Errors
    /// Propagate fixture setup and unexpected worker or report failures.
    /// # Panics
    /// Require the original provider, slot ownership, clock order and retirement.
    fn collect_with_decision(
        authority: &SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
        common: &Arc<HistoryClock>,
        trial: PassTrial,
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
        decision: PassDecision,
    ) -> Result<crate::ManagedProtectedCatalogueReport, Failure> {
        use crate::ManagedProtectedCatalogueReport;
        use crate::nts_ke_experiment::SourceHistory;
        use crate::nts_ke_experiment::managed_preview::CatalogueRead;
        use std::cell::OnceCell;
        use std::sync::MutexGuard;
        let start: Instant = Instant::now();
        let span: Duration = match decision {
            PassDecision::BeforeCutoff | PassDecision::AtCutoff => AGE,
            _ => super::WAIT,
        };
        let cutoff: Instant = start.checked_add(span).ok_or(Failure::Deadline)?;
        let leases: Vec<Option<HistoryMappingLease>> =
            pass_leases(positions, common, start..cutoff, trial)?;
        let issuers: Vec<Arc<HistoryMappingOwner>> = leases
            .iter()
            .flatten()
            .map(HistoryMappingLease::original_issuer)
            .collect();
        let mut reissue: Option<HistoryMapping> = if decision == PassDecision::ReissueMapping {
            Some(series_evidence(
                SeriesTrial::Aligned,
                &positions[2],
                common,
                start..cutoff,
                FIRST_TRANSMIT,
            )?)
        } else {
            None
        };
        let probe: PassProbe<'_> =
            PassProbe::new(authority, positions, &issuers, trial, decision, cutoff);
        let mut held_history: Option<MutexGuard<'_, SourceHistory>> = None;
        let held_gates = OnceCell::new();
        let challenge = || -> () {
            assert!(
                probe
                    .observer
                    .get()
                    .is_some_and(|target: &Arc<PowerTarget>| -> bool {
                        held_gates.set(probe.challenge_close(target)).is_ok()
                    })
            );
        };
        if decision == PassDecision::FinalAttempt {
            authority
                .history_slot(&positions[3])
                .map_err(|_: SourcePolicyError| Failure::Control)?
                .reserve_only_final_for_test();
        }
        let mut held_mapping = None;
        let mut original: Option<Vec<PassEpoch>> = None;
        let mut inspected: Option<time_core::FixtureConditionedCombination> = None;
        let mut support: Option<time_core::FixtureOperatorSupport> = None;
        let mut before_close = |staged: Option<&time_core::FixtureConditionedCombination>,
                                offsets: Option<&time_core::FixtureOperatorSupport>|
         -> () {
            support = offsets.copied();
            assert!(probe.projected.get().is_some() && !probe.prepared.replace(true));
            check_staged_estimate(trial, decision, staged, offsets);
            inspected = staged.copied();
            held_mapping = probe.change_mapping(reissue.take());
            challenge();
        };
        let (passes, sent): (crate::ManagedProtectedCataloguePairReport, usize) = probe.run(
            owners,
            None,
            leases,
            None,
            &mut |edge: CatalogueRead| -> Instant {
                let at: Instant = probe.read(edge, &mut original, &mut held_history);
                if trial == PassTrial::Unmapped && edge == CatalogueRead::Projection {
                    challenge();
                }
                at
            },
            &mut before_close,
        )?;
        drop((held_mapping, held_gates, held_history));
        if decision == PassDecision::FinalAttempt {
            let mut final_slot: MutexGuard<'_, SourceHistory> = authority
                .history_slot(&positions[3])
                .map_err(|_: SourcePolicyError| Failure::Control)?;
            assert_eq!(
                final_slot.begin(&positions[3]).err(),
                Some(SourcePolicyError::Unavailable)
            );
            assert_eq!(final_slot.floor(), probe.checked.get());
        }
        let report: ManagedProtectedCatalogueReport = passes.into_single();
        check_pass_jobs(
            &report,
            positions,
            trial,
            sent,
            (trial == PassTrial::Partial).then_some(NonZeroU32::MIN),
            None,
        )?;
        probe.check_retained(&report, original.as_deref())?;
        check_decision_edges(&report, &probe, inspected.as_ref(), support)?;
        Ok(report)
    }

    /// Check a fixed trial's request and outcome at the returned pass.
    /// # Panics
    /// Reject a dropped or substituted minimum or agreement on a refused close.
    fn assert_quorum(
        pass: &crate::ManagedProtectedCatalogueReport,
        expected: Option<(u8, ProtectedAgreementKind)>,
    ) {
        let status: Option<(u8, ProtectedAgreementKind)> = pass.quorum_status().map(
            |(q, kind): (time_core::ConfiguredQuorum, ProtectedAgreementKind)| -> (u8, ProtectedAgreementKind) {
                (q.value(), kind)
            },
        );
        assert_eq!(status, expected);
        if let Some(Ok(observation)) = pass.operator_decision() {
            assert_eq!(
                Some((
                    observation.comparison().threshold().configured(),
                    observation.agreement_kind()
                )),
                expected
            );
        }
    }

    /// Reconcile entry, numerical preparation and closing as separate events.
    /// # Panics
    /// Detect a skipped close on an unmapped job or preparation on a refused pass.
    fn check_decision_reads(pass: &crate::ManagedProtectedCatalogueReport, probe: &PassProbe<'_>) {
        use PassDecision::{
            BeforeFloor, BusyHistory, BusyPolicy, BusyPower, CollectionOnly, Restricted, Resume,
        };
        let decision: PassDecision = probe.decision;
        let trial: PassTrial = probe.trial;
        let projected: Option<Instant> = probe.projected.get();
        let checked: Option<Instant> = probe.checked.get();
        let requested: bool = decision != CollectionOnly;
        assert_eq!(pass.operator_decision().is_some(), requested);
        if !matches!(pass.operator_decision(), Some(Ok(_))) {
            assert!(pass.operator_members().is_none());
            assert!(pass.initial_principal().is_none());
            assert!(pass.combined_estimate().is_none());
        }
        let entered: bool = requested && trial != PassTrial::Partial;
        let compared: bool = entered
            && !matches!(
                trial,
                PassTrial::Ranked {
                    calculation: PassCalculation::Flat,
                    ..
                }
            )
            && !trial.missing_fit()
            && trial.gap_allows_comparison()
            && !matches!(
                decision,
                BeforeFloor
                    | BusyHistory
                    | PassDecision::Insufficient(_)
                    | PassDecision::TightDistance(_)
                    | PassDecision::LastBeyondLimit
                    | PassDecision::IncompatibleChart(_)
                    | PassDecision::PenaltyOverflow
                    | PassDecision::DistanceEarly
            );
        let unmapped: bool = entered
            && trial == PassTrial::Unmapped
            && !matches!(
                decision,
                BeforeFloor | BusyHistory | PassDecision::Superseded
            );
        let closing: bool = (compared || unmapped)
            && !matches!(
                decision,
                BusyPolicy
                    | BusyPower
                    | Resume
                    | Restricted
                    | PassDecision::RestrictedWithdrawn
                    | PassDecision::DisputedMapping
                    | PassDecision::BusyMapping
                    | PassDecision::WithdrawMapping(_)
                    | PassDecision::ReissueMapping
            );
        assert_eq!(
            (projected.is_some(), probe.prepared.get(), checked.is_some()),
            (entered, compared, closing),
            "{decision:?} {trial:?}"
        );
    }

    /// Inspect the distinct read edges and the single reported outcome.
    /// # Errors
    /// Preserve a missing history or failed independent projection.
    /// # Panics
    /// Detect skipped or extra preparation, reacquisition or closing reads.
    fn check_decision_edges(
        pass: &crate::ManagedProtectedCatalogueReport,
        probe: &PassProbe<'_>,
        inspected: Option<&time_core::FixtureConditionedCombination>,
        support: Option<time_core::FixtureOperatorSupport>,
    ) -> Result<(), Failure> {
        check_decision_reads(pass, probe);
        let trial: PassTrial = probe.trial;
        check_support_geometry(probe, support, inspected)?;
        if let Some(Ok(value)) = pass.operator_decision() {
            assert_eq!(value.operator_support(), support);
            assert_eq!(pass.combined_estimate(), inspected);
            assert_eq!(
                value.principal_requested(),
                matches!(
                    trial,
                    PassTrial::Ranked { .. }
                        | PassTrial::Opening {
                            request: OpeningRequest::Ranked(_),
                            ..
                        }
                )
            );
            assert_eq!(
                value.combination_requested(),
                matches!(
                    trial,
                    PassTrial::Ranked {
                        calculation: PassCalculation::Pulses
                            | PassCalculation::Filter
                            | PassCalculation::ReversedSupport
                            | PassCalculation::Supported(_),
                        ..
                    } | PassTrial::Opening {
                        request: OpeningRequest::Ranked(PassCalculation::Supported(_)),
                        ..
                    }
                )
            );
            if !value.combination_requested() {
                assert!(pass.combined_estimate().is_none());
            }
            if !value.principal_requested() {
                assert!(pass.initial_principal().is_none());
            }
            assert_eq!(probe.projected.get(), Some(value.projected_at()));
            assert_eq!(probe.checked.get(), Some(value.checked_at()));
            assert!(value.projected_at() <= value.checked_at());
        }
        Ok(())
    }

    /// Check each job at the public report, including the actual spent work.
    /// # Errors
    /// Preserve missing original receipts or a different terminal outcome.
    /// # Panics
    /// Require the planned stop reason and admissions independently of comparison.
    fn check_pass_jobs(
        report: &crate::ManagedProtectedCatalogueReport,
        positions: &[SourceConfigurationSnapshot],
        trial: PassTrial,
        sent: usize,
        close: Option<NonZeroU32>,
        unmapped: Option<usize>,
    ) -> Result<(), Failure> {
        let expected: usize = match trial {
            PassTrial::BeforeFloor | PassTrial::IdleResume => 1,
            PassTrial::Contended(index) => index,
            PassTrial::Partial => 2,
            PassTrial::Complete
            | PassTrial::Split
            | PassTrial::Support { .. }
            | PassTrial::Ranked { .. }
            | PassTrial::EarlierEnd(_)
            | PassTrial::Opening { .. }
            | PassTrial::Unmapped
            | PassTrial::WithdrawLast => positions.len(),
        };
        assert_eq!(sent, expected, "{trial:?}");
        assert_eq!(report.population(), positions.len());
        assert_eq!(report.series().len(), expected);
        assert_eq!(report.power_unregistration_error(), close);
        assert_eq!(
            report.idle_interruption(),
            (trial == PassTrial::IdleResume).then_some(ManagedPowerObservation::Invalidated)
        );
        match trial {
            PassTrial::BeforeFloor | PassTrial::IdleResume => assert_eq!(
                report
                    .interruption()
                    .map(SourceProtectedProbeFailure::labels),
                Some(("currentness", "control"))
            ),
            PassTrial::Contended(_) => assert_eq!(
                report
                    .interruption()
                    .and_then(SourceProtectedProbeFailure::source_policy_error),
                Some(SourcePolicyError::Contended)
            ),
            _ => assert!(report.interruption().is_none()),
        }
        check_collected_series(
            report,
            positions,
            trial,
            unmapped,
            trial
                .missing_stamp()
                .map(|gap: MissingStamp| -> (usize, MissingStamp) { (gap.position(), gap) }),
        )
    }

    /// Check each joined series, including work charged on interrupted passes.
    /// # Errors
    /// Preserve missing or unexpected receipt dispositions.
    /// # Panics
    /// Refuse a changed configuration, crossed association or different admission.
    fn check_collected_series(
        report: &crate::ManagedProtectedCatalogueReport,
        positions: &[SourceConfigurationSnapshot],
        trial: PassTrial,
        unmapped: Option<usize>,
        missing: Option<(usize, MissingStamp)>,
    ) -> Result<(), Failure> {
        for (index, member) in report.series().iter().enumerate() {
            assert!(member.configuration().same_configuration(&positions[index]));
            assert_eq!(
                member.power_observation(),
                Some(ManagedPowerObservation::NoEventObserved)
            );
            let case: Case = if trial == PassTrial::Partial && index == 1 {
                Case::Read
            } else {
                Case::NewestAdvertised
            };
            assert_eq!(member.driver_work(), case.work().0);
            assert_eq!(member.remaining_association_work(), case.work().1);
            let first: &ManagedProtectedReceipt = member.first().ok_or(Failure::Control)?;
            let middle: &ManagedProtectedReceipt = member.middle().ok_or(Failure::Control)?;
            assert!(first.same_ke_association(middle) && !first.same_exchange(middle));
            if case == Case::Read {
                assert_eq!(member.unmeasured_admission(), None);
                assert!(member.evidence().is_none());
                let ManagedProtectedTerminal::Refused(error) = member.terminal() else {
                    return Err(Failure::Control);
                };
                assert_eq!(
                    error.original_failure().copied(),
                    case.refusal().map(Failed::from)
                );
                continue;
            }
            let ManagedProtectedTerminal::Ordinary(last) = member.terminal() else {
                return Err(Failure::Control);
            };
            if let Some((position, gap)) = missing
                && (index == position || matches!(gap, MissingStamp::AcrossCatalogue(_)))
            {
                assert!(member.evidence().is_none());
                assert!(first.same_ke_association(last) && !middle.same_exchange(last));
                gap.check_admissions([first, middle, last]);
                continue;
            }
            assert_eq!(member.unmeasured_admission(), None);
            let expected_admission: ProtectedReceiptAdmission = match (trial, index) {
                (_, i) if unmapped == Some(i) => ProtectedReceiptAdmission::MappingUnavailable,
                (PassTrial::WithdrawLast, i) if i + 1 == positions.len() => {
                    ProtectedReceiptAdmission::MappingWithdrawn
                }
                (
                    PassTrial::Ranked {
                        calculation: PassCalculation::OutsideCalendar,
                        ..
                    },
                    1,
                ) => ProtectedReceiptAdmission::HistoryCalendar,
                (PassTrial::Unmapped, _) => ProtectedReceiptAdmission::MappingUnavailable,
                _ => ProtectedReceiptAdmission::HistoryCommitted,
            };
            assert_eq!(
                member.evidence().is_some(),
                expected_admission == ProtectedReceiptAdmission::HistoryCommitted,
                "committed inputs at {index}"
            );
            for receipt in [first, middle, last] {
                assert_eq!(
                    receipt.admission(),
                    expected_admission,
                    "receipt admission at {index}"
                );
            }
        }
        Ok(())
    }

    /// Verify the first cutoff without using the subject's numerical projection
    /// to construct the expiry instant.
    /// # Errors
    /// Preserve missing originals, unrepresentable time or a rejected comparison.
    /// # Panics
    /// Reject a missing dissenter or renewal of a previously accepted contributor.
    fn check_pass_fit(
        pass: &crate::ManagedProtectedCatalogueReport,
        authority: &SourcePolicyAuthority,
        horizon: time_domain::MonotonicDurationNs,
        q: time_core::ConfiguredQuorum,
    ) -> Result<crate::ProtectedHistoryComparison, Failure> {
        use crate::{ProtectedHistoryComparison, ProtectedHistoryError};
        let at: Instant = Instant::now();
        let result: ProtectedHistoryComparison = pass
            .compare_at(authority, at, horizon, q)
            .map_err(|_| Failure::Control)?;
        assert_eq!(result.maximum_depth(), 3);
        assert!(result.has_common_tick());
        assert!(!result.by_declared_operator());
        assert_eq!(
            pass.compare_operators_at(authority, at, horizon, q),
            Err(ProtectedHistoryError::Policy(
                SourcePolicyError::InvalidSelection
            ))
        );
        assert_eq!(
            authority.compare_protected_history(at, horizon, q),
            Ok(result)
        );
        let limit: Instant = pass.series()[0]
            .first()
            .ok_or(Failure::Control)?
            .original_worker_history()
            .history()
            .receipt()
            .accepted_at()
            .checked_add(AGE)
            .ok_or(Failure::Deadline)?;
        check_dissent(authority, at, limit, horizon)?;
        let late: Instant = limit
            .checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?;
        assert_eq!(pass.compare_at(authority, limit, horizon, q), Ok(result));
        assert_eq!(
            pass.compare_at(authority, late, horizon, q),
            Err(ProtectedHistoryError::Core(
                time_core::FixtureConditionedError::Expired
            ))
        );
        Ok(result)
    }

    /// Run both admitted sizes and collide with the very last slot on reissue.
    /// Position four is the only dissenter when present. The selection must
    /// include it when calculating the majority of the full catalogue.
    /// # Errors
    /// Preserve setup, collection, lifetime and unexpected comparison failures.
    /// # Panics
    /// Reject an omitted slot, incorrect majority or changes to the blocked epoch.
    pub(super) fn catalogue_boundaries() -> Result<(), Failure> {
        use crate::ProtectedHistoryError::Policy;
        use crate::{ManagedProtectedCatalogueReport, ProtectedHistoryComparison};
        use time_core::{ConfiguredQuorum, FixtureOutcomeKind};
        use time_domain::{MonotonicDurationNs, MonotonicNs};
        static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
        static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
        let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| Failure::Deadline)?;
        let q: ConfiguredQuorum = ConfiguredQuorum::new(2).map_err(|_| Failure::Control)?;
        for (start, count, required, depth) in [(0, 2_u8, 2, 2), (2, 16, 9, 15)] {
            let mut authority: SourcePolicyAuthority = catalogue(usize::from(count))?;
            let mut positions: Vec<SourceConfigurationSnapshot> = Vec::new();
            for address in 1..=count {
                positions.push(add_position(
                    &mut authority,
                    usize::from(address) - 1,
                    address,
                )?);
            }
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let pass: ManagedProtectedCatalogueReport = collect_pass(
                &authority,
                &positions,
                &common,
                PassTrial::Complete,
                (&SLOTS[start], &CLAIMS[start]),
            )?;
            let at: Instant = Instant::now();
            let result: ProtectedHistoryComparison = pass
                .compare_at(&authority, at, horizon, q)
                .map_err(|_| Failure::Control)?;
            assert_eq!(result.threshold().working(), count);
            assert_eq!(result.threshold().required(), required);
            assert_eq!(result.maximum_depth(), depth);
            assert_eq!(result.outer(), FixtureOutcomeKind::WitnessedFixture);
            assert!(result.has_common_tick());
            assert_eq!(
                authority.compare_protected_history(at, horizon, q),
                Ok(result)
            );
            let prior: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
            assert_eq!(prior.len(), usize::from(count));
            let last: usize = usize::from(count) - 1;
            let held: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> =
                authority
                    .history_slot(&positions[last])
                    .map_err(Failure::SourcePolicy)?;
            for attempt in [
                pass.compare_at(&authority, at, horizon, q),
                authority.compare_protected_history(at, horizon, q),
            ] {
                assert_eq!(attempt, Err(Policy(SourcePolicyError::Contended)));
            }
            super::persistent_source::await_processing_floor(
                Instant::now()
                    .checked_add(Duration::from_millis(5))
                    .ok_or(Failure::Deadline)?,
            )?;
            let blocked: ManagedProtectedCatalogueReport = collect_pass(
                &authority,
                &positions,
                &common,
                PassTrial::Contended(last),
                (&SLOTS[start + 1], &CLAIMS[start + 1]),
            )?;
            drop(held);
            check_pass_retention(
                &prior,
                &pass_epochs(&authority, &positions)?,
                PassTrial::Contended(last),
            );
            let now: Instant = Instant::now();
            assert_eq!(
                blocked.compare_at(&authority, now, horizon, q),
                Err(Policy(SourcePolicyError::InvalidSelection))
            );
            assert_eq!(
                pass.compare_at(&authority, now, horizon, q),
                Err(Policy(SourcePolicyError::Stale))
            );
            assert_eq!(
                authority.compare_protected_history(now, horizon, q),
                Ok(result)
            );
        }
        Ok(())
    }

    /// Observe the actual refusal while counting registration and submission.
    /// # Errors
    /// Refuse an unexpected successful collection.
    fn refused_pass(
        authority: &SourcePolicyAuthority,
        ordered: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        slot: &'static WorkerSlot,
        calls: &Cell<usize>,
        decision: PassDecision,
    ) -> Result<SourceProtectedProbeFailure, Failure> {
        refused_request(
            authority,
            ordered,
            cutoff,
            slot,
            calls,
            decision.request(PassTrial::Complete)?,
            crate::nts_ke_experiment::managed_preview::CataloguePasses::One,
        )
    }

    /// Observe the actual caller before observer registration and dispatch.
    /// # Errors
    /// Refuse a returned report when rejection is required at preflight.
    fn refused_request(
        authority: &SourcePolicyAuthority,
        ordered: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        slot: &'static WorkerSlot,
        calls: &Cell<usize>,
        request: Option<crate::nts_ke_experiment::managed_preview::CatalogueComparison>,
        passes: crate::nts_ke_experiment::managed_preview::CataloguePasses,
    ) -> Result<SourceProtectedProbeFailure, Failure> {
        use crate::nts_ke_experiment::managed_preview::CatalogueInputs;
        authority
            .invoke_catalogue_for_test(
                (ordered, cutoff, request, passes),
                || -> ManagedWorker { ManagedWorker::new(slot) },
                |_: Arc<PowerTarget>| {
                    calls.set(calls.get() + 1);
                    Ok(|| Ok(()))
                },
                |_: SubmissionReservation,
                 _: ProtectedRequests|
                 -> Result<SubmittedJob, SubmitError> {
                    calls.set(calls.get() + 1);
                    Err(SubmitError::Control)
                },
                &mut CatalogueInputs {
                    prepare: &mut |_: usize, _: &mut Config| {},
                    capture: pass_captures,
                    read: None,
                    before_close: None,
                    after_reference: None,
                    transpose_absence: None,
                    continuation: None,
                },
            )
            .err()
            .ok_or(Failure::Control)
    }

    /// Reject the first submission before any worker starts. The subscriber
    /// must still close exactly once and preserve both independent outcomes.
    /// # Errors
    /// Propagate setup failures and any unexpected returned pass.
    /// # Panics
    /// Refuse a changed primary error, leaked reservation or lost close error.
    pub(super) fn refused_first_submission() -> Result<(), Failure> {
        use crate::nts_ke_experiment::managed_preview::{CatalogueInputs, CataloguePasses};
        static SLOT: WorkerSlot = WorkerSlot::new();
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22])?;
        let close_code: NonZeroU32 = NonZeroU32::new(87).ok_or(Failure::Control)?;
        let cutoff: Instant = Instant::now()
            .checked_add(super::WAIT)
            .ok_or(Failure::Deadline)?;
        for close_error in [None, Some(close_code), None] {
            let registered: Cell<bool> = Cell::new(false);
            let submitted: Cell<bool> = Cell::new(false);
            let closed: Cell<bool> = Cell::new(false);
            let failure: SourceProtectedProbeFailure = authority
                .invoke_catalogue_for_test(
                    (
                        &positions,
                        cutoff,
                        PassDecision::Compare(2).request(PassTrial::Complete)?,
                        CataloguePasses::One,
                    ),
                    || -> ManagedWorker { ManagedWorker::new(&SLOT) },
                    |_: Arc<PowerTarget>| {
                        assert!(!registered.replace(true));
                        assert_eq!(SLOT.observer().poll_until(cutoff), super::Observation::Busy);
                        Ok(|| -> Result<(), NonZeroU32> {
                            assert!(submitted.get() && !closed.replace(true));
                            assert_eq!(
                                SLOT.observer().poll_until(cutoff),
                                super::Observation::Unused
                            );
                            close_error.map_or(Ok(()), Err)
                        })
                    },
                    |_: SubmissionReservation,
                     requests: ProtectedRequests|
                     -> Result<SubmittedJob, SubmitError> {
                        assert!(matches!(requests, ProtectedRequests::History));
                        assert!(registered.get() && !submitted.replace(true));
                        Err(SubmitError::Control)
                    },
                    &mut CatalogueInputs {
                        prepare: &mut |index: usize, _: &mut Config| assert_eq!(index, 0),
                        capture: pass_captures,
                        read: None,
                        before_close: None,
                        after_reference: None,
                        transpose_absence: None,
                        continuation: None,
                    },
                )
                .err()
                .ok_or(Failure::Control)?;
            assert!(closed.get());
            assert_eq!(failure.labels(), ("worker-submission", "control"));
            assert_eq!(failure.power_unregistration_error(), close_error);
            assert_eq!(
                SLOT.observer().poll_until(cutoff),
                super::Observation::Unused
            );
            for position in &positions {
                assert!(
                    authority
                        .history_slot(position)
                        .map_err(Failure::SourcePolicy)?
                        .committed()
                        .is_none()
                );
            }
        }
        Ok(())
    }

    /// Pass incomplete and crossed selections to the real caller. No refusal
    /// may register the observer or submit a prefix before discovering the error.
    /// # Errors
    /// Preserve catalogue construction, contention and missing refusal errors.
    /// # Panics
    /// Require each original reason and both supported population boundaries.
    fn pass_preflight(
        authority: &SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot; 4],
        slot: &'static WorkerSlot,
    ) -> Result<(), Failure> {
        let calls: Cell<usize> = Cell::new(0);
        let refuse = |ordered: &[SourceConfigurationSnapshot],
                      cutoff: Instant|
         -> Result<SourceProtectedProbeFailure, Failure> {
            refused_pass(
                authority,
                ordered,
                cutoff,
                slot,
                &calls,
                PassDecision::CollectionOnly,
            )
        };
        let future: Instant = Instant::now()
            .checked_add(super::WAIT)
            .ok_or(Failure::Deadline)?;
        let mut repeated: [SourceConfigurationSnapshot; 4] = positions.clone();
        repeated[3] = positions[2].clone();
        let mut reversed: [SourceConfigurationSnapshot; 4] = positions.clone();
        reversed.swap(2, 3);
        for inputs in [&positions[..3], &repeated, &reversed] {
            assert_eq!(
                refuse(inputs, future)?.source_policy_error(),
                Some(SourcePolicyError::InvalidSelection)
            );
        }
        let mut crossed: [SourceConfigurationSnapshot; 4] = positions.clone();
        crossed[3] = add_position(&mut catalogue(4)?, 3, 4)?;
        assert_eq!(
            refuse(&crossed, future)?.source_policy_error(),
            Some(SourcePolicyError::Foreign)
        );
        let held: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
            .history_slot(&positions[0])
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(
            refuse(positions, future)?.source_policy_error(),
            Some(SourcePolicyError::Contended)
        );
        drop(held);
        assert_eq!(
            refuse(positions, Instant::now())?.labels(),
            ("currentness", "deadline")
        );
        assert_eq!(calls.get(), 0);
        for count in [1_u8, 2, 16, 17] {
            let mut set: SourcePolicyAuthority = catalogue(usize::from(count))?;
            let mut selected: Vec<SourceConfigurationSnapshot> = Vec::new();
            for address in 1..=count {
                selected.push(add_position(&mut set, usize::from(address) - 1, address)?);
            }
            assert_eq!(
                set.check_protected_catalogue(&selected),
                match count {
                    2 | 16 => Ok(()),
                    _ => Err(SourcePolicyError::InvalidSelection),
                }
            );
        }
        Ok(())
    }

    /// Install independently addressed positions with a fixed declaration table.
    /// # Errors
    /// Refuse unknown groups, missing positions or failed installation.
    /// # Panics
    /// Check that scale publication retained each original declaration.
    fn operator_catalogue<const N: usize>(
        labels: [u64; N],
    ) -> Result<(SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>), Failure> {
        use time_core::DeclaredOperator;
        let mut authority: SourcePolicyAuthority = catalogue(labels.len())?;
        let mut positions: Vec<SourceConfigurationSnapshot> = Vec::new();
        for (index, label) in labels.into_iter().enumerate() {
            let operator: Option<DeclaredOperator> =
                NonZeroU64::new(label).map(DeclaredOperator::new);
            let address: u8 = u8::try_from(index + 1).map_err(|_| Failure::Control)?;
            let installed: SourceConfigurationSnapshot =
                install_position(&mut authority, index, address, operator, None)?;
            assert_eq!(installed.declared_operator(), operator);
            positions.push(installed);
        }
        Ok((authority, positions))
    }

    /// Cross only the final TLS peer, or only its second allowed UDP address.
    /// # Errors
    /// Preserve setup and unexpected preflight failures.
    /// # Panics
    /// No mixed or conflicting declaration may start observation or work.
    fn operator_preflight() -> Result<(), Failure> {
        use crate::{KePreviewTarget, SourceAddressSet};
        use time_core::DeclaredOperator;
        static SLOT: WorkerSlot = WorkerSlot::new();
        let (mut authority, mut positions): (
            SourcePolicyAuthority,
            Vec<SourceConfigurationSnapshot>,
        ) = operator_catalogue([44, 22, 33, 0])?;
        let first: SocketAddr = SocketAddr::from(([127, 0, 0, 1], 123));
        let last: SocketAddr = SocketAddr::from(([127, 0, 0, 4], 123));
        // The lab adapter refuses mapped IPv4 before catalogue admission.
        let alias: SocketAddr = SocketAddr::new(
            "::ffff:127.0.0.1".parse().map_err(|_| Failure::Arguments)?,
            123,
        );
        assert_eq!(
            SourceAddressSet::new(&[last, alias]).err(),
            Some(SourcePolicyError::InvalidEndpoint)
        );
        let extra: SocketAddr = SocketAddr::from(([127, 0, 0, 5], 123));
        for (operator, tls, second) in [
            (0, last, extra),
            (55, first, extra),
            (55, last, first),
            (44, first, first),
        ] {
            if let Some(label) = NonZeroU64::new(operator) {
                let target: KePreviewTarget = KePreviewTarget::for_catalogue(
                    SocketAddr::new(tls.ip(), 4460),
                    "Time.Example",
                    Some(DeclaredOperator::new(label)),
                )
                .map_err(|_| Failure::Arguments)?;
                let addresses: SourceAddressSet =
                    SourceAddressSet::new(&[last, second]).map_err(Failure::SourcePolicy)?;
                positions[3] = authority
                    .replace_ke_preview_configuration(&positions[3], addresses, target)
                    .map_err(Failure::SourcePolicy)?;
            }
            if operator == 44 {
                authority
                    .check_protected_catalogue(&positions)
                    .map_err(Failure::SourcePolicy)?;
                continue;
            }
            let cutoff: Instant = Instant::now()
                .checked_add(super::WAIT)
                .ok_or(Failure::Deadline)?;
            let calls: Cell<usize> = Cell::new(0);
            let error: SourceProtectedProbeFailure = refused_pass(
                &authority,
                &positions,
                cutoff,
                &SLOT,
                &calls,
                PassDecision::CollectionOnly,
            )?;
            assert_eq!(calls.get(), 0);
            assert_eq!(
                error.source_policy_error(),
                Some(SourcePolicyError::InvalidSelection)
            );
        }
        Ok(())
    }

    /// Check the order and identity against the original jobs, independently
    /// of the labels returned by selection.
    /// # Errors
    /// Refuse a missing table or incomplete comparison.
    /// # Panics
    /// Detect a dropped, substituted or misclassified catalogue position.
    fn check_operator_members(
        pass: &crate::ManagedProtectedCatalogueReport,
        positions: &[SourceConfigurationSnapshot],
        expected: &[time_core::FixturePositionRole],
    ) -> Result<(), Failure> {
        let members = pass.operator_members().ok_or(Failure::Control)?;
        assert_eq!(members.len(), expected.len());
        assert_eq!(members.len(), positions.len());
        assert_eq!(members.len(), pass.population());
        assert_eq!(members.len(), pass.series().len());
        for (index, (series, role)) in members.enumerate() {
            let original: &ManagedProtectedSeriesReport =
                pass.series().get(index).ok_or(Failure::Control)?;
            assert!(std::ptr::eq(series, original));
            assert!(series.configuration().same_configuration(&positions[index]));
            assert_eq!(role, expected[index], "catalogue position {index}");
        }
        Ok(())
    }

    /// Collect all declared positions, varying the original mapping ends
    /// and one independent condition. Inspect the actual committed times and the
    /// public report. Historical replay must still require every position.
    /// # Errors
    /// Preserve setup, custody, worker and evidence failures.
    /// # Panics
    /// Check the original roles, counts, thresholds and refused effects.
    fn opening_pass<const N: usize>(
        labels: [u64; N],
        expired: &'static [usize],
        last_valid: Option<usize>,
        decision: PassDecision,
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
        expected: Result<
            ([time_core::FixturePositionRole; N], u8, u8, usize),
            crate::ProtectedHistoryError,
        >,
        status: (u8, ProtectedAgreementKind),
    ) -> Result<(), Failure> {
        use crate::{
            ManagedProtectedCatalogueReport, ProtectedHistoryComparison, ProtectedHistoryError,
        };
        use time_core::{FixtureConditionedError, FixturePositionRole};
        let (mut authority, mut positions): (
            SourcePolicyAuthority,
            Vec<SourceConfigurationSnapshot>,
        ) = operator_catalogue(labels)?;
        if let PassDecision::IncompatibleChart(index) = decision {
            assert!(index != 0 && expired.contains(&index));
            let original: &mut SourceConfigurationSnapshot =
                positions.get_mut(index).ok_or(Failure::Arguments)?;
            let changed: SourceConfigurationSnapshot = authority
                .replace_source_scale(original, original.declared_scale())
                .map_err(Failure::SourcePolicy)?;
            assert_ne!(changed.generation(), original.generation());
            assert_eq!(changed.declared_operator(), original.declared_operator());
            *original = changed;
        }
        let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
        let at: Instant = Instant::now()
            .checked_add(AGE / 2)
            .ok_or(Failure::Deadline)?;
        let trial: PassTrial = PassTrial::Opening {
            at,
            expired,
            last_valid,
            missing: None,
            request: OpeningRequest::Quorum,
        };
        let pass: ManagedProtectedCatalogueReport =
            collect_with_decision(&authority, &positions, &common, trial, owners, decision)?;
        assert_quorum(&pass, Some(status));
        let result: Result<crate::ProtectedOperatorObservation, ProtectedHistoryError> =
            pass.operator_decision().ok_or(Failure::Control)?;
        assert_eq!(result.err(), expected.err(), "{decision:?} {trial:?}");
        let Ok((roles, groups, required, depth)) = expected else {
            assert!(pass.operator_members().is_none());
            return Ok(());
        };
        let observation: crate::ProtectedOperatorObservation =
            result.map_err(|_| Failure::Control)?;
        let summary: ProtectedHistoryComparison = observation.comparison();
        assert!(summary.by_declared_operator());
        assert_eq!(summary.threshold().working(), groups);
        assert_eq!(summary.threshold().required(), required);
        assert_eq!(summary.maximum_depth(), depth);
        assert_eq!(
            summary.has_common_tick(),
            status.1 == ProtectedAgreementKind::Witnessed
        );
        check_operator_members(&pass, &positions, &roles)?;
        let epochs: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
        let mut live: Vec<&PassEpoch> = Vec::new();
        for (index, (epoch, role)) in epochs.iter().zip(roles).enumerate() {
            let removed: bool = role == FixturePositionRole::ExpiredAtProjection;
            assert_eq!(removed, expired.contains(&index));
            for (_, through) in epoch.timing {
                if removed {
                    assert_eq!(
                        through.nanoseconds().checked_add(1),
                        Some(observation.projection_coordinate().nanoseconds())
                    );
                } else if Some(index) == last_valid {
                    assert_coordinate(through, observation.projection_coordinate());
                } else {
                    assert!(through > observation.projection_coordinate());
                }
            }
            if !removed {
                live.push(epoch);
            }
        }
        check_comparison_times(&observation, &live)?;
        let request: crate::nts_ke_experiment::managed_preview::CatalogueComparison =
            decision.request(trial)?.ok_or(Failure::Control)?;
        assert_eq!(
            pass.compare_operators_at(&authority, at, request.horizon, request.quorum),
            if expired.is_empty() {
                Ok(summary)
            } else {
                Err(ProtectedHistoryError::Core(
                    FixtureConditionedError::Expired,
                ))
            },
        );
        Ok(())
    }

    /// The fourth authenticated position dissents. At opening, its vote
    /// still counts toward the majority even when the saved minimum is four.
    /// # Errors
    /// Preserve unexpected acquisition or projection failures.
    pub(super) fn working_groups() -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{BelowMinimum, Witnessed};
        use time_core::FixturePositionRole::{
            ComparedOnly, ExpiredAtProjection, OuterSupporter, Sibling,
        };
        const GROUPS: [u64; 5] = [44, 22, 33, 55, 66];
        const SIBLINGS: [u64; 5] = [44, 22, 33, 44, 66];
        const LIVE: [time_core::FixturePositionRole; 5] = [
            ExpiredAtProjection,
            OuterSupporter,
            OuterSupporter,
            ComparedOnly,
            OuterSupporter,
        ];
        static SLOTS: [WorkerSlot; 5] = [const { WorkerSlot::new() }; 5];
        static CLAIMS: [ProcessAdmission; 5] = [const { ProcessAdmission::new() }; 5];
        opening_pass(
            GROUPS,
            &[],
            Some(0),
            PassDecision::Compare(4),
            (&SLOTS[0], &CLAIMS[0]),
            Ok((
                [
                    OuterSupporter,
                    OuterSupporter,
                    OuterSupporter,
                    ComparedOnly,
                    OuterSupporter,
                ],
                5,
                4,
                4,
            )),
            (4, Witnessed),
        )?;
        opening_pass(
            GROUPS,
            &[0],
            Some(3),
            PassDecision::Compare(3),
            (&SLOTS[1], &CLAIMS[1]),
            Ok((LIVE, 4, 3, 3)),
            (3, Witnessed),
        )?;
        opening_pass(
            GROUPS,
            &[0],
            None,
            PassDecision::Compare(4),
            (&SLOTS[2], &CLAIMS[2]),
            Ok((
                [
                    ExpiredAtProjection,
                    ComparedOnly,
                    ComparedOnly,
                    ComparedOnly,
                    ComparedOnly,
                ],
                4,
                4,
                3,
            )),
            (4, BelowMinimum),
        )?;
        // The first and fourth belong to one operator. The fourth only
        // takes over when the first has expired before grouping.
        opening_pass(
            SIBLINGS,
            &[0],
            None,
            PassDecision::Compare(3),
            (&SLOTS[3], &CLAIMS[3]),
            Ok((LIVE, 4, 3, 3)),
            (3, Witnessed),
        )?;
        opening_pass(
            SIBLINGS,
            &[2],
            None,
            PassDecision::Compare(2),
            (&SLOTS[4], &CLAIMS[4]),
            Ok((
                [
                    OuterSupporter,
                    OuterSupporter,
                    ExpiredAtProjection,
                    Sibling,
                    OuterSupporter,
                ],
                3,
                2,
                3,
            )),
            (2, Witnessed),
        )?;
        opening_boundaries()
    }

    /// Refused opening trials retain their requested minimum. Only the
    /// fully checked short population establishes a count refusal.
    fn opening_refusal_status(decision: PassDecision) -> (u8, ProtectedAgreementKind) {
        use crate::ProtectedAgreementKind::{AvailabilityUnknown, InsufficientGroups};
        match decision {
            PassDecision::Insufficient(_) => (5, InsufficientGroups),
            PassDecision::TightDistance(_) => (5, AvailabilityUnknown),
            _ => (3, AvailabilityUnknown),
        }
    }

    /// Compare four live groups from seven original positions. The preferred
    /// stratum is on the third series, the second representative and the
    /// first live source of a group whose previous position already expired.
    /// # Errors
    /// Preserve preparation, measurement and custody failures.
    /// # Panics
    /// Detect a renumbered principal, missing dissent or a late re-evaluation.
    pub(super) fn opening_estimates() -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{BelowMinimum, Witnessed};
        use crate::ProtectedHistoryError::{Core, MappingWithdrawn};
        use crate::{
            ManagedProtectedCatalogueReport, ProtectedHistoryError, ProtectedOperatorObservation,
        };
        use OpeningRequest::{Ranked, Support};
        use PassDecision::{BeforeFloor, Compare, Insufficient, TightDistance, WithdrawMapping};
        use time_core::FixtureConditionedError::{Chronology, ExcessDistance, Expired, Quorum};
        use time_core::FixtureOperatorFaultBudget::OneFault;
        use time_core::QuorumError::InsufficientWorkingGroups;

        const COMBINE: OpeningRequest = Ranked(PassCalculation::Supported(OneFault));
        const COUNT: usize = 10;
        static SLOTS: [WorkerSlot; COUNT] = [const { WorkerSlot::new() }; COUNT];
        static CLAIMS: [ProcessAdmission; COUNT] = [const { ProcessAdmission::new() }; COUNT];
        type EstimateCase = (
            OpeningRequest,
            PassDecision,
            Option<MissingStamp>,
            Option<ProtectedHistoryError>,
        );
        let cases: [EstimateCase; COUNT] = [
            (Ranked(PassCalculation::Rank), Compare(3), None, None),
            (COMBINE, Compare(3), None, None),
            (COMBINE, Compare(4), None, None),
            (Support(OneFault), Compare(4), None, None),
            (COMBINE, WithdrawMapping(0), None, Some(MappingWithdrawn)),
            (COMBINE, PassDecision::Expired, None, Some(Core(Expired))),
            (COMBINE, BeforeFloor, None, Some(Core(Chronology))),
            (COMBINE, Compare(3), Some(MissingStamp::Receive), None),
            // Seven original positions, three expired. The first live reply
            // advertises 16 seconds of root dispersion alone.
            (
                COMBINE,
                Insufficient(5),
                None,
                Some(Core(Quorum(InsufficientWorkingGroups))),
            ),
            (COMBINE, TightDistance(5), None, Some(Core(ExcessDistance))),
        ];
        for ((request, decision, missing, refusal), owners) in
            cases.into_iter().zip(SLOTS.iter().zip(&CLAIMS))
        {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                operator_catalogue([44, 22, 44, 55, 33, 66, 77])?;
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let at: Instant = Instant::now()
                .checked_add(AGE / 2)
                .ok_or(Failure::Deadline)?;
            let trial: PassTrial = PassTrial::Opening {
                at,
                expired: if missing.is_some() {
                    &[4, 6]
                } else {
                    &[0, 4, 6]
                },
                last_valid: Some(3),
                missing,
                request,
            };
            let pass: ManagedProtectedCatalogueReport =
                collect_with_decision(&authority, &positions, &common, trial, owners, decision)?;
            check_ranked_headers(&pass)?;
            let outcome: Result<ProtectedOperatorObservation, ProtectedHistoryError> =
                pass.operator_decision().ok_or(Failure::Control)?;
            assert_eq!(outcome.err(), refusal, "{request:?} {decision:?}");
            if refusal.is_some() {
                assert_quorum(&pass, Some(opening_refusal_status(decision)));
                continue;
            }
            let witnessed: bool = decision == Compare(3);
            let observation: ProtectedOperatorObservation =
                outcome.map_err(|_| Failure::Control)?;
            assert_quorum(
                &pass,
                Some(if witnessed {
                    (3, Witnessed)
                } else {
                    (4, BelowMinimum)
                }),
            );
            assert_eq!(observation.comparison().threshold().working(), 4);
            assert_eq!(observation.comparison().maximum_depth(), 3);
            assert_eq!(observation.projected_at(), at);
            assert_eq!(observation.checked_at(), at);
            assert_coordinate(
                observation.earliest_input_cutoff(),
                observation.projection_coordinate(),
            );
            check_opening_roles(&pass, &positions, missing, witnessed)?;
            check_original_principal(&pass, witnessed.then_some(2))?;
            assert_eq!(
                pass.combined_estimate().is_some(),
                witnessed && request == COMBINE
            );
        }
        Ok(())
    }

    /// Preserve all seven original positions, including an absent source
    /// whose declared sibling becomes principal.
    /// # Errors
    /// Preserve missing source or comparison evidence.
    fn check_opening_roles(
        pass: &crate::ManagedProtectedCatalogueReport,
        positions: &[SourceConfigurationSnapshot],
        missing: Option<MissingStamp>,
        witnessed: bool,
    ) -> Result<(), Failure> {
        use time_core::FixturePositionRole::{ComparedOnly, ExpiredAtProjection, OuterSupporter};
        let agreeing: time_core::FixturePositionRole = if witnessed {
            OuterSupporter
        } else {
            ComparedOnly
        };
        check_operator_members(
            pass,
            positions,
            &[
                if missing.is_some() {
                    time_core::FixturePositionRole::Unmeasured
                } else {
                    ExpiredAtProjection
                },
                agreeing,
                agreeing,
                ComparedOnly,
                ExpiredAtProjection,
                agreeing,
                ExpiredAtProjection,
            ],
        )
    }

    /// A sparse tie still needs two votes. At maximum capacity, remove
    /// leading, interior and trailing positions without renumbering the rest.
    /// # Errors
    /// Preserve unexpected acquisition or projection failures.
    fn opening_boundaries() -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{NoMajority, Witnessed};
        use time_core::FixturePositionRole::{ComparedOnly, ExpiredAtProjection, OuterSupporter};
        static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
        static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
        opening_pass(
            [44, 22, 33, 55],
            &[0, 1],
            None,
            PassDecision::Compare(1),
            (&SLOTS[0], &CLAIMS[0]),
            Ok((
                [
                    ExpiredAtProjection,
                    ExpiredAtProjection,
                    ComparedOnly,
                    ComparedOnly,
                ],
                2,
                2,
                1,
            )),
            (1, NoMajority),
        )?;
        let mut roles: [time_core::FixturePositionRole; 16] = [OuterSupporter; 16];
        roles[0] = ExpiredAtProjection;
        roles[3] = ComparedOnly;
        roles[6] = ExpiredAtProjection;
        roles[15] = ExpiredAtProjection;
        opening_pass(
            [
                44, 22, 33, 55, 17, 61, 18, 71, 68, 94, 15, 87, 64, 31, 46, 2,
            ],
            &[0, 6, 15],
            None,
            PassDecision::Compare(1),
            (&SLOTS[1], &CLAIMS[1]),
            Ok((roles, 13, 7, 12)),
            (1, Witnessed),
        )
    }

    /// Count neither absent groups nor later losses as a smaller majority.
    /// # Errors
    /// Preserve an unexpected result or failure of the setup controls.
    pub(super) fn frozen_groups() -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{AvailabilityUnknown, InsufficientGroups};
        use crate::ProtectedHistoryError::{Core, MappingWithdrawn, Policy};
        use time_core::{FixtureConditionedError, QuorumError};
        const GROUPS: [u64; 5] = [44, 22, 33, 55, 66];
        static SLOTS: [WorkerSlot; 7] = [const { WorkerSlot::new() }; 7];
        static CLAIMS: [ProcessAdmission; 7] = [const { ProcessAdmission::new() }; 7];
        let insufficient: crate::ProtectedHistoryError = Core(FixtureConditionedError::Quorum(
            QuorumError::InsufficientWorkingGroups,
        ));
        opening_pass(
            [44, 22],
            &[1],
            None,
            PassDecision::Insufficient(1),
            (&SLOTS[0], &CLAIMS[0]),
            Err(insufficient),
            (1, InsufficientGroups),
        )?;
        opening_pass(
            [44, 22],
            &[0, 1],
            None,
            PassDecision::Insufficient(1),
            (&SLOTS[1], &CLAIMS[1]),
            Err(insufficient),
            (1, InsufficientGroups),
        )?;
        opening_pass(
            GROUPS,
            &[0],
            None,
            PassDecision::Insufficient(5),
            (&SLOTS[2], &CLAIMS[2]),
            Err(insufficient),
            (5, InsufficientGroups),
        )?;
        opening_pass(
            GROUPS,
            &[0],
            Some(3),
            PassDecision::Expired,
            (&SLOTS[3], &CLAIMS[3]),
            Err(Core(FixtureConditionedError::Expired)),
            (3, AvailabilityUnknown),
        )?;
        for (slot, position) in [(4, 0), (5, 3)] {
            opening_pass(
                GROUPS,
                &[0],
                None,
                PassDecision::WithdrawMapping(position),
                (&SLOTS[slot], &CLAIMS[slot]),
                Err(MappingWithdrawn),
                (3, AvailabilityUnknown),
            )?;
        }
        opening_pass(
            GROUPS,
            &[3],
            None,
            PassDecision::Restricted,
            (&SLOTS[6], &CLAIMS[6]),
            Err(Policy(SourcePolicyError::Disabled)),
            (3, AvailabilityUnknown),
        )?;
        expired_chart()
    }

    /// Test the excluded position's chart independently of the four live
    /// views. The newer declaration is valid on its own and still supplied
    /// the original history. It cannot share this comparison.
    /// # Errors
    /// Require both acquisitions and each individual commit to succeed.
    fn expired_chart() -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{AvailabilityUnknown, Witnessed};
        use time_core::FixturePositionRole::{ComparedOnly, ExpiredAtProjection, OuterSupporter};
        const GROUPS: [u64; 5] = [44, 22, 33, 55, 66];
        static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
        static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
        opening_pass(
            GROUPS,
            &[4],
            None,
            PassDecision::Compare(3),
            (&SLOTS[0], &CLAIMS[0]),
            Ok((
                [
                    OuterSupporter,
                    OuterSupporter,
                    OuterSupporter,
                    ComparedOnly,
                    ExpiredAtProjection,
                ],
                4,
                3,
                3,
            )),
            (3, Witnessed),
        )?;
        opening_pass(
            GROUPS,
            &[4],
            None,
            PassDecision::IncompatibleChart(4),
            (&SLOTS[1], &CLAIMS[1]),
            Err(crate::ProtectedHistoryError::Core(
                time_core::FixtureConditionedError::Chart,
            )),
            (3, AvailabilityUnknown),
        )
    }

    /// Check the two-position Windows laboratory request at the joined worker.
    /// Two unmapped peers cannot establish how many operators are working,
    /// even when the declarations happen to differ. A measured sibling still
    /// cannot supply a second vote. `grouped_limits` checks the measured pair.
    /// # Errors
    /// Propagate installation and worker failures.
    /// # Panics
    /// Detect a lost request, manufactured agreement or wrong refusal.
    fn check_lab_pair() -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{AvailabilityUnknown, InsufficientGroups};
        use crate::ProtectedHistoryError::{Core, MappingUnavailable};
        use PassDecision::{CollectionOnly, Compare, Insufficient};
        use time_core::{FixtureConditionedError, QuorumError};
        const CASES: [([u64; 2], PassTrial, PassDecision); 4] = [
            ([0; 2], PassTrial::Unmapped, CollectionOnly),
            ([44; 2], PassTrial::Unmapped, Compare(2)),
            ([44, 22], PassTrial::Unmapped, Compare(2)),
            ([44; 2], PassTrial::Complete, Insufficient(2)),
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        for (index, (labels, trial, decision)) in CASES.into_iter().enumerate() {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                operator_catalogue(labels)?;
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let pass: crate::ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &common,
                trial,
                (&SLOTS[index], &CLAIMS[index]),
                decision,
            )?;
            for (member, label) in pass.series().iter().zip(labels) {
                assert_eq!(
                    member.configuration().declared_operator(),
                    NonZeroU64::new(label).map(time_core::DeclaredOperator::new)
                );
            }
            match (trial, decision) {
                (PassTrial::Unmapped, CollectionOnly) => {
                    assert_quorum(&pass, None);
                    assert_eq!(pass.operator_decision(), None);
                }
                (PassTrial::Unmapped, Compare(2)) => {
                    assert_quorum(&pass, Some((2, AvailabilityUnknown)));
                    assert_eq!(pass.operator_decision(), Some(Err(MappingUnavailable)));
                }
                (PassTrial::Complete, Insufficient(2)) => {
                    assert_quorum(&pass, Some((2, InsufficientGroups)));
                    assert_eq!(
                        pass.operator_decision(),
                        Some(Err(Core(FixtureConditionedError::Quorum(
                            QuorumError::InsufficientWorkingGroups,
                        ))))
                    );
                }
                _ => return Err(Failure::Control),
            }
        }
        Ok(())
    }

    /// A measured pass, a fully unmapped successor and fresh measurements
    /// share the same slots. Retained rows must never vote for the successor.
    /// # Errors
    /// Preserve collection, comparison setup and history inspection failures.
    /// # Panics
    /// Check current refusal, terminal identity, original ages and recovery.
    fn unmapped_after_fit() -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{AvailabilityUnknown, Witnessed};
        use crate::nts_ke_experiment::managed_preview::CatalogueComparison;
        use crate::{ManagedProtectedCatalogueReport, ProtectedHistoryError};
        use PassDecision::{AtCutoff, BeforeCutoff, BeforeFloor, BusyPolicy, Superseded};
        use ProtectedHistoryError::{Core, Deadline, MappingUnavailable, Policy};
        use time_core::FixtureConditionedError::Chronology;
        const CASES: [(PassDecision, ProtectedHistoryError); 5] = [
            (BeforeFloor, Core(Chronology)),
            (Superseded, Policy(SourcePolicyError::Stale)),
            (BusyPolicy, Policy(SourcePolicyError::Contended)),
            (AtCutoff, Deadline),
            (BeforeCutoff, MappingUnavailable),
        ];
        const COUNT: usize = CASES.len() + 2;
        static SLOTS: [WorkerSlot; COUNT] = [const { WorkerSlot::new() }; COUNT];
        static CLAIMS: [ProcessAdmission; COUNT] = [const { ProcessAdmission::new() }; COUNT];
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 44])?;
        let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
        let collect = |index: usize,
                       trial: PassTrial,
                       decision: PassDecision|
         -> Result<ManagedProtectedCatalogueReport, Failure> {
            super::persistent_source::await_processing_floor(
                Instant::now()
                    .checked_add(Duration::from_millis(5))
                    .ok_or(Failure::Deadline)?,
            )?;
            collect_with_decision(
                &authority,
                &positions,
                &common,
                trial,
                (&SLOTS[index], &CLAIMS[index]),
                decision,
            )
        };
        let measured: ManagedProtectedCatalogueReport =
            collect(0, PassTrial::Complete, PassDecision::Compare(3))?;
        assert_quorum(&measured, Some((3, Witnessed)));
        assert!(matches!(measured.operator_decision(), Some(Ok(_))));
        let original: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
        for (index, (decision, expected)) in CASES.into_iter().enumerate() {
            let report: ManagedProtectedCatalogueReport =
                collect(index + 1, PassTrial::Unmapped, decision)?;
            assert_eq!(
                report.operator_decision(),
                Some(Err(expected)),
                "{decision:?}"
            );
            assert_quorum(&report, Some((3, AvailabilityUnknown)));
            let request: CatalogueComparison = decision
                .request(PassTrial::Unmapped)?
                .ok_or(Failure::Control)?;
            assert_eq!(
                report.compare_operators_at(
                    &authority,
                    Instant::now(),
                    request.horizon,
                    request.quorum
                ),
                Err(Policy(SourcePolicyError::Stale))
            );
            check_epoch_prefix(&original, &pass_epochs(&authority, &positions)?, 0);
        }
        let fresh: ManagedProtectedCatalogueReport =
            collect(COUNT - 1, PassTrial::Complete, PassDecision::Compare(3))?;
        assert_quorum(&fresh, Some((3, Witnessed)));
        assert!(matches!(fresh.operator_decision(), Some(Ok(_))));
        check_epoch_prefix(
            &original,
            &pass_epochs(&authority, &positions)?,
            positions.len(),
        );
        Ok(())
    }

    /// Qualify the unmapped decision under the original worker's three-group
    /// request. Use a late restriction on the last sibling and a successor
    /// without a new floor on the first. Neither may be ignored.
    /// # Errors
    /// Preserve setup and acquisition failures.
    /// # Panics
    /// Require the exact cause, no count, no estimate and original work.
    fn unmapped_decisions() -> Result<(), Failure> {
        use crate::ProtectedHistoryError::{
            Core, Deadline, MappingUnavailable, Policy, PowerInvalidated, PowerUnavailable,
        };
        use PassDecision::{
            AtCutoff, BeforeCutoff, BeforeFloor, BusyHistory, BusyPolicy, BusyPower, FinalAttempt,
            Restricted, Resume, Reverse, Superseded,
        };
        use time_core::FixtureConditionedError::Chronology;
        const CASES: [(PassDecision, crate::ProtectedHistoryError); 11] = [
            (BeforeCutoff, MappingUnavailable),
            (AtCutoff, Deadline),
            (BeforeFloor, Core(Chronology)),
            (Reverse, Core(Chronology)),
            (Resume, PowerInvalidated),
            (Restricted, Policy(SourcePolicyError::Disabled)),
            (BusyHistory, Policy(SourcePolicyError::Contended)),
            (BusyPower, PowerUnavailable),
            (BusyPolicy, Policy(SourcePolicyError::Contended)),
            (Superseded, Policy(SourcePolicyError::Stale)),
            (FinalAttempt, MappingUnavailable),
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        for (index, (decision, expected)) in CASES.into_iter().enumerate() {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                operator_catalogue([44, 22, 33, 44])?;
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let pass: crate::ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &common,
                PassTrial::Unmapped,
                (&SLOTS[index], &CLAIMS[index]),
                decision,
            )?;
            assert_eq!(
                pass.operator_decision(),
                Some(Err(expected)),
                "{decision:?}"
            );
            assert_quorum(
                &pass,
                Some((3, ProtectedAgreementKind::AvailabilityUnknown)),
            );
        }
        Ok(())
    }

    /// Exercise the grouped call itself at both accepted population limits.
    /// # Errors
    /// Preserve acquisition or comparison failure.
    /// # Panics
    /// The fourth job dissents when present. The final job must still count.
    fn grouped_limits() -> Result<(), Failure> {
        use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter};
        static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
        static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
        check_lab_pair()?;
        unmapped_decisions()?;
        unmapped_after_fit()?;
        for (index, count, required, depth) in [(0, 2_u8, 2, 2), (1, 16, 9, 15)] {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                if count == 2 {
                    operator_catalogue([44, 22])?
                } else {
                    operator_catalogue([
                        44, 22, 33, 55, 17, 61, 18, 71, 68, 94, 15, 87, 64, 31, 46, 2,
                    ])?
                };
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let pass: crate::ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &common,
                PassTrial::Complete,
                (&SLOTS[index], &CLAIMS[index]),
                PassDecision::Compare(2),
            )?;
            let outcome: crate::ProtectedHistoryComparison = pass
                .operator_decision()
                .ok_or(Failure::Control)?
                .map_err(|_| Failure::Control)?
                .comparison();
            assert!(outcome.by_declared_operator() && outcome.has_common_tick());
            assert_eq!(outcome.threshold().working(), count);
            assert_eq!(outcome.threshold().required(), required);
            assert_eq!(outcome.maximum_depth(), depth);
            assert_quorum(&pass, Some((2, ProtectedAgreementKind::Witnessed)));
            let mut expected: [time_core::FixturePositionRole; 16] = [OuterSupporter; 16];
            expected[3] = ComparedOnly;
            check_operator_members(&pass, &positions, &expected[..usize::from(count)])?;
        }
        Ok(())
    }

    /// Observe authenticated fields on each original series independently of
    /// Core's score. Every first and middle stratum is the same.
    /// # Errors
    /// Reject a missing receipt or unfinished series.
    /// # Panics
    /// Require the cheaper sibling and dissenter to retain their distinct inputs.
    fn check_ranked_headers(pass: &crate::ManagedProtectedCatalogueReport) -> Result<(), Failure> {
        for (index, series) in pass.series().iter().enumerate() {
            let first: &ManagedProtectedReceipt = series.first().ok_or(Failure::Control)?;
            let middle: &ManagedProtectedReceipt = series.middle().ok_or(Failure::Control)?;
            let ManagedProtectedTerminal::Ordinary(last): &ManagedProtectedTerminal =
                series.terminal()
            else {
                return Err(Failure::Control);
            };
            assert_eq!((first.peer_stratum(), middle.peer_stratum()), (2, 2));
            let expected: (u8, u32, u32) = match (pass.population(), index) {
                (4, 1) | (5 | 7, 2) | (16, 15) => (2, 8 << 16, 17 << 16),
                (4, 2) => (1, 0, 0),
                (_, 3) => (2, 0, 0),
                _ => (7, 8 << 16, 16 << 16),
            };
            assert_eq!(
                (
                    last.peer_stratum(),
                    last.peer_root_delay_bits(),
                    last.peer_root_dispersion_bits()
                ),
                expected,
                "authenticated terminal at {index}"
            );
        }
        Ok(())
    }

    /// Read the original position and all participant roles, including after
    /// replacing the current sibling declaration.
    /// # Errors
    /// Preserve an unexpected decision refusal or absence of original inputs.
    /// # Panics
    /// Require the exact original series, never an equivalent replacement.
    fn check_ranked_choice(
        pass: &crate::ManagedProtectedCatalogueReport,
        positions: &[SourceConfigurationSnapshot],
        position: Option<usize>,
    ) -> Result<(), Failure> {
        use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};
        let observation: crate::ProtectedOperatorObservation = pass
            .operator_decision()
            .ok_or(Failure::Control)?
            .map_err(|_: crate::ProtectedHistoryError| Failure::Control)?;
        assert!(observation.principal_requested());
        let comparison: crate::ProtectedHistoryComparison = observation.comparison();
        let (q, working, required, depth): (u8, u8, u8, usize) = match positions.len() {
            4 if position.is_none() => (3, 3, 3, 2),
            4 => (2, 3, 2, 2),
            16 => (2, 16, 9, 15),
            _ => return Err(Failure::Control),
        };
        assert!(comparison.by_declared_operator());
        assert_eq!(comparison.threshold().configured(), q);
        assert_eq!(comparison.threshold().working(), working);
        assert_eq!(comparison.threshold().required(), required);
        assert_eq!(comparison.maximum_depth(), depth);
        let expected: time_core::FixtureOutcomeKind = if position.is_some() {
            time_core::FixtureOutcomeKind::WitnessedFixture
        } else {
            time_core::FixtureOutcomeKind::InsufficientAgreement
        };
        assert_eq!(comparison.outer(), expected);
        assert_eq!(
            observation.comparison().has_common_tick(),
            position.is_some()
        );
        let mut roles: [time_core::FixturePositionRole; 16] = [OuterSupporter; 16];
        roles[3] = ComparedOnly;
        if positions.len() == 4 {
            roles[2] = Sibling;
        }
        if position.is_none() {
            roles[..2].fill(ComparedOnly);
        }
        check_operator_members(pass, positions, &roles[..positions.len()])?;
        check_original_principal(pass, position)
    }

    /// Bind a ranking to the original series, even after earlier inputs expired.
    /// # Errors
    /// Reject a missing winner or absent original series.
    /// # Panics
    /// Refuse an unexpected principal or substitution of an equal-valued series.
    fn check_original_principal(
        pass: &crate::ManagedProtectedCatalogueReport,
        position: Option<usize>,
    ) -> Result<(), Failure> {
        let Some(winner): Option<usize> = position else {
            assert!(pass.initial_principal().is_none());
            return Ok(());
        };
        let original: &ManagedProtectedSeriesReport =
            pass.series().get(winner).ok_or(Failure::Control)?;
        assert!(
            std::ptr::eq(pass.initial_principal().ok_or(Failure::Control)?, original),
            "initial principal must use the terminal stratum"
        );
        Ok(())
    }

    /// Inspect the actual numerical result before any closing fault injection.
    /// # Panics
    /// Refuse an early rejection or an estimate staged for a different demand.
    fn check_staged_estimate(
        trial: PassTrial,
        decision: PassDecision,
        staged: Option<&time_core::FixtureConditionedCombination>,
        offsets: Option<&time_core::FixtureOperatorSupport>,
    ) {
        use time_core::FixtureCombinationSourceStatus::{
            Contributor, OutsideWitness, Principal, RateExcluded,
        };
        assert_eq!(
            offsets.is_some(),
            matches!(
                trial,
                PassTrial::Support { .. }
                    | PassTrial::Opening {
                        request: OpeningRequest::Support(_),
                        ..
                    }
            )
        );
        if let PassTrial::Opening {
            request: OpeningRequest::Ranked(PassCalculation::Supported(_)),
            ..
        } = trial
        {
            if decision == PassDecision::Compare(4) {
                assert!(staged.is_none());
            } else {
                assert!(
                    staged.is_some_and(
                        |estimate: &time_core::FixtureConditionedCombination| -> bool {
                            estimate.principal_position() == 2
                                && estimate.statuses()
                                    == [
                                        OutsideWitness,
                                        Contributor,
                                        Principal,
                                        OutsideWitness,
                                        OutsideWitness,
                                        Contributor,
                                        OutsideWitness,
                                    ]
                        }
                    ),
                    "staged estimate lost the original catalogue positions"
                );
            }
            return;
        }
        let PassTrial::Ranked {
            calculation:
                mode @ (PassCalculation::Pulses
                | PassCalculation::Filter
                | PassCalculation::Supported(_)),
            ..
        } = trial
        else {
            assert!(staged.is_none());
            return;
        };
        if matches!(
            decision,
            PassDecision::Compare(3) | PassDecision::DisputedMapping
        ) {
            assert!(staged.is_none());
            return;
        }
        let first: time_core::FixtureCombinationSourceStatus = if mode == PassCalculation::Filter {
            RateExcluded
        } else {
            Contributor
        };
        assert!(
            staged.is_some_and(|value: &time_core::FixtureConditionedCombination| -> bool {
                value.principal_position() == 1
                    && value.statuses() == [first, Principal, OutsideWitness, OutsideWitness]
            })
        );
    }

    /// Read the original committed projection at the historical decision time.
    /// Both server timestamps moved equally. Check the exact phase shift, then
    /// use a direct Q33 conversion independent of the conditioned adapter.
    /// # Panics
    /// Require the authenticated pulse and a nonzero residual on each fit.
    fn projected_pair_input(view: &time_core::FixtureConditionedView<'_>, shift: i32) -> [f64; 4] {
        let fit: &time_core::ConditionedProjection<'_> = view.fit();
        let q33: i32 = -570_416_573 + shift;
        let pulse_matches: bool =
            fit.newest_row().corrected_phase_numerator() == i128::from(q33) * 1_000_000_000;
        assert!(pulse_matches, "authenticated phase shift");
        let phase: f64 = f64::from(q33) / 8_589_934_592.0 + fit.phase_correction_seconds().value();
        let terms: time_core::FixtureProjectionTerms = view.terms();
        let distance: f64 = terms.half_delay_seconds()
            + terms.dispersion_seconds()
            + terms.skew_seconds_per_second() * fit.elapsed().seconds();
        let sd: f64 = fit.report().rate_standard_error().value();
        assert!(
            distance > 0.0 && sd > 0.0 && fit.report().weighted_seconds_squared().value() > 0.0
        );
        [phase, distance, fit.report().frequency_ratio().value(), sd]
    }

    /// Cross-multiply the two actual denominators instead of forming reciprocals.
    /// Exclusion leaves only B, while all original positions retain their roles.
    /// # Errors
    /// Propagate unavailable original histories or a refused historical projection.
    /// # Panics
    /// Detect substituted weights, flat fits, a copied endpoint or duplicate vote.
    fn check_joined_means(
        authority: &SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
        pass: &crate::ManagedProtectedCatalogueReport,
        horizon: time_domain::MonotonicDurationNs,
        filtered: bool,
    ) -> Result<(), Failure> {
        use crate::nts_ke_experiment::SourceHistory;
        use std::sync::MutexGuard;
        use time_core::{
            FixtureConditionedCombination, FixtureConditionedError, FixtureConditionedView,
        };
        let observation: crate::ProtectedOperatorObservation = pass
            .operator_decision()
            .ok_or(Failure::Control)?
            .map_err(|_: crate::ProtectedHistoryError| Failure::Control)?;
        let estimate: &FixtureConditionedCombination =
            pass.combined_estimate().ok_or(Failure::Control)?;
        let first: MutexGuard<'_, SourceHistory> = authority
            .history_slot(&positions[0])
            .map_err(Failure::SourcePolicy)?;
        let other: MutexGuard<'_, SourceHistory> = authority
            .history_slot(&positions[1])
            .map_err(Failure::SourcePolicy)?;
        let failed = |_: FixtureConditionedError| -> Failure { Failure::Control };
        let at: time_domain::MonotonicNs = first
            .comparison_time(observation.projected_at())
            .map_err(failed)?;
        let left: FixtureConditionedView<'_> =
            first.project_on(&first, at, horizon).map_err(failed)?;
        let right: FixtureConditionedView<'_> =
            other.project_on(&first, at, horizon).map_err(failed)?;
        let [pa, da, ra, sa]: [f64; 4] = projected_pair_input(&left, 1 << 23);
        let [pb, db, rb, sb]: [f64; 4] = projected_pair_input(&right, -(1 << 22));
        assert!(da < db && ra > 0.0 && rb < 0.0);
        for (value, a, b, divisor_a, divisor_b) in [
            (estimate.phase_seconds(), pa, pb, da, db),
            (
                estimate.phase_rate_seconds_per_second(),
                ra,
                rb,
                sa * sa,
                sb * sb,
            ),
        ] {
            let expected: f64 = if filtered {
                b
            } else {
                (a * divisor_b + b * divisor_a) / (divisor_a + divisor_b)
            };
            let tolerance: f64 = 32.0 * f64::EPSILON * 1.0_f64.max(a.abs()).max(b.abs());
            assert!((expected - a).abs() > tolerance);
            assert!(filtered || (expected - b).abs() > tolerance);
            assert!(
                (value - expected).abs() <= tolerance,
                "joined weighted estimate"
            );
        }
        Ok(())
    }

    /// Every trial has a distinct process owner, including restored success.
    const WEIGHTED_TRIALS: usize = 25;

    /// Original, changed and restored inputs with independently expected refusals.
    fn weighted_cases() -> [(
        PassCalculation,
        PassDecision,
        Option<crate::ProtectedHistoryError>,
    ); WEIGHTED_TRIALS] {
        use crate::ProtectedHistoryError::{
            Combination, Core, MappingWithdrawn, Policy, PowerInvalidated,
        };
        use PassCalculation::{Filter, Flat, OutsideCalendar, Pulses, Supported};
        use PassDecision::{
            Compare, DistanceAtClose, DistanceEarly, DistanceWithin, Expired, Restricted, Resume,
        };
        use time_core::FixtureOperatorFaultBudget::{NoFaults, OneFault};
        use time_core::{
            FixtureCombinationDenominatorField, FixtureCombinationError,
            FixtureConditionedCombinationError, FixtureConditionedError,
        };
        let excessive: crate::ProtectedHistoryError = Core(FixtureConditionedError::ExcessDistance);
        let flat: crate::ProtectedHistoryError =
            Combination(FixtureConditionedCombinationError::Reduction(
                FixtureCombinationError::ZeroDenominator {
                    index: 0,
                    field: FixtureCombinationDenominatorField::RateStandardDeviation,
                },
            ));
        [
            (
                OutsideCalendar,
                Compare(2),
                Some(Policy(SourcePolicyError::Stale)),
            ),
            (Pulses, Compare(2), None),
            (Pulses, Compare(3), None),
            (Supported(OneFault), Compare(2), None),
            (Supported(NoFaults), Compare(2), None),
            (Supported(OneFault), Compare(3), None),
            (
                Supported(OneFault),
                PassDecision::WithdrawMapping(2),
                Some(MappingWithdrawn),
            ),
            (
                Supported(OneFault),
                PassDecision::WithdrawMapping(3),
                Some(MappingWithdrawn),
            ),
            (Flat, Compare(2), Some(flat)),
            (Filter, Compare(2), None),
            (
                Pulses,
                Restricted,
                Some(Policy(SourcePolicyError::Disabled)),
            ),
            (Pulses, Resume, Some(PowerInvalidated)),
            (
                Pulses,
                Expired,
                Some(Core(FixtureConditionedError::Expired)),
            ),
            (Pulses, DistanceEarly, Some(excessive)),
            (Pulses, DistanceWithin, None),
            (Pulses, DistanceAtClose, Some(excessive)),
            (
                Filter,
                PassDecision::WithdrawMapping(0),
                Some(MappingWithdrawn),
            ),
            (
                Pulses,
                PassDecision::WithdrawMapping(1),
                Some(MappingWithdrawn),
            ),
            (
                Pulses,
                PassDecision::WithdrawMapping(2),
                Some(MappingWithdrawn),
            ),
            (
                Pulses,
                PassDecision::WithdrawMapping(3),
                Some(MappingWithdrawn),
            ),
            (Pulses, PassDecision::ReissueMapping, Some(MappingWithdrawn)),
            (Pulses, PassDecision::BusyMapping, Some(MappingWithdrawn)),
            (
                Pulses,
                PassDecision::DisputedMapping,
                Some(MappingWithdrawn),
            ),
            (
                Pulses,
                PassDecision::RestrictedWithdrawn,
                Some(Policy(SourcePolicyError::Disabled)),
            ),
            (Pulses, Compare(2), None),
        ]
    }

    /// Read back all four intervals at the projection instant directly from
    /// the retained numerical rows. Do not consult any Engine decision.
    /// # Errors
    /// Propagate a missing or unprojectable owner.
    /// # Panics
    /// Reject a mismatched catalogue width.
    fn support_intervals(probe: &PassProbe<'_>) -> Result<[(i64, i64); 4], Failure> {
        let mut bounds: [(i64, i64); 4] = [(0, 0); 4];
        let live: [usize; 4] = if let PassTrial::Opening {
            expired, missing, ..
        } = probe.trial
        {
            assert_eq!(probe.positions.len(), 7);
            if missing.is_some() {
                assert_eq!(expired, [4, 6]);
            } else {
                assert_eq!(expired, [0, 4, 6]);
            }
            [1, 2, 3, 5]
        } else {
            assert_eq!(probe.positions.len(), bounds.len());
            [0, 1, 2, 3]
        };
        for (pair, index) in bounds.iter_mut().zip(live) {
            *pair = support_interval(probe, index)?;
        }
        Ok(bounds)
    }

    /// Project one independently selected original before the population locks.
    /// # Errors
    /// Preserve contention, missing history, time and projection refusals.
    fn support_interval(probe: &PassProbe<'_>, index: usize) -> Result<(i64, i64), Failure> {
        use time_domain::{MonotonicDurationNs, MonotonicNs};
        let instant: Instant = probe.projected.get().ok_or(Failure::Control)?;
        let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_: time_domain::DomainError| Failure::Deadline)?;
        let member: &SourceConfigurationSnapshot =
            probe.positions.get(index).ok_or(Failure::Control)?;
        let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = probe
            .authority
            .history_slot(member)
            .map_err(Failure::SourcePolicy)?;
        let at: MonotonicNs = slot
            .comparison_time(instant)
            .map_err(|_| Failure::Control)?;
        let core: &time_core::FixtureConditionedSource =
            slot.committed().ok_or(Failure::Control)?;
        let latest: &time_core::ExactObservationRow = core
            .history()
            .original_rows()
            .last()
            .ok_or(Failure::Control)?;
        let view: time_core::FixtureConditionedView<'_> = core
            .project_latest(latest, at, horizon)
            .map_err(|_| Failure::Control)?;
        Ok((view.interval().lower(), view.interval().upper()))
    }

    /// Reproject the four retained originals without using the comparison's
    /// witness, roles or support calculation. The declared sibling is position
    /// one for standalone support and position two for the combined estimate.
    /// In the split trial each disjoint pair has fewer than three votes.
    /// # Errors
    /// Preserve absent state or refusal of any independent projection.
    /// # Panics
    /// Require the staged bounds, original demand and the exact group count.
    fn check_support_geometry(
        probe: &PassProbe<'_>,
        standalone: Option<time_core::FixtureOperatorSupport>,
        estimate: Option<&time_core::FixtureConditionedCombination>,
    ) -> Result<(), Failure> {
        use time_core::{
            FixtureOperatorFaultBudget::{self, OneFault},
            FixtureOperatorSupport,
        };
        let (budget, split, support): (FixtureOperatorFaultBudget, bool, FixtureOperatorSupport) =
            match (probe.trial, estimate) {
                (
                    PassTrial::Opening {
                        request: OpeningRequest::Support(budget),
                        ..
                    },
                    None,
                ) => (budget, false, standalone.ok_or(Failure::Control)?),
                (PassTrial::Support { budget, split }, None) => {
                    (budget, split, standalone.ok_or(Failure::Control)?)
                }
                (
                    PassTrial::Ranked {
                        calculation: PassCalculation::Supported(budget),
                        ..
                    }
                    | PassTrial::Opening {
                        request: OpeningRequest::Ranked(PassCalculation::Supported(budget)),
                        ..
                    },
                    Some(value),
                ) => (
                    budget,
                    false,
                    value.operator_support().ok_or(Failure::Control)?,
                ),
                (_, Some(value)) => {
                    assert!(value.operator_support().is_none());
                    assert!(value.maximum_displacement_q33().is_none());
                    return Ok(());
                }
                (_, None) => return Ok(()),
            };
        let bounds: [(i64, i64); 4] = support_intervals(probe)?;
        let overlap = |a: usize, b: usize| -> Option<(i64, i64)> {
            let low: i64 = bounds[a].0.max(bounds[b].0);
            let high: i64 = bounds[a].1.min(bounds[b].1);
            (low <= high).then_some((low, high))
        };
        assert_eq!(support.budget(), budget);
        if matches!(probe.trial, PassTrial::Opening { .. }) {
            // A single bad group permits three-of-four support, even
            // when the independently configured minimum is four.
            let (lo, hi): (i64, i64) = overlap(0, 1).ok_or(Failure::Control)?;
            let triple: (i64, i64) = (lo.max(bounds[3].0), hi.min(bounds[3].1));
            assert!(triple.0 <= triple.1);
            assert!(
                [0, 1, 3]
                    .into_iter()
                    .all(|i: usize| overlap(i, 2).is_none())
            );
            assert_eq!(support.working(), 4);
            assert_eq!(budget, OneFault);
            assert!(
                support.bounds_q33() == Some(triple),
                "three original supporters"
            );
            if let Some(combined) = estimate {
                check_displacement_about_mean(combined, triple);
            }
        } else if split {
            assert!(overlap(0, 1).is_some() && overlap(2, 3).is_some());
            for i in [0, 1] {
                assert!(overlap(i, 2).is_none() && overlap(i, 3).is_none());
            }
            assert_eq!(support.working(), 4);
            assert_eq!(support.bounds_q33(), None);
        } else {
            let second: usize = if estimate.is_some() { 1 } else { 2 };
            let pair: (i64, i64) = overlap(0, second).ok_or(Failure::Control)?;
            assert!(overlap(0, 3).is_none() && overlap(second, 3).is_none());
            assert_eq!(support.working(), 3);
            assert!(
                support.bounds_q33() == (budget == OneFault).then_some(pair),
                "conditional support changed at the original projection"
            );
            if let Some(combined) = estimate {
                if budget == OneFault {
                    check_displacement_about_mean(combined, pair);
                } else {
                    assert!(combined.maximum_displacement_q33().is_none());
                }
            }
        }
        Ok(())
    }

    /// Bracket the combined phase between adjacent ticks without using Core's
    /// endpoint conversion. Even a sub-tick error crossing a tick leaves both
    /// ends within two ticks of the lower bracket. The fixture is off center.
    /// # Panics
    /// Detect a bound about the midpoint or a lost extreme at the staged close.
    fn check_displacement_about_mean(
        combined: &time_core::FixtureConditionedCombination,
        (low, high): (i64, i64),
    ) {
        const SCALE: f64 = 8_589_934_592.0;
        let ticks: f64 = combined.phase_seconds() * SCALE;
        let error: f64 = combined.phase_roundoff_seconds() * SCALE;
        let mut lower: i32 = i32::MIN;
        let mut upper: i32 = i32::MAX;
        assert!(f64::from(lower) <= ticks && ticks < f64::from(upper));
        assert!((0.0..1.0).contains(&error));
        while upper.abs_diff(lower) > 1 {
            let mid: i32 = lower.midpoint(upper);
            if f64::from(mid) <= ticks {
                lower = mid;
            } else {
                upper = mid;
            }
        }
        let from_low: u64 = low.abs_diff(i64::from(lower));
        let from_high: u64 = high.abs_diff(i64::from(lower));
        let furthest: u64 = from_low.max(from_high);
        assert!(from_low.abs_diff(from_high) > 8);
        assert!(furthest.abs_diff(high.abs_diff(low) / 2) > 4);
        assert!(
            combined
                .maximum_displacement_q33()
                .is_some_and(|radius: u64| -> bool {
                    radius >= furthest && radius.abs_diff(furthest) <= 2
                }),
            "conditional displacement must cover the combined phase"
        );
    }

    /// Exercise the guarded support decision independently of ranking. The
    /// second position alone crosses the ceiling late, despite being a sibling.
    /// # Errors
    /// Preserve unexpected setup, submission, history or report failures.
    /// # Panics
    /// Require the original roles, selective withdrawal and no partial result.
    fn check_support_pass() -> Result<(), Failure> {
        use crate::ProtectedHistoryError::{Core, MappingWithdrawn};
        use PassDecision::{Compare, DistanceAtClose, DistanceWithin, WithdrawMapping};
        use time_core::FixtureOperatorFaultBudget::{NoFaults, OneFault};
        use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};
        static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
        static CLAIMS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
        let excess: crate::ProtectedHistoryError =
            Core(time_core::FixtureConditionedError::ExcessDistance);
        for (index, (budget, split, edge, refusal)) in [
            (OneFault, false, DistanceWithin, None),
            (OneFault, false, DistanceAtClose, Some(excess)),
            (OneFault, false, WithdrawMapping(1), Some(MappingWithdrawn)),
            (NoFaults, false, Compare(2), None),
            (OneFault, true, Compare(3), None),
            (OneFault, false, Compare(2), None),
        ]
        .into_iter()
        .enumerate()
        {
            let labels: [u64; 4] = if split {
                [44, 11, 22, 55]
            } else {
                [44, 44, 22, 55]
            };
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                operator_catalogue(labels)?;
            let clock: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let pass: crate::ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &clock,
                PassTrial::Support { budget, split },
                (&SLOTS[index], &CLAIMS[index]),
                edge,
            )?;
            let outcome: Result<crate::ProtectedOperatorObservation, crate::ProtectedHistoryError> =
                pass.operator_decision().ok_or(Failure::Control)?;
            assert_eq!(outcome.err(), refusal, "{edge:?}");
            if let Ok(value) = outcome {
                assert_eq!(value.comparison().maximum_depth(), 2);
                let roles: [time_core::FixturePositionRole; 4] = if split {
                    [ComparedOnly; 4]
                } else {
                    [OuterSupporter, Sibling, OuterSupporter, ComparedOnly]
                };
                check_operator_members(&pass, &positions, &roles)?;
            }
        }
        Ok(())
    }

    /// Require an actual combined estimate before exercising each late refusal.
    /// The duplicated operator and the dissenting final position never contribute.
    /// # Errors
    /// Preserve missing inputs and genuine acquisition or inspection failures.
    /// # Panics
    /// Reject a partial result, changed vote, leaked principal or renewed lifetime.
    fn check_weighted_pass() -> Result<(), Failure> {
        use PassCalculation::Filter;
        use PassDecision::{Compare, Expired};
        static SLOTS: [WorkerSlot; WEIGHTED_TRIALS] =
            [const { WorkerSlot::new() }; WEIGHTED_TRIALS];
        static CLAIMS: [ProcessAdmission; WEIGHTED_TRIALS] =
            [const { ProcessAdmission::new() }; WEIGHTED_TRIALS];
        for (index, (calculation, decision, refusal)) in weighted_cases().into_iter().enumerate() {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                operator_catalogue([44, 22, 44, 55])?;
            let trial: PassTrial = PassTrial::Ranked {
                preferred: 1,
                calculation,
                end: if decision == Expired {
                    Some(
                        Instant::now()
                            .checked_add(AGE / 2)
                            .ok_or(Failure::Deadline)?,
                    )
                } else {
                    None
                },
            };
            let clock: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let pass: crate::ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &clock,
                trial,
                (&SLOTS[index], &CLAIMS[index]),
                decision,
            )?;
            check_ranked_headers(&pass)?;
            assert_eq!(
                pass.operator_decision().ok_or(Failure::Control)?.err(),
                refusal,
                "{trial:?} {decision:?}"
            );
            if refusal.is_some() {
                assert!(pass.initial_principal().is_none() && pass.combined_estimate().is_none());
            } else if decision == Compare(3) {
                check_ranked_choice(&pass, &positions, None)?;
                assert!(pass.combined_estimate().is_none());
            } else {
                check_ranked_choice(&pass, &positions, Some(1))?;
                check_joined_means(
                    &authority,
                    &positions,
                    &pass,
                    decision.request(trial)?.ok_or(Failure::Control)?.horizon,
                    calculation == Filter,
                )?;
            }
        }
        Ok(())
    }

    /// With the common path removed, terminal scores compare denominators
    /// 26 vs 22 at weight one, 21 vs 22 at zero. Growth below two microseconds
    /// cannot reverse either inequality. Only original supporters may win.
    /// # Errors
    /// Preserve setup errors or a missing historical decision.
    /// # Panics
    /// Reject a fabricated winner, a skipped last source or a leaked decision.
    fn check_ranked_pass() -> Result<(), Failure> {
        use crate::ProtectedHistoryError::{Core, Deadline, Policy, PowerInvalidated};
        use PassDecision::{AtCutoff, Compare, Expired, PastHorizon, Restricted, Resume, Reverse};
        use time_core::FixtureConditionedError::{Chronology, Expired as Stale, Projection};
        static SLOTS: [WorkerSlot; 12] = [const { WorkerSlot::new() }; 12];
        static CLAIMS: [ProcessAdmission; 12] = [const { ProcessAdmission::new() }; 12];
        let limit: crate::ProtectedHistoryError = Core(Projection(
            time_core::ConditionedProjectionError::BeyondHorizon,
        ));
        let blocked: crate::ProtectedHistoryError = Policy(SourcePolicyError::Disabled);
        let overflow: crate::ProtectedHistoryError =
            crate::ProtectedHistoryError::Principal(time_core::FixturePrincipalError::Arithmetic {
                step: time_core::FixturePrincipalStep::StratumPenalty,
                source: time_core::FitError::Arithmetic {
                    stage: time_core::ArithmeticStage::Principal,
                    operation: time_core::ArithmeticOperation::Multiply,
                    issue: time_core::ArithmeticIssue::NonFinite,
                },
            });
        for (index, (decision, expected)) in [
            (Compare(2), Ok(Some(1_usize))),
            (PassDecision::DistanceOnly, Ok(Some(0))),
            (Compare(3), Ok(None)),
            (Compare(2), Ok(Some(15))),
            (AtCutoff, Err(Deadline)),
            (Reverse, Err(Core(Chronology))),
            (PastHorizon, Err(limit)),
            (Expired, Err(Core(Stale))),
            (Resume, Err(PowerInvalidated)),
            (Restricted, Err(blocked)),
            (PassDecision::PenaltyOverflow, Err(overflow)),
            (
                PassDecision::WithdrawMapping(2),
                Err(crate::ProtectedHistoryError::MappingWithdrawn),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut authority, positions): (
                SourcePolicyAuthority,
                Vec<SourceConfigurationSnapshot>,
            ) = if index == 3 {
                operator_catalogue([
                    44, 22, 33, 55, 17, 61, 18, 71, 68, 94, 15, 87, 64, 31, 46, 2,
                ])?
            } else {
                operator_catalogue([44, 22, 44, 55])?
            };
            let trial: PassTrial = PassTrial::Ranked {
                calculation: PassCalculation::Rank,
                preferred: if index == 3 { 15 } else { 1 },
                end: if decision == Expired {
                    Some(
                        Instant::now()
                            .checked_add(AGE / 2)
                            .ok_or(Failure::Deadline)?,
                    )
                } else {
                    None
                },
            };
            let clock: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let pass: crate::ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &clock,
                trial,
                (&SLOTS[index], &CLAIMS[index]),
                decision,
            )?;
            check_ranked_headers(&pass)?;
            let result: Result<crate::ProtectedOperatorObservation, crate::ProtectedHistoryError> =
                pass.operator_decision().ok_or(Failure::Control)?;
            assert_eq!(result.err(), expected.err(), "{decision:?}");
            let Ok(position): Result<Option<usize>, crate::ProtectedHistoryError> = expected else {
                assert!(pass.initial_principal().is_none());
                continue;
            };
            check_ranked_choice(&pass, &positions, position)?;
            let observation: crate::ProtectedOperatorObservation =
                result.map_err(|_: crate::ProtectedHistoryError| Failure::Control)?;
            if index == 0 {
                check_operator_revision(
                    &mut authority,
                    &positions,
                    2,
                    &pass,
                    observation.projected_at(),
                    decision.request(trial)?.ok_or(Failure::Control)?.horizon,
                    observation.comparison(),
                )?;
                check_ranked_choice(&pass, &positions, position)?;
            }
        }
        Ok(())
    }

    /// Each controlled invocation must use a previously unclaimed process slot.
    const CLOSING_TRIALS: usize = 22;

    /// Expected first refusal, if any, for every acquisition and closing script.
    fn closing_cases() -> [(
        PassDecision,
        PassTrial,
        Option<crate::ProtectedHistoryError>,
    ); CLOSING_TRIALS] {
        use crate::ProtectedHistoryError::{
            Core, Deadline, MappingUnavailable, Policy, PowerInvalidated, PowerUnavailable,
        };
        use PassDecision::{
            AtCutoff, AtHorizon, BeforeCutoff, BeforeFloor, BusyHistory, BusyPolicy, BusyPower,
            Compare, Expired, LastValid, PastHorizon, Restricted, Resume, Reverse,
        };
        use time_core::{FixtureConditionedError, QuorumError};
        [
            (Compare(3), PassTrial::Complete, None),
            (Compare(3), PassTrial::Split, None),
            (Compare(3), PassTrial::Complete, None),
            (Compare(2), PassTrial::Complete, None),
            (
                PassDecision::Insufficient(4),
                PassTrial::Complete,
                Some(Core(FixtureConditionedError::Quorum(
                    QuorumError::InsufficientWorkingGroups,
                ))),
            ),
            (BeforeCutoff, PassTrial::Complete, None),
            (AtCutoff, PassTrial::Complete, Some(Deadline)),
            (
                BeforeFloor,
                PassTrial::Complete,
                Some(Core(FixtureConditionedError::Chronology)),
            ),
            (
                Reverse,
                PassTrial::Complete,
                Some(Core(FixtureConditionedError::Chronology)),
            ),
            (LastValid, PassTrial::Complete, None),
            (AtHorizon, PassTrial::Complete, None),
            (
                PastHorizon,
                PassTrial::Complete,
                Some(Core(FixtureConditionedError::Projection(
                    time_core::ConditionedProjectionError::BeyondHorizon,
                ))),
            ),
            (
                Expired,
                PassTrial::Complete,
                Some(Core(FixtureConditionedError::Expired)),
            ),
            (Resume, PassTrial::Complete, Some(PowerInvalidated)),
            (
                Restricted,
                PassTrial::Complete,
                Some(Policy(SourcePolicyError::Disabled)),
            ),
            (
                BusyHistory,
                PassTrial::Complete,
                Some(Policy(SourcePolicyError::Contended)),
            ),
            (
                BusyPolicy,
                PassTrial::Complete,
                Some(Policy(SourcePolicyError::Contended)),
            ),
            (BusyPower, PassTrial::Complete, Some(PowerUnavailable)),
            (
                Compare(3),
                PassTrial::Partial,
                Some(Policy(SourcePolicyError::InvalidSelection)),
            ),
            (Compare(3), PassTrial::Unmapped, Some(MappingUnavailable)),
            (
                Compare(3),
                PassTrial::WithdrawLast,
                Some(Policy(SourcePolicyError::Stale)),
            ),
            (
                PassDecision::WithdrawMapping(3),
                PassTrial::Complete,
                Some(crate::ProtectedHistoryError::MappingWithdrawn),
            ),
        ]
    }

    /// Check a missing operator declaration before reserving a worker.
    /// # Errors
    /// Propagate setup and unexpected collection results.
    /// # Panics
    /// Require the configuration refusal and zero submissions.
    fn refuse_missing_operator() -> Result<(), Failure> {
        static REFUSED: WorkerSlot = WorkerSlot::new();
        let (unlabelled, selection): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([0; 4])?;
        let calls: Cell<usize> = Cell::new(0);
        let deadline: Instant = Instant::now()
            .checked_add(super::WAIT)
            .ok_or(Failure::Deadline)?;
        let failure: SourceProtectedProbeFailure = refused_pass(
            &unlabelled,
            &selection,
            deadline,
            &REFUSED,
            &calls,
            PassDecision::Compare(3),
        )?;
        assert_eq!(
            failure.source_policy_error(),
            Some(SourcePolicyError::InvalidSelection)
        );
        assert_eq!(calls.get(), 0);
        Ok(())
    }

    /// Measure each real projection and close, including the exact independent
    /// history that must survive when the successor is refused.
    /// # Panics
    /// Require the original suppliers of the current pass exclusively.
    fn observe_return(
        probe: &PassProbe<'_>,
        next: &[Arc<HistoryMappingOwner>],
        reads: &mut Vec<crate::nts_ke_experiment::managed_preview::CatalogueRead>,
        first: &mut Option<Vec<PassEpoch>>,
        edge: crate::nts_ke_experiment::managed_preview::CatalogueRead,
    ) -> Instant {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead::{Closing, Projection};
        let original: bool = reads.len() < 2;
        if edge == Projection && reads.is_empty() && !probe.trial.missing_fit() {
            *first = pass_epochs(probe.authority, probe.measured()).ok();
            assert!(first.is_some());
        }
        for issuer in probe.issuers {
            assert_eq!(issuer.gate_is_held(), original && edge == Closing);
        }
        for issuer in next {
            assert_eq!(issuer.gate_is_held(), !original && edge == Closing);
        }
        let at: Instant = Instant::now();
        if edge == Closing && original {
            if probe.trial == PassTrial::Unmapped {
                assert!(probe.issuers.is_empty());
                probe.assert_population_gates();
            }
            assert_eq!(probe.checked.replace(Some(at)), None);
        }
        reads.push(edge);
        at
    }

    /// Check all first-pass effects before and after genuine replacement.
    /// # Errors
    /// Preserve missing history, report or timing evidence.
    /// # Panics
    /// Fail on a leaked estimate, a changed refused position or a reused original.
    fn check_return_history(
        probe: &PassProbe<'_>,
        pair: &crate::ManagedProtectedCataloguePairReport,
        prior: &[PassEpoch],
        trial: ReturnTrial,
        committed: usize,
    ) -> Result<(), Failure> {
        use crate::{ProtectedHistoryError, ProtectedOperatorObservation};
        let first: &crate::ManagedProtectedCatalogueReport = pair.first();
        let decision: ProtectedOperatorObservation = first
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        assert_eq!(Some(decision.checked_at()), probe.checked.get());
        assert!(decision.combination_requested());
        assert_eq!(
            first.combined_estimate().is_some(),
            trial != ReturnTrial::Disagreement
        );
        assert_eq!(
            decision.comparison().has_common_tick(),
            trial != ReturnTrial::Disagreement
        );
        let after: Vec<PassEpoch> = pass_epochs(probe.authority, probe.positions)?;
        check_epoch_prefix(prior, &after, committed);
        let request: crate::nts_ke_experiment::managed_preview::CatalogueComparison = probe
            .decision
            .request(probe.trial)?
            .ok_or(Failure::Control)?;
        let historical: Result<crate::ProtectedHistoryComparison, ProtectedHistoryError> = first
            .compare_operators_at(
                probe.authority,
                decision.projected_at(),
                request.horizon,
                request.quorum,
            );
        if committed != 0 {
            assert_eq!(
                historical,
                Err(ProtectedHistoryError::Policy(SourcePolicyError::Stale))
            );
        } else if trial == ReturnTrial::Restricted {
            assert_eq!(
                historical,
                Err(ProtectedHistoryError::Policy(SourcePolicyError::Disabled))
            );
        } else {
            assert_eq!(historical, Ok(decision.comparison()));
        }
        assert_eq!(first.operator_decision(), Some(Ok(decision)));
        Ok(())
    }

    /// Check the unchanged chart and different original jobs at every new position.
    /// # Errors
    /// Preserve missing receipt or chart failures.
    /// # Panics
    /// Do not accept replay or replacement of the original chart.
    fn check_fresh_jobs(
        first: &crate::ManagedProtectedCatalogueReport,
        second: &crate::ManagedProtectedCatalogueReport,
    ) -> Result<(), Failure> {
        for (before, after) in first.series().iter().zip(second.series()) {
            let old: &ManagedProtectedReceipt = before.first().ok_or(Failure::Control)?;
            let fresh: &ManagedProtectedReceipt = after.first().ok_or(Failure::Control)?;
            assert!(Arc::ptr_eq(
                old.original_worker_history()
                    .pair_chart()
                    .ok_or(Failure::Control)?,
                fresh
                    .original_worker_history()
                    .pair_chart()
                    .ok_or(Failure::Control)?
            ));
            assert!(
                !fresh.same_invocation(old)
                    && !fresh.same_ke_association(old)
                    && !fresh.same_exchange(old)
            );
        }
        Ok(())
    }

    /// A refused second preparation must preserve its exact first failure.
    /// # Errors
    /// Propagate any absent failure record.
    /// # Panics
    /// Refuse a submitted prefix, a false idle signal or a different cause.
    fn check_refused_handoff(
        second: &crate::ManagedProtectedCatalogueReport,
        trial: ReturnTrial,
        sent: usize,
    ) -> Result<(), Failure> {
        use crate::ProtectedHistoryError::Policy;
        use ReturnTrial::{Cutoff, IdleResume, Restricted};
        assert_eq!(sent, second.population());
        assert!(second.series().is_empty());
        assert_eq!(
            second.idle_interruption(),
            (trial == IdleResume).then_some(ManagedPowerObservation::Invalidated)
        );
        let failure: &SourceProtectedProbeFailure =
            second.interruption().ok_or(Failure::Control)?;
        match trial {
            Restricted => assert_eq!(
                failure.source_policy_error(),
                Some(SourcePolicyError::Disabled)
            ),
            Cutoff => assert_eq!(failure.labels(), ("currentness", "deadline")),
            _ => assert_eq!(failure.labels(), ("currentness", "control")),
        }
        assert_eq!(
            second.operator_decision(),
            Some(Err(Policy(SourcePolicyError::InvalidSelection)))
        );
        Ok(())
    }

    /// Check the original request on each returned pass against the trial,
    /// even when the successor stopped before its first submission.
    /// # Errors
    /// Reject use for a reacquisition with separate population expectations.
    /// # Panics
    /// Never promote a bare collection, a previous witness or a refused close.
    fn check_pair_status(
        pair: &crate::ManagedProtectedCataloguePairReport,
        trial: ReturnTrial,
    ) -> Result<(), Failure> {
        use ProtectedAgreementKind::{AvailabilityUnknown, BelowMinimum, NoMajority, Witnessed};
        use ReturnTrial::{
            CommittedCollection, Cutoff, Disagreement, FinalRefusal, FirstWithdrawn, IdleResume,
            Interrupted, Missing, Mixed, Refresh, Restricted, Reversed, SecondWithdrawn, Unmapped,
        };
        let original: Option<(u8, ProtectedAgreementKind)> = match trial {
            Unmapped | CommittedCollection | Mixed | FinalRefusal => None,
            Disagreement | Refresh(RefreshTrial::Unanimous) => Some((3, BelowMinimum)),
            Missing
            | FirstWithdrawn
            | Refresh(RefreshTrial::FirstWithdrawn | RefreshTrial::ModelExpiry(0)) => {
                Some((2, AvailabilityUnknown))
            }
            _ => Some((2, Witnessed)),
        };
        assert_quorum(pair.first(), original);
        if let Some(second) = pair.second() {
            let next: Option<(u8, ProtectedAgreementKind)> = match trial {
                Refresh(RefreshTrial::LostWitness) => Some((2, NoMajority)),
                Refresh(
                    RefreshTrial::Equal
                    | RefreshTrial::ThirdWitness
                    | RefreshTrial::ModelLast
                    | RefreshTrial::RetireOriginal
                    | RefreshTrial::Unanimous,
                )
                | Unmapped
                | CommittedCollection
                | ReturnTrial::Equal
                | Disagreement
                | FinalRefusal
                | FirstWithdrawn
                | Missing
                | Mixed => original,
                ReturnTrial::Reacquire(_) => return Err(Failure::Arguments),
                Cutoff | IdleResume | Restricted | Reversed | Interrupted | SecondWithdrawn
                | Refresh(_) => Some((2, AvailabilityUnknown)),
            };
            assert_quorum(second, next);
        }
        Ok(())
    }

    /// Require independent submission accounting even for a zero-length successor.
    /// # Errors
    /// Preserve missing packet facts and an incorrect operator decision.
    /// # Panics
    /// Fail if an unrelated refusal or premature close replaces the expected edge.
    fn check_return_jobs(
        probe: &PassProbe<'_>,
        pair: &crate::ManagedProtectedCataloguePairReport,
        trial: ReturnTrial,
        sent: usize,
        prior: Option<&[PassEpoch]>,
    ) -> Result<(), Failure> {
        use crate::ProtectedHistoryError::{MappingUnavailable, MappingWithdrawn, Policy};
        use ReturnTrial::{
            Cutoff, Disagreement, FinalRefusal, FirstWithdrawn, IdleResume, Interrupted, Missing,
            Mixed, Restricted, Reversed, SecondWithdrawn,
        };
        let count: usize = probe.positions.len();
        assert!(pair.intermediate_decision(1).is_none() && pair.intermediate_members(1).is_none());
        let first: &crate::ManagedProtectedCatalogueReport = pair.first();
        check_pair_status(pair, trial)?;
        let close: Option<NonZeroU32> =
            matches!(trial, Interrupted | FinalRefusal).then_some(NonZeroU32::MIN);
        check_pass_jobs(
            first,
            probe.positions,
            probe.trial,
            count,
            close,
            (trial == Mixed).then_some(count - 1),
        )?;
        if matches!(trial, FinalRefusal | FirstWithdrawn | Missing | Mixed) {
            assert_eq!(sent, count);
            assert!(pair.second().is_none());
            let refused: Option<crate::ProtectedHistoryError> = match trial {
                FirstWithdrawn => Some(MappingWithdrawn),
                Missing => Some(MappingUnavailable),
                _ => None,
            };
            assert_eq!(first.operator_decision(), refused.map(Err));
            assert!(first.operator_members().is_none() && first.combined_estimate().is_none());
            return Ok(());
        }
        let second: &crate::ManagedProtectedCatalogueReport =
            pair.second().ok_or(Failure::Control)?;
        assert_eq!(second.population(), count);
        assert_eq!(second.power_unregistration_error(), close);
        let committed: usize = if matches!(trial, Cutoff | IdleResume | Reversed | Restricted) {
            check_refused_handoff(second, trial, sent)?;
            0
        } else {
            let active: PassTrial = if trial == Interrupted {
                PassTrial::Partial
            } else {
                probe.trial
            };
            check_pass_jobs(second, probe.positions, active, sent - count, close, None)?;
            check_fresh_jobs(first, second)?;
            if probe.decision == PassDecision::CollectionOnly {
                assert!(
                    first.operator_decision().is_none() && second.operator_decision().is_none()
                );
                return Ok(());
            }
            if trial == Interrupted {
                assert_eq!(
                    second.operator_decision(),
                    Some(Err(Policy(SourcePolicyError::InvalidSelection)))
                );
                1
            } else if trial == SecondWithdrawn {
                assert_eq!(second.operator_decision(), Some(Err(MappingWithdrawn)));
                count
            } else {
                let decision: crate::ProtectedOperatorObservation = second
                    .operator_decision()
                    .and_then(Result::ok)
                    .ok_or(Failure::Control)?;
                assert!(decision.projected_at() >= probe.checked.get().ok_or(Failure::Control)?);
                assert!(decision.combination_requested());
                assert_eq!(
                    decision.comparison().has_common_tick(),
                    trial != Disagreement
                );
                assert_eq!(second.combined_estimate().is_some(), trial != Disagreement);
                count
            }
        };
        if matches!(second.operator_decision(), Some(Err(_))) {
            assert!(second.operator_members().is_none() && second.combined_estimate().is_none());
        }
        check_return_history(
            probe,
            pair,
            prior.ok_or(Failure::Control)?,
            trial,
            committed,
        )
    }

    /// Check the acquisition, provider custody and original chart across
    /// handoff. Only controlled inputs replace the Windows clock and transport.
    /// # Errors
    /// Preserve configuration, original lease and worker observation failures.
    /// # Panics
    /// Every repeated decision must use only its own suppliers and observations.
    fn run_return(
        probe: &PassProbe<'_>,
        leases: Vec<Option<HistoryMappingLease>>,
        later: &[Arc<HistoryMappingOwner>],
        trial: ReturnTrial,
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
    ) -> Result<(), Failure> {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead::{self, Closing, Projection};
        use ReturnTrial::{
            Cutoff, Disagreement, Equal, FirstWithdrawn, IdleResume, Interrupted, Missing,
            Restricted, Reversed, SecondWithdrawn,
        };
        let mut staged: usize = 0;
        let mut estimates: [Option<time_core::FixtureConditionedCombination>; 2] = [None; 2];
        let mut reads: Vec<CatalogueRead> = Vec::new();
        let mut prior: Option<Vec<PassEpoch>> = None;
        let (pair, sent): (crate::ManagedProtectedCataloguePairReport, usize) = probe.run(
            owners,
            Some(trial),
            leases,
            None,
            &mut |edge: CatalogueRead| -> Instant {
                observe_return(probe, later, &mut reads, &mut prior, edge)
            },
            &mut |estimate: Option<&time_core::FixtureConditionedCombination>,
                  offsets: Option<&time_core::FixtureOperatorSupport>| {
                assert!(offsets.is_none());
                estimates[staged] = estimate.copied();
                staged += 1;
                assert_eq!(estimate.is_some(), trial != Disagreement);
                if let Some(value) = estimate {
                    if let PassTrial::Ranked {
                        calculation: PassCalculation::Supported(budget),
                        ..
                    } = probe.trial
                    {
                        assert!(value.operator_support().is_some_and(
                            |evidence: time_core::FixtureOperatorSupport| -> bool {
                                evidence.budget() == budget
                                    && evidence.working() == 3
                                    && evidence.bounds_q33().is_some()
                            }
                        ));
                        assert!(value.maximum_displacement_q33().is_some());
                    } else {
                        assert!(
                            value.operator_support().is_none()
                                && value.maximum_displacement_q33().is_none()
                        );
                    }
                }
                if trial == FirstWithdrawn && staged == 1 {
                    assert_eq!(probe.issuers[2].replace(None), Ok(()));
                }
                if trial == SecondWithdrawn && staged == 2 {
                    assert_eq!(later[3].replace(None), Ok(()));
                }
            },
        )?;
        let expected: (&[CatalogueRead], usize) = match trial {
            ReturnTrial::Refresh(_) | ReturnTrial::Reacquire(_) => return Err(Failure::Arguments),
            Missing => (&[Projection, Closing], 0),
            FirstWithdrawn => (&[Projection], 1),
            Reversed | Cutoff | IdleResume | Restricted | Interrupted => {
                (&[Projection, Closing], 1)
            }
            Equal | Disagreement => (&[Projection, Closing, Projection, Closing], 2),
            SecondWithdrawn => (&[Projection, Closing, Projection], 2),
            ReturnTrial::Unmapped
            | ReturnTrial::Mixed
            | ReturnTrial::CommittedCollection
            | ReturnTrial::FinalRefusal => (&[], 0),
        };
        assert_eq!((reads.as_slice(), staged), expected, "{trial:?}");
        if trial != FirstWithdrawn {
            assert_eq!(pair.first().combined_estimate(), estimates[0].as_ref());
        }
        if let Some(second) = pair.second() {
            if trial == SecondWithdrawn {
                assert!(estimates[1].is_some() && second.combined_estimate().is_none());
            } else {
                assert_eq!(second.combined_estimate(), estimates[1].as_ref());
            }
        }
        for owner in probe.issuers.iter().chain(later) {
            assert_eq!(Arc::strong_count(owner), 1);
            assert!(!owner.gate_is_held());
        }
        assert!(
            probe
                .observer
                .get()
                .is_some_and(|target: &Arc<PowerTarget>| target.prepare().is_ok())
        );
        check_return_jobs(probe, &pair, trial, sent, prior.as_deref())
    }

    /// Request the actual consecutive acquisition, with a separate process
    /// claim per trial and distinct leases for each source on both passes.
    /// # Errors
    /// Preserve any catalogue, registration, chronology or numerical failure.
    /// # Panics
    /// Check both complete and interrupted originals including packet-only runs.
    pub(super) fn repeated_catalogue() -> Result<(), Failure> {
        use ReturnTrial::{
            CommittedCollection, Cutoff, Disagreement, Equal, FinalRefusal, FirstWithdrawn,
            IdleResume, Interrupted, Missing, Mixed, Restricted, Reversed, SecondWithdrawn,
            Unmapped,
        };
        const CASES: [ReturnTrial; 14] = [
            Equal,
            Reversed,
            Cutoff,
            IdleResume,
            Restricted,
            FinalRefusal,
            FirstWithdrawn,
            SecondWithdrawn,
            Interrupted,
            Unmapped,
            Missing,
            Mixed,
            CommittedCollection,
            Disagreement,
        ];
        const WITH_SUPPORT: [ReturnTrial; 2] = [Equal, SecondWithdrawn];
        const COUNT: usize = CASES.len() + WITH_SUPPORT.len();
        static SLOTS: [WorkerSlot; COUNT] = [const { WorkerSlot::new() }; COUNT];
        static CLAIMS: [ProcessAdmission; COUNT] = [const { ProcessAdmission::new() }; COUNT];
        let ordinary =
            CASES
                .into_iter()
                .map(|trial: ReturnTrial| -> (ReturnTrial, PassCalculation) {
                    (trial, PassCalculation::Pulses)
                });
        let supported =
            WITH_SUPPORT
                .into_iter()
                .map(|trial: ReturnTrial| -> (ReturnTrial, PassCalculation) {
                    (
                        trial,
                        PassCalculation::Supported(time_core::FixtureOperatorFaultBudget::OneFault),
                    )
                });
        for (index, (trial, calculation)) in ordinary.chain(supported).enumerate() {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                if trial == FinalRefusal {
                    operator_catalogue([44, 22])?
                } else {
                    operator_catalogue([44, 22, 44, 55])?
                };
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let start: Instant = Instant::now();
            let cutoff: Instant = start.checked_add(super::WAIT).ok_or(Failure::Deadline)?;
            let transport: PassTrial = match trial {
                Unmapped | Missing => PassTrial::Unmapped,
                FinalRefusal => PassTrial::Partial,
                _ => PassTrial::Ranked {
                    preferred: 1,
                    calculation,
                    end: None,
                },
            };
            let decision: PassDecision = match trial {
                Unmapped | Mixed | CommittedCollection | FinalRefusal => {
                    PassDecision::CollectionOnly
                }
                Disagreement => PassDecision::Compare(3),
                _ => PassDecision::Compare(2),
            };
            let mut leases: Vec<Option<HistoryMappingLease>> =
                pass_leases(&positions, &common, start..cutoff, transport)?;
            if trial == Mixed {
                leases[3] = None;
            }
            let next: Vec<Option<HistoryMappingLease>> =
                pass_leases(&positions, &common, start..cutoff, transport)?;
            let issuers: Vec<Arc<HistoryMappingOwner>> = leases
                .iter()
                .flatten()
                .map(HistoryMappingLease::original_issuer)
                .collect();
            let later: Vec<Arc<HistoryMappingOwner>> = next
                .iter()
                .flatten()
                .map(HistoryMappingLease::original_issuer)
                .collect();
            leases.extend(next);
            let probe: PassProbe<'_> = PassProbe::new(
                &authority, &positions, &issuers, transport, decision, cutoff,
            );
            run_return(
                &probe,
                leases,
                &later,
                trial,
                (&SLOTS[index], &CLAIMS[index]),
            )?;
        }
        refresh_catalogue()
    }

    /// Change the authenticated input or the closing gate at position zero.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Reacquisition {
        Minimum(u8),
        FirstInvalid,
        AnotherGap,
        LateGap,
        WithdrawGap,
        SecondInvalid,
        RetainedFit,
        MeasuredExpiry,
        WithdrawExpired,
    }

    impl Reacquisition {
        /// Establish both packet programs and the one saved minimum before dispatch.
        fn inputs(self, at: Instant) -> (PassTrial, PassTrial, u8) {
            let request: OpeningRequest = OpeningRequest::Ranked(PassCalculation::Supported(
                time_core::FixtureOperatorFaultBudget::OneFault,
            ));
            let first: PassTrial = PassTrial::Opening {
                at,
                expired: &[],
                last_valid: None,
                missing: match self {
                    Self::RetainedFit => None,
                    Self::FirstInvalid => Some(MissingStamp::Warning),
                    _ => Some(MissingStamp::Receive),
                },
                request,
            };
            let expired: bool = matches!(self, Self::MeasuredExpiry | Self::WithdrawExpired);
            let second: PassTrial = PassTrial::Opening {
                at,
                expired: if expired { &[0] } else { &[] },
                last_valid: (!expired).then_some(0),
                missing: match self {
                    Self::AnotherGap | Self::LateGap | Self::WithdrawGap => {
                        Some(MissingStamp::Transmit)
                    }
                    Self::RetainedFit => Some(MissingStamp::PreviousFit),
                    Self::SecondInvalid => Some(MissingStamp::Precision),
                    _ => None,
                },
                request,
            };
            let minimum: u8 = match self {
                Self::Minimum(n) => n,
                _ => 3,
            };
            (first, second, minimum)
        }
    }

    /// Verify the retained roles and numerical contributors independently of
    /// the new history, which may already have replaced the original slots.
    /// # Errors
    /// Preserve a missing observation or lost estimate.
    /// # Panics
    /// Reject a changed majority, omitted dissenter or reused contributor.
    fn check_reacquired_population(
        pass: &crate::ManagedProtectedCatalogueReport,
        positions: &[SourceConfigurationSnapshot],
        minimum: u8,
        omitted: Option<time_core::FixturePositionRole>,
    ) -> Result<(), Failure> {
        use ProtectedAgreementKind::{BelowMinimum, Witnessed};
        use time_core::FixtureCombinationSourceStatus::{Contributor, OutsideWitness, Principal};
        use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter};
        let decision: crate::ProtectedOperatorObservation = pass
            .operator_decision()
            .ok_or(Failure::Control)?
            .map_err(|_| Failure::Control)?;
        let working: u8 = if omitted.is_some() { 4 } else { 5 };
        let witnessed: bool = minimum == 3 || working == 5;
        assert_quorum(
            pass,
            Some((minimum, if witnessed { Witnessed } else { BelowMinimum })),
        );
        assert_eq!(decision.comparison().threshold().working(), working);
        assert_eq!(decision.comparison().threshold().required(), minimum);
        assert_eq!(
            decision.comparison().maximum_depth(),
            usize::from(working - 1)
        );
        let role: time_core::FixturePositionRole = if witnessed {
            OuterSupporter
        } else {
            ComparedOnly
        };
        check_operator_members(
            pass,
            positions,
            &[omitted.unwrap_or(role), role, role, ComparedOnly, role],
        )?;
        check_original_principal(pass, witnessed.then_some(2))?;
        assert_eq!(pass.combined_estimate().is_some(), witnessed);
        if let Some(estimate) = pass.combined_estimate() {
            let zero: time_core::FixtureCombinationSourceStatus = if omitted.is_some() {
                OutsideWitness
            } else {
                Contributor
            };
            assert_eq!(
                estimate.statuses(),
                [zero, Contributor, Principal, OutsideWitness, Contributor]
            );
            let support: time_core::FixtureOperatorSupport =
                estimate.operator_support().ok_or(Failure::Control)?;
            assert_eq!(support.working(), working);
            assert!(
                support.bounds_q33().is_some() && estimate.maximum_displacement_q33().is_some()
            );
        }
        Ok(())
    }

    /// Read each independently acquired population and verify the actual
    /// guards and read order. No first decision may use a future read.
    /// # Errors
    /// Preserve setup, worker, output and numerical failures.
    /// # Panics
    /// Require the reached staging point before any closing fault.
    fn run_reacquisition(
        case: Reacquisition,
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
    ) -> Result<(), Failure> {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead::{self, Closing, Projection};
        use Reacquisition::{
            FirstInvalid, LateGap, Minimum, RetainedFit, SecondInvalid, WithdrawExpired,
            WithdrawGap,
        };
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 55, 66])?;
        let clock: Arc<HistoryClock> = super::persistent_source::history_clock()?;
        let start: Instant = Instant::now();
        let cutoff: Instant = start.checked_add(super::WAIT).ok_or(Failure::Deadline)?;
        let at: Instant = start.checked_add(AGE / 2).ok_or(Failure::Deadline)?;
        let late: Instant = at
            .checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?;
        let (first, next, q): (PassTrial, PassTrial, u8) = case.inputs(at);
        let mut leases: Vec<Option<HistoryMappingLease>> =
            pass_leases(&positions, &clock, start..cutoff, first)?;
        let second: Vec<Option<HistoryMappingLease>> =
            pass_leases(&positions, &clock, start..cutoff, next)?;
        let issuers: Vec<Arc<HistoryMappingOwner>> = leases
            .iter()
            .flatten()
            .map(HistoryMappingLease::original_issuer)
            .collect();
        let fresh: Vec<Arc<HistoryMappingOwner>> = second
            .iter()
            .flatten()
            .map(HistoryMappingLease::original_issuer)
            .collect();
        assert_eq!((issuers.len(), fresh.len()), (5, 5));
        leases.extend(second);
        let probe: PassProbe<'_> = PassProbe::new(
            &authority,
            &positions,
            &issuers,
            first,
            PassDecision::Compare(q),
            cutoff,
        );
        let mut prior: Option<Vec<PassEpoch>> = None;
        let mut reads: Vec<CatalogueRead> = Vec::new();
        let mut staged: Vec<Option<time_core::FixtureConditionedCombination>> = Vec::new();
        let (pair, sent): (crate::ManagedProtectedCataloguePairReport, usize) = probe.run(
            owners,
            Some(ReturnTrial::Reacquire(next)),
            leases,
            None,
            &mut |edge: CatalogueRead| -> Instant {
                let now: Instant = observe_return(&probe, &fresh, &mut reads, &mut prior, edge);
                if reads.len() <= 2 {
                    now
                } else if edge == Closing && case == LateGap {
                    late
                } else {
                    at
                }
            },
            &mut |estimate: Option<&time_core::FixtureConditionedCombination>,
                  support: Option<&time_core::FixtureOperatorSupport>| {
                assert!(support.is_none());
                staged.push(estimate.copied());
                assert_eq!(estimate.is_none(), case == Minimum(4) && staged.len() == 1);
                if staged.len() == 2 && matches!(case, WithdrawGap | WithdrawExpired) {
                    assert_eq!(fresh[0].replace(None), Ok(()));
                }
            },
        )?;
        let expected: (&[CatalogueRead], usize) = match case {
            Minimum(5) | FirstInvalid => (&[Projection], 0),
            RetainedFit | SecondInvalid => (&[Projection, Closing, Projection], 1),
            WithdrawGap | WithdrawExpired => (&[Projection, Closing, Projection], 2),
            _ => (&[Projection, Closing, Projection, Closing], 2),
        };
        assert_eq!((reads.as_slice(), staged.len()), expected, "{case:?}");
        for issuer in issuers.iter().chain(&fresh) {
            assert_eq!(Arc::strong_count(issuer), 1);
            assert!(!issuer.gate_is_held());
        }
        assert!(
            probe
                .observer
                .get()
                .is_some_and(|target: &Arc<PowerTarget>| target.prepare().is_ok())
        );
        check_reacquisition(
            case,
            &probe,
            &pair,
            next,
            sent,
            &staged,
            prior.as_deref().ok_or(Failure::Control)?,
        )
    }

    /// Count attempts at the actual source slots. These four measured
    /// neighbors commit even if the last catalogue comparison refuses.
    /// # Errors
    /// Preserve a missing slot, contention or incomplete historical read.
    /// # Panics
    /// Detect a dormant extra attempt, reused fit or changed first position.
    fn check_reacquired_histories(
        probe: &PassProbe<'_>,
        prior: &[PassEpoch],
        stopped: bool,
        next: PassTrial,
    ) -> Result<(), Failure> {
        let positions: &[SourceConfigurationSnapshot] = probe.positions;
        for source in positions {
            let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = probe
                .authority
                .history_slot(source)
                .map_err(Failure::SourcePolicy)?;
            assert_eq!(
                slot.next_invocation(),
                NonZeroU64::new(if stopped { 2 } else { 3 })
            );
        }
        let after: Vec<PassEpoch> = pass_epochs(probe.authority, &positions[1..])?;
        let kept: bool = next.missing_stamp() == Some(MissingStamp::PreviousFit);
        assert_eq!(prior.len(), if kept { 5 } else { 4 });
        check_epoch_prefix(
            &prior[usize::from(kept)..],
            &after,
            if stopped { 0 } else { 4 },
        );
        if kept {
            let retained: Vec<PassEpoch> = pass_epochs(probe.authority, &positions[..1])?;
            check_same_epoch(&prior[0], &retained[0]);
        } else if stopped || next.missing_stamp().is_some() {
            assert!(
                probe
                    .authority
                    .history_slot(&positions[0])
                    .map_err(Failure::SourcePolicy)?
                    .committed()
                    .is_none()
            );
        } else {
            let recovered: Vec<PassEpoch> = pass_epochs(probe.authority, &positions[..1])?;
            assert_eq!(recovered[0].association.get(), 2);
        }
        Ok(())
    }

    /// Check every charged job and inspect both reports after retirement.
    /// # Errors
    /// Preserve unexpected authority, history, receipt and comparison failures.
    /// # Panics
    /// Reject skipped work, changed refusal, first-report loss or a stale vote.
    fn check_reacquisition(
        case: Reacquisition,
        probe: &PassProbe<'_>,
        pair: &crate::ManagedProtectedCataloguePairReport,
        next: PassTrial,
        sent: usize,
        staged: &[Option<time_core::FixtureConditionedCombination>],
        prior: &[PassEpoch],
    ) -> Result<(), Failure> {
        use crate::ProtectedHistoryError::{self, Core, MappingWithdrawn, Policy};
        use ProtectedAgreementKind::{AvailabilityUnknown, InsufficientGroups};
        use Reacquisition::{
            FirstInvalid, LateGap, MeasuredExpiry, Minimum, RetainedFit, SecondInvalid,
            WithdrawExpired, WithdrawGap,
        };
        use time_core::FixtureConditionedError::{Expired, Quorum};
        use time_core::FixturePositionRole::{ExpiredAtProjection, Unmeasured};
        let PassDecision::Compare(q) = probe.decision else {
            return Err(Failure::Arguments);
        };
        let positions: &[SourceConfigurationSnapshot] = probe.positions;
        let first: &crate::ManagedProtectedCatalogueReport = pair.first();
        let stopped: bool = matches!(case, FirstInvalid | Minimum(5));
        assert_eq!(sent, if stopped { 5 } else { 10 });
        assert_eq!(pair.second().is_none(), stopped);
        assert!(pair.intermediate_decision(1).is_none() && pair.intermediate_members(1).is_none());
        check_pass_jobs(first, positions, probe.trial, 5, None, None)?;
        check_ranked_headers(first)?;
        check_reacquired_histories(probe, prior, stopped, next)?;
        let stale: ProtectedHistoryError = Policy(SourcePolicyError::Stale);
        let Some(second) = pair.second() else {
            let (kind, error): (ProtectedAgreementKind, ProtectedHistoryError) =
                if case == Minimum(5) {
                    (
                        InsufficientGroups,
                        Core(Quorum(time_core::QuorumError::InsufficientWorkingGroups)),
                    )
                } else {
                    (AvailabilityUnknown, stale)
                };
            assert_quorum(first, Some((q, kind)));
            assert_eq!(first.operator_decision(), Some(Err(error)));
            assert!(first.combined_estimate().is_none());
            return Ok(());
        };
        check_pass_jobs(second, positions, next, 5, None, None)?;
        check_ranked_headers(second)?;
        check_fresh_jobs(first, second)?;
        check_reacquired_population(
            first,
            positions,
            q,
            (case != RetainedFit).then_some(Unmeasured),
        )?;
        assert_eq!(
            first.operator_decision().and_then(Result::ok).map(
                |result: crate::ProtectedOperatorObservation| -> Instant { result.checked_at() }
            ),
            probe.checked.get()
        );
        assert_eq!(first.combined_estimate(), staged[0].as_ref());
        let refusal: Option<ProtectedHistoryError> = match case {
            WithdrawGap | WithdrawExpired => Some(MappingWithdrawn),
            LateGap => Some(Core(Expired)),
            RetainedFit | SecondInvalid => Some(stale),
            _ => None,
        };
        if let Some(error) = refusal {
            assert_eq!(second.operator_decision(), Some(Err(error)));
            assert_quorum(second, Some((q, AvailabilityUnknown)));
            assert!(second.combined_estimate().is_none() && second.operator_members().is_none());
        } else {
            let omitted: Option<time_core::FixturePositionRole> = match case {
                MeasuredExpiry => Some(ExpiredAtProjection),
                Reacquisition::AnotherGap => Some(Unmeasured),
                _ => None,
            };
            check_reacquired_population(second, positions, q, omitted)?;
            assert_eq!(second.combined_estimate(), staged[1].as_ref());
            let PassTrial::Opening { at, last_valid, .. } = next else {
                return Err(Failure::Arguments);
            };
            let result: crate::ProtectedOperatorObservation = second
                .operator_decision()
                .and_then(Result::ok)
                .ok_or(Failure::Control)?;
            assert_eq!((result.projected_at(), result.checked_at()), (at, at));
            if last_valid.is_some() {
                assert_coordinate(result.earliest_input_cutoff(), result.closing_coordinate());
            }
        }
        Ok(())
    }

    /// Exercise the actual paired request with one process claim per case.
    /// # Errors
    /// Preserve the first unexpected failure of any independent acquisition.
    pub(super) fn reacquire_group() -> Result<(), Failure> {
        use Reacquisition::{
            AnotherGap, FirstInvalid, LateGap, MeasuredExpiry, Minimum, RetainedFit, SecondInvalid,
            WithdrawExpired, WithdrawGap,
        };
        const CASES: [Reacquisition; 11] = [
            Minimum(3),
            Minimum(4),
            Minimum(5),
            FirstInvalid,
            AnotherGap,
            LateGap,
            WithdrawGap,
            SecondInvalid,
            RetainedFit,
            MeasuredExpiry,
            WithdrawExpired,
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        for (case, owners) in CASES.into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
            run_reacquisition(case, owners)?;
        }
        Ok(())
    }

    /// Exercise the first and third slots independently during replacement.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum SupportRenewal {
        Return,
        TooFew,
        /// Also request a forecast on the newly earned estimate.
        LearnOnReturn,
        /// The clock anchor must come from the next measured position.
        FirstGap,
        /// All three new receipts still lack a timestamp.
        RepeatedGap,
        ScoredExpired,
        InterruptedAbsence,
        Transposed,
        WithdrawAbsence,
        GapExpired,
        GapLastValid,
        GapLateClose,
        MeasuredExpired,
        MeasuredLateClose,
        MissingOverFit,
        /// Replace the third position immediately after its last original cutoff.
        ExpiredReplacement,
        /// Apply the identical missing-stamp edge to an ordered reference refresh.
        ExpiredScoredReplacement,
    }

    impl SupportRenewal {
        /// Return the controlled position before any series is acquired.
        const fn position(self) -> usize {
            if matches!(self, Self::FirstGap) { 0 } else { 2 }
        }

        /// Bind the original input and expected nonvoter before acquisition.
        const fn initial_gap(self) -> Option<MissingStamp> {
            match self {
                Self::MeasuredExpired
                | Self::MeasuredLateClose
                | Self::MissingOverFit
                | Self::ExpiredReplacement
                | Self::ExpiredScoredReplacement
                | Self::ScoredExpired => None,
                Self::FirstGap => Some(MissingStamp::First),
                Self::RepeatedGap => Some(MissingStamp::Every),
                _ => Some(MissingStamp::Receive),
            }
        }

        /// First scored decision with the full measured population. A gap
        /// on the replacement itself stops that trial before a new decision.
        const fn full_support_from(self) -> usize {
            match self {
                Self::ExpiredScoredReplacement => 0,
                _ => self.position() + 1,
            }
        }

        /// A measured source may first expire before the next projection.
        /// A checked absence itself must stay current until replaced.
        fn excluded(self, replaced: usize) -> Option<time_core::FixturePositionRole> {
            if (self.initial_gap().is_some()
                && (replaced <= self.position() || self == Self::RepeatedGap))
                || (self == Self::ExpiredReplacement && replaced > self.position())
            {
                Some(time_core::FixturePositionRole::Unmeasured)
            } else if matches!(
                (self, replaced),
                (Self::MeasuredExpired, 1) | (Self::ScoredExpired, 0)
            ) {
                Some(time_core::FixturePositionRole::ExpiredAtProjection)
            } else {
                None
            }
        }

        /// Counts of successor jobs, staged decisions and guarded closes
        /// followed by the first refusal, if any. Stop after any future
        /// clock sample by refusing the next preparation at the cutoff.
        fn outcome(self) -> (usize, usize, usize, Option<crate::ProtectedHistoryError>) {
            use crate::ProtectedHistoryError::{Core, MappingWithdrawn, Policy};
            use time_core::FixtureConditionedError::{Expired, Quorum};
            let stale: crate::ProtectedHistoryError = Policy(SourcePolicyError::Stale);
            match self {
                Self::Return | Self::LearnOnReturn | Self::FirstGap | Self::ExpiredReplacement => {
                    (5, 6, 6, None)
                }
                Self::TooFew => (
                    0,
                    0,
                    0,
                    Some(Core(Quorum(
                        time_core::QuorumError::InsufficientWorkingGroups,
                    ))),
                ),
                Self::ScoredExpired => (0, 0, 0, Some(Core(Expired))),
                Self::InterruptedAbsence | Self::Transposed => (1, 1, 1, Some(stale)),
                Self::WithdrawAbsence => (1, 2, 1, Some(MappingWithdrawn)),
                Self::GapExpired => (1, 1, 1, Some(Core(Expired))),
                Self::GapLastValid | Self::MeasuredExpired => {
                    (1, 2, 2, Some(Policy(SourcePolicyError::InvalidSelection)))
                }
                Self::GapLateClose | Self::MeasuredLateClose => (1, 2, 2, Some(Core(Expired))),
                Self::MissingOverFit | Self::RepeatedGap | Self::ExpiredScoredReplacement => {
                    (3, 3, 3, Some(stale))
                }
            }
        }
    }

    /// Independent intersection of all agreeing originals. The sole
    /// dissenter is disjoint from each, so no other subset can reach W-1.
    /// # Errors
    /// Preserve rejection of any expected live projection.
    /// # Panics
    /// Require the assumed layout and a nonempty intersection.
    fn agreeing_support(
        probe: &PassProbe<'_>,
        excluded: Option<usize>,
    ) -> Result<(i64, i64), Failure> {
        let (dissent_low, dissent_high): (i64, i64) = support_interval(probe, 3)?;
        let mut low: i64 = i64::MIN;
        let mut high: i64 = i64::MAX;
        for index in [0, 1, 2, 4] {
            if Some(index) == excluded {
                continue;
            }
            let (a, b): (i64, i64) = support_interval(probe, index)?;
            assert!(b < dissent_low || a > dissent_high);
            low = low.max(a);
            high = high.min(b);
        }
        assert!(low <= high);
        Ok((low, high))
    }

    /// Reconcile the attempted jobs, the shared observer and the terminal
    /// refusal before checking any numerical result.
    /// # Errors
    /// Reject missing or changed receipt identities.
    /// # Panics
    /// Require exact sends, admits, unused tail and observer retirement.
    fn check_renewal_jobs(
        case: SupportRenewal,
        probe: &PassProbe<'_>,
        pair: &crate::ManagedProtectedCataloguePairReport,
        jobs: usize,
        error: Option<crate::ProtectedHistoryError>,
    ) -> Result<(), Failure> {
        let original: &crate::ManagedProtectedCatalogueReport = pair.first();
        assert_eq!(original.series().len(), 5);
        assert!(
            original.power_unregistration_error().is_none() && original.interruption().is_none()
        );
        check_collected_series(
            original,
            probe.positions,
            PassTrial::Complete,
            None,
            case.initial_gap()
                .map(|gap: MissingStamp| -> (usize, MissingStamp) {
                    // The retained chart loses only its terminal receive stamp,
                    // including when the anchor itself is the missing position.
                    let expected: MissingStamp = if probe.retained_opening() {
                        MissingStamp::Receive
                    } else {
                        gap
                    };
                    (case.position(), expected)
                }),
        )?;
        assert_eq!(pair.second().is_some(), jobs != 0);
        if let Some(next) = pair.second() {
            assert_eq!(next.series().len(), jobs);
            assert!(next.power_unregistration_error().is_none());
            let stop_early: bool = matches!(
                case,
                SupportRenewal::MeasuredExpired | SupportRenewal::GapLastValid
            );
            assert_eq!(
                next.interruption().map(SourceProtectedProbeFailure::labels),
                stop_early.then_some(("currentness", "deadline"))
            );
            check_collected_series(
                next,
                probe.positions,
                PassTrial::Complete,
                None,
                match case {
                    SupportRenewal::MissingOverFit
                    | SupportRenewal::ExpiredReplacement
                    | SupportRenewal::ExpiredScoredReplacement => {
                        Some((2, MissingStamp::PreviousFit))
                    }
                    SupportRenewal::RepeatedGap => Some((2, MissingStamp::Every)),
                    _ => None,
                },
            )?;
            if matches!(
                case,
                SupportRenewal::ExpiredReplacement | SupportRenewal::ExpiredScoredReplacement
            ) {
                let PassTrial::Opening { at, .. } = probe.trial else {
                    return Err(Failure::Control);
                };
                let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> =
                    probe
                        .authority
                        .history_slot(&probe.positions[2])
                        .map_err(Failure::SourcePolicy)?;
                let end: time_domain::MonotonicNs =
                    slot.comparison_time(at).map_err(|_| Failure::Control)?;
                let evidence: &crate::ProtectedSeriesEvidence =
                    original.series()[2].evidence().ok_or(Failure::Control)?;
                for input in evidence.inputs() {
                    assert_coordinate(input.valid_through(), end);
                }
                let replacement: &ManagedProtectedSeriesReport = &next.series()[2];
                let first: &ManagedProtectedReceipt =
                    replacement.first().ok_or(Failure::Control)?;
                assert_eq!(
                    first.application_clock_captures()[0]
                        .monotonic()
                        .checked_duration_since(at),
                    Some(Duration::from_nanos(1))
                );
                assert_eq!(
                    replacement.unmeasured_admission(),
                    (case == SupportRenewal::ExpiredReplacement).then_some(Ok(()))
                );
            }
            if case == SupportRenewal::RepeatedGap {
                // This scored replacement requires a new measurement, even
                // when the corresponding position was previously unmeasured.
                assert_eq!(original.series()[2].unmeasured_admission(), Some(Ok(())));
                assert_eq!(next.series()[2].unmeasured_admission(), None);
            }
            check_fresh_jobs(original, next)?;
        }
        let terminal: &crate::ManagedProtectedCatalogueReport = pair.second().unwrap_or(original);
        if let Some(reason) = error {
            assert_eq!(terminal.operator_decision(), Some(Err(reason)), "{case:?}");
            assert!(
                terminal.operator_members().is_none() && terminal.combined_estimate().is_none()
            );
        }
        Ok(())
    }

    /// Check support independently when this trial bypasses scoring.
    /// # Errors
    /// Preserve a missing support report.
    /// # Panics
    /// Require the issued interval and budget without a principal or model.
    fn check_unscored_support(
        decision: &crate::ProtectedOperatorObservation,
        staged: Option<time_core::FixtureOperatorSupport>,
        working: u8,
        bounds: (i64, i64),
    ) -> Result<(), Failure> {
        assert!(!decision.combination_requested() && !decision.principal_requested());
        assert!(decision.reference_update().is_none() && decision.frequency().is_none());
        let support: time_core::FixtureOperatorSupport =
            decision.operator_support().ok_or(Failure::Control)?;
        assert_eq!(Some(support), staged);
        assert_eq!(support.working(), working);
        assert_eq!(
            support.budget(),
            time_core::FixtureOperatorFaultBudget::OneFault
        );
        assert!(
            support.bounds_q33() == Some(bounds),
            "changed conditional interval"
        );
        Ok(())
    }

    /// Inspect the public accepted prefix and the exact refusal without
    /// treating a conditional range as permission to select a principal.
    /// # Errors
    /// Retain missing decisions and receipt readback errors.
    /// # Panics
    /// Reject an extra send, shortened population or changed W-1 range.
    fn check_working_support(
        case: SupportRenewal,
        probe: &PassProbe<'_>,
        pair: &crate::ManagedProtectedCataloguePairReport,
        sent: usize,
        samples: &[(Instant, (i64, i64))],
        staged: &[Option<time_core::FixtureOperatorSupport>],
        closed: &[Instant],
    ) -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{BelowMinimum, Witnessed};
        use time_core::FixturePositionRole::{self, ComparedOnly, OuterSupporter};
        let (jobs, proposed, reads, error): (
            usize,
            usize,
            usize,
            Option<crate::ProtectedHistoryError>,
        ) = case.outcome();
        assert_eq!(
            (sent, samples.len(), staged.len(), closed.len()),
            (5 + jobs, jobs + 1, proposed, reads),
            "{case:?}"
        );
        check_renewal_jobs(case, probe, pair, jobs, error)?;
        let accepted: usize = match case {
            SupportRenewal::Return
            | SupportRenewal::LearnOnReturn
            | SupportRenewal::FirstGap
            | SupportRenewal::ExpiredReplacement => 6,
            SupportRenewal::MeasuredExpired | SupportRenewal::GapLastValid => 2,
            _ => jobs,
        };
        for replaced in 0..accepted {
            let omitted: Option<FixturePositionRole> = case.excluded(replaced);
            let working: u8 = if omitted.is_some() { 4 } else { 5 };
            let decision: crate::ProtectedOperatorObservation = read_refresh(
                pair,
                replaced,
                |index: usize,
                 member: &ManagedProtectedSeriesReport,
                 role: FixturePositionRole|
                 -> Result<(), Failure> {
                    let expected: FixturePositionRole = if index == case.position() {
                        omitted.unwrap_or(OuterSupporter)
                    } else if index == 3 || working == 4 {
                        ComparedOnly
                    } else {
                        OuterSupporter
                    };
                    assert_eq!(role, expected, "{case:?} at {replaced}/{index}");
                    assert_eq!(
                        member.evidence().is_none(),
                        expected == FixturePositionRole::Unmeasured
                    );
                    Ok(())
                },
            )?;
            assert_eq!(decision.projected_at(), samples[replaced].0);
            assert_eq!(decision.checked_at(), closed[replaced]);
            let comparison: crate::ProtectedHistoryComparison = decision.comparison();
            assert_eq!(comparison.threshold().configured(), 4);
            assert_eq!(comparison.threshold().working(), working);
            assert_eq!(comparison.threshold().required(), 4);
            assert_eq!(comparison.maximum_depth(), usize::from(working - 1));
            assert_eq!(
                decision.agreement_kind(),
                if working == 4 {
                    BelowMinimum
                } else {
                    Witnessed
                }
            );
            if case == SupportRenewal::GapLastValid && replaced == 1 {
                assert_coordinate(
                    decision.earliest_input_cutoff(),
                    decision.closing_coordinate(),
                );
            }
            if matches!(
                probe.trial,
                PassTrial::Opening {
                    request: OpeningRequest::Ranked(_),
                    ..
                }
            ) {
                forecast::check_seed_gap(
                    &decision,
                    replaced,
                    staged[replaced],
                    samples[replaced].1,
                    case.full_support_from(),
                    probe.retained_opening()
                        || matches!(
                            case,
                            SupportRenewal::LearnOnReturn | SupportRenewal::FirstGap
                        ),
                    5,
                )?;
                continue;
            }
            check_unscored_support(&decision, staged[replaced], working, samples[replaced].1)?;
        }
        for missing in accepted..=5 {
            assert!(
                pair.intermediate_decision(missing).is_none()
                    && pair.intermediate_members(missing).is_none()
            );
        }
        Ok(())
    }

    /// Match actual lock ownership before projection and at the guarded read.
    /// # Panics
    /// Any index mix-up or unguarded original, including a gap, must fail.
    fn check_refresh_gates(
        probe: &PassProbe<'_>,
        later: &[Arc<HistoryMappingOwner>],
        replaced: usize,
        closing: bool,
    ) {
        assert_eq!(later.len(), probe.positions.len());
        let previous: &[Arc<HistoryMappingOwner>] = if replaced > later.len() {
            assert!(
                probe
                    .issuers
                    .iter()
                    .all(|owner: &Arc<HistoryMappingOwner>| -> bool {
                        !owner.gate_is_held() && Arc::strong_count(owner) == 1
                    })
            );
            probe.confirmation.unwrap_or_default()
        } else {
            probe.issuers
        };
        let replaced: usize = if replaced > later.len() {
            replaced - later.len()
        } else {
            replaced
        };
        assert_eq!(previous.len(), later.len());
        // The filtered phase control explicitly borrows one issuer slice
        // for both passes. Every other trial must acquire distinct owners.
        let shared: bool = probe.shared_issuers;
        assert_eq!(std::ptr::eq(previous, later), shared);
        for (index, (old, new)) in previous.iter().zip(later).enumerate() {
            assert_eq!(Arc::ptr_eq(old, new), shared);
            assert_eq!(old.gate_is_held(), closing && (shared || index >= replaced));
            assert_eq!(new.gate_is_held(), closing && (shared || index < replaced));
        }
        if closing {
            probe.assert_population_gates();
        }
    }

    /// Read back actual invocation debits and retained history owners even
    /// after a rejected replacement. A missing stamp never erases a fit.
    /// # Errors
    /// Preserve missing slots and terminal failures.
    /// # Panics
    /// Require the last genuinely measured job at each position.
    fn check_renewal_slots(
        case: Option<SupportRenewal>,
        abandoned: Option<usize>,
        probe: &PassProbe<'_>,
        pair: &crate::ManagedProtectedCataloguePairReport,
    ) -> Result<(), Failure> {
        for (index, source) in probe.positions.iter().enumerate() {
            let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = probe
                .authority
                .history_slot(source)
                .map_err(Failure::SourcePolicy)?;
            let renewed: Option<&ManagedProtectedSeriesReport> = pair
                .second()
                .and_then(|next: &crate::ManagedProtectedCatalogueReport| next.series().get(index));
            // A preparation can spend its invocation even without submission.
            assert!(abandoned != Some(index) || renewed.is_none());
            assert_eq!(
                slot.next_invocation(),
                NonZeroU64::new(
                    2 + u64::from(probe.retained_opening())
                        + u64::from(abandoned == Some(index) || renewed.is_some())
                ),
                "{case:?} at {index}"
            );
            if case.is_some_and(|trial: SupportRenewal| -> bool {
                index == trial.position() && trial.initial_gap().is_some()
            }) && (renewed.is_none() || case == Some(SupportRenewal::RepeatedGap))
            {
                assert_eq!(slot.committed().is_some(), probe.retained_opening());
                continue;
            }
            let member: &ManagedProtectedSeriesReport = renewed
                .filter(|job: &&ManagedProtectedSeriesReport| -> bool { job.evidence().is_some() })
                .unwrap_or(&pair.first().series()[index]);
            drop(slot);
            let epoch: Vec<PassEpoch> = pass_epochs(probe.authority, std::slice::from_ref(source))?;
            check_series_evidence(member, epoch.first().ok_or(Failure::Control)?)?;
        }
        Ok(())
    }

    /// Fix validity, missing stamp, calculation and stop condition before
    /// issuing either cohort. The lease program never shifts the clock.
    fn renewal_inputs(
        case: SupportRenewal,
        (at, late): (Instant, Instant),
        request: OpeningRequest,
    ) -> (PassTrial, PassTrial, RefreshTrial) {
        use SupportRenewal::{
            GapExpired, GapLastValid, GapLateClose, MeasuredExpired, MeasuredLateClose,
        };
        // Neutral mappings for both cohorts. No rank-specific origin offset.
        let original: PassTrial = PassTrial::Opening {
            at,
            expired: if matches!(case, MeasuredExpired | SupportRenewal::ScoredExpired) {
                &[2]
            } else {
                &[]
            },
            last_valid: matches!(
                case,
                GapExpired
                    | GapLastValid
                    | GapLateClose
                    | MeasuredLateClose
                    | SupportRenewal::ExpiredReplacement
                    | SupportRenewal::ExpiredScoredReplacement
            )
            .then_some(2),
            missing: if case == SupportRenewal::MissingOverFit {
                Some(MissingStamp::PreviousFit)
            } else {
                case.initial_gap()
            },
            request: OpeningRequest::Quorum,
        };
        let trial: PassTrial = PassTrial::Opening {
            at,
            expired: &[],
            last_valid: None,
            missing: if matches!(
                case,
                SupportRenewal::ExpiredReplacement | SupportRenewal::ExpiredScoredReplacement
            ) {
                Some(MissingStamp::At(late))
            } else {
                original.missing_stamp()
            },
            request,
        };
        let edge: RefreshTrial = if matches!(case, GapLastValid | MeasuredExpired) {
            RefreshTrial::LastValid(at)
        } else {
            RefreshTrial::Unanimous
        };
        (original, trial, edge)
    }

    /// Read before locking or under closing custody. Only the controlled
    /// expiry boundary may advance beyond the worker's actual latest stamp.
    /// # Panics
    /// Detect a stale, missing, repeated or reordered sample.
    fn sample_working_support(
        case: SupportRenewal,
        probe: &PassProbe<'_>,
        fresh: &[Arc<HistoryMappingOwner>],
        samples: &mut Vec<(Instant, (i64, i64))>,
        closed: &mut Vec<Instant>,
        (at, late): (Instant, Instant),
        read: crate::nts_ke_experiment::managed_preview::CatalogueRead,
    ) -> Instant {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead;
        use SupportRenewal::{
            GapExpired, GapLastValid, GapLateClose, MeasuredExpired, MeasuredLateClose,
        };
        let closing: bool = read == CatalogueRead::Closing;
        let replaced: usize = closed.len();
        assert_eq!(samples.len(), replaced + usize::from(closing));
        check_refresh_gates(probe, fresh, replaced, closing);
        let now: Instant = Instant::now();
        let point: Instant = match (case, replaced, closing) {
            (GapExpired, 1, _) | (GapLateClose | MeasuredLateClose, 1, true) => late,
            (GapLastValid | GapLateClose | MeasuredExpired | MeasuredLateClose, 1, _)
            | (SupportRenewal::ScoredExpired, 0, _) => at,
            _ => now,
        };
        assert!(now <= point && point < probe.cutoff);
        if closing {
            assert!(probe.prepared.replace(false));
            probe.checked.set(Some(point));
            closed.push(point);
        } else {
            assert!(!probe.prepared.get());
            probe.projected.set(Some(point));
            if case == SupportRenewal::InterruptedAbsence && replaced == 1 {
                let source: &SourceConfigurationSnapshot = &probe.positions[2];
                assert!(probe.authority.history_slot(source).is_ok_and(
                    |mut slot: std::sync::MutexGuard<
                        '_,
                        crate::nts_ke_experiment::SourceHistory,
                    >|
                     -> bool {
                        let prior: Option<Instant> = slot.floor();
                        slot.begin(source).is_ok() && prior.is_some() && prior == slot.floor()
                    }
                ));
            }
            // The scored attempt also reaches this read. Its old fit is
            // already outside the oracle's live subset, and a missing
            // replacement must still refuse the whole decision.
            let omit: bool = case.excluded(replaced).is_some()
                || (case == SupportRenewal::ExpiredScoredReplacement && replaced > case.position());
            let range: Result<(i64, i64), Failure> =
                agreeing_support(probe, omit.then_some(case.position()));
            assert!(
                range.is_ok(),
                "expected a live agreeing subset for {case:?} after {replaced}"
            );
            if let Ok(bounds) = range {
                samples.push((point, bounds));
            }
        }
        point
    }

    /// Execute one ordered support scenario under a single real observer.
    /// # Errors
    /// Preserve failures to construct or recover the original catalogue.
    /// # Panics
    /// Require each sample to belong to the original live replacement.
    fn run_working_support(
        case: SupportRenewal,
        request: OpeningRequest,
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
    ) -> Result<(), Failure> {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 55, 66])?;
        let clock: Arc<HistoryClock> = super::persistent_source::history_clock()?;
        run_renewal(
            case,
            request,
            &authority,
            &positions,
            &clock,
            PassWorker::new(owners),
            None,
        )
    }

    /// Prepare the opening and replacement leases on the original catalogue.
    /// # Errors
    /// Propagate setup, worker and observation failures.
    /// # Panics
    /// Require every selected position to preserve its own identity.
    fn run_renewal(
        case: SupportRenewal,
        request: OpeningRequest,
        authority: &SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
        clock: &Arc<HistoryClock>,
        worker: PassWorker<ManagedWorker>,
        prior: Option<absence::ExpiredFit>,
    ) -> Result<(), Failure> {
        let start: Instant = Instant::now();
        let cutoff: Instant = start.checked_add(super::WAIT).ok_or(Failure::Deadline)?;
        let at: Instant = start.checked_add(AGE / 2).ok_or(Failure::Deadline)?;
        let late: Instant = at
            .checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?;
        let (original, trial, edge): (PassTrial, PassTrial, RefreshTrial) =
            renewal_inputs(case, (at, late), request);
        let mut trial: PassTrial = trial;
        if let Some(history) = &prior {
            let PassTrial::Opening { missing, .. } = &mut trial else {
                return Err(Failure::Control);
            };
            *missing = Some(history.stamp());
        }
        let mut leases: Vec<Option<HistoryMappingLease>> =
            pass_leases(positions, clock, start..cutoff, original)?;
        let second: Vec<Option<HistoryMappingLease>> =
            pass_leases(positions, clock, start..cutoff, PassTrial::Complete)?;
        let issuers: Vec<Arc<HistoryMappingOwner>> = leases
            .iter()
            .flatten()
            .map(HistoryMappingLease::original_issuer)
            .collect();
        let fresh: Vec<Arc<HistoryMappingOwner>> = second
            .iter()
            .flatten()
            .map(HistoryMappingLease::original_issuer)
            .collect();
        leases.extend(second);
        let minimum: u8 = if case == SupportRenewal::TooFew { 5 } else { 4 };
        let mut probe: PassProbe<'_> = PassProbe::new(
            authority,
            positions,
            &issuers,
            trial,
            PassDecision::Compare(minimum),
            cutoff,
        );
        probe.transpose_absence = (case == SupportRenewal::Transposed).then_some(2);
        probe.frequency = prior.is_some()
            || matches!(
                case,
                SupportRenewal::LearnOnReturn | SupportRenewal::FirstGap
            );
        inspect_renewal(
            case,
            &probe,
            worker,
            leases,
            &fresh,
            (edge, at, late),
            prior,
        )
    }

    /// Observe selection and ordinals at each ordered close while the
    /// original worker, provider, observer and actual receipts are live.
    /// # Errors
    /// Preserve execution errors and incomplete readback.
    /// # Panics
    /// Refuse incorrect measurement credit or unconfirmed ownership.
    fn inspect_renewal(
        case: SupportRenewal,
        probe: &PassProbe<'_>,
        worker: PassWorker<ManagedWorker>,
        leases: Vec<Option<HistoryMappingLease>>,
        fresh: &[Arc<HistoryMappingOwner>],
        (edge, at, late): (RefreshTrial, Instant, Instant),
        mut prior: Option<absence::ExpiredFit>,
    ) -> Result<(), Failure> {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead;
        let PassTrial::Opening { request, .. } = probe.trial else {
            return Err(Failure::Control);
        };
        let issuers: &[Arc<HistoryMappingOwner>] = probe.issuers;
        let mut samples: Vec<(Instant, (i64, i64))> = Vec::new();
        let mut closed: Vec<Instant> = Vec::new();
        let mut staged: Vec<Option<time_core::FixtureOperatorSupport>> = Vec::new();
        let (pair, sent): (crate::ManagedProtectedCataloguePairReport, usize) = probe.run_on(
            worker,
            Some(ReturnTrial::Refresh(edge)),
            leases,
            None,
            &mut |read: CatalogueRead| -> Instant {
                if read == CatalogueRead::Projection
                    && let Some(history) = &mut prior
                {
                    assert!(history.observe(probe, closed.len()).is_ok());
                }
                sample_working_support(
                    case,
                    probe,
                    fresh,
                    &mut samples,
                    &mut closed,
                    (at, late),
                    read,
                )
            },
            &mut |estimate: Option<&time_core::FixtureConditionedCombination>,
                  support: Option<&time_core::FixtureOperatorSupport>| {
                assert!(!probe.prepared.replace(true));
                if matches!(request, OpeningRequest::Ranked(_)) {
                    assert!(support.is_none());
                    staged.push(
                        estimate
                            .and_then(time_core::FixtureConditionedCombination::operator_support),
                    );
                } else {
                    assert!(estimate.is_none() && support.is_some());
                    staged.push(support.copied());
                }
                if (case == SupportRenewal::WithdrawAbsence && staged.len() == 2)
                    || (case == SupportRenewal::Return && staged.len() == 4)
                {
                    assert_eq!(issuers[2].replace(None), Ok(()));
                }
            },
        )?;
        for issuer in issuers.iter().chain(fresh) {
            assert_eq!(Arc::strong_count(issuer), 1);
            assert!(!issuer.gate_is_held());
        }
        assert!(
            probe
                .observer
                .get()
                .is_some_and(|target: &Arc<PowerTarget>| -> bool { target.prepare().is_ok() })
        );
        check_working_support(case, probe, &pair, sent, &samples, &staged, &closed)?;
        let abandoned: Option<usize> = match case {
            SupportRenewal::InterruptedAbsence => Some(2),
            SupportRenewal::MeasuredExpired | SupportRenewal::GapLastValid => Some(1),
            _ => None,
        };
        check_renewal_slots(Some(case), abandoned, probe, &pair)?;
        if let Some(history) = prior {
            history.check(probe, &pair, case)?;
        }
        Ok(())
    }

    /// One original observer and provider per independent history.
    /// # Errors
    /// Preserve the first failed assertion premise or comparison.
    pub(super) fn refresh_working_support() -> Result<(), Failure> {
        use SupportRenewal::{
            FirstGap, GapExpired, GapLastValid, GapLateClose, InterruptedAbsence, LearnOnReturn,
            MeasuredExpired, MeasuredLateClose, MissingOverFit, RepeatedGap, Return, ScoredExpired,
            TooFew, Transposed, WithdrawAbsence,
        };
        use time_core::FixtureOperatorFaultBudget::OneFault;
        const SUPPORT: OpeningRequest = OpeningRequest::Support(OneFault);
        const SCORED: OpeningRequest = OpeningRequest::Ranked(PassCalculation::Supported(OneFault));
        const CASES: [(SupportRenewal, OpeningRequest); 24] = [
            (Return, SUPPORT),
            (Return, SCORED),
            (LearnOnReturn, SCORED),
            (FirstGap, SCORED),
            (FirstGap, SUPPORT),
            (TooFew, SUPPORT),
            (TooFew, SCORED),
            (ScoredExpired, SCORED),
            (InterruptedAbsence, SUPPORT),
            (InterruptedAbsence, SCORED),
            (Transposed, SUPPORT),
            (Transposed, SCORED),
            (WithdrawAbsence, SUPPORT),
            (WithdrawAbsence, SCORED),
            (GapExpired, SUPPORT),
            (GapExpired, SCORED),
            (GapLastValid, SUPPORT),
            (GapLastValid, SCORED),
            (GapLateClose, SUPPORT),
            (GapLateClose, SCORED),
            (MeasuredExpired, SUPPORT),
            (MeasuredLateClose, SUPPORT),
            (MissingOverFit, SUPPORT),
            (RepeatedGap, SCORED),
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        for ((case, request), owners) in CASES.into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
            run_working_support(case, request, owners)?;
        }
        forecast::scored_expiry()
    }

    /// Exclusive original-evidence age for the oscillator trials only.
    const MODEL_AGE_NS: u64 = 500_000_000;

    /// Read the selected slot directly before the comparison acquires it.
    struct RateSample {
        /// Common clock coordinate independently derived from the slot.
        at: time_domain::MonotonicNs,
        /// Position one's actual terminal trailing receive.
        received: time_domain::MonotonicNs,
        /// Original numerical operands before selection or prediction.
        row: RetainedRow,
    }

    /// Independent samples around one complete population. Capture the
    /// intervals before Core locks the history and the instant under custody.
    impl RateSample {
        /// Sample position one and the common clock before any projection lock.
        /// Missing history, contention or a failed conversion invalidates the trial.
        fn capture(
            probe: &PassProbe<'_>,
            epochs: Option<&[PassEpoch]>,
            now: Instant,
        ) -> Option<Self> {
            let original: &PassEpoch = epochs?.get(1)?;
            let clock: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = probe
                .authority
                .history_slot(probe.positions.first()?)
                .ok()?;
            Some(Self {
                at: clock.comparison_time(now).ok()?,
                received: original.timing[2].0,
                row: original.rows[2],
            })
        }
    }

    /// Both external observations for the same entire population.
    struct RefreshSample {
        projected: Instant,
        checked: Option<Instant>,
        bounds: Option<[(i64, i64); 4]>,
        rate: Option<RateSample>,
    }

    /// Advance only the final scripted read. The old measurement reaches
    /// its bound before its genuinely newer replacement.
    /// # Panics
    /// Require exact observations and distinguish the two lifetimes.
    fn model_close(samples: &[RefreshSample], before: bool) -> Option<Instant> {
        let initial: &RefreshSample = samples.first()?;
        let original: &RateSample = initial.rate.as_ref()?;
        let age: u64 = original
            .at
            .duration_since(original.received)
            .ok()?
            .nanoseconds();
        let allowance: u64 = MODEL_AGE_NS
            .checked_sub(age)?
            .checked_sub(u64::from(before))?;
        if samples.len() > 1 {
            let renewal: &RateSample = samples.last()?.rate.as_ref()?;
            assert!(renewal.received > original.received);
        }
        initial
            .projected
            .checked_add(Duration::from_nanos(allowance))
    }

    /// Read the actual post-settlement edge or a checked challenge on the
    /// same clock. Derive projection expiry from original capture times.
    /// # Panics
    /// Require the close, checked arithmetic and an edge inside the work budget.
    fn publication_sample(probe: &PassProbe<'_>) -> Instant {
        assert!(!probe.prepared.get());
        let at: Option<Instant> = match probe.accounting {
            None => Some(Instant::now()),
            Some(Readback::Elapsed(delay)) => probe
                .checked
                .get()
                .and_then(|checked: Instant| -> Option<Instant> { checked.checked_add(delay) }),
            Some(Readback::Last | Readback::Expired) => {
                let extra: u64 = u64::from(probe.accounting == Some(Readback::Expired));
                probe
                    .last_publication
                    .get()
                    .and_then(|last: Instant| -> Option<Instant> {
                        let instant: Instant = last.checked_add(Duration::from_nanos(extra))?;
                        assert!(probe.checked.get()? < instant && instant < probe.cutoff);
                        Some(instant)
                    })
            }
            Some(Readback::Deadline) => Some(probe.cutoff),
            Some(
                Readback::Reversed
                | Readback::Revoke
                | Readback::ReturnLast
                | Readback::ReturnExpired
                | Readback::ReturnDeadline,
            ) => probe
                .checked
                .get()
                .and_then(|close: Instant| close.checked_add(Duration::from_millis(32))),
        };
        assert!(probe.checked.get().is_some() && at.is_some());
        at.unwrap_or(probe.cutoff)
    }

    /// Script the gap only after all issue locks have retired. In particular
    /// the last mapping can actually be withdrawn. The historical age must
    /// remain unchanged and no fresh sample can be taken on that binding.
    /// # Panics
    /// Require complete release, successful withdrawal and checked time shifts.
    fn refresh_handoff(
        probe: &PassProbe<'_>,
        later: &[Arc<HistoryMappingOwner>],
        edge: crate::nts_ke_experiment::managed_preview::CatalogueRead,
    ) -> Instant {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead;

        let published: Instant = publication_sample(probe);
        if edge == CatalogueRead::Released {
            assert!(
                later
                    .iter()
                    .all(|owner: &Arc<HistoryMappingOwner>| !owner.gate_is_held())
            );
            assert!(
                probe
                    .observer
                    .get()
                    .is_some_and(|target: &Arc<PowerTarget>| !target.receiving_gate_is_held())
            );
            if probe.accounting == Some(Readback::Revoke) {
                assert_eq!(
                    later
                        .last()
                        .map(|issuer: &Arc<HistoryMappingOwner>| issuer.replace(None)),
                    Some(Ok(()))
                );
            }
            return published;
        }
        assert_eq!(edge, CatalogueRead::Handoff);
        assert_ne!(probe.accounting, Some(Readback::Revoke));
        check_refresh_gates(probe, later, probe.positions.len(), true);
        let tick: Duration = Duration::from_nanos(1);
        let sample: Option<Instant> = match probe.accounting {
            Some(Readback::Reversed) => published.checked_sub(tick),
            Some(Readback::ReturnLast) => probe.last_publication.get(),
            Some(Readback::ReturnExpired) => probe
                .last_publication
                .get()
                .and_then(|end: Instant| end.checked_add(tick)),
            Some(Readback::ReturnDeadline) => Some(probe.cutoff),
            Some(Readback::Elapsed(_)) => published.checked_add(tick),
            None => Some(Instant::now()),
            Some(Readback::Last | Readback::Expired | Readback::Deadline | Readback::Revoke) => {
                Some(published)
            }
        };
        assert!(sample.is_some());
        sample.unwrap_or(probe.cutoff)
    }

    /// Script only the post-close edges shared by the controller and
    /// polling trials. Ordinary projection and close keep their own scripts.
    /// # Panics
    /// Require all renewed authorities at every actual publication sample.
    fn correction_sample(
        probe: &PassProbe<'_>,
        later: &[Arc<HistoryMappingOwner>],
        edge: crate::nts_ke_experiment::managed_preview::CatalogueRead,
    ) -> Option<Instant> {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead;
        match edge {
            CatalogueRead::Released | CatalogueRead::Handoff => {
                Some(refresh_handoff(probe, later, edge))
            }
            CatalogueRead::Accounting => {
                check_refresh_gates(probe, later, probe.positions.len(), true);
                Some(publication_sample(probe))
            }
            CatalogueRead::Projection | CatalogueRead::Closing => None,
        }
    }

    /// Require the precise renewed prefix and the untouched original tail.
    /// # Panics
    /// Reject wrong clocks, missing guards, lost history or a second close.
    fn sample_refresh(
        probe: &PassProbe<'_>,
        later: &[Arc<HistoryMappingOwner>],
        trial: RefreshTrial,
        samples: &mut Vec<RefreshSample>,
        first: &mut Option<Vec<PassEpoch>>,
        edge: crate::nts_ke_experiment::managed_preview::CatalogueRead,
    ) -> Instant {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead;
        if let Some(at) = correction_sample(probe, later, edge) {
            return at;
        }
        let closing: bool = edge == CatalogueRead::Closing;
        let replaced: usize = samples.len() - usize::from(closing);
        check_refresh_gates(probe, later, replaced, closing);
        let now: Instant = Instant::now();
        if closing {
            assert!(probe.prepared.replace(false));
            let at: Instant = match (trial, replaced) {
                (RefreshTrial::LastValid(at), 1) => at,
                (RefreshTrial::Expired(end), 1) => end,
                (RefreshTrial::ModelExpiry(edge), index) if edge == index => {
                    let value: Option<Instant> = model_close(samples, false);
                    assert!(value.is_some());
                    value.unwrap_or(now)
                }
                (RefreshTrial::ModelLast, 2) => {
                    let value: Option<Instant> = model_close(samples, true);
                    assert!(value.is_some());
                    value.unwrap_or(now)
                }
                _ => now,
            };
            assert!(at >= now && at < probe.cutoff);
            assert!(samples[replaced].checked.replace(at).is_none());
            probe.checked.set(Some(at));
            return at;
        }
        assert!(!probe.prepared.get());
        assert!(
            probe
                .checked
                .get()
                .is_none_or(|prior: Instant| prior <= now)
        );
        probe.projected.set(Some(now));
        let current: Option<Vec<PassEpoch>> = pass_epochs(probe.authority, probe.positions).ok();
        if matches!(
            probe.accounting,
            Some(
                Readback::Last | Readback::Expired | Readback::ReturnLast | Readback::ReturnExpired
            )
        ) {
            probe
                .last_publication
                .set(current.as_deref().and_then(last_projection_instant));
        }
        let rate: Option<RateSample> = if probe.frequency {
            let witness: Option<RateSample> = RateSample::capture(probe, current.as_deref(), now);
            assert!(witness.is_some());
            witness
        } else {
            None
        };
        if let Some(prior) = first {
            let admitted: usize = if trial == RefreshTrial::Missing && replaced == 2 {
                1
            } else {
                replaced
            };
            assert!(current.is_some());
            if let Some(current) = current {
                check_epoch_prefix(prior, &current, admitted);
            }
        } else {
            assert_eq!(replaced, 0);
            assert!(current.is_some());
            *first = current;
        }
        let bounds: Option<[(i64, i64); 4]> = if probe.positions.len() == 4 {
            let intervals: Result<[(i64, i64); 4], Failure> = support_intervals(probe);
            assert!(intervals.is_ok());
            intervals.ok()
        } else {
            None
        };
        samples.push(RefreshSample {
            projected: now,
            checked: None,
            bounds,
            rate,
        });
        now
    }

    /// Compute the union's outer bounds from direct intersections of the
    /// three representatives. Position two is a sibling even after renewal.
    /// # Panics
    /// A replacement may change both the majority and the support interval.
    fn check_refresh_geometry(
        bounds: &[(i64, i64); 4],
        decision: &crate::ProtectedOperatorObservation,
        support: time_core::FixtureOperatorSupport,
        replaced: usize,
        roles: &[time_core::FixturePositionRole],
    ) {
        use time_core::FixtureOperatorFaultBudget::OneFault;
        use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};
        let intersection = |indices: &[usize]| -> Option<(i64, i64)> {
            let mut lower: i64 = i64::MIN;
            let mut upper: i64 = i64::MAX;
            for &index in indices {
                lower = lower.max(bounds[index].0);
                upper = upper.min(bounds[index].1);
            }
            (lower <= upper).then_some((lower, upper))
        };
        let all: Option<(i64, i64)> = intersection(&[0, 1, 3]);
        let one_fault: bool = support.budget() == OneFault;
        let mut hull: Option<(i64, i64)> = all;
        if one_fault {
            for pair in [[0, 1], [0, 3], [1, 3]] {
                if let Some((low, high)) = intersection(&pair) {
                    hull = Some(match hull {
                        Some((a, b)) => (a.min(low), b.max(high)),
                        None => (low, high),
                    });
                }
            }
        }
        assert_eq!(support.bounds_q33(), hull);
        assert_eq!(support.working(), 3);
        assert_eq!(all.is_some(), matches!(replaced, 2 | 3));
        assert_eq!(
            decision.comparison().maximum_depth(),
            if all.is_some() { 3 } else { 2 }
        );
        assert_eq!(
            decision.comparison().has_common_tick(),
            all.is_some() || one_fault
        );
        assert_eq!(
            decision.agreement_kind(),
            if all.is_some() || one_fault {
                ProtectedAgreementKind::Witnessed
            } else {
                ProtectedAgreementKind::BelowMinimum
            }
        );
        let expected: [time_core::FixturePositionRole; 4] = if all.is_some() {
            [OuterSupporter, OuterSupporter, Sibling, OuterSupporter]
        } else if !one_fault {
            [ComparedOnly, ComparedOnly, Sibling, ComparedOnly]
        } else if replaced == 1 {
            [OuterSupporter, ComparedOnly, Sibling, OuterSupporter]
        } else {
            [OuterSupporter, OuterSupporter, Sibling, ComparedOnly]
        };
        assert_eq!(roles, expected);
    }

    /// Observe whether the actual grouped calculation earned new output
    /// before the original power, policy, mapping and age rechecks.
    #[derive(Clone, Copy)]
    enum PreparedRefresh {
        /// The original geometry-only comparison.
        Support(time_core::FixtureOperatorSupport),
        /// Combined reference when credit was available.
        Reference(Option<time_core::FixtureConditionedCombination>),
    }

    /// Position 1 leads the authenticated pair on stratum. The root distances
    /// differ by about one second on a common base over 100 million seconds.
    /// One renewal cannot cross a tenfold reselection threshold. Only the
    /// leader's own new observation can earn the next estimate in these runs.
    /// # Errors
    /// Preserve any missing closing observation or unsupported population.
    /// # Panics
    /// Check both edges of the public report and the actual staged value.
    fn check_reference_event(
        pair: &crate::ManagedProtectedCataloguePairReport,
        decision: &crate::ProtectedOperatorObservation,
        replaced: usize,
        roles: &[time_core::FixturePositionRole],
        staged: Option<time_core::FixtureConditionedCombination>,
        trial: RefreshTrial,
    ) -> Result<(), Failure> {
        use time_core::FixtureCombinationSourceStatus::{Contributor, OutsideWitness, Principal};
        use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};
        use time_core::FixturePrincipalOutcomeKind::{
            ReferenceReady, RetainedWithoutNewEstimate, Unavailable,
        };
        let update: &time_core::FixtureReferenceUpdate =
            decision.reference_update().ok_or(Failure::Control)?;
        let lost: bool = trial == RefreshTrial::LostWitness && replaced > 0;
        let expected: time_core::FixturePrincipalOutcomeKind = match replaced {
            _ if lost => Unavailable,
            0 | 2 => ReferenceReady,
            _ => RetainedWithoutNewEstimate,
        };
        assert!(decision.principal_requested() && decision.combination_requested());
        assert!(decision.operator_support().is_none());
        assert_eq!(decision.comparison().has_common_tick(), !lost);
        assert_eq!(update.kind(), expected);
        assert_eq!(update.updated_position(), replaced.checked_sub(1));
        assert_eq!(update.principal_position(), (!lost).then_some(1));
        assert_eq!(update.estimate().is_some(), expected == ReferenceReady);
        assert_eq!(update.estimate(), staged.as_ref());
        match roles.len() {
            2 if lost => assert_eq!(roles, [ComparedOnly; 2]),
            2 => assert_eq!(roles, [OuterSupporter; 2]),
            3 => assert_eq!(roles, [OuterSupporter; 3]),
            4 => assert_eq!(
                roles,
                [OuterSupporter, OuterSupporter, Sibling, ComparedOnly]
            ),
            _ => return Err(Failure::Control),
        }
        if let Some(estimate) = update.estimate() {
            assert_eq!(estimate.principal_position(), 1);
            let support: time_core::FixtureOperatorSupport =
                estimate.operator_support().ok_or(Failure::Control)?;
            assert_eq!(usize::from(support.working()), roles.len().min(3));
            assert!(
                support.bounds_q33().is_some() && estimate.maximum_displacement_q33().is_some()
            );
            if roles.len() == 2 {
                assert_eq!(estimate.statuses(), [Contributor, Principal]);
            } else if roles.len() == 3 {
                assert_eq!(estimate.statuses(), [Contributor, Principal, Contributor]);
            } else {
                assert_eq!(
                    estimate.statuses(),
                    [Contributor, Principal, OutsideWitness, OutsideWitness]
                );
            }
        }
        if replaced == 0 {
            let original: &crate::ManagedProtectedCatalogueReport = pair.first();
            assert!(std::ptr::eq(
                original.initial_principal().ok_or(Failure::Control)?,
                original.series().get(1).ok_or(Failure::Control)?
            ));
            assert_eq!(original.combined_estimate(), update.estimate());
        } else if replaced == roles.len() {
            let current: &crate::ManagedProtectedCatalogueReport =
                pair.second().ok_or(Failure::Control)?;
            assert!(current.initial_principal().is_none());
            assert_eq!(current.combined_estimate(), update.estimate());
        }
        Ok(())
    }

    /// A one-shot calculation cannot own a profile through renewal.
    /// # Errors
    /// Preserve fixture and invocation failures.
    /// # Panics
    /// Refuse both unsupported modes before registration or first submission.
    fn check_frequency_mode(
        probe: &PassProbe<'_>,
        slot: &'static WorkerSlot,
    ) -> Result<(), Failure> {
        use crate::nts_ke_experiment::managed_preview::CataloguePasses;
        let calls: Cell<usize> = Cell::new(0);
        for passes in [CataloguePasses::One, CataloguePasses::Pair] {
            let refusal: SourceProtectedProbeFailure = refused_request(
                probe.authority,
                probe.positions,
                probe.cutoff,
                slot,
                &calls,
                probe.decision.profiled_request(probe.trial, true)?,
                passes,
            )?;
            assert_eq!(
                refusal.source_policy_error(),
                Some(SourcePolicyError::InvalidSelection)
            );
            assert_eq!(calls.get(), 0);
        }
        Ok(())
    }

    /// Inspect the actual comparison in the public first, prefix or last report.
    /// # Errors
    /// Reject a missing or refused observation in a successful prefix.
    fn refresh_decision(
        pair: &crate::ManagedProtectedCataloguePairReport,
        replaced: usize,
    ) -> Result<crate::ProtectedOperatorObservation, Failure> {
        let report: &crate::ManagedProtectedCatalogueReport = if replaced == 0 {
            pair.first()
        } else if replaced == pair.first().population() {
            pair.second().ok_or(Failure::Control)?
        } else {
            return pair
                .intermediate_decision(replaced)
                .copied()
                .ok_or(Failure::Control);
        };
        report
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)
    }

    /// Compare historical readings without rendering raw chart coordinates.
    /// # Panics
    /// Fail at the calling assertion if the two readings differ.
    #[track_caller]
    fn assert_coordinate(actual: time_domain::MonotonicNs, expected: time_domain::MonotonicNs) {
        let matches: bool = actual == expected;
        assert!(matches, "original chart coordinate changed");
    }

    /// Follow the model to the original principal at its earning round.
    /// # Errors
    /// Refuse a missing decision, report or warmup.
    /// # Panics
    /// A replacement or later evaluation must not relabel a prediction.
    fn check_forecast_origin(
        pair: &crate::ManagedProtectedCataloguePairReport,
        decision: &crate::ProtectedOperatorObservation,
        model: &time_core::FixtureConditionedForecast,
        earned: usize,
    ) -> Result<(), Failure> {
        let series: &ManagedProtectedSeriesReport = if earned == 0 {
            pair.first().series().get(1).ok_or(Failure::Control)?
        } else if earned == pair.first().population() {
            pair.second()
                .ok_or(Failure::Control)?
                .series()
                .get(1)
                .ok_or(Failure::Control)?
        } else {
            pair.intermediate_members(earned)
                .ok_or(Failure::Control)?
                .nth(1)
                .ok_or(Failure::Control)?
                .0
        };
        let facts: &crate::ProtectedSeriesEvidence = series.evidence().ok_or(Failure::Control)?;
        let original: crate::ProtectedOperatorObservation = refresh_decision(pair, earned)?;
        assert_eq!(model.newest_row().context(), facts.context());
        assert_eq!(
            model.newest_row().observation_key(),
            facts.inputs()[2].observation_key()
        );
        assert_coordinate(model.received_at(), facts.inputs()[2].received_at());
        assert_coordinate(model.projected_at(), original.projection_coordinate());
        assert_coordinate(model.evaluated_at(), decision.projection_coordinate());
        Ok(())
    }

    /// Compare the delivered model with stored rows and the two actual
    /// combined rates. Admission is determined independently from stratum,
    /// initial credit and the renewed position, including after witness loss.
    /// # Errors
    /// Preserve an absent report, clock conversion or unsupported prediction.
    /// # Panics
    /// Check the original source and both times, every rate transition and
    /// the absence of model renewal from a mere prediction.
    fn check_frequency_event(
        pair: &crate::ManagedProtectedCataloguePairReport,
        replaced: usize,
        samples: &[RefreshSample],
        trial: RefreshTrial,
        clock: forecast::ExpectedClock,
    ) -> Result<(), Failure> {
        use time_core::{
            FixtureConditionedCombination, FixtureConditionedForecast, FixtureConditionedFrequency,
            FixtureFrequencyAdmission,
        };
        let decision: crate::ProtectedOperatorObservation = refresh_decision(pair, replaced)?;
        let Some(current): Option<&RateSample> = samples[replaced].rate.as_ref() else {
            assert!(decision.frequency().is_none());
            return Ok(());
        };
        let changed: bool = replaced >= 2 && trial != RefreshTrial::LostWitness;
        let index: usize = if changed { 2 } else { 0 };
        let event: NonZeroU64 = u64::try_from(replaced + 1)
            .ok()
            .and_then(NonZeroU64::new)
            .ok_or(Failure::Control)?;
        let status: &FixtureConditionedFrequency = decision.frequency().ok_or(Failure::Control)?;
        forecast::check_emission(
            &decision,
            event,
            (replaced == index).then_some(current),
            clock,
        )?;
        let expected: FixtureFrequencyAdmission = if replaced == index {
            FixtureFrequencyAdmission::Accepted {
                emitted_round: event,
            }
        } else {
            FixtureFrequencyAdmission::NoReady {
                emitted_round: Some(event),
            }
        };
        assert_eq!(status.admission(), expected);
        let model: &FixtureConditionedForecast = status
            .forecast()
            .map_err(|_: time_core::FixtureFrequencyError| -> Failure { Failure::Control })?;
        let source: &RateSample = samples[index].rate.as_ref().ok_or(Failure::Control)?;
        assert_eq!(model.emitted_round().get(), if changed { 3 } else { 1 });
        assert_eq!(model.principal_position(), 1);
        check_forecast_origin(pair, &decision, model, index)?;
        forecast::check_row(model.newest_row(), source);
        assert_eq!(model.projected_at(), source.at);
        assert_eq!(model.received_at(), source.received);
        assert_eq!(model.evaluated_at(), current.at);
        assert_eq!(
            model.evidence_age().nanoseconds(),
            current.at.nanoseconds() - source.received.nanoseconds()
        );
        let old: &FixtureConditionedCombination =
            pair.first().combined_estimate().ok_or(Failure::Control)?;
        let earned: crate::ProtectedOperatorObservation = refresh_decision(pair, index)?;
        let fresh: &FixtureConditionedCombination = earned
            .reference_update()
            .and_then(time_core::FixtureReferenceUpdate::estimate)
            .ok_or(Failure::Control)?;
        check_forecast_difference(status, old, fresh, samples, changed && replaced == index)?;
        let elapsed: f64 = decision
            .projected_at()
            .duration_since(earned.projected_at())
            .as_secs_f64();
        check_frequency_points(model, old, fresh, changed, elapsed);
        let closing: Option<FixtureConditionedForecast> = status.closing_forecast();
        assert_eq!(
            closing
                .as_ref()
                .map(FixtureConditionedForecast::evaluated_at),
            Some(decision.closing_coordinate()),
            "missing or mistimed prediction at close {replaced}"
        );
        let point: FixtureConditionedForecast = closing.ok_or(Failure::Control)?;
        assert_eq!(point.received_at(), source.received);
        assert_eq!(point.projected_at(), source.at);
        forecast::check_row(point.newest_row(), source);
        assert_eq!(point.emitted_round(), model.emitted_round());
        assert_eq!(point.principal_position(), 1);
        assert_eq!(
            point.evidence_age().nanoseconds(),
            decision.closing_coordinate().nanoseconds() - source.received.nanoseconds()
        );
        let closing_elapsed: f64 = decision
            .checked_at()
            .duration_since(earned.projected_at())
            .as_secs_f64();
        if trial == RefreshTrial::ModelLast && replaced == 2 {
            let prior: &RateSample = samples[0].rate.as_ref().ok_or(Failure::Control)?;
            assert_eq!(
                decision.closing_coordinate().nanoseconds() - prior.received.nanoseconds(),
                MODEL_AGE_NS - 1
            );
            assert!(closing_elapsed > elapsed);
        }
        check_frequency_points(&point, old, fresh, changed, closing_elapsed);
        Ok(())
    }

    /// Compare historical facts to the slot sampled before its replacement.
    /// # Errors
    /// Reject an incomplete report or a missing fact.
    /// # Panics
    /// Every label, generation, lifetime and terminal allocation must match.
    fn check_series_evidence(
        member: &ManagedProtectedSeriesReport,
        epoch: &PassEpoch,
    ) -> Result<(), Failure> {
        let ManagedProtectedTerminal::Ordinary(last) = member.terminal() else {
            return Err(Failure::Control);
        };
        assert!(std::ptr::eq(
            epoch.terminal.as_ptr(),
            last.original_worker_history()
        ));
        let facts: &crate::ProtectedSeriesEvidence = member.evidence().ok_or(Failure::Control)?;
        assert_coordinate(facts.admitted_at(), epoch.published);
        assert_eq!(format!("{facts:?}"), "ProtectedSeriesEvidence { .. }");
        for (index, input) in facts.inputs().iter().enumerate() {
            assert_eq!(format!("{input:?}"), "ProtectedSeriesInput { .. }");
            assert_eq!(facts.context(), epoch.rows[index].context);
            assert_eq!(input.observation_key(), epoch.rows[index].key);
            assert_eq!(input.observation_key().get(), [1, 2, 3][index]);
            assert_coordinate(input.received_at(), epoch.timing[index].0);
            assert_coordinate(input.valid_through(), epoch.timing[index].1);
        }
        Ok(())
    }

    /// Check both chart readings from elapsed host time since each terminal
    /// receive and independently find the earliest bound in the committed rows.
    /// # Errors
    /// Refuse lost receipts, reversed time or an empty population.
    /// # Panics
    /// Reject a changed clock origin or an omitted limiting stamp.
    fn check_comparison_times(
        decision: &crate::ProtectedOperatorObservation,
        epochs: &[&PassEpoch],
    ) -> Result<(), Failure> {
        use time_domain::{MonotonicDurationNs, MonotonicNs};
        let mut minimum: Option<MonotonicNs> = None;
        for epoch in epochs {
            let original: Arc<ManagedProtectedHistory> =
                epoch.terminal.upgrade().ok_or(Failure::Control)?;
            for (host, observed) in [
                (decision.projected_at(), decision.projection_coordinate()),
                (decision.checked_at(), decision.closing_coordinate()),
            ] {
                let elapsed: Duration = host
                    .checked_duration_since(original.history().received_at())
                    .ok_or(Failure::Deadline)?;
                let span: MonotonicDurationNs = observed
                    .duration_since(epoch.timing[2].0)
                    .map_err(|_: time_domain::DomainError| Failure::Deadline)?;
                let same_age: bool = u128::from(span.nanoseconds()) == elapsed.as_nanos();
                assert!(same_age, "chart and host ages differ");
            }
            for (_, end) in epoch.timing {
                if minimum.is_none_or(|previous: MonotonicNs| end < previous) {
                    minimum = Some(end);
                }
            }
        }
        assert_coordinate(
            decision.earliest_input_cutoff(),
            minimum.ok_or(Failure::Control)?,
        );
        assert!(decision.closing_coordinate() <= decision.earliest_input_cutoff());
        Ok(())
    }

    /// Read the actual prefix and suffix for this successful comparison.
    /// # Errors
    /// Preserve missing jobs or observations and caller readback failures.
    /// # Panics
    /// Reject a shortened or renumbered population or substituted report.
    fn read_refresh(
        pair: &crate::ManagedProtectedCataloguePairReport,
        replaced: usize,
        mut check: impl FnMut(
            usize,
            &ManagedProtectedSeriesReport,
            time_core::FixturePositionRole,
        ) -> Result<(), Failure>,
    ) -> Result<crate::ProtectedOperatorObservation, Failure> {
        use crate::{ManagedProtectedSeriesReport, ProtectedOperatorObservation};
        use time_core::FixturePositionRole;
        let count: usize = pair.first().population();
        let members: Vec<(&ManagedProtectedSeriesReport, FixturePositionRole)>;
        let decision: ProtectedOperatorObservation;
        if replaced == 0 || replaced == count {
            let pass: &crate::ManagedProtectedCatalogueReport = if replaced == 0 {
                pair.first()
            } else {
                pair.second().ok_or(Failure::Control)?
            };
            decision = pass
                .operator_decision()
                .and_then(Result::ok)
                .ok_or(Failure::Control)?;
            members = pass.operator_members().ok_or(Failure::Control)?.collect();
        } else {
            decision = *pair
                .intermediate_decision(replaced)
                .ok_or(Failure::Control)?;
            members = pair
                .intermediate_members(replaced)
                .ok_or(Failure::Control)?
                .collect();
        }
        assert_eq!(members.len(), count);
        for (index, (member, role)) in members.into_iter().enumerate() {
            let pass: &crate::ManagedProtectedCatalogueReport = if index < replaced {
                pair.second().ok_or(Failure::Control)?
            } else {
                pair.first()
            };
            assert!(std::ptr::eq(
                member,
                pass.series().get(index).ok_or(Failure::Control)?
            ));
            check(index, member, role)?;
        }
        Ok(decision)
    }

    /// Pair the public result with the exact original allocations and clocks
    /// at this replacement count. Neither endpoint is an intermediate record.
    /// # Errors
    /// Refuse missing series, decisions or timing evidence.
    /// # Panics
    /// A stale contributor, changed quorum or wrong support must be visible.
    fn check_refresh_sample(
        pair: &crate::ManagedProtectedCataloguePairReport,
        replaced: usize,
        epochs: &[&PassEpoch],
        sample: &RefreshSample,
        observation: PreparedRefresh,
        trial: RefreshTrial,
    ) -> Result<(), Failure> {
        use time_core::{FixtureOperatorFaultBudget, FixturePositionRole};
        let count: usize = pair.first().population();
        assert_eq!(epochs.len(), count);
        let mut roles: Vec<FixturePositionRole> = Vec::new();
        let decision: crate::ProtectedOperatorObservation = read_refresh(
            pair,
            replaced,
            |index: usize,
             member: &ManagedProtectedSeriesReport,
             role: FixturePositionRole|
             -> Result<(), Failure> {
                roles.push(role);
                check_series_evidence(member, epochs[index])
            },
        )?;
        assert_eq!(decision.projected_at(), sample.projected);
        assert_eq!(Some(decision.checked_at()), sample.checked);
        check_comparison_times(&decision, epochs)?;
        let limit: time_domain::MonotonicNs = decision.earliest_input_cutoff();
        if matches!(trial, RefreshTrial::LastValid(_)) {
            assert_coordinate(limit, epochs[3].timing[0].1);
            assert!(
                epochs[..3]
                    .iter()
                    .all(|epoch: &&PassEpoch| epoch.timing[0].1 > limit)
            );
            if replaced == 0 {
                assert_eq!(roles[3], FixturePositionRole::ComparedOnly);
            } else {
                assert_coordinate(decision.closing_coordinate(), limit);
            }
        } else if trial == RefreshTrial::Equal && replaced == 0 {
            assert_coordinate(limit, epochs[0].timing[0].1);
            assert!(
                epochs
                    .iter()
                    .all(|epoch: &&PassEpoch| epoch.timing[2].1 > limit)
            );
        }
        let unanimous: bool = trial == RefreshTrial::Unanimous;
        assert_eq!(
            decision.comparison().threshold().configured(),
            if unanimous { 3 } else { 2 }
        );
        let staged: time_core::FixtureOperatorSupport = match observation {
            PreparedRefresh::Reference(estimate) => {
                return check_reference_event(pair, &decision, replaced, &roles, estimate, trial);
            }
            PreparedRefresh::Support(value) => value,
        };
        assert_eq!(decision.operator_support(), Some(staged));
        assert!(!decision.combination_requested() && decision.reference_update().is_none());
        assert_eq!(
            staged.budget(),
            if unanimous {
                FixtureOperatorFaultBudget::NoFaults
            } else {
                FixtureOperatorFaultBudget::OneFault
            }
        );
        if let Some(intervals) = &sample.bounds {
            check_refresh_geometry(intervals, &decision, staged, replaced, &roles);
        } else {
            assert_eq!(usize::from(staged.working()), count);
            assert!(!roles.contains(&FixturePositionRole::Sibling));
        }
        Ok(())
    }

    /// Predict charged submissions, committed positions, completed decisions
    /// and the first refusal, independently of the reports under test.
    fn refresh_outcome(
        trial: RefreshTrial,
        count: usize,
    ) -> (usize, usize, usize, Option<crate::ProtectedHistoryError>) {
        use crate::ProtectedHistoryError::{Core, MappingWithdrawn, Policy};
        use RefreshTrial::{
            BeforeFloor, Equal, Expired, FirstWithdrawn, LastValid, Missing, RenewedWithdrawn,
            Restricted, RetainedWithdrawn, Unanimous,
        };
        match trial {
            Equal
            | Unanimous
            | RefreshTrial::ThirdWitness
            | RefreshTrial::LostWitness
            | RefreshTrial::ModelLast
            | RefreshTrial::RetireOriginal => (count, count, count + 1, None),
            RefreshTrial::ModelExpiry(edge) => (
                edge,
                edge,
                edge,
                Some(crate::ProtectedHistoryError::Combination(
                    time_core::FixtureConditionedCombinationError::Frequency(
                        time_core::FixtureFrequencyError::Expired,
                    ),
                )),
            ),
            FirstWithdrawn => (0, 0, 0, Some(MappingWithdrawn)),
            BeforeFloor | LastValid(_) => {
                (1, 1, 2, Some(Policy(SourcePolicyError::InvalidSelection)))
            }
            Expired(_) => (
                1,
                1,
                1,
                Some(Core(time_core::FixtureConditionedError::Expired)),
            ),
            RetainedWithdrawn | RenewedWithdrawn => (2, 2, 2, Some(MappingWithdrawn)),
            Restricted => (2, 2, 2, Some(Policy(SourcePolicyError::Disabled))),
            Missing => (2, 1, 2, Some(Policy(SourcePolicyError::Stale))),
        }
    }

    /// Reconcile each attempted comparison with independent stage observations.
    /// # Panics
    /// Refuse a lost or repeated measurement or a model exposed before the
    /// next job is refused for starting before the preceding close.
    fn check_refresh_progress(
        trial: RefreshTrial,
        pair: &crate::ManagedProtectedCataloguePairReport,
        samples: &[RefreshSample],
        staged: &[PreparedRefresh],
        submitted: usize,
        successful: usize,
    ) {
        if trial == RefreshTrial::ModelExpiry(2) {
            assert!(
                pair.intermediate_decision(2).is_none(),
                "expired prior was published"
            );
        }
        assert_eq!(samples.len(), submitted + 1);
        assert_eq!(
            staged.len(),
            samples.len() - usize::from(trial == RefreshTrial::Missing),
            "refresh must use the newly committed prefix"
        );
        let late: bool = matches!(
            trial,
            RefreshTrial::Expired(_) | RefreshTrial::ModelExpiry(_)
        );
        assert_eq!(
            samples
                .iter()
                .filter(|entry: &&RefreshSample| entry.checked.is_some())
                .count(),
            successful + usize::from(late)
        );
    }

    /// Count every submission, independent projection, staged result and
    /// guarded close. Withdrawal after staging must never expose that result.
    /// # Errors
    /// Propagate missing packet, observation or retained history evidence.
    /// # Panics
    /// Stop at the intended edge with all earlier observations intact.
    fn check_refresh(
        probe: &PassProbe<'_>,
        trial: RefreshTrial,
        pair: &crate::ManagedProtectedCataloguePairReport,
        sent: usize,
        samples: &[RefreshSample],
        staged: &[PreparedRefresh],
        first: &[PassEpoch],
    ) -> Result<(), Failure> {
        use RefreshTrial::{BeforeFloor, FirstWithdrawn, LastValid, Missing};
        let count: usize = probe.positions.len();
        let (submitted, accepted, successful, refusal): (
            usize,
            usize,
            usize,
            Option<crate::ProtectedHistoryError>,
        ) = refresh_outcome(trial, count);
        assert_eq!(
            sent,
            count + submitted,
            "unexpected dispatch count for {trial:?}, first refusal {:?}, second refusal {:?}",
            pair.first().operator_decision().and_then(Result::err),
            pair.second()
                .and_then(crate::ManagedProtectedCatalogueReport::operator_decision)
                .and_then(Result::err),
        );
        check_refresh_progress(trial, pair, samples, staged, submitted, successful);
        check_pair_status(pair, ReturnTrial::Refresh(trial))?;
        check_pass_jobs(
            pair.first(),
            probe.positions,
            probe.trial,
            count,
            probe.close_error,
            None,
        )?;
        if matches!(trial, FirstWithdrawn | RefreshTrial::ModelExpiry(0)) {
            assert!(pair.second().is_none());
            assert_eq!(pair.first().operator_decision(), refusal.map(Err));
        } else {
            let second: &crate::ManagedProtectedCatalogueReport =
                pair.second().ok_or(Failure::Control)?;
            assert_eq!(second.population(), count);
            assert_eq!(second.series().len(), submitted);
            assert_eq!(second.power_unregistration_error(), probe.close_error);
            assert_eq!(second.idle_interruption(), None);
            assert_eq!(
                second
                    .interruption()
                    .map(SourceProtectedProbeFailure::labels),
                match trial {
                    BeforeFloor => Some(("currentness", "control")),
                    LastValid(_) => Some(("currentness", "deadline")),
                    _ => None,
                }
            );
            check_collected_series(
                second,
                probe.positions,
                probe.trial,
                (trial == Missing).then_some(1),
                None,
            )?;
            check_fresh_jobs(pair.first(), second)?;
            if let Some(reason) = refusal {
                assert_eq!(second.operator_decision(), Some(Err(reason)));
                assert!(second.operator_members().is_none());
                assert!(
                    second.initial_principal().is_none() && second.combined_estimate().is_none()
                );
            } else if matches!(probe.trial, PassTrial::Ranked { .. })
                && count == 2
                && trial == RefreshTrial::Equal
            {
                check_joined_means(
                    probe.authority,
                    probe.positions,
                    second,
                    probe
                        .decision
                        .request(probe.trial)?
                        .ok_or(Failure::Control)?
                        .horizon,
                    false,
                )?;
            }
        }
        let current: Vec<PassEpoch> = pass_epochs(probe.authority, probe.positions)?;
        check_epoch_prefix(first, &current, accepted);
        for replaced in 0..successful {
            let epochs: Vec<&PassEpoch> = current[..replaced]
                .iter()
                .chain(&first[replaced..])
                .collect();
            check_refresh_sample(
                pair,
                replaced,
                &epochs,
                &samples[replaced],
                staged[replaced],
                trial,
            )?;
            check_frequency_event(pair, replaced, samples, trial, probe.expected_clock)?;
        }
        for absent in (successful..=count).chain([0, count, usize::MAX]) {
            assert!(pair.intermediate_decision(absent).is_none());
            assert!(pair.intermediate_members(absent).is_none());
        }
        Ok(())
    }

    /// Keep two different suppliers at the same revision for each position.
    /// Withdraw just one or lose policy after numerical preparation.
    /// # Errors
    /// Preserve any unexpected failure of setup, retirement or report reading.
    /// # Panics
    /// Each staged population must own the right inputs and retire its guards.
    fn run_refresh(
        probe: &PassProbe<'_>,
        trial: RefreshTrial,
        leases: Vec<Option<HistoryMappingLease>>,
        later: &[Arc<HistoryMappingOwner>],
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
        observe: Option<&crate::nts_ke_experiment::managed_preview::ReferenceObserver<'_>>,
    ) -> Result<(), Failure> {
        collect_refresh(probe, trial, leases, later, owners, observe).map(drop)
    }

    /// Return the same fully checked pair for observations spanning two clocks.
    /// # Errors
    /// Preserve acquisition and readback failure before exposing the reports.
    /// # Panics
    /// Check preparation, registration, each prefix and final retirement.
    fn collect_refresh(
        probe: &PassProbe<'_>,
        trial: RefreshTrial,
        leases: Vec<Option<HistoryMappingLease>>,
        later: &[Arc<HistoryMappingOwner>],
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
        observe: Option<&crate::nts_ke_experiment::managed_preview::ReferenceObserver<'_>>,
    ) -> Result<crate::ManagedProtectedCataloguePairReport, Failure> {
        use crate::nts_ke_experiment::managed_preview::CatalogueRead;
        use time_core::{FixtureConditionedCombination, FixtureOperatorSupport};
        let mut samples: Vec<RefreshSample> = Vec::new();
        let mut staged: Vec<PreparedRefresh> = Vec::new();
        let mut first: Option<Vec<PassEpoch>> = None;
        let (pair, sent): (crate::ManagedProtectedCataloguePairReport, usize) = probe.run(
            owners,
            Some(ReturnTrial::Refresh(trial)),
            leases,
            observe,
            &mut |edge: CatalogueRead| -> Instant {
                sample_refresh(probe, later, trial, &mut samples, &mut first, edge)
            },
            &mut |estimate: Option<&FixtureConditionedCombination>,
                  support: Option<&FixtureOperatorSupport>|
             -> () {
                assert!(!probe.prepared.replace(true));
                let replaced: usize = staged.len();
                if matches!(probe.trial, PassTrial::Ranked { .. }) {
                    assert!(support.is_none());
                    assert_eq!(
                        estimate.is_some(),
                        replaced == 0 || (replaced == 2 && trial != RefreshTrial::LostWitness)
                    );
                    staged.push(PreparedRefresh::Reference(estimate.copied()));
                } else {
                    assert!(estimate.is_none() && support.is_some());
                    staged.extend(support.copied().map(PreparedRefresh::Support));
                }
                match (trial, replaced) {
                    (RefreshTrial::FirstWithdrawn, 0) | (RefreshTrial::RetainedWithdrawn, 2) => {
                        assert_eq!(probe.issuers[2].replace(None), Ok(()));
                    }
                    (RefreshTrial::RenewedWithdrawn, 2) => {
                        assert_eq!(later[0].replace(None), Ok(()));
                    }
                    (RefreshTrial::RetireOriginal, 2) => {
                        assert_eq!(probe.issuers[1].replace(None), Ok(()));
                    }
                    (RefreshTrial::Restricted, 2) => probe.restrict_last(),
                    _ => {}
                }
            },
        )?;
        for owner in probe.issuers.iter().chain(later) {
            assert_eq!(Arc::strong_count(owner), 1);
            assert!(!owner.gate_is_held());
        }
        assert!(
            probe
                .observer
                .get()
                .is_some_and(|target: &Arc<PowerTarget>| target.prepare().is_ok())
        );
        check_refresh(
            probe,
            trial,
            &pair,
            sent,
            &samples,
            &staged,
            first.as_deref().ok_or(Failure::Control)?,
        )?;
        Ok(pair)
    }

    /// Assign each dedicated worker exactly one scenario.
    /// # Errors
    /// Refuse an unknown slot or unrepresentable boundary.
    fn refresh_trial(index: usize, end: Instant) -> Result<RefreshTrial, Failure> {
        Ok(match index {
            3 => RefreshTrial::Unanimous,
            4 => RefreshTrial::LastValid(
                end.checked_sub(Duration::from_nanos(1))
                    .ok_or(Failure::Deadline)?,
            ),
            5 => RefreshTrial::Expired(end),
            6 => RefreshTrial::FirstWithdrawn,
            7 | 15 | 24 => RefreshTrial::RetainedWithdrawn,
            8 | 14 | 25 => RefreshTrial::RenewedWithdrawn,
            9 => RefreshTrial::Restricted,
            10 => RefreshTrial::BeforeFloor,
            11 => RefreshTrial::Missing,
            13 | 23 => RefreshTrial::LostWitness,
            19 => RefreshTrial::ModelExpiry(0),
            20 => RefreshTrial::ModelExpiry(2),
            21 => RefreshTrial::ModelLast,
            22 => RefreshTrial::RetireOriginal,
            0 | 1 | 2 | 12 | 16 | 17 | 18 => RefreshTrial::Equal,
            _ => return Err(Failure::Arguments),
        })
    }

    /// Drive actual sequential jobs and full comparisons. For four positions
    /// the phase groups change from A,A,A,B to B,B,A,A. Both middle decisions
    /// have all three representatives together. Only the first one still uses
    /// the original allocation at the sibling.
    /// # Errors
    /// Propagate fixture and worker preparation or acquisition failure.
    fn refresh_catalogue() -> Result<(), Failure> {
        use time_core::FixtureOperatorFaultBudget::{NoFaults, OneFault};
        const COUNT: usize = 26;
        static SLOTS: [WorkerSlot; COUNT] = [const { WorkerSlot::new() }; COUNT];
        static CLAIMS: [ProcessAdmission; COUNT] = [const { ProcessAdmission::new() }; COUNT];
        for index in 0..COUNT {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                match index {
                    0 | 12 | 13 | 17 | 19 | 21 | 23 => operator_catalogue([44, 22])?,
                    1 => operator_catalogue([
                        44, 22, 33, 55, 17, 61, 18, 71, 68, 94, 15, 87, 64, 31, 46, 2,
                    ])?,
                    _ => operator_catalogue([44, 22, 44, 55])?,
                };
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let start: Instant = Instant::now();
            let cutoff: Instant = start.checked_add(super::WAIT).ok_or(Failure::Deadline)?;
            let end: Instant = start.checked_add(AGE / 2).ok_or(Failure::Deadline)?;
            let trial: RefreshTrial = refresh_trial(index, end)?;
            let unanimous: bool = trial == RefreshTrial::Unanimous;
            let request: PassTrial = if index >= 12 {
                PassTrial::Ranked {
                    preferred: 1,
                    end: None,
                    calculation: PassCalculation::Supported(if positions.len() == 2 {
                        NoFaults
                    } else {
                        OneFault
                    }),
                }
            } else {
                PassTrial::Support {
                    budget: if unanimous { NoFaults } else { OneFault },
                    split: false,
                }
            };
            let vectors: PassTrial = if index >= 12 {
                request
            } else {
                PassTrial::Complete
            };
            let timing: PassTrial =
                if matches!(trial, RefreshTrial::LastValid(_) | RefreshTrial::Expired(_)) {
                    PassTrial::EarlierEnd(end)
                } else {
                    vectors
                };
            let mut leases: Vec<Option<HistoryMappingLease>> =
                pass_leases(&positions, &common, start..cutoff, timing)?;
            let mut next: Vec<Option<HistoryMappingLease>> =
                pass_leases(&positions, &common, start..cutoff, vectors)?;
            let issuers: Vec<Arc<HistoryMappingOwner>> = leases
                .iter()
                .flatten()
                .map(HistoryMappingLease::original_issuer)
                .collect();
            let later: Vec<Arc<HistoryMappingOwner>> = next
                .iter()
                .flatten()
                .map(HistoryMappingLease::original_issuer)
                .collect();
            if trial == RefreshTrial::Missing {
                next[1] = None;
            }
            leases.extend(next);
            let mut probe: PassProbe<'_> = PassProbe::new(
                &authority,
                &positions,
                &issuers,
                request,
                PassDecision::Compare(if unanimous { 3 } else { 2 }),
                cutoff,
            );
            probe.frequency = index >= 17;
            if index == 17 {
                check_frequency_mode(&probe, &SLOTS[index])?;
            }
            run_refresh(
                &probe,
                trial,
                leases,
                &later,
                (&SLOTS[index], &CLAIMS[index]),
                None,
            )?;
        }
        forecast::retained_supporter()
    }

    /// Separate the configured ceiling from the two-operator floor. Only the
    /// first position in each group counts, regardless of sibling agreement.
    /// # Errors
    /// Propagate unexpected collection failures and missing observations.
    /// # Panics
    /// Require the exact early quorum refusal and a restored two-group witness.
    fn check_group_floor() -> Result<(), Failure> {
        use crate::ProtectedAgreementKind::{AvailabilityUnknown, InsufficientGroups, Witnessed};
        use crate::ProtectedHistoryError::Core;
        use crate::nts_ke_experiment::managed_preview::CatalogueComparison;
        use PassDecision::{BeforeFloor, Compare, Insufficient};
        use time_core::FixturePositionRole::{OuterSupporter, Sibling};
        use time_core::{ConfiguredQuorum, FixtureConditionedError, QuorumError};
        const TWO: [u64; 4] = [44, 22, 44, 22];
        const CASES: [(PassDecision, [u64; 4]); 5] = [
            (Insufficient(15), [44, 22, 33, 55]),
            (Insufficient(1), [44; 4]),
            (Insufficient(3), TWO),
            (BeforeFloor, TWO),
            (Compare(1), TWO),
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        for (index, (decision, labels)) in CASES.into_iter().enumerate() {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                operator_catalogue(labels)?;
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let pass: crate::ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &common,
                PassTrial::Complete,
                (&SLOTS[index], &CLAIMS[index]),
                decision,
            )?;
            if let Insufficient(minimum) = decision {
                assert_eq!(
                    pass.operator_decision(),
                    Some(Err(Core(FixtureConditionedError::Quorum(
                        QuorumError::InsufficientWorkingGroups,
                    ))))
                );
                assert_quorum(&pass, Some((minimum, InsufficientGroups)));
            } else if decision == BeforeFloor {
                assert_eq!(
                    pass.operator_decision(),
                    Some(Err(Core(FixtureConditionedError::Chronology)))
                );
                assert_quorum(&pass, Some((3, AvailabilityUnknown)));
                // Sibling 3 advanced its processing time by 1 ns without
                // replacing the fit. The same instant remains valid for
                // historical comparison of the original committed rows.
                let earlier: Instant = authority
                    .history_slot(&positions[3])
                    .map_err(|_: SourcePolicyError| -> Failure { Failure::Control })?
                    .floor()
                    .and_then(|floor: Instant| -> Option<Instant> {
                        floor.checked_sub(Duration::from_nanos(1))
                    })
                    .ok_or(Failure::Deadline)?;
                let request: CatalogueComparison = decision
                    .request(PassTrial::Complete)?
                    .ok_or(Failure::Control)?;
                let pair: ConfiguredQuorum = ConfiguredQuorum::new(2)
                    .map_err(|_: QuorumError| -> Failure { Failure::Control })?;
                let historical: crate::ProtectedHistoryComparison = pass
                    .compare_operators_at(&authority, earlier, request.horizon, pair)
                    .map_err(|_: crate::ProtectedHistoryError| -> Failure { Failure::Control })?;
                assert_eq!(historical.threshold().working(), 2);
                assert_eq!(historical.maximum_depth(), 2);
            } else {
                assert_quorum(&pass, Some((1, Witnessed)));
                let summary: crate::ProtectedHistoryComparison = pass
                    .operator_decision()
                    .and_then(Result::ok)
                    .ok_or(Failure::Control)?
                    .comparison();
                assert_eq!(summary.threshold().working(), 2);
                assert_eq!(summary.threshold().required(), 2);
                assert_eq!(summary.maximum_depth(), 2);
                assert!(summary.has_common_tick());
                check_operator_members(
                    &pass,
                    &positions,
                    &[OuterSupporter, OuterSupporter, Sibling, Sibling],
                )?;
            }
        }
        Ok(())
    }

    /// Expected terminal grouping for the fixed closing vectors. A stale or
    /// unavailable input must never be counted as a dissenting working group.
    fn closing_status(index: usize, refused: bool) -> (u8, ProtectedAgreementKind) {
        match index {
            1 => (3, ProtectedAgreementKind::NoMajority),
            2 => (3, ProtectedAgreementKind::BelowMinimum),
            3 => (2, ProtectedAgreementKind::Witnessed),
            4 => (4, ProtectedAgreementKind::InsufficientGroups),
            _ if refused => (3, ProtectedAgreementKind::AvailabilityUnknown),
            _ => (3, ProtectedAgreementKind::Witnessed),
        }
    }

    /// Exercise the real grouped request before provider and observer retirement.
    /// # Errors
    /// Preserve setup failures and unexpected public refusals.
    /// # Panics
    /// A bare collection, completed disagreement, interrupted pass and late
    /// loss of authority must have different observable results.
    pub(super) fn close_operator_pass() -> Result<(), Failure> {
        use crate::{
            ManagedProtectedCatalogueReport, ProtectedHistoryComparison, ProtectedHistoryError,
        };
        use PassDecision::{BeforeCutoff, Expired, LastValid};
        use time_core::FixtureOutcomeKind;
        use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};
        static SLOTS: [WorkerSlot; CLOSING_TRIALS] = [const { WorkerSlot::new() }; CLOSING_TRIALS];
        static CLAIMS: [ProcessAdmission; CLOSING_TRIALS] =
            [const { ProcessAdmission::new() }; CLOSING_TRIALS];
        refuse_missing_operator()?;
        check_group_floor()?;
        for (index, (decision, trial, expected)) in closing_cases().into_iter().enumerate() {
            let labels: [u64; 4] = match index {
                0 | 1 => [44, 22, 33, 55],
                2 | 3 => [44, 22, 44, 55],
                _ => [44, 22, 33, 44],
            };
            let (mut authority, positions): (
                SourcePolicyAuthority,
                Vec<SourceConfigurationSnapshot>,
            ) = operator_catalogue(labels)?;
            let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
            let acquisition: PassTrial = if matches!(decision, LastValid | Expired) {
                PassTrial::EarlierEnd(
                    Instant::now()
                        .checked_add(AGE / 2)
                        .ok_or(Failure::Deadline)?,
                )
            } else {
                trial
            };
            let pass: ManagedProtectedCatalogueReport = collect_with_decision(
                &authority,
                &positions,
                &common,
                acquisition,
                (&SLOTS[index], &CLAIMS[index]),
                decision,
            )?;
            let observed: Result<crate::ProtectedOperatorObservation, ProtectedHistoryError> =
                pass.operator_decision().ok_or(Failure::Control)?;
            assert_eq!(observed.err(), expected, "{index} {decision:?}");
            assert_quorum(&pass, Some(closing_status(index, expected.is_some())));
            if let Ok(value) = observed {
                assert_eq!(format!("{value:?}"), "ProtectedOperatorObservation { .. }");
                let outcome: ProtectedHistoryComparison = value.comparison();
                let (configured, groups, required, depth, kind): (
                    u8,
                    u8,
                    u8,
                    usize,
                    FixtureOutcomeKind,
                ) = match index {
                    0 => (3, 4, 3, 3, FixtureOutcomeKind::WitnessedFixture),
                    1 => (3, 4, 3, 2, FixtureOutcomeKind::NoMajority),
                    2 => (3, 3, 3, 2, FixtureOutcomeKind::InsufficientAgreement),
                    3 => (2, 3, 2, 2, FixtureOutcomeKind::WitnessedFixture),
                    _ => (3, 3, 3, 3, FixtureOutcomeKind::WitnessedFixture),
                };
                assert!(outcome.by_declared_operator());
                assert_eq!(outcome.threshold().configured(), configured);
                assert_eq!(outcome.threshold().working(), groups);
                assert_eq!(outcome.threshold().required(), required);
                assert_eq!(outcome.maximum_depth(), depth);
                assert_eq!(outcome.outer(), kind);
                assert_eq!(
                    outcome.has_common_tick(),
                    kind == FixtureOutcomeKind::WitnessedFixture
                );
                let roles: [time_core::FixturePositionRole; 4] = match index {
                    0 => [OuterSupporter, OuterSupporter, OuterSupporter, ComparedOnly],
                    1 => [ComparedOnly; 4],
                    2 => [ComparedOnly, ComparedOnly, Sibling, ComparedOnly],
                    3 => [OuterSupporter, OuterSupporter, Sibling, ComparedOnly],
                    _ => [OuterSupporter, OuterSupporter, OuterSupporter, Sibling],
                };
                check_operator_members(&pass, &positions, &roles)?;
                if decision == PassDecision::AtHorizon {
                    check_operator_revision(
                        &mut authority,
                        &positions,
                        3,
                        &pass,
                        value.projected_at(),
                        decision.request(trial)?.ok_or(Failure::Control)?.horizon,
                        outcome,
                    )?;
                    check_operator_members(&pass, &positions, &roles)?;
                }
                if matches!(decision, LastValid | BeforeCutoff) {
                    check_member_epochs(&mut authority, &positions, &pass, decision)?;
                    assert_eq!(pass.operator_decision(), Some(Ok(value)));
                    check_operator_members(&pass, &positions, &roles)?;
                }
            }
        }
        grouped_limits()?;
        check_ranked_pass()?;
        check_support_pass()?;
        check_weighted_pass()
    }

    /// Re-enable one record without changing its peer, definition or availability.
    /// # Errors
    /// Propagate authority and receipt lookup failures.
    /// # Panics
    /// Both a source-only and endpoint-only epoch change invalidate the original.
    fn check_member_epochs(
        authority: &mut SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
        pass: &crate::ManagedProtectedCatalogueReport,
        decision: PassDecision,
    ) -> Result<(), Failure> {
        use crate::SourcePolicyTarget;
        let member: &ManagedProtectedSeriesReport = &pass.series()[3];
        let target: SourcePolicyTarget = match decision {
            PassDecision::LastValid => {
                let value: crate::ProtectedOperatorObservation = pass
                    .operator_decision()
                    .and_then(Result::ok)
                    .ok_or(Failure::Control)?;
                let epochs: Vec<PassEpoch> = pass_epochs(authority, positions)?;
                let originals: Vec<&PassEpoch> = epochs.iter().collect();
                check_comparison_times(&value, &originals)?;
                let end: time_domain::MonotonicNs = value.earliest_input_cutoff();
                assert_eq!(
                    pass.operator_members()
                        .ok_or(Failure::Control)?
                        .nth(3)
                        .ok_or(Failure::Control)?
                        .1,
                    time_core::FixturePositionRole::Sibling
                );
                assert_coordinate(end, value.closing_coordinate());
                assert_coordinate(end, epochs[3].timing[0].1);
                assert!(
                    epochs[..3]
                        .iter()
                        .all(|epoch: &PassEpoch| epoch.timing[0].1 > end)
                );
                let source: SourceHandle = authority.source(3).map_err(Failure::SourcePolicy)?;
                authority.source_target(&source)
            }
            PassDecision::BeforeCutoff => {
                authority.endpoint_target(SocketAddr::from(([127, 0, 0, 4], 123)))
            }
            _ => return Err(Failure::Arguments),
        }
        .map_err(Failure::SourcePolicy)?;
        assert_eq!(
            member.check_catalogue_receipts(
                &authority.catalogue_policy().map_err(|_| Failure::Control)?
            ),
            Ok(())
        );
        authority
            .reenable(&[target])
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(
            member.check_catalogue_receipts(
                &authority.catalogue_policy().map_err(|_| Failure::Control)?
            ),
            Err(SourcePolicyError::Stale)
        );
        Ok(())
    }

    /// Compare complete acquisitions before and after collapsing nonadjacent siblings.
    /// # Errors
    /// Propagate acquisition, projection or unexpected policy refusal.
    /// # Panics
    /// Distinguish missing availability from dissent and enforce original custody.
    pub(super) fn operator_pass() -> Result<(), Failure> {
        use time_core::FixtureOutcomeKind::{InsufficientAgreement, NoMajority, WitnessedFixture};
        static SLOTS: [WorkerSlot; 5] = [const { WorkerSlot::new() }; 5];
        static CLAIMS: [ProcessAdmission; 5] = [const { ProcessAdmission::new() }; 5];
        operator_preflight()?;
        for (index, (labels, expected)) in [
            ([44, 22, 33, 55], Some((4, 3, WitnessedFixture))),
            ([44, 22, 44, 55], Some((3, 2, InsufficientAgreement))),
            ([44, 22, 33, 44], Some((3, 3, WitnessedFixture))),
            ([44, 22, 33, 55], Some((4, 2, NoMajority))),
            ([44; 4], None),
        ]
        .into_iter()
        .enumerate()
        {
            let trial: PassTrial = match index {
                2 => {
                    PassTrial::EarlierEnd(Instant::now().checked_add(AGE).ok_or(Failure::Deadline)?)
                }
                3 => PassTrial::Split,
                _ => PassTrial::Complete,
            };
            check_operator_pass(labels, trial, expected, (&SLOTS[index], &CLAIMS[index]))?;
        }
        Ok(())
    }

    /// Compare the two populations on the same pass and unchanged measurement times.
    /// # Errors
    /// Preserve setup, projection or acquisition failures.
    /// # Panics
    /// Detect wrong thresholds, hidden dissent or renewed validity.
    fn check_operator_pass(
        labels: [u64; 4],
        trial: PassTrial,
        expected: Option<(u8, usize, time_core::FixtureOutcomeKind)>,
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
    ) -> Result<(), Failure> {
        use crate::ProtectedHistoryError::Core;
        use crate::{ManagedProtectedCatalogueReport, ProtectedHistoryComparison};
        use time_core::{ConfiguredQuorum, FixtureConditionedError, QuorumError};
        use time_domain::{MonotonicDurationNs, MonotonicNs};
        let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| Failure::Deadline)?;
        let q = |value: u8| -> Result<ConfiguredQuorum, Failure> {
            ConfiguredQuorum::new(value).map_err(|_| Failure::Arguments)
        };
        let unavailable: crate::ProtectedHistoryError = Core(FixtureConditionedError::Quorum(
            QuorumError::InsufficientWorkingGroups,
        ));
        let (mut authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue(labels)?;
        let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
        let pass: ManagedProtectedCatalogueReport =
            collect_pass(&authority, &positions, &common, trial, owners)?;
        assert_quorum(&pass, None);
        let at: Instant = Instant::now();
        let ungrouped: ProtectedHistoryComparison = pass
            .compare_at(&authority, at, horizon, q(2)?)
            .map_err(|_| Failure::Control)?;
        assert!(!ungrouped.by_declared_operator());
        assert_eq!(ungrouped.threshold().working(), 4);
        assert_eq!(
            ungrouped.maximum_depth(),
            if trial == PassTrial::Split { 2 } else { 3 }
        );
        let Some((groups, depth, outcome)) = expected else {
            assert_eq!(
                pass.compare_operators_at(&authority, at, horizon, q(1)?),
                Err(unavailable)
            );
            return Ok(());
        };
        let result: ProtectedHistoryComparison = pass
            .compare_operators_at(&authority, at, horizon, q(3)?)
            .map_err(|_| Failure::Control)?;
        assert!(result.by_declared_operator());
        assert_eq!(result.threshold().working(), groups);
        assert_eq!(result.threshold().required(), 3);
        assert_eq!(result.maximum_depth(), depth);
        assert_eq!(result.outer(), outcome);
        assert_eq!(result.has_common_tick(), depth == 3);
        let pair: ProtectedHistoryComparison = pass
            .compare_operators_at(&authority, at, horizon, q(2)?)
            .map_err(|_| Failure::Control)?;
        assert_eq!(pair.threshold().required(), groups / 2 + 1);
        assert_eq!(pair.has_common_tick(), trial != PassTrial::Split);
        if groups == 3 {
            assert_eq!(
                pass.compare_operators_at(&authority, at, horizon, q(4)?),
                Err(unavailable)
            );
            if let PassTrial::EarlierEnd(end) = trial {
                let last: Instant = end
                    .checked_sub(Duration::from_nanos(1))
                    .ok_or(Failure::Deadline)?;
                assert_eq!(
                    pass.compare_operators_at(&authority, last, horizon, q(3)?),
                    Ok(result)
                );
                assert_eq!(
                    pass.compare_operators_at(&authority, end, horizon, q(3)?),
                    Err(Core(FixtureConditionedError::Expired))
                );
            }
            let sibling: usize = if labels[2] == labels[0] { 2 } else { 3 };
            check_operator_revision(
                &mut authority,
                &positions,
                sibling,
                &pass,
                at,
                horizon,
                result,
            )?;
            assert_eq!(
                pass.compare_at(&authority, at, horizon, q(2)?),
                Ok(ungrouped)
            );
        }
        Ok(())
    }

    /// A hidden sibling remains necessary even after the representative was chosen.
    /// # Errors
    /// Propagate setup and history ownership errors.
    /// # Panics
    /// Detect skipping a busy slot, late regrouping or comparison effects.
    fn check_operator_revision(
        authority: &mut SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
        sibling: usize,
        pass: &crate::ManagedProtectedCatalogueReport,
        at: Instant,
        horizon: time_domain::MonotonicDurationNs,
        result: crate::ProtectedHistoryComparison,
    ) -> Result<(), Failure> {
        use crate::ProtectedHistoryError::Policy;
        let q: time_core::ConfiguredQuorum =
            time_core::ConfiguredQuorum::new(result.threshold().configured())
                .map_err(|_: time_core::QuorumError| Failure::Control)?;
        let before: Vec<PassEpoch> = pass_epochs(authority, positions)?;
        let held: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
            .history_slot(&positions[sibling])
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(
            pass.compare_operators_at(authority, at, horizon, q),
            Err(Policy(SourcePolicyError::Contended))
        );
        drop(held);
        assert_eq!(
            pass.compare_operators_at(authority, at, horizon, q),
            Ok(result)
        );
        let current: &SourceConfigurationSnapshot = &positions[sibling];
        let address: u8 = u8::try_from(sibling + 1).map_err(|_| Failure::Control)?;
        let target: crate::KePreviewTarget = crate::KePreviewTarget::for_catalogue(
            SocketAddr::from(([127, 0, 0, address], 4460)),
            "Time.Example",
            Some(time_core::DeclaredOperator::new(NonZeroU64::MIN)),
        )
        .map_err(|_| Failure::Arguments)?;
        let replacement: SourceConfigurationSnapshot = authority
            .replace_ke_preview_configuration(current, current.addresses().clone(), target)
            .map_err(Failure::SourcePolicy)?;
        let restored_scale: SourceConfigurationSnapshot = authority
            .replace_source_scale(&replacement, crate::SourceScale::UnsmearedUtc)
            .map_err(Failure::SourcePolicy)?;
        assert_ne!(
            restored_scale.declared_operator(),
            current.declared_operator()
        );
        assert_eq!(
            pass.compare_operators_at(authority, at, horizon, q),
            Err(Policy(SourcePolicyError::ConfigurationChanged))
        );
        check_epoch_prefix(&before, &pass_epochs(authority, positions)?, 0);
        Ok(())
    }

    /// One original observation and the same contributor's tracking inputs.
    /// Keep exact phase and both halves of the reference coordinate.
    #[derive(Clone, Copy, Eq, PartialEq)]
    struct RetainedRow {
        context: time_core::DeclaredObservationContext,
        key: NonZeroU64,
        midpoint_ns: u64,
        half: bool,
        phase: i128,
        peer_distance_bits: u64,
        half_delay_bits: u64,
    }

    /// Independent readback of the committed allocation and all freshness fields.
    struct PassEpoch {
        terminal: Weak<ManagedProtectedHistory>,
        association: NonZeroU64,
        published: time_domain::MonotonicNs,
        timing: [(time_domain::MonotonicNs, time_domain::MonotonicNs); 3],
        rows: [RetainedRow; 3],
        precision_bits: u64,
        root_terms: [u64; 3],
        fit: [[u64; 4]; 5],
    }

    /// Retain each point, both enclosure endpoints and its absolute error.
    /// # Errors
    /// Reject a missing completed fit independently of timing metadata.
    fn fit_bits(core: &time_core::FixtureConditionedSource) -> Result<[[u64; 4]; 5], Failure> {
        let fit: &time_core::ConditionedHistoryReport =
            core.history().report().ok_or(Failure::Control)?;
        let phase: time_core::ConditionedPhaseSeconds = fit.phase_correction_seconds();
        let rate: time_core::ConditionedRateRatio = fit.frequency_ratio();
        let phase_sd: time_core::ConditionedPhaseStandardError = fit.phase_standard_error();
        let rate_sd: time_core::ConditionedRateStandardError = fit.rate_standard_error();
        let sse: time_core::ConditionedWeightedSecondsSquared = fit.weighted_seconds_squared();
        Ok([
            [
                phase.value(),
                phase.lower(),
                phase.upper(),
                phase.absolute_error(),
            ],
            [
                rate.value(),
                rate.lower(),
                rate.upper(),
                rate.absolute_error(),
            ],
            [
                phase_sd.value(),
                phase_sd.lower(),
                phase_sd.upper(),
                phase_sd.absolute_error(),
            ],
            [
                rate_sd.value(),
                rate_sd.lower(),
                rate_sd.upper(),
                rate_sd.absolute_error(),
            ],
            [sse.value(), sse.lower(), sse.upper(), sse.absolute_error()],
        ]
        .map(|values: [f64; 4]| -> [u64; 4] { values.map(f64::to_bits) }))
    }

    /// Read the stored numerical owner once per position without changing custody.
    /// # Errors
    /// Preserve contention and missing or incomplete publication.
    fn pass_epochs(
        authority: &SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
    ) -> Result<Vec<PassEpoch>, Failure> {
        use time_core::{FixtureConditionedSource, FixtureContributor, FixtureProjectionTerms};
        use time_domain::MonotonicNs;
        let mut epochs: Vec<PassEpoch> = Vec::new();
        for original in positions {
            let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> =
                authority
                    .history_slot(original)
                    .map_err(Failure::SourcePolicy)?;
            let core: &FixtureConditionedSource = slot.committed().ok_or(Failure::Control)?;
            let (published, stamps, terms): (
                MonotonicNs,
                &[FixtureContributor],
                FixtureProjectionTerms,
            ) = core.committed_timing().ok_or(Failure::Control)?;
            let rows: &[FixtureContributor; 3] = stamps.try_into().map_err(|_| Failure::Control)?;
            let originals: &[time_core::ExactObservationRow; 3] = core
                .history()
                .original_rows()
                .try_into()
                .map_err(|_| Failure::Control)?;
            let retained = |index: usize| -> Result<RetainedRow, Failure> {
                let row: &time_core::ExactObservationRow =
                    originals.get(index).ok_or(Failure::Control)?;
                let stamp: &FixtureContributor = rows.get(index).ok_or(Failure::Control)?;
                if stamp.key() != row.observation_key() {
                    return Err(Failure::Control);
                }
                Ok(RetainedRow {
                    context: row.context(),
                    key: row.observation_key(),
                    midpoint_ns: row.reference_whole_ns(),
                    half: row.reference_half(),
                    phase: row.corrected_phase_numerator(),
                    peer_distance_bits: row.peer_distance_seconds().to_bits(),
                    half_delay_bits: stamp.half_delay_seconds().to_bits(),
                })
            };
            epochs.push(PassEpoch {
                terminal: slot.terminal_witness().ok_or(Failure::Control)?,
                association: core.history().context().association_generation(),
                published,
                timing: rows.map(|stamp: FixtureContributor| -> (MonotonicNs, MonotonicNs) {
                    (stamp.received_at(), stamp.valid_through())
                }),
                rows: [retained(0)?, retained(1)?, retained(2)?],
                precision_bits: core
                    .history()
                    .current_precision_seconds()
                    .ok_or(Failure::Control)?
                    .to_bits(),
                root_terms: [
                    terms.half_delay_seconds(),
                    terms.dispersion_seconds(),
                    terms.skew_seconds_per_second(),
                ]
                .map(f64::to_bits),
                fit: fit_bits(core)?,
            });
        }
        Ok(epochs)
    }

    /// Only newly admitted positions may advance. Disagreement geometry can
    /// remain identical even after a terminal receipt or lifetime was replaced.
    /// # Panics
    /// Require the independently expected prefix and exact rejected suffix.
    fn check_pass_retention(previous: &[PassEpoch], next: &[PassEpoch], trial: PassTrial) {
        let changed: usize = match trial {
            PassTrial::Complete
            | PassTrial::Split
            | PassTrial::Support { .. }
            | PassTrial::Ranked { .. }
            | PassTrial::EarlierEnd(_)
            | PassTrial::Opening { .. } => previous.len(),
            PassTrial::WithdrawLast => previous.len() - 1,
            PassTrial::Unmapped => 0,
            PassTrial::Contended(index) => index,
            PassTrial::IdleResume | PassTrial::BeforeFloor | PassTrial::Partial => 1,
        };
        check_epoch_prefix(previous, next, changed);
    }

    /// Require exact retained cutoffs and allocations beyond the admitted prefix.
    /// # Panics
    /// Detect missing positions or a changed association, timing or terminal.
    fn check_epoch_prefix(previous: &[PassEpoch], next: &[PassEpoch], changed: usize) {
        assert_eq!(previous.len(), next.len());
        assert!((2..=16).contains(&previous.len()) && changed <= previous.len());
        for (index, (before, after)) in previous.iter().zip(next).enumerate() {
            assert_eq!(
                Weak::ptr_eq(&before.terminal, &after.terminal),
                index >= changed
            );
            if index < changed {
                assert!(
                    before.association < after.association && before.published < after.published
                );
            } else {
                check_same_epoch(before, after);
            }
        }
    }

    /// Require identity, time and all numerical fields to survive refusal.
    /// # Panics
    /// Any replacement, including an equal-valued terminal, fails this check.
    fn check_same_epoch(before: &PassEpoch, after: &PassEpoch) {
        assert!(Weak::ptr_eq(&before.terminal, &after.terminal));
        assert_eq!(before.association, after.association);
        assert!(before.published == after.published && before.timing == after.timing);
        assert!(
            before.rows == after.rows
                && before.precision_bits == after.precision_bits
                && before.root_terms == after.root_terms
                && before.fit == after.fit,
            "retained numerical source changed"
        );
    }

    /// Exercise an ordered fit, one dissenter, and each refusal on the same catalogue.
    /// # Errors
    /// Preserve setup, worker and history inspection failures.
    /// # Panics
    /// Reject a partial population or a comparison using a previous fit.
    pub(super) fn catalogue_pass() -> Result<(), Failure> {
        use crate::{
            ManagedProtectedCatalogueReport, ProtectedHistoryComparison, ProtectedHistoryError,
        };
        use ProtectedHistoryError::Policy;
        use time_core::ConfiguredQuorum;
        use time_domain::{MonotonicDurationNs, MonotonicNs};
        static SLOTS: [WorkerSlot; 8] = [const { WorkerSlot::new() }; 8];
        static CLAIMS: [ProcessAdmission; 8] = [const { ProcessAdmission::new() }; 8];
        let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| Failure::Deadline)?;
        let q: ConfiguredQuorum = ConfiguredQuorum::new(3).map_err(|_| Failure::Control)?;
        let (authority, positions): (SourcePolicyAuthority, [SourceConfigurationSnapshot; 4]) =
            comparison_population(horizon, q)?;
        pass_preflight(&authority, &positions, &SLOTS[0])?;
        let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
        let collect =
            |index: usize, trial: PassTrial| -> Result<ManagedProtectedCatalogueReport, Failure> {
                super::persistent_source::await_processing_floor(
                    Instant::now()
                        .checked_add(Duration::from_millis(5))
                        .ok_or(Failure::Deadline)?,
                )?;
                collect_pass(
                    &authority,
                    &positions,
                    &common,
                    trial,
                    (&SLOTS[index], &CLAIMS[index]),
                )
            };
        let pass: ManagedProtectedCatalogueReport = collect(0, PassTrial::Complete)?;
        let result: ProtectedHistoryComparison = check_pass_fit(&pass, &authority, horizon, q)?;
        let mut prior: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
        let at: Instant = Instant::now();
        let held: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
            .history_slot(&positions[1])
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(
            pass.compare_at(&authority, at, horizon, q),
            Err(Policy(SourcePolicyError::Contended))
        );
        let blocked: ManagedProtectedCatalogueReport = collect(1, PassTrial::Contended(1))?;
        drop(held);
        let current: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
        check_pass_retention(&prior, &current, PassTrial::Contended(1));
        prior = current;
        assert_eq!(
            blocked.compare_at(&authority, Instant::now(), horizon, q),
            Err(Policy(SourcePolicyError::InvalidSelection))
        );
        assert_eq!(
            pass.compare_at(&authority, Instant::now(), horizon, q),
            Err(Policy(SourcePolicyError::Stale))
        );
        for (index, trial) in [
            PassTrial::WithdrawLast,
            PassTrial::Unmapped,
            PassTrial::IdleResume,
            PassTrial::BeforeFloor,
            PassTrial::Partial,
        ]
        .into_iter()
        .enumerate()
        {
            let report: ManagedProtectedCatalogueReport = collect(index + 2, trial)?;
            let current: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
            check_pass_retention(&prior, &current, trial);
            prior = current;
            let time: Instant = Instant::now();
            let refusal: SourcePolicyError = if report.series().len() == 4 {
                SourcePolicyError::Stale
            } else {
                SourcePolicyError::InvalidSelection
            };
            assert_eq!(
                report.compare_at(&authority, time, horizon, q),
                Err(Policy(refusal))
            );
            assert_eq!(
                authority.compare_protected_history(time, horizon, q),
                Ok(result)
            );
        }
        let fresh: ManagedProtectedCatalogueReport = collect(7, PassTrial::Complete)?;
        check_pass_retention(
            &prior,
            &pass_epochs(&authority, &positions)?,
            PassTrial::Complete,
        );
        assert_eq!(
            fresh.compare_at(&authority, Instant::now(), horizon, q),
            Ok(result)
        );
        Ok(())
    }

    /// Compare every actual committed source, including a late dissenter, at one point.
    /// # Errors
    /// Propagate rejected setup or a missing worker result.
    /// # Panics
    /// Require complete custody, the original clock, a strict majority and each cutoff.
    pub(super) fn catalogue_series() -> Result<(), Failure> {
        use crate::{ProtectedHistoryComparison, ProtectedHistoryError};
        use ProtectedHistoryError::{Core, Policy};
        use SeriesTrial::{Aligned, Dissent};
        use time_core::{ConfiguredQuorum, FixtureConditionedError, FixtureOutcomeKind};
        use time_domain::{MonotonicDurationNs, MonotonicNs};

        static SLOTS: [WorkerSlot; 8] = [const { WorkerSlot::new() }; 8];
        static CLAIMS: [ProcessAdmission; 8] = [const { ProcessAdmission::new() }; 8];
        let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| Failure::Deadline)?;
        let minimum = |q: u8| -> Result<ConfiguredQuorum, Failure> {
            ConfiguredQuorum::new(q).map_err(|_| Failure::Control)
        };
        let (mut authority, positions): (SourcePolicyAuthority, [SourceConfigurationSnapshot; 4]) =
            comparison_population(horizon, minimum(1)?)?;
        let common: Arc<HistoryClock> = super::persistent_source::history_clock()?;
        let foreign: Arc<HistoryClock> = super::persistent_source::history_clock()?;
        let join = |job: usize,
                    position: usize,
                    clock: &Arc<HistoryClock>,
                    trial: SeriesTrial|
         -> Result<(Instant, Instant), Failure> {
            join_position(
                &authority,
                &positions[position],
                position,
                clock,
                trial,
                (&SLOTS[job], &CLAIMS[job]),
            )
        };
        let q: ConfiguredQuorum = minimum(3)?;
        let compare =
            |instant: Instant| -> Result<ProtectedHistoryComparison, ProtectedHistoryError> {
                authority.compare_protected_history(instant, horizon, q)
            };
        let (_, cutoff): (Instant, Instant) = join(0, 0, &common, Aligned)?;
        let (_, second): (Instant, Instant) = join(1, 1, &common, Aligned)?;
        let (third_close, third): (Instant, Instant) = join(2, 2, &common, Aligned)?;
        assert_eq!(
            compare(third_close),
            Err(Core(FixtureConditionedError::Anchor))
        );
        let (foreign_close, _): (Instant, Instant) = join(3, 3, &foreign, Aligned)?;
        assert_eq!(
            compare(foreign_close),
            Err(Core(FixtureConditionedError::Chart))
        );
        let (unanimous, _): (Instant, Instant) = join(4, 3, &common, Aligned)?;
        let full: ProtectedHistoryComparison = compare(unanimous).map_err(|_| Failure::Control)?;
        assert_eq!(full.maximum_depth(), 4);
        assert!(full.has_common_tick());
        let (close, fourth): (Instant, Instant) = join(5, 3, &common, Dissent)?;
        assert!(close < cutoff && cutoff < second && cutoff < third && cutoff < fourth);
        assert_eq!(
            compare(unanimous),
            Err(Core(FixtureConditionedError::Chronology))
        );
        let last: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = authority
            .history_slot(&positions[3])
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(compare(close), Err(Policy(SourcePolicyError::Contended)));
        drop(
            authority
                .history_slot(&positions[0])
                .map_err(Failure::SourcePolicy)?,
        );
        drop(last);
        check_dissent(&authority, close, cutoff, horizon)?;
        let (split, _): (Instant, Instant) = join(6, 2, &common, Dissent)?;
        let tied: ProtectedHistoryComparison = authority
            .compare_protected_history(split, horizon, minimum(1)?)
            .map_err(|_| Failure::Control)?;
        assert_eq!(tied.threshold().configured(), 1);
        assert_eq!(tied.threshold().required(), 3);
        assert_eq!(tied.maximum_depth(), 2);
        assert_eq!(tied.outer(), FixtureOutcomeKind::NoMajority);
        assert!(!tied.has_common_tick());

        // A newer configuration at just one source crosses Core's chart check
        // even when the original clock allocation and peer values agree.
        let changed: SourceConfigurationSnapshot = authority
            .replace_source_scale(&positions[3], crate::SourceScale::UnsmearedUtc)
            .map_err(Failure::SourcePolicy)?;
        assert_ne!(changed.generation(), positions[3].generation());
        let (mixed, _): (Instant, Instant) = join_position(
            &authority,
            &changed,
            3,
            &common,
            Dissent,
            (&SLOTS[7], &CLAIMS[7]),
        )?;
        assert_eq!(
            authority.compare_protected_history(mixed, horizon, q),
            Err(Core(FixtureConditionedError::Chart))
        );
        Ok(())
    }

    /// Require a fitted history, independent refusals and a fresh epoch on one source.
    /// # Errors
    /// Refuse missing ownership, missing history, or failed worker observation.
    /// # Panics
    /// Reject partial replacement or a renewed source time origin.
    pub(super) fn persistent_series() -> Result<(), Failure> {
        use crate::nts_ke_experiment::{SourceAttempt, SourceHistory};
        use SeriesTrial::{
            BeforeCommit, Equal, Expired, Foreign, Healthy, MiddleOutside, MiddleReversed, Partial,
            ReceiveExpired, Restrict, Resume, ReversedSpan, Stop, Unmapped, Withdraw,
        };
        use std::sync::MutexGuard;
        const CASES: [SeriesTrial; 15] = [
            Healthy,
            Unmapped,
            Partial,
            BeforeCommit,
            MiddleReversed,
            MiddleOutside,
            ReversedSpan,
            Withdraw,
            Foreign,
            Stop,
            Resume,
            Expired,
            ReceiveExpired,
            Equal,
            Restrict,
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        let start: Instant = Instant::now();
        let (_, source, mut authority): (Config, SourceHandle, SourcePolicyAuthority) =
            managed_attempt_config(
                start
                    .checked_sub(Duration::from_millis(20))
                    .ok_or(Failure::Deadline)?,
                Duration::from_millis(4),
                Duration::from_millis(8),
            )?;
        let installed: SourceConfigurationSnapshot = source
            .configuration_snapshot()
            .map_err(Failure::SourcePolicy)?
            .ok_or(Failure::Control)?;
        let original: SourceConfigurationSnapshot = authority
            .replace_source_scale(&installed, crate::SourceScale::UnsmearedUtc)
            .map_err(Failure::SourcePolicy)?;
        let upper: Instant = Instant::now();
        let mut previous: Option<ExpectedEpoch> = None;
        let mut chart_origin: Option<Instant> = None;
        for (index, trial) in CASES.into_iter().enumerate() {
            let config: Config = super::pair_loopback_config(&authority, &original)?;
            let mut owner: MutexGuard<'_, SourceHistory> = authority
                .history_slot(&original)
                .map_err(Failure::SourcePolicy)?;
            let mut attempt: SourceAttempt<'_> =
                owner.begin(&original).map_err(Failure::SourcePolicy)?;
            let (receipts, close): (Originals, Instant) = consume_series(
                trial,
                (&SLOTS[index], &CLAIMS[index]),
                &super::persistent_source::history_clock()?,
                config,
                source.clone(),
                &original,
                &mut attempt,
            )?;
            drop(attempt);
            let core: &time_core::FixtureConditionedSource =
                owner.committed().ok_or(Failure::Control)?;
            if matches!(trial, Healthy | Equal) {
                let origin: Instant = close
                    .checked_sub(Duration::from_nanos(
                        core.committed_timing()
                            .ok_or(Failure::Control)?
                            .0
                            .nanoseconds(),
                    ))
                    .ok_or(Failure::Deadline)?;
                assert!(
                    start <= origin
                        && origin <= upper
                        && chart_origin.is_none_or(|old: Instant| old == origin)
                );
                chart_origin = Some(origin);
                previous = Some(ExpectedEpoch {
                    originals: receipts,
                    case: if trial == Equal {
                        Case::NewestAdvertised
                    } else {
                        Case::Advertised
                    },
                    close,
                    invocation: u64::try_from(index + 1).map_err(|_| Failure::Control)?,
                });
            }
            check_epoch(
                previous.as_ref().ok_or(Failure::Control)?,
                chart_origin.ok_or(Failure::Control)?,
                core,
            )?;
            drop(owner);
            super::persistent_source::await_processing_floor(close)?;
        }
        Ok(())
    }
}

/// Check the Engine summary of two Core fits with one Q33 tick of radial
/// uncertainty. Splitting one radius into two half ticks preserves the outer
/// contact, but the inward bound no longer certifies the point of contact.
/// Two wide and two disjoint narrow intervals test tied peaks separately.
/// # Errors
/// Propagate invalid fixture construction, projection and comparison.
/// # Panics
/// Refuse any confusion between an outer witness and a guaranteed inner tick.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_distinguishes_rounded_contact() -> Result<(), Box<dyn std::error::Error>> {
    use crate::ProtectedAgreementKind::{Ambiguous, AvailabilityUnknown, NoCommonTick, Witnessed};
    use crate::{ProtectedAgreementKind, ProtectedHistoryComparison};
    use std::num::NonZeroU64;
    use time_core::{
        ConfiguredQuorum, DeclaredObservationContext, DeclaredOperator, ExactObservationRow,
        FixtureConditionedAgreement, FixtureConditionedSource, FixtureConditionedView,
        FixtureOutcomeKind, FixtureProjectionTerms, compare_conditioned,
    };
    use time_domain::{MonotonicDurationNs, MonotonicNs};

    const TICK: f64 = 1.0 / 8_589_934_592.0;
    let one: NonZeroU64 = NonZeroU64::MIN;
    let at: MonotonicNs = MonotonicNs::new(3_000_000_000);
    let horizon: MonotonicDurationNs = at.duration_since(MonotonicNs::new(2_000_000_000))?;
    let unit: FixtureProjectionTerms = FixtureProjectionTerms::new(TICK, 0.0, 0.0)?;
    let split: FixtureProjectionTerms = FixtureProjectionTerms::new(TICK / 2.0, TICK / 2.0, 0.0)?;
    let wide: FixtureProjectionTerms = FixtureProjectionTerms::new(TICK * 5.0, 0.0, 0.0)?;
    // Phase numerators in billionths of a tick. Two copies of [0, 10]
    // yield equal depth-three peaks on [1, 3] and [7, 9].
    let contact: [(i128, FixtureProjectionTerms); 2] = [(0, unit), (2_000_000_000, unit)];
    let rounded: [(i128, FixtureProjectionTerms); 2] = [(0, split), (2_000_000_000, unit)];
    let peaks: [(i128, FixtureProjectionTerms); 4] = [
        (5_000_000_000, wide),
        (5_000_000_000, wide),
        (2_000_000_000, unit),
        (8_000_000_000, unit),
    ];
    for (rows, minimum, expected) in [
        (&contact[..], 2_u8, Witnessed),
        (&rounded[..], 2_u8, NoCommonTick),
        (&peaks[..], 3_u8, Ambiguous),
    ] {
        let quorum: ConfiguredQuorum = ConfiguredQuorum::new(minimum)?;
        let mut sources: Vec<FixtureConditionedSource> = Vec::with_capacity(rows.len());
        for (position, &(phase, terms)) in rows.iter().enumerate() {
            let label: NonZeroU64 = NonZeroU64::try_from(u64::try_from(position)? + 1)?;
            let chart: DeclaredObservationContext =
                DeclaredObservationContext::new(label, one, one, one, one, one);
            let mut source: FixtureConditionedSource = FixtureConditionedSource::new(chart, 3)?;
            for index in 1_u64..=3 {
                let key: NonZeroU64 = NonZeroU64::new(index).ok_or("positive row")?;
                let sample: MonotonicNs = MonotonicNs::new(index * 1_000_000_000);
                let row: ExactObservationRow =
                    ExactObservationRow::new(chart, key, sample.nanoseconds(), false, phase, 1.0)?;
                source.append(
                    row,
                    1.0,
                    sample,
                    MonotonicNs::new(6_000_000_000),
                    sample,
                    terms,
                )?;
            }
            sources.push(source);
        }
        for grouped in [false, true] {
            let mut views: Vec<FixtureConditionedView<'_>> = Vec::with_capacity(rows.len());
            for (position, source) in sources.iter().enumerate() {
                let newest: &ExactObservationRow =
                    source.history().newest_row().ok_or("last anchor")?;
                let view: FixtureConditionedView<'_> =
                    source.project_latest(newest, at, horizon)?;
                views.push(if grouped {
                    let label: NonZeroU64 = NonZeroU64::try_from(u64::try_from(position)? + 11)?;
                    view.for_operator(DeclaredOperator::new(label))
                } else {
                    view
                });
            }
            let agreement: FixtureConditionedAgreement<'_, '_> =
                compare_conditioned(&views, at, quorum)?;
            let summary: ProtectedHistoryComparison =
                ProtectedHistoryComparison::from_agreement(&agreement);
            assert_eq!(summary.by_declared_operator(), grouped);
            assert_eq!(
                summary.outer(),
                if expected == Ambiguous {
                    FixtureOutcomeKind::UnsupportedAmbiguousFixture
                } else {
                    FixtureOutcomeKind::WitnessedFixture
                }
            );
            assert_eq!(summary.maximum_depth(), usize::from(minimum));
            assert_eq!(summary.has_common_tick(), expected == Witnessed);
            assert_eq!(
                ProtectedAgreementKind::from_comparison(&summary),
                if grouped {
                    expected
                } else {
                    AvailabilityUnknown
                }
            );
        }
    }
    Ok(())
}

/// Require both accepted populations and refuse a busy final position.
/// # Errors
/// Preserve unexpected acquisition, retirement and Core comparison refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_checks_catalogue_boundaries() -> Result<(), Failure> {
    history_worker::catalogue_boundaries()
}

/// Exercise an entire successor catalogue under the original acquisition owner.
/// # Errors
/// Preserve preparation, worker, decision and readback failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_repeats_catalogue_under_one_owner() -> Result<(), Failure> {
    history_worker::repeated_catalogue()
}

/// Count an absent operator again only after an independent complete acquisition.
/// # Errors
/// Preserve any unexpected packet, handoff, numerical or readback failure.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_reacquires_unmeasured_group() -> Result<(), Failure> {
    history_worker::reacquire_group()
}

/// Renew conditional support after each real replacement on the same worker.
/// # Errors
/// Preserve unexpected acquisition, ownership, comparison or readback errors.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_refreshes_working_support() -> Result<(), Failure> {
    history_worker::refresh_working_support()
}

/// Count declared operators through the actual complete catalogue and Core.
/// # Errors
/// Preserve unexpected setup, policy, worker or comparison refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_compares_declared_operators() -> Result<(), Failure> {
    history_worker::operator_pass()
}

/// Seal the original operator result before retiring the worker and observer.
/// # Errors
/// Preserve unexpected worker, policy and comparison failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_closes_operator_pass() -> Result<(), Failure> {
    history_worker::close_operator_pass()
}

/// Keep the first submission error and independent observer cleanup result.
/// # Errors
/// Preserve unexpected preparation and reporting failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_keeps_submission_and_close_failures() -> Result<(), Failure> {
    history_worker::refused_first_submission()
}

/// Compare the original working positions once, before disagreement.
/// # Errors
/// Preserve unexpected worker and projection failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_groups_live_positions_at_projection() -> Result<(), Failure> {
    history_worker::working_groups()
}

/// A missing peer stamp has no vote but keeps its original authority and cutoff.
/// # Errors
/// Preserve acquisition and timing failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_bounds_unmeasured_positions() -> Result<(), Failure> {
    history_worker::missing_groups()
}

/// A second refusal or lost invocation cannot establish a missing position.
/// # Errors
/// Preserve setup, history and worker failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_requires_positive_absence() -> Result<(), Failure> {
    history_worker::missing_refusals()
}

/// Preserve catalogue identity through rank, support and the actual estimate.
/// # Errors
/// Preserve failed worker setup and measurement premises.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_computes_live_estimate_in_catalogue_order() -> Result<(), Failure> {
    history_worker::opening_estimates()
}

/// Refuse missing quorum and any loss during the guarded comparison.
/// # Errors
/// Preserve failed acquisition and setup premises.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_refuses_late_group_losses() -> Result<(), Failure> {
    history_worker::frozen_groups()
}

/// Collect every configured association with one owner before comparing its fits.
/// # Errors
/// Preserve unexpected acquisition, retirement and Core comparison refusals.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_collects_catalogue_pass() -> Result<(), Failure> {
    history_worker::catalogue_pass()
}

/// Compare complete protected histories, including contention, expiry and disagreement.
/// # Errors
/// Preserve unexpected original worker or comparison failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_compares_catalogue_series() -> Result<(), Failure> {
    history_worker::catalogue_series()
}

/// Observe a genuine three-operation caller and refusal after the second commit.
/// # Errors
/// Preserve unexpected submission, retirement or Core readback failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_exposes_joined_series() -> Result<(), Failure> {
    history_worker::caller_series()
}

/// Publish a full original series or retain the prior catalogue epoch atomically.
/// # Errors
/// Propagate worker or actual source readback failure.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_publishes_persistent_series() -> Result<(), Failure> {
    history_worker::persistent_series()
}

/// Preserve three historical decisions across a separate closing observation.
/// # Errors
/// Propagate any unexpected worker, lifetime or resource failure.
/// # Panics
/// Fail if the guarded publication or retained work differs from the script.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_rechecks_receive_and_acceptance() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 9] = [const { WorkerSlot::new() }; 9];
    static ADMISSIONS: [ProcessAdmission; 9] = [const { ProcessAdmission::new() }; 9];
    history_worker::closing(history_worker::RECEIPT_AGE_ACTIONS, &SLOTS, &ADMISSIONS)
}

/// Preserve three historical decisions across a separate closing observation.
/// Require each original quality input, including zero signs, under live authority.
/// # Errors
/// Propagate any unexpected worker, lifetime or resource failure.
/// # Panics
/// Fail if the guarded publication or retained work differs from the script.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_rechecks_prepared_authority() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 28] = [const { WorkerSlot::new() }; 28];
    static ADMISSIONS: [ProcessAdmission; 28] = [const { ProcessAdmission::new() }; 28];
    history_worker::closing(
        history_worker::PREPARED_AUTHORITY_ACTIONS,
        &SLOTS,
        &ADMISSIONS,
    )?;
    history_worker::occupied()
}

/// Require a single guarded take of three distinct original commitments.
/// # Errors
/// Preserve unexpected worker, authority or receiving refusal.
/// # Panics
/// Reject changed chronology, custody, accounting or receiving effects.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_retains_originals() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 1] = [const { WorkerSlot::new() }; 1];
    static ADMISSIONS: [ProcessAdmission; 1] = [const { ProcessAdmission::new() }; 1];
    history_worker::exercise([history_worker::Case::Healthy], &SLOTS, &ADMISSIONS)
}

/// Publish three constant-phase originals with a distinct newest root geometry.
/// # Errors
/// Preserve the worker, authority or original numerical refusal.
/// # Panics
/// Fail if the newest authenticated inputs or actual publication change.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_projects_newest_root_terms() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 1] = [const { WorkerSlot::new() }; 1];
    static ADMISSIONS: [ProcessAdmission; 1] = [const { ProcessAdmission::new() }; 1];
    history_worker::exercise(
        [history_worker::Case::NewestAdvertised],
        &SLOTS,
        &ADMISSIONS,
    )
}

/// Distinguish the inclusive acceptance age from both receive age and job expiry.
/// # Errors
/// Propagate unexpected worker, policy, clock or receiving failures.
/// # Panics
/// Reject any change to the original transfer or conditional result.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_checks_oldest_at_terminal() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    history_worker::exercise(
        [
            history_worker::Case::AgeLimit,
            history_worker::Case::PastLimit,
        ],
        &SLOTS,
        &ADMISSIONS,
    )
}

/// Keep individually usable observations even when joint chronology fails.
/// # Errors
/// Propagate unexpected worker, policy, clock or receiving failures.
/// # Panics
/// Reject any change to the original transfer or conditional result.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_requires_complete_ordered_reads() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    history_worker::exercise(
        [
            history_worker::Case::BeforeCommit,
            history_worker::Case::MiddleReversal,
            history_worker::Case::JobCutoff,
        ],
        &SLOTS,
        &ADMISSIONS,
    )
}

/// Challenge the same healthy receipts without the observed power gate.
/// # Errors
/// Propagate unexpected worker, policy, clock or receiving failures.
/// # Panics
/// Reject any change to the original transfer or conditional result.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_requires_observed_power() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 1] = [const { WorkerSlot::new() }; 1];
    static ADMISSIONS: [ProcessAdmission; 1] = [const { ProcessAdmission::new() }; 1];
    history_worker::exercise([history_worker::Case::Unobserved], &SLOTS, &ADMISSIONS)
}

/// Admit only the middle calculation under the narrower original date window.
/// A broad declaration must publish all rows with distinct middle peer and root distances.
/// Equal dispersion cannot substitute for the original signed frequency interval.
/// # Errors
/// Propagate unexpected worker, policy, clock or receiving failures.
/// # Panics
/// Reject any change to the original transfer or conditional result.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_keeps_original_declaration() -> Result<(), Failure> {
    use history_worker::{Case, Closing};
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    static QUALITY_SLOTS: [WorkerSlot; 5] = [const { WorkerSlot::new() }; 5];
    static QUALITY_ADMISSIONS: [ProcessAdmission; 5] = [const { ProcessAdmission::new() }; 5];
    history_worker::exercise([Case::Narrow, Case::Advertised], &SLOTS, &ADMISSIONS)?;
    history_worker::closing(
        [
            Closing::MixedQuality,
            Closing::FirstQuality,
            Closing::LastQuality,
            Closing::SharedQuality,
            Closing::MissingQuality,
        ],
        &QUALITY_SLOTS,
        &QUALITY_ADMISSIONS,
    )
}

/// Retain the first NAK within a request and across the two continuations.
/// # Errors
/// Preserve unexpected worker, authority or receiving refusal.
/// # Panics
/// Reject changed chronology, custody, accounting or receiving effects.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_keeps_middle_nak() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    history_worker::exercise(
        [
            history_worker::Case::Nak,
            history_worker::Case::Repeated,
            history_worker::Case::Across,
        ],
        &SLOTS,
        &ADMISSIONS,
    )
}

/// Challenge a one-nanosecond regression beyond the first read.
/// # Errors
/// Preserve unexpected worker, authority or receiving refusal.
/// # Panics
/// Reject changed chronology, custody, accounting or receiving effects.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_retains_middle_read() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 1] = [const { WorkerSlot::new() }; 1];
    static ADMISSIONS: [ProcessAdmission; 1] = [const { ProcessAdmission::new() }; 1];
    history_worker::exercise([history_worker::Case::Reversed], &SLOTS, &ADMISSIONS)
}

/// Reissue identical evidence before the third decision under the original power gate.
/// # Errors
/// Preserve unexpected worker, authority or receiving refusal.
/// # Panics
/// Reject changed chronology, custody, accounting or receiving effects.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_rejects_reissued_mapping() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 1] = [const { WorkerSlot::new() }; 1];
    static ADMISSIONS: [ProcessAdmission; 1] = [const { ProcessAdmission::new() }; 1];
    history_worker::exercise([history_worker::Case::Withdrawn], &SLOTS, &ADMISSIONS)
}

/// Keep prior commitments across controlled failures and a terminal DENY.
/// # Errors
/// Preserve unexpected worker, authority or receiving refusal.
/// # Panics
/// Reject changed chronology, custody, accounting or receiving effects.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_retains_partial_results() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static ADMISSIONS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
    history_worker::exercise(
        [
            history_worker::Case::Establish,
            history_worker::Case::Expiry,
            history_worker::Case::Stale,
            history_worker::Case::Stop,
            history_worker::Case::Read,
            history_worker::Case::Denied,
        ],
        &SLOTS,
        &ADMISSIONS,
    )
}

/// Separate incomplete return, failed retirement and poisoned middle custody.
/// # Errors
/// Preserve unexpected worker, authority or receiving refusal.
/// # Panics
/// Reject changed chronology, custody, accounting or receiving effects.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_refuses_abnormal_retirement() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    history_worker::exercise(
        [
            history_worker::Case::Unwind,
            history_worker::Case::Retirement,
            history_worker::Case::Poison,
        ],
        &SLOTS,
        &ADMISSIONS,
    )
}

/// Exclude full and unstarted histories from pair output even with joinable outer spans.
/// # Errors
/// Preserve unexpected worker, authority or receiving refusal.
/// # Panics
/// Reject changed chronology, custody, accounting or receiving effects.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_never_projects_a_pair() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    history_worker::exercise(
        [
            history_worker::Case::Pair,
            history_worker::Case::EmptyPair,
            history_worker::Case::Outer,
        ],
        &SLOTS,
        &ADMISSIONS,
    )
}

/// Observe the actual Core write after original acquisition, including the
/// distinct middle/newest root terms and equal/expired age neighbors.
/// # Errors
/// Preserve unexpected worker or Core failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_commits_guarded_core_history() -> Result<(), Failure> {
    use history_worker::Case;
    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static ADMISSIONS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
    history_worker::core_exercise(
        [
            Case::Healthy,
            Case::Advertised,
            Case::NewestAdvertised,
            Case::AgeLimit,
            Case::PastLimit,
            Case::Narrow,
        ],
        &SLOTS,
        &ADMISSIONS,
    )
}

/// Preserve the actual retained numerical and timing rows across closing age,
/// order, job and mapping refusals, with independent inclusive-end neighbors.
/// # Errors
/// Preserve unexpected trial or Core failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_guarded_core_rechecks_receipt_ages() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 9] = [const { WorkerSlot::new() }; 9];
    static ADMISSIONS: [ProcessAdmission; 9] = [const { ProcessAdmission::new() }; 9];
    history_worker::core_closing(history_worker::RECEIPT_AGE_ACTIONS, &SLOTS, &ADMISSIONS)
}

/// Observe original authority and destination preservation before and after
/// Core preparation, including the distinct late Resume and occupied controls.
/// # Errors
/// Preserve unexpected trial or Core failures.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn history_worker_guarded_core_rechecks_authority() -> Result<(), Failure> {
    use history_worker::Closing;
    static SLOTS: [WorkerSlot; 28] = [const { WorkerSlot::new() }; 28];
    static ADMISSIONS: [ProcessAdmission; 28] = [const { ProcessAdmission::new() }; 28];
    static LATE_SLOTS: [WorkerSlot; 1] = [const { WorkerSlot::new() }; 1];
    static LATE_ADMISSIONS: [ProcessAdmission; 1] = [const { ProcessAdmission::new() }; 1];
    static QUALITY_SLOTS: [WorkerSlot; 5] = [const { WorkerSlot::new() }; 5];
    static QUALITY_ADMISSIONS: [ProcessAdmission; 5] = [const { ProcessAdmission::new() }; 5];
    history_worker::core_closing(
        history_worker::PREPARED_AUTHORITY_ACTIONS,
        &SLOTS,
        &ADMISSIONS,
    )?;
    history_worker::core_closing([Closing::LateResume], &LATE_SLOTS, &LATE_ADMISSIONS)?;
    history_worker::core_closing(
        [
            Closing::MixedQuality,
            Closing::FirstQuality,
            Closing::LastQuality,
            Closing::SharedQuality,
            Closing::MissingQuality,
        ],
        &QUALITY_SLOTS,
        &QUALITY_ADMISSIONS,
    )?;
    history_worker::core_occupied()
}
