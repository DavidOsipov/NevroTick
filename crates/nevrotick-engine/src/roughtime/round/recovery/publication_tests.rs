// SPDX-License-Identifier: GPL-2.0-only
//! Signed loopback controls for guarded publication and scheduled recovery.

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
    interval::{
        ControlledEnclosedDate, ControlledEnclosure, ControlledFaultBudget, IntervalError,
        IntervalPolicy,
    },
    round::{
        EXCHANGES, RetryRoundPeer,
        date_tests::{BUDGET, Operator, SignedFrames, TestResult, checked, select_peers},
    },
};
use std::{
    cell::{Cell, RefCell},
    cmp::Ordering,
    io::{self, ErrorKind},
    net::SocketAddr,
    num::NonZeroU32,
    sync::mpsc::{self, Receiver, Sender},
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

impl RecoveryRound<'_> {
    /// Drive the first signed UDP leg of either recovery round and retain the observed bytes.
    ///
    /// # Errors
    /// Returns an unexpected exchange outcome, missing receipt or loopback fixture failure.
    ///
    /// # Panics
    /// Panics on a wrong peer, changed frames or a reused prefix.
    pub(in crate::roughtime::round) fn signed_first_leg(
        &mut self,
        peer: &Operator,
    ) -> TestResult<SignedFrames> {
        assert!(self.round.receipt(0).is_none());
        let first: ObservedProbe = observe_probe(peer, self.start_next(), || self.poll())?;
        assert_eq!(checked(first.progress)?, ProbeProgress::Accepted);
        self.check_single_leg(&first.frames)?;
        Ok(first.frames)
    }

    /// Require just the witnessed first receipt with no other pending exchange.
    ///
    /// # Errors
    /// Returns a missing receipt.
    ///
    /// # Panics
    /// Panics on changed frames, a spurious receipt or retained work.
    pub(in crate::roughtime::round) fn check_single_leg(
        &self,
        frames: &SignedFrames,
    ) -> TestResult<()> {
        check_receipt(&self.round, 0, frames)?;
        assert!(self.round.receipt(1).is_none());
        assert!(self.round.pending.is_none());
        assert!(self.round.pending_tcp.is_none());
        assert!(self.round.pending_connect.is_none());
        Ok(())
    }

    /// Script only the next scheduler and worker samples. A message witnesses worker entry
    /// before its clock check. Disconnection without a message means the gate was dropped unused.
    pub(in crate::roughtime::round) fn script_dispatch(
        &mut self,
        readings: [Instant; 2],
    ) -> Receiver<()> {
        let (entered, observed): (Sender<()>, Receiver<()>) = mpsc::channel();
        self.round.before_connect_dispatch.readings = Some(readings);
        self.round.before_connect_dispatch.wait =
            Some(Box::new(move || entered.send(()).map_err(io::Error::other)));
        observed
    }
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
/// Panics if a finished round can send or a healthy send transmits the wrong request size.
fn check_successor(
    peers: &[Operator; PEERS],
    started: Result<SocketAddr, RoundError>,
    finished: bool,
) -> TestResult<()> {
    let mut request: [u8; 1_037] = [0; 1_037];
    if finished {
        assert!(matches!(started, Err(RoundError::Finished)), "{started:?}");
        for peer in peers {
            peer.socket.set_nonblocking(true)?;
            let observed: io::Result<(usize, SocketAddr)> = peer.socket.recv_from(&mut request);
            assert!(
                matches!(&observed, Err(error) if error.kind() == ErrorKind::WouldBlock),
                "finished round sent to a selected peer: {observed:?}"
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
    failed: bool,
) -> TestResult<()> {
    let (_, retry): (&RootKey, &mut RetryState) =
        checked(binding.selection(peer.endpoint, ExchangeTransport::Udp))?;
    let observed: Result<(), ExchangeError> = retry.check(probe.before_poll);
    if failed {
        let Err(ExchangeError::RetryDeferred { until }) = observed else {
            return Err(
                format!("refused signed reply lost its charged retry: {observed:?}").into(),
            );
        };
        let earliest: Instant = probe
            .before_poll
            .checked_add(FIRST_RETRY_DELAY)
            .ok_or("fixture retry predecessor is unrepresentable")?;
        let latest: Instant = probe
            .after_poll
            .checked_add(FIRST_RETRY_DELAY)
            .ok_or("fixture retry successor is unrepresentable")?;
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
            round.before_publish.arm(withdraw_round);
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

/// Refuse a verified receipt at or after the exclusive final acceptance cutoff.
///
/// The peer's real frame is transferred before the controlled closing sample.
/// Expiry preserves historical bytes but cannot advance the round or reset debt.
///
/// # Errors
/// Returns fixture setup, an unrepresentable closing sample, or an unexpected outcome.
///
/// # Panics
/// Panics if the final sample is omitted, receipt custody differs, or a late
/// receipt grants progress, a successor, a date or a retry reset.
#[test]
fn round_final_acceptance_rechecks_original_cutoff() -> TestResult<()> {
    let calendar: LeapKnowledge<'static> = bundled_leap_knowledge()?;
    let policy: RecoveryDatePolicy<'_> = date_policy(&calendar)?;
    let cases: [(Ordering, bool); 3] = [
        (Ordering::Less, false),
        (Ordering::Equal, true),
        (Ordering::Greater, true),
    ];
    for (relative, expired) in cases {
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

        let cutoff: Instant = round.cutoff;
        let increment: Duration = Duration::from_nanos(1);
        let closing: Instant = match relative {
            Ordering::Less => cutoff
                .checked_sub(increment)
                .ok_or("no cutoff predecessor")?,
            Ordering::Equal => cutoff,
            Ordering::Greater => cutoff.checked_add(increment).ok_or("no cutoff successor")?,
        };
        round.before_publish.arm_closing(closing);
        let second: ObservedProbe = observe_probe(&peers[1], round.start_next(), || round.poll())?;
        assert!(
            second.after_poll < cutoff,
            "the actual transport did not settle before cutoff"
        );
        assert_eq!(round.before_publish.pending_closing(), None);
        assert_eq!(round.cutoff, cutoff);
        check_receipt(&round, 0, &first.frames)?;
        check_receipt(&round, 1, &second.frames)?;
        assert!(round.receipt(2).is_none());
        assert!(round.pending.is_none());
        assert!(round.pending_tcp.is_none());
        assert!(round.pending_connect.is_none());
        if expired {
            assert!(
                matches!(&second.progress, Err(RoundError::Expired)),
                "unexpected final acceptance: {:?}",
                second.progress
            );
            assert_eq!(round.status(), RoundStatus::Unavailable);
        } else {
            assert!(
                matches!(&second.progress, Ok(ProbeProgress::Accepted)),
                "unexpected final acceptance: {:?}",
                second.progress
            );
            assert_eq!(round.status(), RoundStatus::Active);
        }
        assert_eq!(
            round
                .admit_date(&policy.interval, policy.scope, policy.calendar)
                .err(),
            Some(IntervalError::NotComplete)
        );
        check_successor(&peers, round.start_next(), expired)?;
        drop(round);
        check_retry(&mut bindings[1], &peers[1], &second, expired)?;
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
            round.round.before_publish.arm(withdraw_recovery);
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

/// Read one nonzero-width local window through the real signed recovery receiver.
/// # Errors
/// Returns socket, signed-transcript or controlled enclosure setup failure.
/// # Panics
/// Panics on narrowed support, wrong capture custody or successful refused publication.
#[test]
fn local_observation_encloses_the_whole_original_capture() -> TestResult<()> {
    check_local_observation(Withdrawal::ClockFrame, |invocation, _| {
        invocation.withdraw(Withdrawal::ClockFrame)
    })
}

/// Refuse publication when the exact completed round withdraws during the coordinate read.
/// # Errors
/// Returns a fixture, readback or original round withdrawal refusal.
/// # Panics
/// Panics if the complete round publishes a sample after its own acknowledged withdrawal.
#[test]
fn local_clock_readback_refuses_original_round_withdrawal_during_capture() -> TestResult<()> {
    check_local_observation(Withdrawal::Round, |_, round| {
        round.withdraw(Withdrawal::Round)
    })
}

/// Exercise the same signed receiver and healthy capture before withdrawing one authority.
/// # Errors
/// Returns socket, signed-transcript, enclosure or withdrawal failure.
/// # Panics
/// Panics on narrowed support, wrong capture custody or successful refused publication.
fn check_local_observation(
    cause: Withdrawal,
    withdraw: impl FnOnce(&RecoveryControl, &RoundControl) -> Result<(), RoundError>,
) -> TestResult<()> {
    let calendar: LeapKnowledge<'static> = bundled_leap_knowledge()?;
    let peers: [Operator; PEERS] = fixture_peers()?;
    let mut bindings: [RetryBinding<'_>; PEERS] = [
        peers[0].binding()?,
        peers[1].binding()?,
        peers[2].binding()?,
    ];
    let selected: [RetryRoundPeer<'_>; PEERS] = select_peers(&mut bindings, &peers)?;
    let invocation: RecoveryControl = RecoveryControl::new();
    let original: RoundControl = RoundControl::new();
    let policy: RecoveryDatePolicy<'_> =
        date_policy(&calendar)?.with_fault_budget(ControlledFaultBudget::OneFault);
    let mut recovery: ControlledRecovery<'_> = checked(ControlledRecovery::new_with_retry(
        &invocation,
        BUDGET,
        policy,
        selected,
    ))?;
    let mut round: RecoveryRound<'_> = checked(recovery.begin_bound(&original, BUDGET, BUDGET))?;
    assert_eq!(
        refused_clock_without_read(&round),
        Some(IntervalError::NotComplete)
    );
    for (position, peer) in peers.iter().cycle().take(EXCHANGES).enumerate() {
        let probe: ObservedProbe = observe_probe(peer, round.start_next(), || round.poll())?;
        check_receipt(&round.round, position, &probe.frames)?;
    }
    assert_eq!(round.status(), RoundStatus::Complete);

    let opening: Instant = Instant::now();
    let span: Duration = Duration::from_millis(5);
    let closing: Instant = opening + span;
    let (point, (), [(), ()]): (ControlledEnclosedDate<'_>, (), [(); 2]) =
        checked(round.observe_local_clock_for_test(
            || opening,
            || (),
            || Ok::<(), IntervalError>(()),
            || Some(opening),
        ))?;
    let bracket: ControlledEnclosedDate<'_> = check_state_capture(&round, opening, closing)?;
    let point_bounds: (u128, u128) = point.enclosure().bounds_unix_ns();
    let expected_upper: u128 = point_bounds
        .1
        .checked_add(span.as_nanos())
        .ok_or("fixture upper endpoint exceeded representation")?;
    let enclosure: &ControlledEnclosure<'_> = bracket.enclosure();
    assert_eq!(enclosure.evaluation_window(), [opening, closing]);
    assert_eq!(enclosure.bounds_unix_ns(), (point_bounds.0, expected_upper));
    check_state_capture_refusals(&round, opening);
    check_capture_closing_refusals(&round, opening, closing);
    check_capture_withdrawal(&round, opening, closing, cause, || {
        withdraw(&invocation, &original)
    })?;
    assert_eq!(
        refused_clock_without_read(&round),
        Some(IntervalError::Withdrawn(cause))
    );
    assert_eq!(round.status(), RoundStatus::Complete);
    for position in 0..EXCHANGES {
        let exposed: &Receipt = enclosure
            .receipt(position)
            .ok_or("missing enclosure receipt")?;
        let original: &Receipt = round
            .round
            .receipt(position)
            .ok_or("missing original receipt")?;
        assert!(std::ptr::eq(exposed, original));
    }
    Ok(())
}

/// Deliver withdrawal of one original authority during the coordinate read.
/// # Errors
/// Returns a refusal to record withdrawal on the selected authority.
/// # Panics
/// Panics if the receiver proceeds to the closing publication check.
fn check_capture_withdrawal(
    round: &RecoveryRound<'_>,
    opening: Instant,
    closing: Instant,
    cause: Withdrawal,
    withdraw: impl FnOnce() -> Result<(), RoundError>,
) -> TestResult<()> {
    let read_time: Cell<Instant> = Cell::new(opening);
    let returned: Cell<bool> = Cell::new(false);
    let withdrawal: Cell<Option<Result<(), RoundError>>> = Cell::new(None);
    let observed: Result<(ControlledEnclosedDate<'_>, (), [(); 2]), IntervalError> = round
        .observe_local_clock_for_test(
            || read_time.replace(closing),
            || (),
            || {
                withdrawal.set(Some(withdraw()));
                Ok(())
            },
            || {
                returned.set(true);
                Some(closing)
            },
        );
    assert_eq!(observed.err(), Some(IntervalError::Withdrawn(cause)));
    assert!(!returned.get());
    checked(
        withdrawal
            .into_inner()
            .ok_or("coordinate read did not run")?,
    )?;
    Ok(())
}

/// Record each invocation of the scripted local read dependencies.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocalRead {
    /// Read a boundary of the full local observation window.
    CaptureTime,
    /// Return one observation of presentation and adjustment.
    State,
    /// Attempt the primary local coordinate read.
    Coordinates,
    /// Recheck the time before returning the signed enclosure.
    ReturnTime,
}

/// Script independent presentation and adjustment evidence or original errors.
type LocalState = (Result<u8, u32>, Result<u64, u32>);

/// Check that each state observation survives on its own side of the coordinate read.
/// # Errors
/// Returns the original guarded enclosure error.
/// # Panics
/// Panics if a read is skipped, reordered or repeated, or if state is substituted.
fn check_state_capture<'a>(
    round: &'a RecoveryRound<'_>,
    opening: Instant,
    closing: Instant,
) -> TestResult<ControlledEnclosedDate<'a>> {
    let calls: RefCell<Vec<LocalRead>> = RefCell::new(Vec::new());
    let capture_time: Cell<Instant> = Cell::new(opening);
    let states: [LocalState; 2] = [(Err(23), Ok(127)), (Ok(2), Err(9))];
    let state: Cell<LocalState> = Cell::new(states[0]);
    let coordinates: u64 = 941;
    let (date, retained, observed): (ControlledEnclosedDate<'_>, u64, [LocalState; 2]) =
        checked(round.observe_local_clock_for_test(
            || {
                calls.borrow_mut().push(LocalRead::CaptureTime);
                capture_time.replace(closing)
            },
            || {
                calls.borrow_mut().push(LocalRead::State);
                state.replace(states[1])
            },
            || {
                calls.borrow_mut().push(LocalRead::Coordinates);
                Ok::<u64, IntervalError>(coordinates)
            },
            || {
                calls.borrow_mut().push(LocalRead::ReturnTime);
                Some(closing)
            },
        ))?;
    assert_eq!(
        calls.into_inner(),
        [
            LocalRead::CaptureTime,
            LocalRead::State,
            LocalRead::Coordinates,
            LocalRead::State,
            LocalRead::CaptureTime,
            LocalRead::ReturnTime,
        ]
    );
    assert_eq!(retained, coordinates);
    assert_eq!(observed, states);
    Ok(date)
}

/// Keep an independent coordinate refusal distinct from signed-evidence failures.
#[derive(Debug, Eq, PartialEq)]
enum LocalReadRefusal {
    /// Scripted primary coordinate failure.
    Coordinate,
    /// Original guard or enclosure refusal.
    Evidence(IntervalError),
}

impl From<IntervalError> for LocalReadRefusal {
    fn from(error: IntervalError) -> Self {
        Self::Evidence(error)
    }
}

/// Prevent later reads after the primary failure or a reached opening cutoff.
/// # Panics
/// Panics if the refusal changes or invokes another observation.
fn check_state_capture_refusals(round: &RecoveryRound<'_>, opening: Instant) {
    for (start, expected, sequence) in [
        (
            opening,
            LocalReadRefusal::Coordinate,
            &[
                LocalRead::CaptureTime,
                LocalRead::State,
                LocalRead::Coordinates,
            ][..],
        ),
        (
            round.round.cutoff,
            LocalReadRefusal::Evidence(IntervalError::Expired),
            &[LocalRead::CaptureTime][..],
        ),
    ] {
        let calls: RefCell<Vec<LocalRead>> = RefCell::new(Vec::new());
        let refused: Result<(ControlledEnclosedDate<'_>, (), [(); 2]), LocalReadRefusal> = round
            .observe_local_clock_for_test(
                || {
                    calls.borrow_mut().push(LocalRead::CaptureTime);
                    start
                },
                || calls.borrow_mut().push(LocalRead::State),
                || {
                    calls.borrow_mut().push(LocalRead::Coordinates);
                    Err(LocalReadRefusal::Coordinate)
                },
                || {
                    calls.borrow_mut().push(LocalRead::ReturnTime);
                    Some(start)
                },
            );
        assert_eq!(refused.err(), Some(expected));
        assert_eq!(calls.into_inner().as_slice(), sequence);
    }
}

/// Assert that an unavailable round never reaches the original clock reader.
/// # Panics
/// Panics if any supplied observation is attempted.
fn refused_clock_without_read(round: &RecoveryRound<'_>) -> Option<IntervalError> {
    let calls: RefCell<Vec<LocalRead>> = RefCell::new(Vec::new());
    let refused: Result<(ControlledEnclosedDate<'_>, (), [(); 2]), IntervalError> = round
        .observe_local_clock_for_test(
            || {
                calls.borrow_mut().push(LocalRead::CaptureTime);
                Instant::now()
            },
            || calls.borrow_mut().push(LocalRead::State),
            || {
                calls.borrow_mut().push(LocalRead::Coordinates);
                Err(IntervalError::ClockUnavailable)
            },
            || {
                calls.borrow_mut().push(LocalRead::ReturnTime);
                None
            },
        );
    let no_calls: [LocalRead; 0] = [];
    assert_eq!(calls.into_inner(), no_calls);
    refused.err()
}

/// Check the closing sample against the actual capture and the original cutoff.
/// # Panics
/// Panics if opening a narrowed or late bracket produces an observation.
fn check_capture_closing_refusals(round: &RecoveryRound<'_>, opening: Instant, closing: Instant) {
    let cutoff: Instant = round.round.cutoff;
    for ([start, end], returned_at, expected) in [
        (
            [opening, closing],
            Some(opening),
            IntervalError::CaptureOrder,
        ),
        ([opening, closing], Some(cutoff), IntervalError::Expired),
        ([opening, closing], None, IntervalError::ClockUnavailable),
        ([opening, cutoff], Some(cutoff), IntervalError::Expired),
        (
            [closing, opening],
            Some(closing),
            IntervalError::CaptureOrder,
        ),
    ] {
        let read_time: Cell<Instant> = Cell::new(start);
        let observation: Result<(ControlledEnclosedDate<'_>, (), [(); 2]), IntervalError> = round
            .observe_local_clock_for_test(
                || read_time.replace(end),
                || (),
                || Ok(()),
                || returned_at,
            );
        assert_eq!(observation.err(), Some(expected));
    }
}
