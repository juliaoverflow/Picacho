//! Where a JMAP server signs in with OAuth 2.0 in the browser, or on
//! another device: at the server itself where it is its own authorization
//! server (`jmap_metadata`), else at the one its protected resource
//! metadata names (RFC 9728), an organization's identity provider say.
//!
//! The JMAP server is believed about itself only. Its metadata is read from
//! its own origin and has to name it (§3.3), and the authorization server is
//! read from its issuer's own address and has to name that issuer (RFC 8414
//! §3.3). The tokens keep both (`Secret::oauth_issuer`).
use super::*;

/// Where a JMAP server signs in, as found (`find`).
#[derive(Clone, Debug)]
pub(super) struct JmapSignIn {
    pub metadata: Metadata,
    /// What to ask for.
    pub scope: String,
    /// The resource the tokens are for (RFC 8707); empty where the server
    /// is its own authorization server.
    pub resource: String,
}

/// The scopes about the sign-in rather than the server, asked for where the
/// authorization server lists them.
const SIGN_IN_SCOPES: [&str; 3] = ["offline_access", "openid", "email"];

/// Finds where `account`'s server signs in.
pub(super) fn find(account: &Account) -> Result<JmapSignIn> {
    let (host, port) = (account.incoming_host.as_str(), account.incoming_port);
    let own = match jmap_metadata(host, port) {
        Ok(metadata) => {
            return Ok(JmapSignIn {
                scope: jmap_scopes(&metadata.scopes),
                metadata,
                resource: String::new(),
            });
        }
        Err(e) => e,
    };
    let start = url::Url::parse(&crate::sync::jmap::session_url(host, port))?;
    match named_by(&start) {
        Ok(found) => Ok(found),
        // No metadata of either kind: what the server itself answered.
        Err(e) if e.downcast_ref::<reqwest::Error>().is_some() => Err(own),
        Err(e) => Err(anyhow::anyhow!(t!(
            "sync-oauth-doesnt-offer-browser-sign-in-for",
            host = host,
            detail = format!(" ({e:#})")
        ))),
    }
}

/// Where the protected resource metadata of the server with its session at
/// `start` says to sign in: what its Bearer challenge points at (RFC 9728
/// §5.1), else the well-known addresses (§3.1).
pub(super) fn named_by(start: &url::Url) -> Result<JmapSignIn> {
    let http = crate::sync::proxy::http_client()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(Duration::from_secs(20))
        .redirect(same_origin_redirects())
        .https_only(!cfg!(test))
        .build()?;
    let response = http
        .get(start.clone())
        .header("Accept", "application/json")
        .send()?;
    let asked = response.url().clone();
    // §3.1 has a resource's metadata at the resource's own origin, so an
    // address elsewhere isn't read.
    let mut places: Vec<url::Url> = dav::challenge_metadata(&response)
        .filter(|at| {
            response.status() == reqwest::StatusCode::UNAUTHORIZED && at.origin() == asked.origin()
        })
        .into_iter()
        .collect();
    places.extend(dav::well_known(&asked));
    let found = dav::named_sign_in(&http, &places, &asked).map_err(|last| {
        last.unwrap_or_else(|| anyhow::anyhow!(t!("sync-oauth-its-sign-in-settings-name-no")))
    })?;
    Ok(JmapSignIn {
        scope: scope(&found.scopes, &found.metadata.scopes),
        metadata: found.metadata,
        resource: found.resource.unwrap_or_default(),
    })
}

/// What to ask for where the resource lists `resource` scopes and its
/// authorization server lists `issuer`: of JMAP's own scopes those Picacho
/// uses, and all of names it doesn't know, as which open mail can't be told.
fn scope(resource: &[String], issuer: &[String]) -> String {
    if resource.is_empty() {
        return jmap_scopes(issuer);
    }
    let sign_in = issuer
        .iter()
        .filter(|s| SIGN_IN_SCOPES.contains(&s.as_str()) && !resource.contains(s));
    let listed: Vec<String> = resource.iter().chain(sign_in).cloned().collect();
    if resource
        .iter()
        .any(|s| s.starts_with("urn:ietf:params:jmap:"))
    {
        jmap_scopes(&listed)
    } else {
        listed.join(" ")
    }
}

/// The metadata of the authorization server that issued `secret`'s tokens
/// to `account`, to renew them or give them up.
pub(super) fn kept(account: &Account, secret: &Secret) -> Result<Metadata> {
    if secret.oauth_issuer.is_empty() {
        jmap_metadata(&account.incoming_host, account.incoming_port)
    } else {
        sso_metadata(&secret.oauth_issuer)
    }
}

#[cfg(test)]
#[path = "jmap_sign_in_tests.rs"]
mod tests;
