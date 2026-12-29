//! Sole Windows adapter for the fixed healthy peer; no trust-store operations.
//!
//! Inputs and readiness must be in an owned private guest directory. Safe
//! Windows file handles deny write/delete sharing and reject reparse files.
//! Parent-directory custody is supplied by the admitted single-owner guest job.

use std::fs::{self, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::num::NonZeroU16;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, Prefix};
use std::sync::Arc;
use std::time::Instant;

use rustls::crypto::SecureRandom;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{HandshakeKind, ProtocolVersion, ServerConfig, ServerConnection, StreamOwned};
use rustls_cng_crypto::ShutdownHandle;
use zeroize::Zeroizing;

use super::{
    Budget, CLIENT_EXIT_MARKER, ClientExit, Config, Failed, Failure, Flow, Mode, OFFER, RESPONSE,
    admit_offer, protected_response,
    protected_udp::{CompletedExchange, ProtectedUdp},
    ready_line, resolve,
};

/// Maximum admitted public certificate or private PKCS8 extent.
const DER_LIMIT: u64 = 16 * 1024;
/// Windows flag opens a reparse point itself instead of following its target.
const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// Reject every reparse tag, not only symbolic links.
const REPARSE_ATTRIBUTE: u32 = 0x400;
/// Permit readers only; concurrent write/delete handles cannot coexist.
const SHARE_READ: u32 = 1;

/// Compare held-file observations without treating metadata as a content digest.
fn stamp(info: &Metadata) -> (u32, u64, u64, u64) {
    (
        info.file_attributes(),
        info.creation_time(),
        info.last_write_time(),
        info.file_size(),
    )
}

/// Require a local drive path with existing non-reparse directory ancestors.
///
/// # Errors
/// Refuse unsupported drive syntax or a missing or reparse ancestor.
fn check_parent(path: &Path) -> Result<(), Failure> {
    if !matches!(
        path.components().next(),
        Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
    ) {
        return Err(Failure::Input);
    }
    let parent = path.parent().ok_or(Failure::Input)?;
    for ancestor in parent.ancestors() {
        let info = fs::symlink_metadata(ancestor).map_err(|_| Failure::Input)?;
        if !info.is_dir() || info.file_attributes() & REPARSE_ATTRIBUTE != 0 {
            return Err(Failure::Input);
        }
    }
    Ok(())
}

/// Read one nonempty admitted extent into a wiping buffer under a held handle.
/// File sharing prevents ordinary concurrent writes/deletes; no directory-race or
/// elimination-of-all-provider-copy guarantee follows from these observations.
///
/// # Errors
/// Refuse unreadable, changed, unsupported or oversized input.
fn read_der(path: &Path) -> Result<Zeroizing<Vec<u8>>, Failure> {
    check_parent(path)?;
    let before = fs::symlink_metadata(path).map_err(|_| Failure::Input)?;
    if !before.is_file()
        || before.file_attributes() & REPARSE_ATTRIBUTE != 0
        || !(1..=DER_LIMIT).contains(&before.len())
    {
        return Err(Failure::Input);
    }
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|_| Failure::Input)?;
    let held = file.metadata().map_err(|_| Failure::Input)?;
    if !held.is_file()
        || held.file_attributes() & REPARSE_ATTRIBUTE != 0
        || stamp(&held) != stamp(&before)
    {
        return Err(Failure::Input);
    }
    let length = usize::try_from(held.len()).map_err(|_| Failure::Input)?;
    let mut bytes = Zeroizing::new(Vec::new());
    bytes
        .try_reserve_exact(length)
        .map_err(|_| Failure::Input)?;
    bytes.resize(length, 0);
    file.read_exact(bytes.as_mut())
        .map_err(|_| Failure::Input)?;
    let mut extra = Zeroizing::new([0_u8; 1]);
    if file.read(extra.as_mut()).map_err(|_| Failure::Input)? != 0
        || stamp(&file.metadata().map_err(|_| Failure::Input)?) != stamp(&held)
        || stamp(&fs::symlink_metadata(path).map_err(|_| Failure::Input)?) != stamp(&held)
    {
        return Err(Failure::Input);
    }
    Ok(bytes)
}

/// Establish absence of the derived acknowledgement before publishing readiness.
///
/// # Errors
/// Refuse preexisting entries or failure to confirm absence in the private directory.
fn require_absent_exit_acknowledgement(path: &Path) -> Result<(), Failure> {
    check_parent(path)?;
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(Failure::ExitAcknowledgement),
    }
}

/// Read at most one exact-size acknowledgement and one EOF sentinel.
///
/// The admitted controller owns the private parent and publishes an immutable
/// file after reaping the client. A held local regular file denies concurrent
/// writes and deletes. Absence alone means the observer should keep waiting.
///
/// # Errors
/// Refuse unsafe, malformed, modified or unreadable acknowledgements.
fn read_exit_acknowledgement(path: &Path) -> Result<Option<ClientExit>, Failure> {
    let before: Metadata = match fs::symlink_metadata(path) {
        Ok(info) => info,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Failure::ExitAcknowledgement),
    };
    check_parent(path)?;
    if !before.is_file() || before.file_attributes() & REPARSE_ATTRIBUTE != 0 {
        return Err(Failure::ExitAcknowledgement);
    }
    let mut file: fs::File = OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|_| Failure::ExitAcknowledgement)?;
    let held: Metadata = file.metadata().map_err(|_| Failure::ExitAcknowledgement)?;
    if !held.is_file() || stamp(&held) != stamp(&before) {
        return Err(Failure::ExitAcknowledgement);
    }
    let mut bytes: [u8; CLIENT_EXIT_MARKER.len()] = [0; CLIENT_EXIT_MARKER.len()];
    file.read_exact(&mut bytes)
        .map_err(|_| Failure::ExitAcknowledgement)?;
    let mut extra: [u8; 1] = [0; 1];
    if file
        .read(&mut extra)
        .map_err(|_| Failure::ExitAcknowledgement)?
        != 0
        || stamp(&file.metadata().map_err(|_| Failure::ExitAcknowledgement)?) != stamp(&held)
        || stamp(&fs::symlink_metadata(path).map_err(|_| Failure::ExitAcknowledgement)?)
            != stamp(&held)
    {
        return Err(Failure::ExitAcknowledgement);
    }
    ClientExit::admit(&bytes).map(Some)
}

/// Publish only a complete new readiness record; never overwrite a destination.
/// Hard-link publication requires private NTFS, rather than a mapped output share.
///
/// # Errors
/// Refuse unsafe paths, invalid ports, or failed publication or cleanup.
fn publish_ready(
    path: &Path,
    port: u16,
    successor_port: Option<NonZeroU16>,
) -> Result<(), Failure> {
    check_parent(path)?;
    let contents: String = ready_line(port, successor_port)?;
    let mut name = path.file_name().ok_or(Failure::Input)?.to_os_string();
    name.push(".pending");
    let temporary = path.with_file_name(name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(&temporary)
        .map_err(|error| Failure::Ready {
            primary: error.kind(),
            cleanup: None,
        })?;
    let written = file
        .write_all(contents.as_bytes())
        .and_then(|()| file.flush())
        .and_then(|()| file.sync_all());
    drop(file);
    let published = written.and_then(|()| fs::hard_link(&temporary, path));
    let cleanup = fs::remove_file(&temporary);
    match (published, cleanup) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(primary), secondary) => Err(Failure::Ready {
            primary: primary.kind(),
            cleanup: secondary.err().map(|error| error.kind()),
        }),
        (Ok(()), Err(primary)) => Err(Failure::Ready {
            primary: primary.kind(),
            cleanup: None,
        }),
    }
}

/// Accepted socket plus the original deadline and separate actual-byte counters.
struct BudgetIo<'a> {
    /// Single numeric accepted socket; destruction closes only this connection.
    socket: TcpStream,
    /// Same original budget before and after every native operation.
    budget: &'a mut Budget,
    /// First refusal remains sticky even if a library later suppresses an error.
    fault: Option<Failure>,
}

impl BudgetIo<'_> {
    /// Refuse old faults or expiration before an operation, returning a poll cap.
    ///
    /// # Errors
    /// Return the sticky fault or refuse a reached deadline.
    fn guard(&mut self) -> io::Result<std::time::Duration> {
        if self.fault.is_some() {
            return Err(io::ErrorKind::Other.into());
        }
        self.budget.poll(Instant::now()).map_err(|failure| {
            self.fault = Some(failure);
            io::ErrorKind::TimedOut.into()
        })
    }

    /// Convert a budget refusal into a sticky nonretryable I/O failure.
    ///
    /// # Errors
    /// Latch and report a cumulative byte-budget refusal.
    fn account(&mut self, flow: Flow, amount: usize) -> io::Result<()> {
        self.budget.charge(flow, amount).map_err(|failure| {
            self.fault = Some(failure);
            io::ErrorKind::Other.into()
        })
    }

    /// Preserve the original typed fault, including a suppressed nominal success.
    ///
    /// # Errors
    /// Propagate the selected I/O failure and any distinct cleanup fault.
    fn settle<T>(&self, result: io::Result<T>) -> Result<T, Failed> {
        resolve(
            self.fault,
            result.map_err(|error| Failure::Io(error.kind())),
        )
    }

    /// Latch the first socket refusal without retaining its native message.
    ///
    /// # Errors
    /// Return the supplied I/O failure and latch its closed kind when first.
    fn refuse<T>(&mut self, error: io::Error) -> io::Result<T> {
        if self.fault.is_none() {
            self.fault = Some(Failure::Io(error.kind()));
        }
        Err(error)
    }

    /// Obtain a positive capped buffer size before a native socket operation.
    ///
    /// # Errors
    /// Latch and report an exhausted byte allowance.
    fn amount(&mut self, flow: Flow, length: usize) -> io::Result<usize> {
        self.budget
            .allowance(flow)
            .map(|left| left.min(length))
            .map_err(|failure| {
                self.fault = Some(failure);
                io::ErrorKind::Other.into()
            })
    }
}

impl Read for BudgetIo<'_> {
    /// Retry only finite timeout/interruption polls under the original deadline.
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        loop {
            let timeout = self.guard()?;
            if output.is_empty() {
                return Ok(0);
            }
            let count = self.amount(Flow::Read, output.len())?;
            if let Err(error) = self.socket.set_read_timeout(Some(timeout)) {
                return self.refuse(error);
            }
            match self.socket.read(&mut output[..count]) {
                Ok(actual) => {
                    self.account(Flow::Read, actual)?;
                    self.guard()?;
                    return Ok(actual);
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => return self.refuse(error),
            }
        }
    }
}

impl Write for BudgetIo<'_> {
    /// Charge each actual write before returning; progress cannot renew time.
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        loop {
            let timeout = self.guard()?;
            if input.is_empty() {
                return Ok(0);
            }
            let count = self.amount(Flow::Write, input.len())?;
            if let Err(error) = self.socket.set_write_timeout(Some(timeout)) {
                return self.refuse(error);
            }
            match self.socket.write(&input[..count]) {
                Ok(actual) => {
                    self.account(Flow::Write, actual)?;
                    self.guard()?;
                    return Ok(actual);
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => return self.refuse(error),
            }
        }
    }

    /// Observe flush refusal and fresh currentness without another byte allowance.
    fn flush(&mut self) -> io::Result<()> {
        self.guard()?;
        if let Err(error) = self.socket.flush() {
            return self.refuse(error);
        }
        self.guard().map(|_| ())
    }
}

/// Create the strict server profile with the already selected CNG provider.
///
/// # Errors
/// Refuse invalid DER, allocation failure or unsupported TLS configuration.
fn server_profile(certificate: &Path, key: &Path) -> Result<Arc<ServerConfig>, Failure> {
    let mut certificate = read_der(certificate)?;
    let key = read_der(key)?;
    let certificate = CertificateDer::from(std::mem::take(&mut *certificate));
    let mut provider_key = Zeroizing::new(Vec::new());
    provider_key
        .try_reserve_exact(key.len())
        .map_err(|_| Failure::Input)?;
    provider_key.extend_from_slice(&key);
    // The public CNG API consumes an owned DER copy with no wiping Drop. Retire
    // the original read buffer explicitly; provider DER/native copies remain
    // unqualified. This fixture uses only a disposable synthetic signing key.
    let mut config =
        ServerConfig::builder_with_provider(Arc::new(rustls_cng_crypto::default_provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|_| Failure::Tls)?
            .with_no_client_auth()
            .with_single_cert(
                vec![certificate],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(std::mem::take(&mut *provider_key))),
            )
            .map_err(|_| Failure::Tls)?;
    drop(key);
    config.alpn_protocols = vec![b"ntske/1".to_vec()];
    config.send_tls13_tickets = 0;
    config.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
    config.max_early_data_size = 0;
    config.max_fragment_size = Some(4096);
    Ok(Arc::new(config))
}

/// Start one fresh connection with no resumption, tickets or early data.
///
/// # Errors
/// Refuse provider setup without accepting a client.
fn connection(profile: Arc<ServerConfig>) -> Result<ServerConnection, Failure> {
    let mut connection: ServerConnection =
        ServerConnection::new(profile).map_err(|_| Failure::Tls)?;
    connection.set_buffer_limit(Some(4096));
    Ok(connection)
}

/// Drain the local TLS close-notify before awaiting the client's actual alert.
///
/// # Errors
/// Preserve I/O, deadline or TLS refusal and reject extra application data.
fn close(stream: &mut StreamOwned<ServerConnection, BudgetIo<'_>>) -> Result<(), Failed> {
    stream.conn.send_close_notify();
    while stream.conn.wants_write() {
        let written = stream.conn.write_tls(&mut stream.sock);
        if stream.sock.settle(written)? == 0 {
            return Err(Failure::Io(io::ErrorKind::WriteZero).into());
        }
    }
    let flushed = stream.sock.flush();
    stream.sock.settle(flushed)?;
    loop {
        let mut extra = [0_u8; 1];
        match stream.conn.reader().read(&mut extra) {
            Ok(0) => return Ok(()),
            Ok(_) => return Err(Failure::Offer.into()),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(_) => return Err(Failure::Closure.into()),
        }
        let read = stream.conn.read_tls(&mut stream.sock);
        if stream.sock.settle(read)? == 0 {
            return Err(Failure::Closure.into());
        }
        let state = stream
            .conn
            .process_new_packets()
            .map_err(|_| Failure::Tls)?;
        if state.plaintext_bytes_to_read() != 0 {
            return Err(Failure::Offer.into());
        }
        if state.peer_has_closed() {
            return Ok(());
        }
    }
}

/// Bind the prescribed endpoints once and publish only the selected port fields.
///
/// # Errors
/// Preserve deadline, socket and readiness failures including temporary cleanup.
fn publish_endpoints(
    ready: &Path,
    mode: Mode,
    budget: &Budget,
) -> Result<(TcpListener, Option<ProtectedUdp>), Failed> {
    budget.poll(Instant::now())?;
    let listener: TcpListener =
        TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|error| Failure::Io(error.kind()))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| Failure::Io(error.kind()))?;
    let port: u16 = listener
        .local_addr()
        .map_err(|error| Failure::Io(error.kind()))?
        .port();
    let udp: Option<ProtectedUdp> = match mode {
        Mode::Ke => None,
        Mode::Protected
        | Mode::ProtectedInitialDenyObserveExit
        | Mode::ProtectedSuccessorDeny
        | Mode::ProtectedSeriesPairObserveExit
        | Mode::ProtectedSuccessorObserveExit(_) => Some(ProtectedUdp::bind(budget)?),
    };
    budget.poll(Instant::now())?;
    let ready_udp_port: Option<NonZeroU16> = if matches!(
        mode,
        Mode::ProtectedInitialDenyObserveExit
            | Mode::ProtectedSuccessorDeny
            | Mode::ProtectedSeriesPairObserveExit
            | Mode::ProtectedSuccessorObserveExit(_)
    ) {
        Some(udp.as_ref().ok_or(Failure::Arguments)?.port())
    } else {
        None
    };
    publish_ready(ready, port, ready_udp_port)?;
    Ok((listener, udp))
}

/// Own one listener and one server profile through the selected sequence.
///
/// # Errors
/// Preserve input, setup, TLS, deadline and selected exchange failures.
fn serve_owned(config: Config, budget: &mut Budget) -> Result<CompletedExchange, Failed> {
    let Config {
        certificate,
        key,
        ready,
        exit_acknowledgement,
        mode,
    } = config;
    if let Some(path) = exit_acknowledgement.as_deref() {
        require_absent_exit_acknowledgement(path)?;
    }
    let profile: Arc<ServerConfig> = server_profile(&certificate, &key)?;
    let initial: ServerConnection = connection(Arc::clone(&profile))?;
    let (listener, udp): (TcpListener, Option<ProtectedUdp>) =
        publish_endpoints(&ready, mode, budget)?;
    let tcp: TcpStream = accept(&listener, budget)?;
    // All single-session modes release the listener at the original boundary.
    let renewal: Option<(TcpListener, Arc<ServerConfig>)> =
        (mode == Mode::ProtectedSeriesPairObserveExit).then_some((listener, profile));
    let mut c2s: Zeroizing<[u8; 32]> = Zeroizing::new([0; 32]);
    let mut s2c: Zeroizing<[u8; 32]> = Zeroizing::new([0; 32]);
    let mut stream: StreamOwned<ServerConnection, BudgetIo<'_>> =
        read_offer(tcp, initial, budget, &mut c2s, &mut s2c)?;
    let Some(socket) = udp else {
        drop((c2s, s2c));
        write_and_close(&mut stream, &RESPONSE)?;
        return Ok(CompletedExchange::Untimed);
    };
    write_and_close(&mut stream, &protected_response(socket.port()))?;
    drop(stream);
    let fill = |nonce: &mut [u8; 16]| -> Result<(), Failure> {
        rustls_cng_crypto::SecureRandom
            .fill(nonce)
            .map_err(|_| Failure::Entropy)
    };
    match (mode, exit_acknowledgement.as_deref()) {
        (Mode::ProtectedSeriesPairObserveExit, Some(path)) => {
            let (listener, profile): (TcpListener, Arc<ServerConfig>) =
                renewal.ok_or(Failure::Arguments)?;
            return socket.exchange_series_pair_observe_exit(
                budget,
                &mut c2s,
                &mut s2c,
                fill,
                move |bound: &ProtectedUdp,
                      shared: &mut Budget,
                      request: &mut Zeroizing<[u8; 32]>,
                      response: &mut Zeroizing<[u8; 32]>|
                      -> Result<(), Failed> {
                    let next: ServerConnection = connection(profile)?;
                    let tcp: TcpStream = accept(&listener, shared)?;
                    drop(listener);
                    let mut stream: StreamOwned<ServerConnection, BudgetIo<'_>> =
                        read_offer(tcp, next, shared, request, response)?;
                    require_absent_exit_acknowledgement(path)?;
                    bound.prepare_second_series(stream.sock.budget)?;
                    write_and_close(&mut stream, &protected_response(bound.port()))
                },
                || -> Result<Option<ClientExit>, Failure> { read_exit_acknowledgement(path) },
            );
        }
        (Mode::ProtectedInitialDenyObserveExit, Some(path)) => {
            socket.exchange_initial_deny_observe_exit(
                budget,
                &mut c2s,
                &mut s2c,
                fill,
                || -> Result<Option<ClientExit>, Failure> { read_exit_acknowledgement(path) },
            )?;
        }
        (Mode::ProtectedSuccessorObserveExit(reply), Some(path)) => {
            return Ok(socket.exchange_successor_observe_exit(
                budget,
                &mut c2s,
                &mut s2c,
                fill,
                || -> Result<Option<ClientExit>, Failure> { read_exit_acknowledgement(path) },
                reply,
            )?);
        }
        (Mode::ProtectedSuccessorDeny, None) => {
            socket.exchange_successor_deny(budget, &c2s, &s2c, fill)?;
        }
        (Mode::Protected, None) => socket.exchange(budget, &c2s, &s2c, fill)?,
        _ => return Err(Failure::Arguments.into()),
    }
    Ok(CompletedExchange::Untimed)
}

/// Receive one numeric loopback connection within the original peer budget.
/// The caller drops the listener on the final accept, before starting TLS.
///
/// # Errors
/// Refuse expiry, an unexpected peer or a socket failure.
fn accept(listener: &TcpListener, budget: &Budget) -> Result<TcpStream, Failure> {
    let (socket, peer): (TcpStream, SocketAddr) = loop {
        let pause = budget.poll(Instant::now())?;
        match listener.accept() {
            Ok(accepted) => break accepted,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                std::thread::sleep(pause);
            }
            Err(error) => return Err(Failure::Io(error.kind())),
        }
    };
    if peer.ip() != IpAddr::V4(Ipv4Addr::LOCALHOST) {
        return Err(Failure::Arguments);
    }
    Ok(socket)
}

/// Perform a fresh full handshake and admit its only offer into wiping slots.
/// The caller retains this stream through the response and TLS close.
///
/// # Errors
/// Preserve transport, profile, offer and exporter refusal. The owner erases
/// both slots even if only one of the exporter operations succeeded.
fn read_offer<'a>(
    socket: TcpStream,
    mut connection: ServerConnection,
    budget: &'a mut Budget,
    c2s: &mut Zeroizing<[u8; 32]>,
    s2c: &mut Zeroizing<[u8; 32]>,
) -> Result<StreamOwned<ServerConnection, BudgetIo<'a>>, Failed> {
    socket
        .set_nonblocking(false)
        .map_err(|error| Failure::Io(error.kind()))?;
    let mut socket: BudgetIo<'_> = BudgetIo {
        socket,
        budget,
        fault: None,
    };
    let handshake: io::Result<(usize, usize)> = connection.complete_io(&mut socket);
    socket.settle(handshake)?;
    if connection.is_handshaking()
        || connection.protocol_version() != Some(ProtocolVersion::TLSv1_3)
        || connection.alpn_protocol() != Some(b"ntske/1".as_slice())
        || !matches!(
            connection.handshake_kind(),
            Some(HandshakeKind::Full | HandshakeKind::FullWithHelloRetryRequest)
        )
    {
        return Err(Failure::Tls.into());
    }
    let mut stream: StreamOwned<ServerConnection, BudgetIo<'_>> =
        StreamOwned::new(connection, socket);
    let mut offer: [u8; OFFER.len()] = [0; OFFER.len()];
    let received: io::Result<()> = stream.read_exact(&mut offer);
    stream.sock.settle(received)?;
    admit_offer(&offer)?;
    stream
        .conn
        .export_keying_material(
            &mut **c2s,
            b"EXPORTER-network-time-security",
            Some(&[0, 0, 0, 15, 0]),
        )
        .map_err(|_| Failure::Tls)?;
    stream
        .conn
        .export_keying_material(
            &mut **s2c,
            b"EXPORTER-network-time-security",
            Some(&[0, 0, 0, 15, 1]),
        )
        .map_err(|_| Failure::Tls)?;
    Ok(stream)
}

/// Write one admitted KE response, flush, and complete the TLS close.
///
/// # Errors
/// Refuse failed transport, missing peer close or expired completion.
fn write_and_close(
    stream: &mut StreamOwned<ServerConnection, BudgetIo<'_>>,
    response: &[u8],
) -> Result<(), Failed> {
    let sent: io::Result<()> = stream.write_all(response).and_then(|()| stream.flush());
    stream.sock.settle(sent)?;
    close(stream)?;
    stream.sock.budget.poll(Instant::now())?;
    Ok(())
}

/// Keep every provider user inside the outer shutdown lifetime, including failure.
///
/// # Errors
/// Preserve setup/operation refusal; nominal success must still be within the
/// original lifetime after shutdown returns. Native close status is not exposed.
pub(super) fn serve(config: Config) -> Result<CompletedExchange, Failed> {
    let mut budget: Budget = Budget::new(Instant::now())?;
    let shutdown: ShutdownHandle = ShutdownHandle {};
    let result: Result<CompletedExchange, Failed> = serve_owned(config, &mut budget);
    drop(shutdown);
    let completed: CompletedExchange = result?;
    budget.poll(Instant::now())?;
    Ok(completed)
}
