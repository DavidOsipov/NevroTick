// SPDX-License-Identifier: GPL-2.0-only
//! Exact, bounded, object-only journal codec.
//!
//! Raw JSON is inert. Every accepted identity, guard, limit and operation enters
//! the portable owner's checked construction path. Parser errors and unknown
//! field names never escape the stable `ReadFailure` projection.

use std::fmt::{self, Write as _};

use serde::de::{Deserialize, Deserializer, Error as _, MapAccess, Visitor};
use windows_platform::clock_journal::{
    ClockOperation, Correction100ns, CurrentGuard, InstallationId, JournalHeader, JournalLimits,
    JournalRecord, KnownOutcome, NoEffectReason, OperationId, PartialCorrection100ns, ReadFailure,
};

/// Exact physical width of one header or record slot.
pub(super) const SLOT_BYTES: usize = 512;
/// Bytes reserved for the exact JSON length, in big-endian order.
const LENGTH_BYTES: usize = 2;
/// Maximum JSON document admitted before any deserialization allocation.
const MAX_JSON_BYTES: usize = SLOT_BYTES - LENGTH_BYTES;
/// Number of distinct allowlisted fields across both flat object schemas.
const FIELD_COUNT: usize = 14;

/// One immutable length-delimited document with zeroed spare storage.
#[must_use]
pub(super) struct Slot {
    /// Physical bytes written together under the store's append owner.
    bytes: [u8; SLOT_BYTES],
    /// Number of occupied bytes, including the length prefix while formatting.
    used: usize,
}

impl Slot {
    /// Create empty fixed storage; the length prefix is filled only at finish.
    const fn empty() -> Self {
        Self {
            bytes: [0; SLOT_BYTES],
            used: LENGTH_BYTES,
        }
    }

    /// Publish the exact JSON length only after bounded formatting succeeds.
    ///
    /// # Errors
    /// Returns `ReadFailure::Corrupt` if the occupied length cannot be recovered
    /// or represented by the slot's sixteen-bit length prefix.
    fn finish(mut self) -> Result<Self, ReadFailure> {
        let length: usize = self
            .used
            .checked_sub(LENGTH_BYTES)
            .ok_or(ReadFailure::Corrupt)?;
        let wire_length: u16 = u16::try_from(length).map_err(|_| ReadFailure::Corrupt)?;
        self.bytes[..LENGTH_BYTES].copy_from_slice(&wire_length.to_be_bytes());
        Ok(self)
    }

    /// Borrow the complete immutable physical slot, including its zero padding.
    pub(super) const fn bytes(&self) -> &[u8; SLOT_BYTES] {
        &self.bytes
    }
}

impl fmt::Write for Slot {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        let end: usize = self.used.checked_add(value.len()).ok_or(fmt::Error)?;
        let destination: &mut [u8] = self.bytes.get_mut(self.used..end).ok_or(fmt::Error)?;
        destination.copy_from_slice(value.as_bytes());
        self.used = end;
        Ok(())
    }
}

/// Encode a checked header; every persisted limit is explicit and exact.
///
/// # Errors
/// Returns `ReadFailure::Corrupt` if formatting exceeds the fixed slot capacity
/// or the completed JSON length cannot be encoded in its prefix.
pub(super) fn encode_header(header: JournalHeader) -> Result<Slot, ReadFailure> {
    let limits: JournalLimits = header.limits();
    let mut slot: Slot = Slot::empty();
    write!(
        slot,
        "{{\"schema_version\":{},\"installation_id\":{},\"max_abs_correction_100ns\":{},\"max_gross_charge_100ns\":{},\"max_operations\":{},\"max_records\":{}}}",
        header.schema_version(),
        header.installation().value(),
        limits.max_abs_correction_100ns(),
        limits.max_gross_charge_100ns(),
        limits.max_operations(),
        limits.max_records(),
    )
    .map_err(|_| ReadFailure::Corrupt)?;
    slot.finish()
}

/// Encode the operation's complete content in both reservation and outcome.
///
/// # Errors
/// Returns `ReadFailure::Corrupt` if a partial result belongs to another
/// requested quantity, formatting exceeds the fixed slot capacity or its length
/// cannot be encoded in the prefix.
pub(super) fn encode_record(record: JournalRecord) -> Result<Slot, ReadFailure> {
    let (version, kind, operation, outcome, achieved): (
        u32,
        u32,
        ClockOperation,
        u32,
        Option<Correction100ns>,
    ) = match record {
        JournalRecord::Reserved(operation) => (1, 1, operation, 0, None),
        JournalRecord::Outcome { operation, outcome } => {
            let (version, code, achieved): (u32, u32, Option<Correction100ns>) =
                outcome_schema(operation, outcome)?;
            (version, 2, operation, code, achieved)
        }
    };
    let guard: CurrentGuard = operation.expected_guard();
    let mut slot: Slot = Slot::empty();
    write!(
        slot,
        "{{\"schema_version\":{version},\"kind\":{kind},\"operation_id\":{},\"installation_id\":{},\"ownership_epoch\":{},\"policy_epoch\":{},\"clock_epoch\":{},\"correction_100ns\":{},\"outcome\":{outcome}",
        operation.id().value(),
        guard.installation().value(),
        guard.ownership_epoch(),
        guard.policy_epoch(),
        guard.clock_epoch(),
        operation.correction().value(),
    )
    .map_err(|_| ReadFailure::Corrupt)?;
    if let Some(actual) = achieved {
        write!(slot, ",\"achieved_correction_100ns\":{}", actual.value())
            .map_err(|_| ReadFailure::Corrupt)?;
    }
    slot.write_char('}').map_err(|_| ReadFailure::Corrupt)?;
    slot.finish()
}

/// Preserve versions one and two. Only version three carries a known partial
/// displacement.
/// # Errors
/// Returns `ReadFailure::Corrupt` for a partial result bound to another request.
fn outcome_schema(
    operation: ClockOperation,
    outcome: KnownOutcome,
) -> Result<(u32, u32, Option<Correction100ns>), ReadFailure> {
    match outcome {
        KnownOutcome::Applied => Ok((1, 1, None)),
        KnownOutcome::NoEffect(NoEffectReason::GuardChanged) => Ok((1, 2, None)),
        KnownOutcome::NoEffect(NoEffectReason::AuthorityUnavailable) => Ok((1, 3, None)),
        KnownOutcome::NoEffect(NoEffectReason::BackendRejected) => Ok((1, 4, None)),
        KnownOutcome::NoEffect(NoEffectReason::ReservationNotAcknowledged) => Ok((2, 5, None)),
        KnownOutcome::PartiallyApplied(partial) => {
            let achieved: Correction100ns = partial
                .achieved_for(operation.correction())
                .map_err(|_| ReadFailure::Corrupt)?;
            Ok((3, 6, Some(achieved)))
        }
    }
}

/// Check a complete physical slot before exposing its bounded JSON document.
///
/// # Errors
/// Returns `ReadFailure::Corrupt` if the declared JSON length exceeds the slot's
/// document capacity or any byte after the declared document is nonzero.
pub(super) fn body(slot: &[u8; SLOT_BYTES]) -> Result<Option<&[u8]>, ReadFailure> {
    let [high, low, rest @ ..]: &[u8; SLOT_BYTES] = slot;
    let length: usize = usize::from(u16::from_be_bytes([*high, *low]));
    if length > MAX_JSON_BYTES {
        return Err(ReadFailure::Corrupt);
    }
    let (document, padding): (&[u8], &[u8]) = rest.split_at(length);
    if padding.iter().any(|byte: &u8| *byte != 0) {
        return Err(ReadFailure::Corrupt);
    }
    if length == 0 {
        return Ok(None);
    }
    Ok(Some(document))
}

/// Decode an occupied header slot into checked domain values.
///
/// # Errors
/// Returns `ReadFailure::Unsupported` for a different schema version. Returns
/// `ReadFailure::Corrupt` for empty or malformed framing/JSON, a wrong field set
/// or integer representation, rejected installation/limits, or a record cap that
/// disagrees with the checked operation cap.
pub(super) fn decode_header(slot: &[u8; SLOT_BYTES]) -> Result<JournalHeader, ReadFailure> {
    let document: &[u8] = body(slot)?.ok_or(ReadFailure::Corrupt)?;
    let raw: RawObject = decode(document)?;
    raw.require_fields(&[0, 1, 2, 3, 4, 5])?;
    if raw.unsigned(0)? != 1 {
        return Err(ReadFailure::Unsupported);
    }
    let installation: InstallationId =
        InstallationId::new(raw.unsigned(1)?).map_err(|_| ReadFailure::Corrupt)?;
    let operations: u32 = u32::try_from(raw.unsigned(4)?).map_err(|_| ReadFailure::Corrupt)?;
    let limits: JournalLimits = JournalLimits::new(raw.unsigned(2)?, raw.unsigned(3)?, operations)
        .map_err(|_| ReadFailure::Corrupt)?;
    if raw.unsigned(5)? != u64::from(limits.max_records()) {
        return Err(ReadFailure::Corrupt);
    }
    JournalHeader::new(installation, limits).map_err(|_| ReadFailure::Corrupt)
}

/// Decode an occupied record; empty storage is handled by the whole-file reader.
///
/// # Errors
/// Returns `ReadFailure::Unsupported` for a different schema version. Returns
/// `ReadFailure::Corrupt` for empty or malformed framing/JSON, a wrong field set
/// or integer representation, rejected operation values, or an unsupported
/// reservation/outcome code combination.
pub(super) fn decode_record(slot: &[u8; SLOT_BYTES]) -> Result<JournalRecord, ReadFailure> {
    let document: &[u8] = body(slot)?.ok_or(ReadFailure::Corrupt)?;
    let raw: RawObject = decode(document)?;
    let version: u64 = raw.unsigned(0)?;
    match version {
        3 => raw.require_fields(&[0, 1, 6, 7, 8, 9, 10, 11, 12, 13])?,
        _ => raw.require_fields(&[0, 1, 6, 7, 8, 9, 10, 11, 12])?,
    }
    if !matches!(version, 1..=3) {
        return Err(ReadFailure::Unsupported);
    }
    let installation: InstallationId =
        InstallationId::new(raw.unsigned(1)?).map_err(|_| ReadFailure::Corrupt)?;
    let id: OperationId = OperationId::new(raw.unsigned(7)?).map_err(|_| ReadFailure::Corrupt)?;
    let guard: CurrentGuard = CurrentGuard::new(
        installation,
        raw.unsigned(8)?,
        raw.unsigned(9)?,
        raw.unsigned(10)?,
    )
    .map_err(|_| ReadFailure::Corrupt)?;
    let correction: Correction100ns =
        Correction100ns::new(raw.signed(11)?).map_err(|_| ReadFailure::Corrupt)?;
    let operation: ClockOperation =
        ClockOperation::new(id, guard, correction).map_err(|_| ReadFailure::Corrupt)?;
    let outcome: KnownOutcome = match (version, raw.unsigned(6)?, raw.unsigned(12)?) {
        (1, 1, 0) => return Ok(JournalRecord::Reserved(operation)),
        (1, 2, 1) => KnownOutcome::Applied,
        (1, 2, 2) => KnownOutcome::NoEffect(NoEffectReason::GuardChanged),
        (1, 2, 3) => KnownOutcome::NoEffect(NoEffectReason::AuthorityUnavailable),
        (1, 2, 4) => KnownOutcome::NoEffect(NoEffectReason::BackendRejected),
        (2, 2, 5) => KnownOutcome::NoEffect(NoEffectReason::ReservationNotAcknowledged),
        (3, 2, 6) => {
            let achieved: Correction100ns =
                Correction100ns::new(raw.signed(13)?).map_err(|_| ReadFailure::Corrupt)?;
            let partial: PartialCorrection100ns = PartialCorrection100ns::new(correction, achieved)
                .map_err(|_| ReadFailure::Corrupt)?;
            KnownOutcome::PartiallyApplied(partial)
        }
        _ => return Err(ReadFailure::Corrupt),
    };
    Ok(JournalRecord::Outcome { operation, outcome })
}

/// Exact JSON integer token, retaining sign without floating conversion.
#[derive(Clone, Copy)]
enum Integer {
    /// A nonnegative JSON integer within its exact unsigned range.
    Unsigned(u64),
    /// A negative JSON integer within its exact signed range.
    Signed(i64),
}

/// Reject floating, exponent, string, null, boolean and container substitutions.
struct IntegerVisitor;

impl Visitor<'_> for IntegerVisitor {
    type Value = Integer;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an exact JSON integer")
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Self::Value, E> {
        Ok(Integer::Unsigned(value))
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Self::Value, E> {
        Ok(Integer::Signed(value))
    }
}

impl<'de> Deserialize<'de> for Integer {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(IntegerVisitor)
    }
}

/// Bounded flat raw fields; no map replacement can erase a duplicate key.
struct RawObject {
    /// One inert scalar for each allowlisted field, or explicit absence.
    fields: [Option<Integer>; FIELD_COUNT],
}

impl RawObject {
    /// Require the exact schema field set, without defaulting missing values.
    ///
    /// # Errors
    /// Returns `ReadFailure::Corrupt` if any allowlisted field's presence differs
    /// from the supplied expected positions.
    fn require_fields(&self, expected: &[usize]) -> Result<(), ReadFailure> {
        if self
            .fields
            .iter()
            .enumerate()
            .any(|(index, value): (usize, &Option<Integer>)| {
                value.is_some() != expected.contains(&index)
            })
        {
            return Err(ReadFailure::Corrupt);
        }
        Ok(())
    }

    /// Read an unsigned field without accepting a negative or missing token.
    ///
    /// # Errors
    /// Returns `ReadFailure::Corrupt` if the index is outside the field array or
    /// selects an absent or signed token.
    fn unsigned(&self, index: usize) -> Result<u64, ReadFailure> {
        match self.fields.get(index) {
            Some(Some(Integer::Unsigned(value))) => Ok(*value),
            _ => Err(ReadFailure::Corrupt),
        }
    }

    /// Read an exact signed correction, including checked positive conversion.
    ///
    /// # Errors
    /// Returns `ReadFailure::Corrupt` if the index is outside the field array,
    /// the token is absent, or an unsigned token exceeds `i64::MAX`.
    fn signed(&self, index: usize) -> Result<i64, ReadFailure> {
        match self.fields.get(index) {
            Some(Some(Integer::Signed(value))) => Ok(*value),
            Some(Some(Integer::Unsigned(value))) => {
                i64::try_from(*value).map_err(|_| ReadFailure::Corrupt)
            }
            _ => Err(ReadFailure::Corrupt),
        }
    }
}

/// Map-only admission with a finite allowlist and duplicate detection.
struct ObjectVisitor;

impl<'de> Visitor<'de> for ObjectVisitor {
    type Value = RawObject;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("one bounded journal object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut fields: [Option<Integer>; FIELD_COUNT] = [None; FIELD_COUNT];
        while let Some(key) = map.next_key::<String>()? {
            let index: usize = match key.as_str() {
                "schema_version" => 0,
                "installation_id" => 1,
                "max_abs_correction_100ns" => 2,
                "max_gross_charge_100ns" => 3,
                "max_operations" => 4,
                "max_records" => 5,
                "kind" => 6,
                "operation_id" => 7,
                "ownership_epoch" => 8,
                "policy_epoch" => 9,
                "clock_epoch" => 10,
                "correction_100ns" => 11,
                "outcome" => 12,
                "achieved_correction_100ns" => 13,
                _ => return Err(A::Error::custom("unknown journal field")),
            };
            let destination: &mut Option<Integer> = fields
                .get_mut(index)
                .ok_or_else(|| A::Error::custom("invalid journal field"))?;
            if destination.is_some() {
                return Err(A::Error::custom("duplicate journal field"));
            }
            *destination = Some(map.next_value::<Integer>()?);
        }
        Ok(RawObject { fields })
    }
}

/// Parse exactly one bounded map, including complete-input consumption.
///
/// # Errors
/// Returns `ReadFailure::Corrupt` for an empty or oversized document, invalid or
/// non-map JSON, unknown/duplicate fields, unsupported integer tokens, or any
/// trailing non-whitespace input after the single object.
fn decode(document: &[u8]) -> Result<RawObject, ReadFailure> {
    if document.is_empty() || document.len() > MAX_JSON_BYTES {
        return Err(ReadFailure::Corrupt);
    }
    let mut decoder: serde_json::Deserializer<_> = serde_json::Deserializer::from_slice(document);
    let object: RawObject = decoder
        .deserialize_map(ObjectVisitor)
        .map_err(|_| ReadFailure::Corrupt)?;
    decoder.end().map_err(|_| ReadFailure::Corrupt)?;
    Ok(object)
}
