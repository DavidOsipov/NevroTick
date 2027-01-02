// SPDX-License-Identifier: GPL-2.0-only
//! Manual controls at the actual Windows handshake/profile/candidate consumer.
//!
//! Unexecuted source: selectors and this new member require roster/graph admission.
//! Use the existing owned offline peer, its admitted temporary guest trust and
//! `NV_TLS_CLOCK_PEER`, one selector per client process. The peer must serve the
//! existing TLS13/ntske/1 full handshake and one 12-byte KE cookie. Run the
//! healthy selector first on the same frozen peer/trust inputs; a setup refusal
//! or unavailable healthy native observation invalidates the negative cohort.
//! No certificate payload is printed and no UDP operation is performed.

use std::ffi::OsString;
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant, SystemTime};

use rustls::{ClientConnection, StreamOwned};
use rustls_pki_types::ServerName;
use rustls_platform_verifier::ObservationUnavailable;

use super::super::{CancelOutcome, PROCESS_ADMISSION, Phase};
use super::{
    AssociationOwner, CertificateTimeProvenance, CompletedConfiguredConnection, Config,
    ConfiguredCertificateTime, ConfiguredConnection, Control, DeadlineStream, Failed, Failure,
    FullAuthenticationBracket, InternalCandidate, LocalWallTime, ProviderScope, StrictProfile,
    TransportIo, close, complete_handshake, connection, prepare_authenticated,
};

/// Identity and fixed wall input of the existing admitted offline certificate fixture.
const PEER_IDENTITY: &str = "ke-a7e40ec4eade477dbaba6ca9e9f975a4.invalid";
/// 2026-11-23, inside the original peer chain and CRL window; no OS clock change.
const FIXTURE_WALL_SECONDS: u64 = 1_795_392_000;

/// Closed manual scenarios; none supplies fabricated native acceptance material.
#[derive(Clone, Copy)]
enum Case {
    /// A real original native receipt must survive the full private candidate path.
    Complete,
    /// Complete TLS remains accepted but absent original bounds prevent a receipt.
    MissingBracket,
    /// A changed original spelling must not borrow the native callback's receipt.
    DifferentOriginalName,
    /// Cancellation after genuine preparation must win at actual publication.
    CancelBeforePublication,
    /// The original real deadline must win even after a successful KE exchange.
    ExpireBeforePublication,
}

/// Open the existing owned peer under the actual transport admission owner.
/// # Errors
/// Preserve connect/peer/setup/currentness refusal as setup failure.
fn native_stream<'a>(
    config: &'a Config,
    control: &'a Control,
) -> Result<
    (
        StreamOwned<ClientConnection, DeadlineStream<'a>>,
        ConfiguredCertificateTime<'a>,
    ),
    Failure,
> {
    let mut admission: TransportIo<'a> = TransportIo::new(config, control);
    let socket: TcpStream = admission.connect(|peer: SocketAddr, timeout: Duration| {
        TcpStream::connect_timeout(&peer, timeout)
    })?;
    if socket
        .peer_addr()
        .map_err(|error| Failure::Connect(error.kind()))?
        != config.peer
    {
        return Err(Failure::Peer);
    }
    admission.current(Failure::Handshake)?;
    let fixed_wall: SystemTime = SystemTime::UNIX_EPOCH
        .checked_add(Duration::from_secs(FIXTURE_WALL_SECONDS))
        .ok_or(Failure::Control)?;
    let ConfiguredConnection {
        connection: client,
        certificate_time,
    }: ConfiguredConnection<'a> = connection(
        config,
        LocalWallTime {
            fixture_time: Some(fixed_wall),
        },
    )?;
    Ok((
        StreamOwned::new(client, DeadlineStream { socket, admission }),
        certificate_time,
    ))
}

/// Reach full TLS, consume its observation, finish real KE, then test publication.
/// # Errors
/// Propagate every setup/handshake/KE/close refusal; none counts as the selected guard.
/// # Panics
/// Fail if receipt presence, original bounds, exact cause, phase or cookie counts differ.
fn exercise(case: Case) -> Result<(), Failed> {
    let endpoint: OsString = std::env::var_os("NV_TLS_CLOCK_PEER").ok_or(Failure::Arguments)?;
    let config: Config = Config::new(endpoint, OsString::from(PEER_IDENTITY))?;
    let control: Control = Control::new(Instant::now())?;
    let provider: ProviderScope<'_> = ProviderScope::new(PROCESS_ADMISSION.claim()?)?;
    let (mut stream, certificate_time): (
        StreamOwned<ClientConnection, DeadlineStream<'_>>,
        ConfiguredCertificateTime<'_>,
    ) = native_stream(&config, &control)?;
    let different_name: ServerName<'static> =
        ServerName::try_from(PEER_IDENTITY.to_ascii_uppercase()).map_err(|_| Failure::Arguments)?;
    let (mut completed, original_bracket): (
        CompletedConfiguredConnection<'_, '_>,
        Option<FullAuthenticationBracket>,
    ) = complete_handshake(&mut stream, certificate_time)?;
    // This assertion is a native fixture prerequisite, never an injected bracket.
    let checked_bracket: FullAuthenticationBracket = original_bracket.ok_or(Failure::TlsProfile)?;
    assert!(!completed.connection().is_handshaking());
    assert!(
        completed
            .connection()
            .peer_certificates()
            .and_then(|certificates| certificates.first())
            .is_some()
    );
    let selected_bracket: Option<FullAuthenticationBracket> = match case {
        Case::MissingBracket => None,
        _ => Some(checked_bracket),
    };
    if matches!(case, Case::DifferentOriginalName) {
        // The TLS client still owns its original verifier/name. Only the private
        // receiving name is substituted, after successful full authentication.
        completed.certificate_time.requested_name = &different_name;
    }
    let profile: StrictProfile = StrictProfile::capture(completed, selected_bracket)?;
    let expected_native: Result<[Instant; 2], ObservationUnavailable> = match case {
        Case::MissingBracket => Err(ObservationUnavailable::Closed),
        Case::DifferentOriginalName => Err(ObservationUnavailable::Binding),
        _ => Ok(checked_bracket.bounds()),
    };
    assert_eq!(profile.original_native_bracket(), expected_native);
    assert_eq!(
        profile.certificate_time_provenance(),
        CertificateTimeProvenance::WindowsLaboratoryFixtureWall,
    );
    let candidate: InternalCandidate<'_> =
        prepare_authenticated(&mut stream, config.peer, profile)?;
    assert_eq!(candidate.profile.original_native_bracket(), expected_native);
    assert_eq!(candidate.expiry, control.expiry);
    assert!(std::ptr::eq(candidate.config, std::ptr::from_ref(&config)));
    assert!(std::ptr::eq(
        candidate.control,
        std::ptr::from_ref(&control)
    ));
    close(&mut stream)?;
    drop(stream);
    assert!(matches!(*control.guard()?.phase, Phase::Open));
    if matches!(case, Case::CancelBeforePublication) {
        assert_eq!(control.cancel()?, CancelOutcome::Cancelled);
        let failure: Failure = candidate.publish(&provider).err().ok_or(Failure::Control)?;
        assert_eq!(failure, Failure::Cancelled);
        assert!(control.origin_ke.profile.get().is_none());
        assert!(matches!(*control.guard()?.phase, Phase::Cancelled));
    } else if matches!(case, Case::ExpireBeforePublication) {
        // This deliberately consumes the remainder of the original 60-second
        // invocation. It never mutates its origin or supplies a synthetic now.
        std::thread::sleep(control.expiry.saturating_duration_since(Instant::now()));
        let failure: Failure = candidate.publish(&provider).err().ok_or(Failure::Control)?;
        assert_eq!(failure, Failure::Deadline);
        assert!(control.origin_ke.profile.get().is_none());
        assert!(matches!(*control.guard()?.phase, Phase::Open));
    } else {
        let association: AssociationOwner<'_> = candidate.publish(&provider)?;
        assert!(matches!(*control.guard()?.phase, Phase::Published));
        assert_eq!(association.cookie_population()?, (1, 12));
        assert_eq!(
            control
                .origin_ke
                .profile
                .get()
                .ok_or(Failure::Control)?
                .original_native_bracket(),
            expected_native,
        );
        assert_eq!(
            association.authentication_history().native_observed(),
            expected_native.is_ok()
        );
        assert_eq!(
            association
                .full_authentication_bracket()
                .map(FullAuthenticationBracket::bounds),
            selected_bracket.map(FullAuthenticationBracket::bounds),
        );
    }
    Ok(())
}

/// Actual full handshake supplies complete history to the real private candidate.
/// # Errors
/// Preserve every unexpected setup or consumer refusal.
#[test]
#[ignore = "requires admitted owned Windows TLS/KE peer and temporary guest trust"]
fn native_complete_history_reaches_actual_candidate() -> Result<(), Failed> {
    exercise(Case::Complete)
}

/// Missing bracket cannot promote history, while the same TLS/KE remains accepted.
/// # Errors
/// Preserve setup refusal; requires the same candidate's healthy control first.
#[test]
#[ignore = "requires the paired complete-history Windows peer control"]
fn native_missing_bracket_keeps_history_unavailable() -> Result<(), Failed> {
    exercise(Case::MissingBracket)
}

/// Original typed-name spelling remains bound after successful native TLS.
/// # Errors
/// Preserve setup refusal; Binding must originate at actual complete observation take.
#[test]
#[ignore = "requires admitted owned Windows TLS/KE peer and temporary guest trust"]
fn native_different_original_name_cannot_take_complete_history() -> Result<(), Failed> {
    exercise(Case::DifferentOriginalName)
}

/// Genuine complete history cannot bypass subsequent cancellation at publication.
/// # Errors
/// Preserve every setup or unexpected consumer refusal.
#[test]
#[ignore = "requires admitted owned Windows TLS/KE peer and temporary guest trust"]
fn native_complete_candidate_cannot_publish_after_cancellation() -> Result<(), Failed> {
    exercise(Case::CancelBeforePublication)
}

/// Genuine complete history cannot refresh the original real invocation deadline.
/// # Errors
/// Preserve setup refusal; requires a controller allowance above the original 60 seconds.
#[test]
#[ignore = "requires admitted Windows peer and original 60-second deadline allowance"]
fn native_complete_candidate_cannot_publish_after_original_expiry() -> Result<(), Failed> {
    exercise(Case::ExpireBeforePublication)
}
