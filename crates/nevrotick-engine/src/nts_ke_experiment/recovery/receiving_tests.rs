// SPDX-License-Identifier: GPL-2.0-only
//! Genuine admitted receiving owners challenge the consuming history boundary.

use std::cell::Cell;
use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use zeroize::Zeroizing;

use super::{ActiveReceiver, Admission, Control, End, Failure, Invocation, Producer};
use crate::nts_ke_experiment::association::ledger::{
    CookieReplacement, LedgerError, PendingSubmission, Receipt, RequestInput, SendOutcome, Status,
};
use crate::nts_ke_experiment::association::{AssociationCandidate, AssociationOwner};
use crate::nts_ke_experiment::datagram::tests::commit_at_fixture_reading;
use crate::nts_ke_experiment::datagram::tests::recovery_tests::{ExchangeCase, with_fixture};
use crate::nts_ke_experiment::process::ProviderScope;
use crate::nts_ke_experiment::profile::StrictProfile;
use crate::nts_ke_experiment::request::DirectionalKeys;
use crate::nts_ke_experiment::{
    CancelOutcome, Config, ExchangeMode, InvocationCompletion, IoPhase, StopDisposition,
};

/// Obtain the same charged Control/context reservation used by the actual driver.
/// # Errors
/// Preserve admission failure or an unexpected finished fixture before any exchange.
fn admitted(invocation: &mut Invocation<'_>) -> Result<(Control, u8), Failure> {
    match invocation.admit().map_err(|failure| failure.primary)? {
        Admission::Ready { control, contexts } => Ok((control, contexts)),
        Admission::Finished(_) => Err(Failure::Control),
    }
}

/// Publish a genuinely separate checked owner with distinguishable initial counts.
/// These public fixed keys are never used to assert TLS or numerical authority.
/// # Errors
/// Preserve the actual guarded candidate publication refusal.
fn foreign_association<'scope>(
    config: &'scope Config,
    control: &'scope Control,
    provider: &'scope ProviderScope<'scope>,
) -> Result<AssociationOwner<'scope>, Failure> {
    let candidate = AssociationCandidate::new(
        config,
        control,
        provider,
        std::net::SocketAddr::new(config.peer.ip(), 123),
        StrictProfile::component(),
        DirectionalKeys::new(Zeroizing::new([0x91; 32]), Zeroizing::new([0x92; 32])),
        vec![Zeroizing::new(vec![0x33; 8]), Zeroizing::new(vec![0x44; 8])],
    );
    AssociationOwner::receive(config, control, provider, candidate)
}

/// Burn one actual checked cookie through a definitive failed synchronous send.
/// A distinct retired UID leaves the maintained healthy reply's correlation fresh.
/// # Errors
/// Preserve checked reservation/preparation failures before the expected send refusal.
/// # Panics
/// Fail if the actual send outcome is hidden or any charged attempt is refunded.
fn burn_first_cookie(association: &mut AssociationOwner<'_>) -> Result<(), Failure> {
    let before = association.status();
    let ticket = association.reserve(RequestInput::Observed)?;
    association.prepare_observed(&ticket, |output| {
        output[..8].copy_from_slice(&1_u64.to_be_bytes());
        output[8..40].fill(0xee);
        output[40..].fill(0xaa);
        Ok(())
    })?;
    assert!(matches!(
        association.invoke_sender(ticket, |_, _| SendOutcome::Failed(
            io::ErrorKind::BrokenPipe
        )),
        Err(Failure::Ledger(LedgerError::Send(
            io::ErrorKind::BrokenPipe
        )))
    ));
    assert_eq!(
        association.status().attempts.checked_add(1),
        Some(before.attempts)
    );
    assert_eq!(association.status().used.checked_sub(1), Some(before.used));
    Ok(())
}

/// Equal origins/configuration cannot pair a committed fact with a foreign receiver.
/// Both the direct projection and actual acceptance entry enforce the same binding.
/// # Errors
/// Preserve genuine admission, protected exchange and independently checked owners.
/// # Panics
/// Fail if rejection alters either owner, substitutes its counts/chart or refunds work.
#[test]
fn consuming_history_rejects_foreign_receiver_context_and_population() -> Result<(), Failure> {
    for through_accept in [false, true] {
        with_fixture(
            &ExchangeMode::ProtectedDatagram,
            None,
            vec![Ok(())],
            ExchangeCase::Healthy,
            |invocation, provider, producer| {
                let (control, contexts) = admitted(invocation)?;
                let config = invocation.config;
                let mut association = producer
                    .establish(config, &control, provider)
                    .map_err(|failure| failure.primary)?;
                invocation.contexts = contexts;
                let completion = producer.exchange(&mut association, &control)?;
                let committed = completion.commit(&mut association)?;
                let original = invocation.snapshot();
                let original_status = association.status();
                let original_receipt = association.last_receipt().ok_or(Failure::Control)?;
                let mut foreign =
                    Invocation::one_shot(config, provider, Control::new(original.origin)?)?;
                let (foreign_control, foreign_contexts) = admitted(&mut foreign)?;
                let foreign_owner = foreign_association(config, &foreign_control, provider)?;
                foreign.contexts = foreign_contexts;
                assert!(!Arc::ptr_eq(
                    invocation.run_context(),
                    foreign.run_context()
                ));
                assert_eq!(foreign.origin, original.origin);
                assert_eq!(foreign_owner.cookie_population()?, (2, 16));
                assert_eq!(association.cookie_population()?, (1, 12));
                let before = foreign.snapshot();
                let foreign_status = foreign_owner.status();
                let mut receiving = ActiveReceiver {
                    invocation: &mut foreign,
                    control: &foreign_control,
                };
                let result = {
                    let binding = receiving.bind_association(&foreign_owner)?;
                    if through_accept {
                        binding.accept(committed).map(|_| ())
                    } else {
                        committed.into_history(&binding).map(|_| ())
                    }
                };
                assert!(matches!(result, Err(Failure::Control)));
                assert_eq!(receiving.invocation.snapshot(), before);
                assert_eq!(foreign_owner.status(), foreign_status);
                assert!(foreign_owner.last_receipt().is_none());
                foreign_control.remaining(IoPhase::Exchange)?;
                assert_eq!(invocation.snapshot(), original);
                assert_eq!(association.status(), original_status);
                assert_eq!(
                    association.last_receipt().map(Receipt::serial),
                    Some(original_receipt.serial())
                );
                assert_eq!(control.cancel()?, CancelOutcome::AlreadyCommitted);
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Refuse the actual idle stage unchanged and prove its one-shot selection is cleared.
/// Then arm only the next genuine packet stage for the equality control.
/// # Errors
/// Preserve real currentness, idle-state and one-shot selection admission failures.
/// # Panics
/// Reject an accepted idle stage, a retained selection or changed work/cookie state.
fn select_receipt_tail_after_phase_refusal(
    association: &mut AssociationOwner<'_>,
    control: &Control,
) -> Result<(), Failure> {
    let before: Status = association.status();
    let population: (usize, usize) = association.cookie_population()?;
    let remote: std::net::SocketAddr = association.check_context(control)?;
    let backend: Arc<()> = Arc::new(());
    association.select_next_receipt_at_read_tail_for_test()?;
    let refused: Result<(Receipt, CookieReplacement, PendingSubmission), Failure> =
        association.stage_observed_reply(&[], remote, &crate::SoftwareClock::capture(), &backend);
    assert!(matches!(refused, Err(Failure::Ledger(LedgerError::Phase))));
    assert!(!association.has_receipt_tail_selection_for_test());
    assert_eq!(association.status(), before);
    assert_eq!(association.cookie_population()?, population);
    assert!(association.last_receipt().is_none());
    association.select_next_receipt_at_read_tail_for_test()
}

/// Preserve the ambient neighbor beside one controlled coarse-tick equality.
#[derive(Clone, Copy)]
enum ReceiptTiming {
    AmbientPlusOne,
    ReceiveTailEquality,
}

/// Check the original historical delay without reading or renewing any clock.
/// # Errors
/// Refuse an inverted original receipt/capture relationship in the fixture.
/// # Panics
/// Reject lost equality, changed positive age or an absent lawful zero interval.
fn assert_original_commit_delay(
    history: &crate::nts_ke_experiment::datagram::ProtectedHistory,
    timing: ReceiptTiming,
) -> Result<(), Failure> {
    match timing {
        ReceiptTiming::AmbientPlusOne => {
            assert!(history.committed_at() > history.receipt().accepted_at());
        }
        ReceiptTiming::ReceiveTailEquality => {
            assert_eq!(history.committed_at(), history.receipt().accepted_at());
        }
    }
    let [_, _, read_return]: [crate::SoftwareClock; 3] = history.captures();
    let trailing: Instant = read_return.monotonic_after();
    let original_age: Duration = history
        .receipt()
        .accepted_at()
        .checked_duration_since(trailing)
        .ok_or(Failure::Control)?;
    match timing {
        ReceiptTiming::AmbientPlusOne => {
            assert_eq!(
                history.receive_to_commit_delay(),
                original_age.checked_add(Duration::from_nanos(1))
            );
        }
        ReceiptTiming::ReceiveTailEquality => {
            assert_eq!(history.receipt().accepted_at(), trailing);
            assert_eq!(
                history.receive_to_commit_delay(),
                Some(Duration::ZERO),
                "KE-DATAGRAM-accepted-at-receive-trailing-zero-delay"
            );
        }
    }
    Ok(())
}

/// A completed decision remains history after local cancellation or invocation Stop.
/// # Errors
/// Preserve genuine admission, protected exchange and the actual historical projection.
/// # Panics
/// Fail if late stop discards/rebinds history, changes original counts or renews time.
#[test]
fn consuming_history_preserves_committed_facts_after_late_cancel_and_stop() -> Result<(), Failure> {
    for timing in [
        ReceiptTiming::AmbientPlusOne,
        ReceiptTiming::ReceiveTailEquality,
    ] {
        for stop_scope in [false, true] {
            with_fixture(
                &ExchangeMode::ProtectedDatagram,
                None,
                vec![Ok(())],
                ExchangeCase::MultipleCookies,
                |invocation, provider, producer| {
                    let stop = invocation.stop_handle();
                    let (control, contexts) = admitted(invocation)?;
                    let config = invocation.config;
                    let original_chart = Arc::downgrade(invocation.run_context());
                    let mut association = producer
                        .establish(config, &control, provider)
                        .map_err(|failure| failure.primary)?;
                    invocation.contexts = contexts;
                    let original = invocation.snapshot();
                    let mut receiving = ActiveReceiver {
                        invocation,
                        control: &control,
                    };
                    let binding = receiving.bind_association(&association)?;
                    if matches!(timing, ReceiptTiming::ReceiveTailEquality) {
                        select_receipt_tail_after_phase_refusal(&mut association, &control)?;
                    }
                    let completion: crate::nts_ke_experiment::datagram::ProtectedCompletion<'_> =
                        producer.exchange(&mut association, &control)?;
                    assert!(!association.has_receipt_tail_selection_for_test());
                    let receipt: Receipt = association.last_receipt().ok_or(Failure::Control)?;
                    let increment: Duration = match timing {
                        ReceiptTiming::AmbientPlusOne => Duration::from_nanos(1),
                        ReceiptTiming::ReceiveTailEquality => Duration::ZERO,
                    };
                    let sample: Instant = receipt
                        .accepted_at()
                        .checked_add(increment)
                        .ok_or(Failure::Control)?;
                    let committed =
                        commit_at_fixture_reading(completion, &mut association, sample)?;
                    let status = association.status();
                    if stop_scope {
                        assert_eq!(stop.request_stop()?, StopDisposition::Latched);
                    }
                    assert_eq!(control.cancel()?, CancelOutcome::AlreadyCommitted);
                    let InvocationCompletion::Protected(history) = binding.accept(committed)?
                    else {
                        return Err(Failure::Control);
                    };
                    assert_eq!(history.summary().cookies, 1);
                    assert_eq!(history.summary().cookie_bytes, 12);
                    assert_eq!(history.population(), (2, 24));
                    assert_eq!(
                        history.receipt().fields().header(),
                        receipt.fields().header()
                    );
                    assert_eq!(history.receipt().serial(), receipt.serial());
                    assert_eq!(history.receipt().accepted_at(), receipt.accepted_at());
                    assert_eq!(history.committed_at(), sample);
                    assert_original_commit_delay(&history, timing)?;
                    assert!(std::sync::Weak::ptr_eq(
                        &original_chart,
                        &Arc::downgrade(history.run_context())
                    ));
                    assert_eq!(association.status(), status);
                    let after = receiving.invocation.snapshot();
                    assert_eq!(
                        (after.origin, after.cutoff),
                        (original.origin, original.cutoff)
                    );
                    assert_eq!(after.end, Some(End::Completed));
                    assert_eq!(after.transactions, original.transactions);
                    assert_eq!(after.observations, original.observations);
                    Ok(())
                },
            )?;
        }
    }
    Ok(())
}

/// The actual history summary keeps pre-operation counts after a genuine cookie burn.
/// Original KE count two, pre-operation count one and post-reply count one are distinct
/// facts; the paired multiple-cookie control distinguishes pre-operation from post-reply.
/// # Errors
/// Preserve actual admitted owners, failed-send burn and protected history refusal.
/// # Panics
/// Fail if creation metadata replaces the existing pre-operation summary contract.
#[test]
fn bound_history_preserves_preoperation_population_after_prior_burn_and_refill()
-> Result<(), Failure> {
    with_fixture(
        &ExchangeMode::ProtectedDatagram,
        None,
        vec![Ok(())],
        ExchangeCase::Healthy,
        |invocation, provider, producer| {
            producer.supply_two_initial_cookies();
            let (control, contexts) = admitted(invocation)?;
            let config = invocation.config;
            let mut association = producer
                .establish(config, &control, provider)
                .map_err(|failure| failure.primary)?;
            invocation.contexts = contexts;
            assert_eq!(association.cookie_population()?, (2, 24));
            burn_first_cookie(&mut association)?;
            assert_eq!(association.cookie_population()?, (1, 12));
            assert_eq!(
                (association.status().used, association.status().attempts),
                (1, 31)
            );
            let mut receiving = ActiveReceiver {
                invocation,
                control: &control,
            };
            let completion = receiving
                .receive_protected(&mut association, |owner| producer.exchange(owner, &control))?;
            let InvocationCompletion::Protected(history) = completion else {
                return Err(Failure::Control);
            };
            assert_eq!(
                (history.summary().cookies, history.summary().cookie_bytes),
                (1, 12)
            );
            assert_eq!(history.population(), (1, 12));
            assert_eq!(association.cookie_population()?, (1, 12));
            assert_eq!(
                (association.status().used, association.status().attempts),
                (2, 30)
            );
            assert_eq!(history.receipt().serial(), 2);
            assert_eq!(receiving.invocation.snapshot().end, Some(End::Completed));
            assert_eq!(control.cancel()?, CancelOutcome::AlreadyCommitted);
            Ok(())
        },
    )
}

/// An exhausted pool remains a valid bounded snapshot; the real producer owns refusal.
/// # Errors
/// Preserve admitted setup and actual failed-send burn before the empty-pool neighbor.
/// # Panics
/// Fail if binding invents a nonempty rule, bypasses the producer or refunds its charge.
#[test]
fn bound_history_empty_population_preserves_actual_producer_refusal() -> Result<(), Failure> {
    with_fixture(
        &ExchangeMode::ProtectedDatagram,
        None,
        vec![Ok(())],
        ExchangeCase::Healthy,
        |invocation, provider, producer| {
            let (control, contexts) = admitted(invocation)?;
            let config = invocation.config;
            let mut association = producer
                .establish(config, &control, provider)
                .map_err(|failure| failure.primary)?;
            invocation.contexts = contexts;
            burn_first_cookie(&mut association)?;
            assert_eq!(association.cookie_population()?, (0, 0));
            let before = invocation.snapshot();
            let entered = Cell::new(false);
            let mut receiving = ActiveReceiver {
                invocation,
                control: &control,
            };
            let result = receiving.receive_protected(&mut association, |owner| {
                entered.set(true);
                producer.exchange(owner, &control)
            });
            assert!(entered.get());
            assert!(matches!(result, Err(Failure::Ledger(LedgerError::Cookies))));
            assert_eq!(receiving.invocation.snapshot(), before);
            assert_eq!(association.cookie_population()?, (0, 0));
            assert_eq!(
                (association.status().used, association.status().attempts),
                (1, 30)
            );
            assert!(association.last_receipt().is_none());
            control.remaining(IoPhase::Exchange)?;
            Ok(())
        },
    )
}

use std::cmp::Ordering;

use super::BoundProtectedReceiver;
use crate::nts_ke_experiment::association::ledger::{AppliedProtectedControl, RequestPhase};
use crate::nts_ke_experiment::datagram::tests::{
    history_cannot_continue, history_final, history_initial, history_middle, history_start_failure,
    managed_attempt_config, managed_component_keys, scripted_managed_successor,
};
use crate::nts_ke_experiment::datagram::{
    DatagramError, ManagedProtectedHistory, ProtectedDatagramWork, RetiredProtectedResponse,
};
use crate::nts_ke_experiment::process::ProcessAdmission;
use crate::nts_ke_experiment::profile::FullAuthenticationBracket;
use crate::nts_ke_experiment::{ProtectedControlKind, StopHandle};
use crate::{
    SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority, SourcePolicyError,
    SourcePolicySnapshot, SourcePolicyTarget,
};

/// Each scenario starts with one real managed publication. No joined job is synthesized.
#[derive(Clone, Copy, Eq, PartialEq)]
enum HistoryCase {
    /// Fail before the first checkout and attempt a restart.
    Setup,
    /// Attempt a third operation on the unmodified two-operation plan.
    Pair,
    /// Apply an actual restriction instead of a second ordinary reply.
    Deny,
    /// Replace an enabled source's epoch before its second commit.
    StaleMiddle,
    /// Replace that epoch before the third admission.
    StaleFinal,
    /// Stop the original scope after the middle commit.
    Stop,
    /// Select a third archive reading relative to the real second commit.
    Archive(Ordering),
    /// Split 27 spurious reads across two legs and use the final credit on a reply.
    LastCredit,
    /// A second old reply consumes that credit before the healthy datagram.
    Exhausted,
}

/// Independent configured source and alias-restricted destination for one series.
struct HistorySource {
    /// The exact original logical source.
    source: SourceHandle,
    /// Its original installed definition.
    definition: SourceConfigurationSnapshot,
    /// The same negotiated peer used by all three adapters.
    remote: std::net::SocketAddr,
    /// Original authority for isolated admin epoch changes.
    authority: SourcePolicyAuthority,
}

impl HistorySource {
    /// Establish that both original send floors are due before measuring driver costs.
    /// # Errors
    /// Preserve snapshot, missing floor or unexpected time horizon.
    /// # Panics
    /// Reject a missing initial alias debit or a changed endpoint interval.
    fn wait_until_due(&self, origin: Instant, initial: bool) -> Result<(), Failure> {
        let policy: SourcePolicySnapshot = self
            .source
            .policy_snapshot(self.remote)
            .map_err(Failure::SourcePolicy)?;
        let endpoint: Instant = policy.endpoint().floor().ok_or(Failure::Control)?;
        if initial {
            assert_eq!(policy.source().floor(), None);
            assert_eq!(Some(endpoint), origin.checked_add(Duration::from_millis(8)));
        } else {
            assert!(
                policy
                    .source()
                    .floor()
                    .is_some_and(|floor: Instant| floor <= endpoint)
            );
        }
        let delay: Duration = endpoint.saturating_duration_since(Instant::now());
        if delay > Duration::from_millis(8) {
            return Err(Failure::Deadline);
        }
        std::thread::sleep(delay);
        Ok(())
    }

    /// Invalidate the sent stamp without changing configuration or disabling the source.
    /// # Errors
    /// Preserve genuine authority and target refusals.
    fn reenable(&mut self) -> Result<(), Failure> {
        let target: SourcePolicyTarget = self
            .authority
            .source_target(&self.source)
            .map_err(Failure::SourcePolicy)?;
        self.authority
            .reenable(&[target])
            .map_err(Failure::SourcePolicy)?;
        Ok(())
    }
}

/// Exercise one charged invocation and one managed association until actual acceptance
/// or the selected failure. No socket, TLS handshake or production admission is claimed.
/// # Errors
/// Propagate actual owner, population, driver or policy failures.
/// # Panics
/// Reject replenished work, a changed chart or a missing terminal result.
fn exercise_history(case: HistoryCase) -> Result<(), Failure> {
    let origin: Instant = Instant::now()
        .checked_sub(Duration::from_millis(20))
        .ok_or(Failure::Deadline)?;
    let (config, source, authority): (Config, SourceHandle, SourcePolicyAuthority) =
        managed_attempt_config(origin, Duration::from_millis(4), Duration::from_millis(8))?;
    let definition: SourceConfigurationSnapshot = source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    let work: Arc<ProtectedDatagramWork> = Arc::new(if case == HistoryCase::Pair {
        ProtectedDatagramWork::new(definition.clone())
    } else {
        ProtectedDatagramWork::for_history(definition.clone())
    });
    let remote: std::net::SocketAddr = std::net::SocketAddr::new(config.peer.ip(), 123);
    let mut original: HistorySource = HistorySource {
        source,
        definition,
        remote,
        authority,
    };
    let claim: ProcessAdmission = ProcessAdmission::new();
    let provider: ProviderScope<'_> = ProviderScope::component(claim.claim()?);
    let mut initial: Control = Control::new(origin)?;
    initial.publication_read = Some(origin);
    initial.datagram_work = Some(Arc::clone(&work));
    let expiry: Instant = initial.expiry;
    let mut invocation: Invocation<'_> = Invocation::one_shot(&config, &provider, initial)?;
    let (control, contexts): (Control, u8) = admitted(&mut invocation)?;
    let bracket: FullAuthenticationBracket =
        FullAuthenticationBracket::within(origin, origin, origin, control.handshake_deadline)
            .ok_or(Failure::Control)?;
    let candidate: AssociationCandidate<'_> = AssociationCandidate::new(
        &config,
        &control,
        &provider,
        remote,
        StrictProfile::component_with_authentication_bracket(bracket),
        managed_component_keys(),
        vec![Zeroizing::new(vec![0x11; 12])],
    );
    let mut owner: AssociationOwner<'_> =
        AssociationOwner::receive(&config, &control, &provider, candidate)?;
    invocation.contexts = contexts;
    let mut receiver: ActiveReceiver<'_, '_, '_> = ActiveReceiver {
        invocation: &mut invocation,
        control: &control,
    };
    original.wait_until_due(origin, true)?;
    if case == HistoryCase::Setup {
        history_start_failure(&mut owner, &control, remote)?;
        assert_eq!(work.snapshot(), (0, 0, 64));
        assert_eq!(owner.cookie_population()?, (1, 12));
        return Ok(());
    }
    let tight: bool = matches!(case, HistoryCase::LastCredit | HistoryCase::Exhausted);
    let first: Arc<ManagedProtectedHistory> = {
        let bound: BoundProtectedReceiver<'_, '_, '_, '_> = receiver.bind_association(&owner)?;
        history_initial(&mut owner, &control, if tight { 13 } else { 0 })?
            .commit_first_for_successor(&mut owner)?
            .into_first_history(&bound)?
            .into_worker_history(&control.first_receipt_identity)?
    };
    assert_eq!(work.snapshot(), (1, 1, if tight { 35 } else { 61 }));
    assert_eq!(first.history().receipt().serial(), 1);
    assert_eq!(owner.cookie_population()?, (1, 12));
    assert!(
        original
            .definition
            .same_configuration(first.configuration())
    );
    let saved: Receipt = first.history().receipt();
    original.wait_until_due(origin, false)?;
    continue_history(
        case,
        &mut receiver,
        &mut owner,
        &mut original,
        &first,
        &work,
    )?;
    assert!(first.history().receipt() == saved);
    assert_eq!(control.expiry, expiry);
    assert_eq!(invocation.snapshot().transactions, 1);
    assert_eq!(invocation.snapshot().contexts, 1);
    Ok(())
}

/// Challenge each new middle transition at the actual bound receiver.
/// # Errors
/// Preserve all unforeseen producer, driver, timing and commit refusals.
/// # Panics
/// Reject promotion, stale publication, renewed continuation or lost original evidence.
fn continue_history(
    case: HistoryCase,
    receiver: &mut ActiveReceiver<'_, '_, '_>,
    owner: &mut AssociationOwner<'_>,
    original: &mut HistorySource,
    first: &ManagedProtectedHistory,
    work: &ProtectedDatagramWork,
) -> Result<(), Failure> {
    let control: &Control = receiver.control;
    let bound: BoundProtectedReceiver<'_, '_, '_, '_> = receiver.bind_association(owner)?;
    if case == HistoryCase::Deny {
        let RetiredProtectedResponse::Control(retired) =
            scripted_managed_successor(owner, control, ProtectedControlKind::Deny)?
        else {
            return Err(Failure::Control);
        };
        let applied: AppliedProtectedControl = owner.commit_retired_protected_control(retired)?;
        assert_eq!(applied.kind(), ProtectedControlKind::Deny);
        assert_eq!(applied.serial(), 2);
        assert_eq!(work.snapshot(), (2, 2, 58));
        assert!(owner.last_receipt() == Some(first.history().receipt()));
        history_cannot_continue(owner, control, Failure::Control);
        return Ok(());
    }
    let tight: bool = matches!(case, HistoryCase::LastCredit | HistoryCase::Exhausted);
    let second: crate::nts_ke_experiment::datagram::ProtectedCompletion<'_> =
        history_middle(owner, control, if tight { 14 } else { 0 })?;
    let before: Status = owner.status();
    assert_eq!(work.snapshot(), (2, 2, if tight { 4 } else { 58 }));
    assert_eq!(owner.cookie_population()?, (0, 0));
    let receipt: Receipt = owner.last_receipt().ok_or(Failure::Control)?;
    if case == HistoryCase::StaleMiddle {
        original.reenable()?;
    }
    let middle: Result<Arc<ManagedProtectedHistory>, Failure> = second.commit_history_middle(
        owner,
        &bound,
        first,
        crate::source_policy::observations::InstantRead::hardware(),
    );
    if matches!(case, HistoryCase::Pair | HistoryCase::StaleMiddle) {
        let expected: Failure = if case == HistoryCase::Pair {
            Failure::Control
        } else {
            Failure::SourcePolicy(SourcePolicyError::Stale)
        };
        assert_eq!(middle.err(), Some(expected));
        assert_eq!(owner.status(), before);
        assert!(owner.last_receipt() == Some(receipt));
        assert_eq!(owner.cookie_population()?, (0, 0));
        history_cannot_continue(owner, control, Failure::Ledger(LedgerError::Ticket));
        assert_eq!(work.snapshot(), (2, 2, 58));
        return Ok(());
    }
    let middle: Arc<ManagedProtectedHistory> = middle?;
    assert_eq!(owner.cookie_population()?, (1, 12));
    assert!(middle.history().receipt() == receipt);
    assert!(receipt.accepted_at() < middle.history().committed_at());
    assert!(first.history().same_ke_association(middle.history()));
    assert!(!Arc::ptr_eq(
        first.history().identity(),
        middle.history().identity()
    ));
    assert_eq!(receiver.invocation.snapshot().end, Some(End::Failure));
    if matches!(case, HistoryCase::StaleFinal | HistoryCase::Stop) {
        let expected: Failure = if case == HistoryCase::StaleFinal {
            original.reenable()?;
            Failure::SourcePolicy(SourcePolicyError::Stale)
        } else {
            let stop: StopHandle = StopHandle {
                scope: Arc::clone(&control.stop_scope),
            };
            assert_eq!(stop.request_stop()?, StopDisposition::Latched);
            Failure::Cancelled
        };
        history_cannot_continue(owner, control, expected);
        assert_eq!(owner.cookie_population()?, (1, 12));
        assert_eq!(work.snapshot(), (2, 2, 58));
    } else {
        original.wait_until_due(control.origin, false)?;
        finish_history(case, receiver, owner, first, &middle, work)?;
    }
    assert!(middle.history().receipt() == receipt);
    Ok(())
}

/// Check independent socket allocations, original authority identities and chronology.
/// # Panics
/// Fail on a foreign chart or association, reused socket or pre-commit capture.
fn assert_history_chain(
    first: &ManagedProtectedHistory,
    middle: &ManagedProtectedHistory,
    last: &ManagedProtectedHistory,
) {
    for prior in [first, middle] {
        assert!(prior.history().same_ke_association(last.history()));
        assert!(!Arc::ptr_eq(
            prior.history().identity(),
            last.history().identity()
        ));
        assert!(
            prior
                .configuration()
                .same_configuration(last.configuration())
        );
        assert!(Arc::ptr_eq(
            prior.history().run_context(),
            last.history().run_context()
        ));
        assert!(prior.history().committed_at() <= last.history().captures()[0].monotonic());
    }
}

/// Consume the third result once with the real binding, or retain both prior facts.
/// # Errors
/// Preserve genuine admission, terminal commit and receipt projection failures.
/// # Panics
/// Fail on incorrect chronology, work, identity or final publication.
fn finish_history(
    case: HistoryCase,
    receiver: &mut ActiveReceiver<'_, '_, '_>,
    owner: &mut AssociationOwner<'_>,
    first: &ManagedProtectedHistory,
    middle: &ManagedProtectedHistory,
    work: &ProtectedDatagramWork,
) -> Result<(), Failure> {
    let (edge, discarded): (Ordering, usize) = match case {
        HistoryCase::Archive(edge) => (edge, 0),
        HistoryCase::LastCredit => (Ordering::Greater, 1),
        HistoryCase::Exhausted => (Ordering::Greater, 2),
        _ => return Err(Failure::Control),
    };
    let control: &Control = receiver.control;
    let bound: BoundProtectedReceiver<'_, '_, '_, '_> = receiver.bind_association(owner)?;
    let boundary: Instant = middle.history().committed_at();
    let third: Result<crate::nts_ke_experiment::datagram::ProtectedCompletion<'_>, Failure> =
        history_final(owner, control, boundary, edge, discarded);
    let normal: Status = Status {
        phase: RequestPhase::Idle,
        attempts: 29,
        frames: 29,
        bytes: 130_652,
        available: 0,
        used: 3,
        uids: 3,
    };
    if edge == Ordering::Less || case == HistoryCase::Exhausted {
        if edge == Ordering::Less {
            assert_eq!(third.err(), Some(Failure::Datagram(DatagramError::Capture)));
            assert_eq!(work.snapshot(), (2, 2, 57));
            assert_eq!(
                owner.status(),
                Status {
                    phase: RequestPhase::Prepared,
                    frames: 30,
                    bytes: 130_792,
                    used: 2,
                    ..normal
                }
            );
        } else {
            assert_eq!(
                third.err(),
                Some(Failure::Datagram(DatagramError::Attempts))
            );
            assert_eq!(work.snapshot(), (3, 3, 0));
            assert_eq!(
                owner.status(),
                Status {
                    phase: RequestPhase::Pending,
                    frames: 28,
                    bytes: 130_512,
                    ..normal
                }
            );
        }
        assert!(owner.last_receipt() == Some(middle.history().receipt()));
        history_cannot_continue(owner, control, Failure::Ledger(LedgerError::Ticket));
        assert_eq!(receiver.invocation.snapshot().end, Some(End::Failure));
        return Ok(());
    }
    let InvocationCompletion::ManagedProtected(last) = bound.accept(third?.commit(owner)?)? else {
        return Err(Failure::Control);
    };
    assert_eq!(receiver.invocation.snapshot().end, Some(End::Completed));
    assert_eq!(control.cancel()?, CancelOutcome::AlreadyCommitted);
    assert_eq!(last.history().receipt().serial(), 3);
    assert!(owner.last_receipt() == Some(last.history().receipt()));
    assert_history_chain(first, middle, &last);
    assert!(Arc::ptr_eq(
        last.history().run_context(),
        receiver.invocation.run_context()
    ));
    assert!(last.history().committed_at() < control.expiry);
    assert_eq!(last.summary().cookies, 1);
    assert_eq!(last.summary().cookie_bytes, 12);
    assert_eq!(owner.cookie_population()?, (0, 0));
    history_cannot_continue(owner, control, Failure::Control);
    if case == HistoryCase::LastCredit {
        assert_eq!(work.snapshot(), (3, 3, 0));
        assert_eq!(
            owner.status(),
            Status {
                frames: 28,
                bytes: 130_512,
                ..normal
            }
        );
    } else {
        assert_eq!(work.snapshot(), (3, 3, 55));
        assert_eq!(owner.status(), normal);
    }
    Ok(())
}

/// Retain one association through terminal acceptance and challenge each live gate.
/// # Errors
/// Preserve any unanticipated admission, timing or driver refusal.
/// # Panics
/// Reject nonterminal effects after withdrawal or a terminal control.
#[test]
fn history_series_retains_three_original_commits() -> Result<(), Failure> {
    for case in [
        HistoryCase::Archive(Ordering::Greater),
        HistoryCase::StaleMiddle,
        HistoryCase::StaleFinal,
        HistoryCase::Stop,
        HistoryCase::Deny,
    ] {
        exercise_history(case)?;
    }
    Ok(())
}

/// Distinguish the last driver credit from the first unperformed receive.
/// # Errors
/// Preserve setup, timing and unexpected exchange failures.
/// # Panics
/// Detect a renewed allowance, a refunded datagram or a lost earlier receipt.
#[test]
fn history_series_charges_across_retirements() -> Result<(), Failure> {
    exercise_history(HistoryCase::LastCredit)?;
    exercise_history(HistoryCase::Exhausted)
}

/// An archive after acceptance can still precede commit by one tick.
/// # Errors
/// Preserve setup, timing and unexpected exchange failures.
/// # Panics
/// Reject a wrong causal floor or any premature adapter entry.
#[test]
fn history_series_preserves_the_second_commit_floor() -> Result<(), Failure> {
    for edge in [Ordering::Less, Ordering::Equal, Ordering::Greater] {
        exercise_history(HistoryCase::Archive(edge))?;
    }
    Ok(())
}

/// A real managed pair still cannot earn a third request.
/// # Errors
/// Preserve setup, timing and unexpected exchange failures.
/// # Panics
/// Fail on promotion or a replacement cookie effect after refusal.
#[test]
fn history_series_never_promotes_an_existing_pair() -> Result<(), Failure> {
    exercise_history(HistoryCase::Pair)
}

/// Pre-checkout failure consumes the only fresh start.
/// # Errors
/// Preserve setup, timing and unexpected exchange failures.
/// # Panics
/// Fail on a second initial entry, checkout, entropy or allowance reset.
#[test]
fn history_series_failed_initial_cannot_restart() -> Result<(), Failure> {
    exercise_history(HistoryCase::Setup)
}
