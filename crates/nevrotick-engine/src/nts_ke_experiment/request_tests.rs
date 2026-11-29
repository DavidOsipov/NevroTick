// SPDX-License-Identifier: GPL-2.0-only
//! Public component controls; supplied keys and entropy simulate no TLS success.

use super::{DirectionalKeys, RequestError};
use ntp_wire::{
    FrameError, NtsClientRequest, NtsRequestEncodeError, RawHeader, decode_fixed_header,
};
use zeroize::Zeroizing;

/// Existing complete packet from the separately admitted independent oracle.
/// Inputs and provenance remain in the AES witness fixture README.
const PACKET: &[u8; 140] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tools/crypto-aes-siv-witness/tests/fixtures/sealing-zero.bin"
));
/// Public C2S fixture key, whose first half affects this empty-plaintext tag.
const C2S: [u8; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31,
];
/// Public unmodified cookie from the same independent complete-packet fixture.
const COOKIE: [u8; 12] = [
    0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab,
];
/// Public UID32 followed by the independent fixture's nonce16.
const ENTROPY: [u8; 48] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
    0x1c, 0x1d, 0x1e, 0x1f,
];

/// Construct only public component inputs; confer no exporter provenance.
fn pair(c2s: [u8; 32], s2c: [u8; 32]) -> DirectionalKeys {
    DirectionalKeys::new(Zeroizing::new(c2s), Zeroizing::new(s2c))
}

/// The actual helper reproduces the full independent packet, not only its count.
/// The direct context accepts seven placeholders and refuses larger counts intact.
///
/// # Errors
/// Preserve any unexpected component refusal of the public healthy fixture.
///
/// # Panics
/// The actual component differs from the independent packet or refusal contract.
#[test]
fn complete_request_matches_existing_independent_answer() -> Result<(), RequestError> {
    let mut storage: [u8; 256] = [0xa5; 256];
    {
        let keys: DirectionalKeys = pair(C2S, [0x55; 32]);
        let DirectionalKeys { s2c_key, .. }: &DirectionalKeys = &keys;
        assert_eq!(*keys.c2s_key, C2S);
        assert_eq!(**s2c_key, [0x55; 32]);
        let request: NtsClientRequest<'_> = keys.seal_request(&COOKIE, &ENTROPY, &mut storage)?;
        assert_eq!(request.packet_bytes(), PACKET);
        assert_eq!(*keys.c2s_key, C2S);
        assert_eq!(**s2c_key, [0x55; 32]);
    }
    assert!(storage[140..].iter().all(|byte| *byte == 0xa5));

    let mut raw_header: [u8; 48] = [0; 48];
    raw_header[0] = 0x23;
    let header: RawHeader = decode_fixed_header(&raw_header).map_err(RequestError::Header)?;
    let keys: DirectionalKeys = pair(C2S, [0x55; 32]);
    let request: NtsClientRequest<'_> =
        keys.seal_context(&header, &COOKIE, &ENTROPY, 7, &mut storage)?;
    let packet: &[u8] = request.packet_bytes();
    // Literal framing: 48-byte header, UID36, Cookie16, seven Placeholder16,
    // and Authenticator40. The independent zero-placeholder prefix is reusable.
    assert_eq!(packet.len(), 252);
    assert_eq!(&packet[..100], &PACKET[..100]);
    for placeholder in packet[100..212].as_chunks::<16>().0 {
        assert_eq!(
            placeholder,
            &[3, 4, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
    }
    assert_eq!(&packet[212..220], &[4, 4, 0, 40, 0, 16, 0, 16]);
    assert_eq!(&packet[220..236], &ENTROPY[32..]);
    assert_eq!(&storage[252..], &[0xa5; 4]);

    let refused_counts: [usize; 2] = [8, usize::MAX];
    for placeholder_count in refused_counts {
        let mut refused_storage: [u8; 512] = [0xa5; 512];
        let result: Result<NtsClientRequest<'_>, RequestError> = keys.seal_context(
            &header,
            &COOKIE,
            &ENTROPY,
            placeholder_count,
            &mut refused_storage,
        );
        assert_eq!(
            result.err(),
            Some(RequestError::Limits(FrameError::InvalidLimits))
        );
        assert_eq!(refused_storage, [0xa5; 512]);
    }
    Ok(())
}

/// Changing the paired response key cannot change this outgoing request.
///
/// # Errors
/// Preserve refusal of either otherwise healthy directional fixture.
///
/// # Panics
/// The actual component differs from the independent packet or refusal contract.
#[test]
fn s2c_changes_do_not_select_the_outgoing_key() -> Result<(), RequestError> {
    for s2c in [[0x55; 32], [0xaa; 32]] {
        let mut storage = [0; 140];
        let request = pair(C2S, s2c).seal_request(&COOKIE, &ENTROPY, &mut storage)?;
        assert_eq!(request.packet_bytes(), PACKET);
    }
    Ok(())
}

/// Wrong direction and a changed C2S CMAC half break the independent tag answer.
///
/// # Errors
/// Preserve an unexpected component refusal; changed keys are still valid widths.
///
/// # Panics
/// The actual component differs from the independent packet or refusal contract.
#[test]
fn swapped_or_changed_c2s_cannot_match_the_independent_answer() -> Result<(), RequestError> {
    let mut altered = C2S;
    altered[0] ^= 1;
    for (c2s, s2c) in [([0x55; 32], C2S), (altered, [0x55; 32])] {
        let mut storage = [0; 140];
        let request = pair(c2s, s2c).seal_request(&COOKIE, &ENTROPY, &mut storage)?;
        assert_eq!(&request.packet_bytes()[..124], &PACKET[..124]);
        assert_ne!(&request.packet_bytes()[124..], &PACKET[124..]);
    }
    Ok(())
}

/// UID and nonce use their exact disjoint portions of the supplied entropy block.
///
/// # Errors
/// Preserve refusal of either otherwise healthy fixed-width entropy fixture.
///
/// # Panics
/// The actual component differs from the independent packet or refusal contract.
#[test]
fn uid_and_nonce_changes_reach_their_actual_packet_fields() -> Result<(), RequestError> {
    for (entropy_offset, packet_offset) in [(0, 52), (32, 108)] {
        let mut entropy = ENTROPY;
        entropy[entropy_offset] ^= 1;
        let mut storage = [0; 140];
        let request = pair(C2S, [0x55; 32]).seal_request(&COOKIE, &entropy, &mut storage)?;
        assert_eq!(
            request.packet_bytes()[packet_offset],
            entropy[entropy_offset]
        );
        assert_ne!(&request.packet_bytes()[124..], &PACKET[124..]);
    }
    Ok(())
}

/// Empty, short or unaligned cookies are refused without rewriting storage.
///
/// # Panics
/// The actual component differs from the independent packet or refusal contract.
#[test]
fn cookie_representability_refusals_preserve_the_destination() {
    for cookie in [&[][..], &[0xa0; 11][..], &[0xa0; 13][..]] {
        let mut storage = [0xa5; 256];
        let result = pair(C2S, [0x55; 32]).seal_request(cookie, &ENTROPY, &mut storage);
        assert_eq!(
            result.err(),
            Some(RequestError::Format(
                NtsRequestEncodeError::UnsupportedCookie
            ))
        );
        assert_eq!(storage, [0xa5; 256]);
    }
}

/// Exact packet capacity succeeds; its next aligned cookie exceeds the byte cap.
///
/// # Errors
/// Preserve an unexpected refusal at the independently calculated exact limit.
///
/// # Panics
/// The actual component differs from the independent packet or refusal contract.
#[test]
fn maximum_cookie_fits_and_next_aligned_cookie_is_refused() -> Result<(), RequestError> {
    let mut storage = [0xa5; 4096];
    let request = pair(C2S, [0x55; 32]).seal_request(&[0xab; 3968], &ENTROPY, &mut storage)?;
    assert_eq!(request.packet_bytes().len(), 4096);
    let mut larger_storage = [0xa5; 4100];
    let result = pair(C2S, [0x55; 32]).seal_request(&[0xab; 3972], &ENTROPY, &mut larger_storage);
    assert_eq!(
        result.err(),
        Some(RequestError::Format(NtsRequestEncodeError::FrameLimit(
            FrameError::ByteLimit
        )))
    );
    assert_eq!(larger_storage, [0xa5; 4100]);
    Ok(())
}

/// A one-byte capacity deficit does not publish or partially prepare a packet.
///
/// # Panics
/// The actual component differs from the independent packet or refusal contract.
#[test]
fn capacity_refusal_preserves_the_entire_destination() {
    let mut storage = [0xa5; 139];
    let result = pair(C2S, [0x55; 32]).seal_request(&COOKIE, &ENTROPY, &mut storage);
    assert_eq!(
        result.err(),
        Some(RequestError::Format(NtsRequestEncodeError::OutputTooSmall))
    );
    assert_eq!(storage, [0xa5; 139]);
}
