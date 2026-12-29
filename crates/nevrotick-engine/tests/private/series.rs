// SPDX-License-Identifier: GPL-2.0-only
//! Private raw-field, actual request-identity and atomic receiving-state controls.

use super::*;
use crate::stage_reply;

#[path = "series_process.rs"]
mod series_process;
use std::{
    error::Error,
    net::{Ipv4Addr, Ipv6Addr, SocketAddrV6},
};

/// Assert an independently valid pure product result without formatting its cause.
/// # Errors
/// Keep the original typed result for the existing propagation path.
/// # Panics
/// Reject an unexpected refusal using only the code-owned static fact.
fn product_ok<T, E>(result: Result<T, E>, fact: &'static str) -> Result<T, E> {
    assert!(result.is_ok(), "{fact}");
    result
}

/// Explicit laboratory endpoint; fixture sockets never send to it in these tests.
fn peer() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, 41001))
}

/// Own a bounded I/O-enabled runtime for genuine socket registration fixtures.
/// # Errors
/// Preserve actual runtime construction and nested socket-registration failures.
/// # Panics
/// Reject a broken one-way retirement prerequisite before entering an owner loop.
fn runtime() -> Result<tokio::runtime::Runtime, std::io::Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    crate::processing_guard_tests::require_retirement_contract(&runtime)
        .map_err(std::io::Error::other)?;
    Ok(runtime)
}

/// Retain a real origin without asserting a production mapping or clock generation.
fn context() -> Arc<RunClockContext> {
    Arc::new(RunClockContext {
        origin: Instant::now(),
    })
}

/// Copy an actual request descriptor for a replay/substitution fault control.
fn copy_owner(owner: &RequestOwner) -> RequestOwner {
    RequestOwner {
        source_context: owner.source_context.clone(),
        index: owner.index,
        identity: Arc::clone(&owner.identity),
        context: Arc::clone(&owner.context),
        registered_at: owner.registered_at,
        peer: owner.peer,
        local: owner.local,
        profile: owner.profile,
    }
}

/// Register one genuine fresh sending socket without a network operation.
/// # Errors
/// Preserve actual socket preparation/registration failures.
/// # Panics
/// Require admission of the independently fixed loopback endpoint.
fn sending_slot(shared: Arc<RunClockContext>) -> Result<LiveSlot, PilotError> {
    let mut packet = [0; PACKET_BYTES];
    packet[0] = 0x23;
    packet[40..48].copy_from_slice(&[1; 8]);
    let prepared = prepare_slot(peer(), packet);
    assert!(
        !matches!(&prepared, Err(PilotError::InvalidPeer)),
        "fixed loopback preparation rejected its bound local endpoint"
    );
    let prepared = prepared?;
    LiveSlot::from_prepared(prepared, shared)
}

/// Register and retire one genuine socket without a network send.
/// # Errors
/// Preserve actual socket preparation/registration failures.
/// # Panics
/// Require admission of the independently fixed loopback endpoint.
fn terminal_slot(shared: Arc<RunClockContext>) -> Result<LiveSlot, PilotError> {
    let mut slot = sending_slot(shared)?;
    slot.finish(TerminalOutcome::Timeout);
    Ok(slot)
}

/// Move an actual registered terminal owner through the shared report consumer.
/// # Errors
/// Preserve socket, registration and report-domain failures.
/// # Panics
/// Require a terminal owner at a legal position to publish its report.
fn completion(index: u8, shared: Arc<RunClockContext>) -> Result<Completion, PilotError> {
    let slot = terminal_slot(shared)?;
    let owner = RequestOwner::from_slot(index, &slot);
    let report = slot.into_report(index);
    if index <= 2 {
        assert!(report.is_ok(), "legal terminal position lost its report");
    }
    Ok(Completion {
        owner,
        report: report?,
    })
}

/// Forge a duplicate transfer retaining genuine original identity for guard tests.
/// This synthetic timeout record is not independent native acquisition evidence.
fn duplicate_timeout(original: &Completion) -> Completion {
    Completion {
        owner: copy_owner(&original.owner),
        report: SlotReport {
            slot: original.report.slot,
            local: original.report.local,
            outcome: TerminalOutcome::Timeout,
            terminal_at: original.report.terminal_at,
            send_disposition: original.report.send_disposition,
            confirmed_send_timing: original.report.confirmed_send_timing,
            first_correlated_response_timing: original.report.first_correlated_response_timing,
            received: original.report.received,
            rejected: original.report.rejected,
            last_rejection: original.report.last_rejection,
        },
    }
}

/// Copy a genuine header only to substitute one private receiving-boundary field.
/// The copied record supplies no new native acquisition or sample authority.
/// # Errors
/// Preserve absence of the required original header payload.
fn duplicate_header(original: &Completion) -> Result<Completion, PilotError> {
    let TerminalOutcome::Header { stratum, facts } = &original.report.outcome else {
        return Err(PilotError::InternalState);
    };
    Ok(Completion {
        owner: copy_owner(&original.owner),
        report: SlotReport {
            slot: original.report.slot,
            local: original.report.local,
            outcome: TerminalOutcome::Header {
                stratum: *stratum,
                facts: Box::new(crate::TransportFacts {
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
                }),
            },
            terminal_at: original.report.terminal_at,
            send_disposition: original.report.send_disposition,
            confirmed_send_timing: original.report.confirmed_send_timing,
            first_correlated_response_timing: original.report.first_correlated_response_timing,
            received: original.report.received,
            rejected: original.report.rejected,
            last_rejection: original.report.last_rejection,
        },
    })
}

/// Exchange one real loopback request and queue its valid reply without reading it.
/// The fixed two-second waits bound fixture acquisition, not product time policy.
/// # Errors
/// Preserve actual runtime/socket/readiness/I/O failures.
/// # Panics
/// Require quiet control/deadline/issue prerequisites, the predeadline charge,
/// and the independently observed query's pending owner.
async fn queued_native_reply() -> Result<(LiveSlot, Instant), Box<dyn Error>> {
    queued_native_reply_for_source(None).await
}

/// Issue the same real query with its original optional managed source binding.
/// # Errors
/// Preserve checked binding, native setup, send and peer failures.
/// # Panics
/// Require actual issue/send accounting and an independently observed query.
async fn queued_native_reply_for_source(
    source: Option<&crate::SourceHandle>,
) -> Result<(LiveSlot, Instant), Box<dyn Error>> {
    queued_native_reply_configuring(source, None, |_| Ok(())).await
}

/// Install an actual source definition after peer allocation but before binding.
/// # Errors
/// Preserve checked installation and all original native fixture failures.
/// # Panics
/// Retain the same independent query/send observations as the ordinary fixture.
async fn queued_native_reply_configuring(
    source: Option<&crate::SourceHandle>,
    profile: Option<ExperimentalProfile>,
    install: impl FnOnce(SocketAddr) -> Result<(), Box<dyn Error>>,
) -> Result<(LiveSlot, Instant), Box<dyn Error>> {
    let pending: PendingNativeReply = pending_native_reply(source, profile, install).await?;
    pending.queue()?;
    Ok((pending.slot, pending.deadline))
}

/// Actual pending request and the peer's independently correlated reply.
struct PendingNativeReply {
    /// Original socket owner after its single confirmed send.
    slot: LiveSlot,
    /// Original invocation control and its sender.
    control: watch::Receiver<Control>,
    /// Sender paired with the original invocation control.
    handle: ControlHandle,
    /// Exclusive request cutoff, retained from before the native send.
    deadline: Instant,
    /// The peer that received the original query.
    peer: crate::StdSocket,
    /// Literal header carrying the exact original echoed wire token.
    reply: [u8; PACKET_BYTES],
}

impl PendingNativeReply {
    /// Send the exact prepared bytes from the original fixture peer.
    /// # Errors
    /// Preserve the send failure or an unexpected partial datagram.
    fn queue(&self) -> Result<(), Box<dyn Error>> {
        if self.peer.send_to(&self.reply, self.slot.local)? != PACKET_BYTES {
            return Err(PilotError::InternalState.into());
        }
        Ok(())
    }
}

/// Send one genuine query and retain its peer before it replies.
/// # Errors
/// Preserve checked configuration, readiness, and native socket failures.
/// # Panics
/// Fail unless the original query reaches the peer and leaves its slot pending.
async fn pending_native_reply(
    source: Option<&crate::SourceHandle>,
    profile: Option<ExperimentalProfile>,
    install: impl FnOnce(SocketAddr) -> Result<(), Box<dyn Error>>,
) -> Result<PendingNativeReply, Box<dyn Error>> {
    let lifetime = Duration::from_secs(2);
    let remote = crate::StdSocket::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
    remote.set_read_timeout(Some(lifetime))?;
    remote.set_write_timeout(Some(lifetime))?;
    let destination = remote.local_addr()?;
    install(destination)?;
    let mut packet = [0; PACKET_BYTES];
    packet[0] = 0x23;
    packet[40..48].copy_from_slice(&[7; 8]);
    // The actual peer was bound to IPv4 loopback above. An InvalidPeer domain
    // refusal is distinct from the still-fallible native preparation operations.
    let prepared = prepare_slot(destination, packet);
    assert!(
        !matches!(&prepared, Err(PilotError::InvalidPeer)),
        "bound loopback preparation rejected its local endpoint"
    );
    let mut prepared = prepared?;
    prepared.profile = profile;
    if let Some(source) = source {
        prepared.source_policy =
            crate::source_policy::SourceMode::Managed(source.bind(destination)?);
    }
    let mode = prepared.source_policy.clone();
    let mut slot = LiveSlot::from_prepared(prepared, context())?;
    let before = Instant::now();
    let deadline = before
        .checked_add(lifetime)
        .ok_or(PilotError::DeadlineOverflow)?;
    let quiet = Control {
        stop: false,
        epoch: 0,
    };
    assert_eq!(series_end(quiet, before, deadline), None);
    refresh_slot(&mut slot, quiet, before, deadline);
    assert!(matches!(&slot.phase, crate::Phase::Sending));
    // This separate descriptor owner borrows no socket and cannot alter the
    // genuine slot. Its pure issue prerequisite precedes dependent peer work.
    let mut boundary = SeriesReceiver::new(
        Arc::clone(&slot.run_context),
        slot.peer,
        slot.profile,
        &mode,
    );
    let issued = boundary.issue(RequestOwner::from_slot(0, &slot));
    assert!(
        issued.is_ok(),
        "genuine request owner was refused before native work"
    );
    issued?;
    drop(boundary);
    tokio::time::timeout(lifetime, slot.socket.writable()).await??;
    let (sender, mut control) = watch::channel(quiet);
    let observed = handle_series_writable(&mut slot, &mut control, Ok(()), deadline, quiet);
    assert!(!observed.stop && observed.epoch == 0);
    if Instant::now() < deadline {
        assert_eq!(
            slot.send_attempts, 1,
            "fresh predeadline send was not charged once"
        );
        assert!(
            !matches!(
                &slot.phase,
                crate::Phase::Done(TerminalOutcome::Budget | TerminalOutcome::Timeout, _)
            ),
            "fresh predeadline send retired without an exhausted budget"
        );
    }
    // The fixture observes a 48-byte protocol query plus one overflow byte;
    // mutating the product's receive capacity must not shrink this peer buffer.
    let mut received = [0; 49];
    let (length, client) = remote.recv_from(&mut received)?;
    assert_eq!(length, 48, "peer observed a non-header query length");
    assert!(
        matches!(&slot.phase, crate::Phase::Pending(_)),
        "observed complete query did not leave its owner pending"
    );
    assert!(
        slot.can_receive(),
        "fresh pending query cannot receive its reply"
    );
    let mut reply = [0; PACKET_BYTES];
    reply[0] = 0x24;
    reply[1] = 2;
    reply[24..32].copy_from_slice(&received[40..48]);
    reply[32..40].copy_from_slice(&1_u64.to_be_bytes());
    reply[40..48].copy_from_slice(&2_u64.to_be_bytes());
    assert_eq!(client, slot.local);
    Ok(PendingNativeReply {
        slot,
        control,
        handle: ControlHandle { sender },
        deadline,
        peer: remote,
        reply,
    })
}

/// Construct the original fixture receiver with explicitly unmanaged provenance.
fn unmanaged_receiver(
    context: Arc<RunClockContext>,
    peer: SocketAddr,
    profile: Option<ExperimentalProfile>,
) -> SeriesReceiver {
    SeriesReceiver::new(
        context,
        peer,
        profile,
        &crate::source_policy::SourceMode::UnmanagedLab,
    )
}

/// Challenge source admission independently before registering the actual owner.
/// # Panics
/// Require each refused proposal to preserve empty history and capacity.
fn reject_source_provenance_issues(
    receiver: &mut SeriesReceiver,
    owner: &RequestOwner,
    replacements: &[Option<crate::source_policy::SourceContext>; 3],
    managed: bool,
) {
    for replacement in replacements {
        if !managed && replacement.is_none() {
            continue;
        }
        let mut wrong = copy_owner(owner);
        wrong.source_context.clone_from(replacement);
        assert!(matches!(
            receiver.issue(wrong),
            Err(PilotError::InternalState)
        ));
        assert_eq!(receiver.next, 0);
        assert!(receiver.issued.is_none());
        assert!(
            receiver
                .attempts
                .iter()
                .all(|attempt| attempt.report().is_none())
        );
    }
}

/// Refuse one owner/facts substitution at a time while preserving actual custody.
/// # Errors
/// Preserve absence of the original genuine header facts.
/// # Panics
/// Require unchanged original issue/position after each foreign or absent token.
fn reject_source_provenance_completions(
    receiver: &mut SeriesReceiver,
    completed: &Completion,
    observed: Control,
    replacements: &[Option<crate::source_policy::SourceContext>; 3],
    managed: bool,
) -> Result<(), Box<dyn Error>> {
    for replacement in replacements {
        if !managed && replacement.is_none() {
            continue;
        }
        for fields in 0..3 {
            let mut wrong = duplicate_header(completed)?;
            if fields != 0 {
                wrong.owner.source_context.clone_from(replacement);
            }
            if fields != 1 {
                let TerminalOutcome::Header { facts, .. } = &mut wrong.report.outcome else {
                    return Err(PilotError::InternalState.into());
                };
                facts.source_context.clone_from(replacement);
            }
            assert!(matches!(
                receiver.receive(wrong, observed),
                Err(PilotError::InternalState)
            ));
            assert_eq!(receiver.next, 0);
            assert!(
                receiver
                    .issued
                    .as_ref()
                    .is_some_and(|expected| expected.same_request(&completed.owner))
            );
            assert!(
                receiver
                    .attempts
                    .iter()
                    .all(|attempt| attempt.report().is_none())
            );
        }
    }
    Ok(())
}

/// Acquire one genuine header and challenge its independent receiving owner.
/// # Errors
/// Preserve binding, native read, publication and original transfer failures.
/// # Panics
/// Require atomic refusal, original accounting and once-only history after Stop.
async fn source_provenance_receiving_case(
    source: &crate::SourceHandle,
    foreign: &[crate::SourceHandle; 2],
    managed: bool,
) -> Result<(), Box<dyn Error>> {
    let (mut slot, deadline) = queued_native_reply_for_source(managed.then_some(source)).await?;
    let mode = if managed {
        crate::source_policy::SourceMode::Managed(source.bind(slot.peer)?)
    } else {
        crate::source_policy::SourceMode::UnmanagedLab
    };
    let mut receiver = SeriesReceiver::new(
        Arc::clone(&slot.run_context),
        slot.peer,
        slot.profile,
        &mode,
    );
    let owner = RequestOwner::from_slot(0, &slot);
    let replacements = [
        None,
        crate::source_policy::SourceMode::Managed(foreign[0].bind(slot.peer)?).source_context(),
        crate::source_policy::SourceMode::Managed(foreign[1].bind(slot.peer)?).source_context(),
    ];
    reject_source_provenance_issues(&mut receiver, &owner, &replacements, managed);
    receiver.issue(copy_owner(&owner))?;
    let quiet = Control {
        stop: false,
        epoch: 0,
    };
    let (sender, mut control) = watch::channel(quiet);
    let mut buffer = [0; RECEIVE_BYTES];
    let read =
        tokio::time::timeout(Duration::from_secs(2), slot.socket.recv_from(&mut buffer)).await??;
    let selected = SeriesRead {
        result: classify_read_result(NativeDatagramPlatform::current(), Ok(read)),
        read: ApplicationClockCapture::software_only(SoftwareClock::capture()),
    };
    let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let observed = handle_series_read(
        &mut slot,
        &mut control,
        selected,
        &buffer,
        limits,
        deadline,
        quiet,
    );
    assert_eq!(
        slot.terminal().map(TerminalOutcome::status),
        Some(Status::Header)
    );
    let completed = Completion {
        owner,
        report: slot.into_report(0)?,
    };
    assert_eq!(
        (completed.report.received(), completed.report.rejected()),
        (1, 0)
    );
    reject_source_provenance_completions(
        &mut receiver,
        &completed,
        observed,
        &replacements,
        managed,
    )?;
    let replay = duplicate_header(&completed)?;
    ControlHandle { sender }.stop();
    receiver.receive(completed, observed)?;
    assert_eq!(receiver.next, 1);
    assert!(receiver.issued.is_none());
    let historical = receiver.attempts[0]
        .report()
        .ok_or(PilotError::InternalState)?;
    assert_eq!(historical.status(), Status::Header);
    let identity = historical
        .facts()
        .ok_or(PilotError::InternalState)?
        .source_identity();
    if managed {
        assert!(identity.is_some_and(|identity| identity.same_source(&source.identity())));
    } else {
        assert!(identity.is_none());
    }
    assert!(matches!(
        receiver.receive(replay, observed),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 1);
    Ok(())
}

/// Actual managed/unmanaged replies cannot redefine their receiving source.
/// # Errors
/// Preserve checked source construction and each bounded real acquisition case.
/// # Panics
/// Require independent root/source identities and all receiving-boundary controls.
#[test]
fn managed_source_provenance_receiving_rejects_absent_and_foreign_owners()
-> Result<(), Box<dyn Error>> {
    let limits =
        crate::SourcePolicyLimits::new(2, 2, Duration::from_millis(1), Duration::from_millis(4))?;
    let authority = crate::source_policy::isolated_authority(limits)?;
    let foreign_authority = crate::source_policy::isolated_authority(limits)?;
    let source = authority.source(0)?;
    let foreign = [authority.source(1)?, foreign_authority.source(0)?];
    runtime()?.block_on(async {
        for managed in [false, true] {
            source_provenance_receiving_case(&source, &foreign, managed).await?;
        }
        Ok(())
    })
}

/// A genuine selected native datagram, retained separately from later publication.
struct SelectedReply {
    /// Actual pending request/socket that produced this receive.
    slot: LiveSlot,
    /// Actual native read classification and its adjacent software bracket.
    selected: SeriesRead,
    /// Original bounded receive bytes, never printed by assertions.
    buffer: [u8; RECEIVE_BYTES],
    /// Original bounded request deadline.
    deadline: Instant,
}

/// Select exactly one newly observed kernel datagram without charging/publishing it.
/// # Errors
/// Preserve actual queueing/receive failures; no synthetic read is counted as native.
async fn selected_native_reply() -> Result<SelectedReply, Box<dyn Error>> {
    selected_native_reply_with_profile(None).await
}

/// Select the same native packet with an optional declaration bound before the send.
/// # Errors
/// Preserve actual setup and read failures.
async fn selected_native_reply_with_profile(
    profile: Option<ExperimentalProfile>,
) -> Result<SelectedReply, Box<dyn Error>> {
    select_native_reply(profile, false).await
}

/// Select an actual peer response with the requested origin match.
/// # Errors
/// Preserve the real peer send and selected receive failures.
async fn select_native_reply(
    profile: Option<ExperimentalProfile>,
    wrong_origin: bool,
) -> Result<SelectedReply, Box<dyn Error>> {
    let mut pending: PendingNativeReply = pending_native_reply(None, profile, |_| Ok(())).await?;
    if wrong_origin {
        pending.reply[24] ^= 1;
    }
    pending.queue()?;
    let PendingNativeReply { slot, deadline, .. }: PendingNativeReply = pending;
    let mut received = [0; RECEIVE_BYTES];
    let lifetime = Duration::from_secs(2);
    let result = tokio::time::timeout(lifetime, slot.socket.recv_from(&mut received)).await?;
    let read = SoftwareClock::capture();
    let result = classify_read_result(NativeDatagramPlatform::current(), Ok(result?));
    Ok(SelectedReply {
        slot,
        selected: SeriesRead {
            result,
            read: ApplicationClockCapture::software_only(read),
        },
        buffer: received,
        deadline,
    })
}

/// Transfer an actual header followed by a real pre-send refusal through one receiver.
/// The first packet and its capture are genuine. The refused second bracket is modeled.
/// # Errors
/// Preserve actual sockets, receipt ownership and test coordinate failures.
/// # Panics
/// Fail unless the valid header and the second capture refusal both commit.
pub(crate) fn mixed_capture_report(
    profile: Option<ExperimentalProfile>,
) -> Result<SeriesReport, Box<dyn Error>> {
    use crate::source_policy::observations::{ReadCount, SendReads};

    runtime()?.block_on(async {
        let SelectedReply {
            mut slot,
            selected,
            buffer,
            deadline,
        } = selected_native_reply_with_profile(profile).await?;
        let context: Arc<RunClockContext> = Arc::clone(&slot.run_context);
        let peer: SocketAddr = slot.peer;
        let mut receiver: SeriesReceiver = unmanaged_receiver(Arc::clone(&context), peer, profile);
        receiver.issue(RequestOwner::from_slot(0, &slot))?;
        let initial: Control = Control {
            stop: false,
            epoch: 0,
        };
        let (sender, mut control): (watch::Sender<Control>, watch::Receiver<Control>) =
            watch::channel(initial);
        let limits: FrameLimits =
            FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
        let state: Control = handle_series_read(
            &mut slot,
            &mut control,
            selected,
            &buffer,
            limits,
            deadline,
            initial,
        );
        let owner: RequestOwner = RequestOwner::from_slot(0, &slot);
        let report: SlotReport = slot.into_report(0)?;
        assert_eq!(report.status(), Status::Header);
        receiver.receive(Completion { owner, report }, state)?;

        let mut packet: [u8; PACKET_BYTES] = [0; PACKET_BYTES];
        packet[0] = 0x23;
        packet[40..48].fill(8);
        let mut slot: LiveSlot = setup_request(RequestSetup {
            source_policy: crate::source_policy::SourceMode::UnmanagedLab,
            peer,
            packet,
            profile,
            context,
            test_final_guard_observer: None,
        })?;
        receiver.issue(RequestOwner::from_slot(1, &slot))?;
        let lower: Instant = deadline
            .checked_sub(Duration::from_nanos(1))
            .ok_or(PilotError::DeadlineOverflow)?;
        let earlier: Instant = lower
            .checked_sub(Duration::from_nanos(1))
            .ok_or(PilotError::DeadlineOverflow)?;
        let before: SoftwareClock = SoftwareClock {
            mono: lower,
            utc: std::time::SystemTime::UNIX_EPOCH,
            mono_after: earlier,
        };
        let after: SoftwareClock = SoftwareClock {
            mono_after: lower,
            ..before
        };
        let (captures, reads): (SendReads, ReadCount) = SendReads::fixed_raw(before, after);
        tokio::time::timeout(Duration::from_secs(2), slot.socket.writable()).await??;
        let state: Control = crate::attempt_send_observing(&mut slot, deadline, &control, captures);
        assert_eq!(
            reads.reads(),
            1,
            "second capture should retire before the send"
        );
        let owner: RequestOwner = RequestOwner::from_slot(1, &slot);
        let report: SlotReport = slot.into_report(1)?;
        assert_eq!(
            report.capture_refusal(),
            Some(crate::MeasurementRefusal::CaptureOrder)
        );
        receiver.receive(Completion { owner, report }, state)?;
        ControlHandle { sender }.stop();
        let end: SeriesEnd =
            current_series_end(&mut control, deadline).ok_or(PilotError::InternalState)?;
        Ok(receiver.finish(end, None))
    })
}

/// Stage one real selected loopback reply without changing the pending request.
/// # Errors
/// Preserve actual fixture failures and typed rejection of unexpected reply facts.
/// # Panics
/// Require the genuine valid datagram to retain its classification and staging.
async fn staged_native_reply() -> Result<(LiveSlot, StagedReply, Instant), Box<dyn Error>> {
    let SelectedReply {
        slot,
        selected,
        buffer,
        deadline,
    } = selected_native_reply().await?;
    assert!(
        matches!(&selected.result, NativeReadOutcome::Datagram { .. }),
        "successful native reply lost its datagram classification"
    );
    let NativeReadOutcome::Datagram { length, source } = selected.result else {
        return Err(PilotError::InternalState.into());
    };
    let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let staged = stage_reply(&slot, &buffer[..length], source, selected.read, limits);
    assert!(
        staged.is_ok(),
        "genuine valid reply was refused during pure staging"
    );
    let staged = staged.map_err(|_| PilotError::InternalState)?;
    Ok((slot, staged, deadline))
}

/// Controlled change applied after the genuine reply has already been staged.
#[derive(Clone, Copy)]
enum PublicationCase {
    /// No intervening change: the valid neighboring header commits.
    Healthy,
    /// Publish a stop after staging.
    Stop,
    /// Publish an invalidated epoch after staging.
    Invalidate,
    /// Supply an already reached processing deadline after staging.
    Expired,
}

/// The production post-staging guard independently rejects each intervening change.
/// # Errors
/// Preserve actual fixture failures; the test performs no retirement/refresh itself.
/// # Panics
/// Require an unchanged healthy neighbor and causal stop/stale/deadline refusal.
#[test]
fn actual_publication_rechecks_control_and_deadline_after_staging() -> Result<(), Box<dyn Error>> {
    let runtime: tokio::runtime::Runtime = runtime()?;
    for (case, expected) in [
        (PublicationCase::Healthy, Status::Header),
        (PublicationCase::Stop, Status::Stopped),
        (PublicationCase::Invalidate, Status::Stale),
        (PublicationCase::Expired, Status::Timeout),
    ] {
        let (mut slot, staged, mut deadline) = runtime.block_on(staged_native_reply())?;
        let (sender, mut control) = watch::channel(Control {
            stop: false,
            epoch: 0,
        });
        let handle = ControlHandle { sender };
        match case {
            PublicationCase::Healthy => {}
            PublicationCase::Stop => handle.stop(),
            PublicationCase::Invalidate => handle.invalidate()?,
            PublicationCase::Expired => deadline = Instant::now(),
        }
        let observed = publish_series_reply(&mut slot, &mut control, Ok(staged), deadline);
        assert_eq!(
            slot.terminal().ok_or(PilotError::InternalState)?.status(),
            expected
        );
        if expected == Status::Header {
            assert_eq!(slot.rejected, 0);
            assert!(matches!(
                slot.terminal()
                    .and_then(TerminalOutcome::facts)
                    .ok_or(PilotError::InternalState)?
                    .measurement(),
                Err(crate::MeasurementRefusal::Unavailable)
            ));
        } else {
            assert_eq!(slot.rejected, 1);
            assert!(slot.terminal().and_then(TerminalOutcome::facts).is_none());
        }
        assert_eq!(observed.stop, matches!(case, PublicationCase::Stop));
        assert_eq!(
            observed.epoch,
            u64::from(matches!(case, PublicationCase::Invalidate))
        );
    }
    Ok(())
}

/// Original process hook, shared only with this bounded scope's delegating hook.
type CounterPanicHook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Send + Sync + 'static>;

/// Suppress only this singleton test thread during the two synchronous catches.
/// Normal restoration returns the exact original hook before fallible cleanup.
/// An escaping fixture unwind only disables suppression and remains uncredited.
struct CounterPanicScope {
    /// Exact original hook; no caller can retain another reference to this wrapper.
    previous: Option<Arc<CounterPanicHook>>,
    /// Disable suppression even when hook APIs cannot run during fixture unwind.
    active: Arc<std::sync::atomic::AtomicBool>,
}

impl CounterPanicScope {
    /// Install after all native/fallible setup; delegate every other thread.
    /// # Errors
    /// Refuse hook installation during an already active fixture unwind.
    fn new() -> std::io::Result<Self> {
        if std::thread::panicking() {
            return Err(std::io::Error::other("counter fixture already unwinding"));
        }
        let previous = Arc::new(std::panic::take_hook());
        let delegated = Arc::clone(&previous);
        let active = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let enabled = Arc::clone(&active);
        let controlled = std::thread::current().id();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().id() != controlled
                || !enabled.load(std::sync::atomic::Ordering::SeqCst)
            {
                delegated(info);
            }
        }));
        Ok(Self {
            previous: Some(previous),
            active,
        })
    }

    /// Restore the exact prior hook on every qualifying nonpanicking path.
    /// Return false for unexpected fixture unwind or an escaped hook reference;
    /// delegation remains enabled, and neither case supplies semantic credit.
    fn restore(&mut self) -> bool {
        self.active
            .store(false, std::sync::atomic::Ordering::SeqCst);
        if std::thread::panicking() {
            return false;
        }
        let Some(previous) = self.previous.take() else {
            return true;
        };
        drop(std::panic::take_hook());
        match Arc::try_unwrap(previous) {
            Ok(original) => {
                std::panic::set_hook(original);
                true
            }
            Err(original) => {
                std::panic::set_hook(Box::new(move |info| original(info)));
                false
            }
        }
    }
}

impl Drop for CounterPanicScope {
    /// Never call hook mutation APIs from an escaping fixture unwind.
    fn drop(&mut self) {
        let _restored = self.restore();
    }
}

/// Observe actual local socket/runtime/watch disposal before any panic witness.
/// Rebinding proves only these completed local fixture owners released their ports.
/// # Errors
/// Preserve hook, native rebinding and incomplete runtime/watch cleanup as raw errors.
fn counter_fixture_cleanup(
    locals: [SocketAddr; 2],
    watch_released: bool,
    hook_restored: bool,
) -> std::io::Result<()> {
    let first = crate::StdSocket::bind(locals[0])?;
    let second = crate::StdSocket::bind(locals[1])?;
    drop((first, second));
    if !watch_released || !hook_restored || tokio::runtime::Handle::try_current().is_ok() {
        return Err(std::io::Error::other(
            "counter fixture hook, watch or runtime cleanup incomplete",
        ));
    }
    Ok(())
}

/// Exercise two synchronous counters after genuine setup, without reusing an unwind.
/// The retired read is modeled input, not an observed native event or report.
/// # Errors
/// Preserve native setup, exact child selection and actual cleanup failures as raw.
/// # Panics
/// Reject a caught counter panic only after cleanup, then require exact healthy effects.
#[test]
fn synchronous_counter_boundaries_do_not_panic_and_preserve_exact_effects()
-> Result<(), Box<dyn Error>> {
    if series_process::parent_or_child(
        "series::tests::synchronous_counter_boundaries_do_not_panic_and_preserve_exact_effects",
    )? {
        return Ok(());
    }
    let runtime = runtime()?;
    let (mut publication_slot, staged, deadline) = runtime.block_on(staged_native_reply())?;
    publication_slot.finish(TerminalOutcome::Stopped);
    let entered = runtime.enter();
    let mut read_slot = terminal_slot(context())?;
    let locals = [publication_slot.local, read_slot.local];
    let (publication_sender, mut publication_control) = watch::channel(Control {
        stop: true,
        epoch: 0,
    });
    let state = Control {
        stop: true,
        epoch: 7,
    };
    let (read_sender, mut read_control) = watch::channel(state);
    let selected = SeriesRead {
        result: NativeReadOutcome::Datagram {
            length: PACKET_BYTES,
            source: peer(),
        },
        read: ApplicationClockCapture::software_only(SoftwareClock::capture()),
    };
    let buffer = [0; RECEIVE_BYTES];
    let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let mut hook = CounterPanicScope::new()?;
    let publication = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        publish_series_reply(
            &mut publication_slot,
            &mut publication_control,
            Ok(staged),
            deadline,
        )
    }));
    let reading = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        handle_series_read(
            &mut read_slot,
            &mut read_control,
            selected,
            &buffer,
            limits,
            deadline,
            state,
        )
    }));
    let hook_restored = hook.restore();
    drop(hook);
    let did_not_panic = publication.is_ok() && reading.is_ok();
    // Inspect only a successful call's owner; discard an unwound owner unchanged.
    let publication_effects = publication.as_ref().is_ok_and(|observed| {
        observed.stop
            && observed.epoch == 0
            && publication_slot.received == 0
            && publication_slot.rejected == 1
            && publication_slot.last_rejection.is_none()
            && publication_slot.terminal().map(TerminalOutcome::status) == Some(Status::Stopped)
            && publication_slot
                .terminal()
                .and_then(TerminalOutcome::facts)
                .is_none()
    });
    let read_effects = reading.as_ref().is_ok_and(|observed| {
        observed.stop
            && observed.epoch == 7
            && read_slot.received == 1
            && read_slot.rejected == 1
            && read_slot.last_rejection.is_none()
            && read_slot.terminal().map(TerminalOutcome::status) == Some(Status::Timeout)
            && read_slot
                .terminal()
                .and_then(TerminalOutcome::facts)
                .is_none()
    });
    drop((publication, publication_slot, publication_control));
    drop((reading, read_slot, read_control));
    let watch_released = [
        publication_sender.receiver_count(),
        read_sender.receiver_count(),
    ] == [0, 0];
    drop((publication_sender, read_sender));
    drop(entered);
    drop(runtime);
    counter_fixture_cleanup(locals, watch_released, hook_restored)?;
    assert!(
        did_not_panic,
        "synchronous series counter operations must not panic"
    );
    assert!(
        publication_effects,
        "retired publication changed its exact counter effects"
    );
    assert!(
        read_effects,
        "modeled retired read changed its exact counter effects"
    );
    Ok(())
}

/// Actual mandatory config/token constructors reject bypasses and accept neighbors.
/// # Errors
/// Preserve an unexpected rejection of independent valid laboratory facts.
/// # Panics
/// Require endpoint precedence, complete duration bounds and every token position.
#[test]
fn raw_config_and_tokens_have_mandatory_bounded_admission() -> Result<(), PilotError> {
    let one = Duration::from_secs(1);
    for invalid in [
        SocketAddr::from(([192, 0, 2, 1], 1)),
        SocketAddr::from(([127, 0, 0, 1], 0)),
        SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 1, 1, 0)),
        SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 1, 0, 1)),
    ] {
        assert!(matches!(
            SeriesConfig::new(invalid, Duration::ZERO, Duration::ZERO),
            Err(PilotError::InvalidPeer)
        ));
    }
    for (request, series) in [
        (Duration::ZERO, one),
        (one, Duration::ZERO),
        (one + one, one),
        (one, MAX_TIMEOUT + Duration::from_nanos(1)),
    ] {
        assert!(matches!(
            SeriesConfig::new(peer(), request, series),
            Err(PilotError::InvalidTimeout)
        ));
    }
    let plan = product_ok(
        SeriesConfig::new(peer(), MAX_TIMEOUT, MAX_TIMEOUT),
        "valid bounded series configuration was refused",
    )?;
    assert_eq!(plan.peer, peer());
    assert_eq!(plan.request_timeout, MAX_TIMEOUT);
    assert_eq!(plan.series_timeout, MAX_TIMEOUT);
    assert!(
        ConfigCandidate {
            values: (peer(), one, one)
        }
        .validate()
        .is_ok()
    );
    assert!(
        ConfigCandidate {
            values: (peer(), one + one, one)
        }
        .validate()
        .is_err()
    );
    let mut bytes = [0; 24];
    bytes[..8].fill(1);
    bytes[8..16].fill(2);
    bytes[16..].fill(3);
    let packets = product_ok(
        series_packets(&bytes),
        "valid distinct series tokens were refused",
    )?;
    for (index, packet) in packets.iter().enumerate() {
        assert!(packet[0] == 0x23, "fixed request header changed");
        assert!(packet[1..40] == [0; 39], "fixed request prefix changed");
        assert!(
            packet[40..48] == bytes[index * 8..index * 8 + 8],
            "request token association changed"
        );
    }
    for index in 0..3 {
        let mut zero = bytes;
        zero[index * 8..index * 8 + 8].fill(0);
        assert!(matches!(series_packets(&zero), Err(PilotError::ZeroToken)));
    }
    for (left, right) in [(0, 1), (0, 2), (1, 2)] {
        let mut duplicate = [[1; 8], [2; 8], [3; 8]];
        duplicate[right] = duplicate[left];
        assert!(TokenCandidate { tokens: duplicate }.validate().is_err());
        let mut raw = [0; 24];
        let (token_slots, _) = raw.as_chunks_mut::<8>();
        for (target, token) in token_slots.iter_mut().zip(duplicate) {
            *target = token;
        }
        assert!(matches!(
            series_packets(&raw),
            Err(PilotError::DuplicateToken)
        ));
    }
    Ok(())
}

/// Actual shared report admission accepts all three positions and rejects larger ones.
/// # Errors
/// Preserve runtime/socket fixture failures.
/// # Panics
/// Require index two success and typed refusal of three and the maximum raw u8.
#[test]
fn genuine_terminal_report_admits_only_the_three_position_domain() -> Result<(), Box<dyn Error>> {
    let runtime = runtime()?;
    let _entered = runtime.enter();
    for index in [0, 1, 2] {
        let report = terminal_slot(context())?.into_report(index);
        assert!(report.is_ok(), "legal terminal index was refused");
        let report = report?;
        assert_eq!(report.slot(), index);
        assert_eq!(report.status(), Status::Timeout);
    }
    for index in [3, u8::MAX] {
        assert!(matches!(
            terminal_slot(context())?.into_report(index),
            Err(PilotError::InternalState)
        ));
    }
    Ok(())
}

/// Refuse isolated issue faults before retaining the genuine first owner.
/// # Errors
/// Preserve actual socket/profile construction failures.
/// # Panics
/// Require refusal without mutation and a positive genuine issue.
fn issue_boundary_neighbors(
    receiver: &mut SeriesReceiver,
    first: &Completion,
) -> Result<(), Box<dyn Error>> {
    // Each refused issue differs in one independent guard operand, with no
    // historical identity reuse or foreign context masking that operand.
    let future = completion(1, Arc::clone(&first.owner.context))?;
    assert!(matches!(
        receiver.issue(copy_owner(&future.owner)),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 0);
    assert!(receiver.issued.is_none());
    let declared = ExperimentalProfile::new(3_000_000_000, 4_500_000_000, 30_000_000_000);
    assert!(declared.is_ok(), "independently valid profile was refused");
    let mut wrong_profile = copy_owner(&first.owner);
    wrong_profile.profile = Some(declared?);
    assert!(matches!(
        receiver.issue(wrong_profile),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 0);
    assert!(receiver.issued.is_none());
    let mut pre_origin: RequestOwner = copy_owner(&first.owner);
    pre_origin.registered_at = first
        .owner
        .context
        .origin
        .checked_sub(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    assert!(matches!(
        receiver.issue(pre_origin),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 0);
    assert!(receiver.issued.is_none());
    assert!(receiver.attempts[0].timing().is_none());
    product_ok(
        receiver.issue(copy_owner(&first.owner)),
        "valid original series owner issue was refused",
    )?;
    let outstanding = completion(0, Arc::clone(&first.owner.context))?;
    assert!(matches!(
        receiver.issue(copy_owner(&outstanding.owner)),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 0);
    assert!(
        receiver
            .issued
            .as_ref()
            .is_some_and(|issued| { Arc::ptr_eq(&issued.identity, &first.owner.identity) })
    );
    Ok(())
}

/// A later socket registered before the prior terminal cannot enter this series.
/// # Errors
/// Preserve actual socket registration, terminal transfer and receiver failures.
/// # Panics
/// Require refusal without mutation and acceptance of a fresh sequential neighbor.
#[test]
fn receiver_requires_previous_terminal_before_next_registration() -> Result<(), Box<dyn Error>> {
    let runtime: tokio::runtime::Runtime = runtime()?;
    let _entered: tokio::runtime::EnterGuard<'_> = runtime.enter();
    let shared: Arc<RunClockContext> = context();
    let mut first: LiveSlot = sending_slot(Arc::clone(&shared))?;
    let overlapping: LiveSlot = sending_slot(Arc::clone(&shared))?;
    // Separate the genuine registration from the modeled terminal transition
    // even on a coarse host clock. Neither socket sends a request.
    std::thread::sleep(Duration::from_millis(2));
    first.finish(TerminalOutcome::Timeout);
    let first_terminal: Instant = first.terminal_at.ok_or(PilotError::InternalState)?;
    assert!(overlapping.registered_at < first_terminal);

    let mut receiver: SeriesReceiver = unmanaged_receiver(Arc::clone(&shared), peer(), None);
    let quiet: Control = Control {
        stop: false,
        epoch: 0,
    };
    let first_owner: RequestOwner = RequestOwner::from_slot(0, &first);
    receiver.issue(copy_owner(&first_owner))?;
    receiver.receive(
        Completion {
            owner: first_owner,
            report: first.into_report(0)?,
        },
        quiet,
    )?;
    let retained: SeriesAttemptTiming = receiver.attempts[0]
        .timing()
        .ok_or(PilotError::InternalState)?;
    assert_eq!(retained.terminal_at(), first_terminal);
    assert!(matches!(
        receiver.issue(RequestOwner::from_slot(1, &overlapping)),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 1);
    assert!(receiver.issued.is_none());
    assert_eq!(
        receiver.attempts[0]
            .timing()
            .map(SeriesAttemptTiming::terminal_at),
        Some(first_terminal)
    );
    assert!(receiver.attempts[1].report().is_none());
    assert!(receiver.attempts[1].timing().is_none());
    drop(overlapping);

    let mut sequential: LiveSlot = sending_slot(shared)?;
    assert!(sequential.registered_at >= first_terminal);
    let second_owner: RequestOwner = RequestOwner::from_slot(1, &sequential);
    receiver.issue(copy_owner(&second_owner))?;
    sequential.finish(TerminalOutcome::Timeout);
    receiver.receive(
        Completion {
            owner: second_owner,
            report: sequential.into_report(1)?,
        },
        quiet,
    )?;
    assert_eq!(receiver.next, 2);
    assert!(receiver.issued.is_none());
    assert_eq!(
        receiver.attempts[0].report().map(SlotReport::status),
        Some(Status::Timeout)
    );
    assert_eq!(
        receiver.attempts[1].report().map(SlotReport::status),
        Some(Status::Timeout)
    );
    assert!(
        receiver.attempts[1]
            .timing()
            .is_some_and(|timing| timing.registered_at() >= first_terminal)
    );
    Ok(())
}

/// Retain the real registration/terminal instants and timeout cause together.
/// # Errors
/// Preserve socket registration, exact-time construction and transfer failures.
/// # Panics
/// Reject substituted chronology without consuming the genuine terminal owner.
#[test]
fn receiver_retains_original_monotonic_times_with_terminal_cause() -> Result<(), Box<dyn Error>> {
    let runtime: tokio::runtime::Runtime = runtime()?;
    let _entered: tokio::runtime::EnterGuard<'_> = runtime.enter();
    let shared: Arc<RunClockContext> = context();
    let mut slot: LiveSlot = sending_slot(Arc::clone(&shared))?;
    let registered_at: Instant = slot.registered_at;
    slot.finish(TerminalOutcome::Timeout);
    let terminal_at: Instant = slot.terminal_at.ok_or(PilotError::InternalState)?;
    slot.finish(TerminalOutcome::Stopped);
    assert_eq!(slot.terminal_at, Some(terminal_at));
    assert!(shared.origin <= registered_at && registered_at <= terminal_at);

    let mut receiver: SeriesReceiver = unmanaged_receiver(shared, peer(), None);
    let owner: RequestOwner = RequestOwner::from_slot(0, &slot);
    let report: SlotReport = slot.into_report(0)?;
    let completed: Completion = Completion { owner, report };
    receiver.issue(copy_owner(&completed.owner))?;
    let quiet: Control = Control {
        stop: false,
        epoch: 0,
    };

    let mut wrong_owner: Completion = duplicate_timeout(&completed);
    wrong_owner.owner.registered_at = registered_at
        .checked_add(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    assert!(matches!(
        receiver.receive(wrong_owner, quiet),
        Err(PilotError::InternalState)
    ));
    let mut wrong_terminal: Completion = duplicate_timeout(&completed);
    wrong_terminal.report.terminal_at = registered_at
        .checked_sub(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    assert!(matches!(
        receiver.receive(wrong_terminal, quiet),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 0);
    assert!(receiver.issued.is_some());
    assert!(receiver.attempts[0].timing().is_none());

    receiver.receive(completed, quiet)?;
    // A single transferred attempt cannot claim a completed three-slot series.
    let series: SeriesReport = receiver.finish(SeriesEnd::Completed, None);
    let first: &SeriesAttempt = &series.attempts()[0];
    let timing: SeriesAttemptTiming = first.timing().ok_or(PilotError::InternalState)?;
    assert_eq!(timing.registered_at(), registered_at);
    assert_eq!(timing.terminal_at(), terminal_at);
    assert_eq!(
        first.report().map(SlotReport::status),
        Some(Status::Timeout)
    );
    assert_eq!(first.not_started_cause(), None);
    assert_eq!(series.end(), SeriesEnd::Failure);
    assert_eq!(
        series.primary_failure().map(FailureSummary::code),
        Some("internal_state")
    );
    for later in &series.attempts()[1..] {
        assert_eq!(
            later.not_started_cause(),
            Some(SeriesNotStartedCause::PrimaryFailure)
        );
        assert!(later.timing().is_none());
    }
    let series: SeriesReport = reconcile_cleanup(series, Err(PilotError::ControlTask), Ok(()));
    assert_eq!(series.end(), SeriesEnd::Failure);
    let retained: SeriesAttemptTiming = series.attempts()[0]
        .timing()
        .ok_or(PilotError::InternalState)?;
    assert_eq!(retained.registered_at(), registered_at);
    assert_eq!(retained.terminal_at(), terminal_at);
    assert_eq!(
        series.attempts()[0].report().map(SlotReport::status),
        Some(Status::Timeout)
    );
    check_completed_series_close()?;
    Ok(())
}

/// Identity substitution/replay cannot replace prior records or reuse request owners.
/// # Errors
/// Preserve actual fixture failures and unexpected healthy receiving rejection.
/// # Panics
/// Require unchanged earlier records and healthy completion after each guard fault.
#[test]
fn receiver_rejects_duplicate_foreign_and_reused_identity_atomically() -> Result<(), Box<dyn Error>>
{
    let runtime = runtime()?;
    let _entered = runtime.enter();
    let shared = context();
    let mut receiver = unmanaged_receiver(Arc::clone(&shared), peer(), None);
    let first = completion(0, Arc::clone(&shared))?;
    let replay = duplicate_timeout(&first);
    let mut reused_owner = copy_owner(&first.owner);
    issue_boundary_neighbors(&mut receiver, &first)?;
    product_ok(
        receiver.receive(
            first,
            Control {
                stop: false,
                epoch: 0,
            },
        ),
        "valid original series completion was refused",
    )?;
    assert!(matches!(
        receiver.receive(
            replay,
            Control {
                stop: false,
                epoch: 0
            }
        ),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 1);
    reused_owner.index = 1;
    assert!(matches!(
        receiver.issue(reused_owner),
        Err(PilotError::InternalState)
    ));
    let foreign = completion(1, context())?;
    assert!(matches!(
        receiver.issue(copy_owner(&foreign.owner)),
        Err(PilotError::InternalState)
    ));
    let second = completion(1, Arc::clone(&shared))?;
    product_ok(
        receiver.issue(copy_owner(&second.owner)),
        "valid original series owner issue was refused",
    )?;
    let mut substituted = duplicate_timeout(&second);
    substituted.owner.identity = Arc::new(());
    assert!(matches!(
        receiver.receive(
            substituted,
            Control {
                stop: false,
                epoch: 0
            }
        ),
        Err(PilotError::InternalState)
    ));
    assert_eq!(receiver.next, 1);
    assert!(receiver.issued.is_some());
    product_ok(
        receiver.receive(
            second,
            Control {
                stop: false,
                epoch: 0,
            },
        ),
        "valid original series completion was refused",
    )?;
    let report = receiver.finish(SeriesEnd::Failure, Some(PilotError::WireSetup));
    assert_eq!(
        report.attempts()[0]
            .report()
            .ok_or(PilotError::InternalState)?
            .status(),
        Status::Timeout
    );
    assert_eq!(
        report.attempts()[1]
            .report()
            .ok_or(PilotError::InternalState)?
            .status(),
        Status::Timeout
    );
    assert_eq!(
        report.attempts()[2].not_started_cause(),
        Some(SeriesNotStartedCause::PrimaryFailure)
    );
    assert_eq!(
        report
            .primary_failure()
            .ok_or(PilotError::InternalState)?
            .code(),
        "wire_setup"
    );
    assert_eq!(report.admitted_sample_count(), 0);
    assert_eq!(report.eligible_sample_count(), 0);
    Ok(())
}

/// Preserve the exact prior snapshot when a writable result belongs to a retired owner.
/// # Errors
/// Preserve actual native fixture preparation failures.
/// # Panics
/// Require no changed control, native error replacement or additional send.
fn retired_writable_neighbor(shared: &Arc<RunClockContext>) -> Result<(), PilotError> {
    // A completed owner must not consume a later watch snapshot or an observed
    // error. This is a direct writable-boundary control, not another native send.
    let mut already_done = terminal_slot(Arc::clone(shared))?;
    let quiet = Control {
        stop: false,
        epoch: 0,
    };
    let (sender, mut control) = watch::channel(Control {
        stop: true,
        epoch: 1,
    });
    let observed = handle_series_writable(
        &mut already_done,
        &mut control,
        Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
        Instant::now(),
        quiet,
    );
    assert!(!observed.stop && observed.epoch == 0);
    assert_eq!(
        already_done.terminal().map(TerminalOutcome::status),
        Some(Status::Timeout)
    );
    assert_eq!(already_done.send_attempts, 0);
    assert!(!already_done.sent());
    drop(sender);
    Ok(())
}

/// Exercise current stop/stale/deadline and modeled native-error writable branches.
/// # Errors
/// Preserve actual socket setup and host deadline expiry as fixture failures.
/// # Panics
/// Require exact retirement and zero native send attempts after those guards.
fn writable_retirement_neighbors(shared: &Arc<RunClockContext>) -> Result<(), Box<dyn Error>> {
    let quiet = Control {
        stop: false,
        epoch: 0,
    };
    for (state, expired, expected) in [
        (
            Control {
                stop: true,
                epoch: 0,
            },
            false,
            Status::Stopped,
        ),
        (
            Control {
                stop: false,
                epoch: 1,
            },
            false,
            Status::Stale,
        ),
        (quiet, true, Status::Timeout),
        (quiet, false, Status::Io),
    ] {
        let mut active = sending_slot(Arc::clone(shared))?;
        let start = Instant::now();
        let deadline = if expired {
            start
        } else {
            start
                .checked_add(Duration::from_secs(2))
                .ok_or(PilotError::DeadlineOverflow)?
        };
        let (sender, mut control) = watch::channel(state);
        // This modeled error is an input to the product's real native-error
        // branch; it is not an assertion that this host produced that error.
        let observed = handle_series_writable(
            &mut active,
            &mut control,
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
            deadline,
            quiet,
        );
        if !expired && Instant::now() >= deadline {
            return Err(std::io::Error::other("writable neighbor fixture deadline elapsed").into());
        }
        assert_eq!(observed.stop, state.stop);
        assert_eq!(observed.epoch, state.epoch);
        assert_eq!(
            active.terminal().map(TerminalOutcome::status),
            Some(expected)
        );
        assert_eq!(active.send_attempts, 0);
        assert!(!active.sent());
        if expected == Status::Io {
            assert_eq!(
                active
                    .terminal()
                    .and_then(TerminalOutcome::io_cause)
                    .map(IoCause::kind),
                Some(std::io::ErrorKind::PermissionDenied)
            );
        } else {
            assert!(
                active
                    .terminal()
                    .and_then(TerminalOutcome::io_cause)
                    .is_none()
            );
        }
        drop(sender);
    }
    Ok(())
}

/// Current controls reject stale transfers and cannot undo an already retired slot.
/// # Errors
/// Preserve fixture failures or a healthy transfer's unexpected rejection.
/// # Panics
/// Require actual same-slot retirement, preserved timeout and explicit later causes.
#[test]
fn transfer_control_and_irreversible_retirement_are_distinct() -> Result<(), Box<dyn Error>> {
    let runtime = runtime()?;
    let _entered = runtime.enter();
    let shared = context();
    let mut receiver = unmanaged_receiver(Arc::clone(&shared), peer(), None);
    let first = completion(0, Arc::clone(&shared))?;
    product_ok(
        receiver.issue(copy_owner(&first.owner)),
        "valid original series owner issue was refused",
    )?;
    for state in [
        Control {
            stop: true,
            epoch: 0,
        },
        Control {
            stop: false,
            epoch: 1,
        },
    ] {
        assert!(matches!(
            receiver.receive(duplicate_timeout(&first), state),
            Err(PilotError::InternalState)
        ));
        assert_eq!(receiver.next, 0);
    }
    product_ok(
        receiver.receive(
            first,
            Control {
                stop: false,
                epoch: 0,
            },
        ),
        "valid original series completion was refused",
    )?;
    let mut retired = terminal_slot(Arc::clone(&shared))?;
    let now = Instant::now();
    refresh_slot(
        &mut retired,
        Control {
            stop: true,
            epoch: 1,
        },
        now,
        now,
    );
    assert_eq!(
        retired
            .terminal()
            .ok_or(PilotError::InternalState)?
            .status(),
        Status::Timeout
    );
    let report = receiver.finish(SeriesEnd::Stopped, None);
    assert!(report.attempts()[0].report().is_some());
    assert_eq!(
        report.attempts()[1].not_started_cause(),
        Some(SeriesNotStartedCause::Stopped)
    );
    assert_eq!(
        report.attempts()[2].not_started_cause(),
        Some(SeriesNotStartedCause::Stopped)
    );
    assert!(report.primary_failure().is_none());
    retired_writable_neighbor(&shared)?;
    writable_retirement_neighbors(&shared)?;
    Ok(())
}

/// Model a distinct second request from a genuine header without another socket.
/// Only the raw monotonic observations survive, without optional timing summaries.
/// # Errors
/// Preserve a missing template header. No native work or sample is acquired.
fn modeled_second_header(
    original: &Completion,
    owner: &RequestOwner,
    terminal: Instant,
    observations: [Instant; 7],
) -> Result<Completion, PilotError> {
    let mut second: Completion = duplicate_header(original)?;
    second.owner = copy_owner(owner);
    second.report.slot = owner.index;
    second.report.terminal_at = terminal;
    second.report.confirmed_send_timing = None;
    second.report.first_correlated_response_timing = None;
    let TerminalOutcome::Header { facts, .. } = &mut second.report.outcome else {
        return Err(PilotError::InternalState);
    };
    facts.identity = Arc::clone(&owner.identity);
    [
        facts.send_before.mono,
        facts.send_before.mono_after,
        facts.send_after.mono,
        facts.send_after.mono_after,
        facts.read_return.mono,
        facts.read_return.mono_after,
        facts.processing,
    ] = observations;
    Ok(second)
}

/// Enclose each raw observation in the second attempt, preserving earlier history.
/// Synthetic offsets are nanoseconds after the first terminal, never live reads.
/// # Errors
/// Preserve checked coordinate, missing header and healthy transfer failures.
/// # Panics
/// Require atomic refusal, one matching transfer and retained order diagnostics.
fn header_attempt_neighbors(first: &Completion, observed: Control) -> Result<(), PilotError> {
    let at = |ns: u64| -> Result<Instant, PilotError> {
        first
            .report
            .terminal_at
            .checked_add(Duration::from_nanos(ns))
            .ok_or(PilotError::DeadlineOverflow)
    };
    let registration: Instant = at(2)?;
    let terminal: Instant = at(5)?;
    let mut reversed: [Instant; 7] = [at(4)?; 7];
    reversed[1] = at(3)?;
    for (readings, outside, expected) in [
        ([registration; 7], Some(at(1)?), Ok([0_i128, 0])),
        ([terminal; 7], Some(at(6)?), Ok([0, 0])),
        ([at(3)?; 7], None, Ok([0, 0])),
        ([at(4)?; 7], None, Ok([0, 0])),
        // A reversed bracket inside the attempt remains diagnosable history.
        (reversed, None, Err(crate::MeasurementRefusal::CaptureOrder)),
    ] {
        let mut receiver: SeriesReceiver = unmanaged_receiver(
            Arc::clone(&first.owner.context),
            first.owner.peer,
            first.owner.profile,
        );
        receiver.issue(copy_owner(&first.owner))?;
        receiver.receive(duplicate_header(first)?, observed)?;
        let mut owner: RequestOwner = copy_owner(&first.owner);
        owner.index = 1;
        owner.identity = Arc::new(());
        owner.registered_at = registration;
        receiver.issue(copy_owner(&owner))?;
        if let Some(outlier) = outside {
            for index in 0..readings.len() {
                let mut wrong: [Instant; 7] = readings;
                wrong[index] = outlier;
                let bad: Completion = modeled_second_header(first, &owner, terminal, wrong)?;
                assert!(
                    matches!(
                        receiver.receive(bad, observed),
                        Err(PilotError::InternalState)
                    ),
                    "raw observation {index} escaped the attempt"
                );
                assert_eq!(receiver.next, 1);
                let issued: &RequestOwner =
                    receiver.issued.as_ref().ok_or(PilotError::InternalState)?;
                assert!(Arc::ptr_eq(&issued.identity, &owner.identity));
                assert_eq!(issued.registered_at, registration);
                let prior: &SeriesAttempt = &receiver.attempts[0];
                assert_eq!(prior.report().map(SlotReport::status), Some(Status::Header));
                assert!(
                    prior
                        .identity
                        .as_ref()
                        .is_some_and(|id| Arc::ptr_eq(id, &first.owner.identity))
                );
                assert_eq!(
                    prior.timing().map(SeriesAttemptTiming::terminal_at),
                    Some(first.report.terminal_at)
                );
                assert!(receiver.attempts[1..].iter().all(|attempt| {
                    matches!(&attempt.state, AttemptState::NotStarted(_))
                        && attempt.identity.is_none()
                }));
            }
        }
        let valid: Completion = modeled_second_header(first, &owner, terminal, readings)?;
        let replay: Completion = duplicate_header(&valid)?;
        receiver.receive(valid, observed)?;
        assert!(matches!(
            receiver.receive(replay, observed),
            Err(PilotError::InternalState)
        ));
        assert_eq!(receiver.next, 2);
        assert!(receiver.issued.is_none());
        let retained: &crate::TransportFacts = receiver.attempts[1]
            .report()
            .and_then(SlotReport::facts)
            .ok_or(PilotError::InternalState)?;
        assert!(Arc::ptr_eq(&retained.identity, &owner.identity));
        assert_eq!(
            [
                retained.send_before.mono,
                retained.send_before.mono_after,
                retained.send_after.mono,
                retained.send_after.mono_after,
                retained.read_return.mono,
                retained.read_return.mono_after,
                retained.processing,
            ],
            readings
        );
        assert_eq!(
            crate::measurement::application_elapsed_bounds(retained),
            expected
        );
    }
    Ok(())
}

/// Refuse one synthetic receiving-field substitution at a time, without mutation.
/// # Errors
/// Preserve absence of genuine header facts or checked profile construction.
/// # Panics
/// Require every independent owner/facts/report predicate and intact pending state.
fn receive_boundary_neighbors(
    receiver: &mut SeriesReceiver,
    completed: &Completion,
    observed: Control,
) -> Result<(), Box<dyn Error>> {
    assert_eq!(completed.report.status(), Status::Header);
    assert!(completed.report.facts().is_some());
    let declared = ExperimentalProfile::new(3_000_000_000, 4_500_000_000, 30_000_000_000);
    assert!(declared.is_ok(), "independently valid profile was refused");
    let declared = declared?;
    // Synthetic substitutions retain the actual owner and all other genuine
    // header fields. They are raw private guard inputs, not new acquisitions.
    for fault in 0..8 {
        let mut substituted = duplicate_header(completed)?;
        if fault == 5 {
            substituted.report.slot = 1;
        } else if fault == 6 {
            substituted.report.local = SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0));
        } else {
            let TerminalOutcome::Header { facts, .. } = &mut substituted.report.outcome else {
                return Err(PilotError::InternalState.into());
            };
            match fault {
                0 => facts.identity = Arc::new(()),
                1 => facts.run_context = context(),
                2 => facts.peer = SocketAddr::from((Ipv4Addr::UNSPECIFIED, facts.peer.port())),
                3 => facts.local = SocketAddr::from((Ipv4Addr::UNSPECIFIED, facts.local.port())),
                4 => facts.profile = Some(declared),
                _ => {
                    facts.processing = completed
                        .report
                        .terminal_at
                        .checked_add(Duration::from_nanos(1))
                        .ok_or(PilotError::DeadlineOverflow)?;
                }
            }
        }
        assert!(matches!(
            receiver.receive(substituted, observed),
            Err(PilotError::InternalState)
        ));
        assert_eq!(receiver.next, 0);
        assert!(
            receiver
                .issued
                .as_ref()
                .is_some_and(|issued| { Arc::ptr_eq(&issued.identity, &completed.owner.identity) })
        );
        assert!(receiver.attempts.iter().all(|attempt| {
            matches!(&attempt.state, AttemptState::NotStarted(_)) && attempt.identity.is_none()
        }));
    }
    Ok(())
}

/// A post-commit control cannot erase a genuine consumed header with unavailable arithmetic.
/// # Errors
/// Preserve actual registration/parser/setup and healthy transfer failures.
/// # Panics
/// Require irreversible header retirement, retained refusal and next-attempt stop.
#[test]
fn post_commit_control_preserves_header_and_measurement_refusal() -> Result<(), Box<dyn Error>> {
    let runtime = runtime()?;
    let (mut slot, staged, deadline) = runtime.block_on(staged_native_reply())?;
    let shared = Arc::clone(&slot.run_context);
    let destination = slot.peer;
    let snapshot = Control {
        stop: false,
        epoch: 0,
    };
    let (sender, mut control) = watch::channel(snapshot);
    let handle = ControlHandle { sender };
    let observed = publish_series_reply(&mut slot, &mut control, Ok(staged), deadline);
    assert!(slot.done());
    let mut receiver = unmanaged_receiver(shared, destination, None);
    product_ok(
        receiver.issue(RequestOwner::from_slot(0, &slot)),
        "valid original series owner issue was refused",
    )?;
    let owner = RequestOwner::from_slot(0, &slot);
    let completed = Completion {
        owner,
        report: slot.into_report(0)?,
    };
    receive_boundary_neighbors(&mut receiver, &completed, observed)?;
    header_attempt_neighbors(&completed, observed)?;
    handle.stop();
    // No new observation belongs between terminal commit and its private transfer.
    product_ok(
        receiver.receive(completed, observed),
        "valid original series completion was refused",
    )?;
    let current = latest(&mut control);
    let now = Instant::now();
    assert_eq!(series_end(current, now, now), Some(SeriesEnd::Stopped));
    let report = receiver.finish(SeriesEnd::Stopped, None);
    let first = report.attempts()[0]
        .report()
        .ok_or(PilotError::InternalState)?;
    assert_eq!(first.status(), Status::Header);
    assert_eq!(first.stop_position(), None);
    assert!(matches!(
        first
            .facts()
            .ok_or(PilotError::InternalState)?
            .measurement(),
        Err(crate::MeasurementRefusal::Unavailable)
    ));
    assert_eq!(
        report.attempts()[1].not_started_cause(),
        Some(SeriesNotStartedCause::Stopped)
    );
    assert_eq!(
        report.attempts()[2].not_started_cause(),
        Some(SeriesNotStartedCause::Stopped)
    );
    Ok(())
}

/// Independent exact deadline/control facts preserve precedence and total bounds.
/// # Errors
/// Preserve impossible checked deadline construction failures.
/// # Panics
/// Require inclusive expiration, request clipping and stop-before-stale precedence.
#[test]
fn deadlines_and_controls_do_not_reset_the_series_origin() -> Result<(), PilotError> {
    let origin = Instant::now();
    let total = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    assert_eq!(
        product_ok(
            request_deadline(origin, Duration::from_secs(1), total),
            "valid bounded request deadline was refused"
        )?,
        origin + Duration::from_secs(1)
    );
    assert_eq!(
        product_ok(
            request_deadline(
                origin + Duration::from_secs(1),
                Duration::from_secs(2),
                total
            ),
            "valid bounded request deadline was refused"
        )?,
        total
    );
    assert_eq!(
        series_end(
            Control {
                stop: false,
                epoch: 0
            },
            origin,
            total
        ),
        None
    );
    assert_eq!(
        series_end(
            Control {
                stop: false,
                epoch: 0
            },
            total,
            total
        ),
        Some(SeriesEnd::SeriesDeadline)
    );
    assert_eq!(
        series_end(
            Control {
                stop: false,
                epoch: 1
            },
            total,
            total
        ),
        Some(SeriesEnd::Stale)
    );
    assert_eq!(
        series_end(
            Control {
                stop: true,
                epoch: 1
            },
            total,
            total
        ),
        Some(SeriesEnd::Stopped)
    );
    Ok(())
}

/// Keep each cleanup cause independent of an otherwise nonfailure partial report.
/// # Errors
/// Preserve actual registered-owner construction or receiving failures.
/// # Panics
/// Require either single cleanup error to mark Failure, with all earlier rows intact.
fn cleanup_boundary_neighbors() -> Result<(), Box<dyn Error>> {
    for (stop_failed, invalidate_failed) in
        [(false, false), (true, false), (false, true), (true, true)]
    {
        let shared = context();
        let mut receiver = unmanaged_receiver(Arc::clone(&shared), peer(), None);
        let first = completion(0, shared)?;
        product_ok(
            receiver.issue(copy_owner(&first.owner)),
            "valid original series owner issue was refused",
        )?;
        product_ok(
            receiver.receive(
                first,
                Control {
                    stop: false,
                    epoch: 0,
                },
            ),
            "valid original series completion was refused",
        )?;
        let partial = receiver.finish(SeriesEnd::Stopped, None);
        let report = reconcile_cleanup(
            partial,
            if stop_failed {
                Err(PilotError::ControlTask)
            } else {
                Ok(())
            },
            if invalidate_failed {
                Err(PilotError::GenerationExhausted)
            } else {
                Ok(())
            },
        );
        assert_eq!(
            report.end(),
            if stop_failed || invalidate_failed {
                SeriesEnd::Failure
            } else {
                SeriesEnd::Stopped
            }
        );
        assert_eq!(report.collection_end(), SeriesEnd::Stopped);
        assert!(report.primary_failure().is_none());
        assert_eq!(
            report.stop_cleanup_failure().map(FailureSummary::code),
            stop_failed.then_some("control_task")
        );
        assert_eq!(
            report
                .invalidate_cleanup_failure()
                .map(FailureSummary::code),
            invalidate_failed.then_some("generation_exhausted")
        );
        assert_eq!(
            report.attempts()[0].report().map(SlotReport::status),
            Some(Status::Timeout)
        );
        for later in &report.attempts()[1..] {
            assert_eq!(
                later.not_started_cause(),
                Some(SeriesNotStartedCause::Stopped)
            );
        }
    }
    Ok(())
}

/// Stop during the first request with two future timers and a quiet peer.
/// # Errors
/// Preserve socket, plan and deadline construction failures.
/// # Panics
/// Require the stopped attempt, two unissued positions and both jobs retired.
fn check_series_timer_retirement(runtime: &tokio::runtime::Runtime) -> Result<(), Box<dyn Error>> {
    let quiet: crate::StdSocket = crate::StdSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    let limit: Duration = Duration::from_secs(2);
    let config: SeriesConfig = SeriesConfig::new(quiet.local_addr()?, limit, limit)?;
    let (prepared, control): (PreparedSeries, ControlHandle) = prepare_series(&config)?;
    let shared: Arc<RunClockContext> = context();
    let deadline: Instant = shared
        .origin
        .checked_add(limit)
        .ok_or(PilotError::DeadlineOverflow)?;
    let timer: Instant = shared
        .origin
        .checked_add(MAX_TIMEOUT)
        .ok_or(PilotError::DeadlineOverflow)?;
    let receiver: SeriesReceiver = unmanaged_receiver(shared, config.peer, None);
    let report: SeriesReport = crate::processing_guard_tests::stop_with_both_timers(
        runtime,
        &control,
        run_series_owned(prepared, receiver, deadline, Some(timer), Some(timer)),
    );
    assert_eq!(report.end(), SeriesEnd::Stopped);
    assert_eq!(report.collection_end(), SeriesEnd::Stopped);
    assert!(report.primary_failure().is_none());
    assert!(report.stop_cleanup_failure().is_none());
    assert!(report.invalidate_cleanup_failure().is_none());
    let [first, second, third] = report.attempts();
    assert_eq!(
        first.report().map(SlotReport::status),
        Some(Status::Stopped)
    );
    for later in [second, third] {
        assert_eq!(
            later.not_started_cause(),
            Some(SeriesNotStartedCause::Stopped)
        );
    }
    Ok(())
}

/// Cleanup failures retain all earlier records and every independently typed cause.
/// # Errors
/// Preserve actual fixture and healthy receiving failures.
/// # Panics
/// Require primary/stop/invalidation coexistence and reject fake complete reports.
#[test]
fn partial_report_preserves_primary_and_both_cleanup_causes() -> Result<(), Box<dyn Error>> {
    let runtime = runtime()?;
    check_series_timer_retirement(&runtime)?;
    let _entered = runtime.enter();
    let shared = context();
    let mut receiver = unmanaged_receiver(Arc::clone(&shared), peer(), None);
    let first = completion(0, shared)?;
    product_ok(
        receiver.issue(copy_owner(&first.owner)),
        "valid original series owner issue was refused",
    )?;
    product_ok(
        receiver.receive(
            first,
            Control {
                stop: false,
                epoch: 0,
            },
        ),
        "valid original series completion was refused",
    )?;
    let partial = receiver.finish(SeriesEnd::Stale, Some(PilotError::WireSetup));
    let report = reconcile_cleanup(
        partial,
        Err(PilotError::ControlTask),
        Err(PilotError::GenerationExhausted),
    );
    let reversed: Instant = report
        .origin()
        .checked_sub(Duration::from_nanos(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let report: SeriesReport = report.complete_at(reversed);
    assert_eq!(report.checked_done_elapsed_ns(), None);
    assert_eq!(report.end(), SeriesEnd::Failure);
    assert_eq!(report.collection_end(), SeriesEnd::Failure);
    assert!(report.primary_failure().is_some());
    assert!(report.stop_cleanup_failure().is_some());
    assert!(report.invalidate_cleanup_failure().is_some());
    assert_eq!(
        report
            .primary_failure()
            .ok_or(PilotError::InternalState)?
            .code(),
        "wire_setup"
    );
    assert_eq!(
        report
            .stop_cleanup_failure()
            .ok_or(PilotError::InternalState)?
            .code(),
        "control_task"
    );
    assert_eq!(
        report
            .invalidate_cleanup_failure()
            .ok_or(PilotError::InternalState)?
            .code(),
        "generation_exhausted"
    );
    assert!(report.attempts()[0].report().is_some());
    for attempt in &report.attempts()[1..] {
        assert_eq!(
            attempt.not_started_cause(),
            Some(SeriesNotStartedCause::PrimaryFailure)
        );
    }
    let invalid = unmanaged_receiver(context(), peer(), None).finish(SeriesEnd::Completed, None);
    assert_eq!(invalid.end(), SeriesEnd::Failure);
    assert_eq!(invalid.collection_end(), SeriesEnd::Failure);
    assert!(invalid.primary_failure().is_some());
    assert_eq!(
        invalid
            .primary_failure()
            .ok_or(PilotError::InternalState)?
            .code(),
        "internal_state"
    );
    let healthy = reconcile_cleanup(invalid, Ok(()), Ok(()));
    assert!(healthy.stop_cleanup_failure().is_none());
    assert!(healthy.invalidate_cleanup_failure().is_none());
    assert!(healthy.primary_failure().is_some());
    assert_eq!(
        healthy
            .primary_failure()
            .ok_or(PilotError::InternalState)?
            .code(),
        "internal_state"
    );

    cleanup_boundary_neighbors()?;
    Ok(())
}

/// Assert fixed redaction without rendering either payload on a failing assertion.
/// # Panics
/// Report only fixed text if any Debug implementation exposes additional content.
fn assert_fixed_redaction(actual: &str, expected: &str) {
    assert!(
        actual == expected,
        "fixed acquisition redaction output changed"
    );
}

/// Four new Debug implementations keep exact fixed text despite retained facts/tokens.
/// # Errors
/// Preserve actual acquisition and healthy construction/publication failures.
/// # Panics
/// Fixed assertion messages never include token, packet, endpoint or captured payloads.
#[test]
fn all_series_debug_outputs_are_exact_fixed_redactions() -> Result<(), Box<dyn Error>> {
    let runtime = runtime()?;
    let (mut slot, staged, deadline) = runtime.block_on(staged_native_reply())?;
    let config = product_ok(
        SeriesConfig::new(slot.peer, Duration::from_secs(1), Duration::from_secs(2)),
        "valid bounded series configuration was refused",
    )?;
    let (prepared, handle) = product_ok(
        prepare_series_with_entropy(&config, |entropy| {
            for (position, token) in entropy.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                *token = [u8::try_from(position + 1).map_err(|_| PilotError::InternalState)?; 8];
            }
            Ok(())
        }),
        "known valid distinct debug preparation tokens were refused",
    )?;
    assert_fixed_redaction(&format!("{config:?}"), "SeriesConfig { .. }");
    assert_fixed_redaction(&format!("{prepared:?}"), "PreparedSeries { .. }");
    let mut receiver = unmanaged_receiver(Arc::clone(&slot.run_context), slot.peer, None);
    let (sender, mut control) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let checkpoint = publish_series_reply(&mut slot, &mut control, Ok(staged), deadline);
    product_ok(
        receiver.issue(RequestOwner::from_slot(0, &slot)),
        "valid original series owner issue was refused",
    )?;
    let owner = RequestOwner::from_slot(0, &slot);
    product_ok(
        receiver.receive(
            Completion {
                owner,
                report: slot.into_report(0)?,
            },
            checkpoint,
        ),
        "valid original series completion was refused",
    )?;
    let report = receiver.finish(SeriesEnd::Stopped, None);
    assert_fixed_redaction(
        &format!("{:?}", report.attempts()[0]),
        "SeriesAttempt { .. }",
    );
    assert_fixed_redaction(&format!("{report:?}"), "SeriesReport { .. }");
    drop((sender, handle, prepared));
    Ok(())
}

/// Read-cap checks model prior counters; only the new queued datagram is native evidence.
/// # Errors
/// Preserve actual queueing, driver and post-driver observation failures.
/// # Panics
/// Require exact timing for the 64th selected read while a queued 65th remains
/// unconsumed and contributes no timing.
#[test]
fn single_slot_driver_enforces_receive_cap_with_valid_boundary_neighbor()
-> Result<(), Box<dyn Error>> {
    if series_process::parent_or_child(
        "series::tests::single_slot_driver_enforces_receive_cap_with_valid_boundary_neighbor",
    )? {
        return Ok(());
    }
    let runtime = runtime()?;
    runtime.block_on(async {
        let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
        let (mut neighbor, deadline) = queued_native_reply().await?;
        // Modeled prior history: these assignments are not 63 observed kernel reads.
        neighbor.received = 63;
        neighbor.rejected = 63;
        let (_sender, mut control) = watch::channel(Control {
            stop: false,
            epoch: 0,
        });
        let (neighbor, _) = run_request(neighbor, &mut control, deadline, limits).await;
        assert_eq!(neighbor.received, 64);
        assert_eq!(neighbor.rejected, 63);
        assert_eq!(
            neighbor
                .terminal()
                .ok_or(PilotError::InternalState)?
                .status(),
            Status::Header
        );
        let report: SlotReport = neighbor.into_report(0)?;
        let read: SoftwareClock = report
            .facts()
            .ok_or(PilotError::InternalState)?
            .read_return();
        let timing: crate::CorrelatedResponseTiming = report
            .first_correlated_response_timing()
            .ok_or(PilotError::InternalState)?;
        assert_eq!(timing.capture(), [read.mono, read.mono_after]);
        assert_eq!(timing.cutoff(), deadline);

        let (mut capped, _) = queued_native_reply().await?;
        // Modeled exhausted history: no claim of 64 prior real receives is made.
        capped.received = 64;
        capped.rejected = 64;
        let deadline = Instant::now()
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        let (_sender, mut control) = watch::channel(Control {
            stop: false,
            epoch: 0,
        });
        let (capped, _) = run_request(capped, &mut control, deadline, limits).await;
        assert_eq!(capped.received, 64);
        assert_eq!(capped.rejected, 64);
        assert_eq!(
            capped.terminal().ok_or(PilotError::InternalState)?.status(),
            Status::Budget
        );
        let mut bytes = [0; RECEIVE_BYTES];
        // This observer's read is after the driver returned, outside product counters.
        let (length, _) = capped.socket.try_recv_from(&mut bytes)?;
        assert_eq!(length, PACKET_BYTES);
        assert!(capped.terminal().and_then(TerminalOutcome::facts).is_none());
        let report: SlotReport = capped.into_report(0)?;
        assert!(report.first_correlated_response_timing().is_none());
        Ok::<(), Box<dyn Error>>(())
    })
}

/// Keep the original managed reply while another real datagram is ready.
/// # Errors
/// Preserve native queueing, policy custody and original driver failures.
/// # Panics
/// Fail if the driver reads again while retaining the first selected reply.
#[test]
fn managed_serial_reply_preserves_queued_second_datagram() -> Result<(), Box<dyn Error>> {
    use std::{
        future::Future,
        sync::atomic::{AtomicBool, Ordering},
        task::{Context, Waker},
    };

    runtime()?.block_on(async {
        let authority = crate::source_policy::isolated_authority(crate::SourcePolicyLimits::new(
            1,
            1,
            Duration::from_millis(1),
            Duration::from_millis(4),
        )?)?;
        let source = authority.source(0)?;
        let PendingNativeReply {
            mut slot,
            mut control,
            handle,
            deadline,
            peer,
            reply,
        } = pending_native_reply(Some(&source), None, |_| Ok(())).await?;
        let binding = source.bind(slot.peer)?;
        let destination: SocketAddr = slot.local;
        let peer_address: SocketAddr = peer.local_addr()?;
        // The duplicated descriptor only observes the original kernel queue with
        // MSG_PEEK and never consumes a packet or runs any product receive.
        let original = slot.socket.into_std()?;
        let queue_observer = original.try_clone()?;
        slot.socket = tokio::net::UdpSocket::from_std(original)?;

        let selected = Arc::new(AtomicBool::new(false));
        slot.test_final_guard_observer = Some(TestFinalGuardObserver {
            callback: Arc::new({
                let selected = Arc::clone(&selected);
                move |event, _control| {
                    if matches!(event, TestFinalGuardEvent::ReplyAfter) {
                        assert!(!selected.swap(true, Ordering::SeqCst));
                    }
                }
            }),
            handle,
        });

        let code: u32 = u32::from_be_bytes(*b"DENY");
        let mut first: [u8; PACKET_BYTES] = reply;
        first[1] = 0;
        first[12..16].copy_from_slice(&code.to_be_bytes());
        assert_eq!(peer.send_to(&first, destination)?, PACKET_BYTES);
        tokio::time::timeout_at(TokioInstant::from_std(deadline), slot.socket.readable()).await??;
        let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
        let mut request = std::pin::pin!(run_request(slot, &mut control, deadline, limits));
        crate::source_policy::fixture_while_locked(&binding, || -> Result<(), Box<dyn Error>> {
            let mut context = Context::from_waker(Waker::noop());
            assert!(request.as_mut().poll(&mut context).is_pending());
            assert!(selected.load(Ordering::SeqCst), "first final guard was not reached");

            assert_eq!(peer.send_to(&reply, destination)?, PACKET_BYTES);
            let mut queued: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
            assert_eq!(queue_observer.peek_from(&mut queued)?, (PACKET_BYTES, peer_address));
            assert!(queued[..PACKET_BYTES] == reply, "second datagram was not queued");
            assert!(request.as_mut().poll(&mut context).is_pending());
            Ok(())
        })??;

        let (slot, state) =
            tokio::time::timeout_at(TokioInstant::from_std(deadline), request).await?;
        assert!(!state.stop && state.epoch == 0);
        assert_eq!(slot.send_attempts, 1);
        assert_eq!((slot.received, slot.rejected), (1, 0));
        assert!(matches!(slot.terminal(), Some(TerminalOutcome::Control { code: actual }) if *actual == code));

        let mut untouched: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
        let observed = tokio::time::timeout_at(
            TokioInstant::from_std(deadline),
            slot.socket.recv_from(&mut untouched),
        )
        .await??;
        assert_eq!(observed, (PACKET_BYTES, peer_address));
        assert!(untouched[..PACKET_BYTES] == reply, "driver changed the queued datagram");
        Ok(())
    })
}

/// Reply to exactly one newly observed kernel query through a separately owned peer.
/// # Errors
/// Preserve bounded actual receive/send errors; never print opaque query bytes.
/// # Panics
/// Require the independently observed query to have the exact protocol length.
async fn reply_once(remote: &tokio::net::UdpSocket) -> Result<(), Box<dyn Error>> {
    let mut query = [0; 49];
    let (length, source) =
        tokio::time::timeout(Duration::from_secs(2), remote.recv_from(&mut query)).await??;
    assert_eq!(length, 48, "peer observed a non-header query length");
    let mut reply = [0; PACKET_BYTES];
    reply[0] = 0x24;
    reply[1] = 2;
    reply[24..32].copy_from_slice(&query[40..48]);
    reply[32..40].copy_from_slice(&1_u64.to_be_bytes());
    reply[40..48].copy_from_slice(&2_u64.to_be_bytes());
    if remote.send_to(&reply, source).await? != PACKET_BYTES {
        return Err(PilotError::InternalState.into());
    }
    Ok(())
}

/// Require no additional queued query after the product driver has returned.
/// # Errors
/// Preserve unexpected native observation failures for incomplete classification.
/// # Panics
/// Report only fixed text; opaque packet contents never enter assertion output.
fn assert_no_extra_query(remote: &tokio::net::UdpSocket) -> std::io::Result<()> {
    let mut bytes = [0; 49];
    let observed = remote.try_recv_from(&mut bytes);
    assert!(observed.is_err(), "unexpected extra acquisition query");
    match observed {
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Ok(()),
        other => other.map(|_| ()),
    }
}

/// Exercise the actual driver with modeled prior send-attempt state and fresh I/O.
/// # Errors
/// Preserve actual peer/request setup, response and driver prerequisites.
/// # Panics
/// Require one new send at modeled63 and zero new sends at modeled64.
async fn send_cap_case(prior: u16) -> Result<(), Box<dyn Error>> {
    let remote = tokio::net::UdpSocket::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))).await?;
    let mut packet = [0; PACKET_BYTES];
    packet[0] = 0x23;
    packet[40..48].copy_from_slice(&[19; 8]);
    let destination = remote.local_addr()?;
    let request = prepare_slot(destination, packet);
    assert!(
        !matches!(&request, Err(PilotError::InvalidPeer)),
        "bound loopback send-cap preparation rejected its local endpoint"
    );
    let request = request?;
    let mut slot = LiveSlot::from_prepared(request, context())?;
    // Prior attempts are modeled, not claimed to be actual failed native sends.
    slot.send_attempts = prior;
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let (_sender, mut control) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let slot = if prior == 63 {
        let ((slot, _), response) = tokio::join!(
            run_request(slot, &mut control, deadline, limits),
            reply_once(&remote)
        );
        response?;
        assert_eq!(
            slot.terminal().ok_or(PilotError::InternalState)?.status(),
            Status::Header
        );
        assert!(slot.sent(), "valid boundary query was not sent");
        slot
    } else {
        let (slot, _) = run_request(slot, &mut control, deadline, limits).await;
        assert_eq!(
            slot.terminal().ok_or(PilotError::InternalState)?.status(),
            Status::Budget
        );
        assert!(
            !slot.sent(),
            "exhausted send budget performed a native query send"
        );
        slot
    };
    assert_eq!(slot.send_attempts, 64);
    assert_no_extra_query(&remote)?;
    Ok(())
}

/// Actual single-slot driver respects the last legal native send-attempt boundary.
/// # Errors
/// Preserve actual fixture/native failures.
/// # Panics
/// Require valid modeled63/new64 success and modeled64/no65 refusal.
#[test]
fn single_slot_driver_enforces_send_cap_with_valid_boundary_neighbor() -> Result<(), Box<dyn Error>>
{
    if series_process::parent_or_child(
        "series::tests::single_slot_driver_enforces_send_cap_with_valid_boundary_neighbor",
    )? {
        return Ok(());
    }
    let runtime = runtime()?;
    // This separate peer/socket proves the send primitive's positive prerequisite;
    // it is dropped before either modeled driver case and is not a series row.
    drop(runtime.block_on(queued_native_reply())?);
    runtime.block_on(send_cap_case(63))?;
    runtime.block_on(send_cap_case(64))
}

/// A genuine already-selected datagram is charged after retirement without publication.
/// # Errors
/// Preserve actual selected-read/fixture failures.
/// # Panics
/// Require one actual charge in each case and the exact earlier capture beside
/// both ordinary header publication and retirement without publication.
#[test]
fn selected_native_datagram_after_retirement_is_charged_without_publication()
-> Result<(), Box<dyn Error>> {
    let runtime = runtime()?;
    for (retired, capture_after_terminal, wrong_origin) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let SelectedReply {
            mut slot,
            mut selected,
            buffer,
            deadline,
        }: SelectedReply = runtime.block_on(select_native_reply(None, wrong_origin))?;
        let (sender, mut control): (watch::Sender<Control>, watch::Receiver<Control>) =
            watch::channel(Control {
                stop: false,
                epoch: 0,
            });
        let handle: ControlHandle = ControlHandle { sender };
        if retired {
            handle.stop();
        }
        let state: Control = *control.borrow_and_update();
        refresh_slot(&mut slot, state, Instant::now(), deadline);
        if capture_after_terminal {
            let post_terminal: Instant = slot
                .terminal_at
                .and_then(|at: Instant| at.checked_add(Duration::from_nanos(1)))
                .ok_or(PilotError::InternalState)?;
            let utc: std::time::SystemTime = selected.read.software().utc;
            selected.read = ApplicationClockCapture::software_only(SoftwareClock {
                mono: post_terminal,
                utc,
                mono_after: post_terminal,
            });
        }
        let raw_read: SoftwareClock = selected.read.software();
        let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
        let observed = handle_series_read(
            &mut slot,
            &mut control,
            selected,
            &buffer,
            limits,
            deadline,
            state,
        );
        assert_eq!(slot.received, 1);
        assert_eq!(observed.stop, retired);
        if retired {
            assert_eq!(slot.rejected, 1);
            assert_eq!(
                slot.terminal().ok_or(PilotError::InternalState)?.status(),
                Status::Stopped
            );
            assert!(slot.terminal().and_then(TerminalOutcome::facts).is_none());
            assert!(slot.last_rejection.is_none());
        } else {
            assert_eq!(slot.rejected, 0);
            assert_eq!(
                slot.terminal().ok_or(PilotError::InternalState)?.status(),
                Status::Header
            );
        }
        let report: SlotReport = slot.into_report(0)?;
        let response: Option<crate::CorrelatedResponseTiming> =
            report.first_correlated_response_timing();
        let expected_response: Option<([Instant; 2], Instant)> = (!capture_after_terminal
            && !wrong_origin)
            .then_some(([raw_read.mono, raw_read.mono_after], deadline));
        assert_eq!(
            response.map(|timing| (timing.capture(), timing.cutoff())),
            expected_response
        );
    }
    runtime.block_on(modeled_read_boundary_neighbors())?;
    Ok(())
}

/// Supply explicitly modeled raw receive classifications with a genuine buffer origin.
/// # Errors
/// Preserve actual fixture send/read errors before introducing the modeled input.
/// # Panics
/// Require bounded charge/rejection without publishing any refused prefix.
async fn modeled_read_boundary_neighbors() -> Result<(), Box<dyn Error>> {
    // Keep the genuine selected datagram and original buffer as the fixture
    // origin, then explicitly model a malformed length or platform classification
    // at this private handler boundary. No kernel result or Windows run is claimed.
    for modeled_length in [Some(49), Some(50), Some(usize::MAX), None] {
        let SelectedReply {
            mut slot,
            mut selected,
            buffer,
            deadline,
        } = selected_native_reply().await?;
        selected.result = match modeled_length {
            Some(length) => NativeReadOutcome::Datagram {
                length,
                source: slot.peer,
            },
            None => classify_read_result(
                NativeDatagramPlatform::Windows,
                Err(std::io::Error::from_raw_os_error(10040)),
            ),
        };
        // Three prior consumed/rejected datagrams are modeled, not observed.
        // Starting above zero distinguishes both subtraction and multiplication.
        slot.received = 3;
        slot.rejected = 3;
        let state = Control {
            stop: false,
            epoch: 0,
        };
        let (sender, mut control) = watch::channel(state);
        let limits = FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
        let observed = handle_series_read(
            &mut slot,
            &mut control,
            selected,
            &buffer,
            limits,
            deadline,
            state,
        );
        if Instant::now() >= deadline {
            return Err(std::io::Error::other("modeled receive fixture deadline elapsed").into());
        }
        assert_eq!(slot.received, 4);
        assert_eq!(slot.rejected, 4);
        assert_eq!(slot.last_rejection, Some(Rejection::Length));
        assert!(
            !slot.done(),
            "refused prefix unexpectedly published a terminal result"
        );
        assert!(!observed.stop && observed.epoch == 0);
        drop(sender);
    }
    Ok(())
}

/// Deterministic preparation failures never retry or publish failed entropy bytes.
/// # Errors
/// Preserve valid fixture preparation/runtime setup failures.
/// # Panics
/// Require one failing provider call and zero entropy calls inside an entered runtime.
#[test]
fn entropy_failure_and_entered_runtime_precede_all_acquisition_work() -> Result<(), Box<dyn Error>>
{
    let remote = crate::StdSocket::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
    remote.set_nonblocking(true)?;
    let config = product_ok(
        SeriesConfig::new(
            remote.local_addr()?,
            Duration::from_millis(100),
            Duration::from_secs(1),
        ),
        "valid bounded series configuration was refused",
    )?;
    let calls = std::cell::Cell::new(0);
    let failed = prepare_series_with_entropy(&config, |entropy| {
        calls.set(calls.get() + 1);
        entropy.fill(91);
        Err(PilotError::Entropy)
    });
    assert!(matches!(failed, Err(PilotError::Entropy)));
    assert_eq!(calls.get(), 1);
    let (prepared, handle) = product_ok(
        prepare_series_with_entropy(&config, |entropy| {
            *entropy = [
                1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3,
            ];
            Ok(())
        }),
        "known valid distinct entropy control tokens were refused",
    )?;
    let runtime = runtime()?;
    let entered = runtime.enter();
    calls.set(0);
    assert!(matches!(
        prepare_series_with_entropy(&config, |_| {
            calls.set(calls.get() + 1);
            Err(PilotError::Entropy)
        }),
        Err(PilotError::EnteredRuntime)
    ));
    assert_eq!(calls.get(), 0);
    let schedule = ControlSchedule::new(None, None)?;
    assert!(matches!(
        execute_series(prepared, &schedule),
        Err(PilotError::EnteredRuntime)
    ));
    let mut bytes = [0; RECEIVE_BYTES];
    assert!(
        matches!(remote.recv_from(&mut bytes), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock),
        "entered-runtime rejection unexpectedly sent a query"
    );
    drop((entered, handle));
    Ok(())
}

/// Inject one second setup failure after the actual first native completion.
/// Injected causes establish propagation/retention, not an OS/provider fault observation.
/// # Errors
/// Preserve real first acquisition, peer and checked preparation failures.
/// # Panics
/// Require the first record intact, the exact primary cause and no later send.
async fn setup_failure_case(
    cause: PilotError,
    prepared: PreparedSeries,
    handle: ControlHandle,
    remote: crate::StdSocket,
) -> Result<(), Box<dyn Error>> {
    let remote = tokio::net::UdpSocket::from_std(remote)?;
    let destination = prepared.peer;
    let origin = Instant::now();
    let receiver = unmanaged_receiver(Arc::new(RunClockContext { origin }), destination, None);
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut calls = 0;
    let mut setup = |request| {
        calls += 1;
        if calls == 2 {
            Err(cause)
        } else {
            setup_request(request)
        }
    };
    let mut observe_checkpoint = |_, _| {};
    let (report, response) = tokio::join!(
        run_series(
            prepared,
            receiver,
            deadline,
            &mut setup,
            &mut observe_checkpoint
        ),
        reply_once(&remote)
    );
    response?;
    assert_eq!(calls, 2);
    assert_eq!(report.end(), SeriesEnd::Failure);
    let primary = report.primary_failure();
    assert!(
        primary.is_some(),
        "injected setup failure lost its primary cause"
    );
    assert_eq!(
        primary.ok_or(PilotError::InternalState)?.code(),
        cause.as_str()
    );
    let native = report
        .primary_failure()
        .and_then(FailureSummary::native_cause);
    assert!(
        native.is_some(),
        "injected setup failure lost its native cause"
    );
    assert_eq!(
        native.ok_or(PilotError::InternalState)?.kind(),
        std::io::ErrorKind::PermissionDenied
    );
    let first = report.attempts()[0].report();
    assert!(
        first.is_some(),
        "later setup failure lost the first completed report"
    );
    let first = first.ok_or(PilotError::InternalState)?;
    assert_eq!(first.status(), Status::Header);
    let facts = first.facts();
    assert!(
        facts.is_some(),
        "first completed header lost its acquisition facts"
    );
    assert!(matches!(
        facts.ok_or(PilotError::InternalState)?.measurement(),
        Err(crate::MeasurementRefusal::Unavailable)
    ));
    for later in &report.attempts()[1..] {
        assert_eq!(
            later.not_started_cause(),
            Some(SeriesNotStartedCause::PrimaryFailure)
        );
    }
    assert_no_extra_query(&remote)?;
    drop(handle);
    Ok(())
}

/// Bound native fixture operations and the external checkpoint handshake.
const CHECKPOINT_WAIT: Duration = Duration::from_secs(2);

/// External control requests have no access to the series receiver or its records.
#[derive(Clone, Copy)]
enum CheckpointAction {
    /// Latch a stop through the actual public control handle.
    Stop,
    /// Advance the aggregate generation through the actual public control handle.
    Invalidate,
}

/// One genuinely observed query; opaque nonce bytes have no debug formatter.
struct CheckpointQuery {
    /// Independently observed correlation token from the actual query.
    nonce: [u8; 8],
    /// Actual client endpoint reported by the independently owned peer socket.
    client: SocketAddr,
}

/// Bounded observations returned only after the peer/control worker is joined.
struct CheckpointObservations {
    /// Actual independently owned destination configured for this finite series.
    endpoint: SocketAddr,
    /// At most three actual transmitted queries, in their observed order.
    queries: Vec<CheckpointQuery>,
    /// Actual hook time, absent when the application returns before that boundary.
    boundary: Option<Instant>,
}

/// Finite callback state; it can notify but cannot select or mutate a summary.
struct CheckpointHook {
    /// Exactly one final-request boundary selected by the independent case.
    phase: SeriesCheckpointPhase,
    /// Bounded one-shot delivery to the independently running control worker.
    entered: std::sync::mpsc::SyncSender<Instant>,
    /// Bounded acknowledgement after the actual public control call has returned.
    acknowledged: std::sync::mpsc::Receiver<()>,
    /// Original callback observation, retained without refreshing acquired facts.
    boundary: Option<Instant>,
    /// Handshake errors remain fixture failures rather than product conclusions.
    failure: Option<std::io::Error>,
}

impl CheckpointHook {
    /// Notify exactly the selected final boundary, then await bounded publication.
    /// Preserve errors for propagation after application return and worker join.
    fn observe(&mut self, index: u8, phase: SeriesCheckpointPhase) {
        if index != 2 || phase != self.phase {
            return;
        }
        if self.boundary.is_some() {
            self.failure = Some(std::io::Error::other(
                "duplicate final checkpoint notification",
            ));
            return;
        }
        let now = Instant::now();
        self.boundary = Some(now);
        self.failure = self.entered.send(now).map_err(std::io::Error::other).err();
        if self.failure.is_none() {
            self.failure = self
                .acknowledged
                .recv_timeout(CHECKPOINT_WAIT)
                .map_err(std::io::Error::other)
                .err();
        }
    }
}

/// Record a bounded independent semantic failure without exposing packet contents.
/// # Errors
/// Return the fixed fact when its independently expected condition fails.
fn checkpoint_fact(condition: bool, fact: &'static str) -> std::io::Result<()> {
    if condition {
        Ok(())
    } else {
        series_process::semantic_check_failed(fact);
        Err(std::io::Error::other(fact))
    }
}

/// Only closed pure product refusals can explain a known admitted checkpoint plan.
/// Native-bearing, task, entropy and opaque/unknown summaries remain uncredited.
fn checkpoint_has_uncredited_failure(cause: FailureSummary) -> bool {
    cause.native_cause().is_some()
        || !matches!(
            cause.code(),
            "invalid_peer"
                | "duplicate_peer"
                | "invalid_timeout"
                | "zero_random_token"
                | "duplicate_random_token"
                | "duplicate_local_address"
                | "deadline_overflow"
                | "generation_exhausted"
                | "internal_state"
                | "wire_setup"
                | "entered_runtime"
        )
}

/// Expose real driver/native context before any semantic completion assertion.
/// # Errors
/// Keep native/unknown primary, cleanup and slot I/O failures raw and uncredited.
fn checkpoint_native_context(report: &SeriesReport) -> std::io::Result<()> {
    let uncredited = [
        report.primary_failure(),
        report.stop_cleanup_failure(),
        report.invalidate_cleanup_failure(),
    ]
    .into_iter()
    .flatten()
    .any(checkpoint_has_uncredited_failure);
    let slot_io = report.attempts().iter().any(|attempt| {
        attempt
            .report()
            .is_some_and(|record| record.status() == Status::Io || record.io_cause().is_some())
    });
    if uncredited || slot_io {
        return Err(std::io::Error::other(
            "checkpoint driver retained native or unclassified failure context",
        ));
    }
    Ok(())
}

/// Pure typed-error controls distinguish product refusals from native context.
/// No report, socket, operation or contradictory-clock observation is fabricated.
/// # Panics
/// Keep admitted-input product faults visible and all native/unknown causes uncredited.
#[test]
fn checkpoint_failure_taxonomy_keeps_native_context_uncredited() {
    for error in [
        PilotError::InvalidPeer,
        PilotError::DuplicatePeer,
        PilotError::InvalidTimeout,
        PilotError::ZeroToken,
        PilotError::DuplicateToken,
        PilotError::DuplicateLocalAddress,
        PilotError::DeadlineOverflow,
        PilotError::GenerationExhausted,
        PilotError::InternalState,
        PilotError::WireSetup,
        PilotError::EnteredRuntime,
    ] {
        assert!(!checkpoint_has_uncredited_failure(FailureSummary::capture(
            error
        )));
    }
    let native = IoCause::capture(&std::io::Error::from(std::io::ErrorKind::ConnectionReset));
    for error in [
        PilotError::Bind(native),
        PilotError::Nonblocking(native),
        PilotError::LocalAddress(native),
        PilotError::Registration(native),
        PilotError::RuntimeBuild(native),
        PilotError::Entropy,
        PilotError::ControlTask,
        PilotError::ControlCleanup {
            primary: Some(FailureSummary::capture(PilotError::InternalState)),
            stop: None,
            invalidate: None,
        },
    ] {
        assert!(checkpoint_has_uncredited_failure(FailureSummary::capture(
            error
        )));
    }
}

/// Reply to at most three actual requests with independently fixed peer facts.
/// Retain an observed partial trace only after confirmed application return.
/// # Errors
/// Preserve native errors and reject changed length, nonce, mode or endpoint facts.
fn checkpoint_queries(
    peer: &crate::StdSocket,
    returned: &std::sync::mpsc::Receiver<()>,
) -> std::io::Result<Vec<CheckpointQuery>> {
    let mut queries: Vec<CheckpointQuery> = Vec::with_capacity(3);
    for index in 0..3 {
        let mut packet = [0; 49];
        let (length, client) = match peer.recv_from(&mut packet) {
            Ok(query) => query,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) && returned.try_recv().is_ok() =>
            {
                return Ok(queries);
            }
            Err(error) => return Err(error),
        };
        checkpoint_fact(length == 48, "checkpoint peer observed a non-header query")?;
        checkpoint_fact(
            packet[0] == 0x23 && packet[1..40].iter().all(|byte| *byte == 0),
            "checkpoint peer observed an undeclared query payload",
        )?;
        checkpoint_fact(
            client.ip().is_loopback() && client.port() != 0,
            "checkpoint query lost its real loopback endpoint",
        )?;
        let mut nonce = [0; 8];
        nonce.copy_from_slice(&packet[40..48]);
        checkpoint_fact(
            nonce.iter().any(|byte| *byte != 0) && queries.iter().all(|prior| prior.nonce != nonce),
            "checkpoint query reused or omitted its actual nonce",
        )?;
        let index_bits = u64::try_from(index).map_err(std::io::Error::other)?;
        let second = 4_000_000_000 + index_bits;
        let mut reply = [0; 48];
        reply[0] = 0x24;
        reply[1] = 2;
        reply[24..32].copy_from_slice(&nonce);
        reply[32..40].copy_from_slice(&((second << 32) | 0x4000_0000).to_be_bytes());
        reply[40..48].copy_from_slice(&((second << 32) | 0x6000_0000).to_be_bytes());
        if peer.send_to(&reply, client)? != 48 {
            return Err(std::io::Error::other(
                "checkpoint peer produced a short native response",
            ));
        }
        queries.push(CheckpointQuery { nonce, client });
    }
    Ok(queries)
}

/// Own all native replies, external publication and post-return send observation.
/// # Errors
/// Preserve bounded native/channel/control failures; reject an actual fourth query.
fn serve_checkpoint(
    peer: &crate::StdSocket,
    control: &ControlHandle,
    action: CheckpointAction,
    entered: &std::sync::mpsc::Receiver<Instant>,
    acknowledged: &std::sync::mpsc::SyncSender<()>,
    returned: &std::sync::mpsc::Receiver<()>,
) -> std::io::Result<CheckpointObservations> {
    let endpoint = peer.local_addr()?;
    let queries = checkpoint_queries(peer, returned)?;
    if queries.len() != 3 {
        return Ok(CheckpointObservations {
            endpoint,
            queries,
            boundary: None,
        });
    }
    let boundary = entered
        .recv_timeout(CHECKPOINT_WAIT)
        .map_err(std::io::Error::other)?;
    match action {
        CheckpointAction::Stop => control.stop(),
        CheckpointAction::Invalidate => {
            let invalidation = control.invalidate();
            checkpoint_fact(
                invalidation.is_ok(),
                "first external checkpoint invalidation was refused",
            )?;
            invalidation.map_err(std::io::Error::other)?;
        }
    }
    acknowledged.send(()).map_err(std::io::Error::other)?;
    returned
        .recv_timeout(CHECKPOINT_WAIT)
        .map_err(std::io::Error::other)?;
    peer.set_read_timeout(Some(Duration::from_millis(100)))?;
    let mut extra = [0; 49];
    match peer.recv_from(&mut extra) {
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ) => {}
        Err(error) => return Err(error),
        Ok(_) => checkpoint_fact(false, "final checkpoint allowed a fourth native query")?,
    }
    Ok(CheckpointObservations {
        endpoint,
        queries,
        boundary: Some(boundary),
    })
}

/// Convert a fixture wall read using only its literal epoch offset.
/// # Errors
/// Keep unsupported host dates and unrepresentable coordinates as raw fixture errors.
fn checkpoint_wall_nanoseconds(value: std::time::SystemTime) -> Result<i128, Box<dyn Error>> {
    let unix = i128::try_from(value.duration_since(std::time::UNIX_EPOCH)?.as_nanos())?;
    unix.checked_add(2_208_988_800_000_000_000).ok_or_else(|| {
        std::io::Error::other("checkpoint fixture wall coordinate unavailable").into()
    })
}

/// Admit original local captures before expecting conditional measurement success.
/// The literal date window and allowance belong to this fixture, not product getters.
/// # Errors
/// Preserve inadmissible actual chronology, date or model observations without credit.
fn checkpoint_capture_prerequisites(
    captures: &[SoftwareClock; 3],
    processing: Instant,
) -> Result<(), Box<dyn Error>> {
    if processing < captures[2].mono_after {
        return Err(std::io::Error::other("checkpoint fixture processing precedes capture").into());
    }
    let baseline = captures[0];
    let baseline_wall = checkpoint_wall_nanoseconds(baseline.utc)?;
    let mut previous_after = None;
    for (index, capture) in captures.iter().enumerate() {
        if capture.mono > capture.mono_after
            || previous_after.is_some_and(|previous| previous > capture.mono)
        {
            return Err(
                std::io::Error::other("checkpoint fixture capture order unavailable").into(),
            );
        }
        previous_after = Some(capture.mono_after);
        let wall = checkpoint_wall_nanoseconds(capture.utc)?;
        if !(3_000_000_000_000_000_000..=4_500_000_000_999_999_999).contains(&wall) {
            return Err(
                std::io::Error::other("checkpoint fixture date outside declaration").into(),
            );
        }
        if index == 0 {
            continue;
        }
        let lower = i128::try_from(
            capture
                .mono
                .checked_duration_since(baseline.mono_after)
                .ok_or_else(|| std::io::Error::other("checkpoint fixture lower bound unavailable"))?
                .as_nanos(),
        )?;
        let upper = i128::try_from(
            capture
                .mono_after
                .checked_duration_since(baseline.mono)
                .ok_or_else(|| std::io::Error::other("checkpoint fixture upper bound unavailable"))?
                .as_nanos(),
        )?;
        let delta = wall
            .checked_sub(baseline_wall)
            .ok_or_else(|| std::io::Error::other("checkpoint fixture wall progress unavailable"))?;
        let gap = if delta < lower {
            lower.checked_sub(delta)
        } else if delta > upper {
            delta.checked_sub(upper)
        } else {
            Some(0)
        }
        .ok_or_else(|| std::io::Error::other("checkpoint fixture progress gap unavailable"))?;
        if gap > 30_000_000_000 {
            return Err(
                std::io::Error::other("checkpoint fixture exceeded declared allowance").into(),
            );
        }
    }
    Ok(())
}

/// Check only the fixture prerequisite with synthetic clocks, never a report.
/// # Errors
/// Preserve unavailable synthetic clock coordinates as raw setup errors.
/// # Panics
/// Require inclusive allowance admission and neighboring step/order/date refusals.
#[test]
fn checkpoint_capture_prerequisites_keep_boundary_and_invalid_observations_distinct()
-> Result<(), Box<dyn Error>> {
    let origin = Instant::now();
    let wall = std::time::UNIX_EPOCH
        .checked_add(Duration::from_mins(13_183_520))
        .ok_or_else(|| std::io::Error::other("synthetic checkpoint date unavailable"))?;
    let capture = |before, after, wall_ns| -> Result<SoftwareClock, Box<dyn Error>> {
        Ok(SoftwareClock {
            mono: origin
                .checked_add(Duration::from_nanos(before))
                .ok_or_else(|| std::io::Error::other("synthetic checkpoint start unavailable"))?,
            mono_after: origin
                .checked_add(Duration::from_nanos(after))
                .ok_or_else(|| std::io::Error::other("synthetic checkpoint end unavailable"))?,
            utc: wall
                .checked_add(Duration::from_nanos(wall_ns))
                .ok_or_else(|| std::io::Error::other("synthetic checkpoint wall unavailable"))?,
        })
    };
    // A 100 ns grid retains distinct wall neighbors on Windows `SystemTime` too.
    let processing = origin
        .checked_add(Duration::from_nanos(600))
        .ok_or_else(|| std::io::Error::other("synthetic checkpoint processing unavailable"))?;
    let admitted = [
        capture(0, 100, 0)?,
        capture(200, 300, 200)?,
        capture(400, 500, 30_000_000_500)?,
    ];
    assert!(checkpoint_capture_prerequisites(&admitted, processing).is_ok());
    let mut stepped = admitted;
    stepped[2] = capture(400, 500, 30_000_000_600)?;
    assert!(checkpoint_capture_prerequisites(&stepped, processing).is_err());
    let mut reversed = admitted;
    reversed[2] = capture(400, 300, 400)?;
    assert!(checkpoint_capture_prerequisites(&reversed, processing).is_err());
    let mut overlapping = admitted;
    overlapping[1] = capture(0, 300, 200)?;
    assert!(checkpoint_capture_prerequisites(&overlapping, processing).is_err());
    assert!(checkpoint_capture_prerequisites(&admitted, origin).is_err());
    let mut outside = admitted;
    outside[0].utc = wall
        .checked_sub(Duration::from_nanos(100))
        .ok_or_else(|| std::io::Error::other("synthetic checkpoint lower date unavailable"))?;
    assert!(checkpoint_capture_prerequisites(&outside, processing).is_err());
    Ok(())
}

/// Check original acquired facts against the peer and the later checkpoint event.
/// # Errors
/// Reject missing facts, changed peer bits/endpoints/context, or refreshed age.
fn check_checkpoint_facts(
    report: &SeriesReport,
    observed: &CheckpointObservations,
) -> Result<(), Box<dyn Error>> {
    let boundary = observed
        .boundary
        .ok_or_else(|| std::io::Error::other("missing acknowledged checkpoint boundary"))?;
    for (index, (attempt, query)) in report.attempts().iter().zip(&observed.queries).enumerate() {
        checkpoint_fact(
            attempt.report().is_some() && attempt.not_started_cause().is_none(),
            "final control erased a completed request position",
        )?;
        let record = attempt.report().ok_or(PilotError::InternalState)?;
        checkpoint_fact(
            usize::from(attempt.index()) == index
                && usize::from(record.slot()) == index
                && record.status() == Status::Header
                && record.sent()
                && record.received() == 1
                && record.rejected() == 0
                && record.last_rejection().is_none()
                && record.local_endpoint() == query.client,
            "final control rewrote genuine transport completion facts",
        )?;
        checkpoint_fact(
            record.facts().is_some(),
            "final control erased acquired header facts",
        )?;
        let facts = record.facts().ok_or(PilotError::InternalState)?;
        let second = 4_000_000_000 + u64::try_from(index)?;
        checkpoint_fact(
            facts.peer_receive_bits() == ((second << 32) | 0x4000_0000)
                && facts.peer_transmit_bits() == ((second << 32) | 0x6000_0000)
                && facts.header().origin_timestamp().bits().to_be_bytes() == query.nonce
                && facts.peer_endpoint() == observed.endpoint
                && report.peer_endpoint() == observed.endpoint
                && facts.local_endpoint() == query.client
                && Arc::ptr_eq(&facts.run_context, &report.context),
            "checkpoint changed literal peer facts or historical ownership",
        )?;
        checkpoint_fact(
            facts.send_before().monotonic() >= report.origin() && facts.processing() <= boundary,
            "checkpoint refreshed or replaced an original acquisition capture",
        )?;
        // These immutable originals also supply the later self-relative measurement.
        checkpoint_capture_prerequisites(
            &[facts.send_before, facts.send_after, facts.read_return],
            facts.processing,
        )?;
        let measurement = facts.measurement();
        checkpoint_fact(
            measurement.is_ok(),
            "valid checkpoint declaration lost its expected measurement",
        )?;
        let age = measurement?.acquisition_age();
        let relative = facts.relative_to(facts);
        checkpoint_fact(
            relative.is_ok(),
            "same acquired checkpoint facts lost their valid relative view",
        )?;
        let relative = relative?;
        let row_measurement = relative.row().measurement();
        checkpoint_fact(
            row_measurement.is_ok(),
            "valid checkpoint relative row lost its expected measurement",
        )?;
        checkpoint_fact(
            age == facts
                .processing()
                .duration_since(facts.read_return().monotonic_after())
                && row_measurement?.acquisition_age() == age,
            "checkpoint refreshed an original acquisition age",
        )?;
        for earlier in &report.attempts()[..index] {
            let earlier = earlier.report().ok_or(PilotError::InternalState)?;
            checkpoint_fact(
                !facts.same_exchange(earlier.facts().ok_or(PilotError::InternalState)?),
                "checkpoint merged two actual request identities",
            )?;
        }
    }
    Ok(())
}

/// Reap a genuine timer-action error after the actual collection decision.
/// The private generation-exhaustion fault changes the original watch owner only
/// after collection; no report, cleanup error or timer return is fabricated.
/// Already-latched Stop remains a healthy neighbor: invalidation cannot fail there.
/// # Errors
/// Preserve timer setup, finite completion wait or actual cleanup refusal.
/// # Panics
/// Require retained collection and original records beside the typed timer failure.
async fn collection_after_failed_timer(
    report: SeriesReport,
    handle: ControlHandle,
    expected: SeriesEnd,
) -> Result<SeriesReport, Box<dyn Error>> {
    assert_eq!(report.end(), expected);
    assert_eq!(report.collection_end(), expected);
    if handle.sender.borrow().stop {
        return Ok(report);
    }
    handle
        .sender
        .send_modify(|state: &mut Control| state.epoch = u64::MAX);
    let mut observation: watch::Receiver<Control> = handle.sender.subscribe();
    let when: Instant = Instant::now()
        .checked_add(Duration::from_millis(100))
        .ok_or(PilotError::DeadlineOverflow)?;
    let started: Result<Option<crate::TimerJob>, PilotError> =
        start_timer(Some(when), handle, TimerAction::Invalidate);
    if Instant::now() >= when && !matches!(&started, Ok(Some(_))) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "future invalidation fixture expired before its own task was established",
        )
        .into());
    }
    let job: crate::TimerJob =
        started?.ok_or("future invalidation timer did not create its owned task")?;
    let notification: Result<Result<(), watch::error::RecvError>, tokio::time::error::Elapsed> =
        tokio::time::timeout(CHECKPOINT_WAIT, observation.changed()).await;
    let finished: bool = job.is_finished();
    // Always abort/reap the actual job before reporting a fixture timeout.
    let cleanup: Result<(), PilotError> = finish_timer(Some(job)).await;
    notification??;
    assert!(finished);
    assert!(observation.borrow().stop);
    assert!(matches!(cleanup, Err(PilotError::GenerationExhausted)));
    let report: SeriesReport = reconcile_cleanup(report, Ok(()), cleanup);
    assert_eq!(report.end(), SeriesEnd::Failure);
    assert_eq!(
        report.collection_end(),
        expected,
        "SERIES-original-collection-survives-reaped-timer-failure"
    );
    assert!(report.primary_failure().is_none());
    assert!(report.stop_cleanup_failure().is_none());
    assert_eq!(
        report
            .invalidate_cleanup_failure()
            .map(FailureSummary::code),
        Some("generation_exhausted")
    );
    Ok(report)
}

/// Execute the actual series with a synchronized external final control request.
/// # Errors
/// Preserve real preparation/runtime/peer/handshake failures after joining the worker.
fn final_checkpoint_case(
    phase: SeriesCheckpointPhase,
    action: CheckpointAction,
    expected: SeriesEnd,
) -> Result<(), Box<dyn Error>> {
    let peer = crate::StdSocket::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
    peer.set_read_timeout(Some(CHECKPOINT_WAIT))?;
    peer.set_write_timeout(Some(CHECKPOINT_WAIT))?;
    let profile = ExperimentalProfile::new(3_000_000_000, 4_500_000_000, 30_000_000_000);
    checkpoint_fact(
        profile.is_ok(),
        "independently valid checkpoint declaration was refused",
    )?;
    let config = SeriesConfig::new(peer.local_addr()?, Duration::from_secs(1), CHECKPOINT_WAIT);
    checkpoint_fact(
        config.is_ok(),
        "independently valid checkpoint loopback plan was refused",
    )?;
    let config = config?.with_experimental_profile(profile?);
    let preparation = prepare_series_with_entropy(&config, |entropy| {
        *entropy = [
            1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3,
        ];
        Ok(())
    });
    checkpoint_fact(
        preparation.is_ok(),
        "independently valid distinct checkpoint tokens were refused",
    )?;
    let (prepared, control) = preparation?;
    let timer_control: ControlHandle = control.clone();
    let shared = context();
    let deadline = shared
        .origin
        .checked_add(CHECKPOINT_WAIT)
        .ok_or(PilotError::DeadlineOverflow)?;
    let receiver = unmanaged_receiver(shared, prepared.peer, prepared.profile);
    let runtime = runtime()?;
    let (entered, entering) = std::sync::mpsc::sync_channel(1);
    let (acknowledge, acknowledged) = std::sync::mpsc::sync_channel(1);
    let (returned, returning) = std::sync::mpsc::sync_channel(1);
    let (report, observed) = std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            serve_checkpoint(&peer, &control, action, &entering, &acknowledge, &returning)
        });
        let mut checkpoint = CheckpointHook {
            phase,
            entered,
            acknowledged,
            boundary: None,
            failure: None,
        };
        let mut hook = |index, selected| checkpoint.observe(index, selected);
        let mut setup = setup_request;
        let report = runtime.block_on(run_series(
            prepared, receiver, deadline, &mut setup, &mut hook,
        ));
        let notification = returned.send(());
        let worker = worker
            .join()
            .map_err(|_| std::io::Error::other("checkpoint worker panicked"))?;
        checkpoint_native_context(&report)?;
        let observed = worker?;
        notification.map_err(std::io::Error::other)?;
        if let Some(error) = checkpoint.failure {
            return Err(error);
        }
        checkpoint_fact(
            report.primary_failure().is_none()
                && report.stop_cleanup_failure().is_none()
                && report.invalidate_cleanup_failure().is_none(),
            "admitted checkpoint plan returned a product failure",
        )?;
        checkpoint_fact(
            observed.queries.len() == 3,
            "series returned before three planned native queries",
        )?;
        if checkpoint.boundary.is_none() || checkpoint.boundary != observed.boundary {
            return Err(std::io::Error::other(
                "selected final checkpoint was not acknowledged",
            ));
        }
        Ok::<_, std::io::Error>((report, observed))
    })?;
    checkpoint_fact(
        report.primary_failure().is_none()
            && report.stop_cleanup_failure().is_none()
            && report.invalidate_cleanup_failure().is_none()
            && report.admitted_sample_count() == 0
            && report.eligible_sample_count() == 0,
        "checkpoint control created failure, cleanup or sample authority",
    )?;
    check_checkpoint_facts(&report, &observed)?;
    checkpoint_fact(
        report.end() == expected,
        "final series summary ignored its serialized current control",
    )?;
    let report: SeriesReport = runtime.block_on(collection_after_failed_timer(
        report,
        timer_control,
        expected,
    ))?;
    check_checkpoint_facts(&report, &observed)?;
    Ok(())
}

/// Controls before the final summary retire authority without erasing three replies.
/// Controls serialized afterward cannot revise the already selected summary.
/// # Errors
/// Preserve bounded native/fixture failures and independently observed violations.
#[test]
fn final_checkpoint_reads_current_control_without_rewriting_three_completions()
-> Result<(), Box<dyn Error>> {
    if series_process::parent_or_child(
        "series::tests::final_checkpoint_reads_current_control_without_rewriting_three_completions",
    )? {
        return Ok(());
    }
    for (phase, action, expected) in [
        (
            SeriesCheckpointPhase::Before,
            CheckpointAction::Stop,
            SeriesEnd::Stopped,
        ),
        (
            SeriesCheckpointPhase::Before,
            CheckpointAction::Invalidate,
            SeriesEnd::Stale,
        ),
        (
            SeriesCheckpointPhase::After,
            CheckpointAction::Stop,
            SeriesEnd::Completed,
        ),
        (
            SeriesCheckpointPhase::After,
            CheckpointAction::Invalidate,
            SeriesEnd::Completed,
        ),
    ] {
        final_checkpoint_case(phase, action, expected)?;
    }
    Ok(())
}

/// The actual serialized helper freshly observes controls before an expired bound.
/// # Errors
/// Preserve checked invalidation or future-deadline construction failure.
/// # Panics
/// Require expired-deadline priority and a live quiet neighboring checkpoint.
#[test]
fn current_checkpoint_observes_new_controls_before_expired_deadline() -> Result<(), PilotError> {
    for (invalidate, stop, expected) in [
        (false, false, SeriesEnd::SeriesDeadline),
        (true, false, SeriesEnd::Stale),
        (true, true, SeriesEnd::Stopped),
    ] {
        let quiet = Control {
            stop: false,
            epoch: 0,
        };
        let (sender, mut receiver) = watch::channel(quiet);
        let control = ControlHandle { sender };
        let prior = latest(&mut receiver);
        assert!(!prior.stop && prior.epoch == 0);
        let deadline = Instant::now();
        if invalidate {
            let invalidation = control.invalidate();
            assert!(
                invalidation.is_ok(),
                "fresh checkpoint control rejected its first generation change"
            );
            invalidation?;
        }
        if stop {
            control.stop();
        }
        assert_eq!(current_series_end(&mut receiver, deadline), Some(expected));
    }
    let (sender, mut receiver) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let deadline = Instant::now()
        .checked_add(CHECKPOINT_WAIT)
        .ok_or(PilotError::DeadlineOverflow)?;
    assert_eq!(current_series_end(&mut receiver, deadline), None);
    drop(sender);
    Ok(())
}

/// An unmanaged setup error remains primary even when that callback delivers Stop.
/// The closed failure summary cannot distinguish Contended from Foreign alone.
/// # Errors
/// Preserve native fixture, checked preparation and deadline construction failures.
/// # Panics
/// Reject retry, a lost primary error, invented completion or any datagram send.
fn unmanaged_contended_setup_keeps_primary_failure(
    runtime: &tokio::runtime::Runtime,
    stop: bool,
) -> Result<(), Box<dyn Error>> {
    let remote = crate::StdSocket::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
    remote.set_nonblocking(true)?;
    let config = SeriesConfig::new(
        remote.local_addr()?,
        Duration::from_secs(1),
        Duration::from_secs(2),
    )?;
    let (prepared, handle) = prepare_series_with_entropy(&config, |entropy| {
        entropy[..8].fill(1);
        entropy[8..16].fill(2);
        entropy[16..].fill(3);
        Ok(())
    })?;
    let origin = Instant::now();
    let receiver = unmanaged_receiver(Arc::new(RunClockContext { origin }), config.peer, None);
    let deadline = origin
        .checked_add(Duration::from_secs(2))
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut calls = 0;
    let mut setup = |request: RequestSetup| {
        calls += 1;
        assert!(matches!(
            &request.source_policy,
            crate::source_policy::SourceMode::UnmanagedLab
        ));
        if stop {
            handle.stop();
        }
        Err(PilotError::SourcePolicy(
            crate::SourcePolicyError::Contended,
        ))
    };
    let report = runtime.block_on(run_series(
        prepared,
        receiver,
        deadline,
        &mut setup,
        &mut |_, _| {},
    ));
    assert_eq!(calls, 1);
    assert_eq!(handle.sender.borrow().stop, stop);
    assert_eq!(
        report.end(),
        SeriesEnd::Failure,
        "unmanaged setup failure must remain primary when its callback delivers Stop"
    );
    let primary = report
        .primary_failure()
        .ok_or("unmanaged setup lost its primary error")?;
    assert_eq!(primary.code(), "source-policy");
    assert!(primary.native_cause().is_none());
    assert!(report.stop_cleanup_failure().is_none());
    assert!(report.invalidate_cleanup_failure().is_none());
    for attempt in report.attempts() {
        assert!(attempt.report().is_none());
        assert_eq!(
            attempt.not_started_cause(),
            Some(SeriesNotStartedCause::PrimaryFailure)
        );
    }
    let mut bytes = [0_u8; RECEIVE_BYTES];
    assert!(
        matches!(remote.recv_from(&mut bytes), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
    );
    Ok(())
}

/// Register a real socket, modeling only its clock reading and run association.
/// Stop after setup keeps the equality neighbor send-free while permitting issue.
/// # Errors
/// Preserve fixture setup, socket registration and time arithmetic failures.
/// # Panics
/// Require the original matching registration on chronology refusal, no foreign
/// history, and an ordinary stopped report at the inclusive run origin.
#[test]
fn refused_registration_preserves_only_matching_socket_history() -> Result<(), Box<dyn Error>> {
    let runtime: tokio::runtime::Runtime = runtime()?;
    for (early, foreign) in [(false, false), (false, true), (true, true), (true, false)] {
        let remote: crate::StdSocket = crate::StdSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        remote.set_nonblocking(true)?;
        let config: SeriesConfig = SeriesConfig::new(
            remote.local_addr()?,
            Duration::from_secs(1),
            Duration::from_secs(2),
        )?;
        let (prepared, handle): (PreparedSeries, ControlHandle) = prepare_series_with_entropy(
            &config,
            |entropy: &mut [u8; 24]| -> Result<(), PilotError> {
                entropy[..8].fill(1);
                entropy[8..16].fill(2);
                entropy[16..].fill(3);
                Ok(())
            },
        )?;
        let origin: Instant = Instant::now();
        let registered_at: Instant = origin
            .checked_sub(Duration::from_nanos(u64::from(early)))
            .ok_or(PilotError::DeadlineOverflow)?;
        let receiver: SeriesReceiver =
            unmanaged_receiver(Arc::new(RunClockContext { origin }), config.peer, None);
        let deadline: Instant = origin
            .checked_add(config.series_timeout)
            .ok_or(PilotError::DeadlineOverflow)?;
        let mut registered: Option<Arc<()>> = None;
        let mut setup = |request: RequestSetup| -> Result<LiveSlot, PilotError> {
            let mut slot: LiveSlot = setup_request(request)?;
            assert!(registered.is_none());
            registered = Some(Arc::clone(&slot.identity));
            slot.registered_at = registered_at;
            if foreign {
                slot.run_context = Arc::new(RunClockContext { origin });
            }
            handle.stop();
            Ok(slot)
        };
        let report: SeriesReport = runtime.block_on(run_series(
            prepared,
            receiver,
            deadline,
            &mut setup,
            &mut |_: u8, _: SeriesCheckpointPhase| {},
        ));
        let identity: Arc<()> = registered.ok_or("socket setup was skipped")?;
        let [first, second, third]: &[SeriesAttempt; ATTEMPTS] = report.attempts();
        if early || foreign {
            assert_eq!(report.end(), SeriesEnd::Failure);
            assert_eq!(
                report.primary_failure().map(FailureSummary::code),
                Some("internal_state")
            );
            assert!(first.report().is_none() && first.timing().is_none());
        } else {
            assert_eq!(report.end(), SeriesEnd::Stopped);
            assert_eq!(
                first.report().map(SlotReport::status),
                Some(Status::Stopped)
            );
            assert_eq!(
                first.timing().map(SeriesAttemptTiming::registered_at),
                Some(origin)
            );
        }
        let cause: SeriesNotStartedCause = if early || foreign {
            SeriesNotStartedCause::PrimaryFailure
        } else {
            SeriesNotStartedCause::Stopped
        };
        for later in [second, third] {
            assert_eq!(later.not_started_cause(), Some(cause));
            assert!(later.unreported_registration_at().is_none());
        }
        assert_eq!(
            first.unreported_registration_at(),
            (early && !foreign).then_some(registered_at)
        );
        assert_eq!(first.not_started_cause(), foreign.then_some(cause));
        if foreign {
            assert!(first.identity.is_none());
        } else {
            assert!(
                first
                    .identity
                    .as_ref()
                    .is_some_and(|id: &Arc<()>| Arc::ptr_eq(id, &identity))
            );
        }
        let mut bytes: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
        assert!(
            matches!(remote.recv_from(&mut bytes), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
        );
    }
    Ok(())
}

/// Register a second socket at the modeled run origin, before the first
/// terminal reading. Preserve the first reply without sending on the second.
/// # Errors
/// Preserve registration, time arithmetic and peer failures.
/// # Panics
/// Require three distinct states and the exact second allocation.
fn overlapping_registration_case(runtime: &tokio::runtime::Runtime) -> Result<(), Box<dyn Error>> {
    let socket: crate::StdSocket = crate::StdSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    socket.set_nonblocking(true)?;
    let config: SeriesConfig = SeriesConfig::new(
        socket.local_addr()?,
        Duration::from_secs(1),
        Duration::from_secs(2),
    )?;
    let (prepared, _control): (PreparedSeries, ControlHandle) = prepare_series(&config)?;
    let origin: Instant = Instant::now()
        .checked_sub(Duration::from_millis(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let receiver: SeriesReceiver =
        unmanaged_receiver(Arc::new(RunClockContext { origin }), config.peer, None);
    let deadline: Instant = origin
        .checked_add(config.series_timeout)
        .ok_or(PilotError::DeadlineOverflow)?;
    let mut registered: Vec<Arc<()>> = Vec::with_capacity(2);
    let mut setup = |request: RequestSetup| -> Result<LiveSlot, PilotError> {
        let mut slot: LiveSlot = setup_request(request)?;
        registered.push(Arc::clone(&slot.identity));
        if registered.len() == 2 {
            slot.registered_at = origin;
        }
        Ok(slot)
    };
    let report: SeriesReport = runtime.block_on(async {
        let remote: tokio::net::UdpSocket = tokio::net::UdpSocket::from_std(socket)?;
        let mut observe = |_: u8, _: SeriesCheckpointPhase| {};
        let (report, response): (SeriesReport, Result<(), Box<dyn Error>>) = tokio::join!(
            run_series(prepared, receiver, deadline, &mut setup, &mut observe),
            reply_once(&remote)
        );
        response?;
        assert_no_extra_query(&remote)?;
        Ok::<SeriesReport, Box<dyn Error>>(report)
    })?;
    assert_eq!(report.end(), SeriesEnd::Failure);
    assert_eq!(
        report.primary_failure().map(FailureSummary::code),
        Some("internal_state")
    );
    let [first, second, third]: &[SeriesAttempt; ATTEMPTS] = report.attempts();
    assert_eq!(first.report().map(SlotReport::status), Some(Status::Header));
    assert!(
        first
            .timing()
            .is_some_and(|timing: SeriesAttemptTiming| timing.terminal_at() > origin)
    );
    assert_eq!(registered.len(), 2);
    for (attempt, actual) in [first, second].into_iter().zip(&registered) {
        assert!(
            attempt
                .identity
                .as_ref()
                .is_some_and(|id: &Arc<()>| Arc::ptr_eq(id, actual))
        );
    }
    assert_eq!(second.unreported_registration_at(), Some(origin));
    assert!(second.timing().is_none() && second.report().is_none());
    assert_eq!(
        third.not_started_cause(),
        Some(SeriesNotStartedCause::PrimaryFailure)
    );
    Ok(())
}

/// Bind, registration and chronology failures preserve the actual first observation.
/// # Errors
/// Preserve real acquisition and typed injected-error control failures.
/// # Panics
/// Require no retry or third setup/send after the injected second-operation failure.
#[test]
fn setup_and_registration_failures_preserve_actual_prior_completion() -> Result<(), Box<dyn Error>>
{
    if series_process::parent_or_child(
        "series::tests::setup_and_registration_failures_preserve_actual_prior_completion",
    )? {
        return Ok(());
    }
    let runtime = runtime()?;
    // Use a distinct peer/socket to establish the native-send prerequisite before
    // either whole-series scenario. Dropping it adds no row to those real runs.
    drop(runtime.block_on(queued_native_reply())?);
    for stop in [false, true] {
        unmanaged_contended_setup_keeps_primary_failure(&runtime, stop)?;
    }
    for registration in [false, true] {
        let remote = crate::StdSocket::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
        remote.set_nonblocking(true)?;
        let config = SeriesConfig::new(
            remote.local_addr()?,
            Duration::from_secs(1),
            Duration::from_secs(2),
        );
        assert!(
            config.is_ok(),
            "independently valid series configuration was refused"
        );
        let config = config?;
        let preparation = prepare_series_with_entropy(&config, |entropy| {
            *entropy = [
                1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3,
            ];
            Ok(())
        });
        assert!(
            preparation.is_ok(),
            "independently valid fixed-entropy preparation was refused"
        );
        let (prepared, handle) = preparation?;
        let native = IoCause::capture(&std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        let cause = if registration {
            PilotError::Registration(native)
        } else {
            PilotError::Bind(native)
        };
        runtime.block_on(setup_failure_case(cause, prepared, handle, remote))?;
    }
    overlapping_registration_case(&runtime)
}

/// Late invocation control or time cutoff between the outer and final owner guards.
#[derive(Clone, Copy)]
enum FinalGuardAction {
    /// The public handle stops the original invocation.
    Stop,
    /// The public handle advances the original invocation generation.
    Invalidate,
    /// Observe only the original deadline crossing before final publication.
    TimeCutoff,
}

/// Actual handler boundary challenged by a late public control delivery.
#[derive(Clone, Copy)]
enum FinalGuardPath {
    /// A genuine received reply has staged before the final publication guard.
    Reply,
    /// A genuine sending socket has observed writable readiness.
    Writable,
}

/// Actual native fixture facts retained until the original handler consumes them.
struct FinalGuardFixture {
    /// One original registered sending or pending request.
    slot: LiveSlot,
    /// An actual selected and charged reply, present only for publication.
    staged: Option<StagedReply>,
    /// Original selected read captured before staging and final control delivery.
    read_capture: Option<[Instant; 2]>,
    /// Peer retained for the zero-send observation on the writable path.
    remote: Option<crate::StdSocket>,
    /// The original request deadline, never renewed by the observer.
    deadline: Instant,
}

/// Prepare the real native input for one final-guard boundary.
/// # Errors
/// Preserve socket, readiness, actual receive, parser and original deadline failures.
/// # Panics
/// Require the genuine selected datagram's charge and admitted staged header.
async fn final_guard_fixture(path: FinalGuardPath) -> Result<FinalGuardFixture, Box<dyn Error>> {
    match path {
        FinalGuardPath::Reply => {
            let SelectedReply {
                mut slot,
                selected,
                buffer,
                deadline,
            } = selected_native_reply().await?;
            let raw_read: SoftwareClock = selected.read.software();
            let limits: FrameLimits =
                FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
            let staged: Result<StagedReply, Rejection> =
                stage_selected_series_reply(&mut slot, selected, &buffer, limits, deadline)
                    .ok_or(PilotError::InternalState)?;
            assert!(staged.is_ok(), "genuine final-guard reply failed staging");
            Ok(FinalGuardFixture {
                slot,
                staged: Some(staged.map_err(|_| PilotError::InternalState)?),
                read_capture: Some([raw_read.mono, raw_read.mono_after]),
                remote: None,
                deadline,
            })
        }
        FinalGuardPath::Writable => {
            let remote = crate::StdSocket::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
            remote.set_nonblocking(true)?;
            let mut packet = [0_u8; PACKET_BYTES];
            packet[0] = 0x23;
            packet[40..48].fill(0x5a);
            let prepared = prepare_slot(remote.local_addr()?, packet)?;
            let slot = LiveSlot::from_prepared(prepared, context())?;
            let deadline = Instant::now()
                .checked_add(Duration::from_secs(2))
                .ok_or(PilotError::DeadlineOverflow)?;
            tokio::time::timeout(Duration::from_secs(2), slot.socket.writable()).await??;
            Ok(FinalGuardFixture {
                slot,
                staged: None,
                read_capture: None,
                remote: Some(remote),
                deadline,
            })
        }
    }
}

/// Deliver the selected public control or observe the original time cutoff.
/// # Errors
/// Preserve a failed generation change or an invalid cutoff observation.
fn deliver_final_guard_action(
    handle: &ControlHandle,
    action: FinalGuardAction,
    deadline: Instant,
) -> Result<(), PilotError> {
    match action {
        FinalGuardAction::Stop => {
            handle.stop();
            Ok(())
        }
        FinalGuardAction::Invalidate => handle.invalidate(),
        FinalGuardAction::TimeCutoff => {
            crate::processing_guard_tests::observe_final_reply_cutoff(deadline)
        }
    }
}

/// Independently inspect the actual retirement and any possible native send.
/// # Errors
/// Preserve a missing original peer or actual peer observation failure.
/// # Panics
/// Require the selected terminal category, no published facts and the original
/// charged receive or confirmed zero-send history at its real socket boundary.
fn check_final_guard_retirement(
    fixture: &FinalGuardFixture,
    path: FinalGuardPath,
    expected_status: Status,
) -> Result<(), Box<dyn Error>> {
    assert_eq!(
        fixture.slot.terminal().map(TerminalOutcome::status),
        Some(expected_status),
        "final series guard did not retire the selected reply as expected"
    );
    assert!(
        fixture
            .slot
            .terminal()
            .and_then(TerminalOutcome::facts)
            .is_none()
    );
    match path {
        FinalGuardPath::Reply => {
            assert!(fixture.slot.sent());
            assert_eq!(fixture.slot.send_attempts, 1);
            assert_eq!(fixture.slot.received, 1);
        }
        FinalGuardPath::Writable => {
            assert!(!fixture.slot.sent());
            assert_eq!(fixture.slot.send_attempts, 0);
            assert_eq!(fixture.slot.received, 0);
            let mut bytes = [0_u8; RECEIVE_BYTES];
            assert!(
                matches!(fixture.remote.as_ref().ok_or(PilotError::InternalState)?.recv_from(&mut bytes),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
            );
        }
    }
    Ok(())
}

/// Transfer a real late-retired request through its actual series receiver.
/// # Errors
/// Preserve native fixture, delivery, issue, original report and transfer failures.
/// # Panics
/// Require the exact terminal/control pair, no forbidden send/facts, successful
/// original receiving custody and a clean summary retaining the late control.
fn final_guard_transfer_case(
    path: FinalGuardPath,
    action: FinalGuardAction,
) -> Result<(), Box<dyn Error>> {
    runtime()?.block_on(async {
        let mut fixture = final_guard_fixture(path).await?;
        let quiet = Control {
            stop: false,
            epoch: 0,
        };
        let (sender, mut control) = watch::channel(quiet);
        let handle = ControlHandle { sender };
        let mut receiver = unmanaged_receiver(
            Arc::clone(&fixture.slot.run_context),
            fixture.slot.peer,
            fixture.slot.profile,
        );
        receiver.issue(RequestOwner::from_slot(0, &fixture.slot))?;
        let original_send: Option<crate::SendBracket> = match &fixture.slot.phase {
            crate::Phase::Pending(bracket) => Some(*bracket),
            _ => None,
        };
        let deadline: Instant = fixture.deadline;
        let mut delivery: Result<(), PilotError> = Err(PilotError::InternalState);
        let observed = match path {
            FinalGuardPath::Reply => publish_series_reply_observing(
                &mut fixture.slot,
                &mut control,
                Ok(fixture.staged.take().ok_or(PilotError::InternalState)?),
                deadline,
                || delivery = deliver_final_guard_action(&handle, action, deadline),
                || {},
            ),
            FinalGuardPath::Writable => handle_series_writable_observing(
                &mut fixture.slot,
                &mut control,
                Ok(()),
                deadline,
                quiet,
                || delivery = deliver_final_guard_action(&handle, action, deadline),
                || {},
            ),
        };
        product_ok(
            delivery,
            "final series boundary was unavailable before the original cutoff",
        )?;
        let (expected_status, expected_end, remaining_cause) = match action {
            FinalGuardAction::Stop => (
                Status::Stopped,
                SeriesEnd::Stopped,
                SeriesNotStartedCause::Stopped,
            ),
            FinalGuardAction::Invalidate => (
                Status::Stale,
                SeriesEnd::Stale,
                SeriesNotStartedCause::Stale,
            ),
            FinalGuardAction::TimeCutoff => (
                Status::Timeout,
                SeriesEnd::SeriesDeadline,
                SeriesNotStartedCause::SeriesDeadline,
            ),
        };
        check_final_guard_retirement(&fixture, path, expected_status)?;
        let owner = RequestOwner::from_slot(0, &fixture.slot);
        let report = fixture.slot.into_report(0)?;
        let accepted = receiver.receive(Completion { owner, report }, observed);
        // This is the causal RED on the original code: the real receiver refuses
        // a genuine Stopped/Stale report paired with the older quiet checkpoint.
        product_ok(
            accepted,
            "final-guard terminal report lost its actual control checkpoint",
        )?;
        assert_eq!(receiver.next, 1);
        assert!(receiver.issued.is_none());
        assert_eq!(observed.stop, matches!(action, FinalGuardAction::Stop));
        assert_eq!(
            observed.epoch,
            u64::from(matches!(action, FinalGuardAction::Invalidate))
        );
        let end = current_series_end(&mut control, deadline).ok_or(PilotError::InternalState)?;
        assert_eq!(end, expected_end);
        let expected_response: Option<([Instant; 2], Instant)> =
            fixture.read_capture.map(|capture| (capture, deadline));
        let series: SeriesReport = receiver.finish(end, None);
        check_final_guard_summary(
            &series,
            path,
            expected_status,
            expected_end,
            remaining_cause,
            original_send,
            expected_response,
        )?;
        Ok(())
    })
}

/// Check the receiving owner's finished summary of the original retirement.
/// # Errors
/// Preserve a missing report for the actual issued request.
/// # Panics
/// Require matching control, counts, original timing, remaining cause and no
/// numerical output.
fn check_final_guard_summary(
    series: &SeriesReport,
    path: FinalGuardPath,
    expected_status: Status,
    expected_end: SeriesEnd,
    remaining_cause: SeriesNotStartedCause,
    original_send: Option<crate::SendBracket>,
    expected_response: Option<([Instant; 2], Instant)>,
) -> Result<(), PilotError> {
    assert_eq!(series.end(), expected_end);
    assert!(series.primary_failure().is_none());
    assert!(series.stop_cleanup_failure().is_none());
    assert!(series.invalidate_cleanup_failure().is_none());
    assert_eq!(
        series.attempts()[0]
            .report()
            .ok_or(PilotError::InternalState)?
            .status(),
        expected_status
    );
    let expected_counts = match path {
        FinalGuardPath::Reply => (1, 1),
        FinalGuardPath::Writable => (0, 0),
    };
    let first = series.attempts()[0]
        .report()
        .ok_or(PilotError::InternalState)?;
    assert_eq!(
        first.send_disposition(),
        match path {
            FinalGuardPath::Reply => crate::SendDisposition::ConfirmedComplete,
            FinalGuardPath::Writable => crate::SendDisposition::NotInvoked,
        },
        "the genuine final guard lost its original send-call position"
    );
    let expected_stop_position: Option<crate::StoppedSendPosition> =
        if expected_status == Status::Stopped {
            Some(match path {
                FinalGuardPath::Reply => crate::StoppedSendPosition::AfterConfirmedLocalSend,
                FinalGuardPath::Writable => crate::StoppedSendPosition::BeforeMethodEntry,
            })
        } else {
            None
        };
    assert_eq!(first.stop_position(), expected_stop_position);
    match original_send {
        Some(bracket) => {
            let timing: crate::ConfirmedSendTiming = first
                .confirmed_send_timing()
                .ok_or(PilotError::InternalState)?;
            let before: SoftwareClock = bracket.before.software();
            let after: SoftwareClock = bracket.after.software();
            assert_eq!(timing.before_call(), [before.mono, before.mono_after]);
            assert_eq!(timing.after_call(), [after.mono, after.mono_after]);
        }
        None => assert!(first.confirmed_send_timing().is_none()),
    }
    assert_eq!(
        first
            .first_correlated_response_timing()
            .map(|timing| (timing.capture(), timing.cutoff())),
        expected_response,
        "the final guard changed the original correlated read observation"
    );
    assert_eq!(
        first.sent(),
        first.send_disposition() == crate::SendDisposition::ConfirmedComplete
    );
    assert_eq!(series.attempts()[0].unreported_registration_at(), None);
    assert_eq!(
        (first.received(), first.rejected()),
        expected_counts,
        "final-guard refusal must count each selected reply exactly once"
    );
    assert!(series.attempts()[1..].iter().all(|attempt| {
        attempt.not_started_cause() == Some(remaining_cause)
            && attempt.unreported_registration_at().is_none()
    }));
    assert_eq!(series.admitted_sample_count(), 0);
    assert_eq!(series.eligible_sample_count(), 0);
    Ok(())
}

/// Transfer one actual registered socket's terminal report through the series
/// receiver. An attempted premature completion gives the remaining fixture
/// positions a checked invariant failure; this helper supplies no complete
/// acquisition or statistical admission.
/// # Errors
/// Preserve an original owner, report or receiving-state contradiction.
/// # Panics
/// Fail if the incomplete series changes its checked failure or later causes.
fn first_terminal_in_series(
    slot: LiveSlot,
    checkpoint: Control,
) -> Result<SeriesReport, PilotError> {
    let mut receiver: SeriesReceiver =
        unmanaged_receiver(Arc::clone(&slot.run_context), slot.peer, slot.profile);
    receiver.issue(RequestOwner::from_slot(0, &slot))?;
    let owner: RequestOwner = RequestOwner::from_slot(0, &slot);
    let report: SlotReport = slot.into_report(0)?;
    receiver.receive(Completion { owner, report }, checkpoint)?;
    let series: SeriesReport = receiver.finish(SeriesEnd::Completed, None);
    assert_eq!(series.collection_end(), SeriesEnd::Failure);
    assert_eq!(
        series
            .primary_failure()
            .ok_or(PilotError::InternalState)?
            .code(),
        "internal_state"
    );
    for attempt in &series.attempts()[1..] {
        assert_eq!(
            attempt.not_started_cause(),
            Some(SeriesNotStartedCause::PrimaryFailure)
        );
    }
    Ok(series)
}

/// A registered request whose transfer is refused remains issued history,
/// distinct from a later position for which no socket was registered.
/// # Errors
/// Preserve genuine socket registration and receiver failures.
/// # Panics
/// Require the prior terminal report, the original registration and no invented
/// terminal time or statistical admission for the unreported request.
#[test]
fn failed_transfer_preserves_issued_unreported_position() -> Result<(), Box<dyn Error>> {
    runtime()?.block_on(async {
        for (offset, ordered) in [(0, false), (1, true), (2, true)] {
            let shared: Arc<RunClockContext> = context();
            let mut receiver: SeriesReceiver =
                unmanaged_receiver(Arc::clone(&shared), peer(), None);
            let quiet: Control = Control {
                stop: false,
                epoch: 0,
            };
            let first: Completion = completion(0, Arc::clone(&shared))?;
            receiver.issue(copy_owner(&first.owner))?;
            receiver.receive(first, quiet)?;

            let mut second: Completion = completion(1, shared)?;
            // Separate this registration even when consecutive native reads tie.
            let before_registration: Instant = second.owner.registered_at;
            second.owner.registered_at = before_registration
                .checked_add(Duration::from_nanos(1))
                .ok_or(PilotError::DeadlineOverflow)?;
            second.report.terminal_at = second.owner.registered_at;
            let registered_at: Instant = second.owner.registered_at;
            receiver.issue(copy_owner(&second.owner))?;
            let wrong_checkpoint: Control = Control {
                stop: true,
                epoch: 0,
            };
            assert!(matches!(
                receiver.receive(second, wrong_checkpoint),
                Err(PilotError::InternalState)
            ));
            let series: SeriesReport =
                receiver.finish(SeriesEnd::Failure, Some(PilotError::InternalState));
            let observed: Instant = before_registration
                .checked_add(Duration::from_nanos(offset))
                .ok_or(PilotError::DeadlineOverflow)?;
            let series: SeriesReport = series.complete_at(observed);
            let raw: u128 = observed.duration_since(series.origin()).as_nanos();
            assert_eq!(series.checked_done_elapsed_ns(), ordered.then_some(raw));
            assert_eq!(series.collection_end(), SeriesEnd::Failure);
            assert_eq!(series.end(), SeriesEnd::Failure);
            assert_eq!(
                series
                    .primary_failure()
                    .ok_or(PilotError::InternalState)?
                    .code(),
                "internal_state"
            );
            assert!(series.attempts()[0].report().is_some());
            assert!(series.attempts()[0].timing().is_some());
            assert_eq!(series.attempts()[0].unreported_registration_at(), None);
            assert!(series.attempts()[1].report().is_none());
            assert!(series.attempts()[1].timing().is_none());
            assert_eq!(series.attempts()[1].not_started_cause(), None);
            assert_eq!(
                series.attempts()[1].unreported_registration_at(),
                Some(registered_at)
            );
            assert_eq!(
                series.attempts()[2].not_started_cause(),
                Some(SeriesNotStartedCause::PrimaryFailure)
            );
            assert_eq!(series.attempts()[2].unreported_registration_at(), None);
            assert_eq!(series.admitted_sample_count(), 0);
            assert_eq!(series.eligible_sample_count(), 0);
        }
        Ok::<(), Box<dyn Error>>(())
    })
}

/// A reversed pre-send capture can consume readiness budget without entering
/// Tokio's send method. Keep that distinction through the series receiver.
/// # Errors
/// Preserve socket, clock-fixture and receiving failures.
/// # Panics
/// Require the original refusal, no send call and no invented sample.
#[test]
fn pre_send_capture_refusal_retains_not_invoked_in_series() -> Result<(), Box<dyn Error>> {
    runtime()?.block_on(async {
        use crate::source_policy::observations::{ReadCount, SendReads};

        let mut slot: LiveSlot = sending_slot(context())?;
        let deadline: Instant = Instant::now()
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        tokio::time::timeout(Duration::from_secs(2), slot.socket.writable()).await??;
        let earlier: Instant = deadline
            .checked_sub(Duration::from_nanos(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        let later: Instant = deadline
            .checked_sub(Duration::from_nanos(1))
            .ok_or(PilotError::DeadlineOverflow)?;
        let before: SoftwareClock = SoftwareClock {
            mono: later,
            utc: std::time::SystemTime::UNIX_EPOCH,
            mono_after: earlier,
        };
        let after: SoftwareClock = SoftwareClock {
            mono_after: later,
            ..before
        };
        let (captures, count): (SendReads, ReadCount) = SendReads::fixed_raw(before, after);
        let (_sender, control): (watch::Sender<Control>, watch::Receiver<Control>) =
            watch::channel(Control {
                stop: false,
                epoch: 0,
            });
        let checkpoint: Control =
            crate::attempt_send_observing(&mut slot, deadline, &control, captures);
        assert_eq!(count.reads(), 1);
        assert_eq!(slot.send_attempts, 1);
        assert!(!slot.send_api_invoked);
        assert!(matches!(
            slot.terminal(),
            Some(TerminalOutcome::Io(IoOutcome::PreSendCaptureOrder))
        ));
        let series: SeriesReport = first_terminal_in_series(slot, checkpoint)?;
        let report: &SlotReport = series.attempts()[0]
            .report()
            .ok_or(PilotError::InternalState)?;
        assert_eq!(
            report.send_disposition(),
            crate::SendDisposition::NotInvoked
        );
        assert!(!report.sent());
        assert!(report.confirmed_send_timing().is_none());
        assert!(report.facts().is_none());
        assert_eq!(series.admitted_sample_count(), 0);
        Ok::<(), Box<dyn Error>>(())
    })
}

/// Fault-inject an address-family mismatch after genuine socket construction so
/// Tokio's synchronous send method returns a native error. Model a separate
/// `WouldBlock` return followed by Stop to challenge the unknown-position branch.
/// This tests the report projection, not a valid route or Windows send behavior.
/// # Errors
/// Preserve setup, actual socket error and series receiver failures.
/// # Panics
/// Require entered-unconfirmed calls to avoid both known cancellation positions.
#[cfg(unix)]
#[test]
fn native_send_error_retains_invoked_unconfirmed_in_series() -> Result<(), Box<dyn Error>> {
    runtime()?.block_on(async {
        let mut slot: LiveSlot = sending_slot(context())?;
        let original_peer: SocketAddr = slot.peer;
        slot.peer = SocketAddr::from((Ipv6Addr::LOCALHOST, original_peer.port()));
        let deadline: Instant = Instant::now()
            .checked_add(Duration::from_secs(2))
            .ok_or(PilotError::DeadlineOverflow)?;
        tokio::time::timeout(Duration::from_secs(2), slot.socket.writable()).await??;
        let (_sender, control): (watch::Sender<Control>, watch::Receiver<Control>) =
            watch::channel(Control {
                stop: false,
                epoch: 0,
            });
        let checkpoint: Control = attempt_send(&mut slot, deadline, &control);
        assert!(slot.send_api_invoked);
        assert_eq!(slot.send_attempts, 1);
        assert!(matches!(
            slot.terminal(),
            Some(TerminalOutcome::Io(IoOutcome::Native(_)))
        ));
        let series: SeriesReport = first_terminal_in_series(slot, checkpoint)?;
        let report: &SlotReport = series.attempts()[0]
            .report()
            .ok_or(PilotError::InternalState)?;
        assert_eq!(
            report.send_disposition(),
            crate::SendDisposition::InvokedUnconfirmed
        );
        assert_eq!(report.stop_position(), None);
        assert!(!report.sent());
        assert!(report.confirmed_send_timing().is_none());
        assert!(report.io_cause().is_some());
        assert!(report.facts().is_none());
        assert_eq!(series.admitted_sample_count(), 0);

        // Tokio may return WouldBlock before an OS call. Model that return and
        // the wrapper's entry mark, then transfer Stop through the real receiver.
        // This control claims no observed native WouldBlock or OS call.
        let mut blocked: LiveSlot = sending_slot(context())?;
        blocked.send_api_invoked = true;
        let before: ApplicationClockCapture =
            ApplicationClockCapture::software_only(SoftwareClock::capture());
        let after: ApplicationClockCapture =
            ApplicationClockCapture::software_only(SoftwareClock::capture());
        crate::complete_send(
            &mut blocked,
            Err(std::io::Error::from(std::io::ErrorKind::WouldBlock)),
            crate::SendBracket { before, after },
        );
        assert!(matches!(blocked.phase, crate::Phase::Sending));
        blocked.finish(TerminalOutcome::Stopped);
        let stopped: SeriesReport = first_terminal_in_series(
            blocked,
            Control {
                stop: true,
                epoch: 0,
            },
        )?;
        let pending: &SlotReport = stopped.attempts()[0]
            .report()
            .ok_or(PilotError::InternalState)?;
        assert_eq!(pending.status(), Status::Stopped);
        assert_eq!(
            pending.send_disposition(),
            crate::SendDisposition::InvokedUnconfirmed
        );
        assert_eq!(
            pending.stop_position(),
            Some(crate::StoppedSendPosition::EnteredUnconfirmed)
        );
        assert!(!pending.sent());
        assert!(pending.confirmed_send_timing().is_none());
        assert_eq!(stopped.admitted_sample_count(), 0);
        Ok::<(), Box<dyn Error>>(())
    })
}

/// A stop arriving only at the final reply guard retains a valid completion pair.
/// # Errors
/// Preserve actual fixture and receiving failures.
/// # Panics
/// Require the late stopped completion and clean original receiving custody.
#[test]
fn reply_final_guard_stop_keeps_its_actual_receiving_checkpoint() -> Result<(), Box<dyn Error>> {
    final_guard_transfer_case(FinalGuardPath::Reply, FinalGuardAction::Stop)
}

/// An invalidation arriving at the final reply guard retains a valid completion pair.
/// # Errors
/// Preserve actual fixture and receiving failures.
/// # Panics
/// Require the late stale completion and clean original receiving custody.
#[test]
fn reply_final_guard_invalidation_keeps_its_actual_receiving_checkpoint()
-> Result<(), Box<dyn Error>> {
    final_guard_transfer_case(FinalGuardPath::Reply, FinalGuardAction::Invalidate)
}

/// A time cutoff reached after staging keeps the original timeout checkpoint.
/// # Errors
/// Preserve the actual selected loopback and original receiving refusal.
/// # Panics
/// Require one charged timeout and a truthful original series deadline.
#[test]
fn reply_final_guard_time_cutoff_keeps_its_actual_receiving_checkpoint()
-> Result<(), Box<dyn Error>> {
    final_guard_transfer_case(FinalGuardPath::Reply, FinalGuardAction::TimeCutoff)
}

/// A stop arriving at the concrete sender's final guard remains a stopped completion.
/// # Errors
/// Preserve actual fixture and receiving failures.
/// # Panics
/// Require no native send and the stopped report's actual control checkpoint.
#[test]
fn writable_final_guard_stop_keeps_its_actual_receiving_checkpoint() -> Result<(), Box<dyn Error>> {
    final_guard_transfer_case(FinalGuardPath::Writable, FinalGuardAction::Stop)
}

/// Invalidation at the concrete sender's final guard remains a stale completion.
/// # Errors
/// Preserve actual fixture and receiving failures.
/// # Panics
/// Require no native send and the stale report's actual control checkpoint.
#[test]
fn writable_final_guard_invalidation_keeps_its_actual_receiving_checkpoint()
-> Result<(), Box<dyn Error>> {
    final_guard_transfer_case(FinalGuardPath::Writable, FinalGuardAction::Invalidate)
}

/// A postcommit stop cannot replace the historical header's quiet checkpoint.
/// # Errors
/// Preserve actual fixture, original report and receiving failures.
/// # Panics
/// Require a genuine header to transfer after the later stop, with fresh stop
/// summary and unchanged original facts rather than a rewritten terminal record.
#[test]
fn reply_postcommit_stop_preserves_the_historical_receiving_checkpoint()
-> Result<(), Box<dyn Error>> {
    runtime()?.block_on(async {
        let mut fixture = final_guard_fixture(FinalGuardPath::Reply).await?;
        let quiet = Control {
            stop: false,
            epoch: 0,
        };
        let (sender, mut control) = watch::channel(quiet);
        let handle = ControlHandle { sender };
        let mut receiver = unmanaged_receiver(
            Arc::clone(&fixture.slot.run_context),
            fixture.slot.peer,
            fixture.slot.profile,
        );
        receiver.issue(RequestOwner::from_slot(0, &fixture.slot))?;
        let observed = publish_series_reply_observing(
            &mut fixture.slot,
            &mut control,
            Ok(fixture.staged.take().ok_or(PilotError::InternalState)?),
            fixture.deadline,
            || {},
            || handle.stop(),
        );
        assert!(latest(&mut control).stop);
        assert_eq!(
            fixture.slot.terminal().map(TerminalOutcome::status),
            Some(Status::Header)
        );
        assert_eq!(fixture.slot.received, 1);
        let owner = RequestOwner::from_slot(0, &fixture.slot);
        let report = fixture.slot.into_report(0)?;
        product_ok(
            receiver.receive(Completion { owner, report }, observed),
            "postcommit stop replaced a historical header checkpoint",
        )?;
        assert!(!observed.stop && observed.epoch == 0);
        let end =
            current_series_end(&mut control, fixture.deadline).ok_or(PilotError::InternalState)?;
        assert_eq!(end, SeriesEnd::Stopped);
        let series = receiver.finish(end, None);
        let accepted = series.attempts()[0]
            .report()
            .ok_or(PilotError::InternalState)?;
        assert_eq!(accepted.status(), Status::Header);
        assert_eq!((accepted.received(), accepted.rejected()), (1, 0));
        assert!(accepted.facts().is_some());
        assert!(series.primary_failure().is_none());
        assert!(
            series.attempts()[1..]
                .iter()
                .all(|attempt| attempt.not_started_cause() == Some(SeriesNotStartedCause::Stopped))
        );
        Ok(())
    })
}

/// Prepare genuine managed work with installation preceding binding and send.
/// # Errors
/// Preserve checked configuration, runtime, native receive and staging failures.
/// # Panics
/// Require the selected real datagram to be charged exactly once.
async fn source_configuration_fixture(
    path: FinalGuardPath,
    authority: &mut crate::SourcePolicyAuthority,
    source: &crate::SourceHandle,
) -> Result<FinalGuardFixture, Box<dyn Error>> {
    match path {
        FinalGuardPath::Reply => {
            let (mut slot, deadline) =
                queued_native_reply_configuring(Some(source), None, |peer| {
                    let _installed = authority.install_source_configuration(
                        source,
                        crate::SourceAddressSet::new(&[peer])?,
                    )?;
                    Ok(())
                })
                .await?;
            let mut buffer: [u8; RECEIVE_BYTES] = [0; RECEIVE_BYTES];
            let received: (usize, SocketAddr) =
                tokio::time::timeout(Duration::from_secs(2), slot.socket.recv_from(&mut buffer))
                    .await??;
            let read: SoftwareClock = SoftwareClock::capture();
            let selected: SeriesRead = SeriesRead {
                result: classify_read_result(NativeDatagramPlatform::current(), Ok(received)),
                read: ApplicationClockCapture::software_only(read),
            };
            let limits: FrameLimits =
                FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
            let staged: StagedReply =
                stage_selected_series_reply(&mut slot, selected, &buffer, limits, deadline)
                    .ok_or(PilotError::InternalState)?
                    .map_err(|_| PilotError::InternalState)?;
            Ok(FinalGuardFixture {
                slot,
                staged: Some(staged),
                read_capture: Some([read.mono, read.mono_after]),
                remote: None,
                deadline,
            })
        }
        FinalGuardPath::Writable => {
            let mut fixture = final_guard_fixture(path).await?;
            let _installed = authority.install_source_configuration(
                source,
                crate::SourceAddressSet::new(&[fixture.slot.peer])?,
            )?;
            fixture.slot.policy = crate::source_policy::LivePolicy::from_mode(
                crate::source_policy::SourceMode::Managed(source.bind(fixture.slot.peer)?),
            );
            Ok(fixture)
        }
    }
}

/// Refuse all same-source revision substitutions without consuming the original.
/// # Errors
/// Preserve absence of the genuine header payload.
/// # Panics
/// Reject owner-only, facts-only and joint replacement before cursor advancement.
fn reject_replaced_configuration(
    receiver: &mut SeriesReceiver,
    completed: &Completion,
    observed: Control,
    substituted: Option<&crate::source_policy::SourceContext>,
) -> Result<(), PilotError> {
    for fields in 0..3 {
        let mut wrong = duplicate_header(completed)?;
        if fields != 0 {
            wrong.owner.source_context = substituted.cloned();
        }
        if fields != 1 {
            let TerminalOutcome::Header { facts, .. } = &mut wrong.report.outcome else {
                return Err(PilotError::InternalState);
            };
            facts.source_context = substituted.cloned();
        }
        assert!(matches!(
            receiver.receive(wrong, observed),
            Err(PilotError::InternalState)
        ));
        assert_eq!(receiver.next, 0);
        assert!(
            receiver
                .issued
                .as_ref()
                .is_some_and(|issued| issued.same_request(&completed.owner))
        );
    }
    Ok(())
}

/// Observe original history and exactly-once accounting independently of transfer.
/// # Errors
/// Preserve unexpectedly missing historical facts or issuer configuration.
/// # Panics
/// Require the actual final-guard refusal or the untouched committed neighbor.
fn check_configuration_report(
    report: &SlotReport,
    original: &SourceConfigurationSnapshot,
    path: FinalGuardPath,
    after_commit: bool,
) -> Result<(), PilotError> {
    assert_eq!(
        report.status(),
        if after_commit {
            Status::Header
        } else {
            Status::SourcePolicy
        }
    );
    if after_commit {
        assert_eq!((report.received(), report.rejected()), (1, 0));
        let facts = report.facts().ok_or(PilotError::InternalState)?;
        assert!(
            facts
                .source_configuration()
                .ok_or(PilotError::InternalState)?
                .same_configuration(original)
        );
    } else {
        assert_eq!(
            report.source_policy_refusal(),
            Some(crate::SourcePolicyError::ConfigurationChanged)
        );
        assert_eq!(
            (report.received(), report.rejected()),
            match path {
                FinalGuardPath::Reply => (1, 1),
                FinalGuardPath::Writable => (0, 0),
            }
        );
    }
    Ok(())
}

/// Replace the real installed definition exactly at a managed final guard.
/// # Errors
/// Preserve native setup, configuration issuance and original report transfer.
/// # Panics
/// Require refusal before effect, exact receive accounting and quiet control.
fn source_configuration_guard_case(
    path: FinalGuardPath,
    after_commit: bool,
) -> Result<(), Box<dyn Error>> {
    runtime()?.block_on(async {
        let mut authority = crate::source_policy::isolated_authority(
            crate::SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_secs(1))?,
        )?;
        let source = authority.source(0)?;
        let mut fixture = source_configuration_fixture(path, &mut authority, &source).await?;
        let original = source
            .configuration_snapshot()?
            .ok_or(PilotError::InternalState)?;
        let quiet = Control {
            stop: false,
            epoch: 0,
        };
        let (_sender, mut control) = watch::channel(quiet);
        let mode = crate::source_policy::SourceMode::Managed(source.bind(fixture.slot.peer)?);
        let mut receiver = SeriesReceiver::new(
            Arc::clone(&fixture.slot.run_context),
            fixture.slot.peer,
            fixture.slot.profile,
            &mode,
        );
        receiver.issue(RequestOwner::from_slot(0, &fixture.slot))?;
        let mut replacement = None;
        let change = || {
            replacement = Some(
                authority.replace_source_configuration(&original, original.addresses().clone()),
            );
        };
        let observed = match path {
            FinalGuardPath::Reply => {
                let staged = Ok(fixture.staged.take().ok_or(PilotError::InternalState)?);
                if after_commit {
                    publish_series_reply_observing(
                        &mut fixture.slot,
                        &mut control,
                        staged,
                        fixture.deadline,
                        || {},
                        change,
                    )
                } else {
                    publish_series_reply_observing(
                        &mut fixture.slot,
                        &mut control,
                        staged,
                        fixture.deadline,
                        change,
                        || {},
                    )
                }
            }
            FinalGuardPath::Writable => handle_series_writable_observing(
                &mut fixture.slot,
                &mut control,
                Ok(()),
                fixture.deadline,
                quiet,
                change,
                || {},
            ),
        };
        let current = replacement.ok_or(PilotError::InternalState)??;
        assert!(!original.same_configuration(&current));
        assert!(!observed.stop && observed.epoch == 0);
        if !after_commit {
            check_final_guard_retirement(&fixture, path, Status::SourcePolicy)?;
        }
        let owner = RequestOwner::from_slot(0, &fixture.slot);
        let report = fixture.slot.into_report(0)?;
        check_configuration_report(&report, &original, path, after_commit)?;
        let completed = Completion { owner, report };
        if after_commit {
            let substituted =
                crate::source_policy::SourceMode::Managed(source.bind(receiver.peer)?)
                    .source_context();
            reject_replaced_configuration(
                &mut receiver,
                &completed,
                observed,
                substituted.as_ref(),
            )?;
        }
        // Receiver compares original issuance, never the replacement's live state.
        receiver.receive(completed, observed)?;
        assert_eq!(receiver.next, 1);
        assert!(receiver.issued.is_none());
        Ok(())
    })
}

/// Selected reply refusal preserves its real terminal report and spent budget.
/// # Errors
/// Preserve actual fixture and report-transfer failures.
#[test]
fn source_configuration_final_reply_replacement_preserves_report() -> Result<(), Box<dyn Error>> {
    source_configuration_guard_case(FinalGuardPath::Reply, false)
}

/// Replacement between readiness and final custody prevents native sender entry.
/// # Errors
/// Preserve actual fixture and report-transfer failures.
#[test]
fn source_configuration_final_send_replacement_prevents_send() -> Result<(), Box<dyn Error>> {
    source_configuration_guard_case(FinalGuardPath::Writable, false)
}

/// Later replacement cannot erase committed facts or substitute their revision.
/// # Errors
/// Preserve actual fixture and report-transfer failures.
#[test]
fn source_configuration_postcommit_replacement_preserves_history() -> Result<(), Box<dyn Error>> {
    source_configuration_guard_case(FinalGuardPath::Reply, true)
}

/// Transfer three original timeout owners with distinct scripted endpoints.
/// # Errors
/// Propagate fixture creation, checked time and genuine transfer failures.
/// # Panics
/// Require the last terminal to determine closure without changing history.
fn check_completed_series_close() -> Result<(), PilotError> {
    for (tick, expected) in [(5, None), (6, Some(6)), (7, Some(7))] {
        let shared: Arc<RunClockContext> = context();
        let mut receiver: SeriesReceiver = unmanaged_receiver(Arc::clone(&shared), peer(), None);
        let at = |ns: u64| {
            shared
                .origin
                .checked_add(Duration::from_nanos(ns))
                .ok_or(PilotError::DeadlineOverflow)
        };
        for (index, start, finish) in [(0, 1, 2), (1, 3, 4), (2, 5, 6)] {
            let mut original: Completion = completion(index, Arc::clone(&shared))?;
            original.owner.registered_at = at(start)?;
            original.report.terminal_at = at(finish)?;
            receiver.issue(copy_owner(&original.owner))?;
            receiver.receive(
                original,
                Control {
                    stop: false,
                    epoch: 0,
                },
            )?;
        }
        let series: SeriesReport = receiver
            .finish(SeriesEnd::Completed, None)
            .complete_at(at(tick)?);
        assert_eq!(series.collection_end(), SeriesEnd::Completed);
        assert_eq!(series.done_elapsed_ns(), u128::from(tick));
        assert_eq!(series.checked_done_elapsed_ns(), expected);
        assert_eq!(
            series.end(),
            if expected.is_some() {
                SeriesEnd::Completed
            } else {
                SeriesEnd::Failure
            }
        );
        for (attempt, (start, finish)) in series.attempts().iter().zip([(1, 2), (3, 4), (5, 6)]) {
            let timing: SeriesAttemptTiming = attempt.timing().ok_or(PilotError::InternalState)?;
            assert_eq!(
                (timing.registered_at(), timing.terminal_at()),
                (at(start)?, at(finish)?)
            );
            assert_eq!(
                attempt.report().map(SlotReport::status),
                Some(Status::Timeout)
            );
        }
    }
    Ok(())
}
