// SPDX-License-Identifier: GPL-2.0-only
//! Independent configuration, actual-loopback and terminal-history controls.
//!
//! These fixtures exercise the fixed laboratory owner only. Native fixture errors
//! remain errors; no route, authenticated source, Core admission or AFD completion
//! is inferred. Later execution still requires the configured outer wall limit.

#[path = "address_round/cadence.rs"]
mod cadence;

use super::*;
use std::{
    cell::Cell,
    error::Error,
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddrV6, UdpSocket},
    sync::atomic::{AtomicBool, Ordering},
    thread::{self, JoinHandle},
};

/// Preserve actual fixture/driver failures separately from semantic assertions.
type Check<T> = Result<T, Box<dyn Error>>;

/// Independently assert a pure known-valid result before preserving its type.
/// # Errors
/// Return the original product error if the expected success was absent.
/// # Panics
/// Reject a refusal of the explicitly valid inputs named by the static fact.
fn product_ok<T, E>(result: Result<T, E>, fact: &'static str) -> Result<T, E> {
    assert!(result.is_ok(), "{fact}");
    result
}

/// Public fixed endpoint used only by effects-free configuration controls.
fn declared_peer(port: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
}

/// One checked plan with independent finite durations and no native effects.
/// # Errors
/// Preserve unexpected rejection of the valid fixed plan.
/// # Panics
/// Reject refusal of the explicitly valid configuration.
fn checked_config(peers: &[SocketAddr]) -> Result<AddressRoundConfig, AddressRoundConfigError> {
    product_ok(
        AddressRoundConfig::new(peers, Duration::from_millis(200), Duration::from_secs(2)),
        "known-valid address-round configuration was refused",
    )
}

/// Supply three literal, distinct nonzero tokens in exactly one entropy fill.
fn fixed_entropy(bytes: &mut [u8; 24]) {
    bytes[..8].fill(1);
    bytes[8..16].fill(2);
    bytes[16..].fill(3);
}

/// Build a genuine current-thread fixture runtime without hiding native failure.
/// # Errors
/// Preserve actual runtime construction and nested socket-registration causes.
/// # Panics
/// Reject a broken one-way retirement prerequisite before entering any owner loop.
fn runtime() -> io::Result<tokio::runtime::Runtime> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    crate::processing_guard_tests::require_retirement_contract(&runtime)
        .map_err(io::Error::other)?;
    Ok(runtime)
}

/// Own a real nonblocking endpoint before any driver or peer task starts.
/// IPv6 admission failure remains an environment error, never a silent pass.
/// # Errors
/// Preserve bind, nonblocking and actual-address errors.
fn bind_peer(ip: IpAddr) -> io::Result<UdpSocket> {
    let socket = UdpSocket::bind(SocketAddr::new(ip, 0))?;
    socket.set_nonblocking(true)?;
    Ok(socket)
}

/// Capture an actual native refusal while the conflicting endpoint remains owned.
/// # Errors
/// Preserve fixture setup failure or an environment that admits the second bind.
fn occupied_bind_refusal() -> io::Result<io::Error> {
    let occupied = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    match UdpSocket::bind(occupied.local_addr()?) {
        Err(error) => Ok(error),
        Ok(socket) => {
            drop(socket);
            Err(io::Error::other(
                "platform did not admit the occupied-bind error fixture",
            ))
        }
    }
}

/// A fixture's closed response choice; none changes the product's state directly.
#[derive(Clone, Copy)]
enum ReplyKind {
    /// A literal ordinary server header with matching origin and nonzero times.
    Ordinary,
    /// A matching server header whose unsynchronized leap state rejects ordinary time.
    Unsynchronized,
    /// Observe the real query while the peer sends no response.
    Silent,
    /// A literal RATE control; no address retry may evade its terminal result.
    Control,
    /// Wrong origin and wrong mode precede the valid neighboring ordinary header.
    RejectedThenOrdinary,
    /// Sixty-three wrong-mode datagrams precede the valid sixty-fourth reply.
    WrongMode63ThenOrdinary,
    /// Exactly sixty-four wrong-mode datagrams provide no valid first-address reply.
    WrongMode64,
}

/// Independently retained bytes of the actual query seen by one owned peer.
struct SeenQuery {
    /// Overflow room makes a non-header query observable without truncating it.
    bytes: [u8; 49],
    /// Actual returned length, never calculated from a product constant.
    length: usize,
    /// Actual endpoint needed only to send the corresponding fixture reply.
    source: SocketAddr,
    /// Peer-side observation time, distinct from product capture/processing time.
    received: Instant,
}

/// One bounded peer task; its owner always stops and joins it before propagation.
struct ReplyPeer {
    /// Cooperative termination avoids waiting for a request after an early refusal.
    stop: Arc<AtomicBool>,
    /// The actual task owns its socket and retains native fixture failures.
    job: Option<JoinHandle<io::Result<Option<SeenQuery>>>>,
}

impl ReplyPeer {
    /// Spawn one nonblocking peer with an independent five-second polling limit.
    /// # Errors
    /// Preserve actual thread creation failure.
    fn spawn(socket: UdpSocket, kind: ReplyKind) -> io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let task_stop = Arc::clone(&stop);
        let job = thread::Builder::new()
            .name("address-round-peer".into())
            .spawn(move || serve_once(&socket, kind, &task_stop))?;
        Ok(Self {
            stop,
            job: Some(job),
        })
    }

    /// Stop and join the actual peer before any driver or peer error escapes.
    /// # Errors
    /// Preserve native I/O failure or classify an owned fixture panic.
    fn finish(mut self) -> io::Result<Option<SeenQuery>> {
        self.stop.store(true, Ordering::Release);
        let job = self
            .job
            .take()
            .ok_or_else(|| io::Error::other("owned address-round peer was already joined"))?;
        job.join()
            .map_err(|_| io::Error::other("owned address-round peer panicked"))?
    }
}

impl Drop for ReplyPeer {
    /// Reap the independently bounded task during unwinding without replacing it.
    /// The ordinary finish method retains errors; this fallback never panics.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(job) = self.job.take() {
            match job.join() {
                Ok(Ok(_)) => {}
                Ok(Err(error)) => {
                    // Best-effort bounded diagnostics cannot replace an unwinding failure.
                    let _diagnostic = io::Write::write_fmt(
                        &mut io::stderr().lock(),
                        format_args!(
                            "ADDRESS_ROUND_PEER_DROP kind={:?} native_code={:?}\n",
                            error.kind(),
                            error.raw_os_error(),
                        ),
                    );
                }
                Err(_) => {
                    let _diagnostic = io::Write::write_all(
                        &mut io::stderr().lock(),
                        b"ADDRESS_ROUND_PEER_DROP panic=1\n",
                    );
                }
            }
        }
    }
}

/// Retain each closed native/cleanup cause before choosing a fixture error.
/// Semantic invariant failures remain available to the independent assertions.
/// # Errors
/// Propagate actual setup/datagram/cleanup failure without scoring it as a guard.
fn classify_native_report(report: &AddressRoundReport) -> Check<()> {
    let primary = report.primary_error();
    let native_primary = primary.filter(|error| {
        matches!(
            error,
            PilotError::Bind(_)
                | PilotError::Nonblocking(_)
                | PilotError::LocalAddress(_)
                | PilotError::Registration(_)
                | PilotError::RuntimeBuild(_)
        )
    });
    let cleanup = report.cleanup_errors();
    let attempt_io = report
        .attempts()
        .iter()
        .any(|attempt| attempt.report().status() == Status::Io);
    if native_primary.is_none() && cleanup.iter().all(Option::is_none) && !attempt_io {
        return Ok(());
    }
    if let Some(error) = primary {
        let summary = FailureSummary::capture(error);
        let cause = summary.native_cause();
        eprintln!(
            "ADDRESS_ROUND_PRIMARY code={} kind={:?} native_code={:?}",
            summary.code(),
            cause.map(IoCause::kind),
            cause.and_then(IoCause::native_code)
        );
    }
    for (position, summary) in cleanup.into_iter().enumerate() {
        if let Some(summary) = summary {
            let cause = summary.native_cause();
            eprintln!(
                "ADDRESS_ROUND_CLEANUP position={position} code={} kind={:?} native_code={:?}",
                summary.code(),
                cause.map(IoCause::kind),
                cause.and_then(IoCause::native_code)
            );
        }
    }
    for (position, attempt) in report.attempts().iter().enumerate() {
        if attempt.report().status() == Status::Io {
            let cause = attempt.report().io_cause();
            eprintln!(
                "ADDRESS_ROUND_ATTEMPT_IO position={position} kind={:?} native_code={:?}",
                cause.map(IoCause::kind),
                cause.and_then(IoCause::native_code)
            );
        }
    }
    if let Some(error) = native_primary {
        return Err(error.into());
    }
    if cleanup.iter().any(Option::is_some) {
        return Err(io::Error::other(
            "actual address-round cleanup failed; closed causes retained",
        )
        .into());
    }
    for attempt in report.attempts() {
        if let Some(cause) = attempt.report().io_cause() {
            return Err(cause
                .native_code()
                .map_or_else(
                    || io::Error::new(cause.kind(), "actual address-round datagram failed"),
                    io::Error::from_raw_os_error,
                )
                .into());
        }
    }
    Err(io::Error::other("actual address-round datagram anomaly; closed cause retained").into())
}

/// Preserve a joined peer's bounded native facts even beside a driver failure.
/// # Errors
/// Select the driver error first only after retaining the independent peer cause.
fn joined_result(
    driver: Result<AddressRoundReport, PilotError>,
    peer: io::Result<Option<SeenQuery>>,
) -> Check<(AddressRoundReport, Option<SeenQuery>)> {
    if let Err(error) = &peer {
        eprintln!(
            "ADDRESS_ROUND_PEER kind={:?} native_code={:?}",
            error.kind(),
            error.raw_os_error()
        );
    }
    let report = driver?;
    classify_native_report(&report)?;
    Ok((report, peer?))
}

/// Observe one request and independently construct its reply using fixed offsets.
/// # Errors
/// Preserve native receive/send failure and the independent fixture deadline.
fn serve_once(
    socket: &UdpSocket,
    kind: ReplyKind,
    stop: &AtomicBool,
) -> io::Result<Option<SeenQuery>> {
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(5))
        .ok_or_else(|| io::Error::other("fixture deadline overflow"))?;
    let mut bytes = [0; 49];
    loop {
        match socket.recv_from(&mut bytes) {
            Ok((length, source)) => {
                let seen = SeenQuery {
                    bytes,
                    length,
                    source,
                    received: Instant::now(),
                };
                if matches!(kind, ReplyKind::Silent) {
                    return Ok(Some(seen));
                }
                let mut reply = [0; 48];
                reply[0] = 0x24; // LI=0, VN=4, server mode=4.
                reply[1] = 2;
                reply[24..32].copy_from_slice(&seen.bytes[40..48]);
                reply[32..40].copy_from_slice(&1_u64.to_be_bytes());
                reply[40..48].copy_from_slice(&2_u64.to_be_bytes());
                if matches!(kind, ReplyKind::Unsynchronized) {
                    reply[0] = 0xe4; // LI=3, VN=4, server mode=4.
                }
                if matches!(kind, ReplyKind::RejectedThenOrdinary) {
                    let mut wrong_origin = reply;
                    wrong_origin[24] ^= 0xff;
                    send_fixture(socket, &wrong_origin, source, deadline)?;
                    let mut wrong_mode = reply;
                    wrong_mode[0] = 0x23;
                    send_fixture(socket, &wrong_mode, source, deadline)?;
                }
                if matches!(kind, ReplyKind::Control) {
                    reply[1] = 0;
                    reply[12..16].copy_from_slice(b"RATE");
                }
                let wrong_modes = match kind {
                    ReplyKind::WrongMode63ThenOrdinary => 63,
                    ReplyKind::WrongMode64 => 64,
                    _ => 0,
                };
                let mut wrong_mode = reply;
                wrong_mode[0] = 0x23;
                for _ in 0..wrong_modes {
                    send_fixture(socket, &wrong_mode, source, deadline)?;
                }
                if matches!(kind, ReplyKind::WrongMode64) {
                    return Ok(Some(seen));
                }
                send_fixture(socket, &reply, source, deadline)?;
                return Ok(Some(seen));
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
        if stop.load(Ordering::Acquire) {
            return Ok(None);
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "fixture saw no query",
            ));
        }
        thread::sleep(Duration::from_millis(1));
    }
}

/// Bound fixture sending independently; a short send remains a fixture failure.
/// # Errors
/// Preserve native send errors, deadline or anomalous send length.
fn send_fixture(
    socket: &UdpSocket,
    bytes: &[u8; 48],
    target: SocketAddr,
    deadline: Instant,
) -> io::Result<()> {
    loop {
        match socket.send_to(bytes, target) {
            Ok(48) => return Ok(()),
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "short fixture send",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "fixture send deadline",
            ));
        }
        thread::sleep(Duration::from_millis(1));
    }
}

/// Read queued traffic for a fixed interval, retaining a bounded count and token.
/// # Errors
/// Preserve actual receive errors and checked fixture deadline construction.
/// # Panics
/// Reject an actual query whose length differs from the independent header size.
fn observe_queries(socket: &UdpSocket) -> io::Result<(u16, [u8; 8])> {
    let deadline = Instant::now()
        .checked_add(Duration::from_millis(20))
        .ok_or_else(|| io::Error::other("observation deadline overflow"))?;
    let mut count = 0_u16;
    let mut token = [0; 8];
    let mut bytes = [0; 49];
    loop {
        match socket.recv_from(&mut bytes) {
            Ok((length, _)) => {
                assert_eq!(length, 48, "peer observed a non-header query");
                count = count
                    .checked_add(1)
                    .ok_or_else(|| io::Error::other("fixture observation count exceeded"))?;
                token.copy_from_slice(&bytes[40..48]);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return Ok((count, token));
                }
                thread::sleep(Duration::from_millis(1));
            }
            Err(error) => return Err(error),
        }
        if Instant::now() >= deadline {
            return Ok((count, token));
        }
    }
}

/// Assert literal request framing and retain no inferred authentication meaning.
/// # Panics
/// Reject a malformed actual query, missing token or non-loopback source.
fn check_query(seen: &SeenQuery) {
    assert_eq!(
        seen.length, 48,
        "actual query length differs from the independent header size"
    );
    assert_eq!(
        seen.bytes[0], 0x23,
        "actual query has the wrong LI/version/mode"
    );
    assert!(seen.bytes[1..40].iter().all(|byte| *byte == 0));
    assert!(seen.bytes[40..48].iter().any(|byte| *byte != 0));
    assert!(seen.source.ip().is_loopback() && seen.source.port() != 0);
}

/// Require a response peer to have observed the request without printing its bytes.
/// # Errors
/// Return a bounded fixture error only after the actual peer has been joined.
/// # Panics
/// Reject an absent query only after native driver/peer causes were classified.
fn require_query(seen: Option<SeenQuery>) -> io::Result<SeenQuery> {
    assert!(seen.is_some(), "the actual response peer received no query");
    seen.ok_or_else(|| io::Error::other("response query absent"))
}

/// Configuration rejects exact malformed neighbors before any preparation effect.
/// # Panics
/// Require closed independent categories and preserve the count/endpoint precedence.
#[test]
fn configuration_rejects_raw_counts_endpoints_and_insufficient_reservations() {
    let peers = [
        declared_peer(41001),
        declared_peer(41002),
        declared_peer(41003),
    ];
    let request = Duration::from_nanos(10);
    let total = Duration::from_nanos(30);
    let bad_counts = [Vec::new(), vec![peers[0]; 4]];
    for raw in bad_counts {
        assert!(matches!(
            AddressRoundConfig::new(&raw, request, total),
            Err(AddressRoundConfigError::Count)
        ));
    }
    for raw in [
        vec![declared_peer(0)],
        vec![SocketAddr::from(([192, 0, 2, 1], 123))],
        vec![SocketAddr::V6(SocketAddrV6::new(
            Ipv6Addr::LOCALHOST,
            123,
            1,
            0,
        ))],
        vec![SocketAddr::V6(SocketAddrV6::new(
            Ipv6Addr::LOCALHOST,
            123,
            0,
            1,
        ))],
    ] {
        assert!(matches!(
            AddressRoundConfig::new(&raw, request, total),
            Err(AddressRoundConfigError::InvalidPeer)
        ));
    }
    assert!(matches!(
        AddressRoundConfig::new(&[peers[0], peers[0]], request, total),
        Err(AddressRoundConfigError::DuplicatePeer)
    ));
    for (per, whole) in [
        (Duration::ZERO, total),
        (request, Duration::ZERO),
        (request, Duration::from_nanos(29)),
        (Duration::MAX, Duration::from_secs(30)),
        (
            Duration::from_secs(10),
            Duration::from_secs(30) + Duration::from_nanos(1),
        ),
    ] {
        assert!(matches!(
            AddressRoundConfig::new(&peers, per, whole),
            Err(AddressRoundConfigError::InvalidTimeout)
        ));
    }
}

/// Exact reservation and thirty-second boundaries remain healthy neighbors.
/// # Errors
/// Preserve unexpected pure constructor refusal.
/// # Panics
/// Require unchanged input order, owned copying and the exact boundary acceptance.
#[test]
fn configuration_accepts_one_to_three_candidates_and_exact_duration_edges() -> Check<()> {
    let mut peers = [
        declared_peer(41003),
        declared_peer(41001),
        declared_peer(41002),
    ];
    let original = peers;
    let config = product_ok(
        AddressRoundConfig::new(&peers, Duration::from_secs(10), Duration::from_secs(30)),
        "exact three-candidate reservation was refused",
    )?;
    peers[0] = declared_peer(41999);
    assert_ne!(peers, original);
    assert_eq!(config.peers.as_slice(), original.as_slice());
    assert_eq!(config.request_timeout, Duration::from_secs(10));
    assert_eq!(config.round_timeout, Duration::from_secs(30));
    for count in 1..=3 {
        let per = Duration::from_nanos(1);
        let whole = Duration::from_nanos(u64::try_from(count)?);
        let _config = product_ok(
            AddressRoundConfig::new(&original[..count], per, whole),
            "exact positive nanosecond reservation was refused",
        )?;
    }
    let _single = product_ok(
        AddressRoundConfig::new(
            &original[..1],
            Duration::from_secs(30),
            Duration::from_secs(30),
        ),
        "single candidate at the laboratory ceiling was refused",
    )?;
    Ok(())
}

/// Entropy failure, zero and every duplicate pair stop without a second fill.
/// # Errors
/// Preserve unexpected valid-plan rejection.
/// # Panics
/// Require the original closed cause and exactly one supplied entropy call.
#[test]
fn entropy_is_called_once_and_invalid_tokens_are_not_regenerated() -> Check<()> {
    let calls = Cell::new(0_u8);
    let failed = prepare_with_entropy(checked_config(&[declared_peer(41001)])?, |_| {
        calls.set(calls.get() + 1);
        Err(PilotError::Entropy)
    });
    assert!(matches!(failed, Err(PilotError::Entropy)));
    assert_eq!(calls.get(), 1);
    for tokens in [
        [0, 2, 3],
        [1, 0, 3],
        [1, 2, 0],
        [1, 1, 3],
        [1, 2, 1],
        [1, 2, 2],
    ] {
        let calls = Cell::new(0_u8);
        let result = prepare_with_entropy(checked_config(&[declared_peer(41001)])?, |bytes| {
            calls.set(calls.get() + 1);
            for (part, value) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(tokens) {
                part.fill(value);
            }
            Ok(())
        });
        if tokens.contains(&0) {
            assert!(matches!(result, Err(PilotError::ZeroToken)));
        } else {
            assert!(matches!(result, Err(PilotError::DuplicateToken)));
        }
        assert_eq!(calls.get(), 1);
    }
    let (prepared, handle) = product_ok(
        prepare_with_entropy(checked_config(&[declared_peer(41001)])?, |bytes| {
            fixed_entropy(bytes);
            Ok(())
        }),
        "independent distinct nonzero tokens were refused",
    )?;
    for (packet, value) in prepared.packets.iter().zip([1_u8, 2, 3]) {
        assert_eq!(packet[0], 0x23);
        assert!(packet[1..40].iter().all(|byte| *byte == 0));
        assert!(packet[40..48].iter().all(|byte| *byte == value));
    }
    assert_eq!(handle.sender.receiver_count(), 1);
    drop(prepared);
    assert_eq!(handle.sender.receiver_count(), 0);
    Ok(())
}

/// Entered-runtime refusal occurs before the entropy callback is invoked.
/// # Errors
/// Preserve actual fixture runtime construction and valid configuration failure.
/// # Panics
/// Require the exact context refusal and zero entropy calls.
#[test]
fn entered_runtime_refuses_before_entropy() -> Check<()> {
    let runtime = runtime()?;
    let calls = Cell::new(0_u8);
    let config = checked_config(&[declared_peer(41001)])?;
    let result = runtime.block_on(async {
        prepare_with_entropy(config, |bytes| {
            calls.set(calls.get() + 1);
            fixed_entropy(bytes);
            Ok(())
        })
    });
    assert!(matches!(result, Err(PilotError::EnteredRuntime)));
    assert_eq!(calls.get(), 0);
    Ok(())
}

/// Exercise actual alternatives without turning native setup errors into assertions.
/// # Errors
/// Preserve bound-address, preparation, driver and joined peer failures.
/// # Panics
/// Require one timed-out first query, a second reply and no third send.
fn blackhole_then_reply(first_ip: IpAddr, second_ip: IpAddr) -> Check<()> {
    drop(runtime()?);
    let first = bind_peer(first_ip)?;
    let second = bind_peer(second_ip)?;
    let third = bind_peer(first_ip)?;
    let peers = [
        first.local_addr()?,
        second.local_addr()?,
        third.local_addr()?,
    ];
    let config = checked_config(&peers)?;
    let (prepared, _control) = prepare_address_round(config)?;
    let schedule = product_ok(ControlSchedule::new(None, None), "quiet schedule refused")?;
    let responder = ReplyPeer::spawn(second, ReplyKind::Ordinary)?;
    let started: Instant = Instant::now();
    let result = execute_address_round(prepared, &schedule);
    let seen = responder.finish();
    let (report, seen) = joined_result(result, seen)?;
    let seen = require_query(seen)?;
    check_query(&seen);
    assert!(seen.received < started + Duration::from_secs(2));
    assert_eq!(report.end(), AddressRoundEnd::Reply);
    assert!(report.source_identity().is_none());
    assert!(report.source_configuration().is_none());
    assert!(report.primary_error().is_none());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(report.attempts().len(), 2);
    let [first_report, second_report] = report.attempts() else {
        return Err(io::Error::other("expected exactly two historical attempts").into());
    };
    assert_eq!(first_report.peer(), peers[0]);
    assert_eq!(first_report.report().status(), Status::Timeout);
    assert!(first_report.report().sent());
    assert_eq!(second_report.peer(), peers[1]);
    assert_eq!(second_report.report().status(), Status::Header);
    assert_eq!(second_report.report().stratum(), Some(2));
    assert!(started <= first_report.registered_at());
    assert!(first_report.registered_at() <= first_report.terminal_at());
    assert!(first_report.terminal_at() <= second_report.registered_at());
    assert!(second_report.registered_at() <= seen.received);
    assert!(seen.received <= second_report.terminal_at());
    let (first_count, first_token) = observe_queries(&first)?;
    assert_eq!(
        first_count, 1,
        "first address was revisited or never attempted"
    );
    assert!(first_token.iter().any(|byte| *byte != 0));
    assert!(
        !first_token.iter().eq(seen.bytes[40..48].iter()),
        "actual request token was reused across addresses"
    );
    assert_eq!(
        observe_queries(&third)?.0,
        0,
        "reply did not prevent the third send"
    );
    Ok(())
}

/// A same-family alternative gets real traffic after the first actual blackhole.
/// # Errors
/// Preserve native fixture/driver failure.
#[test]
fn same_family_blackhole_yields_second_reply_without_third_send() -> Check<()> {
    blackhole_then_reply(
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
    )
}

/// IPv4 then IPv6 uses real family-specific sockets where the environment admits them.
/// # Errors
/// Preserve unavailable IPv6 or other native fixture/driver failure without skipping.
#[test]
fn ipv4_blackhole_yields_ipv6_reply_without_third_send() -> Check<()> {
    blackhole_then_reply(
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(Ipv6Addr::LOCALHOST),
    )
}

/// Reversed family order has the same independently observed progress requirement.
/// # Errors
/// Preserve unavailable IPv6 or other native fixture/driver failure without skipping.
#[test]
fn ipv6_blackhole_yields_ipv4_reply_without_third_send() -> Check<()> {
    blackhole_then_reply(
        IpAddr::V6(Ipv6Addr::LOCALHOST),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
    )
}

/// A correlated RATE control stops the actual round instead of trying its neighbor.
/// # Errors
/// Preserve native fixture/driver failure after joining the actual response peer.
/// # Panics
/// Require the original control code, one terminal record and no alternative query.
#[test]
fn correlated_control_ends_the_round_without_address_evasion() -> Check<()> {
    drop(runtime()?);
    let first = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let next = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers = [first.local_addr()?, next.local_addr()?];
    let (prepared, _control) = prepare_address_round(checked_config(&peers)?)?;
    let schedule = product_ok(ControlSchedule::new(None, None), "quiet schedule refused")?;
    let responder = ReplyPeer::spawn(first, ReplyKind::Control)?;
    let result = execute_address_round(prepared, &schedule);
    let seen = responder.finish();
    let (report, seen) = joined_result(result, seen)?;
    check_query(&require_query(seen)?);
    assert_eq!(report.end(), AddressRoundEnd::Control);
    assert_eq!(report.attempts().len(), 1);
    let first = report
        .attempts()
        .first()
        .ok_or_else(|| io::Error::other("control record absent"))?;
    assert_eq!(first.report().status(), Status::Control);
    assert_eq!(
        first.report().control_code(),
        Some(u32::from_be_bytes(*b"RATE"))
    );
    assert!(first.report().facts().is_none());
    assert_eq!(observe_queries(&next)?.0, 0);
    Ok(())
}

/// Compare both recorded restrictions without interpreting historical wait.
/// # Panics
/// Reject any change to the actual retained policy records.
fn assert_preserved_restrictions(
    before: &crate::SourcePolicySnapshot,
    after: &crate::SourcePolicySnapshot,
) {
    let restrictions: [(
        &crate::SourceRestrictionSnapshot,
        &crate::SourceRestrictionSnapshot,
    ); 2] = [
        (before.source(), after.source()),
        (before.endpoint(), after.endpoint()),
    ];
    for (original, current) in restrictions {
        assert_eq!(current.interval(), original.interval());
        assert_eq!(current.floor(), original.floor());
        assert_eq!(current.revision(), original.revision());
        assert_eq!(current.refused(), original.refused());
        assert_eq!(current.unavailable(), original.unavailable());
    }
}

/// Execute a prepared round and check the actual query returned by its peer.
/// # Errors
/// Preserve runtime, joined peer and missing-query failures.
fn execute_round_with_reply(
    round: PreparedAddressRound,
    schedule: &ControlSchedule,
    peer: ReplyPeer,
) -> Check<AddressRoundReport> {
    let result: Result<AddressRoundReport, PilotError> = execute_address_round(round, schedule);
    let (report, query): (AddressRoundReport, Option<SeenQuery>) =
        joined_result(result, peer.finish())?;
    check_query(&require_query(query)?);
    Ok(report)
}

/// Equal addresses do not replace revision or source identity. Only the genuine
/// current binding may reserve slots, send a request and report that provenance.
/// # Errors
/// Preserve actual fixture, policy, preparation and exchange failures.
/// # Panics
/// Reject effects from a stale, foreign or numerically inadmissible plan.
#[test]
fn configured_round_binds_exact_revision_before_endpoint_publication() -> Check<()> {
    use crate::{
        SourceAddressSet, SourceConfigurationSnapshot, SourcePolicyError, SourcePolicyLimits,
    };

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(2, 3, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let other: crate::SourceHandle = authority.source(1)?;
    let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers: [SocketAddr; 2] = [first.local_addr()?, second.local_addr()?];
    let definition: SourceAddressSet = SourceAddressSet::new(&peers)?;
    let previous: SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, definition.clone())?;
    let current: SourceConfigurationSnapshot =
        authority.replace_source_configuration(&previous, definition.clone())?;
    let foreign: SourceConfigurationSnapshot =
        authority.install_source_configuration(&other, definition)?;
    assert!(!current.same_configuration(&previous));
    for peer in peers {
        assert!(previous.addresses().allows(peer) && current.addresses().allows(peer));
    }
    assert!(matches!(
        source.address_round_for_configuration(&previous, checked_config(&peers)?),
        Err(SourcePolicyError::ConfigurationChanged)
    ));
    assert!(matches!(
        source.address_round_for_configuration(&foreign, checked_config(&peers)?),
        Err(SourcePolicyError::Foreign)
    ));
    let outside: SocketAddr = declared_peer(if peers.contains(&declared_peer(1)) {
        2
    } else {
        1
    });
    assert!(matches!(
        source.address_round_for_configuration(&current, checked_config(&[peers[0], outside])?),
        Err(SourcePolicyError::Foreign)
    ));
    for peer in [peers[0], peers[1], outside] {
        assert!(matches!(
            source.policy_snapshot(peer),
            Err(SourcePolicyError::UnknownEndpoint)
        ));
    }
    assert_eq!(observe_queries(&first)?.0, 0);
    assert_eq!(observe_queries(&second)?.0, 0);

    let cutoff: Instant = Instant::now()
        .checked_add(Duration::from_secs(10))
        .ok_or(PilotError::DeadlineOverflow)?;
    let bound: ConfiguredAddressRound =
        source.address_round_for_configuration(&current, checked_config(&[peers[1]])?)?;
    let (prepared, _): (PreparedAddressRound, ControlHandle) = bound
        .prepare_before(cutoff)?
        .ok_or(PilotError::InternalState)?;
    let started: Instant = Instant::now();
    let report: AddressRoundReport = execute_round_with_reply(
        prepared,
        &ControlSchedule::new(None, None)?,
        ReplyPeer::spawn(second, ReplyKind::Ordinary)?,
    )?;
    assert_eq!(report.round_end(), AddressRoundEnd::Reply);
    assert_round_source(&report, &current);
    let [attempt]: &[AddressAttempt] = report.attempts() else {
        return Err(PilotError::InternalState.into());
    };
    assert_eq!(attempt.peer(), peers[1]);
    let facts: &crate::TransportFacts =
        attempt.report().facts().ok_or(PilotError::InternalState)?;
    assert!(started <= attempt.registered_at());
    assert!(attempt.registered_at() <= facts.send_before().monotonic());
    assert!(facts.processing() <= attempt.terminal_at());
    assert!(facts
        .source_configuration()
        .is_some_and(|actual: &SourceConfigurationSnapshot| actual.same_configuration(&current)));
    assert_eq!(observe_queries(&first)?.0, 0);
    Ok(())
}

/// Installing an ordered membership fences an earlier numeric binding even
/// though its exact configuration revision remains current.
/// # Errors
/// Preserve policy and fixture failures.
/// # Panics
/// Reject changed bindings, wrong order or elapsed cutoffs reaching entropy.
#[test]
fn configured_round_preparation_rechecks_membership_and_cutoff_before_entropy() -> Check<()> {
    use crate::{
        SourceAddressSet, SourceConfigurationSnapshot, SourcePolicyError, SourcePolicyLimits,
    };

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 3, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let peers: [SocketAddr; 2] = [declared_peer(41001), declared_peer(41002)];
    let current: SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&peers)?)?;
    let prior: ConfiguredAddressRound =
        source.address_round_for_configuration(&current, checked_config(&peers)?)?;
    authority.select_initial_round_membership(&current, SourceAddressSet::new(&peers)?)?;
    assert!(
        source
            .configuration_snapshot()?
            .is_some_and(|actual: SourceConfigurationSnapshot| actual.same_configuration(&current))
    );
    let reverse: [SocketAddr; 2] = [peers[1], peers[0]];
    assert!(matches!(
        source.address_round_for_configuration(&current, checked_config(&reverse)?),
        Err(SourcePolicyError::Foreign)
    ));
    let live: Instant = Instant::now()
        .checked_add(Duration::from_secs(10))
        .ok_or(PilotError::DeadlineOverflow)?;
    let fills: Cell<u8> = Cell::new(0);
    let fill = |entropy: &mut [u8; 24]| {
        fills.set(fills.get() + 1);
        fixed_entropy(entropy);
        Ok(())
    };
    assert!(matches!(
        prior.prepare_before_with_entropy(live, fill),
        Err(PilotError::SourcePolicy(
            SourcePolicyError::ConfigurationChanged
        ))
    ));
    assert_eq!(fills.get(), 0);
    let expired: ConfiguredAddressRound =
        source.address_round_for_configuration(&current, checked_config(&peers)?)?;
    assert!(
        expired
            .prepare_before_with_entropy(Instant::now(), fill)?
            .is_none()
    );
    assert_eq!(fills.get(), 0);
    let admitted: ConfiguredAddressRound =
        source.address_round_for_configuration(&current, checked_config(&peers)?)?;
    assert!(admitted.prepare_before_with_entropy(live, fill)?.is_some());
    assert_eq!(fills.get(), 1);
    Ok(())
}

/// Check the public history for the actual source and its issued revision.
/// # Panics
/// Reject an absent, foreign or substituted original context.
fn assert_round_source(report: &AddressRoundReport, expected: &crate::SourceConfigurationSnapshot) {
    use crate::{SourceConfigurationSnapshot, SourceIdentity};

    assert!(
        report
            .source_identity()
            .is_some_and(|actual: &SourceIdentity| {
                actual.same_source(expected.source_identity())
            })
    );
    assert!(
        report
            .source_configuration()
            .is_some_and(|actual: &SourceConfigurationSnapshot| {
                actual.same_configuration(expected)
            })
    );
}

/// The existing executor consumes the exact cutoff and classifies an already
/// expired round before private driver creation or any candidate effect.
/// # Errors
/// Preserve genuine setup, time, preparation and runtime failures.
/// # Panics
/// Reject an elapsed plan that enters runtime setup or reports an attempt.
#[test]
fn configured_round_late_execution_retires_before_driver_admission() -> Check<()> {
    use crate::{SourceAddressSet, SourceConfigurationSnapshot, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let socket: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers: [SocketAddr; 1] = [socket.local_addr()?];
    let current: SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&peers)?)?;
    let cutoff: Instant = Instant::now()
        .checked_add(Duration::from_millis(300))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut rounds: Vec<(PreparedAddressRound, ControlHandle, AddressRoundEnd)> =
        Vec::with_capacity(3);
    for end in [
        AddressRoundEnd::Deadline,
        AddressRoundEnd::Stale,
        AddressRoundEnd::Stopped,
    ] {
        let bound: ConfiguredAddressRound =
            source.address_round_for_configuration(&current, checked_config(&peers)?)?;
        let (prepared, control): (PreparedAddressRound, ControlHandle) = bound
            .prepare_before_with_entropy(cutoff, |entropy| {
                fixed_entropy(entropy);
                Ok(())
            })?
            .ok_or(PilotError::InternalState)?;
        rounds.push((prepared, control, end));
    }
    while Instant::now() < cutoff {
        thread::sleep(cutoff.saturating_duration_since(Instant::now()));
    }
    let schedule: ControlSchedule =
        ControlSchedule::new(Some(Duration::ZERO), Some(Duration::ZERO))?;
    for (prepared, control, end) in rounds {
        if end != AddressRoundEnd::Deadline {
            control.invalidate()?;
        }
        if end == AddressRoundEnd::Stopped {
            control.stop();
        }
        let original: Control = *control.sender.borrow();
        let report: AddressRoundReport = execute_address_round(prepared, &schedule)?;
        let retired: Control = *control.sender.borrow();
        assert_eq!(report.round_end(), end);
        assert!(!report.driver_entered());
        assert_round_source(&report, &current);
        assert_eq!(
            (retired.stop, retired.epoch),
            (original.stop, original.epoch)
        );
        assert!(report.attempts().is_empty());
        assert!(report.unreported_attempt().is_none());
        assert!(report.policy_refusals().is_empty());
        assert!(report.bind_refusals().is_empty());
        assert!(report.primary_error().is_none());
        assert!(report.cleanup_errors().iter().all(Option::is_none));
    }
    assert_eq!(observe_queries(&socket)?.0, 0);
    Ok(())
}

/// An admitted first request may use only the remaining original time. The
/// next address and later scheduled controls cannot extend that time.
/// # Errors
/// Preserve real fixture, preparation or execution failures.
/// # Panics
/// Reject early fixture expiry, a reset cutoff or a successor send.
#[test]
fn configured_round_original_cutoff_clamps_a_running_request() -> Check<()> {
    use crate::{SourceAddressSet, SourceConfigurationSnapshot, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers: [SocketAddr; 2] = [first.local_addr()?, second.local_addr()?];
    let current: SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&peers)?)?;
    let config: AddressRoundConfig =
        AddressRoundConfig::new(&peers, Duration::from_secs(3), Duration::from_secs(6))?;
    let bound: ConfiguredAddressRound = source.address_round_for_configuration(&current, config)?;
    let cutoff: Instant = Instant::now()
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let (prepared, _): (PreparedAddressRound, ControlHandle) = bound
        .prepare_before(cutoff)?
        .ok_or(PilotError::InternalState)?;
    let schedule: ControlSchedule =
        ControlSchedule::new(Some(Duration::from_secs(2)), Some(Duration::from_secs(2)))?;
    let started: Instant = Instant::now();
    let report: AddressRoundReport = execute_address_round(prepared, &schedule)?;
    let returned: Instant = Instant::now();
    assert_eq!(observe_queries(&first)?.0, 1);
    assert_eq!(observe_queries(&second)?.0, 0);
    assert_eq!(report.round_end(), AddressRoundEnd::Deadline);
    let [attempt]: &[AddressAttempt] = report.attempts() else {
        return Err(PilotError::InternalState.into());
    };
    assert_eq!(attempt.peer(), peers[0]);
    assert_eq!(attempt.report().status(), Status::Timeout);
    assert!(attempt.report().facts().is_none());
    assert!(started <= attempt.registered_at() && attempt.registered_at() < cutoff);
    assert!(cutoff <= attempt.terminal_at() && attempt.terminal_at() <= returned);
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    Ok(())
}

/// First membership preserves the installed revision and real RATE floor while
/// fencing earlier plans and admitting only the selected order through real UDP.
/// # Errors
/// Preserve fixture, policy, runtime and actual exchange failures.
/// # Panics
/// Reject stale or alternate traffic, weakened restrictions or lost cursor progress.
#[test]
fn selected_round_membership_fences_old_plans_and_preserves_udp_progress() -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyError, SourcePolicyLimits, SourceScale};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 3, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let rate: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let (a, b, c): (SocketAddr, SocketAddr, SocketAddr) = (
        first.local_addr()?,
        second.local_addr()?,
        rate.local_addr()?,
    );
    let snapshot: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&[a, b, c])?)?;
    let (old, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[a, b])?)?;
    let (rate_round, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[c])?)?;
    let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
    let quiet_rate: UdpSocket = rate.try_clone()?;
    let rate_peer: ReplyPeer = ReplyPeer::spawn(rate, ReplyKind::Control)?;
    let rate_report: AddressRoundReport =
        execute_round_with_reply(rate_round, &schedule, rate_peer)?;
    assert_eq!(rate_report.end(), AddressRoundEnd::Control);
    let before: crate::SourcePolicySnapshot = source.policy_snapshot(c)?;
    assert_eq!(before.source().interval(), Duration::from_millis(2));
    assert!(before.source().floor().is_some() && before.endpoint().floor().is_some());

    authority.select_initial_round_membership(&snapshot, SourceAddressSet::new(&[a, b])?)?;
    let actual: crate::SourceConfigurationSnapshot = source
        .configuration_snapshot()?
        .ok_or(PilotError::InternalState)?;
    assert!(actual.same_configuration(&snapshot));
    assert!(actual.addresses().allows(c));
    assert_eq!(
        authority.select_initial_round_membership(&snapshot, SourceAddressSet::new(&[b, a])?),
        Err(SourcePolicyError::ConfigurationChanged),
    );
    let old_report: AddressRoundReport = execute_address_round(old, &schedule)?;
    let old_queries: (u16, u16) = (observe_queries(&first)?.0, observe_queries(&second)?.0);
    assert!(
        matches!(
            old_report.primary_error(),
            Some(PilotError::SourcePolicy(
                SourcePolicyError::ConfigurationChanged
            ))
        ),
        "an earlier numeric plan became effective without the selected membership: {old_queries:?}"
    );
    assert_eq!(old_queries, (0, 0));
    assert_preserved_restrictions(&before, &source.policy_snapshot(c)?);

    let (previous_scale, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[a, b])?)?;
    let revised: crate::SourceConfigurationSnapshot =
        authority.replace_source_scale(&snapshot, SourceScale::UnsmearedUtc)?;
    let foreign_orders: [&[SocketAddr]; 3] = [&[c], &[b, a], &[a]];
    for peers in foreign_orders {
        assert!(matches!(
            source.prepare_address_round(checked_config(peers)?),
            Err(PilotError::SourcePolicy(SourcePolicyError::Foreign))
        ));
    }
    assert!(matches!(
        source.session(crate::SeriesConfig::new(
            a,
            Duration::from_millis(200),
            Duration::from_secs(2)
        )?),
        Err(SourcePolicyError::Foreign)
    ));
    let retired: AddressRoundReport = execute_address_round(previous_scale, &schedule)?;
    assert_round_source(&retired, &snapshot);
    assert!(matches!(
        retired.primary_error(),
        Some(PilotError::SourcePolicy(
            SourcePolicyError::ConfigurationChanged
        ))
    ));
    assert_eq!(observe_queries(&first)?.0, 0);
    assert_eq!(observe_queries(&second)?.0, 0);

    let (current, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[a, b])?)?;
    let responder: ReplyPeer = ReplyPeer::spawn(second, ReplyKind::Ordinary)?;
    let report: AddressRoundReport = execute_round_with_reply(current, &schedule, responder)?;
    assert_eq!(report.round_end(), AddressRoundEnd::Reply);
    assert_eq!(report.attempts().len(), 2);
    assert_eq!(report.attempts()[0].peer(), a);
    assert_eq!(report.attempts()[1].peer(), b);
    let facts: &crate::TransportFacts = report.attempts()[1]
        .report()
        .facts()
        .ok_or(PilotError::InternalState)?;
    assert!(facts.source_configuration().is_some_and(
        |original: &crate::SourceConfigurationSnapshot| original.same_configuration(&revised)
    ));
    assert_eq!(observe_queries(&first)?.0, 1);
    assert_eq!(observe_queries(&quiet_rate)?.0, 0);
    Ok(())
}

/// Check a frozen pair's actual timeout history and wire effects.
/// # Errors
/// Preserve native driver and peer observation failures.
/// # Panics
/// Reject any skipped, reordered or duplicated attempt or non-distinct wire tokens.
fn require_refresh_timeout_pair(
    report: &AddressRoundReport,
    peers: [(SocketAddr, &UdpSocket); 2],
) -> Check<[[u8; 8]; 2]> {
    classify_native_report(report)?;
    assert_eq!(report.round_end(), AddressRoundEnd::Exhausted);
    assert!(report.primary_error().is_none());
    assert!(report.policy_refusals().is_empty());
    let [first, second]: &[AddressAttempt] = report.attempts() else {
        return Err(
            io::Error::other("original address-round history must retain both peers").into(),
        );
    };
    let mut tokens: [[u8; 8]; 2] = [[0; 8]; 2];
    for ((attempt, (peer, socket)), token) in
        [first, second].into_iter().zip(peers).zip(&mut tokens)
    {
        assert_eq!(attempt.peer(), peer);
        assert_eq!(attempt.report().status(), Status::Timeout);
        assert!(attempt.report().sent());
        let (count, actual): (u16, [u8; 8]) = observe_queries(socket)?;
        assert_eq!(count, 1);
        assert!(actual != [0; 8], "peer query lacked a transmit token");
        *token = actual;
    }
    assert!(tokens[0] != tokens[1], "peer query token was reused");
    Ok(tokens)
}

/// Compare both report contexts to the separately observed issued bindings.
/// # Errors
/// Preserve a missing managed configuration or failed successor binding.
/// # Panics
/// Reject a wrong source, substituted revision or reassigned membership.
fn assert_refreshed_round_sources(
    report: &AddressRoundReport,
    successor: &AddressRoundReport,
    original_plan: &PreparedAddressRound,
    source: &crate::SourceHandle,
    selected_peer: SocketAddr,
) -> Check<()> {
    let original: &SourceContext = original_plan
        .source_policy
        .as_ref()
        .map(RoundBindings::source_context)
        .ok_or(PilotError::InternalState)?;
    let installed: &crate::SourceConfigurationSnapshot =
        original.configuration().ok_or(PilotError::InternalState)?;
    let selected: RoundBindings = source.bind_round_for_refresh(&[selected_peer])?;
    assert_round_source(report, installed);
    assert_round_source(successor, installed);
    assert!(SourceContext::same_optional(
        report.source_context.as_ref(),
        Some(original)
    ));
    assert!(!SourceContext::same_optional(
        successor.source_context.as_ref(),
        Some(original)
    ));
    assert!(SourceContext::same_optional(
        successor.source_context.as_ref(),
        Some(selected.source_context())
    ));
    Ok(())
}

/// Change membership only after the original pair has actually exhausted.
/// # Errors
/// Preserve fixture, policy, driver and joined-peer failures.
/// # Panics
/// Reject stale sends, changed policy identity or restrictions, and reused tokens.
#[test]
fn joined_refresh_changes_membership_after_original_udp_round_exhausts() -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyError, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 3, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let successor: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let (a, b, c): (SocketAddr, SocketAddr, SocketAddr) = (
        first.local_addr()?,
        second.local_addr()?,
        successor.local_addr()?,
    );
    let installed: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&[a, b, c])?)?;
    let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
    let (rate_plan, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[c])?)?;
    let rate_peer: ReplyPeer = ReplyPeer::spawn(successor.try_clone()?, ReplyKind::Control)?;
    let seed_result: Result<AddressRoundReport, PilotError> =
        execute_address_round(rate_plan, &schedule);
    let (rate, seen): (AddressRoundReport, Option<SeenQuery>) =
        joined_result(seed_result, rate_peer.finish())?;
    assert_eq!(rate.round_end(), AddressRoundEnd::Control);
    check_query(&require_query(seen)?);
    let before: crate::SourcePolicySnapshot = source.policy_snapshot(c)?;
    assert_eq!(before.source().interval(), Duration::from_millis(2));
    assert_eq!(before.endpoint().interval(), Duration::from_millis(2));
    assert!(before.source().floor().is_some() && before.endpoint().floor().is_some());

    authority.select_initial_round_membership(&installed, SourceAddressSet::new(&[a, b])?)?;
    let (old, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[a, b])?)?;
    let (prepared, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round_refresh(checked_config(&[a, b])?, &[c])?;
    let responder: ReplyPeer = ReplyPeer::spawn(successor.try_clone()?, ReplyKind::Ordinary)?;
    let result: Result<AddressRoundReport, PilotError> = execute_address_round(prepared, &schedule);
    let (report, seen): (AddressRoundReport, Option<SeenQuery>) =
        joined_result(result, responder.finish())?;
    let query: SeenQuery = require_query(seen)?;
    check_query(&query);
    let Some(AddressRoundRefreshOutcome::Successor(successor_report)): Option<
        &AddressRoundRefreshOutcome,
    > = report.refresh() else {
        return Err(
            io::Error::other("joined refresh did not reach the precredited successor").into(),
        );
    };
    let later: &AddressRoundReport = successor_report;
    classify_native_report(later)?;
    assert_refreshed_round_sources(&report, later, &old, &source, c)?;
    assert_eq!(later.round_end(), AddressRoundEnd::Reply);
    assert!(later.refresh().is_none());
    let [accepted]: &[AddressAttempt] = later.attempts() else {
        return Err(io::Error::other("successor must record one actual attempt").into());
    };
    assert_eq!(accepted.peer(), c);
    assert_eq!(accepted.report().status(), Status::Header);
    assert!(accepted.report().sent());
    let facts: &crate::TransportFacts =
        accepted.report().facts().ok_or(PilotError::InternalState)?;
    assert!(facts.source_configuration().is_some_and(
        |actual: &crate::SourceConfigurationSnapshot| actual.same_configuration(&installed)
    ));

    let stale: AddressRoundReport = execute_address_round(old, &schedule)?;
    assert!(matches!(
        stale.primary_error(),
        Some(PilotError::SourcePolicy(
            SourcePolicyError::ConfigurationChanged
        ))
    ));
    assert!(matches!(
        source.prepare_address_round(checked_config(&[a, b])?),
        Err(PilotError::SourcePolicy(SourcePolicyError::Foreign))
    ));
    let tokens: [[u8; 8]; 2] = require_refresh_timeout_pair(&report, [(a, &first), (b, &second)])?;
    assert!(
        tokens
            .iter()
            .all(|token: &[u8; 8]| token != &query.bytes[40..48])
    );
    assert_eq!(observe_queries(&successor)?.0, 0);
    let after: crate::SourcePolicySnapshot = source.policy_snapshot(c)?;
    let restrictions: [(
        &crate::SourceRestrictionSnapshot,
        &crate::SourceRestrictionSnapshot,
        u64,
    ); 2] = [
        (before.source(), after.source(), 3),
        (before.endpoint(), after.endpoint(), 1),
    ];
    for (original, current, sends) in restrictions {
        assert_eq!(current.interval(), original.interval());
        assert!(current.floor() >= original.floor());
        assert_eq!(
            Some(current.revision()),
            original.revision().checked_add(sends)
        );
    }
    Ok(())
}

/// Preserve the original reply and membership when a changed answer is precredited.
/// # Errors
/// Preserve fixture, policy, driver and peer observation failures.
/// # Panics
/// Reject a lost reply, successor send, changed membership or pending resolver.
#[test]
fn joined_refresh_discards_changed_answer_when_original_udp_round_replies() -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyError, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 3, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let replying: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let remaining: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let successor: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let first: SocketAddr = replying.local_addr()?;
    let second: SocketAddr = remaining.local_addr()?;
    let resolved: SocketAddr = successor.local_addr()?;
    let installed: crate::SourceConfigurationSnapshot = authority.install_source_configuration(
        &source,
        SourceAddressSet::new(&[first, second, resolved])?,
    )?;
    authority
        .select_initial_round_membership(&installed, SourceAddressSet::new(&[first, second])?)?;
    let (prepared, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round_refresh(checked_config(&[first, second])?, &[resolved])?;

    let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
    let peer: ReplyPeer = ReplyPeer::spawn(replying, ReplyKind::Ordinary)?;
    let report: AddressRoundReport = execute_round_with_reply(prepared, &schedule, peer)?;
    assert_eq!(report.round_end(), AddressRoundEnd::Reply);
    assert_eq!(report.end(), AddressRoundEnd::Reply);
    assert!(matches!(
        report.refresh(),
        Some(AddressRoundRefreshOutcome::NotNeeded)
    ));
    assert!(!report.native_refresh_pending());
    let [accepted]: &[AddressAttempt] = report.attempts() else {
        return Err(io::Error::other("the first reply must leave one actual attempt").into());
    };
    assert_eq!(accepted.peer(), first);
    assert_eq!(accepted.report().status(), Status::Header);
    let facts: &crate::TransportFacts =
        accepted.report().facts().ok_or(PilotError::InternalState)?;
    assert!(facts.source_configuration().is_some_and(
        |actual: &crate::SourceConfigurationSnapshot| actual.same_configuration(&installed)
    ));
    assert_eq!(observe_queries(&remaining)?.0, 0);
    assert_eq!(observe_queries(&successor)?.0, 0);

    assert!(matches!(
        source.policy_snapshot(resolved),
        Err(SourcePolicyError::UnknownEndpoint)
    ));
    assert!(
        source
            .address_round_for_configuration(&installed, checked_config(&[first, second])?)
            .is_ok()
    );
    assert!(matches!(
        source.address_round_for_configuration(&installed, checked_config(&[resolved])?),
        Err(SourcePolicyError::Foreign)
    ));
    Ok(())
}

/// Prepare the real `WinDNS` refresh for the fixed local IPv4 name and owned peer port.
/// # Errors
/// Preserve checked configuration, resolver input and source-policy refusals.
/// # Panics
/// Reject an invalid checked fixture configuration.
#[cfg(windows)]
fn prepare_windows_local_dns_round(
    authority: &crate::SourcePolicyAuthority,
    source: &crate::SourceHandle,
    initial: SocketAddr,
    resolved: SocketAddr,
) -> Check<PreparedAddressRound> {
    use std::num::NonZeroU16;
    use windows_platform_native::{DnsAddressFamily, DnsQueryName};

    let port: NonZeroU16 = NonZeroU16::new(resolved.port())
        .ok_or_else(|| io::Error::other("Windows DNS fixture requires a bound UDP port"))?;
    let name: DnsQueryName = DnsQueryName::new("localhost.")?;
    let (prepared, _): (PreparedAddressRound, ControlHandle) = authority
        .prepare_windows_address_round_refresh(
            source,
            checked_config(&[initial])?,
            name,
            DnsAddressFamily::V4,
            port,
        )?;
    Ok(prepared)
}

/// Check the original blackhole's timeout and observed UDP request after native settlement.
/// # Errors
/// Preserve socket observation failure or missing attempt history.
/// # Panics
/// Reject changed completion, duplicate traffic, or an unretired DNS worker.
#[cfg(windows)]
fn require_windows_dns_original(
    report: &AddressRoundReport,
    blackhole: &UdpSocket,
) -> Check<[u8; 8]> {
    assert_eq!(report.end(), AddressRoundEnd::Exhausted);
    assert!(report.primary_error().is_none());
    assert!(report.policy_refusals().is_empty());
    assert!(!report.native_refresh_pending());
    let [attempt]: &[AddressAttempt] = report.attempts() else {
        return Err(io::Error::other("Windows DNS round must retain one original attempt").into());
    };
    assert_eq!(attempt.peer(), blackhole.local_addr()?);
    assert_eq!(attempt.report().status(), Status::Timeout);
    assert!(attempt.report().sent());
    let (count, token): (u16, [u8; 8]) = observe_queries(blackhole)?;
    assert_eq!(count, 1);
    assert_ne!(token, [0; 8]);
    Ok(token)
}

/// Adopt the native localhost result only after the actual original round exhausts.
/// # Errors
/// Preserve fixture, policy, resolver and peer failures.
/// # Panics
/// Reject missing or extra traffic, lost source provenance or incorrect membership.
#[cfg(windows)]
#[test]
#[ignore = "requires an isolated offline Windows process for native DNS custody"]
fn windows_local_dns_refresh_reaches_joined_successor() -> Check<()> {
    use crate::{
        SourceAddressSet, SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority,
        SourcePolicyError, SourcePolicyLimits,
    };

    let mut authority: SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: SourceHandle = authority.source(0)?;
    let blackhole: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let successor: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let initial: SocketAddr = blackhole.local_addr()?;
    let resolved: SocketAddr = successor.local_addr()?;
    let installed: SourceConfigurationSnapshot = authority
        .install_source_configuration(&source, SourceAddressSet::new(&[initial, resolved])?)?;
    authority.select_initial_round_membership(&installed, SourceAddressSet::new(&[initial])?)?;
    let prepared: PreparedAddressRound =
        prepare_windows_local_dns_round(&authority, &source, initial, resolved)?;
    let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
    let responder: ReplyPeer = ReplyPeer::spawn(successor.try_clone()?, ReplyKind::Ordinary)?;
    let result: Result<AddressRoundReport, PilotError> = execute_address_round(prepared, &schedule);
    let (report, seen): (AddressRoundReport, Option<SeenQuery>) =
        joined_result(result, responder.finish())?;
    let original_token: [u8; 8] = require_windows_dns_original(&report, &blackhole)?;
    let later: &AddressRoundReport = match report.refresh() {
        Some(AddressRoundRefreshOutcome::Successor(later)) => later,
        Some(AddressRoundRefreshOutcome::Failed(error)) => return Err((*error).into()),
        _ => {
            return Err(io::Error::other(
                "the joined Windows DNS result did not reach its successor",
            )
            .into());
        }
    };
    classify_native_report(later)?;
    let query: SeenQuery = require_query(seen)?;
    check_query(&query);
    assert_ne!(&original_token, &query.bytes[40..48]);
    assert_eq!(later.end(), AddressRoundEnd::Reply);
    assert!(later.refresh().is_none());
    let [accepted]: &[AddressAttempt] = later.attempts() else {
        return Err(io::Error::other("Windows DNS successor must retain one attempt").into());
    };
    assert_eq!(accepted.peer(), resolved);
    assert_eq!(accepted.report().status(), Status::Header);
    assert!(accepted.report().sent());
    let facts: &crate::TransportFacts =
        accepted.report().facts().ok_or(PilotError::InternalState)?;
    assert!(
        facts.source_configuration().is_some_and(
            |actual: &SourceConfigurationSnapshot| actual.same_configuration(&installed)
        )
    );
    assert!(
        source
            .address_round_for_configuration(&installed, checked_config(&[resolved])?)
            .is_ok()
    );
    assert!(matches!(
        source.address_round_for_configuration(&installed, checked_config(&[initial])?),
        Err(SourcePolicyError::Foreign)
    ));
    assert_eq!(observe_queries(&successor)?.0, 0);
    Ok(())
}

/// Refuse the same native localhost result when its UDP port is outside the source envelope.
/// # Errors
/// Preserve fixture, policy, resolver and wire-observation failures.
/// # Panics
/// Reject any outsider send or change to the original membership.
#[cfg(windows)]
#[test]
#[ignore = "requires an isolated offline Windows process for native DNS custody"]
fn windows_local_dns_refresh_refuses_outside_envelope() -> Check<()> {
    use crate::{
        SourceAddressSet, SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority,
        SourcePolicyError, SourcePolicyLimits,
    };

    let mut authority: SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: SourceHandle = authority.source(0)?;
    let blackhole: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let outsider: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let initial: SocketAddr = blackhole.local_addr()?;
    let resolved: SocketAddr = outsider.local_addr()?;
    let installed: SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&[initial])?)?;
    authority.select_initial_round_membership(&installed, SourceAddressSet::new(&[initial])?)?;
    let prepared: PreparedAddressRound =
        prepare_windows_local_dns_round(&authority, &source, initial, resolved)?;
    let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
    let report: AddressRoundReport = execute_address_round(prepared, &schedule)?;
    classify_native_report(&report)?;
    let _original_token: [u8; 8] = require_windows_dns_original(&report, &blackhole)?;
    assert!(matches!(
        report.refresh(),
        Some(AddressRoundRefreshOutcome::Failed(
            PilotError::SourcePolicy(SourcePolicyError::Foreign)
        ))
    ));
    assert!(
        source
            .address_round_for_configuration(&installed, checked_config(&[initial])?)
            .is_ok()
    );
    assert!(matches!(
        source.policy_snapshot(resolved),
        Err(SourcePolicyError::UnknownEndpoint)
    ));
    assert_eq!(observe_queries(&outsider)?.0, 0);
    Ok(())
}

/// Same-set answers preserve order and allow the original issued plan to run.
/// # Errors
/// Preserve fixture, policy, driver and peer observation failures.
/// # Panics
/// Reject reordered effects, authority replacement or spending the successor round.
#[test]
fn reordered_refresh_leaves_the_original_membership_and_order_in_force() -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyError, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let (a, b): (SocketAddr, SocketAddr) = (first.local_addr()?, second.local_addr()?);
    let members: SourceAddressSet = SourceAddressSet::new(&[a, b])?;
    let installed: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, members.clone())?;
    authority.select_initial_round_membership(&installed, members)?;
    let (old, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[a, b])?)?;
    let (prepared, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round_refresh(checked_config(&[a, b])?, &[b, a])?;
    let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
    let report: AddressRoundReport = execute_address_round(prepared, &schedule)?;
    assert!(matches!(
        report.refresh(),
        Some(AddressRoundRefreshOutcome::Unchanged)
    ));
    let _tokens: [[u8; 8]; 2] = require_refresh_timeout_pair(&report, [(a, &first), (b, &second)])?;
    assert!(matches!(
        source.prepare_address_round(checked_config(&[b, a])?),
        Err(PilotError::SourcePolicy(SourcePolicyError::Foreign))
    ));
    let retained: AddressRoundReport = execute_address_round(old, &schedule)?;
    let _tokens: [[u8; 8]; 2] =
        require_refresh_timeout_pair(&retained, [(a, &first), (b, &second)])?;
    let actual: crate::SourceConfigurationSnapshot = source
        .configuration_snapshot()?
        .ok_or(PilotError::InternalState)?;
    assert!(actual.same_configuration(&installed));
    Ok(())
}

/// Reserve every possible attempt before executing either round.
/// # Errors
/// Preserve fixture and source policy failures.
/// # Panics
/// Require exact-budget admission and one-nanosecond-short refusal without traffic.
#[test]
fn refresh_preparation_requires_credit_for_both_rounds() -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let (a, b): (SocketAddr, SocketAddr) = (first.local_addr()?, second.local_addr()?);
    let installed: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&[a, b])?)?;
    authority.select_initial_round_membership(&installed, SourceAddressSet::new(&[a])?)?;

    let request: Duration = Duration::from_millis(200);
    let short: AddressRoundConfig =
        AddressRoundConfig::new(&[a], request, Duration::from_nanos(399_999_999))?;
    assert!(matches!(
        source.prepare_address_round_refresh(short, &[b]),
        Err(PilotError::InvalidTimeout)
    ));
    let exact: AddressRoundConfig =
        AddressRoundConfig::new(&[a], request, Duration::from_millis(400))?;
    let accepted: (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round_refresh(exact, &[b])?;
    drop(accepted);
    assert_eq!(observe_queries(&first)?.0, 0);
    assert_eq!(observe_queries(&second)?.0, 0);
    Ok(())
}

/// Change membership after real registration and call the final send guard.
/// # Errors
/// Preserve native setup, readiness and finite wait failures.
/// # Panics
/// Reject any debit or received packet from the pre-membership slot.
#[test]
fn membership_selected_after_socket_setup_fences_the_actual_final_send() -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyError, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let peer_socket: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peer: SocketAddr = peer_socket.local_addr()?;
    let source: crate::SourceHandle = authority.source(0)?;
    let configuration: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&[peer])?)?;
    let (mut prepared, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[peer])?)?;
    let mode: SourceMode = candidate_mode(prepared.source_policy.as_ref(), peer)?;
    let runtime: tokio::runtime::Runtime = runtime()?;
    let origin: Instant = Instant::now();
    let deadline: Instant = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let context: Arc<RunClockContext> = Arc::new(RunClockContext { origin });
    let entered: tokio::runtime::EnterGuard<'_> = runtime.enter();
    let SetupOutcome::Ready(mut slot): SetupOutcome = setup_address_request_bound(
        peer,
        prepared.packets[0],
        context,
        &mut prepared.control,
        deadline,
        deadline,
        mode,
    )?
    else {
        return Err(io::Error::other("original numeric socket did not reach readiness").into());
    };
    drop(entered);
    runtime.block_on(async {
        tokio::time::timeout_at(TokioInstant::from_std(deadline), slot.socket.writable()).await?
    })?;
    authority.select_initial_round_membership(&configuration, SourceAddressSet::new(&[peer])?)?;
    let checkpoint: Control = attempt_send(&mut slot, deadline, &prepared.control);
    let sent: bool = slot.sent();
    let queries: u16 = observe_queries(&peer_socket)?.0;
    assert!(
        matches!(
            slot.phase,
            crate::Phase::Done(
                TerminalOutcome::SourcePolicy(SourcePolicyError::ConfigurationChanged),
                None
            )
        ),
        "final send accepted an old membership at the same administrative revision: {sent}, {queries}"
    );
    assert!(!checkpoint.stop);
    assert!(!sent);
    assert_eq!(queries, 0);
    let retained: crate::SourcePolicySnapshot = source.policy_snapshot(peer)?;
    assert!(retained.source().floor().is_none() && retained.endpoint().floor().is_none());
    Ok(())
}

/// Send, receive, charge and stage a genuine correlated loopback reply.
/// # Errors
/// Preserve actual socket, runtime, peer join, bounded wait and staging failures.
/// # Panics
/// Require independent query bytes and one charged datagram before publication.
fn stage_actual_round_reply(
    plan: &CandidateSetup,
    control: &mut watch::Receiver<Control>,
    runtime: &tokio::runtime::Runtime,
    peer_socket: UdpSocket,
    kind: ReplyKind,
) -> Check<(LiveSlot, crate::StagedReply)> {
    let entered: tokio::runtime::EnterGuard<'_> = runtime.enter();
    let SetupOutcome::Ready(slot): SetupOutcome = setup_address_request_bound(
        plan.peer,
        plan.packet,
        Arc::clone(&plan.context),
        control,
        plan.request_end,
        plan.round_end,
        plan.mode.clone(),
    )?
    else {
        return Err(io::Error::other("original request did not acquire its socket").into());
    };
    let mut slot: LiveSlot = *slot;
    drop(entered);
    let responder: ReplyPeer = ReplyPeer::spawn(peer_socket, kind)?;
    let mut buffer: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
    let received: Check<(usize, SocketAddr, crate::SoftwareClock)> = runtime.block_on(async {
        let cutoff: TokioInstant = TokioInstant::from_std(plan.request_end);
        tokio::time::timeout_at(cutoff, slot.socket.writable()).await??;
        let _checkpoint: Control = attempt_send(&mut slot, plan.request_end, control);
        let (length, sender): (usize, SocketAddr) =
            tokio::time::timeout_at(cutoff, slot.socket.recv_from(&mut buffer)).await??;
        Ok((length, sender, crate::SoftwareClock::capture()))
    });
    let joined: io::Result<Option<SeenQuery>> = responder.finish();
    let (length, sender, capture): (usize, SocketAddr, crate::SoftwareClock) = received?;
    check_query(&require_query(joined?)?);
    assert_eq!(length, PACKET_BYTES);
    if capture.mono_after >= plan.request_end {
        return Err(
            io::Error::new(io::ErrorKind::TimedOut, "reply capture reached the cutoff").into(),
        );
    }
    assert!(crate::charge_selected_datagram(
        &mut slot,
        &crate::NativeReadOutcome::Datagram {
            length,
            source: sender
        },
    ));
    assert_eq!((slot.received, slot.rejected), (1, 0));
    let staged: Result<crate::StagedReply, crate::Rejection> = crate::stage_reply(
        &slot,
        &buffer[..length],
        sender,
        crate::ApplicationClockCapture::software_only(capture),
        FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?,
    );
    assert!(staged.is_ok(), "the real reply must reach the final guard");
    Ok((slot, staged.map_err(|_| PilotError::InternalState)?))
}

/// Change membership (or keep it current) after staging and before the final guard.
/// # Errors
/// Preserve fixture, staging and real policy failures.
/// # Panics
/// Require the final receive boundary to exercise the selected membership action.
fn membership_at_final_receive(change_membership: bool) -> Check<SlotReport> {
    use crate::{SourceAddressSet, SourcePolicyError, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let peer_socket: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peer: SocketAddr = peer_socket.local_addr()?;
    let source: crate::SourceHandle = authority.source(0)?;
    let members: SourceAddressSet = SourceAddressSet::new(&[peer])?;
    let configuration: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, members.clone())?;
    let (mut prepared, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&[peer])?)?;
    let runtime: tokio::runtime::Runtime = runtime()?;
    let origin: Instant = Instant::now();
    let deadline: Instant = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let plan: CandidateSetup = CandidateSetup {
        peer,
        packet: prepared.packets[0],
        context: Arc::new(RunClockContext { origin }),
        mode: candidate_mode(prepared.source_policy.as_ref(), peer)?,
        request_end: deadline,
        round_end: deadline,
    };
    let (mut slot, staged): (LiveSlot, crate::StagedReply) = stage_actual_round_reply(
        &plan,
        &mut prepared.control,
        &runtime,
        peer_socket,
        ReplyKind::Ordinary,
    )?;
    let mut selection: Option<Result<(), SourcePolicyError>> = None;
    let _checkpoint: Control = super::super::publish_series_reply_observing(
        &mut slot,
        &mut prepared.control,
        Ok(staged),
        deadline,
        || {
            selection = Some(if change_membership {
                authority.select_initial_round_membership(&configuration, members)
            } else {
                Ok(())
            });
        },
        || {},
    );
    selection.ok_or("receiving guard was never reached")??;
    Ok(slot.into_report(0)?)
}

/// Changing membership after staging retires the consumed reply exactly once.
/// # Errors
/// Propagate actual execution or selection failure for either case.
/// # Panics
/// Refuse old history publication and preserve the genuine correlated neighbor.
#[test]
fn membership_selected_after_staging_fences_the_actual_final_receive() -> Check<()> {
    let stale: SlotReport = membership_at_final_receive(true)?;
    assert_eq!(
        stale.source_policy_refusal(),
        Some(crate::SourcePolicyError::ConfigurationChanged),
        "final receive published a reply under the old membership"
    );
    assert!(stale.sent() && stale.facts().is_none());
    assert_eq!((stale.received(), stale.rejected()), (1, 1));
    let valid: SlotReport = membership_at_final_receive(false)?;
    assert_eq!(valid.status(), Status::Header);
    assert!(valid.sent() && valid.facts().is_some());
    assert_eq!((valid.received(), valid.rejected()), (1, 0));
    Ok(())
}

/// A real staged RATE can publish only while the original configured cutoff is live.
/// # Errors
/// Preserve preparation, real datagram, cutoff observation and transfer failures.
/// # Panics
/// Require one charge, the actual timeout/control history and matching policy effects.
#[test]
fn configured_round_original_cutoff_fences_the_actual_final_rate() -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyLimits, SourcePolicySnapshot};

    for delay_commit in [false, true] {
        let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
            SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_millis(4))?,
        )?;
        let live: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let peer: SocketAddr = live.local_addr()?;
        let source: crate::SourceHandle = authority.source(0)?;
        let current: crate::SourceConfigurationSnapshot =
            authority.install_source_configuration(&source, SourceAddressSet::new(&[peer])?)?;
        let config: AddressRoundConfig =
            AddressRoundConfig::new(&[peer], Duration::from_secs(3), Duration::from_secs(6))?;
        let bound: ConfiguredAddressRound =
            source.address_round_for_configuration(&current, config)?;
        let runtime: tokio::runtime::Runtime = runtime()?;
        let cutoff: Instant = Instant::now()
            .checked_add(Duration::from_secs(1))
            .ok_or(PilotError::DeadlineOverflow)?;
        let (mut prepared, _): (PreparedAddressRound, ControlHandle) = bound
            .prepare_before_with_entropy(cutoff, |entropy| {
                fixed_entropy(entropy);
                Ok(())
            })?
            .ok_or(PilotError::InternalState)?;
        assert_eq!(prepared.original_cutoff, Some(cutoff));
        let deadline: Instant = prepared.original_cutoff.ok_or(PilotError::InternalState)?;
        let context: Arc<RunClockContext> = Arc::new(RunClockContext {
            origin: Instant::now(),
        });
        let mut progress: Progress<'_> = Progress::new(&prepared.config, deadline);
        let claim: progress::Claim<'_, '_> = progress
            .claim_next(Instant::now())?
            .ok_or(PilotError::InternalState)?;
        let plan: CandidateSetup = checked_candidate_setup(&prepared, &claim, &context, deadline)?;
        assert_eq!((plan.request_end, plan.round_end), (cutoff, cutoff));
        let (mut slot, staged): (LiveSlot, crate::StagedReply) = stage_actual_round_reply(
            &plan,
            &mut prepared.control,
            &runtime,
            live,
            ReplyKind::Control,
        )?;
        let before: SourcePolicySnapshot = source.policy_snapshot(peer)?;
        for record in [before.source(), before.endpoint()] {
            assert_eq!(record.interval(), Duration::from_millis(1));
            assert!(
                record.floor().is_some(),
                "the actual send did not debit policy"
            );
        }

        let mut observation: Option<Result<(), PilotError>> = None;
        let _checkpoint: Control = super::super::publish_series_reply_observing(
            &mut slot,
            &mut prepared.control,
            Ok(staged),
            plan.request_end,
            || {
                observation = Some(if delay_commit {
                    crate::processing_guard_tests::observe_final_reply_cutoff(cutoff)
                } else {
                    Ok(())
                });
            },
            || {},
        );
        observation.ok_or("staged RATE did not reach its final receive guard")??;
        let mut round: AddressRoundReport = AddressRoundReport::empty(None);
        let end: Option<AddressRoundEnd> = transfer_candidate_report(
            slot,
            claim,
            &mut round,
            &mut prepared.control,
            &plan,
            &mut |_, _| {},
        )?;
        assert_eq!(round.attempts().len(), 1);
        let attempt: &AddressAttempt = &round.attempts()[0];
        assert_eq!(attempt.peer(), peer);
        assert_final_rate_policy(
            &before,
            &source.policy_snapshot(peer)?,
            attempt.report(),
            end,
            delay_commit,
        );
    }
    Ok(())
}

/// Select whether the actual policy cell is free, released promptly or held past expiry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RoundReplyPolicy {
    /// The final guard can acquire the original cell immediately.
    Free,
    /// A separate holder releases the cell after the original guarded attempt.
    Release,
    /// The holder keeps the cell until the actual round owner returns.
    Cutoff,
}

/// A finite bound for each cross-thread fixture observation.
const ROUND_REPLY_WAIT: Duration = Duration::from_secs(5);

/// Deliver one real RATE through the address-round driver under each final policy schedule.
/// # Errors
/// Preserve actual socket, stage, holder, runtime and report failures.
/// # Panics
/// Reject an incorrect transfer, renewed cutoff, changed receive charge or successor query.
#[test]
fn configured_address_round_keeps_rate_through_final_policy_contention() -> Check<()> {
    for policy in [
        RoundReplyPolicy::Free,
        RoundReplyPolicy::Release,
        RoundReplyPolicy::Cutoff,
    ] {
        observe_contended_round_reply(policy)?;
    }
    Ok(())
}

/// Run the genuine configured-round candidate and native peer for one selected schedule.
/// # Errors
/// Preserve actual setup, socket and joined worker failures.
/// # Panics
/// Refuse unstaged controls, lost original send custody or inconsistent terminal accounting.
fn observe_contended_round_reply(policy: RoundReplyPolicy) -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyLimits};
    use std::sync::mpsc;

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let live: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let original: UdpSocket = live.try_clone()?;
    let peer: SocketAddr = live.local_addr()?;
    let alternative: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers: [SocketAddr; 2] = [peer, alternative.local_addr()?];
    let source: crate::SourceHandle = authority.source(0)?;
    let current: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&peers)?)?;
    let config: AddressRoundConfig =
        AddressRoundConfig::new(&peers, Duration::from_secs(4), Duration::from_secs(8))?;
    let bound: ConfiguredAddressRound = source.address_round_for_configuration(&current, config)?;
    let runtime: tokio::runtime::Runtime = runtime()?;
    let origin: Instant = Instant::now();
    let cutoff: Instant = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let (prepared, control): (PreparedAddressRound, ControlHandle) = bound
        .prepare_before_with_entropy(cutoff, |entropy| {
            fixed_entropy(entropy);
            Ok(())
        })?
        .ok_or(PilotError::InternalState)?;
    assert_eq!(prepared.original_cutoff, Some(cutoff));
    let bindings: Option<RoundBindings> = prepared.source_policy.clone();
    let binding: crate::source_policy::SourceBinding = source.bind(peer)?;
    let responder: ReplyPeer = ReplyPeer::spawn(live, ReplyKind::Control)?;
    let (mark, stages) = mpsc::sync_channel(2);
    let (ready, guard_ready) = mpsc::sync_channel(1);
    let (returned, done) = mpsc::sync_channel(1);
    let mut observer = Some(round_reply_observer(mark, guard_ready, cutoff));
    let (report, returned_at, released_at): (AddressRoundReport, Instant, Instant) =
        thread::scope(|scope| -> Check<_> {
            let holder: thread::ScopedJoinHandle<'_, io::Result<Instant>> =
                scope.spawn(move || {
                    hold_policy_for_round_reply(policy, &binding, &stages, &ready, &done)
                });
            let report: AddressRoundReport = runtime.block_on(run_round_with(
                prepared,
                origin,
                cutoff,
                &mut |destination, packet, context, receiver, request_end, round_end| {
                    let mode: SourceMode = candidate_mode(bindings.as_ref(), destination)?;
                    let mut outcome: SetupOutcome = setup_address_request_bound(
                        destination,
                        packet,
                        context,
                        receiver,
                        request_end,
                        round_end,
                        mode,
                    )?;
                    if let SetupOutcome::Ready(slot) = &mut outcome
                        && destination == peer
                        && let Some(observe) = observer.take()
                    {
                        crate::series::observe_slot_final_guards(slot, &control, observe);
                    }
                    Ok(outcome)
                },
                &mut |_, _| {},
            ));
            let returned_at: Instant = Instant::now();
            if policy == RoundReplyPolicy::Cutoff {
                returned.try_send(())?;
            }
            let released_at: Instant = holder
                .join()
                .map_err(|_| "final round policy holder panicked")??;
            Ok((report, returned_at, released_at))
        })?;
    check_query(&require_query(responder.finish()?)?);
    assert_eq!(observe_queries(&original)?.0, 0);
    assert_eq!(observe_queries(&alternative)?.0, 0);
    let snapshot: crate::SourcePolicySnapshot = source.policy_snapshot(peer)?;
    check_contended_round_history(
        policy,
        &report,
        &snapshot,
        peer,
        cutoff,
        returned_at,
        released_at,
    )
}

/// Keep the actual attempt between the holder's ready and release signals.
/// # Panics
/// Fails if the controlled attempt did not reach the guard before the cutoff.
fn round_reply_observer(
    mark: std::sync::mpsc::SyncSender<bool>,
    ready: std::sync::mpsc::Receiver<()>,
    cutoff: Instant,
) -> impl Fn(crate::series::TestFinalGuardEvent, &ControlHandle) + Send + Sync + 'static {
    use crate::series::TestFinalGuardEvent;
    let ready: std::sync::Mutex<std::sync::mpsc::Receiver<()>> = std::sync::Mutex::new(ready);
    move |event, _| match event {
        TestFinalGuardEvent::ReplyBefore => {
            assert!(mark.try_send(false).is_ok());
            assert!(
                ready
                    .lock()
                    .is_ok_and(|receiver| receiver.recv_timeout(ROUND_REPLY_WAIT).is_ok())
            );
        }
        TestFinalGuardEvent::ReplyAfter => {
            assert!(
                Instant::now() < cutoff,
                "final policy attempt missed the cutoff"
            );
            assert!(mark.try_send(true).is_ok());
        }
        TestFinalGuardEvent::WritableBefore | TestFinalGuardEvent::WritableAfter => {}
    }
}

/// Synchronize exactly one actual policy guard with the staged reply.
/// # Errors
/// Preserve a missing checkpoint, an observation timeout or a policy-lock refusal.
fn hold_policy_for_round_reply(
    policy: RoundReplyPolicy,
    binding: &crate::source_policy::SourceBinding,
    stages: &std::sync::mpsc::Receiver<bool>,
    ready: &std::sync::mpsc::SyncSender<()>,
    done: &std::sync::mpsc::Receiver<()>,
) -> io::Result<Instant> {
    if stages
        .recv_timeout(ROUND_REPLY_WAIT)
        .map_err(io::Error::other)?
    {
        return Err(io::Error::other("unexpected first policy checkpoint"));
    }
    let held = || -> io::Result<()> {
        ready.try_send(()).map_err(io::Error::other)?;
        if !stages
            .recv_timeout(ROUND_REPLY_WAIT)
            .map_err(io::Error::other)?
        {
            return Err(io::Error::other("unexpected final policy checkpoint"));
        }
        if policy == RoundReplyPolicy::Cutoff {
            done.recv_timeout(ROUND_REPLY_WAIT)
                .map_err(io::Error::other)?;
        }
        Ok(())
    };
    if policy == RoundReplyPolicy::Free {
        held()?;
    } else {
        crate::source_policy::fixture_while_locked(binding, held).map_err(io::Error::other)??;
    }
    Ok(Instant::now())
}

/// Check the one original transfer and both actual policy records.
/// # Errors
/// Refuses a missing or substituted original attempt.
/// # Panics
/// Reject missed contention, expired publication, duplicate charge or renewed timing.
fn check_contended_round_history(
    policy: RoundReplyPolicy,
    round: &AddressRoundReport,
    snapshot: &crate::SourcePolicySnapshot,
    peer: SocketAddr,
    cutoff: Instant,
    returned_at: Instant,
    released_at: Instant,
) -> Check<()> {
    assert!(round.primary_error().is_none());
    assert!(round.policy_refusals().is_empty());
    let [attempt]: &[AddressAttempt] = round.attempts() else {
        return Err("the original round must transfer exactly one attempt".into());
    };
    if attempt.peer() != peer {
        return Err("the original report names another destination".into());
    }
    let applied: bool = policy != RoundReplyPolicy::Cutoff;
    let report: &SlotReport = attempt.report();
    assert!(report.sent() && report.facts().is_none());
    assert_eq!(report.received(), 1, "{policy:?}");
    assert_eq!(report.rejected(), u16::from(!applied), "{policy:?}");
    if applied {
        assert!(returned_at < cutoff, "{policy:?}");
        assert_eq!(round.end(), AddressRoundEnd::Control, "{policy:?}");
        assert_eq!(report.status(), Status::Control, "{policy:?}");
        assert_eq!(report.control_code(), Some(u32::from_be_bytes(*b"RATE")));
    } else {
        assert!(returned_at >= cutoff && released_at >= returned_at);
        assert!(returned_at.duration_since(cutoff) < Duration::from_secs(1));
        assert_eq!(round.end(), AddressRoundEnd::Deadline);
        assert_eq!(report.status(), Status::Timeout);
        assert_eq!(report.control_code(), None);
    }
    for record in [snapshot.source(), snapshot.endpoint()] {
        assert_eq!(
            record.interval(),
            Duration::from_millis(if applied { 2 } else { 1 })
        );
        assert!(
            record.floor().is_some(),
            "the actual send must retain its debit"
        );
    }
    Ok(())
}

/// Check terminal accounting and both actual managed RATE records.
/// # Panics
/// Reject an uncharged late reply, a late RATE effect or a lost healthy effect.
fn assert_final_rate_policy(
    before: &crate::SourcePolicySnapshot,
    after: &crate::SourcePolicySnapshot,
    report: &SlotReport,
    end: Option<AddressRoundEnd>,
    delay_commit: bool,
) {
    assert!(report.sent() && report.facts().is_none());
    assert_eq!(report.received(), 1);
    if delay_commit {
        assert_eq!(end, Some(AddressRoundEnd::Deadline));
        assert_eq!(report.status(), Status::Timeout);
        assert_eq!(report.rejected(), 1);
        assert_eq!(report.control_code(), None);
        assert_preserved_restrictions(before, after);
    } else {
        assert_eq!(end, Some(AddressRoundEnd::Control));
        assert_eq!(report.status(), Status::Control);
        assert_eq!(report.rejected(), 0);
        assert_eq!(report.control_code(), Some(u32::from_be_bytes(*b"RATE")));
        for (prior, current) in [
            (before.source(), after.source()),
            (before.endpoint(), after.endpoint()),
        ] {
            assert_eq!(current.interval(), Duration::from_millis(2));
            assert!(current.floor() > prior.floor());
            assert_eq!(current.revision(), prior.revision() + 1);
        }
    }
}

/// Rejected packets leave the actual first request available to its valid neighbor.
/// # Errors
/// Preserve native fixture/driver failure after joining the peer.
/// # Panics
/// Require both independent rejections, one first-address reply and no successor.
#[test]
fn wrong_origin_and_mode_do_not_advance_before_the_valid_reply() -> Check<()> {
    drop(runtime()?);
    let first = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let next = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers = [first.local_addr()?, next.local_addr()?];
    let (prepared, _control) = prepare_address_round(checked_config(&peers)?)?;
    let schedule = product_ok(ControlSchedule::new(None, None), "quiet schedule refused")?;
    let responder = ReplyPeer::spawn(first, ReplyKind::RejectedThenOrdinary)?;
    let result = execute_address_round(prepared, &schedule);
    let seen = responder.finish();
    let (report, seen) = joined_result(result, seen)?;
    check_query(&require_query(seen)?);
    assert_eq!(report.end(), AddressRoundEnd::Reply);
    assert_eq!(report.attempts().len(), 1);
    let record = report
        .attempts()
        .first()
        .ok_or_else(|| io::Error::other("header record absent"))?;
    assert_eq!(record.report().status(), Status::Header);
    assert_eq!(record.report().rejected(), 2);
    assert_eq!(record.report().received(), 3);
    assert_eq!(observe_queries(&next)?.0, 0);
    Ok(())
}

/// Preserve a matching reply's original capture even when its time quality is refused.
/// # Errors
/// Preserve native driver, peer, report and missing-capture failures.
/// # Panics
/// Reject a changed capture, receive count or terminal outcome for either peer reply.
#[test]
fn correlated_receive_capture_survives_quality_rejection() -> Check<()> {
    drop(runtime()?);
    for (kind, end, status, rejection) in [
        (
            ReplyKind::Ordinary,
            AddressRoundEnd::Reply,
            Status::Header,
            None,
        ),
        (
            ReplyKind::Unsynchronized,
            AddressRoundEnd::Exhausted,
            Status::Timeout,
            Some(crate::Rejection::Quality),
        ),
    ] {
        let socket: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let peer: SocketAddr = socket.local_addr()?;
        let config: AddressRoundConfig =
            AddressRoundConfig::new(&[peer], Duration::from_secs(1), Duration::from_secs(2))?;
        let (prepared, _control): (PreparedAddressRound, ControlHandle) =
            prepare_address_round(config)?;
        let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
        let responder: ReplyPeer = ReplyPeer::spawn(socket, kind)?;
        let result: Result<AddressRoundReport, PilotError> =
            execute_address_round(prepared, &schedule);
        let (report, seen): (AddressRoundReport, Option<SeenQuery>) =
            joined_result(result, responder.finish())?;
        let query: SeenQuery = require_query(seen)?;
        check_query(&query);

        assert_eq!(report.round_end(), end);
        let [attempt]: &[AddressAttempt] = report.attempts() else {
            return Err(io::Error::other("expected one original receive attempt").into());
        };
        let slot: &SlotReport = attempt.report();
        assert_eq!(slot.status(), status);
        assert_eq!(slot.received(), 1);
        assert_eq!(slot.rejected(), u16::from(rejection.is_some()));
        assert_eq!(slot.last_rejection(), rejection);
        let timing: crate::CorrelatedResponseTiming = slot
            .first_correlated_response_timing()
            .ok_or("matching v4 server reply did not retain its capture")?;
        let [opening, closing]: [Instant; 2] = timing.capture();
        assert_eq!(timing.cutoff(), attempt.window().cutoff());
        assert!(query.received <= opening && opening <= closing);
        assert!(closing < timing.cutoff() && closing <= attempt.terminal_at());
        let facts: Option<&crate::TransportFacts> = slot.facts();
        assert_eq!(facts.is_none(), rejection.is_some());
        if let Some(facts) = facts {
            let committed: crate::SoftwareClock = facts.read_return();
            assert_eq!(
                [opening, closing],
                [committed.monotonic(), committed.monotonic_after()]
            );
        }
    }
    Ok(())
}

/// Exhaustion records every original candidate once and preserves distinct tokens.
/// # Errors
/// Preserve actual socket/preparation/driver/observation failures.
/// # Panics
/// Require three real timeout queries, stable order and no extra send per address.
#[test]
fn three_blackholes_exhaust_exactly_the_frozen_set() -> Check<()> {
    drop(runtime()?);
    let sockets = [
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
    ];
    let peers = [
        sockets[0].local_addr()?,
        sockets[1].local_addr()?,
        sockets[2].local_addr()?,
    ];
    let (prepared, _control) = prepare_address_round(checked_config(&peers)?)?;
    let schedule = product_ok(ControlSchedule::new(None, None), "quiet schedule refused")?;
    let report = execute_address_round(prepared, &schedule)?;
    classify_native_report(&report)?;
    assert_eq!(report.end(), AddressRoundEnd::Exhausted);
    assert_eq!(report.attempts().len(), 3);
    let mut tokens = Vec::new();
    for ((attempt, socket), peer) in report.attempts().iter().zip(&sockets).zip(peers) {
        assert_eq!(attempt.peer(), peer);
        assert_eq!(attempt.report().status(), Status::Timeout);
        assert!(attempt.report().sent());
        let (count, token) = observe_queries(socket)?;
        assert_eq!(count, 1);
        assert!(token.iter().any(|byte| *byte != 0));
        assert!(
            !tokens.contains(&token),
            "request token was reused across addresses"
        );
        tokens.push(token);
    }
    Ok(())
}

/// A control admitted before execution creates no socket attempt or datagram.
/// # Errors
/// Preserve actual fixture/preparation/control/driver failure.
/// # Panics
/// Require distinct stop/invalidation summaries, zero history and zero traffic.
#[test]
fn preexisting_stop_and_invalidation_prevent_every_send() -> Check<()> {
    drop(runtime()?);
    for invalidated in [false, true] {
        let socket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let peer = socket.local_addr()?;
        let (prepared, control) = prepare_address_round(checked_config(&[peer])?)?;
        if invalidated {
            control.invalidate()?;
        } else {
            control.stop();
        }
        let schedule = product_ok(ControlSchedule::new(None, None), "quiet schedule refused")?;
        let report = execute_address_round(prepared, &schedule)?;
        classify_native_report(&report)?;
        assert_eq!(
            report.end(),
            if invalidated {
                AddressRoundEnd::Stale
            } else {
                AddressRoundEnd::Stopped
            }
        );
        assert!(!report.driver_entered());
        assert!(report.attempts().is_empty());
        assert!(report.primary_error().is_none());
        assert_eq!(observe_queries(&socket)?.0, 0);
    }
    Ok(())
}

/// An already retired round needs no resolution slot. A live neighbor still
/// observes the competing owner's permit and cannot issue a second query.
/// # Errors
/// Preserve original fixture, binding, preparation and execution failures.
/// # Panics
/// Require the prior control, exact refresh disposition and no driver or send.
#[test]
fn retired_round_precedes_resolution_contention() -> Check<()> {
    use crate::{SourceAddressSet, SourcePolicyLimits};

    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let socket: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers: [SocketAddr; 1] = [socket.local_addr()?];
    let installed: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, SourceAddressSet::new(&peers)?)?;
    authority.select_initial_round_membership(&installed, SourceAddressSet::new(&peers)?)?;
    let (other, _): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&peers)?)?;
    let _permit: tokio::sync::OwnedSemaphorePermit = other
        .source_policy
        .as_ref()
        .ok_or(PilotError::InternalState)?
        .reserve_resolution_driver()?
        .ok_or(PilotError::InternalState)?;
    let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
    for expected in [
        None,
        Some(AddressRoundEnd::Stopped),
        Some(AddressRoundEnd::Stale),
    ] {
        let (prepared, control): (PreparedAddressRound, ControlHandle) =
            source.prepare_address_round_refresh(checked_config(&peers)?, &peers)?;
        if expected == Some(AddressRoundEnd::Stopped) {
            control.stop();
        } else if expected.is_some() {
            control.invalidate()?;
        }
        let report: AddressRoundReport = execute_address_round(prepared, &schedule)?;
        assert!(!report.driver_entered());
        assert!(report.attempts().is_empty());
        assert!(report.unreported_attempt().is_none());
        assert!(report.cleanup_errors().iter().all(Option::is_none));
        assert_round_source(&report, &installed);
        if let Some(end) = expected {
            assert_eq!(report.end(), end);
            assert!(report.primary_error().is_none());
            assert!(
                matches!(report.refresh(), Some(AddressRoundRefreshOutcome::Retired(actual)) if *actual == end)
            );
        } else {
            assert_eq!(report.end(), AddressRoundEnd::Failure);
            assert!(matches!(
                report.primary_error(),
                Some(PilotError::ResolutionBusy)
            ));
            assert!(report.refresh().is_none());
        }
        assert_eq!(observe_queries(&socket)?.0, 0);
    }
    Ok(())
}

/// A genuine terminal header and its summary survive later control and cleanup errors.
/// # Errors
/// Preserve actual runtime, peer, control and driver failures after joining.
/// # Panics
/// Require the exact historical header and phase-dependent current summary.
#[test]
fn actual_header_survives_stop_and_invalidation_at_the_final_checkpoint() -> Check<()> {
    let invalidation_cases: [bool; 2] = [false, true];
    let checkpoints: [RoundCheckpoint; 2] = [RoundCheckpoint::Before, RoundCheckpoint::After];
    for invalidated in invalidation_cases {
        for phase in checkpoints {
            let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
            let next: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
            let peers: [SocketAddr; 2] = [first.local_addr()?, next.local_addr()?];
            let (prepared, control): (PreparedAddressRound, ControlHandle) =
                prepare_address_round(checked_config(&peers)?)?;
            let runtime: tokio::runtime::Runtime = runtime()?;
            let origin: Instant = Instant::now();
            let deadline: Instant = origin
                .checked_add(Duration::from_secs(2))
                .ok_or(PilotError::DeadlineOverflow)?;
            let responder: ReplyPeer = ReplyPeer::spawn(first, ReplyKind::Ordinary)?;
            let mut control_failure: Option<PilotError> = None;
            let mut seen_checkpoint: bool = false;
            let report: AddressRoundReport = runtime.block_on(run_round_with(
                prepared,
                origin,
                deadline,
                &mut setup_address_request,
                &mut |index: u8, reached: RoundCheckpoint| {
                    if index == 0 && reached == phase {
                        seen_checkpoint = true;
                        if invalidated {
                            control_failure = control.invalidate().err();
                        } else {
                            control.stop();
                        }
                    }
                },
            ));
            let seen: io::Result<Option<SeenQuery>> = responder.finish();
            let (report, seen): (AddressRoundReport, Option<SeenQuery>) =
                joined_result(Ok(report), seen)?;
            if let Some(error) = control_failure {
                return Err(error.into());
            }
            check_query(&require_query(seen)?);
            assert!(
                seen_checkpoint,
                "actual driver omitted the terminal checkpoint"
            );
            assert_eq!(report.attempts().len(), 1);
            let actual: &AddressAttempt = report
                .attempts()
                .first()
                .ok_or_else(|| io::Error::other("historical header absent"))?;
            assert_eq!(actual.report().status(), Status::Header);
            assert!(actual.report().facts().is_some());
            if phase == RoundCheckpoint::After {
                assert_eq!(report.round_end(), AddressRoundEnd::Reply);
                assert_eq!(report.end(), AddressRoundEnd::Reply);
                if invalidated {
                    check_reply_retained_after_failed_invalidation(report, &control, &runtime)?;
                }
            } else {
                let expected: AddressRoundEnd = if invalidated {
                    AddressRoundEnd::Stale
                } else {
                    AddressRoundEnd::Stopped
                };
                assert_eq!(report.round_end(), expected);
                assert_eq!(report.end(), expected);
            }
            assert_eq!(observe_queries(&next)?.0, 0);
        }
    }
    Ok(())
}

/// Reap a genuine action error on the same watch after the real reply checkpoint.
/// The private epoch seed exercises exhaustion without simulating 2^64 changes.
/// # Errors
/// Preserve fixture failures and an absent retained header.
/// # Panics
/// Require the original decision and header beside the actual cleanup error.
fn check_reply_retained_after_failed_invalidation(
    report: AddressRoundReport,
    control: &ControlHandle,
    runtime: &tokio::runtime::Runtime,
) -> Check<()> {
    control
        .sender
        .send_modify(|state: &mut Control| state.epoch = u64::MAX);
    let mut observer: watch::Receiver<Control> = control.sender.subscribe();
    let reaped: Result<(), PilotError> =
        runtime.block_on(reap_future_invalidation(control, &mut observer))?;
    assert!(observer.borrow().stop);
    assert!(matches!(reaped, Err(PilotError::GenerationExhausted)));
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    assert_eq!(control.sender.sender_count(), 1);
    let report: AddressRoundReport = reconcile_cleanup(report, Ok(()), reaped);
    assert_eq!(report.end(), AddressRoundEnd::Failure);
    assert_eq!(
        report.round_end(),
        AddressRoundEnd::Reply,
        "timer cleanup must preserve the serialized round decision"
    );
    assert_eq!(
        report
            .cleanup_errors()
            .map(|cause: Option<FailureSummary>| cause.map(FailureSummary::code)),
        [None, Some("generation_exhausted")]
    );
    assert!(report.primary_error().is_none());
    let [retained]: &[AddressAttempt] = report.attempts() else {
        return Err(io::Error::other("cleanup lost the historical header").into());
    };
    assert_eq!(retained.report().status(), Status::Header);
    assert!(retained.report().facts().is_some());
    Ok(())
}

/// Actual native setup followed by control cannot escape through a stale send.
/// # Errors
/// Preserve native socket/runtime/preparation and control failures.
/// # Panics
/// Require one retired historical attempt and no actual received query.
#[test]
fn control_after_actual_setup_prevents_the_first_native_send() -> Check<()> {
    for invalidated in [false, true] {
        let socket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let peer = socket.local_addr()?;
        let (prepared, control) = prepare_address_round(checked_config(&[peer])?)?;
        let runtime = runtime()?;
        let origin = Instant::now();
        let deadline = origin
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        let mut control_failure = None;
        let mut setup_count = 0_u8;
        let report = runtime.block_on(run_round_with(
            prepared,
            origin,
            deadline,
            &mut |destination, packet, context, receiver, request_end, round_end| {
                let outcome = setup_address_request(
                    destination,
                    packet,
                    context,
                    receiver,
                    request_end,
                    round_end,
                )?;
                setup_count += 1;
                if invalidated {
                    control_failure = control.invalidate().err();
                } else {
                    control.stop();
                }
                Ok(outcome)
            },
            &mut |_, _| {},
        ));
        drop(runtime);
        classify_native_report(&report)?;
        if let Some(error) = control_failure {
            return Err(error.into());
        }
        assert_eq!(setup_count, 1);
        assert_eq!(
            report.end(),
            if invalidated {
                AddressRoundEnd::Stale
            } else {
                AddressRoundEnd::Stopped
            }
        );
        assert_eq!(report.attempts().len(), 1);
        let first = report
            .attempts()
            .first()
            .ok_or_else(|| io::Error::other("retired attempt absent"))?;
        assert_eq!(
            first.report().status(),
            if invalidated {
                Status::Stale
            } else {
                Status::Stopped
            }
        );
        assert!(!first.report().sent());
        assert_eq!(observe_queries(&socket)?.0, 0);
    }
    Ok(())
}

/// An unmanaged setup error is not permission to enter managed contention recovery.
/// # Errors
/// Preserve actual checked preparation/runtime and quiet-peer observation errors.
/// # Panics
/// Reject changed typed attribution, retries, publication or native sends.
fn assert_unmanaged_setup_policy_error(cause: crate::SourcePolicyError) -> Check<()> {
    let socket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peer = socket.local_addr()?;
    let (prepared, control) = prepare_address_round(checked_config(&[peer])?)?;
    assert!(prepared.source_policy.is_none());
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut calls = 0;
    let report = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |_, _, _, _, _, _| {
            calls += 1;
            Err(PilotError::SourcePolicy(cause))
        },
        &mut |_, _| {},
    ));
    drop((runtime, control));
    assert_eq!(calls, 1, "unmanaged setup error must not retry");
    assert_eq!(report.end(), AddressRoundEnd::Failure);
    assert!(
        matches!(report.primary_error(), Some(PilotError::SourcePolicy(actual)) if actual == cause),
        "unmanaged setup must preserve its original typed policy error"
    );
    assert!(report.attempts().is_empty() && report.policy_refusals().is_empty());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(observe_queries(&socket)?.0, 0);
    Ok(())
}

/// A second setup error retains the first actual timeout and stops further setup.
/// The injected error is a captured native refusal, not a claimed failure of the
/// default ephemeral-bind adapter.
/// # Errors
/// Preserve native fixture/runtime failure or an unexpected actual first setup error.
/// # Panics
/// Require one real first query, unchanged primary attribution and no later query.
#[test]
fn setup_failure_retains_prior_timeout_and_the_actual_injected_cause() -> Check<()> {
    for cause in [
        crate::SourcePolicyError::Contended,
        crate::SourcePolicyError::Poisoned,
    ] {
        assert_unmanaged_setup_policy_error(cause)?;
    }
    let sockets = [
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
    ];
    let peers = [
        sockets[0].local_addr()?,
        sockets[1].local_addr()?,
        sockets[2].local_addr()?,
    ];
    let actual = occupied_bind_refusal()?;
    let cause = IoCause::capture(&actual);
    let (prepared, _control) = prepare_address_round(checked_config(&peers)?)?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut setup_count = 0_u8;
    let mut unexpected_setup_error = None;
    let report = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |destination, packet, context, receiver, request_end, round_end| {
            setup_count += 1;
            if setup_count == 2 {
                return Err(PilotError::Bind(cause));
            }
            let result = setup_address_request(
                destination,
                packet,
                context,
                receiver,
                request_end,
                round_end,
            );
            if let Err(error) = &result {
                unexpected_setup_error = Some(*error);
            }
            result
        },
        &mut |_, _| {},
    ));
    drop(runtime);
    if let Some(error) = unexpected_setup_error {
        return Err(error.into());
    }
    for attempt in report.attempts() {
        if attempt.report().status() == Status::Io {
            let actual = attempt.report().io_cause();
            eprintln!(
                "ADDRESS_ROUND_UNEXPECTED_ATTEMPT kind={:?} native_code={:?}",
                actual.map(IoCause::kind),
                actual.and_then(IoCause::native_code)
            );
            return Err(
                io::Error::other("actual first attempt failed before injected setup").into(),
            );
        }
    }
    assert_eq!(setup_count, 2);
    assert_eq!(report.end(), AddressRoundEnd::Failure);
    assert_eq!(report.attempts().len(), 1);
    assert!(matches!(report.primary_error(), Some(PilotError::Bind(_))));
    let Some(PilotError::Bind(primary)) = report.primary_error() else {
        return Err(io::Error::other("injected native primary absent").into());
    };
    assert_eq!(primary.kind(), cause.kind());
    assert_eq!(primary.native_code(), cause.native_code());
    let first = report
        .attempts()
        .first()
        .ok_or_else(|| io::Error::other("prior timeout absent"))?;
    assert_eq!(first.report().status(), Status::Timeout);
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(observe_queries(&sockets[0])?.0, 1);
    assert_eq!(observe_queries(&sockets[1])?.0, 0);
    assert_eq!(observe_queries(&sockets[2])?.0, 0);
    Ok(())
}

/// Keep the first transferred timeout as the lower bound of the next claim.
/// Only the local claim clock is scripted. Both sockets and send paths are real.
/// # Errors
/// Preserve original preparation, control, clock, runtime and peer failures.
/// # Panics
/// Fail on a changed predecessor, wrong retirement reason or unexpected setup or send.
#[test]
fn next_claim_cannot_precede_the_last_terminal_attempt() -> Check<()> {
    use std::cmp::Ordering::{Equal, Greater, Less};

    use AddressRoundEnd::{Exhausted, Failure, Stale, Stopped};

    for (relation, end) in [
        (Equal, Exhausted),
        (Greater, Exhausted),
        (Less, Stopped),
        (Less, Stale),
        (Less, Failure),
    ] {
        check_next_claim(relation, end)?;
    }
    Ok(())
}

/// Drive one two-peer history. Stop and invalidation precede the second claim.
/// # Errors
/// Preserve control, peer, native setup and checked clock failures.
/// # Panics
/// Fail if the driver consumes a different reading, changes history or starts excess work.
fn check_next_claim(relation: std::cmp::Ordering, end: AddressRoundEnd) -> Check<()> {
    let sockets: [UdpSocket; 2] = [
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
    ];
    let peers: [SocketAddr; 2] = [sockets[0].local_addr()?, sockets[1].local_addr()?];
    let (prepared, control): (PreparedAddressRound, ControlHandle) =
        prepare_with_policy(checked_config(&peers)?, None, |bytes| {
            fixed_entropy(bytes);
            Ok(())
        })?;
    let runtime: tokio::runtime::Runtime = runtime()?;
    let origin: Instant = Instant::now();
    let deadline: Instant = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let tick: Duration = Duration::from_nanos(1);
    let mut setups: usize = 0;
    let mut second_read: Option<(Instant, Instant)> = None;
    let mut invalidation: Result<(), PilotError> = Ok(());
    let report: AddressRoundReport = runtime.block_on(run_round_with_clock(
        prepared,
        origin,
        deadline,
        &mut |peer, packet, context, receiver, request_end, round_end| {
            assert_eq!(round_end, deadline);
            setups += 1;
            setup_address_request(peer, packet, context, receiver, request_end, round_end)
        },
        &mut |index: u8, stage: RoundCheckpoint| {
            if index == 0 && stage == RoundCheckpoint::After {
                match end {
                    AddressRoundEnd::Stopped => control.stop(),
                    AddressRoundEnd::Stale => invalidation = control.invalidate(),
                    _ => (),
                }
            }
        },
        |attempts: &[AddressAttempt]| {
            let [first] = attempts else {
                return Ok(Instant::now());
            };
            let terminal: Instant = first.terminal_at();
            let reading: Instant = match relation {
                std::cmp::Ordering::Less => terminal.checked_sub(tick),
                std::cmp::Ordering::Equal => Some(terminal),
                std::cmp::Ordering::Greater => terminal.checked_add(tick),
            }
            .ok_or(PilotError::DeadlineOverflow)?;
            assert!(second_read.replace((terminal, reading)).is_none());
            Ok(reading)
        },
    ));
    invalidation?;
    drop(runtime);
    classify_native_report(&report)?;
    let first: &AddressAttempt = report.attempts().first().ok_or("missing prior timeout")?;
    assert_eq!(first.peer(), peers[0]);
    assert_eq!(first.report().status(), Status::Timeout);
    assert!(first.report().sent());
    assert_eq!(observe_queries(&sockets[0])?, (1, [1; 8]));
    assert!(report.unreported_attempt().is_none());
    assert!(report.policy_refusals().is_empty() && report.bind_refusals().is_empty());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    if matches!(end, AddressRoundEnd::Stopped | AddressRoundEnd::Stale) {
        assert_eq!(second_read, None);
    } else {
        let (prior, read): (Instant, Instant) = second_read.ok_or("missing successor read")?;
        assert_eq!(prior, first.terminal_at());
        assert_eq!(read.cmp(&prior), relation);
        if end == AddressRoundEnd::Exhausted {
            let second: &AddressAttempt =
                report.attempts().get(1).ok_or("missing second timeout")?;
            assert_eq!(second.window().claimed_at(), read);
            assert!(
                read <= second.registered_at() && second.registered_at() <= second.terminal_at()
            );
            assert_eq!(second.report().status(), Status::Timeout);
        }
    }
    let next: bool = end == AddressRoundEnd::Exhausted;
    let expected: (u16, [u8; 8]) = if next { (1, [2; 8]) } else { (0, [0; 8]) };
    assert_eq!(
        (setups, observe_queries(&sockets[1])?),
        (1 + usize::from(next), expected)
    );
    assert_eq!(report.attempts().len(), setups);
    assert_eq!(report.end(), end);
    if end == AddressRoundEnd::Failure {
        assert!(matches!(
            report.primary_error(),
            Some(PilotError::InternalState)
        ));
    } else {
        assert!(report.primary_error().is_none());
    }
    Ok(())
}

/// Script the datagram observations of a registered lab slot without sending.
/// Offsets are nanoseconds from one tick before registration, with the terminal
/// reading fixed at 11. Stage ordinary bytes through the real header consumer.
/// # Errors
/// Preserve clock, profile and packet setup failures.
/// # Panics
/// Require a retained header before testing transfer, even for a reversed capture.
fn script_round_header(
    slot: &mut LiveSlot,
    first: u64,
    after: [u64; 2],
    processed: u64,
) -> Check<(Instant, Instant)> {
    let base: Instant = slot
        .registered_at
        .checked_sub(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let at = |ns: u64| -> Result<Instant, PilotError> {
        base.checked_add(Duration::from_nanos(ns))
            .ok_or(PilotError::DeadlineOverflow)
    };
    let capture = |open: u64, close: u64| -> Result<crate::ApplicationClockCapture, PilotError> {
        Ok(crate::ApplicationClockCapture::software_only(
            crate::SoftwareClock {
                mono: at(open)?,
                utc: std::time::SystemTime::UNIX_EPOCH,
                mono_after: at(close)?,
            },
        ))
    };
    slot.profile = Some(crate::ExperimentalProfile::new(
        3_000_000_000,
        4_500_000_000,
        100,
    )?);
    slot.send_api_invoked = true;
    crate::complete_send(
        slot,
        Ok(PACKET_BYTES),
        crate::SendBracket {
            before: capture(first, 3)?,
            after: capture(after[0], after[1])?,
        },
    );
    let mut reply: [u8; PACKET_BYTES] = [0; PACKET_BYTES];
    reply[0] = 0x24;
    reply[1] = 2;
    reply[24..32].copy_from_slice(&slot.packet[40..48]);
    reply[32..40].copy_from_slice(&1_u64.to_be_bytes());
    reply[40..48].copy_from_slice(&2_u64.to_be_bytes());
    let limits: FrameLimits =
        FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let selected: crate::NativeReadOutcome = crate::NativeReadOutcome::Datagram {
        length: PACKET_BYTES,
        source: slot.peer,
    };
    assert!(crate::charge_selected_datagram(slot, &selected));
    let staged: crate::StagedReply =
        crate::stage_reply(slot, &reply, slot.peer, capture(6, 7)?, limits)
            .map_err(|_| "ordinary scripted reply was refused before transfer")?;
    crate::finish_valid_reply(slot, &staged, at(processed)?);
    assert!(matches!(
        slot.terminal(),
        Some(TerminalOutcome::Header { .. })
    ));
    slot.terminal_at = Some(at(11)?);
    Ok((at(first)?, at(processed)?))
}

/// Inspect the accepted second header without granting it measurement authority.
/// # Errors
/// Preserve missing history or a missing ordinary header as fixture failures.
/// # Panics
/// Require exact readings and preserve the diagnostic for an inverted post-send bracket.
fn check_second_header(
    report: &AddressRoundReport,
    peer: SocketAddr,
    window: AddressAttemptWindow,
    bounds: (Instant, Instant),
    expected: (Instant, Instant),
    after: [u64; 2],
) -> Check<()> {
    assert!(report.unreported_attempt().is_none());
    let [_, second]: &[AddressAttempt] = report.attempts() else {
        return Err("expected exactly two transferred attempts".into());
    };
    assert_eq!(second.peer(), peer);
    assert_eq!(second.window(), window);
    assert_eq!((second.registered_at(), second.terminal_at()), bounds);
    let facts: &crate::TransportFacts = second.report().facts().ok_or("lost header")?;
    assert_eq!(
        (facts.send_before().monotonic(), facts.processing()),
        expected
    );
    if after == [5, 4] {
        assert!(second.report().confirmed_send_timing().is_none());
        assert!(matches!(
            facts.measurement(),
            Err(crate::MeasurementRefusal::CaptureOrder)
        ));
    } else {
        assert!(second.report().confirmed_send_timing().is_some());
    }
    Ok(())
}

/// Transfer one registered slot with a scripted timeout but no datagrams.
/// Return its original setup and retirement readings for the successor check.
/// # Errors
/// Preserve setup and transfer failures.
/// # Panics
/// The first timeout must allow the next claim.
fn transfer_prior_timeout(
    claim: progress::Claim<'_, '_>,
    plan: &CandidateSetup,
    report: &mut AddressRoundReport,
    control: &mut watch::Receiver<Control>,
) -> Check<(Instant, Instant)> {
    let mut timeout: LiveSlot = LiveSlot::from_prepared(
        prepare_slot(plan.peer, plan.packet)?,
        Arc::clone(&plan.context),
    )?;
    let registered: Instant = timeout.registered_at;
    timeout.expire();
    let terminal: Instant = timeout.terminal_at.ok_or(PilotError::InternalState)?;
    assert_eq!(
        transfer_candidate_report(timeout, claim, report, control, plan, &mut |_, _| {})?,
        None
    );
    Ok((registered, terminal))
}

/// Transfer a timeout then an ordinary header using the same cursor and report.
/// Only registration uses real sockets. No peer, timer task or send is needed.
/// # Errors
/// Preserve fixture, registration, claim and unexpected transfer failures.
/// # Panics
/// Require exact prior history, unreported setup and no progress on refusal.
fn check_round_header_window() -> Check<()> {
    let peers: [SocketAddr; 2] = [declared_peer(8163), declared_peer(8164)];
    let (mut prepared, _control): (PreparedAddressRound, ControlHandle) =
        prepare_with_policy(checked_config(&peers)?, None, |bytes| {
            fixed_entropy(bytes);
            Ok(())
        })?;
    let runtime: tokio::runtime::Runtime = runtime()?;
    let _entered: tokio::runtime::EnterGuard<'_> = runtime.enter();
    // The inclusive attempt is [1, 11]. Vary only one endpoint for each refusal.
    for (first, after, processed, accepted) in [
        (2, [4, 5], 10, true),
        (1, [4, 5], 11, true),
        (1, [5, 4], 11, true),
        (1, [4, 5], 12, false),
        (0, [4, 5], 11, false),
    ] {
        let origin: Instant = Instant::now();
        let deadline: Instant = origin
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        let context: Arc<RunClockContext> = Arc::new(RunClockContext { origin });
        let mut cursor: Progress<'_> = Progress::new(&prepared.config, deadline);
        let mut report: AddressRoundReport = prepared.empty_report();
        let prior: progress::Claim<'_, '_> = cursor
            .claim_next(origin)?
            .ok_or(PilotError::InternalState)?;
        let prior_window: AddressAttemptWindow = prior.window();
        let setup: CandidateSetup = checked_candidate_setup(&prepared, &prior, &context, deadline)?;
        let (prior_registration, prior_end): (Instant, Instant) =
            transfer_prior_timeout(prior, &setup, &mut report, &mut prepared.control)?;
        let claim: progress::Claim<'_, '_> = cursor
            .claim_next(prior_end)?
            .ok_or(PilotError::InternalState)?;
        let window: AddressAttemptWindow = claim.window();
        let plan: CandidateSetup = checked_candidate_setup(&prepared, &claim, &context, deadline)?;
        let mut slot: LiveSlot =
            LiveSlot::from_prepared(prepare_slot(plan.peer, plan.packet)?, Arc::clone(&context))?;
        let registered: Instant = slot.registered_at;
        let expected: (Instant, Instant) = script_round_header(&mut slot, first, after, processed)?;
        let terminal: Instant = slot.terminal_at.ok_or(PilotError::InternalState)?;
        let mut observed: u8 = 0;
        let result: Result<Option<AddressRoundEnd>, PilotError> = transfer_candidate_report(
            slot,
            claim,
            &mut report,
            &mut prepared.control,
            &plan,
            &mut |_, _| observed += 1,
        );
        let previous: &AddressAttempt = report.attempts().first().ok_or("lost timeout")?;
        assert_eq!(previous.peer(), peers[0]);
        assert_eq!(previous.window(), prior_window);
        assert_eq!(previous.registered_at(), prior_registration);
        assert_eq!(previous.terminal_at(), prior_end);
        assert_eq!(previous.report().status(), Status::Timeout);
        assert!(report.policy_refusals().is_empty() && report.bind_refusals().is_empty());
        if accepted {
            assert_eq!(result?, Some(AddressRoundEnd::Reply));
            assert_eq!(observed, 2);
            check_second_header(
                &report,
                peers[1],
                window,
                (registered, terminal),
                expected,
                after,
            )?;
            assert!(cursor.claim_next(terminal)?.is_none());
        } else {
            assert!(
                matches!(result, Err(PilotError::InternalState)),
                "first={first}, processing={processed}"
            );
            assert_eq!(observed, 0);
            assert_eq!(report.attempts().len(), 1);
            let setup_only: &AddressUnreportedAttempt =
                report.unreported_attempt().ok_or("lost registration")?;
            assert_eq!((setup_only.index(), setup_only.peer()), (1, peers[1]));
            assert_eq!(
                (setup_only.registered_at(), setup_only.window()),
                (registered, window)
            );
            assert!(matches!(
                cursor.claim_next(terminal),
                Err(PilotError::InternalState)
            ));
        }
    }
    Ok(())
}

/// Retain a completed timeout when the next real registration cannot transfer its report.
/// # Errors
/// Preserve fixture setup, socket and report-read errors.
/// # Panics
/// Require the original attempt and registration, failure, and absence of a third send.
#[test]
fn later_terminal_transfer_refusal_retains_completed_attempt_and_registration() -> Check<()> {
    check_round_header_window()?;
    let sockets: [UdpSocket; 3] = [
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
        bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
    ];
    let peers: [SocketAddr; 3] = [
        sockets[0].local_addr()?,
        sockets[1].local_addr()?,
        sockets[2].local_addr()?,
    ];
    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        crate::SourcePolicyLimits::new(1, 3, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let source: crate::SourceHandle = authority.source(0)?;
    let configuration: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, crate::SourceAddressSet::new(&peers)?)?;
    let bindings: RoundBindings = source.bind_round(&peers)?;
    let (mut prepared, _control): (PreparedAddressRound, ControlHandle) =
        prepare_with_policy(checked_config(&peers)?, Some(bindings.clone()), |bytes| {
            fixed_entropy(bytes);
            Ok(())
        })?;
    prepared.test_withhold_terminal_time_at = Some(1);
    let runtime: tokio::runtime::Runtime = runtime()?;
    let origin: Instant = Instant::now();
    let deadline: Instant = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut registrations: [Option<(Instant, Instant)>; 3] = [None; 3];
    let mut acknowledged: [bool; 3] = [false; 3];
    let report: AddressRoundReport = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |peer, packet, context, control, request_end, round_end| {
            let mode: SourceMode = candidate_mode(Some(&bindings), peer)?;
            let outcome: SetupOutcome = setup_address_request_bound(
                peer,
                packet,
                context,
                control,
                request_end,
                round_end,
                mode,
            )?;
            if let SetupOutcome::Ready(slot) = &outcome {
                let position: usize = peers
                    .iter()
                    .position(|candidate: &SocketAddr| *candidate == peer)
                    .ok_or(PilotError::InternalState)?;
                registrations[position] = Some((slot.registered_at, request_end));
            }
            Ok(outcome)
        },
        &mut |index: u8, checkpoint: RoundCheckpoint| {
            if checkpoint == RoundCheckpoint::After {
                acknowledged[usize::from(index)] = true;
            }
        },
    ));
    let [first]: &[AddressAttempt] = report.attempts() else {
        return Err("the original timeout must be the only transferred attempt".into());
    };
    let second: &AddressUnreportedAttempt = report
        .unreported_attempt()
        .ok_or("the second registration was discarded")?;
    assert!(report.driver_entered());
    assert!(
        report
            .source_configuration()
            .is_some_and(|original| original.same_configuration(&configuration))
    );
    assert_eq!(report.round_end(), AddressRoundEnd::Failure);
    assert!(matches!(
        report.primary_error(),
        Some(PilotError::InternalState)
    ));
    assert_eq!(first.peer(), peers[0]);
    assert_eq!(first.report().status(), Status::Timeout);
    assert_eq!(
        Some((first.registered_at(), first.window().cutoff())),
        registrations[0]
    );
    assert!(!first.window().shortened_by_round());
    assert_eq!(second.index(), 1);
    assert_eq!(second.peer(), peers[1]);
    assert_eq!(
        Some((second.registered_at(), second.window().cutoff())),
        registrations[1]
    );
    assert!(first.terminal_at() <= second.window().claimed_at());
    assert!(second.window().claimed_at() <= second.registered_at());
    assert_eq!(registrations[2], None);
    assert_eq!(acknowledged, [true, false, false]);
    assert_eq!(observe_queries(&sockets[0])?.0, 1);
    assert_eq!(observe_queries(&sockets[1])?.0, 1);
    assert_eq!(observe_queries(&sockets[2])?.0, 0);
    Ok(())
}

/// A local address refusal can advance the configured round without a peer debit.
/// The controlled bind result is paired with a real loopback successor.
/// # Errors
/// Preserve actual fixture, runtime or unexpected successor failures.
/// # Panics
/// Require the original order, zero charge for the unusable local address and
/// exactly one successful successor operation. Occupied bind remains terminal.
#[test]
fn configured_round_advances_after_local_address_unavailable() -> Check<()> {
    for (kind, expected) in [
        (io::ErrorKind::AddrInUse, AddressRoundEnd::Failure),
        (io::ErrorKind::AddrNotAvailable, AddressRoundEnd::Reply),
        (io::ErrorKind::AddrNotAvailable, AddressRoundEnd::Stopped),
    ] {
        observe_configured_bind_refusal(kind, expected)?;
    }
    Ok(())
}

/// The older managed round keeps a local bind failure terminal.
/// # Errors
/// Preserve socket, configuration and runtime setup failures.
/// # Panics
/// Require the original bind cause and no successor setup or datagram.
#[test]
fn managed_round_without_original_cutoff_keeps_local_bind_failure() -> Check<()> {
    use crate::SourceIdentity;

    let authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        crate::SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers: [SocketAddr; 2] = [first.local_addr()?, second.local_addr()?];
    let source: crate::SourceHandle = authority.source(0)?;
    let (prepared, _control): (PreparedAddressRound, ControlHandle) =
        source.prepare_address_round(checked_config(&peers)?)?;
    let bindings: Option<RoundBindings> = prepared.source_policy.clone();
    let runtime: tokio::runtime::Runtime = runtime()?;
    let origin: Instant = Instant::now();
    let deadline: Instant = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let cause: IoCause = IoCause::capture(&io::Error::from(io::ErrorKind::AddrNotAvailable));
    let mut setup_count: usize = 0;
    let report: AddressRoundReport = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |peer, packet, context, receiver, request_end, round_end| {
            setup_count += 1;
            if peer == peers[0] {
                return Err(PilotError::Bind(cause));
            }
            let mode: SourceMode = candidate_mode(bindings.as_ref(), peer)?;
            setup_address_request_bound(
                peer,
                packet,
                context,
                receiver,
                request_end,
                round_end,
                mode,
            )
        },
        &mut |_, _| {},
    ));
    assert_eq!(report.end(), AddressRoundEnd::Failure);
    assert!(
        report
            .source_identity()
            .is_some_and(|actual: &SourceIdentity| { actual.same_source(&source.identity()) })
    );
    assert!(report.source_configuration().is_none());
    let Some(PilotError::Bind(actual)) = report.primary_error() else {
        return Err(io::Error::other("original bind cause was not retained").into());
    };
    assert_eq!(actual.kind(), cause.kind());
    assert_eq!(actual.native_code(), cause.native_code());
    assert_eq!(setup_count, 1);
    assert!(report.bind_refusals().is_empty());
    assert!(report.policy_refusals().is_empty());
    assert!(report.attempts().is_empty());
    assert_eq!(observe_queries(&first)?.0, 0);
    assert_eq!(observe_queries(&second)?.0, 0);
    Ok(())
}

/// Feed one classified bind result into the real configured round driver.
/// # Errors
/// Preserve actual socket, configuration, driver and peer setup failures.
/// # Panics
/// Reject missing peer accounting, changed policy floors or incorrect advancement.
fn observe_configured_bind_refusal(kind: io::ErrorKind, expected: AddressRoundEnd) -> Check<()> {
    let mut authority: crate::SourcePolicyAuthority = crate::source_policy::isolated_authority(
        crate::SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
    )?;
    let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers: [SocketAddr; 2] = [first.local_addr()?, second.local_addr()?];
    let source: crate::SourceHandle = authority.source(0)?;
    let current: crate::SourceConfigurationSnapshot =
        authority.install_source_configuration(&source, crate::SourceAddressSet::new(&peers)?)?;
    let bound: ConfiguredAddressRound =
        source.address_round_for_configuration(&current, checked_config(&peers)?)?;
    let runtime: tokio::runtime::Runtime = runtime()?;
    let origin: Instant = Instant::now();
    let cutoff: Instant = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let (prepared, control): (PreparedAddressRound, ControlHandle) = bound
        .prepare_before_with_entropy(cutoff, |entropy| {
            fixed_entropy(entropy);
            Ok(())
        })?
        .ok_or(PilotError::InternalState)?;
    let bindings: Option<RoundBindings> = prepared.source_policy.clone();
    let responder: ReplyPeer = ReplyPeer::spawn(second.try_clone()?, ReplyKind::Ordinary)?;
    let original: crate::SourcePolicySnapshot = source.policy_snapshot(peers[0])?;
    let mut setup_count: usize = 0;
    let report: AddressRoundReport = runtime.block_on(run_round_with(
        prepared,
        origin,
        cutoff,
        &mut |peer, packet, context, receiver, request_end, round_end| {
            setup_count += 1;
            if peer == peers[0] {
                return Err(PilotError::Bind(IoCause::capture(&io::Error::from(kind))));
            }
            assert_eq!(peer, peers[1]);
            let current: crate::SourcePolicySnapshot = source
                .policy_snapshot(peers[0])
                .map_err(PilotError::SourcePolicy)?;
            assert_eq!(current.source().revision(), original.source().revision());
            assert_eq!(current.source().floor(), original.source().floor());
            assert_eq!(
                current.endpoint().revision(),
                original.endpoint().revision()
            );
            assert_eq!(current.endpoint().floor(), original.endpoint().floor());
            let mode: SourceMode = candidate_mode(bindings.as_ref(), peer)?;
            setup_address_request_bound(
                peer,
                packet,
                context,
                receiver,
                request_end,
                round_end,
                mode,
            )
        },
        &mut |index, checkpoint| {
            if expected == AddressRoundEnd::Stopped
                && (index, checkpoint) == (0, RoundCheckpoint::Before)
            {
                control.stop();
            }
        },
    ));
    let query: Option<SeenQuery> = responder.finish()?;
    assert_eq!(observe_queries(&first)?.0, 0);
    assert_eq!(observe_queries(&second)?.0, 0);
    assert_eq!(report.end(), expected);
    assert!(report.policy_refusals().is_empty());
    if kind == io::ErrorKind::AddrNotAvailable {
        let [refusal] = report.bind_refusals() else {
            return Err(io::Error::other("expected original local bind refusal").into());
        };
        assert_eq!(refusal.index(), 0);
        assert_eq!(refusal.cause().kind(), kind);
        assert!(report.primary_error().is_none());
    } else {
        assert!(report.bind_refusals().is_empty());
        assert!(
            matches!(report.primary_error(), Some(PilotError::Bind(cause)) if cause.kind() == kind)
        );
    }
    if expected == AddressRoundEnd::Reply {
        assert_eq!(setup_count, 2);
        check_query(&require_query(query)?);
        let [attempt] = report.attempts() else {
            return Err(io::Error::other("expected exactly one successor attempt").into());
        };
        assert_eq!(attempt.peer(), peers[1]);
        assert_eq!(attempt.report().status(), Status::Header);
    } else {
        assert_eq!(setup_count, 1);
        assert!(query.is_none() && report.attempts().is_empty());
    }
    Ok(())
}

/// Cleanup projection retains a genuine captured native cause and both secondaries.
/// This tests the result boundary, not a native timer-failure or bind-adapter claim.
/// # Errors
/// Preserve actual fixture binding or the inability to establish the error control.
/// # Panics
/// Require primary-first attribution and independent bounded cleanup facts.
#[test]
fn cleanup_keeps_actual_native_primary_and_both_closed_secondary_causes() -> Check<()> {
    for (stop, invalidate, expected_end, expected_causes) in [
        (Ok(()), Ok(()), AddressRoundEnd::Exhausted, [None, None]),
        (
            Err(PilotError::ControlTask),
            Ok(()),
            AddressRoundEnd::Failure,
            [Some("control_task"), None],
        ),
        (
            Ok(()),
            Err(PilotError::GenerationExhausted),
            AddressRoundEnd::Failure,
            [None, Some("generation_exhausted")],
        ),
        (
            Err(PilotError::ControlTask),
            Err(PilotError::GenerationExhausted),
            AddressRoundEnd::Failure,
            [Some("control_task"), Some("generation_exhausted")],
        ),
    ] {
        let observed = reconcile_cleanup(AddressRoundReport::empty(None), stop, invalidate);
        assert_eq!(observed.end(), expected_end);
        assert!(observed.primary_error().is_none());
        assert_eq!(
            observed
                .cleanup_errors()
                .map(|cause| cause.map(FailureSummary::code)),
            expected_causes,
        );
    }
    let actual = occupied_bind_refusal()?;
    let kind = actual.kind();
    let native = actual.raw_os_error();
    let report = reconcile_cleanup(
        AddressRoundReport::empty(None).fail(PilotError::Bind(IoCause::capture(&actual))),
        Err(PilotError::ControlTask),
        Err(PilotError::GenerationExhausted),
    );
    assert_eq!(report.end(), AddressRoundEnd::Failure);
    assert!(matches!(report.primary_error(), Some(PilotError::Bind(_))));
    let Some(PilotError::Bind(primary)) = report.primary_error() else {
        return Err(io::Error::other("native primary cause was replaced").into());
    };
    assert_eq!(primary.kind(), kind);
    assert_eq!(primary.native_code(), native);
    assert!(report.cleanup_errors().iter().all(Option::is_some));
    let [Some(stop), Some(invalidate)] = report.cleanup_errors() else {
        return Err(io::Error::other("independent cleanup cause was lost").into());
    };
    assert_eq!(stop.code(), PilotError::ControlTask.as_str());
    assert_eq!(invalidate.code(), PilotError::GenerationExhausted.as_str());
    assert!(stop.native_cause().is_none() && invalidate.native_cause().is_none());
    Ok(())
}

/// Exact global cutoffs are inclusive, independently of real clock scheduling.
/// # Errors
/// Preserve checked fixture instant construction failure.
/// # Panics
/// Require the declared just-before, exact and just-after classifications.
#[test]
fn global_summary_cutoff_distinguishes_one_nanosecond_before_at_and_after() -> Check<()> {
    let cutoff = Instant::now()
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let before = cutoff
        .checked_sub(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let after = cutoff
        .checked_add(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let quiet = Control {
        stop: false,
        epoch: 0,
    };
    assert_eq!(end_at(quiet, before, cutoff), None);
    assert_eq!(
        end_at(quiet, cutoff, cutoff),
        Some(AddressRoundEnd::Deadline)
    );
    assert_eq!(
        end_at(quiet, after, cutoff),
        Some(AddressRoundEnd::Deadline)
    );
    Ok(())
}

/// Check the terminal report projection when the last post-call reading crosses
/// the original cutoff, independently of driver wake timing.
/// # Errors
/// Preserve fixture chronology, configuration and claim failures.
/// # Panics
/// Reject a cutoff check against an earlier reading or a rewritten send result.
#[test]
fn confirmed_send_cutoff_checks_the_last_original_capture_reading() -> Check<()> {
    let origin: Instant = Instant::now();
    let read = |nanos: u64| -> Result<Instant, PilotError> {
        origin
            .checked_add(Duration::from_nanos(nanos))
            .ok_or(PilotError::DeadlineOverflow)
    };
    let clock = |pair: [Instant; 2]| -> crate::ApplicationClockCapture {
        crate::ApplicationClockCapture::software_only(crate::SoftwareClock {
            mono: pair[0],
            utc: std::time::SystemTime::UNIX_EPOCH,
            mono_after: pair[1],
        })
    };
    let bracket: crate::SendBracket = crate::SendBracket {
        before: clock([origin, read(1)?]),
        after: clock([read(2)?, read(4)?]),
    };
    let terminal_at: Instant = read(6)?;
    let timing: ConfirmedSendTiming =
        ConfirmedSendTiming::from_bracket(&bracket, origin, terminal_at)
            .ok_or("valid fixture clock bracket was refused")?;
    let peer: SocketAddr = declared_peer(8162);
    let config: AddressRoundConfig = checked_config(&[peer])?;

    for (cutoff, expected) in [(read(3)?, None), (read(4)?, None), (read(5)?, Some(timing))] {
        let mut progress: Progress<'_> = Progress::new(&config, cutoff);
        let claim: progress::Claim<'_, '_> = progress
            .claim_next(origin)?
            .ok_or("positive fixture request window was not issued")?;
        assert_eq!(claim.window().cutoff(), cutoff);
        let attempt: AddressAttempt = AddressAttempt {
            peer,
            window: claim.window(),
            registered_at: origin,
            report: SlotReport {
                slot: 0,
                local: declared_peer(8161),
                outcome: TerminalOutcome::Timeout,
                terminal_at,
                send_disposition: crate::SendDisposition::ConfirmedComplete,
                confirmed_send_timing: Some(timing),
                first_correlated_response_timing: None,
                received: 0,
                rejected: 0,
                last_rejection: None,
            },
        };
        assert_eq!(attempt.confirmed_send_before_cutoff(), expected);
        assert!(attempt.report().sent());
        assert_eq!(attempt.report().confirmed_send_timing(), Some(timing));
        assert_eq!(attempt.report().status(), Status::Timeout);
        assert_eq!(attempt.terminal_at(), terminal_at);
        claim.finish(0)?;
    }
    Ok(())
}

/// The real default setup distinguishes a reached request cutoff from global expiry.
/// Waiting is a fixture action after actual claim admission; neither original
/// cutoff is changed. An overscheduled request-only fixture is incomplete.
/// # Errors
/// Preserve native fixture/driver failures and request-only fixture overshoot.
/// # Panics
/// Require the actual setup branch, distinct summary and absence of later traffic.
#[test]
fn default_setup_reports_request_deadline_separately_from_original_global_deadline() -> Check<()> {
    for global_expiry in [false, true] {
        let first = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let second = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let peers = [first.local_addr()?, second.local_addr()?];
        let whole = if global_expiry {
            Duration::from_millis(200)
        } else {
            Duration::from_secs(2)
        };
        let config = product_ok(
            AddressRoundConfig::new(&peers, Duration::from_millis(40), whole),
            "known-valid setup-cutoff fixture was refused",
        )?;
        let (prepared, _control) = prepare_address_round(config)?;
        let runtime = runtime()?;
        let origin = Instant::now();
        let deadline = origin
            .checked_add(whole)
            .ok_or(PilotError::DeadlineOverflow)?;
        let mut setup_count = 0_u8;
        let mut request_fixture_overshot = false;
        let mut original_limits = None;
        let mut actual_setup_end = None;
        let report = runtime.block_on(run_round_with(
            prepared,
            origin,
            deadline,
            &mut |destination, packet, context, receiver, request_end, round_end| {
                setup_count += 1;
                original_limits = Some((request_end, round_end));
                let cutoff = if global_expiry {
                    round_end
                } else {
                    request_end
                };
                while let Some(remaining) = cutoff.checked_duration_since(Instant::now()) {
                    if remaining.is_zero() {
                        break;
                    }
                    thread::sleep(remaining);
                }
                let result = setup_address_request(
                    destination,
                    packet,
                    context,
                    receiver,
                    request_end,
                    round_end,
                );
                if !global_expiry && Instant::now() >= round_end {
                    request_fixture_overshot = true;
                }
                if let Ok(SetupOutcome::Retired(end)) = &result {
                    actual_setup_end = Some(*end);
                }
                result
            },
            &mut |_, _| {},
        ));
        drop(runtime);
        classify_native_report(&report)?;
        if setup_count == 0 && Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "setup-cutoff fixture expired before reaching the actual setup seam",
            )
            .into());
        }
        if request_fixture_overshot {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "request-cutoff fixture also reached the original global deadline",
            )
            .into());
        }
        assert_eq!(setup_count, 1, "default setup was not reached exactly once");
        let Some((request_end, round_end)) = original_limits else {
            return Err(io::Error::other("default setup never received original cutoffs").into());
        };
        assert_eq!(round_end, deadline);
        assert!(request_end <= deadline);
        let expected = if global_expiry {
            AddressRoundEnd::Deadline
        } else {
            AddressRoundEnd::SetupDeadline
        };
        assert_eq!(actual_setup_end, Some(expected));
        assert_eq!(report.end(), expected);
        assert!(report.attempts().is_empty());
        assert!(report.primary_error().is_none());
        assert!(report.cleanup_errors().iter().all(Option::is_none));
        assert_eq!(observe_queries(&first)?.0, 0);
        assert_eq!(observe_queries(&second)?.0, 0);
    }
    Ok(())
}

/// Classify actual final-send I/O before applying the semantic guard assertions.
/// The healthy fixture's readiness rearm is incomplete, not a semantic refusal.
/// # Errors
/// Preserve actual native, short-send or readiness-rearm facts with bounded output.
fn classify_writable_result(slot: &LiveSlot, expected: Option<Status>) -> Check<()> {
    if let Some(TerminalOutcome::Io(IoOutcome::Native(cause))) = slot.terminal() {
        eprintln!(
            "ADDRESS_ROUND_WRITABLE_IO kind={:?} native_code={:?}",
            cause.kind(),
            cause.native_code()
        );
        return Err(cause
            .native_code()
            .map_or_else(
                || io::Error::new(cause.kind(), "actual guarded writable send failed"),
                io::Error::from_raw_os_error,
            )
            .into());
    }
    if matches!(
        slot.terminal(),
        Some(TerminalOutcome::Io(IoOutcome::ShortSend))
    ) {
        return Err(io::Error::other("actual guarded writable short-send anomaly").into());
    }
    if expected.is_none() && slot.send_attempts == 1 && slot.can_send() {
        return Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "actual writable neighbor required readiness rearming before emission",
        )
        .into());
    }
    Ok(())
}

/// The final writable guard sees controls after real setup/readiness, without
/// relying on the request loop's earlier refresh. Quiet control sends once.
/// # Errors
/// Preserve real setup/readiness/datagram errors and independent fixture overshoot.
/// # Panics
/// Require zero control-retired sends/charges beside one genuine healthy query.
#[test]
fn final_writable_guard_rechecks_controls_after_actual_socket_readiness() -> Check<()> {
    for expected in [None, Some(Status::Stopped), Some(Status::Stale)] {
        let remote = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let peer = remote.local_addr()?;
        let (mut prepared, control) = prepare_address_round(checked_config(&[peer])?)?;
        let expected_token = prepared.packets[0][40..48].to_vec();
        let runtime = runtime()?;
        let origin = Instant::now();
        let deadline = origin
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        let context = Arc::new(RunClockContext { origin });
        let result: Check<()> = runtime.block_on(async {
            let outcome = setup_address_request(
                peer,
                prepared.packets[0],
                context,
                &mut prepared.control,
                deadline,
                deadline,
            )?;
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "writable fixture setup deadline",
                )
                .into());
            }
            assert!(
                matches!(&outcome, SetupOutcome::Ready(_)),
                "quiet default setup did not admit its real socket"
            );
            let SetupOutcome::Ready(mut slot) = outcome else {
                return Err(io::Error::other("quiet setup did not return its socket").into());
            };
            tokio::time::timeout(Duration::from_secs(1), slot.socket.writable()).await??;
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "writable fixture readiness deadline",
                )
                .into());
            }
            assert!(slot.can_send());
            assert_eq!(slot.send_attempts, 0);
            match expected {
                Some(Status::Stopped) => control.stop(),
                Some(Status::Stale) => {
                    control.invalidate()?;
                }
                None => {}
                Some(_) => {
                    return Err(io::Error::other("invalid closed writable fixture case").into());
                }
            }
            guarded_writable(&mut slot, &mut prepared.control, Ok(()), deadline);
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "writable fixture guard deadline",
                )
                .into());
            }
            classify_writable_result(&slot, expected)?;
            if let Some(status) = expected {
                assert_eq!(slot.terminal().map(TerminalOutcome::status), Some(status));
                assert!(!slot.sent());
                assert_eq!(slot.send_attempts, 0);
            } else {
                assert!(
                    slot.sent(),
                    "quiet writable neighbor never sent its actual query"
                );
                assert_eq!(slot.send_attempts, 1);
                assert!(matches!(&slot.phase, crate::Phase::Pending(_)));
            }
            drop(slot);
            Ok(())
        });
        drop(runtime);
        result?;
        let (queries, token) = observe_queries(&remote)?;
        assert_eq!(queries, u16::from(expected.is_none()));
        if expected.is_none() {
            assert!(
                token.iter().eq(expected_token.iter()),
                "actual guarded query token differs from its prepared token"
            );
        }
    }
    Ok(())
}

/// Public error/configuration/preparation formatting has a fixed redacted shape.
/// # Errors
/// Preserve unexpected pure preparation refusal of the literal valid inputs.
/// # Panics
/// Reject payload-bearing, unbounded or changed public diagnostic projections.
#[test]
fn public_configuration_errors_and_preparation_format_without_payloads() -> Check<()> {
    let endpoint = declared_peer(45678);
    for (peers, per, category, display, debug) in [
        (
            Vec::new(),
            Duration::from_millis(1),
            AddressRoundConfigError::Count,
            "invalid address-round candidate count",
            "Count",
        ),
        (
            vec![SocketAddr::from(([192, 0, 2, 1], 45678))],
            Duration::from_millis(1),
            AddressRoundConfigError::InvalidPeer,
            "invalid address-round endpoint",
            "InvalidPeer",
        ),
        (
            vec![endpoint, endpoint],
            Duration::from_millis(1),
            AddressRoundConfigError::DuplicatePeer,
            "duplicate address-round endpoint",
            "DuplicatePeer",
        ),
        (
            vec![endpoint],
            Duration::ZERO,
            AddressRoundConfigError::InvalidTimeout,
            "invalid address-round duration budget",
            "InvalidTimeout",
        ),
    ] {
        let result = AddressRoundConfig::new(&peers, per, Duration::from_secs(1));
        assert!(result.is_err(), "invalid public configuration was accepted");
        let error = result
            .err()
            .ok_or_else(|| io::Error::other("expected configuration refusal absent"))?;
        assert_eq!(error, category);
        assert!(error.source().is_none());
        for (rendered, expected) in [(error.to_string(), display), (format!("{error:?}"), debug)] {
            assert!(rendered.is_ascii() && rendered.len() <= 64);
            assert!(
                rendered.bytes().eq(expected.bytes()),
                "public error formatting exposed or changed payload"
            );
        }
    }
    let config = checked_config(&[endpoint])?;
    let config_text = format!("{config:?}");
    let (prepared, _control) = product_ok(
        prepare_with_entropy(config, |bytes| {
            fixed_entropy(bytes);
            Ok(())
        }),
        "literal nonzero distinct preparation was refused",
    )?;
    for (rendered, expected) in [
        (config_text, "AddressRoundConfig { .. }"),
        (format!("{prepared:?}"), "PreparedAddressRound { .. }"),
    ] {
        assert!(rendered.is_ascii() && rendered.len() <= 64);
        assert!(
            rendered.bytes().eq(expected.bytes()),
            "public owner formatting exposed configuration or entropy"
        );
    }
    Ok(())
}

/// Preparing outside a runtime cannot authorize nested execution inside one.
/// # Errors
/// Preserve actual fixture/runtime/preparation or legal-neighbor acquisition failure.
/// # Panics
/// Require the entered-runtime refusal with no traffic beside a genuine legal reply.
#[test]
fn execute_refuses_entered_runtime_after_external_preparation_with_legal_neighbor() -> Check<()> {
    let remote = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peer = remote.local_addr()?;
    let (prepared, rejected_control) = prepare_address_round(checked_config(&[peer])?)?;
    let schedule = product_ok(
        ControlSchedule::new(Some(Duration::from_secs(5)), Some(Duration::from_secs(6))),
        "future control schedule refused",
    )?;
    let runtime = runtime()?;
    let rejected = runtime.block_on(async { execute_address_round(prepared, &schedule) });
    assert!(matches!(rejected, Err(PilotError::EnteredRuntime)));
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    assert_eq!(rejected_control.sender.sender_count(), 1);
    assert_eq!(observe_queries(&remote)?.0, 0);
    drop(runtime);
    let (prepared, _control) = prepare_address_round(checked_config(&[peer])?)?;
    let responder = ReplyPeer::spawn(remote, ReplyKind::Ordinary)?;
    let result = execute_address_round(prepared, &schedule);
    let seen = responder.finish();
    let (report, seen) = joined_result(result, seen)?;
    check_query(&require_query(seen)?);
    assert_eq!(report.end(), AddressRoundEnd::Reply);
    assert_eq!(report.attempts().len(), 1);
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    Ok(())
}

/// Run real Some-timer ownership while keeping its current-thread runtime alive.
/// Future timers lie beyond the whole admitted round; due controls are deterministic.
/// # Errors
/// Preserve native fixture/driver/peer errors and checked deadline construction.
/// # Panics
/// Require the expected terminal result, no surviving tasks/senders and no late actions.
fn owned_timer_case(expected: AddressRoundEnd) -> Check<()> {
    let remote = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peer = remote.local_addr()?;
    let (prepared, control) = prepare_address_round(checked_config(&[peer])?)?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let future_stop = origin
        .checked_add(Duration::from_secs(5))
        .ok_or(PilotError::DeadlineOverflow)?;
    let future_invalidate = origin
        .checked_add(Duration::from_secs(6))
        .ok_or(PilotError::DeadlineOverflow)?;
    let (stop_when, invalidate_when) = match expected {
        AddressRoundEnd::Reply => (future_stop, future_invalidate),
        AddressRoundEnd::Stopped => (origin, future_invalidate),
        AddressRoundEnd::Stale => (future_stop, origin),
        _ => return Err(io::Error::other("invalid closed timer fixture case").into()),
    };
    let (responder, quiet) = if expected == AddressRoundEnd::Reply {
        (Some(ReplyPeer::spawn(remote, ReplyKind::Ordinary)?), None)
    } else {
        (None, Some(remote))
    };
    let report = runtime.block_on(run_owned(
        prepared,
        origin,
        deadline,
        Some(stop_when),
        Some(invalidate_when),
    ));
    let seen = if let Some(responder) = responder {
        responder.finish()
    } else {
        Ok(None)
    };
    let (report, seen) = joined_result(Ok(report), seen)?;
    assert_eq!(
        runtime.metrics().num_alive_tasks(),
        0,
        "timer task survived owned completion"
    );
    assert_eq!(
        control.sender.sender_count(),
        1,
        "timer sender survived owned completion"
    );
    assert_eq!(report.end(), expected);
    assert_eq!(report.driver_entered(), expected == AddressRoundEnd::Reply);
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    let final_control = *control.sender.borrow();
    assert_eq!(final_control.stop, expected == AddressRoundEnd::Stopped);
    assert_eq!(
        final_control.epoch,
        u64::from(expected == AddressRoundEnd::Stale)
    );
    drop(runtime);
    if expected == AddressRoundEnd::Reply {
        check_query(&require_query(seen)?);
        assert_eq!(report.attempts().len(), 1);
    } else {
        assert!(report.attempts().is_empty());
        let socket = quiet.ok_or_else(|| io::Error::other("quiet timer peer absent"))?;
        assert_eq!(observe_queries(&socket)?.0, 0);
    }
    Ok(())
}

/// Timer cleanup is observed before runtime teardown, not hidden by its destructor.
/// # Errors
/// Preserve actual fixture/driver errors from each closed case.
/// # Panics
/// Require reaping for future-both reply, due stop and due invalidation.
#[test]
fn owned_timers_are_reaped_before_the_live_runtime_is_dropped() -> Check<()> {
    for expected in [
        AddressRoundEnd::Reply,
        AddressRoundEnd::Stopped,
        AddressRoundEnd::Stale,
    ] {
        owned_timer_case(expected)?;
    }
    Ok(())
}

/// Admit the native in-use control for one actual socket's exact local endpoint.
/// # Errors
/// Preserve native failures or classify a platform without exclusive fixture binding.
fn require_local_socket_in_use(local: SocketAddr) -> io::Result<()> {
    match UdpSocket::bind(local) {
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => Ok(()),
        Err(error) => Err(error),
        Ok(socket) => {
            drop(socket);
            Err(io::Error::other(
                "platform did not admit the in-use socket control",
            ))
        }
    }
}

/// Rebind the actual previous endpoint at the next setup boundary after real timeout.
/// # Errors
/// Preserve native fixture errors or insufficient time to reach the successor.
/// # Panics
/// Require the in-use neighbor and completed socket release before the successor setup.
#[test]
fn previous_socket_is_closed_before_the_next_actual_setup() -> Check<()> {
    let first = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers = [first.local_addr()?, second.local_addr()?];
    let (prepared, _control) = prepare_address_round(checked_config(&peers)?)?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut setup_count = 0_u8;
    let mut first_local = None;
    let mut in_use_observed = false;
    let mut released_before_next = false;
    let mut still_in_use = false;
    let mut fixture_error = None;
    let report = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |destination, packet, context, receiver, request_end, round_end| {
            setup_count += 1;
            if setup_count == 2 {
                let Some(local) = first_local else {
                    return Err(PilotError::InternalState);
                };
                match UdpSocket::bind(local) {
                    Ok(socket) => {
                        drop(socket);
                        released_before_next = true;
                    }
                    Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
                        eprintln!(
                            "ADDRESS_ROUND_SOCKET_RETAINED kind={:?} native_code={:?}",
                            error.kind(),
                            error.raw_os_error()
                        );
                        still_in_use = true;
                        return Err(PilotError::InternalState);
                    }
                    Err(error) => {
                        fixture_error = Some(error);
                        return Err(PilotError::InternalState);
                    }
                }
            }
            let outcome = setup_address_request(
                destination,
                packet,
                context,
                receiver,
                request_end,
                round_end,
            )?;
            if let (1, SetupOutcome::Ready(slot)) = (setup_count, &outcome) {
                first_local = Some(slot.local);
                if let Err(error) = require_local_socket_in_use(slot.local) {
                    fixture_error = Some(error);
                    return Err(PilotError::InternalState);
                }
                in_use_observed = true;
            }
            Ok(outcome)
        },
        &mut |_, _| {},
    ));
    drop(runtime);
    classify_native_report(&report)?;
    fixture_error.map_or(Ok(()), Err)?;
    if setup_count < 2 && Instant::now() >= deadline {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "socket-release fixture did not reach successor",
        )
        .into());
    }
    assert!(
        in_use_observed,
        "actual first socket never established its in-use neighbor"
    );
    assert!(
        !still_in_use,
        "previous actual socket remained bound at successor setup"
    );
    assert!(
        released_before_next,
        "successor setup did not observe the previous socket release"
    );
    assert_eq!(setup_count, 2);
    assert_eq!(report.end(), AddressRoundEnd::Exhausted);
    assert_eq!(report.attempts().len(), 2);
    assert!(
        report
            .attempts()
            .iter()
            .all(|attempt| attempt.report().status() == Status::Timeout)
    );
    assert_eq!(observe_queries(&first)?.0, 1);
    assert_eq!(observe_queries(&second)?.0, 1);
    Ok(())
}

/// Publish control only after the driver's outer check, at the actual setup seam.
/// # Errors
/// Preserve native setup/peer failures and a quiet neighbor's setup overshoot.
/// # Panics
/// Require the handler's own retirement, or actual Ready plus one real reply.
fn setup_handler_control_case(expected: Option<AddressRoundEnd>) -> Check<()> {
    let remote = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let next = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers = [remote.local_addr()?, next.local_addr()?];
    let (prepared, control) = prepare_address_round(checked_config(&peers)?)?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let responder = ReplyPeer::spawn(remote, ReplyKind::Ordinary)?;
    let mut calls = 0_u8;
    let mut handler_outcome = None;
    let mut handler_checked = None;
    let report = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |peer, packet, context, receiver, request_end, round_end| {
            calls += 1;
            match expected {
                Some(AddressRoundEnd::Stopped) => control.stop(),
                Some(AddressRoundEnd::Stale) => control.invalidate()?,
                None => {}
                Some(_) => return Err(PilotError::InternalState),
            }
            let outcome =
                setup_address_request(peer, packet, context, receiver, request_end, round_end)?;
            handler_checked = Some((request_end, Instant::now()));
            handler_outcome = Some(match &outcome {
                SetupOutcome::Ready(_) => None,
                SetupOutcome::Retired(end) => Some(*end),
                SetupOutcome::Refused(_) => return Err(PilotError::InternalState),
            });
            Ok(outcome)
        },
        &mut |_, _| {},
    ));
    let returned = Instant::now();
    let seen = responder.finish();
    let (report, seen) = joined_result(Ok(report), seen)?;
    if (report.end() == AddressRoundEnd::Deadline && returned >= deadline)
        || (expected.is_none()
            && handler_outcome == Some(Some(AddressRoundEnd::SetupDeadline))
            && handler_checked.is_some_and(|(cutoff, checked)| checked >= cutoff))
    {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "quiet setup-handler fixture exceeded its actual setup cutoff",
        )
        .into());
    }
    assert_eq!(calls, 1, "the actual setup handler was not reached once");
    assert_eq!(handler_outcome, Some(expected));
    assert!(report.driver_entered());
    assert_eq!(report.end(), expected.unwrap_or(AddressRoundEnd::Reply));
    assert!(report.primary_error().is_none());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    if expected.is_some() {
        assert!(report.attempts().is_empty());
        assert!(seen.is_none(), "a handler-retired address received a query");
    } else {
        check_query(&require_query(seen)?);
        assert_eq!(report.attempts().len(), 1);
        assert_eq!(report.attempts()[0].report().status(), Status::Header);
    }
    assert_eq!(observe_queries(&next)?.0, 0);
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    Ok(())
}

/// The actual setup handler independently checks controls after the outer guard.
/// # Errors
/// Preserve real fixture failures rather than treating them as control rejection.
#[test]
fn setup_handler_rechecks_stop_and_invalidation_with_a_real_ready_neighbor() -> Check<()> {
    for expected in [
        None,
        Some(AddressRoundEnd::Stopped),
        Some(AddressRoundEnd::Stale),
    ] {
        setup_handler_control_case(expected)?;
    }
    Ok(())
}

/// Seed only the private counter; this does not execute 2^64 public invalidations.
/// # Errors
/// Preserve preparation/runtime/native observation failures or fixture overshoot.
/// # Panics
/// Require checked overflow attribution and reaping of the already-started stop job.
fn owned_counter_boundary_case(seed: u64) -> Check<()> {
    let remote = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let (prepared, control) = prepare_address_round(checked_config(&[remote.local_addr()?])?)?;
    control.sender.send_modify(|value| value.epoch = seed);
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let stop_when = origin
        .checked_add(Duration::from_secs(5))
        .ok_or(PilotError::DeadlineOverflow)?;
    let report = runtime.block_on(run_owned(
        prepared,
        origin,
        deadline,
        Some(stop_when),
        Some(origin),
    ));
    classify_native_report(&report)?;
    if Instant::now() >= stop_when {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "private counter fixture exceeded the future-stop admission window",
        )
        .into());
    }
    assert!(report.attempts().is_empty());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    assert_eq!(control.sender.sender_count(), 1);
    let state = *control.sender.borrow();
    assert_eq!(state.epoch, u64::MAX);
    assert_eq!(state.stop, seed == u64::MAX);
    if seed == u64::MAX {
        assert_eq!(report.end(), AddressRoundEnd::Failure);
        assert!(matches!(
            report.primary_error(),
            Some(PilotError::GenerationExhausted)
        ));
    } else {
        assert_eq!(report.end(), AddressRoundEnd::Stale);
        assert!(report.primary_error().is_none());
    }
    assert_eq!(observe_queries(&remote)?.0, 0);
    Ok(())
}

/// A private MAX/MAX-1 seed bypasses historical repetition, not checked arithmetic.
/// # Errors
/// Preserve actual fixture failures from both boundary rows.
#[test]
fn private_counter_seed_run_owned_reaps_stop_on_due_invalidation_overflow() -> Check<()> {
    for seed in [u64::MAX, u64::MAX - 1] {
        owned_counter_boundary_case(seed)?;
    }
    Ok(())
}

/// Await and reap an actual future invalidation job on the existing runtime.
/// # Errors
/// Preserve genuine watch/timeout failures and an expired-before-spawn fixture.
/// # Panics
/// Require actual completion before reaping the job.
async fn reap_future_invalidation(
    control: &ControlHandle,
    observation: &mut watch::Receiver<Control>,
) -> Check<Result<(), PilotError>> {
    let when: Instant = Instant::now()
        .checked_add(Duration::from_millis(100))
        .ok_or(PilotError::DeadlineOverflow)?;
    let started: Result<Option<crate::TimerJob>, PilotError> =
        start_timer(Some(when), control.clone(), TimerAction::Invalidate);
    if Instant::now() >= when && !matches!(&started, Ok(Some(_))) {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "future invalidation fixture expired before an owned job was established",
        )
        .into());
    }
    let job: crate::TimerJob =
        product_ok(started, "future invalidation returned an immediate error")?
            .ok_or_else(|| io::Error::other("future invalidation job absent"))?;
    let notified: Result<Result<(), watch::error::RecvError>, tokio::time::error::Elapsed> =
        tokio::time::timeout(Duration::from_secs(2), observation.changed()).await;
    let completed: bool = job.is_finished();
    let reaped: Result<(), PilotError> = finish_timer(Some(job)).await;
    notified??;
    assert!(
        completed,
        "actual invalidation job was not complete before reaping"
    );
    Ok(reaped)
}

/// Exercise checked generation arithmetic without repeating public history.
/// # Errors
/// Preserve the future-timer fixture's actual failure.
/// # Panics
/// Require exact watch and runtime state at the last valid and exhausted generations.
fn future_invalidation_boundary_case(seed: u64) -> Check<()> {
    let (mut prepared, control): (PreparedAddressRound, ControlHandle) =
        prepare_address_round(checked_config(&[declared_peer(41001)])?)?;
    control
        .sender
        .send_modify(|value: &mut Control| value.epoch = seed);
    let initial: Control = *prepared.control.borrow_and_update();
    assert_eq!(initial.epoch, seed);
    assert!(!initial.stop);
    let runtime: tokio::runtime::Runtime = runtime()?;
    let reaped: Result<(), PilotError> =
        runtime.block_on(reap_future_invalidation(&control, &mut prepared.control))?;
    let state: Control = *prepared.control.borrow_and_update();
    drop(prepared);
    if let Err(error) = reaped {
        let expected_boundary: bool =
            seed == u64::MAX && matches!(error, PilotError::GenerationExhausted);
        eprintln!(
            "ADDRESS_ROUND_TIMER_RESULT expected_boundary={expected_boundary} code={}",
            error.as_str()
        );
    }
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    assert_eq!(control.sender.sender_count(), 1);
    assert_eq!(state.epoch, u64::MAX);
    assert_eq!(state.stop, seed == u64::MAX);
    if seed == u64::MAX {
        assert!(matches!(reaped, Err(PilotError::GenerationExhausted)));
    } else {
        product_ok(
            reaped,
            "MAX-1 future invalidation refused its final valid increment",
        )?;
    }
    Ok(())
}

/// Both private counter boundaries exercise the real future timer body and watch.
/// # Errors
/// Preserve actual runtime/watch errors without claiming public-history coverage.
#[test]
fn private_counter_seed_future_invalidation_notifies_and_retains_returned_result() -> Check<()> {
    for seed in [u64::MAX, u64::MAX - 1] {
        future_invalidation_boundary_case(seed)?;
    }
    Ok(())
}

/// Check only real transferred receive history, without assigning packet counters.
/// # Errors
/// Preserve a native/deadline fixture that did not establish sixty-four reads.
/// # Panics
/// Require the literal 63/64 acceptance boundary and ordered Budget continuation.
fn check_receive_boundary_history(
    report: &AddressRoundReport,
    invalid_count: u16,
    peers: &[SocketAddr; 3],
    deadline: Instant,
    returned: Instant,
    latest_setup_cutoff: Option<Instant>,
) -> Check<()> {
    if (report.end() == AddressRoundEnd::Deadline && returned >= deadline)
        || (report.end() == AddressRoundEnd::SetupDeadline
            && latest_setup_cutoff.is_some_and(|cutoff| returned >= cutoff))
    {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "receive-boundary fixture exceeded its actual original cutoff",
        )
        .into());
    }
    assert!(
        !report.attempts().is_empty(),
        "receive-boundary driver omitted its required historical attempt"
    );
    let first = report
        .attempts()
        .first()
        .ok_or_else(|| io::Error::other("receive-boundary fixture produced no first history"))?;
    if first.report().received() < 64
        && (first.report().status() == Status::Timeout
            || (invalid_count == 63 && first.report().status() == Status::Header))
    {
        eprintln!(
            "ADDRESS_ROUND_RECEIVE_INCOMPLETE status={:?} received={} rejected={}",
            first.report().status(),
            first.report().received(),
            first.report().rejected()
        );
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "native receive fixture did not establish its sixty-four-read boundary",
        )
        .into());
    }
    assert_eq!(report.end(), AddressRoundEnd::Reply);
    assert!(report.primary_error().is_none());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(
        report.attempts().len(),
        if invalid_count == 63 { 1 } else { 2 }
    );
    assert_eq!(first.peer(), peers[0]);
    assert_eq!(first.report().received(), 64);
    assert_eq!(first.report().rejected(), invalid_count);
    assert!(first.report().sent());
    assert_eq!(
        first.report().status(),
        if invalid_count == 63 {
            Status::Header
        } else {
            Status::Budget
        }
    );
    if invalid_count == 64 {
        let second = report
            .attempts()
            .get(1)
            .ok_or_else(|| io::Error::other("receive-budget successor history absent"))?;
        assert_eq!(second.peer(), peers[1]);
        assert_eq!(second.report().status(), Status::Header);
        assert_eq!(second.report().received(), 1);
        assert_eq!(second.report().rejected(), 0);
        assert!(second.report().sent());
    }
    Ok(())
}

/// Send exactly sixty-four literal datagrams only after observing the real query.
/// # Errors
/// Preserve native driver/peer errors and queue/deadline admission failures.
/// # Panics
/// Require an unchanged cutoff, actual boundary history and no third-address send.
fn receive_budget_case(invalid_count: u16) -> Check<()> {
    let first = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let third = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers = [
        first.local_addr()?,
        second.local_addr()?,
        third.local_addr()?,
    ];
    let kind = match invalid_count {
        63 => ReplyKind::WrongMode63ThenOrdinary,
        64 => ReplyKind::WrongMode64,
        _ => return Err(io::Error::other("invalid closed receive-boundary row").into()),
    };
    let config = product_ok(
        AddressRoundConfig::new(&peers, Duration::from_secs(1), Duration::from_secs(3)),
        "explicit one-second receive reservation was refused",
    )?;
    let (prepared, _control) = prepare_address_round(config)?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(3))
        .ok_or(PilotError::DeadlineOverflow)?;
    let first_peer = ReplyPeer::spawn(first, kind)?;
    let second_peer = ReplyPeer::spawn(second, ReplyKind::Ordinary)?;
    let mut first_cutoff = None;
    let mut latest_setup_cutoff = None;
    let mut first_transferred = None;
    let mut setup_count = 0_u8;
    let report = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |peer, packet, context, receiver, request_end, round_end| {
            setup_count += 1;
            latest_setup_cutoff = Some(request_end);
            if setup_count == 1 {
                first_cutoff = Some(request_end);
            }
            setup_address_request(peer, packet, context, receiver, request_end, round_end)
        },
        &mut |index, phase| {
            if index == 0 && phase == RoundCheckpoint::Before {
                first_transferred = Some(Instant::now());
            }
        },
    ));
    let returned = Instant::now();
    let first_seen = first_peer.finish();
    let second_seen = second_peer.finish();
    if let Err(error) = &second_seen {
        eprintln!(
            "ADDRESS_ROUND_PEER kind={:?} native_code={:?}",
            error.kind(),
            error.raw_os_error()
        );
    }
    let (report, first_seen) = joined_result(Ok(report), first_seen)?;
    let second_seen = second_seen?;
    check_receive_boundary_history(
        &report,
        invalid_count,
        &peers,
        deadline,
        returned,
        latest_setup_cutoff,
    )?;
    check_query(&require_query(first_seen)?);
    let cutoff = first_cutoff.ok_or_else(|| io::Error::other("actual first cutoff absent"))?;
    let transferred = first_transferred
        .ok_or_else(|| io::Error::other("actual first transfer notification absent"))?;
    if invalid_count == 64 {
        assert!(
            transferred >= cutoff,
            "Budget appeared before its original request cutoff"
        );
        let seen = require_query(second_seen)?;
        check_query(&seen);
        assert!(seen.received >= cutoff);
    } else {
        assert!(
            second_seen.is_none(),
            "valid sixty-fourth reply did not stop fallback"
        );
    }
    assert_eq!(setup_count, if invalid_count == 63 { 1 } else { 2 });
    assert_eq!(observe_queries(&third)?.0, 0);
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    Ok(())
}

/// The sixty-fourth read may commit a reply; sixty-four rejections defer to cutoff.
/// # Errors
/// Preserve native fixture inability to establish the queue/deadline boundary.
#[test]
fn real_receive_budget_boundary_distinguishes_valid_sixty_fourth_from_all_rejected() -> Check<()> {
    for invalid_count in [63, 64] {
        receive_budget_case(invalid_count)?;
    }
    Ok(())
}

/// Admit only the exact first unsent Io intentionally injected at writable handling.
/// All other native/setup/peer/cleanup failures retain the ordinary classification.
/// # Errors
/// Preserve every actual failure outside the one explicitly admitted injection.
fn classify_expected_readiness_io(report: &AddressRoundReport, expected: IoCause) -> Check<()> {
    let only_expected_io = report
        .attempts()
        .iter()
        .enumerate()
        .all(|(index, attempt)| {
            let actual = attempt.report();
            actual.status() != Status::Io
                || (index == 0
                    && !actual.sent()
                    && actual.received() == 0
                    && actual.rejected() == 0
                    && actual.io_cause().is_some_and(|cause| {
                        cause.kind() == expected.kind()
                            && cause.native_code() == expected.native_code()
                    }))
        });
    // Keep the proven cursor-invariant primary for the history assertions below;
    // it cannot turn this exact deliberately injected Io into a native failure.
    if matches!(
        report.primary_error(),
        None | Some(PilotError::InternalState)
    ) && report.cleanup_errors().iter().all(Option::is_none)
        && only_expected_io
    {
        Ok(())
    } else {
        classify_native_report(report)
    }
}

/// Independently require the injected historical Io and the real next-address reply.
/// # Errors
/// Preserve absent expected records after native causes have been classified.
/// # Panics
/// Require exact cause, zero first send/reads and ordered unchanged-driver fallback.
fn check_readiness_io_history(
    report: &AddressRoundReport,
    expected: IoCause,
    peers: &[SocketAddr; 3],
    deadline: Instant,
    returned: Instant,
    latest_setup_cutoff: Option<Instant>,
    injection_window: Option<(Instant, Instant, Instant)>,
) -> Check<()> {
    let expired_injection = report
        .attempts()
        .first()
        .is_some_and(|first| first.report().status() == Status::Timeout)
        && injection_window.is_some_and(|(cutoff, _before, after)| after >= cutoff);
    if (report.end() == AddressRoundEnd::Deadline && returned >= deadline)
        || (report.end() == AddressRoundEnd::SetupDeadline
            && latest_setup_cutoff.is_some_and(|cutoff| returned >= cutoff))
        || expired_injection
    {
        if let Some((cutoff, before, after)) = injection_window {
            eprintln!(
                "ADDRESS_ROUND_INJECTION_WINDOW started_before_cutoff={} ended_before_cutoff={}",
                before < cutoff,
                after < cutoff
            );
        }
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "readiness-Io fixture exceeded its actual original cutoff",
        )
        .into());
    }
    assert_eq!(report.end(), AddressRoundEnd::Reply);
    assert!(report.primary_error().is_none());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(report.attempts().len(), 2);
    let [first, second] = report.attempts() else {
        return Err(io::Error::other("readiness-Io history does not contain two attempts").into());
    };
    assert_eq!(first.peer(), peers[0]);
    assert_eq!(first.report().status(), Status::Io);
    assert!(!first.report().sent());
    assert_eq!(first.report().received(), 0);
    assert_eq!(first.report().rejected(), 0);
    assert!(first.report().io_cause().is_some());
    let cause = first
        .report()
        .io_cause()
        .ok_or_else(|| io::Error::other("injected writable cause absent"))?;
    assert_eq!(cause.kind(), expected.kind());
    assert_eq!(cause.native_code(), expected.native_code());
    assert_eq!(second.peer(), peers[1]);
    assert_eq!(second.report().status(), Status::Header);
    assert!(second.report().sent());
    assert_eq!(second.report().received(), 1);
    assert_eq!(second.report().rejected(), 0);
    Ok(())
}

/// Inject an actual captured refusal into writable handling on the real owned slot.
/// This is controlled error propagation, not reproduction of an OS readiness fault.
/// # Errors
/// Preserve all other native/setup/peer/cleanup failures before semantic assertions.
/// # Panics
/// Require unsent first Io, a genuine second reply and no first/third query.
#[test]
fn injected_writable_io_keeps_its_actual_cause_and_continues_to_the_real_reply() -> Check<()> {
    let first = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let second = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let third = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers = [
        first.local_addr()?,
        second.local_addr()?,
        third.local_addr()?,
    ];
    let refusal = occupied_bind_refusal()?;
    let cause = IoCause::capture(&refusal);
    let mut refusal = Some(refusal);
    let (prepared, _control) = prepare_address_round(checked_config(&peers)?)?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let responder = ReplyPeer::spawn(second, ReplyKind::Ordinary)?;
    let mut calls = 0_u8;
    let mut injected = false;
    let mut latest_setup_cutoff = None;
    let mut injection_window = None;
    let report = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |peer, packet, context, receiver, request_end, round_end| {
            calls += 1;
            latest_setup_cutoff = Some(request_end);
            let mut outcome =
                setup_address_request(peer, packet, context, receiver, request_end, round_end)?;
            if calls == 1
                && let SetupOutcome::Ready(slot) = &mut outcome
            {
                let error = refusal.take().ok_or(PilotError::InternalState)?;
                let before = Instant::now();
                guarded_writable(slot, receiver, Err(error), request_end);
                injection_window = Some((request_end, before, Instant::now()));
                injected = true;
            }
            Ok(outcome)
        },
        &mut |_, _| {},
    ));
    let returned = Instant::now();
    let seen = responder.finish();
    if let Err(error) = &seen {
        eprintln!(
            "ADDRESS_ROUND_PEER kind={:?} native_code={:?}",
            error.kind(),
            error.raw_os_error()
        );
    }
    classify_expected_readiness_io(&report, cause)?;
    let seen = seen?;
    check_readiness_io_history(
        &report,
        cause,
        &peers,
        deadline,
        returned,
        latest_setup_cutoff,
        injection_window,
    )?;
    assert!(
        injected,
        "the actual writable handler did not receive the captured refusal"
    );
    assert!(refusal.is_none());
    assert_eq!(calls, 2);
    check_query(&require_query(seen)?);
    assert_eq!(observe_queries(&first)?.0, 0);
    assert_eq!(observe_queries(&third)?.0, 0);
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    Ok(())
}

/// Send a real correlated DENY only after the B socket setup handshake.
/// # Errors
/// Preserve native datagrams and finite fixture-channel failures.
/// # Panics
/// Reject malformed actual query length or incomplete response write.
fn serve_postterminal_control(
    e_socket: &UdpSocket,
    ready: &std::sync::mpsc::SyncSender<()>,
    released: &std::sync::mpsc::Receiver<()>,
) -> io::Result<()> {
    let mut query = [0; 49];
    let (length, client) = e_socket.recv_from(&mut query)?;
    assert_eq!(length, 48);
    ready
        .send(())
        .map_err(|_| io::Error::other("query observer closed"))?;
    released
        .recv_timeout(Duration::from_secs(2))
        .map_err(io::Error::other)?;
    let mut response = [0; 48];
    response[0] = 0x24;
    response[12..16].copy_from_slice(b"DENY");
    response[24..32].copy_from_slice(&query[40..48]);
    response[32..40].copy_from_slice(&1_u64.to_be_bytes());
    response[40..48].copy_from_slice(&2_u64.to_be_bytes());
    assert_eq!(e_socket.send_to(&response, client)?, 48);
    Ok(())
}

/// Independently inspect fixed historical facts beside newly re-enabled current policy.
/// # Errors
/// Preserve current binding/guard and native quiet-peer observations.
/// # Panics
/// Reject lost original Disabled history, invented scope or any tail query.
fn assert_postterminal_policy_history(
    report: &AddressRoundReport,
    a_report: &AddressRoundReport,
    b: &crate::SourceHandle,
    e: SocketAddr,
    quiet: &UdpSocket,
) -> Check<()> {
    assert_eq!(a_report.end(), AddressRoundEnd::Control);
    assert_eq!(report.end(), AddressRoundEnd::Policy);
    assert_eq!(report.attempts().len(), 1);
    assert!(report.policy_refusals().is_empty());
    let historical = report.attempts()[0].report();
    assert_eq!(historical.status(), Status::SourcePolicy);
    assert_eq!(
        historical.source_policy_refusal(),
        Some(crate::SourcePolicyError::Disabled)
    );
    assert!(!historical.sent());
    assert_eq!(SourceMode::Managed(b.bind(e)?).pre_socket_refusal()?, None);
    assert_eq!(observe_queries(quiet)?.0, 0);
    Ok(())
}

/// Pure neighboring classifier inputs retain their deliberately distinct meanings.
/// # Panics
/// Reject an unmanaged policy result, a missing managed cause or a lost Disabled end.
fn assert_terminal_policy_neighbors() {
    assert!(matches!(
        terminal_round_end(
            Status::SourcePolicy,
            Some(crate::SourcePolicyError::Poisoned),
            false
        ),
        Err(PilotError::InternalState)
    ));
    assert!(matches!(
        terminal_round_end(Status::SourcePolicy, None, true),
        Err(PilotError::InternalState)
    ));
    assert!(matches!(
        terminal_round_end(
            Status::SourcePolicy,
            Some(crate::SourcePolicyError::Disabled),
            true
        ),
        Ok(Some(AddressRoundEnd::Policy))
    ));
}

/// A real issued slot must transfer a non-Disabled policy failure without rewriting it.
/// # Errors
/// Preserve checked owners, actual native setup/runtime and quiet-peer failures.
/// # Panics
/// Reject failed poisoning, changed primary/history or any send after lost custody.
fn assert_managed_poisoned_terminal_cause() -> Check<()> {
    assert_terminal_policy_neighbors();
    let authority = crate::source_policy::isolated_authority(crate::SourcePolicyLimits::new(
        1,
        1,
        Duration::from_millis(1),
        Duration::from_millis(4),
    )?)?;
    let source = authority.source(0)?;
    let socket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peer = socket.local_addr()?;
    let (prepared, control) = source.prepare_address_round(checked_config(&[peer])?)?;
    let bindings = prepared.source_policy.clone();
    let binding = source.bind(peer)?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut calls = 0;
    let report = runtime.block_on(run_round_with(
        prepared,
        origin,
        deadline,
        &mut |peer, packet, context, receiver, request_end, round_end| {
            let outcome = setup_address_request_bound(
                peer,
                packet,
                context,
                receiver,
                request_end,
                round_end,
                candidate_mode(bindings.as_ref(), peer)?,
            )?;
            assert!(matches!(&outcome, SetupOutcome::Ready(_)));
            calls += 1;
            let poison: Result<Result<(), crate::SourcePolicyError>, _> =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    crate::source_policy::fixture_while_locked(&binding, || {
                        std::panic::resume_unwind(Box::new(
                            "intentional isolated policy mutex poisoning",
                        ));
                    })
                }));
            assert!(
                poison.is_err(),
                "actual isolated policy mutex must be poisoned"
            );
            Ok(outcome)
        },
        &mut |_, _| {},
    ));
    drop((runtime, control));
    classify_native_report(&report)?;
    assert_eq!(calls, 1);
    assert_eq!(report.end(), AddressRoundEnd::Failure);
    assert!(
        matches!(
            report.primary_error(),
            Some(PilotError::SourcePolicy(crate::SourcePolicyError::Poisoned))
        ),
        "managed terminal must preserve its original poisoned policy cause"
    );
    assert_eq!(report.attempts().len(), 1);
    let retained = report.attempts()[0].report();
    assert_eq!(retained.status(), Status::SourcePolicy);
    assert_eq!(
        retained.source_policy_refusal(),
        Some(crate::SourcePolicyError::Poisoned)
    );
    assert!(!retained.sent());
    assert!(report.policy_refusals().is_empty());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(observe_queries(&socket)?.0, 0);
    Ok(())
}

/// Re-enable after actual policy retirement cannot reconstruct a different history.
/// # Errors
/// Preserve checked owners, bounded handshakes and every scoped native/join result.
/// # Panics
/// Reject a lost captured Disabled cause, invented source scope or forbidden tail send.
#[test]
fn managed_round_postterminal_reenable_keeps_the_actual_live_policy_cause() -> Check<()> {
    assert_managed_poisoned_terminal_cause()?;
    drop(runtime()?);
    let mut authority = crate::source_policy::isolated_authority(crate::SourcePolicyLimits::new(
        2,
        2,
        Duration::from_millis(1),
        Duration::from_millis(4),
    )?)?;
    let a = authority.source(0)?;
    let b = authority.source(1)?;
    let e_socket = UdpSocket::bind(declared_peer(0))?;
    e_socket.set_read_timeout(Some(Duration::from_secs(2)))?;
    let e = e_socket.local_addr()?;
    let quiet = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let f = quiet.local_addr()?;
    let (a_plan, a_control) = a.prepare_address_round(AddressRoundConfig::new(
        &[e],
        Duration::from_secs(1),
        Duration::from_secs(3),
    )?)?;
    let (b_plan, b_control) = b.prepare_address_round(checked_config(&[e, f])?)?;
    let bindings = b_plan.source_policy.clone();
    let (ready, observed) = std::sync::mpsc::sync_channel(1);
    let (release, released) = std::sync::mpsc::sync_channel(1);
    let (done, completed) = std::sync::mpsc::sync_channel(1);
    let (report, a_report, reenabled) = thread::scope(|scope| -> Check<_> {
        let peer = scope.spawn(move || serve_postterminal_control(&e_socket, &ready, &released));
        let a_job = scope.spawn(move || {
            let result = execute_address_round(a_plan, &ControlSchedule::new(None, None)?);
            let _delivery = done.try_send(());
            result
        });
        observed.recv_timeout(Duration::from_secs(2))?;
        let runtime = runtime()?;
        let origin = Instant::now();
        let deadline = origin
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        let mut handoff_error = None;
        let mut reenabled = None;
        let mut setups = 0;
        let report = runtime.block_on(run_round_with(
            b_plan,
            origin,
            deadline,
            &mut |peer, packet, context, control, request_end, round_end| {
                let mode = candidate_mode(bindings.as_ref(), peer)?;
                let outcome = setup_address_request_bound(
                    peer,
                    packet,
                    context,
                    control,
                    request_end,
                    round_end,
                    mode,
                )?;
                setups += 1;
                // Actual B socket exists, but no query is driven until A's real
                // correlated control has completed through its public owner.
                if matches!(&outcome, SetupOutcome::Ready(_)) {
                    let handoff = (|| -> io::Result<()> {
                        release.send(()).map_err(io::Error::other)?;
                        completed
                            .recv_timeout(Duration::from_secs(2))
                            .map_err(io::Error::other)?;
                        Ok(())
                    })();
                    if let Err(error) = handoff {
                        handoff_error = Some(error);
                        return Err(PilotError::InternalState);
                    }
                }
                Ok(outcome)
            },
            &mut |index, checkpoint| {
                if index == 0 && checkpoint == RoundCheckpoint::Before {
                    reenabled = Some((|| {
                        let target = authority.endpoint_target(e)?;
                        authority.reenable(&[target])
                    })());
                }
            },
        ));
        let a_result = a_job.join().map_err(|_| "A round worker panicked")?;
        let peer_result = peer.join().map_err(|_| "A control peer panicked")?;
        peer_result?;
        let a_report = a_result?;
        if let Some(error) = handoff_error {
            return Err(error.into());
        }
        assert_eq!(setups, 1);
        Ok((report, a_report, reenabled))
    })?;
    drop((a_control, b_control));
    reenabled.ok_or("postterminal observer did not run")??;
    assert_postterminal_policy_history(&report, &a_report, &b, e, &quiet)
}

/// Distinct independently valid policy relationships offered to the real receiver.
enum SetupBindingMismatch {
    /// Same source/configuration, with another genuinely bound endpoint.
    Endpoint,
    /// Same source/endpoint, with a genuinely replaced installed revision.
    ReplacedConfiguration,
}

/// Observe the exact receiving refusal and release even an incorrectly admitted slot.
/// # Errors
/// Preserve genuine native producer failures and socket release/rebind failures.
/// # Panics
/// Reject missing custody refusal or a query before original candidate admission.
fn require_setup_binding_refusal(
    received: Result<SetupOutcome, PilotError>,
    local: Option<SocketAddr>,
    peers: [&UdpSocket; 2],
) -> Check<()> {
    let refused = matches!(
        &received,
        Err(PilotError::SourcePolicy(crate::SourcePolicyError::Foreign))
    );
    match received {
        Err(PilotError::SourcePolicy(crate::SourcePolicyError::Foreign)) => {}
        Err(error) => return Err(error.into()),
        Ok(outcome) => drop(outcome),
    }
    let local = local.ok_or("fixture never produced its genuine Ready socket")?;
    // An accepted faulty slot is released before the negative assertion as well.
    let rebound = UdpSocket::bind(local);
    assert!(
        refused,
        "actual setup receiver accepted mismatched source configuration/endpoint custody"
    );
    drop(rebound?);
    for peer in peers {
        assert_eq!(observe_queries(peer)?.0, 0);
    }
    Ok(())
}

/// Reject a genuine native setup that does not belong to its original candidate.
/// # Errors
/// Preserve real setup/receiver failures, retained native socket and cleanup errors.
/// # Panics
/// Reject accepted misplaced custody, renewed cutoffs, debits or a retained socket.
fn managed_setup_binding_mismatch(case: &SetupBindingMismatch) -> Check<()> {
    let mut authority = crate::source_policy::isolated_authority(crate::SourcePolicyLimits::new(
        1,
        2,
        Duration::from_millis(1),
        Duration::from_millis(4),
    )?)?;
    let source = authority.source(0)?;
    let expected_socket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let alternative_socket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers = [
        expected_socket.local_addr()?,
        alternative_socket.local_addr()?,
    ];
    let original =
        authority.install_source_configuration(&source, crate::SourceAddressSet::new(&peers)?)?;
    let (mut prepared, control) = source.prepare_address_round(AddressRoundConfig::new(
        &peers[..1],
        Duration::from_secs(2),
        Duration::from_secs(4),
    )?)?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(prepared.config.round_timeout)
        .ok_or(PilotError::DeadlineOverflow)?;
    let context = Arc::new(RunClockContext { origin });
    let mut cursor = Progress::new(&prepared.config, deadline);
    let claim = cursor
        .claim_next(origin)?
        .ok_or("valid setup fixture lost its original claim")?;
    let plan = checked_candidate_setup(&prepared, &claim, &context, deadline)?;
    // Preparation precedes replacement; this is a deterministic context mismatch.
    let (actual_peer, actual_configuration) = match case {
        SetupBindingMismatch::Endpoint => (peers[1], original.clone()),
        SetupBindingMismatch::ReplacedConfiguration => (
            peers[0],
            authority.replace_source_configuration(&original, original.addresses().clone())?,
        ),
    };
    let actual_mode = SourceMode::Managed(source.bind(actual_peer)?);
    let mut returned_local = None;
    let received = runtime.block_on(setup_candidate(
        &plan,
        &mut prepared.control,
        &mut |_, packet, observed_context, receiver, request_end, round_end| {
            assert_eq!(packet, plan.packet);
            assert!(Arc::ptr_eq(&observed_context, &plan.context));
            assert_eq!((request_end, round_end), (plan.request_end, plan.round_end));
            // The actual peer matches the genuine offered binding, not the plan.
            let outcome = setup_address_request_bound(
                actual_peer,
                packet,
                observed_context,
                receiver,
                request_end,
                round_end,
                actual_mode.clone(),
            )?;
            if let SetupOutcome::Ready(slot) = &outcome {
                assert_eq!(slot.peer, actual_peer);
                assert!(!slot.sent());
                assert_eq!((slot.received, slot.rejected), (0, 0));
                let observed = slot
                    .policy
                    .source_context()
                    .ok_or(PilotError::InternalState)?;
                assert!(observed.identity().same_source(&source.identity()));
                assert!(
                    observed
                        .configuration()
                        .is_some_and(|value| value.same_configuration(&actual_configuration))
                );
                returned_local = Some(slot.local);
            }
            Ok(outcome)
        },
    ));
    require_setup_binding_refusal(
        received,
        returned_local,
        [&expected_socket, &alternative_socket],
    )?;
    for peer in [peers[0], actual_peer] {
        let retained = source.policy_snapshot(peer)?;
        assert!(retained.source().floor().is_none() && retained.endpoint().floor().is_none());
    }
    // Claim has no Drop: last use above releases its borrow without acknowledging it.
    assert!(matches!(
        cursor.claim_next(origin),
        Err(PilotError::InternalState)
    ));
    drop(control);
    Ok(())
}

/// Reject a genuine but wrong setup owner before driving any native query.
/// # Errors
/// Preserve genuine allocator, runtime, public preparation and joined peer errors.
/// # Panics
/// Reject an unmanaged downgrade or foreign source binding; retain a public healthy neighbor.
#[test]
fn managed_round_receiving_rejects_downgraded_and_foreign_bindings_before_send() -> Check<()> {
    let authority = crate::source_policy::isolated_authority(crate::SourcePolicyLimits::new(
        2,
        1,
        Duration::from_millis(1),
        Duration::from_millis(4),
    )?)?;
    let source = authority.source(0)?;
    let other = authority.source(1)?;
    let socket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peer = socket.local_addr()?;
    for foreign in [false, true] {
        let (prepared, control) = source.prepare_address_round(checked_config(&[peer])?)?;
        let wrong = if foreign {
            SourceMode::Managed(other.bind(peer)?)
        } else {
            SourceMode::UnmanagedLab
        };
        let runtime = runtime()?;
        let origin = Instant::now();
        let end = origin
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        let report = runtime.block_on(run_round_with(
            prepared,
            origin,
            end,
            &mut |peer, packet, context, control, request_end, round_end| {
                setup_address_request_bound(
                    peer,
                    packet,
                    context,
                    control,
                    request_end,
                    round_end,
                    wrong.clone(),
                )
            },
            &mut |_, _| {},
        ));
        drop(control);
        assert_eq!(report.end(), AddressRoundEnd::Failure);
        assert!(matches!(
            report.primary_error(),
            Some(PilotError::SourcePolicy(crate::SourcePolicyError::Foreign))
        ));
        assert!(report.attempts().is_empty() && report.policy_refusals().is_empty());
        assert_eq!(observe_queries(&socket)?.0, 0);
    }
    for mismatch in [
        SetupBindingMismatch::Endpoint,
        SetupBindingMismatch::ReplacedConfiguration,
    ] {
        managed_setup_binding_mismatch(&mismatch)?;
    }
    let (prepared, control) = source.prepare_address_round(checked_config(&[peer])?)?;
    let responder = ReplyPeer::spawn(socket, ReplyKind::Ordinary)?;
    let result = execute_address_round(prepared, &ControlSchedule::new(None, None)?);
    let joined = responder.finish();
    let (report, seen) = joined_result(result, joined)?;
    drop(control);
    assert_eq!(report.end(), AddressRoundEnd::Reply);
    assert_eq!(report.attempts().len(), 1);
    check_query(&require_query(seen)?);
    Ok(())
}

/// One synthetic receiving proposal after genuine managed header completion.
#[derive(Clone, Copy)]
enum AddressTransferProposal {
    /// Preserve the genuine final commit's original managed identity.
    Original,
    /// Preserve original history despite a later configuration replacement.
    OriginalAfterReplacement,
    /// Substitute a genuine newer configuration from the same source.
    ReplacedConfiguration,
    /// Replace only historical provenance with another valid catalogue source.
    Foreign,
    /// Remove only the managed provenance, without changing its actual header.
    Missing,
    /// Move the terminal reading one nanosecond before socket registration.
    ReversedTiming,
    /// Move registration one nanosecond before the exact fixture claim.
    RegistrationBeforeClaim,
    /// Remove the terminal reading required to build a slot report.
    MissingTerminalTime,
}

/// Admit native fixture observations only after the actual peer has been joined.
/// # Errors
/// Preserve the driver failure, joined peer cause and original request cutoff.
/// # Panics
/// Require one genuine ordinary header with exactly one accepted receive.
fn joined_source_transfer_slot(
    produced: Check<LiveSlot>,
    joined: io::Result<Option<SeenQuery>>,
    request_end: Instant,
) -> Check<LiveSlot> {
    if let Err(error) = &joined {
        eprintln!(
            "ADDRESS_ROUND_SOURCE_TRANSFER_PEER kind={:?} native_code={:?}",
            error.kind(),
            error.raw_os_error()
        );
    }
    let slot = produced?;
    let seen = require_query(joined?)?;
    check_query(&seen);
    let terminal = slot.terminal().ok_or("actual request was not terminal")?;
    if let Some(cause) = terminal.io_cause() {
        return Err(cause
            .native_code()
            .map_or_else(
                || io::Error::new(cause.kind(), "source-transfer native datagram failed"),
                io::Error::from_raw_os_error,
            )
            .into());
    }
    if terminal.status() == Status::Timeout && Instant::now() >= request_end {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "source-transfer fixture exceeded its original request cutoff",
        )
        .into());
    }
    assert_eq!(terminal.status(), Status::Header);
    assert!(slot.sent());
    assert_eq!((slot.received, slot.rejected), (1, 0));
    Ok(slot)
}

/// Observe the actual adopted healthy neighbor independently of its transfer result.
/// # Panics
/// Reject an omitted history, relabelled peer, changed counters or wrong source.
fn assert_source_transfer_history(
    report: &AddressRoundReport,
    source: &crate::SourceHandle,
    peer: SocketAddr,
    observed: u8,
    (registered_at, terminal_at): (Instant, Instant),
) {
    assert_eq!(observed, 2);
    assert!(report.unreported_attempt().is_none());
    assert_eq!(report.attempts().len(), 1);
    let accepted = &report.attempts()[0];
    assert_eq!(accepted.peer(), peer);
    assert_eq!(accepted.registered_at(), registered_at);
    assert_eq!(accepted.terminal_at(), terminal_at);
    assert_eq!(accepted.report().status(), Status::Header);
    assert_eq!(
        (accepted.report().received(), accepted.report().rejected()),
        (1, 0)
    );
    assert!(accepted.report().facts().is_some_and(|facts| {
        facts
            .source_identity()
            .is_some_and(|identity| identity.same_source(&source.identity()))
    }));
}

/// Observe the original socket registration after a refused terminal transfer.
/// # Panics
/// Reject lost registration, invented history, or acknowledged cursor progress.
fn assert_source_transfer_refusal(
    report: &AddressRoundReport,
    observed: u8,
    peer: SocketAddr,
    (registered_at, window): (Instant, AddressAttemptWindow),
) {
    let registration: Option<(u8, SocketAddr, Instant, AddressAttemptWindow)> =
        report.unreported_attempt().map(|attempt| {
            (
                attempt.index(),
                attempt.peer(),
                attempt.registered_at(),
                attempt.window(),
            )
        });
    assert_eq!(registration, Some((0, peer, registered_at, window)));
    assert_eq!(observed, 0);
    assert!(report.attempts().is_empty() && report.policy_refusals().is_empty());
    assert_eq!(report.end(), AddressRoundEnd::Exhausted);
    assert!(report.primary_error().is_none());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
}

/// Prepare one controlled transfer from a real terminal request after peer join.
/// # Errors
/// Preserve original chronology, configuration and bound source/endpoint failures.
/// # Panics
/// Reject missing original provenance or a replacement that reuses its identity.
fn propose_address_transfer_history(
    slot: &mut LiveSlot,
    proposal: AddressTransferProposal,
    authority: &mut crate::SourcePolicyAuthority,
    original_configuration: &crate::SourceConfigurationSnapshot,
    source: &crate::SourceHandle,
    foreign: &crate::SourceHandle,
    peer: SocketAddr,
) -> Check<()> {
    if matches!(proposal, AddressTransferProposal::ReversedTiming) {
        slot.terminal_at = Some(
            slot.registered_at
                .checked_sub(Duration::from_nanos(1))
                .ok_or(PilotError::DeadlineOverflow)?,
        );
    }
    if matches!(proposal, AddressTransferProposal::RegistrationBeforeClaim) {
        slot.registered_at = slot
            .run_context
            .origin
            .checked_sub(Duration::from_nanos(1))
            .ok_or(PilotError::DeadlineOverflow)?;
    }
    let crate::Phase::Done(TerminalOutcome::Header { facts, .. }, _) = &mut slot.phase else {
        return Err("genuine ordinary terminal result lost its facts".into());
    };
    assert!(
        facts
            .source_identity()
            .is_some_and(|identity| identity.same_source(&source.identity()))
    );
    assert!(
        facts
            .source_configuration()
            .is_some_and(|value| value.same_configuration(original_configuration))
    );
    if matches!(
        proposal,
        AddressTransferProposal::OriginalAfterReplacement
            | AddressTransferProposal::ReplacedConfiguration
    ) {
        let replacement = authority.replace_source_configuration(
            original_configuration,
            original_configuration.addresses().clone(),
        )?;
        assert!(!replacement.same_configuration(original_configuration));
    }
    // These are synthetic transfer inputs, not different native acquisitions.
    match proposal {
        AddressTransferProposal::Original
        | AddressTransferProposal::OriginalAfterReplacement
        | AddressTransferProposal::ReversedTiming
        | AddressTransferProposal::RegistrationBeforeClaim => {}
        AddressTransferProposal::ReplacedConfiguration => {
            facts.source_context = SourceMode::Managed(source.bind(peer)?).source_context();
        }
        AddressTransferProposal::Foreign => {
            facts.source_context = SourceMode::Managed(foreign.bind(peer)?).source_context();
        }
        AddressTransferProposal::Missing => facts.source_context = None,
        AddressTransferProposal::MissingTerminalTime => slot.terminal_at = None,
    }
    Ok(())
}

/// Transfer one real completed request through its original round claim.
/// # Errors
/// Preserve allocation, setup, native I/O, runtime and joined peer failures.
/// # Panics
/// Refuse misplaced provenance or reversed timing before adopting history or acknowledging progress.
fn source_transfer_case(proposal: AddressTransferProposal) -> Check<()> {
    let mut authority = crate::source_policy::isolated_authority(crate::SourcePolicyLimits::new(
        2,
        2,
        Duration::from_millis(1),
        Duration::from_millis(4),
    )?)?;
    let source = authority.source(0)?;
    let foreign = authority.source(1)?;
    let socket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let quiet = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let peers = [socket.local_addr()?, quiet.local_addr()?];
    let original_configuration =
        authority.install_source_configuration(&source, crate::SourceAddressSet::new(&peers)?)?;
    let config = checked_config(&peers)?;
    let bindings = source.bind_round(&peers)?;
    let (mut prepared, control) = prepare_with_policy(config, Some(bindings), |bytes| {
        fixed_entropy(bytes);
        Ok(())
    })?;
    let runtime = runtime()?;
    let origin = Instant::now();
    let deadline = origin
        .checked_add(prepared.config.round_timeout)
        .ok_or(PilotError::DeadlineOverflow)?;
    let context = Arc::new(RunClockContext { origin });
    let mut cursor = Progress::new(&prepared.config, deadline);
    let claim = cursor
        .claim_next(origin)?
        .ok_or("known-valid source-transfer phase had no first claim")?;
    let window: AddressAttemptWindow = claim.window();
    let plan = checked_candidate_setup(&prepared, &claim, &context, deadline)?;
    let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let responder = ReplyPeer::spawn(socket, ReplyKind::Ordinary)?;
    let produced: Check<LiveSlot> = runtime.block_on(async {
        let outcome = setup_address_request_bound(
            plan.peer,
            plan.packet,
            Arc::clone(&plan.context),
            &mut prepared.control,
            plan.request_end,
            plan.round_end,
            plan.mode.clone(),
        )?;
        let SetupOutcome::Ready(slot) = outcome else {
            return Err("known-valid source-transfer setup did not create its request".into());
        };
        Ok(run_attempt(*slot, &mut prepared.control, plan.request_end, limits).await)
    });
    let joined = responder.finish();
    let mut slot = joined_source_transfer_slot(produced, joined, plan.request_end)?;
    let timing: (Instant, Instant) = (
        slot.registered_at,
        slot.terminal_at.ok_or(PilotError::InternalState)?,
    );
    propose_address_transfer_history(
        &mut slot,
        proposal,
        &mut authority,
        &original_configuration,
        &source,
        &foreign,
        peers[0],
    )?;
    let observed_registration: (Instant, AddressAttemptWindow) = (slot.registered_at, window);
    let mut report = AddressRoundReport::empty(None);
    let mut observed = 0_u8;
    let transferred = transfer_candidate_report(
        slot,
        claim,
        &mut report,
        &mut prepared.control,
        &plan,
        &mut |_, _| observed += 1,
    );
    match proposal {
        AddressTransferProposal::Original | AddressTransferProposal::OriginalAfterReplacement => {
            assert_eq!(transferred?, Some(AddressRoundEnd::Reply));
            assert_source_transfer_history(&report, &source, peers[0], observed, timing);
            assert_eq!(report.attempts()[0].window(), window);
        }
        AddressTransferProposal::Foreign
        | AddressTransferProposal::Missing
        | AddressTransferProposal::ReplacedConfiguration
        | AddressTransferProposal::ReversedTiming
        | AddressTransferProposal::RegistrationBeforeClaim
        | AddressTransferProposal::MissingTerminalTime => {
            assert!(matches!(transferred, Err(PilotError::InternalState)));
            assert_source_transfer_refusal(&report, observed, peers[0], observed_registration);
            assert!(matches!(
                cursor.claim_next(origin),
                Err(PilotError::InternalState)
            ));
        }
    }
    assert_eq!(observe_queries(&quiet)?.0, 0);
    drop(control);
    Ok(())
}

/// A refused transfer retains registration while leaving terminal history and cursor unchanged.
/// # Errors
/// Preserve each independent phase's actual setup, native, runtime and peer errors.
/// # Panics
/// Reject substituted facts while preserving the genuine transfer neighbor.
#[test]
fn managed_source_provenance_address_transfer_binds_the_original_candidate() -> Check<()> {
    for proposal in [
        AddressTransferProposal::Original,
        AddressTransferProposal::OriginalAfterReplacement,
        AddressTransferProposal::ReplacedConfiguration,
        AddressTransferProposal::Foreign,
        AddressTransferProposal::Missing,
        AddressTransferProposal::ReversedTiming,
        AddressTransferProposal::RegistrationBeforeClaim,
        AddressTransferProposal::MissingTerminalTime,
    ] {
        source_transfer_case(proposal)?;
    }
    Ok(())
}

/// Inspect the exact scoped refusal and the independently observed accepted neighbor.
/// # Panics
/// Reject a generic failure, guessed scope, fabricated attempt or missing Header.
fn assert_reclassified_round(report: &AddressRoundReport, source_refused: bool, f: SocketAddr) {
    assert!(report.driver_entered());
    assert!(report.primary_error().is_none());
    assert_eq!(report.policy_refusals().len(), 1);
    assert_eq!(report.policy_refusals()[0].index(), 0);
    if source_refused {
        assert_eq!(report.end(), AddressRoundEnd::SourceRestricted);
        assert!(report.attempts().is_empty());
        assert_eq!(
            report.policy_refusals()[0].scope(),
            AddressPolicyRefusalScope::Source
        );
    } else {
        assert_eq!(report.end(), AddressRoundEnd::Reply);
        assert_eq!(report.attempts().len(), 1);
        assert_eq!(report.attempts()[0].peer(), f);
        assert_eq!(
            report.policy_refusals()[0].scope(),
            AddressPolicyRefusalScope::Endpoint
        );
    }
}

/// Fresh Disabled during contention must return to the actual scoped classifier.
/// # Errors
/// Preserve genuine setup/guard/control-kernel work and bounded joined peer errors.
/// # Panics
/// Reject Failure/scope guesses, a lost healthy alternative or any skipped query.
#[test]
fn managed_round_reclassifies_restriction_after_actual_setup_contention() -> Check<()> {
    for source_refused in [false, true] {
        let authority = crate::source_policy::isolated_authority(crate::SourcePolicyLimits::new(
            2,
            2,
            Duration::from_millis(1),
            Duration::from_millis(4),
        )?)?;
        let source = authority.source(0)?;
        let control_source = authority.source(usize::from(!source_refused))?;
        let quiet = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let responding = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let (e, f) = (quiet.local_addr()?, responding.local_addr()?);
        let binding = control_source.bind(e)?;
        // This ancillary timing control uses the actual reserve/control kernels;
        // the separate public A/E controls establish real UDP control admission.
        let mut request =
            crate::source_policy::fixture_send(&binding, &Arc::new(()), Instant::now())?;
        let (prepared, control) = source.prepare_address_round(checked_config(&[e, f])?)?;
        let bindings = prepared.source_policy.clone();
        let responder = if source_refused {
            None
        } else {
            Some(ReplyPeer::spawn(responding, ReplyKind::Ordinary)?)
        };
        let runtime = runtime()?;
        let origin = Instant::now();
        let end = origin
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        let mut contended = false;
        let report = runtime.block_on(run_round_with(
            prepared,
            origin,
            end,
            &mut |peer, packet, context, receiver, request_end, round_end| {
                let mode = candidate_mode(bindings.as_ref(), peer)?;
                if !contended {
                    let outcome = crate::source_policy::fixture_while_locked(&binding, || {
                        setup_address_request_bound(
                            peer,
                            packet,
                            context,
                            receiver,
                            request_end,
                            round_end,
                            mode,
                        )
                    })
                    .map_err(PilotError::SourcePolicy)?;
                    assert!(matches!(
                        outcome,
                        Err(PilotError::SourcePolicy(
                            crate::SourcePolicyError::Contended
                        ))
                    ));
                    contended = true;
                    crate::source_policy::fixture_control(
                        &binding,
                        &mut request,
                        u32::from_be_bytes(*b"DENY"),
                        Instant::now(),
                    )
                    .map_err(PilotError::SourcePolicy)?;
                    return outcome;
                }
                setup_address_request_bound(
                    peer,
                    packet,
                    context,
                    receiver,
                    request_end,
                    round_end,
                    mode,
                )
            },
            &mut |_, _| {},
        ));
        let seen = responder.map(ReplyPeer::finish);
        drop(control);
        assert!(contended);
        assert_eq!(observe_queries(&quiet)?.0, 0);
        assert_reclassified_round(&report, source_refused, f);
        match (source_refused, seen) {
            (true, None) => {}
            (false, Some(observed)) => check_query(&require_query(observed?)?),
            _ => {
                return Err(io::Error::other(
                    "actual fixture worker presence contradicts its admitted scope",
                )
                .into());
            }
        }
    }
    Ok(())
}
