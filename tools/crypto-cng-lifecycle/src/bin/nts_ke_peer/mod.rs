//! Private admission and finite budgets for the single healthy laboratory peer.
//!
//! Public protocol literals are independent of the client encoder. Private-key
//! paths, plaintext, certificates and exporter bytes never enter diagnostics.

use std::ffi::{OsStr, OsString};
use std::net::{Ipv4Addr, TcpListener};
use std::num::NonZeroU16;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

#[cfg(windows)]
mod transport;

mod protected_packet;
mod protected_udp;

use protected_udp::{ProtectedUdp, SuccessorReply};

/// Entire peer lifetime, measured from the original invocation before setup.
const LIFETIME: Duration = Duration::from_secs(60);
/// Maximum wait between original-deadline observations during network work.
const POLL: Duration = Duration::from_millis(200);
/// Independent cumulative encrypted-input and encrypted-output byte limits.
const IO_LIMIT: usize = 65_536;
/// Exact controller acknowledgement published after reaping the client.
const CLIENT_EXIT_MARKER: &[u8; 16] = b"client-exited=1\n";
/// Exact public NPN0 / AEAD15 / EOM offer, including critical record bits.
const OFFER: [u8; 16] = [0x80, 1, 0, 2, 0, 0, 0x80, 4, 0, 2, 0, 15, 0x80, 0, 0, 0];
/// Exact response with one public twelve-byte cookie and no endpoint alternative.
const RESPONSE: [u8; 32] = [
    0x80, 1, 0, 2, 0, 0, 0x80, 4, 0, 2, 0, 15, 0, 5, 0, 12, 0xaa, 0xbb, 0xcc, 0xdd, 0x10, 0x20,
    0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x80, 0, 0, 0,
];

/// Encode the already-bound port before the single terminal NTS-KE record.
///
/// The one-cookie offer and saved peer address stay the same. The caller
/// supplies the actual local socket port. This function performs no I/O.
fn protected_response(port: NonZeroU16) -> [u8; 38] {
    let [high, low]: [u8; 2] = port.get().to_be_bytes();
    let (parameters, end): (&[u8], &[u8]) = RESPONSE.split_at(28);
    let mut response: [u8; 38] = [0; 38];
    let (prefix, suffix): (&mut [u8], &mut [u8]) = response.split_at_mut(28);
    let (port_record, terminal): (&mut [u8], &mut [u8]) = suffix.split_at_mut(6);
    prefix.copy_from_slice(parameters);
    port_record.copy_from_slice(&[0, 7, 0, 2, high, low]);
    terminal.copy_from_slice(end);
    response
}

/// Closed failures contain no rejected path, TLS message or secret material.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Failure {
    /// The exact argument shape or bounded absolute path was not admitted.
    Arguments,
    /// The original finite deadline was reached, including equality.
    Deadline,
    /// A cumulative byte allowance or checked counter was exhausted.
    Budget,
    /// Received public application bytes differ from the one exact offer.
    Offer,
    /// A native operation refused; retain only its typed I/O category.
    Io(std::io::ErrorKind),
    /// The selected packet could not be admitted or sealed.
    Datagram(protected_packet::PacketFailure),
    /// The receive-only phase consumed an extra datagram, regardless of content.
    UnexpectedDatagram,
    /// The controller acknowledgement already existed or failed admission.
    ExitAcknowledgement,
    /// The provider could not fill the reply nonce.
    Entropy,
    /// The native Windows clock adapter refused one socket-boundary observation.
    #[cfg(windows)]
    TimingRead(windows_platform_native::ClockReadError),
    /// The selected timing path lacks one unique capture at each position.
    IncompleteTiming,
    /// DER/key admission or fallible bounded allocation refused.
    #[cfg(windows)]
    Input,
    /// Provider, TLS profile, signing or exporter operation refused.
    #[cfg(windows)]
    Tls,
    /// EOF without the peer's TLS close-notify cannot complete this fixture.
    #[cfg(windows)]
    Closure,
    /// Preserve readiness failure and any distinct owned-temp cleanup refusal.
    #[cfg(windows)]
    Ready {
        /// Original write/publication cause, or the sole cleanup cause.
        primary: std::io::ErrorKind,
        /// Secondary temp removal cause; never replaces the original failure.
        cleanup: Option<std::io::ErrorKind>,
    },
}

/// Preserve a primary operation refusal and a distinct later transport refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Failed {
    /// Original protocol/operation cause; cleanup cannot replace this value.
    primary: Failure,
    /// Independently observed secondary fault, containing only closed facts.
    cleanup: Option<Failure>,
}

impl From<Failure> for Failed {
    /// A single refusal has no independently observed cleanup cause.
    fn from(primary: Failure) -> Self {
        Self {
            primary,
            cleanup: None,
        }
    }
}

/// Preserve a TLS invalid-data error before a later best-effort alert fault.
/// Otherwise a sticky fault refuses even nominal success; no fault keeps result.
///
/// # Errors
/// Preserve the original protocol or sticky transport refusal and any cleanup cause.
fn resolve<T>(fault: Option<Failure>, result: Result<T, Failure>) -> Result<T, Failed> {
    match result {
        Err(primary @ Failure::Io(std::io::ErrorKind::InvalidData)) => Err(Failed {
            primary,
            cleanup: fault.filter(|secondary| *secondary != primary),
        }),
        other => match fault {
            Some(primary) => Err(primary.into()),
            None => other.map_err(Failed::from),
        },
    }
}

/// One authenticated initial reply followed only by receipt of the exit marker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InitialReply {
    /// A normal time response with a cookie the client must not spend.
    Ordinary,
    /// A refusal with no replacement cookie.
    Deny,
}

/// Select one closed laboratory sequence before any file or socket effect.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    /// Complete KE and TLS close without a UDP socket.
    Ke,
    /// Use the same TLS session for a single protected loopback exchange.
    Protected,
    /// Send exactly one initial response, then observe client exit.
    ProtectedInitialObserveExit(InitialReply),
    /// Return a cookie on the first exchange and an authenticated DENY on its successor.
    ProtectedSuccessorDeny,
    /// Complete the selected successor reply sequence and observe client exit.
    ProtectedSuccessorObserveExit(SuccessorReply),
    /// Serve two full KE sessions with three replies each on the same endpoints.
    ProtectedSeriesPairObserveExit,
}

/// The controller's acknowledged process retirement in the private fixture directory.
struct ClientExit;

impl ClientExit {
    /// Admit the exact fixed record without interpreting partial or extra input.
    ///
    /// # Errors
    /// Refuse bytes other than the complete process-retirement marker.
    fn admit(bytes: &[u8]) -> Result<Self, Failure> {
        if bytes == CLIENT_EXIT_MARKER {
            Ok(Self)
        } else {
            Err(Failure::ExitAcknowledgement)
        }
    }
}

/// Derive the one controller acknowledgement beside the admitted readiness file.
///
/// # Errors
/// Refuse a derived path outside the accepted spelling or aliasing readiness.
fn client_exit_path(ready: &Path) -> Result<PathBuf, Failure> {
    if ready.file_name() != Some(OsStr::new("peer.ready")) {
        return Err(Failure::Arguments);
    }
    checked_path(ready.with_file_name("peer.client-exited").into_os_string())
}

/// Admitted mode and local path representations.
struct Config {
    /// Public leaf DER, copied into the owned guest's private work directory.
    certificate: PathBuf,
    /// Private PKCS8 DER, opened without write/delete sharing or reparse following.
    key: PathBuf,
    /// New private-NTFS readiness record; never an existing record or mapped share.
    ready: PathBuf,
    /// Derived exit marker, available only for modes that observe client exit.
    exit_acknowledgement: Option<PathBuf>,
    /// Explicitly selected operation.
    mode: Mode,
}

impl Config {
    /// Admit three distinct bounded paths and an optional exact final mode flag.
    ///
    /// # Errors
    /// Refuse the argument count, malformed paths, or duplicate paths.
    fn parse(mut arguments: impl Iterator<Item = OsString>) -> Result<Self, Failure> {
        let (Some(_program), Some(certificate), Some(key), Some(ready)) = (
            arguments.next(),
            arguments.next(),
            arguments.next(),
            arguments.next(),
        ) else {
            return Err(Failure::Arguments);
        };
        let mode: Mode = match arguments.next() {
            None => Mode::Ke,
            Some(flag) if flag == "--protected-datagram" && arguments.next().is_none() => {
                Mode::Protected
            }
            Some(flag)
                if flag == "--protected-initial-deny-observe-exit"
                    && arguments.next().is_none() =>
            {
                Mode::ProtectedInitialObserveExit(InitialReply::Deny)
            }
            Some(flag)
                if flag == "--protected-initial-ordinary-observe-exit"
                    && arguments.next().is_none() =>
            {
                Mode::ProtectedInitialObserveExit(InitialReply::Ordinary)
            }
            Some(flag) if flag == "--protected-successor-deny" && arguments.next().is_none() => {
                Mode::ProtectedSuccessorDeny
            }
            Some(flag)
                if flag == "--protected-successor-deny-observe-exit"
                    && arguments.next().is_none() =>
            {
                Mode::ProtectedSuccessorObserveExit(SuccessorReply::Deny)
            }
            Some(flag)
                if flag == "--protected-successor-ordinary-observe-exit"
                    && arguments.next().is_none() =>
            {
                Mode::ProtectedSuccessorObserveExit(SuccessorReply::Ordinary)
            }
            Some(flag)
                if flag == "--protected-series-ordinary-observe-exit"
                    && arguments.next().is_none() =>
            {
                Mode::ProtectedSuccessorObserveExit(SuccessorReply::Series)
            }
            Some(flag)
                if flag == "--protected-series-pair-observe-exit" && arguments.next().is_none() =>
            {
                Mode::ProtectedSeriesPairObserveExit
            }
            Some(flag)
                if flag == "--protected-successor-nak-ordinary-observe-exit"
                    && arguments.next().is_none() =>
            {
                Mode::ProtectedSuccessorObserveExit(SuccessorReply::NakThenOrdinary)
            }
            Some(flag)
                if flag == "--protected-successor-ordinary-timing-observe-exit"
                    && arguments.next().is_none() =>
            {
                Mode::ProtectedSuccessorObserveExit(SuccessorReply::OrdinaryTiming)
            }
            Some(_) => return Err(Failure::Arguments),
        };
        let certificate = checked_path(certificate)?;
        let key = checked_path(key)?;
        let ready = checked_path(ready)?;
        if certificate == key || certificate == ready || key == ready {
            return Err(Failure::Arguments);
        }
        let exit_acknowledgement: Option<PathBuf> = match mode {
            Mode::ProtectedInitialObserveExit(_)
            | Mode::ProtectedSeriesPairObserveExit
            | Mode::ProtectedSuccessorObserveExit(_) => Some(client_exit_path(&ready)?),
            Mode::Ke | Mode::Protected | Mode::ProtectedSuccessorDeny => None,
        };
        Ok(Self {
            certificate,
            key,
            ready,
            exit_acknowledgement,
            mode,
        })
    }
}

/// Bound one path before conversion; reject relative/parent/root-only spellings.
///
/// # Errors
/// Refuse empty, oversized, non-ASCII, NUL-containing or unsupported paths.
fn checked_path(value: OsString) -> Result<PathBuf, Failure> {
    if value.is_empty()
        || value.len() > 1024
        || !value
            .to_str()
            .is_some_and(|text| text.is_ascii() && !text.as_bytes().contains(&0))
    {
        return Err(Failure::Arguments);
    }
    let path = PathBuf::from(value);
    if !path.is_absolute()
        || path.file_name().is_none()
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(Failure::Arguments);
    }
    Ok(path)
}

/// Only the fixed public offer authorizes sending the fixed public reply.
///
/// # Errors
/// Refuse any difference from the exact admitted offer.
fn admit_offer(bytes: &[u8]) -> Result<(), Failure> {
    if bytes == OFFER {
        Ok(())
    } else {
        Err(Failure::Offer)
    }
}

/// Bind once under the original invocation deadline. Publish the selected
/// fields before accepting TLS, then hand the same sockets to the session.
/// # Errors
/// Drop both listeners on a deadline, bind or publication failure.
fn publish_endpoints(
    mode: Mode,
    budget: &Budget,
    publish: impl FnOnce(&str) -> Result<(), Failure>,
) -> Result<(TcpListener, Option<ProtectedUdp>), Failure> {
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
    let (udp, advertised): (Option<ProtectedUdp>, Option<NonZeroU16>) = match mode {
        Mode::Ke => (None, None),
        Mode::Protected => (Some(ProtectedUdp::bind(budget)?), None),
        Mode::ProtectedInitialObserveExit(_)
        | Mode::ProtectedSuccessorDeny
        | Mode::ProtectedSeriesPairObserveExit
        | Mode::ProtectedSuccessorObserveExit(_) => {
            let socket: ProtectedUdp = ProtectedUdp::bind(budget)?;
            let bound: NonZeroU16 = socket.port();
            (Some(socket), Some(bound))
        }
    };
    budget.poll(Instant::now())?;
    publish(&ready_line(port, advertised)?)?;
    Ok((listener, udp))
}

/// Serialize bounded nonzero readiness ports using closed ASCII field names.
///
/// # Errors
/// Refuse port zero.
fn ready_line(port: u16, udp_port: Option<NonZeroU16>) -> Result<String, Failure> {
    if port == 0 {
        return Err(Failure::Arguments);
    }
    Ok(match udp_port {
        Some(udp) => format!("port={port} udp_port={udp}\n"),
        None => format!("port={port}\n"),
    })
}

/// Select one independent encrypted-I/O counter; no shared aggregate substitution.
#[derive(Clone, Copy)]
enum Flow {
    /// Bytes actually read from the accepted socket.
    Read,
    /// Bytes actually written to the accepted socket.
    Write,
}

/// Original deadline and checked counts; no TLS progress can renew either limit.
struct Budget {
    /// Immutable original-origin deadline; equality refuses.
    deadline: Instant,
    /// Total actual encrypted bytes read, never more than the fixed cap.
    read: usize,
    /// Separate actual encrypted output count under the same cap.
    written: usize,
}

impl Budget {
    /// Construct one finite lifetime without effects or a refreshed origin.
    ///
    /// # Errors
    /// Refuse an unrepresentable deadline.
    fn new(origin: Instant) -> Result<Self, Failure> {
        Ok(Self {
            deadline: origin.checked_add(LIFETIME).ok_or(Failure::Deadline)?,
            read: 0,
            written: 0,
        })
    }

    /// Return a positive poll timeout, refusing equality and late observation.
    ///
    /// # Errors
    /// Refuse an observation at or after the original deadline.
    fn poll(&self, now: Instant) -> Result<Duration, Failure> {
        let left = self
            .deadline
            .checked_duration_since(now)
            .filter(|duration| !duration.is_zero())
            .ok_or(Failure::Deadline)?;
        Ok(left.min(POLL))
    }

    /// Limit the next syscall's actual buffer before any socket operation.
    ///
    /// # Errors
    /// Refuse an exhausted or inconsistent byte counter.
    fn allowance(&self, flow: Flow) -> Result<usize, Failure> {
        let count = match flow {
            Flow::Read => self.read,
            Flow::Write => self.written,
        };
        IO_LIMIT
            .checked_sub(count)
            .filter(|remaining| *remaining != 0)
            .ok_or(Failure::Budget)
    }

    /// Account actual bytes atomically; failure preserves the prior counter.
    ///
    /// # Errors
    /// Refuse a count above the cap or an unrepresentable sum.
    fn charge(&mut self, flow: Flow, amount: usize) -> Result<(), Failure> {
        let count = match flow {
            Flow::Read => &mut self.read,
            Flow::Write => &mut self.written,
        };
        *count = count
            .checked_add(amount)
            .filter(|next| *next <= IO_LIMIT)
            .ok_or(Failure::Budget)?;
        Ok(())
    }
}

/// Admit CLI before touching CNG/files; report only closed bounded outcomes.
#[cfg(windows)]
pub(super) fn entry(arguments: impl Iterator<Item = OsString>) -> std::process::ExitCode {
    use std::process::ExitCode;
    let config = match Config::parse(arguments) {
        Ok(config) => config,
        Err(failure) => return report(failure.into(), ExitCode::from(2)),
    };
    let mode: Mode = config.mode;
    match transport::serve(config) {
        Ok(completion) => {
            let output: std::io::StdoutLock<'_> = std::io::stdout().lock();
            if write_completion(mode, completion, output).is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(failure) => report(failure, ExitCode::FAILURE),
    }
}

/// Deliver the success record and any complete set of observations to stdout.
///
/// # Errors
/// Preserve a write or flush refusal. The controller must also confirm EOF
/// and successful exit before admitting any rows.
#[cfg(windows)]
fn write_completion(
    mode: Mode,
    completion: protected_udp::CompletedExchange,
    mut output: impl std::io::Write,
) -> std::io::Result<()> {
    use protected_udp::CompletedExchange;
    use std::io::Write;

    match completion {
        CompletedExchange::Untimed => writeln!(output, "{}", completion_line(mode))?,
        CompletedExchange::Timed(timing) => {
            // One fixed summary and four rows of bounded-width ports and clock coordinates.
            let mut retained: Vec<u8> = Vec::with_capacity(1152);
            writeln!(retained, "{}", completion_line(mode))?;
            timing.write_rows(&mut retained)?;
            output.write_all(&retained)?;
        }
    }
    output.flush()
}

/// Project only the fixed observation for a successfully completed mode.
fn completion_line(mode: Mode) -> &'static str {
    match mode {
        Mode::Ke => {
            "scope=laboratory-ke-peer completed=1 offer_bytes=16 response_bytes=32 exporters=2 peer_close=1"
        }
        Mode::Protected => {
            "scope=laboratory-ke-peer-protected completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=1 udp_sent=1"
        }
        Mode::ProtectedInitialObserveExit(InitialReply::Ordinary) => {
            "scope=laboratory-ke-peer-protected-initial-ordinary-observe-exit completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=1 udp_sent=1 client_exited=1 extra_udp_received=0"
        }
        Mode::ProtectedInitialObserveExit(InitialReply::Deny) => {
            "scope=laboratory-ke-peer-protected-initial-deny-observe-exit completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=1 udp_sent=1 client_exited=1 extra_udp_received=0"
        }
        Mode::ProtectedSuccessorDeny => {
            "scope=laboratory-ke-peer-protected-successor-deny completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=2 udp_sent=2"
        }
        Mode::ProtectedSuccessorObserveExit(SuccessorReply::Deny) => {
            "scope=laboratory-ke-peer-protected-successor-deny-observe-exit completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=2 udp_sent=2 client_exited=1 extra_udp_received=0"
        }
        Mode::ProtectedSuccessorObserveExit(SuccessorReply::Ordinary) => {
            "scope=laboratory-ke-peer-protected-successor-ordinary-observe-exit completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=2 udp_sent=2 client_exited=1 extra_udp_received=0"
        }
        Mode::ProtectedSeriesPairObserveExit => {
            "scope=laboratory-ke-peer-protected-series-pair-observe-exit completed=1 sessions=2 offer_bytes=32 response_bytes=76 exporters=4 peer_close=2 udp_received=6 udp_sent=6 client_exited=1 extra_udp_received=0"
        }
        Mode::ProtectedSuccessorObserveExit(SuccessorReply::Series) => {
            "scope=laboratory-ke-peer-protected-series-ordinary-observe-exit completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=3 udp_sent=3 client_exited=1 extra_udp_received=0"
        }
        Mode::ProtectedSuccessorObserveExit(SuccessorReply::OrdinaryTiming) => {
            "scope=laboratory-ke-peer-protected-successor-ordinary-timing-observe-exit completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=2 udp_sent=2 client_exited=1 extra_udp_received=0"
        }
        Mode::ProtectedSuccessorObserveExit(SuccessorReply::NakThenOrdinary) => {
            "scope=laboratory-ke-peer-protected-successor-nak-ordinary-observe-exit completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=2 udp_sent=3 client_exited=1 extra_udp_received=0"
        }
    }
}

/// A failed diagnostic never converts its original operation exit to success.
#[cfg(windows)]
fn report(failure: Failed, code: std::process::ExitCode) -> std::process::ExitCode {
    use std::io::Write;
    let (stage, cause, readiness_cleanup) = labels(failure.primary);
    let (cleanup_stage, cleanup_cause, _) =
        failure.cleanup.map_or(("none", "none", "none"), labels);
    let _diagnostic_result = writeln!(
        std::io::stderr().lock(),
        "stage={stage} cause={cause} cleanup_stage={cleanup_stage} cleanup_cause={cleanup_cause} readiness_cleanup_cause={readiness_cleanup}"
    );
    code
}

/// Project only closed primary and owned-readiness-cleanup labels.
#[cfg(windows)]
fn labels(failure: Failure) -> (&'static str, &'static str, &'static str) {
    use windows_platform_native::ClockReadError;

    match failure {
        Failure::Arguments => ("admission", "arguments", "none"),
        Failure::Deadline => ("currentness", "deadline", "none"),
        Failure::Budget => ("resources", "byte-budget", "none"),
        Failure::Offer => ("request", "offer", "none"),
        Failure::Input => ("input", "file", "none"),
        Failure::Tls => ("tls", "refused", "none"),
        Failure::Closure => ("closure", "missing-notify", "none"),
        Failure::Datagram(cause) => ("protected-datagram", packet_label(cause), "none"),
        Failure::UnexpectedDatagram => ("protected-datagram", "unexpected-datagram", "none"),
        Failure::ExitAcknowledgement => ("client-exit", "acknowledgement", "none"),
        Failure::Entropy => ("protected-datagram", "entropy", "none"),
        Failure::TimingRead(cause) => (
            "timing",
            match cause {
                ClockReadError::Frequency(_) => "frequency-read",
                ClockReadError::InvalidFrequency => "invalid-frequency",
                ClockReadError::Before(_) => "before-read",
                ClockReadError::After(_) => "after-read",
                ClockReadError::Reversed => "reversed",
            },
            "none",
        ),
        Failure::IncompleteTiming => ("timing", "incomplete", "none"),
        Failure::Io(kind) => ("io", io_label(kind), "none"),
        Failure::Ready { primary, cleanup } => (
            "readiness",
            io_label(primary),
            cleanup.map_or("none", io_label),
        ),
    }
}

/// Map packet refusals to fixed diagnostic labels.
#[cfg(windows)]
fn packet_label(cause: protected_packet::PacketFailure) -> &'static str {
    use protected_packet::PacketFailure;

    match cause {
        PacketFailure::Length => "length",
        PacketFailure::Header => "header",
        PacketFailure::Shape => "shape",
        PacketFailure::Authentication => "authentication",
        PacketFailure::Replay => "replay",
        PacketFailure::Seal => "seal",
    }
}

/// Map typed native categories before formatting, retaining no arbitrary text.
#[cfg(windows)]
fn io_label(kind: std::io::ErrorKind) -> &'static str {
    match kind {
        std::io::ErrorKind::TimedOut => "timeout",
        std::io::ErrorKind::UnexpectedEof => "unexpected-eof",
        std::io::ErrorKind::AlreadyExists => "already-exists",
        std::io::ErrorKind::PermissionDenied => "permission",
        std::io::ErrorKind::ConnectionReset => "reset",
        std::io::ErrorKind::BrokenPipe => "broken-pipe",
        std::io::ErrorKind::InvalidData => "invalid-data",
        _ => "io",
    }
}

#[cfg(test)]
mod tests;
