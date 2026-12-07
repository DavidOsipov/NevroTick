// SPDX-License-Identifier: GPL-2.0-only
//! Exercise the controlled cadence owner from independent evidence through actual address admission.

use super::{
    Check, ReplyKind, ReplyPeer, SeenQuery, bind_peer, check_query, checked_config,
    classify_native_report, fixed_entropy, observe_queries, require_query, runtime,
};
use crate::{
    AddressAttempt, AddressRoundEnd, ControlSchedule, PilotError, SourceAddressSet,
    SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority, SourcePolicyError,
    SourcePolicyLimits,
    cadence::{
        CadenceActivity, CadenceEvidence, CadenceObservation, CadencePolicyIssuer, CadenceRefusal,
        CadenceRoundOutcome, CadenceStatus, CadenceTiming, CadenceTrigger, CadenceUpdate,
        ControlledCadence, ControlledCadenceClock,
    },
};
use std::{
    cell::Cell,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    num::NonZeroU64,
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

/// Use independent one-tick separation and an ample original inner deadline.
/// # Errors
/// Return overflow if either fixture deadline is unrepresentable.
fn window() -> Check<(Instant, Instant, Instant)> {
    let early: Instant = Instant::now();
    let due: Instant = early
        .checked_add(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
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
    let status: CadenceStatus = driver.activate(&a, clock)?;
    assert_eq!(status.activity, CadenceActivity::Effective);
    assert_eq!(status.installed, Some(NonZeroU64::MIN));
    assert!(!status.claimed);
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
    assert_eq!(driver.activate(&b, clock), Err(CadenceRefusal::Observation));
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
    let _lost_ack: CadenceStatus = driver.activate(b, clock)?;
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
    assert_eq!(driver.activate(b, clock), Err(CadenceRefusal::Observation));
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
    clock.withdraw();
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
    assert_eq!(
        driver.activate(&b, &clock)?.activity,
        CadenceActivity::Effective
    );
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

/// A same-frame cutoff reading latches expiry before the real-time work clock reaches it.
/// # Errors
/// Preserve fixture setup, clock, policy or socket observation failures.
/// # Panics
/// Reject a late fixture, a lost cutoff refusal or any effects past the cutoff.
#[test]
fn same_frame_cutoff_consumes_without_binding() -> Check<()> {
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
    clock.advance_to(cutoff)?;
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
    fixture.assert_untouched(fixture.peers[0], &fixture.sockets[0])?;
    fixture.assert_untouched(fixture.peers[1], &fixture.sockets[1])?;
    Ok(())
}
