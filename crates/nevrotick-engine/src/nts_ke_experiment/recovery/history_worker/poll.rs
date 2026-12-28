// SPDX-License-Identifier: GPL-2.0-only
//! Compare actual protected sends under one catalogue authority. Only the
//! peer, mapping and clock inputs are controlled. Reopen an association for
//! each boundary so a refused packet cannot supply an unused cookie.

use std::cell::Cell;
use std::io;
use std::net::SocketAddr;
use std::num::NonZeroU64;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use time_core::{
    DeclaredOperator, FixtureCombinationSourceStatus, FixtureConditionedCombination,
    FixtureForecastWitness, FixtureFrequencyAdmission, FixtureOperatorFaultBudget,
    FixtureOperatorSupport,
};

use super::{
    Failure, HistoryClock, HistoryMappingLease, HistoryMappingOwner, PassCalculation, PassDecision,
    PassProbe, PassTrial, ProcessAdmission, RefreshTrial, ReturnTrial, WorkerSlot,
    check_refresh_gates, install_position, pass_leases,
};
use crate::nts_ke_experiment::association::ledger::LedgerError;
use crate::nts_ke_experiment::datagram::tests::{
    AssociationOwner, Backend, Config, Control, OperationCompletion, S2C, Script, ScriptRead,
    ScriptReady, ScriptSend, backend, entropy, fixtures, operation, runtime, script,
    with_fixed_publication,
};
use crate::nts_ke_experiment::managed_preview::CatalogueRead;
use crate::source_policy::{
    FixtureRequest, SourceBinding, fixture_control, fixture_send, isolated_authority,
};
use crate::{
    ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport, ManagedProtectedReceipt,
    ManagedProtectedSeriesReport, ManagedProtectedTerminal, ProtectedHistoryError,
    ProtectedOperatorObservation, SoftwareClock, SourceConfigurationSnapshot, SourceHandle,
    SourcePolicyAuthority, SourcePolicyError, SourcePolicyLimits, SourcePolicySnapshot,
};

const BASE: Duration = Duration::from_millis(8);
const TICK: Duration = Duration::from_nanos(1);
const OTHER_PORT: u16 = 124;

/// A new association exercises exactly one of these adapter boundaries.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Attempt {
    Early,
    Failed,
    Delivered,
}

/// Submit through the regular policy wait and sender. Script only the
/// reservation sample, after readiness, and observe entry counts separately.
/// # Errors
/// Propagate missing policy custody and component setup failures.
/// # Panics
/// Detect any early adapter call, refund or extra reservation.
pub(super) fn attempt(
    authority: &SourcePolicyAuthority,
    original: &SourceConfigurationSnapshot,
    source: &SourceHandle,
    start: Instant,
    at: Instant,
    expected: Attempt,
) -> Result<(), Failure> {
    super::super::persistent_source::await_processing_floor(start)?;
    let config: Config = Config::from_managed_protected(
        authority
            .authorize_protected_ke(original)
            .map_err(Failure::SourcePolicy)?,
    );
    with_fixed_publication(
        &config,
        start,
        S2C,
        &[(0x11, 12)],
        |owner: &mut AssociationOwner<'_>,
         control: &Control,
         peer: SocketAddr|
         -> Result<(), Failure> {
            let before: SourcePolicySnapshot = source
                .policy_snapshot(peer)
                .map_err(Failure::SourcePolicy)?;
            let send: ScriptSend = if expected == Attempt::Failed {
                ScriptSend::Failed(io::ErrorKind::PermissionDenied)
            } else {
                ScriptSend::Full
            };
            let mut selected: Script =
                Script::new(send, vec![ScriptRead::Packet(fixtures::HEALTHY, peer)]);
            selected.ready.push_back(ScriptReady::After(at));
            selected.archive_read = Some(start);
            selected.send_before = Some(SoftwareClock {
                mono: at,
                mono_after: at,
                utc: UNIX_EPOCH,
            });
            let mut adapter: Backend = backend(peer, selected);
            let result: Result<OperationCompletion<'_>, Failure> =
                runtime()?.block_on(operation(owner, control, entropy, &mut adapter));
            let observed: &Script = script(&adapter)?;
            let after: SourcePolicySnapshot = source
                .policy_snapshot(peer)
                .map_err(Failure::SourcePolicy)?;
            let calls: usize = usize::from(expected != Attempt::Early);
            assert_eq!(observed.send_calls, calls);
            assert_eq!(
                observed.receive_calls,
                usize::from(expected == Attempt::Delivered)
            );
            match expected {
                Attempt::Early => assert_eq!(
                    result.err(),
                    Some(Failure::SourcePolicy(SourcePolicyError::NotDue))
                ),
                Attempt::Failed => assert_eq!(
                    result.err(),
                    Some(Failure::Ledger(LedgerError::Send(
                        io::ErrorKind::PermissionDenied
                    )))
                ),
                Attempt::Delivered => assert!(result.is_ok()),
            }
            assert_eq!(owner.status().used, 1);
            for (old, new) in [
                (before.source(), after.source()),
                (before.endpoint(), after.endpoint()),
            ] {
                let floor: Option<Instant> = if expected == Attempt::Early {
                    old.floor()
                } else {
                    at.checked_add(old.interval())
                };
                assert_eq!(new.floor(), floor);
                assert_eq!(new.interval(), old.interval());
                assert_eq!(
                    new.revision(),
                    old.revision() + u64::from(expected != Attempt::Early)
                );
            }
            Ok(())
        },
    )
}

/// Vary exactly one eligibility fact or post-decision delivery outcome.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Trial {
    Supported,
    ConfirmationLost,
    PartialCap,
    AtCap,
    AlreadyDue,
    InputBefore,
    InputAt,
    InputAfter,
    PositiveGap,
    NegativeGap,
    WithdrawnBefore(usize),
    RetiredAfter(usize),
    LastReservation,
    RoomForBoth,
    NoLearning,
    Withdrawal,
    Gap,
    ChangedPort,
    InterveningSend,
    Rate,
    FailedSend,
}

/// Read the real final original and enforce existing three-request accounting.
/// # Errors
/// Refuse any partial or unadmitted series.
/// # Panics
/// Fail on an extra send, driver refund or observer error.
fn last(series: &ManagedProtectedSeriesReport) -> Result<&ManagedProtectedReceipt, Failure> {
    assert_eq!(series.driver_work(), (3, 3, 55));
    assert_eq!(series.power_unregistration_error(), None);
    let ManagedProtectedTerminal::Ordinary(terminal) = series.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(
        terminal.admission(),
        super::ProtectedReceiptAdmission::HistoryCommitted
    );
    assert!(series.evidence().is_some());
    Ok(terminal)
}

/// Check the positive premise without using any polling helper.
/// # Errors
/// Retain absence of the selected reference or comparison.
/// # Panics
/// Require freshly earned, complete support in both rounds.
fn earned(
    observation: &ProtectedOperatorObservation,
    renewed: Option<Trial>,
    learning: bool,
) -> Result<(), Failure> {
    use FixtureCombinationSourceStatus::{Contributor, Principal};

    let estimate: &FixtureConditionedCombination = observation
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or(Failure::Control)?;
    assert_eq!(estimate.statuses(), [Contributor, Principal]);
    assert!(
        estimate
            .operator_support()
            .as_ref()
            .and_then(FixtureOperatorSupport::bounds_q33)
            .is_some()
    );
    assert_eq!(estimate.principal_position(), 1);
    if !learning {
        assert!(observation.frequency().is_none());
        return Ok(());
    }
    let model: &time_core::FixtureConditionedFrequency =
        observation.frequency().ok_or(Failure::Control)?;
    assert!(
        matches!(model.admission(), FixtureFrequencyAdmission::Accepted { emitted_round } if emitted_round.get() == if renewed.is_some() {3} else {1})
    );
    assert!(model.closing_forecast().is_some() && observation.emission().is_some());
    if let Some(trial) = renewed {
        let difference: time_core::FixtureForecastDifference = model
            .forecast_difference()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        assert_eq!(difference.prior_round(), NonZeroU64::MIN);
        assert_eq!(difference.witness(0), Some(FixtureForecastWitness::Renewed));
        assert_eq!(difference.witness(1), Some(FixtureForecastWitness::Renewed));
        let (lower, upper): (i128, i128) = difference.bounds_q33();
        assert!(lower <= upper);
        match trial {
            Trial::PositiveGap => assert!(lower > 0),
            Trial::NegativeGap => assert!(upper < 0),
            _ => assert!(lower <= 0 && 0 <= upper),
        }
    }
    Ok(())
}

/// A different logical source can use its own schedule before the
/// deferred principal. Keep the new sample after this decision.
/// # Errors
/// Require a complete pass and preserve time, policy and sender failures.
/// # Panics
/// Detect a missing or delayed independent peer.
fn check_peer(
    probe: &PassProbe<'_>,
    pair: &ManagedProtectedCataloguePairReport,
    sent: Instant,
    decision: Instant,
) -> Result<(), Failure> {
    let independent: SourceHandle = probe.authority.source(0).map_err(Failure::SourcePolicy)?;
    let second: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    let other: Instant =
        last(&second.series()[0])?.application_clock_captures()[0].monotonic_after();
    let eligible: Instant = other.checked_add(BASE).ok_or(Failure::Deadline)?;
    let at: Instant = decision
        .checked_add(TICK)
        .ok_or(Failure::Deadline)?
        .max(eligible);
    assert!(
        at < sent
            .checked_add(Duration::from_millis(16))
            .ok_or(Failure::Deadline)?
    );
    attempt(
        probe.authority,
        &probe.positions[0],
        &independent,
        decision,
        at,
        Attempt::Delivered,
    )
}

/// Withdraw the exact outgoing revision after staging its successor and
/// before the new publication. A weak observer cannot prolong custody.
/// # Panics
/// Detect early retirement, replacement of the wrong issuer or a second
/// callback on the same original.
fn withdraw_predecessor(
    previous: &Weak<HistoryMappingOwner>,
    active: &HistoryMappingOwner,
    triggered: &AtomicBool,
) {
    let former: Option<Arc<HistoryMappingOwner>> = previous.upgrade();
    assert!(former.is_some());
    if let Some(original) = former {
        assert_eq!(Arc::strong_count(&original), 3);
        assert!(!std::ptr::eq(active, original.as_ref()));
        assert!(!triggered.swap(true, Ordering::SeqCst));
        assert_eq!(original.replace(None), Ok(()));
    }
}

/// Install two sources at fixed distinct addresses. The ordinary floor is
/// unchanged across all trials, including both caps.
/// # Errors
/// Preserve allocation and checked configuration refusals.
fn install(
    trial: Trial,
) -> Result<(SourcePolicyAuthority, [SourceConfigurationSnapshot; 2]), Failure> {
    let cap: Duration = match trial {
        Trial::AtCap => BASE,
        Trial::PartialCap => Duration::from_millis(12),
        _ => Duration::from_millis(32),
    };
    let limits: SourcePolicyLimits =
        SourcePolicyLimits::new(2, 3, BASE, cap).map_err(Failure::SourcePolicy)?;
    let mut authority: SourcePolicyAuthority =
        isolated_authority(limits).map_err(Failure::SourcePolicy)?;
    let positions: [SourceConfigurationSnapshot; 2] = [
        install_position(
            &mut authority,
            0,
            1,
            NonZeroU64::new(44).map(DeclaredOperator::new),
            Some(OTHER_PORT),
        )?,
        install_position(
            &mut authority,
            1,
            2,
            NonZeroU64::new(22).map(DeclaredOperator::new),
            None,
        )?,
    ];
    Ok((authority, positions))
}

/// All three authenticated exchanges of each job see the same wall shift.
/// Adjacent positions move by less than one peer radius. Replacing them in
/// order preserves current support but moves the final intersection clear
/// of the previous prediction. Check both signs against the Core result.
/// # Errors
/// Refuse missing wall captures or any clock arithmetic failure.
fn shifted_walls(trial: Trial) -> Result<Option<[SystemTime; 4]>, Failure> {
    if !matches!(trial, Trial::PositiveGap | Trial::NegativeGap) {
        return Ok(None);
    }
    let middle: SystemTime = super::series_vector(super::SeriesTrial::Aligned)?
        .1
        .ok_or(Failure::Control)?;
    let span: Duration = Duration::from_secs(1 << 27);
    let forward: SystemTime = middle.checked_add(span).ok_or(Failure::Deadline)?;
    let backward: SystemTime = middle.checked_sub(span).ok_or(Failure::Deadline)?;
    Ok(Some(if trial == Trial::PositiveGap {
        [
            forward,
            middle,
            backward,
            backward.checked_sub(span).ok_or(Failure::Deadline)?,
        ]
    } else {
        [
            backward,
            middle,
            forward,
            forward.checked_add(span).ok_or(Failure::Deadline)?,
        ]
    }))
}

/// Set the renewed leases' exclusive end independently of the terminal
/// send control. The inclusive last instant is one tick earlier.
/// # Errors
/// Refuse overflow instead of extending a lease.
fn renewal_end(trial: Trial, at: Instant, cutoff: Instant) -> Result<Instant, Failure> {
    let extra: u64 = match trial {
        Trial::InputBefore => 0,
        Trial::InputAt => 1,
        Trial::InputAfter => 2,
        _ => return Ok(cutoff),
    };
    at.checked_add(Duration::from_nanos(16_000_000 + extra))
        .ok_or(Failure::Deadline)
}

/// Compare the independent admission instant and the observed input
/// lifetime on the retained chart at the resolution of the source clock.
/// # Errors
/// Refuse any reversed or unrepresentable duration.
/// # Panics
/// Detect a fixture missing the intended boundary by even one tick.
fn check_cutoff(
    trial: Trial,
    sent: Instant,
    closed: &ProtectedOperatorObservation,
) -> Result<(), Failure> {
    let after_close: u64 = closed
        .earliest_input_cutoff()
        .nanoseconds()
        .checked_sub(closed.closing_coordinate().nanoseconds())
        .ok_or(Failure::Control)?;
    let elapsed: Duration = closed
        .checked_at()
        .checked_duration_since(sent)
        .ok_or(Failure::Deadline)?;
    let through: Duration = elapsed
        .checked_add(Duration::from_nanos(after_close))
        .ok_or(Failure::Deadline)?;
    match trial {
        Trial::InputBefore => assert_eq!(through, Duration::from_nanos(15_999_999)),
        Trial::InputAt => assert_eq!(through, Duration::from_millis(16)),
        Trial::InputAfter => assert_eq!(through, Duration::from_nanos(16_000_001)),
        _ => assert!(after_close > 16_000_000),
    }
    Ok(())
}

/// Observe the original clock and issuer custody after both passes.
/// # Panics
/// Only an actual request of unknown disposition invalidates this clock.
/// All issuer locks and extra ownership must have retired before the next send.
fn check_retirement(
    trial: Trial,
    clock: &HistoryClock,
    withdrawn: &AtomicBool,
    issuers: &[Arc<HistoryMappingOwner>],
    renewed: &[Arc<HistoryMappingOwner>],
) {
    assert_eq!(
        clock.closing().err(),
        (trial == Trial::ConfirmationLost).then_some(ProtectedHistoryError::MappingWithdrawn)
    );
    assert_eq!(
        withdrawn.load(Ordering::SeqCst),
        matches!(trial, Trial::WithdrawnBefore(_))
    );
    for owner in issuers.iter().chain(renewed) {
        assert_eq!(Arc::strong_count(owner), 1);
        assert!(!owner.gate_is_held());
    }
}

/// Establish two distinct operators with unchanged configurations. The
/// alternative port is admitted from the start, even on the control run.
/// # Errors
/// Preserve installation, clock, lease, worker and fresh association failures.
/// # Panics
/// Require the selected interruption, original receipts and actual next
/// sender under the same root. Never count submitted jobs as send calls.
fn observe(
    trial: Trial,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    let (authority, positions): (SourcePolicyAuthority, [SourceConfigurationSnapshot; 2]) =
        install(trial)?;
    let principal: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let request: PassTrial = PassTrial::Ranked {
        preferred: 1,
        end: None,
        calculation: PassCalculation::Supported(FixtureOperatorFaultBudget::NoFaults),
    };
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    // The original first position can expire on its own replacement turn.
    // Only that predecessor has an earlier end. The new series must succeed.
    let gap: Instant = start
        .checked_add(Duration::from_millis(160))
        .ok_or(Failure::Deadline)?;
    if trial == Trial::Gap {
        leases[0] = pass_leases(&positions[..1], &clock, start..gap, request)?.remove(0);
    }
    let issuers: Vec<Arc<HistoryMappingOwner>> = leases
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect();
    let withdrawn: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let later: Vec<Option<HistoryMappingLease>> = if let Trial::WithdrawnBefore(position) = trial {
        let previous: Weak<HistoryMappingOwner> = Arc::downgrade(&issuers[position]);
        let triggered: Arc<AtomicBool> = Arc::clone(&withdrawn);
        super::pass_leases_with(
            &positions,
            &clock,
            start..cutoff,
            request,
            23,
            move |index: usize, active: &HistoryMappingOwner| -> () {
                if position == index {
                    withdraw_predecessor(&previous, active, &triggered);
                }
            },
        )?
    } else {
        pass_leases(
            &positions,
            &clock,
            start..renewal_end(trial, gap, cutoff)?,
            request,
        )?
    };
    let renewed: Vec<Arc<HistoryMappingOwner>> = later
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect();
    leases.extend(later);
    let mut probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &issuers,
        request,
        PassDecision::Compare(2),
        cutoff,
    );
    probe.final_send = matches!(
        trial,
        Trial::InputBefore | Trial::InputAt | Trial::InputAfter
    )
    .then_some(gap);
    probe.pass_walls = shifted_walls(trial)?;
    probe.frequency = trial != Trial::NoLearning;
    probe.renewed_port = (trial == Trial::ChangedPort).then_some(OTHER_PORT);

    let (pair, original, injected): (
        ManagedProtectedCataloguePairReport,
        SourcePolicySnapshot,
        Option<Instant>,
    ) = acquire(
        trial,
        owners,
        &probe,
        leases,
        (&renewed, &clock),
        gap,
        &principal,
    )?;
    check_retirement(trial, &clock, &withdrawn, &issuers, &renewed);
    let (sent, decision): (Instant, Instant) = check_renewal(trial, &pair, &probe)?;
    if matches!(trial, Trial::Supported | Trial::WithdrawnBefore(_)) {
        check_peer(&probe, &pair, sent, decision)?;
    }
    check_delivery(
        trial, &probe, &principal, original, sent, decision, injected,
    )
}

/// Spend one prior reservation with space for six real sends and at
/// least the next reservation. The larger capacity also permits deferral.
/// # Errors
/// Preserve binding, budget and ordinary charge failures.
fn prior_request(trial: Trial, binding: &SourceBinding) -> Result<FixtureRequest, Failure> {
    let capacity: Option<u8> = match trial {
        Trial::LastReservation => Some(8),
        Trial::RoomForBoth => Some(9),
        _ => None,
    };
    if let Some(remaining) = capacity {
        crate::source_policy::fixture_remaining_source_revisions(binding, remaining)
            .map_err(Failure::SourcePolicy)?;
    }
    fixture_send(binding, &Arc::new(()), Instant::now()).map_err(Failure::SourcePolicy)
}

/// Drive both passes and capture the last charged pair before final
/// comparison. Any extra reservation or control uses the original binding.
/// # Errors
/// Return setup, submission, observer and missing-debit failures.
/// # Panics
/// Detect the wrong ordering, missed injection or incomplete pass.
fn acquire(
    trial: Trial,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    probe: &PassProbe<'_>,
    leases: Vec<Option<HistoryMappingLease>>,
    (renewed, clock): (&[Arc<HistoryMappingOwner>], &HistoryClock),
    gap: Instant,
    principal: &SourceHandle,
) -> Result<
    (
        ManagedProtectedCataloguePairReport,
        SourcePolicySnapshot,
        Option<Instant>,
    ),
    Failure,
> {
    let peer: SocketAddr = SocketAddr::from(([127, 0, 0, 2], 123));
    let binding: SourceBinding = principal.bind(peer).map_err(Failure::SourcePolicy)?;
    let mut pending: FixtureRequest = prior_request(trial, &binding)?;
    let staged: Cell<usize> = Cell::new(0);
    let preflight: Cell<Option<SourcePolicySnapshot>> = Cell::new(None);
    let mut injected: Option<Instant> = None;
    let lose = super::phase::lose_confirmation(probe, renewed, clock);
    let (pair, submitted): (ManagedProtectedCataloguePairReport, usize) = probe.run(
        owners,
        Some(ReturnTrial::Refresh(RefreshTrial::Equal)),
        leases,
        (trial == Trial::ConfirmationLost).then_some(&lose),
        &mut |edge: CatalogueRead| -> Instant {
            let closing: bool = edge == CatalogueRead::Closing;
            let position: usize = staged.get() - usize::from(closing);
            check_refresh_gates(probe, renewed, position, closing);
            if closing {
                let at: Instant = probe.projected.get().unwrap_or_else(Instant::now);
                probe.checked.set(Some(at));
                return at;
            }
            if trial == Trial::Gap && position == 1 {
                assert_eq!(
                    super::super::persistent_source::await_processing_floor(gap),
                    Ok(())
                );
            }
            let mut at: Instant = Instant::now();
            if position == 2 {
                let original: Option<SourcePolicySnapshot> = principal.policy_snapshot(peer).ok();
                assert!(original.is_some() && preflight.replace(original).is_none());
                let latest: Option<Instant> = probe
                    .authority
                    .history_slot(&probe.positions[1])
                    .ok()
                    .and_then(|slot| slot.floor())
                    .and_then(|time: Instant| time.checked_add(TICK));
                assert!(latest.is_some());
                at = latest.unwrap_or(at);
                if trial == Trial::AlreadyDue {
                    let late: Option<Instant> = original
                        .and_then(|event: SourcePolicySnapshot| event.source().floor())
                        .and_then(|debit: Instant| debit.checked_add(BASE));
                    assert!(late.is_some());
                    at = late.unwrap_or(at);
                } else if trial == Trial::InterveningSend {
                    let next: Option<Instant> =
                        original.and_then(|event: SourcePolicySnapshot| event.source().floor());
                    assert!(next.is_some_and(|due: Instant| due > at));
                    at = next
                        .and_then(|due: Instant| due.checked_add(TICK))
                        .unwrap_or(at);
                    assert!(fixture_send(&binding, &Arc::new(()), at).is_ok());
                    injected = Some(at);
                } else if trial == Trial::Rate {
                    assert_eq!(
                        fixture_control(&binding, &mut pending, u32::from_be_bytes(*b"RATE"), at),
                        Ok(())
                    );
                    injected = Some(at);
                }
            }
            probe.projected.set(Some(at));
            at
        },
        &mut |estimate: Option<&FixtureConditionedCombination>,
              support: Option<&FixtureOperatorSupport>|
         -> () {
            assert!(support.is_none());
            let index: usize = staged.get();
            assert_eq!(estimate.is_some(), index != 1);
            staged.set(index + 1);
            if let Trial::RetiredAfter(position) = trial
                && index == position + 1
            {
                assert_eq!(Arc::strong_count(&probe.issuers[position]), 1);
                assert_eq!(probe.issuers[position].replace(None), Ok(()));
            }
            if index == 2 && trial == Trial::Withdrawal {
                assert_eq!(renewed[0].replace(None), Ok(()));
            }
        },
    )?;
    assert_eq!(
        (submitted, staged.get()),
        (4, 3),
        "incomplete comparison for {trial:?}, error {:?}",
        pair.second()
            .and_then(ManagedProtectedCatalogueReport::operator_decision)
            .and_then(Result::err),
    );
    Ok((pair, preflight.take().ok_or(Failure::Control)?, injected))
}

/// Verify the narrow interruption and actual retained estimates before
/// relying on either send time. No scheduler calculation supplies the oracle.
/// # Errors
/// Propagate missing receipt, history, decision and model evidence.
/// # Panics
/// Detect any substitution of a different refusal for the selected trial.
fn check_renewal(
    trial: Trial,
    pair: &ManagedProtectedCataloguePairReport,
    probe: &PassProbe<'_>,
) -> Result<(Instant, Instant), Failure> {
    let initial: &ManagedProtectedCatalogueReport = pair.first();
    let replacement: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    for report in [initial, replacement] {
        assert_eq!(report.series().len(), 2);
        assert!(report.interruption().is_none() && report.power_unregistration_error().is_none());
        for series in report.series() {
            last(series)?;
        }
    }
    let before: ProtectedOperatorObservation = initial
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    let middle: &ProtectedOperatorObservation =
        pair.intermediate_decision(1).ok_or(Failure::Control)?;
    assert_eq!(
        before.earliest_input_cutoff() < middle.closing_coordinate(),
        trial == Trial::Gap
    );
    earned(&before, None, probe.frequency)?;
    let old: SocketAddr = last(&initial.series()[0])?.peer_endpoint();
    let new: SocketAddr = last(&replacement.series()[0])?.peer_endpoint();
    assert_eq!(old.ip(), new.ip());
    assert_eq!(old.port(), 123);
    assert_eq!(new.port(), probe.renewed_port.unwrap_or(123));
    let terminal: &ManagedProtectedReceipt = last(&replacement.series()[1])?;
    let sent: Instant = terminal.application_clock_captures()[0].monotonic_after();
    let mut decision: Instant = terminal.application_clock_captures()[2].monotonic_after();
    if trial == Trial::Withdrawal {
        assert_eq!(
            replacement.operator_decision(),
            Some(Err(ProtectedHistoryError::MappingWithdrawn))
        );
    } else {
        let closed: ProtectedOperatorObservation = replacement
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        earned(&closed, Some(trial), probe.frequency)?;
        decision = closed.checked_at();
        assert!(middle.earliest_input_cutoff() >= closed.closing_coordinate());
        if let Some(chosen) = probe.final_send {
            assert_eq!(sent.checked_duration_since(chosen), Some(Duration::ZERO));
        }
        check_cutoff(trial, sent, &closed)?;
    }
    Ok((sent, decision))
}

/// Reopen distinct associations against the retained logical source. Check
/// independently when both restrictions permit the first real adapter call.
/// # Errors
/// Propagate checked-time, policy and operation setup failures.
/// # Panics
/// Detect early entry, missed delivery, a shortened debit or persistent delay.
fn check_delivery(
    trial: Trial,
    probe: &PassProbe<'_>,
    principal: &SourceHandle,
    original: SourcePolicySnapshot,
    sent: Instant,
    decision: Instant,
    injected: Option<Instant>,
) -> Result<(), Failure> {
    let peer: SocketAddr = SocketAddr::from(([127, 0, 0, 2], 123));
    assert_eq!(original.source().floor(), sent.checked_add(BASE));
    assert_eq!(original.endpoint().floor(), sent.checked_add(BASE));
    let current: SourcePolicySnapshot = principal
        .policy_snapshot(peer)
        .map_err(Failure::SourcePolicy)?;
    let spacing: Duration = match trial {
        Trial::PartialCap => Duration::from_millis(12),
        Trial::Supported
        | Trial::ConfirmationLost
        | Trial::FailedSend
        | Trial::Rate
        | Trial::RoomForBoth
        | Trial::InputAfter
        | Trial::RetiredAfter(_) => Duration::from_millis(16),
        _ => BASE,
    };
    let from: Instant = injected.unwrap_or(sent);
    let due: Instant = from.checked_add(spacing).ok_or(Failure::Deadline)?;
    let interval: Duration = if trial == Trial::Rate { spacing } else { BASE };
    let raised: bool = spacing > BASE || injected.is_some();
    assert!(decision > sent);
    assert!(
        current.source().floor() == Some(due),
        "source polling decision for {trial:?}"
    );
    assert_eq!(current.endpoint().floor(), from.checked_add(interval));
    assert_eq!(current.source().interval(), interval);
    assert_eq!(current.endpoint().interval(), interval);
    assert_eq!(
        current.source().revision(),
        original.source().revision() + u64::from(raised)
    );
    assert_eq!(
        current.endpoint().revision(),
        original.endpoint().revision() + u64::from(injected.is_some())
    );
    let source: &SourceConfigurationSnapshot = &probe.positions[1];
    if trial == Trial::AlreadyDue {
        assert_eq!(due.checked_add(BASE), Some(decision));
        return attempt(
            probe.authority,
            source,
            principal,
            decision,
            decision,
            Attempt::Delivered,
        );
    }
    assert!(decision < due);
    let early: Instant = due.checked_sub(TICK).ok_or(Failure::Deadline)?;
    attempt(
        probe.authority,
        source,
        principal,
        decision,
        early,
        Attempt::Early,
    )?;
    let actual: Instant = if trial == Trial::PartialCap {
        due.checked_add(TICK).ok_or(Failure::Deadline)?
    } else {
        due
    };
    let delivery: Attempt = if trial == Trial::FailedSend {
        Attempt::Failed
    } else {
        Attempt::Delivered
    };
    attempt(
        probe.authority,
        source,
        principal,
        decision,
        actual,
        delivery,
    )?;
    if matches!(trial, Trial::LastReservation | Trial::RoomForBoth) {
        assert_eq!(current.source().revision(), u64::MAX - 1);
        let final_debit: SourcePolicySnapshot = principal
            .policy_snapshot(peer)
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(final_debit.source().revision(), u64::MAX);
        return Ok(());
    }
    let next: Instant = actual.checked_add(interval).ok_or(Failure::Deadline)?;
    attempt(
        probe.authority,
        source,
        principal,
        actual,
        next,
        Attempt::Delivered,
    )
}

/// Check denial and exact next eligibility on either side of a stable renewal.
/// # Errors
/// Propagate controlled setup, acquisition and sender failures.
#[test]
fn history_worker_defers_one_supported_poll() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static CLAIMS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    for (trial, owners) in [Trial::Supported, Trial::PartialCap, Trial::FailedSend]
        .into_iter()
        .zip(SLOTS.iter().zip(&CLAIMS))
    {
        observe(trial, owners)?;
    }
    Ok(())
}

/// A lost correction confirmation retires the clock but cannot make a
/// protected send eligible earlier or restore its original debit.
/// # Errors
/// Propagate controlled setup, acquisition and sender failures.
#[test]
fn history_worker_keeps_poll_after_lost_confirmation() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    observe(Trial::ConfirmationLost, (&SLOT, &CLAIM))
}

/// Lose the first or final supplier before its replacement. Retirement
/// after the same slot has changed hands keeps the continuous comparison.
/// # Errors
/// Propagate controlled setup, acquisition and sender failures.
#[test]
fn history_worker_keeps_poll_after_predecessor_withdrawal() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    for (trial, owners) in [
        Trial::RetiredAfter(0),
        Trial::RetiredAfter(1),
        Trial::WithdrawnBefore(0),
        Trial::WithdrawnBefore(1),
    ]
    .into_iter()
    .zip(SLOTS.iter().zip(&CLAIMS))
    {
        observe(trial, owners)?;
    }
    Ok(())
}

/// A lost handoff or changed endpoint vetoes deferral even after fresh learning.
/// # Errors
/// Propagate controlled setup, acquisition and sender failures.
#[test]
fn history_worker_keeps_ordinary_poll_after_interruption() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    for (trial, owners) in [
        Trial::Gap,
        Trial::ChangedPort,
        Trial::Withdrawal,
        Trial::NoLearning,
    ]
    .into_iter()
    .zip(SLOTS.iter().zip(&CLAIMS))
    {
        observe(trial, owners)?;
    }
    Ok(())
}

/// A new poll must finish strictly inside the original input horizon.
/// # Errors
/// Preserve missed timing, publication and real sender failures.
#[test]
fn history_worker_checks_poll_against_input_cutoff() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static CLAIMS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    for (trial, owners) in [Trial::InputBefore, Trial::InputAt, Trial::InputAfter]
        .into_iter()
        .zip(SLOTS.iter().zip(&CLAIMS))
    {
        observe(trial, owners)?;
    }
    Ok(())
}

/// Even a fresh unanimous learning round keeps ordinary spacing when
/// support is disjoint from the prediction in either direction.
/// # Errors
/// Preserve failure to produce an actual estimate or send.
#[test]
fn history_worker_keeps_poll_on_disjoint_support() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for (trial, owners) in [Trial::PositiveGap, Trial::NegativeGap]
        .into_iter()
        .zip(SLOTS.iter().zip(&CLAIMS))
    {
        observe(trial, owners)?;
    }
    Ok(())
}

/// An intervening charge or control retains its own interval and deadline.
/// # Errors
/// Propagate controlled setup, acquisition and sender failures.
#[test]
fn history_worker_preserves_stronger_poll_restrictions() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static CLAIMS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
    for (trial, owners) in [
        Trial::AtCap,
        Trial::LastReservation,
        Trial::RoomForBoth,
        Trial::AlreadyDue,
        Trial::InterveningSend,
        Trial::Rate,
    ]
    .into_iter()
    .zip(SLOTS.iter().zip(&CLAIMS))
    {
        observe(trial, owners)?;
    }
    Ok(())
}
