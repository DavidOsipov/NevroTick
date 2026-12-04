// SPDX-License-Identifier: GPL-2.0-only
//! One exclusively owned, bounded laboratory journal file.
//!
//! Creation and restoration are deliberately different operations. Restoration
//! never creates a missing file, shortens malformed storage or supplies limits.
//! A complete validated scan and a fresh successful `sync_all` are required
//! before even a previously readable terminal outcome can be acknowledged.

use std::{
    fs::{File, OpenOptions, TryLockError},
    io::{Read as _, Seek as _, SeekFrom, Write as _},
    path::Path,
};

use windows_platform::clock_journal::{
    JournalHeader, JournalRecord, JournalStorage, ReadFailure, WriteFailure,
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

/// One bounded injection in the real append path, never a filesystem guarantee.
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
    /// Persist the outcome but withhold successful durability observation.
    UncertainOutcome,
}

/// Test selection for the mandatory post-validation recovery durability barrier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RecoverySync {
    /// Attempt the actual filesystem synchronization on the owned file.
    Perform,
    /// Inject an unavailable barrier after complete byte/schema validation.
    Refuse,
}

/// The canonical physical handle, bounded decoded records and append frontier.
///
/// No `Clone`, `File::try_clone`, unlocked constructor or mutable file escape is
/// provided. The lock is retained by the actual file until this owner is dropped.
#[must_use]
pub(super) struct LabFile {
    /// Sole open writable handle retaining the exclusive operating-system lock.
    file: File,
    /// Checked immutable schema-one header read or created in this file.
    header: JournalHeader,
    /// Complete bounded snapshot validated under the same lock.
    records: [Option<JournalRecord>; MAX_RECORDS],
    /// Contiguous occupied prefix; a new append must use exactly this slot.
    next: usize,
    /// Any physical ambiguity prevents another append on this open instance.
    fenced: bool,
    /// Test-selected single failure in the canonical physical write path.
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
        validate_profile(header)?;
        let header_slot: Slot = codec::encode_header(header).map_err(StoreError::Read)?;
        let mut file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|error: std::io::Error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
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
            file,
            header,
            records: [None; MAX_RECORDS],
            next: 0,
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
    /// schema/profile; `Read(Corrupt)` for malformed or incompletely read storage;
    /// or `Read(Unavailable)` for other open/lock/metadata or sync failures.
    pub(super) fn recover(path: &Path) -> Result<Self, StoreError> {
        Self::recover_with_sync(path, RecoverySync::Perform)
    }

    /// Reach the actual complete reader with one selected recovery-sync failure.
    /// The injected refusal occurs before any recovered storage owner is exposed.
    ///
    /// # Errors
    /// Returns `StoreError::Locked` for lock contention. `StoreError::Read`
    /// preserves `Missing` for an absent file, `Unsupported` for schema/profile
    /// refusal, `Corrupt` for extent/framing/record/order or exact-read failure,
    /// and `Unavailable` for other open/lock/metadata failures or a refused or
    /// failed recovery synchronization barrier.
    pub(super) fn recover_with_sync(path: &Path, sync: RecoverySync) -> Result<Self, StoreError> {
        let mut file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(|error: std::io::Error| {
                let failure: ReadFailure = if error.kind() == std::io::ErrorKind::NotFound {
                    ReadFailure::Missing
                } else {
                    ReadFailure::Unavailable
                };
                StoreError::Read(failure)
            })?;
        lock(&file)?;
        let metadata: std::fs::Metadata = file
            .metadata()
            .map_err(|_| StoreError::Read(ReadFailure::Unavailable))?;
        let expected_length: u64 =
            u64::try_from(FILE_BYTES).map_err(|_| StoreError::Read(ReadFailure::Corrupt))?;
        if !metadata.is_file() || metadata.len() != expected_length {
            return Err(StoreError::Read(ReadFailure::Corrupt));
        }
        let mut bytes: [u8; FILE_BYTES] = [0; FILE_BYTES];
        file.read_exact(&mut bytes)
            .map_err(|_| StoreError::Read(ReadFailure::Corrupt))?;
        let (slots, remainder): (&[[u8; SLOT_BYTES]], &[u8]) = bytes.as_chunks::<SLOT_BYTES>();
        if !remainder.is_empty() {
            return Err(StoreError::Read(ReadFailure::Corrupt));
        }
        let (header_slot, record_slots): (&[u8; SLOT_BYTES], &[[u8; SLOT_BYTES]]) = slots
            .split_first()
            .ok_or(StoreError::Read(ReadFailure::Corrupt))?;
        let header: JournalHeader = codec::decode_header(header_slot).map_err(StoreError::Read)?;
        validate_profile(header)?;
        let ceiling: usize = usize::try_from(header.limits().max_records())
            .map_err(|_| StoreError::Read(ReadFailure::Corrupt))?;
        let mut records: [Option<JournalRecord>; MAX_RECORDS] = [None; MAX_RECORDS];
        let mut next: usize = 0;
        let mut saw_empty: bool = false;
        for (index, slot) in record_slots.iter().enumerate() {
            if codec::body(slot).map_err(StoreError::Read)?.is_none() {
                saw_empty = true;
                continue;
            }
            if saw_empty || index >= ceiling {
                return Err(StoreError::Read(ReadFailure::Corrupt));
            }
            let record: JournalRecord = codec::decode_record(slot).map_err(StoreError::Read)?;
            let destination: &mut Option<JournalRecord> = records
                .get_mut(index)
                .ok_or(StoreError::Read(ReadFailure::Corrupt))?;
            *destination = Some(record);
            next = index
                .checked_add(1)
                .ok_or(StoreError::Read(ReadFailure::Corrupt))?;
        }
        // Readable bytes following a failed earlier flush do not prove durability.
        if sync == RecoverySync::Refuse {
            return Err(StoreError::Read(ReadFailure::Unavailable));
        }
        file.sync_all()
            .map_err(|_| StoreError::Read(ReadFailure::Unavailable))?;
        Ok(Self {
            file,
            header,
            records,
            next,
            fenced: false,
            fault: WriteFault::None,
            after_sync: None,
        })
    }

    /// Select one fixture fault without granting access to the owned handle.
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
        let ceiling: usize = usize::try_from(self.header.limits().max_records())
            .map_err(|_| WriteFailure::NoWrite)?;
        if self.fenced || self.next >= ceiling || self.next >= MAX_RECORDS {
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
        let slot: Slot = codec::encode_record(record).map_err(|_| WriteFailure::NoWrite)?;
        let offset: usize = self
            .next
            .checked_add(1)
            .and_then(|index: usize| index.checked_mul(SLOT_BYTES))
            .ok_or(WriteFailure::NoWrite)?;
        let file_offset: u64 = u64::try_from(offset).map_err(|_| WriteFailure::NoWrite)?;
        self.file
            .seek(SeekFrom::Start(file_offset))
            .map_err(|_| WriteFailure::NoWrite)?;
        self.fenced = true;
        if matches!(
            (self.fault, reservation),
            (WriteFault::PartialReservation, true) | (WriteFault::PartialOutcome, false)
        ) {
            // Persist the length and one JSON byte; the incomplete body is refused.
            self.file
                .write_all(&slot.bytes()[..3])
                .map_err(|_| WriteFailure::Uncertain)?;
            self.file.sync_all().map_err(|_| WriteFailure::Uncertain)?;
            return Err(WriteFailure::Uncertain);
        }
        self.file
            .write_all(slot.bytes())
            .map_err(|_| WriteFailure::Uncertain)?;
        self.file.sync_all().map_err(|_| WriteFailure::Uncertain)?;
        if matches!(
            (self.fault, reservation),
            (WriteFault::UncertainReservation, true) | (WriteFault::UncertainOutcome, false)
        ) {
            return Err(WriteFailure::Uncertain);
        }
        if let Some(observer) = self.after_sync {
            observer(record).map_err(|_| WriteFailure::Uncertain)?;
        }
        let destination: &mut Option<JournalRecord> = self
            .records
            .get_mut(self.next)
            .ok_or(WriteFailure::Uncertain)?;
        *destination = Some(record);
        self.next = self.next.checked_add(1).ok_or(WriteFailure::Uncertain)?;
        self.fenced = false;
        Ok(())
    }
}

impl JournalStorage for LabFile {
    fn read_header(&mut self) -> Result<JournalHeader, ReadFailure> {
        if self.fenced {
            return Err(ReadFailure::Unavailable);
        }
        Ok(self.header)
    }

    fn read_record(&mut self, index: u32) -> Result<Option<JournalRecord>, ReadFailure> {
        if self.fenced {
            return Err(ReadFailure::Unavailable);
        }
        let index: usize = usize::try_from(index).map_err(|_| ReadFailure::Corrupt)?;
        if index >= self.next {
            // Creation or complete recovery already proved every remaining slot zero.
            return Ok(None);
        }
        self.records.get(index).copied().ok_or(ReadFailure::Corrupt)
    }

    fn append_and_sync(&mut self, record: JournalRecord) -> Result<(), WriteFailure> {
        self.append(record)
    }
}

/// Enforce a laboratory file ceiling independently of the portable policy cap.
///
/// # Errors
/// Returns `StoreError::Read(ReadFailure::Unsupported)` if the header's record
/// capacity cannot be represented locally or exceeds `MAX_RECORDS`.
fn validate_profile(header: JournalHeader) -> Result<(), StoreError> {
    let records: usize = usize::try_from(header.limits().max_records())
        .map_err(|_| StoreError::Read(ReadFailure::Unsupported))?;
    if records > MAX_RECORDS {
        return Err(StoreError::Read(ReadFailure::Unsupported));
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
