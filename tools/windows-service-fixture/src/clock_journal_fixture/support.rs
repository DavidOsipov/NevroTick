// SPDX-License-Identifier: GPL-2.0-only
//! Bounded laboratory ownership and an independent simulated-effect recorder.

use std::{
    cell::Cell,
    fs::{self, File, OpenOptions},
    io::{Read as _, Write as _},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use windows_platform::clock_journal::{
    AuthorityUnavailable, ClockOperation, Correction100ns, CurrentAuthority, CurrentGuard,
    EffectAttempt, EffectResult, InstallationId, JournalHeader, JournalLimits, JournalOwner,
    OperationId, RateDelivery, RateInterval,
};

use super::storage::{LabFile, StoreError};

/// Maximum independent simulated effects retained by one bounded case.
const MAX_EFFECTS: usize = 8;
/// Exact independent trace width: operation identity and signed 100 ns amount.
const EFFECT_BYTES: usize = 16;
/// Tag, identity, two observed time pairs and two signed rate bit patterns.
/// None of the three supported row counts can be mistaken for a step trace.
const RATE_BYTES: usize = 57;
/// Allow the three movements on a recovered residual while keeping the
/// existing eight-row step limit. The two formats never share a trace.
const RATE_TRACE_BYTES: usize = 3 * RATE_BYTES;
/// Maximum bytes for a trace of simulated steps.
const TRACE_BYTES: usize = MAX_EFFECTS * EFFECT_BYTES;
/// Collision-resistant within one process; create-new rejects external collisions.
static NEXT_LAB: AtomicU64 = AtomicU64::new(1);

/// Redacted harness failures, separate from an observed product refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TestError {
    /// The filesystem harness could not create, inspect or release owned files.
    Io,
    /// A fixture constant failed the actual domain constructor.
    Construction,
    /// File storage refused a required healthy fixture step.
    Store(StoreError),
    /// The portable owner refused a required healthy recovery step.
    Recovery,
    /// The portable owner refused a required healthy execution step.
    Execution,
    /// A child exited before the selected seam or could not be controlled.
    Child,
    /// An unexpected child exit retains its observed optional exit code.
    ChildExited(Option<i32>),
    /// The finite child seam deadline expired, so the fault was not reached.
    Deadline,
    /// Fixture observer bytes differ from their fixed independent format.
    Trace,
}

impl From<StoreError> for TestError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

/// One disposable directory, owned only by this case and its tracked child.
pub(super) struct Lab {
    /// Case-specific path under the admitted runner's temporary directory.
    root: PathBuf,
    /// Whether successful explicit cleanup already removed the directory.
    cleaned: bool,
}

impl Lab {
    /// Create one unique directory; never reuse or clear an existing name.
    ///
    /// # Errors
    /// Returns `TestError::Io` if creating the fresh case directory fails,
    /// including when its generated name already exists.
    pub(super) fn new() -> Result<Self, TestError> {
        let sequence: u64 = NEXT_LAB.fetch_add(1, Ordering::Relaxed);
        let path: PathBuf = std::env::temp_dir().join(format!(
            "nevrotick-s33-journal-{}-{sequence}",
            std::process::id(),
        ));
        fs::create_dir(&path).map_err(|_| TestError::Io)?;
        Ok(Self {
            root: path,
            cleaned: false,
        })
    }

    /// Borrow the exact owned directory for a tracked worker environment.
    pub(super) fn root(&self) -> &Path {
        &self.root
    }

    /// Select the fixed journal filename; no payload controls its destination.
    pub(super) fn journal(&self) -> PathBuf {
        self.root.join("journal.bin")
    }

    /// Select the independent simulated-effect trace filename.
    pub(super) fn trace(&self) -> PathBuf {
        self.root.join("effect.trace")
    }

    /// Remove the case directory after owned journal and child handles are closed.
    ///
    /// # Errors
    /// Returns `TestError::Io` if removing the owned directory fails. On that
    /// path, `Drop` still attempts its best-effort fallback cleanup.
    pub(super) fn finish(mut self) -> Result<(), TestError> {
        fs::remove_dir_all(&self.root).map_err(|_| TestError::Io)?;
        self.cleaned = true;
        Ok(())
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        // Best-effort fallback after a failing assertion; successful cases call
        // finish explicitly and observe its result before reporting success.
        if !self.cleaned && fs::remove_dir_all(&self.root).is_err() {
            eprintln!("S3.3 fixture directory fallback cleanup failed");
        }
    }
}

/// Fresh authority/effect behavior selected by the laboratory caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BackendPlan {
    /// All current-guard reads agree, and one admitted effect is observed.
    Stable,
    /// The second current-guard read observes a different policy generation.
    GuardChanges,
    /// The second current-guard read cannot establish current authority.
    AuthorityLost,
    /// A reached backend call establishes that no effect occurred.
    Reject,
    /// The trace observes an effect, but the backend reports an unknown outcome.
    EffectUncertain,
    /// Independently specified actual movement, distinct from the fixture request.
    PartiallyApplied(Correction100ns),
    /// A single observation, consumed at entry even on rejection.
    Rate(RateInterval),
}

/// Read-only observation of entry into a single-threaded fixture backend.
/// Counts refused calls too, even if the trace cannot accept another record.
pub(super) struct AttemptCount(Rc<Cell<u8>>);

impl AttemptCount {
    /// Distinguish zero, one and repeated entries. Saturate above 255.
    #[must_use]
    pub(super) fn get(&self) -> u8 {
        self.0.get()
    }
}

/// Independent effect recorder implementing only the core's effect boundary.
///
/// The handle is opened append-only. It cannot read its own trace, and its
/// `current_guard` never consults that trace. Only the test oracle reads effects.
#[must_use]
pub(super) struct SimulatedBackend {
    /// Append-only independent observation sink, never passed to recovery.
    trace: File,
    /// Current authority supplied separately by this invocation's lab owner.
    guard: CurrentGuard,
    /// Explicit neighbor used to test a guard change after reservation.
    changed_guard: CurrentGuard,
    /// Number of live guard calls in this invocation, with checked increment.
    reads: u8,
    /// Independent of outcomes, storage and the append-only trace.
    calls: Rc<Cell<u8>>,
    /// One finite fixture behavior.
    plan: BackendPlan,
    /// Optional process-cut callback after an observed, synchronized effect.
    after_effect: Option<fn() -> Result<(), TestError>>,
}

impl SimulatedBackend {
    /// Create an absent trace or append to an existing trace under case custody.
    ///
    /// # Errors
    /// Returns `TestError::Io` if opening the append-only trace fails, or
    /// `TestError::Construction` if the next policy epoch overflows or its
    /// guard fails checked construction. Trace creation can precede refusal.
    pub(super) fn open(
        path: &Path,
        guard: CurrentGuard,
        plan: BackendPlan,
    ) -> Result<Self, TestError> {
        let trace: File = OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .map_err(|_| TestError::Io)?;
        let policy_epoch: u64 = guard
            .policy_epoch()
            .checked_add(1)
            .ok_or(TestError::Construction)?;
        let changed_guard: CurrentGuard = CurrentGuard::new(
            guard.installation(),
            guard.ownership_epoch(),
            policy_epoch,
            guard.clock_epoch(),
        )
        .map_err(|_| TestError::Construction)?;
        Ok(Self {
            trace,
            guard,
            changed_guard,
            reads: 0,
            calls: Rc::new(Cell::new(0)),
            plan,
            after_effect: None,
        })
    }

    /// Keep only the entry count observable after the journal takes the backend.
    #[must_use]
    pub(super) fn attempts(&self) -> AttemptCount {
        AttemptCount(Rc::clone(&self.calls))
    }

    /// Pause a tracked child only after the independent effect actually persists.
    pub(super) fn with_after_effect(mut self, observer: fn() -> Result<(), TestError>) -> Self {
        self.after_effect = Some(observer);
        self
    }

    /// Append one whole simulated observation to this lab's homogeneous trace.
    /// Decline a mixed or full trace before acting. Any uncertain write, flush
    /// or post-effect observation instead leaves the reservation unresolved.
    fn record(&mut self, row: &[u8], known: EffectResult) -> EffectResult {
        let Ok(metadata) = self.trace.metadata() else {
            return EffectResult::Uncertain;
        };
        let Ok(length) = usize::try_from(metadata.len()) else {
            return EffectResult::NoEffect;
        };
        let capacity: usize = match row.len() {
            EFFECT_BYTES => TRACE_BYTES,
            RATE_BYTES => RATE_TRACE_BYTES,
            _ => return EffectResult::NoEffect,
        };
        if !length.is_multiple_of(row.len()) || length > capacity - row.len() {
            return EffectResult::NoEffect;
        }
        if self.trace.write_all(row).is_err() || self.trace.sync_all().is_err() {
            return EffectResult::Uncertain;
        }
        if let Some(observer) = self.after_effect
            && observer().is_err()
        {
            return EffectResult::Uncertain;
        }
        known
    }
}

impl CurrentAuthority for SimulatedBackend {
    fn current_guard(&mut self) -> Result<CurrentGuard, AuthorityUnavailable> {
        self.reads = self.reads.checked_add(1).ok_or(AuthorityUnavailable)?;
        match self.plan {
            BackendPlan::GuardChanges if self.reads >= 2 => Ok(self.changed_guard),
            BackendPlan::AuthorityLost if self.reads >= 2 => Err(AuthorityUnavailable),
            _ => Ok(self.guard),
        }
    }

    fn apply_once(&mut self, attempt: EffectAttempt) -> EffectResult {
        self.calls.set(self.calls.get().saturating_add(1));
        let operation: ClockOperation = attempt.operation();
        let id: [u8; 8] = operation.id().value().to_le_bytes();
        if let BackendPlan::Rate(actual) = self.plan {
            self.plan = BackendPlan::Reject;
            // Both starts are independent scripted readings at effect entry.
            // No simulated movement has happened if either check fails.
            let Ok(delivery) = RateDelivery::new(operation, actual) else {
                return EffectResult::NoEffect;
            };
            let (a0, a1): (u64, u64) = actual.active().endpoints_ns();
            let (m0, m1): (u64, u64) = actual.monotonic().endpoints_ns();
            let mut row: [u8; RATE_BYTES] = [0; RATE_BYTES];
            row[0] = 4;
            row[1..9].copy_from_slice(&id);
            row[9..17].copy_from_slice(&a0.to_le_bytes());
            row[17..25].copy_from_slice(&m0.to_le_bytes());
            row[25..33].copy_from_slice(&a1.to_le_bytes());
            row[33..41].copy_from_slice(&m1.to_le_bytes());
            row[41..49].copy_from_slice(&actual.aggregate().to_bits().to_le_bytes());
            row[49..].copy_from_slice(&actual.baseline().to_bits().to_le_bytes());
            return self.record(&row, EffectResult::Rate(delivery));
        }
        let Ok(requested) = operation.step_correction() else {
            return EffectResult::NoEffect;
        };
        let (achieved, result): (Correction100ns, EffectResult) = match self.plan {
            BackendPlan::PartiallyApplied(actual) => {
                (actual, EffectResult::PartiallyApplied(actual))
            }
            BackendPlan::EffectUncertain => (requested, EffectResult::Uncertain),
            BackendPlan::Stable | BackendPlan::GuardChanges | BackendPlan::AuthorityLost => {
                (requested, EffectResult::Applied)
            }
            BackendPlan::Reject | BackendPlan::Rate(_) => return EffectResult::NoEffect,
        };
        let mut bytes: [u8; EFFECT_BYTES] = [0; EFFECT_BYTES];
        bytes[..8].copy_from_slice(&id);
        bytes[8..].copy_from_slice(&achieved.value().to_le_bytes());
        self.record(&bytes, result)
    }
}

/// Independently read the single observed rate effect for this lab. The test
/// supplies an expected identity and both clock windows. Never used to recover.
/// # Errors
/// Return `Io` on failed I/O, or `Trace` on absent, extra or mismatched evidence.
pub(super) fn check_rate_trace(
    path: &Path,
    id: OperationId,
    expected: RateInterval,
) -> Result<(), TestError> {
    check_rate_history(path, &[(id, expected)])
}

/// Compare the complete ordered trace, including any earlier known movement.
/// A proven refusal can leave an empty trace or just the preceding delivery.
/// # Errors
/// Reject absent, out-of-order, excessive or partial rows and any I/O failure.
pub(super) fn check_rate_history(
    path: &Path,
    expected: &[(OperationId, RateInterval)],
) -> Result<(), TestError> {
    let size: usize = expected
        .len()
        .checked_mul(RATE_BYTES)
        .ok_or(TestError::Trace)?;
    if size > RATE_TRACE_BYTES {
        return Err(TestError::Trace);
    }
    let mut file: File = File::open(path).map_err(|_| TestError::Io)?;
    let length: u64 = file.metadata().map_err(|_| TestError::Io)?.len();
    if length != u64::try_from(size).map_err(|_| TestError::Trace)? {
        return Err(TestError::Trace);
    }
    for &(id, interval) in expected {
        let mut bytes: [u8; RATE_BYTES] = [0; RATE_BYTES];
        file.read_exact(&mut bytes).map_err(|_| TestError::Io)?;
        check_rate_row(&bytes, id, interval)?;
    }
    Ok(())
}

/// Read the independent tag and little-endian words without the journal codec.
/// # Errors
/// Refuse a wrong tag, ordinal, clock interval or rate bit pattern.
fn check_rate_row(
    bytes: &[u8; RATE_BYTES],
    id: OperationId,
    expected: RateInterval,
) -> Result<(), TestError> {
    let (active_start, active_end): (u64, u64) = expected.active().endpoints_ns();
    let (monotonic_start, monotonic_end): (u64, u64) = expected.monotonic().endpoints_ns();
    let fields: [u64; 7] = [
        id.value(),
        active_start,
        monotonic_start,
        active_end,
        monotonic_end,
        expected.aggregate().to_bits(),
        expected.baseline().to_bits(),
    ];
    let (words, extra): (&[[u8; 8]], &[u8]) = bytes[1..].as_chunks::<8>();
    if bytes[0] != 4
        || !extra.is_empty()
        || !words.iter().copied().map(u64::from_le_bytes).eq(fields)
    {
        return Err(TestError::Trace);
    }
    Ok(())
}

/// Read the independent raw effect trace only from test assertions.
///
/// Expected IDs and signed movements are authored as literal case expectations,
/// not recomputed by the product journal or by its formatter/recovery reader.
///
/// # Errors
/// Returns `TestError::Io` for trace open, metadata or read failure, and
/// `TestError::Trace` for excessive length, invalid 16-byte framing or failed
/// observer length/row conversion.
pub(super) fn observed_effects(path: &Path) -> Result<Vec<(u64, i64)>, TestError> {
    let mut file: File = File::open(path).map_err(|_| TestError::Io)?;
    let length: u64 = file.metadata().map_err(|_| TestError::Io)?.len();
    let maximum: u64 = u64::try_from(TRACE_BYTES).map_err(|_| TestError::Trace)?;
    if length > maximum || !length.is_multiple_of(16) {
        return Err(TestError::Trace);
    }
    let length: usize = usize::try_from(length).map_err(|_| TestError::Trace)?;
    let mut bytes: [u8; TRACE_BYTES] = [0; TRACE_BYTES];
    file.read_exact(&mut bytes[..length])
        .map_err(|_| TestError::Io)?;
    let (rows, remainder): (&[[u8; EFFECT_BYTES]], &[u8]) =
        bytes[..length].as_chunks::<EFFECT_BYTES>();
    if !remainder.is_empty() {
        return Err(TestError::Trace);
    }
    let mut result: Vec<(u64, i64)> = Vec::with_capacity(MAX_EFFECTS);
    for row in rows {
        let (identity, correction): (&[u8], &[u8]) = row.split_at(8);
        let identity: [u8; 8] = identity.try_into().map_err(|_| TestError::Trace)?;
        let correction: [u8; 8] = correction.try_into().map_err(|_| TestError::Trace)?;
        result.push((u64::from_le_bytes(identity), i64::from_le_bytes(correction)));
    }
    Ok(result)
}

/// Independent, explicit laboratory installation identity.
///
/// # Errors
/// Returns `TestError::Construction` if the domain constructor refuses the
/// fixed laboratory installation identity.
pub(super) fn installation() -> Result<InstallationId, TestError> {
    InstallationId::new(41).map_err(|_| TestError::Construction)
}

/// Independently supplied fresh guards; no field is loaded from the journal.
///
/// # Errors
/// Returns `TestError::Construction` if the fixed installation identity or
/// explicit ownership, policy and clock epochs fail checked construction.
pub(super) fn current_guard() -> Result<CurrentGuard, TestError> {
    CurrentGuard::new(installation()?, 7, 11, 13).map_err(|_| TestError::Construction)
}

/// Laboratory limits with room for four bounded operations and their outcomes.
///
/// # Errors
/// Returns `TestError::Construction` if the supplied operation cap or fixed
/// allowance/installation values fail the limits or header constructors.
pub(super) fn header(operations: u32) -> Result<JournalHeader, TestError> {
    let limits: JournalLimits =
        JournalLimits::new(100, 400, operations).map_err(|_| TestError::Construction)?;
    JournalHeader::new(installation()?, limits).map_err(|_| TestError::Construction)
}

/// Construct the exact requested operation through all production constructors.
///
/// # Errors
/// Returns `TestError::Construction` for a zero operation identity, zero or
/// minimum signed correction, or failure to construct the fixed current guard
/// and its bound operation.
pub(super) fn operation(id: u64, correction: i64) -> Result<ClockOperation, TestError> {
    ClockOperation::new(
        OperationId::new(id).map_err(|_| TestError::Construction)?,
        current_guard()?,
        Correction100ns::new(correction).map_err(|_| TestError::Construction)?,
    )
    .map_err(|_| TestError::Construction)
}

/// Compose the real file adapter and independent backend through the real owner.
///
/// # Errors
/// Propagates `TestError::Io` or `TestError::Construction` from trace/guard setup;
/// returns `TestError::Recovery` when the owner refuses the persisted header or
/// record history. Opening the trace can precede a recovery refusal.
pub(super) fn owner(
    storage: LabFile,
    trace: &Path,
    plan: BackendPlan,
) -> Result<JournalOwner<LabFile, SimulatedBackend>, TestError> {
    let backend: SimulatedBackend = SimulatedBackend::open(trace, current_guard()?, plan)?;
    JournalOwner::recover(storage, backend, installation()?).map_err(|_| TestError::Recovery)
}
