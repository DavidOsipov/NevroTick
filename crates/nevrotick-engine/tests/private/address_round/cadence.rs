// SPDX-License-Identifier: GPL-2.0-only
//! Exercise the controlled cadence owner from independent evidence through actual address admission.

use super::{
    Check, ReplyKind, ReplyPeer, SeenQuery, assert_round_source, bind_peer, check_query,
    checked_config, classify_native_report, fixed_entropy, observe_queries, require_query, runtime,
};
use crate::{
    AddressAttempt, AddressAttemptWindow, AddressRoundConfig, AddressRoundEnd, ConfirmedSendTiming,
    ControlHandle, ControlSchedule, CorrelatedResponseTiming, PilotError, SendDisposition,
    SoftwareClock, SourceAddressSet, SourceConfigurationSnapshot, SourceHandle,
    SourcePolicyAuthority, SourcePolicyError, SourcePolicyLimits, Status,
    cadence::{
        CadenceActivation, CadenceActivity, CadenceClaimIdentity, CadenceDeferral, CadenceEvidence,
        CadenceFrameIdentity, CadenceHold, CadenceObservation, CadencePolicyIssuer, CadenceRefusal,
        CadenceRoundCompletion, CadenceRoundOutcome, CadenceRoundReceipt, CadenceRoundStart,
        CadenceRoundWork, CadenceStatus, CadenceTiming,
        CadenceTrigger::{self, RoundInFlight},
        CadenceUpdate, ControlledCadence, ControlledCadenceClock,
    },
    series::TestFinalGuardEvent,
};
use std::{
    cell::Cell,
    io,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    num::NonZeroU64,
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

/// Controlled source policy, two distinct native endpoints and quiet driver controls.
struct Fixture {
    /// Keeps the original source policy owner available for a superseded-definition control.
    authority: SourcePolicyAuthority,
    /// Actual selected source.
    source: SourceHandle,
    /// Original checked configuration.
    configuration: SourceConfigurationSnapshot,
    /// First and neighboring endpoint in a single bounded source definition.
    peers: [SocketAddr; 2],
    /// Owned native peers, retained for direct forbidden-traffic observations.
    sockets: [UdpSocket; 2],
    /// Do not interfere with the ordinary real reply.
    controls: ControlSchedule,
}

impl Fixture {
    /// Install an independent laboratory source and bind two real fixture peers.
    /// # Errors
    /// Preserve runtime, socket, policy installation and control setup failures.
    fn new() -> Check<Self> {
        drop(runtime()?);
        let mut authority: SourcePolicyAuthority = crate::source_policy::isolated_authority(
            SourcePolicyLimits::new(1, 2, Duration::from_millis(1), Duration::from_millis(4))?,
        )?;
        let source: SourceHandle = authority.source(0)?;
        let first: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let second: UdpSocket = bind_peer(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let peers: [SocketAddr; 2] = [first.local_addr()?, second.local_addr()?];
        let configuration: SourceConfigurationSnapshot =
            authority.install_source_configuration(&source, SourceAddressSet::new(&peers)?)?;
        Ok(Self {
            authority,
            source,
            configuration,
            peers,
            sockets: [first, second],
            controls: ControlSchedule::new(None, None)?,
        })
    }

    /// Select the real controlled driver without publishing any endpoint.
    /// # Errors
    /// Preserve refusal of an already attached issuer or a withdrawn frame.
    fn driver(
        &self,
        issuer: &mut CadencePolicyIssuer,
        clock: &ControlledCadenceClock,
    ) -> Result<ControlledCadence<'_>, CadenceRefusal> {
        ControlledCadence::new(
            issuer,
            clock,
            &self.source,
            &self.configuration,
            &self.controls,
        )
    }

    /// Independently require no permanent reservation and no datagram for this endpoint.
    /// # Errors
    /// Preserve errors from observing the actual fixture socket.
    /// # Panics
    /// Reject an unexpected catalogue outcome or any received datagram.
    fn assert_untouched(&self, peer: SocketAddr, socket: &UdpSocket) -> Check<()> {
        assert!(matches!(
            self.source.policy_snapshot(peer),
            Err(SourcePolicyError::UnknownEndpoint)
        ));
        assert_eq!(observe_queries(socket)?.0, 0);
        Ok(())
    }
}

/// Derive a distinct next coordinate in the controlled cadence fixture frame.
///
/// # Errors
/// Return overflow if the next coordinate is unrepresentable.
fn tick_after(reading: Instant) -> Result<Instant, PilotError> {
    reading
        .checked_add(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)
}

/// Use independent one-tick separation and an ample original inner deadline.
/// # Errors
/// Return overflow if either fixture deadline is unrepresentable.
fn window() -> Check<(Instant, Instant, Instant)> {
    let early: Instant = Instant::now();
    let due: Instant = tick_after(early)?;
    let cutoff: Instant = due
        .checked_add(Duration::from_secs(5))
        .ok_or(PilotError::DeadlineOverflow)?;
    Ok((early, due, cutoff))
}

/// Count precisely one invocation of the real configured preparation fill.
fn count_entropy(calls: &Cell<u8>) -> impl FnOnce(&mut [u8; 24]) -> Result<(), PilotError> + '_ {
    |bytes: &mut [u8; 24]| {
        calls.set(
            calls
                .get()
                .checked_add(1)
                .ok_or(PilotError::InternalState)?,
        );
        fixed_entropy(bytes);
        Ok(())
    }
}

/// Save and activate original A through the real owner.
/// # Errors
/// Preserve failures to issue, save or activate A.
/// # Panics
/// Reject an activation that reports the wrong revision, activity or claim state.
fn install_a(
    issuer: &mut CadencePolicyIssuer,
    clock: &ControlledCadenceClock,
    driver: &mut ControlledCadence<'_>,
    timing: CadenceTiming,
) -> Check<CadenceUpdate> {
    let a: CadenceUpdate = issuer.issue(clock, None, NonZeroU64::MIN, timing)?;
    driver.observe(&issuer.observe(&a, CadenceEvidence::Saved)?, clock)?;
    let (status, previous): (CadenceStatus, Option<CadenceRoundReceipt>) =
        driver.activate(&a, clock)?.into_parts();
    assert_eq!(status.activity, CadenceActivity::Effective);
    assert_eq!(status.installed, Some(NonZeroU64::MIN));
    assert!(!status.claimed);
    assert!(previous.is_none());
    Ok(a)
}

/// A saved B is fenced until exact activation, then readback cannot reopen its real round.
/// # Errors
/// Preserve the policy, clock, driver and peer failures from either case.
#[test]
fn confirmed_update_lost_ack_readback_does_not_reopen_claim() -> Check<()> {
    for spent_a in [false, true] {
        confirmed_update(spent_a)?;
    }
    Ok(())
}

/// Observe exact B through uncertain commit, applying, uncertain activation and an actual reply.
/// # Errors
/// Preserve setup, policy, clock and peer observation failures.
/// # Panics
/// Reject early effects or any activation before the exact saved operation is known.
fn confirmed_update(spent_a: bool) -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, _]: [SocketAddr; 2] = fixture.peers;
    let [first_peer, _]: &[UdpSocket; 2] = &fixture.sockets;
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let calls: Cell<u8> = Cell::new(0);
    assert_eq!(
        driver.trigger_with_entropy(&clock, checked_config(&[first])?, count_entropy(&calls)),
        CadenceTrigger::Early
    );
    fixture.assert_untouched(first, first_peer)?;
    assert_eq!(calls.get(), 0);
    clock.advance_to(due)?;
    if spent_a {
        assert_eq!(
            driver.trigger_with_entropy(&clock, checked_config(&[first])?, |_: &mut [u8; 24]| Err(
                PilotError::Entropy
            )),
            CadenceTrigger::Claimed,
        );
        assert!(matches!(
            driver.round_outcome(),
            Some(CadenceRoundOutcome::PreparationRefused(PilotError::Entropy))
        ));
    }
    let previous: CadenceStatus = driver.status(&clock)?;
    assert_eq!(previous.claimed, spent_a);
    let next_due: Instant = due
        .checked_add(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let next_cutoff: Instant = cutoff
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let coordinates: (Instant, Instant) = (next_due, next_cutoff);
    let (b, revision): (CadenceUpdate, NonZeroU64) = observe_confirmed_b(
        &fixture,
        &mut driver,
        &clock,
        &mut issuer,
        previous,
        coordinates,
        &calls,
    )?;
    let updates: (&CadenceUpdate, &CadenceUpdate) = (&a, &b);
    assert_confirmed_reply(
        &fixture,
        &mut driver,
        &mut clock,
        updates,
        revision,
        coordinates,
        &calls,
    )
}

/// Delay delivery of genuinely saved B while pressing for another operation and for A's due round.
/// # Errors
/// Preserve unexpected failures to issue, observe or read actual policy or peer state.
/// # Panics
/// Reject superseding issuance, early effects, regressed evidence or premature activation.
fn observe_confirmed_b(
    fixture: &Fixture,
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    issuer: &mut CadencePolicyIssuer,
    previous: CadenceStatus,
    coordinates: (Instant, Instant),
    calls: &Cell<u8>,
) -> Check<(CadenceUpdate, NonZeroU64)> {
    let [first_peer, next_peer]: &[UdpSocket; 2] = &fixture.sockets;
    let next: SocketAddr = fixture.peers[1];
    let (due, cutoff): (Instant, Instant) = coordinates;
    let revision: NonZeroU64 = NonZeroU64::new(2).ok_or(PilotError::InternalState)?;
    let timing: CadenceTiming = CadenceTiming::new(clock, Duration::from_secs(17), due, cutoff)?;
    let b: CadenceUpdate = issuer.issue(clock, previous.saved, revision, timing)?;
    let uncertain: CadenceObservation = issuer.observe(&b, CadenceEvidence::CommitIndeterminate)?;
    let saved: CadenceObservation = issuer.observe(&b, CadenceEvidence::Saved)?;
    let third: NonZeroU64 = NonZeroU64::new(3).ok_or(PilotError::InternalState)?;
    assert!(matches!(
        issuer.issue(
            clock,
            previous.saved,
            third,
            CadenceTiming::new(clock, Duration::from_secs(23), due, cutoff)?
        ),
        Err(CadenceRefusal::PendingUpdate)
    ));
    let undelivered: CadenceStatus = driver.status(clock)?;
    assert_eq!(undelivered.activity, CadenceActivity::Indeterminate);
    assert_eq!(
        (
            undelivered.saved,
            undelivered.installed,
            undelivered.claimed
        ),
        (previous.saved, previous.installed, previous.claimed)
    );
    assert_eq!(
        driver.trigger_with_entropy(clock, checked_config(&[next])?, count_entropy(calls)),
        CadenceTrigger::Unreconciled
    );
    driver.observe(&uncertain, clock)?;
    assert_eq!(driver.status(clock)?.saved, previous.saved);
    assert!(matches!(
        driver.activate(&b, clock),
        Err(CadenceRefusal::Observation)
    ));
    driver.observe(&saved, clock)?;
    let applying: CadenceStatus = driver.status(clock)?;
    assert_eq!(
        (
            applying.saved,
            applying.installed,
            applying.activity,
            applying.claimed
        ),
        (
            Some(revision),
            previous.installed,
            CadenceActivity::Applying,
            previous.claimed
        )
    );
    assert_eq!(
        driver.trigger_with_entropy(clock, checked_config(&[next])?, count_entropy(calls)),
        CadenceTrigger::Unreconciled
    );
    driver.observe(
        &issuer.observe(&b, CadenceEvidence::ActivationIndeterminate)?,
        clock,
    )?;
    assert_eq!(driver.status(clock)?.saved, Some(revision));
    assert_eq!(
        driver.status(clock)?.activity,
        CadenceActivity::Indeterminate
    );
    assert_eq!(driver.readback(&b, clock), Err(CadenceRefusal::Observation));
    assert!(matches!(
        issuer.observe(&b, CadenceEvidence::NotCommitted),
        Err(CadenceRefusal::Observation)
    ));
    assert_eq!(
        driver.observe(&saved, clock),
        Err(CadenceRefusal::Observation)
    );
    assert_eq!(
        driver.trigger_with_entropy(clock, checked_config(&[next])?, count_entropy(calls)),
        CadenceTrigger::Unreconciled
    );
    fixture.assert_untouched(next, next_peer)?;
    assert_eq!(observe_queries(first_peer)?.0, 0);
    assert_eq!(calls.get(), 0);
    Ok((b, revision))
}

/// Recover B's activation by readback, observe one native reply and require a spent claim.
/// # Errors
/// Preserve failures from activation, status and the real peer's setup and completion.
/// # Panics
/// Reject changed policy or deadlines, lost receipt history or repeat effects.
fn assert_confirmed_reply(
    fixture: &Fixture,
    driver: &mut ControlledCadence<'_>,
    clock: &mut ControlledCadenceClock,
    updates: (&CadenceUpdate, &CadenceUpdate),
    revision: NonZeroU64,
    timing: (Instant, Instant),
    calls: &Cell<u8>,
) -> Check<()> {
    let (a, b): (&CadenceUpdate, &CadenceUpdate) = updates;
    let (due, cutoff): (Instant, Instant) = timing;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let [first_peer, next_peer]: &[UdpSocket; 2] = &fixture.sockets;
    let _lost_ack: CadenceActivation = driver.activate(b, clock)?;
    assert_eq!(driver.readback(a, clock), Err(CadenceRefusal::Observation));
    let readback: CadenceStatus = driver.readback(b, clock)?;
    assert_eq!(readback, driver.status(clock)?);
    assert_eq!(readback.activity, CadenceActivity::Effective);
    assert_eq!(
        (readback.saved, readback.installed, readback.frame),
        (Some(revision), Some(revision), NonZeroU64::MIN)
    );
    assert_eq!(
        (
            readback.interval,
            readback.due,
            readback.cutoff,
            readback.claimed
        ),
        (
            Some(Duration::from_secs(17)),
            Some(due),
            Some(cutoff),
            false
        )
    );

    assert_eq!(
        driver.trigger_with_entropy(clock, checked_config(&[next])?, count_entropy(calls)),
        CadenceTrigger::Early
    );
    fixture.assert_untouched(next, next_peer)?;
    assert_eq!(calls.get(), 0);
    clock.advance_to(due)?;

    let peer: ReplyPeer = ReplyPeer::spawn(first_peer.try_clone()?, ReplyKind::Ordinary)?;
    let trigger: CadenceTrigger = driver.trigger(clock, checked_config(&[first])?);
    let seen: Option<SeenQuery> = peer.finish()?;
    assert_eq!(trigger, CadenceTrigger::Claimed);
    let Some(CadenceRoundOutcome::Report(report)) = driver.round_outcome() else {
        return Err(PilotError::InternalState.into());
    };
    classify_native_report(report)?;
    check_query(&require_query(seen)?);
    assert_eq!(report.end(), AddressRoundEnd::Reply);
    let [attempt]: &[AddressAttempt] = report.attempts() else {
        return Err(PilotError::InternalState.into());
    };
    assert_eq!(attempt.peer(), first);
    assert!(attempt.terminal_at() < cutoff);
    assert!(
        attempt
            .report()
            .facts()
            .and_then(crate::TransportFacts::source_configuration)
            .is_some_and(|actual: &SourceConfigurationSnapshot| actual
                .same_configuration(&fixture.configuration))
    );
    assert!(report.cleanup_errors().iter().all(Option::is_none));

    let consumed: CadenceStatus = driver.readback(b, clock)?;
    assert!(consumed.claimed);
    assert!(matches!(
        driver.activate(b, clock),
        Err(CadenceRefusal::Observation)
    ));
    clock.advance_to(cutoff)?;
    assert_eq!(
        driver.trigger_with_entropy(clock, checked_config(&[next])?, count_entropy(calls)),
        CadenceTrigger::AlreadyClaimed
    );
    assert_eq!(driver.readback(b, clock)?, consumed);
    assert!(matches!(
        driver.round_outcome(),
        Some(CadenceRoundOutcome::Report(_))
    ));
    fixture.assert_untouched(next, next_peer)?;
    assert_eq!(observe_queries(first_peer)?.0, 0);
    assert_eq!(calls.get(), 0);
    Ok(())
}

/// Exact no-commit leaves A's own unspent or spent claim unchanged across a B operation.
/// # Errors
/// Preserve failures from setup, reconciliation and observing the actual sockets.
/// # Panics
/// Reject a changed A, reconciliation by a different operation or any UDP traffic.
#[test]
fn no_commit_retains_unspent_and_spent_a() -> Check<()> {
    for spent_a in [false, true] {
        let fixture: Fixture = Fixture::new()?;
        let [first, next]: [SocketAddr; 2] = fixture.peers;
        let [first_peer, next_peer]: &[UdpSocket; 2] = &fixture.sockets;
        let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
        let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
        let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
        let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
        let a: CadenceUpdate = install_a(
            &mut issuer,
            &clock,
            &mut driver,
            CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
        )?;
        clock.advance_to(due)?;
        let calls: Cell<u8> = Cell::new(0);
        let refuse_fill = |_: &mut [u8; 24]| -> Result<(), PilotError> {
            calls.set(
                calls
                    .get()
                    .checked_add(1)
                    .ok_or(PilotError::InternalState)?,
            );
            Err(PilotError::Entropy)
        };
        if spent_a {
            assert_eq!(
                driver.trigger_with_entropy(&clock, checked_config(&[first])?, refuse_fill),
                CadenceTrigger::Claimed
            );
        }
        let hold: CadenceHold = driver.defer(&issuer, &a, &clock, CadenceDeferral::Pause)?;
        let previous: CadenceStatus = driver.status(&clock)?;
        let candidate: NonZeroU64 = NonZeroU64::new(2).ok_or(PilotError::InternalState)?;
        let b: CadenceUpdate = issuer.issue(
            &clock,
            previous.saved,
            candidate,
            CadenceTiming::new(&clock, Duration::from_secs(17), due, cutoff)?,
        )?;
        let c: NonZeroU64 = NonZeroU64::new(3).ok_or(PilotError::InternalState)?;
        assert!(matches!(
            issuer.issue(
                &clock,
                previous.saved,
                c,
                CadenceTiming::new(&clock, Duration::from_secs(23), due, cutoff)?
            ),
            Err(CadenceRefusal::PendingUpdate)
        ));
        let uncertain: CadenceStatus = driver.status(&clock)?;
        assert_eq!(uncertain.activity, CadenceActivity::Indeterminate);
        assert_eq!(uncertain.saved, previous.saved);
        assert_eq!(
            driver.resume(&issuer, &a, &clock, &hold),
            Err(CadenceRefusal::Observation)
        );
        assert!(matches!(
            driver.defer(&issuer, &a, &clock, CadenceDeferral::Pause),
            Err(CadenceRefusal::Observation)
        ));
        assert_eq!(
            driver.trigger_with_entropy(&clock, checked_config(&[next])?, count_entropy(&calls)),
            CadenceTrigger::Unreconciled
        );
        let delayed: CadenceObservation =
            issuer.observe(&b, CadenceEvidence::CommitIndeterminate)?;
        driver.observe(&delayed, &clock)?;
        assert_eq!(driver.status(&clock)?, uncertain);
        fixture.assert_untouched(next, next_peer)?;
        assert_eq!(calls.get(), u8::from(spent_a));
        driver.observe(&issuer.observe(&b, CadenceEvidence::NotCommitted)?, &clock)?;
        assert_eq!(driver.readback(&a, &clock)?, previous);
        driver.resume(&issuer, &a, &clock, &hold)?;
        assert_eq!(
            driver.observe(&delayed, &clock),
            Err(CadenceRefusal::Observation)
        );
        assert_eq!(
            driver.trigger_with_entropy(&clock, checked_config(&[first])?, refuse_fill),
            if spent_a {
                CadenceTrigger::AlreadyClaimed
            } else {
                CadenceTrigger::Claimed
            },
        );
        assert_eq!(calls.get(), 1);
        assert!(matches!(
            driver.round_outcome(),
            Some(CadenceRoundOutcome::PreparationRefused(PilotError::Entropy))
        ));
        assert_eq!(observe_queries(first_peer)?.0, 0);
        assert_eq!(observe_queries(next_peer)?.0, 0);
    }
    Ok(())
}

/// Same-numeric foreign observations and a withdrawn frame cannot bind or reach entropy.
/// # Errors
/// Preserve fixture setup, clock and policy operation failures.
/// # Panics
/// Reject admission, state changes or effects from foreign or withdrawn custody.
#[test]
fn foreign_and_withdrawn_frames_do_not_bind() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let [first_peer, next_peer]: &[UdpSocket; 2] = &fixture.sockets;
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let foreign_clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut foreign_issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let foreign: CadenceUpdate = foreign_issuer.issue(
        &clock,
        None,
        NonZeroU64::MIN,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    assert!(matches!(
        issuer.observe(&foreign, CadenceEvidence::Saved),
        Err(CadenceRefusal::PolicyIssuer)
    ));
    assert_eq!(
        driver.observe(
            &foreign_issuer.observe(&foreign, CadenceEvidence::Saved)?,
            &clock
        ),
        Err(CadenceRefusal::PolicyIssuer)
    );
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    assert_eq!(
        driver.readback(&foreign, &clock),
        Err(CadenceRefusal::PolicyIssuer)
    );
    assert_frame_issuance_is_bound(
        &mut issuer,
        &mut driver,
        &clock,
        &foreign_clock,
        (due, cutoff),
    )?;
    let installed: CadenceStatus = driver.status(&clock)?;
    assert_eq!(
        driver.readback(&a, &foreign_clock),
        Err(CadenceRefusal::ClockFrame)
    );
    let calls: Cell<u8> = Cell::new(0);
    assert_eq!(
        driver.trigger_with_entropy(
            &foreign_clock,
            checked_config(&[first])?,
            count_entropy(&calls)
        ),
        CadenceTrigger::FrameUnavailable
    );
    assert_eq!(driver.status(&clock)?, installed);
    clock.advance_to(due)?;
    assert_eq!(
        clock.advance_to(early),
        Err(CadenceRefusal::ClockRegression)
    );
    let prior_timing: CadenceTiming =
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?;
    withdraw_paused_owner(
        &mut driver,
        &issuer,
        &foreign_issuer,
        &a,
        &mut clock,
        &foreign_clock,
    )?;
    let revision: NonZeroU64 = NonZeroU64::new(2).ok_or(PilotError::InternalState)?;
    assert!(matches!(
        issuer.issue(&clock, Some(NonZeroU64::MIN), revision, prior_timing),
        Err(CadenceRefusal::ClockFrame)
    ));
    assert_eq!(clock.advance_to(due), Err(CadenceRefusal::ClockFrame));
    assert_eq!(driver.readback(&a, &clock), Err(CadenceRefusal::ClockFrame));
    assert_eq!(
        driver.status(&clock)?.activity,
        CadenceActivity::FrameUnavailable
    );
    assert_eq!(
        driver.trigger_with_entropy(&clock, checked_config(&[next])?, count_entropy(&calls)),
        CadenceTrigger::FrameUnavailable
    );
    assert_eq!(calls.get(), 0);
    assert!(!driver.status(&clock)?.claimed);
    fixture.assert_untouched(first, first_peer)?;
    fixture.assert_untouched(next, next_peer)?;
    Ok(())
}

/// Withhold the exact frame after attempting to transfer a pause to
/// another authority with identical labels.
/// # Errors
/// Preserve refusal of the valid pause or the original installed readback.
/// # Panics
/// Reject a foreign change or release after frame withdrawal.
fn withdraw_paused_owner(
    driver: &mut ControlledCadence<'_>,
    issuer: &CadencePolicyIssuer,
    foreign_issuer: &CadencePolicyIssuer,
    update: &CadenceUpdate,
    clock: &mut ControlledCadenceClock,
    foreign_clock: &ControlledCadenceClock,
) -> Check<()> {
    let installed: CadenceStatus = driver.readback(update, clock)?;
    assert!(matches!(
        driver.defer(foreign_issuer, update, clock, CadenceDeferral::Pause),
        Err(CadenceRefusal::PolicyIssuer)
    ));
    assert_eq!(driver.readback(update, clock)?, installed);
    let hold: CadenceHold = driver.defer(issuer, update, clock, CadenceDeferral::Pause)?;
    assert_eq!(
        driver.resume(foreign_issuer, update, clock, &hold),
        Err(CadenceRefusal::PolicyIssuer)
    );
    assert_eq!(
        driver.resume(issuer, update, foreign_clock, &hold),
        Err(CadenceRefusal::ClockFrame)
    );
    assert_eq!(
        driver.readback(update, clock)?.deferral,
        Some(CadenceDeferral::Pause)
    );
    clock.withdraw();
    assert_eq!(
        driver.resume(issuer, update, clock, &hold),
        Err(CadenceRefusal::ClockFrame)
    );
    Ok(())
}

/// Independently refuse foreign custody and foreign timing with the original numeric frame label.
/// # Errors
/// Preserve unexpected failures constructing or reconciling the genuine neighboring update.
/// # Panics
/// Reject acceptance of a foreign frame, foreign timing or mismatched predecessor.
fn assert_frame_issuance_is_bound(
    issuer: &mut CadencePolicyIssuer,
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    foreign_clock: &ControlledCadenceClock,
    coordinates: (Instant, Instant),
) -> Check<()> {
    let (due, cutoff): (Instant, Instant) = coordinates;
    let predecessor: Option<NonZeroU64> = Some(NonZeroU64::MIN);
    let revision: NonZeroU64 = NonZeroU64::new(2).ok_or(PilotError::InternalState)?;
    let interval: Duration = Duration::from_secs(11);
    let previous: CadenceStatus = driver.status(clock)?;
    assert!(matches!(
        issuer.issue(
            foreign_clock,
            predecessor,
            revision,
            CadenceTiming::new(foreign_clock, interval, due, cutoff)?
        ),
        Err(CadenceRefusal::ClockFrame)
    ));
    assert!(matches!(
        issuer.issue(
            clock,
            predecessor,
            revision,
            CadenceTiming::new(foreign_clock, interval, due, cutoff)?
        ),
        Err(CadenceRefusal::ClockFrame)
    ));
    assert!(matches!(
        issuer.issue(
            clock,
            None,
            revision,
            CadenceTiming::new(clock, interval, due, cutoff)?
        ),
        Err(CadenceRefusal::Predecessor)
    ));
    assert_eq!(driver.status(clock)?, previous);
    let genuine: CadenceUpdate = issuer.issue(
        clock,
        predecessor,
        revision,
        CadenceTiming::new(clock, interval, due, cutoff)?,
    )?;
    driver.observe(
        &issuer.observe(&genuine, CadenceEvidence::NotCommitted)?,
        clock,
    )?;
    assert_eq!(driver.status(clock)?, previous);
    Ok(())
}

/// Due claims spend themselves before the actual inner cutoff and configured-source refusals.
/// # Errors
/// Preserve fixture setup, policy replacement and actual socket observation failures.
/// # Panics
/// Reject a lost refusal, a reopened claim, entropy or UDP traffic.
#[test]
fn inner_cutoff_and_source_refusal_keep_first_outcome() -> Check<()> {
    let mut fixture: Fixture = Fixture::new()?;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let now: Instant = Instant::now();
    let past_due: Instant = now
        .checked_sub(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, past_due);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = ControlledCadence::new(
        &mut issuer,
        &clock,
        &fixture.source,
        &fixture.configuration,
        &fixture.controls,
    )?;
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), past_due, now)?,
    )?;
    let calls: Cell<u8> = Cell::new(0);
    assert_eq!(
        driver.trigger_with_entropy(&clock, checked_config(&[first])?, count_entropy(&calls)),
        CadenceTrigger::Claimed
    );
    assert!(matches!(
        driver.round_outcome(),
        Some(CadenceRoundOutcome::CutoffElapsed)
    ));
    assert!(fixture.source.policy_snapshot(first).is_ok());
    clock.advance_to(now)?;
    assert_eq!(
        driver.trigger_with_entropy(&clock, checked_config(&[next])?, count_entropy(&calls)),
        CadenceTrigger::AlreadyClaimed
    );
    assert!(matches!(
        driver.round_outcome(),
        Some(CadenceRoundOutcome::CutoffElapsed)
    ));
    assert_eq!(driver.readback(&a, &clock)?.cutoff, Some(now));

    let _replacement: SourceConfigurationSnapshot =
        fixture.authority.replace_source_configuration(
            &fixture.configuration,
            SourceAddressSet::new(&[first, next])?,
        )?;
    let future: Instant = now
        .checked_add(Duration::from_secs(5))
        .ok_or(PilotError::DeadlineOverflow)?;
    let revision: NonZeroU64 = NonZeroU64::new(2).ok_or(PilotError::InternalState)?;
    let b: CadenceUpdate = issuer.issue(
        &clock,
        Some(NonZeroU64::MIN),
        revision,
        CadenceTiming::new(&clock, Duration::from_secs(17), now, future)?,
    )?;
    driver.observe(&issuer.observe(&b, CadenceEvidence::Saved)?, &clock)?;
    let (status, previous): (CadenceStatus, Option<CadenceRoundReceipt>) =
        driver.activate(&b, &clock)?.into_parts();
    assert_eq!(status.activity, CadenceActivity::Effective);
    let previous: CadenceRoundReceipt = previous.ok_or(PilotError::InternalState)?;
    assert_eq!(previous.revision(), NonZeroU64::MIN);
    assert_eq!(previous.cutoff(), now);
    assert!(matches!(
        previous.into_outcome(),
        CadenceRoundOutcome::CutoffElapsed
    ));
    assert_eq!(
        driver.trigger_with_entropy(&clock, checked_config(&[next])?, count_entropy(&calls)),
        CadenceTrigger::Claimed
    );
    assert!(matches!(
        driver.round_outcome(),
        Some(CadenceRoundOutcome::SourceRefused(
            SourcePolicyError::ConfigurationChanged
        ))
    ));
    assert_eq!(
        driver.trigger_with_entropy(&clock, checked_config(&[first])?, count_entropy(&calls)),
        CadenceTrigger::AlreadyClaimed
    );
    assert!(matches!(
        driver.round_outcome(),
        Some(CadenceRoundOutcome::SourceRefused(
            SourcePolicyError::ConfigurationChanged
        ))
    ));
    assert_eq!(calls.get(), 0);
    assert_eq!(observe_queries(&fixture.sockets[0])?.0, 0);
    fixture.assert_untouched(next, &fixture.sockets[1])?;
    Ok(())
}

/// The mandatory checked timing constructor rejects invalid values beside the accepted neighbor.
/// # Errors
/// Preserve overflow when constructing fixture coordinates.
/// # Panics
/// Reject acceptance of an invalid interval or deadline, or refusal of the valid neighbor.
#[test]
fn cadence_timing_rejects_invalid_coordinates() -> Check<()> {
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    assert!(matches!(
        CadenceTiming::new(&clock, Duration::ZERO, due, cutoff),
        Err(CadenceRefusal::Timing)
    ));
    assert!(matches!(
        CadenceTiming::new(&clock, Duration::from_nanos(1), due, due),
        Err(CadenceRefusal::Timing)
    ));
    assert!(matches!(
        CadenceTiming::new(&clock, Duration::from_nanos(1), due, early),
        Err(CadenceRefusal::Timing)
    ));
    assert!(CadenceTiming::new(&clock, Duration::from_nanos(1), due, cutoff).is_ok());
    Ok(())
}

/// Neither a simultaneous second owner nor recreation can reuse issuer authority.
/// # Errors
/// Preserve setup, first attachment, activation or readback failures.
/// # Panics
/// Reject any second attachment or a failure to read the first activation as effective.
#[test]
fn one_driver_per_issuer_even_after_drop() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    {
        let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
        assert!(matches!(
            fixture.driver(&mut issuer, &clock),
            Err(CadenceRefusal::OwnerAttached),
        ));
        let a: CadenceUpdate = install_a(
            &mut issuer,
            &clock,
            &mut driver,
            CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
        )?;
        assert_eq!(
            driver.readback(&a, &clock)?.activity,
            CadenceActivity::Effective
        );
    }
    assert!(matches!(
        fixture.driver(&mut issuer, &clock),
        Err(CadenceRefusal::OwnerAttached),
    ));
    fixture.assert_untouched(fixture.peers[0], &fixture.sockets[0])?;
    Ok(())
}

/// Exercise each edge on a fresh installation so a prior claim cannot mask it.
/// # Errors
/// Propagate setup, timing, claim readback or peer observation failures.
/// # Panics
/// Only an eligible reading may bind and reach entropy preparation.
fn check_address_edges() -> Check<()> {
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let last: Instant = cutoff
        .checked_sub(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    for (reading, claimed, bound) in [
        (early, false, false),
        (due, true, true),
        (tick_after(due)?, true, true),
        (last, true, true),
        (cutoff, true, false),
        (tick_after(cutoff)?, true, false),
    ] {
        let fixture: Fixture = Fixture::new()?;
        let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
        let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
        let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
        let update: CadenceUpdate = install_a(
            &mut issuer,
            &clock,
            &mut driver,
            CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
        )?;
        clock.advance_to(reading)?;
        let calls: Cell<usize> = Cell::new(0);
        let peer: SocketAddr = fixture.peers[0];
        let trigger: CadenceTrigger =
            driver.trigger_with_entropy(&clock, checked_config(&[peer])?, |_| {
                calls.set(calls.get() + 1);
                Err(PilotError::InternalState)
            });
        assert_eq!(
            trigger,
            if claimed {
                CadenceTrigger::Claimed
            } else {
                CadenceTrigger::Early
            }
        );
        assert_eq!(driver.readback(&update, &clock)?.claimed, claimed);
        assert_eq!(calls.get(), usize::from(bound));
        if bound {
            assert!(fixture.source.policy_snapshot(peer).is_ok());
            assert!(matches!(
                driver.round_outcome(),
                Some(CadenceRoundOutcome::PreparationRefused(_))
            ));
        } else {
            fixture.assert_untouched(peer, &fixture.sockets[0])?;
            assert_eq!(
                matches!(
                    driver.round_outcome(),
                    Some(CadenceRoundOutcome::CutoffElapsed)
                ),
                claimed
            );
        }
    }
    Ok(())
}

/// Neither expiry nor early release may move a future due time. A replayed
/// release must name the exact hold even for two identical manual pauses.
/// # Errors
/// Preserve setup, policy and observation failures.
/// # Panics
/// Reject unexpected admission, debit, timing changes or lost deferral.
fn check_deferral_before_due() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let (now, expiry, cutoff): (Instant, Instant, Instant) = window()?;
    let due: Instant = tick_after(tick_after(expiry)?)?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, now);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let update: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let original: CadenceStatus = driver.readback(&update, &clock)?;
    let request: CadenceDeferral = CadenceDeferral::PostponeUntil(expiry);
    let first: CadenceHold = driver.defer(&issuer, &update, &clock, request)?;
    clock.advance_to(expiry)?;
    for elapsed in [now, expiry] {
        assert!(matches!(
            driver.defer(
                &issuer,
                &update,
                &clock,
                CadenceDeferral::PostponeUntil(elapsed)
            ),
            Err(CadenceRefusal::Timing)
        ));
    }
    clock.advance_to(tick_after(expiry)?)?;
    require_fenced(&fixture, &mut driver, &clock, CadenceTrigger::Early)?;
    assert_eq!(driver.readback(&update, &clock)?, original);
    let old: CadenceHold = driver.defer(&issuer, &update, &clock, CadenceDeferral::Pause)?;
    let recovered: CadenceHold = driver.defer(&issuer, &update, &clock, CadenceDeferral::Pause)?;
    driver.resume(&issuer, &update, &clock, &recovered)?;
    let hold: CadenceHold = driver.defer(&issuer, &update, &clock, CadenceDeferral::Pause)?;
    for stale in [&first, &old] {
        assert_eq!(
            driver.resume(&issuer, &update, &clock, stale),
            Err(CadenceRefusal::Deferral)
        );
    }
    let future: CadenceDeferral = CadenceDeferral::PostponeUntil(cutoff);
    assert!(matches!(
        driver.defer(&issuer, &update, &clock, future),
        Err(CadenceRefusal::Deferral)
    ));
    assert_eq!(
        driver.readback(&update, &clock)?.deferral,
        Some(CadenceDeferral::Pause)
    );
    driver.resume(&issuer, &update, &clock, &hold)?;
    let delayed: CadenceHold = driver.defer(&issuer, &update, &clock, future)?;
    driver.resume(&issuer, &update, &clock, &delayed)?;
    require_fenced(&fixture, &mut driver, &clock, CadenceTrigger::Early)?;
    assert_eq!(driver.readback(&update, &clock)?, original);
    Ok(())
}

/// A same-frame cutoff reading latches expiry before the real-time work clock reaches it.
/// # Errors
/// Preserve fixture setup, clock, policy or socket observation failures.
/// # Panics
/// Reject a late fixture, a lost cutoff refusal or any effects past the cutoff.
#[test]
fn same_frame_cutoff_consumes_without_binding() -> Check<()> {
    check_address_edges()?;
    check_deferral_before_due()?;
    let fixture: Fixture = Fixture::new()?;
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let hold: CadenceHold =
        driver.defer(&issuer, &a, &clock, CadenceDeferral::PostponeUntil(cutoff))?;
    clock.advance_to(due)?;
    require_fenced(&fixture, &mut driver, &clock, CadenceTrigger::Deferred)?;
    clock.advance_to(cutoff)?;
    assert_eq!(
        driver.resume(&issuer, &a, &clock, &hold),
        Err(CadenceRefusal::Deferral)
    );
    assert!(Instant::now() < cutoff);
    let calls: Cell<u8> = Cell::new(0);
    assert_eq!(
        driver.trigger_with_entropy(
            &clock,
            checked_config(&[fixture.peers[0]])?,
            count_entropy(&calls)
        ),
        CadenceTrigger::Claimed,
    );
    assert!(matches!(
        driver.round_outcome(),
        Some(CadenceRoundOutcome::CutoffElapsed)
    ));
    clock.advance_to(tick_after(cutoff)?)?;
    assert_eq!(
        driver.trigger_with_entropy(
            &clock,
            checked_config(&[fixture.peers[1]])?,
            count_entropy(&calls)
        ),
        CadenceTrigger::AlreadyClaimed,
    );
    assert_eq!(calls.get(), 0);
    assert!(driver.readback(&a, &clock)?.claimed);
    let receipt: CadenceRoundReceipt = driver
        .take_round_receipt()
        .ok_or(PilotError::InternalState)?;
    assert!(receipt.matches_claim(a.claim_identity()));
    assert_eq!(receipt.due(), due);
    assert_eq!(receipt.claim_reading(), cutoff);
    assert_eq!(receipt.cutoff(), cutoff);
    assert!(matches!(
        receipt.outcome(),
        CadenceRoundOutcome::CutoffElapsed
    ));
    assert!(driver.take_round_receipt().is_none());
    fixture.assert_untouched(fixture.peers[0], &fixture.sockets[0])?;
    fixture.assert_untouched(fixture.peers[1], &fixture.sockets[1])?;
    Ok(())
}

/// Independent upper bound for waiting at the real reply checkpoint.
const CADENCE_GUARD_WAIT: Duration = Duration::from_secs(5);

/// Admit an independently timed revision B through exact save and activation.
/// # Errors
/// Preserve timing, issuance, save observation or activation refusal.
/// # Panics
/// Reject an acknowledgement that differs from the exact installed schedule.
fn activate_b(
    driver: &mut ControlledCadence<'_>,
    issuer: &mut CadencePolicyIssuer,
    clock: &ControlledCadenceClock,
    due: Instant,
    cutoff: Instant,
) -> Check<CadenceUpdate> {
    let revision: NonZeroU64 = NonZeroU64::new(2).ok_or(PilotError::InternalState)?;
    let timing: CadenceTiming = CadenceTiming::new(clock, Duration::from_secs(17), due, cutoff)?;
    let b: CadenceUpdate = issuer.issue(clock, Some(NonZeroU64::MIN), revision, timing)?;
    driver.observe(&issuer.observe(&b, CadenceEvidence::Saved)?, clock)?;
    let (acknowledgement, previous): (CadenceStatus, Option<CadenceRoundReceipt>) =
        driver.activate(&b, clock)?.into_parts();
    assert!(previous.is_none());
    assert_eq!(acknowledgement, driver.readback(&b, clock)?);
    assert_eq!(acknowledgement.activity, CadenceActivity::Effective);
    assert_eq!(acknowledgement.installed, Some(revision));
    assert_eq!(acknowledgement.due, Some(due));
    assert_eq!(acknowledgement.cutoff, Some(cutoff));
    assert!(!acknowledgement.claimed);
    Ok(b)
}

/// Extract only a genuinely admitted execution ticket.
/// # Errors
/// Refuse an unexpected admission disposition on the healthy fixture branch.
fn prepared(start: CadenceRoundStart<'_>) -> Check<CadenceRoundWork<'_>> {
    match start {
        CadenceRoundStart::Prepared(work) => Ok(work),
        CadenceRoundStart::Disposition(disposition) => {
            Err(io::Error::other(format!("expected configured work, got {disposition:?}")).into())
        }
    }
}

/// Admit a healthy configured address round at this clock's exact current coordinate.
/// # Errors
/// Preserve configuration refusal or failure to prepare controlled work.
/// # Panics
/// Reject refusal of the known-valid candidate configuration.
fn start_work<'a>(
    driver: &mut ControlledCadence<'a>,
    clock: &ControlledCadenceClock,
    peer: SocketAddr,
) -> Check<CadenceRoundWork<'a>> {
    let config: AddressRoundConfig = checked_config(&[peer])?;
    prepared(driver.start_round(clock, config))
}

/// Challenge both public synchronous triggering and separate work admission against an expected fence.
/// # Errors
/// Preserve policy snapshot, configuration, clock and socket observation failures.
/// # Panics
/// Reject a consumed claim, endpoint publication, preparation fill, or UDP effect.
fn require_fenced(
    fixture: &Fixture,
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    expected: CadenceTrigger,
) -> Check<()> {
    let [_, next]: [SocketAddr; 2] = fixture.peers;
    let [_, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
    let before: CadenceStatus = driver.status(clock)?;
    assert!(!before.claimed);
    #[cfg(feature = "ke-association-prototype")]
    assert_eq!(
        driver.trigger_series_for_test(clock, &fixture.authority, |_, _, _| {
            std::panic::resume_unwind(Box::new("fenced claim reached protected acquisition"))
        }),
        expected
    );
    assert!(matches!(
        driver.start_round(clock, checked_config(&[next])?),
        CadenceRoundStart::Disposition(actual) if actual == expected
    ));
    let calls: Cell<u8> = Cell::new(0);
    assert_eq!(
        driver.trigger_with_entropy(clock, checked_config(&[next])?, count_entropy(&calls)),
        expected
    );
    assert_eq!(calls.get(), 0);
    fixture.assert_untouched(next, next_socket)?;
    assert_eq!(driver.status(clock)?, before);
    Ok(())
}

/// Drive a genuine prepared round and independently observe the query at the peer.
/// # Errors
/// Preserve peer cloning, spawn, I/O and join failures.
/// # Panics
/// Reject a missing or malformed actual fixture query.
fn complete_with_reply(
    work: CadenceRoundWork<'_>,
    socket: &UdpSocket,
) -> Check<CadenceRoundCompletion> {
    let peer: ReplyPeer = ReplyPeer::spawn(socket.try_clone()?, ReplyKind::Ordinary)?;
    let completion: CadenceRoundCompletion = work.run();
    check_query(&require_query(peer.finish()?)?);
    assert_eq!(observe_queries(socket)?.0, 0);
    Ok(completion)
}

/// Hold a real staged reply outside the watch guard while the controlling thread changes state.
/// # Errors
/// Preserve peer/native/thread failure, missing checkpoint and any controlling action refusal.
/// # Panics
/// Reject a missing or malformed original datagram.
fn complete_with_held_reply<T>(
    mut work: CadenceRoundWork<'_>,
    socket: &UdpSocket,
    between: impl FnOnce() -> Check<T>,
) -> Check<(CadenceRoundCompletion, T)> {
    let peer: ReplyPeer = ReplyPeer::spawn(socket.try_clone()?, ReplyKind::Ordinary)?;
    let completed: (CadenceRoundCompletion, T) = thread::scope(
        |scope: &thread::Scope<'_, '_>| -> Check<(CadenceRoundCompletion, T)> {
            let (mark, staged): (mpsc::SyncSender<()>, mpsc::Receiver<()>) = mpsc::sync_channel(1);
            let (release, resume): (mpsc::SyncSender<()>, mpsc::Receiver<()>) =
                mpsc::sync_channel(1);
            let (released, confirmed): (mpsc::SyncSender<()>, mpsc::Receiver<()>) =
                mpsc::sync_channel(1);
            let resume: Mutex<mpsc::Receiver<()>> = Mutex::new(resume);
            work.set_test_final_guard_observer(
                move |event: TestFinalGuardEvent, _control: &ControlHandle| {
                    if matches!(event, TestFinalGuardEvent::ReplyBefore)
                        && mark.try_send(()).is_ok()
                        && resume
                            .lock()
                            .is_ok_and(|receiver| receiver.recv_timeout(CADENCE_GUARD_WAIT).is_ok())
                    {
                        let _delivery: Result<(), mpsc::TrySendError<()>> = released.try_send(());
                    }
                },
            );
            let worker: thread::ScopedJoinHandle<'_, CadenceRoundCompletion> =
                thread::Builder::new().spawn_scoped(scope, move || work.run())?;
            staged.recv_timeout(CADENCE_GUARD_WAIT)?;
            let result: T = between()?;
            release.try_send(())?;
            confirmed.recv_timeout(CADENCE_GUARD_WAIT)?;
            let completion: CadenceRoundCompletion = worker
                .join()
                .map_err(|_| io::Error::other("controlled cadence worker panicked"))?;
            Ok((completion, result))
        },
    )?;
    check_query(&require_query(peer.finish()?)?);
    assert_eq!(observe_queries(socket)?.0, 0);
    Ok(completed)
}

/// Check native cleanup and the original socket's terminal classification.
/// # Errors
/// Preserve observed native round failure or an absent original report/attempt.
/// # Panics
/// Reject a rewritten peer, send extent, terminal status, staged facts, deadline or cleanup.
fn check_completed_attempt(
    outcome: &CadenceRoundOutcome,
    peer: SocketAddr,
    cutoff: Instant,
    end: AddressRoundEnd,
    status: Status,
) -> Check<()> {
    let CadenceRoundOutcome::Report(report) = outcome else {
        return Err(io::Error::other("the configured round returned no report").into());
    };
    classify_native_report(report)?;
    assert_eq!(report.end(), end);
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    let [attempt]: &[AddressAttempt] = report.attempts() else {
        return Err(io::Error::other("the configured round returned no single attempt").into());
    };
    assert_eq!(attempt.peer(), peer);
    assert_eq!(
        attempt.report().send_disposition(),
        SendDisposition::ConfirmedComplete
    );
    assert_eq!(attempt.report().status(), status);
    assert_eq!(attempt.report().facts().is_some(), status == Status::Header);
    assert!(attempt.terminal_at() < cutoff);
    Ok(())
}

/// Check the original send chronology against the same attempt's recorded limits.
/// # Errors
/// Preserve missing timing on a fixture which confirmed its complete send.
/// # Panics
/// Reject a narrowed or substituted timing observation.
fn checked_attempt_send_timing(attempt: &AddressAttempt) -> Check<ConfirmedSendTiming> {
    let timing: ConfirmedSendTiming = attempt
        .report()
        .confirmed_send_timing()
        .ok_or("expected timing from the completed local send")?;
    let [opening, before_call]: [Instant; 2] = timing.before_call();
    let [after_call, closing]: [Instant; 2] = timing.after_call();
    assert!(attempt.registered_at() <= opening && opening <= before_call);
    assert!(before_call <= after_call && after_call <= closing);
    assert!(closing <= attempt.terminal_at());
    // A live peer can receive before the local post-call capture ends.
    let within_cutoff: Option<ConfirmedSendTiming> =
        (closing < attempt.window().cutoff()).then_some(timing);
    assert_eq!(attempt.confirmed_send_before_cutoff(), within_cutoff);
    Ok(timing)
}

/// Read the window and original send and receive observations of one committed header.
/// # Errors
/// Preserve the absence of the driver report, its original attempt or either capture.
/// # Panics
/// Reject a substituted capture or a reading outside the original attempt limits.
fn completed_attempt_history(
    outcome: Option<&CadenceRoundOutcome>,
) -> Check<(
    AddressAttemptWindow,
    ConfirmedSendTiming,
    CorrelatedResponseTiming,
)> {
    let Some(CadenceRoundOutcome::Report(report)) = outcome else {
        return Err(io::Error::other("expected the original driver report").into());
    };
    let [attempt]: &[AddressAttempt] = report.attempts() else {
        return Err(io::Error::other("expected one completed attempt").into());
    };
    let window: AddressAttemptWindow = attempt.window();
    let send: ConfirmedSendTiming = checked_attempt_send_timing(attempt)?;
    let response: CorrelatedResponseTiming = attempt
        .report()
        .first_correlated_response_timing()
        .ok_or("expected timing from the correlated reply")?;
    let committed: SoftwareClock = attempt
        .report()
        .facts()
        .ok_or("expected one committed header")?
        .read_return();
    let [opening, closing]: [Instant; 2] = response.capture();
    assert_eq!(
        [opening, closing],
        [committed.monotonic(), committed.monotonic_after()]
    );
    assert_eq!(response.cutoff(), window.cutoff());
    assert!(send.after_call()[1] <= opening && opening <= closing);
    assert!(closing < response.cutoff() && closing <= attempt.terminal_at());
    Ok((window, send, response))
}

/// Settle the authentic original execution as historical and preserve its original schedule.
/// # Errors
/// Refuse a missing or mismatched historical settlement and preserve native report failures.
/// # Panics
/// Reject a changed revision, deadline or terminal report.
fn check_a_history(
    driver: &mut ControlledCadence<'_>,
    completion: CadenceRoundCompletion,
    peer: SocketAddr,
    cutoff: Instant,
    end: AddressRoundEnd,
    status: Status,
) -> Check<CadenceRoundReceipt> {
    let Ok(Some(history)): Result<Option<CadenceRoundReceipt>, CadenceRoundCompletion> =
        driver.settle_round(completion)
    else {
        return Err(io::Error::other("original A completion did not become history").into());
    };
    assert_eq!(history.revision(), NonZeroU64::MIN);
    assert_eq!(history.cutoff(), cutoff);
    check_completed_attempt(history.outcome(), peer, cutoff, end, status)?;
    Ok(history)
}

/// Require one current result through the original private settlement boundary.
/// # Panics
/// Reject a returned completion or a result classified as historical.
fn settle_current(driver: &mut ControlledCadence<'_>, completion: CadenceRoundCompletion) {
    assert!(matches!(driver.settle_round(completion), Ok(None)));
}

/// Run a claim through the public trigger and observe its real loopback query.
/// # Errors
/// Preserve configuration, peer setup and peer completion failures.
/// # Panics
/// Reject an unclaimed round or a missing or malformed query.
fn trigger_with_reply(
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    peer: SocketAddr,
    socket: &UdpSocket,
) -> Check<()> {
    let config: AddressRoundConfig = checked_config(&[peer])?;
    let reply: ReplyPeer = ReplyPeer::spawn(socket.try_clone()?, ReplyKind::Ordinary)?;
    assert_eq!(driver.trigger(clock, config), CadenceTrigger::Claimed);
    check_query(&require_query(reply.finish()?)?);
    Ok(())
}

/// Transfer A's unread real reply through activation, then take B's completed claim once.
/// # Errors
/// Preserve policy, clock, loopback and receipt retrieval failures.
/// # Panics
/// Reject a missing original report, a changed B schedule, or a reopened spent claim.
#[test]
fn activation_transfers_unread_reply_and_current_receipt_is_taken_once() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let [first_socket, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
    let (early, a_due, a_cutoff): (Instant, Instant, Instant) = window()?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let a_frame: CadenceFrameIdentity = clock.frame_identity();
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let a_claim_reading: Instant = tick_after(a_due)?;
    let a_claim: CadenceClaimIdentity = {
        let a: CadenceUpdate = install_a(
            &mut issuer,
            &clock,
            &mut driver,
            CadenceTiming::new(&clock, Duration::from_secs(11), a_due, a_cutoff)?,
        )?;
        let claim: CadenceClaimIdentity = a.claim_identity().clone();
        clock.advance_to(a_claim_reading)?;
        trigger_with_reply(&mut driver, &clock, first, first_socket)?;
        assert!(driver.readback(&a, &clock)?.claimed);
        claim
    };
    let (original_window, original_send, original_response): (
        AddressAttemptWindow,
        ConfirmedSendTiming,
        CorrelatedResponseTiming,
    ) = completed_attempt_history(driver.round_outcome())?;
    check_original_response_cutoff(original_window, original_response, a_cutoff)?;

    let b_revision: NonZeroU64 = NonZeroU64::new(2).ok_or(PilotError::InternalState)?;
    let before_b_due: Instant = tick_after(a_claim_reading)?;
    clock.advance_to(before_b_due)?;
    let b_due: Instant = tick_after(before_b_due)?;
    let b_cutoff: Instant = a_cutoff
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let b_interval: Duration = Duration::from_secs(17);
    let b: CadenceUpdate = issuer.issue(
        &clock,
        Some(NonZeroU64::MIN),
        b_revision,
        CadenceTiming::new(&clock, b_interval, b_due, b_cutoff)?,
    )?;
    driver.observe(&issuer.observe(&b, CadenceEvidence::Saved)?, &clock)?;
    let activation: CadenceActivation = driver.activate(&b, &clock)?;
    let b_unspent: CadenceStatus = CadenceStatus {
        saved: Some(b_revision),
        installed: Some(b_revision),
        frame: NonZeroU64::MIN,
        activity: CadenceActivity::Effective,
        deferral: None,
        interval: Some(b_interval),
        due: Some(b_due),
        cutoff: Some(b_cutoff),
        claimed: false,
    };
    assert_eq!(activation.status(), b_unspent);
    let (status, previous): (CadenceStatus, Option<CadenceRoundReceipt>) = activation.into_parts();
    assert_eq!(status, b_unspent);
    let previous: CadenceRoundReceipt = previous.ok_or(PilotError::InternalState)?;
    assert_eq!(previous.revision(), NonZeroU64::MIN);
    assert_eq!(previous.cutoff(), a_cutoff);
    assert_eq!(
        completed_attempt_history(Some(previous.outcome()))?,
        (original_window, original_send, original_response)
    );
    check_completed_attempt(
        previous.outcome(),
        first,
        a_cutoff,
        AddressRoundEnd::Reply,
        Status::Header,
    )?;
    check_detached_receipt(
        previous,
        a_claim,
        a_frame.clone(),
        b.claim_identity(),
        a_due,
        a_claim_reading,
    )?;
    assert_eq!(driver.readback(&b, &clock)?, b_unspent);
    assert!(driver.round_outcome().is_none());
    assert!(driver.take_round_receipt().is_none());
    assert_eq!(
        driver.trigger(&clock, checked_config(&[next])?),
        CadenceTrigger::Early
    );
    fixture.assert_untouched(next, next_socket)?;

    check_current_receipt(
        &mut driver,
        &mut clock,
        &b,
        b_unspent,
        next,
        next_socket,
        &a_frame,
    )?;
    assert_eq!(observe_queries(first_socket)?.0, 0);
    Ok(())
}

/// Compare the response with the fixture's independently configured request allowance.
/// # Errors
/// Propagate an unrepresentable expected cutoff.
/// # Panics
/// Reject a response assigned the round cutoff or any other request cutoff.
fn check_original_response_cutoff(
    original_window: AddressAttemptWindow,
    original_response: CorrelatedResponseTiming,
    round_cutoff: Instant,
) -> Check<()> {
    let request_cutoff: Instant = original_window
        .claimed_at()
        .checked_add(Duration::from_millis(200))
        .ok_or(PilotError::DeadlineOverflow)?;
    assert!(request_cutoff < round_cutoff);
    assert_eq!(original_response.cutoff(), request_cutoff);
    Ok(())
}

/// Compare the transferred original receipt on a thread with no cadence or clock owner.
/// # Errors
/// Preserve thread startup or a failed detached receipt assertion.
/// # Panics
/// The receiving worker asserts the detached receipt's original identity and timing.
fn check_detached_receipt(
    previous: CadenceRoundReceipt,
    a_claim: CadenceClaimIdentity,
    a_frame: CadenceFrameIdentity,
    b_claim: &CadenceClaimIdentity,
    a_due: Instant,
    a_claim_reading: Instant,
) -> Check<()> {
    thread::scope(|scope: &thread::Scope<'_, '_>| -> Check<()> {
        let worker: thread::ScopedJoinHandle<'_, ()> =
            thread::Builder::new().spawn_scoped(scope, move || {
                assert!(previous.matches_claim(&a_claim));
                assert!(previous.matches_frame(&a_frame));
                assert!(!previous.matches_claim(b_claim));
                assert_eq!(previous.due(), a_due);
                assert_eq!(previous.claim_reading(), a_claim_reading);
            })?;
        worker
            .join()
            .map_err(|_| io::Error::other("detached cadence receipt comparison panicked"))?;
        Ok(())
    })
}

/// Check that the sole current transfer leaves the same schedule installed and spent.
/// # Errors
/// Preserve policy readback, loopback and receipt retrieval failures.
/// # Panics
/// Reject a changed receipt, a duplicate receipt or a reopened claim.
fn check_current_receipt(
    driver: &mut ControlledCadence<'_>,
    clock: &mut ControlledCadenceClock,
    update: &CadenceUpdate,
    unspent: CadenceStatus,
    peer: SocketAddr,
    socket: &UdpSocket,
    expected_frame: &CadenceFrameIdentity,
) -> Check<()> {
    let due: Instant = unspent.due.ok_or(PilotError::InternalState)?;
    let claim_reading: Instant = tick_after(due)?;
    clock.advance_to(claim_reading)?;
    trigger_with_reply(driver, clock, peer, socket)?;
    clock.advance_to(tick_after(claim_reading)?)?;
    assert!(matches!(
        driver.round_outcome(),
        Some(CadenceRoundOutcome::Report(_))
    ));
    let spent: CadenceStatus = CadenceStatus {
        claimed: true,
        ..unspent
    };
    assert_eq!(driver.readback(update, clock)?, spent);
    let current: CadenceRoundReceipt = driver
        .take_round_receipt()
        .ok_or(PilotError::InternalState)?;
    assert_eq!(Some(current.revision()), unspent.installed);
    assert_eq!(current.due(), due);
    assert_eq!(current.claim_reading(), claim_reading);
    assert_eq!(Some(current.cutoff()), unspent.cutoff);
    assert!(current.matches_claim(update.claim_identity()));
    assert!(current.matches_frame(expected_frame));
    check_completed_attempt(
        current.outcome(),
        peer,
        current.cutoff(),
        AddressRoundEnd::Reply,
        Status::Header,
    )?;
    assert!(driver.round_outcome().is_none());
    assert!(driver.take_round_receipt().is_none());
    assert_eq!(
        driver.trigger(clock, checked_config(&[peer])?),
        CadenceTrigger::AlreadyClaimed
    );
    assert_eq!(driver.readback(update, clock)?, spent);
    assert_eq!(observe_queries(socket)?.0, 0);
    Ok(())
}

/// B becomes effective while A still owns a staged reply and may run only after A retires.
/// # Errors
/// Preserve source, policy, clock, loopback and settlement failures.
/// # Panics
/// Reject an old reply commit, premature or duplicate B work, or a changed B schedule.
#[test]
fn in_flight_activation_fences_due_b_until_a_retires() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let [first_socket, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let a_claim_reading: Instant = tick_after(due)?;
    clock.advance_to(a_claim_reading)?;
    let a_work: CadenceRoundWork<'_> = start_work(&mut driver, &clock, first)?;
    let hold: CadenceHold = driver.defer(&issuer, &a, &clock, CadenceDeferral::Pause)?;
    let b_due: Instant = tick_after(a_claim_reading)?;
    let b_cutoff: Instant = cutoff
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let (a_return, b): (CadenceRoundCompletion, CadenceUpdate) =
        complete_with_held_reply(a_work, first_socket, || {
            let b: CadenceUpdate = activate_b(&mut driver, &mut issuer, &clock, b_due, b_cutoff)?;
            clock.advance_to(b_due)?;
            require_fenced(&fixture, &mut driver, &clock, RoundInFlight)?;
            assert!(driver.round_outcome().is_none());
            Ok(b)
        })?;
    let before_settle: CadenceStatus = driver.readback(&b, &clock)?;
    let history: CadenceRoundReceipt = check_a_history(
        &mut driver,
        a_return,
        first,
        cutoff,
        AddressRoundEnd::Stale,
        Status::Stale,
    )?;
    assert!(history.matches_claim(a.claim_identity()));
    assert!(!history.matches_claim(b.claim_identity()));
    assert_eq!(history.due(), due);
    assert_eq!(history.claim_reading(), a_claim_reading);
    assert_eq!(driver.readback(&b, &clock)?, before_settle);
    assert!(driver.round_outcome().is_none());
    assert_eq!(before_settle.deferral, Some(CadenceDeferral::Pause));
    assert_eq!(
        driver.resume(&issuer, &a, &clock, &hold),
        Err(CadenceRefusal::Observation)
    );
    require_fenced(&fixture, &mut driver, &clock, CadenceTrigger::Deferred)?;
    driver.resume(&issuer, &b, &clock, &hold)?;
    let b_work: CadenceRoundWork<'_> = start_work(&mut driver, &clock, next)?;
    let b_return: CadenceRoundCompletion = complete_with_reply(b_work, next_socket)?;
    settle_current(&mut driver, b_return);
    check_completed_attempt(
        driver.round_outcome().ok_or(PilotError::InternalState)?,
        next,
        b_cutoff,
        AddressRoundEnd::Reply,
        Status::Header,
    )?;
    assert_eq!(
        driver.trigger(&clock, checked_config(&[next])?),
        CadenceTrigger::AlreadyClaimed
    );
    assert_eq!(observe_queries(next_socket)?.0, 0);
    Ok(())
}

/// A reply committed before B remains an original A result when returned after B activates.
/// # Errors
/// Preserve setup, loopback, activation and historical settlement failures.
/// # Panics
/// Reject early B work, a rewritten historical result, or publication into B.
#[test]
fn in_flight_committed_a_stays_historical_after_b_activates() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, _]: [SocketAddr; 2] = fixture.peers;
    let [first_socket, _]: &[UdpSocket; 2] = &fixture.sockets;
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    clock.advance_to(due)?;
    let work: CadenceRoundWork<'_> = start_work(&mut driver, &clock, first)?;
    let a_return: CadenceRoundCompletion = complete_with_reply(work, first_socket)?;
    let b: CadenceUpdate = activate_b(&mut driver, &mut issuer, &clock, due, cutoff)?;
    require_fenced(&fixture, &mut driver, &clock, RoundInFlight)?;
    let before_settle: CadenceStatus = driver.readback(&b, &clock)?;
    let history: CadenceRoundReceipt = check_a_history(
        &mut driver,
        a_return,
        first,
        cutoff,
        AddressRoundEnd::Reply,
        Status::Header,
    )?;
    assert!(history.matches_claim(a.claim_identity()));
    assert!(!history.matches_claim(b.claim_identity()));
    assert_eq!(driver.readback(&b, &clock)?, before_settle);
    assert!(driver.round_outcome().is_none());
    Ok(())
}

/// Contrast latched frame withdrawal with a proven no-commit while A holds a real reply.
/// # Errors
/// Preserve setup, actual driver, peer and policy failures in either case.
/// # Panics
/// Reject a changed current A after no-commit or an admitted reply after withdrawal.
#[test]
fn in_flight_frame_withdrawal_and_no_commit_have_distinct_effects() -> Check<()> {
    for withdraw in [false, true] {
        held_a_frame_or_no_commit(withdraw)?;
    }
    Ok(())
}

/// Read the unchanged current result after no-commit and history after frame withdrawal.
/// # Errors
/// Preserve actual clock, policy, peer and settlement failures.
/// # Panics
/// Reject a fabricated result, stale frame readback or an unexpected second effect.
fn held_a_frame_or_no_commit(withdraw: bool) -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let [first_socket, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let original_frame: CadenceFrameIdentity = clock.frame_identity();
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let a_claim_reading: Instant = tick_after(due)?;
    clock.advance_to(a_claim_reading)?;
    let work: CadenceRoundWork<'_> = start_work(&mut driver, &clock, first)?;
    let previous: CadenceStatus = driver.readback(&a, &clock)?;
    let (a_return, ()): (CadenceRoundCompletion, ()) =
        complete_with_held_reply(work, first_socket, || {
            clock.advance_to(tick_after(a_claim_reading)?)?;
            if withdraw {
                clock.withdraw();
                assert_eq!(
                    driver.status(&clock)?.activity,
                    CadenceActivity::FrameUnavailable
                );
                assert!(matches!(
                    driver.start_round(&clock, checked_config(&[next])?),
                    CadenceRoundStart::Disposition(CadenceTrigger::FrameUnavailable)
                ));
            } else {
                let revision: NonZeroU64 = NonZeroU64::new(2).ok_or(PilotError::InternalState)?;
                let b: CadenceUpdate = issuer.issue(
                    &clock,
                    Some(NonZeroU64::MIN),
                    revision,
                    CadenceTiming::new(&clock, Duration::from_secs(17), due, cutoff)?,
                )?;
                driver.observe(&issuer.observe(&b, CadenceEvidence::NotCommitted)?, &clock)?;
                assert_eq!(driver.readback(&a, &clock)?, previous);
            }
            Ok(())
        })?;
    if withdraw {
        assert!(driver.round_outcome().is_none());
        let history: CadenceRoundReceipt = check_a_history(
            &mut driver,
            a_return,
            first,
            cutoff,
            AddressRoundEnd::Stopped,
            Status::Stopped,
        )?;
        assert!(history.matches_claim(a.claim_identity()));
        assert!(history.matches_frame(&original_frame));
        assert!(history.matches_frame(&clock.frame_identity()));
        assert_eq!(history.due(), due);
        assert_eq!(history.claim_reading(), a_claim_reading);
        assert_eq!(driver.readback(&a, &clock), Err(CadenceRefusal::ClockFrame));
        assert!(driver.round_outcome().is_none());
    } else {
        settle_current(&mut driver, a_return);
        check_completed_attempt(
            driver.round_outcome().ok_or(PilotError::InternalState)?,
            first,
            cutoff,
            AddressRoundEnd::Reply,
            Status::Header,
        )?;
        assert_eq!(driver.readback(&a, &clock)?, previous);
    }
    fixture.assert_untouched(next, next_socket)?;
    Ok(())
}

/// B's already prepared work retires at its original cutoff before driver entry.
/// # Errors
/// Preserve time, source, policy and socket observation failures.
/// # Panics
/// Reject late fixture admission, a native effect or a changed original cutoff/report.
#[test]
fn in_flight_b_work_uses_original_cutoff_when_execution_starts_late() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let [first_socket, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
    let (early, due, cutoff): (Instant, Instant, Instant) = window()?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let _a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let b_due: Instant = Instant::now();
    let b_cutoff: Instant = b_due
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    clock.advance_to(b_due)?;
    let b: CadenceUpdate = activate_b(&mut driver, &mut issuer, &clock, b_due, b_cutoff)?;
    let work: CadenceRoundWork<'_> = start_work(&mut driver, &clock, next)?;
    assert!(fixture.source.policy_snapshot(next).is_ok());
    let until_cutoff: Duration = b_cutoff.saturating_duration_since(Instant::now());
    assert!(
        !until_cutoff.is_zero(),
        "fixture missed the admitted B cutoff"
    );
    thread::sleep(until_cutoff);
    assert!(Instant::now() >= b_cutoff);
    let completion: CadenceRoundCompletion = work.run();
    settle_current(&mut driver, completion);
    let Some(CadenceRoundOutcome::Report(report)) = driver.round_outcome() else {
        return Err(io::Error::other("already prepared B returned no execution report").into());
    };
    classify_native_report(report)?;
    assert!(!report.driver_entered());
    assert_eq!(report.end(), AddressRoundEnd::Deadline);
    assert!(report.attempts().is_empty());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    let status: CadenceStatus = driver.readback(&b, &clock)?;
    assert!(status.claimed);
    assert_eq!(status.cutoff, Some(b_cutoff));
    assert_eq!(
        driver.trigger(&clock, checked_config(&[next])?),
        CadenceTrigger::AlreadyClaimed
    );
    fixture.assert_untouched(first, first_socket)?;
    assert_eq!(observe_queries(next_socket)?.0, 0);
    Ok(())
}

/// A running cadence round expires at its installed cutoff while the original peer stays silent.
/// # Errors
/// Preserve policy, timing, real socket and retirement failures.
/// # Panics
/// Reject early retirement, an extended deadline, a second attempt or changed custody.
#[test]
fn running_round_retires_at_installed_cutoff_with_silent_peer() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, _]: [SocketAddr; 2] = fixture.peers;
    let [first_socket, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
    let due: Instant = Instant::now();
    let cutoff: Instant = due
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    // Allow scheduler wakeup latency while distinguishing a later deadline.
    let latest_terminal: Instant = cutoff
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let config: AddressRoundConfig = AddressRoundConfig::new(
        &fixture.peers,
        Duration::from_secs(3),
        Duration::from_secs(6),
    )?;
    let work: CadenceRoundWork<'_> = prepared(driver.start_round(&clock, config))?;
    let peer: ReplyPeer = ReplyPeer::spawn(first_socket.try_clone()?, ReplyKind::Silent)?;
    let completion: CadenceRoundCompletion = work.run();
    let observed: SeenQuery = require_query(peer.finish()?)?;
    check_query(&observed);
    assert!(
        observed.received < cutoff,
        "the silent peer must see a live request"
    );
    settle_current(&mut driver, completion);
    let Some(CadenceRoundOutcome::Report(report)) = driver.round_outcome() else {
        return Err(io::Error::other("running cadence returned no driver report").into());
    };
    classify_native_report(report)?;
    assert!(report.driver_entered());
    assert_eq!(report.round_end(), AddressRoundEnd::Deadline);
    let [attempt]: &[AddressAttempt] = report.attempts() else {
        return Err(io::Error::other("expected one original silent-peer attempt").into());
    };
    assert_eq!(attempt.peer(), first);
    assert_eq!(
        attempt.report().send_disposition(),
        SendDisposition::ConfirmedComplete
    );
    assert_eq!(attempt.report().status(), Status::Timeout);
    assert!(attempt.report().facts().is_none());
    assert_eq!(attempt.report().received(), 0);
    assert_eq!(attempt.report().first_correlated_response_timing(), None);
    let _send_timing: ConfirmedSendTiming = checked_attempt_send_timing(attempt)?;
    let window: AddressAttemptWindow = attempt.window();
    assert_eq!(window.cutoff(), cutoff);
    assert!(window.shortened_by_round());
    assert!(window.claimed_at() <= attempt.registered_at());
    assert!(attempt.registered_at() <= observed.received);
    assert!(
        cutoff <= attempt.terminal_at() && attempt.terminal_at() < latest_terminal,
        "silent attempt must terminate at the installed cutoff before the longer request and round limits",
    );
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(observe_queries(first_socket)?.0, 0);
    assert_eq!(observe_queries(next_socket)?.0, 0);
    let status: CadenceStatus = driver.readback(&a, &clock)?;
    assert!(status.claimed);
    assert_eq!(status.cutoff, Some(cutoff));
    Ok(())
}

/// An unrelated return cannot release a frame slot even under identical frame and revision labels.
/// # Errors
/// Preserve setup, actual loopback, guarded completion and socket observations.
/// # Panics
/// Reject substituted completion custody, release before actual settlement or missing peer effects.
#[test]
fn in_flight_shared_frame_requires_exact_return_before_other_issuer_can_claim() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let foreign: Fixture = Fixture::new()?;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let [first_socket, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
    let [foreign_first, _]: [SocketAddr; 2] = foreign.peers;
    let [foreign_socket, _]: &[UdpSocket; 2] = &foreign.sockets;
    let (_, due, cutoff): (Instant, Instant, Instant) = window()?;
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
    let foreign_clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut other_issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut foreign_issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let mut other_driver: ControlledCadence<'_> = fixture.driver(&mut other_issuer, &clock)?;
    let mut foreign_driver: ControlledCadence<'_> =
        foreign.driver(&mut foreign_issuer, &foreign_clock)?;
    let a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let other: CadenceUpdate = install_a(
        &mut other_issuer,
        &clock,
        &mut other_driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let foreign_update: CadenceUpdate = install_a(
        &mut foreign_issuer,
        &foreign_clock,
        &mut foreign_driver,
        CadenceTiming::new(&foreign_clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let original: CadenceStatus = driver.readback(&a, &clock)?;
    assert_eq!(original, other_driver.readback(&other, &clock)?);
    assert_eq!(
        original,
        foreign_driver.readback(&foreign_update, &foreign_clock)?
    );
    let a_work: CadenceRoundWork<'_> = start_work(&mut driver, &clock, first)?;
    let foreign_work: CadenceRoundWork<'_> =
        start_work(&mut foreign_driver, &foreign_clock, foreign_first)?;
    let foreign_return: CadenceRoundCompletion = complete_with_reply(foreign_work, foreign_socket)?;
    let Err(exact_foreign): Result<Option<CadenceRoundReceipt>, CadenceRoundCompletion> =
        driver.settle_round(foreign_return)
    else {
        return Err(io::Error::other("a foreign completion settled the original round").into());
    };
    settle_current(&mut foreign_driver, exact_foreign);
    let foreign_receipt: CadenceRoundReceipt = foreign_driver
        .take_round_receipt()
        .ok_or(PilotError::InternalState)?;
    assert!(foreign_receipt.matches_claim(foreign_update.claim_identity()));
    assert!(!foreign_receipt.matches_claim(a.claim_identity()));
    check_completed_attempt(
        foreign_receipt.outcome(),
        foreign_first,
        cutoff,
        AddressRoundEnd::Reply,
        Status::Header,
    )?;
    assert!(driver.readback(&a, &clock)?.claimed);
    assert!(driver.round_outcome().is_none());
    require_fenced(&fixture, &mut other_driver, &clock, RoundInFlight)?;
    let a_return: CadenceRoundCompletion = complete_with_reply(a_work, first_socket)?;
    let Err(exact_a): Result<Option<CadenceRoundReceipt>, CadenceRoundCompletion> =
        other_driver.settle_round(a_return)
    else {
        return Err(io::Error::other("another owner on A's frame accepted A's return").into());
    };
    require_fenced(&fixture, &mut other_driver, &clock, RoundInFlight)?;
    settle_current(&mut driver, exact_a);
    let a_receipt: CadenceRoundReceipt = driver
        .take_round_receipt()
        .ok_or(PilotError::InternalState)?;
    assert!(a_receipt.matches_claim(a.claim_identity()));
    assert!(!a_receipt.matches_claim(other.claim_identity()));
    let other_work: CadenceRoundWork<'_> = start_work(&mut other_driver, &clock, first)?;
    let other_return: CadenceRoundCompletion = complete_with_reply(other_work, first_socket)?;
    settle_current(&mut other_driver, other_return);
    assert!(other_driver.readback(&other, &clock)?.claimed);
    let other_receipt: CadenceRoundReceipt = other_driver
        .take_round_receipt()
        .ok_or(PilotError::InternalState)?;
    assert!(other_receipt.matches_claim(other.claim_identity()));
    assert!(!other_receipt.matches_claim(a.claim_identity()));
    assert_receipt_frames(
        &clock,
        &foreign_clock,
        [&a_receipt, &other_receipt, &foreign_receipt],
    );
    check_completed_attempt(
        other_receipt.outcome(),
        first,
        cutoff,
        AddressRoundEnd::Reply,
        Status::Header,
    )?;
    fixture.assert_untouched(next, next_socket)
}

/// Compare actual receipts with their independently issued original clock identities.
/// # Panics
/// Reject replacement of the shared frame or conflation with an equal-looking foreign frame.
fn assert_receipt_frames(
    original: &ControlledCadenceClock,
    foreign: &ControlledCadenceClock,
    [first, same_frame, foreign_receipt]: [&CadenceRoundReceipt; 3],
) {
    for receipt in [same_frame, foreign_receipt] {
        assert_eq!(first.revision(), receipt.revision());
        assert_eq!(first.due(), receipt.due());
        assert_eq!(first.claim_reading(), receipt.claim_reading());
        assert_eq!(first.cutoff(), receipt.cutoff());
    }
    let expected: CadenceFrameIdentity = original.frame_identity();
    let other: CadenceFrameIdentity = foreign.frame_identity();
    for receipt in [first, same_frame] {
        assert!(receipt.matches_frame(&expected));
        assert!(!receipt.matches_frame(&other));
    }
    assert!(foreign_receipt.matches_frame(&other));
    assert!(!foreign_receipt.matches_frame(&expected));
}

/// An unstarted dropped ticket and an executed but untransferred return both retain the slot.
/// # Errors
/// Preserve controlled setup and any actual peer failure.
/// # Panics
/// Reject unsolicited traffic or fresh capacity when no original settlement arrived.
#[test]
fn in_flight_dropped_work_or_return_leaves_capacity_fenced() -> Check<()> {
    for ran in [false, true] {
        let fixture: Fixture = Fixture::new()?;
        let [first, next]: [SocketAddr; 2] = fixture.peers;
        let [first_socket, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
        let (_, due, cutoff): (Instant, Instant, Instant) = window()?;
        let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
        let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
        let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
        let _a: CadenceUpdate = install_a(
            &mut issuer,
            &clock,
            &mut driver,
            CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
        )?;
        let work: CadenceRoundWork<'_> = start_work(&mut driver, &clock, first)?;
        if ran {
            let abandoned: CadenceRoundCompletion = complete_with_reply(work, first_socket)?;
            drop(abandoned);
        } else {
            drop(work);
            assert_eq!(observe_queries(first_socket)?.0, 0);
        }
        let b: CadenceUpdate = activate_b(&mut driver, &mut issuer, &clock, due, cutoff)?;
        let installed: CadenceStatus = driver.readback(&b, &clock)?;
        require_fenced(&fixture, &mut driver, &clock, RoundInFlight)?;
        assert_eq!(driver.readback(&b, &clock)?, installed);
        assert!(driver.round_outcome().is_none());
        fixture.assert_untouched(next, next_socket)?;
    }
    Ok(())
}

/// A prepared but unstarted driver must observe B's invalidation before entering send.
/// # Errors
/// Preserve controlled setup, native report and historical settlement failures.
/// # Panics
/// Reject an attempt, datagram, cleanup failure, or effective revision change on late start.
#[test]
fn in_flight_unstarted_a_retires_without_sending_after_b_activation() -> Check<()> {
    let fixture: Fixture = Fixture::new()?;
    let [first, next]: [SocketAddr; 2] = fixture.peers;
    let [first_socket, next_socket]: &[UdpSocket; 2] = &fixture.sockets;
    let (_, due, cutoff): (Instant, Instant, Instant) = window()?;
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'_> = fixture.driver(&mut issuer, &clock)?;
    let _a: CadenceUpdate = install_a(
        &mut issuer,
        &clock,
        &mut driver,
        CadenceTiming::new(&clock, Duration::from_secs(11), due, cutoff)?,
    )?;
    let a_work: CadenceRoundWork<'_> = start_work(&mut driver, &clock, first)?;
    let b: CadenceUpdate = activate_b(&mut driver, &mut issuer, &clock, due, cutoff)?;
    let installed: CadenceStatus = driver.readback(&b, &clock)?;
    require_fenced(&fixture, &mut driver, &clock, RoundInFlight)?;
    let Ok(Some(history)): Result<Option<CadenceRoundReceipt>, CadenceRoundCompletion> =
        driver.settle_round(a_work.run())
    else {
        return Err(io::Error::other("unstarted A did not settle as history").into());
    };
    assert_eq!(history.revision(), NonZeroU64::MIN);
    assert_eq!(history.cutoff(), cutoff);
    let CadenceRoundOutcome::Report(report) = history.into_outcome() else {
        return Err(io::Error::other("unstarted A returned no execution report").into());
    };
    classify_native_report(&report)?;
    assert!(!report.driver_entered());
    assert_eq!(report.end(), AddressRoundEnd::Stale);
    assert_round_source(&report, &fixture.configuration);
    assert!(report.attempts().is_empty());
    assert!(report.cleanup_errors().iter().all(Option::is_none));
    assert_eq!(observe_queries(first_socket)?.0, 0);
    assert_eq!(driver.readback(&b, &clock)?, installed);
    assert!(driver.round_outcome().is_none());
    fixture.assert_untouched(next, next_socket)?;
    Ok(())
}
