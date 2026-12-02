//! VAPID (RFC 8292): a push sender that registered its key with the
//! subscription signs each push, and the relay delivers only pushes signed
//! with that key. JMAP servers advertise theirs (RFC 9749); the app hands
//! it to the relay with the registration, sealed into the endpoint.
//!
//! The token is a JWT (RFC 7519) signed with ES256 (ECDSA P-256, SHA-256);
//! its audience must be this relay's origin and it must expire within a
//! day (RFC 8292 §2).
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};

use crate::seal::VAPID_KEY_LEN;

/// The longest Authorization header looked at.
const MAX_HEADER: usize = 2048;
/// RFC 8292 §2: no more than 24 hours ahead.
const MAX_LIFETIME: u64 = 24 * 3600;
/// Clocks that disagree a little.
const SKEW: u64 = 300;

/// Why a push's VAPID was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No usable Authorization (401).
    Missing,
    /// Signed, but not by the registered key, or not validly (403).
    Forbidden(&'static str),
}

/// A sender's public key as the app sends it (base64url, uncompressed
/// point), checked to be on the curve.
pub fn parse_key(text: &str) -> Option<[u8; VAPID_KEY_LEN]> {
    let text = text.trim().trim_end_matches('=');
    if text.len() > 128 {
        return None;
    }
    let bytes = B64.decode(text).ok()?;
    let key: [u8; VAPID_KEY_LEN] = bytes.try_into().ok()?;
    (key[0] == 4 && VerifyingKey::from_sec1_bytes(&key).is_ok()).then_some(key)
}

/// The JWT and the key a push's Authorization (and, for the scheme before
/// RFC 8292, Crypto-Key) header carries: `vapid t=<jwt>, k=<key>` (RFC 8292
/// §3), or `WebPush <jwt>` with `Crypto-Key: p256ecdsa=<key>`.
fn credentials<'a>(
    authorization: Option<&'a str>,
    crypto_key: Option<&'a str>,
) -> Option<(&'a str, &'a str)> {
    let authorization = authorization?.trim();
    if authorization.len() > MAX_HEADER {
        return None;
    }
    let (scheme, rest) = authorization.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("vapid") {
        let (mut t, mut k) = (None, None);
        for part in rest.split(',') {
            let (name, value) = part.trim().split_once('=')?;
            let value = value.trim().trim_matches('"');
            match name.trim().to_ascii_lowercase().as_str() {
                "t" => t = Some(value),
                "k" => k = Some(value),
                _ => {}
            }
        }
        return Some((t?, k?));
    }
    if scheme.eq_ignore_ascii_case("webpush") {
        let crypto_key = crypto_key?;
        if crypto_key.len() > MAX_HEADER {
            return None;
        }
        let key = crypto_key
            .split([';', ','])
            .find_map(|p| p.trim().strip_prefix("p256ecdsa="))?
            .trim_matches('"');
        return Some((rest.trim(), key));
    }
    None
}

/// Checks a push's VAPID against the registered `key`: signed by it, for
/// `audience` (this relay's origin), not expired and not lasting more than
/// a day. `now` is in Unix seconds.
pub fn verify(
    authorization: Option<&str>,
    crypto_key: Option<&str>,
    key: &[u8; VAPID_KEY_LEN],
    audience: &str,
    now: u64,
) -> Result<(), Refusal> {
    let (jwt, given) = credentials(authorization, crypto_key).ok_or(Refusal::Missing)?;
    if parse_key(given).as_ref() != Some(key) {
        return Err(Refusal::Forbidden(
            "signed with another key than the subscription's",
        ));
    }
    let mut parts = jwt.split('.');
    let (Some(header), Some(claims), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Refusal::Forbidden("the token is malformed"));
    };
    let decode = |part: &str| B64.decode(part.trim_end_matches('=')).ok();
    let header: serde_json::Value = decode(header)
        .and_then(|h| serde_json::from_slice(&h).ok())
        .ok_or(Refusal::Forbidden("the token is malformed"))?;
    if header["alg"] != "ES256" {
        return Err(Refusal::Forbidden("the token isn't signed with ES256"));
    }
    let signature = decode(signature)
        .and_then(|s| Signature::from_slice(&s).ok())
        .ok_or(Refusal::Forbidden("the signature is malformed"))?;
    let verifying = VerifyingKey::from_sec1_bytes(key)
        .map_err(|_| Refusal::Forbidden("the subscription's key is unusable"))?;
    let signed = &jwt[..jwt.rfind('.').unwrap_or(0)];
    verifying
        .verify(signed.as_bytes(), &signature)
        .map_err(|_| Refusal::Forbidden("the signature doesn't verify"))?;
    let claims: serde_json::Value = decode(claims)
        .and_then(|c| serde_json::from_slice(&c).ok())
        .ok_or(Refusal::Forbidden("the token is malformed"))?;
    if claims["aud"].as_str().map(|a| a.trim_end_matches('/')) != Some(audience) {
        return Err(Refusal::Forbidden("the token is for another push service"));
    }
    let exp = claims["exp"]
        .as_u64()
        .ok_or(Refusal::Forbidden("the token has no expiry"))?;
    if exp + SKEW <= now {
        return Err(Refusal::Forbidden("the token expired"));
    }
    if exp > now + MAX_LIFETIME + SKEW {
        return Err(Refusal::Forbidden("the token lasts more than a day"));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use p256::ecdsa::SigningKey;
    use p256::ecdsa::signature::Signer;

    pub(crate) fn sender() -> (SigningKey, [u8; VAPID_KEY_LEN]) {
        let signing = SigningKey::from_slice(&[0x42; 32]).unwrap();
        let point = signing.verifying_key().to_encoded_point(false);
        (signing, point.as_bytes().try_into().unwrap())
    }

    pub(crate) fn token(signing: &SigningKey, claims: serde_json::Value) -> String {
        let header = B64.encode(br#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = B64.encode(claims.to_string());
        let signed = format!("{header}.{claims}");
        let signature: Signature = signing.sign(signed.as_bytes());
        format!("{signed}.{}", B64.encode(signature.to_bytes()))
    }

    const AUD: &str = "https://push.example";
    const NOW: u64 = 1_800_000_000;

    #[test]
    fn signed_pushes_are_let_through() {
        let (signing, key) = sender();
        let jwt = token(
            &signing,
            serde_json::json!({"aud": AUD, "exp": NOW + 3600, "sub": "mailto:ops@example.com"}),
        );
        let k = B64.encode(key);
        let header = format!("vapid t={jwt}, k={k}");
        assert_eq!(verify(Some(&header), None, &key, AUD, NOW), Ok(()));
        // The scheme before RFC 8292.
        let legacy = format!("WebPush {jwt}");
        let crypto = format!("dh=abc; p256ecdsa={k}");
        assert_eq!(verify(Some(&legacy), Some(&crypto), &key, AUD, NOW), Ok(()));
        assert_eq!(parse_key(&k), Some(key));
    }

    #[test]
    fn everything_else_is_refused() {
        let (signing, key) = sender();
        let k = B64.encode(key);
        let check = |claims: serde_json::Value| {
            let jwt = token(&signing, claims);
            verify(Some(&format!("vapid t={jwt}, k={k}")), None, &key, AUD, NOW)
        };
        assert!(matches!(
            check(serde_json::json!({"aud": "https://other.example", "exp": NOW + 60})),
            Err(Refusal::Forbidden(_))
        ));
        assert!(matches!(
            check(serde_json::json!({"aud": AUD, "exp": NOW - 3600})),
            Err(Refusal::Forbidden(_))
        ));
        assert!(matches!(
            check(serde_json::json!({"aud": AUD, "exp": NOW + 3 * 86400})),
            Err(Refusal::Forbidden(_))
        ));
        assert!(matches!(
            check(serde_json::json!({"aud": AUD})),
            Err(Refusal::Forbidden(_))
        ));
        assert_eq!(verify(None, None, &key, AUD, NOW), Err(Refusal::Missing));
        assert_eq!(
            verify(Some("Bearer abc"), None, &key, AUD, NOW),
            Err(Refusal::Missing)
        );
        // Signed by another key than the registered one.
        let other = SigningKey::from_slice(&[0x43; 32]).unwrap();
        let other_key: [u8; VAPID_KEY_LEN] = other
            .verifying_key()
            .to_encoded_point(false)
            .as_bytes()
            .try_into()
            .unwrap();
        let jwt = token(&other, serde_json::json!({"aud": AUD, "exp": NOW + 60}));
        let header = format!("vapid t={jwt}, k={}", B64.encode(other_key));
        assert!(matches!(
            verify(Some(&header), None, &key, AUD, NOW),
            Err(Refusal::Forbidden(_))
        ));
        // The registered key named, but another key signed.
        let header = format!("vapid t={jwt}, k={k}");
        assert!(matches!(
            verify(Some(&header), None, &key, AUD, NOW),
            Err(Refusal::Forbidden(_))
        ));
        // A tampered token.
        let jwt = token(&signing, serde_json::json!({"aud": AUD, "exp": NOW + 60}));
        let tampered = jwt.replacen('.', ".e", 1);
        let header = format!("vapid t={tampered}, k={k}");
        assert!(matches!(
            verify(Some(&header), None, &key, AUD, NOW),
            Err(Refusal::Forbidden(_))
        ));
        assert_eq!(parse_key("AAAA"), None);
        let mut off_curve = key;
        off_curve[40] ^= 1;
        assert_eq!(parse_key(&B64.encode(off_curve)), None);
    }
}
