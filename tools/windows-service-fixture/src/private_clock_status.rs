// SPDX-License-Identifier: GPL-2.0-only
//! First private status exchange through the serialized laboratory broker.
//! The composed in-memory endpoints model connection custody. They establish
//! no native identity, IPC transport privileges or authority to change time.

use std::{
    cell::Cell,
    convert::Infallible,
    num::NonZeroUsize,
    rc::Rc,
    time::{Duration, Instant},
};

use super::{
    BrokerAvailability, BrokerQueryFault, Clock, InertWorker, InvocationPoll, PrivateStatusIssue,
    ServiceInvocation, StatusReporter, StopNotification, Worker,
};
use crate::{
    LabRole, NativeError,
    broker_clock_change::ClockRevision,
    diagnostics::EventWriter,
    private_clock_wire::{
        AssemblyProgress, Frame, FrameAssembly, FrameError, ReplyWrite, RequestId, decode_reply,
        decode_request, encode_reply, encode_request,
    },
};

#[cfg(windows)]
use crate::broker_clock_change::ReplyRevision;
#[cfg(windows)]
use crate::native_pipe_read::{AttributedStatusRead, FirstReadOrigin, IdentifiedReadError};

/// Finite lifetime of the selected in-memory fixture connection.
const SESSION_SPAN: Duration = Duration::from_secs(5);
/// All inbound frames, including rejected ones, consume this allowance.
const FRAME_BUDGET: u8 = 4;

/// Local connection refusal without raw wire, endpoint or clock details.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SessionFault {
    /// No live connection exists at this admission point.
    Closed,
    /// The fixture principal is outside the private Engine role.
    WrongRole,
    /// A packet arrived with another connection's transport identity.
    ForeignConnection,
    /// The fixed session cutoff elapsed.
    Expired,
    /// The valid request ID repeats or precedes one already consumed.
    Replayed,
    /// The sender has no unused representable next ID.
    IdExhausted,
    /// Bounded wire admission or reply correlation refused.
    Frame(FrameError),
    /// The exact revision behind a positive reply retired before submission or consumption.
    ClockRevisionWithdrawn,
    /// The received, correlated frame differs from the completed broker response.
    ReplyMismatch,
    /// A reply write was issued twice or completed with an invalid count.
    WriteProgress,
}

/// Exact identity and monotonic open state shared by the two fixture endpoints.
type Connection = Rc<Cell<bool>>;

/// One borrowed inbound frame along with its out-of-band connection identity.
#[derive(Clone, Copy)]
struct Delivery<'a> {
    /// The transport-supplied connection, never parsed from JSON.
    connection: &'a Connection,
    /// Complete bounded frame candidate checked at the receiving endpoint.
    bytes: &'a [u8],
}

/// A reply published by the actual receiver with its original transport identity.
struct Reply {
    /// Connection retained independently of the encoded request ID.
    connection: Connection,
    /// The immutable bounded response.
    frame: Frame,
    /// Original awake revision behind a positive reply.
    positive_revision: Option<ClockRevision<'static>>,
}

/// Check only the original positive decision with the mailbox that issued it.
/// # Errors
/// Refuses a withdrawn revision without acquiring or substituting its successor.
fn require_current_positive(revision: Option<&ClockRevision<'static>>) -> Result<(), SessionFault> {
    if revision.is_some_and(|original: &ClockRevision<'static>| !original.admits()) {
        return Err(SessionFault::ClockRevisionWithdrawn);
    }
    Ok(())
}

/// Fixed Engine sender for one in-memory private connection.
struct EngineStatusClient {
    /// The connection supplied by the fixture composer.
    connection: Connection,
    /// Positive ordered ID to issue once, or permanent numeric exhaustion.
    next: Option<u64>,
}

impl EngineStatusClient {
    /// Complete the ordinary exchange without releasing its intermediate reply.
    /// The result describes the broker's decision and carries no freshness lease.
    /// # Errors
    /// Refuses foreign or expired custody before delivery and rechecks the
    /// original owner and positive revision before making the result visible.
    fn read_availability<
        R: StatusReporter<Error = NativeError>,
        C: Clock,
        P: Worker,
        W: EventWriter,
    >(
        &mut self,
        receiver: &mut BrokerStatusSession<'_, R, C, P, W>,
    ) -> Result<BrokerAvailability, SessionFault> {
        receiver.check_client_edge(&self.connection)?;
        let pending: PendingStatus<'_> = self.request()?;
        let reply: Reply = receiver.receive(pending.delivery())?;
        let available: bool = receiver.resolve_reply(pending, reply)?;
        Ok(if available {
            BrokerAvailability::Available
        } else {
            BrokerAvailability::Unavailable
        })
    }

    /// Encode one actual request and retain exclusive custody until its reply resolves.
    /// # Errors
    /// Refuses closed custody or exhausted/invalid local request identity.
    fn request(&mut self) -> Result<PendingStatus<'_>, SessionFault> {
        if !self.connection.get() {
            return Err(SessionFault::Closed);
        }
        let next: u64 = self.next.ok_or(SessionFault::IdExhausted)?;
        let id: RequestId = RequestId::new(next).map_err(SessionFault::Frame)?;
        self.next = next.checked_add(1);
        Ok(PendingStatus {
            client: self,
            id,
            frame: encode_request(id),
        })
    }
}

/// One outstanding request. Resolving or discarding it never refunds its ID.
struct PendingStatus<'a> {
    /// Exclusive sender borrow forbids a second simultaneous pending request.
    client: &'a mut EngineStatusClient,
    /// The expected same-connection correlation ID.
    id: RequestId,
    /// Actual bytes emitted by the Engine sender.
    frame: Frame,
}

impl PendingStatus<'_> {
    /// Carry this request's bytes over the same local connection.
    fn delivery(&self) -> Delivery<'_> {
        Delivery {
            connection: &self.client.connection,
            bytes: self.frame.as_bytes(),
        }
    }

    /// Consume exactly one actual reply delivery on the pending request's connection.
    /// # Errors
    /// Refuses closed or foreign custody and malformed or miscorrelated bytes.
    fn resolve_delivery(self, delivery: Delivery<'_>) -> Result<bool, SessionFault> {
        if !self.client.connection.get() {
            return Err(SessionFault::Closed);
        }
        if !Rc::ptr_eq(&self.client.connection, delivery.connection) {
            return Err(SessionFault::ForeignConnection);
        }
        decode_reply(delivery.bytes, self.id).map_err(SessionFault::Frame)
    }
}

/// Receiver owns one exclusive borrow of the broker, original clock and Stop source.
struct BrokerStatusSession<
    'a,
    R: StatusReporter<Error = NativeError>,
    C: Clock,
    P: Worker = InertWorker,
    W: EventWriter = Infallible,
> {
    /// Independent identity of this in-memory transport.
    connection: Connection,
    /// Real acknowledged and serialized broker owner.
    owner: &'a mut ServiceInvocation<R, P, W>,
    /// The same monotonic observation provider the invocation uses.
    clock: &'a mut C,
    /// The original fixture notification bound at the composition boundary.
    stop: &'a StopNotification,
    /// Absolute initial cutoff from the owner's admitted time.
    cutoff: Instant,
    /// Monotonically consumed valid request IDs.
    last: Option<RequestId>,
    /// Charged for every delivered frame before its bytes are interpreted.
    remaining: u8,
}

impl<'a, R: StatusReporter<Error = NativeError>, C: Clock, P: Worker, W: EventWriter>
    BrokerStatusSession<'a, R, C, P, W>
{
    /// Compose one Engine sender and one real broker receiver under this exact owner.
    /// The in-memory fixture role is selected by trusted test composition.
    /// # Errors
    /// Refuses wrong role, reused ownership, unavailable owner or unrepresentable cutoff.
    fn open(
        owner: &'a mut ServiceInvocation<R, P, W>,
        clock: &'a mut C,
        stop: &'a StopNotification,
        peer: LabRole,
    ) -> Result<(Self, EngineStatusClient), SessionFault> {
        if peer != LabRole::Engine {
            return Err(SessionFault::WrongRole);
        }
        if owner.private_status_issue == PrivateStatusIssue::Issued {
            return Err(SessionFault::Closed);
        }
        let now: Instant = owner
            .broker_status_edge(clock, stop, None)
            .map_err(Self::owner_fault)?;
        let cutoff: Instant = now.checked_add(SESSION_SPAN).ok_or(SessionFault::Expired)?;
        let session: Self = Self::issue(owner, clock, stop, cutoff);
        let client: EngineStatusClient = EngineStatusClient {
            connection: Rc::clone(&session.connection),
            next: Some(1),
        };
        Ok((session, client))
    }

    /// Install one session after the owner checked admission and selected its cutoff.
    fn issue(
        owner: &'a mut ServiceInvocation<R, P, W>,
        clock: &'a mut C,
        stop: &'a StopNotification,
        cutoff: Instant,
    ) -> Self {
        owner.private_status_issue = PrivateStatusIssue::Issued;
        Self {
            connection: Rc::new(Cell::new(true)),
            owner,
            clock,
            stop,
            cutoff,
            last: None,
            remaining: FRAME_BUDGET,
        }
    }

    /// Deliver one complete record through the same owner as fragmented transfers.
    /// # Errors
    /// Refuses wrong owner, malformed input, replay, closed admission or expired cutoff.
    fn receive(&mut self, delivery: Delivery<'_>) -> Result<Reply, SessionFault> {
        let mut inbound: InboundStatus<'_, 'a, R, C, P, W> =
            self.begin_receive(delivery.connection)?;
        inbound
            .complete_fragment(delivery.bytes)?
            .ok_or(SessionFault::Frame(FrameError::Length))
    }

    /// Reserve one receive under the original transport identity.
    /// The receiver stays exclusively borrowed until this frame resolves or is abandoned.
    /// # Errors
    /// Refuses a closed, exhausted or foreign connection.
    fn begin_receive(
        &mut self,
        connection: &Connection,
    ) -> Result<InboundStatus<'_, 'a, R, C, P, W>, SessionFault> {
        if !self.connection.get() {
            return Err(SessionFault::Closed);
        }
        let Some(remaining) = self.remaining.checked_sub(1) else {
            self.close();
            return Err(SessionFault::Closed);
        };
        self.remaining = remaining;
        if !Rc::ptr_eq(&self.connection, connection) {
            return Err(SessionFault::ForeignConnection);
        }
        Ok(InboundStatus {
            receiver: self,
            assembly: Some(FrameAssembly::request()),
        })
    }

    /// Check the original time and control owners before taking more completed bytes.
    /// # Errors
    /// Retires the connection and returns the original service or session refusal.
    fn check_receive_edge(&mut self) -> Result<(), SessionFault> {
        if let Err(fault) = self
            .owner
            .broker_status_edge(self.clock, self.stop, Some(self.cutoff))
        {
            self.close();
            return Err(Self::owner_fault(fault));
        }
        Ok(())
    }

    /// Observe the exact client's live connection and its original cutoff.
    /// # Errors
    /// Refuses closed, foreign, stopped or expired custody.
    fn check_client_edge(&mut self, connection: &Connection) -> Result<(), SessionFault> {
        if !connection.get() {
            return Err(SessionFault::Closed);
        }
        if !Rc::ptr_eq(connection, &self.connection) {
            return Err(SessionFault::ForeignConnection);
        }
        self.check_receive_edge()
    }

    /// Correlate one complete reply before observing its original owner and cutoff.
    /// # Errors
    /// Refuses invalid correlation, expired or closed custody, or withdrawal
    /// of the original positive revision at the final owner observation.
    fn resolve_reply(
        &mut self,
        pending: PendingStatus<'_>,
        reply: Reply,
    ) -> Result<bool, SessionFault> {
        let Reply {
            connection,
            frame,
            positive_revision,
        } = reply;
        let available: bool = pending.resolve_delivery(Delivery {
            connection: &connection,
            bytes: frame.as_bytes(),
        })?;
        // The owner observation can withdraw the revision that produced the reply.
        self.check_client_edge(&connection)?;
        require_current_positive(positive_revision.as_ref())?;
        Ok(available)
    }

    /// Reserve the producer's exact reply for one serialized delivery.
    /// # Errors
    /// Refuses closed or foreign custody and checks the original service and cutoff.
    fn begin_reply(
        &mut self,
        reply: Reply,
    ) -> Result<OutboundStatus<'_, 'a, R, C, P, W>, SessionFault> {
        if !self.connection.get() {
            return Err(SessionFault::Closed);
        }
        if !Rc::ptr_eq(&self.connection, &reply.connection) {
            return Err(SessionFault::ForeignConnection);
        }
        self.check_receive_edge()?;
        let Reply {
            connection,
            frame,
            positive_revision,
        } = reply;
        Ok(OutboundStatus {
            receiver: self,
            connection,
            write: ReplyWrite::new(frame),
            positive_revision,
        })
    }

    /// Check the completed frame and take the final guarded availability decision.
    /// # Errors
    /// Refuses invalid schema, replay or loss of the original currentness guard.
    fn dispatch(&mut self, frame: &Frame) -> Result<Reply, SessionFault> {
        let id: RequestId = decode_request(frame.as_bytes()).map_err(SessionFault::Frame)?;
        if self.last.is_some_and(|previous: RequestId| id <= previous) {
            return Err(SessionFault::Replayed);
        }
        self.last = Some(id);
        let positive_revision: Option<ClockRevision<'static>> = match self
            .owner
            .broker_available_revision_before(self.clock, self.stop, Some(self.cutoff))
        {
            Ok(availability) => availability,
            Err(fault) => {
                self.close();
                return Err(Self::owner_fault(fault));
            }
        };
        Ok(Reply {
            connection: Rc::clone(&self.connection),
            frame: encode_reply(id, positive_revision.is_some()),
            positive_revision,
        })
    }

    /// Keep connection expiry distinct from service lifecycle closure.
    fn owner_fault(fault: BrokerQueryFault) -> SessionFault {
        match fault {
            BrokerQueryFault::ServiceClosed => SessionFault::Closed,
            BrokerQueryFault::SessionExpired => SessionFault::Expired,
        }
    }

    /// Retire delivery and any unconsumed reply without touching worker custody.
    fn close(&self) {
        self.connection.set(false);
    }
}

/// One bounded broker response. The transport keeps any pending native
/// operation independently until it observes a terminal result.
#[must_use = "dropping an incomplete reply retires its connection"]
struct OutboundStatus<
    'session,
    'owner,
    R: StatusReporter<Error = NativeError>,
    C: Clock,
    P: Worker = InertWorker,
    W: EventWriter = Infallible,
> {
    /// Owns the original clock, closure, cutoff and serialization.
    receiver: &'session mut BrokerStatusSession<'owner, R, C, P, W>,
    /// Original connection independently retained through reply correlation.
    connection: Connection,
    /// Exact reply and the one active fragment's progress.
    write: ReplyWrite,
    /// Original positive revision held through the last consumer observation.
    positive_revision: Option<ClockRevision<'static>>,
}

impl<R: StatusReporter<Error = NativeError>, C: Clock, P: Worker, W: EventWriter>
    OutboundStatus<'_, '_, R, C, P, W>
{
    /// Offer a nonempty prefix of the remaining response. The caller submits
    /// the exact bytes once and reports only its actual terminal write count.
    /// # Errors
    /// Refuses a second unaccounted write, a complete reply or lost currentness.
    fn next_write(&mut self, limit: NonZeroUsize) -> Result<&[u8], SessionFault> {
        let _extent: NonZeroUsize = self.reserve_write(limit)?;
        self.write
            .pending_bytes()
            .ok_or(SessionFault::WriteProgress)
    }

    /// Guard and reserve an exact nonempty response range before submission.
    /// # Errors
    /// Refuses a second unaccounted write, a complete reply or lost currentness.
    fn reserve_write(&mut self, limit: NonZeroUsize) -> Result<NonZeroUsize, SessionFault> {
        if !self.receiver.connection.get() {
            return Err(SessionFault::Closed);
        }
        if !self.write.can_reserve() {
            return Err(SessionFault::WriteProgress);
        }
        self.check_reply_edge()?;
        self.write
            .reserve(limit)
            .map_err(|_| SessionFault::WriteProgress)
    }

    /// Charge only actual bytes and report whether the complete frame was written.
    /// # Errors
    /// Retires the connection on an ambiguous count or loss of original currentness.
    fn complete_write(&mut self, count: usize) -> Result<bool, SessionFault> {
        if self.write.complete(count).is_err() {
            self.receiver.close();
            return Err(SessionFault::WriteProgress);
        }
        if !self.receiver.connection.get() {
            return Err(SessionFault::Closed);
        }
        self.receiver.check_receive_edge()?;
        Ok(self.write.is_complete())
    }

    /// Resolve only the complete response read from this fixture stream.
    /// # Errors
    /// Refuses incomplete delivery, lost currentness, wrong connection or ID,
    /// and any change to the completed frame.
    fn resolve_received(
        mut self,
        pending: PendingStatus<'_>,
        received: &Frame,
    ) -> Result<bool, SessionFault> {
        let available: bool = self.decode_received(pending, received)?;
        self.check_reply_edge()?;
        Ok(available)
    }

    /// Recheck the original revision after observing the service at each new
    /// submission and at consumption. Already submitted bytes keep their custody.
    /// # Errors
    /// Service or cutoff loss closes the stream. Withdrawal closes an incomplete
    /// stream, but a fully accounted reply still permits a genuinely new request.
    fn check_reply_edge(&mut self) -> Result<(), SessionFault> {
        self.receiver.check_receive_edge()?;
        let result: Result<(), SessionFault> =
            require_current_positive(self.positive_revision.as_ref());
        if result.is_err() && !self.write.is_complete() {
            self.receiver.close();
        }
        result
    }

    /// Decode within current logical custody while retaining the final publication guard.
    /// # Errors
    /// Refuses incomplete delivery, lost currentness, wrong connection or ID,
    /// and any change to the completed frame.
    fn decode_received(
        &mut self,
        pending: PendingStatus<'_>,
        received: &Frame,
    ) -> Result<bool, SessionFault> {
        if !self.receiver.connection.get() {
            return Err(SessionFault::Closed);
        }
        if !self.write.is_complete() {
            return Err(SessionFault::WriteProgress);
        }
        self.receiver.check_receive_edge()?;
        let available: bool = pending.resolve_delivery(Delivery {
            connection: &self.connection,
            bytes: received.as_bytes(),
        })?;
        // Correlation alone cannot bind a decoded decision to this write.
        // In particular, an unavailable reply has no positive revision to recheck.
        if !self.write.matches_frame(received) {
            return Err(SessionFault::ReplyMismatch);
        }
        Ok(available)
    }
}

impl<R: StatusReporter<Error = NativeError>, C: Clock, P: Worker, W: EventWriter> Drop
    for OutboundStatus<'_, '_, R, C, P, W>
{
    /// Uncertain delivery retires the stream. A partial reply cannot be restarted.
    fn drop(&mut self) {
        if !self.write.is_complete() {
            self.receiver.close();
        }
    }
}

/// One admitted receive. The trusted fixture transport supplies only bytes
/// already delivered on the connection admitted by the session.
struct InboundStatus<
    'session,
    'owner,
    R: StatusReporter<Error = NativeError>,
    C: Clock,
    P: Worker = InertWorker,
    W: EventWriter = Infallible,
> {
    /// The exact receiving session remains exclusively reserved during assembly.
    receiver: &'session mut BrokerStatusSession<'owner, R, C, P, W>,
    /// Incomplete frame storage. Its absence marks a resolved receive.
    assembly: Option<FrameAssembly>,
}

impl<R: StatusReporter<Error = NativeError>, C: Clock, P: Worker, W: EventWriter>
    InboundStatus<'_, '_, R, C, P, W>
{
    /// Drive one service step while this receive retains exclusive custody.
    /// A live connection can shorten a Running wait. Closure retires just the
    /// local input and preserves the service's own progress or cleanup result.
    fn poll_broker(&mut self) -> InvocationPoll {
        let receiver: &mut BrokerStatusSession<'_, R, C, P, W> = self.receiver;
        let poll: InvocationPoll = receiver.owner.poll(receiver.clock, receiver.stop);
        if receiver.connection.get()
            && let InvocationPoll::Pending(wait) = poll
            && let Some(remaining) = receiver
                .owner
                .broker_status_wait(receiver.stop, receiver.cutoff)
        {
            return InvocationPoll::Pending(wait.min(remaining));
        }
        receiver.close();
        self.assembly = None;
        poll
    }

    /// Record one nonempty, contiguous completion from the admitted fixture connection.
    /// A partial frame provides no reply and keeps the original session cutoff.
    /// # Errors
    /// Refuses a resolved receive, invalid framing, changed control, or failed dispatch.
    /// Empty or ambiguous framing retires the connection. A schema refusal after
    /// an exact envelope leaves the next boundary known.
    fn complete_fragment(&mut self, bytes: &[u8]) -> Result<Option<Reply>, SessionFault> {
        let assembly: FrameAssembly = self.assembly.take().ok_or(SessionFault::Closed)?;
        self.receiver.check_receive_edge()?;
        match assembly.push(bytes) {
            Ok(AssemblyProgress::Pending(assembly)) => {
                self.assembly = Some(assembly);
                Ok(None)
            }
            Ok(AssemblyProgress::Complete(frame)) => self.receiver.dispatch(&frame).map(Some),
            Err(error) => {
                self.receiver.close();
                Err(SessionFault::Frame(error))
            }
        }
    }
}

impl<R: StatusReporter<Error = NativeError>, C: Clock, P: Worker, W: EventWriter> Drop
    for InboundStatus<'_, '_, R, C, P, W>
{
    /// Retire undecided boundaries rather than restarting a partial request.
    fn drop(&mut self) {
        if self.assembly.is_some() {
            self.receiver.close();
        }
    }
}

impl<R: StatusReporter<Error = NativeError>, C: Clock, P: Worker, W: EventWriter> Drop
    for BrokerStatusSession<'_, R, C, P, W>
{
    /// Loss of the local receiver also retires the shared transport binding.
    fn drop(&mut self) {
        self.close();
    }
}

/// Historical evidence from the test-only native first-read invocation.
#[cfg(windows)]
#[derive(Default)]
pub(super) struct NativeStatusObservation {
    /// Synchronous same-handle attribution returned, even if currentness later closed.
    pub(super) capture_observed: bool,
    /// The full write was confirmed while the original decision and connection were current.
    pub(super) reply_written: bool,
    /// The eligible receiver outcome, if an attributed or refused read was forwarded.
    pub(super) outcome: Option<NativeStatusOutcome>,
}

/// Outcome of the actual first-read fixture, retained before any reply write.
#[cfg(windows)]
pub(super) enum NativeStatusOutcome {
    /// The correlated encoded reply produced by the bounded availability receiver.
    Reply(Frame),
    /// The original caller could not be matched after the native read settled.
    Identity(IdentifiedReadError),
    /// The original session or frame failed bounded receiver admission.
    Receive(SessionFault),
}

/// The guarded receiver's one native reply under its original accept cutoff.
#[cfg(windows)]
pub(crate) struct NativeStatusReply {
    /// Mandatory original bytes/token custody from this receiver invocation.
    read: AttributedStatusRead,
    /// Exact encoded availability for the attributed request.
    frame: Frame,
    /// Original connection cutoff, even if Stop or local expiry arrives next.
    cutoff: Instant,
    /// The exact revision behind a positive reply. An unavailable reply carries none.
    positive_revision: Option<ClockRevision<'static>>,
}

/// Exact bounded reply representation selected by the receiver, independent of its sender.
/// No clone or public constructor can replace the selected decision or correlation.
struct ReplyFrameBinding {
    /// Fixed initialized storage; no payload-sized allocation or digest is involved.
    bytes: [u8; crate::private_clock_wire::MAX_FRAME_LEN],
    /// Exact extent guaranteed by the private Frame representation.
    len: usize,
}

impl ReplyFrameBinding {
    /// Retain the exact receiver-produced frame under its existing fixed-storage invariant.
    fn from_frame(frame: &Frame) -> Self {
        let bytes: &[u8] = frame.as_bytes();
        let mut expected: [u8; crate::private_clock_wire::MAX_FRAME_LEN] =
            [0; crate::private_clock_wire::MAX_FRAME_LEN];
        expected[..bytes.len()].copy_from_slice(bytes);
        Self {
            bytes: expected,
            len: bytes.len(),
        }
    }

    /// Admit only the complete unchanged representation, including decision and request ID.
    fn matches(&self, proposed: &[u8]) -> bool {
        proposed == &self.bytes[..self.len]
    }
}

/// Single original attribution transferred into the native reply owner.
/// Neither a marker nor raw reply bytes can construct this custody.
#[cfg(windows)]
#[must_use = "retain original request custody through final confirmation or native retirement"]
pub(crate) struct ReplyCustody {
    /// Exact encoded reply selected alongside this original request attribution.
    frame: ReplyFrameBinding,
    /// Original completed bytes, server/read identity and captured query-only token.
    read: AttributedStatusRead,
    /// The connection's original finite deadline.
    cutoff: Instant,
    /// Producer's original positive revision; unavailable conveys none.
    positive_revision: Option<ClockRevision<'static>>,
}

#[cfg(windows)]
impl NativeStatusReply {
    /// Transfer inert bytes separately from the single original attribution.
    pub(crate) fn into_parts(self) -> (Frame, ReplyCustody) {
        let frame: ReplyFrameBinding = ReplyFrameBinding::from_frame(&self.frame);
        (
            self.frame,
            ReplyCustody {
                frame,
                read: self.read,
                cutoff: self.cutoff,
                positive_revision: self.positive_revision,
            },
        )
    }
}

#[cfg(windows)]
impl ReplyCustody {
    /// Require the exact encoded decision and correlation selected by this receiver.
    pub(crate) fn matches_reply(&self, proposed: &[u8]) -> bool {
        self.frame.matches(proposed)
    }

    /// Original connection cutoff, never renewed by handoff.
    pub(crate) const fn cutoff(&self) -> Instant {
        self.cutoff
    }

    /// Preserve the exact positive producer revision at every reply boundary.
    pub(crate) fn positive_revision(&self) -> Option<ReplyRevision> {
        self.positive_revision
            .as_ref()
            .map(ClockRevision::for_status_reply)
    }

    /// Require this native server/read slot and the same original captured token.
    /// # Errors
    /// Refuse cross-connection custody or changed/unavailable token observations.
    pub(crate) fn require_origin(
        &self,
        origin: &FirstReadOrigin,
    ) -> Result<(), IdentifiedReadError> {
        self.read.require_origin(origin)
    }

    /// Challenge the original token at a controlled final write boundary.
    #[cfg(test)]
    pub(crate) fn withdraw_generation_for_test(&mut self) {
        self.read.withdraw_reply_generation_for_test();
    }
}

#[cfg(windows)]
impl<R: StatusReporter<Error = NativeError>, P: Worker, W: EventWriter> ServiceInvocation<R, P, W> {
    /// Consume a single attributed result from this invocation's Running poll.
    /// Partial frames retire this receiver without issuing another native read.
    pub(super) fn receive_native_status(
        &mut self,
        clock: &mut impl Clock,
        stop: &StopNotification,
        read: Result<AttributedStatusRead, IdentifiedReadError>,
    ) -> Option<NativeStatusReply> {
        let outcome: NativeStatusOutcome = match read {
            Ok(read) => match self.dispatch_native_status(clock, stop, read) {
                Ok(reply) => return Some(reply),
                Err(outcome) => outcome,
            },
            Err(error) => NativeStatusOutcome::Identity(error),
        };
        self.native_status.outcome = Some(outcome);
        None
    }

    /// Preserve the exact decision as history after submitting or fencing its write.
    pub(super) fn record_native_status_reply(&mut self, frame: Frame) {
        self.native_status.outcome = Some(NativeStatusOutcome::Reply(frame));
    }

    /// Apply the original accept cutoff to the common bounded status receiver.
    ///
    /// # Errors
    /// Refuses absent, used or expired custody, a changed caller token, and
    /// incomplete or invalid frames.
    fn dispatch_native_status<C: Clock>(
        &mut self,
        clock: &mut C,
        stop: &StopNotification,
        mut read: AttributedStatusRead,
    ) -> Result<NativeStatusReply, NativeStatusOutcome> {
        if self.private_status_issue == PrivateStatusIssue::Issued {
            return Err(NativeStatusOutcome::Receive(SessionFault::Closed));
        }
        let cutoff: Instant = self
            .connection_cutoff
            .ok_or(NativeStatusOutcome::Receive(SessionFault::Closed))?;
        self.broker_status_edge(clock, stop, Some(cutoff))
            .map_err(|fault: BrokerQueryFault| {
                NativeStatusOutcome::Receive(BrokerStatusSession::<R, C, P, W>::owner_fault(fault))
            })?;
        let bytes: &[u8] = read
            .current_bytes()
            .map_err(NativeStatusOutcome::Identity)?;
        let mut session: BrokerStatusSession<'_, R, C, P, W> =
            BrokerStatusSession::issue(self, clock, stop, cutoff);
        let connection: Connection = Rc::clone(&session.connection);
        let reply: Reply = session
            .receive(Delivery {
                connection: &connection,
                bytes,
            })
            .map_err(NativeStatusOutcome::Receive)?;
        // The broker has only observed its read-only availability state. A
        // changed caller token during dispatch must prevent reply publication.
        read.finish_dispatch()
            .map_err(NativeStatusOutcome::Identity)?;
        Ok(NativeStatusReply {
            read,
            frame: reply.frame,
            cutoff,
            positive_revision: reply.positive_revision,
        })
    }
}

#[path = "private_clock_status_tests.rs"]
mod tests;
