// SPDX-License-Identifier: GPL-2.0-only
//! Independent public-consumer traces for bounded reservation/effect/recovery.
//!
//! The explicit in-memory persistence model is an oracle for ordering and retained
//! records, not native durability. Each test owns one journal invocation at a time.
//! Recovery sees only typed records; it cannot inspect the independent effect log.

use std::{cell::RefCell, collections::VecDeque, error::Error, rc::Rc};

use windows_platform::clock_journal::{
    AuthorityUnavailable, ClockOperation, Correction100ns, CurrentAuthority, CurrentGuard,
    EffectAttempt, EffectResult, Execution, FenceReason, InstallationId, JournalHeader,
    JournalLimits, JournalOwner, JournalRecord, JournalStatus, JournalStorage, KnownOutcome,
    MAX_OPERATIONS, NoEffectReason, OperationError, OperationId, OutcomeReadbackStorage,
    PartialCorrection100ns, ReadFailure, RecoveryError, ReservationReadbackStorage,
    UnattemptedReservation, UnconfirmedOutcome, ValidationError, WriteFailure,
};

/// Independent observed boundary sequence, including explicit durability barriers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Event {
    /// Backend sampled current readiness and epochs.
    Guard,
    /// Storage received a reservation append.
    ReservationAttempt,
    /// Reservation reached this fixture's declared durability barrier.
    ReservationDurable,
    /// The live owner requested a fresh barrier for its exact unattempted reservation.
    ReservationReadback,
    /// Backend consumed an effect attempt.
    EffectAttempt,
    /// Storage received a terminal outcome append.
    OutcomeAttempt,
    /// Outcome reached this fixture's declared durability barrier.
    OutcomeDurable,
    /// The live owner requested confirmation of its original known outcome.
    OutcomeReadback,
}

/// A declared write-boundary failure, without an effect-oracle dependency.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WriteMode {
    /// Record is retained and its durability barrier succeeds.
    Durable,
    /// No bytes change and the adapter can establish that fact.
    NoWrite,
    /// Persistence is uncertain and this oracle retains no record.
    UncertainAbsent,
    /// Persistence is uncertain but a later admitted recovery sees the record.
    UncertainPresent,
    /// Unwind before retaining any record in this declared persistence model.
    PanicAbsent,
    /// Retain the record at the modeled durable barrier, then unwind before reply.
    PanicDurable,
}

/// Independent simulator effect behavior, unavailable to the recovery reader.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EffectMode {
    /// Apply exactly once and conclusively report it.
    Applied,
    /// Apply an independently specified movement and report it as partial.
    PartiallyApplied(Correction100ns),
    /// Conclusively refuse without applying.
    NoEffect,
    /// Apply once but return an unknown result to the owner.
    UncertainApplied,
    /// Apply nothing but return an unknown result to the owner.
    UncertainAbsent,
    /// Apply once in the independent oracle, then unwind before returning a result.
    PanicApplied,
}

/// Exact bounded injection point, independent of the owner's state machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UnwindPoint {
    /// Reservation callback unwinds after the modeled durable barrier.
    ReservationDurable,
    /// Effect callback unwinds after the independent clock changes.
    EffectApplied,
    /// Outcome callback unwinds without retaining its record.
    OutcomeAbsent,
    /// Outcome callback unwinds after retaining its durable record.
    OutcomeDurable,
}

/// Inject an ordinary unwinding panic with a static, non-dropping payload.
///
/// # Panics
/// Always panics with the exact marker independently checked by the consumer test.
#[expect(
    clippy::panic,
    reason = "deliberate callback unwind tests the owner's pre-entry safety latch"
)]
fn inject_unwind() -> ! {
    panic!("CLOCK_JOURNAL_UNWIND_CONTROL")
}

/// Fixture-owned persisted state; ordinary owner access is only through the trait.
struct Stored {
    /// Provisioned checked header or a deliberate protected-read failure.
    header: Result<JournalHeader, ReadFailure>,
    /// Complete contiguous decoded prefix after this model's recovery admission.
    records: Vec<JournalRecord>,
    /// Bounded scripted append failures; absent entries mean successful barriers.
    writes: VecDeque<WriteMode>,
    /// Deliberate read refusal at one exact index, including after valid history.
    read_failure: Option<(u32, ReadFailure)>,
    /// Actual index requests, proving the owner bounds recovery work.
    reads: Vec<u32>,
    /// Unwind in reservation readback after checking the original trailing record.
    reservation_readback_unwind: bool,
    /// Deliberately unwind after observing the owner's outcome readback request.
    outcome_readback_unwind: bool,
}

/// Actual backend state and independent effect truth, never read by storage.
struct Simulated {
    /// Current trusted context or explicit unready state.
    current: Result<CurrentGuard, AuthorityUnavailable>,
    /// Fresh-read responses allow invalidation after reservation.
    guards: VecDeque<Result<CurrentGuard, AuthorityUnavailable>>,
    /// Explicit scripted effect outcomes.
    effects: VecDeque<EffectMode>,
    /// Every consumed one-shot request, independently observed.
    attempts: Vec<ClockOperation>,
    /// Actual applied count, including unknown applied effects.
    applied: u32,
    /// Exact oracle clock in 100 ns units; i128 avoids fixture arithmetic overflow.
    clock_100ns: i128,
    /// Actual guard reads; recovery must not increment this counter.
    guard_reads: u32,
    /// Isolated backend claim to challenge the owner's report admission.
    report: Option<EffectResult>,
}

/// Sole storage adapter handle for an invocation; the external Rc is a test oracle.
struct MemoryStorage {
    /// Typed persistence oracle, separate from all effect truth.
    state: Rc<RefCell<Stored>>,
    /// Independent chronological observation shared by storage and backend.
    trace: Rc<RefCell<Vec<Event>>>,
}

impl JournalStorage for MemoryStorage {
    /// Return actual model header; failures never initialize an empty journal.
    ///
    /// # Errors
    /// Propagate the deliberately selected protected-read failure.
    fn read_header(&mut self) -> Result<JournalHeader, ReadFailure> {
        self.state.borrow().header
    }

    /// Read one exact typed position, with Vec end proving all later slots absent.
    ///
    /// # Errors
    /// Refuse injected corruption or nonrepresentable indexing without skipping it.
    fn read_record(&mut self, index: u32) -> Result<Option<JournalRecord>, ReadFailure> {
        let mut state: std::cell::RefMut<'_, Stored> = self.state.borrow_mut();
        state.reads.push(index);
        if let Some((failed_index, failure)) = state.read_failure
            && index == failed_index
        {
            return Err(failure);
        }
        let position: usize = usize::try_from(index).map_err(|_| ReadFailure::Corrupt)?;
        Ok(state.records.get(position).copied())
    }

    /// Observe append and apply only its independently selected persistence behavior.
    ///
    /// # Errors
    /// Return exact no-write/unknown semantics, never consult effect truth.
    ///
    /// # Panics
    /// Inject the static control panic only for explicitly selected unwind modes.
    fn append_and_sync(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        let (attempt, durable): (Event, Event) = match record {
            JournalRecord::Reserved(_) => (Event::ReservationAttempt, Event::ReservationDurable),
            JournalRecord::Outcome {
                operation: _,
                outcome: _,
            } => (Event::OutcomeAttempt, Event::OutcomeDurable),
        };
        self.trace.borrow_mut().push(attempt);
        let mut state: std::cell::RefMut<'_, Stored> = self.state.borrow_mut();
        let mode: WriteMode = state.writes.pop_front().unwrap_or(WriteMode::Durable);
        match mode {
            WriteMode::Durable => {
                state.records.push(record);
                self.trace.borrow_mut().push(durable);
                Ok(())
            }
            WriteMode::NoWrite => Err(WriteFailure::NoWrite),
            WriteMode::UncertainAbsent => Err(WriteFailure::Uncertain),
            WriteMode::UncertainPresent => {
                state.records.push(record);
                Err(WriteFailure::Uncertain)
            }
            WriteMode::PanicAbsent => inject_unwind(),
            WriteMode::PanicDurable => {
                state.records.push(record);
                self.trace.borrow_mut().push(durable);
                inject_unwind()
            }
        }
    }
}

impl ReservationReadbackStorage for MemoryStorage {
    /// Observe the original request and require that this RAM model retained the pending record.
    ///
    /// # Errors
    /// A different or absent trailing reservation cannot pass modeled readback.
    /// # Panics
    /// Injects the selected unwind after matching the original record.
    fn confirm_uncertain_reservation(
        &mut self,
        reservation: &UnattemptedReservation,
    ) -> Result<(), ReadFailure> {
        self.trace.borrow_mut().push(Event::ReservationReadback);
        let stored: std::cell::Ref<'_, Stored> = self.state.borrow();
        if stored.records.last() != Some(&JournalRecord::Reserved(reservation.operation())) {
            return Err(ReadFailure::Corrupt);
        }
        if stored.reservation_readback_unwind {
            inject_unwind();
        }
        Ok(())
    }
}

impl OutcomeReadbackStorage for MemoryStorage {
    /// Observe the request and compare the retained terminal record in this model.
    ///
    /// # Errors
    /// Refuses an absent or different trailing record.
    ///
    /// # Panics
    /// Injects the fixture unwind only when explicitly selected.
    fn confirm_uncertain_outcome(
        &mut self,
        expected: &UnconfirmedOutcome,
    ) -> Result<(), ReadFailure> {
        self.trace.borrow_mut().push(Event::OutcomeReadback);
        let stored: std::cell::Ref<'_, Stored> = self.state.borrow();
        if stored.outcome_readback_unwind {
            inject_unwind();
        }
        if stored.records.last() != Some(&expected.record()) {
            return Err(ReadFailure::Corrupt);
        }
        Ok(())
    }
}

/// Sole backend handle; test oracle state is never passed to the recovery reader.
struct Backend {
    /// Current context and independent actual effect observations.
    state: Rc<RefCell<Simulated>>,
    /// Chronological trace used by independent ordering assertions.
    trace: Rc<RefCell<Vec<Event>>>,
}

impl CurrentAuthority for Backend {
    /// Read fresh scripted context or the model's current context, never storage.
    ///
    /// # Errors
    /// Propagate explicit unready state without inventing a ready snapshot.
    fn current_guard(&mut self) -> Result<CurrentGuard, AuthorityUnavailable> {
        self.trace.borrow_mut().push(Event::Guard);
        let mut state: std::cell::RefMut<'_, Simulated> = self.state.borrow_mut();
        state.guard_reads += 1;
        if let Some(current) = state.guards.pop_front() {
            state.current = current;
        }
        state.current
    }

    /// Consume one attempt, recheck actual context and apply the selected exact effect.
    ///
    /// Unknown returns deliberately hide fixture truth from the owner.
    ///
    /// # Panics
    /// Inject the static control panic after the explicitly selected modeled effect.
    fn apply_once(&mut self, attempt: EffectAttempt) -> EffectResult {
        self.trace.borrow_mut().push(Event::EffectAttempt);
        let operation: ClockOperation = attempt.operation();
        let mut state: std::cell::RefMut<'_, Simulated> = self.state.borrow_mut();
        state.attempts.push(operation);
        if state.current != Ok(operation.expected_guard()) {
            return EffectResult::NoEffect;
        }
        if let Some(report) = state.report.take() {
            return report;
        }
        let Ok(correction) = operation.step_correction() else {
            return EffectResult::NoEffect;
        };
        let mode: EffectMode = state.effects.pop_front().unwrap_or(EffectMode::Applied);
        match mode {
            EffectMode::Applied | EffectMode::UncertainApplied | EffectMode::PanicApplied => {
                state.applied += 1;
                state.clock_100ns += i128::from(correction.value());
            }
            EffectMode::PartiallyApplied(achieved) => {
                state.applied += 1;
                state.clock_100ns += i128::from(achieved.value());
            }
            EffectMode::NoEffect | EffectMode::UncertainAbsent => {}
        }
        match mode {
            EffectMode::Applied => EffectResult::Applied,
            EffectMode::PartiallyApplied(achieved) => EffectResult::PartiallyApplied(achieved),
            EffectMode::NoEffect => EffectResult::NoEffect,
            EffectMode::UncertainApplied | EffectMode::UncertainAbsent => EffectResult::Uncertain,
            EffectMode::PanicApplied => inject_unwind(),
        }
    }
}

/// One explicit laboratory world, with separate storage/effect oracle ownership.
struct Lab {
    /// Provisioned history and persistence fault controls.
    stored: Rc<RefCell<Stored>>,
    /// Current guards and effect truth, never accessible via storage.
    simulated: Rc<RefCell<Simulated>>,
    /// Independent expected event ordering observer.
    trace: Rc<RefCell<Vec<Event>>>,
}

impl Lab {
    /// Provision a finite empty typed fixture with an explicit supplied allowance.
    ///
    /// # Errors
    /// Propagate checked header or current context construction failures.
    fn new(limits: JournalLimits) -> Result<Self, ValidationError> {
        let current: CurrentGuard = guard(1, 1, 1, 1)?;
        Ok(Self {
            stored: Rc::new(RefCell::new(Stored {
                header: Ok(JournalHeader::new(current.installation(), limits)?),
                records: Vec::new(),
                writes: VecDeque::new(),
                read_failure: None,
                reads: Vec::new(),
                reservation_readback_unwind: false,
                outcome_readback_unwind: false,
            })),
            simulated: Rc::new(RefCell::new(Simulated {
                current: Ok(current),
                guards: VecDeque::new(),
                effects: VecDeque::new(),
                attempts: Vec::new(),
                applied: 0,
                clock_100ns: 0,
                guard_reads: 0,
                report: None,
            })),
            trace: Rc::new(RefCell::new(Vec::new())),
        })
    }

    /// Recover through the real public owner; callers drop a prior owner first.
    ///
    /// # Errors
    /// Propagate actual owner recovery refusal; never clear stored obligations.
    fn open(&self) -> Result<JournalOwner<MemoryStorage, Backend>, RecoveryError> {
        // Current enrollment is independent of the potentially wrong stored header.
        let installation: InstallationId =
            InstallationId::new(1).map_err(|_| RecoveryError::InvalidSequence)?;
        JournalOwner::recover(
            MemoryStorage {
                state: Rc::clone(&self.stored),
                trace: Rc::clone(&self.trace),
            },
            Backend {
                state: Rc::clone(&self.simulated),
                trace: Rc::clone(&self.trace),
            },
            installation,
        )
    }
}

/// Callback unwinds retain conservative authority until persisted-only recovery.
///
/// # Panics
/// Fails for a wrong panic marker, refunded charge, a cleared fence or repeated effect.
///
/// # Errors
/// Propagate unexpected checked fixture construction or recovery failures.
#[test]
fn callback_unwinds_latch_before_entry_and_recover_only_persisted_records()
-> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for point in [
        UnwindPoint::ReservationDurable,
        UnwindPoint::EffectApplied,
        UnwindPoint::OutcomeAbsent,
        UnwindPoint::OutcomeDurable,
    ] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 4)?)?;
        let old: ClockOperation = request(1, 5, expected)?;
        let pending: ClockOperation = request(2, 10, expected)?;
        let fresh: ClockOperation = request(3, 1, expected)?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(old),
            Ok(Execution::Committed(KnownOutcome::Applied))
        );
        lab.trace.borrow_mut().clear();
        arm_unwind(&lab, point);
        // Only this reviewed owner borrow is asserted unwind-safe. The mock's
        // RefCell guards unwind normally; no native call or crash is modeled.
        let mut unwind_owner: std::panic::AssertUnwindSafe<
            &mut JournalOwner<MemoryStorage, Backend>,
        > = std::panic::AssertUnwindSafe(&mut owner);
        let caught: std::thread::Result<Result<Execution, OperationError>> =
            std::panic::catch_unwind(move || unwind_owner.execute(pending));
        let marker: Option<&&str> = match &caught {
            Err(payload) => payload.downcast_ref::<&str>(),
            Ok(_) => None,
        };
        assert_eq!(marker, Some(&"CLOCK_JOURNAL_UNWIND_CONTROL"));
        drop(caught);
        let fence: FenceReason = match point {
            UnwindPoint::ReservationDurable => FenceReason::ReservationUncertain,
            UnwindPoint::EffectApplied => FenceReason::EffectUncertain,
            UnwindPoint::OutcomeAbsent | UnwindPoint::OutcomeDurable => {
                FenceReason::OutcomeUncertain
            }
        };
        let memory_records: u32 = match point {
            UnwindPoint::ReservationDurable | UnwindPoint::EffectApplied => 3,
            UnwindPoint::OutcomeAbsent | UnwindPoint::OutcomeDurable => 4,
        };
        assert_eq!(owner.status().gross_charge_100ns(), 15);
        assert_eq!(owner.status().operation_count(), 2);
        assert_eq!(owner.status().record_count(), memory_records);
        assert_eq!(owner.status().fence(), Some(fence));
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(
            owner.reconcile_unattempted_reservation(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(
            owner.reconcile_uncertain_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(owner.execute(pending), Err(OperationError::UnknownOutcome));
        assert_eq!(owner.execute(fresh), Err(OperationError::Fenced(fence)));
        assert_eq!(
            owner.execute(old),
            Ok(Execution::Replayed(KnownOutcome::Applied))
        );
        assert_unwind_trace(&lab, point);
        let attempts: Vec<ClockOperation> = if point == UnwindPoint::ReservationDurable {
            vec![old]
        } else {
            vec![old, pending]
        };
        let applied: u32 = if point == UnwindPoint::ReservationDurable {
            1
        } else {
            2
        };
        assert_eq!(lab.simulated.borrow().attempts, attempts);
        assert_eq!(lab.simulated.borrow().applied, applied);
        assert_eq!(
            lab.simulated.borrow().clock_100ns,
            if applied == 1 { 5 } else { 15 }
        );
        let mut persisted: Vec<JournalRecord> = vec![
            JournalRecord::Reserved(old),
            JournalRecord::Outcome {
                operation: old,
                outcome: KnownOutcome::Applied,
            },
            JournalRecord::Reserved(pending),
        ];
        if point == UnwindPoint::OutcomeDurable {
            persisted.push(JournalRecord::Outcome {
                operation: pending,
                outcome: KnownOutcome::Applied,
            });
        }
        assert_eq!(lab.stored.borrow().records, persisted);
        drop(owner);
        assert_unwind_recovery(&lab, point, old, pending, fresh)?;
    }
    Ok(())
}

/// Only exact, confirmed pre-effect knowledge may enter settlement or its no-write retry.
///
/// # Errors
/// Propagates setup and recovery failures.
/// # Panics
/// Panics on an effect attempt, repeated readback, extra charge or premature replay.
#[test]
fn unattempted_reservation_readback_reuses_only_the_reserved_outcome_slot()
-> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 1)?)?;
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let operation: ClockOperation = request(1, 10, expected)?;
    let outcome: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::ReservationNotAcknowledged);
    lab.stored.borrow_mut().writes =
        VecDeque::from([WriteMode::UncertainPresent, WriteMode::NoWrite]);
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::ReservationUncertain)
    );
    lab.simulated.borrow_mut().current = Err(AuthorityUnavailable);
    assert_eq!(
        owner.reconcile_unattempted_reservation(),
        Err(OperationError::OutcomeNotWritten)
    );
    assert_eq!(owner.status().record_count(), 1);
    assert_eq!(owner.status().fence(), Some(FenceReason::OutcomeUncertain));
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::UnknownOutcome)
    );
    assert_eq!(
        owner.reconcile_unattempted_reservation(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        owner.retry_known_outcome(),
        Ok(Execution::Committed(outcome))
    );
    assert_eq!(owner.execute(operation), Ok(Execution::Replayed(outcome)));
    assert_eq!(owner.status().gross_charge_100ns(), 10);
    assert_eq!(owner.status().operation_count(), 1);
    assert_eq!(owner.status().record_count(), 2);
    assert_eq!(owner.status().fence(), None);
    assert_eq!(
        *lab.trace.borrow(),
        [
            Event::Guard,
            Event::ReservationAttempt,
            Event::ReservationReadback,
            Event::OutcomeAttempt,
            Event::OutcomeAttempt,
            Event::OutcomeDurable
        ],
    );
    assert_eq!(
        lab.stored.borrow().records,
        [
            JournalRecord::Reserved(operation),
            JournalRecord::Outcome { operation, outcome }
        ],
    );
    Ok(())
}

/// An unwinding reservation readback consumes the original pre-effect proof.
/// # Errors
/// Propagates unexpected setup and recovery failures.
/// # Panics
/// Panics on a wrong unwind, refunded charge, repeated callback or new effect.
#[test]
fn reservation_readback_unwind_consumes_live_proof() -> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 2)?)?;
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let operation: ClockOperation = request(1, 10, expected)?;
    let fresh: ClockOperation = request(2, 1, expected)?;
    lab.stored.borrow_mut().writes = VecDeque::from([WriteMode::UncertainPresent]);
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::ReservationUncertain)
    );
    let before: JournalStatus = owner.status();
    assert_eq!(before.gross_charge_100ns(), 10);
    assert_eq!(before.operation_count(), 1);
    assert_eq!(before.record_count(), 1);
    assert_eq!(before.fence(), Some(FenceReason::ReservationUncertain));

    lab.stored.borrow_mut().reservation_readback_unwind = true;
    // Assert unwind safety only for the borrowed model owner. Its RefCell guard
    // leaves scope as the callback unwinds, and no native effect can occur.
    let mut unwind_owner: std::panic::AssertUnwindSafe<&mut JournalOwner<MemoryStorage, Backend>> =
        std::panic::AssertUnwindSafe(&mut owner);
    let caught: std::thread::Result<Result<Execution, OperationError>> =
        std::panic::catch_unwind(move || unwind_owner.reconcile_unattempted_reservation());
    let marker: Option<&&str> = match &caught {
        Err(payload) => payload.downcast_ref::<&str>(),
        Ok(_) => None,
    };
    assert_eq!(marker, Some(&"CLOCK_JOURNAL_UNWIND_CONTROL"));
    assert_eq!(owner.status(), before);

    // Clear the injected fault so a mistaken second callback would reach settlement.
    lab.stored.borrow_mut().reservation_readback_unwind = false;
    assert_eq!(
        owner.reconcile_unattempted_reservation(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        owner.retry_known_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        owner.reconcile_uncertain_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::UnknownOutcome)
    );
    assert_eq!(
        owner.execute(fresh),
        Err(OperationError::Fenced(FenceReason::ReservationUncertain))
    );
    assert_eq!(owner.status(), before);
    assert_eq!(
        *lab.trace.borrow(),
        [
            Event::Guard,
            Event::ReservationAttempt,
            Event::ReservationReadback
        ]
    );
    assert_eq!(
        lab.stored.borrow().records,
        [JournalRecord::Reserved(operation)]
    );
    let simulated: std::cell::Ref<'_, Simulated> = lab.simulated.borrow();
    assert_eq!(simulated.guard_reads, 1);
    assert_eq!(simulated.attempts, Vec::<ClockOperation>::new());
    assert_eq!(simulated.applied, 0);
    assert_eq!(simulated.clock_100ns, 0);
    Ok(())
}

/// Confirm the existing terminal slot after retry returns an uncertain write.
///
/// # Errors
/// Propagates unexpected setup and recovery failures.
///
/// # Panics
/// Panics if readback repeats a write, consults the guard, or repeats the effect.
#[test]
fn confirmed_outcome_readback_uses_existing_slot_after_uncertain_retry()
-> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 1)?)?;
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let operation: ClockOperation = request(1, 10, expected)?;
    lab.stored.borrow_mut().writes = VecDeque::from([
        WriteMode::Durable,
        WriteMode::NoWrite,
        WriteMode::UncertainPresent,
    ]);
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::OutcomeUncertain)
    );
    assert_eq!(
        owner.reconcile_uncertain_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    lab.simulated.borrow_mut().current = Err(AuthorityUnavailable);
    assert_eq!(
        owner.retry_known_outcome(),
        Err(OperationError::OutcomeUncertain)
    );
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::UnknownOutcome)
    );
    assert_eq!(
        owner.retry_known_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        owner.reconcile_uncertain_outcome(),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    assert_eq!(
        owner.reconcile_uncertain_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        owner.execute(operation),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    assert_eq!(owner.status().gross_charge_100ns(), 10);
    assert_eq!(owner.status().operation_count(), 1);
    assert_eq!(owner.status().record_count(), 2);
    assert_eq!(owner.status().fence(), None);
    assert_eq!(lab.simulated.borrow().attempts, [operation]);
    assert_eq!(lab.simulated.borrow().clock_100ns, 10);
    assert_eq!(
        *lab.trace.borrow(),
        [
            Event::Guard,
            Event::ReservationAttempt,
            Event::ReservationDurable,
            Event::Guard,
            Event::EffectAttempt,
            Event::OutcomeAttempt,
            Event::OutcomeAttempt,
            Event::OutcomeReadback,
        ]
    );
    assert_eq!(
        lab.stored.borrow().records,
        [
            JournalRecord::Reserved(operation),
            JournalRecord::Outcome {
                operation,
                outcome: KnownOutcome::Applied,
            },
        ]
    );
    Ok(())
}

/// An unwinding confirmation loses the live witness and leaves the owner fenced.
///
/// # Errors
/// Propagates unexpected setup and recovery failures.
///
/// # Panics
/// Panics if the injected unwind fails to consume the witness or exposes known success.
#[test]
fn outcome_readback_unwind_consumes_live_expectation() -> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 2)?)?;
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let operation: ClockOperation = request(1, 10, expected)?;
    let fresh: ClockOperation = request(2, 1, expected)?;
    lab.stored.borrow_mut().writes =
        VecDeque::from([WriteMode::Durable, WriteMode::UncertainPresent]);
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::OutcomeUncertain)
    );
    lab.stored.borrow_mut().outcome_readback_unwind = true;
    lab.trace.borrow_mut().clear();
    // The model has no native action and unwinds its temporary RefCell borrows.
    let mut unwind_owner: std::panic::AssertUnwindSafe<&mut JournalOwner<MemoryStorage, Backend>> =
        std::panic::AssertUnwindSafe(&mut owner);
    let caught: std::thread::Result<Result<Execution, OperationError>> =
        std::panic::catch_unwind(move || unwind_owner.reconcile_uncertain_outcome());
    let marker: Option<&&str> = match &caught {
        Err(payload) => payload.downcast_ref::<&str>(),
        Ok(_) => None,
    };
    assert_eq!(marker, Some(&"CLOCK_JOURNAL_UNWIND_CONTROL"));
    assert_eq!(
        owner.reconcile_uncertain_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::UnknownOutcome)
    );
    assert_eq!(
        owner.execute(fresh),
        Err(OperationError::Fenced(FenceReason::OutcomeUncertain))
    );
    assert_eq!(*lab.trace.borrow(), [Event::OutcomeReadback]);
    assert_eq!(owner.status().gross_charge_100ns(), 10);
    assert_eq!(owner.status().record_count(), 2);
    assert_eq!(lab.simulated.borrow().attempts, [operation]);
    Ok(())
}

/// Configure one callback fault without entering the owner or changing expectations.
///
/// # Panics
/// Panics only if another fixture borrow remains live during fault setup.
fn arm_unwind(lab: &Lab, point: UnwindPoint) {
    match point {
        UnwindPoint::ReservationDurable => {
            lab.stored
                .borrow_mut()
                .writes
                .push_back(WriteMode::PanicDurable);
        }
        UnwindPoint::EffectApplied => {
            lab.simulated
                .borrow_mut()
                .effects
                .push_back(EffectMode::PanicApplied);
        }
        UnwindPoint::OutcomeAbsent | UnwindPoint::OutcomeDurable => {
            let mode: WriteMode = if point == UnwindPoint::OutcomeDurable {
                WriteMode::PanicDurable
            } else {
                WriteMode::PanicAbsent
            };
            lab.stored.borrow_mut().writes = VecDeque::from([WriteMode::Durable, mode]);
        }
    }
}

/// Compare exact callback ordering, including absence of work on retry and replay.
///
/// # Panics
/// Fails if a callback/barrier occurs outside the selected independent fault trace.
fn assert_unwind_trace(lab: &Lab, point: UnwindPoint) {
    let expected: Vec<Event> = match point {
        UnwindPoint::ReservationDurable => vec![
            Event::Guard,
            Event::ReservationAttempt,
            Event::ReservationDurable,
        ],
        UnwindPoint::EffectApplied => vec![
            Event::Guard,
            Event::ReservationAttempt,
            Event::ReservationDurable,
            Event::Guard,
            Event::EffectAttempt,
        ],
        UnwindPoint::OutcomeAbsent => vec![
            Event::Guard,
            Event::ReservationAttempt,
            Event::ReservationDurable,
            Event::Guard,
            Event::EffectAttempt,
            Event::OutcomeAttempt,
        ],
        UnwindPoint::OutcomeDurable => vec![
            Event::Guard,
            Event::ReservationAttempt,
            Event::ReservationDurable,
            Event::Guard,
            Event::EffectAttempt,
            Event::OutcomeAttempt,
            Event::OutcomeDurable,
        ],
    };
    assert_eq!(*lab.trace.borrow(), expected);
}

/// Reopen only typed persisted records; backend observations must remain untouched.
///
/// # Panics
/// Fails for oracle-assisted recovery, repeated effects or unusable durable history.
///
/// # Errors
/// Propagate an unexpected recovery refusal for the admitted typed record prefix.
fn assert_unwind_recovery(
    lab: &Lab,
    point: UnwindPoint,
    old: ClockOperation,
    pending: ClockOperation,
    fresh: ClockOperation,
) -> Result<(), Box<dyn Error>> {
    let attempts: Vec<ClockOperation> = if point == UnwindPoint::ReservationDurable {
        vec![old]
    } else {
        vec![old, pending]
    };
    let applied: u32 = if point == UnwindPoint::ReservationDurable {
        1
    } else {
        2
    };
    let reads_before: u32 = lab.simulated.borrow().guard_reads;
    let mut recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(lab.simulated.borrow().guard_reads, reads_before);
    assert_eq!(lab.simulated.borrow().attempts, attempts);
    assert_eq!(recovered.status().gross_charge_100ns(), 15);
    assert_eq!(recovered.status().operation_count(), 2);
    assert_eq!(
        recovered.execute(old),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    if point == UnwindPoint::OutcomeDurable {
        assert_eq!(recovered.status().record_count(), 4);
        assert_eq!(recovered.status().fence(), None);
        assert_eq!(
            recovered.execute(pending),
            Ok(Execution::Replayed(KnownOutcome::Applied))
        );
        assert_eq!(lab.simulated.borrow().attempts, attempts);
        assert_eq!(
            recovered.execute(fresh),
            Ok(Execution::Committed(KnownOutcome::Applied))
        );
        assert_eq!(lab.simulated.borrow().attempts, vec![old, pending, fresh]);
        assert_eq!(lab.simulated.borrow().applied, 3);
        assert_eq!(recovered.status().gross_charge_100ns(), 16);
    } else {
        assert_eq!(recovered.status().record_count(), 3);
        assert_eq!(
            recovered.status().fence(),
            Some(FenceReason::UnresolvedReservation)
        );
        assert_eq!(
            recovered.execute(pending),
            Err(OperationError::UnknownOutcome)
        );
        assert_eq!(
            recovered.execute(fresh),
            Err(OperationError::Fenced(FenceReason::UnresolvedReservation)),
        );
        assert_eq!(lab.simulated.borrow().attempts, attempts);
        assert_eq!(lab.simulated.borrow().applied, applied);
    }
    Ok(())
}

/// Construct independently chosen context labels through the public checked API.
///
/// # Errors
/// Propagate zero-identity/epoch validation without inventing trusted state.
fn guard(
    installation: u64,
    ownership: u64,
    policy: u64,
    clock: u64,
) -> Result<CurrentGuard, ValidationError> {
    CurrentGuard::new(InstallationId::new(installation)?, ownership, policy, clock)
}

/// Construct an exact request without exposing any owner-internal fields.
///
/// # Errors
/// Propagate identity or correction admission failure.
fn request(id: u64, ticks: i64, expected: CurrentGuard) -> Result<ClockOperation, ValidationError> {
    ClockOperation::new(
        OperationId::new(id)?,
        expected,
        Correction100ns::new(ticks)?,
    )
}

/// Checked nonzero identities, distinct epochs and finite caps retain exact input.
///
/// Getters preserve every bound field, signed 100 ns correction and schema-v1
/// interpretation; seven admitted operations require exactly fourteen record slots.
/// These inert values grant no current authority or effect permission.
///
/// # Panics
/// Fails if a projection substitutes, swaps, truncates or changes an admitted value.
///
/// # Errors
/// Propagate unexpected rejection of the independently chosen valid inputs.
#[test]
fn checked_public_projections_preserve_exact_context_and_provisioned_limits()
-> Result<(), Box<dyn Error>> {
    let installation: InstallationId = InstallationId::new(0x2345_6789_abcd_ef01_u64)?;
    let operation_id: OperationId = OperationId::new(0x3456_789a_bcde_f012_u64)?;
    let expected_guard: CurrentGuard = CurrentGuard::new(installation, 31, 79, 127)?;
    let correction: Correction100ns = Correction100ns::new(-19_307)?;
    let operation: ClockOperation = ClockOperation::new(operation_id, expected_guard, correction)?;
    let limits: JournalLimits = JournalLimits::new(43_211, 178_901, 7)?;
    let header: JournalHeader = JournalHeader::new(installation, limits)?;

    assert_eq!(installation.value(), 0x2345_6789_abcd_ef01_u64);
    assert_eq!(operation_id.value(), 0x3456_789a_bcde_f012_u64);
    assert_eq!(expected_guard.installation(), installation);
    assert_eq!(expected_guard.ownership_epoch(), 31);
    assert_eq!(expected_guard.policy_epoch(), 79);
    assert_eq!(expected_guard.clock_epoch(), 127);
    assert_eq!(operation.id(), operation_id);
    assert_eq!(operation.expected_guard(), expected_guard);
    assert_eq!(operation.step_correction()?, correction);
    assert_eq!(operation.step_correction()?.value(), -19_307);
    assert_eq!(limits.max_abs_correction_100ns(), 43_211);
    assert_eq!(limits.max_gross_charge_100ns(), 178_901);
    assert_eq!(limits.max_operations(), 7);
    assert_eq!(limits.max_records(), 14);
    assert_eq!(header.schema_version(), 1);
    assert_eq!(header.installation(), installation);
    assert_eq!(header.limits(), limits);
    Ok(())
}

/// Every closed error input renders its exact permitted full diagnostic string.
///
/// Literal expectations cover all storage failures and fence reasons without
/// retaining rejected values, operation content or paths; formatting changes no state.
///
/// # Panics
/// Fails if any public error projection omits, changes or adds diagnostic content.
#[test]
fn public_error_displays_match_independent_literal_diagnostics() {
    assert_eq!(ValidationError.to_string(), "invalid clock journal value");
    let recovery_errors: [RecoveryError; 8] = [
        RecoveryError::Storage(ReadFailure::Missing),
        RecoveryError::Storage(ReadFailure::Corrupt),
        RecoveryError::Storage(ReadFailure::Unavailable),
        RecoveryError::Storage(ReadFailure::Unsupported),
        RecoveryError::InstallationMismatch,
        RecoveryError::InvalidSequence,
        RecoveryError::CapacityExceeded,
        RecoveryError::AllocationFailed,
    ];
    let recovery_messages: [String; 8] =
        recovery_errors.map(|error: RecoveryError| error.to_string());
    assert_eq!(
        recovery_messages,
        [
            "clock journal recovery refused: Storage(Missing)",
            "clock journal recovery refused: Storage(Corrupt)",
            "clock journal recovery refused: Storage(Unavailable)",
            "clock journal recovery refused: Storage(Unsupported)",
            "clock journal recovery refused: InstallationMismatch",
            "clock journal recovery refused: InvalidSequence",
            "clock journal recovery refused: CapacityExceeded",
            "clock journal recovery refused: AllocationFailed",
        ]
    );

    let operation_errors: [OperationError; 21] = [
        OperationError::IdentityConflict,
        OperationError::UnknownOutcome,
        OperationError::Fenced(FenceReason::UnresolvedReservation),
        OperationError::Fenced(FenceReason::ReservationUncertain),
        OperationError::Fenced(FenceReason::EffectUncertain),
        OperationError::Fenced(FenceReason::OutcomeUncertain),
        OperationError::InstallationMismatch,
        OperationError::GuardChanged,
        OperationError::AuthorityUnavailable,
        OperationError::CorrectionLimit,
        OperationError::ChargeLimit,
        OperationError::OperationLimit,
        OperationError::RecordLimit,
        OperationError::ReservationNotWritten,
        OperationError::ReservationUncertain,
        OperationError::ReservationReadback(ReadFailure::Unavailable),
        OperationError::EffectUncertain,
        OperationError::OutcomeUncertain,
        OperationError::OutcomeReadback(ReadFailure::Unavailable),
        OperationError::SettlementUnavailable,
        OperationError::OutcomeNotWritten,
    ];
    let operation_messages: [String; 21] =
        operation_errors.map(|error: OperationError| error.to_string());
    assert_eq!(
        operation_messages,
        [
            "clock journal operation refused: IdentityConflict",
            "clock journal operation refused: UnknownOutcome",
            "clock journal operation refused: Fenced(UnresolvedReservation)",
            "clock journal operation refused: Fenced(ReservationUncertain)",
            "clock journal operation refused: Fenced(EffectUncertain)",
            "clock journal operation refused: Fenced(OutcomeUncertain)",
            "clock journal operation refused: InstallationMismatch",
            "clock journal operation refused: GuardChanged",
            "clock journal operation refused: AuthorityUnavailable",
            "clock journal operation refused: CorrectionLimit",
            "clock journal operation refused: ChargeLimit",
            "clock journal operation refused: OperationLimit",
            "clock journal operation refused: RecordLimit",
            "clock journal operation refused: ReservationNotWritten",
            "clock journal operation refused: ReservationUncertain",
            "clock journal operation refused: ReservationReadback(Unavailable)",
            "clock journal operation refused: EffectUncertain",
            "clock journal operation refused: OutcomeUncertain",
            "clock journal operation refused: OutcomeReadback(Unavailable)",
            "clock journal operation refused: SettlementUnavailable",
            "clock journal operation refused: OutcomeNotWritten",
        ]
    );
}

/// Challenge raw field/range admission and nearby legitimate maximum values.
///
/// # Panics
/// Fails if checked construction accepts an invalid value or rejects a valid neighbor.
///
/// # Errors
/// Propagate unexpected rejection of checked valid fixtures.
#[test]
fn checked_values_reject_unknown_identity_and_unbounded_profiles() -> Result<(), Box<dyn Error>> {
    assert_eq!(InstallationId::new(0), Err(ValidationError));
    assert_eq!(OperationId::new(0), Err(ValidationError));
    for ticks in [0_i64, i64::MIN] {
        assert_eq!(Correction100ns::new(ticks), Err(ValidationError));
    }
    for ticks in [-i64::MAX, -1_i64, 1_i64, i64::MAX] {
        assert_eq!(Correction100ns::new(ticks)?.value(), ticks);
    }
    for epochs in [(0_u64, 1_u64, 1_u64), (1, 0, 1), (1, 1, 0)] {
        assert_eq!(guard(1, epochs.0, epochs.1, epochs.2), Err(ValidationError));
    }
    for limits in [
        (0_u64, 1_u64, 1_u32),
        (1, 0, 1),
        (2, 1, 1),
        (1, 1, 0),
        (1, 1, u32::MAX),
    ] {
        assert_eq!(
            JournalLimits::new(limits.0, limits.1, limits.2),
            Err(ValidationError)
        );
    }
    assert_eq!(
        JournalLimits::new(u64::MAX, u64::MAX, 1),
        Err(ValidationError)
    );
    let valid: JournalLimits = JournalLimits::new(1, u64::MAX, MAX_OPERATIONS)?;
    assert_eq!(valid.max_records(), 2_048);
    assert_eq!(
        guard(u64::MAX, u64::MAX, u64::MAX, u64::MAX)?.clock_epoch(),
        u64::MAX
    );
    Ok(())
}

/// Verify independent order, terminal replay, compatible restart and useful fresh work.
///
/// # Panics
/// Fails for an unexpected unwind, early acknowledgement, repeated effect,
/// refunded charge or blocked healthy work.
///
/// # Errors
/// Propagate unexpected valid construction/recovery failures.
#[test]
fn useful_commit_replays_across_restart_then_a_fresh_operation_succeeds()
-> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 4)?)?;
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let first: ClockOperation = request(1, 15, expected)?;
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    // Only this owner borrow is asserted unwind-safe, with ordinary callbacks.
    // A failed assertion ends the test before the possibly changed owner is reused.
    let first_execution: std::thread::Result<Result<Execution, OperationError>> = {
        let mut unwind_owner: std::panic::AssertUnwindSafe<
            &mut JournalOwner<MemoryStorage, Backend>,
        > = std::panic::AssertUnwindSafe(&mut owner);
        std::panic::catch_unwind(move || unwind_owner.execute(first))
    };
    assert!(first_execution.is_ok());
    if let Ok(result) = first_execution {
        assert_eq!(result, Ok(Execution::Committed(KnownOutcome::Applied)));
    }
    assert_eq!(
        *lab.trace.borrow(),
        vec![
            Event::Guard,
            Event::ReservationAttempt,
            Event::ReservationDurable,
            Event::Guard,
            Event::EffectAttempt,
            Event::OutcomeAttempt,
            Event::OutcomeDurable
        ]
    );
    let before: JournalStatus = owner.status();
    assert_eq!(
        owner.execute(first),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    assert_eq!(owner.status(), before);
    drop(owner);
    lab.simulated.borrow_mut().current = Err(AuthorityUnavailable);
    let reads_before: u32 = lab.simulated.borrow().guard_reads;
    // Recovery may inspect this concrete fixture, but must not unwind or query
    // effect authority. A caught failure ends the test without reopening it.
    let recovery: std::thread::Result<Result<JournalOwner<MemoryStorage, Backend>, RecoveryError>> = {
        let unwind_lab: std::panic::AssertUnwindSafe<&Lab> = std::panic::AssertUnwindSafe(&lab);
        std::panic::catch_unwind(move || unwind_lab.open())
    };
    assert!(recovery.is_ok());
    if let Ok(result) = recovery {
        let mut recovered: JournalOwner<MemoryStorage, Backend> = result?;
        assert_eq!(lab.simulated.borrow().guard_reads, reads_before);
        assert_eq!(
            recovered.execute(first),
            Ok(Execution::Replayed(KnownOutcome::Applied))
        );
        lab.simulated.borrow_mut().current = Ok(expected);
        assert_eq!(
            recovered.execute(request(2, -7, expected)?),
            Ok(Execution::Committed(KnownOutcome::Applied)),
        );
        assert_eq!(recovered.status().gross_charge_100ns(), 22);
        assert_eq!(recovered.status().operation_count(), 2);
        assert_eq!(recovered.status().record_count(), 4);
        assert_eq!(lab.simulated.borrow().applied, 2);
        assert_eq!(lab.simulated.borrow().clock_100ns, 8);
    }
    Ok(())
}

/// Refuse all changed content under a spent identity without losing useful history.
///
/// # Panics
/// Fails if a changed field repeats an effect or consumes extra allowance.
///
/// # Errors
/// Propagate unexpected checked construction/recovery failures.
#[test]
fn a_spent_identity_binds_every_content_field() -> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 100, 8)?)?;
    let original_guard: CurrentGuard = guard(1, 1, 1, 1)?;
    let original: ClockOperation = request(1, 10, original_guard)?;
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(
        owner.execute(original),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    let before: JournalStatus = owner.status();
    for changed in [
        request(1, -10, original_guard)?,
        request(1, 11, original_guard)?,
        request(1, 10, guard(2, 1, 1, 1)?)?,
        request(1, 10, guard(1, 2, 1, 1)?)?,
        request(1, 10, guard(1, 1, 2, 1)?)?,
        request(1, 10, guard(1, 1, 1, 2)?)?,
    ] {
        assert_eq!(
            owner.execute(changed),
            Err(OperationError::IdentityConflict)
        );
        assert_eq!(owner.status(), before);
    }
    assert_eq!(lab.simulated.borrow().attempts, vec![original]);
    assert_eq!(lab.stored.borrow().records.len(), 2);
    assert_eq!(
        owner.execute(request(2, 10, original_guard)?),
        Ok(Execution::Committed(KnownOutcome::Applied)),
    );
    Ok(())
}

/// Challenge stale current guards before any reservation, then admit current work.
///
/// # Panics
/// Fails if stale/unready input changes accounting, writes storage or calls an effect.
///
/// # Errors
/// Propagate unexpected valid fixture construction/recovery failures.
#[test]
fn admission_requires_current_installation_epochs_and_readiness() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for current in [
        Ok(guard(2, 1, 1, 1)?),
        Ok(guard(1, 2, 1, 1)?),
        Ok(guard(1, 1, 2, 1)?),
        Ok(guard(1, 1, 1, 2)?),
        Err(AuthorityUnavailable),
    ] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
        lab.simulated.borrow_mut().current = current;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        let before: JournalStatus = owner.status();
        let refusal: OperationError = match current {
            Ok(_) => OperationError::GuardChanged,
            Err(AuthorityUnavailable) => OperationError::AuthorityUnavailable,
        };
        assert_eq!(owner.execute(request(1, 10, expected)?), Err(refusal));
        assert_eq!(owner.status(), before);
        assert_eq!(lab.stored.borrow().records, Vec::<JournalRecord>::new());
        assert_eq!(
            lab.simulated.borrow().attempts,
            Vec::<ClockOperation>::new()
        );
        lab.simulated.borrow_mut().current = Ok(expected);
        assert_eq!(
            owner.execute(request(1, 10, expected)?),
            Ok(Execution::Committed(KnownOutcome::Applied)),
        );
    }
    Ok(())
}

/// Reject a fresh foreign installation before callbacks, preserving its unspent ID.
///
/// The empty journal belongs to installation one; the backend deliberately matches
/// the foreign request so a later guard mismatch cannot mask missing admission.
/// A current-installation neighbor with the same ID must still commit exactly once.
///
/// # Panics
/// Fails if rejection reads authority, writes storage, charges work or consumes the ID.
///
/// # Errors
/// Propagate unexpected checked fixture construction or recovery failures.
#[test]
fn fresh_foreign_installation_is_rejected_before_callbacks_without_spending_id()
-> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
    let current: CurrentGuard = guard(1, 1, 1, 1)?;
    let foreign: CurrentGuard = guard(2, 1, 1, 1)?;
    let foreign_operation: ClockOperation = request(1, 10, foreign)?;
    let current_operation: ClockOperation = request(1, 10, current)?;
    lab.simulated.borrow_mut().current = Ok(foreign);
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    let before: JournalStatus = owner.status();
    let header_before: JournalHeader = owner.header();
    assert_eq!(
        owner.execute(foreign_operation),
        Err(OperationError::InstallationMismatch)
    );
    assert_eq!(owner.status(), before);
    assert_eq!(owner.header(), header_before);
    assert_eq!(*lab.trace.borrow(), Vec::<Event>::new());
    assert_eq!(lab.stored.borrow().records, Vec::<JournalRecord>::new());
    assert_eq!(lab.stored.borrow().reads, vec![0]);
    assert_eq!(lab.simulated.borrow().guard_reads, 0);
    assert_eq!(
        lab.simulated.borrow().attempts,
        Vec::<ClockOperation>::new()
    );
    assert_eq!(lab.simulated.borrow().applied, 0);
    assert_eq!(lab.simulated.borrow().clock_100ns, 0);
    lab.simulated.borrow_mut().current = Ok(current);
    assert_eq!(
        owner.execute(current_operation),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    assert_eq!(owner.status().gross_charge_100ns(), 10);
    assert_eq!(owner.status().operation_count(), 1);
    assert_eq!(owner.status().record_count(), 2);
    assert_eq!(owner.status().fence(), None);
    assert_eq!(
        lab.stored.borrow().records,
        vec![
            JournalRecord::Reserved(current_operation),
            JournalRecord::Outcome {
                operation: current_operation,
                outcome: KnownOutcome::Applied,
            },
        ]
    );
    assert_eq!(lab.simulated.borrow().guard_reads, 2);
    assert_eq!(lab.simulated.borrow().attempts, vec![current_operation]);
    assert_eq!(lab.simulated.borrow().applied, 1);
    assert_eq!(lab.simulated.borrow().clock_100ns, 10);
    Ok(())
}

/// Invalidate each guard after reservation; durable no-effect must precede reuse.
///
/// # Panics
/// Fails if the second current check is skipped, a refusal is undurable or charged work is refunded.
///
/// # Errors
/// Propagate unexpected checked fixture/recovery failures.
#[test]
fn post_reservation_recheck_settles_no_effect_and_retains_gross_charge()
-> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for changed in [
        Ok(guard(2, 1, 1, 1)?),
        Ok(guard(1, 2, 1, 1)?),
        Ok(guard(1, 1, 2, 1)?),
        Ok(guard(1, 1, 1, 2)?),
        Err(AuthorityUnavailable),
    ] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
        lab.simulated.borrow_mut().guards = VecDeque::from([Ok(expected), changed]);
        let operation: ClockOperation = request(1, 10, expected)?;
        let reason: NoEffectReason = match changed {
            Ok(_) => NoEffectReason::GuardChanged,
            Err(AuthorityUnavailable) => NoEffectReason::AuthorityUnavailable,
        };
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Ok(Execution::Committed(KnownOutcome::NoEffect(reason))),
        );
        assert_eq!(
            *lab.trace.borrow(),
            vec![
                Event::Guard,
                Event::ReservationAttempt,
                Event::ReservationDurable,
                Event::Guard,
                Event::OutcomeAttempt,
                Event::OutcomeDurable
            ]
        );
        assert_eq!(
            lab.simulated.borrow().attempts,
            Vec::<ClockOperation>::new()
        );
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(owner.status().fence(), None);
        assert_eq!(
            owner.execute(operation),
            Ok(Execution::Replayed(KnownOutcome::NoEffect(reason))),
        );
        lab.simulated.borrow_mut().current = Ok(expected);
        assert_eq!(
            owner.execute(request(2, 5, expected)?),
            Ok(Execution::Committed(KnownOutcome::Applied)),
        );
        assert_eq!(owner.status().gross_charge_100ns(), 15);
        assert_eq!(lab.simulated.borrow().applied, 1);
    }
    Ok(())
}

/// Distinguish a proven no-write reservation from unknown persistence.
///
/// # Panics
/// Fails if definite refusal consumes identity/charge or if healthy retry is unusable.
///
/// # Errors
/// Propagate unexpected valid fixture construction/recovery failures.
#[test]
fn proven_reservation_no_write_preserves_prior_state_and_can_retry() -> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
    lab.stored.borrow_mut().writes.push_back(WriteMode::NoWrite);
    let operation: ClockOperation = request(1, 10, guard(1, 1, 1, 1)?)?;
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    let before: JournalStatus = owner.status();
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::ReservationNotWritten)
    );
    assert_eq!(owner.status(), before);
    assert_eq!(lab.stored.borrow().records, Vec::<JournalRecord>::new());
    assert_eq!(
        lab.simulated.borrow().attempts,
        Vec::<ClockOperation>::new()
    );
    assert_eq!(
        owner.execute(operation),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    assert_eq!(lab.simulated.borrow().applied, 1);
    Ok(())
}

/// Unknown reservation persistence never reaches effect and fences fresh work.
///
/// # Panics
/// Fails if uncertainty refunds charge, loses content identity or blocks older terminal replay.
///
/// # Errors
/// Propagate unexpected valid fixture construction/recovery failures.
#[test]
fn uncertain_reservation_fences_but_preserves_exact_historical_replay() -> Result<(), Box<dyn Error>>
{
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for mode in [WriteMode::UncertainAbsent, WriteMode::UncertainPresent] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 4)?)?;
        let old: ClockOperation = request(1, 5, expected)?;
        let pending: ClockOperation = request(2, 10, expected)?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(old),
            Ok(Execution::Committed(KnownOutcome::Applied))
        );
        lab.stored.borrow_mut().writes.push_back(mode);
        assert_eq!(
            owner.execute(pending),
            Err(OperationError::ReservationUncertain)
        );
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(owner.status().gross_charge_100ns(), 15);
        assert_eq!(
            owner.status().fence(),
            Some(FenceReason::ReservationUncertain)
        );
        assert_eq!(owner.execute(pending), Err(OperationError::UnknownOutcome));
        assert_eq!(
            owner.execute(request(2, 11, expected)?),
            Err(OperationError::IdentityConflict)
        );
        assert_eq!(
            owner.execute(request(3, 1, expected)?),
            Err(OperationError::Fenced(FenceReason::ReservationUncertain)),
        );
        assert_eq!(
            owner.execute(old),
            Ok(Execution::Replayed(KnownOutcome::Applied))
        );
        assert_eq!(lab.simulated.borrow().attempts, vec![old]);
        if mode == WriteMode::UncertainPresent {
            drop(owner);
            let mut recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
            assert_eq!(recovered.status().gross_charge_100ns(), 15);
            assert_eq!(
                recovered.status().fence(),
                Some(FenceReason::UnresolvedReservation)
            );
            assert_eq!(
                recovered.execute(pending),
                Err(OperationError::UnknownOutcome)
            );
            assert_eq!(
                recovered.execute(old),
                Ok(Execution::Replayed(KnownOutcome::Applied))
            );
            assert_eq!(lab.simulated.borrow().attempts, vec![old]);
        }
    }
    Ok(())
}

/// Restart must treat applied and unapplied uncertain effects identically.
///
/// # Panics
/// Fails if recovery consults effect truth, repeats the operation or refunds charge.
///
/// # Errors
/// Propagate unexpected fixture construction or recovery failures.
#[test]
fn recovery_never_uses_an_effect_oracle_to_clear_unknown_work() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for mode in [EffectMode::UncertainApplied, EffectMode::UncertainAbsent] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
        lab.simulated.borrow_mut().effects.push_back(mode);
        let operation: ClockOperation = request(1, -10, expected)?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::EffectUncertain)
        );
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(owner.status().fence(), Some(FenceReason::EffectUncertain));
        assert_eq!(
            lab.stored.borrow().records,
            vec![JournalRecord::Reserved(operation)]
        );
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::UnknownOutcome)
        );
        drop(owner);
        let reads_before: u32 = lab.simulated.borrow().guard_reads;
        let mut recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(lab.simulated.borrow().guard_reads, reads_before);
        assert_eq!(
            recovered.status().fence(),
            Some(FenceReason::UnresolvedReservation)
        );
        assert_eq!(recovered.status().gross_charge_100ns(), 10);
        assert_eq!(
            recovered.execute(operation),
            Err(OperationError::UnknownOutcome)
        );
        assert_eq!(
            recovered.execute(request(2, 1, expected)?),
            Err(OperationError::Fenced(FenceReason::UnresolvedReservation)),
        );
        assert_eq!(lab.simulated.borrow().attempts, vec![operation]);
        let expected_applied: u32 = u32::from(mode == EffectMode::UncertainApplied);
        assert_eq!(lab.simulated.borrow().applied, expected_applied);
    }
    Ok(())
}

/// A known applied effect cannot acknowledge success before durable outcome.
///
/// # Panics
/// Fails if owner memory supplies a replay before the barrier or restart repeats effect.
///
/// # Errors
/// Propagate unexpected checked fixture or recovery failures.
#[test]
fn outcome_failures_publish_no_success_and_recovery_uses_only_records() -> Result<(), Box<dyn Error>>
{
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for mode in [
        WriteMode::NoWrite,
        WriteMode::UncertainAbsent,
        WriteMode::UncertainPresent,
    ] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
        lab.stored.borrow_mut().writes = VecDeque::from([WriteMode::Durable, mode]);
        let operation: ClockOperation = request(1, 10, expected)?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::OutcomeUncertain)
        );
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::UnknownOutcome)
        );
        assert_eq!(owner.status().fence(), Some(FenceReason::OutcomeUncertain));
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(
            owner.execute(request(2, 1, expected)?),
            Err(OperationError::Fenced(FenceReason::OutcomeUncertain)),
        );
        assert_eq!(lab.simulated.borrow().applied, 1);
        assert!(!lab.trace.borrow().contains(&Event::OutcomeDurable));
        drop(owner);
        // This typed fixture supplies a successful recovery barrier for retained
        // complete records. The file-backed fixture separately qualifies that seam.
        let mut recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        if mode == WriteMode::UncertainPresent {
            assert_eq!(
                recovered.execute(operation),
                Ok(Execution::Replayed(KnownOutcome::Applied)),
            );
            assert_eq!(recovered.status().fence(), None);
            assert_eq!(
                recovered.execute(request(2, 1, expected)?),
                Ok(Execution::Committed(KnownOutcome::Applied)),
            );
            assert_eq!(lab.simulated.borrow().applied, 2);
        } else {
            assert_eq!(
                recovered.execute(operation),
                Err(OperationError::UnknownOutcome)
            );
            assert_eq!(
                recovered.status().fence(),
                Some(FenceReason::UnresolvedReservation)
            );
            assert_eq!(lab.simulated.borrow().applied, 1);
        }
        assert_eq!(lab.simulated.borrow().attempts.first(), Some(&operation));
    }
    Ok(())
}

/// Backend no-effect must be durable before admitting a fresh useful operation.
///
/// # Panics
/// Fails for refund, duplicate attempt, premature fence clearing or unusable neighbor.
///
/// # Errors
/// Propagate unexpected valid fixture construction/recovery failures.
#[test]
fn backend_no_effect_is_terminal_charged_and_replayable() -> Result<(), Box<dyn Error>> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
    lab.simulated
        .borrow_mut()
        .effects
        .push_back(EffectMode::NoEffect);
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let operation: ClockOperation = request(1, 10, expected)?;
    let outcome: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(owner.execute(operation), Ok(Execution::Committed(outcome)));
    assert_eq!(owner.execute(operation), Ok(Execution::Replayed(outcome)));
    assert_eq!(owner.status().gross_charge_100ns(), 10);
    assert_eq!(owner.status().fence(), None);
    assert_eq!(lab.simulated.borrow().applied, 0);
    assert_eq!(lab.simulated.borrow().attempts, vec![operation]);
    assert_eq!(
        owner.execute(request(2, -5, expected)?),
        Ok(Execution::Committed(KnownOutcome::Applied)),
    );
    assert_eq!(owner.status().gross_charge_100ns(), 15);
    assert_eq!(lab.simulated.borrow().clock_100ns, -5);
    Ok(())
}

/// A failed no-effect settlement cannot clear uncertainty, including on restart.
///
/// # Panics
/// Fails if private knowledge of no effect permits fresh work without durable result.
///
/// # Errors
/// Propagate unexpected valid fixture construction/recovery failures.
#[test]
fn failed_no_effect_settlement_remains_unknown_despite_private_truth() -> Result<(), Box<dyn Error>>
{
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    lab.simulated.borrow_mut().guards = VecDeque::from([Ok(expected), Err(AuthorityUnavailable)]);
    lab.stored.borrow_mut().writes = VecDeque::from([WriteMode::Durable, WriteMode::NoWrite]);
    let operation: ClockOperation = request(1, 10, expected)?;
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::OutcomeUncertain)
    );
    assert_eq!(
        lab.simulated.borrow().attempts,
        Vec::<ClockOperation>::new()
    );
    lab.simulated.borrow_mut().current = Ok(expected);
    assert_eq!(
        owner.execute(request(2, 1, expected)?),
        Err(OperationError::Fenced(FenceReason::OutcomeUncertain)),
    );
    drop(owner);
    let mut recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(
        recovered.execute(operation),
        Err(OperationError::UnknownOutcome)
    );
    assert_eq!(recovered.status().gross_charge_100ns(), 10);
    assert_eq!(
        recovered.execute(request(2, 1, expected)?),
        Err(OperationError::Fenced(FenceReason::UnresolvedReservation)),
    );
    assert_eq!(
        lab.simulated.borrow().attempts,
        Vec::<ClockOperation>::new()
    );
    Ok(())
}

/// Test gross charge independently of sign and checked overflow at u64 capacity.
///
/// # Panics
/// Fails if opposite signs refund authority, overflow wraps or refused input acts.
///
/// # Errors
/// Propagate unexpected checked fixture or recovery failures.
#[test]
fn opposite_signs_and_integer_overflow_cannot_replenish_allowance() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let lab: Lab = Lab::new(JournalLimits::new(10, 20, 3)?)?;
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    let first: ClockOperation = request(1, 10, expected)?;
    assert_eq!(
        owner.execute(first),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    assert_eq!(
        owner.execute(request(2, -10, expected)?),
        Ok(Execution::Committed(KnownOutcome::Applied)),
    );
    assert_eq!(lab.simulated.borrow().clock_100ns, 0);
    assert_eq!(owner.status().gross_charge_100ns(), 20);
    assert_eq!(
        owner.execute(request(3, 1, expected)?),
        Err(OperationError::ChargeLimit)
    );
    assert_eq!(
        owner.execute(first),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    let large: Lab = Lab::new(JournalLimits::new(9_223_372_036_854_775_807, u64::MAX, 3)?)?;
    let mut large_owner: JournalOwner<MemoryStorage, Backend> = large.open()?;
    for id in [1_u64, 2_u64] {
        assert_eq!(
            large_owner.execute(request(id, i64::MAX, expected)?),
            Ok(Execution::Committed(KnownOutcome::Applied)),
        );
    }
    assert_eq!(large_owner.status().gross_charge_100ns(), u64::MAX - 1);
    assert_eq!(
        large_owner.execute(request(3, 2, expected)?),
        Err(OperationError::ChargeLimit)
    );
    assert_eq!(large.simulated.borrow().applied, 2);
    assert_eq!(large.stored.borrow().records.len(), 4);
    Ok(())
}

/// Challenge corrupt order/full content through the real recovery reader.
///
/// # Panics
/// Fails if an impossible history grants authority or recovery queries the backend.
///
/// # Errors
/// Propagate unexpected valid fixture construction failures.
#[test]
fn recovery_refuses_duplicate_reordered_and_conflicting_history() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let first: ClockOperation = request(1, 5, expected)?;
    let second: ClockOperation = request(2, 5, expected)?;
    let changed: ClockOperation = request(1, 6, expected)?;
    let reservation: JournalRecord = JournalRecord::Reserved(first);
    let terminal: JournalRecord = JournalRecord::Outcome {
        operation: first,
        outcome: KnownOutcome::Applied,
    };
    let mismatched: JournalRecord = JournalRecord::Outcome {
        operation: second,
        outcome: KnownOutcome::Applied,
    };
    let altered: JournalRecord = JournalRecord::Outcome {
        operation: changed,
        outcome: KnownOutcome::Applied,
    };
    let conflicts: [Vec<JournalRecord>; 7] = [
        vec![terminal],
        vec![reservation, reservation],
        vec![reservation, JournalRecord::Reserved(second)],
        vec![reservation, mismatched],
        vec![reservation, altered],
        vec![reservation, terminal, terminal],
        vec![reservation, terminal, reservation],
    ];
    for records in conflicts {
        let lab: Lab = Lab::new(JournalLimits::new(10, 50, 4)?)?;
        lab.stored.borrow_mut().records = records;
        assert_eq!(lab.open().err(), Some(RecoveryError::InvalidSequence));
        assert_eq!(lab.simulated.borrow().guard_reads, 0);
        assert_eq!(
            lab.simulated.borrow().attempts,
            Vec::<ClockOperation>::new()
        );
    }
    let valid: Lab = Lab::new(JournalLimits::new(10, 50, 4)?)?;
    valid.stored.borrow_mut().records = vec![
        reservation,
        terminal,
        JournalRecord::Reserved(second),
        JournalRecord::Outcome {
            operation: second,
            outcome: KnownOutcome::NoEffect(NoEffectReason::BackendRejected),
        },
    ];
    let mut owner: JournalOwner<MemoryStorage, Backend> = valid.open()?;
    assert_eq!(owner.status().gross_charge_100ns(), 10);
    assert_eq!(
        owner.execute(first),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    assert_eq!(
        owner.execute(request(3, 5, expected)?),
        Ok(Execution::Committed(KnownOutcome::Applied)),
    );
    assert_eq!(valid.simulated.borrow().applied, 1);
    Ok(())
}

/// A correct header cannot admit a foreign reservation or rewrite it on refusal.
///
/// Recovery sees one structurally valid reservation under the enrolled header.
/// The current-installation neighbor must recover fully charged and pending,
/// without asking the backend or writing a fabricated terminal outcome.
///
/// # Panics
/// Fails if recovery ignores record identity, changes storage or consults the backend.
///
/// # Errors
/// Propagate unexpected checked fixture construction or valid recovery failures.
#[test]
fn recovery_rejects_foreign_reservation_under_current_installation_header()
-> Result<(), Box<dyn Error>> {
    let limits: JournalLimits = JournalLimits::new(20, 50, 3)?;
    let current: CurrentGuard = guard(1, 1, 1, 1)?;
    let header: JournalHeader = JournalHeader::new(current.installation(), limits)?;
    let foreign_operation: ClockOperation = request(1, 10, guard(2, 1, 1, 1)?)?;
    let foreign: Lab = Lab::new(limits)?;
    foreign.stored.borrow_mut().records = vec![JournalRecord::Reserved(foreign_operation)];
    assert_eq!(foreign.stored.borrow().header, Ok(header));
    assert_eq!(
        foreign.open().err(),
        Some(RecoveryError::InstallationMismatch)
    );
    assert_eq!(foreign.stored.borrow().header, Ok(header));
    assert_eq!(
        foreign.stored.borrow().records,
        vec![JournalRecord::Reserved(foreign_operation)]
    );
    assert_eq!(foreign.stored.borrow().reads, vec![0]);
    assert_eq!(*foreign.trace.borrow(), Vec::<Event>::new());
    assert_eq!(foreign.simulated.borrow().guard_reads, 0);
    assert_eq!(
        foreign.simulated.borrow().attempts,
        Vec::<ClockOperation>::new()
    );
    assert_eq!(foreign.simulated.borrow().applied, 0);
    assert_eq!(foreign.simulated.borrow().clock_100ns, 0);
    let current_operation: ClockOperation = request(1, 10, current)?;
    let healthy: Lab = Lab::new(limits)?;
    healthy.stored.borrow_mut().records = vec![JournalRecord::Reserved(current_operation)];
    let recovered: JournalOwner<MemoryStorage, Backend> = healthy.open()?;
    assert_eq!(recovered.header(), header);
    assert_eq!(recovered.status().gross_charge_100ns(), 10);
    assert_eq!(recovered.status().operation_count(), 1);
    assert_eq!(recovered.status().record_count(), 1);
    assert_eq!(
        recovered.status().fence(),
        Some(FenceReason::UnresolvedReservation)
    );
    assert_eq!(healthy.stored.borrow().header, Ok(header));
    assert_eq!(
        healthy.stored.borrow().records,
        vec![JournalRecord::Reserved(current_operation)]
    );
    assert_eq!(healthy.stored.borrow().reads, vec![0, 1]);
    assert_eq!(*healthy.trace.borrow(), Vec::<Event>::new());
    assert_eq!(healthy.simulated.borrow().guard_reads, 0);
    assert_eq!(
        healthy.simulated.borrow().attempts,
        Vec::<ClockOperation>::new()
    );
    assert_eq!(healthy.simulated.borrow().applied, 0);
    assert_eq!(healthy.simulated.borrow().clock_100ns, 0);
    Ok(())
}

/// Missing, unsupported, corrupt and wrong-installation state cannot become empty.
///
/// # Panics
/// Fails if mandatory-state failure creates usable authority or skips a corrupt tail.
///
/// # Errors
/// Propagate unexpected valid fixture construction failures.
#[test]
fn mandatory_state_failures_block_without_an_empty_reset() -> Result<(), Box<dyn Error>> {
    for failure in [
        ReadFailure::Missing,
        ReadFailure::Corrupt,
        ReadFailure::Unavailable,
        ReadFailure::Unsupported,
    ] {
        let lab: Lab = Lab::new(JournalLimits::new(10, 50, 4)?)?;
        lab.stored.borrow_mut().header = Err(failure);
        assert_eq!(lab.open().err(), Some(RecoveryError::Storage(failure)));
        assert_eq!(lab.stored.borrow().reads, Vec::<u32>::new());
        assert_eq!(lab.simulated.borrow().guard_reads, 0);
    }
    let wrong: Lab = Lab::new(JournalLimits::new(10, 50, 4)?)?;
    wrong.stored.borrow_mut().header = Ok(JournalHeader::new(
        InstallationId::new(2)?,
        JournalLimits::new(10, 50, 4)?,
    )?);
    assert_eq!(
        wrong.open().err(),
        Some(RecoveryError::InstallationMismatch)
    );
    assert_eq!(wrong.stored.borrow().reads, Vec::<u32>::new());
    let tail: Lab = Lab::new(JournalLimits::new(10, 50, 4)?)?;
    let operation: ClockOperation = request(1, 5, guard(1, 1, 1, 1)?)?;
    tail.stored.borrow_mut().records = vec![
        JournalRecord::Reserved(operation),
        JournalRecord::Outcome {
            operation,
            outcome: KnownOutcome::Applied,
        },
    ];
    tail.stored.borrow_mut().read_failure = Some((2, ReadFailure::Corrupt));
    assert_eq!(
        tail.open().err(),
        Some(RecoveryError::Storage(ReadFailure::Corrupt))
    );
    assert_eq!(tail.simulated.borrow().guard_reads, 0);
    assert_eq!(
        tail.simulated.borrow().attempts,
        Vec::<ClockOperation>::new()
    );
    let healthy: Lab = Lab::new(JournalLimits::new(10, 50, 4)?)?;
    let mut owner: JournalOwner<MemoryStorage, Backend> = healthy.open()?;
    assert_eq!(
        owner.execute(operation),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    Ok(())
}

/// Original stored budgets remain authoritative on recovery, including reserved slots.
///
/// # Panics
/// Fails if records above original allowances are admitted or saturated history is lost.
///
/// # Errors
/// Propagate unexpected checked fixture or recovery failures.
#[test]
fn recovered_history_cannot_exceed_original_header_allowances() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let excessive: Lab = Lab::new(JournalLimits::new(5, 10, 2)?)?;
    excessive.stored.borrow_mut().records = vec![JournalRecord::Reserved(request(1, 6, expected)?)];
    assert_eq!(
        excessive.open().err(),
        Some(RecoveryError::CapacityExceeded)
    );
    let first: ClockOperation = request(1, 5, expected)?;
    let second: ClockOperation = request(2, 5, expected)?;
    let gross: Lab = Lab::new(JournalLimits::new(5, 9, 2)?)?;
    gross.stored.borrow_mut().records = vec![
        JournalRecord::Reserved(first),
        JournalRecord::Outcome {
            operation: first,
            outcome: KnownOutcome::Applied,
        },
        JournalRecord::Reserved(second),
    ];
    assert_eq!(gross.open().err(), Some(RecoveryError::CapacityExceeded));
    let one: Lab = Lab::new(JournalLimits::new(5, 100, 1)?)?;
    let mut owner: JournalOwner<MemoryStorage, Backend> = one.open()?;
    assert_eq!(
        owner.execute(first),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    assert_eq!(owner.status().record_count(), 2);
    assert_eq!(owner.execute(second), Err(OperationError::OperationLimit));
    drop(owner);
    let mut recovered: JournalOwner<MemoryStorage, Backend> = one.open()?;
    assert_eq!(recovered.header().limits().max_operations(), 1);
    assert_eq!(
        recovered.execute(first),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    assert_eq!(
        recovered.execute(second),
        Err(OperationError::OperationLimit)
    );
    assert_eq!(one.simulated.borrow().applied, 1);
    drop(recovered);
    one.stored
        .borrow_mut()
        .records
        .push(JournalRecord::Reserved(second));
    assert_eq!(one.open().err(), Some(RecoveryError::CapacityExceeded));
    Ok(())
}

/// Exercise the admitted maximum with exact recovery work and usable old replay.
///
/// # Panics
/// Fails if the finite ceiling is exceeded, records are lost or replay calls an effect.
///
/// # Errors
/// Propagate unexpected checked construction/recovery failures.
#[test]
fn maximum_profile_has_bounded_recovery_and_truthful_saturation() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let lab: Lab = Lab::new(JournalLimits::new(
        1,
        u64::from(MAX_OPERATIONS) + 1,
        MAX_OPERATIONS,
    )?)?;
    for index in 1_u32..=MAX_OPERATIONS {
        let operation: ClockOperation = request(u64::from(index), 1, expected)?;
        lab.stored
            .borrow_mut()
            .records
            .push(JournalRecord::Reserved(operation));
        lab.stored
            .borrow_mut()
            .records
            .push(JournalRecord::Outcome {
                operation,
                outcome: KnownOutcome::Applied,
            });
    }
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(owner.status().operation_count(), MAX_OPERATIONS);
    assert_eq!(owner.status().record_count(), 2_048);
    assert_eq!(lab.stored.borrow().reads.len(), 2_049);
    assert_eq!(
        owner.execute(request(1, 1, expected)?),
        Ok(Execution::Replayed(KnownOutcome::Applied)),
    );
    assert_eq!(
        owner.execute(request(u64::from(MAX_OPERATIONS) + 1, 1, expected)?),
        Err(OperationError::OperationLimit),
    );
    assert_eq!(lab.simulated.borrow().guard_reads, 0);
    assert_eq!(
        lab.simulated.borrow().attempts,
        Vec::<ClockOperation>::new()
    );
    Ok(())
}

/// Script known results and repeated proven no-write refusals independently.
///
/// # Errors
/// Propagates checked fixture construction failures.
fn known_outcome_retry_lab(
    outcome: KnownOutcome,
    expected: CurrentGuard,
    changed: CurrentGuard,
) -> Result<Lab, ValidationError> {
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
    lab.stored.borrow_mut().writes = VecDeque::from([
        WriteMode::Durable,
        WriteMode::NoWrite,
        WriteMode::NoWrite,
        WriteMode::Durable,
    ]);
    match outcome {
        KnownOutcome::Applied => {}
        KnownOutcome::Rate(delivery) => {
            lab.simulated.borrow_mut().report = Some(EffectResult::Rate(delivery));
        }
        KnownOutcome::PartiallyApplied(partial) => {
            let achieved: Correction100ns = partial.achieved_for(Correction100ns::new(10)?)?;
            lab.simulated
                .borrow_mut()
                .effects
                .push_back(EffectMode::PartiallyApplied(achieved));
        }
        KnownOutcome::NoEffect(NoEffectReason::GuardChanged) => {
            lab.simulated.borrow_mut().guards = VecDeque::from([Ok(expected), Ok(changed)]);
        }
        KnownOutcome::NoEffect(NoEffectReason::AuthorityUnavailable) => {
            lab.simulated.borrow_mut().guards =
                VecDeque::from([Ok(expected), Err(AuthorityUnavailable)]);
        }
        KnownOutcome::NoEffect(NoEffectReason::BackendRejected) => {
            lab.simulated
                .borrow_mut()
                .effects
                .push_back(EffectMode::NoEffect);
        }
        KnownOutcome::NoEffect(NoEffectReason::ReservationNotAcknowledged) => {
            return Err(ValidationError);
        }
    }
    Ok(lab)
}

/// Retry preserves the original result, including each conclusively known refusal.
///
/// # Errors
/// Propagates checked fixture construction and recovery failures.
/// # Panics
/// Fails for another callback/effect/charge, premature replay or changed result.
#[test]
fn known_outcome_retry_is_one_append_without_authority_or_effect_callbacks()
-> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let changed: CurrentGuard = guard(1, 1, 2, 1)?;
    let partial: PartialCorrection100ns =
        PartialCorrection100ns::new(Correction100ns::new(10)?, Correction100ns::new(4)?)?;
    for (outcome, expected_movement) in [
        (KnownOutcome::Applied, 10_i128),
        (KnownOutcome::PartiallyApplied(partial), 4),
        (KnownOutcome::NoEffect(NoEffectReason::GuardChanged), 0),
        (
            KnownOutcome::NoEffect(NoEffectReason::AuthorityUnavailable),
            0,
        ),
        (KnownOutcome::NoEffect(NoEffectReason::BackendRejected), 0),
    ] {
        let lab: Lab = known_outcome_retry_lab(outcome, expected, changed)?;
        let operation: ClockOperation = request(1, 10, expected)?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::OutcomeUncertain)
        );
        let guard_reads: u32 = lab.simulated.borrow().guard_reads;
        let attempts: Vec<ClockOperation> = lab.simulated.borrow().attempts.clone();
        let applied: u32 = lab.simulated.borrow().applied;
        assert_eq!(lab.simulated.borrow().clock_100ns, expected_movement);
        lab.simulated.borrow_mut().current = Err(AuthorityUnavailable);
        lab.trace.borrow_mut().clear();
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::OutcomeNotWritten)
        );
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(owner.status().operation_count(), 1);
        assert_eq!(owner.status().record_count(), 1);
        assert_eq!(owner.status().fence(), Some(FenceReason::OutcomeUncertain));
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::UnknownOutcome)
        );
        assert_eq!(
            owner.retry_known_outcome(),
            Ok(Execution::Committed(outcome))
        );
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(owner.status().operation_count(), 1);
        assert_eq!(owner.status().record_count(), 2);
        assert_eq!(owner.status().fence(), None);
        assert_eq!(owner.execute(operation), Ok(Execution::Replayed(outcome)));
        assert_eq!(
            owner.execute(request(1, -10, expected)?),
            Err(OperationError::IdentityConflict)
        );
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(lab.simulated.borrow().guard_reads, guard_reads);
        assert_eq!(lab.simulated.borrow().attempts, attempts);
        assert_eq!(lab.simulated.borrow().applied, applied);
        assert_eq!(lab.simulated.borrow().clock_100ns, expected_movement);
        assert_eq!(
            *lab.trace.borrow(),
            vec![
                Event::OutcomeAttempt,
                Event::OutcomeAttempt,
                Event::OutcomeDurable
            ]
        );
        assert_eq!(
            lab.stored.borrow().records,
            vec![
                JournalRecord::Reserved(operation),
                JournalRecord::Outcome { operation, outcome },
            ]
        );
    }
    Ok(())
}

/// A later reservation settles into its reserved slot without changing earlier history.
///
/// # Errors
/// Propagates checked fixture construction and recovery failures.
/// # Panics
/// Fails for lost history, incorrect aggregate accounting, repeated callbacks/effects
/// or failure to settle the second operation at the original two-operation ceiling.
#[test]
fn known_outcome_retry_preserves_prior_history_and_uses_final_reserved_slot()
-> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let lab: Lab = Lab::new(JournalLimits::new(10, 20, 2)?)?;
    let first: ClockOperation = request(1, 10, expected)?;
    let second: ClockOperation = request(2, -5, expected)?;
    lab.stored.borrow_mut().writes = VecDeque::from([
        WriteMode::Durable,
        WriteMode::Durable,
        WriteMode::Durable,
        WriteMode::NoWrite,
        WriteMode::Durable,
    ]);
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(owner.header().limits().max_operations(), 2);
    assert_eq!(owner.header().limits().max_records(), 4);
    assert_eq!(
        owner.execute(first),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    assert_eq!(owner.execute(second), Err(OperationError::OutcomeUncertain));
    assert_eq!(owner.status().gross_charge_100ns(), 15);
    assert_eq!(owner.status().operation_count(), 2);
    assert_eq!(owner.status().record_count(), 3);
    assert_eq!(owner.status().fence(), Some(FenceReason::OutcomeUncertain));
    assert_eq!(lab.simulated.borrow().guard_reads, 4);
    assert_eq!(lab.simulated.borrow().attempts, vec![first, second]);
    assert_eq!(lab.simulated.borrow().applied, 2);
    assert_eq!(lab.simulated.borrow().clock_100ns, 5);
    assert_eq!(
        lab.stored.borrow().records,
        vec![
            JournalRecord::Reserved(first),
            JournalRecord::Outcome {
                operation: first,
                outcome: KnownOutcome::Applied,
            },
            JournalRecord::Reserved(second),
        ]
    );
    assert_eq!(
        owner.execute(first),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    assert_eq!(owner.execute(second), Err(OperationError::UnknownOutcome));
    lab.simulated.borrow_mut().current = Err(AuthorityUnavailable);
    lab.trace.borrow_mut().clear();
    assert_eq!(
        owner.retry_known_outcome(),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    assert_eq!(owner.status().gross_charge_100ns(), 15);
    assert_eq!(owner.status().operation_count(), 2);
    assert_eq!(owner.status().record_count(), 4);
    assert_eq!(owner.status().fence(), None);
    assert_eq!(
        owner.execute(first),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    assert_eq!(
        owner.execute(second),
        Ok(Execution::Replayed(KnownOutcome::Applied))
    );
    assert_eq!(lab.simulated.borrow().guard_reads, 4);
    assert_eq!(lab.simulated.borrow().attempts, vec![first, second]);
    assert_eq!(lab.simulated.borrow().applied, 2);
    assert_eq!(lab.simulated.borrow().clock_100ns, 5);
    assert_eq!(
        *lab.trace.borrow(),
        vec![Event::OutcomeAttempt, Event::OutcomeDurable]
    );
    assert_eq!(
        lab.stored.borrow().records,
        vec![
            JournalRecord::Reserved(first),
            JournalRecord::Outcome {
                operation: first,
                outcome: KnownOutcome::Applied,
            },
            JournalRecord::Reserved(second),
            JournalRecord::Outcome {
                operation: second,
                outcome: KnownOutcome::Applied,
            },
        ]
    );
    Ok(())
}

/// Historical settlement never substitutes for fresh authorization of later work.
///
/// # Errors
/// Propagates checked fixture construction and recovery failures.
/// # Panics
/// Fails if settlement authorizes a stale/unready operation or blocks valid new work.
#[test]
fn settled_known_outcome_requires_new_current_authority_for_next_operation()
-> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let changed: CurrentGuard = guard(1, 1, 2, 1)?;
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
    lab.stored.borrow_mut().writes = VecDeque::from([WriteMode::Durable, WriteMode::NoWrite]);
    let operation: ClockOperation = request(1, 10, expected)?;
    let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(
        owner.execute(operation),
        Err(OperationError::OutcomeUncertain)
    );
    lab.simulated.borrow_mut().current = Err(AuthorityUnavailable);
    assert_eq!(
        owner.retry_known_outcome(),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    assert_eq!(lab.simulated.borrow().guard_reads, 2);
    assert_eq!(
        owner.execute(request(2, 5, expected)?),
        Err(OperationError::AuthorityUnavailable)
    );
    lab.simulated.borrow_mut().current = Ok(changed);
    assert_eq!(
        owner.execute(request(2, 5, expected)?),
        Err(OperationError::GuardChanged)
    );
    assert_eq!(
        owner.execute(request(2, 5, changed)?),
        Ok(Execution::Committed(KnownOutcome::Applied))
    );
    assert_eq!(owner.status().gross_charge_100ns(), 15);
    assert_eq!(owner.status().operation_count(), 2);
    assert_eq!(owner.status().record_count(), 4);
    assert_eq!(lab.simulated.borrow().applied, 2);
    assert_eq!(
        lab.simulated.borrow().attempts,
        vec![operation, request(2, 5, changed)?]
    );
    Ok(())
}

/// Settlement uses the last pre-reserved slot even at exact charge/operation limits.
///
/// # Errors
/// Propagates checked fixture construction and recovery failures.
/// # Panics
/// Fails if settlement recharges or admits another operation beyond original limits.
#[test]
fn known_outcome_retry_uses_reserved_capacity_at_exact_limits() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for (limits, refusal) in [
        (JournalLimits::new(10, 10, 2)?, OperationError::ChargeLimit),
        (
            JournalLimits::new(10, 20, 1)?,
            OperationError::OperationLimit,
        ),
    ] {
        let lab: Lab = Lab::new(limits)?;
        lab.stored.borrow_mut().writes = VecDeque::from([WriteMode::Durable, WriteMode::NoWrite]);
        let operation: ClockOperation = request(1, -10, expected)?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::OutcomeUncertain)
        );
        assert_eq!(owner.status().record_count(), 1);
        assert_eq!(
            owner.retry_known_outcome(),
            Ok(Execution::Committed(KnownOutcome::Applied))
        );
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(owner.status().operation_count(), 1);
        assert_eq!(owner.status().record_count(), 2);
        assert_eq!(owner.status().fence(), None);
        assert_eq!(owner.execute(request(2, 1, expected)?), Err(refusal));
        assert_eq!(lab.simulated.borrow().applied, 1);
        assert_eq!(lab.simulated.borrow().clock_100ns, -10);
        assert_eq!(lab.stored.borrow().records.len(), 2);
    }
    Ok(())
}

/// An uncertain or unwinding retry consumes eligibility before storage entry.
///
/// # Errors
/// Propagates checked fixture construction and recovery failures.
/// # Panics
/// Fails if another append or effect is possible after uncertain completion.
#[test]
fn known_outcome_retry_uncertainty_and_unwind_never_duplicate_append() -> Result<(), Box<dyn Error>>
{
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for mode in [
        WriteMode::UncertainAbsent,
        WriteMode::UncertainPresent,
        WriteMode::PanicAbsent,
        WriteMode::PanicDurable,
    ] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
        lab.stored.borrow_mut().writes =
            VecDeque::from([WriteMode::Durable, WriteMode::NoWrite, mode]);
        let operation: ClockOperation = request(1, 10, expected)?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::OutcomeUncertain)
        );
        lab.trace.borrow_mut().clear();
        let mut unwind_owner: std::panic::AssertUnwindSafe<
            &mut JournalOwner<MemoryStorage, Backend>,
        > = std::panic::AssertUnwindSafe(&mut owner);
        let result: std::thread::Result<Result<Execution, OperationError>> =
            std::panic::catch_unwind(move || unwind_owner.retry_known_outcome());
        if matches!(mode, WriteMode::PanicAbsent | WriteMode::PanicDurable) {
            let marker: Option<&&str> = match &result {
                Err(payload) => payload.downcast_ref::<&str>(),
                Ok(_) => None,
            };
            assert_eq!(marker, Some(&"CLOCK_JOURNAL_UNWIND_CONTROL"));
        } else {
            assert!(matches!(result, Ok(Err(OperationError::OutcomeUncertain))));
        }
        drop(result);
        let trace: Vec<Event> = lab.trace.borrow().clone();
        let expected_trace: Vec<Event> = if mode == WriteMode::PanicDurable {
            vec![Event::OutcomeAttempt, Event::OutcomeDurable]
        } else {
            vec![Event::OutcomeAttempt]
        };
        assert_eq!(trace, expected_trace);
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(*lab.trace.borrow(), trace);
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(owner.status().operation_count(), 1);
        assert_eq!(owner.status().record_count(), 2);
        assert_eq!(owner.status().fence(), Some(FenceReason::OutcomeUncertain));
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::UnknownOutcome)
        );
        assert_eq!(
            owner.execute(request(2, 1, expected)?),
            Err(OperationError::Fenced(FenceReason::OutcomeUncertain))
        );
        assert_eq!(lab.simulated.borrow().guard_reads, 2);
        assert_eq!(lab.simulated.borrow().applied, 1);
        assert_eq!(lab.simulated.borrow().attempts, vec![operation]);
        drop(owner);
        let mut recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            recovered.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        if matches!(mode, WriteMode::UncertainPresent | WriteMode::PanicDurable) {
            assert_eq!(
                recovered.execute(operation),
                Ok(Execution::Replayed(KnownOutcome::Applied))
            );
        } else {
            assert_eq!(
                recovered.execute(operation),
                Err(OperationError::UnknownOutcome)
            );
        }
        assert_eq!(*lab.trace.borrow(), trace);
    }
    Ok(())
}

/// Neither fresh/recovered state nor a merely uncertain result supplies knowledge.
///
/// # Errors
/// Propagates checked fixture construction and recovery failures.
/// # Panics
/// Fails if unavailable settlement calls storage/backend or restart retains eligibility.
#[test]
fn known_outcome_retry_is_unavailable_without_live_proven_no_write() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for mode in [
        WriteMode::NoWrite,
        WriteMode::UncertainAbsent,
        WriteMode::UncertainPresent,
    ] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
        let operation: ClockOperation = request(1, 10, expected)?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert!(lab.trace.borrow().is_empty());
        lab.stored.borrow_mut().writes = VecDeque::from([WriteMode::Durable, mode]);
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::OutcomeUncertain)
        );
        let trace: Vec<Event> = lab.trace.borrow().clone();
        if mode != WriteMode::NoWrite {
            assert_eq!(
                owner.retry_known_outcome(),
                Err(OperationError::SettlementUnavailable)
            );
            assert_eq!(*lab.trace.borrow(), trace);
        }
        drop(owner);
        let mut recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            recovered.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(*lab.trace.borrow(), trace);
        assert_eq!(recovered.status().gross_charge_100ns(), 10);
        assert_eq!(recovered.status().operation_count(), 1);
        assert_eq!(lab.simulated.borrow().applied, 1);
    }
    Ok(())
}

/// A smaller signed result is durable, while an inadmissible effect report
/// retains the original charged unknown attempt without attempting it again.
/// # Errors
/// Propagates valid checked fixture setup and recovery failures.
/// # Panics
/// Fails if partial bounds, historical quantity, fence or actual effects differ.
#[test]
fn partial_effect_admission_retains_charge_and_refuses_invalid_reports()
-> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    for sign in [-1_i64, 1] {
        let requested: Correction100ns = Correction100ns::new(sign * 10)?;
        let actual: Correction100ns = Correction100ns::new(sign * 4)?;
        let admitted: PartialCorrection100ns = PartialCorrection100ns::new(requested, actual)?;
        assert_eq!(admitted.achieved_for(requested), Ok(actual));
        assert_eq!(
            admitted.achieved_for(Correction100ns::new(sign * 11)?),
            Err(ValidationError)
        );
        let expected_outcome: KnownOutcome = KnownOutcome::PartiallyApplied(admitted);
        let operation: ClockOperation = request(1, requested.value(), expected)?;
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
        lab.simulated
            .borrow_mut()
            .effects
            .push_back(EffectMode::PartiallyApplied(actual));
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Ok(Execution::Committed(expected_outcome))
        );
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(owner.status().record_count(), 2);
        assert_eq!(owner.status().fence(), None);
        assert_eq!(lab.simulated.borrow().clock_100ns, i128::from(sign * 4));
        assert_eq!(lab.simulated.borrow().applied, 1);
        assert_eq!(
            lab.stored.borrow().records,
            [
                JournalRecord::Reserved(operation),
                JournalRecord::Outcome {
                    operation,
                    outcome: expected_outcome
                }
            ]
        );
        drop(owner);
        let mut reopened: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            reopened.execute(operation),
            Ok(Execution::Replayed(expected_outcome))
        );
        assert_eq!(reopened.status().gross_charge_100ns(), 10);
        assert_eq!(lab.simulated.borrow().clock_100ns, i128::from(sign * 4));
        assert_eq!(lab.simulated.borrow().applied, 1);
        for ticks in [sign * 10, sign * 11, -sign * 4] {
            let wrong: Correction100ns = Correction100ns::new(ticks)?;
            assert_eq!(
                PartialCorrection100ns::new(requested, wrong),
                Err(ValidationError)
            );
            let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
            lab.simulated
                .borrow_mut()
                .effects
                .push_back(EffectMode::PartiallyApplied(wrong));
            let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
            assert_eq!(
                owner.execute(operation),
                Err(OperationError::EffectUncertain)
            );
            assert_eq!(owner.status().gross_charge_100ns(), 10);
            assert_eq!(owner.status().record_count(), 1);
            assert_eq!(owner.status().fence(), Some(FenceReason::EffectUncertain));
            assert_eq!(
                owner.execute(operation),
                Err(OperationError::UnknownOutcome)
            );
            assert_eq!(
                owner.execute(request(2, 1, expected)?),
                Err(OperationError::Fenced(FenceReason::EffectUncertain))
            );
            assert_eq!(
                lab.stored.borrow().records,
                [JournalRecord::Reserved(operation)]
            );
            assert_eq!(lab.simulated.borrow().clock_100ns, i128::from(ticks));
            assert_eq!(lab.simulated.borrow().applied, 1);
            drop(owner);
            let mut reopened: JournalOwner<MemoryStorage, Backend> = lab.open()?;
            assert_eq!(
                reopened.status().fence(),
                Some(FenceReason::UnresolvedReservation)
            );
            assert_eq!(reopened.status().gross_charge_100ns(), 10);
            assert_eq!(
                reopened.execute(operation),
                Err(OperationError::UnknownOutcome)
            );
            assert_eq!(lab.simulated.borrow().applied, 1);
        }
    }
    Ok(())
}

/// External typed storage cannot bind a valid partial record to another request.
/// # Errors
/// Propagates checked construction or unexpected recovery failure.
/// # Panics
/// Fails if a mismatched typed outcome can settle or renew an operation.
#[test]
fn recovered_partial_requires_original_requested_quantity() -> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let operation: ClockOperation = request(1, 10, expected)?;
    let actual: Correction100ns = Correction100ns::new(4)?;
    let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
    let foreign: PartialCorrection100ns =
        PartialCorrection100ns::new(Correction100ns::new(8)?, actual)?;
    let wrong: JournalRecord = JournalRecord::Outcome {
        operation,
        outcome: KnownOutcome::PartiallyApplied(foreign),
    };
    lab.stored.borrow_mut().records = vec![JournalRecord::Reserved(operation), wrong];
    assert!(matches!(lab.open(), Err(RecoveryError::InvalidSequence)));
    assert_eq!(
        lab.stored.borrow().records,
        [JournalRecord::Reserved(operation), wrong]
    );
    assert_eq!(lab.simulated.borrow().guard_reads, 0);
    assert_eq!(lab.simulated.borrow().applied, 0);
    let partial: PartialCorrection100ns =
        PartialCorrection100ns::new(operation.step_correction()?, actual)?;
    let healthy: KnownOutcome = KnownOutcome::PartiallyApplied(partial);
    lab.stored.borrow_mut().records = vec![
        JournalRecord::Reserved(operation),
        JournalRecord::Outcome {
            operation,
            outcome: healthy,
        },
    ];
    let mut recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
    assert_eq!(recovered.status().gross_charge_100ns(), 10);
    assert_eq!(
        recovered.execute(operation),
        Ok(Execution::Replayed(healthy))
    );
    assert_eq!(lab.simulated.borrow().guard_reads, 0);
    assert_eq!(lab.simulated.borrow().applied, 0);
    Ok(())
}

/// Same-owner readback checks the original partial outcome without new callbacks.
/// # Errors
/// Propagates checked setup and owner recovery failures.
/// # Panics
/// Fails if another valid partial amount can acknowledge the original observation.
#[test]
fn partial_outcome_readback_rejects_changed_actual_without_backend_or_append()
-> Result<(), Box<dyn Error>> {
    let expected: CurrentGuard = guard(1, 1, 1, 1)?;
    let operation: ClockOperation = request(1, 10, expected)?;
    let achieved: Correction100ns = Correction100ns::new(4)?;
    let original: KnownOutcome = KnownOutcome::PartiallyApplied(PartialCorrection100ns::new(
        operation.step_correction()?,
        achieved,
    )?);
    let changed: KnownOutcome = KnownOutcome::PartiallyApplied(PartialCorrection100ns::new(
        operation.step_correction()?,
        Correction100ns::new(5)?,
    )?);
    for (stored_outcome, outcome, fence) in [
        (original, Ok(Execution::Replayed(original)), None),
        (
            changed,
            Err(OperationError::OutcomeReadback(ReadFailure::Corrupt)),
            Some(FenceReason::OutcomeUncertain),
        ),
    ] {
        let lab: Lab = Lab::new(JournalLimits::new(20, 50, 3)?)?;
        lab.stored.borrow_mut().writes =
            VecDeque::from([WriteMode::Durable, WriteMode::UncertainPresent]);
        lab.simulated
            .borrow_mut()
            .effects
            .push_back(EffectMode::PartiallyApplied(achieved));
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::OutcomeUncertain)
        );
        assert_eq!(
            lab.stored.borrow().records,
            [
                JournalRecord::Reserved(operation),
                JournalRecord::Outcome {
                    operation,
                    outcome: original
                }
            ]
        );
        lab.stored.borrow_mut().records[1] = JournalRecord::Outcome {
            operation,
            outcome: stored_outcome,
        };
        let guards: u32 = lab.simulated.borrow().guard_reads;
        let records: Vec<JournalRecord> = lab.stored.borrow().records.clone();
        lab.simulated.borrow_mut().current = Err(AuthorityUnavailable);
        lab.trace.borrow_mut().clear();
        assert_eq!(owner.reconcile_uncertain_outcome(), outcome);
        assert_eq!(owner.status().gross_charge_100ns(), 10);
        assert_eq!(owner.status().operation_count(), 1);
        assert_eq!(owner.status().record_count(), 2);
        assert_eq!(owner.status().fence(), fence);
        assert_eq!(
            owner.reconcile_uncertain_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::SettlementUnavailable)
        );
        if fence.is_some() {
            assert_eq!(
                owner.execute(operation),
                Err(OperationError::UnknownOutcome)
            );
        } else {
            assert_eq!(owner.execute(operation), Ok(Execution::Replayed(original)));
        }
        assert_eq!(*lab.trace.borrow(), [Event::OutcomeReadback]);
        assert_eq!(lab.stored.borrow().records, records);
        assert_eq!(lab.simulated.borrow().guard_reads, guards);
        assert_eq!(lab.simulated.borrow().attempts, [operation]);
        assert_eq!(lab.simulated.borrow().clock_100ns, 4);
        assert_eq!(lab.simulated.borrow().applied, 1);
    }
    Ok(())
}

/// Observe rate admission, report matching and historical lookup through the
/// same public owner as steps. The backend supplies claims, never a native clock.
mod rates {
    use super::{Backend, EffectResult, Event, Lab, MemoryStorage, guard, request};
    use std::error::Error;
    use windows_platform::clock_journal::{
        ActiveRateSpan, ClockChange, ClockOperation, Correction100ns, Execution, FenceReason,
        JournalLimits, JournalOwner, JournalRecord, KnownOutcome, MonotonicRateSpan,
        NoEffectReason, OperationError, OperationId, RateDelivery, RateInterval, RecoveryError,
        ValidationError,
    };

    /// Build two independent laboratory spans without reading a clock.
    /// # Errors
    /// Propagate invalid spans or rates.
    fn interval(
        active: (u64, u64),
        monotonic: (u64, u64),
        aggregate: f64,
        baseline: f64,
    ) -> Result<RateInterval, ValidationError> {
        RateInterval::new(
            ActiveRateSpan::new(active.0, active.1)?,
            MonotonicRateSpan::new(monotonic.0, monotonic.1)?,
            aggregate,
            baseline,
        )
    }

    /// Use the fixture's original four authority labels.
    /// # Errors
    /// Propagate structural rejection before reserving work.
    fn rate(id: u64, terms: RateInterval) -> Result<ClockOperation, ValidationError> {
        ClockOperation::rate(OperationId::new(id)?, guard(1, 1, 1, 1)?, terms)
    }

    /// The last observed ends in each clock domain, rather than the unused
    /// reservation tails or a later step, constrain a newly issued interval.
    /// # Errors
    /// Propagate checked setup, validation or journal errors.
    /// # Panics
    /// Panic if a stale clock is ignored, a new epoch is compared to the old
    /// one, or rejection touches authority, storage or the effect backend.
    #[test]
    fn rate_starts_follow_both_actual_ends_within_their_epoch() -> Result<(), Box<dyn Error>> {
        let first: ClockOperation = rate(1, interval((7, 1007), (19, 2020), 0.5, 0.125)?)?;
        let actual: RateInterval = interval((7, 507), (19, 1519), 0.25, 0.125)?;
        let delivered: RateDelivery = RateDelivery::new(first, actual)?;
        let lab: Lab = Lab::new(JournalLimits::new(5, 20, 4)?)?;
        lab.simulated.borrow_mut().report = Some(EffectResult::Rate(delivered));
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(first),
            Ok(Execution::Committed(KnownOutcome::Rate(delivered)))
        );
        let step: ClockOperation = request(2, 1, guard(1, 1, 1, 1)?)?;
        assert_eq!(
            owner.execute(step),
            Ok(Execution::Committed(KnownOutcome::Applied))
        );
        drop(owner);
        let snapshot: Vec<JournalRecord> = lab.stored.borrow().records.clone();
        for (active, monotonic) in [(506, 1519), (507, 1518)] {
            let mut reopened: JournalOwner<MemoryStorage, Backend> = lab.open()?;
            let stale: ClockOperation = ClockOperation::rate(
                OperationId::new(3)?,
                guard(1, 2, 3, 1)?,
                interval((active, 777), (monotonic, 1751), -0.25, 0.0)?,
            )?;
            lab.simulated.borrow_mut().current = Ok(stale.expected_guard());
            lab.trace.borrow_mut().clear();
            assert_eq!(
                reopened.execute(stale),
                Err(OperationError::OverlappingRate)
            );
            assert!(lab.trace.borrow().is_empty());
            assert_eq!(lab.stored.borrow().records, snapshot);
            assert_eq!(reopened.status().gross_charge_100ns(), 6);
            drop(reopened);
            lab.stored
                .borrow_mut()
                .records
                .push(JournalRecord::Reserved(stale));
            assert!(matches!(lab.open(), Err(RecoveryError::InvalidSequence)));
            lab.stored.borrow_mut().records.clone_from(&snapshot);
        }
        // Cancellation released both unused tails. Equality is admissible.
        let fresh: RateInterval = interval((507, 777), (1519, 1751), -0.25, 0.0)?;
        let next: ClockOperation =
            ClockOperation::rate(OperationId::new(3)?, guard(1, 2, 3, 1)?, fresh)?;
        let report: RateDelivery = RateDelivery::new(next, fresh)?;
        lab.simulated.borrow_mut().report = Some(EffectResult::Rate(report));
        assert_eq!(
            lab.open()?.execute(next),
            Ok(Execution::Committed(KnownOutcome::Rate(report)))
        );
        let rebound: ClockOperation =
            ClockOperation::rate(OperationId::new(4)?, guard(1, 2, 3, 2)?, actual)?;
        lab.simulated.borrow_mut().current = Ok(rebound.expected_guard());
        let later: RateDelivery = RateDelivery::new(rebound, actual)?;
        lab.simulated.borrow_mut().report = Some(EffectResult::Rate(later));
        assert_eq!(
            lab.open()?.execute(rebound),
            Ok(Execution::Committed(KnownOutcome::Rate(later)))
        );
        let last: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(last.status().gross_charge_100ns(), 9);
        assert_eq!(last.status().record_count(), 8);
        assert_eq!(
            lab.simulated.borrow().attempts,
            [first, step, next, rebound]
        );
        Ok(())
    }

    /// The stable component can be signed zero. A zero aggregate cannot be charged.
    /// # Errors
    /// Propagate unexpected construction failure.
    /// # Panics
    /// Fails on an accepted invalid value or a changed bit pattern.
    #[test]
    fn rejects_unsupported_components_and_retains_exact_bits() -> Result<(), Box<dyn Error>> {
        let active: (u64, u64) = (0, u64::MAX);
        let elapsed: (u64, u64) = (91, 92);
        for bad in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            1.0,
            -1.0,
            1.5,
            f64::from_bits(1),
            -f64::from_bits(1),
            f64::MIN_POSITIVE.next_down(),
        ] {
            assert_eq!(interval(active, elapsed, bad, 0.0), Err(ValidationError));
            assert_eq!(interval(active, elapsed, 0.25, bad), Err(ValidationError));
        }
        for bad in [(1, 1), (4, 3), (u64::MAX, u64::MAX)] {
            assert_eq!(interval(bad, elapsed, 0.25, 0.0), Err(ValidationError));
            assert_eq!(interval(active, bad, 0.25, 0.0), Err(ValidationError));
        }
        for zero in [-0.0_f64, 0.0] {
            assert_eq!(interval(active, elapsed, zero, 0.25), Err(ValidationError));
            let terms: RateInterval = interval(active, elapsed, -f64::MIN_POSITIVE, zero)?;
            assert_eq!(terms.active().endpoints_ns(), active);
            assert_eq!(terms.monotonic().endpoints_ns(), elapsed);
            assert_eq!(terms.aggregate().to_bits(), (-f64::MIN_POSITIVE).to_bits());
            assert_eq!(terms.baseline().to_bits(), zero.to_bits());
            assert_eq!(rate(1, terms)?.change(), ClockChange::Rate(terms));
            assert_eq!(rate(1, terms)?.step_correction(), Err(ValidationError));
        }
        Ok(())
    }

    /// Compare exact independently calculated tick ceilings with real reservations.
    /// The binary64 value called 0.1 is just above 1/10, even when floating
    /// multiplication rounds the product to an apparent whole tick.
    /// # Errors
    /// Propagate setup or unexpected public-owner refusal.
    /// # Panics
    /// Fails on a rounded-down charge, refund or unexpected effect.
    #[test]
    fn charges_the_full_active_aggregate_outward_once() -> Result<(), Box<dyn Error>> {
        for (duration, magnitude, expected) in [
            (1, f64::MIN_POSITIVE, 1),
            (199, 0.5, 1),
            (200, 0.5, 1),
            (201, 0.5, 2),
            (1_000, 0.1_f64.next_down(), 1),
            (1_000, 0.1, 2),
            (900_719_925_474_099_201, 0.5, 4_503_599_627_370_497),
            (u64::MAX, 1.0_f64.next_down(), 184_467_440_737_095_496),
        ] {
            for value in [magnitude, -magnitude] {
                let operation: ClockOperation =
                    rate(1, interval((0, duration), (9, 10), value, -0.125)?)?;
                let lab: Lab = Lab::new(JournalLimits::new(expected, expected, 2)?)?;
                let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
                let refusal: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
                assert_eq!(owner.execute(operation), Ok(Execution::Committed(refusal)));
                assert_eq!(owner.status().gross_charge_100ns(), expected);
                assert_eq!(
                    owner.execute(request(2, -1, guard(1, 1, 1, 1)?)?),
                    Err(OperationError::ChargeLimit)
                );
                assert_eq!(lab.simulated.borrow().attempts, [operation]);
                drop(owner);
                let recovered: JournalOwner<MemoryStorage, Backend> = lab.open()?;
                assert_eq!(
                    recovered.replay(operation),
                    Ok(Some(Execution::Replayed(refusal)))
                );
                assert_eq!(recovered.status().gross_charge_100ns(), expected);
                if expected > 1 {
                    let short: Lab = Lab::new(JournalLimits::new(expected - 1, expected, 1)?)?;
                    assert_eq!(
                        short.open()?.execute(operation),
                        Err(OperationError::CorrectionLimit)
                    );
                    assert!(short.trace.borrow().is_empty());
                    assert_eq!(short.stored.borrow().records, Vec::<JournalRecord>::new());
                }
            }
        }
        Ok(())
    }

    /// Challenge starts and upper bounds independently, including a changed
    /// baseline at valid actual delivery. Both starts must match exactly.
    /// # Errors
    /// Propagate refusal of valid neighbors.
    /// # Panics
    /// Fails on a mismatched rate, operation or clock span.
    #[test]
    fn pairs_only_the_reserved_interval_and_direction() -> Result<(), Box<dyn Error>> {
        let active: (u64, u64) = (7, 1007);
        let elapsed: (u64, u64) = (19, 2020);
        let step: ClockOperation = request(1, 5, guard(1, 1, 1, 1)?)?;
        for value in [0.5_f64, -0.5] {
            let terms: RateInterval = interval(active, elapsed, value, 0.125)?;
            let operation: ClockOperation = rate(1, terms)?;
            for wrong in [
                interval((6, 1007), elapsed, value, 0.125)?,
                interval((8, 1007), elapsed, value, 0.125)?,
                interval(active, (18, 2020), value, 0.125)?,
                interval(active, (20, 2020), value, 0.125)?,
                interval((7, 1008), elapsed, value, 0.125)?,
                interval(active, (19, 2021), value, 0.125)?,
                interval(active, elapsed, -value, 0.125)?,
                interval(active, elapsed, value.signum() * 0.5_f64.next_up(), 0.125)?,
            ] {
                assert_eq!(RateDelivery::new(operation, wrong), Err(ValidationError));
            }
            assert_eq!(RateDelivery::new(step, terms), Err(ValidationError));
            let full: RateDelivery = RateDelivery::new(operation, terms)?;
            assert!(full.completed());
            let actual: RateInterval = interval((7, 1006), elapsed, value / 2.0, 0.25)?;
            let cut: RateDelivery = RateDelivery::new(operation, actual)?;
            assert!(!cut.completed());
            assert_eq!(cut.achieved_for(operation), Ok(actual));
            assert_eq!(cut.achieved_for(rate(2, terms)?), Err(ValidationError));
            assert_eq!(
                KnownOutcome::Rate(cut).applied_correction_for(Correction100ns::new(5)?),
                Err(ValidationError)
            );
        }
        Ok(())
    }

    /// An original repetition, absent identity or altered term cannot cause a
    /// fresh execution from the restart query, even with an available backend.
    /// # Errors
    /// Propagate setup and reopen failures.
    /// # Panics
    /// Fails on a changed result, trace or reservation accounting.
    #[test]
    fn lookup_preserves_the_complete_original_request_without_acting() -> Result<(), Box<dyn Error>>
    {
        let original: RateInterval = interval((7, 1007), (19, 2020), -0.5, -0.0)?;
        let operation: ClockOperation = rate(1, original)?;
        let actual: RateInterval = interval((7, 507), (19, 2019), -0.25, 0.125)?;
        let delivery: RateDelivery = RateDelivery::new(operation, actual)?;
        let lab: Lab = Lab::new(JournalLimits::new(5, 10, 2)?)?;
        lab.simulated.borrow_mut().report = Some(EffectResult::Rate(delivery));
        let outcome: KnownOutcome = KnownOutcome::Rate(delivery);
        assert_eq!(
            lab.open()?.execute(operation),
            Ok(Execution::Committed(outcome))
        );
        assert_eq!(
            *lab.trace.borrow(),
            [
                Event::Guard,
                Event::ReservationAttempt,
                Event::ReservationDurable,
                Event::Guard,
                Event::EffectAttempt,
                Event::OutcomeAttempt,
                Event::OutcomeDurable
            ]
        );
        lab.trace.borrow_mut().clear();
        let owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        let other: ClockOperation = rate(2, original)?;
        assert_eq!(owner.replay(other), Ok(None));
        for conflict in [
            request(1, -5, guard(1, 1, 1, 1)?)?,
            rate(1, interval((7, 1007), (19, 2020), -0.5, 0.0)?)?,
            rate(1, interval((7, 1007), (19, 2020), 0.5, -0.0)?)?,
            rate(1, interval((8, 1008), (19, 2020), -0.5, -0.0)?)?,
            rate(1, interval((7, 1007), (19, 2021), -0.5, -0.0)?)?,
        ] {
            assert_eq!(
                owner.replay(conflict),
                Err(OperationError::IdentityConflict)
            );
        }
        assert_eq!(
            owner.replay(operation),
            Ok(Some(Execution::Replayed(outcome)))
        );
        assert_eq!(owner.status().gross_charge_100ns(), 5);
        assert_eq!(owner.status().record_count(), 2);
        assert_eq!(lab.simulated.borrow().attempts, [operation]);
        assert!(lab.trace.borrow().is_empty());
        Ok(())
    }

    /// A proven failed append retries only the original delivery even when
    /// current authority has since gone away.
    /// # Errors
    /// Propagate valid preparation, reservation and replay failures.
    /// # Panics
    /// Fails on repeated execution or a changed retry result.
    #[test]
    fn persists_the_same_observation_after_a_proven_no_write() -> Result<(), Box<dyn Error>> {
        let operation: ClockOperation = rate(1, interval((7, 1007), (19, 2020), -0.5, 0.0)?)?;
        let actual: RateInterval = interval((7, 807), (19, 2020), -0.25, -0.125)?;
        let outcome: KnownOutcome = KnownOutcome::Rate(RateDelivery::new(operation, actual)?);
        let lab: Lab = super::known_outcome_retry_lab(
            outcome,
            operation.expected_guard(),
            guard(1, 1, 2, 1)?,
        )?;
        let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
        assert_eq!(
            owner.execute(operation),
            Err(OperationError::OutcomeUncertain)
        );
        lab.simulated.borrow_mut().current = Err(super::AuthorityUnavailable);
        lab.trace.borrow_mut().clear();
        assert_eq!(owner.replay(operation), Err(OperationError::UnknownOutcome));
        assert_eq!(
            owner.retry_known_outcome(),
            Err(OperationError::OutcomeNotWritten)
        );
        assert_eq!(owner.replay(operation), Err(OperationError::UnknownOutcome));
        assert_eq!(
            owner.retry_known_outcome(),
            Ok(Execution::Committed(outcome))
        );
        assert_eq!(
            owner.replay(operation),
            Ok(Some(Execution::Replayed(outcome)))
        );
        assert_eq!(owner.status().gross_charge_100ns(), 5);
        assert_eq!(owner.status().record_count(), 2);
        assert_eq!(owner.status().fence(), None);
        assert_eq!(
            *lab.trace.borrow(),
            [
                Event::OutcomeAttempt,
                Event::OutcomeAttempt,
                Event::OutcomeDurable
            ]
        );
        assert_eq!(lab.simulated.borrow().attempts, [operation]);
        Ok(())
    }

    /// Contradictory backend reports cannot grant a terminal result. Reject the
    /// same contradictions if returned by a typed storage adapter at restart.
    /// # Errors
    /// Propagate valid fixture setup and recovery failures.
    /// # Panics
    /// Fails if a contradictory report clears the reservation fence.
    #[test]
    fn foreign_or_cross_mode_reports_keep_the_fence() -> Result<(), Box<dyn Error>> {
        let terms: RateInterval = interval((7, 1007), (19, 2020), 0.5, 0.0)?;
        let operation: ClockOperation = rate(1, terms)?;
        let step: ClockOperation = request(1, 5, guard(1, 1, 1, 1)?)?;
        let foreign: RateDelivery = RateDelivery::new(rate(2, terms)?, terms)?;
        let piece: Correction100ns = Correction100ns::new(2)?;
        let partial: super::PartialCorrection100ns =
            super::PartialCorrection100ns::new(step.step_correction()?, piece)?;
        for (reserved, report, outcome) in [
            (operation, EffectResult::Applied, KnownOutcome::Applied),
            (
                operation,
                EffectResult::PartiallyApplied(piece),
                KnownOutcome::PartiallyApplied(partial),
            ),
            (
                operation,
                EffectResult::Rate(foreign),
                KnownOutcome::Rate(foreign),
            ),
            (
                step,
                EffectResult::Rate(foreign),
                KnownOutcome::Rate(foreign),
            ),
        ] {
            let lab: Lab = Lab::new(JournalLimits::new(5, 10, 2)?)?;
            lab.simulated.borrow_mut().report = Some(report);
            let mut owner: JournalOwner<MemoryStorage, Backend> = lab.open()?;
            assert_eq!(
                owner.execute(reserved),
                Err(OperationError::EffectUncertain)
            );
            assert_eq!(owner.status().fence(), Some(FenceReason::EffectUncertain));
            assert_eq!(owner.status().gross_charge_100ns(), 5);
            assert_eq!(owner.replay(reserved), Err(OperationError::UnknownOutcome));
            drop(owner);
            let pending: JournalOwner<MemoryStorage, Backend> = lab.open()?;
            assert_eq!(
                pending.replay(reserved),
                Err(OperationError::UnknownOutcome)
            );
            assert_eq!(
                pending.status().fence(),
                Some(FenceReason::UnresolvedReservation)
            );
            assert_eq!(
                lab.stored.borrow().records,
                [JournalRecord::Reserved(reserved)]
            );
            drop(pending);
            lab.stored
                .borrow_mut()
                .records
                .push(JournalRecord::Outcome {
                    operation: reserved,
                    outcome,
                });
            assert!(matches!(lab.open(), Err(RecoveryError::InvalidSequence)));
            assert_eq!(lab.simulated.borrow().attempts, [reserved]);
        }
        Ok(())
    }
}
