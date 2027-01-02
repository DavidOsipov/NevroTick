// SPDX-License-Identifier: GPL-2.0-only
//! Explicitly controlled cadence activation and one managed round per revision.
//! The same-thread owner controls installation and settlement. A prepared round can
//! run separately and return its original outcome only after real driver retirement.

use std::{
    cell::{Cell, RefCell, RefMut},
    error::Error,
    fmt,
    num::NonZeroU64,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use garde::Validate;

#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
use {
    crate::{
        ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport,
        ManagedProtectedSeriesReport, SourcePolicyAuthority, SourceProtectedProbeFailure,
        source_policy::AcquisitionTarget,
    },
    time_core::ConfiguredQuorum,
    time_domain::MonotonicDurationNs,
};

// The controlled Windows caller depends on Engine alone. Keep the
// checked Core constructors and their original domains at this boundary.
#[cfg(all(feature = "ke-association-prototype", windows))]
pub use time_core::{FixtureCombinationParameters, FixturePrincipalParameters};
#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
pub use time_core::{FixtureConditionedCombinationParameters, FixtureRootDistanceLimit};

use super::{
    AddressRoundConfig, AddressRoundReport, ConfiguredAddressRound, PreparedAddressRound,
    execute_address_round,
};
use crate::{
    ControlHandle, ControlSchedule, PilotError, SourceConfigurationSnapshot, SourceHandle,
    SourcePolicyError,
};

/// Stable categories for controlled cadence admission and reconciliation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CadenceRefusal {
    /// Duration is zero or due does not strictly precede the work cutoff.
    Timing,
    /// The frame allocation is foreign or the original frame was withdrawn.
    ClockFrame,
    /// The reading would go backwards in the unchanged frame.
    ClockRegression,
    /// This observation came from a different issuer allocation.
    PolicyIssuer,
    /// An Engine already attached to this issuer.
    OwnerAttached,
    /// The issuer exhausted its non-repeating operation sequence.
    OperationExhausted,
    /// The candidate must advance beyond its declared predecessor.
    RevisionOrder,
    /// The predecessor is not the exact revision currently known by the driver.
    Predecessor,
    /// A different operation already holds the reconciliation slot.
    PendingUpdate,
    /// The observation is stale or inconsistent with the original operation state.
    Observation,
    /// Invalidating the original active round exhausted its control generation.
    RoundInvalidation,
}

impl fmt::Display for CadenceRefusal {
    /// Expose a bounded diagnosis without dates, endpoints or identity values.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Timing => "invalid controlled cadence timing",
            Self::ClockFrame => "unavailable controlled cadence frame",
            Self::ClockRegression => "regressed controlled cadence reading",
            Self::PolicyIssuer => "foreign controlled cadence issuer",
            Self::OwnerAttached => "controlled cadence issuer already attached",
            Self::OperationExhausted => "controlled cadence operations exhausted",
            Self::RevisionOrder => "invalid controlled cadence revision order",
            Self::Predecessor => "unexpected controlled cadence predecessor",
            Self::PendingUpdate => "another controlled cadence operation is pending",
            Self::Observation => "inapplicable controlled cadence observation",
            Self::RoundInvalidation => "controlled cadence round invalidation failed",
        })
    }
}

impl Error for CadenceRefusal {}

/// Private identity and serialized admission state for one fixture policy issuer.
struct IssuerIdentity {
    /// Issuance and settlement share one state on the controlled caller's thread.
    state: Cell<IssuerState>,
}

/// Reconciled predecessor and at most one outstanding issuance.
#[derive(Clone, Copy)]
struct IssuerState {
    /// Last revision actually installed by the driver.
    installed: Option<NonZeroU64>,
    /// A new issuance immediately fences the installed schedule.
    unresolved: Option<IssuedOperation>,
}

/// An outstanding operation and all evidence already declared by its issuer.
#[derive(Clone, Copy)]
struct IssuedOperation {
    /// Never-recycled sequence under the original issuer allocation.
    number: NonZeroU64,
    /// Strongest fact issued, even if delivery to the driver is delayed.
    latest: Option<CadenceEvidence>,
}

/// One reserved turn. The protected worker has its own stop and collection
/// channels. Only its original terminal result can return this slot to idle.
enum ActiveRound {
    /// No original work remains.
    Idle,
    /// The address driver must return the matching channel for settlement.
    Address(ControlHandle),
    /// The synchronous worker is running or its retirement is unconfirmed.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    Protected,
}

/// Private clock allocation with a numeric label for status.
struct FrameIdentity {
    /// Independent allocations may use identical numeric labels.
    label: NonZeroU64,
    /// Detached provenance retained by historical receipts.
    receipt_identity: CadenceFrameIdentity,
    /// Latest admitted time, or unavailable after withdrawal. Only the clock writes it.
    reading: Cell<Option<Instant>>,
    /// Any registered round stays active through exact settlement, even across issuers.
    active: RefCell<ActiveRound>,
}

/// Process-local identity of one original fixture clock frame.
///
/// It can cross threads with historical receipts and carries no live clock or
/// control state, qualified mapping, or serialized identity.
///
/// ```compile_fail,E0451
/// use nevrotick_engine::cadence::CadenceFrameIdentity;
/// use std::sync::Arc;
/// let _forged: CadenceFrameIdentity = CadenceFrameIdentity { allocation: Arc::new(()) };
/// ```
#[derive(Clone)]
#[must_use = "retain the original frame identity for receipt matching"]
pub struct CadenceFrameIdentity {
    /// One inert allocation per original frame.
    allocation: Arc<()>,
}

/// Controls readings in one unchanged monotonic fixture frame.
pub struct ControlledCadenceClock {
    /// Original frame identity retained even after withdrawal.
    frame: Rc<FrameIdentity>,
}

impl ControlledCadenceClock {
    /// Create an independent fixture frame in the local Instant domain.
    #[must_use]
    pub fn new(label: NonZeroU64, initial: Instant) -> Self {
        Self {
            frame: Rc::new(FrameIdentity {
                label,
                receipt_identity: CadenceFrameIdentity {
                    allocation: Arc::new(()),
                },
                reading: Cell::new(Some(initial)),
                active: RefCell::new(ActiveRound::Idle),
            }),
        }
    }

    /// Detach the original historical identity, including after withdrawal.
    pub fn frame_identity(&self) -> CadenceFrameIdentity {
        self.frame.receipt_identity.clone()
    }

    /// Advance or repeat one controlled coordinate.
    /// # Errors
    /// Refuse a withdrawn frame or an earlier reading.
    pub fn advance_to(&mut self, reading: Instant) -> Result<(), CadenceRefusal> {
        let current: Instant = self.frame.reading.get().ok_or(CadenceRefusal::ClockFrame)?;
        if reading < current {
            return Err(CadenceRefusal::ClockRegression);
        }
        self.frame.reading.set(Some(reading));
        Ok(())
    }

    /// Stop the exact active round before permanently withdrawing its frame.
    /// Its active slot remains held until actual settlement.
    pub fn withdraw(&mut self) {
        if let ActiveRound::Address(handle) = &*self.frame.active.borrow() {
            handle.stop();
        }
        self.frame.reading.set(None);
    }

    /// Require the original allocation and a current reading for activation or claims.
    /// # Errors
    /// Refuse a foreign allocation or a withdrawn frame.
    fn read_in(&self, original: &Rc<FrameIdentity>) -> Result<Instant, CadenceRefusal> {
        if !Rc::ptr_eq(&self.frame, original) {
            return Err(CadenceRefusal::ClockFrame);
        }
        self.frame.reading.get().ok_or(CadenceRefusal::ClockFrame)
    }
}

/// Immutable fixture inputs for one deadline; interval never supplies the cutoff.
pub struct CadenceTiming {
    /// Authority to interpret the original coordinates in this fixture frame.
    frame: Rc<FrameIdentity>,
    /// Positive interval and independent due/cutoff coordinates in that frame.
    coordinates: (Duration, Instant, Instant),
}

/// Raw coordinates admitted together by the mandatory constructor.
#[derive(Validate)]
struct TimingCandidate {
    /// A fixed independent cadence interval, due coordinate and work cutoff.
    #[garde(custom(timing_rule))]
    coordinates: (Duration, Instant, Instant),
}

/// Require a positive interval and a later cutoff without shifting either reading.
/// # Errors
/// Reject a zero interval or a due coordinate at or after the cutoff.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Garde invokes its custom rule with borrowed coordinates and context"
)]
fn timing_rule(coordinates: &(Duration, Instant, Instant), (): &()) -> garde::Result {
    let (interval, due, cutoff): (Duration, Instant, Instant) = *coordinates;
    if interval.is_zero() || due >= cutoff {
        return Err(garde::Error::new(
            "invalid cadence interval or deadline ordering",
        ));
    }
    Ok(())
}

impl CadenceTiming {
    /// Check fixture coordinates before any operation or schedule is created.
    /// # Errors
    /// Reject a withdrawn frame, zero interval or cutoff at or before the due instant.
    pub fn new(
        clock: &ControlledCadenceClock,
        interval: Duration,
        due: Instant,
        cutoff: Instant,
    ) -> Result<Self, CadenceRefusal> {
        clock
            .frame
            .reading
            .get()
            .ok_or(CadenceRefusal::ClockFrame)?;
        let candidate: TimingCandidate = TimingCandidate {
            coordinates: (interval, due, cutoff),
        };
        candidate.validate().map_err(|_| CadenceRefusal::Timing)?;
        Ok(Self {
            frame: Rc::clone(&clock.frame),
            coordinates: candidate.coordinates,
        })
    }
}

/// Process-local identity of the sole possible claim under an issued schedule.
/// This detached identity can travel with historical observations across threads.
/// The schedule may remain unspent or never become effective. Issuance alone
/// supplies no completed round, current authority or persistent identity.
///
/// ```
/// use nevrotick_engine::cadence::{CadenceClaimIdentity, CadenceFrameIdentity, CadenceRoundReceipt};
/// fn transferable<T: Send + Sync>() {}
/// transferable::<CadenceClaimIdentity>();
/// transferable::<CadenceFrameIdentity>();
/// transferable::<CadenceRoundReceipt>();
/// fn is_original(
///     claim: &CadenceClaimIdentity,
///     frame: &CadenceFrameIdentity,
///     receipt: &CadenceRoundReceipt,
/// ) -> bool {
///     receipt.matches_claim(claim) && receipt.matches_frame(frame)
/// }
/// ```
///
/// ```compile_fail,E0451
/// use nevrotick_engine::cadence::CadenceClaimIdentity;
/// use std::sync::Arc;
/// let _forged: CadenceClaimIdentity = CadenceClaimIdentity { allocation: Arc::new(()) };
/// ```
#[derive(Clone)]
#[must_use = "retain the original claim identity for receipt matching"]
pub struct CadenceClaimIdentity {
    /// Unique inert allocation for the original issuer's operation.
    allocation: Arc<()>,
}

/// A sealed operation carrying its original fixture policy and clock facts.
///
/// ```
/// use nevrotick_engine::cadence::{
///     CadencePolicyIssuer, CadenceRefusal, CadenceTiming, CadenceUpdate,
///     ControlledCadenceClock,
/// };
/// use std::{num::NonZeroU64, time::{Duration, Instant}};
/// # fn main() -> Result<(), CadenceRefusal> {
/// let due: Instant = Instant::now();
/// let cutoff: Instant = due.checked_add(Duration::from_secs(5))
///     .ok_or(CadenceRefusal::Timing)?;
/// let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
/// let timing: CadenceTiming = CadenceTiming::new(&clock, Duration::from_secs(17), due, cutoff)?;
/// let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
/// let _update: CadenceUpdate = issuer.issue(&clock, None, NonZeroU64::MIN, timing)?;
/// # Ok(())
/// # }
/// ```
///
/// ```compile_fail,E0616
/// use nevrotick_engine::cadence::CadenceUpdate;
/// fn bypass(original: CadenceUpdate) { drop(original.facts); }
/// ```
#[must_use]
pub struct CadenceUpdate {
    /// Private original allocation for exact subsequent matching.
    facts: Rc<UpdateFacts>,
}

impl CadenceUpdate {
    /// Borrow the detached identity for this schedule's sole possible claim.
    /// Clone it before handing an expected identity to a receiving owner.
    #[must_use]
    pub fn claim_identity(&self) -> &CadenceClaimIdentity {
        &self.facts.claim_identity
    }
}

/// Complete identity and checked timing attached to an original operation.
struct UpdateFacts {
    /// Actual issuer allocation.
    issuer: Rc<IssuerIdentity>,
    /// Monotonically issued sequence within that issuer.
    operation: NonZeroU64,
    /// Exact saved policy expected by this operation, if any.
    predecessor: Option<NonZeroU64>,
    /// New cadence policy revision.
    candidate: NonZeroU64,
    /// Original frame and checked interval, due and cutoff.
    timing: CadenceTiming,
    /// Detached identity for the only claim this operation can install.
    claim_identity: CadenceClaimIdentity,
}

/// Declared evidence available to the controlled fixture policy issuer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CadenceEvidence {
    /// Commit is uncertain and only the previous saved revision stays known.
    CommitIndeterminate,
    /// The candidate was saved and awaits effective activation.
    Saved,
    /// The candidate was saved and its activation acknowledgement is uncertain.
    ActivationIndeterminate,
    /// The original operation is proven to have made no commit.
    NotCommitted,
}

/// An observation of precisely one operation, sealed by its original issuer.
#[must_use]
pub struct CadenceObservation {
    /// Allocation identifies the exact original facts.
    facts: Rc<UpdateFacts>,
    /// Observed disposition of this operation.
    evidence: CadenceEvidence,
}

/// Opt-in controlled fixture issuer with independent policy identity.
pub struct CadencePolicyIssuer {
    /// Independent policy authority allocation.
    identity: Rc<IssuerIdentity>,
    /// First selected frame, fixed at attachment or the first admitted issuance.
    frame: Option<Rc<FrameIdentity>>,
    /// Attachment is spent even after the driver is dropped.
    attached: bool,
    /// Most recent operation issued, or zero before issuance.
    last_operation: u64,
}

impl CadencePolicyIssuer {
    /// Create an isolated fixture issuer with a fresh identity.
    #[must_use]
    pub fn isolated() -> Self {
        Self {
            identity: Rc::new(IssuerIdentity {
                state: Cell::new(IssuerState {
                    installed: None,
                    unresolved: None,
                }),
            }),
            frame: None,
            attached: false,
            last_operation: 0,
        }
    }

    /// Admit one unresolved operation and fence the installed schedule immediately.
    /// # Errors
    /// Refuse another unresolved operation, foreign or withdrawn clock custody,
    /// wrong predecessor, invalid revision order or exhausted sequence.
    pub fn issue(
        &mut self,
        clock: &ControlledCadenceClock,
        predecessor: Option<NonZeroU64>,
        candidate: NonZeroU64,
        timing: CadenceTiming,
    ) -> Result<CadenceUpdate, CadenceRefusal> {
        self.check_frame(clock)?;
        clock.read_in(&timing.frame)?;
        let state: IssuerState = self.identity.state.get();
        if state.unresolved.is_some() {
            return Err(CadenceRefusal::PendingUpdate);
        }
        if predecessor != state.installed {
            return Err(CadenceRefusal::Predecessor);
        }
        if predecessor.is_some_and(|prior: NonZeroU64| candidate <= prior) {
            return Err(CadenceRefusal::RevisionOrder);
        }
        let operation: NonZeroU64 = self
            .last_operation
            .checked_add(1)
            .and_then(NonZeroU64::new)
            .ok_or(CadenceRefusal::OperationExhausted)?;
        let facts: Rc<UpdateFacts> = Rc::new(UpdateFacts {
            issuer: Rc::clone(&self.identity),
            operation,
            predecessor,
            candidate,
            timing,
            claim_identity: CadenceClaimIdentity {
                allocation: Arc::new(()),
            },
        });
        self.frame = Some(Rc::clone(&clock.frame));
        self.last_operation = operation.get();
        self.identity.state.set(IssuerState {
            installed: state.installed,
            unresolved: Some(IssuedOperation {
                number: operation,
                latest: None,
            }),
        });
        Ok(CadenceUpdate { facts })
    }

    /// Issue controlled evidence for the outstanding operation of this allocation.
    /// # Errors
    /// Refuse foreign, stale or contradictory evidence without changing the original facts.
    pub fn observe(
        &self,
        update: &CadenceUpdate,
        evidence: CadenceEvidence,
    ) -> Result<CadenceObservation, CadenceRefusal> {
        if !Rc::ptr_eq(&self.identity, &update.facts.issuer) {
            return Err(CadenceRefusal::PolicyIssuer);
        }
        let state: IssuerState = self.identity.state.get();
        let issued: IssuedOperation = self.identity.current_operation(update.facts.operation)?;
        let latest: CadenceEvidence = match (issued.latest, evidence) {
            (None | Some(CadenceEvidence::CommitIndeterminate), _)
            | (
                Some(CadenceEvidence::Saved),
                CadenceEvidence::Saved | CadenceEvidence::ActivationIndeterminate,
            )
            | (Some(CadenceEvidence::NotCommitted), CadenceEvidence::NotCommitted) => evidence,
            (
                Some(CadenceEvidence::ActivationIndeterminate),
                CadenceEvidence::Saved | CadenceEvidence::ActivationIndeterminate,
            ) => CadenceEvidence::ActivationIndeterminate,
            (
                Some(CadenceEvidence::Saved | CadenceEvidence::ActivationIndeterminate),
                CadenceEvidence::CommitIndeterminate | CadenceEvidence::NotCommitted,
            )
            | (
                Some(CadenceEvidence::NotCommitted),
                CadenceEvidence::CommitIndeterminate
                | CadenceEvidence::Saved
                | CadenceEvidence::ActivationIndeterminate,
            ) => return Err(CadenceRefusal::Observation),
        };
        self.identity.state.set(IssuerState {
            installed: state.installed,
            unresolved: Some(IssuedOperation {
                number: issued.number,
                latest: Some(latest),
            }),
        });
        Ok(CadenceObservation {
            facts: Rc::clone(&update.facts),
            evidence,
        })
    }

    /// Check the issuer's existing frame choice without choosing a new frame.
    /// # Errors
    /// Refuse a withdrawn or foreign frame without binding the issuer.
    fn check_frame(&self, clock: &ControlledCadenceClock) -> Result<(), CadenceRefusal> {
        if let Some(frame) = &self.frame {
            clock.read_in(frame)?;
        } else {
            clock
                .frame
                .reading
                .get()
                .ok_or(CadenceRefusal::ClockFrame)?;
        }
        Ok(())
    }
}

impl IssuerIdentity {
    /// Require the exact outstanding number under the already verified issuer allocation.
    /// # Errors
    /// Refuse an absent, superseded or already settled operation.
    fn current_operation(&self, number: NonZeroU64) -> Result<IssuedOperation, CadenceRefusal> {
        self.state
            .get()
            .unresolved
            .filter(|issued: &IssuedOperation| issued.number == number)
            .ok_or(CadenceRefusal::Observation)
    }

    /// Clear the fence after the actual driver has settled the exact original operation.
    fn settle(&self, installed: Option<NonZeroU64>) {
        self.state.set(IssuerState {
            installed,
            unresolved: None,
        });
    }

    /// A newly issued operation fences the receiver before any evidence delivery.
    fn has_unresolved(&self) -> bool {
        self.state.get().unresolved.is_some()
    }
}

/// Current acquisition disposition, independent of the saved and installed revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CadenceActivity {
    /// There is no installed schedule.
    Unconfigured,
    /// The candidate is saved and installation is applying.
    Applying,
    /// Commit or activation remains unresolved.
    Indeterminate,
    /// The original frame is unavailable for new claims.
    FrameUnavailable,
    /// The complete schedule is installed and current in its original frame.
    Effective,
}

/// Inert readback of actual driver state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub struct CadenceStatus {
    /// Independently known saved policy revision.
    pub saved: Option<NonZeroU64>,
    /// Last installed revision, even when new claims are fenced.
    pub installed: Option<NonZeroU64>,
    /// Original numeric frame label for reporting only.
    pub frame: NonZeroU64,
    /// Current admission disposition.
    pub activity: CadenceActivity,
    /// Installed interval, independent of the current disposition.
    pub interval: Option<Duration>,
    /// Original installed due coordinate.
    pub due: Option<Instant>,
    /// Original installed work cutoff.
    pub cutoff: Option<Instant>,
    /// Whether the installed revision already spent its one claim.
    pub claimed: bool,
}

/// One trigger disposition, independent of the first actual round result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum CadenceTrigger {
    /// Foreign or withdrawn frame prevented a claim.
    FrameUnavailable,
    /// An unresolved operation fenced new claims.
    Unreconciled,
    /// No schedule is installed.
    Unconfigured,
    /// The original due instant or the protected claim's local reading is still ahead.
    Early,
    /// The frame still holds an original round through actual completion transfer.
    RoundInFlight,
    /// This due claim is already spent; any returned outcome remains readable.
    AlreadyClaimed,
    /// The due claim ran its one path and retained the result.
    Claimed,
}

/// Original round disposition after the claim is spent.
#[must_use]
pub enum CadenceRoundOutcome {
    /// Source admission refused before permanent endpoint slot publication.
    SourceRefused(SourcePolicyError),
    /// The original inner work cutoff elapsed before preparation admitted entropy.
    CutoffElapsed,
    /// Configured preparation returned its original refusal.
    PreparationRefused(PilotError),
    /// Execution refused before driving the round.
    ExecutionRefused(PilotError),
    /// Original execution report, which records whether the acquisition driver was entered.
    Report(Box<AddressRoundReport>),
    /// An address-driver stop or invalidation timer cannot govern an NTS worker.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    IncompatibleTimers,
    /// One original protected result, including joined packet and cleanup refusals.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    ProtectedSeries(Box<Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>>),
    /// The full requested population, including any interrupted prefix and decision refusal.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    ProtectedQuorum(Box<Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure>>),
    /// Original ordered comparison and any attempted renewal under the same deadline.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    ProtectedRefresh(Box<Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure>>),
}

// The Windows-only outcome must not transfer the live clock or issuer with a receipt.
#[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
const _: () = {
    const fn transferable<T: Send + Sync>() {}
    transferable::<CadenceRoundReceipt>();
};

/// The strongest admitted observation of one pending operation.
#[derive(Clone, Copy)]
enum PendingStage {
    /// Save is unresolved and the prior saved revision stays independently known.
    CommitUnknown,
    /// Save is confirmed and installation is applying.
    Applying,
    /// Save is confirmed and activation is unresolved.
    ActivationUnknown,
}

/// One original operation and its unresolved stage.
struct PendingUpdate {
    /// Exact original allocation for future observations and activation.
    facts: Rc<UpdateFacts>,
    /// Latest admitted stage.
    stage: PendingStage,
}

/// The only due claim for an installed revision.
enum RoundClaim {
    /// The owner may consider a due trigger.
    Unspent,
    /// The claim was consumed. It retains its returned outcome until transfer.
    Spent(Option<CompletedRound>),
}

/// Borrow the original installed claim and the frame together until
/// preparation transfers custody or a synchronous outcome is stored.
struct DueRound<'a> {
    /// Exact charged operation and reading.
    claim: ClaimedRound,
    /// Installed state that owns its one result.
    schedule: &'a mut InstalledSchedule,
    /// No other issuer in this frame can start work while reserved.
    active: RefMut<'a, ActiveRound>,
}

impl DueRound<'_> {
    /// Transfer the claimed address work and register the same channel
    /// before releasing the exclusive frame borrow.
    fn into_flight(mut self, handle: &ControlHandle) -> InFlightRound {
        *self.active = ActiveRound::Address(handle.clone());
        InFlightRound {
            claim: self.claim,
            handle: handle.clone(),
        }
    }

    /// Attach the original outcome once without reopening the claim or frame.
    fn finish(self, outcome: CadenceRoundOutcome) -> CadenceTrigger {
        self.schedule.claim = RoundClaim::Spent(Some(CompletedRound {
            claim: self.claim,
            outcome,
        }));
        CadenceTrigger::Claimed
    }
}

/// Original schedule and its guarded reading when the owner spends its due claim.
struct ClaimedRound {
    /// The admitted operation and checked coordinates in the original frame.
    facts: Rc<UpdateFacts>,
    /// The reading from that frame at the owner's due guard.
    reading: Instant,
}

impl ClaimedRound {
    /// Bind the owner's checked frame reading to one original schedule once due.
    fn at_due(facts: &Rc<UpdateFacts>, reading: Instant) -> Option<Self> {
        let (_, due, _): (Duration, Instant, Instant) = facts.timing.coordinates;
        if reading < due {
            return None;
        }
        Some(Self {
            facts: Rc::clone(facts),
            reading,
        })
    }
}

/// A spent claim with its original pre-driver disposition or returned driver outcome.
struct CompletedRound {
    /// The original checked schedule and due-guard reading.
    claim: ClaimedRound,
    /// The first outcome for that claim.
    outcome: CadenceRoundOutcome,
}

impl CompletedRound {
    /// Transfer the original outcome and process-local facts independently of the schedule.
    fn into_receipt(self) -> CadenceRoundReceipt {
        let (_, due, cutoff): (Duration, Instant, Instant) = self.claim.facts.timing.coordinates;
        CadenceRoundReceipt {
            claim_identity: self.claim.facts.claim_identity.clone(),
            frame_identity: self.claim.facts.timing.frame.receipt_identity.clone(),
            revision: self.claim.facts.candidate,
            due,
            claim_reading: self.claim.reading,
            cutoff,
            outcome: self.outcome,
        }
    }
}

/// Original installed schedule and its own claim state.
struct InstalledSchedule {
    /// Immutable original operation and checked coordinates.
    facts: Rc<UpdateFacts>,
    /// Owned round claim and any first result.
    claim: RoundClaim,
}

impl InstalledSchedule {
    /// Transfer the returned result, leaving the original claim spent.
    fn take_round_receipt(&mut self) -> Option<CadenceRoundReceipt> {
        let RoundClaim::Spent(completed) = &mut self.claim else {
            return None;
        };
        completed.take().map(CompletedRound::into_receipt)
    }
}

/// Retained custody of the original operation while its prepared work is outside the owner.
struct InFlightRound {
    /// Original claim with its checked work cutoff and guarded reading.
    claim: ClaimedRound,
    /// Exact actual watch channel kept through completion transfer.
    handle: ControlHandle,
}

/// Result of a start that either stayed with the owner or prepared exact round work.
#[must_use]
pub(super) enum CadenceRoundStart<'a> {
    /// The existing synchronous disposition, including finished preflight outcomes.
    Disposition(CadenceTrigger),
    /// Move-only work carrying the original checked preparation.
    Prepared(CadenceRoundWork<'a>),
}

/// Work that can run the exact prepared operation once and produce its sole completion.
#[must_use]
pub(super) struct CadenceRoundWork<'a> {
    /// Original configured, fixed, no-refresh plan. One boxed plan bounds the start
    /// result's size even when the caller receives only a refusal.
    prepared: Box<PreparedAddressRound>,
    /// Original checked driver controls.
    controls: &'a ControlSchedule,
    /// Actual watch channel identity carried through the execution return.
    handle: ControlHandle,
}

impl CadenceRoundWork<'_> {
    /// Run the original bounded driver through its actual cleanup and runtime drop.
    pub(super) fn run(self) -> CadenceRoundCompletion {
        let Self {
            prepared,
            controls,
            handle,
        } = self;
        let outcome: CadenceRoundOutcome = match execute_address_round(*prepared, controls) {
            Ok(report) => CadenceRoundOutcome::Report(Box::new(report)),
            Err(error) => CadenceRoundOutcome::ExecutionRefused(error),
        };
        CadenceRoundCompletion { handle, outcome }
    }

    /// Observe the selected actual plan's guarded effects in causal tests.
    #[cfg(test)]
    pub(super) fn set_test_final_guard_observer(
        &mut self,
        observer: impl Fn(crate::series::TestFinalGuardEvent, &ControlHandle) + Send + Sync + 'static,
    ) {
        self.prepared.test_final_guard_observer = Some(Arc::new(observer));
    }
}

/// Authentic move-only result created only by the execution of prepared work.
#[must_use]
pub(super) struct CadenceRoundCompletion {
    /// Actual identity of the round that returned.
    handle: ControlHandle,
    /// Original refusal or report after that return.
    outcome: CadenceRoundOutcome,
}

/// One completed cadence claim and its original schedule facts.
///
/// This inert receipt carries no current admission or clock authority. The
/// outcome retains the refusal or execution report for the original claim.
/// Only a cadence owner can bind these facts to a returned outcome.
///
/// ```compile_fail,E0451
/// use std::{num::NonZeroU64, time::Instant};
/// use nevrotick_engine::cadence::{
///     CadenceClaimIdentity, CadenceFrameIdentity, CadenceRoundOutcome, CadenceRoundReceipt,
/// };
/// fn forge(
///     claim_identity: CadenceClaimIdentity,
///     frame_identity: CadenceFrameIdentity,
/// ) -> CadenceRoundReceipt {
///     CadenceRoundReceipt {
///         claim_identity,
///         frame_identity,
///         revision: NonZeroU64::MIN,
///         due: Instant::now(),
///         claim_reading: Instant::now(),
///         cutoff: Instant::now(),
///         outcome: CadenceRoundOutcome::CutoffElapsed,
///     }
/// }
/// ```
#[must_use = "retain the original cadence outcome"]
pub struct CadenceRoundReceipt {
    /// Original allocation used by the receiving owner to match this claim.
    claim_identity: CadenceClaimIdentity,
    /// Original frame of the retained due, guarded read and cutoff coordinates.
    frame_identity: CadenceFrameIdentity,
    /// The original policy revision.
    revision: NonZeroU64,
    /// The original checked due coordinate.
    due: Instant,
    /// The original clock reading used by the due and cutoff guards.
    claim_reading: Instant,
    /// The original work deadline.
    cutoff: Instant,
    /// The original refusal or report.
    outcome: CadenceRoundOutcome,
}

impl CadenceRoundReceipt {
    /// Compare this receipt with the detached identity of the expected claim.
    /// Equality binds the receipt to one original issuance. Admission and
    /// accounting at the receiving owner keep their own guards.
    #[must_use]
    pub fn matches_claim(&self, expected: &CadenceClaimIdentity) -> bool {
        Arc::ptr_eq(&self.claim_identity.allocation, &expected.allocation)
    }

    /// Compare the original frame with an independently retained expectation.
    /// This establishes process-local provenance for the scheduling coordinates.
    #[must_use]
    pub fn matches_frame(&self, expected: &CadenceFrameIdentity) -> bool {
        Arc::ptr_eq(&self.frame_identity.allocation, &expected.allocation)
    }

    /// Read the original policy revision.
    #[must_use]
    pub const fn revision(&self) -> NonZeroU64 {
        self.revision
    }

    /// Read the original due coordinate in the process-local fixture frame.
    #[must_use]
    pub const fn due(&self) -> Instant {
        self.due
    }

    /// Read the fixture clock coordinate that spent the original due claim.
    ///
    /// This reading can be at or after the original work cutoff.
    #[must_use]
    pub const fn claim_reading(&self) -> Instant {
        self.claim_reading
    }

    /// Read the original work cutoff in the process-local monotonic domain.
    #[must_use]
    pub const fn cutoff(&self) -> Instant {
        self.cutoff
    }

    /// Inspect the original refusal or report.
    #[must_use]
    pub const fn outcome(&self) -> &CadenceRoundOutcome {
        &self.outcome
    }

    /// Transfer the original refusal or report without keeping the receipt.
    pub fn into_outcome(self) -> CadenceRoundOutcome {
        self.outcome
    }
}

impl fmt::Debug for CadenceRoundReceipt {
    /// Inspect historical metadata and the closed outcome without exposing peer or packet data.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            claim_identity: _,
            frame_identity: _,
            revision,
            due,
            claim_reading,
            cutoff,
            outcome,
        } = self;
        let category: &str = match outcome {
            CadenceRoundOutcome::SourceRefused(_) => "source refused",
            CadenceRoundOutcome::CutoffElapsed => "cutoff elapsed",
            CadenceRoundOutcome::PreparationRefused(_) => "preparation refused",
            CadenceRoundOutcome::ExecutionRefused(_) => "execution refused",
            CadenceRoundOutcome::Report(_) => "round reported",
            #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
            CadenceRoundOutcome::IncompatibleTimers => "incompatible timers",
            #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
            CadenceRoundOutcome::ProtectedSeries(_) => "protected series",
            #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
            CadenceRoundOutcome::ProtectedQuorum(_) => "protected quorum",
            #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
            CadenceRoundOutcome::ProtectedRefresh(_) => "protected refresh",
        };
        formatter
            .debug_struct("CadenceRoundReceipt")
            .field("revision", revision)
            .field("due", due)
            .field("claim_reading", claim_reading)
            .field("cutoff", cutoff)
            .field("outcome", &category)
            .finish()
    }
}

/// Successful installation with any original completed claim it replaced.
///
/// The caller owns the returned receipt. Reading back the installed status
/// later recovers the acknowledgement without creating another receipt.
#[must_use = "retain the activation acknowledgement and any previous round receipt"]
pub struct CadenceActivation {
    /// Status of the newly installed schedule.
    status: CadenceStatus,
    /// An unsettled worker stays with the owner and supplies its receipt later.
    previous_round: Option<CadenceRoundReceipt>,
}

impl CadenceActivation {
    /// Read the status acknowledged by this installation.
    pub const fn status(&self) -> CadenceStatus {
        self.status
    }

    /// Transfer the acknowledgement and any unread completed claim from the
    /// replaced schedule.
    pub fn into_parts(self) -> (CadenceStatus, Option<CadenceRoundReceipt>) {
        (self.status, self.previous_round)
    }
}

/// Outcome of a bounded request for a separately authorized second series.
/// Check both worker receipts, including their shared observer retirement.
#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
#[must_use = "inspect activation, both claim dispositions and any original receipts"]
pub enum CadenceChange {
    /// No edit requested. A spent first claim keeps its result on the driver.
    Original(CadenceTrigger),
    /// No successor installed. The spent original and any pending save remain.
    Refused(CadenceRefusal),
    /// Activation transferred the original result. Only the new claim can
    /// have a receipt on the driver, even on expiry or failure.
    Activated {
        /// Original installation acknowledgement, before the new due check.
        activation: Box<CadenceActivation>,
        /// First trigger of the newly installed schedule.
        trigger: CadenceTrigger,
    },
}

#[cfg(all(
    feature = "ke-association-prototype",
    any(windows, all(test, target_os = "linux"))
))]
impl CadenceRoundOutcome {
    /// Only a joined, powered and complete triplet can precede another claim.
    fn preceding_series(&self) -> Option<&ManagedProtectedSeriesReport> {
        let Self::ProtectedSeries(job) = self else {
            return None;
        };
        let report: &ManagedProtectedSeriesReport = job.as_ref().as_ref().ok()?;
        (report.power_unregistration_error().is_none() && report.probe_complete()).then_some(report)
    }

    /// Attach the real close failure to a submitted series or its refusal.
    /// A cutoff refusal made no observer-dependent acquisition.
    fn record_close(&mut self, error: std::num::NonZeroU32) {
        if let Self::ProtectedSeries(result) = self {
            match result.as_mut() {
                Ok(report) => report.record_close(error),
                Err(refused) => refused.record_close(error),
            }
        }
    }
}

/// Controlled owner of the fixed source and schedule while the original round runs.
///
/// The same thread serializes admission, activation and settlement and retains one
/// in-flight record. Only the checked preparation and original controls can leave it.
pub struct ControlledCadence<'a> {
    /// Bound fixture policy issuer.
    issuer: Rc<IssuerIdentity>,
    /// Bound clock frame, which cannot be replaced in this child.
    frame: Rc<FrameIdentity>,
    /// Fixed source owner checked by actual admission.
    source: &'a SourceHandle,
    /// Exact original source configuration expected at round binding.
    configuration: &'a SourceConfigurationSnapshot,
    /// Existing stop and invalidation controls for the actual driver.
    controls: &'a ControlSchedule,
    /// Delivered evidence for the single outstanding issuer operation.
    pending: Option<PendingUpdate>,
    /// Installation kept intact while a change is pending.
    installed: Option<InstalledSchedule>,
    /// Original record persists across activation, withdrawal and lost completion.
    in_flight: Option<InFlightRound>,
}

impl<'a> ControlledCadence<'a> {
    /// Attach the only controlled driver to this issuer without activating policy.
    /// # Errors
    /// A previously attached issuer or a foreign or withdrawn frame cannot attach a driver.
    pub fn new(
        issuer: &mut CadencePolicyIssuer,
        clock: &ControlledCadenceClock,
        source: &'a SourceHandle,
        configuration: &'a SourceConfigurationSnapshot,
        controls: &'a ControlSchedule,
    ) -> Result<Self, CadenceRefusal> {
        if issuer.attached {
            return Err(CadenceRefusal::OwnerAttached);
        }
        issuer.check_frame(clock)?;
        issuer.frame = Some(Rc::clone(&clock.frame));
        issuer.attached = true;
        Ok(Self {
            issuer: Rc::clone(&issuer.identity),
            frame: Rc::clone(&clock.frame),
            source,
            configuration,
            controls,
            pending: None,
            installed: None,
            in_flight: None,
        })
    }

    /// Admit sealed evidence without performing any round work.
    /// # Errors
    /// Foreign, stale, conflicting or incorrectly based evidence preserves the owner state.
    pub fn observe(
        &mut self,
        observation: &CadenceObservation,
        clock: &ControlledCadenceClock,
    ) -> Result<(), CadenceRefusal> {
        self.check_context(&observation.facts, clock)?;
        self.issuer.current_operation(observation.facts.operation)?;
        if let Some(pending) = self.pending.as_mut() {
            if !Rc::ptr_eq(&pending.facts, &observation.facts) {
                return Err(CadenceRefusal::PendingUpdate);
            }
            match (pending.stage, observation.evidence) {
                (PendingStage::CommitUnknown, CadenceEvidence::NotCommitted) => {
                    self.pending = None;
                    self.issuer.settle(self.installed_revision());
                }
                (PendingStage::CommitUnknown, CadenceEvidence::Saved) => {
                    pending.stage = PendingStage::Applying;
                }
                (
                    PendingStage::CommitUnknown | PendingStage::Applying,
                    CadenceEvidence::ActivationIndeterminate,
                ) => pending.stage = PendingStage::ActivationUnknown,
                // Duplicate evidence adds no fact and a proven save cannot roll back.
                (PendingStage::CommitUnknown, CadenceEvidence::CommitIndeterminate)
                | (
                    PendingStage::Applying | PendingStage::ActivationUnknown,
                    CadenceEvidence::Saved
                    | CadenceEvidence::CommitIndeterminate
                    | CadenceEvidence::NotCommitted,
                )
                | (PendingStage::ActivationUnknown, CadenceEvidence::ActivationIndeterminate) => {
                    return Err(CadenceRefusal::Observation);
                }
            }
            return Ok(());
        }
        if self.installed_revision() != observation.facts.predecessor {
            return Err(CadenceRefusal::Predecessor);
        }
        let stage: Option<PendingStage> = match observation.evidence {
            CadenceEvidence::CommitIndeterminate => Some(PendingStage::CommitUnknown),
            CadenceEvidence::Saved => Some(PendingStage::Applying),
            CadenceEvidence::ActivationIndeterminate => Some(PendingStage::ActivationUnknown),
            CadenceEvidence::NotCommitted => None,
        };
        self.pending = stage.map(|stage: PendingStage| PendingUpdate {
            facts: Rc::clone(&observation.facts),
            stage,
        });
        if stage.is_none() {
            self.issuer.settle(self.installed_revision());
        }
        Ok(())
    }

    /// Install the complete original saved schedule before acknowledging activation.
    /// Transfer any unread completed claim from the replaced schedule in the acknowledgement.
    /// # Errors
    /// Foreign, mismatched or unresolved save evidence cannot install a schedule.
    /// Failure to invalidate the prior round preserves the issuer fence.
    pub fn activate(
        &mut self,
        update: &CadenceUpdate,
        clock: &ControlledCadenceClock,
    ) -> Result<CadenceActivation, CadenceRefusal> {
        self.check_context(&update.facts, clock)?;
        self.issuer.current_operation(update.facts.operation)?;
        let pending: &PendingUpdate = self.pending.as_ref().ok_or(CadenceRefusal::Observation)?;
        if !Rc::ptr_eq(&pending.facts, &update.facts)
            || matches!(pending.stage, PendingStage::CommitUnknown)
        {
            return Err(CadenceRefusal::Observation);
        }
        if let Some(active) = self.in_flight.as_ref()
            && self
                .installed
                .as_ref()
                .is_some_and(|current: &InstalledSchedule| {
                    Rc::ptr_eq(&current.facts, &active.claim.facts)
                })
        {
            active
                .handle
                .invalidate()
                .map_err(|_: PilotError| CadenceRefusal::RoundInvalidation)?;
        }
        let previous_round: Option<CadenceRoundReceipt> = self
            .installed
            .replace(InstalledSchedule {
                facts: Rc::clone(&pending.facts),
                claim: RoundClaim::Unspent,
            })
            .and_then(|mut previous: InstalledSchedule| previous.take_round_receipt());
        self.pending = None;
        self.issuer.settle(self.installed_revision());
        Ok(CadenceActivation {
            status: self.current_status(),
            previous_round,
        })
    }

    /// Recover a lost reply by reading the actual installed operation.
    /// # Errors
    /// Refuse foreign or superseded operations, an unresolved update or a withdrawn frame.
    pub fn readback(
        &self,
        update: &CadenceUpdate,
        clock: &ControlledCadenceClock,
    ) -> Result<CadenceStatus, CadenceRefusal> {
        self.check_context(&update.facts, clock)?;
        if self.issuer.has_unresolved()
            || !self
                .installed
                .as_ref()
                .is_some_and(|installed: &InstalledSchedule| {
                    Rc::ptr_eq(&installed.facts, &update.facts)
                })
        {
            return Err(CadenceRefusal::Observation);
        }
        self.status(clock)
    }

    /// Read saved and installed facts from this owner, even after frame withdrawal.
    /// # Errors
    /// A foreign clock cannot report status for this owner.
    pub fn status(&self, clock: &ControlledCadenceClock) -> Result<CadenceStatus, CadenceRefusal> {
        if !Rc::ptr_eq(&self.frame, &clock.frame) {
            return Err(CadenceRefusal::ClockFrame);
        }
        Ok(self.current_status())
    }

    /// Project installation and availability from this owner's already checked frame.
    fn current_status(&self) -> CadenceStatus {
        let installed: Option<NonZeroU64> = self.installed_revision();
        let (saved, activity): (Option<NonZeroU64>, CadenceActivity) = match self.pending.as_ref() {
            Some(update) => match update.stage {
                PendingStage::CommitUnknown => (installed, CadenceActivity::Indeterminate),
                PendingStage::Applying => (Some(update.facts.candidate), CadenceActivity::Applying),
                PendingStage::ActivationUnknown => {
                    (Some(update.facts.candidate), CadenceActivity::Indeterminate)
                }
            },
            None if self.issuer.has_unresolved() => (installed, CadenceActivity::Indeterminate),
            None if installed.is_some() => (installed, CadenceActivity::Effective),
            None => (None, CadenceActivity::Unconfigured),
        };
        let mut status: CadenceStatus = CadenceStatus {
            saved,
            installed,
            frame: self.frame.label,
            activity: if self.frame.reading.get().is_some() {
                activity
            } else {
                CadenceActivity::FrameUnavailable
            },
            interval: None,
            due: None,
            cutoff: None,
            claimed: false,
        };
        if let Some(schedule) = self.installed.as_ref() {
            let (interval, due, cutoff): (Duration, Instant, Instant) =
                schedule.facts.timing.coordinates;
            status.interval = Some(interval);
            status.due = Some(due);
            status.cutoff = Some(cutoff);
            status.claimed = !matches!(schedule.claim, RoundClaim::Unspent);
        }
        status
    }

    /// Borrow the first actual outcome while this revision remains installed
    /// and its receipt is still held.
    #[must_use]
    pub fn round_outcome(&self) -> Option<&CadenceRoundOutcome> {
        match &self.installed.as_ref()?.claim {
            RoundClaim::Spent(completed) => completed
                .as_ref()
                .map(|round: &CompletedRound| &round.outcome),
            RoundClaim::Unspent => None,
        }
    }

    /// Transfer the installed schedule's completed claim once.
    ///
    /// The claim remains spent. A borrowed result or an absent result does
    /// not alter the original worker or its pending settlement.
    ///
    /// ```compile_fail
    /// #![deny(unused_must_use)]
    /// use nevrotick_engine::cadence::ControlledCadence;
    /// fn discard(driver: &mut ControlledCadence<'_>) {
    ///     driver.take_round_receipt();
    /// }
    /// ```
    ///
    /// ```
    /// use nevrotick_engine::cadence::{CadenceRoundOutcome, CadenceRoundReceipt, ControlledCadence};
    /// fn receive(driver: &mut ControlledCadence<'_>) -> Option<CadenceRoundOutcome> {
    ///     driver.take_round_receipt().map(CadenceRoundReceipt::into_outcome)
    /// }
    /// ```
    #[must_use = "handle the original cadence round receipt"]
    pub fn take_round_receipt(&mut self) -> Option<CadenceRoundReceipt> {
        self.installed.as_mut()?.take_round_receipt()
    }

    /// Claim a due schedule before binding, entropy or I/O and retain its first result.
    pub fn trigger(
        &mut self,
        clock: &ControlledCadenceClock,
        config: AddressRoundConfig,
    ) -> CadenceTrigger {
        let started: CadenceRoundStart<'a> = self.start_round(clock, config);
        self.run_started_round(started)
    }

    /// Spend one due claim on a protected loopback series with the installed
    /// cutoff. Never select a plain address round or start a second job.
    ///
    /// This explicit controlled call stays on the clock owner's thread until
    /// synchronous collection returns, which can be later than the cutoff.
    /// It requires an empty address-driver timer schedule. The managed worker
    /// owns power observation and cancellation. No native mapping is supplied.
    /// Inspect the original receipt separately from the trigger disposition.
    /// Unconfirmed retirement keeps this frame unavailable for further rounds.
    #[cfg(all(feature = "ke-association-prototype", windows))]
    pub fn trigger_nts_protected_series(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
    ) -> CadenceTrigger {
        self.trigger_series_with(
            clock,
            authority,
            None,
            SourcePolicyAuthority::invoke_selected_series_before,
        )
    }

    /// Receive one original save after collection. Observe even an uncertain
    /// commit so it fences later work. Only the exact saved operation may
    /// install here, with a current reading and no extension of the session.
    /// # Errors
    /// Preserve issuer, observation, clock and timing refusals in that order.
    #[cfg(all(
        feature = "ke-association-prototype",
        any(windows, all(test, target_os = "linux"))
    ))]
    fn replace_after_join<'update>(
        &mut self,
        clock: &mut ControlledCadenceClock,
        cutoff: Instant,
        replace: impl FnOnce(
            &mut ControlledCadenceClock,
        )
            -> Result<(&'update CadenceUpdate, CadenceObservation), CadenceRefusal>,
    ) -> Result<CadenceActivation, CadenceRefusal> {
        let joined: Instant = Instant::now();
        let (update, saved): (&CadenceUpdate, CadenceObservation) = replace(clock)?;
        self.observe(&saved, clock)?;
        if saved.evidence != CadenceEvidence::Saved
            || self.issuer.current_operation(saved.facts.operation)?.latest
                != Some(CadenceEvidence::Saved)
        {
            return Err(CadenceRefusal::Observation);
        }
        let reading: Instant = clock.read_in(&self.frame)?;
        if reading < joined
            || reading > Instant::now()
            || update.facts.timing.coordinates.2 > cutoff
        {
            return Err(CadenceRefusal::Timing);
        }
        self.activate(update, clock)
    }

    /// Keep the original exposed receipt accurate even when the synchronous
    /// editor unwinds. The only recovery is to close the observer, leave the
    /// frame fenced, then propagate the same payload.
    #[cfg(all(
        feature = "ke-association-prototype",
        any(windows, all(test, target_os = "linux"))
    ))]
    fn record_installed_close(&mut self, error: std::num::NonZeroU32) {
        if let Some(schedule) = self.installed.as_mut()
            && let RoundClaim::Spent(Some(completed)) = &mut schedule.claim
        {
            completed.outcome.record_close(error);
        }
    }

    /// Keep both spends on the ordinary guarded path. The synchronous owner
    /// alone can release the frame between operations. No revision callback runs with
    /// a borrowed frame or sees a provisional close result.
    #[cfg(all(
        feature = "ke-association-prototype",
        any(windows, all(test, target_os = "linux"))
    ))]
    pub(crate) fn trigger_change_with<'update, Owner>(
        &mut self,
        clock: &mut ControlledCadenceClock,
        replace: impl FnOnce(
            &mut ControlledCadenceClock,
        )
            -> Result<(&'update CadenceUpdate, CadenceObservation), CadenceRefusal>,
        mut owner: Owner,
        mut acquire: impl FnMut(
            &mut Owner,
            &SourceConfigurationSnapshot,
            Instant,
            Option<&ManagedProtectedSeriesReport>,
        )
            -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>,
        close: impl FnOnce(Owner) -> Option<std::num::NonZeroU32>,
    ) -> CadenceChange {
        let expected: &SourceConfigurationSnapshot = self.configuration;
        let first: CadenceTrigger = self.trigger_protected(
            clock,
            Some(expected),
            |cutoff: Instant| acquire(&mut owner, expected, cutoff, None),
            |report: &ManagedProtectedSeriesReport| report.power_unregistration_error().is_none(),
            CadenceRoundOutcome::ProtectedSeries,
        );
        if first != CadenceTrigger::Claimed {
            return CadenceChange::Original(first);
        }
        let mut result: CadenceChange = CadenceChange::Original(first);
        if self
            .round_outcome()
            .and_then(CadenceRoundOutcome::preceding_series)
            .is_some()
            && let Some(cutoff) = self.current_status().cutoff
            && Instant::now() < cutoff
        {
            self.frame.active.replace(ActiveRound::Protected);
            // Never continue after an unwound edit. Access the driver only
            // to attach the real close result to its already committed claim.
            let next: Result<CadenceActivation, CadenceRefusal> =
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    self.replace_after_join(clock, cutoff, replace)
                })) {
                    Ok(result) => result,
                    Err(payload) => {
                        if let Some(error) = close(owner) {
                            self.record_installed_close(error);
                        }
                        std::panic::resume_unwind(payload);
                    }
                };
            self.frame.active.replace(ActiveRound::Idle);
            result = match next {
                Err(reason) => CadenceChange::Refused(reason),
                Ok(activation) => {
                    let previous: Option<&ManagedProtectedSeriesReport> =
                        activation.previous_round.as_ref().and_then(
                            |receipt: &CadenceRoundReceipt| receipt.outcome().preceding_series(),
                        );
                    let trigger: CadenceTrigger = self.trigger_protected(
                        clock,
                        Some(expected),
                        |limit: Instant| {
                            let prior: &ManagedProtectedSeriesReport =
                                previous.ok_or_else(|| {
                                    SourceProtectedProbeFailure::from_source_policy(
                                        SourcePolicyError::Stale,
                                    )
                                })?;
                            acquire(&mut owner, expected, limit, Some(prior))
                        },
                        |report: &ManagedProtectedSeriesReport| {
                            report.power_unregistration_error().is_none()
                        },
                        CadenceRoundOutcome::ProtectedSeries,
                    );
                    CadenceChange::Activated {
                        activation: Box::new(activation),
                        trigger,
                    }
                }
            };
        }

        let retired: bool = matches!(
            self.frame.active.replace(ActiveRound::Protected),
            ActiveRound::Idle
        );
        if let Some(error) = close(owner) {
            if let CadenceChange::Activated { activation, .. } = &mut result
                && let Some(prior) = &mut activation.previous_round
            {
                prior.outcome.record_close(error);
            }
            self.record_installed_close(error);
        } else if retired {
            self.frame.active.replace(ActiveRound::Idle);
        }
        result
    }

    /// Spend this due claim on one explicitly selected maintenance series.
    /// The full catalogue of two to sixteen sources must still start
    /// at the installed anchor.
    /// Other positions may be disabled. They are never contacted or reset.
    ///
    /// Inspect the selected source's `ProtectedSeries` result and its
    /// cleanup, even on refusal. This synchronous loopback request has the
    /// original cutoff and retirement rules. It requests no fallback, quorum
    /// change, comparison or clock effect and supplies no native mapping.
    #[cfg(all(feature = "ke-association-prototype", windows))]
    pub fn trigger_nts_protected_maintenance(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        selected: &SourceConfigurationSnapshot,
    ) -> CadenceTrigger {
        self.trigger_series_with(
            clock,
            authority,
            Some((expected, selected)),
            SourcePolicyAuthority::invoke_selected_series_before,
        )
    }

    /// Spend the installed claim on one protected pass, anchored at the
    /// driver's original source. The issuer supplies timing only. The caller
    /// supplies the full current catalogue, projection horizon and configured
    /// quorum at the trigger. The catalogue reauthorizes each original job.
    ///
    /// Collection and shared observer cleanup are synchronous and can outlast
    /// the cutoff. No retry, fallback, native mapping or clock effect follows.
    /// Inspect the receipt for partial acquisition and comparison refusals.
    #[cfg(all(feature = "ke-association-prototype", windows))]
    pub fn trigger_nts_protected_quorum(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
    ) -> CadenceTrigger {
        self.trigger_quorum_with(
            clock,
            authority,
            expected,
            horizon,
            quorum,
            SourcePolicyAuthority::invoke_nts_protected_quorum_before,
        )
    }

    /// Claim one comparison and an ordered renewal on the same roster.
    /// The entire request, including its distance ceiling, is fixed before
    /// any acquisition. A refused comparison stops further replacements.
    /// Inspect the receipt for the original estimate, intermediate roles,
    /// any later earned estimate and independent retirement failures.
    /// Neither a delayed close nor a replacement schedule grants more work.
    /// This controlled request supplies no timing or correction authority.
    #[cfg(all(feature = "ke-association-prototype", windows))]
    pub fn trigger_nts_protected_refresh(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        combination: (
            FixtureConditionedCombinationParameters,
            FixtureRootDistanceLimit,
        ),
    ) -> CadenceTrigger {
        self.trigger_refresh_with(
            clock,
            authority,
            expected,
            (horizon, quorum),
            combination,
            SourcePolicyAuthority::invoke_nts_protected_combination_refresh_before,
        )
    }

    /// Keep both passes in the original claim until every attempted job
    /// and the single observation have retired, even on a partial renewal.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    fn trigger_refresh_with(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        (horizon, quorum): (MonotonicDurationNs, ConfiguredQuorum),
        (settings, limit): (
            FixtureConditionedCombinationParameters,
            FixtureRootDistanceLimit,
        ),
        invoke: impl FnOnce(
            &SourcePolicyAuthority,
            &[SourceConfigurationSnapshot],
            Instant,
            MonotonicDurationNs,
            ConfiguredQuorum,
            FixtureConditionedCombinationParameters,
            FixtureRootDistanceLimit,
        )
            -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure>,
    ) -> CadenceTrigger {
        self.trigger_protected(
            clock,
            expected.first(),
            |cutoff: Instant| {
                invoke(
                    authority, expected, cutoff, horizon, quorum, settings, limit,
                )
            },
            |pair: &ManagedProtectedCataloguePairReport| {
                pair.first().permits_cadence_release()
                    && pair
                        .second()
                        .is_none_or(ManagedProtectedCatalogueReport::permits_cadence_release)
            },
            CadenceRoundOutcome::ProtectedRefresh,
        )
    }

    /// Replace the Windows invocation only in a controlled test.
    #[cfg(all(feature = "ke-association-prototype", test))]
    pub(crate) fn trigger_refresh_for_test(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        selection: (MonotonicDurationNs, ConfiguredQuorum),
        combination: (
            FixtureConditionedCombinationParameters,
            FixtureRootDistanceLimit,
        ),
        invoke: impl FnOnce(
            &SourcePolicyAuthority,
            &[SourceConfigurationSnapshot],
            Instant,
            MonotonicDurationNs,
            ConfiguredQuorum,
            FixtureConditionedCombinationParameters,
            FixtureRootDistanceLimit,
        )
            -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure>,
    ) -> CadenceTrigger {
        self.trigger_refresh_with(clock, authority, expected, selection, combination, invoke)
    }

    /// A single-series claim uses its own anchor unless a complete maintenance
    /// selection is supplied. Check it after the claim and before the adapter.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    fn trigger_series_with(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        maintenance: Option<(&[SourceConfigurationSnapshot], &SourceConfigurationSnapshot)>,
        invoke: impl FnOnce(
            &SourcePolicyAuthority,
            AcquisitionTarget<'_>,
            Instant,
        )
            -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>,
    ) -> CadenceTrigger {
        let original: &SourceConfigurationSnapshot = self.configuration;
        let first: Option<&SourceConfigurationSnapshot> = match maintenance {
            Some((roster, _)) => roster.first(),
            None => Some(original),
        };
        self.trigger_protected(
            clock,
            first,
            |cutoff: Instant| {
                let selected: AcquisitionTarget<'_> = if let Some((roster, member)) = maintenance {
                    authority
                        .check_maintenance_source(roster, member, cutoff)
                        .map_err(SourceProtectedProbeFailure::from_source_policy)?;
                    AcquisitionTarget::Maintenance(member)
                } else {
                    AcquisitionTarget::Direct(original)
                };
                invoke(authority, selected, cutoff)
            },
            |report: &ManagedProtectedSeriesReport| report.power_unregistration_error().is_none(),
            CadenceRoundOutcome::ProtectedSeries,
        )
    }

    /// Keep the original selection and settings intact through the one call.
    /// The catalogue owner checks all members before opening the observer.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    fn trigger_quorum_with(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        invoke: impl FnOnce(
            &SourcePolicyAuthority,
            &[SourceConfigurationSnapshot],
            Instant,
            MonotonicDurationNs,
            ConfiguredQuorum,
        )
            -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure>,
    ) -> CadenceTrigger {
        self.trigger_protected(
            clock,
            expected.first(),
            |cutoff: Instant| invoke(authority, expected, cutoff, horizon, quorum),
            ManagedProtectedCatalogueReport::permits_cadence_release,
            CadenceRoundOutcome::ProtectedQuorum,
        )
    }

    /// Borrow the frame through the original protected invocation. Unwinding,
    /// missing collection or uncertain observer cleanup holds the reservation.
    /// The typed report survives a refused comparison or cleanup failure.
    #[cfg(all(feature = "ke-association-prototype", any(windows, test)))]
    fn trigger_protected<T>(
        &mut self,
        clock: &ControlledCadenceClock,
        first: Option<&SourceConfigurationSnapshot>,
        invoke: impl FnOnce(Instant) -> Result<T, SourceProtectedProbeFailure>,
        retired: fn(&T) -> bool,
        retain: fn(Box<Result<T, SourceProtectedProbeFailure>>) -> CadenceRoundOutcome,
    ) -> CadenceTrigger {
        let source: &SourceHandle = self.source;
        let expected: &SourceConfigurationSnapshot = self.configuration;
        let controls: &ControlSchedule = self.controls;
        let mut due: DueRound<'_> = match self.claim_due(clock, Some(Instant::now())) {
            Err(disposition) => return disposition,
            Ok(due) => due,
        };
        let cutoff: Instant = due.claim.facts.timing.coordinates.2;
        if due.claim.reading >= cutoff || Instant::now() >= cutoff {
            return due.finish(CadenceRoundOutcome::CutoffElapsed);
        }
        if controls.stop_after.is_some() || controls.invalidate_after.is_some() {
            return due.finish(CadenceRoundOutcome::IncompatibleTimers);
        }
        if !source.identity().same_source(expected.source_identity())
            || !first.is_some_and(|anchor: &SourceConfigurationSnapshot| {
                anchor.same_configuration(expected)
            })
        {
            return due.finish(CadenceRoundOutcome::SourceRefused(
                SourcePolicyError::ConfigurationChanged,
            ));
        }

        *due.active = ActiveRound::Protected;
        let result: Result<T, SourceProtectedProbeFailure> = invoke(cutoff);
        let released: bool = match &result {
            Ok(report) => retired(report),
            Err(error) => error.permits_cadence_release(),
        };
        if released {
            *due.active = ActiveRound::Idle;
        }
        due.finish(retain(Box::new(result)))
    }

    /// Keep the controlled quorum adapter outside non-test callers.
    #[cfg(all(feature = "ke-association-prototype", test))]
    pub(crate) fn trigger_quorum_for_test(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        invoke: impl FnOnce(
            &SourcePolicyAuthority,
            &[SourceConfigurationSnapshot],
            Instant,
            MonotonicDurationNs,
            ConfiguredQuorum,
        )
            -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure>,
    ) -> CadenceTrigger {
        self.trigger_quorum_with(clock, authority, expected, horizon, quorum, invoke)
    }

    /// Keep adapter injection outside all non-test callers.
    #[cfg(all(feature = "ke-association-prototype", test))]
    pub(crate) fn trigger_series_for_test(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        invoke: impl FnOnce(
            &SourcePolicyAuthority,
            &SourceConfigurationSnapshot,
            Instant,
        )
            -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>,
    ) -> CadenceTrigger {
        self.trigger_series_with(clock, authority, None, |owner, target, cutoff| {
            invoke(owner, target.original(), cutoff)
        })
    }

    /// Control only the KE and timing adapter after the actual maintenance checks.
    #[cfg(all(feature = "ke-association-prototype", test))]
    pub(crate) fn trigger_maintenance_for_test(
        &mut self,
        clock: &ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        selected: &SourceConfigurationSnapshot,
        invoke: impl FnOnce(
            &SourcePolicyAuthority,
            AcquisitionTarget<'_>,
            Instant,
        )
            -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>,
    ) -> CadenceTrigger {
        self.trigger_series_with(clock, authority, Some((expected, selected)), invoke)
    }

    /// Spend the exact installed claim before any source or transport work.
    /// The controlled address driver admits synthetic readings. A protected
    /// request also requires its reading to have arrived in the local domain.
    /// # Errors
    /// Return the first current refusal without consuming a claim.
    fn claim_due(
        &mut self,
        clock: &ControlledCadenceClock,
        latest: Option<Instant>,
    ) -> Result<DueRound<'_>, CadenceTrigger> {
        let now: Instant = clock
            .read_in(&self.frame)
            .map_err(|_| CadenceTrigger::FrameUnavailable)?;
        if self.issuer.has_unresolved() {
            return Err(CadenceTrigger::Unreconciled);
        }
        let schedule: &mut InstalledSchedule = self
            .installed
            .as_mut()
            .ok_or(CadenceTrigger::Unconfigured)?;
        let active: RefMut<'_, ActiveRound> = self
            .frame
            .active
            .try_borrow_mut()
            .map_err(|_| CadenceTrigger::RoundInFlight)?;
        if !matches!(*active, ActiveRound::Idle) {
            return Err(CadenceTrigger::RoundInFlight);
        }
        if !matches!(schedule.claim, RoundClaim::Unspent) {
            return Err(CadenceTrigger::AlreadyClaimed);
        }
        if latest.is_some_and(|limit: Instant| now > limit) {
            return Err(CadenceTrigger::Early);
        }
        let claim: ClaimedRound =
            ClaimedRound::at_due(&schedule.facts, now).ok_or(CadenceTrigger::Early)?;
        schedule.claim = RoundClaim::Spent(None);
        Ok(DueRound {
            claim,
            schedule,
            active,
        })
    }

    /// Spend one eligible claim and start its configured preparation.
    pub(super) fn start_round(
        &mut self,
        clock: &ControlledCadenceClock,
        config: AddressRoundConfig,
    ) -> CadenceRoundStart<'a> {
        self.start_round_with_prepare(clock, config, ConfiguredAddressRound::prepare_before)
    }

    /// Share exact configured admission with the causal entropy control.
    fn start_round_with_prepare(
        &mut self,
        clock: &ControlledCadenceClock,
        config: AddressRoundConfig,
        prepare: impl FnOnce(
            ConfiguredAddressRound,
            Instant,
        )
            -> Result<Option<(PreparedAddressRound, ControlHandle)>, PilotError>,
    ) -> CadenceRoundStart<'a> {
        let source: &SourceHandle = self.source;
        let expected: &SourceConfigurationSnapshot = self.configuration;
        let due: DueRound<'_> = match self.claim_due(clock, None) {
            Err(disposition) => return CadenceRoundStart::Disposition(disposition),
            Ok(due) => due,
        };
        let claim: &ClaimedRound = &due.claim;
        let (_, _, cutoff): (Duration, Instant, Instant) = claim.facts.timing.coordinates;
        let preparation: Result<(PreparedAddressRound, ControlHandle), CadenceRoundOutcome> =
            if claim.reading >= cutoff {
                Err(CadenceRoundOutcome::CutoffElapsed)
            } else {
                source
                    .address_round_for_configuration(expected, config)
                    .map_err(CadenceRoundOutcome::SourceRefused)
                    .and_then(|bound: ConfiguredAddressRound| {
                        prepare(bound, cutoff)
                            .map_err(CadenceRoundOutcome::PreparationRefused)?
                            .ok_or(CadenceRoundOutcome::CutoffElapsed)
                    })
            };
        match preparation {
            Err(outcome) => CadenceRoundStart::Disposition(due.finish(outcome)),
            Ok((prepared, handle)) => {
                self.in_flight = Some(due.into_flight(&handle));
                CadenceRoundStart::Prepared(CadenceRoundWork {
                    prepared: Box::new(prepared),
                    controls: self.controls,
                    handle,
                })
            }
        }
    }

    /// Settle only the exact original work after the driver and its cleanup returned.
    ///
    /// A current completion stays attached to its installed schedule. A superseded
    /// or withdrawn completion is transferred as history with its original facts.
    /// # Errors
    /// Preserve and return the untouched completion unless it matches both this owner's
    /// retained record and the frame's exact active channel.
    pub(super) fn settle_round(
        &mut self,
        completion: CadenceRoundCompletion,
    ) -> Result<Option<CadenceRoundReceipt>, CadenceRoundCompletion> {
        let Ok(mut frame_active): Result<RefMut<'_, ActiveRound>, std::cell::BorrowMutError> =
            self.frame.active.try_borrow_mut()
        else {
            return Err(completion);
        };
        if !matches!(&*frame_active, ActiveRound::Address(handle) if handle.same_channel(&completion.handle))
        {
            return Err(completion);
        }
        let Some(original): Option<InFlightRound> = self
            .in_flight
            .take_if(|active: &mut InFlightRound| active.handle.same_channel(&completion.handle))
        else {
            return Err(completion);
        };
        *frame_active = ActiveRound::Idle;
        let completed: CompletedRound = CompletedRound {
            claim: original.claim,
            outcome: completion.outcome,
        };
        if self.frame.reading.get().is_some()
            && let Some(schedule) = self.installed.as_mut()
            && Rc::ptr_eq(&schedule.facts, &completed.claim.facts)
        {
            schedule.claim = RoundClaim::Spent(Some(completed));
            return Ok(None);
        }
        Ok(Some(completed.into_receipt()))
    }

    /// Run the synchronous facade through the same start and exact settlement path.
    fn run_started_round(&mut self, started: CadenceRoundStart<'a>) -> CadenceTrigger {
        match started {
            CadenceRoundStart::Disposition(disposition) => disposition,
            CadenceRoundStart::Prepared(work) => {
                match self.settle_round(work.run()) {
                    Ok(_history) => CadenceTrigger::Claimed,
                    // The original frame stays fenced if authentic transfer fails.
                    Err(_unaccepted) => CadenceTrigger::RoundInFlight,
                }
            }
        }
    }

    /// Check every allocation that makes the original update applicable.
    /// # Errors
    /// Refuse another issuer, a different frame or a withdrawn frame.
    fn check_context(
        &self,
        facts: &UpdateFacts,
        clock: &ControlledCadenceClock,
    ) -> Result<(), CadenceRefusal> {
        if !Rc::ptr_eq(&self.issuer, &facts.issuer) {
            return Err(CadenceRefusal::PolicyIssuer);
        }
        if !Rc::ptr_eq(&self.frame, &facts.timing.frame) {
            return Err(CadenceRefusal::ClockFrame);
        }
        clock.read_in(&self.frame)?;
        Ok(())
    }

    /// Read the last actual installation independently of pending policy.
    fn installed_revision(&self) -> Option<NonZeroU64> {
        self.installed
            .as_ref()
            .map(|schedule: &InstalledSchedule| schedule.facts.candidate)
    }

    /// Count or fail only the existing preparation fill in causal tests.
    #[cfg(test)]
    pub(super) fn trigger_with_entropy(
        &mut self,
        clock: &ControlledCadenceClock,
        config: AddressRoundConfig,
        fill: impl FnOnce(&mut [u8; 24]) -> Result<(), PilotError>,
    ) -> CadenceTrigger {
        let started: CadenceRoundStart<'a> = self.start_round_with_prepare(
            clock,
            config,
            |bound: ConfiguredAddressRound, cutoff: Instant| {
                bound.prepare_before_with_entropy(cutoff, fill)
            },
        );
        self.run_started_round(started)
    }
}
