//! Reading a `MusicKit` user token's JWT payload: the storefront claim the
//! catalog queries need.
//!
//! A user token is a three-segment JWT whose middle segment is the
//! base64url-encoded payload JSON. Apple's payload carries a `storefront`
//! claim naming the user's storefront code (for example `us`), which the
//! catalog search endpoint needs. The decoding uses only the standard
//! library: the alphabet is small and the payload is read-only, so no
//! base64 crate is pulled in for one claim.

use serde::Deserialize;

use crate::music_error::AppleMusicError;

/// The storefront code the user token's JWT payload claims, or a clear error
/// naming why it could not be read.
///
/// The token is first held to [`super::jwt_shape_problem`]'s three-segment
/// base64url shape, so a truncated or extended value is refused rather than
/// having its second segment read as if it were a JWT payload. The payload
/// segment is then base64url-decoded (padding-free, the shape `MusicKit` JS
/// mints) and parsed as JSON, and the `storefront` claim is taken from it. The
/// report never echoes the token: the reasons are fixed phrases, like
/// [`crate::music_kit_auth::validate_user_token`]'s.
///
/// # Errors
///
/// Returns an [`AppleMusicError`] when the token is not a three-segment
/// base64url JWT, the payload is not valid base64url or valid JSON, or the
/// payload carries no non-blank `storefront` claim.
pub fn user_token_storefront(token: &str) -> Result<String, AppleMusicError> {
    if let Some(problem) = super::jwt_shape_problem(token) {
        return Err(AppleMusicError::new(format!(
            "the user token must be a three-segment base64url JWT, but {problem}"
        )));
    }
    // The shape check above guarantees a second segment; the fallback is
    // unreachable and exists only to avoid an `unwrap` in production code.
    let payload = token.split('.').nth(1).unwrap_or_default();
    let bytes = decode_base64url(payload)?;
    let payload: Payload = serde_json::from_slice(&bytes).map_err(|_| {
        AppleMusicError::new("the user token's payload is not the JSON object MusicKit mints")
    })?;
    let storefront = payload.storefront.unwrap_or_default();
    let trimmed = storefront.trim();
    if trimmed.is_empty() {
        return Err(AppleMusicError::new(NO_STOREFRONT_CLAIM));
    }
    Ok(trimmed.to_string())
}

/// The user-token payload claims the catalog queries read. Every other claim
/// (`iss`, `exp`, the capabilities) is ignored, so Apple may extend the
/// payload without breaking this decode.
#[derive(Deserialize)]
struct Payload {
    /// The user's storefront code, absent from a token minted without one.
    storefront: Option<String>,
}

/// Why the payload segment could not be base64url-decoded, as a fixed phrase
/// (never the token, which is a secret).
const PAYLOAD_UNREADABLE: &str =
    "the user token's payload segment is missing or is not base64url text";

/// Why the payload carries no usable storefront claim, as a fixed phrase.
const NO_STOREFRONT_CLAIM: &str = "the user token's payload carries no storefront claim, so the catalog cannot be searched: \
     sign in again to get a token that names your storefront";

/// Decodes one base64url segment into its bytes.
///
/// The segment is padding-free (the shape the JWT alphabet check admits), so
/// every character maps to six bits. A segment whose length leaves one
/// character over (a length of 1 modulo 4) has no byte for that character, and
/// a final 2- or 3-character group's unused low bits must be zero; both are
/// rejected rather than ignored, because a token with either defect is not the
/// canonical base64url `MusicKit` mints and would otherwise decode the same
/// payload from more than one text. A character outside the base64url alphabet
/// is a hard error rather than a zero: silently decoding a mangled payload
/// would send the catalog query to an arbitrary wrong storefront.
fn decode_base64url(segment: &str) -> Result<Vec<u8>, AppleMusicError> {
    let mut out = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for character in segment.chars() {
        let value = match character {
            'A'..='Z' => u32::from(character) - u32::from('A'),
            'a'..='z' => u32::from(character) - u32::from('a') + 26,
            '0'..='9' => u32::from(character) - u32::from('0') + 52,
            '-' => 62,
            '_' => 63,
            _ => return Err(AppleMusicError::new(PAYLOAD_UNREADABLE)),
        };
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    // Six left-over bits mean a one-character final group, which no base64url
    // encoding can produce. Two or four left-over bits are the spare bits of a
    // final 3- or 2-character group; canonical base64url requires them zero.
    if bits == 6 || (bits != 0 && buffer & ((1 << bits) - 1) != 0) {
        return Err(AppleMusicError::new(PAYLOAD_UNREADABLE));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error_of(token: &str) -> String {
        user_token_storefront(token).unwrap_err().to_string()
    }

    // `MusicKit`'s real payload shape: a JWT whose middle segment is the
    // base64url JSON `{"storefront":"us"}`. The code must decode it whatever
    // the other segments hold.
    #[test]
    fn reads_the_storefront_claim_from_a_three_segment_token() {
        // base64url of {"storefront":"us"} by the fixtures' encoder's rules.
        let token = "header.eyJzdG9yZWZyb250IjoidXMifQ.signature";
        assert_eq!(user_token_storefront(token).unwrap(), "us");
    }

    // A payload without the claim must fail with the claim's own message, not
    // a JSON error: the user can act on "sign in again", not on serde's text.
    #[test]
    fn reports_a_missing_storefront_claim() {
        // base64url of {"iss":"x"} — valid JSON, no storefront.
        let token = "header.eyJpc3MiOiJ4In0.signature";
        assert_eq!(error_of(token), NO_STOREFRONT_CLAIM);
    }

    // A blank claim cannot name a storefront; it fails like an absent one.
    #[test]
    fn reports_a_blank_storefront_claim() {
        // base64url of {"storefront":"  "}.
        let token = "header.eyJzdG9yZWZyb250IjoiICAifQ.signature";
        assert_eq!(error_of(token), NO_STOREFRONT_CLAIM);
    }

    // A payload that is not JSON must be reported as an unreadable payload,
    // not a panic or an empty-string success.
    #[test]
    fn reports_a_payload_that_is_not_json() {
        // base64url of the raw bytes "not json".
        let token = "header.bm90IGpzb24.signature";
        assert_eq!(
            error_of(token),
            "the user token's payload is not the JSON object MusicKit mints"
        );
    }

    // A segment with a character outside the base64url alphabet must fail the
    // shape check rather than silently decode to an arbitrary storefront.
    #[test]
    fn reports_a_payload_outside_the_base64url_alphabet() {
        let error = error_of("header.a+b/c.signature");
        assert!(error.contains("three-segment base64url JWT"), "got {error}");
    }

    // A token with no middle segment at all is not a JWT shape, so it must be
    // refused before the payload is read.
    #[test]
    fn reports_a_token_without_a_payload_segment() {
        let error = error_of("header");
        assert!(error.contains("three-segment base64url JWT"), "got {error}");
    }

    // Only an exact three-segment token is a JWT shape: a two-segment value
    // (whose second segment happens to decode as JSON) and an extended value
    // must both be refused, so a malformed token cannot reach the storefront
    // read at all.
    #[test]
    fn reports_a_token_with_the_wrong_number_of_segments() {
        for token in [
            "header.eyJzdG9yZWZyb250IjoidXMifQ",
            "header.eyJzdG9yZWZyb250IjoidXMifQ.signature.extra",
        ] {
            let error = error_of(token);
            assert!(
                error.contains("three-segment base64url JWT"),
                "{token:?} got {error}"
            );
        }
    }

    // A multi-byte UTF-8 payload must survive the six-bit reassembly: the
    // claim's storefront is `us` here, but the decode is byte-exact.
    #[test]
    fn decodes_multibyte_payload_bytes() {
        // base64url of {"storefront":"ü"} — two bytes for the character.
        let token = "header.eyJzdG9yZWZyb250Ijoiw7wifQ.signature";
        assert_eq!(user_token_storefront(token).unwrap(), "ü");
    }

    // A final one-character group has no byte to decode. Ignoring it would
    // make a valid token and the same token with one character appended read
    // identically, so the segment must be refused.
    #[test]
    fn reports_a_payload_with_a_one_character_final_group() {
        // base64url of {"storefront":"usab"} (a whole number of 3-byte
        // groups), plus a trailing `A` that decodes to no byte of its own.
        let token = "header.eyJzdG9yZWZyb250IjoidXNhYiJ9A.signature";
        assert_eq!(error_of(token), PAYLOAD_UNREADABLE);
    }

    // The spare bits of a final 2-or-3-character group must be zero: `IB`
    // decodes to a trailing space (which JSON would accept) while leaving the
    // last four bits non-zero, so a lax decoder would read the same payload.
    #[test]
    fn reports_a_payload_with_nonzero_trailing_bits() {
        let token = "header.eyJzdG9yZWZyb250IjoidXNhYiJ9IB.signature";
        assert_eq!(error_of(token), PAYLOAD_UNREADABLE);
    }
}
