// SPDX-License-Identifier: GPL-2.0-only
//! Real loopback controls for the ordered round's TCP worker handoff.

use super::{
    ExchangeError, ExchangeTransport, OrderedRound, PEERS, PendingConnect, ProbeProgress,
    RetryBinding, RetryRoundPeer, RetryState, RootKey, RoundControl, RoundError, RoundStatus,
    Withdrawal,
    date_tests::{Operator, SignedFrames},
    round_cutoff,
};
use crate::{
    native_network_job::{CUSTODY_FIXTURE, JoinWitness, NativeJob, NativeJobError, Settlement},
    roughtime::{
        exchange::{PendingExchange, RoundAuthority, retry::RetryRoute},
        interval::IntervalPolicy,
        round::recovery::{ControlledRecovery, RecoveryControl, RecoveryDatePolicy, RecoveryRound},
    },
};
use ed25519_dalek::SigningKey;
use std::{
    error::Error,
    fmt::Debug,
    io::{self, Read},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket},
    num::{NonZeroU32, NonZeroU64},
    sync::{
        MutexGuard,
        mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError},
    },
    task::Poll,
    time::{Duration, Instant},
};
use time_domain::{EraWindow, LeapDateScope, LeapKnowledge, bundled_leap_knowledge};
use tokio::{
    runtime::{Builder, Runtime},
    sync::oneshot,
    time::{sleep, sleep_until, timeout},
};

/// Independent bound on worker and observer waits in this fixture.
const WATCHDOG: Duration = Duration::from_secs(3);
/// The first charged retry floor begins after the actual worker is joined.
const FIRST_RETRY_WAIT: Duration = Duration::from_secs(1);

/// A fixture or unexpected product outcome.
type TestResult<T> = Result<T, Box<dyn Error>>;

/// Retain the observed typed cause when an expected fixture action refuses.
///
/// # Errors
/// Returns the unexpected refusal as a test failure.
fn checked<T, E: Debug>(result: Result<T, E>) -> TestResult<T> {
    result.map_err(|error| format!("unexpected TCP worker fixture outcome: {error:?}").into())
}

/// Produce distinct valid roots without depending on the admitted response parser.
///
/// # Errors
/// Returns an unexpected root constructor refusal.
fn fixture_root(seed: u8) -> TestResult<RootKey> {
    let key: SigningKey = SigningKey::from_bytes(&[seed; 32]);
    checked(RootKey::from_bytes(key.verifying_key().as_bytes()))
}

/// Select test aliases. The first endpoint is the only listener used by the round.
fn routes(first: SocketAddr) -> [SocketAddr; PEERS] {
    [
        first,
        SocketAddr::from(([127, 0, 0, 2], first.port())),
        SocketAddr::from(([127, 0, 0, 3], first.port())),
    ]
}

/// Admit independent retry states even when two rounds share the fixture roots.
///
/// # Errors
/// Returns an original binding refusal.
fn bindings(
    roots: &[RootKey; PEERS],
    endpoints: [SocketAddr; PEERS],
) -> TestResult<[RetryBinding<'_>; PEERS]> {
    let [first, second, third]: [SocketAddr; PEERS] = endpoints;
    let port: u16 = first.port();
    Ok([
        checked(RetryBinding::new(
            &roots[0],
            [first, SocketAddr::from(([127, 0, 0, 4], port))],
        ))?,
        checked(RetryBinding::new(
            &roots[1],
            [second, SocketAddr::from(([127, 0, 0, 5], port))],
        ))?,
        checked(RetryBinding::new(
            &roots[2],
            [third, SocketAddr::from(([127, 0, 0, 6], port))],
        ))?,
    ])
}

/// Start a bound fixture round whose first leg uses the Engine's TCP worker.
///
/// # Errors
/// Returns an unexpected selection or round refusal.
fn tcp_round<'a>(
    control: &'a RoundControl,
    recovery: Option<&'a RecoveryControl>,
    bindings: &'a mut [RetryBinding<'_>; PEERS],
    endpoints: [SocketAddr; PEERS],
) -> TestResult<OrderedRound<'a>> {
    let [first, second, third]: &mut [RetryBinding<'_>; PEERS] = bindings;
    let groups: [NonZeroU64; PEERS] = [
        NonZeroU64::MIN,
        NonZeroU64::new(2).ok_or("zero second fixture group")?,
        NonZeroU64::new(3).ok_or("zero third fixture group")?,
    ];
    let peers: [RetryRoundPeer<'_>; PEERS] = [
        checked(RetryRoundPeer::new(
            first,
            endpoints[0],
            groups[0],
            groups[0],
        ))?,
        checked(RetryRoundPeer::new(
            second,
            endpoints[1],
            groups[1],
            groups[1],
        ))?,
        checked(RetryRoundPeer::new(
            third,
            endpoints[2],
            groups[2],
            groups[2],
        ))?,
    ];
    let mut round: OrderedRound<'_> = if let Some(parent) = recovery {
        let cutoff: Instant = checked(round_cutoff(WATCHDOG, WATCHDOG))?;
        checked(OrderedRound::start_bound_until(
            control,
            Some(parent),
            peers,
            cutoff,
            WATCHDOG,
        ))?
    } else {
        checked(OrderedRound::new_with_retry(
            control, peers, WATCHDOG, WATCHDOG,
        ))?
    };
    round.tcp_slot = Some(0);
    round.worker_connect = true;
    Ok(round)
}

/// Establish a real stream but withhold it from the round until the fixture releases it.
///
/// # Errors
/// Returns a native connect failure or a closed or timed out fixture gate.
fn gated_connection(
    endpoint: SocketAddr,
    remaining: Duration,
    entered: oneshot::Sender<()>,
    release: &Receiver<()>,
) -> io::Result<TcpStream> {
    let stream: TcpStream = TcpStream::connect_timeout(&endpoint, remaining)?;
    entered
        .send(())
        .map_err(|()| io::Error::other("worker observer disappeared"))?;
    release.recv_timeout(WATCHDOG).map_err(io::Error::other)?;
    Ok(stream)
}

/// Observe worker progress, then withdraw the round while the connected worker is held.
///
/// # Errors
/// Returns a watchdog, fixture, or unexpected round failure.
///
/// # Panics
/// Panics if the worker inherits an authority lock or an inactive round can accept its stream.
async fn stop_waiting_round(
    round: &mut OrderedRound<'_>,
    control: &RoundControl,
    endpoint: SocketAddr,
    entered: oneshot::Sender<()>,
    observed: oneshot::Receiver<()>,
    released: Receiver<()>,
) -> TestResult<()> {
    let selected: SocketAddr = checked(round.start_next_with(move |peer, remaining| {
        gated_connection(peer, remaining, entered, &released)
    }))?;
    assert_eq!(selected, endpoint);
    timeout(WATCHDOG, observed).await??;
    assert!(matches!(round.poll(), Ok(ProbeProgress::Waiting)));
    checked(control.withdraw(Withdrawal::Stop))?;
    assert!(matches!(
        round.poll(),
        Err(RoundError::Withdrawn(Withdrawal::Stop))
    ));
    assert!(round.receipt(0).is_none());
    Ok(())
}

/// After releasing the first worker, reap it through normal admission and drive a successor.
///
/// # Errors
/// Returns a distinct observer watchdog or unexpected start or withdrawal refusal.
///
/// # Panics
/// Panics if the successor uses another route or stays active after Stop.
async fn run_successor(
    bindings: &mut [RetryBinding<'_>; PEERS],
    endpoints: [SocketAddr; PEERS],
    listener: &TcpListener,
) -> TestResult<()> {
    let start: Instant = Instant::now();
    loop {
        let control: RoundControl = RoundControl::new();
        let mut round: OrderedRound<'_> = tcp_round(&control, None, bindings, endpoints)?;
        match round.start_next() {
            Ok(selected) => {
                assert_eq!(selected, endpoints[0]);
                observe_successor(|| round.poll(), listener).await?;
                checked(control.withdraw(Withdrawal::Stop))?;
                assert!(matches!(
                    round.poll(),
                    Err(RoundError::Withdrawn(Withdrawal::Stop))
                ));
                return Ok(());
            }
            Err(RoundError::Exchange(ExchangeError::ConnectBusy)) if start.elapsed() < WATCHDOG => {
                drop(round);
                sleep(Duration::from_millis(1)).await;
            }
            Err(error) => return checked(Err(error)),
        }
    }
}

/// Require the actual successor to adopt its original stream and send a request.
///
/// # Errors
/// Returns a native, round or fixture watchdog failure.
///
/// # Panics
/// Panics on premature publication or an invalid request prefix.
async fn observe_successor(
    mut poll: impl FnMut() -> Result<ProbeProgress, RoundError>,
    listener: &TcpListener,
) -> TestResult<()> {
    let mut peer: Option<TcpStream> = None;
    let mut request: [u8; 1_036] = [0; 1_036];
    let mut received: usize = 0;
    let start: Instant = Instant::now();
    while start.elapsed() < WATCHDOG {
        assert_eq!(checked(poll())?, ProbeProgress::Waiting);
        if peer.is_none() {
            match listener.accept() {
                Ok((accepted, _)) => {
                    accepted.set_nonblocking(true)?;
                    peer = Some(accepted);
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => (),
                Err(error) => return Err(error.into()),
            }
        }
        if let Some(accepted) = peer.as_mut() {
            match accepted.read(&mut request[received..]) {
                Ok(0) => return Err("successor stream closed before sending a request".into()),
                Ok(count) => {
                    received += count;
                    if received == request.len() {
                        assert_eq!(request.first_chunk::<8>(), Some(b"ROUGHTIM"));
                        return Ok(());
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => (),
                Err(error) => return Err(error.into()),
            }
        }
        sleep(Duration::from_millis(1)).await;
    }
    Err("successor did not send before the fixture watchdog".into())
}

/// A connected worker retains the process lane and original retry state through Stop.
///
/// # Errors
/// Returns a native, round or fixture watchdog failure.
///
/// # Panics
/// Panics on premature lane or retry release, missing retirement, or any retired request bytes.
#[test]
fn stopped_connect_keeps_worker_and_retry_until_retired() -> TestResult<()> {
    let _fixture: MutexGuard<'_, ()> = CUSTODY_FIXTURE
        .lock()
        .map_err(|_| "native worker fixture unavailable")?;
    let original: TcpListener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let successor: TcpListener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    original.set_nonblocking(true)?;
    successor.set_nonblocking(true)?;
    let original_routes: [SocketAddr; PEERS] = routes(original.local_addr()?);
    let next_routes: [SocketAddr; PEERS] = routes(successor.local_addr()?);
    let roots: [RootKey; PEERS] = [fixture_root(19)?, fixture_root(23)?, fixture_root(29)?];
    let mut original_bindings: [RetryBinding<'_>; PEERS] = bindings(&roots, original_routes)?;
    let mut next_bindings: [RetryBinding<'_>; PEERS] = bindings(&roots, next_routes)?;
    let runtime: Runtime = Builder::new_current_thread().enable_time().build()?;

    let control: RoundControl = RoundControl::new();
    let mut round: OrderedRound<'_> =
        tcp_round(&control, None, &mut original_bindings, original_routes)?;
    let (entered, observed): (oneshot::Sender<()>, oneshot::Receiver<()>) = oneshot::channel();
    let (release, released): (Sender<()>, Receiver<()>) = mpsc::channel();
    runtime.block_on(stop_waiting_round(
        &mut round,
        &control,
        original_routes[0],
        entered,
        observed,
        released,
    ))?;
    drop(round);
    let replacement: RetryRoute = checked(RetryRoute::new(next_routes[0], ExchangeTransport::Udp))?;
    assert!(matches!(
        original_bindings[0].replace_routes(replacement, None),
        Err(ExchangeError::RetryInFlight)
    ));
    let (_, retry): (&RootKey, &mut RetryState) =
        checked(original_bindings[0].selection(original_routes[0], ExchangeTransport::Udp))?;
    assert!(matches!(
        retry.check(Instant::now()),
        Err(ExchangeError::RetryInFlight)
    ));

    let contender: RoundControl = RoundControl::new();
    let mut busy: OrderedRound<'_> = tcp_round(&contender, None, &mut next_bindings, next_routes)?;
    assert!(matches!(
        runtime.block_on(async { busy.start_next() }),
        Err(RoundError::Exchange(ExchangeError::ConnectBusy))
    ));
    assert!(matches!(successor.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock));
    drop(busy);

    let (mut abandoned, _): (TcpStream, SocketAddr) = original.accept()?;
    abandoned.set_nonblocking(true)?;
    let mut byte: [u8; 1] = [0];
    assert!(
        matches!(abandoned.read(&mut byte), Err(error) if error.kind() == io::ErrorKind::WouldBlock)
    );
    let release_at: Instant = Instant::now();
    release.send(())?;

    runtime.block_on(run_successor(&mut next_bindings, next_routes, &successor))?;
    let Err(ExchangeError::RetryDeferred { until }): Result<(), ExchangeError> =
        retry.check(release_at)
    else {
        return Err("missing retry floor from the original worker".into());
    };
    assert!(
        until
            >= release_at
                .checked_add(FIRST_RETRY_WAIT)
                .ok_or("fixture wait")?
    );
    checked(original_bindings[0].replace_routes(replacement, None))?;
    let (_, replaced): (&RootKey, &mut RetryState) =
        checked(original_bindings[0].selection(next_routes[0], ExchangeTransport::Udp))?;
    assert!(matches!(
        replaced.check(release_at),
        Err(ExchangeError::RetryDeferred { until: actual }) if actual == until
    ));
    abandoned.set_nonblocking(false)?;
    abandoned.set_read_timeout(Some(WATCHDOG))?;
    assert_eq!(abandoned.read(&mut byte)?, 0);
    Ok(())
}

/// Which original authority acknowledges Stop before the worker claims dispatch.
#[derive(Clone, Copy)]
enum StopAuthority {
    /// The child round control.
    Round,
    /// The exact parent recovery control.
    Recovery,
}

/// Preserve a real UDP failure floor on the binding that will next be used for TCP.
///
/// # Errors
/// Returns fixture socket failure or a missing scheduled retry.
///
/// # Panics
/// Panics if the independently observed UDP send is incomplete.
fn prior_retry_floor(binding: &mut RetryBinding<'_>, socket: &UdpSocket) -> TestResult<Instant> {
    let endpoint: SocketAddr = socket.local_addr()?;
    socket.set_read_timeout(Some(WATCHDOG))?;
    let authority: RoundAuthority = RoundAuthority::new();
    let pending: PendingExchange<'_> = checked(PendingExchange::send_with_retry(
        &authority, binding, endpoint, WATCHDOG,
    ))?;
    let mut packet: [u8; 1036] = [0; 1036];
    let (length, _): (usize, SocketAddr) = socket.recv_from(&mut packet)?;
    assert_eq!(length, packet.len());
    let before_retirement: Instant = Instant::now();
    drop(pending);
    let (_, retry): (&RootKey, &mut RetryState) =
        checked(binding.selection(endpoint, ExchangeTransport::Tcp))?;
    match retry.check(before_retirement) {
        Err(ExchangeError::RetryDeferred { until }) => Ok(until),
        other => Err(format!("missing charged UDP retry floor: {other:?}").into()),
    }
}

/// Supply a valid date policy to issue the original recovery authority.
///
/// # Errors
/// Returns an unexpected refusal of the literal fixture policy.
fn worker_date_policy<'a>(calendar: &'a LeapKnowledge<'a>) -> TestResult<RecoveryDatePolicy<'a>> {
    let rate: NonZeroU32 = NonZeroU32::new(1_000_000_000).ok_or("zero fixture rate")?;
    let interval: IntervalPolicy = checked(IntervalPolicy::new(
        [rate; 2],
        Duration::ZERO,
        WATCHDOG,
        WATCHDOG,
    ))?;
    let ticks_per_second: i128 = 1_i128 << 32;
    let earliest: i128 = 3_900_000_000 * ticks_per_second;
    let scope: LeapDateScope = checked(LeapDateScope::new(EraWindow::new(
        earliest,
        earliest + ticks_per_second,
    )?))?;
    Ok(RecoveryDatePolicy::new(interval, scope, calendar))
}

/// Observe cancellation in the original worker before the round can retire it.
///
/// # Errors
/// Returns unexpected settlement or a fixture watchdog failure.
async fn join_dispatch_refusal(round: &mut OrderedRound<'_>) -> TestResult<()> {
    let pending: &mut PendingConnect<'_> = round
        .pending_connect
        .as_mut()
        .ok_or("missing reserved worker")?;
    timeout(WATCHDOG, async {
        loop {
            match pending.try_join() {
                Poll::Ready(Err(ExchangeError::Spent)) => return Ok(()),
                Poll::Ready(other) => {
                    return Err(format!("unexpected pre-dispatch settlement: {other:?}").into());
                }
                Poll::Pending => sleep(Duration::from_millis(1)).await,
            }
        }
    })
    .await?
}

/// Check both edges of the original UDP debt after an uncharged TCP attempt.
///
/// # Errors
/// Returns a binding, clock arithmetic or retry failure.
///
/// # Panics
/// Panics if the TCP attempt changed the original floor.
fn check_prior_floor(
    binding: &mut RetryBinding<'_>,
    endpoint: SocketAddr,
    floor: Instant,
) -> TestResult<()> {
    let (_, retry): (&RootKey, &mut RetryState) =
        checked(binding.selection(endpoint, ExchangeTransport::Tcp))?;
    let before_floor: Instant = floor
        .checked_sub(Duration::from_nanos(1))
        .ok_or("unrepresentable prior floor predecessor")?;
    assert!(matches!(
        retry.check(before_floor),
        Err(ExchangeError::RetryDeferred { until }) if until == floor
    ));
    checked(retry.check(floor))
}

/// Two worker samples that must leave a still-current dispatch unclaimed.
#[derive(Clone, Copy, Debug)]
enum DispatchRefusal {
    /// Still after the UDP floor, but one tick earlier than the scheduler's successful check.
    Reversed,
    /// Exactly the original exclusive cutoff.
    AtCutoff,
}

/// Reach the real worker and join it through the round before inspecting the unchanged debt.
///
/// # Errors
/// Returns a fixture failure, watchdog expiry or an unexpected dispatch result.
///
/// # Panics
/// Panics if a refused dispatch charges the peer, connects, publishes or leaves work pending.
async fn check_dispatch_clocks(
    bindings: &mut [RetryBinding<'_>; PEERS],
    endpoints: [SocketAddr; PEERS],
    listener: &TcpListener,
    floor: Instant,
) -> TestResult<()> {
    for refusal in [DispatchRefusal::AtCutoff, DispatchRefusal::Reversed] {
        let control: RoundControl = RoundControl::new();
        let mut round: OrderedRound<'_> = tcp_round(&control, None, bindings, endpoints)?;
        let owner: Instant = Instant::now();
        let worker: Instant = match refusal {
            DispatchRefusal::Reversed => owner
                .checked_sub(Duration::from_nanos(1))
                .ok_or("no earlier worker observation")?,
            DispatchRefusal::AtCutoff => round.cutoff,
        };
        assert!(floor < worker && owner < round.cutoff);
        round.before_connect_dispatch.readings = Some([owner, worker]);
        let (called, calls): (Sender<()>, Receiver<()>) = mpsc::channel();
        let selected: SocketAddr = checked(round.start_next_with(move |peer, remaining| {
            called.send(()).map_err(io::Error::other)?;
            TcpStream::connect_timeout(&peer, remaining)
        }))?;
        assert_eq!(selected, endpoints[0]);
        let witness: JoinWitness = round
            .pending_connect
            .as_ref()
            .ok_or("missing reserved worker")?
            .witness();
        let outcome: Result<ProbeProgress, RoundError> = timeout(WATCHDOG, async {
            loop {
                match round.poll() {
                    Ok(ProbeProgress::Waiting) if round.pending_connect.is_some() => {
                        sleep(Duration::from_millis(1)).await;
                    }
                    result => break result,
                }
            }
        })
        .await?;
        let settled: Settlement = witness.recorded_settlement().ok_or("worker did not join")?;
        if !matches!(
            (refusal, &outcome),
            (
                DispatchRefusal::Reversed,
                Err(RoundError::Exchange(ExchangeError::CaptureOrder))
            ) | (
                DispatchRefusal::AtCutoff,
                Err(RoundError::Exchange(ExchangeError::Expired))
            )
        ) {
            return Err(format!("unexpected {refusal:?} dispatch outcome: {outcome:?}").into());
        }
        assert_eq!(settled.submitted_at, None);
        assert_eq!(calls.try_recv(), Err(TryRecvError::Disconnected));
        assert!(
            matches!(listener.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock)
        );
        assert_eq!(round.status(), RoundStatus::Unavailable);
        assert!(round.receipt(0).is_none());
        assert!(matches!(round.start_next(), Err(RoundError::Finished)));
        drop(round);
        check_prior_floor(&mut bindings[0], endpoints[0], floor)?;
    }
    Ok(())
}

/// Let the same pre-claim gate proceed at or after eligibility, then charge one failed successor.
///
/// # Errors
/// Returns a watchdog, fixture, or unexpected round failure.
///
/// # Panics
/// Panics if the released worker skips the connector, sends before release, or stays active after Stop.
async fn charged_successor(
    bindings: &mut [RetryBinding<'_>; PEERS],
    endpoints: [SocketAddr; PEERS],
    listener: &TcpListener,
    advance: Duration,
) -> TestResult<(Instant, Instant)> {
    let control: RoundControl = RoundControl::new();
    let mut round: OrderedRound<'_> = tcp_round(&control, None, bindings, endpoints)?;
    let owner: Instant = Instant::now();
    let worker: Instant = owner.checked_add(advance).ok_or("worker clock overflow")?;
    round.before_connect_dispatch.readings = Some([owner, worker]);
    let (entered, observed): (oneshot::Sender<()>, oneshot::Receiver<()>) = oneshot::channel();
    let (release, released): (Sender<()>, Receiver<()>) = mpsc::channel();
    round.before_connect_dispatch.wait = Some(Box::new(move || {
        entered
            .send(())
            .map_err(|()| io::Error::other("successor observer disappeared"))?;
        released.recv_timeout(WATCHDOG).map_err(io::Error::other)
    }));
    let (called, calls): (Sender<()>, Receiver<()>) = mpsc::channel();
    let selected: SocketAddr = checked(round.start_next_with(move |peer, remaining| {
        called.send(()).map_err(io::Error::other)?;
        TcpStream::connect_timeout(&peer, remaining)
    }))?;
    assert_eq!(selected, endpoints[0]);
    let witness: JoinWitness = round
        .pending_connect
        .as_ref()
        .ok_or("missing successor worker")?
        .witness();
    timeout(WATCHDOG, observed).await??;
    assert!(witness.recorded_settlement().is_none());
    assert!(matches!(calls.try_recv(), Err(TryRecvError::Empty)));
    assert!(matches!(listener.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock));
    release.send(())?;
    observe_successor(|| round.poll(), listener).await?;
    let settled: Settlement = witness
        .recorded_settlement()
        .ok_or("successor did not join")?;
    assert_eq!(settled.submitted_at, Some(worker));
    assert_eq!(calls.try_recv(), Ok(()));
    assert_eq!(calls.try_recv(), Err(TryRecvError::Disconnected));
    checked(control.withdraw(Withdrawal::Stop))?;
    let before: Instant = Instant::now();
    assert!(matches!(
        round.poll(),
        Err(RoundError::Withdrawn(Withdrawal::Stop))
    ));
    Ok((before, Instant::now()))
}

/// Observe a real signed prefix and UDP silence. The ordinary immediate retry
/// exposes the exact floor without consuming the scheduled follow-up.
///
/// # Errors
/// Returns unexpected peer, timer, recovery or retry outcomes.
///
/// # Panics
/// Panics if the second send, silence or first retry delay is missing.
fn original_silence(
    recovery: &mut ControlledRecovery<'_>,
    first: &Operator,
    silent: &UdpSocket,
    wait: Duration,
    runtime: &Runtime,
) -> TestResult<(SignedFrames, Instant)> {
    let control: RoundControl = RoundControl::new();
    let mut initial: RecoveryRound<'_> =
        checked(recovery.begin_bound(&control, WATCHDOG, WATCHDOG))?;
    let frames: SignedFrames = initial.signed_first_leg(first)?;
    assert_eq!(checked(initial.start_next())?, silent.local_addr()?);
    let mut request: [u8; 1_037] = [0; 1_037];
    let (length, _): (usize, SocketAddr) = silent.recv_from(&mut request)?;
    assert_eq!(length, 1_036);
    // The response window opened before the peer received its datagram.
    runtime.block_on(async { sleep(wait).await });
    let before: Instant = Instant::now();
    assert!(matches!(
        initial.poll(),
        Err(RoundError::Exchange(ExchangeError::Unanswered))
    ));
    let after: Instant = Instant::now();
    drop(initial);
    let early: RoundControl = RoundControl::new();
    let floor: Instant = match recovery.begin_bound(&early, WATCHDOG, WATCHDOG) {
        Err(RoundError::Exchange(ExchangeError::RetryDeferred { until })) => until,
        Err(other) => return checked(Err(other)),
        Ok(_) => return Err("immediate retry bypassed UDP silence debt".into()),
    };
    assert!((before + FIRST_RETRY_WAIT..=after + FIRST_RETRY_WAIT).contains(&floor));
    Ok((frames, floor))
}

/// Scheduler samples straddling the original peer's inclusive retry floor.
#[derive(Clone, Copy)]
enum SchedulerSample {
    /// One nanosecond early even though the worker would be eligible.
    Early,
    /// Both observations at the floor.
    Equal,
}

/// Drive both sides of the scheduler guard through the advertised fallback route.
/// The process lane is held by the caller's fixture throughout.
///
/// # Errors
/// Returns a setup, original exchange, clock or worker settlement failure.
///
/// # Panics
/// Panics on early work, a missing eligible send, a second follow-up or lost history.
fn check_scheduled_fallback(
    runtime: &Runtime,
    listener: &TcpListener,
    sample: SchedulerSample,
) -> TestResult<()> {
    let tcp: SocketAddr = listener.local_addr()?;
    let first: Operator = Operator::bind(11, 61)?;
    let silent: UdpSocket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    silent.set_read_timeout(Some(WATCHDOG))?;
    let udp: SocketAddr = silent.local_addr()?;
    let third: Operator = Operator::bind(33, 63)?;
    let root: RootKey = fixture_root(22)?;
    let mut original: RetryBinding<'_> = checked(RetryBinding::new_for_routes(
        &root,
        checked(RetryRoute::new(udp, ExchangeTransport::Udp))?,
        Some(checked(RetryRoute::new(tcp, ExchangeTransport::Tcp))?),
    ))?;
    let mut left: RetryBinding<'_> = first.binding()?;
    let mut right: RetryBinding<'_> = third.binding()?;
    let one: NonZeroU64 = NonZeroU64::MIN;
    let two: NonZeroU64 = NonZeroU64::new(2).ok_or("zero second group")?;
    let three: NonZeroU64 = NonZeroU64::new(3).ok_or("zero third group")?;
    let peers: [RetryRoundPeer<'_>; PEERS] = [
        checked(RetryRoundPeer::new(&mut left, first.endpoint, one, one))?,
        checked(RetryRoundPeer::new_with_tcp(
            &mut original,
            udp,
            tcp,
            two,
            two,
        ))?,
        checked(RetryRoundPeer::new(
            &mut right,
            third.endpoint,
            three,
            three,
        ))?,
    ];
    let calendar: LeapKnowledge<'static> = bundled_leap_knowledge()?;
    let parent: RecoveryControl = RecoveryControl::new();
    // The original response window also covers signing and receiving leg one.
    // Use the integration fixture's allowance before observing genuine silence.
    let wait: Duration = Duration::from_millis(500);
    let mut recovery: ControlledRecovery<'_> = checked(ControlledRecovery::new_with_fallback(
        &parent,
        WATCHDOG + WATCHDOG,
        worker_date_policy(&calendar)?,
        peers,
        wait,
    ))?;
    let (history, floor): (SignedFrames, Instant) =
        original_silence(&mut recovery, &first, &silent, wait, runtime)?;
    let control: RoundControl = RoundControl::new();
    let mut follow: RecoveryRound<'_> =
        checked(runtime.block_on(recovery.begin_scheduled_fallback(&control, WATCHDOG, WATCHDOG)))?;
    let fresh: SignedFrames = follow.signed_first_leg(&first)?;
    assert_ne!(fresh.0, history.0);
    let retirement: Option<(Instant, Instant)> =
        scheduled_dispatch(runtime, listener, &control, &mut follow, floor, sample)?;
    follow.check_single_leg(&fresh)?;
    drop(follow);
    let extra: RoundControl = RoundControl::new();
    assert!(matches!(
        runtime.block_on(recovery.begin_scheduled_fallback(&extra, WATCHDOG, WATCHDOG)),
        Err(RoundError::Finished)
    ));
    let Some([retained]) = recovery.fallback_prefix() else {
        return Err("original signed prefix was lost or extended".into());
    };
    assert_eq!(retained.peer(), first.endpoint);
    assert_eq!(retained.transport(), ExchangeTransport::Udp);
    assert!(retained.request_frame() == history.0.as_slice());
    assert!(retained.response_frame() == history.1.as_slice());
    assert!(recovery.first_conflict().is_none());
    drop(recovery);
    match retirement {
        None => check_prior_floor(&mut original, tcp, floor),
        Some((before, after)) => check_second_wait(&mut original, tcp, before, after),
    }
}

/// Use the scheduled round's actual connector. Only a charged send returns a
/// retirement bracket. Both outcomes consume this follow-up.
///
/// # Errors
/// Returns an unavailable observation, refusal of eligible work or missing settlement.
///
/// # Panics
/// Panics on early submission, missing dispatch, lost Stop or reusable round.
fn scheduled_dispatch(
    runtime: &Runtime,
    listener: &TcpListener,
    control: &RoundControl,
    follow: &mut RecoveryRound<'_>,
    floor: Instant,
    sample: SchedulerSample,
) -> TestResult<Option<(Instant, Instant)>> {
    // A fresh clock read in place of the scripted scheduler sample would pass.
    assert!(Instant::now() > floor);
    let scheduler: Instant = match sample {
        SchedulerSample::Early => floor
            .checked_sub(Duration::from_nanos(1))
            .ok_or("no scheduler predecessor")?,
        SchedulerSample::Equal => floor,
    };
    let worker: Receiver<()> = follow.script_dispatch([scheduler, floor]);
    let started: Result<SocketAddr, RoundError> = follow.start_next();
    let retirement: Option<(Instant, Instant)> = match sample {
        SchedulerSample::Early => {
            assert!(matches!(
                started,
                Err(RoundError::Exchange(ExchangeError::RetryDeferred { until })) if until == floor
            ));
            assert!(checked(control.current())?.connect.is_none());
            None
        }
        SchedulerSample::Equal => {
            assert_eq!(checked(started)?, listener.local_addr()?);
            let witness: JoinWitness = checked(control.current())?
                .connect
                .clone()
                .ok_or("advertised TCP route skipped worker custody")?;
            runtime.block_on(observe_successor(|| follow.poll(), listener))?;
            let joined: Settlement = witness.recorded_settlement().ok_or("unjoined fallback")?;
            assert_eq!(joined.submitted_at, Some(floor));
            assert_eq!(worker.try_recv(), Ok(()));
            checked(control.withdraw(Withdrawal::Stop))?;
            let before: Instant = Instant::now();
            assert!(matches!(
                follow.poll(),
                Err(RoundError::Withdrawn(Withdrawal::Stop))
            ));
            Some((before, Instant::now()))
        }
    };
    assert_eq!(worker.try_recv(), Err(TryRecvError::Disconnected));
    assert!(matches!(listener.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock));
    assert_eq!(follow.status(), RoundStatus::Unavailable);
    assert!(matches!(follow.start_next(), Err(RoundError::Finished)));
    Ok(retirement)
}

/// Keep the original floor across Stop and clock refusals, then charge one healthy neighbor.
///
/// # Errors
/// Returns a fixture, watchdog or unexpected round refusal.
///
/// # Panics
/// Panics on work before the claim, early lane release, a changed floor or a retired connection.
fn stop_before_dispatch(
    owner: StopAuthority,
    advance: Duration,
    sample: SchedulerSample,
) -> TestResult<()> {
    let _fixture: MutexGuard<'_, ()> = CUSTODY_FIXTURE
        .lock()
        .map_err(|_| "native worker fixture unavailable")?;
    let listener: TcpListener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    listener.set_nonblocking(true)?;
    let endpoint: SocketAddr = listener.local_addr()?;
    let endpoints: [SocketAddr; PEERS] = routes(endpoint);
    let roots: [RootKey; PEERS] = [fixture_root(31)?, fixture_root(37)?, fixture_root(41)?];
    let mut original: [RetryBinding<'_>; PEERS] = bindings(&roots, endpoints)?;
    // Keep the advertised TCP port out of all subsequent UDP allocations
    // without releasing and racing to rebind it between the two scenarios.
    let reserved: UdpSocket = UdpSocket::bind(endpoint)?;
    let floor: Instant = prior_retry_floor(&mut original[0], &reserved)?;
    let runtime: Runtime = Builder::new_current_thread().enable_time().build()?;
    runtime.block_on(async { sleep_until(tokio::time::Instant::from_std(floor)).await });

    let control: RoundControl = RoundControl::new();
    let recovery: RecoveryControl = RecoveryControl::new();
    let calendar: LeapKnowledge<'static> = bundled_leap_knowledge()?;
    let _invocation: ControlledRecovery<'_> = checked(ControlledRecovery::new(
        &recovery,
        WATCHDOG,
        worker_date_policy(&calendar)?,
    ))?;
    let mut round: OrderedRound<'_> =
        tcp_round(&control, Some(&recovery), &mut original, endpoints)?;
    let (entered, observed): (Sender<()>, Receiver<()>) = mpsc::channel();
    let (release, released): (Sender<()>, Receiver<()>) = mpsc::channel();
    round.before_connect_dispatch.wait = Some(Box::new(move || {
        entered.send(()).map_err(io::Error::other)?;
        released.recv_timeout(WATCHDOG).map_err(io::Error::other)
    }));
    let (called, calls): (Sender<()>, Receiver<()>) = mpsc::channel();
    let selected: SocketAddr = checked(round.start_next_with(move |peer, remaining| {
        called.send(()).map_err(io::Error::other)?;
        TcpStream::connect_timeout(&peer, remaining)
    }))?;
    assert_eq!(selected, endpoint);
    observed.recv_timeout(WATCHDOG)?;
    match owner {
        StopAuthority::Round => checked(control.withdraw(Withdrawal::Stop))?,
        StopAuthority::Recovery => checked(recovery.withdraw(Withdrawal::Stop))?,
    }
    assert!(matches!(
        NativeJob::start("nevrotick-connect-contender", |_| ()),
        Err(NativeJobError::Busy)
    ));
    assert!(matches!(calls.try_recv(), Err(TryRecvError::Empty)));
    assert!(matches!(listener.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock));

    // Polling or dropping the round first would independently cancel the worker.
    release.send(())?;
    assert_eq!(
        calls.recv_timeout(WATCHDOG),
        Err(RecvTimeoutError::Disconnected)
    );
    assert!(matches!(
        NativeJob::start("nevrotick-connect-unjoined-contender", |_| ()),
        Err(NativeJobError::Busy)
    ));
    runtime.block_on(join_dispatch_refusal(&mut round))?;
    assert!(matches!(
        round.poll(),
        Err(RoundError::Withdrawn(Withdrawal::Stop))
    ));
    assert!(round.receipt(0).is_none());
    assert!(matches!(listener.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock));
    drop(round);

    check_prior_floor(&mut original[0], endpoint, floor)?;
    runtime.block_on(check_dispatch_clocks(
        &mut original,
        endpoints,
        &listener,
        floor,
    ))?;
    let (before, after): (Instant, Instant) = runtime.block_on(charged_successor(
        &mut original,
        endpoints,
        &listener,
        advance,
    ))?;
    check_second_wait(&mut original[0], endpoint, before, after)?;
    check_scheduled_fallback(&runtime, &listener, sample)
}

/// Check a second charged failure against its observed retirement bracket.
///
/// # Errors
/// Returns an ambiguous bracket, missing binding or clock overflow.
///
/// # Panics
/// Panics if the prior failure count or second wait changed.
fn check_second_wait(
    binding: &mut RetryBinding<'_>,
    endpoint: SocketAddr,
    before: Instant,
    after: Instant,
) -> TestResult<()> {
    if after.duration_since(before) >= Duration::from_millis(500) {
        return Err(
            "successor retirement bracket overlaps the first and second retry floors".into(),
        );
    }
    let (_, retry): (&RootKey, &mut RetryState) =
        checked(binding.selection(endpoint, ExchangeTransport::Tcp))?;
    let second_wait: Duration = Duration::from_millis(1_500);
    let earliest: Instant = before
        .checked_add(second_wait)
        .ok_or("second retry floor overflow")?;
    let latest: Instant = after
        .checked_add(second_wait)
        .ok_or("second retry floor overflow")?;
    assert!(matches!(
        retry.check(before),
        Err(ExchangeError::RetryDeferred { until }) if (earliest..=latest).contains(&until)
    ));
    Ok(())
}

/// Round Stop cancels the still-reserved native connector.
///
/// # Errors
/// Returns the first fixture or dispatch sequence failure.
#[test]
fn round_stop_revokes_reserved_connect_before_dispatch() -> TestResult<()> {
    stop_before_dispatch(StopAuthority::Round, Duration::ZERO, SchedulerSample::Early)
}

/// Parent Stop cancels the still-reserved native connector.
///
/// # Errors
/// Returns the first fixture or dispatch sequence failure.
#[test]
fn recovery_stop_revokes_reserved_connect_before_dispatch() -> TestResult<()> {
    stop_before_dispatch(
        StopAuthority::Recovery,
        Duration::from_nanos(1),
        SchedulerSample::Equal,
    )
}
