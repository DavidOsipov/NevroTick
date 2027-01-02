// SPDX-License-Identifier: GPL-2.0-only
//! x64 Windows facade for one fixed refusal or loopback operation.
//! The supervisor owns admission, lifetime and output. Link the normal Engine
//! and Tokio graph. EOF witnesses require a joined peer. Protected requests
//! install private loopback endpoints and fixed TLS identities. One scheduled
//! triplet can continue on a saved edit or the original grid after approval.
//! No native mapping, eligible measurement, fresh sync or clock effect.

// Match the standalone launcher and CPU diagnostic's deny policy.
#![deny(
    warnings,
    unsafe_code,
    unsafe_op_in_unsafe_fn,
    unused_unsafe,
    unused_must_use,
    let_underscore_drop,
    unused_macro_rules,
    unused_lifetimes,
    unfulfilled_lint_expectations,
    unknown_lints,
    renamed_and_removed_lints,
    improper_ctypes,
    improper_ctypes_definitions,
    unexpected_cfgs,
    missing_docs,
    unreachable_pub,
    unused_qualifications,
    clippy::all,
    clippy::pedantic,
    clippy::missing_docs_in_private_items,
    clippy::undocumented_unsafe_blocks,
    clippy::allow_attributes_without_reason,
    clippy::allow_attributes,
    clippy::multiple_unsafe_ops_per_block,
    clippy::unused_result_ok,
    clippy::string_slice,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::dbg_macro,
    clippy::let_underscore_must_use,
    clippy::as_conversions,
    clippy::mem_forget,
    clippy::exit,
    rustdoc::all,
    rustdoc::broken_intra_doc_links,
    rustdoc::private_intra_doc_links
)]

#[cfg(not(all(windows, target_arch = "x86_64")))]
compile_error!("This production-facade consumer is exclusively for x64 Windows.");

use std::{
    env,
    ffi::OsString,
    io::{self, Read, Write},
    net::{Ipv4Addr, Shutdown, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket},
    num::{NonZeroU16, NonZeroU64},
    process::ExitCode,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use CadencePlan::{Change, Period, Request};
use CatalogueRequest::{Collect, Quorum, Refresh, RefreshNow};
use ManagedProtectedReceipt as Receipt;
use SetupFailure::{
    ManagedCadence, ManagedCatalogue, ManagedDeadline, ManagedOutcome, ManagedPairOrder,
    ManagedPairOutcome, ManagedPolicy, ManagedStale, ManagedSuccessorHistory,
    ManagedSuccessorPeers, ManagedSuccessorTiming, PeerStart, PeerWitness,
};
use nevrotick_engine::cadence::{
    CadenceChange, CadenceClaimIdentity, CadenceEvidence, CadencePolicyIssuer as Issuer,
    CadenceRefusal, CadenceRoundOutcome as Round, CadenceRoundReceipt as ClaimReceipt,
    CadenceStatus, CadenceTiming, CadenceTrigger, CadenceUpdate, ControlledCadence as Driver,
    ControlledCadenceClock as CadenceClock, FixtureCombinationParameters,
    FixtureConditionedCombinationParameters, FixturePrincipalParameters, FixtureRootDistanceLimit,
};
use nevrotick_engine::{
    CertificateTimeProvenance, ConfiguredQuorum, ControlSchedule, DeclaredOperator,
    ExperimentalReferenceNs, KePreviewTarget, ManagedPowerObservation,
    ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport as Catalogue,
    ManagedProtectedPairReport, ManagedProtectedPlan, ManagedProtectedReceipt,
    ManagedProtectedReport, ManagedProtectedRestriction, ManagedProtectedSeriesReport as Series,
    ManagedProtectedTerminal, MonotonicDurationNs, MonotonicNs, ProtectedAgreementKind,
    ProtectedHistoryError, ProtectedNativeCaptureSpan, ProtectedNativeClockObservation,
    ProtectedNativeJobCaptureRefusal, ProtectedNativePairRefusal, ProtectedReceiptAdmission,
    SoftwareClock, SourceAddressSet, SourceConfigurationSnapshot as Configuration, SourceHandle,
    SourcePolicyAuthority as Authority, SourcePolicyError, SourcePolicyLimits,
    SourcePolicySnapshot, SourceProtectedProbeFailure as ProbeFailure, SourceScale,
};

/// Engine CLI program name.
const PROGRAM: &str = "engine-facade-consumer";

/// TLS payload limit.
const PEER_BYTES: usize = 4096;
/// One peer deadline through EOF.
const PEER_WINDOW: Duration = Duration::from_secs(8);
/// Bound idle polls by the peer deadline.
const PEER_POLL: Duration = Duration::from_millis(2);

/// Harness TCP endpoint for KE.
const SUCCESSOR_KE_PEER: &str = "NV_NTS_SUCCESSOR_KE_PEER";
/// Harness UDP endpoint for NTS.
const SUCCESSOR_UDP_PEER: &str = "NV_NTS_SUCCESSOR_UDP_PEER";
/// Second KE listener.
const PAIR_SECOND_KE_PEER: &str = "NV_NTS_PAIR_SECOND_KE_PEER";
/// Second UDP endpoint.
const PAIR_SECOND_UDP_PEER: &str = "NV_NTS_PAIR_SECOND_UDP_PEER";
/// All jobs must finish before the peers retire.
const PAIR_WINDOW: Duration = Duration::from_secs(45);
/// Offset of the next expected tick on an unchanged grid.
const GRID: Duration = Duration::from_secs(5);
/// Certificate identity of the controlled peer.
const SUCCESSOR_TLS_IDENTITY: &str = "ke-a7e40ec4eade477dbaba6ca9e9f975a4.invalid";
/// Loopback host and port delimiter.
const SUCCESSOR_PEER_PREFIX: &str = "127.0.0.1:";
/// Prefix plus five decimal digits.
const SUCCESSOR_PEER_BYTES: usize = SUCCESSOR_PEER_PREFIX.len() + 5;

/// Setup exits distinct from Engine refusals.
enum SetupFailure {
    /// Invalid mode before dispatch.
    Arguments,
    /// Runtime creation failed.
    Runtime,
    /// Listener or peer start failed.
    PeerStart,
    /// Peer protocol failed after start.
    Peer(PeerFailure),
    /// Abnormal peer join.
    PeerPanic,
    /// Peer evidence could not be written.
    PeerWitness,
    /// Installation or policy refusal.
    ManagedPolicy,
    /// A stale revision reached the invocation.
    ManagedStale,
    /// The expired cutoff failed to refuse.
    ManagedDeadline,
    /// Wrong outcome or cleanup.
    ManagedOutcome,
    /// Unexpected UDP traffic during refusal.
    ManagedDatagram,
    /// Invalid private peer address.
    ManagedSuccessorPeers,
    /// Wrong revision or receipt chronology.
    ManagedSuccessorHistory,
    /// Incomplete two-leg timing.
    ManagedSuccessorTiming,
    /// Original FILETIME refusal.
    ManagedSuccessorFiletime(timing_rows::FiletimeRefusal),
    /// Missing ordinary jobs or wrong work.
    ManagedPairOutcome,
    /// Inconsistent receipt or capture order.
    ManagedPairOrder,
    /// The shared observer failed to close.
    ManagedPairClose,
    /// Incomplete, mapped or repeated job.
    ManagedCatalogue,
    /// Interrupted pass with independent cleanup facts.
    ManagedCatalogueInterrupted {
        /// Stop failed after collection refusal.
        stop_failed: bool,
        /// Observer close failed.
        close_failed: bool,
    },
    /// Unconfirmed retirement.
    ManagedCatalogueClose,
    /// Missing claim or mismatched triplet.
    ManagedCadence,
    /// Cadence interruption with cleanup facts.
    ManagedCadenceInterrupted {
        /// Stop failed after collection refusal.
        stop_failed: bool,
        /// Observer close failed.
        close_failed: bool,
    },
}

/// Redacted loopback peer failures.
enum PeerFailure {
    /// No expected stream.
    Accept,
    /// Incomplete TLS client hello.
    ClientHello,
    /// Could not signal EOF.
    HalfClose,
    /// No bounded client close.
    Drain,
}

impl SetupFailure {
    /// Merge both jobs' cleanup facts before checking for a second series.
    /// # Errors
    /// Preserve a failed Stop and any shared close failure independently.
    fn cadence_completion(stop: Option<bool>, close_failed: bool) -> Result<(), Self> {
        if stop.is_some() || close_failed {
            return Err(Self::ManagedCadenceInterrupted {
                stop_failed: stop.unwrap_or(false),
                close_failed,
            });
        }
        Ok(())
    }

    /// Classify one or two passes with independent Stop and shared close facts.
    /// # Errors
    /// Reject interruption before close failure, then incomplete pairs.
    fn catalogue_completion<const PASSES: usize>(
        lengths: [Option<usize>; PASSES],
        interrupted: [Option<bool>; PASSES],
        close_failed: bool,
    ) -> Result<(), Self> {
        if interrupted.iter().any(Option::is_some) {
            return Err(Self::ManagedCatalogueInterrupted {
                stop_failed: interrupted.contains(&Some(true)),
                close_failed,
            });
        }
        if close_failed {
            return Err(Self::ManagedCatalogueClose);
        }
        if !matches!(PASSES, 1 | 2) || lengths != [Some(2); PASSES] {
            return Err(Self::ManagedCatalogue);
        }
        Ok(())
    }

    /// Keep the original exit even if the fixed diagnostic fails.
    fn report(self) -> ExitCode {
        self.report_to(&mut io::stderr().lock())
    }

    /// Write fixed diagnostics without changing the exit.
    fn report_to(self, sink: &mut impl Write) -> ExitCode {
        let (stage, code): (&str, u8) = match self {
            Self::Arguments => ("arguments", 126),
            Self::Runtime => ("runtime", 125),
            Self::PeerStart => ("peer-start", 124),
            Self::Peer(PeerFailure::Accept) => ("peer-accept", 124),
            Self::Peer(PeerFailure::ClientHello) => ("peer-clienthello", 124),
            Self::Peer(PeerFailure::HalfClose) => ("peer-half-close", 124),
            Self::Peer(PeerFailure::Drain) => ("peer-drain", 124),
            Self::PeerPanic => ("peer-panic", 124),
            Self::PeerWitness => ("peer-witness", 124),
            Self::ManagedPolicy => ("managed-policy", 124),
            Self::ManagedStale => ("managed-stale", 124),
            Self::ManagedDeadline => ("managed-deadline", 124),
            Self::ManagedOutcome => ("managed-outcome", 124),
            Self::ManagedDatagram => ("managed-datagram", 124),
            Self::ManagedSuccessorPeers => ("managed-successor-peers", 124),
            Self::ManagedSuccessorHistory => ("managed-successor-history", 124),
            Self::ManagedSuccessorTiming | Self::ManagedSuccessorFiletime(_) => {
                ("managed-successor-timing", 124)
            }
            Self::ManagedPairOutcome => ("managed-pair-outcome", 124),
            Self::ManagedPairOrder => ("managed-pair-order", 124),
            Self::ManagedPairClose => ("managed-pair-close", 124),
            Self::ManagedCatalogue | Self::ManagedCatalogueInterrupted { .. } => {
                ("managed-catalogue", 124)
            }
            Self::ManagedCatalogueClose => ("managed-catalogue-close", 124),
            Self::ManagedCadence | Self::ManagedCadenceInterrupted { .. } => {
                ("managed-cadence", 124)
            }
        };
        let stage_result: io::Result<()> = writeln!(sink, "facade-consumer-stage={stage}");
        if stage_result.is_ok()
            && let Self::ManagedCatalogueInterrupted {
                stop_failed,
                close_failed,
            }
            | Self::ManagedCadenceInterrupted {
                stop_failed,
                close_failed,
            } = self
            && (stop_failed || close_failed)
        {
            let _cleanup_result: io::Result<()> = writeln!(
                sink,
                "facade-consumer-cleanup power_stop_failed={} observer_close_error={}",
                u8::from(stop_failed),
                u8::from(close_failed),
            );
        }
        if stage_result.is_ok()
            && let Self::ManagedSuccessorFiletime(refusal) = self
        {
            let (position, cause): (&str, &str) = refusal.labels();
            let _cause_result: io::Result<()> = writeln!(
                sink,
                "facade-consumer-timing-refusal position={position} cause={cause}"
            );
        }
        ExitCode::from(code)
    }
}

/// Closed calls to the production facade.
enum Mode {
    /// Omit required Engine arguments.
    Arguments,
    /// Call inside the current-thread runtime.
    EnteredRuntime,
    /// End TLS after one client hello.
    LoopbackEof,
    /// Check stale refusal before managed EOF.
    ManagedProtectedEof,
    /// Run the selected request limit.
    ManagedProtected(ManagedWitness),
    /// Acquire only the second position.
    ManagedMaintenance,
    /// Two jobs under one owner.
    ManagedProtectedPair,
    /// Repeat both catalogue positions.
    ManagedProtectedCataloguePair,
    /// Two triplets with a fixed comparison.
    ManagedProtectedCatalogue(CatalogueRequest),
}

/// Decision on two installed positions.
#[derive(Clone, Copy)]
enum CatalogueRequest {
    /// Collect without voting.
    Collect,
    /// Require two groups from one declared group.
    Quorum,
    /// Require missing mapping to block renewal.
    Refresh,
    /// Spend that claim before its timer.
    RefreshNow,
}

/// Initial claim and optional continuation.
#[derive(Clone, Copy)]
enum CadencePlan {
    /// Save a new interval.
    Change,
    /// Keep the current period.
    Period,
    /// Request before the first tick.
    Request,
}

/// Fixed managed requests.
#[derive(Clone, Copy)]
enum ManagedWitness {
    /// Claim once or authorize a second triplet.
    Cadence(Option<CadencePlan>),
    /// One unmapped ordinary reply.
    Single,
    /// Joined summary.
    Summary,
    /// Also export both native triplets.
    Timing,
}

impl Mode {
    /// Accept one exact raw mode without logging it.
    /// # Errors
    /// Reject missing, unknown or extra arguments before dispatch.
    fn from_arguments() -> Result<Self, SetupFailure> {
        use ManagedWitness::{Cadence, Single, Summary, Timing};
        use Mode::{ManagedProtected as Probe, ManagedProtectedCatalogue as Group};
        let mut arguments: std::iter::Skip<env::ArgsOs> = env::args_os().skip(1);
        let argument: OsString = arguments.next().ok_or(SetupFailure::Arguments)?;
        if arguments.next().is_some() {
            return Err(SetupFailure::Arguments);
        }
        let modes: [(&[u8], Self); 18] = [
            (b"arguments", Self::Arguments),
            (b"entered-runtime", Self::EnteredRuntime),
            (b"loopback-eof", Self::LoopbackEof),
            (b"managed-protected-eof", Self::ManagedProtectedEof),
            (b"managed-protected-single", Probe(Single)),
            (b"managed-protected-cadence", Probe(Cadence(None))),
            (b"managed-protected-change", Probe(Cadence(Some(Change)))),
            (b"managed-protected-period", Probe(Cadence(Some(Period)))),
            (b"managed-protected-request", Probe(Cadence(Some(Request)))),
            (b"managed-protected-maintenance", Self::ManagedMaintenance),
            (b"managed-protected-successor", Probe(Summary)),
            (b"managed-protected-successor-timing", Probe(Timing)),
            (b"managed-protected-pair", Self::ManagedProtectedPair),
            (b"managed-protected-catalogue", Group(Collect)),
            (
                b"managed-protected-catalogue-pair",
                Self::ManagedProtectedCataloguePair,
            ),
            (b"managed-protected-quorum", Group(Quorum)),
            (b"managed-protected-refresh", Group(Refresh)),
            (b"managed-protected-refresh-now", Group(RefreshNow)),
        ];
        modes
            .into_iter()
            .find_map(|(name, mode): (&[u8], Self)| {
                (argument.as_encoded_bytes() == name).then_some(mode)
            })
            .ok_or(SetupFailure::Arguments)
    }
}

/// Fill the caller's fixed buffer or report how many bytes preceded peer EOF.
/// # Errors
/// Refuse timeout, other socket failures and a count beyond the supplied buffer.
fn read_peer(stream: &mut TcpStream, buffer: &mut [u8], deadline: Instant) -> io::Result<usize> {
    let capacity: usize = buffer.len();
    let mut remaining: &mut [u8] = buffer;
    while !remaining.is_empty() {
        if Instant::now() >= deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        match stream.read(remaining) {
            Ok(0) => break,
            Ok(length) => {
                remaining = remaining
                    .split_at_mut_checked(length)
                    .ok_or(io::ErrorKind::InvalidData)?
                    .1;
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => thread::sleep(PEER_POLL),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(capacity - remaining.len())
}

/// Admit one loopback client and retire the listener before consuming its bytes.
/// # Errors
/// Refuse timeout, unexpected peer, or a socket that cannot be made nonblocking.
fn accept_peer(listener: TcpListener, deadline: Instant) -> Result<TcpStream, PeerFailure> {
    while Instant::now() < deadline {
        match listener.accept() {
            Ok((stream, SocketAddr::V4(peer))) if peer.ip().is_loopback() => {
                drop(listener);
                stream
                    .set_nonblocking(true)
                    .map_err(|_| PeerFailure::Accept)?;
                return Ok(stream);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => thread::sleep(PEER_POLL),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            _ => return Err(PeerFailure::Accept),
        }
    }
    Err(PeerFailure::Accept)
}

/// Confirm a complete first `ClientHello` record, then send EOF and observe close.
/// # Errors
/// Refuse wrong or short framing, half-close refusal, and unconfirmed peer EOF.
fn observe_peer(listener: TcpListener, deadline: Instant) -> Result<(), PeerFailure> {
    let mut stream: TcpStream = accept_peer(listener, deadline)?;
    let mut header: [u8; 5] = [0; 5];
    if read_peer(&mut stream, &mut header, deadline).map_err(|_| PeerFailure::ClientHello)?
        != header.len()
    {
        return Err(PeerFailure::ClientHello);
    }
    let [22, 3, 1..=3, high, low]: [u8; 5] = header else {
        return Err(PeerFailure::ClientHello);
    };
    let length: usize = usize::from(u16::from_be_bytes([high, low]));
    let mut storage: [u8; PEER_BYTES] = [0; PEER_BYTES];
    let payload: &mut [u8] = storage.get_mut(..length).ok_or(PeerFailure::ClientHello)?;
    if read_peer(&mut stream, payload, deadline).map_err(|_| PeerFailure::ClientHello)? != length {
        return Err(PeerFailure::ClientHello);
    }
    let [1, high, middle, low, hello @ ..] = payload else {
        return Err(PeerFailure::ClientHello);
    };
    let body_length: usize =
        (usize::from(*high) << 16) | (usize::from(*middle) << 8) | usize::from(*low);
    // Two legacy version bytes and 32 random bytes are always present.
    if body_length != hello.len() || body_length < 34 {
        return Err(PeerFailure::ClientHello);
    }
    if Instant::now() >= deadline {
        return Err(PeerFailure::HalfClose);
    }
    stream
        .shutdown(Shutdown::Write)
        .map_err(|_| PeerFailure::HalfClose)?;
    if read_peer(&mut stream, &mut storage, deadline).map_err(|_| PeerFailure::Drain)?
        == storage.len()
    {
        return Err(PeerFailure::Drain);
    }
    Ok(())
}

/// Call the normal never-send facade with the owned peer's actual bound address.
/// The peer thread joins even if the Engine exits before attempting transport.
/// # Errors
/// Distinguish fixture setup or completion refusal from the actual Engine exit.
fn loopback_eof() -> Result<ExitCode, SetupFailure> {
    let listener: TcpListener =
        TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).map_err(|_| PeerStart)?;
    listener.set_nonblocking(true).map_err(|_| PeerStart)?;
    let address: SocketAddr = listener.local_addr().map_err(|_| PeerStart)?;
    let deadline: Instant = Instant::now().checked_add(PEER_WINDOW).ok_or(PeerStart)?;
    let peer: thread::JoinHandle<Result<(), PeerFailure>> = thread::Builder::new()
        .spawn(move || observe_peer(listener, deadline))
        .map_err(|_| PeerStart)?;
    let code: ExitCode = nevrotick_engine::experimental_nts_ke_probe([
        OsString::from(PROGRAM),
        OsString::from(address.to_string()),
        OsString::from("localhost"),
    ]);
    peer.join()
        .map_err(|_| SetupFailure::PeerPanic)?
        .map_err(SetupFailure::Peer)?;
    writeln!(io::stderr().lock(), "facade-peer=clienthello-eof-joined").map_err(|_| PeerWitness)?;
    Ok(code)
}

/// Require the real managed failure without discarding independent cleanup facts.
/// # Errors
/// Refuse success, another primary cause, retained history or failed observer close.
fn managed_eof_failure(
    result: Result<ManagedProtectedReport, ProbeFailure>,
) -> Result<&'static str, SetupFailure> {
    let report: ManagedProtectedReport = result.map_err(|_| ManagedOutcome)?;
    let ManagedProtectedTerminal::Refused(failure) = report.terminal() else {
        return Err(ManagedOutcome);
    };
    if report.first().is_some()
        || report.first_nak_at().is_some()
        || report.remaining_association_work().is_some()
        || report.power_unregistration_error().is_some()
        || (
            report.attempted_sends(),
            report.fully_submitted_sends(),
            report.remaining_driver_work(),
        ) != (0, 0, 64)
        || failure.labels() != ("handshake", "unexpected-eof")
        || failure.primary_labels() != Some(("handshake", "unexpected-eof"))
        || failure.admission_cleanup_labels().is_some()
        || failure.source_policy_error().is_some()
        || failure.retained_configuration().is_some()
        || failure.power_stop_failed()
        || failure.power_unregistration_error().is_some()
    {
        return Err(ManagedOutcome);
    }
    match failure.cleanup_labels() {
        None => Ok("none"),
        Some(("response", "unexpected-eof")) => Ok("response/unexpected-eof"),
        Some(_) => Err(ManagedOutcome),
    }
}

/// Build the checked source with separate UDP and TLS endpoints.
/// # Errors
/// Reject invalid policy or endpoints before dispatch.
fn managed_definition_inputs(
    address: SocketAddr,
    udp_address: SocketAddr,
    tls_identity: &str,
    sources: usize,
    endpoints: usize,
    operator: Option<DeclaredOperator>,
) -> Result<(Authority, SourceHandle, SourceAddressSet, KePreviewTarget), SetupFailure> {
    let limits: SourcePolicyLimits = SourcePolicyLimits::new(
        sources,
        endpoints,
        Duration::from_millis(1),
        Duration::from_millis(4),
    )?;
    let authority: Authority = Authority::install(limits)?;
    let source: SourceHandle = authority.source(0)?;
    let addresses: SourceAddressSet = SourceAddressSet::new(&[udp_address])?;
    let target: KePreviewTarget = KePreviewTarget::for_catalogue(address, tls_identity, operator)
        .map_err(|_| ManagedPolicy)?;
    Ok((authority, source, addresses, target))
}

/// Install equal-value revisions through the facade.
/// # Errors
/// Require distinct identities and stale refusal of the first.
fn managed_definition(
    address: SocketAddr,
    udp_address: SocketAddr,
) -> Result<(Authority, Configuration), SetupFailure> {
    let (mut authority, source, addresses, target): (
        Authority,
        SourceHandle,
        SourceAddressSet,
        KePreviewTarget,
    ) = managed_definition_inputs(address, udp_address, "localhost", 1, 1, None)?;
    let stale: Configuration =
        authority.install_ke_preview_configuration(&source, addresses.clone(), target.clone())?;
    let current: Configuration =
        authority.replace_ke_preview_configuration(&stale, addresses, target)?;
    let stale_failure: ProbeFailure = authority
        .probe_nts_protected(&stale)
        .err()
        .ok_or(ManagedStale)?;
    if stale.same_configuration(&current)
        || stale_failure.source_policy_error() != Some(SourcePolicyError::ConfigurationChanged)
        || stale_failure.labels() != ("source-policy", "refused")
        || stale_failure.primary_labels() != Some(("source-policy", "refused"))
        || stale_failure.cleanup_labels().is_some()
        || stale_failure.admission_cleanup_labels().is_some()
        || stale_failure.power_stop_failed()
        || stale_failure.power_unregistration_error().is_some()
        || stale_failure.retained_configuration().is_some()
    {
        return Err(ManagedStale);
    }
    Ok((authority, current))
}

/// Check the real bounded public API before the following managed EOF neighbor.
/// # Errors
/// Reject a result other than the typed, pre-registration deadline refusal.
fn reject_elapsed_managed_cutoff(
    authority: &Authority,
    expected: &Configuration,
) -> Result<(), SetupFailure> {
    let cutoff: Instant = Instant::now();
    let failure: ProbeFailure = authority
        .invoke_nts_protected_before(
            expected,
            ManagedProtectedPlan::OneAuthenticatedSuccessor,
            cutoff,
        )
        .err()
        .ok_or(ManagedDeadline)?;
    if failure.labels() != ("currentness", "deadline")
        || failure.primary_labels() != Some(("currentness", "deadline"))
        || failure.cleanup_labels().is_some()
        || failure.admission_cleanup_labels().is_some()
        || failure.power_stop_failed()
        || failure.power_unregistration_error().is_some()
        || failure.retained_configuration().is_some()
    {
        return Err(ManagedDeadline);
    }
    Ok(())
}

/// Reach one current managed EOF after the stale-definition and deadline refusals.
/// The same fresh process owns one policy root, observer and worker invocation.
/// # Errors
/// Preserve source setup, peer retirement, managed EOF and UDP-observation failures.
fn managed_protected_eof() -> Result<ExitCode, SetupFailure> {
    let listener: TcpListener =
        TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).map_err(|_| PeerStart)?;
    listener.set_nonblocking(true).map_err(|_| PeerStart)?;
    let address: SocketAddr = listener.local_addr().map_err(|_| PeerStart)?;
    let udp: UdpSocket =
        UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).map_err(|_| ManagedPolicy)?;
    udp.set_nonblocking(true).map_err(|_| ManagedPolicy)?;
    let udp_address: SocketAddr = udp.local_addr().map_err(|_| ManagedPolicy)?;
    let (authority, current): (Authority, Configuration) =
        managed_definition(address, udp_address)?;
    reject_elapsed_managed_cutoff(&authority, &current)?;
    if !matches!(listener.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock) {
        return Err(ManagedStale);
    }
    let deadline: Instant = Instant::now().checked_add(PEER_WINDOW).ok_or(PeerStart)?;
    let peer: thread::JoinHandle<Result<(), PeerFailure>> = thread::Builder::new()
        .spawn(move || observe_peer(listener, deadline))
        .map_err(|_| PeerStart)?;
    let result: Result<ManagedProtectedReport, ProbeFailure> = authority
        .invoke_nts_protected_before(
            &current,
            ManagedProtectedPlan::OneAuthenticatedSuccessor,
            deadline,
        );
    peer.join()
        .map_err(|_| SetupFailure::PeerPanic)?
        .map_err(SetupFailure::Peer)?;
    let cleanup: &'static str = managed_eof_failure(result)?;
    let mut buffer: [u8; 1] = [0];
    if !matches!(udp.recv_from(&mut buffer), Err(error) if error.kind() == io::ErrorKind::WouldBlock)
    {
        return Err(SetupFailure::ManagedDatagram);
    }
    writeln!(io::stderr().lock(),
        "scope=managed-protected-native eligible=0 fresh_sync=0 stale=configuration-changed current=handshake/unexpected-eof cleanup={cleanup} admission=none retained=none power_stop_failed=0 observer_close_error=none peer_joined=1 owned_udp_received=0")
        .map_err(|_| PeerWitness)?;
    Ok(ExitCode::SUCCESS)
}

/// Read the harness IPv4 loopback endpoint before setup.
/// # Errors
/// Reject missing, oversized or noncanonical values.
fn successor_peer(variable: &'static str) -> Result<SocketAddr, SetupFailure> {
    let raw: OsString = env::var_os(variable).ok_or(ManagedSuccessorPeers)?;
    if raw.as_encoded_bytes().len() > SUCCESSOR_PEER_BYTES {
        return Err(ManagedSuccessorPeers);
    }
    let port_text: &str = raw
        .to_str()
        .and_then(|value: &str| value.strip_prefix(SUCCESSOR_PEER_PREFIX))
        .ok_or(ManagedSuccessorPeers)?;
    if port_text.starts_with('0') || !port_text.bytes().all(|byte: u8| byte.is_ascii_digit()) {
        return Err(ManagedSuccessorPeers);
    }
    let port: NonZeroU16 = port_text.parse().map_err(|_| ManagedSuccessorPeers)?;
    Ok(SocketAddr::V4(SocketAddrV4::new(
        Ipv4Addr::LOCALHOST,
        port.get(),
    )))
}

/// Check the original native observations against their corresponding software brackets.
///
/// The protected socket takes all three captures on its current-thread worker.
/// Verify local chronology and exact representation of its original Windows wall reads.
fn successor_clock_captures_match(receipt: &ManagedProtectedReceipt) -> bool {
    let [before_send, after_send, receive]: [SoftwareClock; 3] =
        receipt.application_clock_captures();
    let native: [Option<ProtectedNativeClockObservation>; 3] =
        receipt.application_native_clock_captures();
    let [
        Some(ProtectedNativeClockObservation::Recorded(before_coordinates)),
        Some(ProtectedNativeClockObservation::Recorded(after_coordinates)),
        Some(ProtectedNativeClockObservation::Recorded(receive_coordinates)),
    ] = native
    else {
        return false;
    };
    // From 1601-01-01 through 1970-01-01 the Gregorian calendar spans
    // 134,774 days. Compare elapsed time from that epoch with each whole raw value.
    let Some(filetime_epoch): Option<SystemTime> =
        UNIX_EPOCH.checked_sub(Duration::from_hours(134_774 * 24))
    else {
        return false;
    };
    if before_send.monotonic_after() > after_send.monotonic()
        || after_send.monotonic_after() > receive.monotonic()
        || receive.monotonic_after() != receipt.received_at()
        || receipt.received_at() > receipt.committed_at()
        || before_coordinates.qpc_after() > after_coordinates.qpc_before()
        || after_coordinates.qpc_after() > receive_coordinates.qpc_before()
    {
        return false;
    }
    [
        (before_send, before_coordinates),
        (after_send, after_coordinates),
        (receive, receive_coordinates),
    ]
    .into_iter()
    .all(|(capture, coordinates)| {
        let wall: SystemTime = capture.utc();
        let raw_elapsed_ns: u128 = u128::from(coordinates.filetime_100ns()) * 100;
        capture.monotonic() <= capture.monotonic_after()
            && coordinates.frequency_hz() == before_coordinates.frequency_hz()
            && coordinates.qpc_before() <= coordinates.qpc_after()
            && wall
                .duration_since(filetime_epoch)
                .is_ok_and(|elapsed: Duration| elapsed.as_nanos() == raw_elapsed_ns)
    })
}

/// Check the issued definition, native capture triplet and fixed authenticated peer wire values.
fn successor_receipt_matches(receipt: &ManagedProtectedReceipt, expected: &Configuration) -> bool {
    let peer_timestamps: [u64; 2] = receipt.peer_timestamps().map(|timestamp| timestamp.bits());
    receipt.configuration().same_configuration(expected)
        && peer_timestamps == [0x0123_4567_89ab_d000, 0x0123_4567_89ab_e000]
        && successor_clock_captures_match(receipt)
}

/// Check retained history for this invocation.
/// # Errors
/// Reject a foreign revision, missing reads, wall mismatch or reversed order.
fn check_successor_failure(
    failure: &ProbeFailure,
    expected: &Configuration,
) -> Result<(), SetupFailure> {
    if failure
        .retained_first()
        .is_some_and(|receipt: ManagedProtectedReceipt| {
            !successor_receipt_matches(&receipt, expected)
        })
        || failure
            .retained_configuration()
            .is_some_and(|configuration: &Configuration| {
                !configuration.same_configuration(expected)
            })
    {
        return Err(ManagedSuccessorHistory);
    }
    Ok(())
}

/// Inspect the policy and alias records after the joined restriction passes report checks.
/// # Errors
/// Refuse a mismatched endpoint, effect, or shared policy state.
fn check_successor_restriction(
    restriction: &ManagedProtectedRestriction,
    source: &SourceHandle,
    alias: &SourceHandle,
    remote: SocketAddr,
) -> Result<(), SetupFailure> {
    let actual: SourcePolicySnapshot = source.policy_snapshot(remote)?;
    let shared: SourcePolicySnapshot = alias.policy_snapshot(remote)?;
    let (refused, interval): (bool, Duration) = match restriction.code() {
        "RATE" => (false, Duration::from_millis(2)),
        "DENY" | "RSTR" => (true, Duration::from_millis(1)),
        _ => return Err(ManagedSuccessorHistory),
    };
    if restriction.remote() != remote
        || [actual.source(), actual.endpoint(), shared.endpoint()]
            .into_iter()
            .any(|record| {
                record.refused() != refused
                    || record.interval() != interval
                    || record.floor().is_none()
                    || record.unavailable()
            })
        || shared.source().refused()
        || shared.source().unavailable()
        || shared.source().interval() != Duration::from_millis(1)
        || shared.source().floor().is_some()
        || shared.endpoint().revision() != actual.endpoint().revision()
        || shared.endpoint().floor() != actual.endpoint().floor()
    {
        return Err(ManagedSuccessorHistory);
    }
    Ok(())
}

/// Verify receipt identity and order before output.
/// # Errors
/// Reject revision, clock or ordering errors. A first restriction needs
/// authentication and exactly one submitted send.
fn check_successor_report(
    report: &ManagedProtectedReport,
    expected: &Configuration,
) -> Result<(), SetupFailure> {
    if report.plan() != ManagedProtectedPlan::OneAuthenticatedSuccessor
        || report.evidence().is_some()
    {
        return Err(ManagedSuccessorHistory);
    }
    let first: Option<&ManagedProtectedReceipt> = report.first();
    let first_commit: Option<Instant> = first.map(ManagedProtectedReceipt::committed_at);
    let nak: Option<Instant> = report.first_nak_at();
    if first.is_some_and(|receipt: &ManagedProtectedReceipt| {
        !successor_receipt_matches(receipt, expected)
    }) || nak.is_some_and(|observed: Instant| {
        first_commit.is_none_or(|committed: Instant| observed < committed)
    }) {
        return Err(ManagedSuccessorHistory);
    }
    let successor_terminal_at: Option<Instant> = match report.terminal() {
        ManagedProtectedTerminal::Ordinary(receipt)
            if successor_receipt_matches(receipt, expected) =>
        {
            Some(receipt.received_at())
        }
        ManagedProtectedTerminal::Restriction(restriction)
            if restriction.configuration().same_configuration(expected) =>
        {
            match restriction.serial() {
                1 if restriction.authenticated()
                    && first.is_none()
                    && report.attempted_sends() == 1
                    && report.fully_submitted_sends() == 1 =>
                {
                    None
                }
                2 => Some(restriction.decided_at()),
                _ => return Err(ManagedSuccessorHistory),
            }
        }
        ManagedProtectedTerminal::Refused(failure) => {
            check_successor_failure(failure, expected)?;
            None
        }
        ManagedProtectedTerminal::Ordinary(_) | ManagedProtectedTerminal::Restriction(_) => {
            return Err(ManagedSuccessorHistory);
        }
    };
    if successor_terminal_at.is_some_and(|observed: Instant| {
        first_commit.is_none_or(|committed: Instant| observed < committed)
            || nak.is_some_and(|received: Instant| observed < received)
    }) {
        return Err(ManagedSuccessorHistory);
    }
    Ok(())
}

/// Project only the local request extent and authenticated peer leap claim.
fn successor_receipt_values(receipt: Option<&ManagedProtectedReceipt>) -> (usize, String) {
    receipt.map_or_else(
        || (0, String::from("none")),
        |value: &ManagedProtectedReceipt| {
            (value.packet_bytes(), value.leap_indicator().to_string())
        },
    )
}

/// Render only a reviewed failure label pair, with absence explicit.
fn successor_labels(labels: Option<(&'static str, &'static str)>) -> String {
    labels.map_or_else(
        || String::from("none"),
        |(stage, cause)| format!("{stage}/{cause}"),
    )
}

/// Write one redacted result, including work and NAKs only on normal join.
/// # Errors
/// Propagate sink failures.
fn write_successor_report(
    sink: &mut impl Write,
    outcome: Result<&ManagedProtectedReport, &ProbeFailure>,
) -> io::Result<()> {
    let report: Option<&ManagedProtectedReport> = outcome.ok();
    let first: Option<&ManagedProtectedReceipt> = report.and_then(ManagedProtectedReport::first);
    let terminal_result: Result<&ManagedProtectedTerminal, &ProbeFailure> =
        outcome.map(ManagedProtectedReport::terminal);
    let (first_state, configuration, order): (&str, &str, &str) = match (first, terminal_result) {
        (Some(_), _) => ("committed", "original", "valid"),
        (None, Ok(ManagedProtectedTerminal::Restriction(_))) => ("none", "original", "none"),
        (None, _) => ("none", "none", "none"),
    };
    let (terminal, ordinary, restriction, authenticated, failure): (
        &str,
        Option<&ManagedProtectedReceipt>,
        &str,
        &str,
        Option<&ProbeFailure>,
    ) = match terminal_result {
        Ok(ManagedProtectedTerminal::Ordinary(receipt)) => {
            ("ordinary", Some(receipt), "none", "1", None)
        }
        Ok(ManagedProtectedTerminal::Restriction(restriction)) => (
            "restriction",
            None,
            restriction.code(),
            if restriction.authenticated() {
                "1"
            } else {
                "0"
            },
            None,
        ),
        Ok(ManagedProtectedTerminal::Refused(failure)) => {
            ("refused", None, "none", "none", Some(failure))
        }
        Err(failure) => ("invocation-refused", None, "none", "none", Some(failure)),
    };
    let (first_bytes, first_li): (usize, String) = successor_receipt_values(first);
    let (terminal_bytes, terminal_li): (usize, String) = successor_receipt_values(ordinary);
    let failure_labels: String = successor_labels(failure.map(ProbeFailure::labels));
    let primary: String = successor_labels(failure.and_then(ProbeFailure::primary_labels));
    let cleanup: String = successor_labels(failure.and_then(ProbeFailure::cleanup_labels));
    let admission: String =
        successor_labels(failure.and_then(ProbeFailure::admission_cleanup_labels));
    let retained_history: Option<ManagedProtectedReceipt> =
        failure.and_then(ProbeFailure::retained_first);
    let (retained_first_bytes, retained_first_li): (usize, String) =
        successor_receipt_values(retained_history.as_ref());
    let retained_first: &str = if retained_history.is_some() {
        "original"
    } else {
        "none"
    };
    let retained_nak: u8 = u8::from(
        failure
            .and_then(ProbeFailure::retained_first_nak_at)
            .is_some(),
    );
    let retained: &str = if failure
        .and_then(ProbeFailure::retained_configuration)
        .is_some()
    {
        "original"
    } else {
        "none"
    };
    let power_stop_failed: u8 = u8::from(failure.is_some_and(ProbeFailure::power_stop_failed));
    let observer_close_failed: bool = match outcome {
        Ok(report) => report.power_unregistration_error().is_some(),
        Err(failure) => failure.power_unregistration_error().is_some(),
    };
    let observer_close_error: &str = if observer_close_failed {
        "present"
    } else {
        "none"
    };
    write!(
        sink,
        "scope=managed-protected-successor-native measurement=mapping-unavailable eligible=0 fresh_sync=0 \
         first={first_state} configuration={configuration} receipt_order={order} first_bytes={first_bytes} first_li={first_li} \
         terminal={terminal} restriction={restriction} authenticated={authenticated} terminal_bytes={terminal_bytes} terminal_li={terminal_li} \
         failure={failure_labels} primary={primary} cleanup={cleanup} admission={admission} retained_first={retained_first} retained_first_bytes={retained_first_bytes} retained_first_li={retained_first_li} retained_nak={retained_nak} retained={retained} \
         power_stop_failed={power_stop_failed} observer_close_error={observer_close_error}"
    )?;
    if let Some(report) = report {
        write_successor_work(sink, report)?;
    }
    writeln!(sink)
}

/// Write the actual local adapter work and original bounded recovery disposition.
/// # Errors
/// Preserve the first write refusal.
fn write_successor_work(sink: &mut impl Write, report: &ManagedProtectedReport) -> io::Result<()> {
    let nak_seen: u8 = u8::from(report.first_nak_at().is_some());
    let recovery_unavailable: u8 = u8::from(report.recovery_unavailable());
    write!(
        sink,
        " nak_seen={nak_seen} recovery_unavailable={recovery_unavailable} attempted_sends={} fully_submitted_sends={} remaining_driver_work={}",
        report.attempted_sends(),
        report.fully_submitted_sends(),
        report.remaining_driver_work()
    )?;
    if let Some((checkouts, frames, bytes)) = report.remaining_association_work() {
        write!(
            sink,
            " remaining_checkouts={checkouts} remaining_frames={frames} remaining_bytes={bytes}"
        )?;
    }
    Ok(())
}

/// Project the validated loopback tuple from the original joined receipt.
/// # Errors
/// Refuse an unassigned port, a nonfixture local address or an unexpected peer.
fn successor_timing_ports(
    receipt: &ManagedProtectedReceipt,
    expected_peer: SocketAddr,
) -> Result<(NonZeroU16, NonZeroU16), SetupFailure> {
    let local: SocketAddr = receipt.local_endpoint();
    let peer: SocketAddr = receipt.peer_endpoint();
    if local.ip() != Ipv4Addr::LOCALHOST
        || peer.ip() != Ipv4Addr::LOCALHOST
        || peer != expected_peer
    {
        return Err(ManagedSuccessorTiming);
    }
    let client_port: NonZeroU16 = NonZeroU16::new(local.port()).ok_or(ManagedSuccessorTiming)?;
    let peer_port: NonZeroU16 = NonZeroU16::new(peer.port()).ok_or(ManagedSuccessorTiming)?;
    Ok((client_port, peer_port))
}

/// Export six original capture rows and loopback ports for the lab only.
/// No measurement or clock authority follows.
/// # Errors
/// Refuse mismatched TLS or peers, incomplete native order or failed output.
fn write_successor_timing(
    report: &ManagedProtectedReport,
    expected_peer: SocketAddr,
) -> Result<(), SetupFailure> {
    let ([first, successor], timing): ([&ManagedProtectedReceipt; 2], timing_rows::JobTiming) =
        timing_rows::JobTiming::from_report(report, None).ok_or(ManagedSuccessorTiming)?;
    if !first.same_invocation(successor)
        || !first.same_ke_association(successor)
        || first.same_exchange(successor)
        || [first, successor]
            .into_iter()
            .any(|receipt: &ManagedProtectedReceipt| {
                receipt.certificate_time_provenance()
                    != CertificateTimeProvenance::WindowsLaboratoryLocalWall
            })
        || report.first_nak_at().is_some()
        || report.power_unregistration_error().is_some()
        || (report.attempted_sends(), report.fully_submitted_sends()) != (2, 2)
    {
        return Err(ManagedSuccessorTiming);
    }
    timing_rows::write(
        report.native_capture_pair(),
        [first.admission(), successor.admission()],
        &timing,
        || successor_timing_legs(report, expected_peer, [first, successor]),
        || io::stdout().lock(),
    )
}

/// Project only the two original receipt spans of the already matched job.
/// # Errors
/// Refuse invalid power, clock or endpoint observations, or absent checked spans.
fn successor_timing_legs(
    report: &ManagedProtectedReport,
    expected_peer: SocketAddr,
    [first, successor]: [&ManagedProtectedReceipt; 2],
) -> Result<[timing_rows::Leg; 2], SetupFailure> {
    report
        .check_timing_observations()
        .map_err(|_| ManagedSuccessorTiming)?;
    let first_ports: (NonZeroU16, NonZeroU16) = successor_timing_ports(first, expected_peer)?;
    let next_ports: (NonZeroU16, NonZeroU16) = successor_timing_ports(successor, expected_peer)?;
    let [first_span, next_span]: [&ProtectedNativeCaptureSpan; 2] = report
        .joined_native_capture_spans()
        .ok_or(ManagedSuccessorTiming)?;
    Ok([
        timing_rows::Leg::from_span(first_ports, first_span),
        timing_rows::Leg::from_span(next_ports, next_span),
    ])
}

/// Emit rows only after the original receiving decision and the facade's checks.
mod timing_rows {
    use std::io::Write;
    use std::num::{NonZeroU16, NonZeroU64};
    use std::time::{Duration, Instant};

    use super::{
        ProtectedNativeJobCaptureRefusal, ProtectedNativePairRefusal, ProtectedReceiptAdmission,
        SetupFailure,
    };

    /// Original monotonic evidence for two ordinary receipts of the same job.
    /// Keep per-receipt history distinct from the common processing observation.
    pub(super) struct JobTiming {
        /// Each receipt's copy of the same handshake bounds, in exchange order.
        brackets: [Option<[Instant; 2]>; 2],
        /// Leading endpoints of the corresponding application captures.
        pre_send: [Instant; 2],
        /// Trailing receive endpoints, in exchange order.
        received: [Instant; 2],
        /// Packet acceptance times, in the same exchange order.
        committed: [Instant; 2],
        /// Time from each receive to that receipt's own guarded read.
        read_ages: [Option<Duration>; 2],
        /// Time from each acceptance to the same receipt's guarded read.
        processing_delays: [Option<Duration>; 2],
        /// Elapsed times from each receive to the same terminal processing read.
        joined_ages: Option<[Duration; 2]>,
        /// Common processing read of the preceding job, only for the second job.
        previous_join: Option<Instant>,
    }

    impl JobTiming {
        /// Borrow both ordinary receipts and copy timing evidence from their own report.
        /// Missing legs return no pair. Preserve absent ages for classification after
        /// the native capture checks. This neither samples a clock nor grants trust.
        #[cfg(windows)]
        pub(super) fn from_report(
            report: &super::ManagedProtectedReport,
            previous_join: Option<Instant>,
        ) -> Option<([&super::ManagedProtectedReceipt; 2], Self)> {
            let super::ManagedProtectedTerminal::Ordinary(successor) = report.terminal() else {
                return None;
            };
            let receipts: [&super::ManagedProtectedReceipt; 2] = [report.first()?, successor];
            let timing: Self = Self {
                brackets: receipts.map(super::ManagedProtectedReceipt::full_authentication_bracket),
                pre_send: receipts.map(|receipt: &super::ManagedProtectedReceipt| {
                    let [before_send, ..]: [super::SoftwareClock; 3] =
                        receipt.application_clock_captures();
                    before_send.monotonic()
                }),
                received: receipts.map(super::ManagedProtectedReceipt::received_at),
                committed: receipts.map(super::ManagedProtectedReceipt::committed_at),
                read_ages: receipts.map(super::ManagedProtectedReceipt::age_at_join),
                processing_delays: receipts
                    .map(super::ManagedProtectedReceipt::acceptance_to_join_delay),
                joined_ages: report.receive_ages_at_terminal_join(),
                previous_join,
            };
            Some((receipts, timing))
        }

        /// Require a single original bracket between the previous join, if any,
        /// and both sends. Equal readings are permitted at each inclusive edge.
        /// Missing, reversed or substituted observations refuse export without I/O.
        fn authentication_ordered(&self) -> bool {
            let [Some([start, end]), successor]: [Option<[Instant; 2]>; 2] = self.brackets else {
                return false;
            };
            let [first_send, successor_send]: [Instant; 2] = self.pre_send;
            self.previous_join
                .is_none_or(|joined: Instant| joined <= start)
                && start <= end
                && successor == Some([start, end])
                && end <= first_send
                && end <= successor_send
        }

        /// Require both guarded reads at or after the terminal commit, in receipt order.
        /// Both aggregate ages must end at the successor's own read. Missing,
        /// unrepresentable or contradictory observations refuse export before I/O.
        pub(super) fn joined_at(&self) -> Option<Instant> {
            let [first_age, successor_age]: [Duration; 2] = self.joined_ages?;
            let [first_send, successor_send]: [Instant; 2] = self.pre_send;
            let [first_receive, successor_receive]: [Instant; 2] = self.received;
            let [first_commit, successor_commit]: [Instant; 2] = self.committed;
            let [first_age_at_read, successor_age_at_read]: [Option<Duration>; 2] = self.read_ages;
            let [first_delay, successor_delay]: [Option<Duration>; 2] = self.processing_delays;
            let first_read: Instant = guarded_read(
                [first_receive, first_commit],
                first_age_at_read,
                first_delay,
            )?;
            let joined: Instant = guarded_read(
                [successor_receive, successor_commit],
                successor_age_at_read,
                successor_delay,
            )?;
            (self.authentication_ordered()
                && first_send <= first_receive
                && first_commit <= successor_send
                && successor_send <= successor_receive
                && successor_commit <= first_read
                && first_read <= joined
                && first_receive.checked_add(first_age) == Some(joined)
                && successor_receive.checked_add(successor_age) == Some(joined))
            .then_some(joined)
        }
    }

    /// Reconstruct the receipt's processing read and the acceptance it follows.
    /// Refuse missing intervals, overflow or acceptance outside the receive-to-commit span.
    fn guarded_read(
        [received, committed]: [Instant; 2],
        age: Option<Duration>,
        delay: Option<Duration>,
    ) -> Option<Instant> {
        let read: Instant = received.checked_add(age?)?;
        let accepted: Instant = read.checked_sub(delay?)?;
        (received <= accepted && accepted <= committed).then_some(read)
    }

    /// Recover a guarded read only for an ordered series prefix and its
    /// own unmapped receipt. Packet spans alone cannot establish job order.
    /// Each read follows the terminal commit and its predecessor and precedes
    /// the exclusive cutoff. The reconstructed acceptance must lie between
    /// this receipt's receive return and commit. No clock is sampled here.
    pub(super) fn series_read(
        order: Result<(), ProtectedReceiptAdmission>,
        admission: ProtectedReceiptAdmission,
        [received, committed]: [Instant; 2],
        age: Option<Duration>,
        delay: Option<Duration>,
        floor: Instant,
        cutoff: Instant,
    ) -> Option<Instant> {
        order.ok()?;
        let read: Instant = guarded_read([received, committed], age, delay)?;
        (matches!(admission, ProtectedReceiptAdmission::MappingUnavailable)
            && committed <= floor
            && floor <= read
            && read < cutoff)
            .then_some(read)
    }

    /// An original receipt's position in this pair.
    #[derive(Clone, Copy)]
    pub(super) enum Position {
        /// First ordinary exchange.
        First,
        /// Ordinary successor exchange.
        Successor,
    }

    impl Position {
        /// The fixed witness atom for this receipt position.
        const fn label(self) -> &'static str {
            match self {
                Self::First => "first",
                Self::Successor => "successor",
            }
        }
    }

    /// Specific FILETIME refusals retained at the original joined receiver.
    pub(super) enum FiletimeRefusal {
        /// The packet span begins before the opening job reading.
        BeforeJobOpening(Position),
        /// The packet span ends after the closing job reading.
        AfterJobClosing(Position),
        /// The original receipt's wall readings reverse within the exchange.
        WithinExchange(Position),
        /// The individually checked spans reverse between the exchanges.
        BetweenExchanges,
    }

    impl FiletimeRefusal {
        /// Recognize only an original per-receipt FILETIME decision.
        const fn from_admission(
            admission: ProtectedReceiptAdmission,
            position: Position,
        ) -> Option<Self> {
            match admission {
                ProtectedReceiptAdmission::NativeJobCaptures(
                    ProtectedNativeJobCaptureRefusal::FiletimeBeforeOpening,
                ) => Some(Self::BeforeJobOpening(position)),
                ProtectedReceiptAdmission::NativeJobCaptures(
                    ProtectedNativeJobCaptureRefusal::FiletimeAfterClosing,
                ) => Some(Self::AfterJobClosing(position)),
                ProtectedReceiptAdmission::NativeFiletimeReversed => {
                    Some(Self::WithinExchange(position))
                }
                _ => None,
            }
        }

        /// Expose only fixed position and cause atoms for the failure channel.
        pub(super) const fn labels(self) -> (&'static str, &'static str) {
            match self {
                Self::BeforeJobOpening(position) => {
                    (position.label(), "filetime-before-job-opening")
                }
                Self::AfterJobClosing(position) => (position.label(), "filetime-after-job-closing"),
                Self::WithinExchange(position) => {
                    (position.label(), "filetime-reversed-within-exchange")
                }
                Self::BetweenExchanges => ("pair", "filetime-reversed-between-exchanges"),
            }
        }
    }

    /// The retained application coordinates at one original capture point.
    struct Point {
        /// QPC tick immediately before the wall read.
        qpc_before: i64,
        /// Wall reading in 100 ns FILETIME units.
        filetime_100ns: u64,
        /// QPC tick immediately after the wall read.
        qpc_after: i64,
        /// QPC ticks per second.
        frequency_hz: NonZeroU64,
    }

    /// One loopback exchange's endpoints and three original capture points.
    pub(super) struct Leg {
        /// Local client port and expected peer port.
        ports: (NonZeroU16, NonZeroU16),
        /// Pre-send, send-return and receive-return in their original order.
        captures: [Point; 3],
    }

    #[cfg(windows)]
    impl Leg {
        /// Copy the checked original Windows capture coordinates for the sink.
        pub(super) fn from_span(
            ports: (NonZeroU16, NonZeroU16),
            span: &super::ProtectedNativeCaptureSpan,
        ) -> Self {
            Self {
                ports,
                captures: span.captures().map(|coordinates| Point {
                    qpc_before: coordinates.qpc_before(),
                    filetime_100ns: coordinates.filetime_100ns(),
                    qpc_after: coordinates.qpc_after(),
                    frequency_hz: coordinates.frequency_hz(),
                }),
            }
        }
    }

    /// Require the native comparison, TLS history and a common processing read
    /// before preparing either leg or opening the timing sink.
    /// # Errors
    /// Preserve a timing refusal or the original sink failure classification.
    pub(super) fn write<W: Write>(
        pair: Option<Result<(), ProtectedNativePairRefusal>>,
        [first, successor]: [ProtectedReceiptAdmission; 2],
        timing: &JobTiming,
        prepare_legs: impl FnOnce() -> Result<[Leg; 2], SetupFailure>,
        open_sink: impl FnOnce() -> W,
    ) -> Result<(), SetupFailure> {
        match pair {
            Some(Ok(())) => {}
            Some(Err(ProtectedNativePairRefusal::FiletimeReversed)) => {
                return Err(SetupFailure::ManagedSuccessorFiletime(
                    FiletimeRefusal::BetweenExchanges,
                ));
            }
            Some(Err(_)) => return Err(SetupFailure::ManagedSuccessorTiming),
            None => {
                // Report the first diagnosed receipt in original exchange order.
                let refusal: Option<FiletimeRefusal> =
                    FiletimeRefusal::from_admission(first, Position::First).or_else(|| {
                        FiletimeRefusal::from_admission(successor, Position::Successor)
                    });
                return Err(refusal.map_or(
                    SetupFailure::ManagedSuccessorTiming,
                    SetupFailure::ManagedSuccessorFiletime,
                ));
            }
        }
        if timing.joined_at().is_none() {
            return Err(SetupFailure::ManagedSuccessorTiming);
        }
        let legs: [Leg; 2] = prepare_legs()?;
        let mut sink: W = open_sink();
        for (leg, captures) in ["first", "successor"].into_iter().zip(legs) {
            let Leg {
                ports: (client_port, peer_port),
                captures,
            } = captures;
            for (point, coordinates) in ["pre-send", "send-return", "receive-return"]
                .into_iter()
                .zip(captures)
            {
                let Point {
                    qpc_before,
                    filetime_100ns,
                    qpc_after,
                    frequency_hz,
                } = coordinates;
                writeln!(
                    sink,
                    "scope=managed-protected-successor-timing leg={leg} point={point} \
                     client_port={client_port} peer_port={peer_port} \
                     qpc_before={qpc_before} filetime_100ns={filetime_100ns} \
                     qpc_after={qpc_after} frequency_hz={frequency_hz}",
                )
                .map_err(|_| SetupFailure::PeerWitness)?;
            }
        }
        sink.flush().map_err(|_| SetupFailure::PeerWitness)
    }

    #[cfg(test)]
    mod tests {
        use std::cell::Cell;
        use std::num::{NonZeroU16, NonZeroU64};
        use std::process::ExitCode;
        use std::time::{Duration, Instant};

        use super::{
            JobTiming, Leg, Point, ProtectedNativeJobCaptureRefusal, ProtectedNativePairRefusal,
            ProtectedReceiptAdmission, SetupFailure, series_read, write,
        };

        /// Derive three adjacent observations from one arbitrary local origin.
        /// # Errors
        /// Fail the fixture if either one-nanosecond neighbor is unrepresentable.
        fn adjacent_readings() -> std::io::Result<[Instant; 3]> {
            let middle: Instant = Instant::now();
            let tick: Duration = Duration::from_nanos(1);
            let early: Instant = middle
                .checked_sub(tick)
                .ok_or_else(|| std::io::Error::other("missing earlier reading"))?;
            let late: Instant = middle
                .checked_add(tick)
                .ok_or_else(|| std::io::Error::other("missing later reading"))?;
            Ok([early, middle, late])
        }

        /// Independently supplied coordinates for two client sockets with a common peer.
        fn fixture_legs() -> [Leg; 2] {
            let first: NonZeroU16 = NonZeroU16::MIN;
            let successor: NonZeroU16 = first.saturating_add(1);
            let peer: NonZeroU16 = first.saturating_add(2);
            let fixtures: [(NonZeroU16, [i64; 3]); 2] =
                [(first, [20, 30, 40]), (successor, [50, 60, 70])];
            fixtures.map(|(client, starts): (NonZeroU16, [i64; 3])| Leg {
                ports: (client, peer),
                captures: starts.map(|start: i64| Point {
                    qpc_before: start,
                    filetime_100ns: 134_413_641_600_000_000 + start.unsigned_abs(),
                    qpc_after: start + 1,
                    frequency_hz: NonZeroU64::MIN,
                }),
            })
        }

        /// A healthy inclusive boundary at every observation of the same job.
        fn simultaneous(at: Instant) -> JobTiming {
            JobTiming {
                brackets: [Some([at; 2]); 2],
                pre_send: [at; 2],
                received: [at; 2],
                committed: [at; 2],
                read_ages: [Some(Duration::ZERO); 2],
                processing_delays: [Some(Duration::ZERO); 2],
                joined_ages: Some([Duration::ZERO; 2]),
                previous_join: None,
            }
        }

        /// Receive at ticks 0 and 3, commit at 1 and 5 and send again at 1.
        /// # Errors
        /// Refuse if the local clock cannot represent these fixture observations.
        fn staggered(origin: Instant) -> std::io::Result<JobTiming> {
            let at = |nanos: u64| -> std::io::Result<Instant> {
                origin
                    .checked_add(Duration::from_nanos(nanos))
                    .ok_or_else(|| std::io::Error::other("missing fixture reading"))
            };
            Ok(JobTiming {
                pre_send: [origin, at(1)?],
                received: [origin, at(3)?],
                committed: [at(1)?, at(5)?],
                read_ages: [5, 2].map(Duration::from_nanos).map(Some),
                processing_delays: [4, 1].map(Duration::from_nanos).map(Some),
                joined_ages: Some([Duration::from_nanos(5), Duration::from_nanos(2)]),
                ..simultaneous(origin)
            })
        }

        /// The first read touches the final commit at tick 5. The terminal read is at 6.
        /// # Errors
        /// Refuse unavailable fixture observations.
        fn deferred(origin: Instant) -> std::io::Result<JobTiming> {
            Ok(JobTiming {
                read_ages: [5, 3].map(Duration::from_nanos).map(Some),
                processing_delays: [4, 2].map(Duration::from_nanos).map(Some),
                joined_ages: Some([Duration::from_nanos(6), Duration::from_nanos(3)]),
                ..staggered(origin)?
            })
        }

        /// Compare the real refusal diagnostic and prove the timing sink stays unused.
        /// # Errors
        /// Report an accepted pair where a refusal was expected.
        /// # Panics
        /// Reject a changed exit, diagnostic, or any attempted timing output.
        fn assert_refused_pair(
            pair: Option<Result<(), ProtectedNativePairRefusal>>,
            admissions: [ProtectedReceiptAdmission; 2],
            timing: &JobTiming,
            diagnostic_suffix: &str,
        ) -> Result<(), std::io::Error> {
            let prepared: Cell<bool> = Cell::new(false);
            let opened: Cell<bool> = Cell::new(false);
            let mut sink: Vec<u8> = Vec::new();
            let result: Result<(), SetupFailure> = write(
                pair,
                admissions,
                timing,
                || {
                    prepared.set(true);
                    Ok(fixture_legs())
                },
                || {
                    opened.set(true);
                    &mut sink
                },
            );
            let Err(failure): Result<(), SetupFailure> = result else {
                return Err(std::io::Error::other("unexpected timing admission"));
            };
            let mut diagnostic: Vec<u8> = Vec::new();
            assert_eq!(failure.report_to(&mut diagnostic), ExitCode::from(124));
            let expected: String =
                format!("facade-consumer-stage=managed-successor-timing\n{diagnostic_suffix}");
            assert_eq!(diagnostic, expected.as_bytes());
            assert!(!prepared.get());
            assert!(!opened.get());
            assert!(sink.is_empty());
            Ok(())
        }

        /// Exercise the consumer's separate reads at and across each inclusive
        /// ordering edge and its exclusive cutoff. A different refusal stays distinct.
        /// # Errors
        /// Preserve unrepresentable fixture instants.
        /// # Panics
        /// Fail on a substituted admission, delay, read floor or deadline.
        #[test]
        fn catalogue_reads_require_their_own_unmapped_intervals() -> std::io::Result<()> {
            use ProtectedReceiptAdmission::{MappingUnavailable, SourceScaleUnknown};
            let [receive, commit, terminal]: [Instant; 3] = adjacent_readings()?;
            let one: Duration = Duration::from_nanos(1);
            let two: Duration = Duration::from_nanos(2);
            let three: Duration = Duration::from_nanos(3);
            let next: Instant = terminal
                .checked_add(one)
                .ok_or_else(|| std::io::Error::other("next"))?;
            let cutoff: Instant = next
                .checked_add(one)
                .ok_or_else(|| std::io::Error::other("cutoff"))?;
            let read = |admission: ProtectedReceiptAdmission,
                        age: Option<Duration>,
                        delay: Option<Duration>,
                        floor: Instant|
             -> Option<Instant> {
                series_read(
                    Ok(()),
                    admission,
                    [receive, commit],
                    age,
                    delay,
                    floor,
                    cutoff,
                )
            };
            assert_eq!(
                read(MappingUnavailable, Some(two), Some(two), terminal),
                Some(terminal)
            );
            assert_eq!(
                series_read(
                    Err(ProtectedReceiptAdmission::NativeFiletimeReversed),
                    MappingUnavailable,
                    [receive, commit],
                    Some(two),
                    Some(two),
                    terminal,
                    cutoff,
                ),
                None
            );
            assert_eq!(
                read(MappingUnavailable, Some(three), Some(two), terminal),
                Some(next)
            );
            assert_eq!(
                read(MappingUnavailable, Some(three), Some(two), next),
                Some(next)
            );
            for (age, delay, floor) in [
                (None, Some(two), terminal),
                (Some(two), None, terminal),
                (Some(two), Some(three), terminal),
                (Some(two), Some(Duration::ZERO), terminal),
                (Some(two), Some(two), next),
                (Some(two), Some(two), receive),
                (Some(Duration::from_nanos(4)), Some(three), terminal),
                (Some(Duration::MAX), Some(one), terminal),
            ] {
                assert_eq!(read(MappingUnavailable, age, delay, floor), None);
            }
            assert_eq!(
                read(SourceScaleUnknown, Some(two), Some(two), terminal),
                None
            );
            Ok(())
        }

        /// Check the original interruption diagnostic with independent Stop and
        /// unregistration outcomes. Secondary failures cannot produce success.
        ///
        /// # Panics
        /// Fail if a primary or secondary fact changes, leaks details or goes missing.
        ///
        /// # Errors
        /// Report an interrupted catalogue incorrectly admitted as a complete pair.
        #[test]
        fn catalogue_interruption_preserves_independent_cleanup() -> std::io::Result<()> {
            assert!(SetupFailure::cadence_completion(None, false).is_ok());
            for stop in [None, Some(false), Some(true)] {
                let failure: SetupFailure = SetupFailure::cadence_completion(stop, true)
                    .err()
                    .ok_or_else(|| std::io::Error::other("first close lost"))?;
                let mut diagnostic: Vec<u8> = Vec::new();
                assert_eq!(failure.report_to(&mut diagnostic), ExitCode::from(124));
                let bit: u8 = u8::from(stop == Some(true));
                let expected: String = format!(
                    "facade-consumer-stage=managed-cadence\nfacade-consumer-cleanup power_stop_failed={bit} observer_close_error=1\n"
                );
                assert_eq!(diagnostic, expected.as_bytes());
            }
            for short in [None, Some(0), Some(1), Some(3)] {
                for lengths in [[short, Some(2)], [Some(2), short]] {
                    assert!(matches!(
                        SetupFailure::catalogue_completion(lengths, [None; 2], false),
                        Err(SetupFailure::ManagedCatalogue)
                    ));
                }
            }
            assert!(SetupFailure::catalogue_completion([Some(2); 2], [None; 2], false).is_ok());
            assert!(SetupFailure::catalogue_completion([Some(2)], [None], false).is_ok());
            assert!(matches!(
                SetupFailure::catalogue_completion([Some(2); 2], [None; 2], true),
                Err(SetupFailure::ManagedCatalogueClose)
            ));
            assert!(matches!(
                SetupFailure::catalogue_completion([Some(1), None], [Some(true), None], true),
                Err(SetupFailure::ManagedCatalogueInterrupted {
                    stop_failed: true,
                    close_failed: true
                })
            ));
            for (stop_failed, close_failed, suffix) in [
                (false, false, ""),
                (
                    true,
                    false,
                    "facade-consumer-cleanup power_stop_failed=1 observer_close_error=0\n",
                ),
                (
                    false,
                    true,
                    "facade-consumer-cleanup power_stop_failed=0 observer_close_error=1\n",
                ),
                (
                    true,
                    true,
                    "facade-consumer-cleanup power_stop_failed=1 observer_close_error=1\n",
                ),
            ] {
                let mut diagnostic: Vec<u8> = Vec::new();
                let failure: SetupFailure = SetupFailure::catalogue_completion(
                    [Some(2), Some(0)],
                    [None, Some(stop_failed)],
                    close_failed,
                )
                .err()
                .ok_or_else(|| std::io::Error::other("second interruption lost"))?;
                assert_eq!(failure.report_to(&mut diagnostic), ExitCode::from(124));
                let expected: String = format!("facade-consumer-stage=managed-catalogue\n{suffix}");
                assert_eq!(diagnostic, expected.as_bytes());
            }
            Ok(())
        }

        /// Missing or refused pairs and inconsistent TLS histories keep the generic diagnostic.
        /// # Errors
        /// Report any unexpectedly accepted pair.
        #[test]
        fn unclassified_pairs_write_no_timing_rows() -> Result<(), std::io::Error> {
            let [early, middle, late]: [Instant; 3] = adjacent_readings()?;
            let original: Option<[Instant; 2]> = Some([early, middle]);
            let valid: JobTiming = JobTiming {
                brackets: [original; 2],
                ..simultaneous(late)
            };
            let pairs: [Option<Result<(), ProtectedNativePairRefusal>>; 2] =
                [None, Some(Err(ProtectedNativePairRefusal::CaptureOrder))];
            for pair in pairs {
                assert_refused_pair(
                    pair,
                    [
                        ProtectedReceiptAdmission::SourceScaleUnknown,
                        ProtectedReceiptAdmission::MappingUnavailable,
                    ],
                    &valid,
                    "",
                )?;
            }
            // Keep both sends late while substituting just one ordered endpoint.
            // The reversed bracket is identical on both receipts to isolate ordering.
            for brackets in [
                [None; 2],
                [None, original],
                [original, None],
                [original, Some([middle, middle])],
                [original, Some([early, late])],
                [Some([late, middle]); 2],
            ] {
                assert_refused_pair(
                    Some(Ok(())),
                    [ProtectedReceiptAdmission::SourceScaleUnknown; 2],
                    &JobTiming { brackets, ..valid },
                    "",
                )?;
            }
            // Each send independently precedes completion by 1 ns. The final case
            // puts the previous join at completion, after start but before both sends.
            for history in [
                JobTiming {
                    pre_send: [early, late],
                    ..valid
                },
                JobTiming {
                    pre_send: [late, early],
                    ..valid
                },
                JobTiming {
                    previous_join: Some(middle),
                    ..valid
                },
            ] {
                assert_refused_pair(
                    Some(Ok(())),
                    [ProtectedReceiptAdmission::SourceScaleUnknown; 2],
                    &history,
                    "",
                )?;
            }
            assert_refused_joins(early)
        }

        /// A pair of valid native spans alone cannot establish a common read.
        /// # Errors
        /// Report unavailable fixture readings or an unexpected admission.
        fn assert_refused_joins(origin: Instant) -> std::io::Result<()> {
            let valid: JobTiming = staggered(origin)?;
            let cases: [Option<[Duration; 2]>; 7] = [
                None,
                Some([Duration::from_nanos(4), Duration::from_nanos(1)]), // both end at 4, before 5
                Some([Duration::from_nanos(5), Duration::from_nanos(3)]), // end at 5 and 6
                Some([Duration::from_nanos(2), Duration::from_nanos(5)]), // swapped ages
                Some([Duration::MAX, Duration::from_nanos(2)]),
                Some([Duration::from_nanos(5), Duration::MAX]),
                Some([Duration::MAX; 2]),
            ];
            for joined_ages in cases {
                assert_refused_pair(
                    Some(Ok(())),
                    [ProtectedReceiptAdmission::SourceScaleUnknown; 2],
                    &JobTiming {
                        joined_ages,
                        ..valid
                    },
                    "",
                )?;
            }
            // Both aggregate ages still end at 6. Move only one guarded read
            // or its reconstructed acceptance across a boundary.
            let delayed: JobTiming = deferred(origin)?;
            let ns = |ticks: u64| Some(Duration::from_nanos(ticks));
            for (read_ages, processing_delays) in [
                ([ns(4), ns(3)], [ns(3), ns(2)]), // first read before final commit
                ([ns(7), ns(3)], [ns(6), ns(2)]), // first read after terminal read
                ([ns(5), ns(2)], [ns(4), ns(1)]), // terminal read disagrees with end
                ([ns(5), ns(3)], [ns(6), ns(2)]), // acceptance before receive
                ([ns(5), ns(3)], [ns(4), ns(0)]), // acceptance after commit
                ([None, ns(3)], delayed.processing_delays),
                (delayed.read_ages, [ns(4), None]),
                ([Some(Duration::MAX), ns(3)], delayed.processing_delays),
            ] {
                assert_refused_pair(
                    Some(Ok(())),
                    [ProtectedReceiptAdmission::SourceScaleUnknown; 2],
                    &JobTiming {
                        read_ages,
                        processing_delays,
                        ..delayed
                    },
                    "",
                )?;
            }
            // Both ages end at 5. Move a single send or commit across
            // the adjacent receive, or the second send before the first commit.
            let [first_commit, successor_commit]: [Instant; 2] = valid.committed;
            let earlier: Instant = origin
                .checked_sub(Duration::from_nanos(1))
                .ok_or_else(|| std::io::Error::other("missing fixture predecessor"))?;
            for history in [
                JobTiming {
                    pre_send: [first_commit; 2],
                    ..valid
                },
                JobTiming {
                    committed: [earlier, successor_commit],
                    ..valid
                },
                JobTiming {
                    pre_send: [origin; 2],
                    ..valid
                },
                JobTiming {
                    pre_send: [origin, successor_commit],
                    ..valid
                },
                JobTiming {
                    committed: [first_commit; 2],
                    ..valid
                },
            ] {
                assert_refused_pair(
                    Some(Ok(())),
                    [ProtectedReceiptAdmission::SourceScaleUnknown; 2],
                    &history,
                    "",
                )?;
            }
            Ok(())
        }

        /// Distinguish the original receipt, its job edges and the checked pair.
        /// # Errors
        /// Report any unexpectedly accepted pair.
        #[test]
        fn filetime_refusals_report_the_original_cause_without_timing_rows()
        -> Result<(), std::io::Error> {
            use ProtectedReceiptAdmission::{
                MappingUnavailable, NativeFiletimeReversed, NativeJobCaptures,
            };

            let before: ProtectedReceiptAdmission =
                NativeJobCaptures(ProtectedNativeJobCaptureRefusal::FiletimeBeforeOpening);
            let after: ProtectedReceiptAdmission =
                NativeJobCaptures(ProtectedNativeJobCaptureRefusal::FiletimeAfterClosing);
            let now: Instant = Instant::now();
            let history: JobTiming = JobTiming {
                // A missing common read must not displace the original refusal.
                joined_ages: None,
                ..simultaneous(now)
            };
            let cases: [([ProtectedReceiptAdmission; 2], &str); 4] = [
                (
                    [before, MappingUnavailable],
                    "facade-consumer-timing-refusal position=first cause=filetime-before-job-opening\n",
                ),
                (
                    [MappingUnavailable, after],
                    "facade-consumer-timing-refusal position=successor cause=filetime-after-job-closing\n",
                ),
                (
                    [NativeFiletimeReversed, after],
                    "facade-consumer-timing-refusal position=first cause=filetime-reversed-within-exchange\n",
                ),
                (
                    [MappingUnavailable, NativeFiletimeReversed],
                    "facade-consumer-timing-refusal position=successor cause=filetime-reversed-within-exchange\n",
                ),
            ];
            for (admissions, diagnostic_suffix) in cases {
                assert_refused_pair(None, admissions, &history, diagnostic_suffix)?;
            }
            assert_refused_pair(
                Some(Err(ProtectedNativePairRefusal::FiletimeReversed)),
                [MappingUnavailable; 2],
                &history,
                "facade-consumer-timing-refusal position=pair cause=filetime-reversed-between-exchanges\n",
            )
        }

        /// An accepted joined pair writes all original rows in fixed leg and point order.
        /// # Errors
        /// Report failure to retain the exact bytes for the portable reader control.
        /// # Panics
        /// Fail on a refused healthy pair or a changed row label, coordinate or order.
        #[test]
        fn accepted_joined_pair_writes_all_six_timing_rows() -> std::io::Result<()> {
            let mut sink: Vec<u8> = Vec::new();
            let [early, middle, late]: [Instant; 3] = adjacent_readings()?;
            let expected: &str = concat!(
                "scope=managed-protected-successor-timing leg=first point=pre-send ",
                "client_port=1 peer_port=3 qpc_before=20 ",
                "filetime_100ns=134413641600000020 qpc_after=21 frequency_hz=1\n",
                "scope=managed-protected-successor-timing leg=first point=send-return ",
                "client_port=1 peer_port=3 qpc_before=30 ",
                "filetime_100ns=134413641600000030 qpc_after=31 frequency_hz=1\n",
                "scope=managed-protected-successor-timing leg=first point=receive-return ",
                "client_port=1 peer_port=3 qpc_before=40 ",
                "filetime_100ns=134413641600000040 qpc_after=41 frequency_hz=1\n",
                "scope=managed-protected-successor-timing leg=successor point=pre-send ",
                "client_port=2 peer_port=3 qpc_before=50 ",
                "filetime_100ns=134413641600000050 qpc_after=51 frequency_hz=1\n",
                "scope=managed-protected-successor-timing leg=successor point=send-return ",
                "client_port=2 peer_port=3 qpc_before=60 ",
                "filetime_100ns=134413641600000060 qpc_after=61 frequency_hz=1\n",
                "scope=managed-protected-successor-timing leg=successor point=receive-return ",
                "client_port=2 peer_port=3 qpc_before=70 ",
                "filetime_100ns=134413641600000070 qpc_after=71 frequency_hz=1\n",
            );
            // Exercise equality and one-nanosecond advances at each edge,
            // including distinct first and successor send readings.
            for history in [
                JobTiming {
                    previous_join: Some(middle),
                    ..simultaneous(middle)
                },
                JobTiming {
                    brackets: [Some([middle, late]); 2],
                    previous_join: Some(early),
                    ..simultaneous(late)
                },
                JobTiming {
                    brackets: [Some([early, middle]); 2],
                    pre_send: [middle, late],
                    previous_join: Some(early),
                    ..simultaneous(late)
                },
                JobTiming {
                    brackets: [Some([early, middle]); 2],
                    ..simultaneous(late)
                },
                staggered(early)?,
                deferred(early)?,
            ] {
                sink.clear();
                let result: Result<(), SetupFailure> = write(
                    Some(Ok(())),
                    [ProtectedReceiptAdmission::SourceScaleUnknown; 2],
                    &history,
                    || Ok(fixture_legs()),
                    || &mut sink,
                );
                assert!(result.is_ok());
                assert_eq!(sink, expected.as_bytes());
            }
            // Sequential sockets may reuse the port. Keep the original rows
            // for diagnostics even though the separate bench reader refuses reuse.
            let mut reused: Vec<u8> = Vec::new();
            let result: Result<(), SetupFailure> = write(
                Some(Ok(())),
                [ProtectedReceiptAdmission::SourceScaleUnknown; 2],
                &staggered(early)?,
                || {
                    let [first, mut successor]: [Leg; 2] = fixture_legs();
                    successor.ports.0 = first.ports.0;
                    Ok([first, successor])
                },
                || &mut reused,
            );
            assert!(result.is_ok());
            assert_eq!(
                reused,
                expected
                    .replace("client_port=2 ", "client_port=1 ")
                    .as_bytes()
            );
            #[cfg(not(windows))]
            if std::env::var_os("NEVROTICK_TIMING_FIXTURE").is_some() {
                let mut output: std::fs::File =
                    std::fs::File::create_new("/work/timing-writer-stdout.txt")?;
                std::io::Write::write_all(&mut output, &sink)?;
            }
            Ok(())
        }
    }
}

/// Check the sole unmapped receipt and its charges.
/// # Errors
/// Refuse chronology errors, publication or failed output.
fn check_single_report(
    report: &ManagedProtectedReport,
    expected: &Configuration,
    peer: SocketAddr,
) -> Result<ExitCode, SetupFailure> {
    let ManagedProtectedTerminal::Ordinary(receipt) = report.terminal() else {
        return Err(ManagedSuccessorHistory);
    };
    let [send, ..]: [SoftwareClock; 3] = receipt.application_clock_captures();
    if report.plan() != ManagedProtectedPlan::OneAuthenticatedExchange
        || !report.configuration().same_configuration(expected)
        || report.first().is_some()
        || report.first_nak_at().is_some()
        || report.evidence().is_some()
        || report.power_unregistration_error().is_some()
        || report.check_timing_observations().is_err()
        || (report.attempted_sends(), report.fully_submitted_sends()) != (1, 1)
        || report.remaining_driver_work() > 61
        || report.remaining_association_work() != Some((31, 31, 130_932))
        || !paired_receipt_matches(receipt, expected, peer)
        || receipt.initial_cookie_population() != (1, 12)
        || receipt.admission() != ProtectedReceiptAdmission::MappingUnavailable
        || receipt.age_at_join().is_none()
        || receipt.native_capture_span().is_err()
        || receipt
            .full_authentication_bracket()
            .is_none_or(|[start, end]| start > end || end > send.monotonic())
    {
        return Err(ManagedSuccessorHistory);
    }
    let original_native: &str = if receipt.original_native_observed() {
        "complete"
    } else {
        "unavailable"
    };
    writeln!(
        io::stderr().lock(),
        "scope=managed-protected-single-native attempted_sends=1 fully_submitted_sends=1 \
         original_native={original_native} measurement=mapping-unavailable history_rows=0 \
         eligible=0 fresh_sync=0 observer_close_error=none"
    )
    .map_err(|_| PeerWitness)?;
    Ok(ExitCode::SUCCESS)
}

impl From<CadenceRefusal> for SetupFailure {
    /// Keep policy and clock failures in the fixed schedule diagnostic.
    fn from(_: CadenceRefusal) -> Self {
        Self::ManagedCadence
    }
}

impl From<SourcePolicyError> for SetupFailure {
    /// Do not expose policy details in a fixture setup refusal.
    fn from(_: SourcePolicyError) -> Self {
        Self::ManagedPolicy
    }
}

/// Install the fixture and recover its first claim even after replacement.
/// # Errors
/// Reject failed activation, loss or replay.
fn scheduled_outcome(
    source: &SourceHandle,
    expected: &Configuration,
    start: Instant,
    cutoff: Instant,
    plan: Option<CadencePlan>,
    trigger: impl FnOnce(
        &mut Driver<'_>,
        &mut CadenceClock,
        &mut Issuer,
        &CadenceUpdate,
    ) -> Result<(CadenceTrigger, Option<ClaimReceipt>), SetupFailure>,
) -> Result<Round, SetupFailure> {
    let period: Duration = if matches!(plan, Some(Period)) {
        GRID
    } else {
        Duration::from_secs(120)
    };
    let due: Instant = if matches!(plan, Some(Request)) {
        start.checked_add(GRID).ok_or(ManagedDeadline)?
    } else {
        start
    };
    let mut clock: CadenceClock = CadenceClock::new(NonZeroU64::MIN, start);
    let mut issuer: Issuer = Issuer::isolated();
    let controls: ControlSchedule = ControlSchedule::new(None, None).map_err(|_| ManagedCadence)?;
    let mut driver: Driver<'_> = Driver::new(&mut issuer, &clock, source, expected, &controls)?;
    let timing: CadenceTiming = CadenceTiming::new(&clock, period, due, cutoff)?;
    let update: CadenceUpdate = issuer.issue(&clock, None, NonZeroU64::MIN, timing)?;
    driver.observe(&issuer.observe(&update, CadenceEvidence::Saved)?, &clock)?;
    let (installed, prior): (CadenceStatus, Option<ClaimReceipt>) =
        driver.activate(&update, &clock)?.into_parts();
    if prior.is_some()
        || installed.claimed
        || installed.installed != Some(NonZeroU64::MIN)
        || installed.interval != Some(period)
        || installed.due != Some(due)
        || installed.cutoff != Some(cutoff)
    {
        return Err(ManagedCadence);
    }
    let (claim, previous): (CadenceTrigger, Option<ClaimReceipt>) =
        trigger(&mut driver, &mut clock, &mut issuer, &update)?;
    if claim != CadenceTrigger::Claimed
        || (previous.is_none() && !driver.readback(&update, &clock)?.claimed)
    {
        return Err(ManagedCadence);
    }
    let receipt: ClaimReceipt = previous
        .or_else(|| driver.take_round_receipt())
        .ok_or(ManagedCadence)?;
    if !receipt.matches_claim(update.claim_identity())
        || !receipt.matches_frame(&clock.frame_identity())
        || receipt.revision() != NonZeroU64::MIN
        || receipt.due() != due
        || receipt.claim_reading() != start
        || receipt.cutoff() != cutoff
        || driver.take_round_receipt().is_some()
    {
        return Err(ManagedCadence);
    }
    Ok(receipt.into_outcome())
}

/// Check cleanup before other refusals.
/// # Errors
/// Keep the first close and either job's Stop failure.
fn cadence_cleanup(outcomes: [Option<&Round>; 2]) -> Result<(), SetupFailure> {
    let mut close: bool = false;
    let mut stop: Option<bool> = None;
    for outcome in outcomes.into_iter().flatten() {
        let Round::ProtectedSeries(result) = outcome else {
            continue;
        };
        let failure: &ProbeFailure = match result.as_ref() {
            Err(error) => error,
            Ok(report) => {
                close |= report.power_unregistration_error().is_some();
                let ManagedProtectedTerminal::Refused(error) = report.terminal() else {
                    continue;
                };
                error
            }
        };
        close |= failure.power_unregistration_error().is_some();
        stop = Some(stop.unwrap_or(false) || failure.power_stop_failed());
    }
    SetupFailure::cadence_completion(stop, close)
}

/// Consume only a normally retired series.
/// # Errors
/// Preserve worker, terminal and independent unregistration refusals.
fn cadence_report(outcome: Round) -> Result<Series, SetupFailure> {
    cadence_cleanup([Some(&outcome), None])?;
    let Round::ProtectedSeries(result) = outcome else {
        return Err(ManagedCadence);
    };
    (*result).map_err(|_| ManagedCadence)
}

/// Recover both spent outcomes before validating the second claim.
/// # Errors
/// Preserve cleanup failure even on refusal or a missing receipt.
fn take_pair(
    driver: &mut Driver<'_>,
    change: CadenceChange,
) -> Result<(CadenceStatus, ClaimReceipt, ClaimReceipt), SetupFailure> {
    let CadenceChange::Activated {
        activation,
        trigger,
    } = change
    else {
        if let Some(first) = driver.take_round_receipt() {
            drop(cadence_report(first.into_outcome())?);
        }
        return Err(ManagedCadence);
    };
    let identity: CadenceClaimIdentity = activation.claim_identity().clone();
    let (status, first): (CadenceStatus, Option<ClaimReceipt>) = activation.into_parts();
    let receipt: Option<ClaimReceipt> = driver.take_round_receipt();
    cadence_cleanup([
        first.as_ref().map(ClaimReceipt::outcome),
        receipt.as_ref().map(ClaimReceipt::outcome),
    ])?;
    let receipt: ClaimReceipt = receipt.ok_or(ManagedCadence)?;
    if trigger != CadenceTrigger::Claimed || status.claimed || !receipt.matches_claim(&identity) {
        return Err(ManagedCadence);
    }
    Ok((status, first.ok_or(ManagedCadence)?, receipt))
}

/// Authorize one more triplet after join and check both retirements.
/// # Errors
/// Reject lost claims, late decisions, unordered TLS or failed cleanup.
fn paired_series(
    driver: &mut Driver<'_>,
    clock: &mut CadenceClock,
    (issuer, original): (&mut Issuer, &CadenceUpdate),
    authority: &Authority,
    pair: CadencePlan,
    window: std::ops::Range<Instant>,
) -> Result<(ClaimReceipt, Series, Instant), SetupFailure> {
    let cutoff: Instant = window.end;
    let tick: Instant = window.start.checked_add(GRID).ok_or(ManagedDeadline)?;
    let approval: std::cell::OnceCell<Instant> = std::cell::OnceCell::new();
    let approve = || -> Result<(), CadenceRefusal> {
        let now: Instant = Instant::now();
        if matches!(pair, Period | Request) && now >= tick {
            return Err(CadenceRefusal::Timing);
        }
        approval
            .set(now)
            .map_err(|_: Instant| CadenceRefusal::Observation)
    };
    let (revision, period): (NonZeroU64, Duration) = match pair {
        Change => (
            NonZeroU64::MIN.checked_add(1).ok_or(ManagedCadence)?,
            Duration::from_secs(180),
        ),
        Period => (NonZeroU64::MIN, GRID),
        Request => (NonZeroU64::MIN, Duration::from_secs(120)),
    };
    let update: std::cell::OnceCell<(CadenceUpdate, Instant)> = std::cell::OnceCell::new();
    let change: CadenceChange = match pair {
        Request => driver.request_nts_protected_check(clock, authority, issuer, original, approve),
        Period => driver.trigger_nts_protected_next_period(clock, authority, || {
            approve()?;
            Ok((&*issuer, original))
        }),
        Change => {
            driver.trigger_nts_protected_change_at_due(clock, authority, |at: &mut CadenceClock| {
                approve()?;
                let now: Instant = *approval.get().ok_or(CadenceRefusal::Timing)?;
                at.advance_to(now)?;
                let due: Instant = now
                    .checked_add(Duration::from_millis(100))
                    .ok_or(CadenceRefusal::Timing)?;
                let timing: CadenceTiming = CadenceTiming::new(at, period, due, cutoff)?;
                update
                    .set((
                        issuer.issue(at, Some(NonZeroU64::MIN), revision, timing)?,
                        due,
                    ))
                    .map_err(|_| CadenceRefusal::PendingUpdate)?;
                let (saved, _): &(CadenceUpdate, Instant) =
                    update.get().ok_or(CadenceRefusal::Observation)?;
                Ok((saved, issuer.observe(saved, CadenceEvidence::Saved)?))
            })
        }
    };
    let (status, first, receipt): (CadenceStatus, ClaimReceipt, ClaimReceipt) =
        take_pair(driver, change)?;
    let (current, due): (&CadenceUpdate, Instant) = match (pair, update.get()) {
        (Change, Some((saved, at))) => (saved, *at),
        (Period | Request, None) => (original, tick),
        _ => return Err(ManagedCadence),
    };
    let claimed: Instant = receipt.claim_reading();
    if status.installed != Some(revision)
        || status.interval != Some(period)
        || status.due != Some(due)
        || status.cutoff != Some(cutoff)
        || receipt.due() != due
        || claimed < due
        || claimed >= cutoff
        || receipt.cutoff() != cutoff
        || receipt.revision() != revision
        || !receipt.matches_frame(&clock.frame_identity())
        || receipt.matches_claim(original.claim_identity())
        || (matches!(pair, Change) && !receipt.matches_claim(current.claim_identity()))
        || !driver.readback(current, clock)?.claimed
    {
        return Err(ManagedCadence);
    }
    let series: Series = cadence_report(receipt.into_outcome())?;
    let [opening, _]: [Instant; 2] = series
        .first()
        .and_then(Receipt::full_authentication_bracket)
        .ok_or(ManagedCadence)?;
    if opening < claimed {
        return Err(ManagedCadence);
    }
    Ok((first, series, approval.into_inner().ok_or(ManagedCadence)?))
}

/// Check one or two series on the installed peer.
/// # Errors
/// Reject loss, replacement, mapping, disorder or output failure.
fn managed_cadence(
    authority: &Authority,
    source: &SourceHandle,
    roster: &[Configuration],
    peer: SocketAddr,
    pair: Option<CadencePlan>,
) -> Result<ExitCode, SetupFailure> {
    let (anchor, expected): (&Configuration, &Configuration) = match roster {
        [only] => (only, only),
        [first, next] if pair.is_none() => (first, next),
        _ => return Err(ManagedPolicy),
    };
    let start: Instant = Instant::now();
    let window: Duration = if pair.is_some() {
        PAIR_WINDOW
    } else {
        Duration::from_secs(15)
    };
    let cutoff: Instant = start.checked_add(window).ok_or(ManagedDeadline)?;
    let mut approval: Option<Instant> = None;
    let mut next: Option<Series> = None;
    let outcome: Round = scheduled_outcome(
        source,
        anchor,
        start,
        cutoff,
        pair,
        |driver: &mut Driver<'_>,
         clock: &mut CadenceClock,
         issuer: &mut Issuer,
         original: &CadenceUpdate| {
            if let Some(kind) = pair {
                let (receipt, job, at): (ClaimReceipt, Series, Instant) = paired_series(
                    driver,
                    clock,
                    (issuer, original),
                    authority,
                    kind,
                    start..cutoff,
                )?;
                next = Some(job);
                approval = Some(at);
                return Ok((CadenceTrigger::Claimed, Some(receipt)));
            }
            let claim: CadenceTrigger = if roster.len() == 2 {
                driver.trigger_nts_protected_maintenance(clock, authority, roster, expected)
            } else {
                driver.trigger_nts_protected_series(clock, authority)
            };
            Ok((claim, None))
        },
    )?;
    let first: Series = cadence_report(outcome)?;
    check_ordered_series(
        std::iter::once(&first)
            .chain(&next)
            .map(|job: &Series| ((job, expected), peer)),
        start,
        cutoff,
        approval,
    )
    .map_err(|_| ManagedCadence)?;
    let summary: &str = match pair {
        Some(Change) => {
            "scope=managed-protected-change claims=2 authenticated_replies=6 \
            measurement=mapping-unavailable history_rows=0 eligible=0 fresh_sync=0 observer_close_error=none"
        }
        Some(Period) => {
            "scope=managed-protected-period claims=2 authenticated_replies=6 \
            measurement=mapping-unavailable history_rows=0 eligible=0 fresh_sync=0 observer_close_error=none"
        }
        Some(Request) => {
            "scope=managed-protected-request claims=2 authenticated_replies=6 \
            measurement=mapping-unavailable history_rows=0 eligible=0 fresh_sync=0 observer_close_error=none"
        }
        None if roster.len() == 2 => {
            "scope=managed-protected-maintenance position=2 authenticated_replies=3 \
            measurement=mapping-unavailable eligible=0 fresh_sync=0 observer_close_error=none"
        }
        None => {
            "scope=managed-protected-cadence claimed=1 authenticated_replies=3 \
            measurement=mapping-unavailable history_rows=0 eligible=0 fresh_sync=0 observer_close_error=none"
        }
    };
    writeln!(io::stderr().lock(), "{summary}").map_err(|_| PeerWitness)?;
    Ok(ExitCode::SUCCESS)
}

/// Run the chosen loopback request once.
/// # Errors
/// Preserve setup, completion and timing failures.
fn managed_protected(witness: ManagedWitness) -> Result<ExitCode, SetupFailure> {
    let ke_peer: SocketAddr = successor_peer(SUCCESSOR_KE_PEER)?;
    let udp_peer: SocketAddr = successor_peer(SUCCESSOR_UDP_PEER)?;
    let (mut authority, source, addresses, target): (
        Authority,
        SourceHandle,
        SourceAddressSet,
        KePreviewTarget,
    ) = managed_definition_inputs(ke_peer, udp_peer, SUCCESSOR_TLS_IDENTITY, 2, 1, None)?;
    let alias: SourceHandle = authority.source(1)?;
    let mut expected: Configuration =
        authority.install_ke_preview_configuration(&source, addresses, target)?;
    let plan: ManagedProtectedPlan = match witness {
        ManagedWitness::Cadence(pair) => {
            declare_loopback_utc(&mut authority, &mut expected, None)?;
            return managed_cadence(
                &authority,
                &source,
                std::slice::from_ref(&expected),
                udp_peer,
                pair,
            );
        }
        ManagedWitness::Single => {
            declare_loopback_utc(&mut authority, &mut expected, None)?;
            ManagedProtectedPlan::OneAuthenticatedExchange
        }
        ManagedWitness::Summary | ManagedWitness::Timing => {
            ManagedProtectedPlan::OneAuthenticatedSuccessor
        }
    };
    let outcome: Result<ManagedProtectedReport, ProbeFailure> =
        authority.invoke_nts_protected(&expected, plan);
    if matches!(witness, ManagedWitness::Single) {
        let report: &ManagedProtectedReport =
            outcome.as_ref().map_err(|_| ManagedSuccessorHistory)?;
        return check_single_report(report, &expected, udp_peer);
    }
    let code: ExitCode = match outcome.as_ref() {
        Ok(report) => {
            check_successor_report(report, &expected)?;
            if let ManagedProtectedTerminal::Restriction(restriction) = report.terminal() {
                check_successor_restriction(restriction, &source, &alias, udp_peer)?;
            }
            ExitCode::SUCCESS
        }
        Err(failure) => {
            check_successor_failure(failure, &expected)?;
            ExitCode::from(124)
        }
    };
    write_successor_report(&mut io::stderr().lock(), outcome.as_ref()).map_err(|_| PeerWitness)?;
    if matches!(witness, ManagedWitness::Timing) {
        let report: &ManagedProtectedReport =
            outcome.as_ref().map_err(|_| ManagedSuccessorTiming)?;
        write_successor_timing(report, udp_peer)?;
    }
    Ok(code)
}

/// Original receipts and the common processing endpoint verified on one job.
struct CheckedPairJob<'a> {
    /// Original first and successor receipts in send order.
    receipts: [&'a Receipt; 2],
    /// The successor's guarded read, including processing after commit.
    joined_at: Instant,
}

impl CheckedPairJob<'_> {
    /// Both original receive times plus their ages must reach the pair's
    /// final guarded read. Overflow or a different endpoint fails the check.
    fn receive_ages_end_at(&self, ages: [Duration; 2], pair_join: Instant) -> bool {
        let [initial, successor]: [&Receipt; 2] = self.receipts;
        let [initial_age, successor_age]: [Duration; 2] = ages;
        initial.received_at().checked_add(initial_age) == Some(pair_join)
            && successor.received_at().checked_add(successor_age) == Some(pair_join)
    }
}

/// Check one fixed peer's original TLS provenance, endpoints, request and reply.
/// Matching these historical facts never supplies a time mapping.
fn paired_receipt_matches(
    receipt: &Receipt,
    expected: &Configuration,
    expected_peer: SocketAddr,
) -> bool {
    receipt.certificate_time_provenance() == CertificateTimeProvenance::WindowsLaboratoryLocalWall
        && receipt.packet_bytes() == 252
        && receipt.leap_indicator() == 0
        && receipt.peer_endpoint() == expected_peer
        && receipt.local_endpoint().ip().is_loopback()
        && receipt.local_endpoint().port() != 0
        && successor_receipt_matches(receipt, expected)
}

/// Check a job's two receipts and charges.
/// # Errors
/// Reject wrong identity, NAK, work or timing. TLS must follow any prior
/// join and both receive ages must end at one guarded read.
fn checked_pair_receipts<'a>(
    report: &'a ManagedProtectedReport,
    expected: &Configuration,
    expected_peer: SocketAddr,
    previous_join: Option<Instant>,
) -> Result<CheckedPairJob<'a>, SetupFailure> {
    report
        .check_timing_observations()
        .map_err(|_| ManagedPairOrder)?;
    let ([first, successor], timing): ([&Receipt; 2], timing_rows::JobTiming) =
        timing_rows::JobTiming::from_report(report, previous_join).ok_or(ManagedPairOutcome)?;
    if !first.same_invocation(successor)
        || !first.same_ke_association(successor)
        || first.same_exchange(successor)
        || report.first_nak_at().is_some()
        || report.power_unregistration_error().is_some()
        || (report.attempted_sends(), report.fully_submitted_sends()) != (2, 2)
        || report.remaining_driver_work() > 58
        || report.remaining_association_work() != Some((30, 30, 130_792))
        || [first, successor]
            .into_iter()
            .any(|receipt: &Receipt| !paired_receipt_matches(receipt, expected, expected_peer))
    {
        return Err(ManagedPairOutcome);
    }
    let joined_at: Instant = timing.joined_at().ok_or(ManagedPairOrder)?;
    Ok(CheckedPairJob {
        receipts: [first, successor],
        joined_at,
    })
}

/// Require the original commit before the following pre-send observation.
fn pair_receipt_precedes(prior: &Receipt, next: &Receipt) -> bool {
    let [next_start, ..]: [SoftwareClock; 3] = next.application_clock_captures();
    prior.committed_at() <= next_start.monotonic()
}

/// One policy owner and its two ordered loopback definitions and UDP endpoints.
struct ManagedSources {
    /// The only authority allowed to update these definitions.
    authority: Authority,
    /// Both issued revisions in installation order.
    expected: [Configuration; 2],
    /// The distinct addresses the launch owner prescribed for these revisions.
    peers: [SocketAddr; 2],
}

/// Install distinct loopback peers with unknown scale and explicit grouping.
/// # Errors
/// Refuse invalid endpoints or policy before acquisition.
fn managed_sources(operator: Option<DeclaredOperator>) -> Result<ManagedSources, SetupFailure> {
    let first_ke: SocketAddr = successor_peer(SUCCESSOR_KE_PEER)?;
    let first_udp: SocketAddr = successor_peer(SUCCESSOR_UDP_PEER)?;
    let second_ke: SocketAddr = successor_peer(PAIR_SECOND_KE_PEER)?;
    let second_udp: SocketAddr = successor_peer(PAIR_SECOND_UDP_PEER)?;
    if first_ke == second_ke || first_udp == second_udp {
        return Err(ManagedSuccessorPeers);
    }

    let (mut authority, first, addresses, target): (
        Authority,
        SourceHandle,
        SourceAddressSet,
        KePreviewTarget,
    ) = managed_definition_inputs(first_ke, first_udp, SUCCESSOR_TLS_IDENTITY, 2, 2, operator)?;
    let first_expected: Configuration =
        authority.install_ke_preview_configuration(&first, addresses, target)?;
    let second: SourceHandle = authority.source(1)?;
    let second_addresses: SourceAddressSet = SourceAddressSet::new(&[second_udp])?;
    let second_target: KePreviewTarget =
        KePreviewTarget::for_catalogue(second_ke, SUCCESSOR_TLS_IDENTITY, operator)
            .map_err(|_| ManagedPolicy)?;
    let second_expected: Configuration =
        authority.install_ke_preview_configuration(&second, second_addresses, second_target)?;
    Ok(ManagedSources {
        authority,
        expected: [first_expected, second_expected],
        peers: [first_udp, second_udp],
    })
}

/// Run both sources under one cutoff.
/// # Errors
/// Require matching endpoints, captures, joined ages and observer close.
fn managed_protected_pair() -> Result<ExitCode, SetupFailure> {
    let ManagedSources {
        authority,
        expected: [first_expected, second_expected],
        peers: [first_udp, second_udp],
    } = managed_sources(None)?;
    let cutoff: Instant = Instant::now()
        .checked_add(PAIR_WINDOW)
        .ok_or(ManagedDeadline)?;
    let pair: ManagedProtectedPairReport = authority
        .invoke_nts_protected_pair_before(&first_expected, &second_expected, cutoff)
        .map_err(|_| ManagedPairOutcome)?;
    let second_report: &ManagedProtectedReport = pair
        .second()
        .ok_or(ManagedPairOutcome)?
        .map_err(|_| ManagedPairOutcome)?;
    let first_job: CheckedPairJob<'_> =
        checked_pair_receipts(pair.first(), &first_expected, first_udp, None)?;
    let second_job: CheckedPairJob<'_> = checked_pair_receipts(
        second_report,
        &second_expected,
        second_udp,
        Some(first_job.joined_at),
    )?;
    let [first_initial, first_terminal]: [&Receipt; 2] = first_job.receipts;
    let [second_initial, _]: [&Receipt; 2] = second_job.receipts;
    let [second_start, ..]: [SoftwareClock; 3] = second_initial.application_clock_captures();

    let references: [[ExperimentalReferenceNs; 2]; 2] = pair
        .nominal_references()
        .map_err(|_| ManagedPairOrder)?
        .ok_or(ManagedPairOrder)?;
    if pair.power_observation_between_jobs() != Some(ManagedPowerObservation::NoEventObserved)
        || pair.native_capture_order() != Some(Ok(()))
        || pair.clock_observations_between_jobs() != Some(Ok(()))
        || first_initial.same_invocation(second_initial)
        || first_initial.same_ke_association(second_initial)
        || first_job.joined_at >= cutoff
        || second_job.joined_at >= cutoff
        || first_job.joined_at > second_start.monotonic()
        || !pair_receipt_precedes(first_terminal, second_initial)
        || !references
            .into_iter()
            .flatten()
            .map(|reference: ExperimentalReferenceNs| {
                (
                    reference.whole_nanoseconds(),
                    reference.has_half_nanosecond(),
                )
            })
            .is_sorted()
    {
        return Err(ManagedPairOrder);
    }
    let [first_ages, second_ages]: [[Duration; 2]; 2] =
        pair.receive_ages_at_pair_join().ok_or(ManagedPairOrder)?;
    if !first_job.receive_ages_end_at(first_ages, second_job.joined_at)
        || !second_job.receive_ages_end_at(second_ages, second_job.joined_at)
    {
        return Err(ManagedPairOrder);
    }
    if pair.power_unregistration_error().is_some() {
        return Err(SetupFailure::ManagedPairClose);
    }
    writeln!(
        io::stderr().lock(),
        "scope=managed-protected-pair-native measurement=mapping-unavailable eligible=0 fresh_sync=0 \
         jobs=2 configuration=original receipt_order=valid authenticated=1 attempted_sends=4 \
         fully_submitted_sends=4 observer_close_error=none"
    )
    .map_err(|_| PeerWitness)?;
    Ok(ExitCode::SUCCESS)
}

/// Borrow one unmapped triplet with its exact charges.
/// # Errors
/// Distinguish close failure from a missing receipt.
fn catalogue_receipts<'a>(
    job: &'a Series,
    expected: &Configuration,
) -> Result<[&'a Receipt; 3], SetupFailure> {
    if job.power_unregistration_error().is_some() {
        return Err(SetupFailure::ManagedCatalogueClose);
    }
    let (Some(first), Some(middle), ManagedProtectedTerminal::Ordinary(last)) =
        (job.first(), job.middle(), job.terminal())
    else {
        return Err(ManagedCatalogue);
    };
    if !job.configuration().same_configuration(expected)
        || expected.declared_scale() != SourceScale::UnsmearedUtc
        || job.configuration().declared_operator() != expected.declared_operator()
        || job.power_observation() != Some(ManagedPowerObservation::NoEventObserved)
        || job.evidence().is_some()
        || job.unmeasured_admission().is_some()
        || job.first_nak_at().is_some()
        || !matches!(job.driver_work(), (3, 3, 0..=55))
        || job.remaining_association_work() != Some((29, 29, 130_652))
        || first.same_exchange(middle)
        || middle.same_exchange(last)
        || first.same_exchange(last)
    {
        return Err(ManagedCatalogue);
    }
    Ok([first, middle, last])
}

/// Preserve the primary empty-pass refusal and its own cleanup facts.
fn catalogue_interruption(failure: &ProbeFailure) -> SetupFailure {
    SetupFailure::ManagedCatalogueInterrupted {
        stop_failed: failure.power_stop_failed(),
        close_failed: failure.power_unregistration_error().is_some(),
    }
}

/// Inspect pass and terminal refusals before shared cleanup.
/// # Errors
/// Reject partial jobs, idle events, close failure or decision effects.
fn check_catalogue_completion<const PASSES: usize>(
    reports: [Option<&Catalogue>; PASSES],
) -> Result<(), SetupFailure> {
    let mut close_failed: bool = false;
    let interrupted: [Option<bool>; PASSES] =
        reports.map(|report: Option<&Catalogue>| -> Option<bool> {
            let report: &Catalogue = report?;
            close_failed |= report.power_unregistration_error().is_some();
            close_failed |= report
                .series()
                .iter()
                .any(|job: &Series| -> bool { job.power_unregistration_error().is_some() });
            let mut stop: Option<bool> = None;
            let mut observe = |failure: &ProbeFailure| {
                close_failed |= failure.power_unregistration_error().is_some();
                stop = Some(stop.unwrap_or(false) || failure.power_stop_failed());
            };
            if let Some(failure) = report.interruption() {
                observe(failure);
            }
            for job in report.series() {
                if let ManagedProtectedTerminal::Refused(failure) = job.terminal() {
                    observe(failure);
                }
            }
            stop
        });
    let lengths: [Option<usize>; PASSES] =
        reports.map(|report: Option<&Catalogue>| -> Option<usize> { Some(report?.series().len()) });
    SetupFailure::catalogue_completion(lengths, interrupted, close_failed)?;
    for report in reports.into_iter().flatten() {
        if report.population() != 2
            || report.idle_interruption().is_some()
            || report.operator_members().is_some()
            || report.initial_principal().is_some()
            || report.combined_estimate().is_some()
        {
            return Err(ManagedCatalogue);
        }
    }
    Ok(())
}

/// Check new handshakes and ordered captures across passes.
/// # Errors
/// Reject interruption, identity, timing or cleanup failures.
fn check_catalogue<const PASSES: usize>(
    reports: [Option<&Catalogue>; PASSES],
    sources: &ManagedSources,
    start: Instant,
    cutoff: Instant,
) -> Result<Instant, SetupFailure> {
    check_catalogue_completion(reports)?;
    let jobs = reports
        .into_iter()
        .flatten()
        .flat_map(|report: &Catalogue| {
            report
                .series()
                .iter()
                .zip(&sources.expected)
                .zip(sources.peers)
        });
    check_ordered_series(jobs, start, cutoff, None)
}

/// Check native order and charges on original unmapped jobs.
/// # Errors
/// Reject wrong counts, substitutions or inconsistent reads.
fn check_ordered_series<'a>(
    jobs: impl Iterator<Item = ((&'a Series, &'a Configuration), SocketAddr)>,
    start: Instant,
    cutoff: Instant,
    approval: Option<Instant>,
) -> Result<Instant, SetupFailure> {
    let mut floor: Instant = start;
    let mut previous: Option<&Receipt> = None;
    let mut prior_span: Option<ProtectedNativeCaptureSpan> = None;
    let mut originals: [Option<&Receipt>; 4] = [None; 4];
    for (index, ((job, expected), peer)) in jobs.enumerate() {
        let receipts: [&Receipt; 3] = catalogue_receipts(job, expected)?;
        let [first, _, last]: [&Receipt; 3] = receipts;
        let [opening, authenticated]: [Instant; 2] = first
            .full_authentication_bracket()
            .ok_or(ManagedCatalogue)?;
        if opening < floor
            || opening > authenticated
            || originals.iter().flatten().any(|prior: &&Receipt| -> bool {
                prior.same_invocation(first) || prior.same_ke_association(first)
            })
        {
            return Err(ManagedCatalogue);
        }
        *originals.get_mut(index).ok_or(ManagedCatalogue)? = Some(first);
        floor = last.committed_at();
        for receipt in receipts {
            let [before_send, ..]: [SoftwareClock; 3] = receipt.application_clock_captures();
            let span: ProtectedNativeCaptureSpan = receipt
                .native_capture_span()
                .map_err(|_| ManagedCatalogue)?;
            if !paired_receipt_matches(receipt, expected, peer)
                || receipt.initial_cookie_population() != (1, 12)
                || receipt.peer_stratum() != 2
                || receipt.peer_root_delay_bits() != 0
                || receipt.peer_root_dispersion_bits() != 0
                || receipt.peer_precision_exponent() != 0
                || !first.same_invocation(receipt)
                || !first.same_ke_association(receipt)
                || receipt.full_authentication_bracket() != Some([opening, authenticated])
                || authenticated > before_send.monotonic()
                || previous.is_some_and(|prior: &Receipt| !pair_receipt_precedes(prior, receipt))
                || prior_span
                    .as_ref()
                    .is_some_and(|prior: &ProtectedNativeCaptureSpan| {
                        prior.frequency_hz() != span.frequency_hz()
                            || prior.qpc_bounds()[1] > span.qpc_bounds()[0]
                            || prior.captures()[2].filetime_100ns()
                                > span.captures()[0].filetime_100ns()
                    })
            {
                return Err(ManagedCatalogue);
            }
            floor = timing_rows::series_read(
                job.native_acquisition_order(),
                receipt.admission(),
                [receipt.received_at(), receipt.committed_at()],
                receipt.age_at_join(),
                receipt.acceptance_to_join_delay(),
                floor,
                cutoff,
            )
            .ok_or(ManagedCatalogue)?;
            previous = Some(receipt);
            prior_span = Some(span);
        }
        if index == 0 && approval.is_some_and(|at: Instant| floor > at) {
            return Err(ManagedCatalogue);
        }
    }
    previous.map(|_| floor).ok_or(ManagedCatalogue)
}

/// Classify a checked and retired pass.
/// # Errors
/// Unknown availability alone cannot establish a mapping refusal.
fn catalogue_outcome(
    request: CatalogueRequest,
    report: &Catalogue,
) -> Result<&'static str, SetupFailure> {
    match (request, report.quorum_status(), report.operator_decision()) {
        (Collect, None, None) => Ok("unrequested"),
        (
            Quorum | Refresh | RefreshNow,
            Some((minimum, ProtectedAgreementKind::AvailabilityUnknown)),
            Some(Err(ProtectedHistoryError::MappingUnavailable)),
        ) if minimum.value() == 2 => Ok(if matches!(request, RefreshNow) {
            "2 agreement=availability-unknown refresh=blocked request=early"
        } else if matches!(request, Refresh) {
            "2 agreement=availability-unknown refresh=blocked"
        } else {
            "2 agreement=availability-unknown"
        }),
        _ => Err(ManagedCatalogue),
    }
}

/// Declare lab UTC without changing operator or granting timing authority.
/// # Errors
/// Reject a stale or inconsistent replacement.
fn declare_loopback_utc(
    authority: &mut Authority,
    original: &mut Configuration,
    operator: Option<DeclaredOperator>,
) -> Result<(), SetupFailure> {
    let replacement: Configuration =
        authority.replace_source_scale(original, SourceScale::UnsmearedUtc)?;
    if original.same_configuration(&replacement) {
        return Err(ManagedStale);
    }
    if replacement.declared_operator() != operator
        || replacement.declared_scale() != SourceScale::UnsmearedUtc
    {
        return Err(ManagedPolicy);
    }
    *original = replacement;
    Ok(())
}

/// Install both loopback positions and operator groups.
/// # Errors
/// Reject bad setup or changed scale.
fn catalogue_sources(operator: Option<DeclaredOperator>) -> Result<ManagedSources, SetupFailure> {
    let mut sources: ManagedSources = managed_sources(operator)?;
    for original in &mut sources.expected {
        declare_loopback_utc(&mut sources.authority, original, operator)?;
    }
    Ok(sources)
}

/// Fixed renewal settings for both triggers.
/// # Errors
/// Reject invalid weights or distance.
fn refresh_limits() -> Result<
    (
        FixtureConditionedCombinationParameters,
        FixtureRootDistanceLimit,
    ),
    SetupFailure,
> {
    let rank: FixturePrincipalParameters =
        FixturePrincipalParameters::new(1.0, 1.0).map_err(|_| ManagedPolicy)?;
    let filter: FixtureCombinationParameters =
        FixtureCombinationParameters::new(2.0, 0.0).map_err(|_| ManagedPolicy)?;
    Ok((
        FixtureConditionedCombinationParameters::new(rank, filter, 1.0)
            .map_err(|_| ManagedPolicy)?,
        FixtureRootDistanceLimit::new(1.0).map_err(|_| ManagedPolicy)?,
    ))
}

/// Collect the two fixed three-reply jobs through one acquisition owner.
///
/// # Errors
/// Preserve setup, original catalogue and output refusals. Do not retry.
fn managed_protected_catalogue(request: CatalogueRequest) -> Result<ExitCode, SetupFailure> {
    let operator: Option<DeclaredOperator> = match request {
        Collect => None,
        Quorum | Refresh | RefreshNow => Some(DeclaredOperator::new(
            NonZeroU64::new(44).ok_or(ManagedPolicy)?,
        )),
    };
    let sources: ManagedSources = catalogue_sources(operator)?;
    let early: bool = matches!(request, RefreshNow);
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(PAIR_WINDOW).ok_or(ManagedDeadline)?;
    let authority: &Authority = &sources.authority;
    let expected: &[Configuration] = &sources.expected;
    let refused = |e: ProbeFailure| catalogue_interruption(&e);
    let single: Catalogue;
    let pair: ManagedProtectedCataloguePairReport;
    let report: &Catalogue = if matches!(request, Collect) {
        single = authority
            .invoke_nts_protected_catalogue_before(expected, cutoff)
            .map_err(refused)?;
        &single
    } else {
        let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| ManagedDeadline)?;
        let quorum: ConfiguredQuorum = ConfiguredQuorum::new(2).map_err(|_| ManagedPolicy)?;
        let source: SourceHandle = authority.source(0)?;
        let outcome: Round = scheduled_outcome(
            &source,
            &sources.expected[0],
            start,
            cutoff,
            early.then_some(Request),
            |driver: &mut Driver<'_>,
             clock: &mut CadenceClock,
             issuer: &mut Issuer,
             update: &CadenceUpdate| {
                let claim: CadenceTrigger = match request {
                    RefreshNow => driver.request_nts_protected_refresh(
                        clock,
                        (issuer, update),
                        authority,
                        expected,
                        (horizon, quorum),
                        refresh_limits()?,
                    ),
                    Refresh => driver.trigger_nts_protected_refresh(
                        clock,
                        authority,
                        expected,
                        horizon,
                        quorum,
                        refresh_limits()?,
                    ),
                    Quorum => driver
                        .trigger_nts_protected_quorum(clock, authority, expected, horizon, quorum),
                    Collect => return Err(ManagedCatalogue),
                };
                Ok((claim, None))
            },
        )?;
        match (request, outcome) {
            (Quorum, Round::ProtectedQuorum(result)) => {
                single = (*result).map_err(refused)?;
                &single
            }
            (Refresh | RefreshNow, Round::ProtectedRefresh(result)) => {
                pair = (*result).map_err(refused)?;
                if pair.second().is_some() {
                    return Err(ManagedCatalogue);
                }
                pair.first()
            }
            _ => return Err(ManagedCadence),
        }
    };
    check_catalogue([Some(report)], &sources, start, cutoff)?;
    if early {
        let first: &Receipt = report
            .series()
            .first()
            .and_then(Series::first)
            .ok_or(ManagedCatalogue)?;
        if first.received_at() >= start.checked_add(GRID).ok_or(ManagedDeadline)? {
            return Err(ManagedDeadline);
        }
    }
    let outcome: &str = catalogue_outcome(request, report)?;
    writeln!(
        io::stderr().lock(),
        "scope=managed-protected-catalogue-native jobs=2 receipts=6 associations=2 \
         attempted_sends=6 fully_submitted_sends=6 configuration=original receipt_order=valid \
         measurement=mapping-unavailable eligible=0 quorum={outcome} fresh_sync=0 \
         observer_close_error=none"
    )
    .map_err(|_| PeerWitness)?;
    Ok(ExitCode::SUCCESS)
}

/// Check revisions one through seven after six sends per position.
/// # Errors
/// Require timely records and the one-millisecond floor.
fn check_catalogue_debits(
    sources: &ManagedSources,
    last: &Catalogue,
    processed: Instant,
    cutoff: Instant,
) -> Result<(), SetupFailure> {
    for (position, (job, peer)) in last.series().iter().zip(sources.peers).enumerate() {
        let ManagedProtectedTerminal::Ordinary(receipt) = job.terminal() else {
            return Err(ManagedCatalogue);
        };
        let [sent, ..]: [SoftwareClock; 3] = receipt.application_clock_captures();
        let interval: Duration = Duration::from_millis(1);
        let due: Instant = sent
            .monotonic_after()
            .checked_add(interval)
            .ok_or(ManagedDeadline)?;
        let snapshot: SourcePolicySnapshot = sources
            .authority
            .source(position)
            .and_then(|source: SourceHandle| source.policy_snapshot(peer))?;
        if snapshot.captured_at() < processed || snapshot.captured_at() >= cutoff {
            return Err(ManagedDeadline);
        }
        for record in [snapshot.source(), snapshot.endpoint()] {
            if record.revision() != 7
                || record.floor() != Some(due)
                || record.interval() != interval
                || record.maximum_interval() != Duration::from_millis(4)
                || record.unavailable()
                || record.refused()
            {
                return Err(ManagedPolicy);
            }
        }
    }
    Ok(())
}

/// Collect two unmapped passes without a vote or retry.
/// # Errors
/// Reject incomplete histories, interruptions or failed observer close.
fn managed_protected_catalogue_pair() -> Result<ExitCode, SetupFailure> {
    let sources: ManagedSources = catalogue_sources(None)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(PAIR_WINDOW).ok_or(ManagedDeadline)?;
    let pair: ManagedProtectedCataloguePairReport = sources
        .authority
        .invoke_nts_protected_catalogue_pair_before(&sources.expected, cutoff)
        .map_err(|failure: ProbeFailure| catalogue_interruption(&failure))?;
    let processed: Instant =
        check_catalogue([Some(pair.first()), pair.second()], &sources, start, cutoff)?;
    let second: &Catalogue = pair.second().ok_or(ManagedCatalogue)?;
    if pair.intermediate_decision(1).is_some() || pair.intermediate_members(1).is_some() {
        return Err(ManagedCatalogue);
    }
    for report in [pair.first(), second] {
        catalogue_outcome(Collect, report)?;
    }
    check_catalogue_debits(&sources, second, processed, cutoff)?;
    writeln!(
        io::stderr().lock(),
        "scope=managed-protected-catalogue-pair-native passes=2 jobs=4 receipts=12 associations=4 \
         attempted_sends=12 fully_submitted_sends=12 configuration=original receipt_order=valid \
         policy_debits=retained measurement=mapping-unavailable eligible=0 quorum=unrequested \
         fresh_sync=0 observer_close_error=none"
    )
    .map_err(|_| PeerWitness)?;
    Ok(ExitCode::SUCCESS)
}

/// Exercise the selected facade path once.
/// # Errors
/// Preserve setup and peer failures alongside Engine diagnostics.
fn run(mode: &Mode) -> Result<ExitCode, SetupFailure> {
    match mode {
        Mode::Arguments => Ok(nevrotick_engine::experimental_nts_ke_probe([
            OsString::from(PROGRAM),
        ])),
        Mode::EnteredRuntime => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .map_err(|_| SetupFailure::Runtime)?;
            let entered = runtime.enter();
            let code = nevrotick_engine::experimental_nts_ke_probe([
                OsString::from(PROGRAM),
                OsString::from("127.0.0.1:4460"),
                OsString::from("localhost"),
            ]);
            drop(entered);
            drop(runtime);
            Ok(code)
        }
        Mode::LoopbackEof => loopback_eof(),
        Mode::ManagedProtectedEof => managed_protected_eof(),
        Mode::ManagedProtected(witness) => managed_protected(*witness),
        Mode::ManagedMaintenance => {
            let pair: ManagedSources = catalogue_sources(None)?;
            let anchor: SourceHandle = pair.authority.source(0)?;
            managed_cadence(
                &pair.authority,
                &anchor,
                &pair.expected,
                pair.peers[1],
                None,
            )
        }
        Mode::ManagedProtectedPair => managed_protected_pair(),
        Mode::ManagedProtectedCataloguePair => managed_protected_catalogue_pair(),
        Mode::ManagedProtectedCatalogue(request) => managed_protected_catalogue(*request),
    }
}

/// Preserve Engine exits after the selected fixture completes.
fn main() -> ExitCode {
    match Mode::from_arguments().and_then(|mode| run(&mode)) {
        Ok(code) => code,
        Err(failure) => failure.report(),
    }
}
