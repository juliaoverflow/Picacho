//! Signing in to a CalDAV or CardDAV server of its own (not a mail
//! account's) with OAuth 2.0 in the browser, and sending its access token
//! as a Bearer token (RFC 6750 §2.1, `dav::Client::with_token`).
//!
//! The server names its authorization server as OAuth 2.0 Protected
//! Resource Metadata says (RFC 9728): in the `resource_metadata` of the
//! Bearer challenge it answers a request without a token with (§5.1), or
//! at `/.well-known/oauth-protected-resource` (§3.1). A server that names
//! none is taken to be its own authorization server, with RFC 8414
//! metadata at its origin. Picacho signs in as a native public client
//! with PKCE (RFC 8252, RFC 7636), registered with the authorization
//! server for the sign-in where it allows that (RFC 7591), or as the
//! client id given. The authorization request is pushed first where the
//! server takes that (RFC 9126), and the tokens are bound to a key of the
//! sign-in's own where it takes DPoP (RFC 9449). The tokens are kept in
//! the keychain with what renews them (`DavTokens`), never in the database.
use super::*;

/// The most authorization servers a resource's metadata is read for.
const MAX_ISSUERS: usize = 8;
/// The most scopes read of those the resource lists: a JMAP server may
/// name one for each of its capabilities.
const MAX_SCOPES: usize = 32;
/// The longest scope asked for.
const MAX_SCOPE_LEN: usize = 256;
/// The longest token kept: access and refresh tokens are a few kilobytes
/// at most (JWTs included).
const MAX_TOKEN_LEN: usize = 16 * 1024;
/// Renewed this long before it expires.
const RENEW_BEFORE: i64 = 120;

/// What a DAV server's sign-in keeps, as JSON in the keychain: its tokens,
/// and where and as whom they are renewed and given up.
#[derive(Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DavTokens {
    pub access_token: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub refresh_token: String,
    /// When the access token expires (Unix seconds).
    #[serde(default)]
    pub expires_at: i64,
    /// The authorization server's token endpoint, from its metadata.
    pub token_endpoint: String,
    /// Where tokens are given up (RFC 7009), where it has that.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub revocation_endpoint: String,
    /// The client the authorization server knows Picacho by.
    pub client_id: String,
    /// The resource the tokens are for (RFC 8707 `resource`), where the
    /// server named itself so (RFC 9728); asked again with each renewal.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub resource: String,
    /// The DPoP key the tokens are bound to (`DpopKey::to_text`), and
    /// whether the access token is (RFC 9449).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dpop_key: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dpop: bool,
    /// The access token is bound to the certificate the account it was
    /// exchanged for signs in with (RFC 8705 §3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub certificate_bound: bool,
    /// The account whose access token these were exchanged for (RFC 8693,
    /// `token_exchange`), and the scope asked for: exchanged again with
    /// its token where no refresh token renews them.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub exchanged_from: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub scope: String,
}

impl std::fmt::Debug for DavTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DavTokens")
            .field("expires_at", &self.expires_at)
            .field("token_endpoint", &self.token_endpoint)
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

impl DavTokens {
    /// Read back from the keychain's text; `None` for anything else (a
    /// password kept before the server signed in with OAuth).
    pub fn parse(text: &str) -> Option<Self> {
        let tokens: Self = serde_json::from_str(text).ok()?;
        (!tokens.access_token.is_empty() && endpoint_ok(&tokens.token_endpoint)).then_some(tokens)
    }
    pub fn to_text(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }
    /// Whether the access token expires within `RENEW_BEFORE` of `now`.
    pub fn expiring(&self, now: i64) -> bool {
        self.expires_at <= now + RENEW_BEFORE
    }
    /// Makes the access token's DPoP key known to the clients it's used
    /// with (`dav::Client::with_token`), where it's bound to one, and whose
    /// sign-in the token is, for a server that wants another (RFC 9470).
    pub fn bind(&self) {
        step_up::used(
            &self.access_token,
            step_up::Holder::dav(&self.token_endpoint),
        );
        if self.dpop {
            dpop::remember(&self.access_token, &self.dpop_key);
        }
    }
}

impl DavTokens {
    /// `bind`, with the client secret of the account the tokens were
    /// exchanged for: its certificate, where the access token is bound to
    /// one, goes with it.
    pub fn bind_as(&self, client_secret: &str) -> Result<()> {
        if self.certificate_bound {
            mtls::remember(&self.access_token, client_secret)?;
        }
        self.bind();
        Ok(())
    }
}

/// Where a DAV server signs in, as found (`find_sign_in`).
#[derive(Clone, Debug, PartialEq)]
pub struct DavSignIn {
    pub metadata: Metadata,
    /// The scopes the resource asks for (RFC 9728 `scopes_supported`).
    pub scopes: Vec<String>,
    /// The resource identifier, where the server gave its metadata.
    pub resource: Option<String>,
}

/// An authorization server's endpoints must be https (tests: http).
fn endpoint_ok(endpoint: &str) -> bool {
    url::Url::parse(endpoint).is_ok_and(|u| u.scheme() == "https" || cfg!(test))
}

/// Whether `resource` (a protected resource's identifier) names the server
/// at `asked`: the same origin, and a path `asked` is at or under (RFC 9728
/// §3.3, §7.3: metadata naming another resource isn't used).
fn names_resource(resource: &str, asked: &url::Url) -> bool {
    let Ok(resource) = url::Url::parse(resource) else {
        return false;
    };
    if resource.origin() != asked.origin()
        || resource.query().is_some()
        || resource.fragment().is_some()
    {
        return false;
    }
    let base = resource.path().trim_end_matches('/');
    let path = asked.path();
    base.is_empty()
        || path.trim_end_matches('/') == base
        || path
            .strip_prefix(base)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Reads a protected resource's metadata document (RFC 9728 §2) from
/// `at`: the resource it names, if that's the server at `asked`, its
/// authorization servers (https) and scopes.
fn resource_metadata(
    http: &reqwest::blocking::Client,
    at: &url::Url,
    asked: &url::Url,
) -> Result<(String, Vec<String>, Vec<String>)> {
    ensure!(
        at.scheme() == "https" || cfg!(test),
        t!("sync-oauth-dav-the-servers-sign-in-settings-must-be-https")
    );
    let v = http
        .get(at.clone())
        .header("Accept", "application/json")
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(anyhow::Error::from)
        .and_then(bounded_json)?;
    let resource = v["resource"].as_str().unwrap_or_default().to_owned();
    ensure!(
        names_resource(&resource, asked),
        t!("sync-oauth-dav-the-servers-sign-in-settings-are-for-another")
    );
    // §2: a resource that takes tokens only elsewhere than the header
    // can't be signed in to as DAV requests are.
    if let Some(methods) = v["bearer_methods_supported"].as_array() {
        ensure!(
            methods.is_empty() || methods.iter().any(|m| m.as_str() == Some("header")),
            t!("sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends")
        );
    }
    let issuers = v["authorization_servers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str())
        .filter(|s| endpoint_ok(s))
        .take(MAX_ISSUERS)
        .map(str::to_owned)
        .collect();
    let scopes = v["scopes_supported"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str())
        .filter(|s| scope_ok(s))
        .take(MAX_SCOPES)
        .map(str::to_owned)
        .collect();
    Ok((resource, issuers, scopes))
}

/// A scope token as RFC 6749 §3.3 allows (visible ASCII but `"` and `\`),
/// of a sensible length.
fn scope_ok(scope: &str) -> bool {
    !scope.is_empty()
        && scope.len() <= MAX_SCOPE_LEN
        && scope
            .bytes()
            .all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\')
}

/// The `resource_metadata` a Bearer challenge names (RFC 9728 §5.1).
pub(super) fn challenge_metadata(response: &reqwest::blocking::Response) -> Option<url::Url> {
    response
        .headers()
        .get_all(reqwest::header::WWW_AUTHENTICATE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(crate::sync::dav::bearer_challenges)
        .find_map(|params| {
            params
                .into_iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("resource_metadata"))
                .and_then(|(_, v)| url::Url::parse(&v).ok())
        })
}

/// RFC 9728 §3.1's well-known address for the resource at `asked`: its
/// path after the well-known part.
pub(super) fn well_known(asked: &url::Url) -> Vec<url::Url> {
    let origin = asked.origin().ascii_serialization();
    let path = asked.path().trim_end_matches('/');
    let mut out = Vec::new();
    if !path.is_empty() {
        out.extend(
            url::Url::parse(&format!(
                "{origin}/.well-known/oauth-protected-resource{path}"
            ))
            .ok(),
        );
    }
    out.extend(url::Url::parse(&format!("{origin}/.well-known/oauth-protected-resource")).ok());
    out
}

/// Where the server at `asked` signs in: at the first authorization server
/// whose own metadata reads, of those its protected resource metadata names
/// (looked for at `places`, in order). Else the last thing wrong with them.
pub(super) fn named_sign_in(
    http: &reqwest::blocking::Client,
    places: &[url::Url],
    asked: &url::Url,
) -> std::result::Result<DavSignIn, Option<anyhow::Error>> {
    let mut last = None;
    for at in places {
        match resource_metadata(http, at, asked) {
            Ok((resource, issuers, scopes)) => {
                for issuer in issuers {
                    match sso_metadata(&issuer) {
                        Ok(metadata) => {
                            return Ok(DavSignIn {
                                metadata,
                                scopes,
                                resource: Some(resource),
                            });
                        }
                        Err(e) => last = Some(e),
                    }
                }
            }
            Err(e) => last = Some(e),
        }
    }
    Err(last)
}

/// Finds where the DAV server `given` (an address as typed, `service`
/// `caldav` or `carddav`) signs in: its protected resource metadata and
/// authorization server, else its own RFC 8414 metadata.
pub fn find_sign_in(given: &str, service: &str, tls: crate::sync::trust::Tls) -> Result<DavSignIn> {
    let start = crate::sync::dav::start_url(given, service)?;
    let http = crate::sync::trust::http_client(tls)
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(Duration::from_secs(20))
        .redirect(same_origin_redirects())
        .https_only(!cfg!(test))
        .build()?;
    // §5.1: asked without a token, the server says where its metadata is.
    let mut asked = start.clone();
    let mut places = Vec::new();
    if let Ok(response) = http
        .request(reqwest::Method::from_bytes(b"PROPFIND")?, start.clone())
        .header("Depth", "0")
        .send()
    {
        // The address the server answered at, after its redirects.
        asked = response.url().clone();
        if response.status() == reqwest::StatusCode::UNAUTHORIZED
            && let Some(at) = challenge_metadata(&response)
        {
            places.push(at);
        }
    }
    places.extend(well_known(&asked));
    let last = match named_sign_in(&http, &places, &asked) {
        Ok(found) => return Ok(found),
        Err(last) => last,
    };
    // The server as its own authorization server.
    let host = asked.host_str().unwrap_or_default();
    match jmap_metadata(host, asked.port_or_known_default().unwrap_or(443)) {
        Ok(metadata) => Ok(DavSignIn {
            metadata,
            scopes: Vec::new(),
            resource: None,
        }),
        Err(e) => Err(last.map_or(e, |l| {
            l.context(t!(
                "sync-oauth-dav-doesnt-offer-browser-sign-in",
                host = host
            ))
        })),
    }
}

/// What to ask for: the resource's scopes, and a refresh token
/// (`offline_access`) where the authorization server lists it.
fn dav_scopes(found: &DavSignIn) -> String {
    let mut scopes: Vec<&str> = found.scopes.iter().map(String::as_str).collect();
    if found.metadata.scopes.iter().any(|s| s == "offline_access")
        && !scopes.contains(&"offline_access")
    {
        scopes.push("offline_access");
    }
    scopes.join(" ")
}

/// Signs in to the DAV server `given` in the browser and returns its
/// tokens. `client_id`: the client the authorization server knows Picacho
/// by; empty to register for the sign-in (RFC 7591). `user`: a hint for
/// the sign-in page, where given. `subjects` gives the signed-in accounts'
/// tokens from an issuer: where the server's authorization server is one
/// of theirs and exchanges tokens, one of them is exchanged instead
/// (RFC 8693), and the browser opens only if none is taken. Not where the
/// server wants a more recent or stronger sign-in (RFC 9470): an exchanged
/// token stands for the account's.
pub fn sign_in(
    given: &str,
    service: &str,
    tls: crate::sync::trust::Tls,
    client_id: &str,
    user: &str,
    subjects: &dyn Fn(&str) -> Vec<token_exchange::Subject>,
    cancel: Arc<AtomicBool>,
) -> Result<DavTokens> {
    let found = find_sign_in(given, service, tls)?;
    let metadata = &found.metadata;
    let holder = step_up::Holder::dav(&metadata.token);
    let step_up = step_up::wanted(&holder);
    if step_up.is_none()
        && let Some(tokens) = exchanged(&found, subjects)
    {
        return Ok(tokens);
    }
    let kept = metadata
        .registration
        .as_deref()
        .filter(|_| client_id.is_empty())
        .and_then(Registration::load);
    let mut browser = Browser::on_port("127.0.0.1", "/callback", kept.and_then(|k| k.port()))?;
    browser.issuer = metadata.issuer.clone();
    let client_id = if !client_id.trim().is_empty() {
        client_id.trim().to_owned()
    } else if let Some(endpoint) = &metadata.registration {
        registered(endpoint, &browser.redirect)?
    } else {
        bail!(t!("sync-oauth-dav-doesnt-let-apps-register"));
    };
    let scope = dav_scopes(&found);
    let dpop = if dpop::offered(&metadata.dpop_algs) {
        Some(dpop::DpopKey::generate()?)
    } else {
        None
    };
    let jkt = dpop.as_ref().map(|k| k.thumbprint()).transpose()?;
    let mut params = vec![
        ("redirect_uri", browser.redirect.as_str()),
        ("response_type", "code"),
        ("state", &browser.state),
        ("code_challenge", &browser.challenge),
        ("code_challenge_method", "S256"),
    ];
    if !scope.is_empty() {
        params.push(("scope", &scope));
    }
    if let Some(resource) = &found.resource {
        params.push(("resource", resource));
    }
    if !user.trim().is_empty() {
        params.push(("login_hint", user.trim()));
    }
    if let Some(jkt) = &jkt {
        params.push(("dpop_jkt", jkt));
    }
    params.extend(step_up.iter().flat_map(|wanted| wanted.params()));
    let client = TokenClient {
        id: &client_id,
        secret: "",
        auth: metadata.client_auth,
        issuer: metadata.issuer.as_deref().unwrap_or_default(),
        keys: &metadata.keys,
        dpop: dpop.as_ref(),
    };
    let url = authorization_url(metadata, &params, &client)?;
    let code = zeroize::Zeroizing::new(step_up::answered(&holder, browser.code(&url, &cancel))?);
    let mut fields = vec![
        ("code", code.as_str()),
        ("redirect_uri", browser.redirect.as_str()),
        ("grant_type", "authorization_code"),
        ("code_verifier", browser.verifier.as_str()),
    ];
    if let Some(resource) = &found.resource {
        fields.push(("resource", resource));
    }
    let (secret, _) = exchange(&metadata.token, &fields, &client)?;
    let tokens = DavTokens {
        dpop: secret.dpop,
        dpop_key: dpop
            .as_ref()
            .map(|k| k.to_text())
            .transpose()?
            .unwrap_or_default(),
        access_token: secret.access_token,
        refresh_token: secret.refresh_token,
        expires_at: secret.expires_at,
        token_endpoint: metadata.token.clone(),
        revocation_endpoint: metadata.revocation.clone().unwrap_or_default(),
        client_id,
        resource: found.resource.clone().unwrap_or_default(),
        ..Default::default()
    };
    check_lengths(&tokens)?;
    step_up::signed_in(&tokens.access_token, holder, step_up);
    tokens.bind();
    Ok(tokens)
}

/// Tokens for the server `found` describes, exchanged for the first of
/// `subjects`' its authorization server takes; `None` where it doesn't
/// exchange tokens or takes none of them.
pub(super) fn exchanged(
    found: &DavSignIn,
    subjects: &dyn Fn(&str) -> Vec<token_exchange::Subject>,
) -> Option<DavTokens> {
    let metadata = &found.metadata;
    let issuer = metadata
        .issuer
        .as_deref()
        .filter(|_| metadata.token_exchange)?;
    let scope = dav_scopes(found);
    subjects(issuer).into_iter().find_map(|subject| {
        let secret = token_exchange::exchange_for(
            &metadata.token,
            issuer,
            (metadata.client_auth, &metadata.keys),
            &subject,
            found.resource.as_deref(),
            &scope,
        )
        .ok()?;
        let tokens = DavTokens {
            access_token: secret.access_token,
            certificate_bound: secret.certificate_bound,
            refresh_token: secret.refresh_token,
            expires_at: secret.expires_at,
            token_endpoint: metadata.token.clone(),
            revocation_endpoint: metadata.revocation.clone().unwrap_or_default(),
            client_id: subject.client_id,
            resource: found.resource.clone().unwrap_or_default(),
            exchanged_from: subject.account,
            scope: scope.clone(),
            ..Default::default()
        };
        check_lengths(&tokens).ok()?;
        tokens.bind_as(&subject.client_secret).ok()?;
        Some(tokens)
    })
}

/// Renews tokens exchanged for an account's (`exchanged`) where they
/// expire soon and no refresh token renews them: exchanged again for
/// `subject`'s token, the account's as it is now. Returns whether they
/// changed.
pub fn renew_exchanged(tokens: &mut DavTokens, subject: &token_exchange::Subject) -> Result<bool> {
    if !tokens.expiring(chrono::Utc::now().timestamp()) {
        return Ok(false);
    }
    // Only a client with a key needs them; found again from the account's.
    let (issuer, keys) = match assertion::Credential::of(&subject.client_secret) {
        assertion::Credential::Key => {
            let metadata = sso_metadata(&subject.issuer)?;
            (metadata.issuer, metadata.keys)
        }
        _ => Default::default(),
    };
    let secret = token_exchange::exchange_for(
        &tokens.token_endpoint,
        issuer.as_deref().unwrap_or_default(),
        (ClientAuth::Basic, &keys),
        subject,
        Some(tokens.resource.as_str()),
        &tokens.scope,
    )?;
    let renewed = DavTokens {
        access_token: secret.access_token,
        expires_at: secret.expires_at,
        refresh_token: secret.refresh_token,
        dpop: false,
        certificate_bound: secret.certificate_bound,
        ..tokens.clone()
    };
    check_lengths(&renewed)?;
    *tokens = renewed;
    Ok(true)
}

/// Tokens far longer than any issued aren't kept (the keychain holds
/// them, and every request sends one).
fn check_lengths(tokens: &DavTokens) -> Result<()> {
    ensure!(
        tokens.access_token.len() <= MAX_TOKEN_LEN
            && tokens.refresh_token.len() <= MAX_TOKEN_LEN
            && tokens.access_token.bytes().all(|b| b.is_ascii_graphic()),
        t!("sync-oauth-provider-did-not-return-an-access")
    );
    Ok(())
}

/// Renews `tokens` where the access token expires soon (`RENEW_BEFORE`),
/// with the refresh token, at the endpoint it was issued by. Returns
/// whether they changed, to be kept again. Without a refresh token, or one
/// the server no longer takes, the server is to be signed in to again
/// (`AccessFailure::Authentication`).
pub fn renew(tokens: &mut DavTokens) -> Result<bool> {
    if !tokens.expiring(chrono::Utc::now().timestamp()) {
        return Ok(false);
    }
    if tokens.refresh_token.is_empty() {
        return Err(
            anyhow::anyhow!(t!("sync-oauth-dav-sign-in-to-the-server-again"))
                .context(crate::manage::status::AccessFailure::Authentication),
        );
    }
    ensure!(
        endpoint_ok(&tokens.token_endpoint),
        t!("sync-oauth-tokens-are-only-given-up-over")
    );
    let mut fields = vec![
        ("refresh_token", tokens.refresh_token.as_str()),
        ("grant_type", "refresh_token"),
    ];
    if !tokens.resource.is_empty() {
        fields.push(("resource", tokens.resource.as_str()));
    }
    let dpop = dpop::DpopKey::from_text(&tokens.dpop_key);
    let client = TokenClient {
        id: &tokens.client_id,
        secret: "",
        auth: ClientAuth::Basic,
        issuer: "",
        keys: &mtls::UNKNOWN,
        dpop: dpop.as_ref(),
    };
    let (next, _) = exchange(&tokens.token_endpoint, &fields, &client)?;
    let mut renewed = DavTokens {
        access_token: next.access_token,
        expires_at: next.expires_at,
        dpop: next.dpop,
        certificate_bound: next.certificate_bound,
        ..tokens.clone()
    };
    // RFC 6749 §6: a new refresh token replaces the old; else it stays.
    if !next.refresh_token.is_empty() {
        renewed.refresh_token = next.refresh_token;
    }
    check_lengths(&renewed)?;
    step_up::renewed(&tokens.access_token, &renewed.access_token);
    renewed.bind();
    *tokens = renewed;
    Ok(true)
}

/// Gives up the tokens (RFC 7009) where the authorization server can,
/// once the server is disconnected. Best effort.
#[cfg_attr(test, allow(dead_code))]
pub fn give_up(tokens: &DavTokens) -> Result<()> {
    if tokens.revocation_endpoint.is_empty() {
        return Ok(());
    }
    revoke(
        &Revocation {
            endpoint: tokens.revocation_endpoint.clone(),
            ..Default::default()
        },
        &tokens.client_id,
        &Secret {
            access_token: tokens.access_token.clone(),
            refresh_token: tokens.refresh_token.clone(),
            ..Default::default()
        },
    )
}

/// Tests that sign in through `TEST_BROWSER` take turns: it's one for all.
#[cfg(test)]
pub(crate) static BROWSER_TURN: Mutex<()> = Mutex::new(());

/// Plays the person in the browser in tests: approves the sign-in where
/// Picacho asked for what the server wants (its scope, a refresh token,
/// the resource, PKCE), else declines it.
#[cfg(test)]
pub(crate) fn approve(url: url::Url) {
    let params: std::collections::HashMap<String, String> =
        url.query_pairs().into_owned().collect();
    let asked_right = params.get("client_id").map(String::as_str) == Some("dav-client")
        && params.get("scope").map(String::as_str) == Some("calendars offline_access")
        && params.get("resource").is_some_and(|r| r.ends_with("/dav"))
        && params.get("code_challenge_method").map(String::as_str) == Some("S256")
        && params.get("login_hint").map(String::as_str) == Some("ana");
    let mut back = url::Url::parse(&params["redirect_uri"]).unwrap();
    back.query_pairs_mut()
        .append_pair("state", &params["state"])
        .append_pair(
            if asked_right { "code" } else { "error" },
            if asked_right { "c1" } else { "wrong_request" },
        );
    let _ = reqwest::blocking::get(back.as_str());
}

#[cfg(test)]
#[path = "dav_tests.rs"]
mod tests;
