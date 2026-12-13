// SPDX-License-Identifier: GPL-2.0-only
//! Independent lifecycle guards, with modeled and bounded actual loopback cases.

use super::*;
use std::{net::SocketAddr, panic::AssertUnwindSafe, time::Duration};

/// Preserve actual fixture and preparation errors without semantic conversion.
type Check<T> = Result<T, Box<dyn Error>>;

/// Assert a reviewed pure product success without formatting its error payload.
/// # Errors
/// Keep the original typed result for the existing propagation path.
/// # Panics
/// Reject only the independently known-valid product result named by the static fact.
fn product_ok<T, E>(result: Result<T, E>, fact: &'static str) -> Result<T, E> {
    assert!(result.is_ok(), "{fact}");
    result
}

/// Independent reuse expectations; synthetic causes do not claim native observations.
const COHERENCE_REUSE_CASES: [(SeriesCoherence, bool); 14] = [
    (SeriesCoherence::ObservedCompatible, true),
    (SeriesCoherence::ObservedInconsistent, false),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::NoProfile),
        true,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::NoFacts),
        true,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::Unavailable,
        )),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::InvalidProfile,
        )),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::CaptureOrder,
        )),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::MappingDiscontinuity,
        )),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(MeasurementRefusal::DateScope)),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::SourceScaleConflict,
        )),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::EraNoCandidate,
        )),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::EraAmbiguous,
        )),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::Arithmetic,
        )),
        false,
    ),
    (
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(MeasurementRefusal::Protocol)),
        false,
    ),
];

/// Supply a checked laboratory configuration; no socket is opened here.
/// # Errors
/// Preserve the original configuration constructor refusal.
fn config() -> Result<SeriesConfig, PilotError> {
    product_ok(
        SeriesConfig::new(
            SocketAddr::from(([127, 0, 0, 1], 41001)),
            Duration::from_millis(100),
            Duration::from_secs(1),
        ),
        "known valid private session configuration was refused",
    )
}

/// Prepare a known Idle owner, retaining genuine entropy/driver errors as errors.
/// # Errors
/// Preserve original driver preparation failure, including entropy failure.
/// # Panics
/// Reject a structural/session refusal of this independently known Idle owner.
fn idle_plan(owner: &mut AcquisitionSession) -> Check<(PreparedAcquisition<'_>, ControlHandle)> {
    let result = owner.prepare();
    assert!(
        !matches!(
            &result,
            Err(AcquisitionError::Busy
                | AcquisitionError::Retired
                | AcquisitionError::Invariant
                | AcquisitionError::Driver(PilotError::InternalState))
        ),
        "known idle session refused actual preparation"
    );
    Ok(result?)
}

/// Drop an unused actual preparation before permitting a new preparation.
/// # Errors
/// Preserve checked configuration and actual preparation failures.
/// # Panics
/// Require release of the original watch receiver and reuse of the same chart.
#[test]
fn unused_plan_drop_releases_capacity_without_replacing_the_chart() -> Check<()> {
    let mut owner = AcquisitionSession::new(config()?);
    let chart = Arc::clone(&owner.chart);
    let (plan, control) = idle_plan(&mut owner)?;
    assert_eq!(plan.session.state, SessionState::Prepared);
    assert_eq!(control.sender.receiver_count(), 1);
    assert!(Arc::ptr_eq(&plan.chart, &chart));
    drop(plan);
    assert_eq!(control.sender.receiver_count(), 0);
    assert_eq!(owner.state, SessionState::Idle);
    control.stop();
    control.invalidate()?;
    let (next, next_control) = idle_plan(&mut owner)?;
    assert!(Arc::ptr_eq(&next.chart, &chart));
    assert!(!next_control.sender.borrow().stop);
    assert_eq!(next_control.sender.borrow().epoch, 0);
    drop(next);
    assert_eq!(owner.state, SessionState::Idle);
    Ok(())
}

/// Deliberate forgetting is a fault control, not an ordinary resource strategy.
/// # Errors
/// Preserve actual configuration and entropy errors.
/// # Panics
/// Require Busy to remain until terminal retirement; retirement never restores Idle.
#[test]
#[expect(
    clippy::mem_forget,
    reason = "deliberately challenge forgotten prepared-guard capacity"
)]
fn forgotten_plan_keeps_busy_until_idempotent_terminal_retirement() -> Check<()> {
    let mut owner = AcquisitionSession::new(config()?);
    let (plan, _control) = idle_plan(&mut owner)?;
    std::mem::forget(plan);
    assert_eq!(owner.state, SessionState::Prepared);
    assert!(matches!(owner.prepare(), Err(AcquisitionError::Busy)));
    owner.retire();
    owner.retire();
    assert_eq!(owner.state, SessionState::Retired);
    assert!(matches!(owner.prepare(), Err(AcquisitionError::Retired)));
    let mut fresh = AcquisitionSession::new(config()?);
    let (neighbor, _control) = idle_plan(&mut fresh)?;
    drop(neighbor);
    assert_eq!(fresh.state, SessionState::Idle);
    Ok(())
}

/// An entered-runtime refusal occurs before preparation's entropy operation.
/// # Errors
/// Preserve actual runtime/configuration/healthy preparation errors.
/// # Panics
/// Require failed prepare to remain Idle and failed consuming execute to retire.
#[test]
fn entered_runtime_refusals_preserve_prepare_rollback_and_retire_consumed_execution() -> Check<()> {
    let runtime = tokio::runtime::Builder::new_current_thread().build()?;
    let mut owner = AcquisitionSession::new(config()?);
    {
        let _entered = runtime.enter();
        assert!(matches!(
            owner.prepare(),
            Err(AcquisitionError::Driver(PilotError::EnteredRuntime))
        ));
        assert!(matches!(
            owner.prepare_before(Instant::now()),
            Err(BoundedAcquisitionError::OwnerDeadlineElapsed)
        ));
        let cutoff: Instant = Instant::now()
            .checked_add(Duration::from_secs(1))
            .ok_or(PilotError::DeadlineOverflow)?;
        assert!(matches!(
            owner.prepare_before(cutoff),
            Err(BoundedAcquisitionError::Acquisition(
                AcquisitionError::Driver(PilotError::EnteredRuntime)
            ))
        ));
    }
    assert_eq!(owner.state, SessionState::Idle);
    let (plan, control) = idle_plan(&mut owner)?;
    let schedule = ControlSchedule::new(None, None)?;
    {
        let _entered = runtime.enter();
        assert!(matches!(
            plan.execute(&schedule),
            Err(AcquisitionError::Driver(PilotError::EnteredRuntime))
        ));
    }
    assert_eq!(control.sender.receiver_count(), 0);
    assert_eq!(owner.state, SessionState::Retired);
    assert!(matches!(owner.prepare(), Err(AcquisitionError::Retired)));
    Ok(())
}

/// Verify known expiry, guard precedence and a healthy fresh preparation.
/// # Errors
/// Preserve checked fixture and genuine preparation errors.
/// # Panics
/// Refuse expiry that changes state, masks Busy/Retired or affects later work.
#[test]
fn owner_cutoff_preparation_preserves_lifecycle() -> Check<()> {
    let mut owner: AcquisitionSession = AcquisitionSession::new(config()?);
    let expired: Instant = Instant::now();
    assert!(matches!(
        owner.prepare_before(expired),
        Err(BoundedAcquisitionError::OwnerDeadlineElapsed)
    ));
    assert_eq!(owner.state, SessionState::Idle);
    let cutoff: Instant = Instant::now()
        .checked_add(Duration::from_secs(1))
        .ok_or(PilotError::DeadlineOverflow)?;
    let (plan, control): (PreparedAcquisition<'_>, ControlHandle) = owner.prepare_before(cutoff)?;
    assert_eq!(plan.owner_cutoff, Some(cutoff));
    drop(plan);
    assert_eq!(control.sender.receiver_count(), 0);
    for (state, expected_busy) in [
        (SessionState::Prepared, true),
        (SessionState::Executing, true),
        (SessionState::Retired, false),
    ] {
        owner.state = state;
        let refused: Result<(PreparedAcquisition<'_>, ControlHandle), BoundedAcquisitionError> =
            owner.prepare_before(expired);
        assert!(if expected_busy {
            matches!(
                refused,
                Err(BoundedAcquisitionError::Acquisition(AcquisitionError::Busy))
            )
        } else {
            matches!(
                refused,
                Err(BoundedAcquisitionError::Acquisition(
                    AcquisitionError::Retired
                ))
            )
        });
    }
    Ok(())
}

/// A prepared plan can reach its owner cutoff before runtime activation.
/// # Errors
/// Preserve actual preparation and loopback socket failures.
/// # Panics
/// Require the genuine unstarted report and terminal precedence.
#[test]
fn owner_cutoff_expired_plan_keeps_original_no_start_disposition() -> Check<()> {
    use crate::SeriesNotStartedCause;
    let peer: std::net::UdpSocket =
        std::net::UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
    peer.set_nonblocking(true)?;
    let schedule: ControlSchedule =
        ControlSchedule::new(Some(Duration::ZERO), Some(Duration::ZERO))?;
    for (stop, stale, end, cause, state) in [
        (
            false,
            false,
            SeriesEnd::SeriesDeadline,
            SeriesNotStartedCause::SeriesDeadline,
            SessionState::Idle,
        ),
        (
            false,
            true,
            SeriesEnd::Stale,
            SeriesNotStartedCause::Stale,
            SessionState::Retired,
        ),
        (
            true,
            true,
            SeriesEnd::Stopped,
            SeriesNotStartedCause::Stopped,
            SessionState::Idle,
        ),
    ] {
        let config: SeriesConfig = SeriesConfig::new(
            peer.local_addr()?,
            Duration::from_secs(1),
            Duration::from_secs(2),
        )?;
        let mut owner: AcquisitionSession = AcquisitionSession::new(config);
        let cutoff: Instant = Instant::now()
            .checked_add(Duration::from_millis(100))
            .ok_or(PilotError::DeadlineOverflow)?;
        let (plan, control): (PreparedAcquisition<'_>, ControlHandle) =
            owner.prepare_before(cutoff)?;
        if stale {
            control.invalidate()?;
        }
        if stop {
            control.stop();
        }
        crate::processing_guard_tests::observe_final_reply_cutoff(cutoff)?;
        let report: AcquisitionReport = plan.execute(&schedule)?;
        assert_eq!(report.series().end(), end);
        assert!(
            report
                .series()
                .attempts()
                .iter()
                .all(|attempt: &SeriesAttempt| attempt.report().is_none()
                    && attempt.not_started_cause() == Some(cause))
        );
        assert_eq!(owner.state, state);
        assert_eq!(control.sender.receiver_count(), 0);
        let mut bytes: [u8; crate::RECEIVE_BYTES] = [0_u8; crate::RECEIVE_BYTES];
        assert!(matches!(
            peer.recv_from(&mut bytes),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock
        ));
    }
    check_final_clock(&peer, true)?;
    Ok(())
}

/// Exercise the independent owner cutoff at a real final datagram commit.
/// # Errors
/// Preserve actual loopback, preparation, peer and driver failures.
/// # Panics
/// Require a timely healthy neighbor, and a late reply charged once with no facts.
#[test]
fn owner_cutoff_caps_actual_final_reply_commit() -> Check<()> {
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    crate::processing_guard_tests::require_retirement_contract(&runtime)?;
    drop(runtime);
    for delay_commit in [false, true] {
        let peer: std::net::UdpSocket =
            std::net::UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
        peer.set_read_timeout(Some(Duration::from_secs(2)))?;
        peer.set_write_timeout(Some(Duration::from_secs(2)))?;
        let config: SeriesConfig = SeriesConfig::new(
            peer.local_addr()?,
            Duration::from_secs(2),
            Duration::from_secs(3),
        )?;
        let mut owner: AcquisitionSession = AcquisitionSession::new(config);
        let cutoff: Instant = Instant::now()
            .checked_add(Duration::from_millis(500))
            .ok_or(PilotError::DeadlineOverflow)?;
        let (mut plan, control): (PreparedAcquisition<'_>, ControlHandle) =
            owner.prepare_before(cutoff)?;
        crate::series::set_test_final_guard_observer(
            plan.prepared.as_mut().ok_or(PilotError::InternalState)?,
            move |event, handle| {
                use crate::series::TestFinalGuardEvent;
                if delay_commit && matches!(event, TestFinalGuardEvent::ReplyBefore) {
                    assert!(
                        crate::processing_guard_tests::observe_final_reply_cutoff(cutoff).is_ok()
                    );
                }
                if !delay_commit && matches!(event, TestFinalGuardEvent::ReplyAfter) {
                    handle.stop();
                }
            },
        );
        let schedule: ControlSchedule = ControlSchedule::new(None, None)?;
        let (report, peer): (AcquisitionReport, std::net::UdpSocket) =
            std::thread::scope(|scope| -> Check<_> {
                let server = std::thread::Builder::new()
                    .name("owner-cutoff-reply".into())
                    .spawn_scoped(scope, move || serve_public_session_checkpoint(peer))?;
                let execution: Result<AcquisitionReport, AcquisitionError> =
                    plan.execute(&schedule);
                let joined: std::net::UdpSocket = server
                    .join()
                    .map_err(|_| std::io::Error::other("owner-cutoff peer panicked"))??;
                Ok((execution?, joined))
            })?;
        assert_owner_cutoff_reply(&report, &peer, delay_commit)?;
        assert_eq!(control.sender.receiver_count(), 0);
        assert_eq!(owner.state, SessionState::Idle);
    }
    Ok(())
}

/// Check observed receipt accounting and the absence of a successor datagram.
/// # Errors
/// Preserve absence of the original request record or socket observation failure.
/// # Panics
/// Reject lost charges or facts, wrong terminal classification, or an extra send.
fn assert_owner_cutoff_reply(
    report: &AcquisitionReport,
    peer: &std::net::UdpSocket,
    delay_commit: bool,
) -> Check<()> {
    use crate::{SeriesNotStartedCause, Status};
    let (end, status, cause): (SeriesEnd, Status, SeriesNotStartedCause) = if delay_commit {
        (
            SeriesEnd::SeriesDeadline,
            Status::Timeout,
            SeriesNotStartedCause::SeriesDeadline,
        )
    } else {
        (
            SeriesEnd::Stopped,
            Status::Header,
            SeriesNotStartedCause::Stopped,
        )
    };
    let [first, later @ ..]: &[SeriesAttempt; 3] = report.series().attempts();
    let record: &SlotReport = first.report().ok_or(PilotError::InternalState)?;
    assert_eq!(record.status(), status);
    assert_eq!(report.series().end(), end);
    assert!(record.sent());
    assert_eq!(record.received(), 1);
    assert_eq!(record.rejected(), u16::from(delay_commit));
    assert_eq!(record.facts().is_some(), !delay_commit);
    assert!(
        later
            .iter()
            .all(|attempt: &SeriesAttempt| attempt.not_started_cause() == Some(cause))
    );
    peer.set_nonblocking(true)?;
    let mut bytes: [u8; crate::RECEIVE_BYTES] = [0_u8; crate::RECEIVE_BYTES];
    assert!(matches!(
        peer.recv_from(&mut bytes),
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock
    ));
    Ok(())
}

/// Modeled busy states challenge the real preparation entrypoint before delegation.
/// No live executing acquisition or extra mutable alias is manufactured here.
/// # Errors
/// Preserve actual runtime/configuration errors.
/// # Panics
/// Require Busy/Retired to precede the underlying entered-runtime refusal.
#[test]
fn private_busy_and_retired_states_reject_before_driver_preparation() -> Check<()> {
    let runtime = tokio::runtime::Builder::new_current_thread().build()?;
    for state in [
        SessionState::Prepared,
        SessionState::Executing,
        SessionState::Retired,
    ] {
        let mut owner = AcquisitionSession::new(config()?);
        owner.state = state;
        let _entered = runtime.enter();
        let result = owner.prepare();
        match state {
            SessionState::Prepared | SessionState::Executing => {
                assert!(matches!(result, Err(AcquisitionError::Busy)));
            }
            SessionState::Retired => assert!(matches!(result, Err(AcquisitionError::Retired))),
            SessionState::Idle => {
                return Err(std::io::Error::other("fixture selected an undeclared state").into());
            }
        }
    }
    Ok(())
}

/// Genuine preparation plus synthetic private contradictions must fail closed.
/// No report is fabricated, attached to a chart or returned by a substitute runner.
/// # Errors
/// Preserve actual configuration/preparation failures.
/// # Panics
/// Require missing plans, foreign equal-origin charts and wrong states to retire.
#[test]
fn private_plan_state_chart_and_missing_inner_contradictions_retire() -> Check<()> {
    for fault in 0..5 {
        let mut owner = AcquisitionSession::new(config()?);
        let (mut plan, control) = idle_plan(&mut owner)?;
        match fault {
            0 => drop(plan.prepared.take()),
            1 => {
                plan.chart = Arc::new(SessionChart {
                    origin: plan.chart.origin,
                });
            }
            2 => plan.session.state = SessionState::Idle,
            3 => plan.session.state = SessionState::Executing,
            4 => plan.session.state = SessionState::Retired,
            _ => {
                return Err(
                    std::io::Error::other("fixture selected an undeclared contradiction").into(),
                );
            }
        }
        let result = plan.begin_execution();
        assert!(matches!(&result, Err(AcquisitionError::Invariant)));
        drop(result);
        drop(plan);
        assert_eq!(control.sender.receiver_count(), 0);
        assert_eq!(owner.state, SessionState::Retired);
        assert!(matches!(owner.prepare(), Err(AcquisitionError::Retired)));
    }
    Ok(())
}

/// Challenge Drop directly, without letting `begin_execution` retire faults first.
/// Private chart/state changes are synthetic; every inner preparation is genuine.
/// # Errors
/// Preserve actual configuration/preparation failures.
/// # Panics
/// Require contradictory unused guards to release resources and retire permanently.
#[test]
fn private_drop_contradictions_retire_without_entering_execution() -> Check<()> {
    let mut healthy = AcquisitionSession::new(config()?);
    let (neighbor, neighbor_control) = idle_plan(&mut healthy)?;
    drop(neighbor);
    assert_eq!(neighbor_control.sender.receiver_count(), 0);
    assert_eq!(healthy.state, SessionState::Idle);
    let (next, _control) = idle_plan(&mut healthy)?;
    drop(next);
    for fault in 0..3 {
        let mut owner = AcquisitionSession::new(config()?);
        let (mut plan, control) = idle_plan(&mut owner)?;
        assert_eq!(plan.session.state, SessionState::Prepared);
        assert_eq!(control.sender.receiver_count(), 1);
        match fault {
            0 => {
                plan.chart = Arc::new(SessionChart {
                    origin: plan.chart.origin,
                });
            }
            1 => drop(plan.prepared.take()),
            2 => {
                plan.session.state = SessionState::Idle;
            }
            _ => {
                return Err(
                    std::io::Error::other("fixture selected an undeclared Drop fault").into(),
                );
            }
        }
        drop(plan);
        assert_eq!(control.sender.receiver_count(), 0);
        assert_eq!(owner.state, SessionState::Retired);
        assert!(matches!(owner.prepare(), Err(AcquisitionError::Retired)));
    }
    Ok(())
}

/// Equal numeric origins are a synthetic metadata challenge, not shared identity.
/// Both wrappers still come only from genuine, pre-stopped consuming executions.
/// # Errors
/// Preserve actual socket/configuration/preparation/driver and cleanup failures.
/// # Panics
/// Require equal-origin foreign allocations to remain distinct report memberships.
#[test]
fn equal_origin_foreign_owners_produce_distinct_genuine_report_memberships() -> Check<()> {
    let peer = std::net::UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
    let address = peer.local_addr()?;
    let mut first = AcquisitionSession::new(product_ok(
        SeriesConfig::new(address, Duration::from_millis(100), Duration::from_secs(1)),
        "known valid first equal-origin session configuration was refused",
    )?);
    let mut second = AcquisitionSession::new(product_ok(
        SeriesConfig::new(address, Duration::from_millis(100), Duration::from_secs(1)),
        "known valid second equal-origin session configuration was refused",
    )?);
    // Change only the second unique chart's origin, before either preparation.
    Arc::get_mut(&mut second.chart)
        .ok_or_else(|| std::io::Error::other("fixture chart unexpectedly has another owner"))?
        .origin = first.chart.origin;
    assert!(!Arc::ptr_eq(&first.chart, &second.chart));
    assert_eq!(first.chart.origin, second.chart.origin);
    let schedule = ControlSchedule::new(None, None)?;
    let reports = [&mut first, &mut second].map(|owner| -> Check<AcquisitionReport> {
        let (plan, control) = idle_plan(owner)?;
        control.stop();
        let result = plan.execute(&schedule);
        assert!(
            !matches!(
                &result,
                Err(AcquisitionError::Busy
                    | AcquisitionError::Retired
                    | AcquisitionError::Invariant
                    | AcquisitionError::Driver(PilotError::InternalState))
            ),
            "genuine prepared session refused pre-stopped execution"
        );
        let report = result?;
        let series = report.series();
        if series.stop_cleanup_failure().is_some()
            || series.invalidate_cleanup_failure().is_some()
            || series.primary_failure().is_some_and(|cause| {
                cause.native_cause().is_some() || cause.code() != "internal_state"
            })
            || series.attempts().iter().any(|attempt| {
                attempt.report().is_some_and(|record| {
                    record.status() == crate::Status::Io || record.io_cause().is_some()
                })
            })
        {
            return Err(
                std::io::Error::other("actual pre-stopped driver or cleanup failed").into(),
            );
        }
        assert!(
            series.primary_failure().is_none(),
            "genuine pre-stopped session returned an internal invariant failure"
        );
        assert_eq!(series.end(), SeriesEnd::Stopped);
        assert_eq!(control.sender.receiver_count(), 0);
        Ok(report)
    });
    let [first_result, second_result] = reports;
    let first_report = first_result?;
    let second_report = second_result?;
    assert!(matches!(
        first_report.reference_at(0),
        Err(AcquisitionReferenceRefusal::FactsUnavailable)
    ));
    assert!(matches!(
        second_report.reference_at(0),
        Err(AcquisitionReferenceRefusal::FactsUnavailable)
    ));
    assert_eq!(first_report.chart_origin(), second_report.chart_origin());
    assert!(!first_report.same_session(&second_report));
    assert!(!second_report.same_session(&first_report));
    assert!(first_report.same_session(&first_report));
    assert!(second_report.same_session(&second_report));
    assert_eq!(first.state, SessionState::Idle);
    assert_eq!(second.state, SessionState::Idle);
    Ok(())
}

/// Starting then abandoning the private guard models uncertain execution only.
/// It does not claim an observed native failure or native cleanup qualification.
/// # Errors
/// Preserve actual configuration/preparation errors.
/// # Panics
/// Require Executing Drop to retire instead of reopening the slot.
#[test]
fn synthetic_started_guard_drop_retires_without_reopening_capacity() -> Check<()> {
    let mut owner = AcquisitionSession::new(config()?);
    let (mut plan, control) = idle_plan(&mut owner)?;
    let begun = plan.begin_execution();
    assert!(
        begun.is_ok(),
        "genuine prepared guard refused entering execution"
    );
    let inner = begun?;
    assert_eq!(plan.session.state, SessionState::Executing);
    drop(inner);
    drop(plan);
    assert_eq!(control.sender.receiver_count(), 0);
    assert_eq!(owner.state, SessionState::Retired);
    Ok(())
}

/// Inject an unwind after the actual guard entered Executing, before native work.
/// # Errors
/// Preserve actual configuration/preparation errors.
/// # Panics
/// Catch only the deliberately injected panic and require fail-closed retirement.
#[test]
#[expect(
    clippy::panic,
    reason = "deliberate caught unwind verifies executing-guard retirement"
)]
fn synthetic_execution_unwind_retires_and_releases_prepared_resources() -> Check<()> {
    let mut owner = AcquisitionSession::new(config()?);
    let (mut plan, control) = idle_plan(&mut owner)?;
    let begun = plan.begin_execution();
    assert!(
        begun.is_ok(),
        "genuine prepared guard refused entering execution"
    );
    let inner = begun?;
    let observed = std::panic::catch_unwind(AssertUnwindSafe(move || {
        let _plan = plan;
        let _inner = inner;
        panic!("deliberate session lifecycle unwind");
    }));
    assert!(observed.is_err());
    assert_eq!(control.sender.receiver_count(), 0);
    assert_eq!(owner.state, SessionState::Retired);
    assert!(matches!(owner.prepare(), Err(AcquisitionError::Retired)));
    Ok(())
}

/// A public-session race at one actual final guard or its committed neighbor.
#[derive(Clone, Copy)]
enum PublicSessionCheckpointRace {
    /// Stop after writable readiness but before the final sender guard.
    WritableStop,
    /// Invalidate after writable readiness but before the final sender guard.
    WritableInvalidate,
    /// Stop after genuine reply staging but before the final commit guard.
    ReplyStop,
    /// Invalidate after genuine reply staging but before the final commit guard.
    ReplyInvalidate,
    /// Stop after actual Header commit without rewriting its historical record.
    ReplyCommittedStop,
}

impl PublicSessionCheckpointRace {
    /// Only reply-boundary controls allow the single real query to leave.
    fn needs_reply(self) -> bool {
        matches!(
            self,
            Self::ReplyStop | Self::ReplyInvalidate | Self::ReplyCommittedStop
        )
    }

    /// Invalidation retires this issuer; clean stop permits explicit reuse.
    fn invalidates(self) -> bool {
        matches!(self, Self::WritableInvalidate | Self::ReplyInvalidate)
    }

    /// Select a no-capture callback; the actual plan supplies its own handle.
    /// # Panics
    /// The returned invalidation callbacks reject failure of a fresh genuine epoch advance.
    fn observer(self) -> fn(crate::series::TestFinalGuardEvent, &ControlHandle) {
        match self {
            Self::WritableStop => |event, handle| {
                if matches!(event, crate::series::TestFinalGuardEvent::WritableBefore) {
                    handle.stop();
                }
            },
            Self::WritableInvalidate => |event, handle| {
                if matches!(event, crate::series::TestFinalGuardEvent::WritableBefore) {
                    assert!(
                        handle.invalidate().is_ok(),
                        "fresh writable epoch could not advance"
                    );
                }
            },
            Self::ReplyStop => |event, handle| {
                if matches!(event, crate::series::TestFinalGuardEvent::ReplyBefore) {
                    handle.stop();
                }
            },
            Self::ReplyInvalidate => |event, handle| {
                if matches!(event, crate::series::TestFinalGuardEvent::ReplyBefore) {
                    assert!(
                        handle.invalidate().is_ok(),
                        "fresh reply epoch could not advance"
                    );
                }
            },
            Self::ReplyCommittedStop => |event, handle| {
                if matches!(event, crate::series::TestFinalGuardEvent::ReplyAfter) {
                    handle.stop();
                }
            },
        }
    }
}

/// Reply to exactly one genuine full query, returning the owned socket for a
/// post-execution no-extra-query observation after this worker has joined.
/// # Errors
/// Preserve bounded native I/O failures and reject incomplete or malformed queries/replies.
fn serve_public_session_checkpoint(
    peer: std::net::UdpSocket,
) -> std::io::Result<std::net::UdpSocket> {
    let mut query = [0_u8; crate::RECEIVE_BYTES];
    let (length, client) = peer.recv_from(&mut query)?;
    if length != crate::PACKET_BYTES || query[0] != 0x23 || query[40..48] == [0_u8; 8] {
        return Err(std::io::Error::other(
            "checkpoint peer did not receive one genuine query",
        ));
    }
    let mut reply = [0_u8; crate::PACKET_BYTES];
    reply[0] = 0x24;
    reply[1] = 2;
    reply[24..32].copy_from_slice(&query[40..48]);
    reply[32..40].copy_from_slice(&1_u64.to_be_bytes());
    reply[40..48].copy_from_slice(&2_u64.to_be_bytes());
    if peer.send_to(&reply, client)? != crate::PACKET_BYTES {
        return Err(std::io::Error::other(
            "checkpoint peer did not send its complete reply",
        ));
    }
    Ok(peer)
}

/// Assess only the actual public execute result after all owned workers joined.
/// # Errors
/// Preserve actual missing-record, no-extra-query and same-issuer preparation failures.
/// # Panics
/// Fail if final control custody loses a report or its original attempt times,
/// invents facts/cleanup, sends after pre-send control, or changes the original
/// send disposition or reuse/retirement disposition.
fn assert_public_session_checkpoint(
    case: PublicSessionCheckpointRace,
    report: &AcquisitionReport,
    owner: &mut AcquisitionSession,
    control: &ControlHandle,
    peer: &std::net::UdpSocket,
) -> Check<()> {
    let series = report.series();
    let stale = case.invalidates();
    let expected_end = if stale {
        SeriesEnd::Stale
    } else {
        SeriesEnd::Stopped
    };
    assert_eq!(series.end(), expected_end);
    assert!(series.primary_failure().is_none());
    assert!(series.stop_cleanup_failure().is_none());
    assert!(series.invalidate_cleanup_failure().is_none());
    let [first, later @ ..] = series.attempts();
    let record = first
        .report()
        .ok_or_else(|| std::io::Error::other("actual checkpoint report missing"))?;
    let timing: crate::SeriesAttemptTiming = first
        .timing()
        .ok_or_else(|| std::io::Error::other("actual checkpoint attempt timing missing"))?;
    assert!(
        series.origin() <= timing.registered_at() && timing.registered_at() <= timing.terminal_at(),
        "actual checkpoint attempt changed its monotonic event order"
    );
    assert_eq!(
        timing.terminal_at(),
        record.terminal_at,
        "series timing and terminal report lost their shared request transition"
    );
    let committed = matches!(case, PublicSessionCheckpointRace::ReplyCommittedStop);
    let expected_status = if committed {
        crate::Status::Header
    } else if stale {
        crate::Status::Stale
    } else {
        crate::Status::Stopped
    };
    assert_eq!(record.status(), expected_status);
    let expected_disposition: crate::SendDisposition = match case {
        PublicSessionCheckpointRace::WritableStop
        | PublicSessionCheckpointRace::WritableInvalidate => crate::SendDisposition::NotInvoked,
        PublicSessionCheckpointRace::ReplyStop
        | PublicSessionCheckpointRace::ReplyInvalidate
        | PublicSessionCheckpointRace::ReplyCommittedStop => {
            crate::SendDisposition::ConfirmedComplete
        }
    };
    assert_eq!(record.send_disposition(), expected_disposition);
    assert_eq!(record.sent(), case.needs_reply());
    assert_eq!(record.received(), u16::from(case.needs_reply()));
    let expected_rejected = match case {
        PublicSessionCheckpointRace::ReplyStop | PublicSessionCheckpointRace::ReplyInvalidate => 1,
        PublicSessionCheckpointRace::WritableStop
        | PublicSessionCheckpointRace::WritableInvalidate
        | PublicSessionCheckpointRace::ReplyCommittedStop => 0,
    };
    assert_eq!(record.rejected(), expected_rejected);
    assert_eq!(record.facts().is_some(), committed);
    if let Some(facts) = record.facts() {
        assert!(
            timing.registered_at() <= facts.send_before().monotonic()
                && facts.processing() <= timing.terminal_at(),
            "committed reply facts escaped their original attempt times"
        );
    }
    assert!(record.io_cause().is_none());
    let remaining = if stale {
        crate::SeriesNotStartedCause::Stale
    } else {
        crate::SeriesNotStartedCause::Stopped
    };
    assert!(later.iter().all(|attempt| {
        attempt.report().is_none()
            && attempt.timing().is_none()
            && attempt.not_started_cause() == Some(remaining)
    }));
    assert_eq!(control.sender.receiver_count(), 0);
    peer.set_nonblocking(true)?;
    let mut bytes = [0_u8; crate::RECEIVE_BYTES];
    assert!(
        matches!(peer.recv_from(&mut bytes), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
    );
    if stale {
        assert_eq!(owner.state, SessionState::Retired);
        assert!(matches!(owner.prepare(), Err(AcquisitionError::Retired)));
    } else {
        assert_eq!(owner.state, SessionState::Idle);
        let chart = Arc::clone(&owner.chart);
        let (next, next_control) = owner.prepare()?;
        assert!(Arc::ptr_eq(&next.chart, &chart));
        drop(next);
        assert_eq!(next_control.sender.receiver_count(), 0);
        assert_eq!(owner.state, SessionState::Idle);
    }
    Ok(())
}

/// Run one bounded real session with a plan-bound final-guard observer.
/// # Errors
/// Preserve setup/worker failures and the original public execute error after
/// joining the worker; an execute unwind is resumed only after that join.
/// # Panics
/// Resume the original execute or worker panic after owned thread completion.
fn run_public_session_checkpoint(case: PublicSessionCheckpointRace) -> Check<()> {
    let preflight = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    crate::processing_guard_tests::require_retirement_contract(&preflight)?;
    drop(preflight);
    let peer = std::net::UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
    peer.set_read_timeout(Some(Duration::from_secs(2)))?;
    peer.set_write_timeout(Some(Duration::from_secs(2)))?;
    let config = SeriesConfig::new(
        peer.local_addr()?,
        Duration::from_secs(1),
        Duration::from_secs(2),
    )?;
    let mut owner = AcquisitionSession::new(config);
    let (mut plan, control) = owner.prepare()?;
    crate::series::set_test_final_guard_observer(
        plan.prepared
            .as_mut()
            .ok_or_else(|| std::io::Error::other("actual session preparation missing"))?,
        case.observer(),
    );
    let schedule = ControlSchedule::new(None, None)?;
    let mut local_peer = Some(peer);
    let server = if case.needs_reply() {
        let socket = local_peer
            .take()
            .ok_or_else(|| std::io::Error::other("checkpoint peer missing"))?;
        Some(
            std::thread::Builder::new()
                .name("session-checkpoint-reply".into())
                .spawn(move || serve_public_session_checkpoint(socket))?,
        )
    } else {
        None
    };
    let execution = std::panic::catch_unwind(AssertUnwindSafe(|| plan.execute(&schedule)));
    let joined = server.map(std::thread::JoinHandle::join);
    // Every join precedes all assertions, execute-error propagation and resumed
    // unwinds. A secondary peer failure cannot replace a primary execute error.
    let result = match execution {
        Ok(result) => result,
        Err(payload) => std::panic::resume_unwind(payload),
    };
    let report = result?;
    let peer = match joined {
        Some(Ok(result)) => result?,
        Some(Err(payload)) => std::panic::resume_unwind(payload),
        None => local_peer
            .take()
            .ok_or_else(|| std::io::Error::other("checkpoint peer lost"))?,
    };
    assert_public_session_checkpoint(case, &report, &mut owner, &control, &peer)
}

/// Public preparation/execution must retain the exact final control checkpoint
/// through real `SeriesReceiver` completion, cleanup and issuer lifecycle.
/// # Errors
/// Preserve each genuine session/UDP/worker/cleanup failure without fabrication.
/// # Panics
/// Fail if any race loses custody or incorrectly permits reuse/retirement.
#[test]
fn public_session_receiving_checkpoint_races_keep_reuse_and_retirement() -> Check<()> {
    for case in [
        PublicSessionCheckpointRace::WritableStop,
        PublicSessionCheckpointRace::WritableInvalidate,
        PublicSessionCheckpointRace::ReplyStop,
        PublicSessionCheckpointRace::ReplyInvalidate,
        PublicSessionCheckpointRace::ReplyCommittedStop,
    ] {
        run_public_session_checkpoint(case)?;
    }
    let peer: std::net::UdpSocket =
        std::net::UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
    peer.set_nonblocking(true)?;
    check_final_clock(&peer, false)?;
    Ok(())
}

/// Enumerate all labels, eight cause masks and fourteen independent coherence cases.
/// These are pure outcome-classifier cases, not injected or observed native errors.
/// # Panics
/// Only clean normal labels without a coherence veto may return Idle.
#[test]
fn completion_classification_covers_all_end_and_failure_combinations() {
    for (end, clean) in [
        (SeriesEnd::Completed, SessionState::Idle),
        (SeriesEnd::Stopped, SessionState::Idle),
        (SeriesEnd::SeriesDeadline, SessionState::Idle),
        (SeriesEnd::Stale, SessionState::Retired),
        (SeriesEnd::Failure, SessionState::Retired),
    ] {
        for (coherence, permits_reuse) in COHERENCE_REUSE_CASES {
            for flags in 0_u8..8 {
                let expected = if flags == 0 && permits_reuse {
                    clean
                } else {
                    SessionState::Retired
                };
                assert_eq!(
                    completion_state(
                        end,
                        flags & 1 != 0,
                        flags & 2 != 0,
                        flags & 4 != 0,
                        coherence,
                    ),
                    expected
                );
            }
        }
    }
}

/// A consumed local capture refusal vetoes assessment despite another actual header.
/// # Errors
/// Preserve fixture clock, endpoint, and original receive/transfer failures.
/// # Panics
/// Require the typed refusal, prior retained facts and original profile precedence.
#[test]
fn mixed_series_capture_refusal_precedes_retained_healthy_facts_if_profiled() -> Check<()> {
    let profile: ExperimentalProfile =
        ExperimentalProfile::new(3_000_000_000, 4_500_000_000, 30_000_000_000)?;
    for declared in [Some(profile), None] {
        let series: SeriesReport = crate::series::mixed_capture_report(declared)?;
        let [first, second, third] = series.attempts();
        let healthy: &TransportFacts = first
            .report()
            .and_then(SlotReport::facts)
            .ok_or("actual prior reply absent")?;
        let report: &SlotReport = second.report().ok_or("capture-refused slot absent")?;
        assert_eq!(healthy.experimental_profile(), declared);
        assert_eq!(
            capture_coherence(
                profile,
                &[
                    Some([
                        healthy.send_before(),
                        healthy.send_after(),
                        healthy.read_return()
                    ]),
                    None,
                    None
                ]
            ),
            SeriesCoherence::ObservedCompatible,
            "the retained header alone must not veto the original assessment"
        );
        assert_eq!(
            report.capture_refusal(),
            Some(MeasurementRefusal::CaptureOrder)
        );
        assert!(report.facts().is_none());
        assert!(third.report().is_none());
        let coherence: SeriesCoherence = series_coherence(declared, &series);
        let (expected, state): (SeriesCoherence, SessionState) = match declared {
            Some(_) => (
                SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
                    MeasurementRefusal::CaptureOrder,
                )),
                SessionState::Retired,
            ),
            None => (
                SeriesCoherence::Unavailable(CoherenceUnavailable::NoProfile),
                SessionState::Idle,
            ),
        };
        assert_eq!(coherence, expected);
        assert_eq!(series.end(), SeriesEnd::Stopped);
        assert_eq!(
            completion_state(series.end(), false, false, false, coherence),
            state
        );
        let retained: &TransportFacts = first
            .report()
            .and_then(SlotReport::facts)
            .ok_or("assessed reply lost its facts")?;
        assert!(std::ptr::eq(healthy, retained));
    }
    Ok(())
}

/// Metadata diagnostics contain only the declared fixed scalar status/cause names.
/// These are synthetic enum values, not observed contradictory-clock execution.
/// # Panics
/// Require the exact bounded Debug projection for every classifier control.
#[test]
fn series_coherence_debug_contains_only_fixed_scalar_causes() {
    let expected_debug: [&str; COHERENCE_REUSE_CASES.len()] = [
        "ObservedCompatible",
        "ObservedInconsistent",
        "Unavailable(NoProfile)",
        "Unavailable(NoFacts)",
        "Unavailable(Capture(Unavailable))",
        "Unavailable(Capture(InvalidProfile))",
        "Unavailable(Capture(CaptureOrder))",
        "Unavailable(Capture(MappingDiscontinuity))",
        "Unavailable(Capture(DateScope))",
        "Unavailable(Capture(SourceScaleConflict))",
        "Unavailable(Capture(EraNoCandidate))",
        "Unavailable(Capture(EraAmbiguous))",
        "Unavailable(Capture(Arithmetic))",
        "Unavailable(Capture(Protocol))",
    ];
    for ((coherence, _permits_reuse), expected) in
        COHERENCE_REUSE_CASES.into_iter().zip(expected_debug)
    {
        let debug_fixed = format!("{coherence:?}") == expected;
        assert!(
            debug_fixed,
            "coherence Debug must contain only fixed scalar metadata"
        );
    }
}

/// Error projection retains typed driver/policy sources without exposing chart values.
/// # Errors
/// Preserve configuration and genuine preparation errors.
/// # Panics
/// Require fixed Debug/Display text and the original typed driver/policy causes.
#[test]
fn session_debug_and_driver_error_sources_are_fixed_and_typed() -> Check<()> {
    let mut owner = AcquisitionSession::new(config()?);
    let owner_redacted = format!("{owner:?}") == "AcquisitionSession { .. }";
    assert!(
        owner_redacted,
        "session Debug must remain fixed and redacted"
    );
    let (plan, _control) = idle_plan(&mut owner)?;
    let plan_redacted = format!("{plan:?}") == "PreparedAcquisition { .. }";
    assert!(
        plan_redacted,
        "prepared Debug must remain fixed and redacted"
    );
    drop(plan);
    for (error, expected_display) in [
        (AcquisitionError::Busy, "acquisition session busy"),
        (AcquisitionError::Retired, "acquisition session retired"),
        (AcquisitionError::Invariant, "acquisition session invariant"),
        (
            AcquisitionError::SourcePolicy(crate::SourcePolicyError::Contended),
            "acquisition source policy refused",
        ),
        (
            AcquisitionError::Driver(PilotError::EnteredRuntime),
            "acquisition driver failed",
        ),
    ] {
        let error_redacted = format!("{error:?}") == "AcquisitionError { .. }";
        assert!(
            error_redacted,
            "acquisition error Debug must remain fixed and redacted"
        );
        let display_fixed = error.to_string() == expected_display;
        assert!(
            display_fixed,
            "acquisition error Display must remain fixed and redacted"
        );
        match &error {
            AcquisitionError::SourcePolicy(_) => {
                assert!(error.source().is_some_and(|source| {
                    source.downcast_ref::<crate::SourcePolicyError>()
                        == Some(&crate::SourcePolicyError::Contended)
                }));
            }
            AcquisitionError::Driver(_) => assert!(error.source().is_some_and(|source| matches!(
                source.downcast_ref::<PilotError>(),
                Some(PilotError::EnteredRuntime)
            ))),
            AcquisitionError::Busy | AcquisitionError::Retired | AcquisitionError::Invariant => {
                assert!(error.source().is_none());
            }
        }
    }
    Ok(())
}

/// Preserve the original typed error while the new wrapper projects fixed text.
/// # Panics
/// Require distinct elapsed and wrapped diagnostics without formatting either cause.
#[test]
fn owner_cutoff_error_redacts_diagnostics_and_preserves_source() {
    let elapsed: BoundedAcquisitionError = BoundedAcquisitionError::OwnerDeadlineElapsed;
    let wrapped: BoundedAcquisitionError =
        BoundedAcquisitionError::Acquisition(AcquisitionError::Retired);
    assert_eq!(format!("{elapsed:?}"), "BoundedAcquisitionError { .. }");
    assert_eq!(format!("{wrapped:?}"), "BoundedAcquisitionError { .. }");
    assert_eq!(elapsed.to_string(), "acquisition owner deadline elapsed");
    assert_eq!(
        wrapped.to_string(),
        "bounded acquisition preparation failed"
    );
    assert!(elapsed.source().is_none());
    assert!(matches!(
        wrapped
            .source()
            .and_then(|source| source.downcast_ref::<AcquisitionError>()),
        Some(AcquisitionError::Retired)
    ));
}

/// Diagnostic projection never formats a retained view, capture or original cause.
/// These are pure error-value controls, not observed backend or arithmetic failures.
/// # Panics
/// Require four fixed diagnostic families and exact typed wrapped sources.
#[test]
fn reference_refusal_diagnostics_and_exact_typed_sources_are_fixed() {
    for (error, expected_display) in [
        (
            AcquisitionReferenceRefusal::AttemptPosition,
            "session reference attempt position unavailable",
        ),
        (
            AcquisitionReferenceRefusal::FactsUnavailable,
            "session reference facts unavailable",
        ),
        (
            AcquisitionReferenceRefusal::Measurement(MeasurementRefusal::Unavailable),
            "session reference measurement unavailable",
        ),
        (
            AcquisitionReferenceRefusal::Reference(RelativeMeasurementRefusal::ReferenceRange),
            "session reference midpoint unavailable",
        ),
    ] {
        let debug_fixed = format!("{error:?}") == "AcquisitionReferenceRefusal { .. }";
        assert!(
            debug_fixed,
            "session reference refusal Debug must remain redacted"
        );
        let display_fixed = error.to_string() == expected_display;
        assert!(
            display_fixed,
            "session reference refusal Display must remain fixed"
        );
        match error {
            AcquisitionReferenceRefusal::AttemptPosition
            | AcquisitionReferenceRefusal::FactsUnavailable => {
                assert!(error.source().is_none());
            }
            AcquisitionReferenceRefusal::Measurement(expected) => {
                assert!(error.source().is_some_and(|source| {
                    source.downcast_ref::<MeasurementRefusal>() == Some(&expected)
                }));
            }
            AcquisitionReferenceRefusal::Reference(expected) => {
                assert!(
                    error
                        .source()
                        .is_some_and(|source| source.downcast_ref::<RelativeMeasurementRefusal>()
                            == Some(&expected))
                );
            }
        }
    }
    for expected in [
        MeasurementRefusal::Unavailable,
        MeasurementRefusal::InvalidProfile,
        MeasurementRefusal::CaptureOrder,
        MeasurementRefusal::MappingDiscontinuity,
        MeasurementRefusal::DateScope,
        MeasurementRefusal::EraNoCandidate,
        MeasurementRefusal::EraAmbiguous,
        MeasurementRefusal::Arithmetic,
        MeasurementRefusal::Protocol,
    ] {
        let error = AcquisitionReferenceRefusal::Measurement(expected);
        assert!(
            error.source().is_some_and(
                |source| source.downcast_ref::<MeasurementRefusal>() == Some(&expected)
            )
        );
    }
    for expected in [
        RelativeMeasurementRefusal::ReferenceBeforeOrigin,
        RelativeMeasurementRefusal::ReferenceOrder,
        RelativeMeasurementRefusal::ReferenceRange,
        RelativeMeasurementRefusal::Arithmetic,
        RelativeMeasurementRefusal::OutputInvariant,
    ] {
        let error = AcquisitionReferenceRefusal::Reference(expected);
        assert!(error.source().is_some_and(|source| {
            source.downcast_ref::<RelativeMeasurementRefusal>() == Some(&expected)
        }));
    }
}

/// Literal synthetic brackets reach threshold selection without creating a report.
/// The unrelated date window demonstrates that capture assessment does not redate facts.
/// # Errors
/// Preserve checked profile/time fixture construction failures without semantic credit.
/// # Panics
/// Require inclusive limit selection, checked-failure precedence and absent-facts refusal.
#[test]
fn synthetic_capture_coherence_preserves_nonzero_limit_and_checked_failure_precedence() -> Check<()>
{
    let profile = product_ok(
        ExperimentalProfile::new(0, 0, 10),
        "known valid synthetic coherence profile was refused",
    )?;
    let origin = Instant::now();
    let capture = |before: u64, after: u64, wall: u64| -> Check<crate::SoftwareClock> {
        Ok(crate::SoftwareClock {
            mono: origin
                .checked_add(Duration::from_nanos(before))
                .ok_or_else(|| std::io::Error::other("synthetic capture start unavailable"))?,
            utc: std::time::UNIX_EPOCH
                .checked_add(Duration::from_nanos(wall))
                .ok_or_else(|| std::io::Error::other("synthetic capture wall time unavailable"))?,
            mono_after: origin
                .checked_add(Duration::from_nanos(after))
                .ok_or_else(|| std::io::Error::other("synthetic capture end unavailable"))?,
        })
    };
    let baseline = capture(0, 100, 0)?;
    let middle = capture(200, 300, 200)?;
    // Wall readings stay on the 100 ns Windows grid. The last wall delta is 500,
    // while its possible monotonic interval ends at 490 ns: the exact gap is 10.
    // Moving only that monotonic endpoint to 489 ns makes the gap exactly 11.
    for (last_after, expected) in [
        (490, SeriesCoherence::ObservedCompatible),
        (489, SeriesCoherence::ObservedInconsistent),
    ] {
        assert_eq!(
            capture_coherence(
                profile,
                &[
                    Some([baseline, middle, capture(400, last_after, 500)?]),
                    None,
                    None
                ],
            ),
            expected
        );
    }
    assert_eq!(
        capture_coherence(
            profile,
            &[
                Some([
                    baseline,
                    capture(200, 300, 2_000)?,
                    capture(400, 300, 2_100)?
                ]),
                None,
                None
            ],
        ),
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::CaptureOrder
        ))
    );
    let mut wide_wall = capture(400, 500, 0)?;
    wide_wall.utc = std::time::UNIX_EPOCH
        .checked_add(Duration::from_secs(20_000_000_000))
        .ok_or_else(|| std::io::Error::other("synthetic wide wall time unavailable"))?;
    assert_eq!(
        capture_coherence(
            profile,
            &[
                Some([baseline, capture(200, 300, 2_000)?, wide_wall]),
                None,
                None
            ],
        ),
        SeriesCoherence::Unavailable(CoherenceUnavailable::Capture(
            MeasurementRefusal::Arithmetic
        ))
    );
    assert_eq!(
        capture_coherence(profile, &[None, None, None]),
        SeriesCoherence::Unavailable(CoherenceUnavailable::NoFacts)
    );
    Ok(())
}

/// Pick the single stopped terminal or the no-start origin for this plan.
fn final_boundary(series: &SeriesReport) -> Instant {
    series.attempts()[0]
        .timing()
        .map_or_else(|| series.origin(), crate::SeriesAttemptTiming::terminal_at)
}

/// Exercise the real issuer after cleanup, varying only the last reading.
/// # Errors
/// Return the original fixture, plan, execution or reissue error.
/// # Panics
/// Refuse a lost collection outcome, changed charge or incorrect session reuse.
fn check_final_clock(peer: &std::net::UdpSocket, no_start: bool) -> Check<()> {
    const TICK: Duration = Duration::from_nanos(1);
    type FinalRead = fn(&SeriesReport) -> Instant;
    let cases: [(FinalRead, bool); 3] = [
        (final_boundary, true),
        (
            |series| {
                final_boundary(series)
                    .checked_add(TICK)
                    .unwrap_or_else(|| series.origin())
            },
            true,
        ),
        (
            |series| {
                final_boundary(series)
                    .checked_sub(TICK)
                    .unwrap_or_else(|| series.origin())
            },
            false,
        ),
    ];
    for (read, ordered) in cases {
        let config: SeriesConfig = SeriesConfig::new(
            peer.local_addr()?,
            Duration::from_secs(1),
            Duration::from_secs(2),
        )?;
        let mut owner: AcquisitionSession = AcquisitionSession::new(config);
        let (mut plan, control): (PreparedAcquisition<'_>, ControlHandle) = owner.prepare()?;
        let prepared: &mut PreparedSeries =
            plan.prepared.as_mut().ok_or(AcquisitionError::Invariant)?;
        prepared.test_done_clock = Some(read);
        let expected: SeriesEnd = if no_start {
            plan.owner_cutoff = Some(Instant::now());
            SeriesEnd::SeriesDeadline
        } else {
            crate::series::set_test_final_guard_observer(
                prepared,
                PublicSessionCheckpointRace::WritableStop.observer(),
            );
            SeriesEnd::Stopped
        };
        let report: AcquisitionReport = plan.execute(&ControlSchedule::new(None, None)?)?;
        let series: &SeriesReport = report.series();
        let [first, rest @ ..] = series.attempts();
        assert_eq!(series.collection_end(), expected);
        assert!(series.primary_failure().is_none());
        assert!(series.stop_cleanup_failure().is_none());
        assert!(series.invalidate_cleanup_failure().is_none());
        assert_eq!(first.timing().is_none(), no_start);
        if no_start {
            assert_eq!(
                first.not_started_cause(),
                Some(crate::SeriesNotStartedCause::SeriesDeadline)
            );
        } else {
            let slot: &SlotReport = first.report().ok_or(AcquisitionError::Invariant)?;
            assert_eq!(slot.send_disposition(), crate::SendDisposition::NotInvoked);
            assert_eq!(slot.status(), crate::Status::Stopped);
        }
        assert!(
            rest.iter().all(|attempt| attempt.report().is_none()
                && attempt.unreported_registration_at().is_none())
        );
        assert_eq!(control.sender.receiver_count(), 0);
        assert_eq!(read(series) >= final_boundary(series), ordered);
        assert_eq!(
            series.end(),
            if ordered {
                expected
            } else {
                SeriesEnd::Failure
            }
        );
        let raw: u128 = read(series)
            .saturating_duration_since(series.origin())
            .as_nanos();
        assert_eq!(series.done_elapsed_ns(), raw);
        assert_eq!(series.checked_done_elapsed_ns(), ordered.then_some(raw));
        if ordered {
            let (next, handle): (PreparedAcquisition<'_>, ControlHandle) = owner.prepare()?;
            drop(next);
            assert_eq!(handle.sender.receiver_count(), 0);
        } else {
            assert!(matches!(owner.prepare(), Err(AcquisitionError::Retired)));
        }
        let mut bytes: [u8; crate::RECEIVE_BYTES] = [0; crate::RECEIVE_BYTES];
        assert!(
            matches!(peer.recv_from(&mut bytes), Err(error) if error.kind()==std::io::ErrorKind::WouldBlock)
        );
    }
    Ok(())
}
