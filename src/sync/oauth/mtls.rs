//! Mutual TLS (RFC 8705), for an organization's registration made with a
//! certificate: the client shows it in the TLS handshake with the
//! authorization server in place of a secret (`tls_client_auth`, or
//! `self_signed_tls_client_auth`; on this side they're the same), and the
//! tokens may be bound to it. The certificate and its key are the PEM text
//! given where a client secret goes (`assertion::ClientKey`).
//!
//! A server lists every method it has, not the one a client is registered
//! with, and `private_key_jwt` takes the same key. So:
//!
//! - `private_key_jwt` where the server lists it, or doesn't say. It's what
//!   such keys always did, and its tokens go to IMAP, POP3 and SMTP, where
//!   RFC 8705 has no way to show the certificate.
//! - The certificate where that is the only one of the two listed, or where
//!   the server refuses the assertion as not this client's way
//!   (`invalid_client`), which happens before a code is spent. What worked
//!   is remembered while Picacho runs, and tried first until it's refused.
//!
//! Tokens are only bound where the certificate was shown. DPoP goes on as
//! without it: which of the two a token is bound to is what the server's
//! answer says (`token_type`; the token's `cnf`), and both are honored.
//!
//! The certificate goes to the authorization server's own endpoints (its
//! `mtls_endpoint_aliases` first, §5) and, with a bound token, to the
//! account's own web server (`bound`), each through `trust::http_client`,
//! which verifies the server first; never across a redirect to another
//! origin. The certificate an account signs in to its mail server with
//! (`client_tls`) names a person, not the app, and isn't used here.
use super::assertion::{ClientKey, Credential};
use super::*;
use crate::sync::trust::ClientCert;

/// The endpoints whose aliases are read (§5): those asked directly.
const ALIASED: [&str; 4] = [
    "token_endpoint",
    "revocation_endpoint",
    "pushed_authorization_request_endpoint",
    "device_authorization_endpoint",
];
/// The most clients remembered as signing in with their certificate.
const MAX_REMEMBERED: usize = 64;

/// What a server's metadata says of clients with a key in place of a
/// secret.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMethods {
    /// It lists `private_key_jwt`.
    pub(super) assertion: bool,
    /// The algorithms it takes assertions signed with (RFC 8414 §2
    /// `token_endpoint_auth_signing_alg_values_supported`); empty where it
    /// doesn't say.
    pub(super) algs: Vec<String>,
    /// It lists `tls_client_auth` or `self_signed_tls_client_auth`.
    pub(super) certificate: bool,
    /// `tls_client_certificate_bound_access_tokens` (§3.3).
    pub(super) bound_tokens: bool,
    /// Endpoints, and where they are for a client showing a certificate.
    pub(super) aliases: Vec<(String, String)>,
}

/// Of a server whose metadata isn't known.
pub(super) static UNKNOWN: KeyMethods = KeyMethods {
    assertion: false,
    algs: Vec::new(),
    certificate: false,
    bound_tokens: false,
    aliases: Vec::new(),
};

impl KeyMethods {
    /// From a metadata document; `https` reads an endpoint of an object's.
    pub(super) fn parse(
        v: &serde_json::Value,
        algs: Vec<String>,
        https: impl Fn(&serde_json::Value, &str) -> Option<String>,
    ) -> Self {
        let listed = |methods: &[&str]| {
            v["token_endpoint_auth_methods_supported"]
                .as_array()
                .is_some_and(|a| {
                    a.iter()
                        .any(|m| m.as_str().is_some_and(|m| methods.contains(&m)))
                })
        };
        Self {
            assertion: listed(&["private_key_jwt"]),
            certificate: listed(&["tls_client_auth", "self_signed_tls_client_auth"]),
            bound_tokens: v["tls_client_certificate_bound_access_tokens"].as_bool() == Some(true),
            aliases: ALIASED
                .iter()
                .filter_map(|name| {
                    Some((https(v, name)?, https(&v["mtls_endpoint_aliases"], name)?))
                })
                .collect(),
            algs,
        }
    }

    /// Where `endpoint` is for a client showing its certificate.
    fn alias<'a>(&'a self, endpoint: &'a str) -> &'a str {
        self.aliases
            .iter()
            .find(|(from, _)| from == endpoint)
            .map_or(endpoint, |(_, to)| to)
    }

    /// The ways `key` may authenticate its client, the one to try first
    /// first.
    fn ways(&self, key: &ClientKey) -> Result<&'static [Kind]> {
        let certificate = self.certificate && key.certificate().is_some();
        // RSA and P-256 keys were always sent whatever a server lists.
        let untaken = key.edwards() && !self.algs.is_empty() && !jose::takes(&self.algs, key.alg());
        Ok(match (certificate, self.assertion && !untaken) {
            (true, true) => &[Kind::Assertion, Kind::Certificate],
            (true, false) => &[Kind::Certificate],
            (false, _) => {
                ensure!(
                    !untaken,
                    t!("sync-oauth-key-alg-not-taken", alg = key.alg())
                );
                &[Kind::Assertion]
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Assertion,
    Certificate,
}

/// How one request authenticates the client.
pub(super) enum Way {
    /// By what the request itself carries.
    InRequest,
    /// By the certificate shown in the handshake.
    Certificate(Presented),
}

/// A client's certificate, ready to be shown.
pub(super) struct Presented {
    certificate: Arc<ClientCert>,
    /// Its `x5t#S256` (§3.1).
    pub(super) thumbprint: String,
}

impl Presented {
    fn of(key: &ClientKey) -> Result<Self> {
        let certificate = key
            .certificate()
            .with_context(|| t!("client-tls-the-certificate-couldnt-be-used"))?;
        Ok(Self {
            certificate: crate::sync::client_tls::from_pem(&certificate.chain, &certificate.key)?,
            thumbprint: certificate.x5t_s256.clone(),
        })
    }
    /// A web client showing it, to one server alone.
    fn http(&self) -> Result<reqwest::blocking::Client> {
        let tls = crate::sync::trust::Tls::new(crate::sync::trust::connector()?)
            .with_web(crate::sync::trust::web_connector()?)
            .with_client(Some(self.certificate.clone()));
        Ok(crate::sync::trust::http_client(tls)
            .min_tls_version(reqwest::tls::Version::TLS_1_2)
            .timeout(Duration::from_secs(30))
            .redirect(same_origin_redirects())
            .https_only(true)
            .build()?)
    }
}

impl Way {
    pub(super) fn http(&self) -> Result<reqwest::blocking::Client> {
        match self {
            Self::InRequest => http(),
            Self::Certificate(presented) => presented.http(),
        }
    }
    pub(super) fn endpoint<'a>(&self, client: &TokenClient<'a>, endpoint: &'a str) -> &'a str {
        match self {
            Self::InRequest => endpoint,
            Self::Certificate(_) => client.keys.alias(endpoint),
        }
    }
    pub(super) fn thumbprint(&self) -> Option<String> {
        match self {
            Self::InRequest => None,
            Self::Certificate(presented) => Some(presented.thumbprint.clone()),
        }
    }
}

/// Clients whose servers took the certificate and not an assertion: issuer,
/// client id and thumbprint.
static REMEMBERED: Mutex<Vec<(String, String, String)>> = Mutex::new(Vec::new());

/// Asks a server with `ask`, the client authenticated as the module's
/// comment says.
pub(super) fn authenticated(
    client: &TokenClient<'_>,
    ask: impl Fn(&Way) -> Result<TokenAnswer>,
) -> Result<TokenAnswer> {
    if Credential::of(client.secret) != Credential::Key {
        return ask(&Way::InRequest);
    }
    let key = ClientKey::parse(client.secret)?;
    let shown = || -> Result<Way> { Ok(Way::Certificate(Presented::of(&key)?)) };
    let ways = client.keys.ways(&key)?;
    if ways == [Kind::Assertion] {
        return ask(&Way::InRequest);
    }
    let who = (
        client.issuer.to_owned(),
        client.id.to_owned(),
        key.certificate()
            .map(|c| c.x5t_s256.clone())
            .unwrap_or_default(),
    );
    let kept = || REMEMBERED.lock().unwrap_or_else(|e| e.into_inner());
    if ways == [Kind::Certificate] {
        return ask(&shown()?);
    }
    let remembered = kept().contains(&who);
    let by = |certificate: bool| {
        if certificate {
            shown().and_then(|way| ask(&way))
        } else {
            ask(&Way::InRequest)
        }
    };
    let first = by(remembered)?;
    if !first.refuses_client() {
        return Ok(first);
    }
    match by(!remembered) {
        Ok(second) if !second.refuses_client() => {
            let mut kept = kept();
            kept.retain(|k| *k != who);
            if !remembered {
                if kept.len() >= MAX_REMEMBERED {
                    kept.remove(0);
                }
                kept.push(who);
            }
            Ok(second)
        }
        // Neither: the reason the usual way gave.
        Ok(second) if remembered => Ok(second),
        _ => Ok(first),
    }
}

/// Whether `token`, issued to a client that showed the certificate with
/// `thumbprint`, is bound to it (§3): its `cnf` says so (§3.1), or it can't
/// be read and the server says it binds them. One bound to another
/// certificate is refused: nothing here can use it.
pub(super) fn binds(token: &str, thumbprint: &str, server_binds: bool) -> Result<bool> {
    let claims = claims_of(token);
    if token.split('.').count() != 3 || !claims.is_object() {
        return Ok(server_binds);
    }
    match claims["cnf"]["x5t#S256"].as_str() {
        None => Ok(false),
        Some(bound) => {
            ensure!(
                bound == thumbprint,
                t!("sync-oauth-token-bound-to-another-certificate")
            );
            Ok(true)
        }
    }
}

/// The certificate `secret`'s access token is bound to, to be shown to the
/// servers it's sent to.
pub fn bound(secret: &Secret) -> Result<Option<Arc<ClientCert>>> {
    if !secret.certificate_bound {
        return Ok(None);
    }
    certificate(&secret.client_secret).map(Some)
}

fn certificate(client_secret: &str) -> Result<Arc<ClientCert>> {
    Ok(Presented::of(&ClientKey::parse(client_secret)?)?.certificate)
}

/// The most tokens whose certificate is remembered (`remember`).
const MAX_BOUND: usize = 64;
/// Bound tokens' certificates, by the token's hash, as `dpop::remember`
/// keeps keys: a DAV server's token is handed on as text.
static BOUND: Mutex<Vec<([u8; 32], Arc<ClientCert>)>> = Mutex::new(Vec::new());

/// Remembers that `token` is bound to the certificate in `client_secret`.
pub fn remember(token: &str, client_secret: &str) -> Result<()> {
    let hash = openssl::sha::sha256(token.as_bytes());
    let kept = || BOUND.lock().unwrap_or_else(|e| e.into_inner());
    if kept().iter().any(|(h, _)| *h == hash) {
        return Ok(());
    }
    let certificate = certificate(client_secret)?;
    let mut bound = kept();
    if bound.len() >= MAX_BOUND {
        bound.remove(0);
    }
    bound.push((hash, certificate));
    Ok(())
}

/// The certificate `token` is bound to, if it was `remember`ed.
pub fn certificate_for(token: &str) -> Option<Arc<ClientCert>> {
    let hash = openssl::sha::sha256(token.as_bytes());
    let bound = BOUND.lock().unwrap_or_else(|e| e.into_inner());
    bound
        .iter()
        .find(|(h, _)| *h == hash)
        .map(|(_, certificate)| certificate.clone())
}

#[cfg(test)]
#[path = "mtls_tests.rs"]
mod tests;
