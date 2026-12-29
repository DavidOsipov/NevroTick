// SPDX-License-Identifier: GPL-2.0-only
//! Private current-context and terminal-outcome checks; no sample or AFD qualification.

use super::*;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};

/// Observe native registration, close and one-shot admission in a fresh process.
/// All actions are inert. No event is injected.
/// # Errors
/// Preserve a diagnosed native registration or unregistration refusal.
/// # Panics
/// Fail if an attempted second observer replaces or reopens the process slot.
#[cfg(windows)]
#[test]
fn native_resume_subscription_registers_and_closes() -> Result<(), Box<dyn Error>> {
    use windows_platform_native::{
        ResumeRegistrationError, ResumeUnregistrationError, ResumeWatch,
    };

    let observer: ResumeWatch =
        ResumeWatch::subscribe(|| Ok(())).map_err(|error: ResumeRegistrationError| {
            io::Error::other(format!("native resume registration refused: {error:?}"))
        })?;
    let during_registration: Result<ResumeWatch, ResumeRegistrationError> =
        ResumeWatch::subscribe(|| Ok(()));
    assert!(matches!(
        during_registration,
        Err(ResumeRegistrationError::AlreadyUsed)
    ));
    observer
        .close()
        .map_err(|error: ResumeUnregistrationError| {
            io::Error::other(format!(
                "native resume unregistration refused: {}",
                error.code()
            ))
        })?;
    let after_close: Result<ResumeWatch, ResumeRegistrationError> =
        ResumeWatch::subscribe(|| Ok(()));
    assert!(matches!(
        after_close,
        Err(ResumeRegistrationError::AlreadyUsed)
    ));
    Ok(())
}

/// Require a reviewed known-valid pure product result without exposing its error.
/// # Errors
/// Return the original typed result after the independent success witness.
/// # Panics
/// Reject an unexpected refusal of the caller's independently valid product input.
fn product_ok<T, E>(result: Result<T, E>, fact: &'static str) -> Result<T, E> {
    assert!(result.is_ok(), "{fact}");
    result
}

/// Maximum fixture I/O wait; unrelated to the processing deadline under test.
const IO_LIMIT: Duration = Duration::from_secs(2);

/// Check the actual retirement prerequisite before a fixture enters an owner loop.
/// The timeout below is a modeled terminal value, never a claimed native timeout.
/// # Errors
/// Preserve genuine socket preparation and runtime registration failures.
/// # Panics
/// Reject lost terminal state, hidden completion or overwritten one-way history.
pub(super) fn require_retirement_contract(
    runtime: &tokio::runtime::Runtime,
) -> Result<(), PilotError> {
    let entered = runtime.enter();
    let mut packet = [0_u8; PACKET_BYTES];
    packet[0] = 0x23;
    packet[40..48].fill(1);
    let prepared = prepare_slot(SocketAddr::from(([127, 0, 0, 1], 41001)), packet)?;
    let mut slot = live_slot(prepared)?;
    slot.finish(TerminalOutcome::Timeout);
    assert!(
        matches!(&slot.phase, Phase::Done(TerminalOutcome::Timeout, None)),
        "registered retirement prerequisite lost the actual Done phase"
    );
    assert!(
        matches!(slot.terminal(), Some(TerminalOutcome::Timeout)),
        "registered retirement prerequisite hid its terminal outcome"
    );
    assert!(
        slot.done(),
        "registered retirement prerequisite remained active"
    );
    slot.finish(TerminalOutcome::Stopped);
    assert!(matches!(
        &slot.phase,
        Phase::Done(TerminalOutcome::Timeout, None)
    ));
    assert!(matches!(slot.terminal(), Some(TerminalOutcome::Timeout)));
    assert!(slot.done());
    assert_eq!(
        (
            slot.sent(),
            slot.send_attempts,
            slot.received,
            slot.rejected
        ),
        (false, 0, 0, 0)
    );
    drop(slot);
    drop(entered);
    Ok(())
}

/// Register a fixture pair under one private origin before either native send.
/// This is fixture construction, not the public execute-origin integration test.
///
/// # Errors
/// Preserve actual registration failure without cloning or replacing a socket.
fn live_pair(prepared: [PreparedSlot; 2]) -> Result<[LiveSlot; 2], PilotError> {
    let context = Arc::new(RunClockContext {
        origin: Instant::now(),
    });
    let [first, second] = prepared;
    Ok([
        LiveSlot::from_prepared(first, Arc::clone(&context))?,
        LiveSlot::from_prepared(second, context)?,
    ])
}

/// Register a single fixture request with an origin captured before its send.
///
/// # Errors
/// Preserve the actual native registration failure.
fn live_slot(prepared: PreparedSlot) -> Result<LiveSlot, PilotError> {
    LiveSlot::from_prepared(
        prepared,
        Arc::new(RunClockContext {
            origin: Instant::now(),
        }),
    )
}

/// Independently expected lifecycle, payload and rejection-history outcomes.
#[derive(Clone, Copy)]
enum Guard {
    /// Receipt precedes the deadline, but fresh processing cannot precede it.
    Expired,
    /// A future deadline admits the same ordinary header.
    Future,
    /// A delivered stop must retire the still-pending slot.
    Stop,
    /// A delivered new generation must retire the still-pending slot.
    Invalidate,
    /// A correlated stratum-zero reply owns only its opaque control code.
    Control,
    /// A real origin rejection survives the later valid ordinary header.
    RejectedThenHeader,
}

/// Original bounded receive buffer and observations from its actual socket read.
struct Received {
    /// Original bounded buffer, with only the returned prefix meaningful.
    bytes: [u8; RECEIVE_BYTES],
    /// Actual copied byte count.
    length: usize,
    /// Actual source returned by the native receive.
    source: SocketAddr,
    /// Adjacent software readings captured after that receive returned.
    read: SoftwareClock,
}

impl Received {
    /// Retain this actual receive in the selected zero-or-one fixture slot.
    /// Every caller supplies its original constant association index.
    fn wake(&self, slot: usize) -> Wake {
        Wake::Read {
            slot,
            result: classify_read_result(
                NativeDatagramPlatform::current(),
                Ok((self.length, self.source)),
            ),
            read: ApplicationClockCapture::software_only(self.read),
        }
    }
}

/// Two genuine privately prepared associations and their parent-owned peers.
struct Fixture {
    /// Nonblocking native client sockets with actual OS correlation nonces.
    prepared: [PreparedSlot; 2],
    /// Distinct peers whose endpoints passed the checked laboratory configuration.
    peers: [StdSocket; 2],
}

/// Construct only valid private inputs, without repeating public preparation.
///
/// # Errors
/// Preserve entropy/socket/configuration failures; never regenerate unusable nonces.
///
/// # Panics
/// Fail if the two actual prepared local endpoints alias.
fn fixture() -> Result<Fixture, Box<dyn Error>> {
    let peers = [
        StdSocket::bind("127.0.0.1:0")?,
        StdSocket::bind("127.0.0.1:0")?,
    ];
    let config = Config::new(
        [peers[0].local_addr()?, peers[1].local_addr()?],
        MAX_TIMEOUT,
    )?;
    let mut entropy = [0_u8; 16];
    getrandom::fill(&mut entropy)?;
    if entropy[..8] == [0_u8; 8] || entropy[8..] == [0_u8; 8] || entropy[..8] == entropy[8..] {
        return Err(io::Error::other("fixture nonce prerequisite unavailable").into());
    }
    let mut packets = [[0_u8; PACKET_BYTES]; 2];
    for (index, packet) in packets.iter_mut().enumerate() {
        packet[0] = 0x23;
        packet[40..48].copy_from_slice(&entropy[index * 8..index * 8 + 8]);
    }
    let prepared = [
        prepare_slot(config.peers[0], packets[0])?,
        prepare_slot(config.peers[1], packets[1])?,
    ];
    assert_ne!(prepared[0].local, prepared[1].local);
    for peer in &peers {
        peer.set_nonblocking(true)?;
    }
    Ok(Fixture { prepared, peers })
}

/// Observe one confirmed full query, retaining its actual native send bracket.
///
/// # Errors
/// Preserve bounded readiness/I/O failures or reject an unexpected actual query.
async fn send_query(
    slot: &mut LiveSlot,
    peer: &UdpSocket,
    deadline: Instant,
) -> Result<[u8; RECEIVE_BYTES], Box<dyn Error>> {
    // These existing fixtures are explicitly unmanaged laboratory requests.
    // Retain a real, quiescent invocation-control owner across the concrete send.
    let (_control_owner, control) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    Ok(tokio::time::timeout(IO_LIMIT, async {
        // An independent finite ceiling also bounds mutations that keep readiness
        // immediately ready forever; an async timeout cannot preempt that loop.
        for _ in 0..65 {
            if !slot.can_send() {
                break;
            }
            slot.socket.writable().await?;
            attempt_send(slot, deadline, &control);
        }
        if slot.can_send() {
            return Err(io::Error::other(
                "fixture send exceeded sixty-five readiness decisions",
            ));
        }
        if slot.sent() && !(1..=64).contains(&slot.send_attempts) {
            return Err(io::Error::other(
                "confirmed send lacks a bounded actual attempt count",
            ));
        }
        if !slot.sent() || !matches!(&slot.phase, Phase::Pending(_)) {
            return Err(
                match slot
                    .terminal()
                    .and_then(TerminalOutcome::io_cause)
                    .and_then(IoCause::native_code)
                {
                    Some(code) => io::Error::from_raw_os_error(code),
                    None => io::Error::other("fixture query did not become pending"),
                },
            );
        }
        let mut query = [0_u8; RECEIVE_BYTES];
        let (length, source) = peer.recv_from(&mut query).await?;
        if length != PACKET_BYTES || source != slot.local || query[..length] != slot.packet {
            return Err(io::Error::other(
                "fixture peer observed an unexpected query",
            ));
        }
        Ok(query)
    })
    .await??)
}

/// Drive the actual unmanaged send with a fixed pre-send bracket and a real peer.
/// The lower reading stays before the deadline in every case. The completion
/// reading stays after it, so a legal send must retain that late historical fact.
///
/// # Errors
/// Preserve fixture socket, readiness, checked coordinate and receive failures.
///
/// # Panics
/// Fail if emission, retained captures, accounting or the checkpoint differ.
fn check_unmanaged_send_cutoff(upper_position: Ordering) -> Result<(), Box<dyn Error>> {
    use crate::source_policy::observations::{ReadCount, SendReads};

    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    runtime.block_on(async {
        let Fixture {
            prepared: [prepared, _],
            peers: [peer, _],
        } = fixture()?;
        let mut slot: LiveSlot = live_slot(prepared)?;
        let (_owner, control): (watch::Sender<Control>, watch::Receiver<Control>) =
            watch::channel(Control {
                stop: false,
                epoch: 0,
            });
        tokio::time::timeout(IO_LIMIT, slot.socket.writable()).await??;

        let tick: Duration = Duration::from_nanos(100);
        let lower: Instant = Instant::now();
        let deadline: Instant = lower
            .checked_add(tick * 2)
            .ok_or_else(|| io::Error::other("fixture send cutoff unavailable"))?;
        let upper: Instant = match upper_position {
            Ordering::Less => deadline.checked_sub(tick),
            Ordering::Equal => Some(deadline),
            Ordering::Greater => deadline.checked_add(tick),
        }
        .ok_or_else(|| io::Error::other("fixture pre-send upper coordinate unavailable"))?;
        let returned: Instant = deadline
            .checked_add(tick * 4)
            .ok_or_else(|| io::Error::other("fixture send return coordinate unavailable"))?;
        let before: SoftwareClock = SoftwareClock {
            mono: lower,
            utc: SystemTime::UNIX_EPOCH,
            mono_after: upper,
        };
        let after: SoftwareClock = SoftwareClock {
            mono: returned,
            utc: before
                .utc
                .checked_add(tick * 4)
                .ok_or_else(|| io::Error::other("fixture send return wall reading unavailable"))?,
            mono_after: returned,
        };
        let (captures, read_count): (SendReads, ReadCount) = SendReads::fixed(before, after);
        let checkpoint: Control = attempt_send_observing(&mut slot, deadline, &control, captures);
        assert!(!checkpoint.stop);
        assert_eq!(checkpoint.epoch, 0);
        assert_eq!(
            (slot.send_attempts, slot.received, slot.rejected),
            (1, 0, 0)
        );

        let mut packet: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
        if upper_position == Ordering::Less {
            let peer: UdpSocket = UdpSocket::from_std(peer)?;
            let (length, source): (usize, SocketAddr) =
                tokio::time::timeout(IO_LIMIT, peer.recv_from(&mut packet)).await??;
            assert!(slot.sent());
            assert_eq!(read_count.reads(), 2);
            assert_eq!(length, 48);
            assert_eq!(source, slot.local);
            assert_eq!(packet[..length], slot.packet);
            let Phase::Pending(bracket) = &slot.phase else {
                return Err(io::Error::other("successful send lost its pending bracket").into());
            };
            assert_eq!(bracket.before.software().mono, lower);
            assert_eq!(bracket.before.software().mono_after, upper);
            assert_eq!(bracket.before.software().utc, before.utc);
            assert_eq!(bracket.after.software().mono, returned);
            assert_eq!(bracket.after.software().mono_after, returned);
            assert_eq!(bracket.after.software().utc, after.utc);
            assert!(bracket.after.software().mono > deadline);
        } else {
            let received: io::Result<(usize, SocketAddr)> = peer.recv_from(&mut packet);
            if let Ok((length, origin)) = &received {
                assert_eq!(*length, 48);
                assert_eq!(*origin, slot.local);
                assert_eq!(packet[..*length], slot.packet);
            }
            assert!(
                matches!(&received, Err(error) if error.kind() == io::ErrorKind::WouldBlock),
                "closed send cutoff allowed a loopback payload: {received:?}"
            );
            assert!(!slot.sent());
            assert_eq!(read_count.reads(), 1);
            assert!(matches!(slot.terminal(), Some(TerminalOutcome::Timeout)));
        }
        Ok(())
    })
}

/// Preserve the original capture and later return of an admitted UDP send.
///
/// # Errors
/// Preserve fixture setup, timing-coordinate and loopback I/O failures.
#[test]
fn unmanaged_send_bracket_before_deadline_retains_late_return() -> Result<(), Box<dyn Error>> {
    check_unmanaged_send_cutoff(Ordering::Less)
}

/// Refuse at the inclusive cutoff before any UDP emission.
///
/// # Errors
/// Preserve fixture setup, timing-coordinate and loopback I/O failures.
#[test]
fn unmanaged_send_bracket_at_deadline_refuses_without_emission() -> Result<(), Box<dyn Error>> {
    check_unmanaged_send_cutoff(Ordering::Equal)
}

/// Refuse when the completed pre-send capture is beyond the cutoff.
///
/// # Errors
/// Preserve fixture setup, timing-coordinate and loopback I/O failures.
#[test]
fn unmanaged_send_bracket_after_deadline_refuses_without_emission() -> Result<(), Box<dyn Error>> {
    check_unmanaged_send_cutoff(Ordering::Greater)
}

/// Independent pre-send cases relative to the actual registered socket.
#[derive(Clone, Copy)]
pub(super) enum SendRegistration {
    /// The leading reading is exactly the first legal instant.
    At,
    /// Both readings follow registration.
    Later,
    /// The bracket starts too early and also reaches the exclusive cutoff.
    Expired,
    /// The trailing reading reaches registration but the leading one does not.
    Early,
}

impl SendRegistration {
    /// Exercise both healthy neighbors and expiry precedence before early refusal.
    pub(super) const CASES: [Self; 4] = [Self::At, Self::Later, Self::Expired, Self::Early];

    /// Model ordered captures without changing the socket or its lifetime.
    /// # Errors
    /// Preserve an unavailable neighboring monotonic coordinate.
    pub(super) fn captures(
        self,
        registered: Instant,
        deadline: Instant,
    ) -> io::Result<(SoftwareClock, SoftwareClock)> {
        let tick: Duration = Duration::from_nanos(1);
        let earlier: Instant = registered
            .checked_sub(tick)
            .ok_or_else(|| io::Error::other("registration predecessor unavailable"))?;
        let later: Instant = registered
            .checked_add(tick)
            .ok_or_else(|| io::Error::other("registration successor unavailable"))?;
        let (lower, upper): (Instant, Instant) = match self {
            Self::At => (registered, registered),
            Self::Later => (later, later),
            Self::Expired => (earlier, deadline),
            Self::Early => (earlier, registered),
        };
        let before: SoftwareClock = SoftwareClock {
            mono: lower,
            utc: SystemTime::UNIX_EPOCH,
            mono_after: upper,
        };
        let after: SoftwareClock = SoftwareClock {
            mono: upper,
            ..before
        };
        Ok((before, after))
    }

    /// Only the legal brackets should reach the socket and debit a managed policy.
    #[must_use]
    pub(super) fn permits_send(self) -> bool {
        matches!(self, Self::At | Self::Later)
    }

    /// Consume one tested slot and its real peer, checking the call and wire separately.
    /// # Errors
    /// Preserve bounded I/O, socket conversion and terminal report failures.
    /// # Panics
    /// Reject an unexpected packet, read count, disposition or refusal diagnosis.
    pub(super) async fn check(
        self,
        slot: LiveSlot,
        peer: UdpSocket,
        reads: usize,
    ) -> Result<(), Box<dyn Error>> {
        let mut bytes: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
        assert_eq!((slot.received, slot.rejected), (0, 0));
        if self.permits_send() {
            assert!(matches!(slot.phase, Phase::Pending(_)));
            assert!(slot.send_api_invoked);
            assert_eq!(reads, 2);
            let (length, source): (usize, SocketAddr) =
                tokio::time::timeout(IO_LIMIT, peer.recv_from(&mut bytes)).await??;
            assert_eq!((length, source), (PACKET_BYTES, slot.local));
            assert!(bytes[..length] == slot.packet);
        }
        let native: StdSocket = peer.into_std()?;
        assert!(
            matches!(native.recv_from(&mut bytes), Err(error) if error.kind() == io::ErrorKind::WouldBlock),
            "unexpected loopback packet at registration boundary"
        );
        let (status, refusal): (Status, Option<MeasurementRefusal>) = match self {
            Self::At | Self::Later => return Ok(()),
            Self::Expired => (Status::Timeout, None),
            Self::Early => (Status::Io, Some(MeasurementRefusal::CaptureOrder)),
        };
        assert_eq!(reads, 1);
        let report: SlotReport = slot.into_report(0)?;
        assert_eq!(report.send_disposition(), SendDisposition::NotInvoked);
        assert_eq!(report.status(), status);
        assert_eq!(report.capture_refusal(), refusal);
        assert!(report.io_cause().is_none() && report.facts().is_none());
        Ok(())
    }
}

/// Check the registration and cutoff bounds, including a lower reading at the
/// cutoff even if the second reading regresses behind it.
/// # Errors
/// Preserve runtime, socket, readiness and modeled coordinate failure.
/// # Panics
/// Fail if peer traffic, capture counts, retirement or readiness charges differ.
#[test]
fn unmanaged_send_cutoff_uses_both_clock_readings() -> Result<(), Box<dyn Error>> {
    use crate::source_policy::observations::{ReadCount, SendReads};

    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    runtime.block_on(async {
        let Fixture {
            prepared: [prepared, _],
            peers: [peer, _],
        } = fixture()?;
        let mut slot: LiveSlot = live_slot(prepared)?;
        let (_owner, control): (watch::Sender<Control>, watch::Receiver<Control>) =
            watch::channel(Control { stop: false, epoch: 0 });
        tokio::time::timeout(IO_LIMIT, slot.socket.writable()).await??;

        let deadline: Instant = Instant::now();
        let earlier: Instant = deadline
            .checked_sub(Duration::from_nanos(1))
            .ok_or_else(|| io::Error::other("fixture cutoff predecessor unavailable"))?;
        let before: SoftwareClock = SoftwareClock {
            mono: deadline,
            utc: SystemTime::UNIX_EPOCH,
            mono_after: earlier,
        };
        let after: SoftwareClock = SoftwareClock { mono_after: deadline, ..before };
        let (captures, count): (SendReads, ReadCount) = SendReads::fixed_raw(before, after);
        let checkpoint: Control = attempt_send_observing(&mut slot, deadline, &control, captures);
        let mut bytes: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
        assert!(
            matches!(peer.recv_from(&mut bytes), Err(error) if error.kind() == io::ErrorKind::WouldBlock),
            "a pre-send reading at expiry allowed an unmanaged loopback packet"
        );
        assert!(!checkpoint.stop);
        assert_eq!(checkpoint.epoch, 0);
        assert_eq!(count.reads(), 1);
        assert!(!slot.sent());
        assert_eq!((slot.send_attempts, slot.received, slot.rejected), (1, 0, 0));
        assert!(matches!(slot.terminal(), Some(TerminalOutcome::Timeout)));
        for case in SendRegistration::CASES {
            let Fixture {
                prepared: [prepared, _],
                peers: [peer, _],
            } = fixture()?;
            let mut slot: LiveSlot = live_slot(prepared)?;
            let deadline: Instant = slot
                .registered_at
                .checked_add(MAX_TIMEOUT)
                .ok_or_else(|| io::Error::other("fixture deadline overflow"))?;
            let (before, after): (SoftwareClock, SoftwareClock) =
                case.captures(slot.registered_at, deadline)?;
            let (captures, count): (SendReads, ReadCount) = SendReads::fixed(before, after);
            tokio::time::timeout(IO_LIMIT, slot.socket.writable()).await??;
            let checkpoint: Control =
                attempt_send_observing(&mut slot, deadline, &control, captures);
            assert!(!checkpoint.stop);
            assert_eq!(checkpoint.epoch, 0);
            assert_eq!(slot.send_attempts, 1);
            case.check(slot, UdpSocket::from_std(peer)?, count.reads())
                .await?;
        }
        Ok(())
    })
}

/// Send a literal peer response and retain observations from its actual native read.
/// `request` is the previously observed immutable query; no new query is sent.
///
/// # Errors
/// Preserve the bounded response send/read failures or an anomalous send length.
async fn response(
    slot: &LiveSlot,
    peer: &UdpSocket,
    request: &[u8; RECEIVE_BYTES],
    stratum: u8,
    wrong_origin: bool,
) -> Result<Received, Box<dyn Error>> {
    let mut packet = [0_u8; PACKET_BYTES];
    packet[0] = 0x24; // LI=0, VN=4, server mode.
    packet[1] = stratum;
    packet[12..16].copy_from_slice(&[1, 2, 3, 4]);
    packet[24..32].copy_from_slice(&request[40..48]);
    if wrong_origin {
        packet[24] ^= 1;
    }
    packet[32..40].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    packet[40..48].copy_from_slice(&[9, 10, 11, 12, 13, 14, 15, 16]);
    response_packet(slot, peer, &packet).await
}

/// Send one complete literal header and retain its actual socket-read observations.
/// The caller owns the exact packet contents; this helper does not repair them.
///
/// # Errors
/// Preserve bounded send/read failures and reject an incomplete native send.
async fn response_packet(
    slot: &LiveSlot,
    peer: &UdpSocket,
    packet: &[u8; PACKET_BYTES],
) -> Result<Received, Box<dyn Error>> {
    Ok(tokio::time::timeout(IO_LIMIT, async {
        let mut bytes = [0_u8; RECEIVE_BYTES];
        if peer.send_to(packet, slot.local).await? != PACKET_BYTES {
            return Err(io::Error::other("fixture reply was not fully sent"));
        }
        let (length, source) = slot.socket.recv_from(&mut bytes).await?;
        let read = SoftwareClock::capture();
        Ok(Received {
            bytes,
            length,
            source,
            read,
        })
    })
    .await??)
}

/// Send exactly one real query and return its first real literal response.
///
/// # Errors
/// Preserve actual query/response I/O and finite fixture timeout failures.
async fn receive_reply(
    slot: &mut LiveSlot,
    peer: &UdpSocket,
    deadline: Instant,
    stratum: u8,
    wrong_origin: bool,
) -> Result<(Received, [u8; RECEIVE_BYTES]), Box<dyn Error>> {
    let query = send_query(slot, peer, deadline).await?;
    Ok((
        response(slot, peer, &query, stratum, wrong_origin).await?,
        query,
    ))
}

/// Check only the selected slot's coupled outcome and independent rejection history.
///
/// # Errors
/// Reject a missing terminal result instead of assuming a manufactured success.
///
/// # Panics
/// Fail if status, payload or receive/rejection history differs from the case.
fn check_target(slot: &LiveSlot, guard: Guard, expected: Status) -> Result<(), Box<dyn Error>> {
    let target = slot
        .terminal()
        .ok_or_else(|| io::Error::other("target outcome absent"))?;
    assert_eq!(target.status(), expected);
    assert_eq!(
        slot.received,
        if matches!(guard, Guard::RejectedThenHeader) {
            2
        } else {
            1
        }
    );
    assert_eq!(
        slot.rejected,
        u16::from(!matches!(guard, Guard::Future | Guard::Control))
    );
    assert_eq!(
        target.stratum(),
        matches!(guard, Guard::Future | Guard::RejectedThenHeader).then_some(1)
    );
    assert_eq!(
        target.facts().is_some(),
        matches!(guard, Guard::Future | Guard::RejectedThenHeader)
    );
    assert_eq!(
        target.control_code(),
        matches!(guard, Guard::Control).then_some(0x0102_0304)
    );
    assert!(target.io_cause().is_none());
    assert_eq!(
        slot.last_rejection,
        matches!(guard, Guard::RejectedThenHeader).then_some(Rejection::Origin)
    );
    Ok(())
}

/// Check the target outcome and the neighbor's saved native/software observations.
/// This helper only borrows the owner; it performs no I/O or state transition.
///
/// # Errors
/// Return the fixed missing-facts failure if the committed facts disappeared.
///
/// # Panics
/// Fail if the target bypasses its guard or the neighbor's terminal status,
/// counters, send state, causes, clocks, processing time or literal bits changed.
fn check_outcomes(
    slots: &[LiveSlot; 2],
    guard: Guard,
    expected: Status,
    received_read: Instant,
    before: &TransportFacts,
    attempts: u16,
) -> Result<(), Box<dyn Error>> {
    check_target(&slots[0], guard, expected)?;
    let slot = &slots[1];
    let outcome = slot
        .terminal()
        .ok_or_else(|| io::Error::other("neighbor outcome absent"))?;
    assert_eq!(outcome.status(), Status::Header);
    assert_eq!(
        (slot.received, slot.rejected, outcome.stratum()),
        (1, 0, Some(1))
    );
    let facts = outcome
        .facts()
        .ok_or_else(|| io::Error::other("neighbor facts lost"))?;
    assert_eq!(facts.processing, before.processing);
    assert_eq!(
        [
            (facts.send_before.mono, facts.send_before.utc),
            (facts.send_after.mono, facts.send_after.utc),
            (facts.read_return.mono, facts.read_return.utc),
        ],
        [
            (before.send_before.mono, before.send_before.utc),
            (before.send_after.mono, before.send_after.utc),
            (before.read_return.mono, before.read_return.utc),
        ]
    );
    assert!(slot.sent());
    assert_eq!(slot.send_attempts, attempts);
    assert!(outcome.control_code().is_none());
    assert!(outcome.io_cause().is_none());
    assert!(slot.last_rejection.is_none());
    assert_eq!(facts.read_return.mono, received_read);
    assert_eq!(facts.peer_receive_bits, before.peer_receive_bits);
    assert_eq!(facts.peer_transmit_bits, before.peer_transmit_bits);
    assert_eq!(facts.peer_receive_bits, 0x0102_0304_0506_0708);
    assert_eq!(facts.peer_transmit_bits, 0x090a_0b0c_0d0e_0f10);
    Ok(())
}

/// Copy every immutable observation from an actual committed header for comparison.
///
/// # Errors
/// Return the fixed missing-header failure; never invent replacement facts.
fn snapshot_facts(slot: &LiveSlot) -> Result<TransportFacts, Box<dyn Error>> {
    let facts = slot
        .terminal()
        .and_then(TerminalOutcome::facts)
        .ok_or_else(|| io::Error::other("neighbor facts absent"))?;
    Ok(TransportFacts {
        source_context: facts.source_context.clone(),
        send_before: facts.send_before,
        send_after: facts.send_after,
        read_return: facts.read_return,
        #[cfg(windows)]
        native_clock: facts.native_clock,
        processing: facts.processing,
        peer_receive_bits: facts.peer_receive_bits,
        peer_transmit_bits: facts.peer_transmit_bits,
        header: facts.header,
        peer: facts.peer,
        local: facts.local,
        identity: Arc::clone(&facts.identity),
        run_context: Arc::clone(&facts.run_context),
        measurement: facts.measurement,
        profile: facts.profile,
    })
}

/// Apply a guard to a valid stored read after committing its healthy neighbor.
/// Return the neighbor's earlier saved observations for public projection checks.
///
/// # Errors
/// Preserve bounded fixture I/O, checked-deadline, wire-setup, generation or missing-fact failure.
///
/// # Panics
/// Fail if current context is bypassed or historical neighbor facts change.
async fn check_guard(
    guard: Guard,
    slots: &mut [LiveSlot; 2],
    peers: &[UdpSocket; 2],
    send_deadline: Instant,
) -> Result<TransportFacts, Box<dyn Error>> {
    let (neighbor, _) = receive_reply(&mut slots[1], &peers[1], send_deadline, 1, false).await?;
    let mut buffers = [[0_u8; RECEIVE_BYTES], neighbor.bytes];
    let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let future = Instant::now()
        .checked_add(MAX_TIMEOUT)
        .ok_or_else(|| io::Error::other("fixture deadline overflow"))?;
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let control = ControlHandle { sender };
    let mut control_open = true;
    handle_wake(
        slots,
        &mut receiver,
        &mut control_open,
        neighbor.wake(1),
        &buffers,
        limits,
        future,
    );
    assert_eq!(
        slots[1].terminal().map(TerminalOutcome::status),
        Some(Status::Header)
    );
    let neighbor_snapshot = snapshot_facts(&slots[1])?;
    let neighbor_attempts = slots[1].send_attempts;
    // The serialized owner handles this read before selecting another one.
    let stratum = u8::from(!matches!(guard, Guard::Control));
    let (mut first, query) = receive_reply(
        &mut slots[0],
        &peers[0],
        send_deadline,
        stratum,
        matches!(guard, Guard::RejectedThenHeader),
    )
    .await?;
    buffers[0] = first.bytes;
    if matches!(guard, Guard::RejectedThenHeader) {
        handle_wake(
            slots,
            &mut receiver,
            &mut control_open,
            first.wake(0),
            &buffers,
            limits,
            future,
        );
        assert!(matches!(&slots[0].phase, Phase::Pending(_)));
        assert_eq!(slots[0].last_rejection, Some(Rejection::Origin));
        assert_eq!((slots[0].received, slots[0].rejected), (1, 1));
        first = response(&slots[0], &peers[0], &query, 1, false).await?;
        buffers[0] = first.bytes;
    }
    assert!(
        stage_reply(
            &slots[0],
            &first.bytes[..first.length],
            first.source,
            ApplicationClockCapture::software_only(first.read),
            limits
        )
        .is_ok()
    );
    let (deadline, expected) = match guard {
        Guard::Expired => {
            let deadline = Instant::now();
            assert!(first.read.mono < deadline);
            (deadline, Status::Timeout)
        }
        Guard::Future | Guard::RejectedThenHeader => (future, Status::Header),
        Guard::Control => (future, Status::Control),
        Guard::Stop => {
            control.stop();
            (future, Status::Stopped)
        }
        Guard::Invalidate => {
            control.invalidate()?;
            (future, Status::Stale)
        }
    };
    handle_wake(
        slots,
        &mut receiver,
        &mut control_open,
        first.wake(0),
        &buffers,
        limits,
        deadline,
    );
    check_outcomes(
        slots,
        guard,
        expected,
        neighbor.read.mono,
        &neighbor_snapshot,
        neighbor_attempts,
    )?;
    Ok(neighbor_snapshot)
}

/// The control or time observation selected at the final reply boundary.
#[derive(Clone, Copy)]
enum FinalReplyControl {
    /// Retire the selected reply only at the final watch guard.
    Stop,
    /// Invalidate the selected reply only at the final watch guard.
    Invalidate,
    /// Observe only the original deadline crossing at the final guard.
    TimeCutoff,
    /// Preserve a committed historical header after a later stop.
    PostcommitStop,
}

/// Observe the original absolute cutoff from the unguarded fixture handler.
/// # Errors
/// Refuse a fixture that reaches the observer late or outside its I/O bound.
pub(super) fn observe_final_reply_cutoff(deadline: Instant) -> Result<(), PilotError> {
    let mut observed: Instant = Instant::now();
    if observed >= deadline {
        return Err(PilotError::InternalState);
    }
    while observed < deadline {
        let remaining: Duration = deadline
            .checked_duration_since(observed)
            .filter(|duration: &Duration| *duration <= IO_LIMIT)
            .ok_or(PilotError::InternalState)?;
        std::thread::park_timeout(remaining);
        observed = Instant::now();
    }
    Ok(())
}

/// Challenge the original pilot kernel using one actual selected native reply.
/// The other association commits first and remains an unchanged historical neighbor.
/// # Errors
/// Preserve native fixture, receive, wire, generation and original report failures.
/// # Panics
/// Require exactly one receive/rejection charge on final refusal, a committed
/// neighbor with no rejection, and no rewriting of either historical payload.
async fn pilot_final_guard_case(
    prepared: [PreparedSlot; 2],
    peers: [StdSocket; 2],
    action: FinalReplyControl,
) -> Result<(), Box<dyn Error>> {
    let mut slots = live_pair(prepared)?;
    let [first, second] = peers;
    let peers = [UdpSocket::from_std(first)?, UdpSocket::from_std(second)?];
    let deadline = Instant::now()
        .checked_add(MAX_TIMEOUT)
        .ok_or(PilotError::DeadlineOverflow)?;
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let control = ControlHandle { sender };
    let saved_neighbor = commit_neighbor(&mut slots, &peers[1], &mut receiver, deadline).await?;
    let deadline: Instant = if matches!(action, FinalReplyControl::TimeCutoff) {
        Instant::now()
            .checked_add(Duration::from_millis(500))
            .ok_or(PilotError::DeadlineOverflow)?
    } else {
        deadline
    };
    let (datagram, _) = receive_reply(&mut slots[0], &peers[0], deadline, 15, false).await?;
    let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let selected = classify_read_result(
        NativeDatagramPlatform::current(),
        Ok((datagram.length, datagram.source)),
    );
    assert!(charge_selected_datagram(&mut slots[0], &selected));
    assert_eq!((slots[0].received, slots[0].rejected), (1, 0));
    let capture: ApplicationClockCapture = ApplicationClockCapture::software_only(datagram.read);
    #[cfg(windows)]
    let capture: ApplicationClockCapture =
        capture.with_scripted_refusal(Some(windows_platform_native::ClockReadError::After(37)));
    assert!(
        stage_reply(
            &slots[0],
            &datagram.bytes[..datagram.length],
            datagram.source,
            capture,
            limits,
        )
        .is_ok()
    );
    let mut delivery: Result<(), PilotError> = if matches!(action, FinalReplyControl::TimeCutoff) {
        Err(PilotError::InternalState)
    } else {
        Ok(())
    };
    process_reply_observing(
        &mut slots,
        &mut receiver,
        0,
        &ReadDatagram {
            bytes: &datagram.bytes[..datagram.length],
            source: datagram.source,
            read: capture,
        },
        limits,
        deadline,
        (
            source_policy::observations::InstantRead::hardware(),
            || match action {
                FinalReplyControl::Stop => control.stop(),
                FinalReplyControl::Invalidate => delivery = control.invalidate(),
                FinalReplyControl::TimeCutoff => delivery = observe_final_reply_cutoff(deadline),
                FinalReplyControl::PostcommitStop => {}
            },
            || {
                if matches!(action, FinalReplyControl::PostcommitStop) {
                    control.stop();
                }
            },
        ),
    );
    product_ok(
        delivery,
        "final pilot boundary was unavailable before the original cutoff",
    )?;
    let expected = match action {
        FinalReplyControl::Stop => Status::Stopped,
        FinalReplyControl::Invalidate => Status::Stale,
        FinalReplyControl::TimeCutoff => Status::Timeout,
        FinalReplyControl::PostcommitStop => Status::Header,
    };
    let state = latest(&mut receiver);
    check_final_guard_slot(&slots[0], state, expected, action);
    // A subsequent whole-pilot control refresh must preserve both historical
    // outcomes and must not add another charge for this selected reply.
    refresh_owner(&mut slots, &mut receiver, deadline);
    let [first, neighbor] = slots;
    let first = first.into_report(0)?;
    let neighbor = neighbor.into_report(1)?;
    check_final_reply_reports(&first, &neighbor, expected, action, &saved_neighbor)
}

/// Check the selected terminal and control before the historical refresh.
/// # Panics
/// Require the expected final status and exact accounting for one native read.
fn check_final_guard_slot(
    slot: &LiveSlot,
    state: Control,
    expected: Status,
    action: FinalReplyControl,
) {
    assert_eq!(
        state.stop,
        matches!(
            action,
            FinalReplyControl::Stop | FinalReplyControl::PostcommitStop
        )
    );
    assert_eq!(
        state.epoch,
        u64::from(matches!(action, FinalReplyControl::Invalidate))
    );
    assert_eq!(
        slot.terminal().map(TerminalOutcome::status),
        Some(expected),
        "final pilot guard used a processing time from before its original cutoff"
    );
    // A rejected selected reply retains its single original receive charge.
    assert_eq!(
        (slot.received, slot.rejected),
        (
            1,
            u16::from(!matches!(action, FinalReplyControl::PostcommitStop))
        ),
        "final pilot guard must count each selected reply exactly once"
    );
    assert!(slot.last_rejection.is_none());
}

/// A reply staged before expiry can cross the cutoff before acquiring the final guard.
/// # Errors
/// Preserve the actual loopback, checked deadline and returned report failures.
/// # Panics
/// Require one received and rejected reply with unchanged committed neighbor facts.
#[test]
fn pilot_final_guard_time_cutoff_rejects_selected_reply_once() -> Result<(), Box<dyn Error>> {
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let Fixture { prepared, peers }: Fixture = fixture()?;
    runtime.block_on(pilot_final_guard_case(
        prepared,
        peers,
        FinalReplyControl::TimeCutoff,
    ))
}

/// Check the original target/neighbor reports after their owner's control refresh.
/// Both reports and the saved neighbor facts belong to the caller's actual pair;
/// `expected` is that same closed action's previously selected terminal status.
/// This borrow-only observer performs no I/O or owner transition.
/// # Errors
/// Preserve absence of the original neighbor's committed facts.
/// # Panics
/// Require unchanged statuses, exact counters, payload presence and saved facts.
fn check_final_reply_reports(
    first: &SlotReport,
    neighbor: &SlotReport,
    expected: Status,
    action: FinalReplyControl,
    saved_neighbor: &TransportFacts,
) -> Result<(), Box<dyn Error>> {
    assert_eq!(first.status(), expected);
    assert_eq!(
        (first.received(), first.rejected()),
        (
            1,
            u16::from(!matches!(action, FinalReplyControl::PostcommitStop))
        )
    );
    assert_eq!(
        first.facts().is_some(),
        matches!(action, FinalReplyControl::PostcommitStop)
    );
    #[cfg(windows)]
    if let Some(facts) = first.facts() {
        assert!(matches!(
            facts.application_native_clock_captures(),
            [
                Some(_),
                Some(_),
                Some(NativeClockObservation::ReadRefused(
                    windows_platform_native::ClockReadError::After(37),
                ))
            ]
        ));
    }
    assert_eq!((neighbor.received(), neighbor.rejected()), (1, 0));
    assert_eq!(neighbor.status(), Status::Header);
    check_fact_getters(
        neighbor
            .facts()
            .ok_or_else(|| io::Error::other("final-guard neighbor facts lost"))?,
        saved_neighbor,
    );
    Ok(())
}

/// A valid read cannot bypass fresh processing time or current owner requests.
/// Every case first commits the other association as a healthy historical neighbor.
/// Private preparation uses real OS nonces and sockets, without calling public
/// once-per-executable preparation or inventing a pending/send bracket.
///
/// # Errors
/// Preserve entropy, loopback, registration, deadline and bounded fixture I/O failures.
///
/// # Panics
/// Fail if a valid literal packet cannot stage, a fresh guard is bypassed,
/// terminal neighbor facts change, saved read ordering fails, or prepared locals alias.
#[test]
fn processing_uses_fresh_deadline_and_current_control() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    for guard in [
        Guard::Expired,
        Guard::Future,
        Guard::Stop,
        Guard::Invalidate,
        Guard::Control,
        Guard::RejectedThenHeader,
    ] {
        let Fixture { prepared, peers } = fixture()?;
        runtime.block_on(async {
            let [a, b] = prepared;
            let mut slots = live_pair([a, b])?;
            let [a, b] = peers;
            let peers = [UdpSocket::from_std(a)?, UdpSocket::from_std(b)?];
            let send_deadline = Instant::now()
                .checked_add(MAX_TIMEOUT)
                .ok_or_else(|| io::Error::other("fixture deadline overflow"))?;
            let saved_neighbor = check_guard(guard, &mut slots, &peers, send_deadline).await?;
            let locals = [slots[0].local, slots[1].local];
            let [a, b] = slots;
            let first_report = a.into_report(0)?;
            let neighbor_report = b.into_report(1)?;
            assert_eq!(first_report.slot(), 0);
            assert_eq!(first_report.local_endpoint(), locals[0]);
            assert_eq!(neighbor_report.slot(), 1);
            assert_eq!(neighbor_report.local_endpoint(), locals[1]);
            check_report_projection(&first_report, guard)?;
            assert_eq!(neighbor_report.status(), Status::Header);
            assert_eq!(neighbor_report.stratum(), Some(1));
            assert!(neighbor_report.facts().is_some());
            assert!(neighbor_report.control_code().is_none());
            assert!(neighbor_report.io_cause().is_none());
            let facts = neighbor_report
                .facts()
                .ok_or_else(|| io::Error::other("public neighbor facts absent"))?;
            check_fact_getters(facts, &saved_neighbor);
            Ok::<(), Box<dyn Error>>(())
        })?;
    }
    let Fixture { prepared, peers } = fixture()?;
    runtime.block_on(pilot_final_guard_case(
        prepared,
        peers,
        FinalReplyControl::PostcommitStop,
    ))?;
    Ok(())
}

/// A stop delivered only at the final pilot guard rejects its selected reply once.
/// # Errors
/// Preserve real runtime, native fixture, delivery and original report failures.
/// # Panics
/// Require one received/rejected reply and an unchanged committed neighbor.
#[test]
fn pilot_final_guard_stop_rejects_selected_reply_once() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let Fixture { prepared, peers } = fixture()?;
    runtime.block_on(pilot_final_guard_case(
        prepared,
        peers,
        FinalReplyControl::Stop,
    ))
}

/// Invalidation at the final pilot guard rejects its selected reply exactly once.
/// # Errors
/// Preserve real runtime, native fixture, delivery and original report failures.
/// # Panics
/// Require one received/rejected reply and an unchanged committed neighbor.
#[test]
fn pilot_final_guard_invalidation_rejects_selected_reply_once() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let Fixture { prepared, peers } = fixture()?;
    runtime.block_on(pilot_final_guard_case(
        prepared,
        peers,
        FinalReplyControl::Invalidate,
    ))
}

/// Compare public getters with the observations saved before the later control.
/// These actual software/native-read values establish no clock mapping or accuracy.
///
/// # Panics
/// Fail if a getter replaces, swaps or loses its original observation.
fn check_fact_getters(facts: &TransportFacts, saved: &TransportFacts) {
    for (actual, expected) in [
        (facts.send_before(), saved.send_before),
        (facts.send_after(), saved.send_after),
        (facts.read_return(), saved.read_return),
    ] {
        assert_eq!(actual.monotonic(), expected.mono);
        assert_eq!(actual.mono_after, expected.mono_after);
        assert_eq!(actual.utc(), expected.utc);
    }
    #[cfg(windows)]
    assert!(facts.application_native_clock_captures() == saved.native_clock);
    assert_eq!(facts.processing(), saved.processing);
    assert_eq!(facts.peer_receive_bits(), 0x0102_0304_0506_0708);
    assert_eq!(facts.peer_transmit_bits(), 0x090a_0b0c_0d0e_0f10);
    assert_eq!(facts.peer_endpoint(), saved.peer);
    assert_eq!(facts.local_endpoint(), saved.local);
    assert_eq!(facts.experimental_profile(), saved.profile);
    assert!(facts.same_exchange(saved));
    assert_eq!(
        facts.header().leap_indicator(),
        saved.header.leap_indicator()
    );
    assert_eq!(facts.header().version(), saved.header.version());
    assert_eq!(facts.header().mode(), saved.header.mode());
    assert_eq!(facts.header().stratum(), saved.header.stratum());
    assert_eq!(facts.header().poll(), saved.header.poll());
    assert_eq!(facts.header().precision(), saved.header.precision());
    assert_eq!(
        facts.header().root_delay_bits(),
        saved.header.root_delay_bits()
    );
    assert_eq!(
        facts.header().root_dispersion_bits(),
        saved.header.root_dispersion_bits()
    );
    assert_eq!(facts.header().reference_id(), saved.header.reference_id());
    assert_eq!(
        facts.header().reference_timestamp().bits(),
        saved.header.reference_timestamp().bits()
    );
    assert_eq!(
        facts.header().origin_timestamp().bits(),
        saved.header.origin_timestamp().bits()
    );
}

/// Require the unchanged public terminal getters after consuming the native owner.
///
/// # Errors
/// Return a fixed failure when an ordinary result lost its required payload.
///
/// # Panics
/// Fail if status and optional public projections differ from the independent case.
fn check_report_projection(report: &SlotReport, guard: Guard) -> Result<(), Box<dyn Error>> {
    let expected = match guard {
        Guard::Expired => Status::Timeout,
        Guard::Stop => Status::Stopped,
        Guard::Invalidate => Status::Stale,
        Guard::Control => Status::Control,
        Guard::Future | Guard::RejectedThenHeader => Status::Header,
    };
    assert_eq!(report.status(), expected);
    assert!(report.sent());
    assert_eq!(
        report.received(),
        if matches!(guard, Guard::RejectedThenHeader) {
            2
        } else {
            1
        }
    );
    assert_eq!(
        report.rejected(),
        u16::from(!matches!(guard, Guard::Future | Guard::Control))
    );
    assert_eq!(
        report.last_rejection(),
        matches!(guard, Guard::RejectedThenHeader).then_some(Rejection::Origin)
    );
    assert_eq!(
        report.control_code(),
        matches!(guard, Guard::Control).then_some(0x0102_0304)
    );
    assert!(report.io_cause().is_none());
    if expected == Status::Header {
        assert_eq!(report.stratum(), Some(1));
        let facts = report
            .facts()
            .ok_or_else(|| io::Error::other("report header facts absent"))?;
        assert_eq!(facts.peer_receive_bits(), 0x0102_0304_0506_0708);
        assert_eq!(facts.peer_transmit_bits(), 0x090a_0b0c_0d0e_0f10);
    } else {
        assert!(report.stratum().is_none());
        assert!(report.facts().is_none());
    }
    Ok(())
}

/// Distinct synthetic operation failures and an anomalous-send construction control.
/// None claims that the native socket actually produced the injected failure.
#[derive(Clone, Copy)]
enum IoCase {
    /// A failed readiness result before any actual send, retaining a raw code.
    NativeCode,
    /// A failed read after a confirmed real query, without a raw OS code.
    NativeWithoutCode,
    /// The private anomalous-length outcome deliberately has no native cause.
    AnomalousSend,
    /// Reject a reversed modeled application bracket before the quiet sender.
    PreSendCaptureOrder,
}

/// Inject only explicitly synthetic typed failures into genuine active slot inputs.
///
/// # Errors
/// Preserve real send/fixture failures; capture no localized error text in outcomes.
///
/// # Panics
/// Fail if a reversed capture changes the control checkpoint, reaches the sender,
/// produces an unexpected peer read result, or changes the readiness debit.
async fn inject_io_case(
    slots: &mut [LiveSlot; 2],
    peer: &UdpSocket,
    case: IoCase,
    deadline: Instant,
) -> Result<io::ErrorKind, Box<dyn Error>> {
    let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let _sender = sender;
    let mut control_open = true;
    let buffers = [[0_u8; RECEIVE_BYTES]; 2];
    let expected_kind = io::Error::from_raw_os_error(5).kind();
    match case {
        IoCase::NativeCode => handle_wake(
            slots,
            &mut receiver,
            &mut control_open,
            Wake::Writable {
                slot: 0,
                result: Err(io::Error::from_raw_os_error(5)),
            },
            &buffers,
            limits,
            deadline,
        ),
        IoCase::NativeWithoutCode => {
            let _query = send_query(&mut slots[0], peer, deadline).await?;
            handle_wake(
                slots,
                &mut receiver,
                &mut control_open,
                Wake::Read {
                    slot: 0,
                    result: classify_read_result(
                        NativeDatagramPlatform::current(),
                        Err(io::Error::other("synthetic read failure")),
                    ),
                    read: ApplicationClockCapture::software_only(SoftwareClock::capture()),
                },
                &buffers,
                limits,
                deadline,
            );
        }
        IoCase::AnomalousSend => slots[0].finish(TerminalOutcome::Io(IoOutcome::ShortSend)),
        IoCase::PreSendCaptureOrder => {
            use crate::source_policy::observations::{ReadCount, SendReads};

            let lower: Instant =
                deadline
                    .checked_sub(Duration::from_nanos(1))
                    .ok_or_else(|| {
                        io::Error::other("fixture capture cutoff predecessor unavailable")
                    })?;
            let earlier: Instant = lower.checked_sub(Duration::from_nanos(1)).ok_or_else(|| {
                io::Error::other("fixture reversed capture predecessor unavailable")
            })?;
            let before: SoftwareClock = SoftwareClock {
                mono: lower,
                utc: SystemTime::UNIX_EPOCH,
                mono_after: earlier,
            };
            let after: SoftwareClock = SoftwareClock {
                mono_after: lower,
                ..before
            };
            let (captures, count): (SendReads, ReadCount) = SendReads::fixed_raw(before, after);
            tokio::time::timeout(IO_LIMIT, slots[0].socket.writable()).await??;
            let observed: Control =
                attempt_send_observing(&mut slots[0], deadline, &receiver, captures);
            assert!(!observed.stop && observed.epoch == 0);
            let mut bytes: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
            assert!(
                matches!(peer.try_recv_from(&mut bytes), Err(error) if error.kind() == io::ErrorKind::WouldBlock),
                "wholly pre-cutoff inverted capture allowed an unmanaged packet"
            );
            assert_eq!(
                count.reads(),
                1,
                "inverted capture entered the unmanaged sender"
            );
            assert_eq!(slots[0].send_attempts, 1);
        }
    }
    Ok(expected_kind)
}

/// Require exact public I/O/cause projections and the independently retained send flag.
///
/// # Errors
/// Reject a lost captured cause, including a cause whose raw platform code is absent.
///
/// # Panics
/// Fail if terminal history, payload exclusions or neighboring retirement changed.
fn check_io_report(
    report: &SlotReport,
    neighbor: &SlotReport,
    case: IoCase,
    expected_kind: io::ErrorKind,
) -> Result<(), Box<dyn Error>> {
    assert_eq!(report.status(), Status::Io);
    assert_eq!(report.sent(), matches!(case, IoCase::NativeWithoutCode));
    assert_eq!(
        report.send_disposition(),
        if matches!(case, IoCase::NativeWithoutCode) {
            SendDisposition::ConfirmedComplete
        } else {
            SendDisposition::NotInvoked
        },
        "a readiness or pre-send capture failure must not claim a native send call"
    );
    assert_eq!((report.received(), report.rejected()), (0, 0));
    assert!(
        report.stratum().is_none() && report.facts().is_none() && report.control_code().is_none()
    );
    assert!(report.last_rejection().is_none());
    assert_eq!(
        report.capture_refusal(),
        match case {
            IoCase::PreSendCaptureOrder => Some(MeasurementRefusal::CaptureOrder),
            _ => None,
        }
    );
    match case {
        IoCase::NativeCode => {
            let captured_error = report
                .io_cause()
                .ok_or_else(|| io::Error::other("coded cause lost"))?;
            assert_eq!(captured_error.native_code(), Some(5));
            assert_eq!(captured_error.kind(), expected_kind);
        }
        IoCase::NativeWithoutCode => {
            let captured_error = report
                .io_cause()
                .ok_or_else(|| io::Error::other("uncoded cause lost"))?;
            assert_eq!(captured_error.native_code(), None);
            assert_eq!(captured_error.kind(), io::ErrorKind::Other);
        }
        IoCase::AnomalousSend | IoCase::PreSendCaptureOrder => assert!(report.io_cause().is_none()),
    }
    assert_eq!(neighbor.status(), Status::Stopped);
    assert!(!neighbor.sent());
    assert_eq!(neighbor.send_disposition(), SendDisposition::NotInvoked);
    assert!(
        neighbor.stratum().is_none()
            && neighbor.facts().is_none()
            && neighbor.control_code().is_none()
            && neighbor.io_cause().is_none()
    );
    Ok(())
}

/// Observe coupled I/O projections and one-way history before/after actual sending.
/// A short UDP send is not induced; that variant is a typed construction control.
///
/// # Errors
/// Preserve actual fixture setup/send/registration failures and absent terminal state.
///
/// # Panics
/// Fail if cause absence is confused with no cause, sent history changes, or
/// later retirement overwrites the terminal I/O outcome or its public projections.
#[test]
fn terminal_io_causes_and_send_history_remain_distinct() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    for case in [
        IoCase::NativeCode,
        IoCase::NativeWithoutCode,
        IoCase::AnomalousSend,
        IoCase::PreSendCaptureOrder,
    ] {
        let Fixture { prepared, peers } = fixture()?;
        runtime.block_on(async {
            let [a, b] = prepared;
            let mut slots = live_pair([a, b])?;
            let [a, b] = peers;
            let peers = [UdpSocket::from_std(a)?, UdpSocket::from_std(b)?];
            let deadline = Instant::now()
                .checked_add(MAX_TIMEOUT)
                .ok_or_else(|| io::Error::other("fixture deadline overflow"))?;
            let expected_kind = inject_io_case(&mut slots, &peers[0], case, deadline).await?;
            let outcome = slots[0]
                .terminal()
                .ok_or_else(|| io::Error::other("I/O outcome absent"))?;
            assert!(match case {
                IoCase::NativeCode | IoCase::NativeWithoutCode =>
                    matches!(outcome, TerminalOutcome::Io(IoOutcome::Native(_))),
                IoCase::AnomalousSend =>
                    matches!(outcome, TerminalOutcome::Io(IoOutcome::ShortSend)),
                IoCase::PreSendCaptureOrder =>
                    matches!(outcome, TerminalOutcome::Io(IoOutcome::PreSendCaptureOrder)),
            });
            retire_for_control(
                &mut slots,
                Control {
                    stop: true,
                    epoch: 0,
                },
            );
            slots[0].expire();
            let [a, b] = slots;
            let report = a.into_report(0)?;
            let neighbor = b.into_report(1)?;
            check_io_report(&report, &neighbor, case, expected_kind)?;
            Ok::<(), Box<dyn Error>>(())
        })?;
    }
    Ok(())
}

/// Direct construction rejects invalid scope/flow and exact timeout neighbors.
/// No entropy, sockets or runtime are needed for this public admission path.
///
/// # Errors
/// Preserve unexpected construction failures for the independently valid neighbors.
///
/// # Panics
/// Fail if raw invalid endpoints/timeouts bypass construction or valid values change.
#[test]
fn configuration_enforces_endpoint_and_timeout_boundaries() -> Result<(), Box<dyn Error>> {
    let peers = [
        SocketAddr::from(([127, 0, 0, 1], 41001)),
        SocketAddr::from(([127, 0, 0, 1], 41002)),
    ];
    for timeout in [Duration::from_nanos(1), Duration::from_secs(30)] {
        let admitted = Config::new(peers, timeout)?;
        assert_eq!(admitted.peers, peers);
        assert_eq!(admitted.timeout, timeout);
    }
    for timeout in [Duration::ZERO, Duration::new(30, 1)] {
        assert!(matches!(
            Config::new(peers, timeout),
            Err(PilotError::InvalidTimeout)
        ));
    }
    assert!(matches!(
        Config::new([peers[0], peers[0]], Duration::from_secs(1)),
        Err(PilotError::DuplicatePeer)
    ));
    for bad in [
        SocketAddr::from(([192, 0, 2, 1], 41003)),
        SocketAddr::from(([127, 0, 0, 1], 0)),
    ] {
        for position in 0..2 {
            let mut input = peers;
            input[position] = bad;
            assert!(matches!(
                Config::new(input, Duration::from_secs(1)),
                Err(PilotError::InvalidPeer)
            ));
        }
    }
    let v6 = [
        SocketAddr::from(std::net::SocketAddrV6::new(
            Ipv6Addr::LOCALHOST,
            41001,
            0,
            0,
        )),
        SocketAddr::from(std::net::SocketAddrV6::new(
            Ipv6Addr::LOCALHOST,
            41002,
            0,
            0,
        )),
    ];
    assert_eq!(Config::new(v6, Duration::from_secs(1))?.peers, v6);
    for bad in [
        SocketAddr::from(std::net::SocketAddrV6::new(
            Ipv6Addr::LOCALHOST,
            41003,
            0,
            1,
        )),
        SocketAddr::from(std::net::SocketAddrV6::new(
            Ipv6Addr::LOCALHOST,
            41003,
            1,
            0,
        )),
    ] {
        for position in 0..2 {
            let mut input = v6;
            input[position] = bad;
            assert!(matches!(
                Config::new(input, Duration::from_secs(1)),
                Err(PilotError::InvalidPeer)
            ));
        }
    }
    Ok(())
}

/// Zero control delays and exact thirty-second delays are legal; either excess rejects.
/// Construction itself starts no timer and changes no watch state.
///
/// # Errors
/// Preserve an unexpected rejection of a legal boundary value.
///
/// # Panics
/// Fail if either option loses its value or its exclusive upper neighbor is admitted.
#[test]
fn control_schedule_preserves_legal_zero_and_maximum_delays() -> Result<(), Box<dyn Error>> {
    for (stop, invalidate) in [
        (None, None),
        (Some(Duration::ZERO), None),
        (None, Some(Duration::ZERO)),
        (Some(Duration::from_secs(30)), None),
        (None, Some(Duration::from_secs(30))),
        (Some(Duration::from_secs(30)), Some(Duration::from_secs(30))),
    ] {
        let schedule = ControlSchedule::new(stop, invalidate)?;
        assert_eq!(schedule.stop_after, stop);
        assert_eq!(schedule.invalidate_after, invalidate);
    }
    for (stop, invalidate) in [
        (Some(Duration::new(30, 1)), None),
        (None, Some(Duration::new(30, 1))),
        (Some(Duration::ZERO), Some(Duration::new(30, 1))),
        (Some(Duration::new(30, 1)), Some(Duration::ZERO)),
    ] {
        assert!(matches!(
            ControlSchedule::new(stop, invalidate),
            Err(PilotError::InvalidTimeout)
        ));
    }
    Ok(())
}

/// Real watch delivery is latched across clones; overflow stops without wrapping.
/// The near-maximum initial epoch is a private representation fixture, not a claim
/// that the test delivered nearly 2^64 prior invalidations or acknowledged cleanup.
///
/// # Errors
/// Preserve an unexpected failure of a legal generation increment.
///
/// # Panics
/// Fail if delivery loses a stop, mutates an already stopped epoch or wraps it.
#[test]
fn watch_controls_latch_stop_and_reject_generation_wrap() -> Result<(), Box<dyn Error>> {
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let handle = ControlHandle { sender };
    let cloned = handle.clone();
    handle.invalidate()?;
    let state = latest(&mut receiver);
    assert_eq!((state.stop, state.epoch), (false, 1));
    cloned.stop();
    handle.invalidate()?;
    handle.stop();
    let state = latest(&mut receiver);
    assert_eq!((state.stop, state.epoch), (true, 1));

    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: u64::MAX - 1,
    });
    let handle = ControlHandle { sender };
    handle.invalidate()?;
    let state = latest(&mut receiver);
    assert_eq!((state.stop, state.epoch), (false, u64::MAX));
    assert!(matches!(
        handle.invalidate(),
        Err(PilotError::GenerationExhausted)
    ));
    let state = latest(&mut receiver);
    assert_eq!((state.stop, state.epoch), (true, u64::MAX));
    handle.invalidate()?;
    let state = latest(&mut receiver);
    assert_eq!((state.stop, state.epoch), (true, u64::MAX));
    Ok(())
}

/// The synthetic native error contains text that no typed projection may retain.
const REDACTION_SECRET: &str = "test-only secret cookie=must-not-appear\n";

/// Require literal public codes, safe formatting and preserved bounded native fields.
/// This checks a synthetic error representation, not an induced native OS failure.
///
/// # Errors
/// Reject loss of a required captured native category without manufacturing a cause.
///
/// # Panics
/// Fail if public code, optional cause or formatting differs from the fixed contract.
fn check_failure_projection(
    error: PilotError,
    code: &str,
    native: Option<io::ErrorKind>,
) -> Result<(), Box<dyn Error>> {
    let summary = FailureSummary::capture(error);
    assert_eq!(error.as_str(), code);
    assert_eq!(format!("{error}"), code);
    assert_eq!(summary.code(), code);
    if let Some(kind) = native {
        let captured = summary
            .native_cause()
            .ok_or_else(|| io::Error::other("summary cause lost"))?;
        assert_eq!(captured.kind(), kind);
        assert_eq!(captured.native_code(), None);
    } else {
        assert!(summary.native_cause().is_none());
    }
    assert!(!format!("{error:?} {summary:?}").contains(REDACTION_SECRET));
    assert!(error.source().is_none());
    Ok(())
}

/// Typed errors retain safe categories and distinct cleanup summaries, never secret text.
/// Every operation failure here is synthetic; no real bind/runtime fault is claimed.
///
/// # Errors
/// Preserve missing required summary data instead of treating it as successful capture.
///
/// # Panics
/// Fail if codes change, a bounded cause is erased or cleanup summaries are conflated.
#[test]
fn failure_summaries_preserve_fixed_redacted_cause_projections() -> Result<(), Box<dyn Error>> {
    let original = io::Error::new(io::ErrorKind::PermissionDenied, REDACTION_SECRET);
    let cause = IoCause::capture(&original);
    let native = Some(io::ErrorKind::PermissionDenied);
    let cleanup = PilotError::ControlCleanup {
        primary: Some(FailureSummary::capture(PilotError::Bind(cause))),
        stop: Some(FailureSummary::capture(PilotError::ControlTask)),
        invalidate: Some(FailureSummary::capture(PilotError::GenerationExhausted)),
    };
    for (error, code, expected_native) in [
        (PilotError::InvalidPeer, "invalid_peer", None),
        (PilotError::DuplicatePeer, "duplicate_peer", None),
        (PilotError::InvalidTimeout, "invalid_timeout", None),
        (PilotError::Entropy, "entropy_failure", None),
        (PilotError::ZeroToken, "zero_random_token", None),
        (PilotError::DuplicateToken, "duplicate_random_token", None),
        (PilotError::Bind(cause), "bind_io", native),
        (PilotError::Nonblocking(cause), "nonblocking_io", native),
        (PilotError::LocalAddress(cause), "local_address_io", native),
        (PilotError::Registration(cause), "registration_io", native),
        (
            PilotError::DuplicateLocalAddress,
            "duplicate_local_address",
            None,
        ),
        (PilotError::DeadlineOverflow, "deadline_overflow", None),
        (
            PilotError::GenerationExhausted,
            "generation_exhausted",
            None,
        ),
        (PilotError::InternalState, "internal_state", None),
        (PilotError::WireSetup, "wire_setup", None),
        (PilotError::EnteredRuntime, "entered_runtime", None),
        (PilotError::RuntimeBuild(cause), "runtime_build", native),
        (PilotError::ControlTask, "control_task", None),
        (cleanup, "control_cleanup", None),
    ] {
        check_failure_projection(error, code, expected_native)?;
    }
    let PilotError::ControlCleanup {
        primary: Some(primary),
        stop: Some(stop),
        invalidate: Some(invalidate),
    } = cleanup
    else {
        return Err(io::Error::other("cleanup fixture summaries absent").into());
    };
    assert_eq!(
        (primary.code(), stop.code(), invalidate.code()),
        ("bind_io", "control_task", "generation_exhausted")
    );
    assert_eq!(primary.native_cause().map(IoCause::kind), native);
    assert!(stop.native_cause().is_none() && invalidate.native_cause().is_none());
    Ok(())
}

/// Poll the real owner first, then stop it while both timer jobs are live.
/// Neither branch of the join is spawned. Quiet peers leave the owner pending
/// and the caller keeps this current-thread runtime alive through the checks.
/// # Panics
/// Reject missing timers or cleanup that relies on runtime shutdown.
pub(super) fn stop_with_both_timers<T>(
    runtime: &tokio::runtime::Runtime,
    control: &ControlHandle,
    owner: impl Future<Output = T>,
) -> T {
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    let (result, armed): (T, usize) = runtime.block_on(async {
        tokio::join!(biased; owner, async {
            let live: usize = runtime.metrics().num_alive_tasks();
            control.stop();
            live
        })
    });
    assert_eq!(armed, 2);
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    assert_eq!(control.sender.sender_count(), 1);
    let state: Control = *control.sender.borrow();
    assert_eq!((state.stop, state.epoch), (true, 0));
    result
}

/// Immediate actions deliver directly; future jobs are cancelled and reaped without sleeping.
/// This is owned Tokio-task behavior, not Windows native completion or retention evidence.
///
/// # Errors
/// Preserve runtime/setup/deadline or bounded timer-cleanup errors.
///
/// # Panics
/// Fail if immediate actions allocate jobs or a cancelled future changes its watch value.
#[test]
fn owned_timers_deliver_immediate_actions_and_cancel_future_actions() -> Result<(), Box<dyn Error>>
{
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let first: StdSocket = StdSocket::bind("127.0.0.1:0")?;
    let second: StdSocket = StdSocket::bind("127.0.0.1:0")?;
    let config: Config = Config::new([first.local_addr()?, second.local_addr()?], IO_LIMIT)?;
    let (pilot, control): (PreparedPilot, ControlHandle) = prepare(&config)?;
    let schedule: ControlSchedule = ControlSchedule::new(Some(MAX_TIMEOUT), Some(MAX_TIMEOUT))?;
    let retired: RetiredPilot = stop_with_both_timers(
        &runtime,
        &control,
        run_owned(pilot, schedule, Instant::now()),
    )?;
    for slot in &retired.slots {
        assert_eq!(slot.status(), Status::Stopped);
    }
    runtime.block_on(async {
        for action in [TimerAction::Stop, TimerAction::Invalidate] {
            let (sender, mut receiver) = watch::channel(Control {
                stop: false,
                epoch: 0,
            });
            let handle = ControlHandle { sender };
            assert!(start_timer(None, handle.clone(), action)?.is_none());
            let state = latest(&mut receiver);
            assert_eq!((state.stop, state.epoch), (false, 0));
            assert!(start_timer(Some(Instant::now()), handle, action)?.is_none());
            let state = latest(&mut receiver);
            assert_eq!(
                (state.stop, state.epoch),
                if matches!(action, TimerAction::Stop) {
                    (true, 0)
                } else {
                    (false, 1)
                }
            );

            let (sender, mut receiver) = watch::channel(Control {
                stop: false,
                epoch: 0,
            });
            let handle = ControlHandle { sender };
            let later = Instant::now()
                .checked_add(Duration::from_secs(30))
                .ok_or_else(|| io::Error::other("future timer deadline overflow"))?;
            let Some(job) = start_timer(Some(later), handle, action)? else {
                return Err(io::Error::other("future timer has no owned job").into());
            };
            let completion = job.abort_handle();
            tokio::time::timeout(IO_LIMIT, finish_timer(Some(job))).await??;
            assert!(completion.is_finished());
            let state = latest(&mut receiver);
            assert_eq!((state.stop, state.epoch), (false, 0));
        }
        Ok::<(), Box<dyn Error>>(())
    })
}

/// Mutate only literal header fields while retaining the real request/source/read.
/// The deliberately earlier software observation is a synthetic invalid boundary
/// input; it is not described as an actual reversal of the native read clock.
///
/// # Errors
/// Preserve missing pending ownership or an unavailable checked predecessor instant.
///
/// # Panics
/// Fail if an exact rejection category differs or the actual healthy neighbor fails.
fn check_literal_stage_rejections(
    slot: &LiveSlot,
    received: &Received,
    limits: FrameLimits,
) -> Result<(), Box<dyn Error>> {
    for (offset, value, expected) in [
        (0, 0x1c, Rejection::VersionOrMode), // VN=3, server.
        (0, 0x23, Rejection::VersionOrMode), // VN=4, client.
        (0, 0xe4, Rejection::Quality),       // LI=3, VN=4, server.
        (1, 16, Rejection::Quality),
    ] {
        let mut bytes = received.bytes;
        bytes[offset] = value;
        assert!(matches!(
            stage_reply(slot, &bytes[..received.length], received.source, ApplicationClockCapture::software_only(received.read), limits),
            Err(reason) if reason == expected
        ));
    }
    for (start, end) in [(32, 40), (40, 48)] {
        let mut bytes = received.bytes;
        bytes[start..end].fill(0);
        assert!(matches!(
            stage_reply(
                slot,
                &bytes[..received.length],
                received.source,
                ApplicationClockCapture::software_only(received.read),
                limits
            ),
            Err(Rejection::Timestamp)
        ));
    }
    let Phase::Pending(sent) = &slot.phase else {
        return Err(io::Error::other("literal fixture lost actual pending send").into());
    };
    let earlier = sent
        .after
        .software()
        .mono_after
        .checked_sub(Duration::from_nanos(1))
        .ok_or_else(|| io::Error::other("send observation has no checked predecessor"))?;
    assert!(matches!(
        stage_reply(
            slot,
            &received.bytes[..received.length],
            received.source,
            ApplicationClockCapture::software_only(SoftwareClock {
                mono: earlier,
                mono_after: earlier,
                utc: received.read.utc
            }),
            limits
        ),
        Err(Rejection::ReadBeforeSend)
    ));
    // Equality is a synthetic exact boundary using the saved actual send instant;
    // it does not claim the native read actually returned at that instant.
    assert!(
        stage_reply(
            slot,
            &received.bytes[..received.length],
            received.source,
            ApplicationClockCapture::software_only(SoftwareClock {
                mono: sent.after.software().mono_after,
                mono_after: sent.after.software().mono_after,
                utc: received.read.utc
            }),
            limits
        )
        .is_ok()
    );
    assert!(
        stage_reply(
            slot,
            &received.bytes[..received.length],
            received.source,
            ApplicationClockCapture::software_only(received.read),
            limits
        )
        .is_ok()
    );
    assert!(matches!(&slot.phase, Phase::Pending(_)));
    assert_eq!((slot.received, slot.rejected), (0, 0));
    Ok(())
}

/// A genuine pending query/read supplies the valid neighbor for hostile raw fields.
/// Staging invalid copied inputs has no socket effect; only the original actual
/// received datagram is later charged and committed through the real wake handler.
///
/// # Errors
/// Preserve bounded native fixture I/O, registration, parser setup or missing report errors.
///
/// # Panics
/// Fail if any literal rejection changes or it prevents the original healthy commit.
#[test]
fn literal_header_rejections_preserve_the_actual_pending_neighbor() -> Result<(), Box<dyn Error>> {
    let Fixture { prepared, peers } = fixture()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    runtime.block_on(async {
        let [a, b] = prepared;
        let mut slots = live_pair([a, b])?;
        let [peer, _other_peer] = peers;
        let peer = UdpSocket::from_std(peer)?;
        let deadline = Instant::now()
            .checked_add(Duration::from_secs(30))
            .ok_or_else(|| io::Error::other("literal fixture deadline overflow"))?;
        let (datagram, _) = receive_reply(&mut slots[0], &peer, deadline, 1, false).await?;
        let limits = FrameLimits::new(48, 0).map_err(|_| PilotError::WireSetup)?;
        check_literal_stage_rejections(&slots[0], &datagram, limits)?;
        let (sender, mut receiver) = watch::channel(Control {
            stop: false,
            epoch: 0,
        });
        let _sender = sender;
        let mut control_open = true;
        let buffers = [datagram.bytes, [0_u8; RECEIVE_BYTES]];
        handle_wake(
            &mut slots,
            &mut receiver,
            &mut control_open,
            datagram.wake(0),
            &buffers,
            limits,
            deadline,
        );
        let [completed, unsent_neighbor] = slots;
        let report = completed.into_report(0)?;
        check_report_projection(&report, Guard::Future)?;
        assert!(matches!(&unsent_neighbor.phase, Phase::Sending));
        Ok::<(), Box<dyn Error>>(())
    })
}

/// Literal buffers exercise post-RNG admission without claiming an entropy failure.
/// Every successful packet byte is compared with an independently written request.
///
/// # Errors
/// Preserve rejection of the independently valid nonzero distinct halves.
///
/// # Panics
/// Fail if one zero half, equal halves, token placement or other request bytes change.
#[test]
fn entropy_admission_checks_each_half_and_exact_request_bytes() -> Result<(), Box<dyn Error>> {
    let valid = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    for entropy in [
        [0, 0, 0, 0, 0, 0, 0, 0, 9, 10, 11, 12, 13, 14, 15, 16],
        [1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0],
        [0; 16],
    ] {
        assert!(matches!(
            request_packets(&entropy),
            Err(PilotError::ZeroToken)
        ));
    }
    assert!(matches!(
        request_packets(&[1; 16]),
        Err(PilotError::DuplicateToken)
    ));
    let actual = request_packets(&valid)?;
    let mut expected = [[0_u8; 48]; 2];
    expected[0][0] = 0x23;
    expected[1][0] = 0x23;
    expected[0][40..48].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    expected[1][40..48].copy_from_slice(&[9, 10, 11, 12, 13, 14, 15, 16]);
    assert_eq!(actual, expected);
    assert_eq!(
        valid,
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
    );
    Ok(())
}

/// Compare independently specified readbacks against the original bind request.
///
/// # Errors
/// Propagate an unexpected refusal of either allocated loopback endpoint.
///
/// # Panics
/// Fail if refusal can be bypassed or port allocation changes another coordinate.
#[test]
fn local_endpoint_admission_requires_the_original_loopback_bind() -> Result<(), Box<dyn Error>> {
    use std::net::SocketAddrV6;

    let ipv4_request: SocketAddr = SocketAddr::from(([127, 0, 0, 1], 0));
    let ipv4_bound: SocketAddr = SocketAddr::from(([127, 0, 0, 1], 65535));
    let ipv6_request: SocketAddr = SocketAddr::from((Ipv6Addr::LOCALHOST, 0));
    let ipv6_bound: SocketAddr = SocketAddr::from((Ipv6Addr::LOCALHOST, 65535));
    let foreign_request: SocketAddr = SocketAddr::from(([192, 0, 2, 1], 0));
    let foreign_bound: SocketAddr = SocketAddr::from(([192, 0, 2, 1], 65535));
    assert_eq!(
        checked_local_endpoint(ipv4_request, ipv4_bound)?,
        ipv4_bound
    );
    assert_eq!(
        checked_local_endpoint(ipv6_request, ipv6_bound)?,
        ipv6_bound
    );
    let rejected: [(SocketAddr, SocketAddr); 9] = [
        (ipv4_request, SocketAddr::from(([127, 0, 0, 2], 65535))),
        (ipv4_request, ipv6_bound),
        (ipv4_request, ipv4_request),
        (ipv6_request, ipv6_request),
        (ipv4_request, foreign_bound),
        (foreign_request, foreign_bound),
        (ipv4_bound, ipv4_bound),
        (
            ipv6_request,
            SocketAddrV6::new(Ipv6Addr::LOCALHOST, 65535, 0, 1).into(),
        ),
        (
            ipv6_request,
            SocketAddrV6::new(Ipv6Addr::LOCALHOST, 65535, 1, 0).into(),
        ),
    ];
    for (requested, observed) in rejected {
        assert!(matches!(
            checked_local_endpoint(requested, observed),
            Err(PilotError::InvalidPeer)
        ));
    }
    Ok(())
}

/// Explicit platform alternatives classify synthetic native-code representations.
/// No error is induced in an OS receive; Windows behavior still needs native evidence.
///
/// # Errors
/// Reject a result variant that lost its required bounded native cause.
///
/// # Panics
/// Fail if success metadata changes, uncoded/neighbor errors imply consumption,
/// or a non-Windows 10040 is incorrectly treated as a consumed datagram.
#[test]
fn read_classification_keeps_platform_oversize_and_native_errors_distinct()
-> Result<(), Box<dyn Error>> {
    #[cfg(windows)]
    assert!(matches!(
        NativeDatagramPlatform::current(),
        NativeDatagramPlatform::Windows
    ));
    #[cfg(not(windows))]
    assert!(matches!(
        NativeDatagramPlatform::current(),
        NativeDatagramPlatform::Other
    ));
    let source = SocketAddr::from(([127, 0, 0, 1], 41001));
    for platform in [
        NativeDatagramPlatform::Windows,
        NativeDatagramPlatform::Other,
    ] {
        assert!(matches!(classify_read_result(platform, Ok((49, source))),
            NativeReadOutcome::Datagram { length: 49, source: actual } if actual == source));
        for code in [10039, 10040, 10041] {
            let expected_kind = io::Error::from_raw_os_error(code).kind();
            let result = classify_read_result(platform, Err(io::Error::from_raw_os_error(code)));
            if matches!(platform, NativeDatagramPlatform::Windows) && code == 10040 {
                assert!(matches!(result, NativeReadOutcome::ConsumedOversize));
            } else {
                let NativeReadOutcome::Io(cause) = result else {
                    return Err(io::Error::other(
                        "synthetic ordinary error was treated as datagram consumption",
                    )
                    .into());
                };
                assert_eq!(cause.native_code(), Some(code));
                assert_eq!(cause.kind(), expected_kind);
            }
        }
        let result = classify_read_result(
            platform,
            Err(io::Error::other("synthetic uncoded receive error")),
        );
        let NativeReadOutcome::Io(cause) = result else {
            return Err(io::Error::other(
                "uncoded synthetic error was treated as datagram consumption",
            )
            .into());
        };
        assert_eq!(cause.native_code(), None);
        assert_eq!(cause.kind(), io::ErrorKind::Other);
    }
    Ok(())
}

/// Check one synthetic completion against fixed lifecycle/bracket expectations.
///
/// # Errors
/// Reject a lost captured cause or pending bracket instead of assuming success.
///
/// # Panics
/// Fail if `WouldBlock` retires, a short send rearms, full send loses its bracket,
/// native causes disappear, or a later completion rewrites pending/terminal state.
fn check_send_completion(
    slot: &mut LiveSlot,
    scenario: u8,
    bracket: SendBracket,
) -> Result<(), Box<dyn Error>> {
    let result: io::Result<usize> = match scenario {
        0 => Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "synthetic readiness race",
        )),
        1 => Err(io::Error::from_raw_os_error(5)),
        2 => Ok(0),
        3 => Ok(47),
        4 => Ok(49),
        _ => Ok(48),
    };
    complete_send(slot, result, bracket);
    assert_eq!(
        (slot.received, slot.rejected, slot.send_attempts),
        (0, 0, 0)
    );
    match scenario {
        0 => assert!(slot.can_send() && !slot.sent() && slot.terminal().is_none()),
        1 => {
            let cause = slot
                .terminal()
                .and_then(TerminalOutcome::io_cause)
                .ok_or_else(|| io::Error::other("synthetic completed send lost native cause"))?;
            assert_eq!(cause.native_code(), Some(5));
            assert_eq!(cause.kind(), io::Error::from_raw_os_error(5).kind());
            assert!(!slot.sent() && !slot.can_send());
        }
        2..=4 => {
            assert!(matches!(
                slot.terminal(),
                Some(TerminalOutcome::Io(IoOutcome::ShortSend))
            ));
            assert!(!slot.sent() && !slot.can_send());
        }
        _ => {
            let Phase::Pending(saved) = &slot.phase else {
                return Err(io::Error::other("full completion did not become pending").into());
            };
            assert!(slot.sent() && !slot.can_send());
            assert_eq!(saved.before.software().mono, bracket.before.software().mono);
            assert_eq!(saved.before.software().utc, bracket.before.software().utc);
            assert_eq!(saved.after.software().mono, bracket.after.software().mono);
            assert_eq!(saved.after.software().utc, bracket.after.software().utc);
            complete_send(slot, Ok(0), bracket);
            assert!(matches!(&slot.phase, Phase::Pending(_)));
        }
    }
    if scenario != 0 {
        let after: SoftwareClock = bracket.after.software();
        let replacement: SendBracket = SendBracket {
            before: bracket.before,
            after: ApplicationClockCapture::software_only(SoftwareClock {
                mono_after: after
                    .mono_after
                    .checked_add(Duration::from_secs(1))
                    .ok_or(PilotError::DeadlineOverflow)?,
                ..after
            }),
        };
        complete_send(slot, Ok(48), replacement);
        assert_eq!(slot.sent(), scenario == 5);
        if scenario != 5 {
            assert!(slot.done());
        }
    }
    Ok(())
}

/// Synthetic completed results exercise the mandatory send acknowledgement owner.
/// Its locally constructed software bracket is not claimed as a native send;
/// existing real-query fixtures independently exercise the actual send path.
///
/// # Errors
/// Preserve genuine fixture socket/registration/runtime or missing-payload failures.
///
/// # Panics
/// Fail if a completion reopens or loses its independently expected lifecycle state.
#[test]
fn completed_send_results_preserve_rearm_causes_and_one_way_history() -> Result<(), Box<dyn Error>>
{
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    for scenario in 0..6 {
        let Fixture {
            prepared,
            peers: _peers,
        } = fixture()?;
        runtime.block_on(async {
            let [prepared, _neighbor]: [PreparedSlot; 2] = prepared;
            let mut slot: LiveSlot = live_slot(prepared)?;
            let bracket: SendBracket = SendBracket {
                before: ApplicationClockCapture::software_only(SoftwareClock::capture()),
                after: ApplicationClockCapture::software_only(SoftwareClock::capture()),
            };
            // Model the wrapper's method entry independently of its selected return.
            slot.send_api_invoked = true;
            check_send_completion(&mut slot, scenario, bracket)?;
            slot.finish(TerminalOutcome::Timeout);
            slot.finish(TerminalOutcome::Stopped);
            let report: SlotReport = slot.into_report(0)?;
            if scenario == 5 {
                assert_eq!(report.status(), Status::Timeout);
                assert_eq!(
                    report.send_disposition(),
                    SendDisposition::ConfirmedComplete
                );
                let timing: ConfirmedSendTiming = report
                    .confirmed_send_timing()
                    .ok_or_else(|| io::Error::other("timeout lost its original confirmed send"))?;
                let before: SoftwareClock = bracket.before.software();
                let after: SoftwareClock = bracket.after.software();
                assert_eq!(timing.before_call(), [before.mono, before.mono_after]);
                assert_eq!(timing.after_call(), [after.mono, after.mono_after]);
            } else {
                assert_eq!(
                    report.status(),
                    if scenario == 0 {
                        Status::Timeout
                    } else {
                        Status::Io
                    }
                );
                assert_eq!(
                    report.send_disposition(),
                    SendDisposition::InvokedUnconfirmed
                );
                assert!(report.confirmed_send_timing().is_none());
            }
            assert!(report.facts().is_none());
            Ok::<(), Box<dyn Error>>(())
        })?;
    }
    Ok(())
}

/// Challenge every ordering edge of a modeled confirmed send at report transfer.
/// The registered socket and terminal transition are real. The supplied capture
/// and terminal readings are deterministic fixture values.
///
/// # Errors
/// Preserve actual registration/transfer or unrepresentable fixture time.
///
/// # Panics
/// Fail if malformed timing is exposed or if it erases the confirmed send.
#[test]
fn confirmed_send_timing_checks_every_local_ordering_edge() -> Result<(), Box<dyn Error>> {
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let entered: tokio::runtime::EnterGuard<'_> = runtime.enter();
    let cases: [([usize; 4], bool); 7] = [
        ([1, 2, 2, 3], true),
        ([1, 1, 1, 1], true),
        ([2, 1, 2, 3], false),
        ([1, 2, 1, 3], false),
        ([1, 1, 3, 2], false),
        ([0, 1, 2, 3], false),
        ([1, 2, 3, 4], false),
    ];
    for (indices, expected_timing) in cases {
        let Fixture {
            prepared: [prepared, _neighbor],
            peers: _peers,
        } = fixture()?;
        let mut slot: LiveSlot = live_slot(prepared)?;
        let registered: Instant = slot.registered_at;
        let offset: Duration = Duration::from_millis(1);
        let at: [Instant; 5] = [
            registered
                .checked_sub(offset)
                .ok_or(PilotError::DeadlineOverflow)?,
            registered,
            registered
                .checked_add(offset)
                .ok_or(PilotError::DeadlineOverflow)?,
            registered
                .checked_add(offset * 2)
                .ok_or(PilotError::DeadlineOverflow)?,
            registered
                .checked_add(offset * 3)
                .ok_or(PilotError::DeadlineOverflow)?,
        ];
        let [start, send, returned, checked]: [Instant; 4] = indices.map(|index: usize| at[index]);
        let bracket: SendBracket = SendBracket {
            before: ApplicationClockCapture::software_only(SoftwareClock {
                mono: start,
                utc: SystemTime::UNIX_EPOCH,
                mono_after: send,
            }),
            after: ApplicationClockCapture::software_only(SoftwareClock {
                mono: returned,
                utc: SystemTime::UNIX_EPOCH,
                mono_after: checked,
            }),
        };
        slot.send_api_invoked = true;
        complete_send(&mut slot, Ok(PACKET_BYTES), bracket);
        slot.finish(TerminalOutcome::Stopped);
        slot.terminal_at = Some(at[3]);
        let report: SlotReport = slot.into_report(0)?;
        assert_eq!(report.status(), Status::Stopped);
        assert_eq!(
            report.send_disposition(),
            SendDisposition::ConfirmedComplete
        );
        assert_eq!(
            report.stop_position(),
            Some(StoppedSendPosition::AfterConfirmedLocalSend)
        );
        let timing: Option<ConfirmedSendTiming> = report.confirmed_send_timing();
        assert_eq!(
            timing.is_some(),
            expected_timing,
            "capture positions {indices:?}"
        );
        if let Some(timing) = timing {
            assert_eq!(timing.before_call(), [start, send]);
            assert_eq!(timing.after_call(), [returned, checked]);
        }
    }
    drop(entered);
    Ok(())
}

/// Commit one real ordinary neighbor before another slot's adversarial work.
/// The fixed literal stratum-one peer packet is independently received and staged.
///
/// # Errors
/// Preserve bounded actual I/O, wire setup or missing committed facts.
///
/// # Panics
/// Fail if the independent neighbor cannot commit as an ordinary header.
async fn commit_neighbor(
    slots: &mut [LiveSlot; 2],
    peer: &UdpSocket,
    receiver: &mut watch::Receiver<Control>,
    deadline: Instant,
) -> Result<TransportFacts, Box<dyn Error>> {
    let (datagram, _) = receive_reply(&mut slots[1], peer, deadline, 1, false).await?;
    let limits = FrameLimits::new(48, 0).map_err(|_| PilotError::WireSetup)?;
    let mut open = true;
    handle_wake(
        slots,
        receiver,
        &mut open,
        datagram.wake(1),
        &[[0_u8; RECEIVE_BYTES], datagram.bytes],
        limits,
        deadline,
    );
    assert_eq!(
        slots[1].terminal().map(TerminalOutcome::status),
        Some(Status::Header)
    );
    assert_eq!((slots[1].received, slots[1].rejected), (1, 0));
    snapshot_facts(&slots[1])
}

/// Read exactly the finite supplied count of real wrong-origin datagrams.
/// Sixty-three remains selectable; sixty-four waits for owner retirement as Budget.
///
/// # Errors
/// Preserve finite native I/O, parser setup, registration and missing facts.
///
/// # Panics
/// Fail if either read boundary, pending state or committed neighbor changes.
async fn check_receive_cap(
    prepared: [PreparedSlot; 2],
    peers: [StdSocket; 2],
    count: u16,
) -> Result<(), Box<dyn Error>> {
    let [a, b] = prepared;
    let mut slots = live_pair([a, b])?;
    assert!(!slots[0].can_receive());
    let [a, b] = peers;
    let peers = [UdpSocket::from_std(a)?, UdpSocket::from_std(b)?];
    let deadline = Instant::now()
        .checked_add(MAX_TIMEOUT)
        .ok_or(PilotError::DeadlineOverflow)?;
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let _sender = sender;
    let saved_neighbor = commit_neighbor(&mut slots, &peers[1], &mut receiver, deadline).await?;
    assert!(!slots[1].can_receive());
    let query = send_query(&mut slots[0], &peers[0], deadline).await?;
    let limits = FrameLimits::new(48, 0).map_err(|_| PilotError::WireSetup)?;
    let mut open = true;
    for selected in 1..=count {
        assert!(slots[0].can_receive());
        let datagram = response(&slots[0], &peers[0], &query, 1, true).await?;
        handle_wake(
            &mut slots,
            &mut receiver,
            &mut open,
            datagram.wake(0),
            &[datagram.bytes, [0_u8; RECEIVE_BYTES]],
            limits,
            deadline,
        );
        assert_eq!((slots[0].received, slots[0].rejected), (selected, selected));
        assert_eq!(slots[0].last_rejection, Some(Rejection::Origin));
        assert!(matches!(&slots[0].phase, Phase::Pending(_)));
    }
    assert_eq!(slots[0].can_receive(), count == 63);
    slots[0].expire();
    assert_eq!(
        slots[0].terminal().map(TerminalOutcome::status),
        Some(if count == 63 {
            Status::Timeout
        } else {
            Status::Budget
        })
    );
    check_fact_getters(&snapshot_facts(&slots[1])?, &saved_neighbor);
    assert_eq!((slots[1].received, slots[1].rejected), (1, 0));
    Ok(())
}

/// Real selected receives distinguish the last legal read from exhausted ownership.
///
/// # Errors
/// Preserve runtime/setup and finite real peer I/O failures.
///
/// # Panics
/// Fail if count63/64 selection, Budget retirement or the healthy neighbor differs.
#[test]
fn receive_cap_preserves_sixty_three_and_retires_sixty_four() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    for count in [63, 64] {
        let Fixture { prepared, peers } = fixture()?;
        runtime.block_on(check_receive_cap(prepared, peers, count))?;
    }
    Ok(())
}

/// Establish two real prior origin rejections without replacing the single query.
/// The returned query was independently observed by this fixture's owned peer.
///
/// # Errors
/// Preserve bounded native send/read and fixed wire-setup failures.
///
/// # Panics
/// Fail if either actual rejection is lost or retires the pending association.
async fn two_origin_rejections(
    slots: &mut [LiveSlot; 2],
    peer: &UdpSocket,
    receiver: &mut watch::Receiver<Control>,
    deadline: Instant,
) -> Result<[u8; RECEIVE_BYTES], Box<dyn Error>> {
    let query = send_query(&mut slots[0], peer, deadline).await?;
    let limits = FrameLimits::new(48, 0).map_err(|_| PilotError::WireSetup)?;
    let mut open = true;
    for count in [1, 2] {
        let datagram = response(&slots[0], peer, &query, 1, true).await?;
        handle_wake(
            slots,
            receiver,
            &mut open,
            datagram.wake(0),
            &[datagram.bytes, [0_u8; RECEIVE_BYTES]],
            limits,
            deadline,
        );
        assert_eq!((slots[0].received, slots[0].rejected), (count, count));
        assert_eq!(slots[0].last_rejection, Some(Rejection::Origin));
        assert!(slots[0].first_correlated_response_timing.is_none());
        assert!(matches!(&slots[0].phase, Phase::Pending(_)));
    }
    Ok(query)
}

/// A real read selected while pending remains chargeable after owner retirement.
/// The later uncoded I/O result is synthetic and establishes no native error.
///
/// # Errors
/// Preserve actual fixture I/O and missing committed neighbor facts.
///
/// # Panics
/// Fail if retirement loses a selected read or its earlier capture, overwrites
/// terminal history, or charges an unconsumed error as another datagram.
async fn check_retired_selected_read(
    prepared: [PreparedSlot; 2],
    peers: [StdSocket; 2],
    wrong_origin: bool,
) -> Result<(), Box<dyn Error>> {
    let [a, b] = prepared;
    let mut slots = live_pair([a, b])?;
    let [a, b] = peers;
    let peers = [UdpSocket::from_std(a)?, UdpSocket::from_std(b)?];
    let deadline = Instant::now()
        .checked_add(MAX_TIMEOUT)
        .ok_or(PilotError::DeadlineOverflow)?;
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let control = ControlHandle { sender };
    // These freshly registered owners have no sends or reads. Check the quiet
    // predeadline boundary before a peer wait can hide premature retirement.
    refresh_owner(&mut slots, &mut receiver, deadline);
    if Instant::now() >= deadline {
        return Err(io::Error::other("quiet owner fixture deadline elapsed").into());
    }
    for slot in &slots {
        assert!(matches!(&slot.phase, Phase::Sending));
        assert_eq!(
            (slot.send_attempts, slot.received, slot.rejected),
            (0, 0, 0)
        );
        assert!(!slot.sent());
    }
    let saved_neighbor = commit_neighbor(&mut slots, &peers[1], &mut receiver, deadline).await?;
    let query = two_origin_rejections(&mut slots, &peers[0], &mut receiver, deadline).await?;
    let selected: Received = response(&slots[0], &peers[0], &query, 15, wrong_origin).await?;
    assert!(slots[0].can_receive());
    control.stop();
    refresh_owner(&mut slots, &mut receiver, deadline);
    assert_eq!(
        slots[0].terminal().map(TerminalOutcome::status),
        Some(Status::Stopped)
    );
    assert!(!slots[0].can_receive());
    let limits = FrameLimits::new(48, 0).map_err(|_| PilotError::WireSetup)?;
    let mut open = true;
    handle_wake(
        &mut slots,
        &mut receiver,
        &mut open,
        selected.wake(0),
        &[selected.bytes, [0_u8; RECEIVE_BYTES]],
        limits,
        deadline,
    );
    assert_eq!((slots[0].received, slots[0].rejected), (3, 3));
    assert_eq!(slots[0].last_rejection, Some(Rejection::Origin));
    assert_eq!(
        slots[0].terminal().map(TerminalOutcome::status),
        Some(Status::Stopped)
    );
    assert!(slots[0].sent());
    handle_wake(
        &mut slots,
        &mut receiver,
        &mut open,
        Wake::Read {
            slot: 0,
            result: classify_read_result(
                NativeDatagramPlatform::Other,
                Err(io::Error::other("synthetic post-retirement error")),
            ),
            read: ApplicationClockCapture::software_only(SoftwareClock::capture()),
        },
        &[[0_u8; RECEIVE_BYTES]; 2],
        limits,
        deadline,
    );
    assert_eq!((slots[0].received, slots[0].rejected), (3, 3));
    assert_eq!(
        slots[0].terminal().map(TerminalOutcome::status),
        Some(Status::Stopped)
    );
    check_fact_getters(&snapshot_facts(&slots[1])?, &saved_neighbor);
    assert_eq!((slots[1].received, slots[1].rejected), (1, 0));
    let [retired, _neighbor]: [LiveSlot; 2] = slots;
    let timing: Option<CorrelatedResponseTiming> =
        retired.into_report(0)?.first_correlated_response_timing();
    let expected: Option<([Instant; 2], Instant)> =
        (!wrong_origin).then_some(([selected.read.mono, selected.read.mono_after], deadline));
    assert_eq!(
        timing.map(|value: CorrelatedResponseTiming| (value.capture(), value.cutoff())),
        expected
    );
    Ok(())
}

/// The typed Windows oversize result is synthetic. The origin rejections,
/// correlated quality refusal and subsequent valid response use real loopback I/O.
/// No native Windows consumption/release claim follows from this handler check.
///
/// # Errors
/// Preserve finite native I/O, fixed wire setup or missing committed facts.
///
/// # Panics
/// Fail if oversize or a wrong origin establishes correlation, a quality refusal
/// loses its capture, or the later valid reply overwrites that first history.
async fn check_typed_oversize_accounting(
    prepared: [PreparedSlot; 2],
    peers: [StdSocket; 2],
) -> Result<(), Box<dyn Error>> {
    let [a, b] = prepared;
    let mut slots = live_pair([a, b])?;
    let [a, b] = peers;
    let peers = [UdpSocket::from_std(a)?, UdpSocket::from_std(b)?];
    let deadline = Instant::now()
        .checked_add(MAX_TIMEOUT)
        .ok_or(PilotError::DeadlineOverflow)?;
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let _sender = sender;
    let saved_neighbor = commit_neighbor(&mut slots, &peers[1], &mut receiver, deadline).await?;
    let query = two_origin_rejections(&mut slots, &peers[0], &mut receiver, deadline).await?;
    let limits = FrameLimits::new(48, 0).map_err(|_| PilotError::WireSetup)?;
    let mut open = true;
    handle_wake(
        &mut slots,
        &mut receiver,
        &mut open,
        Wake::Read {
            slot: 0,
            result: classify_read_result(
                NativeDatagramPlatform::Windows,
                Err(io::Error::from_raw_os_error(10040)),
            ),
            read: ApplicationClockCapture::software_only(SoftwareClock::capture()),
        },
        &[[0xff; RECEIVE_BYTES]; 2],
        limits,
        deadline,
    );
    assert_eq!((slots[0].received, slots[0].rejected), (3, 3));
    assert_eq!(slots[0].last_rejection, Some(Rejection::Length));
    assert!(slots[0].can_receive());
    assert!(slots[0].first_correlated_response_timing.is_none());
    let invalid: Received = response(&slots[0], &peers[0], &query, 16, false).await?;
    handle_wake(
        &mut slots,
        &mut receiver,
        &mut open,
        invalid.wake(0),
        &[invalid.bytes, [0_u8; RECEIVE_BYTES]],
        limits,
        deadline,
    );
    assert_eq!((slots[0].received, slots[0].rejected), (4, 4));
    assert_eq!(slots[0].last_rejection, Some(Rejection::Quality));
    assert!(slots[0].can_receive());
    let expected: [Instant; 2] = [invalid.read.mono, invalid.read.mono_after];
    let actual = response(&slots[0], &peers[0], &query, 15, false).await?;
    handle_wake(
        &mut slots,
        &mut receiver,
        &mut open,
        actual.wake(0),
        &[actual.bytes, [0_u8; RECEIVE_BYTES]],
        limits,
        deadline,
    );
    assert_eq!((slots[0].received, slots[0].rejected), (5, 4));
    assert_eq!(
        slots[0].terminal().and_then(TerminalOutcome::stratum),
        Some(15)
    );
    let committed = snapshot_facts(&slots[0])?;
    assert_eq!(committed.read_return.mono, actual.read.mono);
    assert_eq!(committed.read_return.utc, actual.read.utc);
    check_fact_getters(&snapshot_facts(&slots[1])?, &saved_neighbor);
    assert_eq!((slots[1].received, slots[1].rejected), (1, 0));
    let [completed, _neighbor]: [LiveSlot; 2] = slots;
    let timing: CorrelatedResponseTiming = completed
        .into_report(0)?
        .first_correlated_response_timing()
        .ok_or("correlated quality refusal lost its original capture")?;
    assert_eq!(timing.capture(), expected);
    assert_eq!(timing.cutoff(), deadline);
    Ok(())
}

/// Selected data and consumed oversize retain charges across one-way retirement.
///
/// # Errors
/// Preserve actual runtime/loopback fixture failures.
///
/// # Panics
/// Fail if the typed accounting or independently committed neighbor differs.
#[test]
fn selected_read_accounting_survives_retirement_and_typed_oversize() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    for wrong_origin in [false, true] {
        let Fixture { prepared, peers }: Fixture = fixture()?;
        runtime.block_on(check_retired_selected_read(prepared, peers, wrong_origin))?;
    }
    let Fixture { prepared, peers } = fixture()?;
    runtime.block_on(check_typed_oversize_accounting(prepared, peers))?;
    Ok(())
}

/// Verify the original cutoff and owner chronology with exact modeled readings.
///
/// The synthetic return codes and readings exercise the real correlation and
/// report owners after an actual socket registration.
///
/// # Errors
/// Preserve fixture registration, clock representation and report refusal.
/// # Panics
/// Fail if unusable timing is exposed or changes protocol staging or confirmation.
#[test]
fn correlated_response_capture_requires_original_cutoff_and_order() -> Result<(), Box<dyn Error>> {
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let _entered: tokio::runtime::EnterGuard<'_> = runtime.enter();
    let limits: FrameLimits = FrameLimits::new(48, 0).map_err(|_| PilotError::WireSetup)?;
    for (read_offsets, terminal, first_byte, refusal, retained) in [
        ([3, 5], 5, 0x24, None, true),
        ([3, 6], 8, 0x24, None, false),
        ([3, 7], 8, 0x24, None, false),
        ([5, 3], 8, 0x24, None, false),
        ([1, 5], 8, 0x24, Some(Rejection::ReadBeforeSend), false),
        ([3, 5], 8, 0x24, Some(Rejection::Source), false),
        ([3, 5], 8, 0x23, Some(Rejection::VersionOrMode), false),
        ([3, 5], 8, 0x1c, Some(Rejection::VersionOrMode), false),
        ([3, 5], 4, 0x24, None, false),
        ([2, 2], 2, 0x24, None, true),
    ] {
        let Fixture {
            prepared: [prepared, neighbor],
            peers: _peers,
        } = fixture()?;
        let mut slot: LiveSlot = live_slot(prepared)?;
        let registration: Instant = slot.registered_at;
        let at = |nanos: u64| {
            registration
                .checked_add(Duration::from_nanos(nanos))
                .ok_or(PilotError::DeadlineOverflow)
        };
        let pre: Instant = at(1)?;
        let post: Instant = at(2)?;
        let capture = |[mono, mono_after]: [Instant; 2]| {
            ApplicationClockCapture::software_only(SoftwareClock {
                mono,
                utc: SystemTime::UNIX_EPOCH,
                mono_after,
            })
        };
        slot.send_api_invoked = true;
        complete_send(
            &mut slot,
            Ok(PACKET_BYTES),
            SendBracket {
                before: capture([pre; 2]),
                after: capture([post; 2]),
            },
        );
        let mut bytes: [u8; PACKET_BYTES] = [0; PACKET_BYTES];
        bytes[0] = first_byte;
        bytes[1] = 1;
        bytes[24..32].copy_from_slice(&slot.packet[40..48]);
        bytes[32..48].fill(1);
        let source: SocketAddr = if refusal == Some(Rejection::Source) {
            neighbor.peer
        } else {
            slot.peer
        };
        let observed: [Instant; 2] = [at(read_offsets[0])?, at(read_offsets[1])?];
        let cutoff: Instant = at(6)?;
        let staged: Result<StagedReply, Rejection> = stage_observed_reply(
            &mut slot,
            &ReadDatagram {
                bytes: &bytes,
                source,
                read: capture(observed),
            },
            limits,
            cutoff,
        );
        assert_eq!(staged.err(), refusal);
        slot.finish(TerminalOutcome::Timeout);
        slot.terminal_at = Some(at(terminal)?);
        let report: SlotReport = slot.into_report(0)?;
        assert_eq!(report.status(), Status::Timeout);
        assert_eq!(
            report.send_disposition(),
            SendDisposition::ConfirmedComplete
        );
        assert_eq!(
            report.first_correlated_response_timing(),
            retained.then_some(CorrelatedResponseTiming {
                capture: observed,
                cutoff,
            })
        );
    }
    Ok(())
}

/// Use real request/read facts with explicitly synthetic exact processing instants.
/// A deliberately earlier processing value is not an observed native clock reversal.
///
/// # Errors
/// Preserve actual I/O, wire setup, checked instant and missing fact failures.
///
/// # Panics
/// Fail if just-below accepts, equality rejects, rejection arithmetic/history
/// changes, stratum15 is lost, or the earlier healthy neighbor is overwritten.
async fn check_commit_processing_boundaries(
    prepared: [PreparedSlot; 2],
    peers: [StdSocket; 2],
    offset_ns: i8,
    direct_leaf: bool,
) -> Result<(), Box<dyn Error>> {
    let [a, b] = prepared;
    let mut slots = live_pair([a, b])?;
    let [a, b] = peers;
    let peers = [UdpSocket::from_std(a)?, UdpSocket::from_std(b)?];
    let deadline = Instant::now()
        .checked_add(MAX_TIMEOUT)
        .ok_or(PilotError::DeadlineOverflow)?;
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let _sender = sender;
    let saved_neighbor = commit_neighbor(&mut slots, &peers[1], &mut receiver, deadline).await?;
    let query = two_origin_rejections(&mut slots, &peers[0], &mut receiver, deadline).await?;
    let datagram = response(&slots[0], &peers[0], &query, 15, false).await?;
    let limits = FrameLimits::new(48, 0).map_err(|_| PilotError::WireSetup)?;
    let staged = stage_reply(
        &slots[0],
        &datagram.bytes[..datagram.length],
        datagram.source,
        ApplicationClockCapture::software_only(datagram.read),
        limits,
    )
    .map_err(|_| io::Error::other("real stratum-fifteen boundary neighbor did not stage"))?;
    let earlier = datagram
        .read
        .mono_after
        .checked_sub(Duration::from_nanos(1))
        .ok_or_else(|| io::Error::other("actual read has no checked predecessor"))?;
    assert!(earlier < datagram.read.mono_after);
    let processing = match offset_ns {
        -1 => earlier,
        0 => datagram.read.mono_after,
        1 => datagram
            .read
            .mono_after
            .checked_add(Duration::from_nanos(1))
            .ok_or(PilotError::DeadlineOverflow)?,
        _ => return Err(io::Error::other("unsupported processing boundary fixture").into()),
    };
    let selected = classify_read_result(
        NativeDatagramPlatform::current(),
        Ok((datagram.length, datagram.source)),
    );
    assert!(charge_selected_datagram(&mut slots[0], &selected));
    assert_eq!((slots[0].received, slots[0].rejected), (3, 2));
    if direct_leaf {
        let current = receiver.borrow_and_update();
        assert!(!current.stop && current.epoch == 0);
        finish_valid_reply(&mut slots[0], &staged, processing);
        drop(current);
    } else {
        commit_reply(&mut slots[0], &staged, processing, deadline);
    }
    assert_eq!(slots[0].last_rejection, Some(Rejection::Origin));
    if offset_ns >= 0 {
        assert_eq!(
            slots[0].terminal().and_then(TerminalOutcome::stratum),
            Some(15)
        );
        assert_eq!((slots[0].received, slots[0].rejected), (3, 2));
        let facts = snapshot_facts(&slots[0])?;
        assert_eq!(facts.processing, processing);
        assert_eq!(
            facts
                .processing
                .checked_duration_since(datagram.read.mono_after),
            Some(Duration::from_nanos(u64::from(offset_ns.unsigned_abs())))
        );
        assert_eq!(facts.read_return.mono, datagram.read.mono);
        assert_eq!(facts.read_return.utc, datagram.read.utc);
        assert_eq!(facts.send_before.mono, staged.sent.before.software().mono);
        assert_eq!(facts.send_after.mono, staged.sent.after.software().mono);
        assert_eq!(facts.peer_receive_bits, 0x0102_0304_0506_0708);
        assert_eq!(facts.peer_transmit_bits, 0x090a_0b0c_0d0e_0f10);
    } else {
        assert!(matches!(&slots[0].phase, Phase::Pending(_)));
        assert_eq!(
            (slots[0].received, slots[0].rejected),
            (3, 3),
            "direct processing predecessor must charge exactly one rejection; direct_leaf={direct_leaf}"
        );
    }
    check_fact_getters(&snapshot_facts(&slots[1])?, &saved_neighbor);
    Ok(())
}

/// Exact processing boundaries use the real packet/send/read as their healthy facts.
/// Each fresh case charges its actual third selected read before direct commit.
///
/// # Errors
/// Preserve actual fixture/runtime and bounded I/O failures.
///
/// # Panics
/// Fail if exact equality, one-nanosecond predecessor or neighboring history differs.
#[test]
fn commit_processing_accepts_equal_read_and_rejects_its_predecessor() -> Result<(), Box<dyn Error>>
{
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    for direct_leaf in [false, true] {
        for offset_ns in [-1, 0, 1] {
            let Fixture { prepared, peers } = fixture()?;
            runtime.block_on(check_commit_processing_boundaries(
                prepared,
                peers,
                offset_ns,
                direct_leaf,
            ))?;
        }
    }
    Ok(())
}

/// Challenge each saved context field independently against its actual pending owner.
/// Only this private test view changes; the socket, request and owner stay intact.
/// Each rejected view preserves the pending phase and all admission accounting.
///
/// # Errors
/// Preserve failure to construct the distinct checked experimental profile.
///
/// # Panics
/// Fail if a case changes multiple context fields, consumes the pending request
/// or changes its send/read/rejection history before the restored healthy commit.
fn check_independent_staged_context_guards(
    slot: &mut LiveSlot,
    candidate: &mut StagedReply,
    neighbor: &LiveSlot,
    processing: Instant,
    deadline: Instant,
) -> Result<(), MeasurementRefusal> {
    let original_identity = Arc::clone(&candidate.identity);
    let original_run = Arc::clone(&candidate.run_context);
    let original_peer = candidate.peer;
    let original_local = candidate.local;
    let original_profile = candidate.profile;
    let alternate_profile = Some(product_ok(
        ExperimentalProfile::new(0, 0, 0),
        "known-valid experimental profile was refused",
    )?);
    let accounting = (
        slot.sent(),
        slot.received,
        slot.rejected,
        slot.send_attempts,
        slot.last_rejection,
    );
    for (field, identity, run, peer, local, profile) in [
        (
            "identity",
            Arc::new(()),
            Arc::clone(&original_run),
            original_peer,
            original_local,
            original_profile,
        ),
        (
            "peer",
            Arc::clone(&original_identity),
            Arc::clone(&original_run),
            neighbor.peer,
            original_local,
            original_profile,
        ),
        (
            "local",
            Arc::clone(&original_identity),
            Arc::clone(&original_run),
            original_peer,
            neighbor.local,
            original_profile,
        ),
        (
            "profile",
            Arc::clone(&original_identity),
            Arc::clone(&original_run),
            original_peer,
            original_local,
            alternate_profile,
        ),
        (
            "run",
            Arc::clone(&original_identity),
            Arc::new(RunClockContext {
                origin: original_run.origin,
            }),
            original_peer,
            original_local,
            original_profile,
        ),
    ] {
        candidate.identity = identity;
        candidate.run_context = run;
        candidate.peer = peer;
        candidate.local = local;
        candidate.profile = profile;
        let differences = [
            !Arc::ptr_eq(&slot.identity, &candidate.identity),
            !Arc::ptr_eq(&slot.run_context, &candidate.run_context),
            slot.peer != candidate.peer,
            slot.local != candidate.local,
            slot.profile != candidate.profile,
        ];
        assert_eq!(
            differences.into_iter().filter(|changed| *changed).count(),
            1
        );
        commit_reply(slot, candidate, processing, deadline);
        assert!(
            matches!(&slot.phase, Phase::Pending(_)),
            "an independent {field} mismatch consumed the pending request"
        );
        assert_eq!(
            (
                slot.sent(),
                slot.received,
                slot.rejected,
                slot.send_attempts,
                slot.last_rejection,
            ),
            accounting
        );
    }
    candidate.identity = original_identity;
    candidate.run_context = original_run;
    candidate.peer = original_peer;
    candidate.local = original_local;
    candidate.profile = original_profile;
    Ok(())
}

/// A staged reply belongs to its actual pending socket/request, and commits once.
/// Both requests and reply reads use owned real loopback sockets. The second
/// commit uses an explicitly supplied later processing instant, not a clock claim.
/// Independent context mismatches cannot rely on another field's rejection.
///
/// # Errors
/// Preserve actual setup, bounded native I/O, parser and checked-time failures.
///
/// # Panics
/// Fail if a reply consumes another pending owner, loses its healthy original
/// owner, or replaces any facts after that owner has already completed.
#[test]
fn staged_reply_cannot_cross_socket_owner_or_commit_twice() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let Fixture { prepared, peers } = fixture()?;
    runtime.block_on(async {
        let [first, second] = prepared;
        let mut slots = live_pair([first, second])?;
        let [first, second] = peers;
        let peers = [UdpSocket::from_std(first)?, UdpSocket::from_std(second)?];
        let deadline = Instant::now()
            .checked_add(MAX_TIMEOUT)
            .ok_or(PilotError::DeadlineOverflow)?;
        let first_query = send_query(&mut slots[0], &peers[0], deadline).await?;
        let second_query = send_query(&mut slots[1], &peers[1], deadline).await?;
        let datagram = response(&slots[0], &peers[0], &first_query, 1, false).await?;
        let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
        let mut candidate = stage_reply(
            &slots[0],
            &datagram.bytes[..datagram.length],
            datagram.source,
            ApplicationClockCapture::software_only(datagram.read),
            limits,
        )
        .map_err(|_| io::Error::other("original socket's real reply did not stage"))?;
        let processing = Instant::now();

        commit_reply(&mut slots[1], &candidate, processing, deadline);
        assert!(
            matches!(&slots[1].phase, Phase::Pending(_)),
            "a staged reply consumed another pending socket/request"
        );
        assert!(matches!(&slots[0].phase, Phase::Pending(_)));

        {
            let [slot, neighbor] = &mut slots;
            check_independent_staged_context_guards(
                slot,
                &mut candidate,
                neighbor,
                processing,
                deadline,
            )?;
        }
        commit_reply(&mut slots[0], &candidate, processing, deadline);
        assert_eq!(
            slots[0].terminal().map(TerminalOutcome::status),
            Some(Status::Header)
        );
        let original = snapshot_facts(&slots[0])?;
        #[cfg(windows)]
        assert!(matches!(
            original.application_native_clock_captures(),
            [Some(_), Some(_), None]
        ));
        let later = processing
            .checked_add(Duration::from_nanos(1))
            .ok_or(PilotError::DeadlineOverflow)?;
        commit_reply(&mut slots[0], &candidate, later, deadline);
        check_fact_getters(&snapshot_facts(&slots[0])?, &original);

        let neighbor = response(&slots[1], &peers[1], &second_query, 2, false).await?;
        let neighbor_candidate = stage_reply(
            &slots[1],
            &neighbor.bytes[..neighbor.length],
            neighbor.source,
            ApplicationClockCapture::software_only(neighbor.read),
            limits,
        )
        .map_err(|_| io::Error::other("preserved neighboring reply did not stage"))?;
        commit_reply(&mut slots[1], &neighbor_candidate, Instant::now(), deadline);
        assert_eq!(
            slots[1].terminal().and_then(TerminalOutcome::stratum),
            Some(2)
        );
        check_fact_getters(&snapshot_facts(&slots[0])?, &original);
        Ok::<(), Box<dyn Error>>(())
    })
}

/// Select only this existing test in the current worker-built test executable.
const RELATIVE_EXECUTE_TEST: &str =
    "processing_guard_tests::public_execute_relative_view_retains_actual_common_run_and_refusals";
/// Closed child-only switch; the parent never mutates its process environment.
const RELATIVE_EXECUTE_WORKER: &str = "NEVROTICK_RELATIVE_EXECUTE_WORKER";
/// Exact admitted cargo-llvm-cov profile template in the owned Linux namespace.
/// Its `%p` separates parent/child files; profiles remain outside capture cleanup.
const RELATIVE_COVERAGE_PROFILE: &str = "/work/target/llvm-cov-target/source-%p-%m.profraw";
/// Bound the complete two-run fixture even if mutated terminal logic never retires.
const RELATIVE_EXECUTE_WALL: Duration = Duration::from_secs(5);
/// Bound each kill/reap observation attempt before releasing owned captures.
const RELATIVE_REAP_WALL: Duration = Duration::from_millis(500);
/// Maximum retained bytes per stream; metadata polling is sampling, not a quota.
const RELATIVE_OUTPUT_LIMIT: u64 = 16_384;

/// One exact child and its exclusive file-backed captures, following the CLI tests.
/// File-backed captures need no pipe-reader thread. Success observes child exit.
/// A cleanup failure retains the captures and remains a test failure; the outer
/// configured PID namespace is final custody if native kill/reap itself fails.
struct RelativeExecuteChild {
    /// Current test executable handle, retained until actual exit is observed.
    child: Option<Child>,
    /// Exclusively created directory; never an input or recursive deletion path.
    directory: PathBuf,
    /// Whole-child deadline origin, including process creation.
    started: Instant,
    /// Explicit cleanup succeeded; suppress redundant fallback work.
    cleaned: bool,
}

impl RelativeExecuteChild {
    /// Select the same named test once, with only the closed flag and admitted
    /// per-process coverage destination forwarded after clearing the environment.
    /// # Errors
    /// Preserve executable, exclusive-directory, capture or native spawn failure.
    fn spawn() -> Result<Self, Box<dyn Error>> {
        let executable = std::env::current_exe()?;
        let profile = std::env::var_os("LLVM_PROFILE_FILE");
        if let Some(value) = &profile
            && value != RELATIVE_COVERAGE_PROFILE
        {
            return Err(io::Error::other("relative worker coverage path is not admitted").into());
        }
        let directory =
            std::env::temp_dir().join(format!("nevrotick-relative-execute-{}", std::process::id()));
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
        let capture = |name: &str| {
            if !matches!(name, "stdout" | "stderr") {
                return Err(io::Error::other("invalid relative capture name"));
            }
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(owned.directory.join(name))
        };
        let stdout = capture("stdout")?;
        let stderr = capture("stderr")?;
        let mut command = Command::new(executable);
        command
            .args([
                "--exact",
                RELATIVE_EXECUTE_TEST,
                "--test-threads=1",
                "--nocapture",
                "--color=never",
            ])
            .env_clear()
            .env(RELATIVE_EXECUTE_WORKER, "1")
            .current_dir(&owned.directory)
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr));
        if let Some(profile) = profile {
            command.env("LLVM_PROFILE_FILE", profile);
        }
        owned.child = Some(command.spawn()?);
        Ok(owned)
    }

    /// Observe actual exit and sampled output within the whole-child wall bound.
    /// # Errors
    /// Reject expiry/output overflow or preserve native metadata/wait failure.
    fn wait(&mut self) -> io::Result<ExitStatus> {
        loop {
            if self.started.elapsed() >= RELATIVE_EXECUTE_WALL {
                return Err(io::Error::other(
                    "relative execute worker deadline exceeded",
                ));
            }
            for name in ["stdout", "stderr"] {
                if fs::metadata(self.directory.join(name))?.len() > RELATIVE_OUTPUT_LIMIT {
                    return Err(io::Error::other(
                        "relative execute worker output exceeds cap",
                    ));
                }
            }
            if let Some(status) = self
                .child
                .as_mut()
                .ok_or_else(|| io::Error::other("missing owned relative execute worker"))?
                .try_wait()?
            {
                return Ok(status);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Stop and reap only this exact child before releasing any owned capture.
    /// # Errors
    /// Preserve kill/wait failures or report incomplete finite reap observation.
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
            if began.elapsed() >= RELATIVE_REAP_WALL {
                return Err(io::Error::other(
                    "relative execute worker reap deadline exceeded",
                ));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Read at most the declared capture bound after exit; never wait on a pipe.
    /// # Errors
    /// Preserve read/UTF-8 failure or reject an over-budget final stream.
    fn read(&self, name: &str) -> Result<String, Box<dyn Error>> {
        if !matches!(name, "stdout" | "stderr") {
            return Err(io::Error::other("invalid relative capture name").into());
        }
        let mut bytes = Vec::new();
        File::open(self.directory.join(name))?
            .take(RELATIVE_OUTPUT_LIMIT + 1)
            .read_to_end(&mut bytes)?;
        if u64::try_from(bytes.len())? > RELATIVE_OUTPUT_LIMIT {
            return Err(
                io::Error::other("relative execute worker final output exceeds cap").into(),
            );
        }
        Ok(String::from_utf8(bytes)?)
    }

    /// Remove only the two fixed owned files and empty directory after actual reap.
    /// # Errors
    /// Preserve cleanup failures; ignore only an absent partial-setup capture.
    fn cleanup(&mut self) -> io::Result<()> {
        self.stop()?;
        self.child = None;
        for name in ["stdout", "stderr"] {
            match fs::remove_file(self.directory.join(name)) {
                Ok(()) => (),
                Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                Err(error) => return Err(error),
            }
        }
        fs::remove_dir(&self.directory)?;
        self.cleaned = true;
        Ok(())
    }

    /// Require one actual named pass, preserving primary and cleanup failures.
    /// Successful inner libtest rows stay private to avoid double-counting tests.
    /// # Errors
    /// Reject nonzero/zero/wrong selection, timeout, capture or cleanup failure.
    /// # Panics
    /// Relay one source-owned assertion only after native exit and successful cleanup.
    fn finish(mut self) -> Result<(), Box<dyn Error>> {
        let observed = self.wait();
        let stopped = self.stop();
        let result: Result<Option<String>, Box<dyn Error>> = (|| {
            if let Err(cleanup) = stopped {
                return Err(format!(
                    "relative worker observation {observed:?}; kill/reap failed: {cleanup}"
                )
                .into());
            }
            let stdout = self.read("stdout")?;
            let stderr = self.read("stderr")?;
            let status = observed.map_err(|error| {
                format!("{error}; relative worker stdout={stdout:?}; stderr={stderr:?}")
            })?;
            require_relative_execute_success(status, &stdout, &stderr)
        })();
        let cleanup = self.cleanup();
        match (result, cleanup) {
            (Ok(evidence), Ok(())) => {
                if let Some(evidence) = &evidence {
                    eprintln!("N3_SEMANTIC_EVIDENCE {evidence}");
                }
                assert!(
                    evidence.is_none(),
                    "N3 exact child semantic failure assertion"
                );
                Ok(())
            }
            (Err(error), Ok(())) => Err(error),
            (Ok(_), Err(error)) => Err(error.into()),
            (Err(primary), Err(cleanup)) => {
                Err(format!("{primary}; relative worker cleanup also failed: {cleanup}").into())
            }
        }
    }
}

impl Drop for RelativeExecuteChild {
    /// Attempt bounded fallback cleanup on setup errors or unwinding. Report any
    /// native kill/reap failure; final custody remains with the outer PID namespace.
    fn drop(&mut self) {
        if !self.cleaned
            && let Err(error) = self.cleanup()
        {
            eprintln!("relative execute worker cleanup incomplete: {error}");
        }
    }
}

/// Reject zero/wrong/extra libtest selection despite a successful native exit.
/// # Errors
/// Return bounded captured diagnostics unless exactly this one test passed.
fn require_relative_execute_success(
    status: ExitStatus,
    stdout: &str,
    stderr: &str,
) -> Result<Option<String>, Box<dyn Error>> {
    if u64::try_from(stdout.len())? > RELATIVE_OUTPUT_LIMIT
        || u64::try_from(stderr.len())? > RELATIVE_OUTPUT_LIMIT
    {
        return Err(io::Error::other("relative execute transcript exceeds cap").into());
    }
    let tests: Vec<_> = stdout
        .lines()
        .filter(|line| line.starts_with("test "))
        .collect();
    let selected_once = stdout
        .lines()
        .filter(|line| line.starts_with("running "))
        .eq(["running 1 test"]);
    if let [test, summary] = tests.as_slice()
        && status.success()
        && stderr.is_empty()
        && selected_once
        && *test == format!("test {RELATIVE_EXECUTE_TEST} ... ok")
        && summary.starts_with("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; ")
        && summary.contains(" filtered out; finished in ")
    {
        return Ok(None);
    }
    // A failed native child is a semantic witness only after its entire exact
    // libtest outcome completed. Unknown errors and additional panics stay raw.
    if let [test, summary] = tests.as_slice()
        && status.code() == Some(101)
        && selected_once
        && *test == format!("test {RELATIVE_EXECUTE_TEST} ... FAILED")
        && summary.starts_with("test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; ")
        && summary.contains(" filtered out; finished in ")
        && stdout
            .lines()
            .filter(|line| line.starts_with("    "))
            .eq([format!("    {RELATIVE_EXECUTE_TEST}")])
        && !stdout.lines().chain(stderr.lines()).any(|line| {
            line.starts_with("Error: ")
                || line.contains("HARNESS_INCOMPLETE")
                || line.contains("fatal runtime error")
        })
    {
        let panics: Vec<_> = stderr
            .lines()
            .filter(|line| line.contains(" panicked at "))
            .collect();
        if let [panic] = panics.as_slice()
            && panic.starts_with(&format!("thread '{RELATIVE_EXECUTE_TEST}'"))
            && let Some((_, location)) = panic.split_once(" panicked at ")
        {
            let mut parts = location.trim_end_matches(':').rsplitn(3, ':');
            let column = parts.next().and_then(|value| value.parse::<u32>().ok());
            let row = parts.next().and_then(|value| value.parse::<u32>().ok());
            let source = parts.next();
            if let (Some(column), Some(row), Some(source)) = (column, row, source)
                && row > 0
                && column > 0
                && matches!(
                    source,
                    "crates/nevrotick-engine/tests/private/processing_guards.rs"
                        | "crates/nevrotick-engine/src/../tests/private/processing_guards.rs"
                )
            {
                return Ok(Some(format!(
                    "test assertion/panic at crates/nevrotick-engine/tests/private/processing_guards.rs:{row}:{column}"
                )));
            }
        }
    }
    Err(format!(
        "relative execute worker did not pass exactly one named test ({status}); stdout={stdout:?}; stderr={stderr:?}"
    ).into())
}

/// Reply once to the actual query using two independently declared peer timestamps.
/// The owned peer has a finite native read timeout and is dropped on every exit.
/// # Errors
/// Preserve native I/O failure or reject an incomplete/unexpected query or send.
fn serve_relative_peer(peer: StdSocket) -> io::Result<()> {
    peer.set_nonblocking(false)?;
    peer.set_read_timeout(Some(IO_LIMIT))?;
    let mut query = [0_u8; RECEIVE_BYTES];
    let (length, client) = peer.recv_from(&mut query)?;
    if length != PACKET_BYTES || query[0] != 0x23 {
        return Err(io::Error::other("relative fixture query mismatch"));
    }
    let mut reply = [0_u8; PACKET_BYTES];
    reply[0] = 0x24;
    reply[1] = 1;
    reply[24..32].copy_from_slice(&query[40..48]);
    reply[32..40].copy_from_slice(&0xee6b_2800_1000_0000_u64.to_be_bytes());
    reply[40..48].copy_from_slice(&0xee6b_2800_2000_0000_u64.to_be_bytes());
    if peer.send_to(&reply, client)? != PACKET_BYTES {
        return Err(io::Error::other("relative fixture incomplete peer send"));
    }
    drop(peer);
    Ok(())
}

/// Drive public execution from genuine prepared sockets without manufacturing facts.
/// Private preparation permits repeated isolated runs in this test process; actual
/// `execute` owns each origin/runtime and both bounded peer threads are joined,
/// including on execution failure. No public time service or clock write is used.
/// # Errors
/// Preserve fixture, peer, execution or join failure after joining both peers.
/// # Panics
/// Fail if returned contexts precede the outside start or postdate their first send.
fn execute_relative_fixture(
    profiles: [Option<ExperimentalProfile>; 2],
) -> Result<PilotReport, Box<dyn Error>> {
    let Fixture {
        mut prepared,
        peers,
    } = fixture()?;
    for (slot, profile) in prepared.iter_mut().zip(profiles) {
        slot.profile = profile;
    }
    let (sender, control) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let pilot = PreparedPilot {
        slots: prepared,
        timeout: IO_LIMIT,
        control,
        control_handle: ControlHandle { sender },
    };
    let [first, second] = peers;
    let before_execute = Instant::now();
    let report = std::thread::scope(|scope| {
        let first = scope.spawn(move || serve_relative_peer(first));
        let second = scope.spawn(move || serve_relative_peer(second));
        let result = execute(pilot, ControlSchedule::new(None, None)?);
        let first_result = first.join();
        let second_result = second.join();
        for peer_result in [first_result, second_result] {
            peer_result.map_err(|_| io::Error::other("relative fixture peer panicked"))??;
        }
        Ok::<_, Box<dyn Error>>(result?)
    })?;
    for slot in report.slots() {
        let facts = slot
            .facts()
            .ok_or_else(|| io::Error::other("relative header absent"))?;
        assert!(before_execute <= facts.run_context.origin);
        assert!(facts.run_context.origin <= facts.send_before.monotonic());
    }
    Ok(report)
}

/// Derive midpoint half-ticks directly from original captures and the actual origin.
/// This independent u128 sum does not use the production subtract/halve algorithm.
/// # Errors
/// Preserve unexpected reversed source instants.
/// # Panics
/// Fail if the public whole/half pair differs from the original-capture sum.
fn observed_reference_ticks(
    facts: &TransportFacts,
    reference: ExperimentalReferenceNs,
) -> Result<u128, Box<dyn Error>> {
    let lower = facts
        .send_before
        .monotonic()
        .checked_duration_since(facts.run_context.origin)
        .ok_or_else(|| io::Error::other("relative send before origin"))?
        .as_nanos();
    let upper = facts
        .read_return
        .monotonic()
        .checked_duration_since(facts.run_context.origin)
        .ok_or_else(|| io::Error::other("relative read before origin"))?
        .as_nanos();
    let sum = lower + upper;
    assert_eq!(u128::from(reference.whole_nanoseconds()), sum / 2);
    assert_eq!(u128::from(reference.has_half_nanosecond()), sum % 2);
    Ok(sum)
}

/// Check a retained signed tuple against independently derived original inputs.
/// # Panics
/// Fail if direction, unsigned magnitude or exact original denominator changes.
fn assert_observed_difference(
    value: time_domain::RoundedRationalSeconds,
    row: i128,
    anchor: i128,
    denominator: u64,
) {
    let sign = if row < anchor {
        time_domain::RationalSign::Negative
    } else {
        time_domain::RationalSign::Positive
    };
    assert_eq!(value.sign(), sign);
    assert_eq!(value.numerator_magnitude(), row.abs_diff(anchor));
    assert_eq!(value.denominator().get(), denominator);
}

/// Actual consumers preserve distinct-run and original row/anchor refusal identity.
/// # Errors
/// Preserve fixture/transport failure or unexpected missing refusal/facts.
/// # Panics
/// Fail on lost cause, row-first precedence or changed original acquisition age.
fn check_relative_refusals(
    row: &TransportFacts,
    profile: ExperimentalProfile,
) -> Result<(), Box<dyn Error>> {
    let other = execute_relative_fixture([None, Some(profile)])?;
    let unavailable = other.slots()[0]
        .facts()
        .ok_or_else(|| io::Error::other("unavailable row absent"))?;
    let available = other.slots()[1]
        .facts()
        .ok_or_else(|| io::Error::other("available anchor absent"))?;
    check_observed_measurement(available)?;
    assert!(matches!(
        row.relative_to(available),
        Err(RelativeMeasurementRefusal::DifferentRun)
    ));
    assert!(matches!(
        unavailable.relative_to(available),
        Err(RelativeMeasurementRefusal::RowMeasurement(
            MeasurementRefusal::Unavailable
        ))
    ));
    assert!(matches!(
        available.relative_to(unavailable),
        Err(RelativeMeasurementRefusal::AnchorMeasurement(
            MeasurementRefusal::Unavailable
        ))
    ));
    assert!(matches!(
        unavailable.measurement(),
        Err(MeasurementRefusal::Unavailable)
    ));
    assert!(matches!(
        unavailable.relative_to(unavailable),
        Err(RelativeMeasurementRefusal::RowMeasurement(
            MeasurementRefusal::Unavailable
        ))
    ));
    for reason in [
        unavailable.relative_to(available).err(),
        available.relative_to(unavailable).err(),
    ] {
        let reason = reason.ok_or_else(|| io::Error::other("relative refusal missing"))?;
        assert_eq!(
            reason
                .source()
                .and_then(|source| source.downcast_ref::<MeasurementRefusal>()),
            Some(&MeasurementRefusal::Unavailable)
        );
    }
    assert_eq!(
        product_ok(
            available.measurement(),
            "known-valid retained measurement was refused"
        )?
        .acquisition_age(),
        available
            .processing
            .checked_duration_since(available.read_return.mono_after)
            .ok_or_else(|| io::Error::other("relative retained age reversed"))?
    );
    Ok(())
}

/// Actual public execution connects both original requests to one retained chart.
/// Independent peer literals/original wall nanoseconds determine the phase truth;
/// numeric-only extreme cases remain separately identified in private unit tests.
/// # Errors
/// Preserve real fixture/transport, conditional measurement or reference failures.
/// # Panics
/// Fail on context/request conflation, wrong units/direction, renewed ages,
/// changed original facts, cross-run acceptance or lost measurement refusals.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "Keep the original live pair, both exact deltas and unchanged ages in one consumer control"
)]
fn public_execute_relative_view_retains_actual_common_run_and_refusals()
-> Result<(), Box<dyn Error>> {
    match std::env::var_os(RELATIVE_EXECUTE_WORKER) {
        None => return RelativeExecuteChild::spawn()?.finish(),
        Some(value) if value == "1" => (),
        Some(_) => return Err(io::Error::other("invalid relative execute worker flag").into()),
    }
    let profile = product_ok(
        ExperimentalProfile::new(2_272_060_800, 6_311_433_599, 30_000_000_000),
        "known-valid experimental profile was refused",
    )?;
    let report = execute_relative_fixture([Some(profile); 2])?;
    let row = report.slots()[0]
        .facts()
        .ok_or_else(|| io::Error::other("row absent"))?;
    let anchor = report.slots()[1]
        .facts()
        .ok_or_else(|| io::Error::other("anchor absent"))?;
    check_observed_measurement(row)?;
    check_observed_measurement(anchor)?;
    assert!(!row.same_exchange(anchor));
    assert_ne!(row.peer_endpoint(), anchor.peer_endpoint());
    assert_ne!(row.local_endpoint(), anchor.local_endpoint());
    assert!(Arc::ptr_eq(&row.run_context, &anchor.run_context));
    let ages = [
        product_ok(
            row.measurement(),
            "known-valid retained measurement was refused",
        )?
        .acquisition_age(),
        product_ok(
            anchor.measurement(),
            "known-valid retained measurement was refused",
        )?
        .acquisition_age(),
    ];
    let view = product_ok(
        row.relative_to(anchor),
        "same-run successful measurements lost their relative view",
    )?;
    assert_eq!(
        format!("{view:?}"),
        "ExperimentalRelativeMeasurement { .. }"
    );
    assert_eq!(
        format!("{:?}", view.row_reference()),
        "ExperimentalReferenceNs { .. }"
    );
    assert!(std::ptr::eq(view.row(), row));
    assert!(std::ptr::eq(view.anchor(), anchor));
    let row_ticks = observed_reference_ticks(row, view.row_reference())?;
    let anchor_ticks = observed_reference_ticks(anchor, view.anchor_reference())?;
    assert_observed_difference(
        view.reference_delta_seconds(),
        i128::try_from(row_ticks)?,
        i128::try_from(anchor_ticks)?,
        2_000_000_000,
    );
    let nominal = |facts: &TransportFacts| -> Result<i128, Box<dyn Error>> {
        let (_, _, send) = observed_wall_coordinates(facts.send_before.utc)?;
        let (_, _, read) = observed_wall_coordinates(facts.read_return.utc)?;
        Ok(
            (17_179_869_184_268_435_456_i128 + 17_179_869_184_536_870_912_i128) * 1_000_000_000
                - (send + read) * 4_294_967_296,
        )
    };
    assert_observed_difference(
        view.phase_delta_seconds(),
        nominal(row)?,
        nominal(anchor)?,
        8_589_934_592_000_000_000,
    );
    let reversed = product_ok(
        anchor.relative_to(row),
        "same-run successful measurements lost their relative view",
    )?;
    assert_observed_difference(
        reversed.phase_delta_seconds(),
        nominal(anchor)?,
        nominal(row)?,
        8_589_934_592_000_000_000,
    );
    assert_observed_difference(
        reversed.reference_delta_seconds(),
        i128::try_from(anchor_ticks)?,
        i128::try_from(row_ticks)?,
        2_000_000_000,
    );
    let self_view = product_ok(
        row.relative_to(row),
        "same-run successful measurements lost their relative view",
    )?;
    for zero in [
        self_view.phase_delta_seconds(),
        self_view.reference_delta_seconds(),
    ] {
        assert_eq!(zero.sign(), time_domain::RationalSign::Positive);
        assert_eq!(zero.numerator_magnitude(), 0);
        assert_eq!(zero.seconds().to_bits(), 0);
        assert_eq!(zero.absolute_roundoff_seconds().to_bits(), 0);
    }
    assert_eq!(
        [
            product_ok(
                row.measurement(),
                "known-valid retained measurement was refused"
            )?
            .acquisition_age(),
            product_ok(
                anchor.measurement(),
                "known-valid retained measurement was refused"
            )?
            .acquisition_age()
        ],
        ages
    );
    assert_eq!(row.experimental_profile(), Some(profile));
    assert_eq!(anchor.experimental_profile(), Some(profile));
    check_relative_refusals(row, profile)?;
    Ok(())
}

/// Every ordinary header field survives a real native read, staging and report.
/// High-bit root fields remain uninterpreted raw bits, not signed delay values.
///
/// # Errors
/// Preserve bounded native I/O, wire setup, checked-time and absent-fact failures.
///
/// # Panics
/// Fail if final admission drops any literal metadata or changes capture identity.
#[test]
fn complete_header_survives_actual_staging_and_terminal_projection() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let Fixture { prepared, peers } = fixture()?;
    runtime.block_on(async {
        let [first, second] = prepared;
        let mut slot = live_slot(first)?;
        drop(second);
        let [peer, unused] = peers;
        drop(unused);
        let peer = UdpSocket::from_std(peer)?;
        let deadline = Instant::now()
            .checked_add(MAX_TIMEOUT)
            .ok_or(PilotError::DeadlineOverflow)?;
        let query = send_query(&mut slot, &peer, deadline).await?;
        let mut packet = [0_u8; PACKET_BYTES];
        packet[0] = 0xa4; // LI=2, VN=4, server mode.
        packet[1] = 15;
        packet[2] = 127;
        packet[3] = 128; // Precision -128, retaining the original signed byte.
        packet[4..8].copy_from_slice(&0xffff_0000_u32.to_be_bytes());
        packet[8..12].copy_from_slice(&0x8000_0000_u32.to_be_bytes());
        packet[12..16].copy_from_slice(&0xdead_beef_u32.to_be_bytes());
        packet[16..24].copy_from_slice(&0x1234_5678_9abc_def0_u64.to_be_bytes());
        packet[24..32].copy_from_slice(&query[40..48]);
        packet[32..40].copy_from_slice(&0x0102_0304_0506_0708_u64.to_be_bytes());
        packet[40..48].copy_from_slice(&0x090a_0b0c_0d0e_0f10_u64.to_be_bytes());
        let datagram = response_packet(&slot, &peer, &packet).await?;
        assert_eq!(&datagram.bytes[..datagram.length], &packet);
        let candidate = stage_reply(
            &slot,
            &datagram.bytes[..datagram.length],
            datagram.source,
            ApplicationClockCapture::software_only(datagram.read),
            FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?,
        )
        .map_err(|_| io::Error::other("complete literal metadata did not stage"))?;
        commit_reply(&mut slot, &candidate, Instant::now(), deadline);
        let saved = snapshot_facts(&slot)?;
        let report = slot.into_report(0)?;
        let facts = report
            .facts()
            .ok_or_else(|| io::Error::other("complete header lost its terminal facts"))?;
        check_fact_getters(facts, &saved);
        let header = facts.header();
        assert_eq!(header.leap_indicator(), 2);
        assert_eq!(header.version(), 4);
        assert_eq!(header.mode(), 4);
        assert_eq!(header.stratum(), 15);
        assert_eq!(header.poll(), 127);
        assert_eq!(header.precision(), -128);
        assert_eq!(header.root_delay_bits(), 0xffff_0000);
        assert_eq!(header.root_dispersion_bits(), 0x8000_0000);
        assert_eq!(header.reference_id(), 0xdead_beef);
        assert_eq!(header.reference_timestamp().bits(), 0x1234_5678_9abc_def0);
        assert_eq!(
            header.origin_timestamp().bits(),
            u64::from_be_bytes(query[40..48].try_into()?)
        );
        assert_eq!(header.receive_timestamp().bits(), 0x0102_0304_0506_0708);
        assert_eq!(header.transmit_timestamp().bits(), 0x090a_0b0c_0d0e_0f10);
        assert_eq!(facts.peer_endpoint(), peer.local_addr()?);
        assert_eq!(facts.local_endpoint(), report.local_endpoint());
        Ok::<(), Box<dyn Error>>(())
    })
}

/// Independently express a post-Unix wall reading as rational NTP Q32 ticks.
/// The u64 whole-second and subsecond domains fit the intermediate u128 products.
///
/// # Errors
/// Rejects pre-Unix fixture time or a nonrepresentable signed coordinate.
fn observed_wall_coordinates(wall: SystemTime) -> Result<(i128, u32, i128), Box<dyn Error>> {
    let since_unix = wall.duration_since(std::time::UNIX_EPOCH)?;
    let seconds = u128::from(since_unix.as_secs()) + 2_208_988_800;
    let fraction = u128::from(since_unix.subsec_nanos()) * 4_294_967_296;
    let ticks = seconds * 4_294_967_296 + fraction / 1_000_000_000;
    let remainder = fraction % 1_000_000_000;
    let nanoseconds = seconds * 1_000_000_000 + u128::from(since_unix.subsec_nanos());
    Ok((
        i128::try_from(ticks)?,
        u32::try_from(remainder)?,
        i128::try_from(nanoseconds)?,
    ))
}

/// Independently measure the gap from actual wall progress to each capture bracket.
///
/// # Errors
/// Preserve unsupported actual wall readings and nonrepresentable residuals.
fn observed_capture_gap(facts: &TransportFacts) -> Result<u64, Box<dyn Error>> {
    let ns1 = observed_wall_coordinates(facts.send_before.utc)?.2;
    let mut gap = 0_i128;
    for clock in [facts.send_after, facts.read_return] {
        let ns = observed_wall_coordinates(clock.utc)?.2;
        let lower = i128::try_from(
            clock
                .mono
                .checked_duration_since(facts.send_before.mono_after)
                .ok_or_else(|| io::Error::other("observed lower capture interval reversed"))?
                .as_nanos(),
        )?;
        let upper = i128::try_from(
            clock
                .mono_after
                .checked_duration_since(facts.send_before.mono)
                .ok_or_else(|| io::Error::other("observed upper capture interval reversed"))?
                .as_nanos(),
        )?;
        let wall_delta = ns - ns1;
        gap = gap.max(lower - wall_delta).max(wall_delta - upper);
    }
    Ok(u64::try_from(gap)?)
}

/// Admit actual local captures under this fixture's independently fixed declaration.
/// No product profile, measurement or coherence result supplies this prerequisite.
/// # Errors
/// Keep unsupported chronology, date, representation or observed model gaps raw.
fn observed_measurement_prerequisites(
    captures: &[SoftwareClock; 3],
    processing: Instant,
) -> Result<(), Box<dyn Error>> {
    if processing < captures[2].mono_after {
        return Err(io::Error::other("observed fixture processing precedes capture").into());
    }
    let baseline = captures[0];
    let baseline_wall = observed_wall_coordinates(baseline.utc)?.2;
    let mut previous_after = None;
    for (index, capture) in captures.iter().enumerate() {
        if capture.mono > capture.mono_after
            || previous_after.is_some_and(|previous| previous > capture.mono)
        {
            return Err(io::Error::other("observed fixture capture order unavailable").into());
        }
        previous_after = Some(capture.mono_after);
        let wall = observed_wall_coordinates(capture.utc)?.2;
        if !(2_272_060_800_000_000_000..=6_311_433_599_999_999_999).contains(&wall) {
            return Err(io::Error::other("observed fixture date outside declaration").into());
        }
        if index == 0 {
            continue;
        }
        let lower = i128::try_from(
            capture
                .mono
                .checked_duration_since(baseline.mono_after)
                .ok_or_else(|| io::Error::other("observed fixture lower bound unavailable"))?
                .as_nanos(),
        )?;
        let upper = i128::try_from(
            capture
                .mono_after
                .checked_duration_since(baseline.mono)
                .ok_or_else(|| io::Error::other("observed fixture upper bound unavailable"))?
                .as_nanos(),
        )?;
        let delta = wall
            .checked_sub(baseline_wall)
            .ok_or_else(|| io::Error::other("observed fixture wall progress unavailable"))?;
        let gap = if delta < lower {
            lower.checked_sub(delta)
        } else if delta > upper {
            delta.checked_sub(upper)
        } else {
            Some(0)
        }
        .ok_or_else(|| io::Error::other("observed fixture progress gap unavailable"))?;
        if gap > 30_000_000_000 {
            return Err(io::Error::other("observed fixture exceeded declared allowance").into());
        }
    }
    Ok(())
}

/// Check only this raw fixture oracle with synthetic captures, never facts/reports.
/// # Errors
/// Preserve unavailable synthetic coordinates as raw fixture setup errors.
/// # Panics
/// Require representable date/model endpoints and neighboring chronology/model refusals.
#[test]
fn observed_measurement_prerequisites_keep_broad_date_and_model_boundaries()
-> Result<(), Box<dyn Error>> {
    let origin = Instant::now();
    let capture = |before, after, utc| -> Result<SoftwareClock, Box<dyn Error>> {
        Ok(SoftwareClock {
            mono: origin
                .checked_add(Duration::from_nanos(before))
                .ok_or_else(|| io::Error::other("synthetic observed start unavailable"))?,
            mono_after: origin
                .checked_add(Duration::from_nanos(after))
                .ok_or_else(|| io::Error::other("synthetic observed end unavailable"))?,
            utc,
        })
    };
    // A 100 ns grid retains distinct wall neighbors on Windows `SystemTime` too.
    let processing = origin
        .checked_add(Duration::from_nanos(600))
        .ok_or_else(|| io::Error::other("synthetic observed processing unavailable"))?;
    let lower = std::time::UNIX_EPOCH
        .checked_add(Duration::from_hours(17_520))
        .ok_or_else(|| io::Error::other("synthetic observed lower date unavailable"))?;
    let upper = std::time::UNIX_EPOCH
        .checked_add(Duration::new(4_102_444_799, 999_999_900))
        .ok_or_else(|| io::Error::other("synthetic observed upper date unavailable"))?;
    for utc in [lower, upper] {
        let admitted = [
            capture(0, 100, utc)?,
            capture(200, 300, utc)?,
            capture(400, 500, utc)?,
        ];
        assert!(observed_measurement_prerequisites(&admitted, processing).is_ok());
    }
    for (wall_ns, accepted) in [(30_000_000_500, true), (30_000_000_600, false)] {
        let last_wall = lower
            .checked_add(Duration::from_nanos(wall_ns))
            .ok_or_else(|| io::Error::other("synthetic observed wall step unavailable"))?;
        let captures = [
            capture(0, 100, lower)?,
            capture(200, 300, lower)?,
            capture(400, 500, last_wall)?,
        ];
        assert_eq!(
            observed_measurement_prerequisites(&captures, processing).is_ok(),
            accepted
        );
    }
    let admitted = [
        capture(0, 100, lower)?,
        capture(200, 300, lower)?,
        capture(400, 500, lower)?,
    ];
    let mut reversed = admitted;
    reversed[2] = capture(400, 300, lower)?;
    assert!(observed_measurement_prerequisites(&reversed, processing).is_err());
    let mut overlapping = admitted;
    overlapping[1] = capture(0, 300, lower)?;
    assert!(observed_measurement_prerequisites(&overlapping, processing).is_err());
    assert!(observed_measurement_prerequisites(&admitted, origin).is_err());
    for utc in [
        lower.checked_sub(Duration::from_nanos(100)),
        upper.checked_add(Duration::from_nanos(100)),
    ] {
        let mut outside = admitted;
        outside[0].utc =
            utc.ok_or_else(|| io::Error::other("synthetic observed outside date unavailable"))?;
        assert!(observed_measurement_prerequisites(&outside, processing).is_err());
    }
    Ok(())
}

/// Reconstruct a successful actual-UDP result without production conversion/math.
/// The literal peer readings are NTP second 4,000,000,000 plus 1/16 and 1/8 s.
///
/// # Errors
/// Preserve missing measurement, unsupported actual clock and checked-age failures.
///
/// # Panics
/// Fail on wrong units/sign, substituted token, dropped remainder, age or residual.
fn check_observed_measurement(facts: &TransportFacts) -> Result<(), Box<dyn Error>> {
    assert!(
        facts.header.version() == 4
            && facts.header.mode() == 4
            && facts.header.leap_indicator() == 0
            && facts.header.stratum() == 1
            && facts.header.receive_timestamp().bits() == 0xee6b_2800_1000_0000
            && facts.header.transmit_timestamp().bits() == 0xee6b_2800_2000_0000
            && facts.peer_receive_bits == 0xee6b_2800_1000_0000
            && facts.peer_transmit_bits == 0xee6b_2800_2000_0000
            && facts.peer.ip().is_loopback()
            && facts.peer.port() != 0
            && facts.local.ip().is_loopback()
            && facts.local.port() != 0,
        "observed measurement changed fixed ordinary peer facts"
    );
    observed_measurement_prerequisites(
        &[facts.send_before, facts.send_after, facts.read_return],
        facts.processing,
    )?;
    let measurement = product_ok(
        facts.measurement(),
        "known-valid retained measurement was refused",
    )?;
    let (t1, r1, source_ns1) = observed_wall_coordinates(facts.send_before.utc)?;
    let (t4, r4, source_ns4) = observed_wall_coordinates(facts.read_return.utc)?;
    let t2 = 17_179_869_184_268_435_456_i128;
    let t3 = 17_179_869_184_536_870_912_i128;
    let [a, b, c, d] = measurement.coordinates();
    assert_eq!(
        [a.ticks(), b.ticks(), c.ticks(), d.ticks()],
        [t1, t2, t3, t4]
    );
    assert_eq!(
        measurement.arithmetic().offset().numerator(),
        (t2 - t1) + (t3 - t4)
    );
    assert_eq!(
        measurement.arithmetic().round_trip().numerator(),
        (t4 - t1) - (t3 - t2)
    );
    // Use the original exact wall nanoseconds and literal peer Q32 times.
    // Neither emitted fields nor production Q33/remainder arithmetic is an oracle.
    assert_eq!(
        measurement.nominal_phase().numerator(),
        (t2 + t3) * 1_000_000_000 - (source_ns1 + source_ns4) * 4_294_967_296
    );
    assert_eq!(measurement.nominal_phase().denominator(), 8_589_934_592);
    assert_eq!(
        measurement.nominal_round_trip().numerator(),
        (source_ns4 - source_ns1) * 4_294_967_296 - (t3 - t2) * 1_000_000_000
    );
    assert_eq!(
        measurement.nominal_round_trip().denominator(),
        4_294_967_296
    );
    assert_eq!(measurement.local_fractional_remainders(), [r1, r4]);
    assert_eq!(measurement.declared_limit_ns(), 30_000_000_000);
    assert_eq!(
        measurement.acquisition_age(),
        facts
            .processing
            .checked_duration_since(facts.read_return.mono_after)
            .ok_or_else(|| io::Error::other("actual acquisition age reversed"))?
    );
    assert_eq!(
        measurement.observed_residual_ns(),
        observed_capture_gap(facts)?
    );
    Ok(())
}

/// Decode exactly twenty-two fields from one bounded printable measurement record.
///
/// # Errors
/// Reject noncanonical framing, duplicate/empty fields or any aggregate excess.
fn measurement_record_fields(record: &str) -> Result<BTreeMap<&str, &str>, Box<dyn Error>> {
    if record.len() > 1_024 {
        return Err(io::Error::other("measurement record exceeds its fixture bound").into());
    }
    let line = record
        .strip_suffix('\n')
        .ok_or_else(|| io::Error::other("measurement record has no complete line"))?;
    if !line
        .bytes()
        .all(|byte| byte.is_ascii_graphic() || byte == b' ')
    {
        return Err(io::Error::other("measurement record is not one printable ASCII line").into());
    }
    let mut fields = BTreeMap::new();
    for field in line.split(' ') {
        let (key, value) = field
            .split_once('=')
            .ok_or_else(|| io::Error::other("measurement field has no separator"))?;
        if fields.len() >= 22
            || key.is_empty()
            || value.is_empty()
            || fields.insert(key, value).is_some()
        {
            return Err(io::Error::other("measurement field set is not unique and bounded").into());
        }
    }
    if fields.len() != 22 {
        return Err(io::Error::other("measurement record has an unexpected field count").into());
    }
    Ok(fields)
}

/// Verify the actual shared writer against this run's independently captured truth.
/// No emitted local coordinate, production arithmetic or rounded value is an oracle.
///
/// # Errors
/// Return fixed failures for malformed output or any difference from actual facts.
fn check_actual_measurement_record(
    report: &SlotReport,
    record: &str,
) -> Result<(), Box<dyn Error>> {
    let facts = report
        .facts()
        .ok_or_else(|| io::Error::other("measurement observer has no actual transport facts"))?;
    let fields = measurement_record_fields(record)?;
    let (t1, r1, _) = observed_wall_coordinates(facts.send_before.utc)?;
    let (t4, r4, _) = observed_wall_coordinates(facts.read_return.utc)?;
    let t2 = 17_179_869_184_268_435_456_i128;
    let t3 = 17_179_869_184_536_870_912_i128;
    let age = facts
        .processing
        .checked_duration_since(facts.read_return.mono_after)
        .ok_or_else(|| io::Error::other("measurement observer's actual age reversed"))?;
    let numbers = [
        ("slot", i128::from(report.slot())),
        ("phase_q33", (t2 - t1) + (t3 - t4)),
        ("rtt_q32", (t4 - t1) - (t3 - t2)),
        ("t1_q32", t1),
        ("t2_q32", t2),
        ("t3_q32", t3),
        ("t4_q32", t4),
        ("local_r1", i128::from(r1)),
        ("local_r4", i128::from(r4)),
        ("residual_denominator", 1_000_000_000),
        ("declared_limit_ns", 30_000_000_000),
        (
            "observed_residual_ns",
            i128::from(observed_capture_gap(facts)?),
        ),
        ("age_ns", i128::try_from(age.as_nanos())?),
        (
            "app_wall_elapsed_min_ns",
            i128::try_from((facts.read_return.mono - facts.send_before.mono_after).as_nanos())?,
        ),
        (
            "app_wall_elapsed_max_ns",
            i128::try_from((facts.read_return.mono_after - facts.send_before.mono).as_nanos())?,
        ),
    ];
    for (key, value) in numbers {
        if fields.get(key).copied() != Some(value.to_string().as_str()) {
            return Err(io::Error::other(
                "measurement number differs from independently captured facts",
            )
            .into());
        }
    }
    for (key, value) in [
        ("event", "measurement"),
        ("status", "nominal_software"),
        ("authentication", "none"),
        ("eligible", "0"),
        ("mapping", "declared_experimental_observed_consistent"),
        ("capture", "software_bracketed"),
        ("wire_error", "unknown"),
    ] {
        if fields.get(key).copied() != Some(value) {
            return Err(io::Error::other(
                "measurement qualifier differs from its declared contract",
            )
            .into());
        }
    }
    Ok(())
}

/// Alter only declared numeric fields while retaining a complete bounded record.
/// This fixture helper performs no measurement calculation or source mutation.
///
/// # Errors
/// Reject malformed source output, unknown selected fields or an oversized result.
fn changed_measurement_record(
    record: &str,
    updates: &[(&str, i128)],
) -> Result<String, Box<dyn Error>> {
    let fields = measurement_record_fields(record)?;
    if updates.iter().any(|(key, _)| !fields.contains_key(key)) {
        return Err(io::Error::other("measurement control selected an absent field").into());
    }
    let mut changed = String::new();
    for (key, value) in fields {
        if !changed.is_empty() {
            changed.push(' ');
        }
        changed.push_str(key);
        changed.push('=');
        if let Some((_, replacement)) = updates.iter().find(|(name, _)| *name == key) {
            changed.push_str(&replacement.to_string());
        } else {
            changed.push_str(value);
        }
    }
    changed.push('\n');
    measurement_record_fields(&changed)?;
    Ok(changed)
}

/// Challenge coherent numeric falsification beside the actual shared-writer record.
///
/// # Errors
/// Preserve actual output/parse failures and missing admitted mutation neighbors.
///
/// # Panics
/// Fail if altered coordinates/phase, age or residual pass the actual-fact observer.
fn check_shared_measurement_writer(report: &SlotReport) -> Result<(), Box<dyn Error>> {
    let mut output = Vec::new();
    report.write_measurement(&mut output)?;
    let record = std::str::from_utf8(&output)?;
    check_actual_measurement_record(report, record)?;
    let fields = measurement_record_fields(record)?;
    let numeric = |key| -> Result<i128, Box<dyn Error>> {
        Ok(fields
            .get(key)
            .ok_or_else(|| io::Error::other("measurement control has no numeric field"))?
            .parse()?)
    };
    let coherent = changed_measurement_record(
        record,
        &[
            ("t1_q32", numeric("t1_q32")? + 4_294_967_296),
            ("t4_q32", numeric("t4_q32")? + 4_294_967_296),
            ("phase_q33", numeric("phase_q33")? - 8_589_934_592),
        ],
    )?;
    assert!(check_actual_measurement_record(report, &coherent).is_err());
    let changed_age = changed_measurement_record(record, &[("age_ns", numeric("age_ns")? + 1)])?;
    assert!(check_actual_measurement_record(report, &changed_age).is_err());
    for key in ["app_wall_elapsed_min_ns", "app_wall_elapsed_max_ns"] {
        let changed_elapsed: String =
            changed_measurement_record(record, &[(key, numeric(key)? + 1)])?;
        assert!(check_actual_measurement_record(report, &changed_elapsed).is_err());
    }
    let residual = numeric("observed_residual_ns")? + 1;
    if residual > numeric("declared_limit_ns")? {
        return Err(
            io::Error::other("residual observer control has no admitted upper neighbor").into(),
        );
    }
    let changed_residual =
        changed_measurement_record(record, &[("observed_residual_ns", residual)])?;
    assert!(check_actual_measurement_record(report, &changed_residual).is_err());
    check_actual_measurement_record(report, record)?;
    Ok(())
}

/// A bounded sink that preserves its accepted prefix before a fixed I/O failure.
struct PartialMeasurementSink {
    /// Bytes actually accepted before the fixed sink closes.
    written: Vec<u8>,
    /// Exact maximum accepted bytes, independent of formatter chunk boundaries.
    limit: usize,
}

impl io::Write for PartialMeasurementSink {
    /// Accept only the remaining prefix; later nonempty writes fail unchanged.
    ///
    /// # Errors
    /// Returns the fixed broken-pipe cause once the allowed prefix is complete.
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }
        let available = self.limit.saturating_sub(self.written.len());
        if available == 0 {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "fixture measurement sink is closed",
            ));
        }
        let accepted = available.min(bytes.len());
        self.written.extend_from_slice(&bytes[..accepted]);
        Ok(accepted)
    }

    /// Complete the inert sink's no-op flush without altering accepted bytes.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Fail the actual measurement writer partway, preserving its captured facts.
/// A restored healthy sink must still emit the independently expected record.
///
/// # Errors
/// Preserves missing facts, unavailable measurement or restored-sink output errors.
///
/// # Panics
/// Fails if the writer hides the partial failure, completes its prefix as a record,
/// or alters any original capture, header, model, identity or measurement.
fn check_partial_measurement_write_failure(
    report: &SlotReport,
    saved: &TransportFacts,
) -> Result<(), Box<dyn Error>> {
    let mut sink = PartialMeasurementSink {
        written: Vec::new(),
        limit: 17,
    };
    let result = report.write_measurement(&mut sink);
    assert_eq!(
        result.err().map(|error| error.kind()),
        Some(io::ErrorKind::BrokenPipe)
    );
    assert_eq!(sink.written.as_slice(), b"event=measurement");
    assert!(!sink.written.contains(&b'\n'));
    let facts = report
        .facts()
        .ok_or_else(|| io::Error::other("failed writer discarded actual measurement facts"))?;
    for (actual, original) in [
        (facts.send_before, saved.send_before),
        (facts.send_after, saved.send_after),
        (facts.read_return, saved.read_return),
    ] {
        assert_eq!(actual.mono, original.mono);
        assert_eq!(actual.utc, original.utc);
        assert_eq!(actual.mono_after, original.mono_after);
    }
    assert_eq!(facts.processing, saved.processing);
    assert_eq!(facts.peer_receive_bits, saved.peer_receive_bits);
    assert_eq!(facts.peer_transmit_bits, saved.peer_transmit_bits);
    assert_eq!(facts.header, saved.header);
    assert_eq!(facts.peer, saved.peer);
    assert_eq!(facts.local, saved.local);
    assert!(Arc::ptr_eq(&facts.identity, &saved.identity));
    assert_eq!(facts.profile, saved.profile);
    assert_eq!(facts.measurement, saved.measurement);
    let mut restored = Vec::new();
    report.write_measurement(&mut restored)?;
    check_actual_measurement_record(report, std::str::from_utf8(&restored)?)?;
    Ok(())
}

/// Actual UDP captures, rather than sleeps, determine this measurement's oracle.
/// The explicit finite date scope is pinned independently of observed host time.
///
/// # Errors
/// Preserve unavailable host/profile, native I/O, framing and measurement evidence.
///
/// # Panics
/// Fail if the returned checked measurement disagrees with captured rational facts.
#[test]
fn real_udp_measurement_matches_independent_captured_coordinates() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let Fixture { prepared, peers } = fixture()?;
    runtime.block_on(async {
        let [first, second] = prepared;
        let mut slot = live_slot(first)?;
        drop(second);
        slot.profile = Some(product_ok(
            ExperimentalProfile::new(2_272_060_800, 6_311_433_599, 30_000_000_000),
            "known-valid experimental profile was refused",
        )?);
        let [peer, unused] = peers;
        drop(unused);
        let peer = UdpSocket::from_std(peer)?;
        let deadline = Instant::now()
            .checked_add(MAX_TIMEOUT)
            .ok_or(PilotError::DeadlineOverflow)?;
        let query = send_query(&mut slot, &peer, deadline).await?;
        let mut packet = [0_u8; PACKET_BYTES];
        packet[0] = 0x24;
        packet[1] = 1;
        packet[24..32].copy_from_slice(&query[40..48]);
        packet[32..40].copy_from_slice(&0xee6b_2800_1000_0000_u64.to_be_bytes());
        packet[40..48].copy_from_slice(&0xee6b_2800_2000_0000_u64.to_be_bytes());
        let received = response_packet(&slot, &peer, &packet).await?;
        let candidate = stage_reply(
            &slot,
            &received.bytes[..received.length],
            received.source,
            ApplicationClockCapture::software_only(received.read),
            FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?,
        )
        .map_err(|_| io::Error::other("actual measurement reply did not stage"))?;
        commit_reply(&mut slot, &candidate, Instant::now(), deadline);
        let facts = snapshot_facts(&slot)?;
        check_observed_measurement(&facts)?;
        let report = slot.into_report(0)?;
        let projected = report
            .facts()
            .ok_or_else(|| io::Error::other("actual measurement absent after owner consumption"))?;
        assert!(projected.same_exchange(&facts));
        check_observed_measurement(projected)?;
        check_shared_measurement_writer(&report)?;
        check_partial_measurement_write_failure(&report, &facts)?;
        Ok::<(), Box<dyn Error>>(())
    })
}

/// A diagnosed numerical refusal still consumes the correlated request once.
/// A later profile selection and matching reply cannot reopen that native owner.
///
/// # Errors
/// Preserve actual setup, profile, bounded native I/O and framing failures.
///
/// # Panics
/// Fail if missing mapping is numeric zero or a late reply replaces its history.
#[test]
fn measurement_refusal_consumes_the_correlated_request_once() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    let Fixture { prepared, peers } = fixture()?;
    runtime.block_on(async {
        let [first, second] = prepared;
        let mut slot = live_slot(first)?;
        drop(second);
        let [peer, unused] = peers;
        drop(unused);
        let peer = UdpSocket::from_std(peer)?;
        let deadline = Instant::now()
            .checked_add(MAX_TIMEOUT)
            .ok_or(PilotError::DeadlineOverflow)?;
        let query = send_query(&mut slot, &peer, deadline).await?;
        let received = response(&slot, &peer, &query, 1, false).await?;
        let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
        let candidate = stage_reply(
            &slot,
            &received.bytes[..received.length],
            received.source,
            ApplicationClockCapture::software_only(received.read),
            limits,
        )
        .map_err(|_| io::Error::other("transport-only reply did not stage"))?;
        commit_reply(&mut slot, &candidate, Instant::now(), deadline);
        let original = snapshot_facts(&slot)?;
        assert!(matches!(
            original.measurement(),
            Err(MeasurementRefusal::Unavailable)
        ));
        slot.profile = Some(product_ok(
            ExperimentalProfile::new(2_272_060_800, 6_311_433_599, 30_000_000_000),
            "known-valid experimental profile was refused",
        )?);
        let late = response(&slot, &peer, &query, 1, false).await?;
        assert!(matches!(
            stage_reply(
                &slot,
                &late.bytes[..late.length],
                late.source,
                ApplicationClockCapture::software_only(late.read),
                limits
            ),
            Err(Rejection::NoPending)
        ));
        commit_reply(&mut slot, &candidate, Instant::now(), deadline);
        let retained = snapshot_facts(&slot)?;
        assert!(matches!(
            retained.measurement(),
            Err(MeasurementRefusal::Unavailable)
        ));
        check_fact_getters(&retained, &original);
        Ok::<(), Box<dyn Error>>(())
    })
}

/// Produce a genuine stopped-slot report after both Rust socket owners are dropped.
/// No packet is sent; this reports Rust drop return, not native AFD completion.
/// The caller has already entered its owned I/O-enabled runtime.
///
/// # Errors
/// Preserve actual registration or terminal-report construction failures.
fn stopped_report(prepared: [PreparedSlot; 2]) -> Result<RetiredPilot, PilotError> {
    let started = Instant::now();
    let deadline: Instant = started
        .checked_add(MAX_TIMEOUT)
        .ok_or(PilotError::DeadlineOverflow)?;
    let [a, b] = prepared;
    let mut slots = live_pair([a, b])?;
    retire_for_control(
        &mut slots,
        Control {
            stop: true,
            epoch: 0,
        },
    );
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

/// Exercise the actual publication boundary with deterministic terminal readings.
/// The two slots may finish in either order. No socket or clock adjustment is needed.
///
/// # Errors
/// Preserve a failed time construction or unexpected rejection of an ordered report.
///
/// # Panics
/// Fail on an early timeout, a reversed reading or elapsed time that omits cleanup.
#[test]
fn pilot_completion_encloses_both_terminals_and_socket_drop() -> Result<(), PilotError> {
    let started: Instant = Instant::now();
    let at = |nanos: u64| {
        started
            .checked_add(Duration::from_nanos(nanos))
            .ok_or(PilotError::DeadlineOverflow)
    };
    let deadline: Instant = at(10)?;
    let drop_at: Instant = at(11)?;
    let pilot = |terminals: [Instant; 2]| RetiredPilot {
        started,
        deadline,
        sockets_drop_returned: drop_at,
        slots: [0_u8, 1].map(|slot| SlotReport {
            slot,
            local: SocketAddr::from(([127, 0, 0, 1], 41000 + u16::from(slot))),
            outcome: TerminalOutcome::Stopped,
            terminal_at: terminals[usize::from(slot)],
            send_disposition: SendDisposition::NotInvoked,
            confirmed_send_timing: None,
            first_correlated_response_timing: None,
            received: 0,
            rejected: 0,
            last_rejection: None,
        }),
    };
    let before: Instant = started
        .checked_sub(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    for terminals in [[started, drop_at], [drop_at, started]] {
        let report: PilotReport = pilot(terminals).complete_at(drop_at)?;
        assert_eq!(report.done_elapsed_ns(), 11);
        assert_eq!(report.socket_drop_returned(), drop_at);
        for completed in [before, deadline] {
            assert!(matches!(
                pilot(terminals).complete_at(completed),
                Err(PilotError::InternalState)
            ));
        }
    }
    let late: Instant = at(12)?;
    for terminals in [
        [before, started],
        [started, before],
        [late, started],
        [started, late],
    ] {
        assert!(matches!(
            pilot(terminals).complete_at(late),
            Err(PilotError::InternalState)
        ));
    }
    // Stop can retain send and selected response readings without a header.
    // Check each lower bound independently. The cutoff is a future limit.
    for slot in [0, 1] {
        let stopped = |sent: Instant, captured: Option<Instant>| -> RetiredPilot {
            let mut retired: RetiredPilot = pilot([deadline, deadline]);
            let report: &mut SlotReport = &mut retired.slots[slot];
            report.send_disposition = SendDisposition::ConfirmedComplete;
            report.confirmed_send_timing = Some(ConfirmedSendTiming {
                before: [sent, started],
                after: [started; 2],
            });
            report.first_correlated_response_timing =
                captured.map(|opening: Instant| -> CorrelatedResponseTiming {
                    CorrelatedResponseTiming {
                        capture: [opening, started],
                        cutoff: deadline,
                    }
                });
            retired
        };
        assert_eq!(
            stopped(started, Some(started))
                .complete_at(drop_at)?
                .done_elapsed_ns(),
            11
        );
        for reversed in [stopped(before, None), stopped(started, Some(before))] {
            assert!(matches!(
                reversed.complete_at(drop_at),
                Err(PilotError::InternalState)
            ));
        }
    }
    let mut timeout: RetiredPilot = pilot([started, deadline]);
    timeout.slots[1].outcome = TerminalOutcome::Timeout;
    assert_eq!(timeout.complete_at(late)?.done_elapsed_ns(), 12);
    let mut early: RetiredPilot = pilot([at(9)?, started]);
    early.slots[0].outcome = TerminalOutcome::Timeout;
    assert!(matches!(
        early.complete_at(late),
        Err(PilotError::InternalState)
    ));
    // The send readiness budget can be exhausted before the request deadline.
    let mut budget: RetiredPilot = pilot([at(9)?, started]);
    budget.slots[0].outcome = TerminalOutcome::Budget;
    budget.slots[0].send_disposition = SendDisposition::InvokedUnconfirmed;
    assert_eq!(budget.complete_at(late)?.done_elapsed_ns(), 12);
    Ok(())
}

/// Require independent redacted summaries for all three completed result positions.
/// The input native codes are synthetic representations, not induced OS failures.
///
/// # Errors
/// Reject a missing aggregate or typed native cause instead of assuming success.
///
/// # Panics
/// Fail if cleanup combines, swaps or drops either error or its typed native cause.
fn check_completed_cleanup_error(error: PilotError, mask: u8) -> Result<(), Box<dyn Error>> {
    let PilotError::ControlCleanup {
        primary,
        stop,
        invalidate,
    } = error
    else {
        return Err(
            io::Error::other("completed cleanup error lost its structured aggregate").into(),
        );
    };
    for (summary, present, expected_code, native_code) in [
        (primary, mask & 4 != 0, "bind_io", 5),
        (stop, mask & 1 != 0, "nonblocking_io", 6),
        (invalidate, mask & 2 != 0, "local_address_io", 7),
    ] {
        assert_eq!(summary.is_some(), present);
        if let Some(summary) = summary {
            assert_eq!(summary.code(), expected_code);
            let cause = summary
                .native_cause()
                .ok_or_else(|| io::Error::other("completed result lost its captured cause"))?;
            assert_eq!(cause.native_code(), Some(native_code));
            assert_eq!(
                cause.kind(),
                io::Error::from_raw_os_error(native_code).kind()
            );
        }
    }
    Ok(())
}

/// Every combination of completed cleanup results preserves distinct primary causes.
/// Errors here are synthetic result inputs; actual task reaping stays in `run_owned`.
/// Healthy primary payloads contain real owned sockets whose Rust drops returned.
///
/// # Errors
/// Preserve actual fixture/runtime/report construction failures.
///
/// # Panics
/// Fail if either cleanup alone is ignored, a primary failure becomes success,
/// or successful cleanup replaces the original report's endpoint/history payload.
#[test]
fn completed_cleanup_results_preserve_primary_and_each_independent_error()
-> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()?;
    for mask in 0_u8..8 {
        let Fixture {
            prepared,
            peers: _peers,
        } = fixture()?;
        let locals = [prepared[0].local, prepared[1].local];
        runtime.block_on(async {
            let report = stopped_report(prepared)?;
            let primary = if mask & 4 != 0 {
                Err(PilotError::Bind(IoCause::capture(
                    &io::Error::from_raw_os_error(5),
                )))
            } else {
                Ok(report)
            };
            let stop = if mask & 1 != 0 {
                Err(PilotError::Nonblocking(IoCause::capture(
                    &io::Error::from_raw_os_error(6),
                )))
            } else {
                Ok(())
            };
            let invalidate = if mask & 2 != 0 {
                Err(PilotError::LocalAddress(IoCause::capture(
                    &io::Error::from_raw_os_error(7),
                )))
            } else {
                Ok(())
            };
            let result = finish_run(primary, stop, invalidate);
            if mask & 3 != 0 {
                check_completed_cleanup_error(
                    result
                        .err()
                        .ok_or_else(|| io::Error::other("cleanup failure returned success"))?,
                    mask,
                )?;
            } else if mask == 4 {
                assert!(
                    matches!(result, Err(PilotError::Bind(cause)) if cause.native_code() == Some(5))
                );
            } else {
                let report: PilotReport = result?.complete_at(Instant::now())?;
                for (index, slot) in report.slots().iter().enumerate() {
                    assert_eq!(slot.local_endpoint(), locals[index]);
                    assert_eq!(slot.status(), Status::Stopped);
                    assert!(!slot.sent());
                    assert_eq!((slot.received(), slot.rejected()), (0, 0));
                }
            }
            Ok::<(), Box<dyn Error>>(())
        })?;
    }
    Ok(())
}
