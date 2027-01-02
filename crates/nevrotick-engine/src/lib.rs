// SPDX-License-Identifier: GPL-2.0-only
//! Controlled loopback transport experiment; native qualification is incomplete.
//! The pilot queries two distinct controlled peers once. The additive series
//! makes three sequential attempts to one controlled peer; neither API retries.
//! `prepare()` performs synchronous OS entropy and bind work BEFORE active control.
//! It has no bounded RNG/startup-stop claim. The private async owner is driven
//! by one current-thread runtime with I/O/time enabled and `max_blocking_threads(2)`.
//! Public `execute()` owns that runtime for the whole operation and returns only
//! after its maximum two sleep tasks are aborted/reaped and the runtime is dropped.
//! Instants/SystemTimes below are local software observations, not kernel arrival,
//! clock-domain mapping, era resolution, sample eligibility, authentication or UTC truth.
#![forbid(unsafe_code)]

mod clock_capture;
#[cfg(feature = "ke-association-prototype")]
mod ke_preview_target;
mod measurement;
#[cfg(any(windows, test, feature = "roughtime-verification"))]
mod native_network_job;
#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
mod nts_ke_experiment;
mod quality;
mod relative;
#[cfg(feature = "roughtime-verification")]
pub mod roughtime;
mod series;
mod session;
mod source_policy;

#[cfg(windows)]
pub use clock_capture::NativeClockObservation;
#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
pub use clock_capture::ProtectedNativeJobCaptureRefusal;
#[cfg(feature = "ke-association-prototype")]
pub use ke_preview_target::{KePreviewTarget, KePreviewTargetError};
#[cfg(all(feature = "ke-association-prototype", windows))]
pub use {
    clock_capture::NativeClockObservation as ProtectedNativeClockObservation,
    clock_capture::ProtectedNativeCaptureSpan,
    nts_ke_experiment::managed_preview::ProtectedTimingObservationRefusal,
    time_core::{ConfiguredQuorum, DeclaredOperator},
    time_domain::{MonotonicDurationNs, MonotonicNs},
};
#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
pub use {
    clock_capture::{ProtectedNativeCaptureRefusal, ProtectedNativePairRefusal},
    nts_ke_experiment::managed_preview::{
        CertificateCause, CertificateTimeProvenance, ManagedPowerObservation,
        ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport,
        ManagedProtectedPairReport, ManagedProtectedPlan, ManagedProtectedReceipt,
        ManagedProtectedReport, ManagedProtectedRestriction, ManagedProtectedSeriesReport,
        ManagedProtectedTerminal, ProtectedAgreementKind, ProtectedCorrectionObservation,
        ProtectedLeapAssessment, ProtectedLeapWarning, ProtectedOperatorObservation,
        ProtectedReceiptAdmission, ProtectedSeriesEvidence, ProtectedSeriesInput,
        SourceKePreviewFailure, SourceKePreviewReport, SourceProtectedProbeFailure,
        SourceProtectedProbeReport, TlsCause,
    },
    source_policy::{ProtectedHistoryComparison, ProtectedHistoryError},
};

/// Run the explicitly selected, controlled-loopback KE association prototype.
///
/// The existing probe is the live caller. On Windows this synchronous facade
/// refuses an entered Tokio context before preparing or submitting its worker.
/// Successful historical counts follow actual joined secret/provider retirement;
/// a post-submission collection refusal reports unconfirmed completion and retains
/// permanent job custody. This supplies no bounded service-stop or native-cleanup claim.
/// The default seals a never-send preview. `--protected-datagram` selects one UDP operation.
/// A leading `--managed-protected-utc` selects one source-owned request and
/// `--managed-protected-utc-series` selects up to three under one cutoff.
/// Both require a KE socket, verification name and same-IP UDP socket, declaring
/// laboratory UTC and spending the process's single policy installation.
/// No mode changes a clock or grants production sample/freshness authority.
/// Unsupported hosts refuse without invoking a substitute TLS provider.
#[cfg(feature = "ke-association-prototype")]
pub fn experimental_nts_ke_probe(
    arguments: impl IntoIterator<Item = std::ffi::OsString>,
) -> std::process::ExitCode {
    #[cfg(windows)]
    {
        nts_ke_experiment::entry(arguments.into_iter())
    }
    #[cfg(not(windows))]
    {
        use std::io::Write;
        drop(arguments);
        let _diagnostic_result = writeln!(
            io::stderr().lock(),
            "stage=admission cause=unsupported-platform"
        );
        std::process::ExitCode::FAILURE
    }
}

pub use measurement::{
    ExperimentalMeasurement, ExperimentalProfile, MeasurementRefusal, NominalPhaseNs,
    NominalRoundTripNs,
};
pub use quality::{
    ConditionalQuality, DeclaredFrequencyInterval, DeclaredQualityAssumptions,
    DeclaredQualityLimits, QualityAssumption, QualityInterval, QualityRefusal, QualityStage,
    evaluate_conditional_quality,
};
pub use relative::{
    ExperimentalReferenceNs, ExperimentalRelativeMeasurement, RelativeMeasurementRefusal,
};
pub use series::address_round::cadence;
pub use series::address_round::{
    AddressAttempt, AddressAttemptWindow, AddressBindRefusal, AddressPolicyRefusal,
    AddressPolicyRefusalScope, AddressRoundConfig, AddressRoundConfigError, AddressRoundEnd,
    AddressRoundRefreshOutcome, AddressRoundReport, AddressUnreportedAttempt,
    ConfiguredAddressRound, PreparedAddressRound, execute_address_round, prepare_address_round,
};
pub use series::{
    PreparedSeries, SeriesAttempt, SeriesAttemptTiming, SeriesConfig, SeriesEnd,
    SeriesNotStartedCause, SeriesReport, execute_series, prepare_series,
};
pub use session::{
    AcquisitionError, AcquisitionReference, AcquisitionReferenceRefusal, AcquisitionReport,
    AcquisitionSession, BoundedAcquisitionError, CoherenceUnavailable, PreparedAcquisition,
    SeriesCoherence,
};
pub use source_policy::{
    SourceAddressSet, SourceConfigurationSnapshot, SourceHandle, SourceIdentity,
    SourcePolicyAuthority, SourcePolicyError, SourcePolicyLimits, SourcePolicySnapshot,
    SourcePolicyTarget, SourceRestrictionSnapshot, SourceScale,
};

use clock_capture::ApplicationClockCapture;
use ntp_wire::{FrameLimits, RawHeader, frame_no_legacy_mac_datagram};
use std::{
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket as StdSocket},
    pin::Pin,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
use tokio::{
    net::UdpSocket,
    sync::watch,
    time::{Instant as TokioInstant, Sleep, sleep_until},
};

/// Declared laboratory ceilings; no production timeout or resource policy is adopted.
const MAX_TIMEOUT: Duration = Duration::from_secs(30);
/// Maximum selected datagrams per association; exhaustion retains pending state until retirement.
const RECEIVE_CAP: u16 = 64;
/// Maximum readiness-driven attempts before a full send; no protocol retransmission is allowed.
const SEND_READY_CAP: u16 = 64;
/// Complete minimal `NTPv4` laboratory header size.
const PACKET_BYTES: usize = 48;
/// One extra byte distinguishes every oversized prefix from an exact valid header.
const RECEIVE_BYTES: usize = PACKET_BYTES + 1;

/// Safe, fixed-size native error information; no localized message is retained.
#[derive(Clone, Copy, Debug)]
/// Bounded native code family; it never retains formatted error text.
pub struct IoCause {
    /// Portable native-error category.
    kind: io::ErrorKind,
    /// Optional platform code captured from the actual operation.
    native: Option<i32>,
}
impl IoCause {
    /// Capture only the bounded category and native code from this actual error.
    fn capture(error: &io::Error) -> Self {
        Self {
            kind: error.kind(),
            native: error.raw_os_error(),
        }
    }
    /// Return the portable native-error category.
    #[must_use]
    pub fn kind(self) -> io::ErrorKind {
        self.kind
    }
    /// Return the captured bounded platform code, if present.
    #[must_use]
    pub fn native_code(self) -> Option<i32> {
        self.native
    }
}

/// Bounded safe errors for the diagnostic entrypoint.
#[derive(Clone, Copy, Debug)]
pub enum PilotError {
    /// The original request bound expired before managed policy admitted a socket.
    PolicyAdmissionDeadline,
    /// A fixed laboratory pre-socket contention-work bound was exhausted.
    PolicyAdmissionBudget,
    /// A managed source is unavailable before entropy/socket admission.
    SourcePolicy(SourcePolicyError),
    /// Endpoint is outside the exact loopback/nonzero-port laboratory contract.
    InvalidPeer,
    /// Two configured peers identify the same endpoint.
    DuplicatePeer,
    /// Declared lifetime is zero or above the laboratory maximum.
    InvalidTimeout,
    /// The OS entropy request failed; its buffer is never used.
    Entropy,
    /// An all-zero OS-generated token is rejected without regeneration.
    ZeroToken,
    /// Equal tokens for the two associations are rejected without regeneration.
    DuplicateToken,
    /// Native loopback bind failed with a bounded actual cause.
    Bind(IoCause),
    /// Setting the actual socket nonblocking failed.
    Nonblocking(IoCause),
    /// Reading the actual bound address failed.
    LocalAddress(IoCause),
    /// Registering the owned nonblocking socket failed.
    Registration(IoCause),
    /// The two actual local endpoint tuples were unexpectedly equal.
    DuplicateLocalAddress,
    /// Checked monotonic deadline construction failed.
    DeadlineOverflow,
    /// Control generation increment would wrap; stop was latched.
    GenerationExhausted,
    /// Internal one-way state could not produce its required terminal report.
    InternalState,
    /// A supposedly fixed pure parser setup failed before any send.
    WireSetup,
    /// `execute()` or `prepare()` was called from an already entered Tokio runtime.
    EnteredRuntime,
    /// Building the one private current-thread runtime failed.
    RuntimeBuild(IoCause),
    /// An owned timer task panicked; no panic text is retained.
    ControlTask,
    /// An opted-in address round or native lookup already holds custody.
    ResolutionBusy,
    /// The owned resolver task failed or returned without a complete declaration.
    ResolverTask,
    /// A native Windows address lookup supplied a bounded failure.
    #[cfg(windows)]
    NativeResolution(windows_platform_native::DnsAddressError),
    /// Timer cleanup failed; both tasks were still aborted and reaped.
    ControlCleanup {
        /// Optional primary pilot error retained as a safe fixed summary.
        primary: Option<FailureSummary>,
        /// Optional stop-task error retained independently.
        stop: Option<FailureSummary>,
        /// Optional invalidation-task error retained independently.
        invalidate: Option<FailureSummary>,
    },
}

impl PilotError {
    /// Return a fixed bounded diagnostic code without payload formatting.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PolicyAdmissionDeadline => "source_policy_admission_deadline",
            Self::PolicyAdmissionBudget => "source_policy_admission_budget",
            Self::SourcePolicy(_) => "source-policy",
            Self::InvalidPeer => "invalid_peer",
            Self::DuplicatePeer => "duplicate_peer",
            Self::InvalidTimeout => "invalid_timeout",
            Self::Entropy => "entropy_failure",
            Self::ZeroToken => "zero_random_token",
            Self::DuplicateToken => "duplicate_random_token",
            Self::Bind(_) => "bind_io",
            Self::Nonblocking(_) => "nonblocking_io",
            Self::LocalAddress(_) => "local_address_io",
            Self::Registration(_) => "registration_io",
            Self::DuplicateLocalAddress => "duplicate_local_address",
            Self::DeadlineOverflow => "deadline_overflow",
            Self::GenerationExhausted => "generation_exhausted",
            Self::InternalState => "internal_state",
            Self::WireSetup => "wire_setup",
            Self::EnteredRuntime => "entered_runtime",
            Self::RuntimeBuild(_) => "runtime_build",
            Self::ControlTask => "control_task",
            Self::ResolutionBusy => "resolution_busy",
            Self::ResolverTask => "resolver_task",
            #[cfg(windows)]
            Self::NativeResolution(_) => "native_resolution",
            Self::ControlCleanup { .. } => "control_cleanup",
        }
    }
}
impl std::fmt::Display for PilotError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.as_str())
    }
}
impl std::error::Error for PilotError {}

/// Private checked fixed plan; there is no mutable/default/Serde bypass.
/// Checked fixed laboratory plan; CLI/settings decoding remains its own boundary.
pub struct Config {
    /// Two distinct, nonzero, explicitly controlled loopback peers.
    peers: [SocketAddr; 2],
    /// Positive laboratory lifetime, at most `MAX_TIMEOUT`.
    timeout: Duration,
    /// Explicit conditional laboratory model; absence permits transport facts only.
    experimental_profile: Option<ExperimentalProfile>,
}
impl Config {
    /// Validate all raw values against this fixed laboratory contract.
    ///
    /// # Errors
    /// Reject endpoint/time inputs outside the documented private type invariants.
    ///
    /// # Examples
    /// Construction checks the laboratory plan without reading entropy or binding sockets.
    /// The caller must provide two different loopback destinations and a positive timeout.
    ///
    /// ```
    /// use std::net::SocketAddr;
    /// use std::time::Duration;
    /// use nevrotick_engine::{Config, PilotError};
    ///
    /// let peers = [
    ///     SocketAddr::from(([127, 0, 0, 1], 41001)),
    ///     SocketAddr::from(([127, 0, 0, 1], 41002)),
    /// ];
    /// assert!(Config::new(peers, Duration::from_millis(250)).is_ok());
    /// assert!(matches!(
    ///     Config::new([peers[0], peers[0]], Duration::from_millis(250)),
    ///     Err(PilotError::DuplicatePeer)
    /// ));
    /// assert!(matches!(
    ///     Config::new(peers, Duration::ZERO),
    ///     Err(PilotError::InvalidTimeout)
    /// ));
    /// ```
    pub fn new(peers: [SocketAddr; 2], timeout: Duration) -> Result<Self, PilotError> {
        for peer in peers {
            if !lab_peer_is_valid(peer) {
                return Err(PilotError::InvalidPeer);
            }
        }
        if peers[0] == peers[1] {
            return Err(PilotError::DuplicatePeer);
        }
        if timeout.is_zero() || timeout > MAX_TIMEOUT {
            return Err(PilotError::InvalidTimeout);
        }
        Ok(Self {
            peers,
            timeout,
            experimental_profile: None,
        })
    }

    /// Attach an already checked, immutable experimental date/clock declaration.
    /// This grants neither trustworthy UTC mapping nor sample eligibility.
    #[must_use]
    pub fn with_experimental_profile(mut self, profile: ExperimentalProfile) -> Self {
        self.experimental_profile = Some(profile);
        self
    }
}

/// One shared exact endpoint rule for every laboratory admission path.
/// Unscoped numeric loopback with a nonzero port grants no production authority.
fn lab_peer_is_valid(peer: SocketAddr) -> bool {
    peer.ip().is_loopback()
        && peer.port() != 0
        && match peer {
            SocketAddr::V4(_) => true,
            SocketAddr::V6(address) => address.scope_id() == 0 && address.flowinfo() == 0,
        }
}

/// Pilot-local aggregate generation. Production config/association/clock owners
/// must retain their separate generations; this one-run invalidation is no substitute.
#[derive(Clone, Copy)]
/// One coalesced pilot-local control snapshot.
struct Control {
    /// Latched request; no clone can change true back to false.
    stop: bool,
    /// Checked aggregate invalidation generation; initial value is zero.
    epoch: u64,
}

/// One bounded shared watch value; clones cannot undo a requested stop.
#[derive(Clone)]
/// Cloneable bounded requests; sending is delivery, not owner acknowledgement.
pub struct ControlHandle {
    /// Channel for this exact prepared pilot only.
    sender: watch::Sender<Control>,
}
impl ControlHandle {
    /// Compare the actual underlying watch channel for exact completion custody.
    fn same_channel(&self, other: &Self) -> bool {
        self.sender.same_channel(&other.sender)
    }

    /// Deliver a latched stop request; this is not owner admission or native-cleanup acknowledgement.
    pub fn stop(&self) {
        self.sender.send_modify(|value| value.stop = true);
    }
    /// Deliver one checked generation change; delivery is not owner acknowledgement.
    ///
    /// # Errors
    /// Latch stop and reject if the aggregate generation would wrap.
    pub fn invalidate(&self) -> Result<(), PilotError> {
        let mut result = Ok(());
        self.sender.send_modify(|value| {
            if value.stop {
                return;
            }
            if let Some(next) = value.epoch.checked_add(1) {
                value.epoch = next;
            } else {
                value.stop = true;
                result = Err(PilotError::GenerationExhausted);
            }
        });
        result
    }
}

/// One uniquely owned nonblocking socket and its one request.
struct PreparedSlot {
    /// Explicit laboratory ownership; managed requests never lose their source binding.
    source_policy: source_policy::SourceMode,
    /// Actual OS-bound socket; not cloned or shared.
    socket: StdSocket,
    /// The exact checked peer endpoint.
    peer: SocketAddr,
    /// Actual ephemeral local endpoint reported by the owned socket.
    local: SocketAddr,
    /// The sole wire request, containing OS-generated opaque correlation bits.
    packet: [u8; PACKET_BYTES],
    /// One allocated identity per socket lifetime, distinct even after address reuse.
    /// Clones retain identity only; they never clone or extend the native socket.
    identity: Arc<()>,
    /// Immutable declaration selected before any query is sent.
    profile: Option<ExperimentalProfile>,
}
/// Opaque preparation without caller-manufactured native facts.
pub struct PreparedPilot {
    /// Exactly two prepared associations.
    slots: [PreparedSlot; 2],
    /// Declared whole active-operation laboratory lifetime.
    timeout: Duration,
    /// Sole owner-side control stream.
    control: watch::Receiver<Control>,
    /// An internal sender keeps optional external-handle drop harmless.
    control_handle: ControlHandle,
}

/// Call once per executable run, before the active-control/elapsed window.
/// No socket or packet is published if entropy fails or either token is zero/equal.
/// No failed entropy buffer is used, and no token-generation retry occurs.
///
/// # Errors
/// Reject an entered Tokio runtime before any entropy or socket operation.
/// Return a closed entropy/token error or the bounded actual socket setup cause.
/// Partial socket construction drops its owned resources before returning.
pub fn prepare(config: &Config) -> Result<(PreparedPilot, ControlHandle), PilotError> {
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(PilotError::EnteredRuntime);
    }
    let mut entropy = [0_u8; 16];
    getrandom::fill(&mut entropy).map_err(|_| PilotError::Entropy)?;
    let [first, second] = request_packets(&entropy)?;
    let mut a = prepare_slot(config.peers[0], first)?;
    let mut b = prepare_slot(config.peers[1], second)?;
    a.profile = config.experimental_profile;
    b.profile = config.experimental_profile;
    if a.local == b.local {
        return Err(PilotError::DuplicateLocalAddress);
    }
    let (sender, control) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let control_handle = ControlHandle { sender };
    Ok((
        PreparedPilot {
            slots: [a, b],
            timeout: config.timeout,
            control,
            control_handle: control_handle.clone(),
        },
        control_handle,
    ))
}

/// Convert one successfully filled entropy buffer to exactly two inert requests.
/// This pure admission never reads entropy, retries a token, binds or sends.
///
/// # Errors
/// Reject either zero half or equal halves before publishing either request.
fn request_packets(entropy: &[u8; 16]) -> Result<[[u8; PACKET_BYTES]; 2], PilotError> {
    let (left, right) = entropy.split_at(8);
    if left == [0_u8; 8] || right == [0_u8; 8] {
        return Err(PilotError::ZeroToken);
    }
    if left == right {
        return Err(PilotError::DuplicateToken);
    }
    let mut first = [0_u8; PACKET_BYTES];
    let mut second = first;
    first[0] = 0x23;
    second[0] = 0x23; // LI=0, VN=4, client mode=3.
    first[40..48].copy_from_slice(left);
    second[40..48].copy_from_slice(right);
    Ok([first, second])
}

/// Own one real nonblocking loopback socket; partial construction drops its resources.
///
/// # Errors
/// Return bounded bind/nonblocking/local-address failures without a query send.
fn prepare_slot(peer: SocketAddr, packet: [u8; PACKET_BYTES]) -> Result<PreparedSlot, PilotError> {
    let bind_ip: IpAddr = match peer {
        SocketAddr::V4(_) => IpAddr::V4(Ipv4Addr::LOCALHOST),
        SocketAddr::V6(_) => IpAddr::V6(Ipv6Addr::LOCALHOST),
    };
    let requested: SocketAddr = SocketAddr::new(bind_ip, 0);
    let socket: StdSocket =
        StdSocket::bind(requested).map_err(|e| PilotError::Bind(IoCause::capture(&e)))?;
    socket
        .set_nonblocking(true)
        .map_err(|e| PilotError::Nonblocking(IoCause::capture(&e)))?;
    let local: SocketAddr = checked_local_endpoint(
        requested,
        socket
            .local_addr()
            .map_err(|e| PilotError::LocalAddress(IoCause::capture(&e)))?,
    )?;
    Ok(PreparedSlot {
        source_policy: source_policy::SourceMode::UnmanagedLab,
        socket,
        peer,
        local,
        packet,
        identity: Arc::new(()),
        profile: None,
    })
}

/// Admit the address read from an owned socket against its original ephemeral
/// loopback bind request. Port allocation may change only the port.
///
/// # Errors
/// Reject a non-ephemeral or non-loopback request, a zero assigned port or a
/// changed address, including IPv6 scope and flow information.
fn checked_local_endpoint(
    mut requested: SocketAddr,
    local: SocketAddr,
) -> Result<SocketAddr, PilotError> {
    if requested.port() != 0 || !requested.ip().is_loopback() || local.port() == 0 {
        return Err(PilotError::InvalidPeer);
    }
    requested.set_port(local.port());
    if local != requested {
        return Err(PilotError::InvalidPeer);
    }
    Ok(local)
}

/// One historical terminal association outcome, without current confidence,
/// sample eligibility or authentication authority. Later stop/invalidation
/// retires only unfinished slots and does not rewrite a completed outcome.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    /// A managed laboratory source policy refused or invalidated this request.
    SourcePolicy,
    /// One raw ordinary header was accepted; this is not a time sample.
    Header,
    /// One correlated stratum-zero message ended the query as opaque control.
    Control,
    /// The declared exclusive processing deadline was reached.
    Timeout,
    /// The serialized owner admitted a stop request.
    Stopped,
    /// The serialized owner admitted a changed pilot generation.
    Stale,
    /// A laboratory work cap was exhausted; no extra query was sent.
    Budget,
    /// Native I/O failed, returned an anomalous short send, or was refused before submission.
    Io,
}

impl Status {
    /// Return a fixed bounded diagnostic code without payload formatting.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SourcePolicy => "source-policy",
            Self::Header => "header",
            Self::Control => "control",
            Self::Timeout => "timeout",
            Self::Stopped => "stopped",
            Self::Stale => "stale",
            Self::Budget => "budget",
            Self::Io => "io",
        }
    }
}

/// A system-wall reading bracketed by two monotonic readings.
/// These are local software observations without a UTC/monotonic mapping
/// claim. None is a wire or kernel timestamp.
#[derive(Clone, Copy)]
pub struct SoftwareClock {
    /// Local monotonic reading taken first.
    mono: Instant,
    /// Immediately following system-wall reading; no accuracy assertion.
    utc: SystemTime,
    /// Monotonic read immediately after the wall read, bounding its placement only.
    mono_after: Instant,
}
impl SoftwareClock {
    /// Capture adjacent local monotonic and wall readings without a mapping claim.
    #[cfg(any(not(windows), test))]
    fn capture() -> Self {
        Self {
            mono: Instant::now(),
            utc: SystemTime::now(),
            mono_after: Instant::now(),
        }
    }
    /// Whether either raw monotonic reading reaches the original exclusive cutoff.
    fn reaches_cutoff(&self, deadline: Instant) -> bool {
        self.mono >= deadline || self.mono_after >= deadline
    }

    /// Return the captured local monotonic observation.
    #[must_use]
    pub fn monotonic(self) -> Instant {
        self.mono
    }
    /// Return the adjacent system-wall observation without an accuracy claim.
    #[must_use]
    pub fn utc(self) -> SystemTime {
        self.utc
    }

    /// Return the completed wall-read bracket; this is no wire-time error bound.
    #[must_use]
    pub fn monotonic_after(self) -> Instant {
        self.mono_after
    }
}

/// Historical origin shared by requests in one actual private execution.
/// Retention carries no socket/runtime, clock mapping, generation or authority.
struct RunClockContext {
    /// Actual run start or original checked Control origin, before acquisition I/O.
    origin: Instant,
}

/// Read-only transport observations and explicitly conditional nominal arithmetic.
/// Neither raw header retention nor a measurement grants sample/trust authority.
pub struct TransportFacts {
    /// One sealed original source/configuration context, absent for unmanaged work.
    source_context: Option<source_policy::SourceContext>,
    /// Local readings immediately before the successful `try_send_to` call.
    send_before: SoftwareClock,
    /// Local readings immediately after that synchronous call returned.
    send_after: SoftwareClock,
    /// Local readings when the selected receive future returned.
    read_return: SoftwareClock,
    /// Original native dispositions alongside the three software brackets in acquisition order.
    #[cfg(windows)]
    native_clock: [Option<NativeClockObservation>; 3],
    /// Fresh exclusive-owner reading immediately before result commit.
    processing: Instant,
    /// Exact nonzero peer T2 representation without era interpretation.
    peer_receive_bits: u64,
    /// Exact nonzero peer T3 representation without era interpretation.
    peer_transmit_bits: u64,
    /// Exact complete immutable header, including uninterpreted LI/root/reference fields.
    header: RawHeader,
    /// Actual receive peer, equal to this request's checked destination.
    peer: SocketAddr,
    /// Actual bound endpoint for this socket lifetime.
    local: SocketAddr,
    /// Historical socket/request identity; retaining it retains no native handle.
    identity: Arc<()>,
    /// Shared historical run origin, distinct from this request/socket identity.
    run_context: Arc<RunClockContext>,
    /// One terminal conditional measurement or diagnosed semantic refusal.
    measurement: Result<ExperimentalMeasurement, MeasurementRefusal>,
    /// Original independent date/model declaration, retained even on refusal.
    profile: Option<ExperimentalProfile>,
}
impl TransportFacts {
    /// Borrow original managed-source provenance without granting current validity.
    ///
    /// This is distinct from endpoint, exchange, run and session identity. Later
    /// stop, policy changes and retirement cannot rewrite a committed fact.
    /// Unmanaged laboratory acquisitions explicitly return `None`.
    #[must_use]
    pub const fn source_identity(&self) -> Option<&SourceIdentity> {
        match &self.source_context {
            Some(context) => Some(context.identity()),
            None => None,
        }
    }

    /// Borrow the actual configuration issued before this acquisition.
    ///
    /// Absent for unmanaged or explicitly unconfigured laboratory sources.
    /// Replacement cannot rewrite this historical value or grant current use.
    #[must_use]
    pub const fn source_configuration(&self) -> Option<&SourceConfigurationSnapshot> {
        match &self.source_context {
            Some(context) => context.configuration(),
            None => None,
        }
    }

    /// Return the original declared scope/model, never a window inferred from results.
    #[must_use]
    pub fn experimental_profile(&self) -> Option<ExperimentalProfile> {
        self.profile
    }

    /// Return the exact inert header; callers must not log packets or correlation bits.
    #[must_use]
    pub fn header(&self) -> RawHeader {
        self.header
    }

    /// Return the actual receive peer, without authentication or independent-vote authority.
    #[must_use]
    pub fn peer_endpoint(&self) -> SocketAddr {
        self.peer
    }

    /// Return this historical socket's actual local endpoint.
    #[must_use]
    pub fn local_endpoint(&self) -> SocketAddr {
        self.local
    }

    /// Compare actual socket/request lifetime identity, never numeric endpoint reuse.
    #[must_use]
    pub fn same_exchange(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.identity, &other.identity)
    }

    /// Borrow an exact relative view of two successful measurements from this run.
    ///
    /// Differences are self minus anchor. Neither selecting an anchor nor returning
    /// this view refreshes acquisition age, supplies source agreement or admits
    /// history, physical UTC accuracy, authentication or a clock operation.
    ///
    /// # Errors
    /// Preserve distinct-run, original measurement, reference or arithmetic refusal.
    pub fn relative_to<'a>(
        &'a self,
        anchor: &'a Self,
    ) -> Result<ExperimentalRelativeMeasurement<'a>, RelativeMeasurementRefusal> {
        ExperimentalRelativeMeasurement::new(self, anchor)
    }

    /// Borrow conditional nominal arithmetic or its bounded refusal.
    ///
    /// # Errors
    /// Preserve absent/inconsistent mapping, conflicting source scale, date/era,
    /// protocol or arithmetic refusal.
    pub fn measurement(&self) -> Result<&ExperimentalMeasurement, MeasurementRefusal> {
        self.measurement.as_ref().map_err(|reason| *reason)
    }
    /// Return the local readings before the confirmed native send.
    #[must_use]
    pub fn send_before(&self) -> SoftwareClock {
        self.send_before
    }
    /// Return the local readings after that native send returned.
    #[must_use]
    pub fn send_after(&self) -> SoftwareClock {
        self.send_after
    }
    /// Return the actual selected receive-return readings.
    #[must_use]
    pub fn read_return(&self) -> SoftwareClock {
        self.read_return
    }

    /// Return the original Windows clock-read dispositions in pre-send,
    /// send-return, then selected receive-return order. A missing value means
    /// that capture did not invoke the Windows adapter.
    #[cfg(windows)]
    #[must_use]
    pub const fn application_native_clock_captures(&self) -> [Option<NativeClockObservation>; 3] {
        self.native_clock
    }
    /// Return the fresh exclusive-owner commit reading.
    #[must_use]
    pub fn processing(&self) -> Instant {
        self.processing
    }
    /// Measure from the retained receive bracket's trailing reading to its original commit.
    ///
    /// Reversed readings or unavailable subtraction leave the interval unknown.
    fn receive_to_commit_age(&self) -> Option<Duration> {
        let trailing: Instant = self.read_return.mono_after;
        if self.read_return.mono > trailing || trailing > self.processing {
            return None;
        }
        self.processing.checked_duration_since(trailing)
    }

    /// Return the exact peer T2 bits without era/eligibility interpretation.
    #[must_use]
    pub fn peer_receive_bits(&self) -> u64 {
        self.peer_receive_bits
    }
    /// Return the exact peer T3 bits without era/eligibility interpretation.
    #[must_use]
    pub fn peer_transmit_bits(&self) -> u64 {
        self.peer_transmit_bits
    }
}

/// The terminal I/O distinction, carrying only closed and payload-free causes.
enum IoOutcome {
    /// An actual operation's captured category and optional raw platform code.
    Native(IoCause),
    /// A send returned an anomalous length, without an operating-system error.
    ShortSend,
    /// The pre-send capture started before registration or reversed before expiry.
    PreSendCaptureOrder,
}

/// A terminal status and its matching payload form one indivisible owner value.
/// Independent send/rejection history remains outside this value.
enum TerminalOutcome {
    /// Preserve the closed source-policy refusal without exposing its keys.
    SourcePolicy(SourcePolicyError),
    /// One validated ordinary header with its stratum and native-path observations.
    Header {
        /// The validated ordinary header's nonzero stratum.
        stratum: u8,
        /// One owned bounded allocation for the accepted header's complete evidence.
        /// At most two per pilot; report drop releases it, retaining no native handle.
        /// Boxing keeps pending/failed states independent of the large terminal payload.
        facts: Box<TransportFacts>,
    },
    /// Correlated stratum-zero control with opaque reference-ID bits.
    Control {
        /// The correlated control header's opaque reference-ID bits.
        code: u32,
    },
    /// The exclusive processing deadline was reached before completion.
    Timeout,
    /// The owner admitted stop before this slot completed.
    Stopped,
    /// The owner admitted a new generation before this slot completed.
    Stale,
    /// A declared work budget was exhausted.
    Budget,
    /// A local capture refusal, native error or anomalous send length ended the slot.
    Io(IoOutcome),
}
impl TerminalOutcome {
    /// Project the fixed historical status without exposing the private representation.
    fn status(&self) -> Status {
        match self {
            Self::SourcePolicy(_) => Status::SourcePolicy,
            Self::Header { .. } => Status::Header,
            Self::Control { .. } => Status::Control,
            Self::Timeout => Status::Timeout,
            Self::Stopped => Status::Stopped,
            Self::Stale => Status::Stale,
            Self::Budget => Status::Budget,
            Self::Io(_) => Status::Io,
        }
    }
    /// Return an ordinary-header stratum only with its matching facts.
    fn stratum(&self) -> Option<u8> {
        match self {
            Self::Header { stratum, .. } => Some(*stratum),
            _ => None,
        }
    }
    /// Borrow facts only from the ordinary-header outcome that owns them.
    fn facts(&self) -> Option<&TransportFacts> {
        match self {
            Self::Header { facts, .. } => Some(facts),
            _ => None,
        }
    }
    /// Return opaque reference bits only from their correlated control outcome.
    fn control_code(&self) -> Option<u32> {
        match self {
            Self::Control { code } => Some(*code),
            _ => None,
        }
    }
    /// Preserve a captured cause even when that cause has no raw platform code.
    /// A local refusal or anomalous send length has no native cause.
    fn io_cause(&self) -> Option<IoCause> {
        match self {
            Self::Io(IoOutcome::Native(cause)) => Some(*cause),
            _ => None,
        }
    }
    /// Preserve the closed managed-policy cause independently of native errors.
    fn source_policy_refusal(&self) -> Option<SourcePolicyError> {
        match self {
            Self::SourcePolicy(cause) => Some(*cause),
            _ => None,
        }
    }
}

/// Original local Tokio send-API result for one historical association.
/// This does not establish OS syscall entry, peer receipt, statistical admission
/// or native retirement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "inspect the original send-call disposition before classifying a terminal attempt"]
pub enum SendDisposition {
    /// This request never entered Tokio's `try_send_to` method.
    NotInvoked,
    /// Tokio's `try_send_to` was called, but no complete 48-byte send was confirmed.
    /// Its `WouldBlock` path can return before an OS send call, so this does not
    /// classify syscall entry, native delivery or completion.
    InvokedUnconfirmed,
    /// Tokio's send method returned the complete 48-byte request length.
    /// This confirms only the local call result, not peer receipt or native retirement.
    ConfirmedComplete,
}

/// Ordered original process-monotonic observations around a confirmed local send.
///
/// The two reads in each pair bracket that observation's application clock
/// capture. They do not identify the syscall, wire transmit time or peer
/// receive time. The enclosing attempt owns its original cutoff separately.
///
/// ```compile_fail,E0451
/// use nevrotick_engine::ConfirmedSendTiming;
/// use std::time::Instant;
/// fn forge(at: Instant) -> ConfirmedSendTiming {
///     ConfirmedSendTiming { before: [at; 2], after: [at; 2] }
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "retain the original ordered send observations"]
pub struct ConfirmedSendTiming {
    /// Monotonic readings around the pre-call clock capture.
    before: [Instant; 2],
    /// Monotonic readings around the post-call clock capture.
    after: [Instant; 2],
}

impl ConfirmedSendTiming {
    /// Retain the exact four readings within the owner-supplied local bounds.
    fn from_bracket(
        bracket: &SendBracket,
        registered_at: Instant,
        latest: Instant,
    ) -> Option<Self> {
        let before: SoftwareClock = bracket.before.software();
        let after: SoftwareClock = bracket.after.software();
        if registered_at > before.mono
            || before.mono > before.mono_after
            || before.mono_after > after.mono
            || after.mono > after.mono_after
            || after.mono_after > latest
        {
            return None;
        }
        Some(Self {
            before: [before.mono, before.mono_after],
            after: [after.mono, after.mono_after],
        })
    }

    /// Return the original pre-call capture's opening and closing readings.
    #[must_use]
    pub const fn before_call(&self) -> [Instant; 2] {
        self.before
    }

    /// Return the original post-call capture's opening and closing readings.
    #[must_use]
    pub const fn after_call(&self) -> [Instant; 2] {
        self.after
    }
}

/// Process-local capture of one structurally correlated response.
///
/// The selected datagram matched the original endpoint and request origin in
/// a complete `NTPv4` server header. The capture can precede a protocol or
/// policy refusal. These are application observations without authentication
/// or wire-time authority. The readings enclose the clock capture taken after
/// the receive call returns.
///
/// ```compile_fail,E0451
/// use nevrotick_engine::CorrelatedResponseTiming;
/// use std::time::Instant;
/// fn forge(at: Instant) -> CorrelatedResponseTiming {
///     CorrelatedResponseTiming { capture: [at; 2], cutoff: at }
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "retain the original response capture and its cutoff together"]
pub struct CorrelatedResponseTiming {
    /// Original ordered application clock reads enclosing receive capture.
    capture: [Instant; 2],
    /// Exclusive cutoff of the original request owner.
    cutoff: Instant,
}

impl CorrelatedResponseTiming {
    /// Return the exact opening and closing monotonic observations.
    #[must_use]
    pub const fn capture(&self) -> [Instant; 2] {
        self.capture
    }

    /// Return the original exclusive cutoff, strictly after both readings.
    #[must_use]
    pub const fn cutoff(&self) -> Instant {
        self.cutoff
    }
}

/// Position of an issued request when its original socket owner committed Stop.
/// This classifies only the local Tokio call result. A selected read may be
/// charged after Stop; the receive count alone establishes neither its order
/// nor Q's received-response stage. Q accounting must check separate facts.
/// It gives no OS-call, peer receipt, native completion, statistical admission
/// or current-authority credit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "retain the unknown position when a stopped send was not confirmed"]
pub enum StoppedSendPosition {
    /// Stop preceded entry to Tokio's send method for this request.
    BeforeMethodEntry,
    /// Tokio returned the complete request length before Stop was committed.
    AfterConfirmedLocalSend,
    /// Tokio was entered, but returned no confirmed complete request length.
    /// `WouldBlock` may have returned without an OS call.
    EnteredUnconfirmed,
}

/// Bounded historical per-association output; no packet/token formatting route.
/// A completed result remains historical after later stop/invalidation; it
/// confers no current confidence, sample eligibility or authentication authority.
pub struct SlotReport {
    /// Zero-based association index: zero or one for a pilot; zero through two for a series.
    slot: u8,
    /// Actual bound local endpoint.
    local: SocketAddr,
    /// Single terminal owner outcome, inseparable from its matching payload.
    outcome: TerminalOutcome,
    /// First terminal transition of this live socket owner on its local monotonic clock.
    terminal_at: Instant,
    /// Send-API disposition retained by the live socket owner.
    send_disposition: SendDisposition,
    /// Original ordered send timing, when the complete call supplied valid readings.
    confirmed_send_timing: Option<ConfirmedSendTiming>,
    /// First ordered in-window correlated capture seen while processing the original request.
    first_correlated_response_timing: Option<CorrelatedResponseTiming>,
    /// Selected actual datagram results, including native oversize errors, at most 64.
    received: u16,
    /// Selected datagrams not committed as header/control; at most received.
    rejected: u16,
    /// Most recent protocol/parser failure, without retained packet contents.
    last_rejection: Option<Rejection>,
}
impl SlotReport {
    /// Check the run or registration lower bound and the first terminal
    /// before transferring the report. Send and response summaries also
    /// survive non-header outcomes. Their constructors already order each
    /// bracket. The original cutoff is a limit, not an observed reading.
    /// In-window reversals remain evidence for the measurement diagnostic.
    fn timing_within_attempt(&self, earliest: Instant) -> bool {
        let attempt: std::ops::RangeInclusive<Instant> = earliest..=self.terminal_at;
        earliest <= self.terminal_at
            && self
                .confirmed_send_timing
                .is_none_or(|send: ConfirmedSendTiming| -> bool {
                    attempt.contains(&send.before[0]) && attempt.contains(&send.after[1])
                })
            && self.first_correlated_response_timing.is_none_or(
                |response: CorrelatedResponseTiming| -> bool {
                    attempt.contains(&response.capture[0]) && attempt.contains(&response.capture[1])
                },
            )
            && self.facts().is_none_or(|facts: &TransportFacts| {
                attempt.contains(&facts.processing)
                    && [&facts.send_before, &facts.send_after, &facts.read_return]
                        .into_iter()
                        .all(|capture: &SoftwareClock| {
                            attempt.contains(&capture.mono) && attempt.contains(&capture.mono_after)
                        })
            })
    }

    /// Write this owned report's single bounded measurement diagnostic, if present.
    ///
    /// The CLI delegates directly to this writer. Tests can compare these exact
    /// bytes with this same report's retained captures, independently of the
    /// measurement calculation. No raw header, token or native error is formatted.
    /// An unavailable measurement includes the original receive-to-commit
    /// interval when the retained local readings support it.
    /// Both elapsed bounds between the original application wall reads are
    /// included when the full capture order is valid.
    /// Non-header outcomes write nothing; a record is always below 1,024 bytes.
    /// The borrowed report remains unchanged, including on partial output failure.
    ///
    /// # Errors
    /// Return the output sink's error; previously written bytes are not a complete record.
    pub fn write_measurement(&self, output: &mut impl io::Write) -> io::Result<()> {
        let Some(facts) = self.facts() else {
            return Ok(());
        };
        let slot = self.slot;
        match facts.measurement() {
            Ok(value) => {
                let [t1, t2, t3, t4] = value.coordinates();
                let [r1, r4] = value.local_fractional_remainders();
                let arithmetic = value.arithmetic();
                write!(
                    output,
                    "event=measurement slot={slot} status=nominal_software authentication=none eligible=0 mapping=declared_experimental_observed_consistent capture=software_bracketed wire_error=unknown phase_q33={} rtt_q32={} t1_q32={} t2_q32={} t3_q32={} t4_q32={} local_r1={r1} local_r4={r4} residual_denominator=1000000000 declared_limit_ns={} observed_residual_ns={} age_ns={}",
                    arithmetic.offset().numerator(),
                    arithmetic.round_trip().numerator(),
                    t1.ticks(),
                    t2.ticks(),
                    t3.ticks(),
                    t4.ticks(),
                    value.declared_limit_ns(),
                    value.observed_residual_ns(),
                    value.acquisition_age().as_nanos(),
                )?;
            }
            Err(reason) => {
                let mapping = if reason == MeasurementRefusal::Unavailable {
                    "absent"
                } else {
                    "declared_experimental"
                };
                write!(
                    output,
                    "event=measurement slot={slot} status=unavailable reason={} authentication=none eligible=0 capture=software_bracketed mapping={mapping} wire_error=unknown",
                    reason.as_str(),
                )?;
                if let Some(age) = facts.receive_to_commit_age() {
                    write!(output, " receive_to_commit_ns={}", age.as_nanos())?;
                }
            }
        }
        if let Ok([minimum, maximum]) = measurement::application_elapsed_bounds(facts) {
            write!(
                output,
                " app_wall_elapsed_min_ns={minimum} app_wall_elapsed_max_ns={maximum}"
            )?;
        }
        writeln!(output)
    }

    /// Return the fixed request index: 0..2 for a pilot or 0..3 for a series.
    #[must_use]
    pub fn slot(&self) -> u8 {
        self.slot
    }
    /// Return the actual captured ephemeral local address.
    #[must_use]
    pub fn local_endpoint(&self) -> SocketAddr {
        self.local
    }
    /// Return this association's historical terminal owner status, not current confidence.
    #[must_use]
    pub fn status(&self) -> Status {
        self.outcome.status()
    }
    /// Report whether Tokio returned the complete 48-byte request length.
    #[must_use]
    pub fn sent(&self) -> bool {
        self.send_disposition == SendDisposition::ConfirmedComplete
    }
    /// Return the original API outcome without inferring syscall entry, peer
    /// receipt or native completion.
    pub const fn send_disposition(&self) -> SendDisposition {
        self.send_disposition
    }
    /// Return the original local send timing, if it was confirmed and ordered.
    ///
    /// A complete send may lack timing if its captures do not fit the original
    /// socket-owner lifetime. This does not evaluate an address attempt cutoff.
    #[must_use]
    pub const fn confirmed_send_timing(&self) -> Option<ConfirmedSendTiming> {
        self.confirmed_send_timing
    }
    /// Return the first selected correlated response with usable local timing.
    ///
    /// It precedes the original cutoff and fits the original send and terminal
    /// observations. It can survive rejection or the post-selection retirement
    /// check. Absent timing leaves peer silence and continuous receipt coverage
    /// unknown.
    #[must_use]
    pub const fn first_correlated_response_timing(&self) -> Option<CorrelatedResponseTiming> {
        self.first_correlated_response_timing
    }
    /// Classify only this issued slot's own Stop using its retained send result.
    /// An entered but unconfirmed method remains unknown relative to an OS send.
    /// Other terminal outcomes, including a header followed by a later series
    /// Stop, have no cancellation position and retain their original meaning.
    #[must_use]
    pub const fn stop_position(&self) -> Option<StoppedSendPosition> {
        match &self.outcome {
            TerminalOutcome::Stopped => Some(match self.send_disposition {
                SendDisposition::NotInvoked => StoppedSendPosition::BeforeMethodEntry,
                SendDisposition::ConfirmedComplete => StoppedSendPosition::AfterConfirmedLocalSend,
                SendDisposition::InvokedUnconfirmed => StoppedSendPosition::EnteredUnconfirmed,
            }),
            _ => None,
        }
    }
    /// Return the bounded number of selected actual datagram outcomes.
    #[must_use]
    pub fn received(&self) -> u16 {
        self.received
    }
    /// Return the bounded number of selected datagrams not committed.
    #[must_use]
    pub fn rejected(&self) -> u16 {
        self.rejected
    }
    /// Return a stratum only for a completed ordinary raw header.
    #[must_use]
    pub fn stratum(&self) -> Option<u8> {
        self.outcome.stratum()
    }
    /// Borrow committed native-path facts, without a sample/trust conversion.
    #[must_use]
    pub fn facts(&self) -> Option<&TransportFacts> {
        self.outcome.facts()
    }
    /// Return opaque reference bits only for a completed stratum-zero control.
    #[must_use]
    pub fn control_code(&self) -> Option<u32> {
        self.outcome.control_code()
    }
    /// Return the bounded actual runtime I/O cause, if one ended this slot.
    #[must_use]
    pub fn io_cause(&self) -> Option<IoCause> {
        self.outcome.io_cause()
    }
    /// Report a pre-registration or internally reversed capture that ended the slot.
    ///
    /// The refusal preserves no native error or time observation.
    #[must_use]
    pub const fn capture_refusal(&self) -> Option<MeasurementRefusal> {
        match &self.outcome {
            TerminalOutcome::Io(IoOutcome::PreSendCaptureOrder) => {
                Some(MeasurementRefusal::CaptureOrder)
            }
            _ => None,
        }
    }
    /// Return a closed managed laboratory policy refusal; this is no authority to retry.
    #[must_use]
    pub fn source_policy_refusal(&self) -> Option<SourcePolicyError> {
        self.outcome.source_policy_refusal()
    }
    /// Return the most recent protocol/parser rejection, if that stage was reached.
    ///
    /// Lifecycle guards may reject selected data without replacing this value.
    #[must_use]
    pub fn last_rejection(&self) -> Option<Rejection> {
        self.last_rejection
    }
}

/// Socket ownership has ended. Only the outer owner can observe runtime teardown.
struct RetiredPilot {
    /// Original active-operation origin, before runtime construction.
    started: Instant,
    /// Original exclusive cutoff for a timeout outcome.
    deadline: Instant,
    /// Both first terminal observations, in association order.
    slots: [SlotReport; 2],
    /// Reading taken after both Rust socket drops returned.
    sockets_drop_returned: Instant,
}

impl RetiredPilot {
    /// Publish the elapsed time only after cleanup encloses the original history.
    /// Equal readings are legal. Compare instants directly because a small
    /// reversal can produce a zero duration even with checked subtraction.
    ///
    /// # Errors
    /// Reject inconsistent run, timeout, terminal, socket drop or cleanup timing.
    fn complete_at(self, completed: Instant) -> Result<PilotReport, PilotError> {
        if completed < self.sockets_drop_returned
            || self.slots.iter().any(|slot| {
                !slot.timing_within_attempt(self.started)
                    || slot.terminal_at > self.sockets_drop_returned
                    || (slot.status() == Status::Timeout && slot.terminal_at < self.deadline)
            })
        {
            return Err(PilotError::InternalState);
        }
        let elapsed: Duration = completed
            .checked_duration_since(self.started)
            .ok_or(PilotError::InternalState)?;
        Ok(PilotReport {
            slots: self.slots,
            done_elapsed_ns: elapsed.as_nanos(),
            sockets_drop_returned: self.sockets_drop_returned,
        })
    }
}

/// Two historical terminal reports after Rust socket ownership was dropped.
/// Later stop/invalidation retires unfinished slots only; an earlier completed
/// result remains a historical fact and confers no current confidence.
pub struct PilotReport {
    /// Exactly two bounded terminal association reports.
    slots: [SlotReport; 2],
    /// Elapsed active operation through runtime/timer cleanup; excludes `prepare()`.
    done_elapsed_ns: u128,
    /// Rust socket drops returned; not native AFD completion evidence.
    sockets_drop_returned: Instant,
}
impl PilotReport {
    /// Borrow the two historical terminal reports; neither grants current confidence.
    #[must_use]
    pub fn slots(&self) -> &[SlotReport; 2] {
        &self.slots
    }
    /// Return active elapsed time including owned runtime/timer cleanup, excluding `prepare()`.
    #[must_use]
    pub fn done_elapsed_ns(&self) -> u128 {
        self.done_elapsed_ns
    }
    /// Rust ownership was dropped. This is NOT native AFD completion/release evidence.
    /// Return when Rust socket ownership drops returned; this is not native AFD completion.
    #[must_use]
    pub fn socket_drop_returned(&self) -> Instant {
        self.sockets_drop_returned
    }
}

#[derive(Clone, Copy)]
/// Local software bracket around one confirmed full native send.
struct SendBracket {
    /// Taken immediately before `try_send_to`.
    before: ApplicationClockCapture,
    /// Taken immediately after its result.
    after: ApplicationClockCapture,
}
/// Private one-way query lifecycle; no terminal slot can be rearmed.
enum Phase {
    /// Waiting for writable readiness before the sole actual send.
    Sending,
    /// Full send confirmed; one matching result may still complete.
    Pending(SendBracket),
    /// Terminal for this pilot, retaining the same original confirmed bracket.
    Done(TerminalOutcome, Option<SendBracket>),
}

/// Exclusive runtime owner; no rearm or socket-cloning API.
struct LiveSlot {
    /// Bounded test observations for one charged serial reply only.
    #[cfg(test)]
    test_serial_reads: Option<source_policy::observations::SerialReads>,
    /// Invocation-local causal notification; absent from every production build.
    #[cfg(test)]
    test_final_guard_observer: Option<series::TestFinalGuardObserver>,
    /// Actual managed policy, wait custody and request stamp, or explicit unmanaged lab mode.
    policy: source_policy::LivePolicy,
    /// Sole registered native socket owner.
    socket: UdpSocket,
    /// Immutable exact response peer.
    peer: SocketAddr,
    /// Captured actual local endpoint.
    local: SocketAddr,
    /// Immutable sole request; correlation stays private.
    packet: [u8; PACKET_BYTES],
    /// Unique prepared socket/request lifetime, never inferred from an address.
    identity: Arc<()>,
    /// Immutable actual-run identity and common origin for this execution's requests.
    run_context: Arc<RunClockContext>,
    /// Local monotonic instant after successful Tokio socket registration.
    registered_at: Instant,
    /// This prepared request's immutable experimental model and date declaration.
    profile: Option<ExperimentalProfile>,
    /// One-way sending/pending/terminal state.
    phase: Phase,
    /// First terminal transition only; later control cannot rewrite it.
    terminal_at: Option<Instant>,
    /// Tokio's send method was entered at least once, independently of
    /// readiness attempts and pre-send capture refusals.
    send_api_invoked: bool,
    /// First correlated response that had ordered readings inside the cutoff.
    first_correlated_response_timing: Option<CorrelatedResponseTiming>,
    /// Bounded count of selected native datagram outcomes.
    received: u16,
    /// Bounded count of rejected actual datagrams.
    rejected: u16,
    /// At most `SEND_READY_CAP` readiness-driven `try_send_to` attempts.
    send_attempts: u16,
    /// Latest bounded parser/protocol rejection; lifecycle rejection is separate.
    last_rejection: Option<Rejection>,
}
impl LiveSlot {
    /// Register one privately owned actual nonblocking socket without cloning it.
    ///
    /// # Errors
    /// Return the captured native registration error.
    fn from_prepared(
        value: PreparedSlot,
        run_context: Arc<RunClockContext>,
    ) -> Result<Self, PilotError> {
        let socket = UdpSocket::from_std(value.socket)
            .map_err(|e| PilotError::Registration(IoCause::capture(&e)))?;
        let registered_at: Instant = Instant::now();
        Ok(Self {
            #[cfg(test)]
            test_final_guard_observer: None,
            #[cfg(test)]
            test_serial_reads: None,
            policy: source_policy::LivePolicy::from_mode(value.source_policy),
            socket,
            peer: value.peer,
            local: value.local,
            packet: value.packet,
            identity: value.identity,
            run_context,
            registered_at,
            profile: value.profile,
            phase: Phase::Sending,
            terminal_at: None,
            send_api_invoked: false,
            first_correlated_response_timing: None,
            received: 0,
            rejected: 0,
            send_attempts: 0,
            last_rejection: None,
        })
    }
    /// Commit a complete terminal outcome once; later outcomes cannot overwrite history.
    fn finish(&mut self, outcome: TerminalOutcome) {
        let confirmed: Option<SendBracket> = match &self.phase {
            Phase::Done(..) => return,
            Phase::Sending => None,
            Phase::Pending(bracket) => Some(*bracket),
        };
        self.terminal_at = Some(Instant::now());
        self.phase = Phase::Done(outcome, confirmed);
    }
    /// Borrow the coupled terminal outcome; active sending/pending phases have none.
    fn terminal(&self) -> Option<&TerminalOutcome> {
        match &self.phase {
            Phase::Done(outcome, _) => Some(outcome),
            _ => None,
        }
    }
    /// Report whether this one-query slot is terminal.
    fn done(&self) -> bool {
        self.terminal().is_some()
    }
    /// Observe the actual complete local send independently of phase in controls.
    #[cfg(test)]
    fn sent(&self) -> bool {
        matches!(&self.phase, Phase::Pending(_) | Phase::Done(_, Some(_)))
    }
    /// Report whether the sole request still waits for writable readiness.
    fn can_send(&self) -> bool {
        matches!(&self.phase, Phase::Sending) && self.policy.wants_writable()
    }
    /// Report pending state and remaining declared receive-work budget.
    fn can_receive(&self) -> bool {
        matches!(&self.phase, Phase::Pending(_)) && self.received < RECEIVE_CAP
    }
    /// Mark entry to the original synchronous Tokio send method for both managed
    /// and unmanaged routes. Tokio can return `WouldBlock` without an OS call;
    /// a short return, error or `WouldBlock` confirms no complete local send.
    /// # Errors
    /// Propagate the socket error after recording method entry.
    fn try_send_request(&mut self) -> io::Result<usize> {
        self.send_api_invoked = true;
        self.socket.try_send_to(&self.packet, self.peer)
    }
    /// Admit the existing pre-send capture before the caller can reserve or send.
    /// Either reading at the original cutoff keeps expiry precedence. The whole
    /// ordered bracket must belong to this registered socket before submission.
    fn admit_send_capture(&mut self, before: &SoftwareClock, deadline: Instant) -> bool {
        if before.reaches_cutoff(deadline) {
            self.expire();
            return false;
        }
        if before.mono < self.registered_at || before.mono > before.mono_after {
            self.finish(TerminalOutcome::Io(IoOutcome::PreSendCaptureOrder));
            return false;
        }
        true
    }
    /// Retire only from the trusted owner deadline; an exhausted read budget reports Budget.
    fn expire(&mut self) {
        self.finish(if self.received == RECEIVE_CAP {
            TerminalOutcome::Budget
        } else {
            TerminalOutcome::Timeout
        });
    }
    /// Consume a terminal owner and drop its unique Rust socket ownership.
    ///
    /// # Errors
    /// Reject a nonterminal state, inconsistent send confirmation or out-of-range index.
    fn into_report(self, slot: u8) -> Result<SlotReport, PilotError> {
        if slot > 2 {
            return Err(PilotError::InternalState);
        }
        let Phase::Done(outcome, confirmed) = self.phase else {
            return Err(PilotError::InternalState);
        };
        let terminal_at: Instant = self.terminal_at.ok_or(PilotError::InternalState)?;
        let send_disposition: SendDisposition = match (self.send_api_invoked, confirmed.is_some()) {
            (false, false) => SendDisposition::NotInvoked,
            (true, false) => SendDisposition::InvokedUnconfirmed,
            (true, true) => SendDisposition::ConfirmedComplete,
            (false, true) => return Err(PilotError::InternalState),
        };
        let report: SlotReport = SlotReport {
            slot,
            local: self.local,
            outcome,
            terminal_at,
            send_disposition,
            confirmed_send_timing: confirmed.as_ref().and_then(|bracket: &SendBracket| {
                ConfirmedSendTiming::from_bracket(bracket, self.registered_at, terminal_at)
            }),
            first_correlated_response_timing: self
                .first_correlated_response_timing
                .filter(|timing: &CorrelatedResponseTiming| timing.capture[1] <= terminal_at),
            received: self.received,
            rejected: self.rejected,
            last_rejection: self.last_rejection,
        };
        drop(self.socket);
        Ok(report)
    }
}

/// One selected await result; no packet bytes escape the owner buffer.
enum Wake {
    /// An actual relevant policy change, eligibility floor or contention release became ready.
    SourcePolicy,
    /// A watch change arrived, or its sender side closed.
    Control(bool),
    /// The declared common active-operation deadline became ready.
    Deadline,
    /// Readiness only; actual sending occurs after fresh owner guards.
    Writable {
        /// Fixed association index produced only by the two select branches.
        slot: usize,
        /// Actual readiness result.
        result: io::Result<()>,
    },
    /// A complete selected receive result and adjacent software readings.
    Read {
        /// Fixed association index produced only by the two select branches.
        slot: usize,
        /// Classified actual return; consumed oversize never exposes partial bytes.
        result: NativeReadOutcome,
        /// Captured only when this receive future returned ready.
        read: ApplicationClockCapture,
    },
}

/// Copy the latest watch snapshot and release its borrow before any await/effect.
fn latest(receiver: &mut watch::Receiver<Control>) -> Control {
    *receiver.borrow_and_update()
}
/// Admit stop/generation requests serially; prior committed results remain unchanged.
fn retire_for_control(slots: &mut [LiveSlot; 2], state: Control) {
    if state.stop {
        for slot in slots {
            slot.finish(TerminalOutcome::Stopped);
        }
    } else if state.epoch != 0 {
        for slot in slots {
            slot.finish(TerminalOutcome::Stale);
        }
    }
}

/// Attempt one nonblocking native send after current owner guards; never repeat a confirmed/anomalous send.
/// Return the exact serialized control checkpoint that admitted or retired this attempt.
fn attempt_send(
    slot: &mut LiveSlot,
    deadline: Instant,
    control: &watch::Receiver<Control>,
) -> Control {
    attempt_send_observing(
        slot,
        deadline,
        control,
        source_policy::observations::SendReads::hardware(),
    )
}

/// Run the original send checkpoint with closed, deferred software observations.
/// Managed sends retain their own capture owner. The laboratory branch uses these
/// observations at its actual pre-send check and after the synchronous return.
fn attempt_send_observing(
    slot: &mut LiveSlot,
    deadline: Instant,
    control: &watch::Receiver<Control>,
    mut observations: source_policy::observations::SendReads,
) -> Control {
    // Keep the actual invocation's read custody through the concrete synchronous
    // sender. Stop/invalidation linearizes before this guard or after the effect.
    let state = control.borrow();
    if state.stop {
        slot.finish(TerminalOutcome::Stopped);
        return *state;
    }
    if state.epoch != 0 {
        slot.finish(TerminalOutcome::Stale);
        return *state;
    }
    if !slot.can_send() {
        return *state;
    }
    if slot.send_attempts == SEND_READY_CAP {
        slot.finish(TerminalOutcome::Budget);
        return *state;
    }
    if matches!(
        source_policy::attempt_managed_send(slot, deadline),
        source_policy::ManagedEffect::Handled
    ) {
        return *state;
    }
    slot.send_attempts += 1;
    let before: ApplicationClockCapture = observations.capture();
    if !slot.admit_send_capture(&before.software(), deadline) {
        return *state;
    }
    let result: io::Result<usize> = slot.try_send_request();
    let after: ApplicationClockCapture = observations.capture();
    complete_send(slot, result, SendBracket { before, after });
    *state
}

/// Consume the completed synchronous send result while retaining its adjacent bracket.
/// Only a full result arms a pending request; readiness failure can rearm sending.
/// A prior pending/terminal state can never be replaced by another completion.
fn complete_send(slot: &mut LiveSlot, result: io::Result<usize>, bracket: SendBracket) {
    // Completion belongs to the invocation that already happened. Its debited
    // policy floor controls only future sending, never acceptance of this result.
    if !matches!(&slot.phase, Phase::Sending) {
        return;
    }
    match result {
        Ok(PACKET_BYTES) => {
            slot.phase = Phase::Pending(bracket);
        }
        Ok(_) => slot.finish(TerminalOutcome::Io(IoOutcome::ShortSend)), // No automatic repeat after an anomalous send.
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {} // Readiness re-arm, not a query retry.
        Err(error) => {
            slot.finish(TerminalOutcome::Io(IoOutcome::Native(IoCause::capture(
                &error,
            ))));
        }
    }
}

/// Closed source-platform identity chosen only at the native receive producer.
#[derive(Clone, Copy)]
enum NativeDatagramPlatform {
    /// Winsock reports consumed oversized UDP datagrams using code 10040.
    Windows,
    /// Other targets cannot infer consumption from that numerical code.
    Other,
}
impl NativeDatagramPlatform {
    /// Select the compiled adapter, never a CLI/configuration/caller override.
    fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Other
        }
    }
}

/// Closed result of the completed native receive; no error payload text survives.
enum NativeReadOutcome {
    /// Actual bytes copied and source from one successful native return.
    Datagram {
        /// Prefix length bounded by the owner-provided receive buffer.
        length: usize,
        /// Source from that same receive operation.
        source: SocketAddr,
    },
    /// Windows consumed/discarded one oversized datagram; partial bytes are unusable.
    ConsumedOversize,
    /// No datagram consumption is established by this bounded native error.
    Io(IoCause),
}

/// Classify one completed adapter result without reading or parsing its buffer.
/// The private caller selects the current platform; explicit alternatives support
/// pure classification controls and establish no native Windows observation.
fn classify_read_result(
    platform: NativeDatagramPlatform,
    result: io::Result<(usize, SocketAddr)>,
) -> NativeReadOutcome {
    match result {
        Ok((length, source)) => NativeReadOutcome::Datagram { length, source },
        Err(error)
            if matches!(platform, NativeDatagramPlatform::Windows)
                && error.raw_os_error() == Some(10040) =>
        {
            NativeReadOutcome::ConsumedOversize
        }
        Err(error) => NativeReadOutcome::Io(IoCause::capture(&error)),
    }
}

/// Capture the adjacent software observation before classifying a selected return.
/// The zero-or-one index is fixed by the private select branch, not external input.
fn selected_read(slot: usize, result: io::Result<(usize, SocketAddr)>) -> Wake {
    let read: ApplicationClockCapture = ApplicationClockCapture::capture();
    Wake::Read {
        slot,
        result: classify_read_result(NativeDatagramPlatform::current(), result),
        read,
    }
}

/// Charge one already selected consumed datagram before any owner-state decision.
/// Ordinary I/O failures establish no consumption and leave the counter unchanged.
/// The sole select owner supplies each result once, including after retirement.
fn charge_selected_datagram(slot: &mut LiveSlot, result: &NativeReadOutcome) -> bool {
    let consumed = matches!(
        result,
        NativeReadOutcome::Datagram { .. } | NativeReadOutcome::ConsumedOversize
    );
    if consumed {
        slot.received += 1;
    }
    consumed
}

/// Closed inert rejection reasons, never rejected packet contents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rejection {
    /// A managed reply no longer belongs to an available current source/request epoch.
    SourcePolicy(SourcePolicyError),
    /// This managed plain profile implements no disposition for the correlated control code.
    UnhandledControl,
    /// No sent request remains pending in this slot.
    NoPending,
    /// The complete datagram is outside the exact 48-byte lab profile.
    Length,
    /// Source address/port differs from the saved actual peer.
    Source,
    /// The pure complete-datagram parser rejected the input.
    Frame(ntp_wire::FrameError),
    /// The packet is not an `NTPv4` server-mode response.
    VersionOrMode,
    /// Origin bits differ from this slot's OS-generated transmitted token.
    Origin,
    /// Native software read-return time precedes the saved completed-send bracket.
    ReadBeforeSend,
    /// Ordinary header carries unsynchronized leap state or invalid stratum.
    Quality,
    /// An essential ordinary-header peer timestamp is zero.
    Timestamp,
}

/// Immutable packet facts and the current lower bound on processing time.
/// Only the serial owner can retain the proposal after policy contention.
/// Current control and deadline still require fresh checks before publication.
struct StagedReply {
    /// Sealed actual managed request/source/endpoint epochs, or explicit unmanaged lab mode.
    policy: source_policy::StagedPolicy,
    /// The precise native socket/request owner that admitted this candidate.
    identity: Arc<()>,
    /// Actual run identity retained across staging and checked again at commit.
    run_context: Arc<RunClockContext>,
    /// Checked actual peer and local endpoints retained with that identity.
    peer: SocketAddr,
    /// The original socket endpoint; numeric reuse alone supplies no identity.
    local: SocketAddr,
    /// Entire structurally admitted header; semantic interpretation cannot discard bits.
    header: RawHeader,
    /// Fallible arithmetic is staged before the final current-state/deadline guard.
    measurement: Result<ExperimentalMeasurement, MeasurementRefusal>,
    /// Original immutable context that produced the staged conditional result.
    profile: Option<ExperimentalProfile>,
    /// Actual saved send bracket captured by this owner.
    sent: SendBracket,
    /// Actual selected read-return observations.
    read: ApplicationClockCapture,
    /// Last processing checkpoint for this candidate, initially the receive return.
    processing_floor: Instant,
    /// Zero is control; ordinary values are one through fifteen.
    stratum: u8,
    /// Opaque reference-ID bits; only controls expose this value.
    code: u32,
    /// Exact peer receive bits; zero is permitted only for control.
    receive_bits: u64,
    /// Exact peer transmit bits; zero is permitted only for control.
    transmit_bits: u64,
}

impl StagedReply {
    /// Retain the first processing read without deciding the reply. The final
    /// guard must check withdrawal and the raw receive cutoff before ordering.
    fn begin_processing(mut self, observed: Instant) -> Self {
        self.processing_floor = observed;
        self
    }
}

/// Match a complete selected header to the original confirmed send.
///
/// # Errors
/// Refuse foreign source, malformed framing, nonserver header, wrong origin
/// or a read before the confirmed send.
fn correlate_reply(
    slot: &LiveSlot,
    datagram: &ReadDatagram<'_>,
    limits: FrameLimits,
    sent: &SendBracket,
) -> Result<RawHeader, Rejection> {
    if datagram.bytes.len() != PACKET_BYTES {
        return Err(Rejection::Length);
    }
    if datagram.source != slot.peer {
        return Err(Rejection::Source);
    }
    let frame: ntp_wire::RawDatagram<'_> =
        frame_no_legacy_mac_datagram(datagram.bytes, limits).map_err(Rejection::Frame)?;
    let header: RawHeader = *frame.header();
    if header.version() != 4 || header.mode() != 4 {
        return Err(Rejection::VersionOrMode);
    }
    if header.origin_timestamp().bits().to_be_bytes().as_slice() != &slot.packet[40..48] {
        return Err(Rejection::Origin);
    }
    if datagram.read.software().mono < sent.after.software().mono_after {
        return Err(Rejection::ReadBeforeSend);
    }
    Ok(header)
}

/// Match a reply while its original request still permits staging.
///
/// # Errors
/// Preserve a missing pending send or the original correlation refusal.
fn correlate_pending_reply(
    slot: &LiveSlot,
    datagram: &ReadDatagram<'_>,
    limits: FrameLimits,
) -> Result<(SendBracket, RawHeader), Rejection> {
    let Phase::Pending(sent) = &slot.phase else {
        return Err(Rejection::NoPending);
    };
    Ok((*sent, correlate_reply(slot, datagram, limits, sent)?))
}

/// Check availability and timing bounds of the first selected capture.
fn usable_response_timing(
    slot: &LiveSlot,
    datagram: &ReadDatagram<'_>,
    sent: &SendBracket,
    deadline: Instant,
) -> Option<CorrelatedResponseTiming> {
    let read: SoftwareClock = datagram.read.software();
    if slot.first_correlated_response_timing.is_some()
        || read.mono > read.mono_after
        || read.mono_after >= deadline
        || slot
            .terminal_at
            .is_some_and(|terminal: Instant| read.mono_after > terminal)
        || ConfirmedSendTiming::from_bracket(sent, slot.registered_at, read.mono).is_none()
    {
        return None;
    }
    Some(CorrelatedResponseTiming {
        capture: [read.mono, read.mono_after],
        cutoff: deadline,
    })
}

/// Preserve a selected read that preceded the first terminal transition.
/// The caller already charged the selection and still handles it as retired.
fn observe_retired_reply(
    slot: &mut LiveSlot,
    datagram: &ReadDatagram<'_>,
    limits: FrameLimits,
    deadline: Instant,
) {
    let Phase::Done(_, Some(sent)) = &slot.phase else {
        return;
    };
    if let Some(timing) = usable_response_timing(slot, datagram, sent, deadline)
        && correlate_reply(slot, datagram, limits, sent).is_ok()
    {
        slot.first_correlated_response_timing = Some(timing);
    }
}

/// Stage a correlated selected reply and preserve its first usable capture.
///
/// The original selection has already been charged. This observation does
/// not change terminal state or grant permission to commit the reply.
///
/// # Errors
/// Preserve the original correlation, ordinary header or policy refusal.
fn stage_observed_reply(
    slot: &mut LiveSlot,
    datagram: &ReadDatagram<'_>,
    limits: FrameLimits,
    deadline: Instant,
) -> Result<StagedReply, Rejection> {
    let (sent, header): (SendBracket, RawHeader) = correlate_pending_reply(slot, datagram, limits)?;
    if let Some(timing) = usable_response_timing(slot, datagram, &sent, deadline) {
        slot.first_correlated_response_timing = Some(timing);
    }
    stage_correlated_reply(slot, datagram, sent, header)
}

/// Check presence of both peer stamps before ordinary time use.
/// The wire's all-zero sentinel conveys no time, even at an era rollover.
const fn ordinary_peer_timestamps_present(header: RawHeader) -> bool {
    header.receive_timestamp().bits() != 0 && header.transmit_timestamp().bits() != 0
}

/// Stage a correlated reply without mutating its owner or publishing effects.
///
/// # Errors
/// Preserve an ordinary header refusal or the original bound policy refusal.
fn stage_correlated_reply(
    slot: &LiveSlot,
    datagram: &ReadDatagram<'_>,
    sent: SendBracket,
    header: RawHeader,
) -> Result<StagedReply, Rejection> {
    let read_clock: SoftwareClock = datagram.read.software();
    let stratum = header.stratum();
    if stratum != 0 {
        if header.leap_indicator() == 3 || stratum > 15 {
            return Err(Rejection::Quality);
        }
        if !ordinary_peer_timestamps_present(header) {
            return Err(Rejection::Timestamp);
        }
    }
    let policy = slot
        .policy
        .stage(&slot.identity, &header)
        .map_err(|error| {
            if error == SourcePolicyError::UnhandledControl {
                Rejection::UnhandledControl
            } else {
                Rejection::SourcePolicy(error)
            }
        })?;
    Ok(StagedReply {
        policy,
        identity: Arc::clone(&slot.identity),
        run_context: Arc::clone(&slot.run_context),
        peer: datagram.source,
        local: slot.local,
        header,
        measurement: measurement::measure_for_source(
            slot.profile,
            slot.policy.source_configuration(),
            sent.before.software(),
            sent.after.software(),
            read_clock,
            read_clock.mono_after,
            header,
        ),
        profile: slot.profile,
        sent,
        read: datagram.read,
        processing_floor: read_clock.mono_after,
        stratum,
        code: header.reference_id(),
        receive_bits: header.receive_timestamp().bits(),
        transmit_bits: header.transmit_timestamp().bits(),
    })
}

/// Stage already captured input for direct publication controls.
///
/// # Errors
/// Preserve the same correlation, ordinary header or policy refusal.
#[cfg(test)]
fn stage_reply(
    slot: &LiveSlot,
    bytes: &[u8],
    source: SocketAddr,
    read: ApplicationClockCapture,
    limits: FrameLimits,
) -> Result<StagedReply, Rejection> {
    let datagram: ReadDatagram<'_> = ReadDatagram {
        bytes,
        source,
        read,
    };
    let (sent, header): (SendBracket, RawHeader) =
        correlate_pending_reply(slot, &datagram, limits)?;
    stage_correlated_reply(slot, &datagram, sent, header)
}

/// Retire only genuine policy invalidation; next-send floors do not reject replies.
fn refresh_source_policy(slot: &mut LiveSlot) {
    if !slot.done()
        && let Err(error) = slot.policy.refresh(&slot.identity)
    {
        slot.finish(TerminalOutcome::SourcePolicy(error));
    }
}

/// Admit current control and exclusive deadline retirement at one owner checkpoint.
/// Completed slots remain historical; no guard reopens or overwrites them.
fn refresh_owner(
    slots: &mut [LiveSlot; 2],
    control: &mut watch::Receiver<Control>,
    deadline: Instant,
) {
    retire_for_control(slots, latest(control));
    if Instant::now() >= deadline {
        for slot in slots.iter_mut() {
            slot.expire();
        }
    }
    for slot in slots {
        refresh_source_policy(slot);
    }
}

/// Select one event from the same two slots and original bounded receive buffers.
/// Both receive futures are pinned and dropped before this helper returns. Control
/// and deadline stay first; the caller alternates slot priority after every wake.
async fn next_wake(
    slots: &mut [LiveSlot; 2],
    buffers: &mut [[u8; RECEIVE_BYTES]; 2],
    control: &mut watch::Receiver<Control>,
    control_open: bool,
    mut timer: Pin<&mut Sleep>,
    reverse: bool,
) -> Wake {
    let [a, b] = slots;
    let [ba, bb] = buffers;
    let (ra, rb, wa, wb) = (a.can_receive(), b.can_receive(), a.can_send(), b.can_send());
    let receive_a = a.socket.recv_from(ba);
    let receive_b = b.socket.recv_from(bb);
    let policy_a = a.policy.wake();
    let policy_b = b.policy.wake();
    tokio::pin!(receive_a, receive_b);
    tokio::pin!(policy_a, policy_b);
    if reverse {
        tokio::select! { biased;
            changed = control.changed(), if control_open => Wake::Control(changed.is_ok()),
            () = &mut timer => Wake::Deadline,
            () = &mut policy_b => Wake::SourcePolicy,
            () = &mut policy_a => Wake::SourcePolicy,
            result = &mut receive_b, if rb => selected_read(1, result),
            result = &mut receive_a, if ra => selected_read(0, result),
            result = b.socket.writable(), if wb => Wake::Writable { slot: 1, result },
            result = a.socket.writable(), if wa => Wake::Writable { slot: 0, result },
        }
    } else {
        tokio::select! { biased;
            changed = control.changed(), if control_open => Wake::Control(changed.is_ok()),
            () = &mut timer => Wake::Deadline,
            () = &mut policy_a => Wake::SourcePolicy,
            () = &mut policy_b => Wake::SourcePolicy,
            result = &mut receive_a, if ra => selected_read(0, result),
            result = &mut receive_b, if rb => selected_read(1, result),
            result = a.socket.writable(), if wa => Wake::Writable { slot: 0, result },
            result = b.socket.writable(), if wb => Wake::Writable { slot: 1, result },
        }
    }
}

/// One successful native read, borrowed from its original bounded owner buffer.
/// This private view retains actual source/read observations without copying bytes.
struct ReadDatagram<'a> {
    /// Entire returned byte slice; an oversized datagram may provide only a prefix.
    bytes: &'a [u8],
    /// Actual source address returned by that same native receive.
    source: SocketAddr,
    /// Adjacent clock readings captured when that receive returned ready.
    read: ApplicationClockCapture,
}

/// Whether the final reply guard finished or still owes a private serial retry.
#[must_use = "retain the original candidate on contention or account for its rejection"]
enum ReplyCommit {
    /// The current attempt committed or was refused and has no retry custody.
    Finished,
    /// Policy was busy after this processing check under control custody.
    Contended(Instant),
}

impl ReplyCommit {
    /// Transfer the latest check with the charged proposal only on contention.
    /// Completed or rejected proposals cannot return to the serial wait.
    fn retain(self, mut candidate: StagedReply) -> Option<StagedReply> {
        match self {
            Self::Finished => None,
            Self::Contended(observed) => {
                candidate.processing_floor = observed;
                Some(candidate)
            }
        }
    }
}

/// Publish immediately on paths without a serial reply owner. A busy managed
/// guard counts as rejected if its caller cannot retain the selected proposal.
fn commit_reply(
    slot: &mut LiveSlot,
    candidate: &StagedReply,
    processing: Instant,
    deadline: Instant,
) {
    if matches!(
        try_commit_reply(
            slot,
            candidate,
            processing,
            deadline,
            source_policy::observations::InstantRead::hardware(),
        ),
        ReplyCommit::Contended(_)
    ) {
        slot.rejected += 1;
    }
}

/// Commit checked packet facts only after the caller's fresh owner guards.
/// The control read must follow the first processing check and every contended
/// attempt on this reply. Managed publication takes another read under policy.
/// Either original receive reading or fresh processing can reach the cutoff.
/// Reject late input once before policy admission. Earlier processing leaves it pending.
fn try_commit_reply(
    slot: &mut LiveSlot,
    candidate: &StagedReply,
    processing: Instant,
    deadline: Instant,
    policy_read: source_policy::observations::InstantRead,
) -> ReplyCommit {
    if !Arc::ptr_eq(&slot.identity, &candidate.identity)
        || !Arc::ptr_eq(&slot.run_context, &candidate.run_context)
        || slot.peer != candidate.peer
        || slot.local != candidate.local
        || slot.profile != candidate.profile
        || !matches!(slot.phase, Phase::Pending(_))
    {
        return ReplyCommit::Finished;
    }
    let read: SoftwareClock = candidate.read.software();
    if processing >= deadline || read.reaches_cutoff(deadline) {
        slot.rejected += 1;
        slot.expire();
        return ReplyCommit::Finished;
    }
    // Windows can clamp a tiny negative checked duration to zero. Ordering must
    // reject that raw predecessor before accepting any computed age.
    let received_at: Instant = read.mono_after;
    if candidate.processing_floor < received_at || processing < candidate.processing_floor {
        slot.rejected += 1;
        return ReplyCommit::Finished;
    }
    let Some(age): Option<Duration> = processing.checked_duration_since(received_at) else {
        slot.rejected += 1;
        return ReplyCommit::Finished;
    };
    match source_policy::try_commit_managed_reply(
        slot,
        candidate,
        processing,
        deadline,
        policy_read,
    ) {
        source_policy::ManagedReplyCommit::Contended => return ReplyCommit::Contended(processing),
        source_policy::ManagedReplyCommit::Handled => return ReplyCommit::Finished,
        source_policy::ManagedReplyCommit::UnmanagedLab => {
            finish_valid_reply_with_age(slot, candidate, processing, age);
        }
    }
    ReplyCommit::Finished
}

/// Commit an already checked ordinary/control result while managed policy custody
/// remains with the concrete caller. This helper supplies no fresh permission.
fn finish_valid_reply(slot: &mut LiveSlot, candidate: &StagedReply, processing: Instant) {
    let received_at: Instant = candidate.read.software().mono_after;
    if processing < received_at {
        slot.rejected += 1;
        return;
    }
    if let Some(age) = processing.checked_duration_since(received_at) {
        finish_valid_reply_with_age(slot, candidate, processing, age);
    }
}

/// Move the accepted historical facts once without reopening policy or control.
fn finish_valid_reply_with_age(
    slot: &mut LiveSlot,
    candidate: &StagedReply,
    processing: Instant,
    age: Duration,
) {
    if candidate.stratum == 0 {
        slot.finish(TerminalOutcome::Control {
            code: candidate.code,
        });
    } else {
        slot.finish(TerminalOutcome::Header {
            stratum: candidate.stratum,
            facts: Box::new(TransportFacts {
                source_context: slot.policy.source_context(),
                send_before: candidate.sent.before.software(),
                send_after: candidate.sent.after.software(),
                read_return: candidate.read.software(),
                #[cfg(windows)]
                native_clock: [
                    candidate.sent.before.native(),
                    candidate.sent.after.native(),
                    candidate.read.native(),
                ],
                processing,
                peer_receive_bits: candidate.receive_bits,
                peer_transmit_bits: candidate.transmit_bits,
                header: candidate.header,
                peer: candidate.peer,
                local: candidate.local,
                identity: Arc::clone(&candidate.identity),
                run_context: Arc::clone(&candidate.run_context),
                measurement: candidate
                    .measurement
                    .map(|value| value.with_acquisition_age(age)),
                profile: candidate.profile,
            }),
        });
    }
}

/// Stage one selected receive slice for its fixed zero-or-one slot index.
/// Rejections retain their bounded actual cause. Fresh control and processing-time
/// guards immediately precede commit, with no await or caller-supplied timestamp.
fn process_reply(
    slots: &mut [LiveSlot; 2],
    control: &mut watch::Receiver<Control>,
    index: usize,
    datagram: &ReadDatagram<'_>,
    limits: FrameLimits,
    deadline: Instant,
) {
    process_reply_observing(
        slots,
        control,
        index,
        datagram,
        limits,
        deadline,
        (
            source_policy::observations::InstantRead::hardware(),
            || {},
            || {},
        ),
    );
}

/// Run the original reply kernel with bounded invocation-local observations.
/// Callbacks run outside watch/policy custody immediately before the final
/// control guard and after its release. Production supplies no-ops; observers
/// grant no permission, terminal outcome or completion acknowledgement.
fn process_reply_observing(
    slots: &mut [LiveSlot; 2],
    control: &mut watch::Receiver<Control>,
    index: usize,
    datagram: &ReadDatagram<'_>,
    limits: FrameLimits,
    deadline: Instant,
    (first_read, before_final_guard, after_final_guard): (
        source_policy::observations::InstantRead,
        impl FnOnce(),
        impl FnOnce(),
    ),
) {
    let staged: Result<StagedReply, Rejection> =
        stage_observed_reply(&mut slots[index], datagram, limits, deadline);
    if let Err(reason) = &staged {
        slots[index].last_rejection = Some(*reason);
        slots[index].rejected += 1;
    }
    // No await separates this fresh owner guard and the result commit.
    retire_for_control(slots, latest(control));
    let processing: Instant = first_read.read();
    if processing >= deadline {
        if staged.is_ok() {
            slots[index].rejected += 1;
        }
        slots[index].expire();
        return;
    }
    if slots[index].done() {
        if staged.is_ok() {
            slots[index].rejected += 1;
        }
        return;
    }
    if let Ok(candidate) = staged {
        let candidate: StagedReply = candidate.begin_processing(processing);
        before_final_guard();
        {
            let state = control.borrow();
            if state.stop {
                slots[index].rejected += 1;
                slots[index].finish(TerminalOutcome::Stopped);
            } else if state.epoch != 0 {
                slots[index].rejected += 1;
                slots[index].finish(TerminalOutcome::Stale);
            } else {
                commit_reply(&mut slots[index], &candidate, Instant::now(), deadline);
            }
        }
        after_final_guard();
    }
}

/// Handle one wake after the caller's fresh post-selection owner checkpoint.
/// Read indices come only from the two private selection branches. Selected
/// datagrams are charged even after retirement; no terminal result is overwritten.
fn handle_wake(
    slots: &mut [LiveSlot; 2],
    control: &mut watch::Receiver<Control>,
    control_open: &mut bool,
    wake: Wake,
    buffers: &[[u8; RECEIVE_BYTES]; 2],
    limits: FrameLimits,
    deadline: Instant,
) {
    match wake {
        Wake::SourcePolicy => {}
        Wake::Control(open) => *control_open = open,
        Wake::Deadline => {
            for slot in slots {
                slot.expire();
            }
        }
        Wake::Writable {
            slot: index,
            result,
        } => {
            let slot = &mut slots[index];
            if slot.done() {
                return;
            }
            if let Err(error) = result {
                slot.finish(TerminalOutcome::Io(IoOutcome::Native(IoCause::capture(
                    &error,
                ))));
            } else {
                attempt_send(slot, deadline, control);
            }
        }
        Wake::Read {
            slot: index,
            result,
            read,
        } => {
            let actual_datagram = charge_selected_datagram(&mut slots[index], &result);
            if slots[index].done() {
                if let NativeReadOutcome::Datagram { length, source } = result
                    && let Some(bytes) = buffers[index].get(..length)
                {
                    let datagram: ReadDatagram<'_> = ReadDatagram {
                        bytes,
                        source,
                        read,
                    };
                    observe_retired_reply(&mut slots[index], &datagram, limits, deadline);
                }
                if actual_datagram {
                    slots[index].rejected += 1;
                }
                return;
            }
            match result {
                NativeReadOutcome::Datagram { length, source } => process_reply(
                    slots,
                    control,
                    index,
                    &ReadDatagram {
                        bytes: &buffers[index][..length],
                        source,
                        read,
                    },
                    limits,
                    deadline,
                ),
                NativeReadOutcome::ConsumedOversize => {
                    slots[index].last_rejection = Some(Rejection::Length);
                    slots[index].rejected += 1;
                }
                NativeReadOutcome::Io(cause) => {
                    slots[index].finish(TerminalOutcome::Io(IoOutcome::Native(cause)));
                }
            }
            // At the read cap, preserve pending ownership until retirement.
        }
    }
}

impl PreparedPilot {
    /// Return the two actual prepared local endpoint tuples, not caller assertions.
    #[must_use]
    pub fn local_endpoints(&self) -> [SocketAddr; 2] {
        [self.slots[0].local, self.slots[1].local]
    }

    /// Sole serialized owner. No UDP tasks, packet queues, socket clones or re-arm API.
    /// Only the private `execute` runtime polls this owner with I/O/time enabled.
    /// A closed control sender disables `changed()` polling; it neither stops nor spins.
    /// Drive the two private sockets under the one configured runtime.
    ///
    /// # Errors
    /// Return fixed setup/state failures; all terminal outcomes preserve the one-query contract.
    async fn run_inner(mut self, started: Instant) -> Result<RetiredPilot, PilotError> {
        let header_limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
        let run_context = Arc::new(RunClockContext { origin: started });
        let [a, b] = self.slots;
        let mut slots = [
            LiveSlot::from_prepared(a, Arc::clone(&run_context))?,
            LiveSlot::from_prepared(b, run_context)?,
        ];
        let mut buffers = [[0_u8; RECEIVE_BYTES]; 2];
        let deadline = started
            .checked_add(self.timeout)
            .ok_or(PilotError::DeadlineOverflow)?;
        let timer = sleep_until(TokioInstant::from_std(deadline));
        tokio::pin!(timer);
        let mut control_open = true;
        let mut reverse = false;
        loop {
            refresh_owner(&mut slots, &mut self.control, deadline);
            if slots.iter().all(LiveSlot::done) {
                break;
            }
            let wake = next_wake(
                &mut slots,
                &mut buffers,
                &mut self.control,
                control_open,
                timer.as_mut(),
                reverse,
            )
            .await;
            reverse.toggle();
            // Owner observation linearizes controls before any ready I/O is used.
            refresh_owner(&mut slots, &mut self.control, deadline);
            handle_wake(
                &mut slots,
                &mut self.control,
                &mut control_open,
                wake,
                &buffers,
                header_limits,
                deadline,
            );
        }
        let [a, b] = slots;
        let reports = [a.into_report(0)?, b.into_report(1)?];
        let sockets_drop_returned = Instant::now();
        Ok(RetiredPilot {
            started,
            deadline,
            slots: reports,
            sockets_drop_returned,
        })
    }
}

/// Checked optional timer requests; construction accepts zero through `MAX_TIMEOUT`.
/// Timers belong to this whole pilot, not to individual queries.
pub struct ControlSchedule {
    /// Optional stop request time relative to `execute()`'s active-operation start.
    stop_after: Option<Duration>,
    /// Optional aggregate generation invalidation at the same time basis.
    invalidate_after: Option<Duration>,
}
impl ControlSchedule {
    /// Check both optional durations; zero is admitted before any query can send.
    ///
    /// # Errors
    /// Reject either duration above the declared laboratory maximum.
    ///
    /// # Examples
    /// A schedule is only a checked request; construction starts no timer or runtime.
    /// An immediate control request is legal, unlike a zero query timeout.
    ///
    /// ```
    /// use std::time::Duration;
    /// use nevrotick_engine::{ControlSchedule, PilotError};
    ///
    /// assert!(ControlSchedule::new(None, None).is_ok());
    /// assert!(ControlSchedule::new(Some(Duration::ZERO), None).is_ok());
    /// assert!(matches!(
    ///     ControlSchedule::new(None, Some(Duration::from_secs(30) + Duration::from_nanos(1))),
    ///     Err(PilotError::InvalidTimeout)
    /// ));
    /// ```
    pub fn new(
        stop_after: Option<Duration>,
        invalidate_after: Option<Duration>,
    ) -> Result<Self, PilotError> {
        if [stop_after, invalidate_after]
            .into_iter()
            .flatten()
            .any(|value| value > MAX_TIMEOUT)
        {
            return Err(PilotError::InvalidTimeout);
        }
        Ok(Self {
            stop_after,
            invalidate_after,
        })
    }
}

/// Safe preservation of a primary or cleanup cause, without arbitrary formatting.
#[derive(Clone, Copy, Debug)]
pub struct FailureSummary {
    /// Fixed safe code originally produced by `PilotError::as_str()`.
    code: &'static str,
    /// Optional bounded native operation cause.
    native: Option<IoCause>,
}
impl FailureSummary {
    /// Capture one closed pilot error and its bounded native cause without formatting.
    fn capture(error: PilotError) -> Self {
        let native = match error {
            PilotError::Bind(value)
            | PilotError::Nonblocking(value)
            | PilotError::LocalAddress(value)
            | PilotError::Registration(value)
            | PilotError::RuntimeBuild(value) => Some(value),
            _ => None,
        };
        Self {
            code: error.as_str(),
            native,
        }
    }
    /// Return the preserved fixed safe code.
    #[must_use]
    pub fn code(self) -> &'static str {
        self.code
    }
    /// Return the preserved bounded native cause, if any.
    #[must_use]
    pub fn native_cause(self) -> Option<IoCause> {
        self.native
    }
}

/// The only two possible owned timer actions.
#[derive(Clone, Copy)]
enum TimerAction {
    /// Latch a stop request in this pilot's own watch value.
    Stop,
    /// Advance this pilot's own aggregate generation once.
    Invalidate,
}

/// An owned cancellable sleep task; it submits no native blocking work.
type TimerJob = tokio::task::JoinHandle<Result<(), PilotError>>;

/// Apply an already-due request synchronously, or create exactly one sleep job.
///
/// # Errors
/// Propagate checked generation exhaustion before the actor can publish data.
fn start_timer(
    when: Option<Instant>,
    handle: ControlHandle,
    action: TimerAction,
) -> Result<Option<TimerJob>, PilotError> {
    let Some(when) = when else {
        return Ok(None);
    };
    if when <= Instant::now() {
        match action {
            TimerAction::Stop => handle.stop(),
            TimerAction::Invalidate => handle.invalidate()?,
        }
        return Ok(None);
    }
    Ok(Some(tokio::spawn(async move {
        sleep_until(TokioInstant::from_std(when)).await;
        match action {
            TimerAction::Stop => {
                handle.stop();
                Ok(())
            }
            TimerAction::Invalidate => handle.invalidate(),
        }
    })))
}

/// Abort and reap one owned task even if the pilot already failed.
///
/// # Errors
/// Retain task-returned errors and collapse a panic to a fixed non-payload code.
async fn finish_timer(job: Option<TimerJob>) -> Result<(), PilotError> {
    let Some(job) = job else {
        return Ok(());
    };
    job.abort();
    match job.await {
        Ok(result) => result,
        Err(error) if error.is_cancelled() => Ok(()),
        Err(_) => Err(PilotError::ControlTask),
    }
}

/// Construct timer deadlines before spawning either job, then always reap both.
///
/// # Errors
/// Preserve primary and both cleanup errors without reporting a failed run green.
async fn run_owned(
    pilot: PreparedPilot,
    schedule: ControlSchedule,
    started: Instant,
) -> Result<RetiredPilot, PilotError> {
    let stop_when = schedule
        .stop_after
        .map(|value| {
            started
                .checked_add(value)
                .ok_or(PilotError::DeadlineOverflow)
        })
        .transpose()?;
    let invalidate_when = schedule
        .invalidate_after
        .map(|value| {
            started
                .checked_add(value)
                .ok_or(PilotError::DeadlineOverflow)
        })
        .transpose()?;
    let handle = pilot.control_handle.clone();
    let stop_job = start_timer(stop_when, handle.clone(), TimerAction::Stop)?;
    let invalidate = start_timer(invalidate_when, handle, TimerAction::Invalidate);
    // If the second timer setup fails, still abort/reap the first before return.
    let (primary, stop_cleanup, invalidate_cleanup) = match invalidate {
        Ok(invalidate_job) => {
            let primary = pilot.run_inner(started).await;
            let stop_cleanup = finish_timer(stop_job).await;
            let invalidate_cleanup = finish_timer(invalidate_job).await;
            (primary, stop_cleanup, invalidate_cleanup)
        }
        Err(error) => (Err(error), finish_timer(stop_job).await, Ok(())),
    };
    finish_run(primary, stop_cleanup, invalidate_cleanup)
}

/// Aggregate results only after both owned timer cleanups have actually returned.
/// This pure owner preserves each completed error independently; it reaps no job
/// and cannot manufacture cleanup acknowledgement from a pending task.
///
/// # Errors
/// Return the primary error or all present fixed summaries when cleanup failed.
fn finish_run(
    primary: Result<RetiredPilot, PilotError>,
    stop_cleanup: Result<(), PilotError>,
    invalidate_cleanup: Result<(), PilotError>,
) -> Result<RetiredPilot, PilotError> {
    if stop_cleanup.is_err() || invalidate_cleanup.is_err() {
        return Err(PilotError::ControlCleanup {
            primary: primary.err().map(FailureSummary::capture),
            stop: stop_cleanup.err().map(FailureSummary::capture),
            invalidate: invalidate_cleanup.err().map(FailureSummary::capture),
        });
    }
    primary
}

/// Execute one prepared whole pilot in one privately owned current-thread runtime.
///
/// This function rejects an entered Tokio context BEFORE constructing a runtime.
/// It enables I/O/time, caps the blocking pool at two (no blocking jobs are used),
/// owns at most two sleep jobs, reaps them on success/error, and drops its runtime
/// before returning. No public context-sensitive Runtime value can escape.
/// `prepare()` entropy and OS bind work remain outside this active elapsed window.
///
/// # Errors
/// Reject contradictory elapsed timing with [`PilotError::InternalState`].
/// Return the closed context/build/pilot/cleanup cause; never retry a query or
/// replace a runtime while native work remains. Native socket/AFD release still
/// needs separate observation; Rust Drop is not promoted into that claim.
pub fn execute(pilot: PreparedPilot, schedule: ControlSchedule) -> Result<PilotReport, PilotError> {
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(PilotError::EnteredRuntime);
    }
    let started = Instant::now();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()
        .map_err(|error| PilotError::RuntimeBuild(IoCause::capture(&error)))?;
    let result = runtime.block_on(run_owned(pilot, schedule, started));
    drop(runtime);
    result?.complete_at(Instant::now())
}

/// Focused private-owner checks, kept outside production coverage file totals.
#[cfg(test)]
#[path = "../tests/private/processing_guards.rs"]
mod processing_guard_tests;
