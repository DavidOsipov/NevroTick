// SPDX-License-Identifier: GPL-2.0-only
//! Immutable profile captured from the actual strict Windows TLS completion.
//!
//! The normal constructor is available only at the Windows connection boundary.
//! Test material below is explicitly component-only, never KE evidence.

use std::time::Instant;

#[cfg(windows)]
use super::Failure;
#[cfg(windows)]
use super::transport::CompletedConfiguredConnection;

/// One of the three explicitly offered TLS-1.3 CNG suites.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Suite {
    /// First preference, preserving mandatory AES-128 interoperability.
    Aes128,
    /// Second preference; this choice does not change the NTS packet AEAD.
    Aes256,
    /// Compatible non-AES alternative from the same admitted provider.
    ChaCha,
}

/// Exact accepted full-handshake mode; no resumed mode is representable.
#[derive(Clone, Copy, Eq, PartialEq)]
enum FullHandshake {
    /// Ordinary full handshake.
    Full,
    /// Full handshake after the protocol's bounded hello retry.
    HelloRetry,
}

/// Classification of a protected receipt's original key establishment.
/// The Windows dispositions record which wall input accompanied acceptance by
/// the laboratory verifier. The classification carries no independent date,
/// current trust, or sample authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CertificateTimeProvenance {
    /// The Windows laboratory verifier accepted using ordinary local wall time.
    #[cfg(windows)]
    WindowsLaboratoryLocalWall,
    /// The Windows laboratory verifier accepted using a fixed test wall reading.
    #[cfg(all(windows, test))]
    WindowsLaboratoryFixtureWall,
    /// Component association material without a certificate verification.
    #[cfg(test)]
    Component,
}

/// Inclusive process-local bounds surrounding the original full TLS handshake.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct FullAuthenticationBracket([Instant; 2]);

impl FullAuthenticationBracket {
    /// Retain ordered readings inside the original half-open handshake window.
    /// Return `None` when the historical bounds are unavailable.
    pub(super) fn within(
        started_at: Instant,
        completed_by: Instant,
        origin: Instant,
        deadline: Instant,
    ) -> Option<Self> {
        (origin <= started_at && started_at <= completed_by && completed_by < deadline)
            .then_some(Self([started_at, completed_by]))
    }

    /// Return the before-call and after-return readings in order.
    pub(super) const fn bounds(self) -> [Instant; 2] {
        self.0
    }

    /// Recheck this retained bracket against the association's original window.
    /// Identity custody is provided by the private transport-to-candidate path.
    pub(super) fn fits_window(self, origin: Instant, deadline: Instant) -> bool {
        let [started_at, completed_by]: [Instant; 2] = self.0;
        Self::within(started_at, completed_by, origin, deadline).is_some()
    }

    /// Refuse a publication or send observation before full handshake completion.
    /// The caller separately checks the original invocation cutoff under its guard.
    pub(super) fn completed_at(self, observed: Instant) -> bool {
        self.0[1] <= observed
    }
}

/// Original history plus a valid original full-authentication bracket.
/// This private non-Clone receipt supplies no current trust or ordinary grant.
#[cfg(windows)]
#[must_use = "retain or explicitly discard the original native acceptance receipt"]
struct OriginalNativeReceipt {
    /// Complete owned original native context; private retained history only.
    _native: rustls_platform_verifier::NativeAcceptance,
    /// Checked original full-authentication window; not a current trust deadline.
    _bracket: FullAuthenticationBracket,
}

/// Required bracket input; chronology is already owned by its private type.
/// No native payload is skipped: its established opaque invariant is reused.
#[cfg(any(windows, test))]
#[derive(garde::Validate)]
struct OriginalNativeReceiptInput {
    /// The original optional observation, before any presence-based branching.
    #[garde(required)]
    bracket: Option<FullAuthenticationBracket>,
}

/// Bounded refusal of an absent original full-authentication bracket.
/// This private zero-sized error retains no input, native payload or authority.
#[cfg(any(windows, test))]
struct MissingOriginalBracket;

/// Admit the original bracket through the sole shared presence rule.
/// Garde establishes presence; the bracket's constructor owns its chronology.
/// This performs no I/O and grants no current trust or send authority.
/// # Errors
/// Return `MissingOriginalBracket` for an absent original bracket, without retaining
/// the Garde report or changing the already completed native TLS decision.
#[cfg(any(windows, test))]
fn checked_original_bracket(
    bracket: Option<FullAuthenticationBracket>,
) -> Result<FullAuthenticationBracket, MissingOriginalBracket> {
    let input: OriginalNativeReceiptInput = OriginalNativeReceiptInput { bracket };
    garde::Validate::validate(&input).map_err(|_: garde::Report| MissingOriginalBracket)?;
    input.bracket.ok_or(MissingOriginalBracket)
}

#[cfg(windows)]
impl OriginalNativeReceipt {
    /// Move complete opaque history only after mandatory original-bracket admission.
    /// The native capture owner already established immutable payload bounds,
    /// same-leaf/name binding and terminal consuming observation custody.
    /// No clone, raw getter, diagnostic formatter or current grant is introduced.
    /// # Errors
    /// Return `Closed` for missing original bracket; destroy the moved historical
    /// native payload on refusal without changing the native TLS result.
    fn new(
        native: rustls_platform_verifier::NativeAcceptance,
        bracket: Option<FullAuthenticationBracket>,
    ) -> Result<Self, rustls_platform_verifier::ObservationUnavailable> {
        let bracket: FullAuthenticationBracket =
            checked_original_bracket(bracket).map_err(|_: MissingOriginalBracket| {
                rustls_platform_verifier::ObservationUnavailable::Closed
            })?;
        Ok(Self {
            _native: native,
            _bracket: bracket,
        })
    }
}

/// Receipt incompleteness never changes existing native TLS acceptance.
#[cfg(windows)]
enum OriginalNativeObservation {
    /// Own the complete history without granting any current authorization API.
    Complete {
        /// Exact owned history retained without a current authorization getter.
        _receipt: OriginalNativeReceipt,
    },
    /// Retain the bounded historical reason; no current grant consumer exists yet.
    Unavailable {
        /// Bounded original observation failure, with no native payload.
        _reason: rustls_platform_verifier::ObservationUnavailable,
    },
}

/// Copyable historical facts for a packet receipt. No native payload, keys,
/// current trust or authority can leave the job through this projection.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct AuthenticationHistory {
    /// The verifier and wall-time input selected for this connection.
    provenance: CertificateTimeProvenance,
    /// Original full handshake, absent for some diagnostic operations.
    bracket: Option<FullAuthenticationBracket>,
    /// The native receipt belonged to this same full handshake.
    #[cfg(windows)]
    native_observed: bool,
}

impl AuthenticationHistory {
    /// Historical wall-time input, independent of current clock accuracy.
    pub(super) const fn provenance(self) -> CertificateTimeProvenance {
        self.provenance
    }

    /// Original bounds, never renewed by UDP processing.
    pub(super) const fn bracket(self) -> Option<FullAuthenticationBracket> {
        self.bracket
    }

    /// Report historical completeness without exposing a certificate or name.
    #[cfg(windows)]
    pub(super) const fn native_observed(self) -> bool {
        self.native_observed
    }
}

/// Actual negotiated profile moved once from the candidate to its original job.
pub(super) struct StrictProfile {
    /// Exact TLS-1.3 suite, captured from the completed connection.
    _suite: Suite,
    /// Full authentication form, with resumption excluded at the producer.
    _handshake: FullHandshake,
    /// Original accepted verifier and time input, or explicit component origin.
    certificate_time_provenance: CertificateTimeProvenance,
    /// Original checked process-local bracket, when its chronological bounds hold.
    full_authentication_bracket: Option<FullAuthenticationBracket>,
    /// Moved historical receipt, unavailable rather than partially complete.
    #[cfg(windows)]
    _original_native: OriginalNativeObservation,
}

impl StrictProfile {
    /// Capture only completed TLS 1.3, exact ALPN and a full accepted handshake.
    /// The transport supplies the provenance of the time provider installed on
    /// this exact connection and any checked observations from its initial handshake.
    /// # Errors
    /// Refuse absent/unsupported metadata, resumption, wrong ALPN or protocol.
    /// Consuming the completed handoff closes its observation on every exit.
    /// Complete history plus a present checked original bracket is retained as
    /// `OriginalNativeReceipt`; missing history/bracket remains unavailable without
    /// introducing a new TLS refusal. This performs no current-trust assessment.
    #[cfg(windows)]
    pub(super) fn capture(
        completed: CompletedConfiguredConnection<'_, '_>,
        full_authentication_bracket: Option<FullAuthenticationBracket>,
    ) -> Result<Self, Failure> {
        use rustls::{CipherSuite, HandshakeKind, ProtocolVersion};
        let connection: &rustls::ClientConnection = completed.connection();
        if connection.is_handshaking()
            || connection.protocol_version() != Some(ProtocolVersion::TLSv1_3)
            || connection.alpn_protocol() != Some(b"ntske/1".as_slice())
        {
            return Err(Failure::TlsProfile);
        }
        let suite: Suite = match connection
            .negotiated_cipher_suite()
            .map(|value| value.suite())
        {
            Some(CipherSuite::TLS13_AES_128_GCM_SHA256) => Suite::Aes128,
            Some(CipherSuite::TLS13_AES_256_GCM_SHA384) => Suite::Aes256,
            Some(CipherSuite::TLS13_CHACHA20_POLY1305_SHA256) => Suite::ChaCha,
            _ => return Err(Failure::TlsProfile),
        };
        let handshake: FullHandshake = match connection.handshake_kind() {
            Some(HandshakeKind::Full) => FullHandshake::Full,
            Some(HandshakeKind::FullWithHelloRetryRequest) => FullHandshake::HelloRetry,
            _ => return Err(Failure::TlsProfile),
        };
        let (certificate_time_provenance, observation): (
            CertificateTimeProvenance,
            rustls_platform_verifier::NativeObservation,
        ) = completed.observe();
        let original_native: OriginalNativeObservation = match observation {
            rustls_platform_verifier::NativeObservation::Complete(native) => {
                match OriginalNativeReceipt::new(native, full_authentication_bracket) {
                    Ok(receipt) => OriginalNativeObservation::Complete { _receipt: receipt },
                    Err(reason) => OriginalNativeObservation::Unavailable { _reason: reason },
                }
            }
            rustls_platform_verifier::NativeObservation::Unavailable(reason) => {
                OriginalNativeObservation::Unavailable { _reason: reason }
            }
        };
        Ok(Self {
            _suite: suite,
            _handshake: handshake,
            certificate_time_provenance,
            full_authentication_bracket,
            _original_native: original_native,
        })
    }

    /// Public-material component profile; never used by the actual backend.
    #[cfg(test)]
    pub(super) fn component() -> Self {
        Self {
            _suite: Suite::Aes128,
            _handshake: FullHandshake::Full,
            certificate_time_provenance: CertificateTimeProvenance::Component,
            full_authentication_bracket: None,
            #[cfg(windows)]
            _original_native: OriginalNativeObservation::Unavailable {
                _reason: rustls_platform_verifier::ObservationUnavailable::Closed,
            },
        }
    }

    /// Exercise original bracket custody through a synthetic component association.
    #[cfg(test)]
    pub(super) fn component_with_authentication_bracket(
        bracket: FullAuthenticationBracket,
    ) -> Self {
        Self {
            full_authentication_bracket: Some(bracket),
            ..Self::component()
        }
    }

    /// Preserve the original classification without reading time or trust again.
    pub(super) const fn certificate_time_provenance(&self) -> CertificateTimeProvenance {
        self.certificate_time_provenance
    }

    /// Copy the original historical bracket with its immutable KE profile.
    pub(super) const fn full_authentication_bracket(&self) -> Option<FullAuthenticationBracket> {
        self.full_authentication_bracket
    }

    /// Snapshot at commit or recheck against the actual profile under the
    /// receiving guards. Observation failure alone never changes TLS success.
    pub(super) fn history(&self) -> AuthenticationHistory {
        AuthenticationHistory {
            provenance: self.certificate_time_provenance(),
            bracket: self.full_authentication_bracket(),
            #[cfg(windows)]
            native_observed: self
                .original_native_bracket()
                .is_ok_and(|bounds: [Instant; 2]| {
                    self.full_authentication_bracket
                        .map(FullAuthenticationBracket::bounds)
                        == Some(bounds)
                }),
        }
    }

    /// Read the original historical receipt, never a new trust assessment.
    /// # Errors
    /// Return the retained bounded reason when original history is unavailable.
    #[cfg(windows)]
    pub(super) fn original_native_bracket(
        &self,
    ) -> Result<[Instant; 2], rustls_platform_verifier::ObservationUnavailable> {
        let Self {
            _original_native: original_native,
            ..
        }: &Self = self;
        match original_native {
            OriginalNativeObservation::Complete { _receipt: receipt } => {
                let OriginalNativeReceipt {
                    _native: _,
                    _bracket: bracket,
                }: &OriginalNativeReceipt = receipt;
                Ok(bracket.bounds())
            }
            OriginalNativeObservation::Unavailable { _reason: reason } => Err(*reason),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    #[cfg(windows)]
    use super::OriginalNativeObservation;
    use super::{
        CertificateTimeProvenance, FullAuthenticationBracket, FullHandshake,
        MissingOriginalBracket, OriginalNativeReceiptInput, StrictProfile, Suite,
        checked_original_bracket,
    };

    /// A present chronological bracket survives the actual shared Garde admission.
    /// # Errors
    /// Refuse unrepresentable fixture readings or unexpected presence rejection.
    /// # Panics
    /// Fail if mandatory admission changes the retained original bounds.
    #[test]
    fn original_native_bracket_admission_preserves_present_bounds() -> Result<(), &'static str> {
        let origin: Instant = Instant::now();
        let unit: Duration = Duration::from_millis(1);
        let started: Instant = origin.checked_add(unit).ok_or("start")?;
        let completed: Instant = started.checked_add(unit).ok_or("completion")?;
        let deadline: Instant = completed.checked_add(unit).ok_or("deadline")?;
        let bracket: FullAuthenticationBracket =
            FullAuthenticationBracket::within(started, completed, origin, deadline)
                .ok_or("checked original bracket")?;
        let input: OriginalNativeReceiptInput = OriginalNativeReceiptInput {
            bracket: Some(bracket),
        };
        assert!(garde::Validate::validate(&input).is_ok());
        let admitted: FullAuthenticationBracket = checked_original_bracket(Some(bracket))
            .map_err(|_: MissingOriginalBracket| "original bracket admission")?;
        assert_eq!(admitted.bounds(), [started, completed]);
        Ok(())
    }

    /// Missing original history cannot become a complete receipt through the helper.
    /// # Panics
    /// Fail if the shared Garde presence rule or its bounded refusal is bypassed.
    #[test]
    fn original_native_bracket_admission_refuses_missing_input() {
        let input: OriginalNativeReceiptInput = OriginalNativeReceiptInput { bracket: None };
        assert!(garde::Validate::validate(&input).is_err());
        let admitted: Result<FullAuthenticationBracket, MissingOriginalBracket> =
            checked_original_bracket(None);
        assert!(matches!(admitted, Err(MissingOriginalBracket)));
    }

    /// Observe exact boundaries of the original handshake window.
    ///
    /// # Errors
    /// Refuse fixture setup when a neighboring reading is unrepresentable.
    /// # Panics
    /// Fail if missing or reversed readings become usable, or an inclusive boundary is lost.
    #[test]
    fn full_authentication_bracket_checks_original_window() -> Result<(), &'static str> {
        let origin: Instant = Instant::now();
        let unit: Duration = Duration::from_millis(1);
        let before_origin: Instant = origin.checked_sub(unit).ok_or("pre-origin reading")?;
        let started: Instant = origin.checked_add(unit).ok_or("start reading")?;
        let completed: Instant = started.checked_add(unit).ok_or("completion reading")?;
        let deadline: Instant = completed.checked_add(unit).ok_or("deadline reading")?;
        let after_deadline: Instant = deadline.checked_add(unit).ok_or("post-deadline reading")?;

        let cases: [([Instant; 2], Option<[Instant; 2]>); 6] = [
            ([started, completed], Some([started, completed])),
            ([origin, origin], Some([origin, origin])),
            ([before_origin, completed], None),
            ([completed, started], None),
            ([started, deadline], None),
            ([started, after_deadline], None),
        ];
        for ([lower, upper], expected) in cases {
            assert_eq!(
                FullAuthenticationBracket::within(lower, upper, origin, deadline)
                    .map(FullAuthenticationBracket::bounds),
                expected,
            );
        }
        Ok(())
    }

    /// Recheck a retained bracket against an original window and send observation.
    /// # Errors
    /// Refuse an unrepresentable deterministic fixture instant.
    /// # Panics
    /// Fail if a foreign window, impossible order or pre-completion send passes.
    #[test]
    fn full_authentication_bracket_checks_window_and_send() -> Result<(), &'static str> {
        let origin: Instant = Instant::now();
        let unit: Duration = Duration::from_millis(1);
        let started: Instant = origin.checked_add(unit).ok_or("start")?;
        let completed: Instant = started.checked_add(unit).ok_or("completion")?;
        let deadline: Instant = completed.checked_add(unit).ok_or("deadline")?;
        let later_origin: Instant = started.checked_add(unit).ok_or("later origin")?;
        let before_completion: Instant = started;
        let bracket: FullAuthenticationBracket =
            FullAuthenticationBracket::within(started, completed, origin, deadline)
                .ok_or("checked bracket")?;

        assert!(bracket.fits_window(origin, deadline));
        assert!(!bracket.fits_window(later_origin, deadline));
        assert!(!bracket.fits_window(origin, completed));
        assert!(!FullAuthenticationBracket([completed, started]).fits_window(origin, deadline));
        assert!(!bracket.completed_at(before_completion));
        assert!(bracket.completed_at(completed));
        Ok(())
    }

    /// Component metadata preserves every selected full-profile alternative.
    /// # Panics
    /// Fail if retained metadata loses a selected suite or full-handshake form.
    #[test]
    fn selected_profile_metadata_is_retained() {
        for suite in [Suite::Aes128, Suite::Aes256, Suite::ChaCha] {
            for handshake in [FullHandshake::Full, FullHandshake::HelloRetry] {
                let profile: StrictProfile = StrictProfile {
                    _suite: suite,
                    _handshake: handshake,
                    certificate_time_provenance: CertificateTimeProvenance::Component,
                    full_authentication_bracket: None,
                    #[cfg(windows)]
                    _original_native: OriginalNativeObservation::Unavailable {
                        _reason: rustls_platform_verifier::ObservationUnavailable::Closed,
                    },
                };
                let StrictProfile {
                    _suite: retained_suite,
                    _handshake: retained_handshake,
                    certificate_time_provenance,
                    full_authentication_bracket,
                    #[cfg(windows)]
                        _original_native: _,
                } = profile;
                assert!(full_authentication_bracket.is_none());
                assert!(matches!(
                    retained_suite,
                    Suite::Aes128 | Suite::Aes256 | Suite::ChaCha
                ));
                assert!(matches!(
                    retained_handshake,
                    FullHandshake::Full | FullHandshake::HelloRetry
                ));
                assert_eq!(
                    certificate_time_provenance,
                    CertificateTimeProvenance::Component
                );
            }
        }
    }
}
