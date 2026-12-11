// SPDX-License-Identifier: GPL-2.0-only
//! One exclusively owned, bounded laboratory journal file.
//!
//! Creation and restoration are deliberately different operations. Restoration
//! never creates a missing file, shortens malformed storage or supplies limits.
//! A complete validated scan and a fresh successful `sync_all` are required
//! before even a previously readable terminal outcome can be acknowledged.

use std::{
    fs::{File, OpenOptions, TryLockError},
    io::{Error as IoError, ErrorKind, Read as _, Seek as _, SeekFrom, Write as _},
    path::Path,
    rc::{Rc, Weak},
};

use windows_platform::clock_journal::{
    JournalHeader, JournalRecord, JournalStorage, KnownOutcome, OutcomeReadbackStorage,
    ReadFailure, ReservationReadbackStorage, UnattemptedReservation, UnconfirmedOutcome,
    WriteFailure,
};

use super::codec::{self, SLOT_BYTES, Slot};

/// Fixed number of possible record slots in this laboratory profile.
pub(super) const MAX_RECORDS: usize = 16;
/// The only accepted physical extent, including the mandatory header.
pub(super) const FILE_BYTES: usize = (MAX_RECORDS + 1) * SLOT_BYTES;

/// Safe file-admission failures; paths and raw operating-system errors stay out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum StoreError {
    /// A new enrollment name already exists; it must never be overwritten.
    AlreadyExists,
    /// Another cooperating writer retains the file's exclusive lock.
    Locked,
    /// A stable journal read, framing or schema refusal.
    Read(ReadFailure),
}

/// Bounded fixture faults in the real append and readback paths.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WriteFault {
    /// Ordinary complete write and synchronization.
    None,
    /// Refuse the reservation before touching its slot.
    RefuseReservation,
    /// Refuse the known outcome before touching its reserved slot.
    RefuseOutcome,
    /// Refuse exactly the first outcome, then permit the same owner's retry.
    RefuseOutcomeOnce,
    /// Leave a nonempty partial reservation slot and report uncertainty.
    PartialReservation,
    /// Leave a nonempty partial outcome slot and report uncertainty.
    PartialOutcome,
    /// Persist the reservation but withhold successful durability observation.
    UncertainReservation,
    /// Withhold both append acknowledgements, permitting the intervening readback.
    UncertainReservationThenOutcome,
    /// Report uncertainty with an entirely unwritten reservation slot.
    AbsentReservation,
    /// Change the first committed record while making the next reservation uncertain.
    UncertainReservationWithChangedPrefix(JournalRecord),
    /// Persist the reservation but refuse the later readback sync.
    UncertainReservationReadbackSyncRefused,
    /// Persist the outcome but withhold successful durability observation.
    UncertainOutcome,
    /// Report uncertainty with an entirely unwritten outcome slot.
    AbsentOutcome,
    /// Persist a different, well-formed result for the same operation.
    UncertainOutcomeWithReplacement(KnownOutcome),
    /// Persist the outcome but refuse the later readback sync.
    UncertainOutcomeReadbackSyncRefused,
    /// Persist the outcome but inject an exact-read error on live confirmation.
    UncertainOutcomeReadbackReadError(ErrorKind),
}

impl WriteFault {
    /// Select which completed append will return an uncertain acknowledgement.
    fn withholds_acknowledgement(self, reservation: bool) -> bool {
        matches!(
            (self, reservation),
            (
                Self::UncertainReservation
                    | Self::UncertainReservationThenOutcome
                    | Self::UncertainReservationWithChangedPrefix(_)
                    | Self::UncertainReservationReadbackSyncRefused,
                true
            ) | (
                Self::UncertainOutcome
                    | Self::UncertainOutcomeWithReplacement(_)
                    | Self::UncertainOutcomeReadbackSyncRefused
                    | Self::UncertainOutcomeReadbackReadError(_),
                false
            )
        )
    }
}

/// Test selection for the mandatory post-validation recovery durability barrier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RecoverySync {
    /// Attempt the actual filesystem synchronization on the owned file.
    Perform,
    /// Inject an unavailable barrier after complete byte/schema validation.
    Refuse,
}

/// Complete checked file image and the exact occupied prefix.
struct Snapshot {
    /// Physical bytes establishing the checked header, records and zero tail.
    bytes: [u8; FILE_BYTES],
    /// Checked immutable schema-one header from the first physical slot.
    header: JournalHeader,
    /// Complete bounded decoded records validated under the same lock.
    records: [Option<JournalRecord>; MAX_RECORDS],
    /// Contiguous occupied record count, excluding the header.
    next: usize,
}

/// Read-only test observation of the file retained by the live owner.
/// The observer retains no lock or file after the owner is dropped.
pub(super) struct LockedFileBytes(Weak<File>);

impl LockedFileBytes {
    /// Read exactly the fixed extent through the original locked handle.
    /// Preserve its stream position and do not synchronize or alter its bytes.
    ///
    /// # Errors
    /// Returns `Unavailable` if the owner is gone or an I/O operation fails.
    /// Returns `Corrupt` if the physical extent is wrong or the read ends early.
    pub(super) fn read(&self) -> Result<[u8; FILE_BYTES], ReadFailure> {
        self.read_selected(None)
    }

    /// Observe bytes through the same handle, optionally refusing the exact read
    /// after it has already moved the cursor. Always attempt cursor restoration.
    ///
    /// # Errors
    /// Preserve the same typed read failure as `read`. A failed restoration is
    /// reported as unavailable.
    fn read_selected(
        &self,
        exact_read_error: Option<ErrorKind>,
    ) -> Result<[u8; FILE_BYTES], ReadFailure> {
        let held: Rc<File> = self.0.upgrade().ok_or(ReadFailure::Unavailable)?;
        let mut file: &File = &held;
        let position: u64 = file
            .stream_position()
            .map_err(|_| ReadFailure::Unavailable)?;
        let bytes: Result<[u8; FILE_BYTES], ReadFailure> = read_fixed_bytes(file, exact_read_error);
        file.seek(SeekFrom::Start(position))
            .map_err(|_| ReadFailure::Unavailable)?;
        bytes
    }
}

/// The canonical physical handle, bounded decoded records and append frontier.
/// The lock is retained by the sole writable handle until this owner is dropped.
#[must_use]
pub(super) struct LabFile {
    /// Sole open writable handle retaining the exclusive operating-system lock.
    file: Rc<File>,
    /// Last confirmed file image. Physical uncertainty never modifies it.
    snapshot: Snapshot,
    /// Physical ambiguity fences appends pending exact confirmation of the record.
    fenced: bool,
    /// Test-selected faults in the canonical physical append and readback paths.
    fault: WriteFault,
    /// Optional process-cut observer after an actual durable append.
    after_sync: Option<fn(JournalRecord) -> Result<(), WriteFailure>>,
}

impl LabFile {
    /// Enroll exactly one absent file in an externally protected lab directory.
    ///
    /// Successful creation writes the complete zeroed fixed extent plus header
    /// and synchronizes the same locked handle. Failure can leave a damaged
    /// file; recovery must refuse it instead of re-enrolling automatically.
    ///
    /// # Errors
    /// Returns `StoreError::AlreadyExists` for an occupied enrollment name, or
    /// `StoreError::Locked` for a contended exclusive lock. `StoreError::Read`
    /// carries `Unsupported` for excess record capacity, `Corrupt` for header
    /// encoding failure, or `Unavailable` for other open/lock/write/sync failures.
    pub(super) fn create_new(path: &Path, header: JournalHeader) -> Result<Self, StoreError> {
        validate_profile(header).map_err(StoreError::Read)?;
        let header_slot: Slot = codec::encode_header(header).map_err(StoreError::Read)?;
        let mut file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|error: std::io::Error| {
                if error.kind() == ErrorKind::AlreadyExists {
                    StoreError::AlreadyExists
                } else {
                    StoreError::Read(ReadFailure::Unavailable)
                }
            })?;
        lock(&file)?;
        let mut bytes: [u8; FILE_BYTES] = [0; FILE_BYTES];
        bytes[..SLOT_BYTES].copy_from_slice(header_slot.bytes());
        file.write_all(&bytes)
            .map_err(|_| StoreError::Read(ReadFailure::Unavailable))?;
        file.sync_all()
            .map_err(|_| StoreError::Read(ReadFailure::Unavailable))?;
        Ok(Self {
            file: Rc::new(file),
            snapshot: Snapshot {
                bytes,
                header,
                records: [None; MAX_RECORDS],
                next: 0,
            },
            fenced: false,
            fault: WriteFault::None,
            after_sync: None,
        })
    }

    /// Open existing storage, validate every byte, and establish fresh durability.
    ///
    /// No absence, partial tail, extra byte, unsupported schema or malformed spare
    /// slot can become an empty journal. The bounded scan precedes the sync barrier
    /// and any successful record or terminal-outcome exposure.
    ///
    /// # Errors
    /// Returns the complete reader's `StoreError`: `Locked` for lock contention;
    /// `Read(Missing)` for absent storage; `Read(Unsupported)` for an unsupported
    /// schema/profile; `Read(Corrupt)` for malformed or truncated storage;
    /// or `Read(Unavailable)` for other open/lock/I/O or sync failures.
    pub(super) fn recover(path: &Path) -> Result<Self, StoreError> {
        Self::recover_with_sync(path, RecoverySync::Perform)
    }

    /// Reach the actual complete reader with one selected recovery-sync failure.
    /// The injected refusal occurs before any recovered storage owner is exposed.
    ///
    /// # Errors
    /// Returns `StoreError::Locked` for lock contention. `StoreError::Read`
    /// preserves `Missing` for an absent file, `Unsupported` for schema/profile
    /// refusal, `Corrupt` for extent/framing/record/order or an early EOF,
    /// and `Unavailable` for other open/lock/I/O failures or a refused or
    /// failed recovery synchronization barrier.
    pub(super) fn recover_with_sync(path: &Path, sync: RecoverySync) -> Result<Self, StoreError> {
        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(|error: std::io::Error| {
                let failure: ReadFailure = if error.kind() == ErrorKind::NotFound {
                    ReadFailure::Missing
                } else {
                    ReadFailure::Unavailable
                };
                StoreError::Read(failure)
            })?;
        lock(&file)?;
        let snapshot: Snapshot = read_snapshot(&file, None).map_err(StoreError::Read)?;
        sync_validated(&file, sync).map_err(StoreError::Read)?;
        Ok(Self {
            file: Rc::new(file),
            snapshot,
            fenced: false,
            fault: WriteFault::None,
            after_sync: None,
        })
    }

    /// Permit bounded byte observation without transferring or extending custody.
    pub(super) fn observe_bytes(&self) -> LockedFileBytes {
        LockedFileBytes(Rc::downgrade(&self.file))
    }

    /// Select a fixture fault without granting access to the owned handle.
    pub(super) fn with_fault(mut self, fault: WriteFault) -> Self {
        self.fault = fault;
        self
    }

    /// Attach a test-only observer that may pause the worker after durability.
    pub(super) fn with_after_sync(
        mut self,
        observer: fn(JournalRecord) -> Result<(), WriteFailure>,
    ) -> Self {
        self.after_sync = Some(observer);
        self
    }

    /// Write at the only append frontier; every partial or failed flush fences it.
    ///
    /// # Errors
    /// Returns `WriteFailure::NoWrite` for a fenced/full journal, an injected
    /// pre-write refusal, or a capacity/encoding/offset/seek failure. After fencing the
    /// slot, write/sync failures, injected partial or uncertain writes, observer
    /// refusal, or failure to commit the in-memory frontier return `Uncertain`
    /// and leave further appends fenced.
    fn append(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        let ceiling: usize = usize::try_from(self.snapshot.header.limits().max_records())
            .map_err(|_| WriteFailure::NoWrite)?;
        if self.fenced || self.snapshot.next >= ceiling || self.snapshot.next >= MAX_RECORDS {
            return Err(WriteFailure::NoWrite);
        }
        let reservation: bool = matches!(record, JournalRecord::Reserved(_));
        if self.fault == WriteFault::RefuseOutcomeOnce && !reservation {
            self.fault = WriteFault::None;
            return Err(WriteFailure::NoWrite);
        }
        if matches!(
            (self.fault, reservation),
            (WriteFault::RefuseReservation, true) | (WriteFault::RefuseOutcome, false)
        ) {
            return Err(WriteFailure::NoWrite);
        }
        let written_record: JournalRecord = match (self.fault, record) {
            (
                WriteFault::UncertainOutcomeWithReplacement(outcome),
                JournalRecord::Outcome { operation, .. },
            ) => JournalRecord::Outcome { operation, outcome },
            _ => record,
        };
        let slot: Slot = codec::encode_record(written_record).map_err(|_| WriteFailure::NoWrite)?;
        let offset: usize = self
            .snapshot
            .next
            .checked_add(1)
            .and_then(|index: usize| index.checked_mul(SLOT_BYTES))
            .ok_or(WriteFailure::NoWrite)?;
        let end: usize = offset
            .checked_add(SLOT_BYTES)
            .ok_or(WriteFailure::NoWrite)?;
        let file_offset: u64 = u64::try_from(offset).map_err(|_| WriteFailure::NoWrite)?;
        let mut file: &File = &self.file;
        file.seek(SeekFrom::Start(file_offset))
            .map_err(|_| WriteFailure::NoWrite)?;
        self.fenced = true;
        if matches!(
            (self.fault, reservation),
            (WriteFault::AbsentReservation, true) | (WriteFault::AbsentOutcome, false)
        ) {
            return Err(WriteFailure::Uncertain);
        }
        if matches!(
            (self.fault, reservation),
            (WriteFault::PartialReservation, true) | (WriteFault::PartialOutcome, false)
        ) {
            // Persist the length and one JSON byte; the incomplete body is refused.
            file.write_all(&slot.bytes()[..3])
                .map_err(|_| WriteFailure::Uncertain)?;
            self.file.sync_all().map_err(|_| WriteFailure::Uncertain)?;
            return Err(WriteFailure::Uncertain);
        }
        file.write_all(slot.bytes())
            .map_err(|_| WriteFailure::Uncertain)?;
        if let (WriteFault::UncertainReservationWithChangedPrefix(replacement), true) =
            (self.fault, reservation)
        {
            self.replace_first_record(replacement)?;
        }
        self.file.sync_all().map_err(|_| WriteFailure::Uncertain)?;
        if self.fault.withholds_acknowledgement(reservation) {
            return Err(WriteFailure::Uncertain);
        }
        if let Some(observer) = self.after_sync {
            observer(record).map_err(|_| WriteFailure::Uncertain)?;
        }
        let destination: &mut Option<JournalRecord> = self
            .snapshot
            .records
            .get_mut(self.snapshot.next)
            .ok_or(WriteFailure::Uncertain)?;
        *destination = Some(record);
        self.snapshot
            .bytes
            .get_mut(offset..end)
            .ok_or(WriteFailure::Uncertain)?
            .copy_from_slice(slot.bytes());
        self.snapshot.next = self
            .snapshot
            .next
            .checked_add(1)
            .ok_or(WriteFailure::Uncertain)?;
        self.fenced = false;
        Ok(())
    }

    /// Inject a changed committed prefix through the same locked handle.
    /// The cached prefix remains the original admitted bytes.
    ///
    /// # Errors
    /// Returns `Uncertain` without another write if no prior record exists or
    /// encoding or seeking fails, or after a failed write.
    fn replace_first_record(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        if self.snapshot.next == 0 {
            return Err(WriteFailure::Uncertain);
        }
        let slot: Slot = codec::encode_record(record).map_err(|_| WriteFailure::Uncertain)?;
        let offset: u64 = u64::try_from(SLOT_BYTES).map_err(|_| WriteFailure::Uncertain)?;
        let mut file: &File = &self.file;
        file.seek(SeekFrom::Start(offset))
            .map_err(|_| WriteFailure::Uncertain)?;
        file.write_all(slot.bytes())
            .map_err(|_| WriteFailure::Uncertain)
    }

    /// Admit the exact next record and empty tail on the same locked handle,
    /// then complete a fresh barrier before advancing the cached frontier.
    ///
    /// # Errors
    /// Returns `Unavailable` if no append is fenced or the I/O/barrier is
    /// unavailable, `Corrupt` for changed bytes or malformed or truncated
    /// storage, or `Unsupported` for an unsupported profile. Failure preserves
    /// the cached image and fence.
    fn confirm_record(
        &mut self,
        record: JournalRecord,
        sync: RecoverySync,
    ) -> Result<(), ReadFailure> {
        if !self.fenced {
            return Err(ReadFailure::Unavailable);
        }
        let frontier: usize = self
            .snapshot
            .next
            .checked_add(1)
            .ok_or(ReadFailure::Corrupt)?;
        let prefix_end: usize = frontier
            .checked_mul(SLOT_BYTES)
            .ok_or(ReadFailure::Corrupt)?;
        let record_end: usize = prefix_end
            .checked_add(SLOT_BYTES)
            .ok_or(ReadFailure::Corrupt)?;
        let expected: Slot = codec::encode_record(record)?;
        let exact_read_error: Option<ErrorKind> = match self.fault {
            WriteFault::UncertainOutcomeReadbackReadError(kind) => Some(kind),
            _ => None,
        };
        let candidate: Snapshot = read_snapshot(&self.file, exact_read_error)?;
        if candidate.header != self.snapshot.header
            || candidate.next != frontier
            || candidate.bytes.get(..prefix_end) != self.snapshot.bytes.get(..prefix_end)
            || candidate.bytes.get(prefix_end..record_end) != Some(expected.bytes().as_slice())
        {
            return Err(ReadFailure::Corrupt);
        }
        sync_validated(&self.file, sync)?;
        self.snapshot = candidate;
        self.fenced = false;
        Ok(())
    }
}

impl JournalStorage for LabFile {
    fn read_header(&mut self) -> Result<JournalHeader, ReadFailure> {
        if self.fenced {
            return Err(ReadFailure::Unavailable);
        }
        Ok(self.snapshot.header)
    }

    fn read_record(&mut self, index: u32) -> Result<Option<JournalRecord>, ReadFailure> {
        if self.fenced {
            return Err(ReadFailure::Unavailable);
        }
        let index: usize = usize::try_from(index).map_err(|_| ReadFailure::Corrupt)?;
        if index >= self.snapshot.next {
            // Creation or complete recovery already proved every remaining slot zero.
            return Ok(None);
        }
        self.snapshot
            .records
            .get(index)
            .copied()
            .ok_or(ReadFailure::Corrupt)
    }

    fn append_and_sync(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        self.append(record)
    }
}

impl ReservationReadbackStorage for LabFile {
    fn confirm_uncertain_reservation(
        &mut self,
        reservation: &UnattemptedReservation,
    ) -> Result<(), ReadFailure> {
        let sync: RecoverySync =
            if self.fault == WriteFault::UncertainReservationReadbackSyncRefused {
                RecoverySync::Refuse
            } else {
                RecoverySync::Perform
            };
        self.confirm_record(JournalRecord::Reserved(reservation.operation()), sync)?;
        self.fault = match self.fault {
            WriteFault::UncertainReservation => WriteFault::None,
            WriteFault::UncertainReservationThenOutcome => WriteFault::UncertainOutcome,
            other => other,
        };
        Ok(())
    }
}

impl OutcomeReadbackStorage for LabFile {
    fn confirm_uncertain_outcome(
        &mut self,
        outcome: &UnconfirmedOutcome,
    ) -> Result<(), ReadFailure> {
        let sync: RecoverySync = if self.fault == WriteFault::UncertainOutcomeReadbackSyncRefused {
            RecoverySync::Refuse
        } else {
            RecoverySync::Perform
        };
        self.confirm_record(outcome.record(), sync)?;
        if self.fault == WriteFault::UncertainOutcome {
            self.fault = WriteFault::None;
        }
        Ok(())
    }
}

/// Read the complete fixed extent using the original locked handle.
/// An injected exact-read error occurs after validating the extent and seeking.
///
/// # Errors
/// Returns `Corrupt` for the wrong extent or early EOF, or
/// `Unavailable` for other I/O failures.
fn read_fixed_bytes(
    mut file: &File,
    exact_read_error: Option<ErrorKind>,
) -> Result<[u8; FILE_BYTES], ReadFailure> {
    let metadata: std::fs::Metadata = file.metadata().map_err(|_| ReadFailure::Unavailable)?;
    let expected_length: u64 = u64::try_from(FILE_BYTES).map_err(|_| ReadFailure::Corrupt)?;
    if !metadata.is_file() || metadata.len() != expected_length {
        return Err(ReadFailure::Corrupt);
    }
    file.seek(SeekFrom::Start(0))
        .map_err(|_| ReadFailure::Unavailable)?;
    let mut bytes: [u8; FILE_BYTES] = [0; FILE_BYTES];
    let read: std::io::Result<()> = match exact_read_error {
        Some(kind) => Err(IoError::from(kind)),
        None => file.read_exact(&mut bytes),
    };
    read.map_err(|error: IoError| match error.kind() {
        ErrorKind::UnexpectedEof => ReadFailure::Corrupt,
        _ => ReadFailure::Unavailable,
    })?;
    Ok(bytes)
}

/// Read and parse the complete fixed extent from the start of the locked handle.
/// The returned image still needs a new durability barrier before publication.
///
/// # Errors
/// Returns `Unsupported` for schema/profile refusal, `Corrupt` for extent,
/// framing, ordering or an early EOF, or `Unavailable` for other I/O failures.
fn read_snapshot(
    file: &File,
    exact_read_error: Option<ErrorKind>,
) -> Result<Snapshot, ReadFailure> {
    let bytes: [u8; FILE_BYTES] = read_fixed_bytes(file, exact_read_error)?;
    let (slots, remainder): (&[[u8; SLOT_BYTES]], &[u8]) = bytes.as_chunks::<SLOT_BYTES>();
    if !remainder.is_empty() {
        return Err(ReadFailure::Corrupt);
    }
    let (header_slot, record_slots): (&[u8; SLOT_BYTES], &[[u8; SLOT_BYTES]]) =
        slots.split_first().ok_or(ReadFailure::Corrupt)?;
    let header: JournalHeader = codec::decode_header(header_slot)?;
    validate_profile(header)?;
    let ceiling: usize =
        usize::try_from(header.limits().max_records()).map_err(|_| ReadFailure::Corrupt)?;
    let mut records: [Option<JournalRecord>; MAX_RECORDS] = [None; MAX_RECORDS];
    let mut next: usize = 0;
    let mut saw_empty: bool = false;
    for (index, slot) in record_slots.iter().enumerate() {
        if codec::body(slot)?.is_none() {
            saw_empty = true;
            continue;
        }
        if saw_empty || index >= ceiling {
            return Err(ReadFailure::Corrupt);
        }
        let record: JournalRecord = codec::decode_record(slot)?;
        let destination: &mut Option<JournalRecord> =
            records.get_mut(index).ok_or(ReadFailure::Corrupt)?;
        *destination = Some(record);
        next = index.checked_add(1).ok_or(ReadFailure::Corrupt)?;
    }
    Ok(Snapshot {
        bytes,
        header,
        records,
        next,
    })
}

/// Establish durability on the same owned handle after bytes have been checked.
///
/// # Errors
/// Returns `Unavailable` if the barrier is injected or synchronization fails.
fn sync_validated(file: &File, sync: RecoverySync) -> Result<(), ReadFailure> {
    if sync == RecoverySync::Refuse {
        return Err(ReadFailure::Unavailable);
    }
    file.sync_all().map_err(|_| ReadFailure::Unavailable)
}

/// Enforce a laboratory file ceiling independently of the portable policy cap.
///
/// # Errors
/// Returns `Unsupported` if the header's record capacity cannot be represented
/// locally or exceeds `MAX_RECORDS`.
fn validate_profile(header: JournalHeader) -> Result<(), ReadFailure> {
    let records: usize =
        usize::try_from(header.limits().max_records()).map_err(|_| ReadFailure::Unsupported)?;
    if records > MAX_RECORDS {
        return Err(ReadFailure::Unsupported);
    }
    Ok(())
}

/// Acquire the nonblocking exclusive lock before any read or write is admitted.
///
/// # Errors
/// Returns `StoreError::Locked` if another owner holds the lock, or
/// `StoreError::Read(ReadFailure::Unavailable)` for another lock error.
fn lock(file: &File) -> Result<(), StoreError> {
    file.try_lock().map_err(|error: TryLockError| match error {
        TryLockError::WouldBlock => StoreError::Locked,
        TryLockError::Error(_) => StoreError::Read(ReadFailure::Unavailable),
    })
}

#[cfg(test)]
mod tests {
    use std::{
        fs::File,
        io::{ErrorKind, Seek as _, SeekFrom},
    };

    use windows_platform::clock_journal::ReadFailure;

    use super::super::support::{Lab, TestError, header};
    use super::{LabFile, LockedFileBytes};

    /// Observe the owner's actual cursor after successful and failed byte reads.
    ///
    /// # Errors
    /// Preserve owned file setup, cursor I/O and cleanup failures.
    /// # Panics
    /// Fail if either path leaves the cursor at the start or end of the fixed file.
    #[test]
    fn locked_byte_observer_restores_cursor_after_success_and_read_failure() -> Result<(), TestError>
    {
        const POSITION: u64 = 37;
        let lab: Lab = Lab::new()?;
        let storage: LabFile = LabFile::create_new(&lab.journal(), header(4)?)?;
        let observer: LockedFileBytes = storage.observe_bytes();
        let mut file: &File = &storage.file;
        assert_eq!(
            file.seek(SeekFrom::Start(POSITION))
                .map_err(|_| TestError::Io)?,
            POSITION,
        );

        assert_eq!(observer.read(), Ok(storage.snapshot.bytes));
        assert_eq!(file.stream_position().map_err(|_| TestError::Io)?, POSITION);
        assert_eq!(
            observer.read_selected(Some(ErrorKind::PermissionDenied)),
            Err(ReadFailure::Unavailable),
        );
        assert_eq!(file.stream_position().map_err(|_| TestError::Io)?, POSITION);
        assert_eq!(observer.read(), Ok(storage.snapshot.bytes));
        assert_eq!(file.stream_position().map_err(|_| TestError::Io)?, POSITION);

        drop(storage);
        lab.finish()
    }
}
