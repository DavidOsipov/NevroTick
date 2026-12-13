// SPDX-License-Identifier: GPL-2.0-only
//! Observe the original Engine read and Broker write on both sides of withdrawal.
//! These are same-process Windows fixture operations, without clock effects.

use super::{
    BrokerClockChanges, BrokerStatusSession, ClockRevision, ControlDisposition, EngineStatusClient,
    Error, Instant, NativeCancel, NativeIngressExit, NativePipeRead, NativePipeWorker,
    NativePipeWorkerError, NativeReadError, NativeReadPoll, NativeReadStart, NativeWriteStart,
    Reporter, RetiredRead, ScriptClock, SessionFault, StopNotification, deliver,
    native_fixture_result, native_read_feeds_broker, wait_for_native_read,
};
use crate::native_pipe_write::NativeWriteError;

/// Independent v1.0 positive response to the first request on this connection.
const EXPECTED: &[u8; 34] =
    b"\x01\x00\x02\x00\x12\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00{\"available\":true}";

/// The one interruption allowed in a fresh invocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Scenario {
    /// No notice. All three fragments must reach the original caller.
    Live,
    /// After observing the first pending peer read.
    Read,
    /// After preparing the second write slot, before its revision check.
    Prepared,
    /// After issuing the header, before collecting either operation.
    Header,
    /// After issuing the last two bytes, before collecting either operation.
    Tail,
}

/// Which actual guard refused the original revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    /// No new fragment may be reserved.
    Reservation,
    /// The peer read exists but the writer is not yet entered.
    Posted,
    /// The slot is prepared but no native operation is outstanding.
    Slot,
    /// The completed and correlated frame lost currency.
    Confirmation,
}

/// Observe cancellation and physical retirement separately on the original read.
#[derive(Debug, Eq, PartialEq)]
struct Cancellation {
    /// Original cancellation result, including its Windows failure.
    request: Result<NativeCancel, NativeReadError>,
    /// The same slot must stay occupied until terminal readback.
    retained: bool,
    /// Absent on an unconfirmed operation or observation failure.
    terminal: Option<RetiredRead>,
}

/// Observations from a single reply. No value here grants admission.
pub(super) struct Trial {
    /// Chosen interleaving, independent of observed refusal.
    scenario: Scenario,
    /// Successfully posted reads observed pending before issue.
    reads: usize,
    /// Extent submitted while both operations still occupied their slots.
    submitted: usize,
    /// Actual prefix both read back and charged by `complete_write`.
    charged: usize,
    /// Delivered notice on the original mailbox.
    notified: bool,
    /// Actual refusal captured before diagnostic conversion.
    refusal: Option<Refusal>,
    /// Whether a pending read required and obtained physical cancellation.
    cancelled: Option<Cancellation>,
}

impl Trial {
    /// Start with no observed operation or notice.
    pub(super) const fn new(scenario: Scenario) -> Self {
        Self {
            scenario,
            reads: 0,
            submitted: 0,
            charged: 0,
            notified: false,
            refusal: None,
            cancelled: None,
        }
    }

    /// Require a queued read and an independent pending poll on the same handle.
    /// # Errors
    /// Refuse an immediate or already completed read before injecting a notice.
    pub(super) fn posted(
        &mut self,
        start: &NativeReadStart,
        reader: &mut NativePipeRead,
    ) -> Result<(), Box<dyn Error>> {
        if !matches!(start, NativeReadStart::Queued)
            || !matches!(
                native_fixture_result(reader.poll())?,
                NativeReadPoll::Pending
            )
        {
            return Err("split reply required a live pending read".into());
        }
        self.reads += 1;
        Ok(())
    }

    /// Use the actual time-change path once, without stopping or resampling.
    pub(super) fn interrupt(
        &mut self,
        point: Scenario,
        mailbox: &'static BrokerClockChanges,
        stop: &StopNotification,
    ) {
        let offset: usize = match point {
            Scenario::Live => return,
            Scenario::Read | Scenario::Header => 0,
            Scenario::Prepared => 16,
            Scenario::Tail => 32,
        };
        if self.scenario == point && self.charged == offset && !self.notified {
            let control: ControlDisposition = deliver(Some(mailbox), stop, 0x10, 0);
            self.notified = control.status == 0 && control.wake;
        }
    }

    /// Retain the observed refusal independently of the subsequent cleanup.
    /// # Errors
    /// Preserve all session failures. Only a withdrawn revision identifies this edge.
    pub(super) fn observe<T>(
        &mut self,
        result: Result<T, SessionFault>,
        at: Refusal,
    ) -> Result<T, Box<dyn Error>> {
        if matches!(result, Err(SessionFault::ClockRevisionWithdrawn)) {
            self.refusal = Some(at);
        }
        native_fixture_result(result)
    }

    /// Distinguish original-slot withdrawal from a failed system call.
    pub(super) fn observe_slot(
        &mut self,
        result: &Result<NativeWriteStart, NativePipeWorkerError>,
    ) {
        if matches!(result, Err(NativePipeWorkerError::ClockRevisionWithdrawn)) {
            self.refusal = Some(Refusal::Slot);
        }
    }

    /// Count only original submitted storage still owned before collection.
    /// Inline completion also retains this storage until the poll consumes it.
    pub(super) fn issued(&mut self, occupied: bool, span: usize) {
        if occupied {
            self.submitted += span;
        }
    }

    /// Compare each physically completed prefix with the independent wire literal.
    /// # Errors
    /// Reject any missing, substituted or excess bytes without charging them here.
    pub(super) fn collected(&mut self, bytes: &[u8], written: usize) -> Result<(), Box<dyn Error>> {
        let end: usize = self
            .charged
            .checked_add(bytes.len())
            .ok_or("reply prefix overflow")?;
        if EXPECTED.get(self.charged..end) != Some(bytes) {
            return Err("unexpected split response bytes".into());
        }
        if written != end {
            return Err("writer did not charge the exact physical reply prefix".into());
        }
        self.charged = end;
        Ok(())
    }

    /// Observe request and completion separately even on a cancellation error.
    pub(super) fn retire(&mut self, reader: &mut NativePipeRead) {
        if reader.is_pending() {
            let request: Result<NativeCancel, NativeReadError> = reader.request_cancel();
            let retained: bool = reader.is_pending();
            if let Err(error) = request {
                use std::io::Write;
                let _diagnostic: std::io::Result<()> = writeln!(
                    std::io::stderr().lock(),
                    "split reply cancellation failed: {error:?}"
                );
            }
            let terminal: Option<RetiredRead> = match wait_for_native_read(reader) {
                Ok(NativeReadPoll::Cancelled) => Some(RetiredRead::Cancelled),
                Ok(NativeReadPoll::Disconnected) => Some(RetiredRead::Disconnected),
                Ok(NativeReadPoll::Data(bytes)) => Some(RetiredRead::Discarded {
                    len: bytes.as_bytes().len(),
                }),
                Ok(NativeReadPoll::Pending) | Err(_) => None,
            };
            self.cancelled = Some(Cancellation {
                request,
                retained,
                terminal,
            });
        }
    }

    /// Check the observable result before Stop can retire either original owner.
    /// # Errors
    /// Return the actual unexpected failure or an incomplete exercise.
    /// Report mismatches through the owner so it can drain before the test fails.
    pub(super) fn verify(
        self,
        result: Result<bool, Box<dyn Error>>,
        session: &mut BrokerStatusSession<'_, Reporter, ScriptClock<'_>, NativePipeWorker>,
        client: &EngineStatusClient,
        reader: &NativePipeRead,
        cutoff: Instant,
    ) -> Result<(), Box<dyn Error>> {
        if reader.is_pending() || session.owner.worker.reply_occupied()? {
            return Err("split reply did not retire its original operations".into());
        }
        let retired: Option<Cancellation> = Some(Cancellation {
            request: Ok(NativeCancel::Requested),
            retained: true,
            terminal: Some(RetiredRead::Cancelled),
        });
        let (reads, bytes, refusal, cancelled): (
            usize,
            usize,
            Option<Refusal>,
            Option<Cancellation>,
        ) = match self.scenario {
            Scenario::Live => (3, 34, None, None),
            Scenario::Read => (1, 0, Some(Refusal::Posted), retired),
            Scenario::Prepared => (2, 16, Some(Refusal::Slot), retired),
            Scenario::Header => (1, 16, Some(Refusal::Reservation), None),
            Scenario::Tail => (3, 34, Some(Refusal::Confirmation), None),
        };
        let live: bool = self.scenario == Scenario::Live;
        match result {
            Ok(true) if live => {}
            Ok(_) => return Err("split reply returned an unexpected availability".into()),
            Err(error) if live || self.refusal != refusal => return Err(error),
            Err(_) => {}
        }
        if self.refusal != refusal || self.notified == live {
            return Err("split reply missed its revision boundary".into());
        }
        if self.cancelled != cancelled {
            return Err("split reply cancellation or terminal observation mismatch".into());
        }
        if (self.reads, self.submitted, self.charged) != (reads, bytes, bytes) {
            return Err("split reply operation count or byte accounting mismatch".into());
        }
        if session.owner.worker.poll_write()
            != Err(NativePipeWorkerError::Native(NativeWriteError::Idle))
        {
            return Err("split reply writer did not return to idle".into());
        }
        let revision: Option<u64> = session
            .clock
            .mailbox
            .revision()
            .as_ref()
            .map(|r: &ClockRevision<'_>| r.number().get());
        if revision != Some(if live { 1 } else { 2 }) {
            return Err("unexpected final clock revision".into());
        }
        if session.cutoff != cutoff || session.clock.now >= cutoff {
            return Err("split reply cutoff moved or expired".into());
        }
        if session.last != super::super::RequestId::new(1).ok()
            || (client.next, session.remaining) != (Some(2), 3)
            || client.connection.get() != live
        {
            return Err(
                "split reply changed the original request debit or connection state".into(),
            );
        }
        Ok(())
    }
}

/// Run the same original-handle transfer at five distinct linearization points.
/// # Errors
/// Preserve connection, clock, peer, I/O and terminal custody failures.
/// # Panics
/// Fail on any missing positive control or incorrect withdrawal outcome.
#[test]
#[ignore = "requires an explicitly admitted offline Windows pipe and read-only clock fixture"]
fn native_split_reply_retires_original_operations_on_withdrawal() -> Result<(), Box<dyn Error>> {
    native_read_feeds_broker::<71, 2>(NativeIngressExit::Reply(Scenario::Live))?;
    native_read_feeds_broker::<72, 2>(NativeIngressExit::Reply(Scenario::Read))?;
    native_read_feeds_broker::<73, 2>(NativeIngressExit::Reply(Scenario::Prepared))?;
    native_read_feeds_broker::<74, 2>(NativeIngressExit::Reply(Scenario::Header))?;
    native_read_feeds_broker::<75, 2>(NativeIngressExit::Reply(Scenario::Tail))
}
