// SPDX-License-Identifier: GPL-2.0-only
//! Real process termination at four persistence/effect seams, prepared as source.
//!
//! One parent owns one worker at a time and observes its actual exit before
//! reopening or cleanup. Five seconds to reach a seam and two seconds to observe
//! termination are test-profile deadlines, not product bounds. Standard blocking
//! I/O does not guarantee finite wall time; the admitted Sandbox runner still
//! owns an outer timeout and cleanup. Workers spawn no descendants or services.

use std::{
    fs::{File, OpenOptions},
    io::{Read as _, Write as _},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus},
    thread,
    time::{Duration, Instant},
};

use windows_platform::clock_journal::{
    Execution, FenceReason, JournalOwner, JournalRecord, KnownOutcome, OperationError, WriteFailure,
};

use super::{
    BackendPlan, Lab, LabFile, SimulatedBackend, StoreError, TestError, assert_status,
    current_guard, header, installation, observed_effects, operation, owner,
};

/// The worker acts only on the parent's explicitly supplied case directory.
const ROOT_ENV: &str = "NEVROTICK_S33_JOURNAL_LAB_ROOT";
/// Select one finite, closed worker behavior.
const CASE_ENV: &str = "NEVROTICK_S33_JOURNAL_LAB_CASE";
/// Exact entry point in the same admitted fixture test executable.
const WORKER_TEST: &str = "clock_journal_fixture::tests::process::journal_child_worker";
/// Finite deadline for the seam or ordinary healthy completion.
const SEAM_DEADLINE: Duration = Duration::from_secs(5);
/// Parent polling deadline after requested termination.
const EXIT_DEADLINE: Duration = Duration::from_secs(2);
/// Polling cadence; no retry or repair campaign is hidden here.
const POLL: Duration = Duration::from_millis(10);
/// Return an error if the parent never terminates the selected worker.
const CHILD_PAUSE: Duration = Duration::from_secs(10);

/// Closed scenario set; no arbitrary command or injected code is admitted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Case {
    /// After durable reservation, before any effect.
    Reservation,
    /// After observed effect, before outcome persistence.
    Effect,
    /// After outcome sync, before the owner receives completion.
    Outcome,
    /// After owner completion, before emitting the reply.
    Reply,
    /// Complete one operation and its reply normally.
    Healthy,
    /// Challenge the parent's live file lock from another process.
    LockProbe,
    /// Reach a durable marker, then exit normally with a libtest error.
    HarnessFailure,
}

impl Case {
    /// Fixed environment spelling, also used in the seam marker.
    const fn name(self) -> &'static str {
        match self {
            Self::Reservation => "reservation",
            Self::Effect => "effect",
            Self::Outcome => "outcome",
            Self::Reply => "reply",
            Self::Healthy => "healthy",
            Self::LockProbe => "lock_probe",
            Self::HarnessFailure => "failure",
        }
    }

    /// Reject absent or unknown modes instead of choosing a default.
    fn from_environment() -> Result<Self, TestError> {
        let value: String = std::env::var(CASE_ENV).map_err(|_| TestError::Child)?;
        match value.as_str() {
            "reservation" => Ok(Self::Reservation),
            "effect" => Ok(Self::Effect),
            "outcome" => Ok(Self::Outcome),
            "reply" => Ok(Self::Reply),
            "healthy" => Ok(Self::Healthy),
            "lock_probe" => Ok(Self::LockProbe),
            "failure" => Ok(Self::HarnessFailure),
            _ => Err(TestError::Child),
        }
    }
}

/// Track the only spawned process through actual exit, including assertion unwind.
struct Worker {
    /// Cleared only after observing a terminal process status.
    child: Option<Child>,
}

impl Worker {
    /// Spawn exactly one ignored test in the currently admitted executable.
    fn spawn(lab: &Lab, case: Case) -> Result<Self, TestError> {
        let executable: PathBuf = std::env::current_exe().map_err(|_| TestError::Child)?;
        let child: Child = Command::new(executable)
            .arg("--exact")
            .arg(WORKER_TEST)
            .arg("--ignored")
            .arg("--nocapture")
            .arg("--test-threads=1")
            .env(ROOT_ENV, lab.root())
            .env(CASE_ENV, case.name())
            .spawn()
            .map_err(|_| TestError::Child)?;
        Ok(Self { child: Some(child) })
    }

    /// Relinquish a process handle only after observing its terminal status.
    fn poll_exit(&mut self) -> Result<Option<ExitStatus>, TestError> {
        let child: &mut Child = self.child.as_mut().ok_or(TestError::Child)?;
        let status: Option<ExitStatus> = child.try_wait().map_err(|_| TestError::Child)?;
        if status.is_some() {
            self.child = None;
        }
        Ok(status)
    }

    /// Require the expected marker while the worker is still alive.
    fn reach(&mut self, lab: &Lab, case: Case) -> Result<(), TestError> {
        let started: Instant = Instant::now();
        while started.elapsed() < SEAM_DEADLINE {
            if let Some(status) = self.poll_exit()? {
                return Err(TestError::ChildExited(status.code()));
            }
            if marker_matches(&lab.root().join("seam.ready"), case.name().as_bytes())? {
                return Ok(());
            }
            thread::sleep(POLL);
        }
        Err(TestError::Deadline)
    }

    /// Request termination and require its exact platform status, never any error.
    fn terminate(&mut self) -> Result<(), TestError> {
        if let Some(status) = self.poll_exit()? {
            return Err(TestError::ChildExited(status.code()));
        }
        self.child
            .as_mut()
            .ok_or(TestError::Child)?
            .kill()
            .map_err(|_| TestError::Child)?;
        let status: ExitStatus = self.wait_status(EXIT_DEADLINE)?;
        if was_requested_termination(status) {
            Ok(())
        } else {
            Err(TestError::ChildExited(status.code()))
        }
    }

    /// Observe the actual exit within the caller's finite polling budget.
    fn wait_status(&mut self, deadline: Duration) -> Result<ExitStatus, TestError> {
        let started: Instant = Instant::now();
        while started.elapsed() < deadline {
            if let Some(status) = self.poll_exit()? {
                return Ok(status);
            }
            thread::sleep(POLL);
        }
        Err(TestError::Deadline)
    }

    /// Require success for the healthy and rejected-lock controls.
    fn finish(&mut self) -> Result<(), TestError> {
        let status: ExitStatus = self.wait_status(SEAM_DEADLINE)?;
        if status.success() {
            Ok(())
        } else {
            Err(TestError::ChildExited(status.code()))
        }
    }
}

/// Distinguish forced termination from the child's ordinary error/unwind exit.
///
/// Reviewed Rust Windows source calls `TerminateProcess(handle, 1)`; its exact
/// selected compiler must be rebound at runner admission. Linux `Child::kill`
/// sends SIGKILL (9), observed through `ExitStatusExt::signal`. A normal libtest
/// failure (101) passes neither. Primary source:
/// <https://github.com/rust-lang/rust/blob/main/library/std/src/sys/process/windows.rs>.
#[cfg(windows)]
fn was_requested_termination(status: ExitStatus) -> bool {
    status.code() == Some(1)
}

/// Observe Linux SIGKILL distinctly from an ordinary process error exit.
/// <https://doc.rust-lang.org/std/process/struct.Child.html#method.kill>.
#[cfg(target_os = "linux")]
fn was_requested_termination(status: ExitStatus) -> bool {
    use std::os::unix::process::ExitStatusExt as _;
    status.signal() == Some(9) && status.code().is_none()
}

/// No other platform has an admitted termination classifier in this fixture.
#[cfg(not(any(windows, target_os = "linux")))]
fn was_requested_termination(_status: ExitStatus) -> bool {
    false
}

impl Drop for Worker {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            // Assertion unwind must not deliberately detach the tracked worker.
            // Success cases explicitly observe terminate/finish before cleanup.
            if child.kill().is_err() {
                eprintln!("S3.3 fixture child termination fallback failed");
            }
            if child.wait().is_err() {
                eprintln!("S3.3 fixture child exit observation fallback failed");
            }
        }
    }
}

/// Read a fixed-size marker, rejecting excessive or contradictory contents.
fn marker_matches(path: &Path, expected: &[u8]) -> Result<bool, TestError> {
    let mut file: File = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(_) => return Err(TestError::Io),
    };
    let length: u64 = file.metadata().map_err(|_| TestError::Io)?.len();
    let expected_length: u64 = u64::try_from(expected.len()).map_err(|_| TestError::Child)?;
    if length < expected_length {
        return Ok(false);
    }
    if length != expected_length || expected.len() > 16 {
        return Err(TestError::Child);
    }
    let mut bytes: [u8; 16] = [0; 16];
    file.read_exact(&mut bytes[..expected.len()])
        .map_err(|_| TestError::Io)?;
    if &bytes[..expected.len()] != expected {
        return Err(TestError::Child);
    }
    Ok(true)
}

/// Missing parent environment is a harness failure, never a default directory.
fn worker_root() -> Result<PathBuf, TestError> {
    std::env::var_os(ROOT_ENV)
        .map(PathBuf::from)
        .ok_or(TestError::Child)
}

/// Mark an already reached boundary, then wait for the parent's termination.
fn pause_at(case: Case) -> Result<(), TestError> {
    mark_seam(case)?;
    thread::sleep(CHILD_PAUSE);
    Err(TestError::Deadline)
}

/// Mark one boundary without implying any process termination took place.
fn mark_seam(case: Case) -> Result<(), TestError> {
    let root: PathBuf = worker_root()?;
    let mut marker: File = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("seam.ready"))
        .map_err(|_| TestError::Io)?;
    marker
        .write_all(case.name().as_bytes())
        .map_err(|_| TestError::Io)?;
    marker.sync_all().map_err(|_| TestError::Io)
}

/// Actual file-adapter hook, after the chosen complete write and successful sync.
fn after_sync(record: JournalRecord) -> Result<(), WriteFailure> {
    let case: Case = Case::from_environment().map_err(|_| WriteFailure::Uncertain)?;
    if case == Case::HarnessFailure && matches!(record, JournalRecord::Reserved(_)) {
        mark_seam(case).map_err(|_| WriteFailure::Uncertain)?;
        return Err(WriteFailure::Uncertain);
    }
    let selected: bool = matches!(
        (case, record),
        (Case::Reservation, JournalRecord::Reserved(_))
            | (Case::Outcome, JournalRecord::Outcome { .. })
    );
    if selected {
        pause_at(case).map_err(|_| WriteFailure::Uncertain)?;
    }
    Ok(())
}

/// Observe the effect boundary without reading either the trace or the journal.
fn after_effect() -> Result<(), TestError> {
    if Case::from_environment()? == Case::Effect {
        pause_at(Case::Effect)?;
    }
    Ok(())
}

/// Selected only by the bounded parent, never by an ordinary unignored test run.
#[test]
#[ignore = "internal child worker; parent supplies exact case and owned directory"]
fn journal_child_worker() -> Result<(), TestError> {
    let root: PathBuf = worker_root()?;
    let case: Case = Case::from_environment()?;
    if case == Case::LockProbe {
        assert!(matches!(
            LabFile::recover(&root.join("journal.bin")),
            Err(StoreError::Locked)
        ));
        return Ok(());
    }
    let storage: LabFile = LabFile::recover(&root.join("journal.bin"))?.with_after_sync(after_sync);
    let backend: SimulatedBackend = SimulatedBackend::open(
        &root.join("effect.trace"),
        current_guard()?,
        BackendPlan::Stable,
    )?
    .with_after_effect(after_effect);
    let mut journal: JournalOwner<LabFile, SimulatedBackend> =
        JournalOwner::recover(storage, backend, installation()?)
            .map_err(|_| TestError::Recovery)?;
    let execution: Result<Execution, OperationError> = journal.execute(operation(81, 25)?);
    if case == Case::HarnessFailure {
        assert_eq!(execution, Err(OperationError::ReservationUncertain));
        return Err(TestError::Deadline);
    }
    assert_eq!(execution, Ok(Execution::Committed(KnownOutcome::Applied)));
    if case == Case::Reply {
        pause_at(case)?;
    }
    if case != Case::Healthy {
        return Err(TestError::Child);
    }
    let mut acknowledgement: File = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("reply.ack"))
        .map_err(|_| TestError::Io)?;
    acknowledgement
        .write_all(b"applied:81")
        .map_err(|_| TestError::Io)?;
    acknowledgement.sync_all().map_err(|_| TestError::Io)
}

/// Four real cuts, one attempt each, no repair loop and one live child maximum.
#[test]
fn process_termination_at_reservation_effect_outcome_and_reply() -> Result<(), TestError> {
    for case in [Case::Reservation, Case::Effect, Case::Outcome, Case::Reply] {
        let lab: Lab = Lab::new()?;
        drop(LabFile::create_new(&lab.journal(), header(4)?)?);
        let mut worker: Worker = Worker::spawn(&lab, case)?;
        worker.reach(&lab, case)?;
        worker.terminate()?;
        assert!(!lab.root().join("reply.ack").exists());
        let initial_effects: Vec<(u64, i64)> = if case == Case::Reservation {
            vec![]
        } else {
            vec![(81, 25)]
        };
        assert_eq!(observed_effects(&lab.trace())?, initial_effects);
        let mut reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
            LabFile::recover(&lab.journal())?,
            &lab.trace(),
            BackendPlan::Stable,
        )?;
        assert_eq!(reopened.status().gross_charge_100ns(), 25);
        match case {
            Case::Reservation | Case::Effect => {
                assert_status(reopened.status(), 25, 1, 1);
                assert_eq!(
                    reopened.status().fence(),
                    Some(FenceReason::UnresolvedReservation)
                );
                assert!(reopened.execute(operation(81, 25)?).is_err());
                assert!(reopened.execute(operation(82, -15)?).is_err());
                assert_eq!(observed_effects(&lab.trace())?, initial_effects);
            }
            Case::Outcome | Case::Reply => {
                assert_status(reopened.status(), 25, 1, 2);
                assert_eq!(
                    reopened.execute(operation(81, 25)?),
                    Ok(Execution::Replayed(KnownOutcome::Applied)),
                );
                assert!(reopened.execute(operation(81, 26)?).is_err());
                assert_eq!(observed_effects(&lab.trace())?, vec![(81, 25)]);
                assert_eq!(
                    reopened.execute(operation(82, -15)?),
                    Ok(Execution::Committed(KnownOutcome::Applied)),
                );
                assert_status(reopened.status(), 40, 2, 4);
                assert_eq!(observed_effects(&lab.trace())?, vec![(81, 25), (82, -15)]);
            }
            Case::Healthy | Case::LockProbe | Case::HarnessFailure => {
                return Err(TestError::Construction);
            }
        }
        drop(reopened);
        drop(worker);
        lab.finish()?;
    }
    Ok(())
}

/// The healthy child proves a reply; contention is challenged across processes.
#[test]
fn healthy_process_reply_and_concurrent_writer_refusal() -> Result<(), TestError> {
    let lab: Lab = Lab::new()?;
    let locked: LabFile = LabFile::create_new(&lab.journal(), header(4)?)?;
    let mut contender: Worker = Worker::spawn(&lab, Case::LockProbe)?;
    contender.finish()?;
    drop(locked);
    let mut healthy: Worker = Worker::spawn(&lab, Case::Healthy)?;
    healthy.finish()?;
    assert!(marker_matches(
        &lab.root().join("reply.ack"),
        b"applied:81"
    )?);
    assert_eq!(observed_effects(&lab.trace())?, vec![(81, 25)]);
    let mut reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::recover(&lab.journal())?,
        &lab.trace(),
        BackendPlan::Stable,
    )?;
    assert_eq!(
        reopened.execute(operation(81, 25)?),
        Ok(Execution::Replayed(KnownOutcome::Applied)),
    );
    assert_eq!(observed_effects(&lab.trace())?, vec![(81, 25)]);
    drop(reopened);
    drop(healthy);
    drop(contender);
    lab.finish()
}

/// A reached seam plus ordinary child failure must never count as a crash cut.
#[test]
fn ordinary_child_error_after_durable_marker_is_not_forced_termination() -> Result<(), TestError> {
    let lab: Lab = Lab::new()?;
    drop(LabFile::create_new(&lab.journal(), header(4)?)?);
    let mut worker: Worker = Worker::spawn(&lab, Case::HarnessFailure)?;
    let status: ExitStatus = worker.wait_status(SEAM_DEADLINE)?;
    assert!(marker_matches(&lab.root().join("seam.ready"), b"failure")?);
    assert_eq!(status.code(), Some(101));
    assert!(!was_requested_termination(status));
    assert_eq!(observed_effects(&lab.trace())?, Vec::<(u64, i64)>::new());
    let reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::recover(&lab.journal())?,
        &lab.trace(),
        BackendPlan::Stable,
    )?;
    assert_status(reopened.status(), 25, 1, 1);
    assert_eq!(
        reopened.status().fence(),
        Some(FenceReason::UnresolvedReservation)
    );
    drop(reopened);
    drop(worker);
    lab.finish()
}
