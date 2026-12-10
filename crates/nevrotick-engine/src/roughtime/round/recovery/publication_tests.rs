// SPDX-License-Identifier: GPL-2.0-only
//! Signed loopback controls for withdrawal between verification and publication.

use super::{
    ControlledRecovery, OrderedRound, PEERS, ProbeProgress, Receipt, RecoveryControl,
    RecoveryDatePolicy, RecoveryRound, RoundControl, RoundError, RoundStatus, Withdrawal,
};
use crate::roughtime::{
    RootKey,
    exchange::{
        ExchangeError, ExchangeTransport,
        retry::{RetryBinding, RetryState},
    },
    interval::IntervalPolicy,
    round::{
        RetryRoundPeer,
        date_tests::{BUDGET, Operator, SignedFrames, TestResult, checked, select_peers},
    },
};
use std::{
    io::{self, ErrorKind},
    net::SocketAddr,
    num::NonZeroU32,
    thread,
    time::{Duration, Instant},
};
use time_domain::{EraWindow, LeapDateScope, LeapKnowledge, bundled_leap_knowledge};

/// Delay due after retiring one charged send on a fresh binding.
const FIRST_RETRY_DELAY: Duration = Duration::from_secs(1);

/// Test peer's original frames and the bracket containing the receive result.
struct ObservedProbe {
    /// Actual transmitted request and the corresponding signed response.
    frames: SignedFrames,
    /// Observation after the peer has sent the response, before the round's read.
    before_poll: Instant,
    /// Observation after the round's terminal poll returns.
    after_poll: Instant,
    /// Exact outcome reported by the tested receiving entry point.
    progress: Result<ProbeProgress, RoundError>,
}

/// Send a genuine signed response to a request observed at the selected peer.
///
/// # Errors
/// Returns a fixture failure, refused send or exhausted receive wait.
///
/// # Panics
/// Panics if the route selected by the round differs from the fixture's peer.
fn observe_probe(
    peer: &Operator,
    started: Result<SocketAddr, RoundError>,
    mut poll: impl FnMut() -> Result<ProbeProgress, RoundError>,
) -> TestResult<ObservedProbe> {
    assert_eq!(checked(started)?, peer.endpoint);
    let frames: SignedFrames = peer.respond()?;
    let before_poll: Instant = Instant::now();
    let progress: Result<ProbeProgress, RoundError> = loop {
        match poll() {
            Ok(ProbeProgress::Waiting) => {
                if before_poll.elapsed() >= BUDGET {
                    return Err("signed reply did not settle within the fixture budget".into());
                }
                thread::yield_now();
            }
            settled => break settled,
        }
    };
    Ok(ObservedProbe {
        frames,
        before_poll,
        after_poll: Instant::now(),
        progress,
    })
}

/// Compare both receipt frames with the original peer's independent observation.
///
/// # Errors
/// Returns an error when the expected receipt is missing.
///
/// # Panics
/// Panics if either published frame differs from the original signed exchange.
fn check_receipt(round: &OrderedRound<'_>, index: usize, frames: &SignedFrames) -> TestResult<()> {
    let receipt: &Receipt = round.receipt(index).ok_or("missing signed receipt")?;
    let (request, response): &SignedFrames = frames;
    assert_eq!(receipt.request_frame(), request.as_slice());
    assert_eq!(receipt.response_frame(), response.as_slice());
    Ok(())
}

/// Require the signed prefix to stay in place and check whether the new reply published.
///
/// # Errors
/// Returns the error from checking a published receipt.
///
/// # Panics
/// Panics if the exact disposition, withdrawal cause or receipt count differs.
fn check_publication(
    round: &OrderedRound<'_>,
    first: &ObservedProbe,
    second: &ObservedProbe,
    withdrawal: Option<Withdrawal>,
) -> TestResult<()> {
    check_receipt(round, 0, &first.frames)?;
    if let Some(cause) = withdrawal {
        assert!(
            matches!(&second.progress, Err(RoundError::Withdrawn(actual)) if *actual == cause),
            "unexpected publication result: {:?}",
            second.progress
        );
        assert_eq!(round.status(), RoundStatus::Unavailable);
        assert!(round.receipt(1).is_none());
    } else {
        assert!(
            matches!(second.progress, Ok(ProbeProgress::Accepted)),
            "unexpected publication result: {:?}",
            second.progress
        );
        assert_eq!(round.status(), RoundStatus::Active);
        check_receipt(round, 1, &second.frames)?;
        assert!(round.receipt(2).is_none());
    }
    Ok(())
}

/// Inspect the selected sockets for traffic after asking the round for another send.
///
/// # Errors
/// Returns a socket failure or a refused healthy send.
///
/// # Panics
/// Panics if a withdrawn round can send or a healthy send transmits the wrong request size.
fn check_successor(
    peers: &[Operator; PEERS],
    started: Result<SocketAddr, RoundError>,
    withdrawn: bool,
) -> TestResult<()> {
    let mut request: [u8; 1_037] = [0; 1_037];
    if withdrawn {
        assert!(matches!(started, Err(RoundError::Finished)), "{started:?}");
        for peer in peers {
            peer.socket.set_nonblocking(true)?;
            let observed: io::Result<(usize, SocketAddr)> = peer.socket.recv_from(&mut request);
            assert!(
                matches!(&observed, Err(error) if error.kind() == ErrorKind::WouldBlock),
                "withdrawn round sent to a selected peer: {observed:?}"
            );
        }
    } else {
        let peer: &Operator = &peers[2];
        assert_eq!(checked(started)?, peer.endpoint);
        let (length, _): (usize, SocketAddr) = peer.socket.recv_from(&mut request)?;
        assert_eq!(length, 1_036);
    }
    Ok(())
}

/// Check the second peer's exact original binding after the round releases it.
///
/// # Errors
/// Returns a route failure or unexpected retry disposition.
///
/// # Panics
/// Panics if the failed lease starts the retry floor outside the verified-read bracket.
fn check_retry(
    binding: &mut RetryBinding<'_>,
    peer: &Operator,
    probe: &ObservedProbe,
    withdrawn: bool,
) -> TestResult<()> {
    let (_, retry): (&RootKey, &mut RetryState) =
        checked(binding.selection(peer.endpoint, ExchangeTransport::Udp))?;
    let observed: Result<(), ExchangeError> = retry.check(probe.before_poll);
    if withdrawn {
        let Err(ExchangeError::RetryDeferred { until }) = observed else {
            return Err(
                format!("discarded signed reply lost its charged retry: {observed:?}").into(),
            );
        };
        let earliest: Instant = probe.before_poll + FIRST_RETRY_DELAY;
        let latest: Instant = probe.after_poll + FIRST_RETRY_DELAY;
        assert!((earliest..=latest).contains(&until));
        checked(retry.check(until))?;
    } else {
        checked(observed)?;
    }
    Ok(())
}

/// Supply distinct signed loopback peers and bind their actual routes for one scenario.
///
/// # Errors
/// Returns socket setup or selected-root refusal.
fn fixture_peers() -> TestResult<[Operator; PEERS]> {
    Ok([
        Operator::bind(11, 61)?,
        Operator::bind(22, 62)?,
        Operator::bind(33, 63)?,
    ])
}

/// Deliver round withdrawal through the real control after the read guard drops.
///
/// # Panics
/// Panics if the control cannot acknowledge the withdrawal at this checkpoint.
fn withdraw_round(control: &RoundControl, _: Option<&RecoveryControl>) {
    let delivered: Result<(), RoundError> = control.withdraw(Withdrawal::Round);
    assert!(delivered.is_ok(), "round withdrawal refused: {delivered:?}");
}

/// Deliver invocation withdrawal through the real parent control.
///
/// # Panics
/// Panics if the original parent is absent or cannot acknowledge the withdrawal.
fn withdraw_recovery(_: &RoundControl, recovery: Option<&RecoveryControl>) {
    let delivered: Option<Result<(), RoundError>> =
        recovery.map(|control: &RecoveryControl| control.withdraw(Withdrawal::Stop));
    assert!(
        matches!(delivered, Some(Ok(()))),
        "recovery withdrawal refused: {delivered:?}"
    );
}

/// Bind a valid historical calendar policy to the real recovery invocation.
///
/// # Errors
/// Returns an invalid calendar, scope or interval fixture policy.
fn date_policy<'a>(calendar: &'a LeapKnowledge<'a>) -> TestResult<RecoveryDatePolicy<'a>> {
    let rate: NonZeroU32 = NonZeroU32::new(1_000_000_000).ok_or("zero fixture rate")?;
    let interval: IntervalPolicy = checked(IntervalPolicy::new(
        [rate; 2],
        Duration::ZERO,
        BUDGET,
        Duration::from_secs(60),
    ))?;
    let ticks_per_second: i128 = 1_i128 << 32;
    let earliest: i128 = 3_692_217_670 * ticks_per_second;
    let latest: i128 = 3_692_217_730 * ticks_per_second;
    let scope: LeapDateScope = LeapDateScope::new(EraWindow::new(earliest, latest)?)?;
    Ok(RecoveryDatePolicy::new(interval, scope, calendar))
}

/// Acknowledged round withdrawal blocks publication of the actual verified reply.
///
/// # Errors
/// Returns fixture setup or an unexpected round outcome.
///
/// # Panics
/// Panics if the live prefix does not publish before the withdrawal is armed.
#[test]
fn round_withdrawal_between_read_and_publication() -> TestResult<()> {
    for withdrawn in [true, false] {
        let peers: [Operator; PEERS] = fixture_peers()?;
        let mut bindings: [RetryBinding<'_>; PEERS] = [
            peers[0].binding()?,
            peers[1].binding()?,
            peers[2].binding()?,
        ];
        let selected: [RetryRoundPeer<'_>; PEERS] = select_peers(&mut bindings, &peers)?;
        let control: RoundControl = RoundControl::new();
        let mut round: OrderedRound<'_> = checked(OrderedRound::new_with_retry(
            &control, selected, BUDGET, BUDGET,
        ))?;
        let first: ObservedProbe = observe_probe(&peers[0], round.start_next(), || round.poll())?;
        assert!(matches!(first.progress, Ok(ProbeProgress::Accepted)));
        check_receipt(&round, 0, &first.frames)?;
        if withdrawn {
            round.before_publish = Some(withdraw_round);
        }
        let second: ObservedProbe = observe_probe(&peers[1], round.start_next(), || round.poll())?;
        check_publication(
            &round,
            &first,
            &second,
            withdrawn.then_some(Withdrawal::Round),
        )?;
        check_successor(&peers, round.start_next(), withdrawn)?;
        drop(round);
        check_retry(&mut bindings[1], &peers[1], &second, withdrawn)?;
    }
    Ok(())
}

/// Acknowledged invocation withdrawal blocks the verified reply and a fresh round.
///
/// # Errors
/// Returns fixture setup or an unexpected recovery outcome.
///
/// # Panics
/// Panics if the live prefix fails or the next invocation round ignores its original authority.
#[test]
fn recovery_withdrawal_between_read_and_publication() -> TestResult<()> {
    let calendar: LeapKnowledge<'static> = bundled_leap_knowledge()?;
    for withdrawn in [true, false] {
        let peers: [Operator; PEERS] = fixture_peers()?;
        let mut bindings: [RetryBinding<'_>; PEERS] = [
            peers[0].binding()?,
            peers[1].binding()?,
            peers[2].binding()?,
        ];
        let selected: [RetryRoundPeer<'_>; PEERS] = select_peers(&mut bindings, &peers)?;
        let recovery_control: RecoveryControl = RecoveryControl::new();
        let policy: RecoveryDatePolicy<'_> = date_policy(&calendar)?;
        let mut recovery: ControlledRecovery<'_> = checked(ControlledRecovery::new_with_retry(
            &recovery_control,
            BUDGET,
            policy,
            selected,
        ))?;
        let control: RoundControl = RoundControl::new();
        let mut round: RecoveryRound<'_> = checked(recovery.begin_bound(&control, BUDGET, BUDGET))?;
        let first: ObservedProbe = observe_probe(&peers[0], round.start_next(), || round.poll())?;
        assert!(matches!(first.progress, Ok(ProbeProgress::Accepted)));
        check_receipt(&round.round, 0, &first.frames)?;
        if withdrawn {
            round.round.before_publish = Some(withdraw_recovery);
        }
        let second: ObservedProbe = observe_probe(&peers[1], round.start_next(), || round.poll())?;
        check_publication(
            &round.round,
            &first,
            &second,
            withdrawn.then_some(Withdrawal::Stop),
        )?;
        check_successor(&peers, round.start_next(), withdrawn)?;
        drop(round);
        assert!(recovery.first_conflict().is_none());
        let fresh: RoundControl = RoundControl::new();
        let successor: Result<RecoveryRound<'_>, RoundError> =
            recovery.begin_bound(&fresh, BUDGET, BUDGET);
        match (withdrawn, successor) {
            (true, Err(RoundError::Withdrawn(Withdrawal::Stop))) => {}
            (false, Ok(round)) => assert_eq!(round.status(), RoundStatus::Active),
            (_, Err(error)) => {
                return Err(format!("unexpected successor round error: {error:?}").into());
            }
            (true, Ok(_)) => return Err("withdrawn invocation admitted another round".into()),
        }
        drop(recovery);
        check_retry(&mut bindings[1], &peers[1], &second, withdrawn)?;
    }
    Ok(())
}
