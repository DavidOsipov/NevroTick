// SPDX-License-Identifier: GPL-2.0-only
//! Source-issued KE controls through the actual worker and joined receiver.
//!
//! Public fixed component material establishes no TLS, certificate, exporter or
//! Windows-provider success. Protected controls use the closed datagram backend.

use std::cell::Cell;
use std::ffi::OsString;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::num::{NonZeroU32, NonZeroU64};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

use super::association::ledger::{RequestInput, RequestPhase, Status, Ticket};
use super::association::{AssociationCandidate, AssociationOwner};
use super::datagram::tests::{managed_component_exchange, managed_component_keys};
use super::datagram::{ProtectedCompletion, ReceivedCompletion};
use super::handoff::ManagedPreviewHistory;
use super::job::{
    Hooks, Observation, Operation, PreparedInvocation, SubmissionReservation, SubmitError,
    Termination, WorkerSlot,
};
use super::managed_preview::{
    SourceKePreviewFailure, SourceKePreviewReport, SourceProtectedProbeFailure,
    SourceProtectedProbeReport, protected_receipt, protected_report,
};
use super::process::{ProcessAdmission, ProcessClaim, ProviderScope};
use super::profile::{CertificateTimeProvenance, FullAuthenticationBracket, StrictProfile};
use super::recovery::{End, Invocation, Producer, Snapshot, Step, step_with};
use super::request::DirectionalKeys;
use super::response::fixtures;
use super::transport_fault::{TlsFailure, TlsIoStage, TransportIo};
use super::{
    Config, Control, Failed, Failure, PowerObserverCleanup, RunFailed, StopDisposition, StopHandle,
    Summary, output, run_observing, run_synchronously_with,
};
use crate::source_policy::{FixtureRequest, SourceBinding, fixture_control, fixture_send};
use crate::{
    CertificateCause, ExperimentalMeasurement, ExperimentalProfile, KePreviewTarget,
    KePreviewTargetError, ManagedProtectedReceipt, MeasurementRefusal, SoftwareClock,
    SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority, SourcePolicyError,
    SourcePolicyLimits, SourcePolicySnapshot, SourceScale, TlsCause,
};

/// Finite component observation only; it supplies no product operation deadline.
const WAIT: Duration = Duration::from_secs(2);

/// Shared UDP peer in the fixed component material.
const COMPONENT_UDP: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 123));

/// Configured neighbor with no outstanding request or retained endpoint slot.
const ALTERNATE_UDP: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 124));

/// Closed authenticated leap-claim sequences for one actual managed request.
#[derive(Clone, Copy)]
enum ProtectedLeapWarning {
    /// Accept LI=1 before equal-value source replacement clears the old declaration.
    Insertion,
    /// Reject LI=3 for the same request, accept LI=2, then replace the source scale.
    DeletionAfterUnsynchronized,
}

/// Select a fault in component work, never source identity or permission.
#[derive(Clone, Copy)]
enum Scenario {
    /// Complete under the genuine unchanged definition.
    Healthy,
    /// Return one bounded component observation at the actual establishment call.
    EstablishmentRefusal(Failed),
    /// Retain two distinct cookies while sealing only the original first cookie.
    TwoCookies,
    /// Replace the actual issued revision while entropy is outside all guards.
    ReplaceDuringEntropy,
    /// Replace after complete material preparation, before the real publisher.
    ReplaceBeforePublication,
    /// Replace after the successful commit, before worker publication and collection.
    ReplaceAfterCommit,
    /// Offer an otherwise valid endpoint outside the installed UDP set.
    OutsideEndpoint,
    /// Join an ordinary protected result under an unchanged source and membership.
    ProtectedHealthy,
    /// Replace a protected source just before the actual send.
    ProtectedBeforeSend,
    /// Replace a protected source after actual exchange retirement.
    ProtectedBeforeReplyCommit,
    /// Select equal-endpoint initial membership just before the actual send.
    ProtectedMembershipBeforeSend,
    /// Select equal-endpoint initial membership after actual exchange retirement.
    ProtectedMembershipBeforeReplyCommit,
    /// Replace a protected source after commit, before joined reconstruction.
    ProtectedAfterCommit,
    /// Retain distinct component authentication endpoints through source replacement and join.
    ProtectedAuthenticationBracket([Duration; 2]),
    /// Exercise distinct original placement endpoints through joined projection.
    ProtectedPlacementAfterCommit,
    /// Replace the committed smeared definition before the numerical receiver.
    ProtectedSmearedAfterCommit,
    /// Retain an authenticated nonzero peer leap claim through the same replacement.
    ProtectedLeapWarningAfterCommit(ProtectedLeapWarning),
}

impl Scenario {
    /// The original fixture retains a genuine Preview unless explicitly protected.
    const fn protected(self) -> bool {
        matches!(
            self,
            Self::ProtectedHealthy
                | Self::ProtectedBeforeSend
                | Self::ProtectedBeforeReplyCommit
                | Self::ProtectedMembershipBeforeSend
                | Self::ProtectedMembershipBeforeReplyCommit
                | Self::ProtectedAfterCommit
                | Self::ProtectedAuthenticationBracket(_)
                | Self::ProtectedPlacementAfterCommit
                | Self::ProtectedSmearedAfterCommit
                | Self::ProtectedLeapWarningAfterCommit(_)
        )
    }
}

/// Actual checked source owner and definition before preparation.
struct Issued {
    /// Non-clonable authority used by the same real configuration transaction.
    authority: SourcePolicyAuthority,
    /// Actual catalogue handle; it alone captures the managed Preview context.
    source: SourceHandle,
    /// Original immutable issuer snapshot, used only as historical expectation.
    configuration: SourceConfigurationSnapshot,
    /// Genuine checked TLS target reused by equal-value replacement.
    target: KePreviewTarget,
    /// Sole configured UDP endpoint; Preview must not create its endpoint slot.
    allowed: SocketAddr,
}

/// Admit literal loopback component inputs through the real checked issuers.
/// # Errors
/// Preserve source/configuration refusal or the bounded invalid-target category.
fn issued(scenario: Scenario) -> Result<Issued, Failure> {
    let limits: SourcePolicyLimits =
        SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_millis(4))
            .map_err(Failure::SourcePolicy)?;
    let mut authority: SourcePolicyAuthority =
        crate::source_policy::isolated_authority(limits).map_err(Failure::SourcePolicy)?;
    let source: SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
    let tls: SocketAddr = SocketAddr::from((Ipv4Addr::LOCALHOST, 4460));
    let target: KePreviewTarget = KePreviewTarget::new(tls, "Time.Example")
        .map_err(|_: KePreviewTargetError| Failure::Arguments)?;
    let allowed: SocketAddr = SocketAddr::from((
        Ipv4Addr::LOCALHOST,
        if matches!(scenario, Scenario::OutsideEndpoint) {
            124_u16
        } else {
            123_u16
        },
    ));
    let addresses: crate::SourceAddressSet =
        crate::SourceAddressSet::new(&[allowed]).map_err(Failure::SourcePolicy)?;
    let configuration: SourceConfigurationSnapshot = authority
        .install_ke_preview_configuration(&source, addresses, target.clone())
        .map_err(Failure::SourcePolicy)?;
    let declared_scale: Option<SourceScale> = match scenario {
        Scenario::ProtectedAfterCommit
        | Scenario::ProtectedPlacementAfterCommit
        | Scenario::ProtectedLeapWarningAfterCommit(_) => Some(SourceScale::UnsmearedUtc),
        Scenario::ProtectedSmearedAfterCommit => Some(SourceScale::Smeared),
        _ => None,
    };
    let configuration: SourceConfigurationSnapshot = match declared_scale {
        Some(scale) => authority
            .replace_source_scale(&configuration, scale)
            .map_err(Failure::SourcePolicy)?,
        None => configuration,
    };
    Ok(Issued {
        authority,
        source,
        configuration,
        target,
        allowed,
    })
}

impl Issued {
    /// Capture a checked KE input for the actual issued revision.
    ///
    /// # Errors
    /// Preserve the real source owner refusal.
    fn transport_config(&self) -> Result<Config, Failure> {
        self.authority
            .authorize_protected_ke(&self.configuration)
            .map(Config::from_managed_protected)
            .map_err(Failure::SourcePolicy)
    }

    /// Replace the actual definition while retaining the TLS and UDP values.
    ///
    /// # Errors
    /// Preserve real policy failure during replacement.
    /// # Panics
    /// Fail if the issuer did not create a distinct same-values revision.
    fn replace_transport_definition(&mut self) -> Result<(), Failure> {
        let replacement: SourceConfigurationSnapshot = self
            .authority
            .replace_ke_preview_configuration(
                &self.configuration,
                self.configuration.addresses().clone(),
                self.target.clone(),
            )
            .map_err(Failure::SourcePolicy)?;
        assert_eq!(replacement.addresses().len(), 1);
        assert!(replacement.addresses().allows(self.allowed));
        assert!(!replacement.same_configuration(&self.configuration));
        self.configuration = replacement;
        Ok(())
    }
}

/// Refuse an obsolete configuration before the connect adapter sees its peer.
///
/// # Errors
/// Preserve real fixture issuance and any rejected healthy connect.
/// # Panics
/// Fail if an equal-target replacement reaches connect or masks prior cancellation.
#[test]
fn managed_ke_transport_refuses_replaced_definition_before_connect() -> Result<(), Failure> {
    let mut fixture: Issued = issued(Scenario::Healthy)?;
    let original: Config = fixture.transport_config()?;
    fixture.replace_transport_definition()?;

    let control: Control = Control::new(Instant::now())?;
    let mut stale: TransportIo<'_> = TransportIo::new(&original, &control);
    let calls: Cell<usize> = Cell::new(0);
    let refused: Result<(), Failure> = stale.connect(|_: SocketAddr, _: Duration| {
        calls.set(calls.get() + 1);
        Ok(())
    });
    assert_eq!(
        refused,
        Err(Failure::SourcePolicy(
            SourcePolicyError::ConfigurationChanged
        ))
    );
    assert_eq!(calls.get(), 0);

    let cancellation: super::CancelOutcome = control.cancel()?;
    assert_eq!(cancellation, super::CancelOutcome::Cancelled);
    let mut stopped: TransportIo<'_> = TransportIo::new(&original, &control);
    assert_eq!(
        stopped.connect(|_: SocketAddr, _: Duration| {
            calls.set(calls.get() + 1);
            Ok(())
        }),
        Err(Failure::Cancelled)
    );
    assert_eq!(calls.get(), 0);

    let expired_origin: Instant = Instant::now()
        .checked_sub(super::HANDSHAKE_TIME)
        .ok_or(Failure::Deadline)?;
    let expired: Control = Control::new(expired_origin)?;
    let mut late: TransportIo<'_> = TransportIo::new(&original, &expired);
    assert_eq!(
        late.connect(|_: SocketAddr, _: Duration| {
            calls.set(calls.get() + 1);
            Ok(())
        }),
        Err(Failure::Deadline)
    );
    assert_eq!(calls.get(), 0);

    let current: Config = fixture.transport_config()?;
    let next: Control = Control::new(Instant::now())?;
    let mut authorized: TransportIo<'_> = TransportIo::new(&current, &next);
    let peer: SocketAddr = authorized.connect(|peer: SocketAddr, timeout: Duration| {
        assert!(!timeout.is_zero());
        calls.set(calls.get() + 1);
        Ok(peer)
    })?;
    assert_eq!(peer, fixture.target.peer());
    assert_eq!(calls.get(), 1);
    Ok(())
}

/// Observe exactly one destruction of a successfully returned adapter object.
struct ConnectedWitness<'a> {
    /// The test's independent destruction count.
    drops: &'a Cell<usize>,
}

impl Drop for ConnectedWitness<'_> {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

/// Retire an owned connect result if its original source changes in flight.
///
/// # Errors
/// Preserve real fixture issuance and any unexpected replacement failure.
/// # Panics
/// Fail if the stale connection escapes, is leaked or is retired more than once.
#[test]
fn managed_ke_transport_drops_owned_connect_on_revision_cutover() -> Result<(), Failure> {
    let mut fixture: Issued = issued(Scenario::Healthy)?;
    let config: Config = fixture.transport_config()?;
    let control: Control = Control::new(Instant::now())?;
    let mut transport: TransportIo<'_> = TransportIo::new(&config, &control);
    let drops: Cell<usize> = Cell::new(0);
    let replacement: Cell<Option<Result<(), Failure>>> = Cell::new(None);
    let connected: Result<ConnectedWitness<'_>, Failure> =
        transport.connect(|peer: SocketAddr, timeout: Duration| {
            assert_eq!(peer, fixture.target.peer());
            assert!(!timeout.is_zero() && timeout <= super::HANDSHAKE_TIME);
            replacement.set(Some(fixture.replace_transport_definition()));
            Ok(ConnectedWitness { drops: &drops })
        });
    replacement.get().ok_or(Failure::Control)??;
    assert!(matches!(
        &connected,
        Err(Failure::SourcePolicy(
            SourcePolicyError::ConfigurationChanged
        ))
    ));
    assert_eq!(
        drops.get(),
        1,
        "post-connect refusal retired the returned object"
    );
    drop(connected);
    assert_eq!(drops.get(), 1);
    Ok(())
}

/// Place a same-values replacement relative to one shared transport transfer.
#[derive(Clone, Copy)]
enum TransportReplacement {
    /// The timeout adapter returns after the source changes.
    Timeout,
    /// The I/O adapter returns after the source changes.
    Operation,
    /// Preserve an ordinary complete transfer.
    None,
}

/// Follow the real transport checkpoints on each side of an admitted adapter call.
///
/// # Errors
/// Preserve real source admission or an unexpected native/checkpoint refusal.
/// # Panics
/// Fail on a stale issued revision, an extra effect or a lost healthy result.
#[test]
fn managed_ke_transport_rechecks_revision_after_each_adapter_return() -> Result<(), Failure> {
    for (replacement, expected_calls) in [
        (TransportReplacement::Timeout, 0_usize),
        (TransportReplacement::Operation, 1),
        (TransportReplacement::None, 1),
    ] {
        let mut fixture: Issued = issued(Scenario::Healthy)?;
        let config: Config = fixture.transport_config()?;
        let control: Control = Control::new(Instant::now())?;
        let mut transport: TransportIo<'_> = TransportIo::new(&config, &control);
        transport.begin_exchange();
        let replacement_result: Cell<Option<Result<(), Failure>>> = Cell::new(None);
        let timeout_calls: Cell<usize> = Cell::new(0);
        let operation_calls: Cell<usize> = Cell::new(0);
        let result: io::Result<usize> = transport.transfer(
            &mut fixture,
            |fixture: &mut Issued, timeout: Duration| {
                assert!(!timeout.is_zero());
                timeout_calls.set(timeout_calls.get() + 1);
                if matches!(replacement, TransportReplacement::Timeout) {
                    replacement_result.set(Some(fixture.replace_transport_definition()));
                }
                Ok(())
            },
            |fixture: &mut Issued| {
                operation_calls.set(operation_calls.get() + 1);
                if matches!(replacement, TransportReplacement::Operation) {
                    replacement_result.set(Some(fixture.replace_transport_definition()));
                }
                Ok(7_usize)
            },
        );
        let expected: Result<usize, Failure> = if let Some(changed) = replacement_result.get() {
            changed?;
            Err(Failure::SourcePolicy(
                SourcePolicyError::ConfigurationChanged,
            ))
        } else {
            assert!(matches!(replacement, TransportReplacement::None));
            Ok(7_usize)
        };
        assert_eq!(
            transport.resolve(
                result.map_err(|error: io::Error| Failure::Request(error.kind())),
                Failure::Request
            ),
            expected
        );
        assert_eq!(timeout_calls.get(), 1);
        assert_eq!(operation_calls.get(), expected_calls);
        if let Err(stale) = expected {
            let refused: io::Result<()> = transport.transfer(
                &mut fixture,
                |_: &mut Issued, _: Duration| {
                    timeout_calls.set(timeout_calls.get() + 1);
                    Ok(())
                },
                |_: &mut Issued| {
                    operation_calls.set(operation_calls.get() + 1);
                    Ok(())
                },
            );
            assert_eq!(
                refused.err().map(|error: io::Error| error.kind()),
                Some(io::ErrorKind::Other)
            );
            assert_eq!(transport.current(Failure::Shutdown), Err(stale));
            assert_eq!(timeout_calls.get(), 1);
            assert_eq!(operation_calls.get(), expected_calls);
        } else {
            fixture.replace_transport_definition()?;
            assert_eq!(
                transport.current(Failure::Response),
                Err(Failure::SourcePolicy(
                    SourcePolicyError::ConfigurationChanged
                ))
            );
            assert_eq!(operation_calls.get(), 1);
        }
    }
    Ok(())
}

/// Exchange work retains its original longer cutoff after the handshake window.
/// # Errors
/// Preserve fixture/source admission and any unexpected transfer refusal.
/// # Panics
/// Fail if the old handshake cutoff survives the phase transition or the
/// exchange timeout is refreshed relative to the original invocation.
#[test]
fn managed_ke_transport_exchange_uses_original_later_cutoff() -> Result<(), Failure> {
    let fixture: Issued = issued(Scenario::Healthy)?;
    let config: Config = fixture.transport_config()?;
    let origin: Instant = Instant::now()
        .checked_sub(super::HANDSHAKE_TIME)
        .ok_or(Failure::Deadline)?;
    let control: Control = Control::new(origin)?;
    let mut handshake: TransportIo<'_> = TransportIo::new(&config, &control);
    assert_eq!(
        handshake.current(Failure::Handshake),
        Err(Failure::Deadline)
    );

    let mut exchange: TransportIo<'_> = TransportIo::new(&config, &control);
    exchange.begin_exchange();
    let limit: Duration = control.expiry.saturating_duration_since(Instant::now());
    let mut configured: Option<Duration> = None;
    let received: io::Result<u8> = exchange.transfer(
        &mut configured,
        |observed: &mut Option<Duration>, timeout: Duration| {
            *observed = Some(timeout);
            Ok(())
        },
        |observed: &mut Option<Duration>| {
            assert!(observed.is_some_and(|value: Duration| !value.is_zero() && value <= limit));
            Ok(7)
        },
    );
    assert_eq!(received.map_err(|error: io::Error| error.kind()), Ok(7));
    Ok(())
}

/// Deadline and Stop keep their initial adapter categories and block later I/O.
/// # Errors
/// Preserve admitted fixture, source or cancellation failures.
/// # Panics
/// Fail if the checker loses the first I/O category or enters either adapter.
#[test]
fn managed_ke_transport_refusal_keeps_initial_io_category() -> Result<(), Failure> {
    let fixture: Issued = issued(Scenario::Healthy)?;
    let config: Config = fixture.transport_config()?;
    let expired_origin: Instant = Instant::now()
        .checked_sub(super::HANDSHAKE_TIME)
        .ok_or(Failure::Deadline)?;
    let stopped: Control = Control::new(Instant::now())?;
    assert_eq!(stopped.cancel()?, super::CancelOutcome::Cancelled);
    for (control, cause, kind) in [
        (
            Control::new(expired_origin)?,
            Failure::Deadline,
            io::ErrorKind::TimedOut,
        ),
        (stopped, Failure::Cancelled, io::ErrorKind::Interrupted),
    ] {
        let mut owner: TransportIo<'_> = TransportIo::new(&config, &control);
        let mut seen: u8 = 0;
        let attempt = |transport: &mut TransportIo<'_>, count: &mut u8| {
            transport
                .transfer(
                    count,
                    |called: &mut u8, _: Duration| {
                        *called += 1;
                        Ok(())
                    },
                    |called: &mut u8| {
                        *called += 1;
                        Ok(())
                    },
                )
                .map_err(|error: io::Error| error.kind())
        };
        assert_eq!(attempt(&mut owner, &mut seen), Err(kind));
        assert_eq!(attempt(&mut owner, &mut seen), Err(io::ErrorKind::Other));
        assert_eq!(owner.current(Failure::Response), Err(cause));
        assert_eq!(seen, 0);
    }
    Ok(())
}

/// A later revision change leaves the independently latched native error primary.
///
/// # Errors
/// Preserve real source issuance, original Control or replacement errors.
/// # Panics
/// Fail if later stale context rewrites the earlier native refusal.
#[test]
fn managed_ke_transport_preserves_first_native_failure_after_replacement() -> Result<(), Failure> {
    let mut fixture: Issued = issued(Scenario::Healthy)?;
    let config: Config = fixture.transport_config()?;
    let control: Control = Control::new(Instant::now())?;
    let mut transport: TransportIo<'_> = TransportIo::new(&config, &control);
    let operation_calls: Cell<usize> = Cell::new(0);
    let changed: Cell<Option<Result<(), Failure>>> = Cell::new(None);
    let result: io::Result<()> = transport.transfer(
        &mut fixture,
        |_: &mut Issued, _: Duration| Ok(()),
        |fixture: &mut Issued| {
            operation_calls.set(operation_calls.get() + 1);
            changed.set(Some(fixture.replace_transport_definition()));
            Err(io::ErrorKind::BrokenPipe.into())
        },
    );
    changed.get().ok_or(Failure::Control)??;
    assert_eq!(
        result.err().map(|error: io::Error| error.kind()),
        Some(io::ErrorKind::BrokenPipe)
    );
    assert_eq!(
        transport.current(Failure::Request),
        Err(Failure::Request(io::ErrorKind::BrokenPipe))
    );
    assert_eq!(operation_calls.get(), 1);
    Ok(())
}

/// One actual component producer; every context still comes from the issuer.
struct PreviewProducer {
    /// Real authority moved to the worker for the entropy-boundary replacement.
    authority: SourcePolicyAuthority,
    /// Actual initial revision against which replacement is conditional.
    configuration: SourceConfigurationSnapshot,
    /// Checked original target; no caller-selected TLS override enters Config.
    target: KePreviewTarget,
    /// Explicit test action, with no authority-bearing data.
    scenario: Scenario,
    /// Observer's original Stop capability, delivered before the final packet commit.
    stop_before_commit: Option<StopHandle>,
    /// Genuine newer snapshot returned by the actual replacement transaction.
    replacement: Option<SourceConfigurationSnapshot>,
    /// Original capture coordinates observed before any joined projection.
    original_captures: Option<[SoftwareClock; 3]>,
    /// Actual establishment/entropy/protected-operation/jitter entries.
    calls: [usize; 4],
}

impl PreviewProducer {
    /// Replace the actual definition with equal target/address values once.
    /// # Errors
    /// Preserve genuine stale/foreign, contention or exhaustion refusal.
    /// # Panics
    /// Reject an issuer that fails to advance the genuine configuration identity.
    fn replace_definition(&mut self) -> Result<(), Failure> {
        let newer: SourceConfigurationSnapshot = self
            .authority
            .replace_ke_preview_configuration(
                &self.configuration,
                self.configuration.addresses().clone(),
                self.target.clone(),
            )
            .map_err(Failure::SourcePolicy)?;
        assert!(!newer.same_configuration(&self.configuration));
        self.replacement = Some(newer);
        Ok(())
    }

    /// Select the installed singleton as the first round membership.
    /// # Panics
    /// Refuse fixture setup failure before it can masquerade as the worker's refusal.
    fn select_membership(&mut self) {
        let selection: Result<(), SourcePolicyError> =
            self.authority.select_initial_round_membership(
                &self.configuration,
                self.configuration.addresses().clone(),
            );
        assert_eq!(selection, Ok(()));
    }
}

impl Producer for PreviewProducer {
    fn establish<'tx>(
        &mut self,
        config: &'tx Config,
        control: &'tx Control,
        provider: &'tx ProviderScope<'tx>,
    ) -> Result<AssociationOwner<'tx>, Failed> {
        self.calls[0] += 1;
        assert_eq!(config.peer, self.target.peer());
        assert_eq!(config.identity, self.target.identity());
        if let Scenario::EstablishmentRefusal(failure) = self.scenario {
            return Err(failure);
        }
        let candidate: AssociationCandidate<'tx> =
            component_candidate(config, control, provider, COMPONENT_UDP, self.scenario)
                .map_err(Failed::from)?;
        if matches!(self.scenario, Scenario::ReplaceBeforePublication) {
            self.replace_definition().map_err(Failed::from)?;
        }
        AssociationOwner::receive(config, control, provider, candidate).map_err(Failed::from)
    }

    fn exchange<'tx>(
        &mut self,
        association: &mut AssociationOwner<'tx>,
        control: &'tx Control,
    ) -> Result<ProtectedCompletion<'tx>, Failure> {
        self.calls[2] += 1;
        if !self.scenario.protected() {
            return Err(Failure::Control);
        }
        let (preceding, reply): (Option<&'static [u8]>, &'static [u8]) = match self.scenario {
            Scenario::ProtectedLeapWarningAfterCommit(ProtectedLeapWarning::Insertion) => {
                (None, fixtures::LEAP_ANNOUNCED_REPLY)
            }
            Scenario::ProtectedLeapWarningAfterCommit(
                ProtectedLeapWarning::DeletionAfterUnsynchronized,
            ) => (
                Some(fixtures::UNSYNCHRONIZED),
                fixtures::LEAP_DELETION_REPLY,
            ),
            Scenario::ProtectedPlacementAfterCommit => (None, fixtures::ZERO_TIMESTAMPS),
            _ => (None, fixtures::HEALTHY),
        };
        let pre_send: Option<[Instant; 2]> =
            if matches!(self.scenario, Scenario::ProtectedPlacementAfterCommit) {
                let origin: Instant = control.origin;
                let latest: Instant = origin
                    .checked_add(Duration::from_millis(1))
                    .ok_or(Failure::Control)?;
                Some([origin, latest])
            } else {
                None
            };
        let exchange: Result<(ProtectedCompletion<'tx>, [SoftwareClock; 3]), Failure> =
            managed_component_exchange(association, control, preceding, reply, pre_send, || {
                match self.scenario {
                    Scenario::ProtectedBeforeSend => self.replace_definition()?,
                    Scenario::ProtectedMembershipBeforeSend => self.select_membership(),
                    _ => {}
                }
                Ok(())
            });
        if matches!(self.scenario, Scenario::ProtectedMembershipBeforeSend) && exchange.is_err() {
            let status: Status = association.status();
            assert_eq!(status.phase, RequestPhase::Prepared);
            assert_eq!(
                (status.attempts, status.frames, status.bytes),
                (31, 32, 131_072)
            );
            assert_eq!((status.used, status.uids), (0, 1));
        }
        let (completion, captures): (ProtectedCompletion<'tx>, [SoftwareClock; 3]) = exchange?;
        self.original_captures = Some(captures);
        assert_eq!(association.cookie_population()?, (0, 0));
        if preceding.is_some() {
            assert_eq!(
                association.status(),
                Status {
                    phase: RequestPhase::Idle,
                    attempts: 31,
                    frames: 30,
                    bytes: 130_792, // Both complete 140-byte replies consume work.
                    available: 0,
                    used: 1,
                    uids: 1,
                }
            );
        }
        if matches!(self.scenario, Scenario::ProtectedBeforeReplyCommit) {
            self.replacement = Some(
                self.authority
                    .replace_source_scale(&self.configuration, SourceScale::Smeared)
                    .map_err(Failure::SourcePolicy)?,
            );
        }
        if matches!(
            self.scenario,
            Scenario::ProtectedMembershipBeforeReplyCommit
        ) {
            let status: Status = association.status();
            assert_eq!(status.phase, RequestPhase::Idle);
            assert_eq!(
                (status.attempts, status.frames, status.bytes),
                (31, 31, 130_932)
            );
            assert_eq!((status.used, status.uids), (1, 1));
            self.select_membership();
        }
        if let Some(stop) = self.stop_before_commit.take() {
            assert_eq!(stop.request_stop(), Ok(StopDisposition::Latched));
        }
        Ok(completion)
    }

    fn preview_entropy(&mut self, output: &mut [u8; 48]) -> Result<(), Failure> {
        self.calls[1] += 1;
        if matches!(self.scenario, Scenario::ReplaceDuringEntropy) {
            self.replace_definition()?;
        }
        if let Some(stop) = self.stop_before_commit.take() {
            assert_eq!(stop.request_stop(), Ok(StopDisposition::Latched));
        }
        output.fill(0x42_u8);
        Ok(())
    }

    fn jitter(&mut self, _upper: Duration) -> Result<Duration, Failure> {
        self.calls[3] += 1;
        Err(Failure::Control)
    }
}

/// Supply fixed public component material to the same actual receiving constructor.
/// The candidate claims no TLS or exporter qualification and retains all real owners.
/// # Errors
/// Refuse unrepresentable component times or a bracket outside the handshake window.
fn component_candidate<'a>(
    config: &'a Config,
    control: &'a Control,
    provider: &'a ProviderScope<'a>,
    udp: SocketAddr,
    scenario: Scenario,
) -> Result<AssociationCandidate<'a>, Failure> {
    let profile: StrictProfile = match scenario {
        Scenario::ProtectedAuthenticationBracket([start, completion]) => {
            let started_at: Instant = control.origin.checked_add(start).ok_or(Failure::Control)?;
            let completed_by: Instant = control
                .origin
                .checked_add(completion)
                .ok_or(Failure::Control)?;
            let bracket: FullAuthenticationBracket = FullAuthenticationBracket::within(
                started_at,
                completed_by,
                control.origin,
                control.handshake_deadline,
            )
            .ok_or(Failure::Control)?;
            StrictProfile::component_with_authentication_bracket(bracket)
        }
        _ if scenario.protected()
            || matches!(&config.mode, super::ExchangeMode::ManagedProtected(_)) =>
        {
            let bracket: FullAuthenticationBracket = FullAuthenticationBracket::within(
                control.origin,
                control.origin,
                control.origin,
                control.handshake_deadline,
            )
            .ok_or(Failure::Control)?;
            StrictProfile::component_with_authentication_bracket(bracket)
        }
        _ => StrictProfile::component(),
    };
    let keys: DirectionalKeys = if matches!(&config.mode, super::ExchangeMode::ManagedProtected(_))
    {
        managed_component_keys()
    } else {
        DirectionalKeys::new(Zeroizing::new([0x11_u8; 32]), Zeroizing::new([0x22_u8; 32]))
    };
    let cookies: Vec<Zeroizing<Vec<u8>>> = if matches!(scenario, Scenario::TwoCookies) {
        vec![
            Zeroizing::new(vec![0xa5_u8; 12]),
            Zeroizing::new(vec![0xb6_u8; 16]),
        ]
    } else {
        vec![Zeroizing::new(vec![0xa5_u8; 12])]
    };
    Ok(AssociationCandidate::new(
        config, control, provider, udp, profile, keys, cookies,
    ))
}

/// Publish one genuine component owner for direct guarded-entry controls.
/// # Errors
/// Preserve actual control/provider/publication and exercised consumer refusals.
fn with_owner(
    config: &Config,
    udp: SocketAddr,
    exercise: impl FnOnce(&mut AssociationOwner<'_>, &Control) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let control: Control = Control::new(Instant::now())?;
    let admission: ProcessAdmission = ProcessAdmission::new();
    let claim: ProcessClaim<'_> = admission.claim()?;
    let provider: ProviderScope<'_> = ProviderScope::component(claim);
    let candidate: AssociationCandidate<'_> =
        component_candidate(config, &control, &provider, udp, Scenario::Healthy)?;
    let mut owner: AssociationOwner<'_> =
        AssociationOwner::receive(config, &control, &provider, candidate)?;
    exercise(&mut owner, &control)
}

/// Legal input neighbors cover both direct protected reservation representations.
/// # Errors
/// Preserve maintained timestamp decoding or the checked nonzero wire-token refusal.
fn protected_inputs() -> Result<[RequestInput; 2], Failure> {
    let header: ntp_wire::RawHeader =
        ntp_wire::decode_fixed_header(&[0_u8; 48]).map_err(|_| Failure::Control)?;
    let wire: NonZeroU64 = NonZeroU64::new(0x1122_3344_5566_7788).ok_or(Failure::Control)?;
    Ok([
        RequestInput::Observed,
        RequestInput::Packet {
            wire,
            local_t1: header.transmit_timestamp(),
        },
    ])
}

/// Both diagnostic modes retain their existing legal adapter/ledger entries.
/// # Errors
/// Preserve actual admission, publication, adapter context and reservation refusal.
/// # Panics
/// Reject a blanket mode refusal or incorrect original protected checkout accounting.
fn assert_protected_neighbor(config: &Config) -> Result<(), Failure> {
    let inputs: [RequestInput; 2] = protected_inputs()?;
    for input in inputs {
        with_owner(
            config,
            COMPONENT_UDP,
            |owner: &mut AssociationOwner<'_>, control: &Control| {
                let before: Status = owner.status();
                let expected: SocketAddr = SocketAddr::from((Ipv4Addr::LOCALHOST, 123));
                assert_eq!(owner.check_context(control)?, expected);
                assert_eq!(owner.status(), before);
                let _ticket: Ticket<'_> = owner.reserve(input)?;
                let after: Status = owner.status();
                assert_eq!(after.phase, RequestPhase::Reserved);
                assert_eq!(
                    (
                        after.attempts,
                        after.frames,
                        after.bytes,
                        after.available,
                        after.used,
                        after.uids
                    ),
                    (31, 32, 131_072, 0, 0, 0)
                );
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Post-step observations sent before the real worker records and retires its result.
struct Work {
    /// Original immutable invocation coordinates and initially unspent counts.
    before: Snapshot,
    /// The same invocation after its one actual transaction.
    after: Snapshot,
    /// Original complete failure retained by the invocation, if any.
    last_failure: Option<Failed>,
    /// Direct adapter observation before the worker transfers the operation history.
    original_captures: Option<[SoftwareClock; 3]>,
    /// Actual producer entry counts, including forbidden UDP/jitter controls.
    calls: [usize; 4],
    /// Actual replacement result, never a fabricated revision label.
    replacement: Option<SourceConfigurationSnapshot>,
    /// Weak observation of this actual component provider's destruction.
    provider_lifetime: Weak<()>,
}

/// Use the existing component provider without invoking Windows/CNG effects.
/// # Errors
/// This factory is infallible but retains the real worker's fallible signature.
#[expect(
    clippy::unnecessary_wraps,
    reason = "The actual worker accepts its existing fallible provider-factory type."
)]
fn component_provider(claim: ProcessClaim<'_>) -> Result<ProviderScope<'_>, Failure> {
    Ok(ProviderScope::component(claim))
}

/// Execute the production invocation/association/sealing machinery on the real worker.
/// # Errors
/// Preserve genuine primary/cleanup results; observation failure is a fixture refusal.
/// # Panics
/// Reject a reopened terminal invocation or changed original work accounting.
fn component_operation<'scope>(
    config: &'scope Config,
    provider: &'scope ProviderScope<'scope>,
    mut control: Control,
    mut producer: PreviewProducer,
    observed: &SyncSender<Work>,
) -> Operation {
    if matches!(producer.scenario, Scenario::ProtectedPlacementAfterCommit) {
        control.publication_read = Some(control.origin);
    }
    let mut invocation: Invocation<'scope> =
        Invocation::one_shot(config, provider, control).map_err(Failed::from)?;
    let before: Snapshot = invocation.snapshot();
    let provider_lifetime: Weak<()> = provider.retirement_witness();
    let outcome: Result<Step, Failed> = step_with(&mut invocation, &mut producer);
    if matches!(&outcome, Ok(Step::Complete(_))) {
        match producer.scenario {
            Scenario::ProtectedSmearedAfterCommit => {
                producer.replacement = Some(
                    producer
                        .authority
                        .replace_source_scale(&producer.configuration, SourceScale::UnsmearedUtc)
                        .map_err(Failure::SourcePolicy)?,
                );
            }
            Scenario::ProtectedLeapWarningAfterCommit(
                ProtectedLeapWarning::DeletionAfterUnsynchronized,
            ) => {
                producer.replacement = Some(
                    producer
                        .authority
                        .replace_source_scale(&producer.configuration, SourceScale::Smeared)
                        .map_err(Failure::SourcePolicy)?,
                );
            }
            Scenario::ReplaceAfterCommit
            | Scenario::ProtectedAfterCommit
            | Scenario::ProtectedAuthenticationBracket(_)
            | Scenario::ProtectedPlacementAfterCommit
            | Scenario::ProtectedLeapWarningAfterCommit(ProtectedLeapWarning::Insertion) => {
                producer.replace_definition()?;
            }
            _ => {}
        }
    }
    let after: Snapshot = invocation.snapshot();
    let last_failure: Option<Failed> = invocation.last_failure().copied();
    let terminal: End = after.end.ok_or_else(|| Failed::from(Failure::Control))?;
    let closed: Result<Step, Failed> = step_with(&mut invocation, &mut producer);
    assert!(matches!(closed, Ok(Step::Closed(end)) if end == terminal));
    assert_eq!(invocation.snapshot(), after);
    drop(invocation);
    let operation: Operation = match outcome {
        Ok(Step::Complete(completion)) => Ok(completion),
        Err(failure) => Err(failure),
        Ok(Step::Closed(_) | Step::Deferred(_)) => Err(Failed::from(Failure::Control)),
    };
    let work: Work = Work {
        before,
        after,
        last_failure,
        original_captures: producer.original_captures,
        calls: producer.calls,
        replacement: producer.replacement,
        provider_lifetime,
    };
    observed
        .try_send(work)
        .map_err(|_: TrySendError<Work>| Failed::from(Failure::Control))?;
    operation
}

/// Joined result coupled to independent original-context expectations.
struct Run {
    /// Actual joined receiver result including a possible abnormal termination.
    outcome: Result<ReceivedCompletion, RunFailed>,
    /// Actual completed invocation observations and returned issuer.
    work: Work,
    /// Original source handle permits read-only state checks after real retirement.
    source: SourceHandle,
    /// Original configuration is historical expectation, never fresh permission.
    expected: SourceConfigurationSnapshot,
}

/// Drain unexpected real work before failing a facade-custody assertion.
/// # Errors
/// Preserve unavailable actual collection; never infer completion from observation.
fn drain(slot: &'static WorkerSlot, observation: Observation) -> Result<(), Failure> {
    match observation {
        Observation::Running(_) => {
            slot.collect().map_err(|_| Failure::Control)?;
            drop(slot.take_fixture_result().map_err(|_| Failure::Control)?);
        }
        Observation::Joined => drop(slot.take_fixture_result().map_err(|_| Failure::Control)?),
        Observation::Taken | Observation::Unused | Observation::NotSubmitted(_) => {}
        Observation::Busy | Observation::Joining | Observation::Control | Observation::TimedOut => {
            return Err(Failure::Control);
        }
    }
    Ok(())
}

/// Run one source-issued configuration through the real synchronous facade and slot.
/// # Errors
/// Preserve typed source failure, actual worker/observation refusal and bounded diagnostics.
/// # Panics
/// Reject unjoined custody, retained provider/Config, endpoint-slot creation or work reset.
fn run(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    scenario: Scenario,
) -> Result<Run, Failure> {
    run_with_hooks(slot, admission, scenario, Hooks::none(), None)
}

/// Project a genuine joined component receipt for independent accessor controls.
/// # Errors
/// Preserve worker failure or refuse a missing protected receipt.
pub(super) fn component_protected_receipt(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
) -> Result<ManagedProtectedReceipt, Failure> {
    let run: Run = run(slot, admission, Scenario::ProtectedPlacementAfterCommit)?;
    let joined: ReceivedCompletion = run
        .outcome
        .map_err(|failure: RunFailed| operation_primary(&failure))?;
    protected_receipt(&joined).ok_or(Failure::Control)
}

/// A missing, foreign or unfinished handshake cannot publish a managed association.
/// The same original Control must still permit a checked neighbor and actual send.
/// # Errors
/// Preserve the real source, provider, association and closed-adapter refusals.
/// # Panics
/// Fail if refusal creates a source endpoint, changes phase or hides a valid send.
#[test]
fn managed_protected_requires_original_authentication_before_publication() -> Result<(), Failure> {
    for delay in [Duration::ZERO, Duration::from_nanos(1)] {
        check_managed_publication_retry(delay)?;
    }
    let fixture: Issued = issued(Scenario::ProtectedHealthy)?;
    let config: Config = fixture.transport_config()?;
    let control: Control = Control::new(Instant::now())?;
    let admission: ProcessAdmission = ProcessAdmission::new();
    let claim: ProcessClaim<'_> = admission.claim()?;
    let provider: ProviderScope<'_> = ProviderScope::component(claim);
    let missing: AssociationCandidate<'_> = AssociationCandidate::new(
        &config,
        &control,
        &provider,
        fixture.allowed,
        StrictProfile::component(),
        managed_component_keys(),
        vec![Zeroizing::new(vec![0xa5_u8; 12])],
    );
    assert!(matches!(
        AssociationOwner::receive(&config, &control, &provider, missing),
        Err(Failure::TlsProfile)
    ));
    let foreign_origin: Instant = control
        .origin
        .checked_sub(Duration::from_secs(1))
        .ok_or(Failure::Control)?;
    let foreign: FullAuthenticationBracket = FullAuthenticationBracket::within(
        foreign_origin,
        foreign_origin,
        foreign_origin,
        control.origin,
    )
    .ok_or(Failure::Control)?;
    let wrong_window: AssociationCandidate<'_> = AssociationCandidate::new(
        &config,
        &control,
        &provider,
        fixture.allowed,
        StrictProfile::component_with_authentication_bracket(foreign),
        managed_component_keys(),
        vec![Zeroizing::new(vec![0xa5_u8; 12])],
    );
    assert!(matches!(
        AssociationOwner::receive(&config, &control, &provider, wrong_window),
        Err(Failure::TlsProfile)
    ));
    assert!(matches!(
        *control.phase.lock().map_err(|_| Failure::Control)?,
        super::Phase::Open
    ));
    assert!(matches!(
        fixture.source.policy_snapshot(fixture.allowed),
        Err(SourcePolicyError::UnknownEndpoint)
    ));

    let valid: AssociationCandidate<'_> = component_candidate(
        &config,
        &control,
        &provider,
        fixture.allowed,
        Scenario::ProtectedHealthy,
    )?;
    let mut owner: AssociationOwner<'_> =
        AssociationOwner::receive(&config, &control, &provider, valid)?;
    let (_completed, _captures): (ProtectedCompletion<'_>, [SoftwareClock; 3]) =
        managed_component_exchange(&mut owner, &control, None, fixtures::HEALTHY, None, || {
            Ok(())
        })?;
    Ok(())
}

/// Read one tick before completion, then retry on the same unspent control
/// at completion or one tick later. Use a fresh source for each sequence.
/// # Errors
/// Propagate setup, time arithmetic, admission and component exchange failures.
/// # Panics
/// Reject any premature phase transition or endpoint binding, or a missing
/// binding after the retry. No live transport or certificate is used.
fn check_managed_publication_retry(delay: Duration) -> Result<(), Failure> {
    let fixture: Issued = issued(Scenario::ProtectedHealthy)?;
    let config: Config = fixture.transport_config()?;
    let origin: Instant = Instant::now()
        .checked_sub(Duration::from_millis(4))
        .ok_or(Failure::Control)?;
    let mut control: Control = Control::new(origin)?;
    let start: Duration = Duration::from_millis(1);
    let end: Duration = Duration::from_millis(2);
    let completion: Instant = origin.checked_add(end).ok_or(Failure::Control)?;
    let bracket: Scenario = Scenario::ProtectedAuthenticationBracket([start, end]);
    let admission: ProcessAdmission = ProcessAdmission::new();
    let provider: ProviderScope<'_> = ProviderScope::component(admission.claim()?);
    control.publication_read = Some(
        completion
            .checked_sub(Duration::from_nanos(1))
            .ok_or(Failure::Control)?,
    );
    let early: AssociationCandidate<'_> =
        component_candidate(&config, &control, &provider, fixture.allowed, bracket)?;
    let refused: bool = matches!(
        AssociationOwner::receive(&config, &control, &provider, early),
        Err(Failure::TlsProfile)
    );
    let open: bool = matches!(
        *control.phase.lock().map_err(|_| Failure::Control)?,
        super::Phase::Open
    );
    let unbound: bool = matches!(
        fixture.source.policy_snapshot(fixture.allowed),
        Err(SourcePolicyError::UnknownEndpoint)
    );
    assert_eq!((refused, open, unbound), (true, true, true));

    control.publication_read = Some(completion.checked_add(delay).ok_or(Failure::Control)?);
    let retry: AssociationCandidate<'_> =
        component_candidate(&config, &control, &provider, fixture.allowed, bracket)?;
    let mut owner: AssociationOwner<'_> =
        AssociationOwner::receive(&config, &control, &provider, retry)?;
    assert!(matches!(
        *control.phase.lock().map_err(|_| Failure::Control)?,
        super::Phase::Published
    ));
    assert!(fixture.source.policy_snapshot(fixture.allowed).is_ok());
    let (_completed, _captures): (ProtectedCompletion<'_>, [SoftwareClock; 3]) =
        managed_component_exchange(&mut owner, &control, None, fixtures::HEALTHY, None, || {
            Ok(())
        })?;
    Ok(())
}

/// The joined receipts retain their own original component brackets across replacement.
///
/// # Errors
/// Preserve actual preparation, worker, or joined receipt refusal.
/// # Panics
/// Fail on changed endpoints, context substitution, or synthetic authentication credit.
#[test]
fn managed_protected_receipts_keep_original_authentication_brackets() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let cases: [[Duration; 2]; 3] = [
        [Duration::from_nanos(3), Duration::from_nanos(7)],
        [Duration::from_nanos(11), Duration::from_nanos(13)],
        [Duration::ZERO, Duration::ZERO],
    ];
    let mut previous: Option<(ManagedProtectedReceipt, Option<[Instant; 2]>)> = None;
    for ((slot, admission), expected) in SLOTS.iter().zip(&ADMISSIONS).zip(cases) {
        let scenario: Scenario = Scenario::ProtectedAuthenticationBracket(expected);
        let run: Run = run(slot, admission, scenario)?;
        let joined: ReceivedCompletion = run
            .outcome
            .map_err(|failure: RunFailed| operation_primary(&failure))?;
        let receipt: ManagedProtectedReceipt =
            protected_receipt(&joined).ok_or(Failure::Control)?;
        let origin: Instant = run.work.before.origin;
        let actual: Option<[Instant; 2]> = receipt.component_authentication_bracket();
        let original_offsets: Option<[Duration; 2]> = actual
            .map(
                |[started_at, completed_by]: [Instant; 2]| -> Result<[Duration; 2], Failure> {
                    Ok([
                        started_at
                            .checked_duration_since(origin)
                            .ok_or(Failure::Control)?,
                        completed_by
                            .checked_duration_since(origin)
                            .ok_or(Failure::Control)?,
                    ])
                },
            )
            .transpose()?;
        assert_eq!(original_offsets, Some(expected));
        assert_eq!(receipt.full_authentication_bracket(), None);
        assert_eq!(
            receipt.certificate_time_provenance(),
            CertificateTimeProvenance::Component
        );
        assert!(receipt.configuration().same_configuration(&run.expected));
        let replacement: &SourceConfigurationSnapshot =
            run.work.replacement.as_ref().ok_or(Failure::Control)?;
        assert!(!receipt.configuration().same_configuration(replacement));
        if let Some((earlier, earlier_bracket)) = &previous {
            assert!(!receipt.same_invocation(earlier));
            assert!(!receipt.same_ke_association(earlier));
            assert_eq!(earlier.component_authentication_bracket(), *earlier_bracket);
        }
        assert_eq!(run.work.calls, [1, 0, 1, 0]);
        previous = Some((receipt, actual));
    }
    Ok(())
}

/// Install the selected worker hook while exercising the real source and joined result.
/// # Errors
/// Preserve source, worker, observation and output refusal.
/// # Panics
/// Reject unjoined or retained real resources and lost policy or work accounting.
fn run_with_hooks(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    scenario: Scenario,
    hooks: Hooks,
    profile: Option<ExperimentalProfile>,
) -> Result<Run, Failure> {
    let fixture: Issued = issued(scenario)?;
    let expected: SourceConfigurationSnapshot = fixture.configuration.clone();
    let config: Config = if scenario.protected() {
        Config::from_managed_protected(
            fixture
                .authority
                .authorize_protected_ke(&expected)
                .map_err(Failure::SourcePolicy)?,
        )
    } else {
        Config::from_managed_preview(
            fixture
                .source
                .capture_ke_preview()
                .map_err(Failure::SourcePolicy)?,
        )
    };
    let config_lifetime: Weak<()> = Arc::downgrade(&config.lifetime);
    let producer: PreviewProducer = PreviewProducer {
        authority: fixture.authority,
        configuration: fixture.configuration,
        target: fixture.target,
        scenario,
        stop_before_commit: None,
        replacement: None,
        original_captures: None,
        calls: [0; 4],
    };
    let (observed, receiver): (SyncSender<Work>, Receiver<Work>) = sync_channel(1);
    let result: Result<ReceivedCompletion, RunFailed> = run_synchronously_with(
        config,
        slot,
        profile,
        move |actual_slot: &'static WorkerSlot, prepared: PreparedInvocation| {
            actual_slot.submit_fixture(
                prepared,
                admission,
                component_provider,
                move |original: &Config, provider: &ProviderScope<'_>, control: Control| {
                    component_operation(original, provider, control, producer, &observed)
                },
                hooks,
            )
        },
    );
    let observation_end: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let observation: Observation = slot.observer().poll_until(observation_end);
    drain(slot, observation)?;
    if let Err(failure) = &result {
        let mut diagnostic: Vec<u8> = Vec::new();
        output::write_run_failure(failure, &mut diagnostic).map_err(|_| Failure::Control)?;
        eprintln!(
            "KE_MANAGED_PREVIEW_RUN {}",
            String::from_utf8_lossy(&diagnostic)
        );
    }
    assert_eq!(observation, Observation::Taken);
    assert_eq!(config_lifetime.strong_count(), 0);
    assert!(matches!(admission.claim(), Err(Failure::ProcessUsed)));
    let work: Work = receiver.recv_timeout(WAIT).map_err(|_| Failure::Control)?;
    assert_eq!(work.provider_lifetime.strong_count(), 0);
    let checked_peers: [SocketAddr; 2] = [
        fixture.allowed,
        SocketAddr::from((Ipv4Addr::LOCALHOST, 123)),
    ];
    if scenario.protected() {
        let actual: SourcePolicySnapshot = fixture
            .source
            .policy_snapshot(fixture.allowed)
            .map_err(Failure::SourcePolicy)?;
        let should_debit: bool = !matches!(
            scenario,
            Scenario::ProtectedBeforeSend | Scenario::ProtectedMembershipBeforeSend
        );
        assert_eq!(actual.source().floor().is_some(), should_debit);
        assert_eq!(actual.endpoint().floor().is_some(), should_debit);
    } else {
        for peer in checked_peers {
            assert!(matches!(
                fixture.source.policy_snapshot(peer),
                Err(SourcePolicyError::UnknownEndpoint)
            ));
        }
    }
    assert_work_coordinates(&work);
    Ok(Run {
        outcome: result,
        work,
        source: fixture.source,
        expected,
    })
}

/// Keep the normal operation's original cause in a fixture failure.
fn operation_primary(failure: &RunFailed) -> Failure {
    match failure {
        RunFailed::Operation(operation) => operation.primary,
        _ => Failure::Control,
    }
}

/// Compare original coordinates and initially unspent counters without reading fresh time.
/// # Panics
/// Reject a renewed cutoff, uncharged original state or introduced recovery history.
fn assert_work_coordinates(work: &Work) {
    assert_eq!(
        (
            work.before.transactions,
            work.before.refusals,
            work.before.observations,
            work.before.contexts
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(
        (work.after.origin, work.after.cutoff),
        (work.before.origin, work.before.cutoff)
    );
    assert_eq!(
        (
            work.after.not_before,
            work.after.source_not_before,
            work.after.global_not_before,
            work.after.intent_not_before
        ),
        (
            work.before.not_before,
            work.before.source_not_before,
            work.before.global_not_before,
            work.before.intent_not_before
        )
    );
    assert!(!work.after.has_previous && work.after.base.is_none());
}

/// Inspect genuine joined history and independent fixed framing/count expectations.
/// # Errors
/// Preserve the absence of the required managed historical projection.
/// # Panics
/// Reject an unmanaged substitute, replaced original context or UDP effect.
fn assert_history(
    completion: ReceivedCompletion,
    expected: &SourceConfigurationSnapshot,
    counts: (usize, usize, usize),
) -> Result<(), Failure> {
    assert!(completion.protected().is_none());
    assert!(!completion.summary().transmitted);
    let report: SourceKePreviewReport =
        SourceKePreviewReport::from_run(Ok(completion), PowerObserverCleanup::default())
            .map_err(|_: SourceKePreviewFailure| Failure::Control)?;
    assert!(report.configuration().same_configuration(expected));
    assert_eq!(
        (
            report.cookie_count(),
            report.cookie_bytes(),
            report.packet_bytes()
        ),
        counts
    );
    assert_eq!(
        format!("{report:?}"),
        "SourceKePreviewReport { joined: true, transmitted: false, .. }"
    );
    Ok(())
}

/// Inspect one actual healthy joined Preview without deriving its count oracle.
/// # Errors
/// Preserve actual issuer, worker, provider and managed receiving refusal.
/// # Panics
/// Reject a missing healthy completion, changed counts or reset work.
fn assert_healthy_preview(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    scenario: Scenario,
    counts: (usize, usize, usize),
) -> Result<(), Failure> {
    let run: Run = run(slot, admission, scenario)?;
    assert!(
        run.outcome.is_ok(),
        "issued legal Preview must complete through its actual joined receiver"
    );
    let completion: ReceivedCompletion = run
        .outcome
        .map_err(|failure: RunFailed| operation_primary(&failure))?;
    assert_history(completion, &run.expected, counts)?;
    assert_eq!(run.work.calls, [1, 1, 0, 0]);
    assert_eq!(
        (
            run.work.after.transactions,
            run.work.after.refusals,
            run.work.after.observations,
            run.work.after.contexts
        ),
        (1, 0, 2, 1)
    );
    assert_eq!(run.work.after.end, Some(End::Completed));
    assert!(run.work.last_failure.is_none() && run.work.replacement.is_none());
    Ok(())
}

/// Both checked cookie populations cross the actual worker/sealer/joined receiver.
/// # Errors
/// Preserve actual issuer, worker, provider and managed receiving refusal.
/// # Panics
/// Reject a changed population or packet extent and any reset work accounting.
#[test]
fn managed_ke_preview_worker_healthy_preserves_issued_history() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static TWO_COOKIE_SLOT: WorkerSlot = WorkerSlot::new();
    static TWO_COOKIE_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_healthy_preview(&SLOT, &ADMISSION, Scenario::Healthy, (1, 12, 140))?;
    // The first twelve-byte cookie determines the sealed packet extent; both
    // independently specified bodies remain in the checked population summary.
    assert_healthy_preview(
        &TWO_COOKIE_SLOT,
        &TWO_COOKIE_ADMISSION,
        Scenario::TwoCookies,
        (2, 28, 140),
    )
}

/// Project actual joined Preview refusals without changing labels or entering packet work.
///
/// # Errors
/// Preserve fixture setup or an unexpected worker/projection result.
/// # Panics
/// Reject lost distinctions, an unrelated handshake diagnostic, or unexpected work.
#[test]
fn managed_ke_preview_reports_only_original_typed_handshake_refusals() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 7] = [const { WorkerSlot::new() }; 7];
    static ADMISSIONS: [ProcessAdmission; 7] = [const { ProcessAdmission::new() }; 7];
    let handshake_causes: [TlsCause; 5] = [
        TlsCause::Certificate(CertificateCause::Expired),
        TlsCause::Certificate(CertificateCause::NotYetValid),
        TlsCause::LocalClock,
        TlsCause::Certificate(CertificateCause::Name),
        TlsCause::Unclassified,
    ];
    let typed_observations: [(Failure, (&str, &str), Option<TlsCause>); 5] =
        handshake_causes.map(|cause: TlsCause| {
            (
                Failure::Tls(TlsFailure::component(TlsIoStage::Handshake, cause)),
                ("handshake", "invalid-data"),
                Some(cause),
            )
        });
    let other_cases: [(Failure, (&str, &str), Option<TlsCause>); 2] = [
        (
            Failure::Tls(TlsFailure::component(
                TlsIoStage::Request,
                TlsCause::LocalClock,
            )),
            ("request", "invalid-data"),
            None,
        ),
        (
            Failure::Handshake(io::ErrorKind::InvalidData),
            ("handshake", "invalid-data"),
            None,
        ),
    ];
    for ((slot, admission), (primary, labels, diagnostic)) in SLOTS
        .iter()
        .zip(&ADMISSIONS)
        .zip(typed_observations.into_iter().chain(other_cases))
    {
        let failure: Failed = Failed::from(primary);
        let run: Run = run(slot, admission, Scenario::EstablishmentRefusal(failure))?;
        let Err(refusal): Result<SourceKePreviewReport, SourceKePreviewFailure> =
            SourceKePreviewReport::from_run(run.outcome, PowerObserverCleanup::default())
        else {
            return Err(Failure::Control);
        };
        assert_eq!(refusal.labels(), labels);
        assert_eq!(refusal.primary_labels(), Some(labels));
        assert_eq!(refusal.original_handshake_refusal(), diagnostic);
        assert!(refusal.cleanup_labels().is_none());
        assert_eq!(run.work.last_failure, Some(failure));
        assert_eq!(run.work.calls, [1, 0, 0, 0]);
        assert_eq!(run.work.after.end, Some(End::Failure));
    }
    Ok(())
}

/// Preserve the protected probe's original handshake refusal across independent cleanup.
///
/// # Errors
/// Preserve setup or an unexpected worker/projection result.
/// # Panics
/// Reject a lost cause, substituted cleanup, published receipt, or extra work.
#[test]
fn managed_protected_probe_reports_original_handshake_refusal_with_cleanup() -> Result<(), Failure>
{
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Issued = issued(Scenario::Healthy)?;
    let config: Config = fixture.transport_config()?;
    let close_error: NonZeroU32 = NonZeroU32::new(5).ok_or(Failure::Control)?;
    let cause: TlsCause = TlsCause::Certificate(CertificateCause::RevocationUnavailable);
    let failure: Failed = Failed {
        primary: Failure::Tls(TlsFailure::component(TlsIoStage::Handshake, cause)),
        cleanup: Some(Failure::Tls(TlsFailure::component(
            TlsIoStage::Shutdown,
            TlsCause::PeerAlert,
        ))),
        admission_cleanup: None,
    };
    let producer: PreviewProducer = PreviewProducer {
        authority: fixture.authority,
        configuration: fixture.configuration,
        target: fixture.target,
        scenario: Scenario::EstablishmentRefusal(failure),
        stop_before_commit: None,
        replacement: None,
        original_captures: None,
        calls: [0; 4],
    };
    let (observed, receiver): (SyncSender<Work>, Receiver<Work>) = sync_channel(1);
    let result: Result<SourceProtectedProbeReport, SourceProtectedProbeFailure> =
        SourceProtectedProbeReport::from_observed(run_observing(
            config,
            &SLOT,
            |_stop: StopHandle| Ok(|| Err(close_error)),
            |reservation: SubmissionReservation| {
                reservation.submit_fixture(
                    &ADMISSION,
                    component_provider,
                    move |config: &Config, provider: &ProviderScope<'_>, control: Control| {
                        component_operation(config, provider, control, producer, &observed)
                    },
                    Hooks::none(),
                )
            },
        ));
    let observation: Observation = SLOT.observer().poll_until(Instant::now() + WAIT);
    drain(&SLOT, observation)?;
    assert_eq!(observation, Observation::Taken);
    let Err(refusal) = result else {
        return Err(Failure::Control);
    };
    assert_eq!(refusal.labels(), ("handshake", "invalid-data"));
    assert_eq!(
        refusal.primary_labels(),
        Some(("handshake", "invalid-data"))
    );
    assert_eq!(refusal.cleanup_labels(), Some(("shutdown", "invalid-data")));
    assert_eq!(refusal.original_handshake_refusal(), Some(cause));
    assert_eq!(refusal.power_unregistration_error(), Some(close_error));
    assert!(refusal.admission_cleanup_labels().is_none());
    assert!(refusal.retained_first().is_none());
    let work: Work = receiver.recv_timeout(WAIT).map_err(|_| Failure::Control)?;
    assert_eq!(work.last_failure, Some(failure));
    assert_eq!(work.calls, [1, 0, 0, 0]);
    assert_eq!(work.after.end, Some(End::Failure));
    Ok(())
}

/// Preflight refusals leave the bounded Preview slot reusable by the next attempt.
/// # Errors
/// Preserve actual source setup refusal.
/// # Panics
/// Reject an unobserved or spent reservation and any attempted submission.
#[test]
fn managed_ke_preview_power_registration_refusal_releases_slot() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    let fixture: Issued = issued(Scenario::Healthy)?;
    let registration_called: Cell<bool> = Cell::new(false);
    let submit_called: Cell<bool> = Cell::new(false);
    let preview = |source: &SourceHandle| -> Result<SourceKePreviewReport, SourceKePreviewFailure> {
        source.preview_nts_ke_with_observer(
            &SLOT,
            |_stop: StopHandle| -> Result<fn() -> Result<(), NonZeroU32>, ()> {
                registration_called.set(true);
                Err(())
            },
            |_reservation: SubmissionReservation| {
                submit_called.set(true);
                Err(SubmitError::Control)
            },
        )
    };
    let limits: SourcePolicyLimits =
        SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_millis(4))
            .map_err(Failure::SourcePolicy)?;
    let unconfigured: SourceHandle = crate::source_policy::isolated_authority(limits)
        .and_then(|authority: SourcePolicyAuthority| authority.source(0))
        .map_err(Failure::SourcePolicy)?;
    let missing: SourceKePreviewFailure = preview(&unconfigured).err().ok_or(Failure::Control)?;
    assert_eq!(missing.labels(), ("source-policy", "refused"));
    assert_eq!(missing.primary_labels(), Some(("source-policy", "refused")));
    assert!(missing.original_handshake_refusal().is_none());
    assert_eq!(
        missing.source_policy_error(),
        Some(SourcePolicyError::ConfigurationChanged)
    );
    assert!(missing.power_unregistration_error().is_none());
    assert!(
        unconfigured
            .configuration_snapshot()
            .map_err(Failure::SourcePolicy)?
            .is_none()
    );

    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(|_| Failure::Control)?;
    let entered: SourceKePreviewFailure = {
        let _runtime_guard: tokio::runtime::EnterGuard<'_> = runtime.enter();
        preview(&fixture.source).err().ok_or(Failure::Control)?
    };
    assert_eq!(entered.labels(), ("caller-context", "entered-runtime"));
    assert!(entered.primary_labels().is_none());
    assert!(entered.source_policy_error().is_none());
    assert!(entered.power_unregistration_error().is_none());
    assert!(!registration_called.get() && !submit_called.get());
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Unused
    );

    let result: Result<SourceKePreviewReport, SourceKePreviewFailure> = preview(&fixture.source);
    assert!(registration_called.get());
    assert!(!submit_called.get());
    let Err(refusal) = result else {
        return Err(Failure::Control);
    };
    assert_eq!(refusal.labels(), ("power-registration", "unavailable"));
    assert!(refusal.power_unregistration_error().is_none());
    assert_eq!(
        SLOT.observer().poll_until(Instant::now() + WAIT),
        Observation::Unused
    );
    Ok(())
}

/// Observe the original Stop before Preview sealing and after real join.
/// # Errors
/// Preserve source setup and actual joined worker refusal.
/// # Panics
/// Reject unobserved power, stale Preview publication, UDP work or lost close status.
#[test]
fn managed_ke_preview_power_event_respects_sealing_and_join() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let timings: [PowerEventTiming; 3] = [
        PowerEventTiming::BeforeCommit,
        PowerEventTiming::NoEvent,
        PowerEventTiming::AfterJoin,
    ];
    let close_error: NonZeroU32 = NonZeroU32::new(5).ok_or(Failure::Control)?;
    for ((slot, admission), timing) in SLOTS.iter().zip(&ADMISSIONS).zip(timings) {
        let fixture: Issued = issued(Scenario::Healthy)?;
        let expected: SourceConfigurationSnapshot = fixture.configuration.clone();
        let stop_at_commit: Cell<Option<StopHandle>> = Cell::new(None);
        let close_state: Cell<Option<Observation>> = Cell::new(None);
        let late_stop: Cell<Option<Result<StopDisposition, Failure>>> = Cell::new(None);
        let (observed, receiver): (SyncSender<Work>, Receiver<Work>) = sync_channel(1);
        let result: Result<SourceKePreviewReport, SourceKePreviewFailure> =
            fixture.source.preview_nts_ke_with_observer(
                slot,
                |stop: StopHandle| {
                    if matches!(timing, PowerEventTiming::BeforeCommit) {
                        stop_at_commit.set(Some(stop.clone()));
                    }
                    let closed: &Cell<Option<Observation>> = &close_state;
                    let late_stop: &Cell<Option<Result<StopDisposition, Failure>>> = &late_stop;
                    Ok(move || {
                        closed.set(Some(slot.observer().poll_until(Instant::now() + WAIT)));
                        if matches!(timing, PowerEventTiming::AfterJoin) {
                            late_stop.set(Some(stop.request_stop()));
                        }
                        match timing {
                            PowerEventTiming::NoEvent => Ok(()),
                            PowerEventTiming::BeforeCommit | PowerEventTiming::AfterJoin => {
                                Err(close_error)
                            }
                        }
                    })
                },
                |reservation: SubmissionReservation| {
                    let producer: PreviewProducer = PreviewProducer {
                        authority: fixture.authority,
                        configuration: fixture.configuration,
                        target: fixture.target,
                        scenario: Scenario::Healthy,
                        stop_before_commit: stop_at_commit.take(),
                        replacement: None,
                        original_captures: None,
                        calls: [0; 4],
                    };
                    reservation.submit_fixture(
                        admission,
                        component_provider,
                        move |config: &Config, provider: &ProviderScope<'_>, control: Control| {
                            component_operation(config, provider, control, producer, &observed)
                        },
                        Hooks::none(),
                    )
                },
            );
        drain(slot, slot.observer().poll_until(Instant::now() + WAIT))?;
        let work: Work = receiver.recv_timeout(WAIT).map_err(|_| Failure::Control)?;
        assert_eq!(work.calls, [1, 1, 0, 0]);
        assert_eq!(work.provider_lifetime.strong_count(), 0);
        if matches!(timing, PowerEventTiming::BeforeCommit) {
            assert!(result.is_err(), "Stop preceded the final Preview commit");
            let Err(refusal) = result else {
                return Err(Failure::Control);
            };
            assert_eq!(refusal.labels(), ("currentness", "cancelled"));
            assert_eq!(refusal.power_unregistration_error(), Some(close_error));
            assert!(!refusal.power_stop_failed());
            assert!(refusal.retained_configuration().is_none());
        } else {
            let report: SourceKePreviewReport = result.map_err(|_| Failure::Control)?;
            assert!(report.configuration().same_configuration(&expected));
            assert_eq!(
                (
                    report.cookie_count(),
                    report.cookie_bytes(),
                    report.packet_bytes()
                ),
                (1, 12, 140)
            );
            assert_eq!(
                report.power_unregistration_error(),
                matches!(timing, PowerEventTiming::AfterJoin).then_some(close_error)
            );
        }
        assert_eq!(close_state.get(), Some(Observation::Taken));
        assert_eq!(
            late_stop.get(),
            matches!(timing, PowerEventTiming::AfterJoin).then_some(Ok(StopDisposition::Latched))
        );
    }
    Ok(())
}

/// Observe the accepted raw LI and original scale across the actual worker join.
/// # Errors
/// Preserve actual issuer, worker, adapter or joined receiving refusal.
/// # Panics
/// Reject missing probing, a changed LI or postcommit relabelling.
fn assert_joined_protected_leap(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    warning: ProtectedLeapWarning,
    expected_li: u8,
    replacement_scale: SourceScale,
) -> Result<(), Failure> {
    let run: Run = run(
        slot,
        admission,
        Scenario::ProtectedLeapWarningAfterCommit(warning),
    )?;
    let completion: ReceivedCompletion = run
        .outcome
        .map_err(|failure: RunFailed| operation_primary(&failure))?;
    let original_packet_bytes: usize = completion.summary().packet_bytes;
    assert!(completion.summary().transmitted);
    let report: SourceProtectedProbeReport = protected_report(completion)?;
    assert!(report.configuration().same_configuration(&run.expected));
    assert_eq!(
        report.configuration().declared_scale(),
        SourceScale::UnsmearedUtc
    );
    assert_eq!(report.leap_indicator(), expected_li);
    assert_eq!(report.measurement(), Err(MeasurementRefusal::Unavailable));
    assert_eq!(report.packet_bytes(), original_packet_bytes);
    assert_eq!(
        format!("{report:?}"),
        "SourceProtectedProbeReport { joined: true, transmitted: true, .. }",
        "published diagnostics omit the original source, timing and packet fields"
    );
    assert_eq!(run.work.calls, [1, 0, 1, 0]);
    assert_eq!(run.work.after.end, Some(End::Completed));
    let newer: &SourceConfigurationSnapshot =
        run.work.replacement.as_ref().ok_or(Failure::Control)?;
    assert!(!newer.same_configuration(report.configuration()));
    assert!(
        newer
            .source_identity()
            .same_source(report.configuration().source_identity())
    );
    assert_eq!(newer.declared_scale(), replacement_scale);
    let current: SourceConfigurationSnapshot = run
        .source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    assert!(current.same_configuration(newer));
    Ok(())
}

/// An authenticated LI=1 reply remains historical after equal-value replacement.
/// # Errors
/// Preserve genuine fixture or worker refusal.
#[test]
fn managed_protected_worker_preserves_committed_definition_through_join() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_joined_protected_leap(
        &SLOT,
        &ADMISSION,
        ProtectedLeapWarning::Insertion,
        1,
        SourceScale::Unknown,
    )
}

/// A valid-tag LI=3 reply is charged without consuming the pending request. The
/// next LI=2 reply reaches the joined report with the old scale after cutover.
/// # Errors
/// Preserve genuine fixture or worker refusal.
#[test]
fn managed_protected_worker_refuses_li3_then_retains_li2_and_original_scale() -> Result<(), Failure>
{
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    assert_joined_protected_leap(
        &SLOT,
        &ADMISSION,
        ProtectedLeapWarning::DeletionAfterUnsynchronized,
        2,
        SourceScale::Smeared,
    )
}

/// Delivery positions relative to an actual source-issued managed result.
#[derive(Clone, Copy)]
enum PowerEventTiming {
    /// Retain ordinary joined behavior without event delivery.
    NoEvent,
    /// Deliver before the actual Preview or Protected commit.
    BeforeCommit,
    /// Deliver after the actual joined take, while closing the observer.
    AfterJoin,
}

/// Follow the observer's original Stop clone through the real managed worker and report.
///
/// # Errors
/// Preserve source-issued setup and genuine worker or observation failure.
/// # Panics
/// Reject late rewriting, false completion, lost close code or an uncharged send.
#[test]
fn managed_protected_power_event_respects_reply_commit_and_join() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let timings: [PowerEventTiming; 3] = [
        PowerEventTiming::NoEvent,
        PowerEventTiming::BeforeCommit,
        PowerEventTiming::AfterJoin,
    ];
    let close_error: NonZeroU32 = NonZeroU32::new(5).ok_or(Failure::Control)?;
    for ((slot, admission), timing) in SLOTS.iter().zip(&ADMISSIONS).zip(timings) {
        let fixture: Issued = issued(Scenario::ProtectedAfterCommit)?;
        let expected: SourceConfigurationSnapshot = fixture.configuration.clone();
        let config: Config = Config::from_managed_protected(
            fixture
                .authority
                .authorize_protected_ke(&expected)
                .map_err(Failure::SourcePolicy)?,
        );
        let stop_at_commit: Cell<Option<StopHandle>> = Cell::new(None);
        let close_state: Cell<Option<Observation>> = Cell::new(None);
        let late_stop: Cell<Option<Result<StopDisposition, Failure>>> = Cell::new(None);
        let (observed, receiver): (SyncSender<Work>, Receiver<Work>) = sync_channel(1);
        let result: Result<SourceProtectedProbeReport, SourceProtectedProbeFailure> =
            SourceProtectedProbeReport::from_observed(run_observing(
                config,
                slot,
                |stop: StopHandle| {
                    if matches!(timing, PowerEventTiming::BeforeCommit) {
                        stop_at_commit.set(Some(stop.clone()));
                    }
                    let closed: &Cell<Option<Observation>> = &close_state;
                    let late_stop: &Cell<Option<Result<StopDisposition, Failure>>> = &late_stop;
                    Ok(move || {
                        closed.set(Some(slot.observer().poll_until(Instant::now() + WAIT)));
                        if matches!(timing, PowerEventTiming::AfterJoin) {
                            late_stop.set(Some(stop.request_stop()));
                        }
                        match timing {
                            PowerEventTiming::NoEvent => Ok(()),
                            PowerEventTiming::BeforeCommit | PowerEventTiming::AfterJoin => {
                                Err(close_error)
                            }
                        }
                    })
                },
                |reservation: SubmissionReservation| {
                    let producer: PreviewProducer = PreviewProducer {
                        authority: fixture.authority,
                        configuration: fixture.configuration,
                        target: fixture.target,
                        scenario: Scenario::ProtectedAfterCommit,
                        stop_before_commit: stop_at_commit.take(),
                        replacement: None,
                        original_captures: None,
                        calls: [0; 4],
                    };
                    reservation.submit_fixture(
                        admission,
                        component_provider,
                        move |config: &Config, provider: &ProviderScope<'_>, control: Control| {
                            component_operation(config, provider, control, producer, &observed)
                        },
                        Hooks::none(),
                    )
                },
            ));
        drain(slot, slot.observer().poll_until(Instant::now() + WAIT))?;
        assert_eq!(close_state.get(), Some(Observation::Taken));
        assert_eq!(
            late_stop.get(),
            matches!(timing, PowerEventTiming::AfterJoin).then_some(Ok(StopDisposition::Latched))
        );
        let work: Work = receiver.recv_timeout(WAIT).map_err(|_| Failure::Control)?;
        assert_eq!(work.calls, [1, 0, 1, 0]);
        assert_eq!(work.provider_lifetime.strong_count(), 0);
        let policy: SourcePolicySnapshot = fixture
            .source
            .policy_snapshot(fixture.allowed)
            .map_err(Failure::SourcePolicy)?;
        assert!(policy.source().floor().is_some() && policy.endpoint().floor().is_some());
        check_protected_power_report(result, timing, close_error, &expected, &work)?;
    }
    Ok(())
}

/// Check the original terminal report and cleanup beside its committed definition.
/// # Errors
/// Preserve an unexpected report-mode or operation refusal.
/// # Panics
/// Fail if Stop rewrites history or cleanup replaces the original outcome.
fn check_protected_power_report(
    result: Result<SourceProtectedProbeReport, SourceProtectedProbeFailure>,
    timing: PowerEventTiming,
    close_error: NonZeroU32,
    expected: &SourceConfigurationSnapshot,
    work: &Work,
) -> Result<(), Failure> {
    if matches!(timing, PowerEventTiming::BeforeCommit) {
        let Err(refusal) = result else {
            return Err(Failure::Control);
        };
        assert_eq!(refusal.labels(), ("currentness", "cancelled"));
        assert_eq!(refusal.power_unregistration_error(), Some(close_error));
        assert!(!refusal.power_stop_failed());
        assert!(refusal.retained_configuration().is_none());
    } else {
        let report: SourceProtectedProbeReport = result.map_err(|_| Failure::Control)?;
        assert!(report.configuration().same_configuration(expected));
        assert_eq!(report.measurement(), Err(MeasurementRefusal::Unavailable));
        assert_eq!(
            report.power_unregistration_error(),
            matches!(timing, PowerEventTiming::AfterJoin).then_some(close_error)
        );
        let replacement: &SourceConfigurationSnapshot =
            work.replacement.as_ref().ok_or(Failure::Control)?;
        assert!(!replacement.same_configuration(report.configuration()));
    }
    Ok(())
}

/// Preserve exact declared numerical outcomes beside the original managed history.
/// # Errors
/// Preserve actual issuer, worker, packet or checked-profile refusal.
/// # Panics
/// Reject a substituted numerical result, changed age or widened declared dates.
#[test]
fn managed_protected_report_preserves_declared_numerical_result() -> Result<(), Failure> {
    static BROAD_SLOT: WorkerSlot = WorkerSlot::new();
    static BROAD_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static NARROW_SLOT: WorkerSlot = WorkerSlot::new();
    static NARROW_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static SMEARED_SLOT: WorkerSlot = WorkerSlot::new();
    static SMEARED_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    for (slot, admission, scenario, latest, refusal) in [
        (
            &BROAD_SLOT,
            &BROAD_ADMISSION,
            Scenario::ProtectedAfterCommit,
            u64::from(u32::MAX),
            None,
        ),
        (
            &NARROW_SLOT,
            &NARROW_ADMISSION,
            Scenario::ProtectedAfterCommit,
            0,
            Some("date_scope"),
        ),
        (
            &SMEARED_SLOT,
            &SMEARED_ADMISSION,
            Scenario::ProtectedSmearedAfterCommit,
            u64::from(u32::MAX),
            Some("source_scale_conflict"),
        ),
    ] {
        let profile: ExperimentalProfile =
            ExperimentalProfile::new(0, latest, 30_000_000_000).map_err(|_| Failure::Control)?;
        let run: Run = run_with_hooks(slot, admission, scenario, Hooks::none(), Some(profile))?;
        let completion: ReceivedCompletion = run
            .outcome
            .map_err(|failure: RunFailed| operation_primary(&failure))?;
        let protected = completion.protected().ok_or(Failure::Control)?;
        let history = protected.history();
        let accepted_at: Instant = history.receipt().accepted_at();
        let committed_at: Instant = history.committed_at();
        assert!(accepted_at <= committed_at && committed_at < run.work.before.cutoff);
        let original: Result<ExperimentalMeasurement, MeasurementRefusal> =
            *protected.measurement();
        assert_eq!(
            original
                .as_ref()
                .err()
                .copied()
                .map(MeasurementRefusal::as_str),
            refusal
        );
        let [_, _, read_return]: [SoftwareClock; 3] = history.captures();
        let trailing: Instant = read_return.monotonic_after();
        assert!(trailing <= accepted_at);
        let expected_delay: Option<Duration> = committed_at.checked_duration_since(trailing);
        assert!(expected_delay.is_some());
        if let Ok(measurement) = original {
            assert_eq!(
                Some(measurement.acquisition_age()),
                accepted_at.checked_duration_since(trailing)
            );
        }
        let original_packet_bytes: usize = completion.summary().packet_bytes;
        assert!(completion.summary().transmitted);
        let report: SourceProtectedProbeReport = protected_report(completion)?;
        assert_eq!(report.leap_indicator(), 0);
        assert_eq!(report.measurement().copied(), original);
        assert_eq!(report.committed_at(), committed_at);
        assert_eq!(report.receive_to_commit_delay(), expected_delay);
        assert!(report.configuration().same_configuration(&run.expected));
        if matches!(scenario, Scenario::ProtectedSmearedAfterCommit) {
            assert_eq!(
                report.configuration().declared_scale(),
                SourceScale::Smeared
            );
            let current: SourceConfigurationSnapshot = run
                .source
                .configuration_snapshot()
                .map_err(Failure::SourcePolicy)?
                .ok_or(Failure::Control)?;
            assert_eq!(current.declared_scale(), SourceScale::UnsmearedUtc);
            assert!(!current.same_configuration(report.configuration()));
        }
        assert_eq!(report.packet_bytes(), original_packet_bytes);
        assert_eq!(run.work.calls, [1, 0, 1, 0]);
    }
    Ok(())
}

/// The joined reports retain placement and zero peer timestamps across source replacement.
///
/// # Errors
/// Preserve actual worker, joined result or capture chronology refusal.
/// # Panics
/// Fail on an omitted, widened or renewed placement bound or a rewritten configuration.
#[test]
fn managed_protected_report_keeps_original_application_wall_elapsed_bounds() -> Result<(), Failure>
{
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let run: Run = run(&SLOT, &ADMISSION, Scenario::ProtectedPlacementAfterCommit)?;
    let completion: ReceivedCompletion = run
        .outcome
        .map_err(|failure: RunFailed| operation_primary(&failure))?;
    let protected = completion.protected().ok_or(Failure::Control)?;
    let history = protected.history();
    let original: [SoftwareClock; 3] = run.work.original_captures.ok_or(Failure::Control)?;
    let receipt: ManagedProtectedReceipt =
        protected_receipt(&completion).ok_or(Failure::Control)?;
    assert!(receipt.configuration().same_configuration(&run.expected));
    assert_original_receipt_captures(&receipt, original)?;
    assert_eq!(
        receipt.peer_timestamps().map(|timestamp| timestamp.bits()),
        [0, 0]
    );
    let [before, _, read]: [SoftwareClock; 3] = original;
    let origin: Instant = run.work.before.origin;
    let latest: Instant = origin
        .checked_add(Duration::from_millis(1))
        .ok_or(Failure::Control)?;
    assert_eq!(
        (before.monotonic(), before.monotonic_after()),
        (origin, latest)
    );
    let minimum: Duration = read
        .monotonic()
        .checked_duration_since(latest)
        .ok_or(Failure::Control)?;
    let maximum: Duration = read
        .monotonic_after()
        .checked_duration_since(origin)
        .ok_or(Failure::Control)?;
    assert!(
        maximum
            .checked_sub(minimum)
            .is_some_and(|width: Duration| width >= Duration::from_millis(1))
    );
    let received: Instant = read.monotonic_after();
    let committed_at: Instant = history.committed_at();
    let original_delay: Option<Duration> = committed_at.checked_duration_since(received);
    assert!(original_delay.is_some());

    let report: SourceProtectedProbeReport = protected_report(completion)?;
    assert!(report.configuration().same_configuration(&run.expected));
    assert_eq!(
        report.configuration().declared_scale(),
        SourceScale::UnsmearedUtc
    );
    let latest: SourceConfigurationSnapshot = run
        .source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    assert!(!report.configuration().same_configuration(&latest));
    assert_eq!(report.committed_at(), committed_at);
    assert_eq!(report.receive_to_commit_delay(), original_delay);
    assert!(matches!(
        report.measurement(),
        Err(MeasurementRefusal::Unavailable)
    ));
    assert_eq!(
        report.application_wall_elapsed_bounds(),
        Some([minimum, maximum])
    );
    assert_eq!(report.leap_indicator(), 0);
    assert_eq!(run.work.calls, [1, 0, 1, 0]);
    Ok(())
}

/// Compare the joined receipt with actual pre-transfer brackets and scripted wall literals.
/// # Errors
/// Preserve refusal to represent the fixture's nominal local wall values.
/// # Panics
/// Fail if any original bracket coordinate changes at projection.
fn assert_original_receipt_captures(
    receipt: &ManagedProtectedReceipt,
    original: [SoftwareClock; 3],
) -> Result<(), Failure> {
    let expected_wall: [SystemTime; 3] = [
        UNIX_EPOCH
            .checked_sub(Duration::from_secs(120))
            .ok_or(Failure::Control)?,
        UNIX_EPOCH,
        UNIX_EPOCH
            .checked_sub(Duration::from_secs(60))
            .ok_or(Failure::Control)?,
    ];
    let actual: [SoftwareClock; 3] = receipt.application_clock_captures();
    #[cfg(windows)]
    {
        use crate::ProtectedNativeCaptureRefusal;
        use crate::ProtectedNativeClockObservation::ReadRefused;
        use windows_platform_native::ClockReadError;

        assert!(
            receipt.application_native_clock_captures()
                == [
                    Some(ReadRefused(ClockReadError::Frequency(7))),
                    Some(ReadRefused(ClockReadError::Before(5))),
                    Some(ReadRefused(ClockReadError::After(9))),
                ],
            "same ordered read refusals must survive the actual joined receipt"
        );
        assert!(matches!(
            receipt.native_capture_span(),
            Err(ProtectedNativeCaptureRefusal::ReadRefused(
                ClockReadError::Frequency(7)
            ))
        ));
    }
    assert_eq!(actual.map(SoftwareClock::utc), expected_wall);
    for (actual, original) in actual.into_iter().zip(original) {
        assert_eq!(actual.monotonic(), original.monotonic());
        assert_eq!(actual.utc(), original.utc());
        assert_eq!(actual.monotonic_after(), original.monotonic_after());
    }
    Ok(())
}

/// A genuine joined result cannot project through the other report mode.
/// # Errors
/// Preserve the original source-owned worker or Preview refusal.
/// # Panics
/// Reject projecting one genuine joined mode as the other.
#[test]
fn managed_preview_cannot_project_a_protected_report() -> Result<(), Failure> {
    static PREVIEW_SLOT: WorkerSlot = WorkerSlot::new();
    static PREVIEW_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static PROTECTED_SLOT: WorkerSlot = WorkerSlot::new();
    static PROTECTED_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let preview: Run = run(&PREVIEW_SLOT, &PREVIEW_ADMISSION, Scenario::Healthy)?;
    let completion: ReceivedCompletion = preview
        .outcome
        .map_err(|failure: RunFailed| operation_primary(&failure))?;
    assert!(matches!(
        protected_report(completion),
        Err(Failure::Control)
    ));
    assert_eq!(preview.work.calls, [1, 1, 0, 0]);
    let protected: Run = run(
        &PROTECTED_SLOT,
        &PROTECTED_ADMISSION,
        Scenario::ProtectedAfterCommit,
    )?;
    let completion: ReceivedCompletion = protected
        .outcome
        .map_err(|failure: RunFailed| operation_primary(&failure))?;
    assert!(completion.protected().is_some());
    assert!(completion.summary().transmitted);
    let close_error: NonZeroU32 = NonZeroU32::new(23).ok_or(Failure::Control)?;
    let cleanup: PowerObserverCleanup = PowerObserverCleanup {
        stop_failed: false,
        managed_observation: None,
        unregistration_error: Some(close_error),
    };
    let Err(refusal): Result<SourceKePreviewReport, SourceKePreviewFailure> =
        SourceKePreviewReport::from_run(Ok(completion), cleanup)
    else {
        return Err(Failure::Control);
    };
    assert_eq!(refusal.labels(), ("currentness", "control"));
    assert_eq!(refusal.primary_labels(), Some(("currentness", "control")));
    assert_eq!(
        refusal.power_unregistration_error(),
        Some(close_error),
        "wrong completion mode preserves the exact observer close status"
    );
    assert!(!refusal.power_stop_failed());
    assert!(refusal.retained_configuration().is_none());
    assert_eq!(protected.work.calls, [1, 0, 1, 0]);
    Ok(())
}

/// Preserve a genuine Preview's committed history after actual abnormal retirement.
/// # Errors
/// Preserve unexpected operation, observation or absent sealed history.
/// # Panics
/// Reject normal success, absent original history or substitution of the new revision.
fn assert_preview_abnormal_join_history() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut hooks: Hooks = Hooks::none();
    hooks.before_retire = Some(Box::new(|| {
        std::panic::resume_unwind(Box::new("managed Preview fixture after record"));
    }));
    let run: Run = run_with_hooks(&SLOT, &ADMISSION, Scenario::ReplaceAfterCommit, hooks, None)?;
    let Err(failure) = run.outcome else {
        return Err(Failure::Control);
    };
    let RunFailed::Abnormal(joined) = &failure else {
        return Err(Failure::Control);
    };
    assert_eq!(joined.termination, Termination::Panicked);
    assert!(!joined.retired);
    assert_eq!(SLOT.sealed_count().map_err(|_| Failure::Control)?, 1);
    assert_eq!(run.work.calls, [1, 1, 0, 0]);
    assert_eq!(run.work.after.end, Some(End::Completed));
    let Err(projection): Result<SourceKePreviewReport, SourceKePreviewFailure> =
        SourceKePreviewReport::from_run(Err(failure), PowerObserverCleanup::default())
    else {
        return Err(Failure::Control);
    };
    assert_eq!(projection.labels(), ("worker-termination", "panicked"));
    assert!(projection.primary_labels().is_none());
    assert_eq!(
        projection.retained_configuration().map(
            |original: &SourceConfigurationSnapshot| original.same_configuration(&run.expected)
        ),
        Some(true),
        "managed Preview retains the original configuration after abnormal join"
    );
    let newer: &SourceConfigurationSnapshot =
        run.work.replacement.as_ref().ok_or(Failure::Control)?;
    let current: SourceConfigurationSnapshot = run
        .source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    assert!(current.same_configuration(newer));
    assert!(!run.expected.same_configuration(&current));
    Ok(())
}

/// Real post-record panics retain only each mode's already committed source revision.
/// # Errors
/// Preserve unexpected operation, observation or absent sealed history.
/// # Panics
/// Reject joined-success projection, revision substitution or invented retirement.
#[test]
fn managed_protected_abnormal_join_preserves_sealed_configuration() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let mut hooks: Hooks = Hooks::none();
    hooks.before_retire = Some(Box::new(|| {
        std::panic::resume_unwind(Box::new("managed protected fixture after record"));
    }));
    let run: Run = run_with_hooks(
        &SLOT,
        &ADMISSION,
        Scenario::ProtectedAfterCommit,
        hooks,
        None,
    )?;
    let Err(failure) = run.outcome else {
        return Err(Failure::Control);
    };
    let RunFailed::Abnormal(joined) = &failure else {
        return Err(Failure::Control);
    };
    assert_eq!(joined.termination, Termination::Panicked);
    assert!(!joined.retired);
    assert_eq!(SLOT.sealed_count().map_err(|_| Failure::Control)?, 1);
    assert_eq!(run.work.calls, [1, 0, 1, 0]);
    assert_eq!(run.work.after.end, Some(End::Completed));
    let projection: SourceProtectedProbeFailure =
        SourceProtectedProbeFailure::from_run_failure(failure);
    assert_eq!(projection.labels(), ("worker-termination", "panicked"));
    assert!(projection.primary_labels().is_none());
    let original: &SourceConfigurationSnapshot = projection
        .retained_configuration()
        .ok_or(Failure::Control)?;
    assert!(original.same_configuration(&run.expected));
    let newer: &SourceConfigurationSnapshot =
        run.work.replacement.as_ref().ok_or(Failure::Control)?;
    let current: SourceConfigurationSnapshot = run
        .source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    assert!(current.same_configuration(newer));
    assert!(!original.same_configuration(&current));
    assert_preview_abnormal_join_history()
}

/// A replacement with unchanged endpoints refuses the guarded send or final reply.
/// # Errors
/// Preserve unexpected worker or lack of any failure.
/// # Panics
/// Reject admitted stale effects, a lost polling floor or an automatic retry.
#[test]
fn managed_protected_worker_refuses_replacement_at_both_effects() -> Result<(), Failure> {
    static SEND_SLOT: WorkerSlot = WorkerSlot::new();
    static SEND_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static REPLY_SLOT: WorkerSlot = WorkerSlot::new();
    static REPLY_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    for (slot, admission, scenario) in [
        (&SEND_SLOT, &SEND_ADMISSION, Scenario::ProtectedBeforeSend),
        (
            &REPLY_SLOT,
            &REPLY_ADMISSION,
            Scenario::ProtectedBeforeReplyCommit,
        ),
    ] {
        let run: Run = run(slot, admission, scenario)?;
        let Err(RunFailed::Operation(failure)) = run.outcome else {
            return Err(Failure::Control);
        };
        assert_eq!(
            failure.primary,
            Failure::SourcePolicy(SourcePolicyError::ConfigurationChanged)
        );
        assert_eq!(run.work.calls, [1, 0, 1, 0]);
        assert_eq!(run.work.after.end, Some(End::Failure));
        let replacement: &SourceConfigurationSnapshot =
            run.work.replacement.as_ref().ok_or(Failure::Control)?;
        let expected_scale: SourceScale =
            if matches!(scenario, Scenario::ProtectedBeforeReplyCommit) {
                SourceScale::Smeared
            } else {
                SourceScale::Unknown
            };
        assert_eq!(replacement.declared_scale(), expected_scale);
        assert!(!replacement.same_configuration(&run.expected));
        let projected: SourceProtectedProbeFailure =
            SourceProtectedProbeFailure::from_run_failure(RunFailed::Operation(failure));
        assert_eq!(
            projected.source_policy_error(),
            Some(SourcePolicyError::ConfigurationChanged)
        );
        assert!(projected.retained_configuration().is_none());
    }
    Ok(())
}

/// Check the real joined refusal while the original configuration stays installed.
/// # Errors
/// Preserve actual source snapshot refusal or missing configuration/result.
/// # Panics
/// Reject a different cause, an effect or retry, or committed history after refusal.
fn assert_protected_membership_refusal(run: Run, received_reply: bool) -> Result<(), Failure> {
    let cause: Failure = Failure::SourcePolicy(SourcePolicyError::ConfigurationChanged);
    assert!(
        matches!(&run.outcome, Err(RunFailed::Operation(failure)) if failure.primary == cause),
        "the joined protected operation must refuse selected membership at this effect"
    );
    let failure: RunFailed = run.outcome.err().ok_or(Failure::Control)?;
    let projected: SourceProtectedProbeFailure =
        SourceProtectedProbeFailure::from_run_failure(failure);
    assert_eq!(
        projected.source_policy_error(),
        Some(SourcePolicyError::ConfigurationChanged)
    );
    assert!(projected.retained_configuration().is_none());
    assert!(projected.retained_first().is_none());
    assert!(projected.admission_cleanup_labels().is_none());
    assert_eq!(run.work.calls, [1, 0, 1, 0]);
    assert_eq!(run.work.after.end, Some(End::Failure));
    assert_eq!(run.work.last_failure, Some(Failed::from(cause)));
    assert_eq!(run.work.original_captures.is_some(), received_reply);
    assert_eq!(
        (
            run.work.after.transactions,
            run.work.after.refusals,
            run.work.after.observations,
            run.work.after.contexts
        ),
        (1, 0, 2, 1)
    );
    let current: SourceConfigurationSnapshot = run
        .source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    assert!(current.same_configuration(&run.expected));
    assert_eq!(current.addresses().len(), 1);
    assert!(current.addresses().allows(COMPONENT_UDP));
    assert!(matches!(
        run.source.capture_ke_preview(),
        Err(SourcePolicyError::ConfigurationChanged)
    ));
    Ok(())
}

/// A prepared protected request cannot send after selecting equal-endpoint membership.
/// # Errors
/// Preserve actual setup, worker or joined receiving refusal.
#[test]
fn managed_protected_worker_refuses_membership_before_send() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let run: Run = run(&SLOT, &ADMISSION, Scenario::ProtectedMembershipBeforeSend)?;
    assert_protected_membership_refusal(run, false)
}

/// A retired protected reply cannot commit after selecting equal-endpoint membership.
/// The same operation with unchanged authority still publishes its joined report.
/// # Errors
/// Preserve actual setup, worker or joined receiving refusal.
/// # Panics
/// Reject a missing healthy send/receive, or a different configuration or report.
#[test]
fn managed_protected_worker_refuses_membership_before_reply_commit() -> Result<(), Failure> {
    static HEALTHY_SLOT: WorkerSlot = WorkerSlot::new();
    static HEALTHY_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    static REPLY_SLOT: WorkerSlot = WorkerSlot::new();
    static REPLY_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let healthy: Run = run(
        &HEALTHY_SLOT,
        &HEALTHY_ADMISSION,
        Scenario::ProtectedHealthy,
    )?;
    let completion: ReceivedCompletion = healthy
        .outcome
        .map_err(|failure: RunFailed| operation_primary(&failure))?;
    assert!(completion.summary().transmitted);
    #[cfg(windows)]
    {
        let receipt: ManagedProtectedReceipt =
            protected_receipt(&completion).ok_or(Failure::Control)?;
        assert!(
            receipt
                .application_native_clock_captures()
                .iter()
                .all(Option::is_none)
        );
        assert!(matches!(
            receipt.native_capture_span(),
            Err(crate::ProtectedNativeCaptureRefusal::Absent)
        ));
    }
    let report: SourceProtectedProbeReport = protected_report(completion)?;
    assert!(report.configuration().same_configuration(&healthy.expected));
    assert_eq!(report.leap_indicator(), 0);
    assert_eq!(healthy.work.calls, [1, 0, 1, 0]);
    assert_eq!(healthy.work.after.end, Some(End::Completed));
    assert!(healthy.work.original_captures.is_some());

    let refused: Run = run(
        &REPLY_SLOT,
        &REPLY_ADMISSION,
        Scenario::ProtectedMembershipBeforeReplyCommit,
    )?;
    assert_protected_membership_refusal(refused, true)
}

/// Direct Preview callers cannot convert the managed protected association.
/// # Errors
/// Preserve fixture, publication or genuine managed Preview refusal.
/// # Panics
/// Reject entropy or checkout on the wrong mode and any blanket Preview refusal.
#[test]
fn managed_protected_refuses_preview_downgrade_before_charging() -> Result<(), Failure> {
    let fixture: Issued = issued(Scenario::Healthy)?;
    let protected: Config = Config::from_managed_protected(
        fixture
            .authority
            .authorize_protected_ke(&fixture.configuration)
            .map_err(Failure::SourcePolicy)?,
    );
    with_owner(
        &protected,
        COMPONENT_UDP,
        |owner: &mut AssociationOwner<'_>, _control: &Control| {
            let before: Status = owner.status();
            let mut entropy_calls: usize = 0;
            assert!(matches!(
                owner.prepare_preview(|_: &mut [u8; 48]| {
                    entropy_calls += 1;
                    Ok(())
                }),
                Err(Failure::Control)
            ));
            assert_eq!(entropy_calls, 0);
            assert!(matches!(
                owner.preview_owner_for_test(),
                Err(Failure::Control)
            ));
            assert!(matches!(
                owner.reserve(RequestInput::Preview),
                Err(Failure::Control)
            ));
            assert_eq!(owner.status(), before);
            Ok(())
        },
    )?;
    let preview: Config = Config::from_managed_preview(
        fixture
            .source
            .capture_ke_preview()
            .map_err(Failure::SourcePolicy)?,
    );
    with_owner(
        &preview,
        COMPONENT_UDP,
        |owner: &mut AssociationOwner<'_>, _control: &Control| {
            let prepared: super::handoff::PreparedRequest<'_> =
                owner.prepare_preview(|output: &mut [u8; 48]| {
                    output.fill(0x42);
                    Ok(())
                })?;
            let history: ManagedPreviewHistory = prepared.finish_managed()?;
            assert!(
                history
                    .configuration()
                    .same_configuration(&fixture.configuration)
            );
            assert!(!history.summary().transmitted);
            Ok(())
        },
    )
}

/// Replacing the real definition during entropy refuses final publication without refunds.
/// # Errors
/// Preserve actual setup/worker refusal or absence of the intended operation failure.
/// # Panics
/// Reject substituted failure causes, lost charges or fabricated replacement history.
#[test]
fn managed_ke_preview_worker_entropy_replacement_retains_failure_and_charges() -> Result<(), Failure>
{
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let run: Run = run(&SLOT, &ADMISSION, Scenario::ReplaceDuringEntropy)?;
    let Err(RunFailed::Operation(failure)) = &run.outcome else {
        return Err(Failure::Control);
    };
    assert_eq!(
        failure.primary,
        Failure::SourcePolicy(SourcePolicyError::ConfigurationChanged)
    );
    assert!(failure.cleanup.is_none() && failure.admission_cleanup.is_none());
    assert_eq!(run.work.last_failure, Some(*failure));
    let Err(refusal): Result<SourceKePreviewReport, SourceKePreviewFailure> =
        SourceKePreviewReport::from_run(run.outcome, PowerObserverCleanup::default())
    else {
        return Err(Failure::Control);
    };
    assert_eq!(
        refusal.source_policy_error(),
        Some(SourcePolicyError::ConfigurationChanged)
    );
    assert_eq!(refusal.labels(), ("source-policy", "refused"));
    assert_eq!(refusal.primary_labels(), Some(("source-policy", "refused")));
    assert!(refusal.cleanup_labels().is_none());
    assert!(refusal.admission_cleanup_labels().is_none());
    assert!(refusal.retained_configuration().is_none());
    assert_eq!(
        format!("{refusal:?}"),
        r#"SourceKePreviewFailure { stage: "source-policy", cause: "refused", .. }"#
    );
    assert_eq!(
        refusal.to_string(),
        "source KE Preview refused: source-policy/refused"
    );
    assert_eq!(run.work.calls, [1, 1, 0, 0]);
    assert_eq!(
        (
            run.work.after.transactions,
            run.work.after.refusals,
            run.work.after.observations,
            run.work.after.contexts
        ),
        (1, 0, 2, 1)
    );
    assert_eq!(run.work.after.end, Some(End::Failure));
    let replacement: &SourceConfigurationSnapshot =
        run.work.replacement.as_ref().ok_or(Failure::Control)?;
    assert!(!replacement.same_configuration(&run.expected));
    assert!(
        run.source
            .configuration_snapshot()
            .map_err(Failure::SourcePolicy)?
            .as_ref()
            .is_some_and(
                |actual: &SourceConfigurationSnapshot| actual.same_configuration(replacement)
            )
    );
    Ok(())
}

/// A genuine association outside the issued UDP set refuses before Preview entropy.
/// # Errors
/// Preserve actual issuer/worker refusal or absence of the intended operation failure.
/// # Panics
/// Reject publication/sealing of the outside endpoint or lost failure/charge facts.
#[test]
fn managed_ke_preview_worker_outside_endpoint_never_enters_sealing() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let run: Run = run(&SLOT, &ADMISSION, Scenario::OutsideEndpoint)?;
    let Err(RunFailed::Operation(failure)) = run.outcome else {
        return Err(Failure::Control);
    };
    assert_eq!(
        failure.primary,
        Failure::SourcePolicy(SourcePolicyError::Foreign)
    );
    assert!(failure.cleanup.is_none() && failure.admission_cleanup.is_none());
    assert_eq!(run.work.last_failure, Some(failure));
    assert_eq!(run.work.calls, [1, 0, 0, 0]);
    assert_eq!(
        (
            run.work.after.transactions,
            run.work.after.refusals,
            run.work.after.observations,
            run.work.after.contexts
        ),
        (1, 0, 2, 0)
    );
    assert_eq!(run.work.after.end, Some(End::Failure));
    Ok(())
}

/// A real replacement after material preparation prevents association publication.
/// # Errors
/// Preserve actual issuer/worker refusal or absence of the intended operation failure.
/// # Panics
/// Reject stale publication, entropy entry, lost work or an unchanged issued revision.
#[test]
fn managed_ke_preview_worker_replacement_before_publication_never_enters_sealing()
-> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let run: Run = run(&SLOT, &ADMISSION, Scenario::ReplaceBeforePublication)?;
    let Err(RunFailed::Operation(failure)) = run.outcome else {
        return Err(Failure::Control);
    };
    assert_eq!(
        failure.primary,
        Failure::SourcePolicy(SourcePolicyError::ConfigurationChanged)
    );
    assert!(failure.cleanup.is_none() && failure.admission_cleanup.is_none());
    assert_eq!(run.work.last_failure, Some(failure));
    assert_eq!(run.work.calls, [1, 0, 0, 0]);
    assert_eq!(
        (
            run.work.after.transactions,
            run.work.after.refusals,
            run.work.after.observations,
            run.work.after.contexts
        ),
        (1, 0, 2, 0)
    );
    assert_eq!(run.work.after.end, Some(End::Failure));
    let replacement: &SourceConfigurationSnapshot =
        run.work.replacement.as_ref().ok_or(Failure::Control)?;
    assert!(!replacement.same_configuration(&run.expected));
    Ok(())
}

/// Replacement before worker publication cannot relabel the subsequent joined history.
/// # Errors
/// Preserve actual issuer, worker, receiver or postcommit replacement refusal.
/// # Panics
/// Reject revised historical context, UDP effects or missing completed state.
#[test]
fn managed_ke_preview_worker_postcommit_replacement_preserves_original_history()
-> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let run: Run = run(&SLOT, &ADMISSION, Scenario::ReplaceAfterCommit)?;
    assert!(run.outcome.is_ok());
    let completion: ReceivedCompletion = run
        .outcome
        .map_err(|failure: RunFailed| operation_primary(&failure))?;
    let newer: &SourceConfigurationSnapshot =
        run.work.replacement.as_ref().ok_or(Failure::Control)?;
    assert!(!newer.same_configuration(&run.expected));
    assert_history(completion, &run.expected, (1, 12, 140))?;
    assert!(
        run.source
            .capture_ke_preview()
            .map_err(Failure::SourcePolicy)?
            .snapshot()
            .same_configuration(newer)
    );
    assert_eq!(run.work.calls, [1, 1, 0, 0]);
    assert_eq!(run.work.after.end, Some(End::Completed));
    Ok(())
}

/// Direct managed protected-entry attempts refuse before adapter setup or ledger spending.
/// # Errors
/// Preserve actual checked issuance, publication and legal input construction refusal.
/// # Panics
/// Reject a bypass through either protected representation or any pre-refusal debit.
#[test]
fn managed_ke_preview_direct_protected_entries_refuse_without_spending() -> Result<(), Failure> {
    let fixture: Issued = issued(Scenario::Healthy)?;
    let config: Config = Config::from_managed_preview(
        fixture
            .source
            .capture_ke_preview()
            .map_err(Failure::SourcePolicy)?,
    );
    with_owner(
        &config,
        COMPONENT_UDP,
        |owner: &mut AssociationOwner<'_>, control: &Control| {
            let before: Status = owner.status();
            assert_eq!(before.phase, RequestPhase::Idle);
            assert_eq!(
                (
                    before.attempts,
                    before.frames,
                    before.bytes,
                    before.available,
                    before.used,
                    before.uids
                ),
                (32, 32, 131_072, 1, 0, 0)
            );
            assert_eq!(owner.check_context(control), Err(Failure::Control));
            assert_eq!(owner.status(), before);
            assert!(matches!(
                owner.reserve(RequestInput::Preview),
                Err(Failure::Control)
            ));
            assert_eq!(owner.status(), before);
            let inputs: [RequestInput; 2] = protected_inputs()?;
            for input in inputs {
                assert!(matches!(owner.reserve(input), Err(Failure::Control)));
                assert_eq!(owner.status(), before);
            }
            Ok(())
        },
    )?;
    assert!(matches!(
        fixture.source.policy_snapshot(fixture.allowed),
        Err(SourcePolicyError::UnknownEndpoint)
    ));
    Ok(())
}

/// Existing diagnostic Preview and explicit protected mode remain legal direct neighbors.
/// # Errors
/// Preserve checked diagnostic configuration and exercised real owner/ledger refusals.
/// # Panics
/// Reject a blanket protected-entry ban or an altered finite checkout charge.
#[test]
fn managed_ke_preview_direct_protected_entries_keep_diagnostic_neighbors() -> Result<(), Failure> {
    let preview: Config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    assert_protected_neighbor(&preview)?;
    let arguments: [OsString; 3] = [
        OsString::from("127.0.0.1:4460"),
        OsString::from("Time.Example"),
        OsString::from("--protected-datagram"),
    ];
    let protected: Config = Config::from_arguments(arguments.into_iter())?;
    assert_protected_neighbor(&protected)
}

/// Exercise same-Control attachment and the distinct managed and diagnostic finalizers.
/// # Errors
/// Preserve actual issuer, publication and preparation refusals before finalization.
/// # Panics
/// Reject foreign attachment, diagnostic publication of managed work or a blanket finalizer ban.
#[test]
fn managed_ke_preview_ordinary_finish_refuses_with_diagnostic_neighbor() -> Result<(), Failure> {
    let fixture: Issued = issued(Scenario::Healthy)?;
    let managed: Config = Config::from_managed_preview(
        fixture
            .source
            .capture_ke_preview()
            .map_err(Failure::SourcePolicy)?,
    );
    with_owner(
        &managed,
        COMPONENT_UDP,
        |owner: &mut AssociationOwner<'_>, control: &Control| {
            let raw_keys: DirectionalKeys =
                DirectionalKeys::new(Zeroizing::new([0x11_u8; 32]), Zeroizing::new([0x22_u8; 32]));
            let raw_cookies: Vec<Zeroizing<Vec<u8>>> = vec![Zeroizing::new(vec![0xa5_u8; 12])];
            let raw: super::handoff::PreparedRequest<'_> = super::handoff::prepare(
                control,
                &raw_keys,
                &raw_cookies,
                |bytes: &mut [u8; 48]| {
                    bytes.fill(0x42_u8);
                    Ok(())
                },
            )?;
            assert!(matches!(raw.finish(), Err(Failure::Control)));

            let foreign_control: Control = Control::new(control.origin)?;
            foreign_control.publish_ke()?;
            let before: Status = owner.status();
            let attachments: [(&Control, bool); 2] = [(&foreign_control, false), (control, true)];
            for (packet_control, same_owner) in attachments {
                let raw: super::handoff::PreparedRequest<'_> = super::handoff::prepare(
                    packet_control,
                    &raw_keys,
                    &raw_cookies,
                    |bytes: &mut [u8; 48]| {
                        bytes.fill(0x42_u8);
                        Ok(())
                    },
                )?;
                let origin: super::association::PreviewOwner<'_> =
                    owner.preview_owner_for_test()?;
                assert!(matches!(
                    (same_owner, raw.bind_owner(origin)),
                    (false, Err(Failure::Control)) | (true, Ok(_))
                ));
            }
            assert_eq!(owner.status(), before);
            assert_eq!(foreign_control.with_published(|_| Ok(())), Ok(()));
            assert_eq!(control.with_published(|_| Ok(())), Ok(()));

            let prepared: super::handoff::PreparedRequest<'_> =
                owner.prepare_preview(|bytes: &mut [u8; 48]| {
                    bytes.fill(0x42_u8);
                    Ok(())
                })?;
            assert!(matches!(prepared.finish(), Err(Failure::Control)));
            assert_eq!(control.with_published(|_| Ok(())), Ok(()));
            Ok(())
        },
    )?;
    let diagnostic: Config = Config::new("127.0.0.1:4460".into(), "Time.Example".into())?;
    with_owner(
        &diagnostic,
        COMPONENT_UDP,
        |owner: &mut AssociationOwner<'_>, control: &Control| {
            let duplicate: super::association::PreviewOwner<'_> = owner.preview_owner_for_test()?;
            let prepared: super::handoff::PreparedRequest<'_> =
                owner.prepare_preview(|bytes: &mut [u8; 48]| {
                    bytes.fill(0x42_u8);
                    Ok(())
                })?;
            assert!(matches!(
                prepared.bind_owner(duplicate),
                Err(Failure::Control)
            ));
            assert_eq!(control.with_published(|_| Ok(())), Ok(()));
            Ok(())
        },
    )?;
    with_owner(
        &diagnostic,
        COMPONENT_UDP,
        |owner: &mut AssociationOwner<'_>, _control: &Control| {
            let prepared: super::handoff::PreparedRequest<'_> =
                owner.prepare_preview(|bytes: &mut [u8; 48]| {
                    bytes.fill(0x42_u8);
                    Ok(())
                })?;
            let summary: Summary = prepared.finish()?;
            assert_eq!(
                (summary.cookies, summary.cookie_bytes, summary.packet_bytes),
                (1, 12, 140)
            );
            assert!(!summary.transmitted);
            Ok(())
        },
    )
}

/// Stop on the original scope after sealing must refuse the final managed Preview.
/// # Errors
/// Preserve actual issued-source, publication, preparation or healthy commit refusal.
/// # Panics
/// Reject historical publication after Stop, lost charges or a healthy refusal.
#[test]
fn managed_ke_preview_stop_after_sealing_refuses_final_commit() -> Result<(), Failure> {
    let fixture: Issued = issued(Scenario::Healthy)?;
    let config: Config = Config::from_managed_preview(
        fixture
            .source
            .capture_ke_preview()
            .map_err(Failure::SourcePolicy)?,
    );
    for stop_before_commit in [true, false] {
        with_owner(
            &config,
            COMPONENT_UDP,
            |owner: &mut AssociationOwner<'_>, control: &Control| {
                let prepared: super::handoff::PreparedRequest<'_> =
                    owner.prepare_preview(|bytes: &mut [u8; 48]| {
                        bytes.fill(0x42_u8);
                        Ok(())
                    })?;
                let charged: Status = owner.status();
                assert_eq!(
                    (charged.attempts, charged.available, charged.used),
                    (31, 1, 0)
                );
                assert_eq!(control.with_published(|_| Ok(())), Ok(()));
                if stop_before_commit {
                    let stop: StopHandle = StopHandle {
                        scope: Arc::clone(&control.stop_scope),
                    };
                    assert_eq!(stop.request_stop(), Ok(StopDisposition::Latched));
                    assert!(
                        matches!(prepared.finish_managed(), Err(Failure::Cancelled)),
                        "original Stop after sealing must refuse managed Preview history"
                    );
                    assert!(matches!(
                        *control.phase.lock().map_err(|_| Failure::Control)?,
                        super::Phase::Published
                    ));
                } else {
                    let history: ManagedPreviewHistory = prepared.finish_managed()?;
                    let summary: &Summary = history.summary();
                    assert!(
                        history
                            .configuration()
                            .same_configuration(&fixture.configuration)
                    );
                    assert_eq!(
                        (summary.cookies, summary.cookie_bytes, summary.packet_bytes),
                        (1, 12, 140)
                    );
                    assert!(!summary.transmitted);
                    assert_eq!(control.with_published(|_| Ok(())), Err(Failure::Control));
                }
                assert_eq!(owner.status(), charged);
                assert!(owner.last_receipt().is_none());
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Select when the same checked alias request delivers its restriction.
#[derive(Clone, Copy)]
enum AliasRestrictionTiming {
    /// Restrict the endpoint after preparation and before final admission.
    BeforeCommit,
    /// Restrict the endpoint after the actual final admission.
    AfterCommit,
}

/// One actual prepared Preview observes only its selected endpoint at final commit.
/// # Errors
/// Preserve genuine policy/association setup or healthy completion failures.
/// # Panics
/// Fail on a restriction bypass, transitive refusal, renewed budget or rewritten history.
fn check_managed_preview_alias_restriction(
    code: u32,
    udp: SocketAddr,
    timing: AliasRestrictionTiming,
) -> Result<(), Failure> {
    let interval: Duration = Duration::from_millis(1);
    let limits: SourcePolicyLimits =
        SourcePolicyLimits::new(2, 1, interval, Duration::from_millis(4))
            .map_err(Failure::SourcePolicy)?;
    let mut authority: SourcePolicyAuthority =
        crate::source_policy::isolated_authority(limits).map_err(Failure::SourcePolicy)?;
    let source: SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
    let alias: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    let tls: SocketAddr = SocketAddr::from((Ipv4Addr::LOCALHOST, 4460));
    let target: KePreviewTarget = KePreviewTarget::new(tls, "Time.Example")
        .map_err(|_: KePreviewTargetError| Failure::Arguments)?;
    let addresses: crate::SourceAddressSet =
        crate::SourceAddressSet::new(&[COMPONENT_UDP, ALTERNATE_UDP])
            .map_err(Failure::SourcePolicy)?;
    let original: SourceConfigurationSnapshot = authority
        .install_ke_preview_configuration(&source, addresses, target)
        .map_err(Failure::SourcePolicy)?;
    let alias_addresses: crate::SourceAddressSet =
        crate::SourceAddressSet::new(&[COMPONENT_UDP]).map_err(Failure::SourcePolicy)?;
    let _alias_configuration: SourceConfigurationSnapshot = authority
        .install_source_configuration(&alias, alias_addresses)
        .map_err(Failure::SourcePolicy)?;
    let binding: SourceBinding = alias.bind(COMPONENT_UDP).map_err(Failure::SourcePolicy)?;
    let now: Instant = Instant::now();
    let floor: Instant = now.checked_add(interval).ok_or(Failure::Deadline)?;
    let request: Arc<()> = Arc::new(());
    let mut pending: FixtureRequest =
        fixture_send(&binding, &request, now).map_err(Failure::SourcePolicy)?;
    let baseline: SourcePolicySnapshot = source
        .policy_snapshot(COMPONENT_UDP)
        .map_err(Failure::SourcePolicy)?;
    assert_eq!(baseline.endpoint().floor(), Some(floor));
    assert!(!baseline.endpoint().refused());

    let config: Config =
        Config::from_managed_preview(source.capture_ke_preview().map_err(Failure::SourcePolicy)?);
    with_owner(
        &config,
        udp,
        |owner: &mut AssociationOwner<'_>, control: &Control| {
            let prepared: super::handoff::PreparedRequest<'_> =
                owner.prepare_preview(|bytes: &mut [u8; 48]| {
                    bytes.fill(0x42_u8);
                    Ok(())
                })?;
            let charged: Status = owner.status();
            assert_eq!(
                (charged.attempts, charged.available, charged.used),
                (31, 1, 0)
            );
            let before_commit: bool = matches!(timing, AliasRestrictionTiming::BeforeCommit);
            if before_commit {
                fixture_control(&binding, &mut pending, code, now)
                    .map_err(Failure::SourcePolicy)?;
            }
            let result: Result<ManagedPreviewHistory, Failure> = prepared.finish_managed();
            if !before_commit {
                fixture_control(&binding, &mut pending, code, now)
                    .map_err(Failure::SourcePolicy)?;
            }
            if before_commit && udp == COMPONENT_UDP {
                assert!(
                    matches!(
                        result,
                        Err(Failure::SourcePolicy(SourcePolicyError::Disabled))
                    ),
                    "current shared-endpoint restriction must veto Preview commit"
                );
                assert_eq!(control.with_published(|_| Ok(())), Ok(()));
            } else {
                let history: ManagedPreviewHistory = result?;
                let summary: &Summary = history.summary();
                assert!(history.configuration().same_configuration(&original));
                assert_eq!(
                    (summary.cookies, summary.cookie_bytes, summary.packet_bytes),
                    (1, 12, 140)
                );
                assert!(!summary.transmitted);
                assert_eq!(control.with_published(|_| Ok(())), Err(Failure::Control));
            }
            assert_eq!(owner.status(), charged);
            Ok(())
        },
    )?;

    assert_alias_restriction_state(
        &source,
        &binding,
        &original,
        baseline.source().revision(),
        floor,
    )
}

/// Verify the source and shared endpoint records after the alias control.
/// # Errors
/// Preserve actual snapshot refusal.
/// # Panics
/// Fail on transitive source refusal, shortened floor or a new independent slot.
fn assert_alias_restriction_state(
    source: &SourceHandle,
    binding: &SourceBinding,
    original: &SourceConfigurationSnapshot,
    original_source_revision: u64,
    floor: Instant,
) -> Result<(), Failure> {
    let current: SourceConfigurationSnapshot = source
        .configuration_snapshot()
        .map_err(Failure::SourcePolicy)?
        .ok_or(Failure::Control)?;
    assert!(current.same_configuration(original));
    let policy: SourcePolicySnapshot = source
        .policy_snapshot(COMPONENT_UDP)
        .map_err(Failure::SourcePolicy)?;
    assert!(!policy.source().refused());
    assert_eq!(policy.source().floor(), None);
    assert_eq!(policy.source().revision(), original_source_revision);
    assert!(policy.endpoint().refused());
    assert_eq!(policy.endpoint().floor(), Some(floor));
    let alias_policy: SourcePolicySnapshot =
        binding.policy_snapshot().map_err(Failure::SourcePolicy)?;
    assert!(alias_policy.source().refused());
    assert_eq!(alias_policy.source().floor(), Some(floor));
    assert!(matches!(
        source.policy_snapshot(ALTERNATE_UDP),
        Err(SourcePolicyError::UnknownEndpoint)
    ));
    Ok(())
}

/// Exercise both restriction codes against both selected endpoints on either side of commit.
/// # Errors
/// Preserve the first unsuccessful component history.
#[test]
fn managed_ke_preview_alias_endpoint_restriction_preserves_commit_history() -> Result<(), Failure> {
    let codes: [u32; 2] = [u32::from_be_bytes(*b"DENY"), u32::from_be_bytes(*b"RSTR")];
    let timings: [AliasRestrictionTiming; 2] = [
        AliasRestrictionTiming::BeforeCommit,
        AliasRestrictionTiming::AfterCommit,
    ];
    for code in codes {
        for udp in [COMPONENT_UDP, ALTERNATE_UDP] {
            for timing in timings {
                check_managed_preview_alias_restriction(code, udp, timing)?;
            }
        }
    }
    Ok(())
}
