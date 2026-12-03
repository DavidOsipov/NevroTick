//! Bounded historical copying, independent of the Windows TLS acceptance result.
//! Native reads borrow the live CertChain; no native pointer escapes. Capacities
//! bound observation copying only, not preceding Windows work.
//!
//! Capture is invoked under the live original CertChain after SSL policy success.
//! Every reachable native record/array must retain its documented initialized,
//! aligned allocation until copying ends; checked sizes/nulls cannot establish
//! arbitrary-pointer validity. Reserved revocation pointers are never followed.
//! A refusal destroys partial payloads, retains only a bounded reason, and has
//! no effect on native SSL or TLS-signature decisions. The consuming slot closes
//! on duplicate/failure/drop/take; Engine still owns full-handshake/bracket and
//! current-control admission. Retained history grants no current trust authority.

use super::CertChain;
use rustls::pki_types::ServerName;
use std::{
    fmt, mem, slice,
    sync::{Arc, LockResult, Mutex, MutexGuard},
};
use windows_sys::Win32::Security::Cryptography::*;

const CHAINS: usize = 8;
const CERTIFICATES: usize = 16;
const CERTIFICATE_BYTES: usize = 64 * 1024;
const CERTIFICATE_TOTAL: usize = 256 * 1024;
const NAME_BYTES: usize = 253;
const LINKS: usize = 8;
const ITEMS: usize = 64;
const TOTAL_BYTES: usize = 1024 * 1024;
const WORK: usize = 4096;

/// Why no complete historical observation can be supplied.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObservationUnavailable {
    /// Laboratory count, byte or work capacity exceeded.
    Capacity,
    /// Required field absent or native pointer/count inconsistent.
    MissingField,
    /// Native layout or opaque extension is not supported for complete copying.
    Unsupported,
    /// Fallible payload allocation refused.
    Allocation,
    /// Attempt missing, duplicated, failed, late or already consumed.
    Closed,
    /// Actual peer leaf or original typed name mismatched.
    Binding,
}
/// Capture-only failures; no native TLS error is synthesized from them.
type Capture<T> = Result<T, ObservationUnavailable>;
#[derive(Eq, PartialEq)]
enum NameKind {
    /// Original DNS variant, including its original spelling.
    Dns,
    /// Original IP variant, distinct from a DNS spelling of the same text.
    Ip,
}
/// Classify without normalization or effects; refuse future unsupported variants.
fn name_kind(name: &ServerName<'_>) -> Capture<NameKind> {
    match name {
        ServerName::DnsName(_) => Ok(NameKind::Dns),
        ServerName::IpAddress(_) => Ok(NameKind::Ip),
        _ => Err(ObservationUnavailable::Unsupported),
    }
}

/// Owned complete native history; supplies no full TLS or current trust authority.
/// Deliberately neither Clone nor Debug; raw certificates/names stay private.
/// Underscored fields deliberately retain original facts without exposing an
/// unqualified inspection/authority API. Their future consumer remains unimplemented.
pub struct NativeAcceptance {
    /// Exact original bytes, compared again by the consuming handle.
    requested_name: Vec<u8>,
    /// Original typed-name class, kept distinct across equal textual forms.
    requested_kind: NameKind,
    /// Exact normalized UTF-16 name actually passed to native SSL policy.
    _windows_name: Vec<u16>,
    /// Historical native verification instant, in Unix seconds; no expiry claim.
    _verification_unix_seconds: u64,
    /// Requested basis only: does not attest effective identity or loaded stores.
    _default_current_user_requested: bool,
    /// Original native chain-building flags, retained without interpreting authority.
    _requested_chain_flags: u32,
    /// Original native SSL policy flags, retained without interpreting authority.
    _requested_policy_flags: u32,
    /// Complete bounded connected context used for original policy and leaf binding.
    context: Context,
}
/// Historical context facts; only connected chains, never lower-quality alternatives.
struct Context {
    /// Original error/info status words in their native order.
    _trust: [u32; 2],
    /// Reported historical age in seconds, not future evidence expiry.
    _freshness_age_seconds: Option<u32>,
    /// Original context creation flags.
    _create_flags: u32,
    /// Original GUID serialized in explicit little-endian field order.
    _chain_id: [u8; 16],
    /// Ordered connected chains; first certificate is the actual peer-leaf binding.
    chains: Vec<Chain>,
}
/// One complete simple chain plus its optional connecting CTL evidence.
struct Chain {
    /// Original simple-chain error/info status words.
    _trust: [u32; 2],
    /// Reported historical revocation age; supplies no usable-evidence deadline.
    _freshness_age_seconds: Option<u32>,
    /// Ordered original certificate contexts, copied while the native owner lives.
    certificates: Vec<Certificate>,
    /// Original selected CTL linkage; no independent trust decision is inferred.
    _ctl: Option<TrustList>,
}
/// Original certificate bytes/status; no parsed predicate is elevated to authority.
struct Certificate {
    /// Original native certificate encoding identifier.
    _encoding: u32,
    /// Original encoded bytes, also used for exact peer-leaf comparison.
    der: Vec<u8>,
    /// Original not-before/not-after FILETIME ticks, not association deadlines.
    _validity_filetime: [u64; 2],
    /// Original certificate error/info status words.
    _trust: [u32; 2],
    /// Available original revocation facts; absence is preserved explicitly.
    _revocation: Option<Revocation>,
    /// Original issuance usage identifiers, if supplied by Windows.
    _issuance_usage: Option<Vec<Vec<u8>>>,
    /// Original application usage identifiers, if supplied by Windows.
    _application_usage: Option<Vec<Vec<u8>>>,
    /// Bounded private native text; never formatted into diagnostics.
    _extended_error: Option<Vec<u16>>,
}
/// Supported revocation facts; both reserved pointer members were checked null.
struct Revocation {
    /// Original reported revocation result, not a new current assessment.
    _result: u32,
    /// Original reported age in seconds, not future expiry.
    _freshness_age_seconds: Option<u32>,
    /// Available original CRL bytes/selected entry, without current-trust inference.
    _crl: Option<CrlEvidence>,
}
/// Original base/delta CRL and selected-entry facts, if present.
struct CrlEvidence {
    /// Original encoded base CRL, if supplied.
    _base: Option<Vec<u8>>,
    /// Original encoded delta CRL, if supplied.
    _delta: Option<Vec<u8>>,
    /// Original selected revocation entry, if supplied.
    _selected: Option<CrlEntry>,
    /// Original native delta-entry indicator; retained without reinterpretation.
    _delta_entry: i32,
}
/// Original selected CRL entry copied under the live native owner.
struct CrlEntry {
    /// Original serial-number bytes in native blob order.
    _serial: Vec<u8>,
    /// Original revocation FILETIME ticks.
    _date: u64,
    /// Original selected-entry extensions in native order.
    _extensions: Vec<Extension>,
}
/// Original extension bytes, not an extension interpretation or trust result.
struct Extension {
    /// Native null-terminated OID bytes, copied without the terminator.
    _oid: Vec<u8>,
    /// Original native critical indicator.
    _critical: i32,
    /// Original extension payload bytes.
    _value: Vec<u8>,
}
/// Complete supported CTL link and selected-entry facts.
struct TrustList {
    /// Original message/certificate encoding identifier.
    _encoding: u32,
    /// Original complete encoded CTL.
    _encoded: Vec<u8>,
    /// Original complete CTL content bytes.
    _content: Vec<u8>,
    /// Position of the exact selected entry in its original entry array.
    _selected_entry: usize,
    /// Original selected-entry subject identifier.
    _subject: Vec<u8>,
    /// Original selected-entry attributes and values.
    _attributes: Vec<Attribute>,
}
/// Original CTL attribute retained as inert private bytes.
struct Attribute {
    /// Original attribute OID bytes, without the native terminator.
    _oid: Vec<u8>,
    /// Original attribute values in native order.
    _values: Vec<Vec<u8>>,
}

/// Complete historical copying or explicit unavailability, never TLS completion.
#[must_use]
pub enum NativeObservation {
    /// All supported connected-context fields were copied.
    Complete(NativeAcceptance),
    /// Partial data is destroyed and cannot be promoted.
    Unavailable(ObservationUnavailable),
}
/// One attempt's linear staging lifecycle, serialized by its owning slot.
enum State {
    /// The first certificate callback may claim the attempt.
    Fresh,
    /// Exactly one callback owns in-progress historical copying.
    Capturing,
    /// Original complete/unavailable history awaiting the one consuming receiver.
    Staged(NativeObservation),
    /// Terminal: duplicate, failure, dropped receiver or consumption cannot reopen.
    Closed,
}
/// Shared synchronization only; the receiver itself remains single and consuming.
pub(super) struct Slot(Mutex<State>);
impl fmt::Debug for Slot {
    /// Emit a constant label; never inspect native names, certificate bytes or state.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ObservationSlot([redacted])")
    }
}
impl Slot {
    /// Claim only Fresh; every duplicate or poisoned lock refuses this attempt.
    /// A duplicate atomically destroys any staged history and closes the slot.
    pub(super) fn begin(&self) -> bool {
        let Ok(mut state): LockResult<MutexGuard<'_, State>> = self.0.lock() else {
            return false;
        };
        if matches!(*state, State::Fresh) {
            *state = State::Capturing;
            true
        } else {
            *state = State::Closed;
            false
        }
    }
    /// Move one capture result only while Capturing; otherwise destroy it.
    /// A dropped/consumed/failed attempt cannot be revived by late completion.
    pub(super) fn stage(&self, observation: NativeObservation) {
        let locked: LockResult<MutexGuard<'_, State>> = self.0.lock();
        if let Ok(mut state) = locked {
            if matches!(*state, State::Capturing) {
                *state = State::Staged(observation);
            }
        }
    }
    /// Terminally close and destroy staged history; poisoning remains unusable.
    pub(super) fn close(&self) {
        let locked: LockResult<MutexGuard<'_, State>> = self.0.lock();
        if let Ok(mut state) = locked {
            *state = State::Closed;
        }
    }
}

/// Single consuming handle retained by one private configured connection owner.
#[must_use]
pub struct ObservationHandle {
    /// The sole consuming receiver's shared attempt; Drop closes it permanently.
    slot: Arc<Slot>,
}
impl ObservationHandle {
    /// Allocate fixed bookkeeping for a fresh attempt and its single receiver.
    /// This Arc allocation is infallible standard allocation; capture Vecs are not.
    pub(super) fn new() -> (Arc<Slot>, Self) {
        let slot: Arc<Slot> = Arc::new(Slot(Mutex::new(State::Fresh)));
        (Arc::clone(&slot), Self { slot })
    }
    /// Consume after full TLS completion; match original typed name and peer leaf.
    /// The caller still owns full-TLS, bracket and current-control admission.
    /// Always closes before comparison. Missing/poisoned/closed staging refuses;
    /// mismatch destroys the complete payload and returns only Binding.
    pub fn take(self, peer_leaf: &[u8], requested_name: &ServerName<'_>) -> NativeObservation {
        let Ok(mut state): LockResult<MutexGuard<'_, State>> = self.slot.0.lock() else {
            return NativeObservation::Unavailable(ObservationUnavailable::Closed);
        };
        match mem::replace(&mut *state, State::Closed) {
            State::Staged(NativeObservation::Complete(acceptance)) => {
                let leaf: Option<&Certificate> = acceptance
                    .context
                    .chains
                    .first()
                    .and_then(|chain: &Chain| chain.certificates.first());
                if !matches!(name_kind(requested_name), Ok(kind) if kind == acceptance.requested_kind)
                    || acceptance.requested_name != requested_name.to_str().as_bytes()
                    || leaf.is_none_or(|leaf: &Certificate| leaf.der != peer_leaf)
                {
                    NativeObservation::Unavailable(ObservationUnavailable::Binding)
                } else {
                    NativeObservation::Complete(acceptance)
                }
            }
            State::Staged(NativeObservation::Unavailable(reason)) => {
                NativeObservation::Unavailable(reason)
            }
            State::Fresh | State::Capturing | State::Closed => {
                NativeObservation::Unavailable(ObservationUnavailable::Closed)
            }
        }
    }
}
impl Drop for ObservationHandle {
    /// Close before releasing this receiver; late callbacks cannot publish history.
    fn drop(&mut self) {
        self.slot.close();
    }
}

/// Per-capture counters, discarded together with partial data on any refusal.
struct Budget {
    /// Sum of requested Vec payload/collection reservation bytes.
    bytes: usize,
    /// Inspected chains/certificates/entries/attributes/values/usages/string units.
    work: usize,
    /// Aggregate certificates across every connected chain.
    certificates: usize,
    /// Aggregate encoded certificate bytes, independently capped.
    der: usize,
    /// Aggregate copied CTL links.
    links: usize,
}
impl Budget {
    /// Checked monotonic aggregate accounting; a refused budget is not reused.
    /// Failure may spend counters but cannot publish a partial observation.
    fn charge(&mut self, bytes: usize, work: usize) -> Capture<()> {
        self.bytes = self
            .bytes
            .checked_add(bytes)
            .ok_or(ObservationUnavailable::Capacity)?;
        self.work = self
            .work
            .checked_add(work)
            .ok_or(ObservationUnavailable::Capacity)?;
        if self.bytes > TOTAL_BYTES || self.work > WORK {
            return Err(ObservationUnavailable::Capacity);
        }
        Ok(())
    }
    /// Reserve count elements fallibly after per-collection and aggregate checks.
    /// Returned length is zero; callers never push beyond the reserved count.
    fn vector<T>(&mut self, count: usize, cap: usize) -> Capture<Vec<T>> {
        if count > cap {
            return Err(ObservationUnavailable::Capacity);
        }
        self.charge(
            count
                .checked_mul(mem::size_of::<T>())
                .ok_or(ObservationUnavailable::Capacity)?,
            0,
        )?;
        let mut output: Vec<T> = Vec::new();
        output
            .try_reserve_exact(count)
            .map_err(|_| ObservationUnavailable::Allocation)?;
        Ok(output)
    }
    /// Check count/extent/null consistency without reading an unsupported extent.
    /// Zero count returns an empty slice without touching the pointer.
    /// # Safety
    /// For nonzero count, caller guarantees initialized aligned T elements in one
    /// live allocation, no concurrent mutation, and validity throughout returned 'a.
    /// The chosen 'a must not outlive the original native owner.
    unsafe fn array<'a, T>(
        &mut self,
        pointer: *const T,
        count: u32,
        cap: usize,
    ) -> Capture<&'a [T]> {
        let count: usize = usize::try_from(count).map_err(|_| ObservationUnavailable::Capacity)?;
        if count > cap {
            return Err(ObservationUnavailable::Capacity);
        }
        let extent: usize = count
            .checked_mul(mem::size_of::<T>())
            .ok_or(ObservationUnavailable::Capacity)?;
        if extent > usize::try_from(isize::MAX).map_err(|_| ObservationUnavailable::Capacity)? {
            return Err(ObservationUnavailable::Capacity);
        }
        if count == 0 {
            return Ok(&[]);
        }
        if pointer.is_null() {
            return Err(ObservationUnavailable::MissingField);
        }
        // SAFETY: Native owner guarantees initialized extent; count checked above.
        Ok(unsafe { slice::from_raw_parts(pointer, count) })
    }
    /// Copy an admitted native byte extent into a fallibly reserved owned vector.
    /// # Safety
    /// Nonempty input satisfies array's allocation/lifetime contract for u8 until
    /// this copy finishes; count zero permits a null or otherwise unused pointer.
    unsafe fn bytes(&mut self, pointer: *const u8, count: u32, cap: usize) -> Capture<Vec<u8>> {
        // Bulk copying is bounded by byte capacities, separately from WORK.
        // SAFETY: Caller supplies bytes' original-owner extent/lifetime contract;
        // array checks representability/capacity/nulls before forming its slice.
        let input: &[u8] = unsafe { self.array(pointer, count, cap)? };
        let mut output: Vec<u8> = self.vector(input.len(), cap)?;
        output.extend_from_slice(input);
        Ok(output)
    }
    /// Copy one native blob without interpreting its bytes.
    /// # Safety
    /// The referenced blob is initialized and its data meets bytes' extent/lifetime
    /// contract for cbData bytes under the original live native owner.
    unsafe fn blob(&mut self, blob: &CRYPT_INTEGER_BLOB) -> Capture<Vec<u8>> {
        // SAFETY: blob's initialized data extent remains live by this helper's
        // contract; bytes handles zero count and bounded fallible owned copying.
        unsafe { self.bytes(blob.pbData, blob.cbData, TOTAL_BYTES) }
    }
    /// Copy a documented native string incrementally, bounded by ITEMS and WORK.
    /// # Safety
    /// Callers instantiate only u8/u16. The pointer must be readable/aligned through
    /// its first zero terminator (or ITEMS units if longer), in one live allocation
    /// with no concurrent mutation. An opaque/reserved pointer never qualifies.
    unsafe fn text<T: Copy + Default + PartialEq>(&mut self, pointer: *const T) -> Capture<Vec<T>> {
        if pointer.is_null() {
            return Err(ObservationUnavailable::MissingField);
        }
        let mut output: Vec<T> = self.vector(ITEMS, ITEMS)?;
        for index in 0..ITEMS {
            self.charge(0, 1)?; // One unit per inspected native string unit.
            // SAFETY: Native contract promises termination. Read incrementally
            // only to its terminator, with no unbounded CStr scan or prior slice.
            let unit: T = unsafe { *pointer.add(index) };
            if unit == T::default() {
                return Ok(output);
            }
            output.push(unit);
        }
        Err(ObservationUnavailable::Capacity)
    }
    /// Preserve absent usage or copy every bounded documented usage OID.
    /// # Safety
    /// A nonnull pointer and its count-sized pointer array are initialized/live;
    /// every contained OID satisfies text's terminated-string contract.
    unsafe fn usages(&mut self, pointer: *const CTL_USAGE) -> Capture<Option<Vec<Vec<u8>>>> {
        if pointer.is_null() {
            return Ok(None);
        }
        // SAFETY: Nonnull usage record is initialized/live by usages' contract.
        let usage: &CTL_USAGE = unsafe { &*pointer };
        // SAFETY: The same native owner retains the count-sized usage array.
        let ids: &[*mut u8] =
            unsafe { self.array(usage.rgpszUsageIdentifier, usage.cUsageIdentifier, ITEMS)? };
        let mut output: Vec<Vec<u8>> = self.vector(ids.len(), ITEMS)?;
        for &id in ids {
            self.charge(0, 1)?;
            // SAFETY: Each documented usage OID obeys text's terminated-string
            // contract under the same live owner; nulls explicitly refuse.
            output.push(unsafe { self.text(id)? });
        }
        Ok(Some(output))
    }
}
/// Admit only the reviewed exact structure size; size proves no pointer validity.
fn layout<T>(reported_size: u32) -> Capture<()> {
    if usize::try_from(reported_size).ok() == Some(mem::size_of::<T>()) {
        Ok(())
    } else {
        Err(ObservationUnavailable::Unsupported)
    }
}
/// Losslessly combine native FILETIME words; no date or trust inference.
fn ticks(time: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}
/// Preserve error/info words exactly in a fixed ordered pair.
fn trust(status: CERT_TRUST_STATUS) -> [u32; 2] {
    [status.dwErrorStatus, status.dwInfoStatus]
}
/// Preserve absent/reported historical age; refuse unrecognized native BOOL forms.
fn freshness(present: i32, seconds: u32) -> Capture<Option<u32>> {
    match present {
        0 => Ok(None),
        1 => Ok(Some(seconds)),
        _ => Err(ObservationUnavailable::Unsupported),
    }
}
impl Budget {
    /// Copy optional encoded CRL bytes, retaining absence and bounded refusal.
    /// # Safety
    /// A nonnull CRL_CONTEXT and its encoded extent are initialized/live and
    /// immutable for the copy under the original native chain owner.
    unsafe fn crl(&mut self, pointer: *const CRL_CONTEXT) -> Capture<Option<Vec<u8>>> {
        if pointer.is_null() {
            return Ok(None);
        }
        // SAFETY: Nonnull CRL context and its encoded extent satisfy crl's
        // live-owner contract; bytes checks its length and allocates fallibly.
        let crl: &CRL_CONTEXT = unsafe { &*pointer };
        Ok(Some(unsafe {
            self.bytes(crl.pbCrlEncoded, crl.cbCrlEncoded, TOTAL_BYTES)?
        }))
    }
    /// Copy supported historical revocation facts; reserved pointers must be null.
    /// Unsupported data returns no partial Revocation and changes no TLS decision.
    /// # Safety
    /// A nonnull CERT_REVOCATION_INFO record is initialized/aligned/live. Supported
    /// CRL records, entries, extensions and blobs obey their documented extents and
    /// lifetime; extension OIDs are terminated strings. Neither reserved pointer
    /// needs a valid pointee: both are compared to null and never dereferenced.
    unsafe fn revocation(
        &mut self,
        pointer: *const CERT_REVOCATION_INFO,
    ) -> Capture<Option<Revocation>> {
        if pointer.is_null() {
            return Ok(None);
        }
        // SAFETY: The outer initialized record is live by revocation's contract.
        // This reference does not assert validity of either reserved pointee.
        let info: &CERT_REVOCATION_INFO = unsafe { &*pointer };
        layout::<CERT_REVOCATION_INFO>(info.cbSize)?;
        // Microsoft documents BOTH members as unused and NULL. Neither member
        // provides a readable-pointee contract, even though one is named psz*.
        // Refuse before following any other nested pointer or scanning text.
        // https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cert_revocation_info
        if !info.pvOidSpecificInfo.is_null() || !info.pszRevocationOid.is_null() {
            return Err(ObservationUnavailable::Unsupported);
        }
        let crl: Option<CrlEvidence> = if info.pCrlInfo.is_null() {
            None
        } else {
            // SAFETY: Only the documented nonnull CRL record is followed, after
            // both reserved pointer values have been refused above.
            let native: &CERT_REVOCATION_CRL_INFO = unsafe { &*info.pCrlInfo };
            layout::<CERT_REVOCATION_CRL_INFO>(native.cbSize)?;
            let selected: Option<CrlEntry> = if native.pCrlEntry.is_null() {
                None
            } else {
                // SAFETY: Supported selected entry is live under the original
                // native owner; its documented extensions obey their count.
                let entry: &CRL_ENTRY = unsafe { &*native.pCrlEntry };
                let extensions: &[CERT_EXTENSION] =
                    unsafe { self.array(entry.rgExtension, entry.cExtension, ITEMS)? };
                let mut copied: Vec<Extension> = self.vector(extensions.len(), ITEMS)?;
                for extension in extensions {
                    self.charge(0, 1)?;
                    // SAFETY: Documented OID strings and payload extents are
                    // retained by the same native owner; helpers bound the copy.
                    copied.push(Extension {
                        _oid: unsafe { self.text(extension.pszObjId)? },
                        _critical: extension.fCritical,
                        _value: unsafe { self.blob(&extension.Value)? },
                    });
                }
                // SAFETY: Native selected serial blob remains live; all copied
                // extensions are owned and no native pointer is returned.
                Some(CrlEntry {
                    _serial: unsafe { self.blob(&entry.SerialNumber)? },
                    _date: ticks(entry.RevocationDate),
                    _extensions: copied,
                })
            };
            // SAFETY: Optional base/delta contexts share the original native
            // owner and satisfy crl's documented encoded-extent contract.
            Some(CrlEvidence {
                _base: unsafe { self.crl(native.pBaseCrlContext)? },
                _delta: unsafe { self.crl(native.pDeltaCrlContext)? },
                _selected: selected,
                _delta_entry: native.fDeltaCrlEntry,
            })
        };
        Ok(Some(Revocation {
            _result: info.dwRevocationResult,
            _freshness_age_seconds: freshness(info.fHasFreshnessTime, info.dwFreshnessTime)?,
            _crl: crl,
        }))
    }
    /// Copy one complete bounded native certificate and its supported metadata.
    /// # Safety
    /// Nonnull element/context/info and supported nested pointers belong to the
    /// original live chain; encoded extents and documented strings remain readable
    /// and immutable for this call. Reserved revocation pointees are excluded.
    unsafe fn certificate(&mut self, pointer: *const CERT_CHAIN_ELEMENT) -> Capture<Certificate> {
        if pointer.is_null() {
            return Err(ObservationUnavailable::MissingField);
        }
        // SAFETY: Caller supplies the initialized nonnull chain element and
        // original native owner for every documented supported nested field.
        let element: &CERT_CHAIN_ELEMENT = unsafe { &*pointer };
        layout::<CERT_CHAIN_ELEMENT>(element.cbSize)?;
        if element.pCertContext.is_null() {
            return Err(ObservationUnavailable::MissingField);
        }
        // SAFETY: Nonnull certificate context is live by certificate's contract.
        let cert: &CERT_CONTEXT = unsafe { &*element.pCertContext };
        if cert.pCertInfo.is_null() || cert.cbCertEncoded == 0 {
            return Err(ObservationUnavailable::MissingField);
        }
        self.certificates = self
            .certificates
            .checked_add(1)
            .ok_or(ObservationUnavailable::Capacity)?;
        self.der = self
            .der
            .checked_add(
                usize::try_from(cert.cbCertEncoded)
                    .map_err(|_| ObservationUnavailable::Capacity)?,
            )
            .ok_or(ObservationUnavailable::Capacity)?;
        if self.certificates > CERTIFICATES || self.der > CERTIFICATE_TOTAL {
            return Err(ObservationUnavailable::Capacity);
        }
        // SAFETY: Nonnull initialized certificate info remains live until copy.
        let info: &CERT_INFO = unsafe { &*cert.pCertInfo };
        // SAFETY: All documented extents/strings below remain under the live
        // owner; each helper checks null/count/caps. revocation additionally
        // refuses reserved values without asserting their pointees are readable.
        Ok(Certificate {
            _encoding: cert.dwCertEncodingType,
            der: unsafe { self.bytes(cert.pbCertEncoded, cert.cbCertEncoded, CERTIFICATE_BYTES)? },
            _validity_filetime: [ticks(info.NotBefore), ticks(info.NotAfter)],
            _trust: trust(element.TrustStatus),
            _revocation: unsafe { self.revocation(element.pRevocationInfo)? },
            _issuance_usage: unsafe { self.usages(element.pIssuanceUsage)? },
            _application_usage: unsafe { self.usages(element.pApplicationUsage)? },
            _extended_error: if element.pwszExtendedErrorInfo.is_null() {
                None
            } else {
                Some(unsafe { self.text(element.pwszExtendedErrorInfo)? })
            },
        })
    }
    /// Copy an optional complete supported CTL link and its actual selected entry.
    /// Refuse missing linkage or bounds instead of returning partial evidence.
    /// # Safety
    /// Nonnull link/context/info, count-sized entries/attributes/values and byte
    /// extents remain initialized/aligned/live under the original chain owner.
    /// Selected-entry identity is compared within the array before any entry read;
    /// each documented attribute OID satisfies text's string contract.
    unsafe fn ctl(&mut self, pointer: *const CERT_TRUST_LIST_INFO) -> Capture<Option<TrustList>> {
        if pointer.is_null() {
            return Ok(None);
        }
        self.links = self
            .links
            .checked_add(1)
            .ok_or(ObservationUnavailable::Capacity)?;
        if self.links > LINKS {
            return Err(ObservationUnavailable::Capacity);
        }
        // SAFETY: Nonnull initialized CTL link is live by ctl's contract.
        let link: &CERT_TRUST_LIST_INFO = unsafe { &*pointer };
        layout::<CERT_TRUST_LIST_INFO>(link.cbSize)?;
        if link.pCtlContext.is_null() || link.pCtlEntry.is_null() {
            return Err(ObservationUnavailable::MissingField);
        }
        // SAFETY: The supported nonnull CTL context belongs to the same owner.
        let context: &CTL_CONTEXT = unsafe { &*link.pCtlContext };
        if context.pCtlInfo.is_null() || context.cbCtlEncoded == 0 || context.cbCtlContent == 0 {
            return Err(ObservationUnavailable::MissingField);
        }
        // SAFETY: CTL info and its documented count-sized entry array remain
        // initialized/live; selected-pointer identity is checked before use.
        let info: &CTL_INFO = unsafe { &*context.pCtlInfo };
        let entries: &[CTL_ENTRY] = unsafe { self.array(info.rgCTLEntry, info.cCTLEntry, WORK)? };
        self.charge(0, entries.len())?;
        let selected_entry: usize = entries
            .iter()
            .position(|entry: &CTL_ENTRY| std::ptr::eq(entry, link.pCtlEntry))
            .ok_or(ObservationUnavailable::MissingField)?;
        let entry: &CTL_ENTRY = entries
            .get(selected_entry)
            .ok_or(ObservationUnavailable::MissingField)?;
        if entry.SubjectIdentifier.cbData == 0 {
            return Err(ObservationUnavailable::MissingField);
        }
        // SAFETY: Selected entry was obtained within the admitted entry array;
        // its documented attribute extent shares that original native owner.
        let attributes: &[CRYPT_ATTRIBUTE] =
            unsafe { self.array(entry.rgAttribute, entry.cAttribute, ITEMS)? };
        let mut copied: Vec<Attribute> = self.vector(attributes.len(), ITEMS)?;
        for attribute in attributes {
            self.charge(0, 1)?;
            // SAFETY: Attribute values and their blob extents are documented
            // parts of the live selected entry; every count is bounded first.
            let values: &[CRYPT_INTEGER_BLOB] =
                unsafe { self.array(attribute.rgValue, attribute.cValue, ITEMS)? };
            let mut blobs: Vec<Vec<u8>> = self.vector(values.len(), ITEMS)?;
            for value in values {
                self.charge(0, 1)?;
                // SAFETY: value's documented data extent remains live above.
                blobs.push(unsafe { self.blob(value)? });
            }
            // SAFETY: Documented attribute OID is a terminated native string.
            copied.push(Attribute {
                _oid: unsafe { self.text(attribute.pszObjId)? },
                _values: blobs,
            });
        }
        // SAFETY: Complete encoded/content/subject extents remain live; bounded
        // helpers allocate owned copies, retaining no pointers into the CTL.
        Ok(Some(TrustList {
            _encoding: context.dwMsgAndCertEncodingType,
            _encoded: unsafe {
                self.bytes(context.pbCtlEncoded, context.cbCtlEncoded, TOTAL_BYTES)?
            },
            _content: unsafe {
                self.bytes(context.pbCtlContent, context.cbCtlContent, TOTAL_BYTES)?
            },
            _selected_entry: selected_entry,
            _subject: unsafe { self.blob(&entry.SubjectIdentifier)? },
            _attributes: copied,
        }))
    }
}
/// Called only after native SSL policy success, with the original owner alive.
/// Copy exact requested/actual names and the original native context into owned
/// history. Any unsupported/missing/over-capacity/allocation result destroys all
/// partial history and returns only Unavailable; native/TLS results are unchanged.
/// Caller supplies the exact typed-name spelling and normalized Windows input
/// used by this original callback, not a later renamed/rebound connection.
pub(super) fn capture(
    chain: &CertChain,
    requested: &[u8],
    typed_name: &ServerName<'_>,
    windows_name: &[u16],
    unix_seconds: u64,
) -> NativeObservation {
    match capture_complete(chain, requested, typed_name, windows_name, unix_seconds) {
        Ok(complete) => NativeObservation::Complete(complete),
        Err(reason) => NativeObservation::Unavailable(reason),
    }
}
/// Fallibly construct complete history or discard it; no native pointer escapes.
fn capture_complete(
    chain: &CertChain,
    requested: &[u8],
    typed_name: &ServerName<'_>,
    windows_name: &[u16],
    unix_seconds: u64,
) -> Capture<NativeAcceptance> {
    let mut budget: Budget = Budget {
        bytes: 0,
        work: 0,
        certificates: 0,
        der: 0,
        links: 0,
    };
    if requested.len() > NAME_BYTES || windows_name.len() > NAME_BYTES + 1 {
        return Err(ObservationUnavailable::Capacity);
    }
    let mut requested_name: Vec<u8> = budget.vector(requested.len(), NAME_BYTES)?;
    requested_name.extend_from_slice(requested);
    let mut supplied_name: Vec<u16> = budget.vector(windows_name.len(), NAME_BYTES + 1)?;
    supplied_name.extend_from_slice(windows_name);
    // SAFETY: CertChain owns the complete Windows allocation and all nested
    // native arrays throughout this call. Outputs contain only owned data.
    let native: &CERT_CHAIN_CONTEXT = unsafe { chain.inner.as_ref() };
    layout::<CERT_CHAIN_CONTEXT>(native.cbSize)?;
    if native.cChain == 0 {
        return Err(ObservationUnavailable::MissingField);
    }
    // SAFETY: Original native owner retains its documented connected-chain
    // pointer array; array checks count/null/extent before constructing the slice.
    let chains: &[*mut CERT_SIMPLE_CHAIN] =
        unsafe { budget.array(native.rgpChain, native.cChain, CHAINS)? };
    let mut copied: Vec<Chain> = budget.vector(chains.len(), CHAINS)?;
    for (index, &pointer) in chains.iter().enumerate() {
        budget.charge(0, 1)?;
        if pointer.is_null() {
            return Err(ObservationUnavailable::MissingField);
        }
        // SAFETY: Documented connected-chain pointee is initialized and live
        // under chain's owner; lower-quality contexts are never followed.
        let simple: &CERT_SIMPLE_CHAIN = unsafe { &*pointer };
        layout::<CERT_SIMPLE_CHAIN>(simple.cbSize)?;
        if simple.cElement == 0 || (index + 1 < chains.len() && simple.pTrustListInfo.is_null()) {
            return Err(ObservationUnavailable::MissingField);
        }
        // SAFETY: Documented count-sized elements share that native owner.
        let elements: &[*mut CERT_CHAIN_ELEMENT] =
            unsafe { budget.array(simple.rgpElement, simple.cElement, CERTIFICATES)? };
        let mut certificates: Vec<Certificate> = budget.vector(elements.len(), CERTIFICATES)?;
        for &element in elements {
            budget.charge(0, 1)?;
            // SAFETY: Each supported element and its documented nested extents
            // share chain's live owner; certificate checks nullable/capped fields.
            certificates.push(unsafe { budget.certificate(element)? });
        }
        // SAFETY: Optional documented CTL linkage shares chain's native owner.
        copied.push(Chain {
            _trust: trust(simple.TrustStatus),
            _freshness_age_seconds: freshness(
                simple.fHasRevocationFreshnessTime,
                simple.dwRevocationFreshnessTime,
            )?,
            certificates,
            _ctl: unsafe { budget.ctl(simple.pTrustListInfo)? },
        });
    }
    // Lower-quality contexts are alternatives, deliberately excluded.
    let guid: windows_sys::core::GUID = native.ChainId;
    let mut chain_id: [u8; 16] = [0; 16];
    chain_id[..4].copy_from_slice(&guid.data1.to_le_bytes());
    chain_id[4..6].copy_from_slice(&guid.data2.to_le_bytes());
    chain_id[6..8].copy_from_slice(&guid.data3.to_le_bytes());
    chain_id[8..].copy_from_slice(&guid.data4);
    Ok(NativeAcceptance {
        requested_name,
        requested_kind: name_kind(typed_name)?,
        _windows_name: supplied_name,
        _verification_unix_seconds: unix_seconds,
        _default_current_user_requested: true,
        _requested_chain_flags: super::LABORATORY_CHAIN_FLAGS,
        _requested_policy_flags: super::LABORATORY_POLICY_FLAGS,
        context: Context {
            _trust: trust(native.TrustStatus),
            _freshness_age_seconds: freshness(
                native.fHasRevocationFreshnessTime,
                native.dwRevocationFreshnessTime,
            )?,
            _create_flags: native.dwCreateFlags,
            _chain_id: chain_id,
            chains: copied,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        mem::ManuallyDrop,
        ptr::{self, NonNull},
    };

    /// All backing allocations remain live for the borrow; no native API runs.
    fn with_context<T>(connected: bool, run: impl FnOnce(&CertChain) -> T) -> T {
        let mut encoded: [u8; 3] = [0x30, 1, 0];
        let mut cert_info: CERT_INFO = CERT_INFO::default();
        let cert: CERT_CONTEXT = CERT_CONTEXT {
            dwCertEncodingType: 1,
            pbCertEncoded: encoded.as_mut_ptr(),
            cbCertEncoded: 3,
            pCertInfo: &mut cert_info,
            hCertStore: ptr::null_mut(),
        };
        let mut element: CERT_CHAIN_ELEMENT = CERT_CHAIN_ELEMENT::default();
        element.cbSize = u32::try_from(mem::size_of::<CERT_CHAIN_ELEMENT>()).expect("small layout");
        element.pCertContext = &cert;
        let mut revocation: CERT_REVOCATION_INFO = CERT_REVOCATION_INFO::default();
        revocation.cbSize =
            u32::try_from(mem::size_of::<CERT_REVOCATION_INFO>()).expect("small layout");
        element.pRevocationInfo = &mut revocation;
        let mut elements: [*mut CERT_CHAIN_ELEMENT; 1] = [&mut element];
        let mut entry: CTL_ENTRY = CTL_ENTRY::default();
        entry.SubjectIdentifier = CRYPT_INTEGER_BLOB {
            cbData: 3,
            pbData: encoded.as_mut_ptr(),
        };
        let mut info: CTL_INFO = CTL_INFO::default();
        info.cCTLEntry = 1;
        info.rgCTLEntry = &mut entry;
        let mut ctl: CTL_CONTEXT = CTL_CONTEXT::default();
        ctl.pbCtlEncoded = encoded.as_mut_ptr();
        ctl.cbCtlEncoded = 3;
        ctl.pbCtlContent = encoded.as_mut_ptr();
        ctl.cbCtlContent = 3;
        ctl.pCtlInfo = &mut info;
        let mut link: CERT_TRUST_LIST_INFO = CERT_TRUST_LIST_INFO::default();
        link.cbSize = u32::try_from(mem::size_of::<CERT_TRUST_LIST_INFO>()).expect("small layout");
        link.pCtlEntry = &mut entry;
        link.pCtlContext = &mut ctl;
        let mut first: CERT_SIMPLE_CHAIN = CERT_SIMPLE_CHAIN::default();
        first.cbSize = u32::try_from(mem::size_of::<CERT_SIMPLE_CHAIN>()).expect("small layout");
        first.cElement = 1;
        first.rgpElement = elements.as_mut_ptr();
        if connected {
            first.pTrustListInfo = &mut link;
        }
        let mut final_chain: CERT_SIMPLE_CHAIN = CERT_SIMPLE_CHAIN::default();
        final_chain.cbSize = first.cbSize;
        final_chain.cElement = 1;
        final_chain.rgpElement = elements.as_mut_ptr();
        let mut chains: [*mut CERT_SIMPLE_CHAIN; 2] = [&mut first, &mut final_chain];
        let mut context: CERT_CHAIN_CONTEXT = CERT_CHAIN_CONTEXT::default();
        context.cbSize = u32::try_from(mem::size_of::<CERT_CHAIN_CONTEXT>()).expect("small layout");
        context.cChain = if connected { 2 } else { 1 };
        context.rgpChain = chains.as_mut_ptr();
        // Deliberately invalid alternative pointer: alternatives must not be read.
        context.cLowerQualityChainContext = u32::MAX;
        let chain: ManuallyDrop<CertChain> = ManuallyDrop::new(CertChain {
            inner: NonNull::from(&mut context),
        });
        run(&chain)
    }
    /// Exercise the real capture entry with the exact original/normalized pair.
    fn captured(chain: &CertChain) -> NativeObservation {
        let name: ServerName<'_> = ServerName::try_from("Time.Example.").expect("valid DNS name");
        let supplied: Vec<u16> = "Time.Example".encode_utf16().chain(Some(0)).collect();
        capture(chain, b"Time.Example.", &name, &supplied, 1_700_000_000)
    }
    /// Complete supported single/connected contexts; ignore unusable alternative pointers.
    #[test]
    fn complete_single_and_ctl_connected_contexts_exclude_alternatives() {
        for connected in [false, true] {
            with_context(connected, |chain: &CertChain| {
                let NativeObservation::Complete(complete): NativeObservation = captured(chain)
                else {
                    panic!("complete copying")
                };
                assert_eq!(complete.context.chains.len(), if connected { 2 } else { 1 });
                assert_eq!(complete.context.chains[0]._ctl.is_some(), connected);
                assert_eq!(complete._windows_name.last(), Some(&0));
                assert_eq!(complete.requested_name, b"Time.Example.");
                assert!(complete._default_current_user_requested);
            });
        }
    }
    /// Keep differing connected native context despite identical peer-leaf bytes.
    #[test]
    fn identical_leaf_does_not_erase_different_connected_context_history() {
        with_context(true, |chain: &CertChain| {
            let NativeObservation::Complete(first): NativeObservation = captured(chain) else {
                panic!("complete context")
            };
            // SAFETY: Fixture owns both native simple chains; no prior native borrow remains.
            unsafe {
                (**(*chain.inner.as_ptr()).rgpChain.add(1))
                    .TrustStatus
                    .dwInfoStatus = 0x100;
            }
            let NativeObservation::Complete(second): NativeObservation = captured(chain) else {
                panic!("complete changed context")
            };
            assert_eq!(
                first.context.chains[0].certificates[0].der,
                second.context.chains[0].certificates[0].der
            );
            assert_ne!(
                first.context.chains[1]._trust,
                second.context.chains[1]._trust
            );
        });
    }
    /// Bind one consuming observation to original leaf/name; wrong neighbors refuse.
    #[test]
    fn callback_staging_is_consumed_once_and_binds_exact_leaf_and_typed_name() {
        with_context(false, |chain: &CertChain| {
            let name: ServerName<'_> = ServerName::try_from("Time.Example.").expect("valid name");
            let (slot, handle): (Arc<Slot>, ObservationHandle) = ObservationHandle::new();
            assert!(slot.begin());
            slot.stage(captured(chain));
            assert!(matches!(
                handle.take(&[0x30, 1, 0], &name),
                NativeObservation::Complete(_)
            ));
            assert!(!slot.begin());
            for (leaf, requested) in [
                (&[0x30, 1, 1][..], "Time.Example."),
                (&[0x30, 1, 0][..], "other.example"),
            ] {
                let (slot, handle): (Arc<Slot>, ObservationHandle) = ObservationHandle::new();
                assert!(slot.begin());
                slot.stage(captured(chain));
                let requested: ServerName<'_> =
                    ServerName::try_from(requested).expect("valid name");
                assert!(matches!(
                    handle.take(leaf, &requested),
                    NativeObservation::Unavailable(ObservationUnavailable::Binding)
                ));
            }
        });
    }
    /// Terminal attempts never reopen; late or duplicate staging cannot publish.
    #[test]
    fn duplicate_failed_late_and_missing_attempts_cannot_reopen() {
        with_context(false, |chain: &CertChain| {
            let name: ServerName<'_> = ServerName::try_from("Time.Example.").expect("valid name");
            let (slot, handle): (Arc<Slot>, ObservationHandle) = ObservationHandle::new();
            assert!(slot.begin());
            slot.stage(captured(chain));
            assert!(!slot.begin());
            assert!(matches!(
                handle.take(&[0x30, 1, 0], &name),
                NativeObservation::Unavailable(ObservationUnavailable::Closed)
            ));
            let (slot, handle): (Arc<Slot>, ObservationHandle) = ObservationHandle::new();
            assert!(slot.begin());
            drop(handle);
            slot.stage(captured(chain));
            assert!(!slot.begin());
            let (slot, handle): (Arc<Slot>, ObservationHandle) = ObservationHandle::new();
            slot.close();
            slot.stage(captured(chain));
            assert!(matches!(
                handle.take(&[0x30, 1, 0], &name),
                NativeObservation::Unavailable(ObservationUnavailable::Closed)
            ));
        });
    }
    /// Missing/over-capacity context returns unavailable instead of a partial receipt.
    #[test]
    fn missing_and_over_capacity_contexts_never_become_partial_complete() {
        with_context(false, |chain: &CertChain| {
            // SAFETY: Fixture owns writable native context; no alias is read until each mutation completes.
            unsafe {
                (*chain.inner.as_ptr()).cChain = 0;
            }
            assert!(matches!(
                captured(chain),
                NativeObservation::Unavailable(ObservationUnavailable::MissingField)
            ));
            // SAFETY: The same fixture-owned context is mutated between reads.
            unsafe {
                (*chain.inner.as_ptr()).cChain = u32::MAX;
            }
            assert!(matches!(
                captured(chain),
                NativeObservation::Unavailable(ObservationUnavailable::Capacity)
            ));
        });
    }
    /// Return the fixture-owned revocation record for a scoped mutation.
    /// No native allocation or Windows API is involved; callers restore before exit.
    /// # Safety
    /// chain comes from the active with_context callback, with its first simple
    /// chain/element and revocation record live and no outstanding native borrows.
    unsafe fn fixture_revocation(chain: &CertChain) -> *mut CERT_REVOCATION_INFO {
        // SAFETY: Caller provides the active fixture's initialized pointer graph.
        let context: &CERT_CHAIN_CONTEXT = unsafe { chain.inner.as_ref() };
        // SAFETY: The fixture has at least one initialized simple-chain pointer.
        let simple: &CERT_SIMPLE_CHAIN = unsafe { &**context.rgpChain };
        // SAFETY: The fixture has exactly one initialized element pointer.
        let element: &CERT_CHAIN_ELEMENT = unsafe { &**simple.rgpElement };
        element.pRevocationInfo
    }
    /// Non-readable reserved OID pointer refuses; null/restored captures remain complete.
    #[test]
    fn capture_refuses_reserved_revocation_oid_without_dereference() {
        with_context(false, |chain: &CertChain| {
            assert!(matches!(captured(chain), NativeObservation::Complete(_)));
            // SAFETY: Active with_context callback, between completed captures.
            let info: *mut CERT_REVOCATION_INFO = unsafe { fixture_revocation(chain) };
            // SAFETY: Only a raw pointer VALUE is installed, never dereferenced.
            // The fixture owns info; the null-positive capture above has ended.
            unsafe {
                (*info).pszRevocationOid = ptr::without_provenance::<u8>(1);
            }
            assert!(matches!(
                captured(chain),
                NativeObservation::Unavailable(ObservationUnavailable::Unsupported)
            ));
            // SAFETY: Restore the same exclusively fixture-owned reserved member.
            unsafe {
                (*info).pszRevocationOid = ptr::null();
            }
            assert!(matches!(captured(chain), NativeObservation::Complete(_)));
        });
    }
    /// Non-readable opaque pointer refuses; null/restored captures remain complete.
    #[test]
    fn capture_refuses_oid_specific_revocation_pointer_without_dereference() {
        with_context(false, |chain: &CertChain| {
            assert!(matches!(captured(chain), NativeObservation::Complete(_)));
            // SAFETY: Active with_context callback, between completed captures.
            let info: *mut CERT_REVOCATION_INFO = unsafe { fixture_revocation(chain) };
            // SAFETY: Only a non-dereferenceable VALUE is installed; no pointed-to
            // object is asserted. info itself remains a live fixture-owned record.
            unsafe {
                (*info).pvOidSpecificInfo = ptr::without_provenance_mut::<std::ffi::c_void>(1);
            }
            assert!(matches!(
                captured(chain),
                NativeObservation::Unavailable(ObservationUnavailable::Unsupported)
            ));
            // SAFETY: Restore the same exclusively fixture-owned reserved member.
            unsafe {
                (*info).pvOidSpecificInfo = ptr::null_mut();
            }
            assert!(matches!(captured(chain), NativeObservation::Complete(_)));
        });
    }
    /// Distinguish exact/over counters and preserve an unavailable allocation result.
    #[test]
    fn byte_and_work_limits_have_exact_and_over_neighbors() {
        let mut budget: Budget = Budget {
            bytes: 0,
            work: 0,
            certificates: 0,
            der: 0,
            links: 0,
        };
        assert!(budget.charge(TOTAL_BYTES, WORK).is_ok());
        assert_eq!(budget.charge(1, 0), Err(ObservationUnavailable::Capacity));
        let mut budget: Budget = Budget {
            bytes: 0,
            work: WORK,
            certificates: 0,
            der: 0,
            links: 0,
        };
        assert_eq!(budget.charge(0, 1), Err(ObservationUnavailable::Capacity));
        let (slot, handle): (Arc<Slot>, ObservationHandle) = ObservationHandle::new();
        assert!(slot.begin());
        slot.stage(NativeObservation::Unavailable(
            ObservationUnavailable::Allocation,
        ));
        let name: ServerName<'_> = ServerName::try_from("time.example").expect("valid name");
        assert!(matches!(
            handle.take(&[], &name),
            NativeObservation::Unavailable(ObservationUnavailable::Allocation)
        ));
    }
}
