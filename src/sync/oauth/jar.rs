//! JWT-secured authorization requests (RFC 9101): the authorization
//! request's parameters sent as one JWT the client signs, so the browser
//! (or anything between it and the server) can't read or change them
//! unnoticed. Used where the client signs with a private key
//! (`assertion::ClientKey`, the same as its token requests' assertions)
//! and the server lists that key's algorithm, or requires signed requests.
use super::*;

/// The request object's media type (§10.8, its `typ` without
/// `application/`).
pub(super) const TYPE: &str = "oauth-authz-req+jwt";
/// How long a request object is good for: one sign-in's time in the
/// browser.
const LIFETIME: i64 = 600;
/// What OpenID Connect still wants beside the request object (Core §6.1);
/// the server reads only the object's (RFC 9101 §5).
const REPEATED: [&str; 2] = ["response_type", "scope"];

/// The signed request object for `params`, where the request is to be
/// signed: the client's key is one the server's algorithms list, or the
/// server requires signing (and lists none, or that one). A server that
/// requires signing gets no unsigned request.
pub(super) fn request_object(
    metadata: &Metadata,
    params: &[(&str, &str)],
    client: &TokenClient<'_>,
) -> Result<Option<String>> {
    let key = match assertion::Credential::of(client.secret) {
        assertion::Credential::Key => Some(assertion::ClientKey::parse(client.secret)?),
        _ => None,
    };
    let algs = &metadata.request_object_algs;
    let Some(key) = key.filter(|k| {
        algs.iter().any(|a| a == k.alg()) || (metadata.require_signed_request && algs.is_empty())
    }) else {
        ensure!(
            !metadata.require_signed_request,
            t!("sync-oauth-signed-request-needs-key")
        );
        return Ok(None);
    };
    let now = chrono::Utc::now().timestamp();
    let mut claims = serde_json::Map::new();
    for (name, value) in params {
        // §4: a number is a JSON number.
        let value = match (*name, value.parse::<u32>()) {
            ("max_age", Ok(seconds)) => seconds.into(),
            _ => serde_json::Value::from(*value),
        };
        claims.insert((*name).to_owned(), value);
    }
    // §4: issued by the client, for the server (its issuer identifier).
    let audience = metadata
        .issuer
        .as_deref()
        .unwrap_or(&metadata.authorization);
    for (name, value) in [
        ("iss", serde_json::Value::from(client.id)),
        ("client_id", client.id.into()),
        ("aud", audience.into()),
        ("jti", jose::token_id().into()),
        ("iat", now.into()),
        ("nbf", now.into()),
        ("exp", (now + LIFETIME).into()),
    ] {
        claims.insert(name.to_owned(), value);
    }
    key.sign(TYPE, &serde_json::Value::Object(claims)).map(Some)
}

/// The parameters sent in the address beside a request object.
pub(super) fn repeated<'a>(
    params: &'a [(&'a str, &'a str)],
) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
    params
        .iter()
        .copied()
        .filter(|(name, _)| REPEATED.contains(name))
}
