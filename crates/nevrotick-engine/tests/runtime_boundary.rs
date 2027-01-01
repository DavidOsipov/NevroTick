//! Real CLI controls for the bounded transport boundary.
//!
//! CLI controls send literal packets only over
//! owned IPv4/IPv6 loopback and execute Cargo's current worker-built entrypoint.
//! No clock/service changes occur. Port release and finite process observations
//! are narrower than complete native I/O, resource or Windows qualification.

use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Keep two distinct controlled peers alive while testing actual native setup.
///
/// # Errors
/// Return host socket setup errors without substituting a protocol outcome.
fn controlled_peers() -> Result<([UdpSocket; 2], [SocketAddr; 2]), Box<dyn Error>> {
    let first = UdpSocket::bind("127.0.0.1:0")?;
    let second = UdpSocket::bind("127.0.0.1:0")?;
    let endpoints = [first.local_addr()?, second.local_addr()?];
    Ok(([first, second], endpoints))
}

/// Bounded fixture result; OS/setup errors never become protocol success.
type Check<T> = Result<T, Box<dyn Error>>;
/// Maximum captured bytes per stream; file-size polling is sampling, not a quota.
const OUTPUT_LIMIT: u64 = 16_384;
/// Whole-child observation budget, including ordinary startup.
const CASE_WALL: Duration = Duration::from_secs(3);
/// Bound cleanup polling after an exact owned process is killed.
const REAP_WALL: Duration = Duration::from_millis(500);
/// Distinguish exclusive fixture directory names inside this test process.
static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

/// Return the independent failed fact as a test error.
///
/// # Errors
/// Return the supplied fixed fact when the independent condition is false.
fn check(condition: bool, fact: &'static str) -> io::Result<()> {
    if condition {
        Ok(())
    } else {
        Err(io::Error::other(fact))
    }
}

/// Select a writable capture or a verified broken-pipe standard sink.
#[derive(Clone, Copy)]
enum Sinks {
    /// Capture both streams normally.
    Writable,
    /// Exercise the actual bounded diagnostic-output failure path.
    BrokenStdout,
    /// Exercise the final stderr-write failure exit without a mock writer.
    BrokenStderr,
}

/// Close the sole reader and verify the writer's actual failure before spawning.
/// No reader thread or read handle can mask the child's intended sink failure.
///
/// # Errors
/// Preserve pipe creation failure; require a write error of kind `BrokenPipe`.
fn broken_pipe_sink() -> io::Result<Stdio> {
    let (reader, mut writer) = io::pipe()?;
    drop(reader);
    let failure = writer
        .write_all(b"sink prerequisite")
        .err()
        .ok_or_else(|| io::Error::other("closed-reader pipe accepted fixture bytes"))?;
    check(
        failure.kind() == io::ErrorKind::BrokenPipe,
        "fixture sink did not produce BrokenPipe",
    )?;
    Ok(Stdio::from(writer))
}

/// Actual child result captured after it has exited and before fixture removal.
#[derive(Debug)]
struct CliOutput {
    /// Actual native process status, never inferred from transcript text.
    status: ExitStatus,
    /// Bounded actual stdout bytes.
    stdout: Vec<u8>,
    /// Bounded actual stderr bytes.
    stderr: Vec<u8>,
}

/// Single exact child plus its exclusively created output directory.
///
/// File-backed capture avoids detached pipe-reader threads. The fixed CLI has no
/// descendant-process surface. Poll file sizes/deadlines; on failure kill and
/// poll-reap only this `Child` before removing any owned capture. A cleanup error
/// fails the case; the outer configured PID namespace remains final custody.
struct CliChild {
    /// The Cargo-built process; its handle remains owned until actual exit.
    child: Option<Child>,
    /// Newly created fixture directory, never a caller-provided deletion path.
    directory: PathBuf,
    /// Whole-child observation origin.
    started: Instant,
    /// Successful explicit cleanup suppresses redundant fallback work.
    cleaned: bool,
}

impl CliChild {
    /// Spawn Cargo's actual current worker image with separate literal arguments.
    ///
    /// # Errors
    /// Preserve directory, file, process-start or handle setup failures.
    fn spawn(arguments: &[OsString], sinks: Sinks) -> Check<Self> {
        let serial = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let directory = std::env::temp_dir().join(format!(
            "nevrotick-cargo-cli-{}-{serial}",
            std::process::id()
        ));
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = builder;
            builder.mode(0o700);
            builder
        };
        builder.create(&directory)?;
        let mut owned = Self {
            child: None,
            directory,
            started: Instant::now(),
            cleaned: false,
        };
        let output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(owned.directory.join("stdout"))?;
        let error = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(owned.directory.join("stderr"))?;
        let output = if matches!(sinks, Sinks::BrokenStdout) {
            broken_pipe_sink()?
        } else {
            Stdio::from(output)
        };
        let error = if matches!(sinks, Sinks::BrokenStderr) {
            broken_pipe_sink()?
        } else {
            Stdio::from(error)
        };
        owned.child = Some(
            Command::new(env!("CARGO_BIN_EXE_nevrotick-observe"))
                .args(arguments)
                .current_dir(&owned.directory)
                .stdin(Stdio::null())
                .stdout(output)
                .stderr(error)
                .spawn()?,
        );
        Ok(owned)
    }

    /// Poll one exact child and sampled capture budgets without blocking on pipes.
    ///
    /// # Errors
    /// Reject timeout/output overflow or preserve native wait/metadata errors.
    fn poll(&mut self) -> Check<Option<ExitStatus>> {
        check(
            self.started.elapsed() < CASE_WALL,
            "CLI whole-child deadline exceeded",
        )?;
        for name in ["stdout", "stderr"] {
            check(
                fs::metadata(self.directory.join(name))?.len() <= OUTPUT_LIMIT,
                "CLI sampled output cap exceeded",
            )?;
        }
        Ok(self
            .child
            .as_mut()
            .ok_or_else(|| io::Error::other("missing owned CLI"))?
            .try_wait()?)
    }

    /// Observe termination within a finite cleanup wait before releasing captures.
    ///
    /// # Errors
    /// Preserve kill/reap failures instead of claiming successful teardown.
    fn stop(&mut self) -> io::Result<()> {
        let Some(child) = self.child.as_mut() else {
            return Ok(());
        };
        if child.try_wait()?.is_some() {
            return Ok(());
        }
        if let Err(error) = child.kill()
            && child.try_wait()?.is_none()
        {
            return Err(error);
        }
        let began = Instant::now();
        loop {
            if child.try_wait()?.is_some() {
                return Ok(());
            }
            check(
                began.elapsed() < REAP_WALL,
                "owned CLI did not reap within cleanup budget",
            )?;
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Remove only the two owned files and their now-empty directory after reap.
    ///
    /// # Errors
    /// Preserve any ownership/cleanup problem; no recursive or wildcard deletion.
    fn cleanup(&mut self) -> io::Result<()> {
        self.stop()?;
        self.child = None;
        for name in ["stdout", "stderr"] {
            let path = self.directory.join(name);
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
        fs::remove_dir(&self.directory)?;
        self.cleaned = true;
        Ok(())
    }

    /// Read bounded bytes only after actual exit, then explicitly close custody.
    ///
    /// # Errors
    /// Report primary capture failure and any additional cleanup failure together.
    fn finish(mut self) -> Check<CliOutput> {
        let output: Check<CliOutput> = (|| {
            let status = self
                .poll()?
                .ok_or_else(|| io::Error::other("CLI still running at finish"))?;
            let read = |name| -> Check<Vec<u8>> {
                let mut bytes = Vec::new();
                File::open(self.directory.join(name))?
                    .take(OUTPUT_LIMIT + 1)
                    .read_to_end(&mut bytes)?;
                check(
                    u64::try_from(bytes.len())? <= OUTPUT_LIMIT,
                    "captured CLI output exceeds bound",
                )?;
                Ok(bytes)
            };
            Ok(CliOutput {
                status,
                stdout: read("stdout")?,
                stderr: read("stderr")?,
            })
        })();
        let cleanup = self.cleanup();
        match (output, cleanup) {
            (Ok(output), Ok(())) => Ok(output),
            (Err(error), Ok(())) => Err(error),
            (Ok(_), Err(error)) => Err(error.into()),
            (Err(primary), Err(cleanup)) => {
                Err(format!("{primary}; CLI cleanup also failed: {cleanup}").into())
            }
        }
    }
}

impl Drop for CliChild {
    /// Bounded fallback on a failing path; never leave an unbounded reader thread.
    fn drop(&mut self) {
        if !self.cleaned
            && let Err(error) = self.cleanup()
        {
            eprintln!("owned CLI cleanup incomplete: {error}");
        }
    }
}

/// Finite independent entrypoint scenarios; no production value supplies truth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CliCase {
    /// Two independently correlated ordinary headers.
    Healthy,
    /// Explicit experimental clocks retain nominal arithmetic without eligibility.
    Measurement,
    /// Wrong origin, two oversized datagrams and wrong source precede a valid neighbor.
    RejectedThenHealthy,
    /// Literal stratum-zero control information stays unauthenticated/ineligible.
    Control,
    /// No response reaches either outstanding request.
    Timeout,
    /// Stop must remain responsive while slot zero receives invalid traffic.
    Stop,
    /// Current generation invalidation retires both unanswered requests.
    Invalidate,
}

impl CliCase {
    /// Literal selected terminal labels for both slots.
    fn statuses(self) -> [&'static str; 2] {
        match self {
            Self::Healthy | Self::Measurement | Self::RejectedThenHealthy => ["header", "header"],
            Self::Control => ["control", "control"],
            Self::Timeout => ["timeout", "timeout"],
            Self::Stop => ["stopped", "header"],
            Self::Invalidate => ["stale", "stale"],
        }
    }

    /// Build only the independently selected numeric laboratory arguments.
    fn arguments(self, endpoints: [SocketAddr; 2]) -> Vec<OsString> {
        let timeout = match self {
            Self::Timeout => "120",
            Self::Stop => "1500",
            _ => "700",
        };
        let mut args = vec![
            "--peer".into(),
            endpoints[0].to_string().into(),
            "--peer".into(),
            endpoints[1].to_string().into(),
            "--timeout-ms".into(),
            timeout.into(),
        ];
        match self {
            Self::Measurement => args.extend([
                "--experimental-clock".into(),
                "2272060800:6311433599:30000000000".into(),
                "--stop-after-ms".into(),
                "1000".into(),
                "--invalidate-after-ms".into(),
                "1000".into(),
            ]),
            Self::Stop => args.extend(["--stop-after-ms".into(), "150".into()]),
            Self::Invalidate => args.extend(["--invalidate-after-ms".into(), "100".into()]),
            _ => {}
        }
        args
    }
}

/// One bounded explicitly scheduled datagram, attempted once without implicit retry.
struct ReplyPlan {
    /// Owned sending peer; index two is the deliberately wrong source.
    sender: usize,
    /// Actual observed client endpoint receiving this datagram.
    client: SocketAddr,
    /// Independent reply bytes with only the observed correlation copied in.
    bytes: Vec<u8>,
    /// Monotonic fixture schedule, not a product timestamp oracle.
    due: Instant,
    /// No failed send is retried as an unrecorded extra operation.
    attempted: bool,
}

/// Physical observations and finite outgoing actions for one CLI process.
struct CliTraffic {
    /// One actual query per configured peer; duplicates fail immediately.
    requests: [Option<[u8; 48]>; 2],
    /// The actual independently observed client sockets.
    clients: [Option<SocketAddr>; 2],
    /// At most six finite ordinary/hostile reply actions.
    plans: Vec<ReplyPlan>,
    /// Bound prior-send ICMP accounting independently of successful packets.
    icmp: usize,
    /// Actual successful sends per owned peer; errors do not increment these.
    sent: [usize; 3],
    /// Invalid stop traffic has a finite attempt budget and ongoing schedule.
    flood_attempts: usize,
    /// Next invalid-traffic send time once slot zero has queried.
    flood_due: Option<Instant>,
}

/// Construct the independently declared48-byte packet; copy only the live nonce.
fn literal_reply(query: &[u8; 48], stratum: u8) -> Vec<u8> {
    let mut reply = vec![0; 48];
    reply[0] = 0x24;
    reply[1] = stratum;
    if stratum == 0 {
        reply[12..16].copy_from_slice(b"RATE");
    }
    reply[24..32].copy_from_slice(&query[40..48]);
    reply[32..40].copy_from_slice(&[0xe0, 0x12, 0x34, 0x56, 0x10, 0, 0, 0]);
    reply[40..48].copy_from_slice(&[0xe0, 0x12, 0x34, 0x56, 0x20, 0, 0, 0]);
    reply
}

impl CliTraffic {
    /// Initialize empty observations for one process, with no hidden retries.
    fn new() -> Self {
        Self {
            requests: [None; 2],
            clients: [None; 2],
            plans: Vec::new(),
            icmp: 0,
            sent: [0; 3],
            flood_attempts: 0,
            flood_due: None,
        }
    }

    /// Record one actual query before planning any reply.
    ///
    /// # Errors
    /// Reject malformed/duplicate requests and any source outside the owned family.
    fn query(
        &mut self,
        case: CliCase,
        slot: usize,
        packet: &[u8],
        client: SocketAddr,
        ip: IpAddr,
    ) -> Check<()> {
        check(slot < 2, "fixture query slot exceeds the two associations")?;
        check(
            self.requests[slot].is_none(),
            "CLI emitted a retry/duplicate query",
        )?;
        check(
            packet.len() == 48 && packet[0] == 0x23 && packet[1..40].iter().all(|b| *b == 0),
            "actual query differs from literal minimal NTPv4 request",
        )?;
        check(
            client.ip() == ip && client.port() != 0,
            "query source differs from owned loopback family",
        )?;
        let query: [u8; 48] = packet.try_into()?;
        check(
            query[40..48].iter().any(|b| *b != 0),
            "actual correlation token is zero",
        )?;
        self.requests[slot] = Some(query);
        self.clients[slot] = Some(client);
        let now = Instant::now();
        let mut reply = literal_reply(&query, [1, 2][slot]);
        if case == CliCase::Measurement {
            // Deliberately inconsistent remote processing makes signed negative
            // RTT observable without pretending the software capture is wire time.
            reply[40..48].copy_from_slice(&[0xe0, 0x12, 0x34, 0x96, 0x20, 0, 0, 0]);
        }
        match case {
            CliCase::Timeout | CliCase::Invalidate => {}
            CliCase::Stop if slot == 0 => self.flood_due = Some(now),
            CliCase::Control => self.plan(slot, client, literal_reply(&query, 0), now)?,
            CliCase::RejectedThenHealthy if slot == 0 => {
                let mut wrong_origin = reply.clone();
                wrong_origin[24..32].fill(0);
                self.plan(0, client, wrong_origin, now)?;
                let mut oversized = reply.clone();
                oversized.push(0);
                self.plan(0, client, oversized, now + Duration::from_millis(20))?;
                let mut large = reply.clone();
                large.resize(65_000, 0);
                self.plan(0, client, large, now + Duration::from_millis(40))?;
                self.plan(
                    2,
                    client,
                    literal_reply(&query, 3),
                    now + Duration::from_millis(60),
                )?;
                self.plan(0, client, reply, now + Duration::from_millis(80))?;
            }
            _ => self.plan(slot, client, reply, now)?,
        }
        Ok(())
    }

    /// Add one bounded datagram action.
    ///
    /// # Errors
    /// Reject unexpected fixture action growth before allocating another entry.
    fn plan(
        &mut self,
        sender: usize,
        client: SocketAddr,
        bytes: Vec<u8>,
        due: Instant,
    ) -> io::Result<()> {
        check(
            self.plans.len() < 6 && sender < 3 && bytes.len() <= 65_000,
            "reply plan exceeded finite action/peer/byte budget",
        )?;
        self.plans.push(ReplyPlan {
            sender,
            client,
            bytes,
            due,
            attempted: false,
        });
        Ok(())
    }

    /// Receive at most one query per peer in this iteration, separating prior-send ICMP.
    ///
    /// # Errors
    /// Preserve unknown OS errors; exactly10054 requires a prior own send and budget.
    fn receive(&mut self, case: CliCase, peers: &[UdpSocket; 3], ip: IpAddr) -> Check<()> {
        for (slot, peer) in peers[..2].iter().enumerate() {
            let mut bytes = [0; 49];
            match peer.recv_from(&mut bytes) {
                Ok((length, client)) => self.query(case, slot, &bytes[..length], client, ip)?,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) if error.raw_os_error() == Some(10054) && self.sent[slot] > 0 => {
                    self.icmp += 1;
                    check(self.icmp <= 8, "peer ICMP observation budget exceeded")?;
                }
                Err(error) => return Err(error.into()),
            }
        }
        Ok(())
    }

    /// Attempt each due datagram once and keep invalid traffic scheduled until exit.
    ///
    /// # Errors
    /// Preserve send failures and reject stop traffic exhausting its 48-attempt bound.
    fn send(&mut self, case: CliCase, peers: &[UdpSocket; 3]) -> Check<()> {
        for plan in &mut self.plans {
            if !plan.attempted && Instant::now() >= plan.due {
                plan.attempted = true;
                match peers[plan.sender].send_to(&plan.bytes, plan.client) {
                    Ok(length) => {
                        check(
                            length == plan.bytes.len(),
                            "owned peer sent a partial reply",
                        )?;
                        self.sent[plan.sender] += 1;
                    }
                    Err(error)
                        if error.raw_os_error() == Some(10054) && self.sent[plan.sender] > 0 =>
                    {
                        self.icmp += 1;
                        check(self.icmp <= 8, "peer ICMP observation budget exceeded")?;
                    }
                    Err(error) => return Err(error.into()),
                }
            }
        }
        if case == CliCase::Stop && self.flood_due.is_some_and(|due| Instant::now() >= due) {
            check(
                self.flood_attempts < 48,
                "stop traffic cap exhausted while CLI remained alive",
            )?;
            self.flood_attempts += 1;
            let client =
                self.clients[0].ok_or_else(|| io::Error::other("stop flood lacks actual query"))?;
            match peers[0].send_to(&[0; 49], client) {
                Ok(length) => {
                    check(length == 49, "invalid stop datagram was partial")?;
                    self.sent[0] += 1;
                }
                Err(error) if error.raw_os_error() == Some(10054) && self.sent[0] > 0 => {
                    self.icmp += 1;
                    check(self.icmp <= 8, "peer ICMP observation budget exceeded")?;
                }
                Err(error) => return Err(error.into()),
            }
            self.flood_due = Some(Instant::now() + Duration::from_millis(10));
        }
        Ok(())
    }
}

/// Decode exactly the independently declared bounded ASCII field set.
///
/// # Errors
/// Reject duplicate/unknown/missing fields, controls and unexpected line lengths.
fn fields<'a>(line: &'a str, expected: &[&str]) -> Check<BTreeMap<&'a str, &'a str>> {
    bounded_fields(line, expected, 256)
}

/// Decode a fixed record kind under its independently selected byte ceiling.
///
/// # Errors
/// Reject unsupported ceilings, controls, duplicate/unknown/missing fields and excess bytes.
fn bounded_fields<'a>(
    line: &'a str,
    expected: &[&str],
    maximum: usize,
) -> Check<BTreeMap<&'a str, &'a str>> {
    let line = line.strip_suffix('\r').unwrap_or(line);
    check(
        matches!(maximum, 256 | 1024)
            && !line.is_empty()
            && line.len() <= maximum
            && line.bytes().all(|b| b.is_ascii_graphic() || b == b' '),
        "CLI record is not bounded printable ASCII",
    )?;
    let mut values = BTreeMap::new();
    for token in line.split(' ') {
        let parts = token.split_once('=');
        check(parts.is_some(), "malformed CLI field")?;
        let (key, value) = parts.ok_or_else(|| io::Error::other("malformed CLI field"))?;
        check(
            !key.is_empty() && !value.is_empty() && values.insert(key, value).is_none(),
            "empty/duplicate CLI field",
        )?;
    }
    check(
        values.len() == expected.len() && expected.iter().all(|key| values.contains_key(key)),
        "CLI field set differs from independent record contract",
    )?;
    Ok(values)
}

/// Read a canonical unsigned diagnostic integer without a production parser.
///
/// # Errors
/// Reject missing, signed, nondecimal, padded or overflowing values.
fn integer(values: &BTreeMap<&str, &str>, key: &str) -> Check<u128> {
    check(values.contains_key(key), "missing CLI integer")?;
    let raw = values
        .get(key)
        .ok_or_else(|| io::Error::other("missing CLI integer"))?;
    check(
        raw.len() <= 40
            && raw.bytes().all(|b| b.is_ascii_digit())
            && (*raw == "0" || !raw.starts_with('0')),
        "CLI integer is not canonical unsigned decimal",
    )?;
    let parsed = raw.parse();
    check(parsed.is_ok(), "CLI integer exceeds unsigned range")?;
    Ok(parsed?)
}

/// Read a canonical signed diagnostic integer without the product formatter/parser.
///
/// # Errors
/// Reject missing, signed-plus, padded, negative-zero, nondecimal and overflowing values.
fn signed_integer(values: &BTreeMap<&str, &str>, key: &str) -> Check<i128> {
    check(values.contains_key(key), "missing CLI signed integer")?;
    let raw = values
        .get(key)
        .copied()
        .ok_or_else(|| io::Error::other("missing CLI signed integer"))?;
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    check(
        raw.len() <= 40
            && !digits.is_empty()
            && digits.bytes().all(|byte| byte.is_ascii_digit())
            && (digits == "0" || !digits.starts_with('0'))
            && raw != "-0",
        "CLI integer is not canonical signed decimal",
    )?;
    let parsed = raw.parse();
    check(parsed.is_ok(), "CLI integer exceeds signed range")?;
    Ok(parsed?)
}

/// Exact public fields for the experimental nominal observation; no accuracy claim.
const MEASUREMENT_FIELDS: &[&str] = &[
    "event",
    "slot",
    "status",
    "authentication",
    "eligible",
    "mapping",
    "capture",
    "wire_error",
    "phase_q33",
    "rtt_q32",
    "t1_q32",
    "t2_q32",
    "t3_q32",
    "t4_q32",
    "local_r1",
    "local_r4",
    "residual_denominator",
    "declared_limit_ns",
    "observed_residual_ns",
    "age_ns",
    "app_wall_elapsed_min_ns",
    "app_wall_elapsed_max_ns",
];

/// Verify a Header measurement and return the span from send bracket to commit.
///
/// # Errors
/// Reject invented authority, changed literal remote dates, algebra/residual faults or excess bytes.
fn measurement_record(line: &str, case: CliCase, slot: usize) -> Check<u128> {
    check(
        slot < 2,
        "measurement observer slot exceeds the two associations",
    )?;
    if case != CliCase::Measurement {
        let values = bounded_fields(
            line,
            &[
                "event",
                "slot",
                "status",
                "reason",
                "authentication",
                "eligible",
                "capture",
                "mapping",
                "wire_error",
                "receive_to_commit_ns",
                "app_wall_elapsed_min_ns",
                "app_wall_elapsed_max_ns",
            ],
            1024,
        )?;
        let deadline_ns: u128 = if case == CliCase::Stop {
            1_500_000_000
        } else {
            700_000_000
        };
        check(
            values["event"] == "measurement"
                && integer(&values, "slot")? == u128::try_from(slot)?
                && values["status"] == "unavailable"
                && values["reason"] == "mapping_unavailable"
                && values["authentication"] == "none"
                && values["eligible"] == "0"
                && values["capture"] == "software_bracketed"
                && values["mapping"] == "absent"
                && values["wire_error"] == "unknown",
            "CLI unavailable measurement differs from independent refusal contract",
        )?;
        // The valid reply is held after the peer sees the query. A delay
        // between receive and commit cannot make an earlier capture valid.
        let earliest_ns: u128 = if case == CliCase::RejectedThenHealthy && slot == 0 {
            80_000_000
        } else {
            0
        };
        return measurement_span(
            &values,
            integer(&values, "receive_to_commit_ns")?,
            earliest_ns,
            deadline_ns,
        );
    }
    let values = bounded_fields(line, MEASUREMENT_FIELDS, 1024)?;
    check(
        values["event"] == "measurement"
            && integer(&values, "slot")? == u128::try_from(slot)?
            && values["status"] == "nominal_software"
            && values["authentication"] == "none"
            && values["eligible"] == "0"
            && values["mapping"] == "declared_experimental_observed_consistent"
            && values["capture"] == "software_bracketed"
            && values["wire_error"] == "unknown",
        "CLI nominal measurement qualifiers differ",
    )?;
    let span: u128 = measurement_span(&values, integer(&values, "age_ns")?, 0, 700_000_000)?;
    measurement_arithmetic(&values)?;
    Ok(span)
}

/// The upper bracket ends exactly where receive-to-commit age begins.
///
/// # Errors
/// Reject reversed bounds, an impossible reply time or a span reaching the cutoff.
fn measurement_span(
    values: &BTreeMap<&str, &str>,
    age: u128,
    earliest_ns: u128,
    lifetime: u128,
) -> Check<u128> {
    let minimum: u128 = integer(values, "app_wall_elapsed_min_ns")?;
    let maximum: u128 = integer(values, "app_wall_elapsed_max_ns")?;
    check(
        minimum <= maximum,
        "CLI application elapsed interval is reversed",
    )?;
    check(
        maximum >= earliest_ns,
        "CLI capture precedes the scheduled reply",
    )?;
    // The final pre-send reading precedes the peer seeing the query.
    // The first receive reading follows the peer sending its valid reply.
    check(
        minimum >= earliest_ns,
        "CLI inner capture excludes the scheduled wait",
    )?;
    let span: u128 = maximum
        .checked_add(age)
        .ok_or_else(|| io::Error::other("CLI measurement span overflow"))?;
    check(
        span < lifetime,
        "CLI measurement reaches the request deadline",
    )?;
    Ok(span)
}

/// Reconstruct the delivered nominal algebra and local residuals independently.
///
/// # Errors
/// Reject malformed numbers, incorrect coordinates/algebra and unsupported model claims.
fn measurement_arithmetic(values: &BTreeMap<&str, &str>) -> Check<()> {
    let t1 = signed_integer(values, "t1_q32")?;
    let t2 = signed_integer(values, "t2_q32")?;
    let t3 = signed_integer(values, "t3_q32")?;
    let t4 = signed_integer(values, "t4_q32")?;
    let lower = i128::from(2_272_060_800_u64) << 32;
    let upper = (i128::from(6_311_433_599_u64) << 32) | 0xffff_ffff;
    check(
        [t1, t2, t3, t4]
            .iter()
            .all(|value| (lower..=upper).contains(value))
            && t2 == i128::from(u64::from_be_bytes([0xe0, 0x12, 0x34, 0x56, 0x10, 0, 0, 0]))
            && t3 == i128::from(u64::from_be_bytes([0xe0, 0x12, 0x34, 0x96, 0x20, 0, 0, 0])),
        "CLI measurement coordinates differ from independent scope and wire literals",
    )?;
    let phase = t2
        .checked_sub(t1)
        .and_then(|first| {
            t3.checked_sub(t4)
                .and_then(|second| first.checked_add(second))
        })
        .ok_or_else(|| io::Error::other("fixture phase arithmetic overflow"))?;
    let round_trip = t4
        .checked_sub(t1)
        .and_then(|local| {
            t3.checked_sub(t2)
                .and_then(|remote| local.checked_sub(remote))
        })
        .ok_or_else(|| io::Error::other("fixture RTT arithmetic overflow"))?;
    check(
        signed_integer(values, "phase_q33")? == phase
            && signed_integer(values, "rtt_q32")? == round_trip
            && round_trip < 0,
        "CLI phase/RTT differs from independent signed integer algebra",
    )?;
    check(
        integer(values, "residual_denominator")? == 1_000_000_000
            && integer(values, "declared_limit_ns")? == 30_000_000_000
            && integer(values, "observed_residual_ns")? <= 30_000_000_000,
        "CLI experimental model residual exceeds independent bounds",
    )?;
    let mut wall_ns: [i128; 2] = [0; 2];
    for ((coordinate, key), wall) in [(t1, "local_r1"), (t4, "local_r4")]
        .into_iter()
        .zip(&mut wall_ns)
    {
        let remainder = integer(values, key)?;
        check(
            remainder < 1_000_000_000,
            "CLI local conversion remainder exceeds denominator",
        )?;
        let reconstruction = coordinate
            .checked_mul(1_000_000_000)
            .and_then(|scaled| {
                i128::try_from(remainder)
                    .ok()
                    .and_then(|tail| scaled.checked_add(tail))
            })
            .ok_or_else(|| io::Error::other("fixture local conversion reconstruction overflow"))?;
        check(
            reconstruction.rem_euclid(4_294_967_296) == 0,
            "CLI local conversion remainder cannot reconstruct integer nanoseconds",
        )?;
        *wall = reconstruction.div_euclid(4_294_967_296);
    }
    // The intermediate send reading may increase the maximum residual.
    // Both reconstructed dates are in the bounded interval checked above.
    let delta: i128 = wall_ns[1] - wall_ns[0];
    let residual: i128 = i128::try_from(integer(values, "observed_residual_ns")?)?;
    let lower: i128 = i128::try_from(integer(values, "app_wall_elapsed_min_ns")?)?;
    let upper: i128 = i128::try_from(integer(values, "app_wall_elapsed_max_ns")?)?;
    check(
        delta + residual >= lower && delta - residual <= upper,
        "CLI residual cannot explain the observed wall interval",
    )?;
    Ok(())
}

/// Check each independently promised result/counter/trust fact for a slot.
///
/// # Errors
/// Return the first mismatching literal status, count, payload or trust fact.
fn result_record(line: &str, case: CliCase, slot: usize, submitted: usize) -> Check<()> {
    check(
        slot < 2,
        "result observer slot exceeds the two associations",
    )?;
    let status = case.statuses()[slot];
    let mut expected = vec![
        "event",
        "slot",
        "status",
        "sent",
        "send_call",
        "received",
        "rejected",
        "authentication",
        "eligible",
    ];
    if status == "header" {
        expected.push("stratum");
    }
    let values = fields(line, &expected)?;
    check(
        values["event"] == "result"
            && integer(&values, "slot")? == u128::try_from(slot)?
            && values["status"] == status,
        "CLI result slot/status differs from literal scenario",
    )?;
    check(
        values["authentication"] == "none" && values["eligible"] == "0" && values["sent"] == "1",
        "CLI authenticated/eligible/sent labels differ",
    )?;
    // Both peers received the actual query, even for the Stop and timeout cases.
    check(
        values["send_call"] == "confirmed_complete",
        "CLI send call differs from observed loopback query",
    )?;
    let received = integer(&values, "received")?;
    let rejected = integer(&values, "rejected")?;
    check(
        received <= 64 && rejected <= 64,
        "CLI counters exceed receive laboratory budget",
    )?;
    if case == CliCase::RejectedThenHealthy && slot == 0 {
        // This peer schedules exactly four distinct refusals, then one reply.
        check(
            rejected == 4,
            "CLI rejection history differs from the planned traffic",
        )?;
    } else if case == CliCase::Stop && slot == 0 {
        check(
            (1..=48).contains(&rejected),
            "CLI rejection history differs from the planned traffic",
        )?;
    } else if matches!(status, "timeout" | "stale") {
        check(
            received == 0 && rejected == 0,
            "unanswered request invented receive history",
        )?;
    } else {
        check(
            received == 1 && rejected == 0,
            "single literal reply changed receive/rejection history",
        )?;
    }
    // Every selected datagram is either rejected or the single committed reply.
    // The independent 64-packet bounds above also bound this addition.
    let commits: u128 = u128::from(matches!(status, "header" | "control"));
    check(
        received == rejected + commits,
        "CLI receive and rejection totals disagree with the terminal outcome",
    )?;
    check(
        received <= u128::try_from(submitted)?,
        "CLI received more datagrams than the peers sent",
    )?;
    if status == "header" {
        check(
            integer(&values, "stratum")? == [1, 2][slot],
            "CLI stratum differs from independent reply",
        )?;
    }
    Ok(())
}

/// Check the actual bounded stream against observed sockets and literal cases.
///
/// # Errors
/// Reject nonzero exit/stderr, partial/extra output and any changed promised fact.
fn transcript(
    output: &CliOutput,
    case: CliCase,
    clients: [SocketAddr; 2],
    submitted: [usize; 2],
) -> Check<()> {
    check(
        output.status.success() && output.stderr.is_empty(),
        "CLI failed or wrote unexpected stderr",
    )?;
    check(output.stdout.is_ascii(), "CLI stdout is not actual ASCII")?;
    let text = std::str::from_utf8(&output.stdout)?;
    let ended = text.strip_suffix('\n');
    check(ended.is_some(), "unterminated CLI stream")?;
    let text = ended.ok_or_else(|| io::Error::other("unterminated CLI stream"))?;
    let lines: Vec<_> = text.split('\n').collect();
    let measurements = case
        .statuses()
        .iter()
        .filter(|status| **status == "header")
        .count();
    check(
        lines.len() == 5 + measurements,
        "CLI stream has missing or extra records",
    )?;
    for (slot, client) in clients.iter().enumerate() {
        let bound = fields(lines[slot], &["event", "slot", "local"])?;
        let local = bound["local"].parse::<SocketAddr>();
        check(local.is_ok(), "CLI bound endpoint is not a socket address")?;
        check(
            bound["event"] == "bound"
                && integer(&bound, "slot")? == u128::try_from(slot)?
                && local? == *client,
            "bound record differs from physical request source",
        )?;
    }
    let mut current = 2;
    let mut longest_span: u128 = 0;
    for (slot, count) in submitted.into_iter().enumerate() {
        result_record(lines[current], case, slot, count)?;
        current += 1;
        if case.statuses()[slot] == "header" {
            // The slots can overlap. Both must fit inside the whole operation.
            longest_span = longest_span.max(measurement_record(lines[current], case, slot)?);
            current += 1;
        }
    }
    let done = fields(lines[current], &["event", "elapsed_ns"])?;
    let elapsed = integer(&done, "elapsed_ns")?;
    check(
        done["event"] == "done" && elapsed < CASE_WALL.as_nanos(),
        "CLI completion record is invalid/outside budget",
    )?;
    let earliest: u128 = match case {
        // Slot zero's valid neighbor is scheduled after the observed query.
        CliCase::RejectedThenHealthy => 80_000_000,
        CliCase::Timeout => 120_000_000,
        CliCase::Stop => 150_000_000,
        CliCase::Invalidate => 100_000_000,
        _ => 0,
    };
    check(
        elapsed >= earliest,
        "CLI completion precedes the scheduled event",
    )?;
    check(
        elapsed >= longest_span,
        "CLI elapsed time excludes part of a reported measurement",
    )?;
    Ok(())
}

/// The two cases with variable traffic still account for every received datagram.
///
/// # Errors
/// Preserve a rejected valid record or an unrelated diagnostic.
#[test]
fn cli_result_balances_variable_receive_history() -> Check<()> {
    for (case, outcome, rejected, valid, invalid) in [
        (CliCase::RejectedThenHealthy, "header stratum=1", 4, 5, 1),
        (CliCase::Stop, "stopped", 1, 1, 0),
    ] {
        let record = |received: u8, rejected: u8| -> String {
            format!(
                "event=result slot=0 status={outcome} sent=1 send_call=confirmed_complete received={received} rejected={rejected} authentication=none eligible=0"
            )
        };
        let submitted: usize = if case == CliCase::Stop { 2 } else { 5 };
        result_record(&record(valid, rejected), case, 0, submitted)?;
        let error = result_record(&record(invalid, rejected), case, 0, submitted)
            .err()
            .ok_or_else(|| io::Error::other("observer accepted impossible receive totals"))?;
        check(
            error.to_string()
                == "CLI receive and rejection totals disagree with the terminal outcome",
            "receive totals rejected for an unrelated reason",
        )?;
        // Balanced totals can still exceed the peer's entire send plan.
        let extra: String = if case == CliCase::Stop {
            result_record(&record(48, 48), case, 0, 48)?;
            result_record(&record(2, 2), case, 0, submitted)?;
            let excess: Box<dyn Error> = result_record(&record(3, 3), case, 0, submitted)
                .err()
                .ok_or_else(|| io::Error::other("observer credited an unsent Stop datagram"))?;
            check(
                excess.to_string() == "CLI received more datagrams than the peers sent",
                "excess Stop packet rejected for an unrelated reason",
            )?;
            record(49, 49)
        } else {
            record(6, 5)
        };
        let error = result_record(&extra, case, 0, submitted)
            .err()
            .ok_or_else(|| io::Error::other("observer accepted more packets than planned"))?;
        check(
            error.to_string() == "CLI rejection history differs from the planned traffic",
            "extra packet rejected for an unrelated reason",
        )?;
    }
    Ok(())
}

/// Two overlapping 101 ms spans fit exactly in 101 ms. T4 is 125 ms after T1,
/// so a fixed 100 ms bracket requires at least 25 ms of residual.
///
/// # Errors
/// Reject an unexpected acceptance, rejection or diagnostic at either boundary.
#[test]
fn cli_measurement_bounds_share_the_same_timeline() -> Check<()> {
    let clients: [SocketAddr; 2] = ["127.0.0.1:41001".parse()?, "127.0.0.1:41002".parse()?];
    let mut lines: Vec<String> = vec![
        format!("event=bound slot=0 local={}", clients[0]),
        format!("event=bound slot=1 local={}", clients[1]),
    ];
    for slot in 0..2 {
        lines.push(format!(
            "event=result slot={slot} status=header sent=1 send_call=confirmed_complete received=1 rejected=0 authentication=none eligible=0 stratum={}",
            slot + 1
        ));
        lines.push(format!(
            "event=measurement slot={slot} status=nominal_software authentication=none eligible=0 \
             mapping=declared_experimental_observed_consistent capture=software_bracketed wire_error=unknown \
             phase_q33=-349700858356695040 rtt_q32=-274609471488 t1_q32=16320875724800000000 \
             t2_q32=16146025158316916736 t3_q32=16146025433463259136 t4_q32=16320875725336870912 \
             local_r1=0 local_r4=0 residual_denominator=1000000000 declared_limit_ns=30000000000 \
             observed_residual_ns=25000000 age_ns=1000000 app_wall_elapsed_min_ns=100000000 app_wall_elapsed_max_ns=100000000"
        ));
    }
    lines.push("event=done elapsed_ns=101000000\n".to_owned());
    let healthy: String = lines.join("\n");
    let observe = |text: String| -> Check<()> {
        let output: CliOutput = CliOutput {
            status: ExitStatus::default(),
            stdout: text.into_bytes(),
            stderr: Vec::new(),
        };
        transcript(&output, CliCase::Measurement, clients, [1, 1])
    };
    // A late commit can make the total long enough even when slot zero's
    // bracket could never include the scheduled valid reply.
    let delayed = |slot: usize, lower: u128, upper: u128| -> Check<u128> {
        let line: String = format!(
            "event=measurement slot={slot} status=unavailable reason=mapping_unavailable \
             authentication=none eligible=0 capture=software_bracketed mapping=absent wire_error=unknown \
             receive_to_commit_ns=1 app_wall_elapsed_min_ns={lower} app_wall_elapsed_max_ns={upper}"
        );
        measurement_record(&line, CliCase::RejectedThenHealthy, slot)
    };
    delayed(1, 0, 79_999_999)?;
    delayed(0, 80_000_000, 80_000_000)?;
    delayed(0, 80_000_000, 80_000_001)?;
    let early: Box<dyn Error> = delayed(0, 79_999_999, 79_999_999)
        .err()
        .ok_or_else(|| io::Error::other("observer accepted a short delayed slot"))?;
    check(
        early.to_string() == "CLI capture precedes the scheduled reply",
        "short delayed slot failed for an unrelated reason",
    )?;
    // Keep the outer bracket and commit age valid. The inner endpoints
    // also surround the entire interval from seeing the query to replying.
    for lower in [79_999_999_u128, 0] {
        let short: Box<dyn Error> = delayed(0, lower, 80_000_000)
            .err()
            .ok_or_else(|| io::Error::other("observer accepted a short inner bracket"))?;
        check(
            short.to_string() == "CLI inner capture excludes the scheduled wait",
            "short inner bracket failed for an unrelated reason",
        )?;
    }
    observe(healthy.clone())?;
    observe(healthy.replacen(
        "observed_residual_ns=25000000",
        "observed_residual_ns=25000001",
        1,
    ))?;
    for (field, replacement, diagnostic) in [
        (
            "elapsed_ns=101000000",
            "elapsed_ns=100999999",
            "CLI elapsed time excludes part of a reported measurement",
        ),
        (
            "age_ns=1000000",
            "age_ns=600000000",
            "CLI measurement reaches the request deadline",
        ),
        (
            "observed_residual_ns=25000000",
            "observed_residual_ns=24999999",
            "CLI residual cannot explain the observed wall interval",
        ),
    ] {
        let error = observe(healthy.replacen(field, replacement, 1))
            .err()
            .ok_or_else(|| io::Error::other("observer accepted inconsistent measurement timing"))?;
        check(
            error.to_string() == diagnostic,
            "unexpected measurement timing diagnostic",
        )?;
    }
    Ok(())
}

/// Challenge the observer with wrong, missing and unexpected delivered facts.
///
/// # Errors
/// Require the intended rejection after the same actual healthy stream passed.
fn transcript_controls(output: &CliOutput, clients: [SocketAddr; 2]) -> Check<()> {
    let healthy = std::str::from_utf8(&output.stdout)?;
    let faults = [
        (
            healthy.replace(
                "send_call=confirmed_complete",
                "send_call=invoked_unconfirmed",
            ),
            "CLI send call differs from observed loopback query",
        ),
        (
            healthy.replace("authentication=none", "authentication=nts"),
            "CLI authenticated/eligible/sent labels differ",
        ),
        (
            healthy.replace(" eligible=0", ""),
            "CLI field set differs from independent record contract",
        ),
        (
            format!("{healthy}event=done elapsed_ns=1\n"),
            "CLI stream has missing or extra records",
        ),
        (
            healthy.replace("reason=mapping_unavailable", "reason=utc_trusted"),
            "CLI unavailable measurement differs from independent refusal contract",
        ),
    ];
    for (text, diagnostic) in faults {
        let changed = CliOutput {
            status: output.status,
            stdout: text.into_bytes(),
            stderr: Vec::new(),
        };
        match transcript(&changed, CliCase::Healthy, clients, [1, 1]) {
            Ok(()) => {
                return Err(
                    "CLI observer admitted an independently authored faulty transcript".into(),
                );
            }
            Err(error) => check(
                error.to_string() == diagnostic,
                "CLI observer rejected for an unrelated reason",
            )?,
        }
    }
    Ok(())
}

/// Challenge the numerical observer only after its actual nominal stream passed.
///
/// # Errors
/// Require intended algebra/qualifier/residual rejection beside the actual healthy stream.
fn measurement_transcript_controls(output: &CliOutput, clients: [SocketAddr; 2]) -> Check<()> {
    let healthy = std::str::from_utf8(&output.stdout)?;
    let original = healthy.lines().find(|line| {
        line.split(' ').any(|token| token == "event=measurement")
            && line.split(' ').any(|token| token == "slot=0")
    });
    check(
        original.is_some(),
        "actual slot0 nominal measurement absent",
    )?;
    let first =
        original.ok_or_else(|| io::Error::other("actual slot0 nominal measurement absent"))?;
    let values = bounded_fields(first, MEASUREMENT_FIELDS, 1024)?;
    let phase = signed_integer(&values, "phase_q33")?;
    let wrong_phase = phase
        .checked_add(1)
        .ok_or_else(|| io::Error::other("fixture phase fault overflow"))?;
    let faults = [
        (
            healthy.replace(
                &format!("phase_q33={phase}"),
                &format!("phase_q33={wrong_phase}"),
            ),
            "CLI phase/RTT differs from independent signed integer algebra",
        ),
        (
            healthy.replace(&format!("rtt_q32={}", values["rtt_q32"]), "rtt_q32=0"),
            "CLI phase/RTT differs from independent signed integer algebra",
        ),
        (
            healthy.replace("wire_error=unknown", "wire_error=0"),
            "CLI nominal measurement qualifiers differ",
        ),
        (
            healthy.replace(
                &format!("local_r1={}", values["local_r1"]),
                "local_r1=1000000000",
            ),
            "CLI local conversion remainder exceeds denominator",
        ),
    ];
    for (text, diagnostic) in faults {
        let changed = CliOutput {
            status: output.status,
            stdout: text.into_bytes(),
            stderr: Vec::new(),
        };
        match transcript(&changed, CliCase::Measurement, clients, [1, 1]) {
            Ok(()) => {
                return Err(
                    "CLI numerical observer admitted an independently authored fault".into(),
                );
            }
            Err(error) => check(
                error.to_string() == diagnostic,
                "CLI numerical observer rejected for an unrelated reason",
            )?,
        }
    }
    Ok(())
}

/// Each scheduled termination must include its original timer delay.
/// The original actual stream is the positive control before alteration.
///
/// # Errors
/// Reject missing completion records or a fault rejected for an unrelated reason.
fn scheduled_elapsed_controls(
    output: &CliOutput,
    case: CliCase,
    clients: [SocketAddr; 2],
    submitted: [usize; 2],
) -> Check<()> {
    let healthy = std::str::from_utf8(&output.stdout)?;
    let completion = healthy.rsplit_once("event=done elapsed_ns=");
    check(
        completion.is_some(),
        "actual scheduled completion record absent",
    )?;
    let (prefix, _) =
        completion.ok_or_else(|| io::Error::other("actual scheduled completion record absent"))?;
    let boundary: u128 = match case {
        CliCase::RejectedThenHealthy => 80_000_000,
        CliCase::Timeout => 120_000_000,
        CliCase::Stop => 150_000_000,
        CliCase::Invalidate => 100_000_000,
        _ => return Err(io::Error::other("expected a scheduled CLI case").into()),
    };
    for value in [0, 1, boundary - 1] {
        let changed = CliOutput {
            status: output.status,
            stdout: format!("{prefix}event=done elapsed_ns={value}\n").into_bytes(),
            stderr: Vec::new(),
        };
        match transcript(&changed, case, clients, submitted) {
            Ok(()) => {
                return Err(io::Error::other(
                    "CLI observer admitted an impossible scheduled elapsed value",
                )
                .into());
            }
            Err(error) => check(
                error.to_string() == "CLI completion precedes the scheduled event",
                "scheduled elapsed control failed for an unrelated reason",
            )?,
        }
    }
    Ok(())
}

/// Exercise one real executable against owned peers, then probe release before teardown.
///
/// # Errors
/// Preserve setup/I/O/cleanup errors and independent packet/transcript failures.
fn cli_case(ip: IpAddr, case: CliCase) -> Check<()> {
    let peers = [
        UdpSocket::bind(SocketAddr::new(ip, 0))?,
        UdpSocket::bind(SocketAddr::new(ip, 0))?,
        UdpSocket::bind(SocketAddr::new(ip, 0))?,
    ];
    for peer in &peers {
        peer.set_nonblocking(true)?;
    }
    let endpoints = [peers[0].local_addr()?, peers[1].local_addr()?];
    let mut child = CliChild::spawn(&case.arguments(endpoints), Sinks::Writable)?;
    let mut traffic = CliTraffic::new();
    let mut exit_seen = None;
    loop {
        if child.poll()?.is_some() && exit_seen.is_none() {
            exit_seen = Some(Instant::now());
        }
        traffic.receive(case, &peers, ip)?;
        if exit_seen.is_none() {
            traffic.send(case, &peers)?;
        }
        if exit_seen.is_some_and(|at: Instant| at.elapsed() >= Duration::from_millis(20)) {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let output = child.finish()?;
    let clients = [
        traffic.clients[0].ok_or_else(|| io::Error::other("missing slot0 query"))?,
        traffic.clients[1].ok_or_else(|| io::Error::other("missing slot1 query"))?,
    ];
    check(
        clients[0] != clients[1] && traffic.requests[0].is_some() && traffic.requests[1].is_some(),
        "CLI did not use two distinct actual association sockets",
    )?;
    let first = traffic.requests[0].ok_or_else(|| io::Error::other("missing first query"))?;
    let second = traffic.requests[1].ok_or_else(|| io::Error::other("missing second query"))?;
    check(
        first[40..48] != second[40..48],
        "actual association tokens collided",
    )?;
    // The wrong-source peer only targets the first client. Do not count
    // attempted sends that returned an ICMP error as possible receives.
    let [first_peer, second_peer, alternate]: [usize; 3] = traffic.sent;
    let submitted: [usize; 2] = [
        first_peer
            .checked_add(alternate)
            .ok_or_else(|| io::Error::other("peer send count overflow"))?,
        second_peer,
    ];
    transcript(&output, case, clients, submitted)?;
    if case == CliCase::Healthy {
        transcript_controls(&output, clients)?;
    }
    if case == CliCase::Measurement {
        measurement_transcript_controls(&output, clients)?;
    }
    if matches!(
        case,
        CliCase::RejectedThenHealthy | CliCase::Timeout | CliCase::Stop | CliCase::Invalidate
    ) {
        scheduled_elapsed_controls(&output, case, clients, submitted)?;
    }
    // The exact child has exited; ALL peer sockets are still owned/open here.
    let _first_released = UdpSocket::bind(clients[0])?;
    let _second_released = UdpSocket::bind(clients[1])?;
    Ok(())
}

/// The mutation runner must execute its own built CLI, not a baseline-image oracle.
///
/// # Errors
/// Preserve independent scenario, physical packet, process and resource failures.
#[test]
fn cli_worker_binary_preserves_literal_transport_contracts() -> Check<()> {
    for ip in [
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(Ipv6Addr::LOCALHOST),
    ] {
        for case in [
            CliCase::Healthy,
            CliCase::Measurement,
            CliCase::RejectedThenHealthy,
            CliCase::Control,
            CliCase::Timeout,
            CliCase::Stop,
            CliCase::Invalidate,
        ] {
            cli_case(ip, case)?;
        }
    }
    Ok(())
}

/// Wait for one bounded argument/sink case and return actual captured native output.
///
/// # Errors
/// Preserve native setup, timeout, capture and cleanup failures.
fn run_cli(arguments: &[&str], sinks: Sinks) -> Check<CliOutput> {
    let args: Vec<_> = arguments.iter().map(OsString::from).collect();
    run_os_cli(&args, sinks)
}

/// Preserve raw operating-system argument bytes in the actual executable call.
///
/// # Errors
/// Keep startup, bounded wait, output and cleanup failures visible.
fn run_os_cli(arguments: &[OsString], sinks: Sinks) -> Check<CliOutput> {
    let mut child = CliChild::spawn(arguments, sinks)?;
    while child.poll()?.is_none() {
        std::thread::sleep(Duration::from_millis(1));
    }
    child.finish()
}

/// Independent malformed/unauthorized argument facts; no production error mapper.
const ARGUMENT_REJECTIONS: &[(&[&str], &str)] = &[
    (&[], "invalid_arguments"),
    (&["--peer"], "invalid_arguments"),
    (&["--peer", "not-an-endpoint"], "invalid_endpoint"),
    (
        &[
            "--peer",
            "127.0.0.1:1",
            "--peer",
            "127.0.0.1:2",
            "--timeout-ms",
            "-1",
        ],
        "invalid_arguments",
    ),
    (
        &[
            "--peer",
            "127.0.0.1:1",
            "--peer",
            "127.0.0.1:2",
            "--timeout-ms",
            "0",
        ],
        "invalid_timeout",
    ),
    (
        &[
            "--peer",
            "127.0.0.1:1",
            "--peer",
            "127.0.0.1:2",
            "--timeout-ms",
            "30001",
        ],
        "invalid_timeout",
    ),
    (
        &[
            "--peer",
            "192.0.2.1:123",
            "--peer",
            "127.0.0.1:2",
            "--timeout-ms",
            "700",
        ],
        "invalid_peer",
    ),
    (
        &[
            "--peer",
            "127.0.0.1:0",
            "--peer",
            "127.0.0.1:2",
            "--timeout-ms",
            "700",
        ],
        "invalid_peer",
    ),
    (
        &[
            "--peer",
            "127.0.0.1:1",
            "--peer",
            "127.0.0.1:1",
            "--timeout-ms",
            "700",
        ],
        "duplicate_peer",
    ),
];

/// Check one exact argument rejection through the real current CLI.
///
/// # Errors
/// Preserve setup/cleanup failures and reject changed error labels or exit codes.
fn argument_rejection(arguments: &[&str], code: &str) -> Check<()> {
    let output = run_cli(arguments, Sinks::Writable)?;
    check(
        output.status.code() == Some(2)
            && output.stdout.is_empty()
            && output.stderr == format!("error={code}\n").as_bytes(),
        "CLI rejection differs from literal argument contract",
    )?;
    Ok(())
}

/// OS-native non-text values must take the real argument error path.
///
/// # Errors
/// Preserve OS failures and reject any leaked raw input or changed error/exit.
#[cfg(unix)]
fn non_text_arguments() -> Check<()> {
    use std::os::unix::ffi::OsStringExt;
    for arguments in [
        vec![OsString::from_vec(vec![0xff]), "1".into()],
        vec!["--peer".into(), OsString::from_vec(vec![0xff])],
    ] {
        let output = run_os_cli(&arguments, Sinks::Writable)?;
        check(
            output.status.code() == Some(2)
                && output.stdout.is_empty()
                && output.stderr == b"error=invalid_arguments\n",
            "CLI did not reject actual non-text argument bytes safely",
        )?;
    }
    Ok(())
}

/// Exact duration/value boundaries and duplicate controls retain their error owner.
/// All numeric peers used by a wrongly admitted child remain parent-owned loopback
/// endpoints; no public or ambient service is used by a fault variant.
///
/// # Errors
/// Preserve peer setup/child cleanup failures and reject changed exit/error labels.
fn cli_argument_boundary_rejections() -> Check<()> {
    let (_peers, endpoints) = controlled_peers()?;
    let first = endpoints[0].to_string();
    let second = endpoints[1].to_string();
    let base = [
        "--peer",
        first.as_str(),
        "--peer",
        second.as_str(),
        "--timeout-ms",
        "700",
    ];
    for extra in [
        &["--peer", "not-an-endpoint"][..],
        &["--stop-after-ms", "0", "--stop-after-ms", "0"][..],
        &["--invalidate-after-ms", "0", "--invalidate-after-ms", "0"][..],
        &["--clock-adjustment", "write"][..],
        &["--clock-adjustment", "raw", "--clock-adjustment", "raw"][..],
        &["--leap-presentation", "write"][..],
        &["--leap-presentation", "raw", "--leap-presentation", "raw"][..],
    ] {
        let mut arguments = base.to_vec();
        arguments.extend_from_slice(extra);
        argument_rejection(&arguments, "invalid_arguments")?;
    }
    #[cfg(not(windows))]
    {
        let mut arguments = base.to_vec();
        arguments.extend(["--clock-adjustment", "raw"]);
        argument_rejection(&arguments, "clock_adjustment_unavailable")?;
        let mut arguments = base.to_vec();
        arguments.extend(["--leap-presentation", "raw"]);
        argument_rejection(&arguments, "leap_presentation_unavailable")?;
    }
    argument_rejection(
        &[
            "--peer",
            first.as_str(),
            "--peer",
            second.as_str(),
            "--timeout-ms",
            "99999999",
        ],
        "invalid_timeout",
    )?;
    let exact_value_limit = "0".repeat(128);
    argument_rejection(&["--peer", &exact_value_limit], "invalid_endpoint")?;
    experimental_argument_rejections(&base)?;
    Ok(())
}

/// Challenge the new option's actual parser without opening a live measurement path.
///
/// # Errors
/// Require fixed argument refusal for missing/extra/signed/overflowing/invalid declarations.
fn experimental_argument_rejections(base: &[&str]) -> Check<()> {
    for value in [
        "",
        "1:2",
        "1:2:0:4",
        "-1:2:0",
        "+1:2:0",
        "1:2:-1",
        "1:2:+1",
        "1:2: 1",
        "1:2:18446744073709551616",
        "18446744073709551616:2:0",
        "2:1:0",
        "2272060800:6311433599:30000000001",
        "0:18446744073709551615:0",
    ] {
        let mut arguments = base.to_vec();
        arguments.extend(["--experimental-clock", value]);
        argument_rejection(&arguments, "invalid_arguments")?;
    }
    let mut arguments = base.to_vec();
    arguments.extend([
        "--experimental-clock",
        "2272060800:6311433599:30000000000",
        "--experimental-clock",
        "2272060800:6311433599:30000000000",
    ]);
    argument_rejection(&arguments, "invalid_arguments")?;
    Ok(())
}

/// Observe literal argument rejections and real output-sink failure exits.
///
/// # Errors
/// Reject wrong native exit, error-code disclosure or unexpected partial output.
#[test]
fn cli_worker_binary_rejects_arguments_and_observes_sink_failures() -> Check<()> {
    cli_argument_boundary_rejections()?;
    let base = [
        "--peer",
        "127.0.0.1:10001",
        "--peer",
        "127.0.0.1:10002",
        "--timeout-ms",
        "700",
    ];
    for (arguments, code) in ARGUMENT_REJECTIONS {
        argument_rejection(arguments, code)?;
    }
    for extra in [
        ["--timeout-ms", "1"],
        ["--unknown", "1"],
        ["--peer", "127.0.0.1:3"],
        ["--stop-after-ms", "x"],
    ] {
        let mut args = base.to_vec();
        args.extend(extra);
        let output = run_cli(&args, Sinks::Writable)?;
        check(
            output.status.code() == Some(2)
                && output.stdout.is_empty()
                && output.stderr == b"error=invalid_arguments\n",
            "CLI repeated/unknown option was not rejected exactly",
        )?;
    }
    let too_long = "x".repeat(129);
    argument_rejection(&["--peer", &too_long], "invalid_arguments")?;
    let too_long_option = "x".repeat(33);
    argument_rejection(&[&too_long_option, "1"], "invalid_arguments")?;
    argument_rejection(
        &[
            "--peer",
            "127.0.0.1:1",
            "--peer",
            "127.0.0.1:2",
            "--timeout-ms",
            "999999999",
        ],
        "invalid_arguments",
    )?;
    #[cfg(unix)]
    non_text_arguments()?;
    let (_peers, endpoints) = controlled_peers()?;
    let mut valid = CliCase::Healthy.arguments(endpoints);
    valid.extend([
        "--stop-after-ms".into(),
        "0".into(),
        "--invalidate-after-ms".into(),
        "0".into(),
    ]);
    let output = run_os_cli(&valid, Sinks::BrokenStdout)?;
    check(
        output.status.code() == Some(2)
            && output.stdout.is_empty()
            && output.stderr == b"error=diagnostic_output_failed\n",
        "actual broken stdout pipe lost diagnostic error/exit",
    )?;
    let output = run_cli(&[], Sinks::BrokenStderr)?;
    check(
        output.status.code() == Some(1) && output.stdout.is_empty() && output.stderr.is_empty(),
        "actual broken stderr pipe lost failure exit",
    )?;
    Ok(())
}
