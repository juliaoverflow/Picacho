//! OAuth 2.0 Token Exchange (RFC 8693): a CalDAV or CardDAV server whose
//! authorization server is the identity provider an organization account
//! signs in with gets its tokens from that account's access token, with
//! no second sign-in in the browser. The account's own client asks, as it
//! asks for renewals; the server's tokens are kept as a browser sign-in's
//! are (`dav::DavTokens`), naming the account they came from, and asked
//! for again with its token once they expire and no refresh token renews
//! them.
use super::*;

pub const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:token-exchange";
/// §3: an access token, as given and as asked for.
const ACCESS_TOKEN: &str = "urn:ietf:params:oauth:token-type:access_token";
/// §3: a JWT, which servers that issue JWT access tokens may name instead.
const JWT: &str = "urn:ietf:params:oauth:token-type:jwt";

/// A signed-in account's access token, offered in exchange, and the
/// client it was issued to.
#[derive(Clone)]
pub struct Subject {
    /// The account's id.
    pub account: String,
    pub access_token: String,
    pub client_id: String,
    /// The client's secret or key, where it has one.
    pub client_secret: String,
    /// The issuer the account signs in with, as the account has it.
    pub issuer: String,
}
impl std::fmt::Debug for Subject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subject")
            .field("account", &self.account)
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

/// Whether two issuer identifiers name the same server; one written with
/// a trailing slash and one without are the same to people who type them.
pub fn same_issuer(a: &str, b: &str) -> bool {
    a.trim().trim_end_matches('/') == b.trim().trim_end_matches('/')
}

/// Asks `token_endpoint`, `issuer`'s, for an access token for `resource` (RFC 8707,
/// where known) and `scope`, in exchange for `subject`'s (§2.1). Only an
/// access token is taken back (§2.2.1 `issued_token_type`), and only one
/// sent as Bearer: the request has no DPoP key to bind one to.
pub(super) fn exchange_for(
    token_endpoint: &str,
    issuer: &str,
    (auth, keys): (ClientAuth, &mtls::KeyMethods),
    subject: &Subject,
    resource: Option<&str>,
    scope: &str,
) -> Result<Secret> {
    ensure!(
        url::Url::parse(token_endpoint).is_ok_and(|u| u.scheme() == "https" || cfg!(test)),
        t!("sync-oauth-tokens-are-only-given-up-over")
    );
    let mut fields = vec![
        ("grant_type", GRANT_TYPE),
        ("subject_token", subject.access_token.as_str()),
        ("subject_token_type", ACCESS_TOKEN),
        ("requested_token_type", ACCESS_TOKEN),
    ];
    if let Some(resource) = resource.filter(|r| !r.is_empty()) {
        fields.push(("resource", resource));
    }
    if !scope.is_empty() {
        fields.push(("scope", scope));
    }
    let client = TokenClient {
        id: &subject.client_id,
        secret: &subject.client_secret,
        auth,
        issuer,
        keys,
        dpop: None,
    };
    let answer = ask_token(token_endpoint, &fields, &client)?;
    if !answer.status.is_success() {
        return Err(refusal(&answer));
    }
    let kind = answer.value["issued_token_type"]
        .as_str()
        .unwrap_or_default();
    ensure!(
        kind == ACCESS_TOKEN || kind == JWT,
        t!("sync-oauth-exchange-not-an-access-token")
    );
    let (secret, _) = issued(answer, &client)?;
    Ok(secret)
}
