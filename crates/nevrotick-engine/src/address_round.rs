// SPDX-License-Identifier: GPL-2.0-only
//! One finite, sequential laboratory acquisition across a frozen address set.
//!
//! This owner reuses the existing actual socket and request machinery, but never
//! combines endpoints into the same-peer series, a fit, a source vote or Core
//! history. A reply is unauthenticated transport evidence only. A separate
//! laboratory entry admits one owned resolver answer and one later round.
//! On Windows its source owner can select the system DNS address producer.

#[path = "address_round/cadence.rs"]
pub mod cadence;
#[path = "address_round/progress.rs"]
mod progress;
#[path = "address_round/refresh.rs"]
mod refresh;

pub use progress::AddressAttemptWindow;
pub use refresh::AddressRoundRefreshOutcome;

use std::{
    fmt,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};

use garde::Validate;
use ntp_wire::FrameLimits;
use tokio::{
    sync::watch,
    time::{Instant as TokioInstant, sleep_until},
};

use super::{
    SerialReadWindow, SeriesWake, drive_serial_read, next_series_wake, refresh_slot, series_packets,
};
use crate::source_policy::{RoundBindings, SourceContext, SourceMode};
use crate::{
    ConfirmedSendTiming, Control, ControlHandle, ControlSchedule, FailureSummary, IoCause,
    IoOutcome, LiveSlot, MAX_TIMEOUT, PACKET_BYTES, PilotError, RECEIVE_BYTES, RunClockContext,
    SlotReport, Status, TerminalOutcome, TimerAction, attempt_send, finish_timer, latest,
    prepare_slot, start_timer,
};
use progress::Progress;

/// Fixed laboratory candidate capacity, matching the existing bounded slot indices.
const CAPACITY: usize = 3;

/// Bounded rejection categories; never retain or format input endpoints.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressRoundConfigError {
    /// The input contains zero or more than three destinations.
    Count,
    /// A destination is not unscoped loopback with a nonzero port.
    InvalidPeer,
    /// Two destinations denote the same admitted endpoint.
    DuplicatePeer,
    /// Durations are zero, exceed the lab ceiling or cannot reserve all attempts.
    InvalidTimeout,
}

impl fmt::Display for AddressRoundConfigError {
    /// Format only the closed category, without configuration payloads.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Count => "invalid address-round candidate count",
            Self::InvalidPeer => "invalid address-round endpoint",
            Self::DuplicatePeer => "duplicate address-round endpoint",
            Self::InvalidTimeout => "invalid address-round duration budget",
        })
    }
}

impl std::error::Error for AddressRoundConfigError {}

/// Borrow raw inputs until their complete, bounded rule succeeds.
#[derive(Validate)]
struct ConfigCandidate<'a> {
    /// One shared predicate owns count, endpoint identity and related durations.
    #[garde(custom(config_rule))]
    values: (&'a [SocketAddr], Duration, Duration),
}

/// Classify raw configuration before allocation or any external effect.
fn config_issue(
    (peers, request, total): (&[SocketAddr], Duration, Duration),
) -> Option<AddressRoundConfigError> {
    if peers.is_empty() || peers.len() > CAPACITY {
        return Some(AddressRoundConfigError::Count);
    }
    for (position, peer) in peers.iter().enumerate() {
        if !crate::lab_peer_is_valid(*peer) {
            return Some(AddressRoundConfigError::InvalidPeer);
        }
        if peers
            .get(..position)
            .is_none_or(|earlier| earlier.contains(peer))
        {
            return Some(AddressRoundConfigError::DuplicatePeer);
        }
    }
    let Ok(count) = u32::try_from(peers.len()) else {
        return Some(AddressRoundConfigError::Count);
    };
    if request.is_zero()
        || total.is_zero()
        || total > MAX_TIMEOUT
        || request
            .checked_mul(count)
            .is_none_or(|reserved| reserved > total)
    {
        return Some(AddressRoundConfigError::InvalidTimeout);
    }
    None
}

/// Adapt mandatory admission to Garde; rejected reports may allocate temporarily.
/// # Errors
/// Reject with one fixed message independent of configuration contents.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Garde custom rules require borrowed raw fields and their unit context"
)]
fn config_rule(values: &(&[SocketAddr], Duration, Duration), (): &()) -> garde::Result {
    if config_issue(*values).is_none() {
        Ok(())
    } else {
        Err(garde::Error::new("invalid address-round configuration"))
    }
}

/// Checked, immutable input order for one permitted laboratory round.
///
/// No default, clone, reset or mutable-candidate API exists. Calling the constructor
/// again does not supply production cross-round authority or refill its budgets.
/// ```compile_fail,E0616
/// use nevrotick_engine::AddressRoundConfig;
/// fn mutate(mut plan: AddressRoundConfig) { plan.peers.clear(); }
/// ```
/// ```compile_fail,E0451
/// use nevrotick_engine::AddressRoundConfig;
/// fn bypass(base: AddressRoundConfig) {
///     let _ = AddressRoundConfig { request_timeout: std::time::Duration::ZERO, ..base };
/// }
/// ```
/// ```compile_fail,E0599
/// use nevrotick_engine::AddressRoundConfig;
/// let _ = AddressRoundConfig::default();
/// ```
pub struct AddressRoundConfig {
    /// At most three distinct checked destinations, in original admission order.
    peers: Vec<SocketAddr>,
    /// Positive duration reserved for every candidate by the constructor.
    request_timeout: Duration,
    /// Original whole-operation budget; repeated events cannot extend it.
    round_timeout: Duration,
}

impl AddressRoundConfig {
    /// Admit the borrowed input before one bounded copy; perform no I/O.
    /// # Errors
    /// Reject invalid count/endpoints or insufficient total duration.
    ///
    /// ```
    /// use nevrotick_engine::{AddressRoundConfig, AddressRoundConfigError};
    /// use std::{net::SocketAddr, time::Duration};
    /// let peers = [SocketAddr::from(([127,0,0,1],41001)),
    ///              SocketAddr::from(([127,0,0,1],41002))];
    /// assert!(AddressRoundConfig::new(&peers, Duration::from_millis(20),
    ///                                Duration::from_millis(40)).is_ok());
    /// assert!(matches!(AddressRoundConfig::new(&peers, Duration::from_millis(20),
    ///                    Duration::from_millis(39)), Err(AddressRoundConfigError::InvalidTimeout)));
    /// ```
    pub fn new(
        peers: &[SocketAddr],
        request_timeout: Duration,
        round_timeout: Duration,
    ) -> Result<Self, AddressRoundConfigError> {
        let candidate = ConfigCandidate {
            values: (peers, request_timeout, round_timeout),
        };
        candidate.validate().map_err(|_| {
            config_issue(candidate.values).unwrap_or(AddressRoundConfigError::InvalidTimeout)
        })?;
        Ok(Self {
            peers: peers.to_vec(),
            request_timeout,
            round_timeout,
        })
    }
}

impl fmt::Debug for AddressRoundConfig {
    /// Configuration debugging does not disclose addresses or durations.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AddressRoundConfig { .. }")
    }
}

/// A dormant fixed round bound to one exact installed source configuration.
#[must_use]
pub struct ConfiguredAddressRound {
    /// Original checked destinations and durations.
    config: AddressRoundConfig,
    /// Genuine catalogue custody for every original destination.
    bindings: RoundBindings,
}

impl fmt::Debug for ConfiguredAddressRound {
    /// Keep configuration and bindings private in diagnostics.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ConfiguredAddressRound { .. }")
    }
}

impl ConfiguredAddressRound {
    /// Consume this binding to prepare one round before the caller's original
    /// absolute monotonic cutoff. Preparation owns one entropy fill and creates
    /// no socket or runtime. The prepared round retains this cutoff.
    /// # Errors
    /// Return `Ok(None)` if the cutoff has elapsed before entropy admission.
    /// Otherwise preserve changed binding, unavailable policy custody, entered
    /// runtime and entropy/token refusals.
    pub fn prepare_before(
        self,
        cutoff: Instant,
    ) -> Result<Option<(PreparedAddressRound, ControlHandle)>, PilotError> {
        self.prepare_before_with_entropy(cutoff, |entropy| {
            getrandom::fill(entropy).map_err(|_| PilotError::Entropy)
        })
    }

    /// Recheck the bound context and sample fresh time before the sole fill.
    /// # Errors
    /// Preserve the same typed refusals as the public preparation entry.
    fn prepare_before_with_entropy(
        self,
        cutoff: Instant,
        fill: impl FnOnce(&mut [u8; 24]) -> Result<(), PilotError>,
    ) -> Result<Option<(PreparedAddressRound, ControlHandle)>, PilotError> {
        if Instant::now() >= cutoff {
            return Ok(None);
        }
        self.bindings
            .check_current()
            .map_err(PilotError::SourcePolicy)?;
        require_unentered_runtime()?;
        if Instant::now() >= cutoff {
            return Ok(None);
        }
        prepare_in_context(self.config, Some(self.bindings), Some(cutoff), fill).map(Some)
    }
}

/// By construction the private observer only receives this round's real control handle.
#[cfg(test)]
type TestAddressRoundObserver = dyn Fn(super::TestFinalGuardEvent, &ControlHandle) + Send + Sync;

/// Consume-once entropy and control ownership, without prepared sockets.
/// ```compile_fail,E0382
/// use nevrotick_engine::{PreparedAddressRound, ControlSchedule, execute_address_round};
/// fn reuse(plan: PreparedAddressRound, schedule: &ControlSchedule) {
///     let _ = execute_address_round(plan, schedule);
///     let _ = execute_address_round(plan, schedule);
/// }
/// ```
pub struct PreparedAddressRound {
    /// Actual source-owned batch, or the explicitly retained unmanaged API.
    source_policy: Option<RoundBindings>,
    /// Original checked input order and budgets, moved from its constructor.
    config: AddressRoundConfig,
    /// Original absolute monotonic cutoff of the configured fixed round, when supplied.
    original_cutoff: Option<Instant>,
    /// Exactly three independently validated opaque tokens; unused positions stay inert.
    packets: [[u8; PACKET_BYTES]; CAPACITY],
    /// One coalesced control stream for the whole round.
    control: watch::Receiver<Control>,
    /// Internal sender prevents external-handle drop from ending or spinning the round.
    handle: ControlHandle,
    /// One optional precredited laboratory successor.
    refresh: Option<refresh::QueryPlan>,
    /// Test-only observation of a selected slot's actual guarded effects.
    #[cfg(test)]
    test_final_guard_observer: Option<Arc<TestAddressRoundObserver>>,
    /// Test-only omission of one original terminal time at the receiving boundary.
    #[cfg(test)]
    test_withhold_terminal_time_at: Option<u8>,
}

impl PreparedAddressRound {
    /// Start report construction with the context of these original bindings.
    fn empty_report(&self) -> AddressRoundReport {
        let source_context: Option<SourceContext> = self
            .source_policy
            .as_ref()
            .map(RoundBindings::source_context)
            .cloned();
        AddressRoundReport::empty(source_context)
    }
}

impl fmt::Debug for PreparedAddressRound {
    /// Never expose packets, controls or destination inputs.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PreparedAddressRound { .. }")
    }
}

/// Consume one checked plan, reading exactly 24 entropy bytes once and no socket.
/// # Errors
/// Reject an entered runtime, failed entropy or zero/duplicate tokens without retry.
pub fn prepare_address_round(
    config: AddressRoundConfig,
) -> Result<(PreparedAddressRound, ControlHandle), PilotError> {
    prepare_with_entropy(config, |entropy| {
        getrandom::fill(entropy).map_err(|_| PilotError::Entropy)
    })
}

impl crate::SourceHandle {
    /// Bind one dormant fixed round to an exact installed source configuration.
    /// The snapshot and the checked order are admitted under the same guard as
    /// permanent catalogue slot publication. There is no entropy or I/O.
    /// # Errors
    /// Refuse a foreign owner, an obsolete revision, a plan outside the installed
    /// definition or selected order, unavailable custody or exhausted capacity.
    /// Refusal does not reserve endpoint slots.
    pub fn address_round_for_configuration(
        &self,
        expected: &crate::SourceConfigurationSnapshot,
        config: AddressRoundConfig,
    ) -> Result<ConfiguredAddressRound, crate::SourcePolicyError> {
        let bindings: RoundBindings = self.bind_round_for_configuration(expected, &config.peers)?;
        Ok(ConfiguredAddressRound { config, bindings })
    }

    /// Prepare one fixed round under this original stable logical source.
    /// Bindings are permanent after successful atomic catalogue admission, even
    /// if later entropy/preparation fails. No socket or send starts here.
    /// # Errors
    /// Preserve original binding, entered-runtime and entropy/token refusals.
    /// ```
    /// use nevrotick_engine::{AddressRoundConfig, ControlHandle, PilotError,
    ///     PreparedAddressRound, SourceHandle};
    /// fn prepare(source: &SourceHandle, config: AddressRoundConfig)
    ///     -> Result<(PreparedAddressRound, ControlHandle), PilotError> {
    ///     source.prepare_address_round(config)
    /// }
    /// ```
    pub fn prepare_address_round(
        &self,
        config: AddressRoundConfig,
    ) -> Result<(PreparedAddressRound, ControlHandle), PilotError> {
        let bindings = self
            .bind_round(&config.peers)
            .map_err(PilotError::SourcePolicy)?;
        prepare_with_policy(config, Some(bindings), |entropy| {
            getrandom::fill(entropy).map_err(|_| PilotError::Entropy)
        })
    }
}

/// Private causal entropy seam; production always uses the actual single OS fill.
/// # Errors
/// Preserve original context/entropy/token errors before constructing controls.
fn prepare_with_entropy(
    config: AddressRoundConfig,
    fill: impl FnOnce(&mut [u8; 24]) -> Result<(), PilotError>,
) -> Result<(PreparedAddressRound, ControlHandle), PilotError> {
    prepare_with_policy(config, None, fill)
}

/// Retain the actual issued policy through the unchanged one-fill preparation.
/// # Errors
/// Preserve original preparation failures; successful catalogue admission is not undone.
fn prepare_with_policy(
    config: AddressRoundConfig,
    source_policy: Option<RoundBindings>,
    fill: impl FnOnce(&mut [u8; 24]) -> Result<(), PilotError>,
) -> Result<(PreparedAddressRound, ControlHandle), PilotError> {
    require_unentered_runtime()?;
    prepare_in_context(config, source_policy, None, fill)
}

/// Refuse nested execution or preparation without creating a runtime.
/// # Errors
/// Preserve the original entered-context refusal.
fn require_unentered_runtime() -> Result<(), PilotError> {
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(PilotError::EnteredRuntime);
    }
    Ok(())
}

/// Construct the one prepared owner after the caller's admission checks.
/// # Errors
/// Preserve entropy or token formation errors without retry.
fn prepare_in_context(
    config: AddressRoundConfig,
    source_policy: Option<RoundBindings>,
    original_cutoff: Option<Instant>,
    fill: impl FnOnce(&mut [u8; 24]) -> Result<(), PilotError>,
) -> Result<(PreparedAddressRound, ControlHandle), PilotError> {
    let mut entropy: [u8; 24] = [0; 24];
    fill(&mut entropy)?;
    let packets = series_packets(&entropy)?;
    let (sender, control) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let handle = ControlHandle { sender };
    Ok((
        PreparedAddressRound {
            source_policy,
            config,
            original_cutoff,
            packets,
            control,
            handle: handle.clone(),
            refresh: None,
            #[cfg(test)]
            test_final_guard_observer: None,
            #[cfg(test)]
            test_withhold_terminal_time_at: None,
        },
        handle,
    ))
}

/// Closed current round outcome, separate from historical attempt records.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressRoundEnd {
    /// A current logical-source refusal prevented this candidate's native setup.
    SourceRestricted,
    /// An actual live request retained a policy refusal without claiming its scope.
    Policy,
    /// An ordinary correlated header completed; authentication and eligibility remain absent.
    Reply,
    /// A correlated control/KoD ended this source round without address evasion.
    Control,
    /// Every candidate retired without an ordinary or control reply.
    Exhausted,
    /// Stop was admitted before the final serialized summary checkpoint.
    Stopped,
    /// Invalidation was admitted before the final serialized summary checkpoint.
    Stale,
    /// The original global deadline was reached; no new attempt may start.
    Deadline,
    /// A claimed attempt's cutoff elapsed before setup; no socket was started.
    SetupDeadline,
    /// A setup/invariant/cleanup error stopped the round; causes remain available.
    Failure,
}

/// Scope observed under the actual policy guard before candidate socket setup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressPolicyRefusalScope {
    /// The stable logical-source record refused; no alternative may evade it.
    Source,
    /// Only this exact endpoint refused; the next candidate remains independent.
    Endpoint,
}

/// Historical pre-socket refusal; common round/runtime work may already exist.
/// Private construction prevents callers from inventing a skipped completion.
/// ```compile_fail,E0451
/// use nevrotick_engine::{AddressPolicyRefusal, AddressPolicyRefusalScope};
/// let _forged = AddressPolicyRefusal {
///     index: 0,
///     scope: AddressPolicyRefusalScope::Endpoint,
/// };
/// ```
pub struct AddressPolicyRefusal {
    /// Exact original candidate position whose socket/send never started.
    index: u8,
    /// Original guarded observation, not reusable current permission.
    scope: AddressPolicyRefusalScope,
}

impl AddressPolicyRefusal {
    /// Return the original candidate position without admitting a successor.
    #[must_use]
    pub const fn index(&self) -> u8 {
        self.index
    }

    /// Borrow the captured refusal meaning without rereading current policy.
    #[must_use]
    pub const fn scope(&self) -> AddressPolicyRefusalScope {
        self.scope
    }
}

impl fmt::Debug for AddressPolicyRefusal {
    /// Keep endpoint, source identity and current policy private.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AddressPolicyRefusal { .. }")
    }
}

/// A configured candidate whose actual local bind could return no socket.
pub struct AddressBindRefusal {
    /// Original candidate position.
    index: u8,
    /// Bounded local-address refusal from that candidate's bind.
    cause: IoCause,
}

impl AddressBindRefusal {
    /// Return the original candidate position.
    #[must_use]
    pub const fn index(&self) -> u8 {
        self.index
    }

    /// Return the captured local cause. It describes only the original bind.
    #[must_use]
    pub const fn cause(&self) -> IoCause {
        self.cause
    }
}

/// One actual attempt, with its original destination and consume-once terminal report.
pub struct AddressAttempt {
    /// Checked destination consumed by this actual socket owner.
    peer: SocketAddr,
    /// Original claim clock reading and guarded request allowance.
    window: AddressAttemptWindow,
    /// Local monotonic reading after this socket's successful Tokio registration.
    registered_at: Instant,
    /// Historical terminal report; it is never promoted to source admission.
    report: SlotReport,
}

impl AddressAttempt {
    /// Return the original destination, not proof of source identity or independent voting.
    #[must_use]
    pub fn peer(&self) -> SocketAddr {
        self.peer
    }

    /// Borrow the actual historical terminal report without changing current authority.
    #[must_use]
    pub fn report(&self) -> &SlotReport {
        &self.report
    }

    /// Return the original scheduling window retained by this attempt.
    pub const fn window(&self) -> AddressAttemptWindow {
        self.window
    }

    /// Return ordered local send timing whose post-call capture ended strictly
    /// before this attempt's original exclusive cutoff.
    ///
    /// Missing timing leaves the original send disposition intact. This
    /// history establishes neither OS send timing nor a peer response window.
    #[must_use]
    pub fn confirmed_send_before_cutoff(&self) -> Option<ConfirmedSendTiming> {
        let timing: ConfirmedSendTiming = self.report.confirmed_send_timing()?;
        (timing.after_call()[1] < self.window.cutoff()).then_some(timing)
    }

    /// Return the local monotonic instant after this socket registered with Tokio.
    /// Registration alone establishes neither send entry nor a persistent attempt start.
    #[must_use]
    pub const fn registered_at(&self) -> Instant {
        self.registered_at
    }

    /// Return the same socket owner's first logical terminal transition.
    /// The local monotonic reading grants neither native completion nor a UTC mapping.
    #[must_use]
    pub const fn terminal_at(&self) -> Instant {
        self.report.terminal_at
    }
}

/// One candidate whose socket registered but whose terminal report was refused.
///
/// This preserves actual registration without granting a terminal timestamp,
/// send confirmation, or a persistent attempt identity.
///
/// ```compile_fail,E0616
/// use nevrotick_engine::AddressUnreportedAttempt;
/// fn relabel(mut attempt: AddressUnreportedAttempt) { attempt.index = 0; }
/// ```
pub struct AddressUnreportedAttempt {
    /// Exact candidate position under the original round cursor.
    index: u8,
    /// Checked destination bound to the registered socket.
    peer: SocketAddr,
    /// Original claim window, retained beside the unreported registration.
    window: AddressAttemptWindow,
    /// Original process-local reading after its successful registration.
    registered_at: Instant,
}

impl AddressUnreportedAttempt {
    /// Return the original candidate position.
    #[must_use]
    pub const fn index(&self) -> u8 {
        self.index
    }

    /// Return the original destination.
    #[must_use]
    pub const fn peer(&self) -> SocketAddr {
        self.peer
    }

    /// Return the scheduling window for this exact registered candidate.
    pub const fn window(&self) -> AddressAttemptWindow {
        self.window
    }

    /// Return the original local monotonic reading after registration.
    #[must_use]
    pub const fn registered_at(&self) -> Instant {
        self.registered_at
    }
}

/// Bounded owned output, returned after both timer jobs and the private runtime end.
pub struct AddressRoundReport {
    /// Original managed source context, including before any attempt.
    source_context: Option<SourceContext>,
    /// Whether the original acquisition driver was entered.
    driver_entered: bool,
    /// At most three actual pre-socket refusals, disjoint from terminal attempts.
    policy_refusals: Vec<AddressPolicyRefusal>,
    /// Local bind refusals, disjoint from policy refusals and terminal attempts.
    bind_refusals: Vec<AddressBindRefusal>,
    /// At most three actual terminal records in their original attempt order.
    attempts: Vec<AddressAttempt>,
    /// The round stops on a refused terminal transfer, leaving at most one.
    unreported_attempt: Option<AddressUnreportedAttempt>,
    /// Fresh final decision, which does not rewrite historical records.
    round_end: AddressRoundEnd,
    /// Original setup/invariant failure, kept beside any cleanup failures.
    primary: Option<PilotError>,
    /// Actual returned stop-timer cleanup failure, if any.
    stop_cleanup: Option<FailureSummary>,
    /// Actual returned invalidation-timer cleanup failure, if any.
    invalidate_cleanup: Option<FailureSummary>,
    /// Independent terminal outcome from the selected resolver path.
    refresh: Option<AddressRoundRefreshOutcome>,
    /// Whether a retired native worker remained in retained custody on return.
    native_refresh_pending: bool,
}

impl AddressRoundReport {
    /// Construct bounded receiving state before any driver entry or attempt.
    fn empty(source_context: Option<SourceContext>) -> Self {
        Self {
            source_context,
            driver_entered: false,
            policy_refusals: Vec::with_capacity(CAPACITY),
            bind_refusals: Vec::new(),
            attempts: Vec::with_capacity(CAPACITY),
            unreported_attempt: None,
            round_end: AddressRoundEnd::Exhausted,
            primary: None,
            stop_cleanup: None,
            invalidate_cleanup: None,
            refresh: None,
            native_refresh_pending: false,
        }
    }

    /// Issue one candidate only after the last transferred attempt has ended.
    /// A setup-only refusal does not replace that terminal observation. Exhaustion
    /// and the original deadline still end the round without a successor.
    /// # Errors
    /// Preserve clock and cursor failures. A reversal consumes the claim and
    /// leaves the cursor occupied, with no setup or change to earlier reports.
    fn next_candidate<'cursor, 'config>(
        &self,
        progress: &'cursor mut Progress<'config>,
        read: impl FnOnce(&[AddressAttempt]) -> Result<Instant, PilotError>,
    ) -> Result<Option<progress::Claim<'cursor, 'config>>, PilotError> {
        let Some(claim) = progress.claim_next(read(self.attempts())?)? else {
            return Ok(None);
        };
        if self
            .attempts()
            .last()
            .is_some_and(|previous: &AddressAttempt| {
                claim.window().claimed_at() < previous.terminal_at()
            })
        {
            return Err(PilotError::InternalState);
        }
        Ok(Some(claim))
    }

    /// Borrow the originally bound logical source, if this round was managed.
    /// The process-local identity is historical, even when no candidate started.
    #[must_use]
    pub const fn source_identity(&self) -> Option<&crate::SourceIdentity> {
        match &self.source_context {
            Some(context) => Some(context.identity()),
            None => None,
        }
    }

    /// Borrow the exact original configuration, if one was installed at binding.
    /// A later replacement does not change this snapshot or grant current authority.
    #[must_use]
    pub const fn source_configuration(&self) -> Option<&crate::SourceConfigurationSnapshot> {
        match &self.source_context {
            Some(context) => context.configuration(),
            None => None,
        }
    }

    /// Return whether the original acquisition driver was entered.
    /// An entered driver may return before registering any candidate.
    #[must_use]
    pub const fn driver_entered(&self) -> bool {
        self.driver_entered
    }

    /// Borrow historical attempts; addresses never become additional source votes.
    #[must_use]
    pub fn attempts(&self) -> &[AddressAttempt] {
        &self.attempts
    }

    /// Borrow the accepted registration whose terminal transfer was refused.
    /// Pre-registration refusals and successfully transferred attempts are
    /// retained by their separate report fields.
    #[must_use]
    pub const fn unreported_attempt(&self) -> Option<&AddressUnreportedAttempt> {
        self.unreported_attempt.as_ref()
    }

    /// Borrow genuine skipped-candidate facts; absent tail entries stay absent.
    #[must_use]
    pub fn policy_refusals(&self) -> &[AddressPolicyRefusal] {
        &self.policy_refusals
    }

    /// Borrow original local-address bind refusals in candidate order.
    #[must_use]
    pub fn bind_refusals(&self) -> &[AddressBindRefusal] {
        &self.bind_refusals
    }

    /// Return the original round outcome, including any failure during timer cleanup.
    /// Call `refresh()` for the independent successor disposition.
    #[must_use]
    pub fn end(&self) -> AddressRoundEnd {
        if self.stop_cleanup.is_some() || self.invalidate_cleanup.is_some() {
            AddressRoundEnd::Failure
        } else {
            self.round_end
        }
    }

    /// Return the serialized acquisition decision before independent timer cleanup.
    #[must_use]
    pub const fn round_end(&self) -> AddressRoundEnd {
        self.round_end
    }

    /// Return the original setup/invariant failure without losing cleanup facts.
    #[must_use]
    pub fn primary_error(&self) -> Option<PilotError> {
        self.primary
    }

    /// Return independent stop/invalidation cleanup facts in that fixed order.
    #[must_use]
    pub fn cleanup_errors(&self) -> [Option<FailureSummary>; 2] {
        [self.stop_cleanup, self.invalidate_cleanup]
    }

    /// Borrow the outcome of the explicitly selected resolver path.
    #[must_use]
    pub const fn refresh(&self) -> Option<&AddressRoundRefreshOutcome> {
        self.refresh.as_ref()
    }

    /// Observe retained native retirement custody at the time of this report.
    #[must_use]
    pub const fn native_refresh_pending(&self) -> bool {
        self.native_refresh_pending
    }

    /// Stop on the original failure without discarding any preceding completions.
    fn fail(mut self, error: PilotError) -> Self {
        self.round_end = AddressRoundEnd::Failure;
        self.primary = Some(error);
        self
    }
}

/// Classify current control and original time without changing retained history.
fn current_end(
    control: &mut watch::Receiver<Control>,
    deadline: Instant,
) -> Option<AddressRoundEnd> {
    let state = control.borrow_and_update();
    let end = end_at(*state, Instant::now(), deadline);
    drop(state);
    end
}

/// Retire a stopped, stale or expired round before starting driver work.
/// Preserve the disposition of a requested refresh without starting a lookup.
fn before_driver(
    prepared: &mut PreparedAddressRound,
    deadline: Instant,
) -> Option<AddressRoundReport> {
    let end: AddressRoundEnd = current_end(&mut prepared.control, deadline)?;
    let mut report: AddressRoundReport = prepared.empty_report();
    report.round_end = end;
    if prepared.refresh.is_some() {
        report.refresh = Some(AddressRoundRefreshOutcome::Retired(end));
    }
    Some(report)
}

/// Pure control/time classification shared by summary and the actual setup guard.
fn end_at(state: Control, now: Instant, deadline: Instant) -> Option<AddressRoundEnd> {
    if state.stop {
        Some(AddressRoundEnd::Stopped)
    } else if state.epoch != 0 {
        Some(AddressRoundEnd::Stale)
    } else if now >= deadline {
        Some(AddressRoundEnd::Deadline)
    } else {
        None
    }
}

/// Refresh retirement, then let the shared concrete sender own its sole final
/// control read guard. No nested watch read can deadlock behind a queued writer.
fn guarded_writable(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    writable: std::io::Result<()>,
    deadline: Instant,
) {
    let state = latest(control);
    refresh_slot(slot, state, Instant::now(), deadline);
    if !slot.done() {
        match writable {
            Ok(()) => {
                // This owner transfers the terminal slot alone and separately
                // samples its summary; no report/checkpoint pair is handed off.
                let _checkpoint = attempt_send(slot, deadline, control);
            }
            Err(error) => slot.finish(TerminalOutcome::Io(IoOutcome::Native(IoCause::capture(
                &error,
            )))),
        }
    }
}

/// Drive one actual request under the shared parser/commit and a serialized send guard.
/// Terminal completion returns unchanged; the caller separately resamples summary control.
async fn run_attempt(
    mut slot: LiveSlot,
    control: &mut watch::Receiver<Control>,
    deadline: Instant,
    limits: FrameLimits,
) -> LiveSlot {
    let mut buffer = [0; RECEIVE_BYTES];
    let timer = sleep_until(TokioInstant::from_std(deadline));
    tokio::pin!(timer);
    let mut open = true;
    loop {
        let mut state = latest(control);
        refresh_slot(&mut slot, state, Instant::now(), deadline);
        if slot.done() {
            return slot;
        }
        let wake = next_series_wake(&mut slot, &mut buffer, control, open, timer.as_mut()).await;
        state = latest(control);
        refresh_slot(&mut slot, state, Instant::now(), deadline);
        match wake {
            SeriesWake::SourcePolicy => {}
            SeriesWake::Control(value) => open = value,
            SeriesWake::Deadline => slot.expire(),
            SeriesWake::Writable(result) => guarded_writable(&mut slot, control, result, deadline),
            SeriesWake::Read(selected) => {
                let _state: Control = drive_serial_read(
                    &mut slot,
                    control,
                    selected,
                    &buffer,
                    limits,
                    SerialReadWindow {
                        deadline,
                        timer: timer.as_mut(),
                    },
                    state,
                )
                .await;
            }
        }
        if slot.done() {
            return slot;
        }
    }
}

/// Consume each exclusive claim through actual terminal socket/report transfer.
/// No successor can be claimed while a socket or an unfinished claim remains live.
async fn run_round(
    prepared: PreparedAddressRound,
    origin: Instant,
    deadline: Instant,
) -> AddressRoundReport {
    let bindings = prepared.source_policy.clone();
    run_round_with(
        prepared,
        origin,
        deadline,
        &mut |peer, packet, context, control, request_end, round_end| {
            if bindings.is_none() {
                return setup_address_request(
                    peer,
                    packet,
                    context,
                    control,
                    request_end,
                    round_end,
                );
            }
            let mode = candidate_mode(bindings.as_ref(), peer)?;
            setup_address_request_bound(
                peer,
                packet,
                context,
                control,
                request_end,
                round_end,
                mode,
            )
        },
        &mut |_, _| {},
    )
    .await
}

/// Fixed notification phases surrounding one serialized summary checkpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RoundCheckpoint {
    /// Historical record and socket transfer completed; current summary not sampled yet.
    Before,
    /// Current summary sampled; later control cannot retroactively revise it.
    After,
}

/// The exact candidate retired before it owned a registered socket.
#[derive(Clone, Copy)]
enum SetupRefusal {
    /// Current source or endpoint policy refused before binding.
    Policy(AddressPolicyRefusalScope),
    /// Its selected local address was unavailable at the actual bind.
    LocalBind(IoCause),
}

/// Actual setup either owns a socket or records why none was admitted.
enum SetupOutcome {
    /// Actual refusal without a live registered socket or any send.
    Refused(SetupRefusal),
    /// The sole actual bind/registration succeeded under the current guard.
    /// One bounded box avoids storing the large live socket state in a refusal.
    Ready(Box<LiveSlot>),
    /// Control or time prevented any socket setup for this claimed candidate.
    Retired(AddressRoundEnd),
}

/// Set up the actual sole native socket, without an experimental mapping declaration.
/// # Errors
/// Preserve original bind/nonblocking/local-address/registration failures.
fn setup_address_request(
    peer: SocketAddr,
    packet: [u8; PACKET_BYTES],
    context: Arc<RunClockContext>,
    control: &mut watch::Receiver<Control>,
    request_end: Instant,
    round_end: Instant,
) -> Result<SetupOutcome, PilotError> {
    setup_address_request_bound(
        peer,
        packet,
        context,
        control,
        request_end,
        round_end,
        SourceMode::UnmanagedLab,
    )
}

/// Derive one original candidate's issued custody; missing bindings never downgrade.
/// # Errors
/// Preserve canonical-key or foreign-batch refusal.
fn candidate_mode(
    bindings: Option<&RoundBindings>,
    peer: SocketAddr,
) -> Result<SourceMode, PilotError> {
    bindings
        .map_or(Ok(SourceMode::UnmanagedLab), |value| value.mode(peer))
        .map_err(PilotError::SourcePolicy)
}

/// Shared native setup with actual source custody and current pre-socket refusal.
/// # Errors
/// Preserve original policy and native setup causes; no permission survives this check.
fn setup_address_request_bound(
    peer: SocketAddr,
    packet: [u8; PACKET_BYTES],
    context: Arc<RunClockContext>,
    control: &mut watch::Receiver<Control>,
    request_end: Instant,
    round_end: Instant,
    mode: SourceMode,
) -> Result<SetupOutcome, PilotError> {
    // Serialize the current guard with actual synchronous bind/registration.
    // Never invoke an observer, arbitrary setup callback or await under this lock.
    let state = control.borrow_and_update();
    let now = Instant::now();
    if let Some(end) = end_at(*state, now, round_end) {
        return Ok(SetupOutcome::Retired(end));
    }
    if now >= request_end {
        return Ok(SetupOutcome::Retired(AddressRoundEnd::SetupDeadline));
    }
    if let Some(scope) = mode
        .pre_socket_refusal()
        .map_err(PilotError::SourcePolicy)?
    {
        return Ok(SetupOutcome::Refused(SetupRefusal::Policy(scope)));
    }
    let mut request = prepare_slot(peer, packet)?;
    request.source_policy = mode;
    let slot = LiveSlot::from_prepared(request, context)?;
    drop(state);
    Ok(SetupOutcome::Ready(Box::new(slot)))
}

/// One immutable original candidate and its independently retained cutoffs.
struct CandidateSetup {
    /// Original checked destination; no alternate peer is admitted here.
    peer: SocketAddr,
    /// Original opaque correlation packet for this candidate.
    packet: [u8; PACKET_BYTES],
    /// Genuine shared round origin and allocation identity.
    context: Arc<RunClockContext>,
    /// Actual immutable source/endpoint custody, never cached permission.
    mode: SourceMode,
    /// Once-captured candidate monotonic cutoff.
    request_end: Instant,
    /// Original immutable whole-round monotonic cutoff.
    round_end: Instant,
}

/// Construct one immutable setup from the exact cursor's original candidate.
/// # Errors
/// Reject a missing packet or binding before any socket work; retain original cutoffs.
fn checked_candidate_setup(
    prepared: &PreparedAddressRound,
    claim: &progress::Claim<'_, '_>,
    context: &Arc<RunClockContext>,
    deadline: Instant,
) -> Result<CandidateSetup, PilotError> {
    let (index, peer, request_end) = claim.parts();
    Ok(CandidateSetup {
        peer,
        packet: prepared
            .packets
            .get(usize::from(index))
            .copied()
            .ok_or(PilotError::InternalState)?,
        context: Arc::clone(context),
        mode: candidate_mode(prepared.source_policy.as_ref(), peer)?,
        request_end,
        round_end: deadline,
    })
}

/// Retry only genuine custody contention within the original candidate budget.
/// # Errors
/// Preserve original setup/custody errors and the finite hint-budget failure.
async fn setup_candidate<F>(
    plan: &CandidateSetup,
    control: &mut watch::Receiver<Control>,
    setup: &mut F,
) -> Result<SetupOutcome, PilotError>
where
    F: FnMut(
        SocketAddr,
        [u8; PACKET_BYTES],
        Arc<RunClockContext>,
        &mut watch::Receiver<Control>,
        Instant,
        Instant,
    ) -> Result<SetupOutcome, PilotError>,
{
    let mut contention_wakes = 0_u8;
    loop {
        if let Some(end) = current_end(control, plan.round_end) {
            return Ok(SetupOutcome::Retired(end));
        }
        match setup(
            plan.peer,
            plan.packet,
            Arc::clone(&plan.context),
            control,
            plan.request_end,
            plan.round_end,
        ) {
            Err(PilotError::SourcePolicy(crate::SourcePolicyError::Contended))
                if matches!(&plan.mode, SourceMode::Managed(_)) => {}
            Ok(SetupOutcome::Ready(slot)) if !slot.policy.belongs_to(&plan.mode) => {
                return Err(PilotError::SourcePolicy(crate::SourcePolicyError::Foreign));
            }
            value => return value,
        }
        if contention_wakes == 64 {
            return Err(PilotError::PolicyAdmissionBudget);
        }
        contention_wakes += 1;
        let retry = tokio::select! { biased;
            changed = control.changed() => {
                if changed.is_err() { return Err(PilotError::InternalState); }
                continue;
            },
            () = sleep_until(TokioInstant::from_std(plan.request_end)) => {
                return Ok(SetupOutcome::Retired(current_end(control, plan.round_end).unwrap_or(AddressRoundEnd::SetupDeadline)));
            },
            result = plan.mode.retry_after_contention() => result,
        };
        match retry {
            Ok(()) | Err(crate::SourcePolicyError::Disabled) => {}
            Err(error) => return Err(PilotError::SourcePolicy(error)),
        }
        // Fresh Disabled is not scoped: only the actual guarded setup above can
        // classify it. Never infer source/endpoint or renew either cutoff here.
        tokio::task::yield_now().await;
    }
}

/// Interpret only the captured terminal facts, without fresh policy inference.
/// # Errors
/// Preserve typed live policy errors or an impossible unmanaged policy result.
fn terminal_round_end(
    status: Status,
    cause: Option<crate::SourcePolicyError>,
    managed: bool,
) -> Result<Option<AddressRoundEnd>, PilotError> {
    Ok(match status {
        Status::SourcePolicy => match (managed, cause) {
            (true, Some(crate::SourcePolicyError::Disabled)) => Some(AddressRoundEnd::Policy),
            (true, Some(error)) => return Err(PilotError::SourcePolicy(error)),
            _ => return Err(PilotError::InternalState),
        },
        Status::Header => Some(AddressRoundEnd::Reply),
        Status::Control => Some(AddressRoundEnd::Control),
        Status::Stopped => Some(AddressRoundEnd::Stopped),
        Status::Stale => Some(AddressRoundEnd::Stale),
        Status::Timeout | Status::Budget | Status::Io => None,
    })
}

/// Retain one genuine setup refusal before completing its exact cursor claim.
/// The fresh summary observes current control without rewriting that history.
/// # Errors
/// Preserve a cursor contradiction; it cannot admit a successor or fake native completion.
fn record_setup_refusal<O>(
    report: &mut AddressRoundReport,
    claim: progress::Claim<'_, '_>,
    refusal: SetupRefusal,
    control: &mut watch::Receiver<Control>,
    deadline: Instant,
    observe: &mut O,
) -> Result<Option<AddressRoundEnd>, PilotError>
where
    O: FnMut(u8, RoundCheckpoint),
{
    let (index, _, _): (u8, SocketAddr, Instant) = claim.parts();
    let refused_end: Option<AddressRoundEnd> = match refusal {
        SetupRefusal::Policy(scope) => {
            report
                .policy_refusals
                .push(AddressPolicyRefusal { index, scope });
            (scope == AddressPolicyRefusalScope::Source)
                .then_some(AddressRoundEnd::SourceRestricted)
        }
        SetupRefusal::LocalBind(cause) => {
            report
                .bind_refusals
                .push(AddressBindRefusal { index, cause });
            None
        }
    };
    claim.finish(index)?;
    observe(index, RoundCheckpoint::Before);
    let end: Option<AddressRoundEnd> = current_end(control, deadline);
    observe(index, RoundCheckpoint::After);
    Ok(end.or(refused_end))
}

/// Transfer actual socket retirement, original timing and terminal facts exactly once.
/// Cursor acknowledgement and fresh summary follow the real report/drop transfer.
/// # Errors
/// Refuse reversed bounds, observations outside the registered attempt or
/// report/cursor contradictions. Retain the original policy cause.
/// A refused terminal report retains the accepted registration as unreported.
fn transfer_candidate_report<O>(
    slot: LiveSlot,
    claim: progress::Claim<'_, '_>,
    report: &mut AddressRoundReport,
    control: &mut watch::Receiver<Control>,
    plan: &CandidateSetup,
    observe: &mut O,
) -> Result<Option<AddressRoundEnd>, PilotError>
where
    O: FnMut(u8, RoundCheckpoint),
{
    let (index, peer, _): (u8, SocketAddr, Instant) = claim.parts();
    let window: AddressAttemptWindow = claim.window();
    let registered_at: Instant = slot.registered_at;
    // Keep accepted setup custody before consuming the only live report owner.
    // Successful transfer replaces it with the terminal attempt.
    report.unreported_attempt = Some(AddressUnreportedAttempt {
        index,
        peer,
        window,
        registered_at,
    });
    let completed: SlotReport = slot.into_report(index)?;
    if registered_at < window.claimed_at() || !completed.timing_within_attempt(registered_at) {
        return Err(PilotError::InternalState);
    }
    if completed.facts().is_some_and(|facts| {
        !SourceContext::same_optional(
            facts.source_context.as_ref(),
            plan.mode.source_context().as_ref(),
        )
    }) {
        return Err(PilotError::InternalState);
    }
    let status = completed.status();
    let policy_cause = completed.source_policy_refusal();
    report.attempts.push(AddressAttempt {
        peer,
        window,
        registered_at,
        report: completed,
    });
    report.unreported_attempt = None;
    claim.finish(index)?;
    observe(index, RoundCheckpoint::Before);
    let end = current_end(control, plan.round_end);
    observe(index, RoundCheckpoint::After);
    if end.is_some() {
        return Ok(end);
    }
    terminal_round_end(
        status,
        policy_cause,
        matches!(&plan.mode, SourceMode::Managed(_)),
    )
}

/// Actual driver with private causal setup/notification seams; public execution
/// always supplies the unchanged native setup and an inert notification callback.
/// Observers cannot select summaries or manufacture a transferred completion.
async fn run_round_with<F, O>(
    prepared: PreparedAddressRound,
    origin: Instant,
    deadline: Instant,
    setup: &mut F,
    observe: &mut O,
) -> AddressRoundReport
where
    F: FnMut(
        SocketAddr,
        [u8; PACKET_BYTES],
        Arc<RunClockContext>,
        &mut watch::Receiver<Control>,
        Instant,
        Instant,
    ) -> Result<SetupOutcome, PilotError>,
    O: FnMut(u8, RoundCheckpoint),
{
    run_round_with_clock(prepared, origin, deadline, setup, observe, |_| {
        Ok(Instant::now())
    })
    .await
}

/// Read each candidate's local claim time independently of the setup and registration.
/// A refused reading ends this round without setup or loss of earlier attempts.
async fn run_round_with_clock<F, O>(
    mut prepared: PreparedAddressRound,
    origin: Instant,
    deadline: Instant,
    setup: &mut F,
    observe: &mut O,
    mut claim_time: impl FnMut(&[AddressAttempt]) -> Result<Instant, PilotError>,
) -> AddressRoundReport
where
    F: FnMut(
        SocketAddr,
        [u8; PACKET_BYTES],
        Arc<RunClockContext>,
        &mut watch::Receiver<Control>,
        Instant,
        Instant,
    ) -> Result<SetupOutcome, PilotError>,
    O: FnMut(u8, RoundCheckpoint),
{
    let mut report: AddressRoundReport = prepared.empty_report();
    // A due timer may already have retired the round. Serialize the entry
    // fact with that control, before attempting even the first candidate.
    {
        let state: watch::Ref<'_, Control> = prepared.control.borrow_and_update();
        if let Some(end) = end_at(*state, Instant::now(), deadline) {
            report.round_end = end;
            return report;
        }
        report.driver_entered = true;
    }
    let Ok(limits) = FrameLimits::new(PACKET_BYTES, 0) else {
        return report.fail(PilotError::WireSetup);
    };
    let context = Arc::new(RunClockContext { origin });
    let mut progress = Progress::new(&prepared.config, deadline);
    loop {
        if let Some(end) = current_end(&mut prepared.control, deadline) {
            report.round_end = end;
            return report;
        }
        let claim = match report.next_candidate(&mut progress, &mut claim_time) {
            Ok(Some(claim)) => claim,
            Ok(None) => {
                report.round_end = current_end(&mut prepared.control, deadline)
                    .unwrap_or(AddressRoundEnd::Exhausted);
                return report;
            }
            Err(error) => return report.fail(error),
        };
        let plan = match checked_candidate_setup(&prepared, &claim, &context, deadline) {
            Ok(plan) => plan,
            Err(error) => return report.fail(error),
        };
        let outcome: Result<SetupOutcome, PilotError> =
            match setup_candidate(&plan, &mut prepared.control, setup).await {
                Err(PilotError::Bind(cause))
                    if prepared.original_cutoff.is_some()
                        && matches!(&plan.mode, SourceMode::Managed(_))
                        && cause.kind() == std::io::ErrorKind::AddrNotAvailable =>
                {
                    Ok(SetupOutcome::Refused(SetupRefusal::LocalBind(cause)))
                }
                result => result,
            };
        let slot = match outcome {
            Ok(SetupOutcome::Ready(slot)) => *slot,
            Ok(SetupOutcome::Refused(refusal)) => {
                match record_setup_refusal(
                    &mut report,
                    claim,
                    refusal,
                    &mut prepared.control,
                    deadline,
                    observe,
                ) {
                    Ok(Some(end)) => {
                        report.round_end = end;
                        return report;
                    }
                    Ok(None) => {}
                    Err(error) => return report.fail(error),
                }
                continue;
            }
            Ok(SetupOutcome::Retired(end)) => {
                report.round_end = end;
                return report;
            }
            Err(error) => return report.fail(error),
        };
        #[cfg(test)]
        let slot: LiveSlot = attach_test_final_guard_observer(slot, &prepared);
        let slot = run_attempt(slot, &mut prepared.control, plan.request_end, limits).await;
        #[cfg(test)]
        let slot: LiveSlot = {
            let mut slot: LiveSlot = slot;
            if prepared.test_withhold_terminal_time_at == Some(claim.parts().0) {
                slot.terminal_at = None;
            }
            slot
        };
        match transfer_candidate_report(
            slot,
            claim,
            &mut report,
            &mut prepared.control,
            &plan,
            observe,
        ) {
            Ok(Some(end)) => {
                report.round_end = end;
                return report;
            }
            Ok(None) => {}
            Err(error) => return report.fail(error),
        }
    }
}

/// Forward only the selected plan's observer and exact control sender onto its real slot.
#[cfg(test)]
fn attach_test_final_guard_observer(
    mut slot: LiveSlot,
    prepared: &PreparedAddressRound,
) -> LiveSlot {
    if let Some(observer) = prepared.test_final_guard_observer.as_ref() {
        let observer: Arc<TestAddressRoundObserver> = Arc::clone(observer);
        super::observe_slot_final_guards(
            &mut slot,
            &prepared.handle,
            move |event: super::TestFinalGuardEvent, handle: &ControlHandle| {
                observer(event, handle);
            },
        );
    }
    slot
}

/// Preserve original failure plus both actual timer-cleanup outcomes.
fn reconcile_cleanup(
    mut report: AddressRoundReport,
    stop: Result<(), PilotError>,
    invalidate: Result<(), PilotError>,
) -> AddressRoundReport {
    report.stop_cleanup = stop.err().map(FailureSummary::capture);
    report.invalidate_cleanup = invalidate.err().map(FailureSummary::capture);
    report
}

/// Own at most two control timers and reap both on every setup/operation exit.
async fn run_owned(
    mut prepared: PreparedAddressRound,
    origin: Instant,
    deadline: Instant,
    stop_when: Option<Instant>,
    invalidate_when: Option<Instant>,
) -> AddressRoundReport {
    // Check again after runtime setup before competing for a source permit.
    if prepared.source_policy.is_some()
        && let Some(report) = before_driver(&mut prepared, deadline)
    {
        return report;
    }
    let permit: Option<tokio::sync::OwnedSemaphorePermit> = match prepared
        .source_policy
        .as_ref()
        .map_or(Ok(None), RoundBindings::reserve_resolution_driver)
    {
        Ok(permit) => permit,
        Err(error) => return prepared.empty_report().fail(error),
    };
    let handle = prepared.handle.clone();
    let stop = match start_timer(stop_when, handle.clone(), TimerAction::Stop) {
        Ok(job) => job,
        Err(error) => return prepared.empty_report().fail(error),
    };
    let (report, invalidate_cleanup) =
        match start_timer(invalidate_when, handle, TimerAction::Invalidate) {
            Ok(invalidate) => {
                let report = refresh::run(prepared, permit.as_ref(), origin, deadline).await;
                (report, finish_timer(invalidate).await)
            }
            Err(error) => (prepared.empty_report().fail(error), Ok(())),
        };
    let stop_cleanup = finish_timer(stop).await;
    reconcile_cleanup(report, stop_cleanup, invalidate_cleanup)
}

/// Execute a frozen round in a privately owned current-thread runtime.
///
/// The explicit resolver entry can precredit one successor under the original
/// absolute deadline. At most one request socket, two sleep tasks and one
/// resolver are owned. A retired Windows resolver can retain its process
/// slot after return. The next native start may reap it after actual exit.
/// A configured round also uses its original absolute cutoff. A round already
/// stopped, stale or expired before driver admission returns an empty report.
/// Historical results survive later cancellation. No native AFD completion,
/// production backoff reset or sample admission follows.
/// # Errors
/// Reject entered context or deadline/runtime setup before driving acquisition.
/// Later setup/invariant and cleanup failures are retained in the returned report.
pub fn execute_address_round(
    mut prepared: PreparedAddressRound,
    schedule: &ControlSchedule,
) -> Result<AddressRoundReport, PilotError> {
    require_unentered_runtime()?;
    if let Some(cutoff) = prepared.original_cutoff
        && let Some(report) = before_driver(&mut prepared, cutoff)
    {
        return Ok(report);
    }
    let origin: Instant = Instant::now();
    let round_end: Instant = origin
        .checked_add(prepared.config.round_timeout)
        .ok_or(PilotError::DeadlineOverflow)?;
    let deadline: Instant = prepared
        .original_cutoff
        .map_or(round_end, |cutoff: Instant| cutoff.min(round_end));
    let stop_when = schedule
        .stop_after
        .map(|after| {
            origin
                .checked_add(after)
                .ok_or(PilotError::DeadlineOverflow)
        })
        .transpose()?;
    let invalidate_when = schedule
        .invalidate_after
        .map(|after| {
            origin
                .checked_add(after)
                .ok_or(PilotError::DeadlineOverflow)
        })
        .transpose()?;
    if let Some(report) = before_driver(&mut prepared, deadline) {
        return Ok(report);
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .max_blocking_threads(2)
        .build()
        .map_err(|error| PilotError::RuntimeBuild(IoCause::capture(&error)))?;
    let report = runtime.block_on(run_owned(
        prepared,
        origin,
        deadline,
        stop_when,
        invalidate_when,
    ));
    drop(runtime);
    Ok(report)
}

#[cfg(test)]
#[path = "../tests/private/address_round.rs"]
mod tests;
