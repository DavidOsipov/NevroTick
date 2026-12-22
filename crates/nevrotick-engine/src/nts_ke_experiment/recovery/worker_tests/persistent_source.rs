// SPDX-License-Identifier: GPL-2.0-only
//! Actual successive joined workers directed at one persistent source history.

use std::net::{SocketAddr, UdpSocket};
use std::num::NonZeroU64;
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, MutexGuard, OnceLock, Weak};
use std::time::{Duration, Instant};

use time_core::{
    DeclaredObservationContext, ExactObservationRow, FixtureConditionedSource, FixtureContributor,
    FixtureProjectionTerms,
};
use time_domain::{
    EraWindow, LeapDataIdentity, LeapDateScope, LeapHistoryBefore, LeapKnowledge, MonotonicNs,
};

use super::{
    LoopbackSource, LoopbackSuccessor, PairPeerJoin, WAIT, assert_joined_quality,
    assert_pair_loopback_report, bind_managed_loopback_peer, loopback_quality_assumptions,
    numerics_tests, pair_loopback_config, prepare_loopback_source, spawn_pair_loopback_peer,
    submit_pair_loopback,
};
use crate::nts_ke_experiment::datagram::{ManagedProtectedHistory, ReceivedInvocation};
use crate::nts_ke_experiment::job::{
    CollectError, Hooks, ManagedWorker, Observation, ReceivingOutcome, SubmittedJob, Termination,
    WorkerSlot,
};
use crate::nts_ke_experiment::power_target::{ManagedPowerObservation, PowerTarget};
use crate::nts_ke_experiment::receiving::{
    FixtureNativeCapture, HistoryDeclaration, HistoryMapping, HistoryMappingOwner,
    ManagedReceivingContext, MappingBounds, ReceiptCalendar, SourceAttempt, SourceHistory,
};
use crate::nts_ke_experiment::{
    Config, Failure, InvocationCompletion, ManagedObservedJob, ManagedSuccessorEffect,
    ObservedInvocation, ProcessAdmission, finish_observing, prepare_managed_observed,
    receive_managed_joined,
};
use crate::{
    ConditionalQuality, DeclaredQualityAssumptions, ExperimentalProfile, ManagedProtectedReceipt,
    ManagedProtectedReport, ManagedProtectedTerminal, ProtectedReceiptAdmission, SoftwareClock,
    SourcePolicyError, SourcePolicySnapshot, SourceScale,
};

const PRECISION: f64 = 1.0 / 256.0;
const SKEW: f64 = 1.0 / 1_048_576.0;
const RECEIVE_LIMIT: Duration = Duration::from_secs(1);
const ACCEPT_LIMIT: Duration = Duration::from_millis(1_500);
const INITIAL_REVISION: u64 = 23;
const CLOCK_GENERATION: u64 = 11;
const PATH_GENERATION: u64 = 17;
const ERA: i128 = 1_i128 << 64;
const PEER_RECEIVE: u64 = 0x4455_6677_8899_aabb;
const PEER_TRANSMIT: u64 = 0x5566_7788_99aa_bbcc;

/// One policy root and its same actual endpoint, reused after each peer and worker join.
struct Fixture {
    installed: LoopbackSource,
    socket: UdpSocket,
    remote: SocketAddr,
    origin_bracket: Range<Instant>,
    mapping_end: Instant,
}

impl Fixture {
    /// Install the source once, recording an independent bracket around history creation.
    /// # Errors
    /// Preserve a missing local peer, configuration or monotonic observation.
    fn new() -> Result<Self, Failure> {
        let (socket, remote): (UdpSocket, SocketAddr) = bind_managed_loopback_peer()?;
        let lower: Instant = Instant::now();
        let installed: LoopbackSource =
            prepare_loopback_source(remote, Some(SourceScale::UnsmearedUtc))?;
        let upper: Instant = Instant::now();
        let mapping_end: Instant = upper
            .checked_add(Duration::from_secs(30))
            .ok_or(Failure::Deadline)?;
        Ok(Self {
            installed,
            socket,
            remote,
            origin_bracket: lower..upper,
            mapping_end,
        })
    }

    /// Wait only until the actual original policy's next allowed send, with a finite bound.
    /// # Errors
    /// Preserve unavailable state and refuse an unexpectedly long floor.
    fn wait_for_floor(&self) -> Result<(), Failure> {
        let snapshot: SourcePolicySnapshot =
            match self.installed.source.policy_snapshot(self.remote) {
                Ok(snapshot) => snapshot,
                Err(SourcePolicyError::UnknownEndpoint) => return Ok(()),
                Err(error) => return Err(Failure::SourcePolicy(error)),
            };
        let now: Instant = Instant::now();
        let floor: Instant = snapshot
            .source()
            .floor()
            .unwrap_or(now)
            .max(snapshot.endpoint().floor().unwrap_or(now));
        let delay: Duration = floor.checked_duration_since(now).unwrap_or(Duration::ZERO);
        if delay > WAIT {
            return Err(Failure::Deadline);
        }
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
        Ok(())
    }

    /// Supply an independent, synthetic calendar over the declared era-one dates.
    /// # Errors
    /// Refuse malformed mapping declarations rather than changing the real source.
    fn mapping(&self, uncertainty: Duration, crossing: bool) -> Result<HistoryMapping, Failure> {
        let profile: ExperimentalProfile = profile()?;
        let span: EraWindow = profile.dates();
        let scope: LeapDateScope = LeapDateScope::new(span).map_err(|_| Failure::Control)?;
        let claim: EraWindow = EraWindow::new(
            ERA + i128::from(PEER_RECEIVE),
            ERA + i128::from(PEER_TRANSMIT),
        )
        .map_err(|_| Failure::Control)?;
        // A controlled month boundary on 1 January 2077 lies strictly between T2 and T3.
        let baseline: [(u64, i32); 1] = [(2_272_060_800, 10)];
        let changed: [(u64, i32); 2] = [(2_272_060_800, 10), (5_585_673_600, 11)];
        let records: &[(u64, i32)] = if crossing { &changed } else { &baseline };
        let knowledge: LeapKnowledge<'_> = LeapKnowledge::new(
            records,
            LeapHistoryBefore::new(6_000_000_001).map_err(|_| Failure::Control)?,
            None,
            None,
            LeapDataIdentity::new(1, [1; 32], [2; 32]).map_err(|_| Failure::Control)?,
        )
        .map_err(|_| Failure::Control)?;
        let calendar: ReceiptCalendar = ReceiptCalendar::new(&knowledge, scope, claim, span, None)
            .map_err(|_| Failure::Control)?;
        HistoryMapping::controlled(
            MappingBounds::new(
                self.installed.expected.clone(),
                self.origin_bracket.start..self.mapping_end,
                uncertainty,
                Duration::from_nanos(1),
                ACCEPT_LIMIT,
            ),
            calendar,
            HistoryDeclaration {
                profile,
                quality: assumptions()?,
                precision: PRECISION,
                skew: SKEW,
                receive_limit: RECEIVE_LIMIT,
                clock_generation: label(CLOCK_GENERATION)?,
                path_generation: label(PATH_GENERATION)?,
            },
        )
        .map_err(|_| Failure::Control)
    }
}

/// The shared controlled declaration covers local era-zero reads and one peer era.
/// # Errors
/// Refuse a declaration outside the admitted numeric domain.
fn profile() -> Result<ExperimentalProfile, Failure> {
    ExperimentalProfile::new(
        2_272_060_800,
        6_000_000_000,
        super::LOOPBACK_MEASUREMENT_ALLOWANCE_NS,
    )
    .map_err(|_| Failure::Control)
}

/// Keep the same independently checked arithmetic assumptions in all neighboring controls.
/// # Errors
/// Preserve the checked quality constructor's refusal.
fn assumptions() -> Result<DeclaredQualityAssumptions, Failure> {
    loopback_quality_assumptions(131_072.0)
}

/// Convert an explicitly chosen nonzero fixture label.
/// # Errors
/// Refuse a zero label before constructing a declaration.
fn label(value: u64) -> Result<NonZeroU64, Failure> {
    NonZeroU64::new(value).ok_or(Failure::Control)
}

/// The test's complete one-row historical observation; equality checks exact float bits.
#[derive(PartialEq, Eq)]
struct Snapshot {
    context: DeclaredObservationContext,
    key: NonZeroU64,
    reference: (u64, bool),
    phase: i128,
    peer_distance: u64,
    precision: u64,
    admission: MonotonicNs,
    contributor: (NonZeroU64, MonotonicNs, MonotonicNs, u64),
    terms: [u64; 3],
}

impl Snapshot {
    /// Inspect the real committed Core owner, including its absence of a fitted report during warmup.
    /// # Errors
    /// Refuse missing or altered history/timing shape.
    /// # Panics
    /// Fail if the decision row, population shape or retained source context differs.
    fn inspect(source: &FixtureConditionedSource) -> Result<Self, Failure> {
        let [row]: &[ExactObservationRow] = source.history().original_rows() else {
            return Err(Failure::Control);
        };
        let [decision]: &[ExactObservationRow] = source.history().decision_rows() else {
            return Err(Failure::Control);
        };
        assert!(std::ptr::eq(row, decision));
        assert_eq!(source.history().sample_count(), 1);
        assert_eq!(source.history().retained_prefix(), 0);
        assert_eq!(source.history().configured_minimum(), 3);
        assert!(source.history().report().is_none());
        let original_context: bool = row.context() == source.history().context();
        assert!(original_context, "retained source context changed");
        let Some((admission, [contributor], terms)): Option<(
            MonotonicNs,
            &[FixtureContributor],
            FixtureProjectionTerms,
        )> = source.committed_timing() else {
            return Err(Failure::Control);
        };
        Ok(Self {
            context: row.context(),
            key: row.observation_key(),
            reference: (row.reference_whole_ns(), row.reference_half()),
            phase: row.corrected_phase_numerator(),
            peer_distance: row.peer_distance_seconds().to_bits(),
            precision: source
                .history()
                .current_precision_seconds()
                .ok_or(Failure::Control)?
                .to_bits(),
            admission,
            contributor: (
                contributor.key(),
                contributor.received_at(),
                contributor.valid_through(),
                contributor.half_delay_seconds().to_bits(),
            ),
            terms: [
                terms.half_delay_seconds().to_bits(),
                terms.dispersion_seconds().to_bits(),
                terms.skew_seconds_per_second().to_bits(),
            ],
        })
    }
}

/// Select only the original mapping and an independently chosen disruption.
struct Trial<'a> {
    mapping: Option<&'a Arc<HistoryMappingOwner>>,
    closing_mapping: Option<&'a Arc<HistoryMappingOwner>>,
    withdraw_before_receiving: bool,
    at_cutoff: bool,
    expected: ProtectedReceiptAdmission,
}

impl<'a> Trial<'a> {
    /// A trial begins with only its original mapping and expected disposition.
    fn new(
        mapping: Option<&'a Arc<HistoryMappingOwner>>,
        expected: ProtectedReceiptAdmission,
    ) -> Self {
        Self {
            mapping,
            closing_mapping: None,
            withdraw_before_receiving: false,
            at_cutoff: false,
            expected,
        }
    }
}

/// Original joined coordinates retained independently of the publication consumer.
struct OriginalTimes {
    accepted: Instant,
    terminal: Instant,
    close: Instant,
    cutoff: Instant,
}

/// Original join and the independent peer observations for the same worker.
struct WorkerReadback {
    report: ManagedProtectedReport,
    times: OriginalTimes,
    peer: [super::LoopbackPeerLeg<Instant>; 2],
}

/// Retained source state, historical report and independent original times.
type TrialReadback = (Option<Snapshot>, ManagedProtectedReport, OriginalTimes);

/// Execute the actual ordinary two-request worker, take the terminal receipt once,
/// and let the normal joined consumer update the original source history if eligible.
/// # Errors
/// Preserve all peer, submission, original retirement and receiving failures.
/// # Panics
/// Fail if the original admissions or measured join ages change.
fn run_trial(
    fixture: &Fixture,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    trial: &Trial<'_>,
) -> Result<TrialReadback, Failure> {
    fixture.wait_for_floor()?;
    let mut owner: MutexGuard<'_, SourceHistory> = fixture
        .installed
        .authority
        .history_slot(&fixture.installed.expected)
        .map_err(Failure::SourcePolicy)?;
    let mut attempt: SourceAttempt<'_> = owner
        .begin(&fixture.installed.expected)
        .map_err(Failure::SourcePolicy)?;
    let (report, times): (ManagedProtectedReport, OriginalTimes) =
        run_worker(fixture, slot, admission, trial, &mut attempt)?;
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(
        first.admission(),
        ProtectedReceiptAdmission::MappingUnavailable
    );
    assert_eq!(terminal.admission(), trial.expected);
    let expected_delay: Duration = times
        .terminal
        .checked_duration_since(times.accepted)
        .ok_or(Failure::Deadline)?;
    let original_delay: bool = terminal.acceptance_to_join_delay() == Some(expected_delay);
    assert!(original_delay, "original terminal join delay changed");
    assert!(report.receive_ages_at_terminal_join().is_some());
    drop(attempt);
    let snapshot: Option<Snapshot> = owner.committed().map(Snapshot::inspect).transpose()?;
    Ok((snapshot, report, times))
}

/// Execute and retire the actual original worker while retaining the source and power owners.
/// # Errors
/// Preserve source preparation, peer, collection and original receiving failure.
/// # Panics
/// Fail if either worker or peer loses custody, a duplicate changes the source floor,
/// or the original power observation and retirement state differ.
fn run_worker(
    fixture: &Fixture,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    trial: &Trial<'_>,
    attempt: &mut SourceAttempt<'_>,
) -> Result<(ManagedProtectedReport, OriginalTimes), Failure> {
    let config: Config =
        pair_loopback_config(&fixture.installed.authority, &fixture.installed.expected)?;
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let power: PowerTarget = PowerTarget::new();
    let worker: ManagedWorker = ManagedWorker::new(slot);
    let ManagedObservedJob {
        reservation,
        active,
        stop,
        receiving,
    }: ManagedObservedJob<'_> =
        prepare_managed_observed(config, Some(cutoff), &worker, &power, None)
            .map_err(|_| Failure::Control)?;
    let mut receiving: ManagedReceivingContext = receiving
        .bind_history(attempt)
        .map_err(|_| Failure::Control)?;
    if let Some(mapping) = trial.mapping {
        receiving = receiving.with_history_mapping(mapping.lease().ok_or(Failure::Control)?);
    }
    if let Some(mapping) = trial.closing_mapping {
        receiving =
            receiving.with_history_closing_mapping(mapping.lease().ok_or(Failure::Control)?);
    }
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let WorkerReadback {
        report,
        times,
        peer,
    }: WorkerReadback = std::thread::scope(|scope| -> Result<WorkerReadback, Failure> {
        let peer_join: PairPeerJoin<'_> =
            spawn_pair_loopback_peer(scope, &fixture.socket, LoopbackSuccessor::ApplyOrdinary)?;
        let submitted: SubmittedJob = submit_pair_loopback(
            reservation,
            admission,
            Arc::clone(&provider),
            cutoff,
            fixture.remote,
            Hooks::none(),
        )
        .map_err(|_| Failure::Control)?;
        drop(worker);
        let joined: ReceivingOutcome = submitted.receive().map_err(|_| Failure::Control)?;
        assert!(matches!(submitted.receive(), Err(CollectError::NotReady)));
        assert_eq!(slot.sealed_count(), Ok(0));
        assert_eq!(provider.get().map(Weak::strong_count), Some(0));
        let (receiving, times): (ManagedReceivingContext, OriginalTimes) =
            original_receiving(joined.original_joined(), receiving, cutoff, trial.at_cutoff)?;
        if trial.withdraw_before_receiving {
            trial
                .mapping
                .ok_or(Failure::Control)?
                .replace(None)
                .map_err(|_| Failure::Control)?;
        }
        let mut result: Result<ReceivedInvocation, crate::nts_ke_experiment::RunFailed> =
            receive_managed_joined(
                joined,
                Some(profile()?),
                &receiving,
                &active,
                Some(&mut *attempt),
                #[cfg(windows)]
                || None,
            );
        if trial.expected == ProtectedReceiptAdmission::HistoryCommitted {
            let Ok(ReceivedInvocation::ManagedSuccessor(original)) = &mut result else {
                return Err(Failure::Control);
            };
            let floor: Option<Instant> = attempt.floor();
            original.finish_source_history(&receiving, &active, attempt);
            let unchanged_floor: bool = attempt.floor() == floor;
            assert!(
                unchanged_floor,
                "duplicate receipt changed the source floor"
            );
        }
        let observed: ObservedInvocation = finish_observing(result, &stop, Some(active), || Ok(()));
        let report: ManagedProtectedReport =
            ManagedProtectedReport::from_observed(Ok(observed)).map_err(|_| Failure::Control)?;
        let peer: [super::LoopbackPeerLeg<Instant>; 2] =
            peer_join.join().map_err(|_| Failure::Control)??;
        Ok(WorkerReadback {
            report,
            times,
            peer,
        })
    })?;
    assert_pair_loopback_report(&report, &fixture.installed.expected, cutoff, peer)?;
    assert_eq!(
        report.power_observation(),
        Some(ManagedPowerObservation::NoEventObserved)
    );
    assert!(power.prepare().is_ok());
    let retirement_deadline: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    assert_eq!(
        slot.observer().poll_until(retirement_deadline),
        Observation::Taken
    );
    Ok((report, times))
}

/// Model the checked original native brackets at the actual joined allocations,
/// and select deterministic processing reads relative to the real terminal commit.
/// # Errors
/// Refuse missing or abnormal worker results and any vanished clock coordinate.
/// # Panics
/// Fail if the original worker did not retire normally or preparation misses its cutoff.
fn original_receiving(
    joined: &crate::nts_ke_experiment::job::JoinedOutcome,
    receiving: ManagedReceivingContext,
    cutoff: Instant,
    at_cutoff: bool,
) -> Result<(ManagedReceivingContext, OriginalTimes), Failure> {
    assert_eq!(joined.termination, Termination::Returned);
    assert!(joined.retired);
    let first: &Arc<ManagedProtectedHistory> = joined.first_receipt().ok_or(Failure::Control)?;
    let Some(Ok(InvocationCompletion::ManagedSuccessor(terminal))) = joined.operation.as_ref()
    else {
        return Err(Failure::Control);
    };
    let Ok(ManagedSuccessorEffect::Ordinary(last)) = &terminal.result else {
        return Err(Failure::Control);
    };
    let terminal: Instant = last.history().committed_at();
    let accepted: Instant = last.history().receipt().accepted_at();
    let prepare: Instant = terminal
        .checked_add(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    let close: Instant = if at_cutoff {
        cutoff
    } else {
        prepare
            .checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?
    };
    assert!(prepare < cutoff);
    let base: u64 = 134_413_641_600_000_000;
    let context: ManagedReceivingContext = receiving
        .with_fixture_native_captures(
            &[Arc::clone(first), Arc::clone(last)],
            [
                FixtureNativeCapture {
                    qpc: 10,
                    filetime: [base, base + 1, base + 2],
                },
                FixtureNativeCapture {
                    qpc: 11,
                    filetime: [base + 2, base + 3, base + 4],
                },
            ],
            None,
        )
        .with_observed_pair([terminal, terminal])
        .with_history_publication_reads([prepare, close]);
    Ok((
        context,
        OriginalTimes {
            accepted,
            terminal,
            close,
            cutoff,
        },
    ))
}

/// Inspect the actual committed row with separately expected signed phase, reference
/// half tick, source identity labels, inclusive lifetime and original root geometry.
/// # Errors
/// Preserve missing numerical report or unrepresentable independent chart arithmetic.
/// # Panics
/// Fail if any committed numerical, identity or timing field differs from the original.
fn assert_commit(
    fixture: &Fixture,
    row: &Snapshot,
    report: &ManagedProtectedReport,
    times: &OriginalTimes,
    ordinal: u64,
    revision: u64,
) -> Result<Instant, Failure> {
    let ManagedProtectedTerminal::Ordinary(receipt) = report.terminal() else {
        return Err(Failure::Control);
    };
    let declared: DeclaredQualityAssumptions = assumptions()?;
    let quality: ConditionalQuality<'_, ManagedProtectedReceipt> = report
        .terminal_quality(&declared)
        .ok_or(Failure::Control)?
        .map_err(|_| Failure::Control)?;
    assert_joined_quality(
        &quality,
        receipt,
        &declared,
        (7, -19, 0xcafe_4321, 0xa0b0_9080),
        [PEER_RECEIVE, PEER_TRANSMIT],
    )?;
    assert_eq!(row.context.logical_source().get(), 1);
    assert_eq!(
        row.context.configuration_generation(),
        fixture.installed.expected.generation()
    );
    assert_eq!(row.context.association_generation().get(), ordinal);
    assert_eq!(row.context.clock_generation().get(), CLOCK_GENERATION);
    assert_eq!(row.context.mapping_generation().get(), revision);
    assert_eq!(row.context.path_generation().get(), PATH_GENERATION);
    assert_eq!(row.key.get(), ordinal);
    assert_eq!(row.contributor.0, row.key);
    assert_eq!(row.precision, PRECISION.to_bits());
    let origin: Instant = times
        .close
        .checked_sub(Duration::from_nanos(row.admission.nanoseconds()))
        .ok_or(Failure::Deadline)?;
    assert!(fixture.origin_bracket.start <= origin && origin <= fixture.origin_bracket.end);
    let [send, _, receive]: [SoftwareClock; 3] = receipt.application_clock_captures();
    let reference_sum: u128 = send
        .monotonic()
        .checked_duration_since(origin)
        .ok_or(Failure::Deadline)?
        .as_nanos()
        + receive
            .monotonic()
            .checked_duration_since(origin)
            .ok_or(Failure::Deadline)?
            .as_nanos();
    let exact_reference: bool =
        u128::from(row.reference.0) * 2 + u128::from(row.reference.1) == reference_sum;
    assert!(
        exact_reference,
        "committed reference differs from the original midpoint"
    );
    let wall_sum: i128 = numerics_tests::ntp_nanoseconds(send.utc())?
        + numerics_tests::ntp_nanoseconds(receive.utc())?;
    let peer_sum: i128 = ERA * 2 + i128::from(PEER_RECEIVE) + i128::from(PEER_TRANSMIT);
    let phase: i128 = 1_000_000_000 * peer_sum - (1_i128 << 32) * wall_sum;
    let exact_phase: bool = row.phase == phase && row.phase == quality.nominal_phase().numerator();
    assert!(
        exact_phase,
        "committed phase differs from the original receipt"
    );
    let exact_distance: bool = row.peer_distance == quality.peer_distance_seconds().to_bits();
    assert!(exact_distance, "committed peer distance changed");
    let half_delay: u64 = (quality.root_delay_seconds() / 2.0).to_bits();
    let exact_terms: bool = row.contributor.3 == half_delay
        && row.terms
            == [
                half_delay,
                quality.root_dispersion_seconds().to_bits(),
                SKEW.to_bits(),
            ];
    assert!(exact_terms, "committed root geometry changed");
    let expires: Instant = receipt
        .received_at()
        .checked_add(RECEIVE_LIMIT)
        .ok_or(Failure::Deadline)?
        .min(
            times
                .accepted
                .checked_add(ACCEPT_LIMIT)
                .ok_or(Failure::Deadline)?,
        )
        .min(
            times
                .cutoff
                .min(fixture.mapping_end)
                .checked_sub(Duration::from_nanos(1))
                .ok_or(Failure::Deadline)?,
        );
    let exact_lifetime: bool = origin
        .checked_add(Duration::from_nanos(row.contributor.1.nanoseconds()))
        == Some(receipt.received_at())
        && origin.checked_add(Duration::from_nanos(row.contributor.2.nanoseconds()))
            == Some(expires);
    assert!(
        exact_lifetime,
        "committed receive or eligibility cutoff changed"
    );
    Ok(origin)
}

/// Begin with a real committed row; withdraw the original issuer after the next
/// append is prepared, and then issue new evidence to the same source owner.
/// # Errors
/// Preserve fixture, worker, receiving and independent observation failures.
/// # Panics
/// Fail if withdrawal changes history, fresh reissue fails to renew it, or associations repeat.
#[test]
fn persistent_source_history_refuses_withdrawal_and_reissues() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let fixture: Fixture = Fixture::new()?;
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let observed: Arc<AtomicUsize> = Arc::clone(&visits);
    let mapping: Arc<HistoryMappingOwner> = Arc::new(
        HistoryMappingOwner::new(
            label(INITIAL_REVISION)?,
            fixture.mapping(Duration::ZERO, false)?,
        )
        .with_before_publish(move |owner: &HistoryMappingOwner| {
            if observed.fetch_add(1, Ordering::AcqRel) == 1 {
                assert!(owner.replace(None).is_ok());
            }
        }),
    );
    let (first, first_report, first_times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[0],
        &ADMISSIONS[0],
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let first: Snapshot = first.ok_or(Failure::Control)?;
    let origin: Instant = assert_commit(
        &fixture,
        &first,
        &first_report,
        &first_times,
        1,
        INITIAL_REVISION,
    )?;
    assert_eq!(visits.load(Ordering::Acquire), 1);
    let (refused, refused_report, _): TrialReadback = run_trial(
        &fixture,
        &SLOTS[1],
        &ADMISSIONS[1],
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::MappingWithdrawn),
    )?;
    assert!(refused.as_ref() == Some(&first));
    assert_eq!(visits.load(Ordering::Acquire), 2);
    assert!(mapping.lease().is_none());
    mapping
        .replace(Some(fixture.mapping(Duration::ZERO, false)?))
        .map_err(|_| Failure::Control)?;
    let (fresh, fresh_report, fresh_times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[2],
        &ADMISSIONS[2],
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let fresh: Snapshot = fresh.ok_or(Failure::Control)?;
    let fresh_origin: Instant = assert_commit(
        &fixture,
        &fresh,
        &fresh_report,
        &fresh_times,
        3,
        INITIAL_REVISION + 2,
    )?;
    let same_chart: bool = fresh_origin == origin;
    assert!(same_chart, "fresh reissue replaced the source chart");
    assert!(fresh.admission > first.admission);
    assert_eq!(visits.load(Ordering::Acquire), 3);
    let [first, refused, fresh]: [ManagedProtectedReport; 3] =
        [first_report, refused_report, fresh_report];
    let [
        ManagedProtectedTerminal::Ordinary(first),
        ManagedProtectedTerminal::Ordinary(refused),
        ManagedProtectedTerminal::Ordinary(fresh),
    ] = [first.terminal(), refused.terminal(), fresh.terminal()]
    else {
        return Err(Failure::Control);
    };
    assert!(
        !first.same_ke_association(refused)
            && !first.same_ke_association(fresh)
            && !refused.same_ke_association(fresh)
    );
    Ok(())
}

/// Check equal-revision foreign custody, absent mapping, stale lease, independent
/// uncertainty, leap crossing and exact deadline against one retained owner.
/// # Errors
/// Preserve fixture, worker, receiving and independent observation failures.
/// # Panics
/// Fail if any refusal changes prior history or healthy reissue fails to renew it.
#[test]
fn persistent_source_history_refuses_foreign_and_invalid_mapping() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 8] = [const { WorkerSlot::new() }; 8];
    static ADMISSIONS: [ProcessAdmission; 8] = [const { ProcessAdmission::new() }; 8];
    let fixture: Fixture = Fixture::new()?;
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let observed: Arc<AtomicUsize> = Arc::clone(&visits);
    let original: Arc<HistoryMappingOwner> = Arc::new(
        HistoryMappingOwner::new(
            label(INITIAL_REVISION)?,
            fixture.mapping(Duration::ZERO, false)?,
        )
        .with_before_publish(move |_: &HistoryMappingOwner| {
            observed.fetch_add(1, Ordering::AcqRel);
        }),
    );
    let foreign: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::ZERO, false)?,
    ));
    let stale: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::ZERO, false)?,
    ));
    let uncertain: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::from_nanos(2), false)?,
    ));
    let crossed: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::ZERO, true)?,
    ));
    let (first, first_report, first_times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[0],
        &ADMISSIONS[0],
        &Trial::new(Some(&original), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let first: Snapshot = first.ok_or(Failure::Control)?;
    let origin: Instant = assert_commit(
        &fixture,
        &first,
        &first_report,
        &first_times,
        1,
        INITIAL_REVISION,
    )?;
    let cases: [Trial<'_>; 5] = [
        Trial {
            closing_mapping: Some(&foreign),
            ..Trial::new(Some(&original), ProtectedReceiptAdmission::ForeignMapping)
        },
        Trial::new(None, ProtectedReceiptAdmission::MappingUnavailable),
        Trial {
            withdraw_before_receiving: true,
            ..Trial::new(Some(&stale), ProtectedReceiptAdmission::MappingWithdrawn)
        },
        Trial::new(
            Some(&uncertain),
            ProtectedReceiptAdmission::MappingUncertainty,
        ),
        Trial::new(Some(&crossed), ProtectedReceiptAdmission::HistoryCalendar),
    ];
    for ((slot, admission), case) in SLOTS[1..6].iter().zip(&ADMISSIONS[1..6]).zip(cases) {
        let (refused, _, _): TrialReadback = run_trial(&fixture, slot, admission, &case)?;
        assert!(refused.as_ref() == Some(&first));
    }
    assert_eq!(visits.load(Ordering::Acquire), 2);
    let (restored, report, times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[6],
        &ADMISSIONS[6],
        &Trial::new(Some(&original), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let restored: Snapshot = restored.ok_or(Failure::Control)?;
    let restored_origin: Instant =
        assert_commit(&fixture, &restored, &report, &times, 7, INITIAL_REVISION)?;
    let same_chart: bool = restored_origin == origin;
    assert!(same_chart, "restored mapping replaced the source chart");
    assert!(restored.admission > first.admission);
    let (expired, _, _): TrialReadback = run_trial(
        &fixture,
        &SLOTS[7],
        &ADMISSIONS[7],
        &Trial {
            at_cutoff: true,
            ..Trial::new(Some(&original), ProtectedReceiptAdmission::Deadline)
        },
    )?;
    assert!(expired.as_ref() == Some(&restored));
    assert_eq!(visits.load(Ordering::Acquire), 4);
    Ok(())
}
