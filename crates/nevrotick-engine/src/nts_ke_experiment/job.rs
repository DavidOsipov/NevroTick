// SPDX-License-Identifier: GPL-2.0-only
//! Permanent custody for synchronous laboratory worker submission and collection.
//!
//! Only static slots are constructed. Observers borrow them and own no thread or
//! completion resource. Explicit collection joins outside every gate; it promises
//! neither finite join latency nor a Windows service-stop arrangement.

use std::any::Any;
use std::borrow::Borrow;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::sync::{Mutex, OnceLock, TryLockError};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use super::association::AssociationOwner;
use super::datagram::{
    BoundFirstHistory, JoinedDatagramWork, ManagedProtectedHistory, ProtectedCompletion,
    ProtectedDatagramWork,
};
use super::process::{ProcessAdmission, ProcessClaim, ProviderScope};
use super::recovery::BoundProtectedReceiver;
use super::{Config, Control, Failed, Failure, InvocationCompletion, IoPhase, StopHandle};
use crate::SourceConfigurationSnapshot;
use crate::source_policy::observations::InstantRead;

#[cfg(test)]
#[path = "job_tests.rs"]
mod tests;

/// Requested stack size only; OS rounding and actual native usage remain unqualified.
const STACK_BYTES: usize = 2 * 1024 * 1024;

/// Adapt the real native constructor with a late-bound claim/scope lifetime.
/// The returned scope owns this actual claim and retains its original admission lifetime.
#[cfg(windows)]
/// # Errors
/// Preserve local Native admission refusal before any shutdown handle is constructed.
fn native_provider(claim: ProcessClaim<'_>) -> Result<ProviderScope<'_>, Failure> {
    ProviderScope::new(claim)
}

/// One owning historical completion or closed failure; no secret/native owner survives.
pub(super) type Operation = Result<InvocationCompletion, Failed>;

/// Checked original input and Control, owned before any thread submission.
pub(super) struct PreparedInvocation {
    /// Actual immutable checked input, consumed by the one whole-call owner.
    config: Config,
    /// Original checked deadlines and stop scope, never renewed by startup.
    control: Control,
}

impl PreparedInvocation {
    /// Test the ordinary preparation route without an owner cutoff.
    /// # Errors
    /// Preserve the original checked preparation refusal.
    #[cfg(test)]
    pub(super) fn prepare(config: Config) -> Result<(Self, StopHandle), Failed> {
        let prepared: Self = Self::prepare_with_cutoff(config, None)?;
        let stop: StopHandle = prepared.stop_handle();
        Ok((prepared, stop))
    }

    /// Capture the original origin and Stop scope with the earlier owner cutoff.
    /// # Errors
    /// Refuse an elapsed cutoff, deadline arithmetic or current authority before submission.
    pub(super) fn prepare_with_cutoff(
        config: Config,
        owner_cutoff: Option<Instant>,
    ) -> Result<Self, Failed> {
        let start: Instant = Instant::now();
        #[cfg(test)]
        let start: Instant = config.fixture_origin.unwrap_or(start);
        let control: Control = match owner_cutoff {
            Some(cutoff) => Control::clamped(start, cutoff),
            None => Control::new(start),
        }
        .map_err(Failed::from)?;
        let prepared: Self = Self { config, control };
        prepared.check_startup()?;
        Ok(prepared)
    }

    /// Check the original source and deadline immediately before a startup edge.
    /// # Errors
    /// Preserve configuration, Stop and elapsed handshake refusals.
    fn check_startup(&self) -> Result<(), Failed> {
        let guard: super::ConfigurationGuard<'_> = self
            .config
            .guard(&self.control, None)
            .map_err(Failed::from)?;
        guard
            .remaining(IoPhase::Handshake, Instant::now())
            .map(|_| ())
            .map_err(Failed::from)
    }

    /// Retain the Stop endpoint of this exact prepared invocation.
    fn stop_handle(&self) -> StopHandle {
        StopHandle {
            scope: Arc::clone(&self.control.stop_scope),
        }
    }

    /// Attach a pre-acquisition chart only to this dormant managed protected input.
    /// # Errors
    /// Refuse a different mode, second binding, foreign chart or premature start.
    #[cfg(any(windows, test))]
    pub(super) fn bind_pair_chart(
        mut self,
        member: super::managed_preview::PairPreparation<'_>,
    ) -> Result<Self, Failure> {
        if !matches!(&self.config.mode, super::ExchangeMode::ManagedProtected(_))
            || self.control.pair_chart.is_some()
        {
            return Err(Failure::Control);
        }
        let chart: &Arc<super::ProtectedPairChart> = member.chart_at(self.control.origin)?;
        self.control.pair_chart = Some(Arc::clone(chart));
        Ok(self)
    }

    /// Move the original optional lease directly to this job's collector.
    /// Other modes drop it. Neither the transport nor its Control owns the lease.
    pub(super) fn managed_receiving(
        &self,
        mapping: Option<super::receiving::HistoryMappingLease>,
    ) -> Option<super::receiving::ManagedReceivingContext> {
        let super::ExchangeMode::ManagedProtected(source) = &self.config.mode else {
            return None;
        };
        Some(super::receiving::ManagedReceivingContext::from_prepared(
            source.definition(),
            &self.control,
            mapping,
        ))
    }

    /// Retain a genuinely checked expired Control for the actual startup refusal probe.
    /// This test seam grants no caller-selected clock to normal preparation.
    #[cfg(test)]
    pub(super) fn checked_fixture(config: Config, control: Control) -> Self {
        Self { config, control }
    }

    /// Observe original checked timestamps without transferring Control authority.
    #[cfg(test)]
    pub(super) fn original_times(&self) -> (Instant, Instant, Instant) {
        (
            self.control.origin,
            self.control.handshake_deadline,
            self.control.expiry,
        )
    }
}

/// Once-written facts remain private until actual join; retirement is a separate fact.
struct Facts {
    /// Permanently set before retirement; only the actual joined collector moves its payload.
    operation: OnceLock<Mutex<Option<Operation>>>,
    /// Genuine first committed history, written before the worker enters its successor.
    first_receipt: OnceLock<Mutex<Option<Arc<ManagedProtectedHistory>>>>,
    /// Independent nonterminal commit, sealed before the final adapter can run.
    middle_receipt: OnceLock<Mutex<Option<Arc<ManagedProtectedHistory>>>>,
    /// Exact work for the selected bounded operation, read only after actual join.
    datagram_work: OnceLock<Arc<ProtectedDatagramWork>>,
    /// True after retiring the prepared input and any acquired provider custody.
    /// Actual thread exit still requires join.
    retired: AtomicBool,
}

impl Facts {
    /// Reserve the sole typed result location without submitting work.
    const fn new() -> Self {
        Self {
            operation: OnceLock::new(),
            first_receipt: OnceLock::new(),
            middle_receipt: OnceLock::new(),
            datagram_work: OnceLock::new(),
            retired: AtomicBool::new(false),
        }
    }

    /// Store the original closed result once, preserving every secondary cause.
    /// # Errors
    /// Duplicate recording refuses without overwriting or reopening the first fact,
    /// including after the joined collector has moved its payload. The worker never
    /// locks the inner cell.
    fn record(&self, operation: Operation) -> Result<(), Failure> {
        self.operation
            .set(Mutex::new(Some(operation)))
            .map_err(|_| Failure::Control)
    }
}

/// Write-only checkpoint owned by the actual submitted worker.
pub(super) struct FirstReceiptWriter<'worker> {
    /// The same permanent slot's private result storage.
    facts: &'worker Facts,
    /// Exact worker Control identity, captured before moving that instance.
    control_identity: Arc<()>,
}

/// A second checkpoint can only follow this worker's own sealed first receipt.
#[must_use = "consume the middle checkpoint or stop the series"]
pub(super) struct MiddleReceiptWriter<'worker> {
    /// The same permanent slot. No lock is held across transport.
    facts: &'worker Facts,
    /// The exact first allocation already stored for abnormal retirement.
    first: Arc<ManagedProtectedHistory>,
}

impl MiddleReceiptWriter<'_> {
    /// Commit against the original predecessor and seal the new history before
    /// the caller can start the third exchange. No history copy grants credit.
    /// # Errors
    /// Preserve ledger or binding refusal and never replace an earlier checkpoint.
    pub(super) fn commit(
        self,
        completion: ProtectedCompletion<'_>,
        association: &mut AssociationOwner<'_>,
        receiving: &BoundProtectedReceiver<'_, '_, '_, '_>,
        clock: InstantRead,
    ) -> Result<(), Failure> {
        let middle: Arc<ManagedProtectedHistory> =
            completion.commit_history_middle(association, receiving, &self.first, clock)?;
        self.facts
            .middle_receipt
            .set(Mutex::new(Some(middle)))
            .map_err(|_| Failure::Control)
    }
}

impl<'worker> FirstReceiptWriter<'worker> {
    /// Check attachment against the actual Control submitted to this worker.
    pub(super) fn owns(&self, control: &Control) -> bool {
        Arc::ptr_eq(&self.control_identity, &control.first_receipt_identity)
    }

    /// Store original committed first history once, without exposing it to observers.
    /// # Errors
    /// Refuse a foreign or duplicate checkpoint without replacing the original.
    pub(super) fn record(
        self,
        bound: BoundFirstHistory,
    ) -> Result<Option<MiddleReceiptWriter<'worker>>, Failure> {
        let history: Arc<ManagedProtectedHistory> =
            bound.into_worker_history(&self.control_identity)?;
        let next: Option<MiddleReceiptWriter<'_>> = self
            .facts
            .datagram_work
            .get()
            .filter(|work| work.is_history())
            .map(|_| MiddleReceiptWriter {
                facts: self.facts,
                first: Arc::clone(&history),
            });
        self.facts
            .first_receipt
            .set(Mutex::new(Some(history)))
            .map_err(|_| Failure::Control)?;
        Ok(next)
    }
}

/// Recover original facts only after physical join. Preserve poison independently.
fn take_recorded<T>(recorded: &OnceLock<Mutex<Option<T>>>) -> (Option<T>, bool) {
    match recorded.get() {
        Some(cell) => match cell.lock() {
            Ok(mut value) => (value.take(), false),
            Err(poisoned) => (poisoned.into_inner().take(), true),
        },
        None => (None, false),
    }
}

/// Closed submission failure; no variant acknowledges a completed operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SubmitError {
    /// Another owner holds the gate or a pending reservation; no job is queued.
    Busy,
    /// This permanent slot has already attempted submission.
    Used,
    /// The slot gate cannot establish current custody.
    Control,
    /// Builder refused before executing the closure; retain only its typed kind.
    Spawn(io::ErrorKind),
}

/// Explicit synchronous collector refusal, distinct from operation/submission failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CollectError {
    /// A submission or another collector currently holds custody.
    Busy,
    /// No actual submitted handle is available to join or result to take.
    NotReady,
    /// The worker cannot collect its own thread.
    SelfJoin,
    /// An entered Tokio context cannot become the blocking synchronous collector.
    EnteredRuntime,
    /// The slot gate is unavailable.
    Control,
}

/// Actual joined termination, independently interpreted from historical operation facts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Termination {
    /// The shared whole-call owner returned after confirmed ordinary retirement.
    Returned,
    /// Join observed unwinding; no normal completion or cleanup is asserted.
    Panicked,
    /// The whole-call owner refused its internal once-recorded result contract.
    Contract(Failure),
}

/// Only actual joined return exposes operation facts and its separate retirement marker.
pub(super) struct JoinedOutcome {
    /// Historical result, if genuinely recorded before termination/retirement.
    pub(super) operation: Option<Operation>,
    /// First receipt available even when the operation unwound before recording.
    first_receipt: Option<Arc<ManagedProtectedHistory>>,
    /// Genuine middle commit, also retained across failed or abnormal retirement.
    middle_receipt: Option<Arc<ManagedProtectedHistory>>,
    /// The actual adapter's now-retired observations, including an admitted NAK.
    datagram_work: Option<Arc<ProtectedDatagramWork>>,
    /// Actual joined termination, never inferred from a timer or stop acknowledgement.
    pub(super) termination: Termination,
    /// Ordinary retirement actually crossed; false remains unconfirmed.
    pub(super) retired: bool,
}

impl JoinedOutcome {
    /// Observe already-retired adapter accounting without consuming joined custody.
    /// Absence remains absence. This observer neither runs nor refunds work.
    pub(super) fn datagram_work_snapshot(&self) -> Option<(usize, usize, usize)> {
        self.datagram_work
            .as_deref()
            .map(ProtectedDatagramWork::snapshot)
    }

    /// Read genuine historical first receipt after actual join.
    pub(super) fn first_receipt(&self) -> Option<&Arc<ManagedProtectedHistory>> {
        self.first_receipt.as_ref()
    }

    /// Read a genuine middle commit even after an abnormal join.
    pub(super) fn middle_receipt(&self) -> Option<&Arc<ManagedProtectedHistory>> {
        self.middle_receipt.as_ref()
    }

    /// Observe the first admitted NAK after an actual join.
    pub(super) fn first_nak_at(&self) -> Option<Instant> {
        self.datagram_work
            .as_deref()
            .and_then(ProtectedDatagramWork::first_nak_at)
    }
}

/// Joined and normally retired facts. A later leg can still have refused.
pub(super) struct NormalOperation {
    /// Actual typed terminal operation result under the original invocation.
    pub(super) operation: Operation,
    /// Genuine earlier success, if the worker selected a protected successor.
    pub(super) first_receipt: Option<Arc<ManagedProtectedHistory>>,
    /// Present only after the second nonterminal guarded commit.
    pub(super) middle_receipt: Option<Arc<ManagedProtectedHistory>>,
    /// Original definition and final work for a selected managed datagram invocation.
    pub(super) datagram_work: Option<JoinedDatagramWork>,
}

/// Consume-once receiving custody minted only by the actual slot's joined take.
/// Raw diagnostic facts cannot construct or mutate this receiving token.
pub(super) struct ReceivingOutcome {
    /// Unmodified result moved directly from the slot's final custody phase.
    joined: JoinedOutcome,
}

impl ReceivingOutcome {
    /// Borrow the genuine joined facts before the consume-once receiving transfer.
    /// This test observer cannot construct custody, alter history or admit retirement.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) const fn original_joined(&self) -> &JoinedOutcome {
        &self.joined
    }

    /// Observe the first original commit without moving its receiving custody.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn first_committed_at(&self) -> Option<Instant> {
        self.joined
            .first_receipt()
            .map(|receipt: &Arc<ManagedProtectedHistory>| receipt.history().committed_at())
    }

    /// Consume actual collected custody only after all normal-retirement facts agree.
    /// # Errors
    /// Preserve the complete abnormal outcome, including any original history.
    pub(super) fn into_normal(self) -> Result<NormalOperation, JoinedOutcome> {
        match self.joined {
            JoinedOutcome {
                operation: Some(operation),
                first_receipt,
                middle_receipt,
                datagram_work,
                termination: Termination::Returned,
                retired: true,
            } => Ok(NormalOperation {
                operation,
                first_receipt,
                middle_receipt,
                datagram_work: datagram_work.as_deref().map(ProtectedDatagramWork::joined),
            }),
            abnormal => Err(abnormal),
        }
    }
}

/// Secret-free observation; a finished hint alone conveys no joined result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the retained observer awaits the native controller; portable controls exercise it"
    )
)]
pub(super) enum Observation {
    /// Observation deadline passed; slot and capacity are untouched.
    TimedOut,
    /// The slot gate is held; its state is deliberately unknown to this observer.
    Busy,
    /// The actual gate cannot establish an observation.
    Control,
    /// No submission has been attempted.
    Unused,
    /// One worker is physically outstanding; the bool is only an `is_finished` hint.
    Running(bool),
    /// The designated collector retains the actual handle outside all gates.
    Joining,
    /// Actual join completed, but result facts remain withheld until take.
    Joined,
    /// The result was already consumed; submission remains permanently closed.
    Taken,
    /// Submission failed without a job or physical-completion fact.
    NotSubmitted(SubmitError),
}

/// The managed worker initializes this owner only after its guarded process claim.
type ManagedProvider = Arc<OnceLock<ProviderScope<'static>>>;

/// Slot phase; handles exist only here or in the explicit collector.
enum Phase {
    /// No submission has been attempted.
    Unused,
    /// Exclusive reservation, including the subsequent Builder transaction.
    Submitting,
    /// The one actual handle remains in permanent custody.
    Running(JoinHandle<Result<(), Failure>>),
    /// The designated collector owns that handle on its synchronous call stack.
    Joining,
    /// Actual join returned; one owned history or closed failure may be consumed.
    Joined(JoinedOutcome),
    /// Final facts were consumed. Only ordinary retirement permits managed reissue.
    Taken {
        /// True only after normal joined retirement and an exact result take.
        retired: bool,
    },
    /// Terminal pre-submission refusal; no completion is invented.
    NotSubmitted(
        #[cfg_attr(
            not(test),
            expect(
                dead_code,
                reason = "the stored refusal awaits the native observation controller; portable controls read it"
            )
        )]
        SubmitError,
    ),
}

/// Slot gate protects phase, managed provider lifetime and one sealed unwind payload.
struct Custody {
    /// Actual job phase, including original handle custody.
    phase: Phase,
    /// The actual generation's once-written facts.
    facts: Option<Arc<Facts>>,
    /// Permanent identity of the managed owner. Does not prolong provider custody.
    managed_owner: Option<Weak<OnceLock<ProviderScope<'static>>>>,
    /// Retained in static custody during the join, even if the OS wait unwinds.
    managed_provider: Option<ManagedProvider>,
    /// At most one opaque unwind payload; normal collection never runs its destructor.
    /// Permanent static custody bounds count, not bytes, privacy or zeroization.
    sealed_panic: Option<Box<dyn Any + Send + 'static>>,
}

impl Custody {
    /// Check a submitted generation or admit the legacy one-shot collector.
    fn owns(&self, expected: Option<&Arc<Facts>>) -> bool {
        match expected {
            Some(expected) => self
                .facts
                .as_ref()
                .is_some_and(|facts: &Arc<Facts>| Arc::ptr_eq(facts, expected)),
            None => self.managed_owner.is_none(),
        }
    }
}

/// One static slot; observers never acquire its handle, provider or joined result.
pub(super) struct WorkerSlot {
    /// Separate from Control scope/phase gates, never held for join/provider work.
    custody: Mutex<Custody>,
}

/// The sole provider owner across serial jobs on this slot.
pub(super) struct ManagedWorker {
    /// The original static admission and collection slot.
    slot: &'static WorkerSlot,
    /// One scope initialized under the original process claim.
    provider: ManagedProvider,
}

impl ManagedWorker {
    /// Hold one initially empty owner before guarded worker initialization.
    pub(super) fn new(slot: &'static WorkerSlot) -> Self {
        Self {
            slot,
            provider: Arc::new(OnceLock::new()),
        }
    }

    /// Reserve the original prepared input with this same managed provider owner.
    /// # Errors
    /// Refuse a live or uncollected job, abnormal retirement, or a foreign owner.
    pub(super) fn try_reserve(
        &self,
        prepared: PreparedInvocation,
    ) -> Result<SubmissionReservation, SubmitError> {
        self.slot.reserve(prepared, Some(&self.provider))
    }
}

/// Closed Linux test requests; no caller-selected size enters ordinary submission.
#[cfg(all(test, target_os = "linux", target_env = "gnu", target_arch = "x86_64"))]
#[derive(Clone, Copy)]
pub(super) enum StackRequest {
    /// Preserve the shared production request and its actual healthy worker.
    Selected,
    /// Exercise Builder refusal with one fixed aligned request outside user address space.
    InvalidAligned,
}

/// Fixed managed selection. Each further request needs the preceding ordinary
/// commit. A selection never increases the original driver's work allowance.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum ProtectedRequests {
    /// The existing plan ends at the first successor.
    Successor,
    /// The distinct history invocation can earn one more successor.
    History,
}

/// Test-only controls. Callbacks execute outside slot and authority gates.
/// Pure submission-fault selection remains inside the custody transaction.
#[cfg_attr(not(test), derive(Clone, Copy))]
pub(super) struct Hooks {
    /// Trusted pre-Builder refusal; it is not an OS exhaustion observation.
    #[cfg(test)]
    pub(super) spawn_refusal: Option<io::ErrorKind>,
    /// Select only the capability-checked Linux Builder fault, without bypassing spawn.
    #[cfg(all(test, target_os = "linux", target_env = "gnu", target_arch = "x86_64"))]
    pub(super) stack_request: StackRequest,
    /// Hold actual startup before its mandatory fresh guard and permanent claim.
    #[cfg(test)]
    pub(super) before_start: Option<Box<dyn FnOnce() + Send>>,
    /// Hold or fault after actual operation or factory-refusal recording, before retirement.
    #[cfg(test)]
    pub(super) before_retire: Option<Box<dyn FnOnce() + Send>>,
    /// Observe release of job-held provider custody before destroying Config.
    #[cfg(test)]
    pub(super) after_provider: Option<Box<dyn FnOnce() + Send>>,
}

impl Hooks {
    /// Normal execution injects no callbacks, alternate provider or spawn failure.
    pub(super) const fn none() -> Self {
        Self {
            #[cfg(test)]
            spawn_refusal: None,
            #[cfg(all(test, target_os = "linux", target_env = "gnu", target_arch = "x86_64"))]
            stack_request: StackRequest::Selected,
            #[cfg(test)]
            before_start: None,
            #[cfg(test)]
            before_retire: None,
            #[cfg(test)]
            after_provider: None,
        }
    }
}

impl WorkerSlot {
    /// Construct only a permanent static slot with one unused result/handle location.
    pub(super) const fn new() -> Self {
        Self {
            custody: Mutex::new(Custody {
                phase: Phase::Unused,
                facts: None,
                managed_owner: None,
                managed_provider: None,
                sealed_panic: None,
            }),
        }
    }

    /// Own the original input and the sole submission position before any registration.
    ///
    /// # Errors
    /// Refuse contention, prior use or unavailable custody without spawning a worker.
    pub(super) fn try_reserve(
        &'static self,
        prepared: PreparedInvocation,
    ) -> Result<SubmissionReservation, SubmitError> {
        self.reserve(prepared, None)
    }

    /// Reserve an unused slot or a normally joined and taken managed generation.
    /// # Errors
    /// Refuse contention, prior use by another owner, or unavailable custody.
    fn reserve(
        &'static self,
        prepared: PreparedInvocation,
        owner: Option<&ManagedProvider>,
    ) -> Result<SubmissionReservation, SubmitError> {
        let mut custody: std::sync::MutexGuard<'_, Custody> = match self.custody.try_lock() {
            Ok(custody) => custody,
            Err(TryLockError::WouldBlock) => return Err(SubmitError::Busy),
            Err(TryLockError::Poisoned(_)) => return Err(SubmitError::Control),
        };
        let reissue: bool = match custody.phase {
            Phase::Unused => false,
            Phase::Taken { retired: true }
                if owner.zip(custody.managed_owner.as_ref()).is_some_and(
                    |(requested, original)| std::ptr::eq(Arc::as_ptr(requested), original.as_ptr()),
                ) =>
            {
                true
            }
            Phase::Submitting => return Err(SubmitError::Busy),
            Phase::Running(_)
            | Phase::Joining
            | Phase::Joined(_)
            | Phase::Taken { .. }
            | Phase::NotSubmitted(_) => return Err(SubmitError::Used),
        };
        custody.phase = Phase::Submitting;
        Ok(SubmissionReservation {
            slot: self,
            prepared: Some(prepared),
            owner: owner.cloned(),
            reissue,
        })
    }

    /// Reserve and submit an actual component worker through the same slot as production.
    ///
    /// # Errors
    /// Preserve the real reservation and spawn refusals.
    #[cfg(test)]
    fn submit_with<F>(
        &'static self,
        prepared: PreparedInvocation,
        admission: &'static ProcessAdmission,
        make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
        execute: F,
        hooks: Hooks,
    ) -> Result<(), SubmitError>
    where
        F: for<'a> FnOnce(&'a Config, &'a ProviderScope<'a>, Control) -> Operation + Send + 'static,
    {
        self.try_reserve(prepared)?
            .start_with(admission, make_provider, execute, hooks)
    }

    /// Forward sibling component controls through the one private submission kernel.
    /// Production callers cannot select a provider, operation or lifecycle hooks.
    /// # Errors
    /// Preserve every actual kernel refusal without changing custody or work.
    #[cfg(test)]
    pub(super) fn submit_fixture<F>(
        &'static self,
        prepared: PreparedInvocation,
        admission: &'static ProcessAdmission,
        make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
        execute: F,
        hooks: Hooks,
    ) -> Result<(), SubmitError>
    where
        F: for<'a> FnOnce(&'a Config, &'a ProviderScope<'a>, Control) -> Operation + Send + 'static,
    {
        self.submit_with(prepared, admission, make_provider, execute, hooks)
    }

    /// Run the selected fixture with write-only access to this exact worker checkpoint.
    /// # Errors
    /// Preserve the same reservation and spawn refusals as the ordinary kernel.
    #[cfg(test)]
    pub(super) fn submit_successor_fixture<F>(
        &'static self,
        prepared: PreparedInvocation,
        admission: &'static ProcessAdmission,
        make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
        execute: F,
        hooks: Hooks,
    ) -> Result<(), SubmitError>
    where
        F: for<'a> FnOnce(
                &'a Config,
                &'a ProviderScope<'a>,
                Control,
                FirstReceiptWriter<'a>,
            ) -> Operation
            + Send
            + 'static,
    {
        self.try_reserve(prepared)?
            .start_worker(
                move |prepared, facts, hooks| {
                    run_prepared_with(
                        prepared,
                        admission,
                        make_provider,
                        move |config, provider, control| {
                            let writer: FirstReceiptWriter<'_> = FirstReceiptWriter {
                                facts,
                                control_identity: Arc::clone(&control.first_receipt_identity),
                            };
                            execute(config, provider, control, writer)
                        },
                        facts,
                        hooks,
                    )
                },
                None,
                hooks,
            )
            .map(drop)
    }

    /// Borrow ordinary observation without transferring any thread/result custody.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the retained observer awaits the native controller; portable controls exercise it"
        )
    )]
    pub(super) fn observer(&'static self) -> Observer {
        Observer { slot: self }
    }

    /// Join only on the designated synchronous collector, outside every gate.
    /// This explicit operation may wait for native/thread-local destruction indefinitely.
    /// # Errors
    /// Refuse self-join, no actual handle, competing collection or unavailable custody.
    pub(super) fn collect(&self) -> Result<(), CollectError> {
        self.collect_expected(None)
    }

    /// Join only the specified generation, or an eligible legacy one-shot job.
    /// # Errors
    /// Refuse a mismatched generation before moving any native custody.
    fn collect_expected(&self, expected: Option<&Arc<Facts>>) -> Result<(), CollectError> {
        if tokio::runtime::Handle::try_current().is_ok() {
            return Err(CollectError::EnteredRuntime);
        }
        let (handle, facts): (JoinHandle<Result<(), Failure>>, Arc<Facts>) = {
            let mut custody = match self.custody.try_lock() {
                Ok(custody) => custody,
                Err(TryLockError::WouldBlock) => return Err(CollectError::Busy),
                Err(TryLockError::Poisoned(_)) => return Err(CollectError::Control),
            };
            if !custody.owns(expected) {
                return Err(CollectError::NotReady);
            }
            // Keep the possibly panicking std current-thread lookup before handle transfer.
            if matches!(
                &custody.phase,
                Phase::Running(handle) if handle.thread().id() == thread::current().id()
            ) {
                return Err(CollectError::SelfJoin);
            }
            let facts: Option<Arc<Facts>> = custody.facts.clone();
            match std::mem::replace(&mut custody.phase, Phase::Joining) {
                Phase::Running(handle) => {
                    let Some(facts) = facts else {
                        custody.phase = Phase::Running(handle);
                        return Err(CollectError::Control);
                    };
                    (handle, facts)
                }
                phase @ (Phase::Submitting | Phase::Joining) => {
                    custody.phase = phase;
                    return Err(CollectError::Busy);
                }
                phase @ Phase::Joined(_) if expected.is_some() => {
                    custody.phase = phase;
                    return Ok(());
                }
                phase @ (Phase::Unused
                | Phase::Joined(_)
                | Phase::Taken { .. }
                | Phase::NotSubmitted(_)) => {
                    custody.phase = phase;
                    return Err(CollectError::NotReady);
                }
            }
        };
        let joined: thread::Result<Result<(), Failure>> = handle.join();
        // Only an actual join can release the provider. Never run CNG shutdown
        // under the slot gate or publish Joined before it returns.
        let managed_provider: Option<ManagedProvider> = self
            .custody
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .managed_provider
            .take();
        drop(managed_provider);
        // No worker locks this cell, and no lock spans the actual join or teardown.
        // Recover poison solely to preserve the original owned operation; never heal it.
        let (operation, facts_poisoned): (Option<Operation>, bool) =
            take_recorded(&facts.operation);
        let (first_receipt, first_receipt_poisoned): (Option<Arc<ManagedProtectedHistory>>, bool) =
            take_recorded(&facts.first_receipt);
        let (middle_receipt, middle_receipt_poisoned): (
            Option<Arc<ManagedProtectedHistory>>,
            bool,
        ) = take_recorded(&facts.middle_receipt);
        let facts_poisoned: bool =
            facts_poisoned || first_receipt_poisoned || middle_receipt_poisoned;
        let datagram_work: Option<Arc<ProtectedDatagramWork>> = facts.datagram_work.get().cloned();
        let retired: bool = facts.retired.load(Ordering::Acquire);
        // No other operation mutates Joining, and observers never hold this gate.
        // Even an unavailable gate must retain, rather than destroy, an unwind payload.
        // Poison is not repaired into a normal-return claim.
        let (mut custody, custody_poisoned) = match self.custody.lock() {
            Ok(custody) => (custody, false),
            Err(poisoned) => (poisoned.into_inner(), true),
        };
        let termination = match joined {
            Ok(Ok(()))
                if operation.is_some() && retired && !facts_poisoned && !custody_poisoned =>
            {
                Termination::Returned
            }
            Ok(Ok(())) => Termination::Contract(Failure::Control),
            Ok(Err(failure)) => Termination::Contract(failure),
            Err(payload) => {
                custody.sealed_panic = Some(payload);
                Termination::Panicked
            }
        };
        custody.phase = Phase::Joined(JoinedOutcome {
            operation,
            first_receipt,
            middle_receipt,
            datagram_work,
            termination,
            retired,
        });
        Ok(())
    }

    /// Consume final typed facts once after actual join, retaining any sealed payload.
    /// # Errors
    /// Refuse a premature/duplicate take, contention or unavailable custody.
    fn take_result(&self) -> Result<JoinedOutcome, CollectError> {
        self.take_expected(None)
    }

    /// Transfer only the actual joined facts of the checked generation.
    /// # Errors
    /// Refuse a mismatched generation with the joined result still owned by its slot.
    fn take_expected(&self, expected: Option<&Arc<Facts>>) -> Result<JoinedOutcome, CollectError> {
        let mut custody = match self.custody.try_lock() {
            Ok(custody) => custody,
            Err(TryLockError::WouldBlock) => return Err(CollectError::Busy),
            Err(TryLockError::Poisoned(_)) => return Err(CollectError::Control),
        };
        if !custody.owns(expected) {
            return Err(CollectError::NotReady);
        }
        match std::mem::replace(&mut custody.phase, Phase::Taken { retired: false }) {
            Phase::Joined(outcome) => {
                custody.phase = Phase::Taken {
                    retired: outcome.termination == Termination::Returned && outcome.retired,
                };
                Ok(outcome)
            }
            phase @ (Phase::Unused
            | Phase::Submitting
            | Phase::Running(_)
            | Phase::Joining
            | Phase::Taken { .. }
            | Phase::NotSubmitted(_)) => {
                custody.phase = phase;
                Err(CollectError::NotReady)
            }
        }
    }

    /// Forward sibling diagnostic controls through the one private joined-result take.
    /// Production receiving must obtain the sealed token from `take_for_receiving`.
    /// # Errors
    /// Preserve each actual premature/duplicate take and custody refusal.
    #[cfg(test)]
    pub(super) fn take_fixture_result(&self) -> Result<JoinedOutcome, CollectError> {
        self.take_result()
    }

    /// Transfer the actual once-taken result into sealed receiving custody.
    /// # Errors
    /// Preserve every premature/duplicate take and actual custody refusal.
    pub(super) fn take_for_receiving(&self) -> Result<ReceivingOutcome, CollectError> {
        self.take_result().map(|joined| ReceivingOutcome { joined })
    }

    /// Observe the original facts or initialize the first unsubmitted control fixture.
    /// # Errors
    /// Refuse unavailable custody.
    #[cfg(test)]
    fn fixture_facts(&self) -> Result<Arc<Facts>, Failure> {
        let mut custody: std::sync::MutexGuard<'_, Custody> =
            self.custody.lock().map_err(|_| Failure::Control)?;
        Ok(Arc::clone(
            custody.facts.get_or_insert_with(|| Arc::new(Facts::new())),
        ))
    }

    /// Observe only the count of sealed payloads, without borrowing or formatting one.
    /// # Errors
    /// Refuse unavailable custody without inspecting or disposing any payload.
    #[cfg(test)]
    pub(super) fn sealed_count(&self) -> Result<usize, CollectError> {
        self.custody
            .try_lock()
            .map(|custody| usize::from(custody.sealed_panic.is_some()))
            .map_err(|_| CollectError::Busy)
    }
}

/// The actual submitted generation. One-shot callers may discard this token
/// and use the legacy slot collector. Only this token can collect a managed job.
#[must_use = "receive this submitted job or retain its unconfirmed custody"]
pub(super) struct SubmittedJob {
    /// The permanent slot that installed the actual submitted handle.
    slot: &'static WorkerSlot,
    /// Exact generation identity, retained even across a busy receipt attempt.
    facts: Arc<Facts>,
}

impl SubmittedJob {
    /// Poison just the occupied middle cell while the fixture is held before retirement.
    /// The unit unwind is local to the test controller and never touches the worker.
    /// # Errors
    /// Refuse an absent record or failure to poison this exact cell.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn poison_middle(&self) -> Result<(), Failure> {
        let cell: &Mutex<Option<Arc<ManagedProtectedHistory>>> =
            self.facts.middle_receipt.get().ok_or(Failure::Control)?;
        let caught: thread::Result<()> = std::panic::catch_unwind(|| {
            if let Ok(_held) = cell.lock() {
                std::panic::resume_unwind(Box::new(()));
            }
        });
        if caught.is_err() && cell.is_poisoned() {
            Ok(())
        } else {
            Err(Failure::Control)
        }
    }

    /// Transfer only this actual joined result once.
    /// # Errors
    /// Keep the same generation available to the owner on transient refusal,
    /// including when the actual join already succeeded before a busy take.
    pub(super) fn receive(&self) -> Result<ReceivingOutcome, CollectError> {
        self.slot.collect_expected(Some(&self.facts))?;
        self.slot
            .take_expected(Some(&self.facts))
            .map(|joined| ReceivingOutcome { joined })
    }
}

/// One unspent submission position paired with its original checked Control.
#[must_use = "submit this reservation or release its unused worker position"]
pub(super) struct SubmissionReservation {
    /// The actual process-lifetime worker slot, without a held lock.
    slot: &'static WorkerSlot,
    /// Present until the Builder transaction consumes the original input.
    prepared: Option<PreparedInvocation>,
    /// Strong owner through a serial managed start.
    owner: Option<ManagedProvider>,
    /// The reservation came from a normally retired and consumed generation.
    reissue: bool,
}

impl SubmissionReservation {
    /// Check elapsed time after registration and any opening clock read.
    /// A timely Stop still belongs to the worker's joined startup outcome.
    /// # Errors
    /// Refuse missing custody or an expired original handshake window.
    pub(super) fn check_submission_time(&self) -> Result<(), Failed> {
        let prepared: &PreparedInvocation = self
            .prepared
            .as_ref()
            .ok_or(Failed::from(Failure::Control))?;
        prepared
            .control
            .remaining_time(IoPhase::Handshake, Instant::now())
            .map(|_| ())
            .map_err(Failed::from)
    }

    /// Check the original input before registering its observer and return the
    /// same worker slot and Stop endpoint. No lock remains held for registration.
    /// # Errors
    /// Preserve original startup refusal while leaving the reservation unspent.
    pub(super) fn observer_entry(&self) -> Result<(&'static WorkerSlot, StopHandle), Failed> {
        let prepared: &PreparedInvocation = self
            .prepared
            .as_ref()
            .ok_or(Failed::from(Failure::Control))?;
        prepared.check_startup()?;
        Ok((self.slot, prepared.stop_handle()))
    }

    /// Submit exactly one real Native invocation; no entered Tokio context is inherited.
    /// # Errors
    /// Preserve unavailable custody or typed spawn refusal without creating a job.
    #[cfg(windows)]
    pub(super) fn try_submit(self) -> Result<(), SubmitError> {
        if self.owner.is_some() {
            return Err(SubmitError::Control);
        }
        self.start_with(
            &super::PROCESS_ADMISSION,
            native_provider,
            |config, provider, control| {
                super::drive_invocation_with(
                    config,
                    provider,
                    control,
                    &mut super::recovery::Native,
                )
            },
            Hooks::none(),
        )
    }

    /// Submit the explicit managed route with its original receipt destination.
    /// # Errors
    /// Refuse a different mode before spawning, or preserve actual submission failure.
    #[cfg(windows)]
    pub(super) fn try_submit_successor(self) -> Result<SubmittedJob, SubmitError> {
        self.try_submit_managed(ProtectedRequests::Successor)
    }

    /// Bind the caller's finite selection to the original native worker.
    /// # Errors
    /// Preserve mode, custody and spawn refusals without an alternate selection.
    #[cfg(windows)]
    pub(super) fn try_submit_managed(
        self,
        requests: ProtectedRequests,
    ) -> Result<SubmittedJob, SubmitError> {
        self.start_successor_with(
            requests,
            &super::PROCESS_ADMISSION,
            native_provider,
            |config, provider, control, writer| {
                super::drive_with_first_receipt(
                    config,
                    provider,
                    control,
                    &mut super::recovery::Native,
                    writer,
                )
            },
            Hooks::none(),
        )
    }

    /// Attach accounting only to the admitted route. Fixtures use the same worker.
    /// # Errors
    /// Refuse another mode or preserve any checked spawn or worker admission failure.
    fn start_successor_with<F>(
        mut self,
        requests: ProtectedRequests,
        admission: &'static ProcessAdmission,
        make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
        execute: F,
        hooks: Hooks,
    ) -> Result<SubmittedJob, SubmitError>
    where
        F: for<'a> FnOnce(
                &'a Config,
                &'a ProviderScope<'a>,
                Control,
                FirstReceiptWriter<'a>,
            ) -> Operation
            + Send
            + 'static,
    {
        let prepared: &mut PreparedInvocation =
            self.prepared.as_mut().ok_or(SubmitError::Control)?;
        let super::ExchangeMode::ManagedProtected(source) = &prepared.config.mode else {
            return Err(SubmitError::Control);
        };
        if prepared.control.datagram_work.is_some() {
            return Err(SubmitError::Control);
        }
        let configuration: SourceConfigurationSnapshot = source.definition().snapshot().clone();
        let work: ProtectedDatagramWork = match requests {
            ProtectedRequests::Successor => ProtectedDatagramWork::new(configuration),
            ProtectedRequests::History => ProtectedDatagramWork::for_history(configuration),
        };
        prepared.control.datagram_work = Some(Arc::new(work));
        let managed_provider: ManagedProvider = self
            .owner
            .clone()
            .unwrap_or_else(|| Arc::new(OnceLock::new()));
        let worker_provider: ManagedProvider = Arc::clone(&managed_provider);
        self.start_worker(
            move |prepared, facts, hooks| {
                run_worker_with(
                    prepared,
                    || {
                        if worker_provider.get().is_some() {
                            Ok(None)
                        } else {
                            admission.claim().map(Some)
                        }
                    },
                    |claim: Option<ProcessClaim<'static>>| {
                        if let Some(claim) = claim {
                            let provider: ProviderScope<'static> = make_provider(claim)?;
                            worker_provider
                                .set(provider)
                                .map_err(|_| Failure::Control)?;
                        }
                        worker_provider.get().ok_or(Failure::Control)
                    },
                    move |config, provider, control| {
                        let writer: FirstReceiptWriter<'_> = FirstReceiptWriter {
                            facts,
                            control_identity: Arc::clone(&control.first_receipt_identity),
                        };
                        execute(config, provider, control, writer)
                    },
                    facts,
                    hooks,
                )
            },
            Some(managed_provider),
            hooks,
        )
    }

    /// Exercise the same bounded submission and first-receipt custody in tests.
    /// # Errors
    /// Preserve the actual reservation's mode and spawn refusals.
    #[cfg(test)]
    pub(super) fn submit_bounded_successor_fixture<F>(
        self,
        admission: &'static ProcessAdmission,
        make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
        execute: F,
        hooks: Hooks,
    ) -> Result<(), SubmitError>
    where
        F: for<'a> FnOnce(
                &'a Config,
                &'a ProviderScope<'a>,
                Control,
                FirstReceiptWriter<'a>,
            ) -> Operation
            + Send
            + 'static,
    {
        self.submit_selected_fixture(
            ProtectedRequests::Successor,
            admission,
            make_provider,
            execute,
            hooks,
        )
        .map(drop)
    }

    /// Return the actual generation ticket for the selected managed invocation.
    /// # Errors
    /// Preserve the actual reservation's mode and spawn refusals.
    #[cfg(test)]
    pub(super) fn submit_selected_fixture<F>(
        self,
        requests: ProtectedRequests,
        admission: &'static ProcessAdmission,
        make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
        execute: F,
        hooks: Hooks,
    ) -> Result<SubmittedJob, SubmitError>
    where
        F: for<'a> FnOnce(
                &'a Config,
                &'a ProviderScope<'a>,
                Control,
                FirstReceiptWriter<'a>,
            ) -> Operation
            + Send
            + 'static,
    {
        self.start_successor_with(requests, admission, make_provider, execute, hooks)
    }

    /// Submit the single controlled native successor through the original reservation.
    /// # Errors
    /// Preserve actual native worker submission refusal without a fallback.
    #[cfg(all(windows, test))]
    pub(super) fn submit_native_successor_fixture(self) -> Result<(), SubmitError> {
        self.start_with(
            &super::PROCESS_ADMISSION,
            native_provider,
            |config, provider, control| {
                super::drive_invocation_with(
                    config,
                    provider,
                    control,
                    &mut super::recovery::NativeManagedSuccessor,
                )
            },
            Hooks::none(),
        )
    }

    /// Spend this reservation in the actual Builder spawn/handle-install transaction.
    /// The selected provider and operation execute only on the one ordinary worker.
    /// # Errors
    /// Refuse poisoned custody or spawn without a queued alternative.
    fn start_with<F>(
        self,
        admission: &'static ProcessAdmission,
        make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
        execute: F,
        hooks: Hooks,
    ) -> Result<(), SubmitError>
    where
        F: for<'a> FnOnce(&'a Config, &'a ProviderScope<'a>, Control) -> Operation + Send + 'static,
    {
        self.start_worker(
            move |prepared, facts, hooks| {
                run_prepared_with(prepared, admission, make_provider, execute, facts, hooks)
            },
            None,
            hooks,
        )
        .map(drop)
    }

    /// Install the actual thread handle before a collector can observe this submission.
    /// # Errors
    /// Preserve poisoned or unavailable custody and actual Builder refusal.
    fn start_worker<F>(
        mut self,
        run: F,
        managed_provider: Option<ManagedProvider>,
        hooks: Hooks,
    ) -> Result<SubmittedJob, SubmitError>
    where
        F: FnOnce(PreparedInvocation, &Facts, Hooks) -> Result<(), Failure> + Send + 'static,
    {
        let slot: &'static WorkerSlot = self.slot;
        let mut custody: std::sync::MutexGuard<'_, Custody> =
            slot.custody.lock().map_err(|_| SubmitError::Control)?;
        let prepared: PreparedInvocation = self.prepared.take().ok_or(SubmitError::Control)?;
        if self.reissue {
            custody.facts = Some(Arc::new(Facts::new()));
        }
        let facts: Arc<Facts> =
            Arc::clone(custody.facts.get_or_insert_with(|| Arc::new(Facts::new())));
        let ticket: SubmittedJob = SubmittedJob {
            slot,
            facts: Arc::clone(&facts),
        };
        #[cfg(test)]
        if let Some(kind) = hooks.spawn_refusal {
            let failure = SubmitError::Spawn(kind);
            custody.phase = Phase::NotSubmitted(failure);
            return Err(failure);
        }
        let builder = thread::Builder::new().stack_size(STACK_BYTES);
        #[cfg(all(test, target_os = "linux", target_env = "gnu", target_arch = "x86_64"))]
        let builder = match hooks.stack_request {
            StackRequest::Selected => builder,
            StackRequest::InvalidAligned => builder.stack_size(1usize << 63),
        };
        let submitted: io::Result<JoinHandle<Result<(), Failure>>> =
            builder.spawn(move || run(prepared, &facts, hooks));
        match submitted {
            Ok(handle) => {
                custody.managed_provider = managed_provider;
                custody.managed_owner = self.owner.as_ref().map(Arc::downgrade);
                custody.phase = Phase::Running(handle);
                Ok(ticket)
            }
            Err(error) => {
                let failure = SubmitError::Spawn(error.kind());
                custody.phase = Phase::NotSubmitted(failure);
                Err(failure)
            }
        }
    }

    /// Spend the real reservation with a component worker.
    ///
    /// # Errors
    /// Preserve the actual submission refusal.
    #[cfg(test)]
    pub(super) fn submit_fixture<F>(
        self,
        admission: &'static ProcessAdmission,
        make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
        execute: F,
        hooks: Hooks,
    ) -> Result<(), SubmitError>
    where
        F: for<'a> FnOnce(&'a Config, &'a ProviderScope<'a>, Control) -> Operation + Send + 'static,
    {
        self.start_with(admission, make_provider, execute, hooks)
    }
}

impl Drop for SubmissionReservation {
    fn drop(&mut self) {
        // Before spending the original input there is no worker to retire.
        if self.prepared.is_some()
            && let Ok(mut custody) = self.slot.custody.lock()
        {
            custody.phase = if self.reissue {
                Phase::Taken { retired: true }
            } else {
                Phase::Unused
            };
        }
    }
}

/// Ordinary observation can expire or be abandoned without dropping an actual owner.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the retained observer awaits the native controller; portable controls exercise it"
    )
)]
pub(super) struct Observer {
    /// Only a borrow of permanent custody; no handle, permit or result is transferred.
    slot: &'static WorkerSlot,
}

impl Observer {
    /// Inspect nonblockingly until this observer's own deadline, without state changes.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the retained observer awaits the native controller; portable controls exercise it"
        )
    )]
    pub(super) fn poll_until(&self, deadline: Instant) -> Observation {
        if Instant::now() >= deadline {
            return Observation::TimedOut;
        }
        let custody = match self.slot.custody.try_lock() {
            Ok(custody) => custody,
            Err(TryLockError::WouldBlock) => return Observation::Busy,
            Err(TryLockError::Poisoned(_)) => return Observation::Control,
        };
        match &custody.phase {
            Phase::Unused => Observation::Unused,
            Phase::Submitting => Observation::Busy,
            Phase::Running(handle) => Observation::Running(handle.is_finished()),
            Phase::Joining => Observation::Joining,
            Phase::Joined(_) => Observation::Joined,
            Phase::Taken { .. } => Observation::Taken,
            Phase::NotSubmitted(failure) => Observation::NotSubmitted(*failure),
        }
    }
}

/// Own the actual original input/claim/provider through their complete ordinary retirement.
/// Startup currentness and permanent process admission serialize under the same Control
/// scope/phase guards. Those guards are released before provider or Producer work.
/// # Errors
/// Only a violated once-recording contract escapes; ordinary failures are recorded intact.
fn run_prepared_with<F>(
    prepared: PreparedInvocation,
    admission: &ProcessAdmission,
    make_provider: for<'a> fn(ProcessClaim<'a>) -> Result<ProviderScope<'a>, Failure>,
    execute: F,
    facts: &Facts,
    hooks: Hooks,
) -> Result<(), Failure>
where
    F: for<'a> FnOnce(&'a Config, &'a ProviderScope<'a>, Control) -> Operation,
{
    run_worker_with(
        prepared,
        || admission.claim(),
        make_provider,
        execute,
        facts,
        hooks,
    )
}

/// Admit the exact original Control and execute under a live borrowed provider scope.
/// Admission runs inside the fresh configuration guard. Provider acquisition and execution
/// run after its release. This job retires the custody received from its provider owner.
/// # Errors
/// Record the original operation or admission refusal. Only a violated once-write
/// contract escapes without confirming ordinary retirement.
fn run_worker_with<'scope, A, P, F>(
    prepared: PreparedInvocation,
    admit: impl FnOnce() -> Result<A, Failure>,
    make_provider: impl FnOnce(A) -> Result<P, Failure>,
    execute: F,
    facts: &Facts,
    hooks: Hooks,
) -> Result<(), Failure>
where
    P: Borrow<ProviderScope<'scope>>,
    F: for<'a> FnOnce(&'a Config, &'a ProviderScope<'a>, Control) -> Operation,
{
    #[cfg(test)]
    let mut hooks = hooks;
    #[cfg(not(test))]
    let Hooks {} = hooks;
    #[cfg(test)]
    if let Some(start) = hooks.before_start.take() {
        start();
    }
    let PreparedInvocation { config, control } = prepared;
    if let Some(work) = &control.datagram_work {
        facts
            .datagram_work
            .set(Arc::clone(work))
            .map_err(|_| Failure::Control)?;
    }
    let admitted: Result<A, Failure> = (|| {
        let guard: super::ConfigurationGuard<'_> = config.guard(&control, None)?;
        guard.remaining(IoPhase::Handshake, Instant::now())?;
        admit()
    })();
    match admitted {
        Ok(admission) => {
            match make_provider(admission) {
                Ok(provider) => {
                    let operation: Operation = execute(&config, provider.borrow(), control);
                    facts.record(operation)?;
                    #[cfg(test)]
                    if let Some(retire) = hooks.before_retire.take() {
                        retire();
                    }
                    drop(provider);
                    #[cfg(test)]
                    if let Some(after_provider) = hooks.after_provider.take() {
                        after_provider();
                    }
                }
                Err(primary) => {
                    facts.record(Err(Failed::from(primary)))?;
                    #[cfg(test)]
                    if let Some(retire) = hooks.before_retire.take() {
                        retire();
                    }
                    drop(control);
                }
            }
            drop(config);
        }
        Err(primary) => {
            facts.record(Err(Failed::from(primary)))?;
            drop(control);
            drop(config);
        }
    }
    facts.retired.store(true, Ordering::Release);
    Ok(())
}
