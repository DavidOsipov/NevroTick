// SPDX-License-Identifier: GPL-2.0-only
//! Compare actual protected sends under one catalogue authority. Only the
//! peer, mapping and clock inputs are controlled. Reopen an association for
//! each boundary so a refused packet cannot supply an unused cookie.

use std::cell::Cell;
use std::cmp::Ordering as Relation;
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

/// The same skew, error and maximum age apply at both limits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Growth {
    Tight,
    Wide,
}

impl Growth {
    /// Return the exclusive forecast growth cap in seconds.
    pub(super) const fn seconds(self) -> f64 {
        match self {
            Self::Tight => 0.25,
            Self::Wide => 2.0,
        }
    }
}

/// An earlier contributor can be the first to lose support. In these
/// two-source passes the later sender wins by distance alone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Window {
    /// Proposed send relative to the last whole ns inside A's horizon.
    Horizon(Relation),
    /// The 16 ms floor would exceed A's distance ceiling by one ulp.
    ExcessDistance,
    /// The cap pulls the same proposal back to the accepted side.
    CappedDistance,
    /// Raise the shared ceiling by one ulp for the same 16 ms.
    WiderDistance,
    /// Keep B young while A reaches the edge at its own replacement.
    ReplacedHorizon(Relation),
    /// Original A exceeds the distance ceiling only during the closing pause.
    ReplacedDistance,
    /// Same pause with room for the final outward step.
    ReplacedWithin,
}

impl Window {
    /// Clock offset from the floor of A's seed midpoint to its replacement
    /// close. The other cases target the final poll instead.
    const fn replacement_age(self) -> Option<Duration> {
        let ns: u64 = match self {
            Self::ReplacedHorizon(Relation::Less) => 249_999_999,
            Self::ReplacedHorizon(Relation::Equal) => 250_000_000,
            Self::ReplacedHorizon(Relation::Greater) => 250_000_001,
            Self::ReplacedDistance | Self::ReplacedWithin => 268_000_000,
            Self::Horizon(_)
            | Self::CappedDistance
            | Self::ExcessDistance
            | Self::WiderDistance => return None,
        };
        Some(Duration::from_nanos(ns))
    }
}

/// Sample A's original series while that slot is available.
/// # Errors
/// Refuse an unavailable, reversed or unrepresentable first midpoint.
/// # Panics
/// Require the original A root terms.
fn first_midpoint(probe: &PassProbe<'_>) -> Result<Instant, super::SubmitError> {
    use super::{PassEpoch, SubmitError};
    let earlier: &[SourceConfigurationSnapshot] =
        probe.positions.get(..1).ok_or(SubmitError::Control)?;
    let epochs: Vec<PassEpoch> = super::pass_epochs(probe.authority, earlier)
        .map_err(|_: Failure| -> SubmitError { SubmitError::Control })?;
    let row: &PassEpoch = epochs.first().ok_or(SubmitError::Control)?;
    check_root(row, 0x41a1_1111_3b13_1111);
    super::pass_midpoint(row).ok_or(SubmitError::Control)
}

/// Space the last send from the committed A midpoint in that pass.
/// In a replacement trial keep original B inside its own 250 ms
/// horizon while A expires. Leave all later sends unscripted.
/// # Errors
/// Refuse an absent midpoint or unrepresentable send.
/// # Panics
/// Require the original A root terms.
pub(super) fn terminal_send(
    probe: &PassProbe<'_>,
    seed: bool,
) -> Result<Option<Instant>, super::SubmitError> {
    let PassDecision::PollWindow(window): PassDecision = probe.decision else {
        return Ok(if seed { None } else { probe.final_send });
    };
    // A's horizon is 250 ms. Distance increases by 8.064 ulps at
    // 252 ms and crosses the rounding boundary during the next poll.
    let offset_ns: u64 = match (window, seed) {
        (Window::ReplacedDistance | Window::ReplacedWithin | Window::ReplacedHorizon(_), true) => {
            100_000_000
        }
        (Window::Horizon(Relation::Less), false) => 233_999_999,
        (Window::Horizon(Relation::Equal), false) => 234_000_000,
        (Window::Horizon(Relation::Greater), false) => 234_000_001,
        (Window::CappedDistance | Window::ExcessDistance | Window::WiderDistance, false) => {
            252_000_000
        }
        _ => return Ok(None),
    };
    first_midpoint(probe)?
        .checked_add(Duration::from_nanos(offset_ns))
        .map(Some)
        .ok_or(super::SubmitError::Control)
}

/// Vary exactly one eligibility fact or post-decision delivery outcome.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Trial {
    Supported,
    ConfirmationLost,
    PartialCap,
    AtCap,
    AlreadyDue,
    /// Last eligible tick relative to the proposed send, for both renewed mappings.
    CommonInput(Relation),
    /// Only A is short. Principal B still has ample mapping lifetime.
    ContributorInput(Relation),
    Model(Growth),
    /// Chart end relative to the capped send time.
    Chart(Relation),
    Window(Window),
    PositiveGap,
    NegativeGap,
    /// Both earlier passes agree until the second renewal moves support.
    LatePositiveGap,
    LateNegativeGap,
    AfterMovement(Prior),
    WithdrawnBefore(usize),
    RetiredAfter(usize),
    LastReservation,
    RoomForBoth,
    NoLearning,
    Withdrawal,
    /// Retire the whole chart after the last renewed fit and before the close.
    Calendar,
    /// Withdraw an actual supplier at the extra turn's final close.
    LastWithdrawal,
    Gap,
    /// Last eligible tick of the outgoing contributor relative to its replacement close.
    OutgoingInput(Relation),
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
        Trial::PartialCap | Trial::Chart(_) | Trial::Window(Window::CappedDistance) => {
            Duration::from_millis(12)
        }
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
fn shifted_walls(trial: Trial) -> Result<Option<[SystemTime; 6]>, Failure> {
    let late: bool = match trial {
        Trial::PositiveGap | Trial::NegativeGap => false,
        Trial::LatePositiveGap | Trial::LateNegativeGap => true,
        _ => return Ok(None),
    };
    let middle: SystemTime = super::series_vector(super::SeriesTrial::Aligned)?
        .1
        .ok_or(Failure::Control)?;
    let span: Duration = Duration::from_secs(1 << 27);
    let forward: SystemTime = middle.checked_add(span).ok_or(Failure::Deadline)?;
    let backward: SystemTime = middle.checked_sub(span).ok_or(Failure::Deadline)?;
    let (first, next, last): (SystemTime, SystemTime, SystemTime) =
        if matches!(trial, Trial::PositiveGap | Trial::LatePositiveGap) {
            (
                forward,
                backward,
                backward.checked_sub(span).ok_or(Failure::Deadline)?,
            )
        } else {
            (
                backward,
                forward,
                forward.checked_add(span).ok_or(Failure::Deadline)?,
            )
        };
    Ok(Some(if late {
        [first, middle, first, middle, next, last]
    } else {
        [first, middle, next, last, last, last]
    }))
}

/// Set the renewed leases' exclusive end independently of the terminal
/// send control. The inclusive last instant is one tick earlier.
/// # Errors
/// Refuse overflow instead of extending a lease.
fn renewal_end(trial: Trial, at: Instant, cutoff: Instant) -> Result<Instant, Failure> {
    let extra: u64 = match trial {
        Trial::CommonInput(Relation::Less) | Trial::ContributorInput(Relation::Less) => 0,
        Trial::CommonInput(Relation::Equal) | Trial::ContributorInput(Relation::Equal) => 1,
        Trial::CommonInput(Relation::Greater) | Trial::ContributorInput(Relation::Greater) => 2,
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
    if let Trial::Chart(order) = trial {
        let last: u64 = closed
            .emission()
            .ok_or(Failure::Control)?
            .domain()
            .end()
            .nanoseconds();
        let span: u64 = last
            .checked_sub(closed.closing_coordinate().nanoseconds())
            .ok_or(Failure::Deadline)?;
        let inside: Duration = elapsed
            .checked_add(Duration::from_nanos(span))
            .ok_or(Failure::Deadline)?;
        assert_eq!(inside.cmp(&Duration::from_millis(12)), order);
        assert_eq!(
            inside.abs_diff(Duration::from_millis(12)).as_nanos(),
            u128::from(order != Relation::Equal)
        );
    }
    match trial {
        Trial::CommonInput(relation) | Trial::ContributorInput(relation) => {
            let proposed: Duration = Duration::from_millis(16);
            assert_eq!(through.cmp(&proposed), relation);
            assert_eq!(
                through.abs_diff(proposed).as_nanos(),
                u128::from(relation != Relation::Equal)
            );
        }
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
    issuers: &[Arc<HistoryMappingOwner>],
    renewed: &[Arc<HistoryMappingOwner>],
) {
    assert_eq!(
        clock.closing().err(),
        (trial == Trial::ConfirmationLost).then_some(ProtectedHistoryError::MappingWithdrawn)
    );
    for owner in issuers.iter().chain(renewed) {
        assert_eq!(Arc::strong_count(owner), 1);
        assert!(!owner.gate_is_held());
    }
}

/// Withdraw an original supplier only while that position is changing hands.
/// Other scenarios preserve ordinary issuer and expiry selection.
/// # Errors
/// Preserve the exact observation or construction error.
fn renewal_leases(
    trial: Trial,
    probe: &PassProbe<'_>,
    clock: &Arc<HistoryClock>,
    start: Instant,
    gap: Instant,
    withdrawn: &Arc<AtomicBool>,
) -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
    let cutoff: Instant = probe.cutoff;
    let request: PassTrial = probe.trial;
    if let Trial::WithdrawnBefore(position) = trial {
        let previous: Weak<HistoryMappingOwner> = Arc::downgrade(&probe.issuers[position]);
        let triggered: Arc<AtomicBool> = Arc::clone(withdrawn);
        super::pass_leases_with(
            probe.positions,
            clock,
            start..cutoff,
            request,
            23,
            move |index: usize, active: &HistoryMappingOwner| -> () {
                if position == index {
                    withdraw_predecessor(&previous, active, &triggered);
                }
            },
        )
    } else if let Trial::ContributorInput(_) = trial {
        let end: Instant = renewal_end(trial, gap, cutoff)?;
        let mut leases: Vec<Option<HistoryMappingLease>> =
            pass_leases(probe.positions, clock, start..cutoff, request)?;
        leases[0] = pass_leases(&probe.positions[..1], clock, start..end, request)?.remove(0);
        Ok(leases)
    } else {
        pass_leases(
            probe.positions,
            clock,
            start..renewal_end(trial, gap, cutoff)?,
            request,
        )
    }
}

/// Select the original one-renewal plan.
/// # Errors
/// Propagate setup, observation and delivery failures.
fn observe(
    trial: Trial,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    compare_passes(trial, owners, false)
}

/// Bound the exact reference chart on the original catalogue origin.
/// Input leases and profile limits remain unchanged in these three cases.
/// # Errors
/// Reject missing custody, invalid geometry or overflow before issuance.
fn poll_clock(
    trial: Trial,
    authority: &SourcePolicyAuthority,
    position: &SourceConfigurationSnapshot,
    sent: Instant,
) -> Result<Arc<HistoryClock>, Failure> {
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let Trial::Chart(order) = trial else {
        return Ok(clock);
    };
    let span: u64 = match order {
        Relation::Less => 11_999_999,
        Relation::Equal => 12_000_000,
        Relation::Greater => 12_000_001,
    };
    let end: Instant = sent
        .checked_add(Duration::from_nanos(span))
        .ok_or(Failure::Deadline)?;
    clock_until(authority, position, &clock, end)
}

/// Use the original measurement clock's frames and policy origin. Only the
/// inclusive end of the mathematical chart changes.
/// # Errors
/// Propagate an unavailable source, invalid coordinate or chart construction.
pub(super) fn clock_until(
    authority: &SourcePolicyAuthority,
    position: &SourceConfigurationSnapshot,
    clock: &HistoryClock,
    end: Instant,
) -> Result<Arc<HistoryClock>, Failure> {
    use time_core::{FixtureAffineChart, FixtureChartDomain};
    use time_domain::MonotonicNs;
    let limit: MonotonicNs = authority
        .history_slot(position)
        .map_err(Failure::SourcePolicy)?
        .comparison_time(end)
        .map_err(|_: time_core::FixtureConditionedError| -> Failure { Failure::Control })?;
    let zero: MonotonicNs = MonotonicNs::new(0);
    let bounds: FixtureChartDomain = FixtureChartDomain::new(zero, zero, limit)
        .map_err(|_: time_core::FixtureChartError| -> Failure { Failure::Control })?;
    let chart: FixtureAffineChart =
        FixtureAffineChart::new(clock.reference.frames(), bounds, 0.0, 0.0)
            .map_err(|_: time_core::FixtureChartError| -> Failure { Failure::Control })?;
    Ok(Arc::new(
        HistoryClock::controlled(clock.profile, clock.calendar(), clock.generation, chart)
            .map_err(|_| Failure::Control)?,
    ))
}

/// Fix the transport inputs and model limits before the first job.
/// # Errors
/// Refuse invalid fixture dates or an unsupported rate change.
fn set_trial_inputs(trial: Trial, probe: &mut PassProbe<'_>, gap: Instant) -> Result<(), Failure> {
    probe.final_send = matches!(
        trial,
        Trial::CommonInput(_) | Trial::ContributorInput(_) | Trial::Chart(_)
    )
    .then_some(gap);
    probe.pass_walls = shifted_walls(trial)?;
    if let Trial::Model(limit) = trial {
        let initial: SystemTime = super::series_vector(super::SeriesTrial::Aligned)?
            .1
            .ok_or(Failure::Control)?;
        probe.decision = PassDecision::PollGrowth {
            limit,
            terminal: initial
                .checked_add(Duration::from_secs(1))
                .ok_or(Failure::Deadline)?,
        };
    }
    if let Trial::Window(window) = trial {
        probe.decision = PassDecision::PollWindow(window);
    }
    probe.frequency = trial != Trial::NoLearning;
    probe.renewed_port = (trial == Trial::ChangedPort).then_some(OTHER_PORT);
    Ok(())
}

/// Establish two distinct operators with unchanged configurations. The
/// alternative port is admitted from the start, even on the control run.
/// # Errors
/// Preserve installation, clock, lease, worker and fresh association failures.
/// # Panics
/// Require the selected interruption, original receipts and actual next
/// sender under the same root. Never count submitted jobs as send calls.
fn compare_passes(
    trial: Trial,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    confirm: bool,
) -> Result<(), Failure> {
    let (authority, positions): (SourcePolicyAuthority, [SourceConfigurationSnapshot; 2]) =
        install(trial)?;
    let principal: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let gap: Instant = start
        .checked_add(Duration::from_millis(160))
        .ok_or(Failure::Deadline)?;
    let clock: Arc<HistoryClock> = poll_clock(trial, &authority, &positions[0], gap)?;
    let request: PassTrial = PassTrial::Ranked {
        // Change root distance without making A principal.
        // The Window cases use zero stratum weight and A advertises
        // one more second of dispersion than B.
        preferred: usize::from(!matches!(trial, Trial::Window(_))),
        end: None,
        calculation: if matches!(trial, Trial::Window(_)) {
            PassCalculation::ReversedSupport
        } else {
            PassCalculation::Supported(FixtureOperatorFaultBudget::NoFaults)
        },
    };
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    // The original first position can expire on its own replacement turn.
    // Only that predecessor has an earlier end. The new series must succeed.
    // A lease excludes its upper endpoint. At gap + 1 ns the final
    // eligible tick coincides with the guarded close.
    let extra: Option<u64> = match trial {
        Trial::Gap | Trial::OutgoingInput(Relation::Less) => Some(0),
        Trial::OutgoingInput(Relation::Equal) => Some(1),
        Trial::OutgoingInput(Relation::Greater) => Some(2),
        _ => None,
    };
    if let Some(ticks) = extra {
        let end: Instant = gap
            .checked_add(Duration::from_nanos(ticks))
            .ok_or(Failure::Deadline)?;
        leases[0] = pass_leases(&positions[..1], &clock, start..end, request)?.remove(0);
    }
    let issuers: Vec<Arc<HistoryMappingOwner>> = leases
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect();
    let withdrawn: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mut probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &issuers,
        request,
        PassDecision::Compare(2),
        cutoff,
    );
    let later: Vec<Option<HistoryMappingLease>> =
        renewal_leases(trial, &probe, &clock, start, gap, &withdrawn)?;
    let renewed: Vec<Arc<HistoryMappingOwner>> = later
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect();
    leases.extend(later);
    set_trial_inputs(trial, &mut probe, gap)?;
    let later_owners: Vec<Arc<HistoryMappingOwner>> = if confirm {
        probe.confirmation = Some(&renewed);
        let extra: Vec<Option<HistoryMappingLease>> =
            pass_leases(&positions, &clock, start..cutoff, request)?;
        let owners: Vec<Arc<HistoryMappingOwner>> = extra
            .iter()
            .flatten()
            .map(HistoryMappingLease::original_issuer)
            .collect();
        leases.extend(extra);
        owners
    } else {
        Vec::new()
    };
    let (pair, original, injected): (
        ManagedProtectedCataloguePairReport,
        SourcePolicySnapshot,
        Option<Instant>,
    ) = acquire(
        trial,
        super::PassWorker::new(owners),
        &probe,
        leases,
        (if confirm { &later_owners } else { &renewed }, &clock),
        gap,
        &principal,
    )?;
    assert_eq!(
        withdrawn.load(Ordering::SeqCst),
        matches!(trial, Trial::WithdrawnBefore(_))
    );
    check_retirement(trial, &clock, &issuers, &renewed);
    if confirm {
        check_retirement(trial, &clock, &renewed, &later_owners);
    }
    check_result(trial, &probe, &principal, &pair, original, injected)
}

/// Compare both historical rounds with the live schedule at exit.
/// # Errors
/// Propagate absence of the last admitted receipt or the next send.
/// # Panics
/// Reject a missing or unsolicited pass and any refund after a refusal.
fn check_result(
    trial: Trial,
    probe: &PassProbe<'_>,
    principal: &SourceHandle,
    pair: &ManagedProtectedCataloguePairReport,
    original: SourcePolicySnapshot,
    injected: Option<Instant>,
) -> Result<(), Failure> {
    let (sent, decision): (Instant, Instant) = check_renewal(trial, pair, probe)?;
    assert_eq!(
        pair.confirmation.is_some(),
        probe.confirmation.is_some() && trial != Trial::Withdrawal
    );
    if let Some(last_pass) = &pair.confirmation {
        return check_confirmation(trial, probe, principal, last_pass, original, sent);
    }
    if matches!(trial, Trial::Supported | Trial::WithdrawnBefore(_)) {
        check_peer(probe, pair, sent, decision)?;
    }
    check_delivery(trial, probe, principal, original, sent, decision, injected)
}

/// Observe the second renewal through the real sender. Both measured
/// positions renew after the round-three model, including the first
/// position across the handoff. A failed predecessor still blocks credit.
/// # Errors
/// Require the actual reports, schedules and reference observations.
/// # Panics
/// Any terminal loan, new seed, missed charge or stale vote must fail.
fn check_confirmation(
    trial: Trial,
    probe: &PassProbe<'_>,
    principal: &SourceHandle,
    report: &ManagedProtectedCatalogueReport,
    original: SourcePolicySnapshot,
    previous: Instant,
) -> Result<(), Failure> {
    assert_eq!(report.series().len(), 2);
    assert!(report.interruption().is_none() && report.power_unregistration_error().is_none());
    for (series, position) in report.series().iter().zip(probe.positions) {
        last(series)?;
        let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = probe
            .authority
            .history_slot(position)
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(slot.next_invocation(), NonZeroU64::new(4));
        assert!(slot.committed().is_some());
    }
    let series: &ManagedProtectedSeriesReport = &report.series()[1];
    let terminal: &ManagedProtectedReceipt = last(series)?;
    let sent: Instant = terminal.application_clock_captures()[0].monotonic_after();
    let opened: Instant = series
        .first()
        .ok_or(Failure::Control)?
        .application_clock_captures()[0]
        .monotonic_after();
    let supported: bool = matches!(
        trial,
        Trial::Supported | Trial::LastWithdrawal | Trial::LatePositiveGap | Trial::LateNegativeGap
    );
    let spacing: Duration = if supported {
        Duration::from_millis(16)
    } else {
        BASE
    };
    assert!(opened >= previous.checked_add(spacing).ok_or(Failure::Deadline)?);
    let decision: Instant = if trial == Trial::LastWithdrawal {
        assert_eq!(
            report.operator_decision(),
            Some(Err(ProtectedHistoryError::MappingWithdrawn))
        );
        terminal.application_clock_captures()[2].monotonic_after()
    } else {
        let closed: ProtectedOperatorObservation = report
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        assert_eq!(closed.correction(), None);
        assert!(closed.correction_at_handoff().is_none());
        let frequency: &time_core::FixtureConditionedFrequency =
            closed.frequency().ok_or(Failure::Control)?;
        let round: NonZeroU64 = closed.emission().ok_or(Failure::Control)?.emitted_round();
        assert_eq!(round.get(), 5);
        assert_eq!(
            frequency.admission(),
            FixtureFrequencyAdmission::Accepted {
                emitted_round: round
            }
        );
        let compared: time_core::FixtureForecastDifference = frequency
            .forecast_difference()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        assert_eq!(compared.prior_round().get(), 3);
        for n in 0..2 {
            assert_eq!(compared.witness(n), Some(FixtureForecastWitness::Renewed));
        }
        assert_eq!(compared.witness(2), None);
        let (low, high): (i128, i128) = compared.bounds_q33();
        assert!(low <= high);
        match trial {
            Trial::LatePositiveGap => assert!(low > 0),
            Trial::LateNegativeGap => assert!(high < 0),
            _ => assert!(low <= 0 && 0 <= high, "fresh overlap for {trial:?}"),
        }
        closed.checked_at()
    };
    let policy: Trial = if trial == Trial::AlreadyDue {
        Trial::Supported
    } else {
        trial
    };
    check_delivery(policy, probe, principal, original, sent, decision, None)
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

/// Check each preparation before changing a lease. Inject a withdrawal
/// only at its declared position and leave all later reads to actual custody.
/// # Panics
/// Require the selected fit and a unique owner after a slot turns over.
fn stage_poll_input(
    probe: &PassProbe<'_>,
    renewed: &[Arc<HistoryMappingOwner>],
    trial: Trial,
    staged: &Cell<usize>,
    fitted: bool,
) {
    let index: usize = staged.get();
    assert_eq!(fitted, index.is_multiple_of(2));
    staged.set(index + 1);
    if let Trial::RetiredAfter(position) = trial
        && index == position + 1
    {
        assert_eq!(Arc::strong_count(&probe.issuers[position]), 1);
        assert_eq!(probe.issuers[position].replace(None), Ok(()));
    }
    let withdrawal: Option<&HistoryMappingOwner> = match (index, trial) {
        (2, Trial::Withdrawal) => Some(&probe.confirmation.unwrap_or(renewed)[0]),
        (4, Trial::LastWithdrawal) => Some(&renewed[0]),
        _ => None,
    };
    if let Some(owner) = withdrawal {
        assert_eq!(owner.replace(None), Ok(()));
    }
}

/// Require all three status edges exactly once, in order, on the one
/// poll that lost confirmation. No other poll is entitled to any of them.
fn confirmation_edges(trial: Trial) -> impl Iterator<Item = CatalogueRead> {
    let expected: &[CatalogueRead] = if trial == Trial::ConfirmationLost {
        &[
            CatalogueRead::Accounting,
            CatalogueRead::Released,
            CatalogueRead::Handoff,
        ]
    } else {
        &[]
    };
    expected.iter().copied()
}

/// Read the actual policy once the first renewal closed and before
/// any further send to that source. A failed history prerequisite must
/// survive the next healthy comparison. A late poll can retain its model
/// without moving a deadline that is already due.
/// # Panics
/// Reject a different ledger, interval, endpoint or sender charge.
fn check_previous_floor(
    trial: Trial,
    principal: &SourceHandle,
    peer: SocketAddr,
    previous: Option<SourcePolicySnapshot>,
) {
    let permitted: bool = matches!(
        trial,
        Trial::Supported | Trial::LastWithdrawal | Trial::LatePositiveGap | Trial::LateNegativeGap
    );
    let current: Option<SourcePolicySnapshot> = principal.policy_snapshot(peer).ok();
    assert!(
        previous.zip(current).is_some_and(
            |(before, after): (SourcePolicySnapshot, SourcePolicySnapshot)| -> bool {
                let old: Option<Instant> = before.source().floor();
                let expected: Option<Instant> = if permitted {
                    old.and_then(|t: Instant| -> Option<Instant> { t.checked_add(BASE) })
                } else {
                    old
                };
                expected.is_some()
                    && after.source().floor() == expected
                    && before.endpoint().floor() == after.endpoint().floor()
                    && before.endpoint().revision() == after.endpoint().revision()
                    && before.endpoint().interval() == after.endpoint().interval()
                    && before.source().revision() + u64::from(permitted)
                        == after.source().revision()
            }
        ),
        "first poll for {trial:?}"
    );
}

/// Place the decision one tick after the actual most recent processing
/// time. The deliberate late observation lies one interval past its debit.
/// # Panics
/// Require the selected processing floor and a representable close.
fn decision_sample(
    probe: &PassProbe<'_>,
    late: bool,
    original: Option<SourcePolicySnapshot>,
) -> Instant {
    let through: Option<Instant> = if late {
        original
            .and_then(|event: SourcePolicySnapshot| -> Option<Instant> { event.source().floor() })
            .and_then(|debit: Instant| -> Option<Instant> { debit.checked_add(BASE) })
    } else {
        probe
            .authority
            .history_slot(&probe.positions[1])
            .ok()
            .and_then(|slot| slot.floor())
            .and_then(|time: Instant| -> Option<Instant> { time.checked_add(TICK) })
    };
    assert!(through.is_some());
    through.unwrap_or_else(Instant::now)
}

/// Reconcile attempts with staged comparisons and successful closes.
/// # Errors
/// Preserve a missing ordinary terminal in the initial pass.
/// # Panics
/// The interrupted pass may not restart or issue an additional loan.
fn check_attempts(
    trial: Trial,
    confirm: bool,
    pair: &ManagedProtectedCataloguePairReport,
    submitted: usize,
    staged: usize,
    measured: usize,
) -> Result<(), Failure> {
    for series in pair.first().series() {
        last(series)?;
    }
    let expected: usize = if confirm && trial != Trial::Withdrawal {
        5
    } else {
        3
    };
    if confirm {
        let lost: bool = matches!(trial, Trial::Withdrawal | Trial::LastWithdrawal);
        assert_eq!(
            measured,
            expected - usize::from(lost),
            "measured {trial:?}, pass {submitted}, original {:?}, follow {:?}",
            pair.second()
                .and_then(ManagedProtectedCatalogueReport::operator_decision),
            pair.confirmation
                .as_ref()
                .and_then(ManagedProtectedCatalogueReport::operator_decision)
        );
    }
    assert_eq!(
        (submitted, staged),
        (expected + 1, expected),
        "incomplete comparison for {trial:?}, first {:?}, renewal {:?}",
        pair.first().operator_decision().and_then(Result::err),
        pair.second()
            .and_then(ManagedProtectedCatalogueReport::operator_decision)
            .and_then(Result::err),
    );
    Ok(())
}

/// Intervene after the fresh series without changing its captured receipts.
/// # Panics
/// Require the selected policy effect on the real ledger at the selected time.
fn intervening_action(
    trial: Trial,
    original: Option<SourcePolicySnapshot>,
    binding: &SourceBinding,
    pending: &mut FixtureRequest,
    mut at: Instant,
) -> Option<Instant> {
    if trial == Trial::InterveningSend {
        let next: Option<Instant> =
            original.and_then(|event: SourcePolicySnapshot| event.source().floor());
        assert!(next.is_some_and(|due: Instant| due > at));
        at = next
            .and_then(|due: Instant| due.checked_add(TICK))
            .unwrap_or(at);
        assert!(fixture_send(binding, &Arc::new(()), at).is_ok());
        return Some(at);
    }
    if trial == Trial::Rate {
        assert_eq!(
            fixture_control(binding, pending, u32::from_be_bytes(*b"RATE"), at),
            Ok(())
        );
        return Some(at);
    }
    None
}

/// Sample projection before the controlled pause, outside the closing guards.
/// Only the first replacement consumes the selected closing instant,
/// set by the lease trial or calculated here from the original midpoint.
/// # Panics
/// Require the original A midpoint and a positive bounded pause.
fn replacement_sample(
    probe: &PassProbe<'_>,
    position: usize,
    closing: bool,
    deadline: &mut Option<Instant>,
) -> Option<Instant> {
    match (position, closing) {
        (0, false) => {
            let PassDecision::PollWindow(window): PassDecision = probe.decision else {
                return None;
            };
            let age: Duration = window.replacement_age()?;
            *deadline = first_midpoint(probe)
                .ok()
                .and_then(|base: Instant| -> Option<Instant> { base.checked_add(age) });
            assert!(deadline.is_some_and(|at: Instant| -> bool { at < probe.cutoff }));
            None
        }
        (1, false) => {
            let close: Instant = (*deadline)?;
            let projected: Instant = Instant::now();
            assert!(projected < close);
            assert_eq!(
                super::super::persistent_source::await_processing_floor(close),
                Ok(())
            );
            Some(projected)
        }
        (1, true) => deadline.take(),
        _ => None,
    }
}

/// Drive the selected passes and capture the last charged pair before final
/// comparison. Any extra reservation or control uses the original binding.
/// # Errors
/// Return setup, submission, observer and missing-debit failures.
/// # Panics
/// Require one read at each of the three return edges only on confirmation
/// loss, after the third job, without a second injection or reservation.
fn acquire(
    trial: Trial,
    worker: super::PassWorker<super::ManagedWorker>,
    probe: &PassProbe<'_>,
    leases: Vec<Option<HistoryMappingLease>>,
    (renewed, clock): (&[Arc<HistoryMappingOwner>], &Arc<HistoryClock>),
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
    use super::super::persistent_source::after_event;
    use crate::nts_ke_experiment::managed_preview::{ReferenceObserver, ReferenceTurn};
    let peer: SocketAddr = SocketAddr::from(([127, 0, 0, 2], 123));
    let binding: SourceBinding = principal.bind(peer).map_err(Failure::SourcePolicy)?;
    let mut pending: FixtureRequest = prior_request(trial, &binding)?;
    let staged: Cell<usize> = Cell::new(0);
    let mut sequence = confirmation_edges(trial);
    let mut outgoing: Option<Instant> = matches!(trial, Trial::OutgoingInput(_)).then_some(gap);
    let preflight: Cell<Option<SourcePolicySnapshot>> = Cell::new(None);
    let mut injected: Option<Instant> = None;
    let first: &[Arc<HistoryMappingOwner>] = probe.confirmation.unwrap_or(renewed);
    let lose = super::phase::lose_confirmation(probe, first, clock);
    let measured: Cell<usize> = Cell::new(0);
    let watch =
        |report: &ProtectedOperatorObservation, loan: Option<ReferenceTurn<'_, '_>>| -> () {
            assert!(loan.is_none() && report.correction().is_none());
            let position: usize = measured.get();
            assert_eq!(staged.get(), position + 1);
            assert_eq!(report.emission().is_some(), position.is_multiple_of(2));
            measured.set(position + 1);
        };
    let inspect: Option<&ReferenceObserver<'_>> = if probe.confirmation.is_some() {
        Some(&watch)
    } else if trial == Trial::ConfirmationLost {
        Some(&lose)
    } else {
        None
    };
    let mut successor: Option<Arc<HistoryClock>> = None;
    let (pair, submitted): (ManagedProtectedCataloguePairReport, usize) = probe.run_on(
        worker,
        Some(ReturnTrial::Refresh(RefreshTrial::Equal)),
        leases,
        inspect,
        &mut |edge: CatalogueRead| -> Instant {
            if let Some(at) = super::correction_sample(probe, renewed, edge) {
                assert_eq!(staged.get(), 3);
                assert_eq!(sequence.next(), Some(edge));
                return at;
            }
            let closing: bool = edge == CatalogueRead::Closing;
            let position: usize = staged.get() - usize::from(closing);
            check_refresh_gates(
                probe,
                if position > 2 { renewed } else { first },
                position,
                closing,
            );
            let sample: Option<Instant> =
                replacement_sample(probe, position, closing, &mut outgoing);
            if closing {
                let at: Instant = sample
                    .or(probe.projected.get())
                    .unwrap_or_else(Instant::now);
                probe.checked.set(Some(at));
                return at;
            }
            if trial == Trial::Gap && position == 1 {
                assert_eq!(
                    super::super::persistent_source::await_processing_floor(gap),
                    Ok(())
                );
            }
            let mut at: Instant = sample.unwrap_or_else(Instant::now);
            if position == 3 {
                check_previous_floor(trial, principal, peer, preflight.take());
            }
            if position == 2 || position == 4 {
                let original: Option<SourcePolicySnapshot> = principal.policy_snapshot(peer).ok();
                assert!(original.is_some() && preflight.replace(original).is_none());
                at = decision_sample(probe, trial == Trial::AlreadyDue && position == 2, original);
                injected = intervening_action(trial, original, &binding, &mut pending, at);
                at = injected.unwrap_or(at);
            }
            probe.projected.set(Some(at));
            at
        },
        &mut |estimate: Option<&FixtureConditionedCombination>,
              support: Option<&FixtureOperatorSupport>|
         -> () {
            assert!(support.is_none());
            stage_poll_input(probe, renewed, trial, &staged, estimate.is_some());
            if trial == Trial::Calendar && staged.get() == 3 {
                successor = after_event(probe.authority, clock, Instant::now(), 24).ok();
                assert!(successor.is_some());
            }
        },
    )?;
    assert_eq!(successor.is_some(), trial == Trial::Calendar);
    assert_eq!(sequence.next(), None);
    check_attempts(
        trial,
        probe.confirmation.is_some(),
        &pair,
        submitted,
        staged.get(),
        measured.get(),
    )?;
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
    use crate::ProtectedCorrectionObservation::Acknowledged;
    use time_core::FixtureRateSettlementKind;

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
    if let Trial::OutgoingInput(order) = trial {
        let through: u64 = before.earliest_input_cutoff().nanoseconds();
        let replaced: u64 = middle.closing_coordinate().nanoseconds();
        assert!(middle.projection_coordinate().nanoseconds() < through);
        assert_eq!(through.cmp(&replaced), order);
        assert_eq!(
            through.abs_diff(replaced),
            u64::from(order != Relation::Equal)
        );
        check_contributor_inputs(probe, initial, middle.checked_at(), &before)?;
    } else {
        assert_eq!(
            before.earliest_input_cutoff() < middle.closing_coordinate(),
            trial == Trial::Gap
        );
    }
    earned(&before, None, probe.frequency)?;
    let old: SocketAddr = last(&initial.series()[0])?.peer_endpoint();
    let new: SocketAddr = last(&replacement.series()[0])?.peer_endpoint();
    assert_eq!(old.ip(), new.ip());
    assert_eq!(old.port(), 123);
    assert_eq!(new.port(), probe.renewed_port.unwrap_or(123));
    let terminal: &ManagedProtectedReceipt = last(&replacement.series()[1])?;
    let sent: Instant = terminal.application_clock_captures()[0].monotonic_after();
    let mut decision: Instant = terminal.application_clock_captures()[2].monotonic_after();
    if matches!(trial, Trial::Withdrawal | Trial::Calendar) {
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
        if trial == Trial::ConfirmationLost {
            let Some(Acknowledged { receipt, .. }) = closed.correction() else {
                return Err(Failure::Control);
            };
            assert!(matches!(closed.correction_at_handoff(), Some(Acknowledged {
                receipt: fresh, movement_age: None, ..
            }) if fresh == receipt));
            assert_eq!(receipt.kind(), FixtureRateSettlementKind::Unknown);
            assert_eq!(receipt.movement_seconds(), Ok(None));
        } else {
            assert_eq!(closed.correction(), None);
        }
        decision = closed.checked_at();
        assert!(middle.earliest_input_cutoff() >= closed.closing_coordinate());
        if let Some(chosen) = probe.final_send {
            assert_eq!(sent.checked_duration_since(chosen), Some(Duration::ZERO));
        }
        check_cutoff(trial, sent, &closed)?;
        if let Trial::ContributorInput(_) = trial {
            check_contributor_inputs(probe, replacement, sent, &closed)?;
        }
        if let Trial::Model(limit) = trial {
            check_growth(limit, &before, &closed, sent)?;
        } else if let Trial::Window(window) = trial {
            check_window(window, probe, (initial, replacement), middle, sent, &closed)?;
        }
    }
    Ok((sent, decision))
}

/// Check all six original leases. Only A sets the limit. B still covers
/// the proposed delay at the selected handoff or principal send.
/// # Errors
/// Refuse missing evidence or an unavailable proposed send coordinate.
/// # Panics
/// Detect a common lease, reversed roles or a substituted decision cutoff.
fn check_contributor_inputs(
    probe: &PassProbe<'_>,
    pass: &ManagedProtectedCatalogueReport,
    anchor: Instant,
    closed: &ProtectedOperatorObservation,
) -> Result<(), Failure> {
    let proposed: Instant = anchor
        .checked_add(Duration::from_millis(16))
        .ok_or(Failure::Deadline)?;
    let at: time_domain::MonotonicNs = probe
        .authority
        .history_slot(&probe.positions[1])
        .map_err(Failure::SourcePolicy)?
        .comparison_time(proposed)
        .map_err(|_: time_core::FixtureConditionedError| -> Failure { Failure::Control })?;
    let [contributor, principal] = pass.series() else {
        return Err(Failure::Control);
    };
    let earliest: time_domain::MonotonicNs = closed.earliest_input_cutoff();
    for input in contributor.evidence().ok_or(Failure::Control)?.inputs() {
        assert_eq!(input.valid_through(), earliest);
    }
    for input in principal.evidence().ok_or(Failure::Control)?.inputs() {
        assert!(input.valid_through() > at && input.valid_through() > earliest);
    }
    Ok(())
}

/// Check the bits from the actual stored header terms.
/// # Panics
/// Refuse a different dispersion increment or common skew.
fn check_root(row: &super::PassEpoch, expected: u64) {
    let [delay, dispersion, skew]: [f64; 3] = row.root_terms.map(f64::from_bits);
    assert_eq!((delay + dispersion).to_bits(), expected);
    assert_eq!(skew.to_bits(), (1.0_f64 / 1_048_576.0).to_bits());
}

/// Reconstruct age from both original brackets without rounding the
/// midpoint. Each Duration fits in 94 bits of nanoseconds.
/// # Errors
/// Preserve a missing receipt or reversal.
fn age_ticks(series: &ManagedProtectedSeriesReport, at: Instant) -> Result<u128, Failure> {
    let [start, _, end]: [SoftwareClock; 3] = last(series)?.application_clock_captures();
    let first: Duration = at
        .checked_duration_since(start.monotonic())
        .ok_or(Failure::Deadline)?;
    let second: Duration = at
        .checked_duration_since(end.monotonic())
        .ok_or(Failure::Deadline)?;
    Ok(first.as_nanos() + second.as_nanos())
}

/// Compute outward distance growth from elapsed half-nanoseconds.
/// One ulp is 2^-25 s, skew is 2^-20. Initial and final additions
/// together cost two extra steps. Rounding in conversion and
/// multiplication cannot cross the selected edge.
/// # Panics
/// Require a margin of at least 1 ms from the rounding transition.
fn upper_steps(elapsed: u128) -> u128 {
    assert!(elapsed.abs_diff(531_250_000) >= 2_000_000);
    2 + (elapsed + 31_250_000) / 62_500_000
}

/// Reconstruct only the departing A's age at the intermediate close.
/// B is still current then and reaches replacement inside its horizon.
/// # Errors
/// Propagate any missing or reversed capture.
/// # Panics
/// Require the projected A to be current before the pause, then
/// isolate one outgoing horizon or one outward distance step.
fn check_departure(
    window: Window,
    initial: &ManagedProtectedCatalogueReport,
    middle: &ProtectedOperatorObservation,
    closed: &ProtectedOperatorObservation,
) -> Result<(), Failure> {
    let old: &ManagedProtectedSeriesReport = &initial.series()[0];
    let projected: u128 = age_ticks(old, middle.projected_at())?;
    let retired: u128 = age_ticks(old, middle.checked_at())?;
    assert!(projected < 500_000_000 && projected < retired);
    assert!(age_ticks(&initial.series()[1], closed.checked_at())? < 500_000_000);
    if let Window::ReplacedHorizon(order) = window {
        assert_eq!(retired.div_ceil(2).cmp(&250_000_000), order);
        assert_eq!(
            retired.div_ceil(2).abs_diff(250_000_000),
            u128::from(order != Relation::Equal)
        );
    } else {
        assert_eq!(retired.div_ceil(2), 268_000_000);
        assert!(upper_steps(projected) <= 10);
        assert_eq!(upper_steps(retired), 11);
    }
    Ok(())
}

/// Old B's horizon has already passed at the final handoff. Check
/// the renewed population independently at the proposed send, with
/// the same declarations and quorum and no new polling authority.
/// # Errors
/// Refuse a missing original or invalid comparison settings.
/// # Panics
/// Distinguish A's precise projection refusal from any other failure.
fn check_current_horizon(
    order: Relation,
    probe: &PassProbe<'_>,
    initial: &ManagedProtectedCatalogueReport,
    renewed: &ManagedProtectedCatalogueReport,
    closed: Instant,
    proposed: Instant,
) -> Result<(), Failure> {
    use time_core::{ConditionedProjectionError, FixtureConditionedError};
    assert!(age_ticks(&initial.series()[1], closed)? > 500_000_000);
    let request: crate::nts_ke_experiment::managed_preview::CatalogueComparison = probe
        .decision
        .request(probe.trial)?
        .ok_or(Failure::Control)?;
    let result: Result<crate::ProtectedHistoryComparison, ProtectedHistoryError> =
        renewed.compare_operators_at(probe.authority, proposed, request.horizon, request.quorum);
    if order == Relation::Greater {
        assert_eq!(
            result,
            Err(ProtectedHistoryError::Core(
                FixtureConditionedError::Projection(ConditionedProjectionError::BeyondHorizon)
            ))
        );
    } else {
        assert!(
            result
                .is_ok_and(|v: crate::ProtectedHistoryComparison| -> bool { v.has_common_tick() })
        );
    }
    Ok(())
}

/// B remains principal with a smaller root distance. Observe the
/// actual proposal and both generations' independent time bounds.
/// # Errors
/// Preserve a lost input, reversed sample or unrepresentable time.
/// # Panics
/// Detect a different contributor, projection age or distance crossing.
fn check_window(
    window: Window,
    probe: &PassProbe<'_>,
    (initial, renewed): (
        &ManagedProtectedCatalogueReport,
        &ManagedProtectedCatalogueReport,
    ),
    middle: &ProtectedOperatorObservation,
    sent: Instant,
    closed: &ProtectedOperatorObservation,
) -> Result<(), Failure> {
    let ticks = |at: Instant| -> Result<u128, Failure> { age_ticks(&renewed.series()[0], at) };
    let cap: bool = window == Window::CappedDistance;
    let ordinary: Instant = sent.checked_add(BASE).ok_or(Failure::Deadline)?;
    let interval: Duration = Duration::from_millis(if cap { 12 } else { 16 });
    let proposed: Instant = sent.checked_add(interval).ok_or(Failure::Deadline)?;
    let coordinate: time_domain::MonotonicNs = probe
        .authority
        .history_slot(&probe.positions[0])
        .map_err(Failure::SourcePolicy)?
        .comparison_time(proposed)
        .map_err(|_: time_core::FixtureConditionedError| -> Failure { Failure::Control })?;
    assert_eq!(
        closed
            .frequency()
            .ok_or(Failure::Control)?
            .check_forecast_at(coordinate),
        Ok(())
    );
    let age: u128 = ticks(proposed)?;
    assert!(closed.checked_at() < ordinary);
    if window.replacement_age().is_some() {
        assert!(age < 500_000_000);
        return check_departure(window, initial, middle, closed);
    }
    let rows: Vec<super::PassEpoch> = super::pass_epochs(probe.authority, probe.positions)?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].rows[2].half, !age.is_multiple_of(2));
    for (row, expected) in rows
        .iter()
        .zip([0x41a1_1111_3b13_1111, 0x41a1_1111_3913_1111])
    {
        check_root(row, expected);
    }
    if let Window::Horizon(order) = window {
        assert!(ticks(ordinary)? < 500_000_000);
        // The last representable ns is inclusive even for a half-tick
        // midpoint. Its successor is outside for either parity.
        assert_eq!(age.div_ceil(2).cmp(&250_000_000), order);
        assert_eq!(
            age.div_ceil(2).abs_diff(250_000_000),
            u128::from(order != Relation::Equal)
        );
        return check_current_horizon(
            order,
            probe,
            initial,
            renewed,
            closed.checked_at(),
            proposed,
        );
    }
    assert_eq!(age.div_ceil(2), if cap { 264_000_000 } else { 268_000_000 });
    assert_eq!(upper_steps(ticks(closed.checked_at())?), 10);
    assert_eq!(upper_steps(ticks(ordinary)?), 10);
    assert_eq!(upper_steps(age), if cap { 10 } else { 11 });
    Ok(())
}

/// Reconstruct the conditional growth at the proposed floor using
/// the independently observed rate, projection and actual send instant.
/// # Errors
/// Preserve any absent model or unsupported time.
/// # Panics
/// Require a supported close and distinct growth limits.
fn check_growth(
    limit: Growth,
    before: &ProtectedOperatorObservation,
    closed: &ProtectedOperatorObservation,
    sent: Instant,
) -> Result<(), Failure> {
    use time_core::{
        FixtureConditionedForecast, FixtureConditionedFrequency, FixtureReferenceUpdate,
    };
    let old: &FixtureConditionedCombination = before
        .reference_update()
        .and_then(FixtureReferenceUpdate::estimate)
        .ok_or(Failure::Control)?;
    let fresh: &FixtureConditionedCombination = closed
        .reference_update()
        .and_then(FixtureReferenceUpdate::estimate)
        .ok_or(Failure::Control)?;
    let active: FixtureConditionedForecast = closed
        .frequency()
        .and_then(FixtureConditionedFrequency::closing_forecast)
        .ok_or(Failure::Control)?;
    let due: Instant = sent.checked_add(BASE * 2).ok_or(Failure::Deadline)?;
    let after: Duration = due
        .checked_duration_since(closed.projected_at())
        .ok_or(Failure::Deadline)?;
    let close: Duration = closed
        .checked_at()
        .checked_duration_since(closed.projected_at())
        .ok_or(Failure::Deadline)?;
    super::forecast::check_frequency_points(&active, old, fresh, true, close.as_secs_f64());
    let age: Duration = Duration::from_nanos(active.evidence_age().nanoseconds())
        .checked_add(after.checked_sub(close).ok_or(Failure::Deadline)?)
        .ok_or(Failure::Deadline)?;
    assert!(age < Duration::from_nanos(super::MODEL_AGE_NS));
    let change: f64 =
        (fresh.phase_rate_seconds_per_second() - old.phase_rate_seconds_per_second()).abs();
    let growth: f64 = after.as_secs_f64()
        * (fresh.tracking_skew_seconds_per_second()
            + (1.0 + 3.0_f64.sqrt()) * change / 4.0
            + 0.125);
    assert!(
        growth > Growth::Tight.seconds() && growth < Growth::Wide.seconds(),
        "growth {growth:?} elapsed {after:?}"
    );
    assert!(active.added_growth_upper_seconds() < limit.seconds());
    assert_eq!(active.evaluated_at(), closed.closing_coordinate());
    assert!(old.tracking_skew_seconds_per_second() + 0.125 < 0.3);
    Ok(())
}

/// Expected spacing to the next send after the last debit. Keep
/// the selected trial separate from both policy state and measured delivery.
const fn expected_spacing(trial: Trial) -> Duration {
    match trial {
        Trial::PartialCap
        | Trial::Chart(Relation::Equal | Relation::Greater)
        | Trial::Window(Window::CappedDistance) => Duration::from_millis(12),
        Trial::Supported
        | Trial::AfterMovement(Prior::Overlap)
        | Trial::ConfirmationLost
        | Trial::FailedSend
        | Trial::Rate
        | Trial::RoomForBoth
        | Trial::CommonInput(Relation::Greater)
        | Trial::ContributorInput(Relation::Greater)
        | Trial::OutgoingInput(Relation::Equal | Relation::Greater)
        | Trial::Window(
            Window::WiderDistance
            | Window::ReplacedWithin
            | Window::ReplacedHorizon(Relation::Less | Relation::Equal),
        )
        | Trial::Model(Growth::Wide)
        | Trial::RetiredAfter(_) => Duration::from_millis(16),
        Trial::AtCap
        | Trial::AlreadyDue
        | Trial::CommonInput(Relation::Less | Relation::Equal)
        | Trial::ContributorInput(Relation::Less | Relation::Equal)
        | Trial::Model(Growth::Tight)
        | Trial::Chart(Relation::Less)
        | Trial::Window(
            Window::ExcessDistance
            | Window::Horizon(_)
            | Window::ReplacedHorizon(Relation::Greater)
            | Window::ReplacedDistance,
        )
        | Trial::PositiveGap
        | Trial::NegativeGap
        | Trial::LatePositiveGap
        | Trial::LateNegativeGap
        | Trial::AfterMovement(
            Prior::BelowSupport
            | Prior::AboveSupport
            | Prior::Expired
            | Prior::LowerQuorum
            | Prior::WiderCeiling,
        )
        | Trial::WithdrawnBefore(_)
        | Trial::LastReservation
        | Trial::NoLearning
        | Trial::Withdrawal
        | Trial::Calendar
        | Trial::LastWithdrawal
        | Trial::Gap
        | Trial::OutgoingInput(Relation::Less)
        | Trial::ChangedPort
        | Trial::InterveningSend => BASE,
    }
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
    let spacing: Duration = expected_spacing(trial);
    let from: Instant = injected.unwrap_or(sent);
    let due: Instant = from.checked_add(spacing).ok_or(Failure::Deadline)?;
    let interval: Duration = if trial == Trial::Rate { spacing } else { BASE };
    let raised: bool = spacing > BASE || injected.is_some();
    assert!(decision > sent);
    // Keep the pre-attempt snapshot, but exercise the sender at its
    // independently calculated bound before checking the recorded delay.
    let check_floor = || -> () {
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
    };
    let source: &SourceConfigurationSnapshot = &probe.positions[1];
    if trial == Trial::AlreadyDue {
        check_floor();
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
    check_floor();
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

/// Original prediction compared to the first fresh support. Both fresh
/// rounds agree with each other even if the earlier policy changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Prior {
    Overlap,
    BelowSupport,
    AboveSupport,
    Expired,
    /// The same two votes suffice, but the saved quorum changed.
    LowerQuorum,
    /// Both source distances fit on either side of the change.
    WiderCeiling,
}

/// Check the first historical comparison independently of poll eligibility.
/// # Errors
/// Refuse missing observations or a reversed age coordinate.
/// # Panics
/// The old comparison occurs only on the first fresh close and keeps
/// the actual consumed ordinal, original age and independent sign.
fn check_prior(
    prior: Prior,
    pair: &ManagedProtectedCataloguePairReport,
    received: time_domain::MonotonicNs,
) -> Result<(), Failure> {
    use time_core::{
        FixtureConditionedCombinationError::{Frequency, IncompatibleSupport},
        FixtureFrequencyError::Expired,
    };
    let first: ProtectedOperatorObservation = pair
        .first()
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    let last: ProtectedOperatorObservation = pair
        .second()
        .and_then(ManagedProtectedCatalogueReport::operator_decision)
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    assert!(
        pair.intermediate_decision(1)
            .ok_or(Failure::Control)?
            .settled_difference()
            .is_none()
    );
    assert!(last.settled_difference().is_none());
    let result: Result<
        time_core::FixtureSettledDifference,
        time_core::FixtureConditionedCombinationError,
    > = first.settled_difference().ok_or(Failure::Control)?;
    let expected: u8 = if prior == Prior::LowerQuorum { 1 } else { 2 };
    for observation in [&first, &last] {
        let threshold: time_core::QuorumThreshold = observation.comparison().threshold();
        assert_eq!(threshold.configured(), expected);
        assert_eq!(threshold.working(), 2);
        assert_eq!(threshold.required(), 2);
    }
    if matches!(prior, Prior::LowerQuorum | Prior::WiderCeiling) {
        assert_eq!(result, Err(IncompatibleSupport));
        return Ok(());
    }
    if prior == Prior::Expired {
        assert_eq!(result, Err(Frequency(Expired)));
        return Ok(());
    }
    let comparison: time_core::FixtureSettledDifference = result.map_err(|_| Failure::Control)?;
    assert_eq!(comparison.ordinal().get(), 41);
    assert_eq!(comparison.prior_round().get(), 3);
    assert_eq!(comparison.projected_at(), first.projection_coordinate());
    assert_eq!(
        comparison.evidence_age(),
        first
            .projection_coordinate()
            .duration_since(received)
            .map_err(|_| Failure::Control)?
    );
    let (low, high): (i128, i128) = comparison.bounds_q33();
    assert!(low <= high);
    assert_eq!(low > 0, prior == Prior::BelowSupport);
    assert_eq!(high < 0, prior == Prior::AboveSupport);
    Ok(())
}

/// Reuse the paid policy across settlement and two successor passes.
/// The former comparison can withhold a delay but cannot erase new support.
/// # Errors
/// Preserve clock, lease, issuance, comparison and sender failures.
/// # Panics
/// Require both actual send edges, first-comparison consumption and
/// unchanged independent-peer scheduling on the original source records.
fn poll_after_movement(
    prior: Prior,
    changed: Option<usize>,
    previous: (&'static WorkerSlot, &'static ProcessAdmission),
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    let trial: Trial = Trial::AfterMovement(prior);
    let (authority, positions): (SourcePolicyAuthority, [SourceConfigurationSnapshot; 2]) =
        install(trial)?;
    let principal: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    let (clock, interval, received): (
        Arc<HistoryClock>,
        std::ops::Range<Instant>,
        time_domain::MonotonicNs,
    ) = super::phase::poll_successor(&authority, &positions, previous, prior == Prior::Expired)?;
    assert!(clock.prior_prediction().is_some());
    let request: PassTrial = PassTrial::Ranked {
        preferred: 1,
        end: None,
        calculation: PassCalculation::Supported(FixtureOperatorFaultBudget::NoFaults),
    };
    let issue = || -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
        if let Some(index) = changed {
            return route_leases(&positions, &clock, interval.clone(), request, 47, index);
        }
        super::pass_leases_with(
            &positions,
            &clock,
            interval.clone(),
            request,
            47,
            |_: usize, _: &HistoryMappingOwner| -> () {},
        )
    };
    let mut leases: Vec<Option<HistoryMappingLease>> = issue()?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = leases
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect();
    let later: Vec<Option<HistoryMappingLease>> = issue()?;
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
        match prior {
            Prior::LowerQuorum => PassDecision::Compare(1),
            Prior::WiderCeiling => PassDecision::WiderAfterMovement,
            Prior::Overlap | Prior::Expired | Prior::BelowSupport | Prior::AboveSupport => {
                PassDecision::Compare(2)
            }
        },
        interval.end,
    );
    probe.frequency = true;
    probe.expected_clock = super::forecast::ExpectedClock::Replacement;
    let middle: SystemTime = super::series_vector(super::SeriesTrial::Aligned)?
        .1
        .ok_or(Failure::Control)?;
    // Shift all four authenticated series together by more than both
    // uncertainty radii combined. Preserve the gap between the new rounds.
    let shift: Duration = Duration::from_secs(1 << 29);
    let wall: SystemTime = match prior {
        Prior::BelowSupport => middle.checked_sub(shift).ok_or(Failure::Deadline)?,
        Prior::AboveSupport => middle.checked_add(shift).ok_or(Failure::Deadline)?,
        Prior::Overlap | Prior::Expired | Prior::LowerQuorum | Prior::WiderCeiling => middle,
    };
    probe.pass_walls = Some([wall; 6]);
    let (pair, original, injected): (
        ManagedProtectedCataloguePairReport,
        SourcePolicySnapshot,
        Option<Instant>,
    ) = acquire(
        trial,
        super::PassWorker::new(owners),
        &probe,
        leases,
        (&renewed, &clock),
        interval.start,
        &principal,
    )?;
    check_retirement(trial, &clock, &issuers, &renewed);
    let (sent, decision): (Instant, Instant) = check_renewal(trial, &pair, &probe)?;
    assert!(clock.prior_prediction().is_none());
    check_routes(&pair, changed)?;
    check_peer(&probe, &pair, sent, decision)?;
    check_delivery(
        trial, &probe, &principal, original, sent, decision, injected,
    )?;
    check_prior(prior, &pair, received)
}

/// A normally supported renewal loses its extra interval at calendar retirement.
/// # Errors
/// Preserve the real peer, worker, issuer and sender failures.
#[test]
fn history_worker_cancels_poll_at_calendar_retirement() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    observe(Trial::Calendar, (&SLOT, &CLAIM))
}

/// Check denial and exact next eligibility on either side of a stable renewal.
/// # Errors
/// Propagate controlled setup, acquisition and sender failures.
#[test]
fn history_worker_defers_one_supported_poll() -> Result<(), Failure> {
    static ADDITIONAL: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static EXTRA_CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    const CASES: [Trial; 8] = [
        Trial::Supported,
        Trial::PartialCap,
        Trial::FailedSend,
        Trial::Window(Window::WiderDistance),
        Trial::Window(Window::CappedDistance),
        Trial::Window(Window::ExcessDistance),
        Trial::Window(Window::ReplacedWithin),
        Trial::Window(Window::ReplacedDistance),
    ];
    static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
    static CLAIMS: [ProcessAdmission; CASES.len()] =
        [const { ProcessAdmission::new() }; CASES.len()];
    static BEFORE: WorkerSlot = WorkerSlot::new();
    static AFTER: WorkerSlot = WorkerSlot::new();
    static SEED: ProcessAdmission = ProcessAdmission::new();
    static FRESH: ProcessAdmission = ProcessAdmission::new();
    poll_after_movement(Prior::Overlap, None, (&BEFORE, &SEED), (&AFTER, &FRESH))?;
    for (trial, owners) in CASES.into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
        observe(trial, owners)?;
    }
    for (trial, owners) in [Trial::Supported, Trial::AlreadyDue]
        .into_iter()
        .zip(ADDITIONAL.iter().zip(&EXTRA_CLAIMS))
    {
        compare_passes(trial, owners, true)?;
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
    static ADDITIONAL: [WorkerSlot; 7] = [const { WorkerSlot::new() }; 7];
    static EXTRA_CLAIMS: [ProcessAdmission; 7] = [const { ProcessAdmission::new() }; 7];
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
    for (trial, owners) in [
        Trial::WithdrawnBefore(0),
        Trial::WithdrawnBefore(1),
        Trial::Gap,
        Trial::ChangedPort,
        Trial::Withdrawal,
        Trial::LastWithdrawal,
        Trial::Window(Window::ReplacedHorizon(Relation::Greater)),
    ]
    .into_iter()
    .zip(ADDITIONAL.iter().zip(&EXTRA_CLAIMS))
    {
        compare_passes(trial, owners, true)?;
    }
    Ok(())
}

/// Read the committed charts in both fresh passes. Only the selected
/// endpoint crossed the generation boundary before the first pass.
/// # Errors
/// Refuse missing reports or measurements.
/// # Panics
/// Require two originals in order with the independently expected paths.
fn check_routes(
    pair: &ManagedProtectedCataloguePairReport,
    changed: Option<usize>,
) -> Result<(), Failure> {
    for pass in [pair.first(), pair.second().ok_or(Failure::Control)?] {
        assert_eq!(pass.series().len(), 2);
        for (index, series) in pass.series().iter().enumerate() {
            let path: u64 = series
                .evidence()
                .ok_or(Failure::Control)?
                .context()
                .path_generation()
                .get();
            assert_eq!(path, if changed == Some(index) { 18 } else { 17 });
        }
    }
    Ok(())
}

/// Advance only the declared route at one fixed endpoint. Issue a fresh
/// mapping rather than editing a published row or its retained supplier.
/// # Errors
/// Preserve invalid source, claim, generation or lease refusals.
fn route_leases(
    positions: &[SourceConfigurationSnapshot; 2],
    clock: &Arc<HistoryClock>,
    window: std::ops::Range<Instant>,
    request: PassTrial,
    revision: u64,
    changed: usize,
) -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
    use super::{HistoryDeclaration, HistoryMapping, SeriesTrial};
    let mut leases: Vec<Option<HistoryMappingLease>> = Vec::with_capacity(positions.len());
    for (index, position) in positions.iter().enumerate() {
        let mapping: HistoryMapping = super::series_evidence(
            SeriesTrial::Aligned,
            position,
            clock,
            window.clone(),
            super::pass_claim_start(index, request.acquisition()),
        )?;
        let issued: HistoryMapping = if index == changed {
            let next: NonZeroU64 = NonZeroU64::new(18).ok_or(Failure::Control)?;
            mapping
                .redeclare(|input: &mut HistoryDeclaration| -> () {
                    input.path_generation = next;
                })
                .map_err(|_| Failure::Control)?
        } else {
            mapping
        };
        leases.push(Some(super::series_lease(
            issued,
            revision,
            |_: &HistoryMappingOwner| -> () {},
        )?));
    }
    Ok(leases)
}

/// Check the partial pass before any recovery reservation. The replaced
/// slot owns its new fit. An unstarted tail keeps exactly the old fit.
/// # Errors
/// Preserve missing history and sender or accounting refusals.
/// # Panics
/// Require the exact renewal failure, ordered debits, no confirmation and
/// ordinary next-send eligibility even if the remote did not change.
fn check_route_stop(
    probe: &PassProbe<'_>,
    pair: &ManagedProtectedCataloguePairReport,
    before: &[SourcePolicySnapshot; 2],
    changed: usize,
) -> Result<(), Failure> {
    let renewal: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    let original: ProtectedOperatorObservation = pair
        .first()
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    earned(&original, None, true)?;
    assert_eq!(
        renewal.operator_decision(),
        Some(Err(ProtectedHistoryError::Combination(
            time_core::FixtureConditionedCombinationError::Renewal { index: changed }
        )))
    );
    super::assert_quorum(
        renewal,
        Some((2, crate::ProtectedAgreementKind::AvailabilityUnknown)),
    );
    assert_eq!(pair.first().series().len(), 2);
    assert!(pair.confirmation.is_none() && renewal.interruption().is_none());
    assert!(renewal.power_unregistration_error().is_none());
    assert_eq!(renewal.population(), 2);
    assert_eq!(renewal.series().len(), changed + 1);
    assert_eq!(pair.intermediate_decision(1).is_some(), changed == 1);
    for (index, (member, debit)) in pair.first().series().iter().zip(before).enumerate() {
        let current: &ManagedProtectedSeriesReport = renewal.series().get(index).unwrap_or(member);
        let terminal: &ManagedProtectedReceipt = last(current)?;
        let peer: SocketAddr = last(member)?.peer_endpoint();
        assert_eq!(terminal.peer_endpoint(), peer);
        let which = |report: &ManagedProtectedSeriesReport| -> Option<u64> {
            Some(report.evidence()?.context().path_generation().get())
        };
        assert_eq!(which(member), Some(17));
        assert_eq!(which(current), Some(if changed == index { 18 } else { 17 }));
        let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = probe
            .authority
            .history_slot(&probe.positions[index])
            .map_err(Failure::SourcePolicy)?;
        assert!(current.supplied_history(&slot));
        drop(slot);
        let source: SourceHandle = probe
            .authority
            .source(index)
            .map_err(Failure::SourcePolicy)?;
        let after: SourcePolicySnapshot = source
            .policy_snapshot(peer)
            .map_err(Failure::SourcePolicy)?;
        super::delay::check_debit(
            terminal,
            debit,
            &after,
            if index <= changed { 6 } else { 3 },
        )?;
        if index == changed {
            let start: Instant = terminal.application_clock_captures()[2].monotonic_after();
            let due: Instant = terminal.application_clock_captures()[0]
                .monotonic_after()
                .checked_add(BASE)
                .ok_or(Failure::Deadline)?;
            let early: Instant = due.checked_sub(TICK).ok_or(Failure::Deadline)?;
            assert!(start <= early);
            attempt(
                probe.authority,
                &probe.positions[index],
                &source,
                start,
                early,
                Attempt::Early,
            )?;
            attempt(
                probe.authority,
                &probe.positions[index],
                &source,
                start,
                due,
                Attempt::Delivered,
            )?;
            let next: Instant = due.checked_add(BASE).ok_or(Failure::Deadline)?;
            attempt(
                probe.authority,
                &probe.positions[index],
                &source,
                due,
                next,
                Attempt::Delivered,
            )?;
            // Return to the real worker clock before the recovery reservation.
            super::super::persistent_source::await_processing_floor(
                next.checked_add(BASE).ok_or(Failure::Deadline)?,
            )?;
        }
    }
    Ok(())
}

/// Request a third pass in advance. A route change during renewal
/// must stop the sequence before it can spend that reservation.
/// # Errors
/// Preserve setup, ownership and acquisition refusal.
/// # Panics
/// Check staging under the original guards and the exact number of
/// submitted jobs and closes before the affected comparison.
fn interrupted_renewal(
    probe: &PassProbe<'_>,
    worker: &super::PassWorker<super::ManagedWorker>,
    leases: Vec<Option<HistoryMappingLease>>,
    changed: usize,
) -> Result<ManagedProtectedCataloguePairReport, Failure> {
    let later: &[Arc<HistoryMappingOwner>] = probe.confirmation.ok_or(Failure::Control)?;
    let staged: Cell<usize> = Cell::new(0);
    let mut closed: usize = 0;
    let (pair, submitted): (ManagedProtectedCataloguePairReport, usize) = probe.run_on(
        worker.lend(),
        Some(ReturnTrial::Refresh(RefreshTrial::Equal)),
        leases,
        None,
        &mut |edge: CatalogueRead| -> Instant {
            let closing: bool = edge == CatalogueRead::Closing;
            assert!(closing || edge == CatalogueRead::Projection);
            assert_eq!(staged.get(), closed + usize::from(closing));
            check_refresh_gates(probe, later, closed, closing);
            let now: Instant = Instant::now();
            if closing {
                closed += 1;
                probe.checked.set(Some(now));
            }
            now
        },
        &mut |estimate: Option<&FixtureConditionedCombination>,
              support: Option<&FixtureOperatorSupport>|
         -> () {
            assert!(support.is_none());
            // Stage zero is the seed. Each replacement before the
            // changed route may close, the change itself must not stage.
            assert!(
                staged.get() <= changed,
                "staged a renewal across a changed route at position {changed}"
            );
            stage_poll_input(probe, later, Trial::Supported, &staged, estimate.is_some());
        },
    )?;
    assert_eq!(
        (submitted, staged.get(), closed),
        (3 + changed, 1 + changed, 1 + changed)
    );
    Ok(pair)
}

/// Lend one worker for the interrupted refresh. Only a new, fully
/// measured pair on the current route may earn a deferred poll.
/// # Errors
/// Keep original source, worker, mapping and clock failures.
/// # Panics
/// Detect publication across routes or lost provider custody at re-entry.
fn change_route(
    changed: usize,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    let trial: Trial = Trial::Supported;
    let (authority, positions): (SourcePolicyAuthority, [SourceConfigurationSnapshot; 2]) =
        install(trial)?;
    let snapshot = |index: usize, address: u8| -> Result<SourcePolicySnapshot, Failure> {
        authority
            .source(index)
            .and_then(|source: SourceHandle| {
                source.policy_snapshot(SocketAddr::from(([127, 0, 0, address], 123)))
            })
            .map_err(Failure::SourcePolicy)
    };
    let before: [SourcePolicySnapshot; 2] = [snapshot(0, 1)?, snapshot(1, 2)?];
    let start: Instant = Instant::now();
    let end: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let clock: Arc<HistoryClock> = poll_clock(trial, &authority, &positions[0], end)?;
    let request: PassTrial = PassTrial::Ranked {
        preferred: 1,
        end: None,
        calculation: PassCalculation::Supported(FixtureOperatorFaultBudget::NoFaults),
    };
    let issue = || -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
        route_leases(&positions, &clock, start..end, request, 23, changed)
    };
    let originals = |leases: &[Option<HistoryMappingLease>]| -> Vec<Arc<HistoryMappingOwner>> {
        leases
            .iter()
            .flatten()
            .map(HistoryMappingLease::original_issuer)
            .collect()
    };
    let worker: super::PassWorker<super::ManagedWorker> = super::PassWorker::new(owners);
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..end, request)?;
    let seed: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let replacement: Vec<Option<HistoryMappingLease>> = issue()?;
    let later: Vec<Arc<HistoryMappingOwner>> = originals(&replacement);
    leases.extend(replacement);
    let unused: Vec<Option<HistoryMappingLease>> = issue()?;
    let final_pass: Vec<Arc<HistoryMappingOwner>> = originals(&unused);
    leases.extend(unused);
    let mut probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &seed,
        request,
        PassDecision::Compare(2),
        end,
    );
    probe.frequency = true;
    probe.confirmation = Some(&later);
    let pair: ManagedProtectedCataloguePairReport =
        interrupted_renewal(&probe, &worker, leases, changed)?;
    check_retirement(trial, &clock, &seed, &later);
    check_retirement(trial, &clock, &final_pass, &[]);
    check_route_stop(&probe, &pair, &before, changed)?;
    let mut fresh: Vec<Option<HistoryMappingLease>> = issue()?;
    let initial: Vec<Arc<HistoryMappingOwner>> = originals(&fresh);
    let next: Vec<Option<HistoryMappingLease>> = issue()?;
    let final_issuers: Vec<Arc<HistoryMappingOwner>> = originals(&next);
    fresh.extend(next);
    let mut recovery: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &initial,
        request,
        PassDecision::Compare(2),
        end,
    );
    recovery.frequency = true;
    let principal: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    let (resumed, reservation, injected): (
        ManagedProtectedCataloguePairReport,
        SourcePolicySnapshot,
        Option<Instant>,
    ) = acquire(
        trial,
        worker,
        &recovery,
        fresh,
        (&final_issuers, &clock),
        end,
        &principal,
    )?;
    check_retirement(trial, &clock, &initial, &final_issuers);
    check_routes(&resumed, Some(changed))?;
    check_result(
        trial,
        &recovery,
        &principal,
        &resumed,
        reservation,
        injected,
    )
}

/// A lost handoff or changed endpoint vetoes deferral even after fresh learning.
/// # Errors
/// Propagate controlled setup, acquisition and sender failures.
#[test]
fn history_worker_keeps_ordinary_poll_after_interruption() -> Result<(), Failure> {
    static ROUTES: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    static SLOTS: [WorkerSlot; 10] = [const { WorkerSlot::new() }; 10];
    static CLAIMS: [ProcessAdmission; 10] = [const { ProcessAdmission::new() }; 10];
    for (index, owners) in ROUTES.iter().zip(&ADMISSIONS).enumerate() {
        change_route(index, owners)?;
    }
    for (trial, owners) in [
        Trial::Gap,
        Trial::OutgoingInput(Relation::Less),
        Trial::OutgoingInput(Relation::Equal),
        Trial::OutgoingInput(Relation::Greater),
        Trial::ChangedPort,
        Trial::Withdrawal,
        Trial::NoLearning,
        Trial::Window(Window::ReplacedHorizon(Relation::Less)),
        Trial::Window(Window::ReplacedHorizon(Relation::Equal)),
        Trial::Window(Window::ReplacedHorizon(Relation::Greater)),
    ]
    .into_iter()
    .zip(SLOTS.iter().zip(&CLAIMS))
    {
        observe(trial, owners)?;
    }
    Ok(())
}

/// A voluntary delay must stay strictly inside input and forecast
/// limits. The original chart and each projection horizon are inclusive.
/// # Errors
/// Preserve missed timing, publication and real sender failures.
#[test]
fn history_worker_checks_poll_against_input_cutoff() -> Result<(), Failure> {
    const CASES: [Trial; 14] = [
        Trial::CommonInput(Relation::Less),
        Trial::CommonInput(Relation::Equal),
        Trial::CommonInput(Relation::Greater),
        Trial::ContributorInput(Relation::Less),
        Trial::ContributorInput(Relation::Equal),
        Trial::ContributorInput(Relation::Greater),
        Trial::Model(Growth::Wide),
        Trial::Model(Growth::Tight),
        Trial::Chart(Relation::Less),
        Trial::Chart(Relation::Equal),
        Trial::Chart(Relation::Greater),
        Trial::Window(Window::Horizon(Relation::Less)),
        Trial::Window(Window::Horizon(Relation::Equal)),
        Trial::Window(Window::Horizon(Relation::Greater)),
    ];
    static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
    static CLAIMS: [ProcessAdmission; CASES.len()] =
        [const { ProcessAdmission::new() }; CASES.len()];
    for (trial, owners) in CASES.into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
        observe(trial, owners)?;
    }
    Ok(())
}

/// Even a fresh unanimous learning round keeps ordinary spacing when
/// support is disjoint from either prediction or the original estimate
/// expired or changed policy prevents comparison.
/// # Errors
/// Preserve failure to produce an actual estimate or send.
#[test]
fn history_worker_keeps_poll_on_disjoint_support() -> Result<(), Failure> {
    static ADDITIONAL: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static EXTRA_CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    // A route already in effect at the first fresh pass can establish
    // its own model. It cannot erase disagreement with the settled one.
    const PRIORS: [(Prior, Option<usize>); 9] = [
        (Prior::LowerQuorum, None),
        (Prior::WiderCeiling, None),
        (Prior::BelowSupport, None),
        (Prior::AboveSupport, None),
        (Prior::Expired, None),
        (Prior::Overlap, Some(0)),
        (Prior::Overlap, Some(1)),
        (Prior::BelowSupport, Some(0)),
        (Prior::AboveSupport, Some(1)),
    ];
    static PREVIOUS: [WorkerSlot; PRIORS.len()] = [const { WorkerSlot::new() }; PRIORS.len()];
    static SETTLE: [ProcessAdmission; PRIORS.len()] =
        [const { ProcessAdmission::new() }; PRIORS.len()];
    static REPLACEMENTS: [WorkerSlot; PRIORS.len()] = [const { WorkerSlot::new() }; PRIORS.len()];
    static NEW: [ProcessAdmission; PRIORS.len()] =
        [const { ProcessAdmission::new() }; PRIORS.len()];
    for (((prior, changed), previous), owners) in PRIORS
        .into_iter()
        .zip(PREVIOUS.iter().zip(&SETTLE))
        .zip(REPLACEMENTS.iter().zip(&NEW))
    {
        poll_after_movement(prior, changed, previous, owners)?;
    }
    for (trial, owners) in [Trial::PositiveGap, Trial::NegativeGap]
        .into_iter()
        .zip(SLOTS.iter().zip(&CLAIMS))
    {
        observe(trial, owners)?;
    }
    for (trial, owners) in [
        Trial::PositiveGap,
        Trial::NegativeGap,
        Trial::LatePositiveGap,
        Trial::LateNegativeGap,
    ]
    .into_iter()
    .zip(ADDITIONAL.iter().zip(&EXTRA_CLAIMS))
    {
        compare_passes(trial, owners, true)?;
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
