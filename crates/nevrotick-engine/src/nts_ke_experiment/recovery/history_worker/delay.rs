// SPDX-License-Identifier: GPL-2.0-only
//! Relative delay admission through the actual retired protected worker.
//! Each job changes association. Only the controlled mapping declares a path.
//! Fixed public packet keys and wall observations supply no native or UTC evidence.

mod continuity;
mod renewal;

use std::cell::Cell;
use std::net::SocketAddr;
use std::num::NonZeroU64;
use std::sync::{Arc, MutexGuard, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::clock_capture::{JobClockBracket, JobClockEvidence};
use crate::nts_ke_experiment::receiving::FixtureNativeCapture;
use time_core::{
    ExactObservationRow, FixtureConditionedSource, FixtureContributor, FixtureDelayRatio,
    FixtureProjectionTerms,
};
use time_domain::MonotonicNs;

use super::super::persistent_source::{await_processing_floor, history_clock, observed_terminal};
use super::{
    AGE, Case, Config, Failure, HistoryClock, HistoryDeclaration, HistoryMapping,
    HistoryMappingOwner, ManagedObservedJob, ManagedProtectedHistory, ManagedProtectedReport,
    ManagedProtectedSeriesReport, ManagedProtectedTerminal, ManagedReceivingContext, ManagedWorker,
    NEWEST_QUALITY_REPLY, ObservedInvocation, Originals, PowerTarget, ProcessAdmission,
    ProtectedReceiptAdmission, ProtectedRequests, ReceivingOutcome, SeriesTrial,
    SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority, SourcePolicyError, Transport,
    Witness, WorkerSlot, assert_packets, catalogue, collect_history, finish_observing, fixtures,
    install_position, originals, prepare_managed_observed, series_evidence,
};
use crate::nts_ke_experiment::power_target::ActivePower;
use crate::nts_ke_experiment::{SourceAttempt, SourceHistory, receive_managed_joined};
use crate::{
    DeclaredQualityAssumptions, DeclaredQualityLimits, SourcePolicySnapshot, SourcePolicyTarget,
};
use ProtectedReceiptAdmission::{
    ExcessPeerDelay, ForeignMapping, HistoryCommitted, HistoryNumerics,
};

/// All three replies retain the original UID, token, nonce and cookie for their leg.
pub(super) type Replies = [[u8; 140]; 3];

/// Assemble the fixed public vectors. Python cryptography 41.0.7 AESSIV reproduced
/// each original before sealing the precision (-19) and timestamp neighbors.
/// # Panics
/// A changed template size fails constant evaluation.
const fn triplet(receive: u64, transmit: u64, seals: [&[u8; 32]; 3]) -> Replies {
    let templates: [&[u8]; 3] = [
        fixtures::WRONG_ORIGIN,
        fixtures::WRONG_UID,
        NEWEST_QUALITY_REPLY,
    ];
    let mut replies: Replies = [[0; 140]; 3];
    let mut index: usize = 0;
    while index < 3 {
        let reply: &mut [u8; 140] = &mut replies[index];
        reply.copy_from_slice(templates[index]);
        reply[3] = 0xed;
        let (_, times): (&mut [u8], &mut [u8]) = reply.split_at_mut(32);
        times
            .split_at_mut(8)
            .0
            .copy_from_slice(&receive.to_be_bytes());
        times
            .split_at_mut(16)
            .0
            .split_at_mut(8)
            .1
            .copy_from_slice(&transmit.to_be_bytes());
        reply.split_at_mut(108).1.copy_from_slice(seals[index]);
        index += 1;
    }
    replies
}

/// Absolute public triplet. Peer span 1250 ms.
const ABSOLUTE: Replies = triplet(0x3344_5566_6000_0000, 0x3344_5567_a000_0000, [
    b"\xa8\x5e\xac\x32\xbd\x85\x2d\x64\xed\xe1\x19\x90\xa7\x49\x03\xa7\xf3\xbd\x48\xca\xcd\xcc\xd6\xd3\x50\xb5\xb7\x6d\xa0\xd5\x06\x40",
    b"\x41\x54\x3b\x41\x77\x5e\xf0\xdf\x71\x22\xb4\x54\x3f\xde\x4c\x50\xa8\xb3\x20\x5a\x33\xe6\xfa\xd1\x09\x71\x53\xe3\xef\x8b\x43\x3d",
    b"\xc6\x27\xb7\x6e\xa8\x03\x85\x73\xac\xdb\x36\x2b\x19\xd0\xb1\x4a\xcc\x26\xe3\x22\x85\xed\x8d\x55\xa3\x82\xb4\x0b\x5e\x49\x9f\xbc",
]);

/// Asymmetric public triplet. Peer span 625 ms.
const ASYMMETRIC: Replies = triplet(0x3344_5566_a000_0000, 0x3344_5567_4000_0000, [
    b"\xda\xb9\x50\xef\x6e\xc6\x2e\x78\xab\x8c\x8c\x35\xdf\x5c\xb3\x8e\x5f\xac\x4f\xef\xe2\x39\xcb\x1c\x4a\x91\x77\x55\x5a\xd2\x02\xa3",
    b"\x9c\xce\x6c\xef\xf2\x0d\xa2\x29\x26\x44\x92\xee\x39\x28\xde\x7e\x10\x40\x15\xab\x50\x5c\x99\xee\xa6\x94\x50\x6b\x8c\x5d\xa9\xef",
    b"\x32\xfc\xd9\xe0\x95\x99\xbc\x44\xa0\xda\xe0\x7c\x27\xc7\x28\xb6\x71\xaf\xef\xdc\xaf\x4f\x1d\x7f\xe9\xf5\x28\x42\x62\x01\xbe\x24",
]);

/// Limit public triplet. Peer span 562.5 ms.
const LIMIT: Replies = triplet(0x3344_5566_b800_0000, 0x3344_5567_4800_0000, [
    b"\x7b\x5a\x5e\x3d\xa9\x93\xa5\x96\x50\x7d\x8d\x5b\xf6\xed\x6b\x6b\x71\xa5\xdf\xb7\xf3\xfb\x5b\x07\x96\x37\x35\xf7\xd1\x33\x97\xac",
    b"\x52\x94\x39\xde\x06\xd8\x92\x2b\x51\x4f\xd4\xc3\x28\xa5\x11\xf7\x38\x70\x6d\xad\x81\x77\x6a\xa8\xc3\xb2\x50\x7d\x21\x78\x78\xf8",
    b"\x1d\x8e\xcd\xa6\x1b\xd8\xf5\xf2\xb1\x90\x8a\x51\x5d\x16\xab\x54\x88\xec\x9d\x4f\xb4\xde\x8a\xf2\x55\x75\xf2\x65\xb9\xc2\xe1\x99",
]);

/// One Q32 tick above the incoming half-delay threshold. Including peer
/// dispersion on both sides would incorrectly admit the triplet.
const OVER: Replies = triplet(0x3344_5566_b7ff_ffff, 0x3344_5567_4800_0001, [
    b"\x08\x9a\xe8\xf4\x8c\xfe\x1e\x4a\xfd\x9a\x8b\xdf\xa2\xd3\xc6\x3d\x37\x6b\xe2\x70\xed\x53\x99\x16\xd3\x31\xa5\xb6\x90\x33\x71\x11",
    b"\xec\xd6\xdf\xb2\x30\xf4\xaa\x97\x94\xe9\x8f\x48\x1a\x94\x8e\x19\x84\x1c\xed\x34\x9a\x8a\xf4\x8c\x64\x14\x01\x6f\xc8\x51\x56\x5c",
    b"\x3b\x47\x3a\x62\x4a\x93\x8e\x25\xe1\xce\x75\xbe\x61\x45\x54\x21\xdc\x55\x3d\x58\x79\x6e\x80\x8a\x53\x71\xe2\x92\x6c\x2b\x99\xa9",
]);

/// Equal authenticated receive and transmit timestamps.
const ZERO: Replies = triplet(0x3344_5567_0000_0000, 0x3344_5567_0000_0000, [
    b"\xa5\x9e\xab\x12\xd0\x0d\xab\x42\xa6\x62\xb8\xc0\x72\x28\xc9\xb5\x08\xc0\x5b\x81\x49\x38\xfb\x14\xb7\x64\xbd\x66\xfd\xdf\x18\x6a",
    b"\x66\x49\xba\x70\x86\xfd\x40\x85\x31\x9e\xde\xbb\x1e\x3d\xf1\x5c\xc0\xfa\xce\xeb\x39\xb5\xe2\x84\x98\xc8\x9c\xfb\x12\xea\xf9\x5c",
    b"\x9c\xc8\xc8\xaf\x87\xaf\x28\x37\xc4\x6a\x5e\x9f\xe0\xb9\x71\x6b\x94\x5e\xa1\x51\x65\xff\x03\x32\x6a\xeb\x79\xe2\x5f\x10\x0c\x9c",
]);

/// Authenticated span 1/2048 second, below the declared precision floor.
const SHORT: Replies = triplet(0x3344_5566_fff0_0000, 0x3344_5567_0010_0000, [
    b"\x66\x91\xeb\x58\x58\x4e\xfb\xca\x93\xc7\xc5\x4d\x4d\x61\xe7\xba\xa0\x5f\x7f\xfc\x03\x50\x60\x8c\x73\xf8\x8e\x51\x8c\xfe\x32\x75",
    b"\xaf\x0a\x75\xf4\x21\x6b\x10\x0f\x84\xfa\x68\x79\x4c\x57\x6a\x5c\xb0\x0a\x18\x31\x7c\xd4\xb2\x95\x4f\x8c\xbb\x52\x1d\xcb\xac\xb6",
    b"\x81\xe6\x1b\xd3\xa6\xdd\x74\xdb\x4a\x0e\x63\x38\x1f\x69\x4d\x62\x4e\xb8\x15\x07\x23\xd4\xbc\xa2\x5b\xf6\xa9\x6c\x40\xe0\xb1\x4a",
]);

/// Ordinary public triplet. Peer span 500 ms.
const ORDINARY: Replies = triplet(0x3344_5566_c000_0000, 0x3344_5567_4000_0000, [
    b"\xa3\xfa\xed\xc0\xe8\x6d\x19\x3b\x07\x88\xd7\x27\xf1\x60\x04\x63\xb2\x62\x06\x2e\x9d\xa3\x53\xae\x0f\xf1\xaf\x24\xfa\x04\x0f\x6d",
    b"\x9a\xa6\x7f\x0c\x98\x43\x4f\x73\xa6\xbf\x76\xc1\xbe\xf2\x73\xde\x8e\x85\x8f\xef\xcf\x55\xbb\x01\xce\x9a\xc0\x7a\xc3\xa9\x4f\xfe",
    b"\xb3\xf1\xff\x3f\xef\xe0\x83\x98\x1e\xd2\xf2\xa6\x9e\xf4\xb3\x6b\xb7\xe3\xa0\x59\x06\x04\x7f\xde\xa5\x67\x34\xc5\xb3\x75\x7b\xed",
]);

/// Raised public triplet. Peer span 625 ms.
const RAISED: Replies = triplet(0x3344_5566_b000_0000, 0x3344_5567_5000_0000, [
    b"\x21\x08\x1b\x5d\x6e\x11\xd4\x9b\x9b\x56\xfb\x6d\xd1\x2e\xc5\x8c\x81\xf2\x83\x66\x57\xf9\xff\x94\xa2\xfa\xde\x5d\x5c\x21\x20\x46",
    b"\xb5\xd4\xda\xa7\x08\xb2\xdf\xd9\xcd\x6a\x83\x31\x76\x99\xf9\x6d\xb9\x67\x7f\x69\x3d\xba\x53\x99\x28\x83\x77\x85\x47\x39\x19\xd7",
    b"\x93\xae\xc1\x06\x21\xc1\x10\xee\x2d\x4f\x93\xfb\x81\x41\x14\x59\x4d\x9f\x40\x1c\x91\x78\x60\xa3\x4a\x96\x94\x43\x64\x44\x1b\x94",
]);

/// Spike public triplet. Peer span 750 ms.
const SPIKE: Replies = triplet(0x3344_5566_a000_0000, 0x3344_5567_6000_0000, [
    b"\x86\xc9\x93\x25\x4d\x37\x68\x0e\x4c\xf3\x28\xbb\x97\x2b\xe6\xd6\xd5\x6e\xa5\x47\x83\x35\xc2\x69\xbd\xca\x3a\x79\x20\x00\xe7\x3d",
    b"\x0c\x32\xa5\x65\x30\x14\x18\x93\xb8\x11\xe8\x58\x6f\x80\x37\x77\xa2\xb1\xd8\x87\x70\x6a\x77\x69\x01\x30\xa3\xa6\x44\x37\x13\x0f",
    b"\xd8\x99\x79\x8a\x11\x41\x9e\x88\x23\xff\x97\x84\xed\x70\x65\xf1\x5a\x6d\x78\x2a\xd1\x23\xb8\x8d\xc0\xa1\x62\x6b\xe6\xa2\xd9\x7b",
]);

/// Original and alternate endpoint in the same installed definition.
const PEER: SocketAddr = SocketAddr::V4(std::net::SocketAddrV4::new(
    std::net::Ipv4Addr::LOCALHOST,
    123,
));

/// The actual history in the catalogue must agree with these original inputs.
struct Expected {
    /// Terminal allocation kept by the slot, without extending its lifetime here.
    terminal: Weak<ManagedProtectedHistory>,
    /// Association label spent by this invocation.
    invocation: NonZeroU64,
    /// Guarded closing observation.
    admitted: Instant,
    /// Independently bounded by acceptance plus one second, for each reply.
    ends: [Instant; 3],
    /// Expected signed offset on the fixed clock, in Q33 ticks.
    phase_q33: i128,
    /// Individual adjusted peer half-delays in seconds.
    halves: [f64; 3],
}

/// Keep host coordinates out of failure diagnostics.
/// # Panics
/// Reject both a missing read and any changed coordinate.
fn assert_at(actual: Option<Instant>, expected: Instant) {
    assert!(actual.is_some_and(|value: Instant| -> bool { value == expected }));
}

impl Expected {
    /// Compare every real row even after a refused later invocation.
    /// # Errors
    /// Refuse absent state or a lost original chart.
    /// # Panics
    /// Fail on refreshed lifetimes, retained phase carry or confused peer and root terms.
    fn check(&self, history: &SourceHistory) -> Result<(), Failure> {
        let (origin, _): (Instant, &Arc<HistoryClock>) =
            history.reference_clock().ok_or(Failure::Control)?;
        let core: &FixtureConditionedSource = history.committed().ok_or(Failure::Control)?;
        let (at, stamps, terms): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
            core.committed_timing().ok_or(Failure::Control)?;
        assert!(Weak::ptr_eq(
            &self.terminal,
            &history.terminal_witness().ok_or(Failure::Control)?
        ));
        assert_at(
            origin.checked_add(Duration::from_nanos(at.nanoseconds())),
            self.admitted,
        );
        assert_eq!(
            core.history().context().association_generation(),
            self.invocation
        );
        let rows: &[ExactObservationRow] = core.history().original_rows();
        assert_eq!((rows.len(), stamps.len()), (3, 3));
        assert!(core.history().report().is_some());
        for (index, (row, stamp)) in rows.iter().zip(stamps).enumerate() {
            let root: f64 = self.halves[index] + if index == 2 { 4.0 } else { 0.0 };
            let expected_phase: i128 = self.phase_q33 * 1_000_000_000;
            let phase_matches: bool = row.corrected_phase_numerator() == expected_phase;
            assert!(phase_matches, "unexpected phase on row {index}");
            assert_eq!(
                row.peer_distance_seconds().to_bits(),
                (self.halves[index] + 1.0 / 256.0).to_bits()
            );
            assert_eq!(stamp.half_delay_seconds().to_bits(), root.to_bits());
            assert_at(
                origin.checked_add(Duration::from_nanos(stamp.valid_through().nanoseconds())),
                self.ends[index],
            );
        }
        assert_eq!(
            terms.half_delay_seconds().to_bits(),
            (self.halves[2] + 4.0).to_bits()
        );
        assert_eq!(
            terms.dispersion_seconds().to_bits(),
            (16.0_f64 + 1.0 / 256.0).to_bits()
        );
        Ok(())
    }
}

/// Keep the actual source, worker and original declared mapping across jobs.
struct Path {
    authority: SourcePolicyAuthority,
    position: SourceConfigurationSnapshot,
    worker: ManagedWorker,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    clock: Arc<HistoryClock>,
    issuer: Arc<HistoryMappingOwner>,
    /// Original closing edge for the next job, including refused attempts.
    clock_edge: Cell<u32>,
    previous: Option<Expected>,
    peer: SocketAddr,
}

/// Declare a finite synthetic mapping, a one-second absolute quality limit
/// and the C71 relative comparison before the worker starts.
/// # Errors
/// Preserve refusal of any declaration or time bound.
fn path_mapping(
    position: &SourceConfigurationSnapshot,
    clock: &Arc<HistoryClock>,
    generation: u64,
    enabled: bool,
) -> Result<HistoryMapping, Failure> {
    let now: Instant = Instant::now();
    let end: Instant = now
        .checked_add(Duration::from_secs(30))
        .ok_or(Failure::Deadline)?;
    let limits: DeclaredQualityLimits =
        DeclaredQualityLimits::new(32.0, 1.0, 2.0).map_err(|_| Failure::Control)?;
    let frequency: crate::DeclaredFrequencyInterval =
        *super::loopback_quality_assumptions(32.0)?.frequency_interval();
    let quality: DeclaredQualityAssumptions =
        DeclaredQualityAssumptions::new(1.0 / 1_024.0, 1.0 / 256.0, 1.0 / 512.0, frequency, limits)
            .map_err(|_| Failure::Control)?;
    let ratio: FixtureDelayRatio = FixtureDelayRatio::new(1.125).map_err(|_| Failure::Control)?;
    let path: NonZeroU64 = NonZeroU64::new(generation).ok_or(Failure::Control)?;
    series_evidence(
        SeriesTrial::Aligned,
        position,
        clock,
        now..end,
        super::FIRST_TRANSMIT,
    )?
    .redeclare(|input: &mut HistoryDeclaration| -> () {
        input.path_generation = path;
        input.quality = quality;
        input.delay_ratio = enabled.then_some(ratio);
    })
    .map_err(|_| Failure::Control)
}

/// Issue the initial revision independently of later replacements.
/// # Errors
/// Refuse invalid declarations or a missing revision.
fn declare(
    position: &SourceConfigurationSnapshot,
    clock: &Arc<HistoryClock>,
    generation: u64,
    enabled: bool,
) -> Result<HistoryMappingOwner, Failure> {
    let mapping: HistoryMapping = path_mapping(position, clock, generation, enabled)?;
    Ok(HistoryMappingOwner::new(
        NonZeroU64::new(23).ok_or(Failure::Control)?,
        mapping,
    ))
}

/// Successful jobs predict the signed phase and the three peer half-delays.
/// A refusal instead predicts one common terminal disposition on all three rows.
type Outcome = Result<(i128, [f64; 3]), ProtectedReceiptAdmission>;

/// Exercise both sides of a donor cutoff without changing packet capture times.
#[derive(Clone, Copy)]
enum Read<'a> {
    /// Try invalid openings before admitting this same, unspent pair.
    Challenge(&'a Arc<ManagedProtectedHistory>),
    /// Use the real post-retirement instant for both observations.
    Now,
    /// Change one field of an otherwise ordered, individually valid job.
    Boundary(fn(&mut JobClockEvidence, i64, u64)),
    /// Hold the indicated instant until the guarded closing check.
    Close(Instant),
    /// Reach the indicated instant at preparation.
    Prepare(Instant),
    /// Use a fixed leading capture on the first exchange, real processing times.
    Send(Instant),
}

impl Read<'_> {
    /// Keep the original two-packet binding for publication. A selected
    /// challenge must fail before advancing the receiving floor.
    /// # Errors
    /// Preserve missing worker output and unusable observation times.
    /// # Panics
    /// Refuse a wrong plan or an invalid opening reaching preparation.
    fn pair(
        self,
        joined: &ReceivingOutcome,
        receiving: ManagedReceivingContext,
        cutoff: Instant,
        active: &ActivePower<'_>,
        attempt: &mut SourceAttempt<'_>,
    ) -> Result<(ManagedReceivingContext, Originals, Instant, Instant), Failure> {
        assert!(matches!(
            self,
            Read::Now | Read::Send(_) | Read::Challenge(_) | Read::Boundary(_)
        ));
        let (context, last, [prepare, close]): (
            ManagedReceivingContext,
            Arc<ManagedProtectedHistory>,
            [Instant; 2],
        ) = observed_terminal(joined.original_joined(), receiving, cutoff)?;
        let first: &Arc<ManagedProtectedHistory> = joined
            .original_joined()
            .first_receipt()
            .ok_or(Failure::Control)?;
        if let Read::Challenge(foreign) = self {
            let at: Instant = last.history().committed_at();
            let floor: Option<Instant> = attempt.floor();
            assert_eq!(foreign.history().receipt().serial(), 1);
            assert!(!Arc::ptr_eq(
                foreign.history().run_context(),
                first.history().run_context()
            ));
            let cases: [&[&Arc<ManagedProtectedHistory>]; 5] = [
                &[first],
                &[&last],
                &[&last, first],
                &[&last, &last],
                &[foreign, &last],
            ];
            for originals in cases {
                assert_eq!(
                    context.repeat_history_fixture(originals, at, active, attempt),
                    Ok(ProtectedReceiptAdmission::ForeignReceipt),
                );
                assert_eq!(attempt.floor(), floor);
            }
        }
        Ok((
            context,
            [Some(Arc::clone(first)), None, Some(last)],
            prepare,
            close,
        ))
    }

    /// Attach the three observed packets to the controlled native captures.
    /// # Panics
    /// Require ordered reads strictly within the job budget.
    fn triplet(
        self,
        receiving: ManagedReceivingContext,
        rows: [&Arc<ManagedProtectedHistory>; 3],
        cutoff: Instant,
    ) -> (ManagedReceivingContext, [Instant; 2]) {
        let now: Instant = Instant::now();
        let checks: [Instant; 2] = match self {
            Self::Now | Self::Challenge(_) | Self::Boundary(_) => [now, now],
            Self::Send(start) => {
                let first: crate::SoftwareClock = rows[0].history().captures()[0];
                assert_at(Some(first.monotonic()), start);
                assert!(first.monotonic_after() > start);
                assert!(rows[1].history().captures()[0].monotonic() > first.monotonic_after());
                [now, now]
            }
            Self::Close(end) => [now, end],
            Self::Prepare(end) => [end, end],
        };
        let [prepare, close]: [Instant; 2] = checks;
        assert!(now <= prepare && prepare <= close && close < cutoff);
        let context: ManagedReceivingContext = receiving
            .with_history_reads([now; 3])
            .with_history_publication_reads(checks);
        (context, checks)
    }
}

impl Path {
    /// Each healthy job begins at the previous closing edge. Vary only the
    /// observed job settings or opening bracket, keeping all packets ordered.
    /// # Errors
    /// Preserve a missing terminal or a setup failure in either request plan.
    fn native_job(
        &self,
        context: ManagedReceivingContext,
        originals: &Originals,
        read: Read<'_>,
    ) -> Result<ManagedReceivingContext, Failure> {
        let opening: u32 = self.clock_edge.get();
        self.clock_edge.set(opening + 8);
        let qpc: i64 = i64::from(opening);
        let wall: u64 = u64::from(opening);
        let bracket = |at: i64, raw: u64| JobClockBracket::fixture(NonZeroU64::MIN, [at, at], raw);
        let mut job: JobClockEvidence =
            JobClockEvidence::fixture([bracket(qpc, wall), bracket(qpc + 8, wall + 8)]);
        if let Read::Boundary(change) = read {
            change(&mut job, qpc, wall);
        }
        let capture = |offset: u8| -> FixtureNativeCapture {
            let start: u64 = wall + u64::from(offset);
            FixtureNativeCapture {
                qpc: qpc + i64::from(offset),
                filetime: [start, start + 1, start + 2],
            }
        };
        let [Some(first), middle, Some(last)] = originals else {
            return Err(Failure::Control);
        };
        Ok(if let Some(second) = middle {
            context.with_fixture_native_captures(
                &[Arc::clone(first), Arc::clone(second), Arc::clone(last)],
                [capture(1), capture(3), capture(5)],
                Some(job),
            )
        } else {
            context.with_fixture_native_captures(
                &[Arc::clone(first), Arc::clone(last)],
                [capture(1), capture(5)],
                Some(job),
            )
        })
    }

    /// Install the controlled peer and retain one real worker for this test.
    /// # Errors
    /// Preserve setup, endpoint and declaration failures.
    fn new(
        slot: &'static WorkerSlot,
        admission: &'static ProcessAdmission,
    ) -> Result<Self, Failure> {
        let mut authority: SourcePolicyAuthority = catalogue(2)?;
        let position: SourceConfigurationSnapshot =
            install_position(&mut authority, 0, 1, None, Some(124))?;
        let clock: Arc<HistoryClock> = history_clock()?;
        let issuer: Arc<HistoryMappingOwner> = Arc::new(declare(&position, &clock, 17, true)?);
        Ok(Self {
            authority,
            position,
            worker: ManagedWorker::new(slot),
            slot,
            admission,
            clock,
            issuer,
            clock_edge: Cell::new(16),
            previous: None,
            peer: PEER,
        })
    }

    /// Retain the original source, endpoint debits and exclusive history slot.
    /// # Errors
    /// Stop on an unavailable owner or unsupported processing floor.
    fn start(
        &self,
    ) -> Result<
        (
            SourceHandle,
            SourcePolicySnapshot,
            MutexGuard<'_, SourceHistory>,
        ),
        Failure,
    > {
        let source: SourceHandle = self.authority.source(0).map_err(Failure::SourcePolicy)?;
        let peer: SocketAddr = self.peer;
        let before: SourcePolicySnapshot = source
            .policy_snapshot(peer)
            .map_err(Failure::SourcePolicy)?;
        // Changing endpoints does not erase an earlier send on this source.
        if let Some(due) = before.source().floor().max(before.endpoint().floor()) {
            await_processing_floor(due)?;
        }
        let history: MutexGuard<'_, SourceHistory> = self
            .authority
            .history_slot(&self.position)
            .map_err(Failure::SourcePolicy)?;
        if let Some(at) = history.floor() {
            await_processing_floor(at)?;
        }
        Ok((source, before, history))
    }

    /// Submit and join an original pair or triplet before consuming its admission report.
    /// # Errors
    /// Preserve acquisition, lease, retirement and clock errors.
    /// # Panics
    /// Verify complete packet custody, the final processing floor and release.
    fn acquire(
        &self,
        attempt: &mut SourceAttempt<'_>,
        sender: SourceHandle,
        replies: [&'static Replies; 3],
        read: Read<'_>,
        requests: ProtectedRequests,
        limit: Option<Instant>,
    ) -> Result<(ObservedInvocation, Originals, Instant), Failure> {
        let peer: SocketAddr = self.peer;
        let config: Config = super::super::pair_loopback_config(&self.authority, &self.position)?;
        let power: Arc<PowerTarget> = Arc::new(PowerTarget::new());
        let cutoff: Instant = Instant::now()
            .checked_add(super::super::WAIT)
            .ok_or(Failure::Deadline)?;
        let cutoff: Instant = limit.map_or(cutoff, |end: Instant| -> Instant { end.min(cutoff) });
        let ManagedObservedJob {
            reservation,
            active,
            stop,
            receiving,
        }: ManagedObservedJob<'_> = prepare_managed_observed(
            config,
            Some(cutoff),
            &self.worker,
            &power,
            None,
            None,
            Some(attempt),
        )
        .map_err(|_| Failure::Control)?;
        let receiving: ManagedReceivingContext =
            receiving.with_history_mapping(self.issuer.lease().ok_or(Failure::Control)?);
        let witness: Arc<Witness> = Arc::new(Witness::default());
        let observed: Arc<Witness> = Arc::clone(&witness);
        let wall: SystemTime = UNIX_EPOCH
            .checked_add(Duration::from_secs(2_946_094_823))
            .ok_or(Failure::Deadline)?;
        let case: Case = Case::NewestAdvertised;
        let initial: Option<Instant> = match read {
            Read::Send(start) => Some(start),
            _ => None,
        };
        let joined: ReceivingOutcome = collect_history(
            reservation,
            self.slot,
            self.admission,
            requests,
            case,
            move || -> Transport {
                let mut transport: Transport =
                    Transport::scripted(case, sender, None, peer, observed, Some(wall));
                transport.initial_send = initial;
                transport.replies = [
                    Some(&replies[0][0]),
                    Some(&replies[1][1]),
                    Some(&replies[2][2]),
                ];
                transport
            },
        )?;
        let (receiving, receipts, prepare, close): (
            ManagedReceivingContext,
            Originals,
            Instant,
            Instant,
        ) = match requests {
            ProtectedRequests::Single => return Err(Failure::Control),
            ProtectedRequests::History => {
                assert!(!matches!(read, Read::Challenge(_)));
                let receipts: Originals = originals(case, joined.original_joined(), &witness)?;
                assert_packets(&receipts, &self.position);
                let [Some(first), Some(middle), Some(last)] = &receipts else {
                    return Err(Failure::Control);
                };
                let (context, [prepare, close]): (ManagedReceivingContext, [Instant; 2]) =
                    read.triplet(receiving, [first, middle, last], cutoff);
                (context, receipts, prepare, close)
            }
            ProtectedRequests::Successor => {
                read.pair(&joined, receiving, cutoff, &active, attempt)?
            }
        };
        let receiving: ManagedReceivingContext = self.native_job(receiving, &receipts, read)?;
        let result: ObservedInvocation = finish_observing(
            receive_managed_joined(
                joined,
                None,
                &receiving,
                &active,
                Some((attempt, requests)),
                #[cfg(windows)]
                || None,
            ),
            &stop,
            Some(active),
            || Ok(()),
        );
        assert!(attempt.floor() == Some(prepare) || attempt.floor() == Some(close));
        assert!(power.prepare().is_ok());
        assert_eq!(self.slot.sealed_count(), Ok(0));
        Ok((result, receipts, close))
    }

    /// Submit one fresh association through the same three job legs as the catalogue.
    /// # Errors
    /// Propagate acquisition, join, identity or time failures without a retry.
    /// # Panics
    /// Require complete charged work, physical retirement and the exact refusal.
    fn run(
        &mut self,
        replies: [&'static Replies; 3],
        read: Read<'_>,
        expected: Outcome,
    ) -> Result<(), Failure> {
        let (source, before, mut history): (
            SourceHandle,
            SourcePolicySnapshot,
            MutexGuard<'_, SourceHistory>,
        ) = self.start()?;
        let invocation: NonZeroU64 = history.next_invocation().ok_or(Failure::Control)?;
        let mut attempt: SourceAttempt<'_> = history
            .begin(&self.position)
            .map_err(Failure::SourcePolicy)?;
        let (result, receipts, close): (ObservedInvocation, Originals, Instant) = self.acquire(
            &mut attempt,
            source.clone(),
            replies,
            read,
            ProtectedRequests::History,
            None,
        )?;
        let report: ManagedProtectedSeriesReport =
            ManagedProtectedSeriesReport::from_joined_for_test(result, &attempt)
                .map_err(|_| Failure::Control)?;
        drop(attempt);
        check_report(
            &report,
            expected,
            &before,
            &source
                .policy_snapshot(self.peer)
                .map_err(Failure::SourcePolicy)?,
        )?;
        let [Some(first), Some(middle), Some(last)] = &receipts else {
            return Err(Failure::Control);
        };
        if let Ok((phase_q33, halves)) = expected {
            assert_at(history.floor(), close);
            let end = |item: &ManagedProtectedHistory| -> Result<Instant, Failure> {
                item.history()
                    .receipt()
                    .accepted_at()
                    .checked_add(AGE)
                    .ok_or(Failure::Deadline)
            };
            let accepted: Expected = Expected {
                terminal: Arc::downgrade(last),
                invocation,
                admitted: close,
                ends: [end(first)?, end(middle)?, end(last)?],
                phase_q33,
                halves,
            };
            accepted.check(&history)?;
            drop(history);
            self.previous = Some(accepted);
        } else if let Some(saved) = &self.previous {
            saved.check(&history)?;
        } else {
            assert!(history.committed().is_none());
        }
        Ok(())
    }

    /// Observe the retained terminal and its original singleton timing.
    /// # Errors
    /// Require the same owner, contributor and row for this clock.
    fn singleton(&self) -> Result<(Weak<ManagedProtectedHistory>, MonotonicNs, Instant), Failure> {
        let history: MutexGuard<'_, SourceHistory> = self
            .authority
            .history_slot(&self.position)
            .map_err(Failure::SourcePolicy)?;
        let (origin, clock): (Instant, &Arc<HistoryClock>) =
            history.reference_clock().ok_or(Failure::Control)?;
        let core: &FixtureConditionedSource = history.committed().ok_or(Failure::Control)?;
        let (at, [stamp], _): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
            core.committed_timing().ok_or(Failure::Control)?
        else {
            return Err(Failure::Control);
        };
        let [row] = core.history().original_rows() else {
            return Err(Failure::Control);
        };
        if !Arc::ptr_eq(clock, &self.clock) || stamp.key() != row.observation_key() {
            return Err(Failure::Control);
        }
        let through: Instant = origin
            .checked_add(Duration::from_nanos(stamp.valid_through().nanoseconds()))
            .ok_or(Failure::Deadline)?;
        Ok((
            history.terminal_witness().ok_or(Failure::Control)?,
            at,
            through,
        ))
    }

    /// Run a real incomplete triplet beside the last committed singleton.
    /// # Errors
    /// Propagate lost history, missing originals or invalid policy setup.
    /// # Panics
    /// Require all charges, original timing and exact nonvoting disposition.
    fn missing(
        &self,
        start: Instant,
        expected: Result<(), ProtectedReceiptAdmission>,
    ) -> Result<(), Failure> {
        const GAP: Replies = {
            let mut packets: Replies = ORDINARY;
            packets[2].copy_from_slice(super::MISSING_RECEIVE);
            packets
        };
        let (original, at, through): (Weak<ManagedProtectedHistory>, MonotonicNs, Instant) =
            self.singleton()?;
        await_processing_floor(
            start
                .checked_sub(Duration::from_millis(200))
                .ok_or(Failure::Deadline)?,
        )?;
        let (source, before, mut history): (
            SourceHandle,
            SourcePolicySnapshot,
            MutexGuard<'_, SourceHistory>,
        ) = self.start()?;
        let mut attempt: SourceAttempt<'_> = history
            .begin(&self.position)
            .map_err(Failure::SourcePolicy)?;
        attempt.request_working_pass();
        let (result, _, _): (ObservedInvocation, Originals, Instant) = self.acquire(
            &mut attempt,
            source.clone(),
            [&ORDINARY, &ORDINARY, &GAP],
            Read::Send(start),
            ProtectedRequests::History,
            None,
        )?;
        let report: ManagedProtectedSeriesReport =
            ManagedProtectedSeriesReport::from_joined_for_test(result, &attempt)
                .map_err(|_| Failure::Control)?;
        assert_eq!(report.unmeasured_admission(), Some(expected));
        assert_eq!(attempt.take_binding().is_some(), expected.is_ok());
        drop(attempt);
        drop(history);
        assert_eq!(report.driver_work(), (3, 3, 55));
        assert_eq!(report.remaining_association_work(), Some((29, 29, 130_652)));
        let ManagedProtectedTerminal::Ordinary(last) = report.terminal() else {
            return Err(Failure::Control);
        };
        super::GapCase::Receive.check_admissions([
            report.first().ok_or(Failure::Control)?,
            report.middle().ok_or(Failure::Control)?,
            last,
        ]);
        check_debit(
            last,
            &before,
            &source
                .policy_snapshot(self.peer)
                .map_err(Failure::SourcePolicy)?,
            3,
        )?;
        assert!(report.evidence().is_none());
        let (retained, admitted, end): (Weak<ManagedProtectedHistory>, MonotonicNs, Instant) =
            self.singleton()?;
        assert!(Weak::ptr_eq(&retained, &original) && at == admitted && end == through);
        Ok(())
    }

    /// Only the terminal of the two-request plan enters the path population.
    /// An optional earlier job cutoff bounds this terminal only. Return its
    /// immutable opener to allow a later pair to test a foreign association.
    /// # Errors
    /// Refuse a missing terminal, history or receiver result.
    /// # Panics
    /// Require one original contributor or exact preservation on refusal.
    fn pair(
        &self,
        reply: &'static Replies,
        read: Read<'_>,
        limit: Option<Instant>,
        expected: Result<f64, ProtectedReceiptAdmission>,
    ) -> Result<Arc<ManagedProtectedHistory>, Failure> {
        let (source, before, mut history): (
            SourceHandle,
            SourcePolicySnapshot,
            MutexGuard<'_, SourceHistory>,
        ) = self.start()?;
        let invocation: NonZeroU64 = history.next_invocation().ok_or(Failure::Control)?;
        let mut attempt: SourceAttempt<'_> = history
            .begin(&self.position)
            .map_err(Failure::SourcePolicy)?;
        let (result, receipts, close): (ObservedInvocation, Originals, Instant) = self.acquire(
            &mut attempt,
            source.clone(),
            [&ORDINARY, reply, &ORDINARY],
            read,
            ProtectedRequests::Successor,
            limit,
        )?;
        drop(attempt);
        let report: ManagedProtectedReport =
            ManagedProtectedReport::from_observed(Ok(result)).map_err(|_| Failure::Control)?;
        let first: &super::ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
        let ManagedProtectedTerminal::Ordinary(last) = report.terminal() else {
            return Err(Failure::Control);
        };
        assert!(first.same_ke_association(last) && !first.same_exchange(last));
        assert_eq!(
            first.admission(),
            ProtectedReceiptAdmission::MappingUnavailable
        );
        if let Read::Send(start) = read {
            let end: Instant = self.previous.as_ref().ok_or(Failure::Control)?.ends[2];
            let opening: crate::SoftwareClock = first.application_clock_captures()[0];
            assert_at(Some(opening.monotonic()), start);
            assert!(opening.monotonic_after() > end);
            assert!(last.application_clock_captures()[0].monotonic() > opening.monotonic_after());
        }
        assert_eq!(last.admission(), expected.err().unwrap_or(HistoryCommitted));
        // A delay refusal spends preparation but never the closing read.
        if expected.is_err() {
            assert_at(
                history.floor(),
                close
                    .checked_sub(Duration::from_nanos(1))
                    .ok_or(Failure::Deadline)?,
            );
        }
        assert_eq!(report.remaining_association_work(), Some((30, 30, 130_792)));
        let after: SourcePolicySnapshot = source
            .policy_snapshot(self.peer)
            .map_err(Failure::SourcePolicy)?;
        check_debit(last, &before, &after, 2)?;
        let [Some(opener), None, Some(original)] = receipts else {
            return Err(Failure::Control);
        };
        if let Ok(half) = expected {
            assert_at(history.floor(), close);
            let terminal: Weak<ManagedProtectedHistory> =
                history.terminal_witness().ok_or(Failure::Control)?;
            assert!(terminal.ptr_eq(&Arc::downgrade(&original)));
            let core: &FixtureConditionedSource = history.committed().ok_or(Failure::Control)?;
            assert_eq!(
                core.history().context().association_generation(),
                invocation
            );
            let [row] = core.history().original_rows() else {
                return Err(Failure::Control);
            };
            assert_eq!(
                row.peer_distance_seconds().to_bits(),
                (half + 1.0 / 256.0).to_bits()
            );
        } else {
            self.previous
                .as_ref()
                .ok_or(Failure::Control)?
                .check(&history)?;
        }
        Ok(opener)
    }

    /// Renew twice on the original issuer and retain the first cutoff.
    /// # Errors
    /// Refuse a failed series or unobserved admission.
    fn warm(&mut self) -> Result<Instant, Failure> {
        self.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
        let first: Instant = self.previous.as_ref().ok_or(Failure::Control)?.ends[0];
        self.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
        Ok(first)
    }
}

/// Check the charged work from the last send on the original worker.
/// # Errors
/// Preserve an unrepresentable due instant.
/// # Panics
/// Both ledgers must retain every reservation on their original interval.
pub(super) fn check_debit(
    last: &crate::ManagedProtectedReceipt,
    before: &SourcePolicySnapshot,
    after: &SourcePolicySnapshot,
    count: u64,
) -> Result<(), Failure> {
    let reserved_at: Instant = last.application_clock_captures()[0].monotonic_after();
    for (old, new) in [
        (before.source(), after.source()),
        (before.endpoint(), after.endpoint()),
    ] {
        assert_eq!(new.revision(), old.revision() + count);
        assert!(new.floor() > old.floor());
        let due: Instant = reserved_at
            .checked_add(old.interval())
            .ok_or(Failure::Deadline)?;
        assert_eq!(new.floor(), Some(due));
        assert_eq!(new.interval(), old.interval());
    }
    Ok(())
}

/// Check the real caller's full report and both policy debits after retirement.
/// # Errors
/// Refuse incomplete capture of the worker's ordinary packet results.
/// # Panics
/// Fail on a lost original, missing charge or unearned evidence.
fn check_report(
    report: &ManagedProtectedSeriesReport,
    expected: Outcome,
    before: &SourcePolicySnapshot,
    after: &SourcePolicySnapshot,
) -> Result<(), Failure> {
    assert_eq!(report.driver_work(), (3, 3, 55));
    assert_eq!(report.remaining_association_work(), Some((29, 29, 130_652)));
    let ManagedProtectedTerminal::Ordinary(last) = report.terminal() else {
        return Err(Failure::Control);
    };
    check_debit(last, before, after, 3)?;
    let disposition: ProtectedReceiptAdmission = expected.err().unwrap_or(HistoryCommitted);
    for original in [report.first(), report.middle(), Some(last)] {
        assert_eq!(original.ok_or(Failure::Control)?.admission(), disposition);
    }
    assert_eq!(report.evidence().is_some(), expected.is_ok());
    Ok(())
}

/// Issue a fresh series at an exact leading edge. The trailing edge of
/// that same send, every later send and the processing reads come later.
/// # Errors
/// Propagate a lost deadline, original receipt or worker failure.
/// # Panics
/// Only a start strictly after the last original cutoff can restart.
/// Count the real sends and keep the previous committed value on refusal.
#[test]
fn history_worker_restarts_only_after_last_delay_cutoff() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let tick: Duration = Duration::from_nanos(1);
    for (edge, (slot, admission)) in [
        std::cmp::Ordering::Less,
        std::cmp::Ordering::Equal,
        std::cmp::Ordering::Greater,
    ]
    .into_iter()
    .zip(SLOTS.iter().zip(&ADMISSIONS))
    {
        let mut path: Path = Path::new(slot, admission)?;
        let first: Instant = path.warm()?;
        let last: Instant = path.previous.as_ref().ok_or(Failure::Control)?.ends[2];
        let start: Instant = match edge {
            std::cmp::Ordering::Less => last.checked_sub(tick).ok_or(Failure::Deadline)?,
            std::cmp::Ordering::Equal => last,
            std::cmp::Ordering::Greater => last.checked_add(tick).ok_or(Failure::Deadline)?,
        };
        assert!(first < start);
        let outcome: Outcome = if edge == std::cmp::Ordering::Greater {
            Ok((0, [0.3125; 3]))
        } else {
            Err(ProtectedReceiptAdmission::Deadline)
        };
        await_processing_floor(
            last.checked_sub(Duration::from_millis(200))
                .ok_or(Failure::Deadline)?,
        )?;
        path.run([&RAISED; 3], Read::Send(start), outcome)?;
    }
    Ok(())
}

/// Retain the sixth donor even as the first would drop out on append.
/// # Errors
/// Preserve the worker, transport and timestamp failures.
/// # Panics
/// Verify the first send and final processing both fall inside partial
/// expiry. Only a subsequent, fully fresh acquisition can replace the fit.
#[test]
fn history_worker_rejects_send_during_partial_delay_expiry() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &ADMISSION)?;
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
    let first: Instant = path.previous.as_ref().ok_or(Failure::Control)?.ends[0];
    await_processing_floor(
        first
            .checked_sub(Duration::from_millis(400))
            .ok_or(Failure::Deadline)?,
    )?;
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
    let last: Instant = path.previous.as_ref().ok_or(Failure::Control)?.ends[2];
    let start: Instant = first
        .checked_add(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    assert!(start < last);
    await_processing_floor(
        first
            .checked_sub(Duration::from_millis(200))
            .ok_or(Failure::Deadline)?,
    )?;
    path.run(
        [&ORDINARY; 3],
        Read::Send(start),
        Err(ProtectedReceiptAdmission::Deadline),
    )?;
    assert!(Instant::now() < last);
    await_processing_floor(
        last.checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?,
    )?;
    path.run([&RAISED; 3], Read::Now, Ok((0, [0.3125; 3])))
}

/// Install the same sealed warm pair and a selected third reply on
/// each catalogue peer. Offset both wall samples of only the middle
/// exchange equally. This preserves peer delay and avoids a flat fit
/// with a zero rate standard deviation in the combination denominator.
/// # Panics
/// Fail if the controlled date or its offset is unavailable.
pub(super) fn script_path(transport: &mut Transport, last: &'static Replies) {
    transport.fixed_utc[1] = transport.fixed_utc[1]
        .and_then(|wall: SystemTime| wall.checked_add(Duration::from_micros(16)));
    assert!(transport.fixed_utc[1].is_some());
    transport.later_peer = false;
    transport.replies = [Some(&ORDINARY[0]), Some(&ORDINARY[1]), Some(&last[2])];
}

/// Mix two ordinary terminals with three observations on the same issuer.
/// # Errors
/// Preserve failures of the actual job plans and managed receiver.
/// # Panics
/// Reject at the second row, then allow a different sixth value. Any
/// leaked prefix would screen it against the earlier minimum.
#[test]
fn history_worker_rolls_back_a_mixed_delay_window() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &ADMISSION)?;
    path.pair(&ORDINARY, Read::Now, None, Ok(0.25))?;
    path.pair(&ORDINARY, Read::Now, None, Ok(0.25))?;
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
    path.run([&LIMIT, &RAISED, &LIMIT], Read::Now, Err(ExcessPeerDelay))?;
    path.run(
        [&RAISED, &LIMIT, &LIMIT],
        Read::Now,
        Ok((0, [0.3125, 0.28125, 0.28125])),
    )?;
    path.pair(&RAISED, Read::Now, None, Err(ExcessPeerDelay))?;
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))
}

/// # Errors
/// Require six accepted originals, independent strict neighbors and recovery.
/// # Panics
/// Reject loss of the minimum before the seventh comparison or partial advancement.
#[test]
fn history_worker_screens_adjusted_peer_delay() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &ADMISSION)?;
    path.run([&ABSOLUTE; 3], Read::Now, Err(HistoryNumerics))?;
    path.warm()?;
    path.run([&OVER; 3], Read::Now, Err(ExcessPeerDelay))?;
    for row in 0..3 {
        let mut replies: [&Replies; 3] = [&LIMIT; 3];
        replies[row] = &RAISED;
        path.run(replies, Read::Now, Err(ExcessPeerDelay))?;
    }
    // The original minimum survives all failed series. An incoming adjusted delay
    // equal to the limit succeeds despite the final eight advertised seconds.
    path.run([&LIMIT; 3], Read::Now, Ok((0, [0.28125; 3])))?;
    // Only the oldest row still sets the ceiling for this third observation.
    path.run([&LIMIT, &LIMIT, &RAISED], Read::Now, Err(ExcessPeerDelay))?;
    path.run([&RAISED; 3], Read::Now, Err(ExcessPeerDelay))?;
    path.run([&LIMIT; 3], Read::Now, Ok((0, [0.28125; 3])))?;
    // Only two complete replacements evict all six 500 ms observations.
    path.run([&RAISED; 3], Read::Now, Ok((0, [0.3125; 3])))?;
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))
}

/// # Errors
/// Preserve failed receipts, elapsed time and reacquisition limits.
/// # Panics
/// A change in propagation delay must neither make old inputs immortal
/// nor reset a valid minimum just because the next exchange is delayed.
#[test]
fn history_worker_relearns_delay_after_full_expiry() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &ADMISSION)?;
    let first: Instant = path.warm()?;
    for longer in [&RAISED, &SPIKE, &RAISED] {
        path.run([longer; 3], Read::Now, Err(ExcessPeerDelay))?;
    }
    let last: Instant = path.previous.as_ref().ok_or(Failure::Control)?.ends[2];
    assert!(last > first);
    let tick: Duration = Duration::from_nanos(1);
    path.run(
        [&ORDINARY; 3],
        Read::Prepare(last.checked_add(tick).ok_or(Failure::Deadline)?),
        Err(ProtectedReceiptAdmission::Deadline),
    )?;
    await_processing_floor(last.checked_add(tick).ok_or(Failure::Deadline)?)?;
    path.run([&ABSOLUTE; 3], Read::Now, Err(HistoryNumerics))?;
    for _ in 0..2 {
        path.run([&ASYMMETRIC; 3], Read::Now, Ok((-536_870_912, [0.3125; 3])))?;
    }
    path.run([&SPIKE; 3], Read::Now, Err(ExcessPeerDelay))?;
    path.run([&RAISED; 3], Read::Now, Ok((0, [0.3125; 3])))
}

/// # Errors
/// Exercise a cutoff crossing even for a delay that would be displaced.
/// # Panics
/// Require acceptance at equality and refusal one nanosecond later.
#[test]
fn history_worker_checks_delay_donor_at_close() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for (index, (slot, admission)) in SLOTS.iter().zip(&ADMISSIONS).enumerate() {
        let mut path: Path = Path::new(slot, admission)?;
        let first: Instant = path.warm()?;
        let (close, result): (Instant, Outcome) = if index == 0 {
            (first, Ok((0, [0.25; 3])))
        } else {
            (
                first
                    .checked_add(Duration::from_nanos(1))
                    .ok_or(Failure::Deadline)?,
                Err(ProtectedReceiptAdmission::Deadline),
            )
        };
        path.run([&ORDINARY; 3], Read::Close(close), result)?;
        assert_at(
            path.authority
                .history_slot(&path.position)
                .map_err(Failure::SourcePolicy)?
                .floor(),
            close,
        );
    }
    Ok(())
}

/// # Errors
/// Retain setup and checked declaration failures.
/// # Panics
/// A changed port, equal labels on a different issuer or a silent opt-out
/// cannot substitute for an explicit path change on the same clock.
#[test]
fn history_worker_requires_original_delay_path() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &ADMISSION)?;
    path.warm()?;
    // Both jobs agree internally. The committed clock connects their reads.
    path.run(
        [&ORDINARY; 3],
        Read::Boundary(|job, _, _| job.adjustment.adjustment += 1_u64 << 32),
        Err(ProtectedReceiptAdmission::NativeAdjustmentChanged),
    )?;
    // The refused job spent its slot. Touch the wall edge of a committed neighbor.
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
    path.run(
        [&ORDINARY; 3],
        Read::Boundary(|job, qpc, wall| {
            // Job reads reverse one raw tick. All packet spans still advance.
            job.brackets[0] = JobClockBracket::fixture(NonZeroU64::MIN, [qpc, qpc], wall - 1);
        }),
        Err(ProtectedReceiptAdmission::NativeFiletimeReversed),
    )?;
    let initial: Arc<HistoryMappingOwner> = Arc::clone(&path.issuer);
    path.peer.set_port(124);
    path.run([&ORDINARY; 3], Read::Now, Err(ForeignMapping))?;
    path.peer = PEER;
    for enabled in [true, false] {
        path.issuer = Arc::new(declare(&path.position, &path.clock, 17, enabled)?);
        path.run([&ORDINARY; 3], Read::Now, Err(ForeignMapping))?;
    }
    path.issuer = Arc::clone(&initial);
    path.run([&RAISED; 3], Read::Now, Err(ExcessPeerDelay))?;
    initial
        .replace(Some(path_mapping(&path.position, &path.clock, 17, true)?))
        .map_err(|_| Failure::Control)?;
    path.run([&ORDINARY; 3], Read::Now, Err(ForeignMapping))?;
    path.issuer = Arc::new(declare(&path.position, &path.clock, 18, true)?);
    path.run([&RAISED; 3], Read::Now, Ok((0, [0.3125; 3])))?;
    path.issuer = initial;
    path.run([&ORDINARY; 3], Read::Now, Err(ForeignMapping))
}

/// Disabling the comparison on a new path must not resurrect an earlier
/// declaration. This holds even across another unfiltered association.
/// # Errors
/// Propagate any incomplete acquisition or missing original evidence.
/// # Panics
/// Require the higher generation to survive both forms of stale reissue.
#[test]
fn history_worker_retains_path_across_unfiltered_series() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &ADMISSION)?;
    path.warm()?;
    let initial: Arc<HistoryMappingOwner> = Arc::clone(&path.issuer);

    path.issuer = Arc::new(declare(&path.position, &path.clock, 18, false)?);
    // A new path can discard the delays, but the original clock still applies.
    path.pair(
        &ORDINARY,
        Read::Boundary(|job, qpc, wall| {
            job.brackets[0] = JobClockBracket::fixture(NonZeroU64::MIN, [qpc, qpc], wall - 1);
        }),
        None,
        Err(ProtectedReceiptAdmission::NativeFiletimeReversed),
    )?;
    path.run([&RAISED; 3], Read::Now, Ok((0, [0.3125; 3])))?;
    // No delay donors exist. Only the earlier publication can refute this job.
    path.run(
        [&ORDINARY; 3],
        Read::Boundary(|job, _, _| job.adjustment.adjustment += 1_u64 << 32),
        Err(ProtectedReceiptAdmission::NativeAdjustmentChanged),
    )?;
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
    path.issuer = initial;
    path.run([&RAISED; 3], Read::Now, Err(ForeignMapping))?;
    path.issuer = Arc::new(declare(&path.position, &path.clock, 16, false)?);
    path.run([&ORDINARY; 3], Read::Now, Err(ForeignMapping))?;

    path.issuer = Arc::new(declare(&path.position, &path.clock, 19, true)?);
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
    // Exactly the sixth new value still belongs to warmup.
    path.run(
        [&ORDINARY, &ORDINARY, &SPIKE],
        Read::Now,
        Ok((0, [0.25, 0.25, 0.375])),
    )?;
    path.run([&SPIKE; 3], Read::Now, Err(ExcessPeerDelay))
}

/// Exercise the adjusted value when the raw round trip is zero or negative
/// and smaller than the sum of the local quantum and the peer precision.
/// # Errors
/// Propagate incomplete measurement or retirement.
/// # Panics
/// Require the exact floor before comparison, weighting and projection.
#[test]
fn history_worker_keeps_precision_floor_on_path() -> Result<(), Failure> {
    const HALF: f64 = 513.0 / 1_048_576.0; // (2⁻¹⁰ + 2⁻¹⁹) / 2.
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &ADMISSION)?;
    path.run([&ZERO; 3], Read::Now, Ok((0, [HALF; 3])))?;
    path.run([&SHORT; 3], Read::Now, Ok((0, [HALF; 3])))?;
    path.run([&ZERO, &SHORT, &SHORT], Read::Now, Ok((0, [HALF; 3])))?;
    path.run([&ORDINARY; 3], Read::Now, Err(ExcessPeerDelay))
}

/// # Errors
/// Exercise each original restriction epoch separately through the same supplier.
/// # Panics
/// A re-enable must not preserve old authority or spend old evidence a second time.
#[test]
fn history_worker_checks_delay_restriction_epochs() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for (endpoint, (slot, admission)) in
        [false, true].into_iter().zip(SLOTS.iter().zip(&ADMISSIONS))
    {
        let mut path: Path = Path::new(slot, admission)?;
        path.warm()?;
        let target: SourcePolicyTarget = if endpoint {
            path.authority.endpoint_target(PEER)
        } else {
            let source: SourceHandle = path.authority.source(0).map_err(Failure::SourcePolicy)?;
            path.authority.source_target(&source)
        }
        .map_err(Failure::SourcePolicy)?;
        path.authority
            .reenable(&[target])
            .map_err(Failure::SourcePolicy)?;
        path.run(
            [&ORDINARY; 3],
            Read::Now,
            Err(ProtectedReceiptAdmission::SourcePolicy(
                SourcePolicyError::Stale,
            )),
        )?;
        let last: Instant = path.previous.as_ref().ok_or(Failure::Control)?.ends[2];
        await_processing_floor(
            last.checked_add(Duration::from_nanos(1))
                .ok_or(Failure::Deadline)?,
        )?;
        path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
    }
    Ok(())
}

/// Both sides of an inclusive singleton end on an unfiltered path.
/// # Errors
/// Preserve the real worker's setup and retirement checks.
/// # Panics
/// Require exact original timing. A live row cannot become a nonvoter.
#[test]
fn history_worker_preserves_singleton_at_missing_stamp() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static CLAIMS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    for (index, (slot, claim)) in SLOTS.iter().zip(&CLAIMS).enumerate() {
        let mut path: Path = Path::new(slot, claim)?;
        path.issuer = Arc::new(declare(&path.position, &path.clock, 17, false)?);
        path.pair(&ORDINARY, Read::Now, None, Ok(0.25))?;
        let (original, _, end): (Weak<ManagedProtectedHistory>, MonotonicNs, Instant) =
            path.singleton()?;
        let through: Instant = original
            .upgrade()
            .ok_or(Failure::Control)?
            .history()
            .receipt()
            .accepted_at()
            .checked_add(AGE)
            .ok_or(Failure::Deadline)?;
        assert_at(Some(end), through);
        if index == 2 {
            // The singleton closed at tick 24. The packets still start at
            // tick 24, but the enclosing job opens one tick too soon.
            assert_eq!(path.clock_edge.get(), 24);
            path.clock_edge.set(23);
            path.missing(
                through
                    .checked_add(Duration::from_nanos(1))
                    .ok_or(Failure::Deadline)?,
                Err(ProtectedReceiptAdmission::Deadline),
            )?;
            path.missing(
                Instant::now()
                    .checked_add(Duration::from_millis(200))
                    .ok_or(Failure::Deadline)?,
                Ok(()),
            )?;
        } else if index == 1 {
            path.missing(
                through
                    .checked_add(Duration::from_nanos(1))
                    .ok_or(Failure::Deadline)?,
                Ok(()),
            )?;
        } else {
            path.missing(through, Err(ProtectedReceiptAdmission::HistoryPresent))?;
        }
    }
    Ok(())
}

/// Give a later singleton a shorter lifetime than its earlier delay donors.
/// A newly declared path disables measured reuse but cannot prove expiry.
/// # Errors
/// Preserve controlled worker failures and missing admission evidence.
/// # Panics
/// Require the last original donor to veto exclusion through its inclusive end.
#[test]
fn history_worker_preserves_delay_donors_at_missing_stamp() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for (expired, (slot, claim)) in [false, true].into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
        let mut path: Path = Path::new(slot, claim)?;
        path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))?;
        let donors: [Instant; 3] = path.previous.as_ref().ok_or(Failure::Control)?.ends;
        let limit: Instant = donors[0]
            .checked_sub(Duration::from_millis(350))
            .ok_or(Failure::Deadline)?;
        path.pair(&ORDINARY, Read::Now, Some(limit), Ok(0.25))?;
        let tick: Duration = Duration::from_nanos(1);
        assert_at(limit.checked_sub(tick), path.singleton()?.2);
        assert!(donors[1] < donors[2]);
        path.issuer = Arc::new(declare(&path.position, &path.clock, 18, true)?);
        if expired {
            path.missing(
                donors[2].checked_add(tick).ok_or(Failure::Deadline)?,
                Ok(()),
            )?;
        } else {
            path.missing(donors[2], Err(ProtectedReceiptAdmission::HistoryPresent))?;
        }
    }
    Ok(())
}
