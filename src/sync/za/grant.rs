//! Key grants (the spec's §7.5): how this device gets the mail service's
//! private keys without the person's root key, which never leaves their
//! browser.
//!
//! 1. Each sign-in makes a fresh X25519 keypair (`SignInKey`) and adds its
//!    public half to the authorize request as `zk_pub`.
//! 2. Pinal Accounts' consent screen shows a confirmation code derived from
//!    that key (`SignInKey::code`); Picacho shows the same code while it
//!    waits, so the person can tell their request from someone else's.
//!    On Allow, the browser seals the keys of the services the scopes
//!    cover (`mail.*` → `mail`) to `zk_pub`.
//! 3. After the token exchange, Picacho fetches the grant from
//!    `GET /api/keys/grants/<id>`, `id = b64url(SHA-256("pinal-za/v1 grant-id:" ‖ zk_pub))`,
//!    and checks it (`verify`).
//!
//! A grant, as Picacho reads it:
//!
//! ```json
//! { "v": 1, "id": "<grant id>", "pub": "<zk_pub>", "userId": "<sub>",
//!   "identityKey": "<Ed25519 public key>", "created": 1764460800, "expires": 1764461400,
//!   "services": { "mail": { "mode": "private", "version": 2, "keys": {
//!       "1": { "pub": "<X25519>", "sealed": "<HPKE(zk_pub, private key)>", "sig": "<Ed25519>" },
//!       "2": { … } } } },
//!   "sig": "<Ed25519>" }
//! ```
//!
//! - `sig` signs `"pinal-za/v1 grant\n" ‖ canonical(grant without sig)`;
//!   each key's `sig` signs `"pinal-za/v1 service-key\n" ‖ canonical({"pub", "service", "version"})`,
//!   both with the account's identity key (base64url throughout).
//! - `sealed` is HPKE base mode to `zk_pub` with info `"pinal-za/v1 grant"`
//!   and AAD `"grant:<id>:<service>:<version>"`; the private key it opens
//!   to must have `pub` as its public half.
//! - The identity key is pinned the first time (trust on first use, in the
//!   keychain with the keys); a grant signed by another one is refused.
//!
//! Canonical JSON is za.js's: object keys sorted, no whitespace, integers
//! only (RFC 8785 for the values grants hold).
use super::crypto::{self, KeyRing, b64, unb64};
use anyhow::{Context, Result, anyhow, bail, ensure};
use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::time::Duration;
use zeroize::Zeroizing;

/// The service mail is sealed to (calendars and contacts too, as the
/// server seals them to the mail key).
pub const MAIL: &str = "mail";
/// The most bytes a grant may have.
const MOST_GRANT: usize = 256 * 1024;
/// The most key versions a service may carry in one grant.
const MOST_VERSIONS: usize = 64;
/// How far a grant's times may be ahead of this computer's clock.
const SKEW: i64 = 24 * 3600;

/// The keypair one sign-in asks for its grant with. Its private half is
/// zeroized when dropped and never written anywhere.
pub struct SignInKey {
    private: Zeroizing<[u8; 32]>,
    public: [u8; 32],
}
impl std::fmt::Debug for SignInKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignInKey")
            .field("zk_pub", &self.zk_pub())
            .finish_non_exhaustive()
    }
}

impl Default for SignInKey {
    fn default() -> Self {
        Self::new()
    }
}

impl SignInKey {
    pub fn new() -> Self {
        let (private, public) = crypto::keypair();
        Self { private, public }
    }
    /// What the authorize request carries: the public half, base64url.
    pub fn zk_pub(&self) -> String {
        b64(&self.public)
    }
    /// Where Pinal Accounts keeps the grant made to this key.
    pub fn grant_id(&self) -> String {
        grant_id(&self.public)
    }
    /// The confirmation code the consent screen shows for this key: six
    /// digits, "482 913".
    pub fn code(&self) -> String {
        code(&self.public)
    }
}

pub fn grant_id(public: &[u8; 32]) -> String {
    let mut h = Sha256::new();
    h.update(b"pinal-za/v1 grant-id:");
    h.update(public);
    b64(&h.finalize())
}

pub fn code(public: &[u8; 32]) -> String {
    let mut h = Sha256::new();
    h.update(b"pinal-za/v1 grant-code:");
    h.update(public);
    let d = h.finalize();
    let n = u32::from_be_bytes([d[0], d[1], d[2], d[3]]) % 1_000_000;
    format!("{:03} {:03}", n / 1000, n % 1000)
}

/// The mode Mail is in at Pinal Accounts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Only Pinal's own apps, with keys on the device, read it.
    #[default]
    Private,
    /// Also standard mail apps, with an app password (the server opens the
    /// keys in memory while they're connected).
    Open,
}

/// A checked grant of the mail service's keys.
#[derive(Debug)]
pub struct Grant {
    /// The Ed25519 key it was signed with, to pin.
    pub identity: [u8; 32],
    pub mode: Mode,
    /// The service's current version: new content is sealed to it.
    pub version: u64,
    pub ring: KeyRing,
}

/// za.js's canonical JSON of `v`.
pub fn canonical(v: &Value) -> Result<String> {
    let mut out = String::new();
    write_canonical(v, &mut out, 0)?;
    Ok(out)
}
fn write_canonical(v: &Value, out: &mut String, depth: usize) -> Result<()> {
    ensure!(depth < 32, "grant nested too deeply");
    match v {
        Value::Null | Value::Bool(_) | Value::String(_) => out.push_str(&v.to_string()),
        Value::Number(n) => {
            ensure!(n.is_i64() || n.is_u64(), "grants hold whole numbers only");
            out.push_str(&n.to_string());
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(item, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Object(map) => {
            // RFC 8785 §3.2.3 sorts by UTF-16 code units.
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String(k.clone()).to_string());
                out.push(':');
                write_canonical(&map[k], out, depth + 1)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

fn verify_signature(identity: &VerifyingKey, label: &str, body: &Value, sig: &str) -> Result<()> {
    let sig = unb64(sig)
        .ok()
        .filter(|s| s.len() == 64)
        .ok_or_else(bad_signature)?;
    let sig = Signature::from_slice(&sig).map_err(|_| bad_signature())?;
    let mut message = format!("pinal-za/v1 {label}\n").into_bytes();
    message.extend(canonical(body)?.into_bytes());
    identity
        .verify_strict(&message, &sig)
        .map_err(|_| bad_signature())
}
fn bad_signature() -> anyhow::Error {
    anyhow!(t!("zero-access-grant-signature-invalid"))
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v[key]
        .as_str()
        .with_context(|| t!("zero-access-grant-malformed", field = key))
}
fn key32(s: &str) -> Result<[u8; 32]> {
    unb64(s)?
        .try_into()
        .map_err(|_| anyhow!(t!("zero-access-grant-malformed", field = "key")))
}

/// Checks a grant fetched for `key` and opens its mail keys: made for this
/// key and this account (`user_id`, the ID token's `sub`, when known), in
/// date, signed by the account's identity key (the one pinned, if any),
/// each service key signed too and opening to its published public half.
/// None when the grant doesn't cover mail (its services aren't
/// zero-access).
pub fn verify(
    grant: &Value,
    key: &SignInKey,
    user_id: &str,
    pinned: Option<&[u8; 32]>,
    now: i64,
) -> Result<Option<Grant>> {
    ensure!(
        grant["v"].as_u64() == Some(1),
        t!("zero-access-grant-unsupported")
    );
    let id = text(grant, "id")?;
    ensure!(
        id == key.grant_id() && text(grant, "pub")? == key.zk_pub(),
        t!("zero-access-grant-for-another-sign-in")
    );
    let owner = text(grant, "userId")?;
    ensure!(
        user_id.is_empty() || owner == user_id,
        t!("zero-access-grant-for-another-account")
    );
    let created = grant["created"].as_i64().unwrap_or(0);
    ensure!(
        created <= now + SKEW,
        t!("zero-access-grant-malformed", field = "created")
    );
    if let Some(expires) = grant["expires"].as_i64() {
        ensure!(expires + SKEW >= now, t!("zero-access-grant-expired"));
    }
    let identity_bytes = key32(text(grant, "identityKey")?)?;
    if let Some(pinned) = pinned {
        ensure!(
            *pinned == identity_bytes,
            t!("zero-access-identity-key-changed")
        );
    }
    let identity = VerifyingKey::from_bytes(&identity_bytes).map_err(|_| bad_signature())?;
    let mut body = grant.clone();
    let sig = body
        .as_object_mut()
        .and_then(|o| o.remove("sig"))
        .and_then(|s| s.as_str().map(str::to_owned))
        .ok_or_else(bad_signature)?;
    verify_signature(&identity, "grant", &body, &sig)?;
    let Some(mail) = grant["services"].get(MAIL).filter(|m| !m.is_null()) else {
        return Ok(None);
    };
    let mode = match text(mail, "mode")? {
        "private" => Mode::Private,
        "open" => Mode::Open,
        other => bail!(t!("zero-access-grant-unknown-mode", mode = other)),
    };
    let version = mail["version"]
        .as_u64()
        .filter(|v| (1..=u64::from(u32::MAX)).contains(v))
        .with_context(|| t!("zero-access-grant-malformed", field = "version"))?;
    let keys = mail["keys"]
        .as_object()
        .with_context(|| t!("zero-access-grant-malformed", field = "keys"))?;
    ensure!(
        !keys.is_empty() && keys.len() <= MOST_VERSIONS,
        t!("zero-access-grant-malformed", field = "keys")
    );
    let mut ring = KeyRing::default();
    for (v, entry) in keys {
        let v: u64 = v
            .parse()
            .ok()
            .filter(|v| (1..=version).contains(v))
            .with_context(|| t!("zero-access-grant-malformed", field = "keys"))?;
        let public = key32(text(entry, "pub")?)?;
        verify_signature(
            &identity,
            "service-key",
            &serde_json::json!({"service": MAIL, "version": v, "pub": text(entry, "pub")?}),
            text(entry, "sig")?,
        )?;
        let sealed = unb64(text(entry, "sealed")?)?;
        let private = crypto::open(
            &key.private,
            &sealed,
            "pinal-za/v1 grant",
            &format!("grant:{id}:{MAIL}:{v}"),
        )?;
        let private: Zeroizing<[u8; 32]> = Zeroizing::new(
            private
                .as_slice()
                .try_into()
                .map_err(|_| anyhow!(t!("zero-access-grant-malformed", field = "sealed")))?,
        );
        // The key published is the key granted: a server can't hand this
        // device a key of its own making.
        ensure!(
            crypto::public_of(&private)? == public,
            t!("zero-access-grant-key-mismatch")
        );
        ring.insert(v, private);
    }
    ensure!(
        ring.private(version).is_ok(),
        t!("zero-access-grant-malformed", field = "version")
    );
    Ok(Some(Grant {
        identity: identity_bytes,
        mode,
        version,
        ring,
    }))
}

fn client(origin: &str) -> Result<reqwest::blocking::Client> {
    Ok(crate::sync::proxy::http_client()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(12))
        // Keys come from Pinal Accounts itself, not wherever it points.
        .redirect(reqwest::redirect::Policy::none())
        .https_only(origin.starts_with("https://"))
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

/// Fetches and checks the grant made to `key` at Pinal Accounts (`origin`)
/// during the sign-in whose access token is `token`. None when there is
/// none (no zero-access service covered).
pub fn fetch(
    origin: &str,
    key: &SignInKey,
    token: &str,
    user_id: &str,
    pinned: Option<&[u8; 32]>,
) -> Result<Option<Grant>> {
    let http = client(origin)?;
    let url = format!("{origin}/api/keys/grants/{}", key.grant_id());
    // Made by the consent screen before it sent the browser back; asked
    // again shortly in case it is still being stored.
    for attempt in 0..3 {
        let response = http
            .get(&url)
            .bearer_auth(token)
            .send()
            .with_context(|| t!("zero-access-couldnt-reach-pinal-accounts"))?;
        match response.status().as_u16() {
            200 => {
                let text = crate::sync::public_net::bounded_text(response, MOST_GRANT as u64)?;
                let grant: Value = serde_json::from_str(&text)?;
                return verify(&grant, key, user_id, pinned, chrono::Utc::now().timestamp());
            }
            404 if attempt < 2 => std::thread::sleep(Duration::from_millis(500)),
            404 => return Ok(None),
            401 | 403 => {
                return Err(anyhow::Error::new(
                    crate::manage::status::AccessFailure::Authentication,
                )
                .context(t!("zero-access-grant-refused")));
            }
            status => bail!(t!("zero-access-pinal-accounts-answered", status = status)),
        }
    }
    Ok(None)
}

/// Tells Pinal Accounts that nothing is sealed to mail key `version` any
/// more (everything resealed to newer ones), so it can retire it.
pub fn retire(origin: &str, token: &str, version: u64) -> Result<()> {
    let response = client(origin)?
        .post(format!("{origin}/api/keys/services/{MAIL}/retire"))
        .bearer_auth(token)
        .json(&serde_json::json!({ "version": version }))
        .send()
        .with_context(|| t!("zero-access-couldnt-reach-pinal-accounts"))?;
    let status = response.status();
    ensure!(
        status.is_success() || status.as_u16() == 404,
        t!("zero-access-pinal-accounts-answered", status = status)
    );
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    /// A grant as Pinal Accounts makes it, for `key`, of `versions` (each a
    /// fresh X25519 keypair), signed with `identity`.
    pub(crate) fn make_grant(
        key_public: &[u8; 32],
        identity: &SigningKey,
        versions: &[(u64, [u8; 32])],
        mode: &str,
    ) -> Value {
        let id = grant_id(key_public);
        let sign = |label: &str, body: &Value| {
            let mut m = format!("pinal-za/v1 {label}\n").into_bytes();
            m.extend(canonical(body).unwrap().into_bytes());
            b64(&identity.sign(&m).to_bytes())
        };
        let mut keys = serde_json::Map::new();
        for (v, private) in versions {
            let public = b64(&crypto::public_of(private).unwrap());
            let sealed = crypto::seal(
                key_public,
                private,
                "pinal-za/v1 grant",
                &format!("grant:{id}:mail:{v}"),
            )
            .unwrap();
            let sig = sign(
                "service-key",
                &serde_json::json!({"service": "mail", "version": v, "pub": public}),
            );
            keys.insert(
                v.to_string(),
                serde_json::json!({"pub": public, "sealed": b64(&sealed), "sig": sig}),
            );
        }
        let mut grant = serde_json::json!({
            "v": 1, "id": id, "pub": b64(key_public), "userId": "user-1",
            "identityKey": b64(identity.verifying_key().as_bytes()),
            "created": 1_764_460_800, "expires": 1_764_461_400,
            "services": {"mail": {"mode": mode, "version": versions.iter().map(|v| v.0).max().unwrap_or(1), "keys": keys}},
        });
        let sig = sign("grant", &grant);
        grant["sig"] = Value::String(sig);
        grant
    }

    fn identity() -> SigningKey {
        SigningKey::from_bytes(&[3u8; 32])
    }

    #[test]
    fn a_grant_opens_into_the_keys_it_carries() {
        let key = SignInKey::new();
        let (k1, _) = crypto::keypair();
        let (k2, _) = crypto::keypair();
        let grant = make_grant(&key.public, &identity(), &[(1, *k1), (2, *k2)], "open");
        let now = 1_764_460_900;
        let g = verify(&grant, &key, "user-1", None, now).unwrap().unwrap();
        assert_eq!(g.mode, Mode::Open);
        assert_eq!(g.version, 2);
        assert_eq!(g.ring.versions().collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(g.ring.private(1).unwrap(), &*k1);
        assert_eq!(g.identity, *identity().verifying_key().as_bytes());
        // Pinned: the same identity passes, another doesn't.
        assert!(verify(&grant, &key, "user-1", Some(&g.identity), now).is_ok());
        assert!(verify(&grant, &key, "user-1", Some(&[9u8; 32]), now).is_err());
        // For another account, another sign-in, or expired: refused.
        assert!(verify(&grant, &key, "user-2", None, now).is_err());
        assert!(verify(&grant, &SignInKey::new(), "user-1", None, now).is_err());
        assert!(verify(&grant, &key, "user-1", None, now + 3 * 86_400).is_err());
    }

    #[test]
    fn tampering_is_found() {
        let key = SignInKey::new();
        let (k1, _) = crypto::keypair();
        let now = 1_764_460_900;
        let grant = make_grant(&key.public, &identity(), &[(1, *k1)], "private");
        // The mode changed after signing.
        let mut changed = grant.clone();
        changed["services"]["mail"]["mode"] = "open".into();
        assert!(verify(&changed, &key, "", None, now).is_err());
        // A key of the server's own making, re-signed by another identity.
        let (evil, _) = crypto::keypair();
        let forged = make_grant(
            &key.public,
            &SigningKey::from_bytes(&[4u8; 32]),
            &[(1, *evil)],
            "private",
        );
        assert!(
            verify(
                &forged,
                &key,
                "",
                Some(identity().verifying_key().as_bytes()),
                now
            )
            .is_err()
        );
        // A published key that isn't the sealed one's public half.
        let mut swapped = grant.clone();
        let (_, other_pub) = crypto::keypair();
        swapped["services"]["mail"]["keys"]["1"]["pub"] = b64(&other_pub).into();
        assert!(verify(&swapped, &key, "", None, now).is_err());
        // No mail in it: nothing to use, and not an error.
        let mut none = serde_json::json!({
            "v": 1, "id": key.grant_id(), "pub": key.zk_pub(), "userId": "user-1",
            "identityKey": b64(identity().verifying_key().as_bytes()), "created": 1, "services": {}});
        let mut m = b"pinal-za/v1 grant\n".to_vec();
        m.extend(canonical(&none).unwrap().into_bytes());
        none["sig"] = b64(&identity().sign(&m).to_bytes()).into();
        assert!(verify(&none, &key, "user-1", None, now).unwrap().is_none());
    }

    #[test]
    fn canonical_json_and_codes() {
        let v = serde_json::json!({"b": [1, {"d": true, "c": null}], "a": "x\"y", "é": 1, "z": 2});
        assert_eq!(
            canonical(&v).unwrap(),
            r#"{"a":"x\"y","b":[1,{"c":null,"d":true}],"z":2,"é":1}"#
        );
        assert!(canonical(&serde_json::json!({"f": 1.5})).is_err());
        let key = SignInKey::new();
        let c = key.code();
        assert_eq!(c.len(), 7);
        assert!(c.chars().all(|ch| ch.is_ascii_digit() || ch == ' '));
        assert_eq!(c, key.code());
        assert_eq!(key.grant_id().len(), 43);
        assert!(!format!("{key:?}").contains(&b64(&key.private[..])));
    }
}
