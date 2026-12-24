//! JWT bearer assertions (RFC 7523, as RFC 10070 updates it), signed with a
//! key the person gives in place of a client secret or a browser sign-in. Kept where a client
//! secret is (`Account::client_secret` while signing in, then
//! `Secret::client_secret` in the keychain), never in the database.
//!
//! - A private key in PEM, with its certificate where the identity
//!   provider wants that named (Microsoft Entra): the client authenticates
//!   with a JWT it signs (§2.2, OpenID Connect's `private_key_jwt`)
//!   instead of a secret. The JWT is for the authorization server's issuer
//!   identifier alone, whichever endpoint it goes to (RFC 10070 §4, §5):
//!   an endpoint's address comes from metadata another server may have
//!   written, and naming it would make an assertion that server could use
//!   elsewhere. `endpoint_audience` has the providers that need otherwise.
//! - A service account's key file (Google's JSON): the account's tokens
//!   come from a JWT the service account signs, naming the address it acts
//!   for (§2.1). Nothing opens in the browser, and there's no refresh
//!   token: each renewal signs another. A grant may name the token
//!   endpoint (RFC 10070 §4, case A), and Google takes nothing else.
use super::jose::{self, SigningKey};
use super::*;

pub const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";
pub const CLIENT_ASSERTION_TYPE: &str = "urn:ietf:params:oauth:client-assertion-type:jwt-bearer";
/// The type of a client's assertion (RFC 10070 §4), and what assertions
/// were typed as before it.
const CLIENT_TYPE: &str = "client-authentication+jwt";
const PLAIN_TYPE: &str = "JWT";
/// Microsoft Entra's sign-in hosts: its global and national clouds, and
/// the issuer of its v1 endpoint.
const ENTRA_HOSTS: [&str; 4] = [
    "login.microsoftonline.com",
    "login.microsoftonline.us",
    "login.partner.microsoftonline.cn",
    "sts.windows.net",
];
/// The domains Okta gives organizations theirs on.
const OKTA_DOMAINS: [&str; 5] = [
    ".okta.com",
    ".oktapreview.com",
    ".okta-emea.com",
    ".okta-gov.com",
    ".okta.mil",
];
/// How long a client's assertion is good for: one request's time.
const CLIENT_LIFETIME: i64 = 300;
/// How long a grant's is: Google's longest (an hour).
const GRANT_LIFETIME: i64 = 3600;
/// The longest service account address and key id taken.
const MAX_NAME: usize = 320;

/// What a client secret field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Credential {
    None,
    Secret,
    /// A PEM private key, for `private_key_jwt` or, with its certificate,
    /// mutual TLS (`mtls`).
    Key,
    /// A service account's JSON key file.
    ServiceAccount,
}
impl Credential {
    pub fn of(text: &str) -> Self {
        let trimmed = text.trim_start();
        if trimmed.is_empty() {
            Self::None
        } else if trimmed.starts_with("-----BEGIN") {
            Self::Key
        } else if trimmed.starts_with('{') && ServiceAccount::parse(text).is_ok() {
            Self::ServiceAccount
        } else {
            Self::Secret
        }
    }
}

/// A client's private key and the certificate it's registered with.
pub struct ClientKey {
    key: SigningKey,
    /// SHA-1 and SHA-256 thumbprints of the certificate (`x5t`,
    /// `x5t#S256`, RFC 7515 §4.1.7-8), which Entra finds the key by.
    x5t: Option<String>,
    certificate: Option<Certificate>,
}
/// A client's certificate, as a TLS handshake shows it.
pub(super) struct Certificate {
    /// The certificate, then the others the text had, in PEM.
    pub(super) chain: String,
    /// The key, in PKCS #8 PEM.
    pub(super) key: zeroize::Zeroizing<String>,
    pub(super) x5t_s256: String,
}
impl ClientKey {
    /// The key and the certificate that goes with it, from PEM text.
    pub fn parse(text: &str) -> Result<Self> {
        let key = SigningKey::from_pem(text.as_bytes())?;
        let mut certs = openssl::x509::X509::stack_from_pem(text.as_bytes()).unwrap_or_default();
        let own = certs.iter().position(|c| key.matches(c));
        // The client's own first, as a handshake sends them.
        if let Some(own) = own {
            certs[..=own].rotate_right(1);
        }
        let cert = own.and_then(|_| certs.first());
        let thumb = |digest| {
            cert.and_then(|c| c.digest(digest).ok())
                .map(|d| URL_SAFE_NO_PAD.encode(d))
        };
        let certificate = match thumb(openssl::hash::MessageDigest::sha256()) {
            Some(x5t_s256) => {
                let mut chain = String::new();
                for cert in &certs {
                    chain.push_str(&String::from_utf8(cert.to_pem()?)?);
                }
                Some(Certificate {
                    chain,
                    key: key.to_pem()?,
                    x5t_s256,
                })
            }
            None => None,
        };
        Ok(Self {
            x5t: thumb(openssl::hash::MessageDigest::sha1()),
            certificate,
            key,
        })
    }
    pub(super) fn certificate(&self) -> Option<&Certificate> {
        self.certificate.as_ref()
    }
    pub(super) fn edwards(&self) -> bool {
        self.key.edwards()
    }
    pub fn alg(&self) -> &'static str {
        self.key.alg()
    }
    /// A JWS header of type `typ` naming the certificate.
    fn header(&self, typ: &str) -> serde_json::Value {
        let mut header = serde_json::json!({ "typ": typ });
        if let Some(x5t) = &self.x5t {
            header["x5t"] = x5t.clone().into();
        }
        if let Some(certificate) = &self.certificate {
            header["x5t#S256"] = certificate.x5t_s256.clone().into();
        }
        header
    }
    /// `claims` signed under `header`.
    pub(super) fn sign(&self, typ: &str, claims: &serde_json::Value) -> Result<String> {
        self.key.sign(self.header(typ), claims)
    }
    /// The assertion `client_id` authenticates with to the authorization
    /// server `issuer` (§3), in a request to `endpoint`: issued by and about
    /// the client, for that server only, briefly.
    pub fn assertion(&self, client_id: &str, issuer: &str, endpoint: &str) -> Result<String> {
        ensure!(
            !issuer.is_empty(),
            t!("sync-oauth-its-sign-in-settings-name-no")
        );
        // The new type says the audience is the issuer (RFC 10070 §4).
        let (typ, audience) = if endpoint_audience(issuer, endpoint) {
            (PLAIN_TYPE, endpoint)
        } else {
            (CLIENT_TYPE, issuer)
        };
        let now = chrono::Utc::now().timestamp();
        self.sign(
            typ,
            &serde_json::json!({
                "iss": client_id,
                "sub": client_id,
                "aud": audience,
                "jti": jose::token_id(),
                "iat": now,
                "nbf": now,
                "exp": now + CLIENT_LIFETIME,
            }),
        )
    }
}

/// Whether the server `issuer` is one whose documentation has the client
/// name the endpoint it asks (`endpoint`) and not the issuer, against
/// RFC 10070: Microsoft Entra ("certificate credentials": `aud` the token
/// endpoint, `typ` `JWT`) and Okta ("client authentication methods": `aud`
/// "the full URL of the resource"). Only where the endpoint is the
/// provider's own too, so no other server's metadata can have an
/// assertion made for it.
fn endpoint_audience(issuer: &str, endpoint: &str) -> bool {
    let host = |address: &str| {
        let url = url::Url::parse(address).ok()?;
        (url.scheme() == "https" && url.port().is_none())
            .then(|| url.host_str().map(str::to_owned))
            .flatten()
    };
    let (Some(issuer), Some(endpoint)) = (host(issuer), host(endpoint)) else {
        return false;
    };
    let entra = |host: &str| ENTRA_HOSTS.contains(&host);
    (entra(&issuer) && entra(&endpoint))
        || (issuer == endpoint && OKTA_DOMAINS.iter().any(|d| issuer.ends_with(d)))
}

/// A service account's key file: who it is, its key, and where it asks
/// for tokens.
pub struct ServiceAccount {
    pub email: String,
    key: SigningKey,
    key_id: Option<String>,
    token_uri: String,
}
impl ServiceAccount {
    pub fn parse(text: &str) -> Result<Self> {
        ensure!(
            text.len() <= jose::MAX_KEY_FILE,
            t!("sync-oauth-service-account-unreadable")
        );
        let v: serde_json::Value = serde_json::from_str(text)
            .ok()
            .with_context(|| t!("sync-oauth-service-account-unreadable"))?;
        let field = |k: &str| v[k].as_str().unwrap_or_default().trim().to_owned();
        ensure!(
            field("type") == "service_account",
            t!("sync-oauth-service-account-unreadable")
        );
        let email = field("client_email");
        ensure!(
            email.contains('@') && email.len() <= MAX_NAME,
            t!("sync-oauth-service-account-unreadable")
        );
        let token_uri = match field("token_uri") {
            u if u.is_empty() => "https://oauth2.googleapis.com/token".to_owned(),
            u => u,
        };
        ensure!(
            url::Url::parse(&token_uri).is_ok_and(|u| u.scheme() == "https" || cfg!(test)),
            t!("sync-oauth-service-account-unreadable")
        );
        let key_id = Some(field("private_key_id")).filter(|k| !k.is_empty() && k.len() <= MAX_NAME);
        Ok(Self {
            key: SigningKey::from_pem(field("private_key").as_bytes())?,
            email,
            key_id,
            token_uri,
        })
    }
    /// The grant (§3) for acting as `subject` with `scope`, for Google: its
    /// documentation has `aud` "always" the token endpoint and `typ` only
    /// `JWT`.
    fn assertion(&self, subject: &str, scope: &str) -> Result<String> {
        let now = chrono::Utc::now().timestamp();
        let mut header = serde_json::json!({ "typ": PLAIN_TYPE });
        if let Some(kid) = &self.key_id {
            header["kid"] = kid.clone().into();
        }
        self.key.sign(
            header,
            &serde_json::json!({
                "iss": self.email,
                "sub": subject,
                "scope": scope,
                "aud": self.token_uri,
                "iat": now,
                "exp": now + GRANT_LIFETIME,
            }),
        )
    }
}

/// What a service account asks for `account`: its mail scopes (without
/// OpenID's, which a domain's delegation needn't allow) and `extra`.
fn scope(account: &Account, extra: &str) -> String {
    let (_, _, base) = endpoints(account);
    base.split_whitespace()
        .filter(|s| !matches!(*s, "openid" | "email" | "profile" | "offline_access"))
        .chain(extra.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Tokens for `account` from the service account in `key_file`, acting as
/// the account's address.
pub(super) fn grant(
    account: &Account,
    key_file: &str,
    extra: &str,
) -> Result<(Secret, serde_json::Value)> {
    ensure!(
        account.provider == Provider::Gmail && account.sso.is_none(),
        t!("sync-oauth-service-account-google-only")
    );
    ensure!(
        account.email.contains('@'),
        t!("sync-oauth-service-account-needs-address")
    );
    let service = ServiceAccount::parse(key_file)?;
    let assertion = service.assertion(&account.email, &scope(account, extra))?;
    exchange(
        &service.token_uri,
        &[("grant_type", GRANT_TYPE), ("assertion", &assertion)],
        &TokenClient {
            id: "",
            secret: "",
            auth: ClientAuth::Post,
            issuer: "",
            keys: &mtls::UNKNOWN,
            dpop: None,
        },
    )
}

/// Signs `account` in with the service account whose key file is its
/// client secret, asking for `more` scopes besides the mail ones.
pub fn authorize(account: &Account, more: &[&str]) -> Result<Grant> {
    let extra = more.join(" ");
    let (secret, value) = grant(account, &account.client_secret, &extra)?;
    let service = ServiceAccount::parse(&account.client_secret)?;
    Ok(Grant {
        code: String::new(),
        redirect: String::new(),
        verifier: String::new(),
        client_id: service.email,
        token: String::new(),
        issuer: None,
        client_auth: ClientAuth::Post,
        keys: Default::default(),
        scope: scope(account, &extra),
        resource: String::new(),
        dpop_key: String::new(),
        tokens: Some(Box::new((secret, value))),
        asserted: true,
        step_up: None,
    })
}

/// Whether `account` signs in with a service account's key file.
pub fn uses_service_account(account: &Account) -> bool {
    Credential::of(&account.client_secret) == Credential::ServiceAccount
}
