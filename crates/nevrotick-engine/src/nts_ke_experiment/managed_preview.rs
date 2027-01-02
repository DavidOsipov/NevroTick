// SPDX-License-Identifier: GPL-2.0-only
//! Source-owned laboratory KE results after actual worker retirement.

use std::error::Error;
use std::ffi::OsString;
use std::fmt;
use std::net::SocketAddr;
use std::num::{NonZeroU32, NonZeroU64};
use std::sync::{Arc, MutexGuard};
use std::time::{Duration, Instant};

#[cfg(windows)]
use crate::{
    ProtectedNativeCaptureRefusal, ProtectedNativeCaptureSpan, ProtectedNativeClockObservation,
};
#[cfg(any(windows, all(test, target_os = "linux")))]
use crate::{ProtectedNativePairRefusal, clock_capture::NativeCaptureExtent};
use ntp_wire::{NtpTimestamp, RawHeader};

#[cfg(any(windows, all(test, target_os = "linux")))]
use super::receiving::AcquisitionBoundary;
use super::{
    Failed, Failure, InvocationCompletion, ObservedInvocation, ObserverStartError,
    PowerObserverCleanup, ProtectedPairChart, RunFailed, SourceAttempt, SourceHistory, StopHandle,
    association::ledger::{AppliedProtectedControl, Receipt},
    datagram::{ManagedProtectedHistory, ReceivedInvocation, ReceivedManagedSuccessor},
    failure_labels, handoff, io_label, job,
    profile::FullAuthenticationBracket,
    receive_probe,
    receiving::{OrdinaryReportFacts, ReceivedOrdinaryReceipt},
    response::{ControlProtection, ProtectedControlKind},
};
pub use super::{
    power_target::ManagedPowerObservation,
    profile::CertificateTimeProvenance,
    receiving::history::{ProtectedSeriesEvidence, ProtectedSeriesInput},
    receiving::{ProtectedLeapAssessment, ProtectedLeapWarning, ProtectedReceiptAdmission},
    transport_fault::{CertificateCause, TlsCause},
};
use crate::{
    ExperimentalMeasurement, ExperimentalProfile, ExperimentalReferenceNs, MeasurementRefusal,
    RelativeMeasurementRefusal, RunClockContext, SoftwareClock, SourceConfigurationSnapshot,
    SourcePolicyAuthority, SourcePolicyError, relative::reference_from_instants,
    source_policy::AcquisitionTarget,
};

mod catalogue;
#[cfg(test)]
pub(super) use catalogue::{
    CatalogueChoice, CatalogueComparison, CatalogueInputs, CataloguePasses, CatalogueRead,
    ReferenceObserver, ReferenceTurn,
};
#[cfg(all(test, any(windows, target_os = "linux")))]
pub(super) use catalogue::{CatalogueContinuation, CatalogueInstallation, CatalogueTransition};
pub(crate) use catalogue::{CatalogueMovement, SupportedPoll};
pub use catalogue::{
    ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport, ProtectedAgreementKind,
    ProtectedCorrectionObservation, ProtectedOperatorObservation,
};

/// A genuine managed Preview completed and its actual worker returned and joined.
///
/// The retained configuration is historical. It grants no current permission,
/// authenticated sample, protected UDP transmission or clock authority.
#[must_use = "inspect or retain the joined historical Preview result"]
pub struct SourceKePreviewReport {
    /// Only the private packet commit and normal joined receiver can issue this.
    history: Box<handoff::ManagedPreviewHistory>,
    /// Exact nonzero close status, independent of the joined outcome.
    power_unregistration_error: Option<NonZeroU32>,
}

impl SourceKePreviewReport {
    /// Consume the genuine normally joined managed Preview result.
    /// # Errors
    /// Preserve the original run refusal or reject another completion mode.
    pub(super) fn from_run(
        result: Result<super::datagram::ReceivedCompletion, RunFailed>,
        cleanup: PowerObserverCleanup,
    ) -> Result<Self, SourceKePreviewFailure> {
        let received: super::datagram::ReceivedCompletion =
            result.map_err(|failure: RunFailed| SourceKePreviewFailure { failure, cleanup })?;
        let history: Box<handoff::ManagedPreviewHistory> = received
            .into_managed_preview()
            .map_err(|failure: Failure| SourceKePreviewFailure {
                failure: RunFailed::Operation(Failed::from(failure)),
                cleanup,
            })?;
        Ok(Self {
            history,
            power_unregistration_error: cleanup.unregistration_error,
        })
    }

    /// Return the exact nonzero power observer unregistration status on failure.
    #[must_use]
    pub const fn power_unregistration_error(&self) -> Option<NonZeroU32> {
        self.power_unregistration_error
    }

    /// Borrow the exact configuration checked by the original final packet commit.
    #[must_use]
    pub const fn configuration(&self) -> &SourceConfigurationSnapshot {
        self.history.configuration()
    }

    /// Return the complete checked cookie population before Preview preparation.
    #[must_use]
    pub const fn cookie_count(&self) -> usize {
        self.history.summary().cookies
    }

    /// Return the checked aggregate bytes in that original cookie population.
    #[must_use]
    pub const fn cookie_bytes(&self) -> usize {
        self.history.summary().cookie_bytes
    }

    /// Return the actual sealed request length; the packet was never transmitted.
    #[must_use]
    pub const fn packet_bytes(&self) -> usize {
        self.history.summary().packet_bytes
    }
}

impl fmt::Debug for SourceKePreviewReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SourceKePreviewReport { joined: true, transmitted: false, .. }")
    }
}

/// A bounded source, submission, operation or actual worker-custody failure.
///
/// Primary and cleanup observations remain distinct. A failed join or collection
/// supplies no normal retirement acknowledgement and triggers no automatic retry.
#[must_use = "inspect the original Preview failure and independent cleanup observations"]
pub struct SourceKePreviewFailure {
    /// Preserve the actual complete typed disposition without exposing native text.
    failure: RunFailed,
    /// Independent cleanup after successful power observer registration.
    cleanup: PowerObserverCleanup,
}

impl SourceKePreviewFailure {
    /// Whether requesting Stop after an unconfirmed collection failed.
    #[must_use]
    pub const fn power_stop_failed(&self) -> bool {
        self.cleanup.stop_failed
    }

    /// Return the exact nonzero power observer unregistration status on failure.
    #[must_use]
    pub const fn power_unregistration_error(&self) -> Option<NonZeroU32> {
        self.cleanup.unregistration_error
    }

    /// Return a closed stage and cause for the actual outer disposition.
    #[must_use]
    pub fn labels(&self) -> (&'static str, &'static str) {
        match &self.failure {
            RunFailed::CallerContext => ("caller-context", "entered-runtime"),
            RunFailed::PowerRegistration => ("power-registration", "unavailable"),
            RunFailed::Preparation(operation) | RunFailed::Operation(operation) => {
                failure_labels(operation.primary)
            }
            RunFailed::Submission(submission) => (
                "worker-submission",
                match submission {
                    job::SubmitError::Busy => "busy",
                    job::SubmitError::Used => "used",
                    job::SubmitError::Control => "control",
                    job::SubmitError::Spawn(kind) => io_label(*kind),
                },
            ),
            RunFailed::Collection(collection) => (
                "worker-collection",
                match collection {
                    job::CollectError::Busy => "busy",
                    job::CollectError::NotReady => "not-ready",
                    job::CollectError::SelfJoin => "self-join",
                    job::CollectError::EnteredRuntime => "entered-runtime",
                    job::CollectError::Control => "control",
                },
            ),
            RunFailed::Abnormal(joined) => (
                "worker-termination",
                match joined.termination {
                    job::Termination::Panicked => "panicked",
                    job::Termination::Contract(_) => "contract",
                    job::Termination::Returned => "unconfirmed-retirement",
                },
            ),
        }
    }

    /// Borrow the original operation failure even when later retirement failed.
    fn operation_failure(&self) -> Option<&Failed> {
        match &self.failure {
            RunFailed::Preparation(failure) | RunFailed::Operation(failure) => Some(failure),
            RunFailed::Abnormal(joined) => match &joined.operation {
                Some(Err(failure)) => Some(failure),
                Some(Ok(InvocationCompletion::ManagedSuccessor(terminal))) => {
                    terminal.result.as_ref().err()
                }
                Some(Ok(_)) | None => None,
            },
            RunFailed::CallerContext
            | RunFailed::PowerRegistration
            | RunFailed::Submission(_)
            | RunFailed::Collection(_) => None,
        }
    }

    /// Return the original operation's closed labels, separate from worker failure.
    #[must_use]
    pub fn primary_labels(&self) -> Option<(&'static str, &'static str)> {
        self.operation_failure()
            .map(|failure: &Failed| failure_labels(failure.primary))
    }

    /// Return the bounded TLS cause when the original operation failed at handshake.
    /// This is a historical diagnostic. Retry and date admission require separate authority.
    #[must_use]
    pub fn original_handshake_refusal(&self) -> Option<TlsCause> {
        match self.operation_failure()?.primary {
            Failure::Tls(failure) => failure.handshake_refusal(),
            _ => None,
        }
    }

    /// Return independent TLS cleanup refusal without replacing the primary cause.
    #[must_use]
    pub fn cleanup_labels(&self) -> Option<(&'static str, &'static str)> {
        self.operation_failure()
            .and_then(|failure: &Failed| failure.cleanup)
            .map(failure_labels)
    }

    /// Return independent publication-admission cleanup refusal, when observed.
    #[must_use]
    pub fn admission_cleanup_labels(&self) -> Option<(&'static str, &'static str)> {
        self.operation_failure()
            .and_then(|failure: &Failed| failure.admission_cleanup)
            .map(failure_labels)
    }

    /// Retain a typed source refusal without exposing configured names or endpoints.
    #[must_use]
    pub fn source_policy_error(&self) -> Option<SourcePolicyError> {
        match self
            .operation_failure()
            .map(|failure: &Failed| failure.primary)
        {
            Some(Failure::SourcePolicy(error)) => Some(error),
            Some(_) | None => None,
        }
    }

    /// Borrow a real committed configuration recorded before abnormal retirement.
    /// This preserves history but supplies no normal joined success report.
    #[must_use]
    pub fn retained_configuration(&self) -> Option<&SourceConfigurationSnapshot> {
        let Some(InvocationCompletion::ManagedPreview(history)) = self.retained_completion() else {
            return None;
        };
        Some(history.configuration())
    }

    /// Borrow only the real sealed operation success from an abnormal joined outcome.
    fn retained_completion(&self) -> Option<&InvocationCompletion> {
        let RunFailed::Abnormal(joined) = &self.failure else {
            return None;
        };
        match &joined.operation {
            Some(Ok(completion)) => Some(completion),
            Some(Err(_)) | None => None,
        }
    }
}

impl fmt::Debug for SourceKePreviewFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (stage, cause): (&'static str, &'static str) = self.labels();
        formatter
            .debug_struct("SourceKePreviewFailure")
            .field("stage", &stage)
            .field("cause", &cause)
            .finish_non_exhaustive()
    }
}

impl fmt::Display for SourceKePreviewFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (stage, cause): (&'static str, &'static str) = self.labels();
        write!(formatter, "source KE Preview refused: {stage}/{cause}")
    }
}

impl Error for SourceKePreviewFailure {}

/// One explicitly source-authorized protected laboratory exchange, after normal join.
#[must_use = "retain the source revision of the joined laboratory exchange"]
pub struct SourceProtectedProbeReport {
    /// Exact original definition returned only after commit and normal join.
    configuration: SourceConfigurationSnapshot,
    /// Observed local protected request extent, without peer-delivery claims.
    packet_bytes: usize,
    /// Original authenticated peer leap indicator, with unsynchronized replies excluded.
    leap_indicator: u8,
    /// Original monotonic observation admitted by the guarded terminal commit.
    committed_at: Instant,
    /// Checked elapsed monotonic duration from original receive trailing to commit.
    receive_to_commit_delay: Option<Duration>,
    /// Inclusive elapsed bounds from the original application wall-read brackets.
    application_wall_elapsed_bounds: Option<[Duration; 2]>,
    /// Original conditional arithmetic or refusal from the same joined packet history.
    measurement: Result<ExperimentalMeasurement, MeasurementRefusal>,
    /// A failed observer close leaves the original joined report intact.
    power_unregistration_error: Option<NonZeroU32>,
}

impl SourceProtectedProbeReport {
    /// Consume only the genuine normally joined managed Protected result.
    /// # Errors
    /// Refuse another completion mode without manufacturing managed history.
    fn from_completion(
        result: super::datagram::ReceivedCompletion,
        cleanup: PowerObserverCleanup,
    ) -> Result<Self, Failure> {
        let (
            configuration,
            summary,
            leap_indicator,
            committed_at,
            receive_to_commit_delay,
            application_wall_elapsed_bounds,
            measurement,
        ): super::datagram::ManagedProtectedProjection = result.into_managed_protected()?;
        Ok(Self {
            configuration,
            packet_bytes: summary.packet_bytes,
            leap_indicator,
            committed_at,
            receive_to_commit_delay,
            application_wall_elapsed_bounds,
            measurement,
            power_unregistration_error: cleanup.unregistration_error,
        })
    }

    /// Keep the actual worker outcome and independently observed power cleanup.
    ///
    /// # Errors
    /// Preserve pre-submission, worker or joined-mode refusal with its cleanup facts.
    pub(super) fn from_observed(
        observed: Result<ObservedInvocation, ObserverStartError>,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        let ObservedInvocation { result, cleanup }: ObservedInvocation =
            observed.map_err(SourceProtectedProbeFailure::from_observer_start)?;
        let completion: super::datagram::ReceivedCompletion = receive_probe(result)
            .map_err(|failure| SourceProtectedProbeFailure::with_cleanup(failure, cleanup))?;
        Self::from_completion(completion, cleanup).map_err(|failure| {
            SourceProtectedProbeFailure::with_cleanup(
                RunFailed::Operation(Failed::from(failure)),
                cleanup,
            )
        })
    }

    /// Return the exact nonzero power observer unregistration status on failure.
    /// An observer failure does not change the admitted configuration or measurement.
    #[must_use]
    pub const fn power_unregistration_error(&self) -> Option<NonZeroU32> {
        self.power_unregistration_error
    }

    /// The configuration admitted at the original protected reply commit.
    #[must_use]
    pub const fn configuration(&self) -> &SourceConfigurationSnapshot {
        &self.configuration
    }

    /// The exact protected request length submitted by the local adapter.
    #[must_use]
    pub const fn packet_bytes(&self) -> usize {
        self.packet_bytes
    }

    /// Return the original authenticated reply's leap indicator (0, 1 or 2).
    ///
    /// This historical peer claim is independent of source scale and measurement
    /// availability. It grants no calendar, current sample or actuation authority.
    #[must_use]
    pub const fn leap_indicator(&self) -> u8 {
        self.leap_indicator
    }

    /// Return the process-local monotonic observation accepted by the original
    /// guarded reply commit. The measurement keeps its original packet receipt
    /// as its age reference. This historical observation grants no current authority.
    #[must_use]
    pub const fn committed_at(&self) -> Instant {
        self.committed_at
    }

    /// Return the checked monotonic interval from the original receive bracket's
    /// trailing observation to the guarded terminal decision, when representable.
    /// This historical delay is independent of numerical measurement or eligibility.
    #[must_use]
    pub const fn receive_to_commit_delay(&self) -> Option<Duration> {
        self.receive_to_commit_delay
    }

    /// Return the inclusive minimum and maximum monotonic elapsed times between
    /// the original pre-send and receive-return wall reads of this joined exchange.
    /// The minimum pairs the leading receive reading with the trailing pre-send
    /// reading. The maximum pairs the trailing receive and leading pre-send readings.
    ///
    /// The terminal observation participates in order checking. Unavailable bounds
    /// leave the historical exchange and its conditional measurement intact.
    #[must_use]
    pub const fn application_wall_elapsed_bounds(&self) -> Option<[Duration; 2]> {
        self.application_wall_elapsed_bounds
    }

    /// Borrow the original conditional nominal arithmetic, without refreshing its age.
    /// Neither success nor protected completion supplies current sample eligibility.
    ///
    /// # Errors
    /// Preserve the original absent mapping, capture, date, protocol or arithmetic refusal.
    pub fn measurement(&self) -> Result<&ExperimentalMeasurement, MeasurementRefusal> {
        self.measurement.as_ref().map_err(|reason| *reason)
    }
}

/// Forward actual joined component results through the private production projection.
/// # Errors
/// Preserve refusal of an unmanaged or no-send completion.
#[cfg(test)]
pub(super) fn protected_report(
    result: super::datagram::ReceivedCompletion,
) -> Result<SourceProtectedProbeReport, Failure> {
    SourceProtectedProbeReport::from_completion(result, PowerObserverCleanup::default())
}

/// Exercise the same private receipt projection on actual joined component history.
#[cfg(test)]
pub(super) fn protected_receipt(
    result: &super::datagram::ReceivedCompletion,
) -> Option<ManagedProtectedReceipt> {
    result
        .protected()?
        .managed_history()
        .map(ManagedProtectedReceipt::from_history)
}

impl fmt::Debug for SourceProtectedProbeReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SourceProtectedProbeReport { joined: true, transmitted: true, .. }")
    }
}

/// Explicit finite operation plan for the source-owned protected laboratory invocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ManagedProtectedPlan {
    /// One verified KE and one terminal protected request. No successor or retry.
    OneAuthenticatedExchange,
    /// One fresh verified KE, one initial protected request and at most one
    /// successor earned by the first committed ordinary authenticated reply.
    OneAuthenticatedSuccessor,
}

impl ManagedProtectedPlan {
    /// Fix the worker selection before submission and require it again at join.
    pub(super) const fn requests(self) -> job::ProtectedRequests {
        match self {
            Self::OneAuthenticatedExchange => job::ProtectedRequests::Single,
            Self::OneAuthenticatedSuccessor => job::ProtectedRequests::Successor,
        }
    }
}

/// Retain original native history or the checked form moved from the joined receiver.
#[cfg(windows)]
enum ReceiptNativeCaptures {
    /// Original read disposition when the receiver furnished no checked span.
    Historical([Option<ProtectedNativeClockObservation>; 3]),
    /// All three original points checked together at joined receipt transfer.
    Joined(ProtectedNativeCaptureSpan),
}

/// A historical ordinary authenticated reply committed under the original source.
///
/// The receipt records the original packet operation, authenticated peer claims
/// and process-local monotonic observations. It supplies no sample eligibility,
/// measurement or current authority.
#[must_use = "retain the original joined protected receipt"]
pub struct ManagedProtectedReceipt {
    /// Immutable configuration checked by the actual send and final commit.
    configuration: SourceConfigurationSnapshot,
    /// The original historical exchange and its bound endpoints.
    history: Arc<ManagedProtectedHistory>,
    /// Disposition of this exact receipt at the joined receiving boundary.
    admission: ProtectedReceiptAdmission,
    /// Calendar facts from the original guarded commit of this contributor.
    leap: Option<ProtectedLeapAssessment>,
    /// Actual complete local request length.
    packet_bytes: usize,
    /// Checked population before the operation's first checkout.
    initial_cookie_population: (usize, usize),
    /// Authenticated peer leap indicator accepted by ordinary response admission.
    leap_indicator: u8,
    /// Original authenticated stratum octet.
    peer_stratum: u8,
    /// Original authenticated signed precision exponent.
    peer_precision_exponent: i8,
    /// Original authenticated root-delay bits.
    peer_root_delay_bits: u32,
    /// Original authenticated root-dispersion bits.
    peer_root_dispersion_bits: u32,
    /// Original server receive and transmit wire values, in that order.
    peer_timestamps: [NtpTimestamp; 2],
    /// Original guarded operation commit time.
    committed_at: Instant,
    /// Original elapsed time at the guarded join, absent without an ordered timely read.
    acceptance_to_join: Option<Duration>,
    /// Original pre-send, send-return and selected receive-return brackets.
    application_clock_captures: [SoftwareClock; 3],
    /// Original pre-acquisition chart shared by this invocation's receipts.
    run_context: Arc<RunClockContext>,
    /// Original native disposition for each corresponding software observation.
    #[cfg(windows)]
    native_captures: ReceiptNativeCaptures,
    /// Inclusive elapsed bounds from the original pre-send and receive-return reads.
    application_wall_elapsed_bounds: Option<[Duration; 2]>,
}

/// A single ordinary receipt and its conditional calculation. Only the
/// receipt owner can pair a result (including refusal) with its original leg.
/// This historical observation has no freshness or mapping authority.
#[must_use = "handle the measurement or its refusal for this receipt"]
pub(crate) struct MeasuredReceipt<'a> {
    /// Owner of the exact source, timestamps and claims used for this calculation.
    original: &'a ManagedProtectedReceipt,
    /// Result of measuring that receipt with the retained declaration.
    result: Result<ExperimentalMeasurement, MeasurementRefusal>,
}

impl<'a> MeasuredReceipt<'a> {
    /// Borrow only the receipt used to calculate this result.
    pub(crate) const fn original(&self) -> &'a ManagedProtectedReceipt {
        self.original
    }

    /// Consume the association for a public projection or the internal quality calculation.
    /// # Errors
    /// Preserve the original measurement refusal, including a missing declaration.
    pub(crate) fn into_measurement(self) -> Result<ExperimentalMeasurement, MeasurementRefusal> {
        self.result
    }
}

/// Conditional measurements for one controlled history leg. Only the original
/// receipt can supply the exchange and its numeric projections together.
/// A copy is historical and cannot extend custody or authorize a publication.
#[cfg(test)]
#[derive(Clone)]
pub(super) struct SeriesMeasurement {
    /// Identity of the worker allocation used for the calculation.
    exchange: std::sync::Weak<ManagedProtectedHistory>,
    /// Original request ordinal within this protected association.
    serial: usize,
    /// Leading pre-send reading in nanoseconds since the invocation origin.
    send_ns: u64,
    /// Leading receive-return reading in the same chart.
    read_ns: u64,
    /// Trailing receive-return reading used for acquisition age.
    received_ns: u64,
    /// Checked midpoint of the leading edges, retaining the half nanosecond.
    reference: ExperimentalReferenceNs,
    /// Signed phase numerator before conversion to seconds.
    phase: i128,
    /// Checked inputs actually borrowed for this leg, including both frequency endpoints.
    quality: crate::DeclaredQualityAssumptions,
    /// Peer distance for weighting, in seconds.
    distance: f64,
    /// Original root delay and dispersion in seconds, before combining them.
    root_terms: [f64; 2],
    /// Root distance including the peer's advertised contributions, in seconds.
    root_distance: f64,
}

#[cfg(test)]
impl SeriesMeasurement {
    /// Project one checked quality result in its original worker chart.
    /// Retain the exchange as the chart witness without keeping the worker alive.
    /// # Errors
    /// Refuse a foreign chart, reversed capture or unrepresentable relative time
    /// before returning any part of the row. No new observation or authority.
    pub(super) fn from_quality(
        value: &crate::ConditionalQuality<'_, ManagedProtectedReceipt>,
    ) -> Result<Self, Failure> {
        let receipt: &ManagedProtectedReceipt = value.original_receipt();
        let history: &super::datagram::ProtectedHistory = receipt.history.history();
        if !Arc::ptr_eq(&receipt.run_context, history.run_context()) {
            return Err(Failure::Control);
        }
        let reference: ExperimentalReferenceNs =
            receipt.nominal_reference().map_err(|_| Failure::Control)?;
        let [send, _, read]: [SoftwareClock; 3] = receipt.application_clock_captures();
        let received: Instant = receipt.received_at();
        // The midpoint owner checked both leading edges against this origin.
        // Reject even a small trailing reversal before Windows duration arithmetic.
        if received < read.monotonic() {
            return Err(Failure::Control);
        }
        let coordinate = |reading: Instant| -> Result<u64, Failure> {
            let elapsed: Duration = reading
                .checked_duration_since(receipt.run_context.origin)
                .ok_or(Failure::Control)?;
            u64::try_from(elapsed.as_nanos()).map_err(|_| Failure::Control)
        };
        Ok(Self {
            exchange: Arc::downgrade(&receipt.history),
            serial: history.receipt().serial(),
            send_ns: coordinate(send.monotonic())?,
            read_ns: coordinate(read.monotonic())?,
            received_ns: coordinate(received)?,
            reference,
            phase: value.nominal_phase().numerator(),
            quality: *value.declared_assumptions(),
            distance: value.peer_distance_seconds(),
            root_terms: [value.root_delay_seconds(), value.root_dispersion_seconds()],
            root_distance: value.root_distance_seconds(),
        })
    }

    /// Read the original ordinal without conferring exchange identity.
    pub(super) const fn serial(&self) -> usize {
        self.serial
    }

    /// Read the leading pre-send coordinate in invocation nanoseconds.
    pub(super) const fn send_ns(&self) -> u64 {
        self.send_ns
    }

    /// Read the leading receive coordinate in invocation nanoseconds.
    pub(super) const fn read_ns(&self) -> u64 {
        self.read_ns
    }

    /// Read the trailing receive coordinate in invocation nanoseconds.
    pub(super) const fn received_ns(&self) -> u64 {
        self.received_ns
    }

    /// Return the exact historical midpoint in this same chart.
    pub(super) const fn reference(&self) -> ExperimentalReferenceNs {
        self.reference
    }

    /// Compare the original binary64 declarations. The computed dispersion loses the
    /// location of the interval, and numeric equality alone loses the sign of zero.
    pub(super) fn matches_quality(&self, expected: &crate::DeclaredQualityAssumptions) -> bool {
        self.quality.same_declared_bits(expected)
    }

    /// Require allocation identity even for equal packet fields on one association.
    pub(super) fn belongs_to(&self, original: &Arc<ManagedProtectedHistory>) -> bool {
        self.exchange.ptr_eq(&Arc::downgrade(original))
    }

    /// Borrow the exact allocation witness without retaining a worker.
    pub(super) const fn exchange(&self) -> &std::sync::Weak<ManagedProtectedHistory> {
        &self.exchange
    }

    /// Read the signed nominal phase numerator unchanged.
    pub(super) const fn phase(&self) -> i128 {
        self.phase
    }

    /// Read the original peer distance in seconds.
    pub(super) const fn distance(&self) -> f64 {
        self.distance
    }

    /// Read the original root delay and dispersion in seconds without reconstructing them.
    pub(super) const fn root_terms(&self) -> [f64; 2] {
        self.root_terms
    }

    /// Read the original root distance in seconds.
    pub(super) const fn root_distance(&self) -> f64 {
        self.root_distance
    }
}

/// Borrow the private joint handoff without creating a two-operation report.
/// Only conditional calculations leave this observer, never current authority.
#[cfg(test)]
impl super::receiving::FixtureHistory<'_> {
    /// Project the checked originals with their individual delays, then use
    /// the pre-submission declaration for all three measurements. The callback
    /// borrows these projections only during the guarded receiving decision.
    pub(super) fn with_measurements<T>(
        &self,
        observe: impl FnOnce(&[ManagedProtectedReceipt; 3], [MeasuredReceipt<'_>; 3]) -> T,
    ) -> T {
        let originals: [ManagedProtectedReceipt; 3] = self.originals().map(
            |(history, delay): (&Arc<ManagedProtectedHistory>, Duration)| {
                ManagedProtectedReceipt::project(
                    Arc::clone(history),
                    ProtectedReceiptAdmission::FixtureHandoff,
                    None,
                    Some(delay),
                    #[cfg(windows)]
                    None,
                )
            },
        );
        let measurements: [MeasuredReceipt<'_>; 3] =
            originals
                .each_ref()
                .map(|receipt: &ManagedProtectedReceipt| {
                    receipt.conditional_measurement(self.profile())
                });
        observe(&originals, measurements)
    }
}

impl ManagedProtectedReceipt {
    /// Retain historical facts from a path that did not enter managed receiving.
    fn from_history(managed: &Arc<ManagedProtectedHistory>) -> Self {
        Self::project(
            Arc::clone(managed),
            ProtectedReceiptAdmission::NotEvaluated,
            None,
            None,
            #[cfg(windows)]
            None,
        )
    }

    /// Copy only the bounded public facts from genuine joined history.
    fn from_joined(original: ReceivedOrdinaryReceipt) -> Self {
        let OrdinaryReportFacts {
            history,
            admission,
            leap,
            acceptance_to_join,
            #[cfg(windows)]
            checked_span,
        }: OrdinaryReportFacts = original.into_report_facts();
        Self::project(
            history,
            admission,
            leap,
            acceptance_to_join,
            #[cfg(windows)]
            checked_span,
        )
    }

    /// Project original packet facts without reevaluating the receiving decision.
    pub(super) fn project(
        managed: Arc<ManagedProtectedHistory>,
        admission: ProtectedReceiptAdmission,
        leap: Option<ProtectedLeapAssessment>,
        acceptance_to_join: Option<Duration>,
        #[cfg(windows)] checked_span: Option<ProtectedNativeCaptureSpan>,
    ) -> Self {
        let history: &super::datagram::ProtectedHistory = managed.history();
        let receipt: Receipt = history.receipt();
        let header: RawHeader = receipt.fields().header();
        let summary: &super::Summary = managed.summary();
        Self {
            configuration: managed.configuration().clone(),
            admission,
            leap,
            packet_bytes: summary.packet_bytes,
            initial_cookie_population: (summary.cookies, summary.cookie_bytes),
            leap_indicator: header.leap_indicator(),
            peer_stratum: header.stratum(),
            peer_precision_exponent: header.precision(),
            peer_root_delay_bits: header.root_delay_bits(),
            peer_root_dispersion_bits: header.root_dispersion_bits(),
            peer_timestamps: [header.receive_timestamp(), header.transmit_timestamp()],
            committed_at: history.committed_at(),
            acceptance_to_join,
            application_clock_captures: history.captures(),
            run_context: Arc::clone(history.run_context()),
            #[cfg(windows)]
            native_captures: match checked_span {
                Some(span) => ReceiptNativeCaptures::Joined(span),
                None => ReceiptNativeCaptures::Historical(history.native_captures()),
            },
            application_wall_elapsed_bounds: history.application_wall_elapsed_bounds(),
            history: managed,
        }
    }

    /// Calculate conditional numerics solely from this original committed receipt.
    /// No clock reading, current authority, retry or packet effect follows.
    /// Keep a checked refusal bound to the same receipt as a successful result.
    pub(super) fn conditional_measurement(
        &self,
        profile: Option<ExperimentalProfile>,
    ) -> MeasuredReceipt<'_> {
        let history: &super::datagram::ProtectedHistory = self.history.history();
        let [send_before, send_return, receive_return]: [SoftwareClock; 3] = history.captures();
        let receipt: Receipt = history.receipt();
        let result: Result<ExperimentalMeasurement, MeasurementRefusal> =
            crate::measurement::measure_for_source(
                profile,
                Some(self.history.configuration()),
                send_before,
                send_return,
                receive_return,
                receipt.accepted_at(),
                receipt.fields().header(),
            );
        MeasuredReceipt {
            original: self,
            result,
        }
    }

    /// Borrow the original source configuration used by send and commit.
    #[must_use]
    pub const fn configuration(&self) -> &SourceConfigurationSnapshot {
        &self.configuration
    }

    /// Return the original receiving decision, without re-admitting this receipt.
    pub const fn admission(&self) -> ProtectedReceiptAdmission {
        self.admission
    }

    /// Return the original guarded assessment for a committed history row.
    /// An opener, a refusal or a receipt without a mapping has no assessment.
    #[must_use]
    pub const fn leap_assessment(&self) -> Option<ProtectedLeapAssessment> {
        self.leap
    }

    /// Return the original local endpoint for pairing with an independent packet observation.
    #[must_use]
    pub fn local_endpoint(&self) -> SocketAddr {
        self.history.history().endpoints().0
    }

    /// Return the peer endpoint checked for this original authenticated reply.
    #[must_use]
    pub fn peer_endpoint(&self) -> SocketAddr {
        self.history.history().endpoints().1
    }

    /// Compare the allocation created for the original committed exchange.
    ///
    /// The same endpoint pair may occur in separate exchanges. This comparison
    /// identifies historical receipt custody and supplies no admission authority.
    #[must_use]
    pub fn same_exchange(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.history, &other.history)
    }

    /// Check whether both receipts came from the same published KE association.
    ///
    /// Distinct exchanges can use one association. Equality records historical
    /// provenance only and grants no current trust or admission authority.
    #[must_use]
    pub fn same_ke_association(&self, other: &Self) -> bool {
        self.history
            .history()
            .same_ke_association(other.history.history())
    }

    /// Return the verifier and time-input classification of the original KE.
    /// This historical receipt supplies no independent date or current trust.
    #[must_use]
    pub fn certificate_time_provenance(&self) -> CertificateTimeProvenance {
        self.history.history().certificate_time_provenance()
    }

    /// Whether the original full TLS handshake retained complete Windows
    /// verification history. This grants no current trust or sample authority.
    #[cfg(windows)]
    #[must_use]
    pub fn original_native_observed(&self) -> bool {
        self.history.history().authentication().native_observed()
    }

    /// Return inclusive local monotonic bounds for the original full TLS handshake.
    /// The readings surround the call and apply to this process's historical observation.
    /// Component associations and unavailable observations return `None`.
    #[must_use]
    pub fn full_authentication_bracket(&self) -> Option<[Instant; 2]> {
        #[cfg(test)]
        if self.certificate_time_provenance() == CertificateTimeProvenance::Component {
            return None;
        }
        self.history
            .history()
            .full_authentication_bracket()
            .map(FullAuthenticationBracket::bounds)
    }

    /// Read only the synthetic bracket supplied by the joined component fixture.
    #[cfg(test)]
    pub(super) fn component_authentication_bracket(&self) -> Option<[Instant; 2]> {
        if self.certificate_time_provenance() != CertificateTimeProvenance::Component {
            return None;
        }
        self.history
            .history()
            .full_authentication_bracket()
            .map(FullAuthenticationBracket::bounds)
    }

    /// Return the complete locally submitted protected request length in bytes.
    #[must_use]
    pub const fn packet_bytes(&self) -> usize {
        self.packet_bytes
    }

    /// Count and total bytes of the pool before this operation checked out its cookie.
    #[must_use]
    pub const fn initial_cookie_population(&self) -> (usize, usize) {
        self.initial_cookie_population
    }

    /// Return the original authenticated peer claim (0, 1 or 2).
    #[must_use]
    pub const fn leap_indicator(&self) -> u8 {
        self.leap_indicator
    }

    /// Return the original authenticated peer stratum octet.
    #[must_use]
    pub const fn peer_stratum(&self) -> u8 {
        self.peer_stratum
    }

    /// Return the original authenticated precision claim as a signed base-two exponent.
    #[must_use]
    pub const fn peer_precision_exponent(&self) -> i8 {
        self.peer_precision_exponent
    }

    /// Return the original root-delay bits without numeric interpretation.
    #[must_use]
    pub const fn peer_root_delay_bits(&self) -> u32 {
        self.peer_root_delay_bits
    }

    /// Return the original root-dispersion bits without admitting a quality bound.
    #[must_use]
    pub const fn peer_root_dispersion_bits(&self) -> u32 {
        self.peer_root_dispersion_bits
    }

    /// Return the original authenticated server receive and transmit values (T2 and T3).
    ///
    /// The wire values retain all bits, including zero. This historical pair
    /// supplies no era interpretation, clock mapping, freshness or sample eligibility.
    #[must_use]
    pub const fn peer_timestamps(&self) -> [NtpTimestamp; 2] {
        self.peer_timestamps
    }

    /// Return the monotonic observation used by the guarded commit.
    #[must_use]
    pub const fn committed_at(&self) -> Instant {
        self.committed_at
    }

    /// Return the original trailing monotonic receive-return observation.
    #[must_use]
    pub const fn received_at(&self) -> Instant {
        let [_, _, receive]: [SoftwareClock; 3] = self.application_clock_captures;
        receive.mono_after
    }

    /// Return the delay from original packet acceptance to this receipt's
    /// guarded processing read. A later mapping refusal retains the observation.
    /// Missing, reversed or expired reads give no delay. This historical
    /// interval cannot establish current freshness or sample eligibility.
    #[must_use]
    pub const fn acceptance_to_join_delay(&self) -> Option<Duration> {
        self.acceptance_to_join
    }

    /// Return the age from this reply's trailing receive capture to its own
    /// guarded processing read. Include the time spent authenticating the
    /// reply even when no measurement profile or clock mapping is available.
    ///
    /// Missing or reversed observations and overflow yield no age. Reading
    /// these immutable intervals cannot refresh the receipt or authorize use.
    #[must_use]
    pub fn age_at_join(&self) -> Option<Duration> {
        let processing: Duration = self.acceptance_to_join_delay()?;
        let accepted: Instant = self.history.history().receipt().accepted_at();
        accepted
            .checked_duration_since(self.received_at())?
            .checked_add(processing)
    }

    /// Return the pre-send, same-send return and selected receive-return readings,
    /// in that order. Each value holds the original local wall reading and its
    /// two process-local monotonic bracket endpoints.
    ///
    /// These are historical application observations. The wall values supply no
    /// UTC accuracy, trusted date, packet placement or clock mapping.
    #[must_use]
    pub const fn application_clock_captures(&self) -> [SoftwareClock; 3] {
        self.application_clock_captures
    }

    /// Derive the exact nominal reference in this receipt's original invocation chart.
    ///
    /// Use the midpoint of the leading pre-send and receive-return observations,
    /// preserving a half nanosecond. The receipt retains the original age and
    /// chart. This calculation does not observe a clock or establish capture
    /// accuracy, mapping validity, current authority or sample eligibility.
    ///
    /// # Errors
    /// Preserve the shared midpoint owner's order, origin, range and checked-output refusal.
    pub fn nominal_reference(&self) -> Result<ExperimentalReferenceNs, RelativeMeasurementRefusal> {
        let [send, _, read]: [SoftwareClock; 3] = self.application_clock_captures;
        reference_from_instants(self.run_context.origin, send.monotonic(), read.monotonic())
    }

    /// Compare the actual pre-acquisition chart, including allocation identity.
    fn belongs_to_pair(&self, chart: &Arc<ProtectedPairChart>) -> bool {
        self.history
            .pair_chart()
            .is_some_and(|original: &Arc<ProtectedPairChart>| Arc::ptr_eq(original, chart))
    }

    /// Project the original captures only in their exact pre-acquisition pair chart.
    /// # Errors
    /// Refuse a missing or foreign chart and preserve exact midpoint refusals.
    pub(super) fn nominal_reference_on_pair(
        &self,
        chart: &Arc<ProtectedPairChart>,
    ) -> Result<ExperimentalReferenceNs, RelativeMeasurementRefusal> {
        if !self.belongs_to_pair(chart) {
            return Err(RelativeMeasurementRefusal::DifferentRun);
        }
        let [send, _, read]: [SoftwareClock; 3] = self.application_clock_captures;
        reference_from_instants(chart.origin, send.monotonic(), read.monotonic())
    }

    /// Compare the original chart allocation of two historical receipts.
    ///
    /// Equal numeric origins alone do not identify the same invocation. Shared
    /// chart identity permits comparing nominal references within that chart
    /// and conveys no live association, clock mapping or admission authority.
    #[must_use]
    pub fn same_invocation(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.run_context, &other.run_context)
    }

    /// Borrow the retained worker history for independent fixture timing checks.
    /// This passive view grants no admission, clock reading or retry.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn original_worker_history(&self) -> &ManagedProtectedHistory {
        &self.history
    }

    /// Independently check preservation of the actual history's chart allocation.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn retains_run_context(&self, original: &Arc<RunClockContext>) -> bool {
        Arc::ptr_eq(&self.run_context, original)
    }

    /// Return the original native outcomes in the same order as the software brackets.
    ///
    /// Absence identifies an alternate backend that made no native read at
    /// this point. None of the outcomes confers measurement or current authority.
    #[cfg(windows)]
    #[must_use]
    pub const fn application_native_clock_captures(
        &self,
    ) -> [Option<ProtectedNativeClockObservation>; 3] {
        use ProtectedNativeClockObservation::Recorded;

        match &self.native_captures {
            ReceiptNativeCaptures::Historical(captures) => *captures,
            ReceiptNativeCaptures::Joined(span) => {
                let [pre_send, send_return, receive_return]: [
                    windows_platform_native::ClockCoordinates;
                    3
                ] = span.captures();
                [
                    Some(Recorded(pre_send)),
                    Some(Recorded(send_return)),
                    Some(Recorded(receive_return)),
                ]
            }
        }
    }

    /// Observe the original history independently of the joined span projection.
    #[cfg(all(windows, test))]
    pub(super) fn original_native_clock_captures(
        &self,
    ) -> [Option<ProtectedNativeClockObservation>; 3] {
        self.history.history().native_captures()
    }

    /// Observe whether guarded receiving retained a checked native span.
    #[cfg(all(windows, test))]
    pub(super) const fn has_checked_native_capture(&self) -> bool {
        matches!(&self.native_captures, ReceiptNativeCaptures::Joined(_))
    }

    /// Admit the original application brackets for a QPC span comparison.
    ///
    /// # Errors
    /// Refuse missing or failed native observations, a frequency change or
    /// unordered brackets. The authenticated receipt and its original age
    /// remain available on refusal.
    #[cfg(windows)]
    pub fn native_capture_span(
        &self,
    ) -> Result<ProtectedNativeCaptureSpan, ProtectedNativeCaptureRefusal> {
        ProtectedNativeCaptureSpan::from_observations(self.application_native_clock_captures())
    }

    /// Return the inclusive minimum and maximum monotonic intervals between
    /// this exchange's original pre-send and receive-return wall reads.
    /// The minimum pairs the leading receive reading with the trailing pre-send
    /// reading. The maximum pairs the trailing receive and leading pre-send readings.
    ///
    /// Unavailable bounds leave the historical receipt intact. These intervals
    /// include application placement and scheduling delay and supply no UTC mapping.
    #[must_use]
    pub const fn application_wall_elapsed_bounds(&self) -> Option<[Duration; 2]> {
        self.application_wall_elapsed_bounds
    }
}

impl fmt::Debug for ManagedProtectedReceipt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ManagedProtectedReceipt")
            .field("packet_bytes", &self.packet_bytes)
            .field("leap_indicator", &self.leap_indicator)
            .finish_non_exhaustive()
    }
}

/// A historical restriction already applied to the original managed source and peer.
///
/// This carries a restriction decision and how its packet was admitted.
#[must_use = "retain the original applied protected restriction"]
pub struct ManagedProtectedRestriction {
    /// Detached policy effect created only by the original checked owners.
    applied: AppliedProtectedControl,
}

impl ManagedProtectedRestriction {
    /// Return the closed wire code of the applied restriction.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self.applied.kind() {
            ProtectedControlKind::Rate => "RATE",
            ProtectedControlKind::Deny => "DENY",
            ProtectedControlKind::Restrict => "RSTR",
        }
    }

    /// Whether the control packet itself passed S2C authentication.
    #[must_use]
    pub const fn authenticated(&self) -> bool {
        matches!(self.applied.protection(), ControlProtection::Authenticated)
    }

    /// Borrow the exact checked source configuration used by the policy commit.
    #[must_use]
    pub fn configuration(&self) -> &SourceConfigurationSnapshot {
        self.applied.configuration()
    }

    /// Return the exact negotiated endpoint of the consumed protected request.
    #[must_use]
    pub const fn remote(&self) -> SocketAddr {
        self.applied.remote()
    }

    /// Return the original ordinal of the consumed protected request.
    #[must_use]
    pub const fn serial(&self) -> usize {
        self.applied.serial()
    }

    /// Return the monotonic observation used for the original policy decision.
    #[must_use]
    pub const fn decided_at(&self) -> Instant {
        self.applied.decided_at()
    }
}

impl fmt::Debug for ManagedProtectedRestriction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ManagedProtectedRestriction")
            .field("code", &self.code())
            .field("authenticated", &self.authenticated())
            .finish_non_exhaustive()
    }
}

/// Original terminal outcome after normal retirement and physical join.
#[derive(Debug)]
#[expect(
    clippy::large_enum_variant,
    reason = "retain bounded historical receipt facts inline without adding an allocation when projecting completed work"
)]
#[must_use = "inspect the original terminal protected operation outcome"]
pub enum ManagedProtectedTerminal {
    /// The terminal request produced a committed ordinary authenticated receipt.
    Ordinary(ManagedProtectedReceipt),
    /// A protected request produced an applied restriction.
    Restriction(ManagedProtectedRestriction),
    /// The selected packet operation refused and its original cause was retained.
    Refused(SourceProtectedProbeFailure),
}

/// Fixed inline storage ceiling for one historical terminal observation.
const MAX_INLINE_MANAGED_TERMINAL_BYTES: usize = 512;

/// Require renewed layout review before a terminal result exceeds its fixed budget.
const _: () = assert!(size_of::<ManagedProtectedTerminal>() <= MAX_INLINE_MANAGED_TERMINAL_BYTES);

impl ManagedProtectedTerminal {
    /// Snapshot only this attempt's complete published epoch while the slot is held.
    fn publication<const N: usize>(
        &self,
        attempt: &SourceAttempt<'_>,
    ) -> Option<ProtectedSeriesEvidence<N>> {
        let Self::Ordinary(last) = self else {
            return None;
        };
        if last.admission() != ProtectedReceiptAdmission::HistoryCommitted {
            return None;
        }
        attempt.published_series(&last.history)
    }

    /// Preserve the actual joined packet outcome independently of observer close.
    fn from_joined(
        result: Result<super::ManagedSuccessorEffect<ReceivedOrdinaryReceipt>, Failed>,
        cleanup: PowerObserverCleanup,
    ) -> Self {
        match result {
            Ok(super::ManagedSuccessorEffect::Ordinary(history)) => {
                Self::Ordinary(ManagedProtectedReceipt::from_joined(history))
            }
            Ok(super::ManagedSuccessorEffect::Restriction(applied)) => {
                Self::Restriction(ManagedProtectedRestriction { applied })
            }
            Err(failure) => Self::Refused(SourceProtectedProbeFailure::with_cleanup(
                RunFailed::Operation(failure),
                cleanup,
            )),
        }
    }
}

/// Consume an actual joined invocation only for its original request selection.
/// # Errors
/// Preserve startup, collection and abnormal retirement failures together with
/// the observer disposition. Refuse a crossed selection before projecting data.
fn joined_selection(
    observed: Result<ObservedInvocation, ObserverStartError>,
    requests: job::ProtectedRequests,
) -> Result<(Box<ReceivedManagedSuccessor>, PowerObserverCleanup), SourceProtectedProbeFailure> {
    let ObservedInvocation { result, cleanup }: ObservedInvocation =
        observed.map_err(SourceProtectedProbeFailure::from_observer_start)?;
    match result {
        Ok(ReceivedInvocation::ManagedSuccessor(received))
            if received.matches_requests(requests) =>
        {
            Ok((received, cleanup))
        }
        Ok(_) => Err(SourceProtectedProbeFailure::with_cleanup(
            RunFailed::Operation(Failure::Control.into()),
            cleanup,
        )),
        Err(failure) => Err(SourceProtectedProbeFailure::with_cleanup(failure, cleanup)),
    }
}

/// Original Windows observations could not support timing use.
/// The original report retains both the transport facts and raw observations.
#[cfg(windows)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "handle the historical timing observation refusal"]
pub enum ProtectedTimingObservationRefusal {
    /// The original power binding did not supply an observable result.
    PowerUnavailable,
    /// The original binding received a power event before retirement.
    PowerInvalidated,
    /// The requested comparison lacks an original pair of presentation queries.
    PresentationUnavailable,
    /// At least one presentation query failed and its raw result is retained.
    PresentationReadFailed,
    /// At least one successful query reported a mode other than Compatibility.
    UnsupportedPresentation,
    /// At least one adjustment query failed and both raw results are retained.
    AdjustmentReadFailed,
    /// The two successful adjustment observations differ.
    AdjustmentChanged,
    /// The job-facing opening clock bracket could not be read.
    OpeningClockRead(windows_platform_native::ClockReadError),
    /// The job-facing closing clock bracket could not be read.
    ClosingClockRead(windows_platform_native::ClockReadError),
    /// The first closing and second opening clock brackets contradict observed order.
    BetweenJobsClockOrder(ProtectedNativePairRefusal),
}

/// Joined historical results for the explicit managed protected invocation.
///
/// The submitted definition survives even when the worker commits no ordinary
/// receipt. A refused terminal operation can accompany an earlier committed receipt.
/// The counts describe the original invocation's finite aggregate work.
#[must_use = "inspect the original protected receipts and terminal outcome"]
pub struct ManagedProtectedReport {
    /// Original worker selection, even if no packet was submitted.
    plan: ManagedProtectedPlan,
    /// Actual committed single-row epoch. Never inherited from a previous job.
    evidence: Option<ProtectedSeriesEvidence<1>>,
    /// Exact checked definition of the submitted invocation.
    configuration: SourceConfigurationSnapshot,
    /// Only a genuine first commit recorded before successor admission can supply this.
    first: Option<ManagedProtectedReceipt>,
    /// The actual normally joined outcome, independent of earlier receipt custody.
    terminal: ManagedProtectedTerminal,
    /// Original checked experimental declaration retained by the joined receiver.
    profile: Option<ExperimentalProfile>,
    /// First admitted correlated NTS NAK from the pending successor request.
    first_nak_at: Option<Instant>,
    /// A failed observer close is retained independently of normal retirement.
    power_unregistration_error: Option<NonZeroU32>,
    /// Delivery observed through retirement of this invocation's own power binding.
    power_observation: Option<ManagedPowerObservation>,
    /// Actual calls to the local send operation.
    attempted_sends: usize,
    /// Actual complete local datagram submissions.
    fully_submitted_sends: usize,
    /// Unspent work retained from the original driver allowance.
    remaining_driver_work: usize,
    /// Remaining checkout, frame and byte allowance of the admitted association.
    remaining_association_work: Option<(usize, usize, usize)>,
    /// Latest receiving observation, independent of the former job's admission or expiry.
    greatest_receiving_read: Option<Instant>,
    /// Raw clock observations enclosing the original job, if read.
    #[cfg(windows)]
    clock_reads: Option<[super::ManagedClockRead; 2]>,
    /// Original checked outer capture extent or its receiving refusal.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    native_capture_span: Option<Result<NativeCaptureExtent, ProtectedNativePairRefusal>>,
}

impl ManagedProtectedReport {
    /// Forward controlled observations through the original successor projection.
    /// # Errors
    /// Preserve all selection and collection failures.
    #[cfg(test)]
    pub(super) fn from_observed(
        observed: Result<ObservedInvocation, ObserverStartError>,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        Self::from_plan(
            observed,
            ManagedProtectedPlan::OneAuthenticatedSuccessor,
            None,
        )
    }

    /// Consume only joined custody for the explicitly selected managed invocation.
    ///
    /// # Errors
    /// Preserve pre-worker, worker and abnormal-join refusals and observer cleanup.
    /// Reject a joined result produced by a different invocation mode.
    pub(super) fn from_plan(
        observed: Result<ObservedInvocation, ObserverStartError>,
        plan: ManagedProtectedPlan,
        attempt: Option<&SourceAttempt<'_>>,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        let (received, cleanup): (Box<ReceivedManagedSuccessor>, PowerObserverCleanup) =
            joined_selection(observed, plan.requests())?;
        #[cfg(windows)]
        let clock_reads: Option<[super::ManagedClockRead; 2]> = received.clock_reads();
        #[cfg(any(windows, all(test, target_os = "linux")))]
        let native_capture_span: Option<
            Result<NativeCaptureExtent, ProtectedNativePairRefusal>,
        > = received.native_capture_span();
        let profile: Option<ExperimentalProfile> = received.profile();
        let greatest_receiving_read: Option<Instant> = received.greatest_receiving_read();
        let ([first, _], terminal, work): (
            [Option<ReceivedOrdinaryReceipt>; 2],
            super::ManagedSuccessorTerminal<ReceivedOrdinaryReceipt>,
            super::datagram::JoinedDatagramWork,
        ) = received.into_parts();
        let (configuration, (attempted_sends, fully_submitted_sends, remaining_driver_work)): (
            SourceConfigurationSnapshot,
            (usize, usize, usize),
        ) = work.into_parts();
        let super::ManagedSuccessorTerminal {
            result,
            first_nak_at,
            remaining_association_work,
        }: super::ManagedSuccessorTerminal<ReceivedOrdinaryReceipt> = terminal;
        let terminal: ManagedProtectedTerminal =
            ManagedProtectedTerminal::from_joined(result, cleanup);
        Ok(Self {
            plan,
            evidence: attempt.and_then(|owner: &SourceAttempt<'_>| terminal.publication(owner)),
            configuration,
            first: first.map(ManagedProtectedReceipt::from_joined),
            terminal,
            profile,
            first_nak_at,
            power_unregistration_error: cleanup.unregistration_error,
            power_observation: cleanup.managed_observation,
            attempted_sends,
            fully_submitted_sends,
            remaining_driver_work,
            remaining_association_work,
            greatest_receiving_read,
            #[cfg(windows)]
            clock_reads,
            #[cfg(any(windows, all(test, target_os = "linux")))]
            native_capture_span,
        })
    }

    /// Borrow the submitted source definition, including after a no-receipt refusal.
    /// This historical snapshot grants no current source or sample authority.
    #[must_use]
    pub const fn configuration(&self) -> &SourceConfigurationSnapshot {
        &self.configuration
    }

    /// Return the historical QPC and raw `FILETIME` comparison made at this job's joined take.
    ///
    /// `None` means the receiver did not obtain two checked ordinary spans.
    /// Success records a shared QPC frequency, ordered spans and a nondecreasing
    /// wall reading from the first receipt's end to the successor's start. Independent
    /// continuity, retirement, calibration and current-admission checks still apply.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    #[must_use]
    pub const fn native_capture_pair(&self) -> Option<Result<(), ProtectedNativePairRefusal>> {
        match self.native_capture_span {
            Some(Ok(_)) => Some(Ok(())),
            Some(Err(refusal)) => Some(Err(refusal)),
            None => None,
        }
    }

    /// Borrow the two full Windows spans checked by the original joined receiver.
    ///
    /// Returns the first exchange and its successor only after both original
    /// spans passed the joined comparison. This is historical capture evidence.
    /// Calibration, power retirement and current clock authority have separate checks.
    #[cfg(windows)]
    #[must_use]
    pub fn joined_native_capture_spans(&self) -> Option<[&ProtectedNativeCaptureSpan; 2]> {
        if !matches!(self.native_capture_pair(), Some(Ok(()))) {
            return None;
        }
        let (Some(first), ManagedProtectedTerminal::Ordinary(successor)): (
            &Option<ManagedProtectedReceipt>,
            &ManagedProtectedTerminal,
        ) = (&self.first, &self.terminal) else {
            return None;
        };
        match (&first.native_captures, &successor.native_captures) {
            (ReceiptNativeCaptures::Joined(first), ReceiptNativeCaptures::Joined(successor)) => {
                Some([first, successor])
            }
            _ => None,
        }
    }

    /// Return the original Windows process presentation before submission and after joined take.
    ///
    /// Each outcome retains the native query refusal or observed mode. Absence means
    /// the backend did not take these observations. Equal modes describe only the two
    /// reads and supply no continuity, clock mapping or sample eligibility.
    #[cfg(windows)]
    #[must_use]
    pub const fn process_leap_presentation(
        &self,
    ) -> Option<
        [Result<
            windows_platform_native::LeapPresentation,
            windows_platform_native::LeapPresentationError,
        >; 2],
    > {
        match self.clock_reads {
            Some([before, after]) => Some([before.presentation, after.presentation]),
            None => None,
        }
    }

    /// Return the original adjustment results before submission and after joined take.
    ///
    /// Each result is the raw Windows setting or original Win32 error. Agreement
    /// describes the two reads and grants no clock continuity or mapping authority.
    #[cfg(windows)]
    #[must_use]
    pub const fn clock_adjustment_reads(
        &self,
    ) -> Option<[Result<windows_platform_native::ClockAdjustment, u32>; 2]> {
        let Some([before, after]): Option<[super::ManagedClockRead; 2]> = self.clock_reads else {
            return None;
        };
        match (before.adjustment, after.adjustment) {
            (
                super::ManagedAdjustmentRead::Native(before),
                super::ManagedAdjustmentRead::Native(after),
            ) => Some([before, after]),
            #[cfg(test)]
            _ => None,
        }
    }

    /// Observe the settings consumed by the timing guard in joined-worker controls.
    #[cfg(all(windows, test))]
    pub(super) const fn clock_adjustment_settings(
        &self,
    ) -> Option<[Result<super::RawClockAdjustment, u32>; 2]> {
        match self.clock_reads {
            Some([before, after]) => {
                Some([before.adjustment.settings(), after.adjustment.settings()])
            }
            None => None,
        }
    }

    /// Return the plan bound to this original submission, regardless of outcome.
    #[must_use]
    pub const fn plan(&self) -> ManagedProtectedPlan {
        self.plan
    }

    /// Read the sole row installed by the terminal receipt, if any.
    /// This historical warmup observation grants no current freshness or vote.
    #[must_use]
    pub const fn evidence(&self) -> Option<&ProtectedSeriesEvidence<1>> {
        self.evidence.as_ref()
    }

    /// Borrow the nonterminal opener. A single exchange has only a terminal.
    #[must_use]
    pub const fn first(&self) -> Option<&ManagedProtectedReceipt> {
        self.first.as_ref()
    }

    /// Borrow the terminal outcome after normal retirement and actual join.
    #[must_use]
    pub const fn terminal(&self) -> &ManagedProtectedTerminal {
        &self.terminal
    }

    /// Borrow both ordinary receipts as a pair only when neither leg is missing.
    fn ordinary_receipts(&self) -> Option<[&ManagedProtectedReceipt; 2]> {
        match &self.terminal {
            ManagedProtectedTerminal::Ordinary(terminal) => Some([self.first.as_ref()?, terminal]),
            ManagedProtectedTerminal::Restriction(_) | ManagedProtectedTerminal::Refused(_) => None,
        }
    }

    /// Measure both original receive ages at the terminal receipt's guarded read.
    ///
    /// Both processing reads must reach the worker's terminal commit in order.
    /// The first age includes any time spent between the two processing reads.
    /// Return the first and successor ages in that order, or `None` if either
    /// receipt or ordered observation is absent or an interval is unrepresentable.
    /// A later mapping or quality refusal can retain both historical times.
    /// This neither samples a clock nor establishes freshness or eligibility.
    #[must_use]
    pub fn receive_ages_at_terminal_join(&self) -> Option<[Duration; 2]> {
        let (_, ages): (Instant, [Duration; 2]) = self.terminal_join_observation()?;
        Some(ages)
    }

    /// Keep the original terminal read with both ages for later comparison.
    /// Borrow only this job. Missing or inconsistent reads yield no observation.
    fn terminal_join_observation(&self) -> Option<(Instant, [Duration; 2])> {
        let [first, terminal]: [&ManagedProtectedReceipt; 2] = self.ordinary_receipts()?;
        let terminal_age: Duration = terminal.age_at_join()?;
        let closing: Instant = terminal.received_at().checked_add(terminal_age)?;
        // The greatest observed time can also be an expired or refused read.
        // Require the terminal receipt's own observation before using it.
        if self.greatest_receiving_read != Some(closing) {
            return None;
        }
        let opening: Instant = first.received_at().checked_add(first.age_at_join()?)?;
        if !super::receiving::joined_reads_ordered(terminal.committed_at(), opening, closing) {
            return None;
        }
        let first_age: Duration = closing.checked_duration_since(first.received_at())?;
        Some((closing, [first_age, terminal_age]))
    }

    /// Calculate nominal arithmetic for the original first receipt, if present.
    /// Uses the retained declaration and preserves that exchange's original age.
    /// A present receipt with no declaration returns `Some(Err(Unavailable))`.
    /// The calculation supplies no calibrated mapping, freshness or eligibility.
    #[must_use]
    pub fn first_measurement(&self) -> Option<Result<ExperimentalMeasurement, MeasurementRefusal>> {
        self.first_measured_receipt()
            .map(MeasuredReceipt::into_measurement)
    }

    /// Measure the first original once, keeping any refusal attached to it.
    /// Absence of the first receipt is the only absent calculation.
    pub(crate) fn first_measured_receipt(&self) -> Option<MeasuredReceipt<'_>> {
        self.first()
            .map(|receipt: &ManagedProtectedReceipt| receipt.conditional_measurement(self.profile))
    }

    /// Calculate nominal arithmetic for an ordinary terminal receipt.
    /// Uses the retained declaration and preserves that exchange's original age.
    /// A restriction or operation refusal returns no terminal measurement.
    /// The calculation supplies no calibrated mapping, freshness or eligibility.
    #[must_use]
    pub fn terminal_measurement(
        &self,
    ) -> Option<Result<ExperimentalMeasurement, MeasurementRefusal>> {
        self.terminal_measured_receipt()
            .map(MeasuredReceipt::into_measurement)
    }

    /// Keep the ordinary terminal calculation attached to its original.
    /// Restrictions and operational failures have no measurement to project.
    pub(crate) fn terminal_measured_receipt(&self) -> Option<MeasuredReceipt<'_>> {
        match self.terminal() {
            ManagedProtectedTerminal::Ordinary(receipt) => {
                Some(receipt.conditional_measurement(self.profile))
            }
            ManagedProtectedTerminal::Restriction(_) | ManagedProtectedTerminal::Refused(_) => None,
        }
    }

    /// Return the first admitted NTS NAK's original monotonic arrival.
    ///
    /// If the terminal operation refused, recovery following this observation is
    /// unavailable within the invocation's single-KE allowance.
    #[must_use]
    pub const fn first_nak_at(&self) -> Option<Instant> {
        self.first_nak_at
    }

    /// The original NAK remained unresolved when the bounded operation refused.
    /// The single-KE plan cannot perform the required recovery or start a retry.
    #[must_use]
    pub const fn recovery_unavailable(&self) -> bool {
        self.first_nak_at.is_some() && matches!(self.terminal, ManagedProtectedTerminal::Refused(_))
    }

    /// Return the exact nonzero power observer unregistration status on failure.
    #[must_use]
    pub const fn power_unregistration_error(&self) -> Option<NonZeroU32> {
        self.power_unregistration_error
    }

    /// Return historical delivery through retirement of this invocation's binding.
    ///
    /// Absence means this acquisition path supplied no binding observation.
    /// Even an event-free observation supplies no physical continuity or mapping.
    #[must_use]
    pub const fn power_observation(&self) -> Option<ManagedPowerObservation> {
        self.power_observation
    }

    /// Check the original power, settings and job clock reads for timing export.
    ///
    /// Success confirms no delivery to the available original binding before
    /// retirement, successful Compatibility readings, equal adjustment values
    /// and both original job-facing brackets. The joined packet-span checks
    /// separately check frequency, QPC containment and raw FILETIME order.
    /// It grants no clock continuity, calibrated mapping or sample authority.
    /// This check reads only this report and preserves all historical outcomes.
    ///
    /// # Errors
    /// Refuse a missing or invalidated power observation before checking the original
    /// presentation reads. Absent, failed and unsupported presentations stay distinct.
    /// After valid presentation, refuse failed or changed adjustment reads and either failed
    /// job clock bracket in original order.
    #[cfg(windows)]
    pub fn check_timing_observations(&self) -> Result<(), ProtectedTimingObservationRefusal> {
        match self.power_observation() {
            Some(ManagedPowerObservation::NoEventObserved) => (),
            Some(ManagedPowerObservation::Invalidated) => {
                return Err(ProtectedTimingObservationRefusal::PowerInvalidated);
            }
            Some(ManagedPowerObservation::Unavailable) | None => {
                return Err(ProtectedTimingObservationRefusal::PowerUnavailable);
            }
        }

        super::check_managed_job_clock_reads(self.clock_reads).map(|_| ())
    }

    /// Return the total number of actual local send calls for this job.
    #[must_use]
    pub const fn attempted_sends(&self) -> usize {
        self.attempted_sends
    }

    /// Return the number of complete local submissions across the original job.
    #[must_use]
    pub const fn fully_submitted_sends(&self) -> usize {
        self.fully_submitted_sends
    }

    /// Return the unspent part of the original invocation's driver allowance.
    #[must_use]
    pub const fn remaining_driver_work(&self) -> usize {
        self.remaining_driver_work
    }

    /// Unspent checkout, datagram and byte allowances, in that order.
    /// An invocation that established no association supplies no observation.
    #[must_use]
    pub const fn remaining_association_work(&self) -> Option<(usize, usize, usize)> {
        self.remaining_association_work
    }
}

impl fmt::Debug for ManagedProtectedReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ManagedProtectedReport")
            .field("first", &self.first)
            .field("terminal", &self.terminal)
            .field("attempted_sends", &self.attempted_sends)
            .field("fully_submitted_sends", &self.fully_submitted_sends)
            .field("remaining_driver_work", &self.remaining_driver_work)
            .finish_non_exhaustive()
    }
}

/// One retired loopback job with up to three serial authenticated replies.
///
/// Only the final ordinary reply can complete the series. A packet refusal
/// or restriction preserves the actual prefix. No pair timing, quorum or
/// clock authority follows from any of these historical observations.
#[must_use = "inspect the original series admissions, terminal outcome and observer close"]
pub struct ManagedProtectedSeriesReport {
    /// Submitted definition, available even when establishment failed.
    configuration: SourceConfigurationSnapshot,
    /// Each original nonterminal commit in request order.
    earlier: [Option<ManagedProtectedReceipt>; 2],
    /// The checked capture extent or inherited refusal for this chart only.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    catalogue_capture: Result<AcquisitionBoundary, ProtectedReceiptAdmission>,
    /// Preserve the greatest actual guarded observation across worker retirement.
    greatest_receiving_read: Option<Instant>,
    /// The final ordinary reply, applied restriction or packet refusal.
    terminal: ManagedProtectedTerminal,
    /// What this exact job committed to the source, independent of pass closure.
    evidence: Option<ProtectedSeriesEvidence>,
    /// Original attempt without a supplied lease. Never a working vote or a gap.
    unmapped: Option<NonZeroU64>,
    /// The original local gap check carries no mapping or vote.
    unmeasured: Option<Result<(), ProtectedReceiptAdmission>>,
    /// First admitted NAK, including when its own request later succeeded.
    first_nak_at: Option<Instant>,
    /// Local attempts, complete submissions and remaining driver allowance.
    work: (usize, usize, usize),
    /// Remaining checkout, datagram and byte allowances if observed.
    remaining_association_work: Option<(usize, usize, usize)>,
    /// Independent power observation and callback retirement.
    cleanup: PowerObserverCleanup,
}

impl ManagedProtectedSeriesReport {
    /// Exercise the same projection after a controlled join.
    /// # Errors
    /// Preserve all selection and collection failures.
    #[cfg(test)]
    pub(super) fn from_joined_for_test(
        observed: ObservedInvocation,
        attempt: &SourceAttempt<'_>,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        Self::from_observed(Ok(observed), attempt)
    }

    /// Consume all earlier receipts and the terminal result together once.
    /// # Errors
    /// Preserve the original failure, including abnormal joins. Refuse a pair.
    fn from_observed(
        observed: Result<ObservedInvocation, ObserverStartError>,
        attempt: &SourceAttempt<'_>,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        let (received, cleanup): (Box<ReceivedManagedSuccessor>, PowerObserverCleanup) =
            joined_selection(observed, job::ProtectedRequests::History)?;
        let greatest_receiving_read: Option<Instant> = received.greatest_receiving_read();
        #[cfg(any(windows, all(test, target_os = "linux")))]
        let catalogue_capture: Result<AcquisitionBoundary, ProtectedReceiptAdmission> =
            received.catalogue_capture();
        let (earlier, terminal, work): (
            [Option<ReceivedOrdinaryReceipt>; 2],
            super::ManagedSuccessorTerminal<ReceivedOrdinaryReceipt>,
            super::datagram::JoinedDatagramWork,
        ) = received.into_parts();
        let (configuration, work): (SourceConfigurationSnapshot, (usize, usize, usize)) =
            work.into_parts();
        let unmapped: Option<NonZeroU64> = match (&earlier, &terminal.result) {
            ([Some(first), Some(middle)], Ok(super::ManagedSuccessorEffect::Ordinary(last))) => {
                attempt.unmapped_invocation([first, middle, last])
            }
            _ => None,
        };
        let outcome: ManagedProtectedTerminal =
            ManagedProtectedTerminal::from_joined(terminal.result, cleanup);
        let evidence: Option<ProtectedSeriesEvidence> = outcome.publication(attempt);
        Ok(Self {
            configuration,
            greatest_receiving_read,
            #[cfg(any(windows, all(test, target_os = "linux")))]
            catalogue_capture,
            earlier: earlier.map(|receipt: Option<ReceivedOrdinaryReceipt>| {
                receipt.map(ManagedProtectedReceipt::from_joined)
            }),
            terminal: outcome,
            evidence,
            unmapped,
            unmeasured: attempt.unmeasured_admission(),
            first_nak_at: terminal.first_nak_at,
            work,
            remaining_association_work: terminal.remaining_association_work,
            cleanup,
        })
    }

    /// Historical local check of an authenticated triplet with a missing
    /// timestamp or a definite leap contradiction. A mixture refuses.
    /// `None` means no gap check was attempted, including
    /// collection only, a required measurement or an earlier receipt failure.
    /// Success sealed a nonvoting position. The catalogue can still refuse
    /// it at projection or closing. No current authority follows.
    ///
    /// # Errors
    /// A refused check keeps its first cause alongside the original receipt
    /// admissions. A missing lease cannot reveal why its supplier withheld it.
    #[must_use]
    pub const fn unmeasured_admission(&self) -> Option<Result<(), ProtectedReceiptAdmission>> {
        self.unmeasured
    }

    /// Require all three ordinary commits from this job and its original power epoch.
    /// A normally joined packet refusal is still retained in the report.
    fn completed_series(&self) -> Option<[&ManagedProtectedReceipt; 3]> {
        let ManagedProtectedTerminal::Ordinary(terminal) = &self.terminal else {
            return None;
        };
        let originals: [&ManagedProtectedReceipt; 3] = [self.first()?, self.middle()?, terminal];
        (self.power_observation() == Some(ManagedPowerObservation::NoEventObserved)
            && originals.iter().all(|receipt: &&ManagedProtectedReceipt| {
                receipt
                    .configuration()
                    .same_configuration(&self.configuration)
                    && receipt.same_invocation(terminal)
                    && receipt.same_ke_association(terminal)
            }))
        .then_some(originals)
    }

    /// Reconcile a pass-local absence with all three actual joined allocations.
    /// A report from a different invocation or a committed series cannot match.
    pub(super) fn matches_unmeasured(&self, expected: &[Arc<ManagedProtectedHistory>; 3]) -> bool {
        self.unmeasured == Some(Ok(()))
            && self.evidence.is_none()
            && self
                .completed_series()
                .is_some_and(|originals: [&ManagedProtectedReceipt; 3]| {
                    originals.into_iter().zip(expected).all(
                        |(receipt, original): (
                            &ManagedProtectedReceipt,
                            &Arc<ManagedProtectedHistory>,
                        )| Arc::ptr_eq(&receipt.history, original),
                    )
                })
    }

    /// Require the retained evidence and every original admission together.
    pub(super) fn committed_terminal(
        &self,
    ) -> Option<(&ManagedProtectedReceipt, &ProtectedSeriesEvidence)> {
        let receipts: [&ManagedProtectedReceipt; 3] = self.completed_series()?;
        let evidence: &ProtectedSeriesEvidence = self.evidence()?;
        receipts
            .into_iter()
            .all(|receipt: &ManagedProtectedReceipt| -> bool {
                receipt.admission() == ProtectedReceiptAdmission::HistoryCommitted
            })
            .then_some((receipts[2], evidence))
    }

    /// Recognize only this joined, powered triplet for the laboratory diagnostic.
    /// Three individual mapping refusals alone do not establish exchange order.
    /// Observer close and delivery of the record are separate exit conditions.
    #[cfg(any(windows, test))]
    pub(crate) fn probe_complete(&self) -> bool {
        self.unmeasured.is_none()
            && if self.unmapped.is_some() {
                self.evidence.is_none() && self.completed_series().is_some()
            } else {
                self.committed_terminal().is_some()
            }
    }

    /// Preserve observer retirement on both the outer job and any packet refusal.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    pub(crate) fn record_close(&mut self, error: NonZeroU32) {
        self.cleanup.unregistration_error = Some(error);
        if let ManagedProtectedTerminal::Refused(failure) = &mut self.terminal {
            failure.record_close(error);
        }
    }

    /// Bind a successful whole-series admission to the exact slot guarded by
    /// the comparison. An older fit cannot stand in for a refused publication.
    pub(crate) fn supplied_history(&self, slot: &SourceHistory) -> bool {
        let Some((last, evidence)) = self.committed_terminal() else {
            return false;
        };
        slot.series_for(&last.history).as_ref() == Some(evidence)
    }

    /// Identify one completed delay refusal on this position. The receiver
    /// records the same decision on all three originals. Neither a mixed
    /// disposition nor a checked absence describes a failed delay proposal.
    pub(crate) fn refused_path_delay(&self, slot: &SourceHistory) -> bool {
        let Some(receipts): Option<[&ManagedProtectedReceipt; 3]> = self.completed_series() else {
            return false;
        };
        let peer: SocketAddr = receipts[2].peer_endpoint();
        self.evidence.is_none()
            && self.unmeasured.is_none()
            && receipts
                .into_iter()
                .all(|receipt: &ManagedProtectedReceipt| -> bool {
                    receipt.admission() == ProtectedReceiptAdmission::ExcessPeerDelay
                        && receipt.peer_endpoint() == peer
                })
            && slot.retains_path(&self.configuration, peer)
    }

    /// Borrow this series' original Core inputs and admission, if committed.
    /// No later slot replacement can alter them. This gives no current authority
    /// or assurance that a subsequent comparison or observer close succeeded.
    #[must_use]
    pub const fn evidence(&self) -> Option<&ProtectedSeriesEvidence> {
        self.evidence.as_ref()
    }

    /// Borrow the original submitted configuration without reauthorizing it.
    #[must_use]
    pub const fn configuration(&self) -> &SourceConfigurationSnapshot {
        &self.configuration
    }

    /// Borrow the original first commit, if the initial operation achieved one.
    #[must_use]
    pub const fn first(&self) -> Option<&ManagedProtectedReceipt> {
        self.earlier[0].as_ref()
    }

    /// Borrow the second commit, including after a failed third operation.
    #[must_use]
    pub const fn middle(&self) -> Option<&ManagedProtectedReceipt> {
        self.earlier[1].as_ref()
    }

    /// Borrow the actual terminal result. Inspect each receipt's admission
    /// separately from successful authentication or a completed send.
    #[must_use]
    pub const fn terminal(&self) -> &ManagedProtectedTerminal {
        &self.terminal
    }

    /// First correlated NTS NAK across both continuations. A later refusal
    /// may concern a different request and says nothing about its resolution.
    #[must_use]
    pub const fn first_nak_at(&self) -> Option<Instant> {
        self.first_nak_at
    }

    /// Local send calls, full submissions and unspent driver credits, in order.
    #[must_use]
    pub const fn driver_work(&self) -> (usize, usize, usize) {
        self.work
    }

    /// Remaining checkout, datagram and byte allowances at association retirement.
    #[must_use]
    pub const fn remaining_association_work(&self) -> Option<(usize, usize, usize)> {
        self.remaining_association_work
    }

    /// Original observation through power-binding retirement, if available.
    #[must_use]
    pub const fn power_observation(&self) -> Option<ManagedPowerObservation> {
        self.cleanup.managed_observation
    }

    /// Preserve callback close failure independently of the packet outcome.
    #[must_use]
    pub const fn power_unregistration_error(&self) -> Option<NonZeroU32> {
        self.cleanup.unregistration_error
    }
}

impl fmt::Debug for ManagedProtectedSeriesReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ManagedProtectedSeriesReport")
            .field("driver_work", &self.work)
            .finish_non_exhaustive()
    }
}

/// Joined history for an explicit two-job protected acquisition.
#[must_use = "inspect both original jobs and the owning observer close"]
pub struct ManagedProtectedPairReport {
    /// First actual normally joined invocation.
    first: ManagedProtectedReport,
    /// Independent second outcome if the first job earned the second attempt.
    second: Option<Result<ManagedProtectedReport, SourceProtectedProbeFailure>>,
    /// Sealed by the second activation under the same subscription, retained on join.
    between_power: Option<ManagedPowerObservation>,
    /// Historical chart originally sent through both independently prepared jobs.
    chart: Arc<ProtectedPairChart>,
    /// Status of the owning observer's single close attempt.
    power_unregistration_error: Option<NonZeroU32>,
}

impl ManagedProtectedPairReport {
    /// Assemble two actually joined jobs for the controlled native-order oracle.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) const fn from_fixture_jobs(
        first: ManagedProtectedReport,
        second: ManagedProtectedReport,
        chart: Arc<ProtectedPairChart>,
    ) -> Self {
        Self {
            first,
            second: Some(Ok(second)),
            between_power: None,
            chart,
            power_unregistration_error: None,
        }
    }

    /// Borrow the first normally joined result, including any terminal refusal.
    #[must_use]
    pub const fn first(&self) -> &ManagedProtectedReport {
        &self.first
    }

    /// Borrow the independent outcome of the second attempt, when earned.
    /// A restriction or terminal refusal in the first job leaves this absent.
    #[must_use]
    pub fn second(&self) -> Option<Result<&ManagedProtectedReport, &SourceProtectedProbeFailure>> {
        self.second.as_ref().map(Result::as_ref)
    }

    /// Read delivery after the first binding retired and before the second activated.
    ///
    /// Without two joined jobs under the original subscription, returns `None`.
    /// An idle event invalidates a combined timing observation even when the
    /// resumed target legitimately issued a fresh job. Neither job inherits it.
    /// Absence of observed delivery cannot establish physical clock continuity.
    #[must_use]
    pub const fn power_observation_between_jobs(&self) -> Option<ManagedPowerObservation> {
        self.between_power
    }

    /// Measure all four original receive ages at the second job's terminal read.
    ///
    /// Rows follow job order. Each row holds the initial and successor ages
    /// from their trailing receive captures. Require both ordered job observations
    /// on the original pair chart and explicit absence of observed power events
    /// through both retirements and the gap. Otherwise, or on overflow, return
    /// `None` without altering either history.
    ///
    /// This samples no clock. Observer close, native timing, physical continuity,
    /// mapping, current freshness and sample admission remain separate checks.
    #[must_use]
    pub fn receive_ages_at_pair_join(&self) -> Option<[[Duration; 2]; 2]> {
        let second: &ManagedProtectedReport = self.second()?.ok()?;
        let clear: Option<ManagedPowerObservation> = Some(ManagedPowerObservation::NoEventObserved);
        if self.first.power_observation() != clear
            || self.between_power != clear
            || second.power_observation() != clear
        {
            return None;
        }

        let first_receipts: [&ManagedProtectedReceipt; 2] = self.first.ordinary_receipts()?;
        let second_receipts: [&ManagedProtectedReceipt; 2] = second.ordinary_receipts()?;
        if !first_receipts
            .into_iter()
            .chain(second_receipts)
            .all(|receipt: &ManagedProtectedReceipt| receipt.belongs_to_pair(&self.chart))
        {
            return None;
        }

        let (first_end, [initial, successor]): (Instant, [Duration; 2]) =
            self.first.terminal_join_observation()?;
        if first_end > second_receipts[0].run_context.origin {
            return None;
        }
        let (second_end, second_ages): (Instant, [Duration; 2]) =
            second.terminal_join_observation()?;
        let elapsed: Duration = second_end.checked_duration_since(first_end)?;
        Some([
            [
                initial.checked_add(elapsed)?,
                successor.checked_add(elapsed)?,
            ],
            second_ages,
        ])
    }

    /// Compare the original guarded native captures across the job boundary.
    ///
    /// The comparison uses the first job's final original receive and the
    /// second job's first original send. An unavailable job or capture span
    /// yields `None`. Earlier within-job refusals take precedence. Success
    /// describes capture order. The original power, presentation, adjustment
    /// and mapping checks have their own outcomes.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    #[must_use]
    pub fn native_capture_order(&self) -> Option<Result<(), ProtectedNativePairRefusal>> {
        let first: NativeCaptureExtent = match self.first.native_capture_span? {
            Ok(span) => span,
            Err(refusal) => return Some(Err(refusal)),
        };
        let second: Result<NativeCaptureExtent, ProtectedNativePairRefusal> =
            self.second.as_ref()?.as_ref().ok()?.native_capture_span?;
        Some(second.and_then(|span: NativeCaptureExtent| first.check_successor(span)))
    }

    /// Compare the original first closing and second opening clock observations.
    ///
    /// Success describes compatible settings, ordered QPC brackets with the
    /// same frequency, and nondecreasing raw `FILETIME`. This historical
    /// diagnostic is separate from each job's checks, idle power delivery, packet capture order,
    /// physical clock continuity, calibrated mapping and sample admission.
    /// Without a normally joined second job, returns `None`.
    ///
    /// # Errors
    /// Preserve absent, failed or unsupported presentation before failed or
    /// changed adjustment settings. Then preserve the first closing or second
    /// opening bracket's original read failure before comparing the two brackets.
    #[cfg(windows)]
    #[must_use]
    pub fn clock_observations_between_jobs(
        &self,
    ) -> Option<Result<(), ProtectedTimingObservationRefusal>> {
        use crate::clock_capture::JobClockBracket;
        use ProtectedTimingObservationRefusal::{
            BetweenJobsClockOrder, ClosingClockRead, OpeningClockRead, PresentationUnavailable,
        };

        let second: &ManagedProtectedReport = self.second.as_ref()?.as_ref().ok()?;
        let [Some([_, first_close]), Some([second_open, _])]: [Option<[super::ManagedClockRead; 2]>;
            2] = [self.first.clock_reads, second.clock_reads]
        else {
            return Some(Err(PresentationUnavailable));
        };
        Some(
            super::check_managed_clock_settings([first_close, second_open]).and_then(|_| {
                let closing: JobClockBracket = first_close.job_clock.map_err(ClosingClockRead)?;
                let opening: JobClockBracket = second_open.job_clock.map_err(OpeningClockRead)?;
                closing
                    .check_successor(opening)
                    .map_err(BetweenJobsClockOrder)
            }),
        )
    }

    /// Read exact nominal midpoints from the shared pre-acquisition chart.
    ///
    /// The outer array follows the original job order. Each inner array contains
    /// that job's first and successor receipt. An incomplete pair returns `Ok(None)`.
    /// These are historical process-local coordinates. Clock continuity, mapping,
    /// current source authority and observation eligibility require independent evidence.
    ///
    /// # Errors
    /// Refuse any foreign chart or unusable original capture interval.
    pub fn nominal_references(
        &self,
    ) -> Result<Option<[[ExperimentalReferenceNs; 2]; 2]>, RelativeMeasurementRefusal> {
        let Some(Ok(second)): &Option<Result<ManagedProtectedReport, SourceProtectedProbeFailure>> =
            &self.second
        else {
            return Ok(None);
        };
        let [
            Some([first, first_successor]),
            Some([second, second_successor]),
        ]: [Option<[&ManagedProtectedReceipt; 2]>; 2] =
            [self.first.ordinary_receipts(), second.ordinary_receipts()]
        else {
            return Ok(None);
        };
        let [first, first_successor, second, second_successor]: [Result<
            ExperimentalReferenceNs,
            RelativeMeasurementRefusal,
        >; 4] = [first, first_successor, second, second_successor].map(
            |receipt: &ManagedProtectedReceipt| receipt.nominal_reference_on_pair(&self.chart),
        );
        Ok(Some([
            [first?, first_successor?],
            [second?, second_successor?],
        ]))
    }

    /// Observe the original chart for the independent loopback midpoint oracle.
    #[cfg(test)]
    pub(super) const fn original_pair_chart(&self) -> &Arc<ProtectedPairChart> {
        &self.chart
    }

    /// Return the exact nonzero status of the pair's single observer close on failure.
    #[must_use]
    pub const fn power_unregistration_error(&self) -> Option<NonZeroU32> {
        self.power_unregistration_error
    }
}

impl fmt::Debug for ManagedProtectedPairReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ManagedProtectedPairReport")
            .field("first", &self.first)
            .field("second", &self.second)
            .field(
                "power_unregistration_error",
                &self.power_unregistration_error,
            )
            .finish_non_exhaustive()
    }
}

/// Receive one submitted job and detach its power lease while the caller
/// retains the shared observer. Core admission and report projection each
/// require the original request selection.
/// Retain the actual submission, collection or receiving refusal and Stop status
/// in the observed job.
fn run_member(
    job: super::ManagedObservedJob<'_>,
    submit: impl FnOnce(job::SubmissionReservation) -> Result<job::SubmittedJob, job::SubmitError>,
    history: Option<(&mut SourceAttempt<'_>, job::ProtectedRequests)>,
    #[cfg(windows)] read_clock: &mut Option<&mut super::ManagedClockReader<'_>>,
    #[cfg(test)] capture: impl FnOnce(
        super::receiving::ManagedReceivingContext,
        &job::ReceivingOutcome,
    ) -> super::receiving::ManagedReceivingContext,
) -> ObservedInvocation {
    let super::ManagedObservedJob {
        reservation,
        active,
        stop,
        receiving,
    } = job;
    let result: Result<ReceivedInvocation, RunFailed> = super::receive_managed_submission(
        reservation,
        submit,
        #[cfg(not(test))]
        &receiving,
        #[cfg(test)]
        receiving,
        &active,
        history,
        #[cfg(windows)]
        read_clock,
        #[cfg(test)]
        capture,
    );
    super::finish_observing(result, &stop, Some(active), || Ok(()))
}

/// Keep the existing two-receipt job selection and its own projection.
/// # Errors
/// Preserve acquisition and selection failures without attempting another job.
fn run_pair_member(
    job: super::ManagedObservedJob<'_>,
    submit: &mut impl FnMut(job::SubmissionReservation) -> Result<job::SubmittedJob, job::SubmitError>,
    mut history: Option<&mut SourceAttempt<'_>>,
    #[cfg(test)] capture: PairCapture,
    #[cfg(windows)] read_clock: &mut Option<&mut super::ManagedClockReader<'_>>,
) -> Result<ManagedProtectedReport, SourceProtectedProbeFailure> {
    let plan: ManagedProtectedPlan = ManagedProtectedPlan::OneAuthenticatedSuccessor;
    let observed: ObservedInvocation = run_member(
        job,
        submit,
        history
            .as_deref_mut()
            .map(|attempt: &mut SourceAttempt<'_>| (attempt, plan.requests())),
        #[cfg(windows)]
        read_clock,
        #[cfg(test)]
        capture,
    );
    ManagedProtectedReport::from_plan(Ok(observed), plan, history.as_deref())
}

/// Borrow only a genuine preceding result for the following job.
enum Preceding<'a> {
    /// Original paired acquisition, with two ordinary receipts.
    Pair(&'a ManagedProtectedReport),
    /// Original catalogue member, with three ordinary receipts.
    Series(&'a ManagedProtectedSeriesReport),
}

impl ProtectedPairChart {
    /// Sample once before the first preparation. Each invocation owns a
    /// distinct chart, even when two readings of the monotonic clock agree.
    fn start() -> Arc<Self> {
        Arc::new(Self {
            origin: Instant::now(),
        })
    }
}

/// Borrow the original chart and, after the first job, the preceding joined report.
/// Only the dormant preparation consumes these bounds. No report enters the worker.
pub(super) struct PairPreparation<'a> {
    /// The chart observed before the first preparation.
    chart: &'a Arc<ProtectedPairChart>,
    /// Keep the terminal commit and guarded observations tied to the same joined job.
    preceding: Option<Preceding<'a>>,
    /// Greatest source-history observation retained after the first member's guard.
    history_floor: Option<Instant>,
}

impl<'a> PairPreparation<'a> {
    /// Start a pair with only the original chart bound.
    pub(super) const fn first(chart: &'a Arc<ProtectedPairChart>) -> Self {
        Self {
            chart,
            preceding: None,
            history_floor: None,
        }
    }

    /// Bind the next job to the preceding joined report and its source floor.
    pub(super) const fn following(
        chart: &'a Arc<ProtectedPairChart>,
        preceding: &'a ManagedProtectedReport,
        history_floor: Option<Instant>,
    ) -> Self {
        Self {
            chart,
            preceding: Some(Preceding::Pair(preceding)),
            history_floor,
        }
    }

    /// Carry the original pair or catalogue boundary to the next member.
    /// Only the first job on a chart has no predecessor. Missing observations
    /// and earlier contradictions remain refusals across a pass handoff.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    pub(super) fn preceding_capture(
        &self,
    ) -> Option<Result<AcquisitionBoundary, ProtectedReceiptAdmission>> {
        Some(match self.preceding.as_ref()? {
            Preceding::Pair(report) => report
                .native_capture_span
                .ok_or(ProtectedReceiptAdmission::ForeignReceipt)
                .and_then(|span| span.map_err(super::receiving::capture_refusal))
                .map(|extent: NativeCaptureExtent| AcquisitionBoundary {
                    extent,
                    joined: report
                        .terminal_join_observation()
                        .map(|_| ())
                        .ok_or(ProtectedReceiptAdmission::Deadline),
                }),
            Preceding::Series(report) => report.catalogue_capture,
        })
    }

    /// Release the original chart for binding before reservation or activation.
    /// # Errors
    /// Refuse a foreign or incomplete prior job and any preparation preceding
    /// the chart, terminal commit or greatest guarded receiving observation.
    pub(super) fn chart_at(self, origin: Instant) -> Result<&'a Arc<ProtectedPairChart>, Failure> {
        if origin < self.chart.origin
            || self
                .history_floor
                .is_some_and(|read: Instant| origin < read)
        {
            return Err(Failure::Control);
        }
        if let Some(prior) = self.preceding {
            let (terminal, greatest): (&ManagedProtectedReceipt, Option<Instant>) = match prior {
                Preceding::Pair(report) => (
                    report.ordinary_receipts().ok_or(Failure::Control)?[1],
                    report.greatest_receiving_read,
                ),
                Preceding::Series(report) => (
                    report.completed_series().ok_or(Failure::Control)?[2],
                    report.greatest_receiving_read,
                ),
            };
            if !terminal.belongs_to_pair(self.chart)
                || origin < terminal.committed_at()
                || greatest.is_some_and(|read: Instant| origin < read)
            {
                return Err(Failure::Control);
            }
        }
        Ok(self.chart)
    }
}

/// Only a controlled joined receiver may supply modeled native capture observations.
#[cfg(test)]
type PairCapture = fn(
    super::receiving::ManagedReceivingContext,
    &job::ReceivingOutcome,
) -> super::receiving::ManagedReceivingContext;

/// One authorized job and its own original receiving evidence. Move only
/// the transport configuration to the worker. Absence grants no Core input.
pub(super) struct PairMember {
    /// Configuration obtained from this member's particular authorization.
    pub(super) config: super::Config,
    /// Single-use receiving input for this original job alone.
    pub(super) mapping: Option<super::receiving::HistoryMappingLease>,
    /// Bind controlled captures to the actual joined allocations.
    #[cfg(test)]
    pub(super) capture: PairCapture,
}

impl PairMember {
    /// Prepare transport without numerical authority. Native issuance is held.
    pub(super) fn unmapped(config: super::Config) -> Self {
        Self {
            config,
            mapping: None,
            #[cfg(test)]
            capture: super::unmodified_receiving,
        }
    }
}

/// The actual catalogue history owner for both bounded pair members.
/// Transport-only controls can exercise the existing pair without history in tests.
#[derive(Clone, Copy)]
enum PairHistory<'owner> {
    /// The catalogue that owns each member's persistent source history.
    Source(&'owner SourcePolicyAuthority),
    #[cfg(test)]
    /// A controlled pair that exercises transport without numerical custody.
    TransportOnly,
}

impl PairHistory<'_> {
    /// Reserve an attempt for the original selected source before preparing its job.
    /// Retain its exclusive numerical custody through the member and return its
    /// original processing floor after releasing custody. The next member obtains
    /// its own source attempt, including when it selects the same source again.
    /// # Errors
    /// Refuse a foreign/unavailable catalogue, invalid mode or unavailable attempt.
    fn with_attempt<T>(
        self,
        config: super::Config,
        run: impl FnOnce(
            super::Config,
            Option<&mut SourceAttempt<'_>>,
        ) -> Result<T, SourceProtectedProbeFailure>,
    ) -> Result<(T, Option<Instant>), SourceProtectedProbeFailure> {
        match self {
            Self::Source(authority) => {
                let super::ExchangeMode::ManagedProtected(source) = &config.mode else {
                    return Err(SourceProtectedProbeFailure::from_run_failure(
                        RunFailed::Preparation(Failed::from(Failure::Control)),
                    ));
                };
                let expected: SourceConfigurationSnapshot = source.definition().snapshot().clone();
                let mut owner: MutexGuard<'_, SourceHistory> = authority
                    .history_slot(&expected)
                    .map_err(SourceProtectedProbeFailure::from_source_policy)?;
                let mut attempt: SourceAttempt<'_> = owner
                    .begin(&expected)
                    .map_err(SourceProtectedProbeFailure::from_source_policy)?;
                let result: T = run(config, Some(&mut attempt))?;
                Ok((result, attempt.floor()))
            }
            #[cfg(test)]
            Self::TransportOnly => run(config, None).map(|result: T| (result, None)),
        }
    }
}

/// Run two explicit checked jobs within the original cutoff and one owning scope.
///
/// Each job uses its own original reservation and Stop binding. Only two
/// genuine ordinary receipts from the first job admit the second authorization.
/// Any unconfirmed collection retains actual job and provider custody in the slot.
///
/// # Errors
/// Preserve first preparation, registration, submission and collection refusals.
/// Retain terminal operation history and independent observer close status.
fn run_managed_pair_with<Close: FnOnce() -> Result<(), NonZeroU32>>(
    first: PairMember,
    second: impl FnOnce(&ManagedProtectedReceipt) -> Result<PairMember, SourceProtectedProbeFailure>,
    cutoff: Instant,
    owners: (&'static job::WorkerSlot, PairHistory<'_>),
    subscribe: impl FnOnce(Arc<super::power_target::PowerTarget>) -> Result<Close, ()>,
    mut submit: impl FnMut(job::SubmissionReservation) -> Result<job::SubmittedJob, job::SubmitError>,
    #[cfg(windows)] mut read_clock: Option<&mut super::ManagedClockReader<'_>>,
) -> Result<ManagedProtectedPairReport, SourceProtectedProbeFailure> {
    let (slot, history): (&'static job::WorkerSlot, PairHistory<'_>) = owners;
    let chart: Arc<ProtectedPairChart> = ProtectedPairChart::start();
    let worker: job::ManagedWorker = job::ManagedWorker::new(slot);
    let target: Arc<super::power_target::PowerTarget> =
        Arc::new(super::power_target::PowerTarget::new());
    let ((close, first_result), history_floor): (
        (
            Close,
            Result<ManagedProtectedReport, SourceProtectedProbeFailure>,
        ),
        Option<Instant>,
    ) = history.with_attempt(
        first.config,
        |config: super::Config, mut attempt: Option<&mut SourceAttempt<'_>>| {
            let first_job: super::ManagedObservedJob<'_> = super::prepare_managed_observed(
                config,
                Some(cutoff),
                &worker,
                &target,
                Some(PairPreparation::first(&chart)),
                first.mapping,
                attempt.as_deref_mut(),
            )
            .map_err(SourceProtectedProbeFailure::from_observer_start)?;
            let close: Close = subscribe(Arc::clone(&target))
                .map_err(SourceProtectedProbeFailure::from_registration)?;
            let first_result: Result<ManagedProtectedReport, SourceProtectedProbeFailure> =
                run_pair_member(
                    first_job,
                    &mut submit,
                    attempt,
                    #[cfg(test)]
                    first.capture,
                    #[cfg(windows)]
                    &mut read_clock,
                );
            Ok((close, first_result))
        },
    )?;
    let mut result: Result<ManagedProtectedPairReport, SourceProtectedProbeFailure> = first_result
        .map(|first: ManagedProtectedReport| {
            let mut between_power: Option<ManagedPowerObservation> = None;
            let second: Option<Result<ManagedProtectedReport, SourceProtectedProbeFailure>> = first
                .ordinary_receipts()
                .map(|[_, terminal]: [&ManagedProtectedReceipt; 2]| {
                    let next: PairMember = second(terminal)?;
                    let (report, _): (ManagedProtectedReport, Option<Instant>) = history
                        .with_attempt(
                            next.config,
                            |config: super::Config, mut attempt: Option<&mut SourceAttempt<'_>>| {
                                let job: super::ManagedObservedJob<'_> =
                                    super::prepare_managed_observed(
                                        config,
                                        Some(cutoff),
                                        &worker,
                                        &target,
                                        Some(PairPreparation::following(
                                            &chart,
                                            &first,
                                            history_floor,
                                        )),
                                        next.mapping,
                                        attempt.as_deref_mut(),
                                    )
                                    .map_err(SourceProtectedProbeFailure::from_observer_start)?;
                                let idle: ManagedPowerObservation = job.active.preceding_idle();
                                let report: ManagedProtectedReport = run_pair_member(
                                    job,
                                    &mut submit,
                                    attempt,
                                    #[cfg(test)]
                                    next.capture,
                                    #[cfg(windows)]
                                    &mut read_clock,
                                )?;
                                between_power = Some(idle);
                                Ok(report)
                            },
                        )?;
                    Ok(report)
                });
            ManagedProtectedPairReport {
                first,
                second,
                between_power,
                chart,
                power_unregistration_error: None,
            }
        });
    drop(worker);
    let status: Option<NonZeroU32> = close().err();
    match &mut result {
        Ok(report) => report.power_unregistration_error = status,
        Err(failure) => failure.worker.cleanup.unregistration_error = status,
    }
    result
}

/// Supply controlled observers and submissions to the real pair owner in sibling tests.
/// # Errors
/// Preserve the original preparation, worker and observer outcomes.
#[cfg(test)]
pub(super) fn run_managed_pair_for_test<Close: FnOnce() -> Result<(), NonZeroU32>>(
    first: PairMember,
    second: impl FnOnce(&ManagedProtectedReceipt) -> Result<PairMember, SourceProtectedProbeFailure>,
    cutoff: Instant,
    owners: (&'static job::WorkerSlot, Option<&SourcePolicyAuthority>),
    subscribe: impl FnOnce(Arc<super::power_target::PowerTarget>) -> Result<Close, ()>,
    submit: impl FnMut(job::SubmissionReservation) -> Result<job::SubmittedJob, job::SubmitError>,
    #[cfg(windows)] read_clock: Option<&mut super::ManagedClockReader<'_>>,
) -> Result<ManagedProtectedPairReport, SourceProtectedProbeFailure> {
    let (slot, history): (&'static job::WorkerSlot, Option<&SourcePolicyAuthority>) = owners;
    run_managed_pair_with(
        first,
        second,
        cutoff,
        (
            slot,
            history.map_or(PairHistory::TransportOnly, PairHistory::Source),
        ),
        subscribe,
        submit,
        #[cfg(windows)]
        read_clock,
    )
}

/// Bounded source, worker or operation refusal from the explicit protected invocation.
#[must_use = "inspect the original Protected failure and independent cleanup observations"]
pub struct SourceProtectedProbeFailure {
    /// Shared typed worker and operation failure projection.
    worker: SourceKePreviewFailure,
    /// Independent interruption in the idle epoch before this acquisition.
    idle: Option<ManagedPowerObservation>,
}

impl SourceProtectedProbeFailure {
    /// Preserve the original idle refusal separately from any active delivery.
    fn from_idle(observation: ManagedPowerObservation) -> Self {
        let mut refusal: Self =
            Self::from_run_failure(RunFailed::Preparation(Failed::from(Failure::Control)));
        refusal.idle = Some(observation);
        refusal
    }

    /// Whether the shared power observer interrupted the gap before submission.
    #[must_use]
    pub const fn idle_interruption(&self) -> Option<ManagedPowerObservation> {
        self.idle
    }

    /// Preserve a shared observer failure alongside the original job refusal.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    pub(crate) fn record_close(&mut self, error: NonZeroU32) {
        self.worker.cleanup.unregistration_error = Some(error);
    }

    /// Only a pre-start refusal or a normally retired failure can release
    /// a shared cadence frame. Requesting Stop never proves collection.
    /// Registration failure includes a missing handle after native success,
    /// so the caller cannot establish that the subscription retired.
    pub(crate) const fn permits_cadence_release(&self) -> bool {
        if self.power_stop_failed() || self.power_unregistration_error().is_some() {
            return false;
        }
        match &self.worker.failure {
            RunFailed::PowerRegistration | RunFailed::Collection(_) | RunFailed::Abnormal(_) => {
                false
            }
            RunFailed::CallerContext
            | RunFailed::Preparation(_)
            | RunFailed::Submission(_)
            | RunFailed::Operation(_) => true,
        }
    }

    /// Borrow the original worker result for the existing bounded CLI writer.
    pub(super) const fn run_failure(&self) -> &RunFailed {
        &self.worker.failure
    }

    /// Preserve the actual worker or operation failure without projecting success.
    pub(super) fn from_run_failure(failure: RunFailed) -> Self {
        Self::with_cleanup(failure, PowerObserverCleanup::default())
    }

    /// Project the original refusal before acquiring a source-owned job.
    pub(crate) fn from_source_policy(error: SourcePolicyError) -> Self {
        Self::from_run_failure(RunFailed::Preparation(Failed::from(Failure::SourcePolicy(
            error,
        ))))
    }

    /// Map the subscription callback's refusal before any job is submitted.
    fn from_registration((): ()) -> Self {
        Self::from_observer_start(ObserverStartError::Registration)
    }

    /// Project failure before the observer could submit the worker.
    fn from_observer_start(error: ObserverStartError) -> Self {
        Self::from_run_failure(match error {
            ObserverStartError::Preparation(failure) => failure,
            ObserverStartError::Registration => RunFailed::PowerRegistration,
        })
    }

    /// Attach the observed secondary facts without changing the original failure.
    fn with_cleanup(failure: RunFailed, cleanup: PowerObserverCleanup) -> Self {
        Self {
            worker: SourceKePreviewFailure { failure, cleanup },
            idle: None,
        }
    }

    /// Whether requesting Stop after an unconfirmed collection failed.
    #[must_use]
    pub const fn power_stop_failed(&self) -> bool {
        self.worker.power_stop_failed()
    }

    /// Return the exact nonzero power observer unregistration status on failure.
    #[must_use]
    pub const fn power_unregistration_error(&self) -> Option<NonZeroU32> {
        self.worker.power_unregistration_error()
    }

    /// The closed labels for the original outer failure.
    #[must_use]
    pub fn labels(&self) -> (&'static str, &'static str) {
        self.worker.labels()
    }

    /// Compare the precise worker cause behind the bounded public labels.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn original_failure(&self) -> Option<&Failed> {
        self.worker.operation_failure()
    }

    /// The original operation failure even if worker retirement also fails.
    #[must_use]
    pub fn primary_labels(&self) -> Option<(&'static str, &'static str)> {
        self.worker.primary_labels()
    }

    /// Return the original handshake refusal as a bounded historical diagnostic.
    #[must_use]
    pub fn original_handshake_refusal(&self) -> Option<TlsCause> {
        self.worker.original_handshake_refusal()
    }

    /// The independent TLS cleanup refusal, when observed.
    #[must_use]
    pub fn cleanup_labels(&self) -> Option<(&'static str, &'static str)> {
        self.worker.cleanup_labels()
    }

    /// The independent operation-admission cleanup refusal, when observed.
    #[must_use]
    pub fn admission_cleanup_labels(&self) -> Option<(&'static str, &'static str)> {
        self.worker.admission_cleanup_labels()
    }

    /// The original typed source policy refusal when that owner denied the operation.
    #[must_use]
    pub fn source_policy_error(&self) -> Option<SourcePolicyError> {
        self.worker.source_policy_error()
    }

    /// Borrow the committed revision from a sealed managed result after abnormal join.
    /// This is historical data and grants no current authority or joined success.
    #[must_use]
    pub fn retained_configuration(&self) -> Option<&SourceConfigurationSnapshot> {
        let Some(InvocationCompletion::ManagedProtected(history)) =
            self.worker.retained_completion()
        else {
            return None;
        };
        Some(history.configuration())
    }

    /// Read the genuine first receipt retained after abnormal join.
    ///
    /// This is historical data. The failed worker has no normal retirement report.
    #[must_use]
    pub fn retained_first(&self) -> Option<ManagedProtectedReceipt> {
        let RunFailed::Abnormal(joined) = &self.worker.failure else {
            return None;
        };
        joined
            .first_receipt()
            .map(ManagedProtectedReceipt::from_history)
    }

    /// Read the original middle commit after an abnormal series join.
    /// This supplies no normal receiving or Core admission.
    #[must_use]
    pub fn retained_middle(&self) -> Option<ManagedProtectedReceipt> {
        let RunFailed::Abnormal(joined) = &self.worker.failure else {
            return None;
        };
        joined
            .middle_receipt()
            .map(ManagedProtectedReceipt::from_history)
    }

    /// Local send calls, full submissions and remaining driver credits when
    /// the abnormal join retained the original driver accounting.
    #[must_use]
    pub fn retained_driver_work(&self) -> Option<(usize, usize, usize)> {
        let RunFailed::Abnormal(joined) = &self.worker.failure else {
            return None;
        };
        joined.datagram_work_snapshot()
    }

    /// Read the genuine first NTS NAK mark retained after abnormal join.
    #[must_use]
    pub fn retained_first_nak_at(&self) -> Option<Instant> {
        match &self.worker.failure {
            RunFailed::Abnormal(joined) => joined.first_nak_at(),
            _ => None,
        }
    }
}

impl fmt::Debug for SourceProtectedProbeFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (stage, cause): (&'static str, &'static str) = self.labels();
        formatter
            .debug_struct("SourceProtectedProbeFailure")
            .field("stage", &stage)
            .field("cause", &cause)
            .finish_non_exhaustive()
    }
}

impl fmt::Display for SourceProtectedProbeFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (stage, cause): (&'static str, &'static str) = self.labels();
        write!(formatter, "source protected probe refused: {stage}/{cause}")
    }
}

impl Error for SourceProtectedProbeFailure {}

#[cfg(windows)]
impl SourcePolicyAuthority {
    /// Run one explicit protected loopback exchange at the authority's original revision.
    ///
    /// The installed definition supplies TLS and UDP inputs. Shares the original
    /// experimental worker slot and permits no retry, clock effect or plain fallback.
    /// A delivered suspend or automatic-resume event requests Stop on that invocation.
    ///
    /// # Errors
    /// Preserve source, caller, worker, observer registration and exchange refusals.
    pub fn probe_nts_protected(
        &self,
        expected: &SourceConfigurationSnapshot,
    ) -> Result<SourceProtectedProbeReport, SourceProtectedProbeFailure> {
        let config: super::Config = self.protected_config(AcquisitionTarget::Direct(expected))?;
        SourceProtectedProbeReport::from_observed(super::run_with_power_observer(config))
    }

    /// Run the explicitly selected protected loopback plan at the original revision.
    ///
    /// The plan uses one verified KE and the original finite worker allowance.
    /// Only a successor plan can continue after the first ordinary reply.
    /// A single exchange ends there. The joined report retains the original
    /// packet outcome and independent observer cleanup. The Windows laboratory
    /// supplies no qualified mapping and therefore cannot publish a row.
    ///
    /// # Errors
    /// Preserve source, caller, submission, observer and abnormal worker refusals.
    /// A normally joined packet refusal is retained in the report's terminal outcome.
    pub fn invoke_nts_protected(
        &self,
        expected: &SourceConfigurationSnapshot,
        plan: ManagedProtectedPlan,
    ) -> Result<ManagedProtectedReport, SourceProtectedProbeFailure> {
        self.invoke_nts_protected_with_cutoff(expected, plan, None)
    }

    /// Run the selected protected loopback plan before an owner's absolute cutoff.
    ///
    /// The original cutoff can only shorten the handshake and exchange windows.
    /// It also bounds the successor and the final receive and commit guards.
    /// Actual worker retirement and observer closure retain their original
    /// custody. An elapsed cutoff does not imply that synchronous collection
    /// has finished.
    ///
    /// # Errors
    /// Preserve the original failure stages of [`Self::invoke_nts_protected`].
    /// An already elapsed cutoff refuses preparation before observer registration.
    /// Expiry during registration or the opening read refuses submission.
    /// After submission the original joined outcome governs.
    pub fn invoke_nts_protected_before(
        &self,
        expected: &SourceConfigurationSnapshot,
        plan: ManagedProtectedPlan,
        cutoff: Instant,
    ) -> Result<ManagedProtectedReport, SourceProtectedProbeFailure> {
        self.invoke_nts_protected_with_cutoff(expected, plan, Some(cutoff))
    }

    /// Run one loopback KE and up to three serial protected requests.
    ///
    /// Each continuation requires the preceding ordinary commit. All three
    /// share the original job, deadline and remaining work. A refusal ends
    /// the invocation. Collection can outlast the cutoff. Only a complete
    /// series with an independently qualified original mapping can update
    /// the source history. The native laboratory supplies no such mapping.
    ///
    /// # Errors
    /// Preserve source, preparation, observer, submission and abnormal join
    /// failures. Expiry during registration or the opening read refuses submission.
    /// A normal join retains packet refusals and earlier receipts.
    pub fn invoke_nts_protected_series_before(
        &self,
        expected: &SourceConfigurationSnapshot,
        cutoff: Instant,
    ) -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure> {
        self.invoke_selected_series_before(AcquisitionTarget::Direct(expected), cutoff)
    }

    /// Keep the selected route policy on the original managed job.
    /// # Errors
    /// Preserve series admission, worker, collection and cleanup failures.
    pub(crate) fn invoke_selected_series_before(
        &self,
        expected: AcquisitionTarget<'_>,
        cutoff: Instant,
    ) -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure> {
        self.invoke_series_with(
            (expected, None, cutoff),
            &super::PROCESS_WORKER,
            super::subscribe_managed_power,
            job::SubmissionReservation::try_submit_managed,
            #[cfg(test)]
            super::unmodified_receiving,
            Some(&mut super::read_managed_clock),
        )
    }

    /// Run up to two explicitly selected protected jobs under one native observer.
    ///
    /// A first job with both ordinary authenticated receipts earns the second job.
    /// Recheck the second source revision at that boundary. Both jobs use the same
    /// cutoff for effects, one provider scope and distinct original Control owners.
    /// Synchronous collection can outlast the cutoff. A collection refusal requests
    /// Stop and retains unconfirmed worker custody. Joined receipts are historical
    /// and carry no clock or tracking authority.
    ///
    /// # Errors
    /// Preserve first source, preparation, registration or worker failure.
    /// The pair retains any second refusal and its independent observer close.
    pub fn invoke_nts_protected_pair_before(
        &self,
        first: &SourceConfigurationSnapshot,
        second: &SourceConfigurationSnapshot,
        cutoff: Instant,
    ) -> Result<ManagedProtectedPairReport, SourceProtectedProbeFailure> {
        run_managed_pair_with(
            PairMember::unmapped(self.protected_config(AcquisitionTarget::Direct(first))?),
            |_: &ManagedProtectedReceipt| {
                self.protected_config(AcquisitionTarget::Direct(second))
                    .map(PairMember::unmapped)
            },
            cutoff,
            (&super::PROCESS_WORKER, PairHistory::Source(self)),
            super::subscribe_managed_power,
            job::SubmissionReservation::try_submit_successor,
            Some(&mut super::read_managed_clock),
        )
    }

    /// Bind the exact installed definition before preparing either invocation window.
    /// # Errors
    /// Preserve source, preparation, observer and worker failures at their existing owners.
    fn invoke_nts_protected_with_cutoff(
        &self,
        expected: &SourceConfigurationSnapshot,
        plan: ManagedProtectedPlan,
        owner_cutoff: Option<Instant>,
    ) -> Result<ManagedProtectedReport, SourceProtectedProbeFailure> {
        self.invoke_plan_with(
            (expected, None, owner_cutoff, plan),
            job::ManagedWorker::new(&super::PROCESS_WORKER),
            super::subscribe_managed_power,
            job::SubmissionReservation::try_submit_managed,
            #[cfg(test)]
            super::unmodified_receiving,
            Some(&mut super::read_managed_clock),
        )
    }
}

impl SourcePolicyAuthority {
    /// Reserve one source and bind the request count before the original submission.
    /// A crossed submission must fail both at publication and at report projection.
    /// # Errors
    /// Preserve preparation, observer, worker and join refusals, including cleanup.
    pub(super) fn invoke_plan_with<Close: FnOnce() -> Result<(), NonZeroU32>>(
        &self,
        (expected, mapping, cutoff, plan): (
            &SourceConfigurationSnapshot,
            Option<super::receiving::HistoryMappingLease>,
            Option<Instant>,
            ManagedProtectedPlan,
        ),
        worker: impl std::borrow::Borrow<job::ManagedWorker>,
        subscribe: impl FnOnce(Arc<super::power_target::PowerTarget>) -> Result<Close, ()>,
        submit: impl FnOnce(
            job::SubmissionReservation,
            job::ProtectedRequests,
        ) -> Result<job::SubmittedJob, job::SubmitError>,
        #[cfg(test)] captures: impl FnOnce(
            super::receiving::ManagedReceivingContext,
            &job::ReceivingOutcome,
        ) -> super::receiving::ManagedReceivingContext,
        #[cfg(windows)] read_clock: Option<&mut super::ManagedClockReader<'_>>,
    ) -> Result<ManagedProtectedReport, SourceProtectedProbeFailure> {
        self.with_protected_attempt(
            AcquisitionTarget::Direct(expected),
            |config: super::Config, attempt: &mut SourceAttempt<'_>| {
                let requests: job::ProtectedRequests = plan.requests();
                let observed: Result<ObservedInvocation, ObserverStartError> =
                    super::run_managed_observed(
                        (config, mapping, cutoff),
                        (attempt, requests),
                        worker,
                        subscribe,
                        |reservation: job::SubmissionReservation| submit(reservation, requests),
                        #[cfg(test)]
                        captures,
                        #[cfg(windows)]
                        read_clock,
                    );
                ManagedProtectedReport::from_plan(observed, plan, Some(attempt))
            },
        )
    }

    /// Substitute the laboratory slot, registration and submitter in tests only.
    /// The controlled caller provides no Windows clock observations.
    /// # Errors
    /// Preserve all failures of the same bounded caller.
    #[cfg(test)]
    pub(super) fn invoke_series_for_test<Close: FnOnce() -> Result<(), NonZeroU32>>(
        &self,
        (expected, mapping): (
            AcquisitionTarget<'_>,
            Option<super::receiving::HistoryMappingLease>,
        ),
        cutoff: Instant,
        slot: &'static job::WorkerSlot,
        subscribe: impl FnOnce(Arc<super::power_target::PowerTarget>) -> Result<Close, ()>,
        submit: impl FnOnce(
            job::SubmissionReservation,
            job::ProtectedRequests,
        ) -> Result<job::SubmittedJob, job::SubmitError>,
        captures: impl FnOnce(
            super::receiving::ManagedReceivingContext,
            &job::ReceivingOutcome,
        ) -> super::receiving::ManagedReceivingContext,
    ) -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure> {
        self.invoke_series_with(
            (expected, mapping, cutoff),
            slot,
            subscribe,
            submit,
            captures,
            #[cfg(windows)]
            None,
        )
    }

    /// Choose history before submission. Only the native adapters vary in
    /// controlled tests. They cannot supply the definition or edit the cutoff.
    /// Carry the original optional mapping with the authorized series.
    /// Publication rechecks its issuer and revision. Native observation has
    /// no qualified supplier yet and preserves the authenticated originals.
    /// # Errors
    /// Preserve source and job refusals and reject any non-series report.
    fn invoke_series_with<Close: FnOnce() -> Result<(), NonZeroU32>>(
        &self,
        (expected, mapping, cutoff): (
            AcquisitionTarget<'_>,
            Option<super::receiving::HistoryMappingLease>,
            Instant,
        ),
        slot: &'static job::WorkerSlot,
        subscribe: impl FnOnce(Arc<super::power_target::PowerTarget>) -> Result<Close, ()>,
        submit: impl FnOnce(
            job::SubmissionReservation,
            job::ProtectedRequests,
        ) -> Result<job::SubmittedJob, job::SubmitError>,
        #[cfg(test)] captures: impl FnOnce(
            super::receiving::ManagedReceivingContext,
            &job::ReceivingOutcome,
        ) -> super::receiving::ManagedReceivingContext,
        #[cfg(windows)] read_clock: Option<&mut super::ManagedClockReader<'_>>,
    ) -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure> {
        self.with_protected_attempt(
            expected,
            |config: super::Config, attempt: &mut SourceAttempt<'_>| {
                let observed: Result<ObservedInvocation, ObserverStartError> =
                    super::run_managed_observed(
                        (config, mapping, Some(cutoff)),
                        (attempt, job::ProtectedRequests::History),
                        job::ManagedWorker::new(slot),
                        subscribe,
                        |reservation: job::SubmissionReservation| {
                            submit(reservation, job::ProtectedRequests::History)
                        },
                        #[cfg(test)]
                        captures,
                        #[cfg(windows)]
                        read_clock,
                    );
                ManagedProtectedSeriesReport::from_observed(observed, attempt)
            },
        )
    }

    /// Authorize one immutable definition and reserve its original history
    /// through the entire invocation. No worker or observer starts on refusal.
    /// # Errors
    /// Preserve authorization, contention, attempt and acquisition failures.
    fn with_protected_attempt<T>(
        &self,
        target: AcquisitionTarget<'_>,
        run: impl FnOnce(
            super::Config,
            &mut SourceAttempt<'_>,
        ) -> Result<T, SourceProtectedProbeFailure>,
    ) -> Result<T, SourceProtectedProbeFailure> {
        let config: super::Config = self.protected_config(target)?;
        let expected: &SourceConfigurationSnapshot = target.original();
        let mut history: MutexGuard<'_, SourceHistory> = self
            .history_slot(expected)
            .map_err(SourceProtectedProbeFailure::from_source_policy)?;
        let mut attempt: SourceAttempt<'_> = history
            .begin(expected)
            .map_err(SourceProtectedProbeFailure::from_source_policy)?;
        run(config, &mut attempt)
    }

    /// Authorize the installed configuration before preparing either protected mode.
    ///
    /// # Errors
    /// Preserve the original typed refusal from the source policy owner.
    fn protected_config(
        &self,
        target: AcquisitionTarget<'_>,
    ) -> Result<super::Config, SourceProtectedProbeFailure> {
        target
            .authorize(self)
            .map(super::Config::from_managed_protected)
            .map_err(SourceProtectedProbeFailure::from_source_policy)
    }
}

/// Check both literal loopback destinations and the name before process installation.
/// The CLI supplies no DNS alternatives, operator group, mapping or trust authority.
/// # Errors
/// Refuse missing, excessive, scoped or crossed input without touching a process root.
fn probe_inputs(
    mut arguments: impl Iterator<Item = OsString>,
) -> Result<(crate::KePreviewTarget, crate::SourceAddressSet), Failure> {
    let target: crate::KePreviewTarget = super::probe_target(
        arguments.next().ok_or(Failure::Arguments)?,
        arguments.next().ok_or(Failure::Arguments)?,
    )?;
    let udp: SocketAddr = super::probe_peer(arguments.next().ok_or(Failure::Arguments)?)?;
    if arguments.next().is_some() || udp.ip() != target.peer().ip() {
        return Err(Failure::Arguments);
    }
    let addresses: crate::SourceAddressSet =
        crate::SourceAddressSet::new(&[udp]).map_err(Failure::SourcePolicy)?;
    Ok((target, addresses))
}

/// Spend the process root only for a fully checked synchronous request.
/// The fixed loopback policy matches the single-job facade fixture. Installation
/// is permanent even if a later step fails. Only the UTC replacement can run.
/// # Errors
/// Preserve input, caller and policy failures. Never fall back to another mode.
fn probe_source(
    arguments: impl Iterator<Item = OsString>,
    install: impl FnOnce(crate::SourcePolicyLimits) -> Result<SourcePolicyAuthority, SourcePolicyError>,
) -> Result<(SourcePolicyAuthority, SourceConfigurationSnapshot), SourceProtectedProbeFailure> {
    let (target, addresses) = probe_inputs(arguments).map_err(|failure: Failure| {
        SourceProtectedProbeFailure::from_run_failure(RunFailed::Preparation(Failed::from(failure)))
    })?;
    super::check_synchronous_caller().map_err(SourceProtectedProbeFailure::from_run_failure)?;
    let limits: crate::SourcePolicyLimits =
        crate::SourcePolicyLimits::new(1, 1, Duration::from_millis(1), Duration::from_millis(4))
            .map_err(SourceProtectedProbeFailure::from_source_policy)?;
    let mut authority: SourcePolicyAuthority =
        install(limits).map_err(SourceProtectedProbeFailure::from_source_policy)?;
    let source: crate::SourceHandle = authority
        .source(0)
        .map_err(SourceProtectedProbeFailure::from_source_policy)?;
    let original: SourceConfigurationSnapshot = authority
        .install_ke_preview_configuration(&source, addresses, target)
        .map_err(SourceProtectedProbeFailure::from_source_policy)?;
    let expected: SourceConfigurationSnapshot = authority
        .replace_source_scale(&original, crate::SourceScale::UnsmearedUtc)
        .map_err(SourceProtectedProbeFailure::from_source_policy)?;
    Ok((authority, expected))
}

/// Select the explicit three-request probe without consuming other modes.
/// Start one exchange budget before installing policy. An unrepresentable
/// cutoff or any source refusal prevents submission and ends this selection.
pub(super) fn selected_series_probe(
    arguments: &mut std::iter::Peekable<impl Iterator<Item = OsString>>,
    install: impl FnOnce(crate::SourcePolicyLimits) -> Result<SourcePolicyAuthority, SourcePolicyError>,
    invoke: impl FnOnce(
        &SourcePolicyAuthority,
        &SourceConfigurationSnapshot,
        Instant,
    ) -> Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>,
) -> Option<Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>> {
    arguments.next_if(|flag: &OsString| flag == "--managed-protected-utc-series")?;
    let Some(cutoff): Option<Instant> = Instant::now().checked_add(super::EXCHANGE_TIME) else {
        return Some(Err(SourceProtectedProbeFailure::from_run_failure(
            RunFailed::Preparation(Failed::from(Failure::Deadline)),
        )));
    };
    Some(
        probe_source(arguments, install)
            .and_then(|(authority, expected)| invoke(&authority, &expected, cutoff)),
    )
}

/// Select only the exact leading flag, leaving earlier probe forms unconsumed.
/// A selected invocation returns its own outcome, including any failure, once.
pub(super) fn selected_probe(
    arguments: &mut std::iter::Peekable<impl Iterator<Item = OsString>>,
    install: impl FnOnce(crate::SourcePolicyLimits) -> Result<SourcePolicyAuthority, SourcePolicyError>,
    invoke: impl FnOnce(
        &SourcePolicyAuthority,
        &SourceConfigurationSnapshot,
        ManagedProtectedPlan,
    ) -> Result<ManagedProtectedReport, SourceProtectedProbeFailure>,
) -> Option<Result<ManagedProtectedReport, SourceProtectedProbeFailure>> {
    arguments.next_if(|flag: &OsString| flag == "--managed-protected-utc")?;
    Some(
        probe_source(arguments, install).and_then(|(authority, expected)| {
            invoke(
                &authority,
                &expected,
                ManagedProtectedPlan::OneAuthenticatedExchange,
            )
        }),
    )
}

#[cfg(windows)]
impl crate::SourceHandle {
    /// Exercise one source-owned KE Preview through the actual synchronous worker.
    ///
    /// The installed target supplies TLS inputs. The selected UDP endpoint is
    /// checked against the original installed set but is never sent a datagram.
    /// A delivered suspend or automatic-resume event requests Stop on that invocation.
    /// Only normal joined retirement produces a report; no automatic retry occurs.
    ///
    /// # Errors
    /// Refuse absent/replaced/restricted configuration, an entered Tokio runtime,
    /// spent process admission, observer registration failure, actual KE failure
    /// or unconfirmed worker custody.
    pub fn preview_nts_ke(&self) -> Result<SourceKePreviewReport, SourceKePreviewFailure> {
        self.preview_nts_ke_with_observer(
            &super::PROCESS_WORKER,
            super::subscribe_power_observer,
            job::SubmissionReservation::try_submit,
        )
    }
}

#[cfg(any(windows, test))]
impl crate::SourceHandle {
    /// Capture the original issued definition and run its single synchronous Preview.
    /// # Errors
    /// Preserve source, observer registration, submission, collection and joined
    /// operation refusals, including independent power observer cleanup.
    pub(super) fn preview_nts_ke_with_observer<Close: FnOnce() -> Result<(), NonZeroU32>>(
        &self,
        slot: &'static job::WorkerSlot,
        subscribe: impl FnOnce(StopHandle) -> Result<Close, ()>,
        submit: impl FnOnce(job::SubmissionReservation) -> Result<(), job::SubmitError>,
    ) -> Result<SourceKePreviewReport, SourceKePreviewFailure> {
        let context: crate::source_policy::ConfiguredKePreview = self
            .capture_ke_preview()
            .map_err(|error: SourcePolicyError| SourceKePreviewFailure {
                failure: RunFailed::Preparation(Failed::from(Failure::SourcePolicy(error))),
                cleanup: PowerObserverCleanup::default(),
            })?;
        let config: super::Config = super::Config::from_managed_preview(context);
        let ObservedInvocation { result, cleanup }: ObservedInvocation = super::run_observing(
            config, slot, subscribe, submit,
        )
        .map_err(|error: ObserverStartError| SourceKePreviewFailure {
            failure: match error {
                ObserverStartError::Preparation(failure) => failure,
                ObserverStartError::Registration => RunFailed::PowerRegistration,
            },
            cleanup: PowerObserverCleanup::default(),
        })?;
        SourceKePreviewReport::from_run(receive_probe(result), cleanup)
    }
}

#[cfg(test)]
mod nominal_reference_tests {
    //! Fixed endpoints challenge the actual receipt accessors without touching a clock owner.

    use std::time::UNIX_EPOCH;

    use super::{
        Arc, Duration, ExperimentalReferenceNs, Failure, Instant, ManagedProtectedReceipt,
        RelativeMeasurementRefusal, RunClockContext, SoftwareClock,
    };
    use crate::nts_ke_experiment::{
        job::WorkerSlot, managed_preview_tests::component_protected_receipt,
        process::ProcessAdmission,
    };

    /// Check a literal odd midpoint, equal-valued foreign chart, and reversed endpoints.
    /// # Errors
    /// Preserve source configuration failure or refuse an unrepresentable fixture instant.
    /// # Panics
    /// Fail if rounding, substituted captures or numeric equality override the receipt.
    #[test]
    fn protected_nominal_reference_rejects_reversal_and_distinguishes_chart_identity()
    -> Result<(), Failure> {
        static SELECTED_SLOT: WorkerSlot = WorkerSlot::new();
        static SELECTED_ADMISSION: ProcessAdmission = ProcessAdmission::new();
        static FOREIGN_SLOT: WorkerSlot = WorkerSlot::new();
        static FOREIGN_ADMISSION: ProcessAdmission = ProcessAdmission::new();
        let mut selected: ManagedProtectedReceipt =
            component_protected_receipt(&SELECTED_SLOT, &SELECTED_ADMISSION)?;
        let mut foreign: ManagedProtectedReceipt =
            component_protected_receipt(&FOREIGN_SLOT, &FOREIGN_ADMISSION)?;
        let origin: Instant = Instant::now();
        let send: Instant = origin
            .checked_add(Duration::from_nanos(10))
            .ok_or(Failure::Control)?;
        let read: Instant = origin
            .checked_add(Duration::from_nanos(11))
            .ok_or(Failure::Control)?;
        let trailing: Instant = origin
            .checked_add(Duration::from_nanos(12))
            .ok_or(Failure::Control)?;
        let captures: [SoftwareClock; 3] = [
            SoftwareClock {
                mono: send,
                utc: UNIX_EPOCH,
                mono_after: read,
            },
            SoftwareClock {
                mono: read,
                utc: UNIX_EPOCH,
                mono_after: read,
            },
            SoftwareClock {
                mono: read,
                utc: UNIX_EPOCH,
                mono_after: trailing,
            },
        ];
        // Change only the test projections' chart and software readings to
        // exercise the independent midpoint and historical identity boundaries.
        selected.application_clock_captures = captures;
        foreign.application_clock_captures = captures;
        selected.run_context = Arc::new(RunClockContext { origin });
        foreign.run_context = Arc::new(RunClockContext { origin });
        let parts = |value: ExperimentalReferenceNs| {
            (value.whole_nanoseconds(), value.has_half_nanosecond())
        };
        assert_eq!(selected.nominal_reference().map(parts), Ok((10, true)));
        assert_eq!(foreign.nominal_reference().map(parts), Ok((10, true)));
        assert!(!selected.same_invocation(&foreign));
        assert_eq!(selected.local_endpoint(), foreign.local_endpoint());
        assert_eq!(selected.peer_endpoint(), foreign.peer_endpoint());
        assert_eq!(
            selected.certificate_time_provenance(),
            foreign.certificate_time_provenance()
        );
        assert!(!selected.same_exchange(&foreign));

        foreign.run_context = Arc::clone(&selected.run_context);
        assert!(selected.same_invocation(&foreign));
        assert!(!selected.same_exchange(&foreign));
        assert!(!selected.same_ke_association(&foreign));

        selected.application_clock_captures.swap(0, 2);
        assert_eq!(
            selected.nominal_reference().map(parts),
            Err(RelativeMeasurementRefusal::ReferenceOrder)
        );
        Ok(())
    }
}
