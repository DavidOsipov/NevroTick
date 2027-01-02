// SPDX-License-Identifier: GPL-2.0-only
//! One bounded laboratory KE job; this module grants no product authority.
//!
//! CLI construction checks immutable endpoint/identity inputs before effects.
//! Response helpers produce only inert negotiation/cookie data. Only the Windows
//! transport child can complete the real TLS/exporter operation. Cancellation
//! and the final time observation share a serialized, consume-once commit.

use std::ffi::OsString;
use std::io::{self, Read};
use std::net::{IpAddr, SocketAddr};
#[cfg(any(windows, test))]
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

#[cfg(test)]
use garde::Validate;
use ntp_wire::{
    NtsKeAccumulator, NtsKeAccumulatorError, NtsKeExporterContext, NtsKeExporterDirection,
    NtsKeFrameLimits, NtsKeNegotiationError, NtsKeNtpv4Offer, NtsKeProgress,
    NtsKeRequestEncodeError, encode_nts_ke_ntpv4_request, negotiate_nts_ke_ntpv4,
};
use rustls_pki_types::ServerName;
#[cfg(windows)]
use windows_platform_native::{ResumeUnregistrationError, ResumeWatch};
use zeroize::Zeroizing;

mod association;
mod datagram;
#[cfg(any(windows, test))]
mod job;
#[cfg(any(windows, test))]
mod power_target;
mod process;
mod profile;
#[cfg(any(windows, test))]
mod receiving;
#[cfg(any(windows, test))]
pub(crate) use receiving::{CalendarBarrier, CatalogueBinding, SourceAttempt, SourceHistory};
#[cfg(any(windows, test))]
mod recovery;

#[cfg(windows)]
use association::AssociationCandidate;
#[cfg(any(windows, test))]
use association::AssociationOwner;
pub(crate) use association::ledger::{ControlSubmission, VerifiedRetiredControl};
#[cfg(windows)]
use managed_preview::ProtectedTimingObservationRefusal;
#[cfg(any(windows, test))]
use process::ProcessAdmission;
#[cfg(any(windows, test))]
use process::ProviderScope;
pub(crate) use response::ProtectedControlKind;

/// Process-wide one-shot admission; cached CNG providers cannot be reinitialized.
#[cfg(any(windows, test))]
static PROCESS_ADMISSION: ProcessAdmission = ProcessAdmission::new();

/// Permanent custody of the one submitted laboratory worker and its sealed outcome.
#[cfg(windows)]
static PROCESS_WORKER: job::WorkerSlot = job::WorkerSlot::new();

mod handoff;
#[cfg(any(windows, test))]
pub(super) mod managed_preview;
#[cfg(test)]
mod managed_preview_tests;
mod request;
mod response;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod transport;
mod transport_fault;

/// Maximum complete plaintext response, including record framing.
const RESPONSE_LIMIT: usize = 131_072;
/// Maximum record count, including the sole final EOM.
const RECORD_LIMIT: usize = 32_768;
/// Maximum application-owned read scratch, wiped on ordinary drop.
const SCRATCH_LIMIT: usize = 4_096;
/// Maximum opaque initial cookie count; even empty cookies consume a slot.
const COOKIE_LIMIT: usize = 8;
/// Independent defensive aggregate limit on copied cookie payload.
const COOKIE_BYTES_LIMIT: usize = 131_072;
/// Connect and full handshake share this duration from the original origin.
const HANDSHAKE_TIME: Duration = Duration::from_secs(20);
/// KE publication and ephemeral expiry share this original-origin duration.
const EXCHANGE_TIME: Duration = Duration::from_secs(60);

/// Closed failures contain no identity, endpoint, packet or library-error text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Failure {
    /// Raw CLI input fails exact admission.
    Arguments,
    /// A bounded allocation was refused.
    Allocation,
    /// Fresh monotonic time is outside a strict-before deadline.
    Deadline,
    /// Cancellation won before commit.
    Cancelled,
    /// The control lock or consume-once state is unavailable.
    Control,
    /// A process invocation was already claimed, including after its retirement.
    ProcessUsed,
    /// The invocation already spent its sole never-send preview allowance.
    PreviewSpent,
    /// The actual managed source or installed Preview definition refused admission.
    #[cfg(any(windows, test))]
    SourcePolicy(crate::SourcePolicyError),
    /// Closed request-custody or protected-response refusal; no secret payload.
    Ledger(association::ledger::LedgerError),
    /// Closed protected-datagram adapter failure, without packet or endpoint text.
    Datagram(datagram::DatagramError),
    /// Fixed encoder parameters or the actual request were rejected.
    Offer(NtsKeRequestEncodeError),
    /// Fixed framing limits were rejected before parsing.
    Limits,
    /// A response read failed with this payload-free typed category.
    Response(io::ErrorKind),
    /// The actual direct TLS wrapper supplied a bounded typed refusal.
    #[cfg(any(windows, test))]
    Tls(transport_fault::TlsFailure),
    /// The actual incremental framing operation refused its input.
    Frame(NtsKeAccumulatorError),
    /// Actual offer/response negotiation refused its input.
    Negotiation(NtsKeNegotiationError),
    /// Cookie count, aggregate size or a checked copy exceeded its budget.
    Cookies,
    /// The actual provider refused the one bounded UID/nonce entropy request.
    Entropy,
    /// The private fixed-shape request receiver refused its exact input.
    Packet(request::RequestError),
    /// An unadmitted endpoint hint or zero port was supplied.
    Endpoint,
    /// Connecting the one numeric peer failed.
    #[cfg(any(windows, test))]
    Connect(io::ErrorKind),
    /// The actual connected endpoint differs from the admitted endpoint.
    #[cfg(windows)]
    Peer,
    /// Explicit provider, verifier or TLS configuration construction failed.
    #[cfg(any(windows, test))]
    TlsSetup(transport_fault::SetupStage),
    /// The real handshake failed; arbitrary error text is not retained.
    #[cfg(any(windows, test))]
    Handshake(io::ErrorKind),
    /// Negotiated profile or original full-authentication bracket did not hold.
    #[cfg(any(windows, test))]
    TlsProfile,
    /// Complete request write or its mandatory flush failed.
    #[cfg(any(windows, test))]
    Request(io::ErrorKind),
    /// A regular same-connection exporter failed.
    #[cfg(windows)]
    Exporter,
    /// Required local close-notify flush failed.
    #[cfg(any(windows, test))]
    Shutdown(io::ErrorKind),
}

/// Admitted immutable inputs for one numeric, loopback-only laboratory job.
struct Config {
    /// Actual connection destination; no DNS or address alternative is selected.
    peer: SocketAddr,
    /// Separate, bounded original verification identity and admitted hint mapping.
    identity: String,
    /// The standard checked DNS/IP identity used by the actual TLS constructor.
    server_name: ServerName<'static>,
    /// Explicit one-shot selection; two-argument compatibility never sends UDP.
    mode: ExchangeMode,
    /// Test-only destruction witness owned by this actual checked Config.
    /// The private constructor creates it; no validation or authority is delegated.
    #[cfg(test)]
    lifetime: Arc<()>,
    /// Supply one original preparation reading in a controlled worker test.
    #[cfg(test)]
    fixture_origin: Option<Instant>,
    /// Optional bounded processing clock for the first paired job.
    #[cfg(test)]
    fixture_pair_clock: Option<Arc<receiving::PairReceivingClock>>,
    /// Checked arithmetic declaration for the controlled collector alone.
    #[cfg(test)]
    fixture_measurement: Option<crate::ExperimentalProfile>,
}

/// Closed experimental operation selection, never a production acquisition mode.
enum ExchangeMode {
    /// Default: seal the laboratory preview and expose no packet to a sender.
    Preview,
    /// Explicit request for one bounded protected loopback datagram operation.
    ProtectedDatagram,
    /// A genuine installed definition permits only the never-send Preview path.
    #[cfg(any(windows, test))]
    ManagedPreview(crate::source_policy::ConfiguredKePreview),
    /// An explicit same-process source authority permits one managed protected operation.
    ManagedProtected(crate::source_policy::ProtectedKeSource),
}

impl ExchangeMode {
    /// Borrow checked shared TLS/UDP inputs while preserving each closed operation selection.
    fn source_definition(&self) -> Option<&crate::source_policy::ConfiguredKePreview> {
        match self {
            Self::ManagedPreview(definition) => Some(definition),
            Self::ManagedProtected(source) => Some(source.definition()),
            Self::Preview | Self::ProtectedDatagram => None,
        }
    }
}

impl std::fmt::Debug for ExchangeMode {
    /// Keep managed configuration, endpoint and verification-name payloads redacted.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Preview => "Preview",
            Self::ProtectedDatagram => "ProtectedDatagram",
            #[cfg(any(windows, test))]
            Self::ManagedPreview(_) => "ManagedPreview { .. }",
            Self::ManagedProtected(_) => "ManagedProtected { .. }",
        })
    }
}

impl PartialEq for ExchangeMode {
    /// A managed mode compares its actual issued immutable configuration identity.
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Preview, Self::Preview) | (Self::ProtectedDatagram, Self::ProtectedDatagram) => {
                true
            }
            (Self::ManagedPreview(left), Self::ManagedPreview(right)) => {
                left.snapshot().same_configuration(right.snapshot())
            }
            (Self::ManagedProtected(left), Self::ManagedProtected(right)) => left
                .definition()
                .snapshot()
                .same_configuration(right.definition().snapshot()),
            _ => false,
        }
    }
}

impl Eq for ExchangeMode {}

/// Parse a numeric laboratory address without normalizing away a scope.
/// # Errors
/// Refuse non-Unicode, oversized, scoped, non-loopback and port-zero inputs.
fn probe_peer(value: OsString) -> Result<SocketAddr, Failure> {
    if value.len() > 128 {
        return Err(Failure::Arguments);
    }
    let text: String = value.into_string().map_err(|_| Failure::Arguments)?;
    if text.contains('%') {
        return Err(Failure::Arguments);
    }
    let peer: SocketAddr = text.parse().map_err(|_| Failure::Arguments)?;
    crate::lab_peer_is_valid(peer)
        .then_some(peer)
        .ok_or(Failure::Arguments)
}

/// Admit the KE endpoint and its separate bounded verification name.
/// # Errors
/// Reject either invalid argument before touching the process policy.
fn probe_target(peer: OsString, identity: OsString) -> Result<crate::KePreviewTarget, Failure> {
    if identity.len() > 253 {
        return Err(Failure::Arguments);
    }
    let name: String = identity.into_string().map_err(|_| Failure::Arguments)?;
    crate::KePreviewTarget::new(probe_peer(peer)?, &name).map_err(|_| Failure::Arguments)
}

impl Config {
    /// Admit two required arguments and at most one exact operation flag.
    /// # Errors
    /// Refuse missing/extra arguments and every unrecognized mode before effects.
    fn from_arguments(mut arguments: impl Iterator<Item = OsString>) -> Result<Self, Failure> {
        let peer = arguments.next().ok_or(Failure::Arguments)?;
        let identity = arguments.next().ok_or(Failure::Arguments)?;
        let mode = match arguments.next() {
            None => ExchangeMode::Preview,
            Some(flag) if flag == "--protected-datagram" => ExchangeMode::ProtectedDatagram,
            Some(_) => return Err(Failure::Arguments),
        };
        if arguments.next().is_some() {
            return Err(Failure::Arguments);
        }
        let mut config = Self::new(peer, identity)?;
        config.mode = mode;
        Ok(config)
    }

    /// Parse exact bounded inputs before any provider or connection is touched.
    ///
    /// Invalid Unicode, names, ports, non-loopback peers and scoped IPv6 refuse.
    ///
    /// # Errors
    /// Refuses invalid Unicode, lengths, address/name syntax, port zero, non-loopback peers
    /// and every scoped IPv6 spelling before effects.
    fn new(peer: OsString, identity: OsString) -> Result<Self, Failure> {
        let target: crate::KePreviewTarget = probe_target(peer, identity)?;
        Ok(Self {
            peer: target.peer(),
            identity: target.identity().to_owned(),
            server_name: target.server_name().clone(),
            mode: ExchangeMode::Preview,
            #[cfg(test)]
            lifetime: Arc::new(()),
            #[cfg(test)]
            fixture_origin: None,
            #[cfg(test)]
            fixture_pair_clock: None,
            #[cfg(test)]
            fixture_measurement: None,
        })
    }

    /// Derive every connection input from the actual source-issued Preview definition.
    /// Allocation is bounded by the already checked verification-name envelope.
    #[cfg(any(windows, test))]
    fn from_managed_preview(context: crate::source_policy::ConfiguredKePreview) -> Self {
        let target: crate::KePreviewTarget = context.target().clone();
        Self::from_managed_target(&target, ExchangeMode::ManagedPreview(context))
    }

    /// Derive the TLS target exclusively from the separately authorized protected selection.
    fn from_managed_protected(source: crate::source_policy::ProtectedKeSource) -> Self {
        let target: crate::KePreviewTarget = source.definition().target().clone();
        Self::from_managed_target(&target, ExchangeMode::ManagedProtected(source))
    }

    /// Keep a single checked TLS-input projection. Each managed guard verifies
    /// these fields against its own originally issued definition before use.
    fn from_managed_target(target: &crate::KePreviewTarget, mode: ExchangeMode) -> Self {
        Self {
            peer: target.peer(),
            identity: target.identity().to_owned(),
            server_name: target.server_name().clone(),
            mode,
            #[cfg(test)]
            lifetime: Arc::new(()),
            #[cfg(test)]
            fixture_origin: None,
            #[cfg(test)]
            fixture_pair_clock: None,
            #[cfg(test)]
            fixture_measurement: None,
        }
    }
}

/// One maintained structured-input rule runs inside the private constructor.
#[derive(Validate)]
#[cfg(test)]
struct ConfigCandidate<'a> {
    /// Parsed endpoint and exact bounded verification identity; no effects occur.
    #[garde(custom(config_rule))]
    values: (SocketAddr, &'a str),
}

/// Enforce the loopback and literal-identity contract before provider admission.
/// # Errors
/// Return a fixed redacted violation for invalid endpoint/name envelope.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Garde custom rules borrow fields and their unit context"
)]
#[cfg(test)]
fn config_rule(values: &(SocketAddr, &str), (): &()) -> garde::Result {
    let (peer, identity): (SocketAddr, &str) = *values;
    match crate::KePreviewTarget::new(peer, identity) {
        Ok(_) => Ok(()),
        Err(_) => Err(garde::Error::new("invalid loopback KE configuration")),
    }
}

/// Socket phase chooses a deadline, never a fresh relative timeout budget.
#[derive(Clone, Copy)]
enum IoPhase {
    /// Connect plus TLS must both finish before origin plus twenty seconds.
    Handshake,
    /// All subsequent KE work remains before origin plus sixty seconds.
    Exchange,
}

/// Serialized terminal phase; historical commit cannot be rewritten by stop.
#[derive(Clone, Copy)]
enum Phase {
    /// The sole job still has permission to prepare and commit.
    Open,
    /// Genuine KE completion was consumed; invocation currentness remains live.
    Published,
    /// Cancellation has irrevocably closed publication.
    Cancelled,
    /// Complete publication already won its final guard.
    Committed,
}

/// Explicit result of cancellation competing with the one commit point.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CancelOutcome {
    /// This call closed publication.
    Cancelled,
    /// Publication was already closed by an earlier cancellation.
    AlreadyCancelled,
    /// Historical completion already committed; this stop is too late.
    AlreadyCommitted,
}

/// One invocation's irreversible admission latch, independent of local cleanup.
struct StopScope {
    /// Only the actual stop endpoint may change this value, from false to true.
    stopped: Mutex<bool>,
    /// A wake carries no cancellation or actual-completion acknowledgement.
    wake: Arc<tokio::sync::Notify>,
}

impl StopScope {
    /// Create one fresh scope before any context can receive its custody.
    fn new() -> Self {
        Self {
            stopped: Mutex::new(false),
            wake: Arc::new(tokio::sync::Notify::new()),
        }
    }

    /// Retain this actual scope's gate without granting admission by a snapshot.
    /// # Errors
    /// Refuse a poisoned gate with the existing closed control cause.
    fn lock(&self) -> Result<ScopeGuard<'_>, Failure> {
        Ok(ScopeGuard {
            scope: self,
            stopped: self.stopped.lock().map_err(|_| Failure::Control)?,
        })
    }
}

/// Serialized access to one actual invocation's irreversible admission latch.
struct ScopeGuard<'scope> {
    /// Actual scope owning the mutex, retained for mandatory Control binding.
    scope: &'scope StopScope,
    /// The held gate prevents a concurrent stop from crossing an admitted effect.
    stopped: MutexGuard<'scope, bool>,
}

impl ScopeGuard<'_> {
    /// Inspect only the actual latch while this scope's gate remains held.
    fn is_stopped(&self) -> bool {
        *self.stopped
    }

    /// Check the actual latch while retaining the admission gate.
    /// # Errors
    /// Refuse an already stopped invocation without reopening it.
    fn ensure_open(&self) -> Result<(), Failure> {
        if self.is_stopped() {
            Err(Failure::Cancelled)
        } else {
            Ok(())
        }
    }
}

/// A stop observation closes admission; it never acknowledges work completion.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StopDisposition {
    /// This request irreversibly changed the invocation's admission latch.
    Latched,
    /// An earlier request already closed this same invocation's admission.
    AlreadyLatched,
}

/// A bounded capability can only stop its actual original invocation scope.
#[cfg(any(windows, test))]
#[derive(Clone)]
struct StopHandle {
    /// Keep the same latch alive without retaining or replacing any Control.
    scope: Arc<StopScope>,
}

#[cfg(any(windows, test))]
impl StopHandle {
    /// Latch stop once without claiming that any admitted operation returned.
    /// # Errors
    /// Refuse an unavailable scope lock with the existing closed control cause.
    fn request_stop(&self) -> Result<StopDisposition, Failure> {
        let mut stopped = self.scope.stopped.lock().map_err(|_| Failure::Control)?;
        let disposition = if *stopped {
            StopDisposition::AlreadyLatched
        } else {
            *stopped = true;
            StopDisposition::Latched
        };
        drop(stopped);
        if disposition == StopDisposition::Latched {
            self.scope.wake.notify_waiters();
        }
        Ok(disposition)
    }
}

/// An experimental monotonic chart owned by one original two-job invocation.
#[cfg(any(windows, test))]
struct ProtectedPairChart {
    /// Observation made before either job is prepared.
    origin: Instant,
}

/// One job's KE origin. Only the job and its prepared collector hold this
/// allocation. Reports retain the identity alone, never the certificate path.
#[derive(Default)]
struct KeOrigin {
    /// Issued before submission, even for jobs that fail before authentication.
    identity: Arc<()>,
    /// Written once under the phase guard on successful KE publication.
    profile: OnceLock<profile::StrictProfile>,
}

/// One transaction's immutable time bounds and serialized publication authority.
struct Control {
    /// Original full authentication shared with this job's receiving context.
    origin_ke: Arc<KeOrigin>,
    /// Selected successor accounting, written by the actual datagram adapter.
    datagram_work: Option<Arc<datagram::ProtectedDatagramWork>>,
    /// Exact pair chart, independently of the job's deadline and invocation identity.
    #[cfg(any(windows, test))]
    pair_chart: Option<Arc<ProtectedPairChart>>,
    /// Original monotonic origin; earlier supplied times cannot gain lifetime.
    origin: Instant,
    /// Connect/handshake deadline from this transaction's original origin.
    handshake_deadline: Instant,
    /// Fixed final KE reading for this component transaction only.
    #[cfg(test)]
    publication_read: Option<Instant>,
    /// Full-job deadline and candidate expiry, never reset by progress.
    expiry: Instant,
    /// Every replacement shares this actual original invocation's stop latch.
    stop_scope: Arc<StopScope>,
    /// Cancellation and commit serialize with the concrete nonblocking UDP send.
    /// General state effects remain non-I/O; no blocking operation or await is allowed.
    phase: Mutex<Phase>,
    /// Wake registered readiness waiters when cancellation closes admission.
    cancelled: Arc<tokio::sync::Notify>,
}

/// Actual scope and transaction guards retained in the sole permitted lock order.
struct ControlGuard<'control, 'scope> {
    /// This reference, not a copied phase, identifies the guarded transaction.
    control: &'control Control,
    /// Only this actual transaction's phase can be checked or changed here.
    phase: MutexGuard<'control, Phase>,
    /// Acquire this first and drop it after the local phase guard.
    scope: ScopeGuard<'scope>,
}

impl<'control> ControlGuard<'control, '_> {
    /// Check this actual owner's scope, phase and immutable deadline under both gates.
    /// # Errors
    /// Refuse stop, local cancellation/commit, pre-origin time or expired work.
    fn remaining(&self, phase: IoPhase, now: Instant) -> Result<Duration, Failure> {
        self.scope.ensure_open()?;
        match *self.phase {
            Phase::Cancelled => return Err(Failure::Cancelled),
            Phase::Committed => return Err(Failure::Control),
            Phase::Open | Phase::Published => {}
        }
        self.control.remaining_time(phase, now)
    }

    /// Require current published authority from this same guarded transaction.
    /// # Errors
    /// Preserve stop/time/phase refusal before any effect is invoked.
    fn published(&self, now: Instant) -> Result<(), Failure> {
        self.remaining(IoPhase::Exchange, now)?;
        if matches!(*self.phase, Phase::Published) {
            Ok(())
        } else {
            Err(Failure::Control)
        }
    }

    /// Publish KE once under the actual original scope and phase guards.
    /// Managed protected publication supplies its required authentication
    /// bracket. Use the same observation for expiry and completion order.
    /// # Errors
    /// Refuse closed, expired or prematurely observed completion without
    /// changing the local phase, filling the original slot or consuming
    /// a staged source endpoint. The caller keeps any rejected profile
    /// until after unlocking. Only this guard can write the slot.
    fn publish_ke(
        &mut self,
        now: Instant,
        mode: &ExchangeMode,
        pending: &mut Option<profile::StrictProfile>,
    ) -> Result<&'control profile::StrictProfile, Failure> {
        self.remaining(IoPhase::Exchange, now)?;
        let slot: &OnceLock<profile::StrictProfile> = &self.control.origin_ke.profile;
        if !matches!(*self.phase, Phase::Open) || slot.get().is_some() {
            return Err(Failure::Control);
        }
        let profile: &profile::StrictProfile = pending.as_ref().ok_or(Failure::Control)?;
        if matches!(mode, ExchangeMode::ManagedProtected(_))
            && !profile.full_authentication_bracket().is_some_and(
                |bracket: profile::FullAuthenticationBracket| bracket.completed_at(now),
            )
        {
            return Err(Failure::TlsProfile);
        }
        // The phase lock excludes another writer. Move the whole non-Clone
        // profile, with no fallible step left before endpoint publication.
        let accepted: profile::StrictProfile = pending.take().ok_or(Failure::Control)?;
        let original: &profile::StrictProfile = slot.get_or_init(|| accepted);
        *self.phase = Phase::Published;
        Ok(original)
    }

    /// Preserve the one historical commit when it wins before invocation stop.
    /// # Errors
    /// Refuse unavailable published authority without changing its phase.
    fn commit(&mut self, now: Instant) -> Result<(), Failure> {
        self.published(now)?;
        *self.phase = Phase::Committed;
        Ok(())
    }
}

/// Hold the actual scope/phase before nonblocking source-policy custody.
/// Declaration order releases Control first, including check refusal and unwind.
#[cfg(any(windows, test))]
struct ConfigurationGuard<'a> {
    /// Actual cancellation and phase owner, released before policy notifications.
    control: ControlGuard<'a, 'a>,
    /// Present only for source-issued modes that require a current definition.
    policy: Option<crate::source_policy::KePreviewPolicyGuard<'a>>,
}

#[cfg(any(windows, test))]
impl ConfigurationGuard<'_> {
    /// Observe the unchanged original deadline under every applicable owner.
    /// # Errors
    /// Preserve stopped, consumed or expired Control refusal.
    fn remaining(&self, phase: IoPhase, now: Instant) -> Result<Duration, Failure> {
        self.control.remaining(phase, now)
    }

    /// Seal one historical result without a callback or allocation under custody.
    /// # Errors
    /// Preserve original published/stop/deadline refusal without a completion.
    fn commit(&mut self, now: Instant) -> Result<(), Failure> {
        self.control.commit(now)
    }
}

#[cfg(any(windows, test))]
/// One KE publication under the original authority. Keep the guard's
/// observation alongside the endpoint issued by this same transaction.
struct KePublication<'a> {
    /// Borrow the authentication owned by this exact invocation.
    profile: &'a profile::StrictProfile,
    /// The reading which allowed the phase transition.
    observed_at: Instant,
    /// Only a managed protected association publishes a negotiated lease.
    endpoint: Option<crate::source_policy::ProtectedEndpoint>,
}

impl Config {
    /// Acquire scope, phase, then the source policy and check the actual selected endpoint.
    /// No provider, entropy, callback, allocation, retirement or join occurs here.
    /// # Errors
    /// Preserve source/revision/endpoint refusal and reject detached connection inputs.
    fn guard<'a>(
        &'a self,
        control: &'a Control,
        endpoint: Option<SocketAddr>,
    ) -> Result<ConfigurationGuard<'a>, Failure> {
        self.bind_guard(control.guard()?, endpoint)
    }

    /// Use the invocation's already-held original scope without recursive locking.
    /// # Errors
    /// Preserve original scope/phase and source-currentness refusal before producer work.
    fn guard_in<'a>(
        &'a self,
        control: &'a Control,
        scope: ScopeGuard<'a>,
        endpoint: Option<SocketAddr>,
    ) -> Result<ConfigurationGuard<'a>, Failure> {
        self.bind_guard(control.guard_in(scope)?, endpoint)
    }

    /// Couple an actual Control guard to the context owned by this closed mode.
    /// # Errors
    /// Refuse detached connection fields or current source/endpoint admission.
    fn bind_guard<'a>(
        &'a self,
        control: ControlGuard<'a, 'a>,
        endpoint: Option<SocketAddr>,
    ) -> Result<ConfigurationGuard<'a>, Failure> {
        let policy: Option<crate::source_policy::KePreviewPolicyGuard<'a>> =
            if let Some(context) = self.mode.source_definition() {
                let target: &crate::KePreviewTarget = context.target();
                if self.peer != target.peer()
                    || self.identity != target.identity()
                    || &self.server_name != target.server_name()
                {
                    return Err(Failure::Control);
                }
                Some(context.lock().map_err(Failure::SourcePolicy)?)
            } else {
                None
            };
        let guard: ConfigurationGuard<'a> = ConfigurationGuard { control, policy };
        if let Some(policy) = &guard.policy {
            policy.check(endpoint).map_err(Failure::SourcePolicy)?;
        }
        Ok(guard)
    }

    /// Publish only the actual same-owner UDP selection after complete preparation.
    /// A managed protected endpoint needs the candidate's own full handshake
    /// to have completed by the final observation under both guards.
    /// # Errors
    /// Preserve source, Control and authentication refusals before either effect.
    fn publish_ke<'a>(
        &'a self,
        control: &'a Control,
        endpoint: SocketAddr,
        profile: profile::StrictProfile,
    ) -> Result<KePublication<'a>, Failure> {
        // Drop any bounded certificate history after both guards on refusal.
        let mut pending: Option<profile::StrictProfile> = Some(profile);
        let mut guard: ConfigurationGuard<'_> = self.guard(control, Some(endpoint))?;
        let staged: Option<crate::source_policy::PreparedProtectedEndpoint<'_>> =
            if let ExchangeMode::ManagedProtected(source) = &self.mode {
                let policy: &mut crate::source_policy::KePreviewPolicyGuard<'_> =
                    guard.policy.as_mut().ok_or(Failure::Control)?;
                Some(
                    source
                        .prepare_endpoint(policy, endpoint)
                        .map_err(Failure::SourcePolicy)?,
                )
            } else {
                None
            };
        #[cfg(test)]
        let now: Instant = control.publication_read.unwrap_or_else(Instant::now);
        #[cfg(not(test))]
        let now: Instant = Instant::now();
        let original: &profile::StrictProfile =
            guard.control.publish_ke(now, &self.mode, &mut pending)?;
        Ok(KePublication {
            profile: original,
            observed_at: now,
            endpoint: staged.map(crate::source_policy::PreparedProtectedEndpoint::publish),
        })
    }
}

/// Both original Control gates are released before the source lock publishes wakes.
struct DatagramAuthorityGuard<'a> {
    /// Original `StopScope` followed by its invocation `Control`.
    control: ControlGuard<'a, 'a>,
    /// Present only with an actual issued endpoint lease, released last.
    policy: Option<crate::source_policy::ProtectedEndpointGuard<'a>>,
}

impl<'a> DatagramAuthorityGuard<'a> {
    /// Obtain currentness custody in order without waiting for policy.
    /// # Errors
    /// Preserve original Control or policy custody refusal.
    fn lock(
        control: &'a Control,
        endpoint: Option<&'a crate::source_policy::ProtectedEndpoint>,
    ) -> Result<Self, Failure> {
        let control: ControlGuard<'_, '_> = control.published_guard()?;
        let policy: Option<crate::source_policy::ProtectedEndpointGuard<'_>> = endpoint
            .map(crate::source_policy::ProtectedEndpoint::lock)
            .transpose()
            .map_err(Failure::SourcePolicy)?;
        Ok(Self { control, policy })
    }

    /// Bind the original association destination before using it at an effect.
    /// # Errors
    /// Preserve destination, configuration or retained restriction refusal.
    fn endpoint(&self, peer: SocketAddr) -> Result<(), Failure> {
        self.policy.as_ref().map_or(Ok(()), |policy| {
            policy.check(peer).map_err(Failure::SourcePolicy)
        })
    }

    /// Charge managed source and endpoint floors at the actual send boundary.
    /// # Errors
    /// Preserve a disabled, stale, premature or unavailable managed send refusal.
    fn reserve(
        &mut self,
        peer: SocketAddr,
        request: &Arc<()>,
        now: Instant,
    ) -> Result<Option<crate::source_policy::ProtectedSendStamp>, Failure> {
        self.policy
            .as_mut()
            .map(|policy| policy.reserve(peer, request, now))
            .transpose()
            .map_err(Failure::SourcePolicy)
    }

    /// Publish one verified protected control while the original Control and policy remain held.
    /// Consume the authorization issued by the exact retired receiving ledger.
    /// # Errors
    /// Preserve Stop, deadline, binding and stamp refusals before either policy record changes.
    fn commit_protected_control(
        &mut self,
        authorization: VerifiedRetiredControl<'_>,
    ) -> Result<(), Failure> {
        if !authorization.matches_control(self.control.control) {
            return Err(Failure::Control);
        }
        self.control.published(authorization.decided_at())?;
        self.policy
            .as_mut()
            .ok_or(Failure::Control)?
            .apply_control(authorization)
            .map_err(Failure::SourcePolicy)?;
        *self.control.phase = Phase::Committed;
        Ok(())
    }

    /// Check the same concrete request at Pending publication and final consumption.
    /// # Errors
    /// Refuse missing/mismatched authority, obsolete definition or policy epochs.
    fn receiving(
        &self,
        provenance: Option<(&crate::source_policy::ProtectedSendStamp, &Arc<()>)>,
    ) -> Result<(), Failure> {
        match (&self.policy, provenance) {
            (Some(policy), Some((stamp, request))) => policy
                .receiving(stamp, request)
                .map_err(Failure::SourcePolicy),
            (None, None) => Ok(()),
            _ => Err(Failure::Control),
        }
    }
}

impl Control {
    /// Measure only the original phase window. This grants no effect authority.
    /// # Errors
    /// Refuse a pre-origin reading or a reached or elapsed deadline.
    fn remaining_time(&self, phase: IoPhase, now: Instant) -> Result<Duration, Failure> {
        if now < self.origin {
            return Err(Failure::Deadline);
        }
        let deadline = match phase {
            IoPhase::Handshake => self.handshake_deadline,
            IoPhase::Exchange => self.expiry,
        };
        deadline
            .checked_duration_since(now)
            .filter(|value| !value.is_zero())
            .ok_or(Failure::Deadline)
    }

    /// Establish both finite deadlines once; arithmetic failure creates no job.
    ///
    /// # Errors
    /// Refuses monotonic deadline arithmetic overflow; creates no usable control on
    /// failure.
    fn new(start: Instant) -> Result<Self, Failure> {
        Self::new_in(start, Arc::new(StopScope::new()))
    }

    /// Bind one immutable scope while establishing the original finite deadlines.
    /// # Errors
    /// Refuse monotonic deadline arithmetic overflow without a usable Control.
    fn new_in(start: Instant, stop_scope: Arc<StopScope>) -> Result<Self, Failure> {
        let cancelled = Arc::clone(&stop_scope.wake);
        Ok(Self {
            origin_ke: Arc::new(KeOrigin::default()),
            datagram_work: None,
            #[cfg(any(windows, test))]
            pair_chart: None,
            origin: start,
            handshake_deadline: start.checked_add(HANDSHAKE_TIME).ok_or(Failure::Deadline)?,
            #[cfg(test)]
            publication_read: None,
            expiry: start.checked_add(EXCHANGE_TIME).ok_or(Failure::Deadline)?,
            stop_scope,
            phase: Mutex::new(Phase::Open),
            cancelled,
        })
    }

    /// Preserve the original phase maxima inside one immutable invocation window.
    /// The receiving owner supplies its internally captured origin and cutoff;
    /// ordinary effect guards still observe fresh time under the phase lock.
    /// # Errors
    /// Refuse deadline overflow and an empty or reversed window before effects.
    #[cfg(any(windows, test))]
    fn clamped(start: Instant, cutoff: Instant) -> Result<Self, Failure> {
        Self::clamped_in(start, cutoff, Arc::new(StopScope::new()))
    }

    /// Bind a replacement to the same actual scope without renewing its deadline.
    /// This constructor performs no admission and acquires no scope or phase lock.
    /// # Errors
    /// Refuse deadline overflow and an empty or reversed window before effects.
    #[cfg(any(windows, test))]
    fn clamped_in(
        start: Instant,
        cutoff: Instant,
        stop_scope: Arc<StopScope>,
    ) -> Result<Self, Failure> {
        if start >= cutoff {
            return Err(Failure::Deadline);
        }
        let mut control = Self::new_in(start, stop_scope)?;
        control.handshake_deadline = control.handshake_deadline.min(cutoff);
        control.expiry = control.expiry.min(cutoff);
        Ok(control)
    }

    /// Retain both actual guards in scope-then-phase order.
    /// # Errors
    /// Refuse either unavailable lock without granting current authority.
    fn guard(&self) -> Result<ControlGuard<'_, '_>, Failure> {
        self.guard_in(self.stop_scope.lock()?)
    }

    /// Consume an already-held same-scope gate without recursively locking it.
    /// # Errors
    /// Refuse a foreign scope or an unavailable actual transaction lock.
    fn guard_in<'scope>(
        &self,
        scope: ScopeGuard<'scope>,
    ) -> Result<ControlGuard<'_, 'scope>, Failure> {
        if !std::ptr::eq(scope.scope, self.stop_scope.as_ref()) {
            return Err(Failure::Control);
        }
        let phase = self.phase.lock().map_err(|_| Failure::Control)?;
        Ok(ControlGuard {
            control: self,
            scope,
            phase,
        })
    }

    /// Observe actual fresh time while holding both current-authority guards.
    /// # Errors
    /// Refuse stop, unavailable/closed local phase or an expired original deadline.
    fn remaining(&self, phase: IoPhase) -> Result<Duration, Failure> {
        self.guard()?.remaining(phase, Instant::now())
    }

    /// Retain actual scope and phase for the bounded concrete UDP send.
    /// No allocation, arbitrary callback, blocking operation or await may occur.
    /// # Errors
    /// Refuse unavailable, stopped, unpublished or expired authority.
    fn published_guard(&self) -> Result<ControlGuard<'_, '_>, Failure> {
        let guard = self.guard()?;
        guard.published(Instant::now())?;
        Ok(guard)
    }

    /// Run a bounded, non-I/O state commit under fresh published authority.
    /// Stage allocations and fallible preparation first. Explicit work charges,
    /// retirement and recovery may survive refusal; never refund them or renew
    /// authority. The effect must not re-enter either held guard.
    /// # Errors
    /// Preserve currentness or the effect's closed refusal without changing phase.
    fn with_published<T>(
        &self,
        effect: impl FnOnce(Instant) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        self.with_published_observing(Instant::now, effect)
    }

    /// Sample the trusted local clock after acquiring both actual owner guards.
    /// # Errors
    /// Preserve currentness refusal and the bounded non-reentrant effect's failure.
    fn with_published_observing<T>(
        &self,
        observe: impl FnOnce() -> Instant,
        effect: impl FnOnce(Instant) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let guard = self.guard()?;
        let now = observe();
        guard.published(now)?;
        let result = effect(now);
        drop(guard);
        result
    }

    /// Testable time observation under the same mandatory actual guards.
    /// # Errors
    /// Refuse stopped/closed authority, pre-origin time or an expired deadline.
    #[cfg(test)]
    fn remaining_at(&self, phase: IoPhase, now: Instant) -> Result<Duration, Failure> {
        self.guard()?.remaining(phase, now)
    }

    /// Consume one genuine KE completion under both still-live actual guards.
    /// # Errors
    /// Refuse stop, expiry, duplicate publication or unavailable control.
    #[cfg(test)]
    fn publish_ke(&self) -> Result<(), Failure> {
        self.publish_ke_observing(Instant::now)
    }

    /// Sample publication time only within the held actual scope and phase.
    /// # Errors
    /// Preserve currentness/duplicate refusal without partial publication.
    #[cfg(test)]
    fn publish_ke_observing(&self, observe: impl FnOnce() -> Instant) -> Result<(), Failure> {
        let mut pending: Option<profile::StrictProfile> = Some(profile::StrictProfile::component());
        let mut guard: ControlGuard<'_, '_> = self.guard()?;
        guard
            .publish_ke(observe(), &ExchangeMode::Preview, &mut pending)
            .map(|_| ())
    }

    /// Exercise the same publication rule at an independently selected test time.
    /// # Errors
    /// Refuse stopped, closed or expired authority without changing local phase.
    #[cfg(test)]
    fn publish_ke_at(&self, now: Instant) -> Result<(), Failure> {
        self.publish_ke_observing(|| now)
    }

    /// Commit after a fresh time observation under both actual authority guards.
    /// # Errors
    /// Refuse stopped, closed or expired authority without creating a commit.
    fn commit(&self) -> Result<(), Failure> {
        self.guard()?.commit(Instant::now())
    }

    /// Exercise the same commit rule at an independent boundary time.
    /// # Errors
    /// Refuse stopped, closed or expired authority without changing local phase.
    #[cfg(test)]
    fn commit_at(&self, now: Instant) -> Result<(), Failure> {
        self.guard()?.commit(now)
    }

    /// Close new publication, explicitly distinguishing a stop after commit.
    ///
    /// # Errors
    /// Refuses a poisoned control lock; an existing commit remains explicitly distinguished
    /// from cancellation.
    fn cancel(&self) -> Result<CancelOutcome, Failure> {
        let mut state = self.phase.lock().map_err(|_| Failure::Control)?;
        let outcome = match *state {
            Phase::Open | Phase::Published => {
                *state = Phase::Cancelled;
                CancelOutcome::Cancelled
            }
            Phase::Cancelled => CancelOutcome::AlreadyCancelled,
            Phase::Committed => CancelOutcome::AlreadyCommitted,
        };
        drop(state);
        if outcome != CancelOutcome::AlreadyCommitted {
            self.cancelled.notify_waiters();
        }
        Ok(outcome)
    }
}

/// Inert owned negotiation result; this type proves no successful TLS operation.
struct Reply {
    /// Opaque initial cookies, copied only within the count/aggregate limits.
    cookies: Vec<Zeroizing<Vec<u8>>>,
    /// Prospective admitted UDP endpoint; no UDP operation occurs here.
    udp: SocketAddr,
    /// Literal protocol/AEAD/direction metadata for the actual C2S exporter.
    c2s_context: NtsKeExporterContext,
    /// Separate direction metadata for the actual S2C exporter.
    s2c_context: NtsKeExporterContext,
}

/// Encode the actual sole offer into exactly sixteen caller-owned bytes.
///
/// # Errors
/// Propagates rejection of fixed limits or the actual request encoder; no unchecked offer
/// is returned.
fn encode_offer(storage: &mut [u8; 16]) -> Result<NtsKeNtpv4Offer<'_>, Failure> {
    let limits = NtsKeFrameLimits::new(16, 3).map_err(|_| Failure::Limits)?;
    encode_nts_ke_ntpv4_request(&[15], storage, limits).map_err(Failure::Offer)
}

/// Admit hints only against this invocation's existing identity-to-peer mapping.
///
/// # Errors
/// Refuses an unmapped server hint or explicit zero port; returns no alternative address or
/// DNS effect.
fn endpoint(
    config: &Config,
    server: Option<&str>,
    port: Option<u16>,
) -> Result<SocketAddr, Failure> {
    if let Some(server) = server {
        let admitted = match server.parse::<IpAddr>() {
            Ok(address) => address == config.peer.ip(),
            Err(_) => server.eq_ignore_ascii_case(&config.identity),
        };
        if !admitted {
            return Err(Failure::Endpoint);
        }
    }
    let port = port.unwrap_or(123);
    if port == 0 {
        return Err(Failure::Endpoint);
    }
    Ok(SocketAddr::new(config.peer.ip(), port))
}

/// Copy at most eight cookies with checked aggregate size and zeroizing owners.
///
/// # Errors
/// Refuses a ninth cookie, aggregate overflow/excess or allocation failure; partial copies
/// are wiped on ordinary drop.
fn copy_cookies<'a>(
    cookies: impl Iterator<Item = &'a [u8]>,
) -> Result<Vec<Zeroizing<Vec<u8>>>, Failure> {
    let mut owned = Vec::new();
    owned
        .try_reserve_exact(COOKIE_LIMIT)
        .map_err(|_| Failure::Allocation)?;
    let mut total = 0_usize;
    for cookie in cookies {
        if owned.len() == COOKIE_LIMIT {
            return Err(Failure::Cookies);
        }
        total = total.checked_add(cookie.len()).ok_or(Failure::Cookies)?;
        if total > COOKIE_BYTES_LIMIT {
            return Err(Failure::Cookies);
        }
        let mut copy = Zeroizing::new(Vec::new());
        copy.try_reserve_exact(cookie.len())
            .map_err(|_| Failure::Allocation)?;
        copy.extend_from_slice(cookie);
        owned.push(copy);
    }
    Ok(owned)
}

/// Read one real response without conflating EOM with EOF or reading past EOM.
///
/// The reader owns live time/cancellation admission. Every I/O error, including
/// interruption, refuses without retry. This helper never creates TLS authority.
///
/// # Errors
/// Refuses allocation, limits, read/interruption, incomplete or invalid framing,
/// negotiation, cookie-copy and endpoint failures.
fn read_response(
    reader: &mut impl Read,
    config: &Config,
    offer: &NtsKeNtpv4Offer<'_>,
) -> Result<Reply, Failure> {
    let mut storage = Zeroizing::new(Vec::new());
    storage
        .try_reserve_exact(RESPONSE_LIMIT)
        .map_err(|_| Failure::Allocation)?;
    storage.resize(RESPONSE_LIMIT, 0);
    let mut scratch = Zeroizing::new([0_u8; SCRATCH_LIMIT]);
    let limits =
        NtsKeFrameLimits::new(RESPONSE_LIMIT, RECORD_LIMIT).map_err(|_| Failure::Limits)?;
    let mut accumulator = NtsKeAccumulator::new(&mut storage, limits).map_err(Failure::Frame)?;
    loop {
        let count = reader
            .read(scratch.as_mut())
            .map_err(|error| transport_fault::response_error(&error))?;
        if count == 0 {
            break;
        }
        let bytes = scratch.get(..count).ok_or(Failure::Control)?;
        if accumulator.push(bytes).map_err(Failure::Frame)? == NtsKeProgress::EndOfMessage {
            break;
        }
    }
    let message = accumulator.finish().map_err(Failure::Frame)?;
    let negotiation = negotiate_nts_ke_ntpv4(offer, message).map_err(Failure::Negotiation)?;
    Ok(Reply {
        cookies: copy_cookies(negotiation.cookies())?,
        udp: endpoint(config, negotiation.server_hint(), negotiation.port_hint())?,
        c2s_context: negotiation.exporter_context(NtsKeExporterDirection::ClientToServer),
        s2c_context: negotiation.exporter_context(NtsKeExporterDirection::ServerToClient),
    })
}

/// Payload-free historical completion after all secret/native owners drop.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Summary {
    /// Checked pool entries immediately before the selected operation.
    cookies: usize,
    /// Actual aggregate opaque cookie payload bytes.
    cookie_bytes: usize,
    /// Complete request length; transmission is reported separately and explicitly.
    packet_bytes: usize,
    /// A complete local datagram send returned; this asserts no peer delivery.
    transmitted: bool,
}

/// One actual terminal mode; protected provenance moves with its success.
/// Neither variant grants numerical eligibility, source agreement or clock authority.
#[cfg(any(windows, test))]
enum InvocationCompletion {
    /// Preparation completed without a protected send or authenticated observation.
    Preview(Summary),
    /// Same never-send result with its actual source definition retained after commit.
    ManagedPreview(Box<handoff::ManagedPreviewHistory>),
    /// One genuine committed exchange, detached from all live native/secret owners.
    Protected(Box<datagram::ProtectedHistory>),
    /// The actual managed protected result and its original committed source revision.
    ManagedProtected(Arc<datagram::ManagedProtectedHistory>),
    /// A committed, control-only historical effect from the private scripted worker.
    #[cfg(test)]
    ManagedProtectedControl(association::ledger::AppliedProtectedControl),
    /// Closed second operation, with the original correlation-only NAK observation.
    ManagedSuccessor(Box<ManagedSuccessorTerminal>),
}

/// Terminal historical effect issued after the second adapter retires.
enum ManagedSuccessorEffect<Ordinary = Arc<datagram::ManagedProtectedHistory>> {
    /// Genuine authenticated ordinary commit.
    Ordinary(Ordinary),
    /// The exact restriction committed by the source and endpoint policy owner.
    Restriction(association::ledger::AppliedProtectedControl),
}

/// Terminal operation result and the independently observed recovery indication.
struct ManagedSuccessorTerminal<Ordinary = Arc<datagram::ManagedProtectedHistory>> {
    /// Preserve original operation and cleanup failures beside any earlier receipts.
    result: Result<ManagedSuccessorEffect<Ordinary>, Failed>,
    /// Earliest admitted NAK across the original earned continuations.
    first_nak_at: Option<Instant>,
    /// Unspent checkout, frame and byte budgets from this actual association.
    remaining_association_work: Option<(usize, usize, usize)>,
}

#[cfg(test)]
impl InvocationCompletion {
    /// Borrow only the existing bounded CLI counts without exposing or copying history.
    fn summary(&self) -> Option<&Summary> {
        match self {
            Self::Preview(summary) => Some(summary),
            Self::ManagedPreview(history) => Some(history.summary()),
            Self::Protected(history) => Some(history.summary()),
            Self::ManagedProtected(history) => Some(history.summary()),
            Self::ManagedProtectedControl(_) | Self::ManagedSuccessor(_) => None,
        }
    }
}

/// Primary operation failure and a separately retained cancellation failure.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Failed {
    /// Original operation failure, never replaced by cleanup.
    primary: Failure,
    /// Secondary failure flushing TLS closure after a primary operation failed.
    cleanup: Option<Failure>,
    /// A separate failure closing publication admission after the operation.
    admission_cleanup: Option<Failure>,
}

#[cfg(any(windows, test))]
impl From<Failure> for Failed {
    /// Retain one original failure before any additional cleanup was attempted.
    fn from(primary: Failure) -> Self {
        Self {
            primary,
            cleanup: None,
            admission_cleanup: None,
        }
    }
}

/// Drive the actual one-shot invocation with its original Control and selected producer.
/// All association/invocation custody retires before the outer provider/Config owner.
/// # Errors
/// Preserve original operation and secondary cleanup facts without a retry or new Control.
#[cfg(any(windows, test))]
fn drive_invocation_with<'scope, P: recovery::Producer>(
    config: &'scope Config,
    provider: &'scope ProviderScope<'scope>,
    control: Control,
    producer: &mut P,
) -> Result<InvocationCompletion, Failed> {
    let mut invocation =
        recovery::Invocation::one_shot(config, provider, control).map_err(Failed::from)?;
    drive_prepared_invocation(&mut invocation, producer)
}

/// Run the selected successor through the actual worker's first-history checkpoint.
/// # Errors
/// Preserve original admission, operation and retirement refusal from the shared drive.
#[cfg(test)]
fn drive_successor_fixture<'scope, P: recovery::Producer>(
    config: &'scope Config,
    provider: &'scope ProviderScope<'scope>,
    control: Control,
    producer: &mut P,
    writer: job::FirstReceiptWriter<'scope>,
) -> job::Operation {
    drive_with_first_receipt(config, provider, control, producer, writer)
}

/// Drive the one-KE route with the exact original worker receipt destination.
/// # Errors
/// Preserve original preparation and adapter refusals.
fn drive_with_first_receipt<'scope, P: recovery::Producer>(
    config: &'scope Config,
    provider: &'scope ProviderScope<'scope>,
    control: Control,
    producer: &mut P,
    writer: job::FirstReceiptWriter<'scope>,
) -> job::Operation {
    let mut invocation: recovery::Invocation<'scope> =
        recovery::Invocation::one_shot(config, provider, control).map_err(Failed::from)?;
    invocation.retain_first_with(writer).map_err(Failed::from)?;
    drive_prepared_invocation(&mut invocation, producer)
}

/// Drive one checked invocation without substituting a renewed Control or result.
/// # Errors
/// Preserve original operation and secondary cleanup facts.
#[cfg(any(windows, test))]
fn drive_prepared_invocation<P: recovery::Producer>(
    invocation: &mut recovery::Invocation<'_>,
    producer: &mut P,
) -> job::Operation {
    match recovery::step_with(invocation, producer) {
        Ok(recovery::Step::Complete(summary)) => Ok(summary),
        Err(failure) => Err(failure),
        Ok(recovery::Step::Closed(end)) => Err(match invocation.last_failure() {
            Some(failure) => *failure,
            None => Failed::from(match end {
                recovery::End::Window | recovery::End::Arithmetic => Failure::Deadline,
                recovery::End::Context(_, cause) => cause,
                recovery::End::Stopped => Failure::Cancelled,
                recovery::End::Control
                | recovery::End::Completed
                | recovery::End::Failure
                | recovery::End::Transactions
                | recovery::End::Contexts
                | recovery::End::Refusals
                | recovery::End::Observations
                | recovery::End::Jitter(_) => Failure::Control,
            }),
        }),
        Ok(recovery::Step::Deferred(_)) => Err(match invocation.last_failure() {
            Some(failure) => *failure,
            None => Failed::from(Failure::Control),
        }),
    }
}

/// Wire the observed Windows invocation to its original one-shot stop scope.
/// # Errors
/// Preserve caller-context, preparation and registration refusal before submission.
#[cfg(windows)]
fn run_with_power_observer(config: Config) -> Result<ObservedInvocation, ObserverStartError> {
    run_observing(
        config,
        &PROCESS_WORKER,
        subscribe_power_observer,
        job::SubmissionReservation::try_submit,
    )
}

/// One checked lease and reservation for the same prepared invocation.
#[cfg(any(windows, test))]
struct ManagedObservedJob<'target> {
    /// Original prepared Control and actual worker reservation.
    reservation: job::SubmissionReservation,
    /// Keeps the power delivery target bound until collection finishes.
    active: power_target::ActivePower<'target>,
    /// The exact Stop handle for an unconfirmed collection.
    stop: StopHandle,
    /// Exact authority for consuming any normally joined ordinary receipts.
    receiving: receiving::ManagedReceivingContext,
}

/// Use the observer's epoch across original Control preparation and reservation.
/// Transfer one pre-acquisition revision to the collector before reserving the
/// worker. Absence permits authenticated collection but cannot update Core.
/// Bind any source attempt to this job's original start before reserving a slot.
/// # Errors
/// Preserve caller, deadline, slot, source and power binding refusals before spawn.
#[cfg(any(windows, test))]
fn prepare_managed_observed<'target>(
    config: Config,
    cutoff: Option<Instant>,
    worker: &job::ManagedWorker,
    target: &'target power_target::PowerTarget,
    pair: Option<managed_preview::PairPreparation<'_>>,
    mapping: Option<receiving::HistoryMappingLease>,
    history: Option<&mut SourceAttempt<'_>>,
) -> Result<ManagedObservedJob<'target>, ObserverStartError> {
    let power_refusal =
        |failure: Failed| ObserverStartError::Preparation(RunFailed::Preparation(failure));
    let attempt: power_target::PreparedPower<'_> = target
        .prepare()
        .map_err(Failed::from)
        .map_err(power_refusal)?;
    #[cfg(test)]
    let pair_clock: Option<Arc<receiving::PairReceivingClock>> =
        config.fixture_pair_clock.as_ref().map(Arc::clone);
    // Keep the declaration with this invocation's collector, outside worker custody.
    #[cfg(test)]
    let (config, declaration): (Config, Option<crate::ExperimentalProfile>) = {
        let mut config: Config = config;
        let declaration: Option<crate::ExperimentalProfile> = config.fixture_measurement.take();
        (config, declaration)
    };
    let prepared: job::PreparedInvocation =
        prepare_synchronous(config, cutoff).map_err(ObserverStartError::Preparation)?;
    // Keep only the preceding checked boundary in the collector. Chart
    // validation below must succeed before either owner can reserve work.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    let preceding: Option<
        Result<receiving::AcquisitionBoundary, receiving::ProtectedReceiptAdmission>,
    > = pair
        .as_ref()
        .and_then(managed_preview::PairPreparation::preceding_capture);
    let prepared: job::PreparedInvocation = match pair {
        Some(member) => prepared
            .bind_pair_chart(member)
            .map_err(Failed::from)
            .map_err(power_refusal)?,
        None => prepared,
    };
    let receiving: receiving::ManagedReceivingContext = prepared
        .managed_receiving(mapping)
        .ok_or_else(|| power_refusal(Failed::from(Failure::Control)))?;
    #[cfg(test)]
    let receiving: receiving::ManagedReceivingContext = receiving
        .with_pair_clock(pair_clock)
        .with_fixture_measurement(declaration);
    let receiving: receiving::ManagedReceivingContext = match history {
        Some(attempt) => receiving
            .bind_history(
                attempt,
                #[cfg(any(windows, all(test, target_os = "linux")))]
                preceding,
            )
            .map_err(|_| power_refusal(Failed::from(Failure::Control)))?,
        None => receiving,
    };
    let reservation: job::SubmissionReservation =
        worker
            .try_reserve(prepared)
            .map_err(|error: job::SubmitError| {
                ObserverStartError::Preparation(RunFailed::Submission(error))
            })?;
    let (active, stop): (power_target::ActivePower<'_>, StopHandle) =
        attempt.activate(&reservation).map_err(power_refusal)?;
    Ok(ManagedObservedJob {
        reservation,
        active,
        stop,
        receiving,
    })
}

/// One exact current-process presentation query outcome.
#[cfg(windows)]
type ProcessLeapPresentationRead = Result<
    windows_platform_native::LeapPresentation,
    windows_platform_native::LeapPresentationError,
>;

/// One exact result from the Windows adjustment getter.
#[cfg(windows)]
type ClockAdjustmentRead = Result<windows_platform_native::ClockAdjustment, u32>;

#[cfg(windows)]
use crate::clock_capture::RawClockAdjustment;

/// A native observation, or field values local to joined-worker tests.
#[cfg(windows)]
#[derive(Clone, Copy)]
enum ManagedAdjustmentRead {
    /// The original outcome of the native getter.
    Native(ClockAdjustmentRead),
    /// Scripted successful settings cannot be reported as a native read.
    #[cfg(test)]
    Scripted(RawClockAdjustment),
}

#[cfg(windows)]
impl ManagedAdjustmentRead {
    /// Compare the same three raw fields for native and scripted input.
    ///
    /// # Errors
    /// Return the original Win32 code on a failed native read.
    const fn settings(self) -> Result<RawClockAdjustment, u32> {
        match self {
            Self::Native(Ok(read)) => Ok(RawClockAdjustment {
                adjustment: read.adjustment(),
                increment: read.increment(),
                periodic_adjustment_disabled: read.periodic_adjustment_disabled(),
            }),
            Self::Native(Err(code)) => Err(code),
            #[cfg(test)]
            Self::Scripted(settings) => Ok(settings),
        }
    }
}

/// The original owner's clock-reading edge around one managed job.
#[cfg(windows)]
#[derive(Clone, Copy)]
enum ManagedClockEdge {
    /// Finish the clock bracket after settings and before submission.
    Opening,
    /// Begin the clock bracket after join and before settings.
    Closing,
}

/// Same owner-thread clock reader at both original job boundaries.
#[cfg(windows)]
type ManagedClockReader<'a> = dyn FnMut(ManagedClockEdge) -> ManagedClockRead + 'a;

/// The independent raw read results at one boundary of the original managed job.
#[cfg(windows)]
#[derive(Clone, Copy)]
struct ManagedClockRead {
    /// Original read of this process's leap-second presentation.
    presentation: ProcessLeapPresentationRead,
    /// Original setting or refusal from the system clock adjustment getter.
    adjustment: ManagedAdjustmentRead,
    /// Original QPC bracket and raw FILETIME or the precise native read failure.
    job_clock:
        Result<crate::clock_capture::JobClockBracket, windows_platform_native::ClockReadError>,
}

/// Compare the original compatibility and adjustment settings at two ordered read sites.
/// Each site's raw clock bracket has separate receiving and ordering checks.
/// # Errors
/// Preserve failed or unsupported presentation before checking adjustment.
/// Refuse an adjustment read failure or a change in any of its three fields.
#[cfg(windows)]
fn check_managed_clock_settings(
    [before, after]: [ManagedClockRead; 2],
) -> Result<RawClockAdjustment, ProtectedTimingObservationRefusal> {
    use ProtectedTimingObservationRefusal::{
        AdjustmentChanged, AdjustmentReadFailed, PresentationReadFailed, UnsupportedPresentation,
    };
    use windows_platform_native::LeapPresentation::Compatibility;

    match (before.presentation, after.presentation) {
        (Ok(Compatibility), Ok(Compatibility)) => (),
        (Ok(_), Ok(_)) => return Err(UnsupportedPresentation),
        (Err(_), _) | (_, Err(_)) => return Err(PresentationReadFailed),
    }
    match (before.adjustment.settings(), after.adjustment.settings()) {
        (Ok(opening), Ok(closing)) if opening == closing => Ok(closing),
        (Ok(_), Ok(_)) => Err(AdjustmentChanged),
        (Err(_), _) | (_, Err(_)) => Err(AdjustmentReadFailed),
    }
}

/// Check the original job observations before comparing either packet span.
///
/// # Errors
/// Preserve the settings refusal or the original native clock read failure.
#[cfg(windows)]
fn check_managed_job_clock_reads(
    reads: Option<[ManagedClockRead; 2]>,
) -> Result<crate::clock_capture::JobClockEvidence, ProtectedTimingObservationRefusal> {
    let [opening, closing]: [ManagedClockRead; 2] =
        reads.ok_or(ProtectedTimingObservationRefusal::PresentationUnavailable)?;
    let adjustment: RawClockAdjustment = check_managed_clock_settings([opening, closing])?;
    let first: crate::clock_capture::JobClockBracket = opening
        .job_clock
        .map_err(ProtectedTimingObservationRefusal::OpeningClockRead)?;
    let last: crate::clock_capture::JobClockBracket = closing
        .job_clock
        .map_err(ProtectedTimingObservationRefusal::ClosingClockRead)?;
    Ok(crate::clock_capture::JobClockEvidence {
        brackets: [first, last],
        adjustment,
    })
}

/// Read the QPC bracket and FILETIME on the job-facing side of the settings queries.
/// Each result remains independent. No time mapping is calculated here.
#[cfg(windows)]
fn read_managed_clock(edge: ManagedClockEdge) -> ManagedClockRead {
    use crate::clock_capture::JobClockBracket;
    use windows_platform_native::{
        ClockReadError, read_clock_adjustment, read_clock_coordinates, read_leap_presentation,
    };

    let settings = || -> (ProcessLeapPresentationRead, ManagedAdjustmentRead) {
        (
            read_leap_presentation(),
            ManagedAdjustmentRead::Native(read_clock_adjustment()),
        )
    };
    let bracket = || read_clock_coordinates().map(JobClockBracket::from_windows);
    let (presentation, adjustment, job_clock): (
        ProcessLeapPresentationRead,
        ManagedAdjustmentRead,
        Result<JobClockBracket, ClockReadError>,
    ) = match edge {
        ManagedClockEdge::Opening => {
            let (presentation, adjustment): (ProcessLeapPresentationRead, ManagedAdjustmentRead) =
                settings();
            (presentation, adjustment, bracket())
        }
        ManagedClockEdge::Closing => {
            let job_clock: Result<JobClockBracket, ClockReadError> = bracket();
            let (presentation, adjustment): (ProcessLeapPresentationRead, ManagedAdjustmentRead) =
                settings();
            (presentation, adjustment, job_clock)
        }
    };
    ManagedClockRead {
        presentation,
        adjustment,
        job_clock,
    }
}

/// Preserve the prepared receiver for tests without modeled post-join captures.
#[cfg(test)]
fn unmodified_receiving(
    receiving: receiving::ManagedReceivingContext,
    _: &job::ReceivingOutcome,
) -> receiving::ManagedReceivingContext {
    receiving
}

/// Enclose the original submission and normal joined take in raw clock reads.
/// Callers retain the original power owner across this operation. An alternate
/// backend can omit the reads. The observations grant no mapping or continuity.
/// # Errors
/// Preserve elapsed preparation, submission, collection and abnormal-join
/// refusals without a closing read or a fabricated receiving outcome.
/// A normally joined successor retains both reads alongside its own terminal outcome.
#[cfg(any(windows, test))]
fn receive_managed_submission(
    reservation: job::SubmissionReservation,
    submit: impl FnOnce(job::SubmissionReservation) -> Result<job::SubmittedJob, job::SubmitError>,
    #[cfg(not(test))] receiving: &receiving::ManagedReceivingContext,
    #[cfg(test)] receiving: receiving::ManagedReceivingContext,
    power: &power_target::ActivePower<'_>,
    history: Option<(&mut SourceAttempt<'_>, job::ProtectedRequests)>,
    #[cfg(windows)] read_clock: &mut Option<&mut ManagedClockReader<'_>>,
    #[cfg(test)] capture: impl FnOnce(
        receiving::ManagedReceivingContext,
        &job::ReceivingOutcome,
    ) -> receiving::ManagedReceivingContext,
) -> Result<datagram::ReceivedInvocation, RunFailed> {
    #[cfg(windows)]
    let finish_clock_read = read_clock.as_mut().map(|read| {
        let before: ManagedClockRead = read(ManagedClockEdge::Opening);
        move || [before, read(ManagedClockEdge::Closing)]
    });
    // Ordinary callers have no qualified date and coherence declaration.
    #[cfg(not(test))]
    let declaration: Option<crate::ExperimentalProfile> = None;
    #[cfg(test)]
    let declaration: Option<crate::ExperimentalProfile> = receiving.fixture_measurement();
    reservation
        .check_submission_time()
        .map_err(RunFailed::Preparation)?;
    let joined: job::ReceivingOutcome = submit(reservation)
        .map_err(RunFailed::Submission)?
        .receive()
        .map_err(RunFailed::Collection)?;
    #[cfg(test)]
    let receiving: &receiving::ManagedReceivingContext = &capture(receiving, &joined);
    receive_managed_joined(
        joined,
        declaration,
        receiving,
        power,
        history,
        #[cfg(windows)]
        || finish_clock_read.map(|mut finish| finish()),
    )
}

/// Consume a normally retired acquisition, retaining the same original power
/// owner until the optional persistent source history decision has finished.
/// Carry the authorized plan independently of the work recorded by the worker.
/// # Errors
/// Preserve the original abnormal join or operation refusal.
#[cfg(any(windows, test))]
fn receive_managed_joined(
    joined: job::ReceivingOutcome,
    declaration: Option<crate::ExperimentalProfile>,
    receiving: &receiving::ManagedReceivingContext,
    power: &power_target::ActivePower<'_>,
    history: Option<(&mut SourceAttempt<'_>, job::ProtectedRequests)>,
    #[cfg(windows)] closing_reads: impl FnOnce() -> Option<[ManagedClockRead; 2]>,
) -> Result<datagram::ReceivedInvocation, RunFailed> {
    let declaration: Option<crate::ExperimentalProfile> =
        receiving.history_measurement().or(declaration);
    let mut received: datagram::ReceivedInvocation = datagram::receive_joined(
        joined,
        declaration,
        Some(receiving::ManagedReceiving::Observed {
            context: receiving,
            power,
        }),
        #[cfg(windows)]
        closing_reads,
    )?;
    if let (Some((attempt, requested)), datagram::ReceivedInvocation::ManagedSuccessor(original)) =
        (history, &mut received)
    {
        original.finish_source_history(receiving, power, attempt, requested);
    }
    Ok(received)
}

/// Carry one source-bound managed submission through its original power observer
/// and actual join. Keep the worker through the original history decision
/// and the numerical attempt until after observer retirement.
/// # Errors
/// Preserve the same checked preparation and registration refusals as the probe.
#[cfg(any(windows, test))]
fn run_managed_observed<Close: FnOnce() -> Result<(), NonZeroU32>>(
    (config, mapping, owner_cutoff): (
        Config,
        Option<receiving::HistoryMappingLease>,
        Option<Instant>,
    ),
    (history, requested): (&mut SourceAttempt<'_>, job::ProtectedRequests),
    worker: impl std::borrow::Borrow<job::ManagedWorker>,
    subscribe: impl FnOnce(Arc<power_target::PowerTarget>) -> Result<Close, ()>,
    submit: impl FnOnce(job::SubmissionReservation) -> Result<job::SubmittedJob, job::SubmitError>,
    #[cfg(test)] captures: impl FnOnce(
        receiving::ManagedReceivingContext,
        &job::ReceivingOutcome,
    ) -> receiving::ManagedReceivingContext,
    #[cfg(windows)] mut read_clock: Option<&mut ManagedClockReader<'_>>,
) -> Result<ObservedInvocation, ObserverStartError> {
    let target: Arc<power_target::PowerTarget> = Arc::new(power_target::PowerTarget::new());
    let ManagedObservedJob {
        reservation,
        active,
        stop,
        receiving,
    } = prepare_managed_observed(
        config,
        owner_cutoff,
        worker.borrow(),
        &target,
        None,
        mapping,
        Some(history),
    )?;
    let close: Close =
        subscribe(Arc::clone(&target)).map_err(|()| ObserverStartError::Registration)?;
    let result: Result<datagram::ReceivedInvocation, RunFailed> = receive_managed_submission(
        reservation,
        submit,
        #[cfg(not(test))]
        &receiving,
        #[cfg(test)]
        receiving,
        &active,
        Some((history, requested)),
        #[cfg(windows)]
        &mut read_clock,
        #[cfg(test)]
        captures,
    );
    // The slot releases its reference on join, before the receiver publishes.
    // Release the one-job owner here. A lender or unjoined slot keeps its own.
    drop(worker);
    Ok(finish_observing(result, &stop, Some(active), close))
}

/// Register one persistent native callback for the target's owning scope.
/// # Errors
/// Refuse unavailable registration before any worker runs.
#[cfg(windows)]
fn subscribe_managed_power(
    target: Arc<power_target::PowerTarget>,
) -> Result<impl FnOnce() -> Result<(), NonZeroU32>, ()> {
    let watch: ResumeWatch =
        ResumeWatch::subscribe_persistent(move |event: windows_platform_native::ResumeEvent| {
            let observed: power_target::PowerEvent = match event {
                windows_platform_native::ResumeEvent::Suspending => {
                    power_target::PowerEvent::Suspending
                }
                windows_platform_native::ResumeEvent::AutomaticResume => {
                    power_target::PowerEvent::AutomaticResume
                }
            };
            target.deliver(observed).map_err(|_| ())
        })
        .map_err(|_| ())?;
    Ok(move || watch.close().map_err(ResumeUnregistrationError::code))
}

/// Subscribe the actual Windows observer to this invocation's original Stop scope.
/// The returned consuming close reports the native unregistration result.
/// # Errors
/// Refuse an unavailable subscription before any worker is submitted.
#[cfg(windows)]
fn subscribe_power_observer(
    stop: StopHandle,
) -> Result<impl FnOnce() -> Result<(), NonZeroU32>, ()> {
    let watch: ResumeWatch =
        ResumeWatch::subscribe(move || stop.request_stop().map(|_| ()).map_err(|_| ()))
            .map_err(|_| ())?;
    Ok(move || watch.close().map_err(ResumeUnregistrationError::code))
}

/// Keep the joined or unconfirmed invocation separately from observer failures.
#[cfg(any(windows, test))]
struct ObservedInvocation {
    /// Existing worker result. Cancellation and observer close never alter it.
    result: Result<datagram::ReceivedInvocation, RunFailed>,
    /// Observer results, independent of the worker's retained result.
    cleanup: PowerObserverCleanup,
}

/// Closed observer cleanup facts, retaining the exact native status on refusal.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Default)]
struct PowerObserverCleanup {
    /// The actual stop scope could not be latched after collection refusal.
    stop_failed: bool,
    /// Historical observation from retirement of the original managed binding.
    managed_observation: Option<power_target::ManagedPowerObservation>,
    /// Exact nonzero status from consuming close after disarm.
    unregistration_error: Option<NonZeroU32>,
}

/// Failures before an observed invocation can submit the actual worker.
#[cfg(any(windows, test))]
enum ObserverStartError {
    /// Caller context, original checked preparation or slot reservation refused.
    Preparation(RunFailed),
    /// The power observer did not register.
    Registration,
}

/// Register only after reserving the actual worker slot and release it on refusal.
/// The observer and worker share the original Stop scope. Collection refusal
/// requests Stop before disarm while the slot retains the actual worker.
///
/// # Errors
/// Preserve caller, preparation and slot refusal before registration, or an
/// observer registration refusal before submission.
#[cfg(any(windows, test))]
fn run_observing<Close: FnOnce() -> Result<(), NonZeroU32>>(
    config: Config,
    slot: &'static job::WorkerSlot,
    subscribe: impl FnOnce(StopHandle) -> Result<Close, ()>,
    submit: impl FnOnce(job::SubmissionReservation) -> Result<(), job::SubmitError>,
) -> Result<ObservedInvocation, ObserverStartError> {
    run_observing_with_cutoff(config, None, slot, subscribe, submit)
}

/// Keep any caller cutoff in the original Control through observer registration and join.
/// # Errors
/// Preserve caller, preparation, reservation and registration refusals without renewal.
#[cfg(any(windows, test))]
fn run_observing_with_cutoff<Close: FnOnce() -> Result<(), NonZeroU32>>(
    config: Config,
    owner_cutoff: Option<Instant>,
    slot: &'static job::WorkerSlot,
    subscribe: impl FnOnce(StopHandle) -> Result<Close, ()>,
    submit: impl FnOnce(job::SubmissionReservation) -> Result<(), job::SubmitError>,
) -> Result<ObservedInvocation, ObserverStartError> {
    let prepared: job::PreparedInvocation =
        prepare_synchronous(config, owner_cutoff).map_err(ObserverStartError::Preparation)?;
    let reservation: job::SubmissionReservation =
        slot.try_reserve(prepared)
            .map_err(|error: job::SubmitError| {
                ObserverStartError::Preparation(RunFailed::Submission(error))
            })?;
    run_reserved_observing(reservation, subscribe, submit)
}

/// Check startup before registration and the original deadline again before submission.
/// Close every successful registration, including when the unused reservation expires.
/// # Errors
/// Release the unspent reservation on currentness or registration refusal.
#[cfg(any(windows, test))]
fn run_reserved_observing<Close: FnOnce() -> Result<(), NonZeroU32>>(
    reservation: job::SubmissionReservation,
    subscribe: impl FnOnce(StopHandle) -> Result<Close, ()>,
    submit: impl FnOnce(job::SubmissionReservation) -> Result<(), job::SubmitError>,
) -> Result<ObservedInvocation, ObserverStartError> {
    let (slot, stop): (&'static job::WorkerSlot, StopHandle) =
        reservation.observer_entry().map_err(|failure: Failed| {
            ObserverStartError::Preparation(RunFailed::Preparation(failure))
        })?;
    let close: Close = subscribe(stop.clone()).map_err(|()| ObserverStartError::Registration)?;
    let result: Result<datagram::ReceivedInvocation, RunFailed> = reservation
        .check_submission_time()
        .map_err(RunFailed::Preparation)
        .and_then(|()| submit(reservation).map_err(RunFailed::Submission))
        .and_then(|()| receive_submitted(slot, None));
    Ok(finish_observing(result, &stop, None, close))
}

/// Keep collection refusal, the original binding observation and native close separate.
/// Request Stop for unconfirmed collection before detaching or closing the observer.
#[cfg(any(windows, test))]
fn finish_observing(
    result: Result<datagram::ReceivedInvocation, RunFailed>,
    stop: &StopHandle,
    active: Option<power_target::ActivePower<'_>>,
    close: impl FnOnce() -> Result<(), NonZeroU32>,
) -> ObservedInvocation {
    let stop_failed: bool =
        matches!(&result, Err(RunFailed::Collection(_))) && stop.request_stop().is_err();
    let managed_observation: Option<power_target::ManagedPowerObservation> =
        active.map(power_target::ActivePower::retire);
    let unregistration_error: Option<NonZeroU32> = close().err();
    ObservedInvocation {
        result,
        cleanup: PowerObserverCleanup {
            stop_failed,
            managed_observation,
            unregistration_error,
        },
    }
}

/// Own synchronous preparation, real submission, collection and result projection.
/// The trusted adapter submits to this actual slot; no collector or result is injected.
/// Entered Tokio callers refuse before Control preparation or adapter invocation.
/// Explicit collection can wait indefinitely; a collection refusal leaves completion
/// unconfirmed and retains the actual handle in permanent custody.
/// The exact optional model follows only normal joined protected history; the actual
/// Windows caller supplies no declaration and receives numerical unavailability.
/// # Errors
/// Keep pre-submit caller refusal distinct from submission, unconfirmed collection,
/// normally retired operation failure and actual joined abnormal termination.
#[cfg(test)]
fn run_synchronously_with(
    config: Config,
    slot: &'static job::WorkerSlot,
    profile: Option<crate::ExperimentalProfile>,
    submit: impl FnOnce(
        &'static job::WorkerSlot,
        job::PreparedInvocation,
    ) -> Result<(), job::SubmitError>,
) -> Result<datagram::ReceivedCompletion, RunFailed> {
    receive_probe(run_joined_with(config, slot, profile, submit))
}

/// Project a normal probe from the joined invocation under its existing contract.
/// # Errors
/// Preserve original failure or refuse a fixture-only protected control.
#[cfg(any(windows, test))]
fn receive_probe(
    received: Result<datagram::ReceivedInvocation, RunFailed>,
) -> Result<datagram::ReceivedCompletion, RunFailed> {
    match received? {
        datagram::ReceivedInvocation::Probe(completion) => Ok(completion),
        datagram::ReceivedInvocation::ManagedSuccessor(_) => {
            Err(RunFailed::Operation(Failure::Control.into()))
        }
        #[cfg(test)]
        datagram::ReceivedInvocation::ProtectedControl(_) => {
            Err(RunFailed::Operation(Failure::Control.into()))
        }
    }
}

/// Share actual preparation, collect, and sealed take with the private control fixture.
/// # Errors
/// Preserve caller-context, submission, collection, operation or abnormal retirement failure.
#[cfg(test)]
fn run_joined_with(
    config: Config,
    slot: &'static job::WorkerSlot,
    profile: Option<crate::ExperimentalProfile>,
    submit: impl FnOnce(
        &'static job::WorkerSlot,
        job::PreparedInvocation,
    ) -> Result<(), job::SubmitError>,
) -> Result<datagram::ReceivedInvocation, RunFailed> {
    let prepared: job::PreparedInvocation = prepare_synchronous(config, None)?;
    collect_prepared(prepared, slot, profile, submit)
}

/// Prepare one checked invocation and its own stop endpoint outside Tokio.
/// # Errors
/// Refuse an entered runtime or the original preparation failure.
#[cfg(any(windows, test))]
fn prepare_synchronous(
    config: Config,
    owner_cutoff: Option<Instant>,
) -> Result<job::PreparedInvocation, RunFailed> {
    check_synchronous_caller()?;
    job::PreparedInvocation::prepare_with_cutoff(config, owner_cutoff)
        .map_err(RunFailed::Preparation)
}

/// Refuse the synchronous entry before spending permanent process state.
/// # Errors
/// Preserve an entered runtime as its own caller error.
#[cfg(any(windows, test))]
fn check_synchronous_caller() -> Result<(), RunFailed> {
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(RunFailed::CallerContext);
    }
    Ok(())
}

/// Submit and consume only after the existing worker confirms actual join.
/// # Errors
/// Preserve submission, collection, operation or abnormal retirement failure.
#[cfg(test)]
fn collect_prepared(
    prepared: job::PreparedInvocation,
    slot: &'static job::WorkerSlot,
    profile: Option<crate::ExperimentalProfile>,
    submit: impl FnOnce(
        &'static job::WorkerSlot,
        job::PreparedInvocation,
    ) -> Result<(), job::SubmitError>,
) -> Result<datagram::ReceivedInvocation, RunFailed> {
    submit(slot, prepared).map_err(RunFailed::Submission)?;
    receive_submitted(slot, profile)
}

/// Receive only after the actual worker submission adapter succeeds.
///
/// # Errors
/// Preserve collection and joined operation or retirement failures.
#[cfg(any(windows, test))]
fn receive_submitted(
    slot: &'static job::WorkerSlot,
    profile: Option<crate::ExperimentalProfile>,
) -> Result<datagram::ReceivedInvocation, RunFailed> {
    slot.collect().map_err(RunFailed::Collection)?;
    let joined: job::ReceivingOutcome = slot.take_for_receiving().map_err(RunFailed::Collection)?;
    datagram::receive_joined(
        joined,
        profile,
        None,
        #[cfg(windows)]
        || None,
    )
}

/// Closed outer failure projection keeps submission, operation and joined termination distinct.
#[cfg(any(windows, test))]
enum RunFailed {
    /// Entered Tokio context refused before preparation or any actual submission.
    CallerContext,
    /// No submission occurred because original checked preparation failed.
    Preparation(Failed),
    /// No worker was submitted because power observation could not be established.
    PowerRegistration,
    /// No completed job is inferred from submission refusal.
    Submission(job::SubmitError),
    /// Completion/retirement is unconfirmed; permanent actual job custody remains.
    Collection(job::CollectError),
    /// Normally retired operation failure retains all original secondary facts.
    Operation(Failed),
    /// Actual joined abnormal termination retains any recorded historical facts.
    Abnormal(job::JoinedOutcome),
}

/// Report bounded closed worker categories without replacing original failure facts.
#[cfg(windows)]
fn report_run_failure(failure: &RunFailed) -> std::process::ExitCode {
    let _diagnostic_result = output::write_run_failure(failure, &mut io::stderr().lock());
    std::process::ExitCode::FAILURE
}

/// The same one-shot owner captures initial counts before unsendable preview work.
/// All inputs are the actual checked association and its one bounded entropy fill.
/// # Errors
/// Preserve population, preview/preparation and final currentness refusal; no
/// protected-completion fact is constructed on this branch.
#[cfg(any(windows, test))]
fn preview_once(
    association: &mut AssociationOwner<'_>,
    fill: impl FnOnce(&mut [u8; 48]) -> Result<(), Failure>,
) -> Result<Summary, Failure> {
    let population = association.cookie_population()?;
    let mut summary = association.prepare_preview(fill)?.finish()?;
    summary.cookies = population.0;
    summary.cookie_bytes = population.1;
    Ok(summary)
}

/// Preserve the original definition and population through the actual unsendable seal.
/// # Errors
/// Preserve charged work, source/endpoint/stop refusal and normal packet destruction.
#[cfg(any(windows, test))]
fn managed_preview_once(
    association: &mut AssociationOwner<'_>,
    fill: impl FnOnce(&mut [u8; 48]) -> Result<(), Failure>,
) -> Result<Box<handoff::ManagedPreviewHistory>, Failure> {
    association
        .prepare_preview(fill)?
        .finish_managed()
        .map(Box::new)
}

/// Receive only a retired opaque operation before committing/projecting its facts.
/// The private producer is called once before either final guard; no callback or
/// await occurs between association validation and the final Control commit.
/// # Errors
/// Preserve actual producer, population, wrong/stale context or commit refusal.
/// Every rejected operation creates no fact or success summary and refunds no work.
#[cfg(test)]
fn protected_once<'association, 'control>(
    association: &mut AssociationOwner<'association>,
    exchange: impl FnOnce(
        &mut AssociationOwner<'association>,
    ) -> Result<datagram::ProtectedCompletion<'control>, Failure>,
) -> Result<Summary, Failure> {
    let population = association.cookie_population()?;
    protected_receiving(association, exchange, |committed| {
        let mut summary = committed.into_summary();
        summary.cookies = population.0;
        summary.cookie_bytes = population.1;
        Ok(summary)
    })
}

/// Share actual commit/count handling with the invocation's exclusive receiver.
/// The receiver consumes the committed fact before any terminal projection.
/// # Errors
/// Preserve producer, association, commit and receiver rejection without refunds.
#[cfg(any(windows, test))]
fn protected_receiving<'association, 'control, T>(
    association: &mut AssociationOwner<'association>,
    exchange: impl FnOnce(
        &mut AssociationOwner<'association>,
    ) -> Result<datagram::ProtectedCompletion<'control>, Failure>,
    receive: impl FnOnce(datagram::CommittedProtected<'control>) -> Result<T, Failure>,
) -> Result<T, Failure> {
    let completion = exchange(association)?;
    let committed = completion.commit(association)?;
    receive(committed)
}

/// Project only closed, bounded failure labels; payload-bearing errors stay out.
#[cfg(any(windows, test))]
fn failure_labels(failure: Failure) -> (&'static str, &'static str) {
    match failure {
        Failure::Arguments => ("admission", "arguments"),
        Failure::Allocation => ("resources", "allocation"),
        Failure::Deadline => ("currentness", "deadline"),
        Failure::Cancelled => ("currentness", "cancelled"),
        Failure::Control => ("currentness", "control"),
        Failure::ProcessUsed => ("admission", "process-used"),
        Failure::PreviewSpent => ("resources", "preview-spent"),
        Failure::SourcePolicy(_) => ("source-policy", "refused"),
        Failure::Ledger(_) => ("protected-request", "refused"),
        Failure::Datagram(_) => ("protected-datagram", "refused"),
        Failure::Offer(_) | Failure::Limits => ("request", "parameters"),
        Failure::Response(kind) => ("response", io_label(kind)),
        Failure::Tls(failure) => failure.labels(),
        Failure::Frame(_) => ("response", "framing"),
        Failure::Negotiation(_) => ("response", "negotiation"),
        Failure::Cookies => ("response", "cookie-budget"),
        Failure::Entropy => ("request-sealing", "entropy"),
        Failure::Packet(_) => ("request-sealing", "encoding"),
        Failure::Endpoint => ("response", "endpoint"),
        #[cfg(any(windows, test))]
        Failure::Connect(kind) => ("connect", io_label(kind)),
        #[cfg(windows)]
        Failure::Peer => ("connect", "peer-mismatch"),
        Failure::TlsSetup(_) => ("tls", "setup"),
        #[cfg(any(windows, test))]
        Failure::Handshake(kind) => ("handshake", io_label(kind)),
        #[cfg(any(windows, test))]
        Failure::TlsProfile => ("handshake", "profile"),
        #[cfg(any(windows, test))]
        Failure::Request(kind) => ("request", io_label(kind)),
        #[cfg(windows)]
        Failure::Exporter => ("exporter", "export"),
        #[cfg(any(windows, test))]
        Failure::Shutdown(kind) => ("shutdown", io_label(kind)),
    }
}

/// Classify a typed I/O cause without exposing its original error or source.
#[cfg(any(windows, test))]
fn io_label(kind: io::ErrorKind) -> &'static str {
    match kind {
        io::ErrorKind::TimedOut => "timeout",
        io::ErrorKind::Interrupted => "interrupted",
        io::ErrorKind::ConnectionRefused => "refused",
        io::ErrorKind::UnexpectedEof => "unexpected-eof",
        io::ErrorKind::InvalidData => "invalid-data",
        _ => "io",
    }
}

/// Attempt the bounded failure report while preserving its original exit class.
#[cfg(windows)]
fn report_failure(failure: &Failed, code: std::process::ExitCode) -> std::process::ExitCode {
    let _diagnostic_result = output::write_failure(failure, &mut io::stderr().lock());
    code
}

/// Typed, bounded prototype diagnostics after actual operation retirement.
/// No diagnostic value supplies freshness, eligibility or a cleanup acknowledgement.
#[cfg(any(windows, test))]
mod output {
    use std::io::{self, Cursor, Write};
    use std::process::ExitCode;

    use super::{Failed, Failure, RunFailed, datagram, failure_labels, io_label, job};
    use crate::{
        ManagedPowerObservation, ManagedProtectedReceipt, ManagedProtectedReport,
        ManagedProtectedSeriesReport, ManagedProtectedTerminal, ProtectedLeapWarning,
        ProtectedReceiptAdmission, SourceProtectedProbeFailure,
    };

    /// Maximum encoded bytes per complete record, including its terminal LF.
    const RECORD_BYTES: usize = 384;

    /// Report the original receiver's decision without native values or names.
    /// No admission label supplies current freshness, agreement or correction authority.
    const fn admission_label(admission: ProtectedReceiptAdmission) -> &'static str {
        use ProtectedReceiptAdmission as A;
        match admission {
            A::NotEvaluated => "not-evaluated",
            A::ControlUnavailable => "control-unavailable",
            A::PowerInvalidated => "power-invalidated",
            A::PowerUnavailable => "power-unavailable",
            A::ForeignReceipt => "foreign-receipt",
            A::Deadline => "deadline",
            A::SourcePolicy(_) => "source-policy",
            #[cfg(windows)]
            A::ClockObservations(_) => "clock-observations",
            #[cfg(windows)]
            A::NativeCaptures(_) => "native-captures",
            #[cfg(any(windows, all(test, target_os = "linux")))]
            A::NativeJobCaptures(_) => "native-job-captures",
            #[cfg(any(windows, all(test, target_os = "linux")))]
            A::NativeAdjustmentChanged => "adjustment-changed",
            A::NativeFiletimeReversed => "filetime-reversed",
            A::SourceScaleUnknown => "source-scale-unknown",
            A::SourceScaleSmeared => "source-scale-smeared",
            A::PeerTimestampUnavailable => "peer-timestamp-unavailable",
            A::MappingUnavailable => "mapping-unavailable",
            A::MappingWithdrawn => "mapping-withdrawn",
            A::ForeignMapping => "foreign-mapping",
            A::MappingValidity => "mapping-validity",
            A::MappingUncertainty => "mapping-uncertainty",
            A::ReceiptAge => "receipt-age",
            A::HistoryCalendar => "history-calendar",
            A::HistoryLeapConflict { .. } => "leap-conflict",
            A::HistoryNumerics => "history-numerics",
            A::ExcessPeerDelay => "excess-peer-delay",
            A::HistoryDuplicate => "history-duplicate",
            A::HistoryPresent => "history-present",
            A::HistoryCommitted => "history-committed",
            #[cfg(test)]
            A::FixtureHandoff
            | A::FixtureLeapCompatible(..)
            | A::FixtureLeapPeerTime
            | A::FixtureLeapAmbiguousDay
            | A::FixtureLeapClaimRefused
            | A::FixtureLeapCrossing
            | A::FixtureLeapGuard => "fixture",
        }
    }

    /// Encode the original LI and each independent historical conclusion. No
    /// assessment is distinct from an assessment with incomplete coverage.
    /// # Errors
    /// Fail before sink output if the bounded local record is full.
    fn write_leap(
        receipt: &ManagedProtectedReceipt,
        record: &mut Cursor<&mut [u8]>,
    ) -> io::Result<()> {
        use time_domain::{LeapAtDayEnd, LeapEventKnowledge};
        let (warning, day_end, exchange): (&str, &str, &str) = match receipt.leap_assessment() {
            None => ("absent", "absent", "absent"),
            Some(assessment) => (
                match assessment.warning() {
                    ProtectedLeapWarning::Silent => "silent",
                    ProtectedLeapWarning::Corroborated => "corroborated",
                    ProtectedLeapWarning::Uncovered => "uncovered",
                },
                match assessment.day_end() {
                    LeapAtDayEnd::Positive => "positive",
                    LeapAtDayEnd::Negative => "negative",
                    LeapAtDayEnd::NoEvent => "no-event",
                    LeapAtDayEnd::AmbiguousDay => "ambiguous-day",
                    LeapAtDayEnd::Unknown => "unknown",
                },
                match assessment.exchange() {
                    LeapEventKnowledge::NoEvents => "no-events",
                    LeapEventKnowledge::KnownEvents => "known-events",
                    LeapEventKnowledge::Unknown => "unknown",
                },
            ),
        };
        write!(
            record,
            " li={} warning={warning} day_end={day_end} exchange={exchange}",
            receipt.leap_indicator()
        )
    }

    /// Immutable facts borrowed from one original job for this write only.
    struct JoinedProbe<'a> {
        /// Last ordinary packet, restriction or operation refusal.
        terminal: &'a ManagedProtectedTerminal,
        /// Calls and complete submissions, including a failed final operation.
        sends: (usize, usize),
        /// Newly published rows from this attempt's bound evidence.
        rows: usize,
        /// Absent for the one-request selection. Missing series positions stay explicit.
        prefix: Option<[Option<&'a ManagedProtectedReceipt>; 2]>,
        /// Diagnostic completion cannot grant a vote or override a late power error.
        complete: bool,
        /// Observation through retirement of the original binding.
        power: Option<ManagedPowerObservation>,
        /// An independent teardown fault overrides the diagnostic exit.
        close_failed: bool,
    }

    impl JoinedProbe<'_> {
        /// Write the historical facts even when later observation or close failed.
        /// # Errors
        /// Stop immediately on an inconsistent projection or sink refusal.
        fn write(
            self,
            output: &mut impl Write,
            diagnostics: &mut impl Write,
        ) -> io::Result<ExitCode> {
            Record::managed(&self)?.write_to(output)?;
            if let ManagedProtectedTerminal::Refused(failure) = self.terminal {
                write_run_failure(failure.run_failure(), diagnostics)?;
            }
            if self.close_failed {
                write_power_cleanup(false, true, diagnostics)?;
            } else if self.complete && self.power == Some(ManagedPowerObservation::NoEventObserved)
            {
                return Ok(ExitCode::SUCCESS);
            }
            Ok(ExitCode::FAILURE)
        }
    }

    /// A missing prefix position is distinct from a joined but unevaluated receipt.
    fn prefix_label(receipt: Option<&ManagedProtectedReceipt>) -> &'static str {
        receipt.map_or("absent", |row: &ManagedProtectedReceipt| {
            admission_label(row.admission())
        })
    }

    /// Stack-only record minted from the actual joined projection or typed failure.
    struct Record {
        /// Fixed storage for the complete encoded row, including its terminal LF.
        bytes: [u8; RECORD_BYTES],
        /// Checked initialized prefix that belongs to this one record.
        used: usize,
    }

    impl Record {
        /// Encode only this joined operation, including its actual debits.
        /// # Errors
        /// Refuse a crossed selection, inconsistent Core receipt or oversized row before output.
        fn managed(report: &JoinedProbe<'_>) -> io::Result<Self> {
            let (outcome, cause, authenticated, committed): (&str, &str, &str, bool) = match report
                .terminal
            {
                ManagedProtectedTerminal::Ordinary(receipt) => (
                    "ordinary",
                    admission_label(receipt.admission()),
                    "1",
                    receipt.admission() == ProtectedReceiptAdmission::HistoryCommitted,
                ),
                ManagedProtectedTerminal::Restriction(control) => (
                    "restriction",
                    control.code(),
                    if control.authenticated() { "1" } else { "0" },
                    false,
                ),
                ManagedProtectedTerminal::Refused(_) => ("refused", "operation", "unknown", false),
            };
            if (report.rows != 0) != committed
                || matches!(report.terminal, ManagedProtectedTerminal::Ordinary(receipt)
                    if receipt.leap_assessment().is_some() != committed)
            {
                return Err(io::Error::from(io::ErrorKind::InvalidData));
            }
            let mut bytes: [u8; RECORD_BYTES] = [0; RECORD_BYTES];
            let used: usize = {
                let mut record: Cursor<&mut [u8]> = Cursor::new(bytes.as_mut_slice());
                write!(
                    record,
                    "scope=engine-ke-managed-utc{} eligible=0 fresh_sync=0 outcome={outcome} cause={cause} authenticated={authenticated} history_rows={} attempted_sends={} fully_submitted_sends={}",
                    if report.prefix.is_some() {
                        "-series"
                    } else {
                        ""
                    },
                    report.rows,
                    report.sends.0,
                    report.sends.1
                )?;
                if let Some([first, middle]) = report.prefix {
                    write!(
                        record,
                        " first={} middle={} complete={}",
                        prefix_label(first),
                        prefix_label(middle),
                        u8::from(report.complete)
                    )?;
                }
                if let ManagedProtectedTerminal::Ordinary(receipt) = report.terminal {
                    write_leap(receipt, &mut record)?;
                }
                let power: &str = match report.power {
                    Some(ManagedPowerObservation::NoEventObserved) => "no-event",
                    Some(ManagedPowerObservation::Invalidated) => "invalidated",
                    Some(ManagedPowerObservation::Unavailable) => "unavailable",
                    None => "absent",
                };
                writeln!(record, " power={power} native_cleanup_qualified=0")?;
                usize::try_from(record.position())
                    .map_err(|_| io::Error::other("bounded CLI record length is unrepresentable"))?
            };
            Ok(Self { bytes, used })
        }

        /// Encode only immutable counts and closed codes from the same joined owner.
        /// # Errors
        /// Reject an unrepresentable or oversized record before any sink output.
        fn completion(projection: &datagram::CompletionProjection<'_>) -> io::Result<Self> {
            let summary = projection.summary();
            let mut bytes = [0; RECORD_BYTES];
            let used = {
                let mut record = Cursor::new(bytes.as_mut_slice());
                writeln!(
                    record,
                    "scope=engine-ke-prototype eligible=0 fresh_sync=0 completed=1 cookies={} cookie_bytes={} sealed_packet_bytes={} transmitted={} native_cleanup_qualified=0 numerical={} numerical_reason={}",
                    summary.cookies,
                    summary.cookie_bytes,
                    summary.packet_bytes,
                    u8::from(summary.transmitted),
                    projection.numerical(),
                    projection.numerical_reason()
                )?;
                usize::try_from(record.position())
                    .map_err(|_| io::Error::other("bounded CLI record length is unrepresentable"))?
            };
            Ok(Self { bytes, used })
        }

        /// Encode permitted operation and secondary failure labels, never their payloads.
        /// # Errors
        /// Reject an unrepresentable or oversized record without emitting partial data.
        fn failure(failure: &Failed) -> io::Result<Self> {
            let (stage, cause) = failure_labels(failure.primary);
            let (cleanup_stage, cleanup_cause) =
                failure.cleanup.map_or(("none", "none"), failure_labels);
            let (admission_stage, admission_cause) = failure
                .admission_cleanup
                .map_or(("none", "none"), failure_labels);
            let mut bytes = [0; RECORD_BYTES];
            let used = {
                let mut record = Cursor::new(bytes.as_mut_slice());
                writeln!(
                    record,
                    "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage={stage} cause={cause} cleanup_stage={cleanup_stage} cleanup_cause={cleanup_cause} admission_stage={admission_stage} admission_cause={admission_cause}"
                )?;
                usize::try_from(record.position())
                    .map_err(|_| io::Error::other("bounded CLI record length is unrepresentable"))?
            };
            Ok(Self { bytes, used })
        }

        /// Encode only the actual worker category and its recorded retirement observation.
        /// # Errors
        /// Reject an unrepresentable or oversized record before any sink output.
        fn worker(failure: &RunFailed) -> io::Result<Self> {
            let (stage, cause, retired) = match failure {
                RunFailed::CallerContext => ("caller-context", "entered-runtime", false),
                RunFailed::PowerRegistration => ("power-registration", "unavailable", false),
                RunFailed::Preparation(operation) | RunFailed::Operation(operation) => {
                    return Self::failure(operation);
                }
                RunFailed::Submission(submission) => (
                    "worker-submission",
                    match submission {
                        job::SubmitError::Busy => "busy",
                        job::SubmitError::Used => "used",
                        job::SubmitError::Control => "control",
                        job::SubmitError::Spawn(kind) => io_label(*kind),
                    },
                    false,
                ),
                RunFailed::Collection(collection) => (
                    "worker-collection",
                    match collection {
                        job::CollectError::Busy => "busy",
                        job::CollectError::NotReady => "not-ready",
                        job::CollectError::SelfJoin => "self-join",
                        job::CollectError::EnteredRuntime => "entered-runtime",
                        job::CollectError::Control => "control",
                    },
                    false,
                ),
                RunFailed::Abnormal(joined) => (
                    "worker-termination",
                    match joined.termination {
                        job::Termination::Panicked => "panicked",
                        job::Termination::Contract(_) => "contract",
                        job::Termination::Returned => "unconfirmed-retirement",
                    },
                    joined.retired,
                ),
            };
            Self::worker_status(stage, cause, retired)
        }

        /// Encode one fixed worker or pre-submission observation status.
        /// # Errors
        /// Reject an oversized or unrepresentable record before writing to a sink.
        fn worker_status(stage: &str, cause: &str, retired: bool) -> io::Result<Self> {
            let mut bytes: [u8; RECORD_BYTES] = [0; RECORD_BYTES];
            let used: usize = {
                let mut record: Cursor<&mut [u8]> = Cursor::new(bytes.as_mut_slice());
                writeln!(
                    record,
                    "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage={stage} cause={cause} retirement_confirmed={}",
                    u8::from(retired)
                )?;
                usize::try_from(record.position())
                    .map_err(|_| io::Error::other("bounded CLI record length is unrepresentable"))?
            };
            Ok(Self { bytes, used })
        }

        /// Write this one record with at most one call per encoded byte, then flush once.
        /// Each short write must make progress; errors, including Interrupted, are final.
        /// # Errors
        /// Preserve sink errors; reject zero progress or an impossible reported extent.
        fn write_to(&self, output: &mut impl Write) -> io::Result<()> {
            let mut remaining = self
                .bytes
                .get(..self.used)
                .ok_or_else(|| io::Error::other("bounded CLI record extent is invalid"))?;
            while !remaining.is_empty() {
                let written = output.write(remaining)?;
                if written == 0 {
                    return Err(io::Error::from(io::ErrorKind::WriteZero));
                }
                remaining = remaining
                    .get(written..)
                    .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))?;
            }
            output.flush()
        }
    }

    /// Preserve the exact one-request record. A crossed plan is never displayed.
    /// # Errors
    /// Preserve the first encoding, write or cleanup diagnostic error.
    pub(super) fn write_managed(
        result: &Result<ManagedProtectedReport, SourceProtectedProbeFailure>,
        output: &mut impl Write,
        diagnostics: &mut impl Write,
    ) -> io::Result<ExitCode> {
        let report: &ManagedProtectedReport = match result {
            Err(failure) => return write_refusal(failure, diagnostics),
            Ok(report)
                if report.plan() == crate::ManagedProtectedPlan::OneAuthenticatedExchange =>
            {
                report
            }
            Ok(_) => return Err(io::Error::from(io::ErrorKind::InvalidData)),
        };
        let complete: bool = matches!(report.terminal(), ManagedProtectedTerminal::Ordinary(receipt)
            if matches!(receipt.admission(), ProtectedReceiptAdmission::HistoryCommitted
                | ProtectedReceiptAdmission::MappingUnavailable));
        JoinedProbe {
            terminal: report.terminal(),
            sends: (report.attempted_sends(), report.fully_submitted_sends()),
            rows: usize::from(report.evidence().is_some()),
            prefix: None,
            complete,
            power: report.power_observation(),
            close_failed: report.power_unregistration_error().is_some(),
        }
        .write(output, diagnostics)
    }

    /// Report only the original series. An abnormal join can retain debits and
    /// earlier receipts but cannot supply a normal terminal or publication.
    /// # Errors
    /// Stop on the first sink or encoding failure. Never repeat the invocation.
    pub(super) fn write_series(
        result: &Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>,
        output: &mut impl Write,
        diagnostics: &mut impl Write,
    ) -> io::Result<ExitCode> {
        let report: &ManagedProtectedSeriesReport = match result {
            Err(failure) => {
                let status: ExitCode = write_refusal(failure, diagnostics)?;
                if let Some((attempted, submitted, _)) = failure.retained_driver_work() {
                    let mut bytes: [u8; RECORD_BYTES] = [0; RECORD_BYTES];
                    let mut record: Cursor<&mut [u8]> = Cursor::new(bytes.as_mut_slice());
                    writeln!(
                        record,
                        "scope=engine-ke-managed-utc-series eligible=0 fresh_sync=0 outcome=abnormal first={} middle={} attempted_sends={attempted} fully_submitted_sends={submitted} native_cleanup_qualified=0",
                        prefix_label(failure.retained_first().as_ref()),
                        prefix_label(failure.retained_middle().as_ref())
                    )?;
                    let used: usize = usize::try_from(record.position()).map_err(|_| {
                        io::Error::other("bounded CLI record length is unrepresentable")
                    })?;
                    Record { bytes, used }.write_to(diagnostics)?;
                }
                return Ok(status);
            }
            Ok(report) => report,
        };
        let (attempted, submitted, _): (usize, usize, usize) = report.driver_work();
        JoinedProbe {
            terminal: report.terminal(),
            sends: (attempted, submitted),
            rows: report
                .evidence()
                .map_or(0, |fit: &crate::ProtectedSeriesEvidence| fit.inputs().len()),
            prefix: Some([report.first(), report.middle()]),
            complete: report.probe_complete(),
            power: report.power_observation(),
            close_failed: report.power_unregistration_error().is_some(),
        }
        .write(output, diagnostics)
    }

    /// Report outer refusal separately from power teardown. Only a reported
    /// argument error with clean teardown earns the usage exit.
    /// # Errors
    /// Preserve the first failure writing diagnostics.
    fn write_refusal(
        failure: &SourceProtectedProbeFailure,
        diagnostics: &mut impl Write,
    ) -> io::Result<ExitCode> {
        write_run_failure(failure.run_failure(), diagnostics)?;
        let stopped: bool = failure.power_stop_failed();
        let close_failed: bool = failure.power_unregistration_error().is_some();
        if stopped || close_failed {
            write_power_cleanup(stopped, close_failed, diagnostics)?;
        } else if matches!(
            failure.run_failure(),
            RunFailed::Preparation(Failed {
                primary: Failure::Arguments,
                ..
            })
        ) {
            return Ok(ExitCode::from(2));
        }
        Ok(ExitCode::FAILURE)
    }

    /// Emit one actual joined completion without reconstructing or refreshing its facts.
    /// # Errors
    /// Refuse encoding/write/flush failure; never retry acquisition or emit another record.
    pub(super) fn write_completion(
        completion: &datagram::CompletionProjection<'_>,
        output: &mut impl Write,
    ) -> io::Result<()> {
        Record::completion(completion)?.write_to(output)
    }

    /// Best-effort typed diagnostics retain the caller's original failure and exit class.
    /// # Errors
    /// Preserve encoding/write/flush failure without formatting the sink error itself.
    pub(super) fn write_failure(failure: &Failed, output: &mut impl Write) -> io::Result<()> {
        Record::failure(failure)?.write_to(output)
    }

    /// Preserve normal and abnormal failure facts, with no completion-success record.
    /// An abnormal operation's retained primary row follows its worker row only if that
    /// row was fully written; an I/O error never initiates fallback/recursive reporting.
    /// # Errors
    /// Preserve the first encoding/write/flush failure while retaining the input unchanged.
    pub(super) fn write_run_failure(
        failure: &RunFailed,
        output: &mut impl Write,
    ) -> io::Result<()> {
        Record::worker(failure)?.write_to(output)?;
        if let RunFailed::Abnormal(job::JoinedOutcome {
            operation: Some(Err(operation)),
            ..
        }) = failure
        {
            write_failure(operation, output)?;
        }
        Ok(())
    }

    /// Report the observer's registration refusal before any worker submission.
    /// # Errors
    /// Preserve encoding/write/flush failure.
    pub(super) fn write_power_registration_failure(output: &mut impl Write) -> io::Result<()> {
        Record::worker_status("power-registration", "unavailable", false)?.write_to(output)
    }

    /// Report observer teardown separately from actual worker completion.
    /// # Errors
    /// Preserve the original write/flush failure without any retry.
    pub(super) fn write_power_cleanup(
        stop_failed: bool,
        close_failed: bool,
        output: &mut impl Write,
    ) -> io::Result<()> {
        let mut bytes: [u8; RECORD_BYTES] = [0; RECORD_BYTES];
        let used: usize = {
            let mut record: Cursor<&mut [u8]> = Cursor::new(bytes.as_mut_slice());
            writeln!(
                record,
                "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=power-cleanup stop_failed={} unregistration_failed={}",
                u8::from(stop_failed),
                u8::from(close_failed)
            )?;
            usize::try_from(record.position())
                .map_err(|_| io::Error::other("bounded CLI record length is unrepresentable"))?
        };
        Record { bytes, used }.write_to(output)
    }
}

/// Project the existing result and a separate observer failure, if observed.
/// Return whether observation and output both completed successfully. A refused
/// sink never causes a retry or changes the already-owned acquisition result.
#[cfg(any(windows, test))]
fn write_observed_run(
    observed: ObservedInvocation,
    output: &mut impl io::Write,
    diagnostics: &mut impl io::Write,
) -> bool {
    let ObservedInvocation { result, cleanup }: ObservedInvocation = observed;
    let completed: bool = match receive_probe(result) {
        Ok(completion) => output::write_completion(&completion.projection(), output).is_ok(),
        Err(failure) => {
            if output::write_run_failure(&failure, diagnostics).is_err() {
                return false;
            }
            false
        }
    };
    let close_failed: bool = cleanup.unregistration_error.is_some();
    if cleanup.stop_failed || close_failed {
        let _diagnostic: io::Result<()> =
            output::write_power_cleanup(cleanup.stop_failed, close_failed, diagnostics);
        return false;
    }
    completed
}

/// Admit an explicit managed UTC source or the original two standalone probe forms.
///
/// Successful counts and ordinary operation failures follow actual joined retirement.
/// Post-submission collection refusals report unconfirmed completion while permanent
/// custody retains the actual job; native cleanup remains separately unqualified.
#[cfg(windows)]
pub(super) fn entry(mut arguments: impl Iterator<Item = OsString>) -> std::process::ExitCode {
    use std::process::ExitCode;
    let _program = arguments.next();
    let mut arguments = arguments.peekable();
    if let Some(result) = managed_preview::selected_series_probe(
        &mut arguments,
        crate::SourcePolicyAuthority::install,
        crate::SourcePolicyAuthority::invoke_nts_protected_series_before,
    ) {
        return output::write_series(&result, &mut io::stdout().lock(), &mut io::stderr().lock())
            .unwrap_or(ExitCode::FAILURE);
    }
    if let Some(result) = managed_preview::selected_probe(
        &mut arguments,
        crate::SourcePolicyAuthority::install,
        crate::SourcePolicyAuthority::invoke_nts_protected,
    ) {
        return output::write_managed(&result, &mut io::stdout().lock(), &mut io::stderr().lock())
            .unwrap_or(ExitCode::FAILURE);
    }
    let config = match Config::from_arguments(arguments) {
        Ok(config) => config,
        Err(primary) => return report_failure(&Failed::from(primary), ExitCode::from(2)),
    };
    let observed: ObservedInvocation = match run_with_power_observer(config) {
        Ok(observed) => observed,
        Err(ObserverStartError::Preparation(failure)) => return report_run_failure(&failure),
        Err(ObserverStartError::Registration) => {
            let _diagnostic: io::Result<()> =
                output::write_power_registration_failure(&mut io::stderr().lock());
            return ExitCode::FAILURE;
        }
    };
    if write_observed_run(observed, &mut io::stdout().lock(), &mut io::stderr().lock()) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
