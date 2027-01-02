// SPDX-License-Identifier: GPL-2.0-only
//! Real socket controls using public fixture values in a private loopback namespace.

use std::cell::Cell;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use aes_siv::{KeyInit, siv::Aes128Siv};
use nevrotick_s115_aes_siv_fixture::sealing::{
    PreparedAlgorithm15Request, prepare_algorithm15_request,
};
use ntp_wire::{
    FrameLimits, NtsClientRequest, NtsKeFrameLimits, NtsKeNtpv4Negotiation, NtsKeNtpv4Offer,
    RawHeader, RawNtsKeMessage, decode_fixed_header, frame_nts_ke_message, negotiate_nts_ke_ntpv4,
    read_nts_ke_ntpv4_offer,
};
use zeroize::Zeroizing;

use super::super::{
    Config, Failed, Flow, InitialReply, Mode, OFFER, protected_response, publish_endpoints,
    tests::arguments,
};
use super::{Budget, ClientExit, Failure, PacketFailure, ProtectedUdp, SuccessorReply};

/// Public request authentication key for the controlled socket tests.
const C2S: [u8; 32] = [0x51; 32];
/// Separate public response authentication key.
const S2C: [u8; 32] = [0xbc; 32];
/// Nonzero request transmit field to echo as the response's origin.
const TRANSMIT: [u8; 8] = [0x01, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe];
/// One controlled client correlation identifier.
const UID: [u8; 32] = [0x86; 32];
/// Public initial cookie expected by the standalone KE peer.
const COOKIE: [u8; 12] = [
    0xaa, 0xbb, 0xcc, 0xdd, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80,
];
/// Fixed public nonce for checking the supplied response nonce path.
const SERVER_NONCE: [u8; 16] = [0x93; 16];

/// Closed diagnostic labels for failed test setup or reads.
type TestResult<T = ()> = Result<T, &'static str>;

/// Prepare the exact 252-byte shape with the Engine's underlying request formatter.
///
/// # Errors
/// Preserve a failure in fixture encoding, bounds or authentication setup.
fn request() -> TestResult<[u8; 252]> {
    request_with(TRANSMIT, &UID, &COOKIE, &[0x34; 16])
}

/// Use the actual client encoder for a second cookie and correlation.
///
/// # Errors
/// Preserve fixture header, limits, sealing and output-extent refusals.
fn request_with(
    transmit: [u8; 8],
    uid: &[u8; 32],
    cookie: &[u8; 12],
    nonce: &[u8; 16],
) -> TestResult<[u8; 252]> {
    request_in_session(&C2S, transmit, uid, cookie, nonce)
}

/// Encode one request with the chosen session's fixture key only.
///
/// # Errors
/// Refuse incomplete setup or an unrepresentable or unsealed request.
fn request_in_session(
    key: &[u8; 32],
    transmit: [u8; 8],
    uid: &[u8; 32],
    cookie: &[u8; 12],
    nonce: &[u8; 16],
) -> TestResult<[u8; 252]> {
    let mut header_bytes: [u8; 48] = [0; 48];
    header_bytes[0] = 0x23;
    header_bytes[40..48].copy_from_slice(&transmit);
    let header: RawHeader = decode_fixed_header(&header_bytes).map_err(|_| "fixture-header")?;
    let limits: FrameLimits = FrameLimits::new(252, 10).map_err(|_| "fixture-limits")?;
    let mut storage: [u8; 252] = [0; 252];
    let prepared: PreparedAlgorithm15Request<'_> =
        prepare_algorithm15_request(&header, uid, cookie, 7, &mut storage, limits)
            .map_err(|_| "fixture-prepare")?;
    let sealed: NtsClientRequest<'_> = prepared.seal(key, nonce).map_err(|_| "fixture-seal")?;
    sealed
        .packet_bytes()
        .try_into()
        .map_err(|_| "fixture-length")
}

/// Prepare the sole client socket with a bounded verification read.
///
/// # Errors
/// Refuse failure to bind or configure the private receiver.
fn client() -> TestResult<UdpSocket> {
    let client: UdpSocket =
        UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).map_err(|_| "client-bind")?;
    client
        .set_read_timeout(Some(Duration::from_millis(100)))
        .map_err(|_| "client-timeout")?;
    Ok(client)
}

/// Send test input exactly once before executing the owner's bounded receive.
///
/// # Errors
/// Refuse a failed or partial fixture send.
fn send(client: &UdpSocket, bytes: &[u8], endpoint: SocketAddrV4) -> TestResult {
    let sent: usize = client.send_to(bytes, endpoint).map_err(|_| "client-send")?;
    if sent != bytes.len() {
        return Err("client-short-send");
    }
    Ok(())
}

/// Observe a bounded interval in which the receiver obtains no further datagram.
///
/// # Panics
/// Panic if a datagram is delivered or the socket fails for another reason.
fn assert_no_reply(client: &UdpSocket) {
    let mut data: [u8; 141] = [0; 141];
    assert!(matches!(
        client.recv_from(&mut data),
        Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
    ));
}

/// Verify the initial reply and return its literal replacement cookie.
///
/// # Errors
/// Preserve an invalid shape or a failure to open the received bytes.
///
/// # Panics
/// Panic if the reply fails to carry the expected correlation or cookie.
fn check_reply(reply: &[u8; 140]) -> TestResult<[u8; 12]> {
    let cookie: [u8; 12] = open_ordinary(reply, TRANSMIT, &UID, &SERVER_NONCE)?;
    assert_eq!(
        cookie,
        [
            0x83, 0x73, 0x63, 0x53, 0x43, 0x33, 0x23, 0x13, 0x91, 0x92, 0x93, 0x94
        ]
    );
    Ok(cookie)
}

/// Open the whole ordinary reply against independently selected correlation and nonce.
///
/// # Errors
/// Refuse invalid tag or cookie extents or a directional opening failure.
///
/// # Panics
/// Panic if the envelope, correlation or opened cookie field differs.
fn open_ordinary(
    reply: &[u8; 140],
    origin: [u8; 8],
    uid: &[u8; 32],
    nonce: &[u8; 16],
) -> TestResult<[u8; 12]> {
    open_in_session(&S2C, reply, origin, uid, nonce)
}

/// Check the response using the client's expected key and original correlation.
///
/// # Errors
/// Preserve any authentication or field-extent error.
///
/// # Panics
/// Fail on the wrong clear fields or decrypted cookie shape.
fn open_in_session(
    key: &[u8; 32],
    reply: &[u8; 140],
    origin: [u8; 8],
    uid: &[u8; 32],
    nonce: &[u8; 16],
) -> TestResult<[u8; 12]> {
    assert_eq!(&reply[..2], &[0x24, 2]);
    assert_eq!(&reply[24..32], origin);
    assert_eq!(&reply[48..52], &[1, 4, 0, 36]);
    assert_eq!(&reply[52..84], uid);
    assert_eq!(&reply[84..92], &[4, 4, 0, 56, 0, 16, 0, 32]);
    assert_eq!(&reply[92..108], nonce);

    let tag: &[u8; 16] = reply[108..124].try_into().map_err(|_| "reply-tag")?;
    let mut body: [u8; 16] = reply[124..].try_into().map_err(|_| "reply-body")?;
    Aes128Siv::new(key.into())
        .decrypt_inout_detached(
            [&reply[..84], &reply[92..108]],
            (&mut body[..]).into(),
            tag.into(),
        )
        .map_err(|_| "reply-authentication")?;
    assert_eq!(&body[..4], &[2, 4, 0, 16]);
    body[4..].try_into().map_err(|_| "replacement-size")
}

/// Decode the real KE response with the independent wire negotiation reader.
/// # Errors
/// Preserve offer, framing and negotiation failures.
/// # Panics
/// The advertised UDP port must belong to the still-bound socket.
fn negotiated_peer(server: &ProtectedUdp) -> TestResult<SocketAddrV4> {
    let limits: NtsKeFrameLimits = NtsKeFrameLimits::new(38, 5).map_err(|_| "ke-limits")?;
    let offer_frame: RawNtsKeMessage<'_> =
        frame_nts_ke_message(&OFFER, limits).map_err(|_| "ke-offer-frame")?;
    let offer: NtsKeNtpv4Offer<'_> =
        read_nts_ke_ntpv4_offer(&offer_frame).map_err(|_| "ke-offer")?;
    let response: [u8; 38] = protected_response(server.port());
    let response_frame: RawNtsKeMessage<'_> =
        frame_nts_ke_message(&response, limits).map_err(|_| "ke-response-frame")?;
    let negotiation: NtsKeNtpv4Negotiation<'_> =
        negotiate_nts_ke_ntpv4(&offer, response_frame).map_err(|_| "ke-negotiation")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(
        Ipv4Addr::LOCALHOST,
        negotiation.port_hint().ok_or("ke-port")?,
    );
    assert_eq!(endpoint.port(), server.port().get());
    Ok(endpoint)
}

/// The peer responds once from its advertised port and releases its socket.
/// # Errors
/// Preserve setup, send, exchange, receive, framing or release failures.
/// # Panics
/// Panic if the selected source, correlation or reply count differs.
#[test]
fn protected_udp_replies_once_from_advertised_port() -> TestResult {
    let budget: Budget = Budget::new(Instant::now()).map_err(|_| "fixture-budget")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    let endpoint: SocketAddrV4 = negotiated_peer(&server)?;
    let client: UdpSocket = client()?;
    let packet: [u8; 252] = request()?;
    send(&client, &packet, endpoint)?;
    send(&client, &packet, endpoint)?;

    server
        .exchange(&budget, &C2S, &S2C, |nonce| {
            *nonce = SERVER_NONCE;
            Ok(())
        })
        .map_err(|_| "server-exchange")?;
    let mut buffer: [u8; 141] = [0; 141];
    let (length, sender): (usize, SocketAddr) = client
        .recv_from(&mut buffer)
        .map_err(|_| "client-receive")?;
    assert_eq!(length, 140);
    assert_eq!(sender, SocketAddr::V4(endpoint));
    let reply: &[u8; 140] = buffer[..length].try_into().map_err(|_| "reply-size")?;
    let _replacement: [u8; 12] = check_reply(reply)?;
    assert_no_reply(&client);

    let recovered: UdpSocket = UdpSocket::bind(endpoint).map_err(|_| "socket-still-held")?;
    drop(recovered);
    Ok(())
}

/// A forged first datagram prevents replies even with a valid neighbor queued.
///
/// # Errors
/// Preserve setup and fixture sends.
///
/// # Panics
/// Panic if the first packet fails to terminate the exchange or any reply arrives.
#[test]
fn protected_udp_rejects_tamper_and_does_not_read_valid_neighbor() -> TestResult {
    let budget: Budget = Budget::new(Instant::now()).map_err(|_| "fixture-budget")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
    let client: UdpSocket = client()?;
    let packet: [u8; 252] = request()?;
    let mut tampered: [u8; 252] = packet;
    tampered[251] ^= 1;
    send(&client, &tampered, endpoint)?;
    send(&client, &packet, endpoint)?;

    assert_eq!(
        server.exchange(&budget, &C2S, &S2C, |nonce| {
            *nonce = SERVER_NONCE;
            Ok(())
        }),
        Err(Failure::Datagram(PacketFailure::Authentication))
    );
    assert_no_reply(&client);
    Ok(())
}

/// A larger datagram with an exact authenticated prefix fails before nonce use.
///
/// # Errors
/// Preserve setup, fixture construction and send failures.
///
/// # Panics
/// Panic if truncation admits the prefix or if the peer publishes any reply.
#[test]
fn protected_udp_rejects_overlong_authenticated_prefix() -> TestResult {
    let budget: Budget = Budget::new(Instant::now()).map_err(|_| "fixture-budget")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
    let client: UdpSocket = client()?;
    let mut overlong: [u8; 254] = [0; 254];
    overlong[..252].copy_from_slice(&request()?);
    send(&client, &overlong, endpoint)?;

    let attempted_fill: Cell<bool> = Cell::new(false);
    let result: Result<(), Failure> = server.exchange(&budget, &C2S, &S2C, |_| {
        attempted_fill.set(true);
        Err(Failure::Entropy)
    });
    assert_eq!(result, Err(Failure::Datagram(PacketFailure::Length)));
    assert!(!attempted_fill.get());
    assert_no_reply(&client);
    Ok(())
}

/// Reaching the original deadline during nonce work prevents the send.
///
/// # Errors
/// Preserve setup, fixture construction and send failures.
///
/// # Panics
/// Panic if expiration is mishandled or the peer publishes a datagram.
#[test]
fn protected_udp_refuses_at_original_deadline_after_entropy() -> TestResult {
    let origin: Instant = Instant::now();
    let budget: Budget = Budget::new(origin).map_err(|_| "fixture-budget")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
    let client: UdpSocket = client()?;
    send(&client, &request()?, endpoint)?;

    let observed: Cell<Instant> = Cell::new(origin);
    let result: Result<(), Failure> = server.exchange_with_clock(
        &budget,
        &C2S,
        &S2C,
        |nonce| {
            *nonce = SERVER_NONCE;
            observed.set(budget.deadline);
            Ok(())
        },
        || observed.get().max(Instant::now()),
    );
    assert_eq!(observed.get(), budget.deadline);
    assert_eq!(result, Err(Failure::Deadline));
    assert_no_reply(&client);
    Ok(())
}

/// A later budget cannot extend the lifetime of an already advertised port.
///
/// # Errors
/// Preserve setup, fixture construction and send failures.
/// # Panics
/// Fail if the different budget allows nonce work or a response.
#[test]
fn protected_udp_refuses_replacement_deadline() -> TestResult {
    let origin: Instant = Instant::now();
    let budget: Budget = Budget::new(origin).map_err(|_| "fixture-budget")?;
    let later: Instant = origin.checked_add(Duration::from_secs(1)).ok_or("later")?;
    let replacement: Budget = Budget::new(later).map_err(|_| "replacement-budget")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
    let client: UdpSocket = client()?;
    send(&client, &request()?, endpoint)?;

    let attempted_fill: Cell<bool> = Cell::new(false);
    let result: Result<(), Failure> = server.exchange(&replacement, &C2S, &S2C, |_| {
        attempted_fill.set(true);
        Err(Failure::Entropy)
    });
    assert_eq!(result, Err(Failure::Deadline));
    assert!(!attempted_fill.get());
    assert_no_reply(&client);
    Ok(())
}

/// A second client port uses the first reply's cookie and receives a bound DENY.
///
/// # Errors
/// Preserve socket, scoped worker, packet and response-opening failures.
/// # Panics
/// Fail if the endpoint, correlation, envelope, response count or nonce use differs.
#[test]
fn protected_udp_successor_uses_issued_cookie_from_another_client_port() -> TestResult {
    let now: Instant = Instant::now();
    let mut budget: Budget = Budget::new(now).map_err(|_| "fixture-budget")?;
    budget.deadline = now
        .checked_add(Duration::from_secs(5))
        .ok_or("fixture-deadline")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
    let first_client: UdpSocket = client()?;
    let successor_client: UdpSocket = client()?;
    assert_ne!(
        first_client.local_addr().map_err(|_| "first-address")?,
        successor_client
            .local_addr()
            .map_err(|_| "successor-address")?
    );
    for client_socket in [&first_client, &successor_client] {
        client_socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .map_err(|_| "client-timeout")?;
    }
    let fresh_origin: [u8; 8] = 0x1122_3344_eedd_ccbb_u64.to_be_bytes();
    let fresh_uid: [u8; 32] = [0x23; 32];
    let deny_nonce: [u8; 16] = [0x77; 16];
    std::thread::scope(|scope| -> TestResult {
        let peer: std::thread::ScopedJoinHandle<'_, TestResult> = scope.spawn(move || {
            let mut nonces: std::array::IntoIter<[u8; 16], 2> =
                [SERVER_NONCE, deny_nonce].into_iter();
            let result: Result<(), Failure> =
                server.exchange_successor_deny(&budget, &C2S, &S2C, |nonce: &mut [u8; 16]| {
                    *nonce = nonces.next().ok_or(Failure::Entropy)?;
                    Ok(())
                });
            result.map_err(|_| "peer-exchange")?;
            if nonces.next().is_some() {
                return Err("unspent-fixture-nonce");
            }
            Ok(())
        });
        send(&first_client, &request()?, endpoint)?;
        let mut buffer: [u8; 141] = [0; 141];
        let (length, sender): (usize, SocketAddr) = first_client
            .recv_from(&mut buffer)
            .map_err(|_| "first-receive")?;
        assert_eq!((length, sender), (140, SocketAddr::V4(endpoint)));
        let first_reply: &[u8; 140] = buffer[..length].try_into().map_err(|_| "reply-length")?;
        let cookie: [u8; 12] = check_reply(first_reply)?;
        assert_ne!(cookie, COOKIE);
        let successor: [u8; 252] = request_with(fresh_origin, &fresh_uid, &cookie, &[0x69; 16])?;
        send(&successor_client, &successor, endpoint)?;
        let (length, sender): (usize, SocketAddr) = successor_client
            .recv_from(&mut buffer)
            .map_err(|_| "deny-receive")?;
        assert_eq!((length, sender), (124, SocketAddr::V4(endpoint)));
        let reply: &[u8] = &buffer[..length];
        assert_eq!(&reply[..2], &[0x24, 0]);
        assert_eq!(&reply[12..16], b"DENY");
        assert_eq!(&reply[24..32], &fresh_origin);
        assert_eq!(&reply[48..52], &[1, 4, 0, 36]);
        assert_eq!(&reply[52..84], &fresh_uid);
        assert_eq!(&reply[84..92], &[4, 4, 0, 40, 0, 16, 0, 16]);
        assert_eq!(&reply[92..108], &deny_nonce);
        let tag: &[u8; 16] = reply[108..124].try_into().map_err(|_| "deny-tag")?;
        Aes128Siv::new((&S2C).into())
            .decrypt_inout_detached(
                [&reply[..84], &reply[92..108]],
                (&mut [][..]).into(),
                tag.into(),
            )
            .map_err(|_| "deny-authentication")?;
        peer.join().map_err(|_| "peer-panic")??;
        Ok(())
    })?;

    for client_socket in [&first_client, &successor_client] {
        client_socket
            .set_read_timeout(Some(Duration::from_millis(100)))
            .map_err(|_| "client-timeout")?;
        assert_no_reply(client_socket);
    }
    let recovered: UdpSocket = UdpSocket::bind(endpoint).map_err(|_| "socket-still-held")?;
    drop(recovered);
    Ok(())
}

/// One protected request earns one authenticated cookie-free DENY before client exit.
///
/// # Errors
/// Preserve local socket setup, exchange or response-opening failures.
/// # Panics
/// Fail on changed correlation, response count, observation or key retirement.
#[test]
fn protected_udp_initial_deny_replies_once_and_observes_client_exit() -> TestResult {
    let budget: Budget = Budget::new(Instant::now()).map_err(|_| "fixture-budget")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
    let client: UdpSocket = client()?;
    let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
    let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
    let mut marker_reads: u8 = 0;
    send(&client, &request()?, endpoint)?;
    server
        .exchange_initial_observe_exit(
            &budget,
            &mut c2s,
            &mut s2c,
            |nonce: &mut [u8; 16]| {
                *nonce = SERVER_NONCE;
                Ok(())
            },
            || {
                marker_reads += 1;
                if marker_reads == 1 {
                    Ok(None)
                } else {
                    ClientExit::admit(b"client-exited=1\n").map(Some)
                }
            },
            InitialReply::Deny,
        )
        .map_err(|_| "initial-deny-exchange")?;
    assert_eq!(marker_reads, 2);
    assert_eq!(*c2s, [0; 32]);
    assert_eq!(*s2c, [0; 32]);

    let reply: [u8; 124] = receive_reply(&client, endpoint)?;
    assert_eq!(&reply[..2], &[0x24, 0]);
    assert_eq!(&reply[12..16], b"DENY");
    assert_eq!(&reply[24..32], &TRANSMIT);
    assert_eq!(&reply[48..52], &[1, 4, 0, 36]);
    assert_eq!(&reply[52..84], &UID);
    assert_eq!(&reply[84..92], &[4, 4, 0, 40, 0, 16, 0, 16]);
    assert_eq!(&reply[92..108], &SERVER_NONCE);
    let tag: &[u8; 16] = reply[108..124].try_into().map_err(|_| "deny-tag")?;
    Aes128Siv::new((&S2C).into())
        .decrypt_inout_detached(
            [&reply[..84], &reply[92..108]],
            (&mut [][..]).into(),
            tag.into(),
        )
        .map_err(|_| "deny-authentication")?;
    assert_no_reply(&client);
    let recovered: UdpSocket = UdpSocket::bind(endpoint).map_err(|_| "socket-still-held")?;
    drop(recovered);
    Ok(())
}

/// Start from the parsed mode. Reconcile both pre-KE ports and open the
/// only reply before acknowledging exit on the originally published socket.
/// # Errors
/// Preserve admission, socket, marker and authentication failures.
/// # Panics
/// Require one ordinary reply and continued observation until the marker.
#[test]
fn protected_udp_initial_ordinary_waits_on_published_socket() -> TestResult {
    let mut args: Vec<std::ffi::OsString> = arguments();
    args.push("--protected-initial-ordinary-observe-exit".into());
    let config: Config = Config::parse(args.into_iter()).map_err(|_| "single-arguments")?;
    let Mode::ProtectedInitialObserveExit(reply) = config.mode else {
        return Err("single-mode");
    };
    let budget: Budget = Budget::new(Instant::now()).map_err(|_| "fixture-budget")?;
    let mut record: String = String::new();
    let (listener, udp): (std::net::TcpListener, Option<ProtectedUdp>) =
        publish_endpoints(config.mode, &budget, |line: &str| -> Result<(), Failure> {
            record.push_str(line);
            Ok(())
        })
        .map_err(|_| "single-endpoints")?;
    let tcp: SocketAddr = listener.local_addr().map_err(|_| "single-listener")?;
    assert_eq!(tcp.ip(), Ipv4Addr::LOCALHOST);
    let server: ProtectedUdp = udp.ok_or("single-udp")?;
    let endpoint: SocketAddrV4 = negotiated_peer(&server)?;
    assert_eq!(
        record,
        format!("port={} udp_port={}\n", tcp.port(), endpoint.port())
    );
    let client: UdpSocket = client()?;
    send(&client, &request()?, endpoint)?;
    let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
    let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
    let mut reads: u8 = 0;
    server
        .exchange_initial_observe_exit(
            &budget,
            &mut c2s,
            &mut s2c,
            |nonce: &mut [u8; 16]| -> Result<(), Failure> {
                *nonce = SERVER_NONCE;
                Ok(())
            },
            || -> Result<Option<ClientExit>, Failure> {
                reads += 1;
                if reads == 1 {
                    let response: [u8; 140] =
                        receive_reply(&client, endpoint).map_err(|_| Failure::Offer)?;
                    check_reply(&response).map_err(|_| Failure::Offer)?;
                    return Ok(None);
                }
                ClientExit::admit(b"client-exited=1\n").map(Some)
            },
            reply,
        )
        .map_err(|_| "single-exchange")?;
    assert_eq!(reads, 2);
    assert_eq!((*c2s, *s2c), ([0; 32], [0; 32]));
    assert_no_reply(&client);
    drop(UdpSocket::bind(endpoint).map_err(|_| "socket-still-held")?);
    Ok(())
}

/// Neither a failed exchange nor extra traffic on either side of the
/// exit read may produce a success witness or a second reply.
/// # Errors
/// Preserve setup, request and reply checks for each independent socket.
/// # Panics
/// Check the original refusal, marker read count and key retirement.
#[test]
fn protected_udp_initial_ordinary_requires_clean_retirement() -> TestResult {
    for (queued, during, expected) in [
        (false, false, Failure::Entropy),
        (true, false, Failure::UnexpectedDatagram),
        (false, true, Failure::UnexpectedDatagram),
        (false, false, Failure::ExitAcknowledgement),
    ] {
        let budget: Budget = Budget::new(Instant::now()).map_err(|_| "fixture-budget")?;
        let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
        let endpoint: SocketAddrV4 = negotiated_peer(&server)?;
        let client: UdpSocket = client()?;
        let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
        let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
        send(&client, &request()?, endpoint)?;
        if queued {
            send(&client, &[1], endpoint)?;
        }
        let mut reads: u8 = 0;
        let result: Result<(), Failure> = server.exchange_initial_observe_exit(
            &budget,
            &mut c2s,
            &mut s2c,
            |nonce: &mut [u8; 16]| -> Result<(), Failure> {
                if expected == Failure::Entropy {
                    return Err(Failure::Entropy);
                }
                *nonce = SERVER_NONCE;
                Ok(())
            },
            || -> Result<Option<ClientExit>, Failure> {
                reads += 1;
                if during {
                    send(&client, &[1], endpoint).map_err(|_| Failure::Io(ErrorKind::WriteZero))?;
                    return ClientExit::admit(b"client-exited=1\n").map(Some);
                }
                ClientExit::admit(b"client-exited=0\n").map(Some)
            },
            InitialReply::Ordinary,
        );
        assert_eq!(result, Err(expected));
        assert_eq!(
            reads,
            u8::from(during || expected == Failure::ExitAcknowledgement)
        );
        assert_eq!((*c2s, *s2c), ([0; 32], [0; 32]));
        if expected != Failure::Entropy {
            check_reply(&receive_reply(&client, endpoint)?)?;
        }
        assert_no_reply(&client);
    }
    Ok(())
}

/// Both new sequences use the actual first cookie and listen until acknowledgement.
///
/// # Errors
/// Preserve socket, packet, observer or response-opening failures.
/// # Panics
/// Fail on wrong endpoints, order, reply correlation, cookies or key retention.
#[test]
fn protected_udp_ordinary_successors_observe_exact_expected_replies() -> TestResult {
    for reply_mode in [SuccessorReply::Ordinary, SuccessorReply::NakThenOrdinary] {
        let start: Instant = Instant::now();
        let mut budget: Budget = Budget::new(start).map_err(|_| "fixture-budget")?;
        budget.deadline = start
            .checked_add(Duration::from_secs(5))
            .ok_or("fixture-deadline")?;
        let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
        let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
        let client: UdpSocket = client()?;
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .map_err(|_| "client-timeout")?;
        let (signal, acknowledgement): (mpsc::SyncSender<()>, mpsc::Receiver<()>) =
            mpsc::sync_channel(1);
        let terminal_origin: [u8; 8] = 0x1122_3344_eedd_ccbb_u64.to_be_bytes();
        let terminal_uid: [u8; 32] = [0x23; 32];
        let terminal_nonce: [u8; 16] = [0x77; 16];
        let client_socket: &UdpSocket = &client;
        std::thread::scope(move |scope| -> TestResult {
            let peer: std::thread::ScopedJoinHandle<'_, TestResult> = scope.spawn(move || {
                let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
                let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
                let mut nonces: std::array::IntoIter<[u8; 16], 2> =
                    [SERVER_NONCE, terminal_nonce].into_iter();
                let completed: super::CompletedExchange = server
                    .exchange_successor_observe_exit(
                        &budget,
                        &mut c2s,
                        &mut s2c,
                        |nonce| {
                            *nonce = nonces.next().ok_or(Failure::Entropy)?;
                            Ok(())
                        },
                        || match acknowledgement.try_recv() {
                            Ok(()) => ClientExit::admit(b"client-exited=1\n").map(Some),
                            Err(mpsc::TryRecvError::Empty) => Ok(None),
                            Err(mpsc::TryRecvError::Disconnected) => {
                                Err(Failure::ExitAcknowledgement)
                            }
                        },
                        reply_mode,
                    )
                    .map_err(|_| "peer-exchange")?;
                assert!(matches!(completed, super::CompletedExchange::Untimed));
                assert_eq!(*c2s, [0; 32]);
                assert_eq!(*s2c, [0; 32]);
                assert_eq!(nonces.next(), None);
                Ok(())
            });
            send(client_socket, &request()?, endpoint)?;
            let first: [u8; 140] = receive_reply(client_socket, endpoint)?;
            let cookie: [u8; 12] = check_reply(&first)?;
            let second: [u8; 252] =
                request_with(terminal_origin, &terminal_uid, &cookie, &[0x69; 16])?;
            send(client_socket, &second, endpoint)?;
            if reply_mode == SuccessorReply::NakThenOrdinary {
                let nak: [u8; 84] = receive_reply(client_socket, endpoint)?;
                assert_eq!(&nak[..2], &[0x24, 0]);
                assert_eq!(&nak[12..16], b"NTSN");
                assert_eq!(&nak[24..32], &terminal_origin);
                assert_eq!(&nak[48..52], &[1, 4, 0, 36]);
                assert_eq!(&nak[52..], &terminal_uid);
            }
            let terminal: [u8; 140] = receive_reply(client_socket, endpoint)?;
            assert_eq!(
                open_ordinary(&terminal, terminal_origin, &terminal_uid, &terminal_nonce)?,
                [
                    0x12, 0x24, 0x36, 0x48, 0x5a, 0x6c, 0x7e, 0x90, 0xa2, 0xb4, 0xc6, 0xd8
                ]
            );
            signal.send(()).map_err(|_| "client-acknowledgement")?;
            peer.join().map_err(|_| "peer-panic")??;
            Ok(())
        })?;
        client
            .set_read_timeout(Some(Duration::from_millis(100)))
            .map_err(|_| "client-timeout")?;
        assert_no_reply(&client);
    }
    Ok(())
}

/// Obtain both successor cookies from the wire and move to a new port each time.
///
/// # Errors
/// Preserve socket, packet, observer and scoped worker failures.
/// # Panics
/// Fail on wrong sender, cookie, correlation, nonce, completion or retained keys.
#[test]
fn protected_udp_series_follows_three_senders_until_acknowledged() -> TestResult {
    let start: Instant = Instant::now();
    let mut budget: Budget = Budget::new(start).map_err(|_| "fixture-budget")?;
    budget.deadline = start
        .checked_add(Duration::from_secs(5))
        .ok_or("deadline")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
    let clients: [UdpSocket; 3] = [client()?, client()?, client()?];
    for socket in &clients {
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .map_err(|_| "timeout")?;
    }
    let [first, second, third]: &[UdpSocket; 3] = &clients;
    let (signal, acknowledgement): (mpsc::SyncSender<()>, mpsc::Receiver<()>) =
        mpsc::sync_channel(1);
    std::thread::scope(move |scope| -> TestResult {
        let peer: std::thread::ScopedJoinHandle<'_, TestResult> = scope.spawn(move || {
            let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
            let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
            let mut nonces: std::array::IntoIter<[u8; 16], 3> =
                [SERVER_NONCE, [0x77; 16], [0x78; 16]].into_iter();
            let completed: super::CompletedExchange = server
                .exchange_successor_observe_exit(
                    &budget,
                    &mut c2s,
                    &mut s2c,
                    |nonce: &mut [u8; 16]| -> Result<(), Failure> {
                        *nonce = nonces.next().ok_or(Failure::Entropy)?;
                        Ok(())
                    },
                    || -> Result<Option<ClientExit>, Failure> {
                        match acknowledgement.try_recv() {
                            Ok(()) => ClientExit::admit(b"client-exited=1\n").map(Some),
                            Err(mpsc::TryRecvError::Empty) => Ok(None),
                            Err(mpsc::TryRecvError::Disconnected) => {
                                Err(Failure::ExitAcknowledgement)
                            }
                        }
                    },
                    SuccessorReply::Series,
                )
                .map_err(|_| "peer-exchange")?;
            assert!(matches!(completed, super::CompletedExchange::Untimed));
            assert_eq!(nonces.next(), None);
            assert_eq!(*c2s, [0; 32]);
            assert_eq!(*s2c, [0; 32]);
            Ok(())
        });
        send(first, &request()?, endpoint)?;
        let mut cookie: [u8; 12] = check_reply(&receive_reply(first, endpoint)?)?;
        for (socket, token, uid, nonce, expected) in [
            (
                second,
                0x21,
                0x31,
                0x77,
                [
                    0x12, 0x24, 0x36, 0x48, 0x5a, 0x6c, 0x7e, 0x90, 0xa2, 0xb4, 0xc6, 0xd8,
                ],
            ),
            (
                third,
                0x22,
                0x32,
                0x78,
                [
                    0x35, 0x46, 0x57, 0x68, 0x79, 0x8a, 0x9b, 0xac, 0xbd, 0xce, 0xdf, 0xe0,
                ],
            ),
        ] {
            let packet: [u8; 252] = request_with([token; 8], &[uid; 32], &cookie, &[uid; 16])?;
            send(socket, &packet, endpoint)?;
            let reply: [u8; 140] = receive_reply(socket, endpoint)?;
            cookie = open_ordinary(&reply, [token; 8], &[uid; 32], &[nonce; 16])?;
            assert_eq!(cookie, expected);
        }
        signal.send(()).map_err(|_| "client-acknowledgement")?;
        peer.join().map_err(|_| "peer-panic")??;
        Ok(())
    })?;
    for socket in &clients {
        socket
            .set_read_timeout(Some(Duration::from_millis(100)))
            .map_err(|_| "timeout")?;
        assert_no_reply(socket);
    }
    Ok(())
}

/// Separate public directional values for the second controlled association.
const NEXT_C2S: [u8; 32] = [0x72; 32];
/// The second peer-to-client key differs from all three other directions.
const NEXT_S2C: [u8; 32] = [0x38; 32];

/// Consume exactly three replies. Start at the public KE cookie and carry
/// each authenticated replacement into the next actual request.
///
/// # Errors
/// Refuse client setup, encoding, send, response, or independent opening faults.
///
/// # Panics
/// Fail if a cookie did not change or a reply belongs to another exchange.
fn client_series(
    clients: &[UdpSocket; 3],
    endpoint: SocketAddrV4,
    request_key: &[u8; 32],
    reply_key: &[u8; 32],
    ordinals: [u8; 3],
) -> TestResult {
    let mut cookie: [u8; 12] = COOKIE;
    for (socket, ordinal) in clients.iter().zip(ordinals) {
        let token: [u8; 8] = [ordinal; 8];
        let uid: [u8; 32] = [ordinal + 10; 32];
        let nonce: [u8; 16] = [ordinal + 20; 16];
        let packet: [u8; 252] = request_in_session(request_key, token, &uid, &cookie, &nonce)?;
        send(socket, &packet, endpoint)?;
        let reply: [u8; 140] = receive_reply(socket, endpoint)?;
        let next: [u8; 12] = open_in_session(reply_key, &reply, token, &uid, &[ordinal; 16])?;
        assert!(cookie != next && next != COOKIE);
        cookie = next;
    }
    Ok(())
}

/// Keep one endpoint, one lifetime and both previous byte charges through
/// the actual three-reply boundary. Only the final client signals exit.
///
/// # Errors
/// Preserve fixture setup, IO, exchange and rendezvous failures.
///
/// # Panics
/// Fail if either key pair remains in use, or the renewal count, original
/// budget, nonce sequence or final acknowledgement differs.
#[test]
fn protected_udp_series_pair_changes_session_after_three_checked_replies() -> TestResult {
    let mut budget: Budget = Budget::new(Instant::now()).map_err(|_| "budget")?;
    let deadline: Instant = Instant::now()
        .checked_add(Duration::from_secs(6))
        .ok_or("limit")?;
    budget.deadline = deadline;
    budget.charge(Flow::Read, 111).map_err(|_| "read")?;
    budget.charge(Flow::Write, 203).map_err(|_| "write")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "bind")?;
    let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
    let clients: [UdpSocket; 3] = [client()?, client()?, client()?];
    for socket in &clients {
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .map_err(|_| "timeout")?;
    }
    let (ready, next): (mpsc::SyncSender<()>, mpsc::Receiver<()>) = mpsc::sync_channel(1);
    let (done, acknowledgement): (mpsc::SyncSender<()>, mpsc::Receiver<()>) = mpsc::sync_channel(1);
    std::thread::scope(|scope| -> TestResult {
        let peer: std::thread::ScopedJoinHandle<'_, TestResult> = scope.spawn(move || {
            let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
            let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
            let issued: Cell<u8> = Cell::new(0);
            let mut early_checks: u8 = 0;
            let result: super::CompletedExchange = server
                .exchange_series_pair_observe_exit(
                    &mut budget,
                    &mut c2s,
                    &mut s2c,
                    |nonce: &mut [u8; 16]| -> Result<(), Failure> {
                        issued.set(issued.get() + 1);
                        *nonce = [issued.get(); 16];
                        Ok(())
                    },
                    |bound: &ProtectedUdp,
                     shared: &mut Budget,
                     request: &mut Zeroizing<[u8; 32]>,
                     response: &mut Zeroizing<[u8; 32]>|
                     -> Result<(), Failed> {
                        assert_eq!(issued.get(), 3);
                        assert!(**request == [0; 32] && **response == [0; 32]);
                        assert_eq!(
                            (shared.deadline, shared.read, shared.written),
                            (deadline, 111, 203)
                        );
                        assert_eq!(bound.port().get(), endpoint.port());
                        shared.charge(Flow::Read, 5)?;
                        shared.charge(Flow::Write, 7)?;
                        **request = NEXT_C2S;
                        **response = NEXT_S2C;
                        bound.prepare_second_series(shared)?;
                        ready.send(()).map_err(|_| Failure::ExitAcknowledgement)?;
                        Ok(())
                    },
                    || -> Result<Option<ClientExit>, Failure> {
                        if issued.get() == 3 {
                            early_checks += 1;
                        } else {
                            assert_eq!(issued.get(), 6);
                        }
                        match acknowledgement.try_recv() {
                            Ok(()) => ClientExit::admit(b"client-exited=1\n").map(Some),
                            Err(mpsc::TryRecvError::Empty) => Ok(None),
                            Err(mpsc::TryRecvError::Disconnected) => {
                                Err(Failure::ExitAcknowledgement)
                            }
                        }
                    },
                )
                .map_err(|_| "series-pair")?;
            assert!(matches!(result, super::CompletedExchange::Untimed));
            assert_eq!((issued.get(), early_checks), (6, 1));
            assert_eq!(
                (budget.deadline, budget.read, budget.written),
                (deadline, 116, 210)
            );
            assert!(*c2s == [0; 32] && *s2c == [0; 32]);
            Ok(())
        });
        client_series(&clients, endpoint, &C2S, &S2C, [1, 2, 3])?;
        next.recv_timeout(Duration::from_secs(2))
            .map_err(|_| "no-renewal")?;
        client_series(&clients, endpoint, &NEXT_C2S, &NEXT_S2C, [4, 5, 6])?;
        done.send(()).map_err(|_| "client-exit")?;
        peer.join().map_err(|_| "peer-panic")?
    })?;
    for socket in &clients {
        socket
            .set_read_timeout(Some(Duration::from_millis(100)))
            .map_err(|_| "timeout")?;
        assert_no_reply(socket);
    }
    Ok(())
}

/// Distinct points where the original socket must retire without a final ACK.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RenewalFault {
    /// The first series ends in an incomplete request.
    Short,
    /// Extra input was already queued before entering renewal.
    Queued,
    /// The client had already exited before renewal.
    Exited,
    /// Replacement key acquisition fails after supplying one direction.
    Partial,
    /// A packet arrived before the new KE response.
    Premature,
    /// The old session's otherwise valid first request arrives in the new session.
    PriorSession,
}

/// A failed series never advances to another association or waits for exit.
/// The supplied public cookie alone cannot identify either association.
///
/// # Errors
/// Preserve setup, encoding, send or reply extent failures.
///
/// # Panics
/// Fail on an incorrect transition, unretired key, lost error or extra reply.
#[test]
fn protected_udp_series_pair_refuses_on_either_side_of_renewal() -> TestResult {
    use RenewalFault::{Exited, Partial, Premature, PriorSession, Queued, Short};

    let [first, second, third]: [[u8; 252]; 3] = series_packets(&[0x32; 32])?;
    for (fault, reason, replies, early, renewed) in [
        (Short, Failure::Datagram(PacketFailure::Length), 2, 0, false),
        (Queued, Failure::UnexpectedDatagram, 3, 0, false),
        (Exited, Failure::ExitAcknowledgement, 3, 1, false),
        (Partial, Failure::Offer, 3, 1, true),
        (Premature, Failure::UnexpectedDatagram, 3, 1, true),
        (
            PriorSession,
            Failure::Datagram(PacketFailure::Authentication),
            3,
            1,
            true,
        ),
    ] {
        let mut budget: Budget = Budget::new(Instant::now()).map_err(|_| "budget")?;
        budget.deadline = Instant::now()
            .checked_add(Duration::from_secs(3))
            .ok_or("limit")?;
        let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "bind")?;
        let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
        let socket: UdpSocket = client()?;
        send(&socket, &first, endpoint)?;
        send(&socket, &second, endpoint)?;
        send(
            &socket,
            if fault == Short {
                &third[..251]
            } else {
                &third
            },
            endpoint,
        )?;
        if fault == Queued {
            send(&socket, &[], endpoint)?;
        }
        let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
        let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
        let mut observed: u8 = 0;
        let mut entered: bool = false;
        let mut nonce_count: u8 = 0;
        let result: Option<Failed> = server
            .exchange_series_pair_observe_exit(
                &mut budget,
                &mut c2s,
                &mut s2c,
                |nonce: &mut [u8; 16]| -> Result<(), Failure> {
                    nonce_count += 1;
                    *nonce = [nonce_count; 16];
                    Ok(())
                },
                |bound: &ProtectedUdp,
                 shared: &mut Budget,
                 request: &mut Zeroizing<[u8; 32]>,
                 response: &mut Zeroizing<[u8; 32]>|
                 -> Result<(), Failed> {
                    entered = true;
                    assert!(**request == [0; 32] && **response == [0; 32]);
                    **request = NEXT_C2S;
                    if fault == Partial {
                        return Err(Failed {
                            primary: Failure::Offer,
                            cleanup: Some(Failure::Budget),
                        });
                    }
                    **response = NEXT_S2C;
                    if fault == Premature {
                        send(&socket, &[], endpoint)
                            .map_err(|_| Failure::Io(ErrorKind::WriteZero))?;
                    }
                    bound.prepare_second_series(shared)?;
                    send(&socket, &first, endpoint)
                        .map_err(|_| Failure::Io(ErrorKind::WriteZero))?;
                    Ok(())
                },
                || -> Result<Option<ClientExit>, Failure> {
                    observed += 1;
                    Ok((fault == Exited).then_some(ClientExit))
                },
            )
            .err();
        let cleanup: Option<Failure> = (fault == Partial).then_some(Failure::Budget);
        assert_eq!(
            result,
            Some(Failed {
                primary: reason,
                cleanup
            }),
            "{fault:?}"
        );
        assert_eq!((observed, entered), (early, renewed), "{fault:?}");
        assert!(*c2s == [0; 32] && *s2c == [0; 32]);
        for _ in 0..replies {
            let _: [u8; 140] = receive_reply(&socket, endpoint)?;
        }
        assert_no_reply(&socket);
    }
    Ok(())
}

/// Prepare three known encodings independently of socket order, varying the last UID.
///
/// # Errors
/// Preserve each encoding failure.
fn series_packets(last_uid: &[u8; 32]) -> TestResult<[[u8; 252]; 3]> {
    let first: [u8; 12] = [
        0x83, 0x73, 0x63, 0x53, 0x43, 0x33, 0x23, 0x13, 0x91, 0x92, 0x93, 0x94,
    ];
    let second: [u8; 12] = [
        0x12, 0x24, 0x36, 0x48, 0x5a, 0x6c, 0x7e, 0x90, 0xa2, 0xb4, 0xc6, 0xd8,
    ];
    Ok([
        request()?,
        request_with([0x21; 8], &[0x31; 32], &first, &[0x41; 16])?,
        request_with([0x22; 8], last_uid, &second, &[0x42; 16])?,
    ])
}

/// Reordering stops at one reply. A short or replayed final request stops at two.
/// A fourth datagram during acknowledgement prevents success after three replies.
///
/// # Errors
/// Preserve socket, packet and submission failures.
/// # Panics
/// Fail on wrong refusal stage, residual key material or extra replies.
#[test]
fn protected_udp_series_refuses_replay_and_post_exit_datagram() -> TestResult {
    let [first, second, third]: [[u8; 252]; 3] = series_packets(&[0x32; 32])?;
    let [_, _, replay]: [[u8; 252]; 3] = series_packets(&UID)?;
    let initial: &[u8] = &first;
    for (packets, expected, replies, reads) in [
        (
            [initial, &third, &second],
            Failure::Datagram(PacketFailure::Shape),
            1,
            0,
        ),
        (
            [initial, &second, &third[..251]],
            Failure::Datagram(PacketFailure::Length),
            2,
            0,
        ),
        (
            [initial, &second, &replay],
            Failure::Datagram(PacketFailure::Replay),
            2,
            0,
        ),
        (
            [initial, &second, &third],
            Failure::UnexpectedDatagram,
            3,
            1,
        ),
    ] {
        let budget: Budget = Budget::new(Instant::now()).map_err(|_| "fixture-budget")?;
        let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
        let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
        let socket: UdpSocket = client()?;
        for packet in packets {
            send(&socket, packet, endpoint)?;
        }
        let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
        let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
        let mut nonces: std::array::IntoIter<[u8; 16], 3> =
            [SERVER_NONCE, [0x77; 16], [0x78; 16]].into_iter();
        let mut observed: u8 = 0;
        let result: Option<Failure> = server
            .exchange_successor_observe_exit(
                &budget,
                &mut c2s,
                &mut s2c,
                |nonce: &mut [u8; 16]| -> Result<(), Failure> {
                    *nonce = nonces.next().ok_or(Failure::Entropy)?;
                    Ok(())
                },
                || -> Result<Option<ClientExit>, Failure> {
                    observed += 1;
                    send(&socket, &[], endpoint).map_err(|_| Failure::Io(ErrorKind::WriteZero))?;
                    ClientExit::admit(b"client-exited=1\n").map(Some)
                },
                SuccessorReply::Series,
            )
            .err();
        assert_eq!(result, Some(expected));
        assert_eq!(observed, reads);
        assert_eq!(*c2s, [0; 32]);
        assert_eq!(*s2c, [0; 32]);
        for _ in 0..replies {
            let _: [u8; 140] = receive_reply(&socket, endpoint)?;
        }
        assert_no_reply(&socket);
    }
    Ok(())
}

/// Spend the final nanosecond during the third nonce acquisition.
///
/// # Errors
/// Preserve setup and packet failures.
/// # Panics
/// Require the third request to reach the clock boundary and only send before it.
#[test]
fn protected_udp_series_keeps_the_original_deadline_on_the_third_leg() -> TestResult {
    for (advance, refusal, replies) in [(1, None, 3), (0, Some(Failure::Deadline), 2)] {
        let start: Instant = Instant::now();
        let budget: Budget = Budget::new(start).map_err(|_| "fixture-budget")?;
        let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
        let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
        let socket: UdpSocket = client()?;
        for packet in series_packets(&[0x32; 32])? {
            send(&socket, &packet, endpoint)?;
        }
        let clock: Cell<Instant> = Cell::new(start);
        let last: Instant = budget
            .deadline
            .checked_sub(Duration::from_nanos(advance))
            .ok_or("fixture-deadline")?;
        let mut nonces: std::array::IntoIter<[u8; 16], 3> =
            [SERVER_NONCE, [0x77; 16], [0x78; 16]].into_iter();
        let result: Option<Failure> = server
            .reply_to_successor(
                &budget,
                &C2S,
                &S2C,
                |nonce: &mut [u8; 16]| -> Result<(), Failure> {
                    *nonce = nonces.next().ok_or(Failure::Entropy)?;
                    if nonces.len() == 0 {
                        clock.set(last);
                    }
                    Ok(())
                },
                SuccessorReply::Series,
                &|| clock.get().max(Instant::now()),
            )
            .err();
        assert_eq!(clock.get(), last);
        assert_eq!(result, refusal);
        for _ in 0..replies {
            let _: [u8; 140] = receive_reply(&socket, endpoint)?;
        }
        assert_no_reply(&socket);
    }
    Ok(())
}

/// Read and independently attribute one complete loopback reply of the expected extent.
///
/// # Errors
/// Refuse a different response length, endpoint or receive failure.
fn receive_reply<const N: usize>(
    client: &UdpSocket,
    endpoint: SocketAddrV4,
) -> TestResult<[u8; N]> {
    let mut buffer: [u8; 141] = [0; 141];
    let (length, sender): (usize, SocketAddr) = client
        .recv_from(&mut buffer)
        .map_err(|_| "client-receive")?;
    if length != N || sender != SocketAddr::V4(endpoint) {
        return Err("reply-shape");
    }
    buffer[..length].try_into().map_err(|_| "reply-length")
}

/// The real two-leg peer detects a packet queued while the marker is read.
///
/// # Errors
/// Preserve socket setup, packet preparation or receipt failures.
/// # Panics
/// Fail if the old socket is released early or any extra datagram goes unnoticed
/// or receives a third reply.
#[test]
fn protected_udp_observation_checks_queue_again_after_client_exit() -> TestResult {
    let request: [u8; 252] = request()?;
    let replacement: [u8; 12] = [
        0x83, 0x73, 0x63, 0x53, 0x43, 0x33, 0x23, 0x13, 0x91, 0x92, 0x93, 0x94,
    ];
    let origin: [u8; 8] = 0x1122_3344_eedd_ccbb_u64.to_be_bytes();
    let successor: [u8; 252] = request_with(origin, &[0x23; 32], &replacement, &[0x69; 16])?;
    let oversized: [u8; 4096] = [0xa5; 4096];
    let plain: [u8; 48] = [0x23; 48];
    for extra in [
        None,
        Some(&[][..]),
        Some(oversized.as_slice()),
        Some(plain.as_slice()),
        Some(successor.as_slice()),
    ] {
        let budget: Budget = Budget::new(Instant::now()).map_err(|_| "fixture-budget")?;
        let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
        let endpoint: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, server.port().get());
        let client: UdpSocket = client()?;
        send(&client, &request, endpoint)?;
        send(&client, &successor, endpoint)?;
        let did_read: Cell<bool> = Cell::new(false);
        let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new(C2S);
        let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new(S2C);
        let mut nonces: std::array::IntoIter<[u8; 16], 2> = [SERVER_NONCE, [0x77; 16]].into_iter();
        let result: Result<(), Failure> = server
            .exchange_successor_observe_exit(
                &budget,
                &mut c2s,
                &mut s2c,
                |nonce| {
                    *nonce = nonces.next().ok_or(Failure::Entropy)?;
                    Ok(())
                },
                || {
                    did_read.set(true);
                    if let Some(bytes) = extra {
                        send(&client, bytes, endpoint)
                            .map_err(|_| Failure::Io(ErrorKind::WriteZero))?;
                    }
                    ClientExit::admit(b"client-exited=1\n").map(Some)
                },
                SuccessorReply::Deny,
            )
            .map(|_: super::CompletedExchange| ());
        assert!(did_read.get());
        assert_eq!(*c2s, [0_u8; 32]);
        assert_eq!(*s2c, [0_u8; 32]);
        assert_eq!(nonces.next(), None);
        assert_eq!(
            result,
            extra.map_or(Ok(()), |_| Err(Failure::UnexpectedDatagram))
        );
        let mut buffer: [u8; 141] = [0; 141];
        for expected_length in [140, 124] {
            let (length, sender): (usize, SocketAddr) = client
                .recv_from(&mut buffer)
                .map_err(|_| "client-receive")?;
            assert_eq!(
                (length, sender),
                (expected_length, SocketAddr::V4(endpoint))
            );
        }
        assert_no_reply(&client);
    }
    Ok(())
}

/// An acknowledgement at the exact original cutoff cannot complete observation.
///
/// # Errors
/// Preserve setup failures.
/// # Panics
/// Fail if deadline equality is admitted.
#[test]
fn protected_udp_observation_refuses_acknowledgement_at_original_deadline() -> TestResult {
    let origin: Instant = Instant::now();
    let budget: Budget = Budget::new(origin).map_err(|_| "fixture-budget")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "server-bind")?;
    server
        .socket
        .set_nonblocking(true)
        .map_err(|_| "server-nonblocking")?;
    let observed: Cell<Instant> = Cell::new(origin);
    let result: Result<(), Failure> = server.observe_client_exit(
        &budget,
        || {
            observed.set(budget.deadline);
            ClientExit::admit(b"client-exited=1\n").map(Some)
        },
        || observed.get(),
    );
    assert_eq!(result, Err(Failure::Deadline));
    Ok(())
}

/// An absent marker leaves the actual peer socket waiting for the client's exit.
///
/// # Errors
/// Preserve local socket setup or observation failure.
/// # Panics
/// Fail if the observer ends on absence or reads the marker again after admission.
#[test]
fn protected_udp_observation_waits_for_client_exit() -> TestResult {
    let start: Instant = Instant::now();
    let budget: Budget = Budget::new(start).map_err(|_| "budget")?;
    let server: ProtectedUdp = ProtectedUdp::bind(&budget).map_err(|_| "bind")?;
    server
        .socket
        .set_nonblocking(true)
        .map_err(|_| "nonblocking")?;
    let mut polls: u8 = 0;
    server
        .observe_client_exit(
            &budget,
            || {
                polls += 1;
                if polls == 1 {
                    Ok(None)
                } else {
                    ClientExit::admit(b"client-exited=1\n").map(Some)
                }
            },
            || start,
        )
        .map_err(|_| "observation")?;
    assert_eq!(polls, 2);
    Ok(())
}
